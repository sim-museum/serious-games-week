# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Optional

from .models import BoardState, Seat, Bid, Suit

_PARTNER_MIN_HCP = {
    ("1", "C"): 12, ("1", "D"): 12, ("1", "H"): 12, ("1", "S"): 12,
    ("1", "N"): 15,
    ("2", "C"): 22,
    ("2", "N"): 20,
    ("3", "N"): 25,
    ("2", "D"): 5, ("2", "H"): 5, ("2", "S"): 5,
    ("3", "C"): 5, ("3", "D"): 5, ("3", "H"): 5, ("3", "S"): 5,
}


def _opening_min_hcp(b: Bid) -> int:
    if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
        return 0
    key = (str(b.level), b.suit.to_char() if b.suit != Suit.NOTRUMP else "N")
    return _PARTNER_MIN_HCP.get(key, 0)


def _seat_at_index(dealer: Seat, idx: int) -> Seat:
    s = dealer
    for _ in range(idx):
        s = s.next()
    return s


def _partner_min_hcp_from_auction(board: BoardState, seat: Seat) -> int:
    partner = seat.partner()
    best = 0
    for i, b in enumerate(board.auction):
        bidder = _seat_at_index(board.dealer, i)
        if bidder != partner:
            continue
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        best = max(best, _opening_min_hcp(b))
        break
    return best


def _auction_shows_slam_try(board: BoardState, seat: Seat) -> bool:
    me = seat
    partner = seat.partner()
    for i, b in enumerate(board.auction):
        bidder = _seat_at_index(board.dealer, i)
        if bidder not in (me, partner):
            continue
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.level == 4 and b.suit == Suit.NOTRUMP:
            return True
        if b.level == 4 and b.suit == Suit.CLUBS:
            prev_partner_nt = any(
                pb.suit == Suit.NOTRUMP
                for pj, pb in enumerate(board.auction[:i])
                if _seat_at_index(board.dealer, pj) == partner
                and not pb.is_pass
            )
            if prev_partner_nt:
                return True
        if b.level >= 5 and b.suit is not None and b.suit != Suit.NOTRUMP:
            return True
    return False


def _last_real_level(board: BoardState) -> int:
    for b in reversed(board.auction):
        if not (b.is_pass or b.is_double or b.is_redouble):
            return b.level
    return 0


def has_slam_opportunity(board: BoardState, seat: Seat) -> bool:
    if board is None or seat is None:
        return False
    if not board.auction:
        return False
    if _last_real_level(board) >= 6:
        return False
    hand = board.hands.get(seat)
    if hand is None or not hand.cards:
        return False

    if _auction_shows_slam_try(board, seat):
        return True

    own_hcp = hand.hcp()
    partner_min = _partner_min_hcp_from_auction(board, seat)
    combined_min = own_hcp + partner_min

    if combined_min >= 30 and own_hcp >= 11:
        return True

    suit_lens = {s: 0 for s in (Suit.SPADES, Suit.HEARTS,
                                Suit.DIAMONDS, Suit.CLUBS)}
    for c in hand.cards:
        suit_lens[c.suit] += 1
    has_6_card_suit = any(n >= 6 for n in suit_lens.values())
    dist = tuple(sorted(suit_lens.values(), reverse=True))
    is_balanced = dist in ((4, 3, 3, 3), (4, 4, 3, 2), (5, 3, 3, 2))
    if partner_min >= 12:
        if own_hcp >= 17 and has_6_card_suit:
            return True
        if own_hcp >= 19 and is_balanced:
            return True

    return False
