//! Types committed words into the window that was focused at start. Never resends a batch.
use std::{thread::sleep, time::Duration};
use tinyasr::Word;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub fn compose(words: &[Word], wrote: &mut bool) -> String {
    let mut text = String::new();
    for w in words {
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
    let ki = KEYBDINPUT {
        wVk: 0,
        wScan: unit,
        dwFlags: KEYEVENTF_UNICODE | flags,
        time: 0,
        dwExtraInfo: 0,
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki },
    }
}

pub struct Delivery {
    target: isize,
    wrote: bool,
    held: String,
}

impl Delivery {
    pub fn new(target: isize) -> Self {
        Self {
            target,
            wrote: false,
            held: String::new(),
        }
    }

    pub fn commit(&mut self, words: &[Word]) {
        let text = compose(words, &mut self.wrote);
        // A held shortcut modifier would turn typed text into commands.
        for _ in 0..200 {
            if unsafe {
                GetAsyncKeyState(VK_MENU as i32) >= 0 && GetAsyncKeyState(VK_CONTROL as i32) >= 0
            } {
                break;
            }
            sleep(Duration::from_millis(10));
        }
        if !self.held.is_empty() || unsafe { GetForegroundWindow() } != self.target {
            self.held.push_str(&text);
            return;
        }
        let units: Vec<u16> = text.encode_utf16().collect();
        if units.is_empty() {
            return;
        }
        let inputs: Vec<INPUT> = units
            .iter()
            .flat_map(|&u| [key(u, 0), key(u, KEYEVENTF_KEYUP)])
            .collect();
        let size = std::mem::size_of::<INPUT>() as i32;
        let accepted = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size) } as usize;
        if accepted < inputs.len() {
            if accepted % 2 == 1 {
                unsafe { SendInput(1, &inputs[accepted], size) }; // release the key
            }
            self.held.push_str(&remainder(&units, accepted));
        }
    }

    pub fn report(&self) {
        if !self.held.is_empty() {
            println!("NOT TYPED (select and copy what you need):\n{}", self.held);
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
        let word = |t: &str, join| Word {
            text: t.into(),
            start: 0.0,
            end: 0.0,
            join,
        };
        let mut wrote = false;
        assert_eq!(
            compose(&[word("नमस्ते", false), word("।", true)], &mut wrote),
            "नमस्ते।"
        );
        assert_eq!(compose(&[word("जी", false)], &mut wrote), " जी");
    }
}
