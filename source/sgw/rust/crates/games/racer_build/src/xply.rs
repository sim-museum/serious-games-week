// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::chassis::{deg2rad, RW_R};
use crate::session::SessionState;
use racer_data::value::{classic55, Value};
use racer_phys::cases::Case;
use racer_phys::jmath::expo;
use std::sync::OnceLock;

fn n(v: &Value) -> f64 { match v { Value::F64(x) => *x, Value::Int(i) => *i as f64, _ => panic!("not a number: {v:?}") } }
fn nf(v: &Value, k: &str) -> f64 { n(v.get(k).unwrap_or_else(|| panic!("no field {k}"))) }
fn pair(v: &Value, k: &str) -> [f64; 2] { let t = v.get(k).unwrap_or_else(|| panic!("no field {k}")); [n(t.at(0).unwrap()), n(t.at(1).unwrap())] }
fn knots(v: &Value) -> Vec<(f64, f64)> {
    match v { Value::Tuple(t) | Value::Array(t) => t.iter().map(|k| (n(k.at(0).unwrap()), n(k.at(1).unwrap()))).collect(), _ => panic!("knots") }
}

#[derive(Clone, Debug)]
pub struct TyreObj { pub front: bool, pub mux0: f64, pub muy0: f64, pub b: f64, pub k1: f64, pub k2: f64, pub fzca: f64, pub ck: f64, pub kg: f64, pub radius: f64, pub p_opt: f64,
    pub thermal: Option<Thermal> }

#[derive(Clone, Copy, Debug)]
pub struct Thermal { pub p_cold_dflt: f64, pub cap_surf: f64, pub cap_carc: f64, pub cond: f64, pub t_opt: f64, pub t_max: f64, pub area_tread: f64, pub area_side: f64 }

#[derive(Clone, Copy, Debug)]
pub struct Law { pub t_lo: f64, pub t_hi: f64, pub p_lo: f64, pub p_hi: f64, pub cool: f64, pub ccond: f64 }

#[derive(Clone, Debug)]
pub struct Fric { pub disp_in3: f64, pub cylinders: f64, pub stroke: f64, pub valve: f64, pub nvalve: f64, pub idle: f64, pub visc: f64 }

#[derive(Clone, Debug)]
pub struct Fig {
    pub name: String,
    pub mass: f64, pub k2: [f64; 3], pub l: f64, pub tf: f64, pub tr: f64, pub rear_frac: f64, pub h: f64,
    pub rc: [f64; 2], pub camb: [f64; 2], pub cda: f64, pub rho: f64, pub brake_cap: f64, pub brake_k: f64, pub rev_limit: f64,
    pub peak_kw: f64,
    pub aero_base: Option<[f64; 2]>,
    pub fric: Option<Fric>,
    pub gears: Vec<f64>, pub final_: f64, pub auto_down: f64, pub auto_up: f64,
    pub torque55: Vec<(f64, f64)>,
    pub tyres: [TyreObj; 4],
    pub is55: bool,
    pub law55: Option<Law>, pub muy_speed: f64,
}

pub fn lotus() -> &'static Fig {
    static L: OnceLock<Fig> = OnceLock::new();
    L.get_or_init(|| {
        let f = TyreObj { front: true, mux0: 1.5351999998092651, muy0: 1.4644999504089355, b: -8.499999967170879e-05, k1: 17.169999837875366,
            k2: -0.0014139999362304811, fzca: 6071.428787913561, ck: 1.1299999952316284, kg: 0.09090909361839294, radius: 0.31725, p_opt: 24.0, thermal: None };
        let r = TyreObj { front: false, mux0: 1.5958000421524048, muy0: 1.545300006866455, b: -8.499999967170879e-05, k1: 18.27500081062317,
            k2: -0.001505000013094393, fzca: 6071.428787913561, ck: 1.1299999952316284, kg: 0.0714285746216774, radius: 0.34263, p_opt: 26.0, thermal: None };
        Fig { name: "Lotus".into(), mass: 500.0, k2: [0.07, 0.56, 0.56], l: 2.411, tf: 1.523, tr: 1.523, rear_frac: 0.62, h: 0.329949,
            rc: [0.0888325, 0.0888325], camb: [-0.32702, -0.32702], cda: 0.5, rho: 1.29, brake_cap: 1320.0, brake_k: 1.0, rev_limit: 9400.0, peak_kw: 400.0 * 0.7457,
            aero_base: None, fric: None, gears: vec![], final_: 0.0, auto_down: 0.0, auto_up: 0.0, torque55: vec![],
            tyres: [f.clone(), f, r.clone(), r], is55: false, law55: None, muy_speed: 0.0 }
    })
}

fn tyre_obj(t: &Value, mu: &Value, legacy: &Value) -> TyreObj {
    let front = matches!(t.get("front"), Some(Value::Bool(true)));
    let (rx, ry) = if front { ("fx", "fy") } else { ("rx", "ry") };
    let (mux0, muy0) = (nf(t, "mux0") * nf(mu, rx) / nf(legacy, rx), nf(t, "muy0") * nf(mu, ry) / nf(legacy, ry));
    TyreObj { front, mux0, muy0, b: nf(t, "b"), k1: nf(t, "k1"), k2: nf(t, "k2"), fzca: nf(t, "fz_ca_cap"), ck: nf(t, "ckappa"), kg: nf(t, "kgamma"),
              radius: nf(t, "radius"), p_opt: nf(t, "p_opt"),
              thermal: Some(Thermal { p_cold_dflt: nf(t, "p_cold_dflt"), cap_surf: nf(t, "cap_surf"), cap_carc: nf(t, "cap_carc"), cond: nf(t, "cond"), t_opt: nf(t, "t_opt"), t_max: nf(t, "t_max"),
                                    area_tread: nf(t, "area_tread"), area_side: nf(t, "area_side") }) }
}

pub fn is_classic55(name: &str) -> bool { classic55_slot(name).is_some() }
fn classic55_slot(name: &str) -> Option<usize> {
    let s = name.strip_prefix("55s")?;
    let i: usize = s.parse().ok()?;
    (i < 9).then_some(i)
}

pub fn classic55_fig(name: &str) -> Option<&'static Fig> {
    static F: OnceLock<Vec<Fig>> = OnceLock::new();
    let i = classic55_slot(name)?;
    Some(&F.get_or_init(|| {
        let d = classic55();
        let (mu, lg) = (d.get("mu3_rt").expect("mu3_rt").clone(), d.get("mu3_legacy").expect("mu3_legacy").clone());
        (0..9).map(|i| {
            let c = d.get("cars").unwrap().get(&format!("s{i}")).unwrap();
            let w = d.get("wheels").unwrap().get(&format!("s{i}")).unwrap();
            let tyres = d.get("tyres").unwrap();
            let ty = |k: usize| { let nm = w.at(k).unwrap().str().unwrap(); tyre_obj(tyres.get(nm).unwrap_or_else(|| panic!("tyre {nm}")), &mu, &lg) };
            let fr = c.get("fric").unwrap();
            let g: Vec<f64> = match c.get("gears").unwrap() { Value::Tuple(t) | Value::Array(t) => t.iter().map(n).collect(), _ => panic!("gears") };
            Fig {
                name: format!("55s{i}"), mass: nf(c, "mass"), k2: { let k = c.get("k2").unwrap(); [n(k.at(0).unwrap()), n(k.at(1).unwrap()), n(k.at(2).unwrap())] },
                l: nf(c, "L"), tf: nf(c, "tf"), tr: nf(c, "tr"), rear_frac: nf(c, "rear_frac"), h: nf(c, "h"), rc: pair(c, "rc"), camb: pair(c, "camb"),
                cda: nf(c, "cda"), rho: nf(c, "rho"), brake_cap: nf(c, "brake_cap"), brake_k: nf(c, "brake_k"), rev_limit: nf(c, "rev_limit"), peak_kw: nf(c, "peak_kw"),
                aero_base: Some(pair(c, "aero_base")),
                fric: Some(Fric { disp_in3: nf(c, "disp_in3"), cylinders: nf(c, "cylinders"), stroke: nf(fr, "stroke"), valve: nf(fr, "valve"), nvalve: nf(fr, "nvalve"),
                                  idle: nf(fr, "idle"), visc: nf(fr, "visc") }),
                gears: g, final_: nf(c, "final"), auto_down: nf(c, "auto_down"), auto_up: nf(c, "auto_up"),
                torque55: knots(c.get("torque55").unwrap()),
                tyres: [ty(0), ty(1), ty(2), ty(3)], is55: true,
                law55: Some({ let g = d.get("griplaw").expect("griplaw"); let h = d.get("thermal").expect("thermal");
                    Law { t_lo: nf(g, "t_lo"), t_hi: nf(g, "t_hi"), p_lo: nf(g, "p_lo"), p_hi: nf(g, "p_hi"), cool: nf(h, "cool"), ccond: nf(h, "carc_cond") } }),
                muy_speed: n(d.get("muy_speed").expect("muy_speed")),
            }
        }).collect()
    })[i])
}

pub fn fig(name: &str) -> &'static Fig { classic55_fig(name).unwrap_or_else(lotus) }

pub const TREAD67: [f64; 2] = [0.22, 0.28];
pub const PATCH_DEFLECTION: f64 = 0.012;

pub fn patch(f: &Fig) -> [[f64; 2]; 2] {
    [0, 2].map(|i| {
        let o = &f.tyres[i]; let r = o.radius;
        let w = o.thermal.map(|t| t.area_tread / (std::f64::consts::TAU * r)).filter(|w| w.is_finite() && *w > 0.05).unwrap_or(TREAD67[i / 2]);
        let d = PATCH_DEFLECTION;
        [w, 2.0 * (2.0 * r * d - d * d).sqrt()]
    })
}

const WOT_KNOTS_S14: [(f64, f64); 15] = [(1875.0, 219.0), (2125.0, 231.0), (2375.0, 235.5), (3500.0, 235.5), (4400.0, 236.5), (4900.0, 255.0),
    (5400.0, 273.5), (5900.0, 288.5), (6400.0, 302.5), (6850.0, 311.0), (7150.0, 312.0), (7650.0, 307.5), (8100.0, 300.5), (8650.0, 284.5), (8900.0, 278.5)];

pub fn wot_torque(rpm: f64) -> f64 {
    let k = &WOT_KNOTS_S14;
    let mut t = k[0].1 + 0.0 * rpm;
    let mut s0 = 0.0;
    for i in 0..k.len() - 1 {
        let s = (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0);
        t += (s - s0) * f64::max(0.0, rpm - k[i].0);
        s0 = s;
    }
    t
}

pub fn xply_torque(k: &[(f64, f64)], rpm: f64) -> f64 {
    if rpm <= k[0].0 { return k[0].1; }
    for i in 0..k.len() - 1 {
        if k[i + 1].0 >= rpm { return k[i].1 + (k[i + 1].1 - k[i].1) * (rpm - k[i].0) / (k[i + 1].0 - k[i].0); }
    }
    k[k.len() - 1].1
}

pub fn jl_sum(v: &[f64]) -> f64 {
    const VF: usize = 4;
    const IC: usize = 4;
    if v.len() < 2 { return v.first().copied().unwrap_or(0.0); }
    let s = v[0] + v[1];
    let rest = &v[2..];
    let w = VF * IC;
    let nvec = rest.len() / w;
    let mut acc = [[0.0f64; VF]; IC];
    acc[0][0] = s;
    for it in 0..nvec { for j in 0..IC { for l in 0..VF { acc[j][l] += rest[it * w + j * VF + l]; } } }
    let done = nvec * w;
    if nvec == 0 {
        return rest.iter().fold(s, |a, x| a + x);
    }
    let mut t = acc[0];
    for j in 1..IC { for l in 0..VF { t[l] += acc[j][l]; } }
    let h = [t[0] + t[2], t[1] + t[3]];
    let mut r = h[0] + h[1];
    for x in &rest[done..] { r += *x; }
    r
}

pub fn car_kp55(x: &Fig, kr: f64) -> f64 {
    let stop = f64::min(x.rev_limit, 9500.0 * kr);
    let cnt = ((stop - 4000.0) / 250.0).floor() as usize + 1;
    let rs: Vec<f64> = (0..cnt).map(|i| 4000.0 + 250.0 * i as f64).collect();
    let tj: Vec<f64> = rs.iter().map(|r| wot_torque(r / kr) / kr).collect();
    let tg: Vec<f64> = rs.iter().map(|r| xply_torque(&x.torque55, *r)).collect();
    let num: Vec<f64> = tg.iter().zip(&tj).map(|(a, b)| a * b).collect();
    let den: Vec<f64> = tj.iter().map(|a| a * a).collect();
    jl_sum(&num) / jl_sum(&den)
}

pub fn kr(x: &Fig) -> f64 { if x.is55 { x.rev_limit / 9400.0 } else { 1.0 } }

pub fn fric_coef(f: &Fric) -> (f64, f64, f64) {
    let r = (f.disp_in3 / (f.cylinders * 61162.9921875)) / (f.valve * f.valve * 0.785398006 * f.nvalve * 0.00064516);
    let s = f.stroke / 6.0;
    let vk = f.disp_in3 * 0.008987794630229473;
    (12.963999748 * vk, 0.0030476 * s * vk, (6.5476e-7 * (s * s) + (1.1 + 60.0 * (r * r)) * 1e-9 * 105.932876587) * vk)
}

#[derive(Clone, Debug)]
pub struct Kw {
    pub a: f64, pub b: f64, pub m: f64, pub front_frac: f64,
    pub izz: f64, pub ixx: f64, pub iyy: f64, pub cda: f64, pub lift: (f64, f64),
    pub tbrake_max: f64, pub bias: f64, pub rc: (f64, f64), pub hrc: (f64, f64),
}

pub fn kw(x: &Fig, mass: f64) -> Kw {
    let (a, b) = (x.rear_frac * x.l, (1.0 - x.rear_frac) * x.l);
    let mm = x.mass + 77.0;
    let mu = 20.0;
    let hf = x.tf / 2.0; let hr = x.tr / 2.0;
    let rf2 = a * a + hf * hf; let rr2 = b * b + hr * hr;
    let lift = match x.aero_base { Some(ab) => (2.0 * ab[0] * x.rho / 1.225, 2.0 * ab[1] * x.rho / 1.225), None => (0.0, 0.0) };
    let t2c = 2.0 * x.brake_cap * x.brake_k;
    let (krf, krr) = (0.30 / x.tyres[0].radius, RW_R / x.tyres[2].radius);
    let (tf, tr) = (t2c * krf * 0.535, t2c * krr * 0.465);
    Kw { a, b, m: mass + (x.mass - 501.0), front_frac: 1.0 - x.rear_frac,
         izz: x.k2[2] * mm + 2.0 * mu * (rf2 + rr2), ixx: x.k2[0] * mm + 2.0 * mu * (hf * hf + hr * hr), iyy: x.k2[1] * mm + 2.0 * mu * (a * a + b * b),
         cda: x.cda * x.rho / 1.225, lift, tbrake_max: tf + tr, bias: tf / (tf + tr),
         rc: (1.0 + x.camb[0] * x.tf / 2.0, 1.0 + x.camb[1] * x.tr / 2.0), hrc: (x.rc[0], x.rc[1]) }
}

pub fn msprung(st: &SessionState, x: &Fig, car_mass: f64, i: usize) -> f64 {
    let ff = 1.0 - x.rear_frac;
    let front = i < 2;
    let w = st.corner_w;
    let (wf, wr) = (w[0] + w[1], w[2] + w[3]);
    w[i] / (if front { wf } else { wr }) * (if front { ff } else { 1.0 - ff }) * car_mass - 20.0
}

const XPLY_ARB_NPM: f64 = 175.0;
const ARB_MEDIAN: (f64, f64) = (160.0, 150.0);
const ARB_DREF: (f64, f64) = (0.375, 0.6875);
const ARB_HREF: (f64, f64) = (2.0, 5.0);
const ARB_BETA: (f64, f64) = (0.0791486, 0.0907786);

pub fn bar_lbin(s: &str, axle: usize) -> f64 {
    if s.to_lowercase().contains("disc") { return 0.0; }
    let d = crate::chassis::firstnum(s);
    let h = crate::chassis::xply_armhole(s);
    if !(d.is_finite() && h >= 1) { return f64::NAN; }
    let (med, dref, href, beta) = if axle == 0 { (ARB_MEDIAN.0, ARB_DREF.0, ARB_HREF.0, ARB_BETA.0) } else { (ARB_MEDIAN.1, ARB_DREF.1, ARB_HREF.1, ARB_BETA.1) };
    let f = f64::max(0.05, 1.0 + beta * (h as f64 - href));
    med * expo::powi(d / dref, 4) * expo::powi(f, 2)
}
pub fn bar_rate(lbin: f64) -> f64 { XPLY_ARB_NPM * lbin }

pub fn damper_scale(nclicks: f64) -> f64 { (20.0 * nclicks.clamp(1.0, 5.0) + 37.5) * 0.004 }

pub fn damper(bump_knob: f64, rebound_knob: f64) -> (f64, f64, f64) {
    const CINF: f64 = 6000.0;
    let bump = 0.35 * 0.7;
    let reb = 0.7 * 0.7;
    let (nb, nr) = (1.0 + bump_knob / 3.0, 1.0 + rebound_knob / 3.0);
    let cb = CINF * bump * damper_scale(nb);
    let cr = CINF * reb * damper_scale(nr);
    (0.5 * (cb + cr), 4.0, 0.16 / 0.7)
}

pub fn tyre_params(o: &TyreObj) -> [(&'static str, f64); 9] {
    [("μx0", o.mux0), ("μy0", o.muy0), ("b", o.b), ("k1", o.k1), ("k2", o.k2), ("fzca", o.fzca), ("ck", o.ck), ("kγ", o.kg),
     ("kp", 0.25 + 0.75 * o.p_opt / o.p_opt)]
}
pub fn gamma_h(front: bool) -> f64 { deg2rad(if front { 3.0 } else { 4.0 }) }

pub fn has(case: &Case, name: &str) -> bool { case.param_names.iter().any(|n| *n == name) }

#[cfg(test)]
mod patch_tests {
    use super::*;
    #[test]
    fn contact_patches_come_from_the_cars_tyres() {
        for i in 0..9 {
            let p = patch(fig(&format!("55s{i}")));
            assert!((p[0][0] - 0.2032).abs() < 0.002 && (p[1][0] - 0.254).abs() < 0.002, "55s{i} widths {p:?}");
            assert!(p[1][0] > p[0][0] && p[1][1] >= p[0][1], "55s{i}: the rear patch the larger {p:?}");
            for a in p { assert!((0.12..0.25).contains(&a[1]), "55s{i} length {a:?}"); }
        }
        let l = patch(fig("Lotus"));
        assert_eq!([l[0][0], l[1][0]], TREAD67);
        assert!(l[1][1] > l[0][1] && (0.12..0.25).contains(&l[0][1]), "{l:?}");
        assert!((l[0][1] - 0.173).abs() < 0.001 && (l[1][1] - 0.180).abs() < 0.001, "{l:?}");
    }
}
