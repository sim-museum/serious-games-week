// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim::{self, Con, Layout};
use biq_core::bidder::nb_top;
use biq_core::bidder_base::{self as bb, evaluate_hand, parse_auction, AuctionState, HandEval};
use biq_core::bidding_systems::BiddingSystem;
use biq_core::dds;
use biq_core::models::*;
use iq_common::pyrandom::PyRandom;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Line {
    pub calls: Vec<Bid>,
    pub contract: Con,
    pub made: bool,
    pub score: f64,
}

#[derive(Clone, Debug)]
pub struct Both {
    pub seat: Seat,
    pub lines: Vec<[Line; 2]>,
    pub imps: Vec<i64>,
}

pub fn seat_to_act(dealer: Seat, auction_len: usize) -> Seat {
    ((dealer as usize + auction_len) % 4) as Seat
}

pub fn rollout(dd: &Path, state: &AuctionState, system: &BiddingSystem, evals: &[HandEval; 4], first: &Bid) -> (Vec<Bid>, Con) {
    let mut auction: Vec<Bid> = state.bids.iter().map(|(_, b)| b.clone()).collect();
    let start = auction.len();
    auction.push(first.clone());
    let mut seat = seat_to_act(state.dealer, auction.len());
    for _ in 0..24 {
        if bid_sim::_over(&auction) {
            break;
        }
        let st = parse_auction(seat, state.dealer, &auction, state.vulnerability);
        let b = nb_top::decide_bid(dd, &st, &evals[seat as usize], &bid_sim::_side_sys(seat, system), None).and_then(|b| bb::legalize_bid(Some(&b), st.seat, &st.bids)).unwrap_or_else(|_| bb::passb(""));
        auction.push(b);
        seat = seat_next(seat);
    }
    let con = bid_sim::final_contract(&auction, state.dealer);
    (auction[start..].to_vec(), con)
}

pub fn compare(dd: &Path, state: &AuctionState, hand: &Hand, system: &BiddingSystem, calls: [&Bid; 2], n: usize, budget: f64) -> Result<Option<Both>, String> {
    let seat = state.seat;
    let to_act = seat_to_act(state.dealer, state.bids.len());
    if seat != to_act {
        return Err(format!("the call was checked for {} but the auction is at {}'s turn", seat_to_char(seat), seat_to_char(to_act)));
    }
    if state.bids.iter().enumerate().any(|(i, (s, _))| *s != seat_to_act(state.dealer, i)) {
        return Err("the auction's calls are not in turn from the dealer".into());
    }
    if hand.cards.len() != 13 {
        return Err(format!("{}'s hand has {} cards", seat_to_char(seat), hand.cards.len()));
    }
    for c in calls {
        if !bb::is_legal_bid(Some(c), seat, &state.bids).unwrap_or(false) {
            return Err(format!("{} is not a legal call for {} here", crate::blunder::call_name(c), seat_to_char(seat)));
        }
    }
    let t0 = now();
    let mut rng = PyRandom::new(bid_sim::_seed(state, hand) as u128);
    let (layouts, _) = bid_sim::_layouts(dd, state, hand, system, &mut rng, t0 + budget, n)?;
    if layouts.len() < bid_sim::MIN_SAMPLES {
        return Ok(None);
    }
    let mut rolled: Vec<(&Layout, [(Vec<Bid>, Con); 2])> = vec![];
    for lay in &layouts {
        let evals: [HandEval; 4] = std::array::from_fn(|s| if s == seat as usize { evaluate_hand(hand) } else { evaluate_hand(&bid_sim::_hand_of(&lay[s])) });
        rolled.push((lay, [rollout(dd, state, system, &evals, calls[0]), rollout(dd, state, system, &evals, calls[1])]));
        if now() > t0 + budget {
            break;
        }
    }
    if rolled.len() < bid_sim::MIN_SAMPLES {
        return Ok(None);
    }
    let mine: Vec<u8> = hand.cards.iter().map(bid_sim::_code).collect();
    let pbns: Vec<String> = rolled
        .iter()
        .map(|(lay, _)| {
            let mut full: Layout = (*lay).clone();
            full[seat as usize] = mine.clone();
            bid_sim::_pbn(&full)
        })
        .collect();
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    let tables = dds::solve_dd_tables(&refs, [true; 5])?;
    let ours_ns = seat_is_ns(seat);
    let risk = bid_sim::SW.dbl_risk.clone();
    let mut out = Both { seat, lines: vec![], imps: vec![] };
    for ((_, br), tab) in rolled.into_iter().zip(tables.iter()) {
        let mut pair: Vec<Line> = vec![];
        for (calls, con) in br {
            let ns = bid_sim::robust_result(con, tab, state.vulnerability, true, Some(!ours_ns), &risk, None)?;
            let made = match con {
                None => true,
                Some((lvl, suit, decl, _)) => tab[decl as usize][suit as usize].map(|t| t as i64 >= lvl + 6).unwrap_or(false),
            };
            pair.push(Line { calls, contract: con, made, score: if ours_ns { ns } else { -ns } });
        }
        let [b, y]: [Line; 2] = pair.try_into().map_err(|_| "two branches".to_string())?;
        out.imps.push(bid_sim::_imp(y.score - b.score));
        out.lines.push([b, y]);
    }
    Ok(Some(out))
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

pub fn contract_text(c: &Con) -> String {
    match c {
        None => "passed out".into(),
        Some((lvl, suit, decl, dbl)) => {
            let strain = if *suit == NOTRUMP { "NT".to_string() } else { suit_to_char(*suit).to_string() };
            format!("{lvl}{strain}{} by {}", "X".repeat(*dbl as usize), seat_to_char(*decl))
        }
    }
}

fn calls_text(calls: &[Bid]) -> String {
    calls.iter().map(crate::blunder::call_name).collect::<Vec<_>>().join(" ")
}

fn tally<T: PartialEq + Clone>(xs: impl Iterator<Item = T>) -> Vec<(T, usize)> {
    let mut v: Vec<(T, usize)> = vec![];
    for x in xs {
        match v.iter_mut().find(|(y, _)| *y == x) {
            Some(e) => e.1 += 1,
            None => v.push((x, 1)),
        }
    }
    v.sort_by_key(|e| std::cmp::Reverse(e.1));
    v
}

fn side_name(seat: Seat) -> &'static str {
    if seat_is_ns(seat) { "N/S" } else { "E/W" }
}

pub fn text(res: Option<&Both>, your_call: &str, biq_call: &str, seat: Seat) -> String {
    let Some(res) = res else { return "Not enough hands consistent with the auction to compare the two calls.".to_string() };
    let n = res.lines.len();
    let side = side_name(seat);
    let mut out: Vec<String> = vec![
        format!("{} to call ({}). Dealt {} hands for the other three players that fit the auction so far; on each, {} made the call, then the computer bid on for all four players by its rules, and the final contract was scored double dummy.", seat_to_char(seat), side, n, seat_to_char(seat)),
        String::new(),
    ];
    for (k, lab) in [(0usize, format!("the computer's {biq_call}")), (1, format!("your {your_call}"))] {
        let cons = tally(res.lines.iter().map(|l| contract_text(&l[k].contract)));
        let mut parts: Vec<String> = vec![];
        for (c, cnt) in cons.iter().take(4) {
            let made = res.lines.iter().filter(|l| contract_text(&l[k].contract) == *c && l[k].made).count();
            parts.push(format!("{c} {:.0}% (makes {:.0}%)", 100.0 * *cnt as f64 / n as f64, 100.0 * made as f64 / *cnt as f64));
        }
        let rest: usize = cons.iter().skip(4).map(|e| e.1).sum();
        if rest > 0 {
            parts.push(format!("others {:.0}%", 100.0 * rest as f64 / n as f64));
        }
        let avg = res.lines.iter().map(|l| l[k].score).sum::<f64>() / n as f64;
        let auc = tally(res.lines.iter().map(|l| calls_text(&l[k].calls)));
        let (a, ac) = auc.first().cloned().unwrap_or_default();
        out.push(format!("After {lab}: {}. Average score for {side}: {:+.0}.", parts.join(", "), avg));
        out.push(format!("   Most often ({:.0}% of deals) the auction goes on: {a}", 100.0 * ac as f64 / n as f64));
    }
    out.push(String::new());
    let same_contract = res.lines.iter().filter(|l| l[0].contract == l[1].contract).count();
    let m = res.imps.iter().sum::<i64>() as f64 / n as f64;
    let se = if n > 1 { (res.imps.iter().map(|&x| (x as f64 - m).powi(2)).sum::<f64>() / (n - 1) as f64 / n as f64).sqrt() } else { 0.0 };
    let better = res.imps.iter().filter(|&&x| x > 0).count();
    let worse = res.imps.iter().filter(|&&x| x < 0).count();
    if same_contract == n {
        out.push(format!(
            "Both calls end in the same contract on all {n} deals: after your {your_call} the bidding goes on to the same place, so the two calls score the same (0 IMP). The difference is only in how the auction gets there."
        ));
    } else {
        let verdict = if m.abs() < 2.0 * se || m.abs() < 0.3 {
            "about the same: the difference is within the simulation's noise"
        } else if m > 0.0 {
            "your call scores better on these hands"
        } else {
            "the computer's call scores better on these hands"
        };
        out.push(format!("The two calls end in different contracts on {} of {n} deals.", n - same_contract));
        out.push(format!("Your {your_call} vs the computer's {biq_call}, for {side}: {m:+.1} IMP per deal (\u{b1} {se:.1}); better on {better}, worse on {worse} of {n} - {verdict}."));
    }
    out.join("\n")
}
