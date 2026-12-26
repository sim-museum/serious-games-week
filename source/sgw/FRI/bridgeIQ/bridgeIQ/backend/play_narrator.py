# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Dict, List, Optional, Sequence

from .models import Card, Rank, Seat, Suit

_SUIT_NAME = {Suit.SPADES: "spades", Suit.HEARTS: "hearts", Suit.DIAMONDS: "diamonds", Suit.CLUBS: "clubs"}
_RANK_TXT = {Rank.ACE: "A", Rank.KING: "K", Rank.QUEEN: "Q", Rank.JACK: "J", Rank.TEN: "10"}


def _k(c: Card):
    return (c.suit.value, c.rank.value)


def _higher(a: Rank, b: Rank) -> bool:
    return a.value < b.value


def _ctxt(c: Card) -> str:
    return f"{_RANK_TXT.get(c.rank, str(14 - c.rank.value))}{c.suit.to_char()}"


@dataclass
class Step:
    trick: int
    seat: Seat
    card: Card
    step: str
    detail: str = ""
    notes: List[str] = field(default_factory=list)

    def text(self) -> str:
        s = f"Trick {self.trick}: {self.seat.name.title()} {_ctxt(self.card)}"
        if self.step:
            s += f" - {self.step}" + (f" ({self.detail})" if self.detail else "")
        for n in self.notes:
            s += f". {n}"
        return s


class _View:

    def __init__(self, hands0: Dict[Seat, Sequence[Card]], declarer: Seat):
        self.decl, self.dummy = declarer, declarer.partner()
        self.cards0 = {declarer: list(hands0[declarer]), self.dummy: list(hands0[self.dummy])}
        self.ours = {s: {_k(c) for c in cs} for s, cs in self.cards0.items()}
        self.played: set = set()
        self.opp_void: Dict[Seat, set] = {declarer.next(): set(), self.dummy.next(): set()}

    def held(self, seat: Seat, suit: Optional[Suit] = None) -> List[Card]:
        return [c for c in self.cards0[seat] if _k(c) not in self.played and (suit is None or c.suit == suit)]

    def outstanding(self, suit: Suit) -> List[Rank]:
        mine = self.ours[self.decl] | self.ours[self.dummy]
        return [r for r in Rank if (suit.value, r.value) not in mine and (suit.value, r.value) not in self.played]

    def boss(self, c: Card) -> bool:
        return not any(_higher(r, c.rank) for r in self.outstanding(c.suit))


def _beats(c: Card, w: Card, lead: Suit, trump: Optional[Suit]) -> bool:
    if c.suit == w.suit:
        return _higher(c.rank, w.rank)
    return trump is not None and c.suit == trump


def _winner(cards: List[Card], trump: Optional[Suit]) -> int:
    best = 0
    for i in range(1, len(cards)):
        if _beats(cards[i], cards[best], cards[0].suit, trump):
            best = i
    return best


def _lead_step(v: _View, seat: Seat, c: Card, trump: Optional[Suit]):
    other = v.dummy if seat == v.decl else v.decl
    out = v.outstanding(c.suit)
    if trump is not None and c.suit == trump and out:
        return "Draw trumps", f"{len(out)} still out" if len(out) > 1 else "the last one out"
    if v.boss(c):
        return "Cash a winner", ""
    partner_suit = v.held(other, c.suit)
    if (trump is not None and c.suit != trump and not partner_suit and v.held(other, trump)
            and out):
        return "Ruff in the other hand", f"{'dummy' if other == v.dummy else 'hand'} is void"
    honours = sorted((x for x in partner_suit if x.rank.value <= Rank.TEN.value), key=lambda x: x.rank.value)
    for h in honours:
        if v.boss(h):
            continue
        above_out = [r for r in out if _higher(r, h.rank)]
        tenace = any(_higher(x.rank, r) for x in partner_suit for r in above_out)
        if tenace and not _higher(c.rank, h.rank):
            return "Finesse", f"leading toward the {_ctxt(h)}"
        if not _higher(c.rank, h.rank):
            return "Lead toward an honour", f"the {_ctxt(h)}"
    if any(v.boss(x) for x in partner_suit) and not v.boss(c):
        return f"Cross to {'dummy' if other == v.dummy else 'hand'}", ""
    combined = sum(1 for s_ in (v.decl, v.dummy) for k in v.ours[s_] if k[0] == c.suit.value)
    if combined >= 7 and (trump is None or c.suit != trump):
        return "Set up a long suit", f"{combined} cards between the two hands"
    return "Give up a trick", ""


def _follow_step(v: _View, seat: Seat, c: Card, trick: List[Card], trump: Optional[Suit], pos: int):
    lead = trick[0].suit
    if c.suit != lead:
        if trump is not None and c.suit == trump:
            return "Ruff", ""
        return "Discard", ("a loser" if not v.boss(c) else "")
    w = _winner(trick, trump)
    wins_now = _beats(c, trick[w], lead, trump)
    partner_winning = w == pos - 2
    mine = v.held(seat, lead)
    higher_mine = [x for x in mine if x != c and _higher(x.rank, c.rank)]
    if wins_now and not partner_winning and higher_mine and not v.boss(c):
        gap = [r for r in v.outstanding(lead) if _higher(r, c.rank)
               and any(_higher(x.rank, r) for x in higher_mine)]
        if gap and pos == 2:
            return "Finesse", f"the {_ctxt(c)}, hoping the missing honour is on the right"
    if not wins_now and not partner_winning and any(_beats(x, trick[w], lead, trump) for x in mine):
        return "Duck", "keeping the winner for later"
    if wins_now and not partner_winning and v.boss(c):
        return "Win", ""
    return "", ""


def narrate(hands0: Dict[Seat, Sequence[Card]], declarer: Seat, trump: Optional[Suit],
            tricks: Sequence) -> List[Step]:
    v = _View(hands0, declarer)
    steps: List[Step] = []
    ours = (v.decl, v.dummy)
    for t_i, t in enumerate(tricks, 1):
        cards = list(getattr(t, "cards", []) or [])
        leader = t.leader
        trick_steps = []
        for pos, c in enumerate(cards):
            seat = Seat((leader.value + pos) % 4)
            if seat in ours:
                if pos == 0:
                    name, det = _lead_step(v, seat, c, trump)
                else:
                    name, det = _follow_step(v, seat, c, cards[:pos], trump, pos)
                st = Step(t_i, seat, c, name, det)
                steps.append(st)
                trick_steps.append(st)
            elif pos > 0 and c.suit != cards[0].suit and cards[0].suit not in v.opp_void[seat]:
                v.opp_void[seat].add(cards[0].suit)
                what = "trumps" if trump is not None and cards[0].suit == trump else _SUIT_NAME[cards[0].suit]
                if trick_steps or steps:
                    (trick_steps or steps)[-1].notes.append(f"{seat.name.title()} shows out of {what}")
            v.played.add(_k(c))
        if len(cards) == 4 and trick_steps:
            w = _winner(cards, trump)
            wseat = Seat((leader.value + w) % 4)
            fin = next((st for st in trick_steps if st.step == "Finesse"), None)
            if fin is not None:
                fin.notes.append("The finesse lost" if wseat not in ours else "The finesse worked")
            for st in trick_steps:
                if st.step == "Cash a winner" and wseat not in ours and cards[w].suit != st.card.suit:
                    st.notes.append(f"{wseat.name.title()} ruffed it")
    return steps


def line_summary(steps: List[Step], last: int = 3) -> str:
    named = [s for s in steps if s.step]
    return "; ".join(s.text().split(": ", 1)[1] for s in named[-last:])


def narrate_board(board, declarer: Optional[Seat] = None) -> List[Step]:
    c = getattr(board, "contract", None)
    declarer = declarer or (c.declarer if c is not None else None)
    if declarer is None:
        return []
    trump = None if c is None or c.suit == Suit.NOTRUMP else c.suit
    tricks = list(getattr(board, "tricks", []) or [])
    cur = getattr(board, "current_trick", None)
    if cur is not None and getattr(cur, "cards", None) and cur not in tricks:
        tricks.append(cur)
    hands0 = {}
    for seat in (declarer, declarer.partner()):
        h = board.hands.get(seat)
        cards = list(h.cards) if h is not None else []
        for t in tricks:
            for pos, card in enumerate(getattr(t, "cards", []) or []):
                if Seat((t.leader.value + pos) % 4) == seat:
                    cards.append(card)
        hands0[seat] = cards
    if any(len(v) != 13 for v in hands0.values()):
        return []
    return narrate(hands0, declarer, trump, tricks)


def story_html(steps: List[Step], max_lines: int = 13) -> str:
    rows = [s.text() for s in steps if (s.step and s.step != "Win") or s.notes]
    return "<br>".join(rows[:max_lines])
