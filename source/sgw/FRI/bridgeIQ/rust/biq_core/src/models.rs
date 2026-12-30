// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub type Suit = u8;
pub type Rank = u8;
pub type Seat = u8;

pub const SPADES: Suit = 0;
pub const HEARTS: Suit = 1;
pub const DIAMONDS: Suit = 2;
pub const CLUBS: Suit = 3;
pub const NOTRUMP: Suit = 4;

pub const NORTH: Seat = 0;
pub const EAST: Seat = 1;
pub const SOUTH: Seat = 2;
pub const WEST: Seat = 3;

const SUIT_CHARS: &[u8; 5] = b"SHDCN";
const RANK_CHARS: &[u8; 13] = b"AKQJT98765432";
const SEAT_CHARS: &[u8; 4] = b"NESW";

pub fn suit_from_char(c: char) -> Option<Suit> {
    SUIT_CHARS.iter().position(|&x| x == c.to_ascii_uppercase() as u8).map(|i| i as Suit)
}
pub fn suit_to_char(s: Suit) -> char {
    SUIT_CHARS[s as usize] as char
}
pub fn rank_from_str(s: &str) -> Option<Rank> {
    if s == "10" {
        return Some(4);
    }
    let mut it = s.chars();
    let c = it.next()?;
    if it.next().is_some() {
        return None;
    }
    RANK_CHARS.iter().position(|&x| x == c.to_ascii_uppercase() as u8).map(|i| i as Rank)
}
pub fn rank_to_char(r: Rank) -> char {
    RANK_CHARS[r as usize] as char
}
pub fn seat_from_char(c: char) -> Option<Seat> {
    SEAT_CHARS.iter().position(|&x| x == c.to_ascii_uppercase() as u8).map(|i| i as Seat)
}
pub fn seat_to_char(s: Seat) -> char {
    SEAT_CHARS[s as usize] as char
}
#[inline]
pub fn seat_next(s: Seat) -> Seat {
    (s + 1) & 3
}
#[inline]
pub fn seat_partner(s: Seat) -> Seat {
    (s + 2) & 3
}
#[inline]
pub fn seat_is_ns(s: Seat) -> bool {
    s & 1 == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vulnerability {
    None,
    NS,
    EW,
    Both,
}

impl Vulnerability {
    pub fn from_value(v: &str) -> Option<Self> {
        match v {
            "None" => Some(Self::None),
            "N-S" => Some(Self::NS),
            "E-W" => Some(Self::EW),
            "Both" => Some(Self::Both),
            _ => None,
        }
    }
    pub fn value(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::NS => "N-S",
            Self::EW => "E-W",
            Self::Both => "Both",
        }
    }
    pub fn is_vulnerable(self, seat: Seat) -> bool {
        match self {
            Self::None => false,
            Self::Both => true,
            Self::NS => seat_is_ns(seat),
            Self::EW => !seat_is_ns(seat),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

impl Card {
    pub fn new(suit: Suit, rank: Rank) -> Self {
        Card { suit, rank }
    }
    pub fn from_str(s: &str) -> Option<Self> {
        let mut it = s.chars();
        let suit = suit_from_char(it.next()?)?;
        let rank = rank_from_str(it.as_str())?;
        Some(Card { suit, rank })
    }
    pub fn to_str(self) -> String {
        format!("{}{}", suit_to_char(self.suit), rank_to_char(self.rank))
    }
    #[inline]
    pub fn code52(self) -> u8 {
        self.suit * 13 + self.rank
    }
    #[inline]
    pub fn from_code52(code: u8) -> Self {
        Card { suit: code / 13, rank: code % 13 }
    }
    #[inline]
    pub fn hcp(self) -> i32 {
        (4 - self.rank as i32).max(0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub cards: Vec<Card>,
}

impl Hand {
    pub fn from_pbn(pbn: &str) -> Option<Self> {
        let mut cards = Vec::new();
        for (suit_idx, suit_cards) in pbn.split('.').enumerate() {
            for ch in suit_cards.chars() {
                if ch == '-' {
                    continue;
                }
                let rank = rank_from_str(ch.encode_utf8(&mut [0; 4]))?;
                cards.push(Card::new(suit_idx as Suit, rank));
            }
        }
        Some(Hand { cards })
    }
    pub fn to_pbn(&self) -> String {
        let mut sorted = self.cards.clone();
        sorted.sort_by_key(|c| (c.suit, c.rank));
        let mut suits: [String; 4] = Default::default();
        for c in sorted {
            suits[c.suit as usize].push(rank_to_char(c.rank));
        }
        suits.iter().map(|s| if s.is_empty() { "-".to_string() } else { s.clone() }).collect::<Vec<_>>().join(".")
    }
    pub fn hcp(&self) -> i32 {
        self.cards.iter().map(|c| c.hcp()).sum()
    }
    pub fn suit_length(&self, suit: Suit) -> usize {
        self.cards.iter().filter(|c| c.suit == suit).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contract {
    pub level: u8,
    pub suit: Suit,
    pub doubled: bool,
    pub redoubled: bool,
    pub declarer: Seat,
}

impl Contract {
    pub fn to_str(&self) -> String {
        let s = if self.suit == NOTRUMP { "NT".to_string() } else { suit_to_char(self.suit).to_string() };
        let d = if self.redoubled { "XX" } else if self.doubled { "X" } else { "" };
        format!("{}{}{}", self.level, s, d)
    }
    pub fn target_tricks(&self) -> i32 {
        6 + self.level as i32
    }
}

pub fn trick_winner(cards: &[Card], leader: Seat, trump: Option<Suit>) -> Seat {
    let lead_suit = cards[0].suit;
    let mut winning_idx = 0usize;
    let mut winning = cards[0];
    for (i, &card) in cards.iter().enumerate().skip(1) {
        let is_trump = trump == Some(card.suit);
        let winning_is_trump = trump == Some(winning.suit);
        if is_trump && !winning_is_trump {
            winning_idx = i;
            winning = card;
        } else if is_trump && winning_is_trump && card.rank < winning.rank {
            winning_idx = i;
            winning = card;
        } else if !is_trump && !winning_is_trump && card.suit == lead_suit && card.rank < winning.rank {
            winning_idx = i;
            winning = card;
        }
    }
    ((leader as usize + winning_idx) % 4) as Seat
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bid {
    pub level: i64,
    pub suit: Option<Suit>,
    pub is_pass: bool,
    pub is_double: bool,
    pub is_redouble: bool,
    pub alert: bool,
    pub explanation: String,
    pub rule_reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trick {
    pub cards: Vec<Card>,
    pub leader: Seat,
    pub winner: Option<Seat>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardState {
    pub board_number: i64,
    pub dealer: Seat,
    pub vulnerability: Option<Vulnerability>,
    pub hands: [Option<Hand>; 4],
    pub auction: Vec<Bid>,
    pub contract: Option<Contract>,
    pub tricks: Vec<Trick>,
    pub current_trick: Option<Trick>,
    pub declarer_tricks: i64,
    pub defense_tricks: i64,
}

impl BoardState {
    pub fn hand(&self, seat: Seat) -> Option<&Hand> {
        self.hands[seat as usize].as_ref()
    }
    pub fn vul(&self) -> Vulnerability {
        self.vulnerability.unwrap_or(Vulnerability::None)
    }
}
