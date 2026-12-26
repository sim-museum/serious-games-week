# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
from typing import Iterable, List, Optional, Sequence, Set, Tuple

from .models import Seat

Play = Tuple[Seat, int, Optional[bool]]
HONOUR_MAX = 4


def plays_so_far(board, trick: Optional[Sequence] = None, seat: Optional[Seat] = None) -> List[Play]:
    out: List[Play] = []
    tricks = [(t.leader, list(t.cards)) for t in board.tricks if t.cards]
    cur = getattr(board, "current_trick", None)
    if trick:
        lead = Seat((seat.value - len(trick)) % 4) if seat is not None else cur.leader
        tricks.append((lead, list(trick)))
    elif cur is not None and getattr(cur, "cards", None):
        tricks.append((cur.leader, list(cur.cards)))
    for leader, cards in tricks:
        for i, c in enumerate(cards):
            out.append((Seat((leader.value + i) % 4), c.suit.value * 13 + c.rank.value,
                        None if i == 0 else c.suit == cards[0].suit))
    return out


def equivalents(card: int, holding: Set[int], gone: Set[int]) -> int:
    su, r = card // 13, card % 13
    n = 1
    for step in (-1, 1):
        k = r + step
        while 0 <= k < 13:
            c = su * 13 + k
            if c in holding:
                n += 1
            elif c not in gone:
                break
            k += step
    return n


def restricted_choice(plays: Iterable[Play], seat: Seat, remaining: Set[int]) -> Tuple[float, list]:
    plays = list(plays)
    hold = set(remaining) | {c for who, c, _ in plays if who == seat}
    gone: Set[int] = set()
    w, notes = 1.0, []
    for who, c, followed in plays:
        if who == seat:
            if followed and c % 13 <= HONOUR_MAX:
                n = equivalents(c, hold, gone)
                if n > 1:
                    w /= n
                    notes.append((c, n))
            hold.discard(c)
        gone.add(c)
    return w, notes


HONOUR_DISCARD_MISS = float(os.environ.get("BIQ_PLAY_HDISC_MISS", "0.5"))

def honour_discard(plays: Iterable[Play], seat: Seat, remaining: Set[int]) -> Tuple[float, list]:
    plays = list(plays)
    hold = set(remaining) | {c for who, c, _ in plays if who == seat}
    w, notes = 1.0, []
    for who, c, followed in plays:
        if who != seat:
            continue
        hold.discard(c)
        if followed is False and 1 <= c % 13 <= HONOUR_MAX and (c - 1) in hold:
            w *= HONOUR_DISCARD_MISS
            notes.append((c, c - 1))
    return w, notes


def last_play_note(plays: Sequence[Play], hidden: Iterable[Seat]) -> Optional[str]:
    hidden = set(hidden)
    for who, c, followed in reversed(list(plays)):
        if who not in hidden:
            continue
        name = "AKQJT98765432"[c % 13]
        if followed and c % 13 <= HONOUR_MAX:
            return (f"{who.name.title()} followed with the {name}: if it also holds the card next to"
                    f" it, it had a choice (restricted choice), so it is less likely to hold it")
        if followed is False:
            return f"{who.name.title()} discarded the {name} (out of the suit led)"
    return None


LEAD_CARD_MISS = 0.3
LEAD_SUIT_MISS = 0.6


def lead_factor(board, leader_original: Set[int], misses: Optional[Tuple[float, float]] = None) -> float:
    if not board.tricks or not board.tricks[0].cards or board.contract is None:
        return 1.0
    from .models import Card, Hand, Rank, Suit
    from . import native_lead
    lead = board.tricks[0].cards[0]
    try:
        hand = Hand(cards=[Card(Suit(c // 13), Rank(c % 13)) for c in sorted(leader_original)])
        dec = native_lead.select_opening_lead(hand, board.contract, list(board.auction or []),
                                              board.dealer, board.tricks[0].leader,
                                              board.vulnerability)
    except Exception:
        return 1.0
    card_miss, suit_miss = misses if misses else (LEAD_CARD_MISS, LEAD_SUIT_MISS)
    if dec.card.suit != lead.suit:
        return suit_miss
    return 1.0 if dec.card.rank == lead.rank else card_miss

THIRD_LOW_MISS = float(os.environ.get("BIQ_PLAY_THIRD_LOW_MISS", "0.3"))
FOURTH_WIN_MISS = float(os.environ.get("BIQ_PLAY_FOURTH_WIN_MISS", "0.3"))


def tricks_so_far(board, trick: Optional[Sequence] = None, seat: Optional[Seat] = None):
    out = [(t.leader, [c.suit.value * 13 + c.rank.value for c in t.cards]) for t in board.tricks if t.cards]
    cur = getattr(board, "current_trick", None)
    if trick:
        lead = Seat((seat.value - len(trick)) % 4) if seat is not None else cur.leader
        out.append((lead, [c.suit.value * 13 + c.rank.value for c in trick]))
    elif cur is not None and getattr(cur, "cards", None):
        out.append((cur.leader, [c.suit.value * 13 + c.rank.value for c in cur.cards]))
    return out


def _beats(a: int, b: int, trump: Optional[int]) -> bool:
    if a // 13 == b // 13:
        return a % 13 < b % 13
    return trump is not None and a // 13 == trump


def _winner_idx(cards: List[int], trump: Optional[int]) -> int:
    w = 0
    for i in range(1, len(cards)):
        if _beats(cards[i], cards[w], trump):
            w = i
    return w


def third_hand_low(tricks, seat: Seat, remaining: Set[int], trump: Optional[int] = None) -> Tuple[float, list]:
    played = [c for leader, cards in tricks for i, c in enumerate(cards) if Seat((leader.value + i) % 4) == seat]
    hold = set(remaining) | set(played)
    w, notes = 1.0, []
    for leader, cards in tricks:
        for i, c in enumerate(cards):
            who = Seat((leader.value + i) % 4)
            if (who == seat and i == 2 and leader == seat.partner() and c // 13 == cards[0] // 13
                    and c % 13 <= HONOUR_MAX and _beats(c, cards[_winner_idx(cards[:2], trump)], trump)
                    and c % 13 < 12 and (c + 1) in hold):
                w *= THIRD_LOW_MISS
                notes.append((c, c + 1))
            if who == seat:
                hold.discard(c)
    return w, notes


def fourth_hand_wins(tricks, seat: Seat, remaining: Set[int], trump: Optional[int] = None) -> Tuple[float, list]:
    played = [c for leader, cards in tricks for i, c in enumerate(cards) if Seat((leader.value + i) % 4) == seat]
    hold = set(remaining) | set(played)
    w, notes = 1.0, []
    for leader, cards in tricks:
        for i, c in enumerate(cards):
            who = Seat((leader.value + i) % 4)
            if who == seat and i == 3 and c // 13 == cards[0] // 13:
                wi = _winner_idx(cards[:3], trump)
                winner_seat = Seat((leader.value + wi) % 4)
                if winner_seat != seat.partner() and not _beats(c, cards[wi], trump):
                    if any(x // 13 == c // 13 and x != c and _beats(x, cards[wi], trump) for x in hold):
                        w *= FOURTH_WIN_MISS
                        notes.append((c, cards[wi]))
            if who == seat:
                hold.discard(c)
    return w, notes


def readings(board, hidden: Iterable[Seat], last: int = 4) -> List[str]:
    hidden = set(hidden)
    names = "AKQJT98765432"
    out: List[str] = []
    for leader, cards in tricks_so_far(board):
        for i, c in enumerate(cards):
            who = Seat((leader.value + i) % 4)
            if who not in hidden:
                continue
            nm = names[c % 13] + "SHDC"[c // 13]
            follows = i > 0 and c // 13 == cards[0] // 13
            if i > 0 and not follows:
                if 1 <= c % 13 <= HONOUR_MAX:
                    out.append(f"{who.name.title()} discarded the {nm}: probably not holding the "
                               f"{names[c % 13 - 1]}{'SHDC'[c // 13]} too")
                continue
            if i == 2 and leader == who.partner() and c % 13 <= HONOUR_MAX and c % 13 < 12 \
                    and _beats(c, cards[_winner_idx(cards[:2], None)], None):
                out.append(f"{who.name.title()} played the {nm} third hand: with the "
                           f"{names[c % 13 + 1]}{'SHDC'[c // 13]} too it would usually play that (lower of touching cards)")
            elif follows and c % 13 <= HONOUR_MAX:
                out.append(f"{who.name.title()} followed with the {nm}: if it also held the next card it had a "
                           f"choice (restricted choice), so it is less likely to hold it")
            if i == 3 and follows and len(cards) == 4:
                wi = _winner_idx(cards[:3], None)
                if Seat((leader.value + wi) % 4) != who.partner() and not _beats(c, cards[wi], None):
                    out.append(f"{who.name.title()} let {names[cards[wi] % 13]}{'SHDC'[cards[wi] // 13]} win "
                               f"in fourth seat: it probably has no higher card in the suit")
    return list(reversed(out))[:last]
