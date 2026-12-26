# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Set

from .models import BenBoardRun, BenTable, BenTeamsMatch, BoardState, Seat, Suit


def _vul(run: BenBoardRun):
    v = getattr(run, "vulnerability", None)
    if v is None:
        _d, v = BoardState._board_dealer_vuln(run.board_number or 1)
    return v


def _hands_ok(run: Optional[BenBoardRun]) -> bool:
    return bool(run and run.played and run.original_hands
                and all(run.original_hands.get(s) and len(run.original_hands[s].cards) == 13 for s in Seat))


def contract_lessons(match: BenTeamsMatch, side_ns: bool = True, dd=None) -> List[dict]:
    from . import whatif_bid as wb
    from .scoring import diff_to_imps
    dd = dd or wb.dd_tricks
    out = []
    for bn in sorted(match.board_runs):
        runs = match.board_runs[bn]
        o, c = runs.get(BenTable.OPEN), runs.get(BenTable.CLOSED)
        if not (_hands_ok(o) and c is not None and c.played):
            continue
        vul = _vul(o)
        to = dd(o.original_hands, o.contract) if o.contract else None
        tc = dd(o.original_hands, c.contract) if c.contract else None
        if (o.contract and to is None) or (c.contract and tc is None):
            continue
        so, sc = wb.ns_score(o.contract, to, vul), wb.ns_score(c.contract, tc, vul)
        d = so - sc
        out.append({"board": bn, "imps": diff_to_imps(d if side_ns else -d), "open": o.contract,
                    "closed": c.contract, "open_tricks": to, "closed_tricks": tc, "open_ns": so,
                    "closed_ns": sc, "run": o, "closed_run": c})
    out.sort(key=lambda x: (x["imps"], x["board"]))
    return out


def card_lessons(match: BenTeamsMatch, human: Set[Seat]) -> List[dict]:
    from . import dd_cards
    from .whatif_play import controlled_seats
    out = []
    for bn in sorted(match.board_runs):
        o = match.board_runs[bn].get(BenTable.OPEN)
        if not (_hands_ok(o) and o.contract and o.tricks):
            continue
        mine = controlled_seats(o.contract, human)
        trump = None if o.contract.suit == Suit.NOTRUMP else o.contract.suit
        try:
            lost = dd_cards.tricks_lost(o.original_hands, list(o.tricks), trump)
        except Exception:
            continue
        for d in lost:
            if d["seat"] in mine:
                out.append(dict(d, board=bn, run=o))
    out.sort(key=lambda x: (-x["lost"], x["board"], x["step"]))
    return out


def lessons(match: BenTeamsMatch, human: Optional[Set[Seat]] = None) -> Dict[str, List[dict]]:
    human = set(human or {Seat.SOUTH})
    side_ns = next(iter(human)).is_ns()
    return {"contracts": [x for x in contract_lessons(match, side_ns) if x["imps"] < 0],
            "cards": card_lessons(match, human)}
