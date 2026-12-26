// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::BoardSetup;
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_core::sgw;

pub const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];

fn suit_plural(s: Suit) -> &'static str {
    ["spades", "hearts", "diamonds", "clubs", "no trump"][s.min(4) as usize]
}

fn score_fn(c: &Contract, tricks: i32, vul: bool) -> i64 {
    biq_core::scoring::calculate_contract_score(c, tricks, vul) as i64
}

pub fn card_words(c: Card) -> String {
    const R: [&str; 13] = ["ace", "king", "queen", "jack", "ten", "nine", "eight", "seven", "six", "five", "four", "three", "two"];
    format!("the {} of {}", R[c.rank.min(12) as usize], suit_plural(c.suit))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Zone {
    Empty,
    Card { card: Card, confidence: f32, sure: bool },
    Unclear(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Readings {
    pub zones: [Zone; 4],
    pub steady: bool,
}

impl Readings {
    pub fn empty() -> Readings {
        Readings { zones: [Zone::Empty, Zone::Empty, Zone::Empty, Zone::Empty], steady: true }
    }
    pub fn cards(cards: [Option<Card>; 4]) -> Readings {
        Readings { zones: cards.map(|c| c.map_or(Zone::Empty, |card| Zone::Card { card, confidence: 1.0, sure: true })), steady: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Camera,
    Faint,
    Confirmed,
    Player,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub card: Card,
    pub by: By,
    pub confidence: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    Twice { seat: Seat, card: Card, trick: Option<usize>, other: Option<Seat> },
    NotSure { seat: Seat, card: Card },
    Revoke { seat: Seat, card: Card, shown_out: usize },
    Lead { first: Seat, leader: Seat },
    TakenBack { trick: usize },
}

impl Question {
    pub fn confirmable(&self) -> bool {
        !matches!(self, Question::Twice { .. })
    }
    pub fn words(&self) -> String {
        match self {
            Question::Twice { seat, card, trick: Some(t), .. } => format!(
                "{}'s card reads as {}, but that card was played in trick {t}: check the card, then Fix this trick or Look again.",
                SEAT_WORDS[*seat as usize],
                card_words(*card)
            ),
            Question::Twice { seat, card, other, .. } => format!(
                "{}'s and {}'s cards both read as {}: Fix this trick or Look again.",
                SEAT_WORDS[*seat as usize],
                SEAT_WORDS[other.unwrap_or(*seat) as usize],
                card_words(*card)
            ),
            Question::NotSure { seat, card } => format!(
                "Not sure about the card: {}'s card looks like {}: press Confirm card if it is, or Fix this trick.",
                SEAT_WORDS[*seat as usize],
                card_words(*card)
            ),
            Question::Revoke { seat, card, shown_out } => format!(
                "{} showed out of {} in trick {shown_out}, but now shows {}: check the card. Press Confirm card if it is right (a revoke).",
                SEAT_WORDS[*seat as usize],
                suit_plural(card.suit),
                card_words(*card)
            ),
            Question::Lead { first, leader } => format!(
                "The first card lies in front of {}, but {} is on lead: check the cards. Press Confirm card if they are right.",
                SEAT_WORDS[*first as usize],
                SEAT_WORDS[*leader as usize]
            ),
            Question::TakenBack { trick } => format!("Trick {trick} was taken back: check its four cards (Fix this trick), then press Confirm trick."),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TrickEvent {
    Moving,
    Seen { seat: Seat, card: Card, by: By },
    Lifted { seat: Seat },
    Unclear { seat: Seat, why: String },
    Asked(Question),
    TrickDone { number: usize, winner: Seat, cards: Vec<Card>, leader: Seat },
    TableClear,
    BoardDone,
}

#[derive(Clone, Debug)]
pub struct TrickReader {
    pub setup: BoardSetup,
    pub auction: Vec<Bid>,
    pub contract: Contract,
    pub tricks: Vec<Trick>,
    cur: [Option<Placed>; 4],
    first: Option<Seat>,
    accepted: Vec<Question>,
    await_clear: bool,
    taken_back: Option<usize>,
    last_asked: Option<Question>,
    pub claimed: Option<i64>,
    pub read_sure: usize,
    pub confirmed: usize,
    pub by_hand: usize,
    pub asked: usize,
}

impl TrickReader {
    pub fn new(setup: BoardSetup, auction: Vec<Bid>) -> Result<TrickReader, String> {
        if !game::auction_over(&auction) {
            return Err("The auction is not finished.".into());
        }
        let contract = game::determine_contract(&auction, setup.dealer).ok_or("Passed out: there is nothing to play.")?;
        Ok(TrickReader {
            setup,
            auction,
            contract,
            tricks: vec![],
            cur: [None; 4],
            first: None,
            accepted: vec![],
            await_clear: false,
            taken_back: None,
            last_asked: None,
            claimed: None,
            read_sure: 0,
            confirmed: 0,
            by_hand: 0,
            asked: 0,
        })
    }

    pub fn declarer(&self) -> Seat {
        self.contract.declarer
    }
    pub fn dummy(&self) -> Seat {
        seat_partner(self.contract.declarer)
    }
    pub fn trump(&self) -> Option<Suit> {
        (self.contract.suit != NOTRUMP).then_some(self.contract.suit)
    }
    pub fn leader(&self) -> Seat {
        self.tricks.last().and_then(|t| t.winner).unwrap_or(seat_next(self.contract.declarer))
    }
    pub fn finished(&self) -> bool {
        self.tricks.len() == 13 || self.claimed.is_some()
    }
    pub fn wait_for_clear(&mut self) {
        self.await_clear = true;
    }
    pub fn awaiting_clear(&self) -> bool {
        self.await_clear
    }
    pub fn current(&self) -> [Option<Placed>; 4] {
        self.cur
    }
    pub fn tricks_won(&self) -> (usize, usize) {
        let d = self.tricks.iter().filter(|t| t.winner.is_some_and(|w| seat_is_ns(w) == seat_is_ns(self.contract.declarer))).count();
        (d, self.tricks.len() - d)
    }

    fn played(&self) -> impl Iterator<Item = (usize, Seat, Card)> + '_ {
        self.tricks.iter().enumerate().flat_map(|(i, t)| t.cards.iter().enumerate().map(move |(k, &c)| (i + 1, ((t.leader as usize + k) % 4) as Seat, c)))
    }

    pub fn shown_out(&self, seat: Seat, suit: Suit) -> Option<usize> {
        self.tricks.iter().enumerate().find_map(|(i, t)| {
            let k = (seat as usize + 4 - t.leader as usize) % 4;
            (k > 0 && t.cards[0].suit == suit && t.cards.get(k).is_some_and(|c| c.suit != suit)).then_some(i + 1)
        })
    }

    pub fn unseen(&self) -> Vec<Card> {
        let gone: Vec<Card> = self.played().map(|p| p.2).collect();
        (0..52u8).map(Card::from_code52).filter(|c| !gone.contains(c)).collect()
    }

    pub fn question(&self) -> Option<Question> {
        if let Some(t) = self.taken_back {
            if self.cur.iter().all(|p| p.is_some()) {
                if let Some(q) = self.twice() {
                    return Some(q);
                }
                return Some(Question::TakenBack { trick: t });
            }
        }
        if let Some(q) = self.twice() {
            return Some(q);
        }
        let leader = self.leader();
        for k in 0..4 {
            let seat = ((leader as usize + k) % 4) as Seat;
            if let Some(p) = self.cur[seat as usize]
                && p.by == By::Faint
            {
                return Some(Question::NotSure { seat, card: p.card });
            }
        }
        for k in 0..4 {
            let seat = ((leader as usize + k) % 4) as Seat;
            if let Some(p) = self.cur[seat as usize]
                && let Some(t) = self.shown_out(seat, p.card.suit)
            {
                let q = Question::Revoke { seat, card: p.card, shown_out: t };
                if !self.accepted.contains(&q) {
                    return Some(q);
                }
            }
        }
        if let Some(f) = self.first
            && f != leader
        {
            let q = Question::Lead { first: f, leader };
            if !self.accepted.contains(&q) {
                return Some(q);
            }
        }
        None
    }

    fn twice(&self) -> Option<Question> {
        let leader = self.leader();
        for k in 0..4 {
            let seat = ((leader as usize + k) % 4) as Seat;
            let Some(p) = self.cur[seat as usize] else { continue };
            if let Some((t, _, _)) = self.played().find(|x| x.2 == p.card) {
                return Some(Question::Twice { seat, card: p.card, trick: Some(t), other: None });
            }
            if let Some(o) = (0..4u8).find(|&o| o != seat && self.cur[o as usize].is_some_and(|q| q.card == p.card)) {
                return Some(Question::Twice { seat, card: p.card, trick: None, other: Some(o) });
            }
        }
        None
    }

    pub fn feed(&mut self, r: &Readings) -> Vec<TrickEvent> {
        let mut ev = vec![];
        if self.finished() {
            return ev;
        }
        if !r.steady {
            ev.push(TrickEvent::Moving);
            return ev;
        }
        if self.await_clear {
            if r.zones.iter().all(|z| *z == Zone::Empty) {
                self.await_clear = false;
                ev.push(TrickEvent::TableClear);
            }
            return ev;
        }
        let before = self.cur.iter().filter(|p| p.is_some()).count();
        let mut newly = vec![];
        for s in 0..4 {
            let seat = s as Seat;
            let held = self.cur[s];
            if held.is_some_and(|p| p.by == By::Player) {
                continue;
            }
            match &r.zones[s] {
                Zone::Empty => {
                    if held.is_some() {
                        self.cur[s] = None;
                        ev.push(TrickEvent::Lifted { seat });
                    }
                }
                Zone::Card { card, confidence, sure } => {
                    let by = match held {
                        Some(p) if p.card == *card && p.by == By::Confirmed => By::Confirmed,
                        _ if *sure => By::Camera,
                        _ => By::Faint,
                    };
                    if held.map(|p| (p.card, p.by)) != Some((*card, by)) {
                        self.cur[s] = Some(Placed { card: *card, by, confidence: *confidence });
                        ev.push(TrickEvent::Seen { seat, card: *card, by });
                        if held.is_none() {
                            newly.push(seat);
                        }
                    }
                }
                Zone::Unclear(why) => ev.push(TrickEvent::Unclear { seat, why: why.clone() }),
            }
        }
        if before == 0 && self.taken_back.is_none() {
            self.first = if newly.len() == 1 { Some(newly[0]) } else { None };
        }
        if self.cur.iter().all(|p| p.is_none()) {
            self.first = None;
        }
        ev.extend(self.settle());
        ev
    }

    fn settle(&mut self) -> Vec<TrickEvent> {
        let mut ev = vec![];
        match self.question() {
            Some(q) => {
                if self.last_asked.as_ref() != Some(&q) {
                    self.asked += 1;
                    self.last_asked = Some(q.clone());
                    ev.push(TrickEvent::Asked(q));
                }
            }
            None => {
                self.last_asked = None;
                if self.cur.iter().all(|p| p.is_some()) {
                    ev.extend(self.complete());
                }
            }
        }
        ev
    }

    fn complete(&mut self) -> Vec<TrickEvent> {
        let leader = self.leader();
        let placed: Vec<Placed> = (0..4).map(|k| self.cur[(leader as usize + k) % 4].expect("four cards")).collect();
        let cards: Vec<Card> = placed.iter().map(|p| p.card).collect();
        for p in &placed {
            match p.by {
                By::Camera => self.read_sure += 1,
                By::Confirmed => self.confirmed += 1,
                By::Player => self.by_hand += 1,
                By::Faint => {}
            }
        }
        let winner = trick_winner(&cards, leader, self.trump());
        self.tricks.push(Trick { cards: cards.clone(), leader, winner: Some(winner) });
        self.cur = [None; 4];
        self.first = None;
        self.accepted.clear();
        self.taken_back = None;
        self.last_asked = None;
        let mut ev = vec![TrickEvent::TrickDone { number: self.tricks.len(), winner, cards, leader }];
        if self.tricks.len() == 13 {
            ev.push(TrickEvent::BoardDone);
        } else {
            self.await_clear = true;
        }
        ev
    }

    pub fn confirm(&mut self) -> Result<Vec<TrickEvent>, String> {
        let q = self.question().ok_or("There is nothing to confirm.")?;
        match &q {
            Question::Twice { .. } => return Err(q.words()),
            Question::NotSure { seat, .. } => {
                if let Some(p) = self.cur[*seat as usize].as_mut() {
                    p.by = By::Confirmed;
                }
            }
            Question::TakenBack { .. } => self.taken_back = None,
            _ => self.accepted.push(q.clone()),
        }
        Ok(self.settle())
    }

    pub fn set_card(&mut self, seat: Seat, card: Card) -> Result<Vec<TrickEvent>, String> {
        if self.finished() {
            return Err("The board is over.".into());
        }
        if let Some((t, s, _)) = self.played().find(|x| x.2 == card) {
            return Err(format!("{} was played by {} in trick {t}.", sgw::card_text(card), SEAT_WORDS[s as usize]));
        }
        if let Some(o) = (0..4).find(|&o| o != seat as usize && self.cur[o].is_some_and(|p| p.card == card)) {
            return Err(format!("{} is {}'s card in this trick: change that one first.", sgw::card_text(card), SEAT_WORDS[o]));
        }
        self.await_clear = false;
        if self.cur.iter().all(|p| p.is_none()) && self.taken_back.is_none() {
            self.first = None;
        }
        self.cur[seat as usize] = Some(Placed { card, by: By::Player, confidence: 1.0 });
        let mut ev = vec![TrickEvent::Seen { seat, card, by: By::Player }];
        ev.extend(self.settle());
        Ok(ev)
    }

    pub fn clear_card(&mut self, seat: Seat) {
        self.cur[seat as usize] = None;
        self.last_asked = None;
    }

    pub fn look_again(&mut self) {
        for p in self.cur.iter_mut() {
            if p.is_some_and(|x| x.by != By::Player) {
                *p = None;
            }
        }
        self.first = None;
        self.accepted.clear();
        self.last_asked = None;
    }

    pub fn take_back(&mut self) -> Result<(), String> {
        let t = self.tricks.pop().ok_or("No trick is finished yet.")?;
        self.cur = [None; 4];
        for (k, &c) in t.cards.iter().enumerate() {
            self.cur[(t.leader as usize + k) % 4] = Some(Placed { card: c, by: By::Player, confidence: 1.0 });
        }
        self.first = None;
        self.accepted.clear();
        self.await_clear = false;
        self.claimed = None;
        self.taken_back = Some(self.tricks.len() + 1);
        self.last_asked = None;
        Ok(())
    }

    pub fn claim(&mut self, declarer_total: i64) -> Result<(), String> {
        let (d, f) = self.tricks_won();
        if declarer_total < d as i64 || declarer_total > 13 - f as i64 {
            return Err(format!("The declaring side has {d} tricks and the defence {f}: the total must be from {d} to {}.", 13 - f));
        }
        self.claimed = Some(declarer_total);
        Ok(())
    }

    pub fn still_held(&self) -> usize {
        13 - self.tricks.len()
    }

    pub fn current_cards(&self) -> [Option<Card>; 4] {
        self.cur.map(|p| p.map(|x| x.card))
    }

    pub fn played_by(&self) -> [Vec<Card>; 4] {
        let mut out: [Vec<Card>; 4] = Default::default();
        for (_, s, c) in self.played() {
            out[s as usize].push(c);
        }
        out
    }

    pub fn finish(&self, rest: Option<&[Vec<Card>; 4]>) -> Result<Game, String> {
        if self.tricks.len() < 13 && self.claimed.is_none() {
            return Err(format!("Only {} of 13 tricks are played: the board is not over.", self.tricks.len()));
        }
        let mut hands = self.played_by();
        if self.tricks.len() < 13 {
            let rest = rest.ok_or("The board ended early: the cards nobody showed must be given to their seats first.")?;
            for s in 0..4 {
                if rest[s].len() != self.still_held() {
                    return Err(format!("{} needs {} more cards, not {}.", SEAT_WORDS[s], self.still_held(), rest[s].len()));
                }
                hands[s].extend(rest[s].iter().copied());
            }
        }
        let mut seen = [false; 52];
        for (s, h) in hands.iter().enumerate() {
            if h.len() != 13 {
                return Err(format!("{} has {} cards, not 13.", SEAT_WORDS[s], h.len()));
            }
            for c in h {
                if std::mem::replace(&mut seen[c.code52() as usize], true) {
                    return Err(format!("{} is given twice.", sgw::card_text(*c)));
                }
            }
        }
        let hands = hands.map(|h| game::sorted_cards(&h));
        let mut g = crate::analog::game_after_auction(&hands, &self.setup, &self.auction)?;
        for (i, t) in self.tricks.iter().enumerate() {
            for &c in &t.cards {
                if g.play(c, &score_fn).is_err() {
                    g.play_recorded(c, &score_fn).map_err(|e| format!("Trick {} does not stand: {e}.", i + 1))?;
                }
            }
            let w = g.board.tricks.last().and_then(|x| x.winner);
            if g.board.tricks.len() == i + 1 && w != t.winner {
                return Err(format!("Trick {}: the winner does not match.", i + 1));
            }
        }
        if g.phase == Phase::Play {
            let total = self.claimed.ok_or("The board ends before the last trick with no claim.")?;
            g.apply_claim(total, &score_fn)?;
        }
        Ok(g)
    }

    pub fn report(&self) -> String {
        let claim = self.claimed.map(|c| format!(" The board ended early: {c} tricks to the declaring side.")).unwrap_or_default();
        format!(
            "Play: {} cards read by the camera, {} confirmed, {} set by hand; {} questions.{claim}",
            self.read_sure, self.confirmed, self.by_hand, self.asked
        )
    }

    pub fn to_text(&self) -> String {
        let calls: Vec<String> = self.auction.iter().map(|b| sgw::symbols_to_letters(&sgw::call_text(b))).collect();
        let mut s = format!(
            "# Bridge: a board played with real cards, read by the camera\nboard = {}\ndealer = {}\nvulnerable = {}\nauction = {}\n",
            self.setup.number,
            seat_to_char(self.setup.dealer),
            self.setup.vul.value(),
            calls.join(" ")
        );
        for t in &self.tricks {
            let cards: Vec<String> = t.cards.iter().map(|c| c.to_str()).collect();
            s.push_str(&format!("trick = {} {}\n", seat_to_char(t.leader), cards.join(" ")));
        }
        if let Some(c) = self.claimed {
            s.push_str(&format!("claim = {c}\n"));
        }
        s
    }

    pub fn from_text(text: &str) -> Result<TrickReader, String> {
        let mut number = 1;
        let mut dealer = None;
        let mut vul = None;
        let mut auction = None;
        let mut tricks: Vec<(Seat, Vec<Card>)> = vec![];
        let mut claim = None;
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            match k.trim() {
                "board" => number = v.parse().map_err(|_| format!("\"{v}\" is not a board number."))?,
                "dealer" => dealer = v.chars().next().and_then(seat_from_char),
                "vulnerable" => vul = Vulnerability::from_value(v),
                "auction" => {
                    let mut calls = vec![];
                    for tok in v.split_whitespace() {
                        calls.push(sgw::parse_call(tok).ok_or_else(|| format!("\"{tok}\" is not a call."))?);
                    }
                    auction = Some(calls);
                }
                "trick" => {
                    let mut it = v.split_whitespace();
                    let leader = it.next().and_then(|t| t.chars().next()).and_then(seat_from_char).ok_or("A trick has no leader.")?;
                    let cards: Option<Vec<Card>> = it.map(Card::from_str).collect();
                    let cards = cards.filter(|c| c.len() == 4).ok_or("A trick needs four cards.")?;
                    tricks.push((leader, cards));
                }
                "claim" => claim = v.parse().ok(),
                _ => {}
            }
        }
        let mut setup = BoardSetup::for_number(number);
        if let Some(d) = dealer {
            setup.dealer = d;
        }
        if let Some(v) = vul {
            setup.vul = v;
        }
        let mut r = TrickReader::new(setup, auction.ok_or("The auction is missing.")?)?;
        for (i, (leader, cards)) in tricks.into_iter().enumerate() {
            if leader != r.leader() {
                return Err(format!("Trick {}: {} cannot lead.", i + 1, SEAT_WORDS[leader as usize]));
            }
            for (k, c) in cards.into_iter().enumerate() {
                r.set_card(((leader as usize + k) % 4) as Seat, c)?;
            }
            for _ in 0..4 {
                if r.tricks.len() == i + 1 {
                    break;
                }
                if r.confirm().is_err() {
                    break;
                }
            }
            if r.tricks.len() != i + 1 {
                return Err(format!("Trick {} does not stand.", i + 1));
            }
            r.await_clear = false;
        }
        if let Some(c) = claim {
            r.claim(c)?;
        }
        (r.read_sure, r.confirmed, r.by_hand, r.asked) = (0, 0, 0, 0);
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> BoardSetup {
        BoardSetup { number: 1, dealer: NORTH, vul: Vulnerability::None }
    }

    fn calls(t: &str) -> Vec<Bid> {
        t.split_whitespace().map(|x| sgw::parse_call(x).unwrap()).collect()
    }

    fn c(s: &str) -> Card {
        Card::from_str(s).unwrap()
    }

    fn by_seat(leader: Seat, cards: &[&str]) -> [Option<Card>; 4] {
        let mut out = [None; 4];
        for (k, x) in cards.iter().enumerate() {
            out[(leader as usize + k) % 4] = Some(c(x));
        }
        out
    }

    #[test]
    fn a_trick_completes_and_waits_for_a_clear_table() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        assert_eq!(r.leader(), EAST);
        let ev = r.feed(&Readings::cards(by_seat(EAST, &["SA"])));
        assert!(ev.contains(&TrickEvent::Seen { seat: EAST, card: c("SA"), by: By::Camera }));
        let ev = r.feed(&Readings::cards(by_seat(EAST, &["SA", "S2", "S3", "S4"])));
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::TrickDone { number: 1, winner: EAST, .. })), "{ev:?}");
        assert!(r.feed(&Readings::cards(by_seat(EAST, &["SA", "S2", "S3", "S4"]))).is_empty());
        assert_eq!(r.feed(&Readings::empty()), vec![TrickEvent::TableClear]);
        assert_eq!(r.leader(), EAST);
    }

    #[test]
    fn moving_pictures_are_not_read() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        let mut rd = Readings::cards(by_seat(EAST, &["SA"]));
        rd.steady = false;
        assert_eq!(r.feed(&rd), vec![TrickEvent::Moving]);
        assert!(r.current().iter().all(|p| p.is_none()));
    }

    #[test]
    fn a_card_played_twice_must_be_fixed() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        r.feed(&Readings::cards(by_seat(EAST, &["SA", "S2", "S3", "S4"])));
        r.feed(&Readings::empty());
        let ev = r.feed(&Readings::cards(by_seat(EAST, &["SK", "S2", "S5", "S6"])));
        let q = Question::Twice { seat: SOUTH, card: c("S2"), trick: Some(1), other: None };
        assert!(ev.contains(&TrickEvent::Asked(q.clone())), "{ev:?}");
        assert!(r.confirm().is_err());
        assert!(r.set_card(SOUTH, c("SA")).is_err(), "a card of trick 1 is refused by hand too");
        let ev = r.set_card(SOUTH, c("S7")).unwrap();
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::TrickDone { number: 2, .. })), "{ev:?}");
    }

    #[test]
    fn two_places_reading_the_same_card() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        let ev = r.feed(&Readings::cards(by_seat(EAST, &["SA", "SA"])));
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::Asked(Question::Twice { trick: None, .. }))), "{ev:?}");
    }

    #[test]
    fn a_faint_card_is_confirmed() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        let mut rd = Readings::cards(by_seat(EAST, &["SA", "S2", "S3", "S4"]));
        rd.zones[SOUTH as usize] = Zone::Card { card: c("S2"), confidence: 0.3, sure: false };
        let ev = r.feed(&rd);
        let q = Question::NotSure { seat: SOUTH, card: c("S2") };
        assert!(ev.contains(&TrickEvent::Asked(q.clone())));
        assert!(q.words().contains("South's card looks like the two of spades: press Confirm card"));
        assert!(!r.feed(&rd).iter().any(|e| matches!(e, TrickEvent::Asked(_))));
        let ev = r.confirm().unwrap();
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::TrickDone { number: 1, .. })));
        assert_eq!((r.read_sure, r.confirmed), (3, 1));
    }

    #[test]
    fn a_revoke_is_warned_then_accepted() {
        let mut r = TrickReader::new(setup(), calls("P P 4S P P P")).unwrap();
        assert_eq!(r.leader(), WEST);
        r.feed(&Readings::cards(by_seat(WEST, &["HA", "H2", "C3", "H4"])));
        r.feed(&Readings::empty());
        assert_eq!(r.shown_out(EAST, HEARTS), Some(1));
        let ev = r.feed(&Readings::cards(by_seat(WEST, &["DA", "D2", "H5", "D4"])));
        let q = Question::Revoke { seat: EAST, card: c("H5"), shown_out: 1 };
        assert!(ev.contains(&TrickEvent::Asked(q.clone())), "{ev:?}");
        assert!(q.words().starts_with("East showed out of hearts in trick 1"));
        let ev = r.confirm().unwrap();
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::TrickDone { number: 2, .. })));
    }

    #[test]
    fn a_lead_from_the_wrong_seat_is_asked() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        let ev = r.feed(&Readings::cards(by_seat(SOUTH, &["SA"])));
        assert!(ev.contains(&TrickEvent::Asked(Question::Lead { first: SOUTH, leader: EAST })));
        r.feed(&Readings::empty());
        assert_eq!(r.question(), None);
        r.feed(&Readings::cards(by_seat(EAST, &["SK"])));
        assert_eq!(r.question(), None);
    }

    #[test]
    fn a_hand_over_a_place_keeps_what_was_read() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        r.feed(&Readings::cards(by_seat(EAST, &["SA", "S2"])));
        let mut rd = Readings::cards(by_seat(EAST, &["SA"]));
        rd.zones[SOUTH as usize] = Zone::Unclear("a hand".into());
        let ev = r.feed(&rd);
        assert!(ev.contains(&TrickEvent::Unclear { seat: SOUTH, why: "a hand".into() }));
        assert_eq!(r.current()[SOUTH as usize].map(|p| p.card), Some(c("S2")));
    }

    #[test]
    fn take_back_reopens_the_last_trick() {
        let mut r = TrickReader::new(setup(), calls("1NT P P P")).unwrap();
        r.feed(&Readings::cards(by_seat(EAST, &["SA", "S2", "S3", "S4"])));
        r.take_back().unwrap();
        assert!(r.tricks.is_empty());
        assert_eq!(r.question(), Some(Question::TakenBack { trick: 1 }));
        assert!(!r.feed(&Readings::cards(by_seat(EAST, &["SK", "S2", "S3", "S4"]))).iter().any(|e| matches!(e, TrickEvent::TrickDone { .. })));
        r.set_card(SOUTH, c("S5")).unwrap();
        let ev = r.confirm().unwrap();
        assert!(ev.iter().any(|e| matches!(e, TrickEvent::TrickDone { number: 1, cards, .. } if cards[1] == c("S5"))), "{ev:?}");
    }

    #[test]
    fn text_round_trip() {
        let mut r = TrickReader::new(setup(), calls("P P 4S P P P")).unwrap();
        r.feed(&Readings::cards(by_seat(WEST, &["HA", "H2", "C3", "H4"])));
        r.feed(&Readings::empty());
        r.feed(&Readings::cards(by_seat(WEST, &["DA", "D2", "H5", "D4"])));
        r.confirm().unwrap();
        let back = TrickReader::from_text(&r.to_text()).unwrap();
        assert_eq!(back.tricks, r.tricks);
        assert_eq!(back.contract, r.contract);
        assert_eq!(back.to_text(), r.to_text());
    }
}
