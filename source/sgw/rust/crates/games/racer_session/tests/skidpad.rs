// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use std::path::PathBuf;

fn circle_fit(p: &[(f64, f64)]) -> (f64, f64, f64) {
    let n = p.len() as f64;
    let (mx, mz) = (p.iter().map(|q| q.0).sum::<f64>() / n, p.iter().map(|q| q.1).sum::<f64>() / n);
    let (mut suu, mut svv, mut suv, mut suuu, mut svvv, mut suvv, mut svuu) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for &(x, z) in p { let (u, v) = (x - mx, z - mz); suu += u * u; svv += v * v; suv += u * v; suuu += u * u * u; svvv += v * v * v; suvv += u * v * v; svuu += v * u * u; }
    let (b1, b2) = (0.5 * (suuu + suvv), 0.5 * (svvv + svuu));
    let det = suu * svv - suv * suv;
    let (uc, vc) = ((b1 * svv - b2 * suv) / det, (suu * b2 - suv * b1) / det);
    (uc + mx, vc + mz, (uc * uc + vc * vc + (suu + svv) / n).sqrt())
}

fn circle_run(tracks: &std::path::Path, steer: f64, throttle: f64) -> (bool, f64, f64, f64, f64, f64, f64) {
    let mut s = Session::from_data(tracks, tracks, "skidpad", None, "Lotus", 0, SessionOpts { practice: true, ..Default::default() }).unwrap();
    let d = racer_session::skidpad::ConstDrive { segs: vec![(steer, throttle, f64::INFINITY)], ramp: 4.0 };
    let (mut pts, mut ay, mut vv, mut yaw0, mut yaw1) = (Vec::new(), Vec::new(), Vec::new(), f64::NAN, 0.0);
    let n = 40 * 60;
    for k in 0..n {
        let inp = d.input(s.player.car.t);
        let w = s.step(&inp).clone();
        assert!(w.you.x.is_finite() && w.you.v.is_finite(), "frame {k}");
        assert!(w.you.y.abs() < 0.6, "the car stays on the flat pad (y {:.3})", w.you.y);
        if k >= n - 10 * 60 {
            pts.push((w.you.x, w.you.z)); ay.push(w.you.v * s.player.telemetry().2); vv.push(w.you.v);
            if yaw0.is_nan() { yaw0 = s.player.car.theta; } yaw1 = s.player.car.theta;
        }
    }
    let (cx, cz, rr) = circle_fit(&pts);
    let v = vv.iter().sum::<f64>() / vv.len() as f64;
    let ay_read = ay.iter().map(|a| a.abs()).sum::<f64>() / ay.len() as f64;
    let vspread = vv.iter().cloned().fold(0.0, f64::max) - vv.iter().cloned().fold(f64::MAX, f64::min);
    let steady = v > 3.0 && vspread < 0.05 * v;
    eprintln!("skidpad {steer},{throttle}: v {v:.2} m/s (spread {vspread:.2}), circle R {rr:.2} m at ({cx:.1}, {cz:.1}), readout ay {ay_read:.3} m/s2 = {:.3} g, v^2/R {:.3}; turned {:.1} rad in 10 s; steady {steady}",
        ay_read / 9.80665, v * v / rr, yaw1 - yaw0);
    (steady, v, rr, ay_read, v * v / rr, yaw1 - yaw0, cx.hypot(cz))
}

#[test]
fn the_skidpad_loads_and_a_constant_lock_circles_it_with_the_lateral_readout_true() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    if !tracks.is_dir() { eprintln!("no game data at {}: skipped", tracks.display()); return; }
    let mut s = Session::from_data(&tracks, &tracks, "skidpad", None, "Lotus", 6, SessionOpts { practice: false, wet: 4, ..Default::default() }).unwrap();
    assert!(s.pad.is_some(), "the skidpad session");
    assert!(s.ai.is_empty() && s.opts.practice && !s.race.cfg.is_race && s.opts.wet == 1, "alone, practice, dry");
    let c = &s.player.car;
    assert!(c.x.hypot(c.z) < 0.05 && c.theta.abs() < 1e-3 && c.v == 0.0, "standing at the pad's centre, heading 0 (after the build's settle): {:.4},{:.4} {:.5}", c.x, c.z, c.theta);
    assert!(s.fuel.is_none(), "no fuel burn on the skidpad (FUEL_ON = !SKIDPAD)");
    let mut vmax = 0.0f64;
    for _ in 0..600 { let inp = s.autodrive_next(); assert_eq!(inp.throttle, 0.6); let w = s.step(&inp).clone(); assert!(w.you.x.is_finite()); vmax = vmax.max(w.you.v); }
    assert!(vmax > 10.0, "the gate driver gets the car moving (v max {vmax:.1})");
    assert_eq!(s.race.laps, 0, "no laps on the skidpad");
    assert!(s.world.view.line.is_none(), "no map line on the skidpad");
    s.recover();
    let c = &s.player.car;
    assert!(c.x.hypot(c.z) < 0.05 && c.v == 0.0 && c.theta.abs() < 1e-3, "respawned at the centre: {:.3},{:.3} v {:.2}", c.x, c.z, c.v);
    let (mut checked, mut on_pad) = (0, 0);
    for (st, th) in [(0.25, 0.15), (0.20, 0.20), (0.10, 0.30)] {
        let (steady, v, rr, ay_read, ay_path, turned, centre) = circle_run(&tracks, st, th);
        if !steady { continue; }
        assert!((ay_read - ay_path).abs() < 0.03 * ay_path, "{st},{th}: the lateral readout {ay_read:.3} matches v^2/R {ay_path:.3} within 3 %");
        checked += 1;
        let path_turn = v * (599.0 / 60.0) / rr;
        assert!((turned.abs() - path_turn).abs() < 0.03 * path_turn, "{st},{th}: turned {turned:.3} rad, the path {path_turn:.3}");
        if centre + rr < 100.0 { on_pad += 1; eprintln!("  {st},{th}: a {:.0} m circle on the pad at {v:.1} m/s", 2.0 * rr); }
    }
    assert!(checked > 0, "no fixed input reached a steady circle");
    assert!(on_pad > 0, "no fixed input circled within the pad's 200 m ring");
}

fn steer_sign(tracks: &std::path::Path) -> f64 {
    let mut s = Session::from_data(tracks, tracks, "skidpad", None, "Lotus", 0, SessionOpts { practice: true, ..Default::default() }).unwrap();
    let d = racer_session::skidpad::ConstDrive { segs: vec![(0.3, 0.3, f64::INFINITY)], ramp: 0.5 };
    let th0 = s.player.car.theta;
    for _ in 0..240 { let inp = d.input(s.player.car.t); s.step(&inp); }
    let dth = s.player.car.theta - th0;
    assert!(dth.abs() > 0.05, "a 0.3 lock turns the car ({dth:.3} rad in 4 s)");
    dth.signum()
}

fn wall_run(tracks: &std::path::Path, sgn: f64, throttle: f64, vcap: f64, hoff: f64, secs: usize) -> (f64, f64, f64, u32, f64, f64, bool, Session) {
    use racer_session::skidpad::{PadWall, WALL_R};
    let mut s = Session::from_data(tracks, tracks, "skidpad", None, "Lotus", 0, SessionOpts { practice: true, ..Default::default() }).unwrap();
    let d = racer_session::skidpad::ConstDrive { segs: vec![(0.0, 0.3, 2.0), (0.0, 0.6_f64.min(throttle), 2.0), (0.0, throttle, f64::INFINITY)], ramp: 1.0 };
    let w = PadWall::new(WALL_R);
    let (mut v_hit, mut rmax, mut reach, mut hits, mut wrecked) = (f64::NAN, 0.0f64, 0.0f64, 0u32, false);
    for k in 0..secs * 60 {
        let mut inp = d.input(s.player.car.t);
        let c = &s.player.car;
        let bearing = if c.x.hypot(c.z) > 2.0 { c.z.atan2(c.x) } else { 0.0 };
        let mut err = c.theta - bearing - hoff;
        while err > std::f64::consts::PI { err -= 2.0 * std::f64::consts::PI; }
        while err < -std::f64::consts::PI { err += 2.0 * std::f64::consts::PI; }
        inp.steer = (-sgn * 0.8 * err).clamp(-0.2, 0.2);
        if c.v > vcap { inp.throttle = 0.0; }
        let v_before = c.v;
        let wd = s.step(&inp).clone();
        let c = &s.player.car;
        assert!(wd.you.x.is_finite() && c.v.is_finite(), "frame {k}");
        let r = c.x.hypot(c.z);
        rmax = rmax.max(r); reach = reach.max(w.reach(c.x, c.z, c.theta));
        if !wrecked && s.pre.last[3] > 1.0e3 { if hits == 0 { v_hit = v_before; } hits += 1; }
        wrecked |= s.wreck.active;
        if k % 120 == 0 { eprintln!("  t {:5.1} s: r {r:7.2} m, v {:5.2} m/s, heading error {err:+.3} rad, contact force {:.0} N, wrecked {}", k as f64 / 60.0, c.v, s.pre.last[3], s.wreck.active); }
        assert!(r < WALL_R, "frame {k}: the car's centre is through the wall (r {r:.2} m)");
        if hoff != 0.0 && hits >= 6 { break; }
    }
    let c = &s.player.car;
    eprintln!("skidpad wall, throttle {throttle} (speed cap {vcap} m/s, {hoff} rad off square): wall hit at {v_hit:.1} m/s, centre out to {rmax:.2} m, reach {reach:.3} m (wall {WALL_R} m), {hits} contact frames, wrecked {wrecked}; ends at r {:.2} m, {:.2} m/s; {}",
        c.x.hypot(c.z), c.v, s.ground_report());
    let out = (v_hit, rmax, reach, hits, c.x.hypot(c.z), c.v, wrecked);
    (out.0, out.1, out.2, out.3, out.4, out.5, out.6, s)
}

#[test]
fn a_car_driven_radially_outward_stops_at_the_pads_wall() {
    use racer_session::skidpad::{PadWall, WALL_R, SPAWN};
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    if !tracks.is_dir() { eprintln!("no game data at {}: skipped", tracks.display()); return; }
    if !racer_session::skidpad::wall_on() { eprintln!("RACER_SKIDPAD_NO_WALL is set: skipped"); return; }
    let pen = PadWall::new(WALL_R).pen;
    let sgn = steer_sign(&tracks);
    for (throttle, vcap, hoff, secs, v_min) in [(1.0, f64::INFINITY, 0.0, 30, 25.0), (0.4, f64::INFINITY, 0.0, 40, 10.0), (0.2, f64::INFINITY, 0.0, 60, 3.0), (0.3, 8.0, 1.05, 60, 5.0)] {
        let (v_hit, rmax, reach, hits, r_end, v_end, wrecked, mut s) = wall_run(&tracks, sgn, throttle, vcap, hoff, secs);
        let (dmg, eng) = (s.pre.damage, s.pre.engine);
        eprintln!("  throttle {throttle} (cap {vcap}): damage per corner {dmg:?}, engine {eng:.3}, wrecked {wrecked}");
        assert!(hits > 0, "throttle {throttle}: the wall contact registered");
        assert!(v_hit > v_min, "throttle {throttle}: the car met the wall at speed ({v_hit:.1} m/s)");
        assert!(rmax > 100.5, "throttle {throttle}: the car drove past the widest circle (out to {rmax:.1} m)");
        assert!(reach <= WALL_R + pen + 0.02, "throttle {throttle}: the car never crossed the wall (reach {reach:.3} m, the face at {WALL_R} m, clamp depth {pen} m)");
        assert!(r_end < WALL_R, "throttle {throttle}: the car ends inside the wall (r {r_end:.2} m, {v_end:.2} m/s)");
        if vcap.is_finite() {
            assert!(!wrecked && !s.wreck.active, "a {v_hit:.1} m/s knock wrecks nothing");
            assert!(dmg.iter().all(|&d| d < 0.2) && eng == 0.0, "a {v_hit:.1} m/s knock costs little: {dmg:?}, engine {eng}");
            assert!(v_end > 0.5 * v_hit, "the car drives on past the touch ({v_end:.1} m/s after {v_hit:.1})");
        }
        if throttle == 1.0 {
            assert!(wrecked && s.wreck.active, "a full-throttle hit wrecks the car, as a track's wall does");
            assert!(dmg.iter().any(|&d| d > 0.5) && eng > 0.5, "and damages it: {dmg:?}, engine {eng}");
            s.recover();
            let c = &s.player.car;
            assert!((c.x - SPAWN.0).hypot(c.z - SPAWN.1) < 0.05 && c.v == 0.0 && (c.theta - SPAWN.2).abs() < 1e-3, "at the spawn: {:.3},{:.3} v {:.2}", c.x, c.z, c.v);
            assert!(!s.wreck.active && s.pre.damage == [0.0; 4] && s.pre.engine == 0.0, "repaired: {:?}, engine {}", s.pre.damage, s.pre.engine);
            let d = racer_session::skidpad::ConstDrive { segs: vec![(0.0, 0.4, f64::INFINITY)], ramp: 0.5 };
            let t0 = s.player.car.t;
            for _ in 0..5 * 60 { let inp = d.input(s.player.car.t - t0); s.step(&inp); }
            let c = &s.player.car;
            eprintln!("  after Shift+R, 5 s at 40 %: {:.1} m/s, r {:.1} m, wrecked {}", c.v, c.x.hypot(c.z), s.wreck.active);
            assert!(c.v > 6.0 && c.x.hypot(c.z) > 10.0 && !s.wreck.active, "the fresh car drives ({:.1} m/s, r {:.1} m)", c.v, c.x.hypot(c.z));
        }
    }
}

#[test]
fn stopping_in_the_pads_pit_box_repairs_the_car_and_stopping_outside_it_does_not() {
    use racer_session::skidpad::{in_pit_box, PIT_HALF};
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    if !tracks.is_dir() { eprintln!("no game data at {}: skipped", tracks.display()); return; }
    if !racer_session::skidpad::wall_on() { eprintln!("RACER_SKIDPAD_NO_WALL is set: skipped"); return; }
    assert!(in_pit_box(0.0, 0.0) && in_pit_box(PIT_HALF.0, -PIT_HALF.1) && !in_pit_box(PIT_HALF.0 + 0.1, 0.0) && !in_pit_box(0.0, PIT_HALF.1 + 0.1));
    let bent = [0.3, 0.3, 0.0, 0.0];
    for (go_s, inside) in [(0.5, true), (2.5, false)] {
        let mut s = Session::from_data(&tracks, &tracks, "skidpad", None, "Lotus", 0, SessionOpts { practice: true, ..Default::default() }).unwrap();
        assert!(s.race.pits.is_some(), "the pad has its pit");
        let (mut stop_t, mut fixed_t, mut serv, mut hit) = (f64::NAN, f64::NAN, 0u32, false);
        for _ in 0..20 * 60 {
            let t = s.player.car.t;
            if t >= go_s && !hit { hit = true; s.pre.damage = bent; }
            let inp = racer_sim::world::Input { throttle: if t < go_s { 0.35 } else { 0.0 }, brake: if t < go_s { 0.0 } else { 1.0 }, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true };
            s.step(&inp);
            let st = s.race.pits.as_ref().unwrap().p.st;
            if st == 1 { serv += 1; }
            if stop_t.is_nan() && t > go_s && s.player.car.v < 0.5 { stop_t = s.player.car.t; }
            if fixed_t.is_nan() && st == 2 { fixed_t = s.player.car.t; }
        }
        let c = &s.player.car;
        eprintln!("pit box test, {go_s} s of throttle: stopped at ({:.2}, {:.2}) at t {stop_t:.2} s, in the box {}; {serv} frames in service, repaired at t {fixed_t:.2} s; damage now {:?}",
            c.x, c.z, in_pit_box(c.x, c.z), s.pre.damage);
        assert_eq!(in_pit_box(c.x, c.z), inside, "the run stopped where it meant to ({:.2}, {:.2})", c.x, c.z);
        assert!(c.v < 0.5);
        if inside {
            assert!(fixed_t - stop_t >= 8.0 - 0.05 && fixed_t - stop_t < 9.0, "the crew works 8 s (stopped {stop_t:.2}, repaired {fixed_t:.2})");
            assert!(s.pre.damage == [0.0; 4] && s.pre.engine == 0.0, "repaired: {:?}", s.pre.damage);
            assert!(!s.world.view.meatball, "no meatball after the repair");
        } else {
            assert_eq!(serv, 0, "no stop outside the box");
            assert!(fixed_t.is_nan() && s.pre.damage == bent, "not repaired outside the box: {:?}", s.pre.damage);
            assert!(s.world.view.meatball || s.race.pits.as_ref().unwrap().p.meatball_t > 0.0, "the meatball was shown for the damage");
        }
    }
}

#[test]
fn a_1955_car_loads_on_the_skidpad_and_drives() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    if !tracks.is_dir() { eprintln!("no game data at {}: skipped", tracks.display()); return; }
    for radial in [false, true] {
        let mut s = Session::from_data(&tracks, &tracks, "skidpad", None, "55s0", 0, SessionOpts { practice: true, radial55: radial, ..Default::default() })
            .unwrap_or_else(|e| panic!("the 1955 car on the skidpad (radial {radial}): {e}"));
        assert!(s.pad.is_some() && s.ai.is_empty());
        let mut vmax = 0.0f64;
        for _ in 0..600 { let inp = s.autodrive_next(); let w = s.step(&inp).clone(); assert!(w.you.x.is_finite() && w.you.v.is_finite()); vmax = vmax.max(w.you.v); }
        assert!(vmax > 5.0, "the 1955 car drives on the pad (radial {radial}, v max {vmax:.1})");
    }
}
