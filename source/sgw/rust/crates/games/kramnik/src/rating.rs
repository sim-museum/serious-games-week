// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::personalities::py_round;
use crate::pyjson::dumps;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

pub const PROVISIONAL: i64 = 20;
pub const LEVELS: [(&str, i64); 6] = [
    ("I know how the pieces move", 800),
    ("I play now and then", 1100),
    ("I play regularly, with a club or online", 1500),
    ("I am a strong club player", 1700),
    ("I am an expert or tournament player", 2000),
    ("I hold a master title", 2300),
];

pub fn expected(r: f64, opp: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf((opp - r) / 400.0))
}

pub fn k_factor(opp_games: i64) -> f64 {
    32.0 * (PROVISIONAL.min(opp_games.max(3))) as f64 / PROVISIONAL as f64
}

pub fn change(r: i64, opp: i64, games: i64, score: f64, opp_games: i64) -> f64 {
    if games < PROVISIONAL {
        return ((r * games + opp) as f64 + 400.0 * (2.0 * score - 1.0)) / (games + 1) as f64 - r as f64;
    }
    k_factor(opp_games) * (score - expected(r as f64, opp as f64))
}

pub fn changes(r: i64, opp: i64, games: i64, opp_games: i64) -> [i64; 3] {
    [0.0, 0.5, 1.0].map(|s| py_round(change(r, opp, games, s, opp_games)))
}

pub fn profile_path() -> PathBuf {
    let base = match std::env::var("KRAMNIK_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share/kramnikChess"),
    };
    base.join("profile.json")
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub rating: i64,
    pub games: i64,
    pub history: Vec<Value>,
    pub path: PathBuf,
}

fn score_json(s: f64) -> Value {
    if s == 1.0 {
        json!(1)
    } else if s == 0.0 {
        json!(0)
    } else {
        json!(s)
    }
}

impl Profile {
    pub fn new(name: &str, rating: i64, path: Option<PathBuf>) -> Profile {
        Profile { name: name.into(), rating, games: 0, history: vec![], path: path.unwrap_or_else(profile_path) }
    }

    pub fn provisional(&self) -> bool {
        self.games < PROVISIONAL
    }

    pub fn preview(&self, opp_rating: i64) -> [i64; 3] {
        let mut c = changes(self.rating, opp_rating, self.games, PROVISIONAL);
        if crate::fixes::on(crate::fixes::Fix::RatingPreviewFloor) {
            for d in c.iter_mut() {
                *d = (*d).max(100 - self.rating);
            }
        }
        c
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_at(&mut self, opponent: &str, opp_rating: i64, score: f64, colour: &str, plies: i64, pgn: &str, now: i64) -> i64 {
        let delta = py_round(change(self.rating, opp_rating, self.games, score, PROVISIONAL));
        let before = self.rating;
        self.rating = (self.rating + delta).max(100);
        self.games += 1;
        self.history.push(json!({"time": now, "opponent": opponent, "opponent_rating": opp_rating,
            "result": score_json(score), "before": before, "after": self.rating, "colour": colour, "plies": plies,
            "pgn": pgn}));
        let _ = self.save();
        self.rating - before
    }

    pub fn to_json(&self) -> Value {
        json!({"name": self.name, "rating": self.rating, "games": self.games, "history": self.history})
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(d) = self.path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut tmp = self.path.as_os_str().to_owned();
        tmp.push(".tmp");
        std::fs::write(&tmp, dumps(&self.to_json(), Some(1)))?;
        std::fs::rename(&tmp, &self.path)
    }

    pub fn load(path: Option<&Path>) -> Option<Profile> {
        let p = path.map(Path::to_path_buf).unwrap_or_else(profile_path);
        let d: Value = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
        Some(Profile {
            name: d.get("name").and_then(Value::as_str).unwrap_or("Player").to_string(),
            rating: d.get("rating")?.as_i64().or_else(|| d.get("rating")?.as_f64().map(|f| f as i64))?,
            games: d.get("games").and_then(Value::as_i64).unwrap_or(0),
            history: d.get("history").and_then(Value::as_array).cloned().unwrap_or_default(),
            path: p,
        })
    }
}

fn adjourned_path(profile: &Path) -> PathBuf {
    profile.parent().map(Path::to_path_buf).unwrap_or_default().join("adjourned.json")
}

pub fn save_adjourned(profile: &Path, state: &Map<String, Value>) -> std::io::Result<()> {
    let p = adjourned_path(profile);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut tmp = p.as_os_str().to_owned();
    tmp.push(".tmp");
    std::fs::write(&tmp, dumps(&Value::Object(state.clone()), None))?;
    std::fs::rename(&tmp, &p)
}

pub fn load_adjourned(profile: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(adjourned_path(profile)).ok()?).ok()
}

pub fn clear_adjourned(profile: &Path) {
    let _ = std::fs::remove_file(adjourned_path(profile));
}
