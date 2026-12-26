// SPDX-License-Identifier: MPL-2.0

use crate::args::{self, Config};
use crate::bindings::{ja, jb, Bindings, PadEvent, RawPad};
use crate::pad::{self, Gamepad};
use crate::script::Cmd;
use crate::settings::{self, Settings};
use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, GamepadEvent};
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonState;
use bevy::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use vu_gd::{Vec2 as GV2, Vec3 as GV3};
use vu_sim::key_throw::{self as kt, keys as gk, KeyThrow};
use vu_sim::match_::consts::Phase;
use vu_sim::match_::{Match, DT};
use vu_sim::throw_bundle as tb;

pub mod kc {
    pub const SPACE: i64 = 32;
    pub const MINUS: i64 = 45;
    pub const BRACKETLEFT: i64 = 91;
    pub const BRACKETRIGHT: i64 = 93;
    pub const A: i64 = 65;
    pub const T: i64 = 84;
    pub const U: i64 = 85;
    pub const B: i64 = 66;
    pub const D: i64 = 68;
    pub const F: i64 = 70;
    pub const G: i64 = 71;
    pub const I: i64 = 73;
    pub const J: i64 = 74;
    pub const K: i64 = 75;
    pub const L: i64 = 76;
    pub const N: i64 = 78;
    pub const P: i64 = 80;
    pub const S: i64 = 83;
    pub const V: i64 = 86;
    pub const W: i64 = 87;
    pub const Y: i64 = 89;
    pub const Z: i64 = 90;
    pub const ESCAPE: i64 = 4194305;
    pub const TAB: i64 = 4194306;
    pub const BACKSPACE: i64 = 4194308;
    pub const ENTER: i64 = 4194309;
    pub const INSERT: i64 = 4194311;
    pub const DELETE: i64 = 4194312;
    pub const KP_MULTIPLY: i64 = 4194433;
    pub const KP_DIVIDE: i64 = 4194434;
    pub const F1: i64 = 4194332;
    pub const F12: i64 = 4194343;
}

fn key_table() -> &'static Vec<(String, KeyCode, i64)> {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<(String, KeyCode, i64)>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t: Vec<(String, KeyCode, i64)> = Vec::new();
        let letters = [
            KeyCode::KeyA, KeyCode::KeyB, KeyCode::KeyC, KeyCode::KeyD, KeyCode::KeyE, KeyCode::KeyF, KeyCode::KeyG,
            KeyCode::KeyH, KeyCode::KeyI, KeyCode::KeyJ, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyM, KeyCode::KeyN,
            KeyCode::KeyO, KeyCode::KeyP, KeyCode::KeyQ, KeyCode::KeyR, KeyCode::KeyS, KeyCode::KeyT, KeyCode::KeyU,
            KeyCode::KeyV, KeyCode::KeyW, KeyCode::KeyX, KeyCode::KeyY, KeyCode::KeyZ,
        ];
        for (i, k) in letters.iter().enumerate() {
            t.push((((b'A' + i as u8) as char).to_string(), *k, 65 + i as i64));
        }
        let digits = [
            KeyCode::Digit0, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5,
            KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
        ];
        for (i, k) in digits.iter().enumerate() {
            t.push((i.to_string(), *k, 48 + i as i64));
        }
        let kp = [
            KeyCode::Numpad0, KeyCode::Numpad1, KeyCode::Numpad2, KeyCode::Numpad3, KeyCode::Numpad4, KeyCode::Numpad5,
            KeyCode::Numpad6, KeyCode::Numpad7, KeyCode::Numpad8, KeyCode::Numpad9,
        ];
        for (i, k) in kp.iter().enumerate() {
            t.push((format!("KP_{i}"), *k, gk::KP_0 + i as i64));
        }
        let fk = [
            KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8,
            KeyCode::F9, KeyCode::F10, KeyCode::F11, KeyCode::F12,
        ];
        for (i, k) in fk.iter().enumerate() {
            t.push((format!("F{}", i + 1), *k, kc::F1 + i as i64));
        }
        let named: [(&str, KeyCode, i64); 31] = [
            ("Equal", KeyCode::Equal, 61),
            ("Space", KeyCode::Space, kc::SPACE),
            ("Enter", KeyCode::Enter, kc::ENTER),
            ("KP_Enter", KeyCode::NumpadEnter, gk::KP_ENTER),
            ("Escape", KeyCode::Escape, kc::ESCAPE),
            ("Tab", KeyCode::Tab, kc::TAB),
            ("Backspace", KeyCode::Backspace, kc::BACKSPACE),
            ("Insert", KeyCode::Insert, kc::INSERT),
            ("Delete", KeyCode::Delete, kc::DELETE),
            ("Left", KeyCode::ArrowLeft, gk::LEFT),
            ("Up", KeyCode::ArrowUp, gk::UP),
            ("Right", KeyCode::ArrowRight, gk::RIGHT),
            ("Down", KeyCode::ArrowDown, gk::DOWN),
            ("Shift", KeyCode::ShiftLeft, 4194325),
            ("Shift_R", KeyCode::ShiftRight, 4194325),
            ("Ctrl", KeyCode::ControlLeft, 4194326),
            ("Ctrl_R", KeyCode::ControlRight, 4194326),
            ("Alt", KeyCode::AltLeft, 4194328),
            ("Alt_R", KeyCode::AltRight, 4194328),
            ("KP_Add", KeyCode::NumpadAdd, gk::KP_ADD),
            ("KP_Subtract", KeyCode::NumpadSubtract, gk::KP_SUBTRACT),
            ("KP_Multiply", KeyCode::NumpadMultiply, kc::KP_MULTIPLY),
            ("KP_Divide", KeyCode::NumpadDivide, kc::KP_DIVIDE),
            ("KP_Period", KeyCode::NumpadDecimal, gk::KP_PERIOD),
            ("Minus", KeyCode::Minus, kc::MINUS),
            ("BracketLeft", KeyCode::BracketLeft, kc::BRACKETLEFT),
            ("BracketRight", KeyCode::BracketRight, kc::BRACKETRIGHT),
            ("Slash", KeyCode::Slash, 47),
            ("Backslash", KeyCode::Backslash, 92),
            ("Period", KeyCode::Period, 46),
            ("Comma", KeyCode::Comma, 44),
        ];
        for (n, k, c) in named {
            t.push((n.to_string(), k, c));
        }
        t
    })
}

pub fn godot_key(k: KeyCode) -> Option<i64> {
    key_table().iter().find(|(_, b, _)| *b == k).map(|(_, _, c)| *c)
}

pub fn bevy_key(code: i64) -> Option<KeyCode> {
    key_table().iter().find(|(_, _, c)| *c == code).map(|(_, b, _)| *b)
}

pub fn key_code_by_name(name: &str) -> Option<i64> {
    key_table().iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name)).map(|(_, _, c)| *c)
}

pub const NET_NEXT_CUT: i64 = 0x70;

pub(crate) fn fkey_pad(k: i64, shift: bool) -> Option<i64> {
    if shift {
        let s = match k {
            x if x == kc::F1 => Some(kc::KP_DIVIDE),
            x if x == kc::F1 + 1 => Some(kc::KP_MULTIPLY),
            x if x == kc::F1 + 2 => Some(gk::KP_SUBTRACT),
            x if x == kc::F1 + 3 => Some(gk::KP_ADD),
            _ => None,
        };
        if s.is_some() {
            return s;
        }
    }
    let n = k - kc::F1;
    match n {
        0 => Some(gk::KP_1),
        1 => Some(gk::KP_2),
        2 => Some(gk::KP_3),
        3 => Some(gk::KP_4),
        4 => Some(gk::KP_5),
        5 => Some(gk::KP_6),
        6 => Some(gk::KP_7),
        7 => Some(gk::KP_8),
        8 => Some(gk::KP_9),
        9 => Some(gk::KP_0),
        10 => Some(gk::KP_PERIOD),
        11 => Some(gk::KP_ENTER),
        _ => None,
    }
}

static PRESS_THROWS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn press_throws() -> bool {
    PRESS_THROWS.load(std::sync::atomic::Ordering::Relaxed)
}

fn simple_key(k: i64) -> Option<(i64, &'static str)> {
    match k {
        gk::KP_1 => Some((gk::LEFT, "low")),
        gk::KP_3 => Some((gk::RIGHT, "low")),
        gk::KP_7 => Some((gk::LEFT, "hook")),
        gk::KP_9 => Some((gk::RIGHT, "hook")),
        _ => None,
    }
}
const SIMPLE_HOOK: i64 = 2;
const MOUSE_LET_GO: f64 = 40.0;

#[derive(Clone, Debug, PartialEq)]
pub enum StepEv {
    Keys,
    Pad(String),
}

#[derive(Clone, Debug)]
pub enum RawEv {
    Key { code: i64, pressed: bool, echo: bool, ctrl: bool, shift: bool, alt: bool },
    Pad(PadEvent),
    MouseMove { ground: Option<GV3>, rel: f64 },
    MouseButton { right: bool, pressed: bool, ground: Option<GV3> },
}

#[derive(Clone, Debug)]
pub struct Dev {
    pub id: i64,
    pub name: String,
    pub raw: RawPad,
    pub entity: Option<Entity>,
}

#[derive(Resource, Default, Clone, Debug)]
pub struct InputOut {
    pub cam_next: u32,
    pub want_menu: bool,
    pub want_guest_menu: bool,
    pub alt_menu: Option<char>,
    pub replay: u32,
    pub analysis: u32,
    pub defender_view: u32,
    pub cam_fixed: bool,
    pub cam_arg: String,
    pub light_next: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RemotePad {
    pub ls: (f32, f32),
    pub rs: (f32, f32),
    pub lt: f32,
    pub rt: f32,
    pub right: (f32, f32),
    pub up: (f32, f32),
    pub events: VecDeque<(i64, bool)>,
}

#[derive(Clone, Debug, Default)]
pub struct NetExtra {
    pub seat: i8,
    pub name: String,
    pub colour: String,
    pub pad: RemotePad,
}

#[derive(Clone, Debug, Default)]
pub struct NetPad2 {
    pub ls: (f32, f32),
    pub rs: (f32, f32),
    pub lt: f32,
    pub rt: f32,
}

#[derive(Clone, Debug, Default)]
pub struct NetPadOut {
    pub ls: (f32, f32),
    pub rs: (f32, f32),
    pub lt: f32,
    pub rt: f32,
    pub right: (f32, f32),
    pub up: (f32, f32),
    pub buttons: Vec<(i64, bool)>,
    pub pad2: Option<NetPad2>,
    pub buttons2: Vec<(i64, bool)>,
    pub chat: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum MenuEv {
    Key { code: i64, ctrl: bool, shift: bool, alt: bool },
    Btn { dev: i64, index: i64 },
    PadRaw { dev: i64, index: i64 },
    Raw(PadEvent),
    Stick { dev: i64, x: f32, y: f32 },
    Text(String),
    Hover { x: f32, y: f32, rel: f32 },
    Click { x: f32, y: f32, right: bool },
    Wheel { dy: f32 },
}

#[derive(Resource)]
pub struct Human {
    pub remote2: Option<RemotePad>,
    pub remote2_name: String,
    pub remote2_colour: String,
    pub turns: crate::turns::Turns,
    pub turn_net: Vec<(i8, String, String)>,
    pub turn_host_name: String,
    pub turn_pad: Option<(i8, RemotePad)>,
    pub extra: Vec<NetExtra>,
    pub net_auto_def: Vec<(i8, [bool; 2])>,
    pub second: Vec<NetExtra>,
    pub netgp2: Vec<Gamepad>,
    pub netgp: Vec<Gamepad>,
    pub swap_pads: bool,
    pub plan_pads: Vec<i64>,
    pub plan_teams: Vec<i64>,
    pub plan_kb_team: Option<i64>,
    pub plan_names: Vec<String>,
    pub plan_kb_name: String,
    pub plan_colours: Vec<String>,
    pub plan_kb_colour: String,
    pub here_players: Vec<(String, String, i64)>,
    pub here_share: bool,
    pub text_step: i32,
    pub text_reset: bool,
    pub menu_up: bool,
    pub head_mode: bool,
    pub head_stick: bool,
    pub l3_look: Option<f64>,
    l3_look_done: bool,
    pub head_turn: f32,
    pub look_stick: (f32, f32),
    pub calib_up: bool,
    pub menu_q: Vec<MenuEv>,
    pub ext_hold: bool,
    pub attract: bool,
    pub dialog_up: bool,
    pub s: Settings,
    pub pad: Gamepad,
    pub pad2: Gamepad,
    pub pick: crate::pick::Pick,
    pub keys: KeyThrow,
    pub keyboard: bool,
    pub auto_device: bool,
    pub pad_live: bool,
    hint_follow: (bool, iq_pad::hints::Follow),
    stick_since: Option<(i64, std::time::Instant)>,
    pub controls_notice: Option<String>,
    pub keys_advanced: bool,
    pub pause_throw: bool,
    pub throw_on_press: bool,
    pub throw_paused: bool,
    net_tapped: Vec<(bool, i64)>,
    pub tight: bool,
    pub two_pads: bool,
    pub fkeys: bool,
    pub bind1: Bindings,
    pub bind2: Bindings,
    pub devices: Vec<Dev>,
    pub held: HashSet<i64>,
    pub queue: VecDeque<RawEv>,
    pub frame: u64,
    pub hold: bool,
    pub key_note: String,
    pub keys_note_left: f64,
    pub mouse_ground: Option<GV3>,
    pub mouse_drift: f64,
    pub out: InputOut,
    pub turn_seen: i64,
    pub time_scale: f64,
    pub persist: bool,
    pub players_wanted: i64,
    pub quit: bool,
    pub log_every: u64,
    pub net_mods: [bool; 4],
    pub pad2_seen: bool,
    pub shoulders: [bool; 2],
    pub tab_down: u64,
    pub card_toggle: u32,
    pub card_up: bool,
    pub kind: String,
    pub high: bool,
    pub click_spot: Option<GV3>,
    click_flew: bool,
    pub ttb_keys: Option<(String, f64)>,
    pub chat: Option<String>,
    pub chat_out: Vec<String>,
    pub chat_ok: bool,
    pub chat_test: bool,
    pub pick_click: Option<Vec2>,
    pub mirror: bool,
    pub inner_card: bool,
    lbrb_since: u64,
    back_down_at: u64,
    script_i: usize,
    last_actions: Vec<String>,
    fk_down: HashMap<i64, i64>,
    cfg: &'static Config,
}

pub fn config() -> &'static Config {
    args::config()
}

pub fn plan_pad_devices(plan: &[i64], have: &[i64]) -> Vec<i64> {
    plan_pad_slots(plan, have).into_iter().flatten().collect()
}

pub fn plan_pad_slots(plan: &[i64], have: &[i64]) -> Vec<Option<i64>> {
    let mut have: Vec<i64> = have.to_vec();
    have.sort();
    let direct = plan.iter().all(|p| have.contains(p));
    let mut ranked: Vec<i64> = plan.to_vec();
    ranked.sort();
    ranked.dedup();
    plan.iter()
        .map(|p| if direct { Some(*p) } else { ranked.iter().position(|q| q == p).and_then(|r| have.get(r).copied()) })
        .collect()
}

#[derive(Default, Clone, Copy)]
pub struct TriggerNorm {
    button_seen: bool,
    axis_signed: bool,
}

impl TriggerNorm {
    pub fn button(&mut self, v: f64) -> Option<f64> {
        self.button_seen = true;
        Some(v.clamp(0.0, 1.0))
    }
    pub fn axis(&mut self, v: f64) -> Option<f64> {
        if self.button_seen {
            return None;
        }
        if v < -0.01 {
            self.axis_signed = true;
        }
        Some(if self.axis_signed { (v + 1.0) * 0.5 } else { v }.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod rt_jump_tests;

#[cfg(test)]
mod trigger_norm_tests {
    use super::TriggerNorm;
    #[test]
    fn signed_axis_rests_at_zero_and_button_wins_in_either_order() {
        let mut t = TriggerNorm::default();
        assert_eq!(t.axis(-1.0), Some(0.0));
        assert_eq!(t.axis(1.0), Some(1.0));
        assert_eq!(t.axis(-1.0), Some(0.0));
        assert_eq!(t.button(0.0), Some(0.0));
        assert_eq!(t.axis(0.0), None);
        assert_eq!(t.button(0.9), Some(0.9));
        let mut t = TriggerNorm::default();
        assert_eq!(t.button(0.0), Some(0.0));
        assert_eq!(t.axis(-1.0), None);
        assert_eq!(t.axis(0.0), None);
        let mut t = TriggerNorm::default();
        assert_eq!(t.axis(0.0), Some(0.0));
        assert_eq!(t.axis(0.8), Some(0.8));
    }
}

#[cfg(test)]
mod plan_pad_tests {
    #[test]
    fn suite_pads_map_by_id_then_by_rank() {
        use super::plan_pad_devices as m;
        assert_eq!(m(&[1, 0], &[0, 1]), vec![1, 0]);
        assert_eq!(m(&[0], &[0, 1]), vec![0]);
        assert_eq!(m(&[2, 1], &[0, 1]), vec![1, 0]);
        assert_eq!(m(&[0, 3], &[0]), vec![0]);
        assert!(m(&[], &[0, 1]).is_empty());
    }
}

pub fn controls_notice(kind: iq_pad::InputKind) -> String {
    format!("Controller: {}", if kind.is_pad() { "gamepad" } else { "keyboard and mouse" })
}

impl Human {
    pub fn new(cfg: &'static Config) -> Human {
        let s = cfg.settings.clone();
        let own = cfg.own();
        crate::canvas::set_text_scale(s.text_scale);
        if std::env::var("VU_UI_LOG").is_ok() && (s.text_scale - 1.0).abs() > 1e-9 {
            eprintln!("[text] start {}%", (s.text_scale * 100.0).round() as i64);
        }
        let mut pad = Gamepad::new(0);
        pad.scheme = s.scheme.clone();
        pad.show_path = s.show_path;
        let mut pad2 = Gamepad::new(1);
        pad2.scheme = pad.scheme.clone();
        pad2.show_path = pad.show_path;
        let forced = std::env::var("VU_VARIETY").is_ok_and(|v| v == "1");
        pad.variety.on = s.throw_variety || forced;
        pad2.variety.on = s.throw_variety2 || forced;
        let mut bind1 = Bindings::new();
        let mut bind2 = Bindings::new();
        if (own || std::env::var("VU_PERSIST").is_ok()) && !s.bindings.is_empty() {
            bind1.from_json(&s.bindings);
            if !s.bindings2.is_empty() {
                bind2.from_json(&s.bindings2);
            }
        }
        let mut devices = Vec::new();
        if let Some(sc) = &cfg.script {
            for id in sc.pads() {
                devices.push(Dev { id, name: format!("scripted pad {id}"), raw: RawPad::default(), entity: None });
            }
        }
        Human {
            remote2: None,
            remote2_name: String::new(),
            remote2_colour: String::new(),
            turns: Default::default(),
            turn_net: vec![],
            turn_host_name: String::new(),
            turn_pad: None,
            extra: vec![],
            net_auto_def: vec![],
            second: vec![],
            netgp2: (0..8).map(|_| Gamepad::new(1)).collect(),
            netgp: (0..8).map(|_| Gamepad::new(1)).collect(),
            swap_pads: false,
            plan_pads: Vec::new(),
            plan_teams: Vec::new(),
            plan_kb_team: None,
            plan_names: Vec::new(),
            plan_kb_name: String::new(),
            plan_colours: Vec::new(),
            plan_kb_colour: String::new(),
            here_players: Vec::new(),
            here_share: false,
            text_step: 0,
            text_reset: false,
            menu_up: false,
            head_mode: false,
            head_stick: false,
            l3_look: None,
            l3_look_done: false,
            head_turn: 0.0,
            look_stick: (0.0, 0.0),
            calib_up: false,
            menu_q: Vec::new(),
            ext_hold: false,
            attract: false,
            dialog_up: false,
            keyboard: cfg.args.keyboard || (own && s.keyboard),
            auto_device: own && !cfg.args.keyboard,
            pause_throw: cfg.args.pause_throw || (own && s.pause_throw),
            throw_on_press: !own || s.throw_on_press,
            keys_advanced: s.keys_advanced,
            net_mods: [false; 4],
            net_tapped: Vec::new(),
            pad2_seen: false,
            shoulders: [false; 2],
            tab_down: 0,
            card_toggle: 0,
            card_up: false,
            kind: "backhand".into(),
            high: false,
            click_spot: None,
            click_flew: false,
            ttb_keys: None,
            chat: None,
            chat_out: vec![],
            chat_ok: false,
            chat_test: false,
            pick_click: None,
            mirror: false,
            inner_card: true,
            lbrb_since: 0,
            back_down_at: 0,
            two_pads: s.two_pads,
            fkeys: s.fkeys,
            out: InputOut { cam_fixed: s.cam_fixed, cam_arg: cfg.args.cam.clone(), ..Default::default() },
            s,
            pad,
            pad2,
            pick: crate::pick::Pick::from_env(),
            keys: KeyThrow::new(),
            pad_live: false,
            hint_follow: (true, iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse)),
            stick_since: None,
            controls_notice: None,
            throw_paused: false,
            tight: false,
            bind1,
            bind2,
            devices,
            held: HashSet::new(),
            queue: VecDeque::new(),
            frame: 0,
            hold: false,
            key_note: String::new(),
            keys_note_left: 0.0,
            mouse_ground: None,
            mouse_drift: 0.0,
            turn_seen: 0,
            time_scale: 1.0,
            persist: own || std::env::var("VU_PERSIST").is_ok(),
            players_wanted: cfg.args.players,
            quit: false,
            log_every: std::env::var("VU_INPUT_LOG_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(0),
            script_i: 0,
            last_actions: Vec::new(),
            fk_down: HashMap::new(),
            cfg,
        }
    }

    pub fn dev_name(&self, id: i64) -> String {
        self.dev(id).map(|d| d.name.clone()).unwrap_or_else(|| format!("pad {id}"))
    }

    pub fn raw_of(&self, id: i64) -> Option<&RawPad> {
        self.dev(id).map(|d| &d.raw)
    }

    fn dev(&self, id: i64) -> Option<&Dev> {
        self.devices.iter().find(|d| d.id == id)
    }

    pub(crate) fn dev_mut(&mut self, id: i64) -> &mut Dev {
        if !self.devices.iter().any(|d| d.id == id) {
            self.devices.push(Dev { id, name: format!("pad {id}"), raw: RawPad::default(), entity: None });
        }
        self.devices.iter_mut().find(|d| d.id == id).unwrap()
    }

    pub fn btn(&self, id: &str) -> &'static str {
        self.bind1.face_letter(id)
    }

    pub fn plan_devices(&self) -> Vec<i64> {
        if self.plan_pads.is_empty() {
            return vec![];
        }
        let have: Vec<i64> = self.devices.iter().map(|d| d.id).collect();
        plan_pad_devices(&self.plan_pads, &have)
    }

    fn plan_slot_of_src(&self, src: &str) -> Option<usize> {
        let dev = match src {
            "pad1" => self.pad_device(),
            "pad2" => self.pad2_device(),
            _ => return None,
        };
        let have: Vec<i64> = self.devices.iter().map(|d| d.id).collect();
        let slots = plan_pad_slots(&self.plan_pads, &have);
        slots.iter().position(|d| *d == Some(dev))
    }

    pub fn plan_name_of_src(&self, src: &str) -> Option<String> {
        if let Some((n, _)) = self.solo_here().filter(|_| src == "keys" || src == "pad1") {
            return (!n.is_empty()).then(|| n.to_string());
        }
        let n = if src == "keys" {
            if self.plan_kb_team.is_none() {
                return None;
            }
            self.plan_kb_name.clone()
        } else {
            self.plan_slot_of_src(src).and_then(|i| self.plan_names.get(i).cloned())?
        };
        let n = n.trim();
        (!n.is_empty()).then(|| n.to_string())
    }

    pub fn plan_colour_of_src(&self, src: &str) -> Option<String> {
        if let Some((_, c)) = self.solo_here().filter(|_| src == "keys" || src == "pad1") {
            return (!c.is_empty()).then(|| c.to_string());
        }
        let c = if src == "keys" {
            self.plan_kb_team?;
            self.plan_kb_colour.clone()
        } else {
            self.plan_slot_of_src(src).and_then(|i| self.plan_colours.get(i).cloned())?
        };
        (!c.is_empty()).then_some(c)
    }

    fn solo_here(&self) -> Option<(&str, &str)> {
        match self.here_players.as_slice() {
            [(n, c, _)] => Some((n.as_str(), c.as_str())),
            _ => None,
        }
    }

    pub fn kb_own_seat(&self) -> bool {
        self.plan_kb_team.is_some() && !self.plan_pads.is_empty()
    }

    pub fn plan_several_here(&self) -> bool {
        self.plan_pads.len() + self.plan_kb_team.is_some() as usize >= 2
    }

    pub fn apply_here_plan(&mut self, plan: &iq_sgwplay::seats::Plan) -> usize {
        let here: Vec<&iq_sgwplay::seats::Seat> = plan.seats.iter().filter(|s| s.kind == "here").collect();
        let pad_id = |d: &str| d.strip_prefix("gilrs:").or_else(|| d.strip_prefix("sdl:")).or_else(|| d.strip_prefix("pad")).and_then(|n| n.trim().parse::<i64>().ok());
        let pads: Vec<(i64, i64, String, String)> = here.iter().filter_map(|s| pad_id(&s.device).map(|n| (n, s.index, s.name.clone(), s.colour.clone()))).collect();
        let kb = here.iter().find(|s| s.device == "keyboard");
        self.plan_pads = pads.iter().map(|p| p.0).collect();
        self.plan_teams = pads.iter().map(|p| p.1).collect();
        self.plan_names = pads.iter().map(|p| p.2.clone()).collect();
        self.plan_colours = pads.iter().map(|p| p.3.clone()).collect();
        self.plan_kb_team = kb.map(|s| s.index);
        self.plan_kb_name = kb.map(|s| s.name.clone()).unwrap_or_default();
        self.plan_kb_colour = kb.map(|s| s.colour.clone()).unwrap_or_default();
        self.here_players = here.iter().map(|s| (s.name.trim().to_string(), s.colour.clone(), s.index)).collect();
        self.here_share = plan.share_screen || here.len() < 2;
        if !here.is_empty() {
            self.keyboard = kb.is_some() || self.cfg.args.keyboard;
            self.auto_device = false;
        }
        if here.len() >= 2 {
            self.players_wanted = 2;
        }
        self.pick.local = plan.mode == "local" && here.len() >= 2;
        here.len()
    }

    pub fn pad_device(&self) -> i64 {
        if let Some(d) = self.plan_devices().first() {
            return *d;
        }
        if !self.s.device.is_empty() {
            if let Some((_, _, id)) = self.pad_choices().into_iter().find(|(k, _, _)| *k == self.s.device) {
                return id;
            }
        }
        let l: Vec<(i64, String, bool)> = self.devices.iter().map(|d| (d.id, d.name.clone(), true)).collect();
        Gamepad::pick(&l)
    }

    pub fn pad_choices(&self) -> Vec<(String, String, i64)> {
        let mut out: Vec<(String, String, i64)> = Vec::new();
        for d in &self.devices {
            let n = d.name.to_lowercase();
            if crate::pad::NOT_PADS.iter().any(|w| n.contains(w)) {
                continue;
            }
            let same = out.iter().filter(|(_, name, _)| *name == d.name).count();
            let key = if same == 0 { d.name.clone() } else { format!("{} #{}", d.name, same + 1) };
            out.push((key, d.name.clone(), d.id));
        }
        out
    }

    pub fn controls_options(&self) -> Vec<(String, String)> {
        let mut v = vec![("keys".to_string(), "Keyboard and mouse".to_string())];
        for (k, _, _) in self.pad_choices() {
            v.push((k.clone(), k));
        }
        v
    }

    pub fn controls_now(&self) -> String {
        if self.keyboard {
            return "keys".into();
        }
        let d = self.pad_device();
        if d >= 0 {
            if let Some((k, _, _)) = self.pad_choices().into_iter().find(|(_, _, id)| *id == d) {
                return k;
            }
        }
        "keys".into()
    }

    pub fn controls_name(&self) -> String {
        let now = self.controls_now();
        self.controls_options().into_iter().find(|(k, _)| *k == now).map(|(_, w)| w).unwrap_or_else(|| "Keyboard and mouse".into())
    }

    pub fn plan_controls_key(&self, device: &str) -> Option<String> {
        let device = device.trim();
        if device == "keyboard" {
            return Some("keys".into());
        }
        if let Some(n) = device.strip_prefix("pad").and_then(|n| n.trim().parse::<i64>().ok()) {
            return self.pad_choices().into_iter().find(|(_, _, id)| *id == n).map(|(k, _, _)| k);
        }
        let n: i64 = device.strip_prefix("gilrs:").or_else(|| device.strip_prefix("sdl:"))?.trim().parse().ok()?;
        let have: Vec<i64> = self.devices.iter().map(|d| d.id).collect();
        let dev = *plan_pad_devices(&[n], &have).first()?;
        self.pad_choices().into_iter().find(|(_, _, id)| *id == dev).map(|(k, _, _)| k)
    }

    pub fn set_controls(&mut self, key: &str) -> bool {
        if key == "keys" {
            self.s.keyboard = true;
        } else if self.pad_choices().iter().any(|(k, _, _)| k == key) {
            self.s.keyboard = false;
            self.s.device = key.to_string();
        } else {
            return false;
        }
        self.keyboard = self.s.keyboard || self.cfg.args.keyboard;
        self.pad_live = false;
        self.pad.clear_held();
        self.follow_devices();
        true
    }

    #[allow(dead_code)]
    pub fn first_run_controls(&mut self, default: Option<iq_pad::InputKind>) {
        match default {
            Some(k) if k.is_pad() => {
                if let Some((key, _, _)) = self.pad_choices().into_iter().next() {
                    self.set_controls(&key);
                }
            }
            Some(_) => {
                self.set_controls("keys");
            }
            None => {}
        }
    }

    pub fn follow_devices(&mut self) {
        if !self.auto_device {
            return;
        }
        let kb = self.s.keyboard || self.pad_device() < 0;
        if kb != self.keyboard {
            self.keyboard = kb;
            self.pad_live = false;
            self.pad.clear_held();
            eprintln!("vu_view: controls: {}", if kb { "keyboard and mouse" } else { "gamepad" });
        }
    }

    pub fn take_step_event(&mut self) -> Option<StepEv> {
        let mut found = None;
        let mut keep = VecDeque::new();
        while let Some(ev) = self.queue.pop_front() {
            match &ev {
                RawEv::Key { code, pressed: true, echo: false, .. } if *code == kc::ENTER || *code == kc::SPACE || *code == gk::KP_ENTER => {
                    found.get_or_insert(StepEv::Keys);
                }
                RawEv::MouseButton { pressed: true, .. } => {
                    found.get_or_insert(StepEv::Keys);
                }
                RawEv::Pad(PadEvent::Button { device, pressed: true, .. }) => {
                    if let Some((k, _, _)) = self.pad_choices().into_iter().find(|(_, _, id)| id == device) {
                        found.get_or_insert(StepEv::Pad(k));
                    }
                }
                RawEv::Key { code, .. } if *code == kc::ESCAPE => keep.push_back(ev.clone()),
                _ => {}
            }
        }
        self.queue = keep;
        found
    }

    pub fn cycle_controls(&mut self) -> String {
        let opts = self.controls_options();
        let now = self.controls_now();
        let i = opts.iter().position(|(k, _)| *k == now).map_or(0, |i| (i + 1) % opts.len());
        let key = opts[i].0.clone();
        self.set_controls(&key);
        key
    }

    pub fn pad2_device(&self) -> i64 {
        let first = self.pad_device();
        if let Some(d) = self.plan_devices().into_iter().find(|d| *d != first) {
            return d;
        }
        let l: Vec<(i64, String, bool)> =
            self.devices.iter().filter(|d| d.id != first).map(|d| (d.id, d.name.clone(), true)).collect();
        Gamepad::pick(&l)
    }

    pub fn seat_device(&self, sim: &Match, seat: i64) -> i64 {
        if !(sim.two_players() || sim.tp_turns()) {
            return if seat == 0 { self.pad_device() } else { -1 };
        }
        if (seat == 0) != (self.swap_pads && self.remote2.is_none()) { self.pad_device() } else { self.pad2_device() }
    }

    pub fn gp_mut(&mut self, g: usize) -> &mut Gamepad {
        match g {
            0 => &mut self.pad,
            1 => &mut self.pad2,
            2..=7 => &mut self.netgp[g],
            _ => &mut self.netgp2[g.clamp(8, 15) - 8],
        }
    }

    #[cfg(test)]
    pub fn pad_ref(&self, g: usize) -> &Gamepad {
        match g {
            0 => &self.pad,
            1 => &self.pad2,
            2..=7 => &self.netgp[g],
            _ => &self.netgp2[g.clamp(8, 15) - 8],
        }
    }

    pub fn any_free_aim(&self) -> bool {
        self.pad.free_aim || self.pad2.free_aim || self.netgp.iter().chain(self.netgp2.iter()).any(|g| g.free_aim)
    }

    pub fn net_pad(&self, seat: i8) -> Option<&RemotePad> {
        if seat == 1 { self.remote2.as_ref() } else { self.extra.iter().find(|e| e.seat == seat).map(|e| &e.pad) }
    }

    pub fn net_pad_d(&self, seat: i8, d: usize) -> Option<&RemotePad> {
        if d == 0 { self.net_pad(seat) } else { self.second.iter().find(|e| e.seat == seat).map(|e| &e.pad) }
    }

    fn net_pop(&mut self, seat: i8, d: usize) -> Option<(i64, bool)> {
        if d == 1 {
            self.second.iter_mut().find(|e| e.seat == seat).and_then(|e| e.pad.events.pop_front())
        } else if seat == 1 {
            self.remote2.as_mut().and_then(|r| r.events.pop_front())
        } else {
            self.extra.iter_mut().find(|e| e.seat == seat).and_then(|e| e.pad.events.pop_front())
        }
    }

    pub fn binds_is_second(&self, dev: i64) -> bool {
        let d2 = self.pad2_device();
        dev >= 0 && d2 >= 0 && dev == d2 && dev != self.pad_device()
    }

    pub fn binds(&self, dev: i64) -> &Bindings {
        if self.binds_is_second(dev) { &self.bind2 } else { &self.bind1 }
    }

    fn local_two(&self, sim: &Match) -> bool {
        sim.two_players() && self.remote2.is_none()
    }

    pub fn keys_on(&self) -> bool {
        self.keyboard && !self.pad_live
    }

    fn kp(&self, k: i64) -> bool {
        self.held.contains(&k)
    }

    pub fn keys_player(&self, m: &mut Match) -> Option<usize> {
        if self.mirror || !crate::netplay::not_joiner() {
            return crate::headset::joiner_eyes(m);
        }
        if !m.multi() {
            return None;
        }
        let k = self.pick.humans.iter().find(|x| x.src == "keys")?;
        let lead = self.pick.humans.iter().find(|x| x.src == k.lead && x.lead == k.lead).unwrap_or(k);
        (lead.seat >= 0).then(|| m.seat_player(lead.seat)).flatten()
    }

    pub fn keys_cutter(&self, m: &mut Match) -> bool {
        if m.huddle_open || m.pull_aiming {
            return false;
        }
        if !self.mirror && crate::netplay::not_joiner() && !m.multi() {
            let t = self.pad.team_of(m);
            return t >= 0 && m.offence == t && m.seat_for(t).is_some_and(|p| m.holder != Some(p));
        }
        let Some(me) = self.keys_player(m).filter(|&p| p < m.pl.len()) else { return false };
        m.offence == m.pl[me].team && m.holder != Some(me)
    }

    pub fn keys_thrower(&self, m: &mut Match) -> bool {
        if m.huddle_open || m.pull_aiming || self.keys_cutter(m) {
            return false;
        }
        let t = self.pad.team_of(m);
        if t < 0 || m.offence != t || m.phase != Phase::HOLD || m.holder.is_none() {
            return false;
        }
        if self.mirror || !crate::netplay::not_joiner() {
            return joiner_holds(m);
        }
        !m.ai_holds()
    }

    pub fn set_players(&mut self, sim: &mut Match, n: i64) -> bool {
        if n == 2 && self.pad2_device() < 0 {
            return false;
        }
        sim.human_team2 = if n == 2 { 1 - sim.human_team.max(0) } else { -1 };
        if n == 2 && sim.human_team < 0 {
            sim.human_team = 0;
        }
        sim.switch_human();
        self.pad2.scheme = self.pad.scheme.clone();
        self.pad2.show_path = self.pad.show_path;
        true
    }

    pub fn drive(&mut self, sim: &mut Match) -> bool {
        self.frame += 1;
        sim.one_player = crate::headset::wanted(&self.s);
        self.look_stick = (0.0, 0.0);
        self.tick_who();
        self.run_script(sim);
        self.pick_tick(sim);
        self.sync_auto_def(sim);
        if self.players_wanted == 2 && !sim.two_players() && self.pad2_device() >= 0 && !self.attract {
            if self.set_players(sim, 2) {
                self.players_wanted = 0;
            }
        }
        while let Some(ev) = self.queue.pop_front() {
            self.unhandled(sim, ev);
        }
        self.remote_buttons(sim);
        if self.pick.on {
            self.pick_sticks(sim);
            self.hold = true;
            return true;
        }
        self.throw_modes();
        if self.attract {
            sim.one_player = false;
            sim.auto_def = [false, false];
            self.time_scale = 1.0;
            self.throw_paused = false;
            self.hold = self.ext_hold;
            return self.hold;
        }
        self.variety_sync(sim);
        if self.pad.paused || self.ext_hold {
            self.hold = true;
            return true;
        }
        if self.turns_tick(sim) {
            self.hold = true;
            return true;
        }
        let ts = sim.time_scale();
        self.time_scale = if self.tight { ts.min(0.25) } else { ts };
        if sim.multi() && !self.pick.humans.is_empty() {
            self.steer_seats(sim, DT / self.time_scale.max(0.05));
        } else {
            self.steer_human(sim, DT / self.time_scale.max(0.05));
        }
        let t = self.pad.team_of(sim);
        self.throw_paused = self.pause_throw && sim.offence == t && self.throw_hold(sim);
        self.hold = self.throw_paused;
        if self.log_every > 0 && self.frame % self.log_every == 0 {
            self.log_state(sim, "");
        }
        self.hold
    }

    pub fn sync_auto_def(&self, sim: &mut Match) {
        if !crate::netplay::not_joiner() {
            return;
        }
        let net = |place: i8, d: usize| self.net_auto_def.iter().find(|e| e.0 == place).is_some_and(|e| e.1[d]);
        let second = if self.remote2.is_some() { net(1, 0) } else { self.s.auto_def2 };
        sim.auto_def = [self.s.auto_def, second];
        if !sim.multi() {
            return;
        }
        for i in 0..self.pick.humans.len() {
            let h = &self.pick.humans[i];
            if h.seat < 0 || h.lead != h.src {
                continue;
            }
            let on = match crate::pick::net_pad_of(h.src) {
                Some((place, d)) => net(place, d),
                None if self.pick.gp_index(i) == Some(1) => self.s.auto_def2,
                None => self.s.auto_def,
            };
            sim.set_seat_auto_def(h.seat as usize, on);
        }
    }

    pub fn keys_release(&self) -> bool {
        !self.throw_on_press || self.pause_throw
    }

    fn throw_modes(&mut self) {
        PRESS_THROWS.store(!self.keys_release(), std::sync::atomic::Ordering::Relaxed);
        let rel = !self.throw_on_press;
        let turn_net = self.turn_src().is_some_and(|s| s.starts_with("net"));
        self.pad.release_throws = rel || (self.pause_throw && !self.keyboard) || turn_net;
        let net1 = self.remote2.is_some() || self.pick.humans.iter().any(|h| h.src == "net1");
        self.pad2.release_throws = rel || self.pause_throw || net1;
        for g in self.netgp.iter_mut().chain(self.netgp2.iter_mut()) {
            g.release_throws = true;
        }
    }

    fn head_mode_on(&self, sim: &Match) -> bool {
        self.head_mode && sim.human_team >= 0
    }

    fn look_l3(&mut self, sim: &mut Match, pressed: bool) -> bool {
        if !pressed && std::mem::take(&mut self.l3_look_done) {
            return true;
        }
        if !pressed && self.l3_look.take().is_some() {
            let a = self.pad.press(sim, jb::LEFT_STICK);
            self.pad_action(sim, &a, false);
            let a = self.pad.release(sim, jb::LEFT_STICK);
            self.pad_action(sim, &a, false);
            return true;
        }
        if !pressed || !self.head_mode_on(sim) || !sim.practice.is_empty() {
            return false;
        }
        if self.pad.camera_on_l3 {
            self.l3_look = Some(0.0);
        } else {
            self.toggle_head_stick(sim, false);
        }
        true
    }

    fn held_sticks(&mut self, sim: &mut Match, delta: f64) {
        if let Some(t) = self.l3_look.as_mut() {
            *t += delta;
            if *t >= crate::pad::LOOK_HOLD {
                self.l3_look = None;
                self.l3_look_done = true;
                self.toggle_head_stick(sim, false);
            }
        }
        if std::mem::take(&mut self.pad.recentre_req) | std::mem::take(&mut self.pad2.recentre_req) {
            self.pad_action(sim, "recentre", false);
        }
    }

    fn toggle_head_stick(&mut self, sim: &mut Match, keys: bool) {
        self.head_stick = !self.head_stick;
        let what = if self.head_stick { "your head" } else { "the aim" };
        sim.say(&format!("{}: {what}", if keys { "Mouse" } else { "Left stick" }));
    }

    fn throw_hold(&self, sim: &Match) -> bool {
        if self.keyboard {
            return self.keys.arrow != 0 && self.pad.aiming && sim.phase == Phase::HOLD;
        }
        self.pad.composing(sim)
    }

    fn steer_human(&mut self, sim: &mut Match, delta: f64) {
        let mut v = GV2::ZERO;
        let t = self.pad.team_of(sim);
        let cutter = if sim.multi() { sim.seat_for(t).is_some() } else { self.keys_cutter(sim) };
        let arrows = !self.keyboard || (sim.offence != t && !sim.huddle_open && !sim.pull_aiming) || cutter;
        if self.kp(kc::W) || (arrows && self.kp(gk::UP)) {
            v.y -= 1.0;
        }
        if self.kp(kc::S) || (arrows && self.kp(gk::DOWN)) {
            v.y += 1.0;
        }
        if self.kp(kc::A) || (arrows && self.kp(gk::LEFT)) {
            v.x -= 1.0;
        }
        if self.kp(kc::D) || (arrows && self.kp(gk::RIGHT)) {
            v.x += 1.0;
        }
        let mut dev = if sim.two_players() { self.seat_device(sim, 0) } else { self.pad_device() };
        if sim.tp_turns() {
            dev = self.seat_device(sim, sim.tp_turn);
            if sim.tp_turn != self.turn_seen {
                self.pad.clear_held();
                self.turn_seen = sim.tp_turn;
            }
        } else {
            self.turn_seen = 0;
        }
        let turn = self.turn_src().map(str::to_string);
        let mut keys_ok = true;
        let mut turn_net: Option<RemotePad> = None;
        match turn.as_deref() {
            None | Some("local") => {}
            Some("keys") => dev = -1,
            Some("pad1") => {
                dev = self.pad_device();
                keys_ok = false;
            }
            Some("pad2") => {
                dev = self.pad2_device();
                keys_ok = false;
            }
            Some(_) => {
                dev = -1;
                keys_ok = false;
                turn_net = Some(self.turn_pad.as_ref().map(|(_, rp)| rp.clone()).unwrap_or_default());
            }
        }
        if !keys_ok {
            v = GV2::ZERO;
        }
        let mut left = GV2::ZERO;
        let mut right = GV2::ZERO;
        let mut trig = [0.0f64; 2];
        let mut net_axes: Option<(GV3, GV3)> = None;
        if keys_ok && (self.keys_on() || turn.as_deref() == Some("keys")) && !self.local_two(sim) && !sim.tp_turns() {
            let keys_o = sim.offence == t && !sim.huddle_open;
            if keys_o {
                self.apply_keys();
            }
            trig = if keys_o { [self.keys.lt(), self.keys.rt()] } else { [0.0, 0.0] };
        } else if let Some(rp) = &turn_net {
            left = GV2::new(rp.ls.0 as f64, rp.ls.1 as f64);
            right = GV2::new(rp.rs.0 as f64, rp.rs.1 as f64);
            trig = [rp.lt as f64, rp.rt as f64];
            if rp.right != (0.0, 0.0) || rp.up != (0.0, 0.0) {
                net_axes = Some((GV3::new(rp.right.0 as f64, 0.0, rp.right.1 as f64), GV3::new(rp.up.0 as f64, 0.0, rp.up.1 as f64)));
            }
        } else if dev >= 0 {
            let (l, r, tr) = self.read_pad(dev);
            left = l;
            right = r;
            trig = tr;
        }
        if sim.huddle_open && self.kp(kc::B) {
            sim.breathe(delta);
        }
        if sim.ttb && !self.pad.ttb_held.is_empty() {
            if self.keyboard {
                self.apply_keys();
            } else if dev >= 0 {
                let (_, _, tr) = self.read_pad(dev);
                self.pad.lt = tr[0];
                self.pad.rt = tr[1];
            }
            self.pad.ttb_sweep(sim);
        }
        self.head_turn = 0.0;
        let (mut left, mut right) = (left, right);
        if crate::headset::wanted(&self.s) {
            self.look_stick = (right.x as f32, right.y as f32);
            right = GV2::ZERO;
        } else if self.head_mode_on(sim) {
            if sim.offence != t {
                self.head_turn = left.x as f32;
                left = right;
                right = GV2::ZERO;
            } else if self.head_stick {
                self.head_turn = left.x as f32;
                left = GV2::ZERO;
            }
        }
        if vu_sim::fixes::thrower_pivot() && (self.kp(81) || self.kp(69)) {
            if self.kp(81) && self.kp(69) {
                sim.pivot_ang = 0.0;
            } else {
                sim.pivot_turn(if self.kp(69) { 1.0 } else { -1.0 }, delta);
            }
        }
        let axes = (self.pad.screen_right, self.pad.screen_up);
        if let Some((r, u)) = net_axes {
            self.pad.screen_right = r;
            self.pad.screen_up = u;
        }
        self.pad.update(sim, delta, left, right, false, v, trig[0], trig[1]);
        if net_axes.is_some() {
            (self.pad.screen_right, self.pad.screen_up) = axes;
        }
        self.held_sticks(sim, delta);
        if sim.two_players() {
            let dev2 = self.seat_device(sim, 1);
            let (mut l2, mut r2, mut tr2) = (GV2::ZERO, GV2::ZERO, [0.0, 0.0]);
            self.pad2.screen_right = self.pad.screen_right;
            self.pad2.screen_up = self.pad.screen_up;
            if let Some(rp) = &self.remote2 {
                l2 = GV2::new(rp.ls.0 as f64, rp.ls.1 as f64);
                r2 = GV2::new(rp.rs.0 as f64, rp.rs.1 as f64);
                tr2 = [rp.lt as f64, rp.rt as f64];
                self.pad2.screen_right = GV3::new(rp.right.0 as f64, 0.0, rp.right.1 as f64);
                self.pad2.screen_up = GV3::new(rp.up.0 as f64, 0.0, rp.up.1 as f64);
            } else if dev2 >= 0 {
                let (l, r, tr) = self.read_pad(dev2);
                l2 = l;
                r2 = r;
                tr2 = tr;
            }
            sim.acting = sim.human_team2;
            self.pad2.update(sim, delta, l2, r2, false, GV2::ZERO, tr2[0], tr2[1]);
            sim.acting = -1;
        }
        self.keys_note_left -= delta;
    }

    fn steer_seats(&mut self, sim: &mut Match, delta: f64) {
        let n = self.pick.humans.len();
        for i in 0..n {
            let (si, src, lead) = (self.pick.humans[i].seat, self.pick.humans[i].src, self.pick.humans[i].lead);
            if self.pick.humans[i].lead != src || si < 0 || (!sim.seat_plays(si) && !sim.huddle_open) {
                continue;
            }
            let Some(g) = self.pick.gp_index(i) else { continue };
            let mut left = GV2::ZERO;
            let mut right = GV2::ZERO;
            let mut trig = [0.0f64; 2];
            let mut v = GV2::ZERO;
            let mut net_axes: Option<(GV3, GV3)> = None;
            let group: Vec<&'static str> = self.pick.humans.iter().filter(|h| h.lead == lead).map(|h| h.src).collect();
            for s in group {
                if s == "keys" {
                    if g == 0 && self.keys_on() {
                        let t = self.pad.team_of(sim);
                        let arrows = self.keys_cutter(sim) || sim.seat_for(t).is_some() || (sim.offence != t && !sim.huddle_open && !sim.pull_aiming);
                        if self.kp(kc::W) || (arrows && self.kp(gk::UP)) {
                            v.y -= 1.0;
                        }
                        if self.kp(kc::S) || (arrows && self.kp(gk::DOWN)) {
                            v.y += 1.0;
                        }
                        if self.kp(kc::A) || (arrows && self.kp(gk::LEFT)) {
                            v.x -= 1.0;
                        }
                        if self.kp(kc::D) || (arrows && self.kp(gk::RIGHT)) {
                            v.x += 1.0;
                        }
                        if sim.offence == t && !sim.huddle_open {
                            self.apply_keys();
                            trig = [self.keys.lt(), self.keys.rt()];
                        }
                    }
                } else if let Some((seat, d)) = crate::pick::net_pad_of(s) {
                    let Some(rp) = self.net_pad_d(seat, d) else { continue };
                    left = GV2::new(rp.ls.0 as f64, rp.ls.1 as f64);
                    right = GV2::new(rp.rs.0 as f64, rp.rs.1 as f64);
                    trig = [rp.lt as f64, rp.rt as f64];
                    net_axes = Some((GV3::new(rp.right.0 as f64, 0.0, rp.right.1 as f64), GV3::new(rp.up.0 as f64, 0.0, rp.up.1 as f64)));
                } else {
                    let dev = if s == "pad1" { self.pad_device() } else { self.pad2_device() };
                    if dev >= 0 {
                        let (l, r, tr) = self.read_pad(dev);
                        left = l;
                        right = r;
                        trig = tr;
                    }
                }
            }
            if g >= 1 {
                let (sr, su) = (self.pad.screen_right, self.pad.screen_up);
                let gp = self.gp_mut(g);
                gp.screen_right = sr;
                gp.screen_up = su;
                if let Some((r, u)) = net_axes {
                    gp.screen_right = r;
                    gp.screen_up = u;
                }
            }
            if g == 0 && crate::headset::wanted(&self.s) {
                self.look_stick = (right.x as f32, right.y as f32);
                right = GV2::ZERO;
            }
            let gp = self.gp_mut(g);
            sim.seat_in(si);
            gp.update(sim, delta, left, right, false, v, trig[0], trig[1]);
            sim.seat_out();
        }
        self.keys_note_left -= delta;
    }

    fn seat_event(&mut self, sim: &mut Match, ev: &RawEv) -> bool {
        let Some(i) = self.pick_human_of(ev) else {
            return matches!(ev, RawEv::Pad(_));
        };
        let si = self.pick.humans[i].seat;
        if si < 0 {
            return matches!(ev, RawEv::Pad(_));
        }
        if !sim.seat_plays(si) && !sim.huddle_open {
            return !self.menu_key(ev);
        }
        let Some(g) = self.pick.gp_index(i) else { return true };
        match ev {
            RawEv::Pad(pe) => {
                let device = match pe {
                    PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => *device,
                };
                let tr = if self.binds_is_second(device) { self.bind2.translate(*pe) } else { self.bind1.translate(*pe) };
                let Some(PadEvent::Button { index, pressed, .. }) = tr else { return true };
                self.note_shoulders(index, pressed);
                sim.seat_in(si);
                let gp = self.gp_mut(g);
                let act = if pressed { gp.press(sim, index) } else { gp.release(sim, index) };
                sim.seat_out();
                self.pad_action(sim, &act, g == 1);
                true
            }
            RawEv::Key { code, pressed, echo, ctrl, .. } if g == 0 => {
                sim.seat_in(si);
                self.key_event(sim, *code, *pressed, *echo, *ctrl);
                sim.seat_out();
                true
            }
            RawEv::MouseMove { ground, rel } if g == 0 => {
                sim.seat_in(si);
                self.mouse_move(sim, *ground, *rel);
                sim.seat_out();
                true
            }
            RawEv::MouseButton { right, pressed, ground } if g == 0 => {
                sim.seat_in(si);
                self.mouse_button(sim, *right, *pressed, *ground);
                sim.seat_out();
                true
            }
            _ => true,
        }
    }

    fn menu_key(&mut self, ev: &RawEv) -> bool {
        match ev {
            RawEv::Key { code, .. } => *code == kc::ESCAPE,
            RawEv::Pad(pe @ PadEvent::Button { device, .. }) => {
                let tr = if self.binds_is_second(*device) { self.bind2.translate(*pe) } else { self.bind1.translate(*pe) };
                matches!(tr, Some(PadEvent::Button { index, .. }) if index == jb::START || index == jb::BACK)
            }
            _ => false,
        }
    }

    pub fn read_pad_pub(&self, dev: i64) -> (GV2, GV2, [f64; 2]) {
        self.read_pad(dev)
    }

    fn read_pad(&self, dev: i64) -> (GV2, GV2, [f64; 2]) {
        let Some(d) = self.dev(dev) else { return (GV2::ZERO, GV2::ZERO, [0.0; 2]) };
        let bd = self.binds(dev);
        let (lx, ly) = bd.stick(&d.raw, "ls");
        let (rx, ry) = bd.stick(&d.raw, "rs");
        (
            GV2::new(lx, ly),
            GV2::new(rx, ry),
            [bd.axis(&d.raw, ja::TRIGGER_LEFT), bd.axis(&d.raw, ja::TRIGGER_RIGHT)],
        )
    }

    fn apply_keys(&mut self) {
        let h = self.keys.apply();
        self.pad.lb_down = h.lb_down;
        self.pad.rb_down = h.rb_down;
        self.pad.x_down = h.x_down;
        self.pad.y_down = h.y_down;
        self.pad.lt = h.lt;
        self.pad.rt = h.rt;
    }

    fn run_script(&mut self, sim: &mut Match) {
        let Some(sc) = self.cfg.script.as_ref() else { return };
        while self.script_i < sc.cmds.len() && sc.cmds[self.script_i].0 <= self.frame {
            let cmd = sc.cmds[self.script_i].1.clone();
            self.script_i += 1;
            match cmd {
                Cmd::Key { code, down, ctrl, shift } => self.push_key(code, down, false, ctrl, shift, false),
                Cmd::PadButton { dev, index, down } => self.push_pad_button(dev, index, down),
                Cmd::PadAxis { dev, axis, value } => self.push_pad_axis(dev, axis, value),
                Cmd::Ground(x, z) => self.mouse_ground = Some(GV3::f32(x, 0.0, z)),
                Cmd::MouseMove => {
                    let g = self.mouse_ground;
                    self.queue.push_back(RawEv::MouseMove { ground: g, rel: 100.0 });
                }
                Cmd::MouseButton { right, down } => {
                    let g = self.mouse_ground;
                    self.queue.push_back(RawEv::MouseButton { right, pressed: down, ground: g });
                }
                Cmd::Set(k, v) => self.script_set(&k, &v),
                Cmd::Log(l) => {
                    self.log_state(sim, &l);
                    self.log_pick(sim, &l);
                }
                Cmd::Text(t) => self.push_text(&t),
                Cmd::Quit => self.quit = true,
            }
        }
    }

    fn script_set(&mut self, k: &str, v: &str) {
        let on = v == "1" || v == "true" || v == "on";
        match k {
            "keyboard" => {
                self.keyboard = on;
                self.auto_device = false;
            }
            "chat" => {
                self.chat_test = on;
                self.chat_ok = on;
            }
            "pause_throw" => self.pause_throw = on,
            "throw_on_press" => self.throw_on_press = on,
            "keys_advanced" => self.keys_advanced = on,
            "show_path" => {
                self.pad.show_path = on;
                self.pad2.show_path = on;
            }
            "tight" => self.tight = on,
            "swap_pads" => self.swap_pads = on,
            "padname" => {
                if let Some((n, name)) = v.split_once(':') {
                    if let Ok(n) = n.parse::<i64>() {
                        self.dev_mut(n).name = name.replace('_', " ");
                    }
                }
            }
            "controls" => {
                self.set_controls(&v.replace('_', " "));
            }
            "scheme" => {
                self.pad.scheme = v.to_string();
                self.pad2.scheme = v.to_string();
            }
            _ => eprintln!("vu_view: script: unknown setting {k}"),
        }
    }

    pub fn log_state(&self, sim: &mut Match, label: &str) {
        let seat = sim.seat_for(self.pad.team_of(sim));
        if std::env::var("VU_INPUT_TARGETS").is_ok() && self.pad.aiming {
            let t: Vec<String> = pad::targets(sim).iter().map(|t| format!("{}@({:.0},{:.0}){}", t.who.map_or(0, |w| sim.pl[w].number), t.at.x, t.at.z, if t.open { "*" } else { "" })).collect();
            eprintln!("[targets] {}", t.join(" "));
        }
        let hp = |p: Option<usize>| match p {
            Some(i) => format!("#{} ({:.2}, {:.2})", sim.pl[i].number, sim.pl[i].pos.x, sim.pl[i].pos.z),
            None => "-".into(),
        };
        let st = sim.human.map(|i| sim.pl[i].steer);
        eprintln!(
            "[input f={} t={:.2}s] {label} human_team={} offence={} phase={} human={} seat={} steer={} holder={} disc=({:.1},{:.1},{:.1}) aiming={} aim=({:.1},{:.1}) snapped={} huddle={} pull_aiming={} score={:?} last={:?} paused={} held={} click_kind={}{} windup={:?}",
            self.frame,
            sim.clock,
            sim.human_team,
            sim.offence,
            sim.phase,
            hp(sim.human),
            hp(seat),
            st.map_or("-".into(), |s| format!("({:.2},{:.2})", s.x, s.z)),
            hp(sim.holder),
            sim.disc.pos.x,
            sim.disc.pos.y,
            sim.disc.pos.z,
            self.pad.aiming,
            self.pad.aim.x,
            self.pad.aim.z,
            self.pad.snapped.map_or("-".into(), |q| format!("#{}", sim.pl[q].number)),
            sim.huddle_open,
            sim.pull_aiming,
            sim.score,
            self.pad.last_action,
            self.pad.paused,
            self.hold,
            if self.high { "high_" } else { "" },
            self.kind,
            sim.windup_kind,
        );
        let ht = sim.human_team;
        let own = sim.own_of(ht);
        let own_s = own.map_or("-".into(), |i| format!("#{} ({:.2}, {:.2})", sim.pl[i].number, sim.pl[i].pos.x, sim.pl[i].pos.z));
        let sess = sim.session_name();
        eprintln!("[own f={}] {label} own={own_s} cutter_seat={:?} practice={:?} session={:?} human_team2={} two={}", self.frame, sim.cutter_seat, sim.practice, sess, sim.human_team2, sim.practice_two);
        eprintln!(
            "[ui f={}] {label} cam_next={} card_toggle={} card_up={} who_held={:.2} menu_up={} want_menu={} swap_pads={} pad_lt={:.2} lb={} x={} dev={} dev2={}",
            self.frame, self.out.cam_next, self.card_toggle, self.card_up, self.who_held(), self.menu_up, self.out.want_menu, self.swap_pads, self.pad.lt, self.pad.lb_down, self.pad.x_down,
            self.seat_device(sim, 0), self.seat_device(sim, 1)
        );
    }

    pub fn push_key(&mut self, code: i64, pressed: bool, echo: bool, ctrl: bool, shift: bool, alt: bool) {
        if alt && pressed && !echo && !ctrl && !self.menu_up && self.chat.is_none() && !self.pick.on {
            if let Some(l) = crate::padlayer::letter_of(code) {
                if crate::padlayer::is_heading_letter(l) {
                    self.out.alt_menu = Some(l);
                    return;
                }
            }
        }
        if ctrl {
            use crate::ui::{KEY_0, KEY_EQUAL, KEY_KP_ADD, KEY_KP_SUBTRACT, KEY_MINUS, KEY_PLUS};
            if [KEY_EQUAL, KEY_PLUS, KEY_KP_ADD, KEY_MINUS, KEY_KP_SUBTRACT, KEY_0].contains(&code) {
                if pressed {
                    match code {
                        KEY_0 => self.text_reset = true,
                        KEY_MINUS | KEY_KP_SUBTRACT => self.text_step -= 1,
                        _ => self.text_step += 1,
                    }
                }
                return;
            }
        }
        self.queue.push_back(RawEv::Key { code, pressed, echo, ctrl, shift, alt });
    }

    pub fn push_pad_button(&mut self, dev: i64, index: i64, pressed: bool) {
        let d = self.dev_mut(dev);
        if (index as usize) < d.raw.buttons.len() {
            d.raw.buttons[index as usize] = pressed;
        }
        self.queue.push_back(RawEv::Pad(PadEvent::Button { device: dev, index, pressed }));
    }

    pub fn push_pad_axis(&mut self, dev: i64, axis: i64, value: f64) {
        let d = self.dev_mut(dev);
        if (axis as usize) < d.raw.axes.len() {
            d.raw.axes[axis as usize] = value as f32;
        }
        self.queue.push_back(RawEv::Pad(PadEvent::Motion { device: dev, axis, value }));
    }

    pub fn chosen_kind(&self) -> iq_pad::InputKind {
        iq_pad::InputKind::of_pad(!self.keyboard)
    }

    pub fn hint_kind(&self) -> iq_pad::InputKind {
        static FORCED: std::sync::OnceLock<Option<iq_pad::InputKind>> = std::sync::OnceLock::new();
        if let Some(k) = FORCED.get_or_init(|| std::env::var("VU_HINT_KIND").ok().map(|v| iq_pad::InputKind::from_key(&v))) {
            return *k;
        }
        if self.setting_follows() || (self.row_chosen() && !self.plan_several_here() && !self.kb_own_seat()) {
            return self.chosen_kind();
        }
        if !self.keyboard {
            return iq_pad::InputKind::Pad;
        }
        if self.hint_follow.0 != self.keyboard {
            return self.chosen_kind();
        }
        let mut f = self.hint_follow.1;
        f.tick(std::time::Instant::now());
        f.kind()
    }

    pub fn seat_kind(&self, seat: i64, two_here: bool) -> iq_pad::InputKind {
        match (two_here, seat) {
            (false, _) => self.hint_kind(),
            (true, 0) => self.chosen_kind(),
            (true, _) => iq_pad::InputKind::Pad,
        }
    }

    pub fn setting_follows(&self) -> bool {
        self.auto_device && !self.plan_several_here() && !self.kb_own_seat() && self.plan_pads.is_empty() && self.plan_kb_team.is_none() && self.players_wanted < 2
    }

    fn row_chosen(&self) -> bool {
        !self.plan_pads.is_empty() || self.plan_kb_team.is_some()
    }

    pub(crate) fn strict_ignores(&self, ev: &RawEv) -> bool {
        if !self.row_chosen() || self.menu_up || self.plan_several_here() || self.kb_own_seat() {
            return false;
        }
        match ev {
            RawEv::Pad(_) => self.keyboard,
            RawEv::Key { code, .. } => !self.keyboard && *code != kc::ESCAPE && *code != kc::F1,
            RawEv::MouseButton { .. } | RawEv::MouseMove { .. } => !self.keyboard,
        }
    }

    fn device_pressed(&mut self, ev: &RawEv) -> Option<iq_pad::InputKind> {
        use iq_pad::InputKind as K;
        const STICK_ON: f64 = 0.6;
        match ev {
            RawEv::Pad(PadEvent::Button { pressed: true, .. }) => Some(K::Pad),
            RawEv::Pad(PadEvent::Motion { device, value, .. }) => {
                let now = std::time::Instant::now();
                if value.abs() < STICK_ON {
                    if value.abs() < 0.3 && self.stick_since.is_some_and(|(d, _)| d == *device) {
                        self.stick_since = None;
                    }
                    return None;
                }
                match self.stick_since {
                    Some((d, t)) if d == *device => (now.duration_since(t) >= iq_pad::hints::Follow::DEBOUNCE).then_some(K::Pad),
                    _ => {
                        self.stick_since = Some((*device, now));
                        None
                    }
                }
            }
            RawEv::Key { code, pressed: true, echo: false, ctrl: false, .. } if ![4194325, 4194326, 4194327, 4194328].contains(code) => Some(K::KeyboardMouse),
            RawEv::MouseButton { pressed: true, .. } if !self.menu_up => Some(K::KeyboardMouse),
            _ => None,
        }
    }

    pub(crate) fn follow_setting(&mut self, ev: &RawEv) {
        if !self.setting_follows() {
            return;
        }
        let Some(used) = self.device_pressed(ev) else { return };
        if used == self.chosen_kind() {
            return;
        }
        let key = match (used, ev) {
            (iq_pad::InputKind::Pad, RawEv::Pad(PadEvent::Button { device, .. } | PadEvent::Motion { device, .. })) => {
                match self.pad_choices().into_iter().find(|(_, _, id)| id == device) {
                    Some((k, _, _)) => k,
                    None => return,
                }
            }
            _ => "keys".to_string(),
        };
        if self.set_controls(&key) {
            self.stick_since = None;
            self.save_settings();
            self.controls_notice = Some(controls_notice(used));
            eprintln!("vu_view: controls follow the device in use: {}", if used.is_pad() { "gamepad" } else { "keyboard and mouse" });
        }
    }

    fn note_hint_device(&mut self, ev: &RawEv) {
        use iq_pad::InputKind as K;
        let used = match ev {
            RawEv::Pad(PadEvent::Button { pressed: true, .. }) => K::Pad,
            RawEv::Pad(PadEvent::Motion { value, .. }) if value.abs() > 0.5 => K::Pad,
            RawEv::Key { pressed: true, echo: false, .. } | RawEv::MouseButton { pressed: true, .. } => K::KeyboardMouse,
            _ => return,
        };
        let now = std::time::Instant::now();
        if self.hint_follow.0 != self.keyboard {
            self.hint_follow = (self.keyboard, iq_pad::hints::Follow::last_used(self.chosen_kind()));
        }
        self.hint_follow.1.tick(now);
        self.hint_follow.1.used(used, now);
    }

    pub(crate) fn note_device(&mut self, ev: &RawEv) {
        self.follow_setting(ev);
        self.note_hint_device(ev);
        if !self.keyboard || self.kb_own_seat() || self.row_chosen() {
            return;
        }
        match ev {
            RawEv::Pad(PadEvent::Button { pressed: true, .. }) => self.pad_live = true,
            RawEv::Pad(PadEvent::Motion { value, .. }) if value.abs() > 0.5 => self.pad_live = true,
            RawEv::Key { pressed: true, echo: false, .. } | RawEv::MouseButton { pressed: true, .. } => self.pad_live = false,
            _ => {}
        }
    }

    fn chat_key(&mut self, ev: &RawEv) -> bool {
        let RawEv::Key { code, pressed, echo, .. } = *ev else { return false };
        if self.chat.is_none() {
            if pressed && !echo && code == kc::ENTER && crate::netplay::debug_log() {
                eprintln!("[chat] f={} Enter: chat_ok {} menu_up {} pick {}", self.frame, self.chat_ok, self.menu_up, self.pick.on);
            }
            if pressed && !echo && code == kc::ENTER && self.chat_ok && !self.menu_up && !self.pick.on && !self.dialog_up {
                self.chat = Some(String::new());
                return true;
            }
            return false;
        }
        if !pressed {
            self.held.remove(&code);
            return true;
        }
        match code {
            kc::ENTER | gk::KP_ENTER if !echo => {
                let t = self.chat.take().unwrap_or_default();
                if !t.trim().is_empty() {
                    if crate::netplay::debug_log() {
                        eprintln!("[chat] f={} sent {:?}", self.frame, t.trim());
                    }
                    self.chat_out.push(t.trim().to_string());
                }
            }
            kc::ESCAPE if !echo => self.chat = None,
            kc::BACKSPACE => {
                if let Some(t) = self.chat.as_mut() {
                    t.pop();
                }
            }
            _ => {}
        }
        true
    }

    fn unhandled(&mut self, sim: &mut Match, mut ev: RawEv) {
        if self.chat_key(&ev) {
            return;
        }
        if let RawEv::Key { code, pressed, echo, .. } = &ev {
            if *pressed {
                self.held.insert(*code);
            } else if !echo {
                self.held.remove(code);
            }
        }
        if self.fkeys {
            if let RawEv::Key { code, pressed, echo, shift, .. } = &mut ev {
                let k = *code;
                if *pressed {
                    if !*echo || !self.fk_down.contains_key(&k) {
                        if let Some(to) = fkey_pad(k, *shift) {
                            self.fk_down.insert(k, to);
                        }
                    }
                } else if let Some(to) = self.fk_down.remove(&k) {
                    *code = to;
                    *shift = false;
                }
                if *pressed {
                    if let Some(to) = self.fk_down.get(&k) {
                        *code = *to;
                        *shift = false;
                    }
                }
            }
        }
        self.note_device(&ev);
        if let RawEv::Key { code: 4194335, pressed, echo, .. } = ev {
            if vu_sim::fixes::f4_replays() {
                if pressed && !echo {
                    self.out.defender_view = self.out.defender_view.wrapping_add(1);
                }
                return;
            }
        }
        if self.menu_up {
            self.to_menu(ev);
            return;
        }
        if self.dialog_up && self.dialog_divert(&ev) {
            return;
        }
        if self.pick.on {
            self.pick_event(sim, &ev);
            return;
        }
        if self.turns_event(sim, &ev) {
            return;
        }
        if sim.multi() && !self.pick.humans.is_empty() && self.seat_event(sim, &ev) {
            return;
        }
        if self.strict_ignores(&ev) {
            return;
        }
        match ev {
            RawEv::Pad(pe) => self.pad_event(sim, pe),
            RawEv::Key { code, pressed, echo, ctrl, .. } => self.key_event(sim, code, pressed, echo, ctrl),
            RawEv::MouseMove { ground, rel } => self.mouse_move(sim, ground, rel),
            RawEv::MouseButton { right, pressed, ground } => self.mouse_button(sim, right, pressed, ground),
        }
    }

    fn remote_buttons(&mut self, sim: &mut Match) {
        while let Some((index, pressed)) = self.turn_pad.as_mut().and_then(|(_, rp)| rp.events.pop_front()) {
            self.turn_button(sim, index, pressed);
        }
        for seat in 1..8i8 {
            for d in 0..2 {
                while let Some((index, pressed)) = self.net_pop(seat, d) {
                    self.net_button(sim, seat, d, index, pressed);
                }
            }
        }
    }

    fn net_button(&mut self, sim: &mut Match, seat: i8, d: usize, index: i64, pressed: bool) {
        {
            if self.pick.on {
                if index != NET_NEXT_CUT {
                    self.pick_remote_button(sim, seat, d, index, pressed);
                }
                return;
            }
            if sim.multi() && !self.pick.humans.is_empty() {
                if index == jb::START || index == jb::BACK {
                    return;
                }
                let Some(si) = self.net_seat(seat, d) else { return };
                if !sim.seat_plays(si) && !sim.huddle_open {
                    return;
                }
                sim.seat_in(si);
                let gp = self.gp_mut(if d == 0 { seat as usize } else { 8 + seat as usize });
                if index == NET_NEXT_CUT {
                    let said = if pressed { gp.cycle_cut(sim) } else { String::new() };
                    sim.seat_out();
                    if crate::netplay::debug_log() && pressed {
                        eprintln!("[remote] f={} next cut -> '{}' (seat {})", self.frame, said, si);
                    }
                    return;
                }
                let act = if pressed { gp.press(sim, index) } else { gp.release(sim, index) };
                sim.seat_out();
                if crate::netplay::debug_log() {
                    eprintln!("[remote] f={} button {} {} -> '{}' (seat {})", self.frame, index, if pressed { "down" } else { "up" }, act, si);
                }
                if act != "camera" && act != "card" && act != "again" && act != "recentre" {
                    self.pad_action(sim, &act, true);
                }
                return;
            }
            if d != 0 || seat != 1 || !sim.two_players() || index == jb::START || index == jb::BACK {
                return;
            }
            sim.acting = self.pad2.team_of(sim);
            if index == NET_NEXT_CUT {
                if pressed {
                    let _ = self.pad2.cycle_cut(sim);
                }
                sim.acting = -1;
                return;
            }
            let act = if pressed { self.pad2.press(sim, index) } else { self.pad2.release(sim, index) };
            sim.acting = -1;
            if crate::netplay::debug_log() {
                let ai = sim.ai_holds();
                eprintln!(
                    "[remote] f={} button {} {} -> '{}' (second pad: team {} aiming {} aim_set {} snapped {:?}; phase {:?} holder {:?} offence {}; windup_left {:.2} pick_left {:.2} ai_holds {})",
                    self.frame, index, if pressed { "down" } else { "up" }, act, self.pad2.team_of(sim), self.pad2.aiming, self.pad2.aim_set, self.pad2.snapped, sim.phase, sim.holder, sim.offence,
                    sim.windup_left, sim.pick_left, ai
                );
            }
            if act != "camera" && act != "card" && act != "again" && act != "recentre" {
                self.pad_action(sim, &act, true);
            }
        }
    }

    pub fn net_collect(&mut self, sim: &mut Match) -> NetPadOut {
        self.mirror = true;
        self.frame += 1;
        self.tick_who();
        self.run_script(sim);
        let mut out = NetPadOut::default();
        let cutter = self.keys_cutter(sim);
        while let Some(ev) = self.queue.pop_front() {
            if self.chat_key(&ev) {
                continue;
            }
            if let RawEv::Key { code, pressed, echo, .. } = &ev {
                if *pressed {
                    self.held.insert(*code);
                } else if !*echo {
                    self.held.remove(code);
                }
            }
            self.note_device(&ev);
            if self.menu_up {
                self.to_menu(ev);
                continue;
            }
            if self.pick.on && self.net_pick_event(sim, &ev, &mut out) {
                continue;
            }
            match ev {
                RawEv::Pad(pe) if self.binds_is_second(match pe { PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => device }) => {
                    if let Some(PadEvent::Button { index, pressed, .. }) = self.bind2.translate(pe) {
                        if index != jb::START && index != jb::BACK && index != jb::GUIDE {
                            out.buttons2.push((index, pressed));
                        }
                    }
                }
                RawEv::Pad(pe) => {
                    if let Some(PadEvent::Button { index, pressed, .. }) = self.bind1.translate(pe) {
                        self.note_shoulders(index, pressed);
                        if index == jb::START {
                            if pressed {
                                self.out.want_menu = true;
                            }
                        } else if index == jb::BACK {
                            if pressed {
                                self.back_down_at = self.frame.max(1);
                            } else if self.back_down_at > 0 {
                                if self.frame.saturating_sub(self.back_down_at) < 48 {
                                    self.back_tap();
                                }
                                self.back_down_at = 0;
                            }
                        } else if index == jb::GUIDE && !joiner_holds(sim) {
                            if pressed {
                                self.out.cam_next += 1;
                            }
                        } else {
                            out.buttons.push((index, pressed));
                        }
                    }
                }
                RawEv::Key { code, pressed, echo, .. } => {
                    if pressed && !echo && code == kc::ESCAPE {
                        self.out.want_menu = true;
                        continue;
                    }
                    if pressed && !echo && code == 67 {
                        self.out.cam_next += 1;
                        continue;
                    }
                    if code == kc::TAB {
                        self.tab_down = if pressed && !echo { self.frame.max(1) } else if pressed { self.tab_down } else { 0 };
                        continue;
                    }
                    if pressed && !echo && code == kc::P && self.turns.active() {
                        out.buttons.push((jb::Y, true));
                        out.buttons.push((jb::Y, false));
                        continue;
                    }
                    if self.keys_on() && !echo {
                        self.net_key(sim, code, pressed, cutter, &mut out);
                    }
                }
                _ => {}
            }
        }
        let dev = if self.keys_on() { -1 } else { self.pad_device() };
        if dev >= 0 {
            let (l, r, tr) = self.read_pad(dev);
            out.ls = (l.x as f32, l.y as f32);
            out.rs = (r.x as f32, r.y as f32);
            out.lt = tr[0] as f32;
            out.rt = tr[1] as f32;
            self.look_stick = if crate::headset::wanted(&self.s) { out.rs } else { (0.0, 0.0) };
        } else {
            self.look_stick = (0.0, 0.0);
            let mut v = (0.0f32, 0.0f32);
            let t = self.pad.team_of(sim);
            let arrows = !self.keyboard || sim.offence != t || cutter;
            if self.kp(kc::W) || (arrows && self.kp(gk::UP)) {
                v.1 -= 1.0;
            }
            if self.kp(kc::S) || (arrows && self.kp(gk::DOWN)) {
                v.1 += 1.0;
            }
            if self.kp(kc::A) || (arrows && self.kp(gk::LEFT)) {
                v.0 -= 1.0;
            }
            if self.kp(kc::D) || (arrows && self.kp(gk::RIGHT)) {
                v.0 += 1.0;
            }
            out.ls = v;
            if self.keys_on() {
                let mut r = (0.0f32, 0.0f32);
                if self.kp(kc::I) {
                    r.1 -= 1.0;
                }
                if self.kp(kc::K) {
                    r.1 += 1.0;
                }
                if self.kp(kc::J) {
                    r.0 -= 1.0;
                }
                if self.kp(kc::L) {
                    r.0 += 1.0;
                }
                out.rs = r;
            }
            if self.keys_on() && cutter {
                out.lt = if self.kp(gk::KP_7) { 1.0 } else { 0.0 };
                out.rt = if self.kp(gk::KP_9) { 1.0 } else { 0.0 };
            } else if self.keys_on() && sim.offence == t {
                out.lt = self.keys.lt() as f32;
                out.rt = self.keys.rt() as f32;
                let h = self.keys.apply();
                let now = [h.lb_down, h.rb_down, h.x_down, h.y_down];
                for (i, b) in [jb::LEFT_SHOULDER, jb::RIGHT_SHOULDER, jb::X, jb::Y].into_iter().enumerate() {
                    if now[i] != self.net_mods[i] {
                        self.net_mods[i] = now[i];
                        out.buttons.push((b, now[i]));
                    }
                }
            }
        }
        let dev2 = if self.pad_device() >= 0 { self.pad2_device() } else { -1 };
        if dev2 >= 0 {
            let (l, r, tr) = self.read_pad(dev2);
            let used = !out.buttons2.is_empty() || l.length() > 0.5 || r.length() > 0.5 || tr[0] > 0.5 || tr[1] > 0.5;
            self.pad2_seen = self.pad2_seen || used;
            if self.pad2_seen {
                out.pad2 = Some(NetPad2 { ls: (l.x as f32, l.y as f32), rs: (r.x as f32, r.y as f32), lt: tr[0] as f32, rt: tr[1] as f32 });
            }
        } else {
            self.pad2_seen = false;
        }
        let (r, u) = (self.pad.screen_right, self.pad.screen_up);
        out.right = (r.x as f32, r.z as f32);
        out.up = (u.x as f32, u.z as f32);
        if self.throw_on_press {
            out.buttons = self.net_taps(false, std::mem::take(&mut out.buttons));
            out.buttons2 = self.net_taps(true, std::mem::take(&mut out.buttons2));
        }
        self.pad.release_throws = !self.throw_on_press;
        PRESS_THROWS.store(self.throw_on_press, std::sync::atomic::Ordering::Relaxed);
        self.show_net_pad(sim, &out);
        out.chat = std::mem::take(&mut self.chat_out);
        out
    }

    fn net_taps(&mut self, second: bool, buttons: Vec<(i64, bool)>) -> Vec<(i64, bool)> {
        let simple = self.pad.scheme == "simple";
        let throw_btn = |i: i64| pad::throws(i).is_some() || i == jb::GUIDE || (simple && [jb::A, jb::B, jb::Y].contains(&i));
        let mut v = Vec::with_capacity(buttons.len() + 2);
        for (i, p) in buttons {
            if !throw_btn(i) {
                v.push((i, p));
            } else if p {
                v.push((i, true));
                v.push((i, false));
                if !self.net_tapped.contains(&(second, i)) {
                    self.net_tapped.push((second, i));
                }
            } else if let Some(k) = self.net_tapped.iter().position(|&t| t == (second, i)) {
                self.net_tapped.remove(k);
            } else {
                v.push((i, p));
            }
        }
        v
    }

    fn show_net_pad(&mut self, sim: &Match, out: &NetPadOut) {
        self.pad.lt = out.lt as f64;
        self.pad.rt = out.rt as f64;
        self.pad.team = sim.human_team;
        for &(i, p) in &out.buttons {
            match i {
                jb::LEFT_SHOULDER => self.pad.lb_down = p,
                jb::RIGHT_SHOULDER => self.pad.rb_down = p,
                jb::X => self.pad.x_down = p,
                jb::Y => self.pad.y_down = p,
                jb::A => self.pad.a_down = p,
                _ => {}
            }
        }
    }

    fn net_pick_event(&mut self, sim: &Match, ev: &RawEv, out: &mut NetPadOut) -> bool {
        use crate::pick;
        let tap = |out: &mut NetPadOut, b: i64| {
            out.buttons.push((b, true));
            out.buttons.push((b, false));
        };
        match ev {
            RawEv::Key { code, .. } if *code == kc::ESCAPE => false,
            RawEv::Key { code, pressed: true, echo: false, shift, .. } => {
                let b = match *code {
                    c if c == gk::UP || c == kc::W => Some(jb::DPAD_UP),
                    c if c == gk::DOWN || c == kc::S => Some(jb::DPAD_DOWN),
                    c if c == gk::LEFT || c == kc::A => Some(jb::DPAD_LEFT),
                    c if c == gk::RIGHT || c == kc::D => Some(jb::DPAD_RIGHT),
                    c if c == kc::TAB => Some(if *shift { pick::NET_PICK_PREV } else { pick::NET_PICK_NEXT }),
                    c if c == kc::SPACE || c == kc::ENTER || c == gk::KP_ENTER => Some(jb::A),
                    c if c == kc::BACKSPACE || c == kc::DELETE => Some(jb::B),
                    _ => None,
                };
                if let Some(b) = b {
                    tap(out, b);
                }
                true
            }
            RawEv::Key { .. } => true,
            RawEv::MouseButton { right: false, pressed: true, ground } => {
                let at = self.pick_click.take().and_then(|p| pick::pick_hit(sim, p)).or_else(|| ground.and_then(|g| pick::entry_near(sim, g)));
                if let Some(e) = at {
                    tap(out, pick::entry_code(&e));
                }
                true
            }
            RawEv::MouseButton { .. } | RawEv::MouseMove { .. } => true,
            _ => false,
        }
    }

    fn net_key(&mut self, sim: &Match, k: i64, pressed: bool, cutter: bool, out: &mut NetPadOut) {
        if self.pad.paused {
            return;
        }
        let on_o = sim.offence == self.pad.team_of(sim);
        let special = sim.huddle_open || !sim.call.is_empty() || sim.pull_aiming;
        if (special && (k == gk::KP_ENTER || k == kc::SPACE)) || k == kc::SPACE {
            out.buttons.push((jb::A, pressed));
            return;
        }
        if special {
            if let Some(b) = kt::button_of(k).or_else(|| kt::arrow_button(k)) {
                out.buttons.push((b, pressed));
            }
            return;
        }
        if cutter && !special {
            if pressed && k == kc::U {
                out.buttons.push((jb::A, true));
                out.buttons.push((jb::A, false));
            }
            return;
        }
        if on_o && (k == gk::KP_ENTER || k == kc::N) {
            if pressed {
                out.buttons.push((NET_NEXT_CUT, true));
                out.buttons.push((NET_NEXT_CUT, false));
            }
            return;
        }
        if let Some(b) = kt::arrow_button(k) {
            if on_o && pressed && self.shift_held() {
                self.net_fake(Some(b), out);
                return;
            }
            if on_o {
                let b = if self.pad.scheme == "simple" {
                    match k {
                        gk::DOWN => jb::B,
                        gk::UP => jb::Y,
                        _ => jb::A,
                    }
                } else {
                    b
                };
                out.buttons.push((b, pressed));
            }
            return;
        }
        if !pressed {
            return;
        }
        let k = if k == kc::INSERT { gk::KP_0 } else { k };
        if on_o && k == gk::KP_0 && self.keys.arrow != 0 {
            self.keys.clear();
            return;
        }
        if k == gk::KP_3 || k == gk::KP_PERIOD || (!on_o && kt::button_of(k).is_some()) {
            if let Some(b) = kt::button_of(k) {
                out.buttons.push((b, true));
                out.buttons.push((b, false));
            }
            return;
        }
        if on_o && k == gk::KP_5 && self.keys.arrow == 0 {
            self.net_fake(None, out);
            return;
        }
        if on_o && self.keys.option(k) {
            self.keys_note_left = 2.0;
            self.key_note = self.keys.note.clone();
        }
    }

    fn net_fake(&mut self, dpad: Option<i64>, out: &mut NetPadOut) {
        let simple = self.pad.scheme == "simple";
        let fb = if simple { jb::X } else { jb::A };
        let low = simple && self.keys.x;
        if low {
            out.buttons.push((jb::LEFT_SHOULDER, true));
        }
        out.buttons.push((fb, true));
        if let Some(b) = dpad {
            out.buttons.push((b, true));
            out.buttons.push((b, false));
        }
        out.buttons.push((fb, false));
        if low {
            out.buttons.push((jb::LEFT_SHOULDER, false));
        }
        self.keys.clear();
    }

    fn to_menu(&mut self, ev: RawEv) {
        match ev {
            RawEv::Key { code, pressed: true, echo: false, ctrl, shift, alt } => self.menu_q.push(MenuEv::Key { code, ctrl, shift, alt }),
            RawEv::Pad(pe) => {
                let device = match pe {
                    PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => device,
                };
                if self.calib_up || !self.bind1.capturing.is_empty() || !self.bind2.capturing.is_empty() {
                    self.menu_q.push(MenuEv::Raw(pe));
                    return;
                }
                if let PadEvent::Button { index, pressed: true, device } = pe {
                    self.menu_q.push(MenuEv::PadRaw { dev: device, index });
                }
                self.push_stick(pe);
                let tr = if self.binds_is_second(device) { self.bind2.translate(pe) } else { self.bind1.translate(pe) };
                if let Some(PadEvent::Button { index, pressed: true, device }) = tr {
                    self.menu_q.push(MenuEv::Btn { dev: device, index });
                }
            }
            _ => {}
        }
    }

    fn push_stick(&mut self, pe: PadEvent) {
        if let PadEvent::Motion { device, axis, .. } = pe {
            if axis == ja::LEFT_X || axis == ja::LEFT_Y {
                let d = self.dev_mut(device);
                let (x, y) = (d.raw.axes.get(ja::LEFT_X as usize).copied().unwrap_or(0.0), d.raw.axes.get(ja::LEFT_Y as usize).copied().unwrap_or(0.0));
                self.menu_q.push(MenuEv::Stick { dev: device, x, y });
            }
        }
    }

    fn dialog_divert(&mut self, ev: &RawEv) -> bool {
        match ev {
            RawEv::Key { code, pressed: true, echo: false, ctrl, shift, alt } => {
                let k = *code;
                if [gk::UP, gk::DOWN, gk::LEFT, gk::RIGHT, kc::ENTER, gk::KP_ENTER, kc::SPACE, kc::TAB, 82].contains(&k) {
                    self.menu_q.push(MenuEv::Key { code: k, ctrl: *ctrl, shift: *shift, alt: *alt });
                    return true;
                }
                false
            }
            RawEv::Pad(pe @ PadEvent::Motion { .. }) => {
                self.push_stick(*pe);
                false
            }
            RawEv::Pad(pe @ PadEvent::Button { device, index, pressed: true }) if *index == jb::LEFT_STICK || *index == jb::RIGHT_STICK => {
                self.menu_q.push(MenuEv::PadRaw { dev: *device, index: *index });
                let _ = pe;
                true
            }
            RawEv::Pad(pe @ PadEvent::Button { device, pressed: true, .. }) => {
                let tr = if self.binds_is_second(*device) { self.bind2.translate(*pe) } else { self.bind1.translate(*pe) };
                if let Some(PadEvent::Button { index, device, .. }) = tr {
                    if [jb::DPAD_UP, jb::DPAD_DOWN, jb::DPAD_LEFT, jb::DPAD_RIGHT, jb::A, jb::B, jb::X, jb::Y, jb::LEFT_SHOULDER, jb::RIGHT_SHOULDER].contains(&index) {
                        self.menu_q.push(MenuEv::Btn { dev: device, index });
                        return true;
                    }
                }
                false
            }
            RawEv::MouseButton { .. } => true,
            _ => false,
        }
    }

    pub fn push_text(&mut self, t: &str) {
        if let Some(c) = self.chat.as_mut() {
            for ch in t.chars() {
                if c.chars().count() < 100 {
                    c.push(ch);
                }
            }
            return;
        }
        if self.menu_up {
            self.menu_q.push(MenuEv::Text(t.to_string()));
        }
    }

    fn pad_event(&mut self, sim: &mut Match, pe: PadEvent) {
        let device = match pe {
            PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => device,
        };
        let second = self.binds_is_second(device);
        let tr = if second { self.bind2.translate(pe) } else { self.bind1.translate(pe) };
        let Some(PadEvent::Button { index, pressed, .. }) = tr else { return };
        self.note_shoulders(index, pressed);
        let mut second_pad = false;
        if self.keys_on() && !self.local_two(sim) && !sim.tp_turns() && index != jb::START && index != jb::BACK {
            return;
        }
        if sim.tp_turns() {
            if device != self.seat_device(sim, sim.tp_turn)
                && !(device == self.seat_device(sim, 1 - sim.tp_turn) && index == jb::START)
            {
                return;
            }
        } else if sim.two_players() {
            if device == self.seat_device(sim, 1) {
                second_pad = index != jb::START;
                if index == jb::START {
                    if pressed {
                        self.out.want_guest_menu = true;
                    }
                    return;
                }
            } else if device != self.seat_device(sim, 0) {
                return;
            }
        }
        let mut use2 = second_pad;
        if sim.ttb {
            if device == self.seat_device(sim, 1) && !self.two_pads {
                return;
            }
            use2 = false;
        }
        if !use2 && index == jb::LEFT_STICK && self.look_l3(sim, pressed) {
            return;
        }
        sim.acting = if use2 { self.pad2.team_of(sim) } else { -1 };
        let act = if use2 {
            if pressed { self.pad2.press(sim, index) } else { self.pad2.release(sim, index) }
        } else if pressed {
            self.pad.press(sim, index)
        } else {
            self.pad.release(sim, index)
        };
        sim.acting = -1;
        self.pad_action(sim, &act, use2);
    }

    fn pad_action(&mut self, sim: &mut Match, act: &str, _second: bool) {
        if !act.is_empty() {
            self.last_actions.push(act.to_string());
        }
        match act {
            "replay" => self.out.replay += 1,
            "pause" => self.out.want_menu = self.pad.paused,
            "camera" => self.out.cam_next += 1,
            "recentre" => crate::tracker::request_recentre(),
            "card" => self.back_tap(),
            "again" => self.play_again(sim),
            _ => {}
        }
    }

    pub fn play_again(&mut self, sim: &mut Match) {
        sim.start_pickup(false);
        if self.pick.wanted() {
            self.pick_open(sim);
        }
    }

    fn variety_sync(&mut self, sim: &mut Match) {
        let kb = self.seat_kind(0, sim.two_players() && self.remote2.is_none()).has_keyboard() && std::env::var_os("VU_VARIETY_PAD").is_none();
        let simple1 = self.pad.scheme == "simple" && !kb;
        let simple2 = self.pad2.scheme == "simple";
        let (l1, r1, l2, r2) = (self.pad.lt, self.pad.rt, self.pad2.lt, self.pad2.rt);
        self.pad.variety.sync(sim, DT as f32, kb, simple1, l1, r1);
        self.pad2.variety.sync(sim, DT as f32, false, simple2, l2, r2);
    }

    pub fn shift_held(&self) -> bool {
        self.kp(4194325)
    }

    pub fn keys_arrow_throw(&self) -> Option<&'static str> {
        kt::arrow_button(self.keys.arrow).and_then(pad::throws)
    }

    fn key_note(&mut self, what: &str) {
        if !what.is_empty() {
            self.key_note = what.to_string();
            self.keys_note_left = 2.0;
        }
    }

    fn back_tap(&mut self) {
        self.card_toggle += 1;
    }

    fn note_shoulders(&mut self, index: i64, pressed: bool) {
        if index == jb::LEFT_SHOULDER {
            self.shoulders[0] = pressed;
        } else if index == jb::RIGHT_SHOULDER {
            self.shoulders[1] = pressed;
        }
    }

    pub fn who_held(&self) -> f64 {
        let tab = if self.tab_down > 0 && self.held.contains(&kc::TAB) { self.frame.saturating_sub(self.tab_down) as f64 / 120.0 } else { 0.0 };
        let lbrb = if self.lbrb_since > 0 && self.shoulders[0] && self.shoulders[1] { self.frame.saturating_sub(self.lbrb_since) as f64 / 120.0 } else { 0.0 };
        tab.max(lbrb)
    }

    fn tick_who(&mut self) {
        if self.shoulders[0] && self.shoulders[1] {
            if self.lbrb_since == 0 {
                self.lbrb_since = self.frame.max(1);
            }
        } else {
            self.lbrb_since = 0;
        }
    }

    fn key_event(&mut self, sim: &mut Match, code: i64, pressed: bool, echo: bool, ctrl: bool) {
        if !pressed && code == kc::TAB && self.tab_down > 0 {
            if self.frame.saturating_sub(self.tab_down) < 36 {
                sim.tab_switch();
            }
            self.tab_down = 0;
            return;
        }
        if pressed && !echo && code == 4194335 && !self.menu_up {
            self.out.analysis += 1;
            return;
        }
        if pressed && !echo && code == kc::ESCAPE {
            self.pad.paused = !self.pad.paused;
            self.out.want_menu = self.pad.paused;
            return;
        }
        if pressed && !echo && self.key_call_or_huddle(sim, code) {
            return;
        }
        if self.keyboard && self.keyboard_input(sim, code, pressed, echo) {
            return;
        }
        if pressed && !echo {
            match code {
                kc::TAB => self.tab_down = self.frame.max(1),
                kc::P => {
                    let plays = ["iso", "give_and_go", "deep_shot", "dump_swing"];
                    let _ = plays;
                    let cur = sim.play[0].clone();
                    let list = vu_sim::match_::consts::PLAYS;
                    let i = list.iter().position(|p| *p == cur).map_or(-1, |i| i as i64);
                    sim.call_play(0, list[((i + 1) as usize) % list.len()]);
                }
                kc::F => {
                    let cur = sim.force[0].clone();
                    let mut list: Vec<&str> = vu_sim::match_::consts::FORCES.to_vec();
                    if vu_sim::fixes::force_home_away() {
                        list.extend(["trap", "home", "away"]);
                    }
                    let i = list.iter().position(|p| *p == cur).map_or(-1, |i| i as i64);
                    sim.call_force(0, list[((i + 1) as usize) % list.len()]);
                }
                kc::U if sim.recv_may_() => {
                    if sim.human_recv_go() {
                        self.key_note("go to the disc");
                    }
                }
                kc::T | kc::G if !(sim.practice == "throw" && sim.tp_basket()) && sim.call_stance(if code == kc::T { "front" } else { "prevent" }) => {
                    self.key_note(if code == kc::T { "front" } else { "prevent" });
                }
                kc::Z => {
                    let now = if !sim.defence_call[0].is_empty() { sim.defence_call[0].clone() } else { sim.defence[0].clone() };
                    sim.call_defence(0, if now == "zone" { "person" } else { "zone" });
                }
                x if x == kc::F1 + 0 => {
                    if !ctrl || sim.multi() {
                        return;
                    }
                    sim.human_team = if sim.human_team == 0 { -1 } else { 0 };
                    sim.human_team2 = -1;
                    sim.switch_human();
                }
                49..=57 => {
                    const KINDS: [&str; 8] = ["backhand", "forehand", "hammer", "blade", "scoober", "push", "cloud", "lefty_forehand"];
                    if code < 57 {
                        self.kind = KINDS[(code - 49) as usize].into();
                    } else if tb::udbh_on() {
                        self.kind = vu_sim::throw_solver::UDBH.into();
                    }
                }
                72 => {
                    self.high = !self.high;
                    if self.keyboard {
                        self.key_note(if self.high { "H: shoulder-high release ON (1 or 2 throws it; H again: off)" } else { "H: shoulder-high release off" });
                    }
                }
                kc::I => self.inner_card = !self.inner_card,
                kc::L => self.out.light_next += 1,
                x if x == 67 => self.out.cam_next += 1,
                82 => self.out.replay += 1,
                _ => {}
            }
        }
    }

    fn key_call_or_huddle(&mut self, sim: &mut Match, key: i64) -> bool {
        if key == kc::G && sim.practice == "throw" && sim.tp_basket() {
            sim.preview_again();
            return true;
        }
        if key == kc::MINUS {
            sim.cycle_speed();
            self.s.speed = sim.game_speed;
            self.save_settings();
            return true;
        }
        if sim.pickup && sim.spirit_open && (key == kc::ENTER || key == gk::KP_ENTER || key == kc::SPACE) {
            self.play_again(sim);
            return true;
        }
        if sim.pull_aiming && sim.is_human(sim.pulling_team()) && !sim.huddle_open {
            match key {
                gk::LEFT | gk::UP => {
                    sim.pull_choose(-1, "");
                    return true;
                }
                gk::RIGHT | gk::DOWN => {
                    sim.pull_choose(1, "");
                    return true;
                }
                kc::ENTER | gk::KP_ENTER | kc::SPACE => {
                    sim.user_pull(GV3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY));
                    return true;
                }
                _ => {}
            }
        }
        if sim.huddle_open {
            match key {
                kc::ENTER | gk::KP_ENTER | kc::SPACE => {
                    sim.huddle_ready();
                    return true;
                }
                kc::BRACKETLEFT | kc::BRACKETRIGHT => {
                    sim.huddle_line(if key == kc::BRACKETRIGHT { 1 } else { -1 });
                    return true;
                }
                _ => {}
            }
        }
        if !sim.call.is_empty() {
            if sim.human_answers() && (key == kc::Y || key == kc::N) {
                sim.answer_call(key == kc::Y);
                return true;
            }
            if key == kc::BACKSPACE {
                sim.retract_call();
                return true;
            }
        }
        if key == kc::V {
            sim.human_call();
            return true;
        }
        false
    }

    pub fn save_settings(&mut self) {
        self.s.keys_advanced = self.keys_advanced;
        self.s.show_path = self.pad.show_path;
        if self.persist {
            if let Err(e) = settings::save(&self.s, &self.cfg.settings_path) {
                eprintln!("vu_view: settings not saved: {e}");
            }
        }
    }

    fn keyboard_input(&mut self, sim: &mut Match, k: i64, pressed: bool, echo: bool) -> bool {
        if self.pad.paused {
            return false;
        }
        let on_o = sim.offence == self.pad.team_of(sim);
        if echo {
            return false;
        }
        if pressed && k == gk::KP_PERIOD && self.keyboard && self.head_mode_on(sim) && on_o {
            self.toggle_head_stick(sim, true);
            return true;
        }
        if sim.huddle_open || !sim.call.is_empty() || (sim.pickup && sim.spirit_open) || sim.pull_aiming {
            let pb = kt::button_of(k).or_else(|| kt::arrow_button(k)).unwrap_or(-1);
            if pb < 0 || (kt::is_arrow(k) && sim.pull_aiming) {
                return false;
            }
            let act = if pressed { self.pad.press(sim, pb) } else { self.pad.release(sim, pb) };
            self.pad_action(sim, &act, false);
            return true;
        }
        if kt::is_arrow(k) {
            return self.key_arrow(sim, k, pressed, on_o);
        }
        if on_o && cutter_swallows(k) && self.keys_cutter(sim) {
            if pressed && (k == gk::KP_7 || k == gk::KP_9) && sim.recv_may_() {
                self.key_receiver(sim, k);
            }
            return true;
        }
        if pressed && on_o && !self.keys_advanced && (k == gk::KP_7 || k == gk::KP_9) && sim.recv_may_() {
            self.key_receiver(sim, k);
            return true;
        }
        if on_o && !self.keys_advanced && simple_key(k).is_some() {
            return self.key_simple(sim, k, pressed, on_o);
        }
        if pressed && on_o && (49..=57).contains(&k) {
            return self.key_number_throw(sim, k);
        }
        if !pressed {
            return false;
        }
        if on_o && k == kc::KP_DIVIDE {
            self.keys_advanced = !self.keys_advanced;
            self.keys.clear();
            self.apply_keys();
            self.key_note(if self.keys_advanced {
                "keys: ADVANCED, every throw (/ again: the six)"
            } else {
                "keys: the six throws (/ again: advanced)"
            });
            self.save_settings();
            return true;
        }
        if k == kc::SPACE {
            self.tight = !self.tight;
            self.key_note(if self.tight { "tight view, 25%: ON (Space again: off)" } else { "tight view, 25%: off" });
            return true;
        }
        let next_cut = k == gk::KP_ENTER || k == kc::N || (k == kc::ENTER && !self.chat_ok);
        if next_cut && on_o && self.pad.aiming {
            let n = self.pad.cycle_cut(sim);
            self.key_note(&n);
            self.mouse_drift = 0.0;
            return true;
        }
        let k = if k == kc::INSERT { gk::KP_0 } else { k };
        let numpad = [gk::KP_ADD, gk::KP_SUBTRACT, gk::KP_PERIOD, kc::KP_DIVIDE, kc::KP_MULTIPLY].contains(&k)
            || (gk::KP_0..=gk::KP_9).contains(&k);
        if !numpad {
            return false;
        }
        if on_o && k == gk::KP_0 && self.keys.arrow != 0 {
            self.keys.arrow = 0;
            self.keys.clear();
            self.apply_keys();
            self.pad.path_throw.clear();
            self.pad.ttb_held.clear();
            sim.clear_preview();
            self.key_note("throw called off: letting the arrow go does nothing");
            return true;
        }
        if on_o && (k == gk::KP_7 || k == gk::KP_9) && sim.recv_may_() {
            self.key_receiver(sim, k);
            return true;
        }
        if on_o {
            if self.pad.calls_open && [gk::KP_8, gk::KP_3, gk::KP_5, gk::KP_2].contains(&k) {
                let act = self.pad.press(sim, kt::button_of(k).unwrap());
                self.pad_action(sim, &act, false);
                return true;
            }
            if k == gk::KP_PERIOD || k == gk::KP_3 {
                let act = self.pad.press(sim, kt::button_of(k).unwrap());
                self.pad_action(sim, &act, false);
                return true;
            }
            if k == gk::KP_5 && self.keys.arrow == 0 {
                let low = self.keys.x;
                if self.pad.aiming && self.pad.send_fake(sim, None, low) {
                    self.key_note(if low { "low pivot fake" } else { "pivot fake" });
                } else if self.pad.variety.refused {
                    self.key_note(crate::variety::SAY_USED);
                }
                return true;
            }
            if self.keys.option(k) {
                self.keys_note_left = 2.0;
                self.key_note = self.keys.note.clone();
                self.apply_keys();
                self.key_path(sim);
            }
            return true;
        }
        self.key_defence(sim, k);
        true
    }

    fn key_receiver(&mut self, sim: &mut Match, k: i64) {
        if k == gk::KP_7 {
            let st = sim.ctl_().map_or(GV3::ZERO, |h| sim.pl[h].steer);
            if sim.human_dive(GV3::ZERO, true) || sim.human_dive(st, false) {
                self.key_note("dive");
            }
        } else if sim.human_jump() {
            self.key_note("jump");
        }
    }

    fn key_defence(&mut self, sim: &mut Match, k: i64) {
        let t = self.pad.team_of(sim);
        if t < 0 || sim.offence == t {
            return;
        }
        match k {
            gk::KP_7 => {
                if let Some(h) = sim.human {
                    let st = sim.pl[h].steer;
                    if sim.human_dive(GV3::ZERO, true) || sim.human_dive(st, false) {
                        self.key_note("layout");
                    }
                }
            }
            gk::KP_9 => {
                if sim.human_jump() {
                    self.key_note("jump");
                }
            }
            gk::KP_8 | gk::KP_2 | gk::KP_3 => {
                if sim.holder.is_none() {
                    return;
                }
                let mk = sim.marker_();
                if sim.human != mk {
                    sim.back_on_mark();
                }
                let pose = match k {
                    gk::KP_8 => "tight",
                    gk::KP_2 => "strike",
                    _ => "deny_high",
                };
                let r = sim.set_mark_pose(t, pose);
                self.key_note(&format!("stance: {r}"));
            }
            gk::KP_4 | gk::KP_6 | kc::KP_DIVIDE | gk::KP_ADD => {
                let f = match k {
                    gk::KP_4 => "backhand",
                    gk::KP_6 => "forehand",
                    kc::KP_DIVIDE => "straight",
                    _ => "trap",
                };
                sim.call_force(t, f);
                self.key_note(&format!("force {f}"));
            }
            kc::KP_MULTIPLY | gk::KP_SUBTRACT => {
                sim.call_defence_now(t, if k == kc::KP_MULTIPLY { "zone" } else { "person" });
                self.key_note(if k == kc::KP_MULTIPLY { "zone" } else { "man" });
            }
            gk::KP_0 => {
                sim.call_up(t);
                self.key_note("Up!");
            }
            gk::KP_1 => {
                sim.call_switch(t);
                self.key_note("Switch!");
            }
            gk::KP_5 => {
                if let Some(at) = self.mouse_ground {
                    let mut who: Option<usize> = None;
                    for &q in &sim.teams[t as usize] {
                        if !sim.pl[q].benched && who.is_none_or(|w| sim.pl[q].pos.distance_to(at) < sim.pl[w].pos.distance_to(at)) {
                            who = Some(q);
                        }
                    }
                    if let Some(w) = who {
                        sim.switch_to(Some(w));
                        self.pad.def_pick = None;
                        self.key_note(&format!("you: #{}", sim.pl[w].number));
                    }
                }
            }
            gk::KP_PERIOD => {
                if sim.back_on_mark() {
                    self.key_note("back on the mark");
                }
            }
            _ => {}
        }
    }

    fn key_path(&mut self, sim: &mut Match) {
        if self.keys.arrow == 0 || sim.ttb || !self.pad.aiming {
            return;
        }
        let w = if self.pad.show_path && !self.keys.fake { self.keys.what() } else { String::new() };
        self.pad.path_throw = w.clone();
        if w.is_empty() || !self.pad.do_throw(sim, &w, true) {
            sim.clear_preview();
        }
        let _ = pad::PATH_EVERY;
    }

    fn key_simple(&mut self, sim: &mut Match, k: i64, pressed: bool, on_o: bool) -> bool {
        let (arrow, opt) = simple_key(k).unwrap();
        if pressed {
            if self.keys.arrow != 0 {
                return true;
            }
            self.keys.clear();
            if opt == "low" {
                self.keys.x = true;
            } else {
                self.keys.rb = true;
                self.keys.lt_level = SIMPLE_HOOK;
                self.keys.last_trigger = "lt".into();
            }
            let r = self.key_arrow(sim, arrow, true, on_o);
            if !self.keys_release() {
                self.keys.clear();
                self.apply_keys();
            }
            return r;
        }
        if self.keys.arrow != arrow {
            return true;
        }
        let r = self.key_arrow(sim, arrow, false, on_o);
        self.keys.clear();
        self.apply_keys();
        r
    }

    fn key_arrow(&mut self, sim: &mut Match, k: i64, pressed: bool, on_o: bool) -> bool {
        let b = kt::arrow_button(k).unwrap();
        if !on_o {
            return true;
        }
        if !self.pad.aiming {
            return true;
        }
        if pressed && (!sim.ttb || sim.ttb_fakes_on()) && self.shift_held() {
            self.keys.fake = true;
            self.key_throw(sim, b, "");
            return true;
        }
        if pressed {
            self.keys.arrow = k;
            self.apply_keys();
            let w = self.keys.what();
            if sim.ttb {
                self.pad.ttb_held = if w == "cloud" { "floater".into() } else { w };
                self.pad.ttb_credit(sim);
            } else if self.keys_release() {
                self.key_path(sim);
            } else {
                self.keys.arrow = 0;
                self.apply_keys();
                self.key_throw(sim, b, &w);
            }
            return true;
        }
        if self.keys.arrow != k {
            return true;
        }
        let what = self.keys.what();
        self.keys.arrow = 0;
        self.apply_keys();
        if sim.ttb {
            self.pad.ttb_held.clear();
            return true;
        }
        self.key_throw(sim, b, &what);
        true
    }

    fn key_throw(&mut self, sim: &mut Match, b: i64, what: &str) {
        self.pad.path_throw.clear();
        let (ok, act);
        if self.keys.fake {
            let low = self.keys.x;
            ok = self.pad.send_fake(sim, pad::throws(b), low);
            act = "fake";
        } else {
            ok = self.pad.do_throw(sim, what, false);
            act = "throw";
        }
        if ok {
            self.keys.clear();
            self.apply_keys();
            self.pad_action(sim, act, false);
        } else {
            sim.clear_preview();
            if self.pad.variety.refused {
                self.key_note(crate::variety::SAY_USED);
            } else {
                self.key_note(if !self.pad.aim_set { "no target: the mouse, or Enter for the next cut" } else { "not thrown" });
            }
            if self.keys.fake && self.shift_held() {
                self.keys.fake = false;
            }
        }
    }

    fn key_number_throw(&mut self, sim: &mut Match, code: i64) -> bool {
        const KINDS: [&str; 8] = ["backhand", "forehand", "hammer", "blade", "scoober", "push", "cloud", "lefty_forehand"];
        let kind = if code < 57 {
            KINDS[(code - 49) as usize].to_string()
        } else if tb::udbh_on() {
            vu_sim::throw_solver::UDBH.to_string()
        } else {
            return true;
        };
        self.kind = kind.clone();
        if !self.pad.aiming {
            return true;
        }
        if !self.pad.aim_set {
            self.key_note("no target: the mouse, or Enter for the next cut");
            return true;
        }
        let shift = self.shift_held();
        let bf = kind == "backhand" || kind == "forehand";
        let ck = tb::classify_keys(&kind, self.high, shift);
        let (row, s) = (ck.at(0).s().to_string(), ck.at(1).f());
        if sim.ttb {
            sim.ttb_tries += 1;
            sim.ttb_credit(&row, s);
            self.ttb_keys = Some((row.clone(), s));
        }
        let k = if self.high && bf { format!("high_{kind}") } else { kind.clone() };
        let o = if k == vu_sim::throw_solver::UDBH {
            vu_sim::dict! {"roll" => 1.0}
        } else {
            vu_sim::dict! {"io" => shift && bf, "huck" => false, "touch" => false}
        };
        if let Some(sn) = self.pad.snapped {
            o.set("to", vu_sim::var::Var::P(sn));
        }
        let at = self.pad.aim;
        let row = (!row.is_empty()).then_some(row);
        if self.pad.send_throw_as(sim, at, &k, o, row.as_deref()) {
            self.pad_action(sim, "throw", false);
            let what = row.as_deref().map(|r| tb::row(r).get("name", "").s().to_string()).unwrap_or_default();
            self.key_note(&what);
        } else if self.pad.variety.refused {
            self.key_note(crate::variety::SAY_USED);
        } else {
            self.key_note("not thrown");
        }
        true
    }

    fn mouse_move(&mut self, sim: &mut Match, ground: Option<GV3>, rel: f64) {
        self.mouse_ground = ground;
        if !self.keyboard || self.pad.paused {
            return;
        }
        if sim.pull_aiming {
            return;
        }
        let on_o = sim.offence == self.pad.team_of(sim);
        if on_o && self.pad.aiming {
            if self.pad.snapped.is_some() || self.pad.snapped_spot {
                self.mouse_drift += rel;
                if self.mouse_drift < MOUSE_LET_GO {
                    return;
                }
            }
            if let Some(g) = ground {
                self.pad.set_aim(g);
            }
        }
    }

    fn mouse_button(&mut self, sim: &mut Match, right: bool, pressed: bool, ground: Option<GV3>) {
        self.mouse_ground = ground;
        if !pressed || self.pad.paused {
            return;
        }
        if !self.keyboard {
            if !right {
                self.click(sim, ground);
            }
            return;
        }
        let on_o = sim.offence == self.pad.team_of(sim);
        if right {
            if on_o && self.pad.aiming && !sim.pull_aiming {
                if let Some(at) = ground {
                    let n = self.pad.snap_at(sim, at);
                    self.key_note(&n);
                    self.mouse_drift = 0.0;
                }
            }
            return;
        }
        if sim.pull_aiming {
            self.click(sim, ground);
            return;
        }
        if on_o && self.pad.aiming {
            if let Some(g) = ground {
                self.pad.set_aim(g);
            }
        }
    }

    fn click(&mut self, sim: &mut Match, ground: Option<GV3>) {
        if sim.pull_aiming {
            sim.user_pull(ground.unwrap_or(GV3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY)));
            return;
        }
        let Some(spot) = ground else { return };
        let huck = self.kp(kc::SPACE);
        let io = self.kp(4194325);
        let bf = self.kind == "backhand" || self.kind == "forehand";
        if sim.ttb {
            let ck = tb::classify_keys(&self.kind, self.high, io);
            let (id, s) = (ck.at(0).s().to_string(), ck.at(1).f());
            sim.ttb_tries += 1;
            sim.ttb_credit(&id, s);
            self.ttb_keys = Some((id, s));
        }
        let k = if self.high && bf { format!("high_{}", self.kind) } else { self.kind.clone() };
        let ok = if k == vu_sim::throw_solver::UDBH {
            self.pad.send_throw(sim, spot, &k, vu_sim::dict! {"roll" => 1.0})
        } else {
            self.pad.send_throw(sim, spot, &k, vu_sim::dict! {"io" => io, "huck" => huck, "touch" => false})
        };
        if ok {
            self.click_spot = Some(spot);
            self.click_flew = false;
        }
    }

    pub fn out(&self) -> &InputOut {
        &self.out
    }

    pub fn _tb(&self) -> bool {
        tb::udbh_on()
    }
}

fn cutter_swallows(k: i64) -> bool {
    (gk::KP_0..=gk::KP_9).contains(&k)
        || [gk::KP_ADD, gk::KP_SUBTRACT, gk::KP_PERIOD, gk::KP_ENTER, kc::KP_DIVIDE, kc::KP_MULTIPLY, kc::INSERT, 72].contains(&k)
        || (49..=57).contains(&k)
}

fn joiner_holds(m: &Match) -> bool {
    m.phase == Phase::HOLD && m.holder.is_some_and(|p| m.pl[p].team == m.human_team)
}

pub fn restore_own_settings(m: &mut Match, s: &Settings) {
    m.game_speed = s.speed;
    m.game_speed_d = s.speed_d;
    m.wind_mode = s.wind.clone();
    m.wind_max = s.wind_max;
    own_rules(m, s);
    m.realism = s.realism;
    m.apply_wind_setting();
}

pub fn own_rules(m: &mut Match, s: &Settings) {
    m.wind_dir = vu_sim::field::parse_bearing(&s.wind_dir);
    m.no_hammers = [s.no_hammers_game, s.no_hammers_pickup];
}

pub fn setup_match(m: &mut Match) {
    let c = config();
    let s = &c.settings;
    m.game_speed = s.speed;
    m.game_speed_d = s.speed_d;
    m.wind_mode = s.wind.clone();
    m.wind_max = s.wind_max;
    own_rules(m, s);
    m.pr_wind_kind = s.pr_wind.clone();
    m.realism = s.realism;
    m.own_slot = s.own_slot;
    m.own_line = s.own_line.clone();
    m.cs_time = s.cs_time;
    m.thrower_ctrl = s.thrower_ctrl;
    m.one_player = crate::headset::wanted(s);
    m.pull_self = s.pull_self;
    m.def_by_stick = true;
    m.auto_def = [s.auto_def, s.auto_def2];
    tb::set_udbh_on(s.udbh);
    m.own_want = true;
    m.pr_wind = true;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = std::env::var("VU_DEF_MODEL").map_or(true, |v| v != "0");
    m.cont_cuts = true;
    m.pk_mix = true;
    m.set_qualities(true);
    m.set_real_pace(std::env::var("VU_PACE").map_or(true, |v| v != "0"));
    m.realism_1217 = std::env::var("VU_REALISM").map_or(true, |v| v != "0");
    m.zonebeat = m.realism_1217 && std::env::var("VU_ZONEBEAT").map_or(true, |v| v != "0");
    m.ez_rules = std::env::var("VU_ENDZONE").map_or(true, |v| v != "0");
    m.zonec = m.zonebeat && std::env::var("VU_ZONEC").map_or(true, |v| v != "0");
    let autoplay = c.args.autoplay;
    if autoplay || c.shot {
        m.game_speed = 1.0;
        m.game_speed_d = 1.0;
        m.realism = 0.0;
    } else {
        m.apply_wind_setting();
    }
    if c.args.pull && m.human_team >= 0 {
        m.start_point(m.human_team);
    }
    m.huddles = (!autoplay && (!c.shot || c.script.is_some()) && c.args.practice.is_empty()) || c.args.huddle;
    m.huddle_open = m.huddles && m.phase == Phase::LINE_UP;
    if let Some((a, b)) = c.args.score {
        m.score = vec![a, b];
    }
    if c.args.pickup {
        m.start_pickup(false);
        if m.human_team >= 0 && !c.shot {
            m.apply_wind_setting();
        }
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        let c = config();
        app.insert_resource(Human::new(c))
            .insert_resource(InputOut { cam_fixed: c.settings.cam_fixed, cam_arg: c.args.cam.clone(), ..Default::default() })
            .add_systems(First, collect_input)
            .add_systems(FixedPreUpdate, drive_human.run_if(crate::netplay::not_joiner))
            .add_systems(PostUpdate, (camera_axes, publish_out, apply_time_scale));
    }
}

pub fn steer_targets(h: &mut Human, m: &Match, cam: &mut crate::camera::CameraRig) {
    let pad_for = |t: i64| if m.two_players() && h.pad.team_of(m) != t { &h.pad2 } else { &h.pad };
    for t in 0..2usize {
        let g = pad_for(t as i64);
        cam.aims[t] = g.aiming.then(|| crate::sim::gd(g.aim));
    }
    let op = pad_for(if m.pull_aiming { m.pulling_team() } else { m.offence });
    let spot = if m.pull_aiming && m.pull_self && m.pull_spot.x.is_finite() {
        Some(crate::sim::gd(m.pull_spot))
    } else if op.aiming && op.aim_set {
        Some(crate::sim::gd(op.aim))
    } else {
        None
    };
    if h.click_spot.is_some() {
        if m.phase == Phase::FLIGHT {
            h.click_flew = true;
        } else if h.click_flew {
            h.click_spot = None;
        }
    }
    let spot = spot.or(h.click_spot.map(crate::sim::gd));
    if let Some(s) = spot {
        cam.target_spot = Some(Vec3::new(s.x, 0.08, s.z));
    } else if m.phase != vu_sim::match_::Phase::FLIGHT {
        cam.target_spot = None;
    }
}

pub fn not_held(h: Option<Res<Human>>) -> bool {
    h.is_none_or(|h| !h.hold)
}

impl Human {
    pub fn turn_src(&self) -> Option<&str> {
        if self.turns.remote {
            return None;
        }
        self.turns.current_src()
    }

    pub fn turn_roster(&self) -> Vec<(String, String, String)> {
        let mut v: Vec<(String, String, String)> = vec![];
        for x in self.pick.humans.iter().filter(|x| x.lead == x.src && crate::pick::net_seat_of(x.src).is_none()) {
            let colour = if x.colour.is_empty() { self.plan_colour_of_src(x.src).unwrap_or_default() } else { x.colour.clone() };
            v.push((x.src.to_string(), x.name.clone(), colour));
        }
        if v.is_empty() {
            let (name, colour) = self.solo_here().map(|(n, c)| (n.to_string(), c.to_string())).unwrap_or_default();
            let name = if !name.trim().is_empty() {
                name
            } else if !self.turn_host_name.trim().is_empty() {
                self.turn_host_name.clone()
            } else {
                "Player 1".to_string()
            };
            v.push(("local".to_string(), name, colour));
        }
        for (place, name, colour) in &self.turn_net {
            v.push((crate::pick::net_src(*place).to_string(), name.clone(), colour.clone()));
        }
        v
    }

    fn turns_tick(&mut self, sim: &mut Match) -> bool {
        if !crate::netplay::not_joiner() || self.turns.remote {
            return false;
        }
        if !crate::turns::one_player_practice(sim) {
            if self.turns.active() || !self.turns.practice.is_empty() {
                self.turns.clear();
            }
            self.turn_pad = None;
            return false;
        }
        let roster = self.turn_roster();
        let was = self.turns.current_src().map(str::to_string);
        let pr = sim.practice.clone();
        self.turns.sync(&pr, &roster);
        if !self.turns.active() {
            self.turn_pad = None;
            return false;
        }
        if sim.multi() {
            sim.seats = vu_sim::var::Arr::new();
            sim.refresh_seats();
            sim.switch_human();
            for x in self.pick.humans.iter_mut() {
                x.seat = -1;
            }
        }
        self.turns.observe(sim.pr_score.at("hits").i(), sim.pr_score.at("misses").i());
        if self.turns.current_src().map(str::to_string) != was {
            self.turn_changed(sim);
        }
        self.turns.tick(DT);
        self.turns.holding()
    }

    fn turn_changed(&mut self, sim: &mut Match) {
        self.pad.clear_held();
        if !self.turn_src().is_some_and(|s| s.starts_with("net")) {
            self.turn_pad = None;
        }
        if let Some(c) = self.turns.current() {
            sim.say(&format!("{}'s turn", c.name));
        }
    }

    fn turn_pass(&mut self, sim: &mut Match, src: &str) {
        if self.turns.holding() && self.turns.pass(src) {
            self.turn_changed(sim);
        }
    }

    fn dev_src(&self, dev: i64) -> &'static str {
        if dev >= 0 && dev == self.pad_device() {
            "pad1"
        } else if dev >= 0 && dev == self.pad2_device() {
            "pad2"
        } else {
            ""
        }
    }

    fn turns_event(&mut self, sim: &mut Match, ev: &RawEv) -> bool {
        let Some(cur) = self.turn_src().map(str::to_string) else { return false };
        let local = cur == "local";
        match ev {
            RawEv::Key { code, pressed, echo, .. } => {
                if *code == kc::ESCAPE {
                    return false;
                }
                let mine = local || cur == "keys";
                if mine && *pressed && !*echo && *code == kc::P && self.turns.holding() {
                    self.turn_pass(sim, &cur);
                    return true;
                }
                !mine
            }
            RawEv::MouseMove { .. } | RawEv::MouseButton { .. } => !(local || cur == "keys"),
            RawEv::Pad(pe) => {
                let device = match pe {
                    PadEvent::Button { device, .. } | PadEvent::Motion { device, .. } => *device,
                };
                let mine = local || self.dev_src(device) == cur;
                let tr = if self.binds_is_second(device) { self.bind2.translate(*pe) } else { self.bind1.translate(*pe) };
                if let Some(PadEvent::Button { index, pressed, .. }) = tr {
                    if index == jb::START {
                        return false;
                    }
                    if mine && pressed && index == jb::Y && self.turns.holding() {
                        self.turn_pass(sim, &cur);
                        return true;
                    }
                }
                !mine
            }
        }
    }

    fn turn_button(&mut self, sim: &mut Match, index: i64, pressed: bool) {
        let Some(place) = self.turn_pad.as_ref().map(|(p, _)| *p) else { return };
        if index == jb::START || index == jb::BACK || index == jb::GUIDE {
            return;
        }
        if pressed && index == jb::Y && self.turns.holding() {
            self.turn_pass(sim, crate::pick::net_src(place));
            return;
        }
        let act = if pressed { self.pad.press(sim, index) } else { self.pad.release(sim, index) };
        if act != "camera" && act != "card" && act != "again" && act != "pause" && act != "menu" {
            self.pad_action(sim, &act, false);
        }
    }
}

pub fn drive_human(
    mut sim: NonSendMut<crate::sim::Sim>,
    mut h: ResMut<Human>,
    mut ui: Option<NonSendMut<crate::ui::Ui>>,
    mut cam: ResMut<crate::camera::CameraRig>,
    mut exit: MessageWriter<AppExit>,
    tracker: Option<Res<crate::tracker::TrackerReader>>,
) {
    h.head_mode = crate::camera::CAMERAS[cam.mode] == "turn" && tracker.as_ref().is_none_or(|t| !t.tracking());
    cam.head_stick = h.head_stick;
    h.head_turn = 0.0;
    h.drive(&mut sim.m);
    if h.head_mode {
        cam.stick_turn(h.head_turn, DT as f32);
    }
    steer_targets(&mut *h, &sim.m, &mut *cam);
    if std::env::var("VU_UI_LOG").is_ok() && h.frame % 60 == 0 && h.head_mode {
        eprintln!("[head] f={} yaw={:.3} turn={:.2} head_stick={} offence={} phase={:?}", h.frame, cam.head_yaw, h.head_turn, h.head_stick, sim.m.offence, sim.m.phase);
    }
    if let Some(ui) = ui.as_mut() {
        let mut c = crate::ui::Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.pump(&mut c);
        if ui.quit {
            exit.write(AppExit::Success);
        }
    }
    if h.quit {
        exit.write(AppExit::Success);
    }
}

fn publish_out(h: Res<Human>, mut out: ResMut<InputOut>) {
    *out = h.out.clone();
}

fn apply_time_scale(h: Res<Human>, mut time: ResMut<Time<Virtual>>) {
    if !time.is_paused() {
        time.set_relative_speed(h.time_scale.clamp(0.05, 1.0) as f32);
    }
}

fn camera_axes(cam: Query<&Transform, With<crate::MainCam>>, mut h: ResMut<Human>) {
    let Ok(t) = cam.single() else { return };
    let r = t.rotation * Vec3::X;
    let f = t.rotation * Vec3::NEG_Z;
    let cr = Vec3::new(r.x, 0.0, r.z);
    let cu = Vec3::new(f.x, 0.0, f.z);
    if cr.length() > 0.01 && cu.length() > 0.01 {
        let (cr, cu) = (cr.normalize(), cu.normalize());
        h.pad.screen_right = GV3::f32(cr.x, 0.0, cr.z);
        h.pad.screen_up = GV3::f32(cu.x, 0.0, cu.z);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_input(
    mut h: ResMut<Human>,
    mut keys: MessageReader<KeyboardInput>,
    mut conn: MessageReader<GamepadConnectionEvent>,
    mut pads: MessageReader<GamepadEvent>,
    mut mbtn: MessageReader<MouseButtonInput>,
    mut moved: MessageReader<CursorMoved>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut cursor: Local<Option<Vec2>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform), With<crate::MainCam>>,
    mut ids: Local<HashMap<Entity, i64>>,
    mut trig_norm: Local<HashMap<(i64, bool), TriggerNorm>>,
    mut mods: Local<HashSet<(KeyCode, i64)>>,
    mut started: Local<bool>,
) {
    let no_pads = std::env::var_os("VU_NO_PADS").is_some();
    let mut plugged = !*started;
    *started = true;
    for e in conn.read() {
        plugged = true;
        match &e.connection {
            GamepadConnection::Connected { .. } if no_pads => {}
            GamepadConnection::Connected { name, .. } => {
                let mut id = 0;
                while ids.values().any(|v| *v == id) {
                    id += 1;
                }
                ids.insert(e.gamepad, id);
                let d = h.dev_mut(id);
                d.name = name.clone();
                d.entity = Some(e.gamepad);
                eprintln!("vu_view: pad {id} connected: {name}");
            }
            GamepadConnection::Disconnected => {
                if let Some(id) = ids.remove(&e.gamepad) {
                    h.devices.retain(|d| d.id != id);
                }
            }
        }
    }
    if plugged {
        h.follow_devices();
    }
    for e in keys.read() {
        if let Some(code) = godot_key(e.key_code) {
            let pressed = e.state == ButtonState::Pressed;
            if [4194325, 4194326, 4194328].contains(&code) {
                if pressed {
                    mods.insert((e.key_code, code));
                } else {
                    mods.remove(&(e.key_code, code));
                }
            }
            let down = |c: i64| mods.iter().any(|(_, k)| *k == c);
            let (ctrl, shift, alt) = (down(4194326), down(4194325), down(4194328));
            h.push_key(code, pressed, e.repeat, ctrl, shift, alt);
        }
        if e.state == ButtonState::Pressed {
            if let Some(t) = &e.text {
                if !t.chars().any(|ch| ch.is_control()) {
                    h.push_text(t);
                }
            }
        }
    }
    for e in pads.read() {
        match e {
            GamepadEvent::Button(b) => {
                let Some(&id) = ids.get(&b.entity) else { continue };
                use bevy::input::gamepad::GamepadButton as B;
                let idx = match b.button {
                    B::South => Some(jb::A),
                    B::East => Some(jb::B),
                    B::West => Some(jb::X),
                    B::North => Some(jb::Y),
                    B::Select => Some(jb::BACK),
                    B::Mode => Some(jb::GUIDE),
                    B::Start => Some(jb::START),
                    B::LeftThumb => Some(jb::LEFT_STICK),
                    B::RightThumb => Some(jb::RIGHT_STICK),
                    B::LeftTrigger => Some(jb::LEFT_SHOULDER),
                    B::RightTrigger => Some(jb::RIGHT_SHOULDER),
                    B::DPadUp => Some(jb::DPAD_UP),
                    B::DPadDown => Some(jb::DPAD_DOWN),
                    B::DPadLeft => Some(jb::DPAD_LEFT),
                    B::DPadRight => Some(jb::DPAD_RIGHT),
                    _ => None,
                };
                if let Some(i) = idx {
                    let pressed = b.state == ButtonState::Pressed;
                    if h.dev(id).is_some_and(|d| d.raw.button(i) != pressed) {
                        h.push_pad_button(id, i, pressed);
                    }
                } else if matches!(b.button, B::LeftTrigger2 | B::RightTrigger2) {
                    let axis = if b.button == B::LeftTrigger2 { ja::TRIGGER_LEFT } else { ja::TRIGGER_RIGHT };
                    let right = b.button == B::RightTrigger2;
                    if let Some(v) = trig_norm.entry((id, right)).or_default().button(b.value as f64) {
                        h.push_pad_axis(id, axis, v);
                    }
                }
            }
            GamepadEvent::Axis(a) => {
                let Some(&id) = ids.get(&a.entity) else { continue };
                use bevy::input::gamepad::GamepadAxis as A;
                match a.axis {
                    A::LeftStickX => h.push_pad_axis(id, ja::LEFT_X, a.value as f64),
                    A::LeftStickY => h.push_pad_axis(id, ja::LEFT_Y, -(a.value as f64)),
                    A::RightStickX => h.push_pad_axis(id, ja::RIGHT_X, a.value as f64),
                    A::RightStickY => h.push_pad_axis(id, ja::RIGHT_Y, -(a.value as f64)),
                    A::LeftZ | A::RightZ => {
                        let right = a.axis == A::RightZ;
                        if let Some(v) = trig_norm.entry((id, right)).or_default().axis(a.value as f64) {
                            h.push_pad_axis(id, if right { ja::TRIGGER_RIGHT } else { ja::TRIGGER_LEFT }, v);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let ground_of = |pos: Vec2| -> Option<GV3> {
        let (cam, gt) = cams.single().ok()?;
        let ray = cam.viewport_to_world(gt, pos).ok()?;
        let t = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
        let p = ray.get_point(t);
        Some(GV3::f32(p.x, 0.0, p.z))
    };
    let scale = windows.single().map_or(1.0, |w| crate::canvas::ui_scale(Vec2::new(w.width(), w.height())));
    let mut last: Option<Vec2> = None;
    for e in moved.read() {
        if !windows.is_empty() && windows.get(e.window).is_err() {
            continue;
        }
        let g = ground_of(e.position);
        let rel = e.delta.map_or(0.0, |d| d.length() as f64);
        last = Some(e.position);
        *cursor = Some(e.position);
        h.queue.push_back(RawEv::MouseMove { ground: g, rel });
        if h.menu_up {
            let p = e.position / scale;
            h.menu_q.push(MenuEv::Hover { x: p.x, y: p.y, rel: rel as f32 / scale });
        }
    }
    for e in wheel.read() {
        if h.menu_up {
            let lines = if e.unit == bevy::input::mouse::MouseScrollUnit::Line { e.y } else { e.y / 40.0 };
            h.menu_q.push(MenuEv::Wheel { dy: lines });
        }
    }
    for e in mbtn.read() {
        let right = match e.button {
            MouseButton::Left => false,
            MouseButton::Right => true,
            _ => continue,
        };
        let g = last.and_then(ground_of).or(h.mouse_ground);
        if h.pick.on && !right && e.state == ButtonState::Pressed {
            h.pick_click = last.or(*cursor).map(|p| p / scale);
        }
        if h.menu_up && e.state == ButtonState::Pressed {
            if let Some(p) = last.or(*cursor) {
                let p = p / scale;
                h.menu_q.push(MenuEv::Click { x: p.x, y: p.y, right });
            }
        }
        h.queue.push_back(RawEv::MouseButton { right, pressed: e.state == ButtonState::Pressed, ground: g });
    }
}

pub fn run_headless(frames: u64, seed: i64) {
    let c = args::init(false);
    let mut m = Match::new(seed, c.human_side());
    m.async_ai = false;
    setup_match(&mut m);
    let mut h = Human::new(c);
    for _ in 0..frames {
        let hold = h.drive(&mut m);
        if h.quit {
            break;
        }
        if !hold {
            m.step(DT);
        }
    }
    h.log_state(&mut m, "end");
}

#[cfg(test)]
mod turns_tests {
    use super::*;
    use crate::pick::PickHuman;

    fn human(src: &'static str, name: &str) -> PickHuman {
        PickHuman { src, name: name.into(), lead: src, pick: None, ring: None, seat: -1, flick: false, col: Color::WHITE, team: None, colour: String::new() }
    }

    fn key(code: i64) -> RawEv {
        RawEv::Key { code, pressed: true, echo: false, ctrl: false, shift: false, alt: false }
    }

    fn btn(device: i64, index: i64) -> RawEv {
        RawEv::Pad(PadEvent::Button { device, index, pressed: true })
    }

    #[test]
    fn auto_def_reaches_each_seat_from_its_own_player() {
        let c = crate::args::init(true);
        let mut m = Match::new(7, c.human_side());
        m.async_ai = false;
        setup_match(&mut m);
        assert!(m.def_by_stick, "the game plays the stick-only defender");
        let mut h = Human::new(c);
        h.s.auto_def = false;
        h.s.auto_def2 = false;
        h.sync_auto_def(&mut m);
        assert_eq!(m.auto_def, [false, false], "off by default");
        h.s.auto_def2 = true;
        h.sync_auto_def(&mut m);
        assert_eq!(m.auto_def, [false, true], "the second player's own");
        let mut hs = vec![human("pad1", "Ann"), human("pad2", "Bo"), human("net2", "Cy"), human("net2:p1", "Di")];
        let s = vu_sim::var::Arr::new();
        for (i, x) in hs.iter_mut().enumerate() {
            x.seat = i as i64;
            s.push(vu_sim::var::Var::Dict(vu_sim::dict! {"team" => (i % 2) as i64, "slot" => (i / 2) as i64, "line" => "both"}));
        }
        h.pick.humans = hs;
        m.human_team = 0;
        m.human_team2 = 1;
        m.seats = s;
        m.refresh_seats();
        h.net_auto_def = vec![(2, [true, false])];
        h.sync_auto_def(&mut m);
        let got: Vec<bool> = (0..4).map(|i| m.auto_def_for(m.teams[i % 2][i / 2])).collect();
        assert_eq!(got, vec![false, true, true, false], "each seat its own player's setting");
        h.s.auto_def = true;
        h.net_auto_def = vec![(2, [false, false])];
        h.sync_auto_def(&mut m);
        let got: Vec<bool> = (0..4).map(|i| m.auto_def_for(m.teams[i % 2][i / 2])).collect();
        assert_eq!(got, vec![true, true, false, false], "a change in Settings or a joiner's message reaches its seat");
    }

    #[test]
    fn two_humans_here_take_turns_and_only_the_one_playing_drives() {
        let c = crate::args::init(true);
        let mut m = Match::new(7, c.human_side());
        m.async_ai = false;
        setup_match(&mut m);
        m.start_practice("throw", 1);
        let mut h = Human::new(c);
        h.devices.push(Dev { id: 0, name: "Pad A".into(), raw: Default::default(), entity: None });
        h.keyboard = true;
        h.pick.humans = vec![human("pad1", "Ann"), human("keys", "Bo")];
        h.drive(&mut m);
        assert!(h.turns.active());
        assert_eq!(h.turn_src(), Some("pad1"), "the first in seat order plays first");
        assert_eq!(h.turns.banner(), "Ann is playing. Next: Bo");
        assert!(h.turns_event(&mut m, &key(kc::W)), "Bo's keys wait");
        assert!(!h.turns_event(&mut m, &key(kc::ESCAPE)));
        assert!(!h.turns_event(&mut m, &btn(0, jb::A)), "Ann's pad plays");
        let hits = m.pr_score.at("hits").i();
        m.pr_score.set("hits", hits + 1);
        assert!(h.drive(&mut m), "the scoreboard holds the game between turns");
        assert_eq!(h.turn_src(), Some("keys"));
        assert_eq!(h.turns.board()[0].0, "Ann:  1 made of 1 try");
        assert!(h.turns_event(&mut m, &btn(0, jb::A)), "Ann's pad waits now");
        assert!(h.turns_event(&mut m, &btn(0, jb::Y)));
        assert_eq!(h.turn_src(), Some("keys"));
        assert!(h.turns_event(&mut m, &key(kc::P)));
        assert_eq!(h.turn_src(), Some("pad1"), "Bo passed: Ann again");
        assert_eq!(h.turns.players[1].tries, 0, "a pass is no try");
        h.pick.humans.truncate(1);
        h.turns.between = 0.0;
        assert!(!h.drive(&mut m));
        assert!(!h.turns.active() && h.turn_src().is_none());
        assert!(!h.turns_event(&mut m, &key(kc::W)), "her keys are hers again");
    }

    #[test]
    fn no_turns_outside_a_practice_for_one_player() {
        let c = crate::args::init(true);
        let mut m = Match::new(7, c.human_side());
        m.async_ai = false;
        setup_match(&mut m);
        let mut h = Human::new(c);
        h.pick.humans = vec![human("pad1", "Ann"), human("keys", "Bo")];
        h.drive(&mut m);
        assert!(!h.turns.active(), "a match: everyone plays at once");
        m.practice_two = true;
        m.start_practice("throw", 1);
        h.drive(&mut m);
        assert!(!h.turns.active(), "the two pads' throw practice keeps its own turns");
    }

    const PO_X360: &str = r#"{"a":{"button":0},"b":{"button":1},"back":{"button":4},"down":{"button":12},"guide":{"button":5},
        "l3":{"button":7},"lb":{"button":9},"left":{"button":13},"ls":{"x":0,"sx":1,"y":1,"sy":1},"lt":{"axis":4,"sign":1},
        "r3":{"button":8},"rb":{"button":10},"right":{"button":14},"rs":{"x":2,"sx":1,"y":3,"sy":1},"rt":{"axis":5,"sign":1},
        "start":{"button":6},"up":{"button":11},"x":{"button":2},"y":{"button":3}}"#;

    fn dpad_practice(practice: &str, scheme: &str, binds: &str) -> (Match, Human) {
        let c = crate::args::init(true);
        let mut m = Match::new(7, c.human_side());
        m.async_ai = false;
        setup_match(&mut m);
        m.start_practice(practice, 1);
        let mut h = Human::new(c);
        h.devices.push(Dev { id: 0, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None });
        h.keyboard = false;
        h.pause_throw = false;
        h.pad.scheme = scheme.into();
        h.pad.show_path = false;
        if !binds.is_empty() {
            assert!(h.bind1.from_json(binds));
        }
        for _ in 0..600 {
            h.drive(&mut m);
            if h.pad.aiming {
                break;
            }
            m.step(DT);
        }
        assert!(h.pad.aiming, "{practice} {scheme}: the practice's thrower has the disc and aims");
        (m, h)
    }

    #[test]
    fn the_dpad_throws_the_wheels_throws_in_the_throw_practice() {
        for scheme in ["simple", "full"] {
            for binds in [PO_X360, ""] {
                for (button, kind) in [(jb::DPAD_UP, "hammer"), (jb::DPAD_LEFT, "backhand"), (jb::DPAD_RIGHT, "forehand"), (jb::DPAD_DOWN, "dump")] {
                    let (mut m, mut h) = dpad_practice("throw", scheme, binds);
                    let before = m.windups;
                    let said = m.events.len();
                    h.push_pad_button(0, button, true);
                    h.drive(&mut m);
                    h.push_pad_button(0, button, false);
                    h.drive(&mut m);
                    if kind == "dump" && m.dump_target().is_none() {
                        assert_eq!(m.windups, before, "{scheme}: no dump thrown");
                        let last = m.events.at(m.events.len() as i64 - 1).dict().get("text", "").s().to_string();
                        assert!(m.events.len() > said && last.starts_with("Dump: no team-mate"), "{scheme}: the dump's press is answered ({last:?})");
                        continue;
                    }
                    assert_eq!(m.windups, before + 1, "{scheme} ({}): D-pad {kind} throws (action {:?})", if binds.is_empty() { "standard" } else { "calibrated" }, h.pad.last_action);
                    let got = m.windup_kind.clone();
                    let ok = match kind {
                        "dump" => !got.is_empty(),
                        "hammer" => got.contains("hammer") || got == vu_sim::throw_solver::UDBH,
                        k => got.contains(k),
                    };
                    assert!(ok, "{scheme}: D-pad {kind} threw a {got}");
                }
            }
        }
    }

    #[test]
    fn the_dpad_down_throws_the_dump_to_a_team_mate() {
        for scheme in ["simple", "full"] {
            let (mut m, mut h) = dpad_practice("swings", scheme, PO_X360);
            assert!(m.dump_target().is_some(), "the swings practice has a dump");
            let before = m.windups;
            h.push_pad_button(0, jb::DPAD_DOWN, true);
            h.drive(&mut m);
            h.push_pad_button(0, jb::DPAD_DOWN, false);
            h.drive(&mut m);
            assert_eq!(m.windups, before + 1, "{scheme}: D-pad down throws the dump (action {:?})", h.pad.last_action);
        }
    }

    #[test]
    fn bevy_gilrs_dpad_buttons_reach_the_game_and_throw() {
        use bevy::input::gamepad::{GamepadButton as B, RawGamepadButtonChangedEvent, RawGamepadEvent};
        for (button, index, kind) in [(B::DPadUp, jb::DPAD_UP, "hammer"), (B::DPadLeft, jb::DPAD_LEFT, "backhand"), (B::DPadRight, jb::DPAD_RIGHT, "forehand")] {
            let (mut m, h) = dpad_practice("throw", "simple", PO_X360);
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
                .add_message::<CursorMoved>()
                .insert_resource(h)
                .add_systems(First, collect_input);
            let pad = app.world_mut().spawn_empty().id();
            let conn = GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "Xbox 360 Controller".into(), vendor_id: Some(0x045e), product_id: Some(0x028e) });
            app.world_mut().write_message(RawGamepadEvent::Connection(conn.clone()));
            app.world_mut().write_message(conn);
            app.update();
            app.update();
            let send = |app: &mut App, v: f32| {
                app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, v)));
                app.world_mut().write_message(RawGamepadButtonChangedEvent::new(pad, button, v));
                app.update();
                app.update();
            };
            send(&mut app, 1.0);
            let mut h = app.world_mut().remove_resource::<Human>().unwrap();
            let got: Vec<_> = h.queue.iter().filter_map(|e| if let RawEv::Pad(PadEvent::Button { device, index, pressed }) = e { Some((*device, *index, *pressed)) } else { None }).collect();
            assert_eq!(got, vec![(0, index, true)], "{kind}: the D-pad press reached the game as button {index}");
            let before = m.windups;
            h.drive(&mut m);
            assert_eq!(m.windups, before + 1, "{kind}: thrown (action {:?})", h.pad.last_action);
            assert!(m.windup_kind.contains(kind) || (kind == "hammer" && m.windup_kind == vu_sim::throw_solver::UDBH), "{kind}: threw {}", m.windup_kind);
            app.insert_resource(h);
            send(&mut app, 0.0);
            let h = app.world_mut().remove_resource::<Human>().unwrap();
            assert!(h.queue.iter().any(|e| matches!(e, RawEv::Pad(PadEvent::Button { index: i, pressed: false, .. }) if *i == index)), "{kind}: the let-go reached the game");
        }
    }

    #[test]
    fn default_device_is_a_plugged_in_gamepad_else_the_keyboard() {
        let c = crate::args::init(true);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).add_message::<CursorMoved>().add_systems(First, collect_input);
        let mut h = Human::new(c);
        h.auto_device = true;
        h.keyboard = false;
        h.s.keyboard = false;
        h.s.device.clear();
        app.insert_resource(h);
        app.update();
        let kb = |app: &App| app.world().resource::<Human>().keyboard;
        assert!(kb(&app), "nothing plugged in: the keyboard");
        let plug = |app: &mut App, name: &str| {
            let pad = app.world_mut().spawn_empty().id();
            let conn = GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: name.into(), vendor_id: None, product_id: None });
            app.world_mut().write_message(RawGamepadEvent::Connection(conn.clone()));
            app.world_mut().write_message(conn);
            app.update();
            app.update();
            pad
        };
        let unplug = |app: &mut App, pad: Entity| {
            let conn = GamepadConnectionEvent::new(pad, GamepadConnection::Disconnected);
            app.world_mut().write_message(RawGamepadEvent::Connection(conn.clone()));
            app.world_mut().write_message(conn);
            app.update();
            app.update();
        };
        use bevy::input::gamepad::RawGamepadEvent;
        let stick = plug(&mut app, "Thrustmaster T.16000M");
        assert!(kb(&app), "a flight stick is no gamepad: still the keyboard");
        let x360 = plug(&mut app, "Xbox 360 Controller");
        assert!(!kb(&app), "a gamepad plugged in: the gamepad");
        assert_eq!(app.world().resource::<Human>().controls_name(), "Xbox 360 Controller");
        unplug(&mut app, x360);
        assert!(kb(&app), "the gamepad unplugged: the keyboard");
        let x360 = plug(&mut app, "Xbox 360 Controller");
        assert!(!kb(&app), "plugged in again: the gamepad");
        assert!(app.world_mut().resource_mut::<Human>().set_controls("keys"));
        assert!(kb(&app));
        let beta = plug(&mut app, "Pad Beta");
        assert!(kb(&app), "the keyboard chosen: a pad plugged in leaves it");
        assert!(app.world_mut().resource_mut::<Human>().set_controls("Pad Beta"));
        assert_eq!(app.world().resource::<Human>().controls_name(), "Pad Beta");
        unplug(&mut app, beta);
        assert!(!kb(&app));
        assert_eq!(app.world().resource::<Human>().controls_name(), "Xbox 360 Controller", "the chosen pad gone: the other pad");
        unplug(&mut app, x360);
        assert!(kb(&app), "no pad left: the keyboard");
        let _beta = plug(&mut app, "Pad Beta");
        assert_eq!(app.world().resource::<Human>().controls_name(), "Pad Beta", "the chosen pad back: it plays again");
        unplug(&mut app, stick);
        let mut h = app.world_mut().remove_resource::<Human>().unwrap();
        h.auto_device = false;
        h.keyboard = true;
        app.insert_resource(h);
        plug(&mut app, "Xbox 360 Controller");
        assert!(kb(&app), "a lobby's keyboard seat stays the keyboard");
    }

    #[test]
    fn keyboard_press_throws_and_throw_on_press_no_throws_on_the_release() {
        for on_press in [true, false] {
            for (advanced, key) in [(true, gk::LEFT), (false, gk::KP_1)] {
                let what = format!("press {on_press}, advanced {advanced}");
                let (mut m, mut h) = dpad_practice("throw", "full", "");
                h.keyboard = true;
                h.keys_advanced = advanced;
                h.throw_on_press = on_press;
                h.pad.show_path = true;
                h.drive(&mut m);
                let before = m.windups;
                h.push_key(key, true, false, false, false, false);
                h.drive(&mut m);
                if on_press {
                    assert_eq!(m.windups, before + 1, "{what}: the press threw ({:?})", h.key_note);
                } else {
                    assert_eq!(m.windups, before, "{what}: held, nothing thrown yet");
                    assert!(!h.pad.path_throw.is_empty(), "{what}: held, its path shown");
                }
                h.push_key(key, false, false, false, false, false);
                h.drive(&mut m);
                assert_eq!(m.windups, before + 1, "{what}: thrown once ({:?})", h.key_note);
                assert!(h.keys.what() == "backhand" || h.keys.arrow == 0, "{what}: the throw's options gone after it");
            }
        }
    }

    #[test]
    fn f4_asks_for_the_defender_window_and_r_for_the_replay() {
        vu_sim::fixes::set("f4_replays", true);
        let (mut m, mut h) = dpad_practice("throw", "full", "");
        h.keyboard = true;
        h.drive(&mut m);
        let (dv, rp) = (h.out.defender_view, h.out.replay);
        let tap = |h: &mut Human, m: &mut Match, k: i64| {
            h.push_key(k, true, false, false, false, false);
            h.drive(m);
            h.push_key(k, false, false, false, false, false);
            h.drive(m);
        };
        tap(&mut h, &mut m, 4194335);
        assert_eq!((h.out.defender_view, h.out.replay, h.out.analysis), (dv + 1, rp, 0), "F4: the window, once");
        h.menu_up = true;
        tap(&mut h, &mut m, 4194335);
        assert_eq!(h.out.defender_view, dv + 2, "F4 with a menu up too");
        h.menu_up = false;
        h.fkeys = true;
        tap(&mut h, &mut m, 4194335);
        assert_eq!(h.out.defender_view, dv + 2, "function keys: F4 is the pad's 4");
        h.fkeys = false;
        tap(&mut h, &mut m, 82);
        assert_eq!((h.out.replay, h.out.defender_view), (rp + 1, dv + 2), "R: the instant replay");
    }

    #[test]
    fn the_free_target_stops_at_the_throws_reach() {
        let (mut m, mut h) = dpad_practice("swings", "full", "");
        let holder = m.holder.unwrap();
        let hp = m.pl[holder].pos;
        let d = m.dir[m.offence as usize] as f64;
        let flat = |v: vu_gd::Vec3| ((v.x - hp.x).powi(2) + (v.z - hp.z).powi(2)).sqrt() as f64;
        let put = |h: &mut Human, m: &mut Match, far: f64| {
            h.pad.snapped = None;
            h.pad.aim_set = true;
            h.pad.free_aim = true;
            h.pad.aim = vu_gd::Vec3::new(hp.x as f64 + d * far, 0.0, hp.z as f64);
            for _ in 0..8 {
                h.drive(m);
            }
        };
        let mut sizes = vec![];
        for far in [10.0, 20.0, 30.0, 44.0] {
            put(&mut h, &mut m, far);
            assert!(!m.human_aim_limit, "press mode: {far} m is within the huck's reach, not held");
            assert!((flat(h.pad.aim) - far).abs() < 0.5, "press mode: the target stays at {far} m ({:.1})", flat(h.pad.aim));
            sizes.push(h.pad.aim_size);
        }
        eprintln!("marker sizes at 10, 20, 30, 44 m: {sizes:?}");
        assert_eq!(sizes[0], 1.0, "10 m: every throw reaches, full size");
        assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2] && sizes[2] > sizes[3], "smaller the farther: {sizes:?}");
        assert_eq!(sizes[3], vu_sim::match_::aim::SIZE_MIN, "44 m: only the huck reaches, the smallest");
        assert_eq!(m.human_aim_size, h.pad.aim_size, "the match carries the size (a joined computer's marker)");
        h.throw_on_press = false;
        put(&mut h, &mut m, 30.0);
        assert!(h.pad.release_throws);
        h.pad.held_btn = jb::DPAD_UP;
        h.pad.held_what = "scoober".into();
        h.drive(&mut m);
        let sc = flat(h.pad.aim);
        assert!(m.human_aim_limit && sc > 10.0 && sc < 16.0, "the held scoober snaps the target in to its reach ({sc:.1} m)");
        h.pad.held_what = "backhand".into();
        put(&mut h, &mut m, 18.0);
        assert!(!m.human_aim_limit && (flat(h.pad.aim) - 18.0).abs() < 0.5, "within the held throw's reach: left as it is");
        put(&mut h, &mut m, 44.0);
        let bh = flat(h.pad.aim);
        assert!(m.human_aim_limit && bh > 20.0 && bh < 40.0, "the backhand's reach ({bh:.1} m)");
        let at = h.pad.aim;
        let kind = m.side_throw(at);
        assert!(h.pad.throw(&mut m, &kind, false), "thrown");
        let a = m.pending.as_ref().expect("a throw wound up").borrow().arrival;
        let miss = ((a.x - at.x).powi(2) + (a.z - at.z).powi(2)).sqrt();
        assert!(miss < 1.5, "the disc lands at the snapped target ({miss:.2} m off)");
    }

    #[test]
    fn a_throw_with_the_lock_gone_says_there_is_no_target() {
        for scheme in ["simple", "full"] {
            let (mut m, mut h) = dpad_practice("swings", scheme, PO_X360);
            let holder = m.holder.unwrap();
            let mate = m.teams[m.offence as usize].iter().copied().find(|&q| q != holder && !m.pl[q].benched).unwrap();
            h.pad.snapped = Some(mate);
            h.pad.snapped_cut = m.pl[mate].cut_n - 1;
            h.drive(&mut m);
            assert!(!h.pad.aim_set, "{scheme}: the lock went, and the target with it");
            let (before, said) = (m.windups, m.events.len());
            h.push_pad_button(0, jb::DPAD_RIGHT, true);
            h.drive(&mut m);
            h.push_pad_button(0, jb::DPAD_RIGHT, false);
            h.drive(&mut m);
            assert_eq!(m.windups, before, "{scheme}: no target, no throw");
            let told: Vec<String> = (said..m.events.len()).map(|i| m.events.at(i as i64).dict().get("text", "").s().to_string()).collect();
            assert!(told.iter().any(|t| t.starts_with("No target")), "{scheme}: the press says why ({told:?})");
        }
    }

    #[test]
    fn a_joiners_press_to_throw_goes_as_a_tap() {
        let mut h = Human::new(crate::args::init(true));
        h.pad.scheme = "full".into();
        let sent = h.net_taps(false, vec![(jb::DPAD_LEFT, true), (jb::LEFT_SHOULDER, true)]);
        assert_eq!(sent, vec![(jb::DPAD_LEFT, true), (jb::DPAD_LEFT, false), (jb::LEFT_SHOULDER, true)]);
        let sent = h.net_taps(false, vec![(jb::DPAD_LEFT, false), (jb::LEFT_SHOULDER, false), (jb::A, true)]);
        assert_eq!(sent, vec![(jb::LEFT_SHOULDER, false), (jb::A, true)], "the release not sent again; Full's A (the fake) as it is");
        h.pad.scheme = "simple".into();
        let sent = h.net_taps(true, vec![(jb::A, true)]);
        assert_eq!(sent, vec![(jb::A, true), (jb::A, false)], "Simple's A throws: a tap");
    }
}
