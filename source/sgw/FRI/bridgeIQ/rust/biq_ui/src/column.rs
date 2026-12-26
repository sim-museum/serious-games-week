// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::annotate::{card_sym, contract_sym, seat_word, Facts, Room};
use biq_core::models::*;
use biq_core::play::dd_cards;
use biq_core::scoring::{calculate_contract_score, diff_to_imps};
use iq_report::{Auction, BridgeDeal, CardMark, CardStyle, Flow, FlowNode, FlowRow, Tone};
use std::collections::BTreeSet;

const SUIT_PL: [&str; 4] = ["spades", "hearts", "diamonds", "clubs"];
const SUIT_ONE: [&str; 4] = ["spade", "heart", "diamond", "club"];
const NUM_WORDS: [&str; 21] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
    "nineteen", "twenty",
];
const ORDINALS: [&str; 14] = ["", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth", "thirteenth"];

fn num_word(n: i32) -> String {
    if (0..=20).contains(&n) { NUM_WORDS[n as usize].to_string() } else { n.to_string() }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn side_word(s: Seat) -> &'static str {
    if seat_is_ns(s) { "North-South" } else { "East-West" }
}

fn side_short(s: Seat) -> &'static str {
    if seat_is_ns(s) { "N/S" } else { "E/W" }
}

fn same_side(a: Seat, b: Seat) -> bool {
    seat_is_ns(a) == seat_is_ns(b)
}

fn higher(a: Card, b: Card) -> bool {
    a.suit == b.suit && a.rank < b.rank
}

fn cards_text(cs: &[Card]) -> String {
    let v: Vec<String> = cs.iter().map(|c| card_sym(*c)).collect();
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        2 => format!("{} or {}", v[0], v[1]),
        _ => format!("{} or {}", v[..v.len() - 1].join(", "), v[v.len() - 1]),
    }
}

fn and_list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        2 => format!("{} and {}", v[0], v[1]),
        _ => format!("{} and {}", v[..v.len() - 1].join(", "), v[v.len() - 1]),
    }
}

pub struct Play<'a> {
    pub hands: [Option<Hand>; 4],
    pub tricks: &'a [Trick],
    pub trump: Option<Suit>,
    pub contract: Contract,
}

impl<'a> Play<'a> {
    pub fn of(f: &Facts, room: &'a Room) -> Option<Play<'a>> {
        let contract = room.contract?;
        let trump = if contract.suit == NOTRUMP { None } else { Some(contract.suit) };
        Some(Play { hands: [0, 1, 2, 3].map(|s| Some(Hand { cards: f.hands[s].clone() })), tricks: &room.tricks, trump, contract })
    }
    fn declarer(&self) -> Seat {
        self.contract.declarer
    }
    fn target(&self) -> i32 {
        self.contract.target_tricks()
    }
    fn decl(&self, seat: Seat, v: i32) -> i32 {
        if same_side(seat, self.declarer()) { v } else { 13 - v }
    }
}

#[derive(Clone, Debug)]
pub struct Step {
    pub idx: usize,
    pub trick: usize,
    pub pos: usize,
    pub seat: Seat,
    pub card: Card,
    pub options: Vec<(Card, i32)>,
    pub before: i32,
    pub after: i32,
}

impl Step {
    pub fn best(&self) -> Vec<Card> {
        let top = self.options.iter().map(|o| o.1).max().unwrap_or(0);
        let mut v: Vec<Card> = self.options.iter().filter(|o| o.1 == top).map(|o| o.0).collect();
        v.sort_by_key(|c| (c.suit, c.rank));
        v
    }
    pub fn value(&self, c: Card) -> Option<i32> {
        self.options.iter().find(|o| o.0 == c).map(|o| o.1)
    }
}

pub fn steps(p: &Play) -> Vec<Step> {
    let mut out = vec![];
    let mut idx = 0usize;
    for (ti, t) in p.tricks.iter().enumerate() {
        for (j, &c) in t.cards.iter().enumerate() {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dd_cards::card_tricks(&p.hands, p.tricks, idx as i64, p.trump))).ok().flatten();
            if let Some((seat, options)) = got {
                let top = options.iter().map(|o| o.1).max().unwrap_or(0);
                if let Some(v) = options.iter().find(|o| o.0 == c).map(|o| o.1) {
                    out.push(Step { idx, trick: ti + 1, pos: j, seat, card: c, before: p.decl(seat, top), after: p.decl(seat, v), options });
                }
            }
            idx += 1;
        }
    }
    out
}

pub fn line_tricks(p: &Play, idx: usize, card: Card) -> Vec<Trick> {
    let ti = idx / 4;
    let Some(t) = p.tricks.get(ti) else { return vec![] };
    let line = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| dd_cards::dd_line(&p.hands, p.tricks, idx as i64, p.trump, card, 13))).unwrap_or_default();
    let mut out: Vec<Trick> = p.tricks[..ti].to_vec();
    let mut cur = Trick { cards: t.cards[..idx % 4].to_vec(), leader: t.leader, winner: None };
    for e in line {
        cur.cards.push(e.card);
        if cur.cards.len() == 4 {
            let w = trick_winner(&cur.cards, cur.leader, p.trump);
            cur.winner = Some(w);
            out.push(std::mem::replace(&mut cur, Trick { cards: vec![], leader: w, winner: None }));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TechKind {
    DrawTrumps,
    Ruff,
    Finesse,
    HoldUp,
    Duck,
    Unblock,
    Promote,
    SetUp,
    Run,
    RuffSluff,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tech {
    pub kind: TechKind,
    pub seat: Seat,
    pub suit: Suit,
    pub cards: Vec<Card>,
    pub trick: usize,
    pub ok: bool,
    pub driven: Vec<Card>,
    pub count: usize,
}

fn tech(kind: TechKind, seat: Seat, suit: Suit, cards: Vec<Card>, trick: usize) -> Tech {
    Tech { kind, seat, suit, cards, trick, ok: true, driven: vec![], count: 0 }
}

pub fn techniques(hands: &[Vec<Card>; 4], tricks: &[Trick], from: usize, trump: Option<Suit>, dd: Option<&[Step]>) -> Vec<Tech> {
    let mut held: [Vec<Card>; 4] = hands.clone();
    let mut out: Vec<Tech> = vec![];
    let opp_of = |s: Seat| [(s + 1) & 3, (s + 3) & 3];
    let mut drawn = false;
    for (ti, t) in tricks.iter().enumerate() {
        if t.cards.len() < 4 {
            break;
        }
        let w = t.winner.unwrap_or_else(|| trick_winner(&t.cards, t.leader, trump));
        let ls = t.cards[0].suit;
        let seat_at = |j: usize| ((t.leader as usize + j) % 4) as Seat;
        if ti >= from {
            if let Some(tp) = trump {
                for (j, &c) in t.cards.iter().enumerate() {
                    if c.suit == tp && ls != tp && seat_at(j) == w {
                        match out.iter_mut().find(|x| x.kind == TechKind::Ruff && x.seat == w && x.suit == ls) {
                            Some(x) => x.cards.push(c),
                            None => out.push(tech(TechKind::Ruff, w, ls, vec![c], ti + 1)),
                        }
                    }
                }
                let o = opp_of(t.leader);
                if ls != tp && o.iter().all(|&s| !held[s as usize].iter().any(|c| c.suit == ls) && held[s as usize].iter().any(|c| c.suit == tp)) {
                    out.push(tech(TechKind::RuffSluff, t.leader, ls, vec![t.cards[0]], ti + 1));
                }
                if !drawn && ls == tp {
                    let o = opp_of(t.leader);
                    let had = o.iter().any(|&s| held[s as usize].iter().any(|c| c.suit == tp));
                    let left = o.iter().any(|&s| held[s as usize].iter().filter(|c| !t.cards.contains(c)).any(|c| c.suit == tp));
                    if had && !left {
                        let rounds = tricks[..=ti].iter().filter(|x| x.cards.first().is_some_and(|c| c.suit == tp) && same_side(x.leader, t.leader)).count();
                        let mut x = tech(TechKind::DrawTrumps, t.leader, tp, vec![], ti + 1);
                        x.count = rounds;
                        out.push(x);
                        drawn = true;
                    }
                }
            }
            {
                let p = seat_at(2);
                let c = t.cards[2];
                let so_far = trick_winner(&t.cards[..3], t.leader, trump);
                if c.suit == ls && so_far == p && Some(ls) != trump.filter(|_| false) {
                    let top = held[p as usize].iter().filter(|x| x.suit == ls).min_by_key(|x| x.rank).copied();
                    if let Some(h) = top.filter(|h| higher(*h, c)) {
                        let o = [seat_at(1), seat_at(3)];
                        let between = o.iter().any(|&s| held[s as usize].iter().any(|x| higher(*x, c) && higher(h, *x) && *x != t.cards[1]));
                        if between && t.cards[1].suit == ls && !(t.cards[1].suit == ls && higher(t.cards[1], c)) {
                            let mut x = tech(TechKind::Finesse, p, ls, vec![c], ti + 1);
                            x.ok = same_side(w, p);
                            out.push(x);
                        }
                    }
                }
                let l = t.leader;
                let lc = t.cards[0];
                let part = seat_at(2);
                if lc.rank <= 4 && t.cards[2].suit == ls && higher(lc, t.cards[2]) && !higher(t.cards[1], lc) {
                    let top = held[part as usize].iter().filter(|x| x.suit == ls).min_by_key(|x| x.rank).copied();
                    if let Some(h) = top.filter(|h| higher(*h, lc)) {
                        let o = [seat_at(1), seat_at(3)];
                        let between = o.iter().any(|&s| held[s as usize].iter().any(|x| higher(*x, lc) && higher(h, *x)));
                        if between {
                            let mut x = tech(TechKind::Finesse, l, ls, vec![lc], ti + 1);
                            x.ok = same_side(w, l);
                            out.push(x);
                        }
                    }
                }
            }
            let master = (0..4).flat_map(|s| held[s].iter().filter(|c| c.suit == ls).copied().collect::<Vec<_>>()).min_by_key(|c| c.rank);
            if let Some(m) = master {
                let owner = (0..4u8).find(|&s| held[s as usize].contains(&m)).unwrap_or(0);
                if !t.cards.contains(&m) && !same_side(w, owner) && Some(ls) != trump {
                    let later = tricks[ti + 1..].iter().any(|x| {
                        x.cards.iter().enumerate().any(|(j, c)| *c == m && ((x.leader as usize + j) % 4) as Seat == x.winner.unwrap_or(9))
                    });
                    if later {
                        let kind = if same_side(t.leader, owner) { TechKind::Duck } else { TechKind::HoldUp };
                        if !out.iter().any(|x| x.kind == kind && x.suit == ls && same_side(x.seat, owner)) {
                            out.push(tech(kind, owner, ls, vec![m], ti + 1));
                        }
                    }
                }
            }
            for (j, &c) in t.cards.iter().enumerate() {
                let s = seat_at(j);
                if c.suit != ls || c.rank > 4 || s == w || !same_side(s, w) {
                    continue;
                }
                let lower = held[s as usize].iter().filter(|x| x.suit == ls && x.rank > c.rank).max_by_key(|x| x.rank).copied();
                let Some(low) = lower else { continue };
                let shown = match dd {
                    None => true,
                    Some(st) => st.iter().find(|x| x.idx == ti * 4 + j).is_some_and(|x| x.value(c).unwrap_or(0) > x.value(low).unwrap_or(99)),
                };
                if shown {
                    out.push(tech(TechKind::Unblock, s, ls, vec![c], ti + 1));
                }
            }
            let wc = t.cards[(w as usize + 4 - t.leader as usize) % 4];
            if Some(wc.suit) != trump && wc.suit == ls {
                let over: Vec<Card> = opp_of(w).iter().flat_map(|&s| hands[s as usize].iter().filter(|x| higher(**x, wc)).copied().collect::<Vec<_>>()).collect();
                if !over.is_empty() {
                    let kind = if wc.rank <= 3 { TechKind::Promote } else { TechKind::SetUp };
                    match out.iter_mut().find(|x| x.kind == kind && x.suit == wc.suit && same_side(x.seat, w)) {
                        Some(x) => {
                            x.cards.push(wc);
                            for o in over {
                                if !x.driven.contains(&o) {
                                    x.driven.push(o);
                                }
                            }
                        }
                        None => {
                            let mut x = tech(kind, w, wc.suit, vec![wc], ti + 1);
                            x.driven = over;
                            out.push(x);
                        }
                    }
                }
            }
        }
        for (j, &c) in t.cards.iter().enumerate() {
            held[seat_at(j) as usize].retain(|x| *x != c);
        }
    }
    let mut ti = from;
    while ti < tricks.len() {
        let t = &tricks[ti];
        if t.cards.len() < 4 || t.winner.is_none() {
            break;
        }
        let ls = t.cards[0].suit;
        let side = t.leader;
        let mut n = 0;
        while ti + n < tricks.len() {
            let x = &tricks[ti + n];
            if x.cards.len() == 4 && x.cards[0].suit == ls && same_side(x.leader, side) && x.winner.is_some_and(|w| same_side(w, side)) {
                n += 1;
            } else {
                break;
            }
        }
        if n >= 3 && Some(ls) != trump {
            let est = out.iter().any(|x| matches!(x.kind, TechKind::SetUp | TechKind::Promote) && x.suit == ls && same_side(x.seat, side) && x.trick <= ti + n);
            if n >= 4 || est {
                let mut x = tech(TechKind::Run, side, ls, vec![], ti + 1);
                x.count = n;
                out.push(x);
            }
        }
        ti += n.max(1);
    }
    let mut at: Vec<(Card, usize, Seat)> = vec![];
    for (ti, t) in tricks.iter().enumerate() {
        for c in &t.cards {
            at.push((*c, ti + 1, t.leader));
        }
    }
    let ruffed: Vec<(Seat, Suit, usize)> = out.iter().filter(|x| x.kind == TechKind::Ruff).map(|x| (x.seat, x.suit, x.trick)).collect();
    for x in out.iter_mut().filter(|x| matches!(x.kind, TechKind::Promote | TechKind::SetUp)) {
        let by_ruff = ruffed.iter().any(|r| same_side(r.0, x.seat) && r.1 == x.suit && r.2 < x.trick);
        x.ok = by_ruff
            || x.driven.iter().all(|o| at.iter().find(|a| a.0 == *o).is_some_and(|a| a.1 < x.trick && same_side(a.2, x.seat) && tricks[a.1 - 1].cards[0].suit == x.suit));
    }
    out.sort_by_key(|x| (x.trick, x.kind));
    out
}

fn who(seat: Seat, declarer: Seat) -> String {
    if seat == declarer {
        "declarer".into()
    } else if seat == seat_partner(declarer) {
        "dummy".into()
    } else {
        seat_word(seat).into()
    }
}

fn whose(seat: Seat, declarer: Seat) -> String {
    if seat == declarer {
        "declarer's".into()
    } else if seat == seat_partner(declarer) {
        "dummy's".into()
    } else {
        format!("{}'s", seat_word(seat))
    }
}

pub fn tech_phrase(x: &Tech, declarer: Seat) -> String {
    let s = x.suit as usize;
    match x.kind {
        TechKind::DrawTrumps => "draw trumps".into(),
        TechKind::Ruff => {
            let n = x.cards.len();
            let what = if n == 1 { format!("a {}", SUIT_ONE[s]) } else { format!("{} {}", num_word(n as i32), SUIT_PL[s]) };
            if x.seat == seat_partner(declarer) {
                format!("ruff {what} in dummy")
            } else if x.seat == declarer {
                format!("ruff {what} in hand")
            } else {
                let what = if n == 1 { format!("a {} ruff", SUIT_ONE[s]) } else { format!("{} {} ruffs", num_word(n as i32), SUIT_ONE[s]) };
                format!("get {what} for {}", seat_word(x.seat))
            }
        }
        TechKind::Finesse => format!("take the {} finesse", card_sym(x.cards[0])),
        TechKind::HoldUp => format!("hold up the {}", card_sym(x.cards[0])),
        TechKind::Duck => format!("duck a round of {}", SUIT_PL[s]),
        TechKind::Unblock => format!("unblock the {}", card_sym(x.cards[0])),
        TechKind::Promote => {
            let mut cs = x.cards.clone();
            cs.sort_by_key(|c| c.rank);
            let driven: Vec<String> = x.driven.iter().map(|c| card_sym(*c)).collect();
            format!("drive out the {} to promote the {}", and_list(&driven), and_list(&cs.iter().map(|c| card_sym(*c)).collect::<Vec<_>>()))
        }
        TechKind::SetUp if x.seat == declarer => format!("set up the {}", SUIT_PL[s]),
        TechKind::SetUp => format!("set up {} {}", whose(x.seat, declarer), SUIT_PL[s]),
        TechKind::Run => format!("run the {}", SUIT_PL[s]),
        TechKind::RuffSluff => format!("give a ruff and discard (the {} lead)", card_sym(x.cards[0])),
    }
}

fn plan_of(techs: &[Tech], side: Seat, hands: &[Vec<Card>; 4], declarer: Seat, trump: Option<Suit>, table: bool, max: usize) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut seen: BTreeSet<(TechKind, Suit)> = BTreeSet::new();
    for x in techs.iter().filter(|x| same_side(x.seat, side)) {
        let ok = if x.kind == TechKind::Finesse { table && x.ok } else { strategic(x, hands, declarer, trump, None) };
        if !ok {
            continue;
        }
        let long = [TechKind::SetUp, TechKind::Promote, TechKind::Run];
        if long.contains(&x.kind) && long.iter().any(|k| seen.contains(&(*k, x.suit))) {
            continue;
        }
        if x.kind == TechKind::Promote && techs.iter().any(|y| y.kind == TechKind::Finesse && y.ok && y.cards.iter().any(|c| x.cards.contains(c))) {
            continue;
        }
        let in_suit = seen.iter().filter(|(k, su)| *su == x.suit && !matches!(k, TechKind::Ruff | TechKind::DrawTrumps)).count();
        if !matches!(x.kind, TechKind::Ruff | TechKind::DrawTrumps) && in_suit >= 2 {
            continue;
        }
        if (x.kind == TechKind::HoldUp && seen.contains(&(TechKind::Duck, x.suit))) || (x.kind == TechKind::Duck && seen.contains(&(TechKind::HoldUp, x.suit))) {
            continue;
        }
        if seen.insert((x.kind, x.suit)) {
            v.push(tech_phrase(x, declarer));
        }
        if v.len() >= max {
            break;
        }
    }
    v
}

pub fn sure_tricks(hands: &[Vec<Card>; 4], side: Seat) -> [usize; 4] {
    let mut out = [0; 4];
    for (s, o) in out.iter_mut().enumerate() {
        let mine = [side, seat_partner(side)];
        let mut n = 0;
        for r in 0..13u8 {
            let c = Card::new(s as Suit, r);
            if let Some(h) = (0..4u8).find(|&x| hands[x as usize].contains(&c)) {
                if mine.contains(&h) {
                    n += 1;
                } else {
                    break;
                }
            }
        }
        let long = mine.iter().map(|&m| hands[m as usize].iter().filter(|c| c.suit == s as Suit).count()).max().unwrap_or(0);
        *o = n.min(long);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Error,
    Key,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Para {
    pub id: String,
    pub text: String,
    pub facts: Vec<String>,
    pub by_model: bool,
    pub sentences: usize,
}

impl Para {
    fn new(id: &str, text: String, facts: Vec<String>, sentences: usize) -> Para {
        Para { id: id.into(), text, facts, by_model: false, sentences }
    }
}

#[derive(Clone, Debug)]
pub struct Turn {
    pub kind: Kind,
    pub why: Reason,
    pub step: Step,
    pub heading: String,
    pub para: Para,
    pub deal: BridgeDeal,
    pub deal_caption: String,
    pub flow: Flow,
    pub flow_caption: String,
}

#[derive(Clone, Debug)]
pub struct Column {
    pub headline: String,
    pub deal: Option<BridgeDeal>,
    pub deal_caption: String,
    pub setting: Para,
    pub turns: Vec<Turn>,
    pub other: Option<Para>,
    pub lesson: Option<Para>,
    pub writer: Option<String>,
}

fn ns_score(f: &Facts, c: &Contract, tricks: i32) -> i64 {
    let s = calculate_contract_score(c, tricks, f.vul.is_vulnerable(c.declarer)) as i64;
    if seat_is_ns(c.declarer) { s } else { -s }
}

fn result_words(c: &Contract, tricks: i32) -> String {
    let d = tricks - c.target_tricks();
    if d >= 0 {
        if d == 0 { format!("{} made", contract_sym(c)) } else { format!("{} made with {} overtrick{}", contract_sym(c), num_word(d), if d == 1 { "" } else { "s" }) }
    } else {
        format!("{} down {}", contract_sym(c), num_word(-d))
    }
}

fn signed(n: i64) -> String {
    if n > 0 { format!("+{n}") } else { n.to_string() }
}

fn position(f: &Facts, room: &Room, idx: usize) -> ([Vec<Card>; 4], [Option<Card>; 4]) {
    let mut h = f.hands.clone();
    let mut n = 0;
    for t in &room.tricks {
        for (j, c) in t.cards.iter().enumerate() {
            if n < idx {
                h[(t.leader as usize + j) % 4].retain(|x| x != c);
            }
            n += 1;
        }
    }
    let mut table = [None; 4];
    if let Some(t) = room.tricks.get(idx / 4) {
        for (j, c) in t.cards.iter().enumerate().take(idx % 4) {
            table[(t.leader as usize + j) % 4] = Some(*c);
        }
    }
    (h, table)
}

fn pbn_hand(cs: &[Card]) -> String {
    crate::annotate::pbn_hand(cs)
}

fn card_code(c: Card) -> String {
    crate::annotate::pbn_card_text(c)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cat {
    OpeningLead,
    LeadSuit,
    LeadCard,
    FollowLow,
    FollowHigh,
    Discard,
    RuffNot,
    RuffInstead,
    Other,
}

fn category(st: &Step, best: &[Card], trump: Option<Suit>, led: Option<Card>) -> Cat {
    let b = best.first().copied();
    if st.idx == 0 {
        return Cat::OpeningLead;
    }
    match (st.pos, led, b) {
        (0, _, Some(b)) => {
            if best.iter().any(|x| x.suit == st.card.suit) { Cat::LeadCard } else if b.suit != st.card.suit { Cat::LeadSuit } else { Cat::Other }
        }
        (_, Some(l), Some(b)) => {
            let follows = st.card.suit == l.suit;
            if follows {
                if best.iter().all(|x| higher(*x, st.card)) {
                    Cat::FollowLow
                } else if best.iter().all(|x| higher(st.card, *x)) {
                    Cat::FollowHigh
                } else {
                    Cat::Other
                }
            } else if Some(st.card.suit) == trump && !best.iter().any(|x| Some(x.suit) == trump) {
                Cat::RuffInstead
            } else if Some(b.suit) == trump && Some(st.card.suit) != trump {
                Cat::RuffNot
            } else {
                Cat::Discard
            }
        }
        _ => Cat::Other,
    }
}

impl Column {
    pub fn build(f: &Facts) -> Column {
        let room = &f.open;
        let mut col = Column {
            headline: String::new(),
            deal: None,
            deal_caption: String::new(),
            setting: Para::new("setting", String::new(), vec![], 4),
            turns: vec![],
            other: None,
            lesson: None,
            writer: None,
        };
        col.other = other_room(f);
        let Some(c) = room.contract else {
            col.headline = format!("Board {}: passed out", f.board);
            col.setting = Para::new("setting", "All four players passed: the cards were thrown in without a contract.".into(), vec![], 2);
            col.deal = Some(deal_figure(f, room));
            col.deal_caption = "The deal and the auction.".into();
            return col;
        };
        let Some(play) = Play::of(f, room) else { return col };
        let st = steps(&play);
        col.deal = Some(deal_figure(f, room));
        col.deal_caption = deal_caption(f, room);
        let decl = c.declarer;
        let target = c.target_tricks();
        let trump = play.trump;
        let actual = techniques(&f.hands, room.tricks.as_slice(), 0, trump, Some(&st));
        let errors: Vec<&Step> = st.iter().filter(|s| s.after != s.before).collect();
        let flips: Vec<&Step> = errors.iter().copied().filter(|s| (s.before >= target) != (s.after >= target)).collect();
        let mut chosen: Vec<(Kind, Step)> = vec![];
        if !flips.is_empty() {
            let mut v: Vec<&Step> = flips.clone();
            v.sort_by_key(|s| std::cmp::Reverse((s.before - s.after).abs()));
            v.truncate(3);
            v.sort_by_key(|s| s.idx);
            chosen = v.into_iter().map(|s| (Kind::Error, s.clone())).collect();
        } else {
            let big = errors.iter().filter(|s| (s.before - s.after).abs() >= 2).max_by_key(|s| (s.before - s.after).abs());
            if let Some(e) = big {
                chosen.push((Kind::Error, (*e).clone()));
            }
            if let Some(k) = key_step(&st, target, decl) {
                let to_decl = |v: i32| if same_side(k.seat, decl) { v } else { 13 - v };
                let turned = k.options.iter().filter(|o| (to_decl(o.1) >= target) != (k.before >= target)).count();
                let keep = if turned > 0 { k.options.len() - turned } else { k.options.iter().filter(|o| Some(o.1) == k.options.iter().map(|x| x.1).max()).count() };
                if big.is_none() || keep * 2 <= k.options.len() {
                    chosen.push((Kind::Key, k.clone()));
                }
            }
            chosen.sort_by_key(|(_, s)| s.idx);
        }
        let decl_err = st.iter().any(|s| same_side(s.seat, decl) && s.after < s.before);
        let plan_line: Vec<Tech> = if !decl_err {
            actual.clone()
        } else {
            match st.get(1) {
                Some(s1) => {
                    let b = s1.best();
                    let lt = line_tricks(&play, 1, b[b.len() - 1]);
                    techniques(&f.hands, &lt, 0, trump, None)
                }
                None => actual.clone(),
            }
        };
        let plan = plan_of(&plan_line, decl, &f.hands, decl, trump, !decl_err, 4);
        col.setting = setting(f, room, &play, &st, &plan, decl_err);
        for (n, (k, s)) in chosen.iter().enumerate() {
            let mut t = turn(f, room, &play, s, *k);
            t.para.id = format!("point{}", n + 1);
            col.turns.push(t);
        }
        let main = chosen.iter().rev().find(|(k, s)| *k == Kind::Error && (s.before >= target) != (s.after >= target)).or(chosen.first()).cloned();
        col.headline = headline(f, room, &play, main.as_ref(), &col.turns);
        col.lesson = Some(lesson(f, &play, main.as_ref(), &col.turns, &plan));
        col
    }

    pub fn paras(&self) -> Vec<&Para> {
        let mut v = vec![&self.setting];
        v.extend(self.turns.iter().map(|t| &t.para));
        v.extend(self.other.iter());
        v.extend(self.lesson.iter());
        v
    }

    fn paras_mut(&mut self) -> Vec<&mut Para> {
        let mut v = vec![&mut self.setting];
        v.extend(self.turns.iter_mut().map(|t| &mut t.para));
        v.extend(self.other.iter_mut());
        v.extend(self.lesson.iter_mut());
        v
    }

    pub fn byline(&self) -> String {
        let all = self.paras();
        let by: usize = all.iter().filter(|p| p.by_model).count();
        match (&self.writer, by) {
            (Some(w), n) if n > 0 => format!(
                "Story: the {w} wrote {n} of the {} paragraphs from the program's facts (every card, number and technique checked against them); the program wrote the rest, the diagrams, the numbers and the charts.",
                all.len()
            ),
            _ => "Story, diagrams and charts: written by the program from the play and the double-dummy solver (no language model).".into(),
        }
    }

    pub fn prose_request(&self, f: &Facts) -> iq_llm::Request {
        let mut p = String::new();
        p.push_str(&format!("Board {}. {}\n", f.board, crate::annotate::result_text(&f.open)));
        p.push_str("Rewrite each paragraph below in the voice of a newspaper bridge column: lively, clear, short sentences, plain international English. Keep every fact; add none. Use only the cards, numbers, contracts and techniques that appear in that paragraph's facts or text. Name no person, book, newspaper or product. Write the cards as in the facts (\u{2660}A, \u{2665}10).\n\n");
        for para in self.paras() {
            p.push_str(&format!("Paragraph \"{}\" (at most {} sentences)\n", para.id, para.sentences));
            for fct in &para.facts {
                p.push_str(&format!("- fact: {fct}\n"));
            }
            p.push_str(&format!("- program's text: {}\n\n", para.text));
        }
        let schema = serde_json::json!({
            "type": "object",
            "properties": {"paragraphs": {"type": "array", "items": {"type": "object",
                "properties": {"id": {"type": "string"}, "text": {"type": "string"}}, "required": ["id", "text"]}}},
            "required": ["paragraphs"]
        });
        iq_llm::Request::new(p, schema).with_system(
            "You write the text of a bridge column for club players. You are given the facts a program computed from the play and a double-dummy solver. You only restate them in a better voice: never add a card, a number, a contract, a line of play or a technique, and never name a person, a book, a newspaper or a product.",
        )
    }

    pub fn accept_prose(&mut self, answer: &serde_json::Value, writer: &str) -> usize {
        let mut n = 0;
        let items: Vec<(String, String)> = answer["paragraphs"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| Some((x["id"].as_str()?.to_string(), x["text"].as_str()?.trim().to_string()))).collect())
            .unwrap_or_default();
        for para in self.paras_mut() {
            let Some((_, t)) = items.iter().find(|(id, _)| *id == para.id) else { continue };
            if check_prose(t, para).is_ok() {
                para.text = t.clone();
                para.by_model = true;
                n += 1;
            }
        }
        if n > 0 {
            self.writer = Some(writer.to_string());
        }
        n
    }

    pub fn with_model(&mut self, f: &Facts, writer: &str, ask: &dyn Fn(&iq_llm::Request) -> Result<serde_json::Value, String>) -> usize {
        let req = self.prose_request(f);
        match ask(&req) {
            Ok(v) => self.accept_prose(&v, writer),
            Err(_) => 0,
        }
    }
}

fn key_step(st: &[Step], target: i32, declarer: Seat) -> Option<&Step> {
    let mut best: Option<(&Step, bool, f64)> = None;
    for s in st {
        let hi = s.options.iter().map(|o| o.1).max().unwrap_or(0);
        let lo = s.options.iter().map(|o| o.1).min().unwrap_or(0);
        if hi == lo {
            continue;
        }
        let to_decl = |v: i32| if same_side(s.seat, declarer) { v } else { 13 - v };
        let ok_now = s.before >= target;
        let flips = s.options.iter().any(|o| (to_decl(o.1) >= target) != ok_now);
        let keep = s.options.iter().filter(|o| o.1 == hi).count();
        let score = keep as f64 / s.options.len() as f64 + if s.pos == 3 { 0.5 } else { 0.0 };
        match best {
            Some((_, f, sc)) if (f && !flips) || (f == flips && score >= sc) => {}
            _ => best = Some((s, flips, score)),
        }
    }
    best.map(|b| b.0)
}

fn setting(f: &Facts, room: &Room, p: &Play, st: &[Step], plan: &[String], decl_err: bool) -> Para {
    let c = p.contract;
    let decl = c.declarer;
    let target = p.target();
    let mut s: Vec<String> = vec![];
    let lead = room.tricks.first().map(|t| (t.leader, t.cards[0]));
    let mut first = format!("{} plays {} and needs {} tricks", seat_word(decl), contract_sym(&c), num_word(target));
    if let Some((l, card)) = lead {
        first += &format!("; {} leads the {}", seat_word(l), card_sym(card));
    }
    s.push(first + ".");
    let sure = sure_tricks(&f.hands, decl);
    let total: usize = sure.iter().sum();
    let mut facts = vec![];
    let per: Vec<String> = (0..4).filter(|&k| sure[k] > 0).map(|k| format!("{} in {}", num_word(sure[k] as i32), SUIT_PL[k])).collect();
    facts.push(format!("Declarer's sure tricks at the start: {} ({}).", num_word(total as i32), and_list(&per)));
    if let Some(s1) = st.get(1).or(st.first()) {
        let after_lead = if st.len() > 1 { s1.before } else { s1.after };
        let dd0 = st.first().map(|x| x.before).unwrap_or(after_lead);
        let mut t = String::new();
        if (total as i32) < target {
            t += &format!("There are {} sure tricks, so {} more must be made. ", num_word(total as i32), num_word(target - total as i32));
        } else {
            t += &format!("There are {} sure tricks: enough, if the defence cannot take theirs first. ", num_word(total as i32));
        }
        if after_lead >= target {
            t += &format!("With all four hands in view, {} tricks are there after this lead", num_word(after_lead));
        } else {
            t += &format!("With all four hands in view, the lead leaves declarer {} tricks at most, {} short", num_word(after_lead), num_word(target - after_lead));
        }
        if dd0 != after_lead {
            t += &format!(" (before the lead it was {})", num_word(dd0));
        }
        t += ".";
        s.push(t);
        facts.push(format!("Double dummy, declarer's tricks before the lead: {dd0}; after the lead: {after_lead}."));
    }
    if !plan.is_empty() {
        let after_lead = st.get(1).map(|x| x.before).unwrap_or(0);
        let lead_in = if !decl_err {
            "Declarer's plan:"
        } else if room.declarer_tricks as i32 >= target {
            "The best plan was to"
        } else if after_lead >= target {
            "The winning plan was to"
        } else {
            "Declarer's best line was to"
        };
        let body = and_list(plan);
        s.push(if decl_err { format!("{lead_in} {body}.") } else { format!("{lead_in} {body}.") });
        facts.push(format!("Plan (from the double-dummy line): {body}."));
    }
    let result = format!("At the table {} took {} tricks: {}.", seat_word(decl), num_word(room.declarer_tricks as i32), result_words(&c, room.declarer_tricks as i32));
    s.push(result);
    Para::new("setting", s.join(" "), facts, 5)
}

fn role(st: &Step, p: &Play) -> String {
    let decl = p.declarer();
    if st.pos == 0 {
        if st.idx == 0 { format!("{} on opening lead", seat_word(st.seat)) } else { format!("{} on lead", who(st.seat, decl)) }
    } else {
        format!("{} to play {} to the trick", who(st.seat, decl), ["first", "second", "third", "fourth"][st.pos])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    Keep(Card),
    Tech(TechKind, String),
    Stranded(Card),
    Gives(Seat, Card),
    Wins(Card),
    None,
}

fn winners(tricks: &[Trick], from: usize, side: Seat) -> Vec<(Seat, Card)> {
    tricks
        .iter()
        .skip(from)
        .filter_map(|t| {
            let w = t.winner?;
            let j = (w as usize + 4 - t.leader as usize) % 4;
            (same_side(w, side)).then(|| (w, t.cards[j]))
        })
        .collect()
}

fn strategic(x: &Tech, hands: &[Vec<Card>; 4], declarer: Seat, trump: Option<Suit>, good: Option<Card>) -> bool {
    match x.kind {
        TechKind::Unblock | TechKind::HoldUp | TechKind::Duck | TechKind::DrawTrumps | TechKind::Run => true,
        TechKind::Promote | TechKind::SetUp => x.ok,
        TechKind::Finesse => x.ok && good.is_some_and(|g| x.cards.first() == Some(&g)),
        TechKind::RuffSluff => false,
        TechKind::Ruff => {
            if !same_side(x.seat, declarer) {
                return true;
            }
            let Some(tp) = trump else { return false };
            let n = |s: Seat| hands[s as usize].iter().filter(|c| c.suit == tp).count();
            n(x.seat) <= n(seat_partner(x.seat))
        }
    }
}

fn reason(f: &Facts, p: &Play, s: &Step, good: Card, bad: Card) -> Reason {
    let from = s.trick - 1;
    let lg = line_tricks(p, s.idx, good);
    let lb = line_tricks(p, s.idx, bad);
    if lg.len() < 13 || lb.len() < 13 {
        return Reason::None;
    }
    let me = s.seat;
    let wg = winners(&lg, from, me);
    let wb = winners(&lb, from, me);
    if bad.suit == good.suit && wg.iter().any(|w| w.1 == bad) && !wb.iter().any(|w| w.1 == bad) {
        return Reason::Keep(bad);
    }
    let decl = p.declarer();
    let tg: Vec<Tech> = techniques(&f.hands, &lg, from, p.trump, None).into_iter().filter(|x| same_side(x.seat, me) && strategic(x, &f.hands, decl, p.trump, Some(good))).collect();
    let tb: Vec<Tech> = techniques(&f.hands, &lb, from, p.trump, None).into_iter().filter(|x| same_side(x.seat, me) && strategic(x, &f.hands, decl, p.trump, None)).collect();
    if let Some(x) = tg.iter().find(|x| !tb.iter().any(|y| y.kind == x.kind && y.suit == x.suit)) {
        return Reason::Tech(x.kind, tech_phrase(x, decl));
    }
    let lost_in_bad = |c: Card| lb.iter().skip(from).any(|t| t.cards.contains(&c) && t.winner.is_some_and(|w| !same_side(w, me)));
    if let Some(&(_, c)) = wg.iter().filter(|x| !wb.contains(x) && x.1 != bad && lost_in_bad(x.1)).min_by_key(|x| x.1.rank) {
        return Reason::Stranded(c);
    }
    let og = winners(&lg, from, seat_next(me));
    let ob = winners(&lb, from, seat_next(me));
    if let Some(&(w, c)) = ob.iter().filter(|x| !og.contains(x)).max_by_key(|x| x.1.rank) {
        return Reason::Gives(w, c);
    }
    if let Some(&(_, c)) = wg.iter().filter(|x| !wb.contains(x)).max_by_key(|x| x.1.rank) {
        return Reason::Wins(c);
    }
    Reason::None
}

fn turn(f: &Facts, room: &Room, p: &Play, s: &Step, kind: Kind) -> Turn {
    let c = p.contract;
    let decl = c.declarer;
    let target = p.target();
    let cs = contract_sym(&c);
    let best = s.best();
    let led = room.tricks.get(s.trick - 1).and_then(|t| t.cards.first().copied()).filter(|_| s.pos > 0);
    let cat = category(s, &best, p.trump, led);
    let decl_side = same_side(s.seat, decl);
    let played_v = s.value(s.card).unwrap_or(0);
    let top = s.options.iter().map(|o| o.1).max().unwrap_or(0);
    let low = s.options.iter().map(|o| o.1).min().unwrap_or(0);
    let near = |pool: &[Card]| -> Card {
        pool.iter().filter(|c| c.suit == s.card.suit).min_by_key(|c| (c.rank as i32 - s.card.rank as i32).abs()).or(pool.last()).copied().unwrap_or(s.card)
    };
    let worst: Vec<Card> = s.options.iter().filter(|o| o.1 == low).map(|o| o.0).collect();
    let (good, bad) = match kind {
        Kind::Error => (near(&best), s.card),
        Kind::Key => (s.card, near(&worst)),
    };
    let why = reason(f, p, s, good, bad);
    let side_of = |x: Seat| if same_side(x, decl) { "declarer".to_string() } else { "the defence".to_string() };
    let mut text = String::new();
    let mut facts: Vec<String> = vec![];
    let to_decl = |v: i32| p.decl(s.seat, v);
    let (dec_played, dec_best) = (to_decl(played_v), to_decl(top));
    let verb = if s.pos == 0 { "led" } else { "played" };
    let heading;
    match kind {
        Kind::Error => {
            heading = format!("Trick {}: {}", s.trick, if !decl_side { "the defence slips" } else { "declarer slips" });
            text += &format!("Trick {}, {}. ", s.trick, role(s, p));
            let did = match cat {
                Cat::OpeningLead => format!("{} led the {}", seat_word(s.seat), card_sym(s.card)),
                Cat::LeadSuit => format!("{} switched to the {}", cap(&who(s.seat, decl)), card_sym(s.card)),
                Cat::Discard => format!("{} discarded the {}", cap(&who(s.seat, decl)), card_sym(s.card)),
                Cat::RuffInstead => format!("{} ruffed with the {}", cap(&who(s.seat, decl)), card_sym(s.card)),
                Cat::RuffNot => format!("{} discarded the {} instead of ruffing", cap(&who(s.seat, decl)), card_sym(s.card)),
                _ => format!("{} {verb} the {}", cap(&who(s.seat, decl)), card_sym(s.card)),
            };
            let cost = top - played_v;
            text += &format!("{did}. Double dummy that cost {}: declarer's {} tricks became {}", if cost == 1 { "a trick".to_string() } else { format!("{} tricks", num_word(cost)) }, num_word(dec_best), num_word(dec_played));
            if dec_played < target && dec_best >= target {
                text += &format!(", and {cs} went from making to failing. ");
            } else if dec_played >= target && dec_best < target {
                text += &format!(", and {cs} went from failing to making. ");
            } else {
                text += ". ";
            }
            let need = match cat {
                Cat::FollowLow => format!("The {} was needed", cards_text(&best)),
                Cat::FollowHigh => format!("A lower card, the {}, was right", cards_text(&best)),
                Cat::RuffNot => format!("Ruffing with the {} was right", cards_text(&best)),
                Cat::RuffInstead => format!("A discard ({}) was right", cards_text(&best)),
                _ => format!("The {} was right", cards_text(&best)),
            };
            text += &need;
            text += &match &why {
                Reason::Keep(k) => format!(": the {} was worth keeping, because after the {} it wins a trick later.", card_sym(*k), card_sym(good)),
                Reason::Tech(_, ph) => format!(": after the {}, {} can {ph}.", card_sym(good), side_of(s.seat)),
                Reason::Stranded(k) => format!(": after the {}, the {} never takes a trick.", card_sym(bad), card_sym(*k)),
                Reason::Gives(w, k) => format!(": after the {}, {}'s {} takes a trick.", card_sym(bad), seat_word(*w), card_sym(*k)),
                Reason::Wins(k) => format!(": after the {}, the {} wins a trick.", card_sym(good), card_sym(*k)),
                Reason::None => ".".into(),
            };
            facts.push(format!("Double dummy, each card's tricks for {}: {}.", side_word(s.seat), s.options.iter().map(|o| format!("{} {}", card_sym(o.0), o.1)).collect::<Vec<_>>().join(", ")));
        }
        Kind::Key => {
            heading = format!("Trick {}: the key decision", s.trick);
            let made = s.before >= target;
            let flips: Vec<Card> = s.options.iter().filter(|o| (to_decl(o.1) >= target) != made).map(|o| o.0).collect();
            let keep: Vec<Card> = s.options.iter().filter(|o| (to_decl(o.1) >= target) == made).map(|o| o.0).collect();
            text += &format!("The moment that mattered came at trick {}, with {}. ", s.trick, role(s, p));
            if flips.is_empty() {
                let n = s.options.iter().filter(|o| o.1 < top).count();
                text += &format!("{} of the {} cards {} could play would have cost {} trick{}", cap(&num_word(n as i32)), num_word(s.options.len() as i32), who(s.seat, decl), if top - low == 1 { "a".to_string() } else { format!("up to {}", num_word(top - low)) }, if top - low == 1 { "" } else { "s" });
            } else if keep.len() == 1 {
                text += &format!("Only the {} {}", card_sym(keep[0]), if decl_side { "kept the contract safe" } else { "kept the contract beaten" });
            } else {
                text += &format!("{} of the {} cards {} could play {}", cap(&num_word(flips.len() as i32)), num_word(s.options.len() as i32), who(s.seat, decl), if made { "would have let the contract fail" } else { "would have let the contract make" });
            }
            if flips.is_empty() {
                let many = top - low > 1;
                let what = if made { if many { "overtricks" } else { "an overtrick" } } else if many { "extra undertricks" } else { "an extra undertrick" };
                text += &format!(" ({what} at stake, not the contract)");
            }
            text += &format!(". {} found the {}", cap(&who(s.seat, decl)), card_sym(s.card));
            text += &match &why {
                Reason::Keep(k) => format!(": the {} would have been wasted, while kept it wins a trick later.", card_sym(*k)),
                Reason::Tech(_, ph) => format!(", and so {} can {ph}.", side_of(s.seat)),
                Reason::Stranded(k) => format!(": after the {}, the {} would never have taken a trick.", card_sym(bad), card_sym(*k)),
                Reason::Gives(w, k) => format!(": the {} would have let {}'s {} take a trick.", card_sym(bad), seat_word(*w), card_sym(*k)),
                Reason::Wins(k) => format!(", and the {} becomes a winner.", card_sym(*k)),
                Reason::None => ".".into(),
            };
            facts.push(format!("Double dummy, each card's tricks for {}: {}.", side_word(s.seat), s.options.iter().map(|o| format!("{} {}", card_sym(o.0), o.1)).collect::<Vec<_>>().join(", ")));
        }
    }
    let (h, table) = position(f, room, s.idx);
    let mut d = BridgeDeal::new(["", "", "", ""]);
    d.hands = [0, 1, 2, 3].map(|k| pbn_hand(&h[k]));
    d.names = [0u8, 1, 2, 3].map(|k| name_of(f, room, k));
    d.table = table.map(|c| c.map(card_code).unwrap_or_default());
    for &(card, v) in &s.options {
        let style = if card == s.card && !best.contains(&card) {
            CardStyle::Played
        } else if best.contains(&card) {
            CardStyle::Best
        } else {
            CardStyle::Plain
        };
        d.marks.push(CardMark { seat: s.seat as usize, card: card_code(card), note: v.to_string(), style });
    }
    for card in h[s.seat as usize].iter().filter(|c| !s.options.iter().any(|o| o.0 == **c)) {
        d.marks.push(CardMark { seat: s.seat as usize, card: card_code(*card), note: String::new(), style: CardStyle::Dim });
    }
    let (ns, ew) = won_before(room, s.trick - 1);
    d.left = vec![format!("Trick {}", s.trick), format!("{} to play", seat_word(s.seat))];
    d.right = vec![format!("{} by {}", contract_sym(&c), seat_word(decl)), format!("N/S {ns}, E/W {ew} so far")];
    let side_name = side_word(s.seat);
    d.legend = vec![
        (CardStyle::Plain, "8".into(), format!("number: tricks for {} with that card", side_short(s.seat))),
        (CardStyle::Best, top.to_string(), "best".into()),
    ];
    if !best.contains(&s.card) {
        d.legend.push((CardStyle::Played, played_v.to_string(), "played".into()));
    } else {
        d.legend[1].2 = "best (played)".into();
    }
    let deal_caption = format!(
        "Trick {}, {} to play. The small number after each card {} can play: the tricks {} take in all with it, both sides then playing their best (double dummy).",
        s.trick,
        seat_word(s.seat),
        seat_word(s.seat),
        side_name
    );
    let closed = f.closed.as_ref();
    let outcome = |dec: i32| -> Vec<String> {
        let mut v = vec![result_words(&c, dec)];
        let ns = ns_score(f, &c, dec);
        let mut line = format!("N/S {}", signed(ns));
        if let Some(cl) = closed {
            let imps = diff_to_imps(ns - cl.ns_score) as i64;
            line += &format!(", {} IMP{} to N/S", signed(imps), if imps.abs() == 1 { "" } else { "s" });
        }
        v.push(line);
        v
    };
    let question = FlowNode::new(
        format!("Trick {}: {} to play", s.trick, seat_word(s.seat)),
        vec![format!("{} needs {} tricks", contract_sym(&c), num_word(target)), format!("{} has won {} so far", side_short(decl), won_by(room, s.trick - 1, decl))],
        Tone::Key,
    );
    let pos_line = |w: &Reason| -> Option<String> {
        match w {
            Reason::Keep(k) => Some(format!("keeps the {} to win a trick later", card_sym(*k))),
            Reason::Tech(_, ph) => Some(format!("then {} can {ph}", side_of(s.seat))),
            Reason::Stranded(k) => Some(format!("the {} takes a trick", card_sym(*k))),
            Reason::Gives(x, k) => Some(format!("{}'s {} does not score", seat_word(*x), card_sym(*k))),
            Reason::Wins(k) => Some(format!("the {} wins a trick", card_sym(*k))),
            Reason::None => None,
        }
    };
    let neg_line = |w: &Reason| -> Option<String> {
        match w {
            Reason::Keep(k) => Some(format!("the {} is spent for nothing", card_sym(*k))),
            Reason::Tech(_, ph) => Some(format!("no longer able to {ph}")),
            Reason::Stranded(k) => Some(format!("the {} never scores", card_sym(*k))),
            Reason::Gives(x, k) => Some(format!("{}'s {} takes a trick", seat_word(*x), card_sym(*k))),
            Reason::Wins(k) => Some(format!("the {} never wins a trick", card_sym(*k))),
            Reason::None => None,
        }
    };
    let mut rows = vec![];
    let played_ok = best.contains(&s.card);
    let tone_of = |dec: i32| if (dec >= target) == decl_side { Tone::Good } else { Tone::Bad };
    let played_tone = if played_ok { Tone::Good } else { tone_of(dec_played) };
    let played_tone = if !played_ok && played_tone == Tone::Good { Tone::Neutral } else { played_tone };
    let mut played_lines = vec![if played_ok { "a best card".to_string() } else { format!("{} trick{} short of the best", num_word(top - played_v), if top - played_v == 1 { "" } else { "s" }) }];
    played_lines.extend(if played_ok { pos_line(&why) } else { neg_line(&why) });
    rows.push(FlowRow::new([
        FlowNode::new(format!("Played: {}", card_sym(s.card)), played_lines, played_tone),
        FlowNode::new(format!("{} tricks for declarer", dec_played), outcome(dec_played), played_tone),
    ]));
    if !played_ok {
        let lines: Vec<String> = pos_line(&why).into_iter().collect();
        rows.push(FlowRow::new([
            FlowNode::new(format!("Best: {}", cards_text(&best)), lines, Tone::Good),
            FlowNode::new(format!("{} tricks for declarer", dec_best), outcome(dec_best), Tone::Good),
        ]));
    } else if low < top {
        let dec = to_decl(low);
        let tone = if (dec >= target) == decl_side { Tone::Neutral } else { Tone::Bad };
        let mut lines = vec![format!("{} trick{} fewer for {}", num_word(top - low), if top - low == 1 { "" } else { "s" }, side_short(s.seat))];
        lines.extend(neg_line(&why));
        let shown: Vec<Card> = std::iter::once(bad).chain(worst.iter().copied().filter(|c| *c != bad)).take(3).collect();
        rows.push(FlowRow::new([
            FlowNode::new(format!("Instead: {}", cards_text(&shown)), lines, tone),
            FlowNode::new(format!("{} tricks for declarer", dec), outcome(dec), tone),
        ]));
    }
    let flow = Flow { decision: question, rows };
    d.flow = Some(flow.clone());
    let flow_caption = format!(
        "Beside it, what was at stake: the card played and {}, each with declarer's tricks{}.",
        if played_ok { "the worst alternative" } else { "the best card" },
        if closed.is_some() { " and the IMPs against the other room" } else { "" }
    );
    Turn { kind, why, step: s.clone(), heading, para: Para::new(&format!("turn{}", s.trick), text, facts, 4), deal: d, deal_caption, flow, flow_caption }
}

fn won_before(room: &Room, n: usize) -> (usize, usize) {
    let ns = room.tricks.iter().take(n).filter(|t| t.winner.is_some_and(seat_is_ns)).count();
    (ns, n.min(room.tricks.len()) - ns)
}

fn won_by(room: &Room, n: usize, side: Seat) -> usize {
    room.tricks.iter().take(n).filter(|t| t.winner.is_some_and(|w| same_side(w, side))).count()
}

fn name_of(f: &Facts, room: &Room, s: Seat) -> String {
    let mut l = seat_word(s).to_string();
    if let Some(c) = room.contract {
        if s == c.declarer {
            l += " (declarer)";
        } else if s == seat_partner(c.declarer) {
            l += " (dummy)";
        }
    }
    if s == f.human && room.players[s as usize] != "Computer" && room.players.iter().filter(|p| *p == "Computer").count() == 3 {
        l += ", you";
    }
    l
}

fn deal_figure(f: &Facts, room: &Room) -> BridgeDeal {
    let mut d = BridgeDeal::new(["", "", "", ""]);
    d.hands = [0, 1, 2, 3].map(|k| pbn_hand(&f.hands[k]));
    let hcp = |s: usize| f.hands[s].iter().map(|c| c.hcp()).sum::<i32>();
    d.names = [0u8, 1, 2, 3].map(|k| format!("{} {}", name_of(f, room, k), hcp(k as usize)));
    let decl = room.contract.map(|c| c.declarer);
    for (i, t) in room.tricks.iter().enumerate() {
        let Some(w) = t.winner else { continue };
        let j = (w as usize + 4 - t.leader as usize) % 4;
        let Some(&c) = t.cards.get(j) else { continue };
        let side = if decl.is_some_and(|d| same_side(d, w)) { 0 } else { 1 };
        d.marks.push(CardMark { seat: w as usize, card: card_code(c), note: (i + 1).to_string(), style: CardStyle::Won(side) });
    }
    d.left = vec![format!("Board {}", f.board), format!("Dealer {}", seat_word(f.dealer)), format!("Vul: {}", vul_words(f.vul))];
    let mut under = vec![];
    if room.auction.is_empty() {
        under.push("The auction was not recorded.".to_string());
    }
    if let Some(c) = room.contract {
        under.push(format!("Contract: {} by {}", contract_sym(&c), seat_word(c.declarer)));
        if let Some(t) = room.tricks.first() {
            under.push(format!("Opening lead: {} ({})", card_sym(t.cards[0]), seat_word(t.leader)));
        }
        under.push(format!("Result: {} tricks, N/S {}", room.declarer_tricks, signed(room.ns_score)));
        if !room.tricks.is_empty() && room.tricks.len() < 13 {
            under.push(format!("Tricks {}-13 claimed", room.tricks.len() + 1));
        }
    }
    d.auction = Some(Auction { dealer: f.dealer as usize, calls: room.auction.iter().map(|b| crate::annotate::call_sym(b) + if b.alert { "*" } else { "" }).collect(), under });
    if let Some(dd) = decl {
        let ds = side_word(dd);
        let other = side_word(seat_next(dd));
        d.legend = vec![
            (CardStyle::Won(0), "3".into(), format!("the card that won that trick for {ds} (declarer's side)")),
            (CardStyle::Won(1), "4".into(), format!("won that trick for {other} (the defence)")),
        ];
    }
    d
}

fn vul_words(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "none",
        Vulnerability::NS => "N/S",
        Vulnerability::EW => "E/W",
        Vulnerability::Both => "all",
    }
}

fn deal_caption(f: &Facts, room: &Room) -> String {
    let hcp: Vec<String> = [NORTH, EAST, SOUTH, WEST].iter().map(|&s| format!("{} {}", &seat_word(s)[..1], f.hands[s as usize].iter().map(|c| c.hcp()).sum::<i32>())).collect();
    let mut t = format!("The deal (high-card points after each seat: {}) and the auction.", hcp.join(", "));
    if room.auction.iter().any(|b| b.alert) {
        t += " * alerted.";
    }
    t
}

fn other_room(f: &Facts) -> Option<Para> {
    let cl = f.closed.as_ref()?;
    let mut t = match cl.contract {
        Some(c) => {
            let same = f.open.contract.is_some_and(|o| o == c);
            format!(
                "In the other room, the computer at all four seats {} {} by {} and took {} tricks: {}, N/S {}.",
                if same { "also played" } else { "played" },
                contract_sym(&c),
                seat_word(c.declarer),
                num_word(cl.declarer_tricks as i32),
                result_words(&c, cl.declarer_tricks as i32),
                signed(cl.ns_score)
            )
        }
        None => "In the other room, the computer at all four seats passed the board out.".to_string(),
    };
    if let Some(ns) = f.ns_imps() {
        t += &if ns == 0 { " No swing.".to_string() } else { format!(" {} IMP{} to {}.", cap(&num_word(ns.unsigned_abs() as i32)), if ns.abs() == 1 { "" } else { "s" }, if ns > 0 { "North-South" } else { "East-West" }) };
    }
    Some(Para::new("other", t, vec![], 2))
}

fn ing(phrase: &str) -> String {
    const VERBS: [(&str, &str); 11] = [
        ("set up", "setting up"),
        ("run", "running"),
        ("draw", "drawing"),
        ("ruff", "ruffing"),
        ("hold up", "holding up"),
        ("duck", "ducking"),
        ("unblock", "unblocking"),
        ("drive out", "driving out"),
        ("take", "taking"),
        ("give", "giving"),
        ("get", "getting"),
    ];
    for (v, g) in VERBS {
        if let Some(rest) = phrase.strip_prefix(v) {
            return format!("{g}{rest}");
        }
    }
    phrase.to_string()
}

fn headline(f: &Facts, room: &Room, p: &Play, main: Option<&(Kind, Step)>, turns: &[Turn]) -> String {
    let _ = f;
    let c = p.contract;
    let cs = contract_sym(&c);
    let made = room.declarer_tricks as i32 >= c.target_tricks();
    let Some((k, s)) = main else {
        return if made { format!("{cs}: nothing to it") } else { format!("{cs}: no way home") };
    };
    let decl_side = same_side(s.seat, c.declarer);
    let why = turns.iter().find(|t| t.step.idx == s.idx).map(|t| t.why.clone()).unwrap_or(Reason::None);
    let best = s.best();
    let flips: Vec<&Turn> = turns.iter().filter(|t| t.kind == Kind::Error && (t.step.before >= c.target_tricks()) != (t.step.after >= c.target_tricks())).collect();
    if flips.len() >= 2 && !same_side(flips[0].step.seat, flips[flips.len() - 1].step.seat) {
        return if same_side(flips[flips.len() - 1].step.seat, c.declarer) { format!("{cs}: a gift handed back") } else { format!("{cs}: one gift each") };
    }
    if let Reason::Tech(kind, phrase) = &why {
        if *kind != TechKind::RuffSluff {
            return format!("{cs}: {}", ing(phrase));
        }
    }
    match k {
        Kind::Error => {
            if let Reason::Keep(card) = why {
                return format!("{cs}: the {} was worth keeping", card_sym(card));
            }
            if let Reason::Stranded(card) = why {
                return format!("{cs}: the {} that never scored", card_sym(card));
            }
            if s.idx == 0 {
                format!("{cs}: the lead that mattered")
            } else if decl_side {
                format!("{cs}: one card at trick {}", s.trick)
            } else if best.iter().all(|b| b.suit != s.card.suit) && s.pos == 0 {
                format!("{cs}: the switch that was needed")
            } else {
                format!("{cs}: a defensive slip at trick {}", s.trick)
            }
        }
        Kind::Key => {
            if s.idx == 0 {
                format!("{cs}: finding the lead")
            } else if decl_side {
                format!("{cs}: the card that mattered at trick {}", s.trick)
            } else {
                format!("{cs}: finding the {}", card_sym(s.card))
            }
        }
    }
}

fn lesson(f: &Facts, p: &Play, main: Option<&(Kind, Step)>, turns: &[Turn], plan: &[String]) -> Para {
    let _ = f;
    let decl = p.declarer();
    let t: String = match main {
        None => "When every card gives the same result, the board is decided in the bidding: here the auction did the work.".to_string(),
        Some((k, s)) => {
            let why = turns.iter().find(|x| x.step.idx == s.idx).map(|x| x.why.clone()).unwrap_or(Reason::None);
            let decl_side = same_side(s.seat, decl);
            let best = s.best();
            let led = p.tricks.get(s.trick - 1).and_then(|x| x.cards.first().copied()).filter(|_| s.pos > 0);
            let cat = category(s, &best, p.trump, led);
            match why {
                Reason::Keep(c) if *k == Kind::Key => format!("Before playing a card, ask which one you can spare: here the {} was worth more later.", card_sym(c)),
                Reason::Stranded(_) if *k == Kind::Key => "A winner held back may never score: take the trick while you can.".into(),
                Reason::Keep(c) if c.rank >= 4 => "Spot cards win tricks: before spending a ten or a nine, ask whether it could take a trick later, once the honours have gone.".into(),
                Reason::Keep(_) => "An honour spent too soon is an honour lost: keep it until it can win a trick or promote one.".into(),
                Reason::Tech(TechKind::Unblock, _) => "Unblock: when the high cards of a suit are split, play them from the short hand first, or the long hand's winners cannot be reached.".into(),
                Reason::Tech(TechKind::HoldUp, _) => "Hold up the stopper until one defender has no card of the suit left: that cuts the defenders' link.".into(),
                Reason::Tech(TechKind::Duck, _) => "Duck a round early: giving up a trick you must lose anyway keeps a way back to the long suit.".into(),
                Reason::Tech(TechKind::DrawTrumps, _) => "Draw trumps first when the side winners are safe: every round left out gives the defence a chance to ruff.".into(),
                Reason::Tech(TechKind::Ruff, _) if decl_side => "Take the ruffs in the hand with fewer trumps: each one is an extra trick.".into(),
                Reason::Tech(TechKind::Ruff, _) => "Defenders: look for a ruff, by leading a short suit or by giving partner one.".into(),
                Reason::Tech(TechKind::Finesse, _) => "Lead towards the honours: a finesse wins when the missing card sits in front of them.".into(),
                Reason::Tech(TechKind::Promote, _) => "Drive out the other side's high cards early: then the lower honours become winners.".into(),
                Reason::Tech(TechKind::SetUp | TechKind::Run, _) if decl_side => "Set up the long suit early, while there is still a way to reach it.".into(),
                Reason::Tech(TechKind::SetUp | TechKind::Run, _) => "Defenders: set up your long suit before declarer sets up theirs; once it runs, every card is a trick.".into(),
                Reason::Stranded(_) => "Take your winners while you can still reach them: count the ways back to each hand before giving up the lead.".into(),
                Reason::Gives(w, c) if *k == Kind::Error => format!("Count the other side's tricks as well as your own: after the wrong card, {}'s {} became their extra trick.", seat_word(w), card_sym(c)),
                _ => match (cat, decl_side, k) {
                    (Cat::OpeningLead, _, Kind::Key) => "The opening lead is often the defence's biggest decision: listen to the auction and lead what it points to.".into(),
                    (Cat::OpeningLead, _, _) => "The opening lead is often the defence's biggest decision: think about what declarer needs before choosing it.".into(),
                    (Cat::FollowLow, false, _) if s.pos == 2 => "Third hand high: when partner leads low, play high enough to win the trick or force out declarer's honour.".into(),
                    (Cat::FollowHigh, false, _) if s.pos == 1 => "Second hand low: an honour played too soon often sets up declarer's cards.".into(),
                    (Cat::Discard, false, _) => "Keep the same length as dummy in its long suit, and discard from the suit that cannot matter.".into(),
                    (Cat::Discard, true, _) => "Before discarding, count the defenders' winners: keep the cards that stop their long suit.".into(),
                    (Cat::LeadSuit, false, _) => "Defenders: count declarer's tricks before switching. When declarer has enough, take your winners at once.".into(),
                    (Cat::RuffNot, _, _) => "A ruff that wins a trick is rarely wrong: count what a discard gains first.".into(),
                    (Cat::RuffInstead, _, _) => "Do not ruff by reflex: sometimes a discard keeps the trump that matters later.".into(),
                    _ if !plan.is_empty() && decl_side => format!("Make the plan at trick one and keep to it: {}.", and_list(plan)),
                    _ => "Count the tricks before each key card: how many are needed, and where they come from.".into(),
                },
            }
        }
    };
    Para::new("lesson", t, vec![], 2)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named {
    pub cards: BTreeSet<(u8, u8)>,
    pub numbers: BTreeSet<i64>,
    pub techniques: BTreeSet<&'static str>,
    pub capitals: BTreeSet<String>,
    pub starts: BTreeSet<String>,
    pub words: BTreeSet<String>,
}

const TECH_WORDS: &[(&str, &str)] = &[
    ("finess", "finesse"),
    ("squeez", "squeeze"),
    ("endplay", "endplay"),
    ("end-play", "endplay"),
    ("throw-in", "endplay"),
    ("throw in", "endplay"),
    ("thrown in", "endplay"),
    ("strip", "endplay"),
    ("unblock", "unblock"),
    ("hold up", "hold up"),
    ("held up", "hold up"),
    ("hold-up", "hold up"),
    ("holding up", "hold up"),
    ("duck", "duck"),
    ("crossruff", "crossruff"),
    ("cross-ruff", "crossruff"),
    ("ruff and discard", "ruff and discard"),
    ("ruff-sluff", "ruff and discard"),
    ("sluff", "ruff and discard"),
    ("ruff", "ruff"),
    ("trumped", "ruff"),
    ("draw trumps", "draw trumps"),
    ("drew trumps", "draw trumps"),
    ("drawing trumps", "draw trumps"),
    ("draw the trumps", "draw trumps"),
    ("drew the trumps", "draw trumps"),
    ("set up", "set up"),
    ("sets up", "set up"),
    ("setting up", "set up"),
    ("establish", "set up"),
    ("promot", "promote"),
    ("run the", "run"),
    ("ran the", "run"),
    ("running the", "run"),
    ("runs the", "run"),
    ("safety play", "safety play"),
    ("coup", "coup"),
    ("dummy reversal", "dummy reversal"),
    ("loser on loser", "loser on loser"),
    ("loser-on-loser", "loser on loser"),
    ("elimination", "endplay"),
    ("overtak", "overtake"),
    ("signal", "signal"),
    ("count", "count"),
];

const RANK_WORDS: [(&str, u8); 13] = [
    ("ace", 0),
    ("king", 1),
    ("queen", 2),
    ("jack", 3),
    ("ten", 4),
    ("nine", 5),
    ("eight", 6),
    ("seven", 7),
    ("six", 8),
    ("five", 9),
    ("four", 10),
    ("three", 11),
    ("two", 12),
];

const STARTERS: &[&str] = &[
    "a", "an", "the", "this", "that", "these", "those", "in", "at", "on", "with", "but", "so", "then", "when", "after", "before", "here", "it", "its", "only", "had", "if", "now", "both", "one",
    "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "declarer", "dummy", "there", "what", "why", "how", "no", "not", "every", "each", "all",
    "as", "by", "from", "for", "to", "once", "still", "yet", "and", "or", "instead", "even", "just", "for", "playing", "leading", "keep", "take", "count", "draw", "ruff", "hold", "unblock", "set",
    "run", "drive", "make", "play", "lead", "never", "always", "first", "second", "third", "fourth", "fifth", "last", "best", "worse", "his", "her", "their", "our", "your", "you", "we", "they", "he",
    "she", "defenders", "defence", "partner", "trumps", "seeing", "with", "without", "over", "under", "result", "lesson", "moral", "note", "look", "watch", "consider", "imagine", "suppose",
    "luckily", "sadly", "alas", "unfortunately", "fortunately", "indeed", "meanwhile", "however", "still", "ten", "nothing", "everything", "nobody", "west", "east", "north", "south", "double",
];

fn suit_of_char(c: char) -> Option<u8> {
    match c {
        '\u{2660}' => Some(0),
        '\u{2665}' => Some(1),
        '\u{2666}' => Some(2),
        '\u{2663}' => Some(3),
        _ => None,
    }
}

pub fn named(text: &str) -> Named {
    let mut n = Named::default();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if let Some(s) = suit_of_char(chars[i]) {
            let mut j = i + 1;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            let rest: String = chars[j..chars.len().min(j + 2)].iter().collect();
            let r = if rest.starts_with("10") {
                Some((4u8, 2))
            } else {
                rest.chars().next().and_then(|c| "AKQJT98765432".find(c.to_ascii_uppercase()).filter(|_| c.is_ascii_alphanumeric() && (c.is_ascii_digit() || c.is_ascii_uppercase())).map(|p| (p as u8, 1)))
            };
            if let Some((rk, len)) = r {
                let after = chars.get(j + len).copied();
                if !after.is_some_and(|a| a.is_ascii_alphanumeric()) {
                    n.cards.insert((s, rk));
                    i = j + len;
                    continue;
                }
            }
        }
        i += 1;
    }
    let lower = text.to_lowercase();
    let words: Vec<String> = lower.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(String::from).collect();
    for (k, w) in words.iter().enumerate() {
        if let Some(&(_, r)) = RANK_WORDS.iter().find(|(x, _)| x == w) {
            if words.get(k + 1).map(String::as_str) == Some("of") {
                if let Some(s) = words.get(k + 2).and_then(|x| SUIT_PL.iter().position(|p| p == x)) {
                    n.cards.insert((s as u8, r));
                }
            }
            if k > 0 {
                if let Some(s) = SUIT_ONE.iter().position(|p| *p == words[k - 1]) {
                    n.cards.insert((s as u8, r));
                }
            }
        }
    }
    let mut digits = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            digits.push(c);
        } else {
            if !digits.is_empty() {
                if let Ok(v) = digits.parse::<i64>() {
                    n.numbers.insert(v);
                }
            }
            digits.clear();
        }
    }
    for &(_, r) in &n.cards.clone() {
        if r == 4 {
            let alone = text.split(|c: char| !c.is_ascii_digit()).filter(|x| *x == "10").count();
            let as_card = chars.windows(3).filter(|w| suit_of_char(w[0]).is_some() && w[1] == '1' && w[2] == '0').count() + chars.windows(4).filter(|w| suit_of_char(w[0]).is_some() && w[1] == ' ' && w[2] == '1' && w[3] == '0').count();
            if alone <= as_card {
                n.numbers.remove(&10);
            }
        } else if r >= 5 {
            let d = (14 - r as i64).to_string();
            let alone = text.split(|c: char| !c.is_ascii_digit()).filter(|x| *x == d).count();
            let as_card = chars.windows(2).filter(|w| suit_of_char(w[0]).is_some() && w[1].to_string() == d).count();
            if alone <= as_card {
                n.numbers.remove(&(14 - r as i64));
            }
        }
    }
    for (k, w) in words.iter().enumerate() {
        if let Some(v) = NUM_WORDS.iter().position(|x| x == w) {
            let card_word = RANK_WORDS.iter().any(|(x, _)| x == w) && (words.get(k + 1).map(String::as_str) == Some("of") || (k > 0 && SUIT_ONE.contains(&words[k - 1].as_str())));
            let pronoun = *w == "one" && k > 0 && ["the", "this", "that", "no", "any", "every", "each", "which"].contains(&words[k - 1].as_str());
            if !card_word && !pronoun {
                n.numbers.insert(v as i64);
            }
        }
        if let Some(v) = ORDINALS.iter().position(|x| !x.is_empty() && x == w) {
            n.numbers.insert(v as i64);
        }
        n.words.insert(w.clone());
    }
    for (stem, canon) in TECH_WORDS {
        if lower.contains(stem) {
            n.techniques.insert(canon);
        }
    }
    if n.techniques.contains("ruff and discard") && !lower.replace("ruff and discard", "").replace("ruff-sluff", "").contains("ruff") {
        n.techniques.remove("ruff");
    }
    let mut start = true;
    for raw in text.split_whitespace() {
        let w: String = raw.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
        let w = w.strip_suffix("'s").or_else(|| w.strip_suffix("\u{2019}s")).map(String::from).unwrap_or(w);
        let first = w.chars().next();
        if let Some(fc) = first {
            if fc.is_uppercase() && w.chars().any(|c| c.is_lowercase()) {
                if start {
                    n.starts.insert(w.clone());
                } else {
                    n.capitals.insert(w.clone());
                }
            }
        }
        start = raw.ends_with('.') || raw.ends_with('!') || raw.ends_with('?') || raw.ends_with(':');
    }
    n
}

pub fn check_prose(text: &str, para: &Para) -> Result<(), String> {
    let t = text.trim();
    if t.is_empty() {
        return Err("empty".into());
    }
    if t.chars().count() > 140 * para.sentences.max(1) {
        return Err("too long".into());
    }
    let sentences = iq_llm::brief::sentences(t).len();
    if sentences > para.sentences {
        return Err(format!("{sentences} sentences, at most {}", para.sentences));
    }
    let src = format!("{} {}", para.text, para.facts.join(" "));
    let have = named(&src);
    let got = named(t);
    let extra: Vec<String> = got.cards.difference(&have.cards).map(|(s, r)| card_sym(Card::new(*s, *r))).collect();
    if !extra.is_empty() {
        return Err(format!("names cards not in the facts: {}", extra.join(" ")));
    }
    let nums: Vec<i64> = got.numbers.difference(&have.numbers).copied().collect();
    if !nums.is_empty() {
        return Err(format!("numbers not in the facts: {nums:?}"));
    }
    let techs: Vec<&&str> = got.techniques.difference(&have.techniques).collect();
    if !techs.is_empty() {
        return Err(format!("techniques not in the facts: {techs:?}"));
    }
    let known = |w: &str| {
        let l = w.to_lowercase();
        have.words.contains(&l) || have.capitals.contains(w) || have.starts.contains(w)
    };
    const PLACES: &[&str] = &["North", "South", "East", "West", "North-South", "East-West", "NT", "IMP", "IMPs"];
    for w in &got.capitals {
        if !PLACES.contains(&w.as_str()) && !have.capitals.contains(w) && !have.starts.contains(w) {
            return Err(format!("a name not in the facts: {w}"));
        }
    }
    for w in &got.starts {
        if !STARTERS.contains(&w.to_lowercase().as_str()) && !known(w) {
            return Err(format!("a sentence starts with a word not in the facts: {w}"));
        }
    }
    let banned = ["newspaper", "book", "author", "columnist", "expert", "champion", "world-class", "famous"];
    let lower = t.to_lowercase();
    if let Some(b) = banned.iter().find(|b| lower.contains(*b) && !src.to_lowercase().contains(*b)) {
        return Err(format!("a word the column does not use: {b}"));
    }
    Ok(())
}

pub fn facts_from_boards(open: &biq_core::sgw::SgwBoard, closed: Option<&biq_core::sgw::SgwBoard>, scoring: &str) -> Facts {
    let room = |b: &biq_core::sgw::SgwBoard| Room {
        players: b.players.clone(),
        auction: b.auction.clone(),
        tricks: b.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect(),
        contract: b.contract,
        declarer_tricks: b.declarer_tricks.unwrap_or(0),
        ns_score: b.ns_score.unwrap_or(0),
        ns_system: String::new(),
        ew_system: String::new(),
        lost: None,
        signals: vec![],
    };
    let human = (0..4u8).find(|&s| {
        let p = open.players[s as usize].to_lowercase();
        !p.is_empty() && p != "computer" && !p.starts_with("computer")
    });
    Facts {
        board: open.number,
        dealer: open.dealer,
        vul: open.vul,
        hands: open.hands.clone(),
        when: [2026, 12, 14, 12, 0],
        event: crate::annotate::PROGRAM.into(),
        scoring: if scoring.to_lowercase().contains("imp") || scoring.is_empty() { "IMP".into() } else { scoring.into() },
        human: human.unwrap_or(SOUTH),
        human_name: String::new(),
        conventions: Default::default(),
        open: room(open),
        closed: closed.map(room),
        dd: None,
        ai: vec![],
        table_notes: vec![],
        variations: vec![],
    }
}
