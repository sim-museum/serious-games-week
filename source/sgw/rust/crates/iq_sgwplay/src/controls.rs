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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seats::Seat;

    #[test]
    fn the_choice_decides_and_nothing_chosen_follows_a_plugged_in_gamepad() {
        assert!(!Controls::Keyboard.pad_prompts(true), "the keyboard chosen: no pad prompts though a pad is plugged in");
        assert!(Controls::Pad.pad_prompts(true));
        assert!(Controls::Auto.pad_prompts(true));
        assert!(!Controls::Auto.pad_prompts(false));
        assert!(!Controls::Keyboard.takes_pads() && Controls::Pad.takes_pads() && Controls::Auto.takes_pads());
        for c in [Controls::Auto, Controls::Keyboard, Controls::Pad] {
            assert_eq!(Controls::from_key(c.key()), c);
        }
        assert_eq!(Controls::from_key("nonsense"), Controls::Auto);
    }

    #[test]
    fn a_plan_names_the_device_of_the_players_here() {
        let kb = Plan::new("kramnikchess", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "ai", "", 0)]);
        assert_eq!(Controls::of_plan(&kb), Some(Controls::Keyboard));
        let pad = Plan::new("kramnikchess", "local", vec![Seat::with(0, "here", "gilrs:0", 0), Seat::with(1, "ai", "", 0)]);
        assert_eq!(Controls::of_plan(&pad), Some(Controls::Pad));
        let both = Plan::new("kramnikchess", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "here", "gilrs:0", 0)]);
        assert_eq!(Controls::of_plan(&both), Some(Controls::Pad), "a pad player at the board needs the pad's words");
        let none = Plan::new("kramnikchess", "join", vec![Seat::with(0, "net", "", 0)]);
        assert_eq!(Controls::of_plan(&none), None);
        assert_eq!(Controls::of_device(KEYBOARD), Controls::Keyboard);
        assert_eq!(Controls::of_device("gilrs:1"), Controls::Pad);
        assert_eq!(with_keys("Start", "Enter", "A", true), "Start (A)");
        iq_pad::hints::terms::assert_for(iq_pad::InputKind::Pad, "a pad player's button", &with_keys("Start", "Enter", "A", true));
        iq_pad::hints::terms::assert_for(iq_pad::InputKind::KeyboardMouse, "a keyboard player's button", &with_keys("Start", "Enter", "A", false));
        assert_eq!(with_keys("Start", "Enter", "A", false), "Start (Enter)");
    }
}
