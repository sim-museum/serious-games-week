# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Optional, Set

from PyQt6.QtCore import Qt, QThread, pyqtSignal
from PyQt6.QtWidgets import (QDialog, QFrame, QHBoxLayout, QLabel, QPushButton, QScrollArea,
                             QVBoxLayout, QWidget)

from backend.models import BoardState, Seat

from . import dd_review
from .dialog_style import apply_dialog_style
from .whatif_bid_dialog import contract_html

LESSONS_LABEL = "Lessons…"
LESSONS_TIP = ("The session's costliest decisions: contracts that scored worse than the other room's "
               "(both double dummy) and your cards that gave tricks away double dummy. Each opens "
               "the board and the what-if tools.")
MAX_ROWS = 12


class _Worker(QThread):
    done = pyqtSignal(object)

    def __init__(self, match, human):
        super().__init__(None)
        self.match, self.human = match, human

    def run(self):
        try:
            from backend.session_lessons import lessons
            self.done.emit(lessons(self.match, self.human))
        except Exception as e:
            self.done.emit(e)


class SessionLessonsDialog(QDialog):
    def __init__(self, match, human: Optional[Set[Seat]] = None, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Session lessons")
        apply_dialog_style(self)
        self.match = match
        if human is None:
            from .whatif_dialog import human_seats
            human = human_seats(parent)
        self.human = set(human)
        self._kids = []
        lay = QVBoxLayout(self)
        intro = QLabel("The decisions that cost the most this session, worst first. Contracts are "
                       "scored double dummy in both rooms, so the difference comes from the "
                       "auctions; the cards are yours (and dummy's when you declared).")
        intro.setWordWrap(True)
        lay.addWidget(intro)
        self.body = QWidget()
        self.body_lay = QVBoxLayout(self.body)
        self.body_lay.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.wait = QLabel("Working out the double-dummy results…")
        self.body_lay.addWidget(self.wait)
        sc = QScrollArea()
        sc.setWidgetResizable(True)
        sc.setWidget(self.body)
        lay.addWidget(sc, stretch=1)
        bar = QHBoxLayout()
        bar.addStretch()
        close = QPushButton("Close")
        close.clicked.connect(self.close)
        bar.addWidget(close)
        lay.addLayout(bar)
        self.resize(900, 700)
        self.result = None
        self._worker = _Worker(match, self.human)
        self._worker.done.connect(self._show)
        self._worker.start()

    def _row(self, html: str, buttons):
        f = QFrame()
        f.setObjectName("lessonRow")
        f.setStyleSheet("QFrame#lessonRow { background:#ffffff; border:1px solid #c8c8c8;"
                        " border-radius:4px; }")
        h = QHBoxLayout(f)
        lbl = QLabel(html)
        lbl.setTextFormat(Qt.TextFormat.RichText)
        lbl.setWordWrap(True)
        h.addWidget(lbl, stretch=1)
        for text, tip, fn in buttons:
            b = QPushButton(text)
            b.setToolTip(tip)
            b.clicked.connect(fn)
            h.addWidget(b)
        self.body_lay.addWidget(f)

    def _head(self, text: str):
        lbl = QLabel(f'<span style="font-size:17px"><b>{text}</b></span>')
        lbl.setTextFormat(Qt.TextFormat.RichText)
        self.body_lay.addWidget(lbl)

    def _show(self, res):
        self.wait.hide()
        if isinstance(res, Exception):
            self.body_lay.addWidget(QLabel(f"Could not work out the lessons: {res}"))
            return
        self.result = res
        cons, cards = res.get("contracts", []), res.get("cards", [])
        self._head(f"Contracts ({len(cons)} boards worse than the other room)")
        if not cons:
            self.body_lay.addWidget(QLabel("None: no board scored worse than the other room."))
        for x in cons[:MAX_ROWS]:
            ot, ct = x["open_tricks"], x["closed_tricks"]
            html = (f'<span style="font-size:15px"><b>Board {x["board"]}: '
                    f'<span style="color:#c62828">{x["imps"]:+d} IMP</span></b> — your table '
                    f'{contract_html(x["open"])}' + (f' ({ot} tricks DD, {x["open_ns"]:+d})' if ot is not None else ' (0)')
                    + f'; the other room {contract_html(x["closed"])}'
                    + (f' ({ct} tricks DD, {x["closed_ns"]:+d})' if ct is not None else ' (0)') + '.</span>')
            self._row(html, [
                ("Compare", "Both rooms side by side, card by card.", lambda _c=False, x=x: self._compare(x)),
                ("Try another call…", "Change one of your calls and bid on; the new contract is scored "
                 "double dummy against the table's.", lambda _c=False, x=x: self._try_call(x)),
            ])
        self._head(f"Your cards that gave tricks away ({len(cards)})")
        if not cards:
            self.body_lay.addWidget(QLabel("None: every card of yours kept the double-dummy result."))
        for x in cards[:MAX_ROWS]:
            best = " ".join(dd_review.card_html(c) for c in x["best"][:4])
            html = (f'<span style="font-size:15px"><b>Board {x["board"]}, trick {x["trick"]}: '
                    f'{x["seat"].to_char()} {dd_review.card_html(x["card"])} — '
                    f'<span style="color:#c62828">{x["lost"]} trick{"s" if x["lost"] > 1 else ""}</span>'
                    f'</b> (best: {best}) in {contract_html(x["run"].contract)}.</span>')
            self._row(html, [
                ("Show", "The board just before this card, with the trick count on every card.",
                 lambda _c=False, x=x: self._show_card(x)),
                ("Try another card…", "Play on from here with a card of your choice; biq plays the "
                 "other hands.", lambda _c=False, x=x: self._try_card(x)),
            ])
        if len(cons) > MAX_ROWS or len(cards) > MAX_ROWS:
            self.body_lay.addWidget(QLabel(f"(The {MAX_ROWS} costliest of each are listed.)"))

    def _keep(self, d):
        if d is not None:
            self._kids.append(d)
        return d

    def _compare(self, x):
        from .compare_replay import CompareReplayDialog
        from .dialog_style import show_modeless
        self._keep(show_modeless(CompareReplayDialog(x["run"], x["closed_run"], parent=self)) or None)

    def _try_call(self, x):
        from .whatif_bid_dialog import open_whatif_bid
        r = x["run"]
        dealer, _v = BoardState._board_dealer_vuln(r.board_number or 1)
        self._keep(open_whatif_bid(self, r.original_hands, dealer, r.vulnerability, r.auction,
                                   ns_system=r.ns_bidding_system, ew_system=r.ew_bidding_system,
                                   board_number=r.board_number, record_contract=r.contract,
                                   record_declarer_tricks=r.declarer_tricks,
                                   title=f"Board {r.board_number}", controlled=self.human))

    def _show_card(self, x):
        from .replay_view import ReplayViewDialog
        from .dialog_style import show_modeless
        d = ReplayViewDialog(x["run"], parent=self)
        d._go_step(x["step"])
        show_modeless(d)
        self._keep(d)

    def _try_card(self, x):
        from .whatif_dialog import open_whatif
        from backend.whatif_play import controlled_seats
        r = x["run"]
        self._keep(open_whatif(self, r.original_hands, r.contract, r.auction, r.tricks, x["step"],
                               board_number=r.board_number, vulnerability=r.vulnerability,
                               record_declarer_tricks=r.declarer_tricks,
                               title=f"Board {r.board_number}",
                               controlled=controlled_seats(r.contract, self.human)))
