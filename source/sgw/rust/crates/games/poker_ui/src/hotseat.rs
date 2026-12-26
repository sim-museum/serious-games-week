// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use iq_pad::privacy::{HandPrivacy, Reveal, Screens};
use iq_sgwplay::pads::PadEvent;

use crate::session::HERO;
use crate::App;

impl App {
    pub fn shared_active(&self) -> bool {
        !self.local_seats.is_empty()
    }

    pub fn is_local_human(&self, seat: usize) -> bool {
        seat == HERO || self.local_seats.iter().any(|(s, _, _)| *s == seat)
    }

    pub fn me(&self) -> usize {
        match self.snap.to_act {
            Some(s) if self.shared_active() && self.in_hand && self.is_local_human(s) => s,
            _ => HERO,
        }
    }

    pub fn seat_name(&self, seat: usize) -> String {
        self.snap.players.get(seat).map(|p| p.name.clone()).unwrap_or_default()
    }

    pub fn pass_name(&self) -> Option<String> {
        match &self.privacy.state {
            Reveal::PassTo { name, .. } if self.shared_active() => Some(name.clone()),
            _ => None,
        }
    }

    pub fn set_local_players(&mut self, seats: Vec<(usize, String, String)>) {
        self.local_seats = seats;
        self.hot_router = iq_pad::seat::Router::new(&{
            let mut v: Vec<(i64, &str)> = vec![(0, self.host_device.as_str())];
            v.extend(self.local_seats.iter().map(|(s, d, _)| (*s as i64, d.as_str())));
            v
        });
        let named: Vec<(usize, String)> = self.local_seats.iter().map(|(s, _, n)| (*s, n.clone())).collect();
        self.sess.set_local_seats(&named);
        self.privacy = HandPrivacy::new(if self.shared_active() { Screens::Shared } else { Screens::OwnMonitor });
        if self.shared_active() {
            if self.god_on() {
                self.sess.toggle_god(false);
            }
            if self.tells_on() {
                self.sess.toggle_tells(false);
            }
            if self.tom_on() {
                self.sess.toggle_tom(false);
            }
        }
    }

    pub fn clear_local_players(&mut self) {
        self.sess.clear_local_seats();
        self.local_seats.clear();
        self.privacy = HandPrivacy::new(Screens::OwnMonitor);
    }

    pub(crate) fn privacy_follow(&mut self) {
        if !self.shared_active() {
            return;
        }
        match self.snap.to_act {
            Some(s) if self.in_hand && self.is_local_human(s) => {
                let name = self.seat_name(s);
                self.privacy.turn(s as i64, &name);
            }
            _ => self.privacy.state = Reveal::Hidden,
        }
    }

    pub fn reveal_cards(&mut self, from: Option<i64>) -> bool {
        let Reveal::PassTo { seat, .. } = self.privacy.state else { return false };
        if from.is_some_and(|f| f != seat) {
            return false;
        }
        self.privacy.reveal(seat, Instant::now())
    }

    pub fn privacy_tick(&mut self, now: Instant) -> bool {
        if !self.shared_active() {
            return false;
        }
        let names: Vec<String> = self.snap.players.iter().map(|p| p.name.clone()).collect();
        let hid = self.privacy.tick(now, |s| names.get(s as usize).cloned().unwrap_or_default());
        if hid {
            self.raise = None;
            self.confirm = None;
        }
        hid
    }

    pub fn pad_gate(&mut self, e: &PadEvent) -> bool {
        if !self.shared_active() {
            return true;
        }
        let who = self.hot_router.route(&iq_pad::dev::PadEvent { pad: e.pad.clone(), name: e.name.clone(), repeat: e.repeat }).map_or(0, |r| r.seat);
        match self.privacy.state {
            Reveal::PassTo { .. } => {
                if e.name == "a" && !e.repeat {
                    self.reveal_cards(Some(who));
                }
                false
            }
            Reveal::Shown { seat, .. } => who == seat,
            Reveal::Hidden => true,
        }
    }
}
