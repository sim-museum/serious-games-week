// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use crate::garage::{GarageData, GarageMath, Knobs, ARB_REF};
use crate::val::{Val, fmt_g, rnd, rnd1, rnd3};

pub const LBIN: f64 = 0.175127;
pub const MRK: [f64; 2] = [0.809881, 0.668786];
const CLASSIC_TOE_RAD_PER_IN: f64 = 0.04 * 0.5;
const TOE_DIAM_M: [f64; 2] = [0.60, 2.0 * 0.334];
pub const CLASSIC_WHEEL_CAL_DEG: f64 = 117.0;
const CAR_KR: [(&str, f64); 7] = [
    ("lotus", 1.0), ("eagle", 9500.0 / 9000.0), ("ferrari", 10000.0 / 9000.0), ("brabham", 8800.0 / 9000.0), ("cooper", 1.0),
    ("honda", 11500.0 / 9000.0), ("brm", 10500.0 / 9000.0),
];
const EXT: [(&str, &str); 7] = [("lotus", ".kj1"), ("eagle", ".kg1"), ("ferrari", ".ki1"), ("brabham", ".ka1"), ("cooper", ".ke1"), ("brm", ".kc1"), ("honda", ".kn1")];

pub fn xply_classicunits() -> bool {
    std::env::var("JM_XPLY_CLASSICUNITS").map_or(true, |v| v != "0")
}
fn xply_ramps() -> bool {
    std::env::var("JM_XPLY_RAMPS").map_or(true, |v| v != "0")
}
pub fn car_of_file(path: &str) -> Option<&'static str> {
    let ext = std::path::Path::new(path).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))?;
    EXT.iter().find(|(_, x)| *x == ext).map(|(c, _)| *c)
}

pub fn classic_table(k: &Knobs) -> Option<&BTreeMap<String, Val>> {
    match k.get("classic") {
        Some(Val::T(g)) if ["arb", "rate", "bump", "rebound"].iter().all(|x| g.contains_key(*x)) => Some(g),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Decoded {
    pub gears: Vec<f64>,
    pub fin: f64,
    pub ramp: Vec<f64>,
    pub psi: Vec<f64>,
    pub rate: Vec<f64>,
    pub bump: Vec<i32>,
    pub rebound: Vec<i32>,
    pub camber: Vec<f64>,
    pub rubber: Vec<f64>,
    pub toe: Vec<f64>,
    pub arb: Vec<f64>,
    pub ride: Vec<f64>,
    pub clutches: i32,
    pub fuel_gal: f64,
    pub steer: f64,
    pub bias: i32,
}
impl Decoded {
    pub fn field(&self, key: &str) -> Option<Vec<Val>> {
        let f = |v: &Vec<f64>| v.iter().map(|x| Val::F(*x)).collect();
        let i = |v: &Vec<i32>| v.iter().map(|x| Val::I(*x as i64)).collect();
        Some(match key {
            "rate" => f(&self.rate),
            "bump" => i(&self.bump),
            "rebound" => i(&self.rebound),
            "camber" => f(&self.camber),
            "toe" => f(&self.toe),
            "arb" => f(&self.arb),
            _ => return None,
        })
    }
}

pub fn decode_kj1(d: &[u8]) -> Result<Decoded, String> {
    if d.len() < 4 || &d[..4] != b"PGTS" || d.len() < 0x104 {
        return Err("not a classic setup file (no 'PGTS' header)".into());
    }
    let f = |o: usize, n: usize| -> Vec<f64> { (0..n).map(|k| f32::from_le_bytes(d[o + 4 * k..o + 4 * k + 4].try_into().unwrap()) as f64).collect() };
    let i = |o: usize, n: usize| -> Vec<i32> { (0..n).map(|k| i32::from_le_bytes(d[o + 4 * k..o + 4 * k + 4].try_into().unwrap())).collect() };
    let g = f(0x0C, 9);
    Ok(Decoded {
        gears: g[2..8].to_vec(),
        fin: g[8],
        ramp: f(0x54, 2),
        psi: f(0x5C, 4),
        rate: f(0x6C, 4),
        bump: i(0x7C, 4),
        rebound: i(0x8C, 4),
        camber: f(0x9C, 4),
        rubber: f(0xCC, 4),
        toe: f(0xDC, 2),
        arb: f(0xE4, 2),
        ride: f(0xEC, 2).into_iter().map(|x| x.max(2.5).min(5.0)).collect(),
        clutches: i(0xF4, 1)[0],
        fuel_gal: f(0xF8, 1)[0],
        steer: f(0xFC, 1)[0],
        bias: i(0x100, 1)[0],
    })
}
pub fn decode_hex(h: &str) -> Option<Decoded> {
    if h.len() % 2 != 0 {
        return None;
    }
    let b: Option<Vec<u8>> = (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).ok()).collect();
    decode_kj1(&b?).ok()
}

fn clamp_step(v: f64, lo: f64, hi: f64, step: f64, base: f64) -> (f64, bool) {
    let c = v.max(lo).min(hi);
    (base + rnd((c - base) / step) * step, c != v)
}

pub fn knob_spring(gd: &GarageData, rate: f64, axle: usize) -> (f64, bool, f64) {
    let want = rate * LBIN / MRK[axle].powf(2.0);
    let (lo, hi) = if axle == 0 { (gd.sf("spring", "min_front"), gd.sf("spring", "max_front")) } else { (gd.sf("spring", "min_rear"), gd.sf("spring", "max_rear")) };
    let (v, c) = clamp_step(want, lo, hi, gd.sf("spring", "step"), 0.0);
    (v, c, want)
}
pub fn knob_clicks(c: f64) -> i64 {
    rnd((c.max(1.0).min(5.0) - 1.0) / 4.0 * 12.0) as i64
}
fn ref_rate(m: &dyn GarageMath, axle: usize) -> f64 {
    m.arb_rate(axle, ARB_REF[axle].0, &ARB_REF[axle].1.to_string())
}
pub fn knob_bar(gd: &GarageData, m: &dyn GarageMath, lbin: f64, axle: usize, med: (f64, f64)) -> (f64, String, f64, f64) {
    let (dk, ak) = [("farb_dia", "farb_arm"), ("rarb_dia", "rarb_arm")][axle];
    let rel = lbin / if axle == 0 { med.0 } else { med.1 };
    let rf = ref_rate(m, axle);
    let target = rf * rel;
    let mut best: Option<(f64, f64, String)> = None;
    for d in gd.spec(dk)["values"].flist() {
        for a in gd.spec(ak)["options"].list() {
            let a = a.text();
            let e = (m.arb_rate(axle, d, &a) - target).abs();
            if best.as_ref().map_or(true, |b| e < b.0) {
                best = Some((e, d, a));
            }
        }
    }
    let b = best.unwrap();
    (b.1, b.2, rel, rf)
}
pub fn classic_from_spring(spring: f64, axle: usize) -> f64 {
    rnd(spring * MRK[axle].powf(2.0) / LBIN)
}
pub fn classic_from_clicks(c: f64) -> i64 {
    rnd(1.0 + c / 12.0 * 4.0).max(1.0).min(5.0) as i64
}
pub fn classic_from_bar(m: &dyn GarageMath, dia: f64, arm: &str, axle: usize, med: (f64, f64)) -> f64 {
    let rf = ref_rate(m, axle);
    let rel = m.arb_rate(axle, dia, arm) / rf;
    rnd(rel * (if axle == 0 { med.0 } else { med.1 }) / 5.0) * 5.0
}
fn arb_med(gd: &GarageData) -> (f64, f64) {
    gd.arb_median.unwrap_or((160.0, 150.0))
}
pub fn knob_camber(gd: &GarageData, deg: f64) -> f64 {
    rnd1(deg.max(gd.sf("camber", "min")).min(gd.sf("camber", "max")))
}
pub fn classic_toe_to_mm(inch: f64, axle: usize, crossply: bool) -> f64 {
    if !crossply {
        return inch * 25.4;
    }
    (CLASSIC_TOE_RAD_PER_IN * inch).tan() * TOE_DIAM_M[axle] * 1000.0
}
pub fn mm_to_classic_toe(mm: f64, axle: usize, crossply: bool) -> f64 {
    if !crossply {
        return mm / 25.4;
    }
    (mm / 1000.0 / TOE_DIAM_M[axle]).atan() / CLASSIC_TOE_RAD_PER_IN
}
pub fn knob_toe(gd: &GarageData, inch: f64, axle: usize, crossply: bool) -> (f64, bool, f64) {
    let key = ["toe_front", "toe_rear"][axle];
    let v = classic_toe_to_mm(inch, axle, crossply);
    let (got, c) = clamp_step(v, gd.sf(key, "min"), gd.sf(key, "max"), gd.sf(key, "step"), 0.0);
    (got, c, v)
}

fn table_mut(k: &mut Knobs) -> &mut BTreeMap<String, Val> {
    match k.get_mut("classic") {
        Some(Val::T(t)) => t,
        _ => unreachable!("classic table"),
    }
}
fn set_idx(k: &mut Knobs, key: &str, i: usize, v: Val) {
    let mut l = k[key].list().to_vec();
    l[i] = v;
    k.insert(key.into(), Val::L(l));
}

pub fn set_classic(gd: &GarageData, m: &dyn GarageMath, k: &mut Knobs, key: &str, i: usize, v: &Val) {
    if classic_table(k).is_none() {
        return;
    }
    let mut vals = classic_table(k).unwrap()[key].list().to_vec();
    let vf = v.f();
    match key {
        "camber" => {
            vals[i] = Val::F(vf);
            set_idx(k, "camber", i, Val::F(knob_camber(gd, vf)));
        }
        "toe" => {
            vals[i] = Val::F(vf);
            k.insert(["toe_front", "toe_rear"][i].into(), Val::F(knob_toe(gd, vf, i, true).0));
        }
        "arb" => {
            vals[i] = Val::F(vf);
            let (d, a, _, _) = knob_bar(gd, m, vf, i, arb_med(gd));
            let (dk, ak) = [("farb_dia", "farb_arm"), ("rarb_dia", "rarb_arm")][i];
            k.insert(dk.into(), Val::F(d));
            k.insert(ak.into(), Val::S(a));
        }
        "rate" => {
            vals[i] = Val::F(vf);
            set_idx(k, "spring", i, Val::F(knob_spring(gd, vf, if i < 2 { 0 } else { 1 }).0));
        }
        _ => {
            vals[i] = Val::I(rnd(vf) as i64);
            let c = knob_clicks(vals[i].f());
            set_idx(k, key, i, Val::I(c));
        }
    }
    table_mut(k).insert(key.into(), Val::L(vals));
}

pub fn sync_classic(gd: &GarageData, m: &dyn GarageMath, k: &mut Knobs, kref: &Knobs) {
    let Some(g) = classic_table(k) else { return };
    let mut g = g.clone();
    let diff = |a: &Val, b: &Val| (a.f() - b.f()).abs() > 1e-6;
    for (key, tk) in [("spring", "rate"), ("bump", "bump"), ("rebound", "rebound")] {
        let mut vals = g[tk].list().to_vec();
        for i in 0..4 {
            let (a, b) = (&k[key].list()[i], &kref[key].list()[i]);
            if diff(a, b) {
                vals[i] = match key {
                    "spring" => Val::F(classic_from_spring(a.f(), if i < 2 { 0 } else { 1 })),
                    _ => Val::I(classic_from_clicks(a.f())),
                };
            }
        }
        g.insert(tk.into(), Val::L(vals));
    }
    let mut arb = g["arb"].list().to_vec();
    for (axle, (dk, ak)) in [("farb_dia", "farb_arm"), ("rarb_dia", "rarb_arm")].iter().enumerate() {
        if diff(&k[*dk], &kref[*dk]) || k[*ak].text() != kref[*ak].text() {
            arb[axle] = Val::F(classic_from_bar(m, k[*dk].f(), &k[*ak].text(), axle, arb_med(gd)));
        }
    }
    g.insert("arb".into(), Val::L(arb));
    if g.contains_key("camber") {
        let mut cam = g["camber"].list().to_vec();
        for i in 0..4 {
            if diff(&k["camber"].list()[i], &kref["camber"].list()[i]) {
                cam[i] = Val::F(rnd3(cam[i].f() + k["camber"].list()[i].f() - kref["camber"].list()[i].f()));
            }
        }
        g.insert("camber".into(), Val::L(cam));
    }
    if g.contains_key("toe") {
        let mut toe = g["toe"].list().to_vec();
        for (axle, key) in ["toe_front", "toe_rear"].iter().enumerate() {
            if diff(&k[*key], &kref[*key]) {
                toe[axle] = Val::F(rnd3(mm_to_classic_toe(k[*key].f(), axle, true)));
            }
        }
        g.insert("toe".into(), Val::L(toe));
    }
    k.insert("classic".into(), Val::T(g));
}

fn ramp_drive_coast(ramp: &[f64], crossply: bool) -> (f64, f64) {
    if crossply && xply_ramps() { (ramp[1], ramp[0]) } else { (ramp[0], ramp[1]) }
}

pub fn translate(gd: &GarageData, m: &dyn GarageMath, c: &Decoded, base: &Knobs, crossply: bool, car: Option<&str>, raw: Option<&[u8]>) -> (Knobs, Vec<String>) {
    let mut k: Knobs = base.iter().filter(|(n, _)| n.as_str() != "classic").map(|(n, v)| (n.clone(), v.clone())).collect();
    let mut notes: Vec<String> = vec![];
    let names = ["LF", "RF", "LR", "RR"];
    let note_clamp = |notes: &mut Vec<String>, name: &str, clamped: bool, want: f64, got: f64, unit: &str| {
        if clamped {
            notes.push(format!("{name}: Classic's {}{unit} is outside the reference sim's range -> {}{unit}", fmt_g(want), fmt_g(got)));
        }
    };
    let (pmin, pmax, pstep) = (gd.sf("pressure", "min"), gd.sf("pressure", "max"), gd.sf("pressure", "step"));
    let mut pr = vec![];
    for (i, psi) in c.psi.iter().enumerate() {
        let v;
        if crossply {
            v = rnd1(psi * 6.895);
        } else {
            let (vv, cl) = clamp_step(psi * 6.895, pmin, pmax, pstep, pmin);
            note_clamp(&mut notes, &format!("pressure {}", names[i]), cl, psi * 6.895, vv, " kPa");
            v = vv;
        }
        pr.push(rnd1(v));
    }
    k.insert("pressure".into(), Val::fl(&pr));
    let mut springs = vec![];
    for (i, r) in c.rate.iter().enumerate() {
        let (v, cl, want) = knob_spring(gd, *r, if i < 2 { 0 } else { 1 });
        note_clamp(&mut notes, &format!("spring {}", names[i]), cl, rnd1(want), v, " N/mm");
        springs.push(v);
    }
    k.insert("spring".into(), Val::fl(&springs));
    k.insert("bump".into(), Val::L(c.bump.iter().map(|x| Val::I(knob_clicks(*x as f64))).collect()));
    k.insert("rebound".into(), Val::L(c.rebound.iter().map(|x| Val::I(knob_clicks(*x as f64))).collect()));
    k.insert("camber".into(), Val::fl(&c.camber.iter().map(|x| knob_camber(gd, *x)).collect::<Vec<_>>()));
    for (axle, key) in ["toe_front", "toe_rear"].iter().enumerate() {
        let (got, cl, v) = knob_toe(gd, c.toe[axle], axle, crossply);
        note_clamp(&mut notes, &key.replace('_', " "), cl, rnd1(v), got, " mm");
        k.insert(key.to_string(), Val::F(got));
    }
    let (v, cl) = clamp_step(c.bias as f64, gd.sf("brake_bias", "min"), gd.sf("brake_bias", "max"), gd.sf("brake_bias", "step"), 0.0);
    k.insert("brake_bias".into(), Val::F(v));
    note_clamp(&mut notes, "brake bias", cl, c.bias as f64, v, " %");
    let fuel = c.fuel_gal * 3.785;
    let (fv, cl) = clamp_step(fuel, gd.sf("fuel", "min"), gd.sf("fuel", "max"), gd.sf("fuel", "step"), 0.0);
    let fv = rnd1(fv);
    k.insert("fuel".into(), Val::F(fv));
    note_clamp(&mut notes, "fuel", cl, rnd1(fuel), fv, " L");
    let (dr, co) = ramp_drive_coast(&c.ramp, crossply);
    for (key, v) in [("diff_drive", dr), ("diff_coast", co)] {
        if crossply {
            k.insert(key.into(), Val::F(v));
            continue;
        }
        let (got, cl) = clamp_step(v, gd.sf(key, "min"), gd.sf(key, "max"), gd.sf(key, "step"), gd.sf(key, "min"));
        note_clamp(&mut notes, &key.replace('_', " "), cl, v, got, " deg");
        k.insert(key.into(), Val::F(got));
    }
    if crossply {
        k.insert("diff_plates".into(), Val::I(c.clutches.max(1).min(6) as i64));
    } else {
        let (v, cl) = clamp_step(c.clutches as f64, gd.sf("diff_plates", "min"), gd.sf("diff_plates", "max"), 1.0, 0.0);
        k.insert("diff_plates".into(), Val::I(v as i64));
        note_clamp(&mut notes, "clutch plates", cl, c.clutches as f64, v as i64 as f64, "");
    }
    let finals = gd.spec("final_drive")["values"].flist();
    let glists: Vec<Vec<f64>> = (1..=5).map(|n| gd.spec(&format!("gear{n}"))["values"].flist()).collect();
    let want: Vec<f64> = c.gears[..5].iter().map(|g| g * c.fin).collect();
    let mut best: Option<(f64, f64, Vec<f64>)> = None;
    for fd in &finals {
        let pick: Vec<f64> = glists.iter().zip(&want).map(|(gl, w)| {
            let mut b = (f64::INFINITY, 0.0);
            for r in gl {
                let e = (r * fd / w).ln().abs();
                if e < b.0 {
                    b = (e, *r);
                }
            }
            b.1
        }).collect();
        let mut err = 0.0;
        for (r, w) in pick.iter().zip(&want) {
            err += (r * fd / w).ln().abs();
        }
        if best.as_ref().map_or(true, |b| err < b.0) {
            best = Some((err, *fd, pick));
        }
    }
    let best = best.unwrap();
    k.insert("final_drive".into(), Val::F(best.1));
    k.insert("gears".into(), Val::fl(&best.2));
    if crossply {
        let kr = CAR_KR.iter().find(|(n, _)| Some(*n) == Some(car.unwrap_or("lotus"))).map_or(1.0, |x| x.1);
        k.insert("final_drive".into(), Val::F(c.fin / kr));
        k.insert("gears".into(), Val::fl(&c.gears[..5]));
    } else {
        let rpm_r = gd.param("rpm_r").f();
        let kmh_g: Vec<f64> = want.iter().map(|w| rpm_r * 2.0 * std::f64::consts::PI / 60.0 / w * 3.6).collect();
        let kmh_i = m.gear_speeds_kmh(&k);
        notes.push(format!("gears (top speed, classic -> the garage's nearest ratios): {} km/h",
            kmh_g.iter().zip(&kmh_i).map(|(a, b)| format!("{a:.0}->{b:.0}")).collect::<Vec<_>>().join(", ")));
    }
    if let Some(med) = gd.arb_median.filter(|m| m.0 != 0.0 && m.1 != 0.0) {
        for axle in 0..2 {
            let (dk, ak) = [("farb_dia", "farb_arm"), ("rarb_dia", "rarb_arm")][axle];
            let (d, a, rel, rf) = knob_bar(gd, m, c.arb[axle], axle, med);
            k.insert(dk.into(), Val::F(d));
            k.insert(ak.into(), Val::S(a.clone()));
            notes.push(format!("{} bar: Classic {} lb/in = {:.2}x the Classic median -> {}\" arms {} ({:.2}x the default's)",
                ["front", "rear"][axle], fmt_g(c.arb[axle]), rel, fmt_g(d), a, m.arb_rate(axle, d, &a) / rf));
        }
    }
    let mut st = f64::NAN;
    let mut sd = f64::INFINITY;
    for v in gd.spec("steering_ratio")["values"].flist() {
        if (v - c.steer).abs() < sd {
            sd = (v - c.steer).abs();
            st = v;
        }
    }
    if crossply {
        let r = rnd1(c.steer * CLASSIC_WHEEL_CAL_DEG / 180.0);
        k.insert("steering_ratio".into(), Val::F(r));
        notes.push(format!("steering: the classic setup's {}:1 is on its \u{b1}180\u{b0} virtual wheel, calibrated to \u{b1}{}\u{b0} of your wheel -> {}:1 at your wheel",
            fmt_g(c.steer), fmt_g(CLASSIC_WHEEL_CAL_DEG), fmt_g(r)));
    } else if (st - c.steer).abs() <= 0.5 {
        k.insert("steering_ratio".into(), Val::F(st));
    } else {
        notes.push(format!("steering: Classic {}:1 -- kept the base's {}:1 (the reference sim's Lotus offers 8:1 to 16:1, its steps in between not yet known)",
            fmt_g(c.steer), fmt_g(k["steering_ratio"].f())));
    }
    let target = m.solve_rh(base);
    let step = gd.sf("perch", "step");
    for _ in 0..12 {
        let rh = m.solve_rh(&k);
        let mut perch = k["perch"].flist();
        for i in 0..4 {
            let (lo, hi) = if i < 2 { (gd.sf("perch", "min_front"), gd.sf("perch", "max_front")) } else { (gd.sf("perch", "min_rear"), gd.sf("perch", "max_rear")) };
            perch[i] = (perch[i] + (rh[i] - target[i]) / 0.8).max(lo).min(hi);
        }
        k.insert("perch".into(), Val::fl(&perch));
    }
    let perch: Vec<f64> = k["perch"].flist().iter().map(|p| rnd(p / step) * step).collect();
    k.insert("perch".into(), Val::fl(&perch));
    let rh = m.solve_rh(&k);
    notes.push(format!("perches re-set to keep the base car's ride heights: {} mm (ride heights {} mm)",
        perch.iter().map(|p| format!("{p:.1}")).collect::<Vec<_>>().join("/"), rh.iter().map(|p| format!("{p:.1}")).collect::<Vec<_>>().join("/")));
    notes.push("not carried: the classic ride height and bump rubbers (measured differently)".into());
    if crossply && xply_classicunits() {
        let mut t = BTreeMap::new();
        t.insert("car".into(), Val::S(car.unwrap_or("lotus").into()));
        t.insert("arb".into(), Val::fl(&c.arb));
        t.insert("rate".into(), Val::fl(&c.rate));
        t.insert("bump".into(), Val::L(c.bump.iter().map(|x| Val::I(*x as i64)).collect()));
        t.insert("rebound".into(), Val::L(c.rebound.iter().map(|x| Val::I(*x as i64)).collect()));
        t.insert("camber".into(), Val::fl(&c.camber));
        t.insert("toe".into(), Val::fl(&c.toe));
        if let Some(raw) = raw.filter(|r| !r.is_empty()) {
            t.insert("raw".into(), Val::S(raw.iter().map(|b| format!("{b:02x}")).collect()));
        }
        k.insert("classic".into(), Val::T(t));
        notes.push("on the period-accurate tyres the car takes the classic setup's own bars and wheel rates (lb/in), camber and toe, and its damper clicks by the classic damper law; the garage knobs named above only follow them".into());
    }
    (k, notes)
}
pub const CLASSIC_TEETH: [(i64, i64); 90] = [(13, 46), (14, 46), (14, 45), (12, 35), (13, 35), (16, 42), (15, 38), (14, 34), (14, 33), (14, 32), (16, 42), (15, 38), (14, 34), (17, 41), (14, 33), (14, 32), (15, 33), (16, 31), (15, 32), (15, 31), (16, 32), (16, 30), (17, 31), (17, 30), (17, 29), (14, 34), (17, 41), (14, 33), (14, 32), (15, 33), (15, 32), (15, 31), (16, 32), (16, 31), (20, 38), (16, 30), (17, 31), (17, 30), (17, 29), (20, 34), (18, 30), (18, 29), (18, 28), (19, 29), (21, 32), (19, 28), (18, 26), (19, 27), (24, 34), (20, 28), (21, 29), (24, 33), (25, 34), (20, 27), (24, 32), (25, 33), (19, 25), (23, 30), (21, 27), (25, 32), (26, 33), (19, 24), (23, 29), (25, 31), (21, 26), (26, 32), (19, 23), (24, 29), (27, 32), (22, 26), (25, 29), (19, 22), (27, 31), (28, 32), (22, 25), (25, 28), (27, 30), (28, 31), (29, 32), (22, 24), (24, 26), (25, 27), (23, 24), (24, 24), (25, 24), (26, 24), (7, 31), (8, 31), (9, 31), (10, 31)];
const CLASSIC_RAMPS: [f64; 4] = [30.0, 45.0, 60.0, 85.0];
fn teeth_ratio(k: usize) -> f64 {
    CLASSIC_TEETH[k].1 as f64 / CLASSIC_TEETH[k].0 as f64
}
const FIELDS: [(&str, usize, char, usize); 16] = [
    ("ratios", 0x0C, 'f', 9), ("gear_idx", 0x30, 'i', 9), ("ramp", 0x54, 'f', 2), ("psi", 0x5C, 'f', 4), ("rate", 0x6C, 'f', 4),
    ("bump", 0x7C, 'i', 4), ("rebound", 0x8C, 'i', 4), ("camber", 0x9C, 'f', 4), ("rubber", 0xCC, 'f', 4), ("toe", 0xDC, 'f', 2),
    ("arb", 0xE4, 'f', 2), ("ride", 0xEC, 'f', 2), ("clutches", 0xF4, 'i', 1), ("fuel_gal", 0xF8, 'f', 1), ("steer", 0xFC, 'f', 1), ("bias", 0x100, 'i', 1),
];

#[derive(Clone, Debug, Default)]
pub struct Exported {
    pub ratios: Vec<f64>,
    pub gear_idx: Vec<i64>,
    pub ramp: Vec<f64>,
    pub psi: Vec<f64>,
    pub rate: Vec<f64>,
    pub bump: Vec<i64>,
    pub rebound: Vec<i64>,
    pub camber: Vec<f64>,
    pub toe: Vec<f64>,
    pub arb: Vec<f64>,
    pub ride: Vec<f64>,
    pub clutches: i64,
    pub fuel_gal: f64,
    pub steer: f64,
    pub bias: i64,
    pub file: Option<Vec<u8>>,
}

fn pack_f(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| (*x as f32).to_le_bytes()).collect()
}
fn pack_i(v: &[i64]) -> Vec<u8> {
    v.iter().flat_map(|x| (*x as i32).to_le_bytes()).collect()
}
pub fn encode_kj1(g: &Exported) -> Vec<u8> {
    if let Some(f) = &g.file {
        return f.clone();
    }
    let mut p = vec![];
    p.extend(pack_f(&g.ratios));
    p.extend(pack_i(&g.gear_idx));
    p.extend(pack_f(&g.ramp));
    p.extend(pack_f(&g.psi));
    p.extend(pack_f(&g.rate));
    p.extend(pack_i(&g.bump));
    p.extend(pack_i(&g.rebound));
    p.extend(pack_f(&g.camber));
    p.extend(pack_f(&[800.0; 4]));
    p.extend(pack_f(&[7.0; 4]));
    p.extend(pack_f(&[1.0; 4]));
    p.extend(pack_f(&g.toe));
    p.extend(pack_f(&g.arb));
    p.extend(pack_f(&g.ride));
    p.extend(pack_i(&[g.clutches]));
    p.extend(pack_f(&[g.fuel_gal]));
    p.extend(pack_f(&[g.steer]));
    p.extend(pack_i(&[g.bias]));
    p.push(0);
    assert_eq!(p.len(), 249);
    let mut b = b"PGTS".to_vec();
    b.extend(3i32.to_le_bytes());
    b.extend((p.len() as i32).to_le_bytes());
    b.extend(p);
    let pad = (4 - b.len() % 4) % 4;
    b.extend(std::iter::repeat(b' ').take(pad));
    b
}

fn rq(x: f64, q: f64) -> f64 {
    rnd(x / q) * q
}
fn rnd2(x: f64) -> f64 {
    format!("{x:.2}").parse().unwrap()
}

pub fn export(gd: &GarageData, m: &dyn GarageMath, k: &Knobs, session: &crate::garage::Session, crossply: bool) -> (Exported, Vec<String>) {
    let mut notes = vec![];
    let (d, ds) = (m.solve(k), m.solve(&session.knobs));
    let sd = |key: &str| session.derived[key].flist();
    let dcam: Vec<f64> = (0..4).map(|i| sd("camber")[i] + d.camber[i] - ds.camber[i]).collect();
    let drh: Vec<f64> = (0..4).map(|i| sd("rh")[i] + d.rh[i] - ds.rh[i]).collect();
    let dtoe = session.derived["toe_front"].f() + d.toe_front - ds.toe_front;
    let rpm_r = gd.param("rpm_r").f();
    let gears = k["gears"].flist();
    let fin = k["final_drive"].f();
    let want: Vec<f64> = gears.iter().map(|g| g * fin).collect();
    let mut best: Option<(f64, usize, Vec<usize>)> = None;
    for fi in 86..90usize {
        let fd = teeth_ratio(fi);
        let pick: Vec<usize> = want.iter().map(|w| {
            let mut b = (f64::INFINITY, 0usize);
            for kk in 0..86usize {
                let e = (teeth_ratio(kk) * fd / w).ln().abs();
                if e < b.0 {
                    b = (e, kk);
                }
            }
            b.1
        }).collect();
        let mut err = 0.0;
        for (kk, w) in pick.iter().zip(&want) {
            err += (teeth_ratio(*kk) * fd / w).ln().abs();
        }
        if best.as_ref().map_or(true, |b| err < b.0) {
            best = Some((err, fi, pick));
        }
    }
    let (_, fi, pick) = best.unwrap();
    let last = *pick.last().unwrap();
    let sixth = if teeth_ratio(last) <= 1.0 { last } else { 83 };
    let mut idx: Vec<i64> = vec![4, 0];
    idx.extend(pick.iter().map(|x| *x as i64));
    idx.push(sixth as i64);
    idx.push(fi as i64);
    let mut ratios = vec![-teeth_ratio(4), 0.0];
    ratios.extend(pick.iter().map(|x| teeth_ratio(*x)));
    ratios.push(teeth_ratio(sixth));
    ratios.push(teeth_ratio(fi));
    let kmh = |ov: f64| rpm_r * 2.0 * std::f64::consts::PI / 60.0 / ov * 3.6;
    notes.push(format!("gears (top speed, garage -> the classic nearest teeth): {} km/h, final {}/{}",
        pick.iter().zip(&want).map(|(kk, w)| format!("{:.0}->{:.0}", kmh(*w), kmh(teeth_ratio(*kk) * teeth_ratio(fi)))).collect::<Vec<_>>().join(", "),
        CLASSIC_TEETH[fi].1, CLASSIC_TEETH[fi].0));
    let mut ramp: Vec<f64> = vec![];
    for key in ["diff_drive", "diff_coast"] {
        let kv = k[key].f();
        let mut b = (f64::INFINITY, 0.0);
        for a in CLASSIC_RAMPS {
            if (a - kv).abs() < b.0 {
                b = ((a - kv).abs(), a);
            }
        }
        if (b.1 - kv).abs() > 0.1 {
            notes.push(format!("{}: reference {} deg -> Classic {} (Classic offers 30/45/60/85)", key.replace('_', " "), fmt_g(kv), fmt_g(b.1)));
        }
        ramp.push(b.1);
    }
    if crossply && xply_ramps() {
        ramp.reverse();
    }
    let clutches = k["diff_plates"].f().trunc().max(1.0).min(6.0) as i64;
    notes.push(format!("diff preload {} Nm: Classic has none", fmt_g(k["diff_preload"].f())));
    let psi: Vec<f64> = k["pressure"].flist().iter().map(|p| rq(p / 6.895, 0.25).max(10.0).min(30.0)).collect();
    let spring = k["spring"].flist();
    let rate: Vec<f64> = spring.iter().enumerate().map(|(i, s)| {
        let (lo, hi) = if i < 2 { (50.0, 125.0) } else { (70.0, 160.0) };
        rnd(s * MRK[if i < 2 { 0 } else { 1 }].powf(2.0) / LBIN).max(lo).min(hi)
    }).collect();
    for (i, s) in spring.iter().enumerate() {
        let want_r = s * MRK[if i < 2 { 0 } else { 1 }].powf(2.0) / LBIN;
        if (want_r - rate[i]).abs() > 1.0 {
            notes.push(format!("wheel rate {}: {:.0} lb/in is outside Classic's range -> {}", ["LF", "RF", "LR", "RR"][i], want_r, rate[i] as i64));
        }
    }
    let damp = |c: f64| classic_from_clicks(c);
    let camber: Vec<f64> = dcam.iter().map(|c| rnd2(c.max(-3.0).min(3.0))).collect();
    let toe = vec![rnd3(mm_to_classic_toe(dtoe, 0, crossply)), rnd3(mm_to_classic_toe(k["toe_rear"].f(), 1, crossply))];
    let med = gd.arb_median.unwrap_or((0.0, 0.0));
    let mut arb = vec![150.0, 150.0];
    if med.0 != 0.0 && med.1 != 0.0 {
        for axle in 0..2 {
            let (dk, ak) = [("farb_dia", "farb_arm"), ("rarb_dia", "rarb_arm")][axle];
            let rf = ref_rate(m, axle);
            let rel = m.arb_rate(axle, k[dk].f(), &k[ak].text()) / rf;
            arb[axle] = rq(rel * if axle == 0 { med.0 } else { med.1 }, 5.0).max(40.0).min(300.0);
            notes.push(format!("{} bar: {}\" arms {} = {:.2}x the default's -> Classic {} lb/in", ["front", "rear"][axle], fmt_g(k[dk].f()), k[ak].text(), rel, fmt_g(arb[axle])));
        }
    }
    let ride = vec![rnd2((drh[0] + drh[1]) / 2.0 / 25.4).max(2.5).min(5.0), rnd2((drh[2] + drh[3]) / 2.0 / 25.4).max(2.5).min(5.0)];
    notes.push(format!("static ride {}/{} in from the reference sim's ride heights (Classic measures its own way); bump rubbers 1.0 in", fmt_g(ride[0]), fmt_g(ride[1])));
    let bias = rnd(k["brake_bias"].f()) as i64;
    if (bias as f64 - k["brake_bias"].f()).abs() > 1e-6 {
        notes.push(format!("brake bias {} % -> {} (Classic: whole percent)", fmt_g(k["brake_bias"].f()), bias));
    }
    let g = Exported {
        ratios, gear_idx: idx, ramp, psi, rate, bump: k["bump"].flist().iter().map(|c| damp(*c)).collect(),
        rebound: k["rebound"].flist().iter().map(|c| damp(*c)).collect(), camber, toe, arb, ride, clutches,
        fuel_gal: rnd2(k["fuel"].f() / 3.785), steer: k["steering_ratio"].f(), bias, file: None,
    };
    if crossply && xply_classicunits() && classic_table(k).is_some() {
        return export_exact(gd, m, k, session, g, med, notes);
    }
    (g, notes)
}

fn put(out: &mut [u8], name: &str, vals: &[f64]) {
    let (_, off, ty, n) = *FIELDS.iter().find(|f| f.0 == name).unwrap();
    assert_eq!(vals.len(), n, "{name}");
    for (i, v) in vals.iter().enumerate() {
        let b = if ty == 'f' { (*v as f32).to_le_bytes() } else { (*v as i32).to_le_bytes() };
        out[off + 4 * i..off + 4 * i + 4].copy_from_slice(&b);
    }
}
fn get_f(raw: &[u8], off: usize, n: usize) -> Vec<f64> {
    (0..n).map(|i| f32::from_le_bytes(raw[off + 4 * i..off + 4 * i + 4].try_into().unwrap()) as f64).collect()
}
fn get_i(raw: &[u8], off: usize, n: usize) -> Vec<f64> {
    (0..n).map(|i| i32::from_le_bytes(raw[off + 4 * i..off + 4 * i + 4].try_into().unwrap()) as f64).collect()
}

fn export_exact(gd: &GarageData, m: &dyn GarageMath, k: &Knobs, session: &crate::garage::Session, mut g: Exported, med: (f64, f64), legacy: Vec<String>) -> (Exported, Vec<String>) {
    let tbl = classic_table(k).unwrap();
    g.arb = tbl["arb"].flist();
    g.rate = tbl["rate"].flist();
    g.bump = tbl["bump"].flist().iter().map(|x| *x as i64).collect();
    g.rebound = tbl["rebound"].flist().iter().map(|x| *x as i64).collect();
    let mut own: Vec<&str> = vec!["arb", "rate", "bump", "rebound"];
    for key in ["camber", "toe"] {
        if tbl.contains_key(key) {
            own.push(key);
        }
    }
    if tbl.contains_key("camber") { g.camber = tbl["camber"].flist(); }
    if tbl.contains_key("toe") { g.toe = tbl["toe"].flist(); }
    let keep = format!("bars, wheel rates, damper clicks{} are the classic setup's own (as edited)", if own.len() == 6 { ", camber and toe" } else { "" });
    let raw_hex = tbl.get("raw").map(|r| r.text()).unwrap_or_default();
    if raw_hex.is_empty() {
        let mut n: Vec<String> = legacy.into_iter().filter(|n| !(n.starts_with("front bar") || n.starts_with("rear bar") || n.starts_with("wheel rate"))).collect();
        n.push(keep);
        return (g, n);
    }
    let raw: Vec<u8> = (0..raw_hex.len() / 2).map(|i| u8::from_str_radix(&raw_hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let src = decode_kj1(&raw).unwrap();
    let car = tbl.get("car").map(|c| c.text()).filter(|c| !c.is_empty()).unwrap_or_else(|| "lotus".into());
    let (kt, _) = translate(gd, m, &src, &session.knobs, true, Some(&car), None);
    let eq = |a: &Val, b: &Val| if a.is_str() || b.is_str() { a.text() == b.text() } else { (a.f() - b.f()).abs() < 1e-6 };
    let mut notes = vec![keep];
    let mut out = raw.clone();
    for name in &own {
        let vals: Vec<f64> = match *name {
            "arb" => g.arb.clone(),
            "rate" => g.rate.clone(),
            "bump" => g.bump.iter().map(|x| *x as f64).collect(),
            "rebound" => g.rebound.iter().map(|x| *x as f64).collect(),
            "camber" => g.camber.clone(),
            _ => g.toe.clone(),
        };
        put(&mut out, name, &vals);
    }
    let mut changed: Vec<String> = vec![];
    let mut psi = get_f(&raw, 0x5C, 4);
    let mut cam = get_f(&raw, 0x9C, 4);
    for i in 0..4 {
        if !eq(&k["pressure"].list()[i], &kt["pressure"].list()[i]) {
            psi[i] = rnd2(k["pressure"].list()[i].f() / 6.895);
            changed.push("pressure".into());
        }
        if !own.contains(&"camber") && !eq(&k["camber"].list()[i], &kt["camber"].list()[i]) {
            cam[i] = rnd2(cam[i] + k["camber"].list()[i].f() - kt["camber"].list()[i].f());
            changed.push("camber".into());
        }
    }
    put(&mut out, "psi", &psi);
    if !own.contains(&"camber") {
        put(&mut out, "camber", &cam);
    }
    let mut toe = get_f(&raw, 0xDC, 2);
    for (axle, key) in ["toe_front", "toe_rear"].iter().enumerate() {
        if !own.contains(&"toe") && !eq(&k[*key], &kt[*key]) {
            toe[axle] = rnd3(mm_to_classic_toe(k[*key].f(), axle, true));
            changed.push(key.to_string());
        }
    }
    if !own.contains(&"toe") {
        put(&mut out, "toe", &toe);
    }
    if !(eq(&k["diff_drive"], &kt["diff_drive"]) && eq(&k["diff_coast"], &kt["diff_coast"])) {
        let (dr, co) = (k["diff_drive"].f(), k["diff_coast"].f());
        let ramp = if xply_ramps() { [co, dr] } else { [dr, co] };
        changed.push("diff ramps".into());
        put(&mut out, "ramp", &ramp);
    }
    if !eq(&k["diff_plates"], &kt["diff_plates"]) {
        put(&mut out, "clutches", &[k["diff_plates"].f().trunc()]);
        changed.push("clutches".into());
    }
    if !eq(&k["fuel"], &kt["fuel"]) {
        put(&mut out, "fuel_gal", &[rnd2(k["fuel"].f() / 3.785)]);
        changed.push("fuel".into());
    }
    if !eq(&k["steering_ratio"], &kt["steering_ratio"]) {
        put(&mut out, "steer", &[rnd1(k["steering_ratio"].f() * 180.0 / CLASSIC_WHEEL_CAL_DEG)]);
        changed.push("steering".into());
    }
    if !eq(&k["brake_bias"], &kt["brake_bias"]) {
        put(&mut out, "bias", &[rnd(k["brake_bias"].f())]);
        changed.push("brake bias".into());
    }
    let kg = k["gears"].list();
    let ktg = kt["gears"].list();
    if !(eq(&k["final_drive"], &kt["final_drive"]) && kg.iter().zip(ktg).all(|(a, b)| eq(a, b))) {
        let mut ratios = get_f(&raw, 0x0C, 9);
        let mut idx = get_i(&raw, 0x30, 9);
        let near = |r: f64, lo: usize, hi: usize| {
            let mut b = (f64::INFINITY, lo);
            for kk in lo..hi {
                let e = (teeth_ratio(kk) / r).ln().abs();
                if e < b.0 {
                    b = (e, kk);
                }
            }
            b.1
        };
        for (n, r) in kg.iter().take(5).enumerate() {
            if !eq(r, &ktg[n]) {
                ratios[2 + n] = r.f();
                idx[2 + n] = near(r.f(), 0, 86) as f64;
            }
        }
        if !eq(&k["final_drive"], &kt["final_drive"]) {
            ratios[8] = k["final_drive"].f() * CAR_KR.iter().find(|x| x.0 == car).map_or(1.0, |x| x.1);
            idx[8] = near(ratios[8], 86, 90) as f64;
        }
        put(&mut out, "ratios", &ratios);
        put(&mut out, "gear_idx", &idx);
        changed.push("gearing".into());
    }
    for name in &own {
        let (gv, sv): (Vec<f64>, Vec<f64>) = match *name {
            "arb" => (g.arb.clone(), src.arb.clone()),
            "rate" => (g.rate.clone(), src.rate.clone()),
            "bump" => (g.bump.iter().map(|x| *x as f64).collect(), src.bump.iter().map(|x| *x as f64).collect()),
            "rebound" => (g.rebound.iter().map(|x| *x as f64).collect(), src.rebound.iter().map(|x| *x as f64).collect()),
            "camber" => (g.camber.clone(), src.camber.clone()),
            _ => (g.toe.clone(), src.toe.clone()),
        };
        if gv != sv {
            changed.push(match *name { "arb" => "bars", "rate" => "wheel rates", o => o }.to_string());
        }
    }
    let mut seen = std::collections::HashSet::new();
    changed.retain(|c| seen.insert(c.clone()));
    notes.push(if changed.is_empty() { "unchanged: the classic setup it came from, byte for byte".to_string() } else { format!("changed from the classic setup it came from: {}", changed.join(", ")) });
    notes.push("ride heights and bump rubbers: the classic setup's own (the garage does not set them)".into());
    g.file = Some(out);
    (g, notes)
}
