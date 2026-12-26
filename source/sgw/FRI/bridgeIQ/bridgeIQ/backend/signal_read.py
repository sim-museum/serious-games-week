# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
from typing import Dict, List, Optional

from .models import Seat, Suit, Card, BoardState

_HONOUR = 3


def _c52(c: Card) -> int:
    return c.suit.value * 13 + c.rank.value


def _suit_i(c52: int) -> int:
    return c52 // 13


def _rank_i(c52: int) -> int:
    return c52 % 13


def _winner_pos(cards: List[Card], trump: Optional[Suit]) -> int:
    wi, wc, lead = 0, cards[0], cards[0].suit
    for i, c in enumerate(cards[1:], 1):
        c_t = trump is not None and c.suit == trump
        w_t = trump is not None and wc.suit == trump
        if c_t and not w_t:
            wi, wc = i, c
        elif c_t and w_t and c.rank.value < wc.rank.value:
            wi, wc = i, c
        elif not c_t and not w_t and c.suit == lead \
                and c.rank.value < wc.rank.value:
            wi, wc = i, c
    return wi


def read(board: BoardState, seat: Seat, declarer: Seat,
         trump: Optional[Suit]) -> List[dict]:
    partner = seat.partner()
    pplayed: Dict[int, int] = {}
    rows = []
    for i, t in enumerate(board.tricks):
        if not t.cards or len(t.cards) < 4:
            continue
        ppos = (partner.value - t.leader.value) % 4
        pcard = t.cards[ppos]
        pplayed[i] = _c52(pcard)
        rows.append((i, t, pcard))
    out = []
    for i, t, pcard in rows:
        led = t.cards[0].suit
        if pcard.suit != led:
            continue
        if pcard.rank.value <= _HONOUR:
            continue
        if _winner_pos(t.cards, trump) == (partner.value - t.leader.value) % 4:
            continue
        attitude = t.leader.is_ns() == seat.is_ns()
        from . import signals as _signals
        if _signals._SELECTIVE and any(
                tt.cards and tt.cards[0].suit == led for tt in board.tricks[:i]):
            continue
        later = {j: c for j, c in pplayed.items() if j >= i}
        ppos = (partner.value - t.leader.value) % 4
        before = [_c52(c) for c in t.cards[:ppos]]
        seen = {_c52(c) for tt in board.tricks[:i] for c in tt.cards} | set(before)
        dummy = declarer.partner()
        dh = getattr(board, "hands", None) or {}
        if dummy != partner and dh.get(dummy) is not None:
            seen |= {_c52(c) for c in dh[dummy].cards}
            for tt in board.tricks[i:]:
                if tt.cards and len(tt.cards) == 4:
                    seen.add(_c52(tt.cards[(dummy.value - tt.leader.value) % 4]))
            dummy_known = True
        else:
            dummy_known = False
        out.append({"trick": i, "suit": led.value, "attitude": attitude,
                    "card52": _c52(pcard), "played": later, "before": before,
                    "trump": None if trump is None else trump.value,
                    "lead": _c52(t.cards[0]), "seen": seen,
                    "dummy_known": dummy_known})
    return out


def _could_win(rec: dict, in_suit: list) -> bool:
    led, tr = rec["suit"], rec["trump"]
    before = rec["before"]
    if tr is not None and led != tr and any(_suit_i(c) == tr for c in before):
        return False
    best = min((_rank_i(c) for c in before if _suit_i(c) == led), default=99)
    return any(_rank_i(c) < best for c in in_suit)


def _convention_card(rec: dict, hand_at_trick: set) -> Optional[int]:
    suit = rec["suit"]
    in_suit = [c for c in hand_at_trick if _suit_i(c) == suit]
    if _could_win(rec, in_suit):
        return None
    spots = [c for c in in_suit if _rank_i(c) > _HONOUR + 1] or in_suit
    if len(spots) < 2:
        return None
    from . import signals
    udca = signals.is_udca()
    if rec["attitude"]:
        lead = rec.get("lead")
        like = signals.attitude_like(
            None if lead is None else _rank_i(lead),
            [_rank_i(c) for c in in_suit], rec["trump"] is not None)
        high = (like != udca)
    else:
        if signals._SELECTIVE and rec.get("dummy_known"):
            seen = rec["seen"] if signals._COMMON_VIEW else rec["seen"] | set(hand_at_trick)
            hidden = sum(1 for r in (0, 1) if suit * 13 + r not in seen)
            if not signals.count_wanted(hidden):
                return sorted(spots, key=_rank_i)[-1]
        high = ((len(in_suit) % 2 == 0) != udca)
        if signals._COMMON_VIEW and high and len(rec.get("before", [])) < 3 \
                and any(_rank_i(c) != 5 for c in spots):
            spots = [c for c in spots if _rank_i(c) != 5]
    spots = sorted(spots, key=_rank_i)
    return spots[0] if high else spots[-1]


def is_clear_spot(rec: dict, hand_at_trick: set) -> bool:
    suit = rec["suit"]
    in_suit = [c for c in hand_at_trick if _suit_i(c) == suit]
    spots = [c for c in in_suit if _rank_i(c) > _HONOUR + 1] or in_suit
    if rec["card52"] not in spots or len(spots) < 3:
        return True
    ranks = sorted(_rank_i(c) for c in spots)
    return _rank_i(rec["card52"]) in (ranks[0], ranks[-1])


def _hand_at(rec: dict, remaining: set) -> set:
    return set(remaining) | set(rec["played"].values())


def consistent(records: List[dict], remaining: set) -> bool:
    for rec in records:
        conv = _convention_card(rec, _hand_at(rec, remaining))
        if conv is not None and conv != rec["card52"]:
            return False
    return True


def mis_signals(records: List[dict], actual_remaining: set) -> List[dict]:
    out = []
    for rec in records:
        hand = _hand_at(rec, actual_remaining)
        conv = _convention_card(rec, hand)
        if conv is None or conv == rec["card52"]:
            continue
        in_suit = [c for c in hand if _suit_i(c) == rec["suit"]]
        spots = [c for c in in_suit if _rank_i(c) > _HONOUR + 1] or in_suit
        lowest = max(spots, key=_rank_i)
        if (conv == lowest) == (rec["card52"] == lowest):
            continue
        out.append({"trick": rec["trick"], "suit": rec["suit"],
                    "played52": rec["card52"], "expected52": conv})
    return out


def readable_now(board: BoardState, seat: Seat, trick: List[Card], trump: Optional[Suit]) -> bool:
    if not trick:
        return False
    led = trick[0].suit
    mine = [_c52(c) for c in board.hands[seat].cards if c.suit == led]
    if not mine:
        return False
    if any(t.cards and t.cards[0].suit == led for t in board.tricks):
        return False
    rec = {"suit": led.value, "trump": None if trump is None else trump.value,
           "before": [_c52(c) for c in trick]}
    if _could_win(rec, mine):
        return False
    spots = [c for c in mine if _rank_i(c) > _HONOUR + 1] or mine
    return len(spots) >= 2
