# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
import os
import time
from typing import Dict, List, Optional, Tuple
from collections import defaultdict

from .models import Seat, Suit, Rank, Card, BoardState
from .dds import DDSolver


class _Budget(Exception):
    pass

_RANKS = "AKQJT98765432"

def _suit(c52: int) -> int:
    return c52 // 13


def _rank(c52: int) -> int:
    return c52 % 13


def _strain_i(trump: Optional[Suit]) -> int:
    return 5 if trump is None else trump.value + 1


def _legal(hand: frozenset, lead_suit: Optional[int]) -> List[int]:
    if lead_suit is not None:
        follow = [c for c in hand if _suit(c) == lead_suit]
        if follow:
            return sorted(follow)
    return sorted(hand)

_COLLAPSE = os.environ.get("BIQ_AMU_COLLAPSE", "1") == "1"

_ORDER = os.environ.get("BIQ_AMU_ORDER", "1") == "1"


def _runs(cards: List[int]) -> Dict[int, List[int]]:
    by: Dict[int, List[int]] = {}
    for c in cards:
        by.setdefault(c // 13, []).append(c % 13)
    out: Dict[int, List[int]] = {}
    for su, ranks in by.items():
        ranks.sort()
        i = 0
        while i < len(ranks):
            j = i
            while j + 1 < len(ranks) and ranks[j + 1] == ranks[j] + 1:
                j += 1
            out[su * 13 + ranks[j]] = [su * 13 + r for r in ranks[i:j + 1]]
            i = j + 1
    return out


def _collapse(cards: List[int]) -> List[int]:
    by = {}
    for c in cards:
        by.setdefault(c // 13, []).append(c % 13)
    out = []
    for su, ranks in by.items():
        ranks.sort()
        i = 0
        while i < len(ranks):
            j = i
            while j + 1 < len(ranks) and ranks[j + 1] == ranks[j] + 1:
                j += 1
            out.append(su * 13 + ranks[j])
            i = j + 1
    return out


def _trick_winner(cards: List[Tuple[Seat, int]], trump: Optional[int]) -> Seat:
    lead_suit = _suit(cards[0][1])
    best_seat, best_c = cards[0]
    for seat, c in cards[1:]:
        cs = _suit(c)
        if trump is not None and cs == trump and _suit(best_c) != trump:
            best_seat, best_c = seat, c
        elif cs == _suit(best_c) and _rank(c) < _rank(best_c):
            best_seat, best_c = seat, c
    return best_seat


def _pbn(hands: Dict[Seat, frozenset]) -> str:
    order = [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]

    def one(cs):
        by = [[], [], [], []]
        for c in cs:
            by[_suit(c)].append(_rank(c))
        return ".".join("".join(_RANKS[r] for r in sorted(s)) for s in by)
    return "N:" + " ".join(one(hands[s]) for s in order)


_SIGNAL_SAME_CLASS = __import__("os").environ.get("BIQ_SIGNAL_SAME_CLASS", "1") == "1"


def _beats52(a: int, b: int, led: int, trump) -> bool:
    sa, sb = a // 13, b // 13
    if sa == sb:
        return a < b
    return trump is not None and sa == trump


class AlphaMu:

    def __init__(self, trump: Optional[Suit], declarer: Seat,
                 dds: Optional[DDSolver] = None, depth: int = 2,
                 time_budget: float = 5.0, biq_seats=None,
                 defense_rollout_leaf: bool = False, vul=None,
                 signal_margin: float = 0.0, second_low_margin: float = 0.0,
                 solve_budget: int = 0):
        self.trump_suit = trump
        self.trump = None if trump is None else trump.value
        self.strain = _strain_i(trump)
        self.declarer = declarer
        self.dummy = declarer.partner()
        self.max_seats = set(biq_seats) if biq_seats is not None \
            else {declarer, self.dummy}
        self.biq_ns = next(iter(self.max_seats)).is_ns()
        self._roll_leaf = defense_rollout_leaf \
            and self.biq_ns != declarer.is_ns()
        self._vul = vul
        self._roll_cache: Dict = {}
        self.signal_margin = signal_margin
        self.second_low_margin = second_low_margin
        self.dds = dds or DDSolver()
        self.depth = depth
        self.time_budget = time_budget
        self._deadline = None
        self._leaf_cache: Dict[Tuple, int] = {}
        self.solve_budget = int(solve_budget or 0)
        self._solves = 0
        self._solve_cap = 0
        self.solves_used: List[int] = []
        self.hang_guard_fired = False

    HANG_FACTOR = float(os.environ.get("BIQ_AMU_HANG_FACTOR", "3"))

    def effort(self) -> List[int]:
        return self.solves_used + ([self._solves] if self._solves else [])

    def _start_phase(self, fraction: float):
        if self._solves:
            self.solves_used.append(self._solves)
        self._solves = 0
        if self.solve_budget > 0:
            self._solve_cap = max(1, int(self.solve_budget * fraction))
            self._deadline = time.time() + self.time_budget * fraction * self.HANG_FACTOR
        else:
            self._solve_cap = 0
            self._deadline = time.time() + self.time_budget * fraction

    def _tick(self):
        self._solves += 1
        if self._solve_cap and self._solves > self._solve_cap:
            raise _Budget
        if self._deadline is not None and time.time() > self._deadline:
            if self.solve_budget > 0 and not self.hang_guard_fired:
                self.hang_guard_fired = True
                import sys as _sys
                print(f"[amu] hang guard: {self._solves} solves in "
                      f"{self.time_budget * self.HANG_FACTOR:.0f}+ s", file=_sys.stderr, flush=True)
            raise _Budget

    def _is_max(self, seat: Seat) -> bool:
        return seat in self.max_seats

    def _decl_future(self, hands: Dict[Seat, frozenset], leader: Seat) -> int:
        key = (leader.value, _pbn(hands))
        cached = self._leaf_cache.get(key)
        if cached is not None:
            return cached
        self._tick()
        per_hand = len(hands[leader])
        if per_hand == 0:
            self._leaf_cache[key] = 0
            return 0
        if self._roll_leaf:
            from . import defender_search
            decl_tr = defender_search.rollout_from(
                hands, leader, self.declarer, self.trump_suit, self._vul,
                self.dds, self._roll_cache)
            decl = per_hand - decl_tr
            self._leaf_cache[key] = decl
            return decl
        res = self.dds.solve(self.strain, leader.value, [], [_pbn(hands)],
                             solutions=1)
        toplay_tricks = max((t[0] for t in res.values()), default=0)
        decl = toplay_tricks if leader.is_ns() == self.biq_ns \
            else per_hand - toplay_tricks
        self._leaf_cache[key] = decl
        return decl

    def _defender_card(self, hands: Dict[Seat, frozenset], seat: Seat,
                       leader: Seat, trick52: List[int]) -> int:
        legal = _legal(hands[seat], _suit(trick52[0]) if trick52 else None)
        if len(legal) == 1:
            return legal[0]
        self._tick()
        res = self.dds.solve(self.strain, leader.value, list(trick52),
                             [_pbn(hands)], solutions=1)
        for c52 in res:
            if c52 in legal:
                return c52
        return legal[0]

    def _play_trick(self, group: List[Tuple[int, Dict[Seat, frozenset]]],
                    leader: Seat, decl_tricks: int, depth: int,
                    max_choice: Optional[List[int]] = None) \
            -> Dict[int, float]:
        wtrick: Dict[int, List[Tuple[Seat, int]]] = {w: [] for w, _ in group}
        whands: Dict[int, Dict[Seat, frozenset]] = {
            w: dict(h) for w, h in group}
        forced = list(max_choice) if max_choice else []
        fi = 0
        seat = leader
        for _step in range(4):
            if self._is_max(seat):
                lead_suit = (_suit(wtrick[group[0][0]][0][1])
                             if wtrick[group[0][0]] else None)
                hand0 = whands[group[0][0]][seat]
                cands = _legal(hand0, lead_suit)
                if forced and fi < len(forced):
                    chosen = forced[fi]
                    fi += 1
                    cards_to_try = [chosen]
                elif len(cands) == 1:
                    cards_to_try = [cands[0]]
                else:
                    cards_to_try = _collapse(cands) if _COLLAPSE else cands
                if len(cards_to_try) == 1:
                    c = cards_to_try[0]
                    for w, _ in group:
                        wtrick[w].append((seat, c))
                        whands[w][seat] = whands[w][seat] - {c}
                else:
                    best_val, best_c = None, None
                    for c in cards_to_try:
                        sub = []
                        for w, _ in group:
                            hh = dict(whands[w])
                            hh[seat] = hh[seat] - {c}
                            sub.append((w, hh, wtrick[w] + [(seat, c)]))
                        vals = self._continue_trick(sub, seat.next(), leader,
                                                    decl_tricks, depth)
                        mean = sum(vals.values()) / len(vals)
                        if best_val is None or mean > best_val:
                            best_val, best_c, best_vals = mean, c, vals
                    return best_vals
                seat = seat.next()
            else:
                for w, _ in group:
                    tr = [c for _, c in wtrick[w]]
                    c = self._defender_card(whands[w], seat, leader, tr)
                    wtrick[w].append((seat, c))
                    whands[w][seat] = whands[w][seat] - {c}
                seat = seat.next()
        return self._resolve_and_recurse(group, wtrick, whands, decl_tricks,
                                         depth)

    def _continue_trick(self, partial, seat, leader, decl_tricks, depth):
        wtrick = {w: list(tr) for w, _, tr in partial}
        whands = {w: dict(h) for w, h, _ in partial}
        idx = {w: (w, whands[w]) for w, _, _ in partial}
        order = [(w, whands[w]) for w, _, _ in partial]
        while len(wtrick[order[0][0]]) < 4:
            if self._is_max(seat):
                lead_suit = (_suit(wtrick[order[0][0]][0][1])
                             if wtrick[order[0][0]] else None)
                hand0 = whands[order[0][0]][seat]
                cands = _legal(hand0, lead_suit)
                if len(cands) == 1:
                    c = cands[0]
                    for w, _ in order:
                        wtrick[w].append((seat, c))
                        whands[w][seat] = whands[w][seat] - {c}
                else:
                    best_val, best_vals = None, None
                    for c in (_collapse(cands) if _COLLAPSE else cands):
                        sub = [(w, {**whands[w], seat: whands[w][seat] - {c}},
                                wtrick[w] + [(seat, c)]) for w, _ in order]
                        vals = self._continue_trick(sub, seat.next(), leader,
                                                    decl_tricks, depth)
                        mean = sum(vals.values()) / len(vals)
                        if best_val is None or mean > best_val:
                            best_val, best_vals = mean, vals
                    return best_vals
                seat = seat.next()
            else:
                for w, _ in order:
                    tr = [c for _, c in wtrick[w]]
                    c = self._defender_card(whands[w], seat, leader, tr)
                    wtrick[w].append((seat, c))
                    whands[w][seat] = whands[w][seat] - {c}
                seat = seat.next()
        return self._resolve_and_recurse(order, wtrick, whands, decl_tricks,
                                         depth)

    def _resolve_and_recurse(self, group, wtrick, whands, decl_tricks, depth):
        splits: Dict[Tuple, List[Tuple[int, Dict[Seat, frozenset]]]] = \
            defaultdict(list)
        for w, _ in group:
            obs = tuple(c for s, c in wtrick[w] if not self._is_max(s))
            splits[obs].append((w, whands[w]))
        out: Dict[int, float] = {}
        for _obs, sub in splits.items():
            w0 = sub[0][0]
            winner = _trick_winner(wtrick[w0], self.trump)
            dt = decl_tricks + (1 if winner.is_ns() == self.biq_ns
                                else 0)
            if depth - 1 <= 0 or len(whands[w0][winner]) == 0:
                for w, hh in sub:
                    out[w] = dt + self._decl_future(hh, winner)
            else:
                res = self._play_trick(sub, winner, dt, depth - 1)
                out.update(res)
        return out

    def choose(self, board: BoardState, seat: Seat,
               current_trick_cards: List[Card],
               worlds: List[Dict[Seat, frozenset]],
               tiebreak=None) -> Optional[Card]:
        if seat not in self.max_seats or not worlds:
            return None
        lead_suit = current_trick_cards[0].suit.value if current_trick_cards \
            else None
        my = worlds[0][seat]
        cands = _legal(my, lead_suit)
        if len(cands) <= 1:
            return Card.from_code52(cands[0]) if cands else None
        runs = _runs(cands) if _COLLAPSE else {c: [c] for c in cands}
        if _COLLAPSE:
            cands = list(runs)

        leader = seat
        trick52: List[int] = []
        if current_trick_cards:
            leader = Seat((seat.value - len(current_trick_cards)) % 4)
            trick52 = [c.code52() for c in current_trick_cards]

        group = [(i, dict(w)) for i, w in enumerate(worlds)]
        scored = []
        best_c, best_val = None, None
        if _ORDER and self.depth > 1 and len(cands) > 2:
            self._start_phase(1 / 3)
            quick = {}
            try:
                for c in cands:
                    partial = []
                    for i, w in group:
                        hh = dict(w)
                        hh[seat] = hh[seat] - {c}
                        tr = [(Seat((leader.value + k) % 4), cc)
                              for k, cc in enumerate(trick52)] + [(seat, c)]
                        partial.append((i, hh, tr))
                    v = self._continue_trick(partial, seat.next(), leader, 0, 1)
                    quick[c] = sum(v.values()) / len(v)
            except _Budget:
                pass
            cands = sorted(cands, key=lambda c: -quick.get(c, -1.0))
        self._start_phase(1.0)
        for c in cands:
            partial = []
            for i, w in group:
                hh = dict(w)
                hh[seat] = hh[seat] - {c}
                tr = [(Seat((leader.value + k) % 4), cc)
                      for k, cc in enumerate(trick52)] + [(seat, c)]
                partial.append((i, hh, tr))
            try:
                vals = self._continue_trick(partial, seat.next(), leader, 0,
                                            self.depth)
            except _Budget:
                import os as _os
                if _os.environ.get("BIQ_AMU_DEBUG"):
                    import sys as _sys
                    print(f"[amu] budget hit after {len(scored)}/{len(cands)} cards",
                          file=_sys.stderr, flush=True)
                break
            mean = sum(vals.values()) / len(vals)
            scored.append((c, mean))
            if best_val is None or mean > best_val:
                best_val, best_c = mean, c
        if best_c is None:
            return None
        if self.second_low_margin > 0 and len(trick52) == 1 \
                and trick52[0] % 13 >= 4 and best_c // 13 == trick52[0] // 13 \
                and best_c % 13 <= 1 and best_c + 1 not in my \
                and not (best_c % 13 == 1 and best_c - 1 in my):
            lows = [(c, m) for c, m in scored
                    if c // 13 == best_c // 13 and c % 13 >= 5
                    and m >= best_val - self.second_low_margin]
            if lows:
                top = max(m for _, m in lows)
                ducks = [Card.from_code52(x) for c, m in lows
                         if m >= top - (self.signal_margin or 1e-9)
                         for x in runs.get(c, [c])]
                pick = tiebreak(ducks) if tiebreak is not None and \
                    len(ducks) > 1 else None
                return pick or max(ducks, key=lambda c: c.rank.value)
        if tiebreak is not None and best_val is not None:
            margin = self.signal_margin if self.signal_margin > 0 else 1e-9
            if _SIGNAL_SAME_CLASS:
                led52 = trick52[0] // 13 if trick52 else None

                def _wins(x):
                    if not trick52:
                        return None
                    w = trick52[0]
                    for y in trick52[1:]:
                        if _beats52(y, w, led52, self.trump):
                            w = y
                    return _beats52(x, w, led52, self.trump)

                def _cls(x):
                    return (_wins(x), x % 13 <= 4,
                            x // 13 if not trick52 else None)
                bc = _cls(best_c)
                tied = [Card.from_code52(x) for c, m in scored
                        for x in runs.get(c, [c])
                        if m >= best_val - 1e-9
                        or (m >= best_val - margin and _cls(x) == bc)]
            else:
                tied = [Card.from_code52(x) for c, m in scored
                        if m >= best_val - margin for x in runs.get(c, [c])]
            if len(tied) > 1:
                pick = tiebreak(tied)
                if pick is not None:
                    return pick
        return Card.from_code52(best_c)
