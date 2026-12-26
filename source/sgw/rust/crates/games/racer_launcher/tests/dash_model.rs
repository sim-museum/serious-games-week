// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

use racer_launcher::dashmodel::*;
use racer_telem::stream as wire;

fn pkt(m: &mut DashModel, kv: &[&HashMap<String, f32>]) {
    let names = wire::names();
    let v: Vec<f32> = names.iter().map(|n| kv.iter().rev().find_map(|d| d.get(n)).copied().unwrap_or(0.0)).collect();
    m.feed_data(&v);
}
fn kv(pairs: &[(&str, f32)]) -> HashMap<String, f32> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn the_model_reads_the_stream_like_the_python() {
    let mut m = DashModel::new();
    m.feed_schema("watglen", "lotus", "x.toml", &wire::names());
    let mut temps = HashMap::new();
    for (i, wh) in WHEELS.iter().enumerate() {
        let (si, sm, so) = [(100.0, 106.0, 100.0), (100.0, 94.0, 100.0), (101.0, 101.0, 100.0), (96.0, 99.0, 104.0)][i];
        for (k, v) in [("si", si), ("sm", sm), ("so", so), ("ci", si - 5.0), ("cm", sm - 5.0), ("co", so - 5.0), ("spd", 40.0), ("kap", 0.0)] {
            temps.insert(format!("{wh}_{k}"), v);
        }
    }
    let base = kv(&[("speed", 40.0), ("rpm", 7000.0), ("gear", 3.0), ("throttle", 0.5), ("ontrack", 1.0), ("laps", 0.0), ("fuel", 50.0), ("tlo", 95.0), ("thi", 159.0), ("lsd", 1.0), ("dlaw", 1.0), ("drp", 30.0), ("drc", 60.0), ("dpl", 3.0), ("tlsd", 50.0), ("tcap", 100.0), ("tin", 500.0)]);
    for k in 0..400 {
        pkt(&mut m, &[&base, &temps, &kv(&[("t", k as f32 * 0.04), ("ay", if k % 2 == 1 { 5.0 } else { -5.0 })])]);
    }
    m.avg_mode = true;
    m.rec_mode = 0;
    assert!(m.armed, "the averages arm once the treads are warm");
    assert_eq!(m.advice(), [Some("red"), Some("cyan"), Some("green"), Some("yellow")], "middle hot red, middle cold cyan, even green, edges yellow");
    assert_eq!(tyre_advice(100.0, 100.0, 100.0, 1, false), Some("green"));
    assert_eq!(tyre_advice(101.0, 100.0, 100.0, 0, false), Some("green"));
    assert!(m.wsum[1] > 0.0 && m.wsum[2] > 0.0 && m.wsum[3] >= m.wsum[1], "the turn modes record in their own turns");
    assert!((m.diff_lock_factor(false) - 3.0 * 30f64.to_radians().cos()).abs() < 1e-6 && (m.diff_lock_factor(true) - 1.5).abs() < 1e-6, "DiLo = plates x cos(ramp) on the classic law");
    let t0 = 400.0 * 0.04;
    let mut sp = temps.clone();
    sp.insert("RL_spd".into(), 46.0);
    let hard = kv(&[("throttle", 0.9)]);
    for k in 0..5 {
        pkt(&mut m, &[&base, &hard, &sp, &kv(&[("t", (t0 + k as f64 * 0.04) as f32)])]);
    }
    pkt(&mut m, &[&base, &temps, &kv(&[("t", (t0 + 0.3) as f32)])]);
    for k in 0..5 {
        pkt(&mut m, &[&base, &hard, &sp, &kv(&[("t", (t0 + 0.4 + k as f64 * 0.04) as f32)])]);
    }
    assert_eq!(m.diff_hits, [2, 0], "acceleration hits: the spinning rear wheel scores once per slip");
    let mut lk = temps.clone();
    lk.insert("FR_spd".into(), 30.0);
    lk.insert("FR_kap".into(), -0.3);
    let brk = kv(&[("throttle", 0.0), ("brake", 0.8)]);
    for k in 0..5 {
        pkt(&mut m, &[&base, &brk, &lk, &kv(&[("t", (t0 + 1.0 + k as f64 * 0.04) as f32)])]);
    }
    assert!(m.brake_hits[1] == 1 && m.lock_hits[1] == 1 && m.brake_hits.iter().sum::<u32>() == 1, "braking hits + locks: the slow front right {:?} {:?}", m.brake_hits, m.lock_hits);
    assert_eq!(m.pink_brake, [0, 2, 0, 0], "the locked front right is pink in Brake Control");
    assert_eq!(m.pink_diff, [2, 0], "the rear left that spun stays pink in the differential");
    pkt(&mut m, &[&base, &kv(&[("throttle", 0.0), ("brake", 0.0)]), &temps, &kv(&[("t", (t0 + 1.3) as f32)])]);
    assert!(m.pink_brake == [0, 2, 0, 0] && m.pink_diff == [2, 0], "coasting (no test runs) holds both sections");
    pkt(&mut m, &[&base, &brk, &temps, &kv(&[("t", (t0 + 1.34) as f32)])]);
    assert_eq!(m.pink_brake, [0, 0, 0, 0], "braking with every wheel rolling clears Brake Control");
    let mut both = temps.clone();
    for (k, v) in [("FL_kap", -0.2), ("FR_kap", -0.2), ("FL_spd", 30.0), ("FR_spd", 30.0)] {
        both.insert(k.into(), v);
    }
    pkt(&mut m, &[&base, &brk, &both, &kv(&[("t", (t0 + 1.38) as f32)])]);
    assert_eq!(m.pink_brake, [1, 1, 0, 0], "both fronts locked together are pink by their slip ratio");
    pkt(&mut m, &[&base, &hard, &temps, &kv(&[("t", (t0 + 1.42) as f32)])]);
    assert_eq!(m.pink_diff, [0, 0], "under power with the rears gripping the differential clears");
    let mut spin = temps.clone();
    spin.insert("RL_kap".into(), 0.25);
    spin.insert("RR_kap".into(), 0.25);
    pkt(&mut m, &[&base, &hard, &spin, &kv(&[("t", (t0 + 1.46) as f32)])]);
    assert_eq!(m.pink_diff, [1, 1], "both rears spinning together are pink by their slip ratio");
    assert!(DashModel::led_red(&[16, 132, 100, 64], 1, 0) && !DashModel::led_red(&[16, 132, 100, 64], 0, 1) && !DashModel::led_red(&[16, 132, 100, 64], 2, 3) && !DashModel::led_red(&[43, 100, 0, 0], 1, 0) && !DashModel::led_red(&[20, 7], 0, 1), "wheel LEDs: red at 3x the partner's hits");
    pkt(&mut m, &[&base, &temps, &kv(&[("t", (t0 + 2.0) as f32), ("laps", 1.0), ("fuel", 47.5), ("lastlap", 80.5), ("nsec", 3.0), ("sl1", 20.1), ("sl2", 30.2), ("sl3", 30.2)])]);
    assert!(m.lap_times.last().is_some_and(|l| l.1 > 80.0) && (m.fuel_per_lap() - 2.5).abs() < 1e-3, "a lap: its time, sectors and fuel per lap");
    m.ended = true;
    m.ended = false;
    pkt(&mut m, &[&base, &temps, &kv(&[("t", 0.0)])]);
    assert!(m.diff_hits == [0, 0] && m.avg_mode, "a restart clears the counts, keeps the view");
}

#[test]
fn the_dash_screen_colours_and_the_readouts() {
    assert!(rpm_state(8899.0, 8900.0, 9500.0).is_none() && rpm_state(8900.0, 8900.0, 9500.0) == Some("yellow") && rpm_state(9450.0, 8900.0, 9500.0) == Some("yellow") && rpm_state(9453.0, 8900.0, 9500.0) == Some("red") && rpm_state(9700.0, 8900.0, 9500.0) == Some("red"), "blue below the shift light, yellow from it, red within 0.5 % of the limit");
    assert!(rpm_state(9000.0, f64::NAN, 9500.0).is_none() && rpm_state(9025.0, f64::NAN, 9500.0) == Some("yellow") && rpm_state(9100.0, 9600.0, 9500.0) == Some("yellow") && rpm_state(f64::NAN, 8900.0, 9500.0).is_none(), "no shift light: yellow from 95 % of the limit");
    assert_eq!(fmt_lap(83.456), "1:23.456");
    assert_eq!(fmt_lap(f64::NAN), "--:--.---");
    assert_eq!(fmt_lap(0.0), "--:--.---");
    assert_eq!(fmt_sec(31.2), "31.200");
    assert_eq!(fmt_sec(75.0), "1:15.000");
    assert_eq!(fmt_sec(-1.0), "--.---");
    assert_eq!(tyre_advice(100.0, 102.5, 100.0, 0, true), Some("green"));
    assert_eq!(tyre_advice(100.0, 102.5, 100.0, 0, false), Some("red"));
    assert_eq!(tyre_advice(100.0, 97.0, 100.0, 0, false), Some("cyan"));
    assert_eq!(tyre_advice(104.0, 100.0, 100.0, 0, false), Some("green"));
    assert_eq!(tyre_advice(106.0, 103.0, 100.0, 0, false), Some("yellow"));
    assert_eq!(tyre_advice(f64::NAN, 100.0, 100.0, 0, false), None);
    let mut m = DashModel::new();
    m.feed_schema("monza", "55s1", "", &wire::names());
    m.feed_data(&vec![f32::NAN; wire::names().len()]);
    assert!(m.car_damage().is_nan() && m.motor_health().is_nan(), "no damage fields: unknown");
    assert!(is_55(&m), "the car's name says 1955 when the stream has no carset");
    assert_eq!(session_name(&m), "Practice");
    let mut v = vec![f32::NAN; wire::names().len()];
    let at = |n: &str| wire::names().iter().position(|a| a == n).unwrap();
    v[at("dmg")] = 0.25;
    v[at("edmg")] = 0.1;
    v[at("session")] = 2.0;
    v[at("carset")] = 67.0;
    m.feed_data(&v);
    assert!((m.car_damage() - 25.0).abs() < 1e-4 && (m.motor_health() - 90.0).abs() < 1e-4);
    assert!(!is_55(&m));
    assert_eq!(session_name(&m), "Race");
    v[at("wrecked")] = 1.0;
    m.feed_data(&v);
    assert_eq!(m.car_damage(), 100.0, "wrecked is 100 % damage");
    let mut v = vec![f32::NAN; wire::names().len()];
    for (k, x) in [("gr3", 1.0f32), ("final", 3.0), ("revlimit", 6000.0), ("rw", 0.3)] {
        v[at(k)] = x;
    }
    m.feed_data(&v);
    let want = 6000.0 * 2.0 * std::f64::consts::PI / 60.0 / 3.0 * 0.3 * 3.6;
    assert!((m.top_speed_kmh(3) - want).abs() < 0.1);
}
