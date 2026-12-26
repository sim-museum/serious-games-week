// SPDX-License-Identifier: MPL-2.0

pub mod keys {
    pub const KP_ENTER: i64 = 4194310;
    pub const LEFT: i64 = 4194319;
    pub const UP: i64 = 4194320;
    pub const RIGHT: i64 = 4194321;
    pub const DOWN: i64 = 4194322;
    pub const KP_SUBTRACT: i64 = 4194435;
    pub const KP_PERIOD: i64 = 4194436;
    pub const KP_ADD: i64 = 4194437;
    pub const KP_0: i64 = 4194438;
    pub const KP_1: i64 = 4194439;
    pub const KP_2: i64 = 4194440;
    pub const KP_3: i64 = 4194441;
    pub const KP_4: i64 = 4194442;
    pub const KP_5: i64 = 4194443;
    pub const KP_6: i64 = 4194444;
    pub const KP_7: i64 = 4194445;
    pub const KP_8: i64 = 4194446;
    pub const KP_9: i64 = 4194447;
}

pub mod joy {
    pub const A: i64 = 0;
    pub const B: i64 = 1;
    pub const X: i64 = 2;
    pub const Y: i64 = 3;
    pub const LEFT_STICK: i64 = 7;
    pub const LEFT_SHOULDER: i64 = 9;
    pub const RIGHT_SHOULDER: i64 = 10;
    pub const DPAD_UP: i64 = 11;
    pub const DPAD_DOWN: i64 = 12;
    pub const DPAD_LEFT: i64 = 13;
    pub const DPAD_RIGHT: i64 = 14;
}

pub const LEVELS: [f64; 4] = [0.2, 0.45, 0.7, 1.0];

pub fn arrow_button(key: i64) -> Option<i64> {
    match key {
        keys::LEFT => Some(joy::DPAD_LEFT),
        keys::RIGHT => Some(joy::DPAD_RIGHT),
        keys::UP => Some(joy::DPAD_UP),
        keys::DOWN => Some(joy::DPAD_DOWN),
        _ => None,
    }
}
pub fn is_arrow(key: i64) -> bool {
    arrow_button(key).is_some()
}
pub fn button_of(key: i64) -> Option<i64> {
    match key {
        keys::KP_4 => Some(joy::LEFT_SHOULDER),
        keys::KP_6 => Some(joy::RIGHT_SHOULDER),
        keys::KP_5 => Some(joy::A),
        keys::KP_3 => Some(joy::B),
        keys::KP_2 => Some(joy::X),
        keys::KP_8 => Some(joy::Y),
        keys::KP_PERIOD => Some(joy::LEFT_STICK),
        _ => None,
    }
}
pub fn name_of(key: i64) -> Option<&'static str> {
    match key {
        keys::KP_7 => Some("LT"),
        keys::KP_8 => Some("Y"),
        keys::KP_9 => Some("RT"),
        keys::KP_4 => Some("LB"),
        keys::KP_5 => Some("A"),
        keys::KP_6 => Some("RB"),
        keys::KP_2 => Some("X"),
        keys::KP_3 => Some("B"),
        keys::KP_PERIOD => Some("L3"),
        keys::KP_ENTER => Some("RS"),
        _ => None,
    }
}
pub fn dpad_throw(button: i64) -> &'static str {
    match button {
        joy::DPAD_RIGHT => "forehand",
        joy::DPAD_LEFT => "backhand",
        joy::DPAD_UP => "hammer",
        joy::DPAD_DOWN => "dump",
        _ => panic!("Gamepad.THROWS: no button {button}"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PadHeld {
    pub lb_down: bool,
    pub rb_down: bool,
    pub x_down: bool,
    pub y_down: bool,
    pub lt: f64,
    pub rt: f64,
}

#[derive(Clone, Debug)]
pub struct KeyThrow {
    pub arrow: i64,
    pub lb: bool,
    pub rb: bool,
    pub x: bool,
    pub y: bool,
    pub fake: bool,
    pub lt_level: i64,
    pub rt_level: i64,
    pub last_trigger: String,
    pub note: String,
}

impl Default for KeyThrow {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyThrow {
    pub fn new() -> KeyThrow {
        KeyThrow {
            arrow: 0,
            lb: false,
            rb: false,
            x: false,
            y: false,
            fake: false,
            lt_level: -1,
            rt_level: -1,
            last_trigger: String::new(),
            note: String::new(),
        }
    }

    pub fn clear(&mut self) {
        self.lb = false;
        self.rb = false;
        self.x = false;
        self.y = false;
        self.fake = false;
        self.lt_level = -1;
        self.rt_level = -1;
        self.last_trigger = String::new();
    }

    pub fn lt(&self) -> f64 {
        if self.lt_level >= 0 { LEVELS[self.lt_level as usize] } else { 0.0 }
    }

    pub fn rt(&self) -> f64 {
        if self.rt_level >= 0 { LEVELS[self.rt_level as usize] } else { 0.0 }
    }

    pub fn any(&self) -> bool {
        self.lb || self.rb || self.x || self.y || self.fake || self.lt_level >= 0 || self.rt_level >= 0
    }

    pub fn apply(&self) -> PadHeld {
        PadHeld { lb_down: self.lb, rb_down: self.rb, x_down: self.x, y_down: self.y, lt: self.lt(), rt: self.rt() }
    }

    pub fn what(&self) -> String {
        let b = match arrow_button(self.arrow) {
            Some(b) => b,
            None => return String::new(),
        };
        if b == joy::DPAD_DOWN && self.rt_level >= 0 {
            return "cloud".into();
        }
        if b == joy::DPAD_DOWN && self.y {
            return "floater".into();
        }
        dpad_throw(b).into()
    }

    pub fn option(&mut self, key: i64) -> bool {
        let onoff = |b: bool| if b { "on" } else { "off" };
        match key {
            keys::KP_4 => {
                self.lb = !self.lb;
                self.note = format!("inside-out (LB) {}", onoff(self.lb));
            }
            keys::KP_6 => {
                self.rb = !self.rb;
                self.note = format!("outside-in (RB) {}", onoff(self.rb));
            }
            keys::KP_2 => {
                self.x = !self.x;
                self.note = format!("low release (X) {}", onoff(self.x));
            }
            keys::KP_8 => {
                self.y = !self.y;
                self.note = format!("high release (Y) {}", onoff(self.y));
            }
            keys::KP_5 => {
                self.fake = !self.fake;
                self.note = format!("fake that throw (A) {}", onoff(self.fake));
            }
            keys::KP_7 => {
                self.lt_level = if self.lt_level >= 0 { -1 } else { 3 };
                self.last_trigger =
                    if self.lt_level >= 0 { "lt" } else if self.rt_level >= 0 { "rt" } else { "" }.into();
                self.note = if self.lt_level >= 0 { format!("LT {}", self.lt_level) } else { "LT off".into() };
            }
            keys::KP_9 => {
                self.rt_level = if self.rt_level >= 0 { -1 } else { 3 };
                self.last_trigger =
                    if self.rt_level >= 0 { "rt" } else if self.lt_level >= 0 { "lt" } else { "" }.into();
                self.note = if self.rt_level >= 0 { format!("RT {}", self.rt_level) } else { "RT off".into() };
            }
            keys::KP_ADD | keys::KP_SUBTRACT => {
                let step = if key == keys::KP_ADD { 1 } else { -1 };
                if self.last_trigger == "lt" && self.lt_level >= 0 {
                    self.lt_level = vu_gd::clampi(self.lt_level + step, 0, 3);
                    self.note = format!("LT {}", self.lt_level);
                } else if self.last_trigger == "rt" && self.rt_level >= 0 {
                    self.rt_level = vu_gd::clampi(self.rt_level + step, 0, 3);
                    self.note = format!("RT {}", self.rt_level);
                } else {
                    self.note = "+ and -: a trigger's level (7 or 9 first)".into();
                }
            }
            keys::KP_0 => {
                self.clear();
                self.note = "options cleared".into();
            }
            _ => return false,
        }
        true
    }
}
