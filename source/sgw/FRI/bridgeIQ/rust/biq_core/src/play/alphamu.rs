// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::type_complexity)]

use super::declarer_search::{sadd, ALL};
use super::defender_search::{self, DdCache};
use crate::bidder::bid_sim;
use crate::dds;
use crate::models::*;
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

pub type Hands = [u64; 4];
pub type Vals = Vec<(usize, i64)>;

#[derive(Debug)]
pub enum Stop {
    Budget,
    Err(String),
}
type S<T> = Result<T, Stop>;

#[derive(Clone, Debug)]
pub struct Settings {
    pub collapse: bool,
    pub order: bool,
    pub signal_same_class: bool,
    pub hang_factor: f64,
}
fn env_s(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}
pub static SETTINGS: LazyLock<RwLock<Settings>> = LazyLock::new(|| {
    RwLock::new(Settings {
        collapse: env_s("BIQ_AMU_COLLAPSE", "1") == "1",
        order: env_s("BIQ_AMU_ORDER", "1") == "1",
        signal_same_class: env_s("BIQ_SIGNAL_SAME_CLASS", "1") == "1",
        hang_factor: env_s("BIQ_AMU_HANG_FACTOR", "3").trim().parse().unwrap_or(3.0),
    })
});
pub fn settings() -> Settings {
    SETTINGS.read().unwrap().clone()
}

const RANKS: &[u8; 13] = b"AKQJT98765432";

pub fn _suit(c: u8) -> u8 {
    c / 13
}
pub fn _rank(c: u8) -> u8 {
    c % 13
}
pub fn _strain_i(trump: Option<Suit>) -> i32 {
    match trump {
        None => 5,
        Some(t) => t as i32 + 1,
    }
}
fn bits(h: u64) -> Vec<u8> {
    (0..52u8).filter(|&c| h >> c & 1 == 1).collect()
}
pub fn _legal(hand: u64, lead_suit: Option<u8>) -> Vec<u8> {
    let all = bits(hand);
    if let Some(l) = lead_suit {
        let follow: Vec<u8> = all.iter().cloned().filter(|&c| _suit(c) == l).collect();
        if !follow.is_empty() {
            return follow;
        }
    }
    all
}
fn runs_of(cards: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let mut by: Vec<(u8, Vec<u8>)> = Vec::new();
    for &c in cards {
        match by.iter_mut().find(|(s, _)| *s == c / 13) {
            Some(e) => e.1.push(c % 13),
            None => by.push((c / 13, vec![c % 13])),
        }
    }
    let mut out = Vec::new();
    for (su, mut ranks) in by {
        ranks.sort();
        let mut i = 0;
        while i < ranks.len() {
            let mut j = i;
            while j + 1 < ranks.len() && ranks[j + 1] == ranks[j] + 1 {
                j += 1;
            }
            out.push((su * 13 + ranks[j], ranks[i..=j].iter().map(|&r| su * 13 + r).collect()));
            i = j + 1;
        }
    }
    out
}
pub fn _runs(cards: &[u8]) -> Vec<(u8, Vec<u8>)> {
    runs_of(cards)
}
pub fn _collapse(cards: &[u8]) -> Vec<u8> {
    runs_of(cards).into_iter().map(|(r, _)| r).collect()
}
pub fn _trick_winner(cards: &[(Seat, u8)], trump: Option<u8>) -> Seat {
    let (mut best_seat, mut best_c) = cards[0];
    for &(seat, c) in &cards[1..] {
        let cs = _suit(c);
        if trump.is_some_and(|t| cs == t) && _suit(best_c) != trump.unwrap() {
            best_seat = seat;
            best_c = c;
        } else if cs == _suit(best_c) && _rank(c) < _rank(best_c) {
            best_seat = seat;
            best_c = c;
        }
    }
    best_seat
}
pub fn _pbn(hands: &Hands) -> String {
    let one = |cs: u64| -> String {
        let mut by: [Vec<u8>; 4] = Default::default();
        for c in bits(cs) {
            by[_suit(c) as usize].push(_rank(c));
        }
        by.iter().map(|s| s.iter().map(|&r| RANKS[r as usize] as char).collect::<String>()).collect::<Vec<_>>().join(".")
    };
    format!("N:{}", hands.iter().map(|&h| one(h)).collect::<Vec<_>>().join(" "))
}
pub fn _beats52(a: u8, b: u8, _led: u8, trump: Option<u8>) -> bool {
    let (sa, sb) = (a / 13, b / 13);
    if sa == sb {
        return a < b;
    }
    trump.is_some_and(|t| sa == t)
}

struct Tw {
    w: usize,
    hands: Hands,
    trick: Vec<(Seat, u8)>,
}

pub struct AlphaMu {
    pub trump_suit: Option<Suit>,
    pub trump: Option<u8>,
    pub strain: i32,
    pub declarer: Seat,
    pub dummy: Seat,
    pub max_seats: Vec<Seat>,
    pub biq_ns: bool,
    pub roll_leaf: bool,
    pub vul: Option<Vulnerability>,
    roll_cache: DdCache,
    pub signal_margin: f64,
    pub second_low_margin: f64,
    pub depth: i64,
    pub time_budget: f64,
    deadline: Option<f64>,
    leaf_cache: HashMap<(Seat, Hands), i64>,
    pub solve_budget: i64,
    pub solves: i64,
    solve_cap: i64,
    pub solves_used: Vec<i64>,
    pub hang_guard_fired: bool,
    hang_factor: f64,
}

fn mean(vals: &Vals) -> f64 {
    vals.iter().map(|v| v.1).sum::<i64>() as f64 / vals.len() as f64
}
fn rm(h: &mut u64, c: u8) {
    *h &= !(1u64 << c);
}

impl AlphaMu {
    pub fn new(trump: Option<Suit>, declarer: Seat, depth: i64, time_budget: f64, biq_seats: Option<&[Seat]>, defense_rollout_leaf: bool, vul: Option<Vulnerability>, signal_margin: f64, second_low_margin: f64, solve_budget: i64) -> AlphaMu {
        let dummy = seat_partner(declarer);
        let mut max_seats: Vec<Seat> = match biq_seats {
            Some(b) => b.to_vec(),
            None => vec![declarer, dummy],
        };
        max_seats.sort();
        max_seats.dedup();
        let biq_ns = seat_is_ns(max_seats[0]);
        let roll_leaf = defense_rollout_leaf && biq_ns != seat_is_ns(declarer);
        AlphaMu {
            trump_suit: trump,
            trump: trump,
            strain: _strain_i(trump),
            declarer,
            dummy,
            max_seats,
            biq_ns,
            roll_leaf,
            vul,
            roll_cache: HashMap::new(),
            signal_margin,
            second_low_margin,
            depth,
            time_budget,
            deadline: None,
            leaf_cache: HashMap::new(),
            solve_budget,
            solves: 0,
            solve_cap: 0,
            solves_used: vec![],
            hang_guard_fired: false,
            hang_factor: settings().hang_factor,
        }
    }

    pub fn effort(&self) -> Vec<i64> {
        let mut v = self.solves_used.clone();
        if self.solves != 0 {
            v.push(self.solves);
        }
        v
    }

    pub fn _start_phase(&mut self, fraction: f64) {
        if self.solves != 0 {
            self.solves_used.push(self.solves);
        }
        self.solves = 0;
        if self.solve_budget > 0 {
            self.solve_cap = 1.max((self.solve_budget as f64 * fraction) as i64);
            self.deadline = Some(bid_sim::now() + self.time_budget * fraction * self.hang_factor);
        } else {
            self.solve_cap = 0;
            self.deadline = Some(bid_sim::now() + self.time_budget * fraction);
        }
    }

    pub fn _tick(&mut self) -> S<()> {
        self.solves += 1;
        if self.solve_cap != 0 && self.solves > self.solve_cap {
            return Err(Stop::Budget);
        }
        if let Some(d) = self.deadline {
            if bid_sim::now() > d {
                if self.solve_budget > 0 && !self.hang_guard_fired {
                    self.hang_guard_fired = true;
                    eprintln!("[amu] hang guard: {} solves in {:.0}+ s", self.solves, self.time_budget * self.hang_factor);
                }
                return Err(Stop::Budget);
            }
        }
        Ok(())
    }

    pub fn _is_max(&self, seat: Seat) -> bool {
        self.max_seats.contains(&seat)
    }

    pub fn _decl_future(&mut self, hands: &Hands, leader: Seat) -> S<i64> {
        let key = (leader, *hands);
        if let Some(&c) = self.leaf_cache.get(&key) {
            return Ok(c);
        }
        self._tick()?;
        let per_hand = hands[leader as usize].count_ones() as i64;
        if per_hand == 0 {
            self.leaf_cache.insert(key, 0);
            return Ok(0);
        }
        if self.roll_leaf {
            let h52: [Vec<u8>; 4] = [bits(hands[0]), bits(hands[1]), bits(hands[2]), bits(hands[3])];
            let decl_tr = defender_search::rollout_from(&h52, leader, self.declarer, self.trump_suit, self.vul, &mut self.roll_cache).map_err(Stop::Err)?;
            let decl = per_hand - decl_tr;
            self.leaf_cache.insert(key, decl);
            return Ok(decl);
        }
        let res = dds::solve(self.strain, leader as i32, &[], &[_pbn(hands).as_str()], 1);
        let toplay = res.iter().map(|(_, t)| t[0] as i64).max().unwrap_or(0);
        let decl = if seat_is_ns(leader) == self.biq_ns { toplay } else { per_hand - toplay };
        self.leaf_cache.insert(key, decl);
        Ok(decl)
    }

    pub fn _defender_card(&mut self, hands: &Hands, seat: Seat, leader: Seat, trick52: &[u8]) -> S<u8> {
        let legal = _legal(hands[seat as usize], trick52.first().map(|&c| _suit(c)));
        if legal.len() == 1 {
            return Ok(legal[0]);
        }
        self._tick()?;
        let res = dds::solve(self.strain, leader as i32, trick52, &[_pbn(hands).as_str()], 1);
        for (c52, _) in res {
            if legal.contains(&c52) {
                return Ok(c52);
            }
        }
        Ok(legal[0])
    }

    pub fn _play_trick(&mut self, group: &[(usize, Hands)], leader: Seat, decl_tricks: i64, depth: i64, max_choice: &[u8]) -> S<Vals> {
        let st = settings();
        let mut tws: Vec<Tw> = group.iter().map(|&(w, h)| Tw { w, hands: h, trick: vec![] }).collect();
        let mut fi = 0usize;
        let mut seat = leader;
        for _step in 0..4 {
            if self._is_max(seat) {
                let lead_suit = tws[0].trick.first().map(|x| _suit(x.1));
                let hand0 = tws[0].hands[seat as usize];
                let cands = _legal(hand0, lead_suit);
                let cards_to_try: Vec<u8> = if !max_choice.is_empty() && fi < max_choice.len() {
                    fi += 1;
                    vec![max_choice[fi - 1]]
                } else if cands.len() == 1 {
                    vec![cands[0]]
                } else if st.collapse {
                    _collapse(&cands)
                } else {
                    cands.clone()
                };
                if cards_to_try.len() == 1 {
                    let c = cards_to_try[0];
                    for t in tws.iter_mut() {
                        t.trick.push((seat, c));
                        rm(&mut t.hands[seat as usize], c);
                    }
                } else {
                    let mut best: Option<(f64, Vals)> = None;
                    for &c in &cards_to_try {
                        let sub: Vec<Tw> = tws
                            .iter()
                            .map(|t| {
                                let mut hh = t.hands;
                                rm(&mut hh[seat as usize], c);
                                let mut tr = t.trick.clone();
                                tr.push((seat, c));
                                Tw { w: t.w, hands: hh, trick: tr }
                            })
                            .collect();
                        let vals = self._continue_trick(sub, seat_next(seat), leader, decl_tricks, depth)?;
                        let m = mean(&vals);
                        if best.is_none() || m > best.as_ref().unwrap().0 {
                            best = Some((m, vals));
                        }
                    }
                    return best.map(|b| b.1).ok_or_else(|| Stop::Err("UnboundLocalError: best_vals".into()));
                }
                seat = seat_next(seat);
            } else {
                for k in 0..tws.len() {
                    let tr: Vec<u8> = tws[k].trick.iter().map(|x| x.1).collect();
                    let hands = tws[k].hands;
                    let c = self._defender_card(&hands, seat, leader, &tr)?;
                    tws[k].trick.push((seat, c));
                    rm(&mut tws[k].hands[seat as usize], c);
                }
                seat = seat_next(seat);
            }
        }
        self._resolve_and_recurse(tws, decl_tricks, depth)
    }

    fn _continue_trick(&mut self, mut tws: Vec<Tw>, mut seat: Seat, leader: Seat, decl_tricks: i64, depth: i64) -> S<Vals> {
        let st = settings();
        while tws[0].trick.len() < 4 {
            if self._is_max(seat) {
                let lead_suit = tws[0].trick.first().map(|x| _suit(x.1));
                let hand0 = tws[0].hands[seat as usize];
                let cands = _legal(hand0, lead_suit);
                if cands.len() == 1 {
                    let c = cands[0];
                    for t in tws.iter_mut() {
                        t.trick.push((seat, c));
                        rm(&mut t.hands[seat as usize], c);
                    }
                } else {
                    let mut best: Option<(f64, Vals)> = None;
                    let tries = if st.collapse { _collapse(&cands) } else { cands.clone() };
                    for c in tries {
                        let sub: Vec<Tw> = tws
                            .iter()
                            .map(|t| {
                                let mut hh = t.hands;
                                rm(&mut hh[seat as usize], c);
                                let mut tr = t.trick.clone();
                                tr.push((seat, c));
                                Tw { w: t.w, hands: hh, trick: tr }
                            })
                            .collect();
                        let vals = self._continue_trick(sub, seat_next(seat), leader, decl_tricks, depth)?;
                        let m = mean(&vals);
                        if best.is_none() || m > best.as_ref().unwrap().0 {
                            best = Some((m, vals));
                        }
                    }
                    return best.map(|b| b.1).ok_or_else(|| Stop::Err("best_vals is None".into()));
                }
                seat = seat_next(seat);
            } else {
                for k in 0..tws.len() {
                    let tr: Vec<u8> = tws[k].trick.iter().map(|x| x.1).collect();
                    let hands = tws[k].hands;
                    let c = self._defender_card(&hands, seat, leader, &tr)?;
                    tws[k].trick.push((seat, c));
                    rm(&mut tws[k].hands[seat as usize], c);
                }
                seat = seat_next(seat);
            }
        }
        self._resolve_and_recurse(tws, decl_tricks, depth)
    }

    fn _resolve_and_recurse(&mut self, tws: Vec<Tw>, decl_tricks: i64, depth: i64) -> S<Vals> {
        let mut splits: Vec<(Vec<u8>, Vec<usize>)> = Vec::new();
        for (i, t) in tws.iter().enumerate() {
            let obs: Vec<u8> = t.trick.iter().filter(|(s, _)| !self._is_max(*s)).map(|x| x.1).collect();
            match splits.iter_mut().find(|(o, _)| *o == obs) {
                Some(e) => e.1.push(i),
                None => splits.push((obs, vec![i])),
            }
        }
        let mut out: Vals = Vec::new();
        for (_obs, sub) in splits {
            let w0 = &tws[sub[0]];
            let winner = _trick_winner(&w0.trick, self.trump);
            let dt = decl_tricks + (seat_is_ns(winner) == self.biq_ns) as i64;
            if depth - 1 <= 0 || w0.hands[winner as usize] == 0 {
                for &i in &sub {
                    let f = self._decl_future(&tws[i].hands, winner)?;
                    out.push((tws[i].w, dt + f));
                }
            } else {
                let g: Vec<(usize, Hands)> = sub.iter().map(|&i| (tws[i].w, tws[i].hands)).collect();
                let res = self._play_trick(&g, winner, dt, depth - 1, &[])?;
                out.extend(res);
            }
        }
        Ok(out)
    }

    fn partial(&self, group: &[(usize, Hands)], seat: Seat, leader: Seat, trick52: &[u8], c: u8) -> Vec<Tw> {
        group
            .iter()
            .map(|&(i, w)| {
                let mut hh = w;
                rm(&mut hh[seat as usize], c);
                let mut tr: Vec<(Seat, u8)> = trick52.iter().enumerate().map(|(k, &cc)| (sadd(leader, k as i64), cc)).collect();
                tr.push((seat, c));
                Tw { w: i, hands: hh, trick: tr }
            })
            .collect()
    }

    pub fn choose(&mut self, seat: Seat, cur: &[Card], worlds: &[Hands], mut tiebreak: Option<&mut dyn FnMut(&[u8]) -> Option<u8>>) -> Result<Option<u8>, String> {
        if !self._is_max(seat) || worlds.is_empty() {
            return Ok(None);
        }
        let st = settings();
        let lead_suit = cur.first().map(|c| c.suit);
        let my = worlds[0][seat as usize];
        let mut cands = _legal(my, lead_suit);
        if cands.len() <= 1 {
            return Ok(cands.first().cloned());
        }
        let runs: Vec<(u8, Vec<u8>)> = if st.collapse { _runs(&cands) } else { cands.iter().map(|&c| (c, vec![c])).collect() };
        if st.collapse {
            cands = runs.iter().map(|r| r.0).collect();
        }
        let run_of = |c: u8| -> Vec<u8> { runs.iter().find(|r| r.0 == c).map(|r| r.1.clone()).unwrap_or_else(|| vec![c]) };
        let mut leader = seat;
        let mut trick52: Vec<u8> = vec![];
        if !cur.is_empty() {
            leader = sadd(seat, -(cur.len() as i64));
            trick52 = cur.iter().map(|c| c.code52()).collect();
        }
        let group: Vec<(usize, Hands)> = worlds.iter().enumerate().map(|(i, w)| (i, *w)).collect();
        let mut scored: Vec<(u8, f64)> = Vec::new();
        let (mut best_c, mut best_val): (Option<u8>, Option<f64>) = (None, None);
        let ee = |e: Stop| match e {
            Stop::Err(s) => s,
            Stop::Budget => "budget".to_string(),
        };
        if st.order && self.depth > 1 && cands.len() > 2 {
            self._start_phase(1.0 / 3.0);
            let mut quick: HashMap<u8, f64> = HashMap::new();
            let mut stopped = false;
            for &c in &cands {
                let partial = self.partial(&group, seat, leader, &trick52, c);
                match self._continue_trick(partial, seat_next(seat), leader, 0, 1) {
                    Ok(v) => {
                        quick.insert(c, mean(&v));
                    }
                    Err(Stop::Budget) => {
                        stopped = true;
                        break;
                    }
                    Err(e) => return Err(ee(e)),
                }
            }
            let _ = stopped;
            let key = |c: &u8| -> f64 { -quick.get(c).cloned().unwrap_or(-1.0) };
            let mut sorted = cands.clone();
            sorted.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
            cands = sorted;
        }
        self._start_phase(1.0);
        for &c in &cands {
            let partial = self.partial(&group, seat, leader, &trick52, c);
            let vals = match self._continue_trick(partial, seat_next(seat), leader, 0, self.depth) {
                Ok(v) => v,
                Err(Stop::Budget) => {
                    if std::env::var("BIQ_AMU_DEBUG").is_ok_and(|v| !v.is_empty()) {
                        eprintln!("[amu] budget hit after {}/{} cards", scored.len(), cands.len());
                    }
                    break;
                }
                Err(e) => return Err(ee(e)),
            };
            let m = mean(&vals);
            scored.push((c, m));
            if best_val.is_none() || m > best_val.unwrap() {
                best_val = Some(m);
                best_c = Some(c);
            }
        }
        let (best_c, best_val) = match best_c {
            None => return Ok(None),
            Some(c) => (c, best_val.unwrap()),
        };
        let my_has = |c: i64| -> bool { (0..52).contains(&c) && my >> c & 1 == 1 };
        if self.second_low_margin > 0.0
            && trick52.len() == 1
            && trick52[0] % 13 >= 4
            && best_c / 13 == trick52[0] / 13
            && best_c % 13 <= 1
            && !my_has(best_c as i64 + 1)
            && !(best_c % 13 == 1 && my_has(best_c as i64 - 1))
        {
            let lows: Vec<(u8, f64)> = scored.iter().cloned().filter(|&(c, m)| c / 13 == best_c / 13 && c % 13 >= 5 && m >= best_val - self.second_low_margin).collect();
            if !lows.is_empty() {
                let top = lows.iter().map(|x| x.1).fold(lows[0].1, |a, b| if b > a { b } else { a });
                let sm = if self.signal_margin != 0.0 { self.signal_margin } else { 1e-9 };
                let mut ducks: Vec<u8> = Vec::new();
                for &(c, m) in &lows {
                    if m >= top - sm {
                        ducks.extend(run_of(c));
                    }
                }
                let pick = match tiebreak.as_mut() {
                    Some(f) if ducks.len() > 1 => f(&ducks),
                    _ => None,
                };
                if pick.is_some() {
                    return Ok(pick);
                }
                let mut bd = ducks[0];
                for &d in &ducks[1..] {
                    if d % 13 > bd % 13 {
                        bd = d;
                    }
                }
                return Ok(Some(bd));
            }
        }
        if let Some(f) = tiebreak.as_mut() {
            let margin = if self.signal_margin > 0.0 { self.signal_margin } else { 1e-9 };
            let tied: Vec<u8> = if st.signal_same_class {
                let led52: u8 = trick52.first().map(|c| c / 13).unwrap_or(0);
                let wins = |x: u8| -> Option<bool> {
                    if trick52.is_empty() {
                        return None;
                    }
                    let mut w = trick52[0];
                    for &y in &trick52[1..] {
                        if _beats52(y, w, led52, self.trump) {
                            w = y;
                        }
                    }
                    Some(_beats52(x, w, led52, self.trump))
                };
                let cls = |x: u8| -> (Option<bool>, bool, Option<u8>) { (wins(x), x % 13 <= 4, if trick52.is_empty() { Some(x / 13) } else { None }) };
                let bc = cls(best_c);
                let mut t = Vec::new();
                for &(c, m) in &scored {
                    for x in run_of(c) {
                        if m >= best_val - 1e-9 || (m >= best_val - margin && cls(x) == bc) {
                            t.push(x);
                        }
                    }
                }
                t
            } else {
                let mut t = Vec::new();
                for &(c, m) in &scored {
                    if m >= best_val - margin {
                        t.extend(run_of(c));
                    }
                }
                t
            };
            if tied.len() > 1 {
                if let Some(p) = f(&tied) {
                    return Ok(Some(p));
                }
            }
        }
        Ok(Some(best_c))
    }
}

pub fn all_seats() -> [Seat; 4] {
    ALL
}
