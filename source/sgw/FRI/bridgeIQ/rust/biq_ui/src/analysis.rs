// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::auction_inference as ai;
use biq_core::bidding_systems::get_system;
use biq_core::bidding_systems::BiddingSystem;
use biq_core::models::*;
use biq_core::play::signal_read::{self, SigRec};
use crate::beliefs::Posterior;
use std::collections::{BTreeMap, BTreeSet};

pub const BEGINNER: u8 = 0;
pub const INTERMEDIATE: u8 = 1;
pub const EXPERT: u8 = 2;
pub const DETAIL_NAMES: [&str; 3] = ["Beginner", "Intermediate", "Expert"];

pub const PANEL_LINE: u32 = 0x2c4a3a;
pub const MASTER_BG: u32 = 0xffd54a;
pub const ACC_GOLD: u32 = 0xd9b25b;
pub const ACC_GREEN: u32 = 0x3fb950;
pub const ACC_BLUE: u32 = 0x58a6ff;
pub const ACC_RED: u32 = 0xf85149;
pub const ACC_ORANGE: u32 = 0xf0883e;
pub const ACC_YELLOW: u32 = 0xffd84d;
pub const ACC_PURPLE: u32 = 0xa87fff;
pub const INK: u32 = 0xeef3f7;
pub const DIM: u32 = 0x9fb6cc;
pub const DIMMER: u32 = 0x7f96ac;
pub const FAINT: u32 = 0x5f7689;
pub const PINK: u32 = 0xff9a9a;
pub const CAUTION: u32 = 0xffcf6b;
pub const AMBER: u32 = 0xe8b06a;
pub(crate) const SUIT_SYM: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];
pub(crate) const SEAT_NAME: [&str; 4] = ["North", "East", "South", "West"];

pub(crate) fn suit_sym(s: Suit) -> &'static str {
    if s == NOTRUMP {
        "NT"
    } else {
        SUIT_SYM[s as usize]
    }
}
pub(crate) fn seat_ch(s: Seat) -> char {
    seat_to_char(s)
}
pub(crate) fn rch(r: Rank) -> char {
    rank_to_char(r)
}
pub(crate) fn is_ns(s: Seat) -> bool {
    seat_is_ns(s)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sp {
    pub t: String,
    pub fg: u32,
    pub bg: u32,
    pub bd: u32,
    pub dashed: bool,
    pub bold: bool,
    pub small: bool,
    pub italic: bool,
    pub rule: bool,
}
pub type Line = Vec<Sp>;

pub(crate) fn sp(t: &str) -> Sp {
    Sp { t: t.into(), fg: 0, ..Default::default() }
}
pub(crate) fn b(t: &str) -> Sp {
    Sp { t: t.into(), bold: true, ..Default::default() }
}
pub(crate) fn col(t: &str, c: u32) -> Sp {
    Sp { t: t.into(), fg: c, ..Default::default() }
}
pub(crate) fn colb(t: &str, c: u32) -> Sp {
    Sp { t: t.into(), fg: c, bold: true, ..Default::default() }
}
pub(crate) fn dim(t: &str) -> Sp {
    col(t, DIM)
}
pub(crate) fn it(t: &str) -> Sp {
    Sp { t: t.into(), italic: true, ..Default::default() }
}
pub(crate) fn chip(t: &str, bg: u32) -> Sp {
    Sp { t: t.into(), bg, fg: 0x06121f, bold: true, small: true, ..Default::default() }
}
pub(crate) fn glyph(c: Card) -> Sp {
    Sp { t: format!("{}{}", suit_sym(c.suit), rch(c.rank)), fg: crate::suittext::dark_rgb(c.suit as usize), bold: true, ..Default::default() }
}
pub(crate) fn rule() -> Line {
    vec![Sp { rule: true, ..Default::default() }]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pane {
    pub title: String,
    pub accent: u32,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandRow {
    pub known: Vec<Sp>,
    pub other: Vec<Sp>,
    pub trump: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandDoc {
    pub seat: Seat,
    pub title: String,
    pub accent: u32,
    pub shape: Vec<Sp>,
    pub rows: [HandRow; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Centre {
    pub cells: [Option<(Sp, Option<Sp>)>; 4],
    pub on_lead: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Analysis {
    pub contract: Pane,
    pub plan: Pane,
    pub count: Pane,
    pub coach: Pane,
    pub centre: Centre,
    pub hands: [HandDoc; 4],
    pub systems: String,
    pub legend: bool,
    pub post: Option<Posterior>,
    pub beliefs: [Vec<Line>; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Carding {
    pub udca: bool,
    pub count_reverse: bool,
    pub lavinthal: bool,
    pub trump_echo: bool,
    pub smith: u8,
    pub signals: bool,
}

pub const AS_BIQ_PLAYS: &str = "As the computer plays";
pub const CARDING_NAMES: [&str; 5] = [AS_BIQ_PLAYS, "Standard", "Upside-down", "Std + Lavinthal", "UDCA + Lavinthal"];
pub const SMITH_NAMES: [&str; 3] = ["Off", "Standard", "Reverse"];

#[derive(Clone, Copy, Debug)]
pub struct BiqSignals {
    pub udca: bool,
    pub signalling: bool,
}

pub fn carding_preset(name: &str, biq: BiqSignals, smith: u8) -> Carding {
    let base = |udca: bool, lav: bool| Carding { udca, count_reverse: udca, lavinthal: lav, trump_echo: true, smith: 0, signals: true };
    let mut c = match name {
        "Standard" => base(false, false),
        "Upside-down" => base(true, false),
        "Std + Lavinthal" => base(false, true),
        "UDCA + Lavinthal" => base(true, true),
        _ => Carding { udca: biq.udca, count_reverse: biq.udca, lavinthal: true, trump_echo: false, smith: 0, signals: biq.signalling },
    };
    c.smith = smith;
    c
}

type RS = BTreeSet<u8>;

pub struct Layout {
    pub known: [[Vec<Rank>; 4]; 4],
    pub inferred: [[RS; 4]; 4],
    pub voids: [[bool; 4]; 4],
    pub remaining_count: [i32; 4],
    pub unseen_by_suit: [i32; 4],
    pub all_played: BTreeSet<u8>,
    pub played: [BTreeSet<u8>; 4],
    pub rem_ranks: [RS; 4],
}

fn trick_list(board: &BoardState) -> Vec<(Vec<Card>, Seat)> {
    let mut v: Vec<(Vec<Card>, Seat)> = board.tricks.iter().map(|t| (t.cards.clone(), t.leader)).collect();
    if let Some(t) = &board.current_trick {
        v.push((t.cards.clone(), t.leader));
    }
    v
}

pub fn collect_play(board: &BoardState) -> ([BTreeSet<u8>; 4], [[bool; 4]; 4], BTreeSet<u8>) {
    let mut played: [BTreeSet<u8>; 4] = Default::default();
    let mut voids = [[false; 4]; 4];
    let mut all = BTreeSet::new();
    for (cards, leader) in trick_list(board) {
        if cards.is_empty() {
            continue;
        }
        let led = cards[0].suit;
        for (i, c) in cards.iter().enumerate() {
            let seat = ((leader as usize + i) % 4) as Seat;
            played[seat as usize].insert(c.code52());
            all.insert(c.code52());
            if c.suit != led {
                voids[seat as usize][led as usize] = true;
            }
        }
    }
    (played, voids, all)
}

pub fn remaining_ranks(all_played: &BTreeSet<u8>) -> [RS; 4] {
    let mut rem: [RS; 4] = std::array::from_fn(|_| (0..13u8).collect());
    for &c in all_played {
        rem[(c / 13) as usize].remove(&(c % 13));
    }
    rem
}

pub fn boss_rank(rem: &[RS; 4], suit: Suit) -> Option<Rank> {
    rem[suit as usize].iter().next().copied()
}

pub(crate) fn hand_cards(board: &BoardState, s: Seat) -> Vec<Card> {
    board.hands[s as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default()
}

pub fn known_layout(board: &BoardState, visible: &[bool; 4]) -> Layout {
    let (played, voids, all_played) = collect_play(board);
    let remaining_count: [i32; 4] = std::array::from_fn(|s| 13 - played[s].len() as i32);
    let mut seen: BTreeSet<u8> = all_played.clone();
    let mut vis_cards: [Vec<Card>; 4] = Default::default();
    for s in 0..4u8 {
        if visible[s as usize] {
            let cs = hand_cards(board, s);
            for c in &cs {
                seen.insert(c.code52());
            }
            vis_cards[s as usize] = cs;
        }
    }
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
    let mut remaining: Vec<Card> = vec![];
    let mut unseen_by_suit = [0i32; 4];
    for su in 0..4u8 {
        for r in 0..13u8 {
            let c = Card::new(su, r);
            if !seen.contains(&c.code52()) {
                remaining.push(c);
                unseen_by_suit[su as usize] += 1;
            }
        }
    }
    let cap: [i32; 4] = remaining_count;
    let mut proven: [Vec<Card>; 4] = Default::default();
    let mut changed = true;
    while changed && !remaining.is_empty() {
        changed = false;
        let mut still = vec![];
        for c in remaining.drain(..) {
            let cands: Vec<Seat> = hidden.iter().copied().filter(|&s| !voids[s as usize][c.suit as usize] && (proven[s as usize].len() as i32) < cap[s as usize]).collect();
            if cands.len() == 1 {
                proven[cands[0] as usize].push(c);
                changed = true;
            } else {
                still.push(c);
            }
        }
        remaining = still;
    }
    let mut known: [[Vec<Rank>; 4]; 4] = Default::default();
    let mut inferred: [[RS; 4]; 4] = Default::default();
    for s in 0..4usize {
        if visible[s] {
            for c in &vis_cards[s] {
                known[s][c.suit as usize].push(c.rank);
            }
        }
    }
    for &s in &hidden {
        for c in &proven[s as usize] {
            known[s as usize][c.suit as usize].push(c.rank);
            inferred[s as usize][c.suit as usize].insert(c.rank);
        }
    }
    for s in 0..4 {
        for su in 0..4 {
            known[s][su].sort();
        }
    }
    let rem_ranks = remaining_ranks(&all_played);
    Layout { known, inferred, voids, remaining_count, unseen_by_suit, all_played, played, rem_ranks }
}

pub type Cons = [Option<ai::SeatConstraints>; 4];

fn constraints_of(board: &BoardState, ns: Option<&BiddingSystem>, ew: Option<&BiddingSystem>) -> Cons {
    let tr = |t: &Trick| ai::Trick { cards: t.cards.clone(), leader: t.leader };
    let b = ai::Board { dealer: board.dealer, vulnerability: board.vul(), auction: board.auction.clone(), tricks: board.tricks.iter().map(tr).collect(), current_trick: board.current_trick.as_ref().map(tr) };
    let run = |sys: Option<&BiddingSystem>| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ai::infer_constraints(&b, sys))).ok();
    let (n, e) = (run(ns), run(ew));
    match (n, e) {
        (Some(n), Some(e)) => std::array::from_fn(|s| Some(if is_ns(s as Seat) { n[s].clone() } else { e[s].clone() })),
        _ => Default::default(),
    }
}

pub fn suit_length_text(seat: Seat, suit: Suit, visible: &[bool; 4], lay: &Layout, cons: &Cons) -> String {
    let known = &lay.known[seat as usize][suit as usize];
    if visible[seat as usize] {
        return if known.is_empty() { "void".into() } else { format!("{}", known.len()) };
    }
    if lay.voids[seat as usize][suit as usize] {
        return "void".into();
    }
    let (mut lo, mut hi) = (0i64, 13i64);
    if let Some(c) = &cons[seat as usize] {
        if let Some((l, h)) = c.get_len(suit as i64) {
            lo = l;
            hi = h;
        }
    }
    let inferred_total: i64 = (0..4usize).filter(|&h| !visible[h]).map(|h| lay.known[h][suit as usize].len() as i64).sum();
    let uncertain = (lay.unseen_by_suit[suit as usize] as i64 - inferred_total).max(0);
    lo = lo.max(known.len() as i64);
    hi = hi.min(known.len() as i64 + uncertain).min(lay.remaining_count[seat as usize] as i64);
    if lo > hi {
        lo = hi;
    }
    if lo == hi {
        return if lo == 0 { "void".into() } else { format!("{lo}") };
    }
    if lo <= 0 && hi >= 13 {
        return "?".into();
    }
    if hi >= 7 && lo >= 5 {
        return format!("{lo}+");
    }
    format!("{lo}-{hi}")
}

pub fn original_shape(board: &BoardState, seat: Seat, visible: &[bool; 4], lay: &Layout, cons: &Cons) -> [Option<i32>; 4] {
    let (played, _, _) = collect_play(board);
    let mut pn = [0i32; 4];
    for &c in &played[seat as usize] {
        pn[(c / 13) as usize] += 1;
    }
    let mut out = [None; 4];
    for su in 0..4u8 {
        let txt = suit_length_text(seat, su, visible, lay, cons);
        let cur = if txt == "void" {
            Some(0)
        } else if !txt.is_empty() && txt.chars().all(|c| c.is_ascii_digit()) {
            txt.parse::<i32>().ok()
        } else {
            None
        };
        if let Some(c) = cur {
            out[su as usize] = Some(c + pn[su as usize]);
        }
    }
    out
}

fn shape_spans(shape: &[Option<i32>; 4]) -> Vec<Sp> {
    if shape.iter().all(|x| x.is_none()) {
        return vec![];
    }
    let mut v = vec![col("shape  ", 0x7f93a6)];
    for su in 0..4usize {
        v.push(col(SUIT_SYM[su], crate::suittext::dark_rgb(su)));
        v.push(sp(&match shape[su] {
            Some(n) => format!("{n}  "),
            None => "?  ".into(),
        }));
    }
    v
}

pub fn winners_in_hand(held: &[Rank], rem: &RS) -> RS {
    let mut wins = RS::new();
    for r in rem {
        if held.contains(r) {
            wins.insert(*r);
        } else {
            break;
        }
    }
    wins
}

pub fn stopper_rank(held: &[Rank]) -> Option<Rank> {
    let n = held.len();
    if held.contains(&0) {
        return Some(0);
    }
    if held.contains(&1) && n >= 2 {
        return Some(1);
    }
    if held.contains(&2) && n >= 3 {
        return Some(2);
    }
    if held.contains(&3) && n >= 4 {
        return Some(3);
    }
    None
}

pub fn side_top_tricks(side: (Seat, Seat), visible: &[bool; 4], lay: &Layout) -> Option<i32> {
    if !(visible[side.0 as usize] && visible[side.1 as usize]) {
        return None;
    }
    let mut total = 0;
    for su in 0..4usize {
        let a = &lay.known[side.0 as usize][su];
        let c = &lay.known[side.1 as usize][su];
        let held: RS = a.iter().chain(c.iter()).copied().collect();
        let cap = a.len().max(c.len());
        let mut run = 0usize;
        for r in &lay.rem_ranks[su] {
            if held.contains(r) && run < cap {
                run += 1;
            } else {
                break;
            }
        }
        total += run as i32;
    }
    Some(total)
}

pub fn losing_trick_count(known: &[Vec<Rank>; 4]) -> i32 {
    let mut losers = 0;
    for su in 0..4 {
        for r in known[su].iter().take(3) {
            if !matches!(r, 0..=2) {
                losers += 1;
            }
        }
    }
    losers
}

pub fn suit_loser_ranks(held: &[Rank], rem: &RS) -> RS {
    if held.is_empty() {
        return RS::new();
    }
    let mut hs = held.to_vec();
    hs.sort();
    let live: Vec<Rank> = rem.iter().copied().collect();
    let n = 3.min(hs.len());
    let missing = live.iter().take(n).filter(|r| !hs.contains(r)).count();
    if missing == 0 {
        return RS::new();
    }
    hs[hs.len() - missing..].iter().copied().collect()
}

pub(crate) fn holder_of(lay: &Layout, suit: Suit, rank: Option<Rank>) -> Option<Seat> {
    let r = rank?;
    (0..4u8).find(|&s| lay.known[s as usize][suit as usize].contains(&r))
}

pub fn finesse_hints(declarer: Option<Seat>, dummy: Option<Seat>, visible: &[bool; 4], lay: &Layout) -> Vec<String> {
    let (Some(d), Some(m)) = (declarer, dummy) else { return vec![] };
    if !visible[d as usize] || !visible[m as usize] {
        return vec![];
    }
    let mut out = vec![];
    for su in 0..4usize {
        let hs: RS = lay.known[d as usize][su].iter().chain(lay.known[m as usize][su].iter()).copied().collect();
        let l = hs.len();
        let sym = SUIT_SYM[su];
        if hs.contains(&0) && hs.contains(&1) && !hs.contains(&2) && l >= 7 {
            if l >= 9 {
                out.push(format!("{sym}: {l} cards missing Q \u{2014} play for the drop (9-never)."));
            } else if l == 8 {
                out.push(format!("{sym}: 8 cards missing Q \u{2014} finesse (~50%, 8-ever)."));
            }
        } else if hs.contains(&0) && hs.contains(&2) && !hs.contains(&1) && l >= 3 {
            out.push(format!("{sym}: missing K \u{2014} finesse the Q (~50%)."));
        } else if hs.contains(&1) && hs.contains(&3) && !hs.contains(&0) && !hs.contains(&2) && l >= 3 {
            out.push(format!("{sym}: missing A & Q \u{2014} finesse, ~50% each."));
        }
    }
    out
}

fn declaring_losers(declarer: Option<Seat>, dummy: Option<Seat>, visible: &[bool; 4], lay: &Layout) -> Option<i32> {
    let (d, m) = (declarer?, dummy?);
    if !visible[d as usize] || !visible[m as usize] {
        return None;
    }
    let mut total = 0;
    for su in 0..4usize {
        let a = &lay.known[d as usize][su];
        let c = &lay.known[m as usize][su];
        let longer = if a.len() >= c.len() { a } else { c };
        total += suit_loser_ranks(longer, &lay.rem_ranks[su]).len() as i32;
    }
    Some(total)
}

#[derive(Debug, Default)]
pub struct Squeeze {
    pub threats: Vec<(Suit, Seat)>,
    pub busy: Vec<Seat>,
    pub stype: Option<&'static str>,
    pub rectified: Option<bool>,
    pub losers: Option<i32>,
}

pub fn squeeze_threats(declarer: Option<Seat>, dummy: Option<Seat>, visible: &[bool; 4], lay: &Layout, trump: Option<Suit>) -> Option<Squeeze> {
    let (d, m) = (declarer?, dummy?);
    if !visible[d as usize] || !visible[m as usize] {
        return None;
    }
    let defenders: Vec<Seat> = (0..4u8).filter(|&s| is_ns(s) != is_ns(d)).collect();
    let mut threats: Vec<(Suit, Seat)> = vec![];
    let mut menace: BTreeMap<Suit, &str> = BTreeMap::new();
    for su in 0..4u8 {
        let dk = &lay.known[d as usize][su as usize];
        let mk = &lay.known[m as usize][su as usize];
        if dk.is_empty() && mk.is_empty() {
            continue;
        }
        let Some(boss) = boss_rank(&lay.rem_ranks, su) else { continue };
        if dk.contains(&boss) || mk.contains(&boss) {
            continue;
        }
        if let Some(h) = holder_of(lay, su, Some(boss)) {
            if defenders.contains(&h) {
                threats.push((su, h));
                menace.insert(su, if !dk.is_empty() && mk.is_empty() { "declarer" } else if !mk.is_empty() && dk.is_empty() { "dummy" } else { "both" });
            }
        }
    }
    let mut order: Vec<Seat> = vec![];
    let mut cnt: BTreeMap<Seat, i32> = BTreeMap::new();
    for (_, h) in &threats {
        if !cnt.contains_key(h) {
            order.push(*h);
        }
        *cnt.entry(*h).or_insert(0) += 1;
    }
    let busy: Vec<Seat> = order.into_iter().filter(|h| cnt[h] >= 2).collect();
    let losers = declaring_losers(declarer, dummy, visible, lay);
    let rectified = losers.map(|l| l == 1);
    let mut stype = None;
    if !threats.is_empty() {
        stype = Some(if trump.is_some() && !lay.rem_ranks[trump.unwrap() as usize].is_empty() {
            "trump"
        } else if busy.len() >= 2 {
            "double"
        } else if threats.len() >= 2 && busy.len() == 1 {
            let hands: BTreeSet<&str> = threats.iter().map(|(s, _)| menace[s]).filter(|h| *h != "both").collect();
            if hands.len() == 2 {
                "criss-cross"
            } else {
                "simple"
            }
        } else {
            "simple/positional"
        });
    }
    Some(Squeeze { threats, busy, stype, rectified, losers })
}

fn opening_leader(board: &BoardState, declarer: Seat) -> Seat {
    if let Some(t) = board.tricks.first() {
        return t.leader;
    }
    if let Some(t) = &board.current_trick {
        return t.leader;
    }
    (declarer + 1) % 4
}

fn threat_suit(board: &BoardState, declarer: Seat) -> Option<Suit> {
    let lead;
    if let Some(t0) = board.tricks.first() {
        if t0.cards.is_empty() {
            return None;
        }
        if is_ns(t0.leader) == is_ns(declarer) {
            return None;
        }
        lead = Some(t0.cards[0]);
    } else if let Some(ct) = &board.current_trick {
        lead = if !ct.cards.is_empty() && is_ns(ct.leader) != is_ns(declarer) { Some(ct.cards[0]) } else { None };
    } else {
        lead = None;
    }
    lead.map(|c| c.suit)
}

fn est_length(seat: Seat, suit: Suit, visible: &[bool; 4], lay: &Layout, cons: &Cons) -> f64 {
    if visible[seat as usize] {
        return lay.known[seat as usize][suit as usize].len() as f64;
    }
    if lay.voids[seat as usize][suit as usize] {
        return 0.0;
    }
    let (mut lo, mut hi) = (0i64, 13i64);
    if let Some(c) = &cons[seat as usize] {
        if let Some((l, h)) = c.get_len(suit as i64) {
            lo = l;
            hi = h;
        }
    }
    let known = lay.known[seat as usize][suit as usize].len() as i64;
    lo = lo.max(known);
    hi = hi.min(lay.unseen_by_suit[suit as usize] as i64 + known);
    if lo > hi {
        lo = hi;
    }
    (lo + hi) as f64 / 2.0
}

fn knockout_entry(lay: &Layout, danger: Seat, threat: Suit, visible: &[bool; 4]) -> Option<(Suit, Rank)> {
    for su in 0..4u8 {
        if su != threat && lay.known[danger as usize][su as usize].contains(&0) {
            return Some((su, 0));
        }
    }
    if visible[danger as usize] {
        for su in 0..4u8 {
            if su != threat && lay.known[danger as usize][su as usize].contains(&1) {
                return Some((su, 1));
            }
        }
    }
    None
}

pub struct Danger {
    pub seat: Seat,
    pub threat: Suit,
    pub knockout: Option<(Suit, Rank)>,
    pub ruff: bool,
}

pub fn danger_info(board: &BoardState, contract: Option<&Contract>, declarer: Option<Seat>, visible: &[bool; 4], lay: &Layout, cons: &Cons) -> Option<Danger> {
    let (c, d) = (contract?, declarer?);
    if c.suit != NOTRUMP {
        let trump = c.suit;
        if lay.rem_ranks[trump as usize].is_empty() {
            return None;
        }
        for def in (0..4u8).filter(|&s| is_ns(s) != is_ns(d)) {
            if lay.voids[def as usize][trump as usize] {
                continue;
            }
            for su in 0..4u8 {
                if su != trump && lay.voids[def as usize][su as usize] {
                    return Some(Danger { seat: def, threat: su, knockout: None, ruff: true });
                }
            }
        }
        return None;
    }
    let threat = threat_suit(board, d)?;
    let leader = opening_leader(board, d);
    let defs: Vec<Seat> = (0..4u8).filter(|&s| is_ns(s) != is_ns(d)).collect();
    let (a, bb) = (defs[0], defs[1]);
    let (ea, eb) = (est_length(a, threat, visible, lay, cons), est_length(bb, threat, visible, lay, cons));
    let ds = if (ea - eb).abs() < 0.5 {
        if defs.contains(&leader) {
            leader
        } else if ea >= eb {
            a
        } else {
            bb
        }
    } else if ea > eb {
        a
    } else {
        bb
    };
    Some(Danger { seat: ds, threat, knockout: knockout_entry(lay, ds, threat, visible), ruff: false })
}

pub struct HoldUp {
    pub suit: Suit,
    pub combined: i32,
    pub n_total: i32,
    pub remaining: i32,
}

pub fn holdup_rule_of_seven(board: &BoardState, contract: Option<&Contract>, declarer: Option<Seat>, dummy: Option<Seat>, visible: &[bool; 4], lay: &Layout) -> Option<HoldUp> {
    let (c, d, m) = (contract?, declarer?, dummy?);
    if c.suit != NOTRUMP || !visible[d as usize] || !visible[m as usize] {
        return None;
    }
    let threat = threat_suit(board, d)?;
    if !lay.known[d as usize][threat as usize].contains(&0) && !lay.known[m as usize][threat as usize].contains(&0) {
        return None;
    }
    let (played, _, _) = collect_play(board);
    let orig = |s: Seat| lay.known[s as usize][threat as usize].len() as i32 + played[s as usize].iter().filter(|&&c| c / 13 == threat).count() as i32;
    let combined = orig(d) + orig(m);
    let n_total = (7 - combined).max(0);
    let mut rounds = 0;
    for t in &board.tricks {
        if !t.cards.is_empty() && t.cards[0].suit == threat {
            rounds += 1;
        }
    }
    if let Some(ct) = &board.current_trick {
        if !ct.cards.is_empty() && ct.cards[0].suit == threat {
            rounds += 1;
        }
    }
    Some(HoldUp { suit: threat, combined, n_total, remaining: (n_total - rounds).max(0) })
}

pub struct R11 {
    pub card: Card,
    pub higher: i32,
    pub seen: i32,
    pub hidden: i32,
}

pub fn rule_of_eleven(board: &BoardState, visible: &[bool; 4]) -> Option<R11> {
    let (lead, leader);
    if let Some(t0) = board.tricks.first().filter(|t| !t.cards.is_empty()) {
        lead = t0.cards[0];
        leader = t0.leader;
    } else if board.tricks.is_empty() && board.current_trick.as_ref().is_some_and(|c| !c.cards.is_empty()) {
        let ct = board.current_trick.as_ref().unwrap();
        lead = ct.cards[0];
        leader = ct.leader;
    } else {
        return None;
    }
    let pip = 14 - lead.rank as i32;
    if pip > 9 {
        return None;
    }
    let higher = 11 - pip;
    if higher <= 0 {
        return None;
    }
    let mut seen = 0;
    for s in 0..4u8 {
        if !visible[s as usize] || s == leader {
            continue;
        }
        if board.hands[s as usize].is_none() {
            continue;
        }
        seen += hand_cards(board, s).iter().filter(|c| c.suit == lead.suit && (14 - c.rank as i32) > pip).count() as i32;
    }
    Some(R11 { card: lead, higher, seen, hidden: (higher - seen).max(0) })
}

pub fn py_round(x: f64) -> i64 {
    x.round_ties_even() as i64
}

pub fn honour_placement(board: &BoardState, visible: &[bool; 4], lay: &Layout, post: Option<&Posterior>) -> Vec<(Suit, Rank, String)> {
    let mut out = vec![];
    let (_, voids, all) = collect_play(board);
    let mut seen = all;
    for s in 0..4u8 {
        if visible[s as usize] {
            for c in hand_cards(board, s) {
                seen.insert(c.code52());
            }
        }
    }
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
    let cap = lay.remaining_count;
    let vacant: Vec<i32> = (0..4usize).map(|s| (lay.remaining_count[s] - (0..4).map(|x| lay.known[s][x].len() as i32).sum::<i32>()).max(0)).collect();
    for su in 0..4u8 {
        for r in 0..4u8 {
            if seen.contains(&Card::new(su, r).code52()) {
                continue;
            }
            let cands: Vec<Seat> = hidden.iter().copied().filter(|&s| !voids[s as usize][su as usize] && cap[s as usize] > 0).collect();
            if cands.is_empty() {
                continue;
            }
            let label = if cands.len() == 1 {
                format!("{} (proven)", seat_ch(cands[0]))
            } else {
                let bay = post.and_then(|p| p.honour.get(&(su, r))).filter(|m| !m.is_empty());
                let mut pcts: Vec<(Seat, i64)> = if let Some(m) = bay {
                    cands.iter().map(|&s| (s, py_round(100.0 * m.get(&s).copied().unwrap_or(0.0)))).collect()
                } else {
                    let tot = cands.iter().map(|&s| vacant[s as usize]).sum::<i32>();
                    let tot = if tot == 0 { 1 } else { tot };
                    cands.iter().map(|&s| (s, py_round(100.0 * vacant[s as usize] as f64 / tot as f64))).collect()
                };
                pcts.sort_by_key(|x| -x.1);
                if cands.len() == 2 && is_ns(cands[0]) == is_ns(cands[1]) && pcts[0].1 == pcts[1].1 {
                    (if is_ns(cands[0]) { "N/S" } else { "E/W" }).to_string()
                } else {
                    pcts.iter().map(|(s, p)| format!("{} {}%", seat_ch(*s), p)).collect::<Vec<_>>().join(" ")
                }
            };
            out.push((su, r, label));
        }
    }
    out
}

fn honour_color(p: f64) -> Option<u32> {
    if p > 0.85 {
        Some(ACC_GREEN)
    } else if p > 0.70 {
        Some(ACC_ORANGE)
    } else if p > 0.55 {
        Some(ACC_RED)
    } else {
        None
    }
}

fn honour_hint_map(board: &BoardState, visible: &[bool; 4], lay: &Layout, post: Option<&Posterior>) -> BTreeMap<(Seat, Suit), Vec<Sp>> {
    let mut acc: BTreeMap<(Seat, Suit), Vec<Sp>> = BTreeMap::new();
    for (su, r, label) in honour_placement(board, visible, lay, post) {
        if label.contains("proven") {
            continue;
        }
        let ch: Vec<char> = label.chars().collect();
        let mut i = 0;
        while i < ch.len() {
            if "NESW".contains(ch[i]) {
                let mut j = i + 1;
                let ws = j;
                while j < ch.len() && ch[j].is_whitespace() {
                    j += 1;
                }
                if j > ws {
                    let ds = j;
                    while j < ch.len() && ch[j].is_ascii_digit() {
                        j += 1;
                    }
                    if j > ds && j < ch.len() && ch[j] == '%' {
                        let pc: i64 = ch[ds..j].iter().collect::<String>().parse().unwrap_or(0);
                        if let (Some(seat), Some(c)) = (seat_from_char(ch[i]), honour_color(pc as f64 / 100.0)) {
                            acc.entry((seat, su)).or_default().push(colb(&rch(r).to_string(), c));
                        }
                        i = j;
                        continue;
                    }
                }
            }
            i += 1;
        }
    }
    acc
}

const HONOUR_VAL: u8 = 3;

#[derive(Clone, Debug)]
pub struct Read {
    pub seat: Seat,
    pub trick: i64,
    pub card: Card,
    pub suit: Suit,
    pub tag: &'static str,
    pub meaning: String,
    pub kind: &'static str,
    pub honest: Option<bool>,
    pub expected: Option<Card>,
}

pub(crate) fn card_from_c52(c: i32) -> Card {
    Card::new((c / 13) as u8, (c % 13) as u8)
}

pub(crate) fn live_ranks_of_suit(board: &BoardState, suit: Suit, upto: usize, before: &[Card]) -> Vec<Rank> {
    let mut seen = RS::new();
    for (j, t) in board.tricks.iter().enumerate() {
        if j >= upto {
            break;
        }
        for c in &t.cards {
            if c.suit == suit {
                seen.insert(c.rank);
            }
        }
    }
    for c in before {
        if c.suit == suit {
            seen.insert(c.rank);
        }
    }
    (0..13u8).filter(|r| !seen.contains(r)).collect()
}

pub(crate) fn is_high(card: Card, live: &[Rank]) -> bool {
    match live.iter().position(|&r| r == card.rank) {
        Some(i) => i * 2 + 1 < live.len(),
        None => false,
    }
}

fn interpret(attitude: bool, high: bool, cfg: &Carding, is_trump: bool) -> (&'static str, String) {
    if attitude {
        let positive = if !cfg.udca { high } else { !high };
        return if positive { ("enc", "encourages".into()) } else { ("disc", "discourages".into()) };
    }
    if is_trump && cfg.trump_echo {
        let odd = if !cfg.count_reverse { high } else { !high };
        return if odd { ("ruff", "3 trumps (echo)".into()) } else { ("te", "even trumps".into()) };
    }
    let even = if !cfg.count_reverse { high } else { !high };
    if even {
        ("even", "even count".into())
    } else {
        ("odd", "odd count".into())
    }
}

fn interpret_discard(card: Card, trump: Option<Suit>, cfg: &Carding, live: &[Rank]) -> (&'static str, String) {
    let suit = card.suit;
    let high = is_high(card, live);
    if cfg.lavinthal {
        let cands: Vec<Suit> = (0..4u8).filter(|&s| s != suit && Some(s) != trump).collect();
        if cands.len() == 2 {
            let target = if high { cands[0] } else { cands[1] };
            return ("sp", format!("suit-pref \u{2192} {}", suit_sym(target)));
        }
    }
    let positive = if !cfg.udca { high } else { !high };
    if positive {
        ("enc", format!("likes {}", suit_sym(suit)))
    } else {
        ("disc", format!("not {}", suit_sym(suit)))
    }
}

fn holding_at_suit(board: &BoardState, seat: Seat, suit: Suit, trick_index: usize, visible: &[bool; 4]) -> Option<Vec<Rank>> {
    if !visible[seat as usize] || board.hands[seat as usize].is_none() {
        return None;
    }
    let mut held: Vec<Rank> = hand_cards(board, seat).iter().filter(|c| c.suit == suit).map(|c| c.rank).collect();
    for (j, t) in board.tricks.iter().enumerate() {
        if j < trick_index {
            continue;
        }
        for (p, c) in t.cards.iter().enumerate() {
            if ((t.leader as usize + p) % 4) as Seat == seat && c.suit == suit {
                held.push(c.rank);
            }
        }
    }
    held.sort();
    Some(held)
}

type Honest = (Option<bool>, Option<Card>);

fn honest_from_spots(spots: &[Rank], want_high: bool, played: Rank, suit: Suit) -> Honest {
    if spots.len() < 2 {
        return (None, None);
    }
    let expected = if want_high { spots[0] } else { spots[spots.len() - 1] };
    if expected == played {
        (Some(true), None)
    } else {
        (Some(false), Some(Card::new(suit, expected)))
    }
}

fn spots_or_all(held: &[Rank]) -> Vec<Rank> {
    let mut s: Vec<Rank> = held.iter().copied().filter(|&r| r > HONOUR_VAL).collect();
    if s.is_empty() {
        s = held.to_vec();
    }
    s.sort();
    s
}

fn attitude_discard_honest(board: &BoardState, seat: Seat, card: Card, ti: usize, cfg: &Carding, visible: &[bool; 4]) -> Honest {
    let Some(held) = holding_at_suit(board, seat, card.suit, ti, visible) else { return (None, None) };
    let spots = spots_or_all(&held);
    let like = held.iter().any(|&r| r <= HONOUR_VAL);
    let want_high = if !cfg.udca { like } else { !like };
    honest_from_spots(&spots, want_high, card.rank, card.suit)
}

fn sp_val(r: Rank) -> i32 {
    match r {
        0 => 4,
        1 => 3,
        2 => 2,
        3 => 1,
        _ => 0,
    }
}

fn suit_pref_honest(board: &BoardState, seat: Seat, target: Suit, other: Suit, ti: usize, visible: &[bool; 4]) -> Honest {
    let (Some(ht), Some(ho)) = (holding_at_suit(board, seat, target, ti, visible), holding_at_suit(board, seat, other, ti, visible)) else { return (None, None) };
    let vt: i32 = ht.iter().map(|&r| sp_val(r)).sum();
    let vo: i32 = ho.iter().map(|&r| sp_val(r)).sum();
    if vt == vo {
        (None, None)
    } else {
        (Some(vt > vo), None)
    }
}

fn trump_echo_honest(board: &BoardState, seat: Seat, card: Card, ti: usize, cfg: &Carding, trump: Suit, visible: &[bool; 4]) -> Honest {
    let Some(held) = holding_at_suit(board, seat, trump, ti, visible) else { return (None, None) };
    let odd = held.len() % 2 == 1;
    let want_high = if !cfg.count_reverse { odd } else { !odd };
    let mut s = held.clone();
    s.sort();
    honest_from_spots(&s, want_high, card.rank, trump)
}

fn smith_honest(board: &BoardState, seat: Seat, card: Card, ti: usize, lead_suit: Suit, want_high_like: bool, visible: &[bool; 4]) -> Honest {
    let Some(held) = holding_at_suit(board, seat, lead_suit, ti, visible) else { return (None, None) };
    let like = held.len() >= 3 || held.iter().any(|&r| r <= HONOUR_VAL);
    let want_high = if want_high_like { like } else { !like };
    let cs = holding_at_suit(board, seat, card.suit, ti, visible).unwrap_or_default();
    let spots = spots_or_all(&cs);
    honest_from_spots(&spots, want_high, card.rank, card.suit)
}

pub(crate) fn convention_card(rec: &SigRec, hand: &BTreeSet<i32>, udca: bool) -> Option<i32> {
    use biq_core::play::signals;
    let suit = rec.suit;
    let in_suit: Vec<i32> = hand.iter().copied().filter(|&c| c / 13 == suit).collect();
    if signal_read::could_win(rec.suit, rec.trump, &rec.before, &in_suit) {
        return None;
    }
    let mut spots: Vec<i32> = in_suit.iter().copied().filter(|&c| c % 13 > 4).collect();
    if spots.is_empty() {
        spots = in_suit.clone();
    }
    if spots.len() < 2 {
        return None;
    }
    let high;
    if rec.attitude {
        let ranks: Vec<i32> = in_suit.iter().map(|&c| c % 13).collect();
        let like = signals::attitude_like(Some(rec.lead % 13), &ranks, rec.trump.is_some());
        high = like != udca;
    } else {
        if *signals::SELECTIVE && rec.dummy_known {
            let hidden = [0i32, 1]
                .iter()
                .filter(|&&r| {
                    let code = suit * 13 + r;
                    if *signals::COMMON_VIEW {
                        !rec.seen.contains(&code)
                    } else {
                        !(rec.seen.contains(&code) || hand.contains(&code))
                    }
                })
                .count() as i64;
            if !signals::count_wanted(hidden) {
                return spots.iter().copied().max_by_key(|&c| c % 13);
            }
        }
        high = (in_suit.len() % 2 == 0) != udca;
        if *signals::COMMON_VIEW && high && rec.before.len() < 3 && spots.iter().any(|&c| c % 13 != 5) {
            spots.retain(|&c| c % 13 != 5);
        }
    }
    spots.sort_by_key(|&c| c % 13);
    Some(if high { spots[0] } else { spots[spots.len() - 1] })
}

fn dishonest_map(recs: &[SigRec], board: &BoardState, signaller: Seat, visible: &[bool; 4], cfg: &Carding) -> BTreeMap<(i64, i32), i32> {
    let mut out = BTreeMap::new();
    if !visible[signaller as usize] || board.hands[signaller as usize].is_none() {
        return out;
    }
    let actual: BTreeSet<i32> = hand_cards(board, signaller).iter().map(|c| c.code52() as i32).collect();
    for rec in recs {
        let mut hand = actual.clone();
        hand.extend(rec.played.iter().map(|(_, c)| *c));
        let conv = match convention_card(rec, &hand, cfg.udca) {
            None => continue,
            Some(c) if c == rec.card52 => continue,
            Some(c) => c,
        };
        let in_suit: Vec<i32> = hand.iter().copied().filter(|&c| c / 13 == rec.suit).collect();
        let mut spots: Vec<i32> = in_suit.iter().copied().filter(|&c| c % 13 > 4).collect();
        if spots.is_empty() {
            spots = in_suit;
        }
        let lowest = spots.iter().copied().max_by_key(|&c| c % 13).unwrap_or(-1);
        if (conv == lowest) == (rec.card52 == lowest) {
            continue;
        }
        out.insert((rec.trick, rec.card52), conv);
    }
    out
}

pub struct SigCtx<'a> {
    pub board: &'a BoardState,
    pub declarer: Seat,
    pub trump: Option<Suit>,
    pub carding: &'a dyn Fn(Seat) -> Carding,
    pub visible: &'a [bool; 4],
}

pub(crate) fn smith_reads(c: &SigCtx) -> (Vec<Read>, BTreeSet<(i64, u8)>) {
    let (mut out, mut used) = (vec![], BTreeSet::new());
    if c.trump.is_some() {
        return (out, used);
    }
    let tricks = &c.board.tricks;
    if tricks.is_empty() || tricks[0].cards.is_empty() {
        return (out, used);
    }
    let lead_suit = tricks[0].cards[0].suit;
    let leader0 = tricks[0].leader;
    let decl_ns = is_ns(c.declarer);
    let mut done: BTreeSet<Seat> = BTreeSet::new();
    for (j, t) in tricks.iter().enumerate() {
        if t.cards.len() < 4 {
            continue;
        }
        if is_ns(t.leader) != decl_ns {
            continue;
        }
        let d_suit = t.cards[0].suit;
        if d_suit == lead_suit {
            continue;
        }
        for p in 0..4usize {
            let seat = ((t.leader as usize + p) % 4) as Seat;
            if is_ns(seat) == decl_ns || done.contains(&seat) {
                continue;
            }
            let cd = t.cards[p];
            if cd.suit != d_suit {
                continue;
            }
            done.insert(seat);
            if cd.rank <= HONOUR_VAL {
                continue;
            }
            let cfg = (c.carding)(seat);
            if cfg.smith == 0 {
                continue;
            }
            let live = live_ranks_of_suit(c.board, d_suit, j, &t.cards[..p]);
            let mut high = is_high(cd, &live);
            let is_leader = seat == leader0;
            let want_high_like = !(cfg.smith == 2 && is_leader);
            if !want_high_like {
                high = !high;
            }
            let who = if is_leader { "lead" } else { "3rd" };
            let (tag, meaning) = if high { ("enc", format!("likes {} ({who}, continue)", suit_sym(lead_suit))) } else { ("disc", format!("shift from {} ({who})", suit_sym(lead_suit))) };
            let (honest, expected) = smith_honest(c.board, seat, cd, j, lead_suit, want_high_like, c.visible);
            out.push(Read { seat, trick: j as i64, card: cd, suit: d_suit, tag, meaning, kind: "smith", honest, expected });
            used.insert((j as i64, cd.code52()));
        }
    }
    (out, used)
}

fn completed_discard_reads(c: &SigCtx, defenders: &[Seat]) -> Vec<Read> {
    let mut out = vec![];
    for (j, t) in c.board.tricks.iter().enumerate() {
        if t.cards.len() < 4 {
            continue;
        }
        let led = t.cards[0].suit;
        for p in 0..4usize {
            let seat = ((t.leader as usize + p) % 4) as Seat;
            if !defenders.contains(&seat) {
                continue;
            }
            let cd = t.cards[p];
            if cd.suit == led || Some(cd.suit) == c.trump {
                continue;
            }
            let cfg = (c.carding)(seat);
            let live = live_ranks_of_suit(c.board, cd.suit, j, &t.cards[..p]);
            let (tag, meaning) = interpret_discard(cd, c.trump, &cfg, &live);
            let (mut honest, mut expected) = (None, None);
            if tag == "enc" || tag == "disc" {
                (honest, expected) = attitude_discard_honest(c.board, seat, cd, j, &cfg, c.visible);
            } else if tag == "sp" {
                let cands: Vec<Suit> = (0..4u8).filter(|&s| s != cd.suit && Some(s) != c.trump).collect();
                if cands.len() == 2 {
                    let hi = is_high(cd, &live);
                    let (target, other) = if hi { (cands[0], cands[1]) } else { (cands[1], cands[0]) };
                    (honest, expected) = suit_pref_honest(c.board, seat, target, other, j, c.visible);
                }
            }
            out.push(Read { seat, trick: j as i64, card: cd, suit: cd.suit, tag, meaning, kind: "dsc", honest, expected });
        }
    }
    out
}

fn ruff_lead_reads(c: &SigCtx) -> Vec<Read> {
    let mut out = vec![];
    let Some(trump) = c.trump else { return out };
    let (_, voids, all) = collect_play(c.board);
    if remaining_ranks(&all)[trump as usize].is_empty() {
        return out;
    }
    let tricks = &c.board.tricks;
    let mut shown: [BTreeMap<Suit, usize>; 4] = Default::default();
    for (j, t) in tricks.iter().enumerate() {
        if t.cards.len() < 4 {
            continue;
        }
        let led = t.cards[0].suit;
        for (p, cd) in t.cards.iter().enumerate() {
            let st = ((t.leader as usize + p) % 4) as usize;
            if cd.suit != led && !shown[st].contains_key(&led) {
                shown[st].insert(led, j);
            }
        }
    }
    let defenders: Vec<Seat> = (0..4u8).filter(|&s| is_ns(s) != is_ns(c.declarer)).collect();
    for (j, t) in tricks.iter().enumerate() {
        if t.cards.len() < 4 {
            continue;
        }
        let ldr = t.leader;
        if !defenders.contains(&ldr) {
            continue;
        }
        let led = t.cards[0].suit;
        if led == trump {
            continue;
        }
        let partner = seat_partner(ldr);
        let Some(&ve) = shown[partner as usize].get(&led) else { continue };
        if ve >= j || voids[partner as usize][trump as usize] {
            continue;
        }
        let cands: Vec<Suit> = (0..4u8).filter(|&s| s != led && s != trump).collect();
        if cands.len() != 2 {
            continue;
        }
        let live = live_ranks_of_suit(c.board, led, j, &[]);
        let high = is_high(t.cards[0], &live);
        let (target, other) = if high { (cands[0], cands[1]) } else { (cands[1], cands[0]) };
        let (honest, expected) = suit_pref_honest(c.board, ldr, target, other, j, c.visible);
        out.push(Read { seat: ldr, trick: j as i64, card: t.cards[0], suit: led, tag: "sp", meaning: format!("ruff-return \u{2192} {}", suit_sym(target)), kind: "ruflead", honest, expected });
    }
    out
}

pub fn signal_reads(c: &SigCtx) -> Vec<Read> {
    let defenders: Vec<Seat> = (0..4u8).filter(|&s| is_ns(s) != is_ns(c.declarer)).collect();
    let mut out = vec![];
    let (smith, smith_used) = smith_reads(c);
    out.extend(smith);
    for &d in &defenders {
        let recs = signal_read::read(c.board, seat_partner(d), c.declarer, c.trump).unwrap_or_default();
        let cfg = (c.carding)(d);
        let dishonest = dishonest_map(&recs, c.board, d, c.visible, &cfg);
        for rec in &recs {
            if smith_used.contains(&(rec.trick, rec.card52 as u8)) {
                continue;
            }
            let card = card_from_c52(rec.card52);
            let suit = rec.suit as u8;
            let before: Vec<Card> = rec.before.iter().map(|&x| card_from_c52(x)).collect();
            let live = live_ranks_of_suit(c.board, suit, rec.trick as usize, &before);
            let high = is_high(card, &live);
            let is_trump = c.trump == Some(suit);
            let (tag, meaning) = interpret(rec.attitude, high, &cfg, is_trump);
            let mut rd = Read { seat: d, trick: rec.trick, card, suit, tag, meaning, kind: if rec.attitude { "att" } else { "cnt" }, honest: None, expected: None };
            if c.visible[d as usize] {
                if is_trump {
                    (rd.honest, rd.expected) = trump_echo_honest(c.board, d, card, rec.trick as usize, &cfg, c.trump.unwrap(), c.visible);
                } else if let Some(&e) = dishonest.get(&(rec.trick, rec.card52)) {
                    rd.honest = Some(false);
                    rd.expected = Some(card_from_c52(e));
                } else {
                    rd.honest = Some(true);
                }
            }
            out.push(rd);
        }
    }
    out.extend(completed_discard_reads(c, &defenders));
    out.extend(ruff_lead_reads(c));
    out.retain(|r| (c.carding)(r.seat).signals);
    out.sort_by_key(|r| r.trick);
    out
}

pub fn pending_read(board: &BoardState, declarer: Seat, trump: Option<Suit>, carding: &dyn Fn(Seat) -> Carding, seat: Seat, card: Card) -> Option<Read> {
    let mut b = board.clone();
    let hand = b.hands[seat as usize].as_mut()?;
    let at = hand.cards.iter().position(|c| *c == card)?;
    hand.cards.remove(at);
    let mut t = b.current_trick.take().filter(|t| !t.cards.is_empty()).unwrap_or(Trick { cards: vec![], leader: seat, winner: None });
    if t.cards.len() >= 4 || ((t.leader as usize + t.cards.len()) % 4) as Seat != seat {
        return None;
    }
    t.cards.push(card);
    let led = t.cards[0].suit;
    let filler = (0..4u8).find(|&x| x != led && Some(x) != trump)?;
    if Some(led) == trump && card.suit == led && t.cards.len() < 4 {
        let gone: BTreeSet<u8> = b.tricks.iter().chain(std::iter::once(&t)).flat_map(|x| x.cards.iter()).chain(b.hands[seat as usize].iter().flat_map(|h| h.cards.iter())).filter(|c| c.suit == led).map(|c| c.rank).collect();
        if let Some(r) = (0..card.rank).find(|r| !gone.contains(r)) {
            t.cards.push(Card::new(led, r));
        }
    }
    while t.cards.len() < 4 {
        t.cards.push(Card::new(filler, 12));
    }
    b.tricks.push(t);
    let ti = (b.tricks.len() - 1) as i64;
    let visible = [true; 4];
    let sc = SigCtx { board: &b, declarer, trump, carding, visible: &visible };
    signal_reads(&sc).into_iter().find(|r| r.seat == seat && r.trick == ti && r.card == card)
}

pub struct CurRead {
    pub card: Card,
    pub tag: &'static str,
    pub meaning: String,
}

pub fn current_trick_reads(board: &BoardState, declarer: Option<Seat>, trump: Option<Suit>, carding: &dyn Fn(Seat) -> Carding) -> BTreeMap<Seat, CurRead> {
    let mut out = BTreeMap::new();
    let (Some(ct), Some(declarer)) = (&board.current_trick, declarer) else { return out };
    let cards = &ct.cards;
    if cards.len() < 2 {
        return out;
    }
    let led = cards[0].suit;
    let upto = board.tricks.len();
    for p in 1..cards.len() {
        let seat = ((ct.leader as usize + p) % 4) as Seat;
        if is_ns(seat) == is_ns(declarer) {
            continue;
        }
        let c = cards[p];
        let cfg = carding(seat);
        if !cfg.signals {
            continue;
        }
        let (tag, meaning);
        if c.suit == led {
            if c.rank <= HONOUR_VAL {
                continue;
            }
            let attitude = is_ns(ct.leader) == is_ns(seat);
            let live = live_ranks_of_suit(board, led, upto, &cards[..p]);
            let is_trump = trump == Some(led);
            (tag, meaning) = interpret(attitude, is_high(c, &live), &cfg, is_trump);
        } else if trump == Some(c.suit) {
            continue;
        } else {
            let live = live_ranks_of_suit(board, c.suit, upto, &cards[..p]);
            (tag, meaning) = interpret_discard(c, trump, &cfg, &live);
        }
        out.insert(seat, CurRead { card: c, tag, meaning });
    }
    out
}

fn tag_color(tag: &str) -> u32 {
    match tag {
        "enc" => 0x7ad17a,
        "disc" => 0xe08a8a,
        "even" => 0x8ab8e0,
        "odd" => 0xd9b36b,
        "sp" => 0xd6a3e8,
        "ruff" => 0xe8b06a,
        "te" => 0x8ab8e0,
        _ => DIM,
    }
}

fn tag_sp(tag: &str) -> Sp {
    Sp { t: tag.into(), fg: tag_color(tag), bold: true, small: true, ..Default::default() }
}

fn signal_chip(rd: &Read, out: &mut Vec<Sp>) {
    let short = match rd.tag {
        "enc" => "likes",
        "disc" => "drop",
        "even" => "even",
        "odd" => "odd",
        "ruff" => "3\u{b7}ruff",
        "te" => "tr-ct",
        "sp" => "S-pref",
        "smith" => "Smith",
        _ => "",
    };
    let label = if short.is_empty() { if rd.meaning.is_empty() { rd.tag.to_string() } else { rd.meaning.clone() } } else { short.to_string() };
    let c = if matches!(rd.tag, "enc" | "disc" | "even" | "odd" | "sp" | "ruff" | "te") { tag_color(rd.tag) } else { ACC_BLUE };
    out.push(chip(&label, c));
    if rd.honest == Some(false) {
        out.push(chip("\u{2717}", ACC_RED));
    }
}

pub struct Input<'a> {
    pub board: &'a BoardState,
    pub contract: Option<Contract>,
    pub declarer: Option<Seat>,
    pub dummy: Option<Seat>,
    pub visible: [bool; 4],
    pub ns_sys: Option<&'a BiddingSystem>,
    pub ew_sys: Option<&'a BiddingSystem>,
    pub detail: u8,
    pub carding_ns: &'a str,
    pub carding_ew: &'a str,
    pub smith: u8,
    pub biq: BiqSignals,
    pub systems: String,
}

fn render_known(ranks: &[Rank], suit: Suit, winners: &RS, boss: Option<Rank>, entries: &RS, stoppers: &RS, knockout: &RS, cross: &RS, inferred: &RS, losers: &RS) -> Vec<Sp> {
    if ranks.is_empty() {
        return vec![col("\u{2014}", FAINT)];
    }
    let c = crate::suittext::dark_rgb(suit as usize);
    let mut parts = vec![];
    for &r in ranks {
        if !parts.is_empty() {
            parts.push(sp(" "));
        }
        let mut s = Sp { t: rch(r).to_string(), fg: c, ..Default::default() };
        if boss == Some(r) {
            s.bg = MASTER_BG;
            s.fg = 0x06121f;
            s.bold = true;
        } else if winners.contains(&r) {
            s.bd = ACC_GREEN;
            s.bold = true;
        } else if losers.contains(&r) {
            s.bd = ACC_RED;
        } else if inferred.contains(&r) {
            s.bd = ACC_YELLOW;
            s.dashed = true;
        }
        parts.push(s);
        if entries.contains(&r) {
            parts.push(chip("E", ACC_GREEN));
        }
        if stoppers.contains(&r) {
            parts.push(chip("S", ACC_BLUE));
        }
        if knockout.contains(&r) {
            parts.push(chip("KO", ACC_RED));
        }
        if cross.contains(&r) {
            parts.push(chip("\u{2192}", ACC_ORANGE));
        }
    }
    parts
}

pub(crate) fn split_odds(missing: i32) -> Option<(&'static str, i32)> {
    Some(match missing {
        2 => ("1-1", 52),
        3 => ("2-1", 78),
        4 => ("3-1", 50),
        5 => ("3-2", 68),
        6 => ("4-2", 48),
        7 => ("4-3", 62),
        _ => return None,
    })
}

fn set1(r: Option<Rank>) -> RS {
    r.into_iter().collect()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Extra {
    pub seed: Option<u64>,
    pub zoom_hidden: bool,
    pub quiz: bool,
}

pub fn render(inp: &Input) -> Analysis {
    render_with(inp, &Extra::default())
}

pub fn render_with(inp: &Input, ex: &Extra) -> Analysis {
    let board = inp.board;
    let mut a = Analysis { systems: inp.systems.clone(), legend: true, ..Default::default() };
    for s in 0..4u8 {
        a.hands[s as usize].seat = s;
        a.hands[s as usize].title = SEAT_NAME[s as usize].into();
        a.hands[s as usize].accent = PANEL_LINE;
        for su in 0..4 {
            a.hands[s as usize].rows[su].known = vec![col("\u{2014}", FAINT)];
        }
    }
    a.contract = Pane { title: "Contract / Tricks".into(), accent: ACC_GOLD, lines: vec![] };
    a.plan = Pane { title: "Plan".into(), accent: ACC_GREEN, lines: vec![] };
    a.count = Pane { title: "Count / Honours".into(), accent: ACC_BLUE, lines: vec![] };
    a.coach = Pane { title: "Coaching / Signals".into(), accent: ACC_ORANGE, lines: vec![] };
    if board.hands.iter().all(|h| h.is_none()) {
        a.contract.lines.push(vec![sp("No board.")]);
        return a;
    }
    let visible = inp.visible;
    let detail = inp.detail;
    let contract = inp.contract;
    let (declarer, dummy) = (inp.declarer, inp.dummy);
    let trump: Option<Suit> = contract.filter(|c| c.suit != NOTRUMP).map(|c| c.suit);
    let cons = constraints_of(board, inp.ns_sys, inp.ew_sys);
    let lay = known_layout(board, &visible);
    let rem = &lay.rem_ranks;
    let carding = |s: Seat| carding_preset(if is_ns(s) { inp.carding_ns } else { inp.carding_ew }, inp.biq, inp.smith);

    let post: Option<Posterior> = if (detail == EXPERT || ex.zoom_hidden || ex.quiz) && !visible.iter().all(|&v| v) {
        crate::beliefs::compute(board, contract, declarer, &visible, &lay, &cons, &carding, ex.seed)
    } else {
        None
    };
    let danger = if detail != BEGINNER { danger_info(board, contract.as_ref(), declarer, &visible, &lay, &cons) } else { None };
    let squeeze = if detail == EXPERT { squeeze_threats(declarer, dummy, &visible, &lay, trump) } else { None };

    let mut sig_map: BTreeMap<(Seat, Suit), Read> = BTreeMap::new();
    let mut hint_map: BTreeMap<(Seat, Suit), Vec<Sp>> = BTreeMap::new();
    let mut reads: Vec<Read> = vec![];
    if let (Some(d), true) = (declarer, contract.is_some()) {
        let sc = SigCtx { board, declarer: d, trump, carding: &carding, visible: &visible };
        reads = signal_reads(&sc);
        if detail != BEGINNER {
            for r in &reads {
                sig_map.insert((r.seat, r.suit), r.clone());
            }
            hint_map = honour_hint_map(board, &visible, &lay, post.as_ref());
        }
    }

    for s in 0..4u8 {
        let h = &mut a.hands[s as usize];
        let mut role = String::new();
        let mut accent = PANEL_LINE;
        if declarer == Some(s) {
            role.push_str(" \u{b7} Declarer");
            accent = ACC_GOLD;
        } else if dummy == Some(s) {
            role.push_str(" \u{b7} Dummy");
            accent = ACC_GOLD;
        } else if declarer.is_some_and(|d| is_ns(s) != is_ns(d)) {
            accent = ACC_GREEN;
        }
        let is_danger = danger.as_ref().is_some_and(|d| d.seat == s);
        if is_danger {
            role.push_str("  \u{26a0} danger");
            accent = ACC_RED;
        }
        h.accent = accent;
        if squeeze.as_ref().is_some_and(|q| q.busy.contains(&s)) {
            role.push_str("  \u{25c6} busy");
        }
        let n_left = lay.remaining_count[s as usize];
        let mut hcp = String::new();
        if visible[s as usize] && board.hands[s as usize].is_some() {
            hcp = format!("  {} HCP", board.hands[s as usize].as_ref().unwrap().hcp());
        } else if detail != BEGINNER {
            if let Some(c) = &cons[s as usize] {
                if (c.hcp_min, c.hcp_max) != (0, 37) {
                    hcp = format!("  {}-{} HCP", c.hcp_min, c.hcp_max);
                }
            }
        }
        h.title = format!("{}{}  ({} cards){}", SEAT_NAME[s as usize], role, n_left, hcp);
        h.shape = shape_spans(&original_shape(board, s, &visible, &lay, &cons));
        for su in 0..4u8 {
            let known = &lay.known[s as usize][su as usize];
            let boss = boss_rank(rem, su);
            let wins: RS = if detail != BEGINNER {
                winners_in_hand(known, &rem[su as usize])
            } else {
                match boss {
                    Some(b) if known.contains(&b) => set1(Some(b)),
                    _ => RS::new(),
                }
            };
            let (mut entries, mut stoppers) = (RS::new(), RS::new());
            if detail != BEGINNER {
                if declarer == Some(s) || dummy == Some(s) {
                    entries = set1(wins.iter().next().copied());
                }
                if trump.is_none() {
                    if let Some(sr) = stopper_rank(known) {
                        if Some(sr) != boss {
                            stoppers = set1(Some(sr));
                        }
                    }
                }
            }
            let mut knockout = RS::new();
            if let Some(d) = &danger {
                if is_danger {
                    if let Some((ks, kr)) = d.knockout {
                        if ks == su {
                            knockout = set1(Some(kr));
                        }
                    }
                }
            }
            let mut cross = RS::new();
            if detail == EXPERT && (declarer == Some(s) || dummy == Some(s)) {
                let mate = if dummy == Some(s) { declarer } else { dummy };
                if let Some(m) = mate {
                    if m != s && !known.is_empty() {
                        if let Some(bb) = boss_rank(rem, su) {
                            if lay.known[m as usize][su as usize].contains(&bb) && !known.contains(&bb) {
                                cross = set1(known.iter().max().copied());
                            }
                        }
                    }
                }
            }
            let inferred = &lay.inferred[s as usize][su as usize];
            let mut losers = RS::new();
            if detail != BEGINNER && (declarer == Some(s) || dummy == Some(s)) {
                losers = suit_loser_ranks(known, &rem[su as usize]).difference(&wins).copied().collect();
            }
            let known_sp = render_known(known, su, &wins, boss, &entries, &stoppers, &knockout, &cross, inferred, &losers);
            let other = if detail == BEGINNER {
                if !visible[s as usize] && lay.voids[s as usize][su as usize] {
                    vec![dim("void")]
                } else {
                    vec![]
                }
            } else {
                let rng = suit_length_text(s, su, &visible, &lay, &cons);
                let mut v = vec![dim(&rng)];
                if let Some(l) = post.as_ref().and_then(|p| p.likely_len(s, su)) {
                    if !visible[s as usize] && l.to_string() != rng {
                        v.push(sp(" "));
                        v.push(Sp { t: format!("\u{2248}{l}"), fg: ACC_BLUE, small: true, ..Default::default() });
                    }
                }
                if !visible[s as usize] && !lay.voids[s as usize][su as usize] {
                    let mut held = RS::new();
                    for x in 0..4usize {
                        held.extend(lay.known[x][su as usize].iter().copied());
                    }
                    let floating: Vec<Rank> = rem[su as usize].difference(&held).copied().collect();
                    if (1..=6).contains(&floating.len()) {
                        let glyphs: String = floating.iter().map(|&r| rch(r)).collect();
                        v.push(sp(" "));
                        v.push(col(&format!("\u{2194}{glyphs}"), ACC_PURPLE));
                    }
                }
                if let Some(rd) = sig_map.get(&(s, su)) {
                    v.push(sp(" "));
                    signal_chip(rd, &mut v);
                }
                if let Some(hint) = hint_map.get(&(s, su)) {
                    v.push(sp(" "));
                    v.extend(hint.iter().cloned());
                }
                v
            };
            h.rows[su as usize] = HandRow { known: known_sp, other, trump: trump == Some(su) };
        }
    }

    match &contract {
        None => a.contract.lines.push(vec![sp("Auction in progress.")]),
        Some(c) => {
            let dec = declarer.map(seat_ch).unwrap_or(seat_ch(c.declarer));
            let (dt, df) = (board.declarer_tricks, board.defense_tricks);
            let need = (c.target_tricks() as i64 - dt).max(0);
            let def_need = ((14 - c.target_tricks()) as i64 - df).max(0);
            let vul = match board.vul() {
                Vulnerability::None => "NONE",
                Vulnerability::NS => "NS",
                Vulnerability::EW => "EW",
                Vulnerability::Both => "BOTH",
            };
            a.contract.lines = vec![
                vec![b(&c.to_str()), sp(&format!(" by {dec}"))],
                vec![sp("Declarer tricks: "), b(&dt.to_string()), sp("\u{3000}Defence: "), b(&df.to_string())],
                vec![b("The race:"), sp(" declarer needs "), b(&need.to_string()), sp(" more, defence needs "), b(&def_need.to_string()), sp(" to beat it.")],
                vec![dim(&format!("Vul: {vul}"))],
            ];
        }
    }

    if let (Some(c), Some(d)) = (&contract, declarer) {
        let mut lines: Vec<Line> = vec![];
        let note = crate::coach::coaching_note_play(board, contract, Some(d), &visible, &lay);
        if !note.is_empty() {
            lines.push(vec![colb("Coach:", ACC_GOLD), sp(&format!(" {note}"))]);
        }
        if visible[d as usize] {
            let line = crate::coach::line_summary(&crate::coach::narrate_board(board, contract, d), 3);
            if !line.is_empty() {
                lines.push(vec![colb("Line:", ACC_GREEN), sp(&format!(" {line}"))]);
            }
        }
        if let Some(m) = dummy {
            if let Some(tt) = side_top_tricks((d, m), &visible, &lay) {
                lines.push(vec![sp("Top tricks (declaring side): "), b(&tt.to_string())]);
            }
        }
        let mut per_suit = vec![];
        let mut ltot = 0;
        for su in 0..4usize {
            let holds: Vec<&Vec<Rank>> = [Some(d), dummy].iter().flatten().filter(|&&hs| visible[hs as usize]).map(|&hs| &lay.known[hs as usize][su]).collect();
            if holds.is_empty() {
                continue;
            }
            let mut longer = holds[0];
            for h in &holds {
                if h.len() > longer.len() {
                    longer = h;
                }
            }
            let n = suit_loser_ranks(longer, &rem[su]).difference(&winners_in_hand(longer, &rem[su])).count() as i32;
            ltot += n;
            if n > 0 {
                per_suit.push(format!("{}{n}", SUIT_SYM[su]));
            }
        }
        if !per_suit.is_empty() {
            lines.push(vec![col(&format!("Losers: {}", per_suit.join(" ")), ACC_RED), sp(&format!(" (total {ltot})"))]);
        }
        if trump.is_none() {
            lines.push(vec![sp("NT: count winners, develop the rest in your longest suit \u{2014} build before you cash.")]);
        } else {
            let t = trump.unwrap();
            if visible[d as usize] && board.hands[d as usize].is_some() {
                let ltc = losing_trick_count(&lay.known[d as usize]);
                lines.push(vec![sp("Declarer losers (LTC): "), b(&ltc.to_string())]);
            }
            lines.push(vec![it("Shall I draw trumps? If not, why not?")]);
            if let Some(m) = dummy {
                if visible[d as usize] && visible[m as usize] {
                    let held = (lay.known[d as usize][t as usize].len() + lay.known[m as usize][t as usize].len()) as i32;
                    let out = (rem[t as usize].len() as i32 - held).max(0);
                    if let Some((split, pct)) = split_odds(out) {
                        lines.push(vec![sp("Trumps out: "), b(&out.to_string()), sp(&format!(" \u{2014} likely {split} ({pct}%)"))]);
                    }
                    let defs: Vec<Seat> = (0..4u8).filter(|&s| s != d && s != m).collect();
                    let voided: Vec<Seat> = defs.iter().copied().filter(|&x| lay.voids[x as usize][t as usize]).collect();
                    let facing: Vec<Seat> = defs.iter().copied().filter(|&x| visible[x as usize]).collect();
                    if voided.len() == 1 {
                        let other = defs.iter().copied().find(|x| !voided.contains(x)).unwrap();
                        lines.push(vec![col("Defenders' trumps: ", ACC_GREEN), Sp { t: seat_ch(voided[0]).to_string(), fg: ACC_GREEN, bold: true, ..Default::default() }, col(" void \u{2192} ", ACC_GREEN), colb(&seat_ch(other).to_string(), ACC_GREEN), col(&format!(" holds all {out}."), ACC_GREEN)]);
                    } else if !facing.is_empty() {
                        let mut v = vec![col("Defenders' trumps: ", ACC_GREEN)];
                        for (i, x) in defs.iter().enumerate() {
                            if i > 0 {
                                v.push(col(" \u{b7} ", ACC_GREEN));
                            }
                            if visible[*x as usize] {
                                v.push(colb(&format!("{} {}", seat_ch(*x), lay.known[*x as usize][t as usize].len()), ACC_GREEN));
                            } else {
                                v.push(col(&format!("{} ?", seat_ch(*x)), ACC_GREEN));
                            }
                        }
                        lines.push(v);
                    }
                }
            }
            let boss_t = boss_rank(rem, t);
            let holder = holder_of(&lay, t, boss_t);
            let opp = boss_t.is_some() && holder.is_some_and(|h| Some(h) != declarer && Some(h) != dummy);
            if opp {
                lines.push(vec![col(&format!("Opponent holds the master trump ({}{}) \u{2014} keep trump control.", suit_sym(t), rch(boss_t.unwrap())), CAUTION)]);
            } else if boss_t.is_some() {
                lines.push(vec![sp("Trump master is yours \u{2014} draw trumps unless you need a ruff/entry.")]);
            }
        }
        if detail != BEGINNER {
            let mut out = vec![];
            for (hs, tag) in [(Some(d), "decl"), (dummy, "dummy")] {
                let Some(hs) = hs else { continue };
                if !visible[hs as usize] {
                    continue;
                }
                let suits: String = (0..4u8).filter(|&su| boss_rank(rem, su).is_some_and(|bb| lay.known[hs as usize][su as usize].contains(&bb))).map(|su| SUIT_SYM[su as usize]).collect();
                if !suits.is_empty() {
                    out.push(format!("{tag} {suits}"));
                }
            }
            if !out.is_empty() {
                lines.push(vec![sp(&format!("Entries: {}", out.join("; ")))]);
            }
        }
        if let Some(dg) = &danger {
            let ds = seat_ch(dg.seat);
            if dg.ruff {
                lines.push(vec![col(&format!("Danger: {ds} is void in {} and can ruff \u{2014} draw trumps before conceding the lead.", suit_sym(dg.threat)), PINK)]);
            } else {
                lines.push(vec![col(&format!("Danger hand: {ds} (can run {}) \u{2014} keep off lead, don't finesse into {ds}.", suit_sym(dg.threat)), PINK)]);
            }
            if let Some((ks, kr)) = dg.knockout {
                lines.push(vec![col(&format!("Knock out {ds}'s {}{} before {} sets up.", suit_sym(ks), rch(kr), suit_sym(dg.threat)), PINK)]);
            }
        }
        if detail != BEGINNER {
            if let Some(hu) = holdup_rule_of_seven(board, Some(c), declarer, dummy, &visible, &lay) {
                if hu.n_total <= 0 {
                    lines.push(vec![sp(&format!("Hold-up: win {}A now (Rule of 7 = 0).", suit_sym(hu.suit)))]);
                } else {
                    lines.push(vec![sp(&format!("Hold up {}A \u{2014} Rule of 7: 7\u{2212}{} = duck ", suit_sym(hu.suit), hu.combined)), b(&hu.n_total.to_string()), sp(" ("), b(&hu.remaining.to_string()), sp(" left).")]);
                }
            }
        }
        if detail == EXPERT {
            for h in finesse_hints(declarer, dummy, &visible, &lay) {
                lines.push(vec![dim(&h)]);
            }
        }
        if crate::coach::is_play_start(board) {
            if let Some(plan) = crate::coach::whole_deal_plan(board, contract, Some(d), &visible, &lay) {
                lines.push(rule());
                let pl = crate::coach::plan_lines(&plan);
                lines.push(vec![b(&pl[0])]);
                for t in &pl[1..] {
                    lines.push(vec![sp(t)]);
                }
            }
        }
        a.plan.lines = lines;
    }

    if detail == BEGINNER {
        a.count.lines.push(vec![dim("Counting aids appear at Intermediate / Expert detail.")]);
    } else {
        let unseen = 40 - (0..4u8).filter(|&s| visible[s as usize]).map(|s| board.hands[s as usize].as_ref().map(|h| h.hcp()).unwrap_or(0)).sum::<i32>();
        let mut head = vec![sp("Unseen HCP "), b(&unseen.to_string())];
        for s in 0..4u8 {
            if visible[s as usize] {
                continue;
            }
            head.push(sp(" \u{b7} "));
            match &cons[s as usize] {
                Some(c) if (c.hcp_min, c.hcp_max) != (0, 37) => head.push(sp(&format!("{}\u{a0}{}-{}", seat_ch(s), c.hcp_min, c.hcp_max))),
                _ => head.push(sp(&format!("{}\u{a0}?", seat_ch(s)))),
            }
        }
        a.count.lines.push(head);
        if detail == EXPERT {
            let mut hdr = vec![sp("   ")];
            for su in 0..4usize {
                hdr.push(Sp { t: format!("{}  ", SUIT_SYM[su]), bold: true, ..Default::default() });
            }
            hdr.push(sp("cards"));
            a.count.lines.push(hdr);
            for s in 0..4u8 {
                let mut row = vec![b(&format!("{}  ", seat_ch(s)))];
                for su in 0..4u8 {
                    row.push(sp(&format!("{}  ", suit_length_text(s, su, &visible, &lay, &cons))));
                }
                row.push(sp(&lay.remaining_count[s as usize].to_string()));
                a.count.lines.push(row);
            }
            let hp = honour_placement(board, &visible, &lay, post.as_ref());
            if !hp.is_empty() {
                let mut head = vec![b("Missing honours")];
                if let Some(p) = &post {
                    head.push(Sp { t: format!(" (Bayes, {} worlds)", p.samples), fg: ACC_BLUE, small: true, ..Default::default() });
                }
                a.count.lines.push(head);
                let labels: Vec<String> = hp.iter().map(|(su, r, l)| format!("{}{}: {}", SUIT_SYM[*su as usize], rch(*r), l)).collect();
                a.count.lines.push(vec![sp(&labels.join(" \u{b7} "))]);
            }
            if let Some(p) = &post {
                let mut shp = vec![];
                for s in (0..4u8).filter(|&s| !visible[s as usize]) {
                    let Some(lt) = &p.length[s as usize] else { continue };
                    let best: Vec<String> = (0..4u8).map(|su| if lt[su as usize].is_empty() { "?".to_string() } else { p.likely_len(s, su).map(|l| l.to_string()).unwrap_or_else(|| "?".into()) }).collect();
                    shp.push(format!("{} {}", seat_ch(s), best.join("-")));
                }
                if !shp.is_empty() {
                    a.count.lines.push(vec![b("Likely shape "), dim("(\u{2660}\u{2665}\u{2666}\u{2663})")]);
                    a.count.lines.push(vec![sp(&shp.join(" \u{b7} "))]);
                }
            }
            if let Some(q) = &squeeze {
                if !q.threats.is_empty() {
                    let tl: Vec<String> = q.threats.iter().map(|(su, d)| format!("{}({})", SUIT_SYM[*su as usize], seat_ch(*d))).collect();
                    let mut line = vec![b("Threats "), sp(&tl.join(" "))];
                    if let Some(st) = q.stype {
                        line.push(col(&format!(" [{st}]"), ACC_PURPLE));
                    }
                    if !q.busy.is_empty() {
                        let bb: Vec<String> = q.busy.iter().map(|d| seat_ch(*d).to_string()).collect();
                        line.push(col(&format!(" \u{2014} {} is busy", bb.join("/")), AMBER));
                    }
                    a.count.lines.push(line);
                    match (q.rectified, q.losers) {
                        (Some(true), _) => a.count.lines.push(vec![col("Count rectified (1 loser left) \u{2014} squeeze operates now.", ACC_GREEN)]),
                        (Some(false), Some(l)) => a.count.lines.push(vec![col(&format!("Rectify the count: duck {} more (\u{2500}\u{2500}{l} losers left).", (l - 1).max(0)), AMBER)]),
                        _ => {}
                    }
                }
            }
        }
    }

    let mut blocks: Vec<Vec<Line>> = vec![];
    if detail != BEGINNER && contract.is_some() {
        if let Some(r) = rule_of_eleven(board, &visible) {
            blocks.push(vec![
                vec![b("Lead "), glyph(r.card), col(" (4th-best?)", DIM)],
                vec![sp(&format!("Rule of 11: {} higher out; you see {} \u{2192} ", r.higher, r.seen)), b(&r.hidden.to_string()), sp(" in the hidden hand(s).")],
            ]);
        }
    }
    if let (Some(_), Some(d)) = (&contract, declarer) {
        let cur = current_trick_reads(board, Some(d), trump, &carding);
        let limit = match detail {
            BEGINNER => 2,
            INTERMEDIATE => 6,
            _ => 99,
        };
        let mut lines: Vec<Line> = vec![];
        let start = reads.len().saturating_sub(limit);
        for r in &reads[start..] {
            let mut l = vec![sp(&format!("T{} ", r.trick + 1)), b(&seat_ch(r.seat).to_string()), sp(" "), glyph(r.card), sp(&format!(" \u{2192} {}", r.meaning))];
            if !(matches!(r.kind, "dsc" | "smith" | "ruflead") || matches!(r.tag, "ruff" | "te")) {
                l.push(sp(&format!(" {}", suit_sym(r.suit))));
            }
            l.push(sp(" "));
            l.push(tag_sp(r.tag));
            if r.honest == Some(false) {
                if let Some(e) = r.expected {
                    l.push(col(" \u{2717} false (\u{2192} ", PINK));
                    l.push(glyph(e));
                    l.push(col(")", PINK));
                } else {
                    l.push(col(" \u{2717} false", PINK));
                }
            } else if r.honest == Some(true) && detail == EXPERT {
                l.push(col(" \u{2713}", 0x7ad17a));
            }
            lines.push(l);
        }
        for (seat, r) in &cur {
            lines.push(vec![sp("now "), b(&seat_ch(*seat).to_string()), sp(" "), glyph(r.card), sp(&format!(" \u{2192} {} ", r.meaning)), tag_sp(r.tag)]);
        }
        let head = vec![b("Signals "), col(&format!("(N/S {} \u{b7} E/W {})", inp.carding_ns, inp.carding_ew), DIM)];
        if !lines.is_empty() {
            let mut blk = vec![head];
            blk.extend(lines);
            blocks.push(blk);
        } else if detail != BEGINNER {
            blocks.push(vec![head, vec![col("no clear spot-card signals yet", DIMMER)]]);
        }
    }
    let mut tips: Vec<Vec<Sp>> = vec![];
    let n_played = lay.all_played.len();
    if contract.is_none() {
        tips.push(vec![sp("Bidding in progress \u{2014} note each call's meaning.")]);
    } else if n_played == 0 {
        if trump.is_none() {
            tips.push(vec![sp("Count your sure tricks, then plan to develop the extra ones before touching an honour.")]);
        } else {
            tips.push(vec![sp("Count your losers first. Then ask: draw trumps now, or ruff / set up a suit first?")]);
        }
    } else {
        let boss_t = trump.and_then(|t| boss_rank(rem, t));
        let holder = trump.and_then(|t| holder_of(&lay, t, boss_t));
        if trump.is_some() && boss_t.is_some() && holder.is_some() && Some(holder.unwrap()) != declarer && Some(holder.unwrap()) != dummy {
            tips.push(vec![sp("An opponent still holds the master trump \u{2014} don't draw the last trump if you need it.")]);
        } else {
            tips.push(vec![sp("Keep counting: track each suit's split as cards appear, and watch the discards.")]);
        }
    }
    if detail != BEGINNER {
        tips.push(vec![dim("Carding: attitude on partner's suit, count on declarer's, suit-preference on discards. Set each pair's agreement in the header.")]);
    }
    if detail == EXPERT && trump.is_none() && contract.is_some() {
        tips.push(vec![dim("Squeeze check (BLUE): both threats with one defender, rectify the count, threat in the upper hand, entry to it.")]);
    }
    if !tips.is_empty() {
        blocks.push(tips.into_iter().map(|mut t| {
            t.insert(0, sp("\u{2022} "));
            t
        }).collect());
    }
    let mut first = true;
    for blk in blocks {
        if !first {
            a.coach.lines.push(rule());
        }
        first = false;
        a.coach.lines.extend(blk);
    }

    let mut played: [Option<Card>; 4] = [None; 4];
    let mut leader = None;
    if let Some(ct) = &board.current_trick {
        leader = Some(ct.leader);
        for (i, c) in ct.cards.iter().enumerate() {
            played[(ct.leader as usize + i) % 4] = Some(*c);
        }
    }
    let cur_reads = current_trick_reads(board, declarer, trump, &carding);
    for s in 0..4usize {
        if let Some(c) = played[s] {
            let g = Sp { t: format!("{}{}", suit_sym(c.suit), rch(c.rank)), fg: crate::suittext::dark_rgb(c.suit as usize), bold: true, ..Default::default() };
            a.centre.cells[s] = Some((g, cur_reads.get(&(s as Seat)).map(|r| tag_sp(r.tag))));
        }
    }
    let n = played.iter().flatten().count();
    if let (Some(l), true) = (leader, n < 4) {
        a.centre.on_lead = format!("On lead/to play: {}", SEAT_NAME[((l as usize + n) % 4) as usize]);
    }
    let bpost: Option<Posterior> = if post.is_none() && !visible.iter().all(|&v| v) { crate::beliefs::compute(board, contract, declarer, &visible, &lay, &cons, &carding, ex.seed) } else { None };
    for s in 0..4u8 {
        a.beliefs[s as usize] = crate::beliefs::beliefs_lines(board, &visible, s, post.as_ref().or(bpost.as_ref()));
    }
    a.post = post;
    a
}

pub fn board_from_json(p: &serde_json::Value) -> (BoardState, Option<Contract>, Seat, [bool; 4]) {
    let mut hands: [Option<Hand>; 4] = Default::default();
    for (i, ch) in "NESW".chars().enumerate() {
        hands[i] = Hand::from_pbn(p["hands"][ch.to_string()].as_str().unwrap());
    }
    let auction: Vec<Bid> = p["auction"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            if b["p"].is_number() {
                Bid { is_pass: true, ..Default::default() }
            } else if b["d"].is_number() {
                Bid { is_double: true, ..Default::default() }
            } else if b["r"].is_number() {
                Bid { is_redouble: true, ..Default::default() }
            } else {
                Bid { level: b["l"].as_i64().unwrap(), suit: suit_from_char(b["s"].as_str().unwrap().chars().next().unwrap()), ..Default::default() }
            }
        })
        .collect();
    let c = &p["contract"];
    let contract = Contract { level: c["level"].as_u64().unwrap() as u8, suit: suit_from_char(c["suit"].as_str().unwrap().chars().next().unwrap()).unwrap(), doubled: c["dbl"].as_i64() == Some(1), redoubled: c["rdbl"].as_i64() == Some(1), declarer: c["declarer"].as_u64().unwrap() as Seat };
    let trump = if contract.suit == NOTRUMP { None } else { Some(contract.suit) };
    let vul = match p["vul"].as_str().unwrap() {
        "NS" => Vulnerability::NS,
        "EW" => Vulnerability::EW,
        "BOTH" => Vulnerability::Both,
        _ => Vulnerability::None,
    };
    let mut b = BoardState { board_number: p["board"].as_i64().unwrap(), dealer: p["dealer"].as_u64().unwrap() as Seat, vulnerability: Some(vul), hands, auction, contract: Some(contract), ..Default::default() };
    let mut cur = Trick { cards: vec![], leader: (contract.declarer + 1) % 4, winner: None };
    for code in p["plays"].as_array().unwrap() {
        let card = Card::from_code52(code.as_u64().unwrap() as u8);
        let seat = ((cur.leader as usize + cur.cards.len()) % 4) as Seat;
        let h = b.hands[seat as usize].as_mut().unwrap();
        let pos = h.cards.iter().position(|x| *x == card).unwrap();
        h.cards.remove(pos);
        cur.cards.push(card);
        if cur.cards.len() == 4 {
            let w = trick_winner(&cur.cards, cur.leader, trump);
            cur.winner = Some(w);
            if seat_is_ns(w) == seat_is_ns(contract.declarer) {
                b.declarer_tricks += 1;
            } else {
                b.defense_tricks += 1;
            }
            let lead = w;
            b.tricks.push(cur);
            cur = Trick { cards: vec![], leader: lead, winner: None };
        }
    }
    b.current_trick = Some(cur);
    let mut vis = [false; 4];
    for s in p["visible"].as_array().unwrap() {
        vis[s.as_u64().unwrap() as usize] = true;
    }
    (b, Some(contract), contract.declarer, vis)
}

pub fn strip(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{3000}').collect()
}

pub fn spans_text(v: &[Sp]) -> String {
    strip(&v.iter().map(|s| s.t.as_str()).collect::<String>())
}

pub fn pane_text(p: &Pane) -> String {
    strip(&p.lines.iter().map(|l| l.iter().map(|s| s.t.as_str()).collect::<String>()).collect::<Vec<_>>().join(" "))
}

pub fn centre_text(c: &Centre) -> String {
    let cell = |s: usize| match &c.cells[s] {
        None => "\u{b7}".to_string(),
        Some((g, tag)) => format!("{}{}", g.t, tag.as_ref().map(|t| t.t.clone()).unwrap_or_default()),
    };
    strip(&format!("{} {} {} {} {}", cell(0), cell(3), cell(1), cell(2), c.on_lead))
}
