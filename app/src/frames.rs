//! Paces the popup by the desktop compositor: one frame message per screen refresh.
use std::sync::{atomic::AtomicBool, atomic::Ordering::SeqCst, Arc};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const FRAME: u32 = WM_APP + 5;

pub struct Clock {
    running: Arc<AtomicBool>,
    pending: Arc<AtomicBool>,
    thread: std::thread::Thread,
}

impl Clock {
    pub fn run(&self, on: bool) {
        self.running.store(on, SeqCst);
        if on {
            self.pending.store(false, SeqCst);
            self.thread.unpark();
        }
    }

    /// The last frame was handled; another may be posted.
    pub fn done(&self) {
        self.pending.store(false, SeqCst);
    }
}

pub fn start(window: isize) -> Clock {
    let running = Arc::new(AtomicBool::new(false));
    let pending = Arc::new(AtomicBool::new(false));
    let (run, wait) = (running.clone(), pending.clone());
    let handle = std::thread::spawn(move || loop {
        if !run.load(SeqCst) {
            std::thread::park(); // no work at all while hidden
            continue;
        }
        if unsafe { DwmFlush() } != 0 {
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        // Never queue a second frame behind an unpainted one.
        if !wait.swap(true, SeqCst) {
            unsafe { PostMessageW(window, FRAME, 0, 0) };
        }
    });
    Clock { running, pending, thread: handle.thread().clone() }
}
