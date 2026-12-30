// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::netplay::Message;
use go::sgf::{Colour, Move};
use serde_json::{json, Value};

use crate::App;

fn fields(msg: &Message) -> Vec<(&str, Value)> {
    msg.iter().map(|(k, v)| (k.as_str(), v.clone())).collect()
}

impl App {
    pub fn host_watches(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.link.is_host && n.watch.host_watch)
    }

    pub fn seat_player(&self) -> Option<(u64, String)> {
        self.net.as_ref().and_then(|n| n.watch.relay.clone())
    }

    pub(crate) fn host_watch_room(&mut self) {
        let seat = self.room.as_ref().and_then(|r| r.host_seat).unwrap_or(0);
        if let Some(r) = self.room.as_mut() {
            r.set_member(seat, None);
            r.words.host_mark = String::new();
            r.host_watching = true;
            r.note = "You only watch: the first two players who join play.".into();
        }
    }

    pub(crate) fn seat_player_came(&mut self, id: u64, name: &str, asked: bool) -> bool {
        if !self.host_watches() || asked || self.seat_player().is_some() {
            return false;
        }
        if self.vacant().is_some() {
            return self.vacant_seat_taken(id, name);
        }
        let Some(n) = self.net.as_mut() else { return false };
        if !n.link.set_relay(id) {
            return false;
        }
        n.watch.relay = Some((id, name.to_string()));
        n.watch.names = n.link.watcher_list().into_iter().filter(|w| w.0 != id).map(|w| w.1).collect();
        n.watch.tell_again();
        let seat = self.room.as_ref().and_then(|r| r.host_seat).unwrap_or(0);
        if let Some(r) = self.room.as_mut() {
            let _ = r.watcher_left(id);
            r.joined(seat, name, None);
        }
        self.room_send(false);
        self.net_status(format!("{name} joined and plays the host's seat (you only watch)."), false);
        true
    }

    pub(crate) fn seat_player_went(&mut self, id: u64) -> bool {
        if self.seat_player().is_none_or(|(s, _)| s != id) {
            return false;
        }
        let name = self.seat_player().map(|p| p.1).unwrap_or_default();
        if let Some(n) = self.net.as_mut() {
            n.watch.relay = None;
            let _ = n.link.set_relay(0);
        }
        if self.host_watch_player_left(false, &name) {
            return true;
        }
        let seat = self.room.as_ref().and_then(|r| r.host_seat).unwrap_or(0);
        if let Some(r) = self.room.as_mut() {
            r.set_member(seat, None);
        }
        self.room_send(false);
        self.net_status(format!("{name} left the table."), false);
        true
    }

    pub(crate) fn room_send_seat_player(&self) {
        let Some(r) = self.room.as_ref().filter(|r| r.is_host) else { return };
        let Some(n) = self.net.as_ref().filter(|n| n.watch.relay.is_some()) else { return };
        let other = 1 - r.host_seat.unwrap_or(0);
        let (name, ready) = r.who.get(other).and_then(|m| m.as_ref()).map_or(("Waiting for a player".to_string(), false), |m| (m.name.clone(), m.ready));
        n.link.send_relay(&[
            ("t", json!("room")),
            ("name", json!(name)),
            ("seat", json!(other)),
            ("pc", json!(self.peer_colour)),
            ("ready", json!(ready)),
            ("settings", json!(r.settings)),
            ("unready", json!(false)),
            ("build", json!(n.link.build())),
        ]);
    }

    pub(crate) fn start_seat_player(&self, start: &[(&str, Value)], host_colour: Colour) {
        let Some(n) = self.net.as_ref() else { return };
        let other = n.link.peer_name();
        let mut f: Vec<(&str, Value)> = start.iter().filter(|(k, _)| !matches!(*k, "you" | "name" | "opponent")).cloned().collect();
        f.push(("you", json!(host_colour.str())));
        f.push(("name", json!(other)));
        f.push(("opponent", json!(other)));
        n.link.send_relay(&f);
    }

    pub(crate) fn relay_from_peer(&self, msg: &Message) {
        let t = msg.get("t").and_then(|v| v.as_str()).unwrap_or("");
        if !self.host_watches() || !matches!(t, "move" | "pause" | "resign" | "timeout" | "aids" | "ready") {
            return;
        }
        if let Some(n) = self.net.as_ref() {
            n.link.send_relay(&fields(msg));
        }
    }

    pub(crate) fn relay_from_seat(&mut self, msg: &Message) {
        let Some(inner) = msg.get("msg").and_then(|v| v.as_object()).cloned() else { return };
        let t = inner.get("t").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let name = self.seat_player().map(|p| p.1).unwrap_or_default();
        let forward = |a: &App| {
            if let Some(n) = a.net.as_ref() {
                n.link.send(&fields(&inner));
            }
        };
        match t.as_str() {
            "ready" => {
                let on = inner.get("on").and_then(|v| v.as_bool()).unwrap_or(false);
                let seat = self.room.as_ref().and_then(|r| r.host_seat).unwrap_or(0);
                if let Some(r) = self.room.as_mut() {
                    r.ready_from(seat, on);
                }
                forward(self);
                self.room_maybe_start();
            }
            "move" => self.seat_player_move(&inner),
            "pause" => {
                self.timer.paused = inner.get("on").and_then(|v| v.as_bool()).unwrap_or(true);
                forward(self);
            }
            "resign" if self.net_in_game() => {
                let tip = self.net.as_ref().map_or(0, |n| n.tip);
                let me = self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B);
                self.game.end_states.insert(tip, format!("{}+R", me.opponent().str()));
                forward(self);
                self.net_status(format!("{name} resigns."), false);
            }
            "timeout" if self.net_in_game() => {
                let tip = self.net.as_ref().map_or(0, |n| n.tip);
                let me = self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B);
                if !self.game.end_states.contains_key(&tip) {
                    self.game.end_states.insert(tip, format!("{}+T", me.str()));
                }
                self.timer.paused = true;
                forward(self);
            }
            "aids" => forward(self),
            "chat" => {
                let Some(text) = inner.get("text").and_then(|v| v.as_str()).and_then(iq_ui::chat::clean) else { return };
                let Some(n) = self.net.as_ref() else { return };
                let line = [("t", json!("chat")), ("text", json!(text)), ("name", json!(name))];
                n.link.send(&line);
                n.link.send_watchers(&line);
                let shown = self.chat.log.push(&name, &text);
                self.net_status(shown, false);
            }
            _ => {}
        }
    }

    fn seat_player_move(&mut self, msg: &Message) {
        let Some(n) = &self.net else { return };
        let Some(me) = n.colour else { return };
        let (ply, tip) = (n.ply, n.tip);
        let num = msg.get("n").and_then(|v| v.as_i64());
        let gtp = msg.get("gtp").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let ok = num == Some(ply as i64)
            && self.game.tree.next_player(tip) == me
            && !self.game.end_states.contains_key(&tip)
            && Move::from_gtp(&gtp, me).is_some_and(|mv| self.game.set_current_node(tip).is_ok() && self.game.play(mv, false).is_ok());
        if !ok {
            if let Some(n) = self.net.as_ref() {
                n.link.send_relay(&[("t", json!("refused")), ("why", json!(format!("The move {gtp} could not be played on the table's board.")))]);
            }
            return;
        }
        let cur = self.game.current;
        if let Some(n) = self.net.as_mut() {
            n.tip = cur;
            n.ply += 1;
        }
        if let Some(c) = msg.get("clock").and_then(|v| v.as_array()) {
            let v: Vec<f64> = c.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
            self.timer.set_side_state(crate::play::idx(me), &v);
        }
        if let Some(n) = self.net.as_ref() {
            n.link.send(&fields(msg));
        }
        self.after_position_change_inner();
        self.note_game_end();
    }
}

#[derive(Clone, Debug)]
pub struct Vacant {
    pub peer: bool,
    pub name: String,
    pub colour: Colour,
    pub move_no: usize,
    pub at: String,
    pub sel: usize,
    pub waiting: bool,
}

pub const WAIT_TEXT: &str = "Wait for a new player (W)";
pub const END_TEXT: &str = "End the game (E)";

fn colour_word(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

impl App {
    pub fn vacant(&self) -> Option<&Vacant> {
        self.net.as_ref().and_then(|n| n.watch.vacant.as_ref())
    }

    pub fn vacant_prompt_up(&self) -> bool {
        self.vacant().is_some_and(|v| !v.waiting)
    }

    fn vacant_other(&self, v: &Vacant) -> String {
        if v.peer { self.seat_player().map(|p| p.1).unwrap_or_default() } else { self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default() }
    }

    fn table_say(&mut self, text: &str) {
        let Some(n) = self.net.as_ref() else { return };
        let me = if n.name.trim().is_empty() { self.my_name() } else { n.name.clone() };
        let line = [("t", json!("chat")), ("text", json!(text)), ("name", json!(me))];
        n.link.send(&line);
        n.link.send_relay(&line);
        n.link.send_watchers(&line);
        let shown = self.chat.log.push(&me, text);
        self.net_status(shown, false);
    }

    fn vacant_pause(&self, on: bool) {
        let Some(n) = self.net.as_ref() else { return };
        let m = [("t", json!("pause")), ("on", json!(on))];
        n.link.send(&m);
        n.link.send_relay(&m);
    }

    pub(crate) fn host_watch_player_left(&mut self, peer: bool, name: &str) -> bool {
        if !self.host_watches() || !self.net_game_on() {
            return false;
        }
        let Some(n) = self.net.as_ref() else { return false };
        let Some(host_colour) = n.colour else { return false };
        if n.watch.vacant.is_some() {
            self.timer.paused = true;
            self.net_status(format!("{name} left too: nobody plays at this table now."), false);
            return true;
        }
        let [_, _, _, hh, mm, _] = iq_common::localtime::local_now();
        let v = Vacant {
            peer,
            name: if name.trim().is_empty() { "The other player".into() } else { name.trim().to_string() },
            colour: if peer { host_colour.opponent() } else { host_colour },
            move_no: n.ply + 1,
            at: format!("{hh:02}:{mm:02}"),
            sel: 0,
            waiting: false,
        };
        self.timer.paused = true;
        self.vacant_pause(true);
        let said = format!("{} ({}) left the table at move {}. The clocks are stopped while the host decides.", v.name, colour_word(v.colour), v.move_no);
        if let Some(n) = self.net.as_mut() {
            n.watch.vacant = Some(v);
        }
        self.table_say(&said);
        true
    }

    pub fn vacant_view(&self) -> Option<(String, String, String, usize)> {
        let v = self.vacant().filter(|v| !v.waiting)?;
        let other = self.vacant_other(v);
        let title = format!("{} has left the game", v.name);
        let text = format!(
            "{} ({}) left at {}, at move {}. You only watch this table.\n\nWait for a new player: the game waits with the clocks stopped. The next person who joins to play takes {} from this position, with {}'s time.\n\nEnd the game: {} wins; the game ends as if {} had resigned.",
            v.name,
            colour_word(v.colour),
            v.at,
            v.move_no,
            colour_word(v.colour),
            v.name,
            if other.trim().is_empty() { "the other player".to_string() } else { other },
            v.name
        );
        let keys = if self.pad_prompts() { "D-pad left/right to move, A to press." } else { "Keys: Left / Right to move, Enter to press, W wait, E end the game." };
        Some((title, text, keys.to_string(), v.sel))
    }

    pub(crate) fn vacant_key(&mut self, text: &str) {
        match text {
            "w" | "W" => self.vacant_choose(0),
            "e" | "E" => self.vacant_choose(1),
            t => match iq_lobby::left::key_act(t) {
                iq_lobby::left::KeyAct::Move => self.vacant_move(),
                iq_lobby::left::KeyAct::Press => self.vacant_choose(self.vacant().map_or(0, |v| v.sel)),
                _ => {}
            },
        }
    }

    pub(crate) fn vacant_pad(&mut self, name: &str) {
        match iq_lobby::left::pad_act(name) {
            iq_lobby::left::KeyAct::Move => self.vacant_move(),
            iq_lobby::left::KeyAct::Press => self.vacant_choose(self.vacant().map_or(0, |v| v.sel)),
            _ => {}
        }
    }

    fn vacant_move(&mut self) {
        if let Some(v) = self.net.as_mut().and_then(|n| n.watch.vacant.as_mut()) {
            v.sel = 1 - v.sel.min(1);
        }
    }

    pub fn vacant_choose(&mut self, i: usize) {
        if !self.vacant_prompt_up() {
            return;
        }
        let Some(v) = self.vacant().cloned() else { return };
        if i == 0 {
            if let Some(x) = self.net.as_mut().and_then(|n| n.watch.vacant.as_mut()) {
                x.waiting = true;
            }
            self.table_say(&format!("The game waits for a new player to take {} at move {}.", colour_word(v.colour), v.move_no));
            return;
        }
        let tip = self.net.as_ref().map_or(0, |n| n.tip);
        let winner = v.colour.opponent();
        self.game.end_states.insert(tip, format!("{}+R", winner.str()));
        if tip < self.game.tree.nodes.len() {
            let node = &mut self.game.tree.nodes[tip];
            let note = format!("{} left at move {}; the game ended there.", v.name, v.move_no);
            node.note = if node.note.trim().is_empty() { note } else { format!("{}\n{note}", node.note.trim_end()) };
        }
        let other = self.vacant_other(&v);
        self.table_say(&format!("{} left: the host ended the game. {} wins ({}+R).", v.name, if other.trim().is_empty() { colour_word(winner).to_string() } else { other }, winner.str()));
        if let Some(n) = self.net.as_mut() {
            n.watch.vacant = None;
        }
        if let Some(n) = self.net.as_ref() {
            let m = [("t", json!("resign"))];
            if v.peer { n.link.send_relay(&m) } else { n.link.send(&m) };
        }
        self.after_position_change_inner();
        self.note_game_end();
    }

    fn resume_fields(&self, you: Colour, opponent: &str) -> Vec<(&'static str, Value)> {
        let Some(n) = self.net.as_ref() else { return vec![] };
        let ts = crate::net::TableSettings::from_cfg(self.clock_cfg());
        let line = self.game.tree.nodes_from_root(n.tip);
        let moves: Vec<String> = line.iter().skip(1).filter_map(|&id| self.game.tree.single_move(id).ok().flatten().map(|m| m.gtp())).collect();
        let root = self.game.tree.node(0);
        let prop = |k: &str| root.properties.get(k).and_then(|v| v.first()).cloned().unwrap_or_default();
        let size = match self.game.board_size() {
            Ok((x, y)) if x == y => x.to_string(),
            Ok((x, y)) => format!("{x}:{y}"),
            Err(_) => "19".into(),
        };
        let overtime = match ts.canadian {
            Some((stones, minutes)) => json!(["canadian", stones, minutes]),
            None => json!(["byoyomi"]),
        };
        let host_name = if n.name.is_empty() { "Host".to_string() } else { n.name.clone() };
        vec![
            ("t", json!("resume")),
            ("name", json!(host_name)),
            ("pc", json!(self.seat_colour)),
            ("you", json!(you.str())),
            ("opponent", json!(opponent)),
            ("size", json!(size)),
            ("komi", json!(self.game.komi())),
            ("rules", json!(prop("RU"))),
            ("handicap", json!(prop("HA").parse::<i64>().unwrap_or(0))),
            ("clock", json!([ts.main_time, ts.byo_length, ts.byo_periods])),
            ("overtime", overtime),
            ("time_handicap", ts.time_handicap_json()),
            ("moves", json!(moves)),
            ("timer", json!([self.timer.side_state(0), self.timer.side_state(1)])),
            ("build", json!(n.link.build())),
        ]
    }

    fn vacant_filled(&mut self, v: &Vacant, name: &str) {
        if let Some(n) = self.net.as_mut() {
            n.watch.vacant = None;
        }
        let tip = self.net.as_ref().map_or(0, |n| n.tip);
        if tip < self.game.tree.nodes.len() {
            let node = &mut self.game.tree.nodes[tip];
            let note = format!("{} left at move {}; {name} played {} from there.", v.name, v.move_no, colour_word(v.colour));
            node.note = if node.note.trim().is_empty() { note } else { format!("{}\n{note}", node.note.trim_end()) };
        }
        self.timer.paused = false;
        self.vacant_pause(false);
        self.table_say(&format!("{name} takes {} from move {}: the game goes on.", colour_word(v.colour), v.move_no));
    }

    pub(crate) fn host_watch_rejoin(&mut self, msg: &Message) -> bool {
        let Some(v) = self.vacant().filter(|v| v.peer).cloned() else { return false };
        let Some(n) = self.net.as_ref() else { return false };
        if !v.waiting {
            n.link.drop_peer("The host has not decided yet whether this game waits for a new player. Try again in a moment.");
            return true;
        }
        let name: String = msg.get("name").and_then(|v| v.as_str()).unwrap_or("Guest").trim().chars().take(24).collect();
        let seat = self.seat_player().map(|p| p.1).unwrap_or_default();
        let f = self.resume_fields(v.colour, &seat);
        if let Some(n) = self.net.as_ref() {
            n.link.send(&f);
        }
        self.vacant_filled(&v, &name);
        true
    }

    fn vacant_seat_taken(&mut self, id: u64, name: &str) -> bool {
        let Some(v) = self.vacant().filter(|v| !v.peer && v.waiting).cloned() else { return false };
        let Some(n) = self.net.as_mut() else { return false };
        if !n.link.set_relay(id) {
            return false;
        }
        n.watch.relay = Some((id, name.to_string()));
        n.watch.names = n.link.watcher_list().into_iter().filter(|w| w.0 != id).map(|w| w.1).collect();
        n.watch.tell_again();
        let peer = n.link.peer_name();
        let f = self.resume_fields(v.colour, &peer);
        if let Some(n) = self.net.as_ref() {
            n.link.send_relay(&f);
        }
        self.vacant_filled(&v, name);
        true
    }
}
