// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::surface::{mod1, TrackSurface};
use crate::trihat::{hypot, Tri, TriangleHAT};
use crate::trk::{jmod, searchsortedlast, TrkAlt};
use racer_phys::jmath::basic::{clamp, max, min, pow2};
use racer_phys::jmath::expo::exp;
use racer_phys::jmath::trig::{atan2, cos, sin};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct MeshTri {
    pub p: [[f32; 3]; 3],
    pub tex: String,
}

const VERTICAL: [&str; 7] = ["wiref_s", "Hayba_s", "Hayba_t", "Hayba_e", "Armco_s", "Armco_t", "Armco_e"];

pub struct HatOpts<'a> {
    pub cell: f64,
    pub exclude: HashSet<String>,
    pub exclude_pred: Option<&'a dyn Fn(&str) -> bool>,
    pub drop_overpass: bool,
    pub over_gap: f64,
    pub road_pred: Option<&'a dyn Fn(&str) -> bool>,
    pub drop_tri: Option<&'a dyn Fn(&MeshTri) -> bool>,
}
impl Default for HatOpts<'_> {
    fn default() -> Self {
        HatOpts { cell: 20.0, exclude: HashSet::new(), exclude_pred: None, drop_overpass: false, over_gap: 2.0, road_pred: None, drop_tri: None }
    }
}

pub fn build_hat(mesh: &[MeshTri], o: &HatOpts) -> Result<TriangleHAT, String> {
    let g = |t: &MeshTri, i: usize| [t.p[i][0] as f64, t.p[i][2] as f64, t.p[i][1] as f64];
    let mut keep = vec![true; mesh.len()];
    for (k, t) in mesh.iter().enumerate() {
        let lt = t.tex.to_lowercase();
        if VERTICAL.contains(&t.tex.as_str()) || o.exclude.contains(&lt) || o.exclude_pred.is_some_and(|f| f(&lt)) {
            keep[k] = false;
        }
        if keep[k] && o.drop_tri.is_some_and(|f| f(t)) {
            keep[k] = false;
        }
    }
    if o.drop_overpass {
        let gc = 12.0f64;
        let mut cen = Vec::with_capacity(mesh.len());
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, t) in mesh.iter().enumerate() {
            let cx = (t.p[0][0] as f64 + t.p[1][0] as f64 + t.p[2][0] as f64) / 3.0;
            let cy = (t.p[0][2] as f64 + t.p[1][2] as f64 + t.p[2][2] as f64) / 3.0;
            let cz = (t.p[0][1] as f64 + t.p[1][1] as f64 + t.p[2][1] as f64) / 3.0;
            cen.push((cx, cy, cz));
            grid.entry(((cx / gc).floor() as i64, (cz / gc).floor() as i64)).or_default().push(k);
        }
        let under_h = |u: &MeshTri, qx: f64, qz: f64| -> Option<f64> {
            let f = |i: usize, j: usize| u.p[i][j] as f64;
            let (ax, az, bx, bz, cx2, cz2) = (f(0, 0), f(0, 1), f(1, 0), f(1, 1), f(2, 0), f(2, 1));
            let d = (bz - cz2) * (ax - cx2) + (cx2 - bx) * (az - cz2);
            if d.abs() < 1e-9 {
                return None;
            }
            let wa = ((bz - cz2) * (qx - cx2) + (cx2 - bx) * (qz - cz2)) / d;
            let wb = ((cz2 - az) * (qx - cx2) + (ax - cx2) * (qz - cz2)) / d;
            let wc = 1.0 - wa - wb;
            if !(wa >= -0.02 && wb >= -0.02 && wc >= -0.02) {
                return None;
            }
            Some(wa * f(0, 2) + wb * f(1, 2) + wc * f(2, 2))
        };
        for k in 0..mesh.len() {
            if !keep[k] {
                continue;
            }
            let (cx, cy, cz) = cen[k];
            let gkey = ((cx / gc).floor() as i64, (cz / gc).floor() as i64);
            let mut dropped = false;
            'outer: for dz in -1..=1 {
                for dx in -1..=1 {
                    let Some(cands) = grid.get(&(gkey.0 + dx, gkey.1 + dz)) else { continue };
                    for &j in cands {
                        if j == k {
                            continue;
                        }
                        if !o.road_pred.map_or(true, |f| f(&mesh[j].tex.to_lowercase())) {
                            continue;
                        }
                        if let Some(h) = under_h(&mesh[j], cx, cz) {
                            if h < cy - o.over_gap {
                                dropped = true;
                                break 'outer;
                            }
                        }
                    }
                }
            }
            if dropped {
                keep[k] = false;
            }
        }
    }
    let mut tris = Vec::new();
    for (k, t) in mesh.iter().enumerate() {
        if keep[k] {
            tris.push(Tri { a: g(t, 0), b: g(t, 1), c: g(t, 2) });
        }
    }
    TriangleHAT::new(tris, o.cell)
}

#[derive(Clone, Debug)]
pub struct SurfaceOpts {
    pub defold: bool,
    pub halfwidth: f64,
    pub spacing: f64,
    pub smooth_passes: i64,
    pub rmin: f64,
    pub rounds: i64,
}
impl Default for SurfaceOpts {
    fn default() -> Self {
        SurfaceOpts { defold: true, halfwidth: 9.0, spacing: 3.0, smooth_passes: 6, rmin: 12.0, rounds: 12 }
    }
}

pub fn defold(cl: &[(f64, f64)], on: bool) -> (Vec<(f64, f64)>, usize) {
    if !on || cl.len() <= 8 {
        return (cl.to_vec(), 0);
    }
    let mut out = cl.to_vec();
    let mut nrm = 0;
    for _ in 0..4 {
        let m = out.len();
        if m <= 8 {
            break;
        }
        let mut keep = vec![true; m];
        for k in 1..=m {
            let a = out[mod1(k as i64 - 1, m) - 1];
            let b = out[k - 1];
            let c = out[mod1(k as i64 + 1, m) - 1];
            let (ax, az, bx, bz) = (b.0 - a.0, b.1 - a.1, c.0 - b.0, c.1 - b.1);
            if ax * bx + az * bz < 0.0 {
                keep[k - 1] = false;
            }
        }
        if keep.iter().all(|&k| k) {
            break;
        }
        out = out.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| *p).collect();
        nrm += m - out.len();
    }
    (out, nrm)
}

pub fn dejog(cl: &[(f64, f64)], on: bool) -> Vec<(f64, f64)> {
    if !on || cl.len() <= 16 {
        return cl.to_vec();
    }
    let pts = cl.to_vec();
    let m = pts.len();
    let mut cum = vec![0.0f64; m + 1];
    for i in 1..=m {
        let (a, b) = (pts[i - 1], pts[mod1(i as i64 + 1, m) - 1]);
        cum[i] = cum[i - 1] + hypot(b.0 - a.0, b.1 - a.1);
    }
    let l = cum[m];
    let st = 2.0f64;
    let ns = (l / st).floor() as i64;
    if ns <= 30 {
        return cl.to_vec();
    }
    let ns = ns as usize;
    let at = |s: f64| -> (f64, f64) {
        let s = jmod(s, l);
        let i = searchsortedlast(&cum, s).clamp(1, m);
        let f = (s - cum[i - 1]) / max(cum[i] - cum[i - 1], 1e-9);
        let (a, b) = (pts[i - 1], pts[mod1(i as i64 + 1, m) - 1]);
        (a.0 + f * (b.0 - a.0), a.1 + f * (b.1 - a.1))
    };
    let p: Vec<(f64, f64)> = (1..=ns).map(|k| at((k - 1) as f64 * st)).collect();
    let pk = |k: i64| p[mod1(k, ns) - 1];
    let hd = |k: i64| {
        let (u, v) = (pk(k + 1), pk(k - 1));
        atan2(u.1 - v.1, u.0 - v.0)
    };
    let deg10 = 10.0 * (std::f64::consts::PI / 180.0);
    let mut jog = vec![false; ns];
    for k in 1..=ns as i64 {
        let (a, b, c) = (pk(k - 2), pk(k), pk(k + 2));
        let cr = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
        let d = hypot(b.0 - a.0, b.1 - a.1) * hypot(c.0 - b.0, c.1 - b.1) * hypot(c.0 - a.0, c.1 - a.1);
        let kappa = if d > 1e-9 { (2.0 * cr / d).abs() } else { 0.0 };
        let mut dh = hd(k + 7) - hd(k - 7);
        dh = atan2(sin(dh), cos(dh));
        if kappa > 0.1 && dh.abs() < deg10 {
            jog[(k - 1) as usize] = true;
        }
    }
    let js: Vec<usize> = (1..=ns).filter(|&k| jog[k - 1]).collect();
    if js.is_empty() {
        return cl.to_vec();
    }
    let w = |s: f64| -> f64 {
        let mut dk = f64::INFINITY;
        for &j in &js {
            let e = (s - (j - 1) as f64 * st).abs();
            dk = min(dk, min(e, l - e));
        }
        if dk <= 6.0 { 1.0 } else if dk <= 12.0 { 1.0 - (dk - 6.0) / 6.0 } else { 0.0 }
    };
    let avg = |s: f64| -> (f64, f64) {
        let q: Vec<(f64, f64)> = (-3..=3).map(|j| at(s + j as f64 * st)).collect();
        let (mut sx, mut sy) = (q[0].0, q[0].1);
        for e in &q[1..] {
            sx += e.0;
            sy += e.1;
        }
        (sx / 7.0, sy / 7.0)
    };
    let mut out = pts.clone();
    for i in 1..=m {
        let wi = w(cum[i - 1]);
        if !(wi > 0.0) {
            continue;
        }
        let a = avg(cum[i - 1]);
        let p0 = pts[i - 1];
        out[i - 1] = (p0.0 + wi * (a.0 - p0.0), p0.1 + wi * (a.1 - p0.1));
    }
    out
}

fn radii(v: &[(f64, f64)]) -> Vec<f64> {
    let m = v.len();
    let mut r = vec![f64::INFINITY; m];
    for k in 1..=m {
        let (a, b, c) = (v[mod1(k as i64 - 1, m) - 1], v[k - 1], v[mod1(k as i64 + 1, m) - 1]);
        let (ax, az, bx, bz) = (b.0 - a.0, b.1 - a.1, c.0 - b.0, c.1 - b.1);
        let (la, lb) = (hypot(ax, az), hypot(bx, bz));
        if la < 1e-6 || lb < 1e-6 {
            continue;
        }
        let dth = atan2(ax * bz - az * bx, ax * bx + az * bz);
        r[k - 1] = if dth.abs() < 1e-9 { f64::INFINITY } else { (la + lb) / 2.0 / dth.abs() };
    }
    r
}

pub fn build_surface(centreline: &[(f64, f64)], hat: &TriangleHAT, o: &SurfaceOpts) -> Result<TrackSurface, String> {
    let (mut cl, _) = defold(centreline, o.defold);
    if o.spacing > 0.0 && cl.len() > 2 {
        let m = cl.len();
        let mut cum = vec![0.0f64; m + 1];
        for i in 1..=m {
            let j = i % m + 1;
            cum[i] = cum[i - 1] + hypot(cl[j - 1].0 - cl[i - 1].0, cl[j - 1].1 - cl[i - 1].1);
        }
        let total = cum[m];
        let nf = ((m / 2) as i64).max((total / o.spacing).round_ties_even() as i64) as usize;
        let mut fine = Vec::with_capacity(nf);
        for k in 1..=nf {
            let d = (k - 1) as f64 / nf as f64 * total;
            let j = searchsortedlast(&cum, d).clamp(1, m);
            let f = (d - cum[j - 1]) / max(cum[j] - cum[j - 1], 1e-9);
            let (a, b) = (cl[j - 1], cl[j % m]);
            fine.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f));
        }
        cl = fine;
    }
    let (passes, lam, rmin, rounds, halo) = (o.smooth_passes, 0.3f64, o.rmin, o.rounds, 3i64);
    if passes > 0 && cl.len() > 8 {
        let r0 = radii(&cl);
        let m = cl.len();
        if r0.iter().filter(|&&x| x < rmin).count() > 0 {
            for _ in 0..rounds {
                let r = radii(&cl);
                let tight: Vec<usize> = (1..=m).filter(|&k| r[k - 1] < rmin).collect();
                if tight.is_empty() {
                    break;
                }
                let mut mask = vec![false; m];
                for &k in &tight {
                    for d in -halo..=halo {
                        mask[mod1(k as i64 + d, m) - 1] = true;
                    }
                }
                for _ in 0..passes {
                    let mut nxt = cl.clone();
                    for k in 1..=m {
                        if !mask[k - 1] {
                            continue;
                        }
                        let (a, b, c) = (cl[mod1(k as i64 - 1, m) - 1], cl[k - 1], cl[mod1(k as i64 + 1, m) - 1]);
                        nxt[k - 1] = (b.0 + lam * (a.0 + c.0 - 2.0 * b.0), b.1 + lam * (a.1 + c.1 - 2.0 * b.1));
                    }
                    cl = nxt;
                }
            }
        }
    }
    let pos: Vec<[f64; 3]> = cl
        .iter()
        .map(|&(cx, cy)| {
            let h = hat.hat3d(cx, cy, f64::INFINITY);
            [cx, if h.2 { h.0 } else { 0.0 }, cy]
        })
        .collect();
    TrackSurface::new(pos, o.halfwidth, 25.0)
}

fn frange(a: f64, step: f64, stop: f64) -> Vec<f64> {
    let n = ((stop - a) / step + 1e-9).floor() as i64;
    (0..=n).map(|i| a + i as f64 * step).collect()
}

pub fn align_centreline(cl: &[(f64, f64)], hat: &TriangleHAT) -> Vec<(f64, f64)> {
    let step = (cl.len() / 400).max(1);
    let sample: Vec<(f64, f64)> = cl.iter().step_by(step).copied().collect();
    let cov = |dx: f64, dz: f64| -> f64 {
        sample.iter().filter(|p| hat.hat3d(p.0 + dx, p.1 + dz, f64::INFINITY).2).count() as f64 / sample.len() as f64
    };
    if cov(0.0, 0.0) > 0.6 {
        return cl.to_vec();
    }
    let (mut xmin, mut xmax, mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for t in &hat.tris {
        for p in [t.a, t.b, t.c] {
            xmin = min(xmin, p[0]);
            xmax = max(xmax, p[0]);
            zmin = min(zmin, p[2]);
            zmax = max(zmax, p[2]);
        }
    }
    let cmin = |f: &dyn Fn(&(f64, f64)) -> f64| cl.iter().fold(f64::INFINITY, |m, p| min(m, f(p)));
    let cmax = |f: &dyn Fn(&(f64, f64)) -> f64| cl.iter().fold(f64::NEG_INFINITY, |m, p| max(m, f(p)));
    let dx0 = (xmin + xmax) / 2.0 - (cmin(&|p| p.0) + cmax(&|p| p.0)) / 2.0;
    let dz0 = (zmin + zmax) / 2.0 - (cmin(&|p| p.1) + cmax(&|p| p.1)) / 2.0;
    let mut best = (cov(dx0, dz0), dx0, dz0);
    for dx in frange(dx0 - 400.0, 40.0, dx0 + 400.0) {
        for dz in frange(dz0 - 400.0, 40.0, dz0 + 400.0) {
            let c = cov(dx, dz);
            if c > best.0 {
                best = (c, dx, dz);
            }
        }
    }
    let (b1, b2) = (best.1, best.2);
    for dx in frange(b1 - 40.0, 8.0, b1 + 40.0) {
        for dz in frange(b2 - 40.0, 8.0, b2 + 40.0) {
            let c = cov(dx, dz);
            if c > best.0 {
                best = (c, dx, dz);
            }
        }
    }
    cl.iter().map(|p| (p.0 + best.1, p.1 + best.2)).collect()
}

pub struct HeightField<'a> {
    ta: &'a TrkAlt,
    sv: Vec<f64>,
    lapl: f64,
    nn: usize,
    sgn: f64,
    off: f64,
    ns: usize,
    dl: [f64; 5],
    cor: Vec<f64>,
}

fn med(v: &[f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut u = v.to_vec();
    u.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    u[(u.len() + 1) / 2 - 1]
}

pub fn trk_height_field<'a>(ta: &'a TrkAlt, ribbon: &TrackSurface, hat: &TriangleHAT, corrsig: f64, outlier: f64) -> Option<HeightField<'a>> {
    if (ta.total - ribbon.lap_length).abs() > 0.02 * ribbon.lap_length {
        return None;
    }
    let np = ribbon.pos.len();
    let (mut res1, mut resm, mut off0) = (Vec::new(), Vec::new(), Vec::new());
    for i in (1..=np).step_by(6) {
        let (q, pq, sv) = (ribbon.pos[i - 1], ribbon.perp[i - 1], ribbon.lapdist[i - 1]);
        let h0 = hat.hat3d(q[0], q[2], q[1] + 3.0);
        if !h0.2 || !((h0.0 - q[1]).abs() <= outlier) {
            continue;
        }
        off0.push(h0.0 - ta.height(sv, 0.0));
        for lat in [-4.0, 4.0] {
            let hm = hat.hat3d(q[0] + lat * pq[0], q[2] + lat * pq[2], q[1] + 3.0);
            if !hm.2 {
                continue;
            }
            let o = *off0.last().unwrap();
            res1.push((hm.0 - ta.height(sv, lat) - o).abs());
            resm.push((hm.0 - ta.height(sv, -lat) - o).abs());
        }
    }
    if off0.len() < 20 {
        return None;
    }
    let off = med(&off0);
    let sgn = if med(&res1) <= med(&resm) { 1.0 } else { -1.0 };
    let sv = ribbon.lapdist.clone();
    let lapl = ribbon.lap_length;
    let nn = if sv.len() > 2 && hypot(ribbon.pos[np - 1][0] - ribbon.pos[0][0], ribbon.pos[np - 1][2] - ribbon.pos[0][2]) < 0.5 { sv.len() - 1 } else { sv.len() };
    let dl = [-5.0, -2.5, 0.0, 2.5, 5.0];
    let ds = 2.0f64;
    let ns = 8usize.max((lapl / ds).ceil() as usize);
    let mut raw = vec![0.0f64; ns * 5];
    for k in 1..=ns {
        let sq = (k - 1) as f64 * lapl / ns as f64;
        let i = searchsortedlast(&sv, sq).clamp(1, sv.len());
        let j = mod1(i as i64 + 1, sv.len());
        let f = (sq - sv[i - 1]) / max((if i == sv.len() { lapl } else { sv[i] }) - sv[i - 1], 1e-9);
        let (pa, pb, pq) = (ribbon.pos[i - 1], ribbon.pos[j - 1], ribbon.perp[i - 1]);
        let bx = pa[0] + (pb[0] - pa[0]) * f;
        let bz = pa[2] + (pb[2] - pa[2]) * f;
        let hb = pa[1] + (pb[1] - pa[1]) * f;
        for (c, &lat) in dl.iter().enumerate() {
            let hm = hat.hat3d(bx + lat * pq[0], bz + lat * pq[2], hb + 3.0);
            let d = if hm.2 { hm.0 - ta.height(sq, sgn * lat) - off } else { f64::NAN };
            raw[k - 1 + ns * c] = if d.is_finite() && d.abs() <= outlier { d } else { f64::NAN };
        }
    }
    for c in 0..5 {
        if !raw[ns * c..ns * (c + 1)].iter().any(|x| x.is_finite()) {
            raw[ns * c..ns * (c + 1)].fill(0.0);
            continue;
        }
        let mut last = 0.0;
        for k in 0..ns {
            if raw[k + ns * c].is_finite() { last = raw[k + ns * c] } else { raw[k + ns * c] = last }
        }
        for k in (0..ns).rev() {
            if !raw[k + ns * c].is_finite() {
                raw[k + ns * c] = 0.0;
            }
        }
    }
    let sig = corrsig / ds;
    let kk = (3.0 * sig).ceil() as i64;
    let mut w: Vec<f64> = (-kk..=kk).map(|j| exp(-0.5 * pow2(j as f64 / sig))).collect();
    let mut sw = w[0];
    for x in &w[1..] {
        sw += *x;
    }
    for x in w.iter_mut() {
        *x /= sw;
    }
    let mut cor = vec![0.0f64; ns * 5];
    for c in 0..5 {
        for k in 1..=ns {
            let term = |j: i64| w[(j + kk) as usize] * raw[mod1(k as i64 + j, ns) - 1 + ns * c];
            let mut s = term(-kk);
            for j in -kk + 1..=kk {
                s += term(j);
            }
            cor[k - 1 + ns * c] = s;
        }
    }
    Some(HeightField { ta, sv, lapl, nn, sgn, off, ns, dl, cor })
}

impl HeightField<'_> {
    fn s_of(&self, u: f64) -> f64 {
        let i = u.floor() as i64;
        let f = u - i as f64;
        let s0 = self.sv[mod1(i, self.nn) - 1];
        let mut s1 = if i + 1 > self.nn as i64 { self.lapl } else { self.sv[mod1(i + 1, self.nn) - 1] };
        if s1 < s0 {
            s1 += self.lapl;
        }
        s0 + (s1 - s0) * f
    }
    fn corr(&self, sq: f64, lat: f64) -> f64 {
        let ns = self.ns;
        let mut fk = jmod(sq, self.lapl) / self.lapl * ns as f64 + 1.0;
        let k0 = fk.floor() as i64;
        fk -= k0 as f64;
        let (a, b) = (mod1(k0, ns) - 1, mod1(k0 + 1, ns) - 1);
        let l = clamp(lat, self.dl[0], self.dl[4]);
        let c = searchsortedlast(&self.dl, l).clamp(1, 4) - 1;
        let g = (l - self.dl[c]) / (self.dl[c + 1] - self.dl[c]);
        let r = |k: usize| self.cor[k + ns * c] * (1.0 - g) + self.cor[k + ns * (c + 1)] * g;
        r(a) * (1.0 - fk) + r(b) * fk
    }
    pub fn height(&self, u: f64, lat: f64) -> f64 {
        let sq = self.s_of(u);
        self.ta.height(sq, self.sgn * lat) + self.off + self.corr(sq, lat)
    }
}
