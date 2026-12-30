#![cfg_attr(not(test), windows_subsystem = "windows")]

macro_rules! say {
    ($($t:tt)*) => { crate::window::log(format!($($t)*)) };
}

mod brooch;
mod deliver;
mod engine;
mod fusion;
mod selftest;
mod window;

use cpal::traits::{DeviceTrait, HostTrait};

use engine::Cmd;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const IDLE: u32 = 0;
pub const PREPARING: u32 = 1;
pub const LISTENING: u32 = 2;
pub const FINALIZING: u32 = 3;
pub const LOADING: u32 = 4; // until both models have answered
pub static STATE: AtomicU32 = AtomicU32::new(LOADING);
pub static LEVEL: AtomicU32 = AtomicU32::new(0);
pub static LOST: AtomicBool = AtomicBool::new(false);
pub static BROKEN: AtomicBool = AtomicBool::new(false);

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn message(text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("The Garden Scribe").as_ptr(), flags) }
}

fn setting(name: &str) -> std::path::PathBuf {
    let base = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
    base.join("TheGardenScribe").join(name)
}

fn read(name: &str) -> String {
    std::fs::read_to_string(setting(name)).unwrap_or_default()
}

fn save(name: &str, value: &str) {
    let (file, tmp) = (setting(name), setting("settings.tmp"));
    let done = std::fs::create_dir_all(file.parent().unwrap())
        .and_then(|_| std::fs::write(&tmp, value))
        .and_then(|_| std::fs::rename(&tmp, &file));
    if let Err(e) = done {
        say!("Could not save a setting: {e}");
    }
}

const KEYS: [(&str, u32); 3] = [
    ("Alt+Space", MOD_ALT),
    ("Ctrl+Alt+Space", MOD_CONTROL | MOD_ALT),
    ("Ctrl+Shift+Space", MOD_CONTROL | MOD_SHIFT),
];

unsafe fn bind(index: usize) -> bool {
    let (name, modifiers) = KEYS[index];
    UnregisterHotKey(0, 1);
    if RegisterHotKey(0, 1, modifiers | MOD_NOREPEAT, VK_SPACE as u32) == 0 {
        say!("{name} is used by another program. Choose another shortcut.");
    } else {
        say!("Shortcut: {name}");
        save("key.txt", &index.to_string());
        return true;
    }
    false
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        std::process::exit(selftest::run(&args));
    }
    std::panic::set_hook(Box::new(|info| {
        window::record(&format!("panic: {}", info.to_string().replace('\n', " ")));
        message(&info.to_string(), MB_ICONERROR);
    }));
    unsafe {
        CreateMutexW(std::ptr::null(), 0, wide("Local\\TheGardenScribe").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let old = FindWindowW(wide("GardenScribeMain").as_ptr(), std::ptr::null());
            ShowWindow(old, SW_SHOW);
            SetForegroundWindow(old);
            return;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let main = window::create();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if let Err(e) = engine::run(rx) {
                message(&format!("Could not start: {e}"), MB_ICONERROR);
                std::process::exit(1);
            }
        });
        let hwnd = brooch::create();
        if main == 0 || hwnd == 0 {
            message("Windows could not create the app's windows.", MB_ICONERROR);
            return;
        }
        let mut mics = vec!["Default microphone".to_string()];
        if let Ok(devices) = cpal::default_host().input_devices() {
            mics.extend(devices.filter_map(|d| d.name().ok()));
        }
        let mic_index = mics.iter().position(|m| *m == read("mic.txt")).unwrap_or(0);
        let key_index = read("key.txt").parse::<usize>().unwrap_or(0).min(2);
        let mic_box = window::combo(main, window::MIC, 230, 420, &mics, mic_index);
        let key_box = window::combo(main, window::KEY, 670, 210, &KEYS.map(|k| k.0.to_string()), key_index);
        if !bind(key_index) && bind(1) {
            SendMessageW(key_box, CB_SETCURSEL, 1, 0);
            save("key.txt", &key_index.to_string()); // keep the preference for next time
        }
        let (mut monitor, mut alpha, mut level, mut phase) = (0, 0u8, 0.0f32, 0.0f32);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            let state = STATE.load(SeqCst);
            let click = msg.hwnd == hwnd && msg.message == WM_LBUTTONUP;
            if msg.message == WM_HOTKEY {
                deliver::mask_alt();
                if state == LOADING {
                    say!("Still loading the models…");
                }
            }
            if msg.message == WM_HOTKEY && state == IDLE {
                let target = GetForegroundWindow();
                monitor = MonitorFromWindow(target, MONITOR_DEFAULTTONEAREST);
                (alpha, level) = (0, 0.0);
                STATE.store(PREPARING, SeqCst);
                // Dictating inside our own window shows the words in the log instead of typing them.
                let target = if target == main { 0 } else { target };
                let _ = tx.send(Cmd::Start(deliver::Target::capture(target), mics[window::selected(mic_box)].clone()));
                SetTimer(hwnd, 1, 33, None);
            } else if (msg.message == WM_HOTKEY || click) && (state == PREPARING || state == LISTENING) {
                STATE.store(FINALIZING, SeqCst);
                let _ = tx.send(Cmd::Stop);
            } else if msg.hwnd == hwnd && msg.message == WM_RBUTTONUP && state != IDLE {
                let _ = tx.send(Cmd::Cancel);
            } else if msg.message == WM_TIMER {
                if state == IDLE {
                    KillTimer(hwnd, 1);
                    ShowWindow(hwnd, SW_HIDE);
                } else if state == LISTENING || (state == FINALIZING && alpha > 0) {
                    // A negative level tells the brooch it is processing, not listening.
                    let target = if state == LISTENING { LEVEL.load(SeqCst) as f32 / 1000.0 } else { -1.0 };
                    level += (target - level) * if target > level { 0.5 } else { 0.15 };
                    alpha = alpha.saturating_add(50);
                    phase += 0.2;
                    brooch::paint(hwnd, monitor, level, phase, alpha);
                }
            }
            if msg.hwnd == main && msg.message == window::UI {
                match msg.wParam {
                    window::MIC => save("mic.txt", &mics[window::selected(mic_box)]),
                    window::KEY => {
                        let previous = read("key.txt").parse::<usize>().unwrap_or(0).min(2);
                        if !bind(window::selected(key_box)) && bind(previous) {
                            SendMessageW(key_box, CB_SETCURSEL, previous, 0);
                        }
                    }
                    window::SUSPEND => {
                        let _ = tx.send(Cmd::Cancel);
                    }
                    window::CANCEL => {
                        let _ = tx.send(Cmd::Cancel);
                    }
                    window::QUIT => {
                        window::remove_tray(main);
                        PostQuitMessage(0);
                    }
                    _ => {}
                }
            }
            if IsDialogMessageW(main, &msg) == 0 {
                DispatchMessageW(&msg);
            }
        }
        UnregisterHotKey(0, 1);
    }
}
