//! The main window's content: the original HTML design in a WebView2.
use crate::window;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use wry::{WebView, WebViewBuilder};

struct Host(isize);

impl HasWindowHandle for Host {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let hwnd = std::num::NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        // The window lives as long as the process.
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(hwnd))) })
    }
}

/// A quoted JavaScript string.
pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        if c == '"' || c == '\\' || c == '<' || c.is_control() || c == '\u{2028}' || c == '\u{2029}' {
            out.push_str(&format!("\\u{:04x}", c as u32));
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}

pub fn create(hwnd: isize, mics: &[String], mic: usize, keys: &[&str], key: usize, volume: usize) -> wry::Result<WebView> {
    let list = |items: Vec<String>| items.join(",");
    let config = format!(
        "const CONFIG={{mics:[{}],mic:{mic},keys:[{}],key:{key},vol:{volume}}};",
        list(mics.iter().map(|m| quote(m)).collect()),
        list(keys.iter().map(|k| quote(k)).collect())
    );
    let bridge = format!("<script>{config}{}</script><script>", include_str!("../art/bridge.js"));
    let page = include_str!("../art/scribe.html").replacen("<script>", &bridge, 1);
    WebViewBuilder::new()
        .with_html(page)
        .with_ipc_handler(|request: wry::http::Request<String>| window::from_page(request.body()))
        .build(&Host(hwnd))
}
