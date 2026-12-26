// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Seat};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

const ORDER: &str = "NESW";
pub const RK: &str = "AKQJT98765432";
pub const SU: &str = "SHDC";

fn order_index(s: char) -> usize {
    ORDER.find(s).unwrap_or_else(|| panic!("ValueError: substring not found: {}", s))
}

fn rk_index(c: char) -> usize {
    RK.find(c).unwrap_or_else(|| panic!("ValueError: substring not found: {}", c))
}

fn first(c: &str) -> char {
    c.chars().next().expect("IndexError: string index out of range")
}

fn second(c: &str) -> char {
    c.chars().nth(1).expect("IndexError: string index out of range")
}

pub fn nxt(s: char, k: i64) -> char {
    let i = order_index(s) as i64;
    ORDER.as_bytes()[(i + k).rem_euclid(4) as usize] as char
}

pub fn winner(leader: char, cards: &[String], trump: Option<char>) -> char {
    let mut best = 0usize;
    for k in 1..cards.len() {
        let (a, b) = (&cards[k], &cards[best]);
        if first(a) == first(b) {
            if rk_index(second(a)) < rk_index(second(b)) {
                best = k;
            }
        } else if trump.is_some() && Some(first(a)) == trump {
            best = k;
        }
    }
    nxt(leader, best as i64)
}

pub fn suit_of(cs: &[String], su: char) -> Vec<String> {
    cs.iter().filter(|c| first(c) == su).cloned().collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub level: i64,
    pub trump: Option<char>,
    pub decl: char,
    pub dummy: char,
    pub me: char,
    pub partner: char,
    pub mine: Vec<String>,
    pub dummy_cards: Vec<String>,
    pub tricks: Vec<(char, Vec<String>)>,
    pub plays: Vec<(usize, usize, char, String, char)>,
    pub played: HashSet<String>,
    pub shown_out: HashMap<char, HashSet<char>>,
    pub def_tricks: i64,
    pub need: i64,
    pub tno: i64,
}

pub fn make_view(me: char, decl: char, level: i64, trump: Option<char>, mine: &[String], dummy_cards: &[String], tricks: &[(char, Vec<String>)]) -> View {
    let mut plays = Vec::new();
    for (t, (ld, cs)) in tricks.iter().enumerate() {
        for (k, c) in cs.iter().enumerate() {
            plays.push((t, k, nxt(*ld, k as i64), c.clone(), first(&cs[0])));
        }
    }
    let mut shown_out: HashMap<char, HashSet<char>> = ORDER.chars().map(|s| (s, HashSet::new())).collect();
    for (_t, _k, s, c, led) in &plays {
        if first(c) != *led {
            shown_out.get_mut(s).unwrap().insert(*led);
        }
    }
    let mut def_tricks = 0;
    for (ld, cs) in tricks {
        let w = winner(*ld, cs, trump);
        if ("NS".contains(w)) != ("NS".contains(decl)) {
            def_tricks += 1;
        }
    }
    let dummy = nxt(decl, 2);
    View {
        level,
        trump,
        decl,
        dummy,
        me,
        partner: nxt(me, 2),
        mine: mine.to_vec(),
        dummy_cards: dummy_cards.to_vec(),
        tricks: tricks.to_vec(),
        played: plays.iter().map(|p| p.3.clone()).collect(),
        plays,
        shown_out,
        def_tricks,
        need: 14 - (level + 6) - def_tricks,
        tno: tricks.len() as i64 + 1,
    }
}

fn card_string(suit: u8, rank: u8) -> String {
    let mut s = String::new();
    s.push(SU.as_bytes()[suit as usize] as char);
    s.push(RK.as_bytes()[rank as usize] as char);
    s
}

pub fn view_from_board(b: &BoardState, seat: Seat, declarer: Seat, trump_suit: Option<u8>) -> Option<View> {
    if b.tricks.is_empty() {
        return None;
    }
    let contract = b.contract.as_ref()?;
    let s = |c: &crate::models::Card| card_string(c.suit, c.rank);
    let tricks: Vec<(char, Vec<String>)> = b
        .tricks
        .iter()
        .filter(|t| t.cards.len() == 4)
        .map(|t| ("NESW".as_bytes()[t.leader as usize] as char, t.cards.iter().map(s).collect()))
        .collect();
    let dummy = (declarer + 2) % 4;
    let trump = trump_suit.map(|t| SU.as_bytes()[t as usize] as char);
    let mine: Vec<String> = b.hands[seat as usize].as_ref().unwrap_or_else(|| panic!("KeyError: hand {}", seat)).cards.iter().map(s).collect();
    let dummy_cards: Vec<String> = match &b.hands[dummy as usize] {
        Some(h) => h.cards.iter().map(s).collect(),
        None => Vec::new(),
    };
    Some(make_view(
        "NESW".as_bytes()[seat as usize] as char,
        "NESW".as_bytes()[declarer as usize] as char,
        contract.level as i64,
        trump,
        &mine,
        &dummy_cards,
        &tricks,
    ))
}

pub fn is_master(v: &View, card: &str) -> bool {
    let mine: HashSet<&str> = v.mine.iter().map(|s| s.as_str()).collect();
    for r in RK.chars() {
        let mut c = String::new();
        c.push(first(card));
        c.push(r);
        if c == card {
            return true;
        }
        if !v.played.contains(&c) && !mine.contains(c.as_str()) {
            return false;
        }
    }
    true
}

pub fn sure_winners(v: &View) -> i64 {
    let mut n = 0;
    let trump = v.trump;
    let dtr = match trump {
        Some(t) => !suit_of(&v.dummy_cards, t).is_empty(),
        None => false,
    };
    for su in SU.chars() {
        let mine = suit_of(&v.mine, su);
        if mine.is_empty() {
            continue;
        }
        let mut k: i64 = 0;
        for r in RK.chars() {
            let mut c = String::new();
            c.push(su);
            c.push(r);
            if v.played.contains(&c) {
                continue;
            }
            if mine.contains(&c) {
                k += 1;
            } else {
                break;
            }
        }
        if trump.is_some() && Some(su) != trump {
            if dtr {
                k = k.min(suit_of(&v.dummy_cards, su).len() as i64);
            }
            if v.shown_out[&v.decl].contains(&su) {
                k = 0;
            }
        }
        n += k;
    }
    n
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Situation {
    pub nt: bool,
    pub seatrel: &'static str,
    pub prev_by: &'static str,
    pub prev_suit: char,
    pub op_by: &'static str,
    pub op_suit: char,
    pub tno: i64,
    pub need: i64,
    pub sure: i64,
    pub cashout: bool,
    pub have_same: bool,
    pub same_len: usize,
    pub same_master: bool,
    pub dummy_same: usize,
    pub decl_out_same: bool,
    pub dummy_trumps: bool,
    pub my_trumps: usize,
    pub led_by: HashMap<char, HashSet<char>>,
}

pub fn situation(v: &View) -> Situation {
    let (me, partner, decl, dummy) = (v.me, v.partner, v.decl, v.dummy);
    let (last_ld, last_cs) = v.tricks.last().expect("IndexError: list index out of range");
    let prev_by = if *last_ld == me {
        "me"
    } else if *last_ld == partner {
        "pd"
    } else if *last_ld == decl {
        "decl"
    } else if *last_ld == dummy {
        "dummy"
    } else {
        panic!("KeyError: {}", last_ld)
    };
    let prev_suit = first(&last_cs[0]);
    let (op_ld, op_cs) = &v.tricks[0];
    let sw = sure_winners(v);
    let same = suit_of(&v.mine, prev_suit);
    let same_top = same.iter().min_by_key(|c| rk_index(second(c)));
    let dsame = suit_of(&v.dummy_cards, prev_suit);
    let trump = v.trump;
    let mut led_by: HashMap<char, HashSet<char>> = HashMap::new();
    for (_t, k, s, c, _l) in &v.plays {
        if *k == 0 {
            led_by.entry(first(c)).or_default().insert(*s);
        }
    }
    Situation {
        nt: trump.is_none(),
        seatrel: if me == nxt(decl, 1) { "LHO" } else { "RHO" },
        prev_by,
        prev_suit,
        op_by: if *op_ld == me { "me" } else { "pd" },
        op_suit: first(&op_cs[0]),
        tno: v.tno,
        need: v.need,
        sure: sw,
        cashout: sw >= v.need && v.need > 0,
        have_same: !same.is_empty(),
        same_len: same.len(),
        same_master: same_top.map(|t| is_master(v, t)).unwrap_or(false),
        dummy_same: dsame.len(),
        decl_out_same: v.shown_out[&decl].contains(&prev_suit),
        dummy_trumps: trump.map(|t| !suit_of(&v.dummy_cards, t).is_empty()).unwrap_or(false),
        my_trumps: trump.map(|t| suit_of(&v.mine, t).len()).unwrap_or(0),
        led_by,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardKind {
    pub suit: &'static str,
    pub lvl: &'static str,
    pub win: bool,
    pub dlen: &'static str,
    pub dhon: bool,
}

pub fn card_kind(v: &View, sit: &Situation, card: &str) -> CardKind {
    let (me, partner, decl) = (v.me, v.partner, v.decl);
    let trump = v.trump;
    let su = first(card);
    let led_by = &sit.led_by;
    let led = |s: char, who: char| led_by.get(&s).map(|x| x.contains(&who)).unwrap_or(false);
    let dummy_in_su = suit_of(&v.dummy_cards, su);
    let sk = if trump.is_some() && Some(su) == trump {
        "trump"
    } else if trump.is_some() && dummy_in_su.is_empty() && v.shown_out[&decl].contains(&su) && !suit_of(&v.dummy_cards, trump.unwrap()).is_empty() {
        "ruffsluff"
    } else if su == sit.prev_suit {
        "same"
    } else if led(su, partner) {
        "pdsuit"
    } else if led(su, me) {
        "mysuit"
    } else if led_by.get(&su).map(|x| !x.is_empty()).unwrap_or(false) {
        "theirsuit"
    } else {
        "new"
    };
    let mut mine = suit_of(&v.mine, su);
    mine.sort_by_key(|c| rk_index(second(c)));
    let i = mine.iter().position(|c| c == card).unwrap_or(0);
    let lvl = if mine.len() == 1 {
        "only"
    } else if i == 0 {
        "top"
    } else if i == mine.len() - 1 {
        "low"
    } else {
        "mid"
    };
    let dm = &dummy_in_su;
    let dlen = if dm.is_empty() {
        "dv"
    } else if dm.len() <= 2 {
        "ds"
    } else if dm.len() == 3 {
        "dm"
    } else {
        "dl"
    };
    CardKind { suit: sk, lvl, win: is_master(v, card), dlen, dhon: dm.iter().any(|c| "AKQ".contains(second(c))) }
}

pub struct Rule {
    pub name: &'static str,
    pub margin: f64,
    pub matches: fn(&Situation) -> bool,
    pub kind: fn(&CardKind) -> bool,
}

fn nocont_match(s: &Situation) -> bool {
    s.nt && s.prev_by == "dummy" && s.have_same
}
fn nocont_kind(k: &CardKind) -> bool {
    k.suit != "same"
}

pub const RULES: [Rule; 1] = [Rule { name: "NOCONT_DUMMY_NT", margin: 0.2, matches: nocont_match, kind: nocont_kind }];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Last {
    pub rule: Option<String>,
    pub fired: Option<bool>,
    pub why: Option<String>,
    pub cand: Option<String>,
    pub gap: Option<f64>,
    pub on: Option<bool>,
}

static LAST: Mutex<Last> = Mutex::new(Last { rule: None, fired: None, why: None, cand: None, gap: None, on: None });

pub fn last() -> Last {
    LAST.lock().unwrap().clone()
}

pub fn on(name: &str) -> bool {
    std::env::var(format!("BIQ_DEF_ONLEAD_{}", name)).map(|v| v == "1").unwrap_or(false)
}

pub fn low_first(c52: i64) -> i64 {
    c52.rem_euclid(13)
}

pub fn round4(x: f64) -> f64 {
    format!("{:.4}", x).parse().unwrap()
}

fn nm(c52: u8) -> String {
    card_string(c52 / 13, c52 % 13)
}

pub fn choose(b: &BoardState, seat: Seat, declarer: Seat, trump_suit: Option<u8>, avg: &[(u8, f64)], current: u8) -> Result<Option<u8>, String> {
    *LAST.lock().unwrap() = Last::default();
    if RULES.is_empty() {
        return Ok(None);
    }
    let v = match view_from_board(b, seat, declarer, trump_suit) {
        Some(v) => v,
        None => return Ok(None),
    };
    let sit = situation(&v);
    for rule in RULES.iter() {
        if !(rule.matches)(&sit) {
            continue;
        }
        let kinds: Vec<(u8, CardKind)> = avg.iter().map(|&(c, _)| (c, card_kind(&v, &sit, &nm(c)))).collect();
        let cur_kind = kinds.iter().find(|(c, _)| *c == current).ok_or_else(|| format!("KeyError: {}", current))?;
        if (rule.kind)(&cur_kind.1) {
            let mut l = LAST.lock().unwrap();
            l.rule = Some(rule.name.to_string());
            l.fired = Some(false);
            l.why = Some("already that kind".to_string());
            return Ok(None);
        }
        let cands: Vec<u8> = kinds.iter().filter(|(_, k)| (rule.kind)(k)).map(|(c, _)| *c).collect();
        if cands.is_empty() {
            continue;
        }
        let avg_of = |c: u8| avg.iter().find(|(k, _)| *k == c).unwrap().1;
        let mut best = avg[0].1;
        for &(_, x) in &avg[1..] {
            if x > best {
                best = x;
            }
        }
        let mut pick = cands[0];
        for &c in &cands[1..] {
            let (a, b2) = ((avg_of(c), low_first(c as i64)), (avg_of(pick), low_first(pick as i64)));
            if a.0 > b2.0 || (a.0 == b2.0 && a.1 > b2.1) {
                pick = c;
            }
        }
        let gap = best - avg_of(pick);
        let on_now = on(rule.name);
        {
            let mut l = LAST.lock().unwrap();
            l.rule = Some(rule.name.to_string());
            l.cand = Some(nm(pick));
            l.gap = Some(round4(gap));
            l.on = Some(on_now);
            l.fired = Some(false);
        }
        if gap > rule.margin + 1e-9 {
            LAST.lock().unwrap().why = Some("margin".to_string());
            return Ok(None);
        }
        if !on_now {
            LAST.lock().unwrap().why = Some("switch off".to_string());
            return Ok(None);
        }
        LAST.lock().unwrap().fired = Some(true);
        return Ok(Some(pick));
    }
    Ok(None)
}
