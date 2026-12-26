// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::evdev::{AbsAxis, Caps, DevClass, Evdev, BTN_JOYSTICK, EV_ABS, EV_KEY};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Axis,
    Pedal,
    Button,
    Lever,
}
impl Kind {
    pub fn axis_only(self) -> bool { matches!(self, Kind::Axis | Kind::Lever) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cmd {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub prompt: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Half { Full, Pos, Neg }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    Axis { dev: usize, code: u16, half: Half },
    Button { dev: usize, code: u16 },
}
impl Src {
    pub fn dev(&self) -> usize { match self { Src::Axis { dev, .. } | Src::Button { dev, .. } => *dev } }
    fn with_dev(self, d: usize) -> Src { match self { Src::Axis { code, half, .. } => Src::Axis { dev: d, code, half }, Src::Button { code, .. } => Src::Button { dev: d, code } } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cal { pub min: f64, pub centre: f64, pub max: f64, pub invert: bool, pub dead: f64 }
impl Default for Cal { fn default() -> Self { Cal { min: -1.0, centre: 0.0, max: 1.0, invert: false, dead: 0.03 } } }
impl Cal {
    pub fn apply(&self, raw: f64) -> f64 {
        let v = if raw >= self.centre {
            let d = self.max - self.centre;
            if d.abs() < 1e-6 { 0.0 } else { (raw - self.centre) / d }
        } else {
            let d = self.centre - self.min;
            if d.abs() < 1e-6 { 0.0 } else { (raw - self.centre) / d }
        }.clamp(-1.0, 1.0);
        if self.invert { -v } else { v }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevRef { pub id: String, pub name: String }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Binds {
    pub devs: Vec<DevRef>,
    pub cal: BTreeMap<(usize, u16), Cal>,
    pub map: BTreeMap<String, Src>,
}

fn half_word(h: Half) -> &'static str { match h { Half::Full => "full", Half::Pos => "pos", Half::Neg => "neg" } }
fn num(v: f64) -> String { let s = format!("{v:.4}"); let s = s.trim_end_matches('0').trim_end_matches('.').to_string(); if s == "-0" { "0".into() } else { s } }
fn code_of(t: &str) -> Option<u16> { if let Some(h) = t.strip_prefix("0x") { u16::from_str_radix(h, 16).ok() } else { t.parse().ok() } }

impl Binds {
    pub fn dev_index(&mut self, id: &str, name: &str) -> usize {
        if let Some(i) = self.devs.iter().position(|d| d.id == id) { return i; }
        self.devs.push(DevRef { id: id.into(), name: name.into() });
        self.devs.len() - 1
    }
    pub fn cal_of(&self, dev: usize, code: u16) -> Cal { self.cal.get(&(dev, code)).copied().unwrap_or_default() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }

    pub fn to_text(&self, title: &str) -> String {
        let mut o = format!("# {title}: the controls set in the launcher (Calibrate axes and assign controls). Format: sgw/rust crates/iq_pad/src/bind.rs\n");
        let used: BTreeSet<usize> = self.map.values().map(|s| s.dev()).chain(self.cal.keys().map(|k| k.0)).collect();
        let mut renum = BTreeMap::new();
        for (k, d) in used.iter().enumerate() {
            if let Some(r) = self.devs.get(*d) { renum.insert(*d, k + 1); o.push_str(&format!("device {} {} {}\n", k + 1, r.id, r.name)); }
        }
        for ((d, code), c) in &self.cal {
            let Some(n) = renum.get(d) else { continue };
            if *c == Cal::default() { continue; }
            o.push_str(&format!("axis {n} 0x{code:02x} min {} centre {} max {} invert {} dead {}\n", num(c.min), num(c.centre), num(c.max), c.invert as u8, num(c.dead)));
        }
        for (cmd, s) in &self.map {
            let Some(n) = renum.get(&s.dev()) else { continue };
            match s {
                Src::Axis { code, half, .. } => o.push_str(&format!("bind {cmd} {n} axis 0x{code:02x} {}\n", half_word(*half))),
                Src::Button { code, .. } => o.push_str(&format!("bind {cmd} {n} button 0x{code:03x}\n")),
            }
        }
        o
    }
    pub fn parse(text: &str) -> Binds {
        let mut b = Binds::default();
        let mut num_of: BTreeMap<usize, usize> = BTreeMap::new();
        for ln in text.lines() {
            let ln = ln.split('#').next().unwrap_or("").trim();
            let w: Vec<&str> = ln.split_whitespace().collect();
            match w.first().copied() {
                Some("device") if w.len() >= 3 => {
                    let Ok(n) = w[1].parse::<usize>() else { continue };
                    let name = w[3..].join(" ");
                    let i = b.dev_index(w[2], &name);
                    num_of.insert(n, i);
                }
                Some("axis") if w.len() >= 3 => {
                    let (Some(d), Some(code)) = (w[1].parse::<usize>().ok().and_then(|n| num_of.get(&n).copied()), code_of(w[2])) else { continue };
                    let mut c = Cal::default();
                    let mut k = 3;
                    while k + 1 < w.len() {
                        let v: f64 = w[k + 1].parse().unwrap_or(f64::NAN);
                        if v.is_finite() {
                            match w[k] { "min" => c.min = v, "centre" | "center" => c.centre = v, "max" => c.max = v, "invert" => c.invert = v != 0.0, "dead" => c.dead = v.clamp(0.0, 0.5), _ => {} }
                        }
                        k += 2;
                    }
                    b.cal.insert((d, code), c);
                }
                Some("bind") if w.len() >= 5 => {
                    let (Some(d), Some(code)) = (w[2].parse::<usize>().ok().and_then(|n| num_of.get(&n).copied()), code_of(w[4])) else { continue };
                    let s = match w[3] {
                        "axis" => Src::Axis { dev: d, code, half: match w.get(5).copied() { Some("pos") => Half::Pos, Some("neg") => Half::Neg, _ => Half::Full } },
                        "button" => Src::Button { dev: d, code },
                        _ => continue,
                    };
                    b.map.insert(w[1].to_string(), s);
                }
                _ => {}
            }
        }
        b
    }
    pub fn load(path: &Path) -> Option<Binds> { std::fs::read_to_string(path).ok().map(|t| Binds::parse(&t)) }
    pub fn save(&self, path: &Path, title: &str) -> std::io::Result<()> {
        if let Some(d) = path.parent() { std::fs::create_dir_all(d)?; }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, self.to_text(title))?;
        std::fs::rename(&tmp, path)
    }

    pub fn assign(&mut self, cmd: &str, live: &Live, src: Src, invert: Option<bool>) {
        let d = self.dev_index(&live.id, &live.name);
        let s = src.with_dev(d);
        if let (Src::Axis { code, .. }, Some(inv)) = (s, invert) {
            let mut c = self.cal_of(d, code);
            c.invert = inv;
            self.cal.insert((d, code), c);
        }
        self.map.insert(cmd.to_string(), s);
    }

    pub fn slots(&self, lives: &[Live]) -> Vec<Option<usize>> {
        let mut taken = BTreeSet::new();
        let mut out: Vec<Option<usize>> = self.devs.iter().map(|d| {
            let i = lives.iter().position(|l| l.id == d.id && (d.name.is_empty() || l.name.is_empty() || l.name == d.name));
            if let Some(i) = i { taken.insert(i); }
            i
        }).collect();
        for (k, d) in self.devs.iter().enumerate() {
            if out[k].is_some() { continue; }
            if let Some(i) = lives.iter().enumerate().position(|(i, l)| l.name == d.name && !taken.contains(&i)) { taken.insert(i); out[k] = Some(i); }
        }
        out
    }

    pub fn read(&self, cmd: &Cmd, slots: &[Option<usize>], lives: &[Live]) -> f64 {
        let Some(s) = self.map.get(cmd.id) else { return 0.0 };
        let Some(l) = slots.get(s.dev()).copied().flatten().and_then(|i| lives.get(i)) else { return 0.0 };
        self.value_of(cmd.kind, s, l)
    }
    pub fn problem(&self, cmds: &[Cmd], required: &[&str], present: &dyn Fn(&DevRef) -> bool) -> Option<String> {
        let label = |id: &str| cmds.iter().find(|c| c.id == id).map_or(id.to_string(), |c| c.label.to_string());
        for id in required {
            if !self.map.contains_key(*id) { return Some(format!("{} has no control", label(id))); }
        }
        let mut centred: BTreeMap<(usize, u16), &str> = BTreeMap::new();
        for c in cmds {
            let Some(s) = self.map.get(c.id) else { continue };
            let Some(d) = self.devs.get(s.dev()) else { return Some(format!("{} names no controller", c.label)); };
            if required.contains(&c.id) && !present(d) { return Some(format!("the controller of {} is not plugged in", c.label)); }
            match *s {
                Src::Button { .. } if c.kind.axis_only() => return Some(format!("{} is on a button, not an axis", c.label)),
                Src::Axis { dev, code, half } => {
                    if c.kind == Kind::Axis && half == Half::Full {
                        if let Some(o) = centred.insert((dev, code), c.label) { return Some(format!("{o} and {} are on the same axis", c.label)); }
                    }
                    let k = self.cal_of(dev, code);
                    if !(k.max - k.min >= 0.2 && k.centre >= k.min && k.centre <= k.max) {
                        return Some(format!("the calibration of {} is not usable (calibrate its axis again)", c.label));
                    }
                }
                _ => {}
            }
        }
        None
    }

    pub fn value_of(&self, kind: Kind, src: &Src, live: &Live) -> f64 {
        match *src {
            Src::Button { code, .. } => live.pressed(code) as i32 as f64,
            Src::Axis { dev, code, half } => {
                let c = self.cal_of(dev, code);
                let v = c.apply(live.axis(code).unwrap_or(c.centre));
                let dz = |x: f64| if x.abs() <= c.dead { 0.0 } else { x.signum() * (x.abs() - c.dead) / (1.0 - c.dead).max(1e-6) };
                match (half, kind) {
                    (Half::Full, Kind::Axis) => dz(v),
                    (Half::Full, _) => {
                        let u = (v + 1.0) / 2.0;
                        let u = if u <= c.dead { 0.0 } else { (u - c.dead) / (1.0 - c.dead).max(1e-6) };
                        if kind == Kind::Button { (u > 0.5) as i32 as f64 } else { u.clamp(0.0, 1.0) }
                    }
                    (Half::Pos, k) | (Half::Neg, k) => {
                        let u = dz(if half == Half::Pos { v.max(0.0) } else { (-v).max(0.0) });
                        if k == Kind::Button { (u > 0.5) as i32 as f64 } else { u }
                    }
                }
            }
        }
    }
}

pub struct Live {
    pub id: String,
    pub name: String,
    pub class: DevClass,
    pub axes: Vec<AbsAxis>,
    pub buttons: Vec<u16>,
    vals: BTreeMap<u16, f64>,
    down: BTreeSet<u16>,
    pub rest: BTreeMap<u16, f64>,
    dev: Evdev,
}

impl Live {
    pub fn new(id: String, dev: Evdev) -> Live {
        let axes = dev.caps.abs.clone();
        let buttons = dev.caps.buttons();
        let vals: BTreeMap<u16, f64> = axes.iter().map(|a| (a.code, crate::evdev::scale(a.value, a.min, a.max))).collect();
        let down: BTreeSet<u16> = buttons.iter().zip(dev.state.buttons.iter()).filter(|(_, v)| **v != 0).map(|(c, _)| *c).collect();
        Live { id, name: dev.caps.name.clone(), class: dev.class, rest: vals.clone(), axes, buttons, vals, down, dev }
    }
    pub fn poll(&mut self) -> bool {
        if self.dev.dead { return false; }
        let mut changed = false;
        for (t, c, v) in self.dev.drain_synced() {
            match t {
                EV_ABS => if let Some(a) = self.axes.iter().find(|a| a.code == c) { self.vals.insert(c, crate::evdev::scale(v, a.min, a.max)); changed = true; },
                EV_KEY => { if v != 0 { self.down.insert(c); } else { self.down.remove(&c); } changed = true; }
                _ => {}
            }
        }
        changed
    }
    pub fn axis(&self, code: u16) -> Option<f64> { self.vals.get(&code).copied() }
    pub fn pressed(&self, code: u16) -> bool { self.down.contains(&code) }
    pub fn held(&self) -> Vec<u16> { self.down.iter().copied().collect() }
    pub fn set_axis(&mut self, code: u16, v: f64) { self.vals.insert(code, v); }
    pub fn set_button(&mut self, code: u16, down: bool) { if down { self.down.insert(code); } else { self.down.remove(&code); } }
    pub fn axis_number(&self, code: u16) -> usize { self.axes.iter().position(|a| a.code == code).map_or(0, |i| i + 1) }
    pub fn button_number(&self, code: u16) -> usize { self.buttons.iter().position(|b| *b == code).map_or(0, |i| i + 1) }
}

pub fn kind_word(class: DevClass, name: &str, naxes: usize, nbuttons: usize) -> &'static str {
    let lo = name.to_lowercase();
    match class {
        DevClass::Pad => "Gamepad",
        DevClass::Wheel => "Wheel",
        _ if lo.contains("rudder") => "Rudder pedals",
        _ if lo.contains("pedal") => "Pedals",
        _ if lo.contains("throttle") || lo.contains("quadrant") => "Throttle",
        _ if lo.contains("shifter") || (naxes == 0 && nbuttons > 0) => "Shifter / buttons",
        DevClass::Stick => "Joystick",
        DevClass::Unknown => if nbuttons == 0 { "Pedals" } else { "Controller" },
    }
}

pub fn device_labels(lives: &[Live]) -> Vec<String> {
    let words: Vec<&str> = lives.iter().map(|l| kind_word(l.class, &l.name, l.axes.len(), l.buttons.len())).collect();
    words.iter().enumerate().map(|(i, w)| {
        let n = words.iter().filter(|x| *x == w).count();
        if n > 1 { format!("{w} {}", words[..=i].iter().filter(|x| *x == w).count()) } else { w.to_string() }
    }).collect()
}

pub fn axis_name(live: &Live, code: u16) -> String {
    let nm = match code { 0 => "X", 1 => "Y", 2 => "Z", 3 => "RX", 4 => "RY", 5 => "RZ", 6 => "throttle", 7 => "rudder", 8 => "wheel", 9 => "gas", 10 => "brake",
        0x10 => "hat left-right", 0x11 => "hat up-down", 0x12 => "hat 2 left-right", 0x13 => "hat 2 up-down", 0x14 => "hat 3 left-right", 0x15 => "hat 3 up-down", 0x16 => "hat 4 left-right", 0x17 => "hat 4 up-down", _ => "" };
    if nm.is_empty() { format!("axis {}", live.axis_number(code)) } else { format!("axis {} ({nm})", live.axis_number(code)) }
}
pub fn button_name(live: &Live, code: u16) -> String {
    let pad = match code { 0x130 => "A", 0x131 => "B", 0x133 => "X", 0x134 => "Y", 0x136 => "LB", 0x137 => "RB", 0x138 => "LT", 0x139 => "RT", 0x13a => "Back", 0x13b => "Start", 0x13c => "Guide", 0x13d => "L3", 0x13e => "R3", _ => "" };
    if live.class == DevClass::Pad && !pad.is_empty() { format!("button {pad}") } else { format!("button {}", live.button_number(code)) }
}
fn half_text(code: u16, half: Half) -> &'static str {
    let hat = (0x10..=0x17).contains(&code);
    match (half, hat, code % 2 == 0) {
        (Half::Full, _, _) => "",
        (Half::Pos, true, true) => " right",
        (Half::Neg, true, true) => " left",
        (Half::Pos, true, false) => " down",
        (Half::Neg, true, false) => " up",
        (Half::Pos, false, _) => " (+ half)",
        (Half::Neg, false, _) => " (- half)",
    }
}
pub fn src_text(src: &Src, live: &Live, label: &str) -> String {
    match *src {
        Src::Axis { code, half, .. } => format!("{label}: {}{}", axis_name(live, code), half_text(code, half)),
        Src::Button { code, .. } => format!("{label}: {}", button_name(live, code)),
    }
}

pub fn test_pads(list: &Path) -> Vec<(String, Evdev)> {
    let text = std::fs::read_to_string(list).unwrap_or_default();
    text.lines().filter_map(|l| {
        let mut f = l.split('\t');
        let (id, name, events) = (f.next()?.trim(), f.next()?.trim(), f.next()?.trim());
        let ax = |code: u16, min: i32, max: i32, value: i32| AbsAxis { code, min, max, value };
        let caps = match f.next().map(str::trim).unwrap_or("") {
            "pad" => Caps { name: name.into(), abs: vec![ax(0, -32768, 32767, 0), ax(1, -32768, 32767, 0), ax(2, 0, 255, 0), ax(3, -32768, 32767, 0), ax(4, -32768, 32767, 0), ax(5, 0, 255, 0), ax(16, -1, 1, 0), ax(17, -1, 1, 0)],
                            keys: vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e], ff: true },
            "wheel" => Caps { name: name.into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 255, 255), ax(2, 0, 255, 255), ax(5, 0, 255, 255)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: true },
            "pedals" => Caps { name: name.into(), abs: vec![ax(9, 0, 255, 0), ax(10, 0, 255, 0)], keys: vec![BTN_JOYSTICK], ff: false },
            "shifter" => Caps { name: name.into(), abs: vec![], keys: (0..8).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
            "throttle" => Caps { name: name.into(), abs: vec![ax(6, 0, 1023, 1023), ax(7, 0, 1023, 512)], keys: (0..4).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
            "stick3d" => Caps { name: name.into(), abs: stick3d_axes(), keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
            _ => Caps { name: name.into(), abs: [0u16, 1].iter().map(|&code| AbsAxis { code, min: 0, max: 1023, value: 512 }).collect(), keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
        };
        let reader = std::fs::File::open(events).ok()?;
        let d = Evdev::from_reader_any(Path::new(id), caps, Box::new(reader))?;
        Some((id.to_string(), d))
    }).collect()
}

pub fn stick3d_axes() -> Vec<AbsAxis> {
    let ax = |code: u16, min: i32, max: i32, value: i32| AbsAxis { code, min, max, value };
    vec![ax(0, 0, 1023, 509), ax(1, 0, 1023, 531), ax(5, 0, 255, 120), ax(6, 0, 255, 140), ax(0x10, -1, 1, 0), ax(0x11, -1, 1, 0)]
}

pub fn open_all(dir: &Path, test_envs: &[&str]) -> Vec<Live> {
    for e in test_envs {
        if let Some(f) = std::env::var_os(e).filter(|f| !f.is_empty()) {
            return test_pads(Path::new(&f)).into_iter().map(|(id, d)| Live::new(id, d)).collect();
        }
    }
    let by_id = crate::evdev::by_id_ids(Path::new(crate::evdev::BY_ID_DIR));
    crate::evdev::scan_any(dir).into_iter().map(|d| (crate::evdev::seat_id(&d.path, &by_id), d)).map(|(id, d)| Live::new(id, d)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Captured { pub live: usize, pub src: Src, pub invert: Option<bool> }

#[derive(Clone, Debug, Default)]
pub struct Capture {
    base: Vec<(BTreeMap<u16, f64>, BTreeSet<u16>)>,
    pub ticks: u32,
    spread: Vec<BTreeMap<u16, (f64, f64)>>,
    chatter: Vec<BTreeSet<u16>>,
    still: Vec<BTreeMap<u16, (f64, u32)>>,
    parked: Vec<BTreeMap<u16, f64>>,
    lead: Option<(usize, u16, u32)>,
}

pub const MOVE: f64 = 0.6;
pub const ARM_TICKS: u32 = 6;
pub const RESTLESS: f64 = 0.3;
pub const PARK_TICKS: u32 = 10;
pub const PARK_TOL: f64 = 0.03;
pub const SMALL_MOVE: f64 = 0.3;
pub const SMALL_HOLD: u32 = 8;

impl Capture {
    pub fn new(lives: &[Live]) -> Capture {
        Capture { base: lives.iter().map(|l| (l.vals.clone(), l.down.clone())).collect(), ticks: 0,
                  spread: lives.iter().map(|l| l.vals.iter().map(|(c, v)| (*c, (*v, *v))).collect()).collect(), chatter: vec![BTreeSet::new(); lives.len()],
                  still: vec![BTreeMap::new(); lives.len()], parked: vec![BTreeMap::new(); lives.len()], lead: None }
    }
    fn park(&mut self, lives: &[Live]) {
        self.still.resize(lives.len(), BTreeMap::new());
        self.parked.resize(lives.len(), BTreeMap::new());
        for (i, l) in lives.iter().enumerate() {
            for (c, v) in &l.vals {
                let e = self.still[i].entry(*c).or_insert((*v, 0));
                if (v - e.0).abs() <= PARK_TOL { e.1 += 1; } else { *e = (*v, 0); }
                let settled = e.1 >= PARK_TICKS;
                let restless = self.spread.get(i).and_then(|m| m.get(c)).is_some_and(|(lo, hi)| hi - lo > RESTLESS);
                if restless && settled && !self.parked[i].contains_key(c) {
                    self.parked[i].insert(*c, *v);
                }
            }
        }
    }
    pub fn new_button(&self, lives: &[Live]) -> bool {
        lives.iter().enumerate().zip(self.base.iter()).any(|((i, l), (_, down))| l.down.iter().any(|c| !down.contains(c) && !self.chatters(i, *c)))
    }
    fn chatters(&self, live: usize, code: u16) -> bool { self.chatter.get(live).is_some_and(|s| s.contains(&code)) }
    fn restless(&self, live: usize, code: u16) -> bool {
        !self.parked.get(live).is_some_and(|m| m.contains_key(&code)) && self.spread.get(live).and_then(|m| m.get(&code)).is_some_and(|(lo, hi)| hi - lo > RESTLESS)
    }
    pub fn step(&mut self, lives: &[Live], kind: Kind) -> Option<Captured> {
        self.ticks += 1;
        if self.ticks <= ARM_TICKS {
            let mut spread = std::mem::take(&mut self.spread);
            let mut chatter = std::mem::take(&mut self.chatter);
            spread.resize(lives.len(), BTreeMap::new());
            chatter.resize(lives.len(), BTreeSet::new());
            for (i, l) in lives.iter().enumerate() {
                for (c, v) in &l.vals {
                    let e = spread[i].entry(*c).or_insert((*v, *v));
                    e.0 = e.0.min(*v);
                    e.1 = e.1.max(*v);
                }
                if let Some((_, was)) = self.base.get(i) {
                    for c in l.down.difference(was) { chatter[i].insert(*c); }
                }
            }
            let still = std::mem::take(&mut self.still);
            *self = Capture { base: lives.iter().map(|l| (l.vals.clone(), l.down.clone())).collect(), ticks: self.ticks, spread, chatter, still, parked: vec![BTreeMap::new(); lives.len()], lead: None };
            self.park(lives);
            return None;
        }
        self.park(lives);
        for (i, l) in lives.iter().enumerate() {
            let Some((_, down)) = self.base.get(i) else { continue };
            if !kind.axis_only() {
                if let Some(c) = l.down.iter().find(|c| !down.contains(c) && !self.chatters(i, **c)) { return Some(Captured { live: i, src: Src::Button { dev: 0, code: *c }, invert: None }); }
            }
        }
        let mut best: Option<(f64, usize, u16, f64, f64, f64)> = None;
        let mut second = 0.0f64;
        for (i, l) in lives.iter().enumerate() {
            let Some((vals, _)) = self.base.get(i) else { continue };
            for a in &l.axes {
                let (Some(v), Some(b0)) = (l.vals.get(&a.code), vals.get(&a.code)) else { continue };
                if self.restless(i, a.code) { continue; }
                let b = self.parked.get(i).and_then(|m| m.get(&a.code)).unwrap_or(b0);
                let rest = l.rest.get(&a.code).copied().unwrap_or(*b);
                let moved = (v - b).abs().min((v - rest).abs());
                if best.is_some_and(|x| x.0 >= moved) { second = second.max(moved); continue; }
                if let Some(x) = best { second = second.max(x.0); }
                best = Some((moved, i, a.code, *v, *b, rest));
            }
        }
        let (moved, i, code, v, b, rest) = best?;
        if moved < MOVE {
            let alone = moved >= SMALL_MOVE && second < moved * 0.5;
            let n = match self.lead { Some((li, lc, n)) if alone && li == i && lc == code => n + 1, _ if alone => 1, _ => 0 };
            self.lead = (n > 0).then_some((i, code, n));
            if n < SMALL_HOLD { return None; }
        }
        let up = v > b;
        let hat = (0x10..=0x17).contains(&code);
        let at_end = rest.abs() >= 0.8;
        let (half, invert) = match kind {
            Kind::Axis => (Half::Full, Some(!up)),
            Kind::Lever if !hat => (Half::Full, Some(!up)),
            _ if at_end && !hat => (Half::Full, Some(rest > 0.0)),
            _ => (if up { Half::Pos } else { Half::Neg }, None),
        };
        Some(Captured { live: i, src: Src::Axis { dev: 0, code, half }, invert })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowId {
    Head,
    Note,
    Cmd(usize),
    Device(usize),
    Axis(usize, u16),
    AxisCal(usize, u16),
    Invert(usize, u16),
    Dead(usize, u16),
    Buttons(usize),
    Save,
    Cancel,
    Defaults,
    Wizard,
    Skip,
    Back,
    Stop,
    Assign,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar { pub v: f32, pub lo: f32, pub mid: f32, pub hi: f32, pub marks: bool }

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: RowId,
    pub label: String,
    pub value: String,
    pub bar: Option<Bar>,
    pub act: String,
    pub adjustable: bool,
    pub clearable: bool,
    pub heading: bool,
    pub busy: bool,
}
impl Row {
    fn new(id: RowId, label: impl Into<String>, value: impl Into<String>) -> Row { Row { id, label: label.into(), value: value.into(), bar: None, act: String::new(), adjustable: false, clearable: false, heading: false, busy: false } }
    fn head(label: impl Into<String>) -> Row { Row { heading: true, ..Row::new(RowId::Head, label, "") } }
}

pub fn bar_text(b: &Bar, width: usize) -> String {
    let pos = |x: f32| (((x.clamp(-1.0, 1.0) + 1.0) / 2.0) * (width as f32 - 1.0)).round() as usize;
    let mut cells: Vec<char> = vec!['\u{2500}'; width];
    if b.marks { for m in [b.lo, b.hi] { cells[pos(m)] = '\u{2502}'; } cells[pos(b.mid)] = '\u{253c}'; }
    cells[pos(b.v)] = '\u{2588}';
    cells.into_iter().collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome { Save(Binds), Cancel }

#[derive(Clone, Debug)]
enum Mode {
    Idle,
    Capture { cmd: usize, cap: Capture },
    Sweep { live: usize, code: Option<u16>, seen: BTreeMap<u16, (f64, f64)> },
}

pub const CAPTURE_TICKS: u32 = 300;

#[derive(Clone, Debug)]
pub struct Panel {
    pub cmds: &'static [Cmd],
    pub work: Binds,
    saved: Binds,
    defaults: Binds,
    mode: Mode,
    open: Option<(usize, u16)>,
    pub msg: String,
    pub wizard: Option<Wizard>,
    last_sweep: Option<(usize, Option<u16>, crate::calib::Run<Binds>)>,
    chosen: Option<RowId>,
}

pub fn choices(kind: Kind, lives: &[Live]) -> Vec<(usize, Src)> {
    let mut v = vec![];
    for (i, l) in lives.iter().enumerate() {
        for a in &l.axes {
            let hat = (0x10..=0x17).contains(&a.code);
            if kind == Kind::Axis || (matches!(kind, Kind::Pedal | Kind::Lever) && !hat) { v.push((i, Src::Axis { dev: 0, code: a.code, half: Half::Full })); }
            if kind != Kind::Axis { for h in [Half::Pos, Half::Neg] { v.push((i, Src::Axis { dev: 0, code: a.code, half: h })); } }
        }
        if !kind.axis_only() { for b in &l.buttons { v.push((i, Src::Button { dev: 0, code: *b })); } }
    }
    v
}

impl Panel {
    pub fn new(cmds: &'static [Cmd], saved: Binds, defaults: Binds) -> Panel {
        Panel { cmds, work: saved.clone(), saved, defaults, mode: Mode::Idle, open: None, msg: String::new(), wizard: None, last_sweep: None, chosen: None }
    }
    pub fn changed(&self) -> bool { self.work != self.saved }
    pub fn set_defaults(&mut self, d: Binds) { self.defaults = d; }
    pub fn saved_now(&mut self) { self.saved = self.work.clone(); }
    pub fn busy(&self) -> bool { !matches!(self.mode, Mode::Idle) }
    pub fn capture_left_s(&self) -> Option<u32> { match &self.mode { Mode::Capture { cap, .. } => Some(CAPTURE_TICKS.saturating_sub(cap.ticks).div_ceil(30)), _ => None } }
    pub fn take_choice(&mut self) -> Option<RowId> { self.chosen.take() }
    fn restartable(&self, live: usize, code: Option<u16>) -> bool {
        matches!(self.mode, Mode::Idle) && self.last_sweep.as_ref().is_some_and(|(l, c, _)| *l == live && *c == code)
    }

    fn src_live(&self, s: &Src, slots: &[Option<usize>]) -> Option<usize> { slots.get(s.dev()).copied().flatten() }

    pub fn rows(&self, lives: &[Live]) -> Vec<Row> {
        if let Some(w) = &self.wizard { return w.rows(self, lives); }
        let labels = device_labels(lives);
        let slots = self.work.slots(lives);
        let mut out = vec![];
        let note = match &self.mode {
            Mode::Capture { cmd, .. } => format!("{}: move or press its control now (on any controller). Esc or Cancel stops.", self.cmds[*cmd].label),
            Mode::Sweep { code: Some(_), .. } => "Move the axis to both ends, let it go to its centre (or rest), then press Done.".into(),
            Mode::Sweep { code: None, .. } => "Move every axis of the controller to both ends, let them go to their centre (or rest), then press Done.".into(),
            Mode::Idle => if self.msg.is_empty() { "Pick a command and press Assign, then move or press its control; or choose it from the list with < >.".into() } else { self.msg.clone() },
        };
        out.push(Row { heading: true, ..Row::new(RowId::Note, note, "") });
        if let Some(seen) = crate::sdl::seen_line() { out.push(Row::head(seen)); }
        out.push(Row { act: "Start".into(), ..Row::new(RowId::Wizard, "Wizard: set the commands one after the other", "") });
        out.push(Row::head("Commands"));
        for (k, c) in self.cmds.iter().enumerate() {
            let src = self.work.map.get(c.id);
            let (value, bar) = match src.and_then(|s| self.src_live(s, &slots).map(|i| (s, i))) {
                Some((s, i)) => {
                    let v = self.work.value_of(c.kind, s, &lives[i]);
                    (src_text(s, &lives[i], &labels[i]), Some(Bar { v: if c.kind == Kind::Axis { v as f32 } else { (v * 2.0 - 1.0) as f32 }, lo: -1.0, mid: 0.0, hi: 1.0, marks: false }))
                }
                None => (match src { Some(s) => format!("(a controller not plugged in: {})", self.work.devs.get(s.dev()).map_or("?", |_| "unplugged")), None => "\u{2014}".into() }, None),
            };
            let busy = matches!(&self.mode, Mode::Capture { cmd, .. } if *cmd == k);
            out.push(Row { act: if busy { "Cancel".into() } else { "Assign".into() }, adjustable: true, clearable: src.is_some(), bar, busy, ..Row::new(RowId::Cmd(k), c.label, if busy { "move or press it now...".to_string() } else { value }) });
        }
        out.push(Row::head(if lives.is_empty() { "Controllers: none plugged in (plug one in: it shows here at once)" } else { "Controllers" }));
        for (i, l) in lives.iter().enumerate() {
            let sweeping_all = matches!(&self.mode, Mode::Sweep { live, code: None, .. } if *live == i);
            out.push(Row { act: if sweeping_all { "Done".into() } else if self.restartable(i, None) { crate::calib::RESTART.into() } else { "Calibrate all axes".into() }, busy: sweeping_all,
                           ..Row::new(RowId::Device(i), labels[i].clone(), format!("{} {}, {} button{}", l.axes.len(), if l.axes.len() == 1 { "axis" } else { "axes" }, l.buttons.len(), if l.buttons.len() == 1 { "" } else { "s" })) });
            let d = self.work.devs.iter().position(|r| r.id == l.id);
            for a in &l.axes {
                let c = d.map_or(Cal::default(), |d| self.work.cal_of(d, a.code));
                let raw = l.axis(a.code).unwrap_or(0.0);
                let open = self.open == Some((i, a.code));
                let sweeping = matches!(&self.mode, Mode::Sweep { live, code, .. } if *live == i && (code.is_none() || *code == Some(a.code)));
                let seen = match &self.mode { Mode::Sweep { live, seen, .. } if *live == i => seen.get(&a.code).copied(), _ => None };
                let (lo, hi) = seen.unwrap_or((c.min, c.max));
                let used: Vec<&str> = self.cmds.iter().filter(|cm| self.work.map.get(cm.id).is_some_and(|s| matches!(s, Src::Axis { code, .. } if *code == a.code) && d == Some(s.dev()))).map(|cm| cm.label).collect();
                let value = format!("{:+.2}{}{}", if sweeping { raw } else { c.apply(raw) }, if c.invert { "  inverted" } else { "" }, if used.is_empty() { String::new() } else { format!("  ({})", used.join(", ")) });
                out.push(Row { act: if open { "Close".into() } else { "Open".into() }, busy: sweeping, bar: Some(Bar { v: raw as f32, lo: lo as f32, mid: c.centre as f32, hi: hi as f32, marks: true }),
                               ..Row::new(RowId::Axis(i, a.code), format!("  {}", axis_name(l, a.code)), value) });
                if open {
                    out.push(Row { act: if sweeping { "Done".into() } else if self.restartable(i, Some(a.code)) { crate::calib::RESTART.into() } else { "Calibrate".into() }, busy: sweeping, ..Row::new(RowId::AxisCal(i, a.code), "    Calibrate", format!("min {:+.2}  centre {:+.2}  max {:+.2}", lo, c.centre, hi)) });
                    out.push(Row { act: "Change".into(), adjustable: true, ..Row::new(RowId::Invert(i, a.code), "    Invert", if c.invert { "on" } else { "off" }) });
                    out.push(Row { adjustable: true, ..Row::new(RowId::Dead(i, a.code), "    Dead zone", format!("{:.0} %", c.dead * 100.0)) });
                }
            }
            if !l.buttons.is_empty() {
                let held: Vec<String> = l.held().iter().map(|c| button_name(l, *c).trim_start_matches("button ").to_string()).collect();
                out.push(Row::new(RowId::Buttons(i), "  Buttons held", if held.is_empty() { "none".to_string() } else { held.join(" ") }));
            }
        }
        out.push(Row::head(""));
        out.push(Row { act: "Save".into(), ..Row::new(RowId::Save, "Save", if self.changed() { "changes not saved yet" } else { "saved" }) });
        out.push(Row { act: "Cancel".into(), ..Row::new(RowId::Cancel, "Cancel", "back to what was saved") });
        out.push(Row { act: "Restore".into(), ..Row::new(RowId::Defaults, "Restore defaults", "the built-in controls of what is plugged in") });
        out
    }

    pub fn tick(&mut self, lives: &[Live]) -> bool {
        if let Some(w) = self.wizard.as_mut() {
            if w.done() {
                let Some(p) = w.nav_read(lives) else { return false };
                if let Some(c) = w.menu.press(p) { self.chosen = Some(Wizard::row_of(c)); }
                return true;
            }
            let r = w.tick(lives);
            return r;
        }
        match &mut self.mode {
            Mode::Idle => false,
            Mode::Capture { cmd, cap } => {
                let k = *cmd;
                let kind = self.cmds[k].kind;
                if let Some(c) = cap.step(lives, kind) {
                    let l = &lives[c.live];
                    self.work.assign(self.cmds[k].id, l, c.src, c.invert);
                    let labels = device_labels(lives);
                    self.msg = format!("{}: {}", self.cmds[k].label, src_text(&c.src, l, &labels[c.live]));
                    self.mode = Mode::Idle;
                } else if cap.ticks > CAPTURE_TICKS {
                    self.msg = format!("{}: nothing moved; it keeps what it had.", self.cmds[k].label);
                    self.mode = Mode::Idle;
                }
                true
            }
            Mode::Sweep { live, seen, .. } => {
                if let Some(l) = lives.get(*live) {
                    for a in &l.axes {
                        let v = l.axis(a.code).unwrap_or(0.0);
                        let e = seen.entry(a.code).or_insert((v, v));
                        e.0 = e.0.min(v);
                        e.1 = e.1.max(v);
                    }
                }
                true
            }
        }
    }

    pub fn activate(&mut self, id: &RowId, lives: &[Live]) -> Option<Outcome> {
        if self.wizard.is_some() {
            return self.wizard_activate(id, lives);
        }
        let restart = match id {
            RowId::Device(i) => self.restartable(*i, None),
            RowId::AxisCal(i, c) => self.restartable(*i, Some(*c)),
            _ => false,
        };
        let last = self.last_sweep.take();
        if restart {
            if let Some((_, _, mut run)) = last {
                run.restart(&mut self.work);
                self.msg = "Calibration restarted: the results are gone.".into();
                let (live, code) = match id { RowId::AxisCal(i, c) => (*i, Some(*c)), RowId::Device(i) => (*i, None), _ => unreachable!() };
                self.mode = Mode::Sweep { live, code, seen: BTreeMap::new() };
                return None;
            }
        }
        let running = std::mem::replace(&mut self.mode, Mode::Idle);
        match (&running, id) {
            (Mode::Capture { .. }, _) => { self.msg = "Stopped: nothing changed.".into(); return None; }
            (Mode::Sweep { .. }, RowId::Device(_) | RowId::AxisCal(..)) => { self.finish_sweep(running, lives); return None; }
            (Mode::Sweep { .. }, _) => { self.finish_sweep(running, lives); }
            _ => {}
        }
        match id {
            RowId::Cmd(k) => { self.msg.clear(); self.mode = Mode::Capture { cmd: *k, cap: Capture::new(lives) }; }
            RowId::Device(i) => { self.msg.clear(); self.mode = Mode::Sweep { live: *i, code: None, seen: BTreeMap::new() }; }
            RowId::Axis(i, c) => { self.open = if self.open == Some((*i, *c)) { None } else { Some((*i, *c)) }; }
            RowId::AxisCal(i, c) => { self.msg.clear(); self.mode = Mode::Sweep { live: *i, code: Some(*c), seen: BTreeMap::new() }; }
            RowId::Invert(i, c) => self.adjust(&RowId::Invert(*i, *c), 1, lives),
            RowId::Save => { self.msg = "Saved.".into(); return Some(Outcome::Save(self.work.clone())); }
            RowId::Cancel => { self.work = self.saved.clone(); self.msg = "Back to what was saved.".into(); return Some(Outcome::Cancel); }
            RowId::Defaults => { self.work = self.defaults.clone(); self.msg = "The built-in controls: Save keeps them.".into(); }
            RowId::Wizard => { self.wizard = Some(Wizard::new(self.cmds, self.work.clone())); }
            _ => {}
        }
        None
    }

    pub fn escape(&mut self) -> bool {
        self.last_sweep = None;
        if let Some(w) = self.wizard.as_mut() { w.cap = None; self.wizard = None; self.msg = "Wizard stopped: nothing changed.".into(); return true; }
        if matches!(self.mode, Mode::Idle) { return false; }
        self.mode = Mode::Idle;
        self.msg = "Stopped: nothing changed.".into();
        true
    }

    fn finish_sweep(&mut self, m: Mode, lives: &[Live]) {
        let Mode::Sweep { live, code, seen } = m else { return };
        let Some(l) = lives.get(live) else { return };
        let run = crate::calib::Run::new(&self.work);
        let d = self.work.dev_index(&l.id, &l.name);
        let mut done = vec![];
        for (c, (lo, hi)) in seen {
            if code.is_some_and(|x| x != c) { continue; }
            if hi - lo < 0.2 { continue; }
            let now = l.axis(c).unwrap_or(0.0);
            let mut cal = self.work.cal_of(d, c);
            cal.min = lo;
            cal.max = hi;
            cal.centre = if now > lo + 0.2 * (hi - lo) && now < hi - 0.2 * (hi - lo) { now } else { (lo + hi) / 2.0 };
            self.work.cal.insert((d, c), cal);
            done.push(axis_name(l, c));
        }
        self.msg = if done.is_empty() { "Nothing moved far enough: the calibration is as it was.".into() } else { format!("Calibrated: {}. {} on its line does it again.", done.join(", "), crate::calib::RESTART) };
        if !done.is_empty() { self.last_sweep = Some((live, code, run)); }
    }

    pub fn adjust(&mut self, id: &RowId, d: i32, lives: &[Live]) {
        if self.wizard.is_some() || self.busy() { return; }
        self.last_sweep = None;
        match id {
            RowId::Cmd(k) => {
                let c = self.cmds[*k];
                let list = choices(c.kind, lives);
                if list.is_empty() { return; }
                let slots = self.work.slots(lives);
                let cur = self.work.map.get(c.id).and_then(|s| {
                    let li = slots.get(s.dev()).copied().flatten()?;
                    list.iter().position(|(i, x)| *i == li && x.with_dev(0) == s.with_dev(0))
                });
                let n = list.len() as i32 + 1;
                let at = cur.map_or(list.len() as i32, |p| p as i32);
                let next = (at + d).rem_euclid(n) as usize;
                if next == list.len() { self.work.map.remove(c.id); self.msg = format!("{}: none", c.label); return; }
                let (li, s) = list[next];
                self.work.assign(c.id, &lives[li], s, None);
                self.msg = format!("{}: {}", c.label, src_text(&s, &lives[li], &device_labels(lives)[li]));
            }
            RowId::Invert(i, code) | RowId::Dead(i, code) => {
                let Some(l) = lives.get(*i) else { return };
                let dv = self.work.dev_index(&l.id, &l.name);
                let mut cal = self.work.cal_of(dv, *code);
                if matches!(id, RowId::Invert(..)) { cal.invert = !cal.invert; } else { cal.dead = ((cal.dead * 100.0).round() + d as f64).clamp(0.0, 40.0) / 100.0; }
                self.work.cal.insert((dv, *code), cal);
            }
            _ => {}
        }
    }

    pub fn clear(&mut self, id: &RowId, lives: &[Live]) {
        if self.wizard.is_some() || self.busy() { return; }
        self.last_sweep = None;
        match id {
            RowId::Cmd(k) => { self.work.map.remove(self.cmds[*k].id); self.msg = format!("{}: none", self.cmds[*k].label); }
            RowId::Axis(i, code) | RowId::AxisCal(i, code) => if let Some(l) = lives.get(*i) {
                if let Some(d) = self.work.devs.iter().position(|r| r.id == l.id) { self.work.cal.remove(&(d, *code)); }
            },
            _ => {}
        }
    }

    fn wizard_activate(&mut self, id: &RowId, lives: &[Live]) -> Option<Outcome> {
        let w = self.wizard.as_mut()?;
        match id {
            RowId::Skip => w.skip(lives),
            RowId::Back => w.back(lives),
            RowId::Stop => { self.wizard = None; self.msg = "Wizard stopped: nothing changed.".into(); }
            RowId::Save => { let b = w.work.clone(); self.work = b.clone(); self.wizard = None; self.msg = "Saved.".into(); return Some(Outcome::Save(b)); }
            RowId::Assign => { self.work = w.work.clone(); self.wizard = None; self.msg = "The wizard's controls: Save keeps them.".into(); }
            RowId::Wizard => w.restart(),
            RowId::Cancel => { self.wizard = None; self.msg = "Wizard stopped: nothing changed.".into(); }
            _ => {}
        }
        None
    }
}

#[derive(Clone, Debug)]
pub struct Wizard {
    pub cmds: &'static [Cmd],
    pub step: usize,
    cap: Option<Capture>,
    pub work: Binds,
    pub skipped: BTreeSet<usize>,
    pub set: BTreeSet<usize>,
    pub msg: String,
    pub run: crate::calib::Run<Binds>,
    pub menu: crate::calib::DoneMenu,
    nav: crate::calib::StickNav,
}

const ASSIGN: crate::calib::Choice = crate::calib::Choice::Extra(0);

impl Wizard {
    pub fn new(cmds: &'static [Cmd], work: Binds) -> Wizard {
        Wizard { cmds, step: 0, cap: None, run: crate::calib::Run::new(&work), work, skipped: BTreeSet::new(), set: BTreeSet::new(), msg: String::new(),
                 menu: Wizard::summary_menu(), nav: crate::calib::StickNav::new() }
    }
    fn summary_menu() -> crate::calib::DoneMenu {
        let mut m = crate::calib::DoneMenu::new("Save", "the game uses these controls");
        m.items.insert(2, (ASSIGN, "Change some in the assign screen".into(), String::new()));
        m
    }
    fn row_of(c: crate::calib::Choice) -> RowId {
        match c {
            crate::calib::Choice::Keep => RowId::Save,
            crate::calib::Choice::Restart => RowId::Wizard,
            crate::calib::Choice::Cancel => RowId::Cancel,
            crate::calib::Choice::Extra(_) => RowId::Assign,
        }
    }
    pub fn restart(&mut self) {
        let mut work = std::mem::take(&mut self.work);
        self.run.restart(&mut work);
        let (run, n) = (self.run.clone(), self.run.restarts);
        *self = Wizard::new(self.cmds, work);
        self.run = run;
        self.msg = format!("Calibration restarted{}: the results before are gone.", if n > 1 { format!(" ({n} times)") } else { String::new() });
    }
    fn nav_read(&mut self, lives: &[Live]) -> Option<crate::calib::Press> {
        let axes: Vec<(u16, f64, f64)> = lives.iter().enumerate().flat_map(|(i, l)| l.axes.iter().map(move |a| ((i as u16) << 8 | (a.code & 0xff), l.axis(a.code).unwrap_or(0.0), l.rest.get(&a.code).copied().unwrap_or(0.0)))).collect();
        let buttons: Vec<u16> = lives.iter().enumerate().flat_map(|(i, l)| l.held().into_iter().map(move |c| (i as u16) << 12 | (c & 0xfff))).collect();
        self.nav.read(&axes, &buttons)
    }
    pub fn done(&self) -> bool { self.step >= self.cmds.len() }
    fn arm(&mut self, lives: &[Live]) { self.cap = if self.done() { None } else { Some(Capture::new(lives)) }; }
    pub fn skip(&mut self, lives: &[Live]) {
        if self.done() { return; }
        self.skipped.insert(self.step);
        self.msg = format!("Skipped: {}.", self.cmds[self.step].label);
        self.step += 1;
        self.arm(lives);
    }
    pub fn back(&mut self, lives: &[Live]) {
        if self.step == 0 { return; }
        self.step -= 1;
        self.skipped.remove(&self.step);
        self.msg = format!("Again: {}.", self.cmds[self.step].label);
        self.arm(lives);
    }
    pub fn tick(&mut self, lives: &[Live]) -> bool {
        if self.done() { return false; }
        if self.cap.is_none() { self.arm(lives); }
        let c = self.cmds[self.step];
        let Some(cap) = self.cap.as_mut() else { return false };
        if c.kind.axis_only() && cap.ticks > ARM_TICKS && cap.new_button(lives) { self.skip(lives); return true; }
        let Some(got) = cap.step(lives, c.kind) else { return true };
        let l = &lives[got.live];
        if let Src::Button { code, .. } = got.src {
            let other = self.set.iter().any(|k| *k != self.step && self.work.map.get(self.cmds[*k].id).is_some_and(|s| matches!(s, Src::Button { code: x, .. } if *x == code) && self.work.devs.get(s.dev()).is_some_and(|d| d.id == l.id)));
            if other { self.skip(lives); return true; }
        }
        self.work.assign(c.id, l, got.src, got.invert);
        self.set.insert(self.step);
        self.msg = format!("{}: {}", c.label, src_text(&got.src, l, &device_labels(lives)[got.live]));
        self.step += 1;
        self.arm(lives);
        true
    }

    fn rows(&self, panel: &Panel, lives: &[Live]) -> Vec<Row> {
        let labels = device_labels(lives);
        let slots = self.work.slots(lives);
        let mut out = vec![];
        if !self.done() {
            let c = self.cmds[self.step];
            let what = match c.kind { Kind::Axis | Kind::Lever => "move", Kind::Pedal => "move or press", Kind::Button => "press" };
            out.push(Row { busy: true, ..Row::new(RowId::Head, format!("Step {} of {}: {}", self.step + 1, self.cmds.len(), c.label), format!("{what} its control: {}", c.prompt)) });
            let ask = format!("{}: {}.", c.label, c.prompt);
            out.push(Row { heading: true, ..Row::new(RowId::Note, if self.msg.is_empty() { format!("{ask}  Not there? Skip this one: the command keeps what it has.") } else { format!("{}  {ask}  Not there? Skip this one: the command keeps what it has.", self.msg) }, "") });
            let pad = if c.kind.axis_only() { "(on the controller: any button)" } else { "(on the controller: a button set for another command)" };
            out.push(Row { act: "Skip this one".into(), ..Row::new(RowId::Skip, "Skip this one", pad) });
            if self.step > 0 { out.push(Row { act: "Back".into(), ..Row::new(RowId::Back, "Back", "the step before again") }); }
            out.push(Row { act: "Stop".into(), ..Row::new(RowId::Stop, "Stop the wizard", "nothing is changed") });
            out.push(Row::head("What the controllers do now"));
            for (i, l) in lives.iter().enumerate() {
                let moved: Vec<String> = l.axes.iter().filter_map(|a| {
                    let d = l.axis(a.code).unwrap_or(0.0) - l.rest.get(&a.code).copied().unwrap_or(0.0);
                    (d.abs() > 0.1).then(|| format!("{} {:+.0}%", axis_name(l, a.code), d * 50.0))
                }).collect();
                let held: Vec<String> = l.held().iter().map(|c| button_name(l, *c)).collect();
                let v = [moved.join(", "), held.join(", ")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
                out.push(Row::new(RowId::Device(i), labels[i].clone(), if v.is_empty() { "at rest".to_string() } else { v }));
            }
        } else {
            out.push(Row::head(format!("Done: {} set, {} skipped. Save keeps them.", self.set.len(), self.skipped.len())));
            for (k, c) in self.cmds.iter().enumerate() {
                let v = match self.work.map.get(c.id).and_then(|s| slots.get(s.dev()).copied().flatten().map(|i| (s, i))) {
                    Some((s, i)) => src_text(s, &lives[i], &labels[i]),
                    None => "\u{2014}".into(),
                };
                let tag = if self.skipped.contains(&k) { "  (skipped)" } else { "" };
                out.push(Row::new(RowId::Cmd(k), c.label, format!("{v}{tag}")));
            }
            out.push(Row { heading: true, ..Row::new(RowId::Note, "On the controller: push any stick, wheel or pedal to move the \u{25b6}, any button to choose it.", "") });
            for (k, (c, label, note)) in self.menu.items.iter().enumerate() {
                let act = match *c { crate::calib::Choice::Keep => "Save", crate::calib::Choice::Restart => "Restart", crate::calib::Choice::Cancel => "Cancel", _ => "Assign" };
                let label = if k == self.menu.focus { format!("\u{25b6} {label}") } else { label.clone() };
                out.push(Row { act: act.into(), busy: k == self.menu.focus, ..Row::new(Wizard::row_of(*c), label, note.clone()) });
            }
        }
        let _ = panel;
        out
    }
}

pub struct Session {
    pub panel: Panel,
    pub lives: Vec<Live>,
    pub conf: std::path::PathBuf,
    dir: std::path::PathBuf,
    test_envs: &'static [&'static str],
    title: &'static str,
    defaults: Box<dyn Fn(&[Live]) -> Binds>,
    nodes: usize,
    last_scan: std::time::Instant,
}

impl Session {
    pub fn open(dir: &Path, conf: &Path, test_envs: &'static [&'static str], title: &'static str, cmds: &'static [Cmd],
                now_used: impl FnOnce(&[Live]) -> Option<Binds>, defaults: Box<dyn Fn(&[Live]) -> Binds>) -> Session {
        let lives = open_all(dir, test_envs);
        let d = defaults(&lives);
        let saved = Binds::load(conf).filter(|b| !b.is_empty()).or_else(|| now_used(&lives)).unwrap_or_else(|| d.clone());
        Session { panel: Panel::new(cmds, saved, d), lives, conf: conf.to_path_buf(), dir: dir.to_path_buf(), test_envs, title, defaults,
                  nodes: crate::evdev::nodes(dir).len(), last_scan: std::time::Instant::now() }
    }
    pub fn listening(&self) -> bool { self.panel.busy() || self.panel.wizard.is_some() }
    pub fn tick(&mut self) -> bool {
        let mut changed = false;
        for l in self.lives.iter_mut() { changed |= l.poll(); }
        let stand_ins = self.test_envs.iter().any(|e| std::env::var_os(e).is_some_and(|v| !v.is_empty()));
        if !self.panel.busy() && self.panel.wizard.is_none() && !stand_ins && self.last_scan.elapsed().as_secs_f64() >= 2.0 {
            self.last_scan = std::time::Instant::now();
            let n = crate::evdev::nodes(&self.dir).len();
            if n != self.nodes {
                self.nodes = n;
                self.lives = open_all(&self.dir, self.test_envs);
                self.panel.set_defaults((self.defaults)(&self.lives));
                changed = true;
            }
        }
        let mut redraw = self.panel.tick(&self.lives) || changed;
        if let Some(id) = self.panel.take_choice() {
            self.act_id(&id);
            redraw = true;
        }
        redraw
    }
    pub fn rows(&self) -> Vec<Row> { self.panel.rows(&self.lives) }
    fn id(&self, i: usize) -> Option<RowId> { self.rows().get(i).map(|r| r.id.clone()) }
    pub fn act(&mut self, i: usize) -> bool {
        let Some(id) = self.id(i) else { return false };
        self.act_id(&id)
    }
    fn act_id(&mut self, id: &RowId) -> bool {
        if let Some(Outcome::Save(b)) = self.panel.activate(id, &self.lives) {
            return match b.save(&self.conf, self.title) {
                Ok(()) => { self.panel.saved_now(); self.panel.msg = format!("Saved: the game uses these controls ({}).", self.conf.display()); true }
                Err(e) => { self.panel.msg = format!("Not saved: {e}"); false }
            };
        }
        false
    }
    pub fn save_changes(&mut self) -> Option<bool> {
        if !self.panel.changed() || self.panel.busy() || self.panel.wizard.is_some() { return None; }
        Some(self.act_id(&RowId::Save))
    }
    pub fn adjust(&mut self, i: usize, d: i32) { if let Some(id) = self.id(i) { self.panel.adjust(&id, d, &self.lives); } }
    pub fn clear(&mut self, i: usize) { if let Some(id) = self.id(i) { self.panel.clear(&id, &self.lives); } }
    pub fn escape(&mut self) -> bool { self.panel.escape() }
    pub fn wizard(&mut self) { self.panel.activate(&RowId::Wizard, &self.lives); }
    pub fn summary_key(&mut self, key: &str) -> bool {
        let Some(w) = self.panel.wizard.as_mut().filter(|w| w.done()) else { return false };
        let Some(p) = crate::calib::press_for_key(key).filter(|p| *p == crate::calib::Press::Restart) else { return false };
        let Some(c) = w.menu.press(p) else { return false };
        self.act_id(&Wizard::row_of(c));
        true
    }
}

pub fn plugged_in(d: &DevRef) -> bool {
    match d.id.strip_prefix("evdev:") {
        Some(p) => Path::new(p).exists(),
        None => true,
    }
}

pub fn summary(conf: &Path) -> Option<String> {
    let b = Binds::load(conf).filter(|b| !b.is_empty())?;
    Some(format!("{} command{} on {} controller{}", b.map.len(), if b.map.len() == 1 { "" } else { "s" }, b.devs.len(), if b.devs.len() == 1 { "" } else { "s" }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evdev::event_bytes;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Pipe(Arc<Mutex<Vec<u8>>>);
    impl std::io::Read for Pipe {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let mut v = self.0.lock().unwrap();
            if v.is_empty() { return Err(std::io::ErrorKind::WouldBlock.into()); }
            let n = buf.len().min(v.len());
            buf[..n].copy_from_slice(&v[..n]);
            v.drain(..n);
            Ok(n)
        }
    }
    impl Pipe {
        fn send(&self, ev: &[(u16, u16, i32)]) { let mut v = self.0.lock().unwrap(); for (t, c, x) in ev { v.extend_from_slice(&event_bytes(*t, *c, *x)); } v.extend_from_slice(&event_bytes(0, 0, 0)); }
    }
    fn dev(id: &str, kind: &str) -> (Live, Pipe) {
        let p = Pipe::default();
        let ax = |code: u16, min: i32, max: i32, value: i32| AbsAxis { code, min, max, value };
        let caps = match kind {
            "wheel" => Caps { name: "Wheel".into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 255, 255), ax(2, 0, 255, 255), ax(5, 0, 255, 255)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: true },
            "pedals" => Caps { name: "Racing pedals".into(), abs: vec![ax(9, 0, 255, 0), ax(10, 0, 255, 0)], keys: vec![], ff: false },
            "shifter" => Caps { name: "Shifter".into(), abs: vec![], keys: (0..8).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
            "stick3d" => Caps { name: "Twist stick".into(), abs: stick3d_axes(), keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
            "pad" => Caps { name: "Pad".into(), abs: vec![ax(0, -32768, 32767, 0), ax(1, -32768, 32767, 0), ax(2, 0, 255, 0), ax(3, -32768, 32767, 0), ax(4, -32768, 32767, 0), ax(5, 0, 255, 0), ax(16, -1, 1, 0), ax(17, -1, 1, 0)],
                            keys: vec![0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e], ff: true },
            _ => Caps { name: "Stick".into(), abs: vec![ax(0, 0, 1023, 512), ax(1, 0, 1023, 512), ax(6, 0, 255, 255), ax(16, -1, 1, 0)], keys: (0..12).map(|k| BTN_JOYSTICK + k).collect(), ff: false },
        };
        let d = Evdev::from_reader_any(Path::new(id), caps, Box::new(p.clone())).expect("a controller");
        (Live::new(id.into(), d), p)
    }
    const CMDS: &[Cmd] = &[
        Cmd { id: "steer", label: "Steering", kind: Kind::Axis, prompt: "turn the wheel to the right" },
        Cmd { id: "throttle", label: "Throttle", kind: Kind::Pedal, prompt: "press the throttle" },
        Cmd { id: "brake", label: "Brake", kind: Kind::Pedal, prompt: "press the brake" },
        Cmd { id: "up", label: "Shift up", kind: Kind::Button, prompt: "press shift up" },
    ];
    fn poll(l: &mut [Live]) { for x in l.iter_mut() { x.poll(); } }
    fn run(p: &mut Panel, l: &mut [Live], n: usize) { for _ in 0..n { poll(l); p.tick(l); } }

    #[test]
    fn calibration_maps_min_centre_max_and_inverts() {
        let c = Cal { min: -0.8, centre: 0.1, max: 0.9, invert: false, dead: 0.0 };
        assert_eq!(c.apply(-0.8), -1.0);
        assert_eq!(c.apply(0.1), 0.0);
        assert_eq!(c.apply(0.9), 1.0);
        assert!((c.apply(0.5) - 0.5).abs() < 1e-9);
        assert_eq!(Cal { invert: true, ..c }.apply(0.9), -1.0);
    }

    #[test]
    fn the_file_round_trips_and_names_only_used_devices() {
        let (w, _) = dev("evdev:/by-id/w", "wheel");
        let (pd, _) = dev("evdev:/by-id/p", "pedals");
        let mut b = Binds::default();
        b.dev_index("evdev:/by-id/unused", "Nothing");
        b.assign("steer", &w, Src::Axis { dev: 0, code: 0, half: Half::Full }, Some(false));
        b.assign("throttle", &pd, Src::Axis { dev: 0, code: 9, half: Half::Full }, Some(false));
        b.assign("up", &w, Src::Button { dev: 0, code: 0x121 }, None);
        b.cal.insert((1, 0), Cal { min: -0.9, centre: 0.02, max: 0.95, invert: false, dead: 0.04 });
        let t = b.to_text("Test");
        assert!(!t.contains("unused"), "{t}");
        assert!(t.contains("device 1 evdev:/by-id/w Wheel") && t.contains("bind up 1 button 0x121") && t.contains("bind throttle 2 axis 0x09 full"), "{t}");
        let back = Binds::parse(&t);
        let lives = vec![w, pd];
        let s = back.slots(&lives);
        assert_eq!(s, vec![Some(0), Some(1)]);
        assert_eq!(back.cal_of(0, 0).dead, 0.04);
        assert_eq!(back.to_text("Test"), t);
    }

    #[test]
    fn a_device_is_matched_by_its_id_then_by_its_name() {
        let (a, _) = dev("evdev:/by-id/a", "stick");
        let (b2, _) = dev("evdev:/by-id/b", "stick");
        let mut b = Binds::default();
        b.dev_index("evdev:/by-id/old", "Stick");
        b.dev_index("evdev:/by-id/b", "Stick");
        assert_eq!(b.slots(&[a, b2]), vec![Some(0), Some(1)], "b by its id, the other by the name left");
    }

    #[test]
    fn several_devices_at_once_wheel_pedals_and_shifter() {
        let (w, wp) = dev("evdev:/by-id/w", "wheel");
        let (pd, pp) = dev("evdev:/by-id/p", "pedals");
        let (sh, sp) = dev("evdev:/by-id/s", "shifter");
        let mut lives = vec![w, pd, sh];
        let mut p = Panel::new(CMDS, Binds::default(), Binds::default());
        p.activate(&RowId::Cmd(0), &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        wp.send(&[(EV_ABS, 0, 1000)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.work.map.get("steer"), Some(&Src::Axis { dev: 0, code: 0, half: Half::Full }), "{}", p.msg);
        p.activate(&RowId::Cmd(1), &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        wp.send(&[(EV_ABS, 0, 512)]);
        run(&mut p, &mut lives, 2);
        assert!(p.busy(), "still listening");
        pp.send(&[(EV_ABS, 9, 255)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.work.map.get("throttle").map(|s| s.dev()), Some(1));
        pp.send(&[(EV_ABS, 9, 0)]);
        p.activate(&RowId::Cmd(3), &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        sp.send(&[(EV_KEY, BTN_JOYSTICK + 2, 1)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.work.map.get("up"), Some(&Src::Button { dev: 2, code: BTN_JOYSTICK + 2 }));
        let slots = p.work.slots(&lives);
        wp.send(&[(EV_ABS, 0, 0)]);
        pp.send(&[(EV_ABS, 9, 128)]);
        poll(&mut lives);
        assert!(p.work.read(&CMDS[0], &slots, &lives) < -0.95);
        let th = p.work.read(&CMDS[1], &slots, &lives);
        assert!(th > 0.45 && th < 0.55, "half throttle: {th}");
        assert_eq!(p.work.read(&CMDS[3], &slots, &lives), 1.0);
        p.activate(&RowId::Cmd(2), &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        wp.send(&[(EV_ABS, 2, 0)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.work.map.get("brake"), Some(&Src::Axis { dev: 0, code: 2, half: Half::Full }));
        wp.send(&[(EV_ABS, 2, 255)]);
        poll(&mut lives);
        assert_eq!(p.work.read(&CMDS[2], &p.work.slots(&lives), &lives), 0.0, "released");
        assert!(matches!(p.activate(&RowId::Save, &lives), Some(Outcome::Save(_))));
    }

    #[test]
    fn a_capture_gives_up_and_esc_stops_it() {
        let (s, _) = dev("evdev:/by-id/s", "stick");
        let mut lives = vec![s];
        let mut p = Panel::new(CMDS, Binds::default(), Binds::default());
        p.activate(&RowId::Cmd(0), &lives);
        assert!(p.escape() && !p.busy());
        p.activate(&RowId::Cmd(0), &lives);
        run(&mut p, &mut lives, CAPTURE_TICKS as usize + 2);
        assert!(!p.busy() && p.msg.contains("nothing moved"), "{}", p.msg);
    }

    #[test]
    fn a_stick_axis_split_into_halves_and_a_list_choice() {
        let (s, sp) = dev("evdev:/by-id/s", "stick");
        let mut lives = vec![s];
        let mut p = Panel::new(CMDS, Binds::default(), Binds::default());
        p.activate(&RowId::Cmd(1), &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        sp.send(&[(EV_ABS, 1, 0)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.work.map.get("throttle"), Some(&Src::Axis { dev: 0, code: 1, half: Half::Neg }));
        p.adjust(&RowId::Cmd(2), 1, &lives);
        assert_eq!(p.work.map.get("brake"), Some(&Src::Axis { dev: 0, code: 0, half: Half::Full }));
        p.adjust(&RowId::Cmd(2), -1, &lives);
        assert!(p.work.map.get("brake").is_none(), "before the first: none");
        p.adjust(&RowId::Cmd(2), -1, &lives);
        assert!(matches!(p.work.map.get("brake"), Some(Src::Button { .. })), "the last of the list: a button");
        p.clear(&RowId::Cmd(2), &lives);
        assert!(p.work.map.get("brake").is_none());
        assert_eq!(p.activate(&RowId::Cancel, &lives), Some(Outcome::Cancel));
        assert!(p.work.map.is_empty());
    }

    #[test]
    fn calibrating_an_axis_takes_its_ends_and_where_it_is_let_go() {
        let (s, sp) = dev("evdev:/by-id/s", "stick");
        let mut lives = vec![s];
        let mut p = Panel::new(CMDS, Binds::default(), Binds::default());
        p.activate(&RowId::Axis(0, 0), &lives);
        assert!(p.rows(&lives).iter().any(|r| r.id == RowId::AxisCal(0, 0)), "open: its calibration rows");
        p.activate(&RowId::AxisCal(0, 0), &lives);
        for v in [100, 900, 520] { sp.send(&[(EV_ABS, 0, v)]); run(&mut p, &mut lives, 1); }
        p.activate(&RowId::AxisCal(0, 0), &lives);
        let c = p.work.cal_of(0, 0);
        assert!((c.min - (100.0 / 1023.0 * 2.0 - 1.0)).abs() < 1e-9 && (c.max - (900.0 / 1023.0 * 2.0 - 1.0)).abs() < 1e-9, "{c:?}");
        assert!((c.centre - (520.0 / 1023.0 * 2.0 - 1.0)).abs() < 1e-9, "{c:?}");
        p.adjust(&RowId::Dead(0, 0), 2, &lives);
        p.adjust(&RowId::Invert(0, 0), 1, &lives);
        let c = p.work.cal_of(0, 0);
        assert!(c.invert && (c.dead - 0.05).abs() < 1e-9, "{c:?}");
        p.clear(&RowId::Axis(0, 0), &lives);
        assert_eq!(p.work.cal_of(0, 0), Cal::default());
    }

    #[test]
    fn the_wizard_skips_goes_back_and_sums_up() {
        let (w, wp) = dev("evdev:/by-id/w", "wheel");
        let mut lives = vec![w];
        let start = { let mut b = Binds::default(); b.assign("up", &lives[0], Src::Button { dev: 0, code: BTN_JOYSTICK + 5 }, None); b };
        let mut p = Panel::new(CMDS, start, Binds::default());
        p.activate(&RowId::Wizard, &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        wp.send(&[(EV_ABS, 0, 1000)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.wizard.as_ref().unwrap().step, 1, "steering set");
        p.activate(&RowId::Skip, &lives);
        p.activate(&RowId::Back, &lives);
        assert_eq!(p.wizard.as_ref().unwrap().step, 1);
        p.activate(&RowId::Skip, &lives);
        p.activate(&RowId::Skip, &lives);
        run(&mut p, &mut lives, ARM_TICKS as usize + 2);
        wp.send(&[(EV_KEY, BTN_JOYSTICK, 1)]);
        run(&mut p, &mut lives, 2);
        let wz = p.wizard.as_ref().unwrap();
        assert!(wz.done());
        let rows = p.rows(&lives);
        assert!(rows[0].label.contains("Done: 2 set, 2 skipped"), "{:?}", rows[0]);
        assert!(rows.iter().any(|r| r.label == "Throttle" && r.value.contains("skipped")));
        let Some(Outcome::Save(b)) = p.activate(&RowId::Save, &lives) else { panic!("save") };
        assert_eq!(b.map.get("up"), Some(&Src::Button { dev: 0, code: BTN_JOYSTICK }));
        assert!(b.map.contains_key("steer") && !b.map.contains_key("throttle"));
    }

    #[test]
    fn the_wizard_summary_restarts_the_calibration() {
        let (w, wp) = dev("evdev:/by-id/w", "wheel");
        let mut lives = vec![w];
        let old = { let mut b = Binds::default(); b.assign("up", &lives[0], Src::Button { dev: 0, code: BTN_JOYSTICK + 5 }, None); b };
        let mut p = Panel::new(CMDS, old.clone(), Binds::default());
        let finish = |p: &mut Panel, lives: &mut Vec<Live>| {
            run(p, lives, ARM_TICKS as usize + 2);
            wp.send(&[(EV_ABS, 0, 1000)]);
            run(p, lives, 2);
            wp.send(&[(EV_ABS, 0, 512)]);
            p.activate(&RowId::Skip, lives);
            p.activate(&RowId::Skip, lives);
            run(p, lives, ARM_TICKS as usize + 2);
            wp.send(&[(EV_KEY, BTN_JOYSTICK, 1)]);
            run(p, lives, 2);
            wp.send(&[(EV_KEY, BTN_JOYSTICK, 0)]);
            run(p, lives, 2);
        };
        p.activate(&RowId::Wizard, &lives);
        finish(&mut p, &mut lives);
        assert!(p.wizard.as_ref().unwrap().done());
        let rows = p.rows(&lives);
        let words: Vec<&str> = rows.iter().filter(|r| !r.act.is_empty()).map(|r| r.act.as_str()).collect();
        assert_eq!(words, vec!["Save", "Restart", "Assign", "Cancel"], "the shared choices, Restart second");
        assert!(rows.iter().any(|r| r.id == RowId::Wizard && r.label.contains(crate::calib::RESTART)));
        assert!(p.wizard.as_ref().unwrap().work.map.contains_key("steer"));
        p.activate(&RowId::Wizard, &lives);
        let wz = p.wizard.as_ref().unwrap();
        assert_eq!((wz.step, wz.set.len(), wz.skipped.len(), wz.run.restarts), (0, 0, 0, 1));
        assert_eq!(wz.work, old, "the results before are gone");
        assert!(p.rows(&lives)[0].label.starts_with("Step 1 of 4"), "{:?}", p.rows(&lives)[0]);
        assert!(p.escape());
        assert!(p.wizard.is_none() && p.work == old);
        p.activate(&RowId::Wizard, &lives);
        finish(&mut p, &mut lives);
        assert_eq!(p.activate(&RowId::Cancel, &lives), None);
        assert!(p.wizard.is_none() && p.work == old);
        p.activate(&RowId::Wizard, &lives);
        finish(&mut p, &mut lives);
        assert_eq!(p.wizard.as_ref().unwrap().menu.focus, 0, "Save first");
        wp.send(&[(EV_ABS, 0, 1000)]);
        run(&mut p, &mut lives, 2);
        assert_eq!(p.wizard.as_ref().unwrap().menu.focused(), crate::calib::Choice::Restart);
        assert!(p.rows(&lives).iter().any(|r| r.id == RowId::Wizard && r.busy));
        wp.send(&[(EV_ABS, 0, 512)]);
        run(&mut p, &mut lives, 2);
        wp.send(&[(EV_KEY, BTN_JOYSTICK + 3, 1)]);
        run(&mut p, &mut lives, 1);
        let id = p.take_choice().expect("the controller chose");
        assert_eq!(id, RowId::Wizard);
        p.activate(&id, &lives);
        assert_eq!(p.wizard.as_ref().unwrap().step, 0, "restarted by the controller");
    }

    #[test]
    fn a_finished_axis_calibration_can_be_restarted() {
        let (s, sp) = dev("evdev:/by-id/s", "stick");
        let mut lives = vec![s];
        let mut p = Panel::new(CMDS, Binds::default(), Binds::default());
        let before = p.work.clone();
        p.activate(&RowId::Device(0), &lives);
        for v in [100, 900, 512] { sp.send(&[(EV_ABS, 0, v)]); run(&mut p, &mut lives, 1); }
        p.activate(&RowId::Device(0), &lives);
        assert_ne!(p.work, before, "calibrated");
        let row = p.rows(&lives).into_iter().find(|r| r.id == RowId::Device(0)).unwrap();
        assert_eq!(row.act, crate::calib::RESTART);
        p.activate(&RowId::Device(0), &lives);
        assert!(p.busy(), "sweeping again");
        assert_eq!(p.work.cal, before.cal, "the results before are gone");
        assert!(p.escape());
        assert_eq!(p.work.cal, before.cal, "cancelled: the calibration from before");
        let row = p.rows(&lives).into_iter().find(|r| r.id == RowId::Device(0)).unwrap();
        assert_eq!(row.act, "Calibrate all axes");
    }

    #[test]
    fn the_wizard_sets_every_step_from_a_twist_stick() {
        const FLY: &[Cmd] = &[
            Cmd { id: "pitch", label: "Pitch (elevator)", kind: Kind::Axis, prompt: "pull the stick back" },
            Cmd { id: "roll", label: "Roll (ailerons)", kind: Kind::Axis, prompt: "move the stick to the right" },
            Cmd { id: "rudder", label: "Rudder", kind: Kind::Axis, prompt: "twist the stick to the right" },
            Cmd { id: "throttle", label: "Throttle", kind: Kind::Lever, prompt: "push the throttle forward (open)" },
            Cmd { id: "prop", label: "Prop pitch", kind: Kind::Lever, prompt: "push the prop pitch lever forward" },
            Cmd { id: "fire", label: "Fire guns (trigger)", kind: Kind::Button, prompt: "pull the trigger" },
            Cmd { id: "turn_left", label: "Turn the view left", kind: Kind::Button, prompt: "push the hat to the left" },
            Cmd { id: "gear", label: "Undercarriage", kind: Kind::Button, prompt: "press its button" },
        ];
        let (pad, pp) = dev("evdev:/by-id/pad", "pad");
        let (st, sp) = dev("evdev:/by-id/stick", "stick3d");
        let mut lives = vec![pad, st];
        let mut p = Panel::new(FLY, Binds::default(), Binds::default());
        p.activate(&RowId::Wizard, &lives);
        let mut step = |lives: &mut Vec<Live>, p: &mut Panel, mv: &[(u16, u16, i32)], back: &[(u16, u16, i32)]| {
            for k in 0..ARM_TICKS as i32 + 2 {
                pp.send(&[(EV_ABS, 2, if k % 2 == 0 { 0 } else { 200 }), (EV_KEY, 0x13c, k % 2)]);
                run(p, lives, 1);
            }
            pp.send(&[(EV_ABS, 2, 255), (EV_KEY, 0x13c, 1)]);
            sp.send(mv);
            run(p, lives, 2);
            pp.send(&[(EV_ABS, 2, 0), (EV_KEY, 0x13c, 0)]);
            sp.send(back);
            run(p, lives, 2);
        };
        step(&mut lives, &mut p, &[(EV_ABS, 1, 1023), (EV_ABS, 5, 150), (EV_ABS, 0, 560)], &[(EV_ABS, 1, 531), (EV_ABS, 5, 120), (EV_ABS, 0, 509)]);
        step(&mut lives, &mut p, &[(EV_ABS, 0, 1023), (EV_ABS, 1, 600)], &[(EV_ABS, 0, 509), (EV_ABS, 1, 531)]);
        step(&mut lives, &mut p, &[(EV_ABS, 5, 255)], &[(EV_ABS, 5, 120)]);
        step(&mut lives, &mut p, &[(EV_ABS, 6, 0)], &[]);
        step(&mut lives, &mut p, &[(EV_KEY, BTN_JOYSTICK + 1, 1)], &[(EV_KEY, BTN_JOYSTICK + 1, 0)]);
        step(&mut lives, &mut p, &[(EV_KEY, BTN_JOYSTICK, 1)], &[(EV_KEY, BTN_JOYSTICK, 0)]);
        step(&mut lives, &mut p, &[(EV_ABS, 0x10, -1)], &[(EV_ABS, 0x10, 0)]);
        step(&mut lives, &mut p, &[(EV_KEY, BTN_JOYSTICK + 3, 1)], &[(EV_KEY, BTN_JOYSTICK + 3, 0)]);
        let w = p.wizard.as_ref().expect("the wizard runs to its summary");
        assert!(w.done(), "at step {} ({}): {}", w.step, FLY[w.step.min(FLY.len() - 1)].label, w.msg);
        assert_eq!((w.set.len(), w.skipped.iter().copied().collect::<Vec<_>>()), (7, vec![4]), "every step but the skipped lever");
        let b = w.work.clone();
        let on_stick = |id: &str| b.map.get(id).map(|s| (b.devs[s.dev()].id.clone(), s.with_dev(0)));
        let st_id = "evdev:/by-id/stick".to_string();
        assert_eq!(on_stick("pitch"), Some((st_id.clone(), Src::Axis { dev: 0, code: 1, half: Half::Full })), "the axis moved most");
        assert_eq!(on_stick("roll"), Some((st_id.clone(), Src::Axis { dev: 0, code: 0, half: Half::Full })));
        assert_eq!(on_stick("rudder"), Some((st_id.clone(), Src::Axis { dev: 0, code: 5, half: Half::Full })));
        assert_eq!(on_stick("throttle"), Some((st_id.clone(), Src::Axis { dev: 0, code: 6, half: Half::Full })), "the slider's whole travel");
        assert_eq!(on_stick("fire"), Some((st_id.clone(), Src::Button { dev: 0, code: BTN_JOYSTICK })));
        assert_eq!(on_stick("turn_left"), Some((st_id.clone(), Src::Axis { dev: 0, code: 0x10, half: Half::Neg })));
        assert_eq!(on_stick("gear"), Some((st_id.clone(), Src::Button { dev: 0, code: BTN_JOYSTICK + 3 })));
        assert!(!b.map.contains_key("prop"));
        let sd = b.devs.iter().position(|d| d.id == st_id).unwrap();
        assert!(!b.cal_of(sd, 1).invert && !b.cal_of(sd, 0).invert && !b.cal_of(sd, 5).invert && b.cal_of(sd, 6).invert);
        let slots = b.slots(&lives);
        let read = |lives: &[Live], id: &str| b.read(FLY.iter().find(|c| c.id == id).unwrap(), &slots, lives);
        sp.send(&[(EV_ABS, 1, 1023), (EV_ABS, 6, 0)]);
        poll(&mut lives);
        assert!(read(&lives, "pitch") > 0.9 && read(&lives, "throttle") > 0.99, "pulled back, throttle open");
        sp.send(&[(EV_ABS, 6, 255)]);
        poll(&mut lives);
        assert!(read(&lives, "throttle") < 0.01, "closed");
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &|_| true), None);
        let Some(Outcome::Save(saved)) = p.activate(&RowId::Save, &lives) else { panic!("save") };
        assert_eq!(saved, b);
    }

    #[test]
    fn the_rudder_step_takes_a_twist_that_swung_while_it_armed() {
        const FLY: &[Cmd] = &[
            Cmd { id: "pitch", label: "Pitch (elevator)", kind: Kind::Axis, prompt: "pull the stick back" },
            Cmd { id: "roll", label: "Roll (ailerons)", kind: Kind::Axis, prompt: "move the stick to the right" },
            Cmd { id: "rudder", label: "Rudder", kind: Kind::Axis, prompt: "push the right rudder pedal (or twist the stick to the right)" },
            Cmd { id: "throttle", label: "Throttle", kind: Kind::Lever, prompt: "push the throttle forward (open)" },
        ];
        let run_case = |partial: bool| {
            let (st, sp) = dev("evdev:/by-id/stick", "stick3d");
            let mut lives = vec![st];
            let mut p = Panel::new(FLY, Binds::default(), Binds::default());
            p.activate(&RowId::Wizard, &lives);
            let step_of = |p: &Panel| p.wizard.as_ref().unwrap().step;
            let ramp = |lives: &mut Vec<Live>, p: &mut Panel, code: u16, from: i32, to: i32, n: i32| {
                for k in 1..=n { sp.send(&[(EV_ABS, code, from + (to - from) * k / n)]); run(p, lives, 1); }
            };
            run(&mut p, &mut lives, ARM_TICKS as usize + 2);
            ramp(&mut lives, &mut p, 1, 531, 1023, 10);
            ramp(&mut lives, &mut p, 1, 1023, 531, 6);
            assert_eq!(step_of(&p), 1, "pitch");
            run(&mut p, &mut lives, ARM_TICKS as usize + 2);
            for k in 1..=10 { sp.send(&[(EV_ABS, 0, 509 + (1023 - 509) * k / 10), (EV_ABS, 5, 120 + 3 * k)]); run(&mut p, &mut lives, 1); }
            assert_eq!(step_of(&p), 2, "roll");
            for (x, rz) in [(900, 200), (700, 40), (560, 170), (509, 90), (509, 140), (509, 110), (509, 128), (509, 131), (509, 130)] {
                sp.send(&[(EV_ABS, 0, x), (EV_ABS, 5, rz)]);
                run(&mut p, &mut lives, 1);
            }
            run(&mut p, &mut lives, 12);
            let top = if partial { 188 } else { 255 };
            ramp(&mut lives, &mut p, 5, 130, top, 12);
            let w = p.wizard.as_ref().unwrap();
            let live = w.rows(&p, &lives).into_iter().find(|r| r.id == RowId::Device(0)).map(|r| r.value).unwrap_or_default();
            run(&mut p, &mut lives, 12);
            (p, live)
        };
        for partial in [false, true] {
            let (p, live) = run_case(partial);
            let w = p.wizard.as_ref().unwrap();
            assert_eq!(w.step, 3, "partial {partial}: the rudder step took the twist: {}", w.msg);
            assert_eq!(w.work.map.get("rudder").map(|s| s.with_dev(0)), Some(Src::Axis { dev: 0, code: 5, half: Half::Full }), "partial {partial}");
            assert!(!w.work.cal_of(0, 5).invert, "twisted right reads positive");
            if !partial { assert!(live.contains("axis 3 (RZ) +"), "the live line shows the twist: {live}"); }
            let note = w.rows(&p, &[]).into_iter().find(|r| r.id == RowId::Note).map(|r| r.label).unwrap_or_default();
            assert!(note.contains("Throttle: push the throttle forward (open)."), "{note}");
        }
    }

    #[test]
    fn a_problem_in_the_assignments_is_said_plainly() {
        const FLY: &[Cmd] = &[
            Cmd { id: "pitch", label: "Pitch (elevator)", kind: Kind::Axis, prompt: "" },
            Cmd { id: "roll", label: "Roll (ailerons)", kind: Kind::Axis, prompt: "" },
            Cmd { id: "throttle", label: "Throttle", kind: Kind::Lever, prompt: "" },
        ];
        let (st, _) = dev("evdev:/by-id/stick", "stick3d");
        let all = |_: &DevRef| true;
        let mut b = Binds::default();
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &all).as_deref(), Some("Pitch (elevator) has no control"));
        b.assign("pitch", &st, Src::Axis { dev: 0, code: 1, half: Half::Full }, Some(false));
        b.assign("roll", &st, Src::Axis { dev: 0, code: 1, half: Half::Full }, Some(false));
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &all).as_deref(), Some("Pitch (elevator) and Roll (ailerons) are on the same axis"));
        b.assign("roll", &st, Src::Button { dev: 0, code: BTN_JOYSTICK }, None);
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &all).as_deref(), Some("Roll (ailerons) is on a button, not an axis"));
        b.assign("roll", &st, Src::Axis { dev: 0, code: 0, half: Half::Full }, Some(false));
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &all), None);
        assert_eq!(b.problem(FLY, &["pitch", "roll"], &|_| false).as_deref(), Some("the controller of Pitch (elevator) is not plugged in"));
        b.cal.insert((0, 0), Cal { min: 0.1, centre: 0.12, max: 0.2, invert: false, dead: 0.0 });
        assert!(b.problem(FLY, &["pitch", "roll"], &all).is_some_and(|p| p.contains("calibration of Roll")));
        assert!(plugged_in(&DevRef { id: "sdl:0".into(), name: String::new() }) && !plugged_in(&DevRef { id: "evdev:/nonexistent/by-id/x".into(), name: String::new() }));
    }

    #[test]
    fn labels_say_the_kind_not_the_product() {
        let (w, _) = dev("a", "wheel");
        let (s1, _) = dev("b", "stick");
        let (s2, _) = dev("c", "stick");
        let (pd, _) = dev("d", "pedals");
        let (sh, _) = dev("e", "shifter");
        assert_eq!(device_labels(&[w, s1, s2, pd, sh]), vec!["Wheel", "Joystick 1", "Joystick 2", "Pedals", "Shifter / buttons"]);
        let b = Bar { v: 0.0, lo: -1.0, mid: 0.0, hi: 1.0, marks: true };
        assert_eq!(bar_text(&b, 5).chars().count(), 5);
    }
}
