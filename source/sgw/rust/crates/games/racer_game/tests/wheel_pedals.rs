// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{CalPaths, Ctrl, JoyMap};
use racer_launcher::evdev::DevClass;
use racer_session::{Session, SessionOpts};
use racer_view::input::{DeviceFrame, InputState, Keys, DEFAULT_STEER_RATIO};
use std::path::{Path, PathBuf};

const NAME: &str = "Test force-feedback wheel";
const REST: [f64; 4] = [0.0, 1.0, 1.0, 1.0];

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("racer_wheel_pedals_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn paths(d: &Path) -> CalPaths {
    CalPaths { conf: d.join("joystick.conf"), profile_dir: d.join("joystick_profiles"), builtin_dir: d.join("controller_profiles") }
}
fn half_wizard_map() -> JoyMap {
    JoyMap { steer: Ctrl::new(1, -0.97, 0.97), throttle: Ctrl::new(2, 0.96, -0.96), ..JoyMap::default() }
}
fn frame(thr: f64, clu: f64, brk: f64) -> DeviceFrame {
    DeviceFrame { axes: vec![0.0, thr, clu, brk], buttons: vec![0; 13] }
}
fn read(s: &mut InputState, f: &DeviceFrame) -> (f64, f64, f64) {
    let i = s.read(1.0 / 60.0, &Keys::default(), Some(f), None);
    (i.throttle, i.brake, i.clutch)
}
fn input_for(class: DevClass, saved: Option<JoyMap>, tag: &str) -> (InputState, String) {
    let d = scratch(tag);
    let p = paths(&d);
    if let Some(m) = saved {
        m.save(&p.conf, &[("mode".into(), "autodetect".into()), ("device".into(), NAME.into()), ("label".into(), format!("{NAME} 2026-12-05"))]).unwrap();
    }
    InputState::from_launcher(&p, NAME, class, &REST, "", DEFAULT_STEER_RATIO, Path::new("/nonexistent/hid"))
}

#[test]
fn released_pedals_read_zero_with_the_half_wizard_calibration_and_with_none() {
    let bad = half_wizard_map();
    let (_, t, b, _, _, _) = bad.apply(&REST, &[0; 13]);
    assert_eq!((t, b), (0.0, 1.0), "the half-wizard map holds the brake with the pedals at rest");
    for class in [DevClass::Wheel, DevClass::Stick] {
        for (saved, tag) in [(Some(half_wizard_map()), "saved"), (None, "none")] {
            let (mut s, src) = input_for(class, saved, &format!("{class:?}_{tag}"));
            assert!(src.contains("built-in"), "{class:?} {tag}: {src}");
            assert_eq!((s.map.throttle.axis, s.map.clutch.axis, s.map.brake.axis), (2, 3, 4), "{class:?} {tag}: {src}");
            assert_eq!(read(&mut s, &frame(1.0, 1.0, 1.0)), (0.0, 0.0, 0.0), "{class:?} {tag}: released pedals read 0");
            assert_eq!(read(&mut s, &frame(-1.0, 1.0, 1.0)), (1.0, 0.0, 0.0), "{class:?} {tag}: the throttle floored");
            let (_, b, _) = read(&mut s, &frame(1.0, 1.0, 0.0));
            assert!(b > 0.6, "{class:?} {tag}: the brake pressed reads {b}");
            assert_eq!(read(&mut s, &frame(1.0, -1.0, 1.0)), (0.0, 0.0, 1.0), "{class:?} {tag}: the clutch pressed");
        }
    }
    let d = scratch("low");
    let rest = [0.0, -1.0, -1.0, -1.0];
    let (mut s, _) = InputState::from_launcher(&paths(&d), NAME, DevClass::Wheel, &rest, "", DEFAULT_STEER_RATIO, Path::new("/nonexistent/hid"));
    assert_eq!(read(&mut s, &DeviceFrame { axes: rest.to_vec(), buttons: vec![0; 13] }), (0.0, 0.0, 0.0));
    assert_eq!(read(&mut s, &DeviceFrame { axes: vec![0.0, 1.0, -1.0, -1.0], buttons: vec![0; 13] }).0, 1.0);
    let good = JoyMap { brake: Ctrl::new(4, 0.96, 0.32), clutch: Ctrl::new(3, 0.96, -0.96), clutch_btn: 0, ..half_wizard_map() };
    let (s, src) = input_for(DevClass::Wheel, Some(good.clone()), "good");
    assert!(src.starts_with("autodetect"), "{src}");
    assert_eq!(s.map, good);
    let d = scratch("stick");
    let (s, src) = InputState::from_launcher(&paths(&d), "A stick", DevClass::Stick, &[0.0, 0.0, 0.0, -1.0], "", DEFAULT_STEER_RATIO, Path::new("/nonexistent/hid"));
    assert_eq!((s.map.throttle.axis, s.map.brake.axis), (2, 2), "a stick: {src}");
}

fn tracks() -> (PathBuf, PathBuf) {
    (PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())),
     PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())))
}

fn drive(car: &str, secs: f64, mark: f64, pedals: impl Fn(f64) -> (f64, f64)) -> (i64, f64, f64) {
    let (tr, packd) = tracks();
    let mut s = Session::from_data(&tr, &tr, "spa67", Some(&packd.join("spa67.glue")), car, 0, SessionOpts::default()).unwrap();
    let (mut inp, _) = input_for(DevClass::Stick, Some(half_wizard_map()), &format!("drive_{car}"));
    let t0 = s.player.car.t;
    let (mut top, mut at_mark) = (0, f64::NAN);
    while s.player.car.t - t0 < secs {
        let t = s.player.car.t - t0;
        let (thr, brk) = pedals(t);
        let p = inp.read(1.0 / 60.0, &Keys::default(), Some(&frame(thr, 1.0, brk)), None);
        let mut i = s.autodrive_next();
        if t >= 1.0 {
            i.throttle = p.throttle;
            i.brake = p.brake;
        }
        i.autoshift = true;
        s.step(&i);
        top = top.max(s.player.car.gear);
        if at_mark.is_nan() && t >= mark {
            at_mark = s.player.car.v;
        }
    }
    (top, s.player.car.v, at_mark)
}

#[test]
fn at_spa_the_released_wheel_coasts_and_floored_the_automatic_box_shifts_up() {
    let (top, v_end, v_mark) = drive("Lotus", 8.0, 6.0, |t| if t < 6.0 { (-1.0, 1.0) } else { (1.0, 1.0) });
    assert!(top >= 3, "floored, the automatic box reached gear {top} ({v_mark:.1} m/s)");
    let coast = v_mark - v_end;
    let (_, vb_end, vb_mark) = drive("Lotus", 8.0, 6.0, |t| if t < 6.0 { (-1.0, 1.0) } else { (1.0, 0.0) });
    let braked = vb_mark - vb_end;
    eprintln!("released: {:.1} -> {:.1} m/s; braking: {:.1} -> {:.1} m/s", v_mark, v_end, vb_mark, vb_end);
    assert!(coast < 0.5 * braked, "released, the car coasts: lost {coast:.1} m/s in 2 s against {braked:.1} braking");
    assert!(v_end > 0.5 * v_mark, "released, the car keeps rolling: {v_mark:.1} -> {v_end:.1} m/s");
    let (top, _, v) = drive("55s5", 12.0, 11.0, |_| (-1.0, 1.0));
    assert!(top >= 3, "55s5 floored: gear {top} at {v:.1} m/s");
}
