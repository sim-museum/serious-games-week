// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use iq_sgwplay::seats;
use poker::net::protocol::{make_player_colour, make_player_colours, parse_player_colours, Msg};

use crate::App;

const N: usize = 6;

impl App {
    pub fn player_labels(&self) -> Vec<(String, String)> {
        if self.player_name.trim().is_empty() {
            return vec![];
        }
        if self.guest.is_some() {
            return vec![(seats::window_label(&self.player_name, ""), self.seat_colour.clone())];
        }
        if !self.sess_server_running() {
            return vec![];
        }
        let mut v = vec![(seats::window_label(&self.player_name, ""), self.seat_colour.clone())];
        for (s, _, n) in &self.local_seats {
            v.push((seats::window_label(n, ""), self.table_colours.get(s).cloned().unwrap_or_default()));
        }
        v
    }

    pub fn window_title(&self) -> String {
        let l = self.player_labels();
        if l.is_empty() {
            "Poker".into()
        } else {
            format!("Poker - {}", l.into_iter().map(|(t, _)| t).collect::<Vec<_>>().join("   "))
        }
    }

    fn seat_of_slot(&self, slot: usize) -> usize {
        match self.guest.as_ref().and_then(|g| g.my_seat()) {
            Some(my) => (my + slot) % N,
            None => slot,
        }
    }

    pub fn slot_colour(&self, slot: usize) -> String {
        if self.player_name.trim().is_empty() {
            return String::new();
        }
        if slot == 0 && !self.seat_colour.is_empty() {
            return self.seat_colour.clone();
        }
        self.table_colours.get(&self.seat_of_slot(slot)).cloned().unwrap_or_default()
    }

    pub fn own_rows(&self) -> Vec<(String, String)> {
        if self.player_labels().is_empty() {
            return vec![];
        }
        let mut v = vec![(self.player_name.clone(), self.seat_colour.clone())];
        if self.guest.is_none() {
            v.extend(self.local_seats.iter().map(|(s, _, n)| (n.clone(), self.table_colours.get(s).cloned().unwrap_or_default())));
        }
        v.retain(|(n, c)| !n.is_empty() && seats::colour_rgb(c).is_some());
        v
    }

    pub fn own_row_colour(&self, name: &str) -> Option<(u8, u8, u8)> {
        self.own_rows().iter().find(|(n, _)| n == name).and_then(|(_, c)| seats::colour_rgb(c))
    }

    pub(crate) fn settle_colours(&mut self) -> bool {
        if !self.sess_server_running() {
            return false;
        }
        let chosen = std::mem::take(&mut self.sess.host_mut().colour_in);
        let mut people: Vec<usize> = vec![0];
        people.extend(self.local_seats.iter().map(|(s, _, _)| *s));
        people.extend(self.sess.window().network_seats.iter().copied());
        let before = self.table_colours.clone();
        self.table_colours.retain(|s, _| people.contains(s));
        for (seat, c) in &chosen {
            let taken: Vec<String> = self.table_colours.iter().filter(|(s, _)| *s != seat).map(|(_, c)| c.clone()).collect();
            let mine = seats::own_or_free_colour(c, &taken);
            if !mine.is_empty() {
                self.table_colours.insert(*seat, mine);
            }
        }
        if before != self.table_colours || !chosen.is_empty() {
            let m = make_player_colours(&self.table_colours);
            self.sess.host_mut().server.broadcast(&m);
            return true;
        }
        false
    }

    pub(crate) fn guest_send_colour(&mut self) {
        let pc = self.seat_colour.clone();
        if let Some(g) = self.guest.as_mut() {
            g.client.send(&make_player_colour(&pc));
        }
    }

    pub(crate) fn guest_colours(&mut self, m: &Msg) {
        let map: BTreeMap<usize, String> = parse_player_colours(m);
        if let Some(c) = self.guest.as_ref().and_then(|g| g.my_seat()).and_then(|my| map.get(&my)) {
            self.seat_colour = c.clone();
        }
        self.table_colours = map;
    }
}

pub fn slint_colour(key: &str) -> (bool, slint::Color) {
    match seats::colour_rgb(key) {
        Some((r, g, b)) => (true, slint::Color::from_rgb_u8(r, g, b)),
        None => (false, slint::Color::from_rgb_u8(0, 0, 0)),
    }
}
