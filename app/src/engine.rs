//! One capture stream, resampled once, fanned out to two resident recognizers.
use crate::{deliver::{compose, Delivery, Target}, fusion::fuse, BROKEN, IDLE, LEVEL, LISTENING, LOST, PREPARING, STATE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rubato::{FftFixedIn, Resampler};
use sha2::{Digest, Sha256};
use std::sync::{atomic::Ordering::SeqCst, mpsc, Arc};
use std::{error::Error, io::Read, time::Duration};
use tinyasr::{Event, Files, Models, Session, Word};

pub type Res<T> = Result<T, Box<dyn Error>>;
pub enum Cmd {
    Start(Target, String),
    Stop,
    Cancel,
}
enum Feed {
    Begin,
    Audio(Arc<Vec<f32>>),
    End(mpsc::Sender<Vec<Word>>),
    Drain(mpsc::Sender<Vec<Word>>),
    Abort,
}
type Worker = (&'static str, mpsc::SyncSender<Feed>);

fn unpack(name: &str, hash: &str) -> Res<Vec<u8>> {
    let path = std::env::current_exe()?.with_file_name("models").join(name);
    let packed = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    if format!("{:x}", Sha256::digest(&packed)) != hash {
        return Err(format!("{name} is damaged; reinstall").into());
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&packed[..]).take(512 << 20).read_to_end(&mut out)?;
    Ok(out)
}

fn load(lang: &str) -> Res<Models> {
    let (name, hash) = if lang == "hi" {
        ("hi-mr-ur.tzf.gz", "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed")
    } else {
        ("en-es-it-pt.tzf.gz", "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20")
    };
    let asr = unpack(name, hash)?;
    let vad = unpack("silero_vad.onnx.gz", "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13")?;
    let mut models = Models::load(Files { asr: &asr, vad: &vad })?;
    if !models.langs().contains(&lang) {
        return Err(format!("{name} has no language {lang}").into());
    }
    models.set_threads(2);
    Ok(models)
}

fn collect(words: &mut Vec<Word>, events: impl IntoIterator<Item = Event>) {
    for event in events {
        if let Event::Commit(new) = event {
            words.extend(new);
        }
    }
}

fn worker(lang: &'static str, rx: mpsc::Receiver<Feed>, ready: mpsc::Sender<(&'static str, Option<String>)>) {
    let models = match load(lang) {
        Ok(m) => {
            let _ = ready.send((lang, None));
            m
        }
        Err(e) => {
            let _ = ready.send((lang, Some(e.to_string())));
            return;
        }
    };
    drop(ready); // or start-up waits for this sender forever
    while let Ok(feed) = rx.recv() {
        if !matches!(feed, Feed::Begin) {
            continue;
        }
        let mut session = Session::new(&models, &[lang], Default::default());
        let mut words = Vec::new();
        for feed in rx.iter() {
            match feed {
                Feed::Audio(audio) => collect(&mut words, session.push(&audio)),
                Feed::Drain(reply) => {
                    let _ = reply.send(std::mem::take(&mut words));
                }
                Feed::End(reply) => {
                    collect(&mut words, session.finish());
                    let _ = reply.send(words);
                    break;
                }
                Feed::Begin | Feed::Abort => break,
            }
        }
    }
}

fn spawn_workers() -> Res<Vec<Worker>> {
    let (ready_tx, ready_rx) = mpsc::channel();
    let mut workers: Vec<Worker> = Vec::new();
    for lang in ["en", "hi"] {
        let (tx, feed) = mpsc::sync_channel(6000); // bounded: about a minute of backlog
        let ready = ready_tx.clone();
        std::thread::spawn(move || worker(lang, feed, ready));
        workers.push((lang, tx));
    }
    drop(ready_tx);
    let mut answered = 0;
    for (lang, error) in ready_rx {
        if let Some(e) = error {
            return Err(format!("{lang} model failed, bilingual mode is not ready: {e}").into());
        }
        answered += 1;
        say!("{lang} model: ready");
    }
    if answered != 2 {
        return Err("a model worker stopped while loading".into());
    }
    Ok(workers)
}

fn finish(workers: &[Worker]) -> Res<(Vec<Word>, Vec<Word>)> {
    let (mut english, mut hindi) = (Vec::new(), Vec::new());
    for (lang, tx) in workers {
        let (reply, result) = mpsc::channel();
        tx.send(Feed::End(reply))?;
        let words = result.recv_timeout(Duration::from_secs(120))?;
        *(if *lang == "en" { &mut english } else { &mut hindi }) = words;
    }
    Ok((english, hindi))
}

/// Moves newly committed words into the buffers; true if there were any.
fn drain(workers: &[Worker], english: &mut Vec<Word>, hindi: &mut Vec<Word>) -> Res<bool> {
    let mut any = false;
    for (lang, tx) in workers {
        let (reply, result) = mpsc::channel();
        tx.send(Feed::Drain(reply))?;
        let words = result.recv_timeout(Duration::from_secs(120))?;
        any |= !words.is_empty();
        if *lang == "en" { english.extend(words) } else { hindi.extend(words) }
    }
    Ok(any)
}

fn merge(english: Vec<Word>, hindi: Vec<Word>) -> Vec<Word> {
    let listed = std::env::var("APPDATA").map(|d| format!("{d}\\TheGardenScribe\\vocabulary.txt")).unwrap_or_default();
    let vocabulary: Vec<String> =
        std::fs::read_to_string(listed).unwrap_or_default().split_whitespace().map(str::to_lowercase).collect();
    fuse(english, hindi, &vocabulary)
}

fn show(words: &[Word]) {
    let text = compose(words, &mut false);
    if !text.is_empty() {
        crate::window::script(format!("gs.final({})", crate::web::quote(&text)));
    }
}

fn make_resampler(rate: usize) -> Res<Option<FftFixedIn<f32>>> {
    Ok(if rate == 16_000 { None } else { Some(FftFixedIn::<f32>::new(rate, 16_000, 1024, 2, 1)?) })
}

/// Converts what is pending to 16 kHz; `flush` pads out the filter's delayed tail.
fn resample(resampler: &mut Option<FftFixedIn<f32>>, pending: &mut Vec<f32>, flush: bool) -> Res<Vec<f32>> {
    let mut ready = Vec::new();
    match resampler.as_mut() {
        Some(r) => {
            while pending.len() >= r.input_frames_next() {
                let n = r.input_frames_next();
                ready.extend_from_slice(&r.process(&[&pending[..n]], None)?[0]);
                pending.drain(..n);
            }
            if flush {
                for _ in 0..2 {
                    pending.resize(r.input_frames_next(), 0.0);
                    ready.extend_from_slice(&r.process(&[&pending[..]], None)?[0]);
                    pending.clear();
                }
            }
        }
        None => ready.append(pending),
    }
    Ok(ready)
}

/// Self-test: load both models, then run a WAV file through the live resampler, workers and fusion.
pub fn transcribe_fixture(path: Option<&str>) -> Res<Option<(String, String, String)>> {
    let workers = spawn_workers()?;
    let Some(path) = path else { return Ok(None) };
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    if spec.channels != 1 || spec.bits_per_sample != 16 {
        return Err("fixture must be mono 16-bit WAV".into());
    }
    let samples = reader.samples::<i16>().collect::<Result<Vec<_>, _>>()?;
    let audio: Vec<f32> = samples.iter().map(|&s| s as f32 / 32768.0).collect();
    let mut resampler = make_resampler(spec.sample_rate as usize)?;
    for w in &workers {
        w.1.send(Feed::Begin)?;
    }
    let mut pending = Vec::new();
    let mut chunks = audio.chunks(480).peekable();
    while let Some(chunk) = chunks.next() {
        pending.extend_from_slice(chunk);
        let ready = Arc::new(resample(&mut resampler, &mut pending, chunks.peek().is_none())?);
        for w in &workers {
            w.1.send(Feed::Audio(ready.clone()))?;
        }
    }
    let (english, hindi) = finish(&workers)?;
    let en = compose(&english, &mut false);
    let hi = compose(&hindi, &mut false);
    let fused = compose(&fuse(english, hindi, &[]), &mut false);
    Ok(Some((en, hi, fused)))
}

pub fn run(rx: mpsc::Receiver<Cmd>) -> Res<()> {
    let workers = spawn_workers()?;
    STATE.store(IDLE, SeqCst);
    say!("Ready. Click into a text field and press the shortcut.");
    for cmd in &rx {
        if let Cmd::Start(target, mic) = cmd {
            if let Err(e) = dictate(&workers, &rx, target, &mic) {
                for w in &workers {
                    let _ = w.1.send(Feed::Abort);
                }
                crate::OUTCOME.store(3, SeqCst);
                say!("Dictation failed: {e}");
            }
            STATE.store(IDLE, SeqCst);
        }
    }
    Ok(())
}

fn open<T>(device: &cpal::Device, config: &cpal::StreamConfig, mut out: rtrb::Producer<f32>) -> Res<cpal::Stream>
where
    T: cpal::SizedSample + 'static,
    f32: cpal::FromSample<T>,
{
    let channels = config.channels as usize;
    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            for frame in data.chunks_exact(channels) {
                let sum: f32 = frame.iter().map(|&s| <f32 as cpal::FromSample<T>>::from_sample_(s)).sum();
                let mono = sum / channels as f32;
                let mono = if mono.is_finite() { mono.clamp(-1.0, 1.0) } else { 0.0 };
                if out.push(mono).is_err() {
                    LOST.store(true, SeqCst);
                }
            }
        },
        |_| BROKEN.store(true, SeqCst),
        None,
    )?;
    Ok(stream)
}

fn dictate(workers: &[Worker], rx: &mpsc::Receiver<Cmd>, target: Target, mic: &str) -> Res<()> {
    let started = std::time::Instant::now();
    let mut samples_seen = 0usize;
    LOST.store(false, SeqCst);
    BROKEN.store(false, SeqCst);
    // Looked up every time, so a reconnected microphone is found again.
    let host = cpal::default_host();
    let chosen = host.input_devices()?.find(|d| d.name().map(|n| n == mic).unwrap_or(false));
    if chosen.is_none() && !mic.is_empty() && mic != "Default microphone" {
        say!("{mic} is not connected; using the default microphone.");
    }
    let device = chosen.or_else(|| host.default_input_device()).ok_or("no microphone")?;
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
    let mut resampler = make_resampler(rate)?;
    for w in workers {
        let _ = w.1.send(Feed::Begin);
    }
    let mut delivery = Delivery::new(target);
    let mut pending: Vec<f32> = Vec::with_capacity(rate);
    stream.play()?;
    let mut stream = Some(stream);
    let (mut english, mut hindi) = (Vec::new(), Vec::new());
    let (mut polled, mut heard) = (std::time::Instant::now(), std::time::Instant::now());
    loop {
        let stopping = match rx.try_recv() {
            Ok(Cmd::Cancel) => {
                for w in workers {
                    let _ = w.1.send(Feed::Abort);
                }
                return Ok(());
            }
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
        if samples_seen == 0 && started.elapsed() > Duration::from_secs(3) {
            return Err("the microphone sent no audio; check Windows microphone permission".into());
        }
        let ready = resample(&mut resampler, &mut pending, stopping)?;
        if !ready.is_empty() {
            let shared = Arc::new(ready); // both workers receive the same samples
            for w in workers {
                if w.1.try_send(Feed::Audio(shared.clone())).is_err() {
                    LOST.store(true, SeqCst);
                }
            }
        }
        // Type each phrase once the recognizers have been quiet for a moment.
        if !stopping && polled.elapsed() > Duration::from_millis(300) {
            polled = std::time::Instant::now();
            if drain(workers, &mut english, &mut hindi)? {
                heard = polled;
            }
            let waiting = !english.is_empty() || !hindi.is_empty();
            if waiting && heard.elapsed() > Duration::from_millis(1100) && !LOST.load(SeqCst) {
                let words = merge(std::mem::take(&mut english), std::mem::take(&mut hindi));
                show(&words);
                delivery.commit(&words);
            }
        }
        if stopping {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (english_rest, hindi_rest) = finish(workers)?;
    english.extend(english_rest);
    hindi.extend(hindi_rest);
    say!("EN heard: {}", compose(&english, &mut false));
    say!("HI heard: {}", compose(&hindi, &mut false));
    let merged = merge(english, hindi);
    if matches!(rx.try_recv(), Ok(Cmd::Cancel)) {
        return Ok(()); // cancelled while processing
    }
    let merged = fuse(english, hindi, &vocabulary);
    if LOST.load(SeqCst) {
        say!("NOT TYPED, audio was lost so the text is incomplete:\n{}", compose(&merged, &mut false));
        crate::window::keep(&compose(&merged, &mut false));
        return Ok(());
    }
    show(&merged);
    delivery.commit(&merged);
    delivery.report();
    let audio = samples_seen as f64 / rate as f64;
    if audio > 0.0 {
        let total = started.elapsed().as_secs_f64();
        say!("Dictation performance: {audio:.1}s audio in {total:.1}s ({:.2}x real time).", total / audio);
    }
    if LOST.load(SeqCst) {
        say!("WARNING: audio was lost; this transcript is incomplete.");
    }
    if BROKEN.load(SeqCst) {
        return Err("the microphone stopped".into());
    }
    Ok(())
}
