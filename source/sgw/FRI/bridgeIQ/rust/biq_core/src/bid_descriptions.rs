// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder_base::{parse_auction, AuctionState};
use crate::bidding_systems::BiddingSystem;
use crate::models::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desc {
    pub points: String,
    pub length: String,
    pub help: String,
    pub artificial: bool,
}

fn d(points: impl Into<String>, length: impl Into<String>, help: impl Into<String>, artificial: bool) -> Desc {
    Desc { points: points.into(), length: length.into(), help: help.into(), artificial }
}

pub fn sym(s: Suit) -> &'static str {
    match s {
        SPADES => "\u{2660}",
        HEARTS => "\u{2665}",
        DIAMONDS => "\u{2666}",
        CLUBS => "\u{2663}",
        _ => "NT",
    }
}

fn is_contract_bid(b: &Bid) -> bool {
    !b.is_pass && !b.is_double && !b.is_redouble
}

static OVERRIDES: std::sync::RwLock<Option<std::sync::Arc<std::collections::BTreeMap<String, std::collections::BTreeMap<String, Desc>>>>> = std::sync::RwLock::new(None);

pub fn set_overrides(m: std::collections::BTreeMap<String, std::collections::BTreeMap<String, Desc>>) {
    *OVERRIDES.write().unwrap() = if m.values().all(|v| v.is_empty()) { None } else { Some(std::sync::Arc::new(m)) };
}

fn call_key(b: &Bid) -> String {
    if b.is_pass {
        "P".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        format!("{}{}", b.level, match b.suit { Some(NOTRUMP) => "NT".to_string(), Some(s) => crate::models::suit_to_char(s).to_string(), None => "?".to_string() })
    }
}

pub fn call_keys(bid: &Bid, auction_before: &[Bid], seat: Seat, dealer: Seat) -> Vec<String> {
    let me = call_key(bid);
    let mut keys = vec![];
    let mut partner_last: Option<&Bid> = None;
    let mut any_bid = false;
    for (i, b) in auction_before.iter().enumerate() {
        if is_contract_bid(b) {
            any_bid = true;
            if (dealer as usize + i) % 4 == seat_partner(seat) as usize {
                partner_last = Some(b);
            }
        }
    }
    if let Some(p) = partner_last {
        keys.push(format!("{me} over {}", call_key(p)));
        keys.push(format!("{} response {me}", call_key(p)));
        keys.push(format!("{me} over {}-level", p.level));
    }
    if !any_bid || bid.is_double || bid.is_redouble {
        keys.push(me);
    }
    keys
}

pub fn describe_bid(bid: &Bid, auction_before: &[Bid], seat: Seat, dealer: Seat, system: &BiddingSystem) -> Desc {
    let base = describe_bid_base(bid, auction_before, seat, dealer, system);
    let ov = OVERRIDES.read().unwrap().clone();
    if let Some(ov) = ov {
        if let Some(sys) = ov.get(&system.name) {
            for k in call_keys(bid, auction_before, seat, dealer) {
                if let Some(d) = sys.get(&k) {
                    return d.clone();
                }
            }
        }
    }
    base
}

pub fn describe_bid_base(bid: &Bid, auction_before: &[Bid], seat: Seat, dealer: Seat, system: &BiddingSystem) -> Desc {
    let state = parse_auction(seat, dealer, auction_before, Vulnerability::None);
    let auction = auction_before;

    if bid.is_pass {
        return describe_pass(auction);
    }
    if bid.is_double {
        return describe_double(auction, seat, dealer);
    }
    if bid.is_redouble {
        return d("10+", "", "Redouble", false);
    }

    if state.opening_bid.is_none() || auction.iter().all(|b| b.is_pass) {
        return describe_opening(bid, system);
    }

    let opener_seat = state.opener_seat;
    let opening = state.opening_bid.clone();
    let we_opened = matches!(opener_seat, Some(o) if o == seat || o == seat_partner(seat));

    if we_opened {
        if let Some(opening) = &opening {
            let partner_opened = opener_seat == Some(seat_partner(seat));
            if partner_opened && state.my_bids.is_empty() {
                if let Some(r) = describe_response_to_partner_opening(bid, opening, system) {
                    return r;
                }
            }
            if opener_seat == Some(seat) && state.my_bids.len() == 1 {
                if let Some(r) = describe_opener_rebid(bid, opening, &state.partner_bids, system) {
                    return r;
                }
            }
        }
    }

    if !we_opened {
        if let Some(op) = &state.opening_bid {
            if let Some(r) = describe_overcall(bid, op, system, &state, auction) {
                return r;
            }
        }
    }
    describe_generic(bid)
}

fn describe_pass(auction: &[Bid]) -> Desc {
    if auction.is_empty() {
        return d("0-11", "", "No opening values", false);
    }
    if auction.iter().all(|b| b.is_pass) {
        return d("0-11", "", "Pass \u{2014} no opening values", false);
    }
    d("0-5", "", "Pass \u{2014} no further action", false)
}

fn describe_double(auction: &[Bid], seat: Seat, dealer: Seat) -> Desc {
    let Some(last) = auction.iter().rev().find(|b| is_contract_bid(b)) else {
        return d("10+", "", "Double", false);
    };
    let state = parse_auction(seat, dealer, auction, Vulnerability::None);
    let we_have_bid = !state.my_bids.is_empty();
    let last_suit = last.suit;
    if last.level >= 1 && last.level <= 2 && !we_have_bid && !matches!(last_suit, Some(NOTRUMP) | None) {
        return d("12+", "3+ other suits", "Takeout double", false);
    }
    if last.level == 1 && last_suit == Some(NOTRUMP) {
        return d("15+", "Balanced or strong", "Penalty double of 1NT", false);
    }
    d("10+", "", "Penalty / cooperative double", false)
}

fn describe_opening(bid: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    let (nt_min, nt_max) = (system.one_nt_min_hcp, system.one_nt_max_hcp);
    let maj_min = system.one_major_card_min;
    let c = "\u{2663}";
    let dm = "\u{2666}";
    if level == 1 {
        match suit {
            Some(CLUBS) => {
                if system.strong_open_call == "1C" {
                    return d(format!("{}+", system.strong_open_min_hcp), "Any", format!("Strong artificial 1{c}"), true);
                }
                return d("12-21", format!("{c} 3+"), format!("1{c} opening"), false);
            }
            Some(DIAMONDS) => {
                if system.strong_open_call == "1C" {
                    return d(format!("{}-{}", system.one_diamond_min_hcp, system.one_diamond_max_hcp), format!("{dm} 2+"), format!("Limited 1{dm} opening"), false);
                }
                return d("12-21", format!("{dm} 3+"), format!("1{dm} opening"), false);
            }
            Some(HEARTS) => return d("12-21", format!("\u{2665} {maj_min}+"), "1\u{2665} opening", false),
            Some(SPADES) => return d("12-21", format!("\u{2660} {maj_min}+"), "1\u{2660} opening", false),
            Some(NOTRUMP) => {
                let mut extras: Vec<&str> = vec![];
                if system.one_nt_allow_five_card_heart || system.one_nt_allow_five_card_spade {
                    extras.push("5cM ok");
                }
                if system.one_nt_allow_six_card_minor {
                    extras.push("6cm ok");
                }
                let shape = format!("Balanced{}", if extras.is_empty() { String::new() } else { format!("/{}", extras.join(",")) });
                return d(format!("{nt_min}-{nt_max}"), shape, format!("1NT opening, {nt_min}-{nt_max} balanced"), false);
            }
            _ => {}
        }
    }
    if level == 2 {
        match suit {
            Some(CLUBS) => {
                if system.strong_open_call == "2C" {
                    return d(format!("{}+", system.strong_open_min_hcp), "Any", format!("Strong artificial 2{c}, game forcing"), true);
                }
                return d(format!("{}-{}", system.precision_two_clubs_min_hcp, system.precision_two_clubs_max_hcp), format!("{c} 6+"), "6+ clubs, limited", false);
            }
            Some(DIAMONDS) => {
                if system.weak_two_diamonds {
                    return d(format!("{}-{}", system.weak_two_min_hcp, system.weak_two_max_hcp), format!("{dm} 6"), "Weak two, 6 diamonds", false);
                }
                if system.strong_open_call == "1C" {
                    return d("10-15", "3-suiter", format!("2{dm} three-suiter ({})", system.precision_two_diamonds_shape), true);
                }
                return d("22+", "Game force", format!("Strong 2{dm}"), true);
            }
            Some(s @ (HEARTS | SPADES)) => {
                let y = sym(s);
                if system.weak_two_majors {
                    return d(format!("{}-{}", system.weak_two_min_hcp, system.weak_two_max_hcp), format!("{y} 6"), format!("Weak two, 6 {y}"), false);
                }
                return d("18-22", format!("{y} 5+"), format!("Strong/intermediate 2{y}"), false);
            }
            Some(NOTRUMP) => {
                return d(
                    format!("{}-{}", system.two_nt_min_hcp, system.two_nt_max_hcp),
                    "Balanced",
                    format!("2NT opening, {}-{} balanced", system.two_nt_min_hcp, system.two_nt_max_hcp),
                    false,
                );
            }
            _ => {}
        }
    }
    if level == 3 {
        if suit == Some(NOTRUMP) && system.has("open.3nt.gambling_any") {
            return d("9-13", "Solid minor", "Gambling 3NT: solid 7+ card minor, no outside stop", true);
        }
        let y = suit.map(sym).unwrap_or("?");
        return d("5-10", format!("{y} 7+"), format!("Preempt, 7+ {y}"), false);
    }
    if level == 4 {
        if let Some(s @ (HEARTS | SPADES)) = suit {
            let y = sym(s);
            return d("8-13", format!("{y} 8+"), format!("Preempt 4{y}, 8+ card suit"), false);
        }
        if suit == Some(NOTRUMP) && system.has("open.4nt.solid_minor") {
            return d("15-19", "Solid 8+ minor", "Solid-minor 4NT: ace-asking with self-sufficient minor", true);
        }
    }
    describe_generic(bid)
}

fn describe_response_to_partner_opening(bid: &Bid, opening: &Bid, system: &BiddingSystem) -> Option<Desc> {
    let (ol, os) = (opening.level, opening.suit);
    if ol == 1 && os == Some(NOTRUMP) {
        return Some(describe_response_to_1nt(bid, system));
    }
    if ol == 2 && os == Some(NOTRUMP) {
        return Some(describe_response_to_2nt(bid, system));
    }
    if ol == 2 && os == Some(CLUBS) && system.strong_open_call == "2C" {
        return Some(describe_response_to_strong_2c(bid, system));
    }
    if ol == 1 && os == Some(CLUBS) && system.strong_open_call == "1C" {
        return Some(describe_response_to_precision_1c(bid, system));
    }
    if ol == 2
        && matches!(os, Some(DIAMONDS | HEARTS | SPADES))
        && ((os == Some(DIAMONDS) && system.weak_two_diamonds) || (matches!(os, Some(HEARTS | SPADES)) && system.weak_two_majors))
    {
        return Some(describe_response_to_weak_two(bid, opening, system));
    }
    if ol == 1 && matches!(os, Some(CLUBS | DIAMONDS | HEARTS | SPADES)) {
        return Some(describe_response_to_1_suit(bid, opening, system));
    }
    None
}

fn describe_response_to_1nt(bid: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    let c = "\u{2663}";
    let dm = "\u{2666}";
    let ssym = suit.map(sym).unwrap_or("?");
    if level == 2 && suit == Some(CLUBS) {
        if system.has("nt.stayman_garbage") && system.has("nt.stayman") {
            return d("0+", "4-4 majors / 4cM", "Stayman (incl. garbage with 4-4 majors)", true);
        }
        if system.has("nt.stayman") {
            return d("8+", "4+ major", "Stayman, asks for 4-card major", true);
        }
        return d("0-7", format!("{c} 5+"), format!("Natural 2{c} over 1NT"), false);
    }
    if level == 2 && suit == Some(DIAMONDS) {
        if system.has("nt.transfers.always") || system.has("nt.transfers") {
            return d("0+", "\u{2665} 5+", "Jacoby transfer to hearts", true);
        }
        return d("0-7", format!("{dm} 5+"), "Drop-dead 2\u{2666}", false);
    }
    if level == 2 && suit == Some(HEARTS) {
        if system.has("nt.transfers.always") || system.has("nt.transfers") {
            return d("0+", "\u{2660} 5+", "Jacoby transfer to spades", true);
        }
        return d("0-7", "\u{2665} 5+", "Drop-dead 2\u{2665}", false);
    }
    if level == 2 && suit == Some(SPADES) {
        if system.has("nt.minor_transfer_2s_for_clubs") || system.has("nt.minor_transfers") || system.has("nt.2s_clubs_transfer") {
            return d("0+", format!("{c} 6+"), "Minor-suit transfer to clubs", true);
        }
        return d("0-7", "\u{2660} 5+", "Drop-dead 2\u{2660}", false);
    }
    if level == 2 && suit == Some(NOTRUMP) {
        return d("8-9", "Balanced", "Invitational, 8-9 HCP", false);
    }
    if level == 3 && suit == Some(NOTRUMP) {
        return d("10-15", "Balanced", "Sign-off in 3NT", false);
    }
    if level == 3 && matches!(suit, Some(CLUBS | DIAMONDS)) {
        return d("10+", format!("{ssym} 6+"), "Invitational minor", false);
    }
    if level == 3 && matches!(suit, Some(HEARTS | SPADES)) {
        if system.has("nt.3major_natural") {
            return d("10-15", format!("{ssym} 6+"), "Natural game force in major", false);
        }
        return d("10+", format!("{ssym} 5"), "Slammish slam-try in major", false);
    }
    if level == 4 && suit == Some(CLUBS) && system.has("slam.gerber") {
        return d("Slam", "", "Gerber, asks for aces", true);
    }
    if level == 4 && matches!(suit, Some(HEARTS | SPADES)) && system.has("nt.texas") {
        let y = if suit == Some(HEARTS) { "\u{2665}" } else { "\u{2660}" };
        return d("10-15", format!("{y} 6+"), "Texas transfer to major game", true);
    }
    describe_generic(bid)
}

fn describe_response_to_2nt(bid: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    if level == 3 && suit == Some(CLUBS) && (system.has("nt2.stayman_3c") || system.has("nt2.stayman")) {
        return d("4+", "4+ major", "Stayman over 2NT", true);
    }
    if level == 3 && matches!(suit, Some(DIAMONDS | HEARTS)) && system.has("nt2.jacoby_transfers") {
        let tgt = if suit == Some(DIAMONDS) { "\u{2665}" } else { "\u{2660}" };
        return d("0+", format!("{tgt} 5+"), format!("Jacoby transfer to {tgt} over 2NT"), true);
    }
    if level == 3 && suit == Some(NOTRUMP) {
        return d("4-10", "Balanced", "Sign-off 3NT", false);
    }
    describe_generic(bid)
}

fn describe_response_to_strong_2c(bid: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    if level == 2 && suit == Some(DIAMONDS) {
        if system.has("resp.strong_2c.2d_negative") || system.has("resp.strong_2c.2d_waiting") {
            return d("0-7", "Any", "Waiting / negative response to 2\u{2663}", true);
        }
        return d("0+", "\u{2666} 5+", "Natural 2\u{2666}", false);
    }
    if level == 2 && suit == Some(NOTRUMP) {
        return d("8+", "Balanced", "Positive 2NT, balanced 8+ HCP", false);
    }
    if level == 2 && matches!(suit, Some(HEARTS | SPADES)) {
        return d("8+", format!("{} 5+", sym(suit.unwrap())), "Positive: 5+ suit with 2 of top 3 honours", false);
    }
    if level == 3 {
        return d("8+", suit.map(|s| format!("{} 5+", sym(s))).unwrap_or_default(), "Positive response", false);
    }
    describe_generic(bid)
}

fn describe_response_to_precision_1c(bid: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    if level == 1 && suit == Some(DIAMONDS) {
        return d("0-7", "Any", "Precision: negative response to 1\u{2663}", true);
    }
    if level == 1 && suit == Some(HEARTS) {
        return d("8+", "\u{2665} 5+", "Precision: 5+ hearts, 8+ HCP", false);
    }
    if level == 1 && suit == Some(SPADES) {
        return d("8+", "\u{2660} 5+", "Precision: 5+ spades, 8+ HCP", false);
    }
    if level == 1 && suit == Some(NOTRUMP) {
        if system.has("resp.strong_1c.switch_1h_1nt") {
            return d("8-13", "Balanced", "Precision: 8-13 balanced", false);
        }
        return d("8-10", "Balanced", "Precision: balanced positive", false);
    }
    if level == 2 && suit == Some(CLUBS) {
        return d("8+", "\u{2663} 5+", "Precision: 5+ clubs, 8+ HCP", false);
    }
    if level == 2 && suit == Some(DIAMONDS) {
        return d("8+", "\u{2666} 5+", "Precision: 5+ diamonds, 8+ HCP", false);
    }
    if level == 2 && suit == Some(NOTRUMP) {
        return d("11+", "Balanced", "Precision: 11+ balanced, slam interest", false);
    }
    describe_generic(bid)
}

fn describe_response_to_weak_two(bid: &Bid, opening: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    if level == 2 && suit == Some(NOTRUMP) {
        if system.has("rebid.weak2.ogust") || system.has("resp.weak2.ogust_any") {
            return d("14+", "Inquiry", "Ogust: asks opener about quality / range", true);
        }
        return d("14+", "Inquiry", "Feature ask over weak 2", true);
    }
    if suit == opening.suit && level == opening.level + 1 {
        return d("5-10", format!("{} 3+", sym(suit.unwrap())), "Preemptive raise", false);
    }
    describe_generic(bid)
}

fn describe_response_to_1_suit(bid: &Bid, opening: &Bid, system: &BiddingSystem) -> Desc {
    let level = bid.level;
    let suit = bid.suit;
    let op_suit = opening.suit;
    let op_is_major = matches!(op_suit, Some(HEARTS | SPADES));
    let two_over_one = system.two_over_one_min_hcp;
    let s = suit.map(sym).unwrap_or("?");
    let ops = op_suit.map(sym).unwrap_or("?");

    if level == 1 && suit == Some(NOTRUMP) {
        return d("6-10", "Balanced", "1NT response, denies 4-card major / fit", false);
    }
    if level == 1 && suit.is_some() && suit != Some(NOTRUMP) {
        return d("6+", format!("{s} 4+"), format!("New suit at 1-level, 4+ {s}"), false);
    }
    if level == 2 && suit == op_suit {
        return d("6-10", format!("{s} 3+"), "Simple raise", false);
    }
    if level == 2 && suit == Some(CLUBS) && op_suit == Some(DIAMONDS) && system.has("resp.inverted_minors") {
        return d("10+", "\u{2663} 5+", "Inverted minor raise (forcing)", true);
    }
    if level == 2 && suit == Some(DIAMONDS) && op_suit == Some(CLUBS) && system.has("resp.inverted_minors") {
        return d("10+", "\u{2666} 5+", "Inverted minor raise (forcing)", true);
    }
    if level == 2 && suit == Some(NOTRUMP) {
        if op_is_major && system.has("resp.major.truscott_2nt") {
            return d("12+", "Fit", "Jacoby 2NT, GF with 4+ trump support", true);
        }
        if op_is_major && system.has("resp.major.2nt_limit_raise") {
            return d("10-12", format!("{ops} 3+"), "Limit raise (Jacoby 2NT as limit)", true);
        }
        return d("13-15", "Balanced", "Natural 2NT, balanced game force", false);
    }
    if level == 2 && suit.is_some() && suit != op_suit && suit != Some(NOTRUMP) {
        if two_over_one >= 11 {
            return d("11+/13+", format!("{s} 5+"), "2-over-1 \u{2014} game forcing", false);
        }
        return d(format!("{two_over_one}+"), format!("{s} 4+"), "New suit at 2-level, forcing one round", false);
    }
    if level == 3 && suit == op_suit {
        if op_is_major && system.has("resp.bergen_raises") {
            return d("10-12", format!("{s} 4+"), "Bergen raise (limit)", true);
        }
        return d("10-12", format!("{s} 4+"), "Limit raise", false);
    }
    if level == 3 && op_is_major && suit != op_suit && suit != Some(NOTRUMP) && system.has("resp.major.splinters") {
        return d("12-15", format!("{ops} 4+, void/sing in suit"), "Splinter: GF raise with shortness", true);
    }
    if level == 3 && suit == Some(NOTRUMP) && op_is_major && system.has("resp.major.truscott_3nt") {
        return d("13-15", "Balanced, 3-card support", "Truscott 3NT: 13-15 balanced with 3-card support", true);
    }
    if level == 4 && suit == op_suit && op_is_major {
        return d("5-10", format!("{s} 5+"), "Preemptive raise to game", false);
    }
    describe_generic(bid)
}

fn describe_opener_rebid(bid: &Bid, opening: &Bid, partner_bids: &[Bid], system: &BiddingSystem) -> Option<Desc> {
    let level = bid.level;
    let suit = bid.suit;
    if partner_bids.is_empty() {
        return None;
    }
    if level == 1 && suit == Some(NOTRUMP) && opening.suit != Some(NOTRUMP) {
        let (lo, hi) = system.rebid_one_nt_range;
        return Some(d(format!("{lo}-{hi}"), "Balanced", format!("1NT rebid, {lo}-{hi} balanced no major fit"), false));
    }
    if level == 2 && suit == Some(NOTRUMP) {
        let (lo, hi) = system.jump_rebid_two_nt_range;
        return Some(d(format!("{lo}-{hi}"), "Balanced", format!("2NT jump rebid, {lo}-{hi} balanced"), false));
    }
    None
}

fn order(s: Suit) -> i32 {
    match s {
        CLUBS => 0,
        DIAMONDS => 1,
        HEARTS => 2,
        SPADES => 3,
        _ => 4,
    }
}

fn is_jump(bid: &Bid, auction: &[Bid]) -> bool {
    let Some(prev) = auction.iter().rev().find(|b| is_contract_bid(b)) else { return false };
    let (Some(bs), Some(ps)) = (bid.suit, prev.suit) else { return false };
    let cheapest = if order(bs) > order(ps) { prev.level } else { prev.level + 1 };
    bid.level > cheapest
}

fn describe_advance(bid: &Bid, state: &AuctionState) -> Option<Desc> {
    let level = bid.level;
    let suit = bid.suit;
    let suit = match suit {
        None | Some(NOTRUMP) => return None,
        Some(s) => s,
    };
    let y = sym(suit);
    let named = |bs: &[Bid]| bs.iter().any(|b| b.suit == Some(suit) && !b.is_double && !b.is_redouble);
    let partner_named = named(&state.partner_bids);
    let i_named = named(&state.my_bids);
    if partner_named && i_named {
        return Some(d("", format!("{y} fit"), "Competing further in the agreed suit", false));
    }
    if partner_named {
        return Some(d(if level <= 2 { "6-10" } else { "8+" }, format!("{y} 3+"), "Raise of partner's overcall (competitive)", false));
    }
    if i_named {
        return Some(d("8-16", format!("{y} 6+"), "Rebid of own suit (competitive)", false));
    }
    None
}

fn describe_overcall(bid: &Bid, opening: &Bid, system: &BiddingSystem, state: &AuctionState, auction: &[Bid]) -> Option<Desc> {
    let level = bid.level;
    let suit = bid.suit;
    if !state.my_bids.is_empty() || !state.partner_bids.is_empty() {
        return describe_advance(bid, state);
    }
    if opening.level == 1 && opening.suit == Some(NOTRUMP) {
        if level == 2 && suit == Some(CLUBS) && system.has("def.1nt.landy") {
            return Some(d("10+", "Both majors", "Landy: 4-4+ in the majors", true));
        }
        if level == 2 && suit == Some(CLUBS) && (system.has("def.1nt.dont") || system.has("def.1nt.cappelletti")) {
            return Some(d("10+", "Unknown 1-suiter", "Conventional overcall of 1NT", true));
        }
        return Some(d("10+", format!("{} 5+", suit.map(sym).unwrap_or("NT")), "Overcall of 1NT", false));
    }
    if suit == opening.suit && system.has("def.michaels") {
        match opening.suit {
            Some(CLUBS | DIAMONDS) => return Some(d("8+", "Both majors", "Michaels: 5-5+ majors", true)),
            Some(HEARTS) => return Some(d("8+", "\u{2660} + minor", "Michaels: spades + minor", true)),
            Some(SPADES) => return Some(d("8+", "\u{2665} + minor", "Michaels: hearts + minor", true)),
            _ => {}
        }
    }
    if level == 2 && suit == Some(NOTRUMP) && system.has("def.unusual_nt") {
        if matches!(opening.suit, Some(CLUBS | DIAMONDS)) {
            return Some(d("8+", "Both majors", "Unusual NT: 5-5+ majors", true));
        }
        return Some(d("8+", "Both minors", "Unusual NT: 5-5+ minors", true));
    }
    if suit.is_some() && suit != Some(NOTRUMP) && level >= 2 && (system.has("def.weak_jump_overcalls.all_suits") || system.has("def.weak_jump_overcalls")) && is_jump(bid, auction) {
        return Some(d("5-10", format!("{} 6+", sym(suit.unwrap())), "Weak jump overcall", false));
    }
    if level == 1 && suit.is_some() && suit != Some(NOTRUMP) {
        return Some(d("8-16", format!("{} 5+", sym(suit.unwrap())), "1-level overcall, 5+ suit", false));
    }
    if level == 1 && suit == Some(NOTRUMP) {
        return Some(d("15-18", "Balanced", "1NT overcall, balanced 15-18", false));
    }
    if level == 2 && suit.is_some() && suit != Some(NOTRUMP) {
        return Some(d("10-16", format!("{} 5+", sym(suit.unwrap())), "2-level overcall, 5+ suit", false));
    }
    None
}

fn describe_generic(bid: &Bid) -> Desc {
    let level = bid.level;
    if bid.suit == Some(NOTRUMP) {
        return d(format!("{}-{}", 10 + level * 3, 12 + level * 3), "Balanced", format!("{level}NT bid"), false);
    }
    let y = bid.suit.map(sym).unwrap_or("?");
    let length = if level <= 2 { "4+" } else { "5+" };
    d(format!("{}+", 8 + level * 2), format!("{y} {length}"), format!("{level}{y} bid"), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{level_bid, pass};

    #[test]
    fn precision_opening_texts() {
        let mut s = BiddingSystem::new("Precision90M");
        s.strong_open_call = "1C".into();
        s.strong_open_min_hcp = 16;
        let o = describe_bid(&level_bid(1, CLUBS), &[], NORTH, NORTH, &s);
        assert_eq!(o.help, "Strong artificial 1\u{2663}");
        assert!(o.artificial);
        let p = describe_bid(&pass(), &[level_bid(1, CLUBS)], EAST, NORTH, &s);
        assert_eq!(p.help, "Pass \u{2014} no further action");
    }
}
