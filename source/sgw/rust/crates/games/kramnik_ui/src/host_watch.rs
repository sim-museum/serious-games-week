// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::{Color, Mode, Over};
use serde_json::{json, Map, Value};

use crate::App;

const WAITING: &str = "Waiting for a player";
const SENT_AWAY: &str = "the host sent you away from the table";

fn colour_char(c: Color) -> char {
    if c == Color::W { 'w' } else { 'b' }
}

fn colour_word(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn fields(msg: &Map<String, Value>) -> Vec<(&str, Value)> {
    msg.iter().map(|(k, v)| (k.as_str(), v.clone())).collect()
}

impl App {
    pub fn host_watches(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.is_host && n.watch.host_watch)
    }

    pub fn seat_player(&self) -> Option<(u64, String)> {
        self.net.as_ref().and_then(|n| n.watch.relay.clone())
    }

    pub(crate) fn host_side_name(&self) -> String {
        match self.seat_player().filter(|_| self.host_watches()) {
            Some((_, name)) => name,
            None => self.net.as_ref().map(|n| n.my_name.clone()).unwrap_or_default(),
        }
    }

    pub(crate) fn host_watch_begin(&mut self) {
        let Some(n) = self.net.as_mut().filter(|n| n.is_host) else { return };
        n.watch.host_watch = true;
        n.link.want_seat_player(true);
        let seat = if n.host_colour == Color::W { 0 } else { 1 };
        if let Some(r) = n.room.as_mut() {
            r.set_member(seat, None);
            r.words.host_mark = String::new();
            r.host_watching = true;
            r.note = "You only watch: the first two players who join play.".into();
        }
        self.note = "You only watch: the first two players who join play.".into();
    }

    pub(crate) fn seat_guest_came(&mut self, id: u64, name: &str) {
        let free = self.host_watches() && self.seat_player().is_none() && self.net.as_ref().is_some_and(|n| n.room.is_some());
        if !free || !self.net.as_ref().is_some_and(|n| n.link.set_relay(id)) {
            let _ = self.watch_event(&kramnik::net::Event::Watcher(id, name.to_string()));
            return;
        }
        let Some(n) = self.net.as_mut() else { return };
        n.watch.relay = Some((id, name.to_string()));
        n.watch.relay_key.clear();
        n.watch.relay_rule = None;
        n.watch.relay_told = None;
        let seat = if n.host_colour == Color::W { 0 } else { 1 };
        let guest_ready = n.room.as_ref().and_then(|r| r.who[1 - seat].as_ref()).is_some_and(|m| m.ready);
        if let Some(r) = n.room.as_mut() {
            r.joined(seat, name, None);
        }
        if !self.peer_colour.is_empty() {
            n.link.send_relay(&[("t", json!("pc")), ("pc", json!(self.peer_colour))]);
        }
        let colour = n.host_colour;
        self.host_watch_sync();
        if guest_ready {
            if let Some(n) = self.net.as_ref() {
                n.link.send_relay(&[("t", json!("ready")), ("on", json!(true))]);
            }
        }
        self.chat_log_to(id);
        self.table_line(format!("{name} joined and plays {}.", colour_word(colour)));
        self.note = format!("{name} joined and plays the host's seat ({}); you only watch.", colour_word(colour));
    }

    pub(crate) fn host_watch_sync(&mut self) {
        if !self.host_watches() {
            return;
        }
        let sides = self.table_sides();
        let off = self.aids_rule_off;
        let Some(n) = self.net.as_mut() else { return };
        let Some((_, seat_name)) = n.watch.relay.clone() else { return };
        let peer = if n.connected { n.link.peer_name() } else { WAITING.to_string() };
        if n.room.is_some() {
            let key = format!("{peer}|{seat_name}|{sides:?}|{:?}", n.host_colour);
            if n.watch.relay_key != key {
                n.watch.relay_key = key;
                let (kind, args) = crate::clock::kind_args(sides[0]);
                let b = (sides[0] != sides[1]).then(|| crate::clock::kind_args(sides[1]));
                let black = b.as_ref().map(|(k, a)| (*k, a.as_slice()));
                n.link.send_relay(&n.link.room_message(Some(&peer), colour_char(n.host_colour), kind, &args, black));
                n.room_sent_clear();
            }
        }
        if n.watch.relay_rule != Some(off) {
            n.watch.relay_rule = Some(off);
            n.link.send_relay(&[("t", json!("aid_rule")), ("off", json!(off))]);
        }
        let names = n.watch.names.clone();
        if n.watch.relay_told.as_ref() != Some(&names) {
            let aids: Vec<Value> = n.watch.aids.iter().map(|a| json!([a.1, a.2])).collect();
            n.link.send_relay(&[("t", json!("watchers")), ("names", json!(names)), ("aids", json!(aids))]);
            n.watch.relay_told = Some(names);
        }
    }

    pub(crate) fn host_watch_peer_sees(&self) -> Option<String> {
        if !self.host_watches() {
            return None;
        }
        Some(self.seat_player().map_or_else(|| WAITING.to_string(), |p| p.1))
    }

    pub(crate) fn host_watch_start(&self, colour: Color, kind: &str, args: &[i64], black: Option<(&str, &[i64])>) {
        let Some(n) = self.net.as_ref().filter(|_| self.host_watches()) else { return };
        let peer = n.link.peer_name();
        n.link.send_relay(&n.link.start_message(Some(&peer), colour_char(colour), kind, args, black));
    }

    pub(crate) fn relay_event(&mut self, id: u64, msg: &Value) {
        let Some(m) = msg.as_object().cloned() else { return };
        if self.seat_player().is_none_or(|p| p.0 != id) {
            return;
        }
        let t = m.get("t").and_then(Value::as_str).unwrap_or("").to_string();
        let name = self.seat_player().map(|p| p.1).unwrap_or_default();
        let forward = |a: &App| {
            if let Some(n) = a.net.as_ref().filter(|n| n.connected) {
                n.link.send(&fields(&m));
            }
        };
        let in_game = self.game.mode == Mode::Net && self.game.over.is_none() && self.net.as_ref().is_some_and(|n| n.room.is_none());
        match t.as_str() {
            "ready" => {
                let on = m.get("on").and_then(Value::as_bool).unwrap_or(false);
                if let Some(n) = self.net.as_mut() {
                    let seat = if n.host_colour == Color::W { 0 } else { 1 };
                    if let Some(r) = n.room.as_mut() {
                        r.ready_from(seat, on);
                    }
                }
                forward(self);
                self.room_maybe_start();
            }
            "move" if in_game => self.seat_player_move(&m),
            "draw_offer" if in_game => {
                forward(self);
                self.note = format!("{name} offers a draw.");
            }
            "draw_accept" | "draw_decline" if in_game => {
                forward(self);
                if t == "draw_accept" {
                    self.game.over = Some(Over::Draw { reason: "by agreement" });
                    let now = self.now();
                    self.clock.stop(now);
                } else {
                    self.note = format!("{name} declines the draw: play on.");
                }
            }
            "resign" if in_game => {
                forward(self);
                self.game.over = Some(Over::Resign { winner: self.game.human.opp() });
                let now = self.now();
                self.clock.stop(now);
                self.note = format!("{name} resigns.");
            }
            "timeout" if in_game => {
                forward(self);
                if self.clock.timed() {
                    let c = if self.game.human == Color::W { 0 } else { 1 };
                    let now = self.now();
                    self.clock.set_left(c, 0.0, now);
                    self.flag_fell(c, now);
                }
            }
            "aids" => {
                forward(self);
                let ids: Vec<String> = m.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
                if let Some(n) = self.net.as_mut() {
                    n.watch.relay_aids = iq_common::aids::clean(ids.iter().map(|s| s.as_str())).into_iter().collect();
                }
            }
            "pc" => {
                forward(self);
                let c: String = m.get("pc").and_then(Value::as_str).unwrap_or("").chars().take(12).collect();
                if let Some(n) = self.net.as_mut() {
                    n.watch.relay_colour = c;
                }
            }
            "chat" => {
                let text = crate::netplay::chat_clean(m.get("text").and_then(Value::as_str).unwrap_or(""));
                if text.is_empty() {
                    return;
                }
                let Some(n) = self.net.as_mut() else { return };
                let line = [("t", json!("chat")), ("text", json!(text)), ("from", json!(name)), ("watching", json!(false))];
                if n.connected {
                    n.link.send(&line);
                }
                n.link.send_watchers(&line);
                self.chat_line_only(crate::netplay::chat_line_of(&name, false, &text));
            }
            _ => {}
        }
    }

    fn seat_player_move(&mut self, m: &Map<String, Value>) {
        let ply = m.get("ply").and_then(|p| p.as_i64().or_else(|| p.as_f64().map(|f| f as i64))).unwrap_or(-1);
        let san = m.get("san").and_then(Value::as_str).unwrap_or("").to_string();
        let ok = ply == self.game.history.len() as i64 && self.game.turn == self.game.human;
        let mv = if ok { self.game.move_from_san(&san) } else { None };
        let Some(mv) = mv else {
            if let Some(n) = self.net.as_ref() {
                n.link.send_relay(&[("t", json!("refused")), ("why", json!(format!("The move {san} could not be played on the table's board.")))]);
            }
            return;
        };
        if let Some(n) = self.net.as_ref().filter(|n| n.connected) {
            n.link.send(&fields(m));
        }
        self.review = None;
        let clock = m.get("clock").and_then(Value::as_f64).filter(|v| v.is_finite() && *v >= 0.0);
        let mover = if self.game.turn == Color::W { 0 } else { 1 };
        let now = self.now();
        if let Some(ms) = clock {
            self.clock.set_left(mover, ms + 1.0, now);
        }
        self.play_inner(mv, true);
        if let Some(ms) = clock {
            let now = self.now();
            self.clock.set_left(mover, ms, now);
        }
    }

    pub(crate) fn seat_player_went(&mut self, id: u64, name: &str) -> bool {
        if self.seat_player().is_none_or(|p| p.0 != id) {
            return false;
        }
        let Some(n) = self.net.as_mut() else { return false };
        n.watch.relay = None;
        let _ = n.link.set_relay(0);
        let seat = if n.host_colour == Color::W { 0 } else { 1 };
        if let Some(r) = n.room.as_mut() {
            r.set_member(seat, None);
            n.room_sent_clear();
            self.table_line(format!("{name} left the table."));
            self.note = format!("{name} left: the seat waits for another player.");
            return true;
        }
        self.player_left_game(name, self.game.human);
        true
    }

    pub(crate) fn host_watch_peer_left(&mut self, why: &str) -> bool {
        if !self.host_watches() {
            return false;
        }
        let in_game = self.game.mode == Mode::Net && self.game.over.is_none() && self.net.as_ref().is_some_and(|n| n.room.is_none());
        if !in_game {
            return false;
        }
        if let Some(n) = self.net.as_mut() {
            n.connected = false;
        }
        let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
        self.chat_line_only(why.to_string());
        self.player_left_game(&peer, self.game.human.opp());
        true
    }

    fn player_left_game(&mut self, name: &str, c: Color) {
        if self.game.mode != Mode::Net || self.game.over.is_some() {
            self.note = format!("{name} left the table.");
            return;
        }
        let winner = c.opp();
        self.game.over = Some(Over::Resign { winner });
        let now = self.now();
        self.clock.stop(now);
        if let Some(n) = self.net.as_ref() {
            let m = [("t", json!("resign"))];
            if c == self.game.human {
                n.link.send(&m);
            } else {
                n.link.send_relay(&m);
            }
        }
        let won = if winner == self.game.human { self.host_side_name() } else { self.peer_name() };
        let line = format!("{name} ({}) left the game: {won} ({}) wins.", colour_word(c), colour_word(winner));
        self.table_line(line.clone());
        self.note = line;
    }

    pub fn room_kick(&mut self, row: usize) -> bool {
        let Some(target) = self.net.as_ref().and_then(|n| n.room.as_ref()).and_then(|r| r.kick_target(row)) else { return false };
        let Some(n) = self.net.as_ref().filter(|n| n.is_host) else { return false };
        let name = match &target {
            iq_lobby::KickTarget::Seat(s) => n.room.as_ref().and_then(|r| r.who.get(*s).cloned().flatten()).map(|m| m.name).unwrap_or_default(),
            iq_lobby::KickTarget::Watcher(id) => n.link.watcher_list().into_iter().find(|w| w.0 == *id).map(|w| w.1).unwrap_or_default(),
        };
        let host_seat = if n.host_colour == Color::W { 0 } else { 1 };
        let done = match target {
            iq_lobby::KickTarget::Seat(s) if s == host_seat => match self.seat_player() {
                Some((id, _)) => n.link.drop_watcher(id, SENT_AWAY),
                None => false,
            },
            iq_lobby::KickTarget::Seat(_) => {
                n.link.drop_peer(SENT_AWAY);
                self.net_event(kramnik::net::Event::Closed(format!("You sent {name} away")));
                true
            }
            iq_lobby::KickTarget::Watcher(id) => n.link.drop_watcher(id, SENT_AWAY),
        };
        if done {
            self.note = format!("You sent {name} away from the table.");
        }
        done
    }
}
