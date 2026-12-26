// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::{DT, TURN_SHOW, WALK_DRILLS};
use vu_sim::match_::{Match, Phase};

fn flat(v: Vec3) -> f64 {
    Vec3::new(v.x as f64, 0.0, v.z as f64).length()
}

fn run(kind: &str, secs: f64, push: bool) -> (f64, usize, usize) {
    let mut m = Match::new(3, 0);
    m.async_ai = false;
    m.start_practice(kind, 1);
    m.pr_wait_start = false;
    let mut worst = f64::NEG_INFINITY;
    let (mut caught, mut reps, mut was_goal) = (0, 0, false);
    let n = (secs / DT) as usize;
    let mut moving = 0usize;
    for i in 0..n {
        let r = m.teams[m.offence as usize][1];
        if push && m.phase == Phase::HOLD && m.holder != Some(r) {
            let a = (i / 200) as f64 * 1.3;
            m.pl[r].steer = Vec3::new(a.cos(), 0.0, a.sin());
        }
        if kind == "walk_def" && m.phase == Phase::HOLD {
            let me = m.teams[1 - m.offence as usize][0];
            let at = if reps % 2 == 1 { m.pl[r].pos } else { m.pl[m.teams[m.offence as usize][0]].pos };
            let d = at - m.pl[me].pos;
            let d = Vec3::new(d.x as f64, 0.0, d.z as f64);
            if d.length() > 0.1 {
                m.pl[me].gaze = d.normalized();
                m.pl[me].gaze_held = true;
            }
        }
        let before = m.pl[r].pos;
        m.step(DT);
        assert!(m.walk_only(r) || m.practice != kind, "{kind}: player {r} is the walking receiver");
        let pace = m.walk_pace(r);
        let step = flat(m.pl[r].pos - before) / DT;
        if step < 3.0 * pace.max(1.0) {
            worst = worst.max(step - pace).max(flat(m.pl[r].vel) - pace);
        }
        if flat(m.pl[r].vel) > 0.3 {
            moving += 1;
        }
        let goal = m.phase == Phase::GOAL;
        if goal && !was_goal {
            reps += 1;
            eprintln!("{kind} rep {reps}: {}", m.pr_result);
            if m.pr_result.starts_with("CAUGHT") {
                caught += 1;
            }
        }
        was_goal = goal;
    }
    assert!(moving > n / 20, "{kind}: the receiver moved ({moving} of {n} steps)");
    eprintln!("{kind}: worst {worst:.3} m/s over walking pace, {caught} caught of {reps} reps");
    (worst, caught, reps)
}

#[test]
fn the_walking_drills_receiver_walks_the_whole_drill() {
    assert_eq!(WALK_DRILLS, ["walk_def", "moving_recv"]);
    let (worst, caught, reps) = run("walk_def", 120.0, false);
    assert!(worst <= 1e-4, "walk_def: the computer's receiver went {worst:.3} m/s over her walk");
    assert!(reps >= 4 && caught >= 1, "walk_def still plays: {caught} caught of {reps}");
    let (worst, _, reps) = run("moving_recv", 120.0, true);
    assert!(worst <= 1e-4, "moving_recv: her own receiver went {worst:.3} m/s over her walk");
    assert!(reps >= 2, "moving_recv still plays: {reps} reps");
    let mut m = Match::new(3, 0);
    m.start_practice("walk_def", 1);
    m.pr_wait_start = false;
    for _ in 0..600 {
        m.step(DT);
    }
    m.start_practice("", 1);
    assert!(m.pl.iter().all(|p| p.pace_cap == 0.0), "a match after the drill: full pace");
}

#[test]
fn the_turnover_note_shows_for_a_few_seconds() {
    let mut m = Match::new(4, 0);
    m.async_ai = false;
    assert!(!m.turn_shown(), "no turnover yet");
    let mut seen = false;
    for _ in 0..60000 {
        m.step(DT);
        if m.turn_at.is_finite() {
            seen = true;
            break;
        }
    }
    assert!(seen, "a turnover in 20 minutes of play");
    let t0 = m.turn_at;
    assert!(m.turn_shown(), "right after it");
    while m.clock < t0 + TURN_SHOW - 0.1 {
        m.step(DT);
        if m.turn_at != t0 {
            return;
        }
        assert!(m.turn_shown(), "{:.2} s after", m.clock - t0);
    }
    while m.clock < t0 + TURN_SHOW + 0.1 {
        m.step(DT);
    }
    assert!(m.turn_at != t0 || !m.turn_shown(), "gone after TURN_SHOW s");
}
