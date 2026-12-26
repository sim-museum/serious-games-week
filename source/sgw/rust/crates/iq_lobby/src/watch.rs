// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::*;

pub const MAX_WATCHERS: usize = 8;

pub const ROWS_EACH: usize = 3;

pub const FULL: &str = "this game is full: 8 people are watching already";

pub const WATCHER_STATUS: &str = "You are watching: the players play, you see every move. Stop watching leaves at any time.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watcher {
    pub id: u64,
    pub name: String,
}

impl Room {
    pub fn watcher(game: &str, rule: StartRule, name: &str, seats: &[&str], connecting: &str) -> Room {
        let mut r = Room::guest(game, rule, name, seats, connecting);
        r.watching = true;
        r
    }

    pub fn watcher_joined(&mut self, id: u64, name: &str) -> Result<(), String> {
        if let Some(w) = self.watchers.iter_mut().find(|w| w.id == id) {
            w.name = name.to_string();
            return Ok(());
        }
        if self.watchers.len() >= MAX_WATCHERS {
            return Err(FULL.to_string());
        }
        self.watchers.push(Watcher { id, name: name.to_string() });
        Ok(())
    }

    pub fn watcher_left(&mut self, id: u64) -> Option<String> {
        let k = self.watchers.iter().position(|w| w.id == id)?;
        Some(self.watchers.remove(k).name)
    }

    pub fn set_watchers(&mut self, names: &[String]) {
        self.watchers = names.iter().take(MAX_WATCHERS).enumerate().map(|(i, n)| Watcher { id: i as u64, name: n.chars().take(24).collect() }).collect();
    }

    pub fn watcher_names(&self) -> Vec<String> {
        self.watchers.iter().map(|w| w.name.clone()).collect()
    }

    pub fn watching_text(&self) -> String {
        watching_text(self.watchers.len())
    }

    pub fn promote_watcher(&mut self, seat: usize) -> Option<Watcher> {
        if !self.is_host || self.started || self.closed || self.watchers.is_empty() || !self.who.get(seat).is_some_and(|w| w.is_none()) {
            return None;
        }
        let w = self.watchers.remove(0);
        self.joined(seat, &w.name, None);
        Some(w)
    }

    pub fn become_watcher(&mut self) {
        if let Some(i) = self.me.take().filter(|i| Some(*i) != self.host_seat) {
            if let Some(w) = self.who.get_mut(i) {
                *w = None;
            }
        }
        self.watching = true;
    }

    pub fn watch_said(&mut self, who: Vec<Option<Member>>, host_seat: usize, watchers: &[String]) {
        let mut who = who;
        who.resize(self.seats.len(), None);
        self.who = who;
        self.host_seat = Some(host_seat.min(self.seats.len().saturating_sub(1)));
        self.me = None;
        self.watching = true;
        self.connected = true;
        self.note.clear();
        self.set_watchers(watchers);
    }

    pub fn become_player(&mut self) {
        self.watching = false;
    }

    pub(crate) fn watcher_rows(&self) -> Vec<RowView> {
        if self.watchers.len() > ROWS_EACH {
            let mut mine = self.watching;
            let names: Vec<String> = self
                .watchers
                .iter()
                .map(|w| {
                    if mine && w.name == self.my_name {
                        mine = false;
                        format!("{} (you)", w.name)
                    } else {
                        w.name.clone()
                    }
                })
                .collect();
            let you = self.watching && names.iter().any(|n| n.ends_with(" (you)"));
            return vec![RowView {
                seat: "Watching".into(),
                who: names.join(", "),
                state: if you { RowState::You } else { RowState::Person },
                controller_ok: true,
                ..Default::default()
            }];
        }
        let mut mine = self.watching;
        self.watchers
            .iter()
            .map(|w| {
                let you = mine && w.name == self.my_name;
                if you {
                    mine = false;
                }
                RowView {
                    seat: "Watching".into(),
                    who: if you { format!("{} (you)", w.name) } else { w.name.clone() },
                    state: if you { RowState::You } else { RowState::Person },
                    controller_ok: true,
                    kick: self.may_kick(),
                    ..Default::default()
                }
            })
            .collect()
    }
}

pub fn watching_text(n: usize) -> String {
    if n == 0 { String::new() } else { format!("{n} watching") }
}
