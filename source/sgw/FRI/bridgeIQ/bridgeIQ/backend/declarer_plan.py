# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
from typing import List, Optional

from .models import Seat, Suit, Card, BoardState
from .cardplay_planner import is_boss_card


def _suit_len(hand_cards: List[Card], suit: Suit) -> int:
    return sum(1 for c in hand_cards if c.suit == suit)


def plan_lead(board: BoardState, seat: Seat,
              declarer: Seat, trump: Optional[Suit]) -> Optional[Card]:
    if seat.is_ns() != declarer.is_ns():
        return None
    dummy = declarer.partner()
    other = declarer if seat == dummy else dummy
    if other not in board.hands:
        return None
    mine = board.hands[seat].cards
    pard = board.hands[other].cards
    if any(is_boss_card(c, board, seat, [], declarer) for c in mine):
        return None
    pard_bosses = [c for c in pard
                   if is_boss_card(c, board, other, [], declarer)]
    if not pard_bosses:
        return None
    for c in sorted(pard_bosses, key=lambda c: -_suit_len(pard, c.suit)):
        if c.suit == trump:
            continue
        mine_in = [x for x in mine if x.suit == c.suit]
        if mine_in:
            return min(mine_in, key=lambda x: -x.rank.value)
    return None
