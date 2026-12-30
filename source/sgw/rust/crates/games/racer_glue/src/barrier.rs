// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::walls::Solids;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct ClampCar { pub s: f64, pub d: f64, pub dv: f64, pub yaw: f64, pub lo: f64, pub hi: f64, pub in_pit: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch { NotApplicable = 0, Clear = 1, NeverClear = 2, Eased = 3, Blocked = 4, Bisected = 5 }
impl Branch { pub fn moved(self) -> bool { matches!(self, Branch::Eased | Branch::Bisected) } }

#[derive(Default, Clone, Debug)]
pub struct BarrierClamp { pub prev: HashMap<usize, f64>, pub clamps: u64 }

impl Solids {
    pub fn barrier_gap(&self, x: f64, z: f64, th: f64, obs: &dyn Fn(f64, f64, f64) -> Option<f64>) -> (f64, usize) {
        let (mut g, mut who) = (f64::INFINITY, 0usize);
        for k in 0..self.solids.len() {
            let o = self.solids[k];
            if (x - o.x).abs() > 12.0 + o.r || (z - o.z).abs() > 12.0 + o.r { continue; }
            let gk = self.car_gap(x, z, th, k).0;
            if gk < g { g = gk; who = k + 1; }
        }
        if let Some(go) = obs(x, z, th) { if go < g { g = go; who = 0; } }
        (g, who)
    }
}

impl BarrierClamp {
    pub fn step(&mut self, i: usize, car: &mut ClampCar, parked: bool, solids: &Solids, tworld: &dyn Fn(f64, f64) -> (f64, f64, f64), obs: &dyn Fn(f64, f64, f64) -> Option<f64>) -> Branch {
        if parked { self.prev.remove(&i); return Branch::NotApplicable; }
        if !(car.in_pit || !(car.lo - 0.5 <= car.d && car.d <= car.hi + 0.5)) { self.prev.remove(&i); return Branch::NotApplicable; }
        let gap = |d: f64| { let (x, z, _) = tworld(car.s, d); solids.barrier_gap(x, z, car.yaw, obs).0 };
        if gap(car.d) >= 0.0 { self.prev.insert(i, car.d); return Branch::Clear; }
        let Some(&dp) = self.prev.get(&i) else { return Branch::NeverClear };
        if gap(dp) < 0.0 {
            let away = if car.d > dp { -1.0 } else { 1.0 }; let mut dq = f64::NAN;
            for k in 1..=12 { let u = k as f64 / 20.0;  if gap(dp + away * u) >= 0.0 { dq = dp + away * u; break; } }
            if dq.is_nan() { return Branch::Blocked; }
            car.d = dq; if (-away) * car.dv > 0.0 { car.dv = 0.0; }
            self.prev.insert(i, dq); self.clamps += 1;
            return Branch::Eased;
        }
        let (mut a, mut b) = (0.0f64, 1.0f64);
        for _ in 0..10 { let u = 0.5 * (a + b); if gap(dp + u * (car.d - dp)) >= 0.0 { a = u } else { b = u } }
        let dn = dp + a * (car.d - dp);
        let sgn = if car.d > dp { 1.0 } else { -1.0 };
        car.d = dn; if sgn * car.dv > 0.0 { car.dv = 0.0; }
        self.prev.insert(i, dn); self.clamps += 1;
        Branch::Bisected
    }
}
