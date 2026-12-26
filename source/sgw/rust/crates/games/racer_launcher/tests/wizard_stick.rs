// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{needs_calibration, CalPaths, Calibrator, Joy, JoyMap, STEPS};
use racer_launcher::evdev::DevClass;

fn paths(tag: &str) -> CalPaths {
    let d = std::env::temp_dir().join(format!("racer_wizstick_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    CalPaths { conf: d.join("joystick.conf"), profile_dir: d.join("joystick_profiles"), builtin_dir: d.join("controller_profiles") }
}

struct Rig { c: Calibrator, name: String, class: DevClass, axes: Vec<f64>, buttons: Vec<i64> }

impl Rig {
    fn joy(&self) -> Joy { Joy { present: true, name: self.name.clone(), class: self.class, axes: self.axes.clone(), buttons: self.buttons.clone() } }
    fn ticks(&mut self, n: usize) { for _ in 0..n { let j = self.joy(); self.c.frame(&j); } }
    fn key(&self) -> &'static str { STEPS[self.c.step] }
    fn to(&mut self, i: usize, v: f64) {
        let from = self.axes[i];
        for k in 1..=6 { self.axes[i] = from + (v - from) * k as f64 / 6.0; self.ticks(1); }
    }
    fn press(&mut self, b: usize) {
        self.buttons[b - 1] = 1;
        self.ticks(2);
        self.buttons[b - 1] = 0;
        self.ticks(2);
    }
}

fn wizard(tag: &str, class: DevClass, rest: &[f64], sweep: &[(usize, f64, f64, f64)], steer: (usize, f64), thr: (usize, f64), brk: (usize, f64)) -> (CalPaths, JoyMap, Vec<f64>) {
    let p = paths(tag);
    let mut r = Rig { c: Calibrator::new(p.clone(), "", "2026-12-20"), name: format!("Virtual {tag}"), class, axes: rest.to_vec(), buttons: vec![0; 12] };
    r.ticks(3);
    assert!(r.c.start_wizard());
    r.ticks(3);
    r.c.capture();
    assert_eq!(r.key(), "sweep", "{}", r.c.capl);
    for &(i, lo, hi, left) in sweep { r.to(i, lo); r.to(i, hi); r.to(i, left); }
    r.c.capture();
    assert_eq!(r.key(), "steer", "{}", r.c.capl);
    r.ticks(40);
    assert!(!r.c.capl.starts_with("Waiting"), "{tag}: the steer step arms: {}", r.c.capl);
    let at = r.axes[steer.0];
    r.to(steer.0, steer.1);
    assert_eq!(r.key(), "wheel90", "{tag}: steer LEFT registered: {}", r.c.capl);
    assert_eq!(r.c.work.steer.axis, steer.0 as i64 + 1);
    r.to(steer.0, at);
    r.c.skip();
    for (key, (i, v)) in [("throttle", thr), ("brake", brk)] {
        assert_eq!(r.key(), key);
        r.ticks(40);
        assert!(!r.c.capl.starts_with("Waiting"), "{tag}: the {key} step arms: {}", r.c.capl);
        let back = r.axes[i];
        r.to(i, v);
        assert_ne!(r.key(), key, "{tag}: {key} registered: {}", r.c.capl);
        r.to(i, back);
    }
    assert_eq!(r.key(), "clutch");
    r.c.no_clutch();
    assert_eq!(r.key(), "up");
    r.ticks(2);
    r.press(1);
    r.press(2);
    while r.key() != "done" { r.c.skip(); }
    r.c.save();
    let m = JoyMap::load(&p.device_file(&r.name));
    r.ticks(5);
    let now = r.axes.clone();
    (p, m, now)
}

fn check_saved(tag: &str, p: &CalPaths, m: &JoyMap, class: DevClass, now: &[f64], steer: usize, thr: usize, brk: usize) {
    assert_eq!((m.steer.axis, m.throttle.axis, m.brake.axis, m.clutch.axis, m.clutch_btn, m.up_btn, m.dn_btn), (steer as i64 + 1, thr as i64 + 1, brk as i64 + 1, 0, 0, 1, 2), "{tag}: {m:?}");
    let mut a = now.to_vec();
    let (_, t, b, c, _, _) = m.apply(&a, &[]);
    assert!(t < 0.05 && b < 0.05 && c == 0.0, "{tag}: at rest: throttle {t} brake {b} clutch {c}");
    a[steer] = -1.0;
    assert!((1.0 - 2.0 * m.steer.norm(&a)) > 0.9, "{tag}: left steers left");
    let name = format!("Virtual {tag}");
    let (rm, src) = p.resolve_rest(&name, "", class, now);
    assert_eq!(&rm, m, "{tag}: {src}");
    let joy = Joy { present: true, name: name.clone(), class, axes: now.to_vec(), buttons: vec![0; 12] };
    assert_eq!(needs_calibration(&joy, &rm, &src), None, "{tag}: calibrated after a restart ({src})");
    let c = Calibrator::new(p.clone(), "", "2026-12-20");
    let mut c = c;
    c.frame(&joy);
    assert!(c.using.contains("calibration of"), "{tag}: {}", c.using);
    assert!(m.manual_ready(now.len()) && m.auto_clutch(now.len()), "{tag}: manual with the automatic clutch");
}

#[test]
fn an_extreme_3d_stick_calibrates_with_its_slider_left_anywhere() {
    for (tag, slider_rest) in [("stick-linux", 1.0), ("stick-windows", -1.0)] {
        let rest = [0.0, 0.0, 0.0, slider_rest];
        let sweep = [(0, -1.0, 1.0, 0.0), (1, -1.0, 1.0, 0.0), (2, -1.0, 1.0, 0.08), (3, -1.0, 1.0, -slider_rest)];
        let (p, m, now) = wizard(tag, DevClass::Stick, &rest, &sweep, (0, -0.6), (1, -1.0), (1, 1.0));
        assert_eq!(now[3], -slider_rest);
        check_saved(tag, &p, &m, DevClass::Stick, &now, 0, 1, 1);
        assert!(m.throttle.b < m.throttle.a && m.brake.b > m.brake.a, "{tag}: push is the accelerator, pull the brake: {m:?}");
    }
}

#[test]
fn a_gamepad_calibrates_with_its_triggers() {
    let rest = [0.0, 0.0, -1.0, 0.0, 0.0, -1.0];
    let sweep = [(0, -1.0, 1.0, 0.0), (1, -1.0, 1.0, 0.0), (2, -1.0, 1.0, -1.0), (3, -1.0, 1.0, 0.03), (4, -1.0, 1.0, -0.06), (5, -1.0, 1.0, -1.0)];
    let (p, m, now) = wizard("pad", DevClass::Pad, &rest, &sweep, (0, -0.7), (5, 1.0), (2, 1.0));
    check_saved("pad", &p, &m, DevClass::Pad, &now, 0, 5, 2);
}

#[test]
fn a_clutch_held_at_rest_is_named_and_no_clutch_clears_it() {
    let p = paths("noclutch");
    let name = "Virtual Extreme 3D";
    let rest = vec![0.0, 0.0, 0.0, 1.0];
    let slider = JoyMap { clutch: racer_launcher::calib::Ctrl::new(4, -1.0, 1.0), ..JoyMap::class_default(DevClass::Stick, 4).unwrap() };
    slider.save(&p.device_file(name), &[("device".into(), name.into())]).unwrap();
    let joy = Joy { present: true, name: name.into(), class: DevClass::Stick, axes: rest.clone(), buttons: vec![0; 12] };
    let (m, src) = p.resolve_rest(name, "", DevClass::Stick, &rest);
    let why = needs_calibration(&joy, &m, &src).expect("the clutch reads 100%");
    assert!(why.starts_with("its clutch reads 100% (axis 4)") && why.contains("No clutch"), "{why}");
    assert!(racer_launcher::calib::clutch_problem(&why));
    let mut c = Calibrator::new(p.clone(), "", "2026-12-20");
    c.frame(&joy);
    c.no_clutch();
    let (m, src) = p.resolve_rest(name, "", DevClass::Stick, &rest);
    assert_eq!((m.clutch.axis, m.steer.axis, m.up_btn), (0, 1, 1), "{src}");
    assert_eq!(needs_calibration(&joy, &m, &src), None, "{src}");
}

#[test]
fn assigned_controls_count_as_calibrated() {
    let p = paths("assigned");
    std::fs::create_dir_all(p.conf.parent().unwrap()).unwrap();
    assert!(!p.assigned_on("Virtual Extreme 3D"));
    std::fs::write(racer_launcher::controls::conf_path(p.conf.parent().unwrap()), "device 1 sdl:0 Virtual Extreme 3D\nbind steer 1 axis 0x00 full\nbind throttle 1 axis 0x01 neg\n").unwrap();
    assert!(p.assigned_on("Virtual Extreme 3D"));
    assert!(!p.assigned_on("Virtual Xbox 360 Controller"), "another controller is not");
}

#[cfg(windows)]
#[test]
fn windows_sdl_virtual_stick_through_the_wizard() {
    use iq_pad::sdl_win::{attach_virtual, set_virtual, Set, Virtual};
    if std::env::var_os("SGW_SDL_DLL").is_none() {
        eprintln!("SGW_SDL_DLL unset: skipped");
        return;
    }
    let h = iq_pad::sdl::hub().unwrap_or_else(|| panic!("no SDL hub: {:?}", iq_pad::sdl::failure()));
    let num = attach_virtual(&h, Virtual::Stick).expect("virtual stick");
    let name = h.device(num).unwrap().name;
    let raw = |v: f64| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
    let set_axes = |a: &[f64]| for (i, v) in a.iter().enumerate() { set_virtual(&h, num, Set::Axis(i as i32, raw(*v))); };
    let p = paths("windows-sdl");
    let mut reader = racer_launcher::evdev::Reader::new(std::path::Path::new("/dev/input"), &name);
    let mut c = Calibrator::new(p.clone(), "", "2026-12-20");
    let mut axes = vec![0.0, 0.0, 0.0, 1.0];
    set_axes(&axes);
    let mut feed = |c: &mut Calibrator, axes: &[f64], btn: Option<i32>, n: usize| {
        set_axes(axes);
        if let Some(b) = btn { set_virtual(&h, num, Set::Button(b, 1)); }
        for _ in 0..n { let j = reader.read(); c.frame(&j); }
        if let Some(b) = btn { set_virtual(&h, num, Set::Button(b, 0)); for _ in 0..2 { let j = reader.read(); c.frame(&j); } }
    };
    feed(&mut c, &axes, None, 5);
    assert!(c.joy.present && c.joy.name == name, "the reader opened the virtual stick: {:?}", c.joy);
    assert_eq!((c.joy.class, c.joy.axes.len()), (DevClass::Stick, 4), "{:?}", c.joy);
    assert!((c.joy.axes[3] - 1.0).abs() < 0.01, "the slider at rest: {:?}", c.joy.axes);
    assert!(c.start_wizard());
    feed(&mut c, &axes, None, 3);
    c.capture();
    for (i, lo, hi, left) in [(0, -1.0, 1.0, 0.0), (1, -1.0, 1.0, 0.0), (2, -1.0, 1.0, 0.08), (3, -1.0, 1.0, -1.0)] {
        for v in [lo, hi, left] { axes[i] = v; feed(&mut c, &axes, None, 2); }
    }
    c.capture();
    assert_eq!(STEPS[c.step], "steer", "{}", c.capl);
    feed(&mut c, &axes, None, 40);
    axes[0] = -0.6;
    feed(&mut c, &axes, None, 3);
    assert_eq!(STEPS[c.step], "wheel90", "steer LEFT registered: {}", c.capl);
    axes[0] = 0.0;
    feed(&mut c, &axes, None, 3);
    c.skip();
    for (key, v) in [("throttle", -1.0), ("brake", 1.0)] {
        feed(&mut c, &axes, None, 40);
        assert!(!c.capl.starts_with("Waiting"), "{key}: {}", c.capl);
        axes[1] = v;
        feed(&mut c, &axes, None, 3);
        assert_ne!(STEPS[c.step], key, "{key} registered: {}", c.capl);
        axes[1] = 0.0;
        feed(&mut c, &axes, None, 3);
    }
    c.no_clutch();
    feed(&mut c, &axes, None, 2);
    feed(&mut c, &axes, Some(0), 2);
    feed(&mut c, &axes, Some(1), 2);
    while STEPS[c.step] != "done" { c.skip(); }
    c.save();
    let m = JoyMap::load(&p.device_file(&name));
    assert_eq!((m.steer.axis, m.throttle.axis, m.brake.axis, m.clutch.axis, m.up_btn, m.dn_btn), (1, 2, 2, 0, 1, 2), "{m:?}");
    let mut r2 = racer_launcher::evdev::Reader::new(std::path::Path::new("/dev/input"), &racer_launcher::calib::load_meta(&p.conf).get("device").cloned().unwrap_or_default());
    let j = r2.read();
    let (rm, src) = p.resolve_rest(&j.name, "", j.class, &j.axes);
    assert_eq!(rm, m, "{src}");
    assert_eq!(needs_calibration(&j, &rm, &src), None, "calibrated after a restart ({src})");
    eprintln!("windows wizard: {name} as sdl:{num}: {src}; saved {m:?}");
}
