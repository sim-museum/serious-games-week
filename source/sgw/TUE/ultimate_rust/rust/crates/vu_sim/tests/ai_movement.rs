// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};
use vu_sim::player_state::PlayerState;

fn legs(quick: f64, endurance: f64) -> PlayerState {
    let mut p = PlayerState::new(0, 0, 1);
    p.speed = 6.95;
    p.fv = true;
    p.set_qualities(quick, endurance);
    p
}

fn run(p: &mut PlayerState, pace: f64) {
    p.goal = p.pos + Vec3::new(50.0, 0.0, 0.0);
    p.sprint = true;
    p.pace = pace;
    p.move_(DT);
}

fn splits(quick: f64, pace: f64) -> (f64, f64) {
    let mut p = legs(quick, 0.5);
    let (mut t, mut out) = (0.0, vec![]);
    for mark in [5.0, 10.0] {
        while (p.pos.x as f64) < mark {
            run(&mut p, pace);
            t += DT;
        }
        out.push(t);
    }
    (out[0], out[1])
}

#[test]
fn starts_match_the_footage_and_quickness_spreads_them() {
    println!("quickness -> push m/s2: 5 m / 10 m all-out | at a 0.85 effort (a cut's median)");
    let mut all = vec![];
    for q in [0.15, 0.3, 0.5, 0.7, 0.85, 0.95] {
        let (a5, a10) = splits(q, 0.0);
        let (c5, c10) = splits(q, 0.85 * 6.95);
        println!("{q:4.2} -> {:.2}: {a5:.2} s / {a10:.2} s | {c5:.2} s / {c10:.2} s", legs(q, 0.5).accel);
        all.push((a5, a10, c5, c10));
    }
    let avg = all[2];
    assert!((avg.0 - 1.70).abs() < 0.12, "5 m {avg:?}");
    assert!(avg.1 > 2.45 && avg.3 < 3.0, "10 m {avg:?}");
    let quick = all[5];
    assert!(quick.0 < 1.45 && quick.1 < 2.5, "the quickest {quick:?}");
    assert!(all[0].0 > avg.0 + 0.1, "the slow {:?}", all[0]);
}

#[test]
fn a_run_fades_little_and_repeated_cuts_cost_a_few_per_cent() {
    println!("s of flat-out running -> speed m/s (energy): stamina 0.2 | 0.5 | 0.8");
    let mut rows = vec![];
    for secs in [2.0, 4.0, 8.0, 15.0, 30.0] {
        let mut r = vec![];
        for e in [0.2, 0.5, 0.8] {
            let mut p = legs(0.5, e);
            for _ in 0..(secs / DT).round() as usize {
                run(&mut p, 0.0);
            }
            r.push((p.vel.length(), p.energy));
        }
        println!("{secs:4.0} s: {:.2} ({:.2}) | {:.2} ({:.2}) | {:.2} ({:.2})", r[0].0, r[0].1, r[1].0, r[1].1, r[2].0, r[2].1);
        rows.push(r);
    }
    assert!(rows[1][1].1 > 0.85, "{:?}", rows[1]);
    assert!(rows[4][0].0 < rows[4][2].0 - 0.3, "{:?}", rows[4]);
    let mut ratio = vec![];
    for (gap, pace) in [(2.0, 3.0), (10.0, 1.3)] {
        let mut p = legs(0.5, 0.5);
        let mut peaks = vec![];
        for _ in 0..6 {
            let mut pk: f64 = 0.0;
            p.vel = Vec3::ZERO;
            for _ in 0..(4.0 / DT) as usize {
                run(&mut p, 0.0);
                pk = pk.max(p.vel.length());
            }
            peaks.push(pk);
            for _ in 0..(gap / DT) as usize {
                p.sprint = false;
                p.pace = pace;
                p.goal = p.pos + Vec3::new(10.0, 0.0, 0.0);
                p.move_(DT);
            }
        }
        println!("six 4 s cuts, {gap} s at {pace} m/s between: peaks {} (energy at the end {:.2})", peaks.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(" "), p.energy);
        ratio.push(peaks[5] / peaks[0]);
    }
    assert!(ratio[0] < 0.99 && ratio[0] > 0.9, "back to back {ratio:?}");
    assert!(ratio[1] > 0.99, "with rests {ratio:?}");
}

#[test]
fn a_run_ends_in_a_stop_and_a_jog_stops_easily() {
    for (v0, name) in [(6.0, "run"), (3.0, "jog")] {
        let mut p = legs(0.5, 0.5);
        p.vel = Vec3::new(v0, 0.0, 0.0);
        p.goal = Vec3::new(if v0 > 4.0 { 2.5 } else { 2.0 }, 0.0, 0.0);
        let mut best: f64 = 0.0;
        let mut hist = vec![v0];
        for _ in 0..(3.0 / DT) as usize {
            p.pace = 1.0;
            p.move_(DT);
            hist.push(p.vel.length());
        }
        let w = (0.3 / DT) as usize;
        for i in 0..hist.len() - w {
            best = best.max((hist[i] - hist[i + w]) / 0.3);
        }
        println!("{name}: from {v0} m/s, the peak deceleration over 0.3 s {best:.1} m/s2, stopped {:.2} m on", p.pos.x);
        if v0 > 4.0 {
            assert!(best > 7.0, "{best}");
        } else {
            assert!(best < 5.0, "{best}");
        }
    }
}

fn play(pace: bool, seed: i64, secs: f64) -> (f64, f64, f64, f64) {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.cont_cuts = true;
    m.adapt_d = true;
    m.def_model = true;
    m.set_qualities(true);
    m.set_real_pace(pace);
    let (mut n, mut hi, mut lo, mut sum) = (0usize, 0usize, 0usize, 0.0);
    let mut marks = vec![];
    for i in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        m.defence[0] = "person".to_string();
        m.defence[1] = "person".to_string();
        m.step(DT);
        if !((m.phase == Phase::HOLD || m.phase == Phase::FLIGHT) && !m.is_pull) {
            continue;
        }
        for p in 0..m.pl.len() {
            if m.pl[p].benched {
                continue;
            }
            let s = m.pl[p].vel.length();
            n += 1;
            sum += s;
            hi += (s > 4.0) as usize;
            lo += (s < 1.0) as usize;
            if i % 12 == 0 && m.pl[p].role == "guard" && m.phase == Phase::HOLD {
                if let Some(a) = m.pl[p].mark {
                    if s < 2.0 && m.pl[a].vel.length() < 1.0 {
                        marks.push(m.pl[p].pos.distance_to(m.pl[a].pos));
                    }
                }
            }
        }
    }
    marks.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mk = if marks.is_empty() { f64::NAN } else { marks[marks.len() / 2] };
    (100.0 * hi as f64 / n as f64, 100.0 * lo as f64 / n as f64, sum / n as f64, mk)
}

#[test]
fn the_computers_players_walk_jog_and_run_as_the_footage() {
    let (hi0, lo0, mean0, mk0) = play(false, 3, 150.0);
    let (hi, lo, mean, mk) = play(true, 3, 150.0);
    println!("old running: over 4 m/s {hi0:.1} %, under 1 m/s {lo0:.1} %, mean {mean0:.2} m/s, a defender on a standing cutter {mk0:.2} m");
    println!("footage pace: over 4 m/s {hi:.1} %, under 1 m/s {lo:.1} %, mean {mean:.2} m/s, a defender on a standing cutter {mk:.2} m");
    assert!(hi > 6.0 && hi < 24.0, "over 4 m/s {hi}");
    assert!(mean > 2.1 && mean < 3.1, "mean {mean}");
    assert!(hi < hi0 - 15.0, "{hi} vs {hi0}");
    assert!(mk > 1.3 && mk < 2.4, "marking {mk}");
}
