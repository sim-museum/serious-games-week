// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fmt;

pub const RANKS: &[u8; 13] = b"23456789TJQKA";
pub const SUITS: &[u8; 4] = b"cdhs";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Card(pub u8);

impl Card {
    pub fn new(rank: u8, suit: u8) -> Card {
        Card(rank * 4 + suit)
    }
    pub fn rank(self) -> u8 {
        self.0 / 4
    }
    pub fn suit(self) -> u8 {
        self.0 % 4
    }
    pub fn parse(s: &str) -> Option<Card> {
        let b = s.as_bytes();
        if b.len() != 2 {
            return None;
        }
        let r = RANKS.iter().position(|&c| c == b[0])? as u8;
        let su = SUITS.iter().position(|&c| c == b[1])? as u8;
        Some(Card::new(r, su))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", RANKS[self.rank() as usize] as char, SUITS[self.suit() as usize] as char)
    }
}

pub fn parse_cards(s: &str) -> Option<Vec<Card>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| Card::parse(&s[i..i + 2])).collect()
}

#[derive(Clone, Debug)]
pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Deck {
        Deck { cards: (0..52).map(Card).collect() }
    }
    pub fn shuffle(&mut self, rng: &mut crate::rng::PyRandom) {
        rng.shuffle(&mut self.cards);
    }
    pub fn deal(&mut self, n: usize) -> Vec<Card> {
        let n = n.min(self.cards.len());
        self.cards.drain(..n).collect()
    }
}

impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

pub const HAND_TYPES: [&str; 9] = [
    "High Card", "Pair", "Two Pair", "Trips", "Straight", "Flush", "Full House", "Quads", "Straight Flush",
];

pub fn handtype(value: u32) -> &'static str {
    HAND_TYPES[(value >> 24) as usize]
}

pub(crate) fn pack(ty: u32, ranks: &[u32]) -> u32 {
    let mut v = ty << 24;
    for (i, &r) in ranks.iter().enumerate() {
        v |= r << (16 - 4 * i as u32);
    }
    v
}

fn eval5(c: &[Card; 5]) -> u32 {
    let mut cnt = [0u8; 13];
    let mut flush = true;
    for x in c {
        cnt[x.rank() as usize] += 1;
        flush &= x.suit() == c[0].suit();
    }
    let mut order: Vec<(u8, u32)> = (0..13u32).rev().filter(|&r| cnt[r as usize] > 0).map(|r| (cnt[r as usize], r)).collect();
    order.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let ranks: Vec<u32> = order.iter().map(|x| x.1).collect();
    let mut straight_high: Option<u32> = None;
    if order.len() == 5 {
        let hi = *ranks.iter().max().unwrap();
        let lo = *ranks.iter().min().unwrap();
        if hi - lo == 4 {
            straight_high = Some(hi);
        } else if hi == 12 && ranks.iter().filter(|&&r| r <= 3).count() == 4 {
            straight_high = Some(3);
        }
    }
    let top = order[0].0;
    match (straight_high, flush) {
        (Some(h), true) => pack(8, &[h]),
        _ if top == 4 => pack(7, &ranks[..2]),
        _ if top == 3 && order[1].0 == 2 => pack(6, &ranks[..2]),
        _ if flush => pack(5, &ranks),
        (Some(h), false) => pack(4, &[h]),
        _ if top == 3 => pack(3, &ranks),
        _ if top == 2 && order[1].0 == 2 => pack(2, &ranks),
        _ if top == 2 => pack(1, &ranks),
        _ => pack(0, &ranks),
    }
}

pub fn evaluate_slow(cards: &[Card]) -> u32 {
    let n = cards.len();
    assert!((5..=7).contains(&n), "need 5-7 cards");
    let mut best = 0;
    for mask in 0u32..(1 << n) {
        if mask.count_ones() != 5 {
            continue;
        }
        let mut h = [Card(0); 5];
        let mut k = 0;
        for (i, &c) in cards.iter().enumerate() {
            if mask >> i & 1 == 1 {
                h[k] = c;
                k += 1;
            }
        }
        best = best.max(eval5(&h));
    }
    best
}

pub fn evaluate(cards: &[Card]) -> u32 {
    crate::fast::evaluate(cards)
}
