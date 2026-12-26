// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cfg::Cfg;
use crate::{atan2, clamp, cos, hypot, jmod, rint, sin};

const REC: f64 = 3.0;

#[derive(Clone, Debug)]
pub struct PitFrame {
    s0: Vec<f64>, l: Vec<f64>, th0: Vec<f64>, kap: Vec<f64>, x0: Vec<f64>, y0: Vec<f64>, lx: Vec<f64>, lz: Vec<f64>, ls: Vec<f64>,
    gx: f64, gy: f64, lap: f64, a: f64, b: f64, tx: f64, tz: f64, sgn: f64,
    pub tlap: f64, dstep: f64, dsh: Vec<f64>,
    pit_v: Vec<f64>, pit_d: Vec<f64>, race_d: Vec<f64>,
    shift: Vec<f64>,
    pub stalls: Vec<(f64, f64)>, pub stall_on: bool,
    pub human_stalls: f64, pub stall_step: f64, pub clear: f64, pub ease: f64,
    pub pit_in: f64, pub pit_box: f64, pub pit_end: f64,
    pub lane: Option<(f64, f64)>,
}

impl PitFrame {
    pub fn from_cfg(c: &Cfg) -> Option<PitFrame> {
        if !c.has("pit_ref_S0") { return None; }
        let r = c.vf("pit_ref_s"); let t = c.vf("pit_T"); let m = c.vf("pit_misc");
        let stalls = c.m.get("PIT_STALLS").and_then(|v| v.as_array()).map(|a| a.iter().map(|e| { let e = c.vec_value(e); (e[0], e[1]) }).collect()).unwrap_or_default();
        Some(PitFrame {
            s0: c.vf("pit_ref_S0"), l: c.vf("pit_ref_L"), th0: c.vf("pit_ref_th0"), kap: c.vf("pit_ref_kap"), x0: c.vf("pit_ref_x0"), y0: c.vf("pit_ref_y0"),
            lx: c.vf("pit_ref_lx"), lz: c.vf("pit_ref_lz"), ls: c.vf("pit_ref_ls"),
            gx: r[0], gy: r[1], lap: r[2], a: r[3], b: r[4], tx: r[5], tz: r[6], sgn: r[7],
            tlap: t[0], dstep: t[1], dsh: c.vf("pit_dsh"),
            pit_v: c.vf_opt("pitline_pit_v").unwrap_or_default(), pit_d: c.vf_opt("pitline_pit_d").unwrap_or_default(), race_d: c.vf_opt("pitline_race_d").unwrap_or_default(),
            shift: c.vf("pit_shift"), stalls, stall_on: c.m.get("PITSTALL_ON").and_then(|v| v.as_bool()).unwrap_or(true),
            human_stalls: m[0], stall_step: m[1], clear: m[2], ease: m[3],
            pit_in: c.f("PIT_IN"), pit_box: c.f("PIT_BOX"), pit_end: c.f("PIT_END"),
            lane: c.vf_opt("PIT_LANE_DLONG").filter(|v| v.len() == 2 && v.iter().all(|x| x.is_finite())).map(|v| (v[0], v[1])),
        })
    }
    pub fn has_pit_line(&self) -> bool { !self.pit_d.is_empty() }

    fn sec(&self, s: f64) -> (usize, f64, f64) {
        let sm = jmod(s, self.lap);
        let last = self.s0.partition_point(|&v| v <= sm);
        let k = last.clamp(1, self.l.len()) - 1;
        (k, sm - self.s0[k], sm)
    }
    fn plane(&self, s: f64) -> (f64, f64, f64) {
        let (k, u, sm) = self.sec(s); let t0 = self.th0[k]; let kp = self.kap[k];
        let (x, y);
        if (kp * u).abs() < 1e-9 { x = self.x0[k] + u * cos(t0); y = self.y0[k] + u * sin(t0); }
        else { let r = 1.0 / kp; x = self.x0[k] + r * (sin(t0 + kp * u) - sin(t0)); y = self.y0[k] + r * (cos(t0) - cos(t0 + kp * u)); }
        let f = sm / self.lap;
        (x + self.gx * f, y + self.gy * f, t0 + kp * u)
    }
    pub fn world(&self, s: f64, d: f64) -> (f64, f64, f64) {
        let (mut x, mut y, th) = self.plane(s);
        x += -sin(th) * self.sgn * d; y += cos(th) * self.sgn * d;
        (self.a * x - self.b * y + self.tx, self.b * x + self.a * y + self.tz, th + atan2(self.b, self.a))
    }
    fn locate(&self, x: f64, z: f64, hint: i64) -> (f64, f64, i64) {
        let m = self.lx.len() as i64; let (mut best, mut bk, mut bu) = (f64::INFINITY, 1i64, 0.0);
        let (lo, hi) = if hint == 0 { (1, m) } else { (hint - 80, hint + 80) };
        for kk in lo..=hi {
            let k = crate::mod1(kk, m); let j = if k == m { 1 } else { k + 1 };
            let (ku, ju) = ((k - 1) as usize, (j - 1) as usize);
            let (ax, az) = (self.lx[ku], self.lz[ku]); let (vx, vz) = (self.lx[ju] - ax, self.lz[ju] - az); let l2 = vx * vx + vz * vz;
            let u = if l2 > 0.0 { clamp(((x - ax) * vx + (z - az) * vz) / l2, 0.0, 1.0) } else { 0.0 };
            let (dx, dz) = (x - (ax + u * vx), z - (az + u * vz)); let d2 = dx * dx + dz * dz;
            if d2 < best { best = d2; bk = k; bu = u; }
        }
        if hint != 0 && best > 30.0 * 30.0 { return self.locate(x, z, 0); }
        let mut s = jmod(self.ls[(bk - 1) as usize] + bu * 1.0, self.lap);
        for _ in 0..2 {
            let (wx, wz, th) = self.world(s, 0.0);
            s = jmod(s + ((x - wx) * cos(th) + (z - wz) * sin(th)) / hypot(self.a, self.b), self.lap);
        }
        let (wx, wz, th) = self.world(s, 0.0);
        let d = self.sgn * (-(x - wx) * sin(th) + (z - wz) * cos(th)) / hypot(self.a, self.b);
        (s, d, bk)
    }
    fn k(&self) -> f64 { self.lap / self.tlap }
    fn dshift(&self, sa: f64) -> f64 {
        let n = self.dsh.len() as i64; if n == 0 { return 0.0; }
        let t = jmod(sa, self.lap) / self.dstep; let k = t.floor(); let u = t - k; let k = k as i64;
        let a = self.dsh[(k.rem_euclid(n)) as usize]; let b = self.dsh[((k + 1).rem_euclid(n)) as usize];
        a + (b - a) * u
    }
    pub fn tworld(&self, s: f64, d: f64) -> (f64, f64, f64) { let sa = s * self.k(); self.world(sa, d + self.dshift(sa)) }
    pub fn tlocate(&self, x: f64, z: f64, hint: i64) -> (f64, f64, i64) { let (s, d, h) = self.locate(x, z, hint); (s / self.k(), d - self.dshift(s), h) }
    pub fn stall_hint(&self, stl: (f64, f64)) -> i64 {
        let nref = self.lx.len() as i64; let h0 = (rint(stl.0 * self.k())).rem_euclid(nref) + 1;
        let w = self.tworld(stl.0, stl.1); self.tlocate(w.0, w.1, h0).2
    }
    fn li(v: &[f64], s: f64) -> f64 {
        let n = v.len() as i64; let x = jmod(s, n as f64 * REC) / REC; let i = x.floor(); let u = x - i; let i = i as i64;
        let a = i.rem_euclid(n) as usize; let b = (i + 1).rem_euclid(n) as usize;
        v[a] * (1.0 - u) + v[b] * u
    }
    pub fn pit_lspeed(&self, s: f64) -> f64 { if self.has_pit_line() { Self::li(&self.pit_v, s) } else { f64::NAN } }
    pub fn pit_dlat_raw(&self, s: f64) -> f64 { Self::li(&self.pit_d, s) }
    pub fn race_dlat_raw(&self, s: f64) -> f64 { if self.race_d.is_empty() { f64::NAN } else { Self::li(&self.race_d, s) } }
    pub fn close(&self, s: f64) -> bool { self.has_pit_line() && !self.race_d.is_empty() && (Self::li(&self.pit_d, s) - Self::li(&self.race_d, s)).abs() < 2.0 }
    pub fn pit_dlat(&self, s: f64) -> f64 {
        self.pit_dlat_raw(s) + if self.shift.is_empty() { 0.0 } else { self.shift[(rint(s)).rem_euclid(self.shift.len() as i64) as usize] }
    }
    pub fn stall_at(&self, k: i64) -> Option<(f64, f64)> { if self.stall_on && 0 <= k && (k as usize) < self.stalls.len() { Some(self.stalls[k as usize]) } else { None } }
    pub fn stall_k(&self, i: i64) -> i64 { self.human_stalls as i64 + 1 + (i - 1) * self.stall_step as i64 }
    pub fn stall(&self, i: i64) -> Option<(f64, f64)> { if 1 <= i { self.stall_at(self.stall_k(i)) } else { None } }
    fn stall_line_dlat(&self, s: f64) -> f64 {
        if !(self.stall_on && !self.stalls.is_empty()) { return f64::NAN; }
        let (mut lo, mut hi, mut best, mut sl) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NAN);
        for st in &self.stalls { lo = crate::min(lo, st.0); hi = crate::max(hi, st.0); if (st.0 - s).abs() < best { best = (st.0 - s).abs(); sl = st.1; } }
        if lo - 5.0 <= s && s <= hi + 5.0 { sl } else { f64::NAN }
    }
    pub fn clear_dlat(&self, s: f64) -> f64 {
        let d = self.pit_dlat(s); let sl = self.stall_line_dlat(s);
        if !(self.clear > 0.0 && sl.is_finite()) { return d; }
        let dir = if sl < 0.0 { 1.0 } else { -1.0 };
        if dir * (d - sl) >= self.clear { d } else { sl + dir * self.clear }
    }
    pub fn target_dlat(&self, sg: f64, i: i64, rem: f64) -> f64 {
        let d = self.pit_dlat(sg);
        match self.stall(i) { None => d, Some(stl) => d + clamp(1.0 - (rem - 3.0) / self.ease, 0.0, 1.0) * (stl.1 - d) }
    }
}
