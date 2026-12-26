// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cars::SimCar;
use racer_ai::{atan2, branches::rep, cfg::Cfg, line::Line, pitframe::PitFrame, racecraft::State};
use racer_race::pit::PitCfg;

#[derive(Default)]
pub struct PitX {
    pub ph: i64,
    pub flag_at: Vec<(f64, i64, bool)>,
    pub dmg_at: Vec<(f64, usize, f64, bool)>,
    pub log: bool,
    pub prev: Vec<(u8, u8, bool)>,
    pub lines: Vec<String>,
    pub bf_prev: bool,
    pub you_st: u8,
    pub rail: Option<Line>, pub mode: bool,
    pub rail_stop: Option<Line>, pub stop: bool,
    pub win: (f64, f64),
    pub stall: Option<crate::pitbox::Stall>,
    pub car: (f64, f64),
    pub marks: Vec<racer_sim::world::StallMark>, pub marks_key: String,
    pub hint: bool, pub abort_t: f64,
}

impl PitX {
    pub fn from_env() -> PitX {
        let parse = |k: &str| -> Vec<Vec<f64>> { std::env::var(k).ok().map(|v| v.split(';').filter(|e| !e.is_empty()).map(|e| e.split(':').filter_map(|x| x.trim().parse().ok()).collect()).collect()).unwrap_or_default() };
        PitX {
            flag_at: parse("RACER_FLAG_AT").into_iter().filter(|v| v.len() >= 2).map(|v| (v[0], v[1] as i64, false)).collect(),
            dmg_at: parse("RACER_DMG_AT").into_iter().filter(|v| v.len() >= 3).map(|v| (v[0], v[1] as usize, v[2], false)).collect(),
            log: std::env::var("RACER_PIT_LOG").is_ok_and(|v| v != "0"),
            abort_t: f64::NEG_INFINITY,
            ..Default::default()
        }
    }
}

pub fn practice_range(key: &str, d: (f64, f64)) -> (f64, f64) {
    match std::env::var(key) { Ok(v) => { let f: Vec<f64> = v.split(|c| c == ',' || c == '/').filter_map(|x| x.trim().parse().ok()).collect(); if f.len() >= 2 { (f[0], f[f.len() - 1]) } else { d } } Err(_) => d }
}

pub fn pit_cfg(c: &Cfg, rcfg: &racer_race::input::Cfg, pf: &PitFrame, nai: usize) -> PitCfg {
    PitCfg {
        pitstop_on: true, pit_secs: 8.0, meatball_min: 0.01, pit_in: c.f("PIT_IN"), pit_box: c.f("PIT_BOX"), pit_end: c.f("PIT_END"), service_s: 8.0,
        has_pitt: true, pit_on: true, pitpark: true, practice_runs: true, is_race: rcfg.is_race, total: rcfg.ail_total, nstalls: pf.stalls.len() as i64,
        human_stalls: pf.human_stalls as i64, pitstall_step: pf.stall_step as i64, n_talent: nai as i64, tlap: pf.tlap, seed: c.f("AI_SEED"), mishap_on: false, dt_kmh: rcfg.dt_kmh,
        practice_laps: practice_range("JM_PRACTICE_LAPS", (3.0, 7.0)), pause: practice_range("JM_PRACTICE_PAUSE", (60.0, 240.0)),
        stall_x: (1..=nai as i64 + 1).map(|i| pf.stall(i).map_or(f64::NAN, |s| s.0)).collect(),
    }
}

pub fn in_pit_box(pf: Option<&PitFrame>, hint: &mut i64, x: f64, z: f64, cline: &Line, mine: Option<(f64, f64)>) -> bool {
    if let Some(pf) = pf.filter(|p| p.has_pit_line() && p.pit_box.is_finite()) {
        let (sg, d, h) = pf.tlocate(x, z, *hint); *hint = h;
        let lap = pf.tlap;
        if let Some((sd, sl)) = mine.or_else(|| pf.stall_at(0)) {
            return (racer_ai::jmod(sg - sd + lap / 2.0, lap) - lap / 2.0).abs() <= 6.0 && (d - sl).abs() < 3.5;
        }
        let lo = pf.pit_box - 30.0; let hi = (if pf.pit_end.is_finite() { pf.pit_end } else { pf.pit_box + 60.0 }) + 20.0;
        return racer_ai::jmod(sg - lo, lap) <= hi - lo && (d - pf.pit_dlat_raw(sg)).abs() < 5.0;
    }
    let sc = crate::proj::project(cline, x, z, None).0;
    sc < 150.0 || sc > cline.total - 150.0
}

pub fn stall_start(pf: &PitFrame, st: &mut State, ai: &mut [SimCar], line: &Line, hat: &dyn Fn(f64, f64) -> Option<f64>, notes: &mut Vec<String>) -> usize {
    let n = ai.len().min(st.cars.len());
    if pf.stalls.is_empty() || n == 0 { return 0; }
    let (gap, lap) = (6.0, pf.tlap);
    let ref0 = pf.stall_at(0).map_or(0.0, |s| s.0);
    let mut idx: Vec<usize> = (1..=n).collect();
    let key = |i: usize| pf.stall(i as i64).map_or(f64::INFINITY, |s| -racer_ai::jmod(s.0 - ref0 + lap / 2.0, lap));
    idx.sort_by(|&a, &b| key(a).total_cmp(&key(b)));
    let mut rel: Vec<f64> = { let (lo, hi) = practice_range("JM_PRACTICE_OUT", (5.0, 150.0)); (0..idx.len()).map(|_| lo + (hi - lo) * st.rng2.rand()).collect() };
    rel.sort_by(|a, b| a.total_cmp(b));
    for k in 1..rel.len() { rel[k] = racer_ai::max(rel[k], rel[k - 1] + gap); }
    while st.tls.len() < n { st.tls.push(f64::NAN); }
    let mut parked = 0usize;
    for &i in &idx {
        let Some(stl) = pf.stall(i as i64) else { notes.push(format!("AI {i}: no stall -- its grid slot")); continue };
        let w = pf.tworld(stl.0, stl.1); let a = pf.tworld(stl.0 - 1.0, stl.1); let b = pf.tworld(stl.0 + 1.0, stl.1);
        let th = atan2(b.1 - a.1, b.0 - a.0);
        let c = &mut ai[i - 1];
        c.car.reseat(w.0, w.1, th, hat(w.0, w.1));
        c.car.x = w.0; c.car.z = w.1; c.car.theta = th;
        let (s, lat) = crate::proj::project(line, w.0, w.1, None);
        let car = &mut st.cars[i - 1];
        car.s = s; car.lane = lat; car.tlane = lat; car.v = 0.0; car.lap = 0;
        st.tls[i - 1] = f64::NAN;
        st.ph[i - 1] = racer_ai::racecraft::Phys { x: w.0, z: w.1, th, v: 0.0, yaw: 0.0, tu: 0.0, tv: 0.0, wf: 0.0, wrl: 0.0, wrr: 0.0 };
        st.flags[i - 1].rep = (rep::STALL, st.clock + rel[parked]);
        st.flags[i - 1].refresh();
        notes.push(format!("AI {i} in stall_{} (Classic {} m, lateral {}); race line s {s:.1}; leaves at t {:.1}", pf.stall_k(i as i64), stl.0, stl.1, st.clock + rel[parked]));
        parked += 1;
    }
    parked
}

pub fn pit_rail(pf: &PitFrame, base: &Line, stall: Option<(f64, f64)>) -> Option<(Line, (f64, f64))> {
    if !pf.has_pit_line() || pf.race_dlat_raw(0.0).is_nan() { return None; }
    let nrec = (pf.tlap / 3.0).round() as i64;
    let apart = |k: i64| (pf.pit_dlat_raw(3.0 * k.rem_euclid(nrec) as f64) - pf.race_dlat_raw(3.0 * k.rem_euclid(nrec) as f64)).abs() >= 2.0;
    let (kin, kend) = ((pf.pit_in / 3.0).round() as i64, (pf.pit_end / 3.0).round() as i64);
    let (mut lo, mut hi) = (kin, kend);
    while apart(lo - 1) && kin - lo < nrec / 2 { lo -= 1; }
    while apart(hi + 1) && hi - kend < nrec / 2 { hi += 1; }
    let (wlo, wlen) = (3.0 * lo as f64, 3.0 * (hi - lo) as f64);
    let n = base.x.len();
    let (mut x, mut z) = (base.x.clone(), base.z.clone()); let mut rl = base.rl.clone();
    let mut hint = 0i64;
    for k in 0..n {
        let (sg, _, h) = pf.tlocate(base.x[k], base.z[k], hint); hint = h;
        let u = racer_ai::jmod(sg - wlo, pf.tlap);
        if u > wlen { continue; }
        let w = racer_ai::min(1.0, racer_ai::min(u / 60.0, (wlen - u) / 60.0));
        let d = match stall {
            Some((sd, sl)) if { let rel = racer_ai::jmod(sg - sd + pf.tlap / 2.0, pf.tlap) - pf.tlap / 2.0; rel > -60.0 && rel < 30.0 } => {
                let rel = racer_ai::jmod(sg - sd + pf.tlap / 2.0, pf.tlap) - pf.tlap / 2.0;
                let r = racer_ai::clamp((rel + 60.0) / 40.0, 0.0, 1.0);
                pf.pit_dlat(sg) * (1.0 - r) + sl * r
            }
            _ => if pf.pit_box - 20.0 <= sg && sg <= pf.pit_end + 30.0 { pf.clear_dlat(sg) } else { pf.pit_dlat(sg) },
        };
        let p = pf.tworld(sg, d);
        x[k] = base.x[k] + w * (p.0 - base.x[k]); z[k] = base.z[k] + w * (p.1 - base.z[k]); rl[k] = base.rl[k] * (1.0 - w);
    }
    let mut sacc = vec![0.0; n];
    for i in 1..n { sacc[i] = sacc[i - 1] + racer_ai::hypot(x[i] - x[i - 1], z[i] - z[i - 1]); }
    let total = sacc[n - 1] + racer_ai::hypot(x[0] - x[n - 1], z[0] - z[n - 1]);
    let th: Vec<f64> = (0..n).map(|i| atan2(z[(i + 1) % n] - z[i], x[(i + 1) % n] - x[i])).collect();
    let kr: Vec<f64> = (0..n).map(|i| { let j = (i + 1) % n; racer_ai::wrap_pi(th[j] - th[i]).abs() / racer_ai::max(racer_ai::hypot(x[j] - x[i], z[j] - z[i]), 0.5) }).collect();
    let k: Vec<f64> = (0..n as i64).map(|i| { let mut a = 0.0; for d in -2..=2i64 { a += kr[(i + d).rem_euclid(n as i64) as usize]; } a / 5.0 }).collect();
    let mut l = base.clone();
    l.s = sacc; l.x = x; l.z = z; l.th = th; l.k = k; l.rl = rl; l.total = total;
    Some((l, (wlo, wlen)))
}
