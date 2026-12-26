# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Set

from PyQt6.QtCore import Qt, QThread, QTimer, pyqtSignal
from PyQt6.QtWidgets import (QCheckBox, QComboBox, QDialog, QGridLayout, QHBoxLayout, QLabel,
                             QPushButton, QScrollArea, QVBoxLayout, QWidget)

from backend import whatif_bid as wb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

from .dialog_style import apply_dialog_style
from .replay_view import MiniHandWidget

TRY_CALL_LABEL = "Try another call…"
TRY_CALL_TIP = ("Change one of your calls in this auction and bid on: biq makes the other calls "
                "(and says why), you make yours. The new contract is scored double dummy on this "
                "deal against the contract reached at the table, and you can play it out.")

_SYM = {Suit.SPADES: "♠", Suit.HEARTS: "♥", Suit.DIAMONDS: "♦", Suit.CLUBS: "♣"}
_COL = {Suit.SPADES: "#000000", Suit.HEARTS: "#d01010", Suit.DIAMONDS: "#d01010", Suit.CLUBS: "#000000"}


def call_html(b: Bid) -> str:
    if b.is_pass:
        return "Pass"
    if b.is_double:
        return '<span style="color:#c62828"><b>X</b></span>'
    if b.is_redouble:
        return '<span style="color:#1565c0"><b>XX</b></span>'
    if b.suit == Suit.NOTRUMP:
        return f"{b.level}NT"
    return f'{b.level}<span style="color:{_COL[b.suit]}">{_SYM[b.suit]}</span>'


def contract_html(c) -> str:
    if c is None:
        return "passed out"
    s = "NT" if c.suit == Suit.NOTRUMP else f'<span style="color:{_COL[c.suit]}">{_SYM[c.suit]}</span>'
    x = "XX" if c.redoubled else ("X" if c.doubled else "")
    return f"{c.level}{s}{x} by {c.declarer.to_char()}"


def user_call_steps(record: List[Bid], dealer: Seat, controlled: Set[Seat]) -> List[int]:
    return [i for i in range(len(record)) if Seat((dealer.value + i) % 4) in controlled]


_RUNNING: set = set()


class _CallWorker(QThread):
    done = pyqtSignal(int, object, str)

    def __init__(self, auction: wb.WhatIfAuction, gen: int, seat: Optional[Seat] = None):
        super().__init__(None)
        import copy
        self.auction, self.gen, self.seat = copy.deepcopy(auction), gen, seat
        _RUNNING.add(self)
        self.finished.connect(lambda: _RUNNING.discard(self))

    def run(self):
        bid, why = None, ""
        try:
            self.auction.set_systems()
            bid, why = self.auction.biq_call(self.seat)
        except Exception as e:
            bid, why = None, str(e)
        self.done.emit(self.gen, bid, why)


class WhatIfBidDialog(QDialog):

    def __init__(self, hands: Dict[Seat, Hand], dealer: Seat, vulnerability, record_auction: List[Bid],
                 controlled: Set[Seat], step: Optional[int] = None, ns_system: str = "",
                 ew_system: str = "", board_number: int = 1, record_contract=None,
                 record_declarer_tricks: Optional[int] = None, record_tricks=None, title: str = "",
                 parent=None):
        super().__init__(parent)
        self.setWindowTitle("Try another call" + (f" — {title}" if title else ""))
        apply_dialog_style(self)
        self._hands = hands
        self._record = list(record_auction or [])
        self._controlled = set(controlled)
        self._rec_contract = record_contract
        self._rec_decl = record_declarer_tricks
        self._rec_tricks = record_tricks or []
        self._args = dict(hands=hands, dealer=dealer, vulnerability=vulnerability,
                          record_auction=self._record, controlled=self._controlled,
                          ns_system=ns_system, ew_system=ew_system, board_number=board_number)
        self._steps = user_call_steps(self._record, dealer, self._controlled)
        if step is None:
            step = self._steps[0] if self._steps else len(self._record)
        self._gen = 0
        self._worker = None
        self._hint = None
        self._hint_worker = None
        self._rec_res = None
        self._build_ui()
        self.resize(980, 860)
        self._branch(step)

    def _build_ui(self):
        lay = QVBoxLayout(self)
        lay.setSpacing(6)
        self.head = QLabel("")
        self.head.setTextFormat(Qt.TextFormat.RichText)
        self.head.setWordWrap(True)
        self.head.setStyleSheet("QLabel { background:#e0e8f0; border:1px solid #a0a0a0;"
                                " border-radius:4px; padding:6px; }")
        lay.addWidget(self.head)

        pick = QHBoxLayout()
        pick.addWidget(QLabel("Change my call:"))
        self.branch_combo = QComboBox()
        seat0 = self._args["dealer"]
        for i in self._steps:
            seat = Seat((seat0.value + i) % 4)
            rnd = i // 4 + 1
            self.branch_combo.addItem(f"{seat.to_char()}'s call {wb.call_text(self._record[i])} "
                                      f"(round {rnd})", i)
        self.branch_combo.currentIndexChanged.connect(
            lambda _i: self._branch(self.branch_combo.currentData()))
        pick.addWidget(self.branch_combo)
        pick.addStretch()
        self.all_hands = QCheckBox("Show all four hands")
        self.all_hands.setToolTip("The hands you did not see at the table (the hand is over, so "
                                  "they may be looked at now).")
        self.all_hands.toggled.connect(lambda _b: self._render())
        pick.addWidget(self.all_hands)
        lay.addLayout(pick)

        mid = QHBoxLayout()
        hands_box = QWidget()
        g = QGridLayout(hands_box)
        self.hw = {s: MiniHandWidget(s) for s in Seat}
        for s, (r, c) in {Seat.NORTH: (0, 1), Seat.WEST: (1, 0), Seat.EAST: (1, 2),
                          Seat.SOUTH: (2, 1)}.items():
            g.addWidget(self.hw[s], r, c)
        mid.addWidget(hands_box, stretch=3)

        right = QVBoxLayout()
        self.auction_lbl = QLabel("")
        self.auction_lbl.setTextFormat(Qt.TextFormat.RichText)
        self.auction_lbl.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        self.auction_lbl.setStyleSheet("QLabel { background:#ffffff; border:1px solid #c0c0c0;"
                                       " border-radius:4px; padding:6px; }")
        right.addWidget(self.auction_lbl, stretch=1)
        box = QWidget()
        bg = QGridLayout(box)
        bg.setSpacing(2)
        self.bid_btns = []
        strains = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]
        for lvl in range(1, 8):
            for j, s in enumerate(strains):
                b = Bid(level=lvl, suit=s)
                btn = QPushButton(f"{lvl}{'NT' if s == Suit.NOTRUMP else _SYM[s]}")
                if s in (Suit.HEARTS, Suit.DIAMONDS):
                    btn.setStyleSheet("QPushButton { color:#d01010; }")
                btn.setMinimumWidth(46)
                btn.clicked.connect(lambda _c=False, bb=b: self._on_user_call(bb))
                bg.addWidget(btn, lvl - 1, j)
                self.bid_btns.append((b, btn))
        for b, txt, col, span in [(Bid.make_pass(), "Pass", 0, 3), (Bid.make_double(), "X", 3, 1),
                                  (Bid.make_redouble(), "XX", 4, 1)]:
            btn = QPushButton(txt)
            btn.clicked.connect(lambda _c=False, bb=b: self._on_user_call(bb))
            bg.addWidget(btn, 7, col, 1, span)
            self.bid_btns.append((b, btn))
        right.addWidget(box)
        mid.addLayout(right, stretch=2)
        lay.addLayout(mid, stretch=1)

        self.status = QLabel("")
        self.status.setTextFormat(Qt.TextFormat.RichText)
        self.status.setWordWrap(True)
        self.status.setMinimumHeight(48)
        lay.addWidget(self.status)
        self.reasons = QLabel("")
        self.reasons.setTextFormat(Qt.TextFormat.RichText)
        self.reasons.setWordWrap(True)
        self.reasons.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        sc = QScrollArea()
        sc.setWidgetResizable(True)
        sc.setWidget(self.reasons)
        sc.setMaximumHeight(150)
        sc.setFrameShape(QScrollArea.Shape.NoFrame)
        lay.addWidget(sc)

        bar = QHBoxLayout()
        bar.addStretch()
        self.play_btn = QPushButton("Play it out…")
        self.play_btn.setToolTip("Play the new contract from the opening lead: you play your side's "
                                 "cards, biq the others; every card shows its double-dummy tricks.")
        self.play_btn.clicked.connect(self._on_play)
        bar.addWidget(self.play_btn)
        self.undo_btn = QPushButton("Undo my last call")
        self.undo_btn.clicked.connect(self._on_undo)
        bar.addWidget(self.undo_btn)
        self.restart_btn = QPushButton("Restart")
        self.restart_btn.setToolTip("Back to the call this branch started from.")
        self.restart_btn.clicked.connect(lambda: self._branch(self.auction.start))
        bar.addWidget(self.restart_btn)
        close = QPushButton("Close")
        close.clicked.connect(self.close)
        bar.addWidget(close)
        lay.addLayout(bar)

    def _busy(self) -> bool:
        return self._worker is not None and self._worker.isRunning()

    def _branch(self, step: int):
        self._gen += 1
        self._worker = None
        self.auction = wb.WhatIfAuction(step=step, **self._args)
        i = self.branch_combo.findData(step)
        if i >= 0 and i != self.branch_combo.currentIndex():
            self.branch_combo.blockSignals(True)
            self.branch_combo.setCurrentIndex(i)
            self.branch_combo.blockSignals(False)
        self._hint = None
        if self.auction.user_to_call():
            self._hint_worker = _CallWorker(self.auction, self._gen)
            self._hint_worker.done.connect(self._on_hint)
            self._hint_worker.start()
        if self._rec_res is None:
            try:
                self._rec_res = self.auction.record_result() or {}
            except Exception:
                self._rec_res = {}
        self._advance()

    def _on_hint(self, gen, bid, why):
        if gen != self._gen or bid is None:
            return
        self._hint = (bid, why)
        self._render()

    def _advance(self):
        self._render()
        if self.auction.finished() or self.auction.user_to_call():
            return
        self._gen += 1
        self._worker = _CallWorker(self.auction, self._gen)
        self._worker.done.connect(self._on_biq_call)
        self._worker.start()
        self._render()

    def _on_biq_call(self, gen, bid, why):
        if gen != self._gen:
            return
        self._worker = None
        if bid is None:
            self.status.setText(f'<span style="color:#c62828">biq could not choose a call: {why}</span>')
            return
        try:
            self.auction.call(bid, "biq", why)
        except ValueError:
            self.auction.call(Bid.make_pass(), "biq", "(its call was not legal here: pass)")
        self._render()
        QTimer.singleShot(250, self._advance)

    def _on_user_call(self, bid: Bid):
        if self._busy() or not self.auction.user_to_call() or not self.auction.is_legal(bid):
            return
        self.auction.call(bid, "you")
        self._advance()

    def _on_undo(self):
        self._gen += 1
        self._worker = None
        if self.auction.undo():
            self._advance()

    def _on_play(self):
        c = self.auction.contract()
        if c is None:
            return
        from .whatif_dialog import open_whatif
        from backend import whatif_play as wp
        open_whatif(self, self._hands, c, self.auction.bids(), [], 0,
                    board_number=self._args["board_number"],
                    vulnerability=self._args["vulnerability"],
                    title="new contract " + c.to_str() + " by " + c.declarer.to_char(),
                    controlled=wp.controlled_seats(c, self._controlled))

    def closeEvent(self, ev):
        self._gen += 1
        for w in (self._worker, self._hint_worker):
            if w is not None:
                try:
                    w.done.disconnect()
                except (TypeError, RuntimeError):
                    pass
        self._worker = None
        super().closeEvent(ev)

    def _render(self):
        a = self.auction
        dealer = self._args["dealer"]
        vul = self._args["vulnerability"]
        to_call = a.to_call()
        user_turn = (not self._busy()) and a.user_to_call()

        rec = self._rec_res or {}
        rc = rec.get("contract", self._rec_contract)
        rec_txt = f"At the table: <b>{contract_html(rc)}</b>"
        if self._rec_decl is not None and rc is not None:
            rec_txt += f", made {self._rec_decl} tricks"
        if rec.get("tricks") is not None and rc is not None:
            rec_txt += f" (double dummy {rec['tricks']})"
        vul_txt = getattr(vul, "value", "None") if vul is not None else "None"
        branch = a.start
        bseat = Seat((dealer.value + branch) % 4)
        rec_call = (wb.call_text(self._record[branch]) if branch < len(self._record) else "—")
        hint = ""
        if self._hint is not None:
            hint = (f"<br>biq would call <b>{call_html(self._hint[0])}</b> here"
                    + (f": {self._hint[1]}" if self._hint[1] else "."))
        self.head.setText(
            f'<span style="font-size:15px">Dealer {dealer.to_char()}, vulnerable: {vul_txt}. '
            f'Systems: N/S {a.system_for(Seat.NORTH)}, E/W {a.system_for(Seat.EAST)}. {rec_txt}.<br>'
            f'Branch: <b>{bseat.to_char()}</b>\'s call in round {branch // 4 + 1} '
            f'(the table: <b>{rec_call}</b>). You call for '
            f'{", ".join(s.to_char() for s in sorted(self._controlled, key=lambda s: s.value))}; '
            f'biq for the others.{hint}</span>')

        show_all = self.all_hands.isChecked()
        for s in Seat:
            shown = show_all or s in self._controlled
            if shown:
                self.hw[s].set_hand(self._hands[s], [], [], None, None, None)
            self.hw[s].setVisible(shown)

        cols = [Seat.WEST, Seat.NORTH, Seat.EAST, Seat.SOUTH]
        cells = [""] * cols.index(dealer)
        for i, (seat, b, who, _r) in enumerate(a.calls):
            txt = call_html(b)
            if who == "record":
                cells.append(f'<span style="color:#888">{txt}</span>')
            elif who == "you":
                cells.append(f'<b><u>{txt}</u></b>')
            else:
                cells.append(f"<b>{txt}</b>")
        if to_call is not None:
            cells.append('<span style="color:#1565c0">?</span>')
        rows = ['<tr>' + "".join(f'<th style="padding:2px 14px">{s.to_char()}'
                                 f'{" (you)" if s in self._controlled else ""}</th>' for s in cols) + '</tr>']
        for k in range(0, len(cells), 4):
            rows.append("<tr>" + "".join(f'<td align="center" style="font-size:17px;padding:2px 14px">{c}</td>'
                                         for c in cells[k:k + 4]) + "</tr>")
        table_auc = " ".join(call_html(x) for x in self._record)
        self.auction_lbl.setText('<table cellspacing="0">' + "".join(rows) + "</table>"
                                 '<br><span style="font-size:12px;color:#666">grey = the table\'s calls; '
                                 '<u>underlined</u> = yours; bold = biq\'s</span>'
                                 f'<br><span style="font-size:13px">The table\'s auction (dealer {dealer.to_char()}): '
                                 f'{table_auc}</span>')

        legal = a.legal() if user_turn else []
        for b, btn in self.bid_btns:
            btn.setEnabled(any(wb._same_call(b, x) for x in legal))

        out = []
        for seat, b, who, why in a.calls[a.start:]:
            if who == "biq":
                out.append(f"{seat.to_char()} {call_html(b)}: {why or '(no reason given)'}")
        self.reasons.setText('<span style="font-size:14px">' + "<br>".join(out) + "</span>")

        res = a.result() if a.finished() else None
        if res is not None:
            c, t = res["contract"], res["tricks"]
            if c is None:
                new_txt = "passed out (0)"
            else:
                need = c.target_tricks()
                v = "?" if t is None else ("made" if t == need else (f"+{t - need}" if t > need else f"down {need - t}"))
                new_txt = f"{contract_html(c)}: double dummy {t} tricks, {v} ({res['ns']:+d} N/S)" if t is not None \
                    else f"{contract_html(c)}"
            side_ns = next(iter(self._controlled)).is_ns() if self._controlled else True
            cmp = ""
            if rec and rec.get("ns") is not None and res.get("ns") is not None:
                imps = wb.imps_for(side_ns, res["ns"], rec["ns"])
                col = "#0b7a0b" if imps > 0 else ("#c62828" if imps < 0 else "#333")
                cmp = (f'<br>The table\'s {contract_html(rec.get("contract"))} scored the same way: '
                       f'{rec["ns"]:+d} N/S. Your auction: <b style="color:{col}">{imps:+d} IMP</b> '
                       f'for your side (both double dummy).')
            self.status.setText(f'<span style="font-size:16px"><b>Final contract: {new_txt}.</b>{cmp} '
                                f'Undo, Restart or pick another call to try again.</span>')
        elif self._busy():
            self.status.setText(f'<span style="font-size:16px;color:#555">biq is choosing '
                                f'{to_call.to_char()}\'s call…</span>')
        elif user_turn:
            self.status.setText(f'<span style="font-size:16px"><b>Your call for {to_call.to_char()}.</b> '
                                f'Pick it in the bidding box.</span>')
        else:
            self.status.setText("")
        self.undo_btn.setEnabled(any(w == "you" for _s, _b, w, _r in a.calls[a.start:]))
        self.play_btn.setEnabled(res is not None and res.get("contract") is not None)


def open_whatif_bid(parent, hands, dealer, vulnerability, record_auction, step=None, ns_system="",
                    ew_system="", board_number=1, record_contract=None, record_declarer_tricks=None,
                    title="", controlled: Optional[Set[Seat]] = None):
    from PyQt6.QtWidgets import QMessageBox
    if any(not hands.get(s) or len(hands[s].cards) != 13 for s in Seat) or dealer is None:
        QMessageBox.information(parent, "Try another call",
                                "This board can't be re-bid: it needs all four hands and the dealer.")
        return None
    if controlled is None:
        from .whatif_dialog import human_seats
        controlled = human_seats(parent)
    if vulnerability is None:
        from backend.models import BoardState
        _d, vulnerability = BoardState._board_dealer_vuln(board_number or 1)
    try:
        dlg = WhatIfBidDialog(hands, dealer, vulnerability, record_auction, controlled, step=step,
                              ns_system=ns_system, ew_system=ew_system, board_number=board_number,
                              record_contract=record_contract,
                              record_declarer_tricks=record_declarer_tricks, title=title, parent=parent)
    except Exception as e:
        QMessageBox.warning(parent, "Try another call", f"Could not start: {e}")
        return None
    from .dialog_style import show_modeless
    show_modeless(dlg)
    return dlg
