# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
import os
from typing import List, Optional

from .models import Seat, Suit, Rank, Card, BoardState

_HONOUR = 3

_UDCA = os.environ.get("BIQ_SIGNAL_UDCA", "0") == "1"

_ENABLED = os.environ.get("BIQ_SIGNALLING", "1") == "1"


def set_convention(udca: bool) -> None:
    global _UDCA
    _UDCA = bool(udca)


def is_udca() -> bool:
    return _UDCA


def set_enabled(enabled: bool) -> None:
    global _ENABLED
    _ENABLED = bool(enabled)


def is_enabled() -> bool:
    return _ENABLED


def lowest_card(cands: List[Card]) -> Card:
    by: dict = {}
    for c in cands:
        by.setdefault(c.suit, []).append(c)
    suit = max(by, key=lambda s: (len(by[s]), -s.value))
    return max(by[suit], key=lambda c: c.rank.value)


def _winner_seat(trick: List[Card], leader: Seat, trump: Optional[Suit]) -> Seat:
    wi, wc, lead = 0, trick[0], trick[0].suit
    for i, c in enumerate(trick[1:], 1):
        c_t = trump is not None and c.suit == trump
        w_t = trump is not None and wc.suit == trump
        if c_t and not w_t:
            wi, wc = i, c
        elif c_t and w_t and c.rank.value < wc.rank.value:
            wi, wc = i, c
        elif not c_t and not w_t and c.suit == lead \
                and c.rank.value < wc.rank.value:
            wi, wc = i, c
    return Seat((leader.value + wi) % 4)

_SAFE = os.environ.get("BIQ_SIGNAL_SAFE", "1") == "1"


def _hl(cands: List[Card], high: bool) -> Card:
    spots = [c for c in cands if c.rank.value > _HONOUR + 1]
    if not spots:
        if _SAFE:
            return max(cands, key=lambda c: c.rank.value)
        spots = list(cands)
    spots = sorted(spots, key=lambda c: c.rank.value)
    return spots[0] if high else spots[-1]


def _like_suit(suit_cards: List[Card], trump: Optional[Suit]) -> bool:
    if any(c.rank.value <= _HONOUR for c in suit_cards):
        return True
    return trump is not None and len(suit_cards) == 2


def _discard_signal(cands: List[Card], board: BoardState, seat: Seat,
                    trump: Optional[Suit]) -> Card:
    by: dict = {}
    for c in cands:
        by.setdefault(c.suit, []).append(c)
    def honourless(s):
        return not any(c.rank.value <= _HONOUR
                       for c in board.hands[seat].cards if c.suit == s)
    suits = sorted(by, key=lambda s: (not honourless(s), -len(by[s]), s.value))
    suit = suits[0]
    group = sorted(by[suit], key=lambda c: c.rank.value)
    others = sorted((s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                 Suit.CLUBS) if s != suit and s != trump),
                    key=lambda s: s.value)
    if len(others) >= 2:
        hi_like = _like_suit([c for c in board.hands[seat].cards
                              if c.suit == others[0]], trump)
        lo_like = _like_suit([c for c in board.hands[seat].cards
                              if c.suit == others[1]], trump)
        if hi_like and not lo_like:
            return group[0]
        if lo_like and not hi_like:
            return group[-1]
    return group[-1]

_SELECTIVE = os.environ.get("BIQ_SIGNAL_SELECTIVE", "1") == "1"
_COMMON_VIEW = os.environ.get("BIQ_SIGNAL_COMMON_VIEW", "1") == "1"


def attitude_like(lead_rank: Optional[int], ranks: List[int],
                  trump_contract: bool) -> bool:
    if trump_contract and len(ranks) == 2 and not (_COMMON_VIEW and _SELECTIVE):
        return True
    if not _SELECTIVE or lead_rank is None:
        return any(r <= _HONOUR for r in ranks)
    if lead_rank == 0:
        return 1 in ranks
    if lead_rank == 1:
        if _COMMON_VIEW and 3 in ranks and len(ranks) <= 3:
            return True
        return 0 in ranks or 2 in ranks
    if lead_rank <= 4:
        return any(r < lead_rank and r <= 2 for r in ranks)
    return any(r <= 2 for r in ranks)


def count_wanted(hidden_ak: int) -> bool:
    return not _SELECTIVE or hidden_ak > 0


def _hidden_ak(board: BoardState, seat: Seat, trick: List[Card],
               declarer: Seat, led: Suit) -> int:
    seen = set() if _COMMON_VIEW else {c.rank.value for c in board.hands[seat].cards if c.suit == led}
    dummy = declarer.partner()
    if dummy != seat and board.hands.get(dummy) is not None:
        seen |= {c.rank.value for c in board.hands[dummy].cards if c.suit == led}
    for t in board.tricks:
        seen |= {c.rank.value for c in t.cards if c.suit == led}
    seen |= {c.rank.value for c in trick if c.suit == led}
    return sum(1 for r in (0, 1) if r not in seen)


def choose_signal_card(cands: List[Card], board: BoardState, seat: Seat,
                       trick: List[Card], declarer: Seat,
                       trump: Optional[Suit]) -> Card:
    if len(cands) <= 1:
        return cands[0]
    if not _ENABLED:
        return lowest_card(cands)
    pos = len(trick)
    if pos == 0 or len({c.suit for c in cands}) > 1:
        return _discard_signal(cands, board, seat, trump)
    led = trick[0].suit
    leader = Seat((seat.value - pos) % 4)
    winner = _winner_seat(trick, leader, trump)
    suit_cards = [c for c in board.hands[seat].cards if c.suit == led]
    if _SELECTIVE:
        if any(t.cards and t.cards[0].suit == led for t in board.tricks):
            return _hl(cands, high=False)
        if leader.is_ns() == seat.is_ns():
            like = attitude_like(trick[0].rank.value,
                                 [c.rank.value for c in suit_cards],
                                 trump is not None)
            return _hl(cands, high=(like != _UDCA))
        if not count_wanted(_hidden_ak(board, seat, trick, declarer, led)):
            return _hl(cands, high=False)
        even = (len(suit_cards) % 2 == 0)
        high = even != _UDCA
        if _COMMON_VIEW and high and pos < 3:
            keep9 = [c for c in cands if c.rank.value != 5]
            if keep9 and any(c.rank.value > _HONOUR + 1 for c in keep9):
                return _hl(keep9, high=True)
        return _hl(cands, high=high)
    partner_context = leader.is_ns() == seat.is_ns() \
        or winner.is_ns() == seat.is_ns()
    if partner_context:
        like = _like_suit(suit_cards, trump)
        return _hl(cands, high=(like != _UDCA))
    even = (len(suit_cards) % 2 == 0)
    return _hl(cands, high=(even != _UDCA))
