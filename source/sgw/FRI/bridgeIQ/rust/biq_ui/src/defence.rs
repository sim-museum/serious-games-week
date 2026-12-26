// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::play::dd_cards;
use serde_json::Value;
use std::path::PathBuf;

const RK: &str = "AKQJT98765432";
const SYM: [&str; 4] = ["♠", "♥", "♦", "♣"];

pub fn pack_path() -> PathBuf {
    crate::competeq::tools_dir().join("runs").join("mine").join("defence_pack.jsonl")
}

pub fn load_pack(path: &std::path::Path) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    text.lines().filter(|l| !l.trim().is_empty()).filter_map(|l| serde_json::from_str(l).ok()).collect()
}

fn seat_of(c: &str) -> Seat {
    match c {
        "N" => NORTH,
        "E" => EAST,
        "S" => SOUTH,
        _ => WEST,
    }
}

fn suit_of(c: char) -> Suit {
    match c {
        'S' => SPADES,
        'H' => HEARTS,
        'D' => DIAMONDS,
        _ => CLUBS,
    }
}

fn card_of(name: &str) -> Card {
    let mut ch = name.chars();
    let s = suit_of(ch.next().unwrap_or('S'));
    let r = RK.find(ch.next().unwrap_or('A')).unwrap_or(0) as Rank;
    Card::new(s, r)
}

pub fn card_text(c: Card) -> String {
    format!("{}{}", SYM[c.suit as usize], RK.as_bytes()[c.rank as usize] as char)
}

fn key(c: &Card) -> (u8, u8) {
    (c.suit, c.rank)
}

pub struct Position {
    pub p: Value,
    pub level: i64,
    pub strain: Suit,
    pub declarer: Seat,
    pub doubled: Value,
    pub trump: Option<Suit>,
    pub seat: Seat,
    pub dummy: Seat,
    pub hands: [Option<Hand>; 4],
    pub tricks: Vec<Trick>,
    pub step: i64,
    pub played: Card,
}

fn add_card(t: &mut Trick, card: Card, trump: Option<Suit>) {
    t.cards.push(card);
    if t.cards.len() == 4 {
        t.winner = Some(trick_winner(&t.cards, t.leader, trump));
    }
}

impl Position {
    pub fn new(p: &Value) -> Position {
        let c = &p["contract"];
        let strain = match c[1].as_str().unwrap_or("nt") {
            "s" => SPADES,
            "h" => HEARTS,
            "d" => DIAMONDS,
            "c" => CLUBS,
            _ => NOTRUMP,
        };
        let declarer = seat_of(c[2].as_str().unwrap_or("N"));
        let trump = if strain == NOTRUMP { None } else { Some(strain) };
        let mut hands: [Option<Hand>; 4] = Default::default();
        if let Some(m) = p["hands"].as_object() {
            for (ch, hs) in m {
                let mut cards = vec![];
                for (su, part) in [SPADES, HEARTS, DIAMONDS, CLUBS].iter().zip(hs.as_str().unwrap_or("").split('.')) {
                    for r in part.chars() {
                        if let Some(i) = RK.find(r) {
                            cards.push(Card::new(*su, i as Rank));
                        }
                    }
                }
                hands[seat_of(ch) as usize] = Some(Hand { cards });
            }
        }
        let mut tricks = vec![];
        for tr in p["tricks"].as_array().cloned().unwrap_or_default() {
            let mut t = Trick { cards: vec![], leader: seat_of(tr[0].as_str().unwrap_or("N")), winner: None };
            for nm in tr[1].as_array().cloned().unwrap_or_default() {
                add_card(&mut t, card_of(nm.as_str().unwrap_or("SA")), trump);
            }
            tricks.push(t);
        }
        let mut cur = Trick { cards: vec![], leader: seat_of(p["leader"].as_str().unwrap_or("N")), winner: None };
        let curn = p["trick"].as_array().cloned().unwrap_or_default();
        for nm in &curn {
            add_card(&mut cur, card_of(nm.as_str().unwrap_or("SA")), trump);
        }
        let step = 4 * tricks.len() as i64 + curn.len() as i64;
        tricks.push(cur);
        Position {
            p: p.clone(),
            level: c[0].as_i64().unwrap_or(0),
            strain,
            declarer,
            doubled: c[3].clone(),
            trump,
            seat: seat_of(p["seat"].as_str().unwrap_or("S")),
            dummy: seat_partner(declarer),
            hands,
            tricks,
            step,
            played: card_of(p["played"].as_str().unwrap_or("SA")),
        }
    }

    pub fn remaining(&self, seat: Seat) -> Vec<Card> {
        let used: Vec<(u8, u8)> = self
            .tricks
            .iter()
            .flat_map(|t| t.cards.iter().enumerate().filter(move |(i, _)| (t.leader as usize + i) % 4 == seat as usize).map(|(_, c)| key(c)))
            .collect();
        let mut v: Vec<Card> = self.hands[seat as usize].as_ref().map(|h| h.cards.iter().filter(|c| !used.contains(&key(c))).cloned().collect()).unwrap_or_default();
        v.sort_by_key(|c| (c.suit, c.rank));
        v
    }

    pub fn legal(&self) -> Vec<Card> {
        let mine = self.remaining(self.seat);
        let cur = &self.tricks.last().unwrap().cards;
        if let Some(first) = cur.first() {
            let follow: Vec<Card> = mine.iter().filter(|c| c.suit == first.suit).cloned().collect();
            if !follow.is_empty() {
                return follow;
            }
        }
        mine
    }

    pub fn hand_text(&self, seat: Seat) -> String {
        let cards = self.remaining(seat);
        [SPADES, HEARTS, DIAMONDS, CLUBS]
            .iter()
            .map(|su| {
                let r: String = cards.iter().filter(|c| c.suit == *su).map(|c| RK.as_bytes()[c.rank as usize] as char).collect();
                format!("{}{}", SYM[*su as usize], if r.is_empty() { "-".to_string() } else { r })
            })
            .collect::<Vec<_>>()
            .join("  ")
    }

    pub fn contract_text(&self) -> String {
        let st = if self.strain == NOTRUMP { "NT" } else { SYM[self.strain as usize] };
        let x = match &self.doubled {
            Value::Number(n) => match n.as_i64().unwrap_or(0) {
                1 => " doubled",
                2 => " redoubled",
                _ => "",
            },
            Value::String(s) => match s.as_str() {
                "x" => " doubled",
                "xx" => " redoubled",
                _ => "",
            },
            _ => "",
        };
        let who = ["North", "East", "South", "West"][self.declarer as usize];
        format!("{}{st}{x} by {who}", self.level)
    }

    pub fn auction_text(&self) -> String {
        self.p["calls"].as_array().map(|a| a.iter().map(|c| c.as_str().unwrap_or("").trim_end_matches('~').to_uppercase().replace('P', "Pass")).collect::<Vec<_>>().join(" ")).unwrap_or_default()
    }

    pub fn play_text(&self) -> Vec<String> {
        let mut out = vec![];
        for (k, t) in self.tricks.iter().enumerate() {
            if t.cards.is_empty() {
                continue;
            }
            let cards: Vec<String> = t.cards.iter().enumerate().map(|(i, c)| format!("{} {}", seat_to_char(((t.leader as usize + i) % 4) as Seat), card_text(*c))).collect();
            out.push(format!("Trick {}: {}", k + 1, cards.join(", ")));
        }
        out
    }

    pub fn dummy_visible(&self) -> bool {
        self.step >= 1
    }

    pub fn declarer_tricks_so_far(&self) -> usize {
        self.tricks.iter().filter(|t| t.cards.len() == 4 && t.winner.is_some_and(|w| seat_is_ns(w) == seat_is_ns(self.declarer))).count()
    }

    pub fn evaluate(&self, card: Card) -> Option<Eval> {
        let (_seat, tr) = dd_cards::card_tricks(&self.hands, &self.tricks, self.step, Some(self.strain))?;
        let values: Vec<(String, i32)> = tr.iter().map(|(c, v)| (card_text(*c), *v)).collect();
        let best = tr.iter().map(|x| x.1).max()?;
        let mut best_cards: Vec<Card> = tr.iter().filter(|x| x.1 == best).map(|x| x.0).collect();
        best_cards.sort_by_key(|c| (c.suit, c.rank));
        let yours = tr.iter().find(|x| x.0 == card).map(|x| x.1);
        let line = dd_cards::line_text(&dd_cards::dd_line(&self.hands, &self.tricks, self.step, self.trump, best_cards[0], 2));
        Some(Eval { values, yours, best, best_cards: best_cards.iter().map(|c| card_text(*c)).collect(), lost: yours.map(|y| best - y), line, played_live: card_text(self.played) })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Eval {
    pub values: Vec<(String, i32)>,
    pub yours: Option<i32>,
    pub best: i32,
    pub best_cards: Vec<String>,
    pub lost: Option<i32>,
    pub line: String,
    pub played_live: String,
}

pub fn pretty(line: &str) -> String {
    let ch: Vec<char> = line.chars().collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut i = 0;
    while i < ch.len() {
        if "SHDC".contains(ch[i]) && i + 1 < ch.len() && "AKQJT23456789".contains(ch[i + 1]) && (i == 0 || !word(ch[i - 1])) && (i + 2 >= ch.len() || !word(ch[i + 2])) {
            out.push_str(SYM[suit_of(ch[i]) as usize]);
            out.push(ch[i + 1]);
            i += 2;
        } else {
            out.push(ch[i]);
            i += 1;
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct Trainer {
    pub pack: Vec<Value>,
    pub idx: i64,
    pub tried: i64,
    pub lost: i64,
    pub best_found: i64,
    pub answer: Option<Result<Eval, ()>>,
    pub chosen: Option<String>,
}

impl Trainer {
    pub fn new(pack: Vec<Value>) -> Trainer {
        let mut t = Trainer { pack, idx: -1, ..Default::default() };
        t.next();
        t
    }
    pub fn next(&mut self) {
        if self.pack.is_empty() {
            return;
        }
        self.idx = (self.idx + 1) % self.pack.len() as i64;
        self.answer = None;
        self.chosen = None;
    }
    pub fn pos(&self) -> Option<Position> {
        self.pack.get(self.idx as usize).map(Position::new)
    }
    pub fn answer(&mut self, k: usize) {
        if self.answer.is_some() {
            return;
        }
        let Some(p) = self.pos() else { return };
        let Some(card) = p.legal().get(k).cloned() else { return };
        self.chosen = Some(card_text(card));
        match p.evaluate(card) {
            None => self.answer = Some(Err(())),
            Some(r) => {
                self.tried += 1;
                self.lost += r.lost.unwrap_or(0) as i64;
                if r.lost.unwrap_or(0) == 0 {
                    self.best_found += 1;
                }
                self.answer = Some(Ok(r));
            }
        }
    }
}

pub fn lines(t: &Trainer) -> (Vec<String>, Vec<String>) {
    use crate::forms::wrap;
    let mut out = vec![];
    let Some(p) = t.pos() else {
        out.extend(wrap(&format!("No defence problems found ({}: backend.defence_trainer.make_pack, developer data that is not shipped; BIQ_TOOLS_DIR names its folder).", pack_path().display()), 90));
        return (out, vec![]);
    };
    out.push(format!("Contract: {}", p.contract_text()));
    out.extend(wrap(&format!("Auction: {}", p.auction_text()), 90));
    if p.dummy_visible() {
        out.push(format!("Dummy ({}): {}", ["North", "East", "South", "West"][p.dummy as usize], p.hand_text(p.dummy)));
    }
    out.push(format!("You ({}): {}", ["North", "East", "South", "West"][p.seat as usize], p.hand_text(p.seat)));
    out.push(String::new());
    out.push("Play so far:".into());
    let plays = p.play_text();
    if plays.is_empty() {
        out.push("(you are on lead)".into());
    }
    for l in plays {
        out.push(format!("  {l}"));
    }
    out.push(String::new());
    out.push(format!("Declarer has {} trick(s). Your card?", p.declarer_tricks_so_far()));
    let head = std::mem::take(&mut out);
    match &t.answer {
        None => {}
        Some(Err(())) => out.push("Could not solve this position.".into()),
        Some(Ok(r)) => {
            out.push(String::new());
            if r.lost.unwrap_or(0) == 0 {
                out.push("Best defence.".into());
            } else {
                out.extend(wrap(&format!("That gives away {} trick(s). Best: {}.", r.lost.unwrap_or(0), r.best_cards.join(", ")), 90));
            }
            let mut vals = r.values.clone();
            vals.sort_by(|a, b| b.1.cmp(&a.1));
            out.extend(wrap(&format!("Defensive tricks in the whole deal (double dummy) after each card: {}.", vals.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")), 90));
            out.extend(wrap(&format!("The solver's line after {}: {}", r.best_cards[0], pretty(&r.line)), 90));
            out.extend(wrap(&format!("All hands: N {} | E {} | S {} | W {}", p.hand_text(NORTH), p.hand_text(EAST), p.hand_text(SOUTH), p.hand_text(WEST)), 90));
            out.extend(wrap(&format!("The match played {} here and gave away {} trick(s).", r.played_live, p.p["loss"].as_i64().map(|x| x.to_string()).unwrap_or("?".into())), 90));
        }
    }
    (head, out)
}

pub fn buttons(t: &Trainer) -> (Vec<String>, bool) {
    match t.pos() {
        Some(p) if t.answer.is_none() => (p.legal().iter().map(|c| card_text(*c)).collect(), false),
        Some(p) => (p.legal().iter().map(|c| card_text(*c)).collect(), true),
        None => (vec![], false),
    }
}

pub fn score_line(t: &Trainer) -> String {
    if t.tried > 0 {
        format!("{} tried, best defence {}, tricks given away {} ({:.2} a problem)", t.tried, t.best_found, t.lost, t.lost as f64 / t.tried as f64)
    } else {
        format!("{} problems in the pack", t.pack.len())
    }
}
