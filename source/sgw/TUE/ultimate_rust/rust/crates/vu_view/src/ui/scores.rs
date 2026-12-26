// SPDX-License-Identifier: MPL-2.0

use super::{Ctx, Ui};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use vu_sim::var::{Arr, Dict, Key, Var};

pub fn path(dir: &Path) -> PathBuf {
    dir.join("scores.json")
}

pub fn week_of(unix: f64, bias_min: f64) -> i64 {
    ((unix + bias_min * 60.0 - 4.0 * 86400.0) / (7.0 * 86400.0)).floor() as i64
}

fn score_week() -> i64 {
    if let Ok(w) = std::env::var("VU_SCORE_WEEK") {
        if let Ok(w) = w.parse() {
            return w;
        }
    }
    let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    let bias = std::process::Command::new("date")
        .arg("+%z")
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let sign = if s.starts_with('-') { -1.0 } else { 1.0 };
            let d = s.trim_start_matches(['+', '-']);
            (d.len() == 4).then(|| sign * (d[..2].parse::<f64>().unwrap_or(0.0) * 60.0 + d[2..].parse::<f64>().unwrap_or(0.0)))
        })
        .unwrap_or(0.0);
    week_of(unix, bias)
}

pub fn var_to_json(v: &Var) -> Value {
    match v {
        Var::Bool(b) => json!(b),
        Var::Int(i) => json!(i),
        Var::Float(f) => json!(f),
        Var::Str(s) => json!(&**s),
        Var::Arr(a) => Value::Array(a.items().iter().map(var_to_json).collect()),
        Var::Dict(d) => {
            let mut o = serde_json::Map::new();
            for (k, v) in d.items() {
                if let Key::S(k) = k {
                    o.insert(k.to_string(), var_to_json(&v));
                }
            }
            Value::Object(o)
        }
        _ => Value::Null,
    }
}

pub fn json_to_var(v: &Value) -> Var {
    match v {
        Value::Bool(b) => Var::Bool(*b),
        Value::Number(n) => n.as_i64().map(Var::Int).unwrap_or_else(|| Var::Float(n.as_f64().unwrap_or(0.0))),
        Value::String(s) => Var::Str(s.as_str().into()),
        Value::Array(a) => Var::Arr(Arr::from_vec(a.iter().map(json_to_var).collect())),
        Value::Object(o) => {
            let d = Dict::new();
            for (k, v) in o {
                d.set(k.as_str(), json_to_var(v));
            }
            Var::Dict(d)
        }
        Value::Null => Var::Nil,
    }
}

pub fn read(dir: &Path) -> Option<(Value, Vec<Value>, Vec<Value>)> {
    let text = std::fs::read_to_string(path(dir)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    if v["week"].as_i64() != Some(score_week()) {
        return None;
    }
    let list = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    Some((v["book"].clone(), list("games"), list("runs")))
}

pub fn write(dir: &Path, book: &Value, games: &[Value], runs: &[Value]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tail = |l: &[Value]| l[l.len().saturating_sub(20)..].to_vec();
    let v = json!({"week": score_week(), "book": book, "games": tail(games), "runs": tail(runs)});
    std::fs::write(path(dir), v.to_string())
}

impl Ui {
    fn keeps_scores(c: &Ctx) -> bool {
        c.h.persist && crate::netplay::not_joiner()
    }

    pub fn load_scores(&mut self, c: &mut Ctx) {
        if !Self::keeps_scores(c) {
            return;
        }
        if let Some((book, games, runs)) = read(&self.dir) {
            if let Var::Dict(d) = json_to_var(&book) {
                c.sim.m.score_book = d;
            }
            self.game_log = games;
            self.run_log = runs;
        }
    }

    pub fn save_scores(&mut self, c: &mut Ctx) {
        if !Self::keeps_scores(c) {
            return;
        }
        let book = var_to_json(&Var::Dict(c.sim.m.score_book.clone()));
        if let Err(e) = write(&self.dir, &book, &self.game_log, &self.run_log) {
            eprintln!("vu_view: scores not saved: {e}");
        }
    }

    pub fn archive_run(&mut self, c: &mut Ctx) {
        let rp = c.sim.m.practice_report().items();
        if rp.is_empty() {
            return;
        }
        let lines: Vec<String> = rp.iter().map(|l| l.s().to_string()).collect();
        self.run_log.push(json!({"when": crate::ui::record_now().replace('T', " "), "lines": lines}));
        self.save_scores(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_start_on_monday() {
        let mon = 4.0 * 86400.0;
        assert_eq!(week_of(mon, 0.0), 0);
        assert_eq!(week_of(mon - 1.0, 0.0), -1);
        assert_eq!(week_of(mon + 7.0 * 86400.0 - 1.0, 0.0), 0);
        assert_eq!(week_of(mon + 7.0 * 86400.0, 0.0), 1);
        assert_eq!(week_of(mon + 7.0 * 3600.0, -480.0), -1);
        assert_eq!(week_of(mon + 8.0 * 3600.0, -480.0), 0);
    }

    #[test]
    fn book_round_trips_and_a_new_week_zeroes() {
        let dir = std::env::temp_dir().join(format!("vu_scores_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let book = Dict::new();
        book.set("throw 12", vu_sim::dict! {"best" => 71, "last" => 64, "plays" => 5});
        let j = var_to_json(&Var::Dict(book));
        let games: Vec<Value> = (0..25).map(|i| json!({"mode": "match", "score": i})).collect();
        std::env::set_var("VU_SCORE_WEEK", "2900");
        write(&dir, &j, &games, &[json!({"when": "x", "lines": ["TOTAL 70"]})]).unwrap();
        let (b, g, r) = read(&dir).expect("this week's file");
        let back = json_to_var(&b).dict();
        let e = back.get("throw 12", Var::Nil).dict();
        assert_eq!((e.get("best", 0).i(), e.get("last", 0).i(), e.get("plays", 0).i()), (71, 64, 5));
        assert_eq!(g.len(), 20, "the last 20 games kept");
        assert_eq!(g[19]["score"], 24);
        assert_eq!(r.len(), 1);
        std::env::set_var("VU_SCORE_WEEK", "2901");
        assert!(read(&dir).is_none(), "a new week starts at nothing");
        std::env::remove_var("VU_SCORE_WEEK");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
