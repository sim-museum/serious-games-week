// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

use iq_common::aids::AidBoard;
use poker::aids::{POKER_AIDS, ids, moment};

use crate::App;

fn rgb(key: &str) -> [u8; 3] {
    iq_sgwplay::seats::colour_rgb(key).map(|(r, g, b)| [r, g, b]).unwrap_or([86, 180, 233])
}

impl App {
    pub fn aid_table(&self) -> bool {
        if self.guest.is_some() {
            return self.is_guest();
        }
        self.sess_server_running() && !self.sess.window().network_seats.is_empty()
    }

    pub fn aid_viewer(&self) -> String {
        if self.is_guest() { self.seat_name(0) } else { self.sess.window().g.players.first().map(|p| p.name.clone()).unwrap_or_default() }
    }

    fn aid_people(&self) -> Vec<(String, String, BTreeSet<String>)> {
        let mut v = vec![];
        if let Some(g) = self.guest.as_ref().filter(|_| self.is_guest()) {
            let my = g.my_seat().unwrap_or(0);
            let view = &g.t.view;
            let name_of = |seat: usize| self.seat_name((seat + 6 - my) % 6);
            let mut seats: Vec<usize> = self.table_colours.keys().copied().collect();
            seats.extend(view.god_seats.iter().copied());
            seats.push(my);
            seats.sort();
            seats.dedup();
            let mut names: Vec<(String, String)> = seats.iter().map(|&s| (name_of(s), if s == my { self.seat_colour.clone() } else { self.table_colours.get(&s).cloned().unwrap_or_default() })).collect();
            for (n, _) in &view.features {
                if !names.iter().any(|(x, _)| x == n) {
                    names.push((n.clone(), String::new()));
                }
            }
            for (n, c) in names.into_iter().filter(|(n, _)| !n.is_empty()) {
                let mut set = view.features.iter().find(|(x, _)| *x == n).map(|(_, s)| s.clone()).unwrap_or_default();
                set.remove("god");
                if seats.iter().any(|&s| view.god_seats.contains(&s) && name_of(s) == n) {
                    set.insert("god".into());
                }
                if n == self.aid_viewer() {
                    set = ids(self.god_on(), self.tells_on());
                }
                v.push((n, c, set));
            }
            return v;
        }
        let w = self.sess.window();
        let host = self.sess.host();
        let name = |s: usize| w.g.players.get(s).map(|p| p.name.clone()).unwrap_or_default();
        let own = !w.spectating;
        v.push((name(0), self.seat_colour.clone(), ids((w.god_mode && own) || w.seat_god_on(0), w.show_stats && own)));
        for (s, _, _) in &self.local_seats {
            v.push((name(*s), self.table_colours.get(s).cloned().unwrap_or_default(), ids(w.seat_god_on(*s), false)));
        }
        for &s in &w.network_seats {
            let mut set = host.seat_aids.iter().find(|(x, _)| *x == s).map(|(_, a)| a.clone()).unwrap_or_default();
            set.remove("god");
            if w.seat_god_on(s) {
                set.insert("god".into());
            }
            v.push((name(s), self.table_colours.get(&s).cloned().unwrap_or_default(), set));
        }
        v.retain(|(n, _, _)| !n.is_empty());
        v
    }

    pub fn update_aid_board(&mut self) {
        if !self.aid_table() {
            return;
        }
        self.obey_aids_rule();
        let people = self.aid_people();
        let (hand, street, in_hand) = (self.snap.hand_number, self.snap.street_idx, self.in_hand);
        if self.aid_board.defs().is_empty() {
            self.aid_board = AidBoard::new(&POKER_AIDS);
            self.aid_board.restart(hand.max(0) as u64);
        }
        self.aid_board.set_moment(hand.max(0) as u64, &moment(hand, street, in_hand));
        let keys: Vec<String> = people.iter().map(|(n, _, _)| n.clone()).collect();
        self.aid_board.keep_seats(&keys.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        for (n, c, set) in people {
            self.aid_board.set_seat(&n, &n, rgb(&c));
            self.aid_board.tell(&n, Some(set));
        }
        let off = self.aids_ruled_off();
        self.aid_board.set_host_off(off);
    }

    pub fn shown_aid_board(&self) -> AidBoard {
        let mut b = AidBoard::new(&POKER_AIDS).with_visibility(iq_common::aids::AidVisibility::AfterGame);
        if !self.aid_table() {
            return b;
        }
        b.set_host_off(self.aid_board.host_off());
        for s in self.aid_board.seats() {
            b.set_seat(&s.key, &s.name, s.colour);
            b.tell(&s.key, Some(BTreeSet::new()));
        }
        b
    }

    pub fn aids_off_after_hand(&mut self) {
        if self.is_guest() {
            let god = self.god_on();
            let tells = self.tells_on();
            if god {
                self.sess.toggle_god(false);
                if let Some(g) = self.guest.as_mut() {
                    g.t.view.god_figs = None;
                }
            }
            if tells {
                self.sess.toggle_tells(false);
            }
            if god || tells {
                let features = serde_json::json!({"god_mode": false, "tells": false, "theory_of_mind": self.guest_tom});
                if let Some(g) = self.guest.as_mut().filter(|g| g.my_seat().is_some()) {
                    g.client.send_feature_toggle(features);
                }
            }
        } else {
            let watching = self.sess.window().spectating;
            if self.sess.window().god_mode && !watching {
                self.sess.toggle_god(false);
            }
            if self.sess.window().show_stats && !watching {
                self.sess.toggle_tells(false);
            }
            let seats: Vec<usize> = (0..self.sess.window().g.players.len()).filter(|&s| self.sess.window().seat_god_on(s)).collect();
            for s in seats {
                self.sess.set_seat_god(s, false);
            }
        }
        self.update_aid_board();
    }

    pub fn aid_report(&self) -> (Vec<String>, Vec<String>) {
        if self.aid_board.seats().is_empty() {
            return (vec![], vec![]);
        }
        let end = self.snap.hand_number.max(0) as u64;
        (self.aid_board.report_lines(end, "hands"), self.aid_board.timeline().into_iter().map(|l| l.text).collect())
    }
}

impl App {
    pub fn aids_ruled_off(&self) -> bool {
        match self.guest.as_ref().filter(|_| self.is_guest()) {
            Some(g) => g.t.view.aids_off == Some(true),
            None => self.sess_server_running() && self.sess.host().aids_off,
        }
    }

    pub fn aids_rule_shown(&self) -> i32 {
        let known = if self.guest.is_some() { self.guest.as_ref().is_some_and(|g| g.t.view.aids_off.is_some()) } else { self.sess_server_running() };
        if !known {
            0
        } else if self.aids_ruled_off() {
            2
        } else {
            1
        }
    }

    pub fn set_aids_off(&mut self, off: bool) {
        if self.guest.is_some() || !self.sess_server_running() {
            return;
        }
        self.sess.host_mut().set_aids_off(off);
        self.message = if off { "Aids are off for everyone at this table: God Mode and Show Tells.".into() } else { "Aids are allowed again at this table.".into() };
        self.update_aid_board();
    }

    pub(crate) fn obey_aids_rule(&mut self) {
        if !self.is_guest() || !self.aids_ruled_off() {
            return;
        }
        if self.god_on() {
            self.toggle_god();
        }
        if self.tells_on() {
            self.toggle_tells();
        }
    }
}
