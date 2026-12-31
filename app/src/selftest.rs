//! `--self-test --json out.json [--audio-fixture file.wav]`. Exit code 1 if any check fails.
use crate::deliver::{Delivery, Target};
use crate::{brooch, engine, wide};
use std::{thread::sleep, time::Duration};
use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

type Check = (&'static str, &'static str, String);

pub fn run(args: &[String]) -> i32 {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str);
    let mut checks: Vec<Check> = Vec::new();
    match engine::transcribe_fixture(value("--audio-fixture")) {
        Ok(result) => {
            checks.push(("both_models_load", "pass", String::new()));
            checks.push(match result {
                Some((en, hi, fused)) => {
                    let status = if fused.is_empty() { "fail" } else { "pass" };
                    ("fixture_produces_text", status, format!("EN: {en} | HI: {hi} | MERGED: {fused}"))
                }
                None => ("fixture_produces_text", "blocked", "no --audio-fixture".into()),
            });
        }
        Err(e) => checks.push(("both_models_load", "fail", e.to_string())),
    }
    checks.push(unsafe { focus_and_typing() });
    let clean = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"").replace(char::is_control, " ");
    let rows: Vec<String> = checks
        .iter()
        .map(|(n, s, d)| format!("  {{\"check\": \"{n}\", \"status\": \"{s}\", \"detail\": \"{}\"}}", clean(d)))
        .collect();
    let json = format!("[\n{}\n]\n", rows.join(",\n"));
    if std::fs::write(value("--json").unwrap_or("self-test.json"), json).is_err() {
        return 1;
    }
    i32::from(checks.iter().any(|c| c.1 == "fail"))
}

unsafe fn pump() {
    for _ in 0..30 {
        let mut msg: MSG = std::mem::zeroed();
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        sleep(Duration::from_millis(10));
    }
}

/// A real EDIT control: show the brooch, confirm focus stayed, type, read the text back.
unsafe fn focus_and_typing() -> Check {
    const NAME: &str = "popup_keeps_focus_and_text_arrives";
    let edit = CreateWindowExW(0, wide("EDIT").as_ptr(), std::ptr::null(), WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        100, 100, 600, 200, 0, 0, 0, std::ptr::null());
    SetForegroundWindow(edit);
    SetFocus(edit);
    pump();
    if GetForegroundWindow() != edit {
        return (NAME, "blocked", "this session cannot take the foreground".into());
    }
    let target = Target::capture(edit);
    let popup = brooch::create();
    brooch::paint(popup, MonitorFromWindow(edit, MONITOR_DEFAULTTONEAREST), 0.5, 0.0, 255, (0, 0.0));
    pump();
    let kept = GetForegroundWindow() == edit && GetFocus() == edit;
    let word = |text: &str| tinyasr::Word { text: text.into(), start: 0.0, end: 0.0, join: false };
    Delivery::new(target).commit(&[word("नमस्ते"), word("meeting")]);
    pump();
    let mut buffer = [0u16; 128];
    let length = GetWindowTextW(edit, buffer.as_mut_ptr(), 128).max(0) as usize;
    let got = String::from_utf16_lossy(&buffer[..length]);
    DestroyWindow(popup);
    DestroyWindow(edit);
    let ok = kept && got == "नमस्ते meeting";
    (NAME, if ok { "pass" } else { "fail" }, format!("focus kept: {kept}; text: {got}"))
}
