# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Dict, Iterable, List, Optional, Tuple

from .models import Rank, Seat, Suit

_RANKS = "AKQJT98765432"
_SUITS = "SHDC"
HONOUR_MAX = 3


def card_name(cid: int) -> str:
    return _RANKS[cid % 13] + _SUITS[cid // 13]


@dataclass
class Question:
    board: int
    trick: int
    cid: int
    seats: Tuple[Seat, Seat]
    p_first: float
    guess: Optional[Seat] = None
    truth: Optional[Seat] = None

    @property
    def biq_guess(self) -> Seat:
        return self.seats[0] if self.p_first >= 0.5 else self.seats[1]

    @property
    def biq_p_of_guess(self) -> float:
        return self.p_first if self.biq_guess == self.seats[0] else 1.0 - self.p_first


def pick_question(post: dict, hidden: Iterable[Seat], asked: Iterable[int] = ()) -> Optional[Tuple[int, Tuple[Seat, Seat], float]]:
    hidden = sorted(set(hidden), key=lambda s: s.value)
    if len(hidden) != 2 or not post or "card" not in post:
        return None
    asked = set(asked)
    best = None
    for cid, by_seat in post["card"].items():
        if cid in asked or cid % 13 > HONOUR_MAX:
            continue
        pa, pb = by_seat.get(hidden[0]), by_seat.get(hidden[1])
        if pa is None or pb is None or pa + pb <= 0:
            continue
        p = pa / (pa + pb)
        if p in (0.0, 1.0):
            continue
        score = abs(p - 0.5)
        if best is None or score < best[0]:
            best = (score, cid, p)
    if best is None:
        return None
    return best[1], (hidden[0], hidden[1]), best[2]


def holder_from_play(board, cid: int) -> Optional[Seat]:
    for t in list(getattr(board, "tricks", []) or []):
        for i, c in enumerate(t.cards):
            if c.suit.value * 13 + c.rank.value == cid:
                return Seat((t.leader.value + i) % 4)
    for s, h in (getattr(board, "hands", {}) or {}).items():
        if h is not None and any(c.suit.value * 13 + c.rank.value == cid for c in h.cards):
            return s
    return None


@dataclass
class QuizSession:
    questions: List[Question] = field(default_factory=list)

    def open_question(self, board_no: int) -> Optional[Question]:
        for q in reversed(self.questions):
            if q.board == board_no and q.guess is None:
                return q
        return None

    def asked(self, board_no: int) -> List[int]:
        return [q.cid for q in self.questions if q.board == board_no]

    def ask(self, board_no: int, trick: int, post: dict, hidden: Iterable[Seat]) -> Optional[Question]:
        q = self.open_question(board_no)
        if q is not None:
            return q
        got = pick_question(post, hidden, self.asked(board_no))
        if got is None:
            return None
        q = Question(board_no, trick, got[0], got[1], got[2])
        self.questions.append(q)
        return q

    def answer(self, board_no: int, seat: Seat) -> Optional[Question]:
        q = self.open_question(board_no)
        if q is not None and seat in q.seats:
            q.guess = seat
        return q

    def resolve(self, board) -> List[Question]:
        done = []
        for q in self.questions:
            if q.board == board.board_number and q.truth is None:
                q.truth = holder_from_play(board, q.cid)
                done.append(q)
        return done

    def score(self) -> dict:
        qs = [q for q in self.questions if q.guess is not None and q.truth is not None]
        n = len(qs)
        you = sum(1 for q in qs if q.guess == q.truth)
        biq = sum(1 for q in qs if q.biq_guess == q.truth)
        exp = sum(q.biq_p_of_guess for q in qs)
        return {"n": n, "you": you, "biq": biq, "biq_expected": exp}

    def summary_html(self) -> str:
        s = self.score()
        if not s["n"]:
            return ""
        return (f"Quiz so far: you {s['you']} / {s['n']} right, biq's odds {s['biq']} / {s['n']}"
                f" (its percentages promised {s['biq_expected']:.1f}: "
                + ("honest" if abs(s["biq"] - s["biq_expected"]) <= max(1.0, 0.15 * s["n"])
                   else "too confident" if s["biq"] < s["biq_expected"] else "too cautious") + ")")

    def resolved_html(self, qs: List[Question]) -> str:
        rows = []
        for q in qs:
            if q.guess is None or q.truth is None:
                continue
            ok = "right" if q.guess == q.truth else "wrong"
            rows.append(f"The {card_name(q.cid)} was with {q.truth.name.title()}: you said "
                        f"{q.guess.name.title()} ({ok}); biq gave {q.truth.name.title()} "
                        f"{round(100 * (q.p_first if q.truth == q.seats[0] else 1 - q.p_first))}%")
        return "<br>".join(rows)
