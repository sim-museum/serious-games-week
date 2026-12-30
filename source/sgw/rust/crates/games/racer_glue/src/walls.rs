// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, cos, hypot, jsign, max, sin};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid { pub x: f64, pub z: f64, pub r: f64, pub soft: bool }

#[derive(Clone, Debug)]
pub struct WallCfg {
    pub carhalf: f64, pub carw: f64, pub carlf: f64, pub car_circle: bool, pub railside: bool,
    pub classicw_on: bool, pub hit_out_ms: f64, pub hit_e: f64,
}
impl Default for WallCfg {
    fn default() -> Self { WallCfg { carhalf: 1.4, carw: 0.95, carlf: 1.05, car_circle: false, railside: true, classicw_on: true, hit_out_ms: 20.0, hit_e: 0.1 } }
}

pub struct Solids {
    pub cfg: WallCfg,
    pub solids: Vec<Solid>,
    pub boxes: Vec<Option<(f64, f64, f64)>>,
    pub rail_lo: usize,
    pub rail_hi: usize,
}

pub fn disc_gap(px: f64, pz: f64, ox: f64, oz: f64, r: f64) -> (f64, f64, f64) {
    let (dx, dz) = (px - ox, pz - oz); let d = hypot(dx, dz);
    if d < 1e-6 { return (-r, 1.0, 0.0); }
    (d - r, dx / d, dz / d)
}

pub fn box_gap(px: f64, pz: f64, ox: f64, oz: f64, hx: f64, hz: f64, phi: f64, rail: bool) -> (f64, f64, f64) {
    let (c, s) = (cos(phi), sin(phi));
    let (dx, dz) = (px - ox, pz - oz);
    let lx = c * dx + s * dz; let lz = -s * dx + c * dz;
    let (qx, qz) = (lx.abs() - hx, lz.abs() - hz);
    let (g, mut nlx, mut nlz);
    if qx > 0.0 || qz > 0.0 {
        let (ex, ez) = (max(qx, 0.0), max(qz, 0.0)); g = hypot(ex, ez);
        nlx = if qx > 0.0 { (ex / g).copysign(lx) } else { 0.0 };
        nlz = if qz > 0.0 { (ez / g).copysign(lz) } else { 0.0 };
        if rail && qz > 0.0 { nlx = 0.0; nlz = 1.0f64.copysign(lz); }
        return (g, c * nlx - s * nlz, s * nlx + c * nlz);
    }
    let mut g2 = max(qx, qz);
    if qx >= qz && !rail { nlx = 1.0f64.copysign(lx); nlz = 0.0 } else { nlx = 0.0; nlz = 1.0f64.copysign(lz) }
    if rail { g2 = qz; }
    g = g2;
    (g, c * nlx - s * nlz, s * nlx + c * nlz)
}

pub type RailInfo = (f64, f64, f64, f64);

impl Solids {
    pub fn solid_gap(&self, px: f64, pz: f64, k: usize) -> (f64, f64, f64) {
        let o = self.solids[k];
        match self.boxes.get(k).copied().flatten() {
            None => disc_gap(px, pz, o.x, o.z, o.r),
            Some((hx, hz, phi)) => box_gap(px, pz, o.x, o.z, hx, hz, phi, self.cfg.railside && self.rail_lo <= k + 1 && k + 1 <= self.rail_hi),
        }
    }
    pub fn car_gap(&self, x: f64, z: f64, th: f64, k: usize) -> (f64, f64, f64) {
        if self.cfg.car_circle { let (g, nx, nz) = self.solid_gap(x, z, k); return (g - self.cfg.carhalf, nx, nz); }
        let (c, s) = (cos(th), sin(th));
        let (gf, nfx, nfz) = self.solid_gap(x + self.cfg.carlf * c, z + self.cfg.carlf * s, k);
        let (gr, nrx, nrz) = self.solid_gap(x - self.cfg.carlf * c, z - self.cfg.carlf * s, k);
        if gf <= gr { (gf - self.cfg.carw, nfx, nfz) } else { (gr - self.cfg.carw, nrx, nrz) }
    }
    pub fn nearest(&self, x: f64, z: f64, th: f64) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for k in 0..self.solids.len() {
            let g = self.car_gap(x, z, th, k).0;
            match best { None => best = Some((k, g)), Some((_, bg)) => { if !bg.is_nan() && (g.is_nan() || g < bg) { best = Some((k, g)) } } }
        }
        best.map(|b| b.0)
    }
    pub fn solid_hit(&self, x: f64, z: f64, th: f64, v: f64, wv: (f64, f64), classicrail: bool, rail: &dyn Fn(usize) -> Option<RailInfo>) -> Option<[f64; 6]> {
        if v < 1.2 { return None; }
        for k in 0..self.solids.len() {
            let (gap, mut nx, mut nz) = self.car_gap(x, z, th, k);
            if gap >= 0.0 { continue; }
            if classicrail && self.cfg.classicw_on && self.rail_lo <= k + 1 && k + 1 <= self.rail_hi {
                if let Some((a3, b3, a4, a5)) = rail(k) {
                    let sg = if a3 >= b3 { 1.0 } else { -1.0 };
                    nx = sg * a4; nz = sg * a5;
                }
            }
            let o = self.solids[k]; let (dx, dz) = (x - o.x, z - o.z);
            let vn = wv.0 * nx + wv.1 * nz;
            if vn >= -0.3 { continue; }
            let across = -dx * sin(th) + dz * cos(th);
            let along = dx * cos(th) + dz * sin(th);
            let e = 0.45; let j = (1.0 + e) * (-vn);
            let lift = clamp(abs(across) / self.cfg.carhalf * (-vn) * 0.45, 0.0, 6.0);
            let droll = clamp(jsign(across) * lift * 0.8, -5.0, 5.0);
            let dpitch = clamp(jsign(along) * lift * 0.7, -4.0, 4.0);
            let dr = clamp(-jsign(across) * (-vn) * 0.04, -1.0, 1.0);
            return Some([j * nx, j * nz, dr, lift, droll, dpitch]);
        }
        None
    }
    pub fn ai_hit_scale(&self, ho: [f64; 6]) -> ([f64; 6], f64, bool) {
        let cl = hypot(ho[0], ho[1]) / 1.45;
        let crash = cl > self.cfg.hit_out_ms;
        let f = (1.0 + if crash { 0.0 } else { self.cfg.hit_e }) / 1.45;
        ([ho[0] * f, ho[1] * f, ho[2] * f, ho[3], ho[4], ho[5]], cl, crash)
    }
}
fn abs(x: f64) -> f64 { x.abs() }

#[derive(Clone, Debug)]
pub struct ContactCfg {
    pub spring_dmax: f64, pub vn_out_max: f64, pub dvmax: f64, pub dvmax_soft: f64, pub soft_override: f64, pub elastic_wall: bool,
    pub fence: f64, pub fence_grace: f64, pub fence_far: f64, pub runoff_w: f64,
}
impl Default for ContactCfg {
    fn default() -> Self { ContactCfg { spring_dmax: 0.25, vn_out_max: 0.25, dvmax: 8.0, dvmax_soft: 1.0, soft_override: f64::NAN, elastic_wall: false, fence: 13.0, fence_grace: 2.5, fence_far: 16.0, runoff_w: 20.0 } }
}
impl ContactCfg {
    fn soft_dvmax(&self, d: f64) -> f64 {
        if self.soft_override.is_finite() { self.soft_override } else { self.dvmax_soft + (self.dvmax - self.dvmax_soft) * clamp((d - 0.3) / 0.5, 0.0, 1.0) }
    }
    pub fn contact_force(&self, d: f64, nx: f64, nz: f64, vn: f64, th: f64, soft: bool, dt: f64) -> (f64, f64, f64) {
        let (m, arm) = (617.0, 1.4);
        if d <= 0.0 { return (0.0, 0.0, 0.0); }
        let (k, c, give) = if soft { (8.0e4, 7.0e4, 0.3) } else if self.elastic_wall { (4.0e5, 1.5e5, 0.0) } else { (1.0e5, 3.0e5, 0.05) };
        let deff = max(d - give, 0.0);
        let dspring = crate::min(deff, self.spring_dmax);
        let damp = -c * vn;
        let mut fn_ = max(k * dspring + damp, 0.0);
        fn_ = crate::min(fn_, m * (if soft { self.soft_dvmax(d) } else { self.dvmax }) / max(dt, 1e-3));
        fn_ = crate::min(fn_, m * max(self.vn_out_max - vn, 0.0) / max(dt, 1e-3));
        if vn > 0.0 && d > 0.0 {
            fn_ = -m * max(vn - self.vn_out_max, 0.0) / max(dt, 1e-3);
            if soft { fn_ = max(fn_, -m * self.soft_dvmax(d) / max(dt, 1e-3)); }
        }
        let (c_, s_) = (cos(th), sin(th));
        let fx = fn_ * (nx * c_ + nz * s_); let fy = fn_ * (-nx * s_ + nz * c_);
        let rx = (-nx * c_ - nz * s_) * arm; let ry = (nx * s_ - nz * c_) * arm;
        (fx, fy, rx * fy - ry * fx)
    }
    pub fn cap_total_contact(&self, fx: f64, fy: f64, vbx: f64, vby: f64, dt: f64) -> (f64, f64, f64) {
        let m = 617.0;
        let f = hypot(fx, fy);
        if f <= 1e-9 { return (fx, fy, 1.0); }
        let (ux, uy) = (fx / f, fy / f);
        let v_along = vbx * ux + vby * uy;
        let fmax = m * crate::min(self.dvmax, max(self.vn_out_max - v_along, 0.0)) / max(dt, 1e-3);
        if f <= fmax { return (fx, fy, 1.0); }
        let sc = fmax / f;
        (fx * sc, fy * sc, sc)
    }
}

impl Solids {
    pub fn solid_contact(&self, cc: &ContactCfg, x: f64, z: f64, th: f64, dt: f64, wv: (f64, f64), rail: &dyn Fn(usize) -> Option<RailInfo>) -> [f64; 6] {
        let (mut fx, mut fy, mut mz, mut peak, mut hardpk, mut closing) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for k in 0..self.solids.len() {
            let soft = self.solids[k].soft;
            let (gap, mut nx, mut nz) = self.car_gap(x, z, th, k);
            if gap >= 0.0 { continue; }
            if self.cfg.classicw_on && self.rail_lo <= k + 1 && k + 1 <= self.rail_hi {
                if let Some((a3, b3, a4, a5)) = rail(k) { let sg = if a3 >= b3 { 1.0 } else { -1.0 }; nx = sg * a4; nz = sg * a5; }
            }
            let vn = wv.0 * nx + wv.1 * nz;
            let (f1, f2, m1) = cc.contact_force(-gap, nx, nz, vn, th, soft, dt);
            fx += f1; fy += f2; mz += m1; peak = max(peak, hypot(f1, f2));
            if !soft { hardpk = max(hardpk, hypot(f1, f2)); closing = max(closing, -vn); }
        }
        if fx != 0.0 || fy != 0.0 {
            let (c_, s_) = (cos(th), sin(th));
            let vbx = wv.0 * c_ + wv.1 * s_; let vby = -wv.0 * s_ + wv.1 * c_;
            let (a, b, sc) = cc.cap_total_contact(fx, fy, vbx, vby, dt);
            fx = a; fy = b; mz *= sc;
        }
        [fx, fy, mz, peak, hardpk, closing]
    }
}

pub fn bump_velocity(th: f64, u: f64, v: f64, dvx: f64, dvz: f64) -> (f64, f64) {
    let (c, s) = (cos(th), sin(th));
    let wvx = u * c - v * s + dvx; let wvz = u * s + v * c + dvz;
    (wvx * c + wvz * s, -wvx * s + wvz * c)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FenceState { pub gx: f64, pub gz: f64, pub off: f64, pub bnd: [f64; 9] }
#[derive(Clone, Copy, Debug)]
pub struct FenceIn {
    pub ontrack: bool, pub hr_found: bool, pub hr_lateral: f64, pub runoff_lat: f64, pub x: f64, pub z: f64, pub v: f64, pub th: f64, pub dt: f64,
    pub wv: (f64, f64), pub wrecked: bool, pub ffb: f64,
}
impl ContactCfg {
    pub fn fence_step(&self, road_halfw: f64, st: &mut FenceState, i: &FenceIn) -> (f64, Option<(f64, f64)>) {
        let mut ffb = i.ffb; let mut seal = None;
        let b = &mut st.bnd;
        if i.ontrack {
            st.gx = i.x; st.gz = i.z; st.off = 0.0; b[0] = 0.0; b[1] = 0.0; b[2] = 0.0;
        } else if (i.hr_found && i.hr_lateral.abs() < road_halfw) || (self.runoff_w > 0.0 && i.runoff_lat.abs() < self.runoff_w) {
            st.gx = i.x; st.gz = i.z; st.off = 0.0; b[0] = 0.0; b[1] = 0.0; b[2] = 0.0; b[3] = 0.0;
        } else {
            st.off += i.v * (if i.dt > 1e-4 { i.dt } else { 1.0 / 60.0 });
            let (mut nwx, mut nwz) = (st.gx - i.x, st.gz - i.z); let mut nl = hypot(nwx, nwz);
            if nl < 1e-3 { nwx = cos(i.th + std::f64::consts::PI); nwz = sin(i.th + std::f64::consts::PI); nl = 1.0; }
            nwx /= nl; nwz /= nl;
            if nl > self.fence_grace {
                let vn = i.wv.0 * nwx + i.wv.1 * nwz;
                let gdt = if i.dt > 1e-4 { i.dt } else { 1.0 / 60.0 };
                let (bfx, bfy, bmz) = self.contact_force(nl - self.fence_grace, nwx, nwz, vn, i.th, false, gdt);
                b[0] = bfx; b[1] = bfy; b[2] = bmz; b[3] = hypot(bfx, bfy);
                b[4] = nl - self.fence_grace; b[5] = vn; b[6] = st.off; b[7] = nwx; b[8] = nwz;
                ffb = clamp(-vn * 0.05, -1.0, 1.0);
                if nl > self.fence_grace + self.fence_far {
                    seal = Some(if i.wrecked { (i.x, i.z) } else { (st.gx, st.gz) });
                    b[0] = 0.0; b[1] = 0.0; b[2] = 0.0; b[3] = 0.0; st.off = 0.0;
                }
            } else { b[0] = 0.0; b[1] = 0.0; b[2] = 0.0; b[3] = 0.0; }
        }
        (ffb, seal)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BumpState { pub th: f64, pub u: f64, pub v: f64, pub r: f64, pub w: f64, pub pp: f64, pub q: f64 }
pub fn bump3d(s: &BumpState, dvx: f64, dvz: f64, dr: f64, dvy: f64, dpp: f64, dq: f64) -> (BumpState, f64) {
    let (nu, nv) = bump_velocity(s.th, s.u, s.v, dvx, dvz);
    let mut o = *s; o.u = nu; o.v = nv;
    if dr != 0.0 { o.r = s.r + dr; }
    if dvy != 0.0 { o.w = s.w + dvy; }
    if dpp != 0.0 { o.pp = s.pp + dpp; }
    if dq != 0.0 { o.q = s.q + dq; }
    (o, (nu * nu + nv * nv).sqrt())
}
