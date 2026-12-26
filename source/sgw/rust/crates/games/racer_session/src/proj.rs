// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::line::Line;
use racer_ai::{clamp, cos, hypot, jmod, sin};

const HINTW: i64 = 12;

#[inline] fn crp(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let t2 = t * t; let t3 = t2 * t;
    0.5 * (2.0 * p1 + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}
#[inline] fn crv(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * ((-p0 + p2) + 2.0 * t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + 3.0 * t * t * (-p0 + 3.0 * p1 - 3.0 * p2 + p3))
}
#[inline] fn cra(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * (2.0 * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + 6.0 * t * (-p0 + 3.0 * p1 - 3.0 * p2 + p3))
}

#[inline] fn m1(i: i64, n: i64) -> usize { (i.rem_euclid(n) + 1) as usize }

pub fn project(l: &Line, x: f64, z: f64, hint: Option<f64>) -> (f64, f64) {
    let n = l.x.len() as i64;
    let (mut bi, mut bd, mut edge) = (0usize, f64::INFINITY, false);
    if let Some(h) = hint {
        if n > 2 * HINTW + 2 {
            let v = jmod(h, l.total);
            let last = l.s.partition_point(|&e| e <= v) as i64;
            let i0 = last.clamp(1, n);
            for d in -HINTW..=HINTW {
                let i = m1(i0 - 1 + d, n);
                let (a, b) = (l.x[i - 1] - x, l.z[i - 1] - z);
                let dd = a * a + b * b;
                if dd < bd { bd = dd; bi = i; edge = d.abs() == HINTW; }
            }
        }
    }
    if bi == 0 || edge {
        bd = f64::INFINITY;
        for i in 1..=n as usize {
            let (a, b) = (l.x[i - 1] - x, l.z[i - 1] - z);
            let d = a * a + b * b;
            if d < bd { bd = d; bi = i; }
        }
    }
    let prv = m1(bi as i64 - 2, n);
    let (mut seg, mut t) = {
        let (a, b, az, bz) = (l.x[prv - 1], l.x[bi - 1], l.z[prv - 1], l.z[bi - 1]);
        let l2 = (b - a) * (b - a) + (bz - az) * (bz - az);
        let tb = if l2 < 1e-9 { 1.0 } else { clamp(((x - a) * (b - a) + (z - az) * (bz - az)) / l2, 0.0, 1.0) };
        if tb > 0.999 { (bi, 0.0) } else { (prv, tb) }
    };
    for _ in 0..3 {
        let (h, j, k) = (m1(seg as i64 - 2, n), m1(seg as i64, n), m1(seg as i64 + 1, n));
        let (ax, bx, cx, dx) = (l.x[h - 1], l.x[seg - 1], l.x[j - 1], l.x[k - 1]);
        let (az, bz, cz, dz) = (l.z[h - 1], l.z[seg - 1], l.z[j - 1], l.z[k - 1]);
        let ex = crp(ax, bx, cx, dx, t) - x; let ez = crp(az, bz, cz, dz, t) - z;
        let v1x = crv(ax, bx, cx, dx, t); let v1z = crv(az, bz, cz, dz, t);
        let a2x = cra(ax, bx, cx, dx, t); let a2z = cra(az, bz, cz, dz, t);
        let g1 = ex * v1x + ez * v1z;
        let g2 = v1x * v1x + v1z * v1z + ex * a2x + ez * a2z;
        if g2 <= 1e-9 { break; }
        let st = clamp(-g1 / g2, -0.5, 0.5);
        t += st;
        if t < 0.0 { seg = m1(seg as i64 - 2, n); t += 1.0; } else if t > 1.0 { seg = m1(seg as i64, n); t -= 1.0; }
        if st.abs() < 1e-6 { break; }
    }
    t = clamp(t, 0.0, 1.0);
    let (h, j, k) = (m1(seg as i64 - 2, n), m1(seg as i64, n), m1(seg as i64 + 1, n));
    let fx = crp(l.x[h - 1], l.x[seg - 1], l.x[j - 1], l.x[k - 1], t);
    let fz = crp(l.z[h - 1], l.z[seg - 1], l.z[j - 1], l.z[k - 1], t);
    let tx = crv(l.x[h - 1], l.x[seg - 1], l.x[j - 1], l.x[k - 1], t);
    let tz = crv(l.z[h - 1], l.z[seg - 1], l.z[j - 1], l.z[k - 1], t);
    let tl = hypot(tx, tz);
    let (nx, nz) = if tl < 1e-9 { (-sin(l.th[seg - 1]), cos(l.th[seg - 1])) } else { (-tz / tl, tx / tl) };
    let lat = (x - fx) * nx + (z - fz) * nz;
    let s2 = if j == 1 { l.total } else { l.s[j - 1] };
    (jmod(l.s[seg - 1] + t * (s2 - l.s[seg - 1]), l.total), lat)
}
