# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Dict, List, Optional

from .models import (BenBoardRun, BenTable, BenTeamsMatch, Seat, Suit, Vulnerability,
                     diff_to_imps)

_RANKS = "AKQJT98765432"
_SEAT_CH = {Seat.NORTH: "N", Seat.EAST: "E", Seat.SOUTH: "S", Seat.WEST: "W"}
_STRAIN = {Suit.SPADES: "S", Suit.HEARTS: "H", Suit.DIAMONDS: "D", Suit.CLUBS: "C", Suit.NOTRUMP: "NT"}


def _pbn(hands) -> str:
    parts = []
    for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        by = {su: [] for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)}
        for c in hands[s].cards:
            by[c.suit].append(c.rank)
        parts.append(".".join("".join(_RANKS[r.value] for r in sorted(by[su], key=lambda r: r.value))
                              for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)))
    return "N:" + " ".join(parts)


def _side_vul(vul: Vulnerability, decl: Seat) -> bool:
    return vul == Vulnerability.BOTH or (vul == Vulnerability.NS and decl in (Seat.NORTH, Seat.SOUTH)) \
        or (vul == Vulnerability.EW and decl in (Seat.EAST, Seat.WEST))


def _ns(run: BenBoardRun, tricks: int, vul: Vulnerability) -> int:
    from .bid_sim import duplicate_score
    c = run.contract
    if c is None or c.level == 0:
        return 0
    dbl = 2 if c.redoubled else (1 if c.doubled else 0)
    s = duplicate_score(c.level, c.suit, tricks, _side_vul(vul, c.declarer), dbl)
    return s if c.declarer in (Seat.NORTH, Seat.SOUTH) else -s


def _infer_vul(runs: List[BenBoardRun]) -> Vulnerability:
    for r in runs:
        if r.vulnerability is not None:
            return r.vulnerability
    best = Vulnerability.NONE
    for v in (Vulnerability.NONE, Vulnerability.NS, Vulnerability.EW, Vulnerability.BOTH):
        if all(r.contract is None or _ns(r, r.declarer_tricks, v) == r.ns_score for r in runs):
            return v
    return best


def _ms(v: List[float]):
    n = len(v)
    if not n:
        return 0, 0.0, 0.0
    m = sum(v) / n
    sd = math.sqrt(sum((x - m) ** 2 for x in v) / (n - 1)) if n > 1 else 0.0
    return n, m, (sd / math.sqrt(n) if n > 1 else float("inf"))


@dataclass
class Line:
    label: str
    n: int
    mean: float
    se: float
    unit: str
    note: str = ""

    def verdict(self, better_if_positive: bool = True) -> str:
        if self.n < 4 or not math.isfinite(self.se):
            return "too few boards to tell"
        if abs(self.mean) < 2 * self.se:
            return "within the luck of the deal"
        good = (self.mean > 0) == better_if_positive
        return "better than the robots" if good else "costing you"


@dataclass
class SessionScore:
    boards: int = 0
    total: Optional[Line] = None
    contracts: Optional[Line] = None
    play: Optional[Line] = None
    declaring: Optional[Line] = None
    defending: Optional[Line] = None
    rows: List[dict] = field(default_factory=list)

    def text(self) -> str:
        if not self.boards:
            return "No board has been played in both rooms yet."
        out = [f"Session: {self.boards} boards played in both rooms (you and biq N/S in the open room, "
               f"four biq robots in the closed room).", ""]

        def fmt(line: Line, unit_txt: str, better_if_positive=True):
            se = f"{line.se:.2f}" if math.isfinite(line.se) else "n/a"
            return (f"{line.label}: {line.mean:+.2f} {unit_txt} (± {se}, {line.n} boards) - "
                    f"{line.verdict(better_if_positive)}")
        out.append(fmt(self.total, "IMP per board"))
        out.append("  " + fmt(self.contracts, "IMP per board"))
        out.append("  " + fmt(self.play, "IMP per board"))
        if self.declaring and self.declaring.n:
            out.append(fmt(self.declaring, "tricks per board"))
        if self.defending and self.defending.n:
            out.append(fmt(self.defending, "tricks per board", better_if_positive=True))
        out += ["",
                "Contracts = both rooms' contracts scored at double-dummy tricks (the bidding). Card play = "
                "the rest. Declaring / defending compare tricks against double dummy with the robots' on "
                "the same deals. ± is one standard error: a difference smaller than about two of them "
                "is luck, not skill."]
        return "\n".join(out)


def score_match(match: BenTeamsMatch, solver=None) -> SessionScore:
    pairs = []
    for bn in sorted(match.board_runs):
        runs = match.board_runs[bn]
        o, c = runs.get(BenTable.OPEN), runs.get(BenTable.CLOSED)
        if o is None or c is None or not o.played or not c.played or not o.original_hands:
            continue
        pairs.append((bn, o, c))
    res = SessionScore(boards=len(pairs))
    if not pairs:
        return res
    if solver is None:
        from .dds import DDSolver
        solver = DDSolver()
    deals = [_pbn(o.original_hands) for _, o, _ in pairs]
    tabs = solver.solve_dd_tables(deals)
    ap, dd, dec, dfn = [], [], [], []
    for (bn, o, c), tab in zip(pairs, tabs):
        vul = _infer_vul([o, c])

        def ddt(run):
            k = run.contract
            if k is None or k.level == 0:
                return None
            return tab[_SEAT_CH[k.declarer]][_STRAIN[k.suit]]
        to, tc = ddt(o), ddt(c)
        a = diff_to_imps(o.ns_score - c.ns_score)
        d = diff_to_imps((_ns(o, to, vul) if to is not None else 0) - (_ns(c, tc, vul) if tc is not None else 0))
        ap.append(a)
        dd.append(d)
        row = {"board": bn, "imp": a, "contracts": d, "play": a - d}
        if to is not None and tc is not None:
            ns_o = o.contract.declarer in (Seat.NORTH, Seat.SOUTH)
            ns_c = c.contract.declarer in (Seat.NORTH, Seat.SOUTH)
            over_o, over_c = o.declarer_tricks - to, c.declarer_tricks - tc
            if ns_o and ns_c:
                dec.append(over_o - over_c)
                row["declaring"] = over_o - over_c
            elif not ns_o and not ns_c:
                dfn.append(over_c - over_o)
                row["defending"] = over_c - over_o
        res.rows.append(row)

    def line(label, v, unit):
        n, m, se = _ms(v)
        return Line(label, n, m, se, unit)
    res.total = line("Total", ap, "IMP")
    res.contracts = line("Contracts (bidding)", dd, "IMP")
    res.play = line("Card play", [a - d for a, d in zip(ap, dd)], "IMP")
    res.declaring = line("Declaring (your tricks over double dummy minus the robots')", dec, "tricks")
    res.defending = line("Defending (tricks you held them to, compared with the robots)", dfn, "tricks")
    return res
