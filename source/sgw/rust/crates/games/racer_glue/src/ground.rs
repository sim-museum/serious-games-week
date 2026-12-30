// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, cos, sin};
use racer_data::surface::{mod1, TrackSurface};
use racer_data::trihat::TriangleHAT;
use racer_data::trk::{jmod, searchsortedlast, TrkAlt};

pub const TRK_CORR_LAT: [f64; 5] = [-5.0, -2.5, 0.0, 2.5, 5.0];

#[derive(Clone, Debug)]
pub struct GroundCfg {
    pub road_lat: f64,
    pub blend: f64,
    pub mesh_smooth: f64,
    pub stencil_guard: bool,
    pub ledge_guard: bool,
    pub ground_smooth: f64,
    pub step_guard_on: bool,
    pub wall_climb: f64,
    pub monza: bool,
    pub kerb_amp: f64,
    pub kerb_wave: f64,
    pub road_rough: f64,
    pub road_halfw: f64,
    pub tarmac_mu: bool,
    pub grass_mu: f64,
    pub lat_smooth: bool,
    pub roadhat_is_terrain0: bool,
    pub polyline: bool,
}
impl Default for GroundCfg {
    fn default() -> Self {
        GroundCfg { road_lat: 5.4, blend: 1.0, mesh_smooth: 1.0, stencil_guard: true, ledge_guard: true, ground_smooth: 1.0, step_guard_on: true,
            wall_climb: 3.0, monza: false, kerb_amp: 0.008, kerb_wave: 0.90, road_rough: 0.0, road_halfw: 9.0, tarmac_mu: true, grass_mu: 0.5,
            lat_smooth: false, roadhat_is_terrain0: false, polyline: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TrkCal { pub on: bool, pub sign: f64, pub off: f64, pub sscale: f64 }

#[derive(Clone, Debug)]
pub struct Corr { pub ds: f64, pub n: usize, pub t: Vec<f64>, pub cf: Vec<f64> }

pub struct Ground {
    pub cfg: GroundCfg,
    pub terrain: TriangleHAT,
    pub roadhat: Option<TriangleHAT>,
    pub kerbhat: Option<TriangleHAT>,
    pub objground: Option<TriangleHAT>,
    pub trksurf: TrackSurface,
    pub trksurf_g: TrackSurface,
    pub g_d: Vec<f64>,
    pub g_k: f64,
    pub alt: TrkAlt,
    pub cal: TrkCal,
    pub corr_on: bool,
    pub corr: Corr,
    pub laplen: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerGround { pub last_z: f64, pub on_track: bool, pub player_g: f64, pub hdg: f64, pub guard_hits: u64 }
impl Default for PlayerGround {
    fn default() -> Self { PlayerGround { last_z: 0.0, on_track: true, player_g: f64::NAN, hdg: f64::NAN, guard_hits: 0 } }
}

fn smoothblend(u: f64) -> f64 { let c = clamp(u, 0.0, 1.0); c * c * (3.0 - 2.0 * c) }

impl Ground {
    fn hat(&self, s: &TrackSurface, x: f64, z: f64) -> racer_data::surface::HatResult { s.hat(x, z, self.cfg.polyline) }

    pub fn trk_corr(&self, s: f64, lat: f64) -> f64 {
        if !self.corr_on { return 0.0; }
        let (t, n) = (&self.corr.t, self.corr.n);
        let u = jmod(s, self.laplen) / self.corr.ds;
        let i = u.floor() as i64; let f = u - i as f64;
        let l = clamp(lat, TRK_CORR_LAT[0], TRK_CORR_LAT[4]);
        let j = (((l - TRK_CORR_LAT[0]) / 2.5).floor() as i64 + 1).clamp(1, 4) as usize; let g = (l - TRK_CORR_LAT[j - 1]) / 2.5;
        let at = |k: i64, jj: usize| t[mod1(k, n) - 1 + n * (jj - 1)];
        let cr = |jj: usize| {
            let (p0, p1, p2, p3) = (at(i, jj), at(i + 1, jj), at(i + 2, jj), at(i + 3, jj));
            0.5 * (2.0 * p1 + (-p0 + p2) * f + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * (f * f) + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * (f * f * f))
        };
        let q0 = cr((j as i64 - 1).clamp(1, 5) as usize); let q1 = cr(j); let q2 = cr(j + 1); let q3 = cr((j as i64 + 2).clamp(1, 5) as usize);
        0.5 * (2.0 * q1 + (-q0 + q2) * g + (2.0 * q0 - 5.0 * q1 + 4.0 * q2 - q3) * (g * g) + (-q0 + 3.0 * q1 - 3.0 * q2 + q3) * (g * g * g))
    }
    pub fn trk_conf(&self, s: f64, lat: f64) -> f64 {
        if !self.corr_on { return 1.0; }
        let (c, n) = (&self.corr.cf, self.corr.n);
        let u = jmod(s, self.laplen) / self.corr.ds;
        let i = u.floor() as i64; let f = u - i as f64;
        let l = clamp(lat, TRK_CORR_LAT[0], TRK_CORR_LAT[4]);
        let j = (((l - TRK_CORR_LAT[0]) / 2.5).floor() as i64 + 1).clamp(1, 4) as usize; let g = (l - TRK_CORR_LAT[j - 1]) / 2.5;
        let at = |k: i64, jj: usize| c[mod1(k, n) - 1 + n * (jj - 1)];
        let a0 = at(i + 1, j) * (1.0 - f) + at(i + 2, j) * f;
        let a1 = at(i + 1, j + 1) * (1.0 - f) + at(i + 2, j + 1) * f;
        a0 * (1.0 - g) + a1 * g
    }
    pub fn trk_road(&self, s: f64, lat: f64) -> f64 {
        self.alt.height(s * self.cal.sscale, self.cal.sign * lat) + self.cal.off + self.trk_corr(s, lat)
    }
    pub fn ground_ribbon_ld(&self, ldg: f64) -> f64 {
        if self.g_d.is_empty() { return ldg * self.g_k; }
        let l = &self.trksurf_g.lapdist; let n = l.len();
        let i = searchsortedlast(l, ldg).clamp(1, n);
        let e = if i == n { self.trksurf_g.lap_length } else { l[i] };
        let f = clamp((ldg - l[i - 1]) / crate::max(e - l[i - 1], 1e-9), 0.0, 1.0);
        ldg * self.g_k + self.g_d[i - 1] * (1.0 - f) + self.g_d[mod1(i as i64 + 1, n) - 1] * f
    }

    pub fn mesh_ground(&self, x: f64, z: f64, reference: f64, fallback: bool) -> (f64, bool) {
        let mut h0 = self.terrain.hat3d(x, z, reference);
        if !h0.2 && reference != f64::INFINITY && fallback { h0 = self.terrain.hat3d(x, z, f64::INFINITY); }
        let ms = self.cfg.mesh_smooth;
        if !(h0.2 && ms > 0.0) { return (h0.0, h0.2); }
        let mut acc = h0.0; let mut n = 1.0;
        for (dx, dz) in [(ms, 0.0), (-ms, 0.0), (0.0, ms), (0.0, -ms)] {
            let h = self.terrain.hat3d(x + dx, z + dz, reference);
            if !h.2 { if self.cfg.stencil_guard { continue } else { return (h0.0, true) } }
            let wn = if self.cfg.stencil_guard { clamp((0.30 - (h.0 - h0.0).abs()) / 0.20, 0.0, 1.0) } else { 1.0 };
            acc += wn * h.0; n += wn;
        }
        (acc / n, true)
    }

    pub fn ground_road(&self, x: f64, z: f64) -> (f64, bool) {
        if self.cal.on {
            let hr = self.hat(&self.trksurf, x, z);
            if hr.found {
                let al = hr.lateral.abs();
                if al < self.cfg.road_lat + self.cfg.blend {
                    let ht = self.trk_road(hr.lapdist, hr.lateral);
                    let w = smoothblend((self.cfg.road_lat + self.cfg.blend - al) / self.cfg.blend) * self.trk_conf(hr.lapdist, hr.lateral);
                    if w >= 0.999 { return (ht, true); }
                    let (mut hm, ok) = self.mesh_ground(x, z, ht + 3.0, true);
                    if ok && self.cfg.ledge_guard && hm - ht > 0.3 {
                        let g = clamp((hm - ht - 0.3) / 0.3, 0.0, 1.0);
                        let (hm2, ok2) = self.mesh_ground(x, z, ht + 0.3, false);
                        if ok2 && hm2 > ht - 1.5 { hm = (1.0 - g) * hm + g * hm2; }
                    }
                    return (if ok { w * ht + (1.0 - w) * hm } else { ht }, true);
                }
            }
        }
        self.mesh_ground(x, z, f64::INFINITY, true)
    }

    pub fn kerb_bump(&self, x: f64, z: f64) -> f64 {
        let Some(k) = &self.kerbhat else { return 0.0 };
        if !k.hat3d(x, z, f64::INFINITY).2 { return 0.0; }
        let hc = self.hat(&self.trksurf, x, z);
        if hc.found { self.cfg.kerb_amp * 0.5 * (1.0 - cos(2.0 * std::f64::consts::PI * hc.lapdist / self.cfg.kerb_wave)) } else { 0.0 }
    }
    pub fn road_rough(&self, x: f64, z: f64) -> f64 {
        if !(self.cfg.road_rough > 0.0) { return 0.0; }
        const L: [f64; 8] = [0.6, 0.9, 1.4, 2.2, 3.4, 5.3, 8.2, 12.7];
        const C: [f64; 8] = [0.55, -0.35, 0.8, -0.6, 0.3, -0.9, 0.45, -0.25];
        const P: [f64; 8] = [0.3, 2.1, 4.4, 1.2, 5.6, 3.3, 0.9, 2.7];
        let hc = self.hat(&self.trksurf, x, z);
        if !hc.found { return 0.0; }
        let a: Vec<f64> = L.iter().map(|l| l.sqrt()).collect();
        let mut ss = 0.0; for v in &a { ss += v * v / 2.0; }
        let sc = ss.sqrt();
        let mut h = 0.0;
        for k in 0..8 { h += (a[k] / sc) * sin(2.0 * std::f64::consts::PI * (hc.lapdist + C[k] * hc.lateral) / L[k] + P[k]); }
        self.cfg.road_rough * h
    }
    pub fn objground_at(&self, x: f64, z: f64) -> f64 {
        let Some(o) = &self.objground else { return f64::NAN };
        if self.terrain.hat3d(x, z, f64::INFINITY).2 { return f64::NAN; }
        let r = o.hat3d(x, z, f64::INFINITY);
        if r.2 { r.0 } else { f64::NAN }
    }
    pub fn objground_ref(&self, x: f64, z: f64, reference: f64) -> f64 {
        let Some(o) = &self.objground else { return f64::NAN };
        if self.terrain.hat3d(x, z, f64::INFINITY).2 { return f64::NAN; }
        let r = o.hat3d(x, z, reference);
        if r.2 { r.0 } else { f64::NAN }
    }
    pub fn groundz_ai(&self, x: f64, z: f64) -> f32 {
        let (h, ok) = self.ground_road(x, z);
        if ok { (h + self.kerb_bump(x, z) + self.road_rough(x, z)) as f32 } else { self.objground_at(x, z) as f32 }
    }

    pub fn ground_smoothed(&self, st: &PlayerGround, x: f64, z: f64, g0: f64) -> f64 {
        let gs = self.cfg.ground_smooth;
        if gs <= 0.0 || !st.hdg.is_finite() || !(g0 > -900.0) { return g0; }
        let (hx, hz) = (cos(st.hdg), sin(st.hdg));
        let mut acc = g0; let mut nacc = 1;
        for d in [-2.0, -1.0, 1.0, 2.0] {
            let h = self.terrain.hat3d(x + hx * d * gs, z + hz * d * gs, f64::INFINITY);
            if !h.2 { return g0; }
            acc += h.0; nacc += 1;
        }
        (acc / nacc as f64) as f32 as f64
    }
    pub fn groundz(&self, st: &mut PlayerGround, x: f64, z: f64) -> f64 {
        let h = self.terrain.hat3d(x, z, f64::INFINITY);
        if h.2 && (!self.cfg.monza || h.0 <= st.last_z + self.cfg.wall_climb) { st.last_z = h.0; st.on_track = true; } else { st.on_track = false; }
        st.last_z
    }
    pub fn groundz_phys(&self, st: &mut PlayerGround, x: f64, y: f64) -> f32 {
        let mut g = self.groundz(st, x, y);
        if !(g > -900.0) { return f32::NAN; }
        g = self.ground_smoothed(st, x, y, g);
        if self.cal.on {
            let hr = self.hat(&self.trksurf_g, x, y);
            let hl = if self.cfg.lat_smooth { self.hat(&self.trksurf_g, x, y) } else { self.hat(&self.trksurf, x, y) };
            if hr.found && hl.found {
                let al = hl.lateral.abs(); let ld = self.ground_ribbon_ld(hr.lapdist);
                if al < self.cfg.road_lat + self.cfg.blend {
                    let ht = self.trk_road(ld, hl.lateral);
                    let w = smoothblend((self.cfg.road_lat + self.cfg.blend - al) / self.cfg.blend) * self.trk_conf(ld, hl.lateral);
                    let mut gm = g;
                    if w < 0.999 {
                        let hd = self.terrain.hat3d(x, y, ht + 3.0);
                        if hd.2 { gm = self.ground_smoothed(st, x, y, hd.0 as f32 as f64); }
                    }
                    g = (w * ht + (1.0 - w) * gm) as f32 as f64;
                }
            }
        }
        let gf = g + self.kerb_bump(x, y) + self.road_rough(x, y);
        if self.cfg.step_guard_on && !(st.player_g.is_nan() || gf <= st.player_g + self.cfg.wall_climb) {
            st.guard_hits += 1;
            return st.player_g as f32;
        }
        st.player_g = gf;
        gf as f32
    }

    pub fn wheel_mu(&self, cx: f64, cz: f64, c: f64, s: f64, xi: f64, yi: f64) -> f64 {
        let px = cx + xi * c - yi * s; let pz = cz + xi * s + yi * c;
        let hw = self.hat(&self.trksurf, px, pz);
        if !(hw.found && hw.lateral.abs() > self.cfg.road_halfw) { return 1.0; }
        let on_road = self.cfg.tarmac_mu && !self.cfg.roadhat_is_terrain0 && self.roadhat.as_ref().is_some_and(|r| r.hat3d(px, pz, f64::INFINITY).2);
        if on_road { 1.0 } else { self.cfg.grass_mu }
    }
}
