// SPDX-License-Identifier: MPL-2.0

use crate::tracker::Source;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct State {
    note: String,
    started: bool,
    child: Option<std::process::Child>,
    asked: Option<Source>,
}

static STATE: Mutex<State> = Mutex::new(State { note: String::new(), started: false, child: None, asked: None });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn no_start() -> bool {
    cfg!(test) || std::env::var("VU_HEADTRACK_NOSTART").is_ok_and(|v| v == "1")
}

pub fn want(src: Source) {
    {
        let mut st = state();
        if st.asked == Some(src) {
            return;
        }
        st.asked = Some(src);
        st.note.clear();
    }
    if cfg!(windows) || no_start() {
        return;
    }
    let Some(kind) = src.kind() else { return };
    let env = iq_sgwplay::headtracker::Env::from_env();
    if !iq_sgwplay::headtracker::kind_available(&env, kind) {
        state().note = format!("this copy of the game carries no {} program", src.label());
        return;
    }
    state().note = format!("starting the {} ...", src.label());
    std::thread::spawn(move || {
        let r = iq_sgwplay::headtracker::start(&env, kind);
        let mut st = state();
        match r {
            Ok(m) => {
                if !m.contains("already") {
                    st.started = true;
                }
                st.note = m;
            }
            Err((iq_sgwplay::headtracker::EXIT_RUNNING_ELSEWHERE, _)) => st.note = "a head tracker is already running: its poses are used".into(),
            Err((_, m)) => st.note = m,
        }
        eprintln!("vu_view: head tracking: {}", st.note);
    });
}

pub fn note() -> String {
    state().note.clone()
}

pub fn stop_ours() {
    let mut st = state();
    if std::mem::take(&mut st.started) {
        let _ = iq_sgwplay::headtracker::stop(&iq_sgwplay::headtracker::Env::from_env());
    }
    if let Some(mut c) = st.child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}

pub fn program_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    find_program(std::env::var_os("VU_HEADTRACK_DIR").map(PathBuf::from), exe_dir.as_deref())
}

pub fn find_program(over: Option<PathBuf>, exe_dir: Option<&Path>) -> Option<PathBuf> {
    let has = |d: &Path| [d.to_path_buf(), d.join("install")].into_iter().find(|d| d.join("opentrack.exe").is_file());
    if let Some(d) = over {
        return has(&d);
    }
    let mut d = exe_dir?.to_path_buf();
    for _ in 0..3 {
        if let Some(found) = has(&d.join("HEADTRACK")) {
            return Some(found);
        }
        d = d.parent()?.to_path_buf();
    }
    None
}

pub fn start_program(src: Source) -> String {
    if !cfg!(windows) {
        state().asked = None;
        want(src);
        let n = note();
        return if n.is_empty() { format!("{}: nothing to start (it reads a program of your own)", src.label()) } else { n };
    }
    let Some(dir) = program_dir() else {
        return "No HEADTRACK folder with the head-tracking program next to the game: see HEADTRACK.txt in the game's folder".into();
    };
    let mut st = state();
    if let Some(c) = st.child.as_mut() {
        if c.try_wait().ok().flatten().is_none() {
            return "The tracker program is already open: press Start in it".into();
        }
    }
    match std::process::Command::new(dir.join("opentrack.exe")).current_dir(&dir).spawn() {
        Ok(c) => {
            st.child = Some(c);
            st.note = "the tracker program is open: in it press Start (output: UDP over network, 127.0.0.1, port 4242)".into();
            st.note.clone()
        }
        Err(e) => format!("could not start the tracker program: {e}"),
    }
}

pub fn quiet_hint(src: Source, windows: bool, program_found: bool, note: &str, kind: iq_pad::InputKind) -> String {
    let fallback = iq_pad::hints::pick(kind, "the mouse turns your head meanwhile", "the right stick turns your head meanwhile");
    match (src, windows) {
        (Source::Off, _) => String::new(),
        (Source::Program, _) => format!("no head poses yet: start your head-tracking program, its output UDP to 127.0.0.1 port 4242; {fallback}"),
        (Source::IrTracker, true) => format!(
            "no head poses: on Windows the infrared tracker's own software passes its poses to the games it knows only; \
             use the webcam, the infrared clip, or a program that sends its poses to 127.0.0.1 port 4242; {fallback}"
        ),
        (_, true) if program_found => format!(
            "no head poses yet: choose Start the tracker program, in it pick the {} and the output UDP over network, \
             127.0.0.1, port 4242, then press Start; {fallback}",
            if src == Source::Webcam { "neural-net (face) tracker" } else { "point tracker" }
        ),
        (_, true) => format!("no head poses: no HEADTRACK folder with the head-tracking program next to the game (see HEADTRACK.txt); {fallback}"),
        (_, false) if !note.is_empty() => format!("no head poses yet ({note}); {fallback}"),
        (_, false) => format!("no head poses yet: switch head tracking on in the week menu's Global settings, or start a tracker that sends to port 4242; {fallback}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_windows_folder_is_found_beside_or_above_the_game() {
        let root = std::env::temp_dir().join(format!("vu_headsrc_{}", std::process::id()));
        let game = root.join("TUE");
        std::fs::create_dir_all(game.as_path()).unwrap();
        assert_eq!(find_program(None, Some(&game)), None, "no folder: none");
        let inst = root.join("HEADTRACK").join("install");
        std::fs::create_dir_all(&inst).unwrap();
        std::fs::write(inst.join("opentrack.exe"), b"").unwrap();
        assert_eq!(find_program(None, Some(&game)), Some(inst.clone()), "the archive's own layout, one folder up");
        std::fs::write(root.join("HEADTRACK").join("opentrack.exe"), b"").unwrap();
        assert_eq!(find_program(None, Some(&game)), Some(root.join("HEADTRACK")), "the program at the folder's top first");
        assert_eq!(find_program(Some(root.join("nowhere")), Some(&game)), None, "VU_HEADTRACK_DIR rules");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn quiet_words_say_what_to_do_and_name_no_product() {
        for src in [Source::Webcam, Source::IrTracker, Source::IrClip, Source::Program] {
            for w in [false, true] {
                for (found, kind) in [false, true].into_iter().flat_map(|f| [(f, iq_pad::InputKind::Pad), (f, iq_pad::InputKind::KeyboardMouse)]) {
                    let t = quiet_hint(src, w, found, "", kind);
                    assert!(t.contains(if kind.is_pad() { "right stick" } else { "mouse" }), "{t}");
                    iq_pad::hints::terms::assert_for(kind, "head tracker quiet hint", &t);
                    let low = t.to_lowercase();
                    for name in ["trackir", "opentrack", "naturalpoint", "delanclip", "linuxtrack"] {
                        assert!(!low.contains(name), "{t}");
                    }
                }
            }
        }
        assert!(quiet_hint(Source::Webcam, true, true, "", iq_pad::InputKind::Pad).contains("4242"));
        assert!(quiet_hint(Source::IrTracker, true, true, "", iq_pad::InputKind::Pad).contains("Windows"));
        assert!(quiet_hint(Source::Webcam, false, false, "starting the webcam", iq_pad::InputKind::Pad).contains("starting the webcam"));
        assert_eq!(quiet_hint(Source::Off, false, false, "", iq_pad::InputKind::Pad), "");
    }
}
