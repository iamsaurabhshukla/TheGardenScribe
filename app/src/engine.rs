//! Recognition worker: owns the model, the session and the microphone stream.
use crate::{deliver::Delivery, BROKEN, IDLE, LEVEL, LISTENING, LOST, PREPARING, STATE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rubato::{FftFixedIn, Resampler};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    io::Read,
    sync::atomic::Ordering::SeqCst,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
use tinyasr::{Event, Files, Models, Session};

pub type Res<T> = Result<T, Box<dyn Error>>;
pub enum Cmd {
    Start(isize),
    Stop,
    Cancel,
}

fn unpack(name: &str, hash: &str) -> Res<Vec<u8>> {
    let path = std::env::current_exe()?.with_file_name("models").join(name);
    let packed = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    if format!("{:x}", Sha256::digest(&packed)) != hash {
        return Err(format!("{name} is damaged; reinstall").into());
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&packed[..]).read_to_end(&mut out)?;
    Ok(out)
}

fn load(lang: &str) -> Res<Models> {
    let (name, hash) = if lang == "hi" {
        (
            "hi-mr-ur.tzf.gz",
            "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed",
        )
    } else {
        (
            "en-es-it-pt.tzf.gz",
            "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        )
    };
    let asr = unpack(name, hash)?;
    let vad = unpack(
        "silero_vad.onnx.gz",
        "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    )?;
    let mut models = Models::load(Files {
        asr: &asr,
        vad: &vad,
    })?;
    if !models.langs().contains(&lang) {
        return Err(format!("{name} has no language {lang}").into());
    }
    models.set_threads(2);
    Ok(models)
}

pub fn run(lang: String, rx: Receiver<Cmd>) -> Res<()> {
    let models = load(&lang)?;
    STATE.store(IDLE, SeqCst);
    println!("Ready ({lang}). Press the shortcut to dictate. Close this window to quit.");
    for cmd in &rx {
        if let Cmd::Start(target) = cmd {
            if let Err(e) = dictate(&models, &lang, &rx, target) {
                println!("Dictation failed: {e}");
            }
            STATE.store(IDLE, SeqCst);
        }
    }
    Ok(())
}

fn open<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut out: rtrb::Producer<f32>,
) -> Res<cpal::Stream>
where
    T: cpal::SizedSample + 'static,
    f32: cpal::FromSample<T>,
{
    let channels = config.channels as usize;
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            for frame in data.chunks_exact(channels) {
                let sum: f32 = frame
                    .iter()
                    .map(|&s| <f32 as cpal::FromSample<T>>::from_sample_(s))
                    .sum();
                if out.push(sum / channels as f32).is_err() {
                    LOST.store(true, SeqCst);
                }
            }
        },
        |_| BROKEN.store(true, SeqCst),
        None,
    )?;
    Ok(stream)
}

fn dictate(models: &Models, lang: &str, rx: &Receiver<Cmd>, target: isize) -> Res<()> {
    let started = Instant::now();
    LOST.store(false, SeqCst);
    BROKEN.store(false, SeqCst);
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("no microphone")?;
    let config = device.default_input_config()?;
    let rate = config.sample_rate().0 as usize;
    let format = config.sample_format();
    let (producer, mut consumer) = rtrb::RingBuffer::<f32>::new(rate * 10);
    let config = config.config();
    let stream = match format {
        cpal::SampleFormat::F32 => open::<f32>(&device, &config, producer)?,
        cpal::SampleFormat::I16 => open::<i16>(&device, &config, producer)?,
        cpal::SampleFormat::U16 => open::<u16>(&device, &config, producer)?,
        cpal::SampleFormat::I32 => open::<i32>(&device, &config, producer)?,
        other => return Err(format!("unsupported microphone format {other}").into()),
    };
    let mut resampler = if rate == 16_000 {
        None
    } else {
        Some(FftFixedIn::<f32>::new(rate, 16_000, 1024, 2, 1)?)
    };
    let mut session = Session::new(models, &[lang], Default::default());
    let mut delivery = Delivery::new(target);
    let mut pending: Vec<f32> = Vec::with_capacity(rate);
    let mut samples_seen = 0usize;
    stream.play()?;
    let mut stream = Some(stream);
    loop {
        let stopping = match rx.try_recv() {
            Ok(Cmd::Cancel) => return Ok(()),
            Ok(Cmd::Stop) => true,
            _ => BROKEN.load(SeqCst),
        };
        if stopping {
            stream = None; // stop capture before draining
        }
        let start = pending.len();
        while let Ok(sample) = consumer.pop() {
            pending.push(sample);
        }
        let fresh = &pending[start..];
        if !fresh.is_empty() {
            samples_seen += fresh.len();
            let rms = (fresh.iter().map(|s| s * s).sum::<f32>() / fresh.len() as f32).sqrt();
            LEVEL.store((rms * 8000.0).min(1000.0) as u32, SeqCst);
            if stream.is_some() {
                let _ = STATE.compare_exchange(PREPARING, LISTENING, SeqCst, SeqCst);
            }
        }
        let mut events = Vec::new();
        match resampler.as_mut() {
            Some(r) => {
                while pending.len() >= r.input_frames_next() {
                    let n = r.input_frames_next();
                    let out = r.process(&[&pending[..n]], None)?;
                    events.extend(session.push(&out[0]));
                    pending.drain(..n);
                }
                if stopping {
                    // Zero-pad twice so the filter's delayed tail reaches the recognizer.
                    for _ in 0..2 {
                        pending.resize(r.input_frames_next(), 0.0);
                        let out = r.process(&[&pending[..]], None)?;
                        events.extend(session.push(&out[0]));
                        pending.clear();
                    }
                }
            }
            None => {
                events.extend(session.push(&pending));
                pending.clear();
            }
        }
        for event in events {
            if let Event::Commit(words) = event {
                delivery.commit(&words);
            }
        }
        if stopping {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // Called once, after the loop, so the final words are flushed exactly once.
    for event in session.finish() {
        if let Event::Commit(words) = event {
            delivery.commit(&words);
        }
    }
    delivery.report();
    let audio_seconds = samples_seen as f64 / rate as f64;
    if audio_seconds > 0.0 {
        println!(
            "Dictation performance: {:.1}s audio in {:.1}s ({:.2}x real time).",
            audio_seconds,
            started.elapsed().as_secs_f64(),
            started.elapsed().as_secs_f64() / audio_seconds
        );
    }
    if LOST.load(SeqCst) {
        println!("WARNING: audio was lost; this transcript is incomplete.");
    }
    if BROKEN.load(SeqCst) {
        return Err("the microphone stopped".into());
    }
    Ok(())
}
