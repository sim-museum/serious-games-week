// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use racer_coach::analysis::Series;

pub const L: f64 = 2000.0;
pub fn profile(d: f64, early: f64) -> (f64, f64, f64) {
    let hair = |x: f64| ((x - 600.0) / 120.0).powi(2).min(1.0);
    let kink = |x: f64| ((x - 1400.0) / 60.0).powi(2).min(1.0);
    let v = 20.0 + 40.0 * hair(d).min(0.6 + 0.4 * kink(d));
    let braking = d > 470.0 - early && d < 600.0;
    let lifting = d > 1350.0 && d < 1400.0;
    (v, if braking || lifting { 0.0 } else { 1.0 }, if braking { 0.6 } else { 0.0 })
}
pub fn session(laps: &[(f64, bool)]) -> Series {
    let hz = 60.0; let (mut t, mut dist, mut speed, mut thr, mut brk, mut gear, mut surf) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut time = 0.0; let mut d: f64 = L - 300.0;
    let mut lap = 0usize;
    loop {
        let (early, reset) = if lap == 0 { (0.0, false) } else { laps.get(lap - 1).copied().unwrap_or((0.0, false)) };
        let (v, th, b) = profile(d, early);
        t.push(time); dist.push(d); speed.push(v); thr.push(th); brk.push(b); gear.push(if v < 30.0 { 2.0 } else { 4.0 }); surf.push(3.0);
        time += 1.0 / hz; d += v / hz;
        if reset && d > 1000.0 && d < 1000.0 + v / hz + 1e-9 { d += 200.0; }
        if lap > laps.len() && d > 50.0 { break; }
        if d >= L { d -= L; lap += 1; }
    }
    Series { hz, t, dist, speed, thr, brk, gear, surface: Some(surf) }
}
