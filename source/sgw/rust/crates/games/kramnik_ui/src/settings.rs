// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::App;
use crate::aids::TICKS;

fn config_home() -> PathBuf {
    match std::env::var("XDG_CONFIG_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"),
    }
}

pub fn config_path() -> PathBuf {
    config_home().join("sgw").join("kramnik.toml")
}

pub fn qsettings_path() -> PathBuf {
    config_home().join("sim-museum").join("kramnikChess.conf")
}

pub fn qsettings_source() -> PathBuf {
    let new = qsettings_path();
    if new.exists() {
        return new;
    }
    let old = crate::legacy::qsettings_path_at(&config_home());
    if old.exists() { old } else { new }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    map: BTreeMap<String, String>,
}

impl Settings {
    pub fn new() -> Settings {
        Settings::default()
    }
    pub fn set_str(&mut self, k: &str, v: &str) {
        self.map.insert(k.into(), v.into());
    }
    pub fn set_bool(&mut self, k: &str, v: bool) {
        self.map.insert(k.into(), v.to_string());
    }
    pub fn set_int(&mut self, k: &str, v: i64) {
        self.map.insert(k.into(), v.to_string());
    }
    pub fn str(&self, k: &str) -> Option<&str> {
        self.map.get(k).map(String::as_str)
    }
    pub fn bool(&self, k: &str) -> Option<bool> {
        self.str(k).and_then(|v| match v {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        })
    }
    pub fn int(&self, k: &str) -> Option<i64> {
        self.str(k).and_then(|v| v.parse().ok())
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn to_toml(&self) -> String {
        let mut out = String::from("# Kramnik chess settings (kept by the game; safe to edit)\n");
        for (k, v) in &self.map {
            let bare = v == "true" || v == "false" || (!v.is_empty() && v.parse::<i64>().is_ok());
            if bare {
                out.push_str(&format!("{k} = {v}\n"));
            } else {
                out.push_str(&format!("{k} = \"{}\"\n", v.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")));
            }
        }
        out
    }

    pub fn from_toml(text: &str) -> Settings {
        let mut s = Settings::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            let val = if let Some(q) = v.strip_prefix('"') {
                let mut out = String::new();
                let mut it = q.chars();
                while let Some(c) = it.next() {
                    match c {
                        '"' => break,
                        '\\' => match it.next() {
                            Some('n') => out.push('\n'),
                            Some(o) => out.push(o),
                            None => {}
                        },
                        o => out.push(o),
                    }
                }
                out
            } else {
                v.split('#').next().unwrap_or("").trim().to_string()
            };
            s.map.insert(k.trim().to_string(), val);
        }
        s
    }

    pub fn from_qsettings(text: &str) -> Settings {
        let mut s = Settings::new();
        let mut section = String::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(sec) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = sec.to_string();
                continue;
            }
            if !(section.is_empty() || section == "General") {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            let v = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(v).replace("\\,", ",");
            s.map.insert(k.trim().to_string(), v);
        }
        s
    }

    pub fn load(path: &Path) -> Option<Settings> {
        std::fs::read_to_string(path).ok().map(|t| Settings::from_toml(&t))
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, self.to_toml())?;
        std::fs::rename(&tmp, path)
    }

    pub fn load_or_import(path: &Path, qsettings: &Path) -> Settings {
        if let Some(s) = Settings::load(path) {
            return s;
        }
        let mut s = match std::fs::read_to_string(qsettings) {
            Ok(t) => {
                let mut s = Settings::from_qsettings(&t);
                s.set_str("imported_from", "QSettings");
                s
            }
            Err(_) => Settings::new(),
        };
        s.set_bool("imported", true);
        let _ = s.save(path);
        s
    }
}

impl App {
    pub fn collect_settings(&self) -> Settings {
        let mut s = self.settings.clone();
        if let Some(p) = self.opponent() {
            s.set_str("opponent", &p.name);
        }
        s.set_str("mode", ["ai", "human", "self"][self.mode_sel.min(2)]);
        s.set_str("side", if self.side_sel == 0 { "w" } else { "b" });
        s.set_bool("rated", self.rated_box);
        s.set_int("timecontrol", self.preset as i64);
        s.set_str("time_handicap", &self.handicap.map(|x| x.to_string()).join(","));
        let c = self.kept_aid_choices();
        s.set_bool("coach", c.coach);
        s.set_str("overlay", &c.overlay);
        s.set_str("cues", &c.cues.join(","));
        s.set_bool("pawn_hints", c.pawn_hints);
        s.set_bool("mentor_board", c.mentor_board);
        if !c.mentor_comment || s.bool("mentor_comment").is_some() {
            s.set_bool("mentor_comment", c.mentor_comment);
        }
        s.set_bool("cue_other", c.cue_other);
        s.set_bool("blunder_alert", c.blunder_alert);
        s.set_int("blunder_threshold", self.aids.threshold as i64);
        s.set_bool("show_targets", self.targets_kept.unwrap_or(self.show_targets));
        s.set_str("board_style", if self.scene.on { "3d" } else { "2d" });
        s.set_bool("analysis_visible", self.aids.visible);
        s.set_int("viewer_nodes", self.viewer_nodes as i64);
        if self.controls_saved != iq_sgwplay::controls::Controls::Auto || s.str("controls").is_some() {
            s.set_str("controls", self.controls_saved.key());
        }
        s.set_str("aids", &TICKS.iter().enumerate().filter(|(i, _)| c.on[*i]).map(|(_, t)| t.0).collect::<Vec<_>>().join(","));
        s
    }

    pub fn apply_settings(&mut self, s: &Settings) {
        self.settings = s.clone();
        let multiplayer = self.aids_kept.is_some();
        self.multiplayer_aids_back();
        if let Some(n) = s.str("opponent") {
            self.set_opponent(n);
        }
        match s.str("mode") {
            Some("ai") => self.mode_sel = 0,
            Some("human") => self.mode_sel = 1,
            Some("self") => self.mode_sel = 2,
            _ => {}
        }
        match s.str("side") {
            Some("w") => self.side_sel = 0,
            Some("b") => self.side_sel = 1,
            _ => {}
        }
        if let Some(b) = s.bool("rated") {
            self.rated_box = b;
        }
        if let Some(i) = s.int("timecontrol") {
            if (0..=crate::clock::HANDICAP as i64).contains(&i) {
                self.preset = i as usize;
            }
        }
        if let Some(h) = s.str("time_handicap") {
            let v: Vec<u32> = h.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if let [a, b, c, d] = v[..] {
                self.handicap = crate::clock::clamp_handicap([a, b, c, d]);
            }
        }
        if let Some(b) = s.bool("coach") {
            self.aids.coach = b;
        }
        if let Some(o) = s.str("overlay") {
            if crate::aids::OVERLAYS.iter().any(|(_, k)| *k == o) {
                self.aids.overlay = o.to_string();
            }
        }
        if let Some(c) = s.str("cues") {
            self.aids.cues = c.split(',').map(str::trim).filter(|k| kramnik::coach::CUES.contains(k)).map(String::from).collect();
        }
        if let Some(b) = s.bool("mentor_board") {
            self.aids.mentor_board = b;
        }
        if let Some(b) = s.bool("mentor_comment") {
            self.aids.mentor_comment = b;
        }
        if let Some(b) = s.bool("pawn_hints") {
            self.aids.pawn_hints = b;
        }
        if let Some(b) = s.bool("cue_other") {
            self.aids.cue_other = b;
        }
        if let Some(b) = s.bool("blunder_alert") {
            self.aids.blunder_alert = b;
        }
        if let Some(t) = s.int("blunder_threshold") {
            self.aids.threshold = t.clamp(50, 900) as i32;
        }
        if let Some(st) = s.str("board_style") {
            self.scene.on = st == "3d";
        }
        if let Some(b) = s.bool("show_targets") {
            self.show_targets = b;
        }
        if let Some(b) = s.bool("analysis_visible") {
            self.aids.visible = b;
        }
        if let Some(n) = s.int("viewer_nodes").filter(|n| (1_000..=50_000_000).contains(n)) {
            self.viewer_nodes = n as u32;
        }
        if let Some(c) = s.str("controls") {
            self.controls_saved = iq_sgwplay::controls::Controls::from_key(c);
            self.controls = self.controls_saved;
        }
        if let Some(list) = s.str("aids") {
            for k in list.split(',') {
                if let Some(i) = crate::aids::tick_index(k.trim()) {
                    self.aids.on[i] = true;
                }
            }
        }
        if multiplayer {
            self.multiplayer_aids_off();
        }
    }

    pub fn use_settings_file(&mut self, path: PathBuf, qsettings: &Path) {
        let s = Settings::load_or_import(&path, qsettings);
        self.apply_settings(&s);
        self.settings_path = Some(path);
        self.settings_saved = self.collect_settings().to_toml();
    }

    pub fn save_settings(&mut self) {
        let Some(p) = self.settings_path.clone() else { return };
        let s = self.collect_settings();
        let text = s.to_toml();
        if text != self.settings_saved {
            if s.save(&p).is_ok() {
                self.settings_saved = text;
            }
            self.settings = s;
        }
    }

    pub fn set_geometry(&mut self, w: i64, h: i64, pos: Option<(i64, i64)>) {
        self.settings.set_int("window_width", w);
        self.settings.set_int("window_height", h);
        if let Some((x, y)) = pos {
            self.settings.set_int("window_x", x);
            self.settings.set_int("window_y", y);
        }
    }

    pub fn saved_geometry(&self) -> Option<(i64, i64, Option<(i64, i64)>)> {
        let (w, h) = (self.settings.int("window_width")?, self.settings.int("window_height")?);
        Some((w, h, self.settings.int("window_x").zip(self.settings.int("window_y"))))
    }
}
