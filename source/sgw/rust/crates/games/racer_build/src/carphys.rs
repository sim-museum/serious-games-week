// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::session::WHEELBASE;

#[derive(Clone, Debug, PartialEq)]
pub struct CarPhys { pub name: &'static str, pub dm: f64, pub dl: f64, pub dtf: f64, pub dtr: f64, pub kr: f64, pub kp: f64 }

pub const CAR_PHYS_67: [CarPhys; 7] = [
    CarPhys { name: "Lotus",   dm: 0.0,   dl: 0.000,  dtf: 0.000,  dtr: 0.000,  kr: 1.0,            kp: 1.0 },
    CarPhys { name: "Eagle",   dm: 44.0,  dl: 0.036,  dtf: 0.000,  dtr: -0.025, kr: 9500.0 / 9000.0,  kp: 400.0 / 400.0 },
    CarPhys { name: "Ferrari", dm: 47.0,  dl: -0.013, dtf: -0.074, dtr: -0.114, kr: 10000.0 / 9000.0, kp: 390.0 / 400.0 },
    CarPhys { name: "Brabham", dm: 7.0,   dl: -0.025, dtf: -0.190, dtr: -0.152, kr: 8800.0 / 9000.0,  kp: 330.0 / 400.0 },
    CarPhys { name: "Cooper",  dm: 77.0,  dl: 0.077,  dtf: -0.029, dtr: -0.094, kr: 1.0,            kp: 355.0 / 400.0 },
    CarPhys { name: "Honda",   dm: 89.0,  dl: 0.041,  dtf: -0.060, dtr: -0.107, kr: 11500.0 / 9000.0, kp: 414.0 / 400.0 },
    CarPhys { name: "BRM",     dm: 125.0, dl: 0.025,  dtf: -0.025, dtr: -0.025, kr: 10500.0 / 9000.0, kp: 405.0 / 400.0 },
];

pub fn car_phys(name: &str) -> &'static CarPhys { CAR_PHYS_67.iter().find(|c| c.name == name).unwrap_or(&CAR_PHYS_67[0]) }
pub fn is_known(name: &str) -> bool { CAR_PHYS_67.iter().any(|c| c.name == name) }

impl CarPhys {
    pub fn is_lotus(&self) -> bool { self.name == "Lotus" }
    pub fn wheelbase(&self) -> f64 { WHEELBASE + self.dl }
    pub fn car_mass(&self, mass: f64) -> f64 { mass + self.dm }
    pub fn iscale(&self, mass: f64) -> (f64, f64, f64) {
        let mr = self.car_mass(mass) / mass;
        let w = self.wheelbase() / WHEELBASE;
        let lr = w * w;
        let t = (3.0 + self.dtf + self.dtr) / 3.0;
        let tr = t * t;
        (mr * lr, mr * tr, mr * lr)
    }
    pub fn gears6(&self) -> bool { self.name == "BRM" }
}

pub fn engine_spec(car: &str) -> racer_phys::enginetemp::EngineSpec {
    match crate::field::car55_key(car) {
        Some(k) => { let x = crate::xply::fig(k); let kr = crate::xply::kr(x); racer_phys::enginetemp::EngineSpec::period55(kr, crate::xply::car_kp55(x, kr)) }
        None => { let c = car_phys(car); racer_phys::enginetemp::EngineSpec::set67(c.kr, c.kp) }
    }
}

pub fn engine_temps_replay(car: &str, air_c: f64, frames: &[(f64, f64, f64, f64)]) -> Vec<(f64, f64)> {
    let mut e = racer_phys::enginetemp::EngineTemp::new(engine_spec(car), air_c, false);
    let mut out = Vec::with_capacity(frames.len());
    for (i, f) in frames.iter().enumerate() {
        if i > 0 { let p = frames[i - 1]; e.step(p.1, p.2, p.3, f.0 - p.0); }
        out.push((e.water(), e.oil()));
    }
    out
}

#[cfg(test)]
mod enginetemp_tests {
    #[test]
    fn every_car_has_its_engine_figures() {
        for c in super::CAR_PHYS_67.iter() { let s = super::engine_spec(c.name); assert!(!s.set55 && s.kr == c.kr && s.kp == c.kp); }
        for (k, n, _) in crate::field::ALL55.iter() {
            let s = super::engine_spec(k);
            eprintln!("enginetemp 1955 {k} {n}: kR {:.4} kP {:.4}", s.kr, s.kp);
            assert!(s.set55 && s.kr > 0.6 && s.kr < 1.1 && s.kp > 0.5 && s.kp < 1.2, "{k}: {s:?}");
        }
    }
}

#[cfg(test)]
mod enginetemp_replay_tests {
    use racer_phys::enginetemp::{drive_input, EngineTemp};
    #[test]
    fn the_15_hz_recompute_follows_the_live_run() {
        let mut live = EngineTemp::new(super::engine_spec("Lotus"), 25.6, false);
        let (mut frames, mut temps) = (Vec::new(), Vec::new());
        for i in 0..18000usize {
            let t = i as f64 / 60.0; let (r, th, v) = drive_input(t, 1.0);
            if i % 4 == 0 { frames.push((t, r, th, v)); temps.push((live.water(), live.oil())); }
            live.step(r, th, v, 1.0 / 60.0);
        }
        let re = super::engine_temps_replay("Lotus", 25.6, &frames);
        let worst = re.iter().zip(&temps).map(|(a, b)| (a.0 - b.0).abs().max((a.1 - b.1).abs())).fold(0.0, f64::max);
        eprintln!("enginetemp replay recompute: worst {worst:.3} C");
        assert!(worst < 0.5, "{worst}");
    }
}
