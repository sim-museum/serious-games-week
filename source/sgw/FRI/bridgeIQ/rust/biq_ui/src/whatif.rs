// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Env, Settings};
use biq_core::models::*;
use biq_core::play::dd_cards;
use std::collections::BTreeSet;

pub const BIQ: u8 = 0;
pub const DD: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Record,
    You,
    Biq,
    Dd,
}

pub fn controlled_seats(contract: Option<&Contract>, human: &[Seat]) -> [bool; 4] {
    let mut seats: BTreeSet<Seat> = human.iter().copied().collect();
    if seats.is_empty() {
        seats.insert(SOUTH);
    }
    if let Some(c) = contract {
        if seats.contains(&c.declarer) || seats.contains(&seat_partner(c.declarer)) {
            seats.insert(c.declarer);
            seats.insert(seat_partner(c.declarer));
        }
    }
    let mut out = [false; 4];
    for s in seats {
        out[s as usize] = true;
    }
    out
}

#[derive(Clone, Debug)]
pub struct Line {
    pub hands13: [Vec<Card>; 4],
    pub contract: Contract,
    pub trump: Option<Suit>,
    pub auction: Vec<Bid>,
    pub controlled: [bool; 4],
    pub others: u8,
    pub board_number: i64,
    pub dealer: Seat,
    pub vulnerability: Option<Vulnerability>,
    pub tricks: Vec<Trick>,
    pub played: Vec<(Seat, Card, Who)>,
    pub start: usize,
    pub start_dd: Option<i32>,
}

impl Line {
    #[allow(clippy::too_many_arguments)]
    pub fn new(hands: &[Vec<Card>; 4], contract: Contract, auction: &[Bid], record_tricks: &[Trick], step: usize, controlled: [bool; 4], board_number: i64, dealer: Seat, vulnerability: Option<Vulnerability>, others: u8) -> Result<Line, String> {
        if hands.iter().any(|h| h.len() != 13) {
            return Err("all four hands are needed".into());
        }
        let mut l = Line {
            hands13: hands.clone(),
            contract,
            trump: if contract.suit == NOTRUMP { None } else { Some(contract.suit) },
            auction: auction.to_vec(),
            controlled,
            others,
            board_number,
            dealer,
            vulnerability,
            tricks: vec![],
            played: vec![],
            start: 0,
            start_dd: None,
        };
        let mut left = step;
        'outer: for t in record_tricks {
            for c in &t.cards {
                if left == 0 {
                    break 'outer;
                }
                l.add(*c, Who::Record);
                left -= 1;
            }
        }
        l.start = l.played.len();
        l.start_dd = l.declarer_dd();
        Ok(l)
    }

    fn leader(&self) -> Seat {
        match self.tricks.last() {
            None => seat_next(self.contract.declarer),
            Some(t) if t.cards.len() < 4 => t.leader,
            Some(t) => t.winner.unwrap_or(t.leader),
        }
    }

    pub fn current_cards(&self) -> Vec<Card> {
        match self.tricks.last() {
            Some(t) if t.cards.len() < 4 => t.cards.clone(),
            _ => vec![],
        }
    }

    pub fn to_play(&self) -> Option<Seat> {
        if self.played.len() >= 52 {
            return None;
        }
        match self.tricks.last() {
            Some(t) if t.cards.len() < 4 => Some(((t.leader as usize + t.cards.len()) % 4) as Seat),
            _ => Some(self.leader()),
        }
    }

    pub fn remaining(&self, seat: Seat) -> Vec<Card> {
        let gone: Vec<Card> = self.played.iter().filter(|(s, _, _)| *s == seat).map(|(_, c, _)| *c).collect();
        self.hands13[seat as usize].iter().copied().filter(|c| !gone.contains(c)).collect()
    }

    pub fn legal(&self, seat: Option<Seat>) -> Vec<Card> {
        let Some(seat) = seat.or_else(|| self.to_play()) else { return vec![] };
        let cards = self.remaining(seat);
        let cur = self.current_cards();
        if let Some(first) = cur.first() {
            let follow: Vec<Card> = cards.iter().copied().filter(|c| c.suit == first.suit).collect();
            if !follow.is_empty() {
                return follow;
            }
        }
        cards
    }

    pub fn user_to_play(&self) -> bool {
        self.to_play().is_some_and(|s| self.controlled[s as usize])
    }

    fn add(&mut self, card: Card, who: Who) {
        let Some(seat) = self.to_play() else { return };
        if self.tricks.last().is_none_or(|t| t.cards.len() == 4) {
            let leader = self.leader();
            self.tricks.push(Trick { cards: vec![], leader, winner: None });
        }
        let trump = self.trump;
        let t = self.tricks.last_mut().unwrap();
        t.cards.push(card);
        if t.cards.len() == 4 {
            t.winner = Some(trick_winner(&t.cards, t.leader, trump));
        }
        self.played.push((seat, card, who));
    }

    pub fn play(&mut self, card: Card, who: Who) -> Result<(), String> {
        let Some(seat) = self.to_play() else { return Err("the hand is over".into()) };
        if !self.legal(Some(seat)).contains(&card) {
            return Err(format!("{} is not a legal card for {}", card.to_str(), seat_to_char(seat)));
        }
        self.add(card, who);
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let idx = self.played.iter().enumerate().filter(|(i, (_, _, w))| *w == Who::You && *i >= self.start).map(|(i, _)| i).next_back();
        let Some(idx) = idx else { return false };
        let keep: Vec<(Seat, Card, Who)> = self.played[..idx].to_vec();
        self.tricks.clear();
        self.played.clear();
        for (_, c, w) in keep {
            self.add(c, w);
        }
        true
    }

    pub fn board_for(&self, _seat: Seat) -> BoardState {
        let done: Vec<Trick> = self.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect();
        let mut hands: [Option<Hand>; 4] = Default::default();
        for s in 0..4u8 {
            hands[s as usize] = Some(Hand { cards: self.remaining(s) });
        }
        let cur = match self.tricks.last() {
            Some(t) if t.cards.len() < 4 => t.clone(),
            _ => Trick { cards: vec![], leader: self.leader(), winner: None },
        };
        let won = done.iter().filter(|t| t.winner.is_some_and(|w| seat_is_ns(w) == seat_is_ns(self.contract.declarer))).count() as i64;
        BoardState {
            board_number: self.board_number,
            dealer: self.dealer,
            vulnerability: self.vulnerability,
            hands,
            auction: self.auction.clone(),
            contract: Some(self.contract),
            declarer_tricks: won,
            defense_tricks: done.len() as i64 - won,
            tricks: done,
            current_trick: Some(cur),
        }
    }

    pub fn biq_card(&self, env: &Env, st: &Settings) -> Option<Card> {
        let seat = self.to_play()?;
        let legal = self.legal(Some(seat));
        if legal.len() == 1 {
            return Some(legal[0]);
        }
        let card = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::computer_card(env, st, &self.board_for(seat), seat))).ok().flatten();
        match card {
            Some(c) if legal.contains(&c) => Some(c),
            _ => self.dd_card(),
        }
    }

    pub fn dd(&self) -> Option<(Seat, Vec<(Card, i32)>)> {
        self.to_play()?;
        let mut tricks = self.tricks.clone();
        if tricks.last().is_none_or(|t| t.cards.len() == 4) {
            tricks.push(Trick { cards: vec![], leader: self.leader(), winner: None });
        }
        let hands: [Option<Hand>; 4] = std::array::from_fn(|s| Some(Hand { cards: self.hands13[s].clone() }));
        dd_cards::card_tricks(&hands, &tricks, self.played.len() as i64, Some(self.contract.suit))
    }

    pub fn dd_card(&self) -> Option<Card> {
        let legal = self.legal(None);
        let Some((_seat, tr)) = self.dd() else { return legal.first().copied() };
        let top = tr.iter().map(|(_, v)| *v).max()?;
        let best: Vec<Card> = legal.iter().copied().filter(|c| tr.iter().any(|(k, v)| k == c && *v == top)).collect();
        if best.is_empty() {
            return legal.first().copied();
        }
        best.into_iter().min_by_key(|c| (-(c.rank as i32), c.suit))
    }

    pub fn next_other_card(&self, env: &Env, st: &Settings) -> Option<Card> {
        if self.others == DD {
            self.dd_card()
        } else {
            self.biq_card(env, st)
        }
    }

    pub fn tricks_won(&self) -> (i64, i64) {
        let dec = seat_is_ns(self.contract.declarer);
        let done: Vec<&Trick> = self.tricks.iter().filter(|t| t.cards.len() == 4 && t.winner.is_some()).collect();
        let d = done.iter().filter(|t| seat_is_ns(t.winner.unwrap()) == dec).count() as i64;
        (d, done.len() as i64 - d)
    }

    pub fn declarer_dd(&self) -> Option<i32> {
        match self.dd() {
            None => {
                if self.to_play().is_none() {
                    Some(self.tricks_won().0 as i32)
                } else {
                    None
                }
            }
            Some((seat, tr)) => {
                let best = tr.iter().map(|(_, v)| *v).max()?;
                Some(if seat_is_ns(seat) == seat_is_ns(self.contract.declarer) { best } else { 13 - best })
            }
        }
    }

    pub fn finished(&self) -> bool {
        self.to_play().is_none()
    }
}

pub fn next_user_step(record_tricks: &[Trick], step: usize, controlled: &[bool; 4]) -> usize {
    let mut k = 0;
    for t in record_tricks {
        for i in 0..t.cards.len() {
            if k >= step && controlled[(t.leader as usize + i) % 4] {
                return k;
            }
            k += 1;
        }
    }
    step
}

pub fn verdict(c: &Contract, decl: i64) -> String {
    let res = decl - c.target_tricks() as i64;
    if res == 0 {
        "made".into()
    } else if res > 0 {
        format!("made +{res}")
    } else {
        format!("down {}", -res)
    }
}
