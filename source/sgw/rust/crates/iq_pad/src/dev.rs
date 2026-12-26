// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

pub const REPEAT_DELAY: Duration = Duration::from_millis(350);
pub const REPEAT_EVERY: Duration = Duration::from_millis(110);
pub const STICK_ON: f32 = 0.55;
pub const STICK_OFF: f32 = 0.35;
pub const DIRECTIONS: [&str; 4] = ["up", "down", "left", "right"];

#[derive(Clone, Debug, PartialEq)]
pub struct PadEvent {
    pub pad: String,
    pub name: String,
    pub repeat: bool,
}

pub const STICK_PREFIX: &str = "lstick:";

pub fn stick_event(pad: &str, x: f32, y: f32) -> PadEvent {
    PadEvent { pad: pad.into(), name: format!("{STICK_PREFIX}{x:.2}:{y:.2}"), repeat: false }
}

impl PadEvent {
    pub fn stick(&self) -> Option<(f32, f32)> {
        let (x, y) = self.name.strip_prefix(STICK_PREFIX)?.split_once(':')?;
        Some((x.parse().ok()?, y.parse().ok()?))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PadInfo {
    pub path: String,
    pub name: String,
}

pub trait PadSource {
    fn pads(&mut self) -> Vec<PadInfo>;
    fn poll(&mut self, now: Instant) -> Vec<PadEvent>;
    fn node_id(&mut self, _id: &str) -> Option<String> {
        None
    }
    fn describe(&mut self, _id: &str) -> Option<crate::kind::DeviceDesc> {
        None
    }
    fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        let list = self.pads();
        list.into_iter().map(|p| {
            let d = self.describe(&p.path).unwrap_or_else(|| crate::kind::DeviceDesc::named(&p.name));
            let k = crate::kind::classify(&d);
            (p, k)
        }).collect()
    }
}

#[derive(Default)]
pub struct KindCache(HashMap<String, (String, crate::kind::DeviceKind)>);

impl KindCache {
    pub fn kind(&mut self, p: &PadInfo, describe: impl FnOnce() -> Option<crate::kind::DeviceDesc>) -> crate::kind::DeviceKind {
        if let Some((n, k)) = self.0.get(&p.path) {
            if *n == p.name {
                return *k;
            }
        }
        let d = describe().unwrap_or_else(|| crate::kind::DeviceDesc::named(&p.name));
        let k = crate::kind::classify(&d);
        self.0.insert(p.path.clone(), (p.name.clone(), k));
        k
    }
    pub fn get(&self, id: &str) -> Option<crate::kind::DeviceKind> {
        self.0.get(id).map(|(_, k)| *k)
    }
}

pub struct PadsOnly {
    inner: Box<dyn PadSource>,
    kinds: KindCache,
}

impl PadsOnly {
    pub fn new(inner: Box<dyn PadSource>) -> PadsOnly {
        PadsOnly { inner, kinds: KindCache::default() }
    }
    pub fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        let all = self.inner.pads();
        all.into_iter().map(|p| { let inner = &mut self.inner; let k = self.kinds.kind(&p, || inner.describe(&p.path)); (p, k) }).collect()
    }
}

impl PadSource for PadsOnly {
    fn pads(&mut self) -> Vec<PadInfo> {
        PadsOnly::devices(self).into_iter().filter(|(_, k)| k.is_pad()).map(|(p, _)| p).collect()
    }
    fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        PadsOnly::devices(self).into_iter().filter(|(_, k)| k.is_pad()).collect()
    }
    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        let events = self.inner.poll(now);
        let shown: HashSet<String> = self.pads().into_iter().map(|p| p.path).collect();
        events.into_iter().filter(|e| shown.contains(&e.pad)).collect()
    }
    fn node_id(&mut self, id: &str) -> Option<String> {
        self.inner.node_id(id)
    }
    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        self.inner.describe(id)
    }
}

pub fn clean_name(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let skip = usize::from(words.len() > 1 && words[0].eq_ignore_ascii_case(words[1]));
    let n = words[skip..].join(" ");
    if n.is_empty() { "Pad".to_string() } else { n }
}

pub fn label(index: usize, pads: &[PadInfo]) -> String {
    let Some(p) = pads.get(index) else { return "Pad".to_string() };
    let name = clean_name(&p.name);
    let same: Vec<usize> = (0..pads.len()).filter(|&i| clean_name(&pads[i].name) == name).collect();
    if same.len() < 2 {
        return name;
    }
    let nth = same.iter().position(|&i| i == index).unwrap_or(0) + 1;
    format!("{name} ({nth})")
}

#[derive(Default)]
pub struct PadTracker {
    held: HashSet<(String, String)>,
    repeat: Option<(String, String, Instant)>,
    axes: HashMap<(String, &'static str), f32>,
    sent: HashMap<String, (f32, f32)>,
}

impl PadTracker {
    pub fn new() -> PadTracker {
        PadTracker::default()
    }

    pub fn is_held(&self, pad: &str, name: &str) -> bool {
        self.held.contains(&(pad.to_string(), name.to_string()))
    }

    pub fn set(&mut self, pad: &str, name: &str, on: bool, now: Instant, out: &mut Vec<PadEvent>) {
        let key = (pad.to_string(), name.to_string());
        if on && !self.held.contains(&key) {
            self.held.insert(key);
            out.push(PadEvent { pad: pad.into(), name: name.into(), repeat: false });
            if DIRECTIONS.contains(&name) {
                self.repeat = Some((pad.into(), name.into(), now + REPEAT_DELAY));
            }
        } else if !on && self.held.remove(&key) && self.repeat.as_ref().is_some_and(|(p, n, _)| p == pad && n == name) {
            self.repeat = None;
        }
    }

    pub fn axis(&mut self, pad: &str, axis: &'static str, value: f32, now: Instant, out: &mut Vec<PadEvent>) {
        self.axes.insert((pad.to_string(), axis), value);
        let get = |t: &PadTracker, a: &'static str| t.axes.get(&(pad.to_string(), a)).copied().unwrap_or(0.0);
        for (neg, pos, hat, stick) in [("left", "right", "hatx", "lx"), ("up", "down", "haty", "ly")] {
            for (name, sign) in [(neg, -1.0f32), (pos, 1.0)] {
                let (h, s) = (get(self, hat), get(self, stick));
                let limit = if self.is_held(pad, name) { STICK_OFF } else { STICK_ON };
                let on = sign * h > 0.5 || sign * s > limit;
                self.set(pad, name, on, now, out);
            }
        }
    }

    pub fn stick_vector(&mut self, pad: &str, axis: &str, value: f32, out: &mut Vec<PadEvent>) {
        let get = |t: &PadTracker, a: &'static str| t.axes.get(&(pad.to_string(), a)).copied().unwrap_or(0.0);
        let cur = match axis {
            "lx" => (value, get(self, "ly")),
            "ly" => (get(self, "lx"), value),
            _ => return,
        };
        let sent = self.sent.get(pad).copied().unwrap_or((0.0, 0.0));
        let rest = cur.0.abs().max(cur.1.abs()) < 0.05;
        if (rest && sent != (0.0, 0.0)) || (!rest && (cur.0 - sent.0).abs().max((cur.1 - sent.1).abs()) > 0.04) {
            let v = if rest { (0.0, 0.0) } else { cur };
            self.sent.insert(pad.to_string(), v);
            out.push(stick_event(pad, v.0, v.1));
        }
    }

    pub fn tick(&mut self, now: Instant, out: &mut Vec<PadEvent>) {
        if let Some((pad, name, due)) = self.repeat.clone() {
            if !self.held.contains(&(pad.clone(), name.clone())) {
                self.repeat = None;
            } else if now >= due {
                out.push(PadEvent { pad: pad.clone(), name: name.clone(), repeat: true });
                self.repeat = Some((pad, name, now + REPEAT_EVERY));
            }
        }
    }
}

#[derive(Default)]
pub struct InjectedPads {
    pads: Vec<PadInfo>,
    queue: VecDeque<PadEvent>,
    tracker: PadTracker,
    nodes: HashMap<String, String>,
    descs: HashMap<String, crate::kind::DeviceDesc>,
}

impl InjectedPads {
    pub fn new() -> InjectedPads {
        InjectedPads::default()
    }

    pub fn plug(&mut self, path: &str, name: &str) {
        if !self.pads.iter().any(|p| p.path == path) {
            self.pads.push(PadInfo { path: path.into(), name: name.into() });
        }
    }

    pub fn unplug(&mut self, path: &str) {
        self.pads.retain(|p| p.path != path);
    }

    pub fn plug_desc(&mut self, path: &str, desc: crate::kind::DeviceDesc) {
        self.plug(path, &desc.name.clone());
        self.descs.insert(path.into(), desc);
    }

    pub fn set_node(&mut self, path: &str, node: &str) {
        self.nodes.insert(path.into(), node.into());
    }

    pub fn press(&mut self, path: &str, name: &str) {
        self.queue.push_back(PadEvent { pad: path.into(), name: name.into(), repeat: false });
    }

    pub fn hold(&mut self, path: &str, name: &str, now: Instant) {
        let mut out = vec![];
        self.tracker.set(path, name, true, now, &mut out);
        self.queue.extend(out);
    }

    pub fn release(&mut self, path: &str, name: &str, now: Instant) {
        let mut out = vec![];
        self.tracker.set(path, name, false, now, &mut out);
        self.queue.extend(out);
    }

    pub fn stick(&mut self, path: &str, x: f32, y: f32) {
        self.queue.push_back(stick_event(path, x, y));
    }
}

impl PadSource for InjectedPads {
    fn node_id(&mut self, id: &str) -> Option<String> {
        self.pads.iter().any(|p| p.path == id).then(|| self.nodes.get(id).cloned()).flatten()
    }
    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        self.descs.get(id).cloned()
    }
    fn pads(&mut self) -> Vec<PadInfo> {
        self.pads.clone()
    }
    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        let mut out: Vec<PadEvent> = self.queue.drain(..).collect();
        self.tracker.tick(now, &mut out);
        out
    }
}

pub const JOY_BUTTONS: [(u16, &str); 12] = [
    (288, "a"), (289, "b"), (290, "y"), (291, "x"), (292, "lb"), (293, "rb"),
    (294, "lt"), (295, "rt"), (296, "back"), (297, "start"), (298, "ls"), (299, "rs"),
];

pub fn joy_button_name(raw: u32) -> &'static str {
    if raw >> 16 != 1 {
        return "button";
    }
    let code = (raw & 0xffff) as u16;
    JOY_BUTTONS.iter().find(|(c, _)| *c == code).map_or("button", |(_, n)| n)
}

pub fn joy_axis_name(raw: u32) -> Option<&'static str> {
    if raw >> 16 != 3 {
        return None;
    }
    match raw & 0xffff {
        0x00 => Some("lx"),
        0x01 => Some("ly"),
        0x10 => Some("hatx"),
        0x11 => Some("haty"),
        _ => None,
    }
}

pub struct Sources(pub Vec<Box<dyn PadSource>>);

impl PadSource for Sources {
    fn node_id(&mut self, id: &str) -> Option<String> {
        self.0.iter_mut().find_map(|s| s.node_id(id))
    }
    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        self.0.iter_mut().find_map(|s| s.describe(id))
    }
    fn pads(&mut self) -> Vec<PadInfo> {
        self.0.iter_mut().flat_map(|s| s.pads()).collect()
    }
    fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        self.0.iter_mut().flat_map(|s| s.devices()).collect()
    }
    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        self.0.iter_mut().flat_map(|s| s.poll(now)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button { A, B, X, Y, Lb, Rb, Lt, Rt, Back, Start, Guide, Ls, Rs, Up, Down, Left, Right }

impl Button {
    pub const ALL: [Button; 17] = [Button::A, Button::B, Button::X, Button::Y, Button::Lb, Button::Rb, Button::Lt, Button::Rt, Button::Back, Button::Start, Button::Guide, Button::Ls, Button::Rs, Button::Up, Button::Down, Button::Left, Button::Right];
    pub fn name(self) -> &'static str {
        match self {
            Button::A => "a", Button::B => "b", Button::X => "x", Button::Y => "y", Button::Lb => "lb", Button::Rb => "rb",
            Button::Lt => "lt", Button::Rt => "rt", Button::Back => "back", Button::Start => "start", Button::Guide => "guide",
            Button::Ls => "ls", Button::Rs => "rs", Button::Up => "up", Button::Down => "down", Button::Left => "left", Button::Right => "right",
        }
    }
    pub fn from_name(n: &str) -> Option<Button> {
        Button::ALL.iter().copied().find(|b| b.name() == n)
    }
    pub fn dir(self) -> Option<(i32, i32)> {
        match self {
            Button::Up => Some((0, -1)), Button::Down => Some((0, 1)), Button::Left => Some((-1, 0)), Button::Right => Some((1, 0)),
            _ => None,
        }
    }
}

impl PadEvent {
    pub fn button(&self) -> Option<Button> {
        Button::from_name(&self.name)
    }
}

pub struct GilrsPads {
    g: Option<gilrs::Gilrs>,
    #[cfg(any(windows, target_os = "macos"))]
    sdl: Option<crate::sdl::SdlPads>,
    tracker: PadTracker,
    pick_stick: bool,
    rs: HashMap<String, ((f32, f32), (f32, f32))>,
    all: bool,
    kinds: KindCache,
}

impl Default for GilrsPads {
    fn default() -> Self {
        GilrsPads::new()
    }
}

fn button_name(b: gilrs::Button) -> Option<&'static str> {
    use gilrs::Button::*;
    Some(match b {
        South => "a",
        East => "b",
        West => "x",
        North => "y",
        LeftTrigger => "lb",
        RightTrigger => "rb",
        LeftTrigger2 => "lt",
        RightTrigger2 => "rt",
        Select => "back",
        Start => "start",
        Mode => "guide",
        LeftThumb => "ls",
        RightThumb => "rs",
        DPadUp => "up",
        DPadDown => "down",
        DPadLeft => "left",
        DPadRight => "right",
        Unknown => "button",
        _ => return None,
    })
}

impl GilrsPads {
    pub fn new() -> GilrsPads {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = crate::sdl::SdlPads::new() {
            return GilrsPads { g: None, sdl: Some(p), tracker: PadTracker::new(), pick_stick: false, rs: HashMap::new(), all: false, kinds: KindCache::default() };
        }
        GilrsPads { g: gilrs::Gilrs::new().ok(), #[cfg(any(windows, target_os = "macos"))] sdl: None, tracker: PadTracker::new(), pick_stick: false, rs: HashMap::new(), all: false, kinds: KindCache::default() }
    }

    pub fn with_non_pads(mut self) -> GilrsPads {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { p.set_all(true); }
        self.all = true;
        self
    }

    fn all_devices(&self) -> Vec<PadInfo> {
        let Some(g) = &self.g else { return vec![] };
        let mut v: Vec<PadInfo> = g.gamepads().filter(|(_, p)| p.is_connected()).map(|(id, p)| PadInfo { path: format!("gilrs:{}", usize::from(id)), name: p.name().to_string() }).collect();
        v.sort_by(|a, b| a.path.len().cmp(&b.path.len()).then(a.path.cmp(&b.path)));
        v
    }

    pub fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { let all = self.all; p.set_all(true); let v = p.devices(); p.set_all(all); return v; }
        let all = self.all_devices();
        all.into_iter().map(|p| { let k = self.kind_of(&p); (p, k) }).collect()
    }

    fn kind_of(&mut self, p: &PadInfo) -> crate::kind::DeviceKind {
        let GilrsPads { g, kinds, .. } = self;
        kinds.kind(p, || gilrs_desc(g.as_ref()?, &p.path))
    }

    pub fn with_pick_stick(mut self) -> GilrsPads {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { p.set_pick_stick(true); }
        self.pick_stick = true;
        self
    }

    pub fn with_right_stick(self) -> GilrsPads {
        self.with_pick_stick()
    }
}

impl PadSource for GilrsPads {
    #[cfg(target_os = "linux")]
    fn node_id(&mut self, id: &str) -> Option<String> {
        use gilrs::LinuxGamepadExt;
        let n: usize = id.strip_prefix("gilrs:")?.parse().ok()?;
        let g = self.g.as_ref()?;
        let (_, pad) = g.gamepads().find(|(gid, p)| usize::from(*gid) == n && p.is_connected())?;
        let node = pad.devpath().to_path_buf();
        if node.as_os_str().is_empty() {
            return None;
        }
        Some(crate::evdev::seat_id(&node, &crate::evdev::by_id_ids(std::path::Path::new(crate::evdev::BY_ID_DIR))))
    }

    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { return p.describe(id); }
        gilrs_desc(self.g.as_ref()?, id)
    }

    fn pads(&mut self) -> Vec<PadInfo> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { return p.pads(); }
        if self.all {
            return self.all_devices();
        }
        GilrsPads::devices(self).into_iter().filter(|(_, k)| k.is_pad()).map(|(p, _)| p).collect()
    }

    fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { return p.devices(); }
        let all = self.all;
        GilrsPads::devices(self).into_iter().filter(|(_, k)| all || k.is_pad()).collect()
    }

    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(p) = self.sdl.as_mut() { return p.poll(now); }
        let out = self.poll_all(now);
        if self.all {
            return out;
        }
        let shown: HashSet<String> = self.pads().into_iter().map(|p| p.path).collect();
        out.into_iter().filter(|e| shown.contains(&e.pad)).collect()
    }
}

fn gilrs_desc(g: &gilrs::Gilrs, id: &str) -> Option<crate::kind::DeviceDesc> {
    let n: usize = id.strip_prefix("gilrs:")?.parse().ok()?;
    let (_, pad) = g.gamepads().find(|(gid, _)| usize::from(*gid) == n)?;
    #[cfg(target_os = "linux")]
    let mut d = {
        use gilrs::LinuxGamepadExt;
        crate::kind::desc_of_node(std::path::Path::new("/sys"), pad.devpath()).unwrap_or_default()
    };
    #[cfg(not(target_os = "linux"))]
    let mut d = crate::kind::DeviceDesc::default();
    d.name = pad.name().to_string();
    d.vendor = d.vendor.or(pad.vendor_id());
    d.product = d.product.or(pad.product_id());
    d.sdl_mapping = pad.mapping_source() == gilrs::MappingSource::SdlMappings;
    Some(d)
}

impl GilrsPads {
    fn poll_all(&mut self, now: Instant) -> Vec<PadEvent> {
        let mut out = vec![];
        if let Some(g) = &mut self.g {
            while let Some(ev) = g.next_event() {
                let pad = format!("gilrs:{}", usize::from(ev.id));
                match ev.event {
                    gilrs::EventType::ButtonPressed(b, code) => {
                        if let Some(n) = button_name(b).map(|n| if n == "button" { joy_button_name(code.into_u32()) } else { n }) {
                            self.tracker.set(&pad, n, true, now, &mut out);
                        }
                    }
                    gilrs::EventType::ButtonReleased(b, code) => {
                        if let Some(n) = button_name(b).map(|n| if n == "button" { joy_button_name(code.into_u32()) } else { n }) {
                            self.tracker.set(&pad, n, false, now, &mut out);
                        }
                    }
                    gilrs::EventType::AxisChanged(a, v, code) => match a {
                        gilrs::Axis::LeftStickX | gilrs::Axis::LeftStickY => {
                            let x = a == gilrs::Axis::LeftStickX;
                            let v = if x { v } else { -v };
                            if self.pick_stick {
                                let e = self.rs.entry(pad.clone()).or_default();
                                if x { e.0 .0 = v } else { e.0 .1 = v }
                                let (cur, sent) = *e;
                                let rest = cur.0.abs().max(cur.1.abs()) < 0.05 && sent != (0.0, 0.0);
                                if rest || (cur.0 - sent.0).abs().max((cur.1 - sent.1).abs()) > 0.04 {
                                    e.1 = if rest { (0.0, 0.0) } else { cur };
                                    out.push(stick_event(&pad, e.1 .0, e.1 .1));
                                }
                            }
                            self.tracker.axis(&pad, if x { "lx" } else { "ly" }, v, now, &mut out);
                        }
                        gilrs::Axis::DPadX => self.tracker.axis(&pad, "hatx", v, now, &mut out),
                        gilrs::Axis::DPadY => self.tracker.axis(&pad, "haty", -v, now, &mut out),
                        gilrs::Axis::Unknown => {
                            if let Some(axis) = joy_axis_name(code.into_u32()) {
                                self.tracker.axis(&pad, axis, v, now, &mut out);
                            }
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        self.tracker.tick(now, &mut out);
        out
    }
}

pub type OwnedNames = std::rc::Rc<std::cell::RefCell<HashSet<String>>>;

pub fn evdev_owns(caps: &crate::evdev::Caps) -> bool {
    use crate::evdev::*;
    let has = |lo: u16, hi: u16| caps.keys.iter().any(|c| (lo..hi).contains(c));
    caps.class().is_some() && (has(BTN_JOYSTICK, BTN_JOYSTICK + 16) || has(BTN_WHEEL, BTN_WHEEL + 16) || caps.abs.iter().any(|a| a.code == ABS_WHEEL))
}

struct EvSeat {
    id: String,
    wheel: bool,
    dev: crate::evdev::Evdev,
}

pub struct EvdevPads {
    dir: Option<std::path::PathBuf>,
    by_id: std::path::PathBuf,
    seats: Vec<EvSeat>,
    rejected: HashSet<std::path::PathBuf>,
    last_scan: Option<Instant>,
    tracker: PadTracker,
    owned: OwnedNames,
}

impl Default for EvdevPads {
    fn default() -> Self {
        EvdevPads::new()
    }
}

impl EvdevPads {
    pub fn new() -> EvdevPads {
        EvdevPads::in_dirs(std::path::Path::new("/dev/input"), std::path::Path::new(crate::evdev::BY_ID_DIR))
    }

    pub fn in_dirs(dir: &std::path::Path, by_id: &std::path::Path) -> EvdevPads {
        let mut e = EvdevPads { dir: Some(dir.to_path_buf()), by_id: by_id.to_path_buf(), seats: vec![], rejected: HashSet::new(), last_scan: None, tracker: PadTracker::new(), owned: OwnedNames::default() };
        e.rescan(Instant::now());
        e
    }

    pub fn from_devices(devs: Vec<(String, crate::evdev::Caps, Box<dyn std::io::Read>)>) -> EvdevPads {
        Self::from_devices_with(devs.into_iter().map(|(i, c, r)| (i, c, r, None)).collect())
    }
    pub fn from_devices_with(devs: Vec<(String, crate::evdev::Caps, Box<dyn std::io::Read>, Option<crate::evdev::SnapshotFn>)>) -> EvdevPads {
        let mut e = EvdevPads { dir: None, by_id: std::path::PathBuf::new(), seats: vec![], rejected: HashSet::new(), last_scan: None, tracker: PadTracker::new(), owned: OwnedNames::default() };
        for (id, caps, r, snap) in devs {
            if !evdev_owns(&caps) {
                continue;
            }
            let path = std::path::PathBuf::from(&id);
            if let Some(mut dev) = crate::evdev::Evdev::from_reader(&path, caps, r) {
                if let Some(f) = snap { dev.set_snapshot(f); }
                e.seats.push(EvSeat { id, wheel: dev.class == crate::evdev::DevClass::Wheel, dev });
            }
        }
        e.publish();
        e
    }

    pub fn owned(&self) -> OwnedNames {
        self.owned.clone()
    }

    fn publish(&mut self) {
        *self.owned.borrow_mut() = self.seats.iter().map(|s| s.dev.caps.name.clone()).collect();
    }

    fn drop_dead(&mut self, now: Instant, out: &mut Vec<PadEvent>) {
        let dead: Vec<String> = self.seats.iter().filter(|s| s.dev.dead).map(|s| s.id.clone()).collect();
        if dead.is_empty() {
            return;
        }
        for id in &dead {
            let held: Vec<String> = self.tracker.held.iter().filter(|(p, _)| p == id).map(|(_, n)| n.clone()).collect();
            for n in held {
                self.tracker.set(id, &n, false, now, out);
            }
            self.tracker.axes.retain(|(p, _), _| p != id);
        }
        self.seats.retain(|s| !s.dev.dead);
        self.publish();
    }

    fn rescan(&mut self, now: Instant) {
        self.last_scan = Some(now);
        let Some(dir) = self.dir.clone() else { return };
        let nodes = crate::evdev::nodes(&dir);
        self.rejected.retain(|p| nodes.contains(p));
        let open: HashSet<std::path::PathBuf> = self.seats.iter().map(|s| s.dev.path.clone()).collect();
        let ids = crate::evdev::by_id_ids(&self.by_id);
        let mut changed = false;
        for n in nodes {
            if open.contains(&n) || self.rejected.contains(&n) {
                continue;
            }
            match crate::evdev::Evdev::open(&n) {
                Some(dev) if evdev_owns(&dev.caps) => {
                    let id = crate::evdev::seat_id(&n, &ids);
                    self.seats.push(EvSeat { id, wheel: dev.class == crate::evdev::DevClass::Wheel, dev });
                    changed = true;
                }
                _ => {
                    self.rejected.insert(n);
                }
            }
        }
        if changed {
            self.seats.sort_by(|a, b| a.id.cmp(&b.id));
            self.publish();
        }
    }
}

impl PadSource for EvdevPads {
    fn pads(&mut self) -> Vec<PadInfo> {
        self.seats.iter().map(|s| PadInfo { path: s.id.clone(), name: s.dev.caps.name.clone() }).collect()
    }

    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        use crate::evdev::{BTN_MISC, EV_ABS, EV_KEY, KEY_CNT};
        let mut out = vec![];
        if self.dir.is_some() && self.last_scan.is_none_or(|t| now.saturating_duration_since(t) >= Duration::from_secs(1)) {
            self.rescan(now);
        }
        for s in &mut self.seats {
            for (ty, code, value) in s.dev.drain_synced() {
                match ty {
                    EV_KEY if (BTN_MISC..KEY_CNT).contains(&code) => {
                        self.tracker.set(&s.id, joy_button_name(1 << 16 | code as u32), value != 0, now, &mut out);
                    }
                    EV_ABS => {
                        let Some(axis) = joy_axis_name(3 << 16 | code as u32) else { continue };
                        if s.wheel && axis == "ly" {
                            continue;
                        }
                        let Some(a) = s.dev.caps.abs.iter().find(|a| a.code == code) else { continue };
                        let v = crate::evdev::scale(value, a.min, a.max) as f32;
                        if !s.wheel {
                            self.tracker.stick_vector(&s.id, axis, v, &mut out);
                        }
                        self.tracker.axis(&s.id, axis, v, now, &mut out);
                    }
                    _ => {}
                }
            }
        }
        self.drop_dead(now, &mut out);
        self.tracker.tick(now, &mut out);
        out
    }
}

pub struct SkipOwned {
    inner: Box<dyn PadSource>,
    owned: OwnedNames,
}

impl SkipOwned {
    pub fn new(inner: Box<dyn PadSource>, owned: OwnedNames) -> SkipOwned {
        SkipOwned { inner, owned }
    }
    fn visible(&mut self) -> Vec<PadInfo> {
        let owned = self.owned.borrow();
        self.inner.pads().into_iter().filter(|p| !owned.contains(&p.name)).collect()
    }
}

impl PadSource for SkipOwned {
    fn node_id(&mut self, id: &str) -> Option<String> {
        self.inner.node_id(id)
    }
    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        self.inner.describe(id)
    }

    fn pads(&mut self) -> Vec<PadInfo> {
        self.visible()
    }
    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        let events = self.inner.poll(now);
        let shown: HashSet<String> = self.visible().into_iter().map(|p| p.path).collect();
        events.into_iter().filter(|e| shown.contains(&e.pad)).collect()
    }
}

pub fn default_sources() -> Sources {
    let evdev = EvdevPads::new();
    let gilrs = SkipOwned::new(Box::new(GilrsPads::new().with_pick_stick()), evdev.owned());
    Sources(vec![Box::new(gilrs), Box::new(evdev)])
}

#[derive(Clone, Default)]
pub struct SharedPads(std::rc::Rc<std::cell::RefCell<InjectedPads>>);

impl SharedPads {
    pub fn new() -> SharedPads {
        SharedPads::default()
    }
    pub fn plug(&self, path: &str, name: &str) {
        self.0.borrow_mut().plug(path, name);
    }
    pub fn unplug(&self, path: &str) {
        self.0.borrow_mut().unplug(path);
    }
    pub fn press(&self, path: &str, name: &str) {
        self.0.borrow_mut().press(path, name);
    }
    pub fn hold(&self, path: &str, name: &str, now: Instant) {
        self.0.borrow_mut().hold(path, name, now);
    }
    pub fn release(&self, path: &str, name: &str, now: Instant) {
        self.0.borrow_mut().release(path, name, now);
    }
    pub fn stick(&self, path: &str, x: f32, y: f32) {
        self.0.borrow_mut().stick(path, x, y);
    }
    pub fn set_node(&self, path: &str, node: &str) {
        self.0.borrow_mut().set_node(path, node);
    }
    pub fn plug_desc(&self, path: &str, desc: crate::kind::DeviceDesc) {
        self.0.borrow_mut().plug_desc(path, desc);
    }
}

impl PadSource for SharedPads {
    fn node_id(&mut self, id: &str) -> Option<String> {
        self.0.borrow_mut().node_id(id)
    }
    fn describe(&mut self, id: &str) -> Option<crate::kind::DeviceDesc> {
        self.0.borrow_mut().describe(id)
    }
    fn pads(&mut self) -> Vec<PadInfo> {
        self.0.borrow_mut().pads()
    }
    fn devices(&mut self) -> Vec<(PadInfo, crate::kind::DeviceKind)> {
        self.0.borrow_mut().devices()
    }
    fn poll(&mut self, now: Instant) -> Vec<PadEvent> {
        self.0.borrow_mut().poll(now)
    }
}

#[cfg(test)]
mod stick_vector_tests {
    use super::*;

    #[test]
    fn the_stick_vector_comes_before_its_directions() {
        let (mut t, now, mut out) = (PadTracker::new(), Instant::now(), vec![]);
        t.stick_vector("j", "lx", 0.9, &mut out);
        t.axis("j", "lx", 0.9, now, &mut out);
        assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["lstick:0.90:0.00", "right"]);
        out.clear();
        t.stick_vector("j", "lx", 0.0, &mut out);
        t.axis("j", "lx", 0.0, now, &mut out);
        assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["lstick:0.00:0.00"]);
        out.clear();
        t.stick_vector("j", "hatx", 1.0, &mut out);
        t.axis("j", "hatx", 1.0, now, &mut out);
        assert_eq!(out.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["right"]);
    }
}
