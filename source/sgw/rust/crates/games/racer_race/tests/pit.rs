// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_race::pit::*;
use racer_race::incidents::{Incidents, Rules};

fn cfg() -> PitCfg {
    PitCfg { pitstop_on: true, pit_secs: 8.0, meatball_min: 0.01, pit_in: 5450.0, pit_box: 5517.0, pit_end: 5670.0, service_s: 8.0, has_pitt: true, pit_on: true,
             pitpark: true, practice_runs: true, is_race: true, total: 5759.0, nstalls: 20, human_stalls: 1, pitstall_step: 1, n_talent: 6, tlap: 5759.0,
             seed: 1967.0, mishap_on: false, dt_kmh: 80.0, practice_laps: (3.0, 7.0), pause: (60.0, 240.0), stall_x: vec![f64::NAN; 7] }
}
fn pin(inbox: Option<bool>, thr: f64) -> PlayerIn { PlayerIn { ran: true, inbox, thr, ..Default::default() } }

#[test]
fn your_stop_runs_its_service_and_restores_the_car() {
    let mut p = Pits::new(cfg(), 0);
    assert_eq!(p.player_step(1.0, 30.0, 0, &pin(Some(false), 0.0)), (false, false));
    assert!(p.p.armed);
    p.player_step(2.0, 0.0, 0, &pin(Some(true), 0.0));
    assert_eq!(p.p.st, 1);
    assert_eq!(p.player_step(5.0, 0.0, 0, &pin(None, 0.0)), (true, false), "the crew holds the car");
    let (pinned, restore) = p.player_step(10.0, 0.0, 0, &pin(None, 0.0));
    assert!(restore && pinned && p.p.st == 2, "the crew holds the car up to the frame the service ends");
    p.player_step(11.0, 20.0, 0, &pin(Some(false), 0.0));
    assert_eq!(p.p.st, 0, "back on the track: the next stop is a new one");
}

#[test]
fn leaving_before_the_service_is_done_cancels_it_and_latches_until_out_of_the_box() {
    let mut p = Pits::new(cfg(), 0);
    p.player_step(1.0, 30.0, 0, &pin(Some(false), 0.0));
    p.player_step(2.0, 0.0, 0, &pin(Some(true), 0.0));
    p.player_step(3.0, 0.0, 0, &pin(None, 0.9));
    assert_eq!((p.p.st, p.p.left), (0, true));
    p.player_step(3.02, 0.0, 0, &pin(Some(true), 0.0));
    assert_eq!(p.p.st, 0, "still stopped in the box: it must not start again every frame");
    p.player_step(4.0, 10.0, 0, &pin(Some(false), 0.0));
    assert!(!p.p.left);
}

#[test]
fn a_new_car_does_not_start_a_stop_in_its_own_start_box() {
    let mut p = Pits::new(cfg(), 0);
    p.player_step(0.1, 0.0, 0, &pin(Some(true), 0.0));
    assert_eq!(p.p.st, 0, "a practice start in the pit lane is not a stop: the car must have driven out first");
}

#[test]
fn damage_earns_the_meatball_and_a_stop_without_arming() {
    let mut p = Pits::new(cfg(), 0);
    let mut i = pin(Some(true), 0.0); i.dmg = 0.5;
    p.player_step(1.0, 0.0, 0, &i);
    assert_eq!(p.p.meatball_t, 9.0);
    assert_eq!(p.p.st, 1);
}

fn ai_in() -> AiIn { AiIn { rsg: f64::NAN, rlsp: f64::NAN, rmerged: f64::NAN, rpull: f64::NAN, csg: f64::NAN, clsp: f64::NAN, draw: f64::NAN, ..Default::default() } }
fn rules() -> Rules { Rules { inc_on: true, inc_limit: 4, inc_every: 7, inc_max: 35, bf_laps: 3, dt_kmh: 80.0, seq_s: 2.5 } }

#[test]
fn an_ai_drive_through_goes_dt_dtpit_pitout_and_is_served_past_the_box() {
    let mut p = Pits::new(cfg(), 1);
    let mut inc = Incidents::default(); inc.live = true;
    inc.add(&rules(), 1, 4, 10.0);
    assert!(inc.pending(1));
    let step = |p: &mut Pits, inc: &Incidents, clock: f64, a: AiIn| {
        let pi = PitIn { clock, ai: vec![a], ..Default::default() };
        p.ai_step(&pi, &[0], &[50.0], 0, 3, &mut |_, k| (inc.pending(k), false))
    };
    step(&mut p, &inc, 11.0, AiIn { dtchk: Some(0), ..ai_in() });
    assert_eq!(p.ai[0].rr, Some((DT, 11.0)), "heads for its drive-through");
    step(&mut p, &inc, 12.0, AiIn { rcalled: true, rsg: 5000.0, rthr_in: 0.3, rbrk_in: 0.0, ..ai_in() });
    assert_eq!(p.ai[0].rr.unwrap().0, DT);
    step(&mut p, &inc, 13.0, AiIn { rcalled: true, rsg: 5460.0, rthr_in: 0.3, rbrk_in: 0.0, ..ai_in() });
    assert_eq!(p.ai[0].rr, Some((DTPIT, 13.0)));
    let o = step(&mut p, &inc, 14.0, AiIn { rcalled: true, rsg: 5600.0, rlsp: 40.0, ..ai_in() });
    assert!(o.serves.is_empty());
    let o = step(&mut p, &inc, 20.0, AiIn { rcalled: true, rsg: 5680.0, rlsp: 40.0, ..ai_in() });
    assert_eq!(o.serves, vec![1]);
    assert_eq!(p.ai[0].rr, Some((PITOUT, 20.0)));
    step(&mut p, &inc, 25.0, AiIn { rcalled: true, rsg: 5720.0, rmerged: 1.0, rpull: f64::NAN, ..ai_in() });
    assert_eq!(p.ai[0].rr, None);
}

#[test]
fn a_cool_down_lap_ends_parked_in_the_next_box_along() {
    let mut p = Pits::new(cfg(), 2);
    let inc = Incidents::default();
    let step = |p: &mut Pits, clock: f64, a: [AiIn; 2], lap: [i64; 2], v: [f64; 2]| {
        let pi = PitIn { clock, ai: a.to_vec(), ..Default::default() };
        p.ai_step(&pi, &lap, &v, 3, 3, &mut |_, k| (inc.pending(k), false))
    };
    step(&mut p, 1.0, [AiIn { crossed: true, ..ai_in() }, ai_in()], [3, 2], [50.0, 50.0]);
    assert_eq!(p.ai[0].rc, Some((COOL, 3.0)));
    assert_eq!(p.ai[1].rc, None);
    step(&mut p, 2.0, [AiIn { ccalled: true, csg: 5470.0, cthr_in: 0.2, cbrk_in: 0.0, ..ai_in() }, ai_in()], [3, 2], [50.0, 50.0]);
    let (c, box_) = p.ai[0].rc.unwrap();
    assert_eq!(c, PIT);
    assert_eq!(box_, 5660.0);
    let o = step(&mut p, 9.0, [AiIn { ccalled: true, csg: 5659.5, clsp: 16.0, ..ai_in() }, ai_in()], [3, 2], [0.1, 50.0]);
    assert_eq!(o.cdrive[0], (0.0, 1.0));
    assert_eq!(p.ai[0].rc, Some((PARKED, 5660.0)));
}

#[test]
fn the_start_mishap_draws_are_the_generators_next_values() {
    use racer_ai::rng::Xoshiro;
    let r = Xoshiro::from_seed(1967);
    let m = start_mishaps(r.s, 6);
    let mut g = r;
    for k in 0..6 {
        let want = if g.rand() < 0.45 { 0.4 + 1.4 * g.rand() } else { 0.0 };
        assert_eq!(m[k], want);
    }
    assert!(m.iter().all(|x| *x == 0.0 || (*x >= 0.4 && *x < 1.8)));
}

mod restart {
    use racer_race::{pit::PitIn, Compat, FrameIn, Race};
    use racer_race::input::Cfg;
    fn cfg() -> Cfg {
        Cfg { is_race: true, laps_r: 3, countdown: 5.0, hold_start: true, start_arm: false, arm_after: 0.0, arm_key: 0.0, practice_sec: 900.0,
              smoke_hold: 0.0, head_start: 0.0, inc_on: true, inc_limit: 4, inc_every: 7, inc_max: 35, bf_laps: 3, dt_kmh: 80.0, seq_s: 2.5,
              ail_total: 5000.0, cl_total: 5000.0, do_qual: false, s0_t: 0.0, s0_laps: 0, s0_s: 0.0, nai: 0 }
    }
    fn fin(t: f64, ps: f64, restart: bool) -> FrameIn {
        FrameIn { t, t_top: t, v: 30.0, throttle: 1.0, rst: restart, ps, inbox: false, accel: false, grid: 0, events: vec![], evmark: 0, ai_lap: vec![], ai_s: vec![],
                  lt_ai_lap: vec![], lt_ai_s: vec![], ai_v: vec![], pit: Some(PitIn { restart, ..Default::default() }) }
    }

    #[test]
    fn a_restart_returns_the_session_to_a_fresh_launch() {
        let mut r = Race::new(cfg(), "monza", Compat::julia());
        for k in 0..400 { r.step(&fin(6.0 + k as f64 * 0.5, (k as f64 * 40.0) % 5000.0, false)); }
        assert!(r.go && r.laps >= 1);
        r.inc.pts.insert(0, 8); r.inc.due.insert(0, 1);
        r.step(&fin(300.0, 100.0, true));
        assert_eq!((r.laps, r.prev_laps, r.go, r.done), (0, 0, false, false), "a held grid again: the countdown must run again");
        assert_eq!(r.cd_t0, 300.0, "the new countdown starts on the restart frame");
        assert!(r.inc.pts.is_empty() && r.inc.due.is_empty(), "the incident tables are cleared");
        assert_eq!(r.green_t.is_nan(), true);
        assert_eq!(r.player_laps.len(), 0);
    }

    #[test]
    fn the_corner_rules_flag_owes_a_drive_through_without_points() {
        use racer_race::incidents::Incidents;
        let mut i = Incidents::default();
        i.rule_flag(3);
        assert!(i.pending(3));
        assert_eq!(i.points(3), 0);
        assert_eq!(i.deadline.get(&3), Some(&-1));
        assert!(i.serve(3));
        assert!(!i.pending(3));
    }
}

fn own() -> Pits { let mut p = Pits::new(cfg(), 0); p.own = Some(OwnStall::default()); p }
fn st(in_stall: bool, thr: f64, dmg: f64) -> PlayerIn { PlayerIn { ran: true, in_stall, thr, dmg, inbox: Some(false), ..Default::default() } }

#[test]
fn own_stall_rest_for_a_second_repairs_after_a_time_the_damage_sets() {
    let mut p = own();
    let d = 0.6;
    let secs = repair_secs(d);
    assert!((secs - 25.0).abs() < 1e-9, "the realistic default: 10 s + 25 s a unit");
    assert_eq!(p.player_step(1.0, 0.3, 0, &st(true, 0.0, d)), (false, false), "at rest: the dwell starts");
    assert_eq!(p.p.st, 0);
    p.player_step(1.5, 0.2, 0, &st(true, 0.0, d));
    assert_eq!(p.p.st, 0, "half a second is not a stop");
    p.player_step(2.0, 0.1, 0, &st(true, 0.0, d));
    assert_eq!(p.p.st, 1, "a second at rest: the crew starts");
    assert!((p.repair_left(2.0).unwrap() - secs).abs() < 1e-9);
    assert_eq!(p.player_step(5.0, 0.0, 0, &st(true, 0.0, d)), (true, false), "the crew holds the car");
    assert!((p.repair_left(5.0).unwrap() - (secs - 3.0)).abs() < 1e-9);
    let (pinned, restore) = p.player_step(2.0 + secs, 0.0, 0, &st(true, 0.0, d));
    assert!(pinned && restore && p.p.st == 2);
    let s = &p.own.as_ref().unwrap().stops;
    assert_eq!(s.len(), 1);
    assert!(s[0].done && s[0].t0 == 2.0 && s[0].end == 2.0 + secs && s[0].dmg == d && s[0].secs == secs);
    p.player_step(3.0 + secs, 3.0, 0, &st(true, 0.0, 0.0));
    assert_eq!(p.p.st, 2, "still in the stall: the stop is not over");
    p.player_step(4.0 + secs, 8.0, 0, &st(false, 0.0, 0.0));
    assert_eq!(p.p.st, 0, "out and rolling: the next stop is a new one");
}

#[test]
fn own_stall_repair_time_scales_with_the_damage_quick_5_to_25_s_realistic_10_to_90_s() {
    let q = |d: f64| PitRepairs::Quick.secs(d);
    assert_eq!(q(0.0), 5.0);
    assert!((q(0.01) - 5.1).abs() < 1e-9);
    assert!((q(1.0) - 15.0).abs() < 1e-9);
    assert_eq!(q(2.0), 25.0);
    assert_eq!(q(5.0), 25.0);
    assert_eq!(PitRepairs::default(), PitRepairs::Realistic);
    assert_eq!(repair_secs(0.0), 10.0);
    assert!((repair_secs(0.5) - 22.5).abs() < 1e-9);
    assert!((repair_secs(1.0) - 35.0).abs() < 1e-9);
    assert!((repair_secs(2.0) - 60.0).abs() < 1e-9);
    assert_eq!(repair_secs(3.2), 90.0);
    assert_eq!(repair_secs(5.0), 90.0);
    for r in [PitRepairs::Quick, PitRepairs::Realistic] {
        let mut prev = 0.0; for k in 0..=100 { let s = r.secs(k as f64 * 0.05); assert!(s >= prev); prev = s; }
        assert_eq!(PitRepairs::parse(r.word()), Some(r));
    }
    assert!(REPAIRS_QUICK.secs(1.0) < REPAIRS_REALISTIC.secs(1.0));
    assert_eq!(PitRepairs::parse(" Quick "), Some(PitRepairs::Quick));
    assert_eq!(PitRepairs::parse("slow"), None);
}

#[test]
fn own_stall_quick_rule_times_the_repair_by_its_own_table() {
    let mut p = Pits::new(cfg(), 0); p.own = Some(OwnStall { repairs: PitRepairs::Quick, ..Default::default() });
    p.player_step(1.0, 0.0, 0, &st(true, 0.0, 1.0));
    p.player_step(2.0, 0.0, 0, &st(true, 0.0, 1.0));
    assert_eq!(p.p.st, 1);
    assert!((p.repair_left(2.0).unwrap() - 15.0).abs() < 1e-9, "quick: 5 + 10 x 1.0");
}

#[test]
fn own_stall_not_in_the_stall_rolling_or_undamaged_starts_nothing() {
    for (inn, v, d) in [(false, 0.0, 0.8), (true, 1.0, 0.8), (true, 0.0, 0.0)] {
        let mut p = own();
        for k in 0..200 { p.player_step(k as f64 * 0.05, v, 0, &st(inn, 0.0, d)); }
        assert_eq!(p.p.st, 0, "in {inn} v {v} dmg {d}");
        assert!(p.own.as_ref().unwrap().stops.is_empty());
    }
    let mut p = own();
    p.player_step(0.0, 0.0, 0, &st(true, 0.0, 0.5));
    p.player_step(0.9, 0.0, 0, &st(false, 0.0, 0.5));
    p.player_step(1.0, 0.0, 0, &st(true, 0.0, 0.5));
    p.player_step(1.5, 0.0, 0, &st(true, 0.0, 0.5));
    assert_eq!(p.p.st, 0, "the dwell started again at 1.0");
    p.player_step(2.0, 0.0, 0, &st(true, 0.0, 0.5));
    assert_eq!(p.p.st, 1);
}

#[test]
fn own_stall_driving_off_aborts_and_the_damage_stays() {
    let mut p = own();
    p.player_step(0.0, 0.0, 0, &st(true, 0.0, 1.2));
    p.player_step(1.0, 0.0, 0, &st(true, 0.0, 1.2));
    assert_eq!(p.p.st, 1);
    let (pinned, restore) = p.player_step(4.0, 0.0, 0, &st(true, 0.9, 1.2));
    assert!(!pinned && !restore, "the throttle ends the repair: nothing restored");
    assert_eq!((p.p.st, p.p.left), (0, true));
    let s = &p.own.as_ref().unwrap().stops[0];
    assert!(!s.done && s.end == 4.0);
    for k in 0..100 { let (_, r) = p.player_step(4.0 + k as f64 * 0.1, 0.0, 0, &st(true, 0.0, 1.2)); assert!(!r); }
    assert_eq!(p.p.st, 0, "still in the stall after driving off: no new repair until out of it");
    p.player_step(20.0, 3.0, 0, &st(false, 0.0, 1.2));
    p.player_step(30.0, 0.0, 0, &st(true, 0.0, 1.2));
    p.player_step(31.0, 0.0, 0, &st(true, 0.0, 1.2));
    assert_eq!(p.p.st, 1, "back in after leaving: a new repair");
    assert_eq!(p.own.as_ref().unwrap().stops.len(), 2);
}

#[test]
fn own_stall_off_leaves_julias_stop_as_it_was() {
    let mut p = Pits::new(cfg(), 0);
    assert!(p.own.is_none());
    p.player_step(1.0, 30.0, 0, &pin(Some(false), 0.0));
    p.player_step(2.0, 0.0, 0, &PlayerIn { in_stall: false, ..pin(Some(true), 0.0) });
    assert_eq!(p.p.st, 1, "Julia's box test, not the stall footprint");
}
