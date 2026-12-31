//! Types committed words into the window that was focused at start. Never resends a batch.
use std::{thread::sleep, time::Duration};
use tinyasr::Word;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The control with keyboard focus inside a top-level window.
fn focused(top: isize) -> isize {
    unsafe {
        let thread = GetWindowThreadProcessId(top, std::ptr::null_mut());
        let mut info: GUITHREADINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(thread, &mut info) != 0 { info.hwndFocus } else { 0 }
    }
}

pub fn compose(words: &[Word], wrote: &mut bool) -> String {
    let mut text = String::new();
    for w in words.iter().filter(|w| !w.text.trim().is_empty()) {
        if *wrote && !w.join {
            text.push(' ');
        }
        text.push_str(w.text.trim());
        *wrote = true;
    }
    text
}

/// What may not have arrived, given how many key events Windows accepted (two per UTF-16 unit).
pub fn remainder(units: &[u16], accepted: usize) -> String {
    let mut from = ((accepted + 1) / 2).min(units.len());
    if from < units.len() && (0xDC00..0xE000).contains(&units[from]) {
        from -= 1; // half a surrogate pair: report the whole character
    }
    String::from_utf16_lossy(&units[from..])
}

fn key(unit: u16, flags: u32) -> INPUT {
    let ki = KEYBDINPUT { wVk: 0, wScan: unit, dwFlags: KEYEVENTF_UNICODE | flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Tap an unassigned key while Alt is down, so releasing Alt does not open the app's menu.
pub fn mask_alt() {
    let tap = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0xE8, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
    };
    let inputs = [tap(0), tap(KEYEVENTF_KEYUP)];
    unsafe { SendInput(2, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

#[derive(Clone, Copy)]
pub struct Target {
    top: isize,
    focus: isize,
}

impl Target {
    pub fn capture(top: isize) -> Self {
        Self { top, focus: focused(top) }
    }
}

pub struct Delivery {
    sent: usize,
    target: isize,
    focus: isize,
    wrote: bool,
    held: String,
}

impl Delivery {
    pub fn new(target: Target) -> Self {
        Self { sent: 0, focus: target.focus, target: target.top, wrote: false, held: String::new() }
    }

    pub fn commit(&mut self, words: &[Word]) {
        let text = compose(words, &mut self.wrote);
        // A held shortcut modifier would turn typed text into commands.
        let mut released = false;
        for _ in 0..200 {
            let held = [VK_MENU, VK_CONTROL, VK_SHIFT, VK_LWIN, VK_RWIN];
            if held.iter().all(|&k| unsafe { GetAsyncKeyState(k as i32) } >= 0) {
                released = true;
                break;
            }
            sleep(Duration::from_millis(10));
        }
        if !released || self.target == 0 || !self.held.is_empty() || unsafe { GetForegroundWindow() } != self.target {
            self.held.push_str(&text);
            return;
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        if units.is_empty() {
            return;
        }
        let inputs: Vec<INPUT> = units.iter().flat_map(|&u| [key(u, 0), key(u, KEYEVENTF_KEYUP)]).collect();
        let size = std::mem::size_of::<INPUT>() as i32;
        let mut accepted = 0;
        for part in inputs.chunks(32) {
            let sent = unsafe { SendInput(part.len() as u32, part.as_ptr(), size) } as usize;
            accepted += sent;
            if sent < part.len() {
                break;
            }
            sleep(Duration::from_millis(5));
        }
        self.sent += accepted / 2;
        if accepted < inputs.len() {
            if accepted % 2 == 1 {
                unsafe { SendInput(1, &inputs[accepted], size) }; // release the key
            }
            self.held.push_str(&remainder(&units, accepted));
        }
    }

    pub fn report(&self) {
        crate::window::keep(&self.held);
        if self.target == 0 {
            return; // our own window already shows the words
        }
        if self.sent == 0 && self.held.is_empty() {
            say!("No words were recognized. Check the microphone choice.");
        } else {
            say!("Sent {} characters to the other app.", self.sent);
        }
        if !self.held.is_empty() {
            say!("NOT TYPED (select and copy what you need):\n{}", self.held);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_send_keeps_only_the_unsent_part() {
        let units: Vec<u16> = "abc".encode_utf16().collect();
        assert_eq!(remainder(&units, 6), "");
        assert_eq!(remainder(&units, 2), "bc");
        let pair: Vec<u16> = "𝄞x".encode_utf16().collect();
        assert_eq!(remainder(&pair, 2), "𝄞x");
    }

    #[test]
    fn spacing_follows_join() {
        let word = |t: &str, join| Word { text: t.into(), start: 0.0, end: 0.0, join };
        let mut wrote = false;
        assert_eq!(compose(&[word("नमस्ते", false), word("।", true)], &mut wrote), "नमस्ते।");
        assert_eq!(compose(&[word("जी", false)], &mut wrote), " जी");
    }

    #[test]
    fn remainder_is_a_suffix_for_every_accepted_count() {
        let text = "a𝄞क्षि b";
        let units: Vec<u16> = text.encode_utf16().collect();
        for accepted in 0..=units.len() * 2 {
            assert!(text.ends_with(&remainder(&units, accepted)));
        }
    }

    #[test]
    fn mixed_script_punctuation_and_empty_words() {
        let word = |t: &str, join| Word { text: t.into(), start: 0.0, end: 0.0, join };
        let words = [word("कल", false), word("", false), word("meeting", false), word(",", true), word("है", false)];
        assert_eq!(compose(&words, &mut false), "कल meeting, है");
    }
}
