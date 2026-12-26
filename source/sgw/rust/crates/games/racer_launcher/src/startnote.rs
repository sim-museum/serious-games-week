// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub const ENV: &str = "RACER_START_FILE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Loading,
    Waiting,
    Window,
    Failed,
}

impl Stage {
    pub fn word(self) -> &'static str {
        match self {
            Stage::Loading => "loading",
            Stage::Waiting => "waiting",
            Stage::Window => "window",
            Stage::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Option<Stage> {
        Some(match s.trim() {
            "loading" => Stage::Loading,
            "waiting" => Stage::Waiting,
            "window" => Stage::Window,
            "failed" => Stage::Failed,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub stage: Stage,
    pub text: String,
    pub log: String,
}

pub fn file() -> Option<PathBuf> {
    std::env::var_os(ENV).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn text(stage: Stage, words: &str, log: &str) -> String {
    format!("{}\n{}\n{}\n", stage.word(), words.replace(['\r', '\n'], " "), log)
}

pub fn read(p: &Path) -> Option<Note> {
    let t = std::fs::read_to_string(p).ok()?;
    let mut l = t.lines();
    let stage = Stage::parse(l.next()?)?;
    Some(Note { stage, text: l.next().unwrap_or("").to_string(), log: l.next().unwrap_or("").to_string() })
}

pub fn note(stage: Stage, words: &str) {
    let Some(p) = file() else { return };
    let log = iq_common::logs::path().map(|p| p.display().to_string()).unwrap_or_default();
    let tmp = p.with_extension("part");
    if std::fs::write(&tmp, text(stage, words, &log)).is_ok() && std::fs::rename(&tmp, &p).is_err() {
        let _ = std::fs::write(&p, text(stage, words, &log));
        let _ = std::fs::remove_file(&tmp);
    }
}

static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WINDOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn window_up() {
    if !WINDOW.swap(true, std::sync::atomic::Ordering::SeqCst) {
        note(Stage::Window, "the 3D view is up");
    }
}

pub fn window_is_up() -> bool {
    WINDOW.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn failed(reason: &str, quiet: bool) {
    if window_is_up() || FAILED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    eprintln!("racer: start failed: {reason}");
    if file().is_some() {
        note(Stage::Failed, reason);
    } else if !quiet {
        message_box("Sim Racing could not start", &format!("The 3D view could not start: {reason}{}", iq_common::logs::path().map(|p| format!("\n\nDetails in {}", p.display())).unwrap_or_default()));
    }
}

pub fn launcher_line(note: Option<&Note>, ended: Option<i32>, log_fallback: &str) -> Option<String> {
    let log = |n: Option<&Note>| n.map(|n| n.log.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| log_fallback.to_string());
    match (note, ended) {
        (Some(n), _) if n.stage == Stage::Window => None,
        (Some(n), Some(_)) if n.stage == Stage::Failed => Some(format!("The 3D view could not start: {}; details in {}", n.text, log(note))),
        (n, Some(code)) => Some(format!("The 3D view could not start: the game ended before its window opened ({}){}; details in {}",
            if code == 0 { "with no error".to_string() } else { format!("exit code {code}") },
            n.filter(|n| !n.text.is_empty()).map(|n| format!(", after: {}", n.text)).unwrap_or_default(), log(note))),
        (Some(n), None) if n.stage == Stage::Waiting => Some(format!("The 3D view opens when the host answers: {}", n.text)),
        _ => None,
    }
}

#[cfg(windows)]
fn message_box(title: &str, text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w(title));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10 | 0x10000) };
}

#[cfg(not(windows))]
fn message_box(_title: &str, _text: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_round_trips_and_the_launcher_says_why() {
        let d = std::env::temp_dir().join(format!("startnote_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("racer-start.txt");
        std::fs::write(&p, text(Stage::Failed, "the host at 192.168.1.5:47700 refused this computer: another release\nof the games", "C:\\logs\\racer.log")).unwrap();
        let n = read(&p).unwrap();
        assert_eq!(n.stage, Stage::Failed);
        assert_eq!(n.text, "the host at 192.168.1.5:47700 refused this computer: another release of the games");
        assert_eq!(launcher_line(Some(&n), Some(2), "x").unwrap(), "The 3D view could not start: the host at 192.168.1.5:47700 refused this computer: another release of the games; details in C:\\logs\\racer.log");
        let l = Note { stage: Stage::Loading, text: "building the race".into(), log: String::new() };
        assert_eq!(launcher_line(Some(&l), Some(101), "/l/racer.log").unwrap(), "The 3D view could not start: the game ended before its window opened (exit code 101), after: building the race; details in /l/racer.log");
        assert!(launcher_line(None, Some(1), "/l/racer.log").unwrap().contains("(exit code 1); details in /l/racer.log"));
        let w = Note { stage: Stage::Window, text: String::new(), log: String::new() };
        assert_eq!(launcher_line(Some(&w), Some(0), ""), None);
        assert_eq!(launcher_line(Some(&l), None, ""), None);
        let wt = Note { stage: Stage::Waiting, text: "asking the host at 192.168.1.5:47700 for its race (40 s)".into(), log: String::new() };
        assert!(launcher_line(Some(&wt), None, "").unwrap().starts_with("The 3D view opens when the host answers: asking"));
        assert_eq!(read(&d.join("none.txt")), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
