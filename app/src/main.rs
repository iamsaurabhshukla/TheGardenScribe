#![cfg_attr(not(test), windows_subsystem = "windows")]

macro_rules! say {
    ($($t:tt)*) => { crate::window::log(format!($($t)*)) };
}

mod brooch;
mod deliver;
mod engine;
mod fusion;
mod selftest;
mod frames;
mod sound;
mod web;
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

/// How the current dictation ended: 1 success, 2 cancelled, 3 error.
pub static OUTCOME: AtomicU32 = AtomicU32::new(1);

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
            ShowWindow(old, SW_RESTORE);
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
        let mut mic_choice = mic_index;
        let _page = match web::create(main, &mics, mic_index, &KEYS.map(|k| k.0), key_index, read("volume.txt").parse().unwrap_or(2)) {
            Ok(page) => page,
            Err(e) => {
                message(&format!("The window needs Microsoft Edge WebView2: {e}"), MB_ICONERROR);
                return;
            }
        };
        if !bind(key_index) && bind(1) {
            save("key.txt", &key_index.to_string()); // keep the preference for next time
        }
        let (mut monitor, mut alpha, mut level, mut phase) = (0, 0u8, 0.0f32, 0.0f32);
        let mut msg: MSG = std::mem::zeroed();
        let mut since = std::time::Instant::now();
        let (mut fade, mut last, mut sent) = (0.0f32, since, since);
        let clock = frames::start(hwnd);
        let mut ended: Option<std::time::Instant> = None;
        sound::VOLUME.store(read("volume.txt").parse().unwrap_or(2), SeqCst);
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
                (alpha, level, fade) = (0, 0.0, 0.0);
                last = std::time::Instant::now();
                STATE.store(PREPARING, SeqCst);
                sound::play(sound::START);
                OUTCOME.store(1, SeqCst);
                ended = None;
                since = std::time::Instant::now();
                window::script("gs.state('listening')".into());
                // Dictating inside our own window shows the words in the log instead of typing them.
                let target = if target == main { 0 } else { target };
                let _ = tx.send(Cmd::Start(deliver::Target::capture(target), mics[mic_choice].clone()));
                clock.run(true);
            } else if (msg.message == WM_HOTKEY || click) && (state == PREPARING || state == LISTENING) {
                STATE.store(FINALIZING, SeqCst);
                sound::play(sound::PROCESSING);
                let _ = tx.send(Cmd::Stop);
            } else if msg.hwnd == hwnd && msg.message == WM_RBUTTONUP && state != IDLE {
                OUTCOME.store(2, SeqCst);
                let _ = tx.send(Cmd::Cancel);
            } else if msg.hwnd == hwnd && msg.message == frames::FRAME {
                clock.done();
                // Everything advances by elapsed time, so 60, 120 and 144 Hz look alike.
                let dt = last.elapsed().as_secs_f32().min(0.05);
                last = std::time::Instant::now();
                phase = since.elapsed().as_secs_f32() * 6.0;
                if state == IDLE {
                    let outcome = OUTCOME.load(SeqCst);
                    let age = ended.get_or_insert_with(|| {
                        sound::play(match outcome {
                            2 => sound::CANCEL,
                            3 => sound::ERROR,
                            _ => sound::SUCCESS,
                        });
                        std::time::Instant::now()
                    });
                    let age = age.elapsed().as_secs_f32();
                    // Success and error glow briefly before fading; cancel leaves at once.
                    if outcome == 2 || age > 0.7 {
                        fade -= dt / 0.25;
                    }
                    alpha = (fade.clamp(0.0, 1.0) * 255.0) as u8;
                    if alpha == 0 {
                        clock.run(false);
                        ShowWindow(hwnd, SW_HIDE);
                        window::script("gs.state('idle')".into());
                    } else {
                        brooch::paint(hwnd, monitor, 0.0, phase, alpha, (outcome, age));
                    }
                } else if state != LOADING {
                    let target = if state == LISTENING { (LEVEL.load(SeqCst) as f32 / 1000.0).sqrt() } else { -1.0 };
                    let rate = if target > level { 22.0 } else { 6.0 };
                    level += (target - level) * (1.0 - (-dt * rate).exp());
                    fade = (fade + dt / 0.18).min(1.0);
                    alpha = (fade * 255.0) as u8;
                    brooch::paint(hwnd, monitor, level, phase, alpha, (0, 0.0));
                    if IsWindowVisible(main) != 0 && sent.elapsed().as_millis() >= 33 {
                        sent = std::time::Instant::now();
                        window::script(format!("gs.level({level:.2})"));
                    }
                }
            }
            if msg.hwnd == main && msg.message == window::UI {
                match msg.wParam {
                    window::MIC => {
                        mic_choice = (window::CHOICE.load(SeqCst).max(0) as usize).min(mics.len() - 1);
                        save("mic.txt", &mics[mic_choice]);
                    }
                    window::VOL => {
                        let volume = (window::CHOICE.load(SeqCst).max(0) as usize).min(3);
                        sound::VOLUME.store(volume, SeqCst);
                        save("volume.txt", &volume.to_string());
                        sound::play(sound::SUCCESS);
                    }
                    window::KEY => {
                        let previous = read("key.txt").parse::<usize>().unwrap_or(0).min(2);
                        let next = (window::CHOICE.load(SeqCst).max(0) as usize).min(2);
                        if !bind(next) {
                            bind(previous);
                        }
                    }
                    window::FLUSH => {
                        for code in window::take_scripts() {
                            let _ = _page.evaluate_script(&code);
                        }
                    }
                    window::SUSPEND => {
                        OUTCOME.store(2, SeqCst);
                let _ = tx.send(Cmd::Cancel);
                    }
                    window::CANCEL => {
                        OUTCOME.store(2, SeqCst);
                let _ = tx.send(Cmd::Cancel);
                    }
                    window::QUIT => {
                        window::remove_tray(main);
                        PostQuitMessage(0);
                    }
                    _ => {}
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnregisterHotKey(0, 1);
    }
}
