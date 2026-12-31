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
    CreateWindowExW(style, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 1, 1, 0, 0, wc.hInstance, std::ptr::null())
}

struct Dot {
    x: i32,
    y: i32,
    d: f32,
    halo: f32,
    turn: f32,
    s9: f32,
    c9: f32,
    s5: f32,
    c5: f32,
}

thread_local! {
    static FIELD: std::cell::RefCell<(i32, Vec<Dot>)> = const { std::cell::RefCell::new((0, Vec::new())) };
    // Recent voice levels, newest first, sampled by time rather than by frame.
    static HISTORY: std::cell::RefCell<([f32; 48], std::time::Instant)> =
        std::cell::RefCell::new(([0.0; 48], std::time::Instant::now()));
}

struct Canvas<'a> {
    px: &'a mut [u8],
    w: i32,
    h: i32,
}

impl Canvas<'_> {
    /// Premultiplied "over" blend of an RGB colour with opacity `a`.
    fn over(&mut self, x: i32, y: i32, rgb: [f32; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.004 {
            return;
        }
        let a = a.min(1.0);
        let at = ((y * self.w + x) * 4) as usize;
        for (i, c) in [rgb[2], rgb[1], rgb[0], 255.0].into_iter().enumerate() {
            self.px[at + i] = (c * a + self.px[at + i] as f32 * (1.0 - a)) as u8;
        }
    }
}

const GOLD: [f32; 3] = [236.0, 180.0, 58.0];
const CREAM: [f32; 3] = [255.0, 244.0, 214.0];
const LILAC: [f32; 3] = [222.0, 138.0, 152.0];

pub unsafe fn paint(hwnd: HWND, monitor: HMONITOR, level: f32, phase: f32, alpha: u8, finale: (u32, f32)) {
    let scale = GetDpiForSystem() * 100 / 96;
    let (aw, ah, art) = ART[((scale.saturating_sub(100) + 12) / 25).min(3) as usize + 1];
    let (w, h) = (aw * 8 / 5, ah * 17 / 10);
    // One surface, reused every frame.
    let Some((dc, bits)) = surface(w, h) else { return };
    let px = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
    px.fill(0);
    let mut canvas = Canvas { px, w, h };
    let mut animate: i32 = 1;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut animate as *mut i32 as *mut _, 0);
    let u = aw as f32 / 320.0;
    let (ox, oy) = ((w - aw) / 2, ah / 5);
    let (cx, cy) = (w as f32 / 2.0, oy as f32 + 120.0 * u);
    let t = if animate == 0 { 0.0 } else { phase * 0.17 };
    let (busy, voice) = (level < 0.0, level.max(0.0));
    // Uneven pulse from unrelated rhythms, so the light never looks mechanical.
    let breath = 0.5 + 0.25 * (t * 2.2).sin() + 0.15 * (t * 3.7 + 1.3).sin() + 0.1 * (t * 6.1).sin();
    let (gold, cream) =
        if finale.0 == 3 { ([200.0, 96.0, 100.0], [238.0, 188.0, 180.0]) } else { (GOLD, CREAM) };
    // Success or error: one wave travels outward and fades.
    let done = (finale.1 / 0.7).min(1.0);
    let wave_r = 0.95 + 0.55 * (1.0 - (1.0 - done).powi(3));
    let wave_a = if finale.0 == 1 || finale.0 == 3 { 1.0 - done } else { 0.0 };

    // Aura, halo, rays, ripples and, while processing, a circling light.
    FIELD.with(|field| {
        let mut field = field.borrow_mut();
        if field.0 != w {
            let mut dots = Vec::new();
            // The glow is soft, so it is computed once per 2x2 block: a quarter of the work.
            for y in (0..h).step_by(2) {
                for x in (0..w).step_by(2) {
                    let (dx, dy) = ((x as f32 + 0.5 - cx) / (u * 130.0), (y as f32 + 0.5 - cy) / (u * 125.0));
                    let d = (dx * dx + dy * dy).sqrt();
                    if d <= 1.7 {
                        let angle = dy.atan2(dx);
                        let ((s9, c9), (s5, c5)) = ((angle * 9.0).sin_cos(), (angle * 5.0).sin_cos());
                        let halo = (-((d - 0.98) / 0.09).powi(2)).exp();
                        dots.push(Dot { x, y, d, halo, turn: angle / std::f32::consts::TAU, s9, c9, s5, c5 });
                    }
                }
            }
            *field = (w, dots);
        }
        let ((sa, ca), (sb, cb)) = ((t * 1.7).sin_cos(), (-t * 1.1).sin_cos());
        let ages = [0.0, 1.0, 2.0].map(|k: f32| (t * 0.55 + k / 3.0).rem_euclid(1.0));
        for p in &field.1 {
            let d = p.d;
            let mut c = [0.0f32; 4];
            let mut add = |rgb: [f32; 3], a: f32| {
                if a > 0.004 {
                    let a = a.min(1.0);
                    for (i, v) in [rgb[2], rgb[1], rgb[0], 255.0].into_iter().enumerate() {
                        c[i] = v * a + c[i] * (1.0 - a);
                    }
                }
            };
            let fall = (1.0 - (d - 0.55) / (0.7 + voice * 0.1)).clamp(0.0, 1.0);
            let tint = if d > 1.0 { LILAC } else { gold };
            add(tint, fall * fall * (0.45 + 0.2 * breath + 0.35 * voice));
            add(cream, p.halo * (0.35 + 0.5 * voice));
            if d > 0.95 {
                let rays = (p.s9 * ca + p.c9 * sa) * (p.s5 * cb + p.c5 * sb);
                add(cream, rays.max(0.0) * fall * (0.45 + 0.45 * voice));
            }
            for age in ages {
                let band = 1.0 - (d - 0.95 - age * 0.38).abs() / 0.035;
                add(gold, band.max(0.0) * (1.0 - age) * (0.3 + 0.7 * voice));
            }
            add(gold, (1.0 - (d - wave_r).abs() / 0.09).max(0.0) * wave_a);
            if busy && (d - 1.04).abs() < 0.07 {
                // Two soft highlights travel round; not a spinner.
                let turn = (p.turn * 2.0 - t * 0.35).rem_euclid(1.0);
                let glow = (1.0 - (turn - 0.5).abs() * 2.0).powi(4);
                add(cream, glow * (1.0 - (d - 1.04).abs() / 0.07));
            }
            let bytes = c.map(|v| v as u8);
            for (nx, ny) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (p.x + nx, p.y + ny);
                if x < canvas.w && y < canvas.h {
                    let at = ((y * canvas.w + x) * 4) as usize;
                    canvas.px[at..at + 4].copy_from_slice(&bytes);
                }
            }
        }
    });

    // Motes of light drifting outward.
    for mote in 0..14 {
        let age = (t * 0.32 + mote as f32 * 0.137).rem_euclid(1.0);
        let turn = mote as f32 * 2.4 + t * 0.25;
        let far = u * (112.0 + 55.0 * age);
        let (mx, my) = (cx + turn.cos() * far, cy + turn.sin() * far * 0.85);
        for y in my as i32 - 4..=my as i32 + 4 {
            for x in mx as i32 - 4..=mx as i32 + 4 {
                let dist = ((x as f32 - mx).powi(2) + (y as f32 - my).powi(2)).sqrt();
                canvas.over(x, y, CREAM, (1.0 - dist / 4.0).max(0.0) * (1.0 - age) * (0.6 + 0.4 * (t * 7.0 + mote as f32).sin()));
            }
        }
    }

    // Golden corona hugging the silhouette, uneven in brightness.
    CORONA.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.0 != aw {
            *cell = (aw, corona(art, aw, ah, (9.0 * u) as i32));
        }
        for y in 0..ah {
            for x in 0..aw {
                let m = cell.1[(y * aw + x) as usize] as f32 / 255.0;
                if m > 0.0 {
                    let flick = 0.7 + 0.3 * (x as f32 * 0.07 + t * 2.1).sin() * (y as f32 * 0.09 - t * 1.4).sin();
                    canvas.over(x + ox, y + oy, gold, m * 2.4 * flick * (0.55 + 0.35 * voice + 0.2 * breath));
                }
            }
        }
    });

    // The brooch itself (premultiplied BGRA), with a highlight sweeping across it.
    let sweep = ((t * 0.3).rem_euclid(1.0) * 2.4 - 0.7) * (aw + ah) as f32;
    for y in 0..ah {
        for x in 0..aw {
            let from = ((y * aw + x) * 4) as usize;
            let cover = art[from + 3];
            let keep = 1.0 - cover as f32 / 255.0;
            let shine = (1.0 - ((x + y) as f32 - sweep).abs() / (34.0 * u)).max(0.0) * 0.3 * cover as f32;
            let to = (((y + oy) * w + x + ox) * 4) as usize;
            for i in 0..4 {
                let lit = if i < 3 { (art[from + i] as f32 + shine).min(cover as f32) as u8 } else { cover };
                canvas.px[to + i] = lit.saturating_add((canvas.px[to + i] as f32 * keep) as u8);
            }
        }
    }

    // A dark glass pill, then the soundwave on it.
    let mid = (oy + ah + (h - oy - ah) / 2) as f32;
    let tall = (h - oy - ah) as f32 / 2.0 - 3.0;
    for y in (oy + ah)..h {
        for x in 0..w {
            let (dx, dy) = ((x as f32 - cx) / (u * 175.0), (y as f32 - mid) / (tall + 2.0));
            let soft = (1.0 - (dx * dx + dy * dy * dy * dy)).clamp(0.0, 1.0);
            canvas.over(x, y, [24.0, 38.0, 32.0], (soft * 2.5).min(0.82));
        }
    }
    let history = HISTORY.with(|cell| {
        let mut cell = cell.borrow_mut();
        let step = std::time::Duration::from_millis(16);
        if cell.1.elapsed() > step * 48 {
            cell.1 = std::time::Instant::now() - step * 48;
        }
        while cell.1.elapsed() >= step {
            cell.0.rotate_right(1);
            cell.0[0] = voice;
            cell.1 += step;
        }
        // Blend between samples so the wave glides instead of stepping.
        let part = cell.1.elapsed().as_secs_f32() / 0.016;
        let old = cell.0;
        std::array::from_fn::<f32, 48, _>(|k| old[k] + (if k == 0 { voice } else { old[k - 1] } - old[k]) * part.min(1.0))
    });
    let radius = 2.3 * u;
    for i in -20i32..=20 {
        let n = i.unsigned_abs() as usize;
        let envelope = 1.0 - (n as f32 / 23.0).powi(2);
        let amp = if busy {
            0.25 + 0.2 * (t * 5.0 - i as f32 * 0.45).sin()
        } else {
            (history[(n * 2).min(47)] * 1.3).min(1.0) * (0.7 + 0.3 * (t * 9.0 - n as f32 * 0.8).sin()) + 0.06 * breath
        };
        let half = (amp * envelope * (tall - radius)).max(0.0);
        let bx = cx + i as f32 * 7.0 * u;
        let tint = if n > 12 { LILAC } else if n > 5 { GOLD } else { CREAM };
        let reach = radius * 3.0;
        for y in (mid - half - reach) as i32..=(mid + half + reach) as i32 {
            for x in (bx - reach) as i32..=(bx + reach) as i32 {
                let ddx = x as f32 - bx;
                let ddy = ((y as f32 - mid).abs() - half).max(0.0);
                let dist = (ddx * ddx + ddy * ddy).sqrt();
                canvas.over(x, y, tint, (1.0 - dist / reach).max(0.0).powi(2) * 0.35);
                canvas.over(x, y, tint, (radius - dist + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut mi) == 0 {
        GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
    }
    let r = mi.rcWork;
    let at = POINT { x: r.left + (r.right - r.left - w) / 2, y: r.bottom - h - 14 + (255 - alpha as i32) / 10 };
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
}

thread_local! {
    static SURFACE: std::cell::Cell<(i32, isize, isize, usize)> = const { std::cell::Cell::new((0, 0, 0, 0)) };
    static CORONA: std::cell::RefCell<(i32, Vec<u8>)> = const { std::cell::RefCell::new((0, Vec::new())) };
}

/// The off-screen bitmap, created once per size instead of once per frame.
unsafe fn surface(w: i32, h: i32) -> Option<(isize, *mut u8)> {
    let (have, dc, bitmap, bits) = SURFACE.with(|s| s.get());
    if have == w {
        return Some((dc, bits as *mut u8));
    }
    if have != 0 {
        DeleteDC(dc);
        DeleteObject(bitmap);
        SURFACE.with(|s| s.set((0, 0, 0, 0)));
    }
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
        return None;
    }
    SelectObject(dc, bitmap);
    SURFACE.with(|s| s.set((w, dc, bitmap, bits as usize)));
    Some((dc, bits as *mut u8))
}

/// Blurred silhouette minus the silhouette itself.
fn corona(art: &[u8], w: i32, h: i32, radius: i32) -> Vec<u8> {
    let mut a: Vec<u32> = (0..(w * h) as usize).map(|i| art[i * 4 + 3] as u32).collect();
    for (dx, dy) in [(1, 0), (0, 1), (1, 0), (0, 1)] {
        let from = a.clone();
        for y in 0..h {
            for x in 0..w {
                let sum: u32 = (-radius..=radius)
                    .map(|k| from[((y + dy * k).clamp(0, h - 1) * w + (x + dx * k).clamp(0, w - 1)) as usize])
                    .sum();
                a[(y * w + x) as usize] = sum / (2 * radius as u32 + 1);
            }
        }
    }
    a.iter().enumerate().map(|(i, &v)| (v * (255 - art[i * 4 + 3] as u32) / 255) as u8).collect()
}
