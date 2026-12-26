# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QDialog, QHBoxLayout, QLabel, QPushButton, QVBoxLayout

from backend import compete_quiz as Q
from .dialog_style import apply_dialog_style

_SEAT = dict(N="North", E="East", S="South", W="West")


class CompeteQuizDialog(QDialog):
    def __init__(self, parent=None, pack=None, seed=None):
        super().__init__(parent)
        self.setWindowTitle("Compete or pass?")
        apply_dialog_style(self)
        self.resize(760, 420)
        self.pack = list(pack if pack is not None else Q.load_pack(seed=seed))
        self.idx = -1
        self.tried = self.right = self.imps = 0
        lay = QVBoxLayout(self)
        self.head = QLabel()
        self.head.setWordWrap(True)
        self.head.setTextFormat(Qt.TextFormat.RichText)
        lay.addWidget(self.head)
        row = QHBoxLayout()
        self.bid_btn = QPushButton()
        self.pass_btn = QPushButton("Pass")
        for b in (self.bid_btn, self.pass_btn):
            b.setStyleSheet("font-size:18px; padding:8px 20px")
            row.addWidget(b)
        row.addStretch()
        lay.addLayout(row)
        self.bid_btn.clicked.connect(lambda: self.answer("bid"))
        self.pass_btn.clicked.connect(lambda: self.answer("pass"))
        self.result = QLabel()
        self.result.setWordWrap(True)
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
            self.head.setText("No problems found (tools/runs/mine/compete_pack.jsonl: backend.compete_quiz.make_pack).")
            for b in (self.bid_btn, self.pass_btn, self.next_btn):
                b.setEnabled(False)
        else:
            self.next_problem()

    def next_problem(self):
        self.idx = (self.idx + 1) % len(self.pack)
        p = self.pack[self.idx]
        self.head.setText(
            f"<div style='font-size:15px'>You are <b>{_SEAT[p['seat']]}</b>. Dealer {_SEAT[p['dealer']]}, "
            f"vulnerable: {p['vul']}.<br><b>Auction:</b> {Q.auction_text(p)} - your call<br>"
            f"<b>Your hand:</b> {Q.hand_text(p['hand'])}<br><br>"
            f"The opponents have the contract. Bid on, or pass and defend?</div>")
        self.bid_btn.setText(f"Bid {p['bid'].upper()}")
        self.bid_btn.setEnabled(True)
        self.pass_btn.setEnabled(True)
        self.result.setText("")
        self._update_score()

    def answer(self, choice: str):
        p = self.pack[self.idx]
        self.bid_btn.setEnabled(False)
        self.pass_btn.setEnabled(False)
        txt = Q.answer_text(p, choice)
        self.tried += 1
        self.right += txt.startswith("Right")
        you = p["bid_score"] if choice == "bid" else p["pass_score"]
        other = p["pass_score"] if choice == "bid" else p["bid_score"]
        self.imps += Q._imp(you - other)
        self.result.setText(txt + "\n\n(Double dummy, as if the auction ended there: after a pass the "
                            "opponents could still bid on, and real defence and declarer play vary.)")
        self._update_score()

    def _update_score(self):
        self.score.setText(f"{self.tried} answered, {self.right} right, {self.imps:+d} IMP" if self.tried
                           else f"{len(self.pack)} problems")
