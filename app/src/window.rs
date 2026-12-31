//! The painted main window, its settings controls and the tray icon.
use crate::wide;
use std::sync::{atomic::AtomicIsize, atomic::AtomicU32, atomic::Ordering::SeqCst, Mutex};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::{HiDpi::GetDpiForSystem, Shell::*, WindowsAndMessaging::*};

pub const UI: u32 = WM_APP;
const TRAY: u32 = WM_APP + 1;
pub const MIC: usize = 2;
pub const KEY: usize = 3;
pub const QUIT: usize = 4;
pub const SUSPEND: usize = 5;
pub const CANCEL: usize = 6;
const COPY: usize = 7;
const OPEN: usize = 8;
static TASKBAR: AtomicU32 = AtomicU32::new(0);
static TRAY_OK: AtomicIsize = AtomicIsize::new(0);
static HELD: Mutex<String> = Mutex::new(String::new());

/// Remembers text that could not be typed, for the tray's copy command.
pub fn keep(text: &str) {
    *HELD.lock().unwrap() = text.to_string();
}

unsafe fn copy_held(owner: HWND) {
    let text = wide(&HELD.lock().unwrap());
    if text.len() < 2 || OpenClipboard(owner) == 0 {
        return;
    }
    let memory = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2);
    let target = GlobalLock(memory) as *mut u16;
    if !target.is_null() {
        std::ptr::copy_nonoverlapping(text.as_ptr(), target, text.len());
        GlobalUnlock(memory);
        EmptyClipboard();
        SetClipboardData(13, memory as _); // CF_UNICODETEXT
    }
    CloseClipboard();
}

/// Diagnostic file. Only the first line of a message is written, so transcripts stay out.
pub fn record(line: &str) {
    use std::io::Write;
    if line.starts_with("EN heard") || line.starts_with("HI heard") {
        return;
    }
    let Some(base) = std::env::var_os("APPDATA") else { return };
    let dir = std::path::PathBuf::from(base).join("TheGardenScribe");
    let path = dir.join("app.log");
    if std::fs::metadata(&path).map_or(false, |m| m.len() > 1_000_000) {
        let _ = std::fs::rename(&path, dir.join("app.old.log"));
    }
    let _ = std::fs::create_dir_all(&dir);
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{time} {} {}", env!("CARGO_PKG_VERSION"), line.lines().next().unwrap_or(""));
    }
}

static MAIN: AtomicIsize = AtomicIsize::new(0);
static LOG_READY: AtomicIsize = AtomicIsize::new(0);
static SCRIPTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub static CHOICE: AtomicIsize = AtomicIsize::new(0);
pub const FLUSH: usize = 9;
pub const VOL: usize = 10;

/// Queues JavaScript; only the UI thread may run it.
pub fn script(code: String) {
    SCRIPTS.lock().unwrap().push(code);
    unsafe { PostMessageW(MAIN.load(SeqCst), UI, FLUSH, 0) };
}

/// Scripts waiting for a page that has finished loading.
pub fn take_scripts() -> Vec<String> {
    if LOG_READY.load(SeqCst) == 0 {
        return Vec::new();
    }
    std::mem::take(&mut *SCRIPTS.lock().unwrap())
}

pub fn from_page(message: &str) {
    let main = MAIN.load(SeqCst);
    let post = |code: usize| unsafe { PostMessageW(main, UI, code, 0) };
    match message.split_once(':') {
        Some((kind, value)) => {
            CHOICE.store(value.parse().unwrap_or(0), SeqCst);
            post(match kind {
                "mic" => MIC,
                "vol" => VOL,
                _ => KEY,
            });
        }
        None if message == "ready" => {
            LOG_READY.store(1, SeqCst);
            post(FLUSH);
        }
        None => unsafe {
            PostMessageW(main, WM_HOTKEY, 1, 0);
        },
    }
}

fn scale(v: i32) -> i32 {
    v * unsafe { GetDpiForSystem() } as i32 / 96
}

pub fn log(line: String) {
    record(&line);
    if line.starts_with("EN heard") || line.starts_with("HI heard") {
        return;
    }
    script(format!("gs.note({})", crate::web::quote(line.lines().next().unwrap_or(""))));
    if line.starts_with("NOT TYPED") || line.starts_with("Dictation failed") {
        unsafe { ShowWindow(MAIN.load(SeqCst), SW_SHOWNOACTIVATE) };
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_CLOSE => {
            if TRAY_OK.load(SeqCst) == 1 {
                ShowWindow(h, SW_HIDE);
            } else {
                PostMessageW(h, UI, QUIT, 0); // never leave a hidden app with no tray icon
            }
        }
        WM_POWERBROADCAST if w == 4 => {
            PostMessageW(h, UI, SUSPEND, 0);
        }
        TRAY if l as u32 == WM_LBUTTONUP => {
            ShowWindow(h, SW_RESTORE);
            SetForegroundWindow(h);
        }
        TRAY if l as u32 == WM_RBUTTONUP => {
            let menu = CreatePopupMenu();
            AppendMenuW(menu, MF_STRING, OPEN, wide("Open The Garden Scribe").as_ptr());
            AppendMenuW(menu, MF_STRING, CANCEL, wide("Cancel dictation").as_ptr());
            AppendMenuW(menu, MF_STRING, COPY, wide("Copy last untyped text").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(menu, MF_STRING, QUIT, wide("Exit").as_ptr());
            let mut at = POINT { x: 0, y: 0 };
            GetCursorPos(&mut at);
            SetForegroundWindow(h);
            let picked = TrackPopupMenu(menu, TPM_RETURNCMD, at.x, at.y, 0, h, std::ptr::null()) as usize;
            DestroyMenu(menu);
            PostMessageW(h, WM_NULL, 0, 0); // lets the menu close cleanly next time
            match picked {
                OPEN => {
                    ShowWindow(h, SW_RESTORE);
                }
                COPY => copy_held(h),
                0 => {}
                other => {
                    PostMessageW(h, UI, other, 0);
                }
            }
        }
        _ if m == TASKBAR.load(SeqCst) && m != 0 => {
            Shell_NotifyIconW(NIM_ADD, &tray_data(h));
        }
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}

unsafe fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = std::mem::zeroed();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY;
    data.hIcon = LoadIconW(GetModuleHandleW(std::ptr::null()), 1 as _);
    let tip = wide("The Garden Scribe");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    data
}

pub unsafe fn remove_tray(hwnd: HWND) {
    Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd));
}

pub unsafe fn create() -> HWND {
    let class = wide("GardenScribeMain");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = GetModuleHandleW(std::ptr::null());
    wc.lpszClassName = class.as_ptr();
    wc.hCursor = LoadCursorW(0, IDC_ARROW);
    wc.hIcon = LoadIconW(wc.hInstance, 1 as _);
    RegisterClassW(&wc);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut work: RECT = std::mem::zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut _, 0);
    let width = scale(1280).min(work.right - work.left - 40).min((work.bottom - work.top - 80) * 16 / 9);
    let mut r = RECT { left: 0, top: 0, right: width, bottom: width * 9 / 16 };
    AdjustWindowRectEx(&mut r, style, 0, 0);
    let hwnd = CreateWindowExW(0, class.as_ptr(), wide("The Garden Scribe").as_ptr(), style, CW_USEDEFAULT, CW_USEDEFAULT,
        r.right - r.left, r.bottom - r.top, 0, 0, wc.hInstance, std::ptr::null());
    MAIN.store(hwnd, SeqCst);
    TASKBAR.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), SeqCst);
    TRAY_OK.store(Shell_NotifyIconW(NIM_ADD, &tray_data(hwnd)) as isize, SeqCst);
    ShowWindow(hwnd, SW_SHOW);
    hwnd
}
