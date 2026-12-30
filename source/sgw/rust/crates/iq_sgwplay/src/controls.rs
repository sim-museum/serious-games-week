// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::seats::{KEYBOARD, Plan};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Controls {
    #[default]
    Auto,
    Keyboard,
    Pad,
}

impl Controls {
    pub fn key(self) -> &'static str {
        match self {
            Controls::Auto => "auto",
            Controls::Keyboard => "keyboard",
            Controls::Pad => "pad",
        }
    }

    pub fn from_key(k: &str) -> Controls {
        match k.trim() {
            "keyboard" => Controls::Keyboard,
            "pad" => Controls::Pad,
            _ => Controls::Auto,
        }
    }

    pub fn of_device(device: &str) -> Controls {
        match device {
            "" => Controls::Auto,
            KEYBOARD => Controls::Keyboard,
            _ => Controls::Pad,
        }
    }

    pub fn of_plan(plan: &Plan) -> Option<Controls> {
        let devices: Vec<&str> = plan.here().iter().map(|s| s.device.as_str()).chain(plan.extra.iter().map(|s| s.device.as_str())).filter(|d| !d.is_empty()).collect();
        if devices.is_empty() {
            None
        } else if devices.iter().any(|d| *d != KEYBOARD) {
            Some(Controls::Pad)
        } else {
            Some(Controls::Keyboard)
        }
    }

    pub fn pad_prompts(self, gamepad_plugged: bool) -> bool {
        match self {
            Controls::Pad => true,
            Controls::Keyboard => false,
            Controls::Auto => gamepad_plugged,
        }
    }

    pub fn kind(self, gamepad_plugged: bool) -> iq_pad::InputKind {
        iq_pad::InputKind::of_pad(self.pad_prompts(gamepad_plugged))
    }

    pub fn takes_pads(self) -> bool {
        self != Controls::Keyboard
    }
}

pub fn with_keys(what: &str, key: &str, pad: &str, pad_prompts: bool) -> String {
    if pad_prompts { format!("{what} ({pad})") } else { format!("{what} ({key})") }
}

