// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jmath::{basic, expo};

pub const LHV: f64 = 43.5e6;
pub const FUEL_KG_PER_L: f64 = 0.75;
const RHO_AIR: f64 = 1.15;
const CP_AIR: f64 = 1005.0;
pub const RPM_RUNNING: f64 = 300.0;
pub const H_MAX: f64 = 0.05;
const V_REF: f64 = 10.0;
const UA_EXP: f64 = 0.6;

const WOT_KNOTS: [(f64, f64); 15] = [(1875.0, 219.0), (2125.0, 231.0), (2375.0, 235.5), (3500.0, 235.5), (4400.0, 236.5), (4900.0, 255.0),
    (5400.0, 273.5), (5900.0, 288.5), (6400.0, 302.5), (6850.0, 311.0), (7150.0, 312.0), (7650.0, 307.5), (8100.0, 300.5), (8650.0, 284.5), (8900.0, 278.5)];
const THR_LOW: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.02), (0.2, 0.13), (0.3, 0.235), (0.4, 0.363), (0.5, 0.514), (0.6, 0.63), (0.7, 0.76), (0.8, 0.88), (0.9, 0.965), (1.0, 1.0)];
const THR_LO: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.01), (0.2, 0.11), (0.3, 0.212), (0.4, 0.294), (0.5, 0.449), (0.6, 0.570), (0.7, 0.706), (0.8, 0.850), (0.9, 0.96), (1.0, 1.0)];
const THR_HI: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.005), (0.2, 0.055), (0.3, 0.110), (0.4, 0.235), (0.5, 0.361), (0.6, 0.530), (0.7, 0.690), (0.8, 0.840), (0.9, 0.95), (1.0, 1.0)];
const EF_T0: f64 = 14.24;
const EF_K: f64 = 0.00389;
const REDLINE: f64 = 9500.0;

fn ramps(x: f64, k: &[(f64, f64)]) -> f64 {
    let mut t = k[0].1; let mut s0 = 0.0;
    for i in 0..k.len() - 1 {
        let s = (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0);
        t += (s - s0) * f64::max(0.0, x - k[i].0); s0 = s;
    }
    t
}
pub fn wot_torque(r: f64) -> f64 { ramps(r, &WOT_KNOTS) }
pub fn throttle_map(thr: f64, r: f64) -> f64 {
    let wr = ((r - 4750.0) / 2750.0).clamp(0.0, 1.4); let wl = ((4750.0 - r) / 1250.0).clamp(0.0, 1.8);
    let lo = ramps(thr, &THR_LO);
    lo + wr * (ramps(thr, &THR_HI) - lo) + wl * (ramps(thr, &THR_LOW) - lo)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineSpec {
    pub kr: f64, pub kp: f64, pub eta_ind: f64, pub idle_r: f64,
    pub a_wall: f64, pub a_piston: f64, pub b_fric_oil: f64,
    pub cm: f64, pub cc: f64, pub co: f64,
    pub ua_mc: f64, pub ua_mo: f64, pub ua_ma0: f64, pub ua_ma_v: f64,
    pub rad_a: f64, pub rad_ua0: f64, pub rad_kram: f64,
    pub oc_a: f64, pub oc_ua0: f64, pub oc_kram: f64, pub v_nat: f64,
    pub th_open: f64, pub th_full: f64, pub th_min: f64,
    pub warm_c: f64, pub warm_o: f64, pub warm_m: f64,
    pub set55: bool,
}

impl EngineSpec {
    const BASE: EngineSpec = EngineSpec { kr: 1.0, kp: 1.0, eta_ind: 0.31, idle_r: 2000.0, a_wall: 0.26, a_piston: 0.03, b_fric_oil: 0.6,
        cm: 88e3, cc: 46e3, co: 15.7e3, ua_mc: 8000.0, ua_mo: 1200.0, ua_ma0: 15.0, ua_ma_v: 1.5,
        rad_a: 0.27, rad_ua0: 4000.0, rad_kram: 0.30, oc_a: 0.06, oc_ua0: 830.0, oc_kram: 0.30, v_nat: 0.25,
        th_open: 78.0, th_full: 88.0, th_min: 0.03, warm_c: 75.0, warm_o: 70.0, warm_m: 78.0, set55: false };
    pub fn set67(kr: f64, kp: f64) -> EngineSpec {
        EngineSpec { kr, kp, rad_a: 0.27 * kp, rad_ua0: 4000.0 * kp, oc_a: 0.06 * kp, oc_ua0: 830.0 * kp, ..Self::BASE }
    }
    pub fn set55(kr: f64, kp: f64) -> EngineSpec {
        EngineSpec { kr, kp, eta_ind: 0.29, a_wall: 0.27, cm: 120e3, cc: 58.5e3, co: 20.9e3, ua_mc: 7000.0, ua_mo: 1000.0,
            rad_a: 0.22 * kp / 0.8, rad_ua0: 3200.0 * kp / 0.8, rad_kram: 0.35, oc_a: 0.06 * kp / 0.8, oc_ua0: 800.0 * kp / 0.8, oc_kram: 0.30,
            th_open: 70.0, th_full: 80.0, warm_c: 72.0, warm_o: 65.0, warm_m: 75.0, set55: true, ..Self::BASE }
    }
    pub fn period55(kr: f64, kp: f64) -> EngineSpec { EngineSpec { th_min: 1.0, ..Self::set55(kr, kp) } }
    pub fn has_thermostat(&self) -> bool { self.th_min < 1.0 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermalState { pub tm: f64, pub tc: f64, pub to: f64, pub fuel: f64 }
impl ThermalState {
    pub fn cold(ta: f64) -> ThermalState { ThermalState { tm: ta, tc: ta, to: ta, fuel: 0.0 } }
    pub fn warm(s: &EngineSpec) -> ThermalState { ThermalState { tm: s.warm_m, tc: s.warm_c, to: s.warm_o, fuel: 0.0 } }
}

pub fn engine_power(s: &EngineSpec, rpm: f64, thr: f64) -> (f64, f64, f64, f64) {
    if !(rpm > RPM_RUNNING) { return (0.0, 0.0, 0.0, 0.0); }
    let r = rpm / s.kr; let w = rpm * std::f64::consts::PI / 30.0; let k = s.kp / s.kr;
    let tf = EF_T0 + EF_K * r;
    let f = throttle_map(thr.clamp(0.0, 1.0), r).clamp(0.0, 1.0);
    let cut = 0.5 * (1.0 - expo::tanh((r - REDLINE) / 200.0));
    let pf = k * tf * w;
    let pidle = k * (EF_T0 + EF_K * s.idle_r) * (s.idle_r * s.kr * std::f64::consts::PI / 30.0);
    let pi = f64::max(k * f * (f64::max(wot_torque(r), 0.0) + tf) * cut * w, pidle);
    (pi, pf, pi - pf, pi / s.eta_ind)
}

pub fn air_speed(v: f64, kram: f64, vnat: f64) -> f64 { basic::hypot(kram * v.abs(), vnat, true) }
pub fn air_conductance(a: f64, ua0: f64, va: f64) -> f64 {
    let c = RHO_AIR * a * va * CP_AIR;
    let ua = ua0 * expo::pow(va / V_REF, UA_EXP);
    c * (1.0 - expo::exp(-ua / c))
}
pub fn thermostat_open(s: &EngineSpec, tc: f64) -> f64 { s.th_min + (1.0 - s.th_min) * ((tc - s.th_open) / (s.th_full - s.th_open)).clamp(0.0, 1.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    pub pi: f64, pub pf: f64, pub pb: f64, pub qf: f64, pub qwall: f64, pub qpist: f64, pub qexh: f64,
    pub qmc: f64, pub qmo: f64, pub qma: f64, pub qrad: f64, pub qoc: f64, pub dtm: f64, pub dtc: f64, pub dto: f64,
}

pub fn flows(s: &EngineSpec, st: &ThermalState, rpm: f64, thr: f64, v: f64, ta: f64) -> Flows {
    let (pi, pf, pb, qf) = engine_power(s, rpm, thr);
    let (qwall, qpist) = (s.a_wall * qf, s.a_piston * qf);
    let qexh = qf - pi - qwall - qpist;
    let qmc = s.ua_mc * (st.tm - st.tc);
    let qmo = s.ua_mo * (st.tm - st.to);
    let qma = (s.ua_ma0 + s.ua_ma_v * v.abs()) * (st.tm - ta);
    let qrad = thermostat_open(s, st.tc) * air_conductance(s.rad_a, s.rad_ua0, air_speed(v, s.rad_kram, s.v_nat)) * (st.tc - ta);
    let qoc = air_conductance(s.oc_a, s.oc_ua0, air_speed(v, s.oc_kram, s.v_nat)) * (st.to - ta);
    let dtm = (qwall + (1.0 - s.b_fric_oil) * pf - qmc - qmo - qma) / s.cm;
    let dtc = (qmc - qrad) / s.cc;
    let dto = (qpist + s.b_fric_oil * pf + qmo - qoc) / s.co;
    Flows { pi, pf, pb, qf, qwall, qpist, qexh, qmc, qmo, qma, qrad, qoc, dtm, dtc, dto }
}

pub fn step(st: &mut ThermalState, s: &EngineSpec, rpm: f64, thr: f64, v: f64, ta: f64, dt: f64) {
    if !(dt > 0.0) { return; }
    let n = f64::max(1.0, (dt / H_MAX).ceil()) as usize; let h = dt / n as f64;
    for _ in 0..n {
        let f = flows(s, st, rpm, thr, v, ta);
        st.tm += h * f.dtm; st.tc += h * f.dtc; st.to += h * f.dto;
        st.fuel += h * f.qf / LHV;
    }
}

pub fn drive_input(t: f64, kr: f64) -> (f64, f64, f64) {
    if t < 10.0 { return (2000.0 * kr, 0.0, 0.0); }
    let tau = (t - 10.0).rem_euclid(20.0);
    if tau < 12.0 { (kr * (6000.0 + 2800.0 * (tau / 3.0).rem_euclid(1.0)), 1.0, 25.0 + 45.0 * tau / 12.0) }
    else if tau < 15.0 { (kr * (8500.0 - 3000.0 * (tau - 12.0) / 3.0), 0.0, 70.0 - 45.0 * (tau - 12.0) / 3.0) }
    else { (kr * 6000.0, 0.4, 25.0) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineTemp { pub spec: EngineSpec, pub st: ThermalState, pub ta: f64, pub last: Flows }
impl EngineTemp {
    pub fn new(spec: EngineSpec, ta: f64, cold: bool) -> EngineTemp {
        EngineTemp { st: if cold { ThermalState::cold(ta) } else { ThermalState::warm(&spec) }, spec, ta, last: Flows::default() }
    }
    pub fn step(&mut self, rpm: f64, thr: f64, v: f64, dt: f64) {
        step(&mut self.st, &self.spec, rpm, thr, v, self.ta, dt);
        self.last = flows(&self.spec, &self.st, rpm, thr, v, self.ta);
    }
    pub fn water(&self) -> f64 { self.st.tc }
    pub fn oil(&self) -> f64 { self.st.to }
    pub fn fuel_kgh(&self) -> f64 { self.last.qf / LHV * 3600.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn steady(s: &EngineSpec, rpm: f64, thr: f64, v: f64) -> ThermalState {
        let mut st = ThermalState::warm(s);
        for _ in 0..72000 {
            let f = flows(s, &st, rpm, thr, v, 20.0);
            if f.dtm.abs().max(f.dtc.abs()).max(f.dto.abs()) < 1e-9 { break; }
            st.tm += 0.5 * f.dtm; st.tc += 0.5 * f.dtc; st.to += 0.5 * f.dto;
        }
        st
    }

    #[test]
    fn steady_state_at_full_power_and_its_energy_balance() {
        let s = EngineSpec::set67(1.0, 1.0);
        let st = steady(&s, 8000.0, 1.0, 60.0);
        assert!(st.tc > 85.0 && st.tc < 95.0 && st.to > 100.0 && st.to < 115.0, "{st:?}");
        let f = flows(&s, &st, 8000.0, 1.0, 60.0, 20.0);
        assert!(((f.pb + f.qexh + f.qrad + f.qoc + f.qma) / f.qf - 1.0).abs() < 1e-4, "{f:?}");
        let s55 = EngineSpec::set55(0.8, 0.8);
        let st = steady(&s55, 6400.0, 1.0, 60.0);
        assert!(st.tc > 80.0 && st.tc < 95.0 && st.tm > st.to && st.to > st.tc, "{st:?}");
    }

    #[test]
    fn warms_up_from_cold_in_a_minute_or_two_of_racing() {
        let s = EngineSpec::set67(1.0, 1.0);
        let mut e = EngineTemp::new(s, 20.0, true);
        let mut t70 = None;
        for i in 0..18000 {
            let t = i as f64 / 60.0; let (r, th, v) = drive_input(t, 1.0);
            e.step(r, th, v, 1.0 / 60.0);
            if t70.is_none() && e.water() >= 70.0 { t70 = Some(t); }
            assert!(e.water() < 100.0 && e.oil() < 115.0);
        }
        let t70 = t70.expect("warm");
        assert!(t70 > 30.0 && t70 < 180.0, "{t70}");
    }

    #[test]
    fn the_grid_heats_slowly_and_a_stopped_engine_cools() {
        let s = EngineSpec::set67(1.0, 1.0);
        let mut e = EngineTemp::new(s, 20.0, false);
        for _ in 0..3600 { e.step(2000.0, 0.0, 0.0, 1.0 / 60.0); }
        assert!(e.water() > s.warm_c && e.water() < s.warm_c + 5.0, "{}", e.water());
        let mut e = EngineTemp::new(s, 20.0, false);
        for _ in 0..600 { e.step(0.0, 0.0, 0.0, 1.0); }
        assert!(e.water() < s.warm_c && e.water() > 20.0 && e.st.fuel == 0.0);
    }

    #[test]
    fn faster_air_cools_more() {
        let s = EngineSpec::set67(1.0, 1.0);
        let g = |v: f64| air_conductance(s.rad_a, s.rad_ua0, air_speed(v, s.rad_kram, s.v_nat));
        assert!(g(0.0) < g(20.0) && g(20.0) < g(40.0) && g(40.0) < g(70.0));
        assert!(steady(&s, 8000.0, 1.0, 70.0).tc < steady(&s, 8000.0, 1.0, 50.0).tc);
    }

    #[test]
    fn the_thermostat_holds_a_light_load_in_its_band() {
        let s = EngineSpec::set67(1.0, 1.0);
        assert_eq!(thermostat_open(&s, s.th_open - 5.0), s.th_min);
        assert_eq!(thermostat_open(&s, s.th_full + 1.0), 1.0);
        let st = steady(&s, 5000.0, 0.3, 50.0);
        assert!(st.tc > s.th_open - 1.0 && st.tc < s.th_full, "{st:?}");
    }

    #[test]
    fn fuel_flow_matches_the_games_burn_table_at_full_throttle() {
        let (_, _, pb, qf) = engine_power(&EngineSpec::set67(1.0, 1.0), 8000.0, 1.0);
        assert!((qf / LHV * 3600.0 / 77.9 - 1.0).abs() < 0.05);
        let bsfc = qf / LHV * 3.6e9 / pb;
        assert!(bsfc > 270.0 && bsfc < 360.0, "{bsfc}");
    }
}
