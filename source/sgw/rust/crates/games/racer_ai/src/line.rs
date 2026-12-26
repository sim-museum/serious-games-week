// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{jmod, wrap_pi, atan2, cos, sin};

#[derive(Clone, Debug)]
pub struct Line {
    pub s: Vec<f64>, pub x: Vec<f64>, pub y: Vec<f64>, pub z: Vec<f64>, pub th: Vec<f64>, pub k: Vec<f64>, pub rl: Vec<f64>,
    pub total: f64,
    pub pose_lerp: bool, pub segment_tangent: bool, pub catmull_tangent: bool, pub tangent_span: i64,
    pub steer: Option<(Vec<f64>, Vec<f64>, Vec<f64>, f64)>,
}

#[inline]
fn crom(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let t2 = t * t; let t3 = t2 * t;
    0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

impl Line {
    pub fn locate(&self, sq: f64) -> (usize, f64) {
        let sq = jmod(sq, self.total);
        let n = self.s.len();
        let last = self.s.partition_point(|&v| v <= sq);
        let i = last.clamp(1, n) - 1;
        let send = if i == n - 1 { self.total } else { self.s[i + 1] };
        let f = (sq - self.s[i]) / crate::max(send - self.s[i], 1e-6);
        (i, f)
    }
    pub fn curv_at(&self, s: f64) -> f64 {
        let (i, f) = self.locate(s); let j = (i + 1) % self.k.len();
        self.k[i] * (1.0 - f) + self.k[j] * f
    }
    pub fn racelane(&self, s: f64) -> f64 {
        let (i, f) = self.locate(s); let n = self.rl.len(); let j = (i + 1) % n;
        if self.pose_lerp { self.rl[i] * (1.0 - f) + self.rl[j] * f } else {
            let h = (i + n - 1) % n; let k = (j + 1) % n;
            crom(self.rl[h], self.rl[i], self.rl[j], self.rl[k], f)
        }
    }
    pub fn pose_at(&self, s: f64, lane: f64) -> (f64, f64, f64, f64) {
        let (i, f) = self.locate(s); let n = self.x.len(); let j = (i + 1) % n;
        let (x, z, y);
        if self.pose_lerp {
            x = self.x[i] * (1.0 - f) + self.x[j] * f; z = self.z[i] * (1.0 - f) + self.z[j] * f; y = self.y[i] * (1.0 - f) + self.y[j] * f;
        } else {
            let h = (i + n - 1) % n; let k = (j + 1) % n;
            x = crom(self.x[h], self.x[i], self.x[j], self.x[k], f);
            z = crom(self.z[h], self.z[i], self.z[j], self.z[k], f);
            y = crom(self.y[h], self.y[i], self.y[j], self.y[k], f);
        }
        let span = self.tangent_span;
        let th = if self.segment_tangent || span <= 0 {
            self.th[i] + f * wrap_pi(self.th[j] - self.th[i])
        } else if self.catmull_tangent {
            panic!("pose_at: the Catmull tangent is not ported");
        } else {
            let ni = n as i64;
            let idx = |q: usize, d: i64| -> usize { ((q as i64 + d).rem_euclid(ni)) as usize };
            let a = idx(i, -span); let b = idx(i, span); let a2 = idx(j, -span); let b2 = idx(j, span);
            let tha = atan2(self.z[b] - self.z[a], self.x[b] - self.x[a]);
            let thb = atan2(self.z[b2] - self.z[a2], self.x[b2] - self.x[a2]);
            tha + f * wrap_pi(thb - tha)
        };
        (x + lane * (-sin(th)), y, z + lane * cos(th), th)
    }
    pub fn steer_at(&self, s: f64) -> (f64, f64) {
        let Some((lane, wt, kk, ds)) = &self.steer else { return (self.racelane(s), self.curv_at(s)) };
        let n = lane.len() as i64; let u = jmod(s, self.total) / ds; let i = u.floor() as i64; let f = u - i as f64;
        let a = i.rem_euclid(n) as usize; let b = (i + 1).rem_euclid(n) as usize;
        if !(wt[a] > 0.0 || wt[b] > 0.0) { return (self.racelane(s), self.curv_at(s)); }
        (lane[a] * (1.0 - f) + lane[b] * f, kk[a] * (1.0 - f) + kk[b] * f)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BuildOpts { pub spacing: f64, pub halfwidth: f64, pub soft_band: bool, pub soft_knee: f64, pub jog_smooth: bool }
impl Default for BuildOpts {
    fn default() -> Self { BuildOpts { spacing: 3.0, halfwidth: 3.0, soft_band: true, soft_knee: 0.7, jog_smooth: true } }
}

pub fn build_line(pts: &[(f64, f64)], ground: &dyn Fn(f64, f64) -> f64, o: &BuildOpts) -> Line {
    let spacing = o.spacing; let m = pts.len();
    let mut cum = vec![0.0; m + 1];
    for i in 0..m { let b = pts[(i + 1) % m]; cum[i + 1] = cum[i] + crate::hypot(b.0 - pts[i].0, b.1 - pts[i].1); }
    let total = cum[m]; let nfine = crate::max(m as f64, crate::rint(total / spacing) as f64) as usize;
    let mut fine = Vec::with_capacity(nfine);
    for k in 1..=nfine {
        let d = (k - 1) as f64 / nfine as f64 * total;
        let last = cum.partition_point(|&v| v <= d);
        let j = last.clamp(1, m);
        let f = (d - cum[j - 1]) / crate::max(cum[j] - cum[j - 1], 1e-9);
        let a = pts[j - 1]; let b = pts[j % m];
        fine.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f));
    }
    let n = fine.len();
    let x: Vec<f64> = fine.iter().map(|p| p.0).collect(); let z: Vec<f64> = fine.iter().map(|p| p.1).collect();
    let mut s = vec![0.0; n];
    for i in 1..n { s[i] = s[i - 1] + crate::hypot(x[i] - x[i - 1], z[i] - z[i - 1]); }
    let th: Vec<f64> = (0..n).map(|i| atan2(z[(i + 1) % n] - z[i], x[(i + 1) % n] - x[i])).collect();
    let mut k0 = vec![0.0; n];
    for i in 0..n {
        let j = (i + 1) % n; let ds = crate::max(if j == 0 { s[n - 1] - s[i] } else { s[j] - s[i] }, 0.5);
        k0[i] = wrap_pi(th[j] - th[i]).abs() / ds;
    }
    let (mut bx, mut bz) = (x.clone(), z.clone());
    let wrap = |k: i64| -> usize { (k - 1).rem_euclid(n as i64) as usize };
    if o.jog_smooth {
        let w = crate::max(1.0, crate::rint(24.0 / spacing) as f64) as i64; let kk = w;
        for i in 1..=n as i64 {
            let p = |q: i64| { let u = wrap(q); (x[u], z[u]) };
            let (a1, a2, b1, b2) = (p(i - 2 * w), p(i - w), p(i + w), p(i + 2 * w));
            if !(wrap_pi(atan2(b2.1 - b1.1, b2.0 - b1.0) - atan2(a2.1 - a1.1, a2.0 - a1.0)).abs() < 0.12) { continue; }
            let (mut ax, mut az) = (0.0, 0.0);
            for d in -kk..=kk { let u = wrap(i + d); ax += x[u]; az += z[u]; }
            bx[(i - 1) as usize] = ax / (2 * kk + 1) as f64; bz[(i - 1) as usize] = az / (2 * kk + 1) as f64;
        }
    }
    let (mut rx, mut rz) = (bx.clone(), bz.clone());
    let nx: Vec<f64> = th.iter().map(|&t| -sin(t)).collect(); let nz: Vec<f64> = th.iter().map(|&t| cos(t)).collect();
    let hwk: Vec<f64> = k0.iter().map(|&k| o.halfwidth * (1.0 - 0.5 * crate::clamp((k - 0.018) / 0.045, 0.0, 1.0))).collect();
    let mut hw = vec![0.0; n];
    for i in 1..=n as i64 { let mut a = 0.0; for d in -3..=3 { a += hwk[wrap(i + d)]; } hw[(i - 1) as usize] = a / 7.0; }
    for _ in 0..600 {
        for i in 0..n {
            let p = (i + n - 1) % n; let q = (i + 1) % n;
            let mx = 0.5 * (rx[p] + rx[q]); let mz = 0.5 * (rz[p] + rz[q]);
            rx[i] += 0.25 * (mx - rx[i]); rz[i] += 0.25 * (mz - rz[i]);
            let offraw = (rx[i] - bx[i]) * nx[i] + (rz[i] - bz[i]) * nz[i];
            let off = if o.soft_band {
                let a = o.soft_knee * hw[i];
                if offraw.abs() <= a { offraw } else {
                    crate::jsign(offraw) * (a + (hw[i] - a) * racer_phys::jmath::expo::tanh((offraw.abs() - a) / crate::max(hw[i] - a, 1e-6)))
                }
            } else { crate::clamp(offraw, -hw[i], hw[i]) };
            rx[i] = bx[i] + off * nx[i]; rz[i] = bz[i] + off * nz[i];
        }
    }
    let rlg: Vec<f64> = (0..n).map(|i| (rx[i] - x[i]) * nx[i] + (rz[i] - z[i]) * nz[i]).collect();
    let mut kg = vec![0.0; n];
    for i in 0..n {
        let j = (i + 1) % n; let ds = crate::max(crate::hypot(rx[j] - rx[i], rz[j] - rz[i]), 0.5);
        let pv = (i + n - 1) % n;
        kg[i] = wrap_pi(atan2(rz[j] - rz[i], rx[j] - rx[i]) - atan2(rz[i] - rz[pv], rx[i] - rx[pv])).abs() / ds;
    }
    let vp: Vec<f64> = kg.iter().map(|&k| (8.0 / crate::max(k, 1e-3)).sqrt()).collect();
    let w = crate::max(1.0, crate::rint(22.0 / spacing) as f64) as i64;
    let mut sh = vec![0.0; n];
    for i in 1..=n as i64 {
        let iu = (i - 1) as usize;
        if !(kg[iu] > 1.0 / 130.0) { continue; }
        let trend = vp[wrap(i + w)] - vp[wrap(i - w)];
        sh[iu] = crate::clamp(trend * 0.18, -2.5, 2.5);
    }
    let mut shs = vec![0.0; n];
    for i in 1..=n as i64 { let mut a = 0.0; for d in -w..=w { a += sh[wrap(i + d)]; } shs[(i - 1) as usize] = a / (2 * w + 1) as f64; }
    let di = |arr: &[f64], p: f64| -> f64 {
        let p = jmod(p - 1.0, n as f64) + 1.0; let lo = p.floor() as i64; let f = p - lo as f64;
        let lo = (lo - 1).rem_euclid(n as i64) + 1; let hi = lo % n as i64 + 1;
        arr[(lo - 1) as usize] * (1.0 - f) + arr[(hi - 1) as usize] * f
    };
    let rl: Vec<f64> = (0..n).map(|i| di(&rlg, (i + 1) as f64 - shs[i] / spacing)).collect();
    let rx: Vec<f64> = (0..n).map(|i| x[i] + rl[i] * nx[i]).collect(); let rz: Vec<f64> = (0..n).map(|i| z[i] + rl[i] * nz[i]).collect();
    let thr: Vec<f64> = (0..n).map(|i| atan2(rz[(i + 1) % n] - rz[i], rx[(i + 1) % n] - rx[i])).collect();
    let kr: Vec<f64> = (0..n).map(|i| { let j = (i + 1) % n; wrap_pi(thr[j] - thr[i]).abs() / crate::max(crate::hypot(rx[j] - rx[i], rz[j] - rz[i]), 0.5) }).collect();
    let kap: Vec<f64> = (1..=n as i64).map(|i| { let mut a = 0.0; for d in -2..=2 { a += kr[wrap(i + d)]; } a / 5.0 }).collect();
    let y: Vec<f64> = (0..n).map(|i| { let h = ground(x[i], z[i]); if h.is_finite() { h } else { 0.0 } }).collect();
    let total = s[n - 1] + crate::hypot(x[0] - x[n - 1], z[0] - z[n - 1]);
    Line { s, x, y, z, th, k: kap, rl, total, pose_lerp: false, segment_tangent: false, catmull_tangent: false, tangent_span: 3, steer: None }
}

pub fn rail_from_aligned(aligned: &[(f64, f64)], ground: &dyn Fn(f64, f64) -> f64) -> Line {
    let (d, _) = racer_data::trackbuild::defold(aligned, true);
    let dj = racer_data::trackbuild::dejog(&d, true);
    build_line(&dj, ground, &BuildOpts::default())
}

pub fn rigid_refit(a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let n = a.len().min(b.len()); let nf = n as f64;
    let sum = |f: &dyn Fn(usize) -> f64| { let mut t = 0.0; for k in 0..n { t += f(k); } t };
    let ax = sum(&|k| a[k].0) / nf; let az = sum(&|k| a[k].1) / nf;
    let bx = sum(&|k| b[k].0) / nf; let bz = sum(&|k| b[k].1) / nf;
    let sxx = sum(&|k| (a[k].0 - ax) * (b[k].0 - bx) + (a[k].1 - az) * (b[k].1 - bz));
    let sxy = sum(&|k| (a[k].0 - ax) * (b[k].1 - bz) - (a[k].1 - az) * (b[k].0 - bx));
    let saa = sum(&|k| (a[k].0 - ax).powi(2) + (a[k].1 - az).powi(2));
    let th = atan2(sxy, sxx); let sc = crate::hypot(sxx, sxy) / saa;
    a.iter().map(|p| (bx + sc * (cos(th) * (p.0 - ax) - sin(th) * (p.1 - az)), bz + sc * (sin(th) * (p.0 - ax) + cos(th) * (p.1 - az)))).collect()
}

pub fn gcr(v: &[f64], s: f64, total: f64) -> f64 {
    let n = v.len() as i64; let u = jmod(s, total) / (total / n as f64); let i = u.floor(); let t = u - i; let i = (i as i64).rem_euclid(n) + 1;
    let g = |k: i64| v[(crate::mod1(k, n) - 1) as usize];
    let (p0, p1, p2, p3) = (g(i - 1), g(i), g(i + 1), g(i + 2));
    0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t.powi(2) + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t.powi(3))
}

pub fn reframe(l: &Line, cr: &[f64], gr: &[f64], sgn: f64, a0: &[(f64, f64)], aligned: &[(f64, f64)], rf_b: f64, rf_h: f64, rf_r: f64) -> Line {
    reframe_w(l, cr, gr, sgn, a0, aligned, rf_b, rf_h, rf_r).0
}

pub fn reframe_w(l: &Line, cr: &[f64], gr: &[f64], sgn: f64, a0: &[(f64, f64)], aligned: &[(f64, f64)], rf_b: f64, rf_h: f64, rf_r: f64) -> (Line, Option<Vec<f64>>) {
    let n = l.x.len(); let ni = n as i64; let total = l.total;
    let at = |k: i64| (crate::mod1(k, ni) - 1) as usize;
    let mut b = vec![0.0; n];
    for k in 1..=ni {
        let (km, kp) = (at(k - 3), at(k + 3)); let ku = (k - 1) as usize;
        let cr_ = (l.x[ku] - l.x[km]) * (l.z[kp] - l.z[ku]) - (l.z[ku] - l.z[km]) * (l.x[kp] - l.x[ku]);
        let dd = crate::hypot(l.x[ku] - l.x[km], l.z[ku] - l.z[km]) * crate::hypot(l.x[kp] - l.x[ku], l.z[kp] - l.z[ku]) * crate::hypot(l.x[kp] - l.x[km], l.z[kp] - l.z[km]);
        let kc = if dd > 1e-9 { 2.0 * cr_ / dd } else { 0.0 };
        b[ku] = (gcr(cr, l.s[ku], total) * kc).abs();
    }
    let bad: Vec<usize> = (0..n).filter(|&k| b[k] > rf_b).collect();
    if bad.is_empty() { return (l.clone(), None); }
    let mut w = vec![0.0f64; n];
    for k in 0..n { for &j in &bad {
        let mut d = (l.s[k] - l.s[j]).abs(); d = crate::min(d, total - d);
        let v = if d <= rf_h { 1.0 } else if d <= rf_h + rf_r { 0.5 + 0.5 * cos(std::f64::consts::PI * (d - rf_h) / rf_r) } else { 0.0 };
        w[k] = crate::max(w[k], v);
    } }
    let a = rigid_refit(a0, aligned); let na = a.len();
    let mut sa = vec![0.0; na];
    for k in 1..na { sa[k] = sa[k - 1] + crate::hypot(a[k].0 - a[k - 1].0, a[k].1 - a[k - 1].1); }
    let len_a = sa[na - 1] + crate::hypot(a[0].0 - a[na - 1].0, a[0].1 - a[na - 1].1);
    let nrec = gr.len();
    let gp: Vec<(f64, f64)> = (0..nrec).map(|i0| {
        let t = i0 as f64 / nrec as f64 * len_a;
        let k = sa.partition_point(|&v| v <= t).clamp(1, na); let ku = k - 1; let ju = k % na;
        let f = (t - sa[ku]) / crate::max((if ju == 0 { len_a } else { sa[ju] }) - sa[ku], 1e-6);
        let px = a[ku].0 + (a[ju].0 - a[ku].0) * f; let pz = a[ku].1 + (a[ju].1 - a[ku].1) * f;
        let (tx, tz) = (a[ju].0 - a[ku].0, a[ju].1 - a[ku].1); let tl = crate::max(crate::hypot(tx, tz), 1e-9);
        let d = sgn * gr[i0];
        (px - tz / tl * d, pz + tx / tl * d)
    }).collect();
    let ga = |s: f64| -> (f64, f64) {
        let u = jmod(s, total) / total * nrec as f64; let i = u.floor(); let t = u - i; let i = (i as i64).rem_euclid(nrec as i64) + 1;
        let g = |k: i64| gp[(crate::mod1(k, nrec as i64) - 1) as usize];
        let q = [g(i - 1), g(i), g(i + 1), g(i + 2)];
        let c = |a: f64, b: f64, cc: f64, d: f64| 0.5 * ((2.0 * b) + (-a + cc) * t + (2.0 * a - 5.0 * b + 4.0 * cc - d) * t.powi(2) + (-a + 3.0 * b - 3.0 * cc + d) * t.powi(3));
        (c(q[0].0, q[1].0, q[2].0, q[3].0), c(q[0].1, q[1].1, q[2].1, q[3].1))
    };
    let (mut rx, mut rz) = (l.x.clone(), l.z.clone());
    for k in 0..n { if w[k] > 0.0 { let q = ga(l.s[k]); rx[k] = (1.0 - w[k]) * l.x[k] + w[k] * q.0; rz[k] = (1.0 - w[k]) * l.z[k] + w[k] * q.1; } }
    let mut rth = l.th.clone();
    for k in 1..=ni { let ku = (k - 1) as usize; if w[ku] > 0.0 { let (km, kp) = (at(k - 1), at(k + 1)); rth[ku] = atan2(rz[kp] - rz[km], rx[kp] - rx[km]); } }
    let mut l2 = Line { x: rx, z: rz, th: rth, k: l.k.clone(), rl: l.rl.clone(), ..l.clone() };
    for k in 0..n { l2.rl[k] = (1.0 - w[k]) * l.rl[k]; }
    for k in 0..n {
        if !(w[k] > 0.0) { continue; }
        let p = |ds: f64| l2.pose_at(l.s[k] + ds, l2.racelane(l.s[k] + ds));
        let (pa, pq, pc) = (p(-5.0), p(0.0), p(5.0));
        let cr_ = (pq.0 - pa.0) * (pc.2 - pq.2) - (pq.2 - pa.2) * (pc.0 - pq.0);
        let dd = crate::hypot(pq.0 - pa.0, pq.2 - pa.2) * crate::hypot(pc.0 - pq.0, pc.2 - pq.2) * crate::hypot(pc.0 - pa.0, pc.2 - pa.2);
        let kap = if dd > 1e-9 { (2.0 * cr_ / dd).abs() } else { 0.0 };
        l2.k[k] = (1.0 - w[k]) * l.k[k] + w[k] * kap;
    }
    (l2, Some(w))
}
