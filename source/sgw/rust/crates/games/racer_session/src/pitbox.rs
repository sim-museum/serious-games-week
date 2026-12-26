// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::pitframe::PitFrame;
use racer_ai::{atan2, cos, hypot, sin};

pub const CAR67: (f64, f64) = (3.95, 1.70);
pub const CAR55: (f64, f64) = (4.05, 1.55);
pub const ROOM: (f64, f64) = (1.0, 0.8);
pub fn car_size(set55: bool) -> (f64, f64) { if set55 { CAR55 } else { CAR67 } }

#[derive(Clone, Debug, PartialEq)]
pub struct Stall { pub id: u8, pub k: i64, pub sd: f64, pub sl: f64, pub x: f64, pub z: f64, pub fwd: (f64, f64), pub side: (f64, f64), pub len: f64, pub wid: f64 }

impl Stall {
    pub fn th(&self) -> f64 { atan2(self.fwd.1, self.fwd.0) }
    pub fn local(&self, x: f64, z: f64) -> (f64, f64) {
        let (dx, dz) = (x - self.x, z - self.z);
        (dx * self.fwd.0 + dz * self.fwd.1, dx * self.side.0 + dz * self.side.1)
    }
    pub fn world(&self, a: f64, b: f64) -> (f64, f64) { (self.x + a * self.fwd.0 + b * self.side.0, self.z + a * self.fwd.1 + b * self.side.1) }
    pub fn contains(&self, x: f64, z: f64) -> bool { let (a, b) = self.local(x, z); a.abs() <= self.len / 2.0 && b.abs() <= self.wid / 2.0 }
    pub fn inside_share(&self, x: f64, z: f64, th: f64, car: (f64, f64)) -> f64 {
        let (c, s) = (cos(th), sin(th));
        let (na, nb) = (9, 5);
        let mut n = 0usize;
        for i in 0..na { for j in 0..nb {
            let a = car.0 * ((i as f64 + 0.5) / na as f64 - 0.5); let b = car.1 * ((j as f64 + 0.5) / nb as f64 - 0.5);
            if self.contains(x + a * c - b * s, z + a * s + b * c) { n += 1; }
        } }
        n as f64 / (na * nb) as f64
    }
    pub fn holds(&self, x: f64, z: f64, th: f64, car: (f64, f64)) -> bool {
        self.contains(x, z) && self.inside_share(x, z, th, car) >= racer_race::pit::STALL_INSIDE - 1e-9
    }
}

pub fn human_stall_k(pf: &PitFrame, nai: usize, id: u8) -> i64 {
    let hs = pf.human_stalls as i64; let j = id.max(1) as i64 - 1;
    if j <= hs { j } else { pf.stall_k(nai as i64 + j - hs) }
}

pub fn stall_at(pf: &PitFrame, k: i64) -> Option<(f64, f64)> {
    if !pf.stall_on || k < 0 { return None; }
    if let Some(s) = pf.stall_at(k) { return Some(s); }
    let n = pf.stalls.len();
    let Some((lo, hi)) = pf.lane else { return None };
    if n < 2 { return None; }
    let lap = pf.tlap;
    let (a, b) = (pf.stalls[0], pf.stalls[n - 1]);
    let step = (racer_ai::jmod(b.0 - a.0 + lap / 2.0, lap) - lap / 2.0) / (n - 1) as f64;
    if step.abs() < CAR55.0 + ROOM.0 + 0.5 { return None; }
    let (mut prev, span) = (b.0, racer_ai::jmod(hi - lo, lap));
    for j in n as i64..=k {
        let sd = racer_ai::jmod(b.0 + step * (j - (n as i64 - 1)) as f64, lap);
        let u = racer_ai::jmod(sd - lo, lap);
        if !(u >= 30.0 && u <= span - 30.0) { return None; }
        let (p, q) = (pf.tworld(prev, b.1), pf.tworld(sd, b.1));
        if hypot(q.0 - p.0, q.1 - p.1) < CAR55.0 + ROOM.0 + 0.5 { return None; }
        prev = sd;
    }
    Some((prev, b.1))
}

pub fn human_stall(pf: &PitFrame, nai: usize, id: u8, car: (f64, f64)) -> Option<Stall> {
    let k = human_stall_k(pf, nai, id);
    let (sd, sl) = stall_at(pf, k)?;
    let (x, z, _) = pf.tworld(sd, sl);
    let (a, b) = (pf.tworld(sd - 1.0, sl), pf.tworld(sd + 1.0, sl));
    let l = hypot(b.0 - a.0, b.1 - a.1).max(1e-9);
    let fwd = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let out = if sl < 0.0 { -1.0 } else { 1.0 };
    let o = pf.tworld(sd, sl + out);
    let (ox, oz) = (o.0 - x, o.1 - z);
    let ol = hypot(ox, oz).max(1e-9);
    let side = (ox / ol, oz / ol);
    Some(Stall { id, k, sd, sl, x, z, fwd, side, len: car.0 + ROOM.0, wid: car.1 + ROOM.1 })
}

pub fn human_stalls(pf: &PitFrame, nai: usize, humans: usize, car: (f64, f64)) -> Vec<Stall> {
    (1..=humans.clamp(1, 9) as u8).filter_map(|id| human_stall(pf, nai, id, car)).collect()
}

pub fn own_rule_on() -> bool { std::env::var("RACER_PITBOX").map_or(true, |v| v != "julia" && v != "0") }

#[cfg(test)]
mod tests {
    use super::*;
    fn stall() -> Stall { Stall { id: 1, k: 0, sd: 100.0, sl: -9.0, x: 10.0, z: 20.0, fwd: (1.0, 0.0), side: (0.0, -1.0), len: CAR67.0 + ROOM.0, wid: CAR67.1 + ROOM.1 } }

    #[test]
    fn a_car_centred_in_its_stall_holds_it_and_one_partly_in_does_not() {
        let s = stall();
        assert!(s.holds(10.0, 20.0, 0.0, CAR67), "centred");
        assert!(s.holds(10.4, 20.3, 0.05, CAR67), "a little off");
        assert!((s.inside_share(10.0, 20.0, 0.0, CAR67) - 1.0).abs() < 1e-12);
        assert!(s.contains(12.0, 20.0) && s.inside_share(12.0, 20.0, 0.0, CAR67) < 0.8 && !s.holds(12.0, 20.0, 0.0, CAR67));
        assert!(!s.holds(10.0, 21.0, 0.0, CAR67));
        assert!(!s.holds(10.0, 20.0, std::f64::consts::FRAC_PI_2, CAR67));
        assert!(!s.holds(17.7, 20.0, 0.0, CAR67));
    }

    #[test]
    fn the_stall_is_the_cars_real_size_plus_room() {
        assert!(CAR55.0 > CAR67.0 && CAR55.1 < CAR67.1, "the 1955 cars are longer and narrower");
        assert_eq!(car_size(true), CAR55);
        let s = stall();
        assert!((s.len - 4.95).abs() < 1e-12 && (s.wid - 2.5).abs() < 1e-12);
        assert!((s.th()).abs() < 1e-12);
        let (a, b) = s.local(11.0, 19.0);
        assert!((a - 1.0).abs() < 1e-12 && (b - 1.0).abs() < 1e-12, "the garage side is -z here");
        let w = s.world(a, b); assert!((w.0 - 11.0).abs() < 1e-12 && (w.1 - 19.0).abs() < 1e-12);
    }
}
