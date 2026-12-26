# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
from typing import Dict, Iterable, List, Optional

from .models import Bid, Seat

MODE = os.environ.get("BIQ_REPLAY_ALERTS", "own")

STATS: Dict[str, int] = {"own": 0, "match": 0, "other": 0, "alerted": 0}


def seats_for(seat: Seat, mode: Optional[str] = None) -> tuple:
    mode = MODE if mode is None else mode
    if mode == "off":
        return ()
    if mode == "pair":
        return (seat, seat.partner())
    return (seat,)


def table_auction(calls: Iterable[str], dealer: Seat, hands, system, seats: Iterable[Seat], vul,
                  other: str = "rules") -> List[Bid]:
    from . import bid_sim
    from . import native_bidder as nb
    from .bidding_systems import BiddingSystem, get_system
    so = system if isinstance(system, BiddingSystem) else get_system(system)
    seats = set(seats)
    out: List[Bid] = []
    seat = dealer
    en = bid_sim.ENABLED
    bid_sim.ENABLED = False
    try:
        for c in calls:
            want = Bid.from_str(c)
            b = want
            if seat in seats and not (want.is_pass or want.is_double or want.is_redouble):
                STATS["own"] += 1
                st = nb.parse_auction(seat, dealer, list(out), vulnerability=vul)
                try:
                    r = nb.decide_bid(st, nb.evaluate_hand(hands[seat]), so, hand=hands[seat])
                except Exception:
                    r = None
                if r is not None and bid_sim._key(r) == bid_sim._key(want):
                    STATS["match"] += 1
                    b = r
                else:
                    STATS["other"] += 1
                    if other == "rules":
                        a = nb._rules_alert(seat, dealer, list(out), want, vul, so)
                        if a:
                            b = Bid.from_str(c)
                            b.alert = True
                if b.alert:
                    STATS["alerted"] += 1
            elif seat in seats:
                st = nb.parse_auction(seat, dealer, list(out), vulnerability=vul)
                try:
                    r = nb.decide_bid(st, nb.evaluate_hand(hands[seat]), so, hand=hands[seat])
                    if bid_sim._key(r) == bid_sim._key(want):
                        b = r
                except Exception:
                    pass
            out.append(b)
            seat = seat.next()
    finally:
        bid_sim.ENABLED = en
    return out
