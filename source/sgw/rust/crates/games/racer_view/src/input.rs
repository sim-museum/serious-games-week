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

#[cfg(test)]
mod tests {
    use super::*;
    fn ks(k: &[Key]) -> Keys { Keys::default().with(k) }

    #[test]
    fn the_windows_five_hot_keys_and_not_the_games_own_ctrl_t_or_ctrl_r() {
        let h = |k: &[Key]| hot_keys(&ks(k)).iter().position(|b| *b);
        assert_eq!(h(&[Key::Shift, Key::Tab]), Some(0));
        assert_eq!(h(&[Key::Ctrl, Key::Tab]), Some(1));
        assert_eq!(h(&[Key::Ctrl, Key::N]), Some(2));
        assert_eq!(h(&[Key::Ctrl, Key::A]), Some(3));
        assert_eq!(h(&[Key::Ctrl, Key::L]), Some(4));
        assert_eq!(HOT_KEYS, ["shifttab", "ctrltab", "ctrln", "ctrla", "ctrll"]);
        for none in [&[Key::Tab][..], &[Key::N], &[Key::A], &[Key::Ctrl, Key::T], &[Key::Ctrl, Key::R], &[Key::Ctrl, Key::Shift, Key::A], &[Key::Ctrl, Key::Shift, Key::L], &[Key::Shift, Key::N]] {
            assert_eq!(h(none), None, "{none:?}");
        }
        assert_eq!(h(&[Key::Ctrl, Key::Shift, Key::Tab]), Some(1));
    }

    #[test]
    fn arrows_ramp_to_full_lock_in_0_4_s_and_return_in_0_25_s() {
        let mut s = InputState::keyboard();
        let mut v = 0.0;
        for _ in 0..24 { v = s.read(1.0 / 60.0, &ks(&[Key::Left]), None, None).steer; }
        assert!((v - 1.0).abs() < 1e-9, "after 0.4 s: {v}");
        let half = { let mut s = InputState::keyboard(); let mut v = 0.0; for _ in 0..12 { v = s.read(1.0 / 60.0, &ks(&[Key::Right]), None, None).steer; } v };
        assert!((half + 0.5).abs() < 1e-9, "half lock right after 0.2 s: {half}");
        for _ in 0..15 { v = s.read(1.0 / 60.0, &ks(&[]), None, None).steer; }
        assert!(v.abs() < 1e-9, "centred after 0.25 s: {v}");
    }
    #[test]
    fn a_and_d_are_instant_and_the_arrows_take_over_while_held() {
        let mut s = InputState::keyboard();
        assert_eq!(s.read(1.0 / 60.0, &ks(&[Key::A]), None, None).steer, 1.0);
        assert_eq!(s.read(1.0 / 60.0, &ks(&[Key::D]), None, None).steer, -1.0);
        let mut s = InputState::keyboard();
        let v = s.read(1.0 / 60.0, &ks(&[Key::D, Key::Left]), None, None).steer;
        assert!((v - 2.5 / 60.0).abs() < 1e-9, "the arrow's ramp wins: {v}");
    }
    #[test]
    fn pedals_and_clutch_from_keys() {
        let mut s = InputState::keyboard();
        let i = s.read(0.016, &ks(&[Key::W, Key::C]), None, None);
        assert_eq!((i.throttle, i.brake, i.clutch), (1.0, 0.0, 1.0));
        let i = s.read(0.016, &ks(&[Key::Down]), None, None);
        assert_eq!((i.throttle, i.brake), (0.0, 1.0));
        let i = s.read(0.016, &ks(&[Key::S]), None, None);
        assert_eq!(i.brake, 1.0);
    }
    #[test]
    fn the_mouse_steers_after_it_moves_and_the_arrows_override_it() {
        let mut s = InputState::keyboard();
        assert_eq!(s.read(0.016, &ks(&[]), None, Some((640.0, 1280.0))).steer, 0.0);
        let v = s.read(0.016, &ks(&[]), None, Some((640.0 - 0.35 * 1280.0, 1280.0))).steer;
        assert!((v - 1.0).abs() < 1e-9);
        let v = s.read(0.016, &ks(&[Key::Right]), None, Some((640.0 - 0.35 * 1280.0, 1280.0))).steer;
        assert!(v < 1.0 && v > 0.9, "the arrow ramps from where the mouse left it: {v}");
    }
    #[test]
    fn shifts_and_toggles_are_edges() {
        let mut s = InputState::keyboard();
        assert!(s.read(0.016, &ks(&[Key::E]), None, None).shift_up);
        assert!(!s.read(0.016, &ks(&[Key::E]), None, None).shift_up);
        assert!(s.read(0.016, &ks(&[Key::Q]), None, None).shift_down);
        assert!(s.read(0.016, &ks(&[Key::V]), None, None).toggle_view);
        assert!(!s.read(0.016, &ks(&[Key::V]), None, None).toggle_view);
        let i = s.read(0.016, &ks(&[Key::R, Key::Shift]), None, None);
        assert!(i.recover && !i.restart);
        s.read(0.016, &ks(&[]), None, None);
        let i = s.read(0.016, &ks(&[Key::R]), None, None);
        assert!(i.restart && !i.recover);
    }
    #[test]
    fn a_stick_maps_through_the_launcher_map_with_no_steering_dead_zone() {
        let mut s = InputState::new(JoyMap::default(), None, false);
        let d = DeviceFrame { axes: vec![0.02, -0.5], buttons: vec![0, 1] };
        let i = s.read(0.016, &ks(&[]), Some(&d), None);
        assert!((i.steer - (1.0 - 2.0 * (0.02 + 1.0) / 2.0)).abs() < 1e-12 && i.steer != 0.0, "no dead zone: {}", i.steer);
        assert!((i.throttle - 0.5).abs() < 1e-12 && i.brake == 0.0);
        assert!(i.shift_down && !i.shift_up);
        let i = s.read(0.016, &ks(&[Key::S]), Some(&d), None);
        assert_eq!(i.brake, 1.0);
    }
    #[test]
    fn a_wheel_steers_by_angle_over_ratio() {
        let mut m = JoyMap::default();
        m.steer = Ctrl::new(1, -0.5, 0.5);
        let w = WheelSteer::new(450.0, 10.0).unwrap();
        assert!((w.gain - 45.0 / MAXSTEER_RAD.to_degrees()).abs() < 1e-12);
        let v = steer_physical(&m, &[0.1], w);
        assert!((v + 0.1 * w.gain).abs() < 1e-12 && v < 0.0);
        let v = steer_physical(&m, &[-5.0], w);
        assert!((v - 420.0 / 10.0 / MAXSTEER_RAD.to_degrees()).abs() < 1e-9);
        assert!(WheelSteer::new(0.0, 10.0).is_none());
    }
    #[test]
    fn the_manual_shift_gate() {
        assert!(shift_ok(0.5, 9.0, 0.0, 0.0));
        assert!(shift_ok(0.0, 0.2, 0.0, 0.0));
        assert!(shift_ok(0.0, 9.0, 5000.0, 5500.0));
        assert!(!shift_ok(0.0, 9.0, 3000.0, 5500.0));
        let mut g = ShiftGate::default();
        let mut i = PlayerInput { shift_up: true, ..Default::default() };
        g.apply(10.0, &mut i, false, 2, 3000.0, 6, |_| 5500.0);
        assert!(!i.shift_up, "clutch out, far from the rpm: refused");
        let mut i = PlayerInput { clutch: 0.3, ..Default::default() };
        g.apply(11.0, &mut i, false, 2, 3000.0, 6, |_| 5500.0);
        let mut i = PlayerInput { shift_up: true, ..Default::default() };
        g.apply(11.2, &mut i, false, 2, 3000.0, 6, |_| 5500.0);
        assert!(i.shift_up, "a blip within 0.35 s lets it through");
        let mut i = PlayerInput { shift_up: true, ..Default::default() };
        g.apply(20.0, &mut i, true, 2, 3000.0, 6, |_| 5500.0);
        assert!(i.shift_up, "AUTO is not gated");
    }
    fn built_in(class: DevClass, naxes: usize) -> InputState {
        let paths = CalPaths { conf: "/nonexistent/joystick.conf".into(), profile_dir: "/nonexistent/p".into(), builtin_dir: "/nonexistent/b".into() };
        InputState::from_launcher(&paths, "Some controller", class, &vec![0.0; naxes], "", DEFAULT_STEER_RATIO, Path::new("/nonexistent/hid")).0
    }
    fn road_deg(s: &mut InputState, raw: f64) -> f64 {
        let d = DeviceFrame { axes: vec![raw, 1.0, 1.0, 1.0], buttons: vec![0; 16] };
        s.read(0.016, &Keys::default(), Some(&d), None).steer * MAXSTEER_RAD.to_degrees()
    }
    #[test]
    fn default_steering_matches_julia_at_full_lock_for_a_wheel_and_a_stick() {
        let mut w = built_in(DevClass::Wheel, 4);
        assert!(w.wheel.is_some(), "a wheel steers by its angle");
        for raw in [1.0, -1.0] { assert!((road_deg(&mut w, raw).abs() - 42.0).abs() < 0.05, "wheel full lock {raw}: {}", road_deg(&mut w, raw)); }
        let old = WheelSteer::new(450.0, 1.0).unwrap();
        assert!((old.lim * MAXSTEER_RAD.to_degrees() - 420.0).abs() < 1e-9);
        let mut j = built_in(DevClass::Stick, 4);
        assert!(j.wheel.is_none());
        for raw in [1.0, -1.0] { assert!((road_deg(&mut j, raw).abs() - MAXSTEER_RAD.to_degrees()).abs() < 1e-9); }
    }
    #[test]
    fn a_small_input_past_centre_steers_and_the_response_has_no_jump() {
        for class in [DevClass::Wheel, DevClass::Stick] {
            let mut s = built_in(class, 4);
            let small = road_deg(&mut s, 0.02).abs();
            assert!(small > 0.0, "{class:?}: 2 % past centre steers {small}");
            let (mut prev, mut worst) = (road_deg(&mut s, -1.0), 0.0f64);
            for i in -999..=1000 {
                let v = road_deg(&mut s, i as f64 / 1000.0);
                assert!(v <= prev + 1e-9, "{class:?}: steer is monotonic at raw {}", i as f64 / 1000.0);
                worst = worst.max((v - prev).abs());
                prev = v;
            }
            assert!(worst < 0.1, "{class:?}: no lurch, largest step {worst} degrees per 0.001 of travel");
        }
    }
    #[test]
    fn the_default_shift_buttons_are_gear_up_and_gear_down() {
        let down = |s: &mut InputState, b: [i64; 4]| s.read(0.016, &Keys::default(), Some(&DeviceFrame { axes: vec![0.0, 0.0, 0.0, 0.0], buttons: b.to_vec() }), None);
        let mut w = built_in(DevClass::Wheel, 4);
        let i = down(&mut w, [0, 1, 0, 0]);
        assert!(i.shift_up && !i.shift_down, "wheel: button 2 up");
        down(&mut w, [0; 4]);
        let i = down(&mut w, [1, 0, 0, 0]);
        assert!(i.shift_down && !i.shift_up, "wheel: button 1 down");
        let mut j = built_in(DevClass::Stick, 4);
        let i = down(&mut j, [1, 0, 0, 0]);
        assert!(i.shift_up && !i.shift_down, "stick: trigger up");
        down(&mut j, [0; 4]);
        let i = down(&mut j, [0, 1, 0, 0]);
        assert!(i.shift_down && !i.shift_up, "stick: thumb button down");
        assert!(i.to_sim(false).shift_down, "and the sim's input carries it with the gearbox manual");
    }
    #[test]
    fn half_range_from_the_kernel_the_measure_or_the_name() {
        let d = std::env::temp_dir().join(format!("racer_view_hid_{}", std::process::id()));
        let dev = d.join("0003:044F:B67E.0001");
        std::fs::create_dir_all(&dev).unwrap();
        std::fs::write(dev.join("range"), "1080\n").unwrap();
        std::fs::write(dev.join("uevent"), "DRIVER=x\nHID_NAME=Test Wheel\n").unwrap();
        assert_eq!(wheel_half_range_deg("Test Wheel", 99.0, &d, true), 540.0);
        assert_eq!(wheel_half_range_deg("Other Wheel", 99.0, &d, true), 99.0);
        assert_eq!(wheel_half_range_deg("Some wheel", 0.0, &d, true), 450.0, "a wheel with no range or measure: 900 degrees");
        assert_eq!(wheel_half_range_deg("Plain Stick", 0.0, &d, false), 0.0);
        assert_eq!(wheel_half_range_deg("", 99.0, &d, true), 0.0);
        std::fs::remove_dir_all(&d).ok();
    }

    fn frame(n: usize) -> DeviceFrame { let mut b = vec![0; 12]; if n > 0 { b[n - 1] = 1; } DeviceFrame { axes: vec![0.0; 4], buttons: b } }
    fn extras() -> InputState {
        let m = JoyMap { autoshift_btn: 5, fullscreen_btn: 6, map_btn: 7, aidrive_btn: 8, pause_btn: 9, ..JoyMap::default() };
        InputState::new(m, None, false)
    }

    #[test]
    fn the_calibrated_extra_buttons_act_in_a_race_as_edges_like_their_keys() {
        let mut s = extras();
        let flags = |i: &PlayerInput| (i.toggle_auto, i.toggle_band, i.cycle_map, i.toggle_ai, i.toggle_pause);
        for (btn, want) in [(5, (true, false, false, false, false)), (6, (false, true, false, false, false)), (7, (false, false, true, false, false)),
                            (8, (false, false, false, true, false)), (9, (false, false, false, false, true))] {
            let i = s.read(0.016, &ks(&[]), Some(&frame(btn)), None);
            assert_eq!(flags(&i), want, "button {btn}");
            assert_eq!(flags(&s.read(0.016, &ks(&[]), Some(&frame(btn)), None)), (false, false, false, false, false), "held: no repeat ({btn})");
            s.read(0.016, &ks(&[]), Some(&frame(0)), None);
        }
        for (k, want) in [(Key::G, (true, false, false, false, false)), (Key::B, (false, true, false, false, false)), (Key::Z, (false, false, true, false, false)),
                          (Key::P, (false, false, false, true, false)), (Key::Pause, (false, false, false, false, true))] {
            let mut k_s = extras();
            assert_eq!(flags(&k_s.read(0.016, &ks(&[k]), Some(&frame(0)), None)), want, "{k:?}");
        }
        let mut u = InputState::new(JoyMap::default(), None, false);
        for n in 1..=12 { assert_eq!(flags(&u.read(0.016, &ks(&[]), Some(&frame(n)), None)).1, false); u.read(0.016, &ks(&[]), Some(&frame(0)), None); }
    }

    #[test]
    fn comma_and_period_look_left_and_right_while_held_both_look_back_and_so_do_the_look_buttons() {
        let mut s = InputState::keyboard();
        let look = |i: PlayerInput| (i.look, i.look_back);
        assert_eq!(look(s.read(0.016, &ks(&[Key::Comma]), None, None)), (-1.0, false));
        assert_eq!(look(s.read(0.016, &ks(&[Key::Comma]), None, None)), (-1.0, false), "held, not an edge");
        assert_eq!(look(s.read(0.016, &ks(&[Key::Period]), None, None)), (1.0, false));
        assert_eq!(look(s.read(0.016, &ks(&[Key::Comma, Key::Period]), None, None)), (0.0, true));
        assert_eq!(look(s.read(0.016, &ks(&[]), None, None)), (0.0, false));
        let m = JoyMap { look_left_btn: 10, look_right_btn: 11, look_back_btn: 12, ..JoyMap::default() };
        let mut b = InputState::new(m, None, false);
        assert_eq!(look(b.read(0.016, &ks(&[]), Some(&frame(10)), None)), (-1.0, false));
        assert_eq!(look(b.read(0.016, &ks(&[]), Some(&frame(11)), None)), (1.0, false));
        assert_eq!(look(b.read(0.016, &ks(&[]), Some(&frame(12)), None)), (0.0, true));
        assert_eq!(look(b.read(0.016, &ks(&[]), Some(&frame(0)), None)), (0.0, false));
        let p = JoyMap::pad_default(&[0, 1, 2, 3, 4, 5], &racer_launcher::calib::PAD_BUTTONS_XPAD);
        assert_eq!((p.look_left_btn, p.look_right_btn, p.look_back_btn), (10, 11, 0));
    }

    #[test]
    fn the_auto_shift_button_toggles_exactly_like_g() {
        let (mut by_key, mut by_btn) = (extras(), extras());
        let a: Vec<bool> = [vec![Key::G], vec![], vec![Key::G], vec![Key::G]].iter().map(|k| by_key.read(0.016, &ks(k), Some(&frame(0)), None).toggle_auto).collect();
        let b: Vec<bool> = [5, 0, 5, 5].iter().map(|n| by_btn.read(0.016, &ks(&[]), Some(&frame(*n)), None).toggle_auto).collect();
        assert_eq!(a, vec![true, false, true, false]);
        assert_eq!(a, b);
    }

    #[test]
    fn the_steady_line_names_the_button_or_only_g() {
        assert_eq!(auto_shift_line(Some("button 5")), "Auto shift: press button 5 to shift yourself", "PO 12-17: the controller's button, not G as well");
        assert_eq!(auto_shift_line(None), "Auto shift: press G to shift yourself");
    }

    #[test]
    fn manual_shifting_without_a_clutch_leaves_the_car_in_neutral() {
        let mut g = ShiftGate::default();
        for k in 0..600 {
            let mut inp = PlayerInput { shift_up: true, clutch: 0.0, ..Default::default() };
            g.apply(k as f64 / 60.0, &mut inp, false, 0, 1000.0, 6, |_| 0.0);
            assert!(!inp.shift_up, "tick {k}: the shift went through with no clutch");
        }
        let mut inp = PlayerInput { shift_up: true, clutch: 1.0, ..Default::default() };
        g.apply(11.0, &mut inp, false, 0, 1000.0, 6, |_| 0.0);
        assert!(inp.shift_up);
    }
}
