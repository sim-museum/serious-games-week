// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::walls::{RailInfo, Solids};
use crate::{clamp, max};
use std::collections::HashMap;

pub struct ClassicWalls { pub reference: Vec<(f64, f64)>,
    pub aligned: Vec<(f64, f64)>, grid: HashMap<(i64, i64), Vec<usize>>, sgn: f64 }

pub type Located = (f64, f64, f64, f64, usize);

impl ClassicWalls {
    pub fn new(aligned0: &[(f64, f64)], aligned: &[(f64, f64)]) -> ClassicWalls {
        let reference = racer_ai::line::rigid_refit(aligned0, aligned);
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (k, p) in reference.iter().enumerate() { grid.entry(((p.0 / 16.0).floor() as i64, (p.1 / 16.0).floor() as i64)).or_default().push(k); }
        ClassicWalls { reference, aligned: aligned.to_vec(), grid, sgn: 1.0 }
    }
    pub fn locate(&self, x: f64, z: f64, hint: i64) -> Located { let r = self.locate_u(x, z, hint); (r.0, r.1, r.2, r.3, r.4) }
    pub fn locate_u(&self, x: f64, z: f64, hint: i64) -> (f64, f64, f64, f64, usize, f64) {
        let a = &self.reference; let n = a.len() as i64;
        let (mut best, mut bk, mut bu) = (f64::INFINITY, 0usize, 0.0);
        let (lo, hi) = if hint == 0 { (1, n) } else { (hint - 60, hint + 60) };
        for kk in lo..=hi {
            let k = ((kk - 1).rem_euclid(n)) as usize; let j = if k as i64 == n - 1 { 0 } else { k + 1 };
            let (ax, az) = a[k]; let (tx, tz) = (a[j].0 - ax, a[j].1 - az); let l2 = tx * tx + tz * tz;
            let u = if l2 > 0.0 { clamp(((x - ax) * tx + (z - az) * tz) / l2, 0.0, 1.0) } else { 0.0 };
            let (dx, dz) = (x - (ax + u * tx), z - (az + u * tz)); let d2 = dx * dx + dz * dz;
            if d2 < best { best = d2; bk = k; bu = u; }
        }
        if hint != 0 && best > 400.0 * 400.0 { return self.locate_u(x, z, 0); }
        let j = if bk as i64 == n - 1 { 0 } else { bk + 1 };
        let (tx, tz) = (a[j].0 - a[bk].0, a[j].1 - a[bk].1); let tl = max(crate::hypot(tx, tz), 1e-9);
        let (lx, lz) = (-tz / tl, tx / tl);
        let (fx, fz) = (a[bk].0 + bu * tx, a[bk].1 + bu * tz);
        let lat = self.sgn * ((x - fx) * lx + (z - fz) * lz);
        (lat, self.sgn * lx, self.sgn * lz, best, bk + 1, bu)
    }
    pub fn locate_any(&self, x: f64, z: f64) -> Option<Located> { self.locate_any_u(x, z).map(|r| (r.0, r.1, r.2, r.3, r.4)) }
    pub fn locate_any_u(&self, x: f64, z: f64) -> Option<(f64, f64, f64, f64, usize, f64)> {
        let (ci, cj) = ((x / 16.0).floor() as i64, (z / 16.0).floor() as i64);
        let (mut best, mut bd) = (0usize, f64::INFINITY);
        for r in 0..=10i64 {
            for i in ci - r..=ci + r { for j in cj - r..=cj + r {
                if !((i - ci).abs() == r || (j - cj).abs() == r) { continue; }
                if let Some(v) = self.grid.get(&(i, j)) { for &k in v {
                    let d = (self.reference[k].0 - x).powi(2) + (self.reference[k].1 - z).powi(2);
                    if d < bd { bd = d; best = k + 1; }
                } }
            } }
            if best != 0 && r >= 1 { break; }
        }
        if best == 0 { None } else { Some(self.locate_u(x, z, best as i64)) }
    }
    pub fn rail_hook<'a>(&'a self, s: &'a Solids, x: f64, z: f64) -> impl Fn(usize) -> Option<RailInfo> + 'a {
        let a = self.locate_any(x, z);
        move |k: usize| {
            let a = a?; let o = s.solids[k]; let b = self.locate_any(o.x, o.z)?;
            Some((a.0, b.0, a.1, a.2))
        }
    }
}
