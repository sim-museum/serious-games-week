// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cfg::Cfg;
use crate::controller::{brake_ease, controller, CtlArgs, CtlCfg};
use crate::line::Line;
use crate::plan::{plan, AiCar, PlanCfg};
use crate::rng::{Mt, Xoshiro};
use crate::{clamp, jmod, jsign, max, min, rint, fint};
use racer_phys::jmath::expo::exp;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct K {
    pub prof_on: bool, pub late: f64, pub entry: bool, pub entry_gap: f64, pub car_w: f64, pub car_l: f64, pub skill_plan: bool,
    pub pass: bool, pub follow: bool, pub lap1: f64, pub walls: bool, pub obs_alat: f64, pub wide_brk: f64, pub obslane: bool, pub obswin: bool,
    pub obshold: bool, pub obsboost: f64, pub obs_t: f64, pub obs_la: f64, pub nosnap: bool, pub offroad_v: f64, pub lane_rate: f64, pub lane_v0: f64,
    pub gridlane: bool, pub gridlane_k: f64, pub gridlane_v: f64, pub power: f64, pub launch_fade: bool, pub spread: bool, pub pp: bool, pub amax_steer: f64,
    pub yield_: bool, pub vlat: f64, pub pathk: bool, pub brkease: bool, pub brkease_slip: f64, pub brkease_band: f64, pub brkease_loaded: bool, pub rwf: f64, pub rw_r: f64,
    pub tc: bool, pub limiter: f64, pub mistake_rate: f64, pub follow_margin: f64, pub brake_paced: f64, pub brake_plan: f64, pub follow_paced: bool,
    pub slowpass_cap: bool, pub follow_reach: bool, pub slowlat: bool, pub droop: bool, pub zone_t: f64, pub zone_k: f64, pub zone_lift: f64, pub zone_hw: f64,
    pub side_mem: f64, pub slowlat_wt: f64, pub slowenv_t: f64, pub slowenv_clr: f64, pub slowenv_on: bool, pub pass_alat: f64, pub pass_hott: f64,
    pub passobs: bool, pub passobs_m: f64, pub pass_t0: f64, pub pass_reach: bool, pub pass_noov: bool, pub look_lat: f64, pub look_gap: f64, pub will: f64,
    pub entry_k: f64, pub rule_on: bool, pub rule_ai_obey: bool, pub rule_ai_zone: f64, pub rule_gap: f64, pub lane_max: f64, pub aggr: f64,
    pub simple: bool,
    pub talent: Vec<f64>, pub eng: Vec<f64>, pub minskill: Vec<f64>, pub aggr_car: Vec<f64>, pub brake_k: Vec<f64>, pub mrate: Vec<f64>,
    pub prof: Option<(Vec<f64>, Vec<f64>)>, pub prof_late: Option<(Vec<f64>, Vec<f64>)>, pub profs: Vec<(f64, (Vec<f64>, Vec<f64>), (Vec<f64>, Vec<f64>))>,
    pub obslim: Option<(f64, Vec<f64>, Vec<f64>)>,
}

pub struct Rc { pub k: K, pub line: Line, pub plan: PlanCfg, pub ctl: CtlCfg, pub amax: f64, pub pk: crate::branches::PitK, pub pitt: bool, pub pit: Option<crate::pitframe::PitFrame> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rail { Reframed, Plain, Dump }

impl Rc {
    pub fn own_rail(&mut self, c: &Cfg) -> Rail {
        let (Some(ax), Some(az)) = (c.vf_opt("aligned_x"), c.vf_opt("aligned_z")) else { return Rail::Dump };
        let pts: Vec<(f64, f64)> = ax.iter().zip(&az).map(|(a, b)| (*a, *b)).collect();
        let plain = crate::line::rail_from_aligned(&pts, &|_, _| 0.0);
        let same = |o: &Line, j: &Line| o.x.len() == j.x.len() && (0..o.x.len()).all(|k| [(o.x[k], j.x[k]), (o.z[k], j.z[k]), (o.s[k], j.s[k]), (o.th[k], j.th[k]), (o.k[k], j.k[k]), (o.rl[k], j.rl[k])].iter().all(|(a, b)| a.to_bits() == b.to_bits()));
        let mut cands = vec![];
        if let (Some(cr), Some(gr), Some(a0x), Some(a0z)) = (c.vf_opt("rf_pre_cr"), c.vf_opt("rf_pre_gr"), c.vf_opt("aligned0_x"), c.vf_opt("aligned0_z")) {
            let a0: Vec<(f64, f64)> = a0x.iter().zip(&a0z).map(|(a, b)| (*a, *b)).collect();
            cands.push((Rail::Reframed, crate::line::reframe(&plain, &cr, &gr, c.f("rf_pre_sgn"), &a0, &pts, 0.5, 40.0, 250.0)));
        }
        cands.push((Rail::Plain, plain));
        for (kind, o) in cands {
            if same(&o, &self.line) { let y = self.line.y.clone(); self.line = Line { y, ..o }; return kind; }
        }
        Rail::Dump
    }

    pub fn new(c: &Cfg) -> Rc {
        let b = |n: &str| c.b(n); let f = |n: &str| c.f(n);
        let profs = c.table_pairs("RAI_PROFS_").into_iter().map(|(k, v)| {
            let a = v.as_array().unwrap();
            let pf = |x: &serde_json::Value| { let p = x.as_array().unwrap(); (c.vec_value(&p[0]), c.vec_value(&p[1])) };
            (k, pf(&a[0]), pf(&a[1]))
        }).collect();
        let steer = c.m.get("STEER_LN_").filter(|v| !v.is_null()).map(|v| {
            let a = v.as_array().unwrap();
            (c.vec_value(&a[0]), c.vec_value(&a[1]), c.vec_value(&a[2]), a[3].as_f64().unwrap())
        });
        let line = Line {
            s: c.vf("line_s"), x: c.vf("line_x"), y: c.vf("line_y"), z: c.vf("line_z"), th: c.vf("line_θ"), k: c.vf("line_κ"), rl: c.vf("line_rl"),
            total: f("line_total"), pose_lerp: b("POSE_LERP"), segment_tangent: b("SEGMENT_TANGENT"), catmull_tangent: b("CATMULL_TANGENT"),
            tangent_span: c.i("TANGENT_SPAN"), steer,
        };
        let k = K {
            prof_on: b("RAI_PROF_ON"), late: f("RAI_LATE"), entry: b("RAI_ENTRY"), entry_gap: f("RAI_ENTRY_GAP"), car_w: f("RAI_CAR_W"), car_l: f("RAI_CAR_L"),
            skill_plan: b("AI_SKILL_PLAN"), pass: b("RAI_PASS"), follow: b("RAI_FOLLOW"), lap1: f("RAI_LAP1"), walls: b("RAI_WALLS"), obs_alat: f("RAI_OBS_ALAT"),
            wide_brk: f("RAI_WIDE_BRK"), obslane: b("RAI_OBSLANE"), obswin: b("RAI_OBSWIN"), obshold: b("RAI_OBSHOLD"), obsboost: f("RAI_OBSBOOST"), obs_t: f("RAI_OBS_T"),
            obs_la: f("RAI_OBS_LA"), nosnap: b("RAI_NOSNAP"), offroad_v: f("RAI_OFFROAD_V"), lane_rate: f("RAI_LANE_RATE"), lane_v0: f("RAI_LANE_V0"),
            gridlane: b("RAI_GRIDLANE"), gridlane_k: f("RAI_GRIDLANE_K"), gridlane_v: f("RAI_GRIDLANE_V"), power: f("RAI_POWER"), launch_fade: b("RAI_LAUNCH_FADE"),
            spread: b("RAI_SPREAD"), pp: b("RAI_PP"), amax_steer: f("RAI_AMAX_STEER"), yield_: b("RAI_YIELD"), vlat: f("RAI_VLAT"), pathk: b("RAI_PATHK"),
            brkease: b("RAI_BRKEASE"), brkease_slip: f("RAI_BRKEASE_SLIP"), brkease_band: f("RAI_BRKEASE_BAND"), brkease_loaded: b("FN_BRKEASE_LOADED"),
            rwf: f("RAI_RWF"), rw_r: f("RW_R_"), tc: b("RAI_TC"), limiter: f("RAI_LIMITER"), mistake_rate: f("RAI_MISTAKE_RATE"), follow_margin: f("RAI_FOLLOW_MARGIN"),
            brake_paced: f("RAI_BRAKE_PACED"), brake_plan: f("RAI_BRAKE_PLAN"), follow_paced: b("FN_FOLLOW_PACED"), slowpass_cap: b("RAI_SLOWPASS_CAP"),
            follow_reach: b("RAI_FOLLOW_REACH"), slowlat: b("RAI_SLOWLAT"), droop: b("RAI_DROOP"), zone_t: f("RAI_ZONE_T"), zone_k: f("RAI_ZONE_K"),
            zone_lift: f("RAI_ZONE_LIFT"), zone_hw: f("FN_ZONE_HW"), side_mem: f("RAI_SIDE_MEM"), slowlat_wt: f("RAI_SLOWLAT_WT"), slowenv_t: f("RAI_SLOWENV_T"),
            slowenv_clr: f("RAI_SLOWENV_CLR"), slowenv_on: b("FN_SLOWENV_ON"), pass_alat: f("RAI_PASS_ALAT"), pass_hott: f("RAI_PASS_HOTT"), passobs: b("RAI_PASSOBS"),
            passobs_m: f("RAI_PASSOBS_M"), pass_t0: f("RAI_PASS_T0"), pass_reach: b("RAI_PASS_REACH"), pass_noov: b("RAI_PASS_NOOV"), look_lat: f("RAI_LOOK_LAT"),
            look_gap: f("RAI_LOOK_GAP"), will: f("RAI_WILL"), entry_k: f("RAI_ENTRY_K"), rule_on: b("RULE_ON"), rule_ai_obey: b("RULE_AI_OBEY"), rule_ai_zone: f("RULE_AI_ZONE"),
            rule_gap: f("RULE_GAP"), lane_max: f("LANE_MAX"), aggr: f("RAI_AGGR"), simple: c.has("RAI_SIMPLE") && b("RAI_SIMPLE"),
            talent: c.vf("RAI_TALENT"), eng: c.vf("RAI_ENG"), minskill: c.vf("RAI_MINSKILL"), aggr_car: c.vf("RAI_AGGR_CAR"), brake_k: c.vf("RAI_BRAKE_K"), mrate: c.vf("RAI_MRATE"),
            prof: c.pair_opt("RAI_PROF_"), prof_late: c.pair_opt("RAI_PROF_LATE_"), profs,
            obslim: c.m.get("RAI_OBSLIM_").filter(|v| !v.is_null()).map(|v| { let a = v.as_array().unwrap(); (a[0].as_f64().unwrap(), c.vec_value(&a[1]), c.vec_value(&a[2])) }),
        };
        let plan = PlanCfg { car_len: f("CAR_LEN"), car_wid: f("CAR_WID"), rail: f("RAIL"), pass_radius: f("PASS_RADIUS"), avoid_corner: b("AVOID_CORNER"),
            classicv: c.vf_opt("CLASSICV_"), vt_brake: b("VT_BRAKE"), brake_a: f("BRAKE_A") };
        let ctl = CtlCfg { lane_max: f("LANE_MAX"), pp_la_t: f("PP_LA_T"), pp_wheelbase: f("PP_WHEELBASE"), pp_maxsteer: f("PP_MAXSTEER"), pp_yawk: f("PP_YAWK"),
            spin_lo: f("SPIN_LO"), spin_hi: f("SPIN_HI"), ai_trail: b("AI_TRAIL") };
        let fd = |n: &str, d: f64| if c.has(n) { c.f(n) } else { d };
        let bm = if c.has("book_misc") { c.vf("book_misc") } else { vec![0.0, 1.0, 1.0, 1.0, 1.0, 15.0, 1.4, 8.0] };
        let pk = crate::branches::PitK { pit_box: fd("PIT_BOX", f64::NAN), pit_end: fd("PIT_END", f64::NAN), pit_lap: fd("PIT_LAP_", f64::NAN), cool_pace: fd("RAI_COOL_PACE", 0.7),
            cool_ramp: fd("RAI_COOL_RAMP", 8.0), limp_pace: fd("RAI_LIMP_PACE", 0.6), remove_s: fd("RAI_REMOVE_S", 6.0), spin_on: fd("RAI_SPINREC_ON", 0.0) != 0.0,
            spin_in: fd("RAI_SPINREC_IN", 100.0 * (std::f64::consts::PI / 180.0)), spin_out: fd("RAI_SPINREC_OUT", 35.0 * (std::f64::consts::PI / 180.0)), is_race: fd("IS_RACE", 1.0) != 0.0, service_s: fd("RAI_SERVICE_S", 8.0),
            pit_in: fd("PIT_IN", f64::NAN), pitpark: fd("PITPARK", 1.0) != 0.0, retire_s: bm[5], race_laps: bm[0] as i64, pit_on: bm[1] != 0.0, nosnap: bm[2] != 0.0, nosnap_upset: bm[3] != 0.0, spin_lim: bm[6], limp_ms: bm[7], repair_on: bm[4] != 0.0,
            prac_laps: (3.0, 7.0), prac_pause: (60.0, 240.0), prac_runs: true };
        let pitt = pk.pit_lap.is_finite();
        let pit = crate::pitframe::PitFrame::from_cfg(c);
        Rc { amax: f("AI_AMAX"), k, line, plan, ctl, pk, pitt, pit }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pass { pub held: f64, pub side: i64, pub passee: i64, pub until: f64, pub ds0: f64, pub entry: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideMem { pub lo: (f64, f64), pub hi: (f64, f64) }
const SM_NEW: SideMem = SideMem { lo: (f64::NEG_INFINITY, f64::NEG_INFINITY), hi: (f64::INFINITY, f64::NEG_INFINITY) };

#[derive(Clone, Copy, Debug, Default)]
pub struct Phys { pub x: f64, pub z: f64, pub th: f64, pub v: f64, pub yaw: f64, pub tu: f64, pub tv: f64, pub wf: f64, pub wrl: f64, pub wrr: f64 }

#[derive(Clone, Copy, Debug, Default)]
pub struct Flags { pub gone: bool, pub out: bool, pub rec: bool, pub cool: bool, pub repair: bool, pub inpit: bool, pub dsq: bool, pub onroad: bool,
    pub rep: (u8, f64), pub cool_st: (u8, f64), pub out_t: f64, pub spin: (u8, f64, f64), pub cool_t0: f64, pub pstop: bool,
    pub bfp: bool, pub dsqn: bool, pub pitp: Option<crate::branches::PitP>, pub pitw: Option<crate::branches::PitW> }

impl Flags {
    pub fn refresh(&mut self) {
        use crate::branches::{cool, rep};
        self.out = !self.out_t.is_nan(); self.cool = self.cool_st.0 != 0; self.repair = self.rep.0 != 0;
        self.inpit = matches!(self.cool_st.0, cool::PIT | cool::STOP | cool::PARKED) || matches!(self.rep.0, rep::RPIT | rep::SERVICE | rep::PITOUT | rep::DTPIT | rep::STALL);
    }
}

#[derive(Clone, Debug)]
pub struct State {
    pub clock: f64, pub ddt: f64, pub ppr: (f64, f64), pub pv: f64,
    pub rng1: Xoshiro, pub rng2: Mt,
    pub slp: HashMap<i64, (f64, f64, f64)>, pub env: Vec<(f64, f64)>,
    pub dec: Vec<f64>, pub vprev: Vec<f64>,
    pub cars: Vec<AiCar>, pub ph: Vec<Phys>, pub flags: Vec<Flags>,
    pub tls: Vec<f64>, pub latv: Vec<f64>, pub lprev: Vec<f64>, pub ps: Vec<Pass>, pub sm: Vec<SideMem>,
    pub launch: HashMap<usize, bool>, pub mnext: Vec<f64>, pub mist: HashMap<usize, (f64, f64)>, pub spell: Vec<(i64, i64)>,
    pub bk: Book, pub own_pit: bool,
    pub others: Vec<(f64, f64, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    pub progt: HashMap<usize, (f64, f64)>, pub stall_of: HashMap<usize, usize>, pub prun: HashMap<usize, i64>, pub pith: HashMap<usize, i64>,
    pub bf_served: Vec<bool>, pub prev_s: Vec<f64>,
    pub grass: Vec<bool>,
    pub upset: Vec<bool>,
    pub abs: Vec<f64>, pub hit: Vec<bool>,
    pub player_laps: i64, pub sim_t: f64,
    pub own: Vec<(Option<crate::branches::PitP>, Option<crate::branches::PitW>)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out { pub thr: f64, pub brk: f64, pub st: f64, pub vt: f64, pub tls: f64, pub tlane: f64 }

impl State {
    fn ensure_tls(&mut self, i: usize) { while self.tls.len() < i { self.tls.push(f64::NAN); } }
    fn ensure_lane(&mut self, i: usize) { while self.lprev.len() < i { self.lprev.push(f64::NAN); } while self.latv.len() < i { self.latv.push(0.0); } }
    fn ensure_ps(&mut self, i: usize) { while self.ps.len() < i { self.ps.push(Pass { held: 0.0, side: 0, passee: -1, until: 0.0, ds0: 0.0, entry: false }); } }
    fn ensure_sm(&mut self, i: usize) { while self.sm.len() < i { self.sm.push(SM_NEW); } }
}

#[inline] fn ab(x: f64) -> f64 { x.abs() }

struct Ctx<'a> { rc: &'a Rc, vend: &'a std::cell::RefCell<Vec<f64>> }
impl Ctx<'_> {
    fn k(&self) -> &K { &self.rc.k }
    fn aggr(&self, i: usize) -> f64 { let k = self.k(); if i <= k.aggr_car.len() { k.aggr_car[i - 1] } else { k.aggr } }
    fn brake_k(&self, i: usize) -> f64 { let k = self.k(); if 1 <= i && i <= k.brake_k.len() { k.brake_k[i - 1] } else { 1.0 } }
    fn pv(&self, st: &State, k: usize, i: usize) -> f64 { if k < i && k >= 1 && !st.flags[k - 1].gone && self.vend.borrow()[k - 1].is_finite() { self.vend.borrow()[k - 1] } else { st.ph[k - 1].v } }
    fn car(&self, st: &State, kk: usize, i: usize) -> (f64, f64, f64) {
        let n = st.cars.len();
        if kk == 0 { (st.ppr.0, st.ppr.1, st.pv) } else if kk <= n { (st.cars[kk - 1].s, st.cars[kk - 1].lane, self.pv(st, kk, i)) } else { st.others[kk - n - 1] }
    }
    fn prof(&self, i: usize, late: bool) -> Option<&(Vec<f64>, Vec<f64>)> {
        let k = self.brake_k(i); let kk = self.k();
        if k != 1.0 { if let Some(p) = kk.profs.iter().find(|p| p.0 == k) { return Some(if late { &p.2 } else { &p.1 }); } }
        if late { kk.prof_late.as_ref() } else { kk.prof.as_ref() }
    }
    fn power(&self, v: f64, i: usize) -> f64 {
        let k = self.k();
        let p = if k.launch_fade { k.power + (1.0 - k.power) * clamp(1.0 - v / 14.0, 0.0, 1.0) } else { k.power };
        p * (if k.spread && i <= k.eng.len() { k.eng[i - 1] } else { 1.0 })
    }
    fn droop(&self, v: f64) -> f64 { if self.k().droop { let m = max(v, 0.0) / 80.0; min(m * m * m / 0.25, 2.0) } else { 0.0 } }
    fn obslim(&self, s: f64, total: f64) -> (f64, f64) {
        let o = self.k().obslim.as_ref().unwrap();
        let j = (fint(jmod(s, total) / o.0)).rem_euclid(o.1.len() as i64) as usize;
        (o.1[j], o.2[j])
    }
    fn rule_zone_at(&self, s: f64, frac: f64, total: f64) -> bool {
        let Some((stn, v)) = self.k().prof.as_ref() else { return false };
        let n = v.len() as i64; if n < 10 { return false; }
        let ds = stn[1] - stn[0];
        let k = clamp((fint(jmod(s, total) / ds) + 1) as f64, 1.0, n as f64) as i64;
        let mut vmax = f64::NEG_INFINITY;
        for j in 0..=rint(150.0 / ds) { vmax = max(vmax, v[(crate::mod1(k - j, n) - 1) as usize]); }
        v[(k - 1) as usize] < frac * vmax
    }
    fn zone_factor(&self, i: usize, s: f64, v: f64, total: f64) -> f64 {
        let k = self.k();
        if !(k.zone_hw > 0.0 && v > 15.0) { return 0.0; }
        let Some((fs, fv)) = self.prof(i, false) else { return 0.0 };
        let d = fs[1]; let n = fv.len() as i64;
        let k0 = fint(jmod(s, total) / d) + 1; let reach = k.zone_t * v;
        for j in 0..=rint(reach / d) {
            if fv[(crate::mod1(k0 + j, n) - 1) as usize] < v - 1.0 { return clamp((k.zone_t - j as f64 * d / v) / (k.zone_t / 2.0), 0.0, 1.0); }
        }
        0.0
    }
    fn next_apex(&self, i: usize, s: f64, v: f64, total: f64) -> f64 {
        let Some((fs, fv)) = self.prof(i, false) else { return f64::NAN };
        let d = fs[1]; let n = fv.len() as i64; let k0 = fint(jmod(s, total) / d) + 1;
        let mut jb = -1;
        for j in 0..=rint(200.0 / d) { if fv[(crate::mod1(k0 + j, n) - 1) as usize] < v - 1.0 { jb = j; break; } }
        if jb < 0 { return f64::NAN; }
        let mut ja = jb;
        while ja < jb + rint(400.0 / d) && fv[(crate::mod1(k0 + ja + 1, n) - 1) as usize] <= fv[(crate::mod1(k0 + ja, n) - 1) as usize] { ja += 1; }
        s + ja as f64 * d
    }
    fn corner_ahead(&self, prof: Option<&(Vec<f64>, Vec<f64>)>, s: f64, v: f64, total: f64) -> (f64, i64) {
        let Some((fs, fv)) = prof else { return (f64::INFINITY, 0) };
        let d = fs[1]; let n = fv.len() as i64;
        let k0 = fint(jmod(s, total) / d) + 1;
        let mut jb = -1;
        for j in 0..=rint(400.0 / d) { if fv[(crate::mod1(k0 + j, n) - 1) as usize] < v { jb = j; break; } }
        if jb < 0 { return (f64::INFINITY, 0); }
        let mut ja = jb;
        while ja < jb + rint(400.0 / d) && fv[(crate::mod1(k0 + ja + 1, n) - 1) as usize] <= fv[(crate::mod1(k0 + ja, n) - 1) as usize] { ja += 1; }
        let la = self.rc.line.racelane(jmod(s + ja as f64 * d, total));
        (jb as f64 * d, if ab(la) < 1.0 { 0 } else { jsign(la) as i64 })
    }
    fn slowenv(&self, st: &State, t: f64, lat: f64) -> (f64, f64) {
        let (mut lo, mut hi) = (lat, lat);
        let Some(last) = st.env.last() else { return (lo, hi) };
        let t1 = last.0;
        for h in st.env.iter().rev() { if t1 - h.0 > t { break; } lo = min(lo, h.1); hi = max(hi, h.1); }
        (lo, hi)
    }
    fn slowenv_d(&self, st: &State, lat: f64, mylane: f64, dv: f64, g: f64) -> f64 {
        let k = self.k();
        if !(k.slowenv_on && dv > 0.5) { return f64::INFINITY; }
        let tc = (max(g, 0.0) + 2.0 * k.car_l) / dv;
        if !(tc > k.slowenv_clr) { return f64::INFINITY; }
        let (lo, hi) = self.slowenv(st, min(tc, k.slowenv_t), lat);
        if mylane < lo { lo - mylane } else if mylane > hi { mylane - hi } else { 0.0 }
    }
    fn slowlat_on(&self, k: i64, v: f64, myv: f64) -> bool { if k == 0 { myv - v > 4.0 } else { myv - v > 8.0 && v < 0.6 * myv } }
    fn slowlat_d(&self, st: &State, k: i64, lat: f64, mylane: f64, v: f64, myv: f64, g: f64) -> f64 {
        let mut d = ab(lat - mylane);
        if k == 0 { d = min(d, self.slowenv_d(st, lat, mylane, myv - v, g)); }
        if !self.slowlat_on(k, v, myv) { return d; }
        let r = st.slp.get(&k).map_or(0.0, |p| p.2);
        let tc = clamp(max(g, 0.0) / (myv - v), 0.0, 2.0);
        let lp = lat + r * tc;
        let dp = if jsign(lp - mylane) != jsign(lat - mylane) { 0.0 } else { ab(lp - mylane) };
        let toward = -jsign(lat - mylane) * r > 0.5;
        max(min(d, dp) - (if toward { 0.8 } else { 0.0 }), 0.0)
    }
    fn slowlat_wall(&self, st: &State, lat: f64, v: f64, me_lane: f64, me_v: f64) -> (f64, f64) {
        let k = self.k();
        if !k.slowlat { return (lat, 0.0); }
        let r = st.slp.get(&0).map_or(0.0, |p| p.2);
        let sd = jsign(lat - me_lane);
        let mut lp = if -sd * r > 0.5 { lat + r * k.slowlat_wt } else { lat };
        let dv = me_v - v;
        if sd != 0.0 && k.slowenv_on && dv > 0.5 && 2.0 * k.car_l / dv > k.slowenv_clr {
            let (elo, ehi) = self.slowenv(st, min(2.0 * k.car_l / dv, k.slowenv_t), lat);
            lp = if sd > 0.0 { min(lp, elo) } else { max(lp, ehi) };
        }
        if lp == lat { return (lat, 0.0); }
        if jsign(lp - me_lane) != sd { lp = me_lane + sd * 0.5 * k.car_w + 0.01 * sd; }
        if ab(lp - me_lane) <= 0.5 * k.car_w { lp = me_lane + sd * (0.5 * k.car_w + 0.01); }
        (lp, if self.slowlat_on(0, v, me_v) { (me_v - v) * k.slowlat_wt } else { 0.0 })
    }

    fn follow_cap(&self, st: &State, i: usize, free: f64, skip: i64) -> (f64, i64) {
        let k = self.k(); let total = self.rc.line.total;
        let me = &st.cars[i - 1]; let myv_phys = self.pv(st, i, i);
        let a = (if k.follow_paced { k.brake_paced } else { k.brake_plan }) * self.brake_k(i);
        let margin = k.follow_margin * (1.05 - self.aggr(i)) / 0.55;
        let mut best = free; let mut kb: i64 = -1;
        let zf = self.zone_factor(i, me.s, myv_phys, total);
        for kk in 0..=st.cars.len() + st.others.len() {
            if kk == i { continue; }
            let (s, lat, v) = self.car(st, kk, i);
            if kk as i64 == skip && !(k.slowpass_cap && v < 0.5 * myv_phys) { continue; }
            let ds = jmod(s - me.s + total / 2.0, total) - total / 2.0;
            let reach = if k.follow_reach { max(200.0, myv_phys * myv_phys / (2.0 * a) + 60.0) } else { 200.0 };
            if !(0.0 < ds && ds < reach) { continue; }
            let g = ds - k.car_l;
            let mut dl = ab(lat - me.lane);
            if k.slowlat { dl = self.slowlat_d(st, kk as i64, lat, me.lane, v, myv_phys, g); }
            let abk = max(a, if kk + 1 <= st.dec.len() { st.dec[kk] } else { 0.0 });
            let mut cap = if g > margin { let m = max(v, 0.0); (m * m * a / abk + 2.0 * a * (g - margin)).sqrt() } else { max(v, 0.0) * clamp(g / margin, 0.0, 1.0) };
            if v < 2.0 { cap = max(cap, 4.0); }
            let w = clamp((dl - 1.25) / 3.0, 0.0, 1.0);
            if abk < a + 1.0 { cap += (1.0 - w) * self.droop(me.v); }
            if zf > 0.0 && v > 10.0 {
                let mh = margin + k.zone_hw * myv_phys;
                if g < mh { cap = min(cap, v - zf * min(k.zone_lift, k.zone_k * (mh - g))); }
            }
            let c = cap + w * (free - cap);
            if c < best { best = c; kb = kk as i64; }
        }
        (max(best, 0.0), kb)
    }

    fn step_round(&self, st: &State, i: usize, vt: &mut f64, lo: &mut f64, hi: &mut f64) {
        let k = self.k(); let total = self.rc.line.total; let me = &st.cars[i - 1]; let lm = k.lane_max;
        for kk in 0..=st.cars.len() + st.others.len() {
            if kk == i || (kk >= 1 && kk <= st.cars.len() && st.flags[kk - 1].gone) { continue; }
            let (s, lat, v) = self.car(st, kk, i);
            if v > 5.0 || !lat.is_finite() { continue; }
            let ds = jmod(s - me.s + total / 2.0, total) - total / 2.0;
            if !(-k.car_l < ds && ds < max(40.0, 2.5 * me.v)) { continue; }
            let clr = k.car_w + 1.0;
            if (lat - clr) + lm >= lm - (lat + clr) { *hi = min(*hi, lat - clr); } else { *lo = max(*lo, lat + clr); }
            if ab(lat - me.lane) < k.car_w + 0.2 && ds > 0.0 {
                let g = ds - k.car_l;
                if g < 0.5 { *vt = 0.0; } else if g < 3.0 * k.car_l { *vt = min(*vt, max(v, 0.0) + 3.0); }
            }
        }
        if *lo > *hi { let mid = (*lo + *hi) / 2.0; *lo = mid; *hi = mid; }
    }

    fn walls(&self, st: &mut State, i: usize) -> (f64, f64) {
        let k = self.k(); let total = self.rc.line.total;
        let me = st.cars[i - 1].clone();
        let (w, l) = (k.car_w, k.car_l); let agg = self.aggr(i); let dt = st.ddt;
        let clr = 1.5 * w + 1.0 - agg;
        st.ensure_sm(i);
        let mut m = st.sm[i - 1]; let t = st.clock;
        let mut lo = if m.lo.1 > t { m.lo.0 } else { f64::NEG_INFINITY };
        let mut hi = if m.hi.1 > t { m.hi.0 } else { f64::INFINITY };
        let mut others: Vec<(f64, f64, i64, f64)> = Vec::new();
        for (kk, c) in st.cars.iter().enumerate() {
            let kk1 = kk + 1; if kk1 == i { continue; }
            let att = if k.yield_ && kk1 <= st.ps.len() && st.ps[kk1 - 1].passee == i as i64 { st.ps[kk1 - 1].side } else { 0 };
            others.push((c.s, c.lane, att, 0.0));
        }
        let (plat, pahead) = self.slowlat_wall(st, st.ppr.1, st.pv, me.lane, me.v);
        others.push((st.ppr.0, plat, 0, pahead));
        for &(s, lat, v) in &st.others {
            let ahead = if k.slowlat && self.slowlat_on(0, v, me.v) { (me.v - v) * k.slowlat_wt } else { 0.0 };
            others.push((s, lat, 0, ahead));
        }
        for (s, lat, att, ahead) in others {
            let ds = jmod(s - me.s + total / 2.0, total) - total / 2.0;
            let back = if att != 0 { 2.0 * l + k.entry_gap } else { l * (1.0 + 0.2 * agg) };
            if !(-back < ds && ds < l + ahead) { continue; }
            let d = lat - me.lane;
            let ok = if att != 0 { ab(d) < 2.75 * w && d * att as f64 > 0.0 } else { 0.5 * w < ab(d) && ab(d) < 2.75 * w };
            if !ok { continue; }
            if if att != 0 { att > 0 } else { d > 0.0 } {
                let w_ = if att != 0 { max(lat - clr, min(me.lane - 2.0 * dt, lat - 0.5 * w)) } else { lat - clr };
                hi = min(hi, w_); m = SideMem { lo: m.lo, hi: (w_, t + k.side_mem) };
            } else {
                let w_ = if att != 0 { min(lat + clr, max(me.lane + 2.0 * dt, lat + 0.5 * w)) } else { lat + clr };
                lo = max(lo, w_); m = SideMem { lo: (w_, t + k.side_mem), hi: m.hi };
            }
        }
        st.sm[i - 1] = m;
        if lo > hi { let mid = (lo + hi) / 2.0; lo = mid; hi = mid; }
        (lo, hi)
    }

    fn mistake(&self, st: &mut State, i: usize, s: f64, v: f64, onrace: bool) -> (f64, bool) {
        let k = self.k(); let total = self.rc.line.total;
        if !(k.mistake_rate > 0.0 && i <= k.mrate.len()) { return (1.0, false); }
        let t = st.clock;
        if onrace && t >= st.mnext[i - 1] {
            st.mnext[i - 1] = t + 60.0;
            if !st.mist.contains_key(&i) && st.rng2.rand() < 1.0 - exp(-k.mrate[i - 1]) { let b = 0.5 + st.rng2.rand(); st.mist.insert(i, (f64::NAN, b)); }
        }
        let Some(mut m) = st.mist.get(&i).copied() else { return (1.0, false) };
        if !onrace { st.mist.remove(&i); return (1.0, false); }
        if m.0.is_nan() {
            let a = self.next_apex(i, s, v, total);
            if a.is_nan() { return (1.0, false); }
            m = (a, m.1); st.mist.insert(i, m);
        }
        let ds = jmod(s - m.0 + total / 2.0, total) - total / 2.0;
        if ds > 15.0 { st.mist.remove(&i); return (1.0, false); }
        (1.0 + 0.12 * m.1, true)
    }

    fn limiter(&self, st: &mut State, i: usize, lap: i64) -> f64 {
        let k = self.k();
        if k.limiter <= 0.0 || i > st.spell.len() { return 1.0; }
        let (mut until, rolled) = st.spell[i - 1];
        if lap != rolled {
            if lap >= 1 && lap >= until && st.rng1.rand() < k.limiter * (1.0 - k.minskill[i - 1]) { until = lap + st.rng1.rand_range(3); }
            st.spell[i - 1] = (until, lap);
        }
        if lap < until { k.minskill[i - 1] } else { 1.0 }
    }
}

fn range_n(stop: f64, step: f64) -> i64 { fint(stop / step) + 1 }

impl Ctx<'_> {
    fn pass(&self, st: &mut State, i: usize, free0: f64) -> f64 {
        let k = self.k(); let l = &self.rc.line; let total = l.total; let t = st.clock; let dt = st.ddt;
        st.ensure_ps(i);
        let (w, len) = (k.car_w, k.car_l); let agg = self.aggr(i); let clr = 1.5 * w + 1.0 - agg;
        let v = self.pv(st, i, i); let lanemax = k.lane_max;
        let me_s = st.cars[i - 1].s; let me_lane = st.cars[i - 1].lane;
        let mut free = free0;
        let (mut plo, mut phi) = if k.passobs && k.obslane && k.obslim.is_some() { self.obslim(me_s, total) } else { (f64::NEG_INFINITY, f64::INFINITY) };
        plo = max(plo, -lanemax); phi = min(phi, lanemax); if plo > phi { plo = -lanemax; phi = lanemax; }
        let hot = |d: f64| -> bool {
            if !(k.pass_alat > 0.0) { return false; }
            let n = range_n(max(d, 10.0), 10.0);
            (0..n).any(|j| { let x = j as f64 * 10.0; ab(l.curv_at(me_s + x)) * (v * v) > k.pass_alat })
        };
        let lrv = if k.lane_v0 > 0.0 { k.lane_rate * clamp(k.lane_v0 / max(v, 1.0), 0.5, 1.0) } else { k.lane_rate };
        let hotmove = |dl: f64| -> bool { if k.pass_hott > 0.0 { hot(v * (ab(dl) / max(lrv, 0.5) + k.pass_hott)) } else { hot(2.0 * v) } };
        let obsahead = |d: f64| -> (f64, f64) {
            if !(k.passobs && k.obslane && k.obslim.is_some() && k.passobs_m > 0.0) { return (plo, phi); }
            let (mut a_, mut b_) = (plo, phi);
            let n = range_n(max(d, 4.0), 4.0);
            for j in 0..n { let x = j as f64 * 4.0; let (l_, h_) = self.obslim(me_s + x, total); a_ = max(a_, l_); b_ = min(b_, h_); }
            let m_ = k.passobs_m * v;
            (a_ + (if a_.is_finite() && a_ > -lanemax { m_ } else { 0.0 }), b_ - (if b_.is_finite() && b_ < lanemax { m_ } else { 0.0 }))
        };
        let along = |s: f64| jmod(s - me_s + total / 2.0, total) - total / 2.0;
        let carof = |st: &State, kk: usize| -> (f64, f64, f64) { self.car(st, kk, i) };
        let all = st.cars.len() + st.others.len();
        let blocked = |st: &State, tgt: f64, skipk: i64| -> bool {
            let mut b = false;
            for kk in 0..=all {
                if kk == i || kk as i64 == skipk { continue; }
                let (s2, l2, _) = carof(st, kk); let d2 = along(s2);
                if -len < d2 && d2 < len && min(me_lane, tgt) - w < l2 && l2 < max(me_lane, tgt) + w { b = true; }
            }
            b
        };
        let mut tgt = f64::NAN;
        if st.ps[i - 1].side != 0 {
            let psv = st.ps[i - 1].clone();
            let (s, lat, vb) = carof(st, psv.passee as usize); let ds = along(s);
            let tg = if psv.entry { psv.side as f64 * lanemax } else { lat + psv.side as f64 * clr };
            if t > psv.until && ds > -len && ds < psv.ds0 - 1.0 { st.ps[i - 1].until = t + max(5.0 * agg, 1.0); st.ps[i - 1].ds0 = ds; }
            let wrong = psv.entry && ds > 0.0 && (me_lane - lat) * (psv.side as f64) < -0.5 * w;
            let noov = k.rule_on && k.rule_ai_obey && ds > len + k.rule_gap && self.rule_zone_at(me_s, k.rule_ai_zone, total);
            let narrow = k.passobs_m > 0.0 && ds > -len && { let oa = obsahead(1.5 * v); let tn = lat + psv.side as f64 * clr;
                !(oa.0 <= tn && tn <= oa.1) || (if psv.side > 0 { lat < oa.0 } else { lat > oa.1 }) };
            let until_now = st.ps[i - 1].until;
            if ds < -len || ds > 200.0 || t > until_now || blocked(st, tg, psv.passee) || wrong || noov || narrow {
                st.ps[i - 1].side = 0; if ds < -len { st.ps[i - 1].held = 0.0; }
            } else {
                tgt = clamp(tg, plo, phi);
                let (mut cap, _) = self.follow_cap(st, i, free, if ab(lat - me_lane) > w { psv.passee } else { -1 });
                if ds > 0.0 {
                    let gap = max(ds - len, 0.0);
                    cap = min(cap, vb + 1.0 + (gap / 2.0 + 10.0) * clamp((ab(lat - me_lane) - w) / w, 0.0, 1.0));
                }
                free = cap;
            }
        }
        if st.ps[i - 1].side == 0 {
            let (mut cap, kb) = self.follow_cap(st, i, free, -1);
            let stopped = kb != -1 && carof(st, kb as usize).2 < 5.0 && v > 8.0;
            if stopped { st.ps[i - 1].held = max(st.ps[i - 1].held, 2.0); }
            else if kb != -1 && cap < free - 0.5 && cap < v + 0.5 + self.droop(v) && v > 15.0 { st.ps[i - 1].held += dt; }
            else { st.ps[i - 1].held = max(0.0, st.ps[i - 1].held - dt); }
            let braking = st.dec[i] > 2.0 || (kb != -1 && st.dec.get(kb as usize).is_some_and(|d| *d > 2.0)) || self.corner_ahead(self.prof(i, false), me_s, v, total).0 < v;
            if st.ps[i - 1].held >= 2.0 && kb != -1 && t > k.pass_t0 && (stopped || !k.entry || !braking) {
                let (s, lat, vb) = carof(st, kb as usize); let ds = along(s); let gap = max(ds - len, 0.0);
                let vpot = min(free, v + 6.0);
                let gain = 100.0 * (vpot - vb) / max(vpot, 1.0);
                if ds < 190.0 && (stopped || gain > (2.0 - agg) * k.will) {
                    let closing = max(vpot - vb, 0.1); let tt = (gap + len + w) / closing;
                    let timers = if kb >= 1 && (kb as usize) <= st.sm.len() { st.sm[kb as usize - 1] } else { SM_NEW };
                    let bys = timers.lo.1 > t || timers.hi.1 > t;
                    let (mut bside, mut bscore, mut broom) = (0i64, 0.0f64, 0.0f64);
                    for sd in [-1i64, 1] {
                        let tg = lat + sd as f64 * clr;
                        if tg < plo || tg > phi { continue; }
                        if k.passobs_m > 0.0 { let oa = obsahead(v * (tt + k.pass_hott)); if !(oa.0 <= tg && tg <= oa.1) || (if sd > 0 { lat < oa.0 } else { lat > oa.1 }) { continue; } }
                        if kb >= 1 && (kb as usize) <= st.ps.len() && st.ps[kb as usize - 1].side == sd { continue; }
                        if blocked(st, tg, kb) { continue; }
                        let mut room = 550.0;
                        for kk in 0..=all {
                            if kk == i || kk as i64 == kb { continue; }
                            let (s2, l2, _) = carof(st, kk); let d2 = along(s2);
                            if d2 > 0.0 && ab(l2 - tg) < w { room = min(room, d2); }
                        }
                        let rem = max(0.0, (if sd > 0 { timers.hi.1 } else { timers.lo.1 }) - t);
                        let sc = (room - 75.0 * rem) * min(1.0, 4.5 / max(ab(tg - me_lane), 0.1)) * (if bys { 0.5 } else { 1.0 });
                        if sc > bscore { bside = sd; bscore = sc; broom = room; }
                    }
                    let reach = !k.pass_reach || bside == 0 || k.lane_rate <= 0.0 || ab(clamp(lat + bside as f64 * clr, plo, phi) - me_lane) / k.lane_rate < tt;
                    let noov_ = k.pass_noov && k.rule_on && k.rule_ai_obey && ds > len + k.rule_gap && self.rule_zone_at(me_s, k.rule_ai_zone, total);
                    if bside != 0 && reach && !noov_ && (stopped || (tt < 3.5 && broom / closing > tt && !hotmove(clamp(lat + bside as f64 * clr, plo, phi) - me_lane))) {
                        let p = &mut st.ps[i - 1]; p.side = bside; p.passee = kb; p.until = t + max(5.0 * agg, 1.0); p.ds0 = ds; p.entry = false;
                        tgt = clamp(lat + bside as f64 * clr, plo, phi);
                        let (c2, _) = self.follow_cap(st, i, free, if ab(lat - me_lane) > w { kb } else { -1 });
                        cap = min(c2, vb + 1.0 + (gap / 2.0 + 10.0) * clamp((ab(lat - me_lane) - w) / w, 0.0, 1.0));
                    }
                }
            }
            if k.entry && st.ps[i - 1].side == 0 && kb != -1 && !stopped && t > k.pass_t0 && v > 25.0 {
                let (s, lat, _vb) = carof(st, kb as usize); let ds = along(s); let gap = max(ds - len, 0.0);
                let (db, ins) = self.corner_ahead(self.prof(i, false), me_s, v, total);
                let reach = min(k.entry_k * v * v / (2.0 * k.brake_plan) * (1.0 - 1.0 / k.late), k.entry_gap);
                let tg = lat + ins as f64 * clr;
                if ins != 0 && v * (clr / 3.5 + 0.5) < db && db < 250.0 && ds > 0.0 && gap + 0.5 * len < reach && ab(lat - me_lane) < w && plo <= tg && tg <= phi && !hot(db)
                    && (k.passobs_m <= 0.0 || { let oa = obsahead(max(db, 1.5 * v)); oa.0 <= tg && tg <= oa.1 })
                    && (me_lane - lat) * ins as f64 > -0.25 * w
                    && !blocked(st, tg, kb) && !(kb >= 1 && (kb as usize) <= st.ps.len() && st.ps[kb as usize - 1].side == ins) {
                    let mut room = 550.0;
                    for kk in 0..=all {
                        if kk == i || kk as i64 == kb { continue; }
                        let (s2, l2, _) = carof(st, kk); let d2 = along(s2);
                        if d2 > 0.0 && ab(l2 - tg) < w { room = min(room, d2); }
                    }
                    if room > db + 50.0 {
                        let p = &mut st.ps[i - 1]; p.side = ins; p.passee = kb; p.until = t + db / v + 3.0; p.ds0 = ds; p.entry = true;
                        tgt = clamp(ins as f64 * lanemax, plo, phi);
                    }
                }
            }
            if tgt.is_nan() && k.look_lat > 0.0 && kb != -1 && st.ps[i - 1].held >= 1.0 {
                let (s, lat, vb) = carof(st, kb as usize); let gap = along(s) - len;
                if 0.0 < gap && gap < k.look_gap && vb > 15.0 {
                    let sd = if lat >= 0.0 { -1.0 } else { 1.0 };
                    let tg = lat + sd * k.look_lat;
                    if ab(tg) <= lanemax && !blocked(st, tg, kb) && !(k.pass_hott > 0.0 && hotmove(tg - me_lane)) { tgt = tg; }
                }
            }
            free = cap;
        }
        let want = if tgt.is_nan() { 0.0 } else { tgt - l.racelane(me_s) };
        let tl = st.cars[i - 1].tlane;
        st.cars[i - 1].tlane = tl + clamp(want - tl, -3.5 * dt, 3.5 * dt);
        free
    }
}

pub fn decide(rc: &Rc, st: &mut State, vend: &[f64]) -> Vec<Option<(Out, bool)>> { decide_hooked(rc, st, vend, None) }

pub struct Stepped { pub vend: f64 }
pub fn decide_hooked(rc: &Rc, st: &mut State, vend: &[f64], mut hook: Option<&mut dyn FnMut(usize, &Out, &mut State) -> Stepped>) -> Vec<Option<(Out, bool)>> {
    let vend_cell = std::cell::RefCell::new(vend.to_vec());
    let cx = Ctx { rc, vend: &vend_cell };
    let k = &rc.k; let line = &rc.line; let total = line.total; let ddt = st.ddt;
    let mut vts = plan(&mut st.cars, line, &rc.plan, &mut st.rng1, (st.ppr.0, st.ppr.1, st.pv), &st.others, rc.amax, ddt, !k.follow, !k.pass);
    st.clock += ddt;
    let n = st.ph.len() + 1;
    if st.dec.len() != n {
        st.dec = vec![0.0; n]; st.vprev = vec![0.0; n]; st.vprev[0] = st.pv; for q in 1..n { st.vprev[q] = st.ph[q - 1].v; }
    }
    for q in 0..n {
        let vk = if q == 0 { st.pv } else { st.ph[q - 1].v };
        st.dec[q] += (max((st.vprev[q] - vk) / max(ddt, 1e-3), 0.0) - st.dec[q]) * min(1.0, ddt / 0.2);
        st.vprev[q] = vk;
    }
    let mut outs: Vec<Option<(Out, bool)>> = Vec::new();
    for i in 1..=st.ph.len() {
        if st.flags[i - 1].gone { outs.push(None); continue; }
        let fl = st.flags[i - 1]; let pcv = st.ph[i - 1].v; let ph = st.ph[i - 1];
        if k.prof_on {
            let ps_i = if i <= st.ps.len() { Some(st.ps[i - 1].clone()) } else { None };
            let late = k.late > 1.0 && ps_i.as_ref().is_some_and(|p| p.side != 0 && p.passee >= 1 && p.passee as usize <= st.cars.len()
                && { let pe = &st.cars[p.passee as usize - 1]; let d = jmod(pe.s - st.cars[i - 1].s + total / 2.0, total) - total / 2.0;
                     -2.0 * k.car_l < d && d < 2.0 * k.car_l + (if k.entry { k.entry_gap } else { 0.0 })
                     && (!k.entry || ab(pe.lane - st.cars[i - 1].lane) > k.car_w) });
            let onrace = !fl.rec && !fl.inpit && !fl.out;
            let (mk, ml) = cx.mistake(st, i, st.cars[i - 1].s, pcv, onrace);
            let (fs, fv) = cx.prof(i, late || ml).expect("no speed profile");
            let kk = clamp((fint(jmod(st.cars[i - 1].s + 5.0, total) / fs[1]) + 1) as f64, 1.0, fv.len() as f64) as usize;
            let talent = if i <= k.talent.len() { k.talent[i - 1] } else { 1.0 };
            let vp = fv[kk - 1] * (if ml { 1.0 } else { talent * cx.limiter(st, i, st.cars[i - 1].lap) }) * mk;
            if k.skill_plan && i <= k.talent.len() { vts[i - 1] *= k.talent[i - 1]; }
            vts[i - 1] = if ml || (late && k.entry) { vp } else { min(vts[i - 1], vp) };
        }
        if k.pass {
            vts[i - 1] = cx.pass(st, i, vts[i - 1]);
            if st.cars[i - 1].lap < 1 { vts[i - 1] *= k.lap1; }
        } else if k.follow {
            vts[i - 1] = cx.follow_cap(st, i, vts[i - 1], -1).0;
        }
        let (mut wlo, mut whi) = if k.walls { cx.walls(st, i) } else { (f64::NEG_INFINITY, f64::INFINITY) };
        if k.simple && !k.pass { cx.step_round(st, i, &mut vts[i - 1], &mut wlo, &mut whi); }
        let (mut obsheld, mut obsla, mut obsboost) = (false, f64::INFINITY, false);
        let (lane_i, s_i) = (st.cars[i - 1].lane, st.cars[i - 1].s);
        if k.obs_alat > 0.0 || k.wide_brk >= 0.0 {
            st.ensure_lane(i);
            let lp_ = st.lprev[i - 1];
            if !(lp_.is_nan() || ab(lane_i - lp_) > 2.0) { st.latv[i - 1] += ((lane_i - lp_) / max(ddt, 1e-3) - st.latv[i - 1]) * min(1.0, ddt / 0.1); }
            st.lprev[i - 1] = lane_i;
        }
        if k.obslane {
            let (mut olo, mut ohi) = cx.obslim(s_i, total);
            if k.obs_alat > 0.0 {
                let vl = st.latv[i - 1];
                if olo.is_finite() && vl < 0.0 { olo += vl * vl / (2.0 * k.obs_alat); }
                if ohi.is_finite() && vl > 0.0 { ohi -= vl * vl / (2.0 * k.obs_alat); }
            }
            let (nlo, nhi) = (max(wlo, olo), min(whi, ohi));
            if nlo <= nhi { wlo = nlo; whi = nhi; }
            else if k.obswin && ab(lane_i) <= k.lane_max + 1.5 && !fl.rec && !fl.inpit && !fl.cool {
                let lim = if olo > whi { olo } else { ohi };
                wlo = lim; whi = lim; vts[i - 1] = min(vts[i - 1], pcv - 3.0);
            }
            obsheld = k.obshold && (olo.is_finite() || ohi.is_finite());
            if obsheld && k.obsboost > 1.0 && i <= st.latv.len() {
                let lp2 = lane_i + st.latv[i - 1] * k.obs_t; let lv = st.latv[i - 1];
                obsboost = (lv < -0.5 && (lp2 < wlo || lane_i < wlo)) || (lv > 0.5 && (lp2 > whi || lane_i > whi));
            }
            if obsheld && k.obs_la > 0.0 && i <= st.latv.len() {
                let lpred = lane_i + st.latv[i - 1] * k.obs_t;
                if lpred < wlo || lpred > whi || lane_i < wlo || lane_i > whi { obsla = k.obs_la; }
            }
        }
        let (mut out_t, mut rep_st) = (fl.out_t, fl.rep);
        if fl.cool_st.0 == crate::branches::cool::COOL { vts[i - 1] *= crate::branches::cool_pace(&rc.pk, fl.cool_t0, st.clock); }
        if fl.dsqn && out_t.is_nan() { out_t = st.clock; rep_st = (0, 0.0); }
        else if fl.bfp && !st.bk.bf_served.get(i - 1).copied().unwrap_or(false) && rep_st.0 == 0 && fl.cool_st.0 == 0 && rc.pitt && out_t.is_nan() { rep_st = (crate::branches::rep::DT, st.clock); }
        if rep_st.0 == crate::branches::rep::LIMP {
            vts[i - 1] *= rc.pk.limp_pace;
            st.cars[i - 1].tlane = clamp(-(k.lane_max - 0.5), min(wlo + 0.3, whi), max(whi - 0.3, wlo));
        }
        if k.nosnap && fl.rec && !fl.onroad { vts[i - 1] = min(vts[i - 1], k.offroad_v); }
        let mut tls_out = st.cars[i - 1].tlane;
        if k.lane_rate > 0.0 {
            st.ensure_tls(i);
            let mut tl0 = st.tls[i - 1]; let tlw = st.cars[i - 1].tlane;
            let mut lr = if k.lane_v0 > 0.0 { k.lane_rate * clamp(k.lane_v0 / max(pcv, 1.0), 0.5, 1.0) } else { k.lane_rate };
            if k.gridlane && !st.launch.get(&i).copied().unwrap_or(false) {
                if !st.launch.contains_key(&i) {
                    st.launch.insert(i, pcv > 3.0);
                    if !st.launch[&i] { tl0 = lane_i - line.racelane(s_i); }
                }
                if !st.launch[&i] {
                    lr = min(lr, k.gridlane_k * pcv);
                    if pcv > k.gridlane_v || (!tl0.is_nan() && ab(tlw - tl0) < 0.05) { st.launch.insert(i, true); }
                }
            }
            st.tls[i - 1] = if tl0.is_nan() { tlw } else { tl0 + clamp(tlw - tl0, -lr * ddt, lr * ddt) };
            tls_out = st.tls[i - 1];
        }
        let dev = if k.lane_rate > 0.0 { st.tls[i - 1] } else { st.cars[i - 1].tlane };
        let yielding = k.yield_ && st.ps.iter().any(|p| p.side != 0 && p.passee == i as i64);
        let args = CtlArgs { power: cx.power(pcv, i), pp: k.pp, amax: if obsboost { k.obsboost * k.amax_steer } else { k.amax_steer }, lo: wlo, hi: whi,
            holdwall: obsheld || yielding, la_max: obsla, vlat: if k.vlat > 0.0 && !fl.rec && !fl.inpit { k.vlat } else { f64::INFINITY }, pathk: k.pathk, steerln: line.steer.is_some() };
        let (mut thr, mut brk, mut stv) = controller(line, &rc.ctl, s_i, lane_i, dev, vts[i - 1], ph.x, ph.z, ph.th, pcv, ph.yaw, &args);
        let pc = crate::branches::Pc { x: ph.x, z: ph.z, th: ph.th, v: pcv, yaw: ph.yaw };
        let own = st.own_pit && rc.pit.is_some();
        let (mut cool_pp, mut rep_pp, mut rep_pw, mut cool_pw) = (fl.pitp, fl.pitp, fl.pitw, fl.pitw);
        if own {
            let pf = rc.pit.as_ref().unwrap(); let mut hint = st.bk.pith.get(&i).copied().unwrap_or(0);
            (cool_pp, cool_pw, rep_pp, rep_pw) = (None, None, None, None);
            if fl.cool && (fl.cool_st.0 == crate::branches::cool::COOL || fl.cool_st.0 == crate::branches::cool::PIT) && rc.pitt && rc.pk.pit_in.is_finite() {
                let (p, w) = crate::book::own_cool(pf, &mut hint, &pc, fl.cool_st, i, st.bk.stall_of.get(&i).copied().unwrap_or(i));
                cool_pp = p; cool_pw = w;
            }
            if rep_st.0 != 0 && rc.pitt { let (p, w) = crate::book::own_rep(pf, &mut hint, &pc, rep_st, i); rep_pp = p; rep_pw = w; }
            if cool_pp.is_some() || rep_pp.is_some() { st.bk.pith.insert(i, hint); }
            while st.bk.own.len() < i { st.bk.own.push((None, None)); }
            st.bk.own[i - 1] = if rep_st.0 != 0 { (rep_pp, rep_pw) } else { (cool_pp, cool_pw) };
        }
        let pf_opt = if own { rc.pit.as_ref() } else { None };
        let nt = max(k.talent.len() as f64, 1.0) as usize;
        if k.wide_brk >= 0.0 && i <= st.latv.len() && !fl.cool && pcv > 15.0 {
            let lpred = lane_i + st.latv[i - 1] * k.obs_t; let edge = k.lane_max + 1.5; let lv = st.latv[i - 1];
            if (lpred < wlo && lv < 0.0) || (lpred > whi && lv > 0.0) || (lpred < -edge && lv < 0.0) || (lpred > edge && lv > 0.0) { thr = 0.0; brk = min(brk, k.wide_brk); }
        }
        let mut cool_new = fl.cool_st; let mut pstop_new = fl.pstop;
        if fl.cool {
            let nb = st.flags.iter().filter(|f| f.cool_st.0 == crate::branches::cool::PIT || f.cool_st.0 == crate::branches::cool::PARKED).count();
            let co = crate::branches::cool_step(&rc.pk, fl.cool_st.0, fl.cool_st.1, pc, cool_pp.zip(cool_pw), (thr, brk, stv), pf_opt, nb, nt, cool_pp);
            (thr, brk, stv) = co.cmd; cool_new = co.cool;
            if let Some(x) = co.stall_of { st.bk.stall_of.insert(i, x); }
        }
        let mut draw = crate::branches::Draw::None;
        if rep_st.0 != 0 {
            let ro = crate::branches::repair_step(&rc.pk, rep_st.0, rep_st.1, st.clock, fl.pstop, pc, (rep_pp, rep_pw), (thr, brk, stv), pf_opt, i, nt);
            (thr, brk, stv) = ro.cmd; draw = ro.draw; rep_st = ro.rep;
            if ro.serve { while st.bk.bf_served.len() < i { st.bk.bf_served.push(false); } st.bk.bf_served[i - 1] = true; }
            if ro.serviced { pstop_new = false; if let Some(a) = st.bk.abs.get_mut(i - 1) { *a = 0.0; } }
        }
        let gone_now = !out_t.is_nan() && st.clock - out_t > rc.pk.remove_s;
        if !out_t.is_nan() { thr = 0.0; brk = 1.0; stv = 0.0; }
        let mut spin_new = fl.spin;
        let mut spinrec = false;
        if !gone_now && rc.pk.spin_on && !fl.cool && out_t.is_nan() {
            let rth = line.pose_at(s_i, 0.0).3;
            let (act, cmd, new) = crate::branches::spin_recover(&rc.pk, fl.spin, (ph.th, rth), lane_i, pcv, st.clock);
            spin_new = new;
            if act { spinrec = true; (thr, brk, stv) = cmd; }
        }
        match draw {
            crate::branches::Draw::PracticePause => { let u = st.rng2.rand(); let ps = rc.pk.prac_pause.0 + (rc.pk.prac_pause.1 - rc.pk.prac_pause.0) * u; rep_st = (crate::branches::rep::SERVICE, st.clock + ps); }
            crate::branches::Draw::PracticeLaps => { let u = st.rng2.rand(); st.bk.prun.insert(i, rint(rc.pk.prac_laps.0 + (rc.pk.prac_laps.1 - rc.pk.prac_laps.0) * u)); }
            crate::branches::Draw::BackInRace | crate::branches::Draw::None => {}
        }
        {
            let f = &mut st.flags[i - 1];
            f.out_t = out_t; f.rep = rep_st; f.cool_st = cool_new; f.spin = spin_new; f.pstop = pstop_new; f.gone = f.gone || gone_now; f.refresh();
        }
        if gone_now { st.cars[i - 1].lane = 1.0e3; outs.push(None); continue; }
        if matches!(draw, crate::branches::Draw::BackInRace | crate::branches::Draw::PracticeLaps) && k.lane_rate > 0.0 && st.tls.len() >= i { st.tls[i - 1] = lane_i; tls_out = lane_i; }
        if k.brkease && brk > 0.0 && !spinrec && !fl.cool && pcv > 8.0 {
            brk = brake_ease(brk, ph.wf, ph.wrl, ph.wrr, ph.tu, k.rwf, k.rw_r, k.brkease_slip, k.brkease_band, 0.25, k.brkease_loaded);
        }
        if k.tc && thr > 0.0 && !spinrec {
            let u = max(ph.tu, 3.0);
            let slip = (max(ph.wrl, ph.wrr) * k.rw_r - u) / u;
            let beta = ab(atan2_(ph.tv, u));
            let d5 = 5.0 * (std::f64::consts::PI / 180.0);
            thr *= clamp(1.0 - (slip - 0.06) / 0.06, 0.0, 1.0) * clamp(1.0 - (beta - d5) / d5, 0.0, 1.0);
        }
        let out = Out { thr, brk, st: stv, vt: vts[i - 1], tls: tls_out, tlane: st.cars[i - 1].tlane };
        outs.push(Some((out, false)));
        match hook.as_mut() {
            Some(h) => { let r = h(i, &out, st); if i <= vend_cell.borrow().len() { vend_cell.borrow_mut()[i - 1] = r.vend; } }
            None => { if st.bk.grass.get(i - 1).copied().unwrap_or(false) { st.rng1.rand(); } }
        }
    }
    outs
}
#[inline] fn atan2_(y: f64, x: f64) -> f64 { crate::atan2(y, x) }
