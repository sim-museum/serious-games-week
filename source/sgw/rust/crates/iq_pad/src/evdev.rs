// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::Read;
use std::path::{Path, PathBuf};

pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;
pub const EV_ABS: u16 = 3;
pub const EV_FF: u16 = 0x15;
pub const SYN_REPORT: u16 = 0;
pub const SYN_DROPPED: u16 = 3;
pub const ABS_WHEEL: u16 = 8;
pub const ABS_HAT0X: u16 = 0x10;
pub const ABS_HAT3Y: u16 = 0x17;
pub const BTN_MISC: u16 = 0x100;
pub const BTN_MOUSE: u16 = 0x110;
pub const BTN_JOYSTICK: u16 = 0x120;
pub const BTN_GAMEPAD: u16 = 0x130;
pub const BTN_WHEEL: u16 = 0x150;
pub const BTN_TOOL_PEN: u16 = 0x140;
pub const BTN_TOUCH: u16 = 0x14a;
pub const KEY_CNT: u16 = 0x300;
pub const EVENT_BYTES: usize = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DevClass { #[default] Unknown, Stick, Wheel, Pad }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AbsAxis { pub code: u16, pub min: i32, pub max: i32, pub value: i32 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Caps {
    pub name: String,
    pub abs: Vec<AbsAxis>,
    pub keys: Vec<u16>,
    pub ff: bool,
}

fn is_hat(code: u16) -> bool { (ABS_HAT0X..=ABS_HAT3Y).contains(&code) }

impl Caps {
    pub fn axes(&self) -> Vec<AbsAxis> { self.abs.iter().copied().filter(|a| !is_hat(a.code)).collect() }
    pub fn buttons(&self) -> Vec<u16> { let mut v: Vec<u16> = self.keys.iter().copied().filter(|c| (BTN_MISC..KEY_CNT).contains(c)).collect(); v.sort_unstable(); v.dedup(); v }
    pub fn class(&self) -> Option<DevClass> {
        let axes = self.axes();
        let has = |lo: u16, hi: u16| self.keys.iter().any(|c| (lo..hi).contains(c));
        let pointer = has(BTN_MOUSE, BTN_MOUSE + 8) || has(BTN_TOOL_PEN, BTN_TOUCH + 6);
        let joyish = has(BTN_JOYSTICK, BTN_GAMEPAD + 16) || has(BTN_WHEEL, BTN_WHEEL + 16) || has(0x2c0, 0x2e8);
        if axes.is_empty() || pointer || !joyish { return None; }
        if crate::kind::gamepad_evidence(&self.desc()) { return Some(DevClass::Pad); }
        let ff_stick = self.ff
            && (crate::kind::classify(&self.desc()) == crate::kind::DeviceKind::FlightStick
                || (axes.iter().any(|a| a.code == 5) && axes.iter().any(|a| a.code == 6) && axes.iter().any(|a| a.code == 0) && axes.iter().any(|a| a.code == 1)));
        let wheel = axes.iter().any(|a| a.code == ABS_WHEEL) || has(BTN_WHEEL, BTN_WHEEL + 16) || (self.ff && axes.len() >= 3 && !ff_stick);
        Some(if wheel { DevClass::Wheel } else { DevClass::Stick })
    }
    pub fn controller_like(&self) -> bool {
        if self.class().is_some() { return true; }
        let has = |lo: u16, hi: u16| self.keys.iter().any(|c| (lo..hi).contains(c));
        let pointer = has(BTN_MOUSE, BTN_MOUSE + 8) || has(BTN_TOOL_PEN, BTN_TOUCH + 6);
        let keyboard = self.keys.iter().filter(|c| **c < BTN_MISC).count() > 8;
        let lo = self.name.to_lowercase();
        let sensor = ["accelerometer", "motion sensor", "gyro", "touch", "pen", "stylus", "mouse", "trackpad", "consumer control", "system control"].iter().any(|w| lo.contains(w));
        let joyish = has(BTN_JOYSTICK, BTN_GAMEPAD + 16) || has(BTN_WHEEL, BTN_WHEEL + 16) || has(0x2c0, 0x2e8);
        !pointer && !keyboard && !sensor && (!self.axes().is_empty() || joyish)
    }
    pub fn desc(&self) -> crate::kind::DeviceDesc {
        crate::kind::DeviceDesc { name: self.name.clone(), vendor: None, product: None, axes: self.abs.iter().map(|a| a.code).collect(), buttons: self.buttons(), sdl_mapping: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EvState {
    axis_codes: Vec<(u16, i32, i32)>,
    btn_codes: Vec<u16>,
    pub axes: Vec<f64>,
    pub buttons: Vec<i64>,
    partial: Vec<u8>,
}

pub fn scale(v: i32, min: i32, max: i32) -> f64 {
    if max <= min { return 0.0; }
    ((v as f64 - min as f64) / (max as f64 - min as f64) * 2.0 - 1.0).clamp(-1.0, 1.0)
}

impl EvState {
    pub fn new(caps: &Caps) -> EvState {
        let ax = caps.axes();
        let btn = caps.buttons();
        EvState { axes: ax.iter().map(|a| scale(a.value, a.min, a.max)).collect(), axis_codes: ax.iter().map(|a| (a.code, a.min, a.max)).collect(),
                  buttons: vec![0; btn.len()], btn_codes: btn, partial: vec![] }
    }
    pub fn set_pressed(&mut self, code: u16, down: bool) { if let Some(i) = self.btn_codes.iter().position(|c| *c == code) { self.buttons[i] = down as i64; } }
    pub fn feed(&mut self, bytes: &[u8]) -> usize { self.feed_events(bytes, &mut vec![]) }
    pub fn feed_events(&mut self, bytes: &[u8], out: &mut Vec<(u16, u16, i32)>) -> usize {
        self.partial.extend_from_slice(bytes);
        let whole = self.partial.len() / EVENT_BYTES * EVENT_BYTES;
        let chunk: Vec<u8> = self.partial.drain(..whole).collect();
        let mut n = 0;
        for e in chunk.chunks_exact(EVENT_BYTES) {
            let ty = u16::from_le_bytes([e[16], e[17]]);
            let code = u16::from_le_bytes([e[18], e[19]]);
            let value = i32::from_le_bytes([e[20], e[21], e[22], e[23]]);
            out.push((ty, code, value));
            match ty {
                EV_KEY => self.set_pressed(code, value != 0),
                EV_ABS => if let Some(i) = self.axis_codes.iter().position(|a| a.0 == code) { let (_, lo, hi) = self.axis_codes[i]; self.axes[i] = scale(value, lo, hi); },
                _ => {}
            }
            n += 1;
        }
        n
    }
}

pub fn event_bytes(ty: u16, code: u16, value: i32) -> [u8; EVENT_BYTES] {
    let mut b = [0u8; EVENT_BYTES];
    b[16..18].copy_from_slice(&ty.to_le_bytes());
    b[18..20].copy_from_slice(&code.to_le_bytes());
    b[20..24].copy_from_slice(&value.to_le_bytes());
    b
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot { pub pressed: Vec<u16>, pub abs: Vec<(u16, i32)> }

pub type SnapshotFn = Box<dyn FnMut() -> Option<Snapshot>>;

pub struct Evdev {
    reader: Box<dyn Read>,
    snap: Option<SnapshotFn>,
    pub path: PathBuf,
    pub caps: Caps,
    pub class: DevClass,
    pub state: EvState,
    pub dead: bool,
}

impl Evdev {
    pub fn open(path: &Path) -> Option<Evdev> {
        #[cfg(any(windows, target_os = "macos"))]
        if path.to_str().is_some_and(|p| p.starts_with("sdl:")) { return crate::sdl::open_evdev(path, false); }
        let (file, caps) = sys::open_caps(path)?;
        let class = caps.class()?;
        let mut state = EvState::new(&caps);
        for c in sys::pressed_keys(&file, &caps) { state.set_pressed(c, true); }
        let snap: Option<SnapshotFn> = file.try_clone().ok().map(|f| { let caps = caps.clone(); Box::new(move || Some(sys::snapshot(&f, &caps))) as SnapshotFn });
        Some(Evdev { reader: Box::new(file), snap, path: path.to_path_buf(), caps, class, state, dead: false })
    }
    pub fn open_any(path: &Path) -> Option<Evdev> {
        #[cfg(any(windows, target_os = "macos"))]
        if path.to_str().is_some_and(|p| p.starts_with("sdl:")) { return crate::sdl::open_evdev(path, true); }
        let (file, caps) = sys::open_caps_loose(path)?;
        if !caps.controller_like() { return None; }
        let class = caps.class().unwrap_or_default();
        let mut state = EvState::new(&caps);
        for c in sys::pressed_keys(&file, &caps) { state.set_pressed(c, true); }
        let snap: Option<SnapshotFn> = file.try_clone().ok().map(|f| { let caps = caps.clone(); Box::new(move || Some(sys::snapshot(&f, &caps))) as SnapshotFn });
        Some(Evdev { reader: Box::new(file), snap, path: path.to_path_buf(), caps, class, state, dead: false })
    }
    pub fn from_reader_any(path: &Path, caps: Caps, reader: Box<dyn Read>) -> Option<Evdev> {
        if !caps.controller_like() { return None; }
        let class = caps.class().unwrap_or_default();
        Some(Evdev { reader, snap: None, path: path.to_path_buf(), state: EvState::new(&caps), caps, class, dead: false })
    }
    pub fn from_reader(path: &Path, caps: Caps, reader: Box<dyn Read>) -> Option<Evdev> {
        let class = caps.class()?;
        Some(Evdev { reader, snap: None, path: path.to_path_buf(), state: EvState::new(&caps), caps, class, dead: false })
    }
    pub fn set_snapshot(&mut self, f: SnapshotFn) { self.snap = Some(f); }
    pub fn name(&self) -> &str { &self.caps.name }
    pub fn drain_synced(&mut self) -> Vec<(u16, u16, i32)> {
        let raw = self.drain();
        if !raw.iter().any(|&(t, c, _)| t == EV_SYN && c == SYN_DROPPED) { return raw; }
        let mut out = Vec::with_capacity(raw.len());
        let mut skipping = false;
        for e in raw {
            if e.0 == EV_SYN && e.1 == SYN_DROPPED { skipping = true; continue; }
            if skipping { if e.0 == EV_SYN && e.1 == SYN_REPORT { skipping = false; } continue; }
            out.push(e);
        }
        if let Some(snap) = self.snap.as_mut().and_then(|f| f()) {
            for &c in &self.caps.keys {
                let down = snap.pressed.contains(&c);
                self.state.set_pressed(c, down);
                out.push((EV_KEY, c, down as i32));
            }
            for &(code, v) in &snap.abs {
                if let Some(i) = self.state.axis_codes.iter().position(|a| a.0 == code) { let (_, lo, hi) = self.state.axis_codes[i]; self.state.axes[i] = scale(v, lo, hi); }
                out.push((EV_ABS, code, v));
            }
        }
        out
    }
    pub fn drain(&mut self) -> Vec<(u16, u16, i32)> {
        let mut out = vec![];
        let mut buf = [0u8; EVENT_BYTES * 64];
        loop {
            match self.reader.read(&mut buf) {
                Ok(0) => { self.dead = true; break; }
                Ok(n) => { self.state.feed_events(&buf[..n], &mut out); }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => { self.dead = true; break; }
            }
        }
        out
    }
}

pub const BY_ID_DIR: &str = "/dev/input/by-id";

pub fn by_id_ids(by_id: &Path) -> std::collections::HashMap<PathBuf, String> {
    let mut names: Vec<String> = std::fs::read_dir(by_id).map(|r| r.flatten().filter_map(|e| e.file_name().into_string().ok()).collect()).unwrap_or_default();
    names.sort();
    let mut m = std::collections::HashMap::new();
    for n in names {
        let link = by_id.join(&n);
        let Ok(real) = std::fs::canonicalize(&link) else { continue };
        if !real.file_name().and_then(|f| f.to_str()).is_some_and(|f| f.starts_with("event")) { continue; }
        m.entry(real).or_insert_with(|| format!("evdev:{}/{}", by_id.display(), n));
    }
    m
}

pub fn seat_id(node: &Path, ids: &std::collections::HashMap<PathBuf, String>) -> String {
    if cfg!(any(windows, target_os = "macos")) && node.to_str().is_some_and(|p| p.starts_with("sdl:")) { return node.display().to_string(); }
    let real = std::fs::canonicalize(node).unwrap_or_else(|_| node.to_path_buf());
    ids.get(&real).cloned().unwrap_or_else(|| format!("evdev:{}", node.display()))
}

pub fn nodes(dir: &Path) -> Vec<PathBuf> {
    #[cfg(any(windows, target_os = "macos"))]
    if dir == Path::new("/dev/input") { return crate::sdl::nodes(); }
    let mut nums: Vec<u32> = std::fs::read_dir(dir).map(|r| r.flatten().filter_map(|e| e.file_name().to_str()?.strip_prefix("event")?.parse().ok()).collect()).unwrap_or_default();
    nums.sort_unstable();
    nums.into_iter().map(|n| dir.join(format!("event{n}"))).collect()
}

pub fn scan(dir: &Path) -> Vec<Evdev> { nodes(dir).iter().filter_map(|p| Evdev::open(p)).collect() }
pub fn scan_any(dir: &Path) -> Vec<Evdev> { nodes(dir).iter().filter_map(|p| Evdev::open_any(p)).collect() }

#[cfg(target_os = "linux")]
mod sys {
    use super::*;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;

    const IOC_READ: u64 = 2;
    fn ioc(nr: u64, size: usize) -> u64 { (IOC_READ << 30) | ((size as u64) << 16) | ((b'E' as u64) << 8) | nr }
    fn ioctl(fd: i32, req: u64, buf: *mut u8) -> bool {
        unsafe { libc::ioctl(fd, req as _, buf) >= 0 }
    }
    fn bits(fd: i32, ev: u64, nbytes: usize) -> Vec<u8> {
        let mut b = vec![0u8; nbytes];
        if !ioctl(fd, ioc(0x20 + ev, nbytes), b.as_mut_ptr()) { b.clear(); }
        b
    }
    fn set_codes(b: &[u8]) -> Vec<u16> { (0..b.len() * 8).filter(|i| b[i / 8] >> (i % 8) & 1 == 1).map(|i| i as u16).collect() }

    pub fn open_caps(path: &Path) -> Option<(std::fs::File, Caps)> {
        let (file, caps) = open_caps_loose(path)?;
        let fd = file.as_raw_fd();
        let evs = set_codes(&bits(fd, 0, 4));
        if !evs.contains(&EV_ABS) || !evs.contains(&EV_KEY) { return None; }
        Some((file, caps))
    }
    pub fn open_caps_loose(path: &Path) -> Option<(std::fs::File, Caps)> {
        let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path).ok()?;
        let fd = file.as_raw_fd();
        let evs = set_codes(&bits(fd, 0, 4));
        if !evs.contains(&EV_ABS) && !evs.contains(&EV_KEY) { return None; }
        let mut nm = [0u8; 256];
        let name = if ioctl(fd, ioc(0x06, 256), nm.as_mut_ptr()) { let n = nm.iter().position(|c| *c == 0).unwrap_or(0); String::from_utf8_lossy(&nm[..n]).into_owned() } else { String::new() };
        let keys = set_codes(&bits(fd, EV_KEY as u64, 96));
        let mut abs = vec![];
        for code in set_codes(&bits(fd, EV_ABS as u64, 8)) {
            let mut info = [0i32; 6];
            if ioctl(fd, ioc(0x40 + code as u64, 24), info.as_mut_ptr() as *mut u8) { abs.push(AbsAxis { code, min: info[1], max: info[2], value: info[0] }); }
        }
        let ff = evs.contains(&EV_FF);
        Some((file, Caps { name, abs, keys, ff }))
    }

    pub fn pressed_keys(file: &std::fs::File, caps: &Caps) -> Vec<u16> {
        let mut b = vec![0u8; 96];
        if !ioctl(file.as_raw_fd(), ioc(0x18, 96), b.as_mut_ptr()) { return vec![]; }
        set_codes(&b).into_iter().filter(|c| caps.keys.contains(c)).collect()
    }

    pub fn snapshot(file: &std::fs::File, caps: &Caps) -> Snapshot {
        let fd = file.as_raw_fd();
        let abs = caps.abs.iter().filter_map(|a| {
            let mut info = [0i32; 6];
            ioctl(fd, ioc(0x40 + a.code as u64, 24), info.as_mut_ptr() as *mut u8).then_some((a.code, info[0]))
        }).collect();
        Snapshot { pressed: pressed_keys(file, caps), abs }
    }
}

#[cfg(not(target_os = "linux"))]
mod sys {
    use super::*;
    pub fn open_caps(_: &Path) -> Option<(std::fs::File, Caps)> { None }
    pub fn open_caps_loose(_: &Path) -> Option<(std::fs::File, Caps)> { None }
    pub fn pressed_keys(_: &std::fs::File, _: &Caps) -> Vec<u16> { vec![] }
    pub fn snapshot(_: &std::fs::File, _: &Caps) -> Snapshot { Snapshot::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stick() -> Caps {
        let ax = |code, min, max| AbsAxis { code, min, max, value: (min + max) / 2 };
        Caps { name: "A stick".into(), abs: vec![ax(0, 0, 1023), ax(1, 0, 1023), ax(5, 0, 255), ax(6, 0, 255), ax(16, -1, 1), ax(17, -1, 1)], keys: (0x120..0x12c).collect(), ff: false }
    }
    #[test]
    fn a_stick_is_classified_by_what_it_reports_and_hats_are_not_axes() {
        let c = stick();
        assert_eq!(c.class(), Some(DevClass::Stick));
        assert_eq!(c.axes().iter().map(|a| a.code).collect::<Vec<_>>(), vec![0, 1, 5, 6]);
        assert_eq!(c.buttons().len(), 12);
        let mut m = c.clone(); m.keys.push(BTN_MOUSE);
        assert_eq!(m.class(), None);
        let w = Caps { name: "Racing wheel".into(), abs: [0u16, 1, 2, 5].iter().map(|&code| AbsAxis { code, min: 0, max: 255, value: 0 }).collect(), keys: (0x120..0x12c).collect(), ff: true };
        assert_eq!(w.class(), Some(DevClass::Wheel), "force feedback and pedal-like axes: a wheel");
        let mut fs = c.clone(); fs.ff = true;
        assert_eq!(fs.class(), Some(DevClass::Stick));
        let mut w2 = c.clone(); w2.abs.insert(0, AbsAxis { code: ABS_WHEEL, min: 0, max: 255, value: 0 });
        assert_eq!(w2.class(), Some(DevClass::Wheel));
        let k = Caps { keys: (1..100).collect(), ..Caps::default() };
        assert_eq!(k.class(), None, "a keyboard has no axes");
    }
    #[test]
    fn a_usb_force_feedback_stick_is_a_stick() {
        let ax = |code: u16, min: i32, max: i32| AbsAxis { code, min, max, value: 0 };
        let ff2 = Caps { name: "Force Feedback 2 Joystick".into(), abs: vec![ax(0, -512, 511), ax(1, -512, 511), ax(5, -32, 31), ax(6, -64, 63), ax(16, -1, 1), ax(17, -1, 1)],
                         keys: (0x120..0x128).collect(), ff: true };
        assert_eq!(ff2.class(), Some(DevClass::Stick));
        assert_eq!(ff2.axes().iter().map(|a| a.code).collect::<Vec<_>>(), vec![0, 1, 5, 6]);
        let unnamed = Caps { name: "HID 045e:001b".into(), ..ff2.clone() };
        assert_eq!(unnamed.class(), Some(DevClass::Stick), "by its axes alone");
        let mut s = EvState::new(&ff2);
        s.feed(&event_bytes(EV_ABS, 5, 31));
        assert_eq!(s.axes[2], 1.0);
    }
    #[test]
    fn a_rumbling_gamepad_is_a_pad_not_a_wheel() {
        let ax = |code, min, max| AbsAxis { code, min, max, value: 0 };
        let x360 = Caps { name: "Microsoft X-Box 360 pad".into(), abs: vec![ax(0, -32768, 32767), ax(1, -32768, 32767), ax(2, 0, 255), ax(3, -32768, 32767), ax(4, -32768, 32767), ax(5, 0, 255), ax(16, -1, 1), ax(17, -1, 1)],
                          keys: vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e], ff: true };
        assert_eq!(x360.class(), Some(DevClass::Pad));
        let generic = Caps { name: "Generic USB Joystick".into(), abs: vec![ax(0, 0, 255), ax(1, 0, 255), ax(2, 0, 255), ax(5, 0, 255), ax(16, -1, 1), ax(17, -1, 1)], keys: (0x120..0x12c).collect(), ff: false };
        assert_eq!(generic.class(), Some(DevClass::Pad));
        let wheel = Caps { name: "Logitech G29 Driving Force Racing Wheel".into(), abs: vec![ax(0, 0, 65535), ax(1, 0, 255), ax(2, 0, 255), ax(5, 0, 255)], keys: (0x120..0x12c).collect(), ff: true };
        assert_eq!(wheel.class(), Some(DevClass::Wheel));
        assert_eq!(stick().class(), Some(DevClass::Stick));
    }
    #[test]
    fn events_scale_by_the_reported_range_with_no_flat_band() {
        let mut s = EvState::new(&stick());
        assert!(s.axes.iter().all(|a| a.abs() < 0.01), "at rest: {:?}", s.axes);
        let mut bytes = vec![];
        for e in [event_bytes(EV_ABS, 0, 0), event_bytes(EV_ABS, 1, 1023), event_bytes(EV_ABS, 5, 140), event_bytes(EV_ABS, 16, 1), event_bytes(EV_KEY, 0x121, 1), event_bytes(EV_SYN, 0, 0)] { bytes.extend_from_slice(&e); }
        assert_eq!(s.feed(&bytes[..30]), 1);
        assert_eq!(s.feed(&bytes[30..]), 5);
        assert_eq!(s.axes[0], -1.0);
        assert_eq!(s.axes[1], 1.0);
        assert!((s.axes[2] - (140.0 / 255.0 * 2.0 - 1.0)).abs() < 1e-12, "a small move past the centre is read, not swallowed: {}", s.axes[2]);
        assert_eq!(s.axes.len(), 4, "the hat is not an axis");
        assert_eq!(&s.buttons[..3], &[0, 1, 0], "the second counted button");
    }
    #[test]
    fn no_directory_no_controller() {
        assert!(scan(Path::new("/nonexistent-dir-for-the-test")).is_empty());
            }
}
