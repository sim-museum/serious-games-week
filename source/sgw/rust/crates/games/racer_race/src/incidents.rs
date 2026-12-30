// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Rules {
    pub inc_on: bool, pub inc_limit: i64, pub inc_every: i64, pub inc_max: i64, pub bf_laps: i64, pub dt_kmh: f64, pub seq_s: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Incidents {
    pub live: bool,
    pub pts: BTreeMap<i64, i64>,
    pub seq: BTreeMap<i64, (f64, i64)>,
    pub due: BTreeMap<i64, i64>,
    pub deadline: BTreeMap<i64, i64>,
    pub next: BTreeMap<i64, i64>,
    pub dsq: BTreeMap<i64, String>,
    pub nc: BTreeMap<i64, bool>,
    pub pit: (bool, f64),
}

impl Incidents {
    pub fn points(&self, k: i64) -> i64 { self.pts.get(&k).copied().unwrap_or(0) }
    pub fn pending(&self, k: i64) -> bool { self.due.get(&k).copied().unwrap_or(0) > 0 && !self.dsq.contains_key(&k) }
    pub fn status(&self, k: i64) -> &'static str {
        if self.dsq.contains_key(&k) { "DSQ" } else if self.nc.get(&k).copied().unwrap_or(false) { "NC" } else { "" }
    }

    fn do_dsq(&mut self, k: i64, why: String) { self.dsq.entry(k).or_insert(why); }

    pub fn add(&mut self, r: &Rules, k: i64, pts: i64, t: f64) -> i64 {
        if !(r.inc_on && self.live) { return 0; }
        let sq = self.seq.get(&k).copied().unwrap_or((f64::NEG_INFINITY, 0));
        let inseq = t - sq.0 <= r.seq_s;
        let add = if inseq { (pts - sq.1).max(0) } else { pts };
        self.seq.insert(k, (t, if inseq { pts.max(sq.1) } else { pts }));
        if add > 0 || (pts == 0 && !inseq) {
            let p = self.points(k) + add;
            self.pts.insert(k, p);
            if add > 0 { self.check(r, k); }
        }
        add
    }

    fn check(&mut self, r: &Rules, k: i64) {
        if !(r.inc_limit > 0 && !self.dsq.contains_key(&k)) { return; }
        let p = self.points(k);
        if r.inc_max > 0 && p >= r.inc_max { return self.do_dsq(k, format!("{p}x incidents (the maximum is {}x)", r.inc_max)); }
        let mut nx = self.next.get(&k).copied().unwrap_or(r.inc_limit);
        while p >= nx {
            *self.due.entry(k).or_insert(0) += 1;
            self.deadline.insert(k, -1);
            nx += r.inc_every.max(1);
        }
        self.next.insert(k, nx);
    }

    pub fn lap(&mut self, r: &Rules, k: i64, lap: i64) {
        if !(self.live && self.pending(k)) { return; }
        let d = self.deadline.get(&k).copied().unwrap_or(-1);
        if d < 0 { self.deadline.insert(k, lap + r.bf_laps); return; }
        if lap > d { self.do_dsq(k, format!("the black flag not served within {} laps", r.bf_laps)); }
    }

    pub fn rule_flag(&mut self, k: i64) {
        *self.due.entry(k).or_insert(0) += 1;
        self.deadline.insert(k, -1);
    }

    pub fn serve(&mut self, k: i64) -> bool {
        if !self.pending(k) { return false; }
        *self.due.get_mut(&k).unwrap() -= 1;
        self.deadline.insert(k, -1);
        true
    }

    pub fn player_step(&mut self, r: &Rules, laps: i64, inbox: bool, v: f64) {
        if !self.live { return; }
        self.lap(r, 0, laps);
        if !self.pending(0) { self.pit = (false, 0.0); return; }
        let (was, vmax) = self.pit;
        if inbox {
            self.pit = (true, vmax.max(v));
        } else if was {
            self.pit = (false, 0.0);
            if 3.6 * vmax <= r.dt_kmh { self.serve(0); }
        }
    }
}
