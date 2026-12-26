// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::classicwall::CwCar;
use crate::tab::Tab;
use crate::walls::ContactCfg;
use crate::{cos, hypot, sin};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObsKind { Hard, Soft, Wall }

pub struct Obstacles { pub seg: Vec<[f64; 5]>, pub kind: Vec<ObsKind>, pub c: f64, grid: HashMap<(i64, i64), Vec<usize>>, pub carlf: f64, pub carw: f64, pub pen: f64 }

fn pt_seg(px: f64, pz: f64, ax: f64, az: f64, bx: f64, bz: f64) -> (f64, f64, f64) {
    let (tx, tz) = (bx - ax, bz - az); let l2 = tx * tx + tz * tz;
    let u = if l2 > 0.0 { crate::clamp(((px - ax) * tx + (pz - az) * tz) / l2, 0.0, 1.0) } else { 0.0 };
    let (qx, qz) = (ax + u * tx, az + u * tz);
    (hypot(px - qx, pz - qz), qx, qz)
}
pub fn seg_seg(p1x: f64, p1z: f64, p2x: f64, p2z: f64, q1x: f64, q1z: f64, q2x: f64, q2z: f64) -> (f64, f64, f64, f64, f64) {
    let mut best = (f64::INFINITY, 0.0, 0.0, 0.0, 0.0);
    let (d, cx, cz) = pt_seg(p1x, p1z, q1x, q1z, q2x, q2z); if d < best.0 { best = (d, p1x, p1z, cx, cz); }
    let (d, cx, cz) = pt_seg(p2x, p2z, q1x, q1z, q2x, q2z); if d < best.0 { best = (d, p2x, p2z, cx, cz); }
    let (d, cx, cz) = pt_seg(q1x, q1z, p1x, p1z, p2x, p2z); if d < best.0 { best = (d, cx, cz, q1x, q1z); }
    let (d, cx, cz) = pt_seg(q2x, q2z, p1x, p1z, p2x, p2z); if d < best.0 { best = (d, cx, cz, q2x, q2z); }
    best
}

impl Obstacles {
    pub fn from_tab(t: &Tab, carlf: f64, carw: f64, pen: f64) -> Option<Obstacles> {
        if !t.0.contains_key("obs.seg") { return None; }
        let seg: Vec<[f64; 5]> = t.v("obs.seg").chunks_exact(5).map(|q| [q[0], q[1], q[2], q[3], q[4]]).collect();
        let kind = t.v("obs.kind").iter().map(|&k| if k == 1.0 { ObsKind::Soft } else if k == 2.0 { ObsKind::Wall } else { ObsKind::Hard }).collect();
        let mut grid = HashMap::new(); let g = t.v("obs.grid"); let mut o = 0;
        while o < g.len() { let (i, j, n) = (g[o] as i64, g[o + 1] as i64, g[o + 2] as usize); grid.insert((i, j), g[o + 3..o + 3 + n].iter().map(|&k| k as usize - 1).collect()); o += 3 + n; }
        Some(Obstacles { seg, kind, c: t.s("obs.c"), grid, carlf, carw, pen })
    }
    pub fn near(&self, x: f64, z: f64) -> Vec<usize> {
        let (ci, cj) = ((x / self.c).floor() as i64, (z / self.c).floor() as i64);
        let mut out = Vec::new(); let mut seen = std::collections::HashSet::new();
        for i in ci - 1..=ci + 1 { for j in cj - 1..=cj + 1 {
            if let Some(v) = self.grid.get(&(i, j)) { for &id in v { if seen.insert(id) { out.push(id); } } }
        } }
        out
    }
    pub fn gap(&self, i: usize, x: f64, z: f64, th: f64, px: f64, pz: f64) -> (f64, f64, f64) {
        let [ax, az, bx, bz, r] = self.seg[i]; let (carlf, carw) = (self.carlf, self.carw);
        let (c1x, c1z) = (x + carlf * cos(th), z + carlf * sin(th)); let (c2x, c2z) = (x - carlf * cos(th), z - carlf * sin(th));
        let (d, cx, cz, ox, oz) = seg_seg(c1x, c1z, c2x, c2z, ax, az, bx, bz);
        let (tx, tz) = (bx - ax, bz - az); let l = hypot(tx, tz);
        if l >= 2.0 && self.kind[i] == ObsKind::Wall && !px.is_nan() {
            let (nx, nz) = (-tz / l, tx / l);
            let sp = (px - ax) * nx + (pz - az) * nz; let sp = if sp >= 0.0 { 1.0 } else { -1.0 };
            let l2 = l.powi(2);
            let u1 = ((c1x - ax) * tx + (c1z - az) * tz) / l2; let u2 = ((c2x - ax) * tx + (c2z - az) * tz) / l2;
            let (in1, in2) = ((0.0..=1.0).contains(&u1), (0.0..=1.0).contains(&u2));
            if in1 || in2 {
                let s1 = sp * ((c1x - ax) * nx + (c1z - az) * nz); let s2 = sp * ((c2x - ax) * nx + (c2z - az) * nz);
                let sd = crate::min(if in1 { s1 } else { f64::INFINITY }, if in2 { s2 } else { f64::INFINITY });
                return (sd - carw - r, sp * nx, sp * nz);
            }
        }
        if d < 1e-9 { return (-(carw + r), cos(th + std::f64::consts::PI), sin(th + std::f64::consts::PI)); }
        ((d - carw - r), (cx - ox) / d, (cz - oz) / d)
    }
    pub fn contact(&self, cc: &ContactCfg, x: f64, z: f64, th: f64, dt: f64, wv: (f64, f64), prev: (f64, f64)) -> ([f64; 6], bool) {
        let (mut fx, mut fy, mut mz, mut peak, mut hard, mut closing) = (0.0, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64);
        let (mut px, mut pz) = prev;
        if px.is_nan() || hypot(x - px, z - pz) > 60.0 { px = f64::NAN; pz = f64::NAN; }
        let mut near = false;
        for i in self.near(x, z) {
            let (g, nx, nz) = self.gap(i, x, z, th, px, pz);
            if g < 2.0 && self.kind[i] != ObsKind::Soft { near = true; }
            if g >= 0.0 { continue; }
            let vn = wv.0 * nx + wv.1 * nz;
            let (a, b, c) = cc.contact_force(-g, nx, nz, vn, th, self.kind[i] == ObsKind::Soft, dt);
            fx += a; fy += b; mz += c; peak = crate::max(peak, hypot(a, b));
            if self.kind[i] != ObsKind::Soft { hard = crate::max(hard, hypot(a, b)); closing = crate::max(closing, -vn); }
        }
        ([fx, fy, mz, peak, hard, closing], near)
    }
    pub fn clamp(&self, prev: &mut (f64, f64), car: &mut CwCar) -> u32 {
        let (mut px, mut pz) = *prev; let mut pushes = 0;
        if px.is_nan() || hypot(car.x - px, car.z - pz) > 60.0 { px = car.x; pz = car.z; }
        for _ in 0..3 {
            let (mut worst, mut wn) = (0.0f64, (0.0, 0.0));
            for i in self.near(car.x, car.z) {
                if self.kind[i] == ObsKind::Soft { continue; }
                let (g, nx, nz) = self.gap(i, car.x, car.z, car.th, px, pz);
                if -g - self.pen > worst { worst = -g - self.pen; wn = (nx, nz); }
            }
            if worst <= 0.0 { break; }
            let (nx, nz) = wn;
            let (mut wx, mut wz) = car.world_velocity();
            let vn = wx * nx + wz * nz; if vn < 0.0 { wx -= vn * nx; wz -= vn * nz; }
            let (c, s) = (cos(car.th), sin(car.th));
            car.x += worst * nx; car.z += worst * nz;
            car.u = wx * c + wz * s; car.v = -wx * s + wz * c;
            pushes += 1;
        }
        *prev = (car.x, car.z);
        pushes
    }
}
