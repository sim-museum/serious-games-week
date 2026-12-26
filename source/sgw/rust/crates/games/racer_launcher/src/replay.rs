// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use regex::Regex;

use crate::launch::{LaunchSpec, find_julia};
use crate::qsettings::Store;

pub const TRACK_NAMES: [(&str, &str); 7] = [("zandvoort", "Zandvoort"), ("skidpad", "Skidpad"), ("nurburgring", "N\u{fc}rburgring"), ("watglen", "Watkins Glen"), ("monza", "Monza"), ("spa", "Spa"), ("rouen", "Rouen")];
const LOAD_STAGES: [(&str, i64, &str); 7] = [
    ("loading Classic", 15, "loading track\u{2026}"),
    ("extracting geometry", 35, "extracting geometry\u{2026}"),
    ("loading textures", 50, "decoding textures\u{2026}"),
    ("placed", 70, "placing scenery\u{2026}"),
    ("AI car models begin", 80, "loading the cars\u{2026}"),
    ("physics build", 90, "building physics\u{2026}"),
    ("REPLAY:", 100, "ready \u{2014} replay window opening"),
];
const ANALYSE_OK: &str = "Laps, racing lines on the track map, telemetry graphs, time difference and split times";
const ANALYSE_NO: &str = "This recording predates the analysis data (recorded before 2026-10-07).";
pub const TEXT_SCALES: [f64; 9] = [0.8, 0.9, 1.0, 1.15, 1.3, 1.5, 1.75, 2.0, 2.5];

pub fn label(name: &str) -> String {
    let re = Regex::new(r"^replay_(\w+) (\d+)ai (\d{4}-\d\d-\d\d) (\d\d)-(\d\d)").unwrap();
    let Some(m) = re.captures(name) else { return name.to_string() };
    let n: i64 = m[2].parse().unwrap();
    let track = TRACK_NAMES.iter().find(|t| t.0 == &m[1]).map_or(m[1].to_string(), |t| t.1.to_string());
    format!("{track}  \u{b7}  {}  \u{b7}  {} {}:{}", if n == 0 { "solo".to_string() } else { format!("{n} AI") }, &m[3], &m[4], &m[5])
}

pub fn text_scale(store: &Store) -> f64 {
    let v = store.get("ui/text_scale").and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(1.0);
    let mut best = TEXT_SCALES[0];
    for s in TEXT_SCALES {
        if (s - v).abs() < (best - v).abs() {
            best = s;
        }
    }
    best
}
pub const UI_SCALE_MIN: f64 = 0.8;
pub const UI_SCALE_MAX: f64 = 1.6;
pub fn ui_scale(store: &Store) -> f64 {
    let v = store.get("ui/text_scale").and_then(|s| s.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(1.0);
    ((v.clamp(UI_SCALE_MIN, UI_SCALE_MAX)) * 100.0).round() / 100.0
}
pub fn step_ui_scale(store: &mut Store, d: i64) -> f64 {
    let k = if d == 0 { 1.0 } else { (((ui_scale(store) + 0.1 * d as f64) * 10.0).round() / 10.0).clamp(UI_SCALE_MIN, UI_SCALE_MAX) };
    store.set("ui/text_scale", crate::val::py_repr(k));
    k
}

pub fn step_text_scale(store: &mut Store, d: i64) -> f64 {
    let i = TEXT_SCALES.iter().position(|x| *x == text_scale(store)).unwrap() as i64;
    let k = if d == 0 { 1.0 } else { TEXT_SCALES[(i + d).max(0).min(TEXT_SCALES.len() as i64 - 1) as usize] };
    store.set("ui/text_scale", crate::val::py_repr(k));
    k
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub value: i64,
    pub format: String,
    pub visible: bool,
}

#[derive(Clone, Debug)]
pub struct Replays {
    pub dir: PathBuf,
    pub also: Vec<PathBuf>,
    pub files: Vec<String>,
    pub index: Option<usize>,
    pub latest: String,
    pub log: String,
    pub progress: Progress,
    pub watch_enabled: bool,
    pub stop_enabled: bool,
    pub running: bool,
    pub analyse_enabled: bool,
    pub analyse_tip: String,
    pub session_since: Option<f64>,
    stage: i64,
}

impl Replays {
    pub fn new(dir: &Path) -> Replays {
        let mut r = Replays { dir: dir.to_path_buf(), also: vec![], files: vec![], index: None, latest: String::new(), log: String::new(), progress: Progress { value: -1, format: "%p%".into(), visible: false }, watch_enabled: true, stop_enabled: false, running: false, analyse_enabled: true, analyse_tip: ANALYSE_OK.into(), session_since: None, stage: 0 };
        r.refresh();
        r
    }
    pub fn with_also(mut self, also: Vec<PathBuf>) -> Replays {
        self.also = also;
        self.refresh();
        self
    }
    fn locate(&self, name: &str) -> PathBuf {
        std::iter::once(&self.dir).chain(self.also.iter()).map(|d| d.join(name)).find(|p| p.exists()).unwrap_or_else(|| self.dir.join(name))
    }
    fn append(&mut self, t: &str) {
        if !self.log.is_empty() {
            self.log.push('\n');
        }
        self.log.push_str(t);
    }
    pub fn refresh(&mut self) -> Vec<String> {
        let mut files: Vec<(std::time::SystemTime, String)> = vec![];
        for d in std::iter::once(&self.dir).chain(self.also.iter()) {
            for e in std::fs::read_dir(d).into_iter().flat_map(|r| r.flatten()) {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".jmr") && !files.iter().any(|f| f.1 == n) {
                    files.push((e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), n));
                }
            }
        }
        for d in std::iter::once(&self.dir).chain(self.also.iter()) {
            for e in std::fs::read_dir(d).into_iter().flat_map(|r| r.flatten()) {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".jrt") && !files.iter().any(|f| f.1[..f.1.len() - 4] == n[..n.len() - 4]) {
                    files.push((e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), n));
                }
            }
        }
        files.sort_by(|a, b| b.0.cmp(&a.0));
        self.files = files.into_iter().map(|f| f.1).collect();
        if self.index.is_some() {
            self.index = None;
            self.index_changed();
        }
        if !self.files.is_empty() {
            self.index = Some(0);
            self.index_changed();
        }
        self.latest = if self.files.is_empty() { "No recordings yet -- every session you drive is saved here.".into() } else { String::new() };
        self.files.clone()
    }
    pub fn labels(&self) -> Vec<String> {
        self.files.iter().map(|f| label(f)).collect()
    }
    pub fn select(&mut self, i: usize) {
        if i < self.files.len() && self.index != Some(i) {
            self.index = Some(i);
            self.index_changed();
        }
    }
    fn index_changed(&mut self) {
        self.analyse_enabled = self.can_analyse();
        self.analyse_tip = if self.analyse_enabled { ANALYSE_OK } else { ANALYSE_NO }.into();
    }
    fn current(&self) -> Option<&String> {
        self.index.and_then(|i| self.files.get(i))
    }
    pub fn current_jrt(&self) -> Option<PathBuf> {
        let name = self.current()?;
        let p = self.locate(&format!("{}.jrt", &name[..name.len() - 4]));
        p.exists().then_some(p)
    }
    pub fn can_analyse(&self) -> bool {
        self.current_jrt().is_some()
    }
    pub fn show_latest(&mut self, since: Option<f64>) -> Option<String> {
        let files = self.refresh();
        let first = files.first()?;
        let mt = std::fs::metadata(self.locate(first)).and_then(|m| m.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64();
        if since.map_or(true, |s| mt >= s - 1.0) {
            self.select(0);
            self.latest = format!("The session you just finished: {}", label(first));
            return Some(first.clone());
        }
        None
    }

    pub fn watch(&mut self, base_env: &BTreeMap<String, String>, here: &Path, store: &Store) -> Option<LaunchSpec> {
        let name = self.current()?.clone();
        if name.ends_with(".jrt") {
            self.append("this recording was made by the Rust Sim Racing: Watch plays it in the Rust racer (the launcher passes the program and the window)");
            return None;
        }
        let re = Regex::new(r"^replay_(\w+) (\d+)ai").unwrap();
        let Some(m) = re.captures(&name) else {
            self.append("could not read track / car count from the filename");
            return None;
        };
        let (track, nai) = (m[1].to_string(), m[2].to_string());
        let mut e = base_env.clone();
        e.insert("TRACK".into(), track);
        e.insert("JM_MODE".into(), "race".into());
        e.insert("JM_AI".into(), nai);
        e.insert("JM_REPLAY".into(), self.locate(&name).to_string_lossy().into_owned());
        e.insert("JM_VIEW".into(), "0".into());
        if !base_env.contains_key("JM_TIMING") {
            e.insert("JM_TIMING".into(), "1".into());
        }
        if !store.flag("hud/segnames", true) {
            e.insert("JM_SEGNAME_SECS".into(), "0".into());
        }
        for (k, var) in crate::model::HUD_FLAGS {
            if !store.flag(k, true) {
                e.insert(var.into(), "0".into());
            }
        }
        if store.flag("scene/spectators", false) {
            e.insert("JM_SAFE_SPECTATORS".into(), "1".into());
        }
        self.stage = 0;
        self.progress = Progress { value: 0, format: "starting Julia\u{2026}  (a replay loads the whole track, like a race: 3\u{2013}4 min)".into(), visible: true };
        let mut args: Vec<String> = ["-t", "2", "--gcthreads=3,1", "--project=."].iter().map(|s| s.to_string()).collect();
        let sysimg = here.join("jlracer.so");
        if sysimg.exists() {
            args.push("-J".into());
            args.push(sysimg.to_string_lossy().into_owned());
        }
        args.push("drive_native_mtk.jl".into());
        let program = find_julia(base_env);
        self.log.clear();
        self.append(&format!("replaying {name} \u{2026} (loading)"));
        self.watch_enabled = false;
        self.stop_enabled = true;
        self.running = true;
        Some(LaunchSpec { program, args, cwd: here.to_path_buf(), env: e })
    }

    pub fn current_is_jrt(&self) -> bool { self.current().is_some_and(|n| n.ends_with(".jrt")) }

    pub fn watch_jrt(&mut self, base_env: &BTreeMap<String, String>, exe_dir: Option<&Path>, window: &[String]) -> Option<LaunchSpec> {
        let name = self.current()?.clone();
        if !name.ends_with(".jrt") { return None; }
        let (p, bin) = match crate::paths::resolve(base_env).and_then(|p| crate::paths::find_racer(base_env, exe_dir).map(|b| (p, b)).ok_or("The racer program was not found (SGW_RACER_BIN, next to the launcher, SGW_ROOT/rust/target/release, or PATH).".to_string())) {
            Ok(x) => x,
            Err(e) => { self.append(&e); return None; }
        };
        let file = self.locate(&name);
        let mut args: Vec<String> = vec!["--data".into(), p.data.to_string_lossy().into_owned(), "--replay".into(), file.to_string_lossy().into_owned()];
        args.extend(window.iter().cloned());
        let mut e = base_env.clone();
        e.insert("RACER_DATA".into(), p.data.to_string_lossy().into_owned());
        self.log.clear();
        self.append(&format!("replaying {name} \u{2026}  (Enter pauses, , and . change the speed, Left and Right seek, V changes the view, Esc leaves)"));
        self.progress.visible = false;
        self.watch_enabled = false;
        self.stop_enabled = true;
        self.running = true;
        Some(LaunchSpec { program: bin.to_string_lossy().into_owned(), args, cwd: p.cal.clone(), env: e })
    }

    pub fn output(&mut self, text: &str, elapsed_secs: f64) {
        self.append(text.trim_end());
        let mm = (elapsed_secs / 60.0).floor() as i64;
        let re = Regex::new(r"\[texcache\] first run on this track: preparing textures, (\d+)").unwrap();
        if let Some(c) = re.captures_iter(text).last() {
            self.progress.format = format!("preparing this track's textures for the first time ({} so far, one-off)   ({mm} min elapsed)", &c[1]);
        }
        for (marker, pct, lab) in LOAD_STAGES {
            if text.contains(marker) && pct > self.stage {
                self.stage = pct;
                self.progress.value = pct;
                self.progress.format = format!("{lab}  %p%   ({mm} min elapsed)");
            }
        }
    }
    pub fn done(&mut self) {
        self.append("\n\u{2014} replay ended \u{2014}");
        self.progress.visible = false;
        self.progress.value = 0;
        self.watch_enabled = true;
        self.stop_enabled = false;
        self.running = false;
    }
}

#[cfg(test)]
mod also_tests {
    use super::*;
    #[test]
    fn both_folders_are_listed() {
        let t = std::env::temp_dir().join(format!("racer_replays_also_{}", std::process::id()));
        let (old, new) = (t.join("old"), t.join("new"));
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("a.jmr"), "x").unwrap();
        std::fs::write(new.join("b.jmr"), "x").unwrap();
        std::fs::write(new.join("a.jmr"), "x").unwrap();
        let r = Replays::new(&old).with_also(vec![new.clone()]);
        let mut f = r.files.clone();
        f.sort();
        assert_eq!(f, vec!["a.jmr".to_string(), "b.jmr".to_string()]);
        assert_eq!(r.locate("b.jmr"), new.join("b.jmr"));
        assert_eq!(r.locate("a.jmr"), old.join("a.jmr"));
        std::fs::remove_dir_all(&t).ok();
    }

    #[test]
    fn a_recording_with_only_the_analysis_file_is_listed_and_analysable() {
        let t = std::env::temp_dir().join(format!("racer_replays_jrt_{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        std::fs::write(t.join("replay_watglen 6ai 2026-12-02 01-52-24.jrt"), "x").unwrap();
        std::fs::write(t.join("replay_monza 5ai 2026-10-18 21-20-56.jmr"), "x").unwrap();
        std::fs::write(t.join("replay_monza 5ai 2026-10-18 21-20-56.jrt"), "x").unwrap();
        let mut r = Replays::new(&t);
        assert_eq!(r.files.len(), 2, "{:?}", r.files);
        let i = r.files.iter().position(|f| f.ends_with("01-52-24.jrt")).unwrap();
        r.select(i);
        assert!(r.can_analyse() && r.analyse_enabled);
        assert_eq!(label(&r.files[i]), "Watkins Glen  \u{b7}  6 AI  \u{b7}  2026-12-02 01:52");
        let spec = r.watch(&BTreeMap::new(), &t, &crate::qsettings::Store::default());
        assert!(spec.is_none() && r.log.contains("Rust Sim Racing") && !r.running);
        std::fs::remove_dir_all(&t).ok();
    }

    #[test]
    fn watch_on_a_jrt_starts_the_racer_with_replay() {
        use std::os::unix::fs::PermissionsExt;
        let t = std::env::temp_dir().join(format!("racer_replays_watch_{}", std::process::id()));
        std::fs::create_dir_all(&t).unwrap();
        let bin = t.join("racer");
        std::fs::write(&bin, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::write(t.join("replay_monza 5ai 2026-12-02 01-52-24.jrt"), "x").unwrap();
        let env: BTreeMap<String, String> = [("SGW_ROOT", "/sgw"), ("SGW_RACER_BIN", bin.to_str().unwrap()), ("RACER_GAME_DIR", "/cal"), ("RACER_DATA", "/data"), ("HOME", "/home/ann")]
            .iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let mut r = Replays::new(&t);
        r.select(0);
        assert!(r.current_is_jrt());
        let spec = r.watch_jrt(&env, None, &["--size".to_string(), "1280x720".to_string()]).expect("a command");
        assert!(spec.program.ends_with("racer"));
        assert_eq!(spec.args, vec!["--data", "/data", "--replay", t.join("replay_monza 5ai 2026-12-02 01-52-24.jrt").to_str().unwrap(), "--size", "1280x720"]);
        assert!(r.running && !r.watch_enabled);
        std::fs::remove_dir_all(&t).ok();
    }
}
