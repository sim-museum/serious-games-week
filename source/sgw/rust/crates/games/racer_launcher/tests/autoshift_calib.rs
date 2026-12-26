// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{CalPaths, Calibrator, Ctrl, Joy, JoyMap, STEPS};
use racer_launcher::evdev::DevClass;
use std::path::Path;

fn paths(dir: &Path) -> CalPaths {
    let _ = std::fs::remove_dir_all(dir);
    CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("jp"), builtin_dir: dir.join("cp") }
}
fn joy(name: &str, held: &[usize]) -> Joy {
    let mut b = vec![0; 12];
    for i in held { b[*i] = 1; }
    Joy { present: true, name: name.into(), class: DevClass::Stick, axes: vec![0.0; 4], buttons: b }
}
fn at(c: &mut Calibrator, name: &str, key: &str) {
    c.frame(&joy(name, &[]));
    c.step = STEPS.iter().position(|k| *k == key).unwrap();
    c.frame(&joy(name, &[]));
}
fn press(c: &mut Calibrator, name: &str, button: usize) {
    c.frame(&joy(name, &[button - 1]));
    c.frame(&joy(name, &[]));
}

#[test]
fn the_four_buttons_and_auto_shift_are_saved_in_the_devices_profile() {
    let dir = std::env::temp_dir().join(format!("sgw_autoshift_cal_{}", std::process::id()));
    let p = paths(&dir);
    let mut c = Calibrator::new(p.clone(), "", "2026-12-07");
    at(&mut c, "Test flight joystick", "fs");
    for (key, btn) in [("fs", 5), ("map", 6), ("aidrive", 7), ("pause", 8), ("autoshift", 9), ("look_left", 10), ("look_right", 11), ("look_back", 12)] {
        assert_eq!(STEPS[c.step], key);
        press(&mut c, "Test flight joystick", btn);
    }
    assert_eq!(STEPS[c.step], "done", "{}", c.capl);
    let w = &c.work;
    assert_eq!((w.fullscreen_btn, w.map_btn, w.aidrive_btn, w.pause_btn, w.autoshift_btn), (5, 6, 7, 8, 9));
    c.save();
    let m = JoyMap::load(&p.device_file("Test flight joystick"));
    assert_eq!((m.fullscreen_btn, m.map_btn, m.aidrive_btn, m.pause_btn, m.autoshift_btn), (5, 6, 7, 8, 9), "the device's profile");
    assert_eq!((m.look_left_btn, m.look_right_btn, m.look_back_btn), (10, 11, 12), "the looks in the device's profile");
    let (r, _) = p.resolve_rest("Test flight joystick", "", DevClass::Stick, &[0.0; 4]);
    assert_eq!(r.autoshift_btn, 9, "the race resolves the same profile");
    assert!(std::fs::read_to_string(&p.conf).unwrap().contains("autoshift_btn 9"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn skipping_auto_shift_leaves_it_unbound_and_each_stick_gets_its_own_profile() {
    let dir = std::env::temp_dir().join(format!("sgw_autoshift_two_{}", std::process::id()));
    let p = paths(&dir);
    let mut a = Calibrator::new(p.clone(), "", "2026-12-07");
    at(&mut a, "Stick A", "autoshift");
    press(&mut a, "Stick A", 3);
    for _ in 0..3 { a.skip(); }
    a.save();
    let mut b = Calibrator::new(p.clone(), "", "2026-12-07");
    at(&mut b, "Stick B", "autoshift");
    for _ in 0..4 { b.skip(); }
    assert_eq!(STEPS[b.step], "done");
    b.save();
    let ra = p.resolve_rest("Stick A", "", DevClass::Stick, &[0.0; 4]).0;
    let rb = p.resolve_rest("Stick B", "", DevClass::Stick, &[0.0; 4]).0;
    assert_eq!((ra.autoshift_btn, rb.autoshift_btn), (3, 0), "the chosen stick's own calibration is the one used");
    assert!(!std::fs::read_to_string(p.device_file("Stick B")).unwrap().contains("autoshift_btn"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_device_without_shift_buttons_cannot_shift_by_hand_and_one_without_a_clutch_axis_gets_an_automatic_clutch() {
    let stick = JoyMap::class_default(DevClass::Stick, 4).unwrap();
    assert_eq!((stick.clutch.axis, stick.clutch_btn), (0, 0), "the stick default has no clutch");
    assert!(stick.manual_ready(4) && stick.auto_clutch(4));
    let no_clutch = JoyMap { clutch: Ctrl::new(0, 0.0, 1.0), clutch_btn: 0, ..JoyMap::default() };
    assert!(no_clutch.manual_ready(3) && no_clutch.auto_clutch(3), "no clutch: the gearbox works it");
    let no_up = JoyMap { up_btn: 0, ..JoyMap::default() };
    assert!(!no_up.manual_ready(3));
    let no_dn = JoyMap { dn_btn: 0, ..JoyMap::default() };
    assert!(!no_dn.manual_ready(3));
    let axis_missing = JoyMap { clutch: Ctrl::new(4, -1.0, 1.0), clutch_btn: 0, ..JoyMap::default() };
    assert!(axis_missing.auto_clutch(3), "a clutch axis the stick does not have: automatic clutch");
    assert!(!axis_missing.auto_clutch(4));
    let wheel = JoyMap::class_default(DevClass::Wheel, 4).unwrap();
    assert!(wheel.manual_ready(4) && !wheel.auto_clutch(4), "the wheel's paddles and clutch pedal");
    assert_eq!(axis_missing.clutch_held_at_rest(&[0.0, 0.0, 0.0, 1.0]), Some((4, 1.0)));
    assert_eq!(axis_missing.clutch_held_at_rest(&[0.0, 0.0, 0.0, -1.0]), None);
    assert_eq!(axis_missing.without_clutch().clutch.axis, 0);
}
