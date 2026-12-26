// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::evdev::{AbsAxis, Caps, DevClass, ABS_HAT0X, EV_ABS, EV_KEY, EV_SYN};
use crate::kind::{DeviceDesc, DeviceKind};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

pub const GUIDE_USED: bool = false;

pub const TYPE_UNKNOWN: i32 = 0;
pub const TYPE_GAMECONTROLLER: i32 = 1;
pub const TYPE_WHEEL: i32 = 2;
pub const TYPE_ARCADE_STICK: i32 = 3;
pub const TYPE_FLIGHT_STICK: i32 = 4;
pub const TYPE_DANCE_PAD: i32 = 5;
pub const TYPE_GUITAR: i32 = 6;
pub const TYPE_DRUM_KIT: i32 = 7;
pub const TYPE_ARCADE_PAD: i32 = 8;
pub const TYPE_THROTTLE: i32 = 9;

pub fn type_word(t: i32) -> &'static str {
    match t {
        TYPE_GAMECONTROLLER => "gamecontroller",
        TYPE_WHEEL => "wheel",
        TYPE_ARCADE_STICK => "arcade stick",
        TYPE_FLIGHT_STICK => "flight stick",
        TYPE_DANCE_PAD => "dance pad",
        TYPE_GUITAR => "guitar",
        TYPE_DRUM_KIT => "drum kit",
        TYPE_ARCADE_PAD => "arcade pad",
        TYPE_THROTTLE => "throttle",
        _ => "unknown",
    }
}

pub const PAD_KEYS: [(i32, u16, &str); 10] = [
    (0, 0x130, "a"), (1, 0x131, "b"), (2, 0x133, "x"), (3, 0x134, "y"), (9, 0x136, "lb"), (10, 0x137, "rb"),
    (4, 0x13a, "back"), (6, 0x13b, "start"), (7, 0x13d, "ls"), (8, 0x13e, "rs"),
];
pub const SDL_GUIDE: i32 = 5;
pub const BTN_MODE: u16 = 0x13c;
pub const SDL_DPAD: [i32; 4] = [11, 12, 13, 14];
pub const PAD_AXES: [(i32, u16); 6] = [(0, 0x00), (1, 0x01), (2, 0x03), (3, 0x04), (4, 0x02), (5, 0x05)];

pub fn pad_key_name(code: u16) -> Option<&'static str> {
    PAD_KEYS.iter().find(|(_, c, _)| *c == code).map(|(_, _, n)| *n)
}

pub fn joy_axis_code(i: usize) -> Option<u16> {
    const CODES: [u16; 22] = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x20, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f];
    CODES.get(i).copied()
}

pub fn joy_button_code(i: usize) -> Option<u16> {
    if i < 16 {
        Some(0x120 + i as u16)
    } else if i < 56 {
        Some(0x2c0 + (i - 16) as u16)
    } else {
        None
    }
}

pub const AXIS_MIN: i32 = -32768;
pub const AXIS_MAX: i32 = 32767;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdlDevice {
    pub num: usize,
    pub name: String,
    pub vendor: u16,
    pub product: u16,
    pub guid: String,
    pub path: String,
    pub sdl_type: i32,
    pub controller: bool,
    pub mapping: String,
    pub naxes: usize,
    pub nbuttons: usize,
    pub nhats: usize,
    pub virtual_: bool,
}

impl SdlDevice {
    pub fn id(&self) -> String {
        format!("sdl:{}", self.num)
    }
    fn sdl_says_not_a_pad(&self) -> bool {
        matches!(self.sdl_type, TYPE_WHEEL | TYPE_FLIGHT_STICK | TYPE_THROTTLE | TYPE_ARCADE_STICK)
    }
    fn joy_desc(&self) -> DeviceDesc {
        let caps = self.joy_caps();
        let mut axes: Vec<u16> = caps.abs.iter().map(|a| a.code).collect();
        match self.sdl_type {
            TYPE_WHEEL => axes.push(crate::kind::ABS_WHEEL),
            TYPE_FLIGHT_STICK | TYPE_THROTTLE => axes.push(crate::kind::ABS_THROTTLE),
            _ => {}
        }
        DeviceDesc { name: self.name.clone(), vendor: nz(self.vendor), product: nz(self.product), axes, buttons: caps.keys.clone(), sdl_mapping: false }
    }
    fn pad_desc(&self) -> DeviceDesc {
        let caps = self.pad_caps();
        DeviceDesc { name: self.name.clone(), vendor: nz(self.vendor), product: nz(self.product), axes: caps.abs.iter().map(|a| a.code).collect(), buttons: caps.keys.clone(), sdl_mapping: true }
    }
    pub fn pad_layout(&self) -> bool {
        self.controller && !self.sdl_says_not_a_pad() && crate::kind::classify(&self.pad_desc()) == DeviceKind::Gamepad
    }
    pub fn desc(&self) -> DeviceDesc {
        if self.pad_layout() { self.pad_desc() } else { self.joy_desc() }
    }
    pub fn kind(&self) -> DeviceKind {
        crate::kind::classify(&self.desc())
    }
    pub fn role(&self) -> &'static str {
        match self.kind() {
            DeviceKind::Gamepad => "pad",
            DeviceKind::Wheel => "wheel",
            DeviceKind::FlightStick => "joystick",
            DeviceKind::Other => "other",
        }
    }
    fn pad_caps(&self) -> Caps {
        let stick = |code| AbsAxis { code, min: AXIS_MIN, max: AXIS_MAX, value: 0 };
        let trig = |code| AbsAxis { code, min: 0, max: AXIS_MAX, value: 0 };
        let hat = |code| AbsAxis { code, min: -1, max: 1, value: 0 };
        let mut keys: Vec<u16> = PAD_KEYS.iter().map(|(_, c, _)| *c).collect();
        if GUIDE_USED {
            keys.push(BTN_MODE);
        }
        keys.sort_unstable();
        Caps { name: self.name.clone(), abs: vec![stick(0x00), stick(0x01), trig(0x02), stick(0x03), stick(0x04), trig(0x05), hat(ABS_HAT0X), hat(ABS_HAT0X + 1)], keys, ff: false }
    }
    fn joy_caps(&self) -> Caps {
        let mut abs: Vec<AbsAxis> = (0..self.naxes).filter_map(joy_axis_code).map(|code| AbsAxis { code, min: AXIS_MIN, max: AXIS_MAX, value: 0 }).collect();
        for h in 0..self.nhats.min(4) {
            for k in 0..2 {
                abs.push(AbsAxis { code: ABS_HAT0X + 2 * h as u16 + k, min: -1, max: 1, value: 0 });
            }
        }
        abs.sort_by_key(|a| a.code);
        let keys: Vec<u16> = (0..self.nbuttons).filter_map(joy_button_code).collect();
        Caps { name: self.name.clone(), abs, keys, ff: self.sdl_type == TYPE_WHEEL || self.kind_is_wheel_by_desc() }
    }
    fn kind_is_wheel_by_desc(&self) -> bool {
        let d = DeviceDesc { name: self.name.clone(), vendor: nz(self.vendor), product: nz(self.product), ..DeviceDesc::default() };
        crate::kind::classify(&d) == DeviceKind::Wheel
    }
    pub fn caps(&self) -> Caps {
        if self.pad_layout() { self.pad_caps() } else { self.joy_caps() }
    }
}

fn nz(v: u16) -> Option<u16> {
    (v != 0).then_some(v)
}

pub fn pad_readings(buttons: &[u8], axes: &[i16]) -> Vec<(u16, u16, i32)> {
    let b = |i: i32| buttons.get(i as usize).copied().unwrap_or(0) != 0;
    let mut v: Vec<(u16, u16, i32)> = PAD_KEYS.iter().map(|(s, c, _)| (EV_KEY, *c, b(*s) as i32)).collect();
    if GUIDE_USED {
        v.push((EV_KEY, BTN_MODE, b(SDL_GUIDE) as i32));
    }
    for (s, c) in PAD_AXES {
        let raw = axes.get(s as usize).copied().unwrap_or(0) as i32;
        v.push((EV_ABS, c, raw));
    }
    let [up, down, left, right] = SDL_DPAD.map(b);
    v.push((EV_ABS, ABS_HAT0X, right as i32 - left as i32));
    v.push((EV_ABS, ABS_HAT0X + 1, down as i32 - up as i32));
    v
}

pub fn hat_xy(bits: u8) -> (i32, i32) {
    (((bits & 2) != 0) as i32 - ((bits & 8) != 0) as i32, ((bits & 4) != 0) as i32 - ((bits & 1) != 0) as i32)
}

pub fn joy_readings(axes: &[i16], buttons: &[u8], hats: &[u8]) -> Vec<(u16, u16, i32)> {
    let mut v = vec![];
    for (i, a) in axes.iter().enumerate() {
        if let Some(c) = joy_axis_code(i) {
            v.push((EV_ABS, c, *a as i32));
        }
    }
    for (h, bits) in hats.iter().enumerate().take(4) {
        let (x, y) = hat_xy(*bits);
        v.push((EV_ABS, ABS_HAT0X + 2 * h as u16, x));
        v.push((EV_ABS, ABS_HAT0X + 2 * h as u16 + 1, y));
    }
    for (i, b) in buttons.iter().enumerate() {
        if let Some(c) = joy_button_code(i) {
            v.push((EV_KEY, c, (*b != 0) as i32));
        }
    }
    v
}

pub type Ev = (usize, u16, u16, i32);
pub const DETACHED: u16 = 0xffff;
const QUEUE_CAP: usize = 16384;

pub struct Sub {
    dev: Option<usize>,
    q: Mutex<VecDeque<Ev>>,
}

impl Sub {
    pub fn drain(&self) -> Vec<Ev> {
        self.q.lock().map(|mut q| q.drain(..).collect()).unwrap_or_default()
    }
}

struct Entry {
    dev: SdlDevice,
    attached: bool,
    vals: BTreeMap<(u16, u16), i32>,
}

#[derive(Default)]
struct Shared {
    devs: Vec<Entry>,
    subs: Vec<Weak<Sub>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HubStatus {
    pub backend: String,
    pub ok: bool,
    pub hints: String,
}

pub struct Hub {
    shared: Mutex<Shared>,
    status: Mutex<HubStatus>,
    #[allow(clippy::type_complexity)]
    cmd: Mutex<Option<std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>>>,
}

impl Hub {
    pub fn new(status: HubStatus) -> Arc<Hub> {
        Arc::new(Hub { shared: Mutex::new(Shared::default()), status: Mutex::new(status), cmd: Mutex::new(None) })
    }
    pub fn status(&self) -> HubStatus {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }
    #[allow(clippy::type_complexity)]
    pub(crate) fn set_cmd(&self, tx: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>) {
        if let Ok(mut c) = self.cmd.lock() {
            *c = Some(tx);
        }
    }
    pub fn on_driver(&self, f: impl FnOnce() + Send + 'static) -> bool {
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let job: Box<dyn FnOnce() + Send> = Box::new(move || {
            f();
            let _ = done_tx.send(());
        });
        let sent = self.cmd.lock().ok().and_then(|c| c.as_ref().map(|tx| tx.send(job).is_ok())).unwrap_or(false);
        sent && done_rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok()
    }
    pub fn devices(&self) -> Vec<SdlDevice> {
        self.shared.lock().map(|s| s.devs.iter().filter(|e| e.attached).map(|e| e.dev.clone()).collect()).unwrap_or_default()
    }
    pub fn device(&self, num: usize) -> Option<SdlDevice> {
        self.devices().into_iter().find(|d| d.num == num)
    }
    pub fn attached(&self, num: usize) -> bool {
        self.shared.lock().map(|s| s.devs.iter().any(|e| e.dev.num == num && e.attached)).unwrap_or(false)
    }
    pub fn state(&self, num: usize) -> Vec<(u16, u16, i32)> {
        self.shared.lock().map(|s| s.devs.iter().find(|e| e.dev.num == num).map(|e| e.vals.iter().map(|((t, c), v)| (*t, *c, *v)).collect()).unwrap_or_default()).unwrap_or_default()
    }
    pub fn subscribe(&self, dev: Option<usize>) -> Arc<Sub> {
        let s = Arc::new(Sub { dev, q: Mutex::new(VecDeque::new()) });
        if let Ok(mut sh) = self.shared.lock() {
            sh.subs.push(Arc::downgrade(&s));
        }
        s
    }
    pub fn next_num(&self) -> usize {
        self.shared.lock().map(|s| s.devs.iter().map(|e| e.dev.num + 1).max().unwrap_or(0)).unwrap_or(0)
    }
    pub fn add(&self, dev: SdlDevice, readings: &[(u16, u16, i32)]) {
        if let Ok(mut s) = self.shared.lock() {
            let vals = readings.iter().map(|(t, c, v)| ((*t, *c), *v)).collect();
            s.devs.retain(|e| e.dev.num != dev.num);
            s.devs.push(Entry { dev, attached: true, vals });
            s.devs.sort_by_key(|e| e.dev.num);
        }
    }
    pub fn update(&self, num: usize, readings: &[(u16, u16, i32)]) {
        let Ok(mut s) = self.shared.lock() else { return };
        let Some(e) = s.devs.iter_mut().find(|e| e.dev.num == num && e.attached) else { return };
        let mut changes = vec![];
        for (t, c, v) in readings {
            let old = e.vals.insert((*t, *c), *v);
            if old != Some(*v) {
                changes.push((num, *t, *c, *v));
            }
        }
        if changes.is_empty() {
            return;
        }
        changes.push((num, EV_SYN, 0, 0));
        let full: Vec<(u16, u16, i32)> = e.vals.iter().map(|((t, c), v)| (*t, *c, *v)).collect();
        s.subs.retain(|w| w.strong_count() > 0);
        for w in &s.subs {
            let Some(sub) = w.upgrade() else { continue };
            if sub.dev.is_some_and(|d| d != num) {
                continue;
            }
            let Ok(mut q) = sub.q.lock() else { continue };
            if q.len() + changes.len() > QUEUE_CAP {
                q.retain(|ev| ev.0 != num);
                q.extend(full.iter().map(|(t, c, v)| (num, *t, *c, *v)));
                q.push_back((num, EV_SYN, 0, 0));
            } else {
                q.extend(changes.iter().copied());
            }
        }
    }
    pub fn remove(&self, num: usize) {
        let Ok(mut s) = self.shared.lock() else { return };
        let Some(e) = s.devs.iter_mut().find(|e| e.dev.num == num && e.attached) else { return };
        e.attached = false;
        s.subs.retain(|w| w.strong_count() > 0);
        for w in &s.subs {
            if let Some(sub) = w.upgrade() {
                if sub.dev.is_none_or(|d| d == num) {
                    if let Ok(mut q) = sub.q.lock() {
                        q.push_back((num, DETACHED, 0, 0));
                    }
                }
            }
        }
    }
}

static HUB: std::sync::OnceLock<Option<Arc<Hub>>> = std::sync::OnceLock::new();
static FAILED: std::sync::OnceLock<HubStatus> = std::sync::OnceLock::new();

pub fn wanted() -> bool {
    cfg!(any(windows, target_os = "macos")) && std::env::var("SGW_PADS").map_or(true, |v| !v.eq_ignore_ascii_case("gilrs"))
}

pub fn hub() -> Option<Arc<Hub>> {
    HUB.get_or_init(|| {
        if !wanted() {
            return None;
        }
        match crate::sdl_win::start() {
            Ok(h) => Some(h),
            Err(st) => {
                let _ = FAILED.set(st);
                None
            }
        }
    })
    .clone()
}

pub fn failure() -> Option<HubStatus> {
    FAILED.get().cloned()
}

pub fn nodes() -> Vec<std::path::PathBuf> {
    hub().map(|h| h.devices().iter().map(|d| std::path::PathBuf::from(d.id())).collect()).unwrap_or_default()
}

pub fn num_of(id: &str) -> Option<usize> {
    id.strip_prefix("sdl:")?.parse().ok()
}

pub fn open_evdev(path: &std::path::Path, loose: bool) -> Option<crate::evdev::Evdev> {
    open_evdev_on(&hub()?, path, loose)
}

pub fn open_evdev_on(hub: &Arc<Hub>, path: &std::path::Path, loose: bool) -> Option<crate::evdev::Evdev> {
    let num = num_of(path.to_str()?)?;
    let dev = hub.device(num)?;
    let mut caps = dev.caps();
    let sub = hub.subscribe(Some(num));
    let now = hub.state(num);
    for a in caps.abs.iter_mut() {
        if let Some((_, _, v)) = now.iter().find(|(t, c, _)| *t == EV_ABS && *c == a.code) {
            a.value = *v;
        }
    }
    let reader = SubReader { sub, hub: Arc::downgrade(hub), num, pending: VecDeque::new() };
    let mut ev = if loose { crate::evdev::Evdev::from_reader_any(path, caps.clone(), Box::new(reader))? } else { crate::evdev::Evdev::from_reader(path, caps.clone(), Box::new(reader))? };
    for (t, c, v) in &now {
        if *t == EV_KEY {
            ev.state.set_pressed(*c, *v != 0);
        }
    }
    let h = Arc::downgrade(hub);
    ev.set_snapshot(Box::new(move || {
        let st = h.upgrade()?.state(num);
        Some(crate::evdev::Snapshot { pressed: st.iter().filter(|(t, _, v)| *t == EV_KEY && *v != 0).map(|(_, c, _)| *c).collect(), abs: st.iter().filter(|(t, _, _)| *t == EV_ABS).map(|(_, c, v)| (*c, *v)).collect() })
    }));
    Some(ev)
}

pub struct SubReader {
    sub: Arc<Sub>,
    hub: Weak<Hub>,
    num: usize,
    pending: VecDeque<u8>,
}

impl std::io::Read for SubReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pending.is_empty() {
            let mut gone = false;
            for (_, t, c, v) in self.sub.drain() {
                if t == DETACHED {
                    gone = true;
                    break;
                }
                self.pending.extend(crate::evdev::event_bytes(t, c, v));
            }
            if self.pending.is_empty() {
                if gone || !self.hub.upgrade().is_some_and(|h| h.attached(self.num)) {
                    return Ok(0);
                }
                return Err(std::io::ErrorKind::WouldBlock.into());
            }
        }
        let n = buf.len().min(self.pending.len()) / crate::evdev::EVENT_BYTES * crate::evdev::EVENT_BYTES;
        let n = if n == 0 { buf.len().min(self.pending.len()) } else { n };
        for (i, b) in self.pending.drain(..n).enumerate() {
            buf[i] = b;
        }
        Ok(n)
    }
}

pub struct SdlPads {
    hub: Arc<Hub>,
    sub: Arc<Sub>,
    tracker: crate::dev::PadTracker,
    pick_stick: bool,
    all: bool,
    stick: HashMap<usize, ((f32, f32), (f32, f32))>,
    triggers: HashSet<(usize, u16)>,
    known: HashMap<usize, SdlDevice>,
}

impl SdlPads {
    pub fn new() -> Option<SdlPads> {
        Some(SdlPads::on(hub()?))
    }
    pub fn on(hub: Arc<Hub>) -> SdlPads {
        let sub = hub.subscribe(None);
        SdlPads { hub, sub, tracker: crate::dev::PadTracker::new(), pick_stick: false, all: false, stick: HashMap::new(), triggers: HashSet::new(), known: HashMap::new() }
    }
    pub fn with_pick_stick(mut self) -> SdlPads {
        self.pick_stick = true;
        self
    }
    pub fn with_non_pads(mut self) -> SdlPads {
        self.all = true;
        self
    }
    pub fn set_pick_stick(&mut self, on: bool) {
        self.pick_stick = on;
    }
    pub fn set_all(&mut self, on: bool) {
        self.all = on;
    }
    fn listed(&self) -> Vec<SdlDevice> {
        self.hub.devices().into_iter().filter(|d| self.all || d.kind().is_pad()).collect()
    }
    fn dev(&mut self, num: usize) -> Option<SdlDevice> {
        if !self.known.contains_key(&num) {
            let d = self.hub.device(num)?;
            self.known.insert(num, d);
        }
        self.known.get(&num).cloned()
    }
}

impl crate::dev::PadSource for SdlPads {
    fn pads(&mut self) -> Vec<crate::dev::PadInfo> {
        self.listed().into_iter().map(|d| crate::dev::PadInfo { path: d.id(), name: d.name.clone() }).collect()
    }
    fn devices(&mut self) -> Vec<(crate::dev::PadInfo, DeviceKind)> {
        self.listed().into_iter().map(|d| (crate::dev::PadInfo { path: d.id(), name: d.name.clone() }, d.kind())).collect()
    }
    fn describe(&mut self, id: &str) -> Option<DeviceDesc> {
        Some(self.hub.device(num_of(id)?)?.desc())
    }
    fn poll(&mut self, now: Instant) -> Vec<crate::dev::PadEvent> {
        let mut out = vec![];
        let shown: HashSet<usize> = self.listed().iter().map(|d| d.num).collect();
        for (num, t, c, v) in self.sub.drain() {
            let pad = format!("sdl:{num}");
            if t == DETACHED {
                let held: Vec<String> = crate::dev::DIRECTIONS.iter().map(|s| s.to_string()).chain(PAD_KEYS.iter().map(|k| k.2.to_string())).collect();
                for n in held {
                    self.tracker.set(&pad, &n, false, now, &mut out);
                }
                self.known.remove(&num);
                continue;
            }
            if !shown.contains(&num) {
                continue;
            }
            let Some(d) = self.dev(num) else { continue };
            if d.pad_layout() {
                match (t, c) {
                    (EV_KEY, _) => {
                        if let Some(n) = pad_key_name(c) {
                            self.tracker.set(&pad, n, v != 0, now, &mut out);
                        }
                    }
                    (EV_ABS, 0x00 | 0x01) => {
                        let x = c == 0x00;
                        let f = crate::evdev::scale(v, AXIS_MIN, AXIS_MAX) as f32;
                        if self.pick_stick {
                            let e = self.stick.entry(num).or_default();
                            if x { e.0 .0 = f } else { e.0 .1 = f }
                            let (cur, sent) = *e;
                            let rest = cur.0.abs().max(cur.1.abs()) < 0.05 && sent != (0.0, 0.0);
                            if rest || (cur.0 - sent.0).abs().max((cur.1 - sent.1).abs()) > 0.04 {
                                e.1 = if rest { (0.0, 0.0) } else { cur };
                                out.push(crate::dev::stick_event(&pad, e.1 .0, e.1 .1));
                            }
                        }
                        self.tracker.axis(&pad, if x { "lx" } else { "ly" }, f, now, &mut out);
                    }
                    (EV_ABS, 0x02 | 0x05) => {
                        let f = v as f32 / AXIS_MAX as f32;
                        let held = self.triggers.contains(&(num, c));
                        let on = if held { f > 0.4 } else { f > 0.6 };
                        if on != held {
                            if on { self.triggers.insert((num, c)); } else { self.triggers.remove(&(num, c)); }
                            self.tracker.set(&pad, if c == 0x02 { "lt" } else { "rt" }, on, now, &mut out);
                        }
                    }
                    (EV_ABS, 0x10) => self.tracker.axis(&pad, "hatx", v as f32, now, &mut out),
                    (EV_ABS, 0x11) => self.tracker.axis(&pad, "haty", v as f32, now, &mut out),
                    _ => {}
                }
            } else {
                match t {
                    EV_KEY => self.tracker.set(&pad, crate::dev::joy_button_name(1 << 16 | c as u32), v != 0, now, &mut out),
                    EV_ABS => {
                        let Some(axis) = crate::dev::joy_axis_name(3 << 16 | c as u32) else { continue };
                        if axis == "ly" && d.kind() == DeviceKind::Wheel {
                            continue;
                        }
                        let f = if (0x10..=0x17).contains(&c) { v as f32 } else { crate::evdev::scale(v, AXIS_MIN, AXIS_MAX) as f32 };
                        self.tracker.axis(&pad, axis, f, now, &mut out);
                    }
                    _ => {}
                }
            }
        }
        self.tracker.tick(now, &mut out);
        out
    }
}

pub fn class_of(d: &SdlDevice) -> Option<DevClass> {
    d.caps().class()
}

pub fn short(d: &SdlDevice) -> String {
    format!("{} ({})", d.name, d.role())
}

pub fn seen_line() -> Option<String> {
    if !cfg!(any(windows, target_os = "macos")) {
        return None;
    }
    Some(match hub() {
        Some(h) => seen_text(&h.devices()),
        None if !wanted() => "Controllers seen: gilrs only (SGW_PADS=gilrs)".to_string(),
        None => format!("Controllers seen: none ({})", failure().map(|f| f.backend).unwrap_or_else(|| "SDL2.dll not started".into())),
    })
}

pub fn seen_text(devs: &[SdlDevice]) -> String {
    if devs.is_empty() {
        return "Controllers seen: none (plug one in; it shows here at once)".into();
    }
    format!("Controllers seen: {}", devs.iter().map(short).collect::<Vec<_>>().join(", "))
}

pub fn report_devices(st: &HubStatus, devs: &[SdlDevice]) -> String {
    let mut s = format!("SDL: {}\n", st.backend);
    if !st.hints.is_empty() {
        s += &format!("  hints: {}\n", st.hints);
    }
    if devs.is_empty() {
        s += "  no controller listed\n";
    }
    for d in devs {
        s += &format!(
            "  {}  \"{}\"  vid:pid {:04x}:{:04x}  type {}  axes {} buttons {} hats {}  {}  role {}{}\n",
            d.id(), d.name, d.vendor, d.product, type_word(d.sdl_type), d.naxes, d.nbuttons, d.nhats,
            if d.controller { "controller mapping: yes" } else { "controller mapping: no" }, d.role(), if d.virtual_ { "  (virtual)" } else { "" }
        );
        s += &format!("      layout {}  guid {}  path {}\n", if d.pad_layout() { "pad (A B X Y, sticks, triggers, D-pad; Guide not used)" } else { "joystick (axes, buttons, hats as numbered)" }, d.guid, if d.path.is_empty() { "-" } else { &d.path });
        if !d.mapping.is_empty() {
            s += &format!("      mapping {}\n", d.mapping);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dev::PadSource;

    fn xbox(num: usize) -> SdlDevice {
        SdlDevice { num, name: "Xbox 360 Controller".into(), vendor: 0x045e, product: 0x028e, sdl_type: TYPE_GAMECONTROLLER, controller: true, naxes: 6, nbuttons: 11, nhats: 1, ..SdlDevice::default() }
    }
    fn stick(num: usize) -> SdlDevice {
        SdlDevice { num, name: "Logitech Extreme 3D".into(), vendor: 0x046d, product: 0xc215, sdl_type: TYPE_FLIGHT_STICK, naxes: 4, nbuttons: 12, nhats: 1, ..SdlDevice::default() }
    }
    fn wheel(num: usize) -> SdlDevice {
        SdlDevice { num, name: "Thrustmaster TX Racing Wheel".into(), vendor: 0x044f, product: 0xb669, sdl_type: TYPE_WHEEL, naxes: 4, nbuttons: 13, nhats: 1, ..SdlDevice::default() }
    }
    fn hid(num: usize) -> SdlDevice {
        SdlDevice { num, name: "HID-compliant game controller".into(), vendor: 0x0079, product: 0x0006, sdl_type: TYPE_UNKNOWN, naxes: 5, nbuttons: 12, nhats: 1, ..SdlDevice::default() }
    }

    #[test]
    fn guide_is_not_in_the_pad_layout() {
        assert!(!GUIDE_USED);
        assert!(PAD_KEYS.iter().all(|(s, c, n)| *s != SDL_GUIDE && *c != BTN_MODE && *n != "guide"));
        assert!(!xbox(0).caps().keys.contains(&BTN_MODE));
        let mut b = [0u8; 21];
        b[SDL_GUIDE as usize] = 1;
        assert!(pad_readings(&b, &[0; 6]).iter().all(|(t, c, v)| !(*t == EV_KEY && (*c == BTN_MODE || *v != 0))), "Guide held gives nothing");
        assert_eq!(pad_key_name(BTN_MODE), None);
    }

    #[test]
    fn the_pad_layout_is_linux_xpad_and_the_racer_reads_it() {
        let c = xbox(0).caps();
        assert_eq!(c.class(), Some(DevClass::Pad));
        assert_eq!(c.keys, vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13d, 0x13e]);
        assert_eq!(c.abs.iter().map(|a| a.code).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4, 5, 0x10, 0x11]);
        let names: Vec<_> = [0x130u16, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13d, 0x13e].iter().map(|c| pad_key_name(*c).unwrap()).collect();
        assert_eq!(names, ["a", "b", "x", "y", "lb", "rb", "back", "start", "ls", "rs"]);
        let mut b = [0u8; 21];
        b[12] = 1;
        b[13] = 1;
        let r = pad_readings(&b, &[100, -200, 300, 400, 32767, 0]);
        assert!(r.contains(&(EV_ABS, 0x10, -1)) && r.contains(&(EV_ABS, 0x11, 1)));
        assert!(r.contains(&(EV_ABS, 0x02, 32767)) && r.contains(&(EV_ABS, 0x03, 300)) && r.contains(&(EV_ABS, 0x01, -200)));
    }

    #[test]
    fn roles_and_names_of_the_pos_four_devices() {
        assert_eq!((xbox(0).role(), xbox(0).pad_layout()), ("pad", true));
        assert_eq!((stick(1).role(), stick(1).pad_layout()), ("joystick", false));
        assert_eq!((wheel(2).role(), wheel(2).pad_layout()), ("wheel", false));
        assert_eq!(wheel(2).caps().class(), Some(DevClass::Wheel));
        assert_eq!(stick(1).caps().class(), Some(DevClass::Stick));
        assert!(!hid(3).pad_layout());
        assert!(hid(3).caps().controller_like());
        let mut w = wheel(4);
        w.controller = true;
        assert!(!w.pad_layout());
        assert_eq!(w.role(), "wheel");
        let mut w = wheel(5);
        w.name = "TX".into();
        w.vendor = 0x1234;
        assert_eq!(w.role(), "wheel");
        assert_eq!(seen_text(&[xbox(0), stick(1), wheel(2)]), "Controllers seen: Xbox 360 Controller (pad), Logitech Extreme 3D (joystick), Thrustmaster TX Racing Wheel (wheel)");
        assert_eq!(seen_text(&[]), "Controllers seen: none (plug one in; it shows here at once)");
    }

    #[test]
    fn the_joystick_layout_numbers_axes_buttons_and_hats_as_linux() {
        assert_eq!((0..9).map(|i| joy_axis_code(i).unwrap()).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4, 5, 6, 7, 0x18]);
        assert!((0..22).filter_map(joy_axis_code).all(|c| !(8..=0x17).contains(&c)), "no wheel, gas, brake or hat code");
        assert_eq!((joy_button_code(0), joy_button_code(15), joy_button_code(16), joy_button_code(56)), (Some(0x120), Some(0x12f), Some(0x2c0), None));
        let c = stick(0).caps();
        assert_eq!(c.abs.iter().map(|a| a.code).collect::<Vec<_>>(), vec![0, 1, 2, 3, 0x10, 0x11]);
        assert_eq!(c.buttons(), (0x120..0x12c).collect::<Vec<_>>());
        assert_eq!(hat_xy(1), (0, -1));
        assert_eq!(hat_xy(2 | 4), (1, 1));
        assert_eq!(hat_xy(8), (-1, 0));
        let r = joy_readings(&[0, -32768, 5, 6], &[1, 0], &[8]);
        assert!(r.contains(&(EV_KEY, 0x120, 1)) && r.contains(&(EV_ABS, 0x10, -1)) && r.contains(&(EV_ABS, 0x01, -32768)));
    }

    fn fed() -> Arc<Hub> {
        let h = Hub::new(HubStatus { backend: "test".into(), ok: true, hints: String::new() });
        h.add(xbox(0), &pad_readings(&[0; 21], &[0; 6]));
        h.add(stick(1), &joy_readings(&[0; 4], &[0; 12], &[0]));
        h.add(wheel(2), &joy_readings(&[0, 32767, 32767, 32767], &[0; 13], &[0]));
        h
    }

    #[test]
    fn menus_list_the_pad_name_its_buttons_and_never_guide() {
        let h = fed();
        let mut p = SdlPads::on(h.clone());
        assert_eq!(p.pads().iter().map(|x| (x.path.as_str(), x.name.as_str())).collect::<Vec<_>>(), vec![("sdl:0", "Xbox 360 Controller")]);
        let mut all = SdlPads::on(h.clone()).with_non_pads();
        assert_eq!(all.devices().iter().map(|(x, k)| (x.path.clone(), *k)).collect::<Vec<_>>(),
                   vec![("sdl:0".into(), DeviceKind::Gamepad), ("sdl:1".into(), DeviceKind::FlightStick), ("sdl:2".into(), DeviceKind::Wheel)]);
        let mut b = [0u8; 21];
        b[0] = 1;
        b[SDL_GUIDE as usize] = 1;
        h.update(0, &pad_readings(&b, &[0, 0, 0, 0, 32767, 0]));
        let t = Instant::now();
        let ev: Vec<String> = p.poll(t).into_iter().map(|e| e.name).collect();
        assert_eq!(ev, vec!["a", "lt"]);
        h.update(1, &joy_readings(&[0; 4], &[1], &[0]));
        assert!(p.poll(t).is_empty());
        let names: Vec<(String, String)> = all.poll(t).into_iter().map(|e| (e.pad, e.name)).collect();
        assert!(names.contains(&("sdl:1".into(), "a".into())) && names.contains(&("sdl:0".into(), "a".into())));
        h.update(2, &joy_readings(&[0, 32767, -32768, 32767], &[0; 13], &[4]));
        let names: Vec<String> = all.poll(t).into_iter().filter(|e| e.pad == "sdl:2").map(|e| e.name).collect();
        assert_eq!(names, vec!["down"]);
    }

    #[test]
    fn the_left_stick_gives_directions_and_the_grids_vector() {
        let h = fed();
        let mut p = SdlPads::on(h.clone()).with_pick_stick();
        h.update(0, &pad_readings(&[0; 21], &[32767, 0, 0, 0, 0, 0]));
        let ev = p.poll(Instant::now());
        assert_eq!(ev[0].stick(), Some((1.0, 0.0)));
        assert_eq!(ev[1].name, "right");
    }

    #[test]
    fn an_event_device_over_the_hub_reads_axes_buttons_and_unplugging() {
        let h = fed();
        let mut d = open_evdev_on(&h, std::path::Path::new("sdl:2"), false).unwrap();
        assert_eq!(d.class, DevClass::Wheel);
        assert_eq!(d.state.axes[1], 1.0, "the pedal's rest is its state at open");
        h.update(2, &joy_readings(&[16384, 32767, 32767, -32768], &[0, 1], &[0]));
        let evs = d.drain_synced();
        assert!(evs.contains(&(EV_KEY, 0x121, 1)));
        assert!((d.state.axes[0] - 0.5).abs() < 0.01 && d.state.axes[3] == -1.0 && d.state.buttons[1] == 1);
        assert!(!d.dead);
        h.remove(2);
        d.drain();
        assert!(d.dead, "an unplugged device reads as gone");
        assert!(h.device(2).is_none() && h.devices().len() == 2);
        let p = open_evdev_on(&h, std::path::Path::new("sdl:0"), true).unwrap();
        assert_eq!(p.class, DevClass::Pad);
    }

    #[test]
    fn a_slow_reader_starts_again_from_the_whole_state() {
        let h = fed();
        let s = h.subscribe(Some(0));
        for i in 0..(QUEUE_CAP / 2) {
            let mut b = [0u8; 21];
            b[0] = (i % 2) as u8;
            h.update(0, &pad_readings(&b, &[0; 6]));
        }
        let q = s.drain();
        assert!(q.len() <= QUEUE_CAP);
        assert_eq!(q.last().map(|e| e.1), Some(EV_SYN));
    }

    #[cfg(windows)]
    #[test]
    fn sdl_virtual_devices_end_to_end() {
        use crate::sdl_win::{attach_virtual, set_virtual, Set, Virtual};
        if std::env::var_os("SGW_SDL_DLL").is_none() {
            eprintln!("SGW_SDL_DLL unset: skipped");
            return;
        }
        let h = hub().unwrap_or_else(|| panic!("no hub: {:?}", failure()));
        assert!(h.status().ok, "{:?}", h.status());
        let before = h.devices().len();
        let pad = attach_virtual(&h, Virtual::Pad).expect("virtual pad");
        let stick = attach_virtual(&h, Virtual::Stick).expect("virtual stick");
        let wheel = attach_virtual(&h, Virtual::Wheel).expect("virtual wheel");
        let devs = h.devices();
        eprintln!("{}", report_devices(&h.status(), &devs));
        assert_eq!(devs.len(), before + 3);
        let role = |n: usize| h.device(n).unwrap().role();
        assert_eq!((role(pad), role(stick), role(wheel)), ("pad", "joystick", "wheel"));
        let mut menus = SdlPads::new().unwrap();
        let mut all = SdlPads::new().unwrap().with_non_pads();
        assert!(menus.pads().iter().any(|p| p.path == format!("sdl:{pad}")));
        assert!(!menus.pads().iter().any(|p| p.path == format!("sdl:{stick}") || p.path == format!("sdl:{wheel}")));
        let pd = h.device(pad).unwrap();
        assert!(pd.pad_layout(), "the virtual pad has a controller mapping: {pd:?}");
        set_virtual(&h, pad, Set::Button(SDL_GUIDE, 1));
        set_virtual(&h, pad, Set::Button(0, 1));
        let names: Vec<String> = menus.poll(Instant::now()).into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["a"], "Guide gives nothing");
        let mut ev = crate::evdev::Evdev::open(std::path::Path::new(&format!("sdl:{wheel}"))).expect("wheel as an event device");
        assert_eq!(ev.class, DevClass::Wheel);
        set_virtual(&h, wheel, Set::Axis(0, 16384));
        set_virtual(&h, wheel, Set::Button(2, 1));
        ev.drain_synced();
        assert!((ev.state.axes[0] - 0.5).abs() < 0.01, "{:?}", ev.state.axes);
        assert_eq!(ev.state.buttons[2], 1);
        assert!(crate::evdev::nodes(std::path::Path::new("/dev/input")).contains(&std::path::PathBuf::from(format!("sdl:{wheel}"))));
        set_virtual(&h, stick, Set::Hat(0, 4));
        set_virtual(&h, stick, Set::Button(0, 1));
        let got: Vec<(String, String)> = all.poll(Instant::now()).into_iter().map(|e| (e.pad, e.name)).collect();
        assert!(got.contains(&(format!("sdl:{stick}"), "down".into())) && got.contains(&(format!("sdl:{stick}"), "a".into())), "{got:?}");
        assert!(set_virtual(&h, wheel, Set::Detach));
        assert!(h.device(wheel).is_none());
        ev.drain();
        assert!(ev.dead);
        assert_eq!(seen_line().unwrap(), seen_text(&h.devices()));
    }

    #[test]
    fn the_report_names_backend_devices_and_roles() {
        let h = fed();
        let r = report_devices(&h.status(), &h.devices());
        assert!(r.contains("sdl:0  \"Xbox 360 Controller\"  vid:pid 045e:028e  type gamecontroller"));
        assert!(r.contains("role pad") && r.contains("role joystick") && r.contains("role wheel"));
        assert!(r.contains("Guide not used"));
    }
}
