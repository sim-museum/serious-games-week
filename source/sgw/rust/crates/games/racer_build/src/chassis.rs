// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::setup_text::{PVal, Params};
use racer_phys::jmath::{expo, trig};

pub const MR2: f64 = 0.6559;
pub const MR2_R: f64 = 0.4473;
pub const RW_R: f64 = 0.334;
pub const MR_SHOCK: (f64, f64) = (0.814256, 0.693304);
pub const ARB_BAR_F: f64 = 8004.0;
pub const ARB_BAR_R: f64 = 9396.0;
const DEG2RAD: f64 = std::f64::consts::PI / 180.0;

pub fn deg2rad(z: f64) -> f64 { z * DEG2RAD }

pub fn wheel_rate(spring_n_per_mm: f64, rear: bool) -> f64 { spring_n_per_mm * 1000.0 * (if rear { MR2_R } else { MR2 }) }

pub fn toe_rad(mm: f64, rear: bool) -> f64 { trig::atan2(1.0 * mm / 1000.0, 2.0 * (if rear { RW_R } else { 0.30 })) }

pub fn bias_torque(pct: f64) -> f64 {
    let ka = 0.585 * (1.0 - 0.535) / (0.535 * (1.0 - 0.585));
    let p = pct / 100.0;
    p * ka / (p * ka + (1.0 - p))
}

pub fn travel_from_setup(stat: [f64; 4], maxd: [f64; 4], packer: [f64; 4]) -> [(f64, f64); 4] {
    let mr = [MR_SHOCK.0, MR_SHOCK.0, MR_SHOCK.1, MR_SHOCK.1];
    let mut t = [(0.0, 0.0); 4];
    for i in 0..4 { t[i] = ((maxd[i] - stat[i] - packer[i]) / 1000.0 / mr[i], -stat[i] / 1000.0 / mr[i]); }
    t
}

pub fn damper_scale_from_clicks(clk: [f64; 4]) -> (f64, f64) {
    const LAW: [(f64, f64); 4] = [(3002.0, 184.0), (1499.0, 67.0), (1326.0, 85.0), (303.0, 18.5)];
    let c = |k: usize, n: f64| LAW[k].0 + LAW[k].1 * n;
    ((c(0, clk[0]) + c(1, clk[1])) / (c(0, 4.0) + c(1, 8.0)), (c(2, clk[2]) + c(3, clk[3])) / (c(2, 4.0) + c(3, 7.0)))
}

fn arb_law_f(arm: &str) -> Option<f64> {
    Some(match arm { "soft" | "1" => 0.75, "2" => 1.0, "3" => 1.184, "4" => 1.368, "5" => 1.552, "6" => 1.736, "firm" | "7" => 1.92, _ => return None })
}
fn arb_law_r(arm: &str) -> Option<f64> {
    Some(match arm { "soft" | "1" => 0.33, "2" => 0.4975, "3" => 0.665, "4" => 0.8325, "5" => 1.0, "6" => 1.235, "firm" | "7" => 1.47, _ => return None })
}
pub(crate) fn armof(s: &str) -> String {
    let Some(q) = s.find('"') else { return String::new() };
    let r = s[q + 1..].trim();
    if r.is_empty() || r.contains(char::is_whitespace) { String::new() } else { r.to_lowercase() }
}
pub(crate) fn firstnum(s: &str) -> f64 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let st = i;
        let mut j = i;
        if b[j] == b'-' || b[j] == b'+' { j += 1; }
        let d0 = j;
        while j < b.len() && b[j].is_ascii_digit() { j += 1; }
        if j > d0 {
            let mut e = j;
            if e + 1 < b.len() && b[e] == b'.' && b[e + 1].is_ascii_digit() {
                e += 1;
                while e < b.len() && b[e].is_ascii_digit() { e += 1; }
            }
            return s[st..e].parse().unwrap_or(f64::NAN);
        }
        i = st + 1;
    }
    f64::NAN
}
fn bar_dia(s: &str) -> f64 { if s.to_lowercase().contains("disc") { 0.0 } else { firstnum(s) } }

#[derive(Clone, Debug, PartialEq)]
pub struct Chassis {
    pub diff: Option<[f64; 4]>,
    pub toe: [f64; 2],
    pub karb: [f64; 2],
    pub cscale: [f64; 2],
    pub bias: f64,
    pub bias_p: f64,
    pub travel: [(f64, f64); 4],
    pub camber: [f64; 4],
    pub arb: [String; 2],
    pub clicks: Option<([f64; 4], [f64; 4])>,
}

fn get<'a>(pp: &'a Params, f: &str) -> Result<&'a PVal, String> { pp.iter().find(|p| p.0 == f).map(|p| &p.1).ok_or_else(|| format!("setup: no field {f}")) }
pub fn num(pp: &Params, f: &str) -> Result<f64, String> { match get(pp, f)? { PVal::Num(x) => Ok(*x), _ => Err(format!("setup: {f} is not a number")) } }
pub fn corner(pp: &Params, f: &str) -> Result<[f64; 4], String> { match get(pp, f)? { PVal::Corner(c) => Ok(*c), _ => Err(format!("setup: {f} is not per corner")) } }
pub fn strv(pp: &Params, f: &str) -> Result<String, String> { match get(pp, f)? { PVal::Str(s) => Ok(s.clone()), _ => Err(format!("setup: {f} is not text")) } }
pub fn gears(pp: &Params) -> Result<Vec<f64>, String> { match get(pp, "gear_ratios")? { PVal::Gears(g) => Ok(g.clone()), _ => Err("setup: gear_ratios".into()) } }
fn shock(pp: &Params) -> Result<[(f64, f64); 4], String> { match get(pp, "shock_defl_mm")? { PVal::Shock(c) => Ok(*c), _ => Err("setup: shock_defl_mm".into()) } }

pub fn chassis_from_setup(sp: &Params) -> Result<Chassis, String> {
    let (pre, dr, cr, pl) = (num(sp, "diff_preload_Nm")?, num(sp, "diff_drive_ramp")?, num(sp, "diff_coast_ramp")?, num(sp, "diff_plates")?);
    let diff = if pre.is_finite() && dr.is_finite() && cr.is_finite() { Some([pre, dr, cr, if pl.is_finite() { pl } else { 4.0 }]) } else { None };
    let (tf, tr) = (num(sp, "toe_front_mm")?, num(sp, "toe_rear_mm")?);
    let toe = [if tf.is_finite() { toe_rad(tf, false) } else { 0.0 }, if tr.is_finite() { toe_rad(tr, true) } else { 0.0 }];
    let (af, ar) = (strv(sp, "arb_front")?, strv(sp, "arb_rear")?);
    let (df, dr_) = (bar_dia(&af), bar_dia(&ar));
    let (lf, lr) = (arb_law_f(&armof(&af)), arb_law_r(&armof(&ar)));
    let karb = match (df.is_finite() && dr_.is_finite(), lf, lr) {
        (true, Some(lf), Some(lr)) => [ARB_BAR_F * expo::powi(df / 0.375, 4) * lf, ARB_BAR_R * expo::powi(dr_ / 0.6875, 4) * lr],
        _ => return Err(format!("chassis: bars {af} / {ar} have no per-bar law (the 46 % split fallback is not ported)")),
    };
    let (bc, rc) = (corner(sp, "bump_clicks")?, corner(sp, "rebound_clicks")?);
    let clk = [bc[0], rc[0], bc[2], rc[2]];
    let cscale = if clk == [4.0, 8.0, 4.0, 7.0] { (1.0, 1.0) } else if clk == [6.0, 9.0, 9.0, 12.0] { (1.00, 1.15) }
        else if clk.iter().all(|x| x.is_finite()) { damper_scale_from_clicks(clk) } else { (1.0, 1.0) };
    let bb = num(sp, "brake_bias_pct")?;
    let (bias, bias_p) = if bb.is_finite() { (bias_torque(bb), bb / 100.0) } else { (0.585, 0.535) };
    let sh = shock(sp)?;
    let pk = corner(sp, "packer_mm")?;
    let st = [sh[0].0, sh[1].0, sh[2].0, sh[3].0];
    let mx = [sh[0].1, sh[1].1, sh[2].1, sh[3].1];
    if !st.iter().chain(mx.iter()).all(|x| x.is_finite()) { return Err("chassis: no shock deflection in the setup (the reference travel is not ported)".into()); }
    let pk = [if pk[0].is_finite() { pk[0] } else { 0.0 }, if pk[1].is_finite() { pk[1] } else { 0.0 }, if pk[2].is_finite() { pk[2] } else { 0.0 }, if pk[3].is_finite() { pk[3] } else { 0.0 }];
    let travel = travel_from_setup(st, mx, pk);
    let cd = corner(sp, "camber_deg")?;
    if !cd.iter().all(|x| x.is_finite()) { return Err("chassis: no camber in the setup (upright tyres are not ported)".into()); }
    let camber = [deg2rad(cd[0]), deg2rad(cd[1]), deg2rad(cd[2]), deg2rad(cd[3])];
    let clicks = if bc.iter().chain(rc.iter()).all(|x| x.is_finite()) { Some((bc, rc)) } else { None };
    Ok(Chassis { diff, toe, karb, cscale: [cscale.0, cscale.1], bias, bias_p, travel, camber, arb: [af, ar], clicks })
}

pub fn xply_armhole(s: &str) -> i64 {
    let a = armof(s);
    let a = a.trim().to_lowercase();
    if a == "soft" { 1 } else if a == "firm" { 7 } else { a.parse::<i64>().unwrap_or(-1) }
}
