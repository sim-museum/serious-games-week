// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::config::Config;
use crate::sgf::Tree;

#[derive(Clone, Debug, PartialEq)]
pub struct TimeLimit {
    pub main_secs: f64,
    pub byo_secs: f64,
    pub periods: u32,
    pub canadian: Option<(u32, f64)>,
}

fn num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r.fract() == 0.0 { format!("{}", r as i64) } else { format!("{r}") }
}

pub fn handicap_colour(cfg: &Config) -> Option<usize> {
    if !cfg.b("timer/handicap_on", false) {
        return None;
    }
    Some(usize::from(cfg.s("timer/handicap_colour", "B") == "W"))
}

impl TimeLimit {
    pub fn from_cfg(cfg: &Config, colour: usize) -> TimeLimit {
        let own = handicap_colour(cfg) == Some(colour);
        let get = |key: &str, default: f64| {
            let common = cfg.f(&format!("timer/{key}"), default);
            if own { cfg.f(&format!("timer/handicap_{key}"), common) } else { common }
        };
        let canadian = cfg.s("timer/kind", "byoyomi") == "canadian";
        TimeLimit {
            main_secs: get("main_time", 0.0).max(0.0) * 60.0,
            byo_secs: get("byo_length", 30.0).max(1.0),
            periods: get("byo_periods", 5.0).max(1.0) as u32,
            canadian: canadian.then(|| (get("canadian_stones", 10.0).max(1.0) as u32, get("canadian_minutes", 5.0).max(0.1) * 60.0)),
        }
    }

    pub fn both(cfg: &Config) -> [TimeLimit; 2] {
        [TimeLimit::from_cfg(cfg, 0), TimeLimit::from_cfg(cfg, 1)]
    }

    pub fn text(&self) -> String {
        let main = if self.main_secs > 0.0 { format!("{} min + ", num(self.main_secs / 60.0)) } else { String::new() };
        match self.canadian {
            Some((stones, secs)) => format!("{main}{stones} stones in {} min", num(secs / 60.0)),
            None => format!("{main}{} x {} s", self.periods, num(self.byo_secs)),
        }
    }

    pub fn sgf_overtime(&self) -> String {
        match self.canadian {
            Some((stones, secs)) => format!("{stones}/{} Canadian", num(secs)),
            None => format!("{}x{} byo-yomi", self.periods, num(self.byo_secs)),
        }
    }
}

pub fn differ(l: &[TimeLimit; 2]) -> bool {
    l[0] != l[1]
}

pub fn sides_text(b: &str, w: &str) -> String {
    format!("Black {b}, White {w}")
}

pub fn write_props(tree: &mut Tree, l: &[TimeLimit; 2]) {
    if differ(l) {
        if l[0].main_secs == l[1].main_secs {
            tree.set_property(0, "TM", vec![num(l[0].main_secs)]);
        } else {
            tree.clear_property(0, "TM");
        }
        tree.set_property(0, "OT", vec![format!("Black: {}; White: {}", l[0].text(), l[1].text())]);
        tree.set_property(0, "BTL", vec![l[0].text()]);
        tree.set_property(0, "WTL", vec![l[1].text()]);
    } else {
        tree.set_property(0, "TM", vec![num(l[0].main_secs)]);
        tree.set_property(0, "OT", vec![l[0].sgf_overtime()]);
        tree.clear_property(0, "BTL");
        tree.clear_property(0, "WTL");
    }
}

pub fn side_limits_from_tree(tree: &Tree) -> Option<[String; 2]> {
    let root = tree.node(0);
    let b = root.get("BTL").map(str::trim).filter(|s| !s.is_empty())?;
    let w = root.get("WTL").map(str::trim).filter(|s| !s.is_empty())?;
    (b != w).then(|| [b.to_string(), w.to_string()])
}

