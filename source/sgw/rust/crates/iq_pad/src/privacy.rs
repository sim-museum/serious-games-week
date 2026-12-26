// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screens {
    #[default]
    OwnMonitor,
    Shared,
}

pub const REVEAL_FOR: Duration = Duration::from_secs(20);

#[derive(Clone, Debug, PartialEq)]
pub enum Reveal {
    Hidden,
    PassTo { seat: i64, name: String },
    Shown { seat: i64, until: Instant },
}

#[derive(Clone, Debug)]
pub struct HandPrivacy {
    pub screens: Screens,
    pub state: Reveal,
}

impl HandPrivacy {
    pub fn new(screens: Screens) -> HandPrivacy {
        HandPrivacy { screens, state: Reveal::Hidden }
    }

    pub fn shows(&self, seat: i64) -> bool {
        match self.screens {
            Screens::OwnMonitor => true,
            Screens::Shared => matches!(self.state, Reveal::Shown { seat: s, .. } if s == seat),
        }
    }

    pub fn shows_extra(&self) -> bool {
        self.screens == Screens::OwnMonitor
    }

    pub fn turn(&mut self, seat: i64, name: &str) {
        if self.screens == Screens::Shared && !matches!(self.state, Reveal::Shown { seat: s, .. } if s == seat) {
            self.state = Reveal::PassTo { seat, name: name.to_string() };
        }
    }

    pub fn reveal(&mut self, seat: i64, now: Instant) -> bool {
        let ok = match &self.state {
            Reveal::PassTo { seat: s, .. } | Reveal::Shown { seat: s, .. } => *s == seat,
            Reveal::Hidden => false,
        };
        if ok && self.screens == Screens::Shared {
            self.state = Reveal::Shown { seat, until: now + REVEAL_FOR };
        }
        ok
    }

    pub fn acted(&mut self, seat: i64) {
        if matches!(self.state, Reveal::Shown { seat: s, .. } if s == seat) {
            self.state = Reveal::Hidden;
        }
    }

    pub fn tick(&mut self, now: Instant, name_of: impl Fn(i64) -> String) -> bool {
        if let Reveal::Shown { seat, until } = self.state {
            if now >= until {
                self.state = Reveal::PassTo { seat, name: name_of(seat) };
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_monitors_always_show_the_own_hand() {
        let p = HandPrivacy::new(Screens::OwnMonitor);
        assert!(p.shows(0) && p.shows(3) && p.shows_extra());
    }

    #[test]
    fn a_shared_screen_reveals_one_player_at_a_time() {
        let t = Instant::now();
        let mut p = HandPrivacy::new(Screens::Shared);
        assert!(!p.shows(1) && !p.shows_extra());
        p.turn(1, "Anna");
        assert_eq!(p.state, Reveal::PassTo { seat: 1, name: "Anna".into() });
        assert!(!p.reveal(2, t));
        assert!(p.reveal(1, t));
        assert!(p.shows(1) && !p.shows(2));
        p.acted(1);
        assert!(!p.shows(1));
        assert_eq!(p.state, Reveal::Hidden);
    }

    #[test]
    fn a_hand_left_up_hides_after_the_timeout() {
        let t = Instant::now();
        let mut p = HandPrivacy::new(Screens::Shared);
        p.turn(2, "Ben");
        p.reveal(2, t);
        assert!(!p.tick(t + REVEAL_FOR / 2, |_| "Ben".into()));
        assert!(p.tick(t + REVEAL_FOR, |_| "Ben".into()));
        assert_eq!(p.state, Reveal::PassTo { seat: 2, name: "Ben".into() });
    }
}
