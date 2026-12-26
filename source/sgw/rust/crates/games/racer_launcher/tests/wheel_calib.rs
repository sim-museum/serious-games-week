// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Read;
use std::path::Path;
use std::rc::Rc;

use iq_pad::evdev::{event_bytes, AbsAxis, Caps, Evdev, EV_ABS, EV_KEY, EV_SYN};
use racer_launcher::calib::{CalPaths, Calibrator, Joy, JoyMap, STEPS};
use racer_launcher::ui::joy_tick;

const MAX: i32 = 65535;
const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;
const ABS_Z: u16 = 2;
const ABS_RZ: u16 = 5;

#[derive(Clone, Default)]
struct Pipe(Rc<RefCell<VecDeque<u8>>>);
impl Read for Pipe {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let mut q = self.0.borrow_mut();
        if q.is_empty() {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        let n = b.len().min(q.len());
        for (i, x) in q.drain(..n).enumerate() {
            b[i] = x;
        }
        Ok(n)
    }
}

struct Wheel {
    pipe: Pipe,
    dev: Evdev,
    rest: i32,
    floor: i32,
}

impl Wheel {
    fn new(rest: i32) -> Wheel {
        let ax = |code, value| AbsAxis { code, min: 0, max: MAX, value };
        let caps = Caps {
            name: "Test force-feedback wheel".into(),
            abs: vec![ax(ABS_X, MAX / 2), ax(ABS_Y, rest), ax(ABS_Z, rest), ax(ABS_RZ, rest), AbsAxis { code: 0x10, min: -1, max: 1, value: 0 }],
            keys: (0x120..0x12d).collect(),
            ff: true,
        };
        let pipe = Pipe::default();
        let dev = Evdev::from_reader(Path::new("/dev/input/event7"), caps, Box::new(pipe.clone())).unwrap();
        assert_eq!(dev.class, iq_pad::evdev::DevClass::Wheel);
        Wheel { pipe, dev, rest, floor: MAX - rest }
    }
    fn send(&self, ty: u16, code: u16, v: i32) {
        self.pipe.0.borrow_mut().extend(event_bytes(ty, code, v));
        self.pipe.0.borrow_mut().extend(event_bytes(EV_SYN, 0, 0));
    }
    fn read(&mut self) -> Joy {
        self.dev.drain();
        Joy { present: true, name: self.dev.caps.name.clone(), class: self.dev.class, axes: self.dev.state.axes.clone(), buttons: self.dev.state.buttons.clone() }
    }
}

struct Rig {
    w: Wheel,
    c: Calibrator,
    every_round: bool,
    last: Option<Joy>,
}

impl Rig {
    fn ticks(&mut self, n: usize) {
        for _ in 0..n {
            let j = self.w.read();
            if self.every_round {
                joy_tick(&mut self.c, &j);
            } else if self.last.as_ref() != Some(&j) {
                self.c.frame(&j);
            }
            self.last = Some(j);
        }
    }
    fn sweep(&mut self, code: u16, from: i32, to: i32) {
        for k in 1..=6 {
            self.w.send(EV_ABS, code, from + (to - from) * k / 6);
            self.ticks(1);
        }
    }
    fn button(&mut self, code: u16) {
        self.w.send(EV_KEY, code, 1);
        self.ticks(2);
        self.w.send(EV_KEY, code, 0);
        self.ticks(2);
    }
    fn key(&self) -> &'static str {
        STEPS[self.c.step]
    }
    fn pedal(&mut self, code: u16, quiet: usize) {
        let (r, f) = (self.w.rest, self.w.floor);
        self.sweep(code, r, f);
        self.sweep(code, f, r);
        self.ticks(quiet);
    }
}

fn rig(rest: i32, every_round: bool, dir: &Path) -> Rig {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let paths = CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("jp"), builtin_dir: dir.join("cp") };
    let mut r = Rig { w: Wheel::new(rest), c: Calibrator::new(paths, "", "2026-12-04"), every_round, last: None };
    r.ticks(3);
    assert!(r.c.start_wizard(), "the wheel is present");
    r
}

fn up_to_brake(r: &mut Rig) {
    let (rest, floor) = (r.w.rest, r.w.floor);
    r.ticks(5);
    r.c.capture();
    assert_eq!(r.key(), "sweep");
    r.sweep(ABS_X, MAX / 2, 0);
    r.sweep(ABS_X, 0, MAX);
    r.sweep(ABS_X, MAX, MAX / 2);
    for code in [ABS_Y, ABS_Z, ABS_RZ] {
        r.sweep(code, rest, floor);
        r.sweep(code, floor, rest);
    }
    r.ticks(5);
    r.c.capture();
    assert_eq!(r.key(), "steer", "{}", r.c.capl);
    r.ticks(30);
    assert!(r.c.capl.starts_with("Ready"), "steer armed: {}", r.c.capl);
    r.sweep(ABS_X, MAX / 2, MAX / 4);
    assert_eq!(r.key(), "wheel90", "{}", r.c.capl);
    assert_eq!(r.c.work.steer.axis, 1);
    r.sweep(ABS_X, MAX / 4, MAX / 2);
    r.c.skip();
    assert_eq!(r.key(), "throttle");
    r.ticks(30);
    assert!(r.c.capl.starts_with("Ready"), "throttle armed: {}", r.c.capl);
    r.sweep(ABS_Y, rest, floor);
    assert_eq!(r.key(), "brake", "{}", r.c.capl);
    assert_eq!(r.c.work.throttle.axis, 2);
    r.sweep(ABS_Y, floor, rest);
}

fn whole_wizard(rest: i32, tag: &str) {
    let dir = std::env::temp_dir().join(format!("racer_wheel_calib_{tag}_{}", std::process::id()));
    let mut r = rig(rest, true, &dir);
    up_to_brake(&mut r);
    r.pedal(ABS_RZ, 0);
    r.ticks(30);
    assert!(r.c.capl.starts_with("Ready"), "brake armed once the wheel is quiet: {}", r.c.capl);
    r.sweep(ABS_RZ, rest, r.w.floor);
    assert_eq!(r.key(), "clutch", "{}", r.c.capl);
    assert_eq!(r.c.work.brake.axis, 4);
    r.sweep(ABS_RZ, r.w.floor, rest);
    r.ticks(30);
    assert!(r.c.capl.starts_with("Ready"), "clutch armed: {}", r.c.capl);
    r.sweep(ABS_Z, rest, r.w.floor);
    assert_eq!(r.key(), "up", "{}", r.c.capl);
    assert_eq!(r.c.work.clutch.axis, 3);
    r.sweep(ABS_Z, r.w.floor, rest);
    r.ticks(5);
    r.button(0x121);
    assert_eq!(r.key(), "dn", "{}", r.c.capl);
    r.button(0x120);
    assert_eq!(r.key(), "fs", "{}", r.c.capl);
    assert_eq!((r.c.work.up_btn, r.c.work.dn_btn), (2, 1));
    for _ in 0..8 {
        r.c.skip();
    }
    assert_eq!(r.key(), "done");
    r.c.save();
    let m = JoyMap::load(&dir.join("joystick.conf"));
    assert_eq!((m.steer.axis, m.throttle.axis, m.clutch.axis, m.brake.axis), (1, 2, 3, 4));
    let s = iq_pad::evdev::scale;
    let at = |thr: i32, clu: i32, brk: i32| m.apply(&[0.0, s(thr, 0, MAX), s(clu, 0, MAX), s(brk, 0, MAX)], &[0; 13]);
    let fl = r.w.floor;
    let released = at(rest, rest, rest);
    assert_eq!((released.1, released.2, released.3), (0.0, 0.0, 0.0), "released pedals read 0 ({tag})");
    let pressed = at(fl, fl, fl);
    assert_eq!((pressed.1, pressed.2, pressed.3), (1.0, 1.0, 1.0), "pressed pedals read 1 ({tag})");
    let half = at(MAX / 2, MAX / 2, MAX / 2);
    assert!((half.2 - 0.5).abs() < 0.05, "half the brake reads about 0.5: {} ({tag})", half.2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pedals_resting_at_the_top_of_their_range_calibrate() {
    whole_wizard(MAX, "top");
}

#[test]
fn pedals_resting_at_the_bottom_of_their_range_still_calibrate() {
    whole_wizard(0, "bottom");
}

#[test]
fn fed_only_on_change_the_brake_step_never_arms() {
    let dir = std::env::temp_dir().join(format!("racer_wheel_calib_old_{}", std::process::id()));
    let mut r = rig(MAX, true, &dir);
    up_to_brake(&mut r);
    r.every_round = false;
    r.pedal(ABS_RZ, 60);
    assert_eq!(r.key(), "brake");
    assert!(!r.c.capl.starts_with("Ready"), "{}", r.c.capl);
    assert!(r.c.capl.contains("come back to rest"), "the message the PO saw stays: {}", r.c.capl);
    r.every_round = true;
    r.ticks(25);
    assert!(r.c.capl.starts_with("Ready"), "{}", r.c.capl);
    let _ = std::fs::remove_dir_all(&dir);
}
