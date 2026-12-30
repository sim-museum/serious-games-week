// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::auction_context::derive_context;
use super::callspec;
use super::nb_l0::*;
use super::nb_l0::NtSys;
use super::nb_l1a::_resolve_rkc_keys;
use super::nb_l1c::{_jacoby_3m_cont, _overcall_over_preempt, _overcall_strong_1c, _precision_2c_rebid, _precision_2d_rebid, _stayman_3s_slam_try, _weak_two_2nt_rebid};
use super::nb_l2::{_open_precision, _open_sayc, _overcall_over_1nt, _overcall_over_strong_two};
use super::nb_l34a::{_cuebids_made_so_far, _opener_suit_rebid, _trump_set_level};
use super::nb_l34b::{_agreed_trump, _overcall_over_weak_two, _michaels_by, _precision_1c_rebid, _respond_to_trump_quality_ask, _rkc_trump, _their_system};
use super::partner_model as pm;
use super::side_systems::SysArg;
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_next, seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::path::Path;

type R = Result<Option<Bid>, String>;

const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn flag(a: &[bool; 4], s: Suit) -> bool {
    (s as usize) < 4 && a[s as usize]
}
fn sl(e: &HandEval, s: Suit) -> i64 {
    if (s as usize) < 4 { e.suit_lengths[s as usize] } else { 0 }
}
fn is_major(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}
fn is_nt_or_none(s: Option<Suit>) -> bool {
    s.is_none() || s == Some(NOTRUMP)
}
fn variant_of(system: &BiddingSystem) -> String {
    if system.rkc_variant.is_empty() { "1430".to_string() } else { system.rkc_variant.clone() }
}

pub fn _is_trump_quality_4d_ask(state: &AuctionState, for_bid: &Bid, for_idx: Option<usize>) -> Result<bool, String> {
    if !(for_bid.level == 4 && for_bid.suit == Some(DIAMONDS)) {
        return Ok(false);
    }
    let trump = _agreed_trump(state)?;
    if !is_major(trump) {
        return Ok(false);
    }
    let trump = trump.unwrap();
    if _trump_set_level(state)?.is_none() {
        return Ok(false);
    }
    if for_idx.is_none() {
        return Ok(false);
    }
    let (my_cue, partner_cue) = _cuebids_made_so_far(state, trump)?;
    if partner_cue.is_empty() && my_cue.is_empty() {
        return Ok(false);
    }
    if trump == DIAMONDS {
        return Ok(false);
    }
    if my_cue.contains(&DIAMONDS) || partner_cue.contains(&DIAMONDS) {
        return Ok(false);
    }
    Ok(true)
}

fn last_partner_idx(state: &AuctionState) -> Option<usize> {
    let pd = seat_partner(state.seat);
    state.bids.iter().rposition(|(s, b)| *s == pd && !b.is_pass)
}

pub fn _try_asking_bid_pipeline(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let last_partner = state.partner_bids.last();
    let last_mine = state.my_bids.last();
    if state.opp_overcalled && !state.rho_bids.is_empty() {
        if !state.rho_bids.last().unwrap().is_pass {
            return Ok(None);
        }
    }
    if let Some(lp) = last_partner {
        if _is_trump_quality_4d_ask(state, lp, last_partner_idx(state))? {
            if last_mine.map_or(true, |m| m.level < 4) {
                return Ok(Some(_respond_to_trump_quality_ask(state, e, system)?));
            }
        }
    }
    Ok(None)
}

pub fn _try_grand_slam_force_pipeline(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> R {
    let Some(lp) = state.partner_bids.last() else { return Ok(None) };
    if !(lp.level == 5 && lp.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    for (_s, b) in &state.bids {
        if b.level == 4 && b.suit == Some(NOTRUMP) && !b.is_pass {
            return Ok(None);
        }
    }
    let trump = _agreed_trump(state)?;
    if !is_major(trump) {
        return Ok(None);
    }
    let trump = trump.unwrap();
    if _trump_set_level(state)?.is_none() {
        return Ok(None);
    }
    let top = flag(&e.has_ace, trump) as i64 + flag(&e.has_king, trump) as i64 + flag(&e.has_queen, trump) as i64;
    if top >= 2 {
        return Ok(Some(bid(7, trump, true, &format!("GSF 5NT: {top} of top 3 trump honours \u{2192} 7{}", sc(trump)))));
    }
    Ok(Some(bid(6, trump, true, &format!("GSF 5NT: only {top} of top 3 trump honours \u{2192} 6{}", sc(trump)))))
}

pub fn _nt_fit_4m(state: &AuctionState, e: &HandEval, system: &BiddingSystem, out: &Bid, data_dir: &Path) -> R {
    if out.is_pass || out.is_double || out.is_redouble || out.level != 3 || out.suit != Some(NOTRUMP) || out.alert {
        return Ok(None);
    }
    if state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| !b.is_pass) {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if !(state.opener_seat == Some(state.seat) || state.opener_seat == Some(pd)) || _slam_already_explored(state) {
        return Ok(None);
    }
    let pv = pm::partner_view(data_dir, state, &SysArg::Obj(system.clone()))?;
    let Some(pv) = pv else { return Ok(None) };
    let mut best: Option<(Suit, i64)> = None;
    for (i, su) in [(0usize, SPADES), (1usize, HEARTS)] {
        let mine = sl(e, su);
        if !(3 <= mine && mine <= 4) {
            continue;
        }
        if !state.partner_bids.iter().any(|b| b.suit == Some(su) && !(b.is_pass || b.is_double || b.is_redouble) && !b.alert) {
            continue;
        }
        let plen = pv
            .get("len")
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(i))
            .and_then(|v| v.as_array())
            .and_then(|a| a.get(1))
            .and_then(|v| v.as_i64())
            .ok_or("KeyError: 'len'")?;
        let tot = mine + plen;
        if tot >= 8 && best.map_or(true, |b| tot > b.1) {
            best = Some((su, tot));
        }
    }
    let Some((bs_, tot)) = best else { return Ok(None) };
    let cand = bid(
        4,
        bs_,
        false,
        &format!("4{c}: {n} cards opposite partner's {c} (likely a {tot}-card fit), not 3NT", c = sc(bs_), n = sl(e, bs_)),
    );
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}

pub fn _partner_michaels(state: &AuctionState, system: Option<&BiddingSystem>) -> Option<(Vec<Suit>, bool)> {
    _michaels_by(state, seat_partner(state.seat), system)
}

pub fn open_bid(e: &HandEval, system: &BiddingSystem, state: Option<&AuctionState>) -> Result<Bid, String> {
    if system.strong_open_call == "1C" {
        if SW.CALLSPEC_OPEN {
            let chart = callspec::precision_openings();
            if let Some((_i, made)) = callspec::choose(&chart, e, system, state)? {
                return Ok(made);
            }
        }
        return _open_precision(e, system, state);
    }
    if SW.CALLSPEC_OPEN {
        let chart = callspec::standard_openings(Some(system));
        if let Some((_i, made)) = callspec::choose(&chart, e, system, state)? {
            return Ok(made);
        }
    }
    _open_sayc(e, system, state)
}

pub fn _asker_after_rkc(state: &AuctionState, e: &HandEval, system: &BiddingSystem, data_dir: &Path) -> Result<Bid, String> {
    let variant = variant_of(system);
    let trump = _rkc_trump(state, Some(system))?;
    let Some(trump) = trump else { return Ok(passb("No trump fit detected \u{2014} RKC fallback pass")) };
    let Some(partner_resp) = state.partner_bids.last() else { return Ok(passb("RKC asker \u{2014} no response yet?")) };

    let my_ask = state.my_bids.iter().rev().find(|b| b.level == 4 && b.suit == Some(NOTRUMP));
    let asked_for_partner = my_ask.map_or(false, |a| !a.explanation.is_empty() && a.explanation.contains("RKC: partner's"));
    if derive_context(state, None)?.trump.is_none() && !asked_for_partner {
        let own = SHDC.iter().copied().find(|&s| sl(e, s) >= 6 && e.suit_hcp[s as usize] >= 7 && state.suit_bid_by_me.contains(&s));
        if let Some(own) = own {
            if own != trump {
                let (pk0, _pq0) = _resolve_rkc_keys(e, state, partner_resp, &variant, Some(system), data_dir)?;
                let tot = _keycard_count(e, Some(own), Some(system)) + (pk0 - 1).max(0);
                let cand = if tot >= 4 || (tot == 3 && _has_trump_queen(e, Some(own))) {
                    bid(6, own, false, &format!("Slam in my self-sufficient {} (~{}/5 keys)", sc(own), tot))
                } else {
                    bid(5, own, false, &format!("Off 2 keys \u{2014} 5{}", sc(own)))
                };
                if legal(state, &cand)? {
                    return Ok(cand);
                }
                let cand = bid(6, own, false, &format!("6{}: my self-sufficient suit", sc(own)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    let (mut pk, pq) = _resolve_rkc_keys(e, state, partner_resp, &variant, Some(system), data_dir)?;
    let my_keys = _keycard_count(e, Some(trump), Some(system));
    if variant == "classic" {
        let (pa, _q) = _parse_rkc_response(partner_resp, &variant);
        let mut pa = pa.unwrap_or(0);
        if pa == 0 && my_keys == 0 {
            pa = 4;
        }
        let aces = my_keys + pa;
        if aces <= 2 {
            let cand = bid(5, trump, false, &format!("Blackwood: off two aces ({aces}/4) - 5{}", sc(trump)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
            return Ok(bid(6, trump, false, &format!("Blackwood: {aces}/4 aces, past 5{}", sc(trump))));
        }
        if aces == 4 && is_major(Some(trump)) {
            return Ok(bid(5, NOTRUMP, true, "Blackwood: all four aces - asking for kings"));
        }
        return Ok(bid(6, trump, false, &format!("Blackwood: {aces}/4 aces - small slam in {}", sc(trump))));
    }
    if my_keys + pk > 5 {
        let (keys_lo, _q) = _parse_rkc_response(partner_resp, &variant);
        if let Some(k) = keys_lo {
            pk = k;
        }
    }
    let total = my_keys + pk;
    let have_q = _has_trump_queen(e, Some(trump)) || pq == Some(true);

    if total <= 2 {
        return Ok(bid(5, trump, false, &format!("Off \u{2265}2 keys ({total}/5) \u{2014} sign off in 5{}", sc(trump))));
    }
    if total == 3 && !have_q {
        return Ok(bid(5, trump, false, "Off 2 keys + queen missing \u{2014} sign off in 5"));
    }
    if crate::fixes::bid_24r2() && total <= 3 {
        return Ok(bid(
            5,
            trump,
            false,
            &format!("5{}: two keycards are missing ({total} of 5 between us), so stop below slam", sc(trump)),
        ));
    }

    let pd = seat_partner(state.seat);
    let partner_first = state
        .bids
        .iter()
        .find(|(s_, b)| *s_ == pd && !b.is_pass && !is_nt_or_none(b.suit))
        .and_then(|(_, b)| b.suit);
    let real_q = flag(&e.has_queen, trump) || pq == Some(true) || (partner_first == Some(trump) && sl(e, trump) >= 5);
    if total >= 5 && have_q && real_q {
        return Ok(bid(5, NOTRUMP, true, &format!("RKC {variant}: all {total}/5 keys + Q \u{2014} asking for kings")));
    }

    if SW.RKC_QUEEN_ASK
        && total == 4
        && !flag(&e.has_queen, trump)
        && pq != Some(true)
        && is_major(Some(trump))
        && partner_resp.level == 5
        && (partner_resp.suit == Some(CLUBS) || partner_resp.suit == Some(DIAMONDS))
        && !(state.partner_bids.first().map_or(false, |b| b.level == 3 && b.suit == Some(trump)))
    {
        let step = if partner_resp.suit == Some(CLUBS) { DIAMONDS } else { HEARTS };
        if step != trump {
            let cand = bid(5, step, true, &format!("Trump-queen ask (4/5 keys, no {} queen)", sc(trump)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }

    if total == 4 {
        return Ok(bid(6, trump, false, &format!("4/5 keys (off one) \u{2014} small slam in {}", sc(trump))));
    }
    Ok(bid(6, trump, false, &format!("All 5 keys \u{2014} small slam in {}", sc(trump))))
}

pub fn _asker_after_king_response(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let trump = _rkc_trump(state, Some(system))?;
    let Some(trump) = trump else { return Ok(passb("No trump after king-ask")) };
    let Some(resp) = state.partner_bids.last() else { return Ok(passb("")) };
    let classic = system.rkc_variant == "classic";
    let kc = || _keycard_count(e, Some(trump), Some(system));
    if SW.KING_ASK_STEPS && resp.level == 6 && !is_nt_or_none(resp.suit) {
        let n = bid_rank(resp.suit.unwrap())?;
        let has_src = sl(e, trump) >= 5 || SHDC.iter().any(|&x| sl(e, x) >= 5 && flag(&e.has_ace, x));
        let mine_k = SHDC.iter().filter(|&&x| x != trump && flag(&e.has_king, x)).count() as i64;
        let mut all_k = (n + mine_k >= 3) || !SW.KING_GRAND_STRICT;
        if classic {
            all_k = n + mine_k + flag(&e.has_king, trump) as i64 >= 4 || !SW.KING_GRAND_STRICT;
        }
        if has_src && all_k && kc() >= 2 && e.hcp >= 12 {
            return Ok(bid(7, trump, false, &format!("{n} side king(s) + source of tricks \u{2192} 7{}", sc(trump))));
        }
        if resp.suit == Some(trump) {
            return Ok(passb(&format!("{n} side king(s), no clear source \u{2014} small slam stands")));
        }
        let c1 = bid(6, trump, false, &format!("{n} side king(s), no clear source \u{2192} 6{}", sc(trump)));
        let c2 = bid(6, NOTRUMP, false, &format!("{n} side king(s), past 6{} \u{2192} 6NT", sc(trump)));
        for cand in [c1, c2] {
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        return Ok(passb(""));
    }
    if resp.level == 6 && resp.suit == Some(trump) {
        return Ok(passb("0 side kings \u{2014} small slam stands"));
    }
    if resp.level == 7 {
        return Ok(passb("Partner already at grand"));
    }
    let has_source = sl(e, trump) >= 5 || SHDC.iter().any(|&s| sl(e, s) >= 5 && flag(&e.has_ace, s));
    if has_source && kc() >= 2 && e.hcp >= 12 {
        return Ok(bid(7, trump, false, &format!("Side king shown + source of tricks \u{2192} 7{}", sc(trump))));
    }
    Ok(bid(6, trump, false, &format!("Side king shown but no clear source \u{2192} 6{}", sc(trump))))
}

pub fn _advancer_rebid(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let Some(pl) = state.partner_bids.last() else { return Ok(None) };
    if pl.is_pass || pl.is_double || pl.is_redouble || pl.suit.is_none() {
        return Ok(None);
    }
    let pls = pl.suit.unwrap();
    if _partnership_has_reached_game(state) && !(pl.level == 3 && pls == NOTRUMP) {
        return Ok(None);
    }
    let partner = seat_partner(state.seat);
    let p_calls: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s == partner && !b.is_pass).map(|(_, b)| b).collect();
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !(b.is_pass || b.is_double || b.is_redouble) && b.suit.is_some()).collect();
    if mine.is_empty() || p_calls.len() < 2 {
        return Ok(None);
    }
    let opps: Vec<Suit> = state.suit_bid_by_opps.clone();
    let doubled = p_calls[0].is_double;
    let mich = _michaels_by(state, partner, Some(system));

    let try_ = |level: i64, suit: Suit, why: String| -> R {
        let cand = bid(level, suit, false, &format!("Advancer: {why}"));
        Ok(if legal(state, &cand)? { Some(cand) } else { None })
    };

    let mut p_suits: Vec<Suit> = p_calls[..p_calls.len() - 1]
        .iter()
        .filter_map(|b| b.suit)
        .filter(|&s| s != NOTRUMP && !opps.contains(&s))
        .collect();
    if let Some(m) = &mich {
        p_suits.extend(m.0.iter().copied());
    }
    let mut fit: Option<Suit> = None;
    for b in mine.iter().rev() {
        let bs_ = b.suit.unwrap();
        if p_suits.contains(&bs_) {
            fit = Some(bs_);
            break;
        }
        if doubled && (bs_ == HEARTS || bs_ == SPADES) && !opps.contains(&bs_) && b.level >= 2 {
            fit = Some(bs_);
            break;
        }
        if opps.contains(&bs_) && !p_suits.is_empty() {
            fit = Some(*p_suits.last().unwrap());
            break;
        }
    }

    let my_suit = |su: Suit| crate::fixes::on("ADVANCER_MY_SUIT") && mine.iter().any(|b| b.suit == Some(su));
    let new_suit = pls != NOTRUMP && Some(pls) != fit;
    if let Some(fit) = fit {
        if opps.contains(&pls) || (pl.level == 4 && new_suit) {
            if fit == HEARTS || fit == SPADES {
                let lvl = _cheapest_level_over_auction(state, fit)?;
                if lvl <= 4 {
                    return try_(4, fit, format!("partner's {}{} is forcing; game in our {} fit", pl.level, sc(pls), sc(fit)));
                }
            } else {
                if opps.iter().all(|&x| _has_stopper(e, x)) {
                    let c = try_(3, NOTRUMP, format!("partner's {}{} is forcing; 3NT with their suit stopped", pl.level, sc(pls)))?;
                    if c.is_some() {
                        return Ok(c);
                    }
                }
                let lvl = _cheapest_level_over_auction(state, fit)?;
                if lvl <= 5 {
                    return try_(lvl, fit, format!("partner's {}{} is forcing; {}{}", pl.level, sc(pls), lvl, sc(fit)));
                }
            }
        }
    }

    if !doubled {
        return Ok(None);
    }
    let my_major = mine.iter().find(|b| is_major(b.suit)).and_then(|b| b.suit);
    if pl.level == 3 && pls == NOTRUMP {
        if let Some(mm) = my_major {
            if sl(e, mm) >= 5 {
                return try_(4, mm, format!("five {} opposite partner's double and 3NT", sc(mm)));
            }
        }
        return Ok(None);
    }
    if _partnership_has_reached_game(state) {
        return Ok(None);
    }
    if pls != NOTRUMP && !opps.contains(&pls) {
        if sl(e, pls) >= 3 {
            if (pls == HEARTS || pls == SPADES) && e.hcp >= 7 {
                if my_suit(pls) {
                    return try_(4, pls, format!("accept partner's raise of my {}: game ({} HCP)", sc(pls), e.hcp));
                }
                return try_(4, pls, format!("raise partner's strong {} to game", sc(pls)));
            }
            let lvl = _cheapest_level_over_auction(state, pls)?;
            if lvl <= 3 {
                if my_suit(pls) {
                    return try_(lvl, pls, format!("compete in my {} after partner's raise", sc(pls)));
                }
                return try_(lvl, pls, format!("raise partner's strong {}", sc(pls)));
            }
        }
    }
    if pl.level <= 2 && e.hcp >= 7 && opps.iter().all(|&x| _has_stopper(e, x)) {
        return try_(3, NOTRUMP, format!("3NT opposite partner's strong double ({} HCP, their suit stopped)", e.hcp));
    }
    Ok(None)
}

const CDHS: [Suit; 4] = [CLUBS, DIAMONDS, HEARTS, SPADES];

fn rk(s: Suit) -> Result<i64, String> {
    bid_rank(s)
}
fn rko(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or("KeyError: None")?)
}
fn three_next(s: Seat) -> Seat {
    seat_next(seat_next(seat_next(s)))
}
fn sys_strong_club(system: Option<&BiddingSystem>) -> bool {
    system.is_some_and(_strong_club)
}
fn n_nonpass(state: &AuctionState) -> usize {
    state.bids.iter().filter(|(_, b)| !b.is_pass).count()
}

pub fn _overcall_core(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let op = state.opening_bid.as_ref();
    let hcp = e.hcp;
    let their = _their_system(state.seat, Some(system));
    let Some(op) = op else { return Err("AttributeError: 'NoneType' object has no attribute 'level'".into()) };
    let their_r = their.as_ref();

    if op.level == 1 && op.suit == Some(NOTRUMP) {
        return _overcall_over_1nt(state, e, system);
    }

    if op.level == 2 && (op.suit == Some(DIAMONDS) || op.suit == Some(HEARTS) || op.suit == Some(SPADES)) {
        if _strong_two(Some(op), their_r) || (op.suit == Some(DIAMONDS) && _benjamin(their_r)) {
            return _overcall_over_strong_two(state, e, system);
        }
        return _overcall_over_weak_two(state, e, system);
    }
    if SW.BALANCE_ACT
        && op.level == 2
        && op.suit == Some(CLUBS)
        && sys_strong_club(their_r)
        && !(sl(e, HEARTS) >= 5 && sl(e, SPADES) >= 5 && system.has("def.strong_2c.double_majors"))
    {
        for s_ in [SPADES, HEARTS, DIAMONDS] {
            if sl(e, s_) == 5 && e.suit_hcp[s_ as usize] >= 5 && 11 <= hcp && hcp <= 17 && sl(e, s_) >= *e.suit_lengths.iter().max().unwrap() {
                let cand = bid(2, s_, false, &format!("2{} natural overcall of their natural 2C ({} HCP)", sc(s_), hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        return _overcall_over_weak_two(state, e, system);
    }

    if (op.level == 3 || op.level == 4) && op.suit.is_some_and(|s| s != NOTRUMP) {
        return _overcall_over_preempt(state, e, system);
    }

    if op.level == 2
        && op.suit == Some(CLUBS)
        && system.has("def.strong_2c.double_majors")
        && sl(e, HEARTS) >= 5
        && sl(e, SPADES) >= 5
        && 8 <= hcp
        && hcp <= 15
    {
        return Ok(double("Defensive X of strong 2♣ — both majors (5-5+)"));
    }
    if op.level == 2
        && op.suit == Some(DIAMONDS)
        && system.has("def.strong_2d.double_majors")
        && sl(e, HEARTS) >= 5
        && sl(e, SPADES) >= 5
        && 8 <= hcp
        && hcp <= 15
    {
        return Ok(double("Defensive X of strong 2♦ — both majors (5-5+)"));
    }

    if !(op.level == 1 && op.suit.is_some_and(|s| s != NOTRUMP)) {
        return Ok(passb(""));
    }
    let ops = op.suit.unwrap();

    if SW.STRONG1C_DEF
        && ops == CLUBS
        && sys_strong_club(their_r)
        && state.my_bids.is_empty()
        && state.partner_bids.is_empty()
        && state.rho_bids.iter().chain(state.lho_bids.iter()).filter(|x| !x.is_pass).count() == 1
    {
        return _overcall_strong_1c(state, e);
    }

    let sandwich_spot = !SW.SANDWICH_1LEVEL
        || (state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == three_next(state.seat))
            && state.rho_bids.last().is_some_and(|b| b.level == 1)
            && n_nonpass(state) == 2);
    if system.has("def.sandwich_nt_artificial")
        && sandwich_spot
        && (ops == CLUBS || ops == DIAMONDS)
        && state.rho_bids.last().is_some_and(|b| !b.is_pass && (b.suit == Some(HEARTS) || b.suit == Some(SPADES)))
    {
        let unbid_minor = if ops == CLUBS { DIAMONDS } else { CLUBS };
        let unbid_major = if state.rho_bids.last().unwrap().suit == Some(HEARTS) { SPADES } else { HEARTS };
        if sl(e, unbid_minor) >= 5 && sl(e, unbid_major) >= 5 && 8 <= hcp && hcp <= 14 {
            return Ok(bid(1, NOTRUMP, true, &format!("Sandwich 1NT: 5-5 in {}+{}", sc(unbid_major), sc(unbid_minor))));
        }
    }

    if ops == CLUBS && op.level == 1 && system.has("def.strong_1c.double_majors") && state.my_bids.is_empty() && 8 <= hcp && hcp <= 15 {
        let hl = sl(e, HEARTS);
        let sl_ = sl(e, SPADES);
        let five_five = hl >= 5 && sl_ >= 5;
        let four_four_plus_values = hl >= 4 && sl_ >= 4 && hcp >= 11;
        if five_five || four_four_plus_values {
            return Ok(double("Defensive X of strong 1♣ — both majors"));
        }
    }

    let twos_label = if system.has("def.ghestem") { "Ghestem" } else { "Michaels" };
    let their_calls = state.rho_bids.iter().chain(state.lho_bids.iter()).filter(|b| !b.is_pass).count();
    let direct_two_suiter = their_calls == 1 && state.my_bids.is_empty() && state.partner_bids.is_empty();
    let cue_ok = !SW.TWO_SUITER_GATE || system.has("def.michaels") || system.has("def.ghestem");
    let unt_ok = !SW.TWO_SUITER_GATE || system.has("def.unusual_nt");
    let direct_cue = direct_two_suiter && cue_ok;
    if (ops == CLUBS || ops == DIAMONDS) && direct_cue {
        if sl(e, HEARTS) >= 5 && sl(e, SPADES) >= 5 && 8 <= hcp && hcp <= 16 {
            return Ok(bid(2, ops, true, &format!("{twos_label}: 5-5 majors")));
        }
    }
    if (ops == HEARTS || ops == SPADES) && direct_cue {
        let other_major = if ops == HEARTS { SPADES } else { HEARTS };
        let mut mins: Vec<Suit> = vec![CLUBS, DIAMONDS];
        if SW.GHESTEM_NO_3C && system.has("def.ghestem_no_3c") {
            mins = vec![CLUBS];
        }
        if sl(e, other_major) >= 5 && 8 <= hcp && hcp <= 16 {
            for m in mins {
                if sl(e, m) >= 5 {
                    return Ok(bid(2, ops, true, &format!("{twos_label}: other major + minor (5-5)")));
                }
            }
        }
    }

    if system.has("def.ghestem") && direct_two_suiter && !system.has("def.ghestem_no_3c") && ops != CLUBS {
        let unbid_by_rank: Vec<Suit> = CDHS.iter().copied().filter(|&s| s != ops).collect();
        let (low_suit, high_suit) = (unbid_by_rank[0], *unbid_by_rank.last().unwrap());
        if sl(e, low_suit) >= 5 && sl(e, high_suit) >= 5 && 8 <= hcp && hcp <= 16 {
            return Ok(bid(3, CLUBS, true, &format!("Ghestem 3♣: 5-5 in {}+{}", sc(high_suit), sc(low_suit))));
        }
    }

    let unbid: Vec<Suit> = CDHS.iter().copied().filter(|&s| s != ops).collect();
    let unbid_sorted = &unbid;
    if unt_ok && 8 <= hcp && hcp <= 16 && sl(e, unbid_sorted[0]) >= 5 && sl(e, unbid_sorted[1]) >= 5 {
        return Ok(bid(2, NOTRUMP, true, "Unusual 2NT: 5-5, two lower unbid suits"));
    }
    if SW.TWO_SUITER_GATE && direct_two_suiter && !(cue_ok && unt_ok) && 8 <= hcp && hcp <= 16 {
        let long5: Vec<Suit> = unbid.iter().copied().filter(|&s| sl(e, s) >= 5).collect();
        if long5.len() >= 2 {
            let mut s = long5[0];
            for &x in &long5[1..] {
                if (sl(e, x), rk(x)?) > (sl(e, s), rk(s)?) {
                    s = x;
                }
            }
            let lvl = if rk(s)? > rk(ops)? { 1 } else { 2 };
            if lvl == 1 || hcp >= 10 || sl(e, s) >= 6 {
                let cand = bid(lvl, s, false, &format!("{lvl}{}: natural overcall, 5-5 (no two-suited conventions)", sc(s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    if hcp >= 19 && e.is_balanced && _has_stopper(e, ops) && state.my_bids.is_empty() {
        return Ok(double("Strong-balanced takeout X (19+ HCP, plan NT rebid)"));
    }

    let n = state.bids.len();
    let nt_lo = if SW.NT_OVC_16 && !(n >= 3 && state.bids[n - 1].1.is_pass && state.bids[n - 2].1.is_pass) { 16 } else { 15 };
    if nt_lo <= hcp && hcp <= 18 && e.is_balanced && _has_stopper(e, ops) {
        return Ok(bid(1, NOTRUMP, false, "1NT overcall: 15-18, stopper"));
    }
    let long_minor = sl(e, CLUBS).max(sl(e, DIAMONDS));
    if 15 <= hcp
        && hcp <= 18
        && _has_stopper(e, ops)
        && long_minor == 5
        && e.singletons == 0
        && e.voids == 0
        && sl(e, SPADES).max(sl(e, HEARTS)) <= 4
        && state.my_bids.is_empty()
    {
        return Ok(bid(1, NOTRUMP, false, &format!("1NT overcall: {hcp} HCP, five-card minor, stopper")));
    }

    let is_4th_seat_reopening = op.level == 1
        && state.partner_bids.is_empty()
        && state.rho_bids.is_empty()
        && state.lho_bids.len() == 1
        && state.lho_bids[0].suit == op.suit
        && state.my_bids.is_empty();
    if is_4th_seat_reopening && 11 <= hcp && hcp <= 17 && sl(e, ops) <= 2 && unbid.iter().all(|&s| sl(e, s) >= 3) {
        return Ok(double(&format!("Reopening (balancing) takeout X ({hcp} HCP, short in opener's {})", sc(ops))));
    }

    if state.my_bids.is_empty() {
        for m in [SPADES, HEARTS] {
            if m != ops && sl(e, m) >= 8 && hcp <= 13 {
                let cand = bid(4, m, false, &format!("4{}: 8-card suit preempt", sc(m)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    if _ijo(system)
        && 13 <= hcp
        && hcp <= 17
        && state.my_bids.is_empty()
        && state.partner_bids.is_empty()
        && state.opener_seat == Some(three_next(state.seat))
        && n_nonpass(state) == 1
    {
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if s == ops {
                continue;
            }
            let lvl = if rk(s)? > rk(ops)? { 2 } else { 3 };
            let l = |x: Suit| sl(e, x);
            if l(s) >= 4 + lvl
                && e.suit_hcp[s as usize] >= 4
                && ![HEARTS, SPADES].iter().any(|&m| m != s && l(m) >= 4)
                && ![CLUBS, DIAMONDS].iter().any(|&m| m != s && l(m) >= 5)
            {
                let cand = bid(lvl, s, false, &format!("Intermediate jump overcall: {} {}, {} HCP", l(s), sc(s), hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    let am_vulnerable = state.vulnerability.is_vulnerable(state.seat);
    let cheapest_legal_level = |target: Suit| -> Result<i64, String> {
        let last_suit = state.last_suit_bid;
        let last_lvl = if state.last_level == 0 { 1 } else { state.last_level };
        let Some(ls) = last_suit else { return Ok(1) };
        if rk(target)? > rk(ls)? {
            return Ok(last_lvl);
        }
        Ok(last_lvl + 1)
    };

    for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if s == ops {
            continue;
        }
        let length = sl(e, s);
        let suit_hcp = e.suit_hcp[s as usize];
        if length < 5 {
            continue;
        }
        let level = cheapest_legal_level(s)?;
        if level == 1
            && SW.SANDWICH_2S6
            && s == SPADES
            && length == 6
            && 6 <= hcp
            && hcp <= 10
            && state.rho_bids.iter().filter(|b| !b.is_pass).count() == 1
            && state.rho_bids.last().is_some_and(|b| b.level == 1)
            && !state.partner_bids.iter().any(|b| !b.is_pass)
            && state.my_bids.is_empty()
            && state.opener_seat == Some(seat_next(state.seat))
        {
            let cand = bid(2, SPADES, false, "Weak jump overcall (sandwich): 6-card S");
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if SW.WJO_2HON
            && !_ijo(system)
            && level == 1
            && (s == HEARTS || s == SPADES)
            && length == 6
            && 6 <= hcp
            && hcp <= 8
            && state.opener_seat == Some(three_next(state.seat))
            && state.partner_bids.is_empty()
            && state.my_bids.is_empty()
            && n_nonpass(state) == 1
            && ![HEARTS, SPADES].iter().any(|&m| m != s && sl(e, m) >= 5)
        {
            let jacks = suit_hcp - 4 * flag(&e.has_ace, s) as i64 - 3 * flag(&e.has_king, s) as i64 - 2 * flag(&e.has_queen, s) as i64;
            let tops = flag(&e.has_ace, s) as i64 + flag(&e.has_king, s) as i64 + flag(&e.has_queen, s) as i64 + (jacks >= 1) as i64;
            if tops >= 2 {
                let cand = bid(2, s, false, &format!("Weak jump overcall: six {} with two top honours", sc(s)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        if level == 1 {
            if (8 <= hcp && hcp <= 16 && (suit_hcp >= 4 || (suit_hcp >= 3 && hcp >= 11) || (length >= 6 && hcp >= 12)))
                || (6 <= hcp && hcp <= 7 && suit_hcp >= 6 && !am_vulnerable)
                || (SW.OVC1_SIX && length >= 6 && (s == HEARTS || s == SPADES) && 8 <= hcp && hcp <= 10)
            {
                return Ok(bid(level, s, false, &format!("1{} natural overcall", sc(s))));
            }
        } else if level == 2 {
            let ok = if am_vulnerable {
                (length >= 6 && suit_hcp >= 5 && hcp >= 11) || (length >= 5 && suit_hcp >= 8 && hcp >= 11) || (length >= 6 && suit_hcp >= 3 && hcp >= 11)
            } else {
                (length >= 6 && suit_hcp >= 4 && hcp >= 10)
                    || (length >= 5 && suit_hcp >= 6 && hcp >= 10)
                    || (length >= 6 && suit_hcp >= 2 && hcp >= 12)
                    || (length >= 6 && suit_hcp >= 3 && hcp >= 11)
            };
            let ok = ok || (crate::fixes::on("OVC2_GOOD5") && length >= 5 && suit_hcp >= 6 && hcp >= 12);
            if ok && hcp <= 16 {
                return Ok(bid(level, s, false, &format!("2{} natural overcall ({})", sc(s), if am_vulnerable { "vul" } else { "nvul" })));
            }
        }
    }

    let contract_level = if state.last_level == 0 { op.level } else { state.last_level };
    if hcp >= 12 && sl(e, ops) <= 2 && contract_level <= 3 {
        let unbid_lengths: Vec<i64> = unbid.iter().map(|&s| sl(e, s)).collect();
        if hcp >= 17 && state.my_bids.is_empty() {
            let n_2card = unbid_lengths.iter().filter(|&&l| l == 2).count();
            if n_2card <= 1 && *unbid_lengths.iter().min().unwrap() >= 2 {
                return Ok(double(&format!("Strong takeout X ({hcp} HCP, plan strong rebid showing extras)")));
            }
        }
        let theirs_long = state.suit_bid_by_opps.iter().any(|&x| sl(e, x) >= 4);
        let twice = SW.X_TWICE && hcp <= 13 && state.my_bids.iter().any(|b| b.is_double);
        if unbid_lengths.iter().all(|&l| l >= 3) && !theirs_long && !twice {
            return Ok(double("Takeout double"));
        }
    }

    let rho_seat = three_next(state.seat);
    let opener_is_rho = state.opener_seat == Some(rho_seat);
    let opener_1d_is_catchall = system.strong_open_call == "1C" && op.level == 1 && ops == DIAMONDS;
    let sandwich = !opener_is_rho
        && state.partner_bids.is_empty()
        && state.rho_bids.len() == 1
        && state.rho_bids[0].level == 1
        && !is_nt_or_none(state.rho_bids[0].suit)
        && state.my_bids.is_empty();
    if sandwich {
        let top = &state.rho_bids[0];
        let tops = top.suit.unwrap();
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if s == ops || s == tops {
                continue;
            }
            let six_s = SW.SANDWICH_2S6 && s == SPADES && sl(e, s) == 6 && 6 <= hcp && hcp <= 10;
            if six_s || (sl(e, s) >= 7 && e.suit_hcp[s as usize] >= 5 && 5 <= hcp && hcp <= 10) {
                let lvl = if rk(s)? > rk(tops)? { 2 } else { 3 };
                if lvl <= 3 {
                    let cand = bid(lvl, s, false, &format!("Weak jump overcall: 7-card {}", sc(s)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
    }
    if opener_is_rho && !_ijo(system) {
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if s == ops && !opener_1d_is_catchall {
                continue;
            }
            let length = sl(e, s);
            let suit_hcp = e.suit_hcp[s as usize];
            let vul_now = state.vulnerability.is_vulnerable(state.seat);
            let min_suit_hcp = if length == 6 {
                4
            } else if length == 7 {
                if vul_now { 3 } else { 1 }
            } else {
                0
            };
            if length >= 6 && suit_hcp >= min_suit_hcp && 4 <= hcp && hcp <= 10 {
                let level = if s == ops {
                    op.level + 2
                } else if rk(s)? > rk(ops)? {
                    2
                } else {
                    3
                };
                let vul_me = state.vulnerability.is_vulnerable(state.seat);
                if length <= 7 && level >= 3 && hcp <= 6 {
                    continue;
                }
                if length <= 7 && level == 2 && vul_me && hcp <= 5 {
                    continue;
                }
                if length <= 7 && level == 3 && hcp >= 9 && s != ops {
                    let simple = bid(2, s, false, "Overcall: 6+ card suit, 9-10 HCP (too good for a 3-level preempt)");
                    if legal(state, &simple)? {
                        return Ok(simple);
                    }
                }
                if SW.WJO_SHAPE
                    && length == 6
                    && ((level >= 3 && sl(e, ops) >= 3) || [HEARTS, SPADES].iter().any(|&m| m != s && m != ops && sl(e, m) >= 4))
                {
                    return Ok(passb(&format!("No weak jump overcall: six {} with length in their suit or a side major", sc(s))));
                }
                if level <= 4 {
                    return Ok(bid(level, s, false, "Weak jump overcall"));
                }
            }
        }
    }

    if hcp >= 17 {
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            if s == ops {
                continue;
            }
            if sl(e, s) >= 6 && e.suit_hcp[s as usize] >= 5 {
                let level = cheapest_legal_level(s)?;
                if level <= 3 {
                    return Ok(bid(level, s, false, &format!("Strong {level}{} overcall ({hcp} HCP, good 6+ suit; rebid shows extras)", sc(s))));
                }
            }
        }
    }

    if state.my_bids.is_empty() && contract_level <= 2 && sl(e, ops) <= 3 {
        let unbid_lengths: Vec<i64> = unbid.iter().map(|&s| sl(e, s)).collect();
        let n_short = unbid_lengths.iter().filter(|&&n| n <= 2).count();
        let mn = *unbid_lengths.iter().min().unwrap();
        if (hcp >= 15 && mn >= 3) || (hcp >= 16 && n_short <= 1 && mn >= 2) {
            return Ok(double(&format!("Takeout X ({hcp} HCP, no better call)")));
        }
    }

    Ok(passb(""))
}

pub fn _opener_rebid(state: &AuctionState, e: &HandEval, system: &BiddingSystem, nt_after_1c: i64) -> Result<Bid, String> {
    let op_opt = state.opening_bid.as_ref();
    let me = state.seat;
    let pd = seat_partner(me);
    let hcp = e.hcp;
    let strong_club = _strong_club(system);

    if let Some(op) = op_opt {
        if op.level == 1
            && state.my_bids.len() == 1
            && state.partner_bids.len() == 1
            && state.partner_bids[0].level == 1
            && is_major(state.partner_bids[0].suit)
            && state.partner_bids[0].suit != op.suit
            && state.last_non_pass.as_ref().is_some_and(|(s, b)| *s != me && *s != pd && !b.is_double)
        {
            let m = state.partner_bids[0].suit.unwrap();
            let sup = sl(e, m);
            let ov = &state.last_non_pass.as_ref().unwrap().1;
            if SW.SUPPORT_X_FIRST
                && sup == 3
                && system.has("comp.support_double")
                && strong_club
                && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS))
                && hcp >= 10
                && ov.level <= 2
                && ov.suit.is_some()
                && ov.suit != op.suit
            {
                return Ok(double(&format!("Support double — exactly 3-card {}", sc(m))));
            }
            if sup >= 3 {
                let mut lvl = _cheapest_level_over_auction(state, m)?;
                if sup >= 4 && hcp >= 15 {
                    lvl += 1;
                }
                if lvl <= 3 {
                    let cand = bid(lvl, m, false, &format!("{lvl}{}: {sup}-card support for partner over the overcall", sc(m)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
    }

    if let Some(op) = op_opt {
        if op.level == 1
            && op.suit != Some(NOTRUMP)
            && state.opp_overcalled
            && state.my_bids.len() == 1
            && state.partner_bids.len() == 1
            && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd)
            && !_partner_is_passed_hand(state)
        {
            let pl = &state.partner_bids[0];
            let truscott = crate::fixes::on("TRUSCOTT_REBID")
                && pl.level == 2
                && pl.suit == Some(NOTRUMP)
                && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS))
                && system.has("resp.minor.truscott_2nt")
                && state.lho_bids.len() == 1
                && state.lho_bids[0].is_double;
            if truscott {
                let m = op.suit.unwrap();
                if hcp >= 15 && (e.is_balanced || e.is_semi_balanced) {
                    return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP balanced opposite partner's Truscott 2NT (8-12, four {})", sc(m))));
                }
                if hcp >= 15 {
                    return Ok(bid(5, m, false, &format!("5{}: {hcp} HCP opposite partner's Truscott 2NT (8-12, four {})", sc(m), sc(m))));
                }
                return Ok(bid(3, m, false, &format!("3{}: minimum opposite partner's Truscott 2NT (8-12, four {})", sc(m), sc(m))));
            }
            if pl.level == 2 && pl.suit == Some(NOTRUMP) {
                if hcp >= 14 && (e.is_balanced || e.is_semi_balanced) {
                    return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} opposite partner's natural 2NT")));
                }
                for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                    if Some(x) != op.suit && !state.suit_bid_by_opps.contains(&x) && sl(e, x) >= 5 {
                        return Ok(bid(3, x, false, &format!("3{}: second 5-card suit over partner's 2NT", sc(x))));
                    }
                }
                if let Some(os) = op.suit {
                    if sl(e, os) >= 6 {
                        return Ok(bid(3, os, false, &format!("3{}: 6-card suit", sc(os))));
                    }
                }
                if hcp >= 14 {
                    return Ok(bid(3, NOTRUMP, false, &format!("3NT: {hcp} HCP")));
                }
                return Ok(passb("Minimum: pass partner's natural 2NT"));
            }
            if !is_nt_or_none(pl.suit)
                && pl.suit != op.suit
                && pl.level == 3
                && is_major(op.suit)
                && op.suit.is_some_and(|os| sl(e, os) >= 6)
                && hcp >= 16
            {
                let os = op.suit.unwrap();
                let cand = bid(4, os, false, &format!("4{}: {hcp} HCP, 6-card suit, partner forcing", sc(os)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    if let Some(op) = op_opt {
        if op.suit != Some(NOTRUMP)
            && op.level == 1
            && state.my_bids.len() == 2
            && state.my_bids[1].level == 1
            && state.my_bids[1].suit == Some(NOTRUMP)
            && state.partner_bids.last().is_some_and(|b| b.level == 2 && b.suit == Some(NOTRUMP))
            && state.last_non_pass.as_ref().is_some_and(|(s, _)| *s == pd)
        {
            let five = e.suit_lengths.iter().any(|&n| n >= 5);
            let lo = if SW.NT_REBID_ACCEPT && !strong_club { 13 } else { 14 };
            if hcp >= lo || (hcp == 13 && five) {
                return Ok(bid(3, NOTRUMP, false, &format!("Accept 2NT invite ({hcp} HCP, top of 12-14)")));
            }
            return Ok(passb(&format!("Decline 2NT invite ({hcp} HCP)")));
        }
    }

    if let Some(op) = op_opt {
        if op.level == 1
            && op.suit == Some(NOTRUMP)
            && state.my_bids.len() == 1
            && state.partner_bids.len() == 1
            && state.partner_bids[0].level == 2
            && state.partner_bids[0].suit == Some(NOTRUMP)
        {
            let nonpass: Vec<&(Seat, Bid)> = state.bids.iter().filter(|(_, b)| !b.is_pass).collect();
            let idx = nonpass.iter().position(|(s, _)| *s == pd);
            if let Some(idx) = idx {
                if idx >= 2 && nonpass[idx - 1].0 != me && nonpass[idx - 1].0 != pd && nonpass[idx - 1].1.level == 2 && !is_nt_or_none(nonpass[idx - 1].1.suit) {
                    let cand = bid(3, CLUBS, true, "Lebensohl: complete partner's 2NT relay with 3C");
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
        }
    }

    if let Some(op) = op_opt {
        if op.level == 1 && op.suit == Some(NOTRUMP) && state.my_bids.len() == 1 && state.partner_bids.len() == 1 {
            let pl = &state.partner_bids[0];
            let theirs: Vec<&Bid> = state.rho_bids.iter().chain(state.lho_bids.iter()).filter(|b| !(b.is_pass || b.is_double || b.is_redouble)).collect();
            if !theirs.is_empty() && theirs[0].level == 2 && theirs[0].suit == pl.suit && pl.level == 3 && !is_nt_or_none(pl.suit) {
                let x = pl.suit.unwrap();
                for m in [HEARTS, SPADES] {
                    if m != x && sl(e, m) >= 4 {
                        let mut cand = bid(3, m, false, &format!("Answer the Stayman cue-bid: 4 {}", sc(m)));
                        if !legal(state, &cand)? {
                            cand = bid(4, m, false, &format!("Answer the Stayman cue-bid: 4 {}", sc(m)));
                        }
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                }
                let why = format!("Answer the Stayman cue-bid: no major{}", if _has_stopper(e, x) { format!(", {} stopped", sc(x)) } else { String::new() });
                let cand = bid(3, NOTRUMP, false, &why);
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    if let Some(op) = op_opt {
        if SW.RAISE_1C1M
            && system.strong_open_call == "1C"
            && op.level == 1
            && op.suit == Some(CLUBS)
            && state.my_bids.len() == 2
            && state.partner_bids.len() == 2
            && state.partner_bids[0].level == 1
            && is_major(state.partner_bids[0].suit)
            && state.my_bids[1].level == 2
            && state.my_bids[1].suit == state.partner_bids[0].suit
            && !state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b| !b.is_pass)
        {
            let m = state.partner_bids[0].suit.unwrap();
            let pl = &state.partner_bids[1];
            let mut slam = hcp >= 19 || (hcp >= 17 && e.controls >= 6);
            if SW.P1C_RAISE_SLAM {
                slam = hcp >= 21;
                if pl.level == 3 && pl.suit == Some(NOTRUMP) && e.is_balanced && !slam {
                    return Ok(passb(&format!("Precision 1C-1x-2{}-3NT: balanced, pass", sc(m))));
                }
            }
            if !(pl.is_double || pl.is_redouble || pl.is_pass) && !(pl.level == 4 && pl.suit == Some(NOTRUMP)) && pl.level <= 4 {
                if pl.level == 4 && pl.suit == Some(m) {
                    if hcp >= 21 && !_slam_already_explored(state) {
                        return Ok(bid(4, NOTRUMP, true, &format!("RKC for {}: {hcp} HCP opposite partner's game bid", sc(m))));
                    }
                    return Ok(passb(&format!("Precision 1C-1{c}-2{c}-4{c}: partner's minimum", c = sc(m))));
                }
                if slam && !_slam_already_explored(state) {
                    return Ok(bid(4, NOTRUMP, true, &format!("RKC for {}: trumps agreed, {hcp} HCP, {} controls", sc(m), e.controls)));
                }
                let cand = bid(4, m, false, &format!("Precision 1C-1{c}-2{c}: game", c = sc(m)));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
    }

    let pb: &Vec<Bid> = &state.partner_bids;
    let opps_acted = state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b| !b.is_pass);
    let raised_it = state.my_bids.len() >= 2
        && !pb.is_empty()
        && state.my_bids.last().unwrap().level == 2
        && state.my_bids.last().unwrap().suit == pb.last().unwrap().suit;
    if pb.len() >= 2
        && (hcp >= 16 || (raised_it && hcp >= 14))
        && !opps_acted
        && is_major(pb.last().unwrap().suit)
        && pb.last().unwrap().level == 3
        && pb[..pb.len() - 1].iter().any(|x| x.suit == pb.last().unwrap().suit && x.level == 1)
        && sl(e, pb.last().unwrap().suit.unwrap()) >= 2
    {
        let ps = pb.last().unwrap().suit.unwrap();
        return Ok(bid(4, ps, false, &format!("Accept invitational jump: 4{} ({hcp} HCP + {} support)", sc(ps), sl(e, ps))));
    }

    if state.partner_bids.is_empty() {
        let already_doubled = state.my_bids.iter().any(|b| b.is_double);
        if already_doubled {
            return Ok(passb("Partner couldn't act after my X — don't escalate"));
        }
        let Some(op) = op_opt else { return Ok(passb("")) };
        let is_precision_1c = system.strong_open_call == "1C" && op.level == 1 && op.suit == Some(CLUBS);
        let opps_acted = state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b| !b.is_pass);
        let mut opps_suit: Option<Suit> = None;
        for b in state.lho_bids.iter().chain(state.rho_bids.iter()).rev() {
            if !is_nt_or_none(b.suit) && !b.is_pass {
                opps_suit = b.suit;
                break;
            }
        }
        if is_precision_1c && opps_acted && state.my_bids.len() == 1 {
            let last_lvl = if state.last_level == 0 { 1 } else { state.last_level };
            let last_suit = state.last_suit_bid;
            let nt_lvl = if last_suit.is_none() || rk(NOTRUMP)? > rko(last_suit)? { last_lvl } else { last_lvl + 1 };
            if SW.P1C_BOTH_OPPS {
                let both_acted = state.lho_bids.iter().any(|b| !b.is_pass) && state.rho_bids.iter().any(|b| !b.is_pass);
                let long_red = [SPADES, HEARTS, DIAMONDS].iter().any(|&x| sl(e, x) >= 5);
                let clubs_lvl = if last_suit.is_none() || rk(CLUBS)? > rko(last_suit)? { last_lvl } else { last_lvl + 1 };
                if sl(e, CLUBS) >= 5 && !long_red && clubs_lvl <= (if both_acted { 2 } else { 3 }) {
                    let cand = bid(clubs_lvl, CLUBS, false, &format!("Precision 1C-(opps)-P: natural {}-card clubs ({hcp} HCP)", sl(e, CLUBS)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
                if both_acted && hcp <= 19 && !long_red {
                    return Ok(passb(&format!("Precision 1C-(opps)-P: both opponents bid, {hcp} HCP — pass")));
                }
            }
            if e.is_balanced {
                let has_stopper = opps_suit.map_or(true, |s| _has_stopper(e, s));
                if has_stopper {
                    if 16 <= hcp && hcp <= 19 && nt_lvl <= 2 {
                        let c = match opps_suit {
                            Some(s) if s != SPADES || crate::fixes::on("SPADE_STOPPER_TEXT") => sc(s).to_string(),
                            _ => "no".to_string(),
                        };
                        return Ok(bid(nt_lvl, NOTRUMP, false, &format!("Precision 1C-(opps)-P: 16-19 balanced, {c} stopper")));
                    }
                    if 20 <= hcp && hcp <= 21 && nt_lvl <= 3 {
                        return Ok(bid(nt_lvl.max(2), NOTRUMP, false, "Precision 1C-(opps)-P: 20-21 balanced"));
                    }
                    if hcp >= 22 && nt_lvl <= 3 {
                        return Ok(bid(3, NOTRUMP, false, "Precision 1C-(opps)-P: 22+ balanced"));
                    }
                }
            }
            for major in [SPADES, HEARTS] {
                if sl(e, major) >= 5 {
                    let lvl = if last_suit.is_none() || rk(major)? > rko(last_suit)? { last_lvl } else { last_lvl + 1 };
                    if 1 <= lvl && lvl <= 4 {
                        return Ok(bid(lvl, major, false, &format!("Precision 1C-(opps)-P: 5+ {} ({hcp} HCP)", sc(major))));
                    }
                }
            }
            if sl(e, DIAMONDS) >= 5 {
                let lvl = if last_suit.is_none() || rk(DIAMONDS)? > rko(last_suit)? { last_lvl } else { last_lvl + 1 };
                if 2 <= lvl && lvl <= 4 {
                    return Ok(bid(lvl, DIAMONDS, false, &format!("Precision 1C-(opps)-P: 5+ ♦ ({hcp} HCP)")));
                }
            }
            if let Some(os) = opps_suit {
                if sl(e, os) <= 2 && hcp >= 16 {
                    return Ok(double(&format!("Precision 1C-(opps)-P: takeout X — short in opps' {}, strong ({hcp} HCP)", sc(os))));
                }
            }
        }
        let any_opp_bid = !state.rho_bids.is_empty() || !state.lho_bids.is_empty();
        if any_opp_bid {
            let mut opp_suit: Option<Suit> = None;
            for (s_, b) in state.bids.iter().rev() {
                if *s_ != me && *s_ != pd && !b.is_pass && !b.is_double && !b.is_redouble && !is_nt_or_none(b.suit) && !state.suit_bid_by_me.contains(&b.suit.unwrap()) {
                    opp_suit = b.suit;
                    break;
                }
            }
            let seq_: Vec<&(Seat, Bid)> = state.bids.iter().filter(|(_, b)| !b.is_pass).collect();
            if SW.REOPEN_SIDE4
                && opp_suit.is_some()
                && !is_nt_or_none(op.suit)
                && seq_.len() == 2
                && seq_[0].0 == me
                && seq_[1].0 != me
                && seq_[1].0 != pd
                && !(seq_[1].1.is_double || seq_[1].1.is_redouble)
                && seq_[1].1.suit == opp_suit
                && seq_[1].1.level <= 2
                && sl(e, op.suit.unwrap()) == 6
            {
                let os = op.suit.unwrap();
                let mut side: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].iter().copied().filter(|&x| x != os && Some(x) != opp_suit && sl(e, x) >= 4).collect();
                side.sort_by_key(|&x| -sl(e, x));
                for x in side {
                    let cand = bid(2, x, false, &format!("2{}: reopening with a six-card {} and four {}", sc(x), sc(os), sc(x)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
            if let Some(osu) = opp_suit {
                if !is_nt_or_none(op.suit) && sl(e, op.suit.unwrap()) >= 6 {
                    let os = op.suit.unwrap();
                    let last_lvl = if state.last_level == 0 { 1 } else { state.last_level };
                    let mut lvl = if rk(os)? > rk(osu)? { last_lvl } else { last_lvl + 1 };
                    if hcp >= 15 && lvl < 4 {
                        lvl += 1;
                    }
                    let cand = bid(lvl, os, false, &format!("{lvl}{}: rebid {}-card suit, not X", sc(os), sl(e, os)));
                    let once = state.my_bids.iter().filter(|b| b.suit == Some(os)).count() == 1;
                    let long_ = sl(e, os);
                    let short_theirs = sl(e, osu) <= 1;
                    let ok;
                    if once {
                        let mut ok_ = lvl <= 2 || (lvl == 3 && (hcp >= 15 || long_ >= 7)) || (lvl == 4 && (hcp >= 15 || long_ >= 7));
                        if SW.PREEMPT_ONCE && hcp <= 11 && lvl >= 3 {
                            ok_ = false;
                        }
                        ok = ok_;
                    } else {
                        ok = lvl <= 5 && long_ >= 7 && short_theirs;
                    }
                    if ok && legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
            if opp_suit.is_some() && hcp <= 16 && !(SW.NT_NO_2ND && op.suit == Some(NOTRUMP)) {
                for x in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                    if Some(x) != op.suit && Some(x) != opp_suit && sl(e, x) >= 5 {
                        let lvl = _cheapest_level_over_auction(state, x)?;
                        if lvl <= 2 || (lvl == 3 && hcp >= 15) {
                            let cand = bid(lvl, x, false, &format!("{lvl}{}: show 5-card second suit", sc(x)));
                            if legal(state, &cand)? {
                                return Ok(cand);
                            }
                        }
                    }
                }
            }
            let opp_calls_: Vec<(usize, &Bid)> = state
                .bids
                .iter()
                .enumerate()
                .filter(|(_, (s_, b))| *s_ != me && *s_ != pd && !b.is_pass && !b.is_double && !b.is_redouble)
                .map(|(i, (_, b))| (i, b))
                .collect();
            let their_raise3 = opp_suit.is_some()
                && opp_calls_.len() >= 2
                && opp_calls_.last().unwrap().1.level == 3
                && opp_calls_.last().unwrap().1.suit == opp_suit
                && opp_calls_.last().unwrap().0 == state.bids.len() - 1
                && opp_calls_.iter().filter(|(_, b)| b.suit == opp_suit).count() >= 2;
            if let Some(osu) = opp_suit {
                let lim = if SW.REOPEN_SHORT { 1 } else { 2 };
                let need = if SW.REOPEN_RAISE3 && their_raise3 { 16 } else { 13 };
                let ll = if state.last_level == 0 { 1 } else { state.last_level };
                if sl(e, osu) <= lim && hcp >= need && ll <= 3 {
                    return Ok(double(&format!("Reopening X: 13+ HCP, short in opps' {}", sc(osu))));
                }
            }
            if hcp >= 14 && !is_nt_or_none(op.suit) {
                let os = op.suit.unwrap();
                let mut best_suit: Option<Suit> = None;
                let mut best_len = 0;
                for s in [CLUBS, DIAMONDS, HEARTS, SPADES] {
                    if s == os {
                        continue;
                    }
                    let n_in_s = sl(e, s);
                    if n_in_s > best_len {
                        best_len = n_in_s;
                        best_suit = Some(s);
                    }
                }
                if let Some(bs_) = best_suit {
                    if best_len >= 6 {
                        let lvl = if opp_suit.is_none() || rk(bs_)? > rko(opp_suit)? { 2 } else { 3 };
                        if lvl <= 3 {
                            return Ok(bid(lvl, bs_, false, &format!("{lvl}{}: reopen with 6+ side suit ({hcp} HCP)", sc(bs_))));
                        }
                    }
                }
            }
        }
        return Ok(passb(""));
    }

    let p_last = state.partner_bids.last().unwrap();
    let op = op_opt.ok_or("AttributeError: 'NoneType' object has no attribute 'level'")?;
    let op_nt = op.suit == Some(NOTRUMP);
    let pls = p_last.suit;

    if let Some(b) = _stayman_3s_slam_try(state, e, op, p_last) {
        return Ok(b);
    }
    if let Some(b) = _jacoby_3m_cont(state, e, op, p_last, system) {
        return Ok(b);
    }

    if system.strong_open_call == "1C" {
        if op.level == 1 && op.suit == Some(CLUBS) {
            return _precision_1c_rebid(state, e, p_last, system);
        }
        if op.level == 2 && op.suit == Some(CLUBS) {
            return Ok(_precision_2c_rebid(state, e, p_last));
        }
        if op.level == 2 && op.suit == Some(DIAMONDS) && system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter")) {
            return Ok(_precision_2d_rebid(state, e, p_last));
        }
    }

    if op.level == 1 && op_nt && p_last.level == 2 && pls == Some(CLUBS) {
        if sl(e, HEARTS) == 4 && sl(e, SPADES) == 4 {
            if system.has("nt.stayman_2nt_with_both_majors") {
                return Ok(bid(2, NOTRUMP, true, "Stayman: both majors (2NT)"));
            }
            return Ok(bid(2, HEARTS, false, "Stayman: 4 hearts (and 4 spades available)"));
        }
        if sl(e, HEARTS) == 4 {
            return Ok(bid(2, HEARTS, false, "Stayman: 4 hearts"));
        }
        if sl(e, SPADES) == 4 {
            return Ok(bid(2, SPADES, false, "Stayman: 4 spades"));
        }
        let opp_bid = state.bids.iter().any(|(s_, b)| *s_ != me && *s_ != pd && !b.is_pass);
        if SW.STAYMAN_5M && strong_club && !opp_bid {
            for m in [SPADES, HEARTS] {
                if sl(e, m) == 5 {
                    return Ok(bid(3, m, false, &format!("Stayman: five-card {c} (3{c})", c = sc(m))));
                }
            }
        }
        return Ok(bid(2, DIAMONDS, true, "Stayman: no 4cM"));
    }

    if op.level == 1 && op_nt && !_nt_transfers(NtSys::Plain(system), "1NT") && state.my_bids.len() == 1 && state.partner_bids.len() == 1 && !p_last.is_double && pls.is_some() {
        let ps = pls.unwrap();
        if p_last.level == 2 && (ps == DIAMONDS || ps == HEARTS || ps == SPADES) {
            return Ok(passb(&format!("Pass 1NT-2{}: weak takeout", sc(ps))));
        }
        if p_last.level == 3 && (ps == HEARTS || ps == SPADES) {
            if sl(e, ps) >= 3 {
                return Ok(bid(4, ps, false, &format!("4{}: three-card support", sc(ps))));
            }
            return Ok(bid(3, NOTRUMP, false, "3NT: no three-card support"));
        }
        if p_last.level == 3 && (ps == CLUBS || ps == DIAMONDS) {
            let m = ps;
            if hcp >= system.one_nt_max_hcp - 1 && (flag(&e.has_ace, m) || flag(&e.has_king, m) || flag(&e.has_queen, m)) {
                return Ok(bid(3, NOTRUMP, false, &format!("3NT: maximum with a {} honour", sc(m))));
            }
            return Ok(passb(&format!("Pass 3{}: invitation declined", sc(m))));
        }
    }

    if op.level == 1
        && op_nt
        && p_last.level == 2
        && is_major(pls)
        && state.my_bids.len() == 1
        && system.has("comp.1nt_landy_cue_is_stopper")
        && state.bids.iter().any(|(s_, b)| *s_ != me && *s_ != pd && _is_call(b, 2, CLUBS))
    {
        if state.rho_bids.last().is_some_and(|b| !b.is_pass) {
            return Ok(passb(&format!("Pass: partner's 2{} over Landy shows a stopper", sc(pls.unwrap()))));
        }
        if hcp >= system.one_nt_max_hcp {
            return Ok(bid(3, NOTRUMP, false, "3NT: maximum, partner stops their major"));
        }
        return Ok(bid(2, NOTRUMP, false, "2NT: partner's 2M over Landy shows a stopper"));
    }

    if SW.NT1_JUMPS && op.level == 1 && op_nt && state.partner_bids.len() == 1 && !state.opp_overcalled && nt_after_1c == 0 {
        if p_last.level == 2 && pls == Some(SPADES) && system.has("nt.minor_transfer_2s_for_minors") {
            return Ok(bid(3, CLUBS, true, "3C: completing the 2S minor relay"));
        }
        if p_last.level == 3 && (pls == Some(CLUBS) || pls == Some(DIAMONDS)) && system.has("nt.3minor_invitational") {
            let ps = pls.unwrap();
            if [CLUBS, DIAMONDS, HEARTS, SPADES].iter().filter(|&&x| x != ps).all(|&x| _has_stopper(e, x)) {
                return Ok(bid(3, NOTRUMP, false, &format!("3NT: accepting the 3{} invitation, other suits stopped", sc(ps))));
            }
            return Ok(passb(&format!("Pass 1NT-3{}: invitational, a suit unstopped", sc(ps))));
        }
        if p_last.level == 3 && is_major(pls) && system.has("nt.3major_three_suiter") {
            let m = pls.unwrap();
            let om = if m == HEARTS { SPADES } else { HEARTS };
            if sl(e, om) >= 4 {
                return Ok(bid(4, om, false, &format!("4{}: four-card fit with the three-suiter", sc(om))));
            }
            if _has_stopper(e, m) {
                return Ok(bid(3, NOTRUMP, false, &format!("3NT: {} stopped opposite the three-suiter", sc(m))));
            }
            let mm = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
            return Ok(bid(5, mm, false, &format!("5{}: no {} stopper opposite the three-suiter", sc(mm), sc(m))));
        }
    }

    let xfer_first = state.my_bids.iter().filter(|b| !b.is_pass).count() == 1 && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 1;
    if SW.TRANSFER_ONCE
        && xfer_first
        && op.level == 1
        && op_nt
        && p_last.level == 2
        && (pls == Some(DIAMONDS) || pls == Some(HEARTS))
        && state.bids.last().is_some_and(|(_, b)| !b.is_pass && !b.is_double && !b.is_redouble)
    {
        let m = if pls == Some(DIAMONDS) { HEARTS } else { SPADES };
        if sl(e, m) >= 4 {
            let lv = _cheapest_level_over_auction(state, m)?;
            if lv <= 3 {
                return Ok(bid(lv, m, false, &format!("Transfer over their bid: four {}", sc(m))));
            }
        }
        return Ok(passb("Transfer over their bid: pass without four"));
    }
    if SW.XFER_PASSED
        && xfer_first
        && op.level == 1
        && state.bids.iter().filter(|(s_, _)| *s_ == me).count() >= 2
        && op_nt
        && p_last.level == 2
        && (pls == Some(DIAMONDS) || pls == Some(HEARTS))
    {
        let m = if pls == Some(DIAMONDS) { HEARTS } else { SPADES };
        let lv = _cheapest_level_over_auction(state, m)?;
        if sl(e, m) >= 4 && lv <= 3 {
            return Ok(bid(lv, m, false, &format!("Transfer, passed over their bid: compete with four {}", sc(m))));
        }
        return Ok(passb("Transfer, passed over their bid: pass"));
    }
    let mine_nb: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    if SW.TRANSFER_ONCE
        && op.level == 1
        && op_nt
        && mine_nb.len() == 2
        && state.partner_bids.iter().filter(|b| !b.is_pass).count() == 1
        && p_last.level == 2
        && (pls == Some(DIAMONDS) || pls == Some(HEARTS))
        && mine_nb[1].suit == Some(if pls == Some(DIAMONDS) { HEARTS } else { SPADES })
    {
        let m = mine_nb[1].suit.unwrap();
        if sl(e, m) >= 4 {
            let lv = _cheapest_level_over_auction(state, m)?;
            if lv <= 3 && legal(state, &bid(lv, m, false, ""))? {
                return Ok(bid(lv, m, false, &format!("Compete in partner's {}: four trumps", sc(m))));
            }
        }
        return Ok(passb("Transfer completed: pass"));
    }
    if op.level == 1 && op_nt && p_last.level == 2 && (xfer_first || !SW.TRANSFER_ONCE) {
        let sup_ok = nt_after_1c == 0;
        if pls == Some(DIAMONDS) {
            if sup_ok && hcp == 17 && sl(e, HEARTS) >= 4 {
                return Ok(bid(3, HEARTS, true, "Super-accept (max + 4 hearts)"));
            }
            return Ok(bid(2, HEARTS, false, "Accept transfer to hearts"));
        }
        if pls == Some(HEARTS) {
            if sup_ok && hcp == 17 && sl(e, SPADES) >= 4 {
                return Ok(bid(3, SPADES, true, "Super-accept (max + 4 spades)"));
            }
            return Ok(bid(2, SPADES, false, "Accept transfer to spades"));
        }
    }

    if op.level == 2 && op_nt && p_last.level == 3 {
        if pls == Some(CLUBS) {
            let has_4s = sl(e, SPADES) >= 4;
            let has_4h = sl(e, HEARTS) >= 4;
            if has_4s && has_4h {
                return Ok(bid(3, SPADES, true, "2NT-Stayman: 4 spades (and 4 hearts)"));
            }
            if has_4s {
                return Ok(bid(3, SPADES, true, "2NT-Stayman: 4 spades"));
            }
            if has_4h {
                return Ok(bid(3, HEARTS, true, "2NT-Stayman: 4 hearts"));
            }
            return Ok(bid(3, DIAMONDS, true, "2NT-Stayman: no 4-card major"));
        }
        if !_nt_transfers(NtSys::Plain(system), "2NT") {
            if is_major(pls) && state.partner_bids.len() == 1 {
                let ps = pls.unwrap();
                if sl(e, ps) >= 3 {
                    return Ok(bid(4, ps, false, &format!("4{}: three-card support", sc(ps))));
                }
                return Ok(bid(3, NOTRUMP, false, "3NT: no three-card support"));
            }
        }
        let nt_max = system.two_nt_max_hcp;
        let is_max = hcp >= nt_max;
        if pls == Some(DIAMONDS) {
            if is_max && sl(e, HEARTS) >= 4 {
                return Ok(bid(4, HEARTS, false, &format!("Super-accept transfer: 4+ hearts + max 2NT ({hcp})")));
            }
            return Ok(bid(3, HEARTS, false, "Accept Jacoby transfer to hearts (over 2NT)"));
        }
        if pls == Some(HEARTS) {
            if is_max && sl(e, SPADES) >= 4 {
                return Ok(bid(4, SPADES, false, &format!("Super-accept transfer: 4+ spades + max 2NT ({hcp})")));
            }
            return Ok(bid(3, SPADES, false, "Accept Jacoby transfer to spades (over 2NT)"));
        }
        if SW.NT2_MINORS && pls == Some(SPADES) && state.partner_bids.len() == 1 && system.has("nt2.transfers.3s_for_minors") {
            let m = if sl(e, CLUBS) >= sl(e, DIAMONDS) { CLUBS } else { DIAMONDS };
            return Ok(bid(4, m, false, &format!("4{}: my better minor over 2NT-3S (minors)", sc(m))));
        }
    }

    if op_nt
        && (op.level == 1 || op.level == 2)
        && state.partner_bids.len() == 1
        && p_last.level == 4
        && (pls == Some(DIAMONDS) || pls == Some(HEARTS))
        && state.bids.iter().filter(|(_, b)| !(b.is_pass || b.is_double)).count() == 2
        && (system.has("nt.texas") || system.has("nt.south_african_texas"))
    {
        let major = if pls == Some(DIAMONDS) { HEARTS } else { SPADES };
        return Ok(bid(4, major, false, &format!("Complete Texas transfer to {}", sc(major))));
    }

    if op_nt
        && op.level == 1
        && state.partner_bids.len() == 1
        && state.my_bids.len() == 1
        && p_last.level == 2
        && pls == Some(SPADES)
        && !state.opp_overcalled
        && system.has("nt.minor_transfer_2s_for_clubs")
    {
        return Ok(bid(3, CLUBS, true, "Complete the transfer to clubs"));
    }
    if op_nt && op.level == 1 && state.partner_bids.len() == 1 && state.my_bids.len() == 1 && !state.opp_overcalled && pls.is_some() {
        if p_last.level == 3 && pls == Some(CLUBS) && system.has("nt.minor_transfer_3c_for_diamonds") {
            return Ok(bid(3, DIAMONDS, true, "Complete the transfer to diamonds"));
        }
        if p_last.level == 4 && pls == Some(DIAMONDS) && system.has("nt.4d_both_majors") {
            let m = if (sl(e, SPADES), e.suit_hcp[SPADES as usize]) > (sl(e, HEARTS), e.suit_hcp[HEARTS as usize]) { SPADES } else { HEARTS };
            return Ok(bid(4, m, false, &format!("4{}: partner's 4D shows both majors", sc(m))));
        }
    }
    if op_nt
        && op.level == 1
        && state.my_bids.len() == 2
        && _is_call(&state.my_bids[1], 2, NOTRUMP)
        && state.partner_bids.len() == 2
        && _is_call(&state.partner_bids[0], 2, CLUBS)
        && is_major(pls)
        && p_last.level == 3
        && system.has("nt.stayman_2nt_with_both_majors")
    {
        let ps = pls.unwrap();
        if hcp >= system.one_nt_max_hcp - 1 {
            return Ok(bid(4, ps, false, &format!("4{}: accept the invitation", sc(ps))));
        }
        return Ok(passb(&format!("Pass 3{}: minimum", sc(ps))));
    }

    let my_real: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    if SW.SMOLEN_2D
        && op.level == 1
        && op_nt
        && state.partner_bids.len() >= 2
        && _is_call(&state.partner_bids[0], 2, CLUBS)
        && my_real.len() >= 2
        && my_real[1].level == 2
        && is_major(my_real[1].suit)
        && p_last.level == 3
        && pls == my_real[1].suit
        && !state.opp_overcalled
    {
        let m = pls.unwrap();
        if hcp >= system.one_nt_max_hcp - 1 {
            return Ok(bid(4, m, false, &format!("4{}: accept the Stayman invitation", sc(m))));
        }
        return Ok(passb(&format!("Pass 3{}: minimum after Stayman", sc(m))));
    }
    if op.level == 1 && op_nt {
        if state.partner_bids.len() >= 2
            && !(SW.SMOLEN_2D && my_real.len() >= 2 && !_is_call(my_real[1], 2, DIAMONDS))
            && state.partner_bids[0].level == 2
            && state.partner_bids[0].suit == Some(CLUBS)
            && p_last.level == 3
            && is_major(pls)
        {
            let shown_major = pls.unwrap();
            let other_major = if shown_major == HEARTS { SPADES } else { HEARTS };
            if sl(e, other_major) >= 3 {
                let nt_max = system.one_nt_max_hcp;
                if hcp >= nt_max - 1 {
                    if other_major == SPADES {
                        return Ok(bid(3, SPADES, true, &format!("3S preference (Smolen, max NT {hcp} HCP, 3+ S fit) — slam exploration room")));
                    }
                }
                return Ok(bid(4, other_major, false, &format!("Smolen accept: 3+ {}", sc(other_major))));
            }
            return Ok(bid(3, NOTRUMP, false, "Smolen no fit"));
        }
    }

    if op.level == 1
        && op_nt
        && state.my_bids.len() == 2
        && state.partner_bids.len() == 2
        && state.partner_bids[0].level == 2
        && (state.partner_bids[0].suit == Some(DIAMONDS) || state.partner_bids[0].suit == Some(HEARTS))
        && !state.opp_overcalled
    {
        let m = if state.partner_bids[0].suit == Some(DIAMONDS) { HEARTS } else { SPADES };
        if state.my_bids[1].suit == Some(m) && state.my_bids[1].level == 2 {
            let nt_max = system.one_nt_max_hcp;
            let five = e.suit_lengths.iter().any(|&n| n >= 5);
            let mx = hcp >= nt_max - 1 || (hcp >= nt_max - 2 && five);
            let tr = sl(e, m);
            if p_last.level == 2 && pls == Some(NOTRUMP) {
                if mx {
                    return Ok(bid(
                        if tr >= 3 { 4 } else { 3 },
                        if tr >= 3 { m } else { NOTRUMP },
                        false,
                        &format!("Accept transfer invite ({hcp} HCP, {tr} {})", sc(m)),
                    ));
                }
                if tr >= 3 {
                    return Ok(bid(3, m, false, &format!("Decline invite in the {tr}-card fit")));
                }
                return Ok(passb(&format!("Decline transfer invite ({hcp} HCP)")));
            }
            if p_last.level == 3 && pls == Some(m) {
                if mx || (hcp >= nt_max - 2 && tr >= 3) {
                    return Ok(bid(4, m, false, &format!("Accept 6-card invite ({hcp} HCP)")));
                }
                return Ok(passb(&format!("Decline invite ({hcp} HCP)")));
            }
            if p_last.level == 3 && pls == Some(NOTRUMP) {
                if tr >= 3 {
                    if crate::fixes::bid_24r2() && super::nb_l0::_flat_prefers_3nt(e, m) {
                    return Ok(passb(&format!(
                        "Pass 3NT: three {} make an eight-card fit, but my hand is 4-3-3-3 with every other suit stopped, so it has no ruffing value",
                        sc(m)
                    )));
                }
                return Ok(bid(4, m, false, &format!("Choice of games: {tr} {}", sc(m))));
                }
                return Ok(passb("Choice of games: 3NT"));
            }
            if p_last.level == 3 && pls.is_some() && pls != Some(m) && pls != Some(NOTRUMP) {
                if tr >= 3 {
                    return Ok(bid(4, m, false, &format!("Transfer then a new suit (forcing): {tr} {}", sc(m))));
                }
                return Ok(bid(3, NOTRUMP, false, "Transfer then a new suit (forcing): 3NT"));
            }
        }
    }

    if op.level == 2
        && !_strong_two(Some(op), Some(system))
        && (is_major(op.suit) || (op.suit == Some(DIAMONDS) && system.weak_two_diamonds && system.strong_open_call != "1C"))
        && p_last.level == 2
        && pls == Some(NOTRUMP)
    {
        return _weak_two_2nt_rebid(state, e, op, system);
    }

    if op.level == 1 && !op_nt {
        return _opener_suit_rebid(state, e, op, p_last, system);
    }

    if op.level == 2 && op.suit == Some(CLUBS) {
        if SW.STRONG_2C_LATER_FIT
            && state.my_bids.len() >= 2
            && p_last.level == 3
            && is_major(pls)
            && sl(e, pls.unwrap()) >= 4
            && state.partner_bids.iter().filter(|b| b.suit == pls).count() == 1
            && !state.bids.iter().any(|(s_, b)| *s_ != me && *s_ != pd && !b.is_pass)
        {
            let m = pls.unwrap();
            for x in [CLUBS, DIAMONDS] {
                if flag(&e.has_ace, x) || sl(e, x) == 0 {
                    let cand = bid(4, x, true, &format!("4{}: cue-bid, {} fit (4+) after 2C", sc(x), sc(m)));
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
            let cand = bid(4, m, false, &format!("4{c}: 4+ support for partner's 3{c}", c = sc(m)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if p_last.level == 2 && is_major(pls) && sl(e, pls.unwrap()) >= 4 {
            let ps = pls.unwrap();
            return Ok(bid(3, ps, false, &format!("3{c}: 4+ support for partner's positive 2{c} response (slam zone after 2C)", c = sc(ps))));
        }
        if SW.KOKISH_21 && SW.KOKISH_21C && system.name == "TwoOverOne" && p_last.level == 2 && pls == Some(DIAMONDS) {
            let (lh, ls) = (sl(e, HEARTS), sl(e, SPADES));
            let mut sorted = e.suit_lengths.to_vec();
            sorted.sort();
            let flat4441 = sorted == vec![1, 4, 4, 4];
            if (((e.is_balanced && ls < 5) || flat4441) && 24 <= hcp && hcp <= 25) || (lh >= 5 && lh > ls) {
                return Ok(bid(2, HEARTS, true, "Kokish 2H: hearts or a balanced 24+ (2C-2D-2H)"));
            }
        }
        let l = |s: Suit| sl(e, s);
        let mn = if l(DIAMONDS) >= l(CLUBS) { DIAMONDS } else { CLUBS };
        if p_last.level == 2 && pls == Some(DIAMONDS) && l(mn) >= 6 && l(mn) > l(SPADES).max(l(HEARTS)) {
            return Ok(bid(3, mn, false, &format!("Natural rebid 3{} ({} {})", sc(mn), l(mn), sc(mn))));
        }
        if l(SPADES) >= 5 {
            return Ok(bid(2, SPADES, false, "Natural rebid 2S (5+ spades)"));
        }
        if l(HEARTS) >= 5 {
            return Ok(bid(2, HEARTS, false, "Natural rebid 2H (5+ hearts)"));
        }
        if p_last.level == 2 && pls == Some(DIAMONDS) && l(mn) >= 5 && !e.is_balanced {
            return Ok(bid(3, mn, false, &format!("Natural rebid 3{} ({} {})", sc(mn), l(mn), sc(mn))));
        }
        if e.is_balanced && 22 <= hcp && hcp <= 24 {
            return Ok(bid(2, NOTRUMP, false, "22-24 balanced rebid"));
        }
        if e.is_balanced && hcp >= 25 {
            return Ok(bid(3, NOTRUMP, false, "25+ balanced rebid"));
        }
        if SW.S2C_REBID_MINOR {
            if (l(mn) >= 6 || (l(mn) >= 5 && !e.is_balanced)) && l(mn) > l(SPADES).max(l(HEARTS)) {
                let cand = bid(_cheapest_level_over_auction(state, mn)?, mn, false, &format!("Natural rebid {} after 2C ({} {})", sc(mn), l(mn), sc(mn)));
                if cand.level <= 3 && legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if (e.is_balanced || e.is_semi_balanced) && hcp <= 21 {
                let cand = bid(2, NOTRUMP, false, "2NT rebid: balanced 20-21 after 2C");
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
        }
        return Ok(bid(3, NOTRUMP, false, "2C catch-all 3NT (no 5+ major, not balanced)"));
    }

    Ok(passb(""))
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._try_asking_bid_pipeline", |c: &Ctx| Ok(Val::from(_try_asking_bid_pipeline(&c.state, &c.e, &c.system)?))),
    ("native_bidder._try_grand_slam_force_pipeline", |c: &Ctx| Ok(Val::from(_try_grand_slam_force_pipeline(&c.state, &c.e, &c.system)?))),
    ("native_bidder._asker_after_king_response", |c: &Ctx| Ok(Val::Bid(_asker_after_king_response(&c.state, &c.e, &c.system)?))),
    ("native_bidder._advancer_rebid", |c: &Ctx| Ok(Val::from(_advancer_rebid(&c.state, &c.e, &c.system)?))),
    ("native_bidder._overcall_core", |c: &Ctx| Ok(Val::Bid(_overcall_core(&c.state, &c.e, &c.system)?))),
    ("native_bidder._opener_rebid", |c: &Ctx| Ok(Val::Bid(_opener_rebid(&c.state, &c.e, &c.system, 0)?))),
];
