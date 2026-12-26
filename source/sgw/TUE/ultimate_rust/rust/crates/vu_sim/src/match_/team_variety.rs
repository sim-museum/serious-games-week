// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::release::Release;
use super::core::ix;
use std::collections::{BTreeMap, VecDeque};

pub const WINDOW: usize = 19;
pub const TV_MIN: usize = 10;
pub const DEMO_MIN: f64 = 15.0;

#[derive(Default, Clone, Debug)]
pub struct TeamVariety {
    pub hist: [VecDeque<String>; 2],
    pub n: [i64; 2],
    pub last_use: [BTreeMap<String, i64>; 2],
    pub lru_used: i64,
    pub barred_draws: i64,
    pub cands: BTreeMap<usize, i64>,
    pub draws: i64,
    pub topups: i64,
    pub redraws: i64,
}

impl TeamVariety {
    pub fn in_window(&self, t: i64, row: &str) -> bool {
        t >= 0 && self.hist[ix(t, 2)].iter().any(|r| r == row)
    }

    pub fn last_row(&self, t: i64) -> Option<String> {
        self.hist[ix(t, 2)].back().cloned()
    }

    pub fn note(&mut self, t: i64, row: &str) {
        let i = ix(t, 2);
        self.n[i] += 1;
        if !row.is_empty() {
            self.last_use[i].insert(row.to_string(), self.n[i]);
        }
        self.hist[i].push_back(row.to_string());
        while self.hist[i].len() > WINDOW {
            self.hist[i].pop_front();
        }
    }

    pub fn drew(&mut self, n: usize, topped: bool, first: bool) {
        if !first {
            self.redraws += 1;
            return;
        }
        *self.cands.entry(n).or_default() += 1;
        self.draws += 1;
        if topped {
            self.topups += 1;
        }
    }
}

pub fn row_of_throw(kind: &str, o: &Dict) -> String {
    let on = |k: &str| o.get(k, false).truthy();
    let has = |k: &str| o.has(k) && o.get(k, 0.0).f() > 0.0;
    let k = match kind {
        "cloud" => return "floater".into(),
        "upside_down_backhand" => return "udbh".into(),
        "blade" => return "hammer_lb".into(),
        "scoober" => return "hammer_rb".into(),
        "high_backhand" => return "bh_high".into(),
        "high_forehand" => return "fh_high".into(),
        "low_backhand" => return "bh_low".into(),
        "low_forehand" => return "fh_low".into(),
        "hammer" => {
            return if on("oi") {
                "hammer_lb"
            } else if on("io") {
                "hammer_rb"
            } else if has("arc") {
                "hammer_lt"
            } else {
                "hammer"
            }
            .into()
        }
        "backhand" => "bh",
        "forehand" => "fh",
        _ => return String::new(),
    };
    if has("floaty") {
        return "floater".into();
    }
    let bent = on("oi") || on("io");
    let side = if on("oi") { "_hyzer" } else { "_anhyzer" };
    if bent && has("bounce") {
        format!("{k}{side}_bounce")
    } else if on("low") {
        format!("{k}_low")
    } else if bent && has("hook") {
        format!("{k}{side}_hook")
    } else if bent {
        format!("{k}{side}")
    } else if has("high") {
        format!("{k}_high")
    } else if has("bounce") || on("touch") {
        format!("{k}_lt")
    } else if has("more") {
        format!("{k}_more")
    } else {
        k.to_string()
    }
}

pub fn row_of_release(r: &Release) -> String {
    let o = dict! {"io" => r.inside_out, "oi" => r.outside_in, "touch" => r.touch, "floaty" => r.floaty, "bounce" => r.bounce, "high" => r.high};
    row_of_throw(&r.kind, &o)
}

impl Match {
    pub fn tv_on(&self) -> bool {
        self.jv && self.tv_rule && self.bundle_on()
    }

    pub fn tv_rows_(&mut self, h: PId) -> Vec<&'static str> {
        let rows = self.bundle_rows_for();
        if !self.tv_on() {
            return rows;
        }
        let t = self.pl[h].team;
        let ok: Vec<&'static str> = rows.iter().copied().filter(|r| !self.tv.in_window(t, r)).collect();
        if ok.len() < rows.len() {
            self.tv.barred_draws += 1;
        }
        if ok.is_empty() { rows } else { ok }
    }

    pub fn tv_note_(&mut self, t: i64, row: &str, by_computer: bool) {
        if !self.tv_on() {
            return;
        }
        if by_computer && !row.is_empty() && self.tv.in_window(t, row) {
            self.tv.lru_used += 1;
        }
        self.tv.note(t, row);
    }

    pub fn ai_holds_for(&mut self, h: PId) -> bool {
        let keep = self.holder;
        self.holder = Some(h);
        let a = !self.is_human(self.pl[h].team) || self.ai_holds();
        self.holder = keep;
        a
    }
}
