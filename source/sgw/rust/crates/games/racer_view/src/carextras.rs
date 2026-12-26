// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::Part;
use bevy::math::Vec3;

pub const AXLE_Y: f32 = 0.02;
pub const AXLE_R: f32 = 0.024;
pub const AXLE_STRIP_U: (f32, f32) = (0.70, 0.92);
pub const PIPE_LIFT: f32 = 0.18;
pub const PIPE_LAT: f32 = 0.8;
pub const HELM_OFF: [f32; 2] = [0.14, 0.34];
pub const HELMET_TEX: &str = "l10helm";

pub fn rod(out: &mut Part, p0: Vec3, p1: Vec3, r: f32, vrange: (f32, f32)) {
    let a = (p1 - p0).normalize();
    let rf = if a.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let e1 = a.cross(rf).normalize();
    let e2 = a.cross(e1);
    let segs = 10;
    for k in 0..segs {
        let (a0, a1) = (std::f32::consts::TAU * k as f32 / segs as f32, std::f32::consts::TAU * (k + 1) as f32 / segs as f32);
        let (n0, n1) = (a0.cos() * e1 + a0.sin() * e2, a1.cos() * e1 + a1.sin() * e2);
        let u0 = AXLE_STRIP_U.0 + (AXLE_STRIP_U.1 - AXLE_STRIP_U.0) * k as f32 / segs as f32;
        let u1 = AXLE_STRIP_U.0 + (AXLE_STRIP_U.1 - AXLE_STRIP_U.0) * (k + 1) as f32 / segs as f32;
        for (p, n, u, v) in [(p0 + r * n0, n0, u0, vrange.0), (p1 + r * n0, n0, u0, vrange.1), (p1 + r * n1, n1, u1, vrange.1),
                             (p0 + r * n0, n0, u0, vrange.0), (p1 + r * n1, n1, u1, vrange.1), (p0 + r * n1, n1, u1, vrange.0)] {
            out.pos.push(p.to_array()); out.nrm.push(n.to_array()); out.uv.push([u, v]); out.col.push([1.0; 3]);
        }
    }
}

pub fn running_gear(front: (f32, f32, f32), rear: (f32, f32, f32), off: [f32; 3]) -> Vec<Part> {
    let mut out = Vec::new();
    let x0 = rear.0 - off[0];
    let mut axle = Part { tex: "axlelot".into(), ..Default::default() };
    for s in [1.0f32, -1.0] { rod(&mut axle, Vec3::new(x0, AXLE_Y, s * 0.16), Vec3::new(x0, AXLE_Y, s * rear.1.abs()), AXLE_R, (0.84, 0.02)); }
    out.push(axle);
    let (xh, yh, zh) = (front.0 - off[0], front.2 - off[1], front.1.abs());
    let (zi, zo, tube) = (0.18f32, zh - 0.07, (0.25f32, 0.65f32));
    let mut fs = Part { tex: "axlelot".into(), ..Default::default() };
    for s in [1.0f32, -1.0] {
        rod(&mut fs, Vec3::new(xh - 0.05, yh + 0.10, s * zi), Vec3::new(xh, yh + 0.08, s * zo), 0.016, tube);
        rod(&mut fs, Vec3::new(xh + 0.13, yh - 0.07, s * zi), Vec3::new(xh, yh - 0.08, s * zo), 0.011, tube);
        rod(&mut fs, Vec3::new(xh - 0.15, yh - 0.07, s * zi), Vec3::new(xh, yh - 0.08, s * zo), 0.011, tube);
    }
    out.push(fs);
    out
}

fn qkey(p: [f32; 3]) -> [i32; 3] { [(p[0] * 1000.0).round() as i32, (p[1] * 1000.0).round() as i32, (p[2] * 1000.0).round() as i32] }

pub fn drop_small_components(p: &Part, min: usize) -> Part {
    let n = p.pos.len() / 3;
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i]; } i }
    let mut first: std::collections::HashMap<[i32; 3], usize> = Default::default();
    for t in 0..n { for k in 0..3 { let key = qkey(p.pos[3 * t + k]); match first.get(&key) { Some(&o) => { let (a, b) = (find(&mut parent, t), find(&mut parent, o)); if a != b { parent[a] = b; } } None => { first.insert(key, t); } } } }
    let mut count = vec![0usize; n];
    for t in 0..n { let r = find(&mut parent, t); count[r] += 1; }
    let mut out = Part { tex: p.tex.clone(), ..Default::default() };
    for t in 0..n {
        let r = find(&mut parent, t);
        if count[r] < min { continue; }
        for i in 3 * t..3 * t + 3 { out.pos.push(p.pos[i]); out.nrm.push(p.nrm[i]); out.uv.push(p.uv[i]); out.col.push(p.col[i]); }
    }
    out
}

pub fn pipes(raw: &[Part]) -> Vec<Part> {
    let mut out = Vec::new();
    for p in raw {
        let p = drop_small_components(p, 6);
        let mut q = Part { tex: p.tex.clone(), ..Default::default() };
        for t in 0..p.pos.len() / 3 {
            let r = 3 * t..3 * t + 3;
            let cz = (p.pos[r.start][2] + p.pos[r.start + 1][2] + p.pos[r.start + 2][2]) / 3.0;
            if cz <= 0.0 { continue; }
            for i in r.clone() { q.pos.push(p.pos[i]); q.nrm.push(p.nrm[i]); q.uv.push(p.uv[i]); q.col.push(p.col[i]); }
            for i in r.rev() {
                let v = p.pos[i]; let n = p.nrm[i];
                q.pos.push([v[0], v[1], -v[2]]); q.nrm.push([n[0], n[1], -n[2]]); q.uv.push(p.uv[i]); q.col.push(p.col[i]);
            }
        }
        for v in q.pos.iter_mut() { v[2] *= PIPE_LAT; v[1] += PIPE_LIFT; }
        if !q.pos.is_empty() { out.push(q); }
    }
    out
}

pub fn helmet(parts: Vec<Part>, skin: &str) -> Vec<Part> {
    parts.into_iter().map(|mut p| {
        if p.tex.is_empty() { p.tex = skin.to_string(); for c in p.col.iter_mut() { *c = [1.0; 3]; } }
        for v in p.pos.iter_mut() { v[0] += HELM_OFF[0]; v[1] += HELM_OFF[1]; }
        p
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rod_is_ten_sided_and_spans_its_ends() {
        let mut p = Part::default();
        rod(&mut p, Vec3::new(0.0, 0.0, 0.2), Vec3::new(0.0, 0.0, 0.8), 0.02, (0.0, 1.0));
        assert_eq!(p.pos.len(), 60);
        let (lo, hi) = p.pos.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v[2]), a.1.max(v[2])));
        assert!((lo - 0.2).abs() < 1e-5 && (hi - 0.8).abs() < 1e-5);
    }
    #[test]
    fn the_running_gear_reaches_the_rear_hubs_and_both_sides() {
        let g = running_gear((0.98, 0.76, 0.31), (-1.43, 0.77, 0.34), [-0.55, 0.30, 0.0]);
        let ax = &g[0];
        let zs: Vec<f32> = ax.pos.iter().map(|v| v[2]).collect();
        assert!(zs.iter().cloned().fold(f32::MIN, f32::max) > 0.76 && zs.iter().cloned().fold(f32::MAX, f32::min) < -0.76);
        assert!(ax.pos.iter().all(|v| (v[0] + 0.88).abs() < 0.03));
    }
    #[test]
    fn small_solids_are_dropped_and_the_left_pipe_is_mirrored() {
        let tri = |x: f32, z: f32| [[x, 0.0, z], [x + 0.1, 0.0, z], [x, 0.1, z]];
        let mut p = Part { tex: "pipe3".into(), ..Default::default() };
        for k in 0..6 { for v in tri(0.1 * k as f32, 0.5) { p.pos.push(v); p.nrm.push([0.0, 1.0, 0.0]); p.uv.push([0.0, 0.0]); p.col.push([1.0; 3]); } }
        for v in tri(5.0, -0.5) { p.pos.push(v); p.nrm.push([0.0, 1.0, 0.0]); p.uv.push([0.0, 0.0]); p.col.push([1.0; 3]); }
        let q = pipes(&[p]);
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].pos.len(), 6 * 3 * 2);
        let right = q[0].pos.iter().filter(|v| v[2] < 0.0).count();
        assert_eq!(right, 6 * 3);
        assert!(q[0].pos.iter().all(|v| (v[1] - PIPE_LIFT).abs() < 0.11 && v[2].abs() <= 0.5 * PIPE_LAT + 1e-5));
    }
}

pub const ARM_NAMES: [&str; 20] = ["arml", "armr", "arms", "ferarms", "braarms", "frarm", "frarm2", "frarm3", "drvarms", "eagarm", "eagarms", "coparms", "lotarms", "honarms", "300arms", "115arms", "312arms", "b24arms", "t1garm2", "t81arms"];
pub const HAND_NAMES: [&str; 13] = ["fehand", "brhand", "bmhand", "eahand", "cohand", "lohand", "handho", "300hnd", "115hnd", "312hnd", "b24hnd", "t1ghn3", "t81hn3"];
pub const SHOULDER: (f32, f32, f32, f32) = (-0.56, 0.10, 0.26, 1.2);

pub fn arm_ends(parts: &[Part], side: f32) -> Option<(Vec3, Vec3)> {
    let pts: Vec<Vec3> = parts.iter().flat_map(|p| p.pos.iter()).filter(|v| v[2] * side > 0.0).map(|v| Vec3::from(*v)).collect();
    if pts.len() < 3 { return None; }
    let c = pts.iter().fold(Vec3::ZERO, |a, b| a + *b) / pts.len() as f32;
    let mut cov = [[0.0f64; 3]; 3];
    for q in &pts { let d = *q - c; let d = [d.x as f64, d.y as f64, d.z as f64]; for a in 0..3 { for b in 0..3 { cov[a][b] += d[a] * d[b]; } } }
    let (val, vec) = crate::sleeve::eigen_sym(cov);
    let big = (0..3).max_by(|a, b| val[*a].partial_cmp(&val[*b]).unwrap()).unwrap();
    let ax = Vec3::new(vec[0][big] as f32, vec[1][big] as f32, vec[2][big] as f32);
    let pr: Vec<f32> = pts.iter().map(|p| (*p - c).dot(ax)).collect();
    let (lo, hi) = (pr.iter().cloned().fold(f32::MAX, f32::min), pr.iter().cloned().fold(f32::MIN, f32::max));
    let (a, b) = (c + ax * lo, c + ax * hi);
    Some(if a.y <= b.y { (a, b) } else { (b, a) })
}

pub fn lay_along(p: &mut Part, w: Vec3, e: Vec3, h: Vec3, s: Vec3, thick: f32) {
    use bevy::math::Mat3;
    let a = w - e; let la = a.length(); let a = a / la;
    let b = h - s; let lb = b.length(); let b = b / lb;
    let x = a.cross(b); let cth = a.dot(b); let sx = x.length();
    let k = Mat3::from_cols(Vec3::new(0.0, x.z, -x.y), Vec3::new(-x.z, 0.0, x.x), Vec3::new(x.y, -x.x, 0.0));
    let r = if sx < 1e-9 { if cth > 0.0 { Mat3::IDENTITY } else { -Mat3::IDENTITY } } else { Mat3::IDENTITY + k + k * k * ((1.0 - cth) / (sx * sx)) };
    let outer = Mat3::from_cols(a * a.x, a * a.y, a * a.z);
    let l = r * (Mat3::IDENTITY * thick + outer * (lb / la - thick));
    let ln = l.inverse().transpose();
    for i in 0..p.pos.len() {
        let q = l * (Vec3::from(p.pos[i]) - w) + h;
        p.pos[i] = q.to_array();
        let n = ln * Vec3::from(p.nrm[i]);
        let ln_ = n.length();
        p.nrm[i] = if ln_ > 0.0 { (n / ln_).to_array() } else { n.to_array() };
    }
}

pub fn lay_arms(arms: &[Part]) -> Vec<Part> {
    let mut out = Vec::new();
    for side in [-1.0f32, 1.0] {
        let Some((w, e)) = arm_ends(arms, side) else { continue };
        let s = Vec3::new(w.x + SHOULDER.0, w.y + SHOULDER.1, side * SHOULDER.2);
        for p in arms {
            let mut q = Part { tex: p.tex.clone(), ..Default::default() };
            for t in 0..p.pos.len() / 3 {
                let r = 3 * t..3 * t + 3;
                let zs = p.pos[r.start][2] + p.pos[r.start + 1][2] + p.pos[r.start + 2][2];
                if zs * side <= 0.0 { continue; }
                for i in r { q.pos.push(p.pos[i]); q.nrm.push(p.nrm[i]); q.uv.push(p.uv[i]); q.col.push(p.col[i]); }
            }
            if q.pos.is_empty() { continue; }
            lay_along(&mut q, w, e, w, s, SHOULDER.3);
            out.push(q);
        }
    }
    out
}

pub fn parked_groups(chassis: &str) -> Vec<i64> {
    match chassis.to_lowercase().as_str() {
        "eagle" => vec![29108, 39200], "brabham" => vec![34672, 50040], "cooper" => vec![30048, 41624], "lotus" => vec![27288, 39792], "honda" => vec![24724, 33472],
        "ferrari" => vec![25992, 35864],
        _ => vec![],
    }
}

pub fn ai_axles(wheelspec: &[(f32, f32, bool, f32, f32); 4], off: [f32; 3]) -> Part {
    let zh = wheelspec.iter().map(|w| w.1).sum::<f32>() / 4.0;
    let mut p = Part { tex: "axlelot".into(), ..Default::default() };
    for (wx, wz, front, r, _) in wheelspec {
        if *front { continue; }
        let zs = (wz - zh).signum();
        let (zi, zo) = (zh + 0.16 * zs, wz - zs * 0.05);
        rod(&mut p, Vec3::new(wx - off[0], r + AXLE_Y - off[1], zi), Vec3::new(wx - off[0], r + AXLE_Y - off[1], zo), AXLE_R, (0.84, 0.02));
    }
    p
}

#[cfg(test)]
mod ai_tests {
    use super::*;
    #[test]
    fn an_arm_is_laid_from_the_shoulder_to_the_wrist_on_its_own_side() {
        let mut p = Part { tex: "arms".into(), ..Default::default() };
        for (x, y) in [(0.0f32, 0.0f32), (0.1, 0.0), (0.0, 0.5), (0.1, 0.0), (0.1, 0.5), (0.0, 0.5)] { p.pos.push([x, y, 0.3]); p.nrm.push([0.0, 0.0, 1.0]); p.uv.push([0.0, 0.0]); p.col.push([1.0; 3]); }
        let laid = lay_arms(&[p]);
        assert_eq!(laid.len(), 1);
        let hi = laid[0].pos.iter().fold([f32::MIN; 3], |a, v| [a[0].max(v[0]), a[1].max(v[1]), a[2].max(v[2])]);
        let lo = laid[0].pos.iter().fold([f32::MAX; 3], |a, v| [a[0].min(v[0]), a[1].min(v[1]), a[2].min(v[2])]);
        assert!(lo[0] < -0.4 && hi[1] < 0.3 && hi[2] > 0.0, "{lo:?} {hi:?}");
    }
    #[test]
    fn the_axles_run_from_the_gearbox_to_each_rear_hub() {
        let ws = [(1.0, -0.76, true, 0.31, 0.12), (1.0, 0.76, true, 0.31, 0.12), (-1.4, -0.77, false, 0.34, 0.17), (-1.4, 0.77, false, 0.34, 0.17)];
        let p = ai_axles(&ws, [-0.5, 0.3, 0.0]);
        let zmax = p.pos.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!((zmax - 0.72).abs() < 0.03, "{zmax}");
        assert!(p.pos.iter().all(|v| (v[0] + 0.9).abs() < 0.03));
    }
}
