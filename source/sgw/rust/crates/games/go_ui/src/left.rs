// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use go::sgf::{Colour, Move};
use iq_lobby::left::{self, KeyAct, Leaving, Left, Offer};
use serde_json::{json, Value};

use crate::App;

fn colour_word(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

impl App {
    pub fn net_game_on(&self) -> bool {
        self.room.is_none() && self.net_in_game() && !self.net_game_over() && !self.together_local()
    }

    fn together_local(&self) -> bool {
        self.couch()
    }

    pub fn left_prompt_up(&self) -> bool {
        self.left.as_ref().is_some_and(|l| l.prompt_up()) || self.vacant_prompt_up()
    }

    pub fn left_buttons(&self) -> (String, String) {
        if self.vacant_prompt_up() {
            return (crate::host_watch::WAIT_TEXT.into(), crate::host_watch::END_TEXT.into());
        }
        left::button_texts()
    }

    fn left_who(&self, lost: bool) -> Left {
        let [_, _, _, hh, mm, _] = iq_common::localtime::local_now();
        let n = self.net.as_ref();
        let me = n.and_then(|n| n.colour).unwrap_or(Colour::B);
        Left {
            name: n.map(|n| n.link.peer_name()).unwrap_or_default(),
            colour: colour_word(me.opponent()).into(),
            at: format!("{hh:02}:{mm:02}"),
            move_no: n.map_or(0, |n| n.ply) + 1,
            host: n.is_some_and(|n| !n.link.is_host),
            lost,
        }
    }

    pub(crate) fn left_closed(&mut self) -> bool {
        if self.left.is_some() {
            return true;
        }
        if !self.net_game_on() {
            return false;
        }
        self.timer.paused = true;
        let l = Leaving::now(self.left_who(false));
        let t = format!("{}.", left::prompt_text(&self.left_offer(&l.left)).0);
        self.left = Some(l);
        self.net_status(t, false);
        true
    }

    pub(crate) fn left_lost(&mut self) -> bool {
        if self.left.is_some() {
            return true;
        }
        if !self.net_game_on() {
            return false;
        }
        self.timer.paused = true;
        let guest = self.net.as_ref().is_some_and(|n| !n.link.is_host);
        let l = Leaving::lost(self.left_who(true), guest);
        let t = l.waiting_text(Instant::now());
        self.left = Some(l);
        self.net_status(t, false);
        true
    }

    pub(crate) fn left_step(&mut self) -> bool {
        let now = Instant::now();
        let Some(l) = self.left.as_mut() else { return false };
        if l.expire(now) {
            let o = self.left_offer(&self.left.as_ref().unwrap().left);
            self.net_status(format!("{}.", left::prompt_text(&o).0), false);
            return true;
        }
        if !l.waiting() {
            return false;
        }
        if l.next_try.is_some_and(|t| now >= t) {
            l.next_try = Some(now + Duration::from_secs(1));
            if let Some(n) = self.net.as_mut().filter(|n| !n.link.is_host && !n.link.connected()) {
                if let Some((h, p)) = n.addr.clone() {
                    let _ = n.link.join(&h, p, Duration::from_millis(500));
                }
            }
        }
        let t = self.left.as_ref().unwrap().waiting_text(now);
        if t != self.status {
            self.say(t, false);
            return true;
        }
        false
    }

    pub(crate) fn left_rejoin(&mut self, msg: &Value) -> bool {
        let Some(l) = self.left.as_ref() else { return false };
        let Some(n) = self.net.as_ref().filter(|n| n.link.is_host) else { return false };
        let name = msg.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if name != l.left.name.trim() {
            n.link.drop_peer(&format!("This game is waiting for {} to come back.", l.left.who()));
            return true;
        }
        let Some(me) = n.colour else { return false };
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
        let handicap = prop("HA").parse::<i64>().unwrap_or(0);
        let overtime = match ts.canadian {
            Some((stones, minutes)) => json!(["canadian", stones, minutes]),
            None => json!(["byoyomi"]),
        };
        let host_name = if n.name.is_empty() { "Host".to_string() } else { n.name.clone() };
        n.link.send(&[
            ("t", json!("resume")),
            ("name", json!(host_name)),
            ("pc", json!(self.seat_colour)),
            ("you", json!(me.opponent().str())),
            ("size", json!(size)),
            ("komi", json!(self.game.komi())),
            ("rules", json!(prop("RU"))),
            ("handicap", json!(handicap)),
            ("clock", json!([ts.main_time, ts.byo_length, ts.byo_periods])),
            ("overtime", overtime),
            ("time_handicap", ts.time_handicap_json()),
            ("moves", json!(moves)),
            ("timer", json!([self.timer.side_state(0), self.timer.side_state(1)])),
            ("build", json!(n.link.build())),
        ]);
        self.left_resumed();
        true
    }

    fn left_resumed(&mut self) {
        let who = self.left.take().map(|l| l.left.who()).unwrap_or_default();
        self.timer.paused = false;
        if let Some(n) = self.net.as_mut() {
            n.sent_aids = None;
        }
        let ply = self.net.as_ref().map_or(0, |n| n.ply);
        self.net_status(format!("{who} is back: the game goes on from move {}.", ply + 1), false);
    }

    pub(crate) fn left_resume_from_host(&mut self, msg: &go::netplay::Message) {
        let you = if msg.get("you").and_then(|v| v.as_str()) == Some("W") { Colour::W } else { Colour::B };
        let moves: Vec<String> = msg.get("moves").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|m| m.as_str().map(String::from)).collect()).unwrap_or_default();
        let same = self.net.as_ref().is_some_and(|n| n.colour == Some(you) && n.ply == moves.len());
        if !same {
            let mut start = msg.clone();
            start.insert("t".into(), json!("start"));
            self.net_message(start);
            for gtp in &moves {
                let Some(tip) = self.net.as_ref().map(|n| n.tip) else { return };
                let next = self.game.tree.next_player(tip);
                let ok = Move::from_gtp(gtp, next).is_some_and(|mv| self.game.set_current_node(tip).is_ok() && self.game.play(mv, false).is_ok());
                if !ok {
                    break;
                }
                let cur = self.game.current;
                if let Some(n) = self.net.as_mut() {
                    n.tip = cur;
                    n.ply += 1;
                }
            }
            self.after_position_change_inner();
        }
        if let Some(t) = msg.get("timer").and_then(|v| v.as_array()) {
            for (i, side) in t.iter().take(2).enumerate() {
                let v: Vec<f64> = side.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect()).unwrap_or_default();
                self.timer.set_side_state(i, &v);
            }
        }
        self.room = None;
        if self.left.is_none() {
            let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
            self.left = Some(Leaving::now(Left { name: peer, ..Default::default() }));
        }
        self.left_resumed();
    }

    fn left_computer(&self) -> (String, String) {
        let spec = crate::single::SingleSpec::from_cfg(&self.cfg);
        let s = spec.ai;
        let rank = go::ai::ai_rank_estimation(&s, &self.ai_settings(&s)).ok();
        let words = format!("the computer ({}, about {}), your usual computer opponent,", Self::strategy_label(&s), crate::play::rank_label(rank));
        (s, words)
    }

    fn left_offer(&self, l: &Left) -> Offer {
        let (_, computer) = self.left_computer();
        let root = self.game.tree.node(0);
        let rules = root.properties.get("RU").and_then(|v| v.first()).cloned().unwrap_or_else(|| "japanese".into());
        let mut rules_w = rules.clone();
        if let Some(f) = rules_w.get(0..1) {
            rules_w = f.to_uppercase() + &rules_w[1..];
        }
        let size = match self.game.board_size() {
            Ok((x, y)) => format!("{x} x {y}"),
            Err(_) => "19 x 19".into(),
        };
        Offer {
            left: l.clone(),
            computer,
            board: format!("the same {size} board, komi {}, {rules_w} rules", self.game.komi()),
            clocks: format!("The clocks stopped when {} left and go on from where they stood, with the table's clock settings: the computer has {}'s time.", l.who(), l.who()),
            rated: "Network Go games are not rated, and this one stays so.".into(),
            quit: "Quit to the menu: this game ends here and is saved as it stands (SGF and PDF); the lobby opens.".into(),
        }
    }

    pub fn left_view(&self) -> Option<(String, String, String, usize)> {
        if let Some(v) = self.vacant_view() {
            return Some(v);
        }
        let l = self.left.as_ref().filter(|l| l.prompt_up())?;
        let (title, text) = left::prompt_text(&self.left_offer(&l.left));
        Some((title, text, left::keys_line(self.pad_prompts()), l.sel))
    }

    pub fn left_key(&mut self, text: &str) {
        if self.vacant_prompt_up() {
            return self.vacant_key(text);
        }
        match left::key_act(text) {
            KeyAct::Move => self.left_move(),
            KeyAct::Press => self.left_press(),
            KeyAct::Continue => self.left_choose(0),
            KeyAct::Quit => self.left_choose(1),
            KeyAct::Nothing => {}
        }
    }

    pub fn left_pad(&mut self, name: &str) {
        if self.vacant_prompt_up() {
            return self.vacant_pad(name);
        }
        match left::pad_act(name) {
            KeyAct::Move => self.left_move(),
            KeyAct::Press => self.left_press(),
            _ => {}
        }
    }

    fn left_move(&mut self) {
        if let Some(l) = self.left.as_mut() {
            l.sel = 1 - l.sel.min(1);
        }
    }

    fn left_press(&mut self) {
        let sel = self.left.as_ref().map_or(0, |l| l.sel);
        self.left_choose(sel);
    }

    pub fn left_choose(&mut self, i: usize) {
        if self.vacant_prompt_up() {
            return self.vacant_choose(i);
        }
        if !self.left_prompt_up() {
            return;
        }
        if i == 0 { self.left_continue() } else { self.left_quit() }
    }

    fn left_continue(&mut self) {
        let Some(l) = self.left.take() else { return };
        let Some((me, tip, clock)) = self.net.as_ref().and_then(|n| n.colour.map(|c| (c, n.tip, n.clock_cfg.clone()))) else { return };
        let note = l.left.record_note();
        self.update_aid_board();
        self.aid_board.remove_seat(crate::table_aids::key(me.opponent()));
        let (strategy, words) = self.left_computer();
        let table = format!(
            "{} {} Then the computer ({}) played {} (a computer player uses no aids). Network Go games are not rated.",
            self.table_line(),
            l.left.line(),
            Self::strategy_label(&strategy),
            colour_word(me.opponent())
        );
        if tip < self.game.tree.nodes.len() {
            let n = &mut self.game.tree.nodes[tip];
            n.note = if n.note.trim().is_empty() { format!("{note}.") } else { format!("{}\n{note}.", n.note.trim_end()) };
        }
        self.annot_left(table);
        self.left_clock = clock;
        if let Some(mut n) = self.net.take() {
            n.link.close();
        }
        self.room = None;
        let _ = self.game.set_current_node(tip);
        let strategy = self.single_strategy(&strategy);
        {
            let p = &mut self.players[crate::play::idx(me)];
            p.ai = false;
            p.teaching = false;
            let it = &mut self.players[crate::play::idx(me.opponent())];
            it.ai = true;
            it.teaching = false;
            it.strategy = strategy;
        }
        self.timer.paused = false;
        self.say(format!("You play on against {} playing {} from move {}.", words.trim_end_matches(','), colour_word(me.opponent()), l.left.move_no), false);
        self.after_player_change();
    }

    fn left_quit(&mut self) {
        let Some(l) = self.left.take() else { return };
        self.annotated_game_cut(&format!("{} {} at move {}", l.left.who(), if l.left.lost { "lost the connection" } else { "left" }, l.left.move_no));
        self.net_leave();
        self.open_lobby(None);
        self.say(format!("You left the table after {} left.", l.left.who()), false);
    }
}
