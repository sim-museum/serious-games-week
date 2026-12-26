// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use iq_lobby::left::{self, KeyAct, Leaving, Left, Offer};
use kramnik::{Color, Game, Mode};

use crate::clock::{self, Clock};
use crate::App;

#[derive(Clone, Debug, PartialEq)]
pub struct LeftNote {
    pub ply: usize,
    pub note: String,
    pub table: String,
    pub peer: String,
}

fn colour_name(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

fn mmss(ms: f64) -> String {
    let s = (ms.max(0.0) / 1000.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl App {
    pub fn net_game_on(&self) -> bool {
        !self.child && !self.together.local_net && self.game.mode == Mode::Net && self.game.over.is_none() && self.net.as_ref().is_some_and(|n| n.room.is_none())
    }

    pub fn left_prompt_up(&self) -> bool {
        self.left.as_ref().is_some_and(|l| l.prompt_up())
    }

    fn left_who(&self, lost: bool) -> Left {
        let [_, _, _, hh, mm, _] = iq_common::localtime::local_now();
        Left {
            name: self.peer_name(),
            colour: colour_name(self.game.human.opp()).into(),
            at: format!("{hh:02}:{mm:02}"),
            move_no: self.game.history.len() / 2 + 1,
            host: self.net.as_ref().is_some_and(|n| !n.is_host),
            lost,
        }
    }

    fn left_stop_clock(&mut self) {
        if let Some(n) = self.net.as_mut() {
            n.connected = false;
        }
        let now = self.now();
        self.clock.stop(now);
        self.offer = None;
        self.pending.clear();
    }

    pub(crate) fn left_closed(&mut self) -> bool {
        if self.left.is_some() {
            return true;
        }
        if !self.net_game_on() {
            return false;
        }
        self.left_stop_clock();
        let l = Leaving::now(self.left_who(false));
        self.note = format!("{}.", left::prompt_text(&self.left_offer(&l.left)).0);
        self.left = Some(l);
        true
    }

    pub(crate) fn left_lost(&mut self) -> bool {
        if self.left.is_some() {
            return true;
        }
        if !self.net_game_on() {
            return false;
        }
        self.left_stop_clock();
        let guest = self.net.as_ref().is_some_and(|n| !n.is_host);
        let l = Leaving::lost(self.left_who(true), guest);
        self.note = l.waiting_text(Instant::now());
        self.left = Some(l);
        true
    }

    pub(crate) fn left_step(&mut self) -> bool {
        let now = Instant::now();
        let Some(l) = self.left.as_mut() else { return false };
        if l.expire(now) {
            let o = self.left_offer(&self.left.as_ref().unwrap().left);
            self.note = format!("{}.", left::prompt_text(&o).0);
            return true;
        }
        if !l.waiting() {
            return false;
        }
        if l.next_try.is_some_and(|t| now >= t) {
            l.next_try = Some(now + Duration::from_secs(1));
            if let Some(n) = self.net.as_mut().filter(|n| !n.is_host && !n.link.attached()) {
                if let Some((h, p)) = n.addr.clone() {
                    n.link.join(&h, p);
                }
            }
        }
        let t = self.left.as_ref().unwrap().waiting_text(now);
        let changed = t != self.note;
        self.note = t;
        changed
    }

    pub(crate) fn left_rejoin(&mut self, peer: &str) -> bool {
        let Some(l) = self.left.as_ref() else { return false };
        let Some(n) = self.net.as_ref().filter(|n| n.is_host) else { return false };
        if peer.trim() != l.left.name.trim() {
            n.link.drop_peer(&format!("This table is waiting for {} to come back.", l.left.who()));
            return true;
        }
        let sans: Vec<String> = self.game.history.iter().map(|h| h.san.clone()).collect();
        let (kind, args) = clock::kind_args(self.clock.sides[0]);
        let b = self.clock.handicap().then(|| clock::kind_args(self.clock.sides[1]));
        let (ms, moves) = self.clock.snapshot();
        let guest = if n.host_colour == Color::W { 'b' } else { 'w' };
        n.link.send_resume_sides(guest, &sans, kind, &args, b.as_ref().map(|(k, a)| (*k, a.as_slice())), ms, moves);
        self.left_resumed();
        true
    }

    fn left_resumed(&mut self) {
        let who = self.left.take().map(|l| l.left.who()).unwrap_or_default();
        let now = self.now();
        let turn = if self.game.turn == Color::W { 0 } else { 1 };
        self.clock.start(turn, now);
        if let Some(n) = self.net.as_mut() {
            n.connected = true;
            n.sent_aids = None;
            n.peer_clock = None;
        }
        self.note = format!("{who} is back: the game goes on from move {}.", self.game.history.len() / 2 + 1);
    }

    pub(crate) fn left_resume_from_host(&mut self, v: &serde_json::Value) {
        let colour = if v["you"].as_str() == Some("b") { Color::B } else { Color::W };
        let sans: Vec<String> = v["sans"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default();
        let ck: Vec<serde_json::Value> = v["clock"].as_array().cloned().unwrap_or_default();
        let kind = ck.first().and_then(|k| k.as_str()).unwrap_or("untimed").to_string();
        let args: Vec<i64> = ck.iter().skip(1).filter_map(|a| a.as_i64()).collect();
        let control = clock::from_kind_args(&kind, &args);
        let control_b = v["clock_b"].as_array().filter(|a| !a.is_empty()).map(|b| {
            let k = b[0].as_str().unwrap_or("untimed").to_string();
            let a: Vec<i64> = b.iter().skip(1).filter_map(|x| x.as_i64()).collect();
            clock::from_kind_args(&k, &a)
        });
        let sides = [control, control_b.unwrap_or(control)];
        if let Some(n) = self.net.as_mut() {
            n.set_sides(sides);
            n.room = None;
            n.host_colour = colour.opp();
        }
        let mine: Vec<String> = self.game.history.iter().map(|h| h.san.clone()).collect();
        if !(self.game.mode == Mode::Net && self.game.human == colour && mine == sans) {
            self.token.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.thinking = false;
            self.review = None;
            self.game = Game::new(Mode::Net, colour);
            self.rated = None;
            self.orient = colour;
            self.selected = None;
            self.targets.clear();
            self.two_players = false;
            self.multiplayer_aids_off();
            for s in &sans {
                match self.game.move_from_san(s) {
                    Some(m) => {
                        self.game.do_move(m);
                    }
                    None => break,
                }
            }
        }
        let f = |k: &str, i: usize| v[k][i].as_f64().unwrap_or(0.0);
        self.clock = Clock::with_sides(sides);
        self.clock.restore([f("left", 0), f("left", 1)], [f("moves", 0) as u32, f("moves", 1) as u32]);
        if self.left.is_none() {
            self.left = Some(Leaving::now(Left { name: self.peer_name(), ..Default::default() }));
        }
        self.left_resumed();
    }

    fn left_offer(&self, l: &Left) -> Offer {
        let (_, computer) = self.left_computer(l);
        let clocks = if self.clock.timed() {
            let now = self.now();
            let mine = self.clock.remaining(if self.game.human == Color::W { 0 } else { 1 }, now).unwrap_or(0.0);
            let theirs = self.clock.remaining(if self.game.human == Color::W { 1 } else { 0 }, now).unwrap_or(0.0);
            format!("The clocks stopped when {} left and go on from where they stood: you have {}, the computer has {}'s {}.", l.who(), mmss(mine), l.who(), mmss(theirs))
        } else {
            "The game stays untimed.".into()
        };
        Offer {
            left: l.clone(),
            computer,
            clocks,
            rated: "It stays unrated: a game begun between two people is not rated against the computer.".into(),
            quit: "Quit to the menu: this game ends here, and the lobby opens.".into(),
            ..Offer::default()
        }
    }

    fn left_computer(&self, l: &Left) -> (Option<String>, String) {
        let rating = self.net.as_ref().and_then(|n| n.peer_rating);
        if let Some(r) = rating {
            if let Some(p) = self.people.iter().min_by_key(|p| (p.rating as i64 - r).abs()) {
                return (Some(p.name.clone()), format!("{} ({}), the computer player nearest to {}'s rating of {r},", p.name, p.rating, l.who()));
            }
        }
        match self.opponent() {
            Some(p) => (Some(p.name.clone()), format!("{} ({}), your usual computer opponent,", p.name, p.rating)),
            None => (None, "the program's own engine".into()),
        }
    }

    pub fn left_view(&self) -> Option<(String, String, String, usize)> {
        let l = self.left.as_ref().filter(|l| l.prompt_up())?;
        let (title, text) = left::prompt_text(&self.left_offer(&l.left));
        Some((title, text, left::keys_line(self.pad_prompts()), l.sel))
    }

    pub fn left_key(&mut self, text: &str) {
        match left::key_act(text) {
            KeyAct::Move => self.left_move(),
            KeyAct::Press => self.left_press(),
            KeyAct::Continue => self.left_choose(0),
            KeyAct::Quit => self.left_choose(1),
            KeyAct::Nothing => {}
        }
    }

    pub fn left_pad(&mut self, name: &str) {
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
        if !self.left_prompt_up() {
            return;
        }
        if i == 0 { self.left_continue() } else { self.left_quit() }
    }

    fn left_continue(&mut self) {
        let Some(l) = self.left.take() else { return };
        let (name, words) = self.left_computer(&l.left);
        let me = self.net.as_ref().map(|n| n.my_name.clone()).unwrap_or_default();
        let peer_aids = self.net.as_ref().and_then(|n| n.peer_aids.clone());
        self.update_aid_board();
        self.aid_board.remove_seat(crate::table_aids::key_of(self.game.human.opp()));
        self.leave_quietly();
        self.pad_owners.reset();
        self.keys_off = self.pad_owners.keys_elsewhere();
        self.seat_title.clear();
        if let Some(n) = &name {
            self.set_opponent(n);
        }
        self.game.mode = Mode::Ai;
        self.two_players = false;
        self.rated = None;
        self.dlg.postgame_done = false;
        self.start_engine();
        let computer = self.playing.clone().unwrap_or_else(|| "the program's own engine".into());
        let them = l.left.who();
        let aids = |v: &Option<Vec<String>>| match v {
            Some(v) if v.is_empty() => "none".to_string(),
            Some(v) => v.join(", "),
            None => "not told by that computer".to_string(),
        };
        let mine = self.my_aid_names();
        let me = if me.is_empty() { "You".to_string() } else { me };
        let table = format!(
            "Network game: {me} ({}) at this computer, {them} ({}) at the other. {} Then {computer}, a computer player, played {} (a computer player uses no aids). The game is not rated. Aids on for {me}: {}; for {them} until then: {}.",
            colour_name(self.game.human),
            colour_name(self.game.human.opp()),
            l.left.line(),
            colour_name(self.game.human.opp()),
            aids(&Some(mine)),
            aids(&peer_aids),
        );
        self.left_note = Some(LeftNote { ply: self.game.history.len(), note: l.left.record_note(), table, peer: them.clone() });
        let now = self.now();
        let turn = if self.game.turn == Color::W { 0 } else { 1 };
        self.clock.start(turn, now);
        self.note = format!("You play on against {}: {} plays {} from move {}.", words.trim_end_matches(','), computer, colour_name(self.game.human.opp()), l.left.move_no);
        self.maybe_ai();
    }

    fn left_quit(&mut self) {
        let who = self.left.take().map(|l| l.left.who()).unwrap_or_default();
        self.leave_network();
        self.open_lobby(None);
        self.note = format!("You left the table after {who} left.");
    }

    pub(crate) fn left_into_facts(&self, f: &mut kramnik::summary::Facts) {
        if let Some(n) = &self.left_note {
            f.table.push(n.table.clone());
            f.notes.push((n.ply, format!("{}.", n.note)));
        }
    }
}
