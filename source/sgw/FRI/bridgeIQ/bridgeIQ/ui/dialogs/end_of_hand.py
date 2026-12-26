# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtWidgets import (
    QDialog, QVBoxLayout, QHBoxLayout, QLabel, QPushButton,
    QFrame, QGridLayout
)
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtGui import QFont

from .dialog_style import apply_dialog_style


class EndOfHandDialog(QDialog):

    view_other_table = pyqtSignal()
    next_deal_requested = pyqtSignal()
    review_requested = pyqtSignal()
    score_requested = pyqtSignal()
    repeat_requested = pyqtSignal()
    help_requested = pyqtSignal()
    generate_closed_room_requested = pyqtSignal()
    claude_analysis_requested = pyqtSignal()
    compare_requested = pyqtSignal()
    dd_review_requested = pyqtSignal()

    def __init__(self, contract_str: str, declarer: str, result_str: str,
                 score: int, imp_swing: int = None, is_teams_match: bool = False,
                 banner_text: str = "", parent=None, play_story: str = ""):
        super().__init__(parent)

        self.contract_str = contract_str
        self.declarer = declarer
        self.result_str = result_str
        self.score = score
        self.imp_swing = imp_swing
        self.is_teams_match = is_teams_match
        self.banner_text = banner_text
        self.play_story = play_story

        self.setWindowTitle("Playing finished")
        self.setMinimumWidth(560)
        self.setModal(False)
        apply_dialog_style(self)

        self._setup_ui()

    def _setup_ui(self):
        layout = QVBoxLayout(self)
        layout.setSpacing(15)

        header = QLabel(self._compose_banner_text())
        header.setFont(QFont("Arial", 16, QFont.Weight.Bold))
        header.setAlignment(Qt.AlignmentFlag.AlignCenter)
        header.setWordWrap(True)
        layout.addWidget(header)

        result_frame = QFrame()
        result_frame.setStyleSheet("""
            QFrame {
                background-color: #ffffff;
                border: 2px solid #4080c0;
                border-radius: 8px;
                padding: 10px;
            }
        """)
        result_layout = QGridLayout(result_frame)
        result_layout.setSpacing(10)

        contract_label = QLabel("Contract:")
        contract_label.setFont(QFont("Arial", 12))
        result_layout.addWidget(contract_label, 0, 0)

        contract_value = QLabel(f"{self.contract_str} by {self.declarer}")
        contract_value.setFont(QFont("Arial", 14, QFont.Weight.Bold))
        if 'H' in self.contract_str or 'D' in self.contract_str:
            pass
        result_layout.addWidget(contract_value, 0, 1)

        result_label = QLabel("Result:")
        result_label.setFont(QFont("Arial", 12))
        result_layout.addWidget(result_label, 1, 0)

        result_value = QLabel(self.result_str)
        result_value.setFont(QFont("Arial", 14, QFont.Weight.Bold))
        if self.result_str.startswith("-"):
            result_value.setStyleSheet("color: #cc0000;")
        elif self.result_str.startswith("+") or self.result_str == "Made":
            result_value.setStyleSheet("color: #00aa00;")
        result_layout.addWidget(result_value, 1, 1)

        score_label = QLabel("Score:")
        score_label.setFont(QFont("Arial", 12))
        result_layout.addWidget(score_label, 2, 0)

        score_text = f"{self.score:+d}" if self.score != 0 else "0"
        score_value = QLabel(score_text)
        score_value.setFont(QFont("Arial", 14, QFont.Weight.Bold))
        if self.score > 0:
            score_value.setStyleSheet("color: #00aa00;")
        elif self.score < 0:
            score_value.setStyleSheet("color: #cc0000;")
        result_layout.addWidget(score_value, 2, 1)

        if self.is_teams_match and self.imp_swing is not None:
            imp_label = QLabel("IMP Swing:")
            imp_label.setFont(QFont("Arial", 12))
            result_layout.addWidget(imp_label, 3, 0)

            imp_text = f"{self.imp_swing:+d}" if self.imp_swing != 0 else "0"
            imp_value = QLabel(imp_text)
            imp_value.setFont(QFont("Arial", 14, QFont.Weight.Bold))
            if self.imp_swing > 0:
                imp_value.setStyleSheet("color: #00aa00;")
                imp_value.setText(f"{imp_text} (N/S)")
            elif self.imp_swing < 0:
                imp_value.setStyleSheet("color: #cc0000;")
                imp_value.setText(f"{-self.imp_swing:+d} (E/W)")
            result_layout.addWidget(imp_value, 3, 1)

        layout.addWidget(result_frame)

        if self.play_story:
            story_hdr = QLabel("<b>How the play went</b> (declarer's line, step by step)")
            layout.addWidget(story_hdr)
            story = QLabel(self.play_story)
            story.setWordWrap(True)
            story.setTextFormat(Qt.TextFormat.RichText)
            layout.addWidget(story)

        def _make(label: str, signal_emit, default: bool = False,
                  min_width: int = 140):
            btn = QPushButton(label)
            btn.setFont(QFont("Arial", 11, QFont.Weight.Bold if default
                              else QFont.Weight.Normal))
            btn.setMinimumWidth(min_width)
            if default:
                btn.setDefault(True)
            btn.clicked.connect(signal_emit)
            return btn

        primary_row = QHBoxLayout()
        primary_row.setSpacing(10)
        primary_row.addStretch()
        if self.is_teams_match:
            self.compare_btn = _make("Compare rooms", self._on_compare)
            self.compare_btn.setToolTip("Both rooms side by side, card by card (Ctrl+R).")
            primary_row.addWidget(self.compare_btn)
            self.dd_btn = _make("DD review", self._on_dd_review, min_width=110)
            self.dd_btn.setToolTip("The compare view at the first card that lost a trick double dummy; "
                                   "F / Shift+F next / previous, O / C play on from there (Ctrl+D).")
            primary_row.addWidget(self.dd_btn)
            score_btn = _make("Score", self._on_view_other_table, min_width=80)
            score_btn.setToolTip("The match score: every board, Compare, Session report, Lessons (Ctrl+G).")
            primary_row.addWidget(score_btn)
        else:
            self.gen_closed_btn = _make(
                "Generate closed room",
                self._on_generate_closed_room)
            primary_row.addWidget(self.gen_closed_btn)
        self.claude_btn = _make(
            "AI analysis", self._on_claude_analysis)
        primary_row.addWidget(self.claude_btn)
        primary_row.addWidget(_make(
            "Next deal", self._on_next_deal, default=True))
        primary_row.addStretch()
        layout.addLayout(primary_row)

        button_layout = QHBoxLayout()
        button_layout.setSpacing(10)
        button_layout.addStretch()
        button_layout.addWidget(_make(
            "Review", self._on_review, min_width=100))
        button_layout.addWidget(_make(
            "Score", self._on_score, min_width=100))
        button_layout.addWidget(_make(
            "Repeat", self._on_repeat, min_width=100))
        button_layout.addWidget(_make(
            "Help", self._on_help, min_width=100))
        button_layout.addStretch()
        layout.addLayout(button_layout)

    _SEAT_NAMES = {
        'N': 'North', 'E': 'East', 'S': 'South', 'W': 'West',
    }

    def _compose_banner_text(self) -> str:
        if self.banner_text:
            return self.banner_text
        seat_name = self._SEAT_NAMES.get(self.declarer, self.declarer)
        rs = (self.result_str or "").strip()
        contract_pretty = self.contract_str or "?"
        if rs.startswith("-"):
            try:
                down = int(rs)
                n = -down
            except ValueError:
                n = 1
            trick_word = "trick" if n == 1 else "tricks"
            phrase = (f"was set {self._spell(n)} {trick_word} "
                      f"in {contract_pretty}")
        elif rs.startswith("+"):
            phrase = f"made {rs} overtricks in {contract_pretty}"
        else:
            phrase = f"made {contract_pretty}"
        return f"playing finished: {seat_name} {phrase}"

    @staticmethod
    def _spell(n: int) -> str:
        spelled = {1: 'one', 2: 'two', 3: 'three', 4: 'four',
                   5: 'five', 6: 'six', 7: 'seven'}
        return spelled.get(n, str(n))

    def _on_compare(self):
        self.compare_requested.emit()
        self.accept()

    def _on_dd_review(self):
        self.dd_review_requested.emit()
        self.accept()

    def _on_view_other_table(self):
        self.view_other_table.emit()
        self.accept()

    def _on_next_deal(self):
        self.next_deal_requested.emit()
        self.accept()

    def _on_review(self):
        self.review_requested.emit()
        self.accept()

    def _on_score(self):
        self.score_requested.emit()
        self.accept()

    def _on_repeat(self):
        self.repeat_requested.emit()
        self.accept()

    def _on_help(self):
        self.help_requested.emit()

    def _on_generate_closed_room(self):
        self.generate_closed_room_requested.emit()

    def _on_claude_analysis(self):
        self.claude_analysis_requested.emit()


class PassedOutDialog(QDialog):

    def __init__(self, parent=None):
        super().__init__(parent)

        self.setWindowTitle("Passed Out")
        self.setMinimumWidth(300)
        self.setModal(True)
        apply_dialog_style(self)

        layout = QVBoxLayout(self)
        layout.setSpacing(15)

        header = QLabel("Passed Out")
        header.setFont(QFont("Arial", 16, QFont.Weight.Bold))
        header.setAlignment(Qt.AlignmentFlag.AlignCenter)
        layout.addWidget(header)

        msg = QLabel("All four players passed.\nNo score for this board.")
        msg.setFont(QFont("Arial", 12))
        msg.setAlignment(Qt.AlignmentFlag.AlignCenter)
        layout.addWidget(msg)

        button_layout = QHBoxLayout()
        button_layout.addStretch()
        ok_btn = QPushButton("Next Deal")
        ok_btn.setFont(QFont("Arial", 11, QFont.Weight.Bold))
        ok_btn.setDefault(True)
        ok_btn.clicked.connect(self.accept)
        button_layout.addWidget(ok_btn)
        button_layout.addStretch()
        layout.addLayout(button_layout)
