# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Set, Tuple

from .models import Bid, BoardState, Contract, Hand, Seat, Suit, Vulnerability

STRAINS = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]


def _same_call(a: Bid, b: Bid) -> bool:
    if a.is_pass or b.is_pass:
        return a.is_pass and b.is_pass
    if a.is_double or b.is_double:
        return a.is_double and b.is_double
    if a.is_redouble or b.is_redouble:
        return a.is_redouble and b.is_redouble
    return a.level == b.level and a.suit == b.suit


def call_text(b: Bid) -> str:
    if b.is_pass:
        return "Pass"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}{'NT' if b.suit == Suit.NOTRUMP else b.suit.to_char()}"


def side_vulnerable(vul: Optional[Vulnerability], seat: Seat) -> bool:
    return (vul == Vulnerability.BOTH
            or (vul == Vulnerability.NS and seat.is_ns())
            or (vul == Vulnerability.EW and not seat.is_ns()))


def auction_over(calls: List[Bid]) -> bool:
    if len(calls) < 4:
        return False
    return all(c.is_pass for c in calls[-3:]) and (
        any(not c.is_pass for c in calls) or len(calls) >= 4)


def legal_calls(calls: List[Bid], dealer: Seat) -> List[Bid]:
    if auction_over(calls):
        return []
    seat = dealer
    last_bid = None
    last_action = None
    for c in calls:
        if c.is_double:
            last_action = ("X", seat)
        elif c.is_redouble:
            last_action = ("XX", seat)
        elif not c.is_pass:
            last_bid = (c.level, STRAINS.index(c.suit), seat)
            last_action = ("bid", seat)
        seat = seat.next()
    me = seat
    out = [Bid.make_pass()]
    if last_action is not None and last_action[1].is_ns() != me.is_ns():
        if last_action[0] == "bid":
            out.append(Bid.make_double())
        elif last_action[0] == "X":
            out.append(Bid.make_redouble())
    lvl, idx = (last_bid[0], last_bid[1]) if last_bid else (0, len(STRAINS) - 1)
    for level in range(1, 8):
        for i, s in enumerate(STRAINS):
            if (level, i) > (lvl, idx):
                out.append(Bid(level=level, suit=s))
    return out


def contract_of(calls: List[Bid], dealer: Seat) -> Optional[Contract]:
    seat, last, last_seat, dbl, first = dealer, None, None, 0, {}
    for b in calls:
        if b.is_double:
            dbl = 1
        elif b.is_redouble:
            dbl = 2
        elif not b.is_pass:
            last, last_seat, dbl = b, seat, 0
            first.setdefault((seat.is_ns(), b.suit), seat)
        seat = seat.next()
    if last is None:
        return None
    return Contract(level=last.level, suit=last.suit, doubled=dbl == 1, redoubled=dbl == 2,
                    declarer=first[(last_seat.is_ns(), last.suit)])


def dd_tricks(hands: Dict[Seat, Hand], contract: Contract) -> Optional[int]:
    from .whatif_play import WhatIfLine
    try:
        return WhatIfLine(hands, contract, [], [], 0, set()).declarer_dd()
    except Exception:
        return None


def ns_score(contract: Optional[Contract], tricks: Optional[int], vul) -> Optional[int]:
    if contract is None:
        return 0
    if tricks is None:
        return None
    from .scoring import calculate_contract_score
    s = calculate_contract_score(contract, tricks, side_vulnerable(vul, contract.declarer))
    return s if contract.declarer.is_ns() else -s


class WhatIfAuction:

    def __init__(self, hands: Dict[Seat, Hand], dealer: Seat, vulnerability: Optional[Vulnerability],
                 record_auction: List[Bid], step: int, controlled: Set[Seat],
                 ns_system: str = "", ew_system: str = "", board_number: int = 1):
        if any(not hands.get(s) or len(hands[s].cards) != 13 for s in Seat):
            raise ValueError("all four hands are needed")
        self.hands = {s: Hand(cards=list(hands[s].cards)) for s in Seat}
        self.dealer = dealer
        self.vulnerability = vulnerability
        self.record = list(record_auction or [])
        self.controlled = set(controlled)
        self.ns_system = ns_system or ""
        self.ew_system = ew_system or ""
        self.board_number = board_number
        step = max(0, min(step, len(self.record)))
        self.calls: List[Tuple[Seat, Bid, str, str]] = []
        for b in self.record[:step]:
            self.calls.append((self.to_call(), b, "record", ""))
        self.start = len(self.calls)

    def bids(self) -> List[Bid]:
        return [c for _s, c, _w, _r in self.calls]

    def finished(self) -> bool:
        return auction_over(self.bids())

    def to_call(self) -> Optional[Seat]:
        if self.finished():
            return None
        return Seat((self.dealer.value + len(self.calls)) % 4)

    def user_to_call(self) -> bool:
        s = self.to_call()
        return s is not None and s in self.controlled

    def legal(self) -> List[Bid]:
        return legal_calls(self.bids(), self.dealer)

    def is_legal(self, bid: Bid) -> bool:
        return any(_same_call(bid, b) for b in self.legal())

    def call(self, bid: Bid, who: str = "you", reason: str = ""):
        seat = self.to_call()
        if seat is None:
            raise ValueError("the auction is over")
        if not self.is_legal(bid):
            raise ValueError(f"{call_text(bid)} is not legal here")
        self.calls.append((seat, bid, who, reason))

    def undo(self) -> bool:
        idx = max((i for i, (_s, _c, w, _r) in enumerate(self.calls) if w == "you" and i >= self.start),
                  default=None)
        if idx is None:
            return False
        del self.calls[idx:]
        return True

    def system_for(self, seat: Seat) -> str:
        return (self.ns_system if seat.is_ns() else self.ew_system) or self.ns_system or self.ew_system or "SAYC"

    def board_for(self, seat: Seat) -> BoardState:
        return BoardState(board_number=self.board_number, dealer=self.dealer,
                          vulnerability=self.vulnerability or Vulnerability.NONE,
                          hands={s: Hand(cards=list(self.hands[s].cards)) for s in Seat},
                          auction=self.bids())

    def set_systems(self):
        try:
            from . import side_systems
            if self.ns_system or self.ew_system:
                side_systems.set_sides(ns=self.system_for(Seat.NORTH), ew=self.system_for(Seat.EAST))
        except Exception:
            pass

    def biq_call(self, seat: Optional[Seat] = None) -> Tuple[Optional[Bid], str]:
        seat = seat or self.to_call()
        if seat is None:
            return None, ""
        try:
            from .native_bidder import NativeBiddingEngine
            resp = NativeBiddingEngine(system=self.system_for(seat)).get_bid(self.board_for(seat), seat)
            bid = resp.action
        except Exception:
            bid = None
        if bid is None or not self.is_legal(bid):
            return Bid.make_pass(), "(no legal call found: pass)"
        reason = getattr(bid, "explanation", "") or ""
        return bid, reason

    def contract(self) -> Optional[Contract]:
        return contract_of(self.bids(), self.dealer) if self.finished() else None

    def result(self) -> Optional[dict]:
        if not self.finished():
            return None
        c = self.contract()
        t = dd_tricks(self.hands, c) if c is not None else None
        return {"contract": c, "tricks": t, "ns": ns_score(c, t, self.vulnerability)}

    def record_result(self) -> Optional[dict]:
        if not auction_over(self.record):
            return None
        c = contract_of(self.record, self.dealer)
        t = dd_tricks(self.hands, c) if c is not None else None
        return {"contract": c, "tricks": t, "ns": ns_score(c, t, self.vulnerability)}


def imps_for(side_ns: bool, new_ns: Optional[int], old_ns: Optional[int]) -> Optional[int]:
    if new_ns is None or old_ns is None:
        return None
    from .scoring import diff_to_imps
    d = new_ns - old_ns
    return diff_to_imps(d if side_ns else -d)
