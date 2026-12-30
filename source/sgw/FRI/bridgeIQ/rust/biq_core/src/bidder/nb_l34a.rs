// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::auction_context::{derive_context, TrumpMechanism};
use super::nb_l0::*;
use super::nb_l1a::{_benj_2c_answer, _benj_2c_rebid, _s2_try};
use super::nb_l2::{_benj_2c_second, _benj_2d_answer, _minor_3m_invite_read, _respond_to_1nt_competitive_rules};
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_next, seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;
use std::collections::BTreeSet;

type R = Result<Option<Bid>, String>;
const KEYERR: &str = "KeyError";
const SHDC: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn osc(s: Option<Suit>) -> Result<char, String> {
    s.map(suit_to_char).ok_or_else(|| "AttributeError: NoneType".to_string())
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn rk(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or_else(|| KEYERR.to_string())?)
}
fn li(e: &HandEval, s: Option<Suit>) -> Result<i64, String> {
    match s {
        Some(x) if x < 4 => Ok(e.suit_lengths[x as usize]),
        _ => Err(KEYERR.to_string()),
    }
}
fn hi(e: &HandEval, s: Option<Suit>) -> Result<i64, String> {
    match s {
        Some(x) if x < 4 => Ok(e.suit_hcp[x as usize]),
        _ => Err(KEYERR.to_string()),
    }
}
fn lgd(e: &HandEval, s: Option<Suit>, d: i64) -> i64 {
    match s {
        Some(x) if x < 4 => e.suit_lengths[x as usize],
        _ => d,
    }
}
fn lg(e: &HandEval, s: Option<Suit>) -> i64 {
    lgd(e, s, 0)
}
#[allow(dead_code)]
fn hg(e: &HandEval, s: Option<Suit>) -> i64 {
    match s {
        Some(x) if x < 4 => e.suit_hcp[x as usize],
        _ => 0,
    }
}
fn ace(e: &HandEval, s: Suit) -> bool {
    s < 4 && e.has_ace[s as usize]
}
fn hs(s: Option<Suit>) -> bool {
    s == Some(HEARTS) || s == Some(SPADES)
}
fn cd(s: Option<Suit>) -> bool {
    s == Some(CLUBS) || s == Some(DIAMONDS)
}
fn real(s: Option<Suit>) -> bool {
    s.is_some() && s != Some(NOTRUMP)
}
fn nt(level: i64, why: &str) -> Bid {
    bid(level, NOTRUMP, false, why)
}
fn opps_silent(state: &AuctionState) -> bool {
    !state.lho_bids.iter().chain(state.rho_bids.iter()).any(|b| !b.is_pass)
}

pub fn _trump_set_level(state: &AuctionState) -> Result<Option<(i64, Suit)>, String> {
    let ctx = derive_context(state, None)?;
    Ok(ctx.trump.map(|t| (t.level, t.suit)))
}

pub fn _cuebids_made_so_far(state: &AuctionState, _trump: Suit) -> Result<(Vec<Suit>, Vec<Suit>), String> {
    let ctx = derive_context(state, None)?;
    let get = |s: Seat| -> Vec<Suit> {
        ctx.controls_shown.iter().find(|(x, _)| *x == s).map(|(_, v)| v.clone()).unwrap_or_default()
    };
    Ok((get(state.seat), get(seat_partner(state.seat))))
}

pub fn _is_gerber_4c(state: &AuctionState, for_bid: &Bid) -> Result<bool, String> {
    if !(for_bid.level == 4 && for_bid.suit == Some(CLUBS)) {
        return Ok(false);
    }
    let ctx = derive_context(state, None)?;
    Ok(ctx.last_4c_is_gerber)
}

pub fn _benjamin_auction(state: &AuctionState, e: &HandEval, system: &BiddingSystem, benj_gf: bool) -> R {
    if !_benjamin(Some(system)) {
        return Ok(None);
    }
    if benj_gf {
        let k = _benj_index(state);
        let bal = e.is_balanced || e.is_semi_balanced;
        if let Some(k) = k {
            if state.bids[k].0 == state.seat
                && state.bids.len() == k + 4
                && state.bids[k + 1].1.is_pass
                && state.bids[k + 3].1.is_pass
                && bal
                && state.bids[k + 2].1.suit == Some(NOTRUMP)
            {
                let (lo, hi) = if state.bids[k + 2].1.level == 2 { (8, 10) } else { (11, 13) };
                if e.hcp + lo >= 33 {
                    return Ok(Some(nt(6, &format!("6NT: {} + {}-{} >= 33", e.hcp, lo, hi))));
                }
                if e.hcp + hi >= 33 {
                    return Ok(Some(nt(4, &format!("4NT: quantitative ({} + {}-{})", e.hcp, lo, hi))));
                }
                if state.bids[k + 2].1.level == 2 {
                    return Ok(Some(nt(3, &format!("3NT: {} + {}-{}", e.hcp, lo, hi))));
                }
            }
            if state.bids[k].0 == state.seat
                && state.bids.len() == k + 4
                && bal
                && (24..=27).contains(&e.hcp)
                && !S2_MAJORS.iter().any(|&m| e.suit_lengths[m as usize] >= 5)
            {
                let lvl = if e.hcp <= 25 { 2 } else { 3 };
                let c = _s2_try(
                    &nt(lvl, &format!("{}NT: {} HCP balanced ({})", lvl, e.hcp, if lvl == 2 { "24-25" } else { "26-27" })),
                    state,
                )?;
                if c.is_some() {
                    return Ok(c);
                }
            }
        }
        return Ok(None);
    }
    let Some(k) = _benj_index(state) else { return Ok(None) };
    let op = &state.bids[k].1;
    let rest = &state.bids[k + 1..];
    let opener_me = state.bids[k].0 == state.seat;
    if !opener_me && rest.len() == 1 {
        if op.suit == Some(DIAMONDS) {
            return _benj_2d_answer(state, e).map(Some);
        }
        if rest[0].1.is_pass {
            return Ok(Some(_benj_2c_answer(e)));
        }
        return Ok(None);
    }
    if op.suit != Some(CLUBS)
        || rest.iter().enumerate().any(|(i, (_, b))| b.is_double || b.is_redouble || (b.suit.is_some() && i % 2 == 0))
    {
        return Ok(None);
    }
    let calls: Vec<&Bid> = rest.iter().map(|(_, b)| b).collect();
    if opener_me && calls.len() == 3 && _is_call(calls[1], 2, DIAMONDS) {
        return Ok(Some(_benj_2c_rebid(e)));
    }
    if !opener_me && calls.len() == 5 && _is_call(calls[1], 2, DIAMONDS) {
        return _benj_2c_second(state, e, system, calls[3]);
    }
    Ok(None)
}

pub fn _maybe_initiate_cuebid(state: &AuctionState, e: &HandEval, trump: Suit) -> R {
    if trump != HEARTS && trump != SPADES {
        return Ok(None);
    }
    let ctx = derive_context(state, None)?;
    let Some(t) = ctx.trump.as_ref().filter(|t| t.suit == trump) else { return Ok(None) };
    if t.mechanism == TrumpMechanism::Jacoby2nt {
        return Ok(None);
    }
    let mut fr = _first_round_controls(e);
    fr.remove(&trump);
    if fr.is_empty() {
        return Ok(None);
    }
    let Some(last) = state.bids.iter().rev().map(|(_, b)| b).find(|b| !(b.is_pass || b.is_double || b.is_redouble)) else {
        return Ok(None);
    };
    let Some((lvl, suit)) = _cheapest_cuebid(trump, last.level, last.suit, &fr, &BTreeSet::new()) else { return Ok(None) };
    Ok(Some(bid(
        lvl,
        suit,
        true,
        &format!("Cuebid: 1st-round control in {} (Italian, trump {})", sc(suit), sc(trump)),
    )))
}

pub fn _cue_no_pass(raw: &Bid, state: &AuctionState, _e: &HandEval) -> R {
    if !SW.CUE_NO_PASS || !raw.is_pass || state.partner_bids.is_empty() {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    if state.bids.iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass) {
        return Ok(None);
    }
    let n = state.bids.len();
    if n < 2 || !state.bids[n - 1].1.is_pass {
        return Ok(None);
    }
    let (ps, p) = &state.bids[n - 2];
    if *ps != pd || p.is_pass || p.is_double || p.is_redouble {
        return Ok(None);
    }
    if p.level != 4 || !real(p.suit) {
        return Ok(None);
    }
    let ctx = match derive_context(state, None) {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };
    let mut t: Option<Suit> = ctx.trump.as_ref().map(|t| t.suit);
    if t.is_none() {
        let open_idx = state.bids.iter().position(|(_, b)| !b.is_pass);
        let ours: Vec<(Seat, &Bid)> = state.bids[..n - 2]
            .iter()
            .enumerate()
            .filter(|(i, (s, b))| {
                (*s == me || *s == pd)
                    && !b.is_pass
                    && !b.is_double
                    && !b.is_redouble
                    && real(b.suit)
                    && !(Some(*i) == open_idx && b.alert && cd(b.suit))
            })
            .map(|(_, (s, b))| (*s, b))
            .collect();
        for (i, (s, b)) in ours.iter().enumerate() {
            if ours[..i].iter().any(|(s2, b2)| s2 != s && b2.suit == b.suit) {
                t = b.suit;
                break;
            }
        }
    }
    let Some(tt) = t else { return Ok(None) };
    if tt == NOTRUMP || p.suit == Some(tt) {
        return Ok(None);
    }
    if state.my_bids.iter().any(|b| !b.is_pass && b.suit == p.suit) {
        return Ok(None);
    }
    let pb = &state.partner_bids;
    if pb[..pb.len() - 1].iter().any(|b| !b.is_pass && b.suit == p.suit) {
        return Ok(None);
    }
    let major = tt == HEARTS || tt == SPADES;
    if major && bid_rank(p.suit.unwrap())? > bid_rank(tt)? {
        return Ok(None);
    }
    let cand = bid(
        if major { 4 } else { 5 },
        tt,
        false,
        &format!("Back to {}: partner's 4{} is a cue below game", sc(tt), sc(p.suit.unwrap())),
    );
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}

pub fn _respond_to_1nt_competitive(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Result<Bid, String> {
    let r = _respond_to_1nt_competitive_rules(state, e, system)?;
    let Some(ov) = state.rho_bids.last() else { return Ok(r) };
    if !SW.NT_RESP_NEGX || ov.is_double || !real(ov.suit) || ov.level != 2 {
        return Ok(r);
    }
    let t = ov.suit.unwrap();
    let majors: Vec<Suit> = [SPADES, HEARTS].into_iter().filter(|&m| m != t && e.suit_lengths[m as usize] >= 4).collect();
    let strong5 = majors.iter().any(|&m| e.suit_lengths[m as usize] >= 5 && e.suit_hcp[m as usize] >= 7);
    if !majors.is_empty() && !strong5 && (6..=12).contains(&e.hcp) && !r.is_pass {
        let x = double(&format!("Negative X over 1NT-(2{}): four-card major, {} HCP", sc(t), e.hcp));
        if legal(state, &x)? {
            return Ok(x);
        }
    }
    if r.is_double && majors.is_empty() {
        return Ok(passb(&format!("Pass 1NT-(2{}): no major for the negative X", sc(t))));
    }
    Ok(r)
}

pub fn _opener_suit_rebid(state: &AuctionState, e: &HandEval, op: &Bid, p_last: &Bid, system: &BiddingSystem) -> Result<Bid, String> {
    let os: Suit = op.suit.ok_or_else(|| KEYERR.to_string())?;
    let op_suit = Some(os);
    let hcp = e.hcp;
    let me = state.seat;
    let pd = seat_partner(me);
    let pls = p_last.suit;
    let mb = &state.my_bids;
    let pbl = &state.partner_bids;
    let strong_club = _strong_club(system);
    let ok = |b: Bid| -> Result<Bid, String> { Ok(b) };

    if SW.NT_REVERSE
        && mb.len() == 2
        && pbl.len() == 2
        && pbl[0].level == 1
        && pbl[0].suit == Some(NOTRUMP)
        && mb[1].level == 2
        && mb[1].suit.is_some()
        && mb[1].suit != Some(NOTRUMP)
        && rk(mb[1].suit)? > bid_rank(os)?
        && opps_silent(state)
    {
        let rev = mb[1].suit.unwrap();
        let stopped = SHDC.iter().all(|&s| s == os || s == rev || _has_stopper(e, s));
        if p_last.level == 2 && pls == Some(NOTRUMP) {
            if hcp >= 17 {
                return ok(nt(3, &format!("3NT: {} HCP opposite partner's 2NT after my reverse", hcp)));
            }
            return ok(passb("Pass 2NT: minimum reverse"));
        }
        if p_last.level == 3 && pls == op_suit {
            if hcp >= 18 && stopped {
                return ok(nt(3, &format!("3NT: {} HCP, preference after my reverse", hcp)));
            }
            if hcp >= 19 && (os == CLUBS || os == DIAMONDS) {
                return ok(bid(5, os, false, &format!("5{}: {} HCP, preference after my reverse", sc(os), hcp)));
            }
            if hcp >= 19 {
                return ok(bid(4, os, false, &format!("4{}: {} HCP, preference after my reverse", sc(os), hcp)));
            }
            return ok(passb(&format!("Pass 3{}: preference after my reverse", sc(os))));
        }
        if p_last.level == 3 && pls == Some(rev) {
            if hcp >= 17 || rev == CLUBS || rev == DIAMONDS {
                if rev == HEARTS || rev == SPADES {
                    return ok(bid(4, rev, false, &format!("4{}: partner raised my reverse", sc(rev))));
                }
                if stopped && hcp >= 17 {
                    return ok(nt(3, "3NT: partner raised my minor reverse"));
                }
            }
            return ok(passb(&format!("Pass 3{}: minimum reverse", sc(rev))));
        }
        if p_last.level == 3 && pls != op_suit && pls != Some(rev) && real(pls) {
            let ps = pls.unwrap();
            if hcp >= 18 && stopped {
                return ok(nt(3, &format!("3NT: {} HCP opposite partner's long {}", hcp, sc(ps))));
            }
            return ok(passb(&format!("Pass 3{}: partner's long suit, no fit", sc(ps))));
        }
    }

    let pnb: Vec<&Bid> = pbl.iter().filter(|b| !b.is_pass && !b.is_double).collect();
    let mnb: Vec<&Bid> = mb.iter().filter(|b| !b.is_pass && !b.is_double).collect();
    if SW.CUE_TRY_FIX
        && mnb.len() == 2
        && pnb.len() == 2
        && mnb[1].level == 2
        && !(strong_club && _is_call(mnb[0], 1, CLUBS))
        && pnb[0].level == 1
        && mnb[1].suit == pnb[0].suit
        && hs(pnb[0].suit)
        && p_last.level == 3
        && real(pls)
        && rk(pls)? < rk(pnb[0].suit)?
    {
        let m = pnb[0].suit.unwrap();
        let t = pls.unwrap();
        let helps = hi(e, pls)? >= 3 || li(e, pls)? <= 1;
        if hcp >= 14 || (hcp >= 12 && helps) {
            return ok(bid(4, m, false, &format!("4{}: accept the game try in {}", sc(m), sc(t))));
        }
        let c = bid(3, m, false, &format!("3{}: decline the game try in {}", sc(m), sc(t)));
        if legal(state, &c)? {
            return Ok(c);
        }
    }

    if SW.D2C_MAJOR
        && os == DIAMONDS
        && mb.len() == 2
        && pbl.len() == 2
        && _is_call(&pbl[0], 2, CLUBS)
        && mb[1].level == 2
        && hs(mb[1].suit)
        && opps_silent(state)
    {
        let m = mb[1].suit.unwrap();
        let gf = system.name == "TwoOverOne" && !state.bids.iter().take(2).any(|(s, b)| *s == pd && b.is_pass);
        let held = _has_stopper(e, if m == HEARTS { SPADES } else { HEARTS });
        let nt3 = nt(3, &format!("3NT: the unbid suit held after 1D-2C-2{}", sc(m)));
        if p_last.level == 2 && pls == Some(NOTRUMP) {
            if gf || hcp >= 15 {
                return Ok(nt3);
            }
            return ok(passb(&format!("Pass 2NT: minimum after 1D-2C-2{}", sc(m))));
        }
        if p_last.level == 3 && cd(pls) && held && (gf || hcp >= 15) {
            return Ok(nt3);
        }
        if gf && _is_call(p_last, 3, CLUBS) && e.suit_lengths[DIAMONDS as usize] >= 5 {
            return ok(bid(3, DIAMONDS, false, "3D: five diamonds, the unbid suit not held (game forcing)"));
        }
    }

    if pls == op_suit
        && hs(op_suit)
        && p_last.level == 3
        && mb.len() >= 2
        && mb[mb.len() - 1].level == 2
        && real(mb[mb.len() - 1].suit)
        && mb[mb.len() - 1].suit != op_suit
        && hcp >= 16
    {
        if let Some(c) = _maybe_initiate_cuebid(state, e, os)? {
            return Ok(c);
        }
        return ok(bid(
            4,
            NOTRUMP,
            true,
            &format!("RKC after reverse + 3{} trump set ({} HCP, slam zone)", sc(os), hcp),
        ));
    }

    let mut opp_overcall_suit: Option<Suit> = None;
    if p_last.is_double {
        for (seat, b) in state.bids.iter().rev() {
            if *seat == me || *seat == pd {
                continue;
            }
            if b.is_pass || b.is_double || b.is_redouble {
                continue;
            }
            if b.suit.is_none() || b.suit == Some(NOTRUMP) {
                continue;
            }
            if b.suit == op_suit {
                continue;
            }
            opp_overcall_suit = b.suit;
            break;
        }
    }
    let mut is_neg_x = opp_overcall_suit.is_some() && op.level == 1 && os != NOTRUMP;
    if is_neg_x && mb.len() > 1 {
        is_neg_x = false;
    }
    if is_neg_x && SW.NEG_X_STRICT {
        let oi = state.bids.iter().position(|(_, b)| !b.is_pass).ok_or_else(|| "StopIteration".to_string())?;
        let pcalls: Vec<usize> =
            state.bids.iter().enumerate().filter(|(i, (s, _))| *s == pd && *i > oi).map(|(i, _)| i).collect();
        let xi = pcalls.last().copied();
        let (before, after): (Vec<&Bid>, Vec<&Bid>) = match xi {
            Some(xi) => (
                state.bids[..xi].iter().filter(|(s, b)| *s != me && *s != pd && !b.is_pass).map(|(_, b)| b).collect(),
                state.bids[xi + 1..].iter().filter(|(s, b)| *s != me && *s != pd && !b.is_pass).map(|(_, b)| b).collect(),
            ),
            None => (vec![], vec![]),
        };
        if xi.is_none()
            || pcalls.len() != 1
            || before.is_empty()
            || !real(before[before.len() - 1].suit)
            || before[before.len() - 1].level > 3
            || after.iter().any(|b| b.suit.is_some() && b.level >= 4)
        {
            is_neg_x = false;
        }
    }
    if is_neg_x {
        let rho_suit = opp_overcall_suit;
        let mut unbid_major: Option<Suit> = None;
        if rho_suit == Some(HEARTS) || os == HEARTS {
            if os != SPADES && rho_suit != Some(SPADES) {
                unbid_major = Some(SPADES);
            }
        } else if rho_suit == Some(SPADES) || os == SPADES {
            if os != HEARTS && rho_suit != Some(HEARTS) {
                unbid_major = Some(HEARTS);
            }
        }
        let from_level = |um: Suit| -> Result<i64, String> {
            let (mut hl, mut hsu): (i64, Option<Suit>) = (0, None);
            for (_s, b) in &state.bids {
                if b.is_pass || b.is_double || b.is_redouble {
                    continue;
                }
                let Some(bs) = b.suit else { continue };
                if b.level > hl || (b.level == hl && hsu.is_some() && bid_rank(bs)? > bid_rank(hsu.unwrap())?) {
                    hl = b.level;
                    hsu = Some(bs);
                }
            }
            Ok(match hsu {
                None => 1,
                Some(h) => {
                    if bid_rank(um)? > bid_rank(h)? {
                        hl
                    } else {
                        hl + 1
                    }
                }
            })
        };
        if let Some(um) = unbid_major {
            let my_major = lgd(e, Some(um), 0);
            if my_major >= 4 {
                let fl = from_level(um)?;
                if hcp >= 18 {
                    let l = fl.max(4);
                    return ok(bid(
                        l,
                        um,
                        false,
                        &format!("{}{}: max + 4-card fit after partner's negative X", l, sc(um)),
                    ));
                }
                if hcp >= 15 && fl + 1 <= 4 {
                    return ok(bid(
                        fl + 1,
                        um,
                        false,
                        &format!("{}{}: 15-17 + 4-card fit, jump invite after partner's negative X", fl + 1, sc(um)),
                    ));
                }
                return ok(bid(fl, um, false, &format!("{}{}: 4-card fit after partner's negative X", fl, sc(um))));
            }
            if my_major == 3
                && hcp >= 16
                && rho_suit.is_some()
                && _has_stopper(e, rho_suit.unwrap())
                && e.suit_lengths[CLUBS as usize].max(e.suit_lengths[DIAMONDS as usize]) >= 6
            {
                let cand = bid(
                    if hcp >= 17 { 3 } else { 2 },
                    NOTRUMP,
                    false,
                    &format!(
                        "NT after partner's negative X: {} HCP, long minor, {} stopped",
                        hcp,
                        sc(rho_suit.unwrap())
                    ),
                );
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if my_major == 3 && SW.NEGX_3CARD_RAISE && _opps_bid_after_partner_x(state) {
                let own = lgd(e, op_suit, 0);
                if own >= 7 {
                    for lvl in [2, 3] {
                        let cand = bid(
                            lvl,
                            os,
                            false,
                            &format!("{}{}: seven-card suit, three in partner's major (negative X, they raised)", lvl, sc(os)),
                        );
                        if legal(state, &cand)? {
                            return Ok(cand);
                        }
                    }
                }
                let short = rho_suit.is_some() && lgd(e, rho_suit, 3) <= 1;
                if hcp >= 14 || (hcp >= 13 && short) {
                    let x = double("X: extras, three in partner's major (negative X, they raised)");
                    if legal(state, &x)? {
                        return Ok(x);
                    }
                }
                return ok(passb("Pass: three in partner's major, no extras (negative X, they raised)"));
            }
            if my_major == 3 {
                let fl = from_level(um)?;
                let short_in_opp = rho_suit.is_some() && lgd(e, rho_suit, 3) <= 1;
                let mut extras = hcp >= 15 || (hcp >= 13 && short_in_opp);
                if SW.LEGALIZE_STRICT && fl >= 3 && hcp < 16 {
                    extras = false;
                }
                let lvl = if hcp >= 18 {
                    fl.max(4)
                } else if extras && fl + 1 <= 4 {
                    fl + 1
                } else {
                    fl
                };
                return ok(bid(
                    lvl,
                    um,
                    false,
                    &format!("{}{}: 3-card support raise after partner's negative X", lvl, sc(um)),
                ));
            }
        }
        if let Some(rs) = rho_suit {
            if _has_stopper(e, rs) && e.is_balanced {
                if hcp >= 18 {
                    return ok(nt(
                        2,
                        &format!("2NT: 18-19 balanced with {} stopper after partner's negative X", sc(rs)),
                    ));
                }
                return ok(nt(1, &format!("1NT: balanced 12-14 with {} stopper after partner's negative X", sc(rs))));
            }
        }
        let own_len = lg(e, op_suit);
        if own_len >= 6 {
            if hcp >= 15 {
                return ok(bid(
                    3,
                    os,
                    false,
                    &format!("3{}: 6+ own suit, 15-17, jump-rebid after negative X", sc(os)),
                ));
            }
            return ok(bid(2, os, false, &format!("2{}: 6+ own suit after partner's negative X", sc(os))));
        }
        for s in [DIAMONDS, CLUBS, HEARTS, SPADES] {
            if s == os || Some(s) == rho_suit {
                continue;
            }
            if e.suit_lengths[s as usize] >= 4 {
                let lvl = _cheapest_level_over_auction(state, s)?;
                if lvl <= 3 {
                    return ok(bid(lvl, s, false, &format!("{}{}: 4-card side suit after partner's negative X", lvl, sc(s))));
                }
            }
        }
        if rho_suit.is_some() && lgd(e, rho_suit, 0) <= 2 {
            let lvl = _cheapest_level_over_auction(state, os)?;
            if lvl <= 3 {
                return ok(bid(lvl, os, false, &format!("{}{}: short in their suit, rebid mine", lvl, sc(os))));
            }
        }
        return ok(passb("No clear bid \u{2014} convert negative X to penalty"));
    }

    if system.has("gen.new_minor_forcing")
        && cd(op_suit)
        && mb.len() >= 3
        && mb[1].level == 1
        && mb[1].suit == Some(NOTRUMP)
        && pbl.len() >= 3
    {
        if p_last.level == 2 && pls == Some(NOTRUMP) {
            if hcp >= 13 {
                return ok(nt(3, "NMF: accept invite (max)"));
            }
            return ok(passb("NMF: decline invite (min)"));
        }
        if p_last.level == 3 && hs(pls) && pbl[0].suit == pls {
            if hcp >= 13 {
                return ok(bid(4, pls.unwrap(), false, "NMF: accept inv to 4M (max)"));
            }
            return ok(passb("NMF: pass 3M invite (min)"));
        }
    }

    let nmf_minor: Option<Suit> = if os == DIAMONDS {
        Some(CLUBS)
    } else if os == CLUBS {
        Some(DIAMONDS)
    } else {
        None
    };
    if system.has("gen.new_minor_forcing")
        && nmf_minor.is_some()
        && mb.len() >= 2
        && mb[1].level == 1
        && mb[1].suit == Some(NOTRUMP)
        && pbl.len() >= 2
        && hs(pbl[0].suit)
        && pbl[0].level == 1
        && p_last.level == 2
        && pls == nmf_minor
    {
        let pm = pbl[0].suit.unwrap();
        let om = if pm == HEARTS { SPADES } else { HEARTS };
        let is_max = hcp >= 14;
        if lg(e, Some(pm)) >= 3 {
            let level = if is_max { 3 } else { 2 };
            return ok(bid(
                level,
                pm,
                true,
                &format!("NMF reply: 3-card support for {}{}", sc(pm), if is_max { ", max" } else { "" }),
            ));
        }
        if lg(e, Some(om)) >= 4 {
            return ok(bid(
                2,
                om,
                true,
                &format!("NMF reply: 4 {}, no 3-card {} support", sc(om), sc(pm)),
            ));
        }
        if is_max {
            return Ok(Bid { alert: true, ..nt(3, "NMF reply: max, no major fit") });
        }
        return Ok(Bid { alert: true, ..nt(2, "NMF reply: minimum, no major fit") });
    }

    if pls == op_suit {
        let nonpass = |v: &Vec<Bid>| v.iter().filter(|b| !b.is_pass).count();
        let lim_direct = nonpass(pbl) == 1 && !_partner_is_passed_hand(state);
        if p_last.level == 2 {
            let direct = nonpass(mb) == 1 && nonpass(pbl) == 1 && state.suit_bid_by_opps.is_empty();
            if SW.RAISE_TRY_LTC && hs(op_suit) && hcp < 18 && direct {
                let small1 = SHDC.iter().any(|&x| {
                    x != os
                        && (e.suit_lengths[x as usize] == 0
                            || (e.suit_lengths[x as usize] == 1 && e.suit_hcp[x as usize] == 0))
                });
                if e.losers <= 5 && hcp >= 16 {
                    return ok(bid(4, os, false, &format!("To-play game: {} losers, {} HCP", e.losers, hcp)));
                }
                if !(e.losers <= 5
                    || (e.losers == 6 && small1 && (lg(e, op_suit) >= 6 || hcp >= 14)))
                {
                    return ok(passb(&format!("Pass the single raise: {} losers", e.losers)));
                }
            } else if hcp <= 14 {
                return ok(passb(""));
            }
            if hcp <= 17 {
                if cd(op_suit) && e.is_balanced {
                    return ok(nt(
                        2,
                        &format!(
                            "2NT: 15-17 balanced after partner's simple raise of {} (better than 3{})",
                            sc(os),
                            sc(os)
                        ),
                    ));
                }
                if system.has("gen.long_suit_trial_bids") && hs(op_suit) {
                    for side in [CLUBS, DIAMONDS, HEARTS] {
                        if side == os {
                            continue;
                        }
                        if e.suit_lengths[side as usize] >= 4 && e.suit_hcp[side as usize] <= 2 {
                            if bid_rank(side)? < bid_rank(os)? {
                                return ok(bid(
                                    3,
                                    side,
                                    true,
                                    &format!("Trial bid: help in {} for 3{}", sc(side), sc(os)),
                                ));
                            }
                        }
                    }
                }
                return ok(bid(3, os, false, "Game try (15-17)"));
            }
            if SW.RAISE18_MINOR != 0 && cd(op_suit) {
                let mut shown: Vec<Suit> = Vec::new();
                for b in mb.iter().chain(pbl.iter()) {
                    if let Some(s) = b.suit {
                        shown.push(s);
                    }
                }
                if SW.RAISE18_MINOR == 1 || SHDC.iter().all(|&x| shown.contains(&x) || _has_stopper(e, x)) {
                    return ok(nt(3, &format!("3NT: {} HCP opposite partner's raise of my minor", hcp)));
                }
                return ok(bid(
                    5,
                    os,
                    false,
                    &format!("5{}: {} HCP opposite partner's raise, a suit unguarded", sc(os), hcp),
                ));
            }
            return ok(bid(4, os, false, "To-play game (18+)"));
        }
        if p_last.level == 3 {
            let inverted_sys = system.raw_rules.keys().any(|k| k.starts_with("resp.minor.inverted"));
            if inverted_sys && cd(op_suit) && pbl.len() == 1 && !state.opp_overcalled {
                if hcp >= 18 {
                    if e.is_balanced || e.is_semi_balanced {
                        return ok(nt(3, "3NT opposite partner's weak (inverted) raise: 18+ balanced"));
                    }
                    return ok(bid(5, os, false, &format!("5{}: 18+ opposite a weak raise", sc(os))));
                }
                return ok(passb("Partner's 1m-3m is the weak inverted raise"));
            }
            let bergen = system.raw_rules.keys().any(|k| k.starts_with("resp.major.bergen"));
            if SW.BERGEN_OPENER
                && bergen
                && hs(op_suit)
                && pls == op_suit
                && pbl.len() == 1
                && !state.opp_overcalled
                && !_partner_is_passed_hand(state)
                && !p_last.is_double
            {
                if hcp >= 18 {
                    return ok(bid(4, os, false, &format!("4{}: 18+ opposite a weak Bergen raise", sc(os))));
                }
                return ok(passb(&format!(
                    "Partner's 1{}-3{} is the weak Bergen raise",
                    sc(os),
                    sc(os)
                )));
            }
            if let Some(m3) = _minor_3m_invite_read(state, e, op_suit, Some(system))? {
                return Ok(m3);
            }
            if p_last.alert && cd(op_suit) {
                if hcp >= 14 {
                    return ok(bid(4, NOTRUMP, true, "RKC: 14+ opposite partner's strong jump-raise (slam)"));
                }
                if e.is_balanced {
                    return ok(nt(
                        3,
                        &format!("3NT: 12-13 + partner's alerted strong jump-raise of {}", sc(os)),
                    ));
                }
                return ok(bid(
                    5,
                    os,
                    false,
                    &format!("5{}: 12-13 + partner's alerted strong jump-raise (game in minor)", sc(os)),
                ));
            }
            let has_extra_trump = lg(e, op_suit) >= 6;
            let has_shortness = SHDC.iter().any(|&s| s != os && e.suit_lengths[s as usize] <= 1);
            let has_long_side = SHDC.iter().any(|&s| s != os && e.suit_lengths[s as usize] >= 5);
            if crate::fixes::bid_24r2()
                && hs(op_suit)
                && !state.opp_overcalled
                && lim_direct
                && p_last.level == 3
                && p_last.suit == Some(os)
                && !_slam_already_explored(state)
                && hcp >= 15
                && e.losers <= 4
                && SHDC.iter().any(|&x| x != os && e.suit_lengths[x as usize] == 0)
            {
                let mut fr = _first_round_controls(e);
                fr.remove(&os);
                if let Some((lvl, cs)) = _cheapest_cuebid(os, p_last.level, p_last.suit, &fr, &BTreeSet::new()) {
                    let void_in = SHDC.iter().find(|&&x| x != os && e.suit_lengths[x as usize] == 0).copied().unwrap();
                    let what = if e.suit_lengths[cs as usize] == 0 { "a void" } else { "the ace" };
                    let cand = bid(
                        lvl,
                        cs,
                        true,
                        &format!(
                            "{lvl}{}: control bid, slam try in {} ({} losers opposite a limit raise; {what} in {}). With a void in {} I show controls rather than ask for keycards",
                            sc(cs),
                            sc(os),
                            e.losers,
                            sc(cs),
                            sc(void_in)
                        ),
                    );
                    if legal(state, &cand)? {
                        return Ok(cand);
                    }
                }
            }
            if hs(op_suit)
                && !state.opp_overcalled
                && !_slam_already_explored(state)
                && (hcp >= 19 || (SW.LIMIT_RKC_4L && lim_direct && e.losers <= 4))
            {
                let cand = bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("RKC: {} HCP opposite a limit raise (slam zone)", hcp),
                );
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if cd(op_suit)
                && hcp >= 15
                && (e.is_balanced || e.is_semi_balanced)
                && SHDC.iter().all(|&x| x == os || _has_stopper(e, x))
            {
                let cand = nt(3, &format!("3NT: {} balanced, all side suits stopped (minor raise)", hcp));
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if SW.COMPETE_RAISE_PASS && hcp <= 16 && hs(op_suit) {
                let n = state.bids.len();
                let last_opp = state.bids[..n.saturating_sub(1)]
                    .iter()
                    .rev()
                    .find(|(s, b)| *s != me && *s != pd && !b.is_pass && !b.is_double && b.suit.is_some())
                    .map(|(_, b)| b);
                let cheap = match last_opp {
                    None => false,
                    Some(lo) => {
                        (p_last.level == lo.level && bid_rank(os)? > rk(lo.suit)?)
                            || (p_last.level == lo.level + 1 && bid_rank(os)? <= rk(lo.suit)?)
                    }
                };
                if (state.opp_overcalled && cheap) || _partner_is_passed_hand(state) {
                    return ok(passb(&format!("Pass partner's competitive 3{} ({} HCP)", sc(os), hcp)));
                }
            }
            let p_first = pbl.iter().find(|b| !b.is_pass);
            let via_1nt = p_first.map_or(false, |b| b.level == 1 && b.suit == Some(NOTRUMP));
            if SW.LIMIT_ACCEPT_LTC && hs(op_suit) && !via_1nt {
                let contested = state.bids.iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass);
                if e.losers <= 5
                    || (e.losers == 6 && !contested)
                    || (SW.LIMIT_ACCEPT_7 && e.losers == 7 && !contested && lim_direct)
                {
                    return ok(bid(
                        4,
                        os,
                        false,
                        &format!("Accept the raise: {} losers ({} HCP)", e.losers, hcp),
                    ));
                }
                return ok(passb(&format!("Decline the raise: {} losers", e.losers)));
            }
            if hcp >= 14 {
                return ok(bid(4, os, false, "Accept limit raise (14+ HCP)"));
            }
            if hs(op_suit) && hcp >= 11 && hcp + 3 * e.voids + 2 * e.singletons >= 14 {
                return ok(bid(4, os, false, &format!("Accept limit raise: {} HCP + shortness", hcp)));
            }
            if hcp >= 13 && (has_extra_trump || has_shortness || has_long_side) {
                let trumps = lg(e, op_suit);
                if has_long_side && !has_extra_trump && trumps <= 4 {
                    return ok(nt(
                        3,
                        &format!("Accept invite via 3NT (13 + 5-card side suit, 4-3 {} fit)", sc(os)),
                    ));
                }
                return ok(bid(4, os, false, "Accept limit raise (13 HCP + distributional extra)"));
            }
            return ok(passb(""));
        }
        if p_last.level == 4 {
            return ok(passb(""));
        }
    }

    let rho_or_lho_doubled = state.rho_bids.iter().chain(state.lho_bids.iter()).any(|b| b.is_double);
    if p_last.level == 2
        && pls == Some(NOTRUMP)
        && cd(op_suit)
        && system.has("resp.minor.truscott_2nt")
        && rho_or_lho_doubled
        && pbl.len() == 1
        && mb.len() == 1
    {
        if hcp <= 14 {
            return ok(bid(3, os, false, &format!("Truscott 2NT signoff: 3{} (minimum)", sc(os))));
        }
        if hcp <= 16 {
            return ok(bid(4, os, false, &format!("Truscott 2NT accept: 4{} (extras)", sc(os))));
        }
        if e.is_balanced {
            return ok(nt(3, "Truscott 2NT extras: 3NT"));
        }
        return ok(bid(5, os, false, &format!("Truscott 2NT extras: 5{}", sc(os))));
    }

    if p_last.level == 1 && pls == Some(NOTRUMP) {
        let is_forcing_1nt = system.has("resp.major.forcing_1nt") && hs(op_suit);
        if e.is_balanced && (12..=14).contains(&hcp) {
            if is_forcing_1nt {
                return ok(bid(
                    2,
                    os,
                    false,
                    &format!(
                        "2{} forced rebid after partner's forcing 1NT (12-14 with 5+{})",
                        sc(os),
                        sc(os)
                    ),
                ));
            }
            return ok(passb(""));
        }
        if e.is_balanced && (15..=17).contains(&hcp) {
            return ok(nt(2, "15-17 NT rebid"));
        }
        if e.is_balanced && hcp >= 18 {
            return ok(nt(3, "18-19 NT rebid"));
        }
        if let Some(ss) = e.second_suit {
            if bid_rank(ss)? < bid_rank(os)? {
                if hcp >= 18 {
                    return ok(bid(3, ss, false, &format!("Jump shift 3{} ({} HCP, forcing)", sc(ss), hcp)));
                }
                return ok(bid(2, ss, false, "Second suit (lower)"));
            }
        }
        let rev_min: i64 = if SW.OPENER_FALLBACK { 16 } else { 17 };
        if SW.NT_REVERSE
            && e.second_suit.is_some()
            && mb.len() == 1
            && pbl.len() == 1
            && bid_rank(e.second_suit.unwrap())? > bid_rank(os)?
            && hcp >= rev_min
        {
            let ss = e.second_suit.unwrap();
            let cand = bid(
                2,
                ss,
                false,
                &format!("Reverse 2{} ({}+ HCP) over the 1NT response", sc(ss), rev_min),
            );
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
        if e.suit_lengths[os as usize] >= 6 {
            if SW.NT1_6M_JUMP && hcp >= 16 && hs(op_suit) {
                if hcp >= 19 {
                    return ok(bid(
                        4,
                        os,
                        false,
                        &format!("4{}: {} HCP, 6+ {} over the 1NT response", sc(os), hcp, sc(os)),
                    ));
                }
                return ok(bid(
                    3,
                    os,
                    false,
                    &format!("Jump rebid 3{} (16-18 HCP, 6+ {}) over the 1NT response", sc(os), sc(os)),
                ));
            }
            return ok(bid(2, os, false, "Rebid 6-card suit"));
        }
        if is_forcing_1nt && lg(e, op_suit) >= 5 {
            return ok(bid(
                2,
                os,
                false,
                &format!("2{} forced (forcing 1NT, no other rebid)", sc(os)),
            ));
        }
        return ok(passb(""));
    }

    let rev_min: i64 = if SW.OPENER_FALLBACK { 16 } else { 17 };

    if p_last.level == 1 && real(pls) && pls != op_suit {
        let ps = pls.unwrap();
        let rho_just_bid = state.last_non_pass.as_ref().map_or(false, |(s, b)| {
            *s == seat_next(seat_next(seat_next(me))) && !b.is_double && b.level <= 2
        });
        if system.has("comp.support_double")
            && mb.len() == 1
            && rho_just_bid
            && cd(op_suit)
            && hs(pls)
            && !state.rho_bids.is_empty()
            && e.suit_lengths[ps as usize] == 3
            && (12..=17).contains(&hcp)
        {
            return ok(double(&format!("Support double \u{2014} exactly 3-card {}", sc(ps))));
        }
        if system.strong_open_call == "1C"
            && cd(op_suit)
            && hs(pls)
            && e.suit_lengths[ps as usize] == 3
            && (12..=14).contains(&hcp)
            && !e.is_balanced
            && state.rho_bids.is_empty()
        {
            return ok(bid(
                2,
                ps,
                false,
                &format!("Precision 3-card raise of partner's {} (min, unbalanced)", sc(ps)),
            ));
        }
        if system.strong_open_call == "2C"
            && system.one_major_card_min >= 5
            && cd(op_suit)
            && hs(pls)
            && e.suit_lengths[ps as usize] == 3
            && (11..=14).contains(&hcp)
            && !e.is_balanced
            && state.rho_bids.is_empty()
            && !(SW.OPENER_RAISE_6M && e.suit_lengths[os as usize] >= 6)
        {
            return ok(bid(
                2,
                ps,
                false,
                &format!("3-card raise of partner's {} (unbalanced minimum, 5cM system)", sc(ps)),
            ));
        }
        if SW.H1S_SP
            && os == HEARTS
            && p_last.level == 1
            && ps == SPADES
            && mb.len() == 1
            && state.rho_bids.is_empty()
            && !state.lho_bids.iter().any(|b| !b.is_pass)
            && e.suit_lengths[SPADES as usize] >= 4
        {
            let sp = hcp + 3 * e.voids + 2 * e.singletons;
            if sp >= 16 {
                return ok(bid(4, SPADES, false, &format!("4S: four spades, {} support points", sp)));
            }
            if sp >= 14 {
                return ok(bid(
                    3,
                    SPADES,
                    false,
                    &format!("3S: four spades, {} support points (invitational)", sp),
                ));
            }
        }
        if hs(pls) && e.suit_lengths[ps as usize] >= 4 {
            if SW.OPENER_RAISE_LTC
                && hcp <= 14
                && e.losers <= 6
                && state.rho_bids.is_empty()
                && !state.lho_bids.iter().any(|b| !b.is_pass)
            {
                return ok(bid(3, ps, false, &format!("Jump raise: four trumps, {} losers", e.losers)));
            }
            if SW.OPENER_JUMP_SINGLETON
                && (13..=14).contains(&hcp)
                && (e.singletons != 0 || e.voids != 0)
                && state.rho_bids.is_empty()
            {
                return ok(bid(3, ps, false, "Jump raise: four trumps and a singleton (13-14)"));
            }
            if hcp <= 14 {
                return ok(bid(2, ps, false, "Simple raise of partner's major"));
            }
            if hcp <= 18 {
                return ok(bid(3, ps, false, "Game try / strong raise"));
            }
            return ok(bid(4, ps, false, "Game raise (19+ HCP)"));
        }
        if let Some(ss) = e.second_suit {
            if bid_rank(ss)? > bid_rank(os)?
                && bid_rank(ss)? < bid_rank(NOTRUMP)?
                && e.suit_lengths[ss as usize] >= 4
                && e.suit_lengths[os as usize] > e.suit_lengths[ss as usize]
                && hcp >= rev_min
                && !(SW.OPENER_FALLBACK && p_last.level == 1 && bid_rank(ss)? > bid_rank(ps)?)
                && !(SW.OPENER_FALLBACK && e.is_balanced)
            {
                return ok(bid(
                    2,
                    ss,
                    false,
                    &format!("Reverse 2{} ({}+ HCP, longer {})", sc(ss), rev_min, sc(os)),
                ));
            }
        }
        if e.suit_lengths[os as usize] >= 6 {
            if hcp >= 19 && hs(op_suit) {
                return ok(bid(4, os, false, &format!("4{}: 19+ HCP, 6+ {}", sc(os), sc(os))));
            }
            if hcp >= 16 {
                return ok(bid(
                    3,
                    os,
                    false,
                    &format!("Jump rebid 3{} (16-18 HCP, 6+ {})", sc(os), sc(os)),
                ));
            }
            return ok(bid(2, os, false, "Rebid 6-card suit"));
        }
        for side in [CLUBS, DIAMONDS, HEARTS, SPADES] {
            if side == os || side == ps {
                continue;
            }
            if e.suit_lengths[side as usize] >= 5 && bid_rank(side)? < bid_rank(os)? {
                if (12..=17).contains(&hcp) {
                    return ok(bid(
                        2,
                        side,
                        false,
                        &format!("5+ card side suit at 2-level ({} {})", e.suit_lengths[side as usize], sc(side)),
                    ));
                }
                if hcp >= 18 {
                    return ok(bid(
                        3,
                        side,
                        false,
                        &format!("Jump-shift 3{}: 18+ HCP, 5+ {}, GF showing both suits", sc(side), sc(side)),
                    ));
                }
            }
        }
        let mut target = e.second_suit;
        if SW.OPENER_FALLBACK && target == op_suit && !e.is_balanced {
            let others: Vec<Suit> =
                SHDC.iter().copied().filter(|&x| x != os && x != ps && e.suit_lengths[x as usize] >= 4).collect();
            let mut pick: Option<Suit> = None;
            for &x in &others {
                if p_last.level == 1 && bid_rank(x)? > bid_rank(ps)? {
                    pick = Some(x);
                    break;
                }
            }
            if pick.is_none() {
                for &x in &others {
                    if bid_rank(x)? < bid_rank(os)? {
                        pick = Some(x);
                        break;
                    }
                }
            }
            if pick.is_none() {
                pick = others.first().copied();
            }
            target = pick;
        }
        if let Some(tg) = target.filter(|&t| t != os) {
            if p_last.level == 1
                && bid_rank(tg)? > bid_rank(ps)?
                && bid_rank(tg)? > bid_rank(os)?
                && bid_rank(tg)? < bid_rank(NOTRUMP)?
            {
                return ok(bid(1, tg, false, &format!("1{}: 4+ side suit shown at 1-level", sc(tg))));
            }
            if bid_rank(tg)? > bid_rank(os)?
                && hcp >= rev_min
                && !(SW.OPENER_FALLBACK && e.is_balanced && hcp >= 18)
            {
                return ok(bid(2, tg, false, &format!("Reverse ({}+ HCP)", rev_min)));
            }
            if SW.D1_NT_REBID
                && os == DIAMONDS
                && tg == CLUBS
                && p_last.level == 1
                && hs(pls)
                && !state.opp_overcalled
                && *e.suit_lengths.iter().min().unwrap() >= 2
                && hcp <= 15
                && e.suit_lengths[DIAMONDS as usize] <= (if strong_club { 4 } else { 5 })
            {
                if ps == HEARTS && e.suit_lengths[SPADES as usize] >= 4 {
                    return ok(bid(1, SPADES, false, "1S: four spades, balanced with clubs"));
                }
                return ok(nt(1, &format!("1NT: balanced with four clubs ({} HCP)", hcp)));
            }
            if bid_rank(tg)? < bid_rank(os)? {
                return ok(bid(2, tg, false, "Second suit"));
            }
        }
        if e.is_balanced || e.is_semi_balanced {
            let (j_lo, j_hi) = system.jump_rebid_two_nt_range;
            if hcp > j_hi {
                return ok(nt(3, &format!("3NT jump rebid ({}+ HCP balanced)", j_hi + 1)));
            }
            if hcp >= j_lo {
                return ok(nt(2, &format!("2NT jump rebid ({}-{} HCP balanced)", j_lo, j_hi)));
            }
            if system.one_nt_max_hcp <= 14 && hcp < system.rebid_one_nt_range.0 && e.suit_lengths[os as usize] >= 5 {
                let cand = bid(
                    2,
                    os,
                    false,
                    &format!(
                        "2{}: five-card suit, {} HCP (1NT rebid would show {}-{})",
                        sc(os),
                        hcp,
                        system.rebid_one_nt_range.0,
                        system.rebid_one_nt_range.1
                    ),
                );
                if legal(state, &cand)? {
                    return Ok(cand);
                }
            }
            if (12..=14).contains(&hcp) {
                return ok(nt(1, "12-14 balanced"));
            }
            if (15..=17).contains(&hcp) {
                return ok(nt(1, "15-17 balanced (5cM 5-3-3-2 path)"));
            }
        }
        if 12 <= hcp && hcp <= (if SW.OPENER_FALLBACK { rev_min } else { 15 }) - 1 && p_last.level == 1 {
            return ok(nt(
                1,
                &format!("Best-lie 1NT rebid ({} HCP, awkward 5-4-2-2-ish shape)", hcp),
            ));
        }
        return ok(passb(""));
    }

    if hs(op_suit)
        && p_last.level == 2
        && pls == Some(NOTRUMP)
        && pbl.len() == 1
        && mb.len() == 1
        && !state.opp_overcalled
    {
        if SW.P_2NT_LIMIT_ANS && system.has("resp.major.2nt_three_card_raise") {
            let bal = e.is_balanced || e.is_semi_balanced;
            if e.suit_lengths[os as usize] >= 6 || hcp >= 13 || (!bal && hcp >= 12) {
                return ok(bid(
                    4,
                    os,
                    false,
                    &format!("Limit 2NT: 4{}, accept the limit raise", sc(os)),
                ));
            }
            return ok(bid(3, os, false, &format!("Limit 2NT: 3{} sign-off, minimum", sc(os))));
        }
        for short in [CLUBS, DIAMONDS, HEARTS, SPADES] {
            if short == os {
                continue;
            }
            if e.suit_lengths[short as usize] <= 1 {
                return ok(bid(3, short, true, "Jacoby 2NT: shortness"));
            }
        }
        if hcp >= 18 {
            return ok(nt(3, "J2NT: 18+ extras, balanced"));
        }
        if hcp >= 16 {
            return ok(bid(3, os, false, "J2NT: 16-17 extras, no shortness"));
        }
        return ok(bid(4, os, false, "J2NT: minimum, no shortness"));
    }

    if p_last.alert && p_last.level >= 3 && pls.is_some() && pls != op_suit && hs(op_suit) {
        let splinter = pls.unwrap();
        let useful_hcp: i64 = SHDC.iter().filter(|&&s| s != splinter).map(|&s| e.suit_hcp[s as usize]).sum::<i64>()
            + if ace(e, splinter) { 4 } else { 0 };
        let slam_qualified = (e.playing_tricks >= 6.0 && useful_hcp >= 14)
            || (e.losers <= 5 && e.controls >= 4)
            || (hcp >= 15 && e.controls >= 6);
        if slam_qualified {
            if let Some(c) = _maybe_initiate_cuebid(state, e, os)? {
                return Ok(c);
            }
            return ok(bid(
                4,
                NOTRUMP,
                true,
                &format!(
                    "RKC after splinter ({} useful HCP outside {}, {:.1} PT)",
                    useful_hcp,
                    sc(splinter),
                    e.playing_tricks
                ),
            ));
        }
        return ok(bid(4, os, false, "Sign off after splinter"));
    }
    if p_last.alert
        && p_last.level >= 3
        && pls.is_some()
        && pls != op_suit
        && cd(op_suit)
        && !(SW.CUE_TRY_FIX && pbl.iter().filter(|b| !b.is_pass).count() > 1)
    {
        let partner_suit = pls.unwrap();
        if lg(e, pls) >= 4 {
            if hcp >= 14 {
                return ok(bid(
                    4,
                    NOTRUMP,
                    true,
                    &format!("RKC after partner's jump-shift {} (slam)", sc(partner_suit)),
                ));
            }
            return ok(bid(
                4,
                partner_suit,
                false,
                &format!("4{}: 4-card support after jump-shift (game)", sc(partner_suit)),
            ));
        }
        if e.is_balanced {
            return ok(nt(3, "3NT: balanced after partner's jump-shift (game)"));
        }
        if lg(e, op_suit) >= 6 {
            return ok(bid(4, os, false, &format!("4{}: 6+ own suit after partner's jump-shift", sc(os))));
        }
        return ok(nt(3, "3NT: no clear bid after partner's jump-shift"));
    }

    let opp_3level_preempt = state
        .rho_bids
        .iter()
        .chain(state.lho_bids.iter())
        .any(|b| b.level >= 3 && real(b.suit) && b.suit != pls);
    if p_last.level == 3
        && hs(pls)
        && pls != op_suit
        && !state.suit_bid_by_me.contains(&pls.unwrap())
        && state.suit_bid_by_partner.iter().filter(|&&s| Some(s) == pls).count() == 1
        && !_partner_is_passed_hand(state)
        && !(mb.last().map_or(false, |b| b.is_double))
        && opp_3level_preempt
    {
        let nm = pls.unwrap();
        if lg(e, pls) >= 2 {
            return ok(bid(
                4,
                nm,
                false,
                &format!("4{}: support partner's forcing 3-level overcall", sc(nm)),
            ));
        }
        if e.is_balanced && hcp >= 12 {
            return ok(nt(3, "3NT after partner's 3-level forcing"));
        }
        return ok(bid(4, nm, false, &format!("4{}: token raise of forcing 3M", sc(nm))));
    }

    if p_last.level == 2 && real(pls) {
        let ps = pls.unwrap();
        let legal_two = |s: Suit| -> Result<bool, String> { Ok(bid_rank(s)? > bid_rank(ps)?) };
        if SW.D2C_MAJOR
            && os == DIAMONDS
            && ps == CLUBS
            && mb.len() == 1
            && pbl.len() == 1
            && opps_silent(state)
        {
            let need = if strong_club { 13 } else { 14 };
            let h = e.suit_lengths[HEARTS as usize];
            let s = e.suit_lengths[SPADES as usize];
            if h >= 4 && (hcp >= need || h >= 5) && h >= s {
                return ok(bid(
                    2,
                    HEARTS,
                    false,
                    &format!("2H: four+ hearts after 1D-2C ({}+ HCP or five)", need),
                ));
            }
            if s >= 4 && (hcp >= need || s >= 5) && h <= 3 {
                return ok(bid(
                    2,
                    SPADES,
                    false,
                    &format!("2S: four+ spades after 1D-2C ({}+ HCP or five)", need),
                ));
            }
        }
        if e.suit_lengths[os as usize] >= 6 {
            if legal_two(os)? {
                return ok(bid(2, os, false, "6-card opener suit rebid"));
            }
            return ok(bid(3, os, false, "6-card opener suit rebid (3-level forced)"));
        }
        let mine_nb: Vec<&Bid> = mb.iter().filter(|b| !b.is_pass && !b.is_double).collect();
        let pa_nb: Vec<&Bid> = pbl.iter().filter(|b| !b.is_pass && !b.is_double).collect();
        if SW.OPENER_SIGNOFF_PASS && mine_nb.len() >= 2 && pa_nb.len() >= 2 && hcp <= 16 && real(pa_nb[0].suit) && pa_nb[0].level == 1 {
            let ml = mine_nb[mine_nb.len() - 1];
            let a = ml.level == 1 && ml.suit == Some(NOTRUMP);
            let b2 = if a {
                true
            } else {
                ml.level == 2 && real(ml.suit) && rk(ml.suit)? <= rk(mine_nb[0].suit)?
            };
            if b2 {
                let c = if pls == pa_nb[0].suit {
                    true
                } else {
                    ml.level == 1
                        && ml.suit == Some(NOTRUMP)
                        && rk(pls)? < rk(pa_nb[0].suit)?
                        && !state.suit_bid_by_me.contains(&ps)
                };
                if c {
                    return ok(passb(&format!("Pass partner's 2{} sign-off", sc(ps))));
                }
            }
        }
        if SW.OPENER_21_REBID
            && mine_nb.len() == 2
            && pa_nb.len() == 2
            && pa_nb[0].level == 1
            && pa_nb[0].suit == Some(NOTRUMP)
            && !state.suit_bid_by_me.contains(&ps)
            && hcp <= 16
            && e.suit_lengths[os as usize] <= 5
        {
            return ok(passb(&format!("Pass partner's 2{} after the 1NT answer", sc(ps))));
        }
        let k_first = state.bids.iter().position(|(s, b)| *s == pd && !b.is_pass).unwrap_or(0);
        let p_passed = state.bids[..k_first].iter().any(|(s, b)| *s == pd && b.is_pass);
        if SW.OPENER_21_REBID
            && mine_nb.len() == 1
            && pa_nb.len() == 1
            && state.suit_bid_by_opps.is_empty()
            && hs(op_suit)
            && e.suit_lengths[os as usize] == 5
            && !(SW.OPENER_21_GF && (p_passed || !(system.name == "TwoOverOne" || system.name == "Precision90M")))
        {
            if lg(e, pls) >= 4 && cd(pls) {
                return ok(bid(3, ps, false, &format!("Raise partner's 2/1 {}: four trumps", sc(ps))));
            }
            if ps == HEARTS && lg(e, pls) >= 3 {
                return ok(bid(3, HEARTS, false, "Raise partner's 2/1 H: three trumps"));
            }
            if e.is_balanced && legal(state, &nt(2, ""))? {
                return ok(nt(2, &format!("2NT: 5-3-3-2 after the 2/1 ({} HCP)", hcp)));
            }
        }
        if let Some(ss) = e.second_suit {
            if bid_rank(ss)? < bid_rank(os)? && legal_two(ss)? {
                return ok(bid(2, ss, false, "Second suit (2-level)"));
            }
        }
        if let Some(ss) = e.second_suit {
            if bid_rank(ss)? > bid_rank(os)?
                && bid_rank(ss)? < bid_rank(NOTRUMP)?
                && legal_two(ss)?
                && e.suit_lengths[ss as usize] >= 4
                && hcp >= 17
            {
                return ok(bid(
                    2,
                    ss,
                    false,
                    &format!("Reverse 2{} (17+ HCP, 4+{} after 2/1 GF response)", sc(ss), sc(ss)),
                ));
            }
        }
        if SW.COMP_SHOW_MAJOR && state.opp_overcalled && cd(op_suit) {
            for m in [SPADES, HEARTS] {
                if e.suit_lengths[m as usize] >= 4
                    && !state.suit_bid_by_opps.contains(&m)
                    && !state.suit_bid_by_partner.contains(&m)
                    && legal_two(m)?
                {
                    return ok(bid(2, m, false, &format!("2{}: four-card major in competition", sc(m))));
                }
            }
        }
        if e.suit_lengths[os as usize] >= 5 {
            if legal_two(os)? {
                return ok(bid(2, os, false, &format!("Rebid 5+{} (2/1 GF)", sc(os))));
            }
            if SW.RB_MINOR_2NT
                && cd(op_suit)
                && e.suit_lengths[os as usize] == 5
                && mine_nb.len() >= 2
                && !state.opp_overcalled
                && !mine_nb.iter().any(|b| cd(b.suit) && b.suit != op_suit && lg(e, b.suit) >= 5)
            {
                let r2 = mine_nb[1];
                let reverse = r2.level == 2 && real(r2.suit) && rk(r2.suit)? > bid_rank(os)?;
                let mut ours: Vec<Option<Suit>> = state.suit_bid_by_me.iter().map(|&s| Some(s)).collect();
                for b in &pa_nb[..pa_nb.len() - 1] {
                    ours.push(b.suit);
                }
                if (reverse || !ours.contains(&pls)) && legal(state, &nt(2, ""))? {
                    return ok(nt(
                        2,
                        &format!("2NT: five {} already shown, forcing auction", sc(os)),
                    ));
                }
            }
            if SW.OPENER_PASS_REBID
                && hs(op_suit)
                && pa_nb.len() >= 2
                && pa_nb[0].level == 1
                && real(pa_nb[0].suit)
                && pls == pa_nb[0].suit
                && p_last.level == 2
                && hcp <= 15
                && e.suit_lengths[os as usize] <= 6
                && e.suit_lengths[ps as usize] <= 2
            {
                return ok(passb(&format!("Pass partner's 2{} rebid: minimum, no fit", sc(ps))));
            }
            return ok(bid(3, os, false, &format!("Rebid 5+{} at 3-level", sc(os))));
        }
        if e.is_balanced {
            if SW.PREC_LIMITED_PASS && strong_club {
                let repeat = pa_nb.len() >= 2 && pls == pa_nb[0].suit;
                let jump = pa_nb.len() == 1 && p_last.level == 2 && bid_rank(ps)? > bid_rank(os)?;
                let contested = state.opp_overcalled;
                if repeat || jump || contested {
                    return ok(passb(&format!(
                        "Pass partner's non-forcing 2{} (Precision limited opening)",
                        sc(ps)
                    )));
                }
            }
            if SW.LIMITED_PASS_21 && !strong_club {
                let repeat = pa_nb.len() >= 2 && pls == pa_nb[0].suit && p_last.level == 2;
                let first_call = state.bids.iter().find(|(s, _)| *s == pd);
                let passed_hand = first_call.map_or(false, |(_, b)| b.is_pass);
                let simple_new = pa_nb.len() == 1 && p_last.level == 2 && bid_rank(ps)? < bid_rank(os)?;
                if (repeat && hcp <= 15) || (passed_hand && simple_new && hcp <= 14) {
                    return ok(passb(&format!(
                        "Pass partner's 2{}: not forcing ({})",
                        sc(ps),
                        if repeat { "a rebid of the suit" } else { "a passed hand" }
                    )));
                }
            }
            if SW.FSF_OPENER
                && mine_nb.len() == 2
                && pa_nb.len() == 2
                && pa_nb[0].level == 1
                && hs(pa_nb[0].suit)
                && !state.opp_overcalled
            {
                let m = pa_nb[0].suit.unwrap();
                if pls == mine_nb[mine_nb.len() - 1].suit && hcp <= 15 {
                    return ok(passb(&format!("Pass partner's raise to 2{}", sc(ps))));
                }
                if !state.suit_bid_by_me.contains(&ps)
                    && ps != m
                    && legal_two(m)?
                    && (e.suit_lengths[m as usize] >= 3
                        || (e.suit_lengths[m as usize] == 2 && e.suit_hcp[m as usize] >= 2 && !_has_stopper(e, ps)))
                {
                    return ok(bid(
                        2,
                        m,
                        false,
                        &format!(
                            "2{}: partner's major after the fourth suit ({} cards)",
                            sc(m),
                            e.suit_lengths[m as usize]
                        ),
                    ));
                }
            }
            return ok(nt(2, "2NT (balanced rebid in 2/1)"));
        }
        if let Some(ss) = e.second_suit {
            if bid_rank(ss)? > bid_rank(os)? && hcp >= 17 {
                return ok(bid(3, ss, false, "Reverse / 3-level second suit (17+ HCP)"));
            }
        }
        if SW.RB_RAISE4 && p_last.level == 2 && hs(pls) && lg(e, pls) >= 4 && !p_last.alert {
            let c = bid(
                3,
                ps,
                false,
                &format!("3{}: four-card support for partner's {}", sc(ps), sc(ps)),
            );
            if legal(state, &c)? {
                return Ok(c);
            }
        }
        return ok(bid(3, os, false, "Rebid (constructive)"));
    }

    if mb.len() >= 2
        && mb[mb.len() - 1].level == 2
        && real(mb[mb.len() - 1].suit)
        && mb[mb.len() - 1].suit != op_suit
        && p_last.level == 3
        && pls == op_suit
        && hs(op_suit)
        && hcp >= 16
    {
        if let Some(c) = _maybe_initiate_cuebid(state, e, os)? {
            return Ok(c);
        }
        return ok(bid(
            4,
            NOTRUMP,
            true,
            &format!("RKC after my reverse + partner's 3{} trump set ({} HCP, slam zone)", sc(os), hcp),
        ));
    }

    if mb.len() >= 2
        && mb[mb.len() - 1].level == 2
        && real(mb[mb.len() - 1].suit)
        && mb[mb.len() - 1].suit != op_suit
        && p_last.level == 3
        && pls == mb[mb.len() - 1].suit
        && {
            let sb = &state.suit_bid_by_partner;
            let head = &sb[..sb.len().saturating_sub(1)];
            !head.contains(&mb[mb.len() - 1].suit.unwrap())
        }
        && !{
            let n = state.bids.len();
            state.bids[n.saturating_sub(3)..].iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass)
        }
    {
        let second = mb[mb.len() - 1].suit.unwrap();
        if (second == HEARTS || second == SPADES) && hcp >= 13 {
            return ok(bid(
                4,
                second,
                false,
                &format!("4{}: accept preference invite (13+ HCP, partner pref. to 2nd suit)", sc(second)),
            ));
        }
        if (second == CLUBS || second == DIAMONDS) && hcp >= 14 && e.is_balanced {
            return ok(nt(3, "3NT: 14+ balanced, minor preference invite"));
        }
    }

    let _ = osc;
    ok(passb(""))
}

fn vsuit(s: Suit) -> Val {
    Val::Int(s as i64)
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._trump_set_level", |c: &Ctx| {
        _trump_set_level(&c.state).map(|o| o.map_or(Val::None, |(l, s)| Val::Tuple(vec![Val::Int(l), vsuit(s)])))
    }),
    ("native_bidder._benjamin_auction", |c: &Ctx| {
        _benjamin_auction(&c.state, &c.e, &c.system, false).map(|o| o.map_or(Val::None, Val::Bid))
    }),
    ("native_bidder._respond_to_1nt_competitive", |c: &Ctx| {
        _respond_to_1nt_competitive(&c.state, &c.e, &c.system).map(Val::Bid)
    }),
];
