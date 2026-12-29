//! Proof gate. Usage: garden-proof <models-dir> <english.wav> [hindi.wav]
use sha2::{Digest, Sha256};
use std::{error::Error, io::Read, path::Path, time::Instant};
use tinyasr::{Event, Files, Models, Session, SAMPLE_RATE};

type Res<T> = Result<T, Box<dyn Error>>;

fn unpack(dir: &str, name: &str, hash: &str) -> Res<Vec<u8>> {
    let packed = std::fs::read(Path::new(dir).join(name))?;
    if format!("{:x}", Sha256::digest(&packed)) != hash {
        return Err(format!("{name}: SHA-256 mismatch").into());
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&packed[..]).read_to_end(&mut out)?;
    Ok(out)
}

fn wav(path: &str) -> Res<Vec<f32>> {
    let mut r = hound::WavReader::open(path)?;
    let s = r.spec();
    if s.sample_rate != SAMPLE_RATE || s.channels != 1 || s.bits_per_sample != 16 {
        return Err("test WAV must be 16 kHz mono 16-bit".into());
    }
    let samples: Result<Vec<i16>, _> = r.samples::<i16>().collect();
    Ok(samples?.iter().map(|&v| v as f32 / 32768.0).collect())
}

/// One whole session: (committed text, number of partial updates).
fn transcribe(models: &Models, lang: &str, audio: &[f32]) -> (String, usize) {
    let mut session = Session::new(models, &[lang], Default::default());
    let mut events = Vec::new();
    for chunk in audio.chunks(1600) {
        events.extend(session.push(chunk));
    }
    events.extend(session.finish());
    let (mut text, mut partials) = (String::new(), 0);
    for event in events {
        match event {
            Event::Commit(words) => {
                for w in words {
                    if !w.join && !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(w.text.trim());
                }
            }
            Event::Partial { .. } => partials += 1,
            _ => {}
        }
    }
    (text, partials)
}

fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return Err("usage: garden-proof <models-dir> <english.wav> [hindi.wav]".into());
    }
    let dir = &args[1];
    let vad = unpack(dir, "silero_vad.onnx.gz",
        "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13")?;
    let packs = [
        ("en", "en-es-it-pt.tzf.gz", "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", Some(&args[2])),
        ("hi", "hi-mr-ur.tzf.gz", "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed", args.get(3)),
    ];
    // One pack per loop turn, so the old model is dropped before the next loads.
    for (lang, file, hash, clip) in packs {
        let start = Instant::now();
        let asr = unpack(dir, file, hash)?;
        let mut models = Models::load(Files { asr: &asr, vad: &vad })?;
        models.set_threads(2);
        println!("[{lang}] loaded in {:?}; languages {:?}", start.elapsed(), models.langs());
        if !models.langs().contains(&lang) {
            return Err(format!("{file} has no language {lang}").into());
        }
        let audio = match clip {
            Some(path) => wav(path)?,
            None => vec![0.0; SAMPLE_RATE as usize * 2],
        };
        let start = Instant::now();
        let (text, partials) = transcribe(&models, lang, &audio);
        let seconds = audio.len() as f32 / SAMPLE_RATE as f32;
        println!("[{lang}] {seconds:.1}s audio in {:?}, {partials} partials: {text:?}", start.elapsed());
        if clip.is_some() && text.is_empty() {
            return Err(format!("[{lang}] speech gave no committed text").into());
        }
        if lang == "en" && clip.is_some() {
            let norm = |s: &str| -> Vec<String> {
                s.split_whitespace().map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()).collect()
            };
            let got = norm(&text);
            let expected = norm("Please open the garden window");
            // Tolerance: one of the five words may be wrong or missing.
            let hits = expected.iter().filter(|w| got.contains(w)).count();
            if hits + 1 < expected.len() || got.len() > expected.len() + 1 {
                return Err(format!("English output too far from the expected phrase: {text:?}").into());
            }
        }
        for round in 0..20 {
            if transcribe(&models, lang, &audio).0 != text {
                return Err(format!("[{lang}] session {round} gave different text").into());
            }
        }
        println!("[{lang}] 20 repeat sessions matched");
    }
    println!("PROOF PASSED");
    Ok(())
}
