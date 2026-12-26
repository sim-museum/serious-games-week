// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, Card};
use crate::game::Game;
use crate::piq_tables::*;
use crate::rng::PyRandom;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Basic,
    Improved,
}

pub fn kind_of(id: &str) -> Option<Kind> {
    match id {
        "piq_basic_equity" => Some(Kind::Basic),
        "piq_improved_equity" | "piq_external_engine" => Some(Kind::Improved),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct PiqBot {
    pub kind: Kind,
    pub seat: usize,
    rng: PyRandom,
    pub was_preflop_raiser: bool,
    pub last_aggressor: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Fold,
    Check,
    Call,
    Bet(i64),
    Raise(i64),
    AllIn(i64),
}

struct St {
    stacks: Vec<i64>,
    bets: Vec<i64>,
    active: Vec<bool>,
    hole: Vec<Card>,
    board: Vec<Card>,
    pot: i64,
    current_bet: i64,
    bb: i64,
    street: usize,
}

impl St {
    fn of(g: &Game, seat: usize) -> St {
        let board = g.board.clone();
        let street = match board.len() {
            0 => 0,
            3 => 1,
            4 => 2,
            _ => 3,
        };
        St {
            stacks: g.players.iter().map(|p| p.stack).collect(),
            bets: g.players.iter().map(|p| p.bet_in_round).collect(),
            active: g.players.iter().map(|p| p.active).collect(),
            hole: g.players[seat].hand.clone(),
            board,
            pot: g.pot,
            current_bet: g.current_bet,
            bb: g.bb_amount(),
            street,
        }
    }
    fn to_call(&self, seat: usize) -> i64 {
        (self.current_bet - self.bets[seat]).max(0)
    }
    fn pot_odds(&self, seat: usize) -> f64 {
        let tc = self.to_call(seat);
        if tc == 0 {
            return 0.0;
        }
        tc as f64 / (self.pot + tc) as f64
    }
    fn players_in_pot(&self) -> usize {
        self.active.iter().filter(|a| **a).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pos {
    Btn,
    Sb,
    Bb,
    Utg,
    Utg1,
    Mp,
    Mp1,
    Co,
}

impl Pos {
    fn from_seat(seat: usize, n: usize) -> Pos {
        let rel = seat % n;
        const P: [Pos; 8] = [Pos::Btn, Pos::Sb, Pos::Bb, Pos::Utg, Pos::Utg1, Pos::Mp, Pos::Mp1, Pos::Co];
        P[rel.min(7)]
    }
    fn value(self) -> i32 {
        self as i32
    }
    fn is_late(self) -> bool {
        self.value() <= 2 || self.value() >= 7
    }
    fn key(self) -> &'static str {
        match self {
            Pos::Btn => "BTN",
            Pos::Sb => "SB",
            Pos::Bb => "BB",
            Pos::Utg => "UTG",
            Pos::Utg1 => "UTG1",
            Pos::Mp => "MP",
            Pos::Mp1 => "MP1",
            Pos::Co => "CO",
        }
    }
}

fn int(x: f64) -> i64 {
    x as i64
}

const RANK_ORDER: &str = "23456789TJQKA";

fn canonical(h: &[Card]) -> String {
    if h.len() != 2 {
        return String::new();
    }
    let (s1, s2) = (h[0].to_string(), h[1].to_string());
    let (mut r1, mut su1) = (s1.chars().next().unwrap(), s1.chars().nth(1).unwrap());
    let (mut r2, mut su2) = (s2.chars().next().unwrap(), s2.chars().nth(1).unwrap());
    if RANK_ORDER.find(r1) < RANK_ORDER.find(r2) {
        std::mem::swap(&mut r1, &mut r2);
        std::mem::swap(&mut su1, &mut su2);
    }
    if r1 == r2 {
        return format!("{r1}{r2}");
    }
    format!("{r1}{r2}{}", if su1 == su2 { 's' } else { 'o' })
}

fn preflop_equity(h: &[Card]) -> f64 {
    if h.len() != 2 {
        return 0.35;
    }
    let k = canonical(h);
    PREFLOP_EQUITY.iter().find(|(n, _)| *n == k).map(|(_, e)| *e).unwrap_or(DEFAULT_PREFLOP_EQUITY)
}

fn mc_equity(hole: &[Card], board: &[Card], n_opp: usize, sims: usize, rng: &mut PyRandom) -> f64 {
    let mut deck: Vec<Card> = (0..52u8).map(Card).filter(|c| !hole.contains(c) && !board.contains(c)).collect();
    let (mut wins, mut ties, mut total) = (0i64, 0i64, 0i64);
    for _ in 0..sims {
        rng.shuffle(&mut deck);
        let mut idx = 0;
        let mut opps: Vec<[Card; 2]> = vec![];
        for _ in 0..n_opp {
            opps.push([deck[idx], deck[idx + 1]]);
            idx += 2;
        }
        let mut sim_board: Vec<Card> = board.to_vec();
        while sim_board.len() < 5 {
            sim_board.push(deck[idx]);
            idx += 1;
        }
        let mut hero_cards = hole.to_vec();
        hero_cards.extend(sim_board.iter().copied());
        let hero = evaluate(&hero_cards);
        let (mut hero_wins, mut hero_ties) = (true, true);
        for o in &opps {
            let mut oc = o.to_vec();
            oc.extend(sim_board.iter().copied());
            let s = evaluate(&oc);
            if s > hero {
                hero_wins = false;
                hero_ties = false;
                break;
            } else if s == hero {
                hero_wins = false;
            } else {
                hero_ties = false;
            }
        }
        if hero_wins {
            wins += 1;
        } else if hero_ties {
            ties += 1;
        }
        total += 1;
    }
    if total > 0 { (wins as f64 + ties as f64 * 0.5) / total as f64 } else { 0.0 }
}

fn quick_equity(hole: &[Card], board: &[Card], n_opp: i64, rng: &mut PyRandom) -> f64 {
    let n = n_opp.max(1);
    if board.is_empty() {
        let mut e = preflop_equity(hole);
        if n > 1 {
            e *= 1.0 / (1.0 + 0.08 * (n - 1) as f64);
        }
        e
    } else {
        let sims = if board.len() < 5 { 300 } else { 200 };
        mc_equity(hole, board, n as usize, sims, rng)
    }
}

fn flush_outs(hole: &[Card], board: &[Card]) -> i64 {
    let mut counts = [0usize; 4];
    for c in hole.iter().chain(board) {
        counts[c.suit() as usize] += 1;
    }
    if counts.iter().any(|&n| n == 4) { 9 } else { 0 }
}

fn straight_outs(hole: &[Card], board: &[Card]) -> i64 {
    let ranks: std::collections::BTreeSet<i64> = hole.iter().chain(board).map(|c| c.rank() as i64 + 2).collect();
    for high in 5..14i64 {
        let needed: Vec<i64> = (high - 4..=high).collect();
        let present = needed.iter().filter(|r| ranks.contains(r)).count();
        if present == 4 {
            let missing: Vec<i64> = needed.iter().copied().filter(|r| !ranks.contains(r)).collect();
            if missing.len() == 1 {
                let m = missing[0];
                return if m == needed[0] || m == needed[4] { 8 } else { 4 };
            }
        }
    }
    for high in 5..15i64 {
        let present = (high - 4..=high).filter(|r| ranks.contains(r)).count();
        if present == 4 {
            return 4;
        }
    }
    0
}

fn overcards(hole: &[Card], board: &[Card]) -> i64 {
    if board.is_empty() {
        return 2;
    }
    let max_board = board.iter().map(|c| c.rank() as i64 + 2).max().unwrap();
    hole.iter().filter(|c| c.rank() as i64 + 2 > max_board).count() as i64
}

fn total_outs(hole: &[Card], board: &[Card]) -> i64 {
    let (f, s) = (flush_outs(hole, board), straight_outs(hole, board));
    let oc = overcards(hole, board) * 3;
    let mut total = if f > 0 && s > 0 { f + s - 2 } else { f + s };
    if total > 0 {
        total += oc / 2;
    }
    total
}

fn is_draw(hole: &[Card], board: &[Card]) -> bool {
    flush_outs(hole, board) >= 4 || straight_outs(hole, board) >= 4
}

fn is_wet(board: &[Card]) -> bool {
    if board.len() < 3 {
        return false;
    }
    let mut counts = [0usize; 4];
    for c in board {
        counts[c.suit() as usize] += 1;
    }
    if counts.iter().max().copied().unwrap_or(0) >= 2 {
        return true;
    }
    let mut ranks: Vec<i64> = board.iter().map(|c| c.rank() as i64 + 2).collect();
    ranks.sort();
    ranks.windows(2).any(|w| w[1] - w[0] <= 2)
}

fn outs_to_equity(outs: i64, street: usize) -> f64 {
    match street {
        1 => (outs as f64 * 0.04).min(0.50),
        2 => (outs as f64 * 0.02).min(0.50),
        _ => 0.0,
    }
}

impl PiqBot {
    pub fn new(kind: Kind, seat: usize, seed: u128) -> PiqBot {
        PiqBot { kind, seat, rng: PyRandom::new(seed), was_preflop_raiser: false, last_aggressor: false }
    }

    pub fn reset_hand(&mut self) {
        self.was_preflop_raiser = false;
        self.last_aggressor = false;
    }

    pub fn decide(&mut self, g: &Game, shared: &mut PyRandom) -> (char, i64) {
        let st = St::of(g, self.seat);
        let act = if st.hole.is_empty() {
            self.default_action(&st)
        } else {
            match self.kind {
                Kind::Basic => self.basic(&st, shared),
                Kind::Improved => self.improved(&st, shared),
            }
        };
        match act {
            Act::Fold => ('f', 0),
            Act::Check | Act::Call => ('c', 0),
            Act::Bet(a) | Act::Raise(a) | Act::AllIn(a) => ('r', a),
        }
    }

    fn choice(&mut self, p: f64) -> bool {
        self.rng.random() < p
    }

    fn can_check(&self, st: &St) -> bool {
        st.to_call(self.seat) == 0
    }

    fn make_check(&self) -> Act {
        Act::Check
    }
    fn make_fold(&self) -> Act {
        Act::Fold
    }
    fn make_call(&self, st: &St) -> Act {
        let _ = st.to_call(self.seat).min(st.stacks[self.seat]);
        Act::Call
    }
    fn make_bet(&self, amount: i64, st: &St) -> Act {
        let stack = st.stacks[self.seat];
        if amount >= stack {
            return Act::AllIn(stack);
        }
        Act::Bet(amount.max(st.bb))
    }
    fn make_raise(&self, raise_to: i64, st: &St) -> Act {
        let stack = st.stacks[self.seat];
        let cur = st.bets[self.seat];
        if raise_to >= stack + cur {
            return Act::AllIn(stack + cur);
        }
        let min_raise = st.current_bet + st.bb;
        Act::Raise(raise_to.max(min_raise))
    }
    fn default_action(&self, st: &St) -> Act {
        if self.can_check(st) { self.make_check() } else { self.make_fold() }
    }
    fn spr(&self, st: &St) -> f64 {
        if st.pot == 0 {
            return f64::INFINITY;
        }
        (st.stacks[self.seat] + st.bets[self.seat]) as f64 / st.pot as f64
    }

    fn basic(&mut self, st: &St, shared: &mut PyRandom) -> Act {
        let n_opp = st.players_in_pot() as i64 - 1;
        let equity = quick_equity(&st.hole, &st.board, n_opp.max(1), shared);
        if st.street == 0 { self.basic_pre(st, equity) } else { self.basic_post(st, equity) }
    }

    fn basic_pre(&mut self, st: &St, equity: f64) -> Act {
        let to_call = st.to_call(self.seat);
        let bb = st.bb;
        if equity >= 0.75 {
            if to_call == 0 || to_call == bb {
                return self.make_bet(bb * 3, st);
            }
            return self.make_raise(st.current_bet * 3, st);
        }
        if equity >= 0.60 {
            if to_call == 0 {
                return self.make_bet(int(bb as f64 * 2.5), st);
            } else if to_call <= bb * 3 {
                return self.make_call(st);
            } else {
                if equity >= 0.70 {
                    return self.make_call(st);
                }
                return self.make_fold();
            }
        }
        if equity >= 0.45 {
            if to_call == 0 {
                return if self.can_check(st) { self.make_check() } else { self.make_call(st) };
            } else if to_call <= bb * 2 {
                return self.make_call(st);
            } else {
                return self.make_fold();
            }
        }
        if to_call == 0 {
            return if self.can_check(st) { self.make_check() } else { self.make_fold() };
        }
        self.make_fold()
    }

    fn basic_post(&mut self, st: &St, equity: f64) -> Act {
        let to_call = st.to_call(self.seat);
        let pot_odds = st.pot_odds(self.seat);
        if to_call == 0 {
            return self.basic_bet(st, equity);
        }
        self.basic_vs_bet(st, equity, pot_odds)
    }

    fn basic_bet(&mut self, st: &St, equity: f64) -> Act {
        let pot = st.pot as f64;
        if equity >= 0.65 {
            return self.make_bet(int(pot * 0.70), st);
        }
        if equity >= 0.50 {
            if self.choice(0.5) {
                return self.make_bet(int(pot * 0.50), st);
            }
            return self.make_check();
        }
        if self.choice(0.10) {
            return self.make_bet(int(pot * 0.50), st);
        }
        self.make_check()
    }

    fn basic_vs_bet(&mut self, st: &St, equity: f64, pot_odds: f64) -> Act {
        if equity >= 0.75 {
            return self.make_raise(int(st.current_bet as f64 * 2.5), st);
        }
        if equity > pot_odds + 0.05 {
            if equity >= 0.60 && self.choice(0.25) {
                return self.make_raise(int(st.current_bet as f64 * 2.5), st);
            }
            return self.make_call(st);
        }
        if equity > pot_odds - 0.10 {
            let spr = self.spr(st);
            if spr > 2.0 && self.choice(0.4) {
                return self.make_call(st);
            }
        }
        self.make_fold()
    }

    fn improved(&mut self, st: &St, shared: &mut PyRandom) -> Act {
        if st.street == 0 { self.improved_pre(st) } else { self.improved_post(st, shared) }
    }

    fn improved_pre(&mut self, st: &St) -> Act {
        let pos = Pos::from_seat(self.seat, st.stacks.len());
        let hand = canonical(&st.hole);
        let to_call = st.to_call(self.seat);
        let is_unopened = st.current_bet == st.bb;
        let facing_raise = st.current_bet > st.bb;
        let facing_3bet = st.current_bet >= st.bb * 6;
        if is_unopened && to_call <= st.bb {
            return self.open_raise(st, &hand, pos);
        }
        if facing_raise && !facing_3bet {
            return self.vs_raise(st, &hand, pos);
        }
        if facing_3bet {
            return self.vs_3bet(st, &hand);
        }
        if to_call == 0 {
            return self.make_check();
        }
        self.make_fold()
    }

    fn open_raise(&mut self, st: &St, hand: &str, pos: Pos) -> Act {
        let range: &[&str] = OPEN_RANGES.iter().find(|(k, _)| *k == pos.key()).map(|(_, v)| *v).unwrap_or(&[]);
        if range.contains(&hand) {
            self.was_preflop_raiser = true;
            self.last_aggressor = true;
            let size = if pos.is_late() { int(st.bb as f64 * 2.5) } else { st.bb * 3 };
            return self.make_bet(size, st);
        }
        if PLAYABLE_HANDS.contains(&hand) && pos.is_late() && self.choice(0.3) {
            return self.make_call(st);
        }
        self.make_fold()
    }

    fn vs_raise(&mut self, st: &St, hand: &str, pos: Pos) -> Act {
        let to_call = st.to_call(self.seat);
        if THREE_BET_VALUE.contains(&hand) {
            if self.choice(0.85) {
                self.last_aggressor = true;
                return self.make_raise(st.current_bet * 3, st);
            }
            return self.make_call(st);
        }
        if THREE_BET_BLUFF.contains(&hand) && pos.is_late() && self.choice(0.30) {
            self.last_aggressor = true;
            return self.make_raise(st.current_bet * 3, st);
        }
        if CALL_3BET_RANGE.contains(&hand) {
            return self.make_call(st);
        }
        if PLAYABLE_HANDS.contains(&hand) && to_call <= st.bb * 3 {
            return self.make_call(st);
        }
        self.make_fold()
    }

    fn vs_3bet(&mut self, st: &St, hand: &str) -> Act {
        if PREMIUM_HANDS.contains(&hand) {
            if hand == "AA" || hand == "KK" {
                self.last_aggressor = true;
                return self.make_raise(int(st.current_bet as f64 * 2.5), st);
            }
            return self.make_call(st);
        }
        if CALL_3BET_RANGE.contains(&hand) {
            return self.make_call(st);
        }
        self.make_fold()
    }

    fn improved_post(&mut self, st: &St, shared: &mut PyRandom) -> Act {
        let equity = quick_equity(&st.hole, &st.board, st.players_in_pot() as i64 - 1, shared);
        let has_draw = is_draw(&st.hole, &st.board);
        let outs = total_outs(&st.hole, &st.board);
        let wet = is_wet(&st.board);
        let to_call = st.to_call(self.seat);
        let pot_odds = st.pot_odds(self.seat);
        if to_call == 0 {
            return self.checked_to(st, equity, has_draw, outs, wet);
        }
        self.vs_bet(st, equity, has_draw, outs, pot_odds)
    }

    fn checked_to(&mut self, st: &St, equity: f64, has_draw: bool, outs: i64, wet: bool) -> Act {
        let pot = st.pot as f64;
        if st.street == 1 && self.was_preflop_raiser {
            return self.cbet(st, equity, wet);
        }
        if equity >= 0.55 {
            if equity >= 0.85 && self.choice(0.15) {
                return self.make_check();
            }
            let size = self.bet_size(st, equity, wet);
            self.last_aggressor = true;
            return self.make_bet(size, st);
        }
        if has_draw && outs >= 8 && self.choice(0.6) {
            self.last_aggressor = true;
            return self.make_bet(int(pot * 0.50), st);
        }
        if equity < 0.30 && self.choice(0.6 * 0.3) {
            return self.make_bet(int(pot * 0.33), st);
        }
        self.make_check()
    }

    fn cbet(&mut self, st: &St, equity: f64, wet: bool) -> Act {
        let pot = st.pot as f64;
        let heads_up = st.players_in_pot() == 2;
        let thr = if heads_up { 0.45 } else { 0.55 };
        if equity >= thr || self.choice(0.60) {
            let size = if wet { int(pot * 0.50) } else { int(pot * 0.33) };
            self.last_aggressor = true;
            return self.make_bet(size, st);
        }
        self.make_check()
    }

    fn vs_bet(&mut self, st: &St, equity: f64, has_draw: bool, outs: i64, pot_odds: f64) -> Act {
        if equity >= 0.75 {
            self.last_aggressor = true;
            return self.make_raise(int(st.current_bet as f64 * 2.5), st);
        }
        if equity >= 0.70 && self.choice(0.08) {
            self.last_aggressor = true;
            return self.make_raise(st.current_bet * 3, st);
        }
        if equity > pot_odds {
            if equity >= 0.55 && self.choice(0.25) {
                self.last_aggressor = true;
                return self.make_raise(int(st.current_bet as f64 * 2.5), st);
            }
            return self.make_call(st);
        }
        if has_draw {
            let draw_eq = outs_to_equity(outs, st.street);
            let implied = draw_eq * 1.3;
            if implied > pot_odds {
                return self.make_call(st);
            }
            if outs >= 12 && self.choice(0.3) {
                self.last_aggressor = true;
                return self.make_raise(int(st.current_bet as f64 * 2.5), st);
            }
        }
        if st.street == 3 && equity > pot_odds - 0.05 && self.choice(0.3) {
            return self.make_call(st);
        }
        self.make_fold()
    }

    fn bet_size(&self, st: &St, equity: f64, wet: bool) -> i64 {
        let pot = st.pot as f64;
        if st.street == 3 {
            if equity >= 0.80 {
                return int(pot * 1.00);
            }
            return int(pot * 0.75);
        }
        if wet {
            return int(pot * 0.50);
        }
        int(pot * 0.50)
    }
}

pub fn bot_action(g: &mut Game, seat: usize, rng: &mut PyRandom, piq: Option<&mut PiqBot>) -> (char, i64) {
    match piq {
        None => crate::bots::real_bot(g, seat, rng),
        Some(b) => {
            g.players[seat].actions_this_round += 1;
            let (a, mut amount) = b.decide(g, rng);
            if a == 'r' {
                amount = crate::bots::commit_rule(g, seat, amount);
            }
            (a, amount)
        }
    }
}
