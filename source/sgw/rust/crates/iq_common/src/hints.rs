// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputKind {
    #[default]
    KeyboardMouse,
    Pad,
    Wheel,
    Joystick,
}

impl InputKind {
    pub const ALL: [InputKind; 4] = [InputKind::KeyboardMouse, InputKind::Pad, InputKind::Wheel, InputKind::Joystick];

    pub fn is_pad(self) -> bool {
        self == InputKind::Pad
    }

    pub fn has_keyboard(self) -> bool {
        self != InputKind::Pad
    }

    pub fn words(self) -> &'static str {
        match self {
            InputKind::KeyboardMouse => "the keyboard and mouse",
            InputKind::Pad => "a gamepad",
            InputKind::Wheel => "a wheel",
            InputKind::Joystick => "a joystick",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            InputKind::KeyboardMouse => "keyboard",
            InputKind::Pad => "pad",
            InputKind::Wheel => "wheel",
            InputKind::Joystick => "joystick",
        }
    }

    pub fn from_key(k: &str) -> InputKind {
        match k.trim() {
            "pad" | "gamepad" => InputKind::Pad,
            "wheel" => InputKind::Wheel,
            "joystick" | "stick" => InputKind::Joystick,
            _ => InputKind::KeyboardMouse,
        }
    }

    pub fn of_pad(pad: bool) -> InputKind {
        if pad { InputKind::Pad } else { InputKind::KeyboardMouse }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ctl {
    pub key: &'static str,
    pub pad: Option<&'static str>,
    pub wheel: Option<&'static str>,
    pub stick: Option<&'static str>,
}

impl Ctl {
    pub const fn key(key: &'static str) -> Ctl {
        Ctl { key, pad: None, wheel: None, stick: None }
    }
    pub const fn new(key: &'static str, pad: &'static str) -> Ctl {
        Ctl { key, pad: Some(pad), wheel: None, stick: None }
    }
    pub const fn pad(pad: &'static str) -> Ctl {
        Ctl { key: "", pad: Some(pad), wheel: None, stick: None }
    }
    pub const fn wheel(mut self, w: &'static str) -> Ctl {
        self.wheel = Some(w);
        self
    }
    pub const fn stick(mut self, s: &'static str) -> Ctl {
        self.stick = Some(s);
        self
    }

    pub fn on(&self, kind: InputKind) -> Option<&'static str> {
        let k = if self.key.is_empty() { None } else { Some(self.key) };
        match kind {
            InputKind::KeyboardMouse => k,
            InputKind::Pad => self.pad,
            InputKind::Wheel => self.wheel.or(k),
            InputKind::Joystick => self.stick.or(k),
        }
    }
}

pub mod act {
    use super::Ctl;
    pub const CONFIRM: Ctl = Ctl::new("Enter", "A");
    pub const BACK: Ctl = Ctl::new("Esc", "B");
    pub const MENU: Ctl = Ctl::new("Esc", "Start");
    pub const HELP: Ctl = Ctl::new("F1", "Back");
    pub const MOVE: Ctl = Ctl::new("arrows", "D-pad");
    pub const UP_DOWN: Ctl = Ctl::new("Up/Down", "D-pad up/down");
    pub const LEFT_RIGHT: Ctl = Ctl::new("Left/Right", "D-pad left/right");
    pub const NEXT: Ctl = Ctl::new("Tab", "RB");
    pub const PREV: Ctl = Ctl::new("Shift+Tab", "LB");
    pub const CLEAR: Ctl = Ctl::new("Backspace", "X");
    pub const TEXT_SIZE: Ctl = Ctl::key("Ctrl + / -");
}

pub fn hint(ctl: &Ctl, kind: InputKind) -> &'static str {
    ctl.on(kind).unwrap_or("")
}

pub fn legend(kind: InputKind, rows: &[(Ctl, &str)]) -> String {
    legend_sep(kind, rows, "  ", "    ")
}

pub fn legend_sep(kind: InputKind, rows: &[(Ctl, &str)], inner: &str, between: &str) -> String {
    rows.iter().filter_map(|(c, what)| c.on(kind).map(|k| format!("{k}{inner}{what}"))).collect::<Vec<_>>().join(between)
}

pub fn with_key(what: &str, ctl: &Ctl, kind: InputKind) -> String {
    match ctl.on(kind) {
        Some(k) => format!("{what} ({k})"),
        None => what.to_string(),
    }
}

pub fn pick<'a>(kind: InputKind, keyboard: &'a str, pad: &'a str) -> &'a str {
    if kind.is_pad() { pad } else { keyboard }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    Fixed(InputKind),
    LastUsed { kind: InputKind, switched: Option<Instant>, want: InputKind },
}

impl Follow {
    pub const DEBOUNCE: Duration = Duration::from_millis(250);

    pub fn fixed(kind: InputKind) -> Follow {
        Follow::Fixed(kind)
    }
    pub fn last_used(start: InputKind) -> Follow {
        Follow::LastUsed { kind: start, switched: None, want: start }
    }

    pub fn kind(&self) -> InputKind {
        match self {
            Follow::Fixed(k) => *k,
            Follow::LastUsed { kind, .. } => *kind,
        }
    }

    pub fn used(&mut self, used: InputKind, now: Instant) -> bool {
        if let Follow::LastUsed { want, .. } = self {
            *want = used;
        }
        self.tick(now)
    }

    pub fn tick(&mut self, now: Instant) -> bool {
        if let Follow::LastUsed { kind, switched, want } = self {
            if *want != *kind && switched.is_none_or(|t| now.duration_since(t) >= Self::DEBOUNCE) {
                *kind = *want;
                *switched = Some(now);
                return true;
            }
        }
        false
    }
}

pub mod terms {
    pub const PAD: &[&str] = &[
        "D-pad", "d-pad", "dpad", "LB", "RB", "LT", "RT", "L3", "R3", "gamepad", "Gamepad", "pad", "Pad", "controller",
        "Controller", "thumbstick", "left stick", "right stick", "trigger", "A button", "B button", "X button", "Y button",
        "pad A", "pad B", "pad X", "pad Y", "press A", "press B", "press X", "press Y", "Press A", "Press B", "Press X",
        "Press Y", "A to", "B to", "X to", "Y to",
    ];
    pub const KEYBOARD: &[&str] = &[
        "Space", "Spacebar", "Enter", "Esc", "Escape", "Tab", "Backspace", "Delete", "Ctrl", "Alt", "Shift+",
        "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "arrow", "arrows", "Arrow", "Arrows",
        "arrow keys", "WASD", "PgUp", "PgDn", "Page Up", "Page Down", "Up/Down", "Left/Right", "keyboard", "Keyboard",
        "mouse", "Mouse", "click", "Click", "Keys:", "key", "keys",
    ];
    pub const PAD_ONLY: &[&str] = &[
        "D-pad", "d-pad", "LB", "RB", "LT", "RT", "L3", "R3", "gamepad", "Gamepad", "pad A", "pad B", "pad X", "pad Y",
        "A button", "B button", "X button", "Y button", "press A", "press B", "press X", "press Y", "Press A", "Press B",
        "Press X", "Press Y",
    ];

    fn edge(c: Option<char>) -> bool {
        c.is_none_or(|c| !c.is_alphanumeric())
    }

    pub fn found(text: &str, list: &[&'static str]) -> Vec<&'static str> {
        let mut out = Vec::new();
        for &t in list {
            let mut from = 0;
            while let Some(i) = text[from..].find(t) {
                let s = from + i;
                let e = s + t.len();
                let before = text[..s].chars().next_back();
                let after = text[e..].chars().next();
                let tail_ok = !t.chars().next_back().is_some_and(|c| c.is_alphanumeric()) || edge(after);
                if edge(before) && tail_ok {
                    out.push(t);
                    break;
                }
                from = s + t.chars().next().map_or(1, |c| c.len_utf8());
            }
        }
        out
    }

    fn no_number_pad(text: &str) -> String {
        text.replace("number pad", "numpad").replace("Number pad", "Numpad")
    }

    pub fn pad_in(text: &str) -> Vec<&'static str> {
        found(&no_number_pad(text), PAD)
    }
    pub fn keyboard_in(text: &str) -> Vec<&'static str> {
        found(text, KEYBOARD)
    }
    pub fn pad_only_in(text: &str) -> Vec<&'static str> {
        found(&no_number_pad(text), PAD_ONLY)
    }

    pub fn wrong_for(kind: super::InputKind, text: &str) -> Vec<&'static str> {
        match kind {
            super::InputKind::KeyboardMouse => pad_in(text),
            super::InputKind::Pad => keyboard_in(text),
            super::InputKind::Wheel | super::InputKind::Joystick => pad_only_in(text),
        }
    }

    pub fn assert_for(kind: super::InputKind, what: &str, text: &str) {
        let w = wrong_for(kind, text);
        assert!(w.is_empty(), "{what} for {kind:?} names {w:?}: {text}");
    }
}

