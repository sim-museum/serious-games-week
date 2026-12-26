// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::autodef::{AUTO_DEF_GRACE, AUTO_DEF_REACH};
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};
use vu_sim::var::{Arr, Var};

fn game(seed: i64, by_stick: bool, auto: bool) -> Match {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    m.own_want = true;
    m.def_by_stick = by_stick;
    m.auto_def = [auto, false];
    m
}

fn defender(m: &Match) -> Option<usize> {
    let p = m.human?;
    let busy = m.dive_by == Some(p) || m.pl[p].air > 0.0 || m.air_by == Some(p);
    (m.offence == 1 && m.pl[p].team == 0 && (m.phase == Phase::HOLD || m.phase == Phase::FLIGHT) && !busy).then_some(p)
}

fn flat(v: Vec3) -> f64 {
    ((v.x * v.x + v.z * v.z) as f64).sqrt()
}

fn standing(m: &mut Match, secs: f64) -> Vec<(f64, f64)> {
    let mut out = vec![];
    let mut at: Option<(usize, Vec3, f64)> = None;
    let mut worst = 0.0f64;
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        m.step(DT);
        let p = defender(m).filter(|&p| !m.disc_near_(p));
        match (p, at) {
            (Some(p), Some((q, s, stop))) if p == q => {
                worst = worst.max(flat(m.pl[p].pos - s));
                at = Some((q, s, stop));
            }
            (p, a) => {
                if let Some((_, _, stop)) = a {
                    out.push((worst, stop));
                }
                worst = 0.0;
                at = p.map(|p| {
                    let v = flat(m.pl[p].vel);
                    (p, m.pl[p].pos, v * v / (2.0 * m.pl[p].decel))
                });
            }
        }
    }
    if let Some((_, _, stop)) = at {
        out.push((worst, stop));
    }
    out
}

const PUSH: f64 = 0.6;

#[test]
fn off_by_default() {
    let m = Match::new(1, 0);
    assert_eq!(m.auto_def, [false, false], "the setting is off in a new match");
    assert!(!m.def_by_stick, "the rule is the view's: the Godot port's traces stay as they were");
}

#[test]
fn off_the_defender_stands_without_input() {
    let mut m = game(11, true, false);
    let st = standing(&mut m, 240.0);
    let long: Vec<_> = st.iter().filter(|e| e.0 > e.1 + PUSH).collect();
    let total = st.len();
    eprintln!("OFF: {total} stretches on defence, the worst {:?}", st.iter().map(|e| e.0 - e.1).fold(f64::MIN, f64::max));
    assert!(total >= 3, "she defended ({total} stretches)");
    assert!(long.is_empty(), "she ran with her stick untouched: (went, stop) {long:?}");
    let mut m = game(11, false, false);
    let st = standing(&mut m, 240.0);
    let ran = st.iter().map(|e| e.0).fold(0.0, f64::max);
    eprintln!("the old rule: she ran {ran:.1} m");
    assert!(ran > 3.0, "the computer ran her before (the test measures something): {ran:.1} m");
}

fn to_defence(m: &mut Match) -> usize {
    for _ in 0..(600.0 / DT) as usize {
        m.step(DT);
        if let Some(p) = defender(m) {
            if m.phase == Phase::HOLD && m.holder.is_some() && m.holder != Some(p) {
                return p;
            }
        }
    }
    panic!("White never defended");
}

#[test]
fn off_the_stick_moves_her() {
    let mut m = game(12, true, false);
    let p = to_defence(&mut m);
    let s = m.pl[p].pos;
    let way = Vec3::new(0.0, 0.0, if s.z > 0.0 { -1.0 } else { 1.0 });
    let mut n = 0;
    for _ in 0..(1.5 / DT) as usize {
        if defender(&m) != Some(p) {
            break;
        }
        m.pl[p].steer = way;
        m.step(DT);
        n += 1;
    }
    m.pl[p].steer = Vec3::ZERO;
    let went = (m.pl[p].pos - s).dot(way);
    eprintln!("the stick: {went:.1} m in {:.2} s", n as f64 * DT);
    assert!(n as f64 * DT > 0.7, "she stayed on defence long enough to test ({n} steps)");
    assert!(went > 2.0, "the stick ran her: {went:.1} m");
}

#[test]
fn off_a_disc_within_reach_is_the_computers() {
    let mut m = game(13, true, false);
    let mut seen = 0;
    let mut went_for_it = 0;
    for _ in 0..(400.0 / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        let near = defender(&m).filter(|&p| m.disc_near_(p));
        m.step(DT);
        if let Some(p) = near {
            seen += 1;
            if m.pl[p].goal.distance_to(m.pl[p].pos) > 0.05 || m.dive_by == Some(p) || m.pl[p].air > 0.0 {
                went_for_it += 1;
            }
        }
    }
    eprintln!("disc within reach: {seen} steps, she went for it in {went_for_it}");
    assert!(seen > 0, "a disc came within her reach");
    assert!(went_for_it * 2 > seen, "the computer played it ({went_for_it} of {seen} steps)");

    let mut m = game(14, true, false);
    let p = to_defence(&mut m);
    let mut guard = 0;
    while m.phase != Phase::FLIGHT || m.is_pull {
        m.step(DT);
        guard += 1;
        assert!(guard < (120.0 / DT) as usize, "a throw came");
    }
    let d = m.disc.pos;
    m.pl[p].pos = Vec3::f32(d.x, 0.0, d.z);
    m.pl[p].vel = Vec3::ZERO;
    assert!(m.disc_near_(p), "the disc is within her reach (AUTO_DEF_REACH {AUTO_DEF_REACH} m)");
    let team = m.pl[p].team;
    let mut hers = 0;
    for _ in 0..20 {
        if m.catcher_(team) == Some(p) {
            hers += 1;
        }
    }
    assert!(hers > 0, "a disc at a standing defender's hands is hers to catch or block");
}

fn off_her_mark(m: &mut Match, secs: f64) -> (f64, usize) {
    let (mut sum, mut n) = (0.0, 0usize);
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        m.step(DT);
        if let Some(p) = defender(m) {
            if let (Some(q), Phase::HOLD) = (m.pl[p].mark, m.phase) {
                if m.pl[p].role != "mark" && m.defence[0] != "zone" {
                    sum += flat(m.pl[q].pos - m.pl[p].pos);
                    n += 1;
                }
            }
        }
    }
    (if n > 0 { sum / n as f64 } else { 0.0 }, n)
}

#[test]
fn on_the_computer_runs_her_to_her_assignment() {
    let mut on = game(15, true, true);
    let (d_on, n_on) = off_her_mark(&mut on, 240.0);
    let mut off = game(15, true, false);
    let (d_off, n_off) = off_her_mark(&mut off, 240.0);
    let mut old = game(15, false, false);
    let (d_old, _) = off_her_mark(&mut old, 240.0);
    eprintln!("from the one she guards: ON {d_on:.1} m ({n_on}), OFF {d_off:.1} m ({n_off}), the old rule {d_old:.1} m");
    assert!(n_on > 100 && n_off > 100, "she guarded someone");
    assert!((d_on - d_old).abs() < 1.0 && d_on < 8.0, "ON: the computer kept her on the one she guards as it keeps its own defenders ({d_on:.1} m, the old rule {d_old:.1} m)");
    assert!(d_off > d_on * 1.5, "OFF: standing, she is left behind ({d_off:.1} m against {d_on:.1} m)");
}

#[test]
fn on_override_and_resume() {
    let mut m = game(16, true, true);
    let p = to_defence(&mut m);
    assert_eq!(m.hd_who(p), Some(true), "ON: the computer runs her");
    for _ in 0..(0.5 / DT) as usize {
        m.pl[p].steer = Vec3::new(0.0, 0.0, 1.0);
        m.step(DT);
        assert_eq!(m.hd_who(p), Some(false), "the stick has her");
    }
    if defender(&m) != Some(p) {
        return;
    }
    m.pl[p].steer = Vec3::ZERO;
    let grace = (AUTO_DEF_GRACE / DT).round() as usize;
    let mut stood = 0;
    for i in 0..grace + (1.0 / DT) as usize {
        m.step(DT);
        if defender(&m) != Some(p) || m.disc_near_(p) {
            break;
        }
        if i + 2 < grace {
            assert_eq!(m.hd_who(p), Some(false), "still hers {:.2} s after the stick ({:.2} s grace)", (i + 1) as f64 * DT, AUTO_DEF_GRACE);
            assert!(m.pl[p].goal.distance_to(m.pl[p].pos) < 0.1 && !m.pl[p].sprint, "she stands in the grace (her goal where she was a step ago)");
            stood += 1;
        } else if i > grace + 1 {
            assert_eq!(m.hd_who(p), Some(true), "the computer runs her again after the grace");
        }
    }
    assert!(stood + 3 >= grace, "the grace was seen whole ({stood} of {grace} steps)");
}

#[test]
fn the_setting_in_seats_is_deterministic() {
    let run = |a0: bool, a1: bool| {
        let mut m = Match::new(21, 0);
        m.async_ai = false;
        m.def_by_stick = true;
        let s = Arr::new();
        for (t, sl, a) in [(0i64, 1i64, a0), (1, 2, a1)] {
            s.push(Var::Dict(vu_sim::dict! {"team" => t, "slot" => sl, "line" => "both", "auto_def" => a}));
        }
        m.human_team = 0;
        m.human_team2 = 1;
        m.seats = s;
        m.refresh_seats();
        m.switch_human();
        let mut trail = vec![];
        for i in 0..(90.0 / DT) as usize {
            let k = (i / 90) as f64;
            for t in 0..2 {
                let p = m.teams[t][1 + t];
                m.pl[p].steer = if (i / 90) % 4 == 0 { Vec3::new(k.sin(), 0.0, k.cos()) } else { Vec3::ZERO };
            }
            m.step(DT);
            if i % 60 == 0 {
                trail.push(m.pl.iter().map(|q| (q.pos.x, q.pos.z)).collect::<Vec<_>>());
            }
        }
        (trail, m.score)
    };
    let a = run(false, true);
    let b = run(false, true);
    assert_eq!(a, b, "the same seats and sticks: the same game");
    let c = run(true, true);
    assert_ne!(a.0, c.0, "the seat's setting is part of the game");
    let mut m = Match::new(22, 0);
    let s = Arr::new();
    s.push(Var::Dict(vu_sim::dict! {"team" => 0i64, "slot" => 0i64, "line" => "both"}));
    m.seats = s;
    m.refresh_seats();
    let p = m.teams[0][0];
    assert!(!m.auto_def_for(p), "a seat without the key: off");
    m.set_seat_auto_def(0, true);
    assert!(m.auto_def_for(p));
}

#[test]
fn off_standing_she_still_crouches_ready() {
    let mut m = game(17, true, false);
    m.def_model = true;
    let mut tries = 0;
    loop {
        tries += 1;
        assert!(tries < 20, "a held disc with her guarding someone off the mark");
        let p = to_defence(&mut m);
        if m.pl[p].role == "mark" || m.pl[p].mark.is_none() || m.defence[0] == "zone" {
            for _ in 0..(3.0 / DT) as usize {
                m.step(DT);
            }
            continue;
        }
        let h = m.holder.unwrap();
        let hp = m.pl[h].pos;
        m.pl[p].pos = hp + Vec3::new(0.0, 0.0, if hp.z > 0.0 { -8.0 } else { 8.0 });
        m.pl[p].vel = Vec3::ZERO;
        let at = m.pl[p].pos;
        let mut crouched = 0.0f64;
        let mut n = 0;
        for _ in 0..(1.5 / DT) as usize {
            if m.phase != Phase::HOLD || defender(&m) != Some(p) {
                break;
            }
            m.step(DT);
            crouched = crouched.max(m.pl[p].crouch);
            n += 1;
        }
        if n < (1.0 / DT) as usize {
            continue;
        }
        eprintln!("standing {:.2} s: crouch up to {crouched:.2}, moved {:.2} m", n as f64 * DT, flat(m.pl[p].pos - at));
        assert!(crouched > 0.5, "the ready crouch, standing (crouch {crouched:.2})");
        assert!(flat(m.pl[p].pos - at) < PUSH, "and she stood");
        return;
    }
}
