// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::nb_l0::{self as l0, NtSys};
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, double, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char as sc, Bid, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sl(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}
fn sh(e: &HandEval, s: Suit) -> i64 {
    e.suit_hcp[s as usize]
}
fn b(x: bool) -> i64 {
    x as i64
}

pub fn _respond_to_strong_2c(e: &HandEval) -> Bid {
    if e.hcp >= 8 {
        for s in [HEARTS, SPADES] {
            if sl(e, s) >= 5 {
                return bid(2, s, false, "Strong response to 2C: 5+ suit, 8+ HCP");
            }
        }
    }
    bid(2, DIAMONDS, true, "Waiting (2D after 2C)")
}

pub fn _respond_to_strong_2c_neg2d(e: &HandEval) -> Bid {
    let hcp = e.hcp;
    let bal = e.is_balanced || e.is_semi_balanced;
    for s in SHDC {
        if sl(e, s) >= 7 && e.has_ace[s as usize] && e.has_king[s as usize] && e.has_queen[s as usize] {
            return bid(4, s, false, &format!("4{}: solid seven-card suit (over 2C)", sc(s)));
        }
    }
    for s in [SPADES, HEARTS] {
        if sl(e, s) == 6 && e.has_ace[s as usize] && e.has_king[s as usize] && e.has_queen[s as usize] {
            return bid(3, s, false, &format!("3{}: solid six-card major (over 2C)", sc(s)));
        }
    }
    if hcp <= 7 {
        return bid(2, DIAMONDS, true, &format!("2D: negative ({hcp} HCP, 0-7)"));
    }
    if bal && hcp >= 11 && !([SPADES, HEARTS].iter().any(|&m| sl(e, m) >= 5)) {
        return bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP balanced (11-13)"));
    }
    if SW.S2C_POSITIVE && hcp <= 9 && !bal {
        let top2 = SHDC.iter().any(|&s| {
            sl(e, s) >= 6 && (b(e.has_ace[s as usize]) + b(e.has_king[s as usize]) + b(e.has_queen[s as usize])) >= 2
        });
        if !top2 {
            return bid(2, DIAMONDS, true, &format!("2D: waiting, no good suit ({hcp} HCP)"));
        }
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) >= 5 && sl(e, m) >= sl(e, DIAMONDS).max(sl(e, CLUBS)) {
            return bid(2, m, false, &format!("2{}: five {}, {hcp} HCP", sc(m), sc(m)));
        }
    }
    for m in [DIAMONDS, CLUBS] {
        if sl(e, m) >= 5 && sh(e, m) >= 5 {
            return bid(3, m, false, &format!("3{}: good five-card {}, {hcp} HCP", sc(m), sc(m)));
        }
    }
    if bal && hcp <= 10 {
        return bid(2, NOTRUMP, false, &format!("2NT: {hcp} HCP balanced (8-10)"));
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) == 4 && sh(e, m) >= 6 {
            return bid(2, m, false, &format!("2{}: very good four-card {}, {hcp} HCP", sc(m), sc(m)));
        }
    }
    if bal {
        return bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP balanced"));
    }
    bid(2, DIAMONDS, true, &format!("2D: no natural positive ({hcp} HCP)"))
}

pub fn _respond_to_2nt(e: &HandEval, system: NtSys) -> Bid {
    let hcp = e.hcp;
    let sys = system.inner();
    let nt_max = sys.two_nt_max_hcp;
    let nt_min = sys.two_nt_min_hcp;
    if e.is_balanced || e.is_semi_balanced {
        let combined_min = hcp + nt_min;
        if combined_min >= 37 {
            return bid(7, NOTRUMP, false, &format!("7NT count: {hcp}+{nt_min}+ ≥ 37 combined (grand zone, balanced)"));
        }
        if combined_min >= 33 && sl(e, HEARTS) < 4 && sl(e, SPADES) < 4 {
            return bid(
                6,
                NOTRUMP,
                false,
                &format!("6NT count: {hcp}+{nt_min}+ ≥ 33 combined, no 4-card major (small slam zone)"),
            );
        }
    }
    if !l0::_nt_transfers(system, "2NT") {
        for m in [SPADES, HEARTS] {
            let other = if m == SPADES { HEARTS } else { SPADES };
            if sl(e, m) >= 5 && sl(e, m) >= sl(e, other) {
                if sl(e, m) >= 6 {
                    return bid(4, m, false, &format!("4{}: six cards over 2NT", sc(m)));
                }
                return bid(3, m, false, &format!("3{}: five cards over 2NT, forcing", sc(m)));
            }
        }
    }
    if sl(e, HEARTS) >= 5 {
        return bid(3, DIAMONDS, true, "Jacoby transfer to hearts (over 2NT)");
    }
    if sl(e, SPADES) >= 5 {
        return bid(3, HEARTS, true, "Jacoby transfer to spades (over 2NT)");
    }
    if SW.NT2_MINORS
        && sys.has("nt2.transfers.3s_for_minors")
        && sl(e, CLUBS) >= 4
        && sl(e, DIAMONDS) >= 4
        && sl(e, CLUBS).max(sl(e, DIAMONDS)) >= 5
        && sl(e, SPADES) < 4
        && sl(e, HEARTS) < 4
        && (hcp >= 4 || sl(e, CLUBS) + sl(e, DIAMONDS) >= 11)
    {
        return bid(3, SPADES, true, "3S: both minors over 2NT");
    }
    if SW.NT2_FLAT && e.distribution == [4, 3, 3, 3] && (4..=8).contains(&hcp) && (sl(e, SPADES) == 4 || sl(e, HEARTS) == 4)
    {
        return bid(3, NOTRUMP, false, "3NT: flat 4-3-3-3 opposite 2NT, no Stayman");
    }
    if sl(e, SPADES) == 4 || sl(e, HEARTS) == 4 {
        return bid(3, CLUBS, true, "Stayman over 2NT");
    }
    if hcp <= 4 {
        return passb(&format!("Pass 2NT: {hcp} HCP — combined < 25 for 3NT, partscore safer"));
    }
    if hcp >= i64::max(8, 33 - nt_max) {
        if hcp + nt_min >= 33 {
            return bid(6, NOTRUMP, false, &format!("6NT: {hcp}+{nt_min} ≥ 33 combined"));
        }
        return bid(4, NOTRUMP, true, "Quantitative slam invite");
    }
    bid(3, NOTRUMP, false, "To-play 3NT")
}

pub fn _nt_top_inv_game(state: &AuctionState, hcp: i64, system: Option<NtSys>) -> bool {
    let Some(system) = system else { return false };
    if !SW.NT_TOP_INV_GAME {
        return false;
    }
    let Some(op) = state.opening_bid.as_ref() else { return false };
    if op.level != 1 || op.suit != Some(NOTRUMP) || state.opener_seat != Some(seat_partner(state.seat)) {
        return false;
    }
    if state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b_| !b_.is_pass) {
        return false;
    }
    if system.one_nt_min_hcp() < 15 || system.one_nt_max_hcp() < 17 {
        return false;
    }
    hcp == l0::_nt_response_thresholds(system).invite_hi
}

pub fn _respond_to_1nt(e: &HandEval, system: NtSys) -> Bid {
    let hcp = e.hcp;
    let t = l0::_nt_response_thresholds(system);
    let sys = system.inner();
    let has_4s = sl(e, SPADES) == 4;
    let has_4h = sl(e, HEARTS) == 4;
    let has_5s = sl(e, SPADES) >= 5;
    let has_5h = sl(e, HEARTS) >= 5;

    if SW.NT1_JUMPS && sys.has("nt.3major_three_suiter") && (10..=15).contains(&hcp) {
        for m in [HEARTS, SPADES] {
            if sl(e, m) <= 1 && SHDC.iter().filter(|&&x| x != m).all(|&x| sl(e, x) >= 4) {
                return bid(3, m, true, &format!("3{}: three-suiter, short {}", sc(m), sc(m)));
            }
        }
    }
    if hcp <= t.pass_max && has_4s && has_4h && sys.has("nt.stayman_garbage") {
        if sl(e, CLUBS) <= 1 && sl(e, DIAMONDS) >= 4 {
            return bid(2, CLUBS, true, "Garbage Stayman: weak 4-4 majors, plan to pass");
        }
    }
    if hcp <= t.pass_max && e.five_card_majors.is_empty() {
        if !l0::_nt_transfers(system, "1NT") {
            let dl = sl(e, DIAMONDS);
            if dl >= sl(e, CLUBS) && (dl >= 6 || (dl == 5 && hcp <= 7)) {
                return bid(
                    2,
                    DIAMONDS,
                    false,
                    &format!("2D: weak takeout, {} diamonds ({hcp} HCP), to play", sl(e, DIAMONDS)),
                );
            }
        } else if hcp <= 7 {
            if sl(e, CLUBS) >= 6 && sl(e, CLUBS) >= sl(e, DIAMONDS) && sys.has("nt.minor_transfer_2s_for_clubs") {
                return bid(2, SPADES, true, "Minor-suit transfer to clubs (6+ C, weak)");
            }
            if sl(e, DIAMONDS) >= 6 && sys.has("nt.minor_transfer_3c_for_diamonds") {
                return bid(3, CLUBS, true, "Minor-suit transfer to diamonds (6+ D, weak)");
            }
            for m in [DIAMONDS, CLUBS] {
                if sl(e, m) >= 6 {
                    if SW.NT1_JUMPS && sys.has("nt.3minor_invitational") {
                        if hcp >= 6 && sh(e, m) >= 4 {
                            return bid(3, m, false, &format!("3{}: invitational long minor ({hcp} HCP)", sc(m)));
                        }
                        return passb(&format!("Pass 1NT: weak long {} (3{} would invite)", sc(m), sc(m)));
                    }
                    return bid(3, m, false, &format!("3{}: preemptive 6+ minor sign-off after 1NT (0-7 HCP)", sc(m)));
                }
            }
        }
        return passb(&format!("0-{} HCP, no 4cM/5cM → pass 1NT", t.pass_max));
    }

    let has_5_4_majors = (has_5h && sl(e, SPADES) == 4) || (has_5s && sl(e, HEARTS) == 4);
    if has_5_4_majors && hcp >= 10 {
        return bid(2, CLUBS, true, &format!("Stayman with 5-4 majors ({hcp} HCP) — Smolen 3M over 2D if no fit"));
    }

    if (has_5h || has_5s) && !l0::_nt_transfers(system, "1NT") {
        let m = if sl(e, SPADES) >= sl(e, HEARTS) { SPADES } else { HEARTS };
        let n = sl(e, m);
        let pts = hcp + 2 * e.singletons + 3 * e.voids;
        if pts <= t.pass_max {
            return bid(2, m, false, &format!("2{}: weak takeout, {n} cards ({hcp} HCP), to play", sc(m)));
        }
        if n >= 6 && pts >= t.game_lo && hcp < t.quant_lo - 2 {
            return bid(4, m, false, &format!("4{}: {n}-card suit, game values", sc(m)));
        }
        return bid(3, m, false, &format!("3{}: {n} cards, {hcp} HCP, forcing (opener picks 3NT / 4{})", sc(m), sc(m)));
    }

    if has_5h || has_5s {
        if sys.has("nt.texas") || sys.has("nt.south_african_texas") {
            if sl(e, HEARTS) >= 6 && hcp >= t.texas_min {
                return bid(4, DIAMONDS, true, &format!("Texas: 6+ hearts, {}+ HCP (GF)", t.texas_min));
            }
            if sl(e, SPADES) >= 6 && hcp >= t.texas_min {
                return bid(4, HEARTS, true, &format!("Texas: 6+ spades, {}+ HCP (GF)", t.texas_min));
            }
        }
        if has_5h {
            return bid(2, DIAMONDS, true, "Jacoby transfer to hearts");
        }
        return bid(2, HEARTS, true, "Jacoby transfer to spades");
    }

    if hcp <= t.invite_lo && sl(e, CLUBS) >= 6 && sys.has("nt.minor_transfer_2s_for_clubs") {
        return bid(2, SPADES, true, "Minor-suit transfer to clubs (6+ ♣)");
    }

    if SW.FLAT_NO_STAYMAN && (has_4s || has_4h) && hcp < t.quant_lo && {
        let mut v = [sl(e, SPADES), sl(e, HEARTS), sl(e, DIAMONDS), sl(e, CLUBS)];
        v.sort();
        v == [3, 3, 3, 4]
    } {
        if hcp <= t.invite_lo {
            return passb(&format!("Pass 1NT: 4-3-3-3, {hcp} HCP (no Stayman)"));
        }
        if hcp <= t.invite_hi {
            return bid(2, NOTRUMP, false, &format!("2NT invite: 4-3-3-3, {hcp} HCP (no Stayman)"));
        }
        return bid(3, NOTRUMP, false, &format!("3NT: 4-3-3-3, {hcp} HCP (no Stayman)"));
    }

    if hcp >= t.invite_lo && (has_4s || has_4h) {
        return bid(2, CLUBS, true, "Stayman, asks for 4cM");
    }

    if t.invite_lo <= hcp
        && hcp <= t.invite_hi
        && !(has_4s || has_4h)
        && !has_5s
        && !has_5h
        && !sys.has("nt.minor_transfer_3c_for_diamonds")
    {
        for m in [DIAMONDS, CLUBS] {
            if sl(e, m) >= 6 {
                return bid(
                    3,
                    m,
                    false,
                    &format!(
                        "3{}: 6+ {} with invitational values ({hcp} HCP) after partner's 1NT — better than 2NT (unbalanced shape)",
                        sc(m),
                        sc(m)
                    ),
                );
            }
        }
    }

    if t.invite_lo <= hcp && hcp <= t.invite_hi {
        let has_5_card_suit = SHDC.iter().any(|&s| sl(e, s) >= 5);
        if hcp == t.invite_lo && system.one_nt_max_hcp() <= 16 && !has_5_card_suit {
            return passb(&format!("Pass {hcp} HCP flat vs {}-NT (no source)", system.one_nt_max_hcp()));
        }
        if hcp == t.invite_hi {
            return bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP, top of the invitational range"));
        }
        return bid(2, NOTRUMP, false, &format!("Invitational {}-{} HCP", t.invite_lo, t.invite_hi));
    }
    if t.game_lo <= hcp && hcp < t.quant_lo {
        return bid(3, NOTRUMP, false, "To-play game in NT");
    }
    if t.quant_lo <= hcp && hcp <= t.quant_hi {
        if hcp >= t.quant_hi
            && !SW.QUANT_NO_GERBER
            && (sys.has("slam.gerber") || sys.has("slam.gerber_roman") || sys.has("slam.gerber_keycard"))
        {
            return bid(4, CLUBS, true, "Gerber: ace-asking 4♣ (slam-zone, no major)");
        }
        return bid(4, NOTRUMP, true, "Quantitative slam invite");
    }
    if hcp >= t.slam_lo {
        return bid(6, NOTRUMP, false, "Slam values, no major fit");
    }
    passb("Below invitational values, no 4cM")
}

fn legal(state: &AuctionState, b_: &Bid) -> Result<bool, String> {
    crate::bidder_base::is_legal_bid(Some(b_), state.seat, &state.bids)
}
const KEYERR: &str = "KeyError: None";
fn is_hs(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}
fn fit_of(e: &HandEval, s: Option<Suit>) -> i64 {
    match s {
        Some(x) if x < 4 => sl(e, x),
        _ => 0,
    }
}
fn tc(s: Option<Suit>) -> Result<char, String> {
    s.map(sc).ok_or_else(|| "AttributeError: 'NoneType' object has no attribute 'to_char'".to_string())
}
fn ogust(system: &BiddingSystem) -> &'static str {
    if system.has("resp.weak2.ogust") { "Ogust" } else { "feature ask" }
}
fn opp_seat(state: &AuctionState, s_: u8) -> bool {
    s_ != state.seat && s_ != seat_partner(state.seat)
}

pub fn _respond_to_weak_two(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or("AttributeError: 'NoneType' object has no attribute 'suit'")?;
    let suit = op.suit;
    let hcp = e.hcp;
    let fit = fit_of(e, suit);
    let opp_acted: Vec<&Bid> = state.bids.iter().filter(|(s_, b_)| opp_seat(state, *s_) && !b_.is_pass).map(|(_, b_)| b_).collect();
    let comp4 = SW.W2_RAISE4_COMP
        && !opp_acted.is_empty()
        && hcp <= 12
        && !state.bids.iter().any(|(s_, _)| *s_ == state.seat)
        && opp_acted.iter().all(|b_| b_.is_double || !(b_.suit.is_none() || b_.suit == Some(NOTRUMP)));
    if SW.P_W2_RAISE4 && (l0::_strong_club(system) || comp4) && fit >= 4 && hcp >= 8 && is_hs(suit) && !(SW.W2_ASK_GAME && hcp >= 15 && legal(state, &bid(2, NOTRUMP, false, ""))?)
    {
        let cand = bid(4, suit.unwrap(), false, &format!("4{}: four trumps opposite the weak two ({hcp} HCP)", tc(suit)?));
        if legal(state, &cand)? {
            return Ok(cand);
        }
    }
    if SW.W2_ASK_SHAPE
        && !l0::_strong_club(system)
        && fit >= 4
        && (11..=12).contains(&hcp)
        && (e.voids + e.singletons) >= 1
        && state.bids.iter().filter(|(s_, _)| opp_seat(state, *s_)).all(|(_, b_)| b_.is_pass)
    {
        let inquiry = ogust(system);
        return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry}), {fit} trumps and shortness")));
    }
    if fit >= 4 && hcp <= 12 {
        return Ok(bid(3, suit.unwrap(), false, "Preemptive raise: 4+ trumps"));
    }
    if fit == 3 && hcp <= 9 && !(SW.W2_RAISE_FLAT && e.distribution == [4, 3, 3, 3]) {
        return Ok(bid(3, suit.unwrap(), false, "Preemptive raise: 3 trumps, weak"));
    }
    let short_pts = if fit >= 3 { 3 * e.voids + 2 * e.singletons } else { 0 };
    if is_hs(suit) && fit >= 2 && hcp >= 16 && hcp + short_pts >= 18 {
        let inquiry = ogust(system);
        return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry}), slam interest: {hcp} HCP, {fit} trumps")));
    }
    if fit >= 2 && hcp >= 16 && !(SW.W2D_NO_4D && !is_hs(suit)) {
        if SW.W2_ASK_GAME
            && is_hs(suit)
            && (fit == 2 || (fit >= 4 && l0::_strong_club(system)))
            && legal(state, &bid(2, NOTRUMP, false, ""))?
        {
            let inquiry = ogust(system);
            return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry}), game values: {hcp} HCP, {fit} trumps")));
        }
        return Ok(bid(4, suit.unwrap(), false, "Game in major preempt"));
    }
    for m in [SPADES, HEARTS] {
        if Some(m) == suit || sl(e, m) < 5 || fit >= 3 {
            continue;
        }
        let lv = l0::_cheapest_level_over_auction(state, m)?;
        if SW.W2_NEW6 && hcp >= 13 && (sl(e, m) == 6 || (lv == 2 && sl(e, m) == 7)) {
            let cand = bid(lv, m, false, &format!("New suit over the weak two: six {} (forcing), {hcp} HCP", sc(m)));
            if lv <= 3 && legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if sl(e, m) >= 6 && hcp >= 13 {
            return Ok(bid(4, m, false, &format!("4{}: own six-card suit, {hcp} HCP", sc(m))));
        }
        if hcp >= (if SW.W2_RESP { 13 } else { 11 }) {
            let cand = bid(
                l0::_cheapest_level_over_auction(state, m)?,
                m,
                false,
                &format!("New suit over the weak two: 5+ {} (forcing)", sc(m)),
            );
            if cand.level <= 3 && legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if SW.W2_SINGLETON_PASS && fit <= 1 && hcp <= 16 {
        return Ok(passb(&format!("Pass the weak two: misfit ({fit} trump), {hcp} HCP")));
    }
    if hcp >= 14 && !e.is_balanced {
        let inquiry = ogust(system);
        return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry})")));
    }
    if hcp >= 15 && e.is_balanced {
        if SW.W2D_NO_4D && suit == Some(DIAMONDS) {
            return Ok(bid(2, NOTRUMP, true, "2NT inquiry (feature ask), balanced"));
        }
        if SW.W2_BAL_4M && is_hs(suit) && fit >= 3 {
            return Ok(bid(4, suit.unwrap(), false, &format!("4{}: {fit} trumps, balanced {hcp}", tc(suit)?)));
        }
        return Ok(bid(3, NOTRUMP, false, "3NT to play"));
    }
    if SW.W2_ASK_BAL3
        && (12..=14).contains(&hcp)
        && e.is_balanced
        && fit >= 3
        && state.bids.iter().filter(|(s_, _)| opp_seat(state, *s_)).all(|(_, b_)| b_.is_pass)
        && legal(state, &bid(2, NOTRUMP, false, ""))?
    {
        let inquiry = ogust(system);
        return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry}), balanced {hcp}, {fit} trumps")));
    }
    if SW.W2_ASK_BAL && hcp >= 13 && e.is_balanced && legal(state, &bid(2, NOTRUMP, false, ""))? {
        let inquiry = ogust(system);
        return Ok(bid(2, NOTRUMP, true, &format!("2NT inquiry ({inquiry}), balanced {hcp}")));
    }
    Ok(passb(""))
}

fn rank_of(s: Option<Suit>) -> Result<i64, String> {
    crate::bidder_base::bid_rank(s.ok_or(KEYERR)?)
}

pub fn _respond_to_preempt(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or("AttributeError: 'NoneType' object has no attribute 'suit'")?;
    let suit = op.suit;
    let fit = fit_of(e, suit);
    let hcp = e.hcp;
    if SW.PREEMPT_RESP && is_hs(suit) && fit >= 3 && hcp >= 17 && op.level == 3 {
        let aces: i64 = e.has_ace.iter().map(|&x| b(x)).sum();
        if aces + b(e.has_king[suit.unwrap() as usize]) >= 2 {
            let cand = bid(4, NOTRUMP, true, &format!("RKC for {} over partner's preempt ({hcp} HCP)", tc(suit)?));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if SW.PREEMPT_RAISE && op.level == 3 && fit >= 3 && (hcp >= 8 || fit >= 4) && !state.opp_overcalled {
        let cand = bid(4, suit.unwrap(), false, &format!("4{}: {fit}-card raise of the preempt", tc(suit)?));
        if legal(state, &cand)? && (is_hs(suit) || hcp < 16) {
            return Ok(cand);
        }
    }
    if ((fit >= 1 && hcp >= 16) || (SW.PREEMPT_RESP && hcp >= 15)) && is_hs(suit) {
        return Ok(bid(4, suit.unwrap(), false, "Game raise of preempt"));
    }
    if hcp >= 16 && (e.is_balanced || e.is_semi_balanced) {
        let all = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().filter(|&&s| Some(s) != suit).all(|&s| l0::_has_stopper(e, s));
        if all {
            return Ok(bid(3, NOTRUMP, false, "3NT after preempt: 16+ balanced, stoppers"));
        }
    }
    if hcp >= 17 {
        for m in [SPADES, HEARTS] {
            if Some(m) == suit {
                continue;
            }
            if sl(e, m) >= 6 {
                let level = if rank_of(Some(m))? > rank_of(suit)? { op.level } else { op.level + 1 };
                return Ok(bid(level, m, false, &format!("{level}{}: 17+ HCP, 6+ {}", sc(m), sc(m))));
            }
        }
    }
    if hcp >= 18 && (suit == Some(CLUBS) || suit == Some(DIAMONDS)) && fit >= 1 {
        return Ok(bid(5, suit.unwrap(), false, &format!("5{}: 18+ HCP, raise preempt to minor game", tc(suit)?)));
    }
    Ok(passb(""))
}

const NO_OP: &str = "AttributeError: 'NoneType' object has no attribute 'suit'";

pub fn _respond_to_minor(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or(NO_OP)?;
    let minor = op.suit;
    let hcp = e.hcp;
    let rho = !state.rho_bids.is_empty();
    let inverted = system.raw_rules.keys().any(|k| k.starts_with("resp.minor.inverted")) && !rho;
    let fit = fit_of(e, minor);
    if SW.RESP_1D_1NT11
        && minor == Some(DIAMONDS)
        && !l0::_strong_club(system)
        && !rho
        && (10..=11).contains(&hcp)
        && e.is_balanced
        && sl(e, HEARTS) < 4
        && sl(e, SPADES) < 4
    {
        return Ok(bid(1, NOTRUMP, false, &format!("1NT: {hcp} balanced, no four-card major")));
    }
    if inverted && fit >= 4 {
        let has_4cm = sl(e, HEARTS) >= 4 || sl(e, SPADES) >= 4;
        if !has_4cm {
            if hcp >= 10 {
                return Ok(bid(
                    2,
                    minor.unwrap(),
                    true,
                    &format!("Inverted minor raise (2{}): 10+ HCP, 4+ support, forcing", tc(minor)?),
                ));
            }
            if hcp <= 9 && fit >= 5 {
                return Ok(bid(
                    3,
                    minor.unwrap(),
                    true,
                    &format!("Inverted minor preempt (3{}): 0-9 HCP, 5+ support", tc(minor)?),
                ));
            }
        }
    }
    if hcp >= 6 {
        let (h_, s_) = (sl(e, HEARTS), sl(e, SPADES));
        if h_ >= 4 && h_ >= s_ && !(SW.RESP_55_SPADES && h_ == s_ && h_ >= 5) {
            return Ok(bid(1, HEARTS, false, "4+ hearts, response to minor"));
        }
        if sl(e, SPADES) >= 4 {
            return Ok(bid(1, SPADES, false, "4+ spades, response to minor"));
        }
    }
    if hcp == 5 && !rho {
        for m in [SPADES, HEARTS] {
            if sl(e, m) >= 5 && sh(e, m) >= 3 {
                return Ok(bid(1, m, false, &format!("1{}: 5 HCP but a good 5-card {}", sc(m), sc(m))));
            }
        }
    }
    if hcp <= 5 {
        return Ok(passb(""));
    }
    if minor == Some(CLUBS)
        && !rho
        && hcp <= 12
        && (sl(e, DIAMONDS) >= 6 || (sl(e, DIAMONDS) >= 5 && (e.singletons != 0 || e.voids != 0)))
        && sl(e, DIAMONDS) >= sl(e, CLUBS)
    {
        return Ok(bid(1, DIAMONDS, false, "1D: new suit, forcing (no 4-card major)"));
    }
    let mfit = fit_of(e, minor);
    if mfit >= 5 && !(rho && state.rho_bids.iter().any(|b_| !b_.is_pass)) {
        if (6..=9).contains(&hcp) {
            return Ok(bid(2, minor.unwrap(), false, &format!("2{}: raise, {mfit}-card support", tc(minor)?)));
        }
        if (10..=12).contains(&hcp) {
            return Ok(bid(3, minor.unwrap(), false, &format!("3{}: limit raise, {mfit}-card support", tc(minor)?)));
        }
    }
    if (6..=9).contains(&hcp) {
        return Ok(bid(1, NOTRUMP, false, "6-9 balanced, no 4cM, no minor fit"));
    }
    if 10 <= hcp && (e.singletons != 0 || e.voids != 0) && minor == Some(DIAMONDS) && sl(e, CLUBS) >= 5 && !rho {
        return Ok(bid(2, CLUBS, false, "2C: five+ clubs, unbalanced, 10+"));
    }
    if (10..=12).contains(&hcp) {
        return Ok(bid(2, NOTRUMP, false, "10-12 invitational"));
    }
    if SW.M_3NT_1516 && system.name == "TwoOverOne" && !rho {
        if (13..=14).contains(&hcp) {
            if minor == Some(DIAMONDS) && sl(e, CLUBS) >= 4 {
                return Ok(bid(2, CLUBS, false, &format!("2C: {hcp} HCP, game forcing")));
            }
        }
        if (15..=16).contains(&hcp) && e.is_balanced {
            return Ok(bid(3, NOTRUMP, false, &format!("3NT: balanced {hcp} (15-16)")));
        }
    }
    if (13..=15).contains(&hcp) {
        return Ok(bid(3, NOTRUMP, false, "13-15 game values"));
    }
    if (16..=17).contains(&hcp) {
        if minor != Some(e.longest_suit) {
            return Ok(bid(2, e.longest_suit, false, "Strong 2-over-1 forcing"));
        }
        return Ok(bid(3, NOTRUMP, false, "To play"));
    }
    if fit_of(e, minor) >= 5 {
        return Ok(bid(
            3,
            minor.unwrap(),
            true,
            &format!("3{}: 18+ HCP + 5-card support, strong raise / slam interest", tc(minor)?),
        ));
    }
    if minor != Some(e.longest_suit) && sl(e, e.longest_suit) >= 5 {
        return Ok(bid(2, e.longest_suit, true, &format!("Jump-shift 2{}: 18+ HCP, slam interest", sc(e.longest_suit))));
    }
    Ok(bid(3, NOTRUMP, false, "3NT: 18+ balanced; opener with extras may continue toward slam"))
}

pub fn _respond_to_major(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or(NO_OP)?;
    let major = op.suit;
    let hcp = e.hcp;
    let fit = fit_of(e, major);
    let bergen = system.raw_rules.keys().any(|k| k.starts_with("resp.major.bergen"));
    let maj_min = system.one_major_card_min;
    let rho = !state.rho_bids.is_empty();
    if maj_min <= 4 && major == Some(HEARTS) && sl(e, SPADES) >= 4 && sl(e, HEARTS) <= 4 && (6..=17).contains(&hcp) {
        return Ok(bid(
            1,
            SPADES,
            false,
            &format!("Acol up-the-line: 1♠ over 1♥ with 4+♠ ({hcp} HCP, finds 4-4 spade fit if opener has it)"),
        ));
    }
    if fit >= 4 {
        let mj = major.unwrap();
        let has_source_of_tricks = [CLUBS, DIAMONDS, HEARTS, SPADES].iter().any(|&ss| sl(e, ss) >= 5 && sh(e, ss) >= 5 && Some(ss) != major);
        if !has_source_of_tricks {
            for short in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                if short == mj {
                    continue;
                }
                if sl(e, short) <= 1 && (13..=15).contains(&hcp) {
                    let level = if rank_of(Some(short))? > rank_of(major)? { 3 } else { 4 };
                    return Ok(bid(level, short, true, &format!("Splinter raise: 4+ {}, shortness {}", sc(mj), sc(short))));
                }
            }
        }
        if hcp >= 13 && system.has("resp.major.jacoby_2nt") {
            return Ok(bid(2, NOTRUMP, true, "Jacoby 2NT: 4+ support, GF"));
        }
        if hcp >= 13 && [CLUBS, DIAMONDS, HEARTS, SPADES].iter().any(|&s| sl(e, s) >= 5 && sh(e, s) >= 5 && Some(s) != major) {
            for s in [CLUBS, DIAMONDS] {
                if sl(e, s) >= 5 && sh(e, s) >= 5 && Some(s) != major {
                    return Ok(bid(
                        2,
                        s,
                        true,
                        &format!("2-over-1 GF in 5+{} (slam try, 4+{} + source-of-tricks)", sc(s), sc(mj)),
                    ));
                }
            }
            if major == Some(SPADES) && sl(e, HEARTS) >= 5 && sh(e, HEARTS) >= 5 {
                return Ok(bid(2, HEARTS, true, "2-over-1 GF in 5+H (slam try, 4+S + source-of-tricks)"));
            }
        }
        if (hcp >= 17 || (hcp >= 15 && fit >= 5)) && e.voids == 0 {
            return Ok(bid(4, NOTRUMP, true, &format!("RKC: {hcp} HCP and {fit} trumps opposite an opening")));
        }
        if hcp >= 13 {
            return Ok(bid(4, mj, false, &format!("4+{} game raise (no Jacoby 2NT)", sc(mj))));
        }
        if bergen {
            if SW.BERGEN_LIMITS && hcp <= 9 && fit >= 4 && !state.rho_bids.iter().any(|b_| !b_.is_pass) && (e.voids >= 1 || fit >= 6 || (fit >= 5 && {
                let mut v = e.suit_lengths;
                v.sort();
                v[2] >= 5
            })) {
                return Ok(bid(4, mj, false, &format!("4{}: weak, {fit} trumps and shape", sc(mj))));
            }
            if SW.BERGEN_LIMITS && hcp <= 6 && (fit == 4 || fit == 5) && (e.distribution == [4, 3, 3, 3] || e.distribution == [5, 3, 3, 2]) {
                return Ok(bid(2, mj, false, &format!("2{}: flat {fit}-card raise, {hcp} HCP", sc(mj))));
            }
            let lo3c = if SW.BERGEN_OPENER { 8 } else { 10 };
            if SW.BERGEN_LIMITS && !l0::_strong_club(system) && (hcp == 7 || (hcp == 6 && fit >= 5)) {
                return Ok(bid(3, CLUBS, true, &format!("Bergen 3♣: constructive raise ({hcp} HCP, {fit} trumps)")));
            }
            let hi3c = if SW.BERGEN_OPENER { 10 } else { 11 };
            if lo3c <= hcp && hcp <= hi3c {
                return Ok(bid(3, CLUBS, true, &format!("Bergen 3♣: constructive raise ({lo3c}-{hi3c}, 4+ trumps)")));
            }
            if (if SW.BERGEN_OPENER { 11 } else { 12 }) <= hcp && hcp <= 13 {
                return Ok(bid(3, DIAMONDS, true, "Bergen 3♦: limit raise (4+ trumps)"));
            }
            if hcp < lo3c {
                return Ok(bid(3, mj, true, "Bergen 3M: weak preemptive raise (4+ trumps)"));
            }
        } else if (10..=12).contains(&hcp) {
            return Ok(bid(3, mj, false, "Limit raise (10-12)"));
        }
        if hcp <= 9 && fit >= 5 {
            return Ok(bid(4, mj, false, "Weak preemptive jump to game"));
        }
        if (6..=9).contains(&hcp) {
            return Ok(bid(2, mj, false, "Simple raise (6-9)"));
        }
    }

    if fit == 3 {
        let mj = major.unwrap();
        if (6..=9).contains(&hcp) {
            return Ok(bid(2, mj, false, "3-card simple raise"));
        }
        if (10..=13).contains(&hcp) && system.has("resp.major.2nt_three_card_raise") {
            return Ok(bid(2, NOTRUMP, true, "Precision: 2NT = 3-card limit raise (10-13)"));
        }
        if (11..=12).contains(&hcp)
            && e.is_balanced
            && !system.has("resp.major.jacoby_2nt")
            && !system.has("resp.major.2nt_three_card_raise")
            && !system.has("resp.major.2nt_natural_11_12")
        {
            return Ok(bid(2, NOTRUMP, false, &format!("Natural 2NT invite: 11-12 balanced + 3-card {} support", sc(mj))));
        }
        if hcp >= 12 && system.has("resp.major.forcing_1nt") {
            for side in [CLUBS, DIAMONDS] {
                if sl(e, side) >= 5 && Some(side) != major {
                    return Ok(bid(
                        2,
                        side,
                        true,
                        &format!("2/1 GF in 5+{} ({hcp} HCP, 3-card {} support — set trumps later)", sc(side), sc(mj)),
                    ));
                }
            }
            if major == Some(SPADES) && sl(e, HEARTS) >= 5 {
                return Ok(bid(2, HEARTS, true, &format!("2/1 GF in 5+♥ ({hcp} HCP, 3-card ♠ support — set trumps later)")));
            }
        }
        if (10..=12).contains(&hcp) && system.has("resp.major.forcing_1nt") {
            return Ok(bid(
                1,
                NOTRUMP,
                true,
                &format!("2/1 forcing 1NT response (10-12, 3-card {} support — continue with 3M next turn)", sc(mj)),
            ));
        }
        if (10..=12).contains(&hcp) && system.one_major_card_min <= 4 && !system.has("resp.major.forcing_1nt") {
            for side in [CLUBS, DIAMONDS] {
                if sl(e, side) >= 4 && Some(side) != major {
                    return Ok(bid(
                        2,
                        side,
                        true,
                        &format!("Acol natural 2{}: 4+ {}, {hcp} HCP, forcing 1 round", sc(side), sc(side)),
                    ));
                }
            }
        }
        if (10..=12).contains(&hcp) {
            return Ok(bid(3, mj, false, "3-card limit raise"));
        }
        if (13..=15).contains(&hcp) && e.is_balanced && system.has("resp.major.truscott_3nt") {
            return Ok(bid(3, NOTRUMP, true, "Truscott 3NT: 13-15 balanced, 3-card support"));
        }
    }

    if major == Some(HEARTS) && sl(e, SPADES) >= 4 && hcp >= 6 {
        return Ok(bid(1, SPADES, false, "1S response (4+ spades)"));
    }

    if hcp >= 13 {
        for s in [CLUBS, DIAMONDS] {
            if sl(e, s) >= 4 && Some(s) != major {
                return Ok(bid(2, s, true, "2-over-1 game forcing"));
            }
        }
        if major == Some(SPADES) && sl(e, HEARTS) >= 5 {
            return Ok(bid(2, HEARTS, true, "2-over-1 GF"));
        }
        if e.is_balanced && hcp >= 16 && SW.SLAM_STRONG_RESP && !rho {
            let s = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
            return Ok(bid(2, s, true, &format!("2-over-1 game forcing ({hcp} balanced, slam interest)")));
        }
        if e.is_balanced {
            return Ok(bid(3, NOTRUMP, false, "13-15 balanced, no fit"));
        }
        return Ok(bid(2, NOTRUMP, true, "Jacoby 2NT? No support — fallback"));
    }

    if !system.has("resp.major.forcing_1nt") && !l0::_strong_club(system) && hcp >= system.two_over_one_min_hcp {
        let mut side: Vec<Suit> = [DIAMONDS, CLUBS].into_iter().filter(|&x| sl(e, x) >= 5).collect();
        if major == Some(SPADES) && sl(e, HEARTS) >= 5 {
            side.push(HEARTS);
        }
        if !side.is_empty() {
            let key = |s_: Suit| (sl(e, s_), s_ == HEARTS);
            let mut x = side[0];
            for &s_ in &side[1..] {
                if key(s_) > key(x) {
                    x = s_;
                }
            }
            let cand = bid(2, x, false, &format!("Natural 2{}: {} {}, {hcp} HCP (forcing one round)", sc(x), sl(e, x), sc(x)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if SW.ACOL_1NT_RANGE
        && (10..=12).contains(&hcp)
        && system.one_major_card_min <= 4
        && !system.has("resp.major.forcing_1nt")
        && !state.bids.iter().any(|(s, _)| *s == state.seat)
    {
        let m = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
        if sl(e, m) >= 4 {
            let cand = bid(2, m, false, &format!("Natural 2{}: {} {}, {hcp} HCP (too strong for Acol's 1NT)", sc(m), sl(e, m), sc(m)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if (6..=12).contains(&hcp) {
        return Ok(bid(1, NOTRUMP, true, "1NT semi-forcing"));
    }
    Ok(passb(""))
}

fn nonpass(v: &[Bid]) -> Vec<&Bid> {
    v.iter().filter(|b_| !b_.is_pass).collect()
}
fn suit_in(s: Option<Suit>, set: &[Suit]) -> bool {
    s.is_some_and(|x| set.contains(&x))
}

pub fn _p1c1d_nt_rebid(state: &AuctionState, e: &HandEval, p_last: &Bid) -> Result<Option<Bid>, String> {
    if !SW.P1C1D_NT_READ || !l0::_is_call(p_last, 1, NOTRUMP) {
        return Ok(None);
    }
    let mine = nonpass(&state.my_bids);
    let his = nonpass(&state.partner_bids);
    if mine.len() != 2
        || his.len() != 2
        || !l0::_is_call(mine[0], 1, CLUBS)
        || !l0::_is_call(his[0], 1, DIAMONDS)
        || mine[1].level != 1
        || !suit_in(mine[1].suit, &[HEARTS, SPADES])
        || state.opener_seat != Some(state.seat)
        || state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b_| !b_.is_pass)
    {
        return Ok(None);
    }
    let m = mine[1].suit.unwrap();
    let tag = format!("1C-1D-1{}-1NT (partner 0-7)", sc(m));
    if sl(e, m) >= 6 {
        return Ok(Some(bid(2, m, false, &format!("{tag}: six-card {}", sc(m)))));
    }
    if e.hcp >= 18 {
        let side: Vec<Suit> = [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().filter(|&s_| s_ != m && sl(e, s_) >= 4).collect();
        if !side.is_empty() {
            let key = |x: Suit| (sl(e, x), -crate::bidder_base::bid_rank(x).unwrap());
            let mut s_ = side[0];
            for &x in &side[1..] {
                if key(x) > key(s_) {
                    s_ = x;
                }
            }
            let c = bid(2, s_, false, &format!("{tag}: four+ {}, {} HCP", sc(s_), e.hcp));
            if legal(state, &c)? {
                return Ok(Some(c));
            }
        }
    }
    if e.hcp >= 20 {
        return Ok(Some(bid(2, NOTRUMP, false, &format!("{tag}: {} HCP, invite", e.hcp))));
    }
    Ok(Some(passb(&format!("{tag}: pass, {} HCP opposite a negative", e.hcp))))
}

pub fn _precision_2c_rebid(_state: &AuctionState, e: &HandEval, p_last: &Bid) -> Bid {
    let hcp = e.hcp;
    if p_last.level == 2 && p_last.suit == Some(DIAMONDS) {
        if sl(e, SPADES) >= 4 {
            return bid(2, SPADES, false, "Precision 2C-2D: 4+ spades");
        }
        if sl(e, HEARTS) >= 4 {
            return bid(2, HEARTS, false, "Precision 2C-2D: 4+ hearts");
        }
        if (13..=15).contains(&hcp) {
            return bid(2, NOTRUMP, false, "Precision 2C-2D: max no major");
        }
        return bid(3, CLUBS, false, "Precision 2C-2D: min no major");
    }
    if p_last.level == 2 && suit_in(p_last.suit, &[HEARTS, SPADES]) {
        let major = p_last.suit.unwrap();
        if sl(e, major) >= 3 {
            if hcp >= 14 {
                return bid(4, major, false, &format!("Precision 2C-2{}: max raise", sc(major)));
            }
            return bid(3, major, false, &format!("Precision 2C-2{}: simple raise", sc(major)));
        }
        if hcp <= 12 {
            return bid(3, CLUBS, false, &format!("Precision 2C-2{}: rebid clubs (min)", sc(major)));
        }
        return bid(2, NOTRUMP, false, &format!("Precision 2C-2{}: balanced extras", sc(major)));
    }
    if p_last.level == 2 && p_last.suit == Some(NOTRUMP) {
        if hcp >= 14 {
            return bid(3, NOTRUMP, false, "Precision 2C-2NT: accept invite");
        }
        return bid(3, CLUBS, false, "Precision 2C-2NT: decline invite");
    }
    passb("")
}

pub fn _precision_2d_rebid(_state: &AuctionState, e: &HandEval, p_last: &Bid) -> Bid {
    let hcp = e.hcp;
    let cl = sl(e, CLUBS);
    let is_max = hcp >= 13;
    if p_last.level == 2 && p_last.suit == Some(NOTRUMP) {
        if is_max && cl >= 4 {
            return bid(4, CLUBS, true, &format!("2D-2NT-4C: max {hcp} HCP, {cl} clubs side"));
        }
        if !is_max && cl >= 4 {
            return bid(3, CLUBS, true, &format!("2D-2NT-3C: min {hcp} HCP, {cl} clubs side"));
        }
        if is_max {
            return bid(3, NOTRUMP, true, &format!("2D-2NT-3NT: max {hcp} HCP, no long side"));
        }
        return bid(3, DIAMONDS, true, &format!("2D-2NT-3D: min {hcp} HCP, no long side"));
    }
    if p_last.level == 3 && suit_in(p_last.suit, &[HEARTS, SPADES]) {
        let major = p_last.suit.unwrap();
        if is_max && sl(e, major) >= 3 {
            return bid(4, major, false, &format!("Accept invite: max + {} {}", sl(e, major), sc(major)));
        }
        return passb(&format!("Decline invite: min, {} {}", sl(e, major), sc(major)));
    }
    if p_last.level == 2 && suit_in(p_last.suit, &[HEARTS, SPADES]) {
        return passb("Partner signed off in major fit");
    }
    if p_last.level == 4 && suit_in(p_last.suit, &[HEARTS, SPADES]) {
        return passb("Partner placed the contract at game");
    }
    passb("")
}

pub fn _xfer_4c_4m(state: &AuctionState, e: &HandEval, system: NtSys) -> Result<Option<Bid>, String> {
    if !SW.XFER_4C_4M || !l0::_nt_transfers(system, "1NT") {
        return Ok(None);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    let pd = seat_partner(state.seat);
    if op.level != 1 || op.suit != Some(NOTRUMP) || state.opener_seat != Some(pd) {
        return Ok(None);
    }
    if state.bids.iter().any(|(s_, b_)| opp_seat(state, *s_) && !b_.is_pass) {
        return Ok(None);
    }
    let mine = nonpass(&state.my_bids);
    let pb = nonpass(&state.partner_bids);
    if mine.is_empty()
        || !l0::_is_call(mine[0], 2, DIAMONDS)
        || pb.len() < 3
        || !(l0::_is_call(pb[1], 2, HEARTS) || l0::_is_call(pb[1], 3, HEARTS))
        || !l0::_is_call(pb[pb.len() - 1], 4, CLUBS)
        || mine.iter().any(|b_| b_.suit == Some(CLUBS))
        || sl(e, HEARTS) < 5
    {
        return Ok(None);
    }
    let c = bid(4, HEARTS, false, "4H: partner's 4C is a cue-bid after my heart transfer; sign off");
    Ok(if legal(state, &c)? { Some(c) } else { None })
}

pub fn _stayman_2nt_game(
    state: &AuctionState,
    e: &HandEval,
    system: Option<&BiddingSystem>,
    nt_after_2c: bool,
    nt_after_1c: bool,
) -> Result<Option<Bid>, String> {
    if !SW.STAYMAN_2NT_GAME || nt_after_2c || nt_after_1c {
        return Ok(None);
    }
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 2 || op.suit != Some(NOTRUMP) || state.opener_seat != Some(seat_partner(state.seat)) {
        return Ok(None);
    }
    let mine = nonpass(&state.my_bids);
    let pb = nonpass(&state.partner_bids);
    if mine.len() != 1
        || !l0::_is_call(mine[0], 3, CLUBS)
        || pb.len() != 2
        || pb[1].level != 3
        || !suit_in(pb[1].suit, &l0::S2_MAJORS)
    {
        return Ok(None);
    }
    if state.bids.iter().any(|(s_, b_)| opp_seat(state, *s_) && !b_.is_pass) {
        return Ok(None);
    }
    let nt_min = system.map_or(20, |s| s.two_nt_min_hcp);
    if e.hcp + nt_min < 24 {
        return Ok(None);
    }
    let m = pb[1].suit.unwrap();
    let c = if sl(e, m) >= 4 {
        bid(4, m, false, &format!("4{}: four-card fit after Stayman over 2NT ({} HCP)", sc(m), e.hcp))
    } else {
        bid(3, NOTRUMP, false, &format!("3NT: game after Stayman over 2NT, no {} fit ({} HCP)", sc(m), e.hcp))
    };
    Ok(if legal(state, &c)? { Some(c) } else { None })
}

pub fn _xfer_2nt_sa(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Option<Bid> {
    if !(SW.XFER_2NT_OPEN || SW.XFER_2NT_RESP || SW.XFER_SUPERACC) || !l0::_strong_club(system) {
        return None;
    }
    let (me, pa) = (state.seat, seat_partner(state.seat));
    let calls: Vec<&(u8, Bid)> = state.bids.iter().filter(|(_, b_)| !b_.is_pass).collect();
    if calls.is_empty() || calls.iter().any(|(s_, b_)| (*s_ != me && *s_ != pa) || b_.is_double || b_.is_redouble) {
        return None;
    }
    let (s0, b0) = (calls[0].0, &calls[0].1);
    if !(b0.level == 1 && b0.suit == Some(NOTRUMP)) || calls.len() < 2 {
        return None;
    }
    let b1 = &calls[1].1;
    if calls[1].0 == s0 || b1.level != 2 || !suit_in(b1.suit, &[DIAMONDS, HEARTS]) {
        return None;
    }
    let m = if b1.suit == Some(DIAMONDS) { HEARTS } else { SPADES };
    let rest: Vec<&Bid> = calls[2..].iter().map(|(_, b_)| b_).collect();
    let lm = sl(e, m);
    if me == s0 && rest.is_empty() && SW.XFER_SUPERACC {
        if (lm >= 4 && e.hcp >= 15) || (lm >= 5 && e.hcp >= 14) {
            return Some(bid(3, m, true, &format!("Super-accept: {lm} {}, {} HCP", sc(m), e.hcp)));
        }
        if lm == 3 && e.hcp >= 15 && e.controls >= 6 {
            return Some(bid(
                2,
                NOTRUMP,
                true,
                &format!("Super-accept 2NT: three {}, maximum ({} HCP, {} controls)", sc(m), e.hcp, e.controls),
            ));
        }
        return None;
    }
    if rest.is_empty() || !(rest[0].level == 2 && rest[0].suit == Some(NOTRUMP)) {
        return None;
    }
    if me != s0 && rest.len() == 1 && SW.XFER_2NT_RESP {
        return Some(bid(3, b1.suit.unwrap(), true, &format!("Re-transfer: partner's 2NT super-accepts {} (three, maximum)", sc(m))));
    }
    if me == s0 && rest.len() == 2 && SW.XFER_2NT_OPEN && rest[1].level == 3 && rest[1].suit == b1.suit {
        return Some(bid(3, m, false, &format!("Complete the re-transfer: 3{}", sc(m))));
    }
    if me != s0
        && rest.len() == 3
        && SW.XFER_2NT_RESP
        && rest[1].level == 3
        && rest[1].suit == b1.suit
        && rest[2].level == 3
        && rest[2].suit == Some(m)
    {
        if e.hcp >= 15 {
            return Some(bid(4, NOTRUMP, true, &format!("RKC after the 2NT super-accept ({} HCP)", e.hcp)));
        }
        if e.hcp >= 10 {
            return Some(bid(4, m, false, &format!("4{}: game opposite the super-accept ({} HCP)", sc(m), e.hcp)));
        }
        return Some(passb(&format!("Pass 3{}: {} HCP opposite the super-accept", sc(m), e.hcp)));
    }
    None
}

pub fn _stayman_3s_slam_try(state: &AuctionState, e: &HandEval, op: &Bid, p_last: &Bid) -> Option<Bid> {
    if !SW.STAYMAN_3S_CUE || op.suit != Some(NOTRUMP) || !(op.level == 1 || op.level == 2) {
        return None;
    }
    let pb = nonpass(&state.partner_bids);
    let mb = nonpass(&state.my_bids);
    if pb.len() != 2
        || mb.len() != 2
        || state.opp_overcalled
        || state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b_| !b_.is_pass)
    {
        return None;
    }
    if !(l0::_is_call(pb[0], op.level + 1, CLUBS)
        && l0::_is_call(mb[1], op.level + 1, HEARTS)
        && l0::_is_call(p_last, 3, SPADES)
        && sl(e, HEARTS) >= 4)
    {
        return None;
    }
    if e.has_ace[CLUBS as usize] {
        return Some(bid(4, CLUBS, true, "4C: cue-bid, partner's 3S agrees hearts (slam try)"));
    }
    Some(bid(4, HEARTS, false, "4H: partner's 3S agrees hearts; no club ace to show"))
}

pub fn _jacoby_3m_cont(state: &AuctionState, e: &HandEval, op: &Bid, p_last: &Bid, system: &BiddingSystem) -> Option<Bid> {
    if !SW.JACOBY_3M_OPENER || op.level != 1 || !suit_in(op.suit, &[HEARTS, SPADES]) {
        return None;
    }
    if !(system.has("resp.major.jacoby_2nt") && !system.has("resp.major.2nt_three_card_raise")) {
        return None;
    }
    let m = op.suit.unwrap();
    let pb = nonpass(&state.partner_bids);
    let mb = nonpass(&state.my_bids);
    if pb.len() != 2 || mb.len() != 2 || !l0::_jacoby_uncontested(state) || l0::_partner_is_passed_hand(state) {
        return None;
    }
    let short = mb[1];
    if !(l0::_is_call(pb[0], 2, NOTRUMP)
        && l0::_is_call(p_last, 3, m)
        && short.level == 3
        && short.suit.is_some()
        && !suit_in(short.suit, &[m, NOTRUMP])
        && !short.is_double
        && !short.is_redouble)
    {
        return None;
    }
    if e.losers <= 6 {
        let mut order: Vec<Suit> = if m == HEARTS { vec![SPADES] } else { vec![] };
        order.extend([CLUBS, DIAMONDS, HEARTS]);
        for s_ in order {
            if s_ == m || Some(s_) == short.suit {
                continue;
            }
            if e.has_ace[s_ as usize] || e.has_king[s_ as usize] {
                let lvl = if s_ == SPADES { 3 } else { 4 };
                return Some(bid(
                    lvl,
                    s_,
                    true,
                    &format!("{lvl}{}: cue-bid, partner's 3{} is a slam try after my shortness ({} losers)", sc(s_), sc(m), e.losers),
                ));
            }
        }
    }
    Some(bid(4, m, false, &format!("4{}: partner's 3{} is forcing; no slam interest ({} losers)", sc(m), sc(m), e.losers)))
}

pub fn _minor_3m_seq(state: &AuctionState, opener_side: bool, system: Option<&BiddingSystem>) -> Option<(Suit, Suit)> {
    if !l0::_jacoby_uncontested(state) {
        return None;
    }
    let mine = nonpass(&state.my_bids);
    let his = nonpass(&state.partner_bids);
    let (o, r) = if opener_side { (mine, his) } else { (his, mine) };
    if o.len() < 2 || r.len() < 2 {
        return None;
    }
    let m = o[0].suit;
    if m == Some(CLUBS) && system.map_or("2C", |s| s.strong_open_call.as_str()) == "1C" {
        return None;
    }
    if !(o[0].level == 1
        && suit_in(m, &[CLUBS, DIAMONDS])
        && r[0].level == 1
        && suit_in(r[0].suit, &[HEARTS, SPADES])
        && l0::_is_call(o[1], 2, m.unwrap())
        && l0::_is_call(r[1], 3, m.unwrap()))
    {
        return None;
    }
    Some((m.unwrap(), r[0].suit.unwrap()))
}

pub fn _weak_two_2nt_rebid(_state: &AuctionState, e: &HandEval, op: &Bid, system: &BiddingSystem) -> Result<Bid, String> {
    let hcp = e.hcp;
    let suit = op.suit;
    let suit_hcp = match suit {
        Some(x) if x < 4 => sh(e, x),
        _ => 0,
    };
    let good_suit = suit_hcp >= 6;
    let solid_aks = suit_hcp >= 9;
    if system.has("resp.weak2.ogust") {
        if solid_aks {
            return Ok(bid(3, NOTRUMP, true, &format!("Ogust: AKQ solid in {}", tc(suit)?)));
        }
        if hcp <= 8 && !good_suit {
            return Ok(bid(3, CLUBS, true, "Ogust: bad hand, bad suit (6-8 HCP)"));
        }
        if hcp <= 8 && good_suit {
            return Ok(bid(3, DIAMONDS, true, "Ogust: bad hand, good suit (6-8 HCP)"));
        }
        if hcp >= 9 && !good_suit {
            return Ok(bid(3, HEARTS, true, "Ogust: good hand, bad suit (9-11 HCP)"));
        }
        return Ok(bid(3, SPADES, true, "Ogust: good hand, good suit (9-11 HCP)"));
    }
    if hcp >= 9 {
        for side in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if Some(side) == suit {
                continue;
            }
            let (sh_, sl_) = (sh(e, side), sl(e, side));
            if (sh_ >= 4 && sl_ >= 1) || (sh_ >= 3 && sl_ >= 2) {
                return Ok(bid(3, side, true, &format!("Feature in {} (Ax/Kxx)", sc(side))));
            }
        }
    }
    let t = tc(suit)?;
    Ok(bid(3, suit.unwrap(), false, &format!("No feature / minimum, rebid {t}")))
}

fn bido(level: i64, suit: Option<Suit>, alert: bool, why: &str) -> Bid {
    Bid { level, suit, alert, explanation: why.to_string(), ..Default::default() }
}

const FIVE_SPADES_1C1H: &str = "1C-1H-1S: five+ spades";

pub fn _prec_1c_resp2(state: &AuctionState, e: &HandEval) -> Result<Option<Bid>, String> {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if op.level != 1
        || op.suit != Some(CLUBS)
        || state.opener_seat != Some(seat_partner(state.seat))
        || state.my_bids.len() != 1
        || state.partner_bids.len() != 2
        || state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b_| !b_.is_pass)
    {
        return Ok(None);
    }
    let (a, r) = (&state.my_bids[0], &state.partner_bids[1]);
    if a.is_pass || a.is_double || a.is_redouble || a.suit.is_none() {
        return Ok(None);
    }
    let asuit = a.suit.unwrap();
    if ![(1, HEARTS), (1, SPADES), (1, NOTRUMP), (2, CLUBS), (2, DIAMONDS)].contains(&(a.level, asuit)) {
        return Ok(None);
    }
    if r.is_pass || r.is_double || r.is_redouble || r.suit.is_none() {
        return Ok(None);
    }
    let rsuit = r.suit.unwrap();
    if r.level != 2 || rsuit == NOTRUMP {
        return Ok(None);
    }
    let bal = asuit == NOTRUMP;
    let tag = format!(
        "Precision 1C-{}{}-2{}",
        a.level,
        if asuit != NOTRUMP { sc(asuit).to_string() } else { "NT".to_string() },
        sc(rsuit)
    );
    let ok = |b_: Bid| -> Result<Option<Bid>, String> { Ok(if legal(state, &b_)? { Some(b_) } else { None }) };

    if !bal && rsuit == asuit {
        if sl(e, asuit) >= 6 {
            return ok(bid(3, asuit, false, &format!("{tag}: six-card suit")));
        }
        return ok(bid(2, NOTRUMP, false, &format!("{tag}: five-card suit, waiting")));
    }
    let is_major = rsuit == HEARTS || rsuit == SPADES;
    let mut need = if bal || a.level == 1 || !is_major { 3 } else { 4 };
    if bal && rsuit == SPADES && r.explanation != FIVE_SPADES_1C1H {
        need = 4;
    }
    if is_major && sl(e, rsuit) >= need {
        let lvl = if bal && rsuit == SPADES && e.hcp <= 11 { 4 } else { 3 };
        return ok(bid(lvl, rsuit, false, &format!("{tag}: support, trumps agreed")));
    }
    for m in [HEARTS, SPADES] {
        if m != asuit && m != rsuit && sl(e, m) >= 4 {
            let b_ = ok(bid(2, m, false, &format!("{tag}: four {}", sc(m))))?;
            if b_.is_some() {
                return Ok(b_);
            }
        }
    }
    if !is_major && sl(e, rsuit) >= 3 {
        return ok(bid(3, rsuit, false, &format!("{tag}: support, trumps agreed")));
    }
    if !bal && sl(e, asuit) >= 6 {
        for lvl in [2, 3] {
            let b_ = ok(bid(lvl, asuit, false, &format!("{tag}: six-card suit")))?;
            if b_.is_some() {
                return Ok(b_);
            }
        }
    }
    if !bal {
        for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
            if s != asuit && s != rsuit && sl(e, s) >= 4 {
                for lvl in [2, 3] {
                    let b_ = ok(bid(lvl, s, false, &format!("{tag}: second suit")))?;
                    if b_.is_some() {
                        return Ok(b_);
                    }
                }
            }
        }
    }
    ok(bid(2, NOTRUMP, false, &format!("{tag}: no fit, waiting")))
}

pub fn _prec_1c1d_resp2(state: &AuctionState, e: &HandEval) -> Result<Option<Bid>, String> {
    let Some(op) = state.opening_bid.as_ref() else { return Ok(None) };
    if !SW.P1C1D_CONT
        || op.level != 1
        || op.suit != Some(CLUBS)
        || state.opener_seat != Some(seat_partner(state.seat))
        || state.my_bids.len() != 1
        || state.partner_bids.len() != 2
        || state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b_| !b_.is_pass)
    {
        return Ok(None);
    }
    let (a, r) = (&state.my_bids[0], &state.partner_bids[1]);
    if !(a.level == 1 && a.suit == Some(DIAMONDS)) {
        return Ok(None);
    }
    if r.level == 1 && suit_in(r.suit, &[HEARTS, SPADES]) && !r.alert && !r.is_double && !r.is_redouble {
        let rs = r.suit.unwrap();
        let tag = format!("Precision 1C-1D-1{}", sc(rs));
        if sl(e, rs) >= 4 {
            return Ok(Some(bid(if e.hcp >= 7 { 3 } else { 2 }, rs, false, &format!("{tag}: four-card support"))));
        }
        if rs == HEARTS && sl(e, SPADES) >= 4 {
            return Ok(Some(bid(1, SPADES, false, &format!("{tag}: four spades"))));
        }
        for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if x != rs && sl(e, x) >= 6 && e.hcp >= 5 {
                let c = bid(2, x, false, &format!("{tag}: six-card {}", sc(x)));
                if legal(state, &c)? {
                    return Ok(Some(c));
                }
            }
        }
        if SW.P1C1D_1S_NT && SW.P1C1D_NT_READ && rs == SPADES && e.hcp <= 5 && sl(e, SPADES) <= 3 {
            return Ok(Some(bid(1, NOTRUMP, false, &format!("{tag}: 1NT, 0-5 HCP and no four spades (1S is forcing)"))));
        }
        return Ok(None);
    }
    if r.is_pass || r.is_double || r.is_redouble || r.level != 2 || !suit_in(r.suit, &[CLUBS, DIAMONDS]) || r.alert {
        return Ok(None);
    }
    let rs = r.suit.unwrap();
    if e.hcp <= 3 {
        return Ok(Some(passb(&format!("Precision 1C-1D-2{}: nothing to add", sc(rs)))));
    }
    if sl(e, rs) <= 1 && [CLUBS, DIAMONDS].iter().any(|&m| sl(e, m) >= 6) {
        return Ok(Some(passb(&format!("Precision 1C-1D-2{}: misfit, long minor", sc(rs)))));
    }
    let tag = format!("Precision 1C-1D-2{}", sc(rs));
    if sl(e, rs) >= 4 && e.hcp <= 5 && ![HEARTS, SPADES].iter().any(|&m| sl(e, m) >= 5) {
        return Ok(Some(passb(&format!("{tag}: support, nothing else (T93.K5.J87.T9862)"))));
    }
    if rs == DIAMONDS {
        for m in [SPADES, HEARTS] {
            if sl(e, m) >= 4 {
                return Ok(Some(bid(2, m, false, &format!("{tag}: four {}", sc(m)))));
            }
        }
        if e.is_balanced || e.is_semi_balanced {
            return Ok(Some(bid(2, NOTRUMP, false, &format!("{tag}: balanced, no major"))));
        }
        return Ok(None);
    }
    for m in [SPADES, HEARTS] {
        if sl(e, m) >= 5 {
            return Ok(Some(bid(2, m, false, &format!("{tag}: five {}", sc(m)))));
        }
    }
    Ok(Some(bid(2, DIAMONDS, false, &format!("{tag}: waiting"))))
}

pub fn _precision_2d_relay_followup(_state: &AuctionState, e: &HandEval, p_last: &Bid) -> Bid {
    let sp = sl(e, SPADES);
    let hr = sl(e, HEARTS);
    let hcp = e.hcp;
    if p_last.level == 4 && p_last.suit == Some(CLUBS) {
        if sp >= 4 {
            return bid(4, SPADES, false, &format!("After max-club show: {sp} spades"));
        }
        if hr >= 4 {
            return bid(4, HEARTS, false, &format!("After max-club show: {hr} hearts"));
        }
        if sp >= 3 && sp >= hr {
            return bid(4, SPADES, false, &format!("After max-club show: {sp} spades (4-3 fit)"));
        }
        if hr >= 3 {
            return bid(4, HEARTS, false, &format!("After max-club show: {hr} hearts (4-3 fit)"));
        }
        return passb("No major fit; pass opener's 4C");
    }
    if p_last.level == 3 && p_last.suit == Some(NOTRUMP) {
        return passb("Accept opener's 3NT (max balanced)");
    }
    if p_last.level == 3 && suit_in(p_last.suit, &[HEARTS, SPADES]) {
        let major = p_last.suit.unwrap();
        if sl(e, major) >= 3 && hcp >= 14 {
            return bid(4, major, false, &format!("Game in {}: {hcp} HCP + fit", sc(major)));
        }
        return passb(&format!("Pass opener's 3{} (min)", sc(major)));
    }
    if p_last.level == 3 && suit_in(p_last.suit, &[CLUBS, DIAMONDS]) {
        if SW.P2D_GAME_LONG {
            let m = if hr > sp { HEARTS } else { SPADES };
            if (sl(e, m) >= 4 && hcp >= 12) || sl(e, m) >= 6 {
                return bid(4, m, false, &format!("Game in {}: {hcp} HCP + {} {}", sc(m), sl(e, m), sc(m)));
            }
            if hr > sp && hr >= 3 {
                return bid(3, HEARTS, false, &format!("Suggest heart game: {hr} hearts"));
            }
        }
        if sp >= 4 && hcp >= 14 {
            return bid(4, SPADES, false, &format!("Game in spades: {hcp} HCP + {sp} spades"));
        }
        if hr >= 4 && hcp >= 14 {
            return bid(4, HEARTS, false, &format!("Game in hearts: {hcp} HCP + {hr} hearts"));
        }
        if sp >= 3 {
            return bid(3, SPADES, false, &format!("Suggest spade game: {sp} spades"));
        }
        if hr >= 3 {
            return bid(3, HEARTS, false, &format!("Suggest heart game: {hr} hearts"));
        }
        return passb("No major fit, no game");
    }
    passb("No clear action after 2D relay")
}

pub fn _nmf_responder_rebid(e: &HandEval, opener_rebid: &Bid, my_major: Option<Suit>) -> Bid {
    let hcp = e.hcp;
    let other_major = if my_major == Some(HEARTS) { SPADES } else { HEARTS };
    if opener_rebid.suit == my_major {
        if opener_rebid.level == 3 {
            return bido(4, my_major, false, "NMF: max+fit → game");
        }
        if hcp >= 13 {
            return bido(4, my_major, false, "NMF accept: 13+ HCP");
        }
        return bido(3, my_major, false, "NMF inv: 11-12, 5+ in major, opener min");
    }
    if opener_rebid.suit == Some(other_major) && opener_rebid.level == 2 {
        if sl(e, other_major) >= 4 {
            return bid(4, other_major, false, &format!("NMF: 4-4 fit in {}", sc(other_major)));
        }
        if hcp >= 12 {
            return bid(3, NOTRUMP, false, "NMF: no fit, game values");
        }
        return bid(2, NOTRUMP, false, "NMF: no fit, invitational");
    }
    if opener_rebid.suit == Some(NOTRUMP) {
        if opener_rebid.level == 2 {
            if hcp >= 12 {
                return bid(3, NOTRUMP, false, "NMF: no fit, game values");
            }
            return passb("");
        }
        return passb("");
    }
    passb("")
}

pub fn py_g(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if !x.is_finite() {
        return if x.is_nan() { "nan".into() } else if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    let s = format!("{:.5e}", x);
    let (mant, exp) = s.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let trim = |t: String| -> String {
        if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
    };
    if exp < -4 || exp >= 6 {
        let m = trim(mant.to_string());
        return format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    trim(format!("{:.*}", (5 - exp) as usize, x))
}

pub fn _multi_landy_overcall(e: &HandEval, adj: i64) -> Option<Bid> {
    let hcp = e.hcp + adj;
    let (sp, hr) = (sl(e, SPADES), sl(e, HEARTS));
    let mn = sl(e, CLUBS).max(sl(e, DIAMONDS));
    if sp >= 5 && hr >= 5 && (6..=15).contains(&hcp) {
        return Some(bid(2, CLUBS, true, &format!("Multi-Landy 2C: both majors {sp}-{hr}")));
    }
    if sp.min(hr) >= 4 && sp.max(hr) >= 5 && (9..=15).contains(&hcp) {
        return Some(bid(2, CLUBS, true, &format!("Multi-Landy 2C: both majors {sp}-{hr}")));
    }
    for m in [SPADES, HEARTS] {
        let other = if m == SPADES { HEARTS } else { SPADES };
        if sl(e, m) >= 6 && sl(e, other) <= 3 && (8..=16).contains(&hcp) {
            return Some(bid(2, DIAMONDS, true, &format!("Multi-Landy 2D: one six-card major ({})", sc(m))));
        }
    }
    for m in [SPADES, HEARTS] {
        let other = if m == SPADES { HEARTS } else { SPADES };
        if sl(e, m) == 5 && sl(e, other) <= 3 && ((mn >= 5 && hcp >= 8) || (mn == 4 && hcp >= 11)) && hcp <= 15 {
            return Some(bid(2, m, true, &format!("Multi-Landy 2{}: five {} and a {mn}-card minor", sc(m), sc(m))));
        }
    }
    if sl(e, CLUBS) >= 5 && sl(e, DIAMONDS) >= 5 && (10..=15).contains(&hcp) {
        return Some(bid(2, NOTRUMP, true, "Multi-Landy 2NT: both minors"));
    }
    None
}

pub fn _overcall_strong_1c(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let hcp = e.hcp;
    let (hl, sp) = (sl(e, HEARTS), sl(e, SPADES));
    let sq = sh(e, SPADES);
    let spade_ovc = (sp == 5 && sq >= 5) || (sp >= 6 && sq >= 2);
    if hl >= 4 && sp >= 4 && (hl >= sp || !spade_ovc) && hcp >= 8 {
        return Ok(double(&format!("X of their strong 1C: both majors, overcall ({hcp} HCP)")));
    }
    if hcp >= 15 {
        return Ok(passb(&format!("{hcp} HCP: pass their strong 1C, come in later")));
    }
    let order = [SPADES, HEARTS, DIAMONDS, CLUBS];
    let mut s_ = order[0];
    for &x in &order[1..] {
        if sl(e, x) > sl(e, s_) {
            s_ = x;
        }
    }
    let (n, q) = (sl(e, s_), sh(e, s_));
    let cheap = l0::_cheapest_level_over_auction(state, s_)?;
    let lvl;
    if n >= 7 && hcp <= 10 && q >= 3 {
        lvl = 3;
    } else if n >= 7 && hcp > 10 && (s_ == HEARTS || s_ == SPADES) {
        lvl = 4;
    } else if n == 6 && (6..=8).contains(&hcp) && q >= 4 && (hcp == 8 || s_ == HEARTS || s_ == SPADES) {
        lvl = cheap + 1;
    } else if (8..=14).contains(&hcp) && ((n == 5 && q >= 5) || (n >= 6 && q >= 2)) && !(SW.S1C_CLUBS6 && s_ == CLUBS && n == 5) {
        lvl = cheap;
    } else {
        return Ok(passb(&format!("{hcp} HCP, {n}-card {}: pass their strong 1C", sc(s_))));
    }
    let cand = bid(lvl, s_, false, &format!("{lvl}{}: natural overcall of their strong 1C ({n} cards, {hcp} HCP)", sc(s_)));
    Ok(if legal(state, &cand)? { cand } else { passb("") })
}

pub fn _advance_new_suit_or_nt(
    state: &AuctionState,
    e: &HandEval,
    min_level: &dyn Fn(Suit) -> Result<i64, String>,
    exclude: &[Suit],
) -> Result<Option<Bid>, String> {
    let hcp = e.hcp;
    if hcp < 8 || !state.my_bids.is_empty() {
        return Ok(None);
    }
    let mut opps: Vec<Suit> = state.suit_bid_by_opps.clone();
    opps.sort();
    opps.dedup();
    let stopped = opps.iter().all(|&s| l0::_has_stopper(e, s));
    let mut order = [SPADES, HEARTS, DIAMONDS, CLUBS];
    order.sort_by_key(|&x| (-sl(e, x), -crate::bidder_base::bid_rank(x).unwrap()));
    for s in order {
        if opps.contains(&s) || exclude.contains(&s) {
            continue;
        }
        let n = sl(e, s);
        if n < 5 {
            break;
        }
        let lvl = min_level(s)?;
        if hcp >= 13 && (s == HEARTS || s == SPADES) && n >= 6 && lvl <= 4 {
            return Ok(Some(bid(4, s, false, &format!("4{}: {n}-card suit, {hcp} HCP opposite an overcall", sc(s)))));
        }
        if lvl <= 2 || (lvl == 3 && n >= 6 && hcp >= 10) {
            return Ok(Some(bid(lvl, s, false, &format!("Advance: natural {lvl}{} ({n} cards, {hcp} HCP)", sc(s)))));
        }
        break;
    }
    if stopped && !opps.is_empty() {
        let nt = min_level(NOTRUMP)?;
        if hcp >= 13 && nt <= 3 {
            return Ok(Some(bid(3, NOTRUMP, false, &format!("3NT advance: {hcp} HCP, their suit stopped"))));
        }
        if hcp >= 11 && nt <= 2 {
            return Ok(Some(bid(2, NOTRUMP, false, &format!("2NT advance: {hcp} HCP, their suit stopped"))));
        }
        if (8..=11).contains(&hcp) && nt == 1 {
            return Ok(Some(bid(1, NOTRUMP, false, &format!("1NT advance: {hcp} HCP, their suit stopped"))));
        }
    }
    Ok(None)
}

pub fn _adv_after_cue(state: &AuctionState, e: &HandEval) -> Result<Option<Bid>, String> {
    if !SW.ADV_CUE_CONT || l0::_partnership_has_reached_game(state) {
        return Ok(None);
    }
    let (me, pd) = (state.seat, seat_partner(state.seat));
    let bids = &state.bids;
    let ours: Vec<(usize, u8, &Bid)> =
        bids.iter().enumerate().filter(|(_, (s_, b_))| (*s_ == me || *s_ == pd) && !b_.is_pass).map(|(i, (s_, b_))| (i, *s_, b_)).collect();
    if ours.is_empty() || ours[0].1 != pd {
        return Ok(None);
    }
    let Some(mi) = ours.iter().find(|(_, s_, _)| *s_ == me).map(|(i, _, _)| *i) else { return Ok(None) };
    let cue = &bids[mi].1;
    let mut their: Vec<Suit> = Vec::new();
    for (s_, b_) in &bids[..mi] {
        if *s_ != me && *s_ != pd && !b_.is_pass {
            if let Some(x) = b_.suit {
                if x != NOTRUMP && !their.contains(&x) {
                    their.push(x);
                }
            }
        }
    }
    if cue.suit.is_none_or(|x| !their.contains(&x)) || cue.is_double || cue.is_redouble {
        return Ok(None);
    }
    if bids[mi + 1..].iter().any(|(s_, b_)| *s_ == me && !b_.is_pass) {
        return Ok(None);
    }
    let p_after: Vec<&Bid> = bids[mi + 1..].iter().filter(|(s_, _)| *s_ == pd).map(|(_, b_)| b_).collect();
    let Some(pl) = p_after.last().copied() else { return Ok(None) };
    let p_first = ours[0].2;
    if p_first.suit == Some(NOTRUMP) {
        return Ok(None);
    }
    let ps: Option<Suit> = if !(p_first.is_double || p_first.is_redouble) && p_first.suit.is_some_and(|x| x != NOTRUMP) {
        p_first.suit
    } else {
        None
    };
    let hcp = e.hcp;
    let last = state.last_non_pass.as_ref();

    let at_cheapest = |suit: Suit, cap: i64, why: &str| -> Result<Option<Bid>, String> {
        let lvl = l0::_cheapest_level_over_auction(state, suit)?;
        if lvl > cap {
            return Ok(None);
        }
        let cand = bid(lvl, suit, false, &format!("Advancer after my cue-bid: {why}"));
        Ok(if legal(state, &cand)? { Some(cand) } else { None })
    };
    let cap_of = |suit: Suit| -> i64 { if suit == HEARTS || suit == SPADES { 4 } else { 3 } };

    if pl.is_pass && last.is_some_and(|(ls, lb)| *ls != me && *ls != pd && lb.is_double) {
        let x_idx = bids.iter().rposition(|(_, b_)| !b_.is_pass).unwrap();
        if x_idx == mi + 1 {
            if let Some(p) = ps {
                return at_cheapest(
                    p,
                    cap_of(p),
                    &format!("my cue was doubled and partner passed; {} cards in partner's {}", sl(e, p), sc(p)),
                );
            }
            let own: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&x| sl(e, x) >= 4 && !their.contains(&x)).collect();
            if !own.is_empty() {
                let mut best = own[0];
                for &x in &own[1..] {
                    if sl(e, x) > sl(e, best) {
                        best = x;
                    }
                }
                return at_cheapest(best, 3, &format!("my cue was doubled and partner passed; my {}-card {}", sl(e, best), sc(best)));
            }
        }
        return Ok(None);
    }
    if pl.is_pass || pl.is_double || pl.is_redouble || pl.suit.is_none() {
        return Ok(None);
    }
    let plsuit = pl.suit.unwrap();
    let contested = last.is_some_and(|(ls, _)| *ls != me && *ls != pd);
    if plsuit != NOTRUMP && Some(plsuit) != ps && !their.contains(&plsuit) {
        if fit_of(e, Some(plsuit)) >= 4 {
            return at_cheapest(
                plsuit,
                if contested { 3 } else { l0::_game_level(plsuit) },
                &format!("four+ {} for partner's new suit", sc(plsuit)),
            );
        }
        if let Some(p) = ps {
            return at_cheapest(p, if contested { 3 } else { cap_of(p) }, &format!("back to partner's {}", sc(p)));
        }
        return Ok(None);
    }
    if contested {
        return Ok(None);
    }
    if plsuit == NOTRUMP && pl.level == 2 {
        if let Some(p) = ps {
            if (p == HEARTS || p == SPADES) && sl(e, p) >= 4 {
                return at_cheapest(p, 3, &format!("four-card support for partner's {} over 2NT", sc(p)));
            }
        }
        if hcp >= 11 {
            let cand = bid(3, NOTRUMP, false, "Advancer after my cue-bid: 3NT opposite partner's 2NT");
            return Ok(if legal(state, &cand)? { Some(cand) } else { None });
        }
        if let Some(p) = ps {
            if fit_of(e, Some(p)) >= 3 {
                return at_cheapest(p, 3, &format!("back to partner's {} over 2NT", sc(p)));
            }
        }
        return Ok(None);
    }
    Ok(None)
}

fn len_key(e: &HandEval, s: Option<Suit>) -> Result<i64, String> {
    match s {
        Some(x) if x < 4 => Ok(sl(e, x)),
        _ => Err(KEYERR.to_string()),
    }
}

fn stopper_opt(e: &HandEval, s: Option<Suit>) -> bool {
    s.is_some_and(|x| l0::_has_stopper(e, x))
}

pub fn _overcall_over_preempt(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref().ok_or(NO_OP)?;
    let hcp = e.hcp;
    let opener_suit = op.suit;
    let unbid: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&s| Some(s) != opener_suit).collect();

    if (16..=19).contains(&hcp) && e.is_balanced && stopper_opt(e, opener_suit) {
        return Ok(bid(3, NOTRUMP, false, "3NT overcall: 16-19 balanced, stopper"));
    }

    let balancing = op.level == 3
        && state.partner_bids.is_empty()
        && state.rho_bids.is_empty()
        && state.my_bids.is_empty()
        && state.lho_bids.len() == 1;
    if balancing && hcp >= 11 && len_key(e, opener_suit)? <= 1 && unbid.iter().all(|&s| sl(e, s) >= 3) {
        return Ok(double(&format!("Balancing takeout X over {}{} ({hcp} HCP, short)", op.level, tc(opener_suit)?)));
    }

    let mut best_suit: Option<Suit> = None;
    let mut best_score: i64 = -1;
    for &s in &unbid {
        let length = sl(e, s);
        let suit_hcp = sh(e, s);
        if length < 6 {
            continue;
        }
        let will_be_3lvl = rank_of(Some(s))? > rank_of(opener_suit)?;
        let mut min_hcp = if length >= 7 && will_be_3lvl { 10 } else { 14 };
        let major_ok = SW.PRE_OVC_11 && (s == HEARTS || s == SPADES) && (suit_hcp >= 5 || length >= 7);
        if major_ok {
            min_hcp = min_hcp.min(11);
        }
        if hcp < min_hcp {
            continue;
        }
        if suit_hcp < 7 && length < 7 && !(hcp >= 14 && suit_hcp >= 3) && !major_ok {
            continue;
        }
        let is_major = if s == HEARTS || s == SPADES { 1 } else { 0 };
        let score = length * 100 + suit_hcp * 10 + is_major;
        if score > best_score {
            best_score = score;
            best_suit = Some(s);
        }
    }
    let long_: Vec<Suit> = unbid.iter().copied().filter(|&s| sl(e, s) >= 6).collect();
    if !long_.is_empty() && e.playing_tricks >= 8.5 {
        let key = |x: Suit| (sl(e, x), sh(e, x), x == SPADES || x == HEARTS);
        let mut s = long_[0];
        for &x in &long_[1..] {
            if key(x) > key(s) {
                s = x;
            }
        }
        let lvls: &[i64] = if s == SPADES || s == HEARTS { &[4, 5] } else { &[5] };
        for &lvl in lvls {
            let cand = bid(
                lvl,
                s,
                false,
                &format!("{lvl}{}: game on {} playing tricks over {}{} preempt", sc(s), py_g(e.playing_tricks), op.level, tc(opener_suit)?),
            );
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }

    if let Some(bs) = best_suit {
        let level = if rank_of(Some(bs))? > rank_of(opener_suit)? { op.level } else { op.level + 1 };
        return Ok(bid(level, bs, false, &format!("{level}{} overcall over {}{} preempt", sc(bs), op.level, tc(opener_suit)?)));
    }

    if SW.SHAPE_ACT && best_suit.is_none() && op.level == 3 {
        for s in [SPADES, HEARTS] {
            if Some(s) != opener_suit
                && sl(e, s) == 5
                && sh(e, s) >= 5
                && rank_of(Some(s))? > rank_of(opener_suit)?
                && hcp >= (if balancing { 13 } else { 15 })
            {
                let cand = bid(3, s, false, &format!("3{}: good 5-card major, {hcp} HCP over the preempt", sc(s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    if best_suit.is_none() && (8..=13).contains(&hcp) {
        let short_op = len_key(e, opener_suit)? <= 1;
        let mut dist: Option<Suit> = None;
        for &s in &unbid {
            if sl(e, s) >= 6 && rank_of(Some(s))? > rank_of(opener_suit)? {
                let second = unbid.iter().filter(|&&o| o != s).any(|&o| sl(e, o) >= 5);
                if short_op || second {
                    if dist.is_none_or(|d| sl(e, s) > sl(e, d)) {
                        dist = Some(s);
                    }
                }
            }
        }
        if let Some(d) = dist {
            let cand = bid(
                op.level,
                d,
                false,
                &format!(
                    "{}{} distributional overcall ({}-card + shape) over {}{} preempt",
                    op.level,
                    sc(d),
                    sl(e, d),
                    op.level,
                    tc(opener_suit)?
                ),
            );
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }

    let bonus = if op.level == 4 { 3 } else { 0 };
    let short_in_op = len_key(e, opener_suit)?;
    let has_4_in_a_major = || [HEARTS, SPADES].iter().any(|&m| sl(e, m) >= 4 && Some(m) != opener_suit);

    if hcp >= 15 + bonus && short_in_op <= 2 && unbid.iter().all(|&s| sl(e, s) >= 3) {
        return Ok(double(&format!("Takeout double of {}{} preempt", op.level, tc(opener_suit)?)));
    }
    if hcp >= 17 + bonus && short_in_op <= 3 && has_4_in_a_major() {
        return Ok(double(&format!("Strong takeout X of {}{} ({hcp} HCP, can't pass)", op.level, tc(opener_suit)?)));
    }
    if SW.LEAP_MICH_MAJORS
        && system.has("def.leaping_michaels")
        && op.level == 3
        && suit_in(opener_suit, &[CLUBS, DIAMONDS])
        && hcp >= 11
        && sl(e, HEARTS) >= 5
        && sl(e, SPADES) >= 5
    {
        let os = opener_suit.unwrap();
        let c = bid(4, os, true, &format!("Leaping Michaels 4{}: five-five majors, {hcp} HCP", sc(os)));
        if legal(state, &c)? {
            return Ok(c);
        }
    }
    if SW.PRE_X_MAJORS != 0
        && op.level == 3
        && hcp >= SW.PRE_X_MAJORS
        && suit_in(opener_suit, &[CLUBS, DIAMONDS])
        && short_in_op <= 3
        && sl(e, HEARTS) >= 4
        && sl(e, SPADES) >= 4
        && unbid.iter().all(|&s| sl(e, s) >= 2)
    {
        return Ok(double(&format!("Takeout X of 3{}: both majors, {hcp} HCP", tc(opener_suit)?)));
    }
    if hcp >= 20 + bonus && short_in_op <= 3 {
        return Ok(double(&format!("Big-hand takeout X of {}{} ({hcp} HCP)", op.level, tc(opener_suit)?)));
    }
    Ok(passb(&format!("No safe action over {}{} preempt", op.level, tc(opener_suit)?)))
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._respond_to_1nt", |c: &Ctx| Ok(Val::Bid(_respond_to_1nt(&c.e, NtSys::Plain(&c.system))))),
    ("native_bidder._respond_to_2nt", |c: &Ctx| Ok(Val::Bid(_respond_to_2nt(&c.e, NtSys::Plain(&c.system))))),
    ("native_bidder._respond_to_strong_2c", |c: &Ctx| Ok(Val::Bid(_respond_to_strong_2c(&c.e)))),
    ("native_bidder._respond_to_strong_2c_neg2d", |c: &Ctx| Ok(Val::Bid(_respond_to_strong_2c_neg2d(&c.e)))),
    ("native_bidder._respond_to_weak_two", |c: &Ctx| _respond_to_weak_two(&c.state, &c.e, &c.system).map(Val::Bid)),
    ("native_bidder._respond_to_preempt", |c: &Ctx| _respond_to_preempt(&c.state, &c.e).map(Val::Bid)),
    ("native_bidder._respond_to_minor", |c: &Ctx| _respond_to_minor(&c.state, &c.e, &c.system).map(Val::Bid)),
    ("native_bidder._respond_to_major", |c: &Ctx| _respond_to_major(&c.state, &c.e, &c.system).map(Val::Bid)),
    ("native_bidder._xfer_4c_4m", |c: &Ctx| _xfer_4c_4m(&c.state, &c.e, NtSys::Plain(&c.system)).map(Val::from)),
    ("native_bidder._stayman_2nt_game", |c: &Ctx| {
        _stayman_2nt_game(&c.state, &c.e, Some(&c.system), false, false).map(Val::from)
    }),
    ("native_bidder._xfer_2nt_sa", |c: &Ctx| Ok(Val::from(_xfer_2nt_sa(&c.state, &c.e, &c.system)))),
    ("native_bidder._prec_1c_resp2", |c: &Ctx| _prec_1c_resp2(&c.state, &c.e).map(Val::from)),
    ("native_bidder._prec_1c1d_resp2", |c: &Ctx| _prec_1c1d_resp2(&c.state, &c.e).map(Val::from)),
    ("native_bidder._multi_landy_overcall", |c: &Ctx| Ok(Val::from(_multi_landy_overcall(&c.e, 0)))),
    ("native_bidder._overcall_over_preempt", |c: &Ctx| _overcall_over_preempt(&c.state, &c.e, &c.system).map(Val::Bid)),
    ("native_bidder._overcall_strong_1c", |c: &Ctx| _overcall_strong_1c(&c.state, &c.e).map(Val::Bid)),
    ("native_bidder._adv_after_cue", |c: &Ctx| _adv_after_cue(&c.state, &c.e).map(Val::from)),
];
