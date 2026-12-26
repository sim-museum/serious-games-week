// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_race::{Cfg, Compat, FrameIn, Race};

fn cfg() -> Cfg {
    Cfg { is_race: true, laps_r: 3, countdown: 0.0, hold_start: true, start_arm: false, arm_after: 0.0, arm_key: 0.0, practice_sec: 60.0,
          smoke_hold: 0.0, head_start: 0.0, inc_on: true, inc_limit: 15, inc_every: 7, inc_max: 35, bf_laps: 3, dt_kmh: 80.0, seq_s: 2.5,
          ail_total: 5000.0, cl_total: 5000.0, do_qual: false, s0_t: 0.0, s0_laps: 0, s0_s: 0.0, nai: 0 }
}
fn fin(t: f64, throttle: f64, ps: f64) -> FrameIn {
    FrameIn { t, t_top: t, v: 0.0, throttle, rst: false, ps, inbox: false, accel: false, grid: 0, events: vec![], evmark: 0, ai_lap: vec![], ai_s: vec![], lt_ai_lap: vec![], lt_ai_s: vec![], ai_v: vec![], pit: None }
}

#[test]
fn throttle_green_sets_the_green_clock() {
    let mut r = Race::new(cfg(), "monza", Compat::default());
    r.step(&fin(1.0, 0.0, 0.0));
    assert!(!r.go && r.green_t.is_nan());
    r.step(&fin(2.0, 0.5, 0.0));
    assert!(r.go);
    assert_eq!(r.green_t, 2.0, "every green light starts the race clock the result's total counts from");
    let mut j = Race::new(cfg(), "monza", Compat::julia());
    j.step(&fin(2.0, 0.5, 0.0));
    assert!(j.go && j.green_t.is_nan());
}

#[test]
fn lap_time_carries_the_milliseconds() {
    use racer_race::result::fmt_lap;
    assert_eq!(fmt_lap(399.9996, false), "6:40.000");
    assert_eq!(fmt_lap(399.9996, true), "6:39.1000", "Julia's text, for the oracle");
    assert_eq!(fmt_lap(119.9999, false), "2:00.000");
    assert_eq!(fmt_lap(85.4321, false), "1:25.432");
}

#[test]
fn practice_laps_are_counted_and_timed() {
    let mut c = cfg(); c.do_qual = true; c.countdown = 5.0; c.practice_sec = 300.0;
    let run = |compat| {
        let mut r = Race::new(c.clone(), "monza", compat);
        let (mut t, mut ps) = (0.0, 0.0);
        for _ in 0..1400 { t += 0.1; ps = (ps + 10.0) % 5000.0; r.step(&fin(t, 1.0, ps)); }
        r
    };
    let fixed = run(Compat::default());
    assert_eq!(fixed.phase, "practice");
    assert!(fixed.laps >= 2 && fixed.best_lap > 49.0 && fixed.best_lap < 51.0, "laps {} best {}", fixed.laps, fixed.best_lap);
    let julia = run(Compat::julia());
    assert_eq!((julia.laps, julia.best_lap), (0, 0.0), "Julia counts no practice lap while the grid is held");
    let mut r = Race::new(c.clone(), "monza", Compat::default());
    let (mut t, mut ps) = (0.0, 0.0);
    for _ in 0..1400 { t += 0.1; ps = (ps + 10.0) % 5000.0; r.step(&fin(t, 1.0, ps)); }
    let mut f = fin(300.5, 1.0, (ps + 10.0) % 5000.0); f.grid = 4;
    r.step(&f);
    assert_eq!((r.phase.as_str(), r.laps, r.prog, r.best_lap, r.grid), ("race", 0, 0.0, 0.0, 4));
}

#[test]
fn black_flag_drive_through_rules() {
    let mut c = cfg(); c.is_race = true; c.hold_start = false; c.inc_limit = 4; c.inc_every = 2; c.nai = 0;
    let mut r = Race::new(c, "monza", Compat::default());
    let mut f = fin(1.0, 1.0, 10.0);
    f.events = vec![racer_race::Ev::Inc { car: 0, pts: 4, t: 1.0 }];
    r.step(&f);
    assert_eq!((r.inc.points(0), r.inc.due.get(&0).copied(), r.inc.next.get(&0).copied()), (4, Some(1), Some(6)));
    for (i, (inbox, v)) in [(true, 30.0), (true, 10.0), (false, 10.0)].into_iter().enumerate() {
        let mut g = fin(2.0 + i as f64, 1.0, 20.0 + i as f64); g.inbox = inbox; g.v = v; r.step(&g);
    }
    assert!(r.inc.pending(0), "108 km/h is over the 80 km/h limit");
    for (i, (inbox, v)) in [(true, 10.0), (true, 20.0), (false, 10.0)].into_iter().enumerate() {
        let mut g = fin(6.0 + i as f64, 1.0, 30.0 + i as f64); g.inbox = inbox; g.v = v; r.step(&g);
    }
    assert!(!r.inc.pending(0) && r.inc.due[&0] == 0, "72 km/h is under the limit");
    let mut h = fin(10.0, 1.0, 40.0);
    h.events = vec![racer_race::Ev::Inc { car: 0, pts: 4, t: 10.0 }];
    r.step(&h);
    assert!(r.inc.pending(0));
    let s = r.inc.clone();
    assert_eq!(s.deadline.get(&0), Some(&3), "lap 0 + BF_LAPS");
}

#[test]
fn a_black_flag_still_owed_at_the_finish_is_a_disqualification() {
    let mut c = cfg(); c.is_race = true; c.hold_start = false; c.inc_limit = 4; c.laps_r = 1; c.nai = 0;
    let run = |compat: Compat| {
        let mut r = Race::new(c.clone(), "monza", compat);
        let mut f = fin(1.0, 1.0, 100.0);
        f.events = vec![racer_race::Ev::Inc { car: 0, pts: 4, t: 1.0 }];
        r.step(&f);
        let (mut t, mut ps) = (1.0, 100.0);
        while r.finish.is_none() { t += 0.5; ps = (ps + 100.0) % 5000.0; r.step(&fin(t, 1.0, ps)); assert!(t < 200.0); }
        r
    };
    let julia = run(Compat::julia());
    assert!(julia.inc.pending(0) && !julia.inc.dsq.contains_key(&0), "Julia: still owed, still classified");
    assert_eq!(julia.finish.as_ref().unwrap().order.len(), 1);
    let fixed = run(Compat::default());
    assert!(fixed.inc.dsq.contains_key(&0), "fixed: disqualified for the unserved flag");
    assert_eq!(fixed.inc.status(0), "DSQ");
}
