// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use racer_view::flags::{FlagTracker, YELLOW};
use racer_view::hud::{notice_lines, repair_text, Hud, REPAIRED_TEXT, WHEEL_OFF_WAY, WRECK_TEXT, WRECK_WAY};
use std::path::PathBuf;

fn roots() -> Option<(PathBuf, PathBuf)> {
    let t = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let p = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    (t.join("monza").is_dir() && p.join("monza.glue").exists()).then_some((t, p))
}

fn monza(stall: bool) -> Session { monza_ai(stall, 0) }
fn monza_ai(stall: bool, nai: usize) -> Session {
    let (t, p) = roots().unwrap();
    Session::from_data(&t, &t, "monza", Some(&p.join("monza.glue")), "Lotus", nai, SessionOpts { practice: true, no_stall_start: !stall, ..Default::default() }).expect("monza session")
}

fn inp(throttle: f64, brake: f64, steer: f64) -> Input { Input { throttle, brake, steer, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } }

fn lines(s: &Session) -> Vec<String> { notice_lines(&Hud::from_world(&s.world, None)).into_iter().map(|l| l.0).collect() }

fn drive_at_wall(s: &mut Session, fl: &mut FlagTracker, steer: f64, at: f64, turn: f64, vcap: f64, secs: f64, stop_wreck: bool) -> (u32, f64, bool) {
    let (mut hits, mut v_hit, mut still, mut turned, mut th0) = (0u32, f64::NAN, 0.0, false, f64::NAN);
    let t0 = s.player.car.t;
    eprintln!("  start at ({:.1}, {:.1}) heading {:.3}", s.player.car.x, s.player.car.z, s.player.car.theta);
    while s.player.car.t - t0 < secs {
        let ad = s.autodrive_next();
        let c = &s.player.car;
        let mut i = if c.t - t0 < at { ad } else {
            if th0.is_nan() { th0 = c.theta; eprintln!("  steer {steer} from ({:.1}, {:.1}) heading {:.3} at {:.1} m/s", c.x, c.z, c.theta, c.v); }
            if (c.theta - th0).abs() >= turn { turned = true; }
            inp(if vcap.is_finite() { 0.4 } else { 1.0 }, 0.0, if turned { 0.0 } else { steer })
        };
        if c.v > vcap { i.throttle = 0.0; }
        let v_before = c.v;
        let w = s.step(&i).clone();
        fl.feed(&w, false);
        if !s.wreck.active && s.pre.last[3] > 1.0e3 { if hits == 0 { v_hit = v_before; } hits += 1; }
        if stop_wreck && s.wreck.active { break; }
        if hits > 0 && s.player.car.v.abs() < 0.2 { still += 1.0 / 60.0; if still >= 1.0 { return (hits, v_hit, true); } } else { still = 0.0; }
    }
    (hits, v_hit, false)
}

#[test]
fn a_wall_wreck_on_a_track_its_notice_yellow_flag_shift_r_reverse_and_a_pit_stop() {
    if roots().is_none() { eprintln!("no game data / start pack: skipped"); return; }
    unsafe { std::env::remove_var("RACER_RECOVER_MEATBALL"); }
    let mut wrecked_run = None;
    for (steer, at) in [(0.3, 5.0), (-0.3, 5.0), (0.15, 6.0), (-0.15, 6.0), (0.5, 4.0), (-0.5, 4.0)] {
        let mut s = monza(false); let mut fl = FlagTracker::new();
        let (hits, v_hit, _) = drive_at_wall(&mut s, &mut fl, steer, at, 0.6, f64::INFINITY, 25.0, true);
        let c = &s.player.car;
        eprintln!("steer {steer} at {at} s: {hits} wall frames (first at {v_hit:.1} m/s), wrecked {} at t {:.2} ({:.1}, {:.1}) {:.1} m/s; damage {:?} engine {:.2}",
            s.wreck.active, c.t, c.x, c.z, c.v, s.pre.damage, s.pre.engine);
        if s.wreck.active { wrecked_run = Some((s, fl, steer)); break; }
    }
    let (mut s, mut fl, steer) = wrecked_run.expect("one of the runs wrecks the car on a wall");
    let w = s.world.clone();
    assert!(w.wrecked, "the live world reports the wreck on a track");
    let mut hud = Hud::from_world(&w, None);
    assert!(hud.wrecked);
    assert_eq!(lines(&s), vec![WRECK_TEXT.to_string(), WRECK_WAY.to_string()], "the wreck notice, Julia's words (its wheels still on)");
    hud.meatball = false; fl.apply(&w, &mut hud, false);
    assert!(hud.flag != YELLOW && fl.log.is_empty(), "no yellow without a field: {:?}", fl.log);
    for _ in 0..60 { let w = s.step(&inp(0.0, 1.0, 0.0)).clone(); fl.feed(&w, false); assert!(w.wrecked && s.wreck.active); }
    eprintln!("1 s into the wreck: meatball {} (until {:.2}), damage {:.2}", s.world.view.meatball, s.world.view.meatball_until, s.world.view.damage);
    let first = s;
    unsafe { std::env::set_var("RACER_WRECK_AT", "3"); }
    let mut s = monza_ai(false, 2); let mut fl = FlagTracker::new();
    let mut yellow_t = Vec::new();
    for _ in 0..(12 * 60) {
        let i = s.autodrive_next(); let w = s.step(&i).clone(); fl.feed(&w, false);
        let mut hud = Hud::from_world(&w, None); hud.meatball = false; fl.apply(&w, &mut hud, false);
        if hud.flag == YELLOW { yellow_t.push(w.you.t); }
    }
    unsafe { std::env::remove_var("RACER_WRECK_AT"); }
    eprintln!("with a field: yellow from t {:?} to {:?}; {:?}", yellow_t.first(), yellow_t.last(), fl.log);
    assert!(s.wreck.active && s.world.wrecked);
    assert!(fl.log.iter().any(|e| e.1 == "your car wrecked"), "the tracker saw the wreck: {:?}", fl.log);
    let (y0, y1) = (yellow_t.first().copied().unwrap_or(f64::NAN), yellow_t.last().copied().unwrap_or(f64::NAN));
    assert!((y0 - 3.0).abs() < 0.1 && (y1 - y0 - 7.0).abs() < 0.1, "the yellow flag is out for 7 s from the wreck ({y0:.2} to {y1:.2})");
    unsafe { std::env::set_var("RACER_WRECK_AT", "3"); }
    let mut s = monza(false);
    for _ in 0..(4 * 60) { let i = s.autodrive_next(); s.step(&i); }
    unsafe { std::env::remove_var("RACER_WRECK_AT"); }
    assert!(s.wreck.active && s.wreck.off == [false; 4] && s.world.wrecked, "the hook wrecks the car, its wheels on: {:?}", s.wreck.off);
    assert_eq!(lines(&s), vec![WRECK_TEXT.to_string(), WRECK_WAY.to_string()], "the wreck notice, Julia's words");
    assert!(s.recover(), "Shift+R: all four wheels are on");
    for _ in 0..30 { s.step(&inp(0.0, 0.0, 0.0)); }
    assert!(!s.wreck.active && !s.world.wrecked && lines(&s).is_empty(), "Shift+R clears the wreck and its notice: {:?}", lines(&s));
    assert!(!s.world.view.meatball, "no meatball over the fresh car");
    for julia in [false, true] {
        if julia { unsafe { std::env::set_var("RACER_RECOVER_MEATBALL", "julia"); } }
        let mut s = monza(false);
        for _ in 0..120 { s.step(&inp(0.5, 0.0, 0.0)); }
        s.pre.damage = [0.3, 0.0, 0.0, 0.0];
        for _ in 0..30 { s.step(&inp(0.5, 0.0, 0.0)); }
        assert!(s.world.view.meatball, "the damage raises the meatball");
        s.recover();
        for _ in 0..60 { s.step(&inp(0.0, 0.0, 0.0)); }
        assert_eq!(s.world.view.meatball, julia, "1 s after Shift+R the meatball is {} (RACER_RECOVER_MEATBALL={})", if julia { "up" } else { "down" }, if julia { "julia" } else { "unset" });
        unsafe { std::env::remove_var("RACER_RECOVER_MEATBALL"); }
    }
    let mut rest = None;
    for (st, turn) in [(steer, 1.2), (-steer, 1.2), (steer, 0.8), (-steer, 0.8)] {
        let mut s = monza(false); let mut fl = FlagTracker::new();
        let (hits, v_hit, rested) = drive_at_wall(&mut s, &mut fl, st, 3.0, turn, 6.0, 40.0, false);
        let c = &s.player.car;
        eprintln!("slow, steer {st} turn {turn}: {hits} wall frames (at {v_hit:.1} m/s), rested {rested} at ({:.1}, {:.1}) heading {:.2}, wrecked {}", c.x, c.z, c.theta, s.wreck.active);
        if rested && !s.wreck.active { rest = Some(s); break; }
    }
    let mut s = rest.expect("a slow run rests against the wall");
    let (x0, z0, th) = (s.player.car.x, s.player.car.z, s.player.car.theta);
    for _ in 0..120 { s.step(&inp(0.4, 0.0, 0.0)); }
    let fwd = (s.player.car.x - x0) * th.cos() + (s.player.car.z - z0) * th.sin();
    eprintln!("nose-in: 2 s of 40 % throttle forward moves it {fwd:.2} m along its heading (gear {})", s.player.car.gear);
    let (x1, z1) = (s.player.car.x, s.player.car.z);
    let mut sd = inp(0.0, 0.0, 0.0); sd.shift_down = true;
    s.step(&sd);
    assert_eq!(s.player.car.gear, -1, "a downshift press at a standstill in Auto selects reverse");
    for _ in 0..180 { s.step(&inp(0.4, 0.0, 0.0)); }
    let back = -((s.player.car.x - x1) * th.cos() + (s.player.car.z - z1) * th.sin());
    eprintln!("reverse: 3 s of 40 % throttle backs it {back:.2} m (v {:.2} m/s, gear {})", s.player.car.v, s.player.car.gear);
    assert!(back > 2.0, "reverse backs the car off the wall ({back:.2} m)");
    let mut su = inp(0.0, 1.0, 0.0); su.shift_up = true;
    for _ in 0..60 { s.step(&inp(0.0, 1.0, 0.0)); }
    s.step(&su);
    assert!(s.player.car.gear >= 0, "an upshift press leaves reverse (gear {})", s.player.car.gear);
    let mut torn = if first.wreck.off.iter().any(|&o| o) { Some(first) } else { None };
    if torn.is_none() { for (steer, at, turn) in [(0.3, 9.0, 1.0), (-0.3, 9.0, 1.0), (0.5, 9.0, 1.2), (-0.5, 9.0, 1.2), (0.3, 12.0, 0.8), (-0.3, 12.0, 0.8), (0.5, 7.0, 1.4), (-0.5, 7.0, 1.4)] {
        let mut s = monza(false); let mut fl = FlagTracker::new();
        drive_at_wall(&mut s, &mut fl, steer, at, turn, f64::INFINITY, 30.0, true);
        for _ in 0..180 { if !s.wreck.active { break; } s.step(&inp(0.0, 0.0, 0.0)); }
        eprintln!("hard hit, steer {steer} at {at} s turning {turn}: wrecked {} wheels off {:?}", s.wreck.active, s.wreck.off);
        if s.wreck.active && s.wreck.off.iter().any(|&o| o) { torn = Some(s); break; }
    } }
    let mut s = torn.expect("a hard hit tears a wheel off");
    assert_eq!(s.world.view.wheels_off, s.wreck.off, "the world says which wheels are gone");
    assert_eq!(lines(&s), vec![WRECK_TEXT.to_string(), WHEEL_OFF_WAY.to_string()], "the notice: only R");
    let (x, z) = (s.player.car.x, s.player.car.z);
    assert!(!s.recover(), "Shift+R is refused with a wheel off");
    s.step(&inp(0.0, 0.0, 0.0));
    assert!(s.wreck.active && (s.player.car.x - x).hypot(s.player.car.z - z) < 1.0, "the wreck stays where it is");
    unsafe { std::env::set_var("JM_WHEELOFF_RULE", "0"); }
    assert!(s.recover() && !s.wreck.active && s.wreck.off == [false; 4], "JM_WHEELOFF_RULE=0: Shift+R clears it, a new car with four wheels");
    unsafe { std::env::remove_var("JM_WHEELOFF_RULE"); }
    unsafe { std::env::set_var("RACER_WRECK_AT", "3"); std::env::set_var("RACER_WRECK_LOOSE", "1"); }
    let mut s = monza(false);
    for _ in 0..(4 * 60) { let i = s.autodrive_next(); s.step(&i); }
    unsafe { std::env::remove_var("RACER_WRECK_AT"); std::env::remove_var("RACER_WRECK_LOOSE"); }
    assert!(s.wreck.active && s.wreck.off == [true, false, false, false] && s.world.wrecked, "the hooks: {:?}", s.wreck.off);
    assert!(!s.recover());
    let mut s = monza(true);
    assert!(s.race.pits.is_some(), "practice runs the pit rules");
    let secs = racer_race::pit::repair_secs(0.3);
    let n = secs.ceil() as i64;
    let (mut seen_service, mut seen_restored, mut t_done, mut first) = (Vec::new(), 0u32, f64::NAN, None);
    for k in 0..(secs.ceil() as usize + 8) * 60 {
        if k == 30 { s.pre.damage = [0.3, 0.0, 0.0, 0.0]; }
        s.step(&inp(0.0, 1.0, 0.0));
        let st = s.race.pits.as_ref().unwrap().p.st;
        let l = lines(&s);
        if st == 1 { if first.is_none() { first = Some(s.player.car.t); } if let Some(m) = l.first() { if seen_service.last() != Some(m) { seen_service.push(m.clone()); } } }
        if st == 2 && t_done.is_nan() { t_done = s.player.car.t; }
        if st == 2 && l.first().map(String::as_str) == Some(REPAIRED_TEXT) { seen_restored += 1; }
        if st == 2 && s.player.car.t - t_done > 4.1 { assert!(l.is_empty(), "the restored notice goes after 4 s"); }
    }
    let c = &s.player.car;
    eprintln!("pit stop: service from t {:?} to {t_done:.2}; notices {:?}; restored notice {seen_restored} frames; car at ({:.1}, {:.1}); {:?}", first, seen_service, c.x, c.z, s.pitx.lines);
    assert!(first.is_some() && t_done.is_finite(), "the damaged car in its box is served");
    assert_eq!(seen_service.first(), Some(&repair_text(n)));
    assert_eq!(seen_service.last(), Some(&repair_text(1)));
    assert_eq!(seen_service.len() as i64, n, "a count-down {n}..1: {seen_service:?}");
    assert!((t_done - first.unwrap() - secs).abs() < 0.05, "the crew's time: {secs} s");
    assert!((238..=241).contains(&seen_restored), "\"Damage repaired\" shows 4 s ({seen_restored} frames)");
    assert!(s.pre.damage == [0.0; 4] && !s.world.view.meatball);
}
