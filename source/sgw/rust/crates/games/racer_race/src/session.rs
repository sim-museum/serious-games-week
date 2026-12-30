// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::compat::Compat;
use crate::incidents::{Incidents, Rules};
use crate::input::{Cfg, Ev, FrameIn};
use crate::lapclock::{sector_starts, LapClock};
use crate::pit::{AiPit, PitCfg, PitOut, Pits};
use crate::result::ResultInput;

#[derive(Clone, Debug)]
pub struct Race {
    pub cfg: Cfg,
    pub rules: Rules,
    pub compat: Compat,
    fracs: Vec<f64>,
    pub phase: String,
    pub go: bool, pub done: bool,
    pub cd_armed: bool, pub cd_t0: f64, pub cd_left: f64, pub green_t: f64, pub ai_release: f64,
    pub grid: i64, pub finpos: i64,
    pub laps: i64, pub prev_laps: i64, pub prog: f64, pub s_prev: f64,
    pub lap_t0: f64, pub last_lap: f64, pub best_lap: f64, pub player_laps: Vec<f64>,
    pub ai_lap_prev: Vec<i64>, pub ai_lapt0: Vec<f64>, pub ai_best: Vec<f64>,
    pub enter_prev: bool,
    pub inc: Incidents,
    pub lc: LapClock,
    pub stand: Vec<(i64, f64)>,
    pub finish: Option<ResultInput>,
    prev_ai: Option<(Vec<i64>, Vec<f64>)>,
    inc_start: Incidents,
    pub pits: Option<Pits>, pub pit_out: Option<PitOut>,
    pub mishaps: Option<Vec<f64>>, last_post: Vec<AiPit>,
}

pub fn prog_delta(ps: f64, prev: f64, total: f64, teleport: bool) -> f64 {
    if teleport { return 0.0; }
    let mut ds = ps - prev;
    if ds < -total / 2.0 { ds += total; }
    if ds > total / 2.0 { ds -= total; }
    if ds.abs() < total * 0.4 { ds } else { 0.0 }
}

fn apply_event(inc: &mut Incidents, rules: &crate::incidents::Rules, e: &Ev) {
    match *e {
        Ev::Inc { car, pts, t } => { inc.add(rules, car, pts, t); }
        Ev::Serve { car } => { inc.serve(car); }
        Ev::Lap { car, lap } => inc.lap(rules, car, lap),
        Ev::RuleFlag { car } => inc.rule_flag(car),
    }
}

impl Race {
    pub fn new(cfg: Cfg, track: &str, compat: Compat) -> Race {
        let n = cfg.nai;
        let rules = Rules { inc_on: cfg.inc_on, inc_limit: cfg.inc_limit, inc_every: cfg.inc_every, inc_max: cfg.inc_max, bf_laps: cfg.bf_laps, dt_kmh: cfg.dt_kmh, seq_s: cfg.seq_s };
        Race {
            phase: (if cfg.do_qual { "practice" } else { "race" }).into(), go: !cfg.hold_start, done: false,
            cd_armed: false, cd_t0: -1.0, cd_left: -1.0, green_t: f64::NAN, ai_release: -1.0, grid: 0, finpos: 0,
            laps: cfg.s0_laps, prev_laps: cfg.s0_laps, prog: 0.0, s_prev: cfg.s0_s,
            lap_t0: cfg.s0_t, last_lap: 0.0, best_lap: 0.0, player_laps: Vec::new(),
            ai_lap_prev: vec![0; n], ai_lapt0: vec![0.0; n], ai_best: vec![f64::INFINITY; n],
            enter_prev: false, inc: Incidents::default(), lc: LapClock::default(), stand: Vec::new(), finish: None, prev_ai: None, inc_start: Incidents::default(), pits: None, pit_out: None, mishaps: None, last_post: Vec::new(),
            fracs: sector_starts(track), rules, compat, cfg,
        }
    }

    pub fn enable_pits(&mut self, cfg: PitCfg) { self.pits = Some(Pits::new(cfg, self.cfg.nai)); }

    fn restart(&mut self, f: &FrameIn) {
        self.laps = 0; self.lap_t0 = f.t_top; self.last_lap = 0.0; self.best_lap = 0.0; self.prev_laps = 0;
        self.done = false; self.player_laps.clear(); self.finpos = 0; self.grid = 0; self.finish = None;
        self.prog = 0.0;
        if !f.ps.is_nan() { self.s_prev = f.ps; }
        self.phase = (if self.cfg.do_qual { "practice" } else { "race" }).into();
        self.go = !self.cfg.hold_start;
        self.cd_t0 = -1.0; self.cd_left = -1.0; self.cd_armed = false; self.green_t = f64::NAN;
        let live = self.inc.live; self.inc = Incidents::default(); self.inc.live = live;
        for v in self.ai_lapt0.iter_mut() { *v = f.t_top; }
        for v in self.ai_lap_prev.iter_mut() { *v = 0; }
        for v in self.ai_best.iter_mut() { *v = f64::INFINITY; }
        if let Some(p) = self.pits.as_mut() {
            p.reset_player();
            for a in p.ai.iter_mut() { *a = AiPit::default(); }
        }
        for a in self.last_post.iter_mut() { *a = AiPit::default(); }
    }

    fn pit_step(&mut self, f: &FrameIn) {
        let (Some(pits), Some(pi)) = (self.pits.as_mut(), f.pit.as_ref()) else { return };
        let free = pi.ai.is_empty() && self.cfg.nai > 0;
        if free {
            let (pinned, restore) = if pi.p.ran { pits.player_step(f.t, f.v, self.laps, &pi.p) } else { (false, false) };
            let mut o = PitOut { rdrive: vec![(f64::NAN, f64::NAN); self.cfg.nai], cdrive: vec![(f64::NAN, f64::NAN); self.cfg.nai], ..Default::default() };
            o.pinned = pinned; o.restore = restore;
            pits.tally(&o);
            self.pit_out = Some(o);
            return;
        }
        self.mishaps = match pi.mish { Some(st) if pits.cfg.mishap_on => Some(crate::pit::start_mishaps(st, self.cfg.nai)), _ => None };
        let mut ext = 0;
        if !self.last_post.is_empty() { ext = pits.adopt(&self.last_post); if ext > 0 { pits.ext_log.push((pits.ext_log.len(), ext)); } }
        let (pinned, restore) = if pi.p.ran { pits.player_step(f.t, f.v, self.laps, &pi.p) } else { (false, false) };
        let mut scratch = self.inc_start.clone(); let mut applied = 0usize;
        let rules = &self.rules;
        let mut at = |nev: usize, k: i64| -> (bool, bool) {
            while applied < nev.min(f.events.len()) { apply_event(&mut scratch, rules, &f.events[applied]); applied += 1; }
            (scratch.pending(k), scratch.dsq.contains_key(&k))
        };
        let mut o = pits.ai_step(pi, &f.ai_lap, &f.ai_v, self.laps, self.cfg.laps_r, &mut at);
        o.pinned = pinned; o.restore = restore; o.ext = ext;
        for (a, t) in pits.ai.iter_mut().zip(pi.ai.iter()) { if a.out.is_none() && t.post.out.is_some() { a.out = t.post.out; pits.ext_total += 1; pits.ext_out += 1; } }
        pits.tally(&o);
        self.last_post = pi.ai.iter().map(|a| a.post.clone()).collect();
        self.pit_out = Some(o);
    }

    pub fn standings(&self, ai_lap: &[i64], ai_s: &[f64]) -> Vec<(i64, f64)> {
        let mut e: Vec<(i64, f64)> = vec![(0, self.prog / self.cfg.cl_total)];
        for i in 0..ai_lap.len() {
            e.push((i as i64 + 1, ai_lap[i] as f64 + (ai_s[i] % self.cfg.ail_total) / self.cfg.ail_total));
        }
        e.sort_by(|a, b| (-a.1).total_cmp(&(-b.1)));
        e
    }

    fn practice_end(&mut self, f: &FrameIn) {
        if self.phase == "practice" && ((f.accel && !self.enter_prev) || f.t_top >= self.cfg.practice_sec) {
            self.phase = "race".into();
            self.cd_t0 = f.t_top;
            if !self.compat.practice_laps_wait_for_green { self.prog = 0.0; }
            self.laps = 0; self.last_lap = 0.0; self.best_lap = 0.0; self.done = false; self.lap_t0 = f.t_top;
        }
        self.enter_prev = f.accel;
    }

    fn countdown(&mut self, f: &FrameIn) {
        let c = &self.cfg;
        if c.countdown > 0.0 && c.hold_start && !self.go && self.phase == "race" {
            if c.arm_after > 0.0 && !self.cd_armed && f.t_top >= c.arm_after { self.cd_armed = true; self.cd_t0 = f.t_top; }
            if c.start_arm && !self.cd_armed {
                assert!(c.arm_key <= 0.0, "a key-armed countdown is not in the trace");
            } else if self.cd_t0 < 0.0 { self.cd_t0 = f.t_top; }
            if !(c.start_arm && !self.cd_armed) { self.cd_left = c.countdown - (f.t_top - self.cd_t0); }
            if self.cd_left <= 0.0 && !(c.start_arm && !self.cd_armed) {
                self.cd_left = 0.0;
                self.go = true; self.lap_t0 = f.t_top; self.green_t = f.t_top;
                self.ai_release = f.t_top + c.head_start;
            }
        } else if self.go && self.cd_left >= 0.0 {
            self.cd_left = if (f.t_top - self.cd_t0 - c.countdown) < 1.5 { 0.0 } else { -1.0 };
        }
    }

    fn green_light(&mut self, f: &FrameIn) {
        let c = &self.cfg;
        let fixed = !self.compat.green_clock_unset_on_throttle_green;
        if c.smoke_hold > 0.0 && !self.go && f.t_top >= c.smoke_hold {
            self.go = true; self.lap_t0 = f.t_top; self.ai_release = f.t_top + c.head_start;
            if fixed { self.green_t = f.t_top; }
        }
        if c.countdown <= 0.0 && c.hold_start && !self.go && self.phase == "race" && f.throttle > 0.15 {
            self.go = true; self.lap_t0 = f.t_top; self.ai_release = f.t_top + c.head_start;
            if fixed { self.green_t = f.t_top; }
        }
    }

    fn track_position(&mut self, f: &FrameIn) {
        if self.cfg.cl_total.is_nan() || f.ps.is_nan() { return; }
        let total = self.cfg.cl_total;
        let ds = prog_delta(f.ps, self.s_prev, total, f.rst);
        if self.go || (self.phase == "practice" && !self.compat.practice_laps_wait_for_green) { self.prog += ds; }
        self.s_prev = f.ps;
        while self.laps < (self.prog / total).floor() as i64 { self.laps += 1; }
    }

    fn lap_timing(&mut self, f: &FrameIn) {
        if self.laps > self.prev_laps {
            self.last_lap = f.t - self.lap_t0; self.lap_t0 = f.t;
            let improved = self.best_lap == 0.0 || self.last_lap < self.best_lap;
            if improved { self.best_lap = self.last_lap; }
            if self.phase == "race" { self.player_laps.push(self.last_lap); }
            if self.phase == "race" && self.laps >= self.cfg.laps_r && !self.done {
                self.done = true;
                if !self.compat.unserved_flag_classified_at_finish && self.rules.inc_on {
                    let owing: Vec<i64> = self.inc.due.keys().copied().filter(|k| self.inc.pending(*k)).collect();
                    for k in owing { self.inc.dsq.entry(k).or_insert_with(|| "the black flag was not served by the finish".to_string()); }
                }
                let mut order = if self.cfg.nai == 0 { vec![(0, 0.0)] } else { self.standings(&f.lt_ai_lap, &f.lt_ai_s) };
                if self.rules.inc_on {
                    let need = (0.9 * self.cfg.laps_r as f64).floor() as i64;
                    let ok: Vec<(i64, f64)> = order.iter().filter(|e| !self.inc.dsq.contains_key(&e.0)).copied().collect();
                    let nc: Vec<(i64, f64)> = ok.iter().filter(|e| ((e.1 + 1e-6).floor() as i64) < need).copied().collect();
                    let mut o2: Vec<(i64, f64)> = ok.iter().filter(|e| ((e.1 + 1e-6).floor() as i64) >= need).copied().collect();
                    o2.extend(nc.iter().copied());
                    o2.extend(order.iter().filter(|e| self.inc.dsq.contains_key(&e.0)).copied());
                    for e in &nc { self.inc.nc.insert(e.0, true); }
                    order = o2;
                }
                self.finpos = order.iter().position(|e| e.0 == 0).map(|p| p as i64 + 1).unwrap_or(0);
                self.finish = Some(ResultInput {
                    order, t: f.t, laps_r: self.cfg.laps_r, best_lap: self.best_lap, player_laps: self.player_laps.clone(), grid: self.grid,
                    finpos: self.finpos, ai_best: self.ai_best.clone(), inc: self.inc.clone(), green_t: self.green_t,
                    you_status: String::new(), stopped: false, laps: self.laps,
                });
            }
        } else if self.laps < self.prev_laps {
            self.lap_t0 = f.t;
        }
        self.prev_laps = self.laps;
    }

    fn ai_laps(&mut self, f: &FrameIn) {
        if self.phase == "race" && self.go {
            let lap = f.ai_lap.clone();
            for i in 0..lap.len() {
                if lap[i] > self.ai_lap_prev[i] {
                    let lt = f.t - self.ai_lapt0[i]; self.ai_lapt0[i] = f.t;
                    if self.ai_lap_prev[i] > 0 { self.ai_best[i] = self.ai_best[i].min(lt); }
                    self.ai_lap_prev[i] = lap[i];
                }
            }
        }
    }

    fn event(&mut self, e: &Ev) { apply_event(&mut self.inc, &self.rules, e); }

    pub fn step(&mut self, f: &FrameIn) {
        self.inc.live = self.cfg.is_race && self.go && !self.done;
        if f.pit.as_ref().map_or(false, |p| p.restart) { self.restart(f); }
        self.grid = f.grid;
        self.inc_start = self.inc.clone();
        self.practice_end(f);
        self.countdown(f);
        self.green_light(f);
        self.track_position(f);
        for e in &f.events[..f.evmark.min(f.events.len())] { self.event(e); }
        self.lap_timing(f);
        if !self.cfg.cl_total.is_nan() {
            let total = self.cfg.cl_total;
            let fr = self.fracs.clone();
            self.lc.step(self.prog - self.laps as f64 * total, f.t - self.lap_t0, self.laps, total, self.last_lap, self.go && !self.done, &fr);
        }
        self.ai_laps(f);
        for e in &f.events[f.evmark.min(f.events.len())..] { self.event(e); }
        self.inc.player_step(&self.rules, self.laps, f.inbox, f.v);
        self.pit_step(f);
        self.stand = self.standings(&f.ai_lap, &f.ai_s);
        self.prev_ai = Some((f.ai_lap.clone(), f.ai_s.clone()));
    }

    pub fn left(&self, t: f64) -> Option<ResultInput> {
        if !(self.cfg.is_race && self.phase == "race" && self.go && !self.done) { return None; }
        let (al, as_) = self.prev_ai.clone()?;
        let mut order = self.standings(&al, &as_);
        if self.rules.inc_on {
            let mut o2: Vec<(i64, f64)> = order.iter().filter(|e| !self.inc.dsq.contains_key(&e.0)).copied().collect();
            o2.extend(order.iter().filter(|e| self.inc.dsq.contains_key(&e.0)).copied());
            order = o2;
        }
        let finpos = order.iter().position(|e| e.0 == 0).map(|p| p as i64 + 1).unwrap_or(order.len() as i64);
        let stopped = !order.iter().any(|e| e.0 != 0 && e.1 >= self.cfg.laps_r as f64);
        Some(ResultInput {
            order, t, laps_r: self.cfg.laps_r, best_lap: self.best_lap, player_laps: self.player_laps.clone(), grid: self.grid, finpos,
            ai_best: self.ai_best.clone(), inc: self.inc.clone(), green_t: self.green_t, you_status: "DNF".into(), stopped, laps: self.laps,
        })
    }

    pub fn flatten(&self) -> Vec<(String, f64)> {
        let b = |x: bool| if x { 1.0 } else { 0.0 };
        let mut o: Vec<(String, f64)> = Vec::new();
        let mut p = |n: &str, v: f64| o.push((n.to_string(), v));
        p("s.go", b(self.go)); p("s.done", b(self.done));
        p("lap.last", self.last_lap); p("lap.best", self.best_lap); p("lap.t0", self.lap_t0); p("lap.finpos", self.finpos as f64);
        p("you.laps", self.laps as f64);
        p("rc.prev_laps", self.prev_laps as f64); p("rc.prog", self.prog); p("rc.s_prev", self.s_prev); p("rc.cd_armed", b(self.cd_armed));
        p("rc.cd_t0", self.cd_t0); p("rc.cd_left", self.cd_left); p("rc.green_t", self.green_t); p("rc.ai_release", self.ai_release);
        p("rc.grid", self.grid as f64); p("rc.live", b(self.inc.live)); p("rc.bf_in", b(self.inc.pit.0)); p("rc.bf_vmax", self.inc.pit.1);
        p("rc.last_lap", self.last_lap);
        for (k, v) in self.ai_lap_prev.iter().enumerate() { p(&format!("rc.ai_lap_prev_{}", k + 1), *v as f64); }
        for (k, v) in self.ai_lapt0.iter().enumerate() { p(&format!("rc.ai_lapt0_{}", k + 1), *v); }
        for (k, v) in self.ai_best.iter().enumerate() { p(&format!("rc.ai_best_{}", k + 1), *v); }
        for (k, v) in self.player_laps.iter().enumerate() { p(&format!("rc.player_laps_{}", k + 1), *v); }
        for (k, e) in self.stand.iter().enumerate() { p(&format!("rc.stand_id_{}", k + 1), e.0 as f64); p(&format!("rc.stand_pp_{}", k + 1), e.1); }
        for (k, v) in &self.inc.pts { p(&format!("inc.{k}"), *v as f64); }
        for (k, v) in &self.inc.due { p(&format!("bfdue.{k}"), *v as f64); }
        for (k, v) in &self.inc.deadline { p(&format!("bfdead.{k}"), *v as f64); }
        for (k, v) in &self.inc.next { p(&format!("bfnext.{k}"), *v as f64); }
        for (k, v) in &self.inc.seq { p(&format!("rc.incseq.{k}_1"), v.0); p(&format!("rc.incseq.{k}_2"), v.1 as f64); }
        for k in self.inc.dsq.keys() { p(&format!("rc.dsq.{k}"), 1.0); }
        for (k, v) in &self.inc.nc { p(&format!("rc.nc.{k}"), b(*v)); }
        let c = &self.lc;
        let (nc, sc) = LapClock::digest(&c.cur); let (np, sp) = LapClock::digest(&c.prev);
        for (n, v) in [("laps", c.laps as f64), ("lasts", c.lasts), ("lastt", c.lastt), ("hasprev", b(c.hasprev)), ("dvalid", b(c.dvalid)), ("delta", c.delta),
                       ("lastdone", c.sec_lastdone as f64), ("ncur", nc), ("scur", sc), ("nprev", np), ("sprev", sp), ("toff", c.toff)] { p(&format!("rc.lc.{n}"), v); }
        for (n, v) in [("secs", &c.secs), ("sec_t0", &c.sec_t0), ("sec_now", &c.sec_now), ("sec_last", &c.sec_last), ("sec_best", &c.sec_best),
                       ("sec_dnow", &c.sec_dnow), ("sec_dlast", &c.sec_dlast)] {
            for (k, x) in v.iter().enumerate() { p(&format!("rc.lc.{n}_{}", k + 1), *x); }
        }
        o
    }

    pub fn pit_flatten(&self) -> Vec<(String, f64)> {
        let (Some(pits), Some(o)) = (self.pits.as_ref(), self.pit_out.as_ref()) else { return Vec::new() };
        let b = |x: bool| if x { 1.0 } else { f64::NAN };
        let mut v: Vec<(String, f64)> = Vec::new();
        let mut p = |n: &str, x: f64| v.push((n.to_string(), x));
        let q = &pits.p;
        p("rp.st", q.st as f64); p("rp.t0", q.t0); p("rp.meatball_t", q.meatball_t); p("rp.meatball_dmg", q.meatball_dmg); p("rp.meatball_lap", q.meatball_lap as f64);
        p("rp.armed", if q.armed { 1.0 } else { 0.0 }); p("rp.left", if q.left { 1.0 } else { 0.0 });
        p("rp.hold_x", q.hold.0); p("rp.hold_z", q.hold.1); p("rp.hold_th", q.hold.2);
        p("rp.in_6", b(o.pinned)); p("rp.in_7", b(o.restore));
        for (i, a) in pits.ai.iter().enumerate() {
            let k = i + 1;
            p(&format!("rp.a.rr_{k}"), a.rr.map_or(0.0, |x| x.0 as f64)); p(&format!("rp.a.rr_a_{k}"), a.rr.map_or(f64::NAN, |x| x.1));
            p(&format!("rp.a.rc_{k}"), a.rc.map_or(0.0, |x| x.0 as f64)); p(&format!("rp.a.rc_a_{k}"), a.rc.map_or(f64::NAN, |x| x.1));
            p(&format!("rp.a.out_{k}"), a.out.unwrap_or(f64::NAN)); p(&format!("rp.a.prun_{k}"), a.prun.map_or(-1.0, |x| x as f64));
            p(&format!("rp.a.pstop_{k}"), if a.pstop { 1.0 } else { 0.0 }); p(&format!("rp.a.stallof_{k}"), a.stall_of as f64);
            p(&format!("rp.a.rthr_{k}"), o.rdrive[i].0); p(&format!("rp.a.rbrk_{k}"), o.rdrive[i].1);
            p(&format!("rp.a.cthr_{k}"), o.cdrive[i].0); p(&format!("rp.a.cbrk_{k}"), o.cdrive[i].1);
        }
        v
    }
}
