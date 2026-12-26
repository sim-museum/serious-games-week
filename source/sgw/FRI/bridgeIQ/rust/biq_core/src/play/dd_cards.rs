// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::dds;
use crate::models::{trick_winner, Card, Hand, Rank, Seat, Suit, Trick, NOTRUMP};
use std::collections::HashMap;
use std::sync::Mutex;

const RANKS: &[u8; 13] = b"AKQJT98765432";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub remaining: [u64; 4],
    pub leader: Seat,
    pub cur: Vec<u8>,
    pub to_play: Seat,
    pub won_ns: i32,
    pub won_ew: i32,
}

fn slice_to(len: usize, n: i64) -> usize {
    if n < 0 {
        (len as i64 + n).max(0) as usize
    } else {
        (n as usize).min(len)
    }
}

pub fn position(original_hands: &[Option<Hand>; 4], tricks: &[Trick], step: i64) -> Option<Position> {
    let mut remaining = [0u64; 4];
    for s in 0..4 {
        if let Some(h) = &original_hands[s] {
            for c in &h.cards {
                remaining[s] |= 1u64 << c.code52();
            }
        }
    }
    if remaining.iter().any(|m| m.count_ones() != 13) {
        return None;
    }
    let (mut won_ns, mut won_ew) = (0, 0);
    let mut left = step;
    for t in tricks {
        let n = t.cards.len();
        if left >= n as i64 && n == 4 {
            for (i, c) in t.cards.iter().enumerate() {
                remaining[(t.leader as usize + i) % 4] &= !(1u64 << c.code52());
            }
            let w = t.winner?;
            if w & 1 == 0 {
                won_ns += 1;
            } else {
                won_ew += 1;
            }
            left -= n as i64;
            continue;
        }
        let k = slice_to(n, left);
        let cur = &t.cards[..k];
        for (i, c) in cur.iter().enumerate() {
            remaining[(t.leader as usize + i) % 4] &= !(1u64 << c.code52());
        }
        let to_play = ((t.leader as usize + cur.len()) % 4) as Seat;
        if remaining[to_play as usize] == 0 {
            return None;
        }
        return Some(Position { remaining, leader: t.leader, cur: cur.iter().map(|c| c.code52()).collect(), to_play, won_ns, won_ew });
    }
    None
}

pub fn pbn_of(remaining: &[u64; 4]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for s in 0..4 {
        let mut by: [Vec<u8>; 4] = Default::default();
        for c in 0..52u8 {
            if remaining[s] & (1u64 << c) != 0 {
                by[(c / 13) as usize].push(c % 13);
            }
        }
        let suits: Vec<String> = by.iter().map(|x| x.iter().map(|&r| RANKS[r as usize] as char).collect::<String>()).collect();
        parts.push(suits.join("."));
    }
    format!("N:{}", parts.join(" "))
}

type Key = (String, i32, u8, Vec<u8>);
static CACHE: Mutex<Option<HashMap<Key, Vec<(u8, i32)>>>> = Mutex::new(None);

pub fn card_tricks(original_hands: &[Option<Hand>; 4], tricks: &[Trick], step: i64, trump: Option<Suit>) -> Option<(Seat, Vec<(Card, i32)>)> {
    let pos = position(original_hands, tricks, step)?;
    let pbn = pbn_of(&pos.remaining);
    let strain = match trump {
        None => 5,
        Some(NOTRUMP) => 5,
        Some(t) => t as i32 + 1,
    };
    let key: Key = (pbn.clone(), strain, pos.leader, pos.cur.clone());
    let cached = CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key).cloned());
    let entry = match cached {
        Some(e) => e,
        None => {
            let res = dds::solve(strain, pos.leader as i32, &pos.cur, &[pbn.as_str()], 3);
            let e: Vec<(u8, i32)> = res.iter().filter(|(_, v)| !v.is_empty()).map(|(c, v)| (*c, v[0])).collect();
            CACHE.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, e.clone());
            e
        }
    };
    let won = if pos.to_play & 1 == 0 { pos.won_ns } else { pos.won_ew };
    let mut out: Vec<(Card, i32)> = Vec::new();
    for (c, f) in entry {
        let card = Card::from_code52(c);
        let v = won + f;
        match out.iter_mut().find(|(k, _)| *k == card) {
            Some(e) => e.1 = v,
            None => out.push((card, v)),
        }
    }
    if out.is_empty() { None } else { Some((pos.to_play, out)) }
}

pub fn declarer_dd(original_hands: &[Option<Hand>; 4], tricks: &[Trick], step: i64, trump: Option<Suit>, declarer: Seat) -> Option<i32> {
    let (to_play, tr) = card_tricks(original_hands, tricks, step, trump)?;
    let best = tr.iter().map(|(_, v)| *v).max().unwrap();
    Some(if (to_play & 1 == 0) == (declarer & 1 == 0) { best } else { 13 - best })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lost {
    pub trick: i32,
    pub seat: Seat,
    pub card: Card,
    pub lost: i32,
    pub step: i64,
    pub best: Vec<Card>,
}

pub fn tricks_lost(original_hands: &[Option<Hand>; 4], tricks: &[Trick], trump: Option<Suit>) -> Vec<Lost> {
    let mut out = Vec::new();
    let mut step: i64 = 0;
    for (t_i, t) in tricks.iter().enumerate() {
        for &c in &t.cards {
            if let Some((seat, tr)) = card_tricks(original_hands, tricks, step, trump) {
                let v = tr.iter().find(|(k, _)| *k == c).map(|(_, v)| *v);
                let top = tr.iter().map(|(_, v)| *v).max().unwrap();
                if let Some(v) = v {
                    if top > v {
                        let mut best: Vec<Card> = tr.iter().filter(|(_, n)| *n == top).map(|(k, _)| *k).collect();
                        best.sort_by_key(|b| (b.suit, b.rank));
                        out.push(Lost { trick: t_i as i32 + 1, seat, card: c, lost: top - v, step, best });
                    }
                }
            }
            step += 1;
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineEntry {
    pub trick: i32,
    pub seat: Seat,
    pub card: Card,
    pub won_by: Option<Seat>,
}

fn add_card(t: &mut Trick, card: Card, trump: Option<Suit>) {
    t.cards.push(card);
    if t.cards.len() == 4 {
        t.winner = Some(trick_winner(&t.cards, t.leader, trump));
    }
}

pub fn dd_line(original_hands: &[Option<Hand>; 4], tricks: &[Trick], step: i64, trump: Option<Suit>, card: Card, extra_tricks: i64) -> Vec<LineEntry> {
    let mut synth: Vec<Trick> = Vec::new();
    let mut left = step;
    for t in tricks {
        if left <= 0 {
            break;
        }
        let mut nt = Trick { cards: Vec::new(), leader: t.leader, winner: None };
        for &c in &t.cards[..slice_to(t.cards.len(), left)] {
            add_card(&mut nt, c, trump);
        }
        left -= nt.cards.len() as i64;
        synth.push(nt);
    }
    if left > 0 {
        return Vec::new();
    }
    if synth.is_empty() {
        if tricks.is_empty() {
            return Vec::new();
        }
        synth.push(Trick { cards: Vec::new(), leader: tricks[0].leader, winner: None });
    } else if synth.last().unwrap().cards.len() == 4 {
        match synth.last().unwrap().winner {
            None => return Vec::new(),
            Some(w) => synth.push(Trick { cards: Vec::new(), leader: w, winner: None }),
        }
    }
    let mut out: Vec<LineEntry> = Vec::new();
    let last_trick = synth.len() as i64 + extra_tricks;
    let mut cur = step;
    let mut nxt = card;
    loop {
        let n_synth = synth.len();
        let t = synth.last_mut().unwrap();
        let seat = ((t.leader as usize + t.cards.len()) % 4) as Seat;
        add_card(t, nxt, trump);
        cur += 1;
        out.push(LineEntry { trick: n_synth as i32, seat, card: nxt, won_by: if t.cards.len() == 4 { t.winner } else { None } });
        if t.cards.len() == 4 {
            if n_synth as i64 >= last_trick.min(13) || t.winner.is_none() {
                break;
            }
            let w = t.winner.unwrap();
            synth.push(Trick { cards: Vec::new(), leader: w, winner: None });
        }
        let got = card_tricks(original_hands, &synth, cur, trump);
        let Some((_, tr)) = got else { break };
        let top = tr.iter().map(|(_, v)| *v).max().unwrap();
        let mut pick: Option<Card> = None;
        for (k, v) in &tr {
            if *v == top {
                match pick {
                    None => pick = Some(*k),
                    Some(p) if (k.rank, k.suit) > (p.rank, p.suit) => pick = Some(*k),
                    _ => {}
                }
            }
        }
        nxt = pick.unwrap();
    }
    out
}

pub fn hands_text(original_hands: &[Option<Hand>; 4], tricks: &[Trick], step: i64) -> String {
    let Some(pos) = position(original_hands, tricks, step) else { return String::new() };
    let mut out: Vec<String> = Vec::new();
    for seat in 0..4usize {
        let mut suits: Vec<String> = Vec::new();
        for (su, ch) in [(0u8, 'S'), (1, 'H'), (2, 'D'), (3, 'C')] {
            let mut rs: Vec<u8> = (0..52u8).filter(|&c| pos.remaining[seat] & (1u64 << c) != 0 && c / 13 == su).map(|c| c % 13).collect();
            rs.sort();
            let txt: String = rs.iter().map(|&r| RANKS[r as usize] as char).collect();
            suits.push(format!("{} {}", ch, if txt.is_empty() { "-".to_string() } else { txt }));
        }
        out.push(format!("{}: {}", "NESW".as_bytes()[seat] as char, suits.join(" ")));
    }
    out.join(" | ")
}

pub fn line_text(line: &[LineEntry]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut cur: Option<i32> = None;
    let mut cards: Vec<String> = Vec::new();
    for d in line {
        if Some(d.trick) != cur {
            if !cards.is_empty() {
                parts.push(format!("trick {}: {}", cur.unwrap(), cards.join(", ")));
            }
            cur = Some(d.trick);
            cards = Vec::new();
        }
        cards.push(format!("{} {}", "NESW".as_bytes()[d.seat as usize] as char, d.card.to_str()));
        if let Some(w) = d.won_by {
            let l = cards.last_mut().unwrap();
            l.push_str(&format!(" ({} wins)", "NESW".as_bytes()[w as usize] as char));
        }
    }
    if !cards.is_empty() {
        parts.push(format!("trick {}: {}", cur.unwrap(), cards.join(", ")));
    }
    parts.join("; ")
}

pub fn lost_keys(lost: &[Lost]) -> std::collections::BTreeSet<(Seat, Suit, Rank)> {
    lost.iter().map(|d| (d.seat, d.card.suit, d.card.rank)).collect()
}
