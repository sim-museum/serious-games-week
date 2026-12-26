# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Tuple

from .models import Card, Hand, Rank, Seat, Suit

_CACHE: Dict[tuple, Optional[tuple]] = {}


def position(original_hands: Dict[Seat, Hand], tricks: List, step: int):
    remaining = {s: {c.suit.value * 13 + c.rank.value for c in (original_hands.get(s) or Hand([])).cards}
                 for s in Seat}
    if any(len(v) != 13 for v in remaining.values()):
        return None
    won = {True: 0, False: 0}
    left = step
    for t in tricks:
        n = len(t.cards)
        if left >= n == 4:
            for i, c in enumerate(t.cards):
                remaining[Seat((t.leader.value + i) % 4)].discard(c.suit.value * 13 + c.rank.value)
            if t.winner is None:
                return None
            won[t.winner.is_ns()] += 1
            left -= n
            continue
        cur = t.cards[:left]
        for i, c in enumerate(cur):
            remaining[Seat((t.leader.value + i) % 4)].discard(c.suit.value * 13 + c.rank.value)
        to_play = Seat((t.leader.value + len(cur)) % 4)
        if not remaining[to_play]:
            return None
        return remaining, t.leader, [c.suit.value * 13 + c.rank.value for c in cur], to_play, won
    return None


def _pbn(remaining) -> str:
    ranks = "AKQJT98765432"
    parts = []
    for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        by = [[], [], [], []]
        for c in remaining[s]:
            by[c // 13].append(c % 13)
        parts.append(".".join("".join(ranks[r] for r in sorted(x)) for x in by))
    return "N:" + " ".join(parts)


def card_tricks(original_hands: Dict[Seat, Hand], tricks: List, step: int,
                trump: Optional[Suit]) -> Optional[Tuple[Seat, Dict[Tuple[Suit, Rank], int]]]:
    pos = position(original_hands, tricks, step)
    if pos is None:
        return None
    remaining, leader, cur, to_play, won = pos
    pbn = _pbn(remaining)
    strain = 5 if (trump is None or trump == Suit.NOTRUMP) else trump.value + 1
    key = (pbn, strain, leader.value, tuple(cur))
    if key not in _CACHE:
        from .dds import DDSolver
        try:
            res = DDSolver().solve(strain, leader.value, cur, [pbn], solutions=3)
        except Exception:
            res = {}
        _CACHE[key] = tuple((c, v[0]) for c, v in res.items() if v)
    side = to_play.is_ns()
    out = {(Suit(c // 13), Rank(c % 13)): won[side] + f for c, f in _CACHE[key]}
    return (to_play, out) if out else None


def declarer_dd(original_hands, tricks, step, trump, declarer: Seat) -> Optional[int]:
    got = card_tricks(original_hands, tricks, step, trump)
    if not got:
        return None
    to_play, tr = got
    best = max(tr.values())
    return best if to_play.is_ns() == declarer.is_ns() else 13 - best


def tricks_lost(original_hands: Dict[Seat, Hand], tricks: List, trump: Optional[Suit]) -> List[dict]:
    out = []
    step = 0
    for t_i, t in enumerate(tricks, 1):
        for c in t.cards:
            got = card_tricks(original_hands, tricks, step, trump)
            if got:
                seat, tr = got
                v = tr.get((c.suit, c.rank))
                top = max(tr.values())
                if v is not None and top > v:
                    best = sorted((Card(s, r) for (s, r), n in tr.items() if n == top),
                                  key=lambda b: (b.suit.value, b.rank.value))
                    out.append({"trick": t_i, "seat": seat, "card": c, "lost": top - v,
                                "step": step, "best": best})
            step += 1
    return out


def dd_line(original_hands: Dict[Seat, Hand], tricks: List, step: int, trump: Optional[Suit],
            card: Card, extra_tricks: int = 2) -> List[dict]:
    from .models import Trick
    synth: List = []
    left = step
    for t in tricks:
        if left <= 0:
            break
        nt = Trick(leader=t.leader)
        for c in t.cards[:left]:
            nt.add_card(c, trump)
        left -= len(nt.cards)
        synth.append(nt)
    if left > 0:
        return []
    if not synth:
        if not tricks:
            return []
        synth.append(Trick(leader=tricks[0].leader))
    elif len(synth[-1].cards) == 4:
        if synth[-1].winner is None:
            return []
        synth.append(Trick(leader=synth[-1].winner))
    out: List[dict] = []
    last_trick = len(synth) + extra_tricks
    cur = step
    nxt = card
    while True:
        t = synth[-1]
        seat = Seat((t.leader.value + len(t.cards)) % 4)
        t.add_card(nxt, trump)
        cur += 1
        out.append({"trick": len(synth), "seat": seat, "card": nxt,
                    "won_by": t.winner if len(t.cards) == 4 else None})
        if len(t.cards) == 4:
            if len(synth) >= min(last_trick, 13) or t.winner is None:
                break
            synth.append(Trick(leader=t.winner))
        got = card_tricks(original_hands, synth, cur, trump)
        if not got:
            break
        _, tr = got
        top = max(tr.values())
        s_, r_ = max((k for k, v in tr.items() if v == top), key=lambda k: (k[1].value, k[0].value))
        nxt = Card(s_, r_)
    return out


def hands_text(original_hands: Dict[Seat, Hand], tricks: List, step: int) -> str:
    pos = position(original_hands, tricks, step)
    if pos is None:
        return ""
    remaining = pos[0]
    ranks = "AKQJT98765432"
    out = []
    for seat in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        suits = []
        for su, ch in ((0, "S"), (1, "H"), (2, "D"), (3, "C")):
            rs = sorted(c % 13 for c in remaining[seat] if c // 13 == su)
            suits.append(f"{ch} " + ("".join(ranks[r] for r in rs) or "-"))
        out.append(f"{seat.to_char()}: " + " ".join(suits))
    return " | ".join(out)


def line_text(line: List[dict]) -> str:
    parts, cur, cards = [], None, []
    for d in line:
        if d["trick"] != cur:
            if cards:
                parts.append(f"trick {cur}: " + ", ".join(cards))
            cur, cards = d["trick"], []
        cards.append(f"{d['seat'].to_char()} {d['card'].to_str()}")
        if d["won_by"] is not None:
            cards[-1] += f" ({d['won_by'].to_char()} wins)"
    if cards:
        parts.append(f"trick {cur}: " + ", ".join(cards))
    return "; ".join(parts)


def lost_keys(lost: List[dict]) -> set:
    return {(d["seat"], d["card"].suit, d["card"].rank) for d in lost}
