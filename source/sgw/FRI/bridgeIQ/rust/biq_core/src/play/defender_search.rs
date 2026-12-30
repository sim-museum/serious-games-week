// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::type_complexity)]

use super::declarer_search::{nopeek_decide, sadd, _c52, _sample_defenders, _winner, ALL, R};
use crate::bidder::bid_sim;
use crate::dds;
use crate::models::*;
use std::collections::HashMap;

const RANKS: &[u8; 13] = b"AKQJT98765432";

pub type DdCache = HashMap<(Seat, Vec<u8>, String), Vec<u8>>;

pub fn _strain_i(trump: Option<Suit>) -> i32 {
    match trump {
        None => 5,
        Some(t) => t as i32 + 1,
    }
}

pub fn _pbn(hands: &[Vec<Card>; 4]) -> String {
    let one = |cards: &Vec<Card>| -> String {
        let mut by: [Vec<u8>; 4] = Default::default();
        for c in cards {
            by[c.suit as usize].push(c.rank);
        }
        by.iter_mut()
            .map(|s| {
                s.sort();
                s.iter().map(|&r| RANKS[r as usize] as char).collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(".")
    };
    format!("N:{}", hands.iter().map(one).collect::<Vec<_>>().join(" "))
}

pub fn _dd_card(strain_i: i32, hands: &[Vec<Card>; 4], seat: Seat, leader: Seat, trick_cards: &[Card], cache: &mut DdCache) -> R<Card> {
    let lead_suit = trick_cards.first().map(|c| c.suit);
    let in_suit: Vec<Card> = hands[seat as usize].iter().cloned().filter(|c| lead_suit.is_some_and(|l| c.suit == l)).collect();
    let legal: Vec<Card> = if !in_suit.is_empty() { in_suit } else { hands[seat as usize].clone() };
    if legal.len() == 1 {
        return Ok(legal[0]);
    }
    let trick52: Vec<u8> = trick_cards.iter().map(_c52).collect();
    let pbn = _pbn(hands);
    let key = (leader, trick52.clone(), pbn.clone());
    let best = match cache.get(&key) {
        Some(b) => b.clone(),
        None => {
            let res = dds::solve(strain_i, leader as i32, &trick52, &[pbn.as_str()], 1);
            let b: Vec<u8> = res.into_iter().map(|(c, _)| c).collect();
            cache.insert(key, b.clone());
            b
        }
    };
    for c52 in best {
        if let Some(c) = legal.iter().find(|c| _c52(c) == c52) {
            return Ok(*c);
        }
    }
    legal.first().copied().ok_or_else(|| "IndexError: list index out of range".to_string())
}

fn hands_cards(rb: &BoardState) -> [Vec<Card>; 4] {
    let mut o: [Vec<Card>; 4] = Default::default();
    for s in ALL {
        o[s as usize] = rb.hands[s as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
    }
    o
}

pub fn _rollout(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, trump: Option<Suit>, world_hands: &[Vec<Card>; 4], candidate: Card, strain_i: i32, cache: &mut DdCache) -> R<i64> {
    let decl_ns = seat_is_ns(declarer);
    let opp = [declarer, seat_partner(declarer)];
    let mut hands: [Option<Hand>; 4] = Default::default();
    for s in ALL {
        hands[s as usize] = Some(Hand { cards: world_hands[s as usize].clone() });
    }
    let mut rb = BoardState {
        board_number: 1,
        dealer: declarer,
        vulnerability: board.vulnerability,
        hands,
        auction: board.auction.clone(),
        contract: board.contract,
        tricks: board.tricks.iter().map(|t| Trick { cards: t.cards.clone(), leader: t.leader, winner: t.winner }).collect(),
        current_trick: None,
        declarer_tricks: 0,
        defense_tricks: 0,
    };
    let mut dt: i64 = rb.tricks.iter().filter(|t| t.winner.is_some_and(|w| w != 0 && seat_is_ns(w) == decl_ns)).count() as i64;
    let mut leader = if !cur.is_empty() { sadd(seat, -(cur.len() as i64)) } else { seat };
    let mut trick: Vec<Card> = cur.to_vec();
    trick.push(candidate);
    rb.hands[seat as usize].as_mut().unwrap().cards.retain(|c| !(c.suit == candidate.suit && c.rank == candidate.rank));
    let mut curs = seat_next(seat);
    loop {
        rb.current_trick = Some(Trick { cards: trick.clone(), leader, winner: None });
        while trick.len() < 4 {
            let card = if opp.contains(&curs) {
                let hd = hands_cards(&rb);
                _dd_card(strain_i, &hd, curs, leader, &trick, cache)?
            } else {
                nopeek_decide(&rb, curs, &trick.clone())?
            };
            rb.hands[curs as usize].as_mut().unwrap().cards.retain(|c| !(c.suit == card.suit && c.rank == card.rank));
            trick.push(card);
            curs = seat_next(curs);
        }
        let w = _winner(&trick, leader, trump);
        rb.tricks.push(Trick { cards: trick.clone(), leader, winner: Some(w) });
        rb.current_trick = None;
        dt += (seat_is_ns(w) == decl_ns) as i64;
        if !ALL.iter().any(|&s| !rb.hands[s as usize].as_ref().unwrap().cards.is_empty()) {
            break;
        }
        leader = w;
        curs = w;
        trick = Vec::new();
    }
    Ok(dt)
}

pub fn placeholder_contract(trump: Option<Suit>, declarer: Seat) -> Contract {
    Contract { level: 1, suit: match trump { Some(t) if t != 0 || crate::fixes::on("ROLLOUT_SPADE_TRUMP") => t, _ => NOTRUMP }, doubled: false, redoubled: false, declarer }
}

pub fn rollout_from(hands52: &[Vec<u8>; 4], leader: Seat, declarer: Seat, trump: Option<Suit>, vul: Option<Vulnerability>, cache: &mut DdCache) -> R<i64> {
    let decl_ns = seat_is_ns(declarer);
    let opp = [declarer, seat_partner(declarer)];
    let mut hands: [Option<Hand>; 4] = Default::default();
    let mut in_hand = [false; 52];
    for s in ALL {
        let mut v: Vec<u8> = hands52[s as usize].clone();
        v.sort();
        for &x in &v {
            in_hand[x as usize] = true;
        }
        hands[s as usize] = Some(Hand { cards: v.iter().map(|&x| Card::from_code52(x)).collect() });
    }
    let played: Vec<Card> = (0..52u8).filter(|&x| !in_hand[x as usize]).map(Card::from_code52).collect();
    let mut placeholder: Vec<Trick> = Vec::new();
    let mut i = 0usize;
    while i + 3 < played.len() {
        let cs = played[i..i + 4].to_vec();
        let w = _winner(&cs, NORTH, trump);
        placeholder.push(Trick { cards: cs, leader: NORTH, winner: Some(w) });
        i += 4;
    }
    let mut rb = BoardState {
        board_number: 1,
        dealer: declarer,
        vulnerability: vul,
        hands,
        auction: vec![],
        contract: Some(placeholder_contract(trump, declarer)),
        tricks: placeholder,
        current_trick: None,
        declarer_tricks: 0,
        defense_tricks: 0,
    };
    let strain_i = _strain_i(trump);
    let mut dt = 0i64;
    let (mut curs, mut trick) = (leader, Vec::<Card>::new());
    let mut leader = leader;
    while ALL.iter().any(|&s| !rb.hands[s as usize].as_ref().unwrap().cards.is_empty()) {
        rb.current_trick = Some(Trick { cards: trick.clone(), leader, winner: None });
        while trick.len() < 4 {
            let card = if opp.contains(&curs) {
                let hd = hands_cards(&rb);
                _dd_card(strain_i, &hd, curs, leader, &trick, cache)?
            } else {
                nopeek_decide(&rb, curs, &trick.clone())?
            };
            rb.hands[curs as usize].as_mut().unwrap().cards.retain(|c| !(c.suit == card.suit && c.rank == card.rank));
            trick.push(card);
            curs = seat_next(curs);
        }
        let w = _winner(&trick, leader, trump);
        rb.tricks.push(Trick { cards: trick.clone(), leader, winner: Some(w) });
        rb.current_trick = None;
        dt += (seat_is_ns(w) == decl_ns) as i64;
        leader = w;
        curs = w;
        trick = Vec::new();
    }
    Ok(dt)
}

pub fn best_defense(board: &BoardState, seat: Seat, cur: &[Card], declarer: Seat, trump: Option<Suit>, legal: &[Card], samples: i64, time_budget: f64) -> R<Option<Card>> {
    let dummy = seat_partner(declarer);
    let (smp, hidden) = _sample_defenders(board, seat, cur, declarer, samples, Some(&[seat, dummy]))?;
    if smp.is_empty() {
        return Ok(None);
    }
    let strain_i = _strain_i(trump);
    let mut cache: DdCache = HashMap::new();
    let deadline = bid_sim::now() + time_budget;
    let mut worlds: Vec<[Vec<Card>; 4]> = Vec::new();
    for a in &smp {
        let mut w: [Vec<Card>; 4] = Default::default();
        for s in ALL {
            w[s as usize] = if hidden.contains(&s) {
                a[s as usize].iter().map(|&x| Card::from_code52(x)).collect()
            } else {
                board.hands[s as usize].as_ref().ok_or_else(|| format!("KeyError: {}", s))?.cards.clone()
            };
        }
        worlds.push(w);
    }
    let (mut best_c, mut best_v): (Option<Card>, Option<f64>) = (None, None);
    for &cand in legal {
        if best_c.is_some() && bid_sim::now() > deadline {
            break;
        }
        let mut total = 0i64;
        for w in &worlds {
            total += _rollout(board, seat, cur, declarer, trump, w, cand, strain_i, &mut cache)?;
        }
        let avg = total as f64 / worlds.len() as f64;
        if best_v.is_none() || avg < best_v.unwrap() {
            best_v = Some(avg);
            best_c = Some(cand);
        }
    }
    Ok(best_c)
}
