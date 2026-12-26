# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
import time
from typing import Dict, List, Optional

from .models import Seat, Suit, Card, Hand, BoardState, Trick
from .dds import DDSolver
from .declarer_search import _c52, _winner, _sample_defenders

_ALL = (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)
_RANKS = "AKQJT98765432"


def _strain_i(trump: Optional[Suit]) -> int:
    return 5 if trump is None else trump.value + 1


def _pbn(hands: Dict[Seat, List[Card]]) -> str:
    order = [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]

    def one(cards):
        by = [[], [], [], []]
        for c in cards:
            by[c.suit.value].append(c.rank.value)
        return ".".join("".join(_RANKS[r] for r in sorted(s)) for s in by)
    return "N:" + " ".join(one(hands[s]) for s in order)


def _dd_card(dds: DDSolver, strain_i: int, hands: Dict[Seat, List[Card]],
             seat: Seat, leader: Seat, trick_cards: List[Card],
             cache: dict) -> Card:
    lead_suit = trick_cards[0].suit if trick_cards else None
    in_suit = [c for c in hands[seat] if lead_suit is not None
               and c.suit == lead_suit]
    legal = in_suit if in_suit else list(hands[seat])
    if len(legal) == 1:
        return legal[0]
    trick52 = tuple(_c52(c) for c in trick_cards)
    pbn = _pbn(hands)
    key = (leader.value, trick52, pbn)
    best = cache.get(key)
    if best is None:
        res = dds.solve(strain_i, leader.value, list(trick52), [pbn],
                        solutions=1)
        best = list(res.keys())
        cache[key] = best
    legal52 = {_c52(c): c for c in legal}
    for c52 in best:
        if c52 in legal52:
            return legal52[c52]
    return legal[0]


def _rollout(board: BoardState, seat: Seat, current_trick: List[Card],
             declarer: Seat, trump: Optional[Suit],
             world_hands: Dict[Seat, List[Card]], candidate: Card,
             dds: DDSolver, strain_i: int, cache: dict) -> int:
    from . import nopeek
    decl_ns = declarer.is_ns()
    opp = {declarer, declarer.partner()}
    hands = {s: Hand(cards=list(world_hands[s])) for s in _ALL}
    rb = BoardState(board_number=1, dealer=declarer,
                    vulnerability=board.vulnerability, hands=hands,
                    auction=list(board.auction), contract=board.contract,
                    tricks=[Trick(cards=list(t.cards), leader=t.leader,
                                  winner=t.winner) for t in board.tricks])
    dt = sum(1 for t in rb.tricks if t.winner and t.winner.is_ns() == decl_ns)

    leader = Seat((seat.value - len(current_trick)) % 4) if current_trick \
        else seat
    trick = list(current_trick) + [candidate]
    rb.hands[seat].cards = [c for c in rb.hands[seat].cards
                            if not (c.suit == candidate.suit
                                    and c.rank == candidate.rank)]
    cur = seat.next()
    while True:
        rb.current_trick = Trick(cards=list(trick), leader=leader)
        while len(trick) < 4:
            if cur in opp:
                hd = {s: rb.hands[s].cards for s in _ALL}
                card = _dd_card(dds, strain_i, hd, cur, leader, trick, cache)
            else:
                card = nopeek.decide(rb, cur, list(trick), search=False)
            rb.hands[cur].cards = [c for c in rb.hands[cur].cards
                                   if not (c.suit == card.suit
                                           and c.rank == card.rank)]
            trick.append(card)
            cur = cur.next()
        w = _winner(trick, leader, trump)
        rb.tricks.append(Trick(cards=list(trick), leader=leader, winner=w))
        rb.current_trick = None
        dt += (w.is_ns() == decl_ns)
        if not any(rb.hands[s].cards for s in _ALL):
            break
        leader = cur = w
        trick = []
    return dt


def rollout_from(hands52: Dict[Seat, frozenset], leader: Seat, declarer: Seat,
                 trump: Optional[Suit], vul, dds: DDSolver, cache: dict) -> int:
    from . import nopeek
    from .models import Contract
    decl_ns = declarer.is_ns()
    opp = {declarer, declarer.partner()}
    hands = {s: Hand(cards=[Card.from_code52(x) for x in hands52[s]])
             for s in _ALL}
    in_hand = set()
    for s in _ALL:
        in_hand |= set(hands52[s])
    played = [Card.from_code52(x) for x in range(52) if x not in in_hand]
    placeholder = [Trick(cards=played[i:i + 4], leader=Seat.NORTH,
                         winner=_winner(played[i:i + 4], Seat.NORTH, trump))
                   for i in range(0, len(played) - 3, 4)]
    rb = BoardState(board_number=1, dealer=declarer, vulnerability=vul,
                    hands=hands, auction=[],
                    contract=Contract(level=1, suit=(trump or Suit.NOTRUMP),
                                      declarer=declarer),
                    tricks=placeholder)
    strain_i = _strain_i(trump)
    dt = 0
    cur, trick = leader, []
    while any(rb.hands[s].cards for s in _ALL):
        rb.current_trick = Trick(cards=list(trick), leader=leader)
        while len(trick) < 4:
            if cur in opp:
                hd = {s: rb.hands[s].cards for s in _ALL}
                card = _dd_card(dds, strain_i, hd, cur, leader, trick, cache)
            else:
                card = nopeek.decide(rb, cur, list(trick), search=False)
            rb.hands[cur].cards = [c for c in rb.hands[cur].cards
                                   if not (c.suit == card.suit
                                           and c.rank == card.rank)]
            trick.append(card)
            cur = cur.next()
        w = _winner(trick, leader, trump)
        rb.tricks.append(Trick(cards=list(trick), leader=leader, winner=w))
        rb.current_trick = None
        dt += (w.is_ns() == decl_ns)
        leader = cur = w
        trick = []
    return dt


def best_defense(board: BoardState, seat: Seat, current_trick: List[Card],
                 declarer: Seat, trump: Optional[Suit], legal: List[Card],
                 dds: DDSolver, samples: int = 6,
                 time_budget: float = 5.0) -> Optional[Card]:
    dummy = declarer.partner()
    smp, hidden = _sample_defenders(board, seat, current_trick, declarer,
                                    samples, known_seats={seat, dummy})
    if not smp:
        return None
    strain_i = _strain_i(trump)
    cache: dict = {}
    deadline = time.time() + time_budget
    worlds = []
    for a in smp:
        w = {}
        for s in _ALL:
            if s in hidden:
                w[s] = [Card.from_code52(x) for x in a[s]]
            else:
                w[s] = list(board.hands[s].cards)
        worlds.append(w)

    best_c, best_v = None, None
    for cand in legal:
        if best_c is not None and time.time() > deadline:
            break
        total = 0
        for w in worlds:
            total += _rollout(board, seat, current_trick, declarer, trump,
                              w, cand, dds, strain_i, cache)
        avg = total / len(worlds)
        if best_v is None or avg < best_v:
            best_v, best_c = avg, cand
    return best_c
