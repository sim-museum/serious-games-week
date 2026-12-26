# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Set

from PyQt6.QtCore import Qt, QThread, QTimer, pyqtSignal
from PyQt6.QtWidgets import (QComboBox, QDialog, QFrame, QGridLayout, QHBoxLayout, QLabel,
                             QPushButton, QVBoxLayout, QWidget)

from backend import whatif_play as wp
from backend.models import Card, Hand, Seat, Suit, Trick

from . import dd_review
from .dialog_style import apply_dialog_style
from .replay_view import MiniHandWidget

TRY_LABEL = "Try another card…"
TRY_TIP = ("Play on from here with a card of your choice: you play your side's cards (click one), "
           "biq plays the other hands. Every card carries its double-dummy trick count, so you can "
           "see why a card you did not pick was better. A click on one of your cards on the review "
           "table starts the same thing with that card.")


def human_seats(widget) -> Set[Seat]:
    try:
        from backend.models import PlayerType
        w = widget
        while w is not None:
            ctl = getattr(w, "controller", None)
            players = getattr(ctl, "players", None) if ctl is not None else None
            if players:
                seats = {s for s, p in players.items() if p.player_type == PlayerType.HUMAN}
                if seats:
                    return seats
            w = w.parent() if hasattr(w, "parent") else None
    except Exception:
        pass
    return {Seat.SOUTH}


def next_user_step(record_tricks: List[Trick], step: int, controlled: Set[Seat]) -> int:
    k = 0
    for t in record_tricks:
        for i, _c in enumerate(t.cards):
            if k >= step and Seat((t.leader.value + i) % 4) in controlled:
                return k
            k += 1
    return step


def can_try(hands: Dict[Seat, Hand], contract) -> bool:
    return contract is not None and all(hands.get(s) and len(hands[s].cards) == 13 for s in Seat)


_RUNNING: set = set()


class _CardWorker(QThread):
    done = pyqtSignal(int, object)

    def __init__(self, line: wp.WhatIfLine, gen: int, dd_all: bool = False):
        super().__init__(None)
        import copy
        self.line, self.gen, self.dd_all = copy.deepcopy(line), gen, dd_all
        _RUNNING.add(self)
        self.finished.connect(lambda: _RUNNING.discard(self))

    def run(self):
        card = None
        try:
            if self.line.others == wp.BIQ and not self.dd_all:
                try:
                    from backend.config import get_config_manager
                    from backend import bid_sim, side_systems
                    prefs = get_config_manager().config.preferences
                    side_systems.set_from_prefs(prefs)
                    bid_sim.set_table_system_from_prefs(prefs)
                except Exception:
                    pass
            card = self.line.dd_card() if self.dd_all else self.line.next_other_card()
        except Exception:
            card = None
        self.done.emit(self.gen, card)


class WhatIfDialog(QDialog):

    PAUSE_MS = 700

    def __init__(self, hands: Dict[Seat, Hand], contract, auction, record_tricks: List[Trick],
                 step: int, controlled: Set[Seat], board_number: int = 1, vulnerability=None,
                 record_declarer_tricks: Optional[int] = None, first_card: Optional[Card] = None,
                 title: str = "", parent=None):
        super().__init__(parent)
        self.setWindowTitle("Try another card" + (f" — {title}" if title else ""))
        apply_dialog_style(self)
        self._rec = list(record_tricks)
        self._rec_decl = record_declarer_tricks
        self._controlled = set(controlled)
        if first_card is None:
            step = next_user_step(self._rec, step, self._controlled)
        self._args = dict(hands=hands, contract=contract, auction=auction, record_tricks=self._rec,
                          step=step, controlled=self._controlled, board_number=board_number,
                          vulnerability=vulnerability)
        self.line = wp.WhatIfLine(**self._args)
        self._recorded = self._record_card_at(step)
        self._gen = 0
        self._worker = None
        self._auto = False
        self._last_trick: Optional[Trick] = None
        self._build_ui()
        self.resize(900, 820)
        if first_card is not None:
            QTimer.singleShot(0, lambda: self._on_card(first_card))
        else:
            QTimer.singleShot(0, self._advance)

    def _record_card_at(self, step: int):
        k = 0
        for t in self._rec:
            for i, c in enumerate(t.cards):
                if k == step:
                    return Seat((t.leader.value + i) % 4), c
                k += 1
        return None

    def _build_ui(self):
        lay = QVBoxLayout(self)
        lay.setSpacing(6)
        c = self.line.contract
        self.head = QLabel("")
        self.head.setTextFormat(Qt.TextFormat.RichText)
        self.head.setWordWrap(True)
        self.head.setStyleSheet("QLabel { background:#e0e8f0; border:1px solid #a0a0a0;"
                                " border-radius:4px; padding:6px; }")
        lay.addWidget(self.head)

        table = QFrame()
        table.setObjectName("wiTable")
        table.setStyleSheet("QFrame#wiTable { background:#f8f8f8; border:1px solid #a0a0a0;"
                            " border-radius:4px; }")
        grid = QGridLayout(table)
        self.hw = {s: MiniHandWidget(s) for s in Seat}
        for s, (r, col) in {Seat.NORTH: (0, 1), Seat.WEST: (1, 0), Seat.EAST: (1, 2),
                            Seat.SOUTH: (2, 1)}.items():
            grid.addWidget(self.hw[s], r, col)
            self.hw[s].card_clicked.connect(self._on_card)
        centre = QFrame()
        centre.setObjectName("wiCentre")
        centre.setStyleSheet("QFrame#wiCentre { background:#e8ece8; border:1px solid #c0c0c0;"
                             " border-radius:4px; min-width:190px; min-height:200px; }")
        cl = QVBoxLayout(centre)
        cl.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.trick_lbl = QLabel("")
        self.trick_lbl.setTextFormat(Qt.TextFormat.RichText)
        self.trick_lbl.setAlignment(Qt.AlignmentFlag.AlignHCenter)
        cl.addWidget(self.trick_lbl)
        grid.addWidget(centre, 1, 1)
        lay.addWidget(table, stretch=1)

        self.status = QLabel("")
        self.status.setTextFormat(Qt.TextFormat.RichText)
        self.status.setWordWrap(True)
        self.status.setMinimumHeight(44)
        lay.addWidget(self.status)
        self.log = QLabel("")
        self.log.setTextFormat(Qt.TextFormat.RichText)
        self.log.setWordWrap(True)
        self.log.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        from PyQt6.QtWidgets import QScrollArea
        sc = QScrollArea()
        sc.setWidgetResizable(True)
        sc.setWidget(self.log)
        sc.setMaximumHeight(130)
        sc.setFrameShape(QScrollArea.Shape.NoFrame)
        lay.addWidget(sc)

        bar = QHBoxLayout()
        bar.addWidget(QLabel("Other hands:"))
        self.others = QComboBox()
        self.others.addItem("biq (as at the table)", wp.BIQ)
        self.others.addItem("double dummy (best play)", wp.DD)
        self.others.setToolTip("biq plays the hands you don't control the way it plays at the table "
                               "(it sees only what that seat sees), or every one of their cards is a "
                               "double-dummy best card (all four hands seen): the line that shows why "
                               "the solver's card is best.")
        self.others.currentIndexChanged.connect(self._on_others)
        bar.addWidget(self.others)
        bar.addStretch()
        self.auto_btn = QPushButton("Play the rest double dummy ⏩")
        self.auto_btn.setToolTip("Finish the hand from here with a double-dummy best card for every "
                                 "hand, yours included, one trick at a time: the line that shows where "
                                 "the tricks come from. Click again to stop; Undo takes it back.")
        self.auto_btn.clicked.connect(self._on_auto)
        bar.addWidget(self.auto_btn)
        self.undo_btn = QPushButton("Undo my last card")
        self.undo_btn.clicked.connect(self._on_undo)
        bar.addWidget(self.undo_btn)
        self.restart_btn = QPushButton("Restart")
        self.restart_btn.setToolTip("Back to the position this line started from.")
        self.restart_btn.clicked.connect(self._on_restart)
        bar.addWidget(self.restart_btn)
        close = QPushButton("Close")
        close.clicked.connect(self.close)
        bar.addWidget(close)
        lay.addLayout(bar)
        self._render()

    def _busy(self) -> bool:
        return self._worker is not None and self._worker.isRunning()

    def _advance(self):
        if self.line.finished():
            self._auto = False
        self._render()
        if self.line.finished() or (self.line.user_to_play() and not self._auto):
            return
        self._gen += 1
        self._worker = _CardWorker(self.line, self._gen, dd_all=self._auto)
        self._worker.done.connect(self._on_other_card)
        self._worker.start()
        self._render()

    def _on_other_card(self, gen: int, card):
        if gen != self._gen:
            return
        self._worker = None
        if card is None:
            self.status.setText('<span style="color:#c62828">biq could not choose a card here.</span>')
            return
        who = "dd" if (self._auto or self.line.others == wp.DD) else "biq"
        self._play(card, who)

    def _on_card(self, card: Card):
        if self._busy() or not self.line.user_to_play():
            return
        if not any(c.suit == card.suit and c.rank == card.rank for c in self.line.legal()):
            return
        self._play(card, "you")

    def _play(self, card: Card, who: str):
        try:
            self.line.play(card, who)
        except ValueError:
            return
        last = self.line.tricks[-1]
        if len(last.cards) == 4:
            self._last_trick = last
            self._render()
            QTimer.singleShot(self.PAUSE_MS, self._after_trick)
            return
        self._last_trick = None
        self._advance()

    def _after_trick(self):
        self._last_trick = None
        self._advance()

    def _stop_worker(self):
        self._gen += 1
        self._worker = None

    def _on_auto(self):
        if self._auto:
            self._auto = False
            self._stop_worker()
            QTimer.singleShot(0, self._advance)
            return
        if self.line.finished():
            return
        self._auto = True
        if not self._busy() and self._last_trick is None:
            self._stop_worker()
            self._advance()
        else:
            self._stop_worker()
            if self._last_trick is None:
                QTimer.singleShot(0, self._advance)
        self._render()

    def _on_undo(self):
        self._auto = False
        self._stop_worker()
        self._last_trick = None
        if self.line.undo():
            self._render()
        self._advance()

    def _on_restart(self):
        self._auto = False
        self._stop_worker()
        self._last_trick = None
        mode = self.line.others
        self.line = wp.WhatIfLine(**self._args, others=mode)
        self._advance()

    def _on_others(self, _i):
        self.line.others = self.others.currentData()
        if self._busy():
            self._stop_worker()
            QTimer.singleShot(0, self._advance)

    def closeEvent(self, ev):
        w = self._worker
        self._stop_worker()
        if w is not None:
            try:
                w.done.disconnect()
            except (TypeError, RuntimeError):
                pass
        super().closeEvent(ev)

    def _render(self):
        line = self.line
        c = line.contract
        need = c.target_tricks()
        to_play = line.to_play()
        dd = None if self._last_trick is not None else line.dd()
        decl, defs = line.tricks_won()

        tno = line.start // 4 + 1
        rec = self._recorded
        rec_txt = (f"the record played {rec[0].to_char()} {dd_review.card_html(rec[1])}"
                   if rec else "end of the record")
        start_dd = line.start_dd
        self.head.setText(
            f'<span style="font-size:16px"><b>{c.to_str()} by {c.declarer.to_char()}</b> — '
            f'line from trick {tno} ({rec_txt}). You play {", ".join(s.to_char() for s in sorted(self._controlled, key=lambda s: s.value))}; '
            f'other hands: {"biq" if line.others == wp.BIQ else "double dummy"}.<br>'
            f'Double dummy at that point: declarer {start_dd if start_dd is not None else "?"} '
            f'(needs {need})'
            + (f'; the record made {self._rec_decl}' if self._rec_decl is not None else "")
            + '.</span>')

        played = {s: [] for s in Seat}
        winners = {s: [] for s in Seat}
        for t in line.tricks:
            for i, card in enumerate(t.cards):
                played[Seat((t.leader.value + i) % 4)].append(card)
            if len(t.cards) == 4 and t.winner is not None:
                winners[t.winner].append(t.cards[(t.winner.value - t.leader.value) % 4])
        user_turn = (self._last_trick is None and not self._busy() and line.user_to_play())
        legal = {(x.suit, x.rank) for x in line.legal()} if user_turn else set()
        for s in Seat:
            self.hw[s].set_hand(line.hands13[s], played[s], winners[s],
                                dd[1] if (dd and dd[0] == s) else None, None,
                                legal if (user_turn and s == to_play) else None)

        t = self._last_trick or (line.tricks[-1] if line.tricks and len(line.tricks[-1].cards) < 4 else None)
        who_of = {}
        k = 0
        for tr in line.tricks:
            for card in tr.cards:
                who_of[id(tr), card.suit, card.rank] = line.played[k][2]
                k += 1
        if t is None:
            n = len([x for x in line.tricks if len(x.cards) == 4]) + 1
            self.trick_lbl.setText(f'<span style="font-size:18px"><b>Trick {min(n, 13)}</b></span>'
                                   '<br><span style="font-size:16px">(lead)</span>'
                                   if not line.finished() else
                                   '<span style="font-size:18px"><b>Complete</b></span>')
        else:
            n = line.tricks.index(t) + 1
            rows = []
            for i, card in enumerate(t.cards):
                seat = Seat((t.leader.value + i) % 4)
                who = who_of.get((id(t), card.suit, card.rank), "")
                tag = {"you": "you", "biq": "biq", "dd": "DD", "record": "record"}.get(who, who)
                win = (len(t.cards) == 4 and seat == t.winner)
                rows.append(f'<tr><td style="font-size:17px">{seat.to_char()}:&nbsp;</td>'
                            f'<td style="font-size:17px">{"<b>" if win else ""}'
                            f'{dd_review.card_html(card)}{"</b>" if win else ""}</td>'
                            f'<td style="font-size:12px;color:#666">&nbsp;{tag}</td></tr>')
            head = f"Trick {n}" + (f" — won by {t.winner.to_char()}" if len(t.cards) == 4 else "")
            self.trick_lbl.setText(f'<span style="font-size:18px"><b>{head}</b></span>'
                                   '<table cellspacing="2" align="center">' + "".join(rows) + "</table>")

        if line.finished():
            res = decl - need
            verdict = ("made" if res == 0 else (f"made +{res}" if res > 0 else f"down {-res}"))
            cmp = []
            if start_dd is not None:
                cmp.append(f"double dummy at the branch {start_dd}")
            if self._rec_decl is not None:
                cmp.append(f"the record {self._rec_decl}")
            self.status.setText(
                f'<span style="font-size:16px"><b>This line: declarer {decl} tricks, {verdict}.</b> '
                + (f'({"; ".join(cmp)}.)' if cmp else "") + ' Undo or Restart to try another way.</span>')
        elif self._auto:
            self.status.setText('<span style="font-size:16px;color:#555">Playing the rest double dummy '
                                '(every hand\'s best card)…</span>')
        elif self._busy():
            self.status.setText(f'<span style="font-size:16px;color:#555">{"biq" if line.others == wp.BIQ else "The solver"} '
                                f'is choosing {to_play.to_char()}\'s card…</span>')
        elif user_turn:
            now = line.declarer_dd()
            col = "#0b7a0b" if (now is not None and now >= need) else "#c62828"
            self.status.setText(
                f'<span style="font-size:16px"><b>Your turn: {to_play.to_char()} to play.</b> Click a card. '
                f'Numbers = tricks for your side if you play that card, double dummy '
                f'(<span style="color:#0b7a0b">best</span>, <span style="color:#c62828">gives tricks away</span>). '
                f'Declarer can take <b style="color:{col}">{now if now is not None else "?"}</b> from here '
                f'(needs {need}). Tricks so far: declarer {decl}, defence {defs}.</span>')
        else:
            self.status.setText(f'<span style="font-size:16px">Tricks so far: declarer {decl}, '
                                f'defence {defs}.</span>')

        out = []
        k = 0
        for i, tr in enumerate(line.tricks, 1):
            cells = []
            for j, card in enumerate(tr.cards):
                seat = Seat((tr.leader.value + j) % 4)
                txt = f"{seat.to_char()} {dd_review.card_html(card)}"
                cells.append(f"<b>{txt}</b>" if k >= line.start else f'<span style="color:#888">{txt}</span>')
                k += 1
            if i >= tno:
                out.append(f"{i}: " + " ".join(cells))
        self.log.setText('<span style="font-size:14px">' + "<br>".join(out) + "</span>")
        self.undo_btn.setEnabled(any(w == "you" for _s, _c, w in line.played[line.start:]))
        self.auto_btn.setText("Stop ⏸" if self._auto else "Play the rest double dummy ⏩")
        self.auto_btn.setEnabled(self._auto or not line.finished())


def open_whatif(parent, hands, contract, auction, record_tricks, step, board_number=1,
                vulnerability=None, record_declarer_tricks=None, first_card=None, title="",
                controlled: Optional[Set[Seat]] = None):
    from PyQt6.QtWidgets import QMessageBox
    if not can_try(hands, contract):
        QMessageBox.information(parent, "Try another card",
                                "This board can't be played on: it needs the contract and all four "
                                "hands.")
        return None
    if controlled is None:
        controlled = wp.controlled_seats(contract, human_seats(parent))
    try:
        dlg = WhatIfDialog(hands, contract, auction, record_tricks, step, controlled,
                           board_number=board_number, vulnerability=vulnerability,
                           record_declarer_tricks=record_declarer_tricks, first_card=first_card,
                           title=title, parent=parent)
    except Exception as e:
        QMessageBox.warning(parent, "Try another card", f"Could not start the line: {e}")
        return None
    from .dialog_style import show_modeless
    show_modeless(dlg)
    return dlg
