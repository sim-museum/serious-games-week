// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use std::sync::Mutex;
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

static LOCK: Mutex<()> = Mutex::new(());

fn only(on: &[&str]) {
    for n in ["mark_level", "thrower_pivot", "fake_no_tells", "force_home_away"] {
        vu_sim::fixes::set(n, on.contains(&n));
    }
}

fn mark_off(m: &mut Match) -> Option<(f64, f64)> {
    let h = m.holder?;
    let k = m.marker_()?;
    let (a, b) = (m.pl[k].pos, m.pl[h].pos);
    let d = m.dir[m.offence as usize] as f64;
    let dist = ((a.x - b.x) as f64).hypot((a.z - b.z) as f64);
    Some(((a.x - b.x) as f64 * d, dist))
}

fn behind_share(seeds: std::ops::Range<i64>, secs: f64) -> (f64, f64) {
    let (mut n, mut behind, mut plain, mut plain_n) = (0, 0, 0.0, 0);
    for seed in seeds {
        let mut m = Match::new(seed, -1);
        m.async_ai = false;
        m.adapt_d = true;
        m.def_model = true;
        m.set_real_pace(true);
        m.start_pickup(false);
        for _ in 0..(secs / DT) as usize {
            m.step(DT);
            if m.phase != Phase::HOLD || m.hold_time <= 1.0 || m.defence[(1 - m.offence) as usize] != "person" {
                continue;
            }
            let Some((ahead, dist)) = mark_off(&mut m) else { continue };
            if dist > 3.0 {
                continue;
            }
            n += 1;
            if ahead < -0.15 {
                behind += 1;
            }
            if m.mark_pose_now().is_empty() {
                plain += dist;
                plain_n += 1;
            }
        }
    }
    assert!(n > 2000, "too few held moments: {n}");
    (behind as f64 / n as f64, plain / plain_n.max(1) as f64)
}

#[test]
fn the_computers_mark_is_not_behind_the_thrower() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    only(&["fake_no_tells", "force_home_away"]);
    let (before, d0) = behind_share(1..4, 150.0);
    only(&["fake_no_tells", "force_home_away", "mark_level"]);
    let (after, d1) = behind_share(1..4, 150.0);
    only(&[]);
    eprintln!("behind the thrower: {:.1}% -> {:.1}%; the plain stance {d0:.2} m -> {d1:.2} m", 100.0 * before, 100.0 * after);
    assert!(before > 0.15, "the original's mark is behind the thrower often (the dump lean): {:.1}%", 100.0 * before);
    assert!(after < 0.04, "with the fix she is level or ahead: behind {:.1}% of the held moments", 100.0 * after);
    assert!((0.8..=1.25).contains(&d1), "an arm's reach off: {d1:.2} m");
}

#[test]
fn the_mark_side_is_never_turned_past_level() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use vu_gd::Vec3;
    for df in [1.0, -1.0] {
        for deg in [0.0f64, 30.0, 67.0, 80.0, 90.0, 120.0, 170.0] {
            for side in [1.0, -1.0] {
                let a = deg.to_radians();
                let ms = Vec3::new(df * a.cos(), 0.0, side * a.sin());
                for dl in [0.0, 0.5, 1.0] {
                    let v = Match::mark_level_side(ms, df, dl);
                    assert!((v.length() as f64 - 1.0).abs() < 1e-4);
                    assert!(v.x as f64 * df >= 0.2 - 1e-6 || ms.z.abs() < 0.05, "{deg} deg, lean {dl}: {v:?}");
                    if ms.z.abs() >= 0.05 {
                        assert!(v.z as f64 * side > 0.0, "she keeps her side: {v:?}");
                    }
                }
            }
        }
    }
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

fn pivot_run(fix: bool) -> Option<(f64, f64, Option<f64>)> {
    only(if fix { &["thrower_pivot", "mark_level"] } else { &["thrower_pivot"] });
    for seed in 1..30 {
        let mut m = Match::new(seed, 0);
        m.async_ai = false;
        m.one_player = true;
        m.own_want = true;
        let mut found = false;
        for _ in 0..(150.0 / DT) as usize {
            m.step(DT);
            if human_holds(&mut m) {
                found = true;
                break;
            }
        }
        if !found {
            continue;
        }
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
        let Some(k) = m.marker_() else { continue };
        let ms = m.mark_side();
        m.pl[k].pos = m.pl[h].pos + ms * vu_sim::match_::consts::MARK_DIST;
        m.pl[k].vel = vu_gd::Vec3::ZERO;
        let mut worst = 0.0f64;
        let mut far = 0.0f64;
        let mut ok = true;
        for (dir, secs) in [(-1.0, 0.9), (1.0, 0.9)] {
            for i in 0..(secs / DT) as usize {
                if m.holder != Some(h) || m.phase != Phase::HOLD {
                    ok = false;
                    break;
                }
                m.pivot_turn(dir, DT);
                m.step(DT);
                if i as f64 * DT > 0.3 {
                    if let Some((ahead, dist)) = mark_off(&mut m) {
                        worst = worst.min(ahead);
                        far = far.max(dist);
                    }
                }
            }
        }
        if !ok {
            continue;
        }
        let mut level_at = None;
        for i in 0..(1.5 / DT) as usize {
            if m.holder != Some(h) || m.phase != Phase::HOLD {
                break;
            }
            m.step(DT);
            if let Some((ahead, dist)) = mark_off(&mut m) {
                if ahead >= -0.15 && dist < 1.6 {
                    level_at = Some(i as f64 * DT);
                    break;
                }
            }
        }
        only(&[]);
        return Some((worst, far, level_at));
    }
    only(&[]);
    None
}

#[test]
fn a_pivoting_thrower_keeps_the_mark_in_front() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (w0, f0, _) = pivot_run(false).expect("no scenario (original)");
    let (w1, f1, back) = pivot_run(true).expect("no scenario (fix)");
    eprintln!("the pivot: worst behind {w0:+.2} m -> {w1:+.2} m, furthest {f0:.2} m -> {f1:.2} m; level again after {back:?} s");
    assert!(w0 < -0.3, "the original crab-steps her round behind the thrower: {w0:+.2} m");
    assert!(w1 >= -0.15, "with the fix she stays level or in front: {w1:+.2} m");
    assert!(f1 < 1.5, "and close: {f1:.2} m");
    assert!(back.is_some_and(|t| t < 1.0), "level again within 1 s of the turn back: {back:?}");
}
