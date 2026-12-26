// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::trace::Frame;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Session { pub t: f64, pub phase: String, pub go: bool, pub done: bool, pub restarting: bool }

#[derive(Clone, Debug, PartialEq)]
pub struct Car {
    pub gear: i64, pub zref: f64, pub zr_prev: [f64; 4],
    pub x: f64, pub y: f64, pub z: f64, pub theta: f64, pub v: f64, pub t: f64, pub rpm: f64, pub gear_n: i64,
    pub lapdist: f64, pub laps: i64, pub lateral: f64, pub along: f64, pub ontrack: bool,
    pub pitch: f64, pub roll: f64, pub vacc: f64, pub heave: f64, pub rh: [f64; 4], pub grounded: bool, pub toff: f64,
    pub vref: f64, pub vref_set: bool, pub gsl: [f64; 2], pub gsl_set: bool, pub gslt: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Input { pub throttle: f64, pub brake: f64, pub steer: f64, pub clutch: f64, pub shift_up: bool, pub shift_down: bool, pub autoshift: bool }

#[derive(Clone, Debug, PartialEq)]
pub struct LapClock { pub last: f64, pub best: f64, pub t0: f64, pub finpos: i64 }

#[derive(Clone, Debug, PartialEq)]
pub struct AiCar { pub s: f64, pub v: f64, pub lap: i64, pub lane: f64, pub tlane: f64, pub spin: f64, pub follow: f64, pub pace: f64, pub mishap: f64, pub vlane: f64 }

#[derive(Clone, Debug, PartialEq)]
pub struct Pose { pub x: f64, pub y: f64, pub z: f64, pub yaw: f64, pub pitch: f64, pub roll: f64 }

pub const EXTRA_PREFIXES: &[&str] = &["dec", "rc.", "gl.", "rp.", "pq0.", "pp0_", "tt0_", "fx."];

pub fn is_extra(n: &str) -> bool {
    EXTRA_PREFIXES.iter().any(|p| n.starts_with(p))
        || (n.starts_with("sa") && n[2..].find('.').is_some_and(|i| i > 0 && n[2..2 + i].bytes().all(|b| b.is_ascii_digit())))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewFx {
    pub slide: Vec<[f64; 4]>,
    pub ratio: Vec<[f64; 4]>,
    pub damage: f64,
    pub pit_state: u8,
    pub meatball: bool,
    pub meatball_until: f64,
    pub pit_t0: f64,
    pub pit_secs: f64,
    pub pit_flow: bool,
    pub wheels_off: [bool; 4],
    pub loose_wheels: Vec<(usize, [f64; 3], f64)>,
    pub pitin: Option<[f64; 3]>,
    pub tc: [[f64; 3]; 4],
    pub ring: [[f64; 3]; 4],
    pub tyre: Option<[i8; 4]>,
    pub patch: Option<[[f64; 2]; 2]>,
    pub patch_k: Option<[f64; 4]>,
    pub line: Option<MapLine>,
    pub net_wait: Option<String>,
    pub focus: usize,
    pub drums: Option<f64>,
    pub engine_c: Option<(f64, f64)>,
    pub pad: bool,
    pub stalls: Vec<StallMark>,
    pub pit_own: bool,
    pub pit_hint: bool,
    pub pit_abort_t: f64,
    pub rank: Rank,
    pub follow: Option<(String, Option<(u8, u8, u8)>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Rank {
    #[default]
    Own,
    Hidden,
    Of { pos: usize, field: usize, laps: i64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct StallMark {
    pub id: u8, pub mine: bool,
    pub c: [f64; 3], pub fwd: [f64; 2], pub side: [f64; 2], pub len: f64, pub wid: f64,
    pub name: String, pub colour: String,
}

impl StallMark {
    pub const SIGN_OUT: f64 = 0.1;
    pub const SIGN_LOW: f64 = 1.6;
    pub const SIGN_W: f64 = 1.3;
    pub const SIGN_H: f64 = 0.85;
    pub fn at(&self, a: f64, b: f64) -> (f64, f64) { (self.c[0] + a * self.fwd[0] + b * self.side[0], self.c[2] + a * self.fwd[1] + b * self.side[1]) }
    pub fn sign_foot(&self) -> (f64, f64) { self.at(-self.len / 2.0, self.wid / 2.0 + Self::SIGN_OUT) }
    pub fn sign_board(&self) -> (f64, f64) { self.at(-self.len / 2.0, self.wid / 2.0 + Self::SIGN_OUT + 0.05 - Self::SIGN_W / 2.0) }
}

#[derive(Clone, Debug)]
pub struct MapLine(pub std::sync::Arc<(Vec<f64>, Vec<f64>, Vec<f64>, f64)>);
impl PartialEq for MapLine { fn eq(&self, o: &MapLine) -> bool { std::sync::Arc::ptr_eq(&self.0, &o.0) } }

#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub session: Session,
    pub you: Car,
    pub you_u: Vec<f64>,
    pub input: Input,
    pub lap: LapClock,
    pub wrecked: bool,
    pub airborne: bool,
    pub inc_points: BTreeMap<i64, f64>,
    pub bf_due: BTreeMap<i64, f64>,
    pub bf_deadline: BTreeMap<i64, f64>,
    pub bf_next: BTreeMap<i64, f64>,
    pub ai: Vec<AiCar>,
    pub ai_phys: Vec<Car>,
    pub ai_u: Vec<Vec<f64>>,
    pub poses: Vec<Pose>,
    pub extra: Vec<(String, f64)>,
    pub view: ViewFx,
}

const CAR_F: [&str; 35] = ["gear", "zref", "zr_prev_1", "zr_prev_2", "zr_prev_3", "zr_prev_4", "x", "y", "z", "θ", "v", "t", "rpm",
    "gear_n", "lapdist", "laps", "lateral", "along", "ontrack", "pitch", "roll", "vacc", "heave", "rh_1", "rh_2", "rh_3", "rh_4",
    "grounded", "toff", "vref", "vref_set", "gsl_1", "gsl_2", "gsl_set", "gslt"];
const AI_F: [&str; 10] = ["s", "v", "lap", "lane", "tlane", "spin", "follow", "pace", "mishap", "vlane"];
const POSE_F: [&str; 6] = ["x", "y", "z", "yaw", "pitch", "roll"];
const IN_F: [&str; 7] = ["throttle", "brake", "steer", "clutch", "shift_up", "shift_down", "autoshift"];

struct Rd<'a> { f: &'a Frame, idx: std::collections::HashMap<&'a str, usize> }
impl<'a> Rd<'a> {
    fn new(f: &'a Frame) -> Self { Rd { f, idx: f.names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect() } }
    fn get(&self, n: &str) -> Result<f64, String> { self.idx.get(n).map(|&i| self.f.vals[i]).ok_or_else(|| format!("no value '{n}' in the frame")) }
    fn has(&self, n: &str) -> bool { self.idx.contains_key(n) }
    fn b(&self, n: &str) -> Result<bool, String> { Ok(self.get(n)? != 0.0) }
    fn i(&self, n: &str) -> Result<i64, String> { Ok(self.get(n)? as i64) }
    fn car(&self, p: &str) -> Result<Car, String> {
        let g = |f: &str| self.get(&format!("{p}.{f}"));
        let gb = |f: &str| Ok::<bool, String>(g(f)? != 0.0);
        Ok(Car {
            gear: g("gear")? as i64, zref: g("zref")?, zr_prev: [g("zr_prev_1")?, g("zr_prev_2")?, g("zr_prev_3")?, g("zr_prev_4")?],
            x: g("x")?, y: g("y")?, z: g("z")?, theta: g("θ")?, v: g("v")?, t: g("t")?, rpm: g("rpm")?, gear_n: g("gear_n")? as i64,
            lapdist: g("lapdist")?, laps: g("laps")? as i64, lateral: g("lateral")?, along: g("along")?, ontrack: gb("ontrack")?,
            pitch: g("pitch")?, roll: g("roll")?, vacc: g("vacc")?, heave: g("heave")?, rh: [g("rh_1")?, g("rh_2")?, g("rh_3")?, g("rh_4")?],
            grounded: gb("grounded")?, toff: g("toff")?, vref: g("vref")?, vref_set: gb("vref_set")?, gsl: [g("gsl_1")?, g("gsl_2")?],
            gsl_set: gb("gsl_set")?, gslt: g("gslt")?,
        })
    }
    fn vecn(&self, p: &str) -> Vec<f64> { (1..).map_while(|k| self.get(&format!("{p}_{k}")).ok()).collect() }
    fn table(&self, p: &str) -> BTreeMap<i64, f64> {
        let pre = format!("{p}.");
        self.f.names.iter().zip(&self.f.vals).filter_map(|(n, v)| n.strip_prefix(&pre).and_then(|k| k.parse::<i64>().ok()).map(|k| (k, *v))).collect()
    }
}

impl World {
    pub fn empty(nai: usize) -> World {
        let car = Car { gear: 0, zref: 0.0, zr_prev: [0.0; 4], x: 0.0, y: 0.0, z: 0.0, theta: 0.0, v: 0.0, t: 0.0, rpm: 0.0, gear_n: 0, lapdist: 0.0, laps: 0, lateral: 0.0, along: 0.0, ontrack: true,
            pitch: 0.0, roll: 0.0, vacc: 9.80665, heave: 0.0, rh: [0.0; 4], grounded: false, toff: 0.0, vref: 0.0, vref_set: false, gsl: [0.0; 2], gsl_set: false, gslt: 0.0 };
        World { session: Session { t: 0.0, phase: String::new(), go: false, done: false, restarting: false }, you: car.clone(), you_u: Vec::new(),
            input: Input { throttle: 0.0, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: false },
            lap: LapClock { last: 0.0, best: 0.0, t0: 0.0, finpos: 0 }, wrecked: false, airborne: false,
            inc_points: BTreeMap::new(), bf_due: BTreeMap::new(), bf_deadline: BTreeMap::new(), bf_next: BTreeMap::new(),
            ai: (0..nai).map(|_| AiCar { s: 0.0, v: 0.0, lap: 0, lane: 0.0, tlane: 0.0, spin: 0.0, follow: 0.0, pace: 1.0, mishap: 0.0, vlane: 0.0 }).collect(),
            ai_phys: vec![car; nai], ai_u: vec![Vec::new(); nai], poses: (0..nai).map(|_| Pose { x: 0.0, y: 0.0, z: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 }).collect(),
            extra: Vec::new(), view: ViewFx::default() }
    }

    pub fn from_frame(f: &Frame) -> Result<World, String> {
        let r = Rd::new(f);
        let phase_i = r.get("s.phase")? as usize;
        let n_ai = (1..).take_while(|k| r.has(&format!("ai{k}.s"))).count();
        let n_phys = (1..).take_while(|k| r.has(&format!("aiphys{k}.x"))).count();
        let n_pose = (1..).take_while(|k| r.has(&format!("pose{k}.x"))).count();
        Ok(World {
            session: Session { t: r.get("s.t")?, phase: f.syms.get(phase_i).cloned().unwrap_or_default(), go: r.b("s.go")?, done: r.b("s.done")?, restarting: r.b("s.rst")? },
            you: r.car("you")?,
            you_u: r.vecn("you.u"),
            input: Input { throttle: r.get("in.throttle")?, brake: r.get("in.brake")?, steer: r.get("in.steer")?, clutch: r.get("in.clutch")?,
                           shift_up: r.b("in.shift_up")?, shift_down: r.b("in.shift_down")?, autoshift: r.b("in.autoshift")? },
            lap: LapClock { last: r.get("lap.last")?, best: r.get("lap.best")?, t0: r.get("lap.t0")?, finpos: r.i("lap.finpos")? },
            wrecked: r.b("wreck.wrecked")?, airborne: r.b("wreck.airborne")?,
            inc_points: r.table("inc"), bf_due: r.table("bfdue"), bf_deadline: r.table("bfdead"), bf_next: r.table("bfnext"),
            ai: (1..=n_ai).map(|k| { let g = |f: &str| r.get(&format!("ai{k}.{f}")); Ok(AiCar { s: g("s")?, v: g("v")?, lap: g("lap")? as i64,
                lane: g("lane")?, tlane: g("tlane")?, spin: g("spin")?, follow: g("follow")?, pace: g("pace")?, mishap: g("mishap")?, vlane: g("vlane")? }) })
                .collect::<Result<_, String>>()?,
            ai_phys: (1..=n_phys).map(|k| r.car(&format!("aiphys{k}"))).collect::<Result<_, String>>()?,
            ai_u: (1..=n_phys).map(|k| r.vecn(&format!("aiphys{k}.u"))).collect(),
            poses: (1..=n_pose).map(|k| { let g = |f: &str| r.get(&format!("pose{k}.{f}")); Ok(Pose { x: g("x")?, y: g("y")?, z: g("z")?,
                yaw: g("yaw")?, pitch: g("pitch")?, roll: g("roll")? }) }).collect::<Result<_, String>>()?,
            extra: f.names.iter().zip(&f.vals).filter(|(n, _)| is_extra(n)).map(|(n, v)| (n.clone(), *v)).collect(),
            view: ViewFx::default(),
        })
    }

    pub fn flatten(&self, syms: &[String]) -> Vec<(String, f64)> {
        let mut o: Vec<(String, f64)> = Vec::new();
        let b = |x: bool| if x { 1.0 } else { 0.0 };
        let ph = syms.iter().position(|s| *s == self.session.phase).unwrap_or(0) as f64;
        for (n, v) in [("t", self.session.t), ("phase", ph), ("go", b(self.session.go)), ("done", b(self.session.done)), ("rst", b(self.session.restarting))] {
            o.push((format!("s.{n}"), v));
        }
        car_out(&mut o, "you", &self.you);
        for (k, x) in self.you_u.iter().enumerate() { o.push((format!("you.u_{}", k + 1), *x)); }
        let i = &self.input;
        for (n, v) in IN_F.iter().zip([i.throttle, i.brake, i.steer, i.clutch, b(i.shift_up), b(i.shift_down), b(i.autoshift)]) { o.push((format!("in.{n}"), v)); }
        for (n, v) in [("last", self.lap.last), ("best", self.lap.best), ("t0", self.lap.t0), ("finpos", self.lap.finpos as f64)] { o.push((format!("lap.{n}"), v)); }
        o.push(("wreck.wrecked".into(), b(self.wrecked))); o.push(("wreck.airborne".into(), b(self.airborne)));
        for (p, t) in [("inc", &self.inc_points), ("bfdue", &self.bf_due), ("bfdead", &self.bf_deadline), ("bfnext", &self.bf_next)] {
            let mut ks: Vec<&i64> = t.keys().collect(); ks.sort_by_key(|k| k.to_string());
            for k in ks { o.push((format!("{p}.{k}"), t[k])); }
        }
        for (k, a) in self.ai.iter().enumerate() {
            for (n, v) in AI_F.iter().zip([a.s, a.v, a.lap as f64, a.lane, a.tlane, a.spin, a.follow, a.pace, a.mishap, a.vlane]) { o.push((format!("ai{}.{n}", k + 1), v)); }
        }
        for (k, c) in self.ai_phys.iter().enumerate() { car_out(&mut o, &format!("aiphys{}", k + 1), c); }
        for (k, u) in self.ai_u.iter().enumerate() { for (j, x) in u.iter().enumerate() { o.push((format!("aiphys{}.u_{}", k + 1, j + 1), *x)); } }
        for (k, q) in self.poses.iter().enumerate() {
            for (n, v) in POSE_F.iter().zip([q.x, q.y, q.z, q.yaw, q.pitch, q.roll]) { o.push((format!("pose{}.{n}", k + 1), v)); }
        }
        o.extend(self.extra.iter().cloned());
        o
    }
}

fn car_out(o: &mut Vec<(String, f64)>, p: &str, c: &Car) {
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let v = [c.gear as f64, c.zref, c.zr_prev[0], c.zr_prev[1], c.zr_prev[2], c.zr_prev[3], c.x, c.y, c.z, c.theta, c.v, c.t, c.rpm,
        c.gear_n as f64, c.lapdist, c.laps as f64, c.lateral, c.along, b(c.ontrack), c.pitch, c.roll, c.vacc, c.heave,
        c.rh[0], c.rh[1], c.rh[2], c.rh[3], b(c.grounded), c.toff, c.vref, b(c.vref_set), c.gsl[0], c.gsl[1], b(c.gsl_set), c.gslt];
    for (n, x) in CAR_F.iter().zip(v) { o.push((format!("{p}.{n}"), x)); }
}
