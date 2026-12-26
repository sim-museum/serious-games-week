# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import random
import re

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import (QDialog, QHBoxLayout, QLabel, QPushButton, QVBoxLayout, QWidget)

from backend import defence_trainer as T
from .dialog_style import apply_dialog_style

_SYM = {"S": "♠", "H": "♥", "D": "♦", "C": "♣"}


def _pretty(line: str) -> str:
    return re.sub(r"\b([SHDC])([AKQJT2-9])\b", lambda m: _SYM[m.group(1)] + m.group(2), line)


class DefenceTrainerDialog(QDialog):

    def __init__(self, parent=None, pack=None, seed=None):
        super().__init__(parent)
        self.setWindowTitle("Defence trainer")
        apply_dialog_style(self)
        self.resize(820, 620)
        self.pack = list(pack if pack is not None else T.load_pack())
        random.Random(seed).shuffle(self.pack)
        self.idx = -1
        self.tried = self.lost = self.best_found = 0
        self.pos = None
        lay = QVBoxLayout(self)
        self.head = QLabel()
        self.head.setWordWrap(True)
        self.head.setTextFormat(Qt.TextFormat.RichText)
        lay.addWidget(self.head)
        self.cards_row = QHBoxLayout()
        row = QWidget()
        row.setLayout(self.cards_row)
        lay.addWidget(row)
        self.result = QLabel()
        self.result.setWordWrap(True)
        self.result.setTextFormat(Qt.TextFormat.RichText)
        lay.addWidget(self.result, 1)
        bot = QHBoxLayout()
        self.score = QLabel()
        bot.addWidget(self.score)
        bot.addStretch()
        self.next_btn = QPushButton("Next problem")
        self.next_btn.clicked.connect(self.next_problem)
        bot.addWidget(self.next_btn)
        close = QPushButton("Close")
        close.clicked.connect(self.close)
        bot.addWidget(close)
        lay.addLayout(bot)
        if not self.pack:
            self.head.setText("No defence problems found. Build the pack with "
                              "backend.defence_trainer.make_pack (tools/runs/mine/defence_pack.jsonl).")
            self.next_btn.setEnabled(False)
        else:
            self.next_problem()

    def next_problem(self):
        self.idx = (self.idx + 1) % len(self.pack)
        self.pos = T.Position(self.pack[self.idx])
        P = self.pos
        seen = (f"<b>Dummy ({P.dummy.name.title()}):</b> {P.hand_text(P.dummy)}<br>" if P.dummy_visible()
                else "")
        plays = "<br>".join(P.play_text()) or "(you are on lead)"
        self.head.setText(
            f"<div style='font-size:15px'><b>Contract:</b> {P.contract_text()}<br>"
            f"<b>Auction:</b> {P.auction_text()}<br>"
            f"{seen}<b>You ({P.seat.name.title()}):</b> {P.hand_text(P.seat)}<br><br>"
            f"<b>Play so far:</b><br>{plays}<br><br>"
            f"Declarer has {P.declarer_tricks_so_far()} trick(s). Your card?</div>")
        while self.cards_row.count():
            w = self.cards_row.takeAt(0).widget()
            if w:
                w.deleteLater()
        for c in P.legal():
            b = QPushButton(T.card_text(c))
            b.setMinimumWidth(56)
            b.setStyleSheet("font-size:18px; padding:6px")
            b.clicked.connect(lambda _=False, card=c: self.answer(card))
            self.cards_row.addWidget(b)
        self.cards_row.addStretch()
        self.result.setText("")
        self._update_score()

    def answer(self, card):
        P = self.pos
        r = P.evaluate(card)
        for i in range(self.cards_row.count()):
            w = self.cards_row.itemAt(i).widget()
            if w:
                w.setEnabled(False)
        if not r:
            self.result.setText("Could not solve this position.")
            return
        self.tried += 1
        self.lost += r["lost"] or 0
        self.best_found += 1 if not r["lost"] else 0
        vals = ", ".join(f"{k} {v}" for k, v in sorted(r["values"].items(), key=lambda kv: -kv[1]))
        verdict = ("<span style='color:#070'><b>Best defence.</b></span>" if not r["lost"] else
                   f"<span style='color:#a00'><b>That gives away {r['lost']} trick(s).</b></span> "
                   f"Best: {', '.join(r['best_cards'])}.")
        live = (f"biq played {r['played_live']} here in a match and gave away "
                f"{P.p.get('loss', '?')} trick(s).")
        self.result.setText(
            f"<div style='font-size:15px'>{verdict}<br><br>"
            f"Defensive tricks in the whole deal (double dummy) after each card: {vals}.<br><br>"
            f"<b>The solver's line after {r['best_cards'][0]}:</b> {_pretty(r['line'])}<br><br>"
            f"<b>All hands:</b> N {P.hand_text(T.Seat.NORTH)} | E {P.hand_text(T.Seat.EAST)} | "
            f"S {P.hand_text(T.Seat.SOUTH)} | W {P.hand_text(T.Seat.WEST)}<br><br>"
            f"<span style='color:#555'>{live}</span></div>")
        self._update_score()

    def _update_score(self):
        if self.tried:
            self.score.setText(f"{self.tried} tried, best defence {self.best_found}, "
                               f"tricks given away {self.lost} ({self.lost / self.tried:.2f} a problem)")
        else:
            self.score.setText(f"{len(self.pack)} problems in the pack")
