// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::jmath::basic::{max, min, pow2};
use std::sync::atomic::{AtomicBool, Ordering};

static HYPOT_FMA: AtomicBool = AtomicBool::new(true);
pub fn set_hypot_fma(on: bool) {
    HYPOT_FMA.store(on, Ordering::Relaxed);
}
pub fn hypot(x: f64, y: f64) -> f64 {
    racer_phys::jmath::basic::hypot(x, y, HYPOT_FMA.load(Ordering::Relaxed))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tri {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub c: [f64; 3],
}

pub struct TriangleHAT {
    pub tris: Vec<Tri>,
    pub cell: f64,
    pub x0: f64,
    pub z0: f64,
    pub nx: i64,
    pub nz: i64,
    pub buckets: Vec<Vec<usize>>,
}

pub fn floor_int(x: f64) -> i64 {
    x.floor() as i64
}

impl TriangleHAT {
    pub fn new(tris: Vec<Tri>, cell: f64) -> Result<TriangleHAT, String> {
        if tris.is_empty() {
            return Err("no HAT triangles given".into());
        }
        let (mut xmin, mut xmax, mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for t in &tris {
            for v in [t.a, t.b, t.c] {
                xmin = min(xmin, v[0]);
                xmax = max(xmax, v[0]);
                zmin = min(zmin, v[2]);
                zmax = max(zmax, v[2]);
            }
        }
        let (x0, z0) = (xmin - cell, zmin - cell);
        let nx = ((xmax + cell - x0) / cell).ceil() as i64;
        let nz = ((zmax + cell - z0) / cell).ceil() as i64;
        let mut buckets = vec![Vec::new(); (nx * nz) as usize];
        let cidx = |x: f64, z: f64| ((floor_int((x - x0) / cell)).clamp(0, nx - 1), (floor_int((z - z0) / cell)).clamp(0, nz - 1));
        for (i, t) in tris.iter().enumerate() {
            let txmin = min(min(t.a[0], t.b[0]), t.c[0]);
            let txmax = max(max(t.a[0], t.b[0]), t.c[0]);
            let tzmin = min(min(t.a[2], t.b[2]), t.c[2]);
            let tzmax = max(max(t.a[2], t.b[2]), t.c[2]);
            let (cxlo, czlo) = cidx(txmin, tzmin);
            let (cxhi, czhi) = cidx(txmax, tzmax);
            for cx in cxlo..=cxhi {
                for cz in czlo..=czhi {
                    buckets[(cz * nx + cx) as usize].push(i);
                }
            }
        }
        Ok(TriangleHAT { tris, cell, x0, z0, nx, nz, buckets })
    }

    pub fn hat3d(&self, x: f64, z: f64, reference: f64) -> (f64, [f64; 3], bool) {
        let cx = floor_int((x - self.x0) / self.cell).clamp(0, self.nx - 1);
        let cz = floor_int((z - self.z0) / self.cell).clamp(0, self.nz - 1);
        let mut besth = f64::NEG_INFINITY;
        let mut bestt: Option<usize> = None;
        for &i in &self.buckets[(cz * self.nx + cx) as usize] {
            let (inside, h) = tri_height(&self.tris[i], x, z);
            if inside && h <= reference + 0.5 && h > besth {
                besth = h;
                bestt = Some(i);
            }
        }
        match bestt {
            None => (0.0, [0.0, 1.0, 0.0], false),
            Some(i) => (besth, tri_normal(&self.tris[i]), true),
        }
    }
}

fn tri_height(t: &Tri, px: f64, pz: f64) -> (bool, f64) {
    let (ax, az, bx, bz, cx, cz) = (t.a[0], t.a[2], t.b[0], t.b[2], t.c[0], t.c[2]);
    let d = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
    if d.abs() < 1e-9 {
        return (false, 0.0);
    }
    let l1 = ((bz - cz) * (px - cx) + (cx - bx) * (pz - cz)) / d;
    let l2 = ((cz - az) * (px - cx) + (ax - cx) * (pz - cz)) / d;
    let l3 = 1.0 - l1 - l2;
    let inside = l1 >= -1e-4 && l2 >= -1e-4 && l3 >= -1e-4;
    (inside, l1 * t.a[1] + l2 * t.b[1] + l3 * t.c[1])
}

fn tri_normal(t: &Tri) -> [f64; 3] {
    let (ux, uy, uz) = (t.b[0] - t.a[0], t.b[1] - t.a[1], t.b[2] - t.a[2]);
    let (vx, vy, vz) = (t.c[0] - t.a[0], t.c[1] - t.a[1], t.c[2] - t.a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let n = (pow2(nx) + pow2(ny) + pow2(nz)).sqrt();
    if n < 1e-12 {
        [0.0, 1.0, 0.0]
    } else if ny < 0.0 {
        [-nx / n, -ny / n, -nz / n]
    } else {
        [nx / n, ny / n, nz / n]
    }
}
