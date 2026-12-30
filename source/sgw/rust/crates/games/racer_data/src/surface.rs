// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::trihat::{floor_int, hypot};
use racer_phys::jmath::basic::{clamp, max, min, pow2, pow3};

pub fn mod1(x: i64, n: usize) -> usize {
    (x - 1).rem_euclid(n as i64) as usize + 1
}

pub struct TrackSurface {
    pub pos: Vec<[f64; 3]>,
    pub perp: Vec<[f64; 3]>,
    pub normal: Vec<[f64; 3]>,
    pub halfwidth: Vec<[f64; 2]>,
    pub lapdist: Vec<f64>,
    pub cell: f64,
    pub x0: f64,
    pub z0: f64,
    pub nx: i64,
    pub nz: i64,
    pub buckets: Vec<Vec<usize>>,
    pub lap_length: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HatResult {
    pub height: f64,
    pub normal: [f64; 3],
    pub on_track: bool,
    pub lateral: f64,
    pub lapdist: f64,
    pub found: bool,
    pub perp: [f64; 2],
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = ((pow2(v[0]) + pow2(v[1])) + pow2(v[2])).sqrt();
    if n > 0.0 { [v[0] / n, v[1] / n, v[2] / n] } else { v }
}

impl TrackSurface {
    pub fn new(pts: Vec<[f64; 3]>, halfwidth: f64, cell: f64) -> Result<TrackSurface, String> {
        let n = pts.len();
        if n < 2 {
            return Err("need >=2 centreline points".into());
        }
        let mut perp = Vec::new();
        let mut nrm = Vec::new();
        let mut hw = Vec::new();
        let mut ld = Vec::new();
        let mut d = 0.0f64;
        for i in 1..=n {
            let a = pts[i - 1];
            let bn = pts[mod1(i as i64 + 1, n) - 1];
            let (tx, tz) = (bn[0] - a[0], bn[2] - a[2]);
            let mut tl = hypot(tx, tz);
            if tl < 1e-6 {
                tl = 1.0;
            }
            perp.push([-tz / tl, 0.0, tx / tl]);
            nrm.push([0.0, 1.0, 0.0]);
            hw.push([halfwidth, halfwidth]);
            ld.push(d);
            d += hypot(bn[0] - a[0], bn[2] - a[2]);
        }
        let (mut xmin, mut xmax, mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for p in &pts {
            xmin = min(xmin, p[0]);
            xmax = max(xmax, p[0]);
            zmin = min(zmin, p[2]);
            zmax = max(zmax, p[2]);
        }
        let (x0, z0) = (xmin - cell, zmin - cell);
        let nx = ((xmax + cell - x0) / cell).ceil() as i64;
        let nz = ((zmax + cell - z0) / cell).ceil() as i64;
        let mut buckets = vec![Vec::new(); (nx * nz) as usize];
        let cellof = |x: f64, z: f64| (floor_int((x - x0) / cell).clamp(0, nx - 1), floor_int((z - z0) / cell).clamp(0, nz - 1));
        for s in 1..=n {
            let a = pts[s - 1];
            let b = pts[mod1(s as i64 + 1, n) - 1];
            let ((ax, az), (bx, bz)) = (cellof(a[0], a[2]), cellof(b[0], b[2]));
            for cx in ax.min(bx)..=ax.max(bx) {
                for cz in az.min(bz)..=az.max(bz) {
                    buckets[(cz * nx + cx) as usize].push(s);
                }
            }
        }
        Ok(TrackSurface { pos: pts, perp, normal: nrm, halfwidth: hw, lapdist: ld, cell, x0, z0, nx, nz, buckets, lap_length: d })
    }

    fn ribbon_foot(&self, mut seg: usize, mut t: f64, x: f64, z: f64) -> (usize, f64) {
        let n = self.pos.len();
        if n < 4 {
            return (seg, clamp(t, 0.0, 1.0));
        }
        for _ in 0..3 {
            let i = seg;
            let (h, j, k) = (mod1(i as i64 - 1, n), mod1(i as i64 + 1, n), mod1(i as i64 + 2, n));
            let (ax, bx, cx2, dx2) = (self.pos[h - 1][0], self.pos[i - 1][0], self.pos[j - 1][0], self.pos[k - 1][0]);
            let (az, bz, cz2, dz2) = (self.pos[h - 1][2], self.pos[i - 1][2], self.pos[j - 1][2], self.pos[k - 1][2]);
            let ex = cr(ax, bx, cx2, dx2, t) - x;
            let ez = cr(az, bz, cz2, dz2, t) - z;
            let (d1x, d1z) = (crd(ax, bx, cx2, dx2, t), crd(az, bz, cz2, dz2, t));
            let (d2x, d2z) = (crdd(ax, bx, cx2, dx2, t), crdd(az, bz, cz2, dz2, t));
            let g1 = ex * d1x + ez * d1z;
            let g2 = d1x * d1x + d1z * d1z + ex * d2x + ez * d2z;
            if g2 <= 1e-9 {
                break;
            }
            let step = clamp(-g1 / g2, -0.5, 0.5);
            t += step;
            if t < 0.0 {
                seg = mod1(seg as i64 - 1, n);
                t += 1.0;
            } else if t > 1.0 {
                seg = mod1(seg as i64 + 1, n);
                t -= 1.0;
            }
            if step.abs() < 1e-6 {
                break;
            }
        }
        (seg, clamp(t, 0.0, 1.0))
    }

    pub fn hat(&self, x: f64, z: f64, polyline: bool) -> HatResult {
        let cx = floor_int((x - self.x0) / self.cell).clamp(0, self.nx - 1);
        let cz = floor_int((z - self.z0) / self.cell).clamp(0, self.nz - 1);
        let n = self.pos.len();
        let (mut best, mut bestd, mut bestt) = (0usize, f64::INFINITY, 0.0f64);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let (gx, gz) = (cx + dx, cz + dz);
                if !(0 <= gx && gx < self.nx && 0 <= gz && gz < self.nz) {
                    continue;
                }
                for &s in &self.buckets[(gz * self.nx + gx) as usize] {
                    let a = self.pos[s - 1];
                    let b = self.pos[mod1(s as i64 + 1, n) - 1];
                    let (abx, abz) = (b[0] - a[0], b[2] - a[2]);
                    let len2 = pow2(abx) + pow2(abz);
                    if len2 < 1e-9 {
                        continue;
                    }
                    let t = clamp(((x - a[0]) * abx + (z - a[2]) * abz) / len2, 0.0, 1.0);
                    let (px, pz) = (a[0] + t * abx, a[2] + t * abz);
                    let d = pow2(x - px) + pow2(z - pz);
                    if d < bestd {
                        bestd = d;
                        best = s;
                        bestt = t;
                    }
                }
            }
        }
        if best == 0 {
            return HatResult { height: 0.0, normal: [0.0, 1.0, 0.0], on_track: false, lateral: 0.0, lapdist: 0.0, found: false, perp: [1.0, 0.0] };
        }
        let (s, t) = if polyline { (best, bestt) } else { self.ribbon_foot(best, bestt, x, z) };
        let s2 = mod1(s as i64 + 1, n);
        let (a, b) = (self.pos[s - 1], self.pos[s2 - 1]);
        let (ps, p2) = (self.perp[s - 1], self.perp[s2 - 1]);
        let pp = unit([ps[0] + t * (p2[0] - ps[0]), ps[1] + t * (p2[1] - ps[1]), ps[2] + t * (p2[2] - ps[2])]);
        let (ns, n2) = (self.normal[s - 1], self.normal[s2 - 1]);
        let nn = unit([ns[0] + t * (n2[0] - ns[0]), ns[1] + t * (n2[1] - ns[1]), ns[2] + t * (n2[2] - ns[2])]);
        let (cx0, cz0, cy, ppx, ppz);
        if polyline {
            cx0 = a[0] + t * (b[0] - a[0]);
            cz0 = a[2] + t * (b[2] - a[2]);
            cy = a[1] + t * (b[1] - a[1]);
            ppx = pp[0];
            ppz = pp[2];
        } else {
            let (h4, k4) = (mod1(s as i64 - 1, n), mod1(s as i64 + 2, n));
            let (p0, p1, p2, p3) = (self.pos[h4 - 1], self.pos[s - 1], self.pos[s2 - 1], self.pos[k4 - 1]);
            cx0 = cr(p0[0], p1[0], p2[0], p3[0], t);
            cz0 = cr(p0[2], p1[2], p2[2], p3[2], t);
            cy = cr(p0[1], p1[1], p2[1], p3[1], t);
            let (tx, tz) = (crd(p0[0], p1[0], p2[0], p3[0], t), crd(p0[2], p1[2], p2[2], p3[2], t));
            let tl = hypot(tx, tz);
            if tl < 1e-9 {
                ppx = pp[0];
                ppz = pp[2];
            } else {
                ppx = -tz / tl;
                ppz = tx / tl;
            }
        }
        let lat = (x - cx0) * ppx + (z - cz0) * ppz;
        let height = cy + lat * pp[1];
        let hwl = self.halfwidth[s - 1][0] + t * (self.halfwidth[s2 - 1][0] - self.halfwidth[s - 1][0]);
        let hwr = self.halfwidth[s - 1][1] + t * (self.halfwidth[s2 - 1][1] - self.halfwidth[s - 1][1]);
        let ontrack = -hwr <= lat && lat <= hwl;
        let ld2 = if s2 == 1 { self.lap_length } else { self.lapdist[s2 - 1] };
        let mut ld = self.lapdist[s - 1] + t * (ld2 - self.lapdist[s - 1]);
        if ld >= self.lap_length {
            ld -= self.lap_length;
        }
        HatResult { height, normal: nn, on_track: ontrack, lateral: lat, lapdist: ld, found: true, perp: [ppx, ppz] }
    }
}

fn cr(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * (2.0 * p1 + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * pow2(t) + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * pow3(t))
}
fn crd(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * ((-p0 + p2) + 2.0 * t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + 3.0 * t * t * (-p0 + 3.0 * p1 - 3.0 * p2 + p3))
}
fn crdd(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * (2.0 * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) + 6.0 * t * (-p0 + 3.0 * p1 - 3.0 * p2 + p3))
}
