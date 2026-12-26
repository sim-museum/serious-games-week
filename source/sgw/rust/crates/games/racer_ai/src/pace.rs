// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, line::Line, max, min, profile::Prof};
use racer_phys::jmath::expo;

pub fn amax_paced(pct: f64, set_grip: f64, plan_max: f64) -> f64 {
    min(set_grip * clamp(8.5 * ((pct / 69.4) * (pct / 69.4)), 4.0, 13.0), plan_max)
}
pub fn brake_paced(amax_paced: f64) -> f64 { clamp(0.9 * amax_paced, 4.5, 12.0) }

pub fn proflap(st: &[f64], v: &[f64], power: f64) -> f64 { proflap_w(st, v, power, None) }
pub fn proflap_w(st: &[f64], v: &[f64], power: f64, wet: Option<u8>) -> f64 {
    let n = v.len(); let ds = st[1] - st[0];
    let pm = 500.0 * power; let cd = 500.0 / (80.0f64 * 80.0 * 80.0);
    let mut w = v.to_vec();
    for _ in 0..2 {
        for k in 0..n {
            let j = if k == n - 1 { 0 } else { k + 1 }; let u = w[k];
            let tr = match wet { Some(l) => 8.0 * (crate::wet::wet_mu(l, u) * crate::wet::wet_mux(l)), None => 8.0 };
            let acc = max(min(tr, pm / max(u, 5.0) - cd * (u * u)), 0.05);
            w[j] = min(w[j], (u * u + 2.0 * acc * ds).sqrt());
        }
    }
    let mut s = 0.0; for k in 0..n { s += 2.0 * ds / (w[k] + w[if k == n - 1 { 0 } else { k + 1 }]); }
    s
}

pub struct Fit { pub ai_pct: f64, pub power: f64, pub amax_plan: f64, pub brake_plan: f64, pub set_grip: f64, pub plan_max: f64, pub gamma: f64 }

fn fit_parts(prof: &Prof, line: &Line, f: &Fit) -> (f64, f64, f64) {
    let full = prof.profile_dry(line, f.amax_plan, f.brake_plan);
    let tf = proflap(&full.0, &full.1, f.power);
    if f.ai_pct >= 100.0 { return (tf, tf, 1.0); }
    let a60 = amax_paced(60.0, f.set_grip, f.plan_max);
    let p60 = prof.profile_dry(line, a60, clamp(0.9 * a60, 4.5, 12.0));
    let t60 = proflap(&p60.0, &p60.1, f.power);
    let tgt = tf * expo::pow(t60 / tf, (100.0 / f.ai_pct).ln() / (100.0f64 / 60.0).ln());
    let lap = |k: f64| proflap(&full.0, &full.1, f.power * k);
    let (mut lo, mut hi) = (0.1f64, 1.0f64);
    if lap(lo) <= tgt { hi = lo; } else {
        for _ in 0..24 { let mid = 0.5 * (lo + hi); if lap(mid) > tgt { lo = mid } else { hi = mid } }
    }
    (tgt, tf, hi)
}

pub fn engfit(prof: &Prof, line: &Line, f: &Fit) -> f64 {
    if f.ai_pct >= 100.0 { return 1.0; }
    expo::pow(fit_parts(prof, line, f).2, 1.0 / f.gamma)
}

pub fn target_lap(prof: &Prof, line: &Line, f: &Fit) -> f64 { fit_parts(prof, line, f).0 }

pub const WETK_MAX: f64 = 1.4;
pub fn wet_fit(prof: &Prof, line: &Line, amax_plan: f64, brake_plan: f64, power: f64) -> (f64, f64, f64) {
    let lvl = prof.wet;
    if lvl <= 1 { return (1.0, f64::NAN, f64::NAN); }
    let dry = prof.profile_dry(line, amax_plan, brake_plan);
    let td = proflap(&dry.0, &dry.1, power);
    let tgt = td / crate::wet::wet_pace(lvl);
    let tw = |k: f64| { let p = prof.profile_wk(line, amax_plan, brake_plan, k, true); proflap_w(&p.0, &p.1, power, Some(lvl)) };
    let t1 = tw(1.0);
    let mut k = 1.0;
    if t1 > tgt {
        let (mut lo, mut hi) = (1.0f64, WETK_MAX);
        if tw(hi) > tgt { k = hi; } else {
            for _ in 0..16 { let mid = 0.5 * (lo + hi); if tw(mid) > tgt { lo = mid } else { hi = mid } }
            k = hi;
        }
    }
    (k, td, t1)
}
