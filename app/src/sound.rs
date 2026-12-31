//! Local bell sounds. A new sound replaces the previous one, so they never pile up.
use std::sync::{atomic::AtomicUsize, atomic::Ordering::SeqCst, OnceLock};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

/// 0 = mute, then soft, medium, full.
pub static VOLUME: AtomicUsize = AtomicUsize::new(2);
pub const START: usize = 0;
pub const PROCESSING: usize = 1;
pub const SUCCESS: usize = 2;
pub const CANCEL: usize = 3;
pub const ERROR: usize = 4;

const RAW: [&[u8]; 5] = [
    include_bytes!("../art/start.wav"),
    include_bytes!("../art/processing.wav"),
    include_bytes!("../art/success.wav"),
    include_bytes!("../art/cancel.wav"),
    include_bytes!("../art/error.wav"),
];

fn scaled(wav: &[u8], gain: f32) -> Vec<u8> {
    let mut out = wav.to_vec();
    for sample in out[44..].chunks_exact_mut(2) {
        let value = (i16::from_le_bytes([sample[0], sample[1]]) as f32 * gain) as i16;
        sample.copy_from_slice(&value.to_le_bytes());
    }
    out
}

pub fn play(kind: usize) {
    static SCALED: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    let volume = VOLUME.load(SeqCst).min(3);
    if volume == 0 {
        return;
    }
    let all = SCALED.get_or_init(|| {
        [0.3f32, 0.6, 1.0].iter().flat_map(|&gain| RAW.iter().map(move |wav| scaled(wav, gain))).collect()
    });
    // The buffers are static, as asynchronous playback requires.
    let wav = &all[(volume - 1) * 5 + kind];
    unsafe { PlaySoundW(wav.as_ptr() as *const u16, 0, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
}
