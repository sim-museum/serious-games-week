# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os

from dataclasses import dataclass, field
from typing import Dict, List, Optional, Set, Tuple

from .models import Bid, BoardState, Seat, Suit, Vulnerability


@dataclass
class SeatConstraints:
    hcp_min: int = 0
    hcp_max: int = 37
    suit_len: Dict[int, Tuple[int, int]] = field(default_factory=dict)
    reasons: List[str] = field(default_factory=list)

    def tighten_hcp(self, lo: int, hi: int, reason: str):
        new_lo = max(self.hcp_min, lo)
        new_hi = min(self.hcp_max, hi)
        if new_lo <= new_hi:
            self.hcp_min, self.hcp_max = new_lo, new_hi
            self.reasons.append(reason)

    def set_suit_len(self, suit: Suit, lo: int, hi: int,
                     reason: str):
        cur_lo, cur_hi = self.suit_len.get(suit.value, (0, 13))
        new_lo = max(cur_lo, lo)
        new_hi = min(cur_hi, hi)
        if new_lo <= new_hi:
            self.suit_len[suit.value] = (new_lo, new_hi)
            self.reasons.append(reason)


def _is_natural_suit_bid(b: Bid) -> bool:
    return (not b.is_pass and not b.is_double
            and not b.is_redouble
            and b.suit is not None and b.suit != Suit.NOTRUMP)


def _is_nt(b: Bid) -> bool:
    return (not b.is_pass and not b.is_double
            and not b.is_redouble
            and b.suit == Suit.NOTRUMP)


def _suit_char(s: Suit) -> str:
    return {Suit.SPADES: "♠", Suit.HEARTS: "♥",
            Suit.DIAMONDS: "♦", Suit.CLUBS: "♣"}.get(s, "NT")


def infer_constraints(board: BoardState, system) -> Dict[Seat, SeatConstraints]:
    from . import side_systems
    if not side_systems.active():
        return _infer_constraints_one(board, system)
    ns = side_systems.for_seat(Seat.NORTH, system)
    ew = side_systems.for_seat(Seat.EAST, system)
    if side_systems.same(ns, ew):
        return _infer_constraints_one(board, ns)
    a, b = _infer_constraints_one(board, ns), _infer_constraints_one(board, ew)
    return {s: (a[s] if s.is_ns() else b[s]) for s in Seat}


def _infer_constraints_one(board: BoardState, system) -> Dict[Seat, SeatConstraints]:
    out: Dict[Seat, SeatConstraints] = {
        s: SeatConstraints() for s in Seat}
    auction = list(getattr(board, "auction", []) or [])
    if not auction:
        return out

    nt_min = getattr(system, "one_nt_min_hcp", 15) if system else 15
    nt_max = getattr(system, "one_nt_max_hcp", 17) if system else 17
    strong_call = getattr(system, "strong_open_call", "2C") \
        if system else "2C"
    raw_rules = (getattr(system, "raw_rules", set())
                 if system else set())
    is_precision = strong_call == "1C"
    weak_nt = nt_min <= 12

    seats_in_order: List[Seat] = []
    seat = board.dealer
    for _ in auction:
        seats_in_order.append(seat)
        seat = Seat((seat + 1) % 4)

    opener_idx: Optional[int] = None
    for i, b in enumerate(auction):
        if (not b.is_pass and not b.is_double
                and not b.is_redouble):
            opener_idx = i
            break
    if opener_idx is None:
        for s in Seat:
            out[s].tighten_hcp(0, 11,
                               "passed throughout (no opener)")
        return out

    opener_seat = seats_in_order[opener_idx]
    opener_partner = opener_seat.partner()
    opener_lho = Seat((opener_seat + 1) % 4)
    opener_rho = Seat((opener_seat + 3) % 4)

    for s in Seat:
        bids_by_seat = [auction[i] for i, sx in
                        enumerate(seats_in_order) if sx == s]
        if all(b.is_pass for b in bids_by_seat) and bids_by_seat:
            out[s].tighten_hcp(0, 9,
                               "passed throughout")

    op_bid = auction[opener_idx]
    if not _chart_tighten(out[opener_seat], board, system, auction, opener_idx):
        _annotate_opening(out[opener_seat], op_bid, system,
                          nt_min, nt_max, strong_call,
                          raw_rules, is_precision, weak_nt)
    strong_1c = is_precision and op_bid.level == 1 and op_bid.suit == Suit.CLUBS

    opener_acts = 0
    responder_acts = 0
    responder_first_bid: Optional[Bid] = None
    last_opener_bid_idx = opener_idx
    agreed_trump: Optional[Suit] = None
    for i in range(opener_idx + 1, len(auction)):
        b = auction[i]
        s = seats_in_order[i]
        if b.is_pass:
            continue
        if b.is_double or b.is_redouble:
            is_neg_double_by_responder = (
                s == opener_partner and responder_acts == 0)
            is_opp_double = (
                s != opener_seat and s != opener_partner)
            if not (is_neg_double_by_responder or is_opp_double):
                continue
        if s == opener_seat:
            opener_acts += 1
            if not strong_1c:
                _annotate_opener_rebid(
                    out[opener_seat], op_bid, b,
                    last_opener_bid_idx, i, auction,
                    seats_in_order, system, opener_acts,
                    responder_first_bid, out[opener_partner])
            last_opener_bid_idx = i
        elif s == opener_partner:
            responder_acts += 1
            if responder_acts == 1:
                responder_first_bid = b
                intervening = None
                for j in range(opener_idx + 1, i):
                    bj = auction[j]
                    sj = seats_in_order[j]
                    if (sj != opener_partner
                            and not bj.is_pass
                            and not bj.is_double
                            and not bj.is_redouble):
                        intervening = bj
                        break
                responder_passed_first = any(
                    seats_in_order[j] == opener_partner
                    and auction[j].is_pass
                    for j in range(0, i))
                if _chart_tighten(out[opener_partner], board, system, auction, i):
                    continue
                _annotate_response(
                    out[opener_partner], op_bid, b, system,
                    nt_min, nt_max,
                    intervening_bid=intervening,
                    responder_passed_first=responder_passed_first)
            else:
                _annotate_responder_rebid(
                    out[opener_partner], op_bid,
                    responder_first_bid, b, auction, i,
                    seats_in_order, system,
                    out[opener_seat],
                    opener_seat=opener_seat)
        else:
            own_before = any(seats_in_order[j] == s and not auction[j].is_pass for j in range(i))
            partner_before = any(seats_in_order[j] == s.partner() and not auction[j].is_pass
                                 for j in range(i))
            if not own_before and not partner_before:
                _annotate_overcall(out[s], b, system, opening=op_bid)
        if (s in (opener_seat, opener_partner)
                and not b.is_pass and not b.is_double
                and not b.is_redouble
                and b.suit is not None
                and b.suit != Suit.NOTRUMP):
            _new_trump = _maybe_agreed_trump(
                auction[:i + 1], seats_in_order[:i + 1],
                opener_seat, opener_partner)
            if _new_trump is not None:
                agreed_trump = _new_trump
        if (not b.is_pass and not b.is_double
                and not b.is_redouble
                and b.suit == Suit.NOTRUMP
                and b.level in (4, 5)
                and s in (opener_seat, opener_partner)):
            _annotate_blackwood_ask(out[s], b, agreed_trump)
        if (b.level == 5 and b.suit is not None
                and b.suit != Suit.NOTRUMP and i >= 1
                and s in (opener_seat, opener_partner)):
            prev = auction[i - 1] if i >= 1 else None
            for j in range(i - 1, -1, -1):
                jb = auction[j]
                if (jb.suit == Suit.NOTRUMP and jb.level == 4
                        and not jb.is_pass):
                    js = seats_in_order[j]
                    if js == s.partner():
                        _annotate_keycard_response(
                            out[s], b, agreed_trump)
                    break
                if not jb.is_pass:
                    break
    return _apply_charts(board, system, out)


CALLSPEC_INFER = os.environ.get("BIQ_INFER_CALLSPEC", "1") == "1"


def _chart_tighten(c: "SeatConstraints", board: BoardState, system, auction, i: int) -> bool:
    if not CALLSPEC_INFER or system is None:
        return False
    try:
        from . import callspec, native_bidder as nb
        seats = [Seat((board.dealer.value + k) % 4) for k in range(len(auction))]
        nonpass = [k for k, b in enumerate(auction) if not b.is_pass]
        if not nonpass:
            return False
        first, seat, b = nonpass[0], seats[i], auction[i]
        chart = None
        if i == first:
            chart = (callspec.precision_openings() if getattr(system, "strong_open_call", "2C") == "1C"
                     else callspec.standard_openings(system))
        elif first == i - 2 and seats[first] == seat.partner() and auction[i - 1].is_pass:
            op = auction[first]
            sc = getattr(system, "strong_open_call", "2C") == "1C"
            if op.level == 1 and op.suit == Suit.CLUBS and sc:
                chart = callspec.precision_1c_responses(system)
            elif op.level == 1 and op.suit == Suit.DIAMONDS and sc:
                chart = callspec.precision_1d_responses(system)
            elif op.level == 1 and op.suit == Suit.NOTRUMP and nb._nt_transfers(system):
                chart = callspec.nt_responses(system)
        if chart is None:
            return False
        st = nb.parse_auction(seat, board.dealer, auction[:i], vulnerability=getattr(board, "vulnerability", None))
        sh = callspec.shown_by_call(chart, callspec.call_key(b), system, st)
        if sh is None:
            return False
        c.tighten_hcp(sh.hcp[0], sh.hcp[1], f"chart: {callspec.call_key(b)} shows {sh.hcp[0]}-{sh.hcp[1]} HCP")
        for su, (lo, hi) in sh.lengths.items():
            c.set_suit_len(su, lo, hi, f"chart: {callspec.call_key(b)} shows {lo}-{hi} {_suit_char(su)}")
        return True
    except Exception:
        return False


def _apply_charts(board: BoardState, system, out: Dict[Seat, "SeatConstraints"]):
    if not CALLSPEC_INFER or system is None:
        return out
    try:
        from . import callspec, native_bidder as nb
        auction = list(getattr(board, "auction", []) or [])
        seats = [Seat((board.dealer.value + i) % 4) for i in range(len(auction))]
        nonpass = [i for i, b in enumerate(auction) if not b.is_pass]
        if not nonpass:
            return out
        for i in nonpass:
            seat = seats[i]
            if sum(1 for k in nonpass if seats[k] == seat) != 1:
                continue
            b = auction[i]
            chart = None
            first = nonpass[0]
            if i == first and getattr(system, "strong_open_call", "2C") == "1C":
                chart = callspec.precision_openings()
            elif i == first:
                chart = callspec.standard_openings(system)
            elif first == i - 2 and seats[first] == seat.partner() and auction[i - 1].is_pass:
                op = auction[first]
                if op.level == 1 and op.suit == Suit.CLUBS and getattr(system, "strong_open_call", "2C") == "1C":
                    chart = callspec.precision_1c_responses(system)
                elif op.level == 1 and op.suit == Suit.DIAMONDS and getattr(system, "strong_open_call", "2C") == "1C":
                    chart = callspec.precision_1d_responses(system)
                elif op.level == 1 and op.suit == Suit.NOTRUMP and nb._nt_transfers(system):
                    chart = callspec.nt_responses(system)
            if chart is None:
                continue
            st = nb.parse_auction(seat, board.dealer, auction[:i],
                                  vulnerability=getattr(board, "vulnerability", None))
            sh = callspec.shown_by_call(chart, callspec.call_key(b), system, st)
            if sh is None:
                continue
            c = SeatConstraints()
            c.hcp_min, c.hcp_max = sh.hcp
            for su, (lo, hi) in sh.lengths.items():
                c.suit_len[su.value] = (lo, hi)
            c.reasons.append(f"chart: {callspec.call_key(b)} shows {sh.hcp[0]}-{sh.hcp[1]} HCP")
            out[seat] = c
    except Exception:
        return out
    return out


def _maybe_agreed_trump(auction_so_far: List[Bid],
                        seats_so_far: List[Seat],
                        opener_seat: Seat,
                        opener_partner: Seat) -> Optional[Suit]:
    last_suit_by_seat: Dict[Seat, Optional[Suit]] = {
        opener_seat: None, opener_partner: None}
    for i, b in enumerate(auction_so_far):
        s = seats_so_far[i]
        if s not in (opener_seat, opener_partner):
            continue
        if (b.is_pass or b.is_double or b.is_redouble
                or b.suit is None or b.suit == Suit.NOTRUMP):
            continue
        last_suit_by_seat[s] = b.suit
    if (last_suit_by_seat[opener_seat] is not None
            and last_suit_by_seat[opener_seat]
            == last_suit_by_seat[opener_partner]):
        return last_suit_by_seat[opener_seat]
    return None


def opener_partner_seat_for_rebid(seats_in_order: List[Seat],
                                  rebid_idx: int) -> Optional[Seat]:
    if rebid_idx < 0 or rebid_idx >= len(seats_in_order):
        return None
    opener = seats_in_order[rebid_idx]
    return Seat((opener.value + 2) % 4)


def _annotate_opening(c: SeatConstraints, b: Bid, system,
                      nt_min: int, nt_max: int,
                      strong_call: str, raw_rules: Set[str],
                      is_precision: bool, weak_nt: bool):
    if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
        return

    suit_c = _suit_char(b.suit) if b.suit != Suit.NOTRUMP else "NT"

    if b.level == 1:
        if b.suit == Suit.NOTRUMP:
            c.tighten_hcp(nt_min, nt_max,
                          f"1NT opening = {nt_min}-{nt_max} HCP balanced")
            for su in (Suit.SPADES, Suit.HEARTS,
                       Suit.DIAMONDS, Suit.CLUBS):
                c.set_suit_len(su, 2, 5,
                               f"1NT promises balanced "
                               f"(2-5 cards each suit)")
            return
        if is_precision and b.suit == Suit.CLUBS:
            c.tighten_hcp(16, 37,
                          "Precision 1♣ = 16+ HCP (artificial)")
            return
        if is_precision:
            c.tighten_hcp(10, 15,
                          f"Precision 1{suit_c} = 10-15 HCP "
                          "(limited opening)")
        else:
            c.tighten_hcp(10, 21,
                          f"1{suit_c} opening = 10-21 HCP")
        if b.suit in (Suit.HEARTS, Suit.SPADES):
            c.set_suit_len(b.suit, 5, 13,
                           f"1{suit_c} promises 5+ {suit_c} "
                           "(5-card majors)")
        elif b.suit in (Suit.CLUBS, Suit.DIAMONDS) and not is_precision:
            min_len = 3
            c.set_suit_len(b.suit, min_len, 13,
                           f"1{suit_c} promises {min_len}+ {suit_c}")
            c.set_suit_len(Suit.HEARTS, 0, 4,
                           f"1{suit_c} (not 1M) denies 5-card heart")
            c.set_suit_len(Suit.SPADES, 0, 4,
                           f"1{suit_c} (not 1M) denies 5-card spade")
        return

    if b.level == 2:
        if ((b.suit == Suit.DIAMONDS and "open.2d.strong" in raw_rules)
                or (b.suit in (Suit.HEARTS, Suit.SPADES) and "open.2major.strong" in raw_rules)):
            c.tighten_hcp(17, 23, f"Strong 2{suit_c} = 18-22 HCP, 6+ {suit_c} (forcing)")
            c.set_suit_len(b.suit, 6, 8, f"Strong 2{suit_c} promises 6+ {suit_c}")
            return
        if "open.strong_2c.benjamin" in raw_rules and b.suit in (Suit.CLUBS, Suit.DIAMONDS):
            if b.suit == Suit.CLUBS:
                c.tighten_hcp(19, 24, "Benjamin 2♣ = 22-23 balanced or a strong suit")
            else:
                c.tighten_hcp(21, 37, "Benjamin 2♦ = 24+ or equivalent (game force)")
            return
        if b.suit == Suit.CLUBS:
            if strong_call == "2C":
                c.tighten_hcp(22, 37,
                              "Strong 2♣ = 22+ HCP (artificial)")
            else:
                c.tighten_hcp(11, 15,
                              "Precision 2♣ = 11-15 HCP, 6+ ♣")
                c.set_suit_len(Suit.CLUBS, 6, 13,
                               "Precision 2♣ promises 6+ ♣")
            return
        if b.suit == Suit.DIAMONDS:
            if any(k.startswith("open.2d.three_suiter") for k in raw_rules):
                c.tighten_hcp(11, 15,
                              "Precision 2♦ = 11-15 HCP three-suiter")
                c.set_suit_len(Suit.DIAMONDS, 0, 1,
                               "Precision 2♦ promises 0-1 ♦")
                c.set_suit_len(Suit.HEARTS, 3, 6,
                               "Precision 2♦ promises 3+ ♥")
                c.set_suit_len(Suit.SPADES, 3, 6,
                               "Precision 2♦ promises 3+ ♠")
            else:
                c.tighten_hcp(5, 11,
                              "Weak 2♦ = 5-10 HCP, 6+ ♦")
                c.set_suit_len(Suit.DIAMONDS, 5, 6,
                               "Weak 2♦ promises 6+ ♦")
            return
        if b.suit == Suit.NOTRUMP:
            lo2 = getattr(system, "two_nt_min_hcp", 20) if system else 20
            hi2 = getattr(system, "two_nt_max_hcp", 21) if system else 21
            c.tighten_hcp(lo2, hi2 + 1,
                          f"2NT opening = {lo2}-{hi2} HCP balanced")
            for su in (Suit.SPADES, Suit.HEARTS,
                       Suit.DIAMONDS, Suit.CLUBS):
                c.set_suit_len(su, 2, 5,
                               "2NT balanced (2-5 each suit)")
            return
        c.tighten_hcp(5, 11,
                      f"Weak 2{suit_c} = 5-10 HCP, 6+ {suit_c}")
        c.set_suit_len(b.suit, 5, 6,
                       f"Weak 2{suit_c} promises 6+ {suit_c}")
        return

    if b.level == 3 and b.suit != Suit.NOTRUMP:
        c.tighten_hcp(4, 10,
                      f"3{suit_c} preempt = 5-10 HCP")
        c.set_suit_len(b.suit, 6, 7,
                       f"3{suit_c} preempt = 7-card suit")
        return
    if b.level == 4 and b.suit != Suit.NOTRUMP:
        c.tighten_hcp(4, 10,
                      f"4{suit_c} preempt = 5-10 HCP")
        c.set_suit_len(b.suit, 7, 8,
                       f"4{suit_c} preempt = 7-8 card suit")
        return


def _annotate_opener_rebid(c: SeatConstraints, opening: Bid,
                           rebid: Bid, opening_idx: int,
                           rebid_idx: int, auction: List[Bid],
                           seats_in_order: List[Seat], system,
                           rebid_count: int,
                           responder_bid: Optional[Bid],
                           responder_c: Optional[SeatConstraints] = None):
    if rebid.is_pass or rebid.is_double or rebid.is_redouble:
        return
    if opening.suit is None:
        return

    if (opening.level == 1 and opening.suit == Suit.NOTRUMP
            and responder_bid is not None):
        if (responder_bid.level == 2
                and responder_bid.suit == Suit.CLUBS
                and rebid.level == 2 and rebid.suit == Suit.DIAMONDS):
            top = 5 if (system is not None and (getattr(system, "one_nt_allow_five_card_heart", False)
                                                or getattr(system, "one_nt_allow_five_card_spade", False))) else 3
            c.set_suit_len(Suit.HEARTS, 0, top,
                           "1NT-2♣-2♦ denies a 4-card major")
            c.set_suit_len(Suit.SPADES, 0, top,
                           "1NT-2♣-2♦ denies a 4-card major")
            return
        if (responder_bid.level == 2
                and responder_bid.suit == Suit.CLUBS
                and rebid.level == 2 and rebid.suit == Suit.HEARTS):
            c.set_suit_len(Suit.HEARTS, 4, 5,
                           "1NT-2♣-2♥ promises 4+ ♥")
            return
        if (responder_bid.level == 2
                and responder_bid.suit == Suit.CLUBS
                and rebid.level == 2 and rebid.suit == Suit.SPADES):
            c.set_suit_len(Suit.SPADES, 4, 5,
                           "1NT-2♣-2♠ promises 4+ ♠")
            c.set_suit_len(Suit.HEARTS, 0, 3,
                           "1NT-2♣-2♠ denies 4 ♥ (else would have "
                           "bid 2♥ first)")
            return
        if (responder_bid.level == 2
                and responder_bid.suit == Suit.DIAMONDS
                and rebid.level == 2 and rebid.suit == Suit.HEARTS):
            return
        if (responder_bid.level == 2
                and responder_bid.suit == Suit.HEARTS
                and rebid.level == 2 and rebid.suit == Suit.SPADES):
            return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and responder_bid is not None
            and responder_bid.level == 2
            and responder_bid.suit == Suit.NOTRUMP):
        if rebid.level == 3 and rebid.suit not in (None, Suit.NOTRUMP):
            if rebid.suit == opening.suit:
                c.tighten_hcp(16, 17,
                              f"After J2NT, 3{_suit_char(rebid.suit)} = "
                              "16-17 HCP no shortness (extras)")
            else:
                c.set_suit_len(rebid.suit, 0, 1,
                               f"After J2NT, 3{_suit_char(rebid.suit)} "
                               f"shows 0-1 {_suit_char(rebid.suit)} "
                               "(shortness)")
            return
        if rebid.level == 3 and rebid.suit == Suit.NOTRUMP:
            c.tighten_hcp(18, 19,
                          "After J2NT, 3NT = 18-19 HCP balanced extras")
            return
        if (rebid.level == 4 and rebid.suit == opening.suit):
            c.tighten_hcp(11, 15,
                          f"After J2NT, 4{_suit_char(opening.suit)} = "
                          "minimum signoff, no shortness")
            return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and responder_bid is not None
            and responder_bid.level == 4
            and responder_bid.suit is not None
            and responder_bid.suit != Suit.NOTRUMP
            and responder_bid.suit != opening.suit):
        if rebid.level == 4 and rebid.suit == opening.suit:
            c.tighten_hcp(12, 14,
                          f"4{_suit_char(opening.suit)} signoff "
                          "after partner's splinter = minimum "
                          "(12-14 HCP, no slam interest)")
            return
        if rebid.level == 4 and rebid.suit == Suit.NOTRUMP:
            c.tighten_hcp(15, 21,
                          "4NT after partner's splinter = RKC "
                          "slam try, 15+ HCP")
            return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and responder_bid is not None
            and ((responder_bid.level == 3
                  and responder_bid.suit == opening.suit)
                 or (responder_bid.level == 2
                     and responder_bid.suit == Suit.NOTRUMP))
            and rebid.level == 4 and rebid.suit is not None
            and rebid.suit != Suit.NOTRUMP
            and rebid.suit != opening.suit):
        c.tighten_hcp(15, 21,
                      f"Cuebid 4{_suit_char(rebid.suit)} after "
                      f"{_suit_char(opening.suit)} fit = "
                      "first-round control + extras")
        return

    if (auction is not None and seats_in_order is not None
            and rebid_idx > 0):
        responder_last_bid: Optional[Bid] = None
        responder_first_major: Optional[Suit] = None
        responder_seat = opener_partner_seat_for_rebid(
            seats_in_order, rebid_idx)
        if responder_seat is not None:
            for j in range(rebid_idx - 1, -1, -1):
                if seats_in_order[j] == responder_seat:
                    bj = auction[j]
                    if (not bj.is_pass and not bj.is_double
                            and not bj.is_redouble):
                        if responder_last_bid is None:
                            responder_last_bid = bj
                        if (bj.level == 1 and bj.suit
                                in (Suit.HEARTS, Suit.SPADES)):
                            responder_first_major = bj.suit
        if (opening.level == 1
                and opening.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and responder_last_bid is not None
                and responder_last_bid.level == 2
                and responder_last_bid.suit
                in (Suit.CLUBS, Suit.DIAMONDS)
                and responder_last_bid.suit != opening.suit
                and responder_first_major is not None):
            other_major = (Suit.SPADES
                           if responder_first_major == Suit.HEARTS
                           else Suit.HEARTS)
            if (rebid.level == 2
                    and rebid.suit == responder_first_major):
                c.set_suit_len(
                    rebid.suit, 3, 3,
                    f"NMF reply 2{_suit_char(rebid.suit)} = "
                    "exactly 3-card support for responder's major")
                c.tighten_hcp(
                    12, 14,
                    "NMF 2M reply = minimum (12-14 HCP)")
                return
            if (rebid.level == 2 and rebid.suit == other_major):
                c.set_suit_len(
                    other_major, 4, 4,
                    f"NMF reply 2{_suit_char(other_major)} shows "
                    "4 cards in this major (no 3-card support)")
                return
            if rebid.level == 2 and rebid.suit == Suit.NOTRUMP:
                c.tighten_hcp(
                    12, 13,
                    "NMF 2NT reply = no major fit, minimum 12-13")
                return
            if (rebid.level == 3
                    and rebid.suit == responder_first_major):
                c.set_suit_len(
                    rebid.suit, 3, 3,
                    f"NMF jump 3{_suit_char(rebid.suit)} = 3-card "
                    "support + maximum (14 HCP)")
                c.tighten_hcp(
                    14, 14,
                    "NMF jump-reply = 14 HCP maximum")
                return

    if rebid_count != 1:
        return

    if (opening.level == 1
            and opening.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and rebid.level == 1 and rebid.suit == Suit.NOTRUMP):
        c.tighten_hcp(12, 14,
                      "1NT rebid = 12-14 HCP balanced")
        for su in (Suit.SPADES, Suit.HEARTS,
                   Suit.DIAMONDS, Suit.CLUBS):
            c.set_suit_len(su, 0, 5,
                           "1NT rebid promises balanced")
        return

    if rebid.level == 2 and rebid.suit == Suit.NOTRUMP:
        c.tighten_hcp(18, 19,
                      "2NT jump rebid = 18-19 HCP balanced")
        for su in (Suit.SPADES, Suit.HEARTS,
                   Suit.DIAMONDS, Suit.CLUBS):
            c.set_suit_len(su, 0, 5,
                           "2NT jump rebid promises balanced")
        return

    if rebid.level == 3 and rebid.suit == Suit.NOTRUMP:
        c.tighten_hcp(19, 21,
                      "3NT jump rebid = 19-21 HCP balanced")
        return

    if (rebid.level == 2 and rebid.suit == opening.suit
            and rebid.suit not in (None, Suit.NOTRUMP)):
        gf = responder_bid is not None and responder_bid.level == 2 and responder_bid.suit not in (
            None, Suit.NOTRUMP, opening.suit)
        c.tighten_hcp(12, 21 if gf else 15,
                      f"Simple rebid of own {_suit_char(opening.suit)} "
                      + ("(game forced)" if gf else "= 12-15 HCP"))
        c.set_suit_len(opening.suit, 5, 13,
                       f"Rebid of own {_suit_char(opening.suit)} "
                       "promises 5+ cards (usually 6)")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and responder_bid is not None
            and responder_bid.level == 2
            and responder_bid.suit == opening.suit
            and rebid.level == 3
            and rebid.suit is not None
            and rebid.suit != Suit.NOTRUMP
            and rebid.suit != opening.suit):
        c.tighten_hcp(14, 16,
                      f"Long-suit game try 3{_suit_char(rebid.suit)} "
                      "= 14-16 HCP, asks responder for help in "
                      f"{_suit_char(rebid.suit)}")
        return

    if (opening.level == 1
            and opening.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and responder_bid is not None
            and responder_bid.level == 1
            and responder_bid.suit in (Suit.HEARTS, Suit.SPADES)
            and rebid.level == 1
            and rebid.suit in (Suit.HEARTS, Suit.SPADES)
            and rebid.suit != responder_bid.suit):
        c.tighten_hcp(12, 17,
                      f"1{_suit_char(rebid.suit)} rebid shows 4+ "
                      f"{_suit_char(rebid.suit)}, 12-17 HCP "
                      "(non-reverse)")
        c.set_suit_len(rebid.suit, 4, 13,
                       f"1{_suit_char(rebid.suit)} rebid promises 4+ "
                       f"{_suit_char(rebid.suit)}")
        return

    if (rebid.level == 3 and rebid.suit == opening.suit
            and rebid.suit not in (None, Suit.NOTRUMP)
            and (responder_bid is None or responder_bid.level == 1)):
        c.tighten_hcp(16, 18,
                      f"Jump rebid of own {_suit_char(opening.suit)} "
                      "= 16-18 HCP, 6+ cards")
        c.set_suit_len(opening.suit, 6, 13,
                       f"Jump rebid promises 6+ "
                       f"{_suit_char(opening.suit)}")
        return

    if (rebid.level == 4
            and rebid.suit in (Suit.HEARTS, Suit.SPADES)
            and rebid.suit == opening.suit):
        if (responder_bid is not None
                and responder_bid.suit == opening.suit):
            if responder_bid.level == 3:
                c.tighten_hcp(14, 21,
                              f"After limit raise, 4{_suit_char(opening.suit)} "
                              "= 14+ HCP accepting game")
            elif responder_bid.level == 2:
                c.tighten_hcp(18, 21,
                              f"After simple raise, 4{_suit_char(opening.suit)} "
                              "= 18+ HCP driving to game")
            return
        if responder_bid is not None and responder_bid.level >= 2:
            return
        c.tighten_hcp(19, 37,
                      f"4{_suit_char(opening.suit)} jump rebid "
                      "= 19+ HCP, 6+ cards")
        c.set_suit_len(opening.suit, 6, 13,
                       "4M jump rebid promises 6+")
        return

    if (rebid.level == 2 and rebid.suit is not None
            and rebid.suit != Suit.NOTRUMP
            and opening.suit not in (None, Suit.NOTRUMP)
            and rebid.suit != opening.suit):
        rank_order = [Suit.CLUBS, Suit.DIAMONDS,
                      Suit.HEARTS, Suit.SPADES]
        op_rank = rank_order.index(opening.suit)
        new_rank = rank_order.index(rebid.suit)
        is_reverse = (responder_bid is not None
                      and responder_bid.level == 1
                      and new_rank > op_rank
                      and rebid.suit != responder_bid.suit)
        if is_reverse:
            c.tighten_hcp(17, 21,
                          f"Reverse 2{_suit_char(rebid.suit)} = 17+ HCP, "
                          "longer first suit")
            c.set_suit_len(opening.suit, 5, 13,
                           "Reverse promises 5+ in first suit")
            c.set_suit_len(rebid.suit, 4, 13,
                           "Reverse promises 4+ in second suit")


def _annotate_response(c: SeatConstraints, opening: Bid,
                       response: Bid, system,
                       nt_min: int = 15, nt_max: int = 17,
                       intervening_bid: Optional[Bid] = None,
                       responder_passed_first: bool = False):
    if (response.is_double and intervening_bid is not None
            and not intervening_bid.is_pass
            and not intervening_bid.is_double
            and not intervening_bid.is_redouble
            and intervening_bid.suit is not None
            and intervening_bid.suit != Suit.NOTRUMP
            and opening.suit not in (None, Suit.NOTRUMP)):
        bid_majors = set()
        if opening.suit in (Suit.HEARTS, Suit.SPADES):
            bid_majors.add(opening.suit)
        if intervening_bid.suit in (Suit.HEARTS, Suit.SPADES):
            bid_majors.add(intervening_bid.suit)
        unbid_majors = ({Suit.HEARTS, Suit.SPADES} - bid_majors)
        if unbid_majors:
            tags = "/".join(_suit_char(m)
                             for m in sorted(unbid_majors,
                                             key=lambda x: x.value))
            c.tighten_hcp(6, 18,
                          f"Negative double over "
                          f"{intervening_bid.level}{_suit_char(intervening_bid.suit)} "
                          f"= 6+ HCP, 4+ {tags}")
            for m in unbid_majors:
                c.set_suit_len(m, 4, 13,
                               f"Negative double promises 4+ "
                               f"{_suit_char(m)}")
        else:
            c.tighten_hcp(6, 18,
                          "Negative double = 6+ HCP, "
                          "takeout values")
        return
    if response.is_pass or response.is_double or response.is_redouble:
        return
    if opening.suit is None or response.suit is None:
        return

    if (opening.level == 2
            and opening.suit in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS)
            and intervening_bid is not None
            and intervening_bid.is_double
            and response.level == 2 and response.suit == Suit.NOTRUMP):
        c.tighten_hcp(0, 7,
                      f"Lebensohl 2NT after takeout dbl of weak "
                      f"2{_suit_char(opening.suit)} = 0-7 HCP, "
                      "relays to 3♣ pass-or-correct")
        return

    if (responder_passed_first
            and opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 2
            and response.suit == Suit.CLUBS):
        c.tighten_hcp(10, 12,
                      f"Drury 2♣ as a passed hand = 10-12 HCP "
                      f"with 3+ card support for partner's "
                      f"{_suit_char(opening.suit)} (artificial)")
        c.set_suit_len(opening.suit, 3, 13,
                       "Drury promises 3+ card support for "
                       "partner's major")
        return

    if (intervening_bid is not None
            and not intervening_bid.is_pass
            and not intervening_bid.is_double
            and not intervening_bid.is_redouble
            and intervening_bid.suit is not None
            and intervening_bid.suit != Suit.NOTRUMP
            and opening.suit not in (None, Suit.NOTRUMP)
            and response.suit == intervening_bid.suit):
        c.tighten_hcp(10, 21,
                      f"Cuebid {response.level}{_suit_char(response.suit)} "
                      f"of overcaller's suit = limit raise+ "
                      f"with support for partner's "
                      f"{_suit_char(opening.suit)}")
        if opening.suit in (Suit.HEARTS, Suit.SPADES):
            c.set_suit_len(opening.suit, 3, 13,
                           "Cuebid limit raise = 3+ trumps")
        return

    if opening.level == 1 and response.level == 1 \
            and response.suit != Suit.NOTRUMP:
        c.tighten_hcp(6, 37,
                      f"1{_suit_char(response.suit)} response "
                      "= 6+ HCP, 4+ in suit")
        if response.suit in (Suit.HEARTS, Suit.SPADES):
            c.set_suit_len(response.suit, 4, 13,
                           f"1{_suit_char(response.suit)} response "
                           "= 4+ in major")
        else:
            c.set_suit_len(response.suit, 4, 13,
                           f"1{_suit_char(response.suit)} response "
                           "= 4+ in minor")
        return

    if opening.level == 1 and response.level == 1 \
            and response.suit == Suit.NOTRUMP:
        c.tighten_hcp(6, 12,
                      "1NT response = 6-9 (or 6-12 forcing NT) HCP")
        return

    if (opening.level == 1 and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 2 and response.suit == Suit.NOTRUMP
            and system is not None and hasattr(system, "has")
            and system.has("resp.major.2nt_three_card_raise")):
        c.tighten_hcp(10, 13, "2NT = three-card limit raise (10-13)")
        c.set_suit_len(opening.suit, 3, 3, "2NT limit raise = exactly three trumps")
        return

    if opening.level == 1 and response.level == 2 \
            and response.suit == Suit.NOTRUMP:
        c.tighten_hcp(11, 21,
                      "2NT response = invitational+ (11+)")
        return

    if opening.level == 1 and response.level == 3 \
            and response.suit == Suit.NOTRUMP:
        c.tighten_hcp(13, 15,
                      "3NT response = 13-15 HCP game")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 2 and response.suit == opening.suit):
        bergen = system is not None and any(k.startswith("resp.major.bergen")
                                            for k in getattr(system, "raw_rules", ()))
        c.tighten_hcp(0 if bergen else 6, 10,
                      f"2{_suit_char(opening.suit)} simple raise "
                      + ("= up to 9 HCP" if bergen else "= 6-9 HCP"))
        c.set_suit_len(opening.suit, 3, 13,
                       f"Raise promises 3+ "
                       f"{_suit_char(opening.suit)}")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 3 and response.suit == opening.suit
            and (intervening_bid is None or intervening_bid.is_pass)
            and system is not None and any(k.startswith("resp.major.bergen")
                                           for k in getattr(system, "raw_rules", ()))):
        c.tighten_hcp(0, 7, f"3{_suit_char(opening.suit)} Bergen weak raise = 0-7 HCP")
        c.set_suit_len(opening.suit, 4, 5, "Bergen weak raise = four or five trumps")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 3 and response.suit == opening.suit
            and intervening_bid is not None and not intervening_bid.is_pass):
        c.tighten_hcp(0, 12, f"3{_suit_char(opening.suit)} in competition = raise, up to a limit raise")
        c.set_suit_len(opening.suit, 3, 13, "Raise in competition = 3+ trumps")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 3 and response.suit == opening.suit):
        c.tighten_hcp(10, 12,
                      f"3{_suit_char(opening.suit)} limit raise "
                      "= 10-12 HCP")
        c.set_suit_len(opening.suit, 3, 13,
                       "Limit raise promises 3+ trumps")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 4 and response.suit == opening.suit):
        strong_club = getattr(system, "strong_open_call", "2C") == "1C" if system is not None else False
        c.tighten_hcp(0, 21 if strong_club else 9,
                      f"4{_suit_char(opening.suit)} raise = "
                      + ("weak or a game-going hand" if strong_club else "0-9 HCP, preemptive"))
        c.set_suit_len(opening.suit, 4, 13,
                       "Game raise = 4+ trumps")
        return

    if (opening.level == 1
            and opening.suit != Suit.NOTRUMP
            and response.level == 2
            and response.suit is not None
            and response.suit != Suit.NOTRUMP
            and response.suit != opening.suit):
        c.tighten_hcp(10, 37,
                      f"2{_suit_char(response.suit)} response "
                      "= invitational+ (10+ in Std., GF in 2/1)")
        c.set_suit_len(response.suit, 3 if response.suit == Suit.CLUBS else 4, 13,
                       f"2{_suit_char(response.suit)} response "
                       "= 4+ cards (often 5+)")
        return

    if opening.level == 1 and opening.suit == Suit.NOTRUMP:
        if response.level == 2 and response.suit == Suit.CLUBS:
            c.tighten_hcp(8, 21,
                          "Stayman 2♣ over 1NT = 8+ HCP, ≥1 4-card major")
            return
        from .auction_context import _plays_transfers
        if (response.level == 2 and response.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                and not _plays_transfers(system, 1)):
            c.tighten_hcp(0, 11, f"1NT-2{_suit_char(response.suit)} = weak takeout")
            c.set_suit_len(response.suit, 5, 13,
                           f"1NT-2{_suit_char(response.suit)} weak takeout = 5+ cards")
            return
        if response.level == 2 and response.suit == Suit.DIAMONDS:
            c.set_suit_len(Suit.HEARTS, 5, 13,
                           "Jacoby transfer 2♦ over 1NT = 5+ ♥")
            return
        if response.level == 2 and response.suit == Suit.HEARTS:
            c.set_suit_len(Suit.SPADES, 5, 13,
                           "Jacoby transfer 2♥ over 1NT = 5+ ♠")
            return
        if response.level == 4 and response.suit == Suit.DIAMONDS:
            c.tighten_hcp(10, 18,
                          "Texas 4♦ over 1NT = 6+ ♥, game values")
            c.set_suit_len(Suit.HEARTS, 6, 13,
                           "Texas 4♦ promises 6+ ♥")
            return
        if response.level == 4 and response.suit == Suit.HEARTS:
            c.tighten_hcp(10, 18,
                          "Texas 4♥ over 1NT = 6+ ♠, game values")
            c.set_suit_len(Suit.SPADES, 6, 13,
                           "Texas 4♥ promises 6+ ♠")
            return
        if response.level == 4 and response.suit == Suit.NOTRUMP:
            c.tighten_hcp(16, 17,
                          "4NT over 1NT = quantitative, 16-17 HCP")
            for su in (Suit.SPADES, Suit.HEARTS,
                       Suit.DIAMONDS, Suit.CLUBS):
                c.set_suit_len(su, 2, 5,
                               "4NT quant promises balanced")
            return

    if (opening.level == 2 and opening.suit == Suit.DIAMONDS
            and getattr(system, "benjamin", False)):
        if response.level == 2 and response.suit == Suit.HEARTS:
            c.tighten_hcp(0, 7, "2♥ over Benjamin 2♦ = 0-7 HCP")
        elif response.level == 2 and response.suit == Suit.SPADES:
            c.tighten_hcp(8, 21, "2♠ over Benjamin 2♦ = 8+ HCP")
        elif response.level == 2 and response.suit == Suit.NOTRUMP:
            c.tighten_hcp(8, 10, "2NT over Benjamin 2♦ = 8-10 balanced")
        elif response.level == 3 and response.suit == Suit.NOTRUMP:
            c.tighten_hcp(11, 13, "3NT over Benjamin 2♦ = 11-13 balanced")
        elif response.level == 3 and response.suit is not None:
            c.tighten_hcp(3, 8, "3-level answer to Benjamin 2♦ = good six-card suit, 0-8")
            c.set_suit_len(response.suit, 6, 6, "good six-card suit")
        return
    if (opening.level == 2 and opening.suit == Suit.CLUBS
            and getattr(system, "strong_open_call", "2C") == "2C"
            and response.level == 2 and response.suit == Suit.DIAMONDS):
        c.tighten_hcp(0, 21,
                      "2♦ waiting response to 2♣ — either 0-7 HCP "
                      "OR 8+ without a 5-card suit")
        return
    if (opening.level == 2 and opening.suit == Suit.CLUBS
            and getattr(system, "strong_open_call", "2C") == "2C"
            and response.level == 2
            and response.suit in (Suit.HEARTS, Suit.SPADES)):
        c.tighten_hcp(8, 21,
                      f"2{_suit_char(response.suit)} positive over "
                      "strong 2♣ = 5+ cards, 8+ HCP, 1½+ controls")
        c.set_suit_len(response.suit, 5, 13,
                       "Positive response promises 5+ in the suit")
        return
    if (opening.level == 2 and opening.suit == Suit.CLUBS
            and getattr(system, "strong_open_call", "2C") == "2C"
            and response.level == 3
            and response.suit in (Suit.CLUBS, Suit.DIAMONDS)):
        c.tighten_hcp(8, 21,
                      f"3{_suit_char(response.suit)} positive over "
                      "strong 2♣ = 5+ cards, 8+ HCP")
        c.set_suit_len(response.suit, 5, 13,
                       "Positive in minor promises 5+ in the suit")
        return

    if (opening.level == 2
            and opening.suit in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS)
            and response.level == 2 and response.suit == Suit.NOTRUMP):
        c.tighten_hcp(14, 21,
                      f"2NT over weak 2{_suit_char(opening.suit)} = "
                      "14+ HCP forcing inquiry (Ogust / feature)")
        return
    if (opening.level == 2
            and opening.suit in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS)
            and response.level == 3 and response.suit == opening.suit):
        c.tighten_hcp(0, 12,
                      f"3{_suit_char(opening.suit)} raise of weak two "
                      "= preemptive / lead-directing, 3+ trumps")
        c.set_suit_len(opening.suit, 3, 13,
                       "Raise of weak two = 3+ trumps")
        return
    if (opening.level == 3
            and opening.suit in (Suit.CLUBS, Suit.DIAMONDS,
                                  Suit.HEARTS, Suit.SPADES)
            and response.level == 5 and response.suit == opening.suit):
        c.tighten_hcp(10, 21,
                      f"5{_suit_char(opening.suit)} game raise of "
                      "3-level preempt = 10+ HCP, expects to make")
        return

    if (opening.level == 1
            and opening.suit in (Suit.HEARTS, Suit.SPADES)
            and response.level == 4
            and response.suit is not None
            and response.suit != Suit.NOTRUMP
            and response.suit != opening.suit):
        c.tighten_hcp(13, 19,
                      f"Splinter 4{_suit_char(response.suit)} over "
                      f"1{_suit_char(opening.suit)} = 13+ HCP, "
                      f"4+{_suit_char(opening.suit)}, "
                      f"0-1 {_suit_char(response.suit)}")
        c.set_suit_len(opening.suit, 4, 13,
                       "Splinter promises 4+ trumps")
        c.set_suit_len(response.suit, 0, 1,
                       f"Splinter promises 0-1 "
                       f"{_suit_char(response.suit)}")
        return


def _annotate_responder_rebid(c: SeatConstraints, opening: Bid,
                              first_response: Optional[Bid],
                              rebid: Bid,
                              auction: List[Bid] = None,
                              rebid_idx: int = -1,
                              seats_in_order: List[Seat] = None,
                              system=None,
                              opener_c: Optional[SeatConstraints] = None,
                              opener_seat: Optional[Seat] = None):
    opener_rebid: Optional[Bid] = None
    if (auction is not None and seats_in_order is not None
            and opener_seat is not None and rebid_idx > 0):
        for j in range(rebid_idx - 1, -1, -1):
            if seats_in_order[j] == opener_seat:
                bj = auction[j]
                if (not bj.is_pass and not bj.is_double
                        and not bj.is_redouble):
                    opener_rebid = bj
                    break
    if rebid.is_pass or rebid.is_double or rebid.is_redouble:
        return
    if rebid.suit is None:
        return

    if (opening.level == 1
            and opening.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and opener_rebid is not None
            and opener_rebid.level == 2
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != opening.suit
            and first_response is not None
            and first_response.level == 1
            and first_response.suit in (Suit.HEARTS, Suit.SPADES)):
        rank_order = [Suit.CLUBS, Suit.DIAMONDS,
                      Suit.HEARTS, Suit.SPADES]
        is_reverse = (rank_order.index(opener_rebid.suit)
                      > rank_order.index(opening.suit)
                      and opener_rebid.suit != first_response.suit)
        if is_reverse:
            if (rebid.level == 2
                    and rebid.suit == first_response.suit):
                c.set_suit_len(first_response.suit, 6, 13,
                               f"Rebidding own major after a "
                               "reverse = 6+ card suit")
                return
            if rebid.level == 2 and rebid.suit == Suit.NOTRUMP:
                c.tighten_hcp(5, 8,
                              "2NT after a reverse = minimum "
                              "(5-7 HCP), wanting to stop low")
                return
            if (rebid.level == 3
                    and rebid.suit == opening.suit):
                c.set_suit_len(opening.suit, 3, 13,
                               "Preference back to opener's first "
                               "suit (3+ cards there)")
                return

    if (rebid.level == 3 and rebid.suit == Suit.CLUBS
            and opener_rebid is not None
            and opener_rebid.level == 2
            and opener_rebid.suit == Suit.NOTRUMP):
        c.tighten_hcp(4, 21,
                      "Stayman 3♣ over 2NT-rebid = ≥1 4-card major, "
                      "looking for major fit")
        return

    if (opening.level == 1
            and opening.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and first_response is not None
            and first_response.level == 1
            and first_response.suit in (Suit.HEARTS, Suit.SPADES)
            and opener_rebid is not None
            and opener_rebid.level == 1
            and opener_rebid.suit == Suit.NOTRUMP
            and rebid.level == 2
            and rebid.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and rebid.suit != opening.suit):
        c.tighten_hcp(11, 21,
                      f"NMF 2{_suit_char(rebid.suit)} = 11+ HCP, "
                      "asks opener for 3-card support or a 4-card "
                      "other major (artificial)")
        return

    if (opening.level == 1
            and opening.suit is not None
            and opening.suit != Suit.NOTRUMP
            and first_response is not None
            and first_response.level == 1
            and first_response.suit is not None
            and first_response.suit != Suit.NOTRUMP
            and opener_rebid is not None
            and opener_rebid.level == 1
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and rebid.level == 2
            and rebid.suit is not None
            and rebid.suit != Suit.NOTRUMP):
        bid_suits = {opening.suit, first_response.suit, opener_rebid.suit}
        if (len(bid_suits) == 3 and rebid.suit not in bid_suits):
            c.tighten_hcp(12, 21,
                          f"4SF 2{_suit_char(rebid.suit)} = "
                          "12+ HCP, GF artificial inquiry "
                          "(fourth suit forcing)")
            return

    if (opening.level == 1 and opening.suit == Suit.NOTRUMP
            and first_response is not None
            and first_response.level == 2
            and first_response.suit == Suit.CLUBS
            and opener_rebid is not None
            and opener_rebid.level == 2
            and opener_rebid.suit == Suit.DIAMONDS
            and rebid.level == 3
            and rebid.suit in (Suit.HEARTS, Suit.SPADES)):
        other_major = (Suit.SPADES if rebid.suit == Suit.HEARTS
                       else Suit.HEARTS)
        c.tighten_hcp(10, 21,
                      f"Smolen 3{_suit_char(rebid.suit)} = "
                      f"4 {_suit_char(rebid.suit)}, "
                      f"5+ {_suit_char(other_major)}, GF values")
        c.set_suit_len(rebid.suit, 4, 4,
                       "Smolen promises exactly 4 in the BID major")
        c.set_suit_len(other_major, 5, 13,
                       "Smolen promises 5+ in the OTHER major")
        return

    if (opening.level == 1 and opening.suit == Suit.NOTRUMP
            and first_response is not None
            and first_response.level == 2
            and first_response.suit == Suit.CLUBS):
        if rebid.level == 3 and rebid.suit == Suit.NOTRUMP:
            c.tighten_hcp(10, 15,
                          "1NT-Stayman-3NT = 10-15 HCP, no major fit")
            return
        if rebid.level == 2 and rebid.suit == Suit.NOTRUMP:
            c.tighten_hcp(8, 9,
                          "1NT-Stayman-2NT = 8-9 HCP invitational")
            return
        if (rebid.level == 3
                and rebid.suit in (Suit.HEARTS, Suit.SPADES)):
            c.tighten_hcp(8, 9,
                          f"After Stayman, jump to 3{_suit_char(rebid.suit)} "
                          f"= 8-9 HCP invitational raise, 4 "
                          f"{_suit_char(rebid.suit)}")
            c.set_suit_len(rebid.suit, 4, 5,
                           "Stayman + raise of opener's major = "
                           "exactly 4 trumps")
            return
        if (rebid.level == 4
                and rebid.suit in (Suit.HEARTS, Suit.SPADES)):
            c.tighten_hcp(10, 15,
                          f"After Stayman, 4{_suit_char(rebid.suit)} = "
                          "10-15 HCP game, 4-card support")
            c.set_suit_len(rebid.suit, 4, 5,
                           "Stayman + 4-of-major = exactly 4 trumps")
            return

    from .auction_context import _plays_transfers
    if (opening.level == 1 and opening.suit == Suit.NOTRUMP
            and _plays_transfers(system, 1)
            and first_response is not None
            and first_response.level == 2
            and first_response.suit in (Suit.DIAMONDS, Suit.HEARTS)):
        transfer_target = (Suit.HEARTS
                           if first_response.suit == Suit.DIAMONDS
                           else Suit.SPADES)
        if rebid.level == 3 and rebid.suit == transfer_target:
            c.tighten_hcp(8, 9,
                          f"1NT-transfer-3{_suit_char(transfer_target)} "
                          "= 6+ cards, 8-9 HCP invitational")
            c.set_suit_len(transfer_target, 6, 13,
                           "Transfer + jump shows 6+ cards")
            return
        if rebid.level == 4 and rebid.suit == transfer_target:
            c.tighten_hcp(10, 15,
                          f"1NT-transfer-4{_suit_char(transfer_target)} "
                          "= 6+ cards, game values")
            c.set_suit_len(transfer_target, 6, 13,
                           "Transfer + game shows 6+ cards")
            return
        if rebid.suit == Suit.NOTRUMP and rebid.level in (2, 3):
            c.tighten_hcp(8 if rebid.level == 2 else 10,
                          17,
                          f"1NT-transfer-{rebid.level}NT = "
                          "5 cards in major, choice of game")
            return

    if (rebid.level == 4
            and rebid.suit in (Suit.HEARTS, Suit.SPADES)
            and first_response is not None
            and first_response.suit == rebid.suit):
        c.tighten_hcp(10, 19,
                      "4M signoff/raise = 10-19 HCP")


def _annotate_blackwood_ask(c: SeatConstraints, b: Bid,
                            agreed_trump: Optional[Suit]):
    if agreed_trump is None:
        return
    if b.level == 4:
        c.tighten_hcp(15, 25,
                      f"4NT after {_suit_char(agreed_trump)} fit "
                      "= RKC Blackwood, slam interest (~15+ HCP)")
    elif b.level == 5:
        c.tighten_hcp(15, 25,
                      "5NT king-ask = all 5 keycards present, slam+ values")


def _annotate_keycard_response(c: SeatConstraints, b: Bid,
                               agreed_trump: Optional[Suit]):
    if agreed_trump is None or b.suit is None:
        return
    if b.suit == Suit.CLUBS and b.level == 5:
        c.reasons.append(
            "5♣ keycard reply = 1 or 4 keycards (out of 5)")
    elif b.suit == Suit.DIAMONDS and b.level == 5:
        c.reasons.append(
            "5♦ keycard reply = 0 or 3 keycards")
    elif b.suit == Suit.HEARTS and b.level == 5:
        c.reasons.append(
            "5♥ keycard reply = 2 or 5 keycards, no trump Q")
    elif b.suit == Suit.SPADES and b.level == 5:
        c.reasons.append(
            "5♠ keycard reply = 2 or 5 keycards + trump Q")


def _annotate_overcall(c: SeatConstraints, b: Bid, system,
                       opening: Optional[Bid] = None):
    if b.is_double and opening is not None and opening.suit is not None:
        c.tighten_hcp(12, 21,
                      f"Takeout double of {opening.level}"
                      f"{_suit_char(opening.suit) if opening.suit != Suit.NOTRUMP else 'NT'} "
                      "= 12+ HCP, shortness in opener's suit, "
                      "support for the other 3 suits")
        if opening.suit != Suit.NOTRUMP:
            c.set_suit_len(opening.suit, 0, 3,
                           "Takeout double promises 0-3 cards "
                           "in opener's suit")
        return
    if b.is_pass or b.is_double or b.is_redouble:
        return
    if b.suit is None:
        return
    if b.level == 1 and b.suit == Suit.NOTRUMP:
        c.tighten_hcp(15, 18,
                      "1NT overcall = 15-18 HCP balanced")
        for su in (Suit.SPADES, Suit.HEARTS,
                   Suit.DIAMONDS, Suit.CLUBS):
            c.set_suit_len(su, 2, 5,
                           "1NT overcall = balanced")
        return
    if b.level == 1:
        c.tighten_hcp(8, 16,
                      f"1{_suit_char(b.suit)} overcall = 8-16 HCP")
        c.set_suit_len(b.suit, 4, 13,
                       f"1-level overcall = 4+ {_suit_char(b.suit)} (usually 5)")
        return
    if (b.level == 2 and opening is not None and opening.level == 1 and b.suit == opening.suit):
        return
    if (b.level == 2 and b.suit in (Suit.CLUBS, Suit.DIAMONDS) and opening is not None
            and opening.suit == Suit.NOTRUMP and system is not None
            and any("landy" in k for k in getattr(system, "raw_rules", ()))):
        return
    if (b.level == 2 and b.suit != Suit.NOTRUMP and opening is not None and opening.level == 1
            and opening.suit not in (None, Suit.NOTRUMP) and b.suit.value < opening.suit.value):
        c.tighten_hcp(3, 11, f"2{_suit_char(b.suit)} jump overcall = weak")
        c.set_suit_len(b.suit, 6, 13, "Weak jump overcall = 6+ cards")
        return
    if b.level == 2 and b.suit != Suit.NOTRUMP:
        c.tighten_hcp(10, 16,
                      f"2{_suit_char(b.suit)} overcall = 10-16 HCP")
        c.set_suit_len(b.suit, 5, 13,
                       f"2-level overcall = 5+ {_suit_char(b.suit)} "
                       "(usually 6)")
        return
    if b.level == 2 and b.suit == Suit.NOTRUMP:
        c.tighten_hcp(0, 37,
                      "2NT overcall — natural or Unusual (style-dependent)")
        return
    if (b.level == 3 and b.suit != Suit.NOTRUMP and opening is not None and opening.level == 2
            and opening.suit not in (None, Suit.NOTRUMP) and b.suit.value > opening.suit.value):
        c.tighten_hcp(8, 21, f"3{_suit_char(b.suit)} overcall of their weak two = natural, values")
        c.set_suit_len(b.suit, 5, 13, "Overcall = 5+ cards")
        return
    if b.level == 3 and b.suit != Suit.NOTRUMP:
        c.tighten_hcp(4, 10,
                      f"3{_suit_char(b.suit)} preempt overcall "
                      "= 5-10 HCP")
        c.set_suit_len(b.suit, 6, 7, "3-level preempt = 7 cards")
        return

_HCP_OF_RANK_VAL = (4, 3, 2, 1)


def tighten_from_play(board: BoardState,
                      constraints: Dict[Seat, SeatConstraints]
                      ) -> Dict[Seat, SeatConstraints]:
    plays: List[Tuple[Seat, "Card"]] = []
    for trick in (getattr(board, "tricks", None) or []):
        if not trick.cards:
            continue
        seat = trick.leader
        for c in trick.cards:
            plays.append((seat, c))
            seat = Seat((seat + 1) % 4)
    cur = getattr(board, "current_trick", None)
    if cur is not None and cur.cards:
        seat = cur.leader
        for c in cur.cards:
            plays.append((seat, c))
            seat = Seat((seat + 1) % 4)

    if not plays:
        return constraints

    played_by_seat: Dict[Seat, List["Card"]] = {s: [] for s in Seat}
    played_hcp: Dict[Seat, int] = {s: 0 for s in Seat}
    for seat, card in plays:
        played_by_seat[seat].append(card)
        if card.rank.value <= 3:
            played_hcp[seat] += _HCP_OF_RANK_VAL[card.rank.value]

    shown_out: Dict[Seat, Set[Suit]] = {s: set() for s in Seat}
    all_tricks = list(getattr(board, "tricks", None) or [])
    if cur is not None and cur.cards:
        all_tricks.append(cur)
    for trick in all_tricks:
        if not trick.cards:
            continue
        lead_suit = trick.cards[0].suit
        seat = trick.leader
        for c in trick.cards:
            if c.suit != lead_suit and seat != trick.leader:
                shown_out[seat].add(lead_suit)
            seat = Seat((seat + 1) % 4)

    for s in Seat:
        c = constraints.setdefault(s, SeatConstraints())
        for su in shown_out[s]:
            played_count = sum(
                1 for card in played_by_seat[s] if card.suit == su)
            c.set_suit_len(su, played_count, played_count,
                           f"Showed out of {_suit_char(su)} after "
                           f"playing {played_count} (original length "
                           f"= {played_count})")
        for suit_val in (0, 1, 2, 3):
            su = Suit(suit_val)
            if su in shown_out[s]:
                continue
            played_count = sum(
                1 for card in played_by_seat[s] if card.suit == su)
            if played_count > 0:
                cur_lo, cur_hi = c.suit_len.get(suit_val, (0, 13))
                if played_count > cur_lo:
                    c.set_suit_len(
                        su, played_count, cur_hi,
                        f"Played {played_count} {_suit_char(su)} "
                        f"so far — original length ≥ {played_count}")
        if played_hcp[s] > c.hcp_min:
            c.tighten_hcp(
                played_hcp[s], c.hcp_max,
                f"Played {played_hcp[s]} HCP — starting HCP ≥ "
                f"{played_hcp[s]}")
    return constraints

def hcp_ranges_from_constraints(constraints
                                ) -> Dict[Seat, Tuple[int, int]]:
    return {s: (c.hcp_min, c.hcp_max)
            for s, c in constraints.items()}


def shape_ranges_from_constraints(constraints
                                  ) -> Dict[Seat, Dict[int, Tuple[int, int]]]:
    return {s: dict(c.suit_len) for s, c in constraints.items()}

def explain_each_bid(board: BoardState, system) -> List[Dict]:
    auction = list(getattr(board, "auction", None) or [])
    if not auction:
        return []
    seats_in_order: List[Seat] = []
    seat = board.dealer
    for _ in auction:
        seats_in_order.append(seat)
        seat = Seat((seat + 1) % 4)

    out: List[Dict] = []
    accumulated = {s: 0 for s in Seat}
    for i in range(1, len(auction) + 1):
        partial = BoardState(
            board_number=getattr(board, "board_number", 0),
            dealer=board.dealer,
            vulnerability=board.vulnerability,
            hands=board.hands,
            auction=auction[:i])
        constraints = infer_constraints(partial, system)
        bidder = seats_in_order[i - 1]
        reasons = constraints[bidder].reasons
        reasons = [r for r in reasons
                   if "passed throughout" not in r.lower()]
        delta = reasons[accumulated[bidder]:]
        accumulated[bidder] = len(reasons)
        out.append({
            "index": i - 1,
            "bidder": bidder,
            "bid": auction[i - 1],
            "reasons": delta,
        })
    return out


def explain(board: BoardState, system) -> List[str]:
    constraints = infer_constraints(board, system)
    constraints = tighten_from_play(board, constraints)
    lines: List[str] = []
    seat_names = {Seat.NORTH: "North", Seat.EAST: "East",
                  Seat.SOUTH: "South", Seat.WEST: "West"}
    for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        c = constraints[s]
        if (c.hcp_min, c.hcp_max) == (0, 37) and not c.suit_len:
            continue
        parts: List[str] = []
        if (c.hcp_min, c.hcp_max) != (0, 37):
            parts.append(f"{c.hcp_min}-{c.hcp_max} HCP")
        for suit_val, (lo, hi) in sorted(c.suit_len.items()):
            su = Suit(suit_val)
            if (lo, hi) == (0, 13):
                continue
            parts.append(f"{lo}-{hi} {_suit_char(su)}")
        if parts:
            why = "; ".join(c.reasons[-3:])
            lines.append(f"{seat_names[s]}: {', '.join(parts)}  "
                         f"[{why}]")
    return lines
