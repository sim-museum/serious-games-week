// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]
#![allow(clippy::all)]

use super::nb_l0::*;
use super::{Ctx, Fun, Val};
use crate::bidder_base::{bid, bid_rank, double, is_legal_bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::SW;

type R = Result<Option<Bid>, String>;

const KEYERR: &str = "KeyError: None";

fn sc(s: Suit) -> char {
    suit_to_char(s)
}
fn osc(s: Option<Suit>) -> Result<char, String> {
    s.map(suit_to_char).ok_or_else(|| "AttributeError: NoneType".to_string())
}
fn rk(s: Suit) -> i64 {
    bid_rank(s).unwrap_or(-1)
}
fn rko(s: Option<Suit>) -> Result<i64, String> {
    bid_rank(s.ok_or(KEYERR)?)
}
fn legal(state: &AuctionState, b: &Bid) -> Result<bool, String> {
    is_legal_bid(Some(b), state.seat, &state.bids)
}
fn if_legal(state: &AuctionState, cand: Bid) -> R {
    Ok(if legal(state, &cand)? { Some(cand) } else { None })
}
fn nonpass(state: &AuctionState) -> Vec<(Seat, &Bid)> {
    state.bids.iter().filter(|(_, b)| !b.is_pass).map(|(s, b)| (*s, b)).collect()
}
fn is_dr(b: &Bid) -> bool {
    b.is_double || b.is_redouble
}
fn any_foreign(state: &AuctionState, calls: &[(Seat, &Bid)]) -> bool {
    let (me, pd) = (state.seat, seat_partner(state.seat));
    calls.iter().any(|(s, _)| *s != me && *s != pd)
}
fn opps_acted(state: &AuctionState) -> bool {
    let (me, pd) = (state.seat, seat_partner(state.seat));
    state.bids.iter().any(|(s, b)| *s != me && *s != pd && !b.is_pass)
}
fn lv(b: &Bid, level: i64, suit: Suit) -> bool {
    b.level == level && b.suit == Some(suit)
}
fn bidn(level: i64, suit: Suit, why: String) -> Bid {
    bid(level, suit, false, &why)
}
fn bida(level: i64, suit: Suit, why: String) -> Bid {
    bid(level, suit, true, &why)
}
fn l(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}
fn minl(e: &HandEval) -> i64 {
    *e.suit_lengths.iter().min().unwrap()
}

pub fn _xfer_minor_3m(state: &AuctionState, _e: &HandEval) -> R {
    if !SW.XFER_MINOR_3M {
        return Ok(None);
    }
    let nb = nonpass(state);
    if nb.len() != 5 || any_foreign(state, &nb) {
        return Ok(None);
    }
    let (o, t, acc, m, r) = (nb[0].1, nb[1].1, nb[2].1, nb[3].1, nb[4].1);
    if !(o.level == 1 && o.suit == Some(NOTRUMP) && t.level == 2
        && (t.suit == Some(DIAMONDS) || t.suit == Some(HEARTS)) && nb[1].0 == state.seat)
    {
        return Ok(None);
    }
    let mm = if t.suit == Some(DIAMONDS) { HEARTS } else { SPADES };
    if !(acc.suit == Some(mm) && m.level == 3 && (m.suit == Some(CLUBS) || m.suit == Some(DIAMONDS))
        && r.level == 3 && r.suit == Some(mm))
    {
        return Ok(None);
    }
    let cand = bidn(4, mm, format!("4{}: opener chose my major after my forcing 3{}", sc(mm), osc(m.suit)?));
    if_legal(state, cand)
}

pub fn _stayman_3nt_spades(state: &AuctionState, e: &HandEval) -> R {
    if !SW.STAYMAN_3NT_S || l(e, SPADES) < 4 {
        return Ok(None);
    }
    let nb = nonpass(state);
    let want: [(bool, i64, Option<Suit>); 4] =
        [(true, 1, Some(NOTRUMP)), (false, 2, Some(CLUBS)), (true, 2, Some(HEARTS)), (false, 3, Some(NOTRUMP))];
    let got: Vec<(bool, i64, Option<Suit>)> = nb.iter().map(|(s, b)| (*s == state.seat, b.level, b.suit)).collect();
    if got != want {
        return Ok(None);
    }
    if any_foreign(state, &nb) {
        return Ok(None);
    }
    let cand = bidn(4, SPADES, "4S: partner's Stayman was for spades (3NT denied hearts)".into());
    if_legal(state, cand)
}

pub fn _opener_4m_raised(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.OPENER_4M || state.my_bids.is_empty() || state.partner_bids.is_empty() {
        return Ok(None);
    }
    let op = &state.my_bids[0];
    let pl = state.partner_bids.last().unwrap();
    if !(state.opener_seat == Some(state.seat) && op.level == 1
        && (op.suit == Some(CLUBS) || op.suit == Some(DIAMONDS))
        && pl.level == 4 && pl.suit == op.suit
        && !(op.suit == Some(CLUBS) && _strong_club(system))
        && !state.my_bids.iter().any(|b| b.suit == Some(NOTRUMP)))
    {
        return Ok(None);
    }
    if opps_acted(state) {
        return Ok(None);
    }
    let m = op.suit.unwrap();
    for x in [CLUBS, DIAMONDS, HEARTS, SPADES] {
        if x == m || rk(x) <= rk(m) {
            continue;
        }
        let ln = l(e, x);
        if e.has_ace[x as usize] || e.has_king[x as usize] || ln <= 1 {
            let cand = bida(4, x, format!("Cue {}: control, partner's 4{} raise is forcing", sc(x), sc(m)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    let cand = bidn(5, m, format!("5{}: partner's 4{} raise, no control to cue", sc(m), sc(m)));
    if_legal(state, cand)
}

pub fn _checkback_2nt(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.CHECKBACK_2NT || system.strong_open_call == "1C" {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() < 3 || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let ((s0, b0), (s1, b1), (s2, b2)) = (calls[0], calls[1], calls[2]);
    let m_ok = b1.suit == Some(HEARTS) || b1.suit == Some(SPADES);
    if !(b0.level == 1 && (b0.suit == Some(DIAMONDS) || b0.suit == Some(HEARTS))
        && b1.level == 1 && m_ok
        && rko(b1.suit)? > rko(b0.suit)?
        && s2 == s0 && b2.level == 2 && b2.suit == Some(NOTRUMP)
        && s1 == seat_partner(s0))
    {
        return Ok(None);
    }
    let mm = b1.suit.unwrap();
    let oo = if mm == SPADES { HEARTS } else { SPADES };
    let rest = &calls[3..];
    let opener = s0 == state.seat;
    if !opener && rest.is_empty() {
        if e.hcp <= 12 && (l(e, mm) == 5 || (l(e, mm) >= 6 && l(e, oo) >= 4)) {
            return Ok(Some(bida(3, CLUBS, format!("3C: checkback over the 2NT rebid ({} {})", l(e, mm), sc(mm)))));
        }
        return Ok(None);
    }
    if rest.is_empty() || !(rest[0].1.level == 3 && rest[0].1.suit == Some(CLUBS)) {
        return Ok(None);
    }
    if opener && rest.len() == 1 {
        if mm == SPADES && l(e, HEARTS) >= 4 {
            return Ok(Some(bidn(3, HEARTS, "Checkback answer: four hearts".into())));
        }
        if l(e, mm) >= 3 {
            return Ok(Some(bidn(3, mm, format!("Checkback answer: three {}", sc(mm)))));
        }
        if mm == HEARTS && l(e, SPADES) >= 4 {
            return Ok(Some(bidn(3, SPADES, "Checkback answer: four spades".into())));
        }
        return Ok(Some(bidn(3, NOTRUMP, "Checkback answer: no fit".into())));
    }
    let a: Option<&Bid> = if rest.len() >= 2 { Some(rest[1].1) } else { None };
    if !opener && rest.len() == 2 {
        let a = a.unwrap();
        if a.suit == Some(mm) {
            return Ok(Some(bidn(4, mm, format!("4{}: opener has three-card support", sc(mm)))));
        }
        if a.suit == Some(oo) {
            if l(e, oo) >= 4 {
                return Ok(Some(bidn(4, oo, format!("4{}: four-four fit", sc(oo)))));
            }
            if mm == SPADES {
                return Ok(Some(bidn(3, SPADES, "3S: five spades, ask for three-card support".into())));
            }
            if l(e, mm) >= 6 {
                return Ok(Some(bidn(4, mm, format!("4{}: six-card suit", sc(mm)))));
            }
            return Ok(Some(bidn(3, NOTRUMP, "3NT: no major fit".into())));
        }
        if a.suit == Some(NOTRUMP) {
            if l(e, mm) >= 6 {
                return Ok(Some(bidn(4, mm, format!("4{}: six-card suit", sc(mm)))));
            }
            return Ok(Some(passb("Pass 3NT: no major fit")));
        }
        return Ok(None);
    }
    if opener && rest.len() == 3 {
        let c = rest[2].1;
        let a = a.unwrap();
        if a.suit == Some(HEARTS) && c.level == 3 && c.suit == Some(SPADES) {
            if l(e, SPADES) >= 3 {
                return Ok(Some(bidn(4, SPADES, "4S: three-card spade support".into())));
            }
            return Ok(Some(bidn(3, NOTRUMP, "3NT: two spades".into())));
        }
        if c.level >= 3 && c.suit.is_some() {
            return Ok(Some(passb("Partner placed the contract after the checkback")));
        }
        return Ok(None);
    }
    if !opener && rest.len() == 4 {
        return Ok(Some(passb("Opener placed the contract after the checkback")));
    }
    Ok(None)
}

pub fn _stayman_minor(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.STAYMAN_MINOR {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.is_empty() || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let (s0, b0) = calls[0];
    if !(s0 == seat_partner(state.seat) && b0.level == 1 && b0.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    if l(e, HEARTS).max(l(e, SPADES)) >= 4 || minl(e) > 1 {
        return Ok(None);
    }
    let t = _nt_response_thresholds(NtSys::Plain(system));
    if !(t.game_lo - 1 <= e.hcp && e.hcp < t.quant_lo) {
        return Ok(None);
    }
    let rest = &calls[1..];
    if rest.is_empty() {
        return Ok(Some(bida(2, CLUBS, "2C: game values, shortness, no major (Stayman first)".into())));
    }
    if !(rest[0].0 == state.seat && rest[0].1.level == 2 && rest[0].1.suit == Some(CLUBS)) {
        return Ok(None);
    }
    if rest.len() == 2 {
        let a = rest[1].1;
        let m = if l(e, CLUBS) >= l(e, DIAMONDS) { CLUBS } else { DIAMONDS };
        let major_short = (a.suit == Some(HEARTS) || a.suit == Some(SPADES)) && l(e, a.suit.unwrap()) <= 1;
        if l(e, m) >= 6 && a.level == 2 && !major_short {
            return Ok(Some(bidn(3, m, format!("3{}: six-card suit, game forcing after Stayman", sc(m)))));
        }
        return Ok(Some(bidn(3, NOTRUMP, "3NT: no major fit after Stayman".into())));
    }
    Ok(None)
}

pub fn _opener_after_f1nt(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.OPENER_F1NT || _strong_club(system) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if !(calls.len() == 2 || calls.len() == 3) || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let ((s0, o), (s1, r)) = (calls[0], calls[1]);
    if !((o.suit == Some(HEARTS) || o.suit == Some(SPADES)) && o.level == 1
        && r.level == 1 && r.suit == Some(NOTRUMP) && s1 == seat_partner(s0))
    {
        return Ok(None);
    }
    let mm = o.suit.unwrap();
    let hcp = e.hcp;
    if calls.len() == 3 {
        if s1 != state.seat {
            return Ok(None);
        }
        let c = calls[2].1;
        if c.level == 2 && c.suit == Some(NOTRUMP) {
            return Ok(Some(if hcp >= 7 {
                bidn(3, NOTRUMP, format!("3NT: {} HCP opposite 18-19", hcp))
            } else {
                passb("Pass 2NT: minimum")
            }));
        }
        if c.level == 2 && (c.suit == Some(CLUBS) || c.suit == Some(DIAMONDS)) && l(e, mm) == 2
            && hcp <= 10 && l(e, c.suit.unwrap()) <= 4
        {
            return Ok(Some(bidn(2, mm, format!("2{}: preference, doubleton", sc(mm)))));
        }
        if c.level == 3 && c.suit == Some(mm) {
            return Ok(Some(if (l(e, mm) >= 3 && hcp >= 6) || (l(e, mm) >= 2 && hcp >= 9) {
                bidn(4, mm, format!("4{}: {} trumps, {} HCP opposite the jump rebid", sc(mm), l(e, mm), hcp))
            } else {
                passb(&format!("Pass 3{}: minimum", sc(mm)))
            }));
        }
        return Ok(None);
    }
    if s0 != state.seat {
        return Ok(None);
    }
    let flat = e.distribution == [5, 3, 3, 2] || e.distribution == [4, 3, 3, 3];
    if SW.F1NT_JUMPSHIFT && !flat {
        let mut sides: Vec<Suit> = [HEARTS, DIAMONDS, CLUBS].into_iter().filter(|&x| x != mm && l(e, x) >= 4).collect();
        if mm == HEARTS {
            sides = [DIAMONDS, CLUBS].into_iter().filter(|&x| l(e, x) >= 4).collect();
        }
        if !sides.is_empty() {
            let mut x = sides[0];
            for &y in &sides[1..] {
                if (l(e, y), rk(y)) > (l(e, x), rk(x)) {
                    x = y;
                }
            }
            if (hcp >= 15 && (l(e, mm) >= 6 || l(e, x) >= 5)) || hcp >= 17 {
                let cand = bidn(
                    3,
                    x,
                    format!("3{}: jump shift over the forcing 1NT ({} HCP, {}-{})", sc(x), hcp, l(e, mm), l(e, x)),
                );
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
        }
    }
    let d = e.distribution;
    let six = l(e, mm) == 6 && 16 <= hcp && hcp <= 17
        && (d == [6, 3, 2, 2] || d == [6, 3, 3, 1] || d == [6, 2, 2, 3] || d == [6, 3, 2, 2]);
    if six || (l(e, mm) >= 7 && 14 <= hcp && hcp <= 17) {
        return Ok(Some(bidn(3, mm, format!("3{}: {}-card suit, {} HCP over the forcing 1NT", sc(mm), l(e, mm), hcp))));
    }
    if l(e, mm) == 5 && flat {
        if 16 <= hcp && hcp <= 19 {
            return Ok(Some(bidn(2, NOTRUMP, format!("2NT: {} HCP balanced over the forcing 1NT", hcp))));
        }
        if 12 <= hcp && hcp <= 15 {
            let m = if l(e, CLUBS) >= 3 { CLUBS } else { DIAMONDS };
            return Ok(Some(bidn(2, m, format!("2{}: three-card minor over the forcing 1NT", sc(m)))));
        }
        if hcp <= 11 {
            return Ok(Some(passb("Pass 1NT: 5-3-3-2 minimum")));
        }
    }
    Ok(None)
}

pub fn _p1d_2h_majors(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1D_2H_MAJORS || !_strong_club(system) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.is_empty() || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let (s0, b0) = calls[0];
    if !(b0.level == 1 && b0.suit == Some(DIAMONDS)) {
        return Ok(None);
    }
    if calls.len() == 1 && s0 == seat_partner(state.seat) {
        if l(e, SPADES) == 5 && (l(e, HEARTS) == 4 || l(e, HEARTS) == 5) && 5 <= e.hcp && e.hcp <= 9 {
            return Ok(Some(bida(2, HEARTS, "2H: both majors (5+S, 4+H), weak".into())));
        }
        return Ok(None);
    }
    if calls.len() >= 2 && calls[1].1.level == 2 && calls[1].1.suit == Some(HEARTS) && calls[1].0 == seat_partner(s0) {
        if calls.len() == 2 && s0 == state.seat {
            if l(e, SPADES) >= 2 {
                return Ok(Some(bidn(2, SPADES, "2S: preference to partner's spades (both majors)".into())));
            }
            if l(e, DIAMONDS) >= 6 {
                return Ok(Some(bidn(3, DIAMONDS, "3D: six diamonds, short spades (partner's both majors)".into())));
            }
            return Ok(Some(passb("Pass 2H: short spades (partner's both majors)")));
        }
        if calls.len() == 3 && s0 != state.seat {
            return Ok(Some(passb("Pass: opener chose the major")));
        }
    }
    Ok(None)
}

pub fn _ml_2d_doubled(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.ML_2D_DOUBLED {
        return Ok(None);
    }
    let Some(ml) = _multi_landy_mine(state, system) else { return Ok(None) };
    if ml.suit != Some(DIAMONDS) || ml.level != 2 || state.my_bids.iter().filter(|b| !b.is_pass).count() != 1 {
        return Ok(None);
    }
    let i = state.bids.iter().position(|(s, b)| *s == state.seat && !b.is_pass).ok_or("StopIteration")?;
    let after = &state.bids[i + 1..];
    if !(after.len() == 3 && after[0].1.is_double && after[1].1.is_pass && after[2].1.is_pass) {
        return Ok(None);
    }
    let m = if l(e, SPADES) > l(e, HEARTS) { SPADES } else { HEARTS };
    Ok(Some(bidn(2, m, format!("Multi-Landy 2D doubled: show my {}", sc(m)))))
}

pub fn _m1h_1s(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.M1H_1S || _strong_club(system) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 2 || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let ((s0, o), (_s1, r)) = (calls[0], calls[1]);
    if !(s0 == state.seat && o.level == 1 && (o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS))
        && r.level == 1 && r.suit == Some(HEARTS))
    {
        return Ok(None);
    }
    if l(e, SPADES) != 4 || l(e, HEARTS) >= 4 {
        return Ok(None);
    }
    if e.hcp >= 18 && minl(e) <= 1 {
        return Ok(None);
    }
    Ok(Some(bidn(1, SPADES, "1S: four spades up the line".into())))
}

pub fn _p1d_2d_relay(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1D_2D_RELAY || system.strong_open_call != "1C" {
        return Ok(None);
    }
    if state.opp_overcalled || opps_acted(state) {
        return Ok(None);
    }
    let ours: Vec<&Bid> = state.bids.iter().filter(|(_, b)| !b.is_pass).map(|(_, b)| b).collect();
    if ours.len() < 2 || !(ours[0].level == 1 && ours[0].suit == Some(DIAMONDS) && ours[1].level == 2 && ours[1].suit == Some(DIAMONDS)) {
        return Ok(None);
    }
    let opener = state.opener_seat == Some(state.seat);
    let seq: Vec<(i64, Option<Suit>)> = ours[2..].iter().map(|b| (b.level, b.suit)).collect();
    let h2 = (2, Some(HEARTS));
    let s2 = (2, Some(SPADES));
    let n2 = (2, Some(NOTRUMP));
    let bal = e.is_balanced || e.is_semi_balanced;
    if opener && seq.is_empty() {
        if bal && e.hcp <= 14 {
            return Ok(Some(bida(2, HEARTS, "Precision 1D-2D: 2H, balanced minimum (2NT after the 2S relay)".into())));
        }
        return Ok(None);
    }
    if !opener && seq == [h2] {
        if e.hcp >= 8 {
            return Ok(Some(bida(2, SPADES, "Precision 1D-2D-2H: 2S relay".into())));
        }
        return Ok(None);
    }
    if opener && seq == [h2, s2] {
        if bal {
            return Ok(Some(bidn(2, NOTRUMP, "Precision 1D-2D-2H-2S: 2NT, balanced 11-14".into())));
        }
        if l(e, CLUBS) >= 4 {
            return Ok(Some(bidn(3, CLUBS, "Precision 1D-2D-2H-2S: four clubs".into())));
        }
        return Ok(Some(bidn(3, DIAMONDS, "Precision 1D-2D-2H-2S: diamonds, unbalanced".into())));
    }
    if !opener && seq == [h2, s2, n2] {
        if e.hcp >= 12 {
            return Ok(Some(bidn(3, NOTRUMP, "Precision 1D-2D-2H-2S-2NT: game, 12+".into())));
        }
        return Ok(Some(bidn(3, DIAMONDS, "Precision 1D-2D-2H-2S-2NT: sign off in 3D".into())));
    }
    Ok(None)
}

pub fn _raise_free_major(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.RAISE_FREE_MAJOR {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 3 || calls[0].0 != state.seat {
        return Ok(None);
    }
    let (op, ov, fr) = (calls[0].1, calls[1].1, calls[2].1);
    let me = state.seat;
    let pd = seat_partner(me);
    let suit_none_nt = |s: Option<Suit>| s.is_none() || s == Some(NOTRUMP);
    if op.level != 1 || suit_none_nt(op.suit)
        || (op.suit == Some(CLUBS) && _strong_club(system))
        || calls[1].0 == me || calls[1].0 == pd
        || ov.is_double || ov.level != 1 || suit_none_nt(ov.suit)
        || calls[2].0 != pd
        || fr.level != 2 || !(fr.suit == Some(HEARTS) || fr.suit == Some(SPADES))
        || fr.suit == op.suit || fr.suit == ov.suit
    {
        return Ok(None);
    }
    let frs = fr.suit.unwrap();
    if l(e, frs) < 3 {
        if SW.FREE_BID_2NT && e.hcp <= 14 && _has_stopper(e, ov.suit.unwrap()) && fr.level == 2
            && legal(state, &bid(2, NOTRUMP, false, ""))?
        {
            return Ok(Some(bidn(
                2,
                NOTRUMP,
                format!("2NT over partner's free 2{}: minimum, {} stopped", sc(frs), sc(ov.suit.unwrap())),
            )));
        }
        return Ok(None);
    }
    let lvl = if e.hcp >= 16 { 4 } else { 3 };
    Ok(Some(bidn(lvl, frs, format!("Raise partner's free 2{}: {} trumps, {} HCP", sc(frs), l(e, frs), e.hcp))))
}

pub fn _kokish_21_opener(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !(SW.KOKISH_21 && SW.KOKISH_21B) || system.name != "TwoOverOne" {
        return Ok(None);
    }
    let ours = (state.seat, seat_partner(state.seat));
    if state.bids.iter().any(|(s, b)| {
        *s != ours.0 && *s != ours.1 && !b.is_pass && !(SW.KOKISH_21C && is_dr(b))
    }) {
        return Ok(None);
    }
    let seq: Vec<(Seat, &Bid)> =
        state.bids.iter().filter(|(s, b)| (*s == ours.0 || *s == ours.1) && !b.is_pass).map(|(s, b)| (*s, b)).collect();
    let want = [(2, Some(CLUBS)), (2, Some(DIAMONDS)), (2, Some(HEARTS)), (2, Some(SPADES))];
    let got: Vec<(i64, Option<Suit>)> = seq.iter().map(|(_, b)| (b.level, b.suit)).collect();
    if seq.len() != 4 || got != want || seq[0].0 != state.seat {
        return Ok(None);
    }
    let h = l(e, HEARTS);
    if h >= 5 && l(e, SPADES) >= 4 {
        return Ok(Some(bidn(3, SPADES, "Kokish: hearts and S after the relay".into())));
    }
    let m = if l(e, DIAMONDS) > l(e, CLUBS) { DIAMONDS } else { CLUBS };
    if h >= 5 && l(e, m) >= 4 {
        return Ok(Some(bidn(3, m, format!("Kokish: hearts and {} after the relay", sc(m)))));
    }
    if h < 5 || (h == 5 && e.is_balanced) {
        return Ok(Some(bidn(2, NOTRUMP, "Kokish: 2NT, big balanced hand after the relay".into())));
    }
    Ok(None)
}

pub fn _double_slam_save(state: &AuctionState) -> R {
    if !SW.DOUBLE_SLAM_SAVE {
        return Ok(None);
    }
    let ours = (state.seat, seat_partner(state.seat));
    let Some((ls, b)) = &state.last_non_pass else { return Ok(None) };
    if *ls == ours.0 || *ls == ours.1 {
        return Ok(None);
    }
    if b.is_double || b.is_redouble || b.suit.is_none() || b.suit == Some(NOTRUMP) || b.level != 6 {
        return Ok(None);
    }
    let n = state
        .bids
        .iter()
        .filter(|(s, c)| *s != ours.0 && *s != ours.1 && !c.is_pass && !c.is_double && !c.is_redouble && c.level >= 6)
        .count();
    if n != 1 {
        return Ok(None);
    }
    let calls = &state.bids;
    let k = calls.len();
    if k < 4 {
        return Ok(None);
    }
    let c4 = &calls[k - 4];
    let c4s = c4.1.suit;
    if !(c4.0 == state.seat && !c4.1.is_pass && c4.1.level == 6
        && !(c4s.is_none() || c4s == Some(NOTRUMP) || c4s == b.suit)
        && calls[k - 3].1.is_pass && calls[k - 2].1.is_pass && calls[k - 1].1 == *b)
    {
        return Ok(None);
    }
    Ok(Some(double(&format!("Double their 6{} save over our slam", osc(b.suit)?))))
}

pub fn _open_4nt_answer(state: &AuctionState, e: &HandEval) -> R {
    if !SW.OPEN_4NT_ANS {
        return Ok(None);
    }
    let np = nonpass(state);
    let pd = seat_partner(state.seat);
    if np.is_empty() || np[0].0 != pd || np[0].1.level != 4 || np[0].1.suit != Some(NOTRUMP) {
        return Ok(None);
    }
    if np.len() == 3 && np[1].0 == state.seat {
        if np[2].0 == pd {
            return Ok(Some(passb("Partner placed the contract after the 4NT opening")));
        }
        return Ok(None);
    }
    if np.len() != 1 {
        return Ok(None);
    }
    let aces = e.has_ace.iter().filter(|&&x| x).count();
    if aces == 2 {
        return Ok(Some(bidn(5, HEARTS, "Answer partner's 4NT opening: two aces".into())));
    }
    if aces == 1 || aces == 4 {
        return Ok(Some(bidn(
            5,
            CLUBS,
            format!("Answer partner's 4NT opening: {} ace{} (1 or 4)", aces, if aces > 1 { "s" } else { "" }),
        )));
    }
    Ok(Some(bidn(5, DIAMONDS, format!("Answer partner's 4NT opening: {} aces (0 or 3)", aces))))
}

pub fn _p1d_minors_3c(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1D_MINORS_3C || system.strong_open_call != "1C" {
        return Ok(None);
    }
    if state.opener_seat != Some(state.seat) || state.my_bids.len() != 1 {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 2 || any_foreign(state, &calls) {
        return Ok(None);
    }
    let (o, r) = (calls[0].1, calls[1].1);
    if !(o.level == 1 && o.suit == Some(DIAMONDS) && r.level == 1 && (r.suit == Some(HEARTS) || r.suit == Some(SPADES))) {
        return Ok(None);
    }
    if l(e, DIAMONDS) >= 5 && l(e, CLUBS) >= 5 && e.hcp >= 13 {
        return Ok(Some(bidn(3, CLUBS, "Precision 1D-1M-3C: five-five+ minors, 13+".into())));
    }
    Ok(None)
}

pub fn _p1d_1h_1s(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1D_1H_1S || system.strong_open_call != "1C" {
        return Ok(None);
    }
    if state.opener_seat != Some(state.seat) || state.my_bids.len() != 1 {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 2 || any_foreign(state, &calls) {
        return Ok(None);
    }
    let (o, r) = (calls[0].1, calls[1].1);
    if !(o.level == 1 && o.suit == Some(DIAMONDS) && r.level == 1 && r.suit == Some(HEARTS)) {
        return Ok(None);
    }
    if l(e, SPADES) >= 4 && l(e, HEARTS) <= 3 && (e.is_balanced || e.is_semi_balanced) {
        return Ok(Some(bidn(1, SPADES, "Precision 1D-1H-1S: four spades, balanced (up the line)".into())));
    }
    Ok(None)
}

pub fn _resp_1s_3h(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.RESP_1S_3H || system.strong_open_call == "1C" {
        return Ok(None);
    }
    if !state.my_bids.is_empty() || state.opener_seat != Some(seat_partner(state.seat)) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 1 || !(calls[0].1.level == 1 && calls[0].1.suit == Some(HEARTS)) {
        return Ok(None);
    }
    if l(e, HEARTS) == 3 && l(e, SPADES) >= 4 && 6 <= e.hcp && e.hcp <= 12 {
        return Ok(Some(bidn(1, SPADES, "1S response (4+ spades) before showing three hearts".into())));
    }
    Ok(None)
}

pub fn _resp_1nt_misfit(raw: &Bid, state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.RESP_1NT_MISFIT || !raw.is_pass || !state.my_bids.is_empty()
        || !system.has("resp.major.forcing_1nt")
        || state.opener_seat != Some(seat_partner(state.seat))
    {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 1 || !(calls[0].1.level == 1 && calls[0].1.suit == Some(SPADES)) {
        return Ok(None);
    }
    if 4 <= e.hcp && e.hcp <= 5 && l(e, SPADES) <= 1 && l(e, HEARTS).max(l(e, DIAMONDS)).max(l(e, CLUBS)) >= 5 {
        let cand = bidn(1, NOTRUMP, "1NT forcing: misfit, a long suit to show (4-5 HCP)".into());
        return if_legal(state, cand);
    }
    Ok(None)
}

pub fn _negx_raise_comp(raw: &Bid, state: &AuctionState, e: &HandEval) -> R {
    if !SW.NEGX_RAISE_COMP || !raw.is_pass {
        return Ok(None);
    }
    let pd = seat_partner(state.seat);
    if state.opener_seat != Some(pd) {
        return Ok(None);
    }
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    let pb: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if mine.len() != 1 || !mine[0].is_double || pb.len() != 2 {
        return Ok(None);
    }
    let ans = pb[1];
    if ans.is_double || ans.is_redouble || ans.suit.is_none() || ans.suit == Some(NOTRUMP) {
        return Ok(None);
    }
    let asuit = ans.suit.unwrap();
    if state.suit_bid_by_opps.contains(&asuit) {
        return Ok(None);
    }
    let (ls, lb) = state.bids.last().ok_or("IndexError: list index out of range")?;
    if *ls == pd || lb.is_pass || lb.is_double || lb.is_redouble {
        return Ok(None);
    }
    if crate::fixes::on("NEGX_RAISE_ORDER") {
        let me = state.seat;
        let i_dbl = state.bids.iter().position(|(s, b)| *s == me && !b.is_pass);
        let i_ans = state.bids.iter().enumerate().filter(|(_, (s, b))| *s == pd && !b.is_pass).map(|(i, _)| i).nth(1);
        if !matches!((i_dbl, i_ans), (Some(d), Some(a)) if a > d) {
            return Ok(None);
        }
    }
    if l(e, asuit) < 4 || !(6 <= e.hcp && e.hcp <= 10) {
        return Ok(None);
    }
    let lvl = _cheapest_level_over_auction(state, asuit)?;
    if lvl > 3 {
        return Ok(None);
    }
    let cand = bidn(
        lvl,
        asuit,
        format!("Raise partner's {} in competition after my negative X (4 trumps, {} HCP)", sc(asuit), e.hcp),
    );
    if_legal(state, cand)
}

pub fn _cue_raise_answer(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.CUE_RAISE {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 3 {
        return Ok(None);
    }
    let ((s0, o), (s1, ov), (s2, c)) = (calls[0], calls[1], calls[2]);
    let me = state.seat;
    let lho = crate::models::seat_next(me);
    let rho = crate::models::seat_next(crate::models::seat_next(lho));
    let o_ok = o.suit == Some(HEARTS) || o.suit == Some(SPADES);
    if !(s0 == me && o.level == 1 && o_ok
        && (s1 == lho || s1 == rho)
        && s2 == seat_partner(me)
        && !(ov.suit.is_none() || ov.suit == Some(NOTRUMP) || ov.suit == o.suit)
        && !ov.is_double && ov.level == 2
        && c.level == 3 && c.suit == ov.suit)
    {
        return Ok(None);
    }
    if !state.bids.last().ok_or("IndexError")?.1.is_pass {
        return Ok(None);
    }
    let mx = if _strong_club(system) { 13 } else { 14 };
    let os = o.suit.unwrap();
    let shape_ok = SW.CUE_ANSWER_SHAPE && (l(e, os) >= 6 || e.singletons != 0 || e.voids != 0);
    if e.hcp <= mx && !shape_ok {
        return Ok(Some(bidn(3, os, format!("3{}: minimum opposite the cue raise", sc(os)))));
    }
    Ok(Some(bidn(4, os, format!("4{}: accept the cue raise ({} HCP)", sc(os), e.hcp))))
}

pub fn _passed_2nt_raise(state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> R {
    if !SW.PASSED_2NT_RAISE {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.is_empty() || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let (s0, b0) = calls[0];
    if !(b0.level == 1 && (b0.suit == Some(HEARTS) || b0.suit == Some(SPADES))) {
        return Ok(None);
    }
    let mm = b0.suit.unwrap();
    let resp = seat_partner(s0);
    let idx_open = state.bids.iter().position(|(_, b)| !b.is_pass).ok_or("StopIteration")?;
    if !state.bids[..idx_open].iter().any(|(s, _)| *s == resp) {
        return Ok(None);
    }
    let rest = &calls[1..];
    if state.seat == resp && rest.is_empty() {
        if l(e, mm) >= 4 && 9 <= e.hcp && e.hcp <= 12 {
            return Ok(Some(bida(2, NOTRUMP, format!("2NT: passed-hand limit raise ({} trumps, {} HCP)", l(e, mm), e.hcp))));
        }
        return Ok(None);
    }
    if rest.is_empty() || !(rest[0].0 == resp && rest[0].1.level == 2 && rest[0].1.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    if state.seat == s0 && rest.len() == 1 {
        if e.hcp >= 14 {
            return Ok(Some(bidn(4, mm, format!("4{}: accept the passed-hand limit raise ({} HCP)", sc(mm), e.hcp))));
        }
        return Ok(Some(bidn(3, mm, format!("3{}: minimum opposite the passed-hand limit raise", sc(mm)))));
    }
    if state.seat == resp && rest.len() == 2 {
        let a = rest[1].1;
        let not_m_nt = a.suit != Some(mm) && a.suit != Some(NOTRUMP);
        let first = if not_m_nt && a.level <= 4 { rko(a.suit)? < rk(mm) } else { false };
        if first || (a.level == 3 && not_m_nt) {
            return Ok(Some(bidn(4, mm, format!("4{}: accept opener's try after my limit raise", sc(mm)))));
        }
        if a.suit == Some(mm) && a.level == 3 && e.hcp >= 11 {
            return Ok(Some(bidn(4, mm, format!("4{}: top of the passed-hand limit raise", sc(mm)))));
        }
        return Ok(Some(passb("Pass: opener placed the contract after my limit raise")));
    }
    Ok(None)
}

pub fn _drury(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.DRURY || !system.raw_rules.keys().any(|k| k.starts_with("resp.major.drury")) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.is_empty() || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let (s0, b0) = calls[0];
    if !(b0.level == 1 && (b0.suit == Some(HEARTS) || b0.suit == Some(SPADES))) {
        return Ok(None);
    }
    let mm = b0.suit.unwrap();
    let resp = seat_partner(s0);
    let idx_open = state.bids.iter().position(|(_, b)| !b.is_pass).ok_or("StopIteration")?;
    if !state.bids[..idx_open].iter().any(|(s, _)| *s == resp) {
        return Ok(None);
    }
    let rest = &calls[1..];
    if state.seat == resp && rest.is_empty() {
        let mut ls = e.suit_lengths;
        ls.sort();
        let flat10 = SW.DRURY_11 && e.hcp == 10 && ls[0] >= 2 && ls[1] >= 3;
        if l(e, mm) == 3 && 10 <= e.hcp && e.hcp <= 12 && !flat10 {
            return Ok(Some(bida(2, CLUBS, format!("2C: Drury, three-card {} limit raise ({} HCP)", sc(mm), e.hcp))));
        }
        return Ok(None);
    }
    let r0 = rest.first().ok_or("IndexError: list index out of range")?;
    if !(r0.0 == resp && r0.1.level == 2 && r0.1.suit == Some(CLUBS)) {
        return Ok(None);
    }
    if state.seat == s0 && rest.len() == 1 {
        if e.hcp <= 11 {
            return Ok(Some(bidn(2, mm, format!("2{}: sub-minimum opposite Drury", sc(mm)))));
        }
        if e.hcp >= 16 {
            return Ok(Some(bida(2, NOTRUMP, format!("2NT: {} HCP opposite Drury", e.hcp))));
        }
        if mm == SPADES && l(e, HEARTS) >= 4 {
            return Ok(Some(bidn(2, HEARTS, "2H: full opening with four hearts opposite Drury".into())));
        }
        return Ok(Some(bida(2, DIAMONDS, "2D: full opening opposite Drury".into())));
    }
    if rest.len() < 2 || rest[1].0 != s0 {
        return Ok(None);
    }
    let a = rest[1].1;
    if state.seat == resp && rest.len() == 2 {
        if !(l(e, mm) == 3 && 10 <= e.hcp && e.hcp <= 12) {
            return Ok(None);
        }
        if a.level == 2 && a.suit == Some(mm) {
            return Ok(Some(passb("Pass: opener's minimum after my Drury")));
        }
        if a.level == 2 && a.suit == Some(DIAMONDS) {
            return Ok(Some(bidn(3, mm, format!("3{}: my Drury limit raise opposite a full opening", sc(mm)))));
        }
        if a.level == 2 && a.suit == Some(HEARTS) && mm == SPADES {
            if l(e, HEARTS) >= 4 {
                return Ok(Some(bidn(3, HEARTS, "3H: four hearts opposite opener's second suit".into())));
            }
            return Ok(Some(bidn(3, mm, format!("3{}: my Drury limit raise opposite a full opening", sc(mm)))));
        }
        if a.level == 2 && a.suit == Some(NOTRUMP) {
            if e.is_balanced {
                return Ok(Some(bidn(3, NOTRUMP, "3NT: balanced Drury opposite 16+".into())));
            }
            return Ok(Some(bidn(3, mm, format!("3{}: Drury fit opposite 16+", sc(mm)))));
        }
        return Ok(None);
    }
    if state.seat == s0 && rest.len() == 3 && rest[2].0 == resp {
        let c = rest[2].1;
        if a.level != 2 || a.suit == Some(mm) {
            return Ok(None);
        }
        if c.level == 3 && (c.suit == Some(mm) || c.suit == Some(HEARTS)) {
            let cs = c.suit.unwrap();
            return Ok(Some(bidn(4, cs, format!("4{}: game opposite the Drury raise", sc(cs)))));
        }
        if c.level == 3 && c.suit == Some(NOTRUMP) {
            if e.is_balanced {
                return Ok(Some(passb("Pass 3NT: balanced opposite the Drury raise")));
            }
            return Ok(Some(bidn(4, mm, format!("4{}: unbalanced opposite the Drury raise", sc(mm)))));
        }
    }
    Ok(None)
}

pub fn _p1c_1h_stayman(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1C_1H_STAYMAN || !_strong_club(system) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() < 3 || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let ((s0, b0), (s1, b1), (s2, b2)) = (calls[0], calls[1], calls[2]);
    if !(lv(b0, 1, CLUBS) && lv(b1, 1, HEARTS) && lv(b2, 1, NOTRUMP) && s2 == s0 && s1 == seat_partner(s0)) {
        return Ok(None);
    }
    let rest = &calls[3..];
    let four = l(e, HEARTS) >= 4 || l(e, SPADES) >= 4;
    if state.seat == s1 && rest.is_empty() {
        if SW.P1C_1H_FLAT && four && e.distribution == [4, 3, 3, 3] && 8 <= e.hcp && e.hcp <= 13 {
            return Ok(Some(bidn(3, NOTRUMP, format!("3NT: flat {} opposite 1C-1H-1NT, no Stayman", e.hcp))));
        }
        if four && e.hcp <= 13 && l(e, HEARTS) <= 4 && l(e, SPADES) <= 4 {
            return Ok(Some(bida(2, CLUBS, "2C: Stayman over 1C-1H-1NT".into())));
        }
        return Ok(None);
    }
    if rest.is_empty() || !(rest[0].1.level == 2 && rest[0].1.suit == Some(CLUBS)) {
        return Ok(None);
    }
    if state.seat == s0 && rest.len() == 1 {
        if l(e, HEARTS) >= 4 {
            return Ok(Some(bidn(2, HEARTS, "Stayman answer: four hearts".into())));
        }
        if l(e, SPADES) >= 4 {
            return Ok(Some(bidn(2, SPADES, "Stayman answer: four spades".into())));
        }
        return Ok(Some(bida(2, DIAMONDS, "Stayman answer: no four-card major".into())));
    }
    if state.seat == s1 && rest.len() == 2 && four && e.hcp <= 13 {
        let a = rest[1].1;
        let weak = e.hcp <= 9;
        if SW.P1C_2D_2H && a.level == 2 && a.suit == Some(DIAMONDS) && l(e, HEARTS) == 4 && 8 <= e.hcp {
            return Ok(Some(bidn(2, HEARTS, "2H: four hearts over the 2D denial (game forcing)".into())));
        }
        if a.level == 2 && (a.suit == Some(HEARTS) || a.suit == Some(SPADES)) && l(e, a.suit.unwrap()) >= 4 {
            let lvl = if weak { 3 } else { 4 };
            return Ok(Some(bidn(lvl, a.suit.unwrap(), format!("{}{}: four-four fit after Stayman", lvl, sc(a.suit.unwrap())))));
        }
        let lvl = if weak { 2 } else { 3 };
        return Ok(Some(bidn(lvl, NOTRUMP, format!("{}NT: no major fit after Stayman", lvl))));
    }
    if SW.P1C_2D_2H_READ && state.seat == s1 && rest.len() == 4
        && _is_call(rest[1].1, 2, DIAMONDS) && rest[2].0 == s1
        && _is_call(rest[2].1, 2, HEARTS) && _is_call(rest[3].1, 3, HEARTS)
        && l(e, HEARTS) == 4 && e.hcp <= 13
    {
        return Ok(Some(bidn(3, NOTRUMP, "3NT: opener's 3H shows three hearts, no 4-4 fit".into())));
    }
    if state.seat == s0 && rest.len() == 3 {
        let (a, c) = (rest[1].1, rest[2].1);
        if c.suit == Some(NOTRUMP) && c.level == 3 && a.suit == Some(HEARTS) && l(e, SPADES) >= 4 {
            return Ok(Some(bidn(4, SPADES, "4S: partner's Stayman showed spades, I hold four".into())));
        }
        if c.suit == Some(NOTRUMP) && c.level == 2 {
            return Ok(Some(if e.hcp >= 18 {
                bidn(3, NOTRUMP, "3NT: accept the invitation after Stayman".into())
            } else {
                passb("Pass 2NT: minimum after Stayman")
            }));
        }
        if c.level == 3 && c.suit == a.suit && (a.suit == Some(HEARTS) || a.suit == Some(SPADES)) {
            let cs = c.suit.unwrap();
            return Ok(Some(if e.hcp >= 18 {
                bidn(4, cs, format!("4{}: accept the invitation after Stayman", sc(cs)))
            } else {
                passb("Pass the invitation: minimum after Stayman")
            }));
        }
        if (c.suit == Some(NOTRUMP) && c.level == 3) || (c.level == 4 && c.suit == a.suit) {
            return Ok(Some(passb("Pass: partner placed the contract after Stayman")));
        }
    }
    Ok(None)
}

pub fn _p1c_1h_minor(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1C_1H_MINOR || !_strong_club(system) {
        return Ok(None);
    }
    let calls = nonpass(state);
    if calls.len() != 2 || any_foreign(state, &calls) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let ((s0, b0), (_, b1)) = (calls[0], calls[1]);
    if !(s0 == state.seat && lv(b0, 1, CLUBS) && lv(b1, 1, HEARTS)) {
        return Ok(None);
    }
    let (lc, ld) = (l(e, CLUBS), l(e, DIAMONDS));
    if lc.max(ld) < 5 || e.hcp > 21 {
        return Ok(None);
    }
    let short = minl(e) <= 1;
    if !(short || lc.max(ld) >= 6 || lc.min(ld) >= 4) {
        return Ok(None);
    }
    let m = if ld >= lc { DIAMONDS } else { CLUBS };
    Ok(Some(bidn(2, m, format!("2{}: natural over the balanced 1H, unbalanced / long minor", sc(m)))))
}

pub fn _rebid_2nt_answer(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.REBID_2NT_ANS || state.opener_seat != Some(state.seat) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 1 || op.suit.is_none() || op.suit == Some(NOTRUMP) || (op.suit == Some(CLUBS) && _strong_club(system)) {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    let pts: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if mine.len() != 2 || pts.is_empty() {
        return Ok(None);
    }
    let (r2, pl) = (mine[1], *pts.last().unwrap());
    if r2.is_double || r2.is_redouble || r2.level != 2 || r2.suit.is_none() || r2.suit == Some(NOTRUMP)
        || r2.alert || pl.is_double || pl.is_redouble || pl.level != 2 || pl.suit != Some(NOTRUMP)
    {
        return Ok(None);
    }
    let p1 = pts[0];
    if pts.len() > 2
        || (pts.len() == 2
            && (p1.is_double || p1.is_redouble || p1.suit.is_none() || p1.suit == Some(NOTRUMP)
                || p1.suit == r2.suit || p1.alert))
    {
        return Ok(None);
    }
    let lens = [l(e, CLUBS), l(e, DIAMONDS), l(e, HEARTS), l(e, SPADES)];
    if e.hcp >= 13 && (e.is_balanced || (*lens.iter().min().unwrap() >= 2 && lens.iter().filter(|&&n| n >= 4).count() == 1)) {
        let x = bidn(3, NOTRUMP, format!("3NT over partner's 2NT ({} HCP)", e.hcp));
        return if_legal(state, x);
    }
    if pts.len() == 2 && (p1.suit == Some(HEARTS) || p1.suit == Some(SPADES)) && l(e, p1.suit.unwrap()) == 3 {
        let ps = p1.suit.unwrap();
        let x = bidn(if e.hcp >= 15 { 4 } else { 3 }, ps, format!("Three-card support for partner's {} over 2NT", sc(ps)));
        return if_legal(state, x);
    }
    let mut long_s = CLUBS;
    let key = |x: Suit| (l(e, x), x == ops);
    for x in [DIAMONDS, HEARTS, SPADES] {
        if key(x) > key(long_s) {
            long_s = x;
        }
    }
    let six = l(e, long_s) >= 6;
    let x;
    if six && e.hcp <= 12 {
        x = bidn(3, long_s, format!("Six-card {} over partner's 2NT, minimum", sc(long_s)));
    } else if e.hcp >= 13 && (six || e.is_balanced || e.is_semi_balanced) {
        x = bidn(3, NOTRUMP, format!("3NT over partner's 2NT ({} HCP)", e.hcp));
    } else if e.hcp >= 13 {
        x = bidn(3, ops, format!("Back to my {} over partner's 2NT ({} HCP)", sc(ops), e.hcp));
    } else {
        return Ok(None);
    }
    if_legal(state, x)
}

pub fn _nt_opener_x(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.NT_OPENER_X || state.opener_seat != Some(state.seat) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 1 || op.suit != Some(NOTRUMP) || state.my_bids.len() != 1 {
        return Ok(None);
    }
    let me = state.seat;
    let pd = seat_partner(me);
    let last = &state.last_non_pass;
    let theirs: Vec<&Bid> =
        state.bids.iter().filter(|(s, b)| *s != me && *s != pd && !b.is_pass && !b.is_redouble).map(|(_, b)| b).collect();
    if theirs.len() != 1 || theirs[0].suit.is_none() || theirs[0].suit == Some(NOTRUMP) || theirs[0].level != 2 {
        return Ok(None);
    }
    let t = theirs[0].suit.unwrap();
    let pnb: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if pnb.is_empty() && last.as_ref().is_some_and(|(s, _)| *s != me && *s != pd) {
        if l(e, t) >= 4 && e.suit_hcp[t as usize] >= 5 {
            return Ok(Some(double(&format!("X of their 2{}: four of it behind them", sc(t)))));
        }
        return Ok(None);
    }
    let redoubled = last.as_ref().is_some_and(|(s, b)| b.is_redouble && *s != me && *s != pd);
    if pnb.len() == 1 && pnb[0].is_double && last.as_ref().is_some_and(|(s, _)| *s == pd || redoubled) {
        for mm in [SPADES, HEARTS] {
            if mm != t && l(e, mm) >= 4 {
                let cand = bidn(_cheapest_level_over_auction(state, mm)?, mm, format!("{}: four-card major for partner's takeout X", sc(mm)));
                if legal(state, &cand)? && cand.level <= 3 {
                    return Ok(Some(cand));
                }
            }
        }
        if SW.NT_OPENER_X_MINOR && !SW.NT_RESP_NEGX && _strong_club(system) {
            if (t == DIAMONDS || t == HEARTS) && _has_stopper(e, t) {
                let cand = bidn(2, NOTRUMP, format!("2NT: no major, {} stopped (partner's takeout X of 1NT-(2{}))", sc(t), sc(t)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
            let order = if l(e, DIAMONDS) > l(e, CLUBS) { [DIAMONDS, CLUBS] } else { [CLUBS, DIAMONDS] };
            for m in order {
                if m != t {
                    let cand = bidn(_cheapest_level_over_auction(state, m)?, m, format!("{}: no major for partner's takeout X of 1NT", sc(m)));
                    if legal(state, &cand)? && cand.level <= 3 {
                        return Ok(Some(cand));
                    }
                }
            }
        }
        if SW.NT_RESP_NEGX {
            if l(e, t) >= 4 && e.suit_hcp[t as usize] >= 4 {
                return Ok(None);
            }
            if _has_stopper(e, t) {
                let lvl = if e.hcp >= 16 { 3 } else { 2 };
                let cand = bidn(lvl, NOTRUMP, format!("{}NT: no major, {} stopped (partner's negative X)", lvl, sc(t)));
                if legal(state, &cand)? {
                    return Ok(Some(cand));
                }
            }
            let order = if l(e, DIAMONDS) > l(e, CLUBS) { [DIAMONDS, CLUBS] } else { [CLUBS, DIAMONDS] };
            for m in order {
                if m != t {
                    let cand = bidn(_cheapest_level_over_auction(state, m)?, m, format!("{}: no major for partner's negative X", sc(m)));
                    if legal(state, &cand)? && cand.level <= 3 {
                        return Ok(Some(cand));
                    }
                }
            }
        }
    }
    Ok(None)
}

pub fn _negx_responder_cont(state: &AuctionState, e: &HandEval) -> R {
    let pd = seat_partner(state.seat);
    if !SW.NT_RESP_NEGX || state.opener_seat != Some(pd) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 1 || op.suit != Some(NOTRUMP) {
        return Ok(None);
    }
    if state.my_bids.len() != 1 || !state.my_bids[0].is_double || state.partner_bids.len() != 2 {
        return Ok(None);
    }
    if _partnership_has_reached_game(state) || e.hcp < 10 {
        return Ok(None);
    }
    let ans = &state.partner_bids[1];
    let theirs: Vec<&Bid> = state
        .bids
        .iter()
        .filter(|(s, b)| *s != state.seat && *s != pd && !b.is_pass && b.suit.is_some())
        .map(|(_, b)| b)
        .collect();
    if theirs.is_empty() {
        return Ok(None);
    }
    let t = theirs[0].suit.unwrap();
    let cand;
    if (ans.suit == Some(HEARTS) || ans.suit == Some(SPADES)) && l(e, ans.suit.unwrap()) >= 4 {
        let a = ans.suit.unwrap();
        cand = bidn(4, a, format!("4{}: game on the major fit", sc(a)));
    } else if _has_stopper(e, t) || ans.suit == Some(NOTRUMP) {
        cand = bidn(3, NOTRUMP, "3NT: game values after the negative X".into());
    } else {
        return Ok(None);
    }
    if_legal(state, cand)
}

pub fn _bergen_cont(state: &AuctionState, e: &HandEval) -> R {
    if !SW.BERGEN_OPENER || state.opener_seat != Some(seat_partner(state.seat)) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 1 || !(op.suit == Some(HEARTS) || op.suit == Some(SPADES))
        || state.my_bids.len() != 1 || state.partner_bids.len() != 2 || state.opp_overcalled
    {
        return Ok(None);
    }
    let (mb, pl) = (&state.my_bids[0], &state.partner_bids[1]);
    if !(mb.level == 3 && (mb.suit == Some(CLUBS) || mb.suit == Some(DIAMONDS))) {
        return Ok(None);
    }
    let mm = op.suit.unwrap();
    if pl.suit.is_none() || pl.suit == Some(mm) || pl.is_double {
        return Ok(None);
    }
    if pl.suit == Some(NOTRUMP) && pl.level >= 3 {
        return Ok(None);
    }
    let lvl = if pl.level >= 4 || e.hcp >= (if mb.suit == Some(CLUBS) { 10 } else { 12 }) { 4 } else { 3 };
    let cand = bidn(lvl, mm, format!("{}{}: answer to partner's {}{} after my Bergen raise", lvl, sc(mm), pl.level, osc(pl.suit)?));
    if legal(state, &cand)? {
        Ok(Some(cand))
    } else {
        Ok(Some(bidn(4, mm, "4M after Bergen".into())))
    }
}

pub fn _nt2_minors_cont(state: &AuctionState, e: &HandEval) -> R {
    if !SW.NT2_MINORS || state.opener_seat != Some(seat_partner(state.seat)) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 2 || op.suit != Some(NOTRUMP) || state.my_bids.len() != 1 || state.partner_bids.len() != 2 {
        return Ok(None);
    }
    if !(state.my_bids[0].level == 3 && state.my_bids[0].suit == Some(SPADES)) {
        return Ok(None);
    }
    let pl = &state.partner_bids[1];
    if pl.level != 4 || pl.suit.is_none() || pl.suit == Some(NOTRUMP) {
        return Ok(None);
    }
    let ps = pl.suit.unwrap();
    let m = if ps == CLUBS || ps == DIAMONDS { ps } else if l(e, CLUBS) >= l(e, DIAMONDS) { CLUBS } else { DIAMONDS };
    let cand = if ps == m && e.hcp >= 10 {
        bida(4, NOTRUMP, format!("RKC for {} after 2NT-3S-4{}", sc(m), sc(m)))
    } else {
        bidn(5, m, format!("5{}: game in the minor after 2NT-3S", sc(m)))
    };
    if_legal(state, cand)
}

pub fn _opener_xfer_3nt(state: &AuctionState, e: &HandEval) -> R {
    if !SW.NT2_XFER_CONT || state.opener_seat != Some(state.seat) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if op.level != 2 || op.suit != Some(NOTRUMP) || state.my_bids.len() != 2 || state.partner_bids.len() != 2 {
        return Ok(None);
    }
    let (x, acc) = (&state.partner_bids[0], &state.my_bids[1]);
    let want = if x.suit == Some(DIAMONDS) { Some(HEARTS) } else if x.suit == Some(HEARTS) { Some(SPADES) } else { None };
    if !(x.level == 3 && want.is_some() && acc.level == 3 && acc.suit == want
        && state.partner_bids[1].level == 3 && state.partner_bids[1].suit == Some(NOTRUMP))
    {
        return Ok(None);
    }
    if opps_acted(state) {
        return Ok(None);
    }
    let mm = acc.suit.unwrap();
    if l(e, mm) < 3 {
        return Ok(None);
    }
    if crate::fixes::bid_24r2() && super::nb_l0::_flat_prefers_3nt(e, mm) {
        return Ok(Some(passb(&format!(
            "Pass 3NT: three {} make an eight-card fit, but my hand is 4-3-3-3 with every other suit stopped, so it has no ruffing value",
            sc(mm)
        ))));
    }
    let cand = bidn(4, mm, format!("4{}: three-card fit for partner's five", sc(mm)));
    if_legal(state, cand)
}

pub fn _opener_3nt_to_major(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.OPENER_3NT_TO_MAJOR || state.opener_seat != Some(state.seat) {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    let Some(pl) = state.partner_bids.last() else { return Ok(None) };
    if !(pl.level == 3 && pl.suit == Some(NOTRUMP)) || op.suit.is_none() || op.suit == Some(NOTRUMP) {
        return Ok(None);
    }
    if op.level == 1 && op.suit == Some(CLUBS) && _strong_club(system) {
        return Ok(None);
    }
    if op.level == 2 {
        if op.suit == Some(CLUBS) || _strong_club(system) || state.partner_bids.is_empty()
            || !(state.partner_bids[0].level == 2 && state.partner_bids[0].suit == Some(NOTRUMP))
        {
            return Ok(None);
        }
    } else if op.level != 1 {
        return Ok(None);
    }
    if state.bids.iter().any(|(s, b)| *s != state.seat && *s != seat_partner(state.seat) && !b.is_pass) {
        return Ok(None);
    }
    if minl(e) > 1 {
        return Ok(None);
    }
    let is_maj = |s: Option<Suit>| s == Some(HEARTS) || s == Some(SPADES);
    let own: Vec<Suit> = state.my_bids.iter().filter(|b| is_maj(b.suit) && l(e, b.suit.unwrap()) >= 6).map(|b| b.suit.unwrap()).collect();
    let np = state.partner_bids.len();
    let pm: Vec<Suit> = state.partner_bids[..np - 1]
        .iter()
        .filter(|b| is_maj(b.suit) && !b.alert && l(e, b.suit.unwrap()) >= 3)
        .map(|b| b.suit.unwrap())
        .collect();
    let mut jumped = false;
    let mut last: Option<(i64, Suit)> = None;
    let mut seen: Vec<Suit> = Vec::new();
    for (s, b) in &state.bids {
        if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() {
            continue;
        }
        let bs = b.suit.unwrap();
        if *s == state.seat && bs != NOTRUMP && !seen.contains(&bs) {
            if let Some(lst) = last {
                let cheapest = if rk(bs) > rk(lst.1) { lst.0 } else { lst.0 + 1 };
                jumped = jumped || (b.level - cheapest >= 2 && !state.suit_bid_by_partner.contains(&bs));
            }
        }
        if *s == state.seat {
            seen.push(bs);
        }
        last = Some((b.level, bs));
    }
    let mm = if let Some(&o) = own.first() {
        o
    } else if !pm.is_empty() && !jumped {
        *pm.last().unwrap()
    } else {
        return Ok(None);
    };
    let cand = bidn(4, mm, format!("4{} over partner's 3NT: {} {} and a short suit", sc(mm), l(e, mm), sc(mm)));
    if_legal(state, cand)
}

pub fn _bid_minor_naturally(state: &AuctionState, m: Suit) -> bool {
    for (k, (s, b)) in state.bids.iter().enumerate() {
        if *s != state.seat || b.suit != Some(m) {
            continue;
        }
        if b.level == 1 && m == CLUBS && state.bids[..k].iter().all(|(_, c)| c.is_pass) {
            continue;
        }
        if b.level == 1 && m == DIAMONDS
            && state.opening_bid.as_ref().is_some_and(|o| _is_call(o, 1, CLUBS))
            && state.opener_seat == Some(seat_partner(state.seat))
        {
            continue;
        }
        return true;
    }
    false
}

pub fn _minors_4nt_advance(state: &AuctionState, e: &HandEval) -> R {
    if !SW.MINORS_4NT || state.partner_bids.is_empty() {
        return Ok(None);
    }
    let pl = state.partner_bids.last().unwrap();
    if !(pl.level == 4 && pl.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    let ours = (state.seat, seat_partner(state.seat));
    if state.bids.iter().filter(|(s, b)| (*s == ours.0 || *s == ours.1) && !b.is_pass).count() != 1 {
        return Ok(None);
    }
    let opp: Vec<&Bid> = state.bids.iter().filter(|(s, b)| *s != ours.0 && *s != ours.1 && !b.is_pass).map(|(_, b)| b).collect();
    let Some(ol) = opp.last() else { return Ok(None) };
    let lv_ok = if SW.MINORS_4NT_LOW { ol.level == 2 || ol.level == 3 || ol.level == 4 } else { ol.level == 4 };
    if ol.is_double || !lv_ok || !(ol.suit == Some(HEARTS) || ol.suit == Some(SPADES)) {
        return Ok(None);
    }
    let m = if l(e, DIAMONDS) > l(e, CLUBS) { DIAMONDS } else { CLUBS };
    let their = if crate::fixes::on("MINORS_4NT_TEXT") { ol.level } else { 4 };
    let cand = bidn(5, m, format!("5{}: partner's 4NT over their {}{} is for the minors", sc(m), their, osc(ol.suit)?));
    if_legal(state, cand)
}

pub fn _strong_2c_long_minor(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.STRONG_2C_LONG_MINOR || system.strong_open_call == "1C" {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if state.opener_seat != Some(state.seat) || op.level != 2 || op.suit != Some(CLUBS) || state.my_bids.len() < 2 {
        return Ok(None);
    }
    if opps_acted(state) {
        return Ok(None);
    }
    let m = state.my_bids[1].suit;
    let m_ok = m == Some(CLUBS) || m == Some(DIAMONDS);
    if state.my_bids[1].level != 3 || !m_ok || l(e, m.unwrap()) < 7 {
        return Ok(None);
    }
    let m = m.unwrap();
    let Some(pl) = state.partner_bids.last() else { return Ok(None) };
    let cand;
    let mylast = state.my_bids.last().unwrap();
    if pl.level == 3 && pl.suit == Some(NOTRUMP) && state.my_bids.len() == 2 {
        cand = bidn(4, m, format!("4{}: {}-card suit over partner's 3NT (slam try)", sc(m), l(e, m)));
    } else if pl.level == 5 && pl.suit == Some(m) && mylast.level == 4 && mylast.suit == Some(m) {
        cand = bidn(6, m, format!("6{}: partner raised my {}-card suit", sc(m), l(e, m)));
    } else {
        return Ok(None);
    }
    if_legal(state, cand)
}

pub fn _strong_2c_slam_ask(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.STRONG_2C_ASK || system.strong_open_call == "1C" {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if state.opener_seat != Some(state.seat) || op.level != 2 || op.suit != Some(CLUBS) {
        return Ok(None);
    }
    let contested = opps_acted(state);
    let pl = state.partner_bids.last();
    if contested {
        let ok = SW.STRONG_2C_ASK_CONTESTED
            && pl.is_some_and(|p| {
                p.level == 4 && p.suit.is_some() && p.suit != Some(NOTRUMP) && l(e, p.suit.unwrap()) >= 4
            });
        if !ok {
            return Ok(None);
        }
    } else if state.my_bids.len() < 2 {
        return Ok(None);
    }
    if state.my_bids.iter().chain(state.partner_bids.iter()).any(|b| b.level == 4 && b.suit == Some(NOTRUMP)) {
        return Ok(None);
    }
    let Some(pl) = pl else { return Ok(None) };
    if pl.suit.is_none() || pl.suit == Some(NOTRUMP) || pl.level != 4 {
        return Ok(None);
    }
    let pls = pl.suit.unwrap();
    let pcalls: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if SW.STRONG_2C_ASK_WEAK_RAISE && e.hcp < 25 && (pls == HEARTS || pls == SPADES)
        && state.suit_bid_by_me.contains(&pls)
        && !pcalls.is_empty() && pcalls[0].level == 2 && pcalls[0].suit == Some(DIAMONDS)
    {
        let mid: &[&Bid] = if pcalls.len() >= 2 { &pcalls[1..pcalls.len() - 1] } else { &[] };
        if mid.iter().all(|b| {
            (b.level == 3 && b.suit == Some(CLUBS))
                || (SW.KOKISH_21 && b.level == 2 && b.suit == Some(SPADES) && system.name == "TwoOverOne")
        }) {
            return Ok(None);
        }
    }
    let cand = bida(4, NOTRUMP, format!("4NT: strong 2C opener in the slam zone ({} HCP)", e.hcp));
    if_legal(state, cand)
}

pub fn _p1c1d_stayman_3s(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.P1C1D_STAYMAN_3S || !_strong_club(system) || !_uncontested(state) {
        return Ok(None);
    }
    let calls = nonpass(state);
    let (me, p) = (state.seat, seat_partner(state.seat));
    if !(calls.len() == 6 || calls.len() == 7) || calls.iter().any(|(s, _)| *s != me && *s != p) {
        return Ok(None);
    }
    let want: [(i64, Suit); 7] = [(1, CLUBS), (1, DIAMONDS), (1, NOTRUMP), (2, CLUBS), (2, HEARTS), (2, NOTRUMP), (3, SPADES)];
    if calls.iter().zip(want.iter()).any(|((_, b), (lvl, su))| !_is_call(b, *lvl, *su)) {
        return Ok(None);
    }
    let opener = calls[0].0;
    if calls.len() == 6 && opener == me && l(e, SPADES) == 4 && e.hcp <= 17 {
        return Ok(Some(bidn(3, SPADES, "3S: four spades too, opposite partner's Stayman 2NT".into())));
    }
    if calls.len() == 7 && opener == p && l(e, SPADES) >= 4 {
        return Ok(Some(bidn(4, SPADES, "4S: partner's 3S shows four spades, the 4-4 fit".into())));
    }
    Ok(None)
}

pub fn _p2c_ask_cont(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    if !(SW.P2C_2NT_3D || SW.P2C_2S_2NT_3D) || !_strong_club(system) {
        return Ok(None);
    }
    let (me, p) = (state.seat, seat_partner(state.seat));
    let mut calls = nonpass(state);
    if let Some(&(s, b)) = calls.last() {
        if s != me && s != p && b.is_double {
            calls.pop();
        }
    }
    if calls.len() < 4 || calls.iter().any(|(s, _)| *s != me && *s != p) {
        return Ok(None);
    }
    if calls.iter().any(|(_, b)| is_dr(b)) {
        return Ok(None);
    }
    let toks: Vec<&Bid> = calls.iter().map(|(_, b)| *b).collect();
    if !(_is_call(toks[0], 2, CLUBS) && _is_call(toks[1], 2, DIAMONDS)) {
        return Ok(None);
    }
    if calls[0].0 == me && SW.P2C_2NT_3D && _is_call(toks[2], 2, NOTRUMP) && _is_call(toks[3], 3, DIAMONDS) {
        if toks.len() == 4 && l(e, SPADES) <= 1 {
            return Ok(Some(bida(3, HEARTS, "3H: answer to partner's 3D ask, short spades".into())));
        }
        return Ok(None);
    }
    if calls[0].0 == p && SW.P2C_2NT_3D && toks.len() == 5 && _is_call(toks[2], 2, NOTRUMP)
        && _is_call(toks[3], 3, DIAMONDS) && calls[3].0 == me && _is_call(toks[4], 3, HEARTS)
    {
        if _has_stopper(e, SPADES) {
            return Ok(Some(bidn(3, NOTRUMP, "3NT: spades stopped opposite partner's short spades".into())));
        }
        return Ok(Some(bidn(4, CLUBS, "4C: partner's short spades, mine unstopped".into())));
    }
    if calls[0].0 == me && SW.P2C_2S_2NT_3D && toks.len() == 6 && _is_call(toks[2], 2, SPADES)
        && _is_call(toks[3], 2, NOTRUMP) && _is_call(toks[4], 3, DIAMONDS)
        && _is_call(toks[5], 3, SPADES) && l(e, SPADES) >= 3
    {
        return Ok(Some(bidn(4, SPADES, "4S: three spades opposite partner's five".into())));
    }
    if calls[0].0 == p && SW.P2C_2S_2NT_3D && toks.len() == 5 && _is_call(toks[2], 2, SPADES)
        && _is_call(toks[3], 2, NOTRUMP) && _is_call(toks[4], 3, DIAMONDS)
    {
        if l(e, SPADES) >= 5 {
            return Ok(Some(bidn(3, SPADES, "3S: five spades opposite partner's maximum, no major".into())));
        }
        if _has_stopper(e, SPADES) && _has_stopper(e, HEARTS) {
            return Ok(Some(bidn(3, NOTRUMP, "3NT: both majors stopped opposite partner's maximum".into())));
        }
        return Ok(Some(bidn(4, CLUBS, "4C: partner's maximum with clubs, a major unstopped".into())));
    }
    Ok(None)
}

pub fn _strong_2c_nt_signoff(state: &AuctionState, _e: &HandEval, system: &BiddingSystem) -> R {
    if !SW.STRONG_2C_NT_SIGNOFF || system.strong_open_call == "1C" {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if state.opener_seat != Some(state.seat) || !_is_call(op, 2, CLUBS) || opps_acted(state) {
        return Ok(None);
    }
    let mut mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    let mut his: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if his.is_empty() || !_is_call(his[0], 2, DIAMONDS) {
        return Ok(None);
    }
    if mine.len() == 4 && _is_call(mine[1], 2, HEARTS) && his.len() == 4 && _is_call(his[1], 2, SPADES) {
        mine.remove(1);
        his.remove(1);
    }
    if mine.len() != 3 || his.len() != 3 || !_is_call(mine[1], 2, NOTRUMP) {
        return Ok(None);
    }
    let (ask, ans, pl) = (his[1], mine[2], his[2]);
    if ask.level != 3 || ans.level != 3 || pl.level != 4 || !(pl.suit == Some(HEARTS) || pl.suit == Some(SPADES)) {
        return Ok(None);
    }
    let mm = if ask.suit == Some(DIAMONDS) {
        HEARTS
    } else if ask.suit == Some(HEARTS) {
        SPADES
    } else if ask.suit == Some(CLUBS) && (ans.suit == Some(HEARTS) || ans.suit == Some(SPADES)) {
        ans.suit.unwrap()
    } else {
        return Ok(None);
    };
    if pl.suit != Some(mm) {
        return Ok(None);
    }
    Ok(Some(passb(&format!("Pass: partner's 4{} after my 2NT rebid is a sign-off", sc(mm)))))
}

pub fn _answer_opener_double(state: &AuctionState, e: &HandEval) -> R {
    if !SW.ANSWER_OPENER_DBL {
        return Ok(None);
    }
    let (me, partner) = (state.seat, seat_partner(state.seat));
    let calls = nonpass(state);
    let k = calls.len();
    if k < 4 || calls[0].0 != partner || calls[k - 1].0 != partner || !calls[k - 1].1.is_double {
        return Ok(None);
    }
    let op = calls[0].1;
    if op.suit.is_none() || op.suit == Some(NOTRUMP) || op.level != 1 {
        return Ok(None);
    }
    let ops = op.suit.unwrap();
    let mine: Vec<(usize, &Bid)> = calls.iter().enumerate().filter(|(_, (s, _))| *s == me).map(|(i, (_, b))| (i, *b)).collect();
    if mine.len() != 1 || calls.iter().filter(|(s, _)| *s == partner).count() != 2 {
        return Ok(None);
    }
    let (i_m, mb) = mine[0];
    if mb.is_double || mb.is_redouble || mb.suit.is_none() || mb.suit == Some(NOTRUMP) || mb.suit == Some(ops) {
        return Ok(None);
    }
    let mbs = mb.suit.unwrap();
    if mb.level == 2 && i_m == 1 {
        return Ok(None);
    }
    let (ts, tb) = calls[k - 2];
    if ts == me || ts == partner || tb.is_double || tb.is_redouble || tb.suit.is_none() || tb.suit == Some(NOTRUMP)
        || tb.level > 3 || tb.suit == Some(ops) || tb.suit == Some(mbs)
    {
        return Ok(None);
    }
    let tbs = tb.suit.unwrap();
    if l(e, tbs) > 3 {
        return Ok(None);
    }
    let mut order: Vec<(Suit, String)> = Vec::new();
    if l(e, ops) >= 4 {
        order.push((ops, format!("{}-card support for partner", l(e, ops))));
    }
    order.push((mbs, "rebid my suit".to_string()));
    if l(e, ops) == 3 {
        order.push((ops, "3-card preference".to_string()));
    }
    for (suit, why) in order {
        for lvl in 1..=3 {
            let cand = bidn(lvl, suit, format!("Partner's double of their {}{} is takeout: {}", tb.level, sc(tbs), why));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    Ok(None)
}

pub fn _legalize(b: Option<&Bid>, state: &AuctionState) -> R {
    let Some(b) = b else { return Ok(None) };
    if b.is_pass || b.suit.is_none() {
        return Ok(None);
    }
    if b.is_double || b.is_redouble {
        return Ok(None);
    }
    if SW.LEGALIZE_STRICT && b.alert {
        return Ok(None);
    }
    let ex = b.explanation.as_str();
    if SW.LEGALIZE_2ND && ex.starts_with("Second suit") {
        return Ok(None);
    }
    if SW.LEGALIZE_MORE
        && ((ex.starts_with("Natural ") && ex.contains(" overcall"))
            || ["Decline UCB", "Landy pass-or-correct", "Landy preference", "Weak jump overcall", "Truscott"]
                .iter()
                .any(|p| ex.starts_with(p)))
    {
        return Ok(None);
    }
    let bs = b.suit.unwrap();
    let last = state.bids.iter().rev().find(|(_, x)| !x.is_pass && !x.is_double && !x.is_redouble);
    let Some((last_seat, last_suit)) = last else {
        return Ok(if legal(state, b)? { Some(b.clone()) } else { None });
    };
    if SW.LEGALIZE_3RD && ex.starts_with("Rebid ") && ex.contains("card suit")
        && state.my_bids.iter().filter(|x| x.suit == b.suit).count() >= 2
        && !ex.contains("7-card") && !ex.contains("8-card")
        && (last_suit.is_double || last_suit.level >= 3
            || state.bids[state.bids.len().saturating_sub(3)..].iter().any(|(_, x)| x.is_double))
    {
        return Ok(None);
    }
    if SW.LEGALIZE_GF_RAISE && ex.contains("(GF)") && bs != NOTRUMP && state.suit_bid_by_partner.contains(&bs) {
        let game = if bs == HEARTS || bs == SPADES { 4 } else { 5 };
        for lvl in b.level..=game {
            let cand = bidn(lvl, bs, format!("{} [legalized from {}{}]", b.explanation, b.level, sc(bs)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    if SW.LEGALIZE_2C_REBID && ex.starts_with("Natural rebid 2") && (bs == HEARTS || bs == SPADES)
        && state.my_bids.len() == 1 && state.opener_seat == Some(state.seat)
        && state.opening_bid.as_ref().is_some_and(|o| o.level == 2 && o.suit == Some(CLUBS))
        && state.partner_bids.len() == 1 && state.partner_bids[0].level == 2
        && state.partner_bids[0].suit == Some(DIAMONDS)
    {
        for lvl in b.level..5 {
            let cand = bidn(lvl, bs, format!("{} [legalized from {}{}]", b.explanation, b.level, sc(bs)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
    }
    if SW.LEGALIZE_SAME && *last_seat == state.seat && last_suit.suit == b.suit && last_suit.level >= b.level {
        return Ok(None);
    }
    if bs == NOTRUMP {
        if b.level != 1 {
            return Ok(None);
        }
        if SW.LEGALIZE_STRICT && state.my_bids.iter().any(|x| x.level == 1 && x.suit == Some(NOTRUMP)) {
            return Ok(None);
        }
        let new_level = if last_suit.suit != Some(NOTRUMP) { last_suit.level } else { last_suit.level + 1 };
        if new_level != 2 {
            return Ok(None);
        }
        if SW.LEGALIZE_1NT_OVC && ex.starts_with("1NT overcall") {
            return Ok(None);
        }
        if SW.LEGALIZE_NT_ADV_ONLY && !ex.starts_with("Advance takeout") {
            return Ok(None);
        }
        let upgraded = bidn(2, NOTRUMP, format!("{} [legalized 1NT\u{2192}2NT]", b.explanation));
        return if_legal(state, upgraded);
    }
    let lr = rko(last_suit.suit)?;
    if b.level == last_suit.level && rk(bs) > lr {
        return Ok(Some(b.clone()));
    }
    let new_level = last_suit.level + if rk(bs) > lr { 0 } else { 1 };
    if new_level > 7 {
        return Ok(None);
    }
    if new_level - b.level > 1 {
        return Ok(None);
    }
    if new_level >= 5 {
        return Ok(None);
    }
    let is_major = bs == HEARTS || bs == SPADES;
    let is_minor = bs == CLUBS || bs == DIAMONDS;
    let is_game_now = (bs == NOTRUMP && new_level >= 4) || (is_major && new_level >= 5) || (is_minor && new_level >= 6);
    let was_game_already = (bs == NOTRUMP && b.level >= 3) || (is_major && b.level >= 4) || (is_minor && b.level >= 5);
    if is_game_now && was_game_already {
        return Ok(None);
    }
    let upgraded = bidn(new_level, bs, format!("{} [legalized from {}{}]", b.explanation, b.level, sc(bs)));
    if_legal(state, upgraded)
}

pub fn _switch_1c_out(b: &Bid, mode: Option<&str>, hcp: i64) -> Bid {
    if mode == Some("answer") {
        return _swap_1c_answer(b);
    }
    if mode == Some("rebid") && _is_call(b, 2, NOTRUMP) {
        let mut o = b.clone();
        o.level = 1;
        o.explanation = format!("{} [1C-1H-1NT: 16-21]", b.explanation);
        return o;
    }
    if mode == Some("rebid") && SW.REBID_1C1H {
        if _is_call(b, 2, SPADES) {
            let mut o = b.clone();
            o.level = 1;
            o.explanation = format!("{} [1C-1H-1S: 5+ spades]", b.explanation);
            return o;
        }
        if _is_call(b, 3, NOTRUMP) || _is_call(b, 4, NOTRUMP) {
            let mut o = b.clone();
            o.level = if hcp <= 21 { 1 } else { 2 };
            o.alert = false;
            o.explanation = format!(
                "{}{}",
                b.explanation,
                if hcp <= 21 { " [1C-1H-1NT: 16-21]" } else { " [1C-1H-2NT: 22+]" }
            );
            return o;
        }
    }
    b.clone()
}

pub fn _double_their_save(state: &AuctionState, system: &BiddingSystem) -> R {
    let ours = (state.seat, seat_partner(state.seat));
    let in_ours = |s: Seat| s == ours.0 || s == ours.1;
    let mut game_ours: Option<bool> = None;
    for (s, b) in &state.bids {
        if b.is_pass || b.is_double || b.is_redouble || b.suit.is_none() {
            continue;
        }
        let bs = b.suit.unwrap();
        let isgame = ((bs == HEARTS || bs == SPADES) && b.level >= 4)
            || ((bs == CLUBS || bs == DIAMONDS) && b.level >= 5)
            || (bs == NOTRUMP && b.level >= 3);
        if game_ours.is_none() && isgame {
            game_ours = Some(in_ours(*s));
        }
    }
    if game_ours != Some(true) {
        return Ok(None);
    }
    if SW.DBL_SAVE_OURS && !state.opener_seat.is_some_and(in_ours) {
        return Ok(None);
    }
    let op = &state.opening_bid;
    if let Some(o) = op {
        if state.opener_seat.is_some_and(in_ours) && o.suit.is_some() && o.suit != Some(NOTRUMP)
            && (o.level == 3 || o.level == 4 || (o.level == 2 && o.suit != Some(CLUBS)))
            && !_strong_two(Some(o), Some(system))
        {
            return Ok(None);
        }
    }
    let seq = nonpass(state);
    if SW.DBL_SAVE_PRE && seq.len() >= 3 && seq[0].0 == state.seat && seq[0].1.level == 1
        && (seq[0].1.suit == Some(HEARTS) || seq[0].1.suit == Some(SPADES))
        && !in_ours(seq[1].0) && !seq[1].1.is_double
        && seq[2].0 == seat_partner(state.seat) && _is_call(seq[2].1, 4, seq[0].1.suit.unwrap())
    {
        return Ok(None);
    }
    let Some((ls, b)) = &state.last_non_pass else { return Ok(None) };
    if in_ours(*ls) {
        return Ok(None);
    }
    if b.is_double || b.is_redouble || b.suit.is_none() || b.level != 5 {
        return Ok(None);
    }
    if state.bids.iter().any(|(s, c)| !in_ours(*s) && !c.is_pass && c.suit == Some(NOTRUMP) && c.level == 4) {
        return Ok(None);
    }
    let n = state
        .bids
        .iter()
        .filter(|(s, c)| !in_ours(*s) && !c.is_pass && !c.is_double && !c.is_redouble && c.suit.is_some() && c.level >= 5)
        .count();
    if n > 1 {
        return Ok(None);
    }
    Ok(Some(double(&format!(
        "Double their {}{} over our game (a save: 31 of 41 went down in the 2/1 match)",
        b.level,
        osc(b.suit)?
    ))))
}

fn fmt_g(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{}", x)
    }
}

pub fn _save_over_preempt_raise(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let Some(op) = &state.opening_bid else { return Ok(None) };
    if state.opener_seat != Some(seat_partner(state.seat)) || op.suit.is_none() || op.suit == Some(NOTRUMP)
        || !(op.level == 3 || (op.level == 2 && op.suit != Some(CLUBS)))
        || _strong_two(Some(op), Some(system))
    {
        return Ok(None);
    }
    let mm = op.suit.unwrap();
    let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
    let pnat: Vec<&Bid> = state.partner_bids.iter().filter(|b| !b.is_pass).collect();
    if pnat.len() != 1 || mine.len() != 1 || mine[0].is_double || mine[0].suit != Some(mm)
        || mine[0].level < (if mm == HEARTS || mm == SPADES { 4 } else { 5 })
    {
        return Ok(None);
    }
    let Some((ls, b)) = &state.last_non_pass else { return Ok(None) };
    if *ls == state.seat || *ls == seat_partner(state.seat) {
        return Ok(None);
    }
    if b.is_double || b.is_redouble || b.suit.is_none() || b.suit == Some(mm) || !(b.level == 5 || b.level == 6) {
        return Ok(None);
    }
    let bs = b.suit.unwrap();
    if bs == NOTRUMP {
        return Ok(None);
    }
    if SW.SAVE_NO_SLAM && b.level >= 6 {
        return Ok(None);
    }
    let lvl = if rk(mm) > rk(bs) { b.level } else { b.level + 1 };
    if lvl > 6 {
        return Ok(None);
    }
    let tr = l(e, mm);
    let mut qt = 0.0f64;
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if su == mm {
            continue;
        }
        let (hp, n) = (e.suit_hcp[su as usize], l(e, su));
        if hp >= 7 && n >= 2 {
            qt += 2.0;
        } else if hp >= 6 && n >= 2 && e.has_ace[su as usize] {
            qt += 1.5;
        } else if e.has_ace[su as usize] {
            qt += 1.0;
        } else if hp >= 5 && n >= 2 {
            qt += 1.0;
        } else if e.has_king[su as usize] && n >= 2 {
            qt += 0.5;
        }
    }
    if (tr >= 4 && qt <= 2.5) || (tr == 3 && qt <= 1.5 && l(e, bs) <= 1) {
        return Ok(Some(bidn(
            lvl,
            mm,
            format!("Save over their {}{}: {} trumps, {} defensive tricks", b.level, sc(bs), tr, fmt_g(qt)),
        )));
    }
    Ok(None)
}

pub fn _doubled_rescue(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let calls = &state.bids;
    if calls.len() < 3 {
        return Ok(None);
    }
    let (me, pa) = (state.seat, seat_partner(state.seat));
    let n = calls.len();
    let ((s3, b3), (s2, b2), (s1, b1)) = (&calls[n - 3], &calls[n - 2], &calls[n - 1]);
    let (s3, s2, s1) = (*s3, *s2, *s1);
    let ours: Vec<&Bid> = calls.iter().filter(|(s, _)| *s == me || *s == pa).map(|(_, b)| b).collect();
    let ob = &state.opening_bid;
    if s3 == me && b3.level == 2 && b3.suit == Some(NOTRUMP) && b2.is_double && s1 == pa && b1.is_pass
        && state.opener_seat == Some(pa)
        && ob.as_ref().is_some_and(|o| o.level == 1 && (o.suit == Some(CLUBS) || o.suit == Some(DIAMONDS)))
        && system.has("resp.minor.truscott_2nt")
        && {
            let mine: Vec<&Bid> = state.my_bids.iter().filter(|b| !b.is_pass).collect();
            mine.len() == 1 && *mine[0] == *b3
        }
    {
        let i = calls.iter().position(|(s, b)| *s == pa && !b.is_pass).ok_or("StopIteration")?;
        if i + 2 < calls.len() && calls[i + 1].1.is_double && calls[i + 2].0 == me {
            let os = ob.as_ref().unwrap().suit.unwrap();
            return Ok(Some(bidn(3, os, format!("Truscott 2NT doubled: play 3{}", sc(os)))));
        }
    }
    if s2 == pa && b2.is_double && s1 != pa && b1.is_redouble && ours.iter().all(|b| b.is_pass || b.is_double) {
        let top = calls.iter().rev().map(|(_, b)| b).find(|b| !(b.is_pass || b.is_double || b.is_redouble));
        let Some(top) = top else { return Ok(None) };
        if top.suit.is_none() || top.suit == Some(NOTRUMP) || top.level > 3 {
            return Ok(None);
        }
        let ts = top.suit.unwrap();
        if l(e, ts) >= 4 && e.suit_hcp[ts as usize] >= 3 {
            return Ok(None);
        }
        let theirs: Vec<Suit> = calls
            .iter()
            .filter(|(s, b)| *s != me && *s != pa && !(b.is_pass || b.is_double || b.is_redouble))
            .filter_map(|(_, b)| b.suit)
            .collect();
        let order = [SPADES, HEARTS, DIAMONDS, CLUBS];
        let cand: Vec<(usize, Suit)> = order.iter().cloned().enumerate().filter(|(_, x)| !theirs.contains(x)).collect();
        if cand.is_empty() {
            return Ok(None);
        }
        let key = |(i, x): (usize, Suit)| (l(e, x), x == SPADES || x == HEARTS, -(i as i64));
        let mut best = cand[0];
        for &c in &cand[1..] {
            if key(c) > key(best) {
                best = c;
            }
        }
        let best = best.1;
        if l(e, best) < 3 {
            return Ok(None);
        }
        let lv = _cheapest_level_over_auction(state, best)?;
        if lv <= 3 {
            return Ok(Some(bidn(lv, best, format!("Partner's takeout double redoubled: run to {}", sc(best)))));
        }
    }
    Ok(None)
}

pub fn _answer_partner_reopening_double(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> R {
    let answered = if SW.TOX_PULL { state.my_bids.iter().any(|b| !b.is_pass) } else { !state.my_bids.is_empty() };
    if answered || state.last_non_pass.is_none() {
        return Ok(None);
    }
    let Some(op) = &state.opening_bid else { return Ok(None) };
    let Some(ops) = op.suit else { return Ok(None) };
    let nt_opening = ops == NOTRUMP;
    let (me, pd) = (state.seat, seat_partner(state.seat));
    let (who, last) = state.last_non_pass.as_ref().unwrap();
    if *who != pd || !last.is_double {
        return Ok(None);
    }
    let doubled = state.bids.iter().enumerate().rev().find(|(_, (_, b))| !(b.is_pass || b.is_double || b.is_redouble));
    let Some((di, (ds, db))) = doubled else { return Ok(None) };
    if *ds == me || *ds == pd {
        return Ok(None);
    }
    let (t_suit, t_level) = (db.suit, db.level);
    if t_suit.is_none() || t_suit == Some(NOTRUMP) || t_level >= 5 {
        return Ok(None);
    }
    let t_suit = t_suit.unwrap();
    let (tl, th) = (l(e, t_suit), e.suit_hcp[t_suit as usize]);
    if nt_opening {
        if tl > 1 || t_level != 2 || e.hcp > 9 {
            return Ok(None);
        }
        let mut ord = [SPADES, HEARTS, DIAMONDS, CLUBS];
        ord.sort_by_key(|&x| -l(e, x));
        for s in ord {
            if s == t_suit || l(e, s) < 5 {
                continue;
            }
            let lvl = if rk(s) > rk(t_suit) { 2 } else { 3 };
            let cand = bidn(lvl, s, format!("Run from partner's double of 2{}: {} trump, 5+ {}", sc(t_suit), tl, sc(s)));
            if legal(state, &cand)? {
                return Ok(Some(cand));
            }
        }
        return Ok(None);
    }
    if (tl >= 5 && (th >= 3 || tl >= 6 || e.hcp >= 6)) || (tl >= 4 && th >= 3) {
        return Ok(Some(passb(&format!("Pass partner's double for penalty: {} {} with honours", tl, sc(t_suit)))));
    }
    let opp_first = state.bids.iter().position(|(s, b)| *s != me && *s != pd && !b.is_pass);
    if SW.REOPEN_X_PASS4 && t_level == 3 && tl >= 4 && opp_first == Some(di) {
        return Ok(Some(passb(&format!(
            "Pass partner's double for penalty: four {} at the three level",
            sc(t_suit)
        ))));
    }
    if e.hcp >= 10 && _has_stopper(e, t_suit) && t_level <= 3 {
        let cand = bidn(3, NOTRUMP, format!("3NT over partner's double: {} HCP, {} stopped", e.hcp, sc(t_suit)));
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    let plens = _partner_suit_lengths(state, Some(system));
    let plen = |s: Suit| plens.iter().find(|(x, _)| *x == s).map(|(_, n)| *n);
    let cheapest = |s: Suit| if rk(s) > rk(t_suit) { t_level } else { t_level + 1 };
    let mut best: Option<Suit> = None;
    let mut best_key: Option<(bool, i64, bool, i64)> = None;
    for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if state.suit_bid_by_opps.contains(&s) {
            continue;
        }
        let n = l(e, s);
        let fit = n + plen(s).unwrap_or(0);
        let key = (fit >= 8, if plen(s).is_none() { n } else { n.max(fit - 4) }, s == SPADES || s == HEARTS, -cheapest(s));
        if best_key.is_none_or(|bk| key > bk) {
            best = Some(s);
            best_key = Some(key);
        }
    }
    let Some(best) = best else { return Ok(None) };
    let mut lvl = cheapest(best);
    let fit = l(e, best) + plen(best).unwrap_or(0);
    if (best == SPADES || best == HEARTS) && lvl == 3 && e.hcp >= 9 && fit >= 8 {
        lvl = 4;
    }
    if lvl > 4 && !(SW.TOX_PULL && lvl == 5 && t_level == 4 && tl <= 3 && th == 0 && l(e, best) >= 4) {
        return Ok(None);
    }
    let cand = bidn(lvl, best, format!("Answer partner's takeout double: {}-card {} ({} HCP)", l(e, best), sc(best), e.hcp));
    if_legal(state, cand)
}

pub fn _after_precision_1c_rebid_over_pass(state: &AuctionState, e: &HandEval) -> R {
    let pl = state.partner_bids.last().ok_or("IndexError: list index out of range")?;
    if pl.is_pass || pl.is_double || pl.is_redouble || pl.suit.is_none() || pl.suit == Some(NOTRUMP) {
        return Ok(None);
    }
    match &state.last_non_pass {
        None => return Ok(None),
        Some((s, _)) if *s != seat_partner(state.seat) => return Ok(None),
        _ => {}
    }
    let ps = pl.suit.unwrap();
    let n = l(e, ps);
    if (n >= 3 && e.hcp >= 5) || (n >= 4 && e.hcp >= 3) {
        let lvl = pl.level + if e.hcp >= 6 && n >= 4 && pl.level <= 2 { 2 } else { 1 };
        let cand = bidn(
            lvl,
            ps,
            format!("Raise partner's {} after the strong 1C ({} cards, {} HCP)", sc(ps), n, e.hcp),
        );
        if legal(state, &cand)? {
            return Ok(Some(cand));
        }
    }
    Ok(Some(passb("Strong 1C, partner's suit, nothing to add")))
}

pub fn _respond_to_precision_1c(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let hcp = e.hcp;
    if hcp <= 7 {
        return Ok(bida(1, DIAMONDS, "Precision: 0-7 HCP negative response to 1C".into()));
    }
    if hcp >= 17 && e.is_balanced {
        return Ok(bida(3, NOTRUMP, "Precision: 17+ HCP balanced, slam-going".into()));
    }
    if 14 <= hcp && hcp <= 16 && e.is_balanced {
        return Ok(bida(2, NOTRUMP, "Precision: 14-16 HCP balanced".into()));
    }
    if l(e, HEARTS) >= 5 {
        return Ok(bida(1, HEARTS, "Precision: 8+ HCP, 5+ hearts".into()));
    }
    if l(e, SPADES) >= 5 {
        return Ok(bida(1, SPADES, "Precision: 8+ HCP, 5+ spades".into()));
    }
    if SW.P1C_WEAK_MINOR_BAL && !state.rho_bids.iter().any(|b| !b.is_pass) {
        for m in [DIAMONDS, CLUBS] {
            if l(e, m) != 5 {
                continue;
            }
            let tops = e.has_ace[m as usize] as i32 + e.has_king[m as usize] as i32 + e.has_queen[m as usize] as i32;
            if e.distribution == [5, 3, 3, 2] && tops < 2 {
                return Ok(bida(1, NOTRUMP, format!("Precision: 8-13 HCP balanced, weak five-card {}", sc(m))));
            }
        }
    }
    if l(e, DIAMONDS) >= 5 {
        return Ok(bida(2, DIAMONDS, "Precision: 8+ HCP, 5+ diamonds".into()));
    }
    if l(e, CLUBS) >= 5 {
        return Ok(bida(2, CLUBS, "Precision: 8+ HCP, 5+ clubs".into()));
    }
    Ok(bida(1, NOTRUMP, "Precision: 8-13 HCP balanced, no 5-card suit".into()))
}

pub fn _respond_to_precision_1d(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let hcp = e.hcp;
    if SW.P1D_LIGHT && hcp <= 5 && state.rho_bids.is_empty() {
        let (sp, he, di) = (l(e, SPADES), l(e, HEARTS), l(e, DIAMONDS));
        if sp.max(he) >= 5 && ((hcp >= 4 && di <= 2) || (hcp == 3 && di <= 1)) {
            let m = if sp >= he { SPADES } else { HEARTS };
            return Ok(bidn(1, m, format!("1{}: five-card major, short diamonds ({} HCP)", sc(m), hcp)));
        }
    }
    if hcp <= 5 {
        return Ok(passb("Precision 1D: insufficient values"));
    }
    if 6 <= hcp && hcp <= 18 {
        if l(e, HEARTS) >= 4 && l(e, HEARTS) >= l(e, SPADES) {
            return Ok(bidn(1, HEARTS, "Precision 1D: 4+ hearts, 6+ HCP".into()));
        }
        if l(e, SPADES) >= 4 {
            return Ok(bidn(1, SPADES, "Precision 1D: 4+ spades, 6+ HCP".into()));
        }
    }
    if 6 <= hcp && hcp <= 10 {
        if l(e, DIAMONDS) >= 4 {
            return Ok(bidn(2, DIAMONDS, "Precision 1D: 6-10 raise (4+ diamonds)".into()));
        }
        return Ok(bidn(1, NOTRUMP, "Precision 1D: 6-10 balanced".into()));
    }
    if 11 <= hcp && hcp <= 12 {
        if l(e, DIAMONDS) >= 5 && (e.singletons > 0 || e.voids > 0) {
            return Ok(bidn(2, DIAMONDS, "Precision 1D: 11-12 constructive raise (5+ diamonds, unbalanced)".into()));
        }
        return Ok(bidn(2, NOTRUMP, "Precision 1D: 11-12 invitational".into()));
    }
    if 13 <= hcp && hcp <= 15 {
        if l(e, DIAMONDS) >= 4 && !e.is_balanced && !e.is_semi_balanced {
            return Ok(bidn(3, DIAMONDS, "Precision 1D: 13-15 unbalanced + diamond fit".into()));
        }
        return Ok(bidn(3, NOTRUMP, "Precision 1D: 13-15 balanced game".into()));
    }
    for side in [CLUBS, HEARTS, SPADES] {
        if l(e, side) >= 5 {
            let lvl = if side == CLUBS { 3 } else { 2 };
            return Ok(bida(
                lvl,
                side,
                format!("Precision 1D-{}{}: jump-shift, 16+ HCP + 5+ {} (GF)", lvl, sc(side), sc(side)),
            ));
        }
    }
    Ok(bidn(2, NOTRUMP, "Precision 1D: 16+ HCP, exploring slam".into()))
}

pub fn _respond_to_precision_2c(state: &AuctionState, e: &HandEval) -> Result<Bid, String> {
    let hcp = e.hcp;
    let theirs: Vec<&Bid> = state.rho_bids.iter().filter(|b| !b.is_pass).collect();
    if let Some(t) = theirs.last() {
        if !t.is_double && hcp <= 10 && l(e, CLUBS) >= 4 {
            let cand = bidn(4, CLUBS, format!("Precision 2C-(overcall): 4C, {} trumps (LAW)", l(e, CLUBS)));
            if legal(state, &cand)? {
                return Ok(cand);
            }
        }
    }
    if hcp <= 7 && l(e, CLUBS) < 3 {
        return Ok(passb("Precision 2C: insufficient values, no fit"));
    }
    if SW.P2C_ASK_MAJ && hcp >= 11 && l(e, SPADES) == 5 && l(e, HEARTS) == 4 {
        return Ok(bida(2, DIAMONDS, "Precision 2C-2D: inquiry, looking for a major fit".into()));
    }
    if hcp >= 8 && l(e, HEARTS) >= 5 {
        return Ok(bidn(2, HEARTS, "Precision 2C: natural 5+ hearts".into()));
    }
    if hcp >= 8 && l(e, SPADES) >= 5 {
        return Ok(bidn(2, SPADES, "Precision 2C: natural 5+ spades".into()));
    }
    if (hcp >= 13 && e.is_balanced) || (SW.P2C_ASK11 && hcp >= 11) {
        return Ok(bida(2, DIAMONDS, "Precision 2C-2D: GF inquiry asking for shape / 4cM".into()));
    }
    if 6 <= hcp && hcp <= 9 && l(e, CLUBS) >= 3 {
        return Ok(bidn(3, CLUBS, "Precision 2C: preemptive club raise".into()));
    }
    if 10 <= hcp && hcp <= 12 && l(e, CLUBS) >= 3 {
        return Ok(bidn(2, NOTRUMP, "Precision 2C: invitational, no major".into()));
    }
    if hcp >= 13 && e.is_balanced {
        return Ok(bidn(3, NOTRUMP, "Precision 2C: game in NT".into()));
    }
    Ok(passb("Precision 2C: no clear action"))
}

pub fn _respond_to_precision_2d(_state: &AuctionState, e: &HandEval, _system: &BiddingSystem) -> Result<Bid, String> {
    let hcp = e.hcp;
    let (sp, hr) = (l(e, SPADES), l(e, HEARTS));
    if hcp >= 13 {
        return Ok(bida(2, NOTRUMP, format!("Precision 2D-2NT relay: {} HCP, asking shape", hcp)));
    }
    if SW.P2D_ANSWERS {
        if hcp >= 11 || (hcp >= 8 && sp.max(hr) >= 6) {
            return Ok(bida(2, NOTRUMP, format!("Precision 2D-2NT relay: {} HCP, asking shape", hcp)));
        }
    } else if 8 <= hcp && hcp <= 12 {
        if sp >= 3 && sp >= hr {
            return Ok(bida(3, SPADES, format!("Precision 2D-3S: {} HCP inv, {}cS fit", hcp, sp)));
        }
        if hr >= 3 {
            return Ok(bida(3, HEARTS, format!("Precision 2D-3H: {} HCP inv, {}cH fit", hcp, hr)));
        }
    }
    if sp >= 3 && sp >= hr {
        return Ok(bidn(2, SPADES, format!("Precision 2D-2S: weak escape, {}cS fit", sp)));
    }
    if hr >= 3 {
        return Ok(bidn(2, HEARTS, format!("Precision 2D-2H: weak escape, {}cH fit", hr)));
    }
    Ok(passb("Precision 2D: weak with diamond stack, pass"))
}

fn vb(r: R) -> Result<Val, String> {
    r.map(Val::from)
}
fn vbb(r: Result<Bid, String>) -> Result<Val, String> {
    r.map(Val::from)
}

pub const FNS: &[(&str, Fun)] = &[
    ("native_bidder._xfer_minor_3m", |c: &Ctx| vb(_xfer_minor_3m(&c.state, &c.e))),
    ("native_bidder._stayman_3nt_spades", |c: &Ctx| vb(_stayman_3nt_spades(&c.state, &c.e))),
    ("native_bidder._opener_4m_raised", |c: &Ctx| vb(_opener_4m_raised(&c.state, &c.e, &c.system))),
    ("native_bidder._checkback_2nt", |c: &Ctx| vb(_checkback_2nt(&c.state, &c.e, &c.system))),
    ("native_bidder._stayman_minor", |c: &Ctx| vb(_stayman_minor(&c.state, &c.e, &c.system))),
    ("native_bidder._opener_after_f1nt", |c: &Ctx| vb(_opener_after_f1nt(&c.state, &c.e, &c.system))),
    ("native_bidder._p1d_2h_majors", |c: &Ctx| vb(_p1d_2h_majors(&c.state, &c.e, &c.system))),
    ("native_bidder._ml_2d_doubled", |c: &Ctx| vb(_ml_2d_doubled(&c.state, &c.e, &c.system))),
    ("native_bidder._m1h_1s", |c: &Ctx| vb(_m1h_1s(&c.state, &c.e, &c.system))),
    ("native_bidder._p1d_2d_relay", |c: &Ctx| vb(_p1d_2d_relay(&c.state, &c.e, &c.system))),
    ("native_bidder._raise_free_major", |c: &Ctx| vb(_raise_free_major(&c.state, &c.e, &c.system))),
    ("native_bidder._kokish_21_opener", |c: &Ctx| vb(_kokish_21_opener(&c.state, &c.e, &c.system))),
    ("native_bidder._double_slam_save", |c: &Ctx| vb(_double_slam_save(&c.state))),
    ("native_bidder._open_4nt_answer", |c: &Ctx| vb(_open_4nt_answer(&c.state, &c.e))),
    ("native_bidder._p1d_minors_3c", |c: &Ctx| vb(_p1d_minors_3c(&c.state, &c.e, &c.system))),
    ("native_bidder._p1d_1h_1s", |c: &Ctx| vb(_p1d_1h_1s(&c.state, &c.e, &c.system))),
    ("native_bidder._resp_1s_3h", |c: &Ctx| vb(_resp_1s_3h(&c.state, &c.e, &c.system))),
    ("native_bidder._cue_raise_answer", |c: &Ctx| vb(_cue_raise_answer(&c.state, &c.e, &c.system))),
    ("native_bidder._passed_2nt_raise", |c: &Ctx| vb(_passed_2nt_raise(&c.state, &c.e, &c.system))),
    ("native_bidder._drury", |c: &Ctx| vb(_drury(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c_1h_stayman", |c: &Ctx| vb(_p1c_1h_stayman(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c_1h_minor", |c: &Ctx| vb(_p1c_1h_minor(&c.state, &c.e, &c.system))),
    ("native_bidder._rebid_2nt_answer", |c: &Ctx| vb(_rebid_2nt_answer(&c.state, &c.e, &c.system))),
    ("native_bidder._nt_opener_x", |c: &Ctx| vb(_nt_opener_x(&c.state, &c.e, &c.system))),
    ("native_bidder._negx_responder_cont", |c: &Ctx| vb(_negx_responder_cont(&c.state, &c.e))),
    ("native_bidder._bergen_cont", |c: &Ctx| vb(_bergen_cont(&c.state, &c.e))),
    ("native_bidder._nt2_minors_cont", |c: &Ctx| vb(_nt2_minors_cont(&c.state, &c.e))),
    ("native_bidder._opener_xfer_3nt", |c: &Ctx| vb(_opener_xfer_3nt(&c.state, &c.e))),
    ("native_bidder._opener_3nt_to_major", |c: &Ctx| vb(_opener_3nt_to_major(&c.state, &c.e, &c.system))),
    ("native_bidder._minors_4nt_advance", |c: &Ctx| vb(_minors_4nt_advance(&c.state, &c.e))),
    ("native_bidder._strong_2c_long_minor", |c: &Ctx| vb(_strong_2c_long_minor(&c.state, &c.e, &c.system))),
    ("native_bidder._strong_2c_slam_ask", |c: &Ctx| vb(_strong_2c_slam_ask(&c.state, &c.e, &c.system))),
    ("native_bidder._p1c1d_stayman_3s", |c: &Ctx| vb(_p1c1d_stayman_3s(&c.state, &c.e, &c.system))),
    ("native_bidder._p2c_ask_cont", |c: &Ctx| vb(_p2c_ask_cont(&c.state, &c.e, &c.system))),
    ("native_bidder._strong_2c_nt_signoff", |c: &Ctx| vb(_strong_2c_nt_signoff(&c.state, &c.e, &c.system))),
    ("native_bidder._answer_opener_double", |c: &Ctx| vb(_answer_opener_double(&c.state, &c.e))),
    ("native_bidder._double_their_save", |c: &Ctx| vb(_double_their_save(&c.state, &c.system))),
    ("native_bidder._save_over_preempt_raise", |c: &Ctx| vb(_save_over_preempt_raise(&c.state, &c.e, &c.system))),
    ("native_bidder._doubled_rescue", |c: &Ctx| vb(_doubled_rescue(&c.state, &c.e, &c.system))),
    ("native_bidder._answer_partner_reopening_double", |c: &Ctx| vb(_answer_partner_reopening_double(&c.state, &c.e, &c.system))),
    ("native_bidder._after_precision_1c_rebid_over_pass", |c: &Ctx| vb(_after_precision_1c_rebid_over_pass(&c.state, &c.e))),
    ("native_bidder._respond_to_precision_1c", |c: &Ctx| vbb(_respond_to_precision_1c(&c.state, &c.e))),
    ("native_bidder._respond_to_precision_1d", |c: &Ctx| vbb(_respond_to_precision_1d(&c.state, &c.e))),
    ("native_bidder._respond_to_precision_2c", |c: &Ctx| vbb(_respond_to_precision_2c(&c.state, &c.e))),
    ("native_bidder._respond_to_precision_2d", |c: &Ctx| vbb(_respond_to_precision_2d(&c.state, &c.e, &c.system))),
];
