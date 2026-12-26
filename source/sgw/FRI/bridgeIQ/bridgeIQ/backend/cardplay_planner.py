# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from typing import List, Optional, Set
from .models import Card, Hand, Suit, Rank, Seat, BoardState

_RANK_ORDER = [Rank.ACE, Rank.KING, Rank.QUEEN, Rank.JACK,
               Rank.TEN, Rank.NINE, Rank.EIGHT, Rank.SEVEN,
               Rank.SIX, Rank.FIVE, Rank.FOUR, Rank.THREE, Rank.TWO]

_LENGTH_SUIT_MIN = 5


def _partner_of(seat: Seat) -> Seat:
    return Seat((seat + 2) % 4)


def _is_declarer_side(seat: Seat, declarer: Seat) -> bool:
    return seat == declarer or seat == _partner_of(declarer)


def _ranks_in_hand(hand: Hand, suit: Suit) -> Set[Rank]:
    return {c.rank for c in hand.cards if c.suit == suit}


def _played_ranks_in_suit(board: BoardState,
                          current_trick_cards: List[Card],
                          suit: Suit) -> Set[Rank]:
    played = set()
    for c in current_trick_cards:
        if c.suit == suit:
            played.add(c.rank)
    for trick in getattr(board, "tricks", []) or []:
        cards = getattr(trick, "cards", None)
        if not cards:
            continue
        for c in cards:
            if c.suit == suit:
                played.add(c.rank)
    return played


def _opponent_could_hold(rank: Rank, suit: Suit, board: BoardState,
                         seat: Seat, current_trick_cards: List[Card],
                         declarer: Seat) -> bool:
    if rank in _ranks_in_hand(board.hands[seat], suit):
        return False
    if _is_declarer_side(seat, declarer):
        partner = _partner_of(seat)
        if rank in _ranks_in_hand(board.hands[partner], suit):
            return False
    if rank in _played_ranks_in_suit(board, current_trick_cards, suit):
        return False
    return True


def is_boss_card(card: Card, board: BoardState, seat: Seat,
                 current_trick_cards: List[Card],
                 declarer: Seat) -> bool:
    for r in _RANK_ORDER:
        if r.value >= card.rank.value:
            break
        if _opponent_could_hold(r, card.suit, board, seat,
                                current_trick_cards, declarer):
            return False
    return True


def own_side_ranks_in_suit(board: BoardState, seat: Seat,
                           declarer: Seat, suit: Suit) -> List[Rank]:
    own = [c.rank for c in board.hands[seat].cards if c.suit == suit]
    if _is_declarer_side(seat, declarer):
        partner = _partner_of(seat)
        own.extend(c.rank for c in board.hands[partner].cards
                   if c.suit == suit)
    own.sort(key=lambda r: r.value)
    return own


def is_top_of_holding(card: Card, board: BoardState, seat: Seat,
                     declarer: Seat) -> bool:
    ranks = own_side_ranks_in_suit(board, seat, declarer, card.suit)
    if not ranks:
        return False
    midpoint = (len(ranks) + 1) // 2
    return card.rank in ranks[:midpoint]


def should_protect_from_discard(card: Card, board: BoardState, seat: Seat,
                                current_trick_cards: List[Card],
                                declarer: Seat) -> bool:
    if not _is_declarer_side(seat, declarer):
        return False
    if is_boss_card(card, board, seat, current_trick_cards, declarer):
        return True
    if is_top_of_holding(card, board, seat, declarer):
        return True
    return False


def filter_safe_discards(candidates: List[Card], board: BoardState,
                         seat: Seat, current_trick_cards: List[Card],
                         declarer: Seat) -> List[Card]:
    safe = [c for c in candidates
            if not should_protect_from_discard(c, board, seat,
                                               current_trick_cards,
                                               declarer)]
    return safe if safe else candidates
