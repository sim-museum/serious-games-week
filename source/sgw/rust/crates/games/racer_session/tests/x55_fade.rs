// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::{Path, PathBuf};

const V0: f64 = 30.0;

fn go(thr: f64, brk: f64) -> Input { Input { throttle: thr, brake: brk, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } }

fn stop(tracks: &Path, packd: &Path, radial: bool) -> (Session, f64, f64, f64, f64, f64, f64) {
    let mut s = if radial {
        Session::from_data(tracks, tracks, "skidpad", None, "55s6", 0, SessionOpts { practice: true, radial55: true, ..Default::default() }).unwrap()
    } else {
        Session::from_data(tracks, tracks, "monza", Some(&packd.join("monza.glue")), "55s6", 0, SessionOpts { no_stall_start: true, radial55: false, ..Default::default() }).unwrap()
    };
    assert!(s.x55.as_ref().map_or(false, |x| x.fade_on && x.radial == radial), "the drums are armed on the {} tyre", if radial { "radial" } else { "cross-ply" });
    let mut k = 0;
    while s.player.car.v < V0 { s.step(&go(1.0, 0.0)); k += 1; assert!(k < 60 * 90, "the car reaches {V0} m/s (v {})", s.player.car.v); }
    let t_brake = s.x55.as_ref().unwrap().brake_t;
    let (mut d, mut low, t0) = (0.0, 1.0f64, s.player.car.t);
    let (mut x, mut z) = (s.player.car.x, s.player.car.z);
    let (mut n, mut v_prev, mut v1) = (0, s.player.car.v, f64::NAN);
    while s.player.car.v > 0.5 {
        s.step(&go(0.0, 1.0));
        let c = &s.player.car;
        let dvdt = (v_prev - c.v) * 60.0; v_prev = c.v;
        assert!(dvdt < 20.0 && s.world.you.ontrack, "a clean stop: {dvdt:.1} m/s^2 at {:.1} m/s, on the road {}", c.v, s.world.you.ontrack);
        if v1.is_nan() && c.t - t0 >= 1.0 { v1 = c.v; }
        d += (c.x - x).hypot(c.z - z); x = c.x; z = c.z;
        let b = s.x55.as_ref().unwrap();
        low = low.min(if b.brake_t > 450.0 { let f = racer_session::x55::X55::fade_factor(b.brake_t); f * f } else { 1.0 });
        n += 1; assert!(n < 60 * 120, "the car stops (v {})", c.v);
    }
    let peak = s.x55.as_ref().unwrap().brake_peak;
    let dt = s.player.car.t - t0;
    let a1 = if v1.is_nan() { V0 / dt } else { V0 - v1 };
    (s, d, t_brake, peak, low, dt, a1)
}

#[test]
fn hot_drums_lengthen_the_stop_and_a_recover_cools_them() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    if !tracks.is_dir() || !packd.join("monza.glue").exists() { eprintln!("skip: no {tracks:?} or glue"); return; }
    unsafe { std::env::set_var("RACER_SKIDPAD_NO_WALL", "1"); }
    for radial in [false, true] {
        let tyre = if radial { "radial, skidpad" } else { "cross-ply, Monza" };
        unsafe { std::env::remove_var("JM_BRAKE_T0"); }
        let (_, cold, ct, cpeak, clow, cdt, ca) = stop(&tracks, &packd, radial);
        unsafe { std::env::set_var("JM_BRAKE_T0", "500"); }
        let (mut s, hot, ht, hpeak, hlow, hdt, ha) = stop(&tracks, &packd, radial);
        unsafe { std::env::remove_var("JM_BRAKE_T0"); }
        eprintln!("55s6 ({tyre}) from {V0} m/s: cold drums {cold:.1} m in {cdt:.2} s (drums {ct:.0} C at the pedal, peak {cpeak:.0}, cap {clow:.3}, first second {ca:.1} m/s^2); hot start {hot:.1} m in {hdt:.2} s (drums {ht:.0} C at the pedal, peak {hpeak:.0}, cap {hlow:.3}, first second {ha:.1} m/s^2); x{:.2}", hot / cold);
        assert!(ct < 100.0 && cpeak < 450.0 && clow == 1.0, "{tyre}: one stop from cold stays out of the fade (Julia: 70 -> 20 m/s takes the drums to ~417 C)");
        assert!(ht > 400.0 && hlow < 0.5, "{tyre}: the hot start reaches the fade on the pedal: {ht} C at the pedal, cap {hlow}");
        assert!(ha < 0.7 * ca, "{tyre}: the fade cuts the braking force: {ha:.1} vs {ca:.1} m/s^2 over the first second");
        assert!(hot > 1.3 * cold, "{tyre}: the faded stop is longer: hot {hot:.1} m vs cold {cold:.1} m");
        assert!(s.x55.as_ref().unwrap().brake_t > 400.0);
        s.recover();
        s.step(&go(0.0, 0.0));
        let t = s.x55.as_ref().unwrap().brake_t;
        assert!(t < 21.0, "{tyre}: a recovered car has cold drums: {t}");
        assert_eq!(s.world.view.drums, Some(t), "the view's lamp reads the drums");
    }
}
