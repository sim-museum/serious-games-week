// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const RR_NAMES: [&str; 8] = ["dt", "dtpit", "limp", "ppit", "rpit", "service", "pitout", "stall"];
pub const RC_NAMES: [&str; 4] = ["cool", "pit", "stop", "parked"];
pub const DT: u8 = 1; pub const DTPIT: u8 = 2; pub const LIMP: u8 = 3; pub const PPIT: u8 = 4; pub const RPIT: u8 = 5;
pub const SERVICE: u8 = 6; pub const PITOUT: u8 = 7; pub const STALL: u8 = 8;
pub const COOL: u8 = 1; pub const PIT: u8 = 2; pub const STOP: u8 = 3; pub const PARKED: u8 = 4;

#[derive(Clone, Debug, Default)]
pub struct PitCfg {
    pub pitstop_on: bool, pub pit_secs: f64, pub meatball_min: f64, pub pit_in: f64, pub pit_box: f64, pub pit_end: f64, pub service_s: f64,
    pub has_pitt: bool, pub pit_on: bool, pub pitpark: bool, pub practice_runs: bool, pub is_race: bool, pub total: f64, pub nstalls: i64,
    pub human_stalls: i64, pub pitstall_step: i64, pub n_talent: i64, pub tlap: f64, pub seed: f64, pub mishap_on: bool, pub dt_kmh: f64,
    pub practice_laps: (f64, f64), pub pause: (f64, f64),
    pub stall_x: Vec<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AiPit {
    pub rr: Option<(u8, f64)>, pub rc: Option<(u8, f64)>, pub out: Option<f64>, pub prun: Option<i64>, pub pstop: bool, pub stall_of: i64,
}

#[derive(Clone, Debug, Default)]
pub struct AiIn {
    pub crossed: bool, pub dtchk: Option<usize>, pub rcalled: bool, pub ccalled: bool,
    pub rsg: f64, pub rlsp: f64, pub rmerged: f64, pub rpull: f64, pub csg: f64, pub clsp: f64, pub draw: f64,
    pub rthr_in: f64, pub rbrk_in: f64, pub cthr_in: f64, pub cbrk_in: f64,
    pub rthr: f64, pub rbrk: f64, pub cthr: f64, pub cbrk: f64,
    pub post: AiPit,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerIn {
    pub ran: bool, pub wrecked: bool, pub inbox: Option<bool>, pub dmg: f64, pub thr: f64, pub pinned: bool, pub restore: bool,
    pub x: f64, pub z: f64, pub th: f64,
    pub in_stall: bool,
}

pub const STALL_STOP_V: f64 = 0.5;
pub const STALL_DWELL_S: f64 = 1.0;
pub const STALL_INSIDE: f64 = 0.8;
pub const STALL_LEAVE_THR: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepairTable { pub base: f64, pub per_unit: f64, pub max: f64 }
impl RepairTable {
    pub fn secs(&self, dmg: f64) -> f64 { (self.base + self.per_unit * dmg.max(0.0)).clamp(self.base, self.max) }
}

pub const REPAIRS_QUICK: RepairTable = RepairTable { base: 5.0, per_unit: 10.0, max: 25.0 };
pub const REPAIRS_REALISTIC: RepairTable = RepairTable { base: 10.0, per_unit: 25.0, max: 90.0 };

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PitRepairs { Quick, #[default] Realistic }
impl PitRepairs {
    pub fn table(self) -> RepairTable { match self { PitRepairs::Quick => REPAIRS_QUICK, PitRepairs::Realistic => REPAIRS_REALISTIC } }
    pub fn secs(self, dmg: f64) -> f64 { self.table().secs(dmg) }
    pub fn word(self) -> &'static str { match self { PitRepairs::Quick => "quick", PitRepairs::Realistic => "realistic" } }
    pub fn parse(s: &str) -> Option<PitRepairs> {
        match s.trim().to_ascii_lowercase().as_str() { "quick" => Some(PitRepairs::Quick), "realistic" => Some(PitRepairs::Realistic), _ => None }
    }
}

pub fn repair_secs(dmg: f64) -> f64 { PitRepairs::default().secs(dmg) }

#[derive(Clone, Debug, PartialEq)]
pub struct StallStop { pub t0: f64, pub lap: i64, pub secs: f64, pub dmg: f64, pub end: f64, pub done: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnStall { pub rest_t0: Option<f64>, pub secs: f64, pub stops: Vec<StallStop>, pub repairs: PitRepairs }

#[derive(Clone, Debug, Default)]
pub struct PitIn {
    pub clock: f64, pub p: PlayerIn, pub ai: Vec<AiIn>, pub restart: bool, pub recover: bool, pub respawn: bool,
    pub mish: Option<[u64; 4]>,
    pub post_p: Player,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub st: u8, pub t0: f64, pub meatball_t: f64, pub meatball_dmg: f64, pub meatball_lap: i64, pub armed: bool, pub left: bool, pub hold: (f64, f64, f64),
}
impl Default for Player {
    fn default() -> Player { Player { st: 0, t0: f64::NEG_INFINITY, meatball_t: f64::NEG_INFINITY, meatball_dmg: 0.0, meatball_lap: -1, armed: false, left: false, hold: (0.0, 0.0, 0.0) } }
}

#[derive(Clone, Debug, Default)]
pub struct PitOut {
    pub pinned: bool, pub restore: bool,
    pub rdrive: Vec<(f64, f64)>, pub cdrive: Vec<(f64, f64)>,
    pub serves: Vec<i64>,
    pub ext: usize,
}

#[derive(Clone, Debug)]
pub struct Pits {
    pub cfg: PitCfg, pub p: Player, pub ai: Vec<AiPit>,
    pub ext_total: usize, pub ext_out: usize, pub ext_log: Vec<(usize, usize)>,
    pub seen: std::collections::BTreeMap<String, usize>,
    prev_clock: f64,
    pub own: Option<OwnStall>,
}

fn mod_(a: f64, b: f64) -> f64 { let r = a % b; if r != 0.0 && ((r < 0.0) != (b < 0.0)) { r + b } else { r } }

fn round_int(x: f64) -> i64 { x.round_ties_even() as i64 }

impl Pits {
    pub fn new(cfg: PitCfg, nai: usize) -> Pits { Pits { cfg, p: Player::default(), ai: vec![AiPit::default(); nai], ext_total: 0, ext_out: 0, ext_log: Vec::new(), seen: Default::default(), prev_clock: f64::NAN, own: None } }

    pub fn reset_player(&mut self) { self.p = Player::default(); }

    pub fn player_step(&mut self, t: f64, v: f64, laps: i64, pin: &PlayerIn) -> (bool, bool) {
        let c = &self.cfg; let p = &mut self.p;
        let (mut pinned, mut restore) = (false, false);
        if !(c.pitstop_on && !pin.wrecked) { return (false, false); }
        let dmg = pin.dmg;
        if dmg > p.meatball_dmg + 1e-6 && dmg >= c.meatball_min { p.meatball_t = t + 8.0; }
        p.meatball_dmg = dmg;
        if laps != p.meatball_lap {
            if p.meatball_lap >= 0 && dmg >= c.meatball_min { p.meatball_t = p.meatball_t.max(t + 8.0); }
            p.meatball_lap = laps;
        }
        if let Some(o) = self.own.as_mut() { return own_step(c, p, o, t, v, laps, pin, dmg); }
        match p.st {
            0 => {
                let inbox = pin.inbox.expect("the pit-box test is in the trace while no stop is under way");
                if !inbox && v > 5.0 { p.armed = true; }
                if !inbox { p.left = false; }
                if v < 0.5 && inbox && !p.left && (p.armed || dmg >= c.meatball_min) { p.st = 1; p.t0 = t; p.hold = (pin.x, pin.z, pin.th); }
            }
            1 => {
                if pin.thr > 0.3 { p.st = 0; p.t0 = t; p.left = true; } else { pinned = true; }
                if p.st == 1 && t - p.t0 >= c.pit_secs {
                    restore = true; p.meatball_dmg = 0.0; p.meatball_t = f64::NEG_INFINITY; p.st = 2; p.t0 = t;
                }
            }
            _ => {
                if v > 5.0 && !pin.inbox.expect("the pit-box test is in the trace after a stop") { p.st = 0; p.t0 = t; }
            }
        }
        (pinned, restore)
    }

    pub fn repair_left(&self, t: f64) -> Option<f64> {
        let o = self.own.as_ref()?;
        (self.p.st == 1).then(|| (o.secs - (t - self.p.t0)).max(0.0))
    }

    pub fn tally(&mut self, o: &PitOut) {
        let mut add = |k: String| *self.seen.entry(k).or_insert(0) += 1;
        add(format!("you:{}", ["none", "service", "done"][self.p.st as usize]));
        for a in &self.ai {
            if let Some((c, _)) = a.rr { add(format!("rr:{}", RR_NAMES[c as usize - 1])); }
            if let Some((c, _)) = a.rc { add(format!("rc:{}", RC_NAMES[c as usize - 1])); }
        }
        if o.pinned { add("event:pinned".into()); }
        if o.restore { add("event:restore".into()); }
        for _ in &o.serves { add("event:ai-serve".into()); }
    }

    pub fn adopt(&mut self, traced: &[AiPit]) -> usize {
        let mut n = 0;
        for (i, t) in traced.iter().enumerate() {
            if self.ai[i] != *t {
                n += 1; self.ai[i] = t.clone();
            }
        }
        self.ext_total += n;
        n
    }

    pub fn ai_step(&mut self, pin: &PitIn, ai_lap: &[i64], ai_v: &[f64], you_laps: i64, laps_r: i64, inc: &mut dyn FnMut(usize, i64) -> (bool, bool)) -> PitOut {
        let c = self.cfg.clone();
        let n = self.ai.len();
        let clock = pin.clock;
        let mut o = PitOut { rdrive: vec![(f64::NAN, f64::NAN); n], cdrive: vec![(f64::NAN, f64::NAN); n], ..Default::default() };
        for i in 0..n {
            let k = i as i64 + 1;
            let a_in = &pin.ai[i];
            let lap_of = |j: usize| -> i64 { if j < i { ai_lap[j] } else if pin.ai[j].crossed { ai_lap[j] - 1 } else { ai_lap[j] } };
            if a_in.crossed {
                let mut a = self.ai[i].clone();
                if !c.is_race && a.prun.is_some() && a.rr.is_none() && a.out.is_none() {
                    let r = a.prun.unwrap() - 1; a.prun = Some(r);
                    if r <= 0 && c.has_pitt && c.pit_in.is_finite() { a.prun = None; a.pstop = true; a.rr = Some((PPIT, self.prev_clock)); }
                }
                if c.pit_on && c.is_race && (you_laps >= laps_r || (0..n).any(|j| lap_of(j) >= laps_r)) {
                    match a.rc {
                        None => { a.rc = Some((COOL, ai_lap[i] as f64)); }
                        Some((COOL, _)) if !c.has_pitt => { a.rc = Some((STOP, 0.0)); }
                        _ => {}
                    }
                }
                self.ai[i] = a;
            }
            if let Some(nev) = a_in.dtchk {
                let (pending, dsq) = inc(nev, k);
                let a = &mut self.ai[i];
                if dsq && a.out.is_none() { a.out = Some(clock); a.rr = None; }
                else if pending && a.rr.is_none() && a.rc.is_none() && c.has_pitt && a.out.is_none() { a.rr = Some((DT, clock)); }
            }
            if a_in.ccalled && self.ai[i].rc.is_none() { self.ai[i].rc = a_in.post.rc; self.ext_total += 1; }
            if a_in.rcalled && self.ai[i].rr.is_none() { self.ai[i].rr = a_in.post.rr; self.ext_total += 1; }
            if a_in.ccalled && self.ai[i].rc.is_some() {
                o.cdrive[i] = self.cool_drive(i, a_in, &c, ai_v[i]);
            }
            if a_in.rcalled && self.ai[i].rr.is_some() {
                let (r, served) = self.repair_drive(i, a_in, &c, ai_v[i], clock);
                o.rdrive[i] = r;
                if served { o.serves.push(k); }
            }
        }
        self.prev_clock = clock;
        o
    }

    fn cool_drive(&mut self, i: usize, a_in: &AiIn, c: &PitCfg, v: f64) -> (f64, f64) {
        let (thr, brk) = (a_in.cthr_in, a_in.cbrk_in);
        let rc = self.ai[i].rc.expect("a cool-down drive runs for a car in the cool-down");
        match rc.0 {
            COOL => {
                if !c.has_pitt || !c.pit_in.is_finite() { return (thr, brk); }
                let sg = a_in.csg;
                if c.pit_in - 60.0 <= sg && sg < c.pit_box {
                    let nb = self.ai.iter().filter(|a| matches!(a.rc, Some((PIT, _)) | Some((PARKED, _)))).count() as i64;
                    let nt = c.n_talent.max(1);
                    let mut box_;
                    if c.pitpark && c.pit_end.is_finite() && c.pit_end - c.pit_box > 30.0 {
                        let sp = 15.0f64.min((c.pit_end - c.pit_box - 20.0) / ((nt - 1).max(1) as f64));
                        box_ = (c.pit_end - 10.0 - sp * nb as f64).max(c.pit_box + 10.0);
                    } else { box_ = c.pit_box + 30.0 - 15.0 * nb as f64; }
                    let sx = c.stall_x.get(nb as usize).copied().unwrap_or(f64::NAN);
                    if !sx.is_nan() { box_ = sx; self.ai[i].stall_of = nb + 1; }
                    self.ai[i].rc = Some((PIT, box_));
                }
                (thr, brk)
            }
            STOP => (0.0, if v > 0.3 { 0.35 } else { 1.0 }),
            PARKED => (0.0, 1.0),
            _ => {
                let sg = a_in.csg;
                let rem = mod_(rc.1 - sg + c.tlap / 2.0, c.tlap) - c.tlap / 2.0;
                let vt = a_in.clsp.min(16.0).min((2.0 * 2.5 * (rem - 1.5).max(0.0)).sqrt());
                let mut thr = if v < vt { ((vt - v) * 0.3).clamp(0.0, 0.5) } else { 0.0 };
                let mut brk = if v > vt + 0.5 { ((v - vt) * 0.4).clamp(0.0, 1.0) } else { 0.0 };
                if rem < 1.5 || (rem < 6.0 && v < 0.5) {
                    thr = 0.0; brk = 1.0;
                    if v < 0.3 { self.ai[i].rc = Some((PARKED, rc.1)); }
                }
                (thr, brk)
            }
        }
    }

    fn repair_drive(&mut self, i: usize, a_in: &AiIn, c: &PitCfg, v: f64, clock: f64) -> ((f64, f64), bool) {
        let (thr, brk) = (a_in.rthr_in, a_in.rbrk_in);
        let rr = self.ai[i].rr.expect("a repair drive runs for a car in a repair state");
        let sg = a_in.rsg;
        match rr.0 {
            DT => {
                if c.pit_in - 60.0 <= sg && sg < c.pit_box { self.ai[i].rr = Some((DTPIT, clock)); }
                return ((thr, brk), false);
            }
            LIMP | PPIT => {
                if c.pit_in - 60.0 <= sg && sg < c.pit_box {
                    let nt = c.n_talent.max(1);
                    let mut box_ = if c.pit_end.is_finite() && c.pit_end - c.pit_box > 30.0 {
                        c.pit_box + 10.0 + (c.pit_end - c.pit_box - 20.0) * (i as f64) / ((nt - 1).max(1) as f64)
                    } else { c.pit_box + 10.0 };
                    let sx = c.stall_x.get(i).copied().unwrap_or(f64::NAN);
                    if !sx.is_nan() { box_ = sx; }
                    self.ai[i].rr = Some((RPIT, box_));
                }
                return ((thr, brk), false);
            }
            STALL => {
                if clock >= rr.1 { self.ai[i].rr = Some((PITOUT, clock)); }
                return ((0.0, 1.0), false);
            }
            SERVICE => {
                if clock >= rr.1 {
                    self.ai[i].rr = Some((PITOUT, clock));
                    if self.ai[i].pstop { self.ai[i].pstop = false; }
                }
                return ((0.0, 1.0), false);
            }
            _ => {}
        }
        if rr.0 == PITOUT {
            let inlane = c.pit_box - 20.0 <= sg && sg <= c.pit_end + 30.0;
            if !inlane && a_in.rmerged == 1.0 {
                self.ai[i].rr = None;
                if !c.is_race && c.practice_runs { self.ai[i].prun = Some(round_int(a_in.draw)); }
                return ((thr, brk), false);
            }
            if clock - rr.1 > 90.0 { self.ai[i].rr = None; return ((thr, brk), false); }
        }
        let pulling = rr.0 == PITOUT && inlane_(c, sg) && a_in.rpull == 1.0;
        let mut served = false;
        let (vt, rem);
        if rr.0 == DTPIT {
            rem = f64::INFINITY; vt = a_in.rlsp.min(16.0);
            if c.pit_end.is_finite() && 5.0 < mod_(sg - c.pit_end, c.tlap) && mod_(sg - c.pit_end, c.tlap) < 200.0 {
                served = true; self.ai[i].rr = Some((PITOUT, clock));
            }
        } else if rr.0 == RPIT {
            rem = mod_(rr.1 - sg + c.tlap / 2.0, c.tlap) - c.tlap / 2.0;
            vt = a_in.rlsp.min(16.0).min((2.0 * 2.5 * (rem - 1.5).max(0.0)).sqrt());
        } else {
            rem = f64::INFINITY;
            let mut x = if inlane_(c, sg) { 16.0 } else { 30.0 };
            if pulling { x = 3.0; }
            vt = x;
        }
        let mut thr = if v < vt { ((vt - v) * 0.3).clamp(0.0, if rr.0 == PITOUT { 0.8 } else { 0.5 }) } else { 0.0 };
        let mut brk = if v > vt + 0.5 { ((v - vt) * 0.4).clamp(0.0, 1.0) } else { 0.0 };
        if rr.0 == RPIT && (rem < 1.5 || (rem < 6.0 && v < 0.5)) {
            thr = 0.0; brk = 1.0;
            if v < 0.3 {
                if self.ai[i].pstop {
                    self.ai[i].rr = Some((SERVICE, clock + a_in.draw));
                } else {
                    self.ai[i].rr = Some((SERVICE, clock + c.service_s));
                }
            }
        }
        ((thr, brk), served)
    }
}

#[allow(clippy::too_many_arguments)]
fn own_step(c: &PitCfg, p: &mut Player, o: &mut OwnStall, t: f64, v: f64, laps: i64, pin: &PlayerIn, dmg: f64) -> (bool, bool) {
    let (mut pinned, mut restore) = (false, false);
    match p.st {
        0 => {
            if !pin.in_stall { p.left = false; }
            if pin.in_stall && v < STALL_STOP_V && !p.left && dmg >= c.meatball_min {
                let t0 = *o.rest_t0.get_or_insert(t);
                if t - t0 >= STALL_DWELL_S - 1e-9 {
                    p.st = 1; p.t0 = t; p.hold = (pin.x, pin.z, pin.th); o.rest_t0 = None;
                    o.secs = o.repairs.secs(dmg);
                    o.stops.push(StallStop { t0: t, lap: laps, secs: o.secs, dmg, end: f64::NAN, done: false });
                }
            } else { o.rest_t0 = None; }
        }
        1 => {
            if pin.thr > STALL_LEAVE_THR {
                p.st = 0; p.t0 = t; p.left = true;
                if let Some(s) = o.stops.last_mut() { s.end = t; s.done = false; }
            } else {
                pinned = true;
                if t - p.t0 >= o.secs - 1e-9 {
                    restore = true; p.meatball_dmg = 0.0; p.meatball_t = f64::NEG_INFINITY; p.st = 2; p.t0 = t;
                    if let Some(s) = o.stops.last_mut() { s.end = t; s.done = true; }
                }
            }
        }
        _ => { if v > 5.0 && !pin.in_stall { p.st = 0; p.t0 = t; } }
    }
    (pinned, restore)
}

fn inlane_(c: &PitCfg, sg: f64) -> bool { c.pit_box - 20.0 <= sg && sg <= c.pit_end + 30.0 }

pub fn start_mishaps(state: [u64; 4], n: usize) -> Vec<f64> {
    let mut r = racer_ai::rng::Xoshiro { s: state };
    (0..n).map(|_| if r.rand() < 0.45 { 0.4 + 1.4 * r.rand() } else { 0.0 }).collect()
}
