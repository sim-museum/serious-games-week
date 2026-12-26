// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{field, line::Line, plan::AiCar, racecraft::{Flags, Phys, SideMem, State}, rng::{Mt, Xoshiro}};
use crate::proj::project;

pub fn spawn_heading(al: &[(f64, f64)]) -> f64 {
    let base = 2.min(al.len() - 1); let mut j = base; let mut acc = 0.0;
    while acc < 8.0 && j < al.len() {
        acc += racer_ai::hypot(al[j].0 - al[j - 1].0, al[j].1 - al[j - 1].1); j += 1;
    }
    racer_phys::jmath::trig::atan2(al[j - 1].1 - al[base - 1].1, al[j - 1].0 - al[base - 1].0)
}

pub fn driver_talent(name: &str) -> Option<f64> {
    Some(match name { "J Clarkin" => 100.0, "D Gurnley" => 98.5, "J Stewell" => 98.0, "C Amond" => 97.5, "J Surtell" => 97.0, "J Brabbin" => 97.0, "G Hilliard" => 95.5, "J Bonnevik" => 91.0, _ => return None })
}
pub fn chassis_talent(chassis: &str) -> f64 {
    let h = chassis.chars().fold(7i64, |a, c| (a * 31 + c as i64) % 1_000_003);
    86.0 + 14.0 * (h % 1000) as f64 / 999.0
}
pub fn driver_aggr(knob: f64, driver: &str) -> f64 {
    let d = match driver { "J Clarkin" => 0.0, "D Gurnley" => 0.20, "J Stewell" => -0.05, "C Amond" => -0.15, "J Surtell" => 0.15, "J Brabbin" => 0.10, "G Hilliard" => 0.05, "J Bonnevik" => -0.20, _ => 0.0 };
    (knob + d).clamp(0.0, 1.0)
}
pub fn driver_skill(name: &str) -> Option<(f64, f64, f64, f64)> {
    Some(match name {
        "J Clarkin" => (0.996687, 1.026623, 1.011655, 1.046628), "D Gurnley" => (0.977114, 1.027569, 1.002342, 1.001717), "C Amond" => (1.026188, 0.995216, 1.010702, 0.990646),
        "J Brabbin" => (0.956994, 1.031787, 0.994390, 0.998780), "J Bonnevik" => (0.972326, 1.031888, 1.002107, 1.013717), "J Surtell" => (0.988446, 1.025597, 1.007022, 1.030422),
        "J Stewell" => (1.009761, 0.997347, 1.003554, 1.010000), "G Hilliard" => (0.968490, 1.031582, 1.000036, 1.019390), _ => return None })
}
pub fn driver_wet(name: &str) -> Option<f64> {
    Some(match name { "J Clarkin" => 0.6, "D Gurnley" => 1.0, "J Stewell" => 0.5, "C Amond" => 0.9, "J Surtell" => 0.8, "J Brabbin" => 0.9, "G Hilliard" => 1.0, "J Bonnevik" => 1.1, _ => return None })
}
pub fn wet_paces(drivers: &[&str], wet_pace: f64) -> Vec<f64> {
    drivers.iter().map(|d| { let p = 1.0 * wet_pace; match driver_wet(d) { Some(w) if wet_pace < 1.0 => p * ((1.0 - (1.0 - wet_pace) * w) / wet_pace), _ => p } }).collect()
}
pub fn driver_cons(name: &str) -> Option<f64> {
    Some(match name { "J Clarkin" => 99.0, "D Gurnley" => 96.0, "J Stewell" => 98.5, "C Amond" => 98.0, "J Surtell" => 96.5, "J Brabbin" => 97.5, "G Hilliard" => 97.5, "J Bonnevik" => 97.0, _ => return None })
}
pub fn field_constants(drivers: &[&str], paces: &[f64], knob_aggr: f64, spread_k: f64, mistake_rate: f64, wet_pace: f64) -> Option<(Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>)> {
    let sk: Vec<(f64, f64, f64, f64)> = drivers.iter().map(|d| driver_skill(d)).collect::<Option<_>>()?;
    let qm = sk.iter().map(|s| s.0).fold(f64::NEG_INFINITY, f64::max);
    let pm = paces.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let talent = sk.iter().zip(paces).map(|(s, p)| (1.0 - 1.25 * (1.0 - s.0 / qm)) * (1.0 - spread_k * (1.0 - p / pm))).collect();
    let aggr = drivers.iter().map(|d| driver_aggr(knob_aggr, d)).collect();
    let minskill = drivers.iter().map(|d| driver_cons(d).map(|c| c / 100.0)).collect::<Option<_>>()?;
    let mrate = sk.iter().map(|s| { let f = (0.4 + 2.5 * (1.03 - 0.5 * (s.1 + s.2)) / 0.07).max(0.2) * (1.0 + 3.0 * (s.3 - 1.0)).max(0.5);
        mistake_rate * f * (1.0 + 2.0 * (1.0 - wet_pace) / 0.155) }).collect();
    Some((talent, aggr, minskill, mrate))
}

pub fn chassis_minskill(chassis: &str) -> f64 {
    let h = chassis.chars().fold(11i64, |a, c| (a * 37 + c as i64) % 1_000_033);
    (94.0 + 5.0 * (h % 1000) as f64 / 999.0) / 100.0
}

pub fn field_constants_unrated(chassis: &[&str], paces: &[f64], knob_aggr: f64, spread_k: f64, mistake_rate: f64, wet_pace: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
    let pm = paces.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let talent = chassis.iter().zip(paces).map(|(c, p)| (0.9 + 0.1 * chassis_talent(c) / 100.0) * (1.0 - spread_k * (1.0 - p / pm))).collect();
    let aggr = chassis.iter().map(|_| knob_aggr.clamp(0.0, 1.0)).collect();
    let minskill = chassis.iter().map(|c| chassis_minskill(c)).collect();
    let mrate = chassis.iter().map(|_| mistake_rate * 1.0 * (1.0 + 2.0 * (1.0 - wet_pace) / 0.155)).collect();
    (talent, aggr, minskill, mrate)
}

pub fn talent_spec(chassis: &str, driver: &str) -> f64 { driver_talent(driver).unwrap_or_else(|| chassis_talent(chassis)) }

pub fn qualifying_order(seed: i64, paces: &[f64], talents: &[f64], form: f64, spread_k: f64, qnoise: f64) -> (Vec<usize>, Vec<f64>, Vec<f64>) {
    let mut mt = Mt::from_seed(seed);
    let e: Vec<field::Entry> = paces.iter().zip(talents).map(|(&pace, &talent)| field::Entry { pace, talent }).collect();
    let b = field::build(&mut mt, &e, form, spread_k, qnoise, true);
    let mut ix: Vec<usize> = (0..paces.len()).collect();
    ix.sort_by(|&a, &c| b.gridq[c].total_cmp(&b.gridq[a]));
    (ix, b.pace, b.gridq)
}

pub fn pregrid(order: &[usize]) -> Vec<(f64, f64, i64)> {
    let n = order.len(); let mut out = vec![(0.0, 0.0, 0i64); n];
    for (k, &ci) in order.iter().enumerate() { let rank = k + 1; out[ci] = (9.0 * (n + 1 - rank) as f64, if rank % 2 == 1 { -2.4 } else { 2.4 }, 0); }
    out
}

pub fn initial_state(line: &Line, dt: f64, seed: i64, slots: &[(f64, f64, i64)], paces: &[f64], player: (f64, f64, f64)) -> State {
    let n = slots.len();
    let ppr = project(line, player.0, player.1, None);
    let mut cars = Vec::with_capacity(n); let mut ph = Vec::with_capacity(n); let mut flags = Vec::with_capacity(n);
    let mut slp = std::collections::HashMap::new(); slp.insert(0i64, (dt, ppr.1, 0.0));
    for i in 0..n {
        let (s0, lane0, lap) = slots[i];
        let (x, _y, z, th) = line.pose_at(s0, lane0);
        let (s, lane) = project(line, x, z, Some(s0));
        cars.push(AiCar { s, v: 0.0, lap, lane, tlane: 0.0, spin: 0.0, follow: 0.0, pace: paces[i], mishap: 0.0, vlane: 0.0 });
        ph.push(Phys { x, z, th, v: 0.0, yaw: 0.0, tu: 0.0, tv: 0.0, wf: 0.0, wrl: 0.0, wrr: 0.0 });
        flags.push(Flags { onroad: true, out_t: f64::NAN, cool_t0: f64::NEG_INFINITY, ..Default::default() });
        slp.insert(i as i64 + 1, (dt, lane, 0.0));
    }
    let mut mt = Mt::from_seed(seed); field::advance(&mut mt, n, true);
    State { clock: 0.0, ddt: dt, ppr, pv: player.2, rng1: Xoshiro::from_seed(seed), rng2: mt, slp, env: vec![(dt, ppr.1)], dec: vec![], vprev: vec![],
        cars, ph, flags, tls: vec![], latv: vec![], lprev: vec![], ps: vec![], sm: vec![SideMem { lo: (f64::NEG_INFINITY, f64::NEG_INFINITY), hi: (f64::INFINITY, f64::NEG_INFINITY) }; 0],
        launch: Default::default(), mnext: vec![60.0; n], mist: Default::default(), spell: vec![(-1, -1); n], bk: Default::default(), own_pit: false, others: Vec::new() }
}

pub fn cfg_constants() -> serde_json::Map<String, serde_json::Value> {
    match serde_json::from_str(include_str!("../data/start_cfg_constants.json")) { Ok(serde_json::Value::Object(m)) => m, _ => unreachable!("the embedded constants table") }
}

pub fn race_cfg(line_total: f64, nai: usize, laps: i64) -> racer_race::input::Cfg {
    racer_race::input::Cfg { is_race: true, laps_r: laps, countdown: 5.0, hold_start: false, start_arm: false, arm_after: 0.0, arm_key: 0.0, practice_sec: 900.0, smoke_hold: 0.0,
        head_start: 0.0, inc_on: true, inc_limit: 15, inc_every: 7, inc_max: 35, bf_laps: 3, dt_kmh: 80.0, seq_s: 2.5, ail_total: line_total, cl_total: line_total, do_qual: false,
        s0_t: 0.09999999999999994, s0_laps: 0, s0_s: 0.0, nai }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pregrid_puts_pole_furthest_along_and_alternates_lanes() {
        let g = pregrid(&[4, 5, 0, 1, 2, 3]);
        assert_eq!(g[4], (54.0, -2.4, 0)); assert_eq!(g[5], (45.0, 2.4, 0)); assert_eq!(g[0], (36.0, -2.4, 0)); assert_eq!(g[3], (9.0, 2.4, 0));
    }
    #[test]
    fn heading_of_a_straight_line() {
        let al: Vec<(f64, f64)> = (0..30).map(|i| (100.0 - 0.5 * i as f64, -3.0)).collect();
        assert!((spawn_heading(&al) - std::f64::consts::PI).abs() < 1e-12);
    }
}
