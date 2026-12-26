// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::dev::*;
use iq_pad::evdev::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Read;
use std::rc::Rc;
use std::time::Instant;

#[derive(Clone, Default)]
struct Wire(Rc<RefCell<VecDeque<u8>>>);
impl Wire {
    fn send(&self, evs: &[(u16, u16, i32)]) {
        for (t, c, v) in evs {
            self.0.borrow_mut().extend(event_bytes(*t, *c, *v));
        }
    }
}
impl Read for Wire {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let mut q = self.0.borrow_mut();
        if q.is_empty() {
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        let n = b.len().min(q.len());
        for x in b.iter_mut().take(n) {
            *x = q.pop_front().unwrap();
        }
        Ok(n)
    }
}

fn ax(code: u16, min: i32, max: i32) -> AbsAxis {
    AbsAxis { code, min, max, value: (min + max) / 2 }
}
fn stick_caps(name: &str) -> Caps {
    Caps { name: name.into(), abs: vec![ax(0, 0, 1023), ax(1, 0, 1023), ax(5, 0, 255), ax(16, -1, 1), ax(17, -1, 1)], keys: (0x120..0x12c).collect(), ff: false }
}
fn wheel_caps(name: &str) -> Caps {
    Caps { name: name.into(), abs: vec![ax(0, 0, 65535), ax(1, 0, 255), ax(2, 0, 255)], keys: (0x120..0x128).collect(), ff: true }
}
fn pads_of(devs: Vec<(&str, Caps, Wire)>) -> EvdevPads {
    EvdevPads::from_devices(devs.into_iter().map(|(i, c, w)| (i.to_string(), c, Box::new(w) as Box<dyn Read>)).collect())
}
fn names(ev: &[PadEvent]) -> Vec<(&str, &str, bool)> {
    ev.iter().filter(|e| e.stick().is_none()).map(|e| (e.pad.as_str(), e.name.as_str(), e.repeat)).collect()
}
fn stick_vectors(ev: &[PadEvent]) -> usize {
    ev.iter().filter(|e| e.stick().is_some()).count()
}

const ID: &str = "evdev:/dev/input/by-id/usb-Stick-event-joystick";

#[test]
fn ids_are_the_by_id_links_and_survive_a_changed_event_number() {
    let root = std::env::temp_dir().join(format!("iq_pad_evdev_ids_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (dev, by_id) = (root.join("input"), root.join("input/by-id"));
    std::fs::create_dir_all(&by_id).unwrap();
    for n in [3, 4] {
        std::fs::write(dev.join(format!("event{n}")), b"").unwrap();
    }
    std::os::unix::fs::symlink("../event3", by_id.join("usb-Stick-event-joystick")).unwrap();
    std::os::unix::fs::symlink("../event3", by_id.join("usb-Stick-event-if00")).unwrap();
    std::os::unix::fs::symlink("../js0", by_id.join("usb-Stick-joystick")).unwrap();
    let ids = by_id_ids(&by_id);
    assert_eq!(ids.len(), 1, "only event nodes");
    let want = format!("evdev:{}/usb-Stick-event-if00", by_id.display());
    assert_eq!(seat_id(&dev.join("event3"), &ids), want, "the link that sorts first");
    assert_eq!(seat_id(&dev.join("event4"), &ids), format!("evdev:{}", dev.join("event4").display()), "no link: the node");
    std::fs::remove_file(by_id.join("usb-Stick-event-joystick")).unwrap();
    std::fs::remove_file(by_id.join("usb-Stick-event-if00")).unwrap();
    std::os::unix::fs::symlink("../event4", by_id.join("usb-Stick-event-if00")).unwrap();
    assert_eq!(seat_id(&dev.join("event4"), &by_id_ids(&by_id)), want);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn buttons_are_named_by_joy_buttons() {
    let w = Wire::default();
    let mut p = pads_of(vec![(ID, stick_caps("The flight joystick"), w.clone())]);
    assert_eq!(p.pads(), vec![PadInfo { path: ID.into(), name: "The flight joystick".into() }]);
    let t = Instant::now();
    w.send(&[(EV_KEY, 288, 1), (EV_KEY, 289, 1), (EV_KEY, 289, 0), (EV_KEY, 299, 1), (EV_SYN, 0, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "a", false), (ID, "b", false), (ID, "rs", false)]);
    for (code, name) in JOY_BUTTONS {
        let w = Wire::default();
        let mut q = pads_of(vec![(ID, stick_caps("S"), w.clone())]);
        w.send(&[(EV_KEY, code, 1)]);
        assert_eq!(names(&q.poll(t)), vec![(ID, name, false)]);
    }
    let mut caps = stick_caps("S");
    caps.keys.push(0x2c0);
    let w = Wire::default();
    let mut q = pads_of(vec![(ID, caps, w.clone())]);
    w.send(&[(EV_KEY, 0x2c0, 1)]);
    assert_eq!(names(&q.poll(t)), vec![(ID, "button", false)]);
}

#[test]
fn a_stick_and_a_hat_give_directions_with_hysteresis_and_repeat() {
    let w = Wire::default();
    let mut p = pads_of(vec![(ID, stick_caps("S"), w.clone())]);
    let t = Instant::now();
    let at = |f: f32| 511 + (f * 511.5) as i32;
    w.send(&[(EV_ABS, 0, at(0.5))]);
    assert!(names(&p.poll(t)).is_empty());
    w.send(&[(EV_ABS, 0, at(0.6))]);
    let ev = p.poll(t);
    assert_eq!(names(&ev), vec![(ID, "right", false)]);
    assert!(ev[0].stick().is_some_and(|(x, _)| x > 0.55), "{ev:?}");
    w.send(&[(EV_ABS, 0, at(0.4))]);
    assert!(names(&p.poll(t)).is_empty());
    assert!(names(&p.poll(t + REPEAT_DELAY)).contains(&(ID, "right", true)), "still held: repeats");
    w.send(&[(EV_ABS, 0, at(0.3))]);
    p.poll(t + REPEAT_DELAY);
    assert!(names(&p.poll(t + REPEAT_DELAY * 4)).is_empty(), "released: no more repeats");
    w.send(&[(EV_ABS, 1, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "up", false)]);
    w.send(&[(EV_ABS, 1, 511), (EV_ABS, 16, -1), (EV_ABS, 17, 1)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "left", false), (ID, "down", false)]);
    w.send(&[(EV_ABS, 16, 0), (EV_ABS, 17, 0)]);
    p.poll(t);
    w.send(&[(EV_ABS, 5, 255)]);
    assert!(p.poll(t).is_empty(), "the twist is not a direction");
}

#[test]
fn a_wheel_steers_menus_but_its_pedal_axis_does_not_hold_down_and_a_gamepad_is_not_owned() {
    let w = Wire::default();
    let mut p = pads_of(vec![(ID, wheel_caps("The force-feedback wheel"), w.clone())]);
    let t = Instant::now();
    w.send(&[(EV_ABS, 1, 255), (EV_ABS, 2, 255)]);
    assert!(p.poll(t).is_empty(), "pedals at rest at the end of their travel");
    w.send(&[(EV_ABS, 0, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "left", false)]);
    let pad = Caps { name: "A gamepad".into(), abs: vec![ax(0, -32768, 32767), ax(1, -32768, 32767)], keys: (0x130..0x13c).collect(), ff: false };
    assert!(!evdev_owns(&pad));
    assert!(pads_of(vec![("evdev:/x", pad, Wire::default())]).pads().is_empty());
    assert!(evdev_owns(&stick_caps("S")) && evdev_owns(&wheel_caps("W")));
}

#[test]
fn an_unplugged_device_releases_what_it_held_and_goes() {
    struct Dies(Wire, Rc<RefCell<bool>>);
    impl Read for Dies {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            match self.0.read(b) {
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && *self.1.borrow() => Ok(0),
                r => r,
            }
        }
    }
    let (w, gone) = (Wire::default(), Rc::new(RefCell::new(false)));
    let mut p = EvdevPads::from_devices(vec![(ID.into(), stick_caps("S"), Box::new(Dies(w.clone(), gone.clone())) as Box<dyn Read>)]);
    let owned = p.owned();
    assert!(owned.borrow().contains("S"));
    let t = Instant::now();
    w.send(&[(EV_ABS, 0, 1023)]);
    let ev = p.poll(t);
    assert_eq!((names(&ev).len(), stick_vectors(&ev)), (1, 1));
    *gone.borrow_mut() = true;
    assert!(p.poll(t).is_empty());
    assert!(p.pads().is_empty());
    assert!(owned.borrow().is_empty());
    assert!(p.poll(t + REPEAT_DELAY * 3).is_empty(), "no repeat from a held direction of a gone device");
}

#[test]
fn no_double_events_when_gilrs_and_evdev_both_see_the_same_joystick() {
    let w = Wire::default();
    let evdev = pads_of(vec![(ID, stick_caps("The flight joystick"), w.clone())]);
    let gilrs = SharedPads::new();
    gilrs.plug("gilrs:0", "A gamepad");
    gilrs.plug("gilrs:1", "The flight joystick");
    let mut both = Sources(vec![Box::new(SkipOwned::new(Box::new(gilrs.clone()), evdev.owned())), Box::new(evdev)]);
    assert_eq!(both.pads().iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), vec!["gilrs:0", ID]);
    let t = Instant::now();
    w.send(&[(EV_KEY, 288, 1)]);
    gilrs.press("gilrs:1", "a");
    gilrs.press("gilrs:0", "a");
    assert_eq!(names(&both.poll(t)), vec![("gilrs:0", "a", false), (ID, "a", false)], "one 'a' from the joystick, one from the gamepad");
    w.send(&[(EV_ABS, 0, 1023)]);
    gilrs.hold("gilrs:1", "right", t);
    assert_eq!(names(&both.poll(t)), vec![(ID, "right", false)]);
    assert_eq!(names(&both.poll(t + REPEAT_DELAY)), vec![(ID, "right", true)]);
    let alone = SharedPads::new();
    alone.plug("gilrs:1", "The flight joystick");
    let mut s = SkipOwned::new(Box::new(alone.clone()), OwnedNames::default());
    alone.press("gilrs:1", "a");
    assert_eq!(names(&s.poll(t)), vec![("gilrs:1", "a", false)]);
}

fn with_snapshot(w: &Wire, snap: Rc<RefCell<Snapshot>>) -> EvdevPads {
    let f: SnapshotFn = Box::new(move || Some(snap.borrow().clone()));
    EvdevPads::from_devices_with(vec![(ID.to_string(), stick_caps("S"), Box::new(w.clone()) as Box<dyn Read>, Some(f))])
}

#[test]
fn a_direction_released_inside_a_dropped_stretch_is_released_after_the_re_read() {
    let w = Wire::default();
    let now = Rc::new(RefCell::new(Snapshot::default()));
    let mut p = with_snapshot(&w, now.clone());
    let t = Instant::now();
    w.send(&[(EV_ABS, 0, 1023), (EV_KEY, 288, 1), (EV_SYN, 0, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "right", false), (ID, "a", false)]);
    assert!(names(&p.poll(t + REPEAT_DELAY)).contains(&(ID, "right", true)), "held: repeats");
    *now.borrow_mut() = Snapshot { pressed: vec![], abs: vec![(0, 511), (1, 511), (5, 127), (16, 0), (17, 0)] };
    w.send(&[(EV_ABS, 0, 900), (EV_SYN, SYN_DROPPED, 0), (EV_ABS, 0, 1000), (EV_SYN, 0, 0), (EV_ABS, 5, 127), (EV_SYN, 0, 0)]);
    p.poll(t + REPEAT_DELAY * 2);
    assert!(p.poll(t + REPEAT_DELAY * 6).is_empty(), "nothing stays held: no repeat of right");
    w.send(&[(EV_KEY, 288, 1), (EV_SYN, 0, 0)]);
    assert_eq!(names(&p.poll(t + REPEAT_DELAY * 7)), vec![(ID, "a", false)]);
}

#[test]
fn a_direction_still_held_after_the_drop_stays_held_without_a_second_press() {
    let w = Wire::default();
    let now = Rc::new(RefCell::new(Snapshot::default()));
    let mut p = with_snapshot(&w, now.clone());
    let t = Instant::now();
    w.send(&[(EV_ABS, 0, 1023), (EV_SYN, 0, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "right", false)]);
    *now.borrow_mut() = Snapshot { pressed: vec![0x121], abs: vec![(0, 1023), (1, 511)] };
    w.send(&[(EV_SYN, SYN_DROPPED, 0), (EV_SYN, 0, 0)]);
    assert_eq!(names(&p.poll(t)), vec![(ID, "b", false)], "a button pressed in the lost stretch is found; right is not pressed twice");
}
