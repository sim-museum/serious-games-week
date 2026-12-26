# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, Iterable, List, Optional

from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QLabel, QScrollArea, QVBoxLayout, QWidget

from backend.models import Card, Hand, Seat, Suit

SYMBOLS = {Suit.SPADES: "♠", Suit.HEARTS: "♥",
           Suit.DIAMONDS: "♦", Suit.CLUBS: "♣"}
_NAMES = {Suit.SPADES: "spades", Suit.HEARTS: "hearts",
          Suit.DIAMONDS: "diamonds", Suit.CLUBS: "clubs"}
NEXT_LABEL = "Next DD error ⏩"
NEXT_TIP = ("Jump to the next card that gave tricks away double dummy (all four hands "
            "seen). The position shown is just before it is played, so the trick "
            "numbers on that player's cards show the better choice. Key: F.")


def card_html(card: Card) -> str:
    from ..styles import get_suit_color
    color = get_suit_color(_NAMES[card.suit])
    return f'<span style="color:{color}">{SYMBOLS[card.suit]}</span>{card.rank.to_char()}'


def compute_lost(hands: Dict[Seat, Hand], tricks: List, contract) -> List[dict]:
    if contract is None or not tricks:
        return []
    if any(not hands.get(s) or len(hands[s].cards) != 13 for s in Seat):
        return []
    try:
        from backend import dd_cards
        trump = None if contract.suit == Suit.NOTRUMP else contract.suit
        return dd_cards.tricks_lost(hands, list(tricks), trump)
    except Exception:
        return []


def best_line(hands: Dict[Seat, Hand], tricks: List, contract, d: dict) -> str:
    if not d.get("best") or contract is None:
        return ""
    try:
        from backend import dd_cards
        trump = None if contract.suit == Suit.NOTRUMP else contract.suit
        return dd_cards.line_text(dd_cards.dd_line(hands, list(tricks), d["step"], trump,
                                                   d["best"][0]))
    except Exception:
        return ""


def why_lines(hands: Dict[Seat, Hand], tricks: List, contract, d: dict) -> List[str]:
    out = []
    if d["trick"] > 1:
        try:
            from backend import dd_cards
            left = dd_cards.hands_text(hands, list(tricks), d["step"])
        except Exception:
            left = ""
        if left:
            out.append(f"cards left then: {left}")
    line = best_line(hands, tricks, contract, d)
    if line:
        out.append(f"double-dummy line after {d['best'][0].to_str()}: {line}")
    return out


DD_LINE_NOTE = ("Each 'double-dummy line' plays on from the best card with the solver's best "
                "cards for all four seats: read the reason from it and from the cards left (who "
                "wins each trick, who is then on lead and what they must lead: an endplay, an "
                "entry, a ruff, a hold-up) instead of guessing.")


def lost_keys(lost: Iterable[dict]) -> set:
    return {(d["seat"], d["card"].suit, d["card"].rank) for d in lost}


def keys_for(keys: set, seat: Seat) -> set:
    return {(su, r) for (se, su, r) in keys if se == seat}


def next_step(lost_lists: Iterable[List[dict]], current: int) -> Optional[int]:
    later = [d["step"] for lost in lost_lists for d in lost if d["step"] > current]
    return min(later) if later else None


def describe(d: dict) -> str:
    best = ", ".join(card_html(c) for c in d.get("best", [])[:4])
    n = d["lost"]
    return (f'Trick {d["trick"]}, {d["seat"].to_char()} {card_html(d["card"])}: '
            f'<b style="color:#c62828">−{n}</b> trick{"s" if n > 1 else ""}'
            + (f" (best {best})" if best else ""))


class LostList(QWidget):

    jump = pyqtSignal(int)

    def __init__(self, parent=None, max_height: int = 120):
        super().__init__(parent)
        lay = QVBoxLayout(self)
        lay.setContentsMargins(0, 0, 0, 0)
        self.label = QLabel("")
        self.label.setTextFormat(Qt.TextFormat.RichText)
        self.label.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        self.label.setWordWrap(True)
        self.label.setTextInteractionFlags(Qt.TextInteractionFlag.LinksAccessibleByMouse)
        self.label.linkActivated.connect(self._on_link)
        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        scroll.setWidget(self.label)
        scroll.setMaximumHeight(max_height)
        scroll.setMinimumHeight(min(max_height, 92))
        scroll.setFrameShape(QScrollArea.Shape.NoFrame)
        lay.addWidget(scroll)
        self._current = None

    def set_pending(self):
        self.label.setText('<span style="font-size:14px;color:#666">Checking every card '
                           'double dummy…</span>')

    def set_lost(self, lost: Optional[List[dict]], current_step: Optional[int] = None):
        if lost is None:
            self.label.setText("")
            return
        if not lost:
            self.label.setText('<span style="font-size:14px;color:#0b7a0b">Every card was '
                               'double-dummy optimal.</span>')
            return
        rows = []
        for d in lost:
            line = describe(d)
            if current_step is not None and d["step"] == current_step:
                line = f'<span style="background:#fff3cd">▶ {line}</span>'
            rows.append(f'<a href="{d["step"]}" style="color:#202020;text-decoration:none">'
                        f'{line}</a>')
        self.label.setText('<span style="font-size:14px"><b>Not double-dummy optimal '
                           f'({len(lost)}):</b><br>' + "<br>".join(rows) + "</span>")

    def _on_link(self, href: str):
        try:
            self.jump.emit(int(href))
        except ValueError:
            pass
