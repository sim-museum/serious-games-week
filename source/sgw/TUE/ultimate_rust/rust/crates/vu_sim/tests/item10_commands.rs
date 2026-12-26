// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use std::sync::Mutex;
use vu_gd::Vec3;
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

static LOCK: Mutex<()> = Mutex::new(());

const ALL: [&str; 6] = ["mark_spacing_foul", "thrower_pivot", "fake_no_tells", "receiver_commands", "force_home_away", "defender_stances"];

fn only(on: &[&str]) {
    for n in ALL {
        vu_sim::fixes::set(n, on.contains(&n));
    }
}

fn scenario(side: i64, pred: impl Fn(&mut Match) -> bool) -> Vec<Match> {
    let mut out = Vec::new();
    for seed in 1..30 {
        let mut m = Match::new(seed, side);
        m.async_ai = false;
        m.one_player = true;
        m.own_want = true;
        for _ in 0..(150.0 / DT) as usize {
            m.step(DT);
            if pred(&mut m) {
                out.push(m);
                break;
            }
        }
        if out.len() >= 4 {
            break;
        }
    }
    assert!(!out.is_empty(), "no scenario found");
    out
}

fn human_holds(m: &mut Match) -> bool {
    if m.phase != Phase::HOLD || m.offence != 0 || m.is_pull {
        return false;
    }
    let Some(h) = m.holder else { return false };
    if m.pl[h].team != 0 || m.hold_time > 0.5 || m.marker_().is_none() {
        return false;
    }
    m.own_slot = m.teams[0].iter().position(|&q| q == h).unwrap() as i64;
    !m.ai_holds()
}

#[test]
fn a_human_mark_inside_the_disc_space_is_a_foul_and_the_count_restarts() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut checked = 0;
    for fix in [false, true] {
        only(if fix { &["mark_spacing_foul"] } else { &[] });
        let mut done = 0;
        for seed in 1..30 {
            let mut m = Match::new(seed, 0);
            m.async_ai = false;
            let mut ok = false;
            for _ in 0..(150.0 / DT) as usize {
                m.step(DT);
                let mk = m.marker_();
                if m.phase == Phase::HOLD && m.holder.is_some() && m.offence == 1 && m.human.is_some() && m.human == mk && m.hold_time > 0.9 {
                    ok = true;
                    break;
                }
            }
            if !ok {
                continue;
            }
            let (me, h0) = (m.human.unwrap(), m.holder.unwrap());
            let (mut closest, mut count_was, mut restarted) = (9.0f64, 0, false);
            for k in 0..(5.0 / DT) as usize {
                if m.holder != Some(h0) || m.phase != Phase::HOLD {
                    break;
                }
                if k as f64 * DT > 2.3 {
                    let to = m.pl[h0].pos - m.pl[me].pos;
                    m.pl[me].steer = Vec3::new(to.x as f64, 0.0, to.z as f64).normalized();
                }
                m.step(DT);
                if m.holder != Some(h0) {
                    break;
                }
                let (a, b) = (m.pl[me].pos, m.pl[h0].pos);
                let dd = (((a.x - b.x) as f64).powi(2) + ((a.z - b.z) as f64).powi(2)).sqrt();
                closest = closest.min(dd);
                if k as f64 * DT <= 2.3 {
                    count_was = count_was.max(m.stall_called);
                } else if count_was >= 2 && m.stall_called == 0 && m.stall < 0.5 && dd < 0.5 {
                    restarted = true;
                }
            }
            if count_was < 2 {
                continue;
            }
            done += 1;
            if fix {
                assert!(closest < 0.5, "she may step inside the disc space (closest {closest:.2} m)");
                assert!(restarted, "closer than the disc space: the count restarts at zero");
            } else {
                assert!(closest >= 0.54, "the original pushes her back out (closest {closest:.2} m)");
            }
            if done >= 2 {
                break;
            }
        }
        assert!(done >= 1, "no scenario with a running count (fix {fix})");
        checked += done;
    }
    only(&[]);
    assert!(checked >= 2);
}

#[test]
fn the_thrower_pivots_a_half_turn_on_her_foot_the_mark_crab_steps_and_a_full_turn_faces_downfield() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    only(&["thrower_pivot"]);
    let mut ran = false;
    for mut m in scenario(0, human_holds) {
        let h = m.holder.unwrap();
        for _ in 0..(0.8 / DT) as usize {
            if m.holder != Some(h) || m.pl[h].vel.length() < 0.05 {
                break;
            }
            m.step(DT);
        }
        if m.holder != Some(h) || m.phase != Phase::HOLD {
            continue;
        }
        let foot = m.pl[h].pos;
        let d = m.dir[0] as f64;
        let fwd = Vec3::new(d, 0.0, 0.0);
        let v0 = m.mark_side();
        let mut turned = 0;
        for _ in 0..(0.9 / DT) as usize {
            if m.holder != Some(h) || m.phase != Phase::HOLD {
                break;
            }
            assert!(m.pivot_turn(1.0, DT));
            m.step(DT);
            turned += 1;
        }
        if turned < (0.85 / DT) as usize || m.holder != Some(h) {
            continue;
        }
        ran = true;
        assert!((m.pivot_ang - std::f64::consts::PI).abs() < 0.25, "about 180 degrees: {:.2} rad", m.pivot_ang);
        let moved = ((m.pl[h].pos.x - foot.x) as f64).hypot((m.pl[h].pos.z - foot.z) as f64);
        assert!(moved < 0.15, "the pivot foot stays ({moved:.2} m)");
        assert!(m.pivot.dot(fwd) < -0.2 || m.pivot.length() < 0.05 || m.pivot_ang > 2.0, "she faces round: {:?}", m.pivot);
        let v = m.mark_side();
        let ang = (v0.dot(v) as f64).clamp(-1.0, 1.0).acos();
        let want = (std::f64::consts::PI - m.pivot_ang).abs();
        assert!(ang > 2.5 || want > 0.2, "the mark's side turned by {ang:.2} rad");
        for _ in 0..(0.9 / DT) as usize {
            if m.holder != Some(h) || m.phase != Phase::HOLD {
                break;
            }
            m.pivot_turn(1.0, DT);
            m.step(DT);
        }
        if m.holder == Some(h) {
            let a = m.pivot_ang;
            assert!(a < 0.5 || a > std::f64::consts::TAU - 0.5, "a full turn is downfield again: {a:.2}");
        }
        break;
    }
    assert!(ran, "no scenario where she kept the disc for a second");
    only(&[]);
}

#[test]
fn off_the_switch_the_thrower_cannot_pivot() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    only(&[]);
    let mut m = scenario(0, human_holds).remove(0);
    assert!(!m.pivot_turn(1.0, DT));
    assert_eq!(m.pivot_ang, 0.0);
}

fn trace(mut m: Match, act: impl Fn(&mut Match), n: usize) -> (Vec<Vec3>, Vec<Vec3>, f64, String) {
    act(&mut m);
    let first = if m.windup_left > 0.0 { m.windup_left } else { m.faking };
    let kind = m.fake_throw_kind.clone();
    let mk = m.marker_();
    let (mut pv, mut mp) = (Vec::new(), Vec::new());
    for _ in 0..n {
        m.step(DT);
        pv.push(m.pivot);
        mp.push(mk.map_or(Vec3::ZERO, |q| m.pl[q].pos));
    }
    (pv, mp, first, kind)
}

#[test]
fn a_fake_moves_like_the_throw_it_pretends_to_be() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut proven = 0;
    for fix in [true, false] {
        only(if fix { &["fake_no_tells"] } else { &[] });
        let seeds = scenario(0, human_holds);
        for (i, _) in seeds.iter().enumerate() {
            let mk = |side: i64| scenario(side, human_holds).remove(i);
            let (fp, _fm, fdur, kind) = trace(mk(0), |m| {
                assert!(m.user_fake());
            }, 40);
            if kind.starts_with("low_") || kind.is_empty() {
                continue;
            }
            let at = {
                let mut m = mk(0);
                m.user_fake();
                m.fake_at
            };
            let (tp, _tm, tdur, _) = trace(mk(0), |m| {
                m.user_throw(at, &kind, false, false, false);
            }, 40);
            if tdur <= 0.0 {
                continue;
            }
            let n = ((fdur.min(tdur)) / DT) as usize - 1;
            let worst = (0..n.min(fp.len())).map(|k| (fp[k] - tp[k]).length()).fold(0.0f64, f64::max);
            if fix {
                assert!((fdur - tdur).abs() < 1e-9, "the same time: fake {fdur} s, throw {tdur} s ({kind})");
                assert!(worst < 0.02, "the same body: worst difference {worst:.3} ({kind})");
            } else {
                assert!((fdur - tdur).abs() > 1e-6 || worst > 0.05, "the original had a tell: {fdur} v {tdur}, {worst:.3}");
            }
            proven += 1;
            break;
        }
    }
    only(&[]);
    assert_eq!(proven, 2, "both arms proven");
}

#[test]
fn the_receiver_can_run_to_the_disc_jump_and_dive() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let in_flight = |m: &mut Match| {
        if m.phase != Phase::FLIGHT || m.is_pull || m.offence != 0 || m.release.is_none() {
            return false;
        }
        match (m.receiver, m.thrower) {
            (Some(r), Some(t)) if r != t && m.pl[r].team == 0 && m.disc.time < 0.3 => {
                m.own_slot = m.teams[0].iter().position(|&q| q == r).unwrap() as i64;
                m.human = None;
                true
            }
            _ => false,
        }
    };
    only(&[]);
    let mut m = scenario(0, in_flight).remove(0);
    assert!(!m.human_recv_go() && !m.human_jump() && !m.human_dive(Vec3::ZERO, true), "no commands without the switch");
    only(&["receiver_commands"]);
    let r = m.receiver.unwrap();
    assert!(m.human_recv_go(), "she runs to the disc");
    let (spot, from) = (m.recv_go_spot, m.pl[r].pos);
    let _ = from;
    m.step(DT);
    assert!(m.phase != Phase::FLIGHT || m.pl[r].goal.distance_to(spot) < 1e-3, "her goal is the interception point, with her stick untouched");
    only(&[]);
    m.step(DT);
    assert!(m.pl[r].goal.distance_to(spot) > 1e-3, "off the switch the computer does not take her there");
    only(&["receiver_commands"]);
    let mut m2 = scenario(0, in_flight).remove(0);
    let r2 = m2.receiver.unwrap();
    assert!(m2.human_jump());
    assert!(m2.pl[r2].air > 0.0, "she is in the air");
    let mut m3 = scenario(0, in_flight).remove(0);
    let r3 = m3.receiver.unwrap();
    assert!(m3.human_dive(Vec3::ZERO, true) || m3.human_dive(Vec3::new(1.0, 0.0, 0.0), false));
    assert_eq!(m3.dive_by, Some(r3), "she lays out");
    only(&[]);
}

#[test]
fn home_and_away_forces_send_the_thrower_to_a_sideline() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let marking = |m: &mut Match| m.phase == Phase::HOLD && m.holder.is_some() && m.offence == 1 && m.marker_().is_some() && m.hold_time > 0.2;
    for fix in [false, true] {
        only(if fix { &["force_home_away"] } else { &[] });
        let mut m = scenario(0, marking).remove(0);
        m.call_force(0, "home");
        if !fix {
            assert_ne!(m.force[0], "home", "the original has no home force");
            continue;
        }
        assert_eq!(m.force[0], "home");
        m.defence[0] = "person".to_string();
        let z = m.mark_side().z;
        assert!(z > 0.5, "home: the mark takes the near sideline away... she is forced to it ({z})");
        m.call_force(0, "away");
        let z = m.mark_side().z;
        assert!(z < -0.5, "away: the other sideline ({z})");
    }
    only(&[]);
}

#[test]
fn the_other_defender_plays_front_or_prevent_of_her_receiver() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let setup = |m: &mut Match| {
        if m.phase != Phase::HOLD || m.holder.is_none() || m.offence != 1 || m.hold_time < 0.3 {
            return false;
        }
        for k in 0..7 {
            let q = m.teams[0][k];
            if m.pl[q].role != "mark" && !m.pl[q].benched {
                if let Some(o) = m.pl[q].mark {
                    if o != m.holder.unwrap() && m.pl[o].team == 1 {
                        m.human = Some(q);
                        return true;
                    }
                }
            }
        }
        false
    };
    only(&[]);
    let mut m = scenario(0, setup).remove(0);
    assert!(!m.call_stance("front"), "no stance without the switch");
    only(&["defender_stances"]);
    for (kind, want) in [("front", "front"), ("prevent", "prevent")] {
        let mut m = scenario(0, setup).remove(0);
        let q = m.human.unwrap();
        let o = m.pl[q].mark.unwrap();
        assert!(m.call_stance(kind));
        assert_eq!(m.stance, want);
        for _ in 0..(4.0 / DT) as usize {
            m.step(DT);
            if m.phase != Phase::HOLD || m.human != Some(q) {
                break;
            }
        }
        let (a, b) = (m.pl[q].pos, m.pl[o].pos);
        let dx = (a.x - b.x) as f64 * m.dir[1] as f64;
        if m.phase == Phase::HOLD && m.human == Some(q) {
            if kind == "prevent" {
                assert!(dx > 2.0, "prevent: deep of her receiver ({dx:.1} m)");
            } else {
                assert!(dx < 1.5, "front: not behind her receiver ({dx:.1} m)");
            }
        }
    }
    only(&[]);
}
