// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::val::{py_repr, rnd};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctrl {
    pub axis: i64,
    pub a: f64,
    pub b: f64,
}
impl Ctrl {
    pub fn new(axis: i64, a: f64, b: f64) -> Ctrl {
        Ctrl { axis, a, b }
    }
    pub fn norm(&self, axes: &[f64]) -> f64 {
        if self.axis < 1 || self.axis as usize > axes.len() {
            return 0.0;
        }
        let d = self.b - self.a;
        if d.abs() < 1e-6 { 0.0 } else { (axes[self.axis as usize - 1] - self.a) / d }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JoyMap {
    pub steer: Ctrl,
    pub throttle: Ctrl,
    pub brake: Ctrl,
    pub clutch: Ctrl,
    pub up_btn: i64,
    pub dn_btn: i64,
    pub clutch_btn: i64,
    pub fullscreen_btn: i64,
    pub map_btn: i64,
    pub aidrive_btn: i64,
    pub pause_btn: i64,
    pub autoshift_btn: i64,
    pub look_left_btn: i64,
    pub look_right_btn: i64,
    pub look_back_btn: i64,
    pub deadzone: f64,
    pub wheel_half_deg: f64,
}
impl Default for JoyMap {
    fn default() -> Self {
        JoyMap {
            steer: Ctrl::new(1, -1.0, 1.0),
            throttle: Ctrl::new(2, 0.0, -1.0),
            brake: Ctrl::new(2, 0.0, 1.0),
            clutch: Ctrl::new(0, 0.0, 1.0),
            up_btn: 1,
            dn_btn: 2,
            clutch_btn: 3,
            fullscreen_btn: 0,
            map_btn: 0,
            aidrive_btn: 0,
            pause_btn: 0,
            autoshift_btn: 0,
            look_left_btn: 0,
            look_right_btn: 0,
            look_back_btn: 0,
            deadzone: 0.06,
            wheel_half_deg: 0.0,
        }
    }
}

impl JoyMap {
    pub fn class_default(class: crate::evdev::DevClass, naxes: usize) -> Option<JoyMap> {
        use crate::evdev::DevClass;
        match class {
            DevClass::Wheel => Some(JoyMap {
                steer: Ctrl::new(1, -0.99701, 0.99637), throttle: Ctrl::new(2, 1.0, -0.99804), brake: Ctrl::new(4, 1.0, 0.29814), clutch: Ctrl::new(3, 0.99609, -0.99609),
                up_btn: 2, dn_btn: 1, clutch_btn: 0, ..JoyMap::default()
            }),
            DevClass::Stick => { let _ = naxes; Some(JoyMap { clutch: Ctrl::new(0, 0.0, 1.0), clutch_btn: 0, ..JoyMap::default() }) }
            DevClass::Pad => Some(JoyMap::pad_default(if naxes >= 6 { &[0, 1, 2, 3, 4, 5] } else { &[0, 1, 3, 4] }, &PAD_BUTTONS_XPAD)),
            DevClass::Unknown => None,
        }
    }

    pub fn pad_default(axis_codes: &[u16], btn_codes: &[u16]) -> JoyMap {
        let ax = |c: u16| axis_codes.iter().position(|a| *a == c).map_or(0, |i| i as i64 + 1);
        let bt = |c: u16| btn_codes.iter().position(|b| *b == c).map_or(0, |i| i as i64 + 1);
        let (z, rz, rx, ry) = (ax(2), ax(5), ax(3), ax(4));
        let (throttle, brake) = if rx >= 1 && ry >= 1 && z >= 1 && rz >= 1 {
            (Ctrl::new(rz, -1.0, 1.0), Ctrl::new(z, -1.0, 1.0))
        } else {
            let y = if ry >= 1 { ry } else if rz >= 1 { rz } else { ax(1) };
            (Ctrl::new(y, 0.0, -1.0), Ctrl::new(y, 0.0, 1.0))
        };
        let (a, b, x, y, lb, rb, back, start) = if bt(0x130) >= 1 {
            (bt(0x130), bt(0x131), bt(0x133), bt(0x134), bt(0x136), bt(0x137), bt(0x13a), bt(0x13b))
        } else {
            (1, 2, 3, 4, 5, 6, 9, 10)
        };
        let _ = a;
        let (l3, r3) = if bt(0x130) >= 1 { (bt(0x13d), bt(0x13e)) } else { (0, 0) };
        JoyMap { steer: Ctrl::new(ax(0).max(1), -1.0, 1.0), throttle, brake, clutch: Ctrl::new(0, 0.0, 1.0), up_btn: rb, dn_btn: lb, clutch_btn: b,
                 autoshift_btn: y, aidrive_btn: x, map_btn: back, pause_btn: start, fullscreen_btn: 0, look_left_btn: l3, look_right_btn: r3, look_back_btn: 0, deadzone: 0.1, wheel_half_deg: 0.0 }
    }

    pub fn pad_button_name(btn_codes: &[u16], i: i64) -> Option<&'static str> {
        let c = *btn_codes.get(usize::try_from(i - 1).ok()?)?;
        Some(match c { 0x130 => "A", 0x131 => "B", 0x133 => "X", 0x134 => "Y", 0x136 => "LB", 0x137 => "RB", 0x13a => "Back", 0x13b => "Start", 0x13d => "L3", 0x13e => "R3", _ => return None })
    }

    pub fn manual_ready(&self, naxes: usize) -> bool {
        self.up_btn >= 1 && self.dn_btn >= 1
    }

    pub fn clutch_axis_on(&self, naxes: usize) -> bool {
        self.clutch.axis >= 1 && self.clutch.axis as usize <= naxes
    }

    pub fn auto_clutch(&self, naxes: usize) -> bool {
        !self.clutch_axis_on(naxes)
    }

    pub fn clutch_held_at_rest(&self, rest: &[f64]) -> Option<(i64, f64)> {
        if !self.clutch_axis_on(rest.len()) { return None; }
        let v = self.clutch.norm(rest).clamp(0.0, 1.0);
        (v >= 0.5).then_some((self.clutch.axis, v))
    }

    pub fn without_clutch(&self) -> JoyMap {
        JoyMap { clutch: Ctrl::new(0, 0.0, 1.0), clutch_btn: 0, ..self.clone() }
    }

    pub fn shared_pedal_held(&self, rest: &[f64]) -> bool {
        if self.throttle.axis < 1 || self.throttle.axis != self.brake.axis || rest.len() < self.brake.axis as usize {
            return false;
        }
        let (_, t, b, _, _, _) = self.apply(rest, &[]);
        t >= 0.5 || b >= 0.5
    }

    pub fn class_default_rest(class: crate::evdev::DevClass, rest: &[f64]) -> Option<JoyMap> {
        use crate::evdev::DevClass;
        let at_end = |i: usize| rest.get(i).is_some_and(|v| v.abs() >= 0.9);
        let pedals = class == DevClass::Wheel || (class == DevClass::Stick && rest.len() >= 3 && at_end(1));
        if !pedals || rest.is_empty() {
            return JoyMap::class_default(class, rest.len());
        }
        let mut m = JoyMap::class_default(DevClass::Wheel, rest.len())?;
        if rest.len() == 3 {
            m.brake = Ctrl::new(3, m.brake.a, m.brake.b);
            m.clutch = Ctrl::new(0, 0.0, 1.0);
        }
        let mirror = |c: &mut Ctrl| if c.axis >= 1 && rest.get(c.axis as usize - 1).is_some_and(|v| *v <= -0.9) { c.a = -c.a; c.b = -c.b; };
        mirror(&mut m.throttle);
        mirror(&mut m.brake);
        mirror(&mut m.clutch);
        Some(m)
    }
}

pub const PAD_BUTTONS_XPAD: [u16; 11] = [0x130, 0x131, 0x133, 0x134, 0x136, 0x137, 0x13a, 0x13b, 0x13c, 0x13d, 0x13e];

pub type Mapped = (f64, f64, f64, f64, bool, bool);

impl JoyMap {
    pub fn apply(&self, axes: &[f64], btns: &[i64]) -> Mapped {
        let clamp = |v: f64, lo: f64, hi: f64| lo.max(hi.min(v));
        let mut s = clamp(1.0 - 2.0 * self.steer.norm(axes), -1.0, 1.0);
        if s.abs() < self.deadzone {
            s = 0.0;
        }
        let mut thr = clamp(self.throttle.norm(axes), 0.0, 1.0);
        if thr < self.deadzone {
            thr = 0.0;
        }
        let mut brk = clamp(self.brake.norm(axes), 0.0, 1.0);
        if brk < self.deadzone {
            brk = 0.0;
        }
        let btn = |i: i64| i >= 1 && i as usize <= btns.len() && btns[i as usize - 1] != 0;
        let clu = if self.clutch.axis >= 1 { clamp(self.clutch.norm(axes), 0.0, 1.0) } else if btn(self.clutch_btn) { 1.0 } else { 0.0 };
        (s, thr, brk, clu, btn(self.up_btn), btn(self.dn_btn))
    }

    pub fn to_text(&self, meta: &[(String, String)]) -> String {
        let mut o = String::from("# zand_racer joystick config \u{2014} generated by juliaRacer.py\n");
        for (k, v) in meta {
            o.push_str(&format!("{k} {v}\n"));
        }
        for (nm, c) in [("steer", &self.steer), ("throttle", &self.throttle), ("brake", &self.brake), ("clutch", &self.clutch)] {
            o.push_str(&format!("{nm}.axis {}\n{nm}.a {}\n{nm}.b {}\n", c.axis, py_repr(c.a), py_repr(c.b)));
        }
        o.push_str(&format!("up_btn {}\ndn_btn {}\n", self.up_btn, self.dn_btn));
        o.push_str(&format!("clutch_btn {}\ndeadzone {}\n", self.clutch_btn, py_repr(self.deadzone)));
        for (k, v) in [("fullscreen_btn", self.fullscreen_btn), ("map_btn", self.map_btn), ("aidrive_btn", self.aidrive_btn), ("pause_btn", self.pause_btn), ("autoshift_btn", self.autoshift_btn),
                       ("look_left_btn", self.look_left_btn), ("look_right_btn", self.look_right_btn), ("look_back_btn", self.look_back_btn)] {
            if v > 0 {
                o.push_str(&format!("{k} {v}\n"));
            }
        }
        if self.wheel_half_deg > 0.0 {
            o.push_str(&format!("wheel_half_deg {}\n", py_repr(self.wheel_half_deg)));
        }
        o
    }
    pub fn save(&self, path: &Path, meta: &[(String, String)]) -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(path, self.to_text(meta))
    }
    pub fn load(path: &Path) -> JoyMap {
        let mut m = JoyMap::default();
        if !path.is_file() {
            return m;
        }
        let mut d: BTreeMap<String, f64> = BTreeMap::new();
        for ln in String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).lines() {
            let ln = ln.trim();
            if ln.is_empty() || ln.starts_with('#') {
                continue;
            }
            let p: Vec<&str> = ln.split_whitespace().collect();
            if p.len() >= 2 {
                if let Ok(v) = p[1].parse::<f64>() {
                    d.insert(p[0].to_string(), v);
                }
            }
        }
        let ctrl = |nm: &str, df: &Ctrl| Ctrl::new(d.get(&format!("{nm}.axis")).map_or(df.axis, |v| rnd(*v) as i64), *d.get(&format!("{nm}.a")).unwrap_or(&df.a), *d.get(&format!("{nm}.b")).unwrap_or(&df.b));
        m.steer = ctrl("steer", &m.steer);
        m.throttle = ctrl("throttle", &m.throttle);
        m.brake = ctrl("brake", &m.brake);
        m.clutch = ctrl("clutch", &m.clutch);
        let ri = |k: &str, df: i64| d.get(k).map_or(df, |v| rnd(*v) as i64);
        m.up_btn = ri("up_btn", m.up_btn);
        m.dn_btn = ri("dn_btn", m.dn_btn);
        m.clutch_btn = ri("clutch_btn", m.clutch_btn);
        m.fullscreen_btn = ri("fullscreen_btn", 0);
        m.map_btn = ri("map_btn", 0);
        m.aidrive_btn = ri("aidrive_btn", 0);
        m.pause_btn = ri("pause_btn", 0);
        m.autoshift_btn = ri("autoshift_btn", 0);
        m.look_left_btn = ri("look_left_btn", 0);
        m.look_right_btn = ri("look_right_btn", 0);
        m.look_back_btn = ri("look_back_btn", 0);
        m.deadzone = *d.get("deadzone").unwrap_or(&m.deadzone);
        m.wheel_half_deg = *d.get("wheel_half_deg").unwrap_or(&0.0);
        m
    }
    fn key(&self) -> Vec<f64> {
        let c = |x: &Ctrl| [x.axis as f64, x.a, x.b];
        let mut v = vec![];
        for x in [&self.steer, &self.throttle, &self.brake, &self.clutch] {
            v.extend(c(x));
        }
        v.extend([self.up_btn as f64, self.dn_btn as f64, self.clutch_btn as f64, self.deadzone, self.wheel_half_deg]);
        v
    }
}

pub fn load_meta(path: &Path) -> BTreeMap<String, String> {
    let mut d = BTreeMap::new();
    if !path.is_file() {
        return d;
    }
    for ln in String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).lines() {
        let ln = ln.trim();
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let (k, v) = match ln.split_once(char::is_whitespace) {
            Some((k, v)) => (k, v.trim()),
            None => (ln, ""),
        };
        if v.parse::<f64>().is_err() {
            d.insert(k.to_string(), v.to_string());
        }
    }
    d
}

#[derive(Clone, Debug)]
pub struct CalPaths {
    pub conf: PathBuf,
    pub profile_dir: PathBuf,
    pub builtin_dir: PathBuf,
}

fn sorted_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    v.sort();
    v
}

impl CalPaths {
    pub fn for_seat(&self, seat: usize, name: &str) -> CalPaths {
        if seat <= 1 || load_meta(&self.conf).get("device").is_some_and(|d| d == name) {
            return self.clone();
        }
        CalPaths { conf: self.conf.with_file_name("joystick.conf (the first seat's)"), ..self.clone() }
    }

    pub fn assigned_on(&self, name: &str) -> bool {
        let Some(dir) = self.conf.parent() else { return false };
        !name.is_empty() && crate::controls::Binds::load(&crate::controls::conf_path(dir)).is_some_and(|b| !b.is_empty() && b.devs.iter().any(|d| d.name == name))
    }

    pub fn device_file(&self, name: &str) -> PathBuf {
        self.profile_dir.join(format!("{}.conf", name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect::<String>()))
    }
    pub fn builtin_profiles(&self) -> Vec<(String, String, PathBuf)> {
        let mut out = vec![];
        if self.builtin_dir.is_dir() {
            for f in sorted_names(&self.builtin_dir) {
                if f.ends_with(".conf") {
                    let p = self.builtin_dir.join(&f);
                    let m = load_meta(&p);
                    out.push((m.get("label").cloned().unwrap_or(f.clone()), m.get("match").cloned().unwrap_or_default(), p));
                }
            }
        }
        out.sort();
        out
    }
    pub fn saved_profiles(&self) -> Vec<(String, PathBuf)> {
        let mut out: Vec<(String, PathBuf)> = self.builtin_profiles().into_iter().map(|(l, _, p)| (format!("{l}  (built-in)"), p)).collect();
        if self.profile_dir.is_dir() {
            for f in sorted_names(&self.profile_dir) {
                if f.ends_with(".conf") {
                    let p = self.profile_dir.join(&f);
                    let m = load_meta(&p);
                    let stem = f[..f.len() - 5].replace('_', " ");
                    out.push((format!("{}  (your calibration)", m.get("label").or(m.get("device")).cloned().unwrap_or(stem)), p));
                }
            }
        }
        out
    }
    pub fn profile_for(&self, name: &str) -> Option<(String, PathBuf)> {
        let n = name.to_lowercase();
        for (lab, mt, p) in self.builtin_profiles() {
            let w: Vec<String> = mt.to_lowercase().split_whitespace().map(|s| s.to_string()).collect();
            if !w.is_empty() && w.iter().all(|x| n.contains(x.as_str())) {
                return Some((lab, p));
            }
        }
        None
    }
    pub fn legacy_owner(&self) -> Option<PathBuf> {
        if !self.profile_dir.is_dir() {
            return None;
        }
        let k = JoyMap::load(&self.conf).key();
        for f in sorted_names(&self.profile_dir) {
            let p = self.profile_dir.join(&f);
            if f.ends_with(".conf") && JoyMap::load(&p).key() == k {
                return Some(p);
            }
        }
        None
    }
    pub fn resolve(&self, name: &str, default_match: &str) -> (JoyMap, String) {
        self.resolve_class(name, default_match, crate::evdev::DevClass::Unknown, 0)
    }
    pub fn resolve_class(&self, name: &str, default_match: &str, class: crate::evdev::DevClass, naxes: usize) -> (JoyMap, String) {
        self.resolve_rest(name, default_match, class, &vec![0.0; naxes])
    }
    pub fn resolve_rest(&self, name: &str, default_match: &str, class: crate::evdev::DevClass, rest: &[f64]) -> (JoyMap, String) {
        let (m, src) = self.resolve_rest_as_saved(name, default_match, class, rest);
        if class != crate::evdev::DevClass::Unknown && m.shared_pedal_held(rest) {
            let cl = if class == crate::evdev::DevClass::Stick && rest.len() >= 3 { class } else { crate::evdev::DevClass::Wheel };
            if let Some(d) = JoyMap::class_default_rest(cl, rest).filter(|d| !d.shared_pedal_held(rest)) {
                return (d, format!("built-in wheel default: {src} put throttle and brake on axis {}, which rests at the end of its travel (the brake would be held) -- calibrate in the launcher", m.brake.axis));
            }
        }
        (m, src)
    }
    fn resolve_rest_as_saved(&self, name: &str, default_match: &str, class: crate::evdev::DevClass, rest: &[f64]) -> (JoyMap, String) {
        let naxes = rest.len();
        let conf = &self.conf;
        let meta = load_meta(conf);
        let mode = meta.get("mode").cloned().unwrap_or_default();
        if conf.is_file() && mode == "profile" {
            return (JoyMap::load(conf), format!("saved profile \"{}\"{}", meta.get("label").map_or("?", |s| s.as_str()), if name.is_empty() { String::new() } else { format!(" on \"{name}\"") }));
        }
        if conf.is_file() && mode != "autodetect" {
            let owner = self.legacy_owner();
            if name.is_empty() || owner.is_none() || owner == Some(self.device_file(name)) {
                return (JoyMap::load(conf), "joystick.conf".into());
            }
        }
        let dev = meta.get("device").cloned().unwrap_or_default();
        if conf.is_file() && (name.is_empty() || dev == name) {
            return (JoyMap::load(conf), format!("autodetect: calibration of \"{}\"", if dev.is_empty() { "?" } else { &dev }));
        }
        if !name.is_empty() && self.device_file(name).is_file() {
            return (JoyMap::load(&self.device_file(name)), format!("autodetect: saved calibration of \"{name}\""));
        }
        if let Some((lab, p)) = self.profile_for(name) {
            return (JoyMap::load(&p), format!("autodetected {lab} (\"{name}\")"));
        }
        let dflt: Vec<PathBuf> = self.builtin_profiles().into_iter().filter(|(l, _, _)| !default_match.is_empty() && l.to_lowercase().contains(default_match)).map(|x| x.2).collect();
        if dflt.is_empty() && !name.is_empty() {
            if let Some(m) = JoyMap::class_default_rest(class, rest) {
                let wheel = class == crate::evdev::DevClass::Wheel || m.brake.axis != m.throttle.axis;
                let what = if class == crate::evdev::DevClass::Pad { "gamepad" } else if wheel { "wheel" } else { "flight stick" };
                return (m, format!("built-in {what} default for \"{name}\" (not calibrated: use Calibrate in the launcher)"));
            }
        }
        (
            dflt.first().map_or(JoyMap::default(), |p| JoyMap::load(p)),
            if name.is_empty() { "default joystick profile (no controller found)".into() } else { format!("default joystick profile -- UNKNOWN controller \"{name}\": calibrate it in the launcher") },
        )
    }
}

pub fn needs_calibration(joy: &Joy, map: &JoyMap, src: &str) -> Option<String> {
    if !joy.present { return None; }
    let n = joy.axes.len() as i64;
    let on = |c: &Ctrl| c.axis >= 1 && c.axis <= n;
    if on(&map.clutch) && map.clutch.axis == map.throttle.axis {
        return Some("its clutch is on the accelerator's axis".into());
    }
    if on(&map.clutch) && map.clutch.axis == map.brake.axis {
        return Some("its clutch is on the brake's axis".into());
    }
    if on(&map.steer) && (map.steer.axis == map.throttle.axis || map.steer.axis == map.brake.axis) {
        return Some("its steering shares an axis with a pedal".into());
    }
    if map.shared_pedal_held(&joy.axes) {
        return Some("its accelerator and brake share an axis that rests at one end (the brake would be held)".into());
    }
    let (_, thr, brk, clu, _, _) = map.apply(&joy.axes, &[]);
    for (what, v, c) in [("accelerator", thr, &map.throttle), ("brake", brk, &map.brake), ("clutch", clu, &map.clutch)] {
        if v >= 0.6 {
            let why = if what == "clutch" { "a slider left at its end, a wrong axis, or the wrong way round. Press No clutch to drive without one: the gearbox then works the clutch itself" } else { "a wrong axis, or the wrong way round" };
            return Some(format!("its {what} reads {} (axis {}) with your feet off the pedals ({why})", pct(v), c.axis));
        }
    }
    let saved = !(src.contains("not calibrated") || src.contains("calibrate in the launcher") || src.contains("calibrate it in the launcher") || src.starts_with("default joystick profile"));
    if !saved && joy.class != crate::evdev::DevClass::Pad {
        return Some(format!("\"{}\" has no saved calibration", if joy.name.is_empty() { "your controller" } else { joy.name.as_str() }));
    }
    None
}

pub fn clutch_problem(why: &str) -> bool {
    why.starts_with("its clutch")
}

pub const CENTRED_FRAC: f64 = 0.0;
fn centred_lo() -> f64 {
    1.0 - 2f64.powf(-0.5)
}
const MIN_RANGE: f64 = 0.2;
const END: f64 = 0.02;

#[derive(Clone, Debug, Default)]
pub struct Sweep {
    pub centre: Vec<f64>,
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
}
impl Sweep {
    pub fn start(&mut self, axes: &[f64]) {
        self.centre = axes.to_vec();
        self.lo = axes.to_vec();
        self.hi = axes.to_vec();
    }
    pub fn update(&mut self, axes: &[f64]) {
        if axes.len() != self.centre.len() {
            return;
        }
        for (i, v) in axes.iter().enumerate() {
            if *v < self.lo[i] {
                self.lo[i] = *v;
            }
            if *v > self.hi[i] {
                self.hi[i] = *v;
            }
        }
    }
    pub fn range(&self, i: usize) -> f64 {
        self.hi[i] - self.lo[i]
    }
    pub fn kind(&self, i: usize) -> Option<&'static str> {
        let r = self.range(i);
        if r < MIN_RANGE {
            return None;
        }
        let p = (self.centre[i] - self.lo[i]) / r;
        if centred_lo() <= p && p <= 1.0 - centred_lo() {
            return Some("centred");
        }
        let c = self.centre[i];
        if c.abs() <= 0.25 && self.lo[i] < c - 0.1 && self.hi[i] > c + 0.1 {
            return Some("centred");
        }
        Some("pedal")
    }
    pub fn travel(&self, i: usize, v: f64) -> f64 {
        let c = self.centre[i];
        let end = if v >= c { self.hi[i] } else { self.lo[i] };
        if (end - c).abs() < 1e-9 { 0.0 } else { (v - c) / (end - c) }
    }
    pub fn rest_end(&self, i: usize) -> f64 {
        let c = self.centre[i];
        if (c - self.lo[i]) < (self.hi[i] - c) { self.lo[i] } else { self.hi[i] }
    }
    pub fn pull(&self, i: usize, v: f64) -> f64 {
        if self.kind(i) == Some("pedal") {
            let r = self.range(i);
            return if r < 1e-9 { 0.0 } else { (v - self.rest_end(i)).abs() / r };
        }
        self.travel(i, v).abs()
    }
    pub fn pedal_ctrl(&self, i: usize, v: f64) -> (f64, f64) {
        let c = self.centre[i];
        let (rest, far) = if self.kind(i) == Some("pedal") {
            let rest = self.rest_end(i);
            (rest, if rest == self.lo[i] { self.hi[i] } else { self.lo[i] })
        } else {
            (c, if v >= c { self.hi[i] } else { self.lo[i] })
        };
        let d = far - rest;
        (rest + END * d, far - END * d)
    }
    pub fn steer_ctrl(&self, i: usize, left_value: f64) -> (f64, f64) {
        let c = self.centre[i];
        let h = (c - self.lo[i]).min(self.hi[i] - c) * (1.0 - END);
        if left_value < c { (c - h, c + h) } else { (c + h, c - h) }
    }
}

pub const STEPS: [&str; 20] = ["idle", "rest", "sweep", "steer", "wheel90", "throttle", "brake", "clutch", "clutch_btn", "up", "dn", "fs", "map", "aidrive", "pause", "autoshift", "look_left", "look_right", "look_back", "done"];
const BUTTON_STEPS: [&str; 11] = ["up", "dn", "clutch_btn", "fs", "map", "aidrive", "pause", "autoshift", "look_left", "look_right", "look_back"];
const PRESS_STEER: f64 = 0.15;
const PEDAL_PRESS: f64 = 0.25;
const RELEASED: f64 = 0.2;
const REST_STILL: f64 = 0.05;
const ARM_FRAMES: i64 = 20;
const PARK_TOL: f64 = 0.03;
const PARK_FRAMES: i64 = 10;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Joy {
    pub present: bool,
    pub name: String,
    pub class: crate::evdev::DevClass,
    pub axes: Vec<f64>,
    pub buttons: Vec<i64>,
}

pub struct Calibrator {
    pub paths: CalPaths,
    pub default_match: String,
    pub work: JoyMap,
    pub sweep: Sweep,
    pub step: usize,
    pub capl: String,
    pub using: String,
    pub joy: Joy,
    pub profiles: Vec<(String, PathBuf)>,
    pub date: String,
    used: BTreeSet<(usize, i64)>,
    pub prev: JoyMap,
    pub skipped: Vec<&'static str>,
    hist: Vec<usize>,
    used_by: Vec<(&'static str, (usize, i64))>,
    btn_armed: bool,
    btn_armed_axis: bool,
    btn_held: BTreeSet<usize>,
    ax_armed: bool,
    still: i64,
    using_name: Option<String>,
    steady: Vec<i64>,
    last_ax: Vec<f64>,
    parked_at: Vec<Option<f64>>,
}

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

impl Calibrator {
    pub fn new(paths: CalPaths, default_match: &str, date: &str) -> Calibrator {
        let profiles = paths.saved_profiles();
        let mut c = Calibrator { work: JoyMap::load(&paths.conf), paths, default_match: default_match.to_lowercase(), sweep: Sweep::default(), step: 0, capl: String::new(), using: String::new(),
            joy: Joy::default(), profiles, date: date.into(), used: BTreeSet::new(), prev: JoyMap::default(), skipped: vec![], hist: vec![], used_by: vec![], btn_armed: true, btn_armed_axis: false, btn_held: BTreeSet::new(), ax_armed: false, still: 0, using_name: None, steady: vec![], last_ax: vec![], parked_at: vec![] };
        c.show_using();
        c
    }
    fn key(&self) -> &'static str {
        STEPS[self.step]
    }
    pub fn reading(&self) -> bool {
        self.step != 0 && self.key() != "done"
    }
    fn goto(&mut self, key: &str) {
        let to = STEPS.iter().position(|k| *k == key).unwrap();
        if to > self.step && self.step != 0 {
            self.hist.push(self.step);
        }
        self.step = to;
        let k = self.key();
        self.btn_armed = !BUTTON_STEPS.contains(&k);
        self.btn_held.clear();
        self.btn_armed_axis = false;
        self.ax_armed = false;
        self.still = 0;
        self.parked_at.clear();
        if k == "done" {
            self.capl = if self.skipped.is_empty() {
                "Calibration captured. Review the preview, then Save.".into()
            } else {
                format!("Calibration captured. Skipped (kept as they were): {}. Review the preview, then Save.", self.skipped.join(", "))
            };
        }
    }

    pub fn command_name(key: &str) -> &'static str {
        match key {
            "rest" => "rest position",
            "sweep" => "travel sweep",
            "steer" => "steering",
            "wheel90" => "wheel range",
            "throttle" => "accelerator",
            "brake" => "brake",
            "clutch" | "clutch_btn" => "clutch",
            "up" => "shift up",
            "dn" => "shift down",
            "fs" => "band button",
            "map" => "map zoom button",
            "aidrive" => "AI driver button",
            "pause" => "pause button",
            "autoshift" => "automatic gearbox button",
            "look_left" => "look left button",
            "look_right" => "look right button",
            "look_back" => "look back button",
            _ => "",
        }
    }

    pub fn skip_this(&mut self) {
        let key = self.key();
        if !self.reading() {
            return;
        }
        let p = self.prev.clone();
        match key {
            "rest" => {
                if !self.joy.axes.is_empty() {
                    self.sweep.start(&self.joy.axes.clone());
                }
            }
            "steer" => self.work.steer = p.steer,
            "wheel90" => self.work.wheel_half_deg = p.wheel_half_deg,
            "throttle" => self.work.throttle = p.throttle,
            "brake" => self.work.brake = p.brake,
            "clutch" | "clutch_btn" => {
                self.work.clutch = p.clutch;
                self.work.clutch_btn = p.clutch_btn;
            }
            "up" => self.work.up_btn = p.up_btn,
            "dn" => self.work.dn_btn = p.dn_btn,
            "fs" => self.work.fullscreen_btn = p.fullscreen_btn,
            "map" => self.work.map_btn = p.map_btn,
            "aidrive" => self.work.aidrive_btn = p.aidrive_btn,
            "pause" => self.work.pause_btn = p.pause_btn,
            "autoshift" => self.work.autoshift_btn = p.autoshift_btn,
            "look_left" => self.work.look_left_btn = p.look_left_btn,
            "look_right" => self.work.look_right_btn = p.look_right_btn,
            "look_back" => self.work.look_back_btn = p.look_back_btn,
            _ => {}
        }
        let name = Self::command_name(key);
        if !name.is_empty() && !self.skipped.contains(&name) {
            self.skipped.push(name);
        }
        let next = match key { "clutch" | "clutch_btn" => "up", _ => STEPS[self.step + 1] };
        self.goto(next);
        if self.key() != "done" {
            self.capl = format!("Skipped: {name} (kept as it was).");
        }
    }

    pub fn back(&mut self) {
        let Some(to) = self.hist.pop() else { return };
        let keys: Vec<&str> = STEPS[to..].to_vec();
        self.used_by.retain(|(k, u)| {
            let keep = !keys.contains(k);
            if !keep {
                self.used.remove(u);
            }
            keep
        });
        let name = Self::command_name(STEPS[to]);
        self.skipped.retain(|n| *n != name);
        self.step = to;
        let k = self.key();
        self.btn_armed = !BUTTON_STEPS.contains(&k);
        self.btn_held.clear();
        self.btn_armed_axis = false;
        self.ax_armed = false;
        self.still = 0;
        self.capl = format!("Back to: {}.", if name.is_empty() { "the start" } else { name });
    }
    fn show_using(&mut self) {
        let name = if self.joy.present { self.joy.name.clone() } else { String::new() };
        let (m, src) = self.paths.resolve_rest(&name, &self.default_match, self.joy.class, &self.joy.axes);
        self.using_name = Some(name);
        if self.step == 0 {
            self.work = m;
        }
        self.using = format!("The game will use: {src}");
    }
    pub fn frame(&mut self, joy: &Joy) {
        self.joy = joy.clone();
        if !joy.present {
            return;
        }
        if self.using_name.as_deref() != Some(joy.name.as_str()) {
            self.show_using();
        }
        let key = self.key();
        if key != "idle" && key != "rest" && !self.sweep.centre.is_empty() {
            self.sweep.update(&joy.axes);
        }
        if BUTTON_STEPS.contains(&key) {
            self.auto_button();
        } else if ["steer", "throttle", "brake", "clutch"].contains(&key) {
            let pressed: Vec<usize> = joy.buttons.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| i).collect();
            if !self.btn_armed_axis {
                self.btn_held = pressed.into_iter().collect();
                self.btn_armed_axis = true;
            } else if pressed.iter().any(|i| !self.btn_held.contains(i)) {
                self.btn_held = pressed.into_iter().collect();
                self.btn_armed_axis = false;
                return self.skip_this();
            } else {
                self.btn_held = pressed.into_iter().collect();
            }
            self.auto_axis();
        }
    }
    pub fn restart_wizard(&mut self) -> bool {
        if self.key() != "done" { return true; }
        self.start_wizard()
    }
    pub fn start_wizard(&mut self) -> bool {
        if !self.joy.present {
            return false;
        }
        self.prev = self.work.clone();
        self.sweep = Sweep::default();
        self.used.clear();
        self.used_by.clear();
        self.skipped.clear();
        self.hist.clear();
        self.steady.clear();
        self.last_ax.clear();
        self.parked_at.clear();
        self.goto("rest");
        true
    }
    pub fn capture(&mut self) {
        let key = self.key();
        let ax = self.joy.axes.clone();
        if ax.is_empty() {
            return;
        }
        match key {
            "rest" => {
                self.sweep.start(&ax);
                self.capl = "Rest captured. Now the sweep.".into();
                self.goto("sweep");
            }
            "sweep" => {
                let act: Vec<usize> = (0..ax.len()).filter(|i| self.sweep.kind(*i).is_some()).collect();
                if act.is_empty() {
                    self.capl = "No control has moved yet \u{2014} move each one through its full travel.".into();
                    return;
                }
                self.capl = format!("Swept: {}", act.iter().map(|i| format!("axis {} {}", i + 1, self.sweep.kind(*i).unwrap())).collect::<Vec<_>>().join(", "));
                self.goto("steer");
            }
            "wheel90" => {
                let i = self.work.steer.axis - 1;
                let d = if i >= 0 && (i as usize) < ax.len() { (ax[i as usize] - self.sweep.centre[i as usize]).abs() } else { 0.0 };
                if d < 0.02 {
                    self.capl = "The wheel hasn't turned \u{2014} turn it 90\u{b0} left, or Skip.".into();
                    return;
                }
                self.work.wheel_half_deg = crate::val::rnd1(90.0 / d);
                self.capl = format!("Wheel range {:.0}\u{b0} (lock to lock)", 2.0 * self.work.wheel_half_deg);
                self.goto("throttle");
            }
            _ => {}
        }
    }
    pub fn skip(&mut self) {
        match self.key() {
            "fs" => {
                self.work.fullscreen_btn = 0;
                self.goto("map");
            }
            "map" => {
                self.work.map_btn = 0;
                self.goto("aidrive");
            }
            "aidrive" => {
                self.work.aidrive_btn = 0;
                self.goto("pause");
            }
            "pause" => {
                self.work.pause_btn = 0;
                self.goto("autoshift");
            }
            "autoshift" => {
                self.work.autoshift_btn = 0;
                self.goto("look_left");
            }
            "look_left" => {
                self.work.look_left_btn = 0;
                self.goto("look_right");
            }
            "look_right" => {
                self.work.look_right_btn = 0;
                self.goto("look_back");
            }
            "look_back" => {
                self.work.look_back_btn = 0;
                self.goto("done");
            }
            "wheel90" => {
                self.work.wheel_half_deg = 0.0;
                self.goto("throttle");
            }
            _ => self.clutch_skip(),
        }
    }
    pub fn clutch_use_button(&mut self) {
        self.work.clutch = Ctrl::new(0, 0.0, 1.0);
        self.goto("clutch_btn");
    }
    pub fn no_clutch(&mut self) {
        if self.reading() {
            if self.key() == "clutch" { self.clutch_skip(); }
            return;
        }
        if self.key() == "done" {
            self.work = self.work.without_clutch();
            self.capl = "No clutch: the gearbox will work the clutch itself. Save to keep it.".into();
            return;
        }
        let name = if self.joy.present { self.joy.name.clone() } else { String::new() };
        if let Some(dir) = self.paths.conf.parent().map(|d| d.to_path_buf()) {
            let cp = crate::controls::conf_path(&dir);
            if let Some(mut b) = crate::controls::Binds::load(&cp).filter(|b| !b.is_empty() && b.devs.iter().any(|d| d.name == name)) {
                b.map.remove("clutch");
                let _ = b.save(&cp, crate::controls::TITLE);
                self.capl = "No clutch: the assigned controls have none now; the gearbox works the clutch itself.".into();
                return;
            }
        }
        let (m, _) = self.paths.resolve_rest(&name, &self.default_match, self.joy.class, &self.joy.axes);
        self.work = m.without_clutch();
        let save_was = self.step;
        self.step = 0;
        self.save();
        self.step = save_was;
        self.capl = format!("No clutch: the gearbox works the clutch itself. {}", self.capl);
    }
    pub fn clutch_skip(&mut self) {
        self.work.clutch = Ctrl::new(0, 0.0, 1.0);
        self.work.clutch_btn = 0;
        self.goto("up");
    }

    fn auto_axis(&mut self) {
        let key = self.key();
        let ax = self.joy.axes.clone();
        if ax.len() != self.sweep.centre.len() {
            return;
        }
        let sw = self.sweep.clone();
        if self.last_ax.len() != ax.len() {
            self.last_ax = ax.clone();
            self.steady = vec![0; ax.len()];
        }
        for i in 0..ax.len() {
            if (ax[i] - self.last_ax[i]).abs() <= PARK_TOL { self.steady[i] += 1; } else { self.steady[i] = 0; self.last_ax[i] = ax[i]; }
        }
        let mut tr: Vec<f64> = ax.iter().enumerate().map(|(i, v)| if sw.kind(i).is_some() { sw.pull(i, *v) } else { 0.0 }).collect();
        let steer_i = self.work.steer.axis - 1;
        if !self.ax_armed {
            let watch: Vec<usize> = if key == "steer" { (0..ax.len()).filter(|i| sw.kind(*i) == Some("centred")).collect() } else { (0..ax.len()).filter(|i| *i as i64 != steer_i).collect() };
            let lim = if key == "steer" { REST_STILL } else { RELEASED };
            let parked = |i: usize| self.steady.get(i).is_some_and(|n| *n >= PARK_FRAMES);
            let busy: Vec<usize> = watch.into_iter().filter(|i| tr[*i] >= lim && !parked(*i)).collect();
            if busy.is_empty() {
                self.still += 1;
                if self.still >= ARM_FRAMES {
                    self.ax_armed = true;
                    self.still = 0;
                    self.parked_at = (0..ax.len()).map(|i| (tr[i] >= lim).then_some(ax[i])).collect();
                    self.capl = format!("Ready -- {}", if key == "steer" { "turn the wheel LEFT.".to_string() } else { format!("press the {}.", key.to_uppercase()) });
                }
            } else {
                self.still = 0;
                let i = pymax(&busy, &tr);
                self.capl = format!("Waiting for axis {} to come back to rest ({} of its travel) -- {}", i + 1, pct(tr[i]), if key == "steer" { "centre the wheel." } else { "release it." });
            }
            return;
        }
        for i in 0..ax.len() {
            if let Some(Some(p)) = self.parked_at.get(i) {
                tr[i] = if sw.kind(i).is_some() { (sw.pull(i, ax[i]) - sw.pull(i, *p)).abs() } else { 0.0 };
            }
        }
        let side = |i: usize| -> i64 {
            if sw.kind(i) == Some("pedal") { if ax[i] >= sw.rest_end(i) { 1 } else { -1 } } else if ax[i] >= sw.centre[i] { 1 } else { -1 }
        };
        let mut cand: Vec<usize>;
        if key == "steer" {
            cand = (0..ax.len()).filter(|i| sw.kind(*i) == Some("centred")).collect();
            if cand.is_empty() {
                self.capl = "No axis was swept as a wheel/stick (centred). Click Restart and, at step 2, turn the wheel all the way LEFT and all the way RIGHT.".into();
                return;
            }
        } else {
            cand = (0..ax.len()).filter(|i| *i as i64 != steer_i && !self.used.contains(&(*i, side(*i)))).collect();
        }
        let need = if key == "steer" { PRESS_STEER } else { PEDAL_PRESS };
        if key == "steer" {
            if let Some(far) = (!cand.is_empty()).then(|| pymax(&cand, &tr)) {
                if tr[far] > 0.02 {
                    self.capl = format!("Turning: axis {} at {} -- keep turning LEFT", far + 1, pct((tr[far] / need).min(1.0)));
                }
            }
        }
        cand.retain(|i| tr[*i] >= need);
        if cand.is_empty() {
            if key != "steer" {
                let mut best: Option<(f64, i64)> = None;
                for (i, v) in ax.iter().enumerate() {
                    if i as i64 != steer_i && sw.kind(i).is_none() {
                        let d = (v - sw.centre[i]).abs();
                        if best.map_or(true, |b| (d, i as i64) > b) {
                            best = Some((d, i as i64));
                        }
                    }
                }
                let (d, i) = best.unwrap_or((0.0, -1));
                if d >= 0.01 {
                    self.capl = format!("Axis {} moves, but only {} of its range -- too little to use. If that is the {} pedal fully pressed, its signal is weak: check the pedal cable at the wheel base (unplug, replug), then Restart.", i + 1, pct(d / 2.0), key);
                }
            }
            return;
        }
        let i = pymax(&cand, &tr);
        self.used.insert((i, side(i)));
        self.used_by.push((key, (i, side(i))));
        if key == "steer" {
            let (a, b) = sw.steer_ctrl(i, ax[i]);
            self.work.steer = Ctrl::new(i as i64 + 1, a, b);
            self.capl = format!("Steer = axis {} ({}), centre {:.2}", i + 1, sw.kind(i).unwrap(), sw.centre[i]);
            self.goto("wheel90");
            return;
        }
        let (a, b) = sw.pedal_ctrl(i, ax[i]);
        let c = Ctrl::new(i as i64 + 1, a, b);
        match key {
            "throttle" => self.work.throttle = c,
            "brake" => self.work.brake = c,
            _ => {
                self.work.clutch = c;
                self.work.clutch_btn = 0;
            }
        }
        let cap = {
            let mut k = key.to_string();
            k[..1].make_ascii_uppercase();
            k
        };
        self.capl = format!("{cap} = axis {} ({}): {:.2} \u{2192} {:.2}", i + 1, sw.kind(i).unwrap(), a, b);
        self.goto(match key { "throttle" => "brake", "brake" => "clutch", _ => "up" });
    }

    fn auto_button(&mut self) {
        let bs = self.joy.buttons.clone();
        if !self.btn_armed {
            self.btn_held = bs.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| i).collect();
            self.btn_armed = true;
            return;
        }
        for (i, v) in bs.iter().enumerate() {
            if *v == 0 {
                self.btn_held.remove(&i);
            }
        }
        for (i, v) in bs.iter().enumerate() {
            if *v != 0 && !self.btn_held.contains(&i) {
                let n = i as i64 + 1;
                let w = &self.work;
                let taken = [("clutch_btn", w.clutch_btn), ("up", w.up_btn), ("dn", w.dn_btn), ("fs", w.fullscreen_btn), ("map", w.map_btn), ("aidrive", w.aidrive_btn), ("pause", w.pause_btn), ("autoshift", w.autoshift_btn),
                             ("look_left", w.look_left_btn), ("look_right", w.look_right_btn), ("look_back", w.look_back_btn)]
                    .iter().any(|(k, b)| *b == n && *k != self.key() && self.hist.iter().any(|h| STEPS[*h] == *k) && !self.skipped.contains(&Self::command_name(k)));
                if taken {
                    return self.skip_this();
                }
                let (next, text) = match self.key() {
                    "clutch_btn" => {
                        self.work.clutch_btn = n;
                        ("up", format!("Clutch button = {n}"))
                    }
                    "up" => {
                        self.work.up_btn = n;
                        ("dn", format!("Shift-up button = {n}"))
                    }
                    "dn" => {
                        self.work.dn_btn = n;
                        ("fs", format!("Shift-down button = {n}"))
                    }
                    "fs" => {
                        self.work.fullscreen_btn = n;
                        ("map", format!("Band on/off button = {n}"))
                    }
                    "map" => {
                        self.work.map_btn = n;
                        ("aidrive", format!("Map zoom button = {n}"))
                    }
                    "aidrive" => {
                        self.work.aidrive_btn = n;
                        ("pause", format!("AI driver button = {n}"))
                    }
                    "pause" => {
                        self.work.pause_btn = n;
                        ("autoshift", format!("Pause button = {n}"))
                    }
                    "autoshift" => {
                        self.work.autoshift_btn = n;
                        ("look_left", format!("Auto shift button = {n}"))
                    }
                    "look_left" => {
                        self.work.look_left_btn = n;
                        ("look_right", format!("Look left button = {n}"))
                    }
                    "look_right" => {
                        self.work.look_right_btn = n;
                        ("look_back", format!("Look right button = {n}"))
                    }
                    _ => {
                        self.work.look_back_btn = n;
                        ("done", format!("Look back button = {n}"))
                    }
                };
                self.capl = text;
                self.goto(next);
                return;
            }
        }
    }

    pub fn set_autodetect(&mut self) {
        let conf = self.paths.conf.clone();
        let mut meta = load_meta(&conf);
        if conf.is_file() && meta.get("mode").map(|s| s.as_str()) != Some("profile") {
            let m = JoyMap::load(&conf);
            meta.remove("mode");
            meta.remove("label");
            let mut mm = vec![("mode".to_string(), "autodetect".to_string())];
            if let Some(d) = meta.get("device") {
                mm.push(("device".into(), d.clone()));
            }
            let _ = m.save(&conf, &mm);
        } else {
            let _ = std::fs::create_dir_all(conf.parent().unwrap());
            let _ = std::fs::write(&conf, "# zand_racer joystick config \u{2014} generated by juliaRacer.py\nmode autodetect\n");
        }
        self.show_using();
    }
    pub fn use_profile(&mut self, idx: usize) {
        let Some((lab, path)) = self.profiles.get(idx).cloned() else { return };
        let label = lab.split("  (").next().unwrap().to_string();
        let _ = JoyMap::load(&path).save(&self.paths.conf, &[("mode".into(), "profile".into()), ("label".into(), label)]);
        self.capl = format!("Profile \"{lab}\" is in use.");
        self.show_using();
    }
    pub fn save(&mut self) {
        if self.reading() {
            self.capl = format!("Not saved: the wizard is at step {} of its {}. Finish it (Skip where offered), or click Restart.", self.step, STEPS.len() - 1);
            return;
        }
        let name = if self.joy.present { self.joy.name.clone() } else { String::new() };
        let mut meta = vec![("mode".to_string(), "autodetect".to_string())];
        if !name.is_empty() {
            meta.push(("device".into(), name.clone()));
            meta.push(("label".into(), format!("{name} {}", self.date)));
            let _ = self.work.save(&self.paths.device_file(&name), &meta);
        }
        let _ = self.work.save(&self.paths.conf, &meta);
        self.profiles = self.paths.saved_profiles();
        self.capl = format!("Saved \u{2192} {}", self.paths.conf.display());
        if let Some(d) = self.paths.conf.parent() {
            if std::fs::remove_file(crate::controls::conf_path(d)).is_ok() { self.capl.push_str(" (the assigned controls are no longer used)"); }
            crate::controls::profiles::clear_last(d);
        }
        self.show_using();
    }
}

fn pymax(idx: &[usize], tr: &[f64]) -> usize {
    let mut b = idx[0];
    for i in &idx[1..] {
        if tr[*i] > tr[b] {
            b = *i;
        }
    }
    b
}

pub const STEP_TEXT: [&str; 20] = [
    "",
    "Step 1 — CENTRE the wheel/stick and RELEASE every pedal, then click Next.",
    "Step 2 — Move EVERY control through its FULL travel: turn the wheel lock to lock (stick: every way), press each pedal to the floor and let it back, run any slider end to end. Then click Next.",
    "Step 3 — Turn the wheel (or push the stick) to the LEFT: a quarter turn is plenty.",
    "Step 4 — WHEEL: turn it exactly 90° LEFT (a quarter turn: the top of the rim at 9 o'clock) and click Capture. Joystick, or a wheel the game already knows: Skip.",
    "Step 5 — Press the ACCELERATOR fully (stick: push forward), then release.",
    "Step 6 — Press the BRAKE fully (stick: pull back), then release.",
    "Step 7 — Press the CLUTCH pedal fully, then release — or click 'Use button', or 'No clutch' (a joystick or gamepad: the gearbox then works the clutch itself).",
    "Step 7b — Press the button you want to use as CLUTCH.",
    "Step 8 — Press the SHIFT-UP paddle/button.",
    "Step 9 — Press the SHIFT-DOWN paddle/button.",
    "Step 10 — Press the button that will show/hide the control BAND during a race (the 3D view full screen, like the B key) — or Skip.",
    "Step 11 — Press the button that will cycle the MAP's zoom during a race (whole track, medium, close up; like the Z key) — or Skip.",
    "Step 12 — Press the button that will hand your car to the AI driver and back during a race (a 3 s count-down before the AI takes over; like the P key) — or Skip.",
    "Step 13 — Press the button that will PAUSE the session and resume it (like the Pause key) — or Skip.",
    "Step 14 — Press the button that will switch AUTOMATIC SHIFTING on and off during a race (like the G key) — or Skip.",
    "Step 15 — Press the button you will HOLD to LOOK LEFT during a race (like the , key) — or Skip.",
    "Step 16 — Press the button you will HOLD to LOOK RIGHT during a race (like the . key) — or Skip.",
    "Step 17 — Press the button you will HOLD to LOOK BACK during a race (or hold both look buttons; like , and . together) — or Skip.",
    "Done — review the live preview below, then Save.",
];
