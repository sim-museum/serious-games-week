# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import List, Optional

from PyQt6.QtCore import Qt
from PyQt6.QtGui import QColor, QFont
from PyQt6.QtWidgets import (
    QDialog, QVBoxLayout, QHBoxLayout, QGroupBox, QCheckBox,
    QRadioButton, QPushButton, QLabel, QButtonGroup,
    QTableWidget, QTableWidgetItem, QHeaderView,
)

from .dialog_style import apply_dialog_style, show_modeless
from . import dd_review


class DealAnalysisDialog(QDialog):

    def __init__(self, parent=None, board=None, auction=None,
                 tricks=None, engine=None, original_hands=None):
        super().__init__(parent)
        self.board = board
        self.auction = auction or []
        self.tricks = tricks or []
        self.engine = engine
        self.original_hands = original_hands
        self.setWindowTitle("Deal Analysis")
        apply_dialog_style(self)
        self._setup_ui()

    def _setup_ui(self):
        root = QVBoxLayout(self)
        root.setSpacing(8)

        row1 = QHBoxLayout()
        row1.addWidget(QLabel("analyse:"))
        self.auction_cb = QCheckBox("auction")
        self.cards_cb = QCheckBox("card play")
        self.cards_cb.setChecked(True)
        row1.addWidget(self.auction_cb)
        row1.addWidget(self.cards_cb)
        row1.addStretch()
        root.addLayout(row1)

        row2 = QHBoxLayout()
        row2.addWidget(QLabel("of:"))
        self._seat_group = QButtonGroup(self)
        self.seat_radios = {}
        for sc in ('N', 'E', 'S', 'W'):
            rb = QRadioButton(
                {'N': 'North', 'E': 'East',
                 'S': 'South', 'W': 'West'}[sc])
            self._seat_group.addButton(rb)
            self.seat_radios[sc] = rb
            row2.addWidget(rb)
        self.seat_radios['S'].setChecked(True)
        row2.addStretch()
        root.addLayout(row2)

        progress_row = QHBoxLayout()
        progress_row.addWidget(QLabel("progress:"))
        self.progress_label = QLabel("finished")
        self.progress_label.setStyleSheet(
            "QLabel { background: white; padding: 2px 6px;"
            " border: 1px solid #aaa; min-width: 120px; }")
        progress_row.addWidget(self.progress_label)
        progress_row.addStretch()
        root.addLayout(progress_row)

        btns = QHBoxLayout()
        self.start_btn = QPushButton("Start")
        self.start_btn.setDefault(True)
        self.start_btn.clicked.connect(self._on_start)
        btns.addWidget(self.start_btn)
        self.stop_btn = QPushButton("Stop")
        self.stop_btn.setEnabled(False)
        btns.addWidget(self.stop_btn)
        btns.addStretch()
        help_btn = QPushButton("Help")
        help_btn.clicked.connect(self._on_help)
        btns.addWidget(help_btn)
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(self.reject)
        btns.addWidget(close_btn)
        root.addLayout(btns)

    def _selected_seat(self) -> str:
        for sc, rb in self.seat_radios.items():
            if rb.isChecked():
                return sc
        return 'S'

    def _on_start(self):
        from backend.models import Seat
        seat_char = self._selected_seat()
        evaluations: List[tuple] = []

        actions_for_claude = []
        if self.auction_cb.isChecked() and self.auction and self.board:
            dealer = self.board.dealer
            seat_chars = ['N', 'E', 'S', 'W']
            for i, bid in enumerate(self.auction):
                bidder = seat_chars[(dealer.value + i) % 4]
                if bidder != seat_char:
                    continue
                key = f"#{(i + 1):02d}"
                label = f"{key}  bid  {self._fmt_bid(bid)}"
                evaluations.append((label, 'pending', '…', key))
                actions_for_claude.append(
                    (key, 'bid', (i, self._fmt_bid(bid))))
        dd = self._dd_by_card()
        if self.cards_cb.isChecked() and self.tricks:
            card_seats = {seat_char}
            contract = getattr(self.board, 'contract', None)
            decl = getattr(contract, 'declarer', None)
            if decl is not None and seat_char in (decl.to_char(), decl.partner().to_char()):
                card_seats = {decl.to_char(), decl.partner().to_char()}
            for ti, t in enumerate(self.tricks, start=1):
                leader = t.leader if hasattr(t, 'leader') else None
                if leader is None:
                    continue
                for ci, card in enumerate(t.cards or []):
                    player_idx = (leader.value + ci) % 4
                    player_char = ['N', 'E', 'S', 'W'][player_idx]
                    if player_char not in card_seats:
                        continue
                    key = f"#{ti:02d}.{ci + 1}"
                    label = f"{key}  {player_char} {self._fmt_card(card)}"
                    evaluations.append((label, 'pending', '…', key))
                    actions_for_claude.append(
                        (key, 'card', (ti, ci, card, player_char, dd.get((ti, ci)))))

        if not actions_for_claude:
            show_modeless(EvaluationOfActionsDialog(self.parent() or self, evaluations))
            return

        prompt = self._build_claude_prompt(seat_char, actions_for_claude)
        claude_text, claude_err = self._run_claude(prompt, [k for k, _kind, _p in actions_for_claude])
        if claude_err == "cancelled":
            return

        if claude_err:
            evaluations = [
                (lbl, 'neutral', f"(AI error: {claude_err})", key)
                for (lbl, _st, _dt, key) in evaluations
            ]
        else:
            verdicts = self._parse_claude_verdicts(claude_text)
            evaluations = [
                (lbl, *verdicts.get(key, ('neutral', '(no verdict)')), key)
                for (lbl, _st, _dt, key) in evaluations
            ]
        dd_of_key = {k: p[4] for (k, kind, p) in actions_for_claude if kind == 'card'}
        evaluations = [(lbl, *self._dd_grade(st, dt, dd_of_key.get(key, False)), key)
                       for (lbl, st, dt, key) in evaluations]
        sys_calls = getattr(self, "_sys_calls", {})
        evaluations = [(lbl, st, self._system_note(sys_calls.get(key), dt), key)
                       for (lbl, st, dt, key) in evaluations]

        show_modeless(EvaluationOfActionsDialog(self.parent() or self, evaluations))
        self.close()

    def _dd_by_card(self) -> dict:
        from . import dd_review
        from backend.models import Seat
        hands = self.original_hands or {}
        contract = getattr(self.board, 'contract', None)
        if (contract is None or not self.tricks
                or any(not hands.get(s) or len(hands[s].cards) != 13 for s in Seat)):
            return {}
        lost = dd_review.compute_lost(hands, self.tricks, contract)
        out = {}
        for ti, t in enumerate(self.tricks, start=1):
            for ci in range(len(t.cards or [])):
                out[(ti, ci)] = {"lost": 0, "best": []}
        start = {}
        n = 0
        for ti, t in enumerate(self.tricks, start=1):
            start[ti] = n
            n += len(t.cards or [])
        for d in lost:
            out[(d["trick"], d["step"] - start[d["trick"]])] = {
                "lost": d["lost"], "best": d["best"],
                "why": dd_review.why_lines(hands, self.tricks, contract, d)}
        return out

    @staticmethod
    def _dd_grade(status, detail, dd):
        if not dd:
            return status, detail
        if dd["lost"]:
            n = dd["lost"]
            best = ", ".join(DealAnalysisDialog._fmt_card(c) for c in dd["best"][:3])
            tag = f"DD \u2212{n} (best {best}): " if best else f"DD \u2212{n}: "
            return ('bad' if status != 'neutral' else 'neutral'), tag + detail
        if status == 'bad':
            return 'neutral', "DD optimal (no trick lost). Claude's doubt: " + detail
        return status, detail

    def _build_claude_prompt(self, seat_char: str, actions) -> str:
        self._sys_calls = {}
        """Build a single prompt that asks Claude to grade every action.

        The shape is deliberately rigid — one line per action — so the
        regex parser in `_parse_claude_verdicts` lines up reliably.
        """
        from backend.models import Seat

        lines = [
            "You are an expert bridge analyst. Grade each action below",
            "from the perspective of the named seat.",
            "",
            "Give one verdict for EVERY action in the action list, keyed by its",
            "identifier (e.g. #03 or #02.4): grade good, questionable or bad, and a",
            "reason of at most 80 characters that names the cards or calls involved.",
            "Base each grade on the facts given below (double-dummy results, the",
            "bidding system's own call); do not invent facts.",
            "",
            "Deal:",
        ]
        if self.board is not None:
            src = self.original_hands or self.board.hands
            for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
                hand = src.get(s)
                if hand is not None:
                    lines.append(f"  {s.to_char()}: {self._fmt_hand(hand)}")
            v = getattr(self.board, 'vulnerability', None)
            d = getattr(self.board, 'dealer', None)
            if v is not None and d is not None:
                lines.append(f"  Dealer: {d.to_char()}    Vul: {v.value}")
        if self.auction:
            lines.append("")
            lines.append("Auction (in dealer order):")
            lines.append("  " + "  ".join(self._fmt_bid(b) for b in self.auction))
        if self.tricks:
            lines.append("")
            lines.append("Play (each trick is `leader: c1 c2 c3 c4`):")
            for ti, t in enumerate(self.tricks, start=1):
                leader = t.leader.to_char() if t.leader is not None else '?'
                cs = " ".join(self._fmt_card(c) for c in (t.cards or []))
                w = (f"  (won by {t.winner.to_char()})"
                     if getattr(t, 'winner', None) is not None else "")
                lines.append(f"  #{ti:02d} {leader}: {cs}{w}")
        try:
            from ui.teaching_view import signalling_conventions_text
            lines.append("")
            lines.extend(signalling_conventions_text().split("\n"))
        except Exception:
            pass
        lines.append("")
        lines.append(f"Seat to grade: {seat_char}"
                     + (" (declarer plays dummy's cards too, so both hands are graded)"
                        if any(kind == 'card' and p[3] != seat_char for _, kind, p in actions)
                        else ""))
        if any(kind == 'card' and p[4] is not None for _, kind, p in actions):
            lines += [
                "",
                "Each card below carries a DOUBLE-DUMMY fact from a solver (all four hands",
                "seen): 'DD optimal' or 'DD loses N trick(s); DD-best here: ...'. These are",
                "exact. Your grade and reason must agree with them: explain WHY a losing card",
                "loses (what the DD-best card achieves) and do not call it right or harmless;",
                "do not call a DD-optimal card a mistake. You may grade a losing card",
                "'questionable' instead of 'bad' when it was a sound single-dummy choice that",
                "only failed on the actual layout (say so).",
                dd_review.DD_LINE_NOTE,
                "Check positions before naming a finesse or a line: in every trick the seats",
                "play clockwise from the leader (N, E, S, W); a finesse against a defender's",
                "honour works only when the finessing card sits in the hand that plays AFTER",
                "that defender, and the lead must come from the other hand, which needs an",
                "entry there.",
            ]
        lines.append("")
        lines.append("Actions:")
        for key, kind, payload in actions:
            if kind == 'bid':
                i_call, bid_str = payload
                lines.append(f"  {key}  bid  {bid_str}")
                sysc = self._system_call(i_call)
                if sysc:
                    lines.append(f"        [the bidding system's own call here: {sysc}]")
                    self._sys_calls[key] = (sysc, bid_str)
            else:
                ti, ci, card, who, dd = payload
                fact = ""
                if dd is not None:
                    if dd["lost"]:
                        best = ", ".join(self._fmt_card(c) for c in dd["best"])
                        fact = (f"  [DD loses {dd['lost']} trick"
                                f"{'s' if dd['lost'] > 1 else ''}; DD-best here: {best}]")
                    else:
                        fact = "  [DD optimal]"
                lines.append(f"  {key}  card  {who} {self._fmt_card(card)} "
                             f"(trick {ti}, position {ci + 1}){fact}")
                if dd is not None and dd["lost"]:
                    lines += ["        " + x for x in dd.get("why", [])]
        return "\n".join(lines)

    @staticmethod
    def _system_note(entry, text):
        if not entry:
            return text
        sysc, played = entry
        sys_call = sysc.split(" (", 1)[0].strip()
        if sys_call == played.strip():
            return text
        return f"System: {sysc}. {text}"

    def _system_call(self, i_call):
        try:
            from backend import native_bidder as nb
            from backend.bidding_systems import get_system
            from backend.config import get_config_manager
            from backend import side_systems
            from backend.models import Seat
            board = self.board
            seat = Seat((board.dealer.value + i_call) % 4)
            src = self.original_hands or board.hands
            hand = src.get(seat)
            if hand is None or not hand.cards:
                return ''
            prefs = get_config_manager().config.preferences
            system = get_system(side_systems.for_seat(seat, None) or prefs.native_bidding_system)
            state = nb.parse_auction(seat=seat, dealer=board.dealer, auction=list(self.auction[:i_call]),
                                     vulnerability=board.vulnerability)
            b = nb.decide_bid(state, nb.evaluate_hand(hand), system=system)
            why = (b.explanation or '').split(' [')[0][:160]
            return f"{self._fmt_bid(b)} ({why})" if why else self._fmt_bid(b)
        except Exception:
            return ''

    @staticmethod
    def _fmt_hand(hand) -> str:
        from backend.models import Suit
        by_suit = {Suit.SPADES: [], Suit.HEARTS: [],
                   Suit.DIAMONDS: [], Suit.CLUBS: []}
        for c in hand.cards:
            by_suit[c.suit].append(c.rank)
        parts = []
        for s, sym in [(Suit.SPADES, '♠'), (Suit.HEARTS, '♥'),
                       (Suit.DIAMONDS, '♦'), (Suit.CLUBS, '♣')]:
            ranks = sorted(by_suit[s], key=lambda r: r.value
                           if hasattr(r, 'value') else 0)
            chars = ''.join(r.to_char() if hasattr(r, 'to_char')
                            else str(r) for r in ranks) or '—'
            parts.append(f"{sym}{chars}")
        return ' '.join(parts)

    def _run_claude(self, prompt: str, keys=None):
        import shutil
        import subprocess
        import threading
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QLabel,
                                     QProgressBar, QApplication, QPushButton)
        from PyQt6.QtGui import QFont

        from backend import local_llm
        ok, _model, why = local_llm.status()
        if not ok:
            return None, "no local model: " + why

        progress = QDialog(self)
        progress.setWindowTitle("Deal Analysis")
        progress.setFixedSize(460, 140)
        p_layout = QVBoxLayout(progress)
        p_label = QLabel("The local model is grading your actions…")
        p_label.setFont(QFont("Arial", 12))
        p_layout.addWidget(p_label)
        p_bar = QProgressBar()
        p_bar.setRange(0, 0)
        p_layout.addWidget(p_bar)
        state = {'cancelled': False, 'done': False, 'proc': None}

        def _cancel():
            if state['done']:
                return
            state['cancelled'] = True
            proc = state['proc']
            if proc is not None and proc.poll() is None:
                try:
                    proc.kill()
                except Exception:
                    pass
        cancel_btn = QPushButton("Cancel")
        cancel_btn.clicked.connect(_cancel)
        progress.rejected.connect(_cancel)
        p_layout.addWidget(cancel_btn)
        progress.show()
        QApplication.processEvents()

        result = {'text': None, 'error': None}

        def _run():
            try:
                want = list(keys or [])
                schema = {"type": "object", "required": ["verdicts"], "properties": {"verdicts": {
                    "type": "array", "minItems": len(want), "items": {
                        "type": "object", "required": ["key", "grade", "reason"], "properties": {
                            "key": {"type": "string", "enum": want} if want else {"type": "string"},
                            "grade": {"type": "string", "enum": ["good", "questionable", "bad"]},
                            "reason": {"type": "string", "maxLength": 120}}}}}}

                def every_key(ans):
                    got = {v.get("key") for v in ans.get("verdicts", [])}
                    missing = [k for k in want if k not in got]
                    return ["no verdict for " + ", ".join(missing)] if missing else []
                ans = local_llm.ask_json(prompt, schema, check=every_key,
                                         system="You are a careful bridge teacher grading a student's actions.")
                result['text'] = "\n".join(f"{v['key']} | {v['grade']} | {v['reason']}" for v in ans["verdicts"])
            except local_llm.LocalLLMError as ex:
                result['error'] = str(ex)
            except Exception as ex:
                result['error'] = f"{ex!r}"

        import time
        t0 = time.monotonic()
        thread = threading.Thread(target=_run, daemon=True)
        thread.start()
        while thread.is_alive() and not state['cancelled']:
            QApplication.processEvents()
            thread.join(timeout=0.1)
            el = int(time.monotonic() - t0)
            try:
                p_label.setText(f"The local model is grading your actions… "
                                f"{el // 60}:{el % 60:02d} (a few minutes)")
            except RuntimeError:
                _cancel()
                break
        state['done'] = True
        try:
            progress.close()
        except RuntimeError:
            pass
        if state['cancelled']:
            return None, "cancelled"
        return result['text'], result['error']

    @staticmethod
    def _parse_claude_verdicts(text: str) -> dict:
        import re
        out = {}
        if not text:
            return out
        line_re = re.compile(
            r"^\s*(#\d+(?:\.\d+)?)\s*\|\s*"
            r"(good|questionable|bad)\s*\|\s*(.+?)\s*$",
            re.IGNORECASE)
        status_map = {
            'good': 'good',
            'questionable': 'neutral',
            'bad': 'bad',
        }
        for ln in text.splitlines():
            m = line_re.match(ln)
            if not m:
                continue
            key, verdict, reason = m.group(1), m.group(2).lower(), m.group(3)
            out[key] = (status_map.get(verdict, 'neutral'), reason)
        return out

    @staticmethod
    def _fmt_bid(bid) -> str:
        try:
            return bid.symbol()
        except Exception:
            return str(bid)

    @staticmethod
    def _fmt_card(card) -> str:
        try:
            sym = {0: '♠', 1: '♥', 2: '♦', 3: '♣'}[card.suit.value]
            return f"{sym} {card.rank.to_char()}"
        except Exception:
            return str(card)

    def _on_help(self):
        from PyQt6.QtWidgets import QMessageBox
        QMessageBox.information(
            self, "Deal Analysis",
            "Pick which actions to analyse (auction, card play, or "
            "both) and for whom. Click Start to walk the chosen "
            "actions and compare each one against the engine's "
            "recommendation — agreement shows green, disagreement "
            "red.")


class EvaluationOfActionsDialog(QDialog):

    def __init__(self, parent=None, evaluations: Optional[List[tuple]] = None):
        super().__init__(parent)
        self.evaluations = evaluations or []
        self.setWindowTitle("Evaluation of actions")
        self.resize(420, 560)
        apply_dialog_style(self)
        self._setup_ui()

    def _setup_ui(self):
        root = QVBoxLayout(self)
        self.table = QTableWidget(len(self.evaluations), 2, self)
        self.table.setHorizontalHeaderLabels(
            ["Action", "Evaluation"])
        self.table.verticalHeader().setVisible(False)
        self.table.setSelectionBehavior(
            QTableWidget.SelectionBehavior.SelectRows)
        self.table.setEditTriggers(
            QTableWidget.EditTrigger.NoEditTriggers)
        header = self.table.horizontalHeader()
        header.setSectionResizeMode(
            0, QHeaderView.ResizeMode.ResizeToContents)
        header.setSectionResizeMode(
            1, QHeaderView.ResizeMode.Stretch)
        for row, entry in enumerate(self.evaluations):
            label, status, detail = entry[0], entry[1], entry[2]
            self.table.setItem(row, 0, QTableWidgetItem(label))
            marker = "●"
            colors = {
                'good': QColor(0, 160, 50),
                'bad': QColor(192, 0, 0),
                'neutral': QColor(180, 140, 0),
                'pending': QColor(140, 140, 140),
            }
            item = QTableWidgetItem(f"{marker}  {detail}")
            item.setForeground(colors.get(status, QColor(128, 128, 128)))
            item.setFont(QFont("Arial", 11, QFont.Weight.Bold))
            self.table.setItem(row, 1, item)
        root.addWidget(self.table)

        btns = QHBoxLayout()
        btns.addStretch()
        close_btn = QPushButton("Close")
        close_btn.setDefault(True)
        close_btn.clicked.connect(self.accept)
        btns.addWidget(close_btn)
        root.addLayout(btns)
