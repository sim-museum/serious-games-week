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

