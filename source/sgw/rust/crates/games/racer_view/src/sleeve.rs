// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::meshbuild::Part;
use bevy::math::{Mat3, Quat, Vec3};

pub const SHOULDER: Vec3 = Vec3::new(0.05, -0.20, 0.40);
pub const ARM_THICK: f32 = 0.85;
pub const CUFF_INTO: (f32, f32) = (0.14, 0.04);
pub const CUFF_LOCK_DEG: (f32, f32) = (15.0, 60.0);

#[derive(Clone, Debug)]
pub struct Sleeve {
    pub side: f32,
    pub part: Part,
    pub w: Vec3,
    pub e: Vec3,
    pub nf: Vec3,
    pub cuff: Vec3,
    pub nref: Vec3,
    pub shoulder: Vec3,
    pub thick: f32,
    pub into: (f32, f32),
    pub roll_wheel: bool,
    pub fc: Vec3,
    pub bent: bool,
    pub arm: ArmSpec,
}

#[derive(Clone, Copy, Debug)]
pub struct ArmSpec { pub into_max: f32, pub wrist_max: f32, pub upper: f32, pub fore: f32, pub into: f32, pub ezmax: f32, pub baggy: f32, pub strip_r: (f32, f32), pub pole: Vec3 }
impl Default for ArmSpec {
    fn default() -> Self { ArmSpec { into_max: f32::INFINITY, wrist_max: WRIST_MAX, upper: UPPER_ARM, fore: FOREARM, into: BENT_INTO, ezmax: ELBOW_ZMAX, baggy: BAGGY_R, strip_r: STRIP_R, pole: ELBOW_POLE } }
}

pub fn strip_radii(p: &Part, w: Vec3, e: Vec3) -> (f32, f32) {
    let ax = e - w;
    let inv = 1.0 / ax.length_squared();
    let (mut a, mut na, mut b, mut nb) = (0.0f32, 0, 0.0f32, 0);
    for v in &p.pos {
        let v = Vec3::from(*v);
        let t = (v - w).dot(ax) * inv;
        let r = (v - (w + ax * t)).length();
        if t < 0.1 { a += r; na += 1; } else if t > 0.9 { b += r; nb += 1; }
    }
    (a / na.max(1) as f32, b / nb.max(1) as f32)
}

pub fn eigen_sym(a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut m = a;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let (mut p, mut q, mut big) = (0, 1, 0.0);
        for i in 0..3 { for j in i + 1..3 { if m[i][j].abs() > big { big = m[i][j].abs(); p = i; q = j; } } }
        if big < 1e-14 { break; }
        let t = if m[p][q] == 0.0 { 0.0 } else { let tau = (m[q][q] - m[p][p]) / (2.0 * m[p][q]); tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt()) };
        let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
        for k in 0..3 { let (a1, a2) = (m[k][p], m[k][q]); m[k][p] = c * a1 - s * a2; m[k][q] = s * a1 + c * a2; }
        for k in 0..3 { let (a1, a2) = (m[p][k], m[q][k]); m[p][k] = c * a1 - s * a2; m[q][k] = s * a1 + c * a2; }
        for k in 0..3 { let (a1, a2) = (v[k][p], v[k][q]); v[k][p] = c * a1 - s * a2; v[k][q] = s * a1 + c * a2; }
    }
    ([m[0][0], m[1][1], m[2][2]], v)
}

fn col(v: &[[f64; 3]; 3], j: usize) -> Vec3 { Vec3::new(v[0][j] as f32, v[1][j] as f32, v[2][j] as f32) }

pub fn sleeve_ends(p: &Part) -> Option<(Vec3, Vec3, Vec3)> {
    if p.pos.is_empty() { return None; }
    let pts: Vec<Vec3> = p.pos.iter().map(|v| Vec3::from(*v)).collect();
    let c = pts.iter().fold(Vec3::ZERO, |a, b| a + *b) / pts.len() as f32;
    let mut cov = [[0.0f64; 3]; 3];
    for q in &pts { let d = *q - c; let d = [d.x as f64, d.y as f64, d.z as f64]; for a in 0..3 { for b in 0..3 { cov[a][b] += d[a] * d[b]; } } }
    let (val, vec) = eigen_sym(cov);
    let mut order = [0usize, 1, 2];
    order.sort_by(|a, b| val[*a].partial_cmp(&val[*b]).unwrap());
    let (ax, mut nf) = (col(&vec, order[2]), col(&vec, order[0]));
    let mut sn = Vec3::ZERO;
    for t in 0..p.pos.len() / 3 {
        let r = 3 * t..3 * t + 3;
        let um = (p.uv[r.start][0] + p.uv[r.start + 1][0] + p.uv[r.start + 2][0]) / 3.0;
        if !(0.44..=0.56).contains(&um) { continue; }
        let e1 = pts[r.start + 1] - pts[r.start];
        let e2 = pts[r.start + 2] - pts[r.start];
        let mut n = e1.cross(e2);
        let fc = (pts[r.start] + pts[r.start + 1] + pts[r.start + 2]) / 3.0;
        if n.dot(fc - c) < 0.0 { n = -n; }
        sn += n;
    }
    if sn.length_squared() > 1e-12 { nf = sn.normalize(); }
    let pr: Vec<f32> = pts.iter().map(|q| (*q - c).dot(ax)).collect();
    let (lo, hi) = (pr.iter().cloned().fold(f32::INFINITY, f32::min), pr.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    let (a, b) = (c + ax * lo, c + ax * hi);
    Some(if a.y <= b.y { (a, b, nf) } else { (b, a, nf) })
}

pub fn sleeve_mat(w: Vec3, e: Vec3, h: Vec3, s: Vec3, nf: Vec3, target: Option<Vec3>, thick: f32) -> (Mat3, Vec3, Mat3) {
    let a = (w - e).normalize();
    let la = (w - e).length();
    let bv = h - s;
    let lb = bv.length();
    let b = bv / lb;
    let v = a.cross(b);
    let cth = a.dot(b);
    let sv = v.length();
    let k = Mat3::from_cols(Vec3::new(0.0, v.z, -v.y), Vec3::new(-v.z, 0.0, v.x), Vec3::new(v.y, -v.x, 0.0));
    let mut r = if sv < 1e-9 { if cth > 0.0 { Mat3::IDENTITY } else { -Mat3::IDENTITY } } else { Mat3::IDENTITY + k + k * k * ((1.0 - cth) / (sv * sv)) };
    let aat = Mat3::from_cols(a * a.x, a * a.y, a * a.z);
    let sx = Mat3::IDENTITY * thick + aat * (lb / la - thick);
    let mut n1 = r * nf;
    n1 -= b * n1.dot(b);
    let mut d = target.unwrap_or_else(|| Vec3::new(0.095, 0.40, 0.0) - (h + s) / 2.0);
    d -= b * d.dot(b);
    if n1.length() > 1e-6 && d.length() > 1e-6 {
        let (n1, d) = (n1.normalize(), d.normalize());
        let phi = b.dot(n1.cross(d)).atan2(n1.dot(d));
        r = Mat3::from_quat(Quat::from_axis_angle(b, phi)) * r;
    }
    let l = r * sx;
    (l, h - l * w, r)
}

impl Sleeve {
    pub fn new(side: f32, part: Part, cuff: Vec3) -> Option<Sleeve> { Sleeve::new_with(side, part, cuff, SHOULDER, ARM_THICK) }
    pub fn new_with(side: f32, part: Part, cuff: Vec3, shoulder: Vec3, thick: f32) -> Option<Sleeve> {
        let (w, e, nf) = sleeve_ends(&part)?;
        let s = Vec3::new(shoulder.x, shoulder.y, side * shoulder.z);
        let (_, _, r0) = sleeve_mat(w, e, cuff, s, nf, None, thick);
        Some(Sleeve { side, part, w, e, nf, cuff, nref: r0 * nf, shoulder, thick, into: CUFF_INTO, roll_wheel: false, fc: cuff, bent: false, arm: ArmSpec::default() })
    }

    pub fn pose(&self, wheel: f32, axis: Vec3, center: Vec3) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
        let s = Vec3::new(self.shoulder.x, self.shoulder.y, self.side * self.shoulder.z);
        let q = Quat::from_axis_angle(axis, wheel);
        let mut h = center + q * (self.cuff - center);
        let wa = wheel.abs();
        let t = ((wa - CUFF_LOCK_DEG.0.to_radians()) / (CUFF_LOCK_DEG.1 - CUFF_LOCK_DEG.0).to_radians()).clamp(0.0, 1.0);
        let into = self.into.0 + t * (self.into.1 - self.into.0);
        let d = h - s;
        if d.length() > 1e-6 { h += into * d.normalize(); }
        let (l, t, r) = sleeve_mat(self.w, self.e, h, s, self.nf, Some(if self.roll_wheel { q * self.nref } else { self.nref }), self.thick);
        let pos = self.part.pos.iter().map(|p| (l * Vec3::from(*p) + t).to_array()).collect();
        let nrm = self.part.nrm.iter().map(|n| (r * Vec3::from(*n)).to_array()).collect();
        (pos, nrm)
    }
}

pub fn grip_julia() -> bool { static B: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *B.get_or_init(|| std::env::var_os("RV_GRIP_JULIA").is_some_and(|v| v != "0")) }
pub const GRIP_CLOCK_DEG: f32 = 90.0;
pub const BENT_SHOULDER: Vec3 = Vec3::new(0.22, 0.10, 0.21);
pub const UPPER_ARM: f32 = 0.31;
pub const FOREARM: f32 = 0.26;
pub const BENT_INTO: f32 = 0.06;
pub const BAGGY_R: f32 = 0.060;
pub const STRIP_R: (f32, f32) = (0.030, 0.071);
pub const WRIST_MAX: f32 = 1.3;
pub const ELBOW_ZMAX: f32 = 0.19;
pub const ELBOW_POLE: Vec3 = Vec3::new(-0.3, -1.0, 0.8);

pub fn elbow(s: Vec3, h: Vec3, lu: f32, lf: f32, pole: Vec3) -> (Vec3, f32, f32) {
    let d = h - s;
    let dist = d.length().max(1e-6);
    let k = (dist / (lu + lf) / 0.999).max(1.0);
    let (lu, lf) = (lu * k, lf * k);
    let u = d / dist;
    let a = (lu * lu - lf * lf + dist * dist) / (2.0 * dist);
    let hgt = (lu * lu - a * a).max(0.0).sqrt();
    let mut p = pole - u * pole.dot(u);
    if p.length() < 1e-6 { p = Vec3::NEG_Y - u * Vec3::NEG_Y.dot(u); }
    (s + u * a + p.normalize() * hgt, lu, lf)
}

impl Sleeve {
    pub fn pose_arm(&self, wheel: f32, axis: Vec3, center: Vec3) -> (Vec<[f32; 3]>, Vec<[f32; 3]>, Quat) {
        let s = Vec3::new(self.shoulder.x, self.shoulder.y, self.side * self.shoulder.z);
        let q = Quat::from_axis_angle(axis, wheel);
        let fc_b = center + q * (self.fc - center);
        let v0 = self.cuff - self.fc;
        let pole = Vec3::new(self.arm.pole.x, self.arm.pole.y, self.side * self.arm.pole.z).normalize();
        let mut r = Quat::IDENTITY;
        let mut want_deg = 0.0f32;
        let mut sol = (Vec3::ZERO, Vec3::ZERO, self.arm.upper, self.arm.fore);
        for _ in 0..4 {
            let cuff_b = fc_b + q * (r * v0);
            let dir = (fc_b - cuff_b).normalize_or_zero();
            let h = cuff_b + (self.arm.into + 0.06 * (r.to_axis_angle().1 / 0.9).min(1.0)).min(self.arm.into_max) * dir;
            let (mut el, mut lu, mut lf) = elbow(s, h, self.arm.upper, self.arm.fore, pole);
            for pz in [0.4f32, 0.0, -0.4, -0.8] { if el.z.abs() <= self.arm.ezmax { break; } (el, lu, lf) = elbow(s, h, self.arm.upper, self.arm.fore, Vec3::new(self.arm.pole.x, self.arm.pole.y, self.side * pz).normalize()); }
            sol = (h, el, lu, lf);
            let want = q.inverse() * (el - cuff_b).normalize_or_zero();
            let full = Quat::from_rotation_arc(v0.normalize_or_zero(), want);
            let (ax, ang) = full.to_axis_angle();
            want_deg = ang.to_degrees();
            r = Quat::from_axis_angle(ax, ang.min(self.arm.wrist_max));
        }
        let (h, el, lu, lf) = sol;
        if std::env::var_os("RV_ARMS_DEBUG").is_some() { eprintln!("arms: side {} wheel {:.0} deg: elbow ({:.3}, {:.3}, {:.3}) wrist ({:.3}, {:.3}, {:.3}) bones {lu:.3}+{lf:.3} glove turn {:.0} deg wanted {:.0}", self.side, wheel.to_degrees(), el.x, el.y, el.z, h.x, h.y, h.z, r.to_axis_angle().1.to_degrees(), want_deg); }
        let te = lf / (lf + lu);
        let m = self.w + te * (self.e - self.w);
        let tgt = Some(if self.roll_wheel { q * self.nref } else { self.nref });
        let (l1, t1, r1) = sleeve_mat(self.w, m, h, el, self.nf, tgt, self.thick);
        let (l2, t2, r2) = sleeve_mat(m, self.e, el, s, self.nf, tgt, self.thick);
        let ax = self.e - self.w;
        let inv = 1.0 / ax.length_squared();
        let band = 0.15;
        let n = self.part.pos.len();
        let (mut pos, mut nrm) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for (p, nn) in self.part.pos.iter().zip(&self.part.nrm) {
            let (p, nn) = (Vec3::from(*p), Vec3::from(*nn));
            let t = ((p - self.w).dot(ax) * inv).clamp(0.0, 1.0);
            let on = self.w + ax * ((p - self.w).dot(ax) * inv);
            let p = on + (p - on) * (self.arm.baggy / (self.arm.strip_r.0 + (self.arm.strip_r.1 - self.arm.strip_r.0) * t));
            let x = ((t - (te - band)) / (2.0 * band)).clamp(0.0, 1.0);
            let wt = x * x * (3.0 - 2.0 * x);
            pos.push(((l1 * p + t1).lerp(l2 * p + t2, wt)).to_array());
            nrm.push(((r1 * nn).lerp(r2 * nn, wt).normalize_or_zero()).to_array());
        }
        if std::env::var_os("RV_ARMS_DEBUG").is_some() {
            let zm = pos.iter().map(|p: &[f32; 3]| p[2].abs()).fold(0.0f32, f32::max);
            let ze = pos.iter().filter(|p| (Vec3::from(**p) - el).length() < 0.12).map(|p| p[2].abs()).fold(0.0f32, f32::max);
            eprintln!("arms: side {} sleeve max |z| {zm:.3}, within 12 cm of the elbow {ze:.3} (elbow z {:.3})", self.side, el.z.abs());
        }
        (pos, nrm, r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elbow_keeps_both_bone_lengths_and_points_down() {
        let (s, h) = (Vec3::new(0.0, 0.0, 0.4), Vec3::new(0.45, 0.1, 0.2));
        let (e, lu, lf) = elbow(s, h, 0.33, 0.27, Vec3::new(0.0, -1.0, 0.5).normalize());
        assert!(((e - s).length() - lu).abs() < 1e-4 && ((h - e).length() - lf).abs() < 1e-4);
        assert!(e.y < (s.y + h.y) / 2.0);
        let (e2, lu2, lf2) = elbow(s, Vec3::new(2.0, 0.0, 0.4), 0.33, 0.27, Vec3::NEG_Y);
        assert!(lu2 > 0.33 && ((e2 - s).length() - lu2).abs() < 1e-3 && lf2 > 0.27);
    }

    fn strip(side: f32) -> Part {
        let mut p = Part { tex: "lotarms".into(), ..Default::default() };
        let (a, b) = (Vec3::new(0.0, 0.0, side * 0.3), Vec3::new(0.5, 0.5, side * 0.3));
        let w = Vec3::new(0.0, 0.0, 0.05);
        let q = [a - w, a + w, b + w, b - w];
        for i in [0, 1, 2, 0, 2, 3] { p.pos.push(q[i].to_array()); p.nrm.push([0.0, 1.0, 0.0]); p.col.push([1.0; 3]); }
        for u in [0.4, 0.6, 0.6, 0.4, 0.6, 0.4] { p.uv.push([u, 0.0]); }
        p
    }

    #[test]
    fn jacobi_finds_the_long_axis() {
        let (val, vec) = eigen_sym([[4.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 2.0]]);
        let m = val.iter().cloned().fold(0.0, f64::max);
        assert!((m - 4.0).abs() < 1e-9);
        let j = val.iter().position(|v| (*v - 4.0).abs() < 1e-9).unwrap();
        assert!((vec[0][j].abs() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn jacobi_solves_a_full_matrix() {
        let a = [[2.0, 1.0, 0.5], [1.0, 3.0, 0.2], [0.5, 0.2, 1.0]];
        let (val, vec) = eigen_sym(a);
        for j in 0..3 {
            for i in 0..3 {
                let av: f64 = (0..3).map(|k| a[i][k] * vec[k][j]).sum();
                assert!((av - val[j] * vec[i][j]).abs() < 1e-9, "col {j} row {i}");
            }
        }
    }

    #[test]
    fn sleeve_ends_are_the_axis_ends_the_wrist_the_lower() {
        let (w, e, _) = sleeve_ends(&strip(1.0)).unwrap();
        assert!(w.y < e.y, "{w:?} {e:?}");
        assert!(((e - w).length() - 0.5 * 2f32.sqrt()).abs() < 0.02, "{}", (e - w).length());
    }

    #[test]
    fn a_laid_sleeve_runs_from_the_cuff_to_the_shoulder() {
        let cuff = Vec3::new(0.7, 0.3, 0.2);
        let sl = Sleeve::new(1.0, strip(1.0), cuff).unwrap();
        let (pos, nrm) = sl.pose(0.0, Vec3::X, Vec3::new(0.75, 0.22, 0.03));
        assert_eq!(pos.len(), nrm.len());
        let s = Vec3::new(SHOULDER.x, SHOULDER.y, SHOULDER.z);
        let into = cuff + 0.14 * (cuff - s).normalize();
        let near = |p: Vec3| pos.iter().map(|q| (Vec3::from(*q) - p).length()).fold(f32::INFINITY, f32::min);
        assert!(near(s) < 0.06 && near(into) < 0.06, "shoulder {} cuff {}", near(s), near(into));
        let along = |q: Vec3| (q - s).dot((into - s).normalize());
        let len = (into - s).length();
        assert!(pos.iter().all(|q| (-0.01..len + 0.01).contains(&along(Vec3::from(*q)))));
    }

    #[test]
    fn the_far_end_stays_on_the_shoulder_as_the_wheel_turns() {
        let sl = Sleeve::new(-1.0, strip(-1.0), Vec3::new(0.7, 0.3, -0.2)).unwrap();
        let c = Vec3::new(0.75, 0.22, 0.03);
        let s = Vec3::new(SHOULDER.x, SHOULDER.y, -SHOULDER.z);
        for wa in [0.0f32, 1.0, -1.2, 2.4] {
            let (pos, _) = sl.pose(wa, Vec3::X, c);
            let d = pos.iter().map(|q| (Vec3::from(*q) - s).length()).fold(f32::INFINITY, f32::min);
            assert!(d < 0.06, "wheel {wa}: {d}");
        }
    }
}

pub fn cuff_point(fist: &[[f32; 3]], shoulder: Vec3) -> Option<Vec3> {
    if fist.is_empty() { return None; }
    let q: Vec<Vec3> = fist.iter().map(|v| Vec3::from(*v)).collect();
    let c = q.iter().fold(Vec3::ZERO, |a, b| a + *b) / q.len() as f32;
    let d = (shoulder - c).normalize_or_zero();
    let pr: Vec<f32> = q.iter().map(|p| (*p - c).dot(d)).collect();
    let (lo, hi) = (pr.iter().cloned().fold(f32::INFINITY, f32::min), pr.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    let sel: Vec<Vec3> = q.iter().zip(&pr).filter(|(_, p)| **p >= hi - 0.25 * (hi - lo)).map(|(v, _)| *v).collect();
    Some(sel.iter().fold(Vec3::ZERO, |a, b| a + *b) / sel.len() as f32)
}

pub fn fan_centre(added: &[[f32; 3]]) -> Option<(usize, Vec3)> {
    let mut m: std::collections::HashMap<(i32, i32, i32), (usize, Vec3)> = Default::default();
    for v in added { let e = m.entry(((v[0] * 10000.0).round() as i32, (v[1] * 10000.0).round() as i32, (v[2] * 10000.0).round() as i32)).or_insert((0, Vec3::from(*v))); e.0 += 1; }
    m.into_values().filter(|e| e.0 >= 3).max_by(|a, b| a.0.cmp(&b.0).then(a.1.x.partial_cmp(&b.1.x).unwrap_or(std::cmp::Ordering::Equal)))
}

pub fn glove_cap(p: &mut Part) -> usize {
    let n = p.pos.len() / 3;
    if n == 0 { return 0; }
    let key = |v: [f32; 3]| ((v[0] * 1000.0).round() as i32, (v[1] * 1000.0).round() as i32, (v[2] * 1000.0).round() as i32);
    let mut ids = std::collections::HashMap::new();
    let mut pos: Vec<Vec3> = vec![];
    let mut vid = |v: [f32; 3]| *ids.entry(key(v)).or_insert_with(|| { pos.push(Vec3::from(v)); pos.len() - 1 });
    let tri: Vec<[usize; 3]> = (0..n).map(|t| [vid(p.pos[3 * t]), vid(p.pos[3 * t + 1]), vid(p.pos[3 * t + 2])]).collect();
    let mut cnt: std::collections::BTreeMap<(usize, usize), i32> = Default::default();
    for [a, b, c] in &tri { for (x, y) in [(*a, *b), (*b, *c), (*c, *a)] { if x == y { continue; } *cnt.entry((x.min(y), x.max(y))).or_insert(0) += 1; } }
    let bnd: Vec<(usize, usize)> = cnt.iter().filter(|(_, k)| **k == 1).map(|(e, _)| *e).collect();
    if bnd.is_empty() { return 0; }
    let area = |t: usize| (Vec3::from(p.pos[3 * t + 1]) - Vec3::from(p.pos[3 * t])).cross(Vec3::from(p.pos[3 * t + 2]) - Vec3::from(p.pos[3 * t])).length();
    let tb = (0..n).max_by(|a, b| area(*a).partial_cmp(&area(*b)).unwrap()).unwrap();
    let uv = [(p.uv[3 * tb][0] + p.uv[3 * tb + 1][0] + p.uv[3 * tb + 2][0]) / 3.0, (p.uv[3 * tb][1] + p.uv[3 * tb + 1][1] + p.uv[3 * tb + 2][1]) / 3.0];
    let col = p.col[3 * tb];
    let hc = pos.iter().fold(Vec3::ZERO, |a, b| a + *b) / pos.len() as f32;
    let wn = (Vec3::from(p.pos[3 * tb + 1]) - Vec3::from(p.pos[3 * tb])).cross(Vec3::from(p.pos[3 * tb + 2]) - Vec3::from(p.pos[3 * tb]));
    let rhr = wn.dot(Vec3::from(p.nrm[3 * tb])) >= 0.0;
    let mut adj: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for (a, b) in &bnd { adj.entry(*a).or_default().push(*b); adj.entry(*b).or_default().push(*a); }
    let mut used: std::collections::BTreeSet<(usize, usize)> = Default::default();
    let mm = |a: usize, b: usize| (a.min(b), a.max(b));
    let mut ncap = 0;
    for (p0, q0) in &bnd {
        if used.contains(&mm(*p0, *q0)) { continue; }
        let mut lp = vec![*p0]; let (mut prev, mut cur) = (*p0, *q0);
        used.insert(mm(*p0, *q0));
        while cur != *p0 && lp.len() < 64 {
            lp.push(cur);
            let Some(w) = adj[&cur].iter().copied().find(|w| *w != prev && !used.contains(&mm(cur, *w))) else { break };
            used.insert(mm(cur, w)); prev = cur; cur = w;
        }
        if !(cur == *p0 && lp.len() >= 3) { continue; }
        let c = lp.iter().fold(Vec3::ZERO, |a, i| a + pos[*i]) / lp.len() as f32;
        let mut nw = Vec3::ZERO;
        for j in 0..lp.len() { let (a, b) = (pos[lp[j]], pos[lp[(j + 1) % lp.len()]]); nw += Vec3::new((a.y - b.y) * (a.z + b.z), (a.z - b.z) * (a.x + b.x), (a.x - b.x) * (a.y + b.y)); }
        if nw.length() < 1e-9 { continue; }
        let mut nw = nw.normalize();
        if nw.dot(c - hc) < 0.0 { lp.reverse(); nw = -nw; }
        if !rhr { lp.reverse(); }
        for j in 0..lp.len() {
            let (a, b) = (pos[lp[j]], pos[lp[(j + 1) % lp.len()]]);
            for q in [c, a, b] { p.pos.push(q.to_array()); p.nrm.push(nw.to_array()); p.uv.push(uv); p.col.push(col); }
        }
        ncap += 1;
    }
    ncap
}

pub const ARM55_R: (f32, f32) = (0.045, 0.06);

pub fn round_arm(part: &Part) -> Option<Part> {
    if part.pos.len() < 6 { return None; }
    let pts: Vec<Vec3> = part.pos.iter().map(|v| Vec3::from(*v)).collect();
    let c = pts.iter().fold(Vec3::ZERO, |a, b| a + *b) / pts.len() as f32;
    let mut cov = [[0.0f64; 3]; 3];
    for q in &pts { let d = *q - c; let d = [d.x as f64, d.y as f64, d.z as f64]; for a in 0..3 { for b in 0..3 { cov[a][b] += d[a] * d[b]; } } }
    let (val, vec) = eigen_sym(cov);
    let mut order = [0usize, 1, 2];
    order.sort_by(|a, b| val[*a].partial_cmp(&val[*b]).unwrap());
    let (ax, b1) = (col(&vec, order[2]), col(&vec, order[1]));
    let b2 = ax.cross(b1);
    let t: Vec<f32> = pts.iter().map(|q| (*q - c).dot(ax)).collect();
    let (t0, t1) = (t.iter().cloned().fold(f32::INFINITY, f32::min), t.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    let l = t1 - t0;
    if l <= 0.05 { return None; }
    let (r0, r1) = if t0 * ax.y <= t1 * ax.y { ARM55_R } else { (ARM55_R.1, ARM55_R.0) };
    let (nseg, nlen, v0, v1) = (12usize, 6usize, 0.03f32, 0.58f32);
    let ring = |j: usize, k: usize| {
        let f = j as f32 / nlen as f32;
        let phi = std::f32::consts::TAU * k as f32 / nseg as f32;
        let n = phi.cos() * b1 + phi.sin() * b2;
        (c + (t0 + f * l) * ax + (r0 + f * (r1 - r0)) * n, n, k as f32 / nseg as f32, v0 + f * (v1 - v0))
    };
    let mut out = Part { tex: part.tex.clone(), ..Default::default() };
    let colr = part.col[0];
    let mut put = |q: (Vec3, Vec3, f32, f32)| { out.pos.push(q.0.to_array()); out.nrm.push(q.1.to_array()); out.uv.push([q.2, q.3]); out.col.push(colr); };
    for j in 0..nlen { for k in 0..nseg {
        let (a, b, cq, d) = (ring(j, k), ring(j, k + 1), ring(j + 1, k + 1), ring(j + 1, k));
        for q in [a, b, d, b, cq, d] { put(q); }
    } }
    Some(out)
}
