// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::field;
use vu_sim::match_::consts::{COUNT_RANGE, DT};
use vu_sim::match_::endzone::{EZ_IN, EZ_PACE};
use vu_sim::match_::{Match, Phase};
use vu_sim::var::Var;

fn view_game(seed: i64, pickup: bool, ez: bool) -> Match {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.set_qualities(true);
    m.set_real_pace(true);
    m.realism_1217 = true;
    m.zonebeat = true;
    m.ez_rules = ez;
    m.apply_wind_setting();
    if pickup {
        m.start_pickup(false);
        m.apply_wind_setting();
    }
    m
}

fn to_hold(m: &mut Match) {
    for _ in 0..(90.0 / DT) as usize {
        m.step(DT);
        if m.phase == Phase::HOLD && !m.is_pull && m.holder.is_some() && m.phase_time > 0.2 {
            return;
        }
    }
    panic!("no held disc in 90 s");
}

fn flat(v: Vec3) -> f64 {
    ((v.x * v.x + v.z * v.z) as f64).sqrt()
}

#[derive(Debug, Default)]
struct Restart {
    team: i64,
    lay: Vec3,
    pivot: Vec3,
    carrier: Option<usize>,
    carry_s: f64,
    carry_m: f64,
    carry_top: f64,
    disc_off: f64,
    stall_before: f64,
    stall_at: (f64, i64),
    mark_d: f64,
    said: Vec<String>,
}

fn restart(m: &mut Match) -> Restart {
    let mut r = Restart::default();
    let mut was = m.phase;
    let mut carry_t0: Option<f64> = None;
    for _ in 0..(40.0 / DT) as usize {
        m.step(DT);
        if was != Phase::PICKUP && m.phase == Phase::PICKUP {
            r.lay = m.disc.pos;
        }
        if let Some(c) = m.ez_carry {
            if carry_t0.is_none() {
                carry_t0 = Some(m.clock);
                r.carrier = Some(c);
                r.carry_m = flat(m.ez_line.unwrap() - m.pl[c].pos);
            }
            if m.clock - carry_t0.unwrap() > 1.0 {
                r.carry_top = r.carry_top.max(flat(m.pl[c].vel));
            }
            r.disc_off = r.disc_off.max(flat(m.disc.pos - m.pl[c].pos));
        }
        if m.phase == Phase::PICKUP {
            r.stall_before = r.stall_before.max(m.stall);
        }
        if m.phase == Phase::HOLD && m.holder.is_some() {
            let h = m.holder.unwrap();
            r.team = m.offence;
            r.pivot = m.pl[h].pos;
            r.stall_at = (m.stall, m.stall_called);
            if let Some(t0) = carry_t0 {
                r.carry_s = m.clock - t0;
            }
            r.mark_d = m.teams[(1 - m.offence) as usize]
                .iter()
                .filter(|&&q| m.pl[q].role == "mark" || m.pl[q].mark == Some(h))
                .map(|&q| flat(m.pl[q].pos - m.pl[h].pos))
                .fold(f64::INFINITY, f64::min);
            break;
        }
        was = m.phase;
    }
    r.said = (0..m.events.len()).map(|i| m.events.at(i as i64).dict().at("text").s().to_string()).collect();
    r
}

fn line_x(side: f64) -> f64 {
    side * (field::pitch_goal() - EZ_IN)
}

fn loose(m: &mut Match, at: Vec3) {
    m.holder = None;
    m.disc.pos = Vec3::f32(at.x, 0.0, at.z);
    m.disc.vel = Vec3::ZERO;
    m.deflect = vu_sim::var::Dict::new();
}

fn assert_line_restart(r: &Restart, side: f64, z: f64, what: &str, marker: bool) {
    assert!((r.pivot.x as f64 - line_x(side)).abs() < 0.02, "{what}: the pivot x {:.2}, the goal line {:.2}: {r:?}", r.pivot.x, line_x(side));
    assert!((r.pivot.z as f64 - z).abs() < 0.05, "{what}: the pivot z {:.2}, the nearest point {z:.2}", r.pivot.z);
    assert!(!Match::ez_in_end_zone(r.pivot), "{what}: the pivot in an end zone");
    assert!(r.carrier.is_some(), "{what}: no carry: {r:?}");
    assert!(r.carry_m > 1.0, "{what}: carried {:.1} m", r.carry_m);
    assert!(r.carry_top <= EZ_PACE + 0.01, "{what}: the carry at {:.2} m/s (a jog is {EZ_PACE})", r.carry_top);
    assert!(r.carry_s >= r.carry_m / EZ_PACE, "{what}: {:.1} m in {:.2} s is faster than a jog", r.carry_m, r.carry_s);
    assert!(r.carry_s <= r.carry_m / EZ_PACE + 3.0, "{what}: {:.1} m took {:.2} s", r.carry_m, r.carry_s);
    assert!(r.disc_off < 1.2, "{what}: the disc {:.2} m off the carrier", r.disc_off);
    assert_eq!(r.stall_before, 0.0, "{what}: a stall count before the pivot");
    assert_eq!(r.stall_at, (0.0, 0), "{what}: the count at the pivot");
    assert!(!marker || r.mark_d < COUNT_RANGE, "{what}: the marker {:.2} m from the pivot (the count's range {COUNT_RANGE})", r.mark_d);
    assert!(r.said.iter().any(|s| s.contains("takes it to the goal line")), "{what}: said {:?}", r.said);
    eprintln!("[endzone] {what}: {:.1} m to the line in {:.2} s (top {:.2} m/s), the marker {:.2} m off the pivot", r.carry_m, r.carry_s, r.carry_top, r.mark_d);
}

#[test]
fn a_drop_in_the_end_zone_is_carried_to_the_goal_line() {
    let mut m = view_game(5, false, true);
    to_hold(&mut m);
    let o = m.offence;
    let d = m.dir[o as usize] as f64;
    let g = field::pitch_goal();
    let r0 = m.teams[o as usize].iter().copied().find(|&q| Some(q) != m.holder).unwrap();
    let at = Vec3::new(d * (g + 9.0), 0.0, 6.0);
    m.stall = 5.0;
    m.stall_called = 5;
    loose(&mut m, at);
    let why = format!("#{} drops it", m.pl[r0].number);
    m.turnover_(at, &why, Some(r0));
    let r = restart(&mut m);
    assert_eq!(r.team, 1 - o, "the other team's disc");
    assert!(flat(r.lay - at) < 0.5, "the disc lay where it fell ({at:?}), not at the line: {:?}", r.lay);
    assert_line_restart(&r, d, 6.0, "drop", true);
    assert!(m.stop_next.contains("taken to the goal line"), "the stop's next line: {}", m.stop_next);
}

#[test]
fn an_incomplete_huck_landing_in_the_end_zone_is_carried_to_the_goal_line() {
    for (seed, z) in [(7, -12.0), (8, 0.0), (9, 15.5)] {
        let mut m = view_game(seed, false, true);
        to_hold(&mut m);
        let o = m.offence;
        let d = m.dir[o as usize] as f64;
        let at = Vec3::new(d * (field::pitch_goal() + 14.0), 0.0, z);
        loose(&mut m, at);
        m.grounded_(at);
        let r = restart(&mut m);
        assert_eq!(r.team, 1 - o);
        assert_line_restart(&r, d, z, &format!("huck seed {seed}"), true);
    }
}

#[test]
fn a_throw_away_out_of_the_end_zone_restarts_on_the_goal_line() {
    let (l, w, g) = (field::pitch_l(), field::pitch_w(), field::pitch_goal());
    for (k, (lx, lz, side)) in [(3.0, 2.0, false), (0.5, -3.0, false), (10.0, 0.0, true)].into_iter().enumerate() {
        let mut m = view_game(11 + k as i64, false, true);
        to_hold(&mut m);
        let o = m.offence;
        let d = m.dir[o as usize] as f64;
        let last = if side { Vec3::new(d * (g + lx), 0.0, w - 0.2) } else { Vec3::new(d * (l - lx), 0.0, lz) };
        let out = if side { Vec3::new(last.x as f64, 0.0, w + 4.0) } else { Vec3::new(d * (l + 4.0), 0.0, lz) };
        loose(&mut m, out);
        m.last_in = last;
        m.grounded_(out);
        let r = restart(&mut m);
        assert_eq!(r.team, 1 - o);
        assert!((r.pivot.x as f64 - line_x(d)).abs() < 0.02, "out {k}: the pivot x {:.2}, the goal line {:.2}", r.pivot.x, line_x(d));
        assert!(!Match::ez_in_end_zone(r.pivot), "out {k}: the pivot in the end zone: {r:?}");
        assert_eq!(r.stall_at, (0.0, 0));
        eprintln!("[endzone] out {k}: last in {last:?}, the pivot {:?}", r.pivot);
    }
}

#[test]
fn a_turnover_in_the_end_zone_the_new_offence_attacks_restarts_on_its_goal_line() {
    let mut m = view_game(13, false, true);
    to_hold(&mut m);
    let o = m.offence;
    let d = m.dir[o as usize] as f64;
    let at = Vec3::new(-d * (field::pitch_goal() + 5.0), 0.0, -8.0);
    loose(&mut m, at);
    m.turnover_(at, "block", None);
    let r = restart(&mut m);
    assert_eq!(r.team, 1 - o);
    assert_line_restart(&r, -d, -8.0, "block in the new offence's attacking end zone", true);
}

#[test]
fn an_interception_in_her_own_end_zone_is_carried_to_the_goal_line() {
    let mut m = view_game(17, false, true);
    to_hold(&mut m);
    let o = m.offence;
    let d = m.dir[o as usize] as f64;
    let p = m.teams[(1 - o) as usize][2];
    let at = Vec3::new(d * (field::pitch_goal() + 7.0), 0.0, 3.0);
    m.pl[p].pos = at;
    m.pl[p].vel = Vec3::ZERO;
    m.holder = None;
    m.dead_start_(vu_sim::dict! {"take" => Var::P(p)});
    let r = restart(&mut m);
    assert_eq!(r.team, 1 - o);
    assert_eq!(r.carrier, Some(p), "the interceptor carries it");
    assert_line_restart(&r, d, 3.0, "interception", false);
}

#[test]
fn a_holder_carried_into_the_end_zone_goes_back_to_the_goal_line() {
    let mut m = view_game(19, false, true);
    to_hold(&mut m);
    let o = m.offence;
    let d = m.dir[o as usize] as f64;
    let h = m.holder.unwrap();
    m.pl[h].pos = Vec3::new(d * (field::pitch_goal() + 2.5), 0.0, 4.0);
    m.pl[h].vel = Vec3::new(d * 3.0, 0.0, 0.0);
    let mut back_t = None;
    for i in 0..(10.0 / DT) as usize {
        m.step(DT);
        assert_eq!(m.phase, Phase::HOLD, "no throw from the end zone (step {i})");
        assert_eq!(m.holder, Some(h));
        if m.ez_carry.is_none() {
            back_t = Some(i as f64 * DT);
            break;
        }
        assert_eq!(m.stall, 0.0, "no count on her way back");
    }
    let t = back_t.expect("she never got back to the line");
    assert!((m.pl[h].pos.x as f64 - line_x(d)).abs() < 0.02, "on the line: {:.2}", m.pl[h].pos.x);
    assert!(t > 2.5 / EZ_PACE, "back in {t:.2} s");
    eprintln!("[endzone] 14.3: 2.5 m back to the line in {t:.2} s");
}

#[test]
fn off_the_old_restart_stands() {
    let mut m = view_game(5, false, false);
    to_hold(&mut m);
    let o = m.offence;
    let d = m.dir[o as usize] as f64;
    let at = Vec3::new(d * (field::pitch_goal() + 9.0), 0.0, 6.0);
    loose(&mut m, at);
    m.turnover_(at, "block", None);
    let r = restart(&mut m);
    assert!(r.carrier.is_none(), "no carry with the rules off");
    assert!(!Match::ez_in_end_zone(r.lay), "the disc put at the line at once: {:?}", r.lay);
}

fn chase_out(m: &mut Match, q: usize, from: Vec3, way: Vec3, v: f64, secs: f64, steer: Option<Vec3>) -> (f64, f64) {
    let p = m.teams[(1 - m.offence) as usize].iter().copied().find(|&x| m.pl[x].mark == Some(q)).expect("her defender");
    m.pl[q].pos = from;
    m.pl[p].pos = from - way * 1.5;
    m.pl[p].vel = way * v;
    let (mut dout, mut qout) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let beyond = |x: Vec3| ((x.x as f64).abs() - field::pitch_l()).max((x.z as f64).abs() - field::pitch_w());
    for _ in 0..(secs / DT) as usize {
        m.pick_left = 10.0;
        m.pl[q].vel = way * v;
        m.pl[q].pos += way * v * DT;
        m.pl[q].goal = m.pl[q].pos;
        if let Some(s) = steer {
            m.pl[p].steer = s;
        }
        m.step(DT);
        assert_eq!(m.phase, Phase::HOLD);
        dout = dout.max(beyond(m.pl[p].pos));
        qout = qout.max(beyond(m.pl[q].pos));
    }
    (dout, qout)
}

fn person(m: &mut Match) {
    m.defence = vec!["person".into(), "person".into()];
}

#[test]
fn the_computers_defender_does_not_follow_a_receiver_off_the_field() {
    for ez in [true, false] {
        let mut worst = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for seed in [21, 22] {
            let mut m = view_game(seed, false, ez);
            person(&mut m);
            to_hold(&mut m);
            let d = m.dir[m.offence as usize] as f64;
            let h = m.holder.unwrap();
            let q = m.teams[m.offence as usize].iter().copied().find(|&x| x != h).unwrap();
            let (l, w) = (field::pitch_l(), field::pitch_w());
            let back = chase_out(&mut m, q, Vec3::new(d * (l - 4.0), 0.0, 3.0), Vec3::new(d, 0.0, 0.0), 6.0, 3.0, None);
            let side = chase_out(&mut m, q, Vec3::new(0.0, 0.0, w - 4.0), Vec3::new(0.0, 0.0, 1.0), 6.0, 3.0, None);
            assert!(back.1 > 10.0 && side.1 > 10.0, "the receiver ran off: {back:?} {side:?}");
            worst = (worst.0.max(back.0), worst.1.max(side.0));
        }
        eprintln!("[endzone] rules {ez}: the defender's farthest beyond the back line {:.2} m, beyond a sideline {:.2} m", worst.0, worst.1);
        if ez {
            assert!(worst.0 <= 0.0 && worst.1 <= 0.0, "the defender left the field: {worst:?}");
        } else {
            assert!(worst.0 > 1.0 || worst.1 > 1.0, "before the rules she followed her off: {worst:?}");
        }
    }
}

#[test]
fn a_humans_defender_stays_on_unless_her_stick_takes_her_off() {
    let mut checked = 0;
    for seed in [23, 24, 25, 26] {
        for steer in [false, true] {
            let mut m = Match::new(seed, 0);
            m.async_ai = false;
            m.own_want = true;
            m.def_by_stick = true;
            m.auto_def = [true, false];
            m.ez_rules = true;
            person(&mut m);
            let mut ok = false;
            for _ in 0..(400.0 / DT) as usize {
                m.step(DT);
                if m.phase == Phase::HOLD && !m.is_pull && m.offence == 1 && m.phase_time > 0.5 {
                    ok = true;
                    break;
                }
            }
            assert!(ok, "no held disc of the other team's");
            let me = m.human.expect("her own player");
            let Some(q) = m.pl[me].mark.filter(|&q| Some(q) != m.holder) else { continue };
            let d = m.dir[1] as f64;
            let way = Vec3::new(d, 0.0, 0.0);
            let from = Vec3::new(d * (field::pitch_l() - 4.0), 0.0, 2.0);
            let (dout, qout) = chase_out(&mut m, q, from, way, 6.0, 3.0, steer.then_some(way));
            eprintln!("[endzone] autodef seed {seed}, stick {steer}: her defender {dout:.2} m beyond the line, the receiver {qout:.2} m");
            if steer {
                assert!(dout > 2.0, "her own stick takes her off the field: {dout:.2}");
            } else {
                assert!(dout <= 0.0, "the computer running her defender took her off the field: {dout:.2}");
            }
            checked += 1;
        }
    }
    assert!(checked >= 2, "her player marked a thrower in every seed");
}

#[test]
fn in_play_the_restarts_and_the_defence_keep_to_the_lines() {
    for (seed, pickup) in [(31, false), (32, true)] {
        let mut m = view_game(seed, pickup, true);
        let mut was = m.phase;
        let (mut held_in_ez, mut d_off) = (0, f64::NEG_INFINITY);
        let mut lay: Option<Vec3> = None;
        let mut bad = vec![];
        for _ in 0..(600.0 / DT) as usize {
            if m.phase == Phase::OVER {
                break;
            }
            let dead_at = (m.phase == Phase::DEAD).then_some(m.disc.pos);
            m.step(DT);
            if was == Phase::DEAD && m.phase != Phase::DEAD {
                lay = dead_at;
            }
            if m.phase == Phase::PULL {
                lay = None;
            }
            if m.phase != was && m.phase == Phase::HOLD && was == Phase::PICKUP {
                let h = m.holder.unwrap();
                if let Some(a) = lay.take() {
                    if Match::ez_in_end_zone(a) {
                        let want = Match::ez_line_point(a);
                        if flat(m.pl[h].pos - want) > 0.05 {
                            bad.push(format!("down at {a:?}: the pivot {:?}, not {want:?}", m.pl[h].pos));
                        }
                    }
                }
            }
            if m.phase == Phase::HOLD && m.ez_carry.is_none() {
                if let Some(h) = m.holder {
                    if field::in_attacking_endzone(m.pl[h].pos, m.dir[m.offence as usize]) {
                        held_in_ez += 1;
                    }
                }
            }
            if matches!(m.phase, Phase::HOLD | Phase::PICKUP) && m.phase_time > 1.0 {
                for &p in m.teams[(1 - m.offence) as usize].iter().filter(|&&p| !m.pl[p].benched) {
                    let x = m.pl[p].pos;
                    let o = ((x.x as f64).abs() - field::pitch_l()).max((x.z as f64).abs() - field::pitch_w());
                    if o > 0.0 && std::env::var("EZDBG").is_ok() {
                        eprintln!("DBG t {:.2} ph {} p {p} role {} pos {:?} goal {:?} vel {:?} steer {:?} holder {:?} mark {:?}", m.clock, m.phase, m.pl[p].role, m.pl[p].pos, m.pl[p].goal, m.pl[p].vel, m.pl[p].steer, m.holder, m.pl[p].mark);
                    }
                    d_off = d_off.max(o);
                }
            }
            was = m.phase;
        }
        let st = |k: &str| m.stats.get(k, 0).f();
        eprintln!(
            "[endzone] seed {seed} pickup {pickup}: turnovers {} | carried to the line {} ({:.1} m in {:.1} s) | back to the line (14.3) {} | held in the attacking end zone {held_in_ez} frames | the defence's farthest off the field {d_off:.2} m",
            st("turnovers"),
            st("ez_carries"),
            st("ez_carry_m"),
            st("ez_carry_s"),
            st("ez_backs")
        );
        assert!(bad.is_empty(), "{bad:?}");
        assert!(held_in_ez <= 1, "held in the end zone she attacks: {held_in_ez} frames");
        assert!(d_off <= 0.0, "a defender {d_off:.2} m off the field");
    }
}
