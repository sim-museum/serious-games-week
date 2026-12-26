// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pit::{AiIn, AiPit, PitCfg, PitIn, Player, PlayerIn};
use racer_sim::trace::Frame;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Cfg {
    pub is_race: bool, pub laps_r: i64, pub countdown: f64, pub hold_start: bool, pub start_arm: bool, pub arm_after: f64,
    pub arm_key: f64, pub practice_sec: f64, pub smoke_hold: f64, pub head_start: f64,
    pub inc_on: bool, pub inc_limit: i64, pub inc_every: i64, pub inc_max: i64, pub bf_laps: i64, pub dt_kmh: f64, pub seq_s: f64,
    pub ail_total: f64, pub cl_total: f64, pub do_qual: bool, pub s0_t: f64, pub s0_laps: i64, pub s0_s: f64, pub nai: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Inc { car: i64, pts: i64, t: f64 },
    Serve { car: i64 },
    Lap { car: i64, lap: i64 },
    RuleFlag { car: i64 },
}

#[derive(Clone, Debug)]
pub struct FrameIn {
    pub t: f64, pub v: f64, pub throttle: f64,
    pub t_top: f64,
    pub rst: bool,
    pub ps: f64,
    pub inbox: bool, pub accel: bool,
    pub grid: i64,
    pub events: Vec<Ev>,
    pub evmark: usize,
    pub ai_lap: Vec<i64>, pub ai_s: Vec<f64>,
    pub lt_ai_lap: Vec<i64>, pub lt_ai_s: Vec<f64>,
    pub ai_v: Vec<f64>,
    pub pit: Option<PitIn>,
}

#[derive(Default)]
pub struct Reader { names: Option<Arc<Vec<String>>>, idx: HashMap<String, usize> }

impl Reader {
    pub fn index<'a>(&'a mut self, f: &Frame) -> &'a HashMap<String, usize> {
        let same = self.names.as_ref().map_or(false, |n| Arc::ptr_eq(n, &f.names));
        if !same {
            self.idx = f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
            self.names = Some(f.names.clone());
        }
        &self.idx
    }

    pub fn cfg(&mut self, f: &Frame) -> Result<Cfg, String> {
        let idx = self.index(f);
        let g = |n: &str| -> Result<f64, String> { idx.get(&format!("rc.cfg.{n}")).map(|&i| f.vals[i]).ok_or_else(|| format!("no rc.cfg.{n} in the frame (a trace without the race record?)")) };
        let b = |n: &str| Ok::<bool, String>(g(n)? != 0.0);
        let i = |n: &str| Ok::<i64, String>(g(n)? as i64);
        Ok(Cfg {
            is_race: b("is_race")?, laps_r: i("laps_r")?, countdown: g("countdown")?, hold_start: b("hold_start")?, start_arm: b("start_arm")?,
            arm_after: g("arm_after")?, arm_key: g("arm_key")?, practice_sec: g("practice_sec")?, smoke_hold: g("smoke_hold")?, head_start: g("head_start")?,
            inc_on: b("inc_on")?, inc_limit: i("inc_limit")?, inc_every: i("inc_every")?, inc_max: i("inc_max")?, bf_laps: i("bf_laps")?,
            dt_kmh: g("dt_kmh")?, seq_s: g("seq_s")?, ail_total: g("ail_total")?, cl_total: g("cl_total")?, do_qual: b("do_qual")?,
            s0_t: g("s0_t")?, s0_laps: i("s0_laps")?, s0_s: g("s0_s")?, nai: g("nai")? as usize,
        })
    }

    pub fn frame_in(&mut self, f: &Frame, nai: usize) -> Result<FrameIn, String> {
        let idx = self.index(f);
        let g = |n: &str| -> Result<f64, String> { idx.get(n).map(|&i| f.vals[i]).ok_or_else(|| format!("no {n} in the frame")) };
        let nev = g("rc.evn")? as usize;
        if nev > 16 { return Err(format!("{nev} events in one frame: the trace keeps 16")); }
        let mut events = Vec::new();
        for e in 0..nev {
            let (kind, car, a, b) = (g(&format!("rc.ev_{}", 4 * e + 1))?, g(&format!("rc.ev_{}", 4 * e + 2))? as i64, g(&format!("rc.ev_{}", 4 * e + 3))?, g(&format!("rc.ev_{}", 4 * e + 4))?);
            events.push(match kind as i64 {
                1 => Ev::Inc { car, pts: a as i64, t: b },
                2 => Ev::Serve { car },
                3 => Ev::Lap { car, lap: a as i64 },
                4 => Ev::RuleFlag { car },
                k => return Err(format!("event kind {k}")),
            });
        }
        let mut ai_lap = Vec::new(); let mut ai_s = Vec::new();
        for k in 1..=nai { ai_lap.push(g(&format!("ai{k}.lap"))? as i64); ai_s.push(g(&format!("ai{k}.s"))?); }
        let mut lt_ai_lap = Vec::new(); let mut lt_ai_s = Vec::new();
        for k in 1..=nai { lt_ai_lap.push(g(&format!("rc.lt_ai_lap_{k}"))? as i64); lt_ai_s.push(g(&format!("rc.lt_ai_s_{k}"))?); }
        let mut ai_v = Vec::new();
        for k in 1..=nai { ai_v.push(g(&format!("ai{k}.v"))?); }
        let has_pit = idx.contains_key("rp.st");
        let base = FrameIn {
            t: g("s.t")?, v: g("you.v")?, throttle: g("in.throttle")?, t_top: g("rc.in.t_top")?, rst: g("s.rst")? != 0.0, ps: g("rc.in.ps")?,
            inbox: g("rc.in.inbox")? != 0.0, accel: g("rc.in.accel")? != 0.0, grid: g("rc.grid")? as i64,
            events, evmark: g("rc.evmark")? as usize, ai_lap, ai_s, lt_ai_lap, lt_ai_s, ai_v, pit: None,
        };
        let pit = if has_pit { Some(self.pit_in(f, nai)?) } else { None };
        Ok(FrameIn { pit, ..base })
    }

    pub fn pit_cfg(&mut self, f: &Frame, nai: usize) -> Option<PitCfg> {
        let idx = self.index(f);
        if !idx.contains_key("rp.cfg.pitstop_on") { return None; }
        let g = |n: &str| f.vals[idx[&format!("rp.cfg.{n}")]];
        let b = |n: &str| g(n) != 0.0;
        Some(PitCfg {
            pitstop_on: b("pitstop_on"), pit_secs: g("pit_secs"), meatball_min: g("meatball_min"), pit_in: g("pit_in"), pit_box: g("pit_box"),
            pit_end: g("pit_end"), service_s: g("service_s"), has_pitt: b("has_pitt"), pit_on: b("pit_on"), pitpark: b("pitpark"),
            practice_runs: b("practice_runs"), is_race: b("is_race"), total: g("total"), nstalls: g("nstalls") as i64, human_stalls: g("human_stalls") as i64,
            pitstall_step: g("pitstall_step") as i64, n_talent: g("n_talent") as i64, tlap: g("tlap"), seed: g("seed"), mishap_on: b("mishap_on"), dt_kmh: g("dt_kmh"),
            practice_laps: (g("practice_laps_lo"), g("practice_laps_hi")), pause: (g("pause_lo"), g("pause_hi")),
            stall_x: (1..=nai + 1).map(|k| f.vals[idx[&format!("rp.stall_x_{k}")]]).collect(),
        })
    }

    pub fn pit_in(&mut self, f: &Frame, nai: usize) -> Result<PitIn, String> {
        let idx = self.index(f);
        let g = |n: &str| -> Result<f64, String> { idx.get(n).map(|&i| f.vals[i]).ok_or_else(|| format!("no {n} in the frame")) };
        let pi = |k: usize| g(&format!("rp.in_{k}"));
        let ai_v = |n: &str, k: usize| g(&format!("rp.a.{n}_{k}"));
        let mut ai = Vec::new();
        for k in 1..=nai {
            let code = |n: &str| -> Result<Option<(u8, f64)>, String> { let c = ai_v(n, k)?; Ok(if c == 0.0 { None } else { Some((c as u8, ai_v(&format!("{n}_a"), k)?)) }) };
            let out = ai_v("out", k)?; let prun = ai_v("prun", k)?;
            ai.push(AiIn {
                crossed: ai_v("crossed", k)? == 1.0, dtchk: { let d = ai_v("dtchk", k)?; if d.is_nan() { None } else { Some(d as usize - 1) } }, rcalled: ai_v("rcalled", k)? == 1.0, ccalled: ai_v("ccalled", k)? == 1.0,
                rsg: ai_v("rsg", k)?, rlsp: ai_v("rlsp", k)?, rmerged: ai_v("rmerged", k)?, rpull: ai_v("rpull", k)?, csg: ai_v("csg", k)?, clsp: ai_v("clsp", k)?, draw: ai_v("draw", k)?,
                rthr_in: ai_v("rthr_in", k)?, rbrk_in: ai_v("rbrk_in", k)?, cthr_in: ai_v("cthr_in", k)?, cbrk_in: ai_v("cbrk_in", k)?,
                rthr: ai_v("rthr", k)?, rbrk: ai_v("rbrk", k)?, cthr: ai_v("cthr", k)?, cbrk: ai_v("cbrk", k)?,
                post: AiPit { rr: code("rr")?, rc: code("rc")?, out: if out.is_nan() { None } else { Some(out) }, prun: if prun < 0.0 { None } else { Some(prun as i64) },
                              pstop: ai_v("pstop", k)? == 1.0, stall_of: ai_v("stallof", k)? as i64 },
            });
        }
        let mish: Vec<f64> = (1..=8).map(|k| g(&format!("rp.mish_{k}"))).collect::<Result<_, _>>()?;
        let mish = if mish.iter().all(|x| *x == 0.0) { None } else {
            Some([0, 1, 2, 3].map(|w| ((mish[2 * w] as u64) << 32) | (mish[2 * w + 1] as u64)))
        };
        let nn = |x: f64| if x.is_nan() { None } else { Some(x != 0.0) };
        Ok(PitIn {
            clock: g("rp.clock")?,
            p: PlayerIn { ran: pi(1)? == 1.0, inbox: nn(pi(2)?), dmg: pi(3)?, thr: pi(4)?, wrecked: pi(5)? == 1.0, pinned: pi(6)? == 1.0, restore: pi(7)? == 1.0,
                          x: g("you.x")?, z: g("you.z")?, th: g("you.θ")?, in_stall: false },
            ai, restart: pi(8)? == 1.0, recover: pi(9)? == 1.0, respawn: pi(10)? == 1.0, mish,
            post_p: Player { st: g("rp.st")? as u8, t0: g("rp.t0")?, meatball_t: g("rp.meatball_t")?, meatball_dmg: g("rp.meatball_dmg")?, meatball_lap: g("rp.meatball_lap")? as i64,
                             armed: g("rp.armed")? == 1.0, left: g("rp.left")? == 1.0, hold: (g("rp.hold_x")?, g("rp.hold_z")?, g("rp.hold_th")?) },
        })
    }
}
