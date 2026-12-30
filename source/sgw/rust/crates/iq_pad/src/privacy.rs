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

