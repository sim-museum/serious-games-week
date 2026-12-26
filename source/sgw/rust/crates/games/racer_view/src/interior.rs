// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::{extract, Opts, Part};
use bevy::math::{Quat, Vec3};
use racer_data::parse3do::Mesh3do;

pub const EYE_MESH: [f32; 3] = [0.095, 0.40, 0.0];

pub const TACH_UV: (f32, f32) = (0.825, 0.2265);
pub const TACH_RU: f32 = 0.147;
pub const TACH_DEG0: f64 = 113.6;
pub const TACH_DEG_PER_K: f64 = 26.4;
pub const WHEEL_RAD_PER_STEER: f64 = 2.5;
pub const GLOVE_SCALE: f32 = 0.8;
pub const GLOVE_SLIM_ALONG_RIM: f32 = 0.85;
pub const HAND_GRIP: f32 = 30.0 * std::f32::consts::PI / 180.0;

pub struct DialSpec { pub name: &'static str, pub tex: &'static str, pub uv: (f32, f32), pub ru: f32, pub scale: &'static [(f64, f64)] }
pub const DIALS: [DialSpec; 5] = [
    DialSpec { name: "oilpsi", tex: "dash7", uv: (0.5550, 0.3163), ru: 0.1120, scale: &[(0.0, -90.0), (20.0, -60.0), (40.0, -20.0), (60.0, 20.0), (80.0, 55.0)] },
    DialSpec { name: "oiltemp", tex: "dash7", uv: (0.5550, 0.3163), ru: 0.1120, scale: &[(40.0, 235.0), (60.0, 215.0), (80.0, 200.0), (100.0, 180.0), (120.0, 140.0)] },
    DialSpec { name: "water", tex: "ldashr", uv: (0.1192, 0.3131), ru: 0.1053, scale: &[(40.0, -140.0), (60.0, -120.0), (80.0, -100.0), (100.0, -40.0), (110.0, 0.0), (120.0, 40.0), (130.0, 90.0), (140.0, 135.0)] },
    DialSpec { name: "fuelpsi", tex: "ldashr", uv: (0.4980, 0.3201), ru: 0.1075, scale: &[(0.0, -135.0), (120.0, 135.0)] },
    DialSpec { name: "volts", tex: "ldashr", uv: (0.6942, 0.4437), ru: 0.0978, scale: &[(8.0, -60.0), (16.0, 60.0)] },
];

pub fn dial_deg(scale: &[(f64, f64)], x: f64) -> f64 {
    if x <= scale[0].0 { return scale[0].1; }
    for k in 1..scale.len() {
        if x <= scale[k].0 { return scale[k - 1].1 + (x - scale[k - 1].0) / (scale[k].0 - scale[k - 1].0) * (scale[k].1 - scale[k - 1].1); }
    }
    scale[scale.len() - 1].1
}
pub fn tach_deg(rpm: f64) -> f64 { TACH_DEG0 + TACH_DEG_PER_K * rpm.clamp(0.0, 12000.0) / 1000.0 }

pub fn dial_value(name: &str, rpm: f64, engine_c: (f64, f64)) -> f64 {
    match name {
        "oilpsi" => { let bar = if rpm < 1000.0 { 1.35 * rpm / 1000.0 } else if rpm < 2000.0 { 1.35 + 2.98 * (rpm - 1000.0) / 1000.0 } else if rpm < 5000.0 { 4.33 + 0.84 * (rpm - 2000.0).clamp(0.0, 3000.0) / 3000.0 } else { 5.17 + 0.61 * (rpm - 5000.0).clamp(0.0, 1000.0) / 1000.0 }; bar * 14.5 }
        "oiltemp" => engine_c.1,
        "water" => engine_c.0,
        "water_f" => engine_c.0 * 9.0 / 5.0 + 32.0,
        "oil_f" => engine_c.1 * 9.0 / 5.0 + 32.0,
        "fuelpsi" => 55.0,
        _ => 12.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DialFrame { pub c: Vec3, pub right: Vec3, pub up: Vec3, pub n: Vec3, pub sgn: f32 }

pub fn dial_frame(parts: &[Part], tex: &str, uv: (f32, f32), ru: f32, eye: Vec3) -> Option<DialFrame> {
    for p in parts.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)) {
        for t in 0..p.pos.len() / 3 {
            let (pp, uu): (Vec<Vec3>, Vec<[f32; 2]>) = (0..3).map(|k| (Vec3::from(p.pos[3 * t + k]), p.uv[3 * t + k])).unzip();
            let d = (uu[1][0] - uu[0][0]) * (uu[2][1] - uu[0][1]) - (uu[2][0] - uu[0][0]) * (uu[1][1] - uu[0][1]);
            if d.abs() < 1e-9 { continue; }
            let b2 = ((uv.0 - uu[0][0]) * (uu[2][1] - uu[0][1]) - (uu[2][0] - uu[0][0]) * (uv.1 - uu[0][1])) / d;
            let b3 = ((uu[1][0] - uu[0][0]) * (uv.1 - uu[0][1]) - (uv.0 - uu[0][0]) * (uu[1][1] - uu[0][1])) / d;
            if !(b2 >= -1e-4 && b3 >= -1e-4 && b2 + b3 <= 1.0 + 1e-4) { continue; }
            let c = pp[0] + b2 * (pp[1] - pp[0]) + b3 * (pp[2] - pp[0]);
            let (e1, e2) = (pp[1] - pp[0], pp[2] - pp[0]);
            let right = ((e1 * (uu[2][1] - uu[0][1]) - e2 * (uu[1][1] - uu[0][1])) / d) * ru;
            let up = -((-e1 * (uu[2][0] - uu[0][0]) + e2 * (uu[1][0] - uu[0][0])) / d) * ru;
            let mut n = right.cross(up).normalize();
            if n.dot(eye - c) < 0.0 { n = -n; }
            let sgn = if (Quat::from_axis_angle(n, 0.1) * up).dot(right) > 0.0 { 1.0 } else { -1.0 };
            return Some(DialFrame { c, right, up, n, sgn });
        }
    }
    None
}

impl DialFrame {
    pub fn rot(&self, deg: f64) -> Quat { Quat::from_axis_angle(self.n, self.sgn * (deg as f32).to_radians()) }
    pub fn disc(&self, lift: f32, nseg: usize) -> Vec<[f32; 3]> {
        let c = lift * self.n; let mut out = Vec::with_capacity(3 * nseg);
        for i in 0..nseg {
            let (a0, a1) = (std::f32::consts::TAU * i as f32 / nseg as f32, std::f32::consts::TAU * (i + 1) as f32 / nseg as f32);
            for p in [c, c + a0.cos() * self.right + a0.sin() * self.up, c + a1.cos() * self.right + a1.sin() * self.up] { out.push(p.to_array()); }
        }
        out
    }
    pub fn needle(&self, tip: f32, tail: f32, w0: f32, w1: f32, lift: f32) -> Vec<[f32; 3]> {
        let dir = self.up;
        let side = dir.cross(self.n).normalize() * self.right.length();
        let c = lift * self.n;
        let (a, b) = (c - tail * dir, c + tip * dir);
        let q = [a - w0 * side, a + w0 * side, b + w1 * side, b - w1 * side];
        [0, 1, 2, 0, 2, 3].iter().map(|&i| q[i].to_array()).collect()
    }
}

#[derive(Clone)]
pub struct Shifter {
    pub parts: Vec<Part>,
    pub foot: Vec3,
    pub gate_pivot: Vec3,
    pub gate_move: Vec3,
    pub len: f32,
    pub team: Option<TeamLever>,
}
#[derive(Clone, Copy, Debug)]
pub struct TeamLever { pub tip: Vec3, pub d: Vec3, pub mir: bool }

pub const SHIFT_LAT: f32 = 12.0;
pub const SHIFT_FA: f32 = 14.0;
pub const SHIFT_LEAN: f32 = 55.0;
pub const SHIFT_S: f32 = 1.8;
pub const SHIFT_XYZ: Vec3 = Vec3::new(0.0, -0.06, 0.0);
pub const SHIFT_GATE_UV: (f32, f32) = (0.745, 0.11);
pub fn shift_target(g: i64) -> (f32, f32) {
    if g == 0 { (0.0, 0.0) } else if g < 0 { (-1.6, -1.0) } else { (if g <= 2 { -1.0 } else if g <= 4 { 0.0 } else { 1.0 }, if g % 2 == 1 { 1.0 } else { -1.0 }) }
}
pub fn shift_step(state: (f32, f32), gear: i64, dt: f32) -> (f32, f32) {
    let (tl, tf) = shift_target(gear);
    let (mut l, mut f) = state;
    let k = (dt / 0.05).clamp(0.0, 1.0);
    if (tl - l).abs() > 0.02 { f += (0.0 - f) * k; if f.abs() < 0.15 { l += (tl - l) * k; } } else { l = tl; f += (tf - f) * k; }
    (l, f)
}
pub fn lever_foot(parts: &[Part]) -> Option<Vec3> {
    let vs: Vec<Vec3> = parts.iter().flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).collect();
    if vs.is_empty() { return None; }
    let y0 = vs.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
    let low: Vec<Vec3> = vs.into_iter().filter(|v| v.y < y0 + 0.01).collect();
    Some(low.iter().copied().sum::<Vec3>() / low.len() as f32)
}
pub fn lever_tip(parts: &[Part], foot: Vec3) -> Vec3 {
    parts.iter().flat_map(|p| p.pos.iter().map(|v| Vec3::from(*v))).fold((foot, -1.0f32), |a, v| { let d = (v - foot).length_squared(); if d > a.1 { (v, d) } else { a } }).0
}
fn rot_x(a: f32) -> bevy::math::Mat4 { bevy::math::Mat4::from_rotation_x(a) }
impl Shifter {
    pub fn matrix(&self, l: f32, f: f32) -> bevy::math::Mat4 {
        use bevy::math::Mat4;
        let t = |v: Vec3| Mat4::from_translation(v);
        let c = self.gate_pivot;
        let inb = if c.z > 0.0 { -1.0f32 } else { 1.0 };
        let lotus = |kg: f32, l: f32, f: f32, back: bool| t(SHIFT_XYZ) * t(self.gate_move) * t(c) * Mat4::from_rotation_z(-(SHIFT_FA * f * kg).to_radians()) * rot_x(inb * (SHIFT_LAT * l * kg + SHIFT_LEAN).to_radians()) * Mat4::from_scale(Vec3::splat(SHIFT_S)) * if back { t(-c) } else { Mat4::IDENTITY };
        match self.team {
            None => lotus(1.0, l, f, true),
            Some(tl) => {
                let tipm = tl.tip - self.foot;
                let n = tipm.length();
                let mz = Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0));
                let r0 = if n < 1e-4 { Mat4::IDENTITY } else {
                    let u = Vec3::new(tipm.x, tipm.y, -tipm.z);
                    let ax = Vec3::new(-u.z, 0.0, u.x) / n; let sa = ax.length();
                    if sa < 1e-6 { Mat4::IDENTITY } else { mz * Mat4::from_axis_angle(ax / sa, sa.atan2(u.y / n)) * mz }
                };
                let kg = if self.len > 0.0 { (self.len / n).clamp(1.0, 3.0) } else { 1.0 };
                let gate = |l: f32, f: f32| { let g = lotus(kg, l, f, false); if tl.mir { mz * g * mz } else { g } };
                let g0 = gate(0.0, 0.0);
                let d = tl.d + g0.transform_point3(tipm) - (g0 * r0).transform_point3(tipm);
                t(d) * gate(l, f) * r0 * t(-self.foot)
            }
        }
    }
}

#[derive(Clone)]
pub struct Interior {
    pub shifter: Option<Shifter>,
    pub dash: Vec<Part>,
    pub gauges: Vec<Part>,
    pub steer: Vec<Part>,
    pub hands: Vec<Part>,
    pub hand_split: Vec<usize>,
    pub sleeves: Vec<crate::sleeve::Sleeve>,
    pub mirrors: Vec<Part>,
    pub sw_center: Vec3,
    pub sw_axis: Vec3,
    pub tach: Option<DialFrame>,
    pub dials: Vec<(usize, DialFrame)>,
    pub glass_tex: &'static str,
    pub team_tach: Option<(f64, f64, f64, f64)>,
    pub tach_lift: f32,
    pub team_dials: Vec<(&'static str, Vec<(f64, f64)>, DialFrame)>,
    pub lamp: Option<DialFrame>,
    pub screen: Vec<Part>,
}

pub const LOTUS_SCREEN: (f32, f32, f32, f32) = (0.55, 0.45, 0.45, 0.02);
pub fn lotus_screen_on() -> bool { std::env::var("RV_LOTUS_SCREEN").map_or(true, |v| v != "0") }

fn only(mesh: &Mesh3do, tex: &[&str], maxlat: f32) -> Vec<Part> {
    extract(mesh, &Opts { track: false, only: tex.iter().map(|s| s.to_string()).collect(), maxlat, exclude: vec![], paint_lift: 0.0, ..Default::default() })
}
fn map_pos(parts: &mut [Part], f: impl Fn(Vec3) -> Vec3) { for p in parts { for v in p.pos.iter_mut() { *v = f(Vec3::from(*v)).to_array(); } } }
fn rotate_parts(parts: &mut [Part], q: Quat, about: Vec3) {
    for p in parts { for (v, n) in p.pos.iter_mut().zip(p.nrm.iter_mut()) { *v = (about + q * (Vec3::from(*v) - about)).to_array(); *n = (q * Vec3::from(*n)).to_array(); } }
}

pub fn uv_points(parts: &[Part], tex: &str, uv: (f32, f32)) -> Vec<Vec3> {
    let mut out = vec![];
    for p in parts.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)) {
        for t in 0..p.pos.len() / 3 {
            let (pp, uu): (Vec<Vec3>, Vec<[f32; 2]>) = (0..3).map(|k| (Vec3::from(p.pos[3 * t + k]), p.uv[3 * t + k])).unzip();
            let d = (uu[1][0] - uu[0][0]) * (uu[2][1] - uu[0][1]) - (uu[2][0] - uu[0][0]) * (uu[1][1] - uu[0][1]);
            if d.abs() < 1e-9 { continue; }
            let b2 = ((uv.0 - uu[0][0]) * (uu[2][1] - uu[0][1]) - (uu[2][0] - uu[0][0]) * (uv.1 - uu[0][1])) / d;
            let b3 = ((uu[1][0] - uu[0][0]) * (uv.1 - uu[0][1]) - (uv.0 - uu[0][0]) * (uu[1][1] - uu[0][1])) / d;
            if b2 >= -1e-4 && b3 >= -1e-4 && b2 + b3 <= 1.0 + 1e-4 { out.push(pp[0] + b2 * (pp[1] - pp[0]) + b3 * (pp[2] - pp[0])); }
        }
    }
    out
}

pub fn grip93(hand: &mut [Part], sw_axis: Vec3, sw_center: Vec3, scale: f32, slim: f32) -> Vec3 {
    let cen = |hs: &[Part]| { let (mut s, mut n) = (Vec3::ZERO, 0usize); for h in hs { for v in &h.pos { s += Vec3::from(*v); n += 1; } } s / n.max(1) as f32 };
    let up = (Vec3::Y - sw_axis * Vec3::Y.dot(sw_axis)).normalize();
    let c = cen(hand) - sw_center;
    let ang = sw_axis.dot(up.cross(c)).atan2(up.dot(c)).to_degrees();
    let want = ang.signum() * crate::sleeve::GRIP_CLOCK_DEG;
    rotate_parts(hand, Quat::from_axis_angle(sw_axis, (want - ang).to_radians()), sw_center);
    let fc = cen(hand);
    let rad = fc - sw_center;
    let tan = sw_axis.cross(rad - sw_axis * rad.dot(sw_axis)).normalize_or_zero();
    let m = |d: Vec3| { d * scale + tan * (tan.dot(d) * scale * (slim - 1.0)) };
    for h in hand.iter_mut() { for v in h.pos.iter_mut() { *v = (fc + m(Vec3::from(*v) - fc)).to_array(); } }
    fc
}

pub fn load_interior(mesh: &Mesh3do) -> Interior {
    let dash = only(mesh, &["dash7", "ldashr"], 0.85);
    let gauges: Vec<Part> = vec![];
    let steer = only(mesh, &["sterlot", "lsterlog"], f32::INFINITY);
    let (mut c, mut nrm, mut n) = (Vec3::ZERO, Vec3::ZERO, 0.0f32);
    for p in &steer { for (v, nn) in p.pos.iter().zip(&p.nrm) { c += Vec3::from(*v); nrm += Vec3::from(*nn); n += 1.0; } }
    let (sw_center, mut sw_axis) = if n > 0.0 { (c / n, nrm.normalize_or_zero()) } else { (Vec3::ZERO, Vec3::X) };
    if sw_axis == Vec3::ZERO { sw_axis = Vec3::X; }
    for p in steer.iter().filter(|p| p.tex == "lsterlog") { let _ = p; }
    let mut steer = steer;
    for p in steer.iter_mut().filter(|p| p.tex == "lsterlog") { for v in p.pos.iter_mut() { for k in 0..3 { v[k] += 0.003 * sw_axis[k]; } } }
    let mut hands = only(mesh, &["lohand"], 0.95);
    let mut cuffs: [Option<Vec3>; 2] = [None, None];
    let mut fcs = [Vec3::ZERO; 2];
    let mut hand_split: Vec<usize> = vec![];
    let bent = !crate::sleeve::grip_julia();
    if hand_vflip() { for p in hands.iter_mut() { for u in p.uv.iter_mut() { u[1] = 1.0 - u[1]; } } }
    for p in hands.iter_mut() {
        let mut halves: [Part; 2] = [Part { tex: p.tex.clone(), ..Default::default() }, Part { tex: p.tex.clone(), ..Default::default() }];
        for t in 0..p.pos.len() / 3 {
            let zc = (p.pos[3 * t][2] + p.pos[3 * t + 1][2] + p.pos[3 * t + 2][2]) / 3.0;
            let h = &mut halves[(zc <= 0.0) as usize];
            for k in 0..3 { h.pos.push(p.pos[3 * t + k]); h.nrm.push(p.nrm[3 * t + k]); h.uv.push(p.uv[3 * t + k]); h.col.push(p.col[3 * t + k]); }
        }
        let [mut a, mut b] = halves;
        rotate_parts(std::slice::from_mut(&mut a), Quat::from_axis_angle(sw_axis, HAND_GRIP), sw_center);
        rotate_parts(std::slice::from_mut(&mut b), Quat::from_axis_angle(sw_axis, -HAND_GRIP), sw_center);
        if bent { grip93(std::slice::from_mut(&mut a), sw_axis, sw_center, GLOVE_SCALE, GLOVE_SLIM_ALONG_RIM); grip93(std::slice::from_mut(&mut b), sw_axis, sw_center, GLOVE_SCALE, GLOVE_SLIM_ALONG_RIM); }
        for (k, h) in [&a, &b].into_iter().enumerate() {
            let s = if bent { crate::sleeve::BENT_SHOULDER } else { crate::sleeve::SHOULDER };
            let sh = Vec3::new(s.x, s.y, if k == 0 { 1.0 } else { -1.0 } * s.z);
            cuffs[k] = crate::sleeve::cuff_point(&h.pos, sh);
            fcs[k] = h.pos.iter().fold(Vec3::ZERO, |s, v| s + Vec3::from(*v)) / h.pos.len().max(1) as f32;
        }
        if glove_caps() { crate::sleeve::glove_cap(&mut a); crate::sleeve::glove_cap(&mut b); }
        hand_split.push(a.pos.len());
        *p = Part { tex: p.tex.clone(), pos: [a.pos, b.pos].concat(), nrm: [a.nrm, b.nrm].concat(), uv: [a.uv, b.uv].concat(), col: [a.col, b.col].concat(), ..Default::default() };
    }
    let mut raw = only(mesh, &["lotarms"], 0.95);
    if hand_vflip() { for p in raw.iter_mut() { for u in p.uv.iter_mut() { u[1] = 1.0 - u[1]; } } }
    let mut sleeves = Vec::new();
    for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let mut part = Part { tex: "lotarms".into(), ..Default::default() };
        for p in &raw {
            for t in 0..p.pos.len() / 3 {
                let zc = (p.pos[3 * t][2] + p.pos[3 * t + 1][2] + p.pos[3 * t + 2][2]) / 3.0;
                if (zc > 0.0) != (side > 0.0) { continue; }
                for j in 3 * t..3 * t + 3 { part.pos.push(p.pos[j]); part.nrm.push(p.nrm[j]); part.uv.push(p.uv[j]); part.col.push(p.col[j]); }
            }
        }
        if let Some(c) = cuffs[k] {
            let made = if bent { crate::sleeve::Sleeve::new_with(side, part, c, crate::sleeve::BENT_SHOULDER, crate::sleeve::ARM_THICK).map(|mut s| { s.fc = fcs[k]; s.bent = true; s }) } else { crate::sleeve::Sleeve::new(side, part, c) };
            if let Some(s) = made { sleeves.push(s); }
        }
    }
    let mut mirrors = only(mesh, &["mirror", "lrm"], 0.95);
    for side in [-1.0f32, 1.0] {
        let zs: Vec<f32> = mirrors.iter().flat_map(|p| p.pos.iter().map(|v| v[2])).filter(|z| z.signum() == side).collect();
        if zs.is_empty() { continue; }
        let dz = zs.iter().sum::<f32>() / zs.len() as f32 * 0.05;
        for p in mirrors.iter_mut() { for v in p.pos.iter_mut() { if v[2].signum() == side { v[2] += dz; } } }
    }
    map_pos(&mut mirrors, |v| v + Vec3::new(0.0, -0.007, 0.0));
    let shifter = {
        let parts = only(mesh, &["lotshift"], 0.30);
        lever_foot(&parts).map(|foot| {
            let panel = only(mesh, &["lotinsid"], 0.30);
            let gate = uv_points(&panel, "lotinsid", SHIFT_GATE_UV).into_iter().min_by(|a, b| (*a - foot).length_squared().total_cmp(&(*b - foot).length_squared()));
            let top = parts.iter().flat_map(|p| p.pos.iter().map(|v| v[1])).fold(f32::NEG_INFINITY, f32::max);
            Shifter { parts, foot, gate_pivot: foot, gate_move: gate.map_or(Vec3::ZERO, |g| g - foot), len: top - foot.y, team: None }
        })
    };
    let eye = Vec3::from(EYE_MESH);
    let tach = dial_frame(&dash, "dash7", TACH_UV, TACH_RU, eye);
    let dials = DIALS.iter().enumerate().filter_map(|(i, d)| dial_frame(&dash, d.tex, d.uv, d.ru, eye).map(|f| (i, f))).collect();
    let screen = only(mesh, &["windlot"], 0.95);
    Interior { screen, shifter, dash, gauges, steer, hands, hand_split: if bent { hand_split } else { vec![] }, sleeves, mirrors, sw_center, sw_axis, tach, dials, glass_tex: "lrm", team_tach: None, tach_lift: 0.003, team_dials: vec![], lamp: None }
}

pub const GLASS_FRAC: f32 = 0.88;

pub struct Glass { pub side: f32, pub part: Part }

pub fn glass(mirrors: &[Part], eye: Vec3, tex: &str) -> Vec<Glass> {
    let mut out = Vec::new();
    for side in [-1.0f32, 1.0] {
        let mut g = Part::default();
        for p in mirrors.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)) {
            for t in 0..p.pos.len() / 3 {
                let r = 3 * t..3 * t + 3;
                let zc = (p.pos[r.start][2] + p.pos[r.start + 1][2] + p.pos[r.start + 2][2]) / 3.0;
                if zc.signum() != side { continue; }
                let c = (Vec3::from(p.pos[r.start]) + Vec3::from(p.pos[r.start + 1]) + Vec3::from(p.pos[r.start + 2])) / 3.0;
                let n = (Vec3::from(p.pos[r.start + 1]) - Vec3::from(p.pos[r.start])).cross(Vec3::from(p.pos[r.start + 2]) - Vec3::from(p.pos[r.start])).normalize_or_zero();
                let n = if n.dot(eye - c) < 0.0 { -n } else { n };
                for i in r {
                    let (uu, vv) = (p.uv[i][0], p.uv[i][1]);
                    g.pos.push((Vec3::from(p.pos[i]) + 0.004 * n).to_array());
                    g.nrm.push(n.to_array());
                    g.uv.push([1.0 - uu.clamp(0.0, 1.0), vv]);
                    g.col.push([0.5 + (uu - 0.5) / GLASS_FRAC, 0.5 + (vv - 0.5) / GLASS_FRAC, 0.0]);
                }
            }
        }
        if !g.pos.is_empty() { out.push(Glass { side, part: g }); }
    }
    out
}

pub fn glass_quads(mirrors: &[Part], eye: Vec3, tex: &str) -> Vec<Glass> {
    let mut out = Vec::new();
    for side in [-1.0f32, 1.0] {
        let vs: Vec<(Vec3, [f32; 2])> = mirrors.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)).flat_map(|p| p.pos.iter().zip(&p.uv).map(|(a, b)| (Vec3::from(*a), *b))).filter(|(v, _)| v.z.signum() == side).collect();
        if vs.is_empty() { continue; }
        let (mut mn, mut mx) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for (v, _) in &vs { mn = mn.min(*v); mx = mx.max(*v); }
        let (c, e) = ((mn + mx) / 2.0, mx - mn);
        let na = if e.x <= e.y && e.x <= e.z { 0 } else if e.y <= e.z { 1 } else { 2 };
        let (ua, va) = match na { 0 => (2, 1), 1 => (2, 0), _ => (0, 1) };
        let ns = { let d = eye[na] - c[na]; if d > 0.0 { 1.0f32 } else { -1.0 } };
        let mut nrm = Vec3::ZERO; nrm[na] = ns;
        let (mut axu, mut axv) = (Vec3::ZERO, Vec3::ZERO);
        axu[ua] = ns; axv[va] = 1.0;
        if std::env::var_os("RV_MIRROR_GLASS_JULIA").is_none() {
            let mut s = Vec3::ZERO;
            for p in mirrors.iter().filter(|p| p.tex.eq_ignore_ascii_case(tex)) {
                for t in p.pos.chunks_exact(3) {
                    let (a, b, d) = (Vec3::from(t[0]), Vec3::from(t[1]), Vec3::from(t[2]));
                    if a.z.signum() != side { continue; }
                    let g = (b - a).cross(d - a);
                    s += if g.dot(eye - a) < 0.0 { -g } else { g };
                }
            }
            let n = s.normalize_or_zero();
            if n.dot(nrm) > 0.5 { let u = n.cross(axv).normalize_or_zero(); if u != Vec3::ZERO { nrm = n; axu = u * u.dot(axu).signum(); axv = axu.cross(nrm) * (axu.cross(nrm)).dot(axv).signum(); } }
        }
        let (mut lu, mut lv, mut ln) = ([f32::INFINITY, f32::NEG_INFINITY], [f32::INFINITY, f32::NEG_INFINITY], [f32::INFINITY, f32::NEG_INFINITY]);
        for (v, _) in &vs { let d = *v - c; let (a, b, h) = (d.dot(axu), d.dot(axv), d.dot(nrm)); lu = [lu[0].min(a), lu[1].max(a)]; lv = [lv[0].min(b), lv[1].max(b)]; ln = [ln[0].min(h), ln[1].max(h)]; }
        let c = c + axu * (lu[0] + lu[1]) / 2.0 + axv * (lv[0] + lv[1]) / 2.0;
        let (hu, hv) = ((lu[1] - lu[0]) / 2.0 * GLASS_FRAC, (lv[1] - lv[0]) / 2.0 * GLASS_FRAC);
        let front = ln[1] + 0.004;
        let co = |p: Vec3| { let d = p - c; [d.dot(axu) as f64, d.dot(axv) as f64] };
        let fit = |sel: usize| -> [f32; 3] {
            let (mut m, mut r) = ([[0.0f64; 3]; 3], [0.0f64; 3]);
            for (v, uv) in &vs { let q = co(*v); let x = [1.0, q[0], q[1]]; for i in 0..3 { for j in 0..3 { m[i][j] += x[i] * x[j]; } r[i] += x[i] * uv[sel] as f64; } }
            let det = |m: &[[f64; 3]; 3]| m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
            let d = det(&m); if d.abs() < 1e-18 { return [0.5, 0.0, 0.0]; }
            let mut o = [0.0f32; 3];
            for k in 0..3 { let mut mk = m; for i in 0..3 { mk[i][k] = r[i]; } o[k] = (det(&mk) / d) as f32; }
            o
        };
        let (fu, fv) = (fit(0), fit(1));
        let corner = |mu: f32, mv: f32| -> ([f32; 3], [f32; 2], [f32; 3]) {
            let p = c + nrm * front + axu * ((mu - 0.5) * 2.0 * hu) + axv * ((mv - 0.5) * 2.0 * hv);
            let q = co(p); let (qa, qb) = (q[0] as f32, q[1] as f32);
            let (uu, vv) = (fu[0] + fu[1] * qa + fu[2] * qb, fv[0] + fv[1] * qa + fv[2] * qb);
            (p.to_array(), [1.0 - uu, vv], [mu, mv, 0.0])
        };
        let cs = [corner(0.0, 0.0).1, corner(1.0, 0.0).1, corner(1.0, 1.0).1, corner(0.0, 1.0).1];
        let rng = |k: usize| { let lo = cs.iter().map(|q| q[k]).fold(f32::INFINITY, f32::min); let hi = cs.iter().map(|q| q[k]).fold(f32::NEG_INFINITY, f32::max); (lo, (hi - lo).max(1e-6)) };
        let (ru, rv) = (rng(0), rng(1));
        let corner = |mu: f32, mv: f32| { let (p, uv, col) = corner(mu, mv); (p, [(uv[0] - ru.0) / ru.1, (uv[1] - rv.0) / rv.1], col) };
        let mut g = Part::default();
        let mut tri = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let (a, b, d) = (corner(0.0, 0.0).0, corner(1.0, 0.0).0, corner(1.0, 1.0).0);
        if (Vec3::from(b) - Vec3::from(a)).cross(Vec3::from(d) - Vec3::from(a)).dot(nrm) < 0.0 { tri = [(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]; }
        for (mu, mv) in tri { let (p, uv, col) = corner(mu, mv); g.pos.push(p); g.nrm.push(nrm.to_array()); g.uv.push(uv); g.col.push(col); }
        out.push(Glass { side, part: g });
    }
    out
}

pub fn wheel_angle(steer: f64) -> f32 {
    static K: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    let k = *K.get_or_init(|| if std::env::var_os("RV_WHEEL_SIGN_OLD").is_some_and(|v| v != "0") { -1.0 } else { 1.0 });
    (k * steer * WHEEL_RAD_PER_STEER) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dial_scales_interpolate_and_hold_at_the_ends() {
        let s = DIALS[0].scale;
        assert_eq!(dial_deg(s, -5.0), -90.0);
        assert_eq!(dial_deg(s, 10.0), -75.0);
        assert_eq!(dial_deg(s, 500.0), 55.0);
        assert!((tach_deg(8000.0) - (113.6 + 26.4 * 8.0)).abs() < 1e-9);
        assert!((tach_deg(99999.0) - tach_deg(12000.0)).abs() < 1e-9);
    }
    #[test]
    fn a_dial_frame_comes_from_the_uv_under_the_pivot() {
        let pos = vec![[1.0, 1.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0]];
        let uv = vec![[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        let p = Part { tex: "dash7".into(), nrm: vec![[1.0, 0.0, 0.0]; 6], col: vec![[1.0; 3]; 6], pos, uv, ..Default::default() };
        let f = dial_frame(&[p], "dash7", (0.5, 0.5), 0.1, Vec3::new(0.0, 0.5, 0.5)).unwrap();
        assert!((f.c - Vec3::new(1.0, 0.5, 0.5)).length() < 1e-5);
        assert!((f.right - Vec3::new(0.0, 0.0, 0.1)).length() < 1e-5, "right {:?}", f.right);
        assert!((f.up - Vec3::new(0.0, 0.1, 0.0)).length() < 1e-5, "up {:?}", f.up);
        assert!(f.n.x < 0.0, "the needle's normal faces the eye");
        let tip = f.rot(90.0) * f.up;
        assert!((tip.normalize() - f.right.normalize()).length() < 1e-5, "{tip:?}");
        let nd = f.needle(0.8, 0.3, 0.04, 0.02, 0.002);
        assert_eq!(nd.len(), 6);
    }
    #[test]
    fn glass_is_cut_from_the_ring_triangles_of_each_side() {
        let tri = |z: f32| vec![[0.0, 0.0, z], [0.1, 0.0, z], [0.0, 0.1, z]];
        let mk = |z: f32| Part { tex: "lrm".into(), pos: tri(z), nrm: vec![[0.0, 0.0, 1.0]; 3], uv: vec![[0.5, 0.5], [1.0, 0.5], [0.5, 1.0]], col: vec![[1.0; 3]; 3], ..Default::default() };
        let mut a = mk(0.4);
        let b = mk(-0.4);
        a.pos.extend(b.pos.clone()); a.nrm.extend(b.nrm.clone()); a.uv.extend(b.uv.clone()); a.col.extend(b.col.clone());
        let g = glass(&[a], Vec3::new(0.0, 0.0, 0.0), "lrm");
        assert_eq!(g.len(), 2);
        assert!(g.iter().all(|g| g.part.pos.len() == 3));
        let right = g.iter().find(|g| g.side > 0.0).unwrap();
        assert!((right.part.col[0][0] - 0.5).abs() < 1e-6 && (right.part.uv[0][0] - 0.5).abs() < 1e-6);
        assert!((right.part.pos[0][2] - 0.396).abs() < 1e-5, "{:?}", right.part.pos[0]);
    }
    #[test]
    fn the_lever_goes_to_julias_gate_places_and_smooths() {
        assert_eq!(shift_target(0), (0.0, 0.0));
        assert_eq!(shift_target(1), (-1.0, 1.0));
        assert_eq!(shift_target(2), (-1.0, -1.0));
        assert_eq!(shift_target(3), (0.0, 1.0));
        assert_eq!(shift_target(5), (1.0, 1.0));
        assert_eq!(shift_target(-1), (-1.6, -1.0));
        let mut st = (0.0f32, 0.0f32);
        for _ in 0..200 { st = shift_step(st, 5, 1.0 / 60.0); }
        assert!((st.0 - 1.0).abs() < 0.02 && (st.1 - 1.0).abs() < 0.02, "{st:?}");
        assert!((shift_step((-1.0, 1.0), 2, 1.0 / 60.0).0 + 1.0).abs() < 1e-6);
    }
    #[test]
    fn the_temperature_needles_follow_the_engine_on_their_printed_scales() {
        let (cold, hot) = ((25.6, 25.6), (88.0, 104.0));
        let mut dials: Vec<(&str, &str, Vec<(f64, f64)>)> = DIALS.iter().map(|d| ("lotus", d.name, d.scale.to_vec())).collect();
        for t in ["c28", "c17", "c26", "c20", "c06", "c09"] { for d in crate::teamcockpit::dials67(t) { dials.push((t, d.3, d.4.to_vec())); } }
        let mut n = 0;
        for (car, name, sc) in dials.iter().filter(|d| d.1 == "water" || d.1 == "oiltemp") {
            n += 1;
            for &(v, deg) in sc.iter() {
                let e = if *name == "water" { (v, 70.0) } else { (75.0, v) };
                assert_eq!(dial_deg(sc, dial_value(name, 6000.0, e)), deg, "{car} {name}: {v} C on its tick");
            }
            let (a, b) = (dial_deg(sc, dial_value(name, 6000.0, cold)), dial_deg(sc, dial_value(name, 6000.0, hot)));
            assert!(a != b, "{car} {name}: the needle moves between cold and hot");
            let (lo, hi) = sc.iter().fold((f64::MAX, f64::MIN), |m, k| (m.0.min(k.1), m.1.max(k.1)));
            assert!(b >= lo && b <= hi);
        }
        assert_eq!(n, 13, "the Lotus' two and the 1967 team cockpits' eleven temperature dials");
        let mut m = 0;
        for t in ["brabham", "brm", "c07", "c08", "coventry", "eagle", "ferrari", "lotus", "murasama"] {
            let d = crate::teamcockpit::dials55(t);
            assert!(!d.is_empty(), "{t}");
            for (_, _, ru, name, sc) in d {
                m += 1;
                assert!(sc.windows(2).all(|w| w[1].0 > w[0].0) && ru > 0.02 && ru < 0.07, "{t} {name}");
                let (a, b) = (dial_deg(sc, dial_value(name, 6000.0, cold)), dial_deg(sc, dial_value(name, 6000.0, hot)));
                assert!(a != b, "{t} {name}: the needle moves");
            }
        }
        assert_eq!(m, 14);
        let van = crate::teamcockpit::dials55("brabham");
        let oil = van.iter().find(|d| d.3 == "oil_f").expect("the Vanwall's oil dial");
        let deg = |c: f64| dial_deg(oil.4, dial_value("oil_f", 6000.0, (80.0, c)));
        assert!(deg(70.0) > -111.0 && deg(70.0) < -84.0 && deg(104.0) > 6.0 && deg(104.0) < 56.0, "{} {}", deg(70.0), deg(104.0));
        assert_eq!(deg(25.6), -152.0, "a cold engine rests on the 90 F stop");
        assert!((dial_value("water_f", 0.0, (88.0, 0.0)) - 190.4).abs() < 1e-9);
    }
    #[test]
    fn oil_pressure_follows_the_reference_curve() {
        assert!((dial_value("oilpsi", 6000.0, (75.0, 70.0)) - 5.78 * 14.5).abs() < 0.1);
        assert!((dial_value("oilpsi", 3000.0, (75.0, 70.0)) - (4.33 + 0.28) * 14.5).abs() < 0.1);
    }
}

pub fn hand_vflip() -> bool { std::env::var_os("RV_HAND_VFLIP").is_some() }
pub fn glove_caps() -> bool { std::env::var_os("RV_NO_GLOVE_CAP").is_none() }
