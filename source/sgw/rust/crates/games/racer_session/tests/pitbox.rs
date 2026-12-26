// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::pitframe::PitFrame;
use racer_session::pitbox::{self, CAR55, CAR67};
use racer_session::{startdata, Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn roots() -> Option<(PathBuf, PathBuf)> {
    let t = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let p = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    if !t.exists() { eprintln!("pitbox test SKIPPED: no game data"); return None; }
    Some((t, p))
}

fn frame(tracks: &PathBuf, packd: &PathBuf, t: &str) -> Option<PitFrame> {
    let glue = packd.join(format!("{t}.glue"));
    let ds = startdata::build(tracks, tracks, t, if glue.exists() { Some(&glue) } else { None }, "Lotus", 6, &SessionOpts::default()).ok()?;
    PitFrame::from_cfg(&ds.cfg)
}

#[test]
fn stalls_per_track_unique_per_person_and_the_same_on_every_computer() {
    let Some((tracks, packd)) = roots() else { return };
    let mut report = Vec::new();
    for t in ["zandvort", "nurburg", "watglen", "monza", "spa67", "rouen"] {
        let (Some(a), Some(b)) = (frame(&tracks, &packd, t), frame(&tracks, &packd, t)) else { report.push(format!("{t}: no pit frame -- no stalls marked")); continue };
        for (nai, humans) in [(6usize, 3usize), (6, 9), (12, 9), (19, 2)] {
            for car in [CAR67, CAR55] {
                let sa = pitbox::human_stalls(&a, nai, humans, car);
                let sb = pitbox::human_stalls(&b, nai, humans, car);
                assert_eq!(sa, sb, "{t}: the host and a joiner lay out the same stalls");
                for i in 0..sa.len() { for j in i + 1..sa.len() {
                    let (p, q) = (&sa[i], &sa[j]);
                    assert_ne!(p.k, q.k, "{t}: one stall each");
                    let (u, v) = p.local(q.x, q.z);
                    assert!(u.abs() >= p.len - 0.05 || v.abs() >= p.wid - 0.05, "{t}: stalls {} and {} overlap ({u:.2}, {v:.2})", p.k, q.k);
                } }
                let ai: Vec<i64> = (1..=nai as i64).map(|i| a.stall_k(i)).collect();
                for s in &sa { assert!(!ai.contains(&s.k), "{t}: human stall {} is an AI car's", s.k); }
                for s in &sa {
                    let (lo, hi) = a.lane.expect("track.ini gives the lane's bounds");
                    let span = racer_ai::jmod(hi - lo, a.tlap); let u = racer_ai::jmod(s.sd - lo, a.tlap);
                    assert!(u > 0.0 && u < span, "{t}: stall {} at {:.0} m in the lane {lo:.0}..{hi:.0}", s.k, s.sd);
                    let off = (s.sl - a.race_dlat_raw(s.sd)).abs();
                    assert!(off > car.1 + 1.0, "{t}: stall {} clear of the race line ({off:.1} m)", s.k);
                }
                if humans == 3 && nai == 6 { assert_eq!(sa.len(), 3, "{t}: three people, three stalls"); }
                if car == CAR67 {
                    report.push(format!("{t}: {nai} AI + {humans} people -> {} stalls: {}", sa.len(),
                        sa.iter().map(|s| format!("car {} stall_{} ({:.0} m, {:.1})", s.id, s.k, s.sd, s.sl)).collect::<Vec<_>>().join("; ")));
                }
            }
        }
        report.push(format!("{t}: lane {:?}, PIT_IN {:.0} PIT_BOX {:.0} PIT_END {:.0}, {} listed stalls, spacing {:.2} m", a.lane, a.pit_in, a.pit_box, a.pit_end, a.stalls.len(),
            if a.stalls.len() > 1 { (racer_ai::jmod(a.stalls[1].0 - a.stalls[0].0 + a.tlap / 2.0, a.tlap) - a.tlap / 2.0).abs() } else { f64::NAN }));
    }
    for l in &report { println!("PITBOX {l}"); }
    assert!(report.iter().any(|l| l.starts_with("monza: 6 AI + 3 people -> 3")), "{report:?}");
}

fn hold(s: &mut Session, frames: usize) { for _ in 0..frames { s.step(&Input { throttle: 0.0, brake: 1.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }); } }
fn st(s: &Session) -> u8 { s.race.pits.as_ref().unwrap().p.st }
fn dmg(s: &Session) -> f64 { s.pre.damage.iter().sum::<f64>() + s.pre.engine }

#[test]
fn rest_in_your_own_stall_repairs_and_nowhere_else() {
    let Some((tracks, packd)) = roots() else { return };
    for (track, car) in [("monza", "Lotus"), ("zandvort", "55s0")] {
        let mk = || Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), car, 6, SessionOpts { practice: true, ..Default::default() }).unwrap();
        let secs = racer_race::pit::repair_secs(0.5);
        assert!((secs - 22.5).abs() < 1e-9);
        let mut s = mk();
        let mine = s.pitx.stall.clone().expect("your stall");
        assert_eq!(mine.k, 0, "{track}: alone you have stall_0");
        assert_eq!((mine.len, mine.wid), if car == "55s0" { (CAR55.0 + 1.0, CAR55.1 + 0.8) } else { (CAR67.0 + 1.0, CAR67.1 + 0.8) }, "{track}: the car's real size");
        assert!(mine.holds(s.player.car.x, s.player.car.z, s.player.car.theta, s.pitx.car), "{track}: the practice start parks you in it");
        hold(&mut s, 30);
        s.pre.damage = [0.5, 0.0, 0.0, 0.0];
        let fuel0 = s.fuel.as_ref().map(|f| f.litres);
        hold(&mut s, 50);
        assert_eq!(st(&s), 0, "{track}: under a second at rest: no repair yet");
        let mut n = 0; while st(&s) == 0 && n < 30 { hold(&mut s, 1); n += 1; }
        assert_eq!(st(&s), 1, "{track}: a second at rest in your stall: the repair starts");
        assert!((7..=13).contains(&n), "{track}: after a second ({} frames past 50)", n);
        let t0 = s.player.car.t;
        assert!((s.race.pits.as_ref().unwrap().repair_left(t0).unwrap() - secs).abs() < 0.05);
        assert!(s.world.view.pit_own && s.world.view.pit_state == 1 && (s.world.view.pit_secs - secs).abs() < 1e-9);
        while st(&s) == 1 && s.player.car.t < t0 + secs + 2.0 { hold(&mut s, 1); assert!(s.player.car.v.abs() < 0.05, "{track}: held still"); }
        assert_eq!(st(&s), 2, "{track}: repaired");
        assert!((s.player.car.t - t0 - secs).abs() < 0.05, "{track}: in {secs} s ({:.2})", s.player.car.t - t0);
        assert_eq!(dmg(&s), 0.0, "{track}: the damage is gone");
        assert!(s.fuel.as_ref().map(|f| f.litres) <= fuel0, "{track}: the tank is not refilled (damage only)");
        assert!(s.pit_report().contains("damage 0.50 repaired in 22.5 s"), "{}", s.pit_report());
        let mut q = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), car, 6, SessionOpts { practice: true, pit_repairs: racer_race::pit::PitRepairs::Quick, ..Default::default() }).unwrap();
        hold(&mut q, 30);
        q.pre.damage = [0.5, 0.0, 0.0, 0.0];
        let mut n = 0; while st(&q) == 0 && n < 120 { hold(&mut q, 1); n += 1; }
        assert_eq!(st(&q), 1, "{track}: the quick rule's repair starts");
        assert!((q.world.view.pit_secs - 10.0).abs() < 1e-9, "{track}: quick: 10 s ({})", q.world.view.pit_secs);
        let mut s = mk();
        assert!(s.stall_start_at(1));
        s.pre.damage = [0.5, 0.0, 0.0, 0.0];
        hold(&mut s, 60 * 5);
        assert_eq!((st(&s), dmg(&s)), (0, 0.5), "{track}: another's stall repairs nothing");
        let mut s = mk();
        let m = s.pitx.stall.clone().unwrap();
        let (x, z) = m.world(2.2, 0.0);
        s.park(x, z, m.th());
        s.pre.damage = [0.5, 0.0, 0.0, 0.0];
        hold(&mut s, 60 * 5);
        assert!(m.contains(s.player.car.x, s.player.car.z) && !m.holds(s.player.car.x, s.player.car.z, s.player.car.theta, s.pitx.car));
        assert_eq!((st(&s), dmg(&s)), (0, 0.5), "{track}: partly in your stall repairs nothing");
        let mut s = mk();
        s.pre.damage = [0.8, 0.0, 0.0, 0.0];
        hold(&mut s, 80);
        assert_eq!(st(&s), 1);
        hold(&mut s, 120);
        for _ in 0..30 { s.step(&Input { throttle: 1.0, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }); }
        assert_eq!(st(&s), 0, "{track}: driven off");
        assert!(dmg(&s) >= 0.8 - 1e-9, "{track}: the damage stays");
        assert!(s.world.view.pit_abort_t.is_finite());
        assert!(s.pit_report().contains("drove off after"), "{}", s.pit_report());
        assert!(s.pitx.lines.iter().any(|l| l.contains("the damage stays")), "{:?}", s.pitx.lines);
        let mk0 = &s.world.view.stalls;
        assert_eq!(mk0.len(), 1); assert!(mk0[0].mine && (mk0[0].len - m.len).abs() < 1e-12);
        println!("PITBOX {track} ({car}): {}", s.pitx.lines.iter().filter(|l| l.contains("stall")).cloned().collect::<Vec<_>>().join(" | "));
    }
}

#[test]
fn the_skidpad_and_no_stalls_change_nothing() {
    let Some((tracks, _)) = roots() else { return };
    let s = Session::from_data(&tracks, &tracks, "skidpad", None, "Lotus", 0, SessionOpts { practice: true, ..Default::default() }).unwrap();
    assert!(s.race.pits.as_ref().is_some_and(|p| p.own.is_none()));
    assert!(s.pitx.stall.is_none() && s.world.view.stalls.is_empty());
}
