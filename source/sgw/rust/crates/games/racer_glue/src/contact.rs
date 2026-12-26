// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, cos, hypot, jsign, max, min, sin};

pub const CAR_M: f64 = 617.0;
pub const CAR_IZZ: f64 = 890.0;
pub const CAR_E: f64 = 0.12;
pub const CAR_MU: f64 = 0.4;
pub const CAR_IYY: f64 = 850.0;
pub const CAR_IXX: f64 = 120.0;
pub const CAR_HCG: f64 = 0.30;
pub const NOSE_H: f64 = 0.18;
pub const BODY_H: f64 = 0.30;
pub const TREAD_MU: f64 = 0.15;
pub const TYRE_MU: f64 = 1.0;
pub const TYRE_E: f64 = 0.2;
pub const CAR_BOUND_D: f64 = 3.8 + 0.8;
pub const CONTACT_DT: f64 = 1.0 / 60.0;
pub const CAR_HALF_L: f64 = 2.0;
pub const CAR_HALF_W: f64 = 0.9;

pub type Part = (f64, f64, f64, f64, bool);
pub const CAR_PARTS: [Part; 5] = [
    (0.105, 0.0, 1.755, 0.35, false),
    (1.314, 0.75, 0.300, 0.110, true), (1.314, -0.75, 0.300, 0.110, true),
    (-1.096, 0.75, 0.334, 0.150, true), (-1.096, -0.75, 0.334, 0.150, true),
];
type P2 = (f64, f64);
type Quad = [P2; 4];

pub fn carrad(th: f64, ux: f64, uz: f64) -> f64 {
    hypot(CAR_HALF_L * (cos(th) * ux + sin(th) * uz), CAR_HALF_W * (-sin(th) * ux + cos(th) * uz))
}
pub fn contact_d(dx: f64, dz: f64, d: f64, ta: f64, tb: f64) -> f64 { carrad(ta, dx / d, dz / d) + carrad(tb, dx / d, dz / d) }

fn part_corners(x: f64, z: f64, th: f64, p: &Part, m: f64) -> Quad {
    let c = cos(th); let s = sin(th);
    let px = x + p.0 * c - p.1 * s; let pz = z + p.0 * s + p.1 * c;
    let ax = (c * (p.2 + m), s * (p.2 + m)); let ay = (-s * (p.3 + m), c * (p.3 + m));
    [(px + ax.0 + ay.0, pz + ax.1 + ay.1), (px + ax.0 - ay.0, pz + ax.1 - ay.1),
     (px - ax.0 - ay.0, pz - ax.1 - ay.1), (px - ax.0 + ay.0, pz - ax.1 + ay.1)]
}
fn sum4(q: &Quad, k: usize) -> f64 { let f = |p: &P2| if k == 0 { p.0 } else { p.1 }; ((f(&q[0]) + f(&q[1])) + f(&q[2])) + f(&q[3]) }

fn sat(p: &Quad, q: &Quad) -> Option<(f64, f64, f64)> {
    let mut best = f64::INFINITY; let mut bn = (0.0, 0.0);
    for r in [p, q] {
        for k in 0..2 {
            let ex = r[k + 1].0 - r[k].0; let ez = r[k + 1].1 - r[k].1; let l = hypot(ex, ez);
            if l < 1e-9 { continue; }
            let nx = -ez / l; let nz = ex / l;
            let (mut pmin, mut pmax, mut qmin, mut qmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            for v in p { let d = v.0 * nx + v.1 * nz; pmin = min(pmin, d); pmax = max(pmax, d); }
            for v in q { let d = v.0 * nx + v.1 * nz; qmin = min(qmin, d); qmax = max(qmax, d); }
            let o = min(pmax, qmax) - max(pmin, qmin);
            if o <= 0.0 { return None; }
            if o < best {
                best = o;
                let cp = (sum4(p, 0) - sum4(q, 0)) * nx + (sum4(p, 1) - sum4(q, 1)) * nz;
                bn = if cp > 0.0 { (-nx, -nz) } else { (nx, nz) };
            }
        }
    }
    Some((best, bn.0, bn.1))
}
fn inrect(v: &P2, t: &Quad) -> bool {
    let (mut pos, mut neg) = (false, false);
    for k in 0..4 {
        let a = t[k]; let b = t[(k + 1) % 4];
        let c = (b.0 - a.0) * (v.1 - a.1) - (b.1 - a.1) * (v.0 - a.0);
        if c > 0.0 { pos = true; }
        if c < 0.0 { neg = true; }
    }
    !(pos && neg)
}

#[derive(Clone, Copy, Debug)]
pub struct Geom { pub cx: f64, pub cz: f64, pub nx: f64, pub nz: f64, pub overlap: f64, pub tyre: bool, pub pa: Part, pub pb: Part }

pub fn car_contact_geom(ax: f64, az: f64, tha: f64, bx: f64, bz: f64, thb: f64, margin: f64) -> Option<Geom> {
    let mut best: Option<Geom> = None;
    for pa in &CAR_PARTS {
        let p = part_corners(ax, az, tha, pa, margin / 2.0);
        for pb in &CAR_PARTS {
            let q = part_corners(bx, bz, thb, pb, margin / 2.0);
            let Some(r) = sat(&p, &q) else { continue };
            if !(best.is_none() || r.0 > best.unwrap().overlap) { continue; }
            let (mut sx, mut sz, mut n) = (0.0, 0.0, 0i64);
            for (s, t) in [(&p, &q), (&q, &p)] { for v in s { if inrect(v, t) { sx += v.0; sz += v.1; n += 1; } } }
            let (cpx, cpz) = if n == 0 { ((sum4(&p, 0) + sum4(&q, 0)) / 8.0, (sum4(&p, 1) + sum4(&q, 1)) / 8.0) } else { (sx / n as f64, sz / n as f64) };
            best = Some(Geom { cx: cpx, cz: cpz, nx: r.1, nz: r.2, overlap: r.0, tyre: pa.4 || pb.4, pa: *pa, pb: *pb });
        }
    }
    best
}

pub type Impulse = [f64; 7];

#[allow(clippy::too_many_arguments)]
pub fn car_contact_impulse(px: f64, pz: f64, th: f64, pvx: f64, pvz: f64, r: f64, qx: f64, qz: f64, avx: f64, avz: f64,
                           thb: f64, rb: f64, b_fixed: bool) -> Option<Impulse> {
    let margin = clamp(hypot(pvx - avx, pvz - avz) * CONTACT_DT, 0.02, 0.8);
    let g = car_contact_geom(px, pz, th, qx, qz, thb, margin)?;
    let (cx, cz, nx, nz, ov, tyre, pa, pb) = (g.cx, g.cz, g.nx, g.nz, g.overlap, g.tyre, g.pa, g.pb);
    let depth = ov - margin;
    let rx = cx - px; let rz = cz - pz; let sx = cx - qx; let sz = cz - qz;
    let vcx = (pvx - r * rz) - (avx - rb * sz); let vcz = (pvz + r * rx) - (avz + rb * sx);
    let vn = vcx * nx + vcz * nz;
    let ra = rx * nz - rz * nx; let rbn = sx * nz - sz * nx;
    let meff = if b_fixed { 1.0 / (1.0 / CAR_M + ra * ra / CAR_IZZ) } else { 1.0 / (2.0 / CAR_M + ra * ra / CAR_IZZ + rbn * rbn / CAR_IZZ) };
    let jn;
    if depth > 0.02 {
        let vsep = min(10.0 * depth, 3.0);
        if vn + vsep <= 0.0 { return None; }
        jn = (vn + vsep) * meff;
    } else {
        let vgap = max(-depth, 0.0) / CONTACT_DT;
        if vn - vgap <= 0.2 { return None; }
        jn = (1.0 + if tyre { TYRE_E } else { CAR_E }) * (vn - vgap) * meff;
    }
    let tx = -nz; let tz = nx; let vt = vcx * tx + vcz * tz;
    let rat = rx * tz - rz * tx; let rbt = sx * tz - sz * tx;
    let mt = if b_fixed { 1.0 / (1.0 / CAR_M + rat * rat / CAR_IZZ) } else { 1.0 / (2.0 / CAR_M + rat * rat / CAR_IZZ + rbt * rbt / CAR_IZZ) };
    let mu = if tyre { TYRE_MU } else { CAR_MU };
    let jt = -jsign(vt) * min(mu * jn, vt.abs() * mt);
    let jx = -jn * nx + jt * tx; let jz = -jn * nz + jt * tz;
    let c = cos(th); let s_ = sin(th);
    let xl = rx * c + rz * s_; let yl = -rx * s_ + rz * c;
    let jxb = jx * c + jz * s_; let jyb = -jx * s_ + jz * c;
    let zc = (if pa.4 { if pa.0 > 0.0 { 0.30 } else { 0.334 } } else if xl > 1.0 { NOSE_H } else { BODY_H }) - CAR_HCG;
    let mut jv = 0.0;
    if pa.4 && pb.4 && TREAD_MU > 0.0 {
        let ua = pvx * c + pvz * s_;
        let cb = cos(thb); let sb = sin(thb); let ub = avx * cb + avz * sb;
        let an = nx * c + nz * s_; let bn = -(nx * cb + nz * sb);
        if an.abs() > 0.7 && bn.abs() > 0.7 {
            let wa = (if an > 0.0 { -1.0 } else { 1.0 }) * ua;
            let wb = (if bn > 0.0 { -1.0 } else { 1.0 }) * ub;
            let slip = wa - wb;
            let mv = 1.0 / (2.0 / CAR_M + xl * xl / CAR_IYY + pb.0 * pb.0 / CAR_IYY);
            jv = -jsign(slip) * min(TREAD_MU * jn, slip.abs() * mv);
        }
    }
    let dq = (xl * jv - zc * jxb) / CAR_IYY;
    let dpp = (yl * jv - zc * jyb) / CAR_IXX;
    Some([jx / CAR_M, jz / CAR_M, (rx * jz - rz * jx) / CAR_IZZ, jn, jv / CAR_M, dpp, dq])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairOut { pub cd: f64, pub state: u8, pub vrel: f64, pub imp: f64 }
pub fn ai_pair(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> PairOut {
    let dx = b.0 - a.0; let dz = b.1 - a.1; let d = hypot(dx, dz);
    let cd = if d < 1e-3 { f64::NAN } else { contact_d(dx, dz, d, a.2, b.2) };
    if d < 1e-3 || d > cd { return PairOut { cd, state: 0, vrel: 0.0, imp: 0.0 }; }
    let nx = dx / d; let nz = dz / d;
    let vrel = (a.3 * cos(a.2) - b.3 * cos(b.2)) * nx + (a.3 * sin(a.2) - b.3 * sin(b.2)) * nz;
    if vrel <= 0.2 { return PairOut { cd, state: 1, vrel, imp: 0.0 }; }
    PairOut { cd, state: 2, vrel, imp: clamp(1.45 * vrel * 280.0 / 560.0, 0.0, 4.0) }
}
