// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{CalPaths, Calibrator, Joy, JoyMap};
use racer_launcher::evdev::{self, event_bytes, AbsAxis, Caps, DevClass, EvState, EV_ABS, EV_KEY};

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("joy_input_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn paths(d: &std::path::Path) -> CalPaths { CalPaths { conf: d.join("joystick.conf"), profile_dir: d.join("joystick_profiles"), builtin_dir: d.join("controller_profiles") } }

fn stick_caps() -> Caps {
    let ax = |code, min, max| AbsAxis { code, min, max, value: (min + max) / 2 };
    Caps { name: "Test stick".into(), abs: vec![ax(0, 0, 1023), ax(1, 0, 1023), ax(5, 0, 255), ax(6, 0, 255), ax(16, -1, 1), ax(17, -1, 1)], keys: (0x120..0x12c).collect(), ff: false }
}
fn wheel_caps() -> Caps {
    let ax = |code, min, max| AbsAxis { code, min, max, value: if code == 0 { (min + max) / 2 } else { max } };
    Caps { name: "Test wheel".into(), abs: vec![ax(0, 0, 65535), ax(1, 0, 65535), ax(2, 0, 65535), ax(5, 0, 65535), ax(16, -1, 1), ax(17, -1, 1)], keys: (0x120..0x130).collect(), ff: true }
}
fn joy_of(caps: &Caps, st: &EvState) -> Joy { Joy { present: true, name: caps.name.clone(), class: caps.class().unwrap(), axes: st.axes.clone(), buttons: st.buttons.clone() } }

#[test]
fn the_wizard_starts_once_the_readings_arrive_and_not_before() {
    let d = scratch("wizard");
    let mut c = Calibrator::new(paths(&d), "", "2026-12-02");
    c.frame(&Joy::default());
    assert!(!c.start_wizard(), "no controller read: the wizard cannot start (what the launcher showed with no reader running)");
    for caps in [stick_caps(), wheel_caps()] {
        let mut st = EvState::new(&caps);
        let mut c = Calibrator::new(paths(&d), "", "2026-12-02");
        c.frame(&joy_of(&caps, &st));
        assert!(c.start_wizard(), "{}: autodetect finds the controller from its event stream", caps.name);
        let mut bytes = vec![];
        for v in [0, 300, 1023, 300, 0] { bytes.extend_from_slice(&event_bytes(EV_ABS, 0, v.min(caps.axes()[0].max))); }
        st.feed(&bytes);
        c.frame(&joy_of(&caps, &st));
        assert_eq!(c.joy.axes.len(), caps.axes().len());
    }
}

#[test]
fn an_uncalibrated_stick_and_wheel_get_their_own_built_in_shift_buttons() {
    let d = scratch("defaults");
    let p = paths(&d);
    let sc = stick_caps();
    let mut st = EvState::new(&sc);
    let (m, src) = p.resolve_class(&sc.name, "", sc.class().unwrap(), st.axes.len());
    assert!(src.contains("flight stick"), "{src}");
    assert_eq!((m.clutch.axis, m.clutch_btn), (0, 0));
    st.feed(&event_bytes(EV_KEY, 0x120, 1));
    let (_, _, _, _, up, dn) = m.apply(&st.axes, &st.buttons);
    assert!(up && !dn, "the trigger shifts up");
    st.feed(&event_bytes(EV_KEY, 0x120, 0));
    st.feed(&event_bytes(EV_KEY, 0x121, 1));
    let (_, _, _, _, up, dn) = m.apply(&st.axes, &st.buttons);
    assert!(!up && dn, "the thumb button shifts down");
    let wc = wheel_caps();
    let mut st = EvState::new(&wc);
    let (m, src) = p.resolve_class(&wc.name, "", wc.class().unwrap(), st.axes.len());
    assert!(src.contains("wheel"), "{src}");
    let (s0, thr, brk, clu, up, dn) = m.apply(&st.axes, &st.buttons);
    assert!(thr == 0.0 && brk == 0.0 && clu == 0.0 && !up && !dn, "pedals released at rest: {thr} {brk} {clu}");
    assert!(s0.abs() < 0.01, "wheel centred: {s0}");
    st.feed(&event_bytes(EV_KEY, 0x121, 1));
    let (_, _, _, _, up, dn) = m.apply(&st.axes, &st.buttons);
    assert!(up && !dn, "button 2 (right paddle) is gear up");
    st.feed(&event_bytes(EV_KEY, 0x121, 0));
    st.feed(&event_bytes(EV_KEY, 0x120, 1));
    let (_, _, _, _, up, dn) = m.apply(&st.axes, &st.buttons);
    assert!(!up && dn, "button 1 (left paddle) is gear down");
    st.feed(&event_bytes(EV_ABS, 1, 0));
    assert!(m.apply(&st.axes, &st.buttons).1 > 0.99);
    assert_eq!(JoyMap::class_default(DevClass::Unknown, 4), None);
}

#[test]
fn the_real_controllers_enumerate_when_present() {
    let devs = evdev::scan(std::path::Path::new("/dev/input"));
    for d in &devs {
        assert!(d.class != DevClass::Unknown);
        assert!(!d.state.axes.is_empty() && !d.state.buttons.is_empty(), "{}: {} axes {} buttons", d.path.display(), d.state.axes.len(), d.state.buttons.len());
        assert!(d.state.axes.iter().all(|a| (-1.0..=1.0).contains(a)));
    }
    eprintln!("{} real controller(s) enumerated", devs.len());
}
