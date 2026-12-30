// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::JoyMap;
use racer_sim::world::Input as SimInput;
use std::collections::HashSet;
use std::path::Path;

pub use racer_launcher::calib::{CalPaths, Ctrl};
pub use racer_launcher::evdev::DevClass;

pub const DEFAULT_STEER_RATIO: f64 = 10.0;
pub const MAXSTEER_RAD: f64 = 0.30;
pub const WHEEL_LOCK_DEG: f64 = 420.0;
pub const KEY_STEER_RATE: f64 = 2.5;
pub const KEY_RETURN_RATE: f64 = 4.0;
pub const MOUSE_SPAN: f64 = 0.35;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerInput {
    pub steer: f64,
    pub throttle: f64,
    pub brake: f64,
    pub clutch: f64,
    pub shift_up: bool,
    pub shift_down: bool,
    pub look: f64,
    pub look_back: bool,
    pub toggle_view: bool,
    pub toggle_auto: bool,
    pub toggle_band: bool,
    pub cycle_map: bool,
    pub toggle_ai: bool,
    pub toggle_pause: bool,
    pub restart: bool,
    pub recover: bool,
    pub end_practice: bool,
    pub replay: bool,
}

impl PlayerInput {
    pub fn to_sim(&self, autoshift: bool) -> SimInput {
        SimInput { throttle: self.throttle, brake: self.brake, steer: self.steer, clutch: self.clutch, shift_up: self.shift_up, shift_down: self.shift_down, autoshift }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key { Left, Right, Up, Down, W, S, A, D, C, E, Q, V, G, R, Shift, Ctrl, Comma, Period, T, Enter, Tab, N, L, I, Esc, B, Z, P, Pause, Space }

#[derive(Clone, Debug, Default)]
pub struct Keys { held: HashSet<Key> }
pub const HOT_KEYS: [&str; 5] = ["shifttab", "ctrltab", "ctrln", "ctrla", "ctrll"];

pub fn hot_keys(k: &Keys) -> [bool; 5] {
    let (sh, ct, tb) = (k.is(Key::Shift), k.is(Key::Ctrl), k.is(Key::Tab));
    [tb && sh && !ct, tb && ct, k.is(Key::N) && ct, ct && !sh && k.is(Key::A), ct && !sh && k.is(Key::L)]
}

impl Keys {
    pub fn any_new(&self, prev: &Keys) -> bool { self.held.iter().any(|k| !matches!(k, Key::Esc | Key::Shift | Key::Ctrl) && !prev.held.contains(k)) }
    pub fn set(&mut self, k: Key, down: bool) { if down { self.held.insert(k); } else { self.held.remove(&k); } }
    pub fn with(mut self, ks: &[Key]) -> Keys { for k in ks { self.held.insert(*k); } self }
    pub fn is(&self, k: Key) -> bool { self.held.contains(&k) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceFrame { pub axes: Vec<f64>, pub buttons: Vec<i64> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelSteer { pub gain: f64, pub lim: f64 }
impl WheelSteer {
    pub fn new(half_deg: f64, ratio: f64) -> Option<WheelSteer> {
        if half_deg <= 0.0 { return None; }
        let max_deg = MAXSTEER_RAD.to_degrees();
        Some(WheelSteer { gain: half_deg / ratio / max_deg, lim: (half_deg.min(WHEEL_LOCK_DEG) / ratio / max_deg).max(1.0) })
    }
}

pub fn steer_physical(m: &JoyMap, axes: &[f64], w: WheelSteer) -> f64 {
    let c = m.steer;
    if c.axis < 1 || c.axis as usize > axes.len() { return 0.0; }
    let centre = 0.5 * (c.a + c.b);
    let sgn = if c.b >= c.a { 1.0 } else { -1.0 };
    (-sgn * (axes[c.axis as usize - 1] - centre) * w.gain).clamp(-w.lim, w.lim)
}

pub fn wheel_half_range_deg(name: &str, measured: f64, hid_root: &Path, is_wheel: bool) -> f64 {
    if name.is_empty() { return 0.0; }
    if let Ok(rd) = std::fs::read_dir(hid_root) {
        let mut dirs: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        dirs.sort();
        for d in dirs {
            let Ok(range) = std::fs::read_to_string(d.join("range")) else { continue };
            let Ok(uev) = std::fs::read_to_string(d.join("uevent")) else { continue };
            let Some(n) = uev.lines().find_map(|l| l.strip_prefix("HID_NAME=")) else { continue };
            if n.trim() != name.trim() { continue; }
            if let Ok(r) = range.trim().parse::<f64>() { if r > 0.0 { return r / 2.0; } }
        }
    }
    if measured > 0.0 { return measured; }
    if is_wheel { 450.0 } else { 0.0 }
}

pub fn shift_ok(clu: f64, secs_since_blip: f64, rpm: f64, tgt_rpm: f64) -> bool {
    clu >= 0.4 || secs_since_blip <= 0.35 || (tgt_rpm > 1500.0 && (rpm - tgt_rpm).abs() <= 0.15 * tgt_rpm)
}

pub fn auto_shift_line(button: Option<&str>) -> String {
    match button { Some(b) => format!("Auto shift: press {b} to shift yourself"), None => "Auto shift: press G to shift yourself".into() }
}

#[derive(Clone, Debug)]
pub struct ShiftGate { blip_t: f64,  pub auto_clutch: bool }
impl Default for ShiftGate { fn default() -> Self { ShiftGate { blip_t: -1.0e9, auto_clutch: false } } }
impl ShiftGate {
    pub fn apply(&mut self, now: f64, inp: &mut PlayerInput, auto: bool, gear: i64, rpm: f64, ngears: i64, tgt_rpm: impl Fn(i64) -> f64) {
        if inp.clutch >= 0.25 { self.blip_t = now; }
        if auto || self.auto_clutch || !(inp.shift_up || inp.shift_down) { return; }
        let g2 = (gear + if inp.shift_up { 1 } else { -1 }).clamp(1, ngears);
        let tgt = if gear >= 1 { tgt_rpm(g2) } else { 0.0 };
        if !shift_ok(inp.clutch, now - self.blip_t, rpm, tgt) { inp.shift_up = false; inp.shift_down = false; }
    }
}

#[derive(Clone, Debug)]
pub struct InputState {
    pub map: JoyMap,
    pub wheel: Option<WheelSteer>,
    pub nojoy: bool,
    pub device: String,
    ramp: f64,
    mouse_steer: bool,
    mouse_x0: Option<f64>,
    prev_up: bool, prev_dn: bool, prev_v: bool, prev_g: bool, prev_rec: bool, prev_restart: bool,
    prev_x: [bool; 5],
    pub extra: racer_launcher::controls::Extra,
    prev_extra: [bool; 3],
}

impl InputState {
    pub fn new(map: JoyMap, wheel: Option<WheelSteer>, nojoy: bool) -> InputState {
        InputState { map, wheel, nojoy, device: String::new(), ramp: 0.0, mouse_steer: false, mouse_x0: None, prev_up: false, prev_dn: false, prev_v: false, prev_g: false, prev_rec: false, prev_restart: false, prev_x: [false; 5], extra: Default::default(), prev_extra: [false; 3] }
    }
    pub fn keyboard() -> InputState { InputState::new(JoyMap::default(), None, true) }

    pub fn from_launcher(paths: &CalPaths, name: &str, class: DevClass, rest: &[f64], default_match: &str, ratio: f64, hid_root: &Path) -> (InputState, String) {
        let (map, src) = paths.resolve_rest(name, default_match, class, rest);
        let half = wheel_half_range_deg(name, map.wheel_half_deg, hid_root, class == DevClass::Wheel);
        let mut st = InputState::new(map, WheelSteer::new(half, ratio), name.is_empty());
        st.device = name.to_string();
        (st, src)
    }

    pub fn read(&mut self, dt: f64, keys: &Keys, dev: Option<&DeviceFrame>, mouse: Option<(f64, f64)>) -> PlayerInput {
        let dt = dt.clamp(0.0, 0.1);
        let (mut thr, mut brk, mut str_, mut clu, mut up, mut dn) = (0.0, 0.0, 0.0, 0.0, false, false);
        if let Some(d) = dev.filter(|d| !d.axes.is_empty()) {
            let (_, t, b, c, u, n) = self.map.apply(&d.axes, &d.buttons);
            (thr, brk, clu, up, dn) = (t, b, c, u, n);
            str_ = (1.0 - 2.0 * self.map.steer.norm(&d.axes)).clamp(-1.0, 1.0);
            if let Some(w) = self.wheel { str_ = steer_physical(&self.map, &d.axes, w); }
        }
        if keys.is(Key::W) { thr = 1.0; }
        if keys.is(Key::S) { brk = 1.0; }
        if keys.is(Key::A) { str_ = 1.0; }
        if keys.is(Key::D) { str_ = -1.0; }
        if self.nojoy {
            str_ = self.nojoy_steer(dt, str_, keys, mouse);
            if keys.is(Key::Up) { thr = 1.0; }
            if keys.is(Key::Down) { brk = 1.0; }
        }
        if keys.is(Key::C) { clu = 1.0; }
        let (ku, kd) = (keys.is(Key::E), keys.is(Key::Q));
        let up_e = (ku || up) && !self.prev_up;
        let dn_e = (kd || dn) && !self.prev_dn;
        self.prev_up = ku || up;
        self.prev_dn = kd || dn;
        let edge = |now: bool, prev: &mut bool| { let e = now && !*prev; *prev = now; e };
        let held = |i: i64| dev.is_some_and(|d| i >= 1 && i as usize <= d.buttons.len() && d.buttons[i as usize - 1] != 0);
        let ex = self.extra;
        let toggle_view = edge(keys.is(Key::V) || held(ex.view_btn), &mut self.prev_v);
        let xb = [held(ex.replay_btn), held(ex.recover_btn), false];
        let replay = xb[0] && !self.prev_extra[0];
        let recover_btn = xb[1] && !self.prev_extra[1];
        self.prev_extra = xb;
        let mut x = [false; 5];
        let (m, kx) = (&self.map, [Key::G, Key::B, Key::Z, Key::P, Key::Pause]);
        for (k, b) in [m.autoshift_btn, m.fullscreen_btn, m.map_btn, m.aidrive_btn, m.pause_btn].into_iter().enumerate() { x[k] = keys.is(kx[k]) || held(b); }
        let xe: Vec<bool> = (0..5).map(|k| x[k] && !self.prev_x[k]).collect();
        self.prev_x = x;
        let toggle_auto = edge(keys.is(Key::G), &mut self.prev_g) || xe[0];
        let shift = keys.is(Key::Shift);
        let recover = edge(keys.is(Key::R) && shift, &mut self.prev_rec) || recover_btn;
        let restart = edge(keys.is(Key::R) && !shift, &mut self.prev_restart);
        let end_practice = keys.is(Key::T) || keys.is(Key::Enter);
        let (ll, lr) = (keys.is(Key::Comma) || held(m.look_left_btn), keys.is(Key::Period) || held(m.look_right_btn));
        let look_back = (ll && lr) || held(m.look_back_btn);
        let look = if look_back { 0.0 } else { (lr as i32 - ll as i32) as f64 };
        PlayerInput { steer: str_, throttle: thr, brake: brk, clutch: clu, shift_up: up_e, shift_down: dn_e, look, look_back, toggle_view, toggle_auto, toggle_band: xe[1], cycle_map: xe[2], toggle_ai: xe[3], toggle_pause: xe[4], restart, recover, end_practice, replay }
    }

    fn nojoy_steer(&mut self, dt: f64, str_: f64, keys: &Keys, mouse: Option<(f64, f64)>) -> f64 {
        let kb = if keys.is(Key::Left) { 1.0 } else if keys.is(Key::Right) { -1.0 } else { 0.0 };
        if let Some((mx, _)) = mouse {
            match self.mouse_x0 { None => self.mouse_x0 = Some(mx), Some(x0) => if (mx - x0).abs() > 3.0 { self.mouse_steer = true; } }
        }
        if kb != 0.0 {
            self.ramp += (kb - self.ramp).clamp(-KEY_STEER_RATE * dt, KEY_STEER_RATE * dt);
            self.mouse_steer = false;
            if let Some((mx, _)) = mouse { self.mouse_x0 = Some(mx); }
            return self.ramp;
        }
        if let (true, Some((mx, ww))) = (self.mouse_steer, mouse) {
            if ww > 0.0 { self.ramp = (-(mx - ww / 2.0) / (MOUSE_SPAN * ww)).clamp(-1.0, 1.0); return self.ramp; }
        }
        self.ramp -= self.ramp.clamp(-KEY_RETURN_RATE * dt, KEY_RETURN_RATE * dt);
        if str_ != 0.0 { str_ } else { self.ramp }
    }
}

