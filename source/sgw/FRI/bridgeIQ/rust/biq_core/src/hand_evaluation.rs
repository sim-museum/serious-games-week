// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder::auction_inference as ai;
use crate::bidder::bid_sim;
use crate::bidding_systems::BiddingSystem;
use crate::models::*;
use iq_common::pyrandom::PyRandom;
use std::collections::HashMap;
use std::path::Path;

const SUITS: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn hcp_of(c: &Card) -> i64 {
    match c.rank {
        0 => 4,
        1 => 3,
        2 => 2,
        3 => 1,
        _ => 0,
    }
}

pub fn played_cards(board: &BoardState) -> [Vec<Card>; 4] {
    let mut out: [Vec<Card>; 4] = Default::default();
    let mut tricks: Vec<&Trick> = board.tricks.iter().collect();
    if let Some(cur) = &board.current_trick {
        if !cur.cards.is_empty() {
            tricks.push(cur);
        }
    }
    for t in tricks {
        for (k, c) in t.cards.iter().enumerate() {
            out[(t.leader as usize + k) % 4].push(*c);
        }
    }
    out
}

pub fn original_hand(board: &BoardState, seat: Seat) -> Vec<Card> {
    let mut v: Vec<Card> = board.hands[seat as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
    v.extend(played_cards(board)[seat as usize].iter().copied());
    v
}

pub fn dummy_revealed(board: &BoardState) -> bool {
    if board.contract.is_none() {
        return false;
    }
    !board.tricks.is_empty() || board.current_trick.as_ref().map(|c| !c.cards.is_empty()).unwrap_or(false)
}

pub fn visible_to(board: &BoardState, asker: Seat, seat: Seat) -> bool {
    if asker == seat {
        return true;
    }
    dummy_revealed(board) && seat == seat_partner(board.contract.unwrap().declarer)
}

struct Measures {
    hp: i64,
    len: [i64; 4],
    suit_hp: [i64; 4],
    hon: [[bool; 3]; 4],
    stop: [f64; 4],
    aces: i64,
    kings: i64,
}

fn stopper(cards: &[&Card]) -> f64 {
    let n = cards.len();
    let has = |r: Rank| cards.iter().any(|c| c.rank == r);
    if has(0) || (has(1) && n >= 2) {
        return 1.0;
    }
    if (has(2) && n >= 3) || has(1) || (has(2) && n >= 2) {
        return 0.5;
    }
    0.0
}

fn measures(cards: &[Card]) -> Measures {
    let mut m = Measures { hp: 0, len: [0; 4], suit_hp: [0; 4], hon: [[false; 3]; 4], stop: [0.0; 4], aces: 0, kings: 0 };
    for (i, s) in SUITS.iter().enumerate() {
        let by: Vec<&Card> = cards.iter().filter(|c| c.suit == *s).collect();
        m.len[i] = by.len() as i64;
        m.suit_hp[i] = by.iter().map(|c| hcp_of(c)).sum();
        for r in 0..3u8 {
            m.hon[i][r as usize] = by.iter().any(|c| c.rank == r);
        }
        m.stop[i] = stopper(&by);
    }
    m.hp = cards.iter().map(hcp_of).sum();
    m.aces = cards.iter().filter(|c| c.rank == 0).count() as i64;
    m.kings = cards.iter().filter(|c| c.rank == 1).count() as i64;
    m
}

pub fn length_points(lens: &[i64; 4]) -> i64 {
    lens.iter().map(|n| (n - 4).max(0)).sum()
}

pub fn total_points(hp: i64, lens: &[i64; 4], trump: Option<Suit>) -> i64 {
    let mut tp = hp + length_points(lens);
    if let Some(t) = trump {
        for (i, s) in SUITS.iter().enumerate() {
            if *s != t {
                tp += match lens[i] {
                    0 => 3,
                    1 => 2,
                    2 => 1,
                    _ => 0,
                };
            }
        }
    }
    tp
}

fn ai_board(board: &BoardState) -> ai::Board {
    let tr = |t: &Trick| ai::Trick { cards: t.cards.clone(), leader: t.leader };
    ai::Board {
        dealer: board.dealer,
        vulnerability: board.vul(),
        auction: board.auction.clone(),
        tricks: board.tricks.iter().map(tr).collect(),
        current_trick: board.current_trick.as_ref().map(tr),
    }
}

fn constraints(board: &BoardState, ns: Option<&BiddingSystem>, ew: Option<&BiddingSystem>) -> [Option<ai::SeatConstraints>; 4] {
    let mut out: [Option<ai::SeatConstraints>; 4] = [None, None, None, None];
    for (sys, seats) in [(ns, [NORTH, SOUTH]), (ew, [EAST, WEST])] {
        let b = ai_board(board);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c = ai::infer_constraints(&b, sys);
            ai::tighten_from_play(&b, &mut c);
            c
        }));
        for s in seats {
            out[s as usize] = r.as_ref().ok().map(|c| c[s as usize].clone());
        }
    }
    out
}

pub fn show_outs(board: &BoardState) -> [Vec<(Suit, i64)>; 4] {
    let mut out: [Vec<(Suit, i64)>; 4] = Default::default();
    let mut count = [[0i64; 4]; 4];
    let mut tricks: Vec<&Trick> = board.tricks.iter().collect();
    if let Some(cur) = &board.current_trick {
        if !cur.cards.is_empty() {
            tricks.push(cur);
        }
    }
    for t in tricks {
        let Some(led) = t.cards.first().map(|c| c.suit) else { continue };
        for (k, c) in t.cards.iter().enumerate() {
            let p = (t.leader as usize + k) % 4;
            if c.suit != led && !out[p].iter().any(|(s, _)| *s == led) {
                out[p].push((led, count[p][led as usize]));
            }
            count[p][c.suit as usize] += 1;
        }
    }
    out
}

#[derive(Clone, Debug)]
struct Bnd {
    hp: (i64, i64),
    lens: [(i64, i64); 4],
}

fn bounds(cons: &[Option<ai::SeatConstraints>; 4], seat: Seat, outs: &[Vec<(Suit, i64)>; 4]) -> Bnd {
    let (slack_hp, slack_len) = (2, 1);
    let mut b;
    match &cons[seat as usize] {
        None => b = Bnd { hp: (0, 37), lens: [(0, 13); 4] },
        Some(c) => {
            let mut lens = [(0, 13); 4];
            for (i, s) in SUITS.iter().enumerate() {
                let (lo, hi) = c.get_len(*s as i64).unwrap_or((0, 13));
                lens[i] = ((lo - slack_len).max(0), (hi + slack_len).min(13));
            }
            b = Bnd { hp: ((c.hcp_min - slack_hp).max(0), (c.hcp_max + slack_hp).min(37)), lens };
        }
    }
    for (s, k) in &outs[seat as usize] {
        b.lens[*s as usize] = (*k, *k);
    }
    b
}

pub type Layout = Vec<(Seat, Vec<Card>)>;

fn viol_bounds(b: &Bnd, cards: &[Card]) -> i64 {
    let hp: i64 = cards.iter().map(hcp_of).sum();
    let mut v = (b.hp.0 - hp).max(0) + (hp - b.hp.1).max(0);
    for (i, s) in SUITS.iter().enumerate() {
        let k = cards.iter().filter(|c| c.suit == *s).count() as i64;
        let (a, bb) = b.lens[i];
        v += (a - k).max(0) + (k - bb).max(0);
    }
    v
}

fn sample_layouts(
    board: &BoardState,
    asker: Seat,
    bnds: &[Bnd; 4],
    n: usize,
    rng: &mut PyRandom,
    max_steps: usize,
    mut cost: Option<&mut dyn FnMut(Seat, &[Card]) -> i64>,
    budget: f64,
) -> Vec<Layout> {
    let t_end = if budget != 0.0 { Some(std::time::Instant::now() + std::time::Duration::from_secs_f64(budget)) } else { None };
    let played = played_cards(board);
    let mut known: [Vec<Card>; 4] = played.clone();
    let mut full = vec![asker];
    if dummy_revealed(board) {
        let p = seat_partner(board.contract.unwrap().declarer);
        if !full.contains(&p) {
            full.push(p);
        }
    }
    for s in &full {
        known[*s as usize] = original_hand(board, *s);
    }
    let seen: Vec<u8> = known.iter().flat_map(|v| v.iter().map(|c| c.code52())).collect();
    let pool: Vec<Card> = (0..52u8).filter(|i| !seen.contains(i)).map(Card::from_code52).collect();
    let hidden: Vec<Seat> = (0..4u8).filter(|s| !full.contains(s)).collect();
    let mut need = [0usize; 4];
    for s in &hidden {
        need[*s as usize] = (13 - known[*s as usize].len() as i64).max(0) as usize;
    }
    let total_need: i64 = hidden.iter().map(|s| 13 - known[*s as usize].len() as i64).sum();
    if hidden.is_empty() || total_need != pool.len() as i64 {
        return vec![];
    }

    let mut viol = |seat: Seat, cards: &[Card]| -> i64 {
        let v = viol_bounds(&bnds[seat as usize], cards);
        match cost.as_mut() {
            Some(f) => {
                if v == 0 {
                    f(seat, cards)
                } else {
                    10 * v + 10
                }
            }
            None => v,
        }
    };

    let mut cards = pool.clone();
    rng.shuffle(&mut cards);
    let mut hands: [Vec<Card>; 4] = Default::default();
    let mut i = 0;
    for s in &hidden {
        hands[*s as usize] = cards[i..i + need[*s as usize]].to_vec();
        i += need[*s as usize];
    }
    let concat = |known: &Vec<Card>, h: &Vec<Card>| -> Vec<Card> {
        let mut v = known.clone();
        v.extend(h.iter().copied());
        v
    };
    let mut cur = [0i64; 4];
    for s in &hidden {
        cur[*s as usize] = viol(*s, &concat(&known[*s as usize], &hands[*s as usize]));
    }
    let movable: Vec<Seat> = hidden.iter().copied().filter(|s| need[*s as usize] > 0).collect();
    let layout = |hands: &[Vec<Card>; 4], known: &[Vec<Card>; 4]| -> Layout { hidden.iter().map(|s| (*s, concat(&known[*s as usize], &hands[*s as usize]))).collect() };
    if movable.len() < 2 {
        let total: i64 = hidden.iter().map(|s| cur[*s as usize]).sum();
        return if total == 0 { vec![layout(&hands, &known)] } else { vec![] };
    }
    let mut out = Vec::new();
    let mut steps = 0usize;
    while out.len() < n && steps < max_steps {
        steps += 1;
        if let Some(t) = t_end {
            if steps % 50 == 0 && std::time::Instant::now() > t {
                break;
            }
        }
        let ab = rng.sample(&movable, 2);
        let (a, b) = (ab[0] as usize, ab[1] as usize);
        let ia = rng.randrange(0, need[a] as i64) as usize;
        let ib = rng.randrange(0, need[b] as i64) as usize;
        let (ca, cb) = (hands[a][ia], hands[b][ib]);
        hands[a][ia] = cb;
        hands[b][ib] = ca;
        let va = viol(a as Seat, &concat(&known[a], &hands[a]));
        let vb = viol(b as Seat, &concat(&known[b], &hands[b]));
        if va + vb <= cur[a] + cur[b] {
            cur[a] = va;
            cur[b] = vb;
        } else {
            hands[a][ia] = ca;
            hands[b][ib] = cb;
        }
        if steps % 5 == 0 && hidden.iter().map(|s| cur[*s as usize]).sum::<i64>() == 0 {
            out.push(layout(&hands, &known));
        }
    }
    out
}

fn bid_consistent(env: &(&Path, &Path), board: &BoardState, layouts: Vec<Layout>, systems: &[Option<&BiddingSystem>; 4], keep: usize) -> (Vec<Layout>, i64) {
    if board.auction.is_empty() || layouts.is_empty() {
        return (layouts.into_iter().take(keep).collect(), 0);
    }
    let mut cache: HashMap<(Seat, Vec<u8>), i64> = HashMap::new();
    let mut scored: Vec<(i64, Layout)> = Vec::new();
    for lay in layouts {
        let mut cost = 0;
        for (s, cards) in &lay {
            if cards.len() != 13 {
                continue;
            }
            let codes: Vec<u8> = cards.iter().map(|c| c.code52()).collect();
            cost += bid_sim::auction_mismatch(env.0, env.1, board.dealer, board.vul(), &board.auction, *s, &codes, systems[*s as usize], Some(&mut cache), false);
        }
        scored.push((cost, lay));
    }
    let best = scored.iter().map(|(c, _)| *c).min().unwrap();
    (scored.into_iter().filter(|(c, _)| *c == best).map(|(_, l)| l).take(keep).collect(), best)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SuitView {
    pub len: (f64, f64, f64),
    pub hp_exp: f64,
    pub p_a: f64,
    pub p_k: f64,
    pub p_q: f64,
    pub stop: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub exact: bool,
    pub hand: Option<Vec<Card>>,
    pub samples: usize,
    pub relaxed: bool,
    pub mismatch: i64,
    pub reasons: Vec<String>,
    pub hp: (f64, f64, f64),
    pub aces: (f64, f64, f64),
    pub kings: (f64, f64, f64),
    pub p_void: f64,
    pub p_single: f64,
    pub lens_hp: Vec<(i64, [i64; 4])>,
    pub suits: [SuitView; 4],
}

pub fn evaluate(
    dd: &Path,
    sys_dir: &Path,
    board: &BoardState,
    asker: Seat,
    seat: Seat,
    ns_system: Option<&BiddingSystem>,
    ew_system: Option<&BiddingSystem>,
    n: usize,
    seed: u128,
    budget: f64,
    step_cap: usize,
) -> View {
    let cons = constraints(board, ns_system, ew_system);
    let reasons: Vec<String> = cons[seat as usize].as_ref().map(|c| c.reasons.clone()).unwrap_or_default();
    let mut mismatch = 0;
    let relaxed;
    let exact;
    let hands: Vec<Vec<Card>>;
    if visible_to(board, asker, seat) {
        hands = vec![original_hand(board, seat)];
        exact = true;
        relaxed = false;
    } else {
        exact = false;
        let mut rng = PyRandom::new(seed);
        let outs = show_outs(board);
        let systems: [Option<&BiddingSystem>; 4] = [ns_system, ew_system, ns_system, ew_system];
        let systems = [systems[0], systems[1], systems[2], systems[3]];
        let mut cache: HashMap<(Seat, Vec<u8>), i64> = HashMap::new();
        let hard: [Bnd; 4] = [bounds(&[None, None, None, None], 0, &outs), bounds(&[None, None, None, None], 1, &outs), bounds(&[None, None, None, None], 2, &outs), bounds(&[None, None, None, None], 3, &outs)];
        let mut layouts = {
            let mut mismatch_cost = |s: Seat, cards: &[Card]| -> i64 {
                if board.auction.is_empty() {
                    return 0;
                }
                let codes: Vec<u8> = cards.iter().map(|c| c.code52()).collect();
                bid_sim::auction_mismatch(dd, sys_dir, board.dealer, board.vul(), &board.auction, s, &codes, systems[s as usize], Some(&mut cache), false)
            };
            sample_layouts(board, asker, &hard, n, &mut rng, 200000.min(step_cap), Some(&mut mismatch_cost), budget)
        };
        relaxed = layouts.len() < 20.max(n / 10);
        if relaxed {
            let b2: [Bnd; 4] = [bounds(&cons, 0, &outs), bounds(&cons, 1, &outs), bounds(&cons, 2, &outs), bounds(&cons, 3, &outs)];
            let more = sample_layouts(board, asker, &b2, 4 * n, &mut rng, 30000.min(step_cap), None, budget / 2.0);
            let (more, mm) = bid_consistent(&(dd, sys_dir), board, more, &systems, n);
            mismatch = mm;
            layouts = if mismatch == 0 {
                layouts.into_iter().chain(more).collect()
            } else if !layouts.is_empty() {
                layouts
            } else {
                more
            };
        }
        hands = layouts.iter().filter_map(|l| l.iter().find(|(s, _)| *s == seat).map(|(_, c)| c.clone())).collect();
    }
    if hands.is_empty() {
        return View { exact: false, samples: 0, reasons, relaxed, mismatch, ..Default::default() };
    }
    let ms: Vec<Measures> = hands.iter().map(|h| measures(h)).collect();
    let nn = ms.len() as f64;
    let rng3 = |vals: Vec<i64>| -> (f64, f64, f64) { (*vals.iter().min().unwrap() as f64, vals.iter().sum::<i64>() as f64 / nn, *vals.iter().max().unwrap() as f64) };
    let mut v = View {
        exact,
        hand: if exact { Some(hands[0].clone()) } else { None },
        samples: ms.len(),
        relaxed,
        mismatch,
        reasons,
        hp: rng3(ms.iter().map(|m| m.hp).collect()),
        aces: rng3(ms.iter().map(|m| m.aces).collect()),
        kings: rng3(ms.iter().map(|m| m.kings).collect()),
        p_void: ms.iter().filter(|m| *m.len.iter().min().unwrap() == 0).count() as f64 / nn,
        p_single: ms.iter().filter(|m| m.len.contains(&1)).count() as f64 / nn,
        lens_hp: ms.iter().map(|m| (m.hp, m.len)).collect(),
        suits: Default::default(),
    };
    for i in 0..4 {
        let frac = |f: &dyn Fn(&Measures) -> f64| ms.iter().map(f).sum::<f64>() / nn;
        v.suits[i] = SuitView {
            len: rng3(ms.iter().map(|m| m.len[i]).collect()),
            hp_exp: ms.iter().map(|m| m.suit_hp[i]).sum::<i64>() as f64 / nn,
            p_a: ms.iter().filter(|m| m.hon[i][0]).count() as f64 / nn,
            p_k: ms.iter().filter(|m| m.hon[i][1]).count() as f64 / nn,
            p_q: ms.iter().filter(|m| m.hon[i][2]).count() as f64 / nn,
            stop: frac(&|m| m.stop[i]),
        };
    }
    v
}
