// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::{CATCH_TOP, DT};
use vu_sim::match_::{Match, Phase};
use vu_sim::var::{Dict, Var};

fn holding(seed: i64) -> Match {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    for _ in 0..(120.0 / DT) as usize {
        m.step(DT);
        if m.phase == Phase::HOLD && m.offence == 0 && m.holder.is_some() && !m.ai_holds() && m.windup_left <= 0.0 {
            return m;
        }
    }
    panic!("no hold");
}

fn shot(seed: i64, dist: f64, speed: f64, kind: &str, opts: Dict, lock: bool, free_lead: bool) -> Option<f64> {
    shot_c(seed, dist, speed, kind, opts, lock, free_lead, true)
}

fn shot_c(seed: i64, dist: f64, speed: f64, kind: &str, opts: Dict, lock: bool, free_lead: bool, clamp: bool) -> Option<f64> {
    let mut m = holding(seed);
    m.free_lead = free_lead;
    m.reach_clamp = clamp;
    m.skill_k = [1e9, 1e9];
    let h = m.holder.unwrap();
    let d = m.dir[0] as f64;
    let hp = m.pl[h].pos;
    let r = m.teams[0].iter().copied().find(|&q| q != h).unwrap();
    for &q in &m.teams[1].clone() {
        m.pl[q].pos = Vec3::new(hp.x as f64 - d * 25.0, 0.0, 15.0);
        m.pl[q].vel = Vec3::ZERO;
    }
    let side = -signum(hp.z as f64 + 0.001);
    let p0 = Vec3::new(hp.x as f64 + d * dist, 0.0, hp.z as f64 - side * speed * 1.0);
    let v = Vec3::new(0.0, 0.0, side * speed);
    m.pl[r].pos = p0;
    m.pl[r].vel = v;
    m.pl[r].legs = vu_sim::var::Arr::new();
    let t0 = m.clock;
    let o = opts.duplicate(false);
    o.set("by_hand", true);
    if lock {
        o.set("to", Var::P(r));
    }
    if !m.user_throw_opts(p0, kind, o) {
        return None;
    }
    for _ in 0..(3.0 / DT) as usize {
        m.step(DT);
        let t = m.clock - t0;
        m.pl[r].pos = p0 + v * t;
        m.pl[r].vel = v;
        if m.phase == Phase::FLIGHT {
            let path = vu_sim::disc_flight::simulate(&m.disc, DT, 0.0, 8.0, m.wind);
            let mut best = f64::INFINITY;
            for (tt, p) in path {
                let y = p.y as f64;
                if (0.4..CATCH_TOP - 0.2).contains(&y) {
                    let her = p0 + v * (t + tt);
                    best = best.min(Vec3::new(p.x as f64, 0.0, p.z as f64).distance_to(her) as f64);
                }
            }
            return Some(best);
        }
        if m.phase != Phase::HOLD {
            return None;
        }
    }
    None
}

fn signum(x: f64) -> f64 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

fn planned(m: &Match) -> Vec3 {
    let a = m.pending.as_ref().expect("a throw wound up").borrow().arrival;
    Vec3::new(a.x as f64, 0.0, a.z as f64)
}

fn miss_at(m: &Match, p: Vec3) -> f64 {
    let r = m.pending.as_ref().expect("a throw wound up").borrow();
    let flat = |q: &Vec3| Vec3::new(q.x as f64, 0.0, q.z as f64).distance_to(Vec3::new(p.x as f64, 0.0, p.z as f64)) as f64;
    let band = r.path.iter().filter(|(_, q)| (0.4..CATCH_TOP - 0.2).contains(&(q.y as f64))).map(|(_, q)| flat(q)).fold(f64::INFINITY, f64::min);
    band.min(flat(&r.arrival))
}

fn spot_setup(seed: i64, at_dist: f64, across: f64) -> (Match, usize, Vec3) {
    let mut m = holding(seed);
    m.skill_k = [1e9, 1e9];
    let h = m.holder.unwrap();
    let d = m.dir[0] as f64;
    let hp = m.pl[h].pos;
    for &q in &m.teams[1].clone() {
        m.pl[q].pos = Vec3::new(hp.x as f64 - d * 25.0, 0.0, 15.0);
    }
    let mates: Vec<usize> = m.teams[0].iter().copied().filter(|&q| q != h).collect();
    for (i, &q) in mates.iter().enumerate() {
        m.pl[q].pos = Vec3::new(hp.x as f64 - d * 12.0, 0.0, -15.0 + 6.0 * i as f64);
        m.pl[q].vel = Vec3::ZERO;
        m.pl[q].legs = vu_sim::var::Arr::new();
    }
    let r = mates[0];
    let at = Vec3::new(hp.x as f64 + d * at_dist, 0.0, (hp.z as f64 + across).clamp(-15.0, 15.0));
    m.pl[r].pos = at;
    (m, r, at)
}

fn hand() -> Dict {
    vu_sim::dict! {"by_hand" => true}
}

#[test]
fn a_throw_not_by_hand_is_as_before() {
    let (mut m, _r, _at) = spot_setup(5, 6.0, -10.0);
    let hp = m.pl[m.holder.unwrap()].pos;
    let spot = Vec3::new(hp.x as f64 + m.dir[0] as f64 * 40.0, 0.0, hp.z as f64);
    assert!(m.user_throw_opts(spot, "scoober", Dict::new()));
    assert!(miss_at(&m, spot) > 5.0, "a scripted scoober to 40 m is not brought back");
}

const KINDS: &[&str] = &["backhand", "forehand", "hammer"];

#[test]
fn a_running_receiver_is_led_locked_or_with_the_free_target_on_her() {
    for kind in KINDS {
        for lock in [true, false] {
            for dist in [8.0, 12.0, 16.0, 20.0, 25.0] {
                let miss = shot(3, dist, 6.0, kind, Dict::new(), lock, true).expect("thrown");
                eprintln!("{kind} lock {lock} {dist} m: {miss:.2} m from her");
                assert!(miss < 0.5, "{kind} lock {lock} at {dist} m: the disc comes down {miss:.2} m from her");
            }
        }
    }
    for (nm, o) in [("floaty", vu_sim::dict! {"floaty" => 0.6}), ("high", vu_sim::dict! {"high" => 1.0}), ("low", vu_sim::dict! {"low" => true})] {
        for lock in [true, false] {
            let miss = shot(3, 14.0, 6.0, "backhand", o.clone(), lock, true).expect("thrown");
            eprintln!("backhand {nm} lock {lock}: {miss:.2} m");
            assert!(miss < 0.5, "backhand {nm} lock {lock}: {miss:.2} m from her");
        }
    }
    for (kind, dist, o) in [("scoober", 8.0, Dict::new()), ("scoober", 10.0, Dict::new()), ("scoober", 12.0, Dict::new()), ("cloud", 9.0, Dict::new()), ("cloud", 12.0, Dict::new()), ("blade", 9.0, Dict::new()), ("backhand", 15.0, vu_sim::dict! {"fake_first" => true}), ("forehand", 18.0, vu_sim::dict! {"fake_first" => true})] {
        for lock in [true, false] {
            let miss = shot(3, dist, 6.0, kind, o.clone(), lock, true).expect("thrown");
            eprintln!("{kind} {o:?} {dist} m lock {lock}: {miss:.2} m");
            let tol = if kind == "scoober" || kind == "cloud" { 1.0 } else { 0.5 };
            assert!(miss < tol, "{kind} {o:?} {dist} m lock {lock}: {miss:.2} m from her");
        }
    }
    let before = shot(3, 16.0, 6.0, "backhand", Dict::new(), false, false).expect("thrown");
    assert!(before > 3.0, "the free target on her without the lead: {before:.2} m behind her");
}

#[test]
fn a_standing_receiver_and_a_free_spot_are_thrown_to_as_before() {
    for kind in KINDS {
        for (dist, across) in [(10.0, 4.0), (16.0, -6.0), (22.0, 2.0)] {
            let mut got = vec![];
            for on in [false, true] {
                let (mut m, _r, at) = spot_setup(5, dist, across);
                m.free_lead = on;
                let spot = at + Vec3::new(0.0, 0.0, 1.0);
                assert!(m.user_throw_opts(spot, kind, hand()), "{kind}: thrown");
                got.push(planned(&m));
            }
            let d = got[0].distance_to(got[1]);
            assert!(d < 0.05, "{kind} {dist} m: a standing receiver's spot moved {d:.2} m with the lead on");
            let mut got = vec![];
            for on in [false, true] {
                let (mut m, _r, at) = spot_setup(5, dist, across);
                m.free_lead = on;
                let spot = at + Vec3::new(0.0, 0.0, if across > 0.0 { -6.0 } else { 6.0 });
                assert!(m.user_throw_opts(spot, kind, hand()), "{kind}: thrown");
                got.push(planned(&m));
            }
            let d = got[0].distance_to(got[1]);
            assert!(d < 0.05, "{kind} {dist} m: a free spot moved {d:.2} m with the lead on");
        }
    }
}

fn far_throw(kind: &str, opts: Dict, far: f64, clamp: bool) -> (f64, f64, bool) {
    let (mut m, _r, _at) = spot_setup(5, 6.0, -10.0);
    m.reach_clamp = clamp;
    let h = m.holder.unwrap();
    let hp = m.pl[h].pos;
    let d = m.dir[0] as f64;
    let spot = Vec3::new(hp.x as f64 + d * far, 0.0, hp.z as f64);
    let (want, limited) = m.clamp_to_reach(spot, kind, &opts);
    opts.set("by_hand", true);
    assert!(m.user_throw_opts(spot, kind, opts), "{kind}: thrown");
    let flat = Vec3::new(hp.x as f64, 0.0, hp.z as f64);
    (miss_at(&m, want), want.distance_to(flat) as f64, limited)
}

#[test]
fn a_target_past_the_reach_stops_there_and_the_disc_lands_there() {
    let mut reach = vec![];
    for (kind, o) in [("backhand", Dict::new()), ("hammer", Dict::new()), ("scoober", Dict::new()), ("blade", Dict::new()), ("cloud", Dict::new()), ("backhand", vu_sim::dict! {"huck" => true})] {
        let (miss, len, limited) = far_throw(kind, o.clone(), 68.0, true);
        eprintln!("{kind} {o:?}: stops {len:.1} m out, the disc {miss:.2} m from there (limited {limited})");
        assert!(limited, "{kind}: 68 m is past its reach");
        assert!(miss <= 1.5, "{kind}: the disc lands {miss:.2} m from the target at the reach");
        reach.push(len);
        let (_, _, lim) = far_throw(kind, o, 6.0, true);
        assert!(!lim, "{kind}: 6 m is inside its reach");
    }
    assert!(reach[0] > reach[2] + 8.0, "a backhand reaches farther than a scoober ({:.1} vs {:.1})", reach[0], reach[2]);
    assert!(reach[5] > reach[0] + 10.0, "a huck reaches farther than a backhand ({:.1} vs {:.1})", reach[5], reach[0]);
    let (mut m, _r, _at) = spot_setup(5, 6.0, -10.0);
    m.reach_clamp = false;
    let hp = m.pl[m.holder.unwrap()].pos;
    let spot = Vec3::new(hp.x as f64 + m.dir[0] as f64 * 40.0, 0.0, hp.z as f64);
    assert!(m.user_throw_opts(spot, "scoober", hand()));
    let off = miss_at(&m, spot);
    assert!(off > 5.0, "the scoober without the clamp misses its 40 m target by {off:.1} m");
}

#[test]
fn a_locked_receiver_past_the_reach_gets_the_throw_as_far_as_it_goes_toward_her() {
    let (mut m, r, _at) = spot_setup(5, 30.0, 0.0);
    let h = m.holder.unwrap();
    let hp = m.pl[h].pos;
    let d = m.dir[0] as f64;
    m.pl[r].vel = Vec3::new(d * 7.0, 0.0, 0.0);
    let o = vu_sim::dict! {"to" => Some(r), "by_hand" => true};
    let lead = m.lead_for(Some(r), "scoober", o.clone());
    let (want, limited) = m.clamp_to_reach(lead, "scoober", &o);
    assert!(limited, "her lead is past the scoober's reach");
    assert!(m.user_throw_opts(lead, "scoober", o), "thrown");
    let flat = Vec3::new(hp.x as f64, 0.0, hp.z as f64);
    let miss = miss_at(&m, want);
    eprintln!("lead {:.1} m out, stops {:.1} m out, the disc {miss:.2} m from there", lead.distance_to(flat), want.distance_to(flat));
    assert!(miss <= 1.5, "the disc comes to the clamp ({miss:.2} m off)");
    assert!((lead - flat).normalized().dot((want - flat).normalized()) > 0.999, "toward her");
}

#[test]
fn the_marker_shrinks_in_steps_with_the_throws_that_reach() {
    use vu_sim::match_::aim::{aim_size, SIZE_MIN, SIZE_THROWS};
    let n = SIZE_THROWS.len();
    assert_eq!(aim_size(n), 1.0);
    assert_eq!(aim_size(1), SIZE_MIN);
    assert_eq!(aim_size(0), SIZE_MIN, "past the longest: held at its reach, smallest");
    assert!(SIZE_MIN >= 0.35, "stays visible");
    for k in 1..n {
        assert!(aim_size(k + 1) > aim_size(k));
    }
}
