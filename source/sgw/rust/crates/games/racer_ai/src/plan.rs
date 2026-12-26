// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::line::Line;
use crate::rng::Xoshiro;
use crate::{clamp, jmod, max, min, rint, fint};

#[derive(Clone, Debug, PartialEq)]
pub struct AiCar { pub s: f64, pub v: f64, pub lap: i64, pub lane: f64, pub tlane: f64, pub spin: f64, pub follow: f64, pub pace: f64, pub mishap: f64, pub vlane: f64 }

#[derive(Clone, Debug)]
pub struct PlanCfg {
    pub car_len: f64, pub car_wid: f64, pub rail: f64, pub pass_radius: f64, pub avoid_corner: bool,
    pub classicv: Option<Vec<f64>>, pub vt_brake: bool, pub brake_a: f64,
}

pub fn vtarget(l: &Line, c: &PlanCfg, s: f64, v: f64, amax: f64, vmax: f64, vmin: f64, scale: f64) -> f64 {
    if let Some(g) = &c.classicv {
        let n = g.len() as i64; let rec = l.total / n as f64;
        let i0 = (fint(jmod(s, l.total) / rec)).rem_euclid(n) + 1;
        let mut vt = g[(i0 - 1) as usize];
        let horizon = max(v * 2.2, 30.0); let mut off = rec;
        while off <= horizon {
            let k = (i0 - 1 + rint(off / rec)).rem_euclid(n) as usize;
            vt = min(vt, g[k]); off += rec;
        }
        return clamp(vt * scale, vmin, vmax * scale);
    }
    let k0 = max(l.k[l.locate(s).0], 1e-4);
    let horizon = max(v * 2.2, 30.0);
    if c.vt_brake {
        let mut vt = (amax / k0).sqrt();
        let mut off = 5.0;
        while off <= horizon {
            let kd = max(l.k[l.locate(s + off).0], 1e-4);
            let vc = (amax / kd).sqrt();
            vt = min(vt, (vc * vc + 2.0 * c.brake_a * off).sqrt());
            off += 6.0;
        }
        return clamp(vt * scale, vmin, vmax * scale);
    }
    let mut k = k0; let mut off = 5.0;
    while off <= horizon { k = max(k, l.k[l.locate(s + off).0]); off += 6.0; }
    clamp((amax / k).sqrt() * scale, vmin, vmax * scale)
}

pub fn plan(cars: &mut [AiCar], l: &Line, c: &PlanCfg, rng: &mut Xoshiro, player: (f64, f64, f64), others: &[(f64, f64, f64)], amax: f64, dt: f64, hold: bool, lanes: bool) -> Vec<f64> {
    let total = l.total; let (vmax, vmin, scale) = (74.0, 12.0, 1.0);
    let max_kappa = |s: f64, dist: f64| -> f64 {
        let mut k = 1e-4; let mut off = 0.0;
        while off <= dist { k = max(k, l.k[l.locate(s + off).0]); off += 6.0; }
        k
    };
    let mut vts = Vec::with_capacity(cars.len());
    for i0 in 0..cars.len() {
        let i = (i0 + 1) as f64;
        let gaffe = if rng.rand() < 0.0015 { 1.10 } else { 1.0 };
        if cars[i0].mishap > 0.0 { cars[i0].mishap -= dt; } else if rng.rand() < 8.0e-6 { cars[i0].mishap = 2.4; }
        let mish = if cars[i0].mishap > 0.0 { 0.22 } else { 1.0 };
        let car = cars[i0].clone();
        let mut vt = vtarget(l, c, car.s, car.v, amax, vmax, vmin, scale) * car.pace * gaffe * mish;
        let mut bg = f64::INFINITY; let mut res: Option<(f64, f64, f64)> = None;
        for (k, o) in cars.iter().enumerate() {
            if k == i0 { continue; }
            let g = jmod(o.s - car.s, total);
            if 0.0 < g && g < bg { bg = g; res = Some((g, o.lane, o.v)); }
        }
        { let g = jmod(player.0 - car.s, total); if 0.0 < g && g < bg { bg = g; res = Some((g, player.1, player.2)); } }
        for o in others { let g = jmod(o.0 - car.s, total); if 0.0 < g && g < bg { bg = g; res = Some((g, o.1, o.2)); } }
        let _ = bg;
        let gap = res.map_or(f64::INFINITY, |b| b.0); let blane = res.map_or(0.0, |b| b.1); let bv = res.map_or(f64::INFINITY, |b| b.2);
        let dlane = if res.is_none() { f64::INFINITY } else { (car.lane - blane).abs() };
        let tail = car.v * 0.9 + 10.0;
        let zone = max(car.v * 2.0, 45.0);
        let straight = max_kappa(car.s, zone) < 1.0 / c.pass_radius;
        let overlap = gap < c.car_len * 0.7;
        let patience = 1.2 + 1.8 * ((0.37 * i) % 1.0);
        let edge = bv + 1.0 < vt;
        if !lanes {
        } else if car.tlane == 0.0 {
            if gap < tail && dlane < 2.4 {
                cars[i0].follow += dt;
                if (cars[i0].follow > patience && edge && (straight || overlap)) || (!hold && bv < 5.0 && gap < tail) {
                    cars[i0].tlane = if blane >= 0.0 { -c.rail } else { c.rail };
                    cars[i0].follow = 0.0;
                } else if hold && gap < car.v * 0.6 + c.car_len {
                    vt = min(vt, bv);
                }
            } else {
                cars[i0].follow = max(0.0, cars[i0].follow - dt);
            }
        } else {
            if gap > car.v * 1.7 + 30.0 {
                cars[i0].tlane = 0.0;
            } else if !straight && !overlap {
                let imminent = gap < c.car_len * 1.6 && dlane < c.car_wid;
                if c.avoid_corner && imminent {
                    let side = if blane >= 0.0 { -1.0 } else { 1.0 };
                    cars[i0].tlane = side * min(c.rail, c.car_wid * 0.9);
                } else { cars[i0].tlane = 0.0; }
                vt = min(vt, bv);
            } else if hold && gap < car.v * 0.6 + c.car_len && dlane < 1.6 {
                vt = min(vt, bv);
            }
        }
        vts.push(vt);
    }
    vts
}
