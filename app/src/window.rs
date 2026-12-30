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
static EDIT: AtomicIsize = AtomicIsize::new(0);
static LOG: Mutex<String> = Mutex::new(String::new());
const GARDEN: &[u8] = include_bytes!("../art/garden.bgra");
const BROOCH: &[u8] = include_bytes!("../art/225.bgra");

fn scale(v: i32) -> i32 {
    v * unsafe { GetDpiForSystem() } as i32 / 96
}

pub fn log(line: String) {
    record(&line);
    let text = {
        let mut all = LOG.lock().unwrap();
        all.push_str(&line.replace('\n', "\r\n"));
        all.push_str("\r\n");
        if all.len() > 20_000 {
            let mut cut = all.len() - 15_000;
            while !all.is_char_boundary(cut) {
                cut += 1;
            }
            all.drain(..cut);
        }
        all.clone()
    }; // unlocked before talking to the window, to avoid a cross-thread deadlock
    unsafe {
        SetWindowTextW(EDIT.load(SeqCst), wide(&text).as_ptr());
        SendMessageW(EDIT.load(SeqCst), WM_VSCROLL, 7, 0); // 7 = SB_BOTTOM
        if line.starts_with("NOT TYPED") || line.starts_with("Dictation failed") {
            ShowWindow(MAIN.load(SeqCst), SW_SHOWNOACTIVATE);
        }
    }
}

unsafe fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    SetStretchBltMode(dc, HALFTONE);
    let bg = bitmap_info(960, 600);
    StretchDIBits(dc, 0, 0, scale(960), scale(600), 0, 0, 960, 600, GARDEN.as_ptr() as _, &bg, DIB_RGB_COLORS, SRCCOPY);
    let memory = CreateCompatibleDC(dc);
    let info = bitmap_info(225, 176);
    let mut bits = std::ptr::null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, 0, 0);
    if bitmap != 0 {
        std::ptr::copy_nonoverlapping(BROOCH.as_ptr(), bits as *mut u8, BROOCH.len());
        let old = SelectObject(memory, bitmap);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        GdiAlphaBlend(dc, scale(367), scale(130), scale(225), scale(176), memory, 0, 0, 225, 176, blend);
        SelectObject(memory, old);
        DeleteObject(bitmap);
    }
    DeleteDC(memory);
    EndPaint(hwnd, &ps);
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_PAINT => paint(h),
        WM_CLOSE => {
            if TRAY_OK.load(SeqCst) == 1 {
                ShowWindow(h, SW_HIDE);
            } else {
                PostMessageW(h, UI, QUIT, 0); // never leave a hidden app with no tray icon
            }
        }
        WM_COMMAND if (w >> 16) as u32 == CBN_SELCHANGE => {
            PostMessageW(h, UI, w & 0xffff, 0);
        }
        WM_POWERBROADCAST if w == 4 => {
            PostMessageW(h, UI, SUSPEND, 0);
        }
        TRAY if l as u32 == WM_LBUTTONUP => {
            ShowWindow(h, SW_SHOW);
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
            match picked {
                OPEN => {
                    ShowWindow(h, SW_SHOW);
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

unsafe fn child(parent: HWND, class: &str, style: u32, area: [i32; 4], id: usize) -> HWND {
    let [x, y, w, h] = area.map(scale);
    let hwnd = CreateWindowExW(0, wide(class).as_ptr(), std::ptr::null(), WS_CHILD | WS_VISIBLE | WS_TABSTOP | style,
        x, y, w, h, parent, id as isize, GetModuleHandleW(std::ptr::null()), std::ptr::null());
    let font = CreateFontW(-scale(17), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Garamond").as_ptr());
    SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
    hwnd
}

pub unsafe fn combo(parent: HWND, id: usize, x: i32, w: i32, items: &[String], selected: usize) -> HWND {
    let hwnd = child(parent, "COMBOBOX", CBS_DROPDOWNLIST as u32 | WS_VSCROLL, [x, 540, w, 220], id);
    for item in items {
        SendMessageW(hwnd, CB_ADDSTRING, 0, wide(item).as_ptr() as LPARAM);
    }
    SendMessageW(hwnd, CB_SETCURSEL, selected, 0);
    hwnd
}

pub unsafe fn selected(combo: HWND) -> usize {
    SendMessageW(combo, CB_GETCURSEL, 0, 0).max(0) as usize
}

unsafe fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = std::mem::zeroed();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY;
    data.hIcon = LoadIconW(0, IDI_APPLICATION);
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
    RegisterClassW(&wc);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut r = RECT { left: 0, top: 0, right: scale(960), bottom: scale(600) };
    AdjustWindowRectEx(&mut r, style, 0, 0);
    let hwnd = CreateWindowExW(0, class.as_ptr(), wide("The Garden Scribe").as_ptr(), style, CW_USEDEFAULT, CW_USEDEFAULT,
        r.right - r.left, r.bottom - r.top, 0, 0, wc.hInstance, std::ptr::null());
    MAIN.store(hwnd, SeqCst);
    let edit_style = (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_VSCROLL;
    EDIT.store(child(hwnd, "EDIT", edit_style, [80, 410, 800, 115], 0), SeqCst);
    TASKBAR.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), SeqCst);
    TRAY_OK.store(Shell_NotifyIconW(NIM_ADD, &tray_data(hwnd)) as isize, SeqCst);
    ShowWindow(hwnd, SW_SHOW);
    hwnd
}
