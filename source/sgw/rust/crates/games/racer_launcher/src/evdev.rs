// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::calib::Joy;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

pub use iq_pad::evdev::{
    by_id_ids, event_bytes, nodes, scale, seat_id, AbsAxis, Caps, DevClass, EvState, ABS_HAT0X, ABS_HAT3Y, ABS_WHEEL, BTN_GAMEPAD,
    BTN_JOYSTICK, BTN_MISC, BTN_MOUSE, BTN_TOOL_PEN, BTN_TOUCH, BTN_WHEEL, BY_ID_DIR, EVENT_BYTES, EV_ABS, EV_FF, EV_KEY, EV_SYN, KEY_CNT,
};

pub type Reopen = Box<dyn Fn(&Path) -> Option<iq_pad::evdev::Evdev>>;

pub struct Evdev(iq_pad::evdev::Evdev, Option<Reopen>);

pub const SYN_DROPPED: u16 = 3;

impl Deref for Evdev {
    type Target = iq_pad::evdev::Evdev;
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl DerefMut for Evdev {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl Evdev {
    pub fn open(path: &Path) -> Option<Evdev> { iq_pad::evdev::Evdev::open(path).map(|d| Evdev(d, None)) }
    pub fn from_inner(d: iq_pad::evdev::Evdev, reopen: Option<Reopen>) -> Evdev { Evdev(d, reopen) }
    pub fn poll(&mut self) -> Joy {
        let ev = self.0.drain();
        if ev.iter().any(|&(t, c, _)| t == EV_SYN && c == SYN_DROPPED) {
            let path = self.0.path.clone();
            let fresh = match &self.1 { Some(f) => f(&path), None => iq_pad::evdev::Evdev::open(&path) };
            if let Some(mut d) = fresh.filter(|d| d.caps.axes().len() == self.0.state.axes.len()) {
                d.drain();
                self.0 = d;
            }
        }
        self.joy()
    }
    pub fn joy(&self) -> Joy { Joy { present: true, name: self.caps.name.clone(), class: self.class, axes: self.state.axes.clone(), buttons: self.state.buttons.clone() } }
    pub fn id(&self) -> String { seat_id(&self.path, &by_id_ids(Path::new(BY_ID_DIR))) }
}

pub fn scan(dir: &Path) -> Vec<Evdev> { iq_pad::evdev::scan(dir).into_iter().map(|d| Evdev(d, None)).collect() }

pub fn rank(d: &Evdev) -> Option<u8> {
    let desc = iq_pad::kind::desc_of_node(Path::new("/sys"), &d.path).filter(|x| x.name == d.caps.name).unwrap_or_else(|| d.caps.desc());
    rank_of(d.class, &desc)
}
pub fn rank_of(class: DevClass, desc: &iq_pad::kind::DeviceDesc) -> Option<u8> {
    match class {
        DevClass::Pad => Some(2),
        DevClass::Wheel | DevClass::Stick if iq_pad::kind::aux_only(desc) => None,
        DevClass::Wheel => Some(0),
        DevClass::Stick => Some(1),
        DevClass::Unknown => None,
    }
}

pub fn pick(mut devs: Vec<Evdev>, preferred: &str) -> Option<Evdev> {
    let ranks: Vec<Option<u8>> = devs.iter().map(rank).collect();
    let i = (!preferred.is_empty()).then(|| devs.iter().position(|d| d.caps.name == preferred)).flatten()
        .or_else(|| (0..devs.len()).filter(|i| ranks[*i].is_some()).min_by_key(|i| ranks[*i]))?;
    Some(devs.swap_remove(i))
}

pub struct Reader {
    dir: PathBuf,
    pub preferred: String,
    dev: Option<Evdev>,
    last_scan: Option<std::time::Instant>,
    settled: bool,
}
impl Reader {
    pub fn new(dir: &Path, preferred: &str) -> Reader { Reader { dir: dir.to_path_buf(), preferred: preferred.into(), dev: None, last_scan: None, settled: false } }
    pub fn read(&mut self) -> Joy {
        if self.dev.as_ref().is_some_and(|d| d.dead) { self.dev = None; }
        if self.dev.is_none() { self.settled = false; }
        let wait = std::time::Duration::from_secs(if self.dev.is_none() { 1 } else { 2 });
        if !self.settled && self.last_scan.is_none_or(|t| t.elapsed() >= wait) {
            self.last_scan = Some(std::time::Instant::now());
            let now = self.dev.as_ref().map(|d| d.path.clone());
            let found = pick(scan(&self.dir), &self.preferred);
            if found.as_ref().map(|d| d.path.clone()) != now || self.dev.is_none() { self.dev = found; }
            self.settled = self.dev.as_ref().is_some_and(|d| d.caps.name == self.preferred || rank(d).is_some_and(|r| r <= 1));
        }
        match self.dev.as_mut() { Some(d) => d.poll(), None => Joy::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_directory_no_controller() {
        assert!(!Reader::new(Path::new("/nonexistent-dir-for-the-test"), "").read().present);
    }
    #[test]
    fn a_synthetic_stream_reads_through_the_shared_reader_as_the_calibration_expects() {
        use std::io::{Cursor, Read};
        struct Once(Cursor<Vec<u8>>);
        impl Read for Once {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                match self.0.read(b)? { 0 => Err(std::io::ErrorKind::WouldBlock.into()), n => Ok(n) }
            }
        }
        let ax = |code, min, max| AbsAxis { code, min, max, value: (min + max) / 2 };
        let caps = Caps { name: "A stick".into(), abs: vec![ax(0, 0, 1023), ax(1, 0, 1023), ax(16, -1, 1)], keys: (0x120..0x124).collect(), ff: false };
        let mut bytes = vec![];
        for e in [event_bytes(EV_ABS, 0, 0), event_bytes(EV_ABS, 16, 1), event_bytes(EV_KEY, 0x121, 1)] { bytes.extend_from_slice(&e); }
        let inner = iq_pad::evdev::Evdev::from_reader(Path::new("/dev/input/event9"), caps, Box::new(Once(Cursor::new(bytes)))).unwrap();
        let mut d = Evdev(inner, None);
        let j = d.poll();
        assert_eq!(j.axes.len(), 2, "hats are not axes");
        assert_eq!(j.axes[0], -1.0);
        assert!(j.axes[1].abs() < 0.01);
        assert_eq!(j.buttons, vec![0, 1, 0, 0]);
        assert!(!d.dead);
    }

    #[derive(Clone, Default)]
    struct Pipe(std::rc::Rc<std::cell::RefCell<std::collections::VecDeque<u8>>>);
    impl std::io::Read for Pipe {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            let mut q = self.0.borrow_mut();
            if q.is_empty() { return Err(std::io::ErrorKind::WouldBlock.into()); }
            let n = b.len().min(q.len());
            for (i, x) in q.drain(..n).enumerate() { b[i] = x; }
            Ok(n)
        }
    }
    fn pedals(brake_now: i32) -> Caps {
        let ax = |code, value| AbsAxis { code, min: 0, max: 1023, value };
        Caps { name: "Test force-feedback wheel".into(), abs: vec![ax(0, 512), ax(1, 1023), ax(2, 1023), ax(5, brake_now)], keys: (0x120..0x12d).collect(), ff: true }
    }
    fn push(p: &Pipe, evs: &[(u16, u16, i32)]) {
        for &(t, c, v) in evs { p.0.borrow_mut().extend(event_bytes(t, c, v)); }
    }

    #[test]
    fn a_fast_release_in_one_poll_ends_at_the_rest_value() {
        let p = Pipe::default();
        let mut d = Evdev(iq_pad::evdev::Evdev::from_reader(Path::new("/dev/input/event9"), pedals(1023), Box::new(p.clone())).unwrap(), None);
        push(&p, &[(EV_ABS, 5, 0), (EV_SYN, 0, 0)]);
        assert_eq!(d.poll().axes[3], -1.0);
        for k in 0..600 { push(&p, &[(EV_ABS, 0, 512 + (k % 3) as i32), (EV_ABS, 5, k * 1023 / 599), (EV_SYN, 0, 0)]); }
        let j = d.poll();
        assert_eq!(j.axes[3], 1.0, "the brake reads its rest value");
        assert!(p.0.borrow().is_empty());
    }

    #[test]
    fn after_dropped_events_the_device_is_read_again() {
        let p = Pipe::default();
        let now = std::rc::Rc::new(std::cell::Cell::new(1023));
        let n2 = now.clone();
        let reopen: Reopen = Box::new(move |path| iq_pad::evdev::Evdev::from_reader(path, pedals(n2.get()), Box::new(Pipe::default())));
        let mut d = Evdev(iq_pad::evdev::Evdev::from_reader(Path::new("/dev/input/event9"), pedals(1023), Box::new(p.clone())).unwrap(), Some(reopen));
        push(&p, &[(EV_ABS, 5, 0), (EV_SYN, 0, 0)]);
        assert_eq!(d.poll().axes[3], -1.0);
        push(&p, &[(EV_ABS, 5, 200), (EV_SYN, 0, 0), (EV_ABS, 5, 380), (EV_SYN, SYN_DROPPED, 0), (EV_ABS, 0, 513), (EV_SYN, 0, 0)]);
        let j = d.poll();
        assert_eq!(j.axes[3], 1.0, "read again after the drop: the brake at rest, not {}", j.axes[3]);
        now.set(0);
        push(&p, &[(EV_ABS, 0, 512), (EV_SYN, 0, 0)]);
        assert_eq!(d.poll().axes[3], 1.0);
    }
}
