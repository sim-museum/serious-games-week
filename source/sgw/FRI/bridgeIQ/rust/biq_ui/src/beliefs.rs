// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::*;
use biq_core::bidder::auction_inference as ai;
use biq_core::models::*;
use biq_core::play::{play_belief, signal_read, signals};
use iq_common::pyrandom::PyRandom;
use std::collections::{BTreeMap, BTreeSet};

pub const SIGNAL_MISS_WEIGHT: f64 = 0.2;
const HCP_VAL: [i64; 4] = [4, 3, 2, 1];

enum Check {
    Follow(Seat, signal_read::SigRec, bool),
    Lavinthal(Seat, i64, [Suit; 2], bool),
}

pub struct SignalWeight {
    checks: Vec<Check>,
    played_from: BTreeMap<(Seat, i64), BTreeSet<i32>>,
    trump: Option<Suit>,
}

pub fn signal_likelihood(board: &BoardState, declarer: Option<Seat>, trump: Option<Suit>, carding: &dyn Fn(Seat) -> Carding, hidden: &[Seat]) -> Option<SignalWeight> {
    let declarer = declarer?;
    let defenders: Vec<Seat> = hidden.iter().copied().filter(|&s| is_ns(s) != is_ns(declarer)).collect();
    let tricks = &board.tricks;
    let mut checks: Vec<Check> = vec![];
    for &d in &defenders {
        let cfg = carding(d);
        if !cfg.signals {
            continue;
        }
        let mut smith_used: BTreeSet<(i64, u8)> = BTreeSet::new();
        if cfg.smith != 0 {
            let sc = SigCtx { board, declarer, trump, carding, visible: &[false; 4] };
            smith_used = smith_reads(&sc).1;
        }
        let recs = signal_read::read(board, seat_partner(d), declarer, trump).unwrap_or_default();
        for rec in recs {
            if smith_used.contains(&(rec.trick, rec.card52 as u8)) {
                continue;
            }
            let is_trump = trump.is_some_and(|t| rec.suit == t as i32);
            if is_trump && cfg.trump_echo && !rec.attitude {
                continue;
            }
            checks.push(Check::Follow(d, rec, cfg.udca));
        }
        if cfg.lavinthal && trump.is_some() {
            let tr = trump.unwrap();
            for (j, t) in tricks.iter().enumerate() {
                if t.cards.len() < 4 {
                    continue;
                }
                let p = (d as i64 - t.leader as i64).rem_euclid(4) as usize;
                let c = t.cards[p];
                if c.suit == t.cards[0].suit || c.suit == tr {
                    continue;
                }
                let cands: Vec<Suit> = (0..4u8).filter(|&x| x != c.suit && x != tr).collect();
                if cands.len() != 2 {
                    continue;
                }
                let live = live_ranks_of_suit(board, c.suit, j, &t.cards[..p]);
                checks.push(Check::Lavinthal(d, j as i64, [cands[0], cands[1]], is_high(c, &live)));
            }
        }
    }
    if checks.is_empty() {
        return None;
    }
    let mut played_from = BTreeMap::new();
    for &d in &defenders {
        for j in 0..tricks.len() {
            let mut ids: BTreeSet<i32> = BTreeSet::new();
            for t in &tricks[j..] {
                if t.cards.len() < 4 {
                    continue;
                }
                ids.insert(t.cards[(d as i64 - t.leader as i64).rem_euclid(4) as usize].code52() as i32);
            }
            if let Some(ct) = &board.current_trick {
                if !ct.cards.is_empty() {
                    let p = (d as i64 - ct.leader as i64).rem_euclid(4) as usize;
                    if p < ct.cards.len() {
                        ids.insert(ct.cards[p].code52() as i32);
                    }
                }
            }
            played_from.insert((d, j as i64), ids);
        }
    }
    Some(SignalWeight { checks, played_from, trump })
}

impl SignalWeight {
    pub fn weight(&self, hand: &[Vec<u8>; 4]) -> f64 {
        let mut w = 1.0;
        let none = BTreeSet::new();
        for ch in &self.checks {
            match ch {
                Check::Follow(seat, rec, udca) => {
                    let mut at: BTreeSet<i32> = hand[*seat as usize].iter().map(|&c| c as i32).collect();
                    at.extend(self.played_from.get(&(*seat, rec.trick)).unwrap_or(&none).iter().copied());
                    let Some(exp) = convention_card(rec, &at, *udca) else { continue };
                    if exp == rec.card52 {
                        continue;
                    }
                    let in_suit: Vec<i32> = at.iter().copied().filter(|&x| x / 13 == rec.suit).collect();
                    let mut spots: Vec<i32> = in_suit.iter().copied().filter(|&x| x % 13 > 4).collect();
                    if spots.is_empty() {
                        spots = in_suit;
                    }
                    let low = spots.iter().copied().max_by_key(|&x| x % 13);
                    if Some(exp) != low && Some(rec.card52) != low {
                        continue;
                    }
                    w *= SIGNAL_MISS_WEIGHT;
                }
                Check::Lavinthal(seat, j, cands, high) => {
                    let mut at: BTreeSet<i32> = hand[*seat as usize].iter().map(|&c| c as i32).collect();
                    at.extend(self.played_from.get(&(*seat, *j)).unwrap_or(&none).iter().copied());
                    let likes = |su: Suit| {
                        let cs: Vec<Card> = at.iter().filter(|&&x| x / 13 == su as i32).map(|&x| Card::new(su, (x % 13) as u8)).collect();
                        signals::like_suit(&cs, self.trump)
                    };
                    let (hi_like, lo_like) = (likes(cands[0]), likes(cands[1]));
                    let emit_high = hi_like && !lo_like;
                    if emit_high != *high {
                        w *= SIGNAL_MISS_WEIGHT;
                    }
                }
            }
        }
        w
    }
}

pub struct PlayWeight {
    plays: Vec<play_belief::Play>,
    signal: Option<SignalWeight>,
    hidden: Vec<Seat>,
}

pub fn play_weight(board: &BoardState, hidden: &[Seat], signal: Option<SignalWeight>) -> PlayWeight {
    PlayWeight { plays: play_belief::plays_so_far(board, None, None).unwrap_or_default(), signal, hidden: hidden.to_vec() }
}

impl PlayWeight {
    pub fn weight(&self, hand: &[Vec<u8>; 4]) -> f64 {
        let mut x = self.signal.as_ref().map_or(1.0, |s| s.weight(hand));
        for &s in &self.hidden {
            let rem: BTreeSet<i64> = hand[s as usize].iter().map(|&c| c as i64).collect();
            x *= play_belief::restricted_choice(&self.plays, s, &rem).0;
        }
        x
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Posterior {
    pub samples: i64,
    pub length: [Option<[Vec<(i64, f64)>; 4]>; 4],
    pub honour: BTreeMap<(u8, u8), BTreeMap<Seat, f64>>,
    pub card: BTreeMap<u8, BTreeMap<Seat, f64>>,
    pub exp_length: [Option<[f64; 4]>; 4],
    pub signals: bool,
}

fn pyround(x: f64, nd: usize) -> f64 {
    format!("{x:.nd$}").parse().unwrap_or(x)
}

fn pysum(items: &[f64]) -> f64 {
    let (mut f, mut c) = (0.0f64, 0.0f64);
    for &x in items {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}

fn bump(v: &mut Vec<(i64, f64)>, k: i64, w: f64) {
    if let Some(e) = v.iter_mut().find(|e| e.0 == k) {
        e.1 += w;
    } else {
        v.push((k, w));
    }
}

pub fn bayes_distribution(board: &BoardState, visible: &[bool; 4], lay: &Layout, cons: &Cons, samples: usize, max_attempts: usize, rng: &mut PyRandom, weight: Option<&PlayWeight>, has_signals: bool) -> Option<Posterior> {
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
    if hidden.is_empty() {
        return None;
    }
    let (_, voids, all_played) = collect_play(board);
    let mut seen: BTreeSet<u8> = all_played;
    for s in 0..4u8 {
        if visible[s as usize] {
            for c in board.hands[s as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default() {
                seen.insert(c.code52());
            }
        }
    }
    let mut fixed: [Vec<u8>; 4] = Default::default();
    let mut fixed_ids: BTreeSet<u8> = BTreeSet::new();
    for &s in &hidden {
        for su in 0..4u8 {
            for &r in &lay.inferred[s as usize][su as usize] {
                let id = su * 13 + r;
                fixed[s as usize].push(id);
                fixed_ids.insert(id);
            }
        }
    }
    let mut need = [0i64; 4];
    for &s in &hidden {
        need[s as usize] = lay.remaining_count[s as usize] as i64 - fixed[s as usize].len() as i64;
        if need[s as usize] < 0 {
            return None;
        }
    }
    let free: Vec<u8> = (0..52u8).filter(|c| !seen.contains(c) && !fixed_ids.contains(c)).collect();
    if need.iter().sum::<i64>() != free.len() as i64 {
        return None;
    }
    let unseen_honours: Vec<(u8, u8)> = (0..4u8).flat_map(|su| (0..4u8).map(move |r| (su, r))).filter(|&(su, r)| !seen.contains(&(su * 13 + r)) && !fixed_ids.contains(&(su * 13 + r))).collect();
    let suit_max = |s: Seat, su: Suit| -> i64 { cons[s as usize].as_ref().map_or(13, |c| c.get_len(su as i64).map_or(13, |x| x.1)) };

    let mut length_acc: [[Vec<(i64, f64)>; 4]; 4] = Default::default();
    let mut honour_acc: BTreeMap<(u8, u8), BTreeMap<Seat, f64>> = unseen_honours.iter().map(|&k| (k, BTreeMap::new())).collect();
    let mut card_acc: BTreeMap<u8, BTreeMap<Seat, f64>> = free.iter().map(|&c| (c, BTreeMap::new())).collect();
    let (mut valid, mut attempts) = (0usize, 0usize);
    let mut total_w = 0.0f64;
    while valid < samples && attempts < max_attempts {
        attempts += 1;
        let mut hand: [Vec<u8>; 4] = std::array::from_fn(|s| fixed[s].clone());
        let mut per_suit = [[0i64; 4]; 4];
        for &s in &hidden {
            for &c in &fixed[s as usize] {
                per_suit[s as usize][(c / 13) as usize] += 1;
            }
        }
        let mut cap = need;
        let mut pool = free.clone();
        rng.shuffle(&mut pool);
        let mut ok = true;
        for &c in &pool {
            let su = (c / 13) as usize;
            let opts: Vec<Seat> = hidden.iter().copied().filter(|&s| cap[s as usize] > 0 && !voids[s as usize][su] && per_suit[s as usize][su] < suit_max(s, su as u8)).collect();
            if opts.is_empty() {
                ok = false;
                break;
            }
            let s = *rng.choice(&opts);
            hand[s as usize].push(c);
            per_suit[s as usize][su] += 1;
            cap[s as usize] -= 1;
        }
        if !ok || hidden.iter().any(|&s| cap[s as usize] != 0) {
            continue;
        }
        let mut good = true;
        for &s in &hidden {
            let Some(c) = &cons[s as usize] else { continue };
            let hcp: i64 = hand[s as usize].iter().map(|&x| if x % 13 < 4 { HCP_VAL[(x % 13) as usize] } else { 0 }).sum();
            if !(c.hcp_min <= hcp && hcp <= c.hcp_max) {
                good = false;
                break;
            }
            for su in 0..4usize {
                let (lo, hi) = c.get_len(su as i64).unwrap_or((0, 13));
                if !(lo <= per_suit[s as usize][su] && per_suit[s as usize][su] <= hi) {
                    good = false;
                    break;
                }
            }
            if !good {
                break;
            }
        }
        if !good {
            continue;
        }
        valid += 1;
        let w = weight.map_or(1.0, |pw| pw.weight(&hand));
        total_w += w;
        for &s in &hidden {
            for su in 0..4usize {
                bump(&mut length_acc[s as usize][su], per_suit[s as usize][su], w);
            }
            let ids: BTreeSet<u8> = hand[s as usize].iter().copied().collect();
            for hc in &unseen_honours {
                if ids.contains(&(hc.0 * 13 + hc.1)) {
                    *honour_acc.get_mut(hc).unwrap().entry(s).or_insert(0.0) += w;
                }
            }
            for i in &ids {
                if let Some(m) = card_acc.get_mut(i) {
                    *m.entry(s).or_insert(0.0) += w;
                }
            }
        }
    }
    if (valid as i64) < 8.max(samples as i64 / 5) || total_w <= 0.0 {
        return None;
    }
    let mut post = Posterior { samples: valid as i64, signals: has_signals, ..Default::default() };
    for &s in &hidden {
        let mut lens: [Vec<(i64, f64)>; 4] = Default::default();
        let mut exp = [0.0f64; 4];
        for su in 0..4usize {
            lens[su] = length_acc[s as usize][su].iter().map(|&(ln, c)| (ln, pyround(c / total_w, 3))).collect();
            let terms: Vec<f64> = lens[su].iter().map(|&(ln, p)| ln as f64 * p).collect();
            exp[su] = pyround(pysum(&terms), 2);
        }
        post.length[s as usize] = Some(lens);
        post.exp_length[s as usize] = Some(exp);
    }
    for (k, v) in &honour_acc {
        if !v.is_empty() {
            post.honour.insert(*k, v.iter().map(|(s, c)| (*s, pyround(c / total_w, 3))).collect());
        }
    }
    for (i, v) in &card_acc {
        post.card.insert(*i, v.iter().map(|(s, c)| (*s, pyround(c / total_w, 3))).collect());
    }
    for &s in &hidden {
        for &x in &fixed[s as usize] {
            post.card.insert(x, BTreeMap::from([(s, 1.0)]));
        }
    }
    Some(post)
}

impl Posterior {
    pub fn likely_len(&self, seat: Seat, suit: Suit) -> Option<i64> {
        let d = &self.length[seat as usize].as_ref()?[suit as usize];
        let mut best: Option<(i64, f64)> = None;
        for &(ln, p) in d {
            if best.is_none_or(|b| p > b.1) {
                best = Some((ln, p));
            }
        }
        best.map(|b| b.0)
    }
}

pub fn compute(board: &BoardState, contract: Option<Contract>, declarer: Option<Seat>, visible: &[bool; 4], lay: &Layout, cons: &Cons, carding: &dyn Fn(Seat) -> Carding, seed: Option<u64>) -> Option<Posterior> {
    if visible.iter().all(|&v| v) {
        return None;
    }
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
    let trump = contract.filter(|c| c.suit != NOTRUMP).map(|c| c.suit);
    let sw = signal_likelihood(board, declarer, trump, carding, &hidden);
    let pw = play_weight(board, &hidden, sw);
    let seed = seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1));
    let mut rng = PyRandom::new(seed as u128);
    bayes_distribution(board, visible, lay, cons, 120, 4000, &mut rng, Some(&pw), true)
}

pub type Constraints = [Option<ai::SeatConstraints>; 4];

fn pct_color(pct: i64) -> u32 {
    if pct >= 85 {
        ACC_GREEN
    } else if pct >= 55 {
        ACC_ORANGE
    } else if pct >= 25 {
        DIM
    } else {
        0x5d7286
    }
}

pub fn beliefs_lines(board: &BoardState, visible: &[bool; 4], seat: Seat, post: Option<&Posterior>) -> Vec<Line> {
    if visible[seat as usize] {
        return vec![vec![sp("This hand is seen: its cards are exact (above).")]];
    }
    let Some(post) = post else { return vec![vec![sp("Not enough consistent layouts to estimate yet.")]] };
    let mut out: Vec<Line> = vec![];
    for su in 0..4u8 {
        let mut line: Line = vec![];
        let exp = post.exp_length[seat as usize].map(|e| e[su as usize]);
        match exp {
            Some(e) => {
                line.push(colb(SUIT_SYM[su as usize], crate::suittext::dark_rgb(su as usize)));
                line.push(sp(&format!(" \u{2248}{e:.1} cards: ")));
            }
            None => line.push(sp(SUIT_SYM[su as usize])),
        }
        let mut cells = 0;
        for r in 0..13u8 {
            let Some(p) = post.card.get(&(su * 13 + r)).and_then(|m| m.get(&seat)) else { continue };
            let pct = py_round(100.0 * p);
            if cells > 0 {
                line.push(sp("  "));
            }
            line.push(col(&format!("{}\u{a0}{pct}%", rch(r)), pct_color(pct)));
            cells += 1;
        }
        if cells == 0 {
            line.push(sp("none unseen"));
        }
        out.push(line);
    }
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !visible[s as usize]).collect();
    let plays = play_belief::plays_so_far(board, None, None).unwrap_or_default();
    if let Some(note) = play_belief::last_play_note(&plays, &hidden) {
        out.push(vec![col(&format!("Last telling card: {note}"), ACC_ORANGE)]);
    }
    let reads = play_belief::readings(board, &hidden, 3).unwrap_or_default();
    for r in reads.iter().skip(1) {
        out.push(vec![col(&format!("\u{2022} {r}"), 0x9fb3c8)]);
    }
    let sig = if post.signals { " \u{b7} signals read" } else { "" };
    out.push(vec![Sp { t: format!("{} sampled layouts, weighted by the bidding, restricted choice{sig}", post.samples), fg: 0x5d7286, small: true, ..Default::default() }]);
    out
}

pub fn position_seed(board: &BoardState) -> u64 {
    if let Some(v) = std::env::var("BIQ_ANALYSIS_SEED").ok().and_then(|v| v.parse::<u64>().ok()) {
        return v;
    }
    let played: usize = board.tricks.iter().map(|t| t.cards.len()).sum::<usize>() + board.current_trick.as_ref().map_or(0, |t| t.cards.len());
    board.board_number.max(0) as u64 * 1000 + played as u64
}
