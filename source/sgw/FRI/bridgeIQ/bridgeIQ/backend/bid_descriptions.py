# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import List, Optional, Tuple

from .bidding_systems import BiddingSystem, get_system
from .models import Bid, Seat, Suit
from .native_bidder import parse_auction

def describe_bid(bid: Bid,
                 auction_before: List[Bid],
                 seat: Seat,
                 dealer: Seat,
                 system: BiddingSystem) -> Tuple[str, str, str, bool]:

    state = parse_auction(seat, dealer, list(auction_before))
    auction = auction_before

    if bid.is_pass:
        return _describe_pass(auction, seat, dealer, system)
    if bid.is_double:
        return _describe_double(auction, seat, dealer, system)
    if bid.is_redouble:
        return ("10+", "", "Redouble", False)

    if state.opening_bid is None or all(b.is_pass for b in auction):
        return _describe_opening(bid, system)

    opener_seat = state.opener_seat
    opening = state.opening_bid
    we_opened = (opener_seat is not None
                 and opener_seat in (seat, seat.partner()))

    if we_opened and opening is not None:
        partner_opened = (opener_seat == seat.partner())
        partner_bids = state.partner_bids
        my_bids = state.my_bids

        if partner_opened and not my_bids:
            res = _describe_response_to_partner_opening(bid, opening, system, state)
            if res is not None:
                return res

        if opener_seat == seat and len(my_bids) == 1:
            res = _describe_opener_rebid(bid, opening, partner_bids, system)
            if res is not None:
                return res

    if not we_opened and state.opening_bid is not None:
        res = _describe_overcall(bid, state.opening_bid, system, state,
                                 auction)
        if res is not None:
            return res

    return _describe_generic(bid)

def _describe_pass(auction, seat, dealer, system):
    if not auction:
        return ("0-11", "", "No opening values", False)
    if all(b.is_pass for b in auction):
        return ("0-11", "", "Pass — no opening values", False)
    return ("0-5", "", "Pass — no further action", False)


def _describe_double(auction, seat, dealer, system):
    last = None
    for b in reversed(auction):
        if not b.is_pass and not b.is_double and not b.is_redouble:
            last = b
            break
    if last is None:
        return ("10+", "", "Double", False)

    state = parse_auction(seat, dealer, auction)
    we_have_bid = bool(state.my_bids)

    if last.level >= 1 and last.level <= 2 and not we_have_bid \
            and last.suit not in (Suit.NOTRUMP, None):
        return ("12+", "3+ other suits", "Takeout double", False)

    if last.level == 1 and last.suit == Suit.NOTRUMP:
        return ("15+", "Balanced or strong", "Penalty double of 1NT", False)

    return ("10+", "", "Penalty / cooperative double", False)

def _describe_opening(bid: Bid, system: BiddingSystem):
    level, suit = bid.level, bid.suit
    nt_min, nt_max = system.one_nt_min_hcp, system.one_nt_max_hcp
    maj_min = system.one_major_card_min

    if level == 1:
        if suit == Suit.CLUBS:
            if system.strong_open_call == "1C":
                lo = system.strong_open_min_hcp
                return (f"{lo}+", "Any", "Strong artificial 1♣", True)
            return ("12-21", "♣ 3+", "1♣ opening", False)
        if suit == Suit.DIAMONDS:
            if system.strong_open_call == "1C":
                lo = system.one_diamond_min_hcp
                hi = system.one_diamond_max_hcp
                return (f"{lo}-{hi}", "♦ 2+", "Limited 1♦ opening", False)
            return ("12-21", "♦ 3+", "1♦ opening", False)
        if suit == Suit.HEARTS:
            return ("12-21", f"♥ {maj_min}+", "1♥ opening", False)
        if suit == Suit.SPADES:
            return ("12-21", f"♠ {maj_min}+", "1♠ opening", False)
        if suit == Suit.NOTRUMP:
            extras = []
            if system.one_nt_allow_five_card_heart \
                    or system.one_nt_allow_five_card_spade:
                extras.append("5cM ok")
            if system.one_nt_allow_six_card_minor:
                extras.append("6cm ok")
            shape = "Balanced" + ("/" + ",".join(extras) if extras else "")
            return (f"{nt_min}-{nt_max}", shape,
                    f"1NT opening, {nt_min}-{nt_max} balanced", False)

    if level == 2:
        if suit == Suit.CLUBS:
            if system.strong_open_call == "2C":
                return (f"{system.strong_open_min_hcp}+", "Any",
                        "Strong artificial 2♣, game forcing", True)
            return (f"{system.precision_two_clubs_min_hcp}-"
                    f"{system.precision_two_clubs_max_hcp}",
                    "♣ 6+",
                    "6+ clubs, limited", False)
        if suit == Suit.DIAMONDS:
            if system.weak_two_diamonds:
                return (f"{system.weak_two_min_hcp}-{system.weak_two_max_hcp}",
                        "♦ 6", f"Weak two, 6 diamonds", False)
            if system.strong_open_call == "1C":
                return ("10-15", "3-suiter",
                        f"2♦ three-suiter ({system.precision_two_diamonds_shape})",
                        True)
            return ("22+", "Game force", "Strong 2♦", True)
        if suit in (Suit.HEARTS, Suit.SPADES):
            if system.weak_two_majors:
                sym = suit.symbol()
                return (f"{system.weak_two_min_hcp}-{system.weak_two_max_hcp}",
                        f"{sym} 6", f"Weak two, 6 {sym}", False)
            sym = suit.symbol()
            return ("18-22", f"{sym} 5+",
                    f"Strong/intermediate 2{sym}", False)
        if suit == Suit.NOTRUMP:
            return (f"{system.two_nt_min_hcp}-{system.two_nt_max_hcp}",
                    "Balanced",
                    f"2NT opening, "
                    f"{system.two_nt_min_hcp}-{system.two_nt_max_hcp} balanced",
                    False)

    if level == 3:
        if suit == Suit.NOTRUMP and system.has("open.3nt.gambling_any"):
            return ("9-13", "Solid minor",
                    "Gambling 3NT: solid 7+ card minor, no outside stop", True)
        sym = suit.symbol() if suit is not None else "?"
        return ("5-10", f"{sym} 7+", f"Preempt, 7+ {sym}", False)

    if level == 4 and suit in (Suit.HEARTS, Suit.SPADES):
        sym = suit.symbol()
        return ("8-13", f"{sym} 8+", f"Preempt 4{sym}, 8+ card suit", False)

    if level == 4 and suit == Suit.NOTRUMP \
            and system.has("open.4nt.solid_minor"):
        return ("15-19", "Solid 8+ minor",
                "Solid-minor 4NT: ace-asking with self-sufficient minor", True)

    return _describe_generic(bid)

def _describe_response_to_partner_opening(bid, opening, system, state):

    if opening.level == 1 and opening.suit == Suit.NOTRUMP:
        return _describe_response_to_1nt(bid, system)

    if opening.level == 2 and opening.suit == Suit.NOTRUMP:
        return _describe_response_to_2nt(bid, system)

    if (opening.level == 2 and opening.suit == Suit.CLUBS
            and system.strong_open_call == "2C"):
        return _describe_response_to_strong_2c(bid, system)

    if (opening.level == 1 and opening.suit == Suit.CLUBS
            and system.strong_open_call == "1C"):
        return _describe_response_to_precision_1c(bid, system)

    if opening.level == 2 and opening.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) \
            and ((opening.suit == Suit.DIAMONDS and system.weak_two_diamonds)
                 or (opening.suit in (Suit.HEARTS, Suit.SPADES) and system.weak_two_majors)):
        return _describe_response_to_weak_two(bid, opening, system)

    if opening.level == 1 and opening.suit in (Suit.CLUBS, Suit.DIAMONDS,
                                               Suit.HEARTS, Suit.SPADES):
        return _describe_response_to_1_suit(bid, opening, system)

    return None


def _describe_response_to_1nt(bid, system):
    level, suit = bid.level, bid.suit
    if level == 2 and suit == Suit.CLUBS:
        if system.has("nt.stayman_garbage") and system.has("nt.stayman"):
            return ("0+", "4-4 majors / 4cM",
                    "Stayman (incl. garbage with 4-4 majors)", True)
        if system.has("nt.stayman"):
            return ("8+", "4+ major", "Stayman, asks for 4-card major", True)
        return ("0-7", "♣ 5+", "Natural 2♣ over 1NT", False)
    if level == 2 and suit == Suit.DIAMONDS:
        if system.has("nt.transfers.always") \
                or system.has("nt.transfers"):
            return ("0+", "♥ 5+", "Jacoby transfer to hearts", True)
        return ("0-7", "♦ 5+", "Drop-dead 2♦", False)
    if level == 2 and suit == Suit.HEARTS:
        if system.has("nt.transfers.always") \
                or system.has("nt.transfers"):
            return ("0+", "♠ 5+", "Jacoby transfer to spades", True)
        return ("0-7", "♥ 5+", "Drop-dead 2♥", False)
    if level == 2 and suit == Suit.SPADES:
        if (system.has("nt.minor_transfer_2s_for_clubs")
                or system.has("nt.minor_transfers")
                or system.has("nt.2s_clubs_transfer")):
            return ("0+", "♣ 6+", "Minor-suit transfer to clubs", True)
        return ("0-7", "♠ 5+", "Drop-dead 2♠", False)
    if level == 2 and suit == Suit.NOTRUMP:
        return ("8-9", "Balanced", "Invitational, 8-9 HCP", False)
    if level == 3 and suit == Suit.NOTRUMP:
        return ("10-15", "Balanced", "Sign-off in 3NT", False)
    if level == 3 and suit in (Suit.CLUBS, Suit.DIAMONDS):
        return ("10+", f"{suit.symbol()} 6+", "Invitational minor", False)
    if level == 3 and suit in (Suit.HEARTS, Suit.SPADES):
        if system.has("nt.3major_natural"):
            return ("10-15", f"{suit.symbol()} 6+", "Natural game force in major", False)
        return ("10+", f"{suit.symbol()} 5", "Slammish slam-try in major", False)
    if level == 4 and suit == Suit.CLUBS:
        if system.has("slam.gerber"):
            return ("Slam", "", "Gerber, asks for aces", True)
    if level == 4 and suit in (Suit.HEARTS, Suit.SPADES):
        if system.has("nt.texas"):
            tgt = Suit.HEARTS if suit == Suit.DIAMONDS else Suit.SPADES
            sym = "♥" if suit == Suit.HEARTS else "♠"
            return ("10-15", f"{sym} 6+",
                    "Texas transfer to major game", True)
    return _describe_generic(bid)


def _describe_response_to_2nt(bid, system):
    level, suit = bid.level, bid.suit
    if level == 3 and suit == Suit.CLUBS:
        if system.has("nt2.stayman_3c") or system.has("nt2.stayman"):
            return ("4+", "4+ major", "Stayman over 2NT", True)
    if level == 3 and suit in (Suit.DIAMONDS, Suit.HEARTS):
        if system.has("nt2.jacoby_transfers"):
            tgt = "♥" if suit == Suit.DIAMONDS else "♠"
            return ("0+", f"{tgt} 5+", f"Jacoby transfer to {tgt} over 2NT", True)
    if level == 3 and suit == Suit.NOTRUMP:
        return ("4-10", "Balanced", "Sign-off 3NT", False)
    return _describe_generic(bid)


def _describe_response_to_strong_2c(bid, system):
    level, suit = bid.level, bid.suit
    if level == 2 and suit == Suit.DIAMONDS:
        if system.has("resp.strong_2c.2d_negative") \
                or system.has("resp.strong_2c.2d_waiting"):
            return ("0-7", "Any", "Waiting / negative response to 2♣", True)
        return ("0+", "♦ 5+", "Natural 2♦", False)
    if level == 2 and suit == Suit.NOTRUMP:
        return ("8+", "Balanced", "Positive 2NT, balanced 8+ HCP", False)
    if level == 2 and suit in (Suit.HEARTS, Suit.SPADES):
        return ("8+", f"{suit.symbol()} 5+",
                "Positive: 5+ suit with 2 of top 3 honours", False)
    if level == 3:
        return ("8+", f"{suit.symbol()} 5+" if suit else "", "Positive response", False)
    return _describe_generic(bid)


def _describe_response_to_precision_1c(bid, system):
    level, suit = bid.level, bid.suit
    if level == 1 and suit == Suit.DIAMONDS:
        return ("0-7", "Any", "Precision: negative response to 1♣", True)
    if level == 1 and suit == Suit.HEARTS:
        return ("8+", "♥ 5+", "Precision: 5+ hearts, 8+ HCP", False)
    if level == 1 and suit == Suit.SPADES:
        return ("8+", "♠ 5+", "Precision: 5+ spades, 8+ HCP", False)
    if level == 1 and suit == Suit.NOTRUMP:
        if system.has("resp.strong_1c.switch_1h_1nt"):
            return ("8-13", "Balanced", "Precision: 8-13 balanced", False)
        return ("8-10", "Balanced", "Precision: balanced positive", False)
    if level == 2 and suit == Suit.CLUBS:
        return ("8+", "♣ 5+", "Precision: 5+ clubs, 8+ HCP", False)
    if level == 2 and suit == Suit.DIAMONDS:
        return ("8+", "♦ 5+", "Precision: 5+ diamonds, 8+ HCP", False)
    if level == 2 and suit == Suit.NOTRUMP:
        return ("11+", "Balanced", "Precision: 11+ balanced, slam interest", False)
    return _describe_generic(bid)


def _describe_response_to_weak_two(bid, opening, system):
    level, suit = bid.level, bid.suit
    if level == 2 and suit == Suit.NOTRUMP:
        if system.has("rebid.weak2.ogust") or system.has("resp.weak2.ogust_any"):
            return ("14+", "Inquiry", "Ogust: asks opener about quality / range", True)
        return ("14+", "Inquiry", "Feature ask over weak 2", True)
    if suit == opening.suit and level == opening.level + 1:
        return ("5-10", f"{suit.symbol()} 3+", "Preemptive raise", False)
    return _describe_generic(bid)


def _describe_response_to_1_suit(bid, opening, system):
    level, suit = bid.level, bid.suit
    op_suit = opening.suit
    op_is_major = op_suit in (Suit.HEARTS, Suit.SPADES)
    two_over_one = system.two_over_one_min_hcp

    if level == 1 and suit == Suit.NOTRUMP:
        return ("6-10", "Balanced",
                "1NT response, denies 4-card major / fit", False)

    if level == 1 and suit is not None and suit != Suit.NOTRUMP:
        return ("6+", f"{suit.symbol()} 4+",
                f"New suit at 1-level, 4+ {suit.symbol()}", False)

    if level == 2 and suit == op_suit:
        return ("6-10", f"{suit.symbol()} 3+", "Simple raise", False)

    if level == 2 and suit == Suit.CLUBS and op_suit == Suit.DIAMONDS \
            and system.has("resp.inverted_minors"):
        return ("10+", "♣ 5+", "Inverted minor raise (forcing)", True)
    if level == 2 and suit == Suit.DIAMONDS and op_suit == Suit.CLUBS \
            and system.has("resp.inverted_minors"):
        return ("10+", "♦ 5+", "Inverted minor raise (forcing)", True)

    if level == 2 and suit == Suit.NOTRUMP:
        if op_is_major and system.has("resp.major.truscott_2nt"):
            return ("12+", "Fit",
                    "Jacoby 2NT, GF with 4+ trump support", True)
        if op_is_major and system.has("resp.major.2nt_limit_raise"):
            return ("10-12", f"{op_suit.symbol()} 3+",
                    "Limit raise (Jacoby 2NT as limit)", True)
        return ("13-15", "Balanced", "Natural 2NT, balanced game force", False)

    if level == 2 and suit is not None and suit != op_suit \
            and suit != Suit.NOTRUMP:
        if two_over_one >= 11:
            return ("11+/13+", f"{suit.symbol()} 5+",
                    "2-over-1 — game forcing", False)
        return (f"{two_over_one}+", f"{suit.symbol()} 4+",
                "New suit at 2-level, forcing one round", False)

    if level == 3 and suit == op_suit:
        if op_is_major and system.has("resp.bergen_raises"):
            return ("10-12", f"{suit.symbol()} 4+", "Bergen raise (limit)", True)
        return ("10-12", f"{suit.symbol()} 4+", "Limit raise", False)

    if level == 3 and op_is_major and suit != op_suit \
            and suit != Suit.NOTRUMP \
            and system.has("resp.major.splinters"):
        return ("12-15", f"{op_suit.symbol()} 4+, void/sing in suit",
                "Splinter: GF raise with shortness", True)

    if level == 3 and suit == Suit.NOTRUMP and op_is_major \
            and system.has("resp.major.truscott_3nt"):
        return ("13-15", "Balanced, 3-card support",
                "Truscott 3NT: 13-15 balanced with 3-card support", True)

    if level == 4 and suit == op_suit and op_is_major:
        return ("5-10", f"{suit.symbol()} 5+",
                "Preemptive raise to game", False)

    return _describe_generic(bid)

def _describe_opener_rebid(bid, opening, partner_bids, system):
    level, suit = bid.level, bid.suit
    if not partner_bids:
        return None
    resp = partner_bids[0]

    if level == 1 and suit == Suit.NOTRUMP \
            and not opening.suit == Suit.NOTRUMP:
        lo, hi = system.rebid_one_nt_range
        return (f"{lo}-{hi}", "Balanced",
                f"1NT rebid, {lo}-{hi} balanced no major fit", False)

    if level == 2 and suit == Suit.NOTRUMP:
        lo, hi = system.jump_rebid_two_nt_range
        return (f"{lo}-{hi}", "Balanced",
                f"2NT jump rebid, {lo}-{hi} balanced", False)

    return None

_BID_ORDER = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]


def _is_jump(bid, auction) -> bool:
    prev = next((b for b in reversed(auction)
                 if not b.is_pass and not b.is_double and not b.is_redouble),
                None)
    if prev is None:
        return False
    cheapest = (prev.level
                if _BID_ORDER.index(bid.suit) > _BID_ORDER.index(prev.suit)
                else prev.level + 1)
    return bid.level > cheapest


def _describe_advance(bid, state):
    level, suit = bid.level, bid.suit
    if suit is None or suit == Suit.NOTRUMP:
        return None
    sym = suit.symbol()
    partner_named = any(b.suit == suit for b in state.partner_bids
                        if not b.is_double and not b.is_redouble)
    i_named = any(b.suit == suit for b in state.my_bids
                  if not b.is_double and not b.is_redouble)
    if partner_named and i_named:
        return ("", f"{sym} fit", "Competing further in the agreed suit",
                False)
    if partner_named:
        return ("6-10" if level <= 2 else "8+", f"{sym} 3+",
                "Raise of partner's overcall (competitive)", False)
    if i_named:
        return ("8-16", f"{sym} 6+",
                "Rebid of own suit (competitive)", False)
    return None


def _describe_overcall(bid, opening, system, state, auction):
    level, suit = bid.level, bid.suit

    if state.my_bids or state.partner_bids:
        return _describe_advance(bid, state)

    if opening.level == 1 and opening.suit == Suit.NOTRUMP:
        if level == 2 and suit == Suit.CLUBS and system.has("def.1nt.landy"):
            return ("10+", "Both majors", "Landy: 4-4+ in the majors", True)
        if level == 2 and suit == Suit.CLUBS \
                and (system.has("def.1nt.dont") or system.has("def.1nt.cappelletti")):
            return ("10+", "Unknown 1-suiter",
                    "Conventional overcall of 1NT", True)
        return ("10+", f"{suit.symbol() if suit else 'NT'} 5+",
                f"Overcall of 1NT", False)

    if suit == opening.suit:
        if system.has("def.michaels"):
            if opening.suit in (Suit.CLUBS, Suit.DIAMONDS):
                return ("8+", "Both majors", "Michaels: 5-5+ majors", True)
            if opening.suit == Suit.HEARTS:
                return ("8+", "♠ + minor", "Michaels: spades + minor", True)
            if opening.suit == Suit.SPADES:
                return ("8+", "♥ + minor", "Michaels: hearts + minor", True)

    if level == 2 and suit == Suit.NOTRUMP and system.has("def.unusual_nt"):
        if opening.suit in (Suit.CLUBS, Suit.DIAMONDS):
            return ("8+", "Both majors", "Unusual NT: 5-5+ majors", True)
        return ("8+", "Both minors", "Unusual NT: 5-5+ minors", True)

    if (opening.level == 1 and opening.suit == Suit.CLUBS
            and bid.is_double
            and system.has("def.strong_1c.double_majors")):
        return ("8+", "Both majors", "Double of strong 1♣ shows majors", True)

    if suit is not None and suit != Suit.NOTRUMP and level >= 2:
        if system.has("def.weak_jump_overcalls.all_suits") \
                or system.has("def.weak_jump_overcalls"):
            if _is_jump(bid, auction):
                return ("5-10", f"{suit.symbol()} 6+",
                        "Weak jump overcall", False)

    if level == 1 and suit is not None and suit != Suit.NOTRUMP:
        return ("8-16", f"{suit.symbol()} 5+", "1-level overcall, 5+ suit", False)
    if level == 1 and suit == Suit.NOTRUMP:
        return ("15-18", "Balanced", "1NT overcall, balanced 15-18", False)
    if level == 2 and suit is not None and suit != Suit.NOTRUMP:
        return ("10-16", f"{suit.symbol()} 5+",
                "2-level overcall, 5+ suit", False)

    return None

def _describe_generic(bid):
    level = bid.level
    suit = bid.suit
    if suit == Suit.NOTRUMP:
        return (f"{10 + level * 3}-{12 + level * 3}", "Balanced",
                f"{level}NT bid", False)
    sym = suit.symbol() if suit is not None else "?"
    length = "4+" if level <= 2 else "5+"
    return (f"{8 + level * 2}+", f"{sym} {length}",
            f"{level}{sym} bid", False)

def system_for_prefs(prefs, side: Optional[str] = None) -> BiddingSystem:
    name = ""
    try:
        if side == 'NS':
            name = getattr(prefs, 'ns_bidding_system', '') or ''
        elif side == 'EW':
            name = getattr(prefs, 'ew_bidding_system', '') or ''
        if not name:
            name = getattr(prefs, 'native_bidding_system', 'Precision90M') or 'Precision90M'
    except Exception:
        name = 'SAYC'
    return get_system(name)
