// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use crate::dev::Button;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord(pub Button, pub Button);

pub const CHORD_WINDOW: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buttons {
    pub use_: Button,
    pub back: Button,
    pub screens: Button,
    pub open: Button,
    pub sub: Button,
    pub joy_open: Chord,
    pub card: Button,
    pub menu: Button,
    pub who: Chord,
    pub prev: Button,
    pub next: Button,
}

pub const DEFAULT: Buttons = Buttons {
    use_: Button::A,
    back: Button::B,
    screens: Button::Y,
    open: Button::Rs,
    sub: Button::Ls,
    joy_open: Chord(Button::Back, Button::A),
    card: Button::Back,
    menu: Button::Start,
    who: Chord(Button::Lb, Button::Rb),
    prev: Button::Lb,
    next: Button::Rb,
};

impl Default for Buttons {
    fn default() -> Self {
        DEFAULT
    }
}

#[derive(Clone, Debug, Default)]
pub struct ChordSpotter {
    last: Vec<(Button, Instant)>,
}

impl ChordSpotter {
    pub fn press(&mut self, b: Button, chord: Chord, now: Instant) -> bool {
        self.last.retain(|(_, t)| now.duration_since(*t) <= CHORD_WINDOW);
        let other = if b == chord.0 { Some(chord.1) } else if b == chord.1 { Some(chord.0) } else { None };
        let hit = other.is_some_and(|o| self.last.iter().any(|(x, _)| *x == o));
        if hit {
            self.last.retain(|(x, _)| *x != chord.0 && *x != chord.1);
        } else {
            self.last.push((b, now));
        }
        hit
    }

    pub fn press_ordered(&mut self, b: Button, chord: Chord, now: Instant) -> bool {
        self.last.retain(|(_, t)| now.duration_since(*t) <= CHORD_WINDOW);
        let hit = b == chord.1 && self.last.iter().any(|(x, _)| *x == chord.0);
        if hit {
            self.last.retain(|(x, _)| *x != chord.0);
        } else if b == chord.0 {
            self.last.push((b, now));
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chord_needs_both_buttons_close_together() {
        let mut s = ChordSpotter::default();
        let t = Instant::now();
        let c = DEFAULT.who;
        assert!(!s.press(Button::Lb, c, t));
        assert!(s.press(Button::Rb, c, t + Duration::from_millis(100)));
        assert!(!s.press(Button::Rb, c, t + Duration::from_millis(150)));
        let mut s = ChordSpotter::default();
        assert!(!s.press(Button::Lb, c, t));
        assert!(!s.press(Button::Rb, c, t + CHORD_WINDOW + Duration::from_millis(1)));
    }

    #[test]
    fn back_then_a_is_a_chord_but_a_then_back_is_not() {
        let t = Instant::now();
        let c = DEFAULT.joy_open;
        let mut s = ChordSpotter::default();
        assert!(!s.press_ordered(Button::A, c, t));
        assert!(!s.press_ordered(Button::Back, c, t + Duration::from_millis(50)), "A then Back: no chord");
        let mut s = ChordSpotter::default();
        assert!(!s.press_ordered(Button::Back, c, t));
        assert!(s.press_ordered(Button::A, c, t + Duration::from_millis(50)), "Back then A");
    }
}
