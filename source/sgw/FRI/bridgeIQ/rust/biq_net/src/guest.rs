// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::protocol::*;
use biq_core::game::{Actor, Game, Outcome, Phase};
use biq_core::models::*;
use biq_core::scoring::calculate_contract_score;
use serde_json::Value;

fn score(c: &Contract, tricks: i32, vulnerable: bool) -> i64 {
    calculate_contract_score(c, tricks, vulnerable) as i64
}

#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Dealt,
    Call { seat: Seat, bid: Bid },
    Card { seat: Seat, card: Card },
    DummyShown(Seat),
    BoardDone,
    Rules,
    Other(MessageType),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Call,
    Card(Seat),
}

pub struct GuestTable {
    pub seat: Seat,
    pub game: Option<Game>,
    pub known: [bool; 4],
    pub host_result: Option<(i64, i64, i64)>,
    pub swap: bool,
    pub logged_to: Option<String>,
    pub host_systems: Option<(String, String)>,
    pub rules: Option<TableRules>,
    pub aids: Vec<(Seat, String, Vec<String>)>,
    pub aids_off: Option<bool>,
}

fn seat_char_of(v: &Value, key: &str) -> Result<Seat, String> {
    v.get(key).and_then(Value::as_str).and_then(|s| s.chars().next()).and_then(seat_from_char).ok_or_else(|| format!("no seat in {key}"))
}

impl GuestTable {
    pub fn new(seat: Seat) -> GuestTable {
        GuestTable { seat, game: None, known: [false; 4], host_result: None, swap: true, logged_to: None, host_systems: None, rules: None, aids: vec![], aids_off: None }
    }

    pub fn outcome(&self) -> Option<&Outcome> {
        self.game.as_ref().and_then(|g| g.outcome.as_ref())
    }

    pub fn on_message(&mut self, m: &Message) -> Result<Vec<Update>, String> {
        match m.ty {
            MessageType::DealStart => {
                if m.payload.get("reveal_dummy").and_then(Value::as_bool).unwrap_or(false) {
                    let seat = seat_char_of(&m.payload, "dummy_seat")?;
                    let cards = hand_from_value(m.payload.get("dummy_hand").ok_or("no dummy hand")?)?;
                    let g = self.game.as_mut().ok_or("dummy before a deal")?;
                    if !self.known[seat as usize] {
                        g.board.hands[seat as usize] = Some(Hand { cards: cards.clone() });
                        g.original[seat as usize] = cards;
                    }
                    self.known[seat as usize] = true;
                    if m.payload.get("for_partner").and_then(Value::as_bool).unwrap_or(false) {
                        g.partner_human = true;
                        if self.swap {
                            g.human = seat;
                        }
                    }
                    return Ok(vec![Update::DummyShown(seat)]);
                }
                let board = board_from_value(&m.payload)?;
                if let Some(sys) = systems_of(&m.payload) {
                    self.host_systems = Some(sys);
                }
                let mut g = Game::from_board(board);
                g.seat_person(self.seat, false);
                self.known = [false; 4];
                self.known[self.seat as usize] = true;
                for s in 0..4 {
                    if g.board.hands[s].is_none() {
                        g.board.hands[s] = Some(Hand::default());
                    }
                }
                self.game = Some(g);
                self.host_result = None;
                self.logged_to = None;
                Ok(vec![Update::Dealt])
            }
            MessageType::BidMade => {
                let seat = seat_char_of(&m.payload, "bidder")?;
                let bid = bid_from_value(m.payload.get("bid").ok_or("no bid")?)?;
                let g = self.game.as_mut().ok_or("a call before a deal")?;
                if g.phase != Phase::Bidding || g.to_act != seat {
                    return Err(format!("a call from {} out of turn", seat_to_char(seat)));
                }
                g.call(bid.clone())?;
                Ok(vec![Update::Call { seat, bid }])
            }
            MessageType::CardPlayed => {
                let seat = seat_char_of(&m.payload, "player")?;
                let card = card_from_value(m.payload.get("card").ok_or("no card")?)?;
                let known = self.known[seat as usize];
                let g = self.game.as_mut().ok_or("a card before a deal")?;
                if g.phase != Phase::Play || g.to_act != seat {
                    return Err(format!("a card from {} out of turn", seat_to_char(seat)));
                }
                let hand = g.board.hands[seat as usize].get_or_insert_with(Hand::default);
                if !known && !hand.cards.contains(&card) {
                    hand.cards.push(card);
                }
                g.play(card, &score)?;
                let mut out = vec![Update::Card { seat, card }];
                if g.phase == Phase::Done {
                    out.push(Update::BoardDone);
                }
                Ok(out)
            }
            MessageType::BoardComplete => {
                let p = &m.payload;
                self.host_result = Some((p.get("declarer_tricks").and_then(Value::as_i64).unwrap_or(0), p.get("ns_score").and_then(Value::as_i64).unwrap_or(0), p.get("ew_score").and_then(Value::as_i64).unwrap_or(0)));
                self.logged_to = p.get("logged_to").and_then(Value::as_str).map(String::from);
                if let Some(deal) = p.get("deal") {
                    self.take_deal(deal);
                }
                Ok(vec![Update::Other(m.ty)])
            }
            MessageType::StateResponse => {
                let board = board_from_value(m.payload.get("board_state").ok_or("no board state")?)?;
                let (mut g, known) = rebuild(&board, self.seat)?;
                if let Some(sys) = systems_of(&m.payload) {
                    self.host_systems = Some(sys);
                }
                if self.swap && g.partner_human {
                    g.human = seat_partner(self.seat);
                }
                self.game = Some(g);
                self.known = known;
                Ok(vec![Update::Dealt])
            }
            MessageType::Aids => {
                let (seats, off) = table_aids_of(&m.payload);
                self.aids = seats;
                self.aids_off = Some(off);
                Ok(vec![Update::Other(MessageType::Aids)])
            }
            MessageType::TableRules => {
                let r = table_rules_of(&m.payload)?;
                self.host_systems = Some((r.ns_system.clone(), r.ew_system.clone()));
                self.rules = Some(r);
                Ok(vec![Update::Rules])
            }
            other => Ok(vec![Update::Other(other)]),
        }
    }

    pub fn take_deal(&mut self, deal: &Value) {
        let Some(g) = self.game.as_mut() else { return };
        if g.phase != Phase::Done {
            return;
        }
        let mut played: [Vec<Card>; 4] = Default::default();
        for t in g.board.tricks.iter().chain(g.board.current_trick.iter()) {
            for (i, c) in t.cards.iter().enumerate() {
                played[(t.leader as usize + i) % 4].push(*c);
            }
        }
        for s in 0..4u8 {
            let i = s as usize;
            if self.known[i] && g.original[i].len() == 13 {
                continue;
            }
            let Some(cards) = deal.get(seat_to_char(s).to_string()).and_then(|v| hand_from_value(v).ok()) else { continue };
            if cards.len() != 13 || !played[i].iter().all(|c| cards.contains(c)) {
                continue;
            }
            g.board.hands[i] = Some(Hand { cards: cards.iter().copied().filter(|c| !played[i].contains(c)).collect() });
            g.original[i] = cards;
            self.known[i] = true;
        }
    }

    pub fn turn(&self) -> Option<Turn> {
        let g = self.game.as_ref()?;
        match (g.phase, g.actor()) {
            (Phase::Bidding, Actor::Human(_)) => Some(Turn::Call),
            (Phase::Play, Actor::Human(s)) if self.known[s as usize] => Some(Turn::Card(s)),
            _ => None,
        }
    }

    pub fn make_call(&mut self, bid: Bid) -> Result<Message, String> {
        if self.turn() != Some(Turn::Call) {
            return Err("not your call".into());
        }
        let g = self.game.as_mut().unwrap();
        let msg = make_bid_made(self.seat, &bid);
        g.call(bid)?;
        Ok(msg)
    }

    pub fn make_card(&mut self, card: Card) -> Result<Message, String> {
        let Some(Turn::Card(seat)) = self.turn() else { return Err("not your play".into()) };
        let g = self.game.as_mut().unwrap();
        let msg = make_card_played(seat, card);
        g.play(card, &score)?;
        Ok(msg)
    }

    pub fn legal_calls(&self) -> Vec<Bid> {
        if self.turn() == Some(Turn::Call) { self.game.as_ref().map(|g| g.legal_calls()).unwrap_or_default() } else { vec![] }
    }

    pub fn legal_plays(&self) -> Vec<Card> {
        if matches!(self.turn(), Some(Turn::Card(_))) { self.game.as_ref().map(|g| g.legal_plays()).unwrap_or_default() } else { vec![] }
    }
}

pub fn rebuild(state: &BoardState, me: Seat) -> Result<(Game, [bool; 4]), String> {
    let mut played: [Vec<Card>; 4] = Default::default();
    let mut order: Vec<(Seat, Card)> = vec![];
    for t in state.tricks.iter().chain(state.current_trick.iter()) {
        for (i, c) in t.cards.iter().enumerate() {
            let seat = ((t.leader as usize + i) % 4) as Seat;
            played[seat as usize].push(*c);
            order.push((seat, *c));
        }
    }
    let mut init = BoardState { board_number: state.board_number, dealer: state.dealer, vulnerability: state.vulnerability, ..Default::default() };
    let mut known = [false; 4];
    for s in 0..4usize {
        let left = state.hands[s].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
        let have = s as Seat == me || !left.is_empty();
        known[s] = have;
        let mut all = if have { left } else { vec![] };
        if have {
            all.extend(played[s].iter().copied());
        }
        init.hands[s] = Some(Hand { cards: all });
    }
    let mut g = Game::from_board(init);
    g.seat_person(me, false);
    let mut partner_declares = false;
    for b in &state.auction {
        g.call(b.clone())?;
    }
    for (seat, c) in order {
        if g.phase != Phase::Play || g.to_act != seat {
            return Err("the state's cards do not follow the rules".into());
        }
        if !known[seat as usize] {
            g.board.hands[seat as usize].get_or_insert_with(Hand::default).cards.push(c);
        }
        g.play(c, &score)?;
    }
    if g.phase == Phase::Play && g.declarer() == Some(seat_partner(me)) && known[seat_partner(me) as usize] {
        partner_declares = true;
    }
    g.partner_human = partner_declares;
    Ok((g, known))
}
