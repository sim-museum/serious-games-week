// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::protocol::*;
use crate::server::{Server, ServerEvent};
use biq_core::game::{self, Env, Game, Phase, Settings};
use biq_core::models::*;
use biq_core::scoring::calculate_contract_score;
use std::sync::Arc;

fn score(c: &Contract, tricks: i32, vulnerable: bool) -> i64 {
    calculate_contract_score(c, tricks, vulnerable) as i64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Computer,
    Local,
    Guest,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Applied {
    Call { seat: Seat, bid: Bid },
    Card { seat: Seat, card: Card },
    Done,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub seat: Seat,
    pub board: BoardState,
    pub bidding: bool,
}

#[derive(Clone, Debug)]
pub enum Answer {
    Call(Bid),
    Card(Card),
}

pub struct HostTable {
    pub server: Arc<Server>,
    pub env: Env,
    pub settings: Settings,
    pub local: Option<Seat>,
    pub game: Option<Game>,
    dummy_sent: bool,
    pub log_to: Option<String>,
    pub match_info: Option<serde_json::Value>,
    rules_sent: String,
    partner_plays: Option<Seat>,
    pub seat_aids: std::collections::BTreeMap<Seat, Vec<String>>,
    pub aids_off: bool,
    aids_sent: (String, usize),
}

fn engine_key(st: &Settings) -> String {
    let mut s = st.clone();
    s.swap_ns_declarer = false;
    s.show_alert_marks = false;
    s.legacy_colors = false;
    s.ai_analysis = false;
    format!("{s:?}")
}

impl HostTable {
    pub fn new(server: Arc<Server>, env: Env, settings: Settings, local: Option<Seat>) -> HostTable {
        biq_core::play::declarer_search::set_paths(&env.data_dir.to_string_lossy(), &env.sys_dir.to_string_lossy());
        HostTable { server, env, settings, local, game: None, dummy_sent: false, log_to: None, match_info: None, rules_sent: String::new(), partner_plays: None, seat_aids: Default::default(), aids_off: false, aids_sent: (String::new(), 0) }
    }

    pub fn who(&self, seat: Seat) -> Who {
        if self.local == Some(seat) {
            Who::Local
        } else if self.server.guest_seats().contains(&seat) {
            Who::Guest
        } else {
            Who::Computer
        }
    }

    pub fn controller(&self) -> Option<Seat> {
        let g = self.game.as_ref()?;
        match g.phase {
            Phase::Done => None,
            Phase::Bidding => Some(g.to_act),
            Phase::Play => {
                let c = g.contract?;
                let dummy = seat_partner(c.declarer);
                if (g.to_act == c.declarer || g.to_act == dummy) && self.partner_plays == Some(dummy) && self.who(dummy) != Who::Computer {
                    return Some(dummy);
                }
                Some(if g.to_act == dummy { c.declarer } else { g.to_act })
            }
        }
    }

    pub fn plays_for_partner(&self, p: Seat) -> bool {
        let person = match self.who(p) {
            Who::Local => true,
            Who::Guest => self.server.guest_is_rust(p),
            Who::Computer => false,
        };
        person && self.who(seat_partner(p)) == Who::Computer
    }

    fn partner_declares(&mut self) {
        let Some(g) = self.game.as_ref() else { return };
        let Some(c) = g.contract else { return };
        let dummy = seat_partner(c.declarer);
        if self.who(c.declarer) != Who::Computer || !self.plays_for_partner(dummy) {
            return;
        }
        self.partner_plays = Some(dummy);
        if self.who(dummy) == Who::Local {
            let turn = self.settings.swap_ns_declarer;
            if let Some(g) = self.game.as_mut() {
                g.partner_human = true;
                if turn {
                    g.human = c.declarer;
                }
            }
        } else {
            let cards = g.hand(c.declarer).to_vec();
            self.server.send_to(dummy, &make_partner_reveal(c.declarer, &cards));
        }
    }

    pub fn turn(&self) -> Option<(Seat, Who)> {
        let g = self.game.as_ref()?;
        Some((g.to_act, self.who(self.controller()?)))
    }

    pub fn phase(&self) -> Option<Phase> {
        self.game.as_ref().map(|g| g.phase)
    }

    pub fn board_complete_message(&self, o: &game::Outcome) -> Message {
        let mut m = make_board_complete(o.contract.as_ref(), o.declarer_tricks, o.ns_score, o.ew_score);
        let off = std::env::var("BIQ_COUCH_OFF").is_ok_and(|v| v.split(',').any(|x| x == "deal"));
        if let (Some(g), Some(obj), false) = (self.game.as_ref(), m.payload.as_object_mut(), off) {
            let mut deal = serde_json::Map::new();
            for s in 0..4u8 {
                deal.insert(seat_to_char(s).to_string(), hand_to_value(Some(&g.original[s as usize])));
            }
            obj.insert("deal".into(), serde_json::Value::Object(deal));
            if let Some(p) = &self.log_to {
                obj.insert("logged_to".into(), serde_json::Value::String(p.clone()));
            }
        }
        m
    }

    pub fn rules(&self) -> TableRules {
        let (ns, ew) = self.settings.side_names();
        TableRules { ns_system: ns, ew_system: ew, udca: self.settings.udca, conv: self.settings.conv, match_info: self.match_info.clone() }
    }

    fn send_rules(&self, seat: Seat) {
        if self.server.guest_is_rust(seat) {
            self.server.send_to(seat, &make_table_rules(&self.rules()));
        }
    }

    pub fn set_table(&mut self, st: Settings, match_info: Option<serde_json::Value>) -> bool {
        let engine_changed = engine_key(&st) != engine_key(&self.settings);
        self.settings = st;
        self.match_info = match_info;
        if engine_changed {
            if let Some(ph) = self.phase() {
                self.settings.apply_process();
                match ph {
                    Phase::Bidding => self.settings.begin_auction(&self.env),
                    Phase::Play => self.settings.begin_play(&self.env),
                    Phase::Done => {}
                }
            }
        }
        let key = make_table_rules(&self.rules()).to_line();
        if key == self.rules_sent {
            return false;
        }
        self.rules_sent = key;
        for seat in self.server.guest_seats() {
            self.send_rules(seat);
        }
        true
    }

    pub fn send_succession(&self, match_info: Option<serde_json::Value>) {
        let m = make_succession(&self.server.succession(match_info));
        for seat in self.server.guest_seats() {
            if self.server.guest_is_rust(seat) {
                self.server.send_to(seat, &m);
            }
        }
    }

    pub fn table_aids(&self, local: Option<(String, Vec<String>)>, name_of: &dyn Fn(Seat) -> String) -> Vec<(Seat, String, Vec<String>)> {
        let mut v = vec![];
        if let (Some(seat), Some((name, ids))) = (self.local, local) {
            v.push((seat, name, ids));
        }
        for seat in self.server.guest_seats() {
            if let Some(ids) = self.seat_aids.get(&seat) {
                v.push((seat, name_of(seat), ids.clone()));
            }
        }
        v
    }

    pub fn sync_aids(&mut self, table: &[(Seat, String, Vec<String>)]) {
        let m = make_table_aids(table, self.aids_off);
        let key = (m.to_line(), self.server.guest_seats().len());
        if key == self.aids_sent {
            return;
        }
        for seat in self.server.guest_seats() {
            if self.server.guest_is_rust(seat) {
                self.server.send_to(seat, &m);
            }
        }
        self.aids_sent = key;
    }

    pub fn start_game(&self) {
        self.server.broadcast_game_start();
    }

    pub fn deal(&mut self, mut game: Game) {
        self.settings.apply_process();
        self.settings.begin_auction(&self.env);
        game.seat_person(self.local.unwrap_or(SOUTH), false);
        self.dummy_sent = false;
        self.partner_plays = None;
        let board = game.board.clone();
        self.game = Some(game);
        self.rules_sent = make_table_rules(&self.rules()).to_line();
        for seat in self.server.guest_seats() {
            self.server.send_to(seat, &self.deal_message(&board, seat));
            self.send_rules(seat);
        }
    }

    fn deal_message(&self, board: &BoardState, to: Seat) -> Message {
        let mut hands = serde_json::Map::new();
        for s in 0..4u8 {
            if let Some(h) = board.hands[s as usize].as_ref() {
                hands.insert(seat_to_char(s).to_string(), if s == to { hand_to_value(Some(&h.cards)) } else { hidden_hand_value(h.cards.len()) });
            }
        }
        let mut m = make_deal_start(board.board_number, &seat_to_char(board.dealer).to_string(), board.vul().value(), serde_json::Value::Object(hands));
        let (ns, ew) = self.settings.side_names();
        put_systems(&mut m, &ns, &ew);
        m
    }

    pub fn state_message(&self, to: Seat) -> Option<Message> {
        let g = self.game.as_ref()?;
        let dummy = if self.dummy_sent { g.dummy() } else { None };
        let own = match g.contract {
            Some(c) if g.phase == Phase::Play && seat_partner(c.declarer) == to && self.partner_plays == Some(to) => Some(c.declarer),
            _ => None,
        };
        let hidden: Vec<Seat> = (0..4u8).filter(|s| *s != to && Some(*s) != dummy && Some(*s) != own).collect();
        let mut m = make_state_response(board_to_value(&g.board, &hidden));
        let (ns, ew) = self.settings.side_names();
        put_systems(&mut m, &ns, &ew);
        Some(m)
    }

    pub fn on_event(&mut self, ev: &ServerEvent) -> Vec<Applied> {
        match ev {
            ServerEvent::Seated { seat, .. } => {
                self.send_rules(*seat);
                if let Some(m) = self.state_message(*seat) {
                    self.server.send_to(*seat, &m);
                }
                vec![]
            }
            ServerEvent::Refused { .. } => vec![],
            ServerEvent::Left { .. } => vec![],
            ServerEvent::Message { seat, msg } => match self.guest_message(*seat, msg) {
                Ok(a) => a,
                Err(_) => {
                    if let Some(m) = self.state_message(*seat) {
                        self.server.send_to(*seat, &m);
                    }
                    vec![]
                }
            },
        }
    }

    pub fn guest_message(&mut self, from: Seat, m: &Message) -> Result<Vec<Applied>, String> {
        match m.ty {
            MessageType::Aids => {
                self.seat_aids.insert(from, aid_ids_of(&m.payload));
                Ok(vec![])
            }
            MessageType::BidMade => {
                let bidder = m.str_of("bidder").chars().next().and_then(seat_from_char).ok_or("bad bidder")?;
                let bid = bid_from_value(m.payload.get("bid").ok_or("no bid")?)?;
                let g = self.game.as_ref().ok_or("no board")?;
                if bidder != from || g.phase != Phase::Bidding || g.to_act != from {
                    return Err("not this guest's call".into());
                }
                self.apply_call(bidder, bid, Some(from))
            }
            MessageType::CardPlayed => {
                let player = m.str_of("player").chars().next().and_then(seat_from_char).ok_or("bad player")?;
                let card = card_from_value(m.payload.get("card").ok_or("no card")?)?;
                let g = self.game.as_ref().ok_or("no board")?;
                if g.phase != Phase::Play || g.to_act != player || self.controller() != Some(from) {
                    return Err("not this guest's card".into());
                }
                self.apply_card(player, card, Some(from))
            }
            MessageType::StateRequest => {
                if let Some(s) = self.state_message(from) {
                    self.server.send_to(from, &s);
                }
                Ok(vec![])
            }
            MessageType::ChatMessage => {
                self.server.broadcast(m, Some(from));
                Ok(vec![])
            }
            _ => Ok(vec![]),
        }
    }

    pub fn local_call(&mut self, bid: Bid) -> Result<(), String> {
        let (seat, who) = self.turn().ok_or("no board")?;
        if who != Who::Local || self.phase() != Some(Phase::Bidding) {
            return Err("not the host player's call".into());
        }
        self.apply_call(seat, bid, None).map(|_| ())
    }

    pub fn local_card(&mut self, card: Card) -> Result<(), String> {
        let (seat, who) = self.turn().ok_or("no board")?;
        if who != Who::Local || self.phase() != Some(Phase::Play) {
            return Err("not the host player's card".into());
        }
        self.apply_card(seat, card, None).map(|_| ())
    }

    pub fn computer_job(&self) -> Option<Job> {
        let (seat, who) = self.turn()?;
        if who != Who::Computer {
            return None;
        }
        let g = self.game.as_ref()?;
        Some(Job { seat, board: g.snapshot(), bidding: g.phase == Phase::Bidding })
    }

    pub fn think(env: &Env, st: &Settings, job: &Job) -> Option<Answer> {
        if job.bidding {
            Some(Answer::Call(game::computer_call(env, st, &job.board, job.seat).0))
        } else {
            game::computer_card(env, st, &job.board, job.seat).map(Answer::Card)
        }
    }

    pub fn apply_computer(&mut self, job: &Job, a: Answer) -> Result<Vec<Applied>, String> {
        match self.turn() {
            Some((seat, Who::Computer)) if seat == job.seat => {}
            _ => return Ok(vec![]),
        }
        match a {
            Answer::Call(b) => self.apply_call(job.seat, b, None),
            Answer::Card(c) => self.apply_card(job.seat, c, None),
        }
    }

    pub fn computer_step(&mut self) -> Result<bool, String> {
        let Some(job) = self.computer_job() else { return Ok(false) };
        let a = Self::think(&self.env, &self.settings, &job).ok_or("the computer found no card")?;
        self.apply_computer(&job, a)?;
        Ok(true)
    }

    fn apply_call(&mut self, seat: Seat, bid: Bid, origin: Option<Seat>) -> Result<Vec<Applied>, String> {
        let g = self.game.as_mut().ok_or("no board")?;
        g.call(bid.clone())?;
        let (phase, outcome) = (g.phase, g.outcome.clone());
        self.server.broadcast(&make_bid_made(seat, &bid), origin);
        if phase == Phase::Play {
            self.settings.begin_play(&self.env);
            self.partner_declares();
        }
        let mut out = vec![Applied::Call { seat, bid }];
        if phase == Phase::Done {
            if let Some(o) = outcome {
                self.server.broadcast(&self.board_complete_message(&o), None);
            }
            out.push(Applied::Done);
        }
        Ok(out)
    }

    fn apply_card(&mut self, seat: Seat, card: Card, origin: Option<Seat>) -> Result<Vec<Applied>, String> {
        let g = self.game.as_mut().ok_or("no board")?;
        let tricks_before = g.board.tricks.len();
        g.play(card, &score)?;
        let (phase, outcome, tricks_now) = (g.phase, g.outcome.clone(), g.board.tricks.len());
        let first_card = tricks_now == 0 && g.board.current_trick.as_ref().is_some_and(|t| t.cards.len() == 1);
        self.server.broadcast(&make_card_played(seat, card), origin);
        let mut out = vec![Applied::Card { seat, card }];
        if first_card && !self.dummy_sent {
            if let Some(d) = self.game.as_ref().and_then(|g| g.dummy()) {
                let cards = self.game.as_ref().unwrap().hand(d).to_vec();
                self.server.broadcast(&make_dummy_reveal(d, &cards), None);
                self.dummy_sent = true;
            }
        }
        let g = self.game.as_ref().unwrap();
        if tricks_now > tricks_before {
            if let Some(w) = g.board.tricks.last().and_then(|t| t.winner) {
                self.server.broadcast(&make_trick_complete(w, g.board.declarer_tricks, g.board.defense_tricks), None);
            }
        }
        if phase == Phase::Done {
            if let Some(o) = outcome {
                self.server.broadcast(&self.board_complete_message(&o), None);
            }
            out.push(Applied::Done);
        }
        Ok(out)
    }
}
