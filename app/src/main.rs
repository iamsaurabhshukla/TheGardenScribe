mod brooch;
mod deliver;
mod engine;

use engine::Cmd;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::{Console::SetConsoleOutputCP, Threading::CreateMutexW};
use windows_sys::Win32::UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const IDLE: u32 = 0;
pub const PREPARING: u32 = 1;
pub const LISTENING: u32 = 2;
pub const FINALIZING: u32 = 3;
pub const LOADING: u32 = 4;
pub static STATE: AtomicU32 = AtomicU32::new(LOADING);
pub static LEVEL: AtomicU32 = AtomicU32::new(0);
pub static LOST: AtomicBool = AtomicBool::new(false);
pub static BROKEN: AtomicBool = AtomicBool::new(false);

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn message(text: &str, flags: u32) -> i32 {
    unsafe {
        MessageBoxW(
            0,
            wide(text).as_ptr(),
            wide("The Garden Scribe").as_ptr(),
            flags,
        )
    }
}

fn language() -> String {
    let dir = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join("TheGardenScribe");
    let file = dir.join("language.txt");
    if !std::env::args().any(|a| a == "--choose") {
        if let Ok(saved) = std::fs::read_to_string(&file) {
            if saved == "hi" || saved == "en" {
                return saved;
            }
        }
    }
    let answer = message(
        "Will you speak Hindi (हिन्दी)?\n\nYes = Hindi    No = English",
        MB_YESNO,
    );
    let lang = if answer == IDYES { "hi" } else { "en" };
    let tmp = dir.join("language.tmp");
    let saved = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&tmp, lang))
        .and_then(|_| std::fs::rename(&tmp, &file));
    if let Err(e) = saved {
        println!("Could not save the language: {e}");
    }
    lang.into()
}

fn main() {
    unsafe {
        CreateMutexW(std::ptr::null(), 0, wide("Local\\TheGardenScribe").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            message("The Garden Scribe is already running.", MB_OK);
            return;
        }
        SetConsoleOutputCP(65001);
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let lang = language();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if let Err(e) = engine::run(lang, rx) {
                message(&format!("Could not start: {e}"), MB_ICONERROR);
                std::process::exit(1);
            }
        });
        if RegisterHotKey(0, 1, MOD_ALT | MOD_NOREPEAT, VK_SPACE as u32) == 0 {
            if RegisterHotKey(0, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE as u32) == 0 {
                message("Alt+Space and Ctrl+Alt+Space are both taken.", MB_ICONERROR);
                return;
            }
            println!("Alt+Space is taken: use Ctrl+Alt+Space.");
        }
        let hwnd = brooch::create();
        let (mut monitor, mut alpha, mut level, mut phase) = (0, 0u8, 0.0f32, 0.0f32);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            let state = STATE.load(SeqCst);
            let click = msg.hwnd == hwnd && msg.message == WM_LBUTTONUP;
            if msg.message == WM_HOTKEY && state == IDLE {
                let target = GetForegroundWindow();
                monitor = MonitorFromWindow(target, MONITOR_DEFAULTTONEAREST);
                (alpha, level) = (0, 0.0);
                STATE.store(PREPARING, SeqCst);
                let _ = tx.send(Cmd::Start(target));
                SetTimer(hwnd, 1, 33, None);
            } else if (msg.message == WM_HOTKEY || click)
                && (state == PREPARING || state == LISTENING)
            {
                STATE.store(FINALIZING, SeqCst);
                let _ = tx.send(Cmd::Stop);
            } else if msg.hwnd == hwnd && msg.message == WM_RBUTTONUP && state != IDLE {
                let _ = tx.send(Cmd::Cancel);
            } else if msg.message == WM_TIMER {
                if state == IDLE {
                    KillTimer(hwnd, 1);
                    ShowWindow(hwnd, SW_HIDE);
                } else if state == LISTENING || (state == FINALIZING && alpha > 0) {
                    let target = if state == LISTENING {
                        LEVEL.load(SeqCst) as f32 / 1000.0
                    } else {
                        0.0
                    };
                    level += (target - level) * if target > level { 0.5 } else { 0.15 };
                    alpha = alpha.saturating_add(50);
                    phase += 0.2;
                    brooch::paint(hwnd, monitor, level, phase, alpha);
                }
            }
            DispatchMessageW(&msg);
        }
        UnregisterHotKey(0, 1);
    }
}
