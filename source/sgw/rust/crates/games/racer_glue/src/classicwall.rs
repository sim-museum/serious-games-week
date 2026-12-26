// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::classic::ClassicWalls;
use crate::tab::Tab;
use crate::{clamp, cos, hypot, sin};

#[derive(Clone, Copy, Debug)]
pub struct Strip { pub wall: bool, pub height: f64, pub l0: f64, pub l1: f64, pub typ: i64 }

pub struct WallTable {
    pub strips: Vec<Vec<Strip>>, pub seclen: Vec<f64>,
    pub e: Vec<Vec<f64>>, pub nf: usize,
    pub hmin: f64, pub pen: f64, pub sgn: f64, pub ref_sub: usize,
}

impl WallTable {
    pub fn from_tab(t: &Tab) -> WallTable {
        let c = t.v("cw.cfg"); let nsec = c[4] as usize; let nf = c[5] as usize;
        let cnt = t.v("cw.cnt"); let st = t.v("cw.strips"); let ev = t.v("cw.E");
        let (mut strips, mut e) = (Vec::new(), Vec::new()); let (mut so, mut eo) = (0usize, 0usize);
        for s in 0..nsec {
            let n = cnt[s] as usize;
            strips.push((0..n).map(|k| { let q = &st[5 * (so + k)..5 * (so + k) + 5]; Strip { wall: q[3] != 0.0, height: q[4], l0: q[0], l1: q[1], typ: q[2] as i64 } }).collect());
            e.push(ev[eo..eo + n * (nf + 1)].to_vec()); so += n; eo += n * (nf + 1);
        }
        WallTable { strips, seclen: t.v("cw.seclen").to_vec(), e, nf, hmin: c[0], pen: c[1], sgn: c[2], ref_sub: c[3] as usize }
    }
    fn edge(&self, sec: usize, k: usize, f: f64) -> f64 {
        let e = &self.e[sec - 1]; let w = self.nf + 1;
        let t = clamp(f, 0.0, 1.0) * self.nf as f64; let j = ((t.floor() as usize).min(self.nf - 1)) + 1; let u = t - (j - 1) as f64;
        let a = e[(k - 1) * w + (j - 1)]; let b = e[(k - 1) * w + j];
        a + (b - a) * u
    }
    pub fn free_interval(&self, sec: usize, f: f64, lat: f64, prev: f64) -> (f64, f64, f64, f64) {
        let v = &self.strips[sec - 1]; let n = v.len();
        let mut best = (f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY, f64::INFINITY); let mut bestd = f64::INFINITY;
        let mut lo = self.edge(sec, 1, f); let mut hlo = f64::INFINITY;
        let mut k = 1;
        while k <= n {
            let st = v[k - 1]; let e0 = self.edge(sec, k, f);
            if (st.wall && st.height >= self.hmin) || k == n {
                let hi = e0; let hhi = if k == n { f64::INFINITY } else { st.height };
                if hi > lo {
                    let d = if lat < lo { lo - lat } else if lat > hi { lat - hi } else { 0.0 };
                    if d == 0.0 { return (lo, hi, hlo, hhi); }
                    let dp = if prev < lo { lo - prev } else if prev > hi { prev - hi } else { 0.0 };
                    if dp < bestd { bestd = dp; best = (lo, hi, hlo, hhi); }
                }
                if k == n { break; }
                lo = self.edge(sec, k + 1, f); hlo = st.height;
            }
            k += 1;
        }
        best
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CwState { pub last: (f64, f64), pub prev: f64, pub hint: i64 }
impl Default for CwState { fn default() -> Self { CwState { last: (f64::NAN, f64::NAN), prev: f64::NAN, hint: 0 } } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaps { pub lat: f64, pub lo: f64, pub hi: f64, pub glo: f64, pub ghi: f64, pub gx: f64, pub gz: f64, pub nlo: (f64, f64), pub nhi: (f64, f64), pub gend: f64, pub nend: (f64, f64) }

pub struct ClassicWallsPhys<'a> { pub frame: &'a ClassicWalls, pub table: &'a WallTable, pub carlf: f64, pub carw: f64 }

impl ClassicWallsPhys<'_> {
    pub fn gaps(&self, st: &mut CwState, x: f64, z: f64, th: f64) -> Gaps {
        let w = self.table; let (carlf, carw) = (self.carlf, self.carw);
        let lp = st.last;
        if lp.0.is_nan() || hypot(x - lp.0, z - lp.1) > 60.0 { st.prev = f64::NAN; st.hint = 0; }
        let (lat, gx, gz, _best, bk, bu) = { let r = self.frame.locate_u(x, z, st.hint); (r.0, r.1, r.2, r.3, r.4, r.5) };
        st.hint = bk as i64;
        let sub = w.ref_sub; let sec = (bk - 1) / sub + 1; let f = (((bk - 1) % sub) as f64 + bu) / sub as f64;
        st.last = (x, z);
        let rf = if st.prev.is_nan() { lat } else { st.prev };
        let (mut lo, mut hi, _, _) = w.free_interval(sec, f, rf, rf);
        let nsec = w.strips.len(); let l = crate::max(w.seclen[sec - 1], 1.0);
        let (tx, tz) = (w.sgn * gz, -w.sgn * gx);
        let ext = carlf * (cos(th) * tx + sin(th) * tz).abs() + carw;
        let (mut gend, mut nend) = (f64::INFINITY, (0.0, 0.0));
        let inside = !(lo <= rf && rf <= hi);
        if inside && f * l < ext + 3.0 {
            let psec = if sec == 1 { nsec } else { sec - 1 };
            let (plo, phi, _, _) = w.free_interval(psec, 1.0, rf, rf);
            if plo <= rf && rf <= phi { lo = plo; hi = phi; gend = -f * l - ext; nend = (-tx, -tz); }
        } else if !inside && (1.0 - f) * l < ext + 3.0 {
            let qsec = if sec == nsec { 1 } else { sec + 1 };
            let (qlo, qhi, _, _) = w.free_interval(qsec, 0.0, lat, lat);
            if !(qlo <= lat && lat <= qhi) { gend = (1.0 - f) * l - ext; nend = (-tx, -tz); }
        } else if !inside && f * l < ext + 3.0 {
            let psec = if sec == 1 { nsec } else { sec - 1 };
            let (plo, phi, _, _) = w.free_interval(psec, 1.0, lat, lat);
            if !(plo <= lat && lat <= phi) { gend = f * l - ext; nend = (tx, tz); }
        }
        let reach0 = carlf + carw;
        if (lat - lo) - reach0 > 1.5 && (hi - lat) - reach0 > 1.5 && !gend.is_finite() {
            let rl = carlf * (cos(th) * gx + sin(th) * gz).abs();
            return Gaps { lat, lo, hi, glo: (lat - lo) - rl - carw, ghi: (hi - lat) - rl - carw, gx, gz, nlo: (gx, gz), nhi: (-gx, -gz), gend, nend };
        }
        let d = 0.02;
        let (loa, hia, _, _) = w.free_interval(sec, crate::max(f - d, 0.0), rf, rf);
        let (lob, hib, _, _) = w.free_interval(sec, crate::min(f + d, 1.0), rf, rf);
        let ds = (crate::min(f + d, 1.0) - crate::max(f - d, 0.0)) * l;
        let slo = if loa.is_finite() && lob.is_finite() && (lob - lo).abs() < 2.0 && (loa - lo).abs() < 2.0 { clamp((lob - loa) / ds, -3.0, 3.0) } else { 0.0 };
        let shi = if hia.is_finite() && hib.is_finite() && (hib - hi).abs() < 2.0 && (hia - hi).abs() < 2.0 { clamp((hib - hia) / ds, -3.0, 3.0) } else { 0.0 };
        let klo = (1.0 + slo * slo).sqrt(); let khi = (1.0 + shi * shi).sqrt();
        let nlo = ((gx - slo * tx) / klo, (gz - slo * tz) / klo);
        let nhi = ((-gx + shi * tx) / khi, (-gz + shi * tz) / khi);
        let rlo = carlf * (cos(th) * nlo.0 + sin(th) * nlo.1).abs(); let rhi = carlf * (cos(th) * nhi.0 + sin(th) * nhi.1).abs();
        let glo = (lat - lo) / klo - rlo - carw; let ghi = (hi - lat) / khi - rhi - carw;
        Gaps { lat, lo, hi, glo, ghi, gx, gz, nlo, nhi, gend, nend }
    }

    pub fn clamp(&self, st: &mut CwState, car: &mut CwCar) -> u32 {
        let pen = self.table.pen; let mut clamps = 0;
        let (mut lat, mut lo, mut hi) = (f64::NAN, f64::NAN, f64::NAN);
        for it in 1..=3 {
            let g = self.gaps(st, car.x, car.z, car.th);
            lat = g.lat; lo = g.lo; hi = g.hi;
            let _ = it;
            if crate::min(crate::min(g.glo, g.ghi), g.gend) >= -pen - 0.01 { break; }
            for (gap, (nx, nz)) in [(g.glo, g.nlo), (g.ghi, g.nhi), (g.gend, g.nend)] {
                if !(gap < -pen) { continue; }
                let push = -gap - pen;
                let (mut wx, mut wz) = car.world_velocity();
                let vn = wx * nx + wz * nz;
                if vn < 0.0 { wx -= vn * nx; wz -= vn * nz; }
                let (c, s) = (cos(car.th), sin(car.th));
                car.x += push * nx; car.z += push * nz;
                car.u = wx * c + wz * s; car.v = -wx * s + wz * c;
                clamps += 1;
                lat += (nx * g.gx + nz * g.gz) * push;
            }
        }
        st.last = (car.x, car.z);
        if lo < lat && lat < hi { st.prev = lat; }
        clamps
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CwCar { pub x: f64, pub z: f64, pub th: f64, pub th_i: f64, pub u: f64, pub v: f64 }
impl CwCar {
    pub fn from_world(x: f64, z: f64, th: f64, th_i: f64, wx: f64, wz: f64) -> CwCar { CwCar { x, z, th, th_i, u: wx * cos(th_i) + wz * sin(th_i), v: -wx * sin(th_i) + wz * cos(th_i) } }
    pub fn world_velocity(&self) -> (f64, f64) { (self.u * cos(self.th_i) - self.v * sin(self.th_i), self.u * sin(self.th_i) + self.v * cos(self.th_i)) }
}
