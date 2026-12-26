// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const LT_BIN: f64 = 5.0;

pub fn sector_starts(track: &str) -> Vec<f64> {
    match track {
        "monza" => vec![0.0, 0.342361, 0.472561, 0.655202, 0.851958],
        "watglen" => vec![0.0, 0.415715, 0.775550],
        _ => vec![0.0, 1.0 / 3.0, 2.0 / 3.0],
    }
}

#[derive(Clone, Debug, Default)]
pub struct LapClock {
    pub cur: Vec<f64>, pub prev: Vec<f64>, pub hasprev: bool, pub laps: i64, pub lasts: f64, pub lastt: f64,
    pub secs: Vec<f64>, pub sec_t0: Vec<f64>, pub sec_now: Vec<f64>, pub sec_last: Vec<f64>, pub sec_best: Vec<f64>,
    pub sec_dnow: Vec<f64>, pub sec_dlast: Vec<f64>, pub sec_lastdone: i64, pub delta: f64, pub dvalid: bool,
    pub toff: f64,
}

fn all_nan(n: usize) -> Vec<f64> { vec![f64::NAN; n] }

impl LapClock {
    pub fn reset(&mut self, total: f64, fracs: &[f64]) {
        let n = (total / LT_BIN).ceil() as usize + 1;
        self.cur = all_nan(n); self.prev = all_nan(n); self.hasprev = false; self.laps = 0; self.lasts = 0.0; self.lastt = 0.0;
        self.secs = fracs.iter().map(|f| f * total).collect();
        let ns = fracs.len();
        self.sec_t0 = all_nan(ns); self.sec_t0[0] = 0.0;
        self.sec_now = all_nan(ns); self.sec_last = all_nan(ns); self.sec_best = all_nan(ns); self.sec_dnow = all_nan(ns); self.sec_dlast = all_nan(ns);
        self.sec_lastdone = 0; self.delta = 0.0; self.dvalid = false; self.cur[0] = 0.0; self.toff = 0.0;
    }

    fn close_sector(&mut self, j: usize) {
        let d = self.sec_now[j];
        self.sec_dnow[j] = d - self.sec_best[j];
        if self.sec_best[j].is_nan() || d < self.sec_best[j] { self.sec_best[j] = d; }
        self.sec_lastdone = j as i64 + 1;
    }

    pub fn lap_time_at(v: &[f64], s: f64) -> f64 {
        let x = s / LT_BIN;
        let k = ((x.floor() as i64) + 1).clamp(1, v.len() as i64 - 1) as usize;
        let f = (x - (k as f64 - 1.0)).clamp(0.0, 1.0);
        let a = v[k - 1]; let b = v[k];
        if a.is_nan() { f64::NAN } else if b.is_nan() { a } else { a + f * (b - a) }
    }

    fn fill(&mut self, s: f64, t: f64) {
        if s <= self.lasts { return; }
        let k0 = (self.lasts / LT_BIN).floor() as i64 + 2;
        let k1 = ((s / LT_BIN).floor() as i64 + 1).min(self.cur.len() as i64);
        let mut k = k0;
        while k <= k1 {
            let sk = (k - 1) as f64 * LT_BIN;
            self.cur[k as usize - 1] = self.lastt + (t - self.lastt) * (sk - self.lasts) / (s - self.lasts);
            k += 1;
        }
        for j in 1..self.secs.len() {
            let b = self.secs[j];
            if self.lasts < b && b <= s {
                let tb = self.lastt + (t - self.lastt) * (b - self.lasts) / (s - self.lasts);
                if !self.sec_t0[j - 1].is_nan() {
                    self.sec_now[j - 1] = tb - self.sec_t0[j - 1];
                    self.close_sector(j - 1);
                }
                self.sec_t0[j] = tb;
            }
        }
        self.lasts = s; self.lastt = t;
    }

    pub fn step(&mut self, s: f64, t: f64, laps: i64, total: f64, lastlap: f64, running: bool, fracs: &[f64]) {
        if self.cur.is_empty() || laps < self.laps { self.reset(total, fracs); }
        if laps > self.laps {
            if lastlap > 0.0 { self.fill(total, lastlap); }
            let ns = self.secs.len();
            if !self.sec_t0[ns - 1].is_nan() && lastlap > 0.0 {
                self.sec_now[ns - 1] = lastlap - self.sec_t0[ns - 1];
                self.close_sector(ns - 1);
            }
            self.sec_last = self.sec_now.clone(); self.sec_dlast = self.sec_dnow.clone();
            if lastlap > 0.0 {
                for k in (1..=self.cur.len()).rev() {
                    if !self.cur[k - 1].is_nan() { break; }
                    if (k - 1) as f64 * LT_BIN >= total - 1e-9 { self.cur[k - 1] = lastlap; } else { break; }
                }
            }
            let clean = !self.cur.iter().any(|x| x.is_nan());
            if clean { self.prev = self.cur.clone(); }
            self.hasprev = self.hasprev || clean;
            for x in self.cur.iter_mut() { *x = f64::NAN; }
            self.cur[0] = 0.0; self.lasts = 0.0; self.lastt = 0.0;
            for x in self.sec_t0.iter_mut() { *x = f64::NAN; }
            self.sec_t0[0] = 0.0;
            for x in self.sec_now.iter_mut() { *x = f64::NAN; }
            for x in self.sec_dnow.iter_mut() { *x = f64::NAN; }
            self.laps = laps; self.toff = 0.0;
        }
        if running && s > self.lasts && s - self.lasts < 400.0 { self.fill(s, t); }
        if running && s - self.lasts >= 400.0 { self.lasts = s; self.lastt = t; }
        if self.hasprev && running {
            let tp = Self::lap_time_at(&self.prev, s) - self.toff;
            self.dvalid = !tp.is_nan();
            if self.dvalid { self.delta = t - tp; }
        } else { self.dvalid = false; }
    }

    pub fn digest(v: &[f64]) -> (f64, f64) {
        let (mut n, mut s) = (0.0, 0.0);
        for x in v { if !x.is_nan() { n += 1.0; s += x; } }
        (n, s)
    }
}
