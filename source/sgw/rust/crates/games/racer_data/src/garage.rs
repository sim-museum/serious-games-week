// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jfmt::{f64_string, is_space, strip, tryparse_f64};
use crate::setup_text::{PVal, Params};
use racer_phys::jmath::basic::{max, pow2};
use racer_phys::jmath::expo::powi;

pub const G: f64 = 9.80665;
pub const GARAGE_TOML_TEXT: &str = include_str!("../data/garage_lotus49.toml");

#[derive(Clone, Debug)]
pub struct GarageParams {
    pub l: [f64; 2],
    pub mr: [f64; 2],
    pub mrq: [f64; 2],
    pub mrk: [f64; 2],
    pub bar_shown: f64,
    pub rh_mix: [f64; 2],
    pub s0: [f64; 2],
    pub r0: [f64; 2],
    pub unsprung: [f64; 2],
    pub kt: [f64; 2],
    pub kt_p: f64,
    pub rp: [f64; 2],
    pub karb: [f64; 2],
    pub arm_beta: [f64; 2],
    pub kbump: [f64; 2],
    pub bump_gap: [f64; 2],
    pub trackratio: f64,
    pub track_f: f64,
    pub scrub: [f64; 2],
    pub cam_patch: f64,
    pub cam_ref: [f64; 2],
    pub cam_jack: f64,
    pub cam_jack2: f64,
    pub w0: f64,
    pub front0: f64,
    pub fuel_kgl: f64,
    pub fuel_front: f64,
    pub cam_gain: [f64; 2],
    pub cam_roll: [f64; 2],
    pub toe_gain: f64,
    pub rpm_r: f64,
}

impl Default for GarageParams {
    fn default() -> Self {
        GarageParams {
            l: [149.6, 120.0], mr: [0.83, 0.80], mrq: [0.0, 0.0], mrk: [0.83, 0.80], bar_shown: 1.0, rh_mix: [0.0, 0.0],
            s0: [61.7, 58.7], r0: [90.0, 110.0], unsprung: [190.0, 260.0], kt: [300.0, 300.0], kt_p: 0.0, rp: [0.0, 0.0],
            karb: [10.0, 10.0], arm_beta: [0.08, 0.08], kbump: [200.0, 200.0], bump_gap: [5.0, 5.0], trackratio: 1.0,
            track_f: 1530.0, scrub: [0.0, 0.0], cam_patch: 0.0, cam_ref: [-0.4, -0.5], cam_jack: 0.0, cam_jack2: 0.0,
            w0: 5936.0 - 43.2 * 0.75 * G, front0: 0.448, fuel_kgl: 0.75, fuel_front: 0.66, cam_gain: [0.027, 0.02],
            cam_roll: [0.0, 0.0], toe_gain: 0.016, rpm_r: 3145.2,
        }
    }
}

fn tnum(v: &toml::Value) -> Result<f64, String> {
    match v {
        toml::Value::Float(f) => Ok(*f),
        toml::Value::Integer(i) => Ok(*i as f64),
        toml::Value::Boolean(b) => Ok(*b as i64 as f64),
        _ => Err("garage: not a number".into()),
    }
}
fn tarr(v: &toml::Value, n: usize) -> Result<Vec<f64>, String> {
    match v {
        toml::Value::Array(a) if a.len() == n => a.iter().map(tnum).collect(),
        _ => Err("garage: wrong array".into()),
    }
}

fn toml_key(f: &str) -> &str {
    match f { "l" => "L", "mr" => "MR", "mrq" => "MRq", "mrk" => "MRk", "r0" => "R0", "w0" => "W0", "fuel_kgl" => "fuel_kgL", o => o }
}

impl GarageParams {
    pub fn from_toml_str(text: &str) -> Result<GarageParams, String> {
        let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let d = doc.get("params").and_then(|v| v.as_table()).ok_or("garage: no [params]")?;
        let mut p = GarageParams::default();
        macro_rules! s { ($($f:ident),*) => { $( if let Some(v) = d.get(toml_key(stringify!($f))) { p.$f = tnum(v)?; } )* } }
        macro_rules! a { ($($f:ident),*) => { $( if let Some(v) = d.get(toml_key(stringify!($f))) { let t = tarr(v, 2)?; p.$f = [t[0], t[1]]; } )* } }
        a!(l, mr, mrq, mrk);
        s!(bar_shown);
        a!(rh_mix, s0, r0, unsprung, kt);
        s!(kt_p);
        a!(rp, karb, arm_beta, kbump, bump_gap);
        s!(trackratio, track_f);
        a!(scrub);
        s!(cam_patch);
        a!(cam_ref);
        s!(cam_jack, cam_jack2, w0, front0, fuel_kgl, fuel_front);
        a!(cam_gain, cam_roll);
        s!(toe_gain, rpm_r);
        Ok(p)
    }
    pub fn shipped() -> GarageParams {
        GarageParams::from_toml_str(GARAGE_TOML_TEXT).expect("garage_lotus49.toml")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Knobs {
    pub perch: [f64; 4],
    pub spring: [f64; 4],
    pub packer: [f64; 4],
    pub camber: [f64; 4],
    pub pressure: [f64; 4],
    pub bump: [i64; 4],
    pub rebound: [i64; 4],
    pub toe_front: f64,
    pub toe_rear: f64,
    pub farb_dia: f64,
    pub farb_arm: String,
    pub rarb_dia: f64,
    pub rarb_arm: String,
    pub fuel: f64,
    pub brake_bias: f64,
    pub steering_ratio: f64,
    pub final_drive: f64,
    pub gears: Vec<f64>,
    pub diff_plates: i64,
    pub diff_preload: f64,
    pub diff_drive: f64,
    pub diff_coast: f64,
}

impl Default for Knobs {
    fn default() -> Self {
        Knobs {
            perch: [165.1, 165.1, 103.6, 103.6], spring: [30.0, 30.0, 48.0, 48.0], packer: [0.0; 4],
            camber: [-0.4, -0.4, -0.5, -0.5], pressure: [152.0; 4], bump: [4; 4], rebound: [8, 8, 7, 7],
            toe_front: -1.0, toe_rear: 1.0, farb_dia: 0.375, farb_arm: "2".into(), rarb_dia: 0.6875, rarb_arm: "5".into(),
            fuel: 43.2, brake_bias: 53.5, steering_ratio: 10.0, final_drive: 4.22, gears: vec![2.23, 1.72, 1.32, 1.04, 0.846],
            diff_plates: 4, diff_preload: 41.0, diff_drive: 75.0, diff_coast: 60.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Derived {
    pub cw: [f64; 4],
    pub rh: [f64; 4],
    pub shock: [f64; 4],
    pub shock_max: [f64; 4],
    pub camber: [f64; 4],
    pub cross: f64,
    pub toe_front: f64,
    pub z: [f64; 4],
    pub roll_deg: f64,
    pub ok: bool,
}

pub fn armhole(a: &str) -> Result<i64, String> {
    let s = strip(a).to_lowercase();
    if s == "soft" {
        Ok(1)
    } else if s == "firm" {
        Ok(7)
    } else {
        strip(&s).parse::<i64>().map_err(|_| format!("ArgumentError: invalid base 10 digit in \"{s}\""))
    }
}
const ARB_REF: [(f64, i64); 2] = [(0.375, 2), (0.6875, 5)];

pub fn arb_rate(p: &GarageParams, axle: usize, dia: f64, arm: &str) -> Result<f64, String> {
    if dia <= 0.0 {
        return Ok(0.0);
    }
    let (dref, href) = ARB_REF[axle];
    let h = armhole(arm)?;
    Ok(p.karb[axle] * powi(dia / dref, 4) * pow2(max(0.05, 1.0 + p.arm_beta[axle] * ((h - href) as f64))))
}

fn axle(i: usize) -> usize {
    if i < 2 { 0 } else { 1 }
}
fn side(i: usize) -> f64 {
    if i % 2 == 0 { 1.0 } else { -1.0 }
}
fn other(i: usize) -> usize {
    if i % 2 == 0 { i + 1 } else { i - 1 }
}

struct CornerForce {
    w: f64,
    s: f64,
    smax: f64,
}
fn corner_force(p: &GarageParams, k: &Knobs, i: usize, z: f64) -> CornerForce {
    let a = axle(i);
    let s = p.s0[a] + p.mr[a] * z + 0.5 * p.mrq[a] * pow2(p.mr[a] * z);
    let mr = p.mr[a] + p.mrq[a] * pow2(p.mr[a]) * z;
    let x = (p.s0[a] - k.perch[i] + p.l[a]) + p.mrk[a] * z;
    let fs = k.spring[i] * max(x, 0.0);
    let smax = (if a == 0 { 104.6 } else { 113.0 }) - k.packer[i];
    let e = s - (smax - p.bump_gap[a]);
    let fb = if e > 0.0 { p.kbump[a] * pow2(e) / (2.0 * p.bump_gap[a]) } else { 0.0 };
    CornerForce { w: p.unsprung[a] + p.mrk[a] * fs + mr * fb, s, smax }
}
fn tyre_rate(p: &GarageParams, a: usize, pr: f64) -> f64 {
    p.kt[a] * (1.0 + p.kt_p * (pr - 152.0))
}

pub fn lu_solve(mut a: [f64; 49], mut b: [f64; 7]) -> Result<[f64; 7], ()> {
    const N: usize = 7;
    let mut piv = [0usize; N];
    for k in 0..N {
        let mut p = k;
        let mut m = a[k + N * k].abs();
        for i in k + 1..N {
            if a[i + N * k].abs() > m {
                m = a[i + N * k].abs();
                p = i;
            }
        }
        if a[p + N * k] == 0.0 {
            return Err(());
        }
        piv[k] = p;
        if p != k {
            for j in 0..N {
                a.swap(k + N * j, p + N * j);
            }
        }
        let r = 1.0 / a[k + N * k];
        for i in k + 1..N {
            a[i + N * k] *= r;
        }
        for j in k + 1..N {
            for i in k + 1..N {
                a[i + N * j] -= a[i + N * k] * a[k + N * j];
            }
        }
    }
    for k in 0..N {
        if piv[k] != k {
            b.swap(k, piv[k]);
        }
    }
    for k in 0..N {
        for i in k + 1..N {
            b[i] -= a[i + N * k] * b[k];
        }
    }
    for k in (0..N).rev() {
        b[k] /= a[k + N * k];
        for i in 0..k {
            b[i] -= a[i + N * k] * b[k];
        }
    }
    Ok(b)
}

pub fn solve_static(k: &Knobs, p: &GarageParams, warp: f64) -> Result<Derived, String> {
    let wt = p.w0 + k.fuel * p.fuel_kgl * G;
    let wf = p.w0 * p.front0 + k.fuel * p.fuel_kgl * G * p.fuel_front;
    let wr = wt - wf;
    let kbar = [arb_rate(p, 0, k.farb_dia, &k.farb_arm)?, arb_rate(p, 1, k.rarb_dia, &k.rarb_arm)?];
    let tr = [1.0, p.trackratio];
    let gnd = [warp / 2.0, -warp / 2.0, -warp / 2.0, warp / 2.0];
    let pi = std::f64::consts::PI;
    let resid = |v: &[f64; 7]| -> [f64; 7] {
        let (hf, hr, ro) = (v[0], v[1], v[2]);
        let z = [v[3], v[4], v[5], v[6]];
        let mut r = [0.0f64; 7];
        let mut w = [0.0f64; 4];
        for i in 0..4 {
            let a = axle(i);
            let f = corner_force(p, k, i, z[i]).w;
            w[i] = f + kbar[a] * (z[i] - z[other(i)]);
        }
        for i in 0..4 {
            let a = axle(i);
            let rh = (if a == 0 { hf } else { hr }) + side(i) * ro * tr[a] / 2.0 - gnd[i];
            let dg = k.camber[i] - p.cam_ref[a];
            r[i] = rh - (p.r0[a] + p.rp[a] * (k.pressure[i] - 152.0) + p.cam_jack * dg + p.cam_jack2 * pow2(dg) - z[i]
                - w[i] / tyre_rate(p, a, k.pressure[i]));
        }
        r[4] = (w[0] + w[1]) - wf;
        r[5] = (w[2] + w[3]) - wr;
        let rdeg = ro / 1500.0 * 180.0 / pi;
        let mut cam = [0.0f64; 4];
        for i in 0..4 {
            cam[i] = k.camber[i] - p.cam_gain[axle(i)] * z[i] + side(i) * p.cam_roll[axle(i)] * rdeg;
        }
        let term = |i: usize| {
            w[i] * side(i) * (p.track_f * tr[axle(i)] / 2.0 + p.scrub[axle(i)] * z[i] + p.cam_patch * (cam[i] - p.cam_ref[axle(i)]))
        };
        r[6] = term(0) + term(1) + term(2) + term(3);
        r
    };
    let mut v = [p.r0[0] - 20.0, p.r0[1] - 20.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let mut ok = false;
    for _ in 0..60 {
        let r = resid(&v);
        let mut jac = [0.0f64; 49];
        let h = 1e-6;
        for j in 0..7 {
            let mut vp = v;
            vp[j] += h;
            let rp = resid(&vp);
            for i in 0..7 {
                jac[i + 7 * j] = (rp[i] - r[i]) / h;
            }
        }
        let dv = match lu_solve(jac, r) {
            Ok(d) => d,
            Err(()) => [f64::NAN; 7],
        };
        if !dv.iter().all(|x| x.is_finite()) {
            break;
        }
        for i in 0..7 {
            v[i] -= dv[i];
        }
        if dv.iter().fold(0.0f64, |m, x| max(m, x.abs())) < 1e-9 {
            ok = true;
            break;
        }
    }
    let (hf, hr, ro) = (v[0], v[1], v[2]);
    let z = [v[3], v[4], v[5], v[6]];
    let cf: Vec<CornerForce> = (0..4).map(|i| corner_force(p, k, i, z[i])).collect();
    let mut w = [0.0f64; 4];
    for i in 0..4 {
        w[i] = cf[i].w + kbar[axle(i)] * (z[i] - z[other(i)]);
    }
    let hfm = (1.0 - p.rh_mix[0]) * hf + p.rh_mix[0] * hr;
    let hrm = (1.0 - p.rh_mix[1]) * hr + p.rh_mix[1] * hf;
    let mut rh = [0.0f64; 4];
    for i in 0..4 {
        rh[i] = (if axle(i) == 0 { hfm } else { hrm }) + side(i) * ro * (if axle(i) == 0 { 1.0 } else { p.trackratio }) / 2.0 - gnd[i];
    }
    let rolldeg = ro / 1500.0 * 180.0 / pi;
    let mut cam = [0.0f64; 4];
    for i in 0..4 {
        cam[i] = k.camber[i] - p.cam_gain[axle(i)] * z[i] + side(i) * p.cam_roll[axle(i)] * rolldeg;
    }
    let toe = k.toe_front + p.toe_gain * (z[0] + z[1]);
    let mut ws = [0.0f64; 4];
    for i in 0..4 {
        ws[i] = w[i] - (1.0 - p.bar_shown) * kbar[axle(i)] * (z[i] - z[other(i)]);
    }
    let sum = ((ws[0] + ws[1]) + ws[2]) + ws[3];
    Ok(Derived {
        cw: ws,
        rh,
        shock: [cf[0].s, cf[1].s, cf[2].s, cf[3].s],
        shock_max: [cf[0].smax, cf[1].smax, cf[2].smax, cf[3].smax],
        camber: cam,
        cross: 100.0 * (ws[1] + ws[2]) / sum,
        toe_front: toe,
        z,
        roll_deg: rolldeg,
        ok,
    })
}

pub fn gear_speeds_kmh(k: &Knobs, p: &GarageParams) -> Vec<f64> {
    k.gears.iter().map(|g| p.rpm_r * (2.0 * std::f64::consts::PI) / 60.0 / (g * k.final_drive) * 3.6).collect()
}

fn get<'a>(pp: &'a Params, f: &str) -> Result<&'a PVal, String> {
    pp.iter().find(|p| p.0 == f).map(|p| &p.1).ok_or_else(|| format!("garage: no field {f}"))
}
fn num(pp: &Params, f: &str) -> Result<f64, String> {
    match get(pp, f)? {
        PVal::Num(x) => Ok(*x),
        _ => Err("garage: wrong type".into()),
    }
}
fn corner(pp: &Params, f: &str) -> Result<[f64; 4], String> {
    match get(pp, f)? {
        PVal::Corner(c) => Ok(*c),
        _ => Err("garage: wrong type".into()),
    }
}
fn strv(pp: &Params, f: &str) -> Result<String, String> {
    match get(pp, f)? {
        PVal::Str(s) => Ok(s.clone()),
        _ => Err("garage: wrong type".into()),
    }
}
fn to_int(x: f64) -> Result<i64, String> {
    if x.is_finite() && x == x.trunc() && x.abs() < 9.2e18 { Ok(x as i64) } else { Err("InexactError".into()) }
}
fn round_int(x: f64) -> Result<i64, String> {
    if !x.is_finite() {
        return Err("InexactError".into());
    }
    to_int(x.round_ties_even())
}

fn bar_dia(s: &str) -> Result<f64, String> {
    if s.contains("isc") {
        return Ok(0.0);
    }
    let b = s.as_bytes();
    for i in 0..b.len() {
        let mut k = i;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        let end = if k < b.len() && b[k] == b'.' && k + 1 < b.len() && b[k + 1].is_ascii_digit() {
            let mut e = k + 1;
            while e < b.len() && b[e].is_ascii_digit() {
                e += 1;
            }
            Some(e)
        } else if k > i {
            Some(k)
        } else {
            None
        };
        if let Some(e) = end {
            return tryparse_f64(&s[i..e]).ok_or_else(|| "ArgumentError: parse".to_string());
        }
    }
    Ok(0.0)
}
fn last_word(s: &str) -> Result<String, String> {
    s.split(is_space).filter(|w| !w.is_empty()).last().map(|w| w.to_string()).ok_or_else(|| "BoundsError".to_string())
}

pub fn knobs_from_setup(sp: &Params) -> Result<Knobs, String> {
    let gears = match get(sp, "gear_ratios")? {
        PVal::Gears(g) => g.clone(),
        _ => return Err("garage: wrong type".into()),
    };
    let rnd = |c: [f64; 4]| -> Result<[i64; 4], String> { Ok([round_int(c[0])?, round_int(c[1])?, round_int(c[2])?, round_int(c[3])?]) };
    Ok(Knobs {
        perch: corner(sp, "perch_mm")?,
        spring: corner(sp, "spring_rate_Npmm")?,
        packer: corner(sp, "packer_mm")?,
        camber: corner(sp, "camber_deg")?,
        pressure: corner(sp, "cold_pressure_kPa")?,
        bump: rnd(corner(sp, "bump_clicks")?)?,
        rebound: rnd(corner(sp, "rebound_clicks")?)?,
        toe_front: num(sp, "toe_front_mm")?,
        toe_rear: num(sp, "toe_rear_mm")?,
        farb_dia: bar_dia(&strv(sp, "arb_front")?)?,
        farb_arm: last_word(&strv(sp, "arb_front")?)?,
        rarb_dia: bar_dia(&strv(sp, "arb_rear")?)?,
        rarb_arm: last_word(&strv(sp, "arb_rear")?)?,
        fuel: num(sp, "fuel_L")?,
        brake_bias: num(sp, "brake_bias_pct")?,
        steering_ratio: num(sp, "steering_ratio")?,
        final_drive: num(sp, "final_drive")?,
        gears,
        diff_plates: to_int(num(sp, "diff_plates")?)?,
        diff_preload: num(sp, "diff_preload_Nm")?,
        diff_drive: num(sp, "diff_drive_ramp")?,
        diff_coast: num(sp, "diff_coast_ramp")?,
    })
}

pub fn calibrate_session(sp: &Params, p: &GarageParams) -> Result<Knobs, String> {
    let mut k = knobs_from_setup(sp)?;
    let want_c = k.camber;
    let want_t = k.toe_front;
    for _ in 0..3 {
        let d = solve_static(&k, p, 0.0)?;
        for i in 0..4 {
            k.camber[i] += want_c[i] - d.camber[i];
        }
        k.toe_front += want_t - d.toe_front;
    }
    Ok(k)
}

fn arm_str(dia: f64, arm: &str) -> String {
    format!("{} {}", if dia <= 0.0 { "Disconnected".to_string() } else { format!("{}\"", f64_string(dia)) }, arm)
}

pub fn apply_garage(sp: &Params, k: &Knobs, ks: Option<&Knobs>, p: &GarageParams) -> Result<Params, String> {
    let owned;
    let ks = match ks {
        Some(x) => x,
        None => {
            owned = calibrate_session(sp, p)?;
            &owned
        }
    };
    let d = solve_static(k, p, 0.0)?;
    let ds = solve_static(ks, p, 0.0)?;
    let cwv = corner(sp, "corner_weight_N")?;
    let rhv = corner(sp, "ride_height_mm")?;
    let shv = match get(sp, "shock_defl_mm")? {
        PVal::Shock(c) => *c,
        _ => return Err("garage: wrong type".into()),
    };
    let cav = corner(sp, "camber_deg")?;
    let mut cw = [0.0; 4];
    let mut rh = [0.0; 4];
    let mut sh = [(0.0, 0.0); 4];
    let mut ca = [0.0; 4];
    for i in 0..4 {
        cw[i] = cwv[i] + (d.cw[i] - ds.cw[i]);
        rh[i] = rhv[i] + (d.rh[i] - ds.rh[i]);
        sh[i] = (shv[i].0 + d.shock[i] - ds.shock[i], d.shock_max[i]);
        ca[i] = cav[i] + (d.camber[i] - ds.camber[i]);
    }
    let sum = ((cw[0] + cw[1]) + cw[2]) + cw[3];
    let toe_front = num(sp, "toe_front_mm")? + (d.toe_front - ds.toe_front);
    let f4 = |a: [i64; 4]| [a[0] as f64, a[1] as f64, a[2] as f64, a[3] as f64];
    let repl: Vec<(&str, PVal)> = vec![
        ("corner_weight_N", PVal::Corner(cw)),
        ("ride_height_mm", PVal::Corner(rh)),
        ("shock_defl_mm", PVal::Shock(sh)),
        ("camber_deg", PVal::Corner(ca)),
        ("cross_weight_pct", PVal::Num(100.0 * (cw[1] + cw[2]) / sum)),
        ("spring_rate_Npmm", PVal::Corner(k.spring)),
        ("perch_mm", PVal::Corner(k.perch)),
        ("packer_mm", PVal::Corner(k.packer)),
        ("cold_pressure_kPa", PVal::Corner(k.pressure)),
        ("bump_clicks", PVal::Corner(f4(k.bump))),
        ("rebound_clicks", PVal::Corner(f4(k.rebound))),
        ("toe_front_mm", PVal::Num(toe_front)),
        ("toe_rear_mm", PVal::Num(k.toe_rear)),
        ("arb_front", PVal::Str(arm_str(k.farb_dia, &k.farb_arm))),
        ("arb_rear", PVal::Str(arm_str(k.rarb_dia, &k.rarb_arm))),
        ("fuel_L", PVal::Num(k.fuel)),
        ("brake_bias_pct", PVal::Num(k.brake_bias)),
        ("steering_ratio", PVal::Num(k.steering_ratio)),
        ("final_drive", PVal::Num(k.final_drive)),
        ("gear_ratios", PVal::Gears(k.gears.clone())),
        ("diff_plates", PVal::Num(k.diff_plates as f64)),
        ("diff_preload_Nm", PVal::Num(k.diff_preload)),
        ("diff_drive_ramp", PVal::Num(k.diff_drive)),
        ("diff_coast_ramp", PVal::Num(k.diff_coast)),
    ];
    let mut out = sp.clone();
    for (name, v) in repl {
        match out.iter_mut().find(|e| e.0 == name) {
            Some(e) => e.1 = v,
            None => out.push((name_static(name), v)),
        }
    }
    Ok(out)
}
fn name_static(n: &str) -> &'static str {
    Box::leak(n.to_string().into_boxed_str())
}

fn f1(x: f64) -> String {
    f64_string(round_digits1(x))
}
pub fn round_digits1(x: f64) -> f64 {
    let y = (x * 10.0).round_ties_even() / 10.0;
    if y.is_finite() { y } else { x }
}
fn join4(v: [String; 4], sep: &str) -> String {
    v.join(sep)
}
fn ri(x: f64) -> Result<String, String> {
    Ok(round_int(x)?.to_string())
}
pub fn describe_derived(d: &Derived) -> Result<String, String> {
    let m = |a: [f64; 4]| [f1(a[0]), f1(a[1]), f1(a[2]), f1(a[3])];
    Ok(format!(
        "cw {} N  rh {} mm  shock {} mm  camber {}  cross {}%  toeF {}",
        join4([ri(d.cw[0])?, ri(d.cw[1])?, ri(d.cw[2])?, ri(d.cw[3])?], "/"),
        join4(m(d.rh), "/"), join4(m(d.shock), "/"), join4(m(d.camber), "/"), f1(d.cross), ri(d.toe_front)?
    ))
}
pub fn describe_derived_pp(sp: &Params) -> Result<String, String> {
    let cw = corner(sp, "corner_weight_N")?;
    let rh = corner(sp, "ride_height_mm")?;
    let sr = corner(sp, "spring_rate_Npmm")?;
    let r4 = |a: [f64; 4]| -> Result<[String; 4], String> { Ok([ri(a[0])?, ri(a[1])?, ri(a[2])?, ri(a[3])?]) };
    Ok(format!(
        "cw {} N  rh {} mm  springs {} N/mm  cross {}%  fuel {} L  final {}",
        join4(r4(cw)?, "/"),
        join4([f1(rh[0]), f1(rh[1]), f1(rh[2]), f1(rh[3])], "/"),
        join4(r4(sr)?, "/"),
        f1(num(sp, "cross_weight_pct")?), f1(num(sp, "fuel_L")?), f64_string(num(sp, "final_drive")?)
    ))
}

pub fn julia_setup(k: &Knobs, key: &str) -> Result<Knobs, String> {
    let doc: toml::Table = GARAGE_TOML_TEXT.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let mut k = k.clone();
    if let Some(t) = doc.get("julia_setup").and_then(|v| v.as_table()).and_then(|t| t.get(key)).and_then(|v| v.as_table()) {
        set_knobs(&mut k, t)?;
    }
    Ok(k)
}

const KNOB_FIELDS: [&str; 22] = [
    "perch", "spring", "packer", "camber", "pressure", "bump", "rebound", "toe_front", "toe_rear", "farb_dia", "farb_arm", "rarb_dia",
    "rarb_arm", "fuel", "brake_bias", "steering_ratio", "final_drive", "gears", "diff_plates", "diff_preload", "diff_drive", "diff_coast",
];
fn tint(v: &toml::Value) -> Result<i64, String> {
    to_int(tnum(v)?)
}
fn set_knobs(k: &mut Knobs, t: &toml::Table) -> Result<(), String> {
    for f in KNOB_FIELDS {
        let Some(v) = t.get(f) else { continue };
        let a4 = |v: &toml::Value| -> Result<[f64; 4], String> { let x = tarr(v, 4)?; Ok([x[0], x[1], x[2], x[3]]) };
        let i4 = |v: &toml::Value| -> Result<[i64; 4], String> {
            let x = tarr(v, 4)?;
            Ok([to_int(x[0])?, to_int(x[1])?, to_int(x[2])?, to_int(x[3])?])
        };
        let s = |v: &toml::Value| -> Result<String, String> { v.as_str().map(|x| x.to_string()).ok_or_else(|| "MethodError: String".to_string()) };
        match f {
            "perch" => k.perch = a4(v)?,
            "spring" => k.spring = a4(v)?,
            "packer" => k.packer = a4(v)?,
            "camber" => k.camber = a4(v)?,
            "pressure" => k.pressure = a4(v)?,
            "bump" => k.bump = i4(v)?,
            "rebound" => k.rebound = i4(v)?,
            "toe_front" => k.toe_front = tnum(v)?,
            "toe_rear" => k.toe_rear = tnum(v)?,
            "farb_dia" => k.farb_dia = tnum(v)?,
            "farb_arm" => k.farb_arm = s(v)?,
            "rarb_dia" => k.rarb_dia = tnum(v)?,
            "rarb_arm" => k.rarb_arm = s(v)?,
            "fuel" => k.fuel = tnum(v)?,
            "brake_bias" => k.brake_bias = tnum(v)?,
            "steering_ratio" => k.steering_ratio = tnum(v)?,
            "final_drive" => k.final_drive = tnum(v)?,
            "gears" => k.gears = match v { toml::Value::Array(a) => a.iter().map(tnum).collect::<Result<_, _>>()?, _ => return Err("garage: gears".into()) },
            "diff_plates" => k.diff_plates = tint(v)?,
            "diff_preload" => k.diff_preload = tnum(v)?,
            "diff_drive" => k.diff_drive = tnum(v)?,
            "diff_coast" => k.diff_coast = tnum(v)?,
            _ => unreachable!(),
        }
    }
    Ok(())
}

pub fn read_garage_text(text: &str, kbase: &Knobs) -> Result<(String, Knobs), String> {
    let d: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let mut k = kbase.clone();
    if let Some(t) = d.get("knobs") {
        set_knobs(&mut k, t.as_table().ok_or("garage: knobs is not a table")?)?;
    }
    let base = match d.get("base") {
        Some(v) => v.as_str().ok_or("garage: base")?.to_string(),
        None => "default".into(),
    };
    Ok((base, k))
}
pub fn read_garage_file(path: &std::path::Path, kbase: &Knobs) -> Result<(String, Knobs), String> {
    read_garage_text(&std::fs::read_to_string(path).map_err(|e| e.to_string())?, kbase)
}

pub fn garage_text(k: &Knobs, base: &str) -> String {
    let f = |x: f64| {
        let s = f64_string(x);
        match s.as_str() { "Inf" => "inf".into(), "-Inf" => "-inf".into(), "NaN" => "nan".into(), _ => s }
    };
    let fa = |a: &[f64]| format!("[{}]", a.iter().map(|x| f(*x)).collect::<Vec<_>>().join(", "));
    let ia = |a: &[i64]| format!("[{}]", a.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "));
    let q = |s: &str| format!("{:?}", s);
    let mut o = format!("base = {}\n\n[knobs]\n", q(base));
    let mut line = |n: &str, v: String| o.push_str(&format!("{n} = {v}\n"));
    line("perch", fa(&k.perch));
    line("spring", fa(&k.spring));
    line("packer", fa(&k.packer));
    line("camber", fa(&k.camber));
    line("pressure", fa(&k.pressure));
    line("bump", ia(&k.bump));
    line("rebound", ia(&k.rebound));
    line("toe_front", f(k.toe_front));
    line("toe_rear", f(k.toe_rear));
    line("farb_dia", f(k.farb_dia));
    line("farb_arm", q(&k.farb_arm));
    line("rarb_dia", f(k.rarb_dia));
    line("rarb_arm", q(&k.rarb_arm));
    line("fuel", f(k.fuel));
    line("brake_bias", f(k.brake_bias));
    line("steering_ratio", f(k.steering_ratio));
    line("final_drive", f(k.final_drive));
    line("gears", fa(&k.gears));
    line("diff_plates", k.diff_plates.to_string());
    line("diff_preload", f(k.diff_preload));
    line("diff_drive", f(k.diff_drive));
    line("diff_coast", f(k.diff_coast));
    o
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GarageClassic {
    pub arb: Option<[f64; 2]>,
    pub rate: Option<[f64; 4]>,
    pub bump: Option<[f64; 4]>,
    pub rebound: Option<[f64; 4]>,
    pub camber: Option<[f64; 4]>,
    pub toe: Option<[f64; 2]>,
    pub ride: Option<[f64; 2]>,
    pub rubber: Option<[f64; 4]>,
}
fn tup<const N: usize>(g: &toml::Table, key: &str) -> Option<[f64; N]> {
    let toml::Value::Array(a) = g.get(key)? else { return None };
    if a.len() != N {
        return None;
    }
    let mut o = [0.0; N];
    for (i, x) in a.iter().enumerate() {
        o[i] = tnum(x).ok().filter(|v| v.is_finite())?;
    }
    Some(o)
}
pub fn read_garage_classic_text(text: &str) -> Option<GarageClassic> {
    let d: toml::Table = text.parse().ok()?;
    let g = d.get("classic")?.as_table()?;
    let mut r = GarageClassic {
        arb: tup(g, "arb"), rate: tup(g, "rate"), bump: tup(g, "bump"), rebound: tup(g, "rebound"), camber: tup(g, "camber"),
        toe: tup(g, "toe"), ride: None, rubber: None,
    };
    if let Some(toml::Value::String(raw)) = g.get("raw") {
        if raw.chars().count() >= 2 * 0x104 && raw.starts_with("50475453") {
            let b = hex_bytes(raw).unwrap_or_default();
            if b.len() >= 0x104 {
                let f32at = |o: usize| f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64;
                let rd = [f32at(0xEC), f32at(0xF0)];
                let rb = [f32at(0xCC), f32at(0xD0), f32at(0xD4), f32at(0xD8)];
                if rd.iter().all(|x| x.is_finite()) {
                    r.ride = Some([rd[0].clamp(2.5, 5.0), rd[1].clamp(2.5, 5.0)]);
                }
                if rb.iter().all(|x| x.is_finite()) && rb.iter().all(|x| (0.05..=10.0).contains(x)) {
                    r.rubber = Some(rb);
                }
            }
        }
    }
    (r != GarageClassic::default()).then_some(r)
}
fn hex_bytes(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}
