// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::layout::{Device, Layout};

#[derive(Clone, Debug, PartialEq)]
pub struct Binding {
    pub device: Device,
    pub keys: Vec<String>,
    pub shown: String,
    pub action: String,
    pub group: String,
}

impl Binding {
    pub fn new(device: Device, keys: &[&str], action: &str) -> Binding {
        Binding { device, keys: keys.iter().map(|k| k.to_string()).collect(), shown: String::new(), action: action.into(), group: String::new() }
    }

    pub fn key(chord: &str, action: &str) -> Binding {
        Binding::new(Device::Keyboard, &[chord], action)
    }

    pub fn keys(chords: &[&str], action: &str) -> Binding {
        Binding::new(Device::Keyboard, chords, action)
    }

    pub fn mouse(button: &str, action: &str) -> Binding {
        Binding::new(Device::Mouse, &[button], action)
    }

    pub fn pad(button: &str, action: &str) -> Binding {
        Binding::new(Device::Pad, &[button], action)
    }

    pub fn wheel(control: &str, action: &str) -> Binding {
        Binding::new(Device::Wheel, &[control], action)
    }

    pub fn stick(control: &str, action: &str) -> Binding {
        Binding::new(Device::Stick, &[control], action)
    }

    pub fn shown(mut self, s: &str) -> Binding {
        self.shown = s.into();
        self
    }

    pub fn group(mut self, g: &str) -> Binding {
        self.group = g.into();
        self
    }

    pub fn keys_text(&self) -> String {
        if !self.shown.is_empty() {
            return self.shown.clone();
        }
        self.keys.iter().map(|k| pretty(self.device, k)).collect::<Vec<_>>().join(" / ")
    }

    pub fn control_ids(&self) -> Result<Vec<(String, bool)>, String> {
        let layout = Layout::of(self.device);
        let mut out = Vec::new();
        for chord in &self.keys {
            let parts = split_chord(chord);
            let n = parts.len();
            for (i, p) in parts.into_iter().enumerate() {
                let id = canonical(self.device, &p).ok_or_else(|| format!("{:?}: no control \"{p}\" (in \"{chord}\")", self.device))?;
                if layout.parts_of(&id).is_empty() {
                    return Err(format!("{:?}: the drawing has no \"{id}\" (in \"{chord}\")", self.device));
                }
                let modifier = self.device == Device::Keyboard && i + 1 < n;
                if !out.iter().any(|(o, m): &(String, bool)| *o == id && *m == modifier) {
                    out.push((id, modifier));
                }
            }
        }
        Ok(out)
    }
}

pub fn split_chord(chord: &str) -> Vec<String> {
    let c = chord.trim();
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = c.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '+' && !cur.trim().is_empty() && i + 1 < chars.len() && !cur.trim().eq_ignore_ascii_case("num") && !cur.trim().eq_ignore_ascii_case("numpad") {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

pub fn canonical(device: Device, name: &str) -> Option<String> {
    let n = name.trim();
    let l = n.to_lowercase().replace(['_', ' '], "");
    let s = |x: &str| Some(x.to_string());
    match device {
        Device::Keyboard => {
            if n.chars().count() == 1 {
                let c = n.chars().next().unwrap();
                if c.is_ascii_alphabetic() {
                    return Some(c.to_ascii_uppercase().to_string());
                }
                return match c {
                    '~' => s("`"),
                    '!' => s("1"),
                    '?' => s("/"),
                    '<' => s(","),
                    '>' => s("."),
                    ':' => s(";"),
                    '"' => s("'"),
                    '_' => s("-"),
                    '+' => s("="),
                    '{' => s("["),
                    '}' => s("]"),
                    '|' => s("\\"),
                    ' ' => s("Space"),
                    c if "`1234567890-=[]\\;',./".contains(c) => Some(c.to_string()),
                    _ => None,
                };
            }
            if let Some(f) = l.strip_prefix('f') {
                if let Ok(k) = f.parse::<u32>() {
                    return (1..=12).contains(&k).then(|| format!("F{k}"));
                }
            }
            for p in ["numpad", "num", "kp", "keypad"] {
                if let Some(r) = l.strip_prefix(p) {
                    if r.len() == 1 && r.chars().all(|c| c.is_ascii_digit()) {
                        return Some(format!("Num{r}"));
                    }
                    return match r {
                        "enter" | "return" => s("NumEnter"),
                        "+" | "plus" => s("Num+"),
                        "-" | "minus" => s("Num-"),
                        "*" | "times" => s("Num*"),
                        "/" | "divide" => s("Num/"),
                        "." | "del" | "decimal" => s("Num."),
                        "lock" | "" => s("NumLock"),
                        _ => None,
                    };
                }
            }
            match l.as_str() {
                "esc" | "escape" => s("Esc"),
                "enter" | "return" => s("Enter"),
                "tab" => s("Tab"),
                "space" | "spacebar" => s("Space"),
                "backspace" => s("Backspace"),
                "del" | "delete" => s("Delete"),
                "ins" | "insert" => s("Insert"),
                "home" => s("Home"),
                "end" => s("End"),
                "pgup" | "pageup" => s("PageUp"),
                "pgdn" | "pgdown" | "pagedown" => s("PageDown"),
                "up" | "arrowup" | "uparrow" => s("Up"),
                "down" | "arrowdown" | "downarrow" => s("Down"),
                "left" | "arrowleft" | "leftarrow" => s("Left"),
                "right" | "arrowright" | "rightarrow" => s("Right"),
                "ctrl" | "control" => s("Ctrl"),
                "shift" => s("Shift"),
                "alt" => s("Alt"),
                "altgr" => s("AltGr"),
                "super" | "meta" => s("Super"),
                "menu" => s("Menu"),
                "pause" | "break" => s("Pause"),
                "printscreen" | "print" | "prt" => s("PrintScreen"),
                "scrolllock" => s("ScrollLock"),
                "caps" | "capslock" => s("Caps"),
                "plus" => s("="),
                "minus" => s("-"),
                "backtick" | "grave" | "tilde" => s("`"),
                "lshift" | "rshift" | "lctrl" | "rctrl" | "lalt" | "rsuper" => {
                    Some(match l.as_str() { "lshift" => "LShift", "rshift" => "RShift", "lctrl" => "LCtrl", "rctrl" => "RCtrl", "lalt" => "LAlt", _ => "RSuper" }.into())
                }
                _ => None,
            }
        }
        Device::Pad => match l.as_str() {
            "a" => s("A"),
            "b" => s("B"),
            "x" => s("X"),
            "y" => s("Y"),
            "lb" => s("LB"),
            "rb" => s("RB"),
            "lt" => s("LT"),
            "rt" => s("RT"),
            "back" | "select" | "view" => s("Back"),
            "start" | "options" => s("Start"),
            "l3" => s("L3"),
            "r3" => s("R3"),
            "ls" | "leftstick" | "lstick" => s("LS"),
            "rs" | "rightstick" | "rstick" => s("RS"),
            "dpad" | "d-pad" => s("Dpad"),
            "up" | "dpadup" | "d-padup" => s("DpadUp"),
            "down" | "dpaddown" | "d-paddown" => s("DpadDown"),
            "left" | "dpadleft" | "d-padleft" => s("DpadLeft"),
            "right" | "dpadright" | "d-padright" => s("DpadRight"),
            _ => None,
        },
        Device::Mouse => match l.as_str() {
            "left" | "click" | "leftclick" | "leftbutton" => s("Left"),
            "doubleclick" => s("DoubleClick"),
            "drag" => s("Drag"),
            "right" | "rightclick" | "rightbutton" => s("Right"),
            "middle" | "middleclick" | "middlebutton" => s("Middle"),
            "wheel" | "scroll" => s("Wheel"),
            "move" | "hover" | "point" => s("Move"),
            _ => None,
        },
        Device::Wheel => {
            let ids = ["Steer", "Throttle", "Brake", "Clutch", "PaddleLeft", "PaddleRight", "ShiftUp", "ShiftDown", "Button1", "Button2", "Button3", "Button4"];
            ids.iter().find(|i| i.to_lowercase() == l).map(|i| i.to_string())
        }
        Device::Stick => {
            let ids = ["Stick", "StickX", "StickY", "Trigger", "Hat", "Button1", "Button2", "Button3", "Button4", "ThrottleLever", "Throttle", "Rudder"];
            ids.iter().find(|i| i.to_lowercase() == l).map(|i| i.to_string())
        }
    }
}

pub fn pretty(device: Device, chord: &str) -> String {
    split_chord(chord)
        .iter()
        .map(|p| match canonical(device, p) {
            Some(id) => match (device, id.as_str()) {
                (Device::Keyboard, x) if x.starts_with("Num") && x.len() > 3 && x != "NumLock" => {
                    format!("Numpad {}", if x == "NumEnter" { "Enter" } else { &x[3..] })
                }
                (Device::Keyboard, "PageUp") => "Page Up".into(),
                (Device::Keyboard, "PageDown") => "Page Down".into(),
                (Device::Pad, "Dpad") => "D-pad".into(),
                (Device::Pad, x) if x.starts_with("Dpad") => format!("D-pad {}", x[4..].to_lowercase()),
                (Device::Pad, "LS") => "left stick".into(),
                (Device::Pad, "RS") => "right stick".into(),
                (Device::Mouse, "Left") => "Left click".into(),
                (Device::Mouse, "Right") => "Right click".into(),
                (Device::Mouse, "Middle") => "Middle click".into(),
                (Device::Mouse, "DoubleClick") => "Double click".into(),
                (Device::Wheel | Device::Stick, x) => match x {
                    "PaddleLeft" => "Left paddle".into(),
                    "PaddleRight" => "Right paddle".into(),
                    "ShiftUp" => "Shift-up paddle".into(),
                    "ShiftDown" => "Shift-down paddle".into(),
                    "Steer" => "Wheel".into(),
                    "Throttle" if device == Device::Wheel => "Throttle pedal".into(),
                    "Brake" => "Brake pedal".into(),
                    "Clutch" => "Clutch pedal".into(),
                    "ThrottleLever" | "Throttle" => "Throttle lever".into(),
                    "Stick" => "Stick".into(),
                    "StickX" => "Stick left/right".into(),
                    "StickY" => "Stick forward/back".into(),
                    "Rudder" => "Rudder pedals".into(),
                    b if b.starts_with("Button") => format!("Button {}", &b[6..]),
                    x => x.to_string(),
                },
                (_, x) => x.to_string(),
            },
            None => p.clone(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chords_split_and_resolve() {
        assert_eq!(split_chord("Ctrl+Shift+Z"), vec!["Ctrl", "Shift", "Z"]);
        assert_eq!(split_chord("Ctrl++"), vec!["Ctrl", "+"]);
        assert_eq!(split_chord("Num+"), vec!["Num+"]);
        assert_eq!(split_chord("LB+RB"), vec!["LB", "RB"]);
        let b = Binding::key("Ctrl+Z", "undo");
        assert_eq!(b.control_ids().unwrap(), vec![("Ctrl".to_string(), true), ("Z".to_string(), false)]);
        assert!(Binding::key("Hyper+Q", "x").control_ids().is_err());
        assert_eq!(pretty(Device::Keyboard, "Num5"), "Numpad 5");
        assert_eq!(pretty(Device::Pad, "DpadUp"), "D-pad up");
        assert_eq!(canonical(Device::Keyboard, "PgUp").as_deref(), Some("PageUp"));
        assert_eq!(canonical(Device::Keyboard, "f12").as_deref(), Some("F12"));
    }
}
