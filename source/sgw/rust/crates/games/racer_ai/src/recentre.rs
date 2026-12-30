// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, max};
use racer_data::trihat::TriangleHAT;
use racer_phys::jmath::expo::exp;

fn hyp(x: f64, y: f64) -> f64 { crate::hypot(x, y) }

pub fn recentre_on_road(cl0: &[(f64, f64)], hat: &TriangleHAT, passes: usize) -> Vec<(f64, f64)> {
    let (reach, step, frac, cap) = (14.0, 0.5, 1.0, 4.0);
    let n = cl0.len(); let mut cl = cl0.to_vec();
    let on = |x: f64, z: f64| hat.hat3d(x, z, f64::INFINITY).2;
    for _ in 0..passes {
        let nrm = |c: &[(f64, f64)], i: usize| { let q = c[(i + 1) % n]; let r = c[(i + n - 1) % n]; let (tx, ty) = (q.0 - r.0, q.1 - r.1); let tl = hyp(tx, ty); if tl < 1e-6 { (0.0, 0.0) } else { (-ty / tl, tx / tl) } };
        let mut raw = vec![0.0; n];
        for i in 0..n {
            let p = cl[i]; let (nx, ny) = nrm(&cl, i);
            if nx == 0.0 && ny == 0.0 { continue; }
            if on(p.0, p.1) {
                let mut hi = 0.0; while hi < reach && on(p.0 + nx * (hi + step), p.1 + ny * (hi + step)) { hi += step; }
                let mut lo = 0.0; while lo < reach && on(p.0 - nx * (lo + step), p.1 - ny * (lo + step)) { lo += step; }
                raw[i] = clamp(frac * (hi - lo) / 2.0, -cap, cap);
            } else {
                let mut hit = 0.0; let mut k = 1.0;
                loop {
                    let d = k * step; if d > reach { break; }
                    if on(p.0 + nx * d, p.1 + ny * d) { hit = d; break; } else if on(p.0 - nx * d, p.1 - ny * d) { hit = -d; break; }
                    k += 1.0;
                }
                raw[i] = clamp(hit, -cap, cap);
            }
        }
        let mut sm = vec![0.0; n]; let w = 3i64;
        for i in 0..n { let mut a = 0.0; for d in -w..=w { a += raw[((i as i64 + d).rem_euclid(n as i64)) as usize]; } sm[i] = a / (2 * w + 1) as f64; }
        let new: Vec<(f64, f64)> = (0..n).map(|i| { let p = cl[i]; let (nx, ny) = nrm(&cl, i); (p.0 + nx * sm[i], p.1 + ny * sm[i]) }).collect();
        cl = new;
        if sm.iter().fold(0.0f64, |m, v| max(m, v.abs())) < 0.3 { break; }
    }
    cl
}

pub fn smooth_recentre(a0: &[(f64, f64)], a1: &[(f64, f64)], hat: &TriangleHAT) -> Vec<(f64, f64)> {
    let n = a0.len().min(a1.len()); if n < 16 { return a1.to_vec(); }
    let mut dx: Vec<f64> = (0..n).map(|k| a1[k].0 - a0[k].0).collect(); let mut dz: Vec<f64> = (0..n).map(|k| a1[k].1 - a0[k].1).collect();
    let at = |k: i64| ((k - 1).rem_euclid(n as i64)) as usize;
    let med = |v: &[f64]| -> Vec<f64> { (1..=n as i64).map(|k| { let mut w: Vec<f64> = (-3..=3).map(|d| v[at(k + d)]).collect(); w.sort_by(|a, b| a.partial_cmp(b).unwrap()); w[3] }).collect() };
    let mut gw: Vec<f64> = (-4..=4).map(|d| exp(-0.5 * ((d as f64 / 1.5) * (d as f64 / 1.5)))).collect();
    let gsum = { let mut v = gw[0] + gw[1]; for x in &gw[2..] { v += *x; } v }; for g in gw.iter_mut() { *g /= gsum; }
    let gau = |v: &[f64]| -> Vec<f64> { (1..=n as i64).map(|k| { let mut a = gw[0] * v[at(k - 4)]; for d in -3..=4i64 { a += gw[(d + 4) as usize] * v[at(k + d)]; } a }).collect() };
    let (thr, w) = (1.0, 15i64);
    let onr = |x: f64, z: f64| hat.hat3d(x, z, f64::INFINITY).2;
    {
        let medw = |v: &[f64], k: i64| { let mut s: Vec<f64> = (-w..=w).map(|d| v[at(k + d)]).collect(); s.sort_by(|a, b| a.partial_cmp(b).unwrap()); s[w as usize] };
        let tx: Vec<f64> = (1..=n as i64).map(|k| medw(&dx, k)).collect(); let tz: Vec<f64> = (1..=n as i64).map(|k| medw(&dz, k)).collect();
        let mut bad: Vec<bool> = (0..n).map(|k| hyp(dx[k] - tx[k], dz[k] - tz[k]) > thr).collect();
        let (any, all) = (|b: &[bool]| b.iter().any(|x| *x), |b: &[bool]| b.iter().all(|x| *x));
        if any(&bad) && !all(&bad) {
            for k0 in 1..=n as i64 {
                if !(bad[at(k0)] && !bad[at(k0 - 1)]) { continue; }
                let mut run: Vec<usize> = vec![]; let mut k = k0;
                while bad[at(k)] && run.len() <= n { run.push(at(k)); k += 1; }
                let ok = run.len() <= 20 && run.iter().all(|&q| {
                    let j = at(q as i64 + 2); let (ux, uz) = (a0[j].0 - a0[q].0, a0[j].1 - a0[q].1); let ul = max(hyp(ux, uz), 1e-9);
                    let (nx, nz) = (-uz / ul, ux / ul); let (cx, cz) = (a0[q].0 + tx[q], a0[q].1 + tz[q]);
                    onr(cx, cz) && onr(cx + 2.5 * nx, cz + 2.5 * nz) && onr(cx - 2.5 * nx, cz - 2.5 * nz)
                });
                if !ok { for &q in &run { bad[q] = false; } }
            }
        }
        if any(&bad) && !all(&bad) {
            for k in 1..=n as i64 {
                if !bad[at(k)] { continue; }
                let mut i = k; while bad[at(i)] { i -= 1; }
                let mut j = k; while bad[at(j)] { j += 1; }
                let u = (k - i) as f64 / (j - i) as f64; let (i, j) = (at(i), at(j));
                let ku = at(k);
                dx[ku] = dx[i] + (dx[j] - dx[i]) * u; dz[ku] = dz[i] + (dz[j] - dz[i]) * u;
            }
        }
    }
    let (mx, mz) = (med(&dx), med(&dz)); let (sx, sz) = (gau(&mx), gau(&mz));
    (0..n).map(|k| (a0[k].0 + sx[k], a0[k].1 + sz[k])).collect()
}
