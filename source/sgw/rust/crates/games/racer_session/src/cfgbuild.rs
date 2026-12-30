// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::linebuild::AiLine;
use racer_ai::{cfg::Cfg, line::Line, pace, profile::Prof, jmod};
use serde_json::{json, Map, Value};

pub fn jnum(x: f64) -> Value { if x.is_nan() { json!("NaN") } else if x == f64::INFINITY { json!("Inf") } else if x == f64::NEG_INFINITY { json!("-Inf") } else { json!(x) } }
pub fn jvec(v: &[f64]) -> Value { Value::Array(v.iter().map(|x| jnum(*x)).collect()) }

const OBSLANE_M: f64 = 0.35;
const OBSLANE_PRE: f64 = 100.0;
const CARW: f64 = 0.95;
const LANE_MAX: f64 = 3.8;

pub fn obstacle_lanes(line: &Line, solids: &racer_glue::walls::Solids) -> (f64, Vec<f64>, Vec<f64>) {
    let ds = 2.0; let total = line.total;
    let n = racer_ai::max(2.0, (total / ds).floor()) as usize;
    let (mut lo, mut hi) = (vec![f64::NEG_INFINITY; n], vec![f64::INFINITY; n]);
    for (k, sd) in solids.solids.iter().enumerate() {
        let (ox, oz, r) = (sd.x, sd.z, sd.r);
        let b = solids.boxes.get(k).copied().flatten();
        let pts: Vec<(f64, f64)> = match b {
            None => vec![(ox + r, oz), (ox - r, oz), (ox, oz + r), (ox, oz - r)],
            Some(b) => { let (c, s) = (racer_ai::cos(b.2), racer_ai::sin(b.2));
                [(b.0, b.1), (b.0, -b.1), (-b.0, b.1), (-b.0, -b.1)].iter().map(|&(lx, lz)| (ox + c * lx - s * lz, oz + s * lx + c * lz)).collect() }
        };
        let pc = crate::proj::project(line, ox, oz, None);
        if pc.1.abs() > 14.0 { continue; }
        let pr: Vec<(f64, f64)> = pts.iter().map(|p| crate::proj::project(line, p.0, p.1, Some(pc.0))).collect();
        let lats: Vec<f64> = pr.iter().map(|q| q.1).collect();
        if !(lats.iter().all(|l| *l > 0.0) || lats.iter().all(|l| *l < 0.0)) { continue; }
        let mut ss: Vec<f64> = pr.iter().map(|q| q.0).collect();
        let (mx, mn) = (ss.iter().cloned().fold(f64::NEG_INFINITY, f64::max), ss.iter().cloned().fold(f64::INFINITY, f64::min));
        if mx - mn > total / 2.0 { ss = ss.iter().map(|&x| if x < total / 2.0 { x + total } else { x }).collect(); }
        let (s0, s1) = (ss.iter().cloned().fold(f64::INFINITY, f64::min), ss.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
        let (a, bnd) = (s0 - OBSLANE_PRE, s1 + 5.0);
        let cnt = ((bnd - a) / ds + 1e-9).floor() as i64;
        for i in 0..=cnt {
            let x = a + i as f64 * ds;
            let j = ((jmod(x, total) / ds).floor() as i64).rem_euclid(n as i64) as usize;
            if lats[0] > 0.0 { hi[j] = racer_ai::min(hi[j], lats.iter().cloned().fold(f64::INFINITY, f64::min) - CARW - OBSLANE_M); }
            else { lo[j] = racer_ai::max(lo[j], lats.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + CARW + OBSLANE_M); }
        }
    }
    for j in 0..n { if hi[j] - lo[j] < 2.0 * CARW { lo[j] = f64::NEG_INFINITY; hi[j] = f64::INFINITY; } }
    let _ = LANE_MAX;
    (ds, lo, hi)
}

pub fn derived(ai: &AiLine, base: &Map<String, Value>, chassis: &[&str], mass: f64, solids: Option<&racer_glue::walls::Solids>) -> Map<String, Value> {
    let mut m = base.clone();
    let l = &ai.line;
    for (k, v) in [("line_s", &l.s), ("line_x", &l.x), ("line_y", &l.y), ("line_z", &l.z), ("line_\u{3b8}", &l.th), ("line_\u{3ba}", &l.k), ("line_rl", &l.rl)] { m.insert(k.into(), jvec(v)); }
    m.insert("line_total".into(), jnum(l.total));
    if let Some(t) = &ai.classic.lat { m.insert("CLASSICLAT".into(), Value::Array(t.iter().map(|v| jvec(v)).collect())); }
    if let Some((lo, hi)) = &ai.classic.band { m.insert("CLASSICBAND".into(), Value::Array(vec![jvec(lo), jvec(hi)])); }
    if let Some(v) = &ai.classic.speed { m.insert("CLASSICV".into(), jvec(v)); m.insert("CLASSICV_".into(), jvec(v)); }
    let bk: Vec<f64> = chassis.iter().map(|c| racer_build::field::brake_k(mass, c)).collect();
    m.insert("RAI_BRAKE_K".into(), jvec(&bk));
    let mut c = Cfg { m: m.clone() }; c.add_profile_defaults();
    let g = |n: &str| c.f(n);
    let (amax_plan, brake_plan, late) = (g("RAI_AMAX_PLAN"), g("RAI_BRAKE_PLAN"), g("RAI_LATE"));
    let mut pr = Prof::from_cfg(&c);
    let ai_pct = g("AI_PCT");
    let fit = pace::Fit { ai_pct, power: g("RAI_POWER"), amax_plan, brake_plan, set_grip: g("RAI_SET_GRIP"), plan_max: g("RAI_PLAN_MAX"), gamma: m.get("RAI_ENGK_GAMMA").and_then(|v| v.as_f64()).unwrap_or(1.31) };
    let engk = pace::engfit(&pr, l, &fit);
    m.insert("RAI_ENGK".into(), json!(engk));
    let (wetk, td, t1) = pace::wet_fit(&pr, l, amax_plan, brake_plan, g("RAI_POWER") * engk);
    pr.wetk = wetk; m.insert("RAI_WETK".into(), json!(wetk));
    if pr.wet > 1 { m.insert("WET_FIT_LAPS".into(), jvec(&[td, t1])); }
    let pair = |p: &(Vec<f64>, Vec<f64>)| Value::Array(vec![jvec(&p.0), jvec(&p.1)]);
    let prof = pr.profile(l, amax_plan, brake_plan); let prof_late = pr.profile(l, amax_plan, brake_plan * late);
    let mut ks: Vec<f64> = vec![]; for k in &bk { if *k != 1.0 && !ks.contains(k) { ks.push(*k); } }
    ks.sort_by_key(|k| format!("{k:?}"));
    let profs = Value::Array(ks.iter().map(|&k| { let a = pr.profile(l, amax_plan, brake_plan * k); let b = pr.profile(l, amax_plan, brake_plan * k * late); json!([k, [pair(&a), pair(&b)]]) }).collect());
    for (k, v) in [("RAI_PROF", pair(&prof)), ("RAI_PROF_", pair(&prof)), ("RAI_PROF_LATE", pair(&prof_late)), ("RAI_PROF_LATE_", pair(&prof_late)), ("RAI_PROFS", profs.clone()), ("RAI_PROFS_", profs)] { m.insert(k.into(), v); }
    if let Some(s) = solids {
        let (ds, lo, hi) = obstacle_lanes(l, s);
        let v = json!([ds, jvec(&lo), jvec(&hi)]);
        m.insert("RAI_OBSLIM".into(), v.clone()); m.insert("RAI_OBSLIM_".into(), v);
    }
    m
}
