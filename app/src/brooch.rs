//! Layered, never-activating window showing the brooch and microphone waves.
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::{HiDpi::GetDpiForSystem, WindowsAndMessaging::*};

const ART: [(i32, i32, &[u8]); 5] = [
    (150, 117, include_bytes!("../art/150.bgra")),
    (188, 147, include_bytes!("../art/188.bgra")),
    (225, 176, include_bytes!("../art/225.bgra")),
    (263, 205, include_bytes!("../art/263.bgra")),
    (300, 234, include_bytes!("../art/300.bgra")),
];

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE {
        return MA_NOACTIVATE as LRESULT;
    }
    DefWindowProcW(h, m, w, l)
}

pub unsafe fn create() -> HWND {
    let class = crate::wide("GardenBrooch");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = GetModuleHandleW(std::ptr::null());
    wc.lpszClassName = class.as_ptr();
    wc.hCursor = LoadCursorW(0, IDC_HAND);
    RegisterClassW(&wc);
    let style = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
    CreateWindowExW(
        style,
        class.as_ptr(),
        class.as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        0,
        0,
        wc.hInstance,
        std::ptr::null(),
    )
}

pub unsafe fn paint(hwnd: HWND, monitor: HMONITOR, level: f32, phase: f32, alpha: u8) {
    let scale = GetDpiForSystem() * 100 / 96;
    let (w, h, art) = ART[((scale.saturating_sub(100) + 12) / 25).min(4) as usize];
    let dc = CreateCompatibleDC(0);
    let mut info: BITMAPINFO = std::mem::zeroed();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut bits = std::ptr::null_mut();
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, 0, 0);
    if bitmap == 0 {
        DeleteDC(dc);
        return;
    }
    let pixels = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
    pixels.copy_from_slice(art);
    let mut animate: i32 = 1;
    SystemParametersInfoW(
        SPI_GETCLIENTAREAANIMATION,
        0,
        &mut animate as *mut i32 as *mut _,
        0,
    );
    let unit = w as f32 / 320.0;
    for (i, bar) in [
        5., 9., 15., 11., 20., 27., 18., 24., 14., 19., 10., 13., 7., 4.0f32,
    ]
    .iter()
    .enumerate()
    {
        let sway = if animate == 0 {
            1.0
        } else {
            0.75 + 0.25 * (phase + i as f32 * 1.7).sin()
        };
        let half = (bar * (0.15 + level * sway) * unit / 2.0).max(1.0) as i32;
        let x = ((122 + i * 6) as f32 * unit) as i32;
        let mid = (173.0 * unit) as i32;
        for y in (mid - half).max(0)..(mid + half).min(h) {
            for dx in 0..(w / 150).max(1) {
                let at = ((y * w + x + dx) * 4) as usize;
                pixels[at..at + 4].copy_from_slice(&[0x40, 0x74, 0x8c, 0xff]);
            }
        }
    }
    let old = SelectObject(dc, bitmap);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(monitor, &mut mi);
    let r = mi.rcWork;
    let at = POINT {
        x: r.left + (r.right - r.left - w) / 2,
        y: r.bottom - h - 24,
    };
    let size = SIZE { cx: w, cy: h };
    let zero = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    UpdateLayeredWindow(hwnd, 0, &at, &size, dc, &zero, 0, &blend, ULW_ALPHA);
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
}
