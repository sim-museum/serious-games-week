// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::*;
use vu_sim::match_::{Match, Phase};

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x as f64, 0.0, v.z as f64)
}

fn drill(kind: &str, seed: i64) -> Match {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    m.def_model = true;
    m.start_practice(kind, 1);
    m.pr_wait_start = false;
    m
}

fn off(m: &Match, h: usize, p: usize) -> (f64, f64) {
    let v = flat(m.pl[p].pos - m.pl[h].pos);
    let d = m.dir[m.offence as usize] as f64;
    (v.x as f64 * d, v.z as f64)
}

#[test]
fn moving_receiver_starts_3_to_8_m_in_front() {
    assert_eq!(WALK_AT, [3.0, 8.0]);
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for seed in 0..40 {
        for def_model in [true, false] {
            let mut m = Match::new(seed, 0);
            m.async_ai = false;
            m.def_model = def_model;
            m.start_practice("moving_recv", 1);
            let h = m.holder.unwrap();
            let me = m.cutter_seat.unwrap();
            let (dx, dz) = off(&m, h, me);
            assert!((3.0..=8.0).contains(&dx), "seed {seed}: the receiver {dx:.2} m downfield");
            assert!(dz.abs() <= WALK_SIDE + 1e-6, "seed {seed}: the receiver {dz:.2} m to the side");
            lo = lo.min(dx);
            hi = hi.max(dx);
            let mk = (0..m.pl.len()).find(|&q| m.pl[q].team != m.offence && m.pl[q].mark == Some(h)).unwrap();
            let (mx, _) = off(&m, h, mk);
            assert!(mx > 0.0 && flat(m.pl[mk].pos - m.pl[h].pos).length() < 1.0, "seed {seed}: the mark between them");
        }
    }
    assert!(lo < 4.0 && hi > 7.0, "the whole 3-8 m band is used: {lo:.1}-{hi:.1} m");
    let m = drill("moving_recv", 1);
    assert_eq!(m.mr_near(), 3.0);
}

#[test]
fn walking_defence_receiver_stays_in_the_band() {
    assert_eq!(WD_AT, WALK_AT);
    assert_eq!(WD_ROOM, WALK_AT);
    for seed in 0..40 {
        let m = drill("walk_def", seed);
        let t = m.offence as usize;
        let (h, r) = (m.teams[t][0], m.teams[t][1]);
        let (dx, dz) = off(&m, h, r);
        assert!((3.0..=8.0).contains(&dx), "seed {seed}: the receiver {dx:.2} m downfield");
        assert!(dz.abs() <= WALK_SIDE + 1e-6, "seed {seed}: {dz:.2} m to the side");
    }
    let mut m = drill("walk_def", 5);
    let (mut lo, mut hi) = (f64::INFINITY, 0.0f64);
    for _ in 0..(40.0 / DT) as usize {
        let t = m.offence as usize;
        let (h, r) = (m.teams[t][0], m.teams[t][1]);
        if m.phase == Phase::HOLD && m.holder == Some(h) {
            let d = flat(m.pl[r].pos - m.pl[h].pos).length();
            lo = lo.min(d);
            hi = hi.max(d);
        }
        m.step(DT);
    }
    eprintln!("walk_def: her walk {lo:.2}-{hi:.2} m from the thrower");
    assert!(hi > lo + 0.5, "she walked: {lo:.2}-{hi:.2} m");
    assert!(lo >= 3.0 - 0.3 && hi <= 8.0 + 0.3, "her walk {lo:.2}-{hi:.2} m from the thrower");
}

#[test]
fn sideline_trap_far_defender_marks() {
    let mut tried = 0;
    for seed in 0..12 {
        let mut m = drill("trap", seed);
        let t = m.offence as usize;
        let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
        let c = m.teams[t][2];
        let x0 = m.pl[m.holder.unwrap()].pos.x as f64;
        m.pl[c].pos = Vec3::new(x0, 0.0, side * (vu_sim::field::pitch_w() - 1.0));
        let dd: Vec<usize> = m.teams[1 - t][0..3].to_vec();
        let far = {
            let cp = m.pl[c].pos;
            *dd.iter().max_by(|a, b| m.pl[**a].pos.distance_to(cp).partial_cmp(&m.pl[**b].pos.distance_to(cp)).unwrap()).unwrap()
        };
        m.hd_caught_(Some(c));
        if m.phase == Phase::GOAL {
            continue;
        }
        tried += 1;
        assert_eq!(m.pl[far].mark, Some(c), "seed {seed}: the far defender takes the mark");
        for &q in dd.iter().filter(|&&q| q != far) {
            assert_ne!(m.pl[q].mark, Some(c), "seed {seed}: the two nearer ones take the line, not the thrower");
        }
    }
    assert!(tried >= 6, "sideline catches checked: {tried}");
    let mut m = drill("trap", 3);
    let t = m.offence as usize;
    let c = m.teams[t][2];
    m.pl[c].pos = Vec3::new(m.pl[c].pos.x as f64, 0.0, 0.0);
    let cp = m.pl[c].pos;
    let near = *m.teams[1 - t][0..3].iter().min_by(|a, b| m.pl[**a].pos.distance_to(cp).partial_cmp(&m.pl[**b].pos.distance_to(cp)).unwrap()).unwrap();
    m.hd_caught_(Some(c));
    if m.phase != Phase::GOAL {
        assert_eq!(m.pl[near].mark, Some(c), "off the line the nearest marks");
    }
}

#[test]
fn the_other_drills_keep_the_sheets_numbers() {
    assert_eq!(WL_AT, 10.0);
    assert!(WL_LINE > 0.0 && WL_LINE < 1.0);
    assert_eq!(CP_BOX, [10.0, 15.0]);
    assert!(BS_AHEAD >= 2.0 && BS_AHEAD <= 5.0 && BS_Z[0] > 14.0);
    assert_eq!(LC_DEEP, [8.0, 15.0]);
    assert_eq!(BK_SOURCE, 2.0);
    assert!(BK_BEHIND >= BK_SOURCE);
    assert_eq!(G4_PITCH[1] * 2.0, 18.0);
    assert_eq!(G4_PITCH[2] * 2.0, 18.0);
    assert_eq!(G4_PITCH[0] - G4_PITCH[2], 6.0);
    assert!((8.0..=12.0).contains(&HO_DEPTH));
    for k in 0..3 {
        assert_eq!(HO_LANES[k + 1] - HO_LANES[k], 9.0);
    }
    assert_eq!(HANDLERS, 3);
    assert_eq!(DOUBLE_TEAM, 3.0);
    assert_eq!(STALL, 10);
    let m = drill("pepper", 2);
    let t = m.offence as usize;
    let h = m.teams[t][0];
    let (bx, bz) = off(&m, h, m.teams[t][1]);
    let (cx, cz) = off(&m, h, m.teams[t][2]);
    assert!((bx - 10.0).abs() < 0.01 && (cx - 10.0).abs() < 0.01, "10 m downfield: {bx:.1}, {cx:.1}");
    assert!(((bz - cz).abs() - 8.0).abs() < 0.01, "8 m apart: {:.1}", (bz - cz).abs());
    let m = drill("deep_time", 2);
    let t = m.offence as usize;
    let h = m.teams[t][0];
    for k in [1usize, 2] {
        let (x, _) = off(&m, h, m.teams[t][k]);
        assert!((10.0..=15.0).contains(&x), "cutter {k}: {x:.1} m");
    }
}

#[test]
#[ignore]
fn trap_outcomes() {
    let secs: f64 = std::env::var("FLIK_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(300.0);
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    for seed in 0..6 {
        let mut m = drill("trap", seed);
        let (mut was_goal, mut was_trap) = (false, 0i64);
        for _ in 0..(secs / DT) as usize {
            if m.hd_trap != 0 && m.hd_trap != was_trap {
                *tally.entry("(a catch at the sideline)".to_string()).or_default() += 1;
            }
            was_trap = m.hd_trap;
            m.human = None;
            m.step(DT);
            let goal = m.phase == Phase::GOAL;
            if goal && !was_goal {
                let k = m.pr_result.split(|c: char| c == ':' || c == '(').next().unwrap_or("").trim().to_string();
                *tally.entry(if k.is_empty() { "turnover".to_string() } else { k }).or_default() += 1;
            }
            was_goal = goal;
        }
    }
    eprintln!("trap outcomes: {tally:?}");
}
