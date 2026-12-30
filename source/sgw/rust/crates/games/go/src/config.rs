// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

use crate::ai::{self, Settings};
use serde_json::{json, Map, Value};

const DEFAULTS: &str = r#"{
 "general": {"sgf_load": "~/Downloads", "sgf_save": "./sgfout", "lang": "en", "load_sgf_rewind": true, "anim_pv_time": 0.5,
   "anim_pv_moves": 100, "debug_level": 0, "load_fast_analysis": false},
 "engine": {"backend": "", "katago": "", "altcommand": "", "remote_url": "", "model": "",
   "humanlike_model": "", "config": "", "fast_visits": 25, "max_time": 8.0,
   "wide_root_noise": 0.04},
 "ui_state": {"restoresize": true, "sabaki_tree": false, "rotation": 0, "pondering": false},
 "timer": {"byo_length": 60, "byo_periods": 10, "minimal_use": 0, "main_time": 0, "sound": true},
 "game": {"size": "19", "komi": 6.5, "handicap": 0, "rules": "japanese", "setup_advantage": 20, "setup_move": 100},
 "single": {"size": "7", "komi": 7.5, "handicap": 0, "rules": "japanese", "teaching": true, "ai": "ai:human"},
 "net": {"size": "7", "komi": 7.5, "handicap": 0, "rules": "japanese"},
 "trainer": {"theme": "theme:normal", "num_undo_prompts": [1, 1, 1, 0.5, 0, 0], "eval_thresholds": [12, 6, 3, 1.5, 0.5, 0],
   "save_feedback": [true, true, true, true, false, false], "show_dots": [true, true, true, true, true, true],
   "extra_precision": false, "save_analysis": false, "save_marks": false, "low_visits": 25, "eval_on_show_last": 3,
   "show_move_numbers": false, "top_moves_show": "top_move_delta_score", "top_moves_show_secondary": "top_move_visits",
   "eval_show_ai": true, "lock_ai": false}
}"#;

const SECTIONS: [&str; 5] = ["general", "timer", "game", "trainer", "ai"];

pub const HUMAN_WEAKEST_KYU: i64 = 20;
const HUMAN_OLD_DEFAULT_KYU: i64 = 8;

#[derive(Debug, Clone)]
pub struct Config {
    pub data: Map<String, Value>,
    pub path: Option<PathBuf>,
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("sgw").join("go.toml")
}

impl Default for Config {
    fn default() -> Self {
        Config::defaults()
    }
}

impl Config {
    pub fn defaults() -> Config {
        let mut data = match serde_json::from_str::<Value>(DEFAULTS) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        };
        let mut ai_sec = ai::ai_defaults();
        if let Some(Value::Object(h)) = ai_sec.get_mut(crate::ai_constants::AI_HUMAN) {
            h.insert("human_kyu_rank".into(), json!(HUMAN_WEAKEST_KYU));
        }
        data.insert("ai".into(), Value::Object(ai_sec));
        Config { data, path: None }
    }

    fn upgrade_from_before_single(&mut self) {
        if !self.data.contains_key("single") {
            self.human_old_default_to_weakest();
        }
    }

    fn human_old_default_to_weakest(&mut self) {
        let old = self.get("ai/ai:human").and_then(|h| h.get("human_kyu_rank")).and_then(|v| v.as_f64());
        if old == Some(HUMAN_OLD_DEFAULT_KYU as f64) {
            if let Some(Value::Object(h)) = self.data.get_mut("ai").and_then(|a| a.get_mut(crate::ai_constants::AI_HUMAN)) {
                h.insert("human_kyu_rank".into(), json!(HUMAN_WEAKEST_KYU));
            }
        }
    }

    fn complete(&mut self) {
        let d = Config::defaults();
        for (sec, dv) in d.data {
            match (self.data.get_mut(&sec), dv) {
                (Some(Value::Object(mine)), Value::Object(dm)) => {
                    for (k, v) in dm {
                        mine.entry(k).or_insert(v);
                    }
                }
                (None, dv) => {
                    self.data.insert(sec, dv);
                }
                _ => {}
            }
        }
    }

    pub fn load(path: &Path) -> Config {
        let mut c = Config::defaults();
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(Value::Object(m)) = toml::from_str::<Value>(&text) {
                let mut file = Config { data: m, path: None };
                file.upgrade_from_before_single();
                for (k, v) in file.data {
                    c.data.insert(k, v);
                }
            }
        }
        c.complete();
        c.path = Some(path.to_path_buf());
        c
    }

    pub fn first_run(path: &Path, katrain_json: Option<&Path>) -> Config {
        if path.is_file() {
            return Config::load(path);
        }
        let mut c = Config::defaults();
        c.path = Some(path.to_path_buf());
        if let Some(j) = katrain_json {
            if let Ok(text) = std::fs::read_to_string(j) {
                if let Ok(Value::Object(m)) = serde_json::from_str::<Value>(&text) {
                    for sec in SECTIONS {
                        if let Some(Value::Object(src)) = m.get(sec) {
                            if let Value::Object(dst) = c.data.entry(sec).or_insert_with(|| json!({})) {
                                for (k, v) in src {
                                    if sec == "general" && !["sgf_load", "sgf_save", "lang", "load_sgf_rewind", "load_fast_analysis", "anim_pv_time", "anim_pv_moves", "debug_level"].contains(&k.as_str()) {
                                        continue;
                                    }
                                    dst.insert(k.clone(), v.clone());
                                }
                            }
                        }
                    }
                }
                c.human_old_default_to_weakest();
            }
        }
        c.complete();
        let _ = c.save();
        c
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(p) = &self.path else { return Ok(()) };
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        let text = toml::to_string(&Value::Object(self.data.clone())).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, p).map_err(|e| format!("{}: {e}", p.display()))
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        let (sec, k) = key.split_once('/')?;
        self.data.get(sec)?.get(k)
    }

    pub fn f(&self, key: &str, default: f64) -> f64 {
        self.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
    }

    pub fn b(&self, key: &str, default: bool) -> bool {
        self.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
    }

    pub fn s(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => default.to_string(),
        }
    }

    pub fn list_f(&self, key: &str) -> Vec<f64> {
        self.get(key).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default()
    }

    pub fn list_b(&self, key: &str) -> Vec<bool> {
        self.get(key).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_bool()).collect()).unwrap_or_default()
    }

    pub fn set(&mut self, key: &str, v: Value) {
        if let Some((sec, k)) = key.split_once('/') {
            if let Value::Object(m) = self.data.entry(sec.to_string()).or_insert_with(|| json!({})) {
                m.insert(k.to_string(), v);
            }
        }
    }

    pub fn ai(&self, strategy: &str) -> Settings {
        let mut s = ai::default_settings(strategy).unwrap_or_default();
        if let Some(Value::Object(m)) = self.data.get("ai").and_then(|a| a.get(strategy)) {
            for (k, v) in m {
                s.insert(k.clone(), v.clone());
            }
        }
        s
    }

    pub fn set_ai(&mut self, strategy: &str, s: Settings) {
        if let Value::Object(m) = self.data.entry("ai").or_insert_with(|| json!({})) {
            m.insert(strategy.to_string(), Value::Object(s));
        }
    }

    pub fn trainer_thresholds(&self) -> Vec<f64> {
        let v = self.list_f("trainer/eval_thresholds");
        if v.is_empty() { vec![12.0, 6.0, 3.0, 1.5, 0.5, 0.0] } else { v }
    }
}
