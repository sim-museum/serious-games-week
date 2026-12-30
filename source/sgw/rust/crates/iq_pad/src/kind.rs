// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::evdev::{BTN_GAMEPAD, BTN_JOYSTICK, BTN_WHEEL};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    Gamepad,
    FlightStick,
    Wheel,
    Other,
}

impl DeviceKind {
    pub fn is_pad(self) -> bool {
        self == DeviceKind::Gamepad
    }
    pub fn input_kind(self) -> crate::InputKind {
        match self {
            DeviceKind::Gamepad | DeviceKind::Other => crate::InputKind::Pad,
            DeviceKind::FlightStick => crate::InputKind::Joystick,
            DeviceKind::Wheel => crate::InputKind::Wheel,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            DeviceKind::Gamepad => "pad",
            DeviceKind::FlightStick => "flight stick (not a pad)",
            DeviceKind::Wheel => "wheel (not a pad)",
            DeviceKind::Other => "not a pad",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceDesc {
    pub name: String,
    pub vendor: Option<u16>,
    pub product: Option<u16>,
    pub axes: Vec<u16>,
    pub buttons: Vec<u16>,
    pub sdl_mapping: bool,
}

pub const ABS_X: u16 = 0;
pub const ABS_Y: u16 = 1;
pub const ABS_Z: u16 = 2;
pub const ABS_RX: u16 = 3;
pub const ABS_RY: u16 = 4;
pub const ABS_RZ: u16 = 5;
pub const ABS_THROTTLE: u16 = 6;
pub const ABS_RUDDER: u16 = 7;
pub const ABS_WHEEL: u16 = 8;
pub const ABS_GAS: u16 = 9;
pub const ABS_BRAKE: u16 = 10;
pub const ABS_HAT0X: u16 = 0x10;
pub const ABS_HAT0Y: u16 = 0x11;

pub const KNOWN: &[(u16, Option<u16>, DeviceKind)] = &[
    (0x046d, Some(0xc215), DeviceKind::FlightStick),
    (0x046d, Some(0xc214), DeviceKind::FlightStick),
    (0x046d, Some(0xc212), DeviceKind::FlightStick),
    (0x046d, Some(0xc21a), DeviceKind::FlightStick),
    (0x046d, Some(0xc286), DeviceKind::FlightStick),
    (0x046d, Some(0xc287), DeviceKind::FlightStick),
    (0x046d, Some(0xc283), DeviceKind::FlightStick),
    (0x044f, Some(0xb10a), DeviceKind::FlightStick),
    (0x044f, Some(0xb108), DeviceKind::FlightStick),
    (0x044f, Some(0xb106), DeviceKind::FlightStick),
    (0x044f, Some(0xb10b), DeviceKind::FlightStick),
    (0x044f, Some(0xb687), DeviceKind::FlightStick),
    (0x044f, Some(0x0402), DeviceKind::FlightStick),
    (0x044f, Some(0x0404), DeviceKind::FlightStick),
    (0x044f, Some(0xb679), DeviceKind::FlightStick),
    (0x06a3, Some(0x0255), DeviceKind::FlightStick),
    (0x06a3, Some(0x075c), DeviceKind::FlightStick),
    (0x06a3, Some(0x0762), DeviceKind::FlightStick),
    (0x06a3, Some(0x0763), DeviceKind::FlightStick),
    (0x06a3, Some(0x0764), DeviceKind::FlightStick),
    (0x06a3, Some(0x0c2d), DeviceKind::FlightStick),
    (0x0738, Some(0x2221), DeviceKind::FlightStick),
    (0x0738, Some(0xa221), DeviceKind::FlightStick),
    (0x045e, Some(0x001b), DeviceKind::FlightStick),
    (0x045e, Some(0x0038), DeviceKind::FlightStick),
    (0x231d, None, DeviceKind::FlightStick),
    (0x3344, None, DeviceKind::FlightStick),
    (0x046d, Some(0xc294), DeviceKind::Wheel),
    (0x046d, Some(0xc298), DeviceKind::Wheel),
    (0x046d, Some(0xc299), DeviceKind::Wheel),
    (0x046d, Some(0xc29a), DeviceKind::Wheel),
    (0x046d, Some(0xc29b), DeviceKind::Wheel),
    (0x046d, Some(0xc24f), DeviceKind::Wheel),
    (0x046d, Some(0xc260), DeviceKind::Wheel),
    (0x046d, Some(0xc261), DeviceKind::Wheel),
    (0x046d, Some(0xc262), DeviceKind::Wheel),
    (0x046d, Some(0xc266), DeviceKind::Wheel),
    (0x046d, Some(0xc26e), DeviceKind::Wheel),
    (0x046d, Some(0xca03), DeviceKind::Wheel),
    (0x046d, Some(0xca04), DeviceKind::Wheel),
    (0x044f, Some(0xb65d), DeviceKind::Wheel),
    (0x044f, Some(0xb66e), DeviceKind::Wheel),
    (0x044f, Some(0xb677), DeviceKind::Wheel),
    (0x044f, Some(0xb696), DeviceKind::Wheel),
    (0x0eb7, None, DeviceKind::Wheel),
    (0x346e, None, DeviceKind::Wheel),
    (0x045e, Some(0x028e), DeviceKind::Gamepad),
    (0x045e, Some(0x028f), DeviceKind::Gamepad),
    (0x045e, Some(0x0719), DeviceKind::Gamepad),
    (0x045e, Some(0x02d1), DeviceKind::Gamepad),
    (0x045e, Some(0x02dd), DeviceKind::Gamepad),
    (0x045e, Some(0x02ea), DeviceKind::Gamepad),
    (0x045e, Some(0x0b12), DeviceKind::Gamepad),
    (0x045e, Some(0x0b13), DeviceKind::Gamepad),
    (0x046d, Some(0xc21d), DeviceKind::Gamepad),
    (0x046d, Some(0xc21e), DeviceKind::Gamepad),
    (0x046d, Some(0xc21f), DeviceKind::Gamepad),
    (0x046d, Some(0xc216), DeviceKind::Gamepad),
    (0x054c, Some(0x0268), DeviceKind::Gamepad),
    (0x054c, Some(0x05c4), DeviceKind::Gamepad),
    (0x054c, Some(0x09cc), DeviceKind::Gamepad),
    (0x054c, Some(0x0ce6), DeviceKind::Gamepad),
    (0x054c, Some(0x0df2), DeviceKind::Gamepad),
    (0x057e, Some(0x2009), DeviceKind::Gamepad),
    (0x057e, Some(0x2006), DeviceKind::Gamepad),
    (0x057e, Some(0x2007), DeviceKind::Gamepad),
    (0x2dc8, None, DeviceKind::Gamepad),
];

fn known(vendor: Option<u16>, product: Option<u16>) -> Option<DeviceKind> {
    let v = vendor?;
    KNOWN.iter().find(|(kv, kp, _)| *kv == v && kp.is_none_or(|p| product == Some(p))).map(|(_, _, k)| *k)
}

const WHEEL_WORDS: &[&str] = &["wheel", "pedal", "driving force", "racing", "steering"];
const STICK_WORDS: &[&str] = &[
    "extreme 3d", "attack 3", "flight", "hotas", "throttle", "rudder", "joystick", "t.16000", "warthog", "x52", "x56",
    "sidewinder precision", "sidewinder force", "cyborg", "stick x", "quadrant",
];
const PAD_WORDS: &[&str] = &[
    "gamepad", "game pad", " pad", "controller", "x-box", "xbox", "playstation", "dualshock", "dualsense", "8bitdo", "joy-con",
];

fn has_word(name: &str, words: &[&str]) -> bool {
    let n = format!(" {}", name.to_lowercase());
    words.iter().any(|w| n.contains(w))
}

impl DeviceDesc {
    pub fn named(name: &str) -> DeviceDesc {
        DeviceDesc { name: name.into(), ..DeviceDesc::default() }
    }
    fn axis(&self, c: u16) -> bool {
        self.axes.contains(&c)
    }
    fn btn(&self, lo: u16, hi: u16) -> bool {
        self.buttons.iter().any(|c| (lo..hi).contains(c))
    }
    pub fn dual_stick(&self) -> bool {
        self.axis(ABS_X) && self.axis(ABS_Y) && ((self.axis(ABS_RX) && self.axis(ABS_RY)) || (self.axis(ABS_Z) && self.axis(ABS_RZ) && !self.axis(ABS_THROTTLE)))
    }
    fn hat(&self) -> bool {
        self.axis(ABS_HAT0X) || self.axis(ABS_HAT0Y)
    }
    pub fn by_profile(&self) -> Option<DeviceKind> {
        if self.axes.is_empty() && self.buttons.is_empty() {
            return None;
        }
        if self.axis(ABS_WHEEL) || self.axis(ABS_GAS) || self.axis(ABS_BRAKE) || self.btn(BTN_WHEEL, BTN_WHEEL + 16) {
            return Some(DeviceKind::Wheel);
        }
        if self.btn(BTN_GAMEPAD, BTN_GAMEPAD + 16) || self.dual_stick() {
            return Some(DeviceKind::Gamepad);
        }
        let sticks = self.axes.iter().filter(|a| !(ABS_HAT0X..=0x17).contains(a)).count();
        if self.axis(ABS_THROTTLE) || self.axis(ABS_RUDDER) || (self.btn(BTN_JOYSTICK, BTN_GAMEPAD) && self.hat() && sticks >= 3) {
            return Some(DeviceKind::FlightStick);
        }
        if self.btn(BTN_JOYSTICK, BTN_GAMEPAD) && self.axis(ABS_X) && self.axis(ABS_Y) {
            return None;
        }
        Some(DeviceKind::Other)
    }
}

pub fn offered(kind: DeviceKind, controllers: bool) -> bool {
    kind.is_pad() || controllers
}

pub fn classify(d: &DeviceDesc) -> DeviceKind {
    if let Some(k) = known(d.vendor, d.product) {
        return k;
    }
    let profile = d.by_profile();
    if profile == Some(DeviceKind::Wheel) || has_word(&d.name, WHEEL_WORDS) {
        return DeviceKind::Wheel;
    }
    if has_word(&d.name, STICK_WORDS) && !(d.dual_stick() || d.btn(BTN_GAMEPAD, BTN_GAMEPAD + 16)) {
        return DeviceKind::FlightStick;
    }
    if d.sdl_mapping || has_word(&d.name, PAD_WORDS) {
        return DeviceKind::Gamepad;
    }
    profile.unwrap_or(DeviceKind::Gamepad)
}

pub fn gamepad_evidence(d: &DeviceDesc) -> bool {
    classify(d) == DeviceKind::Gamepad && (d.by_profile() == Some(DeviceKind::Gamepad) || d.sdl_mapping || has_word(&d.name, PAD_WORDS) || known(d.vendor, d.product).is_some())
}

const AUX_IDS: &[(u16, u16)] = &[(0x044f, 0xb687), (0x044f, 0x0404), (0x044f, 0xb679), (0x06a3, 0x0763), (0x06a3, 0x0764), (0x06a3, 0x0c2d), (0x0738, 0xa221)];
const AUX_WORDS: &[&str] = &["pedal", "rudder", "throttle", "quadrant"];
const MAIN_WORDS: &[&str] = &["stick", "hotas", "wheel", "yoke", "extreme 3d", "attack", "t.16000", "x52", "x-52", "x56 stick"];

pub fn aux_only(d: &DeviceDesc) -> bool {
    if let (Some(v), Some(p)) = (d.vendor, d.product) {
        if AUX_IDS.contains(&(v, p)) {
            return true;
        }
    }
    if has_word(&d.name, AUX_WORDS) && !has_word(&d.name, MAIN_WORDS) {
        return true;
    }
    let pedal_axes = d.axis(ABS_GAS) || d.axis(ABS_BRAKE) || d.axis(ABS_RUDDER) || d.axis(ABS_THROTTLE);
    !d.axes.is_empty() && pedal_axes && !d.axis(ABS_X) && !d.axis(ABS_WHEEL)
}

pub fn is_joystick(d: &DeviceDesc) -> bool {
    matches!(classify(d), DeviceKind::FlightStick | DeviceKind::Wheel) && !aux_only(d)
}

pub fn parse_bitmap(text: &str, word_bits: u32) -> Vec<u16> {
    let words: Vec<u64> = text.split_whitespace().filter_map(|w| u64::from_str_radix(w, 16).ok()).collect();
    let mut out = vec![];
    for (i, w) in words.iter().rev().enumerate() {
        for b in 0..word_bits.min(64) {
            if w >> b & 1 == 1 {
                out.push((i as u32 * word_bits + b) as u16);
            }
        }
    }
    out
}

pub fn desc_of_node(sys: &std::path::Path, node: &std::path::Path) -> Option<DeviceDesc> {
    let ev = node.file_name()?.to_str()?;
    let dev = sys.join("class/input").join(ev).join("device");
    let read = |p: &str| std::fs::read_to_string(dev.join(p)).ok().map(|s| s.trim().to_string());
    let name = read("name")?;
    let hex = |p: &str| read(p).and_then(|s| u16::from_str_radix(&s, 16).ok());
    let bits = usize::BITS;
    Some(DeviceDesc {
        name,
        vendor: hex("id/vendor"),
        product: hex("id/product"),
        axes: read("capabilities/abs").map(|s| parse_bitmap(&s, bits)).unwrap_or_default(),
        buttons: read("capabilities/key").map(|s| parse_bitmap(&s, bits)).unwrap_or_default().into_iter().filter(|c| *c >= 0x100).collect(),
        sdl_mapping: false,
    })
}

