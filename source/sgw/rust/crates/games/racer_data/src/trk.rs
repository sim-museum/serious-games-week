// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::jmath::trig::{cos, sin};

const TRK: f64 = 19685.03937;

struct Rd<'a>(&'a [u8]);
impl Rd<'_> {
    fn u32(&self, o: usize) -> Result<u32, String> {
        if o + 4 > self.0.len() {
            return Err("BoundsError".into());
        }
        Ok(u32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]]))
    }
    fn i32(&self, o: usize) -> Result<i32, String> {
        self.u32(o).map(|v| v as i32)
    }
}

pub fn trk_centreline(b: &[u8], subdiv: i64, close_loop: bool) -> Result<Vec<(f64, f64)>, String> {
    let r = Rd(b);
    let traces = r.u32(12)? as usize;
    let sections = r.u32(16)? as usize;
    let wallsize = r.u32(20)? as usize;
    let secbase = 28 + 64 + sections * 4 + 32 * traces * sections + wallsize;
    let altbase = 28 + 64 + sections * 4;
    let mut toff = [0i32; 16];
    for (t, v) in toff.iter_mut().enumerate() {
        *v = r.i32(28 + t * 4)?;
    }
    if traces > 16 || traces == 0 {
        return Err("BoundsError".into());
    }
    let mut ctr = 0usize;
    for t in 1..traces {
        if toff[t].wrapping_abs() < toff[ctr].wrapping_abs() {
            ctr = t;
        }
    }
    let mut x = r.i32(altbase + ctr * 32 + 24)? as f64 / TRK;
    let mut y = r.i32(altbase + ctr * 32 + 28)? as f64 / TRK;
    let two_pi = 2.0 * std::f64::consts::PI;
    let pow32 = 4294967296.0f64;
    let ang = |s: usize| -> Result<f64, String> { Ok(r.i32(secbase + s * 52 + 12)? as f64 * two_pi / pow32) };
    let wrap = |d: f64| if d > std::f64::consts::PI { d - two_pi } else if d < -std::f64::consts::PI { d + two_pi } else { d };
    let sd = subdiv as f64;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for s in 0..sections {
        let l = r.i32(secbase + s * 52 + 8)? as f64 / TRK;
        let th0 = ang(s)?;
        let dth = wrap(ang((s + 1) % sections)? - th0);
        for k in 0..subdiv {
            let f = k as f64 / sd;
            pts.push((x, y));
            let ll = l / sd;
            let th = th0 + dth * f;
            if dth.abs() < 1e-5 {
                x += ll * cos(th);
                y += ll * sin(th);
            } else {
                let t1 = th + dth / sd;
                x += (ll / (dth / sd)) * (sin(t1) - sin(th));
                y += (ll / (dth / sd)) * (cos(th) - cos(t1));
            }
        }
    }
    if pts.len() > 2 && close_loop {
        let gx = pts[0].0 - pts[pts.len() - 1].0;
        let gz = pts[0].1 - pts[pts.len() - 1].1;
        let np = pts.len();
        for (i, p) in pts.iter_mut().enumerate() {
            let w = i as f64 / (np - 1) as f64;
            *p = (p.0 + gx * w, p.1 + gz * w);
        }
    }
    Ok(pts)
}

pub struct TrkAlt {
    pub s0: Vec<f64>,
    pub l: Vec<f64>,
    pub lat: Vec<f64>,
    pub coef: Vec<f64>,
    pub total: f64,
}

impl TrkAlt {
    pub fn nsec(&self) -> usize {
        self.l.len()
    }
    fn c(&self, sec: usize, tr: usize, c: usize) -> f64 {
        self.coef[sec + self.nsec() * (tr + self.lat.len() * c)]
    }

    pub fn height(&self, s: f64, lat: f64) -> f64 {
        let sm = jmod(s, self.total);
        let sec = searchsortedlast(&self.s0, sm).clamp(1, self.l.len()) - 1;
        let u = ((sm - self.s0[sec]) / self.l[sec].max(1e-6)).clamp(0.0, 1.0);
        let nt = self.lat.len();
        let l = lat.clamp(self.lat[0], self.lat[nt - 1]);
        let k = searchsortedlast(&self.lat, l).clamp(1, nt - 1) - 1;
        let f = (l - self.lat[k]) / (self.lat[k + 1] - self.lat[k]).max(1e-6);
        let h = |t: usize| ((self.c(sec, t, 3) * u + self.c(sec, t, 2)) * u + self.c(sec, t, 1)) * u + self.c(sec, t, 0);
        h(k) * (1.0 - f) + h(k + 1) * f
    }
}

pub fn jmod(x: f64, y: f64) -> f64 {
    let r = x % y;
    if r == 0.0 {
        0.0f64.copysign(y)
    } else if (r > 0.0) != (y > 0.0) {
        r + y
    } else {
        r
    }
}

pub fn searchsortedlast(v: &[f64], x: f64) -> usize {
    v.partition_point(|&e| e <= x)
}

pub fn trk_altitude(b: &[u8]) -> Result<TrkAlt, String> {
    let r = Rd(b);
    let traces = r.u32(12)? as usize;
    let sections = r.u32(16)? as usize;
    let wallsize = r.u32(20)? as usize;
    let mut toff = Vec::with_capacity(traces);
    for t in 0..traces {
        toff.push(r.i32(28 + t * 4)? as f64 / TRK);
    }
    let altbase = 28 + 64 + sections * 4;
    let secbase = altbase + 32 * traces * sections + wallsize;
    let mut l = Vec::with_capacity(sections);
    for s in 0..sections {
        l.push(r.i32(secbase + s * 52 + 8)? as f64 / TRK);
    }
    let mut s0 = vec![0.0f64; sections + 1];
    for s in 0..sections {
        s0[s + 1] = s0[s] + l[s];
    }
    let mut ord: Vec<usize> = (0..traces).collect();
    ord.sort_by(|&a, &c| toff[a].partial_cmp(&toff[c]).unwrap_or(std::cmp::Ordering::Equal));
    let mut coef = vec![0.0f64; sections * traces * 4];
    for s in 0..sections {
        for (k, &t) in ord.iter().enumerate() {
            let o = altbase + (s * traces + t) * 32;
            let at = |c: usize| s + sections * (k + traces * c);
            coef[at(0)] = r.i32(o + 12)? as f64 / TRK;
            coef[at(1)] = r.i32(o + 8)? as f64 / TRK;
            coef[at(2)] = r.i32(o + 4)? as f64 / TRK;
            coef[at(3)] = r.i32(o)? as f64 / TRK;
        }
    }
    let total = s0[sections];
    let lat = ord.iter().map(|&t| toff[t]).collect();
    Ok(TrkAlt { s0, l, lat, coef, total })
}
