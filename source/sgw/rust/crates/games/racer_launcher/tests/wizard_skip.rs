// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{CalPaths, Calibrator, Joy, JoyMap, STEPS};

fn cal() -> Calibrator {
    let dir = std::env::temp_dir().join(format!("racer-wizard-skip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Calibrator::new(CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("joystick_profiles"), builtin_dir: dir.join("controller_profiles") }, "", "2026-12-14")
}

fn joy(buttons: &[usize]) -> Joy {
    let mut b = vec![0; 12];
    for i in buttons {
        b[*i] = 1;
    }
    Joy { present: true, name: "Test stick".into(), class: iq_pad::evdev::DevClass::Stick, axes: vec![0.0; 4], buttons: b }
}

fn key(c: &Calibrator) -> &'static str {
    STEPS[c.step]
}

#[test]
fn every_step_can_be_skipped_and_gone_back_to_and_the_end_lists_what_was_skipped() {
    let mut c = cal();
    c.frame(&joy(&[]));
    let before: JoyMap = c.work.clone();
    assert!(c.start_wizard());
    assert_eq!(key(&c), "rest");
    c.skip_this();
    assert_eq!(key(&c), "sweep");
    c.back();
    assert_eq!(key(&c), "rest", "Back: the step before");
    c.skip_this();
    c.skip_this();
    assert_eq!(key(&c), "steer");
    c.frame(&joy(&[]));
    c.frame(&joy(&[4]));
    assert_eq!(key(&c), "wheel90", "a button at the steering step skips it");
    c.skip_this();
    assert_eq!(key(&c), "throttle");
    c.frame(&joy(&[4]));
    assert_eq!(key(&c), "throttle", "a button already held when the step began is no Skip");
    c.frame(&joy(&[]));
    c.frame(&joy(&[0]));
    assert_eq!(key(&c), "brake");
    c.skip_this();
    assert_eq!(key(&c), "clutch");
    c.skip_this();
    assert_eq!(key(&c), "up", "the clutch skipped (its button too)");
    c.frame(&joy(&[]));
    c.frame(&joy(&[2]));
    assert_eq!(key(&c), "dn");
    assert_eq!(c.work.up_btn, 3);
    c.frame(&joy(&[]));
    c.frame(&joy(&[2]));
    assert_eq!(key(&c), "fs", "shift up's button pressed for shift down: skipped");
    assert_eq!(c.work.dn_btn, before.dn_btn, "shift down kept as it was");
    c.back();
    assert_eq!(key(&c), "dn");
    while c.reading() {
        c.skip_this();
    }
    assert_eq!(key(&c), "done");
    let m = &c.work;
    assert_eq!((m.steer, m.throttle, m.brake, m.clutch, m.clutch_btn, m.dn_btn, m.pause_btn), (before.steer, before.throttle, before.brake, before.clutch, before.clutch_btn, before.dn_btn, before.pause_btn));
    assert_eq!(m.up_btn, 3, "what was set stays set");
    for n in ["steering", "wheel range", "accelerator", "brake", "clutch", "shift down", "pause button"] {
        assert!(c.skipped.contains(&n), "{n} in the skipped list {:?}", c.skipped);
    }
    assert!(!c.skipped.contains(&"shift up"));
    assert!(c.capl.contains("Skipped (kept as they were): ") && c.capl.contains("shift down"), "the summary: {}", c.capl);
}

#[test]
fn skipping_needs_no_device() {
    let mut c = cal();
    c.frame(&joy(&[]));
    assert!(c.start_wizard());
    c.frame(&Joy::default());
    for _ in 0..STEPS.len() {
        c.skip_this();
    }
    assert_eq!(key(&c), "done");
}
