// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::compat::Compat;
use crate::incidents::Incidents;

pub fn fmt_lap(s: f64, julia_ms_overflow: bool) -> String {
    let mut m = (s / 60.0).floor() as i64;
    let sec = s - 60.0 * m as f64;
    let mut si = sec.floor() as i64;
    let mut ms = ((sec - si as f64) * 1000.0).round_ties_even() as i64;
    if ms >= 1000 && !julia_ms_overflow {
        ms = 0; si += 1;
        if si >= 60 { si = 0; m += 1; }
    }
    format!("{m}:{si:02}.{ms:03}")
}

#[derive(Clone, Debug)]
pub struct ResultInput {
    pub order: Vec<(i64, f64)>, pub t: f64, pub laps_r: i64, pub best_lap: f64, pub player_laps: Vec<f64>, pub grid: i64, pub finpos: i64,
    pub ai_best: Vec<f64>, pub inc: Incidents, pub green_t: f64,
    pub you_status: String, pub stopped: bool, pub laps: i64,
}

impl ResultInput {
    pub fn render(&self, track: &str, names: &dyn Fn(i64) -> String, compat: &Compat) -> String {
        let fmt_lap = |s: f64| fmt_lap(s, compat.fmt_lap_ms_overflow);
        let ystat = |id: i64| -> String { if id == 0 && !self.you_status.is_empty() { self.you_status.clone() } else { self.inc.status(id).to_string() } };
        let lead_prog = self.order[0].1;
        let laps = self.laps_r as f64;
        let est_time = |prog: f64| self.t * laps / prog.max(0.01);
        let lead_est = est_time(lead_prog);
        let (mut best_any, mut who) = if self.best_lap > 0.0 { (self.best_lap, "You".to_string()) } else { (f64::INFINITY, "-".to_string()) };
        for (i, b) in self.ai_best.iter().enumerate() { if *b < best_any { best_any = *b; who = names(i as i64 + 1); } }
        let mut o = String::new();
        let total = if self.green_t.is_finite() { self.t - self.green_t } else { self.t };
        o += &format!("track\t{track}\nlaps\t{}\n", self.laps_r);
        let y0 = ystat(0);
        o += &format!("you_pos\t{}\nfield\t{}\n", if y0.is_empty() { self.finpos.to_string() } else { y0.clone() }, self.order.len());
        if let Some(d) = self.inc.dsq.get(&0) { o += &format!("you_dsq\t{d}\n"); }
        o += &format!("you_start\t{}\n", self.grid);
        o += &format!("you_best\t{}\nyou_total\t{}\n", if self.best_lap > 0.0 { fmt_lap(self.best_lap) } else { "-".into() }, fmt_lap(total));
        o += &format!("best_any\t{}\t{who}\n", if best_any.is_finite() { fmt_lap(best_any) } else { "-".into() });
        o += &format!("you_laps\t{}\n", self.player_laps.iter().map(|t| fmt_lap(*t)).collect::<Vec<_>>().join(","));
        o += &format!("win_total\t{}\n", if self.stopped { "-".into() } else { fmt_lap(lead_est) });
        if self.you_status == "DNF" { o += &format!("you_done\t{}\nyou_rank\t{}\n", self.laps, self.finpos); }
        if self.stopped { o += "stopped\t1\n"; }
        for (p0, (id, prog)) in self.order.iter().enumerate() {
            let p = p0 + 1;
            let laps_down = (lead_prog - prog).floor() as i64;
            let lap_s = || format!("+{laps_down} lap{}", if laps_down > 1 { "s" } else { "" });
            let mut gap = if p == 1 { fmt_lap(lead_est) } else if laps_down >= 1 { lap_s() } else { format!("+{}", fmt_lap(est_time(*prog) - lead_est)) };
            let st = ystat(*id);
            if st == "DNF" || self.stopped { gap = if laps_down >= 1 { lap_s() } else { "-".into() }; }
            let shown = if st.is_empty() { gap } else if st == "DSQ" { "-".into() } else { gap };
            o += &format!("P{p}\t{}\t{shown}\t{}x\t{st}\n", names(*id), self.inc.points(*id));
        }
        o
    }
}
