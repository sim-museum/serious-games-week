# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from typing import List, Optional

from PyQt6.QtWidgets import (
    QDialog, QVBoxLayout, QHBoxLayout, QLabel, QPushButton, QFrame,
    QGridLayout, QWidget, QSplitter, QApplication, QCheckBox
)
from PyQt6.QtCore import Qt, QTimer, pyqtSignal
from PyQt6.QtGui import QFont

from . import dd_review
from .dialog_style import apply_dialog_style
from .replay_view import MiniHandWidget
from backend.models import (
    BenBoardRun, Seat, Suit, Card, Trick
)


class _ReplayPanel(QWidget):

    TRICK_FS = 22
    jump = pyqtSignal(int)
    try_card = pyqtSignal(int, object)

    def __init__(self, run: BenBoardRun, title: str, parent=None):
        super().__init__(parent)
        self.title = title
        self.controlled = set()
        self.fallback_hands = {}
        self.run = run
        self.lost = None
        self._lost_keys = set()

        layout = QVBoxLayout(self)
        layout.setContentsMargins(4, 4, 4, 4)
        layout.setSpacing(6)

        self.header = header = QFrame()
        header.setStyleSheet(
            "QFrame { background-color: #e0e8f0; border: 1px solid #a0a0a0;"
            " border-radius: 4px; padding: 2px; }"
        )
        h_layout = QHBoxLayout(header)
        h_layout.setContentsMargins(6, 2, 6, 2)
        title_lbl = QLabel(f'<span style="font-size:18px"><b>{title}</b></span>')
        h_layout.addWidget(title_lbl)
        h_layout.addStretch()
        from ..styles import get_suit_color
        if run.contract:
            c = run.contract
            sym = ['♠', '♥', '♦', '♣', 'NT'][c.suit.value]
            names = ['spades', 'hearts', 'diamonds', 'clubs', 'spades']
            if c.suit.value < 4:
                color = get_suit_color(names[c.suit.value])
                contract_html = f'{c.level}<span style="color:{color}">{sym}</span>'
            else:
                contract_html = f"{c.level}NT"
            if c.redoubled:
                contract_html += "XX"
            elif c.doubled:
                contract_html += "X"
            contract_html += f" by {c.declarer.to_char()}"
        else:
            contract_html = "Passed Out"
        contract_lbl = QLabel(f'<span style="font-size:16px"><b>{contract_html}</b></span>')
        h_layout.addWidget(contract_lbl)
        h_layout.addStretch()

        if run.contract:
            target = run.contract.target_tricks()
            diff = run.declarer_tricks - target
            res = "Made" if diff == 0 else (f"+{diff}" if diff > 0 else str(diff))
            score_str = f"{run.ns_score:+d}"
        else:
            res, score_str = "—", "0"
        result_lbl = QLabel(f'<span style="font-size:14px">{res} ({score_str})</span>')
        h_layout.addWidget(result_lbl)
        layout.addWidget(header)

        self.table_frame = table_frame = QFrame()
        table_frame.setStyleSheet(
            "QFrame { background-color: #f8f8f8; border: 1px solid #a0a0a0;"
            " border-radius: 4px; }"
        )
        grid = QGridLayout(table_frame)
        grid.setSpacing(8)

        self.north = MiniHandWidget(Seat.NORTH)
        grid.addWidget(self.north, 0, 1)
        self.west = MiniHandWidget(Seat.WEST)
        grid.addWidget(self.west, 1, 0)
        self.east = MiniHandWidget(Seat.EAST)
        grid.addWidget(self.east, 1, 2)
        self.south = MiniHandWidget(Seat.SOUTH)
        grid.addWidget(self.south, 2, 1)
        for w in (self.north, self.east, self.south, self.west):
            w.card_clicked.connect(lambda card: self.try_card.emit(self._card_step, card))

        self.center = center = QFrame()
        center.setStyleSheet(self._center_style(260))
        c_layout = QVBoxLayout(center)
        c_layout.setContentsMargins(8, 4, 8, 8)
        c_layout.setSpacing(2)
        c_layout.setAlignment(Qt.AlignmentFlag.AlignTop)
        fs = self.TRICK_FS
        self.trick_label = QLabel(
            f'<span style="font-size:{fs}px"><b>Trick 1</b></span>'
        )
        self.trick_label.setAlignment(Qt.AlignmentFlag.AlignHCenter)
        c_layout.addWidget(self.trick_label)
        self.trick_cards_label = QLabel("")
        self.trick_cards_label.setAlignment(Qt.AlignmentFlag.AlignHCenter)
        self.trick_cards_label.setTextFormat(Qt.TextFormat.RichText)
        self.trick_cards_label.setWordWrap(True)
        c_layout.addWidget(self.trick_cards_label)
        grid.addWidget(center, 1, 1)

        layout.addWidget(table_frame, stretch=1)

        trick_line = QHBoxLayout()
        self.declarer_lbl = QLabel('<span style="font-size:16px">Declarer: 0</span>')
        trick_line.addWidget(self.declarer_lbl)
        trick_line.addStretch()
        self.defense_lbl = QLabel('<span style="font-size:16px">Defense: 0</span>')
        trick_line.addWidget(self.defense_lbl)
        layout.addLayout(trick_line)

        self.show_dd = True
        self.dd_lbl = QLabel("")
        self.dd_lbl.setTextFormat(Qt.TextFormat.RichText)
        self.dd_lbl.setWordWrap(True)
        self.dd_lbl.setMinimumHeight(40)
        self.dd_lbl.setAlignment(Qt.AlignmentFlag.AlignTop | Qt.AlignmentFlag.AlignLeft)
        layout.addWidget(self.dd_lbl)
        self.lost_list = dd_review.LostList(max_height=130)
        self.lost_list.jump.connect(self.jump.emit)
        layout.addWidget(self.lost_list)
        self._card_step = 0

    @staticmethod
    def _center_style(min_h: int) -> str:
        return ("QFrame { background-color: #e8ece8; border: 1px solid #c0c0c0;"
                f" border-radius: 4px; min-width: 170px; min-height: {min_h}px; }}")

    def set_font_size(self, fs: int):
        for w in (self.north, self.east, self.south, self.west):
            w.set_font_size(fs)
        self.TRICK_FS = max(12, int(fs * 22 / 28))
        self.center.setStyleSheet(self._center_style(int(self.TRICK_FS * 1.45 * 5) + 24))
        tight = fs < 24
        self.layout().setSpacing(2 if tight else 6)
        self.table_frame.layout().setSpacing(2 if tight else 8)
        m = 4 if tight else 9
        self.table_frame.layout().setContentsMargins(m, m, m, m)
        from PyQt6.QtWidgets import QScrollArea
        sc = self.lost_list.findChild(QScrollArea)
        if sc is not None:
            sc.setMinimumHeight(92 if fs >= 16 else 50)

    def needed_height(self) -> int:
        hand = max(w.sizeHint().height() for w in (self.north, self.east, self.south, self.west))
        tl = self.table_frame.layout()
        tm = tl.contentsMargins()
        centre = int(self.TRICK_FS * 1.45 * 5) + 24 + 2
        table = 2 * hand + max(hand, centre) + 2 * tl.spacing() + tm.top() + tm.bottom() + 2
        lm = self.layout().contentsMargins()
        return (self.header.sizeHint().height() + table + self.declarer_lbl.sizeHint().height()
                + self.dd_lbl.minimumHeight() + self.lost_list.minimumSizeHint().height()
                + 4 * self.layout().spacing() + lm.top() + lm.bottom() + 40)

    def _hands(self):
        return {s: (self.run.original_hands.get(s) if self.run.original_hands.get(s)
                    and self.run.original_hands[s].cards else self.fallback_hands.get(s))
                for s in Seat}

    def compute_lost(self):
        self.lost = dd_review.compute_lost(self._hands(), self.run.tricks, self.run.contract)
        self._lost_keys = dd_review.lost_keys(self.lost)

    def total_steps(self) -> int:
        return sum(len(t.cards) for t in self.run.tricks)

    def set_position(self, step: int):
        self._past_end = step > self.total_steps()
        step = max(0, min(step, self.total_steps()))
        self._render_play(card_step=step)

    def _render_play(self, card_step: int):
        tricks = self.run.tricks
        played_cards = {s: [] for s in Seat}
        winning_cards = {s: [] for s in Seat}

        cards_left = card_step
        current_trick_idx = 0
        cards_in_current = 0
        for ti, t in enumerate(tricks):
            n = len(t.cards)
            if cards_left >= n:
                for ci, card in enumerate(t.cards):
                    played_cards[Seat((t.leader.value + ci) % 4)].append(card)
                if t.winner is not None:
                    win_idx = (t.winner.value - t.leader.value) % 4
                    if 0 <= win_idx < len(t.cards):
                        winning_cards[t.winner].append(t.cards[win_idx])
                cards_left -= n
                if cards_left == 0:
                    current_trick_idx = ti
                    cards_in_current = n
                    break
                current_trick_idx = ti + 1
            else:
                for ci in range(cards_left):
                    card = t.cards[ci]
                    played_cards[Seat((t.leader.value + ci) % 4)].append(card)
                current_trick_idx = ti
                cards_in_current = cards_left
                cards_left = 0
                break

        dd = None
        self._card_step = card_step
        if self.show_dd and self.run.contract:
            from backend import dd_cards
            dd = dd_cards.card_tricks(self._hands(), tricks, card_step, self.run.contract.suit)
            self._set_dd_line(dd)
        else:
            self.dd_lbl.setText("")
        if self.show_dd:
            if self.lost is None:
                self.lost_list.set_pending()
            else:
                self.lost_list.set_lost(self.lost, card_step)
        else:
            self.lost_list.set_lost(None)
        self._update_hands(played_cards, winning_cards, dd)

        fs = self.TRICK_FS
        if (getattr(self, "_past_end", False) and self._claim_note()
                and (not tricks or len(tricks[-1].cards) == 4)):
            current_trick_idx = len(tricks)
        if current_trick_idx < len(tricks):
            trick = tricks[current_trick_idx]
            self.trick_label.setText(
                f'<span style="font-size:{fs}px"><b>Trick {current_trick_idx + 1}</b></span>'
            )
            shown_cards = []
            boxed = self._lost_keys if self.show_dd else set()
            for ci in range(cards_in_current):
                card = trick.cards[ci]
                seat = Seat((trick.leader.value + ci) % 4)
                box = (MiniHandWidget.LOST_BOX + "padding:0 3px;"
                       if (seat, card.suit, card.rank) in boxed else "padding:0 4px;")
                shown_cards.append(
                    f'<tr><td style="font-size:{fs}px">{seat.to_char()}:&nbsp;</td>'
                    f'<td style="font-size:{fs}px;{box}">{self._fmt_card(card)}</td></tr>')
            self.trick_cards_label.setText(
                '<table cellspacing="2" align="center">' + "".join(shown_cards) + "</table>"
                if shown_cards else f'<span style="font-size:{fs}px">(lead)</span>'
            )
        else:
            claim = self._claim_note()
            self.trick_label.setText(
                f'<span style="font-size:{fs}px"><b>{"Claimed" if claim else "Complete"}</b></span>'
            )
            self.trick_cards_label.setText(
                f'<span style="font-size:{int(fs * 0.8)}px">{claim}</span>' if claim else "")

        decl_won = 0
        def_won = 0
        if self.run.contract:
            decl_ns = self.run.contract.declarer.is_ns()
            for ti in range(min(current_trick_idx, len(tricks))):
                t = tricks[ti]
                if t.winner is not None:
                    if t.winner.is_ns() == decl_ns:
                        decl_won += 1
                    else:
                        def_won += 1
        if (current_trick_idx < len(tricks)
                and cards_in_current == 4
                and tricks[current_trick_idx].winner is not None):
            if self.run.contract:
                decl_ns = self.run.contract.declarer.is_ns()
                if tricks[current_trick_idx].winner.is_ns() == decl_ns:
                    decl_won += 1
                else:
                    def_won += 1
        if current_trick_idx >= len(tricks) and self._claim_note():
            decl_won = self.run.declarer_tricks
            def_won = 13 - decl_won
        self.declarer_lbl.setText(
            f'<span style="font-size:16px">Declarer: {decl_won}</span>'
        )
        self.defense_lbl.setText(
            f'<span style="font-size:16px">Defense: {def_won}</span>'
        )

    def _claim_note(self) -> str:
        run = self.run
        if not run.contract or not run.played:
            return ""
        full = [t for t in run.tricks if len(t.cards) == 4]
        if len(full) >= 13 or not full:
            return ""
        decl_ns = run.contract.declarer.is_ns()
        won = sum(1 for t in full if t.winner is not None and t.winner.is_ns() == decl_ns)
        rest = 13 - len(full)
        took = max(0, min(rest, run.declarer_tricks - won))
        return f"after trick {len(full)}: declarer took {took} of the last {rest}"

    def _set_dd_line(self, dd):
        if not dd:
            self.dd_lbl.setText("")
            return
        to_play, tr = dd
        c = self.run.contract
        best = max(tr.values())
        decl = best if to_play.is_ns() == c.declarer.is_ns() else 13 - best
        need = c.target_tricks()
        col = "#0b7a0b" if decl >= need else "#c62828"
        self.dd_lbl.setText(
            f'<span style="font-size:15px">Double dummy from here: declarer can take '
            f'<b style="color:{col}">{decl}</b> (needs {need}). Numbers on '
            f'{to_play.to_char()}\'s cards: tricks for that side if played '
            f'(<span style="color:#0b7a0b">best</span>, '
            f'<span style="color:#c62828">gives tricks away</span>).</span>')

    def _update_hands(self, played, winning=None, dd=None):
        winning = winning or {}
        for seat, w in [(Seat.NORTH, self.north), (Seat.EAST, self.east),
                        (Seat.SOUTH, self.south), (Seat.WEST, self.west)]:
            hand = self.run.original_hands.get(seat)
            if (not hand or not hand.cards) and self.fallback_hands.get(seat):
                hand = self.fallback_hands[seat]
            if hand:
                mine = dd and dd[0] == seat
                w.set_hand(
                    hand, played[seat], winning.get(seat, []),
                    dd[1] if mine else None,
                    dd_review.keys_for(self._lost_keys, seat) if self.show_dd else None,
                    set(dd[1]) if (mine and seat in self.controlled) else None)

    def _fmt_card(self, card: Card) -> str:
        from ..styles import get_suit_color
        sym = {Suit.SPADES: '♠', Suit.HEARTS: '♥',
               Suit.DIAMONDS: '♦', Suit.CLUBS: '♣'}[card.suit]
        names = {Suit.SPADES: 'spades', Suit.HEARTS: 'hearts',
                 Suit.DIAMONDS: 'diamonds', Suit.CLUBS: 'clubs'}
        color = get_suit_color(names[card.suit])
        return f'<span style="color:{color}">{sym}</span>{card.rank.to_char()}'


class _BiddingLogPanel(QWidget):

    HEADER_FS = 18
    CELL_FS = 18

    def __init__(self, run: BenBoardRun, title: str,
                 dealer_idx: int | None = None, parent=None):
        super().__init__(parent)
        from ..styles import get_suit_color
        self._dealer_idx_override = dealer_idx
        layout = QVBoxLayout(self)
        layout.setContentsMargins(4, 4, 4, 4)
        layout.setSpacing(4)

        title_lbl = QLabel(f'<span style="font-size:18px"><b>{title}</b></span>')
        title_lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
        layout.addWidget(title_lbl)

        meta_bits = []
        if run.contract:
            decl = run.contract.declarer.to_char() if run.contract.declarer else "?"
            meta_bits.append(f"Final contract: {run.contract.to_str()} by {decl}")
        if run.contract:
            target = run.contract.target_tricks()
            diff = run.declarer_tricks - target
            res = "=" if diff == 0 else (f"+{diff}" if diff > 0 else str(diff))
            meta_bits.append(f"Result: {res}  (NS {run.ns_score:+d})")
        if meta_bits:
            meta_lbl = QLabel('<span style="font-size:14px">' + ' • '.join(meta_bits) + '</span>')
            meta_lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
            layout.addWidget(meta_lbl)

        try:
            from backend.models import BoardState, Vulnerability
            dealer, vuln = BoardState._board_dealer_vuln(run.board_number)
            dealer_char = dealer.to_char()
            vul_str = {
                Vulnerability.NONE: 'None',
                Vulnerability.NS:   'NS',
                Vulnerability.EW:   'EW',
                Vulnerability.BOTH: 'Both',
            }.get(vuln, 'None')
        except Exception:
            dealer_char, vul_str = '?', '?'
        ns_sys = (getattr(run, 'ns_bidding_system', '') or '—')
        ew_sys = (getattr(run, 'ew_bidding_system', '') or '—')
        sys_lbl = QLabel(
            f'<span style="font-size:13px; color:#444">'
            f'Dealer: <b>{dealer_char}</b> • Vul: <b>{vul_str}</b>'
            f' • NS: <b>{ns_sys}</b> • EW: <b>{ew_sys}</b>'
            f'</span>'
        )
        sys_lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
        layout.addWidget(sys_lbl)

        grid_frame = QFrame()
        grid_frame.setStyleSheet(
            "QFrame { background-color: #f8f8f8; border: 1px solid #a0a0a0;"
            " border-radius: 4px; padding: 8px; }"
        )
        grid = QGridLayout(grid_frame)
        grid.setHorizontalSpacing(20)
        grid.setVerticalSpacing(2)
        for col, seat_char in enumerate(['N', 'E', 'S', 'W']):
            h = QLabel(
                f'<span style="font-size:{self.HEADER_FS}px"><b>{seat_char}</b></span>'
            )
            h.setAlignment(Qt.AlignmentFlag.AlignCenter)
            h.setStyleSheet(
                "QLabel { background-color: #d0d0d0; border: 1px solid #888;"
                " padding: 4px 12px; }"
            )
            grid.addWidget(h, 0, col)

        from backend.models import Seat as _Seat
        if self._dealer_idx_override is not None:
            dealer_idx = self._dealer_idx_override
        else:
            try:
                from backend.models import BoardState
                dealer, _ = BoardState._board_dealer_vuln(run.board_number)
                dealer_idx = dealer.value
            except Exception:
                dealer_idx = 0

        suit_symbols = {0: '♠', 1: '♥', 2: '♦', 3: '♣'}
        suit_names = {0: 'spades', 1: 'hearts', 2: 'diamonds', 3: 'clubs'}

        col = 0
        row = 1
        for _ in range(dealer_idx):
            cell = QLabel(
                f'<span style="font-size:{self.CELL_FS}px;color:#999">—</span>'
            )
            cell.setAlignment(Qt.AlignmentFlag.AlignCenter)
            grid.addWidget(cell, row, col)
            col += 1

        for bid in run.auction:
            if bid.is_pass:
                text = f'<span style="font-size:{self.CELL_FS}px;color:#666">Pass</span>'
            elif bid.is_double:
                text = f'<span style="font-size:{self.CELL_FS}px;color:blue"><b>X</b></span>'
            elif bid.is_redouble:
                text = f'<span style="font-size:{self.CELL_FS}px;color:#00008B"><b>XX</b></span>'
            else:
                if bid.suit is not None and bid.suit.value < 4:
                    color = get_suit_color(suit_names[bid.suit.value])
                    sym = suit_symbols[bid.suit.value]
                    text = (
                        f'<span style="font-size:{self.CELL_FS}px"><b>{bid.level}</b>'
                        f'<span style="color:{color}">{sym}</span></span>'
                    )
                else:
                    text = f'<span style="font-size:{self.CELL_FS}px"><b>{bid.level}NT</b></span>'
            cell = QLabel(text)
            cell.setAlignment(Qt.AlignmentFlag.AlignCenter)
            grid.addWidget(cell, row, col)
            col += 1
            if col >= 4:
                col = 0
                row += 1

        layout.addWidget(grid_frame)
        layout.addStretch(1)


def _replay_auction_through_native_bidder(run: BenBoardRun):
    out = []
    try:
        from backend.models import BoardState, Seat
        from backend.native_bidder import NativeBidder
        from backend.bidding_systems import get_system
    except Exception:
        return out
    try:
        dealer, vuln = BoardState._board_dealer_vuln(
            run.board_number or 1)
    except Exception:
        return out

    ns_name = (getattr(run, 'ns_bidding_system', '') or 'SAYC') or 'SAYC'
    ew_name = (getattr(run, 'ew_bidding_system', '') or 'SAYC') or 'SAYC'
    try:
        ns_sys = get_system(ns_name)
        ew_sys = get_system(ew_name)
    except Exception:
        return out

    ns_bidder = NativeBidder(ns_sys)
    ew_bidder = NativeBidder(ew_sys)

    for i, actual in enumerate(run.auction):
        seat = Seat((dealer.value + i) % 4)
        side = 'NS' if seat in (Seat.NORTH, Seat.SOUTH) else 'EW'
        sys_name = ns_name if side == 'NS' else ew_name
        bidder = ns_bidder if side == 'NS' else ew_bidder

        synthetic = BoardState(
            board_number=run.board_number,
            dealer=dealer,
            vulnerability=vuln,
            hands=dict(run.original_hands),
            auction=list(run.auction[:i]),
            contract=None,
            tricks=[],
        )
        try:
            resp = bidder.get_bid(synthetic, seat)
            native = resp.action
            explanation = (
                getattr(native, 'explanation', '') or
                getattr(resp, 'who', '') or ''
            )
        except Exception as ex:
            native = None
            explanation = f"engine error: {ex!r}"

        out.append({
            'round': i // 4 + 1,
            'seat': seat,
            'side': side,
            'system_name': sys_name,
            'actual': actual,
            'native': native,
            'explanation': explanation,
            'matches': (
                native is not None and _bids_equivalent(actual, native)
            ),
        })
    return out


def _bids_equivalent(a, b) -> bool:
    if a is None or b is None:
        return False
    if a.is_pass != b.is_pass:
        return False
    if a.is_double != b.is_double:
        return False
    if a.is_redouble != b.is_redouble:
        return False
    if a.is_pass or a.is_double or a.is_redouble:
        return True
    return (a.level == b.level and a.suit == b.suit)


class BiddingLogDialog(QDialog):

    def __init__(self, left: BenBoardRun, right: BenBoardRun,
                 left_label: str, right_label: str, parent=None):
        super().__init__(parent)
        self.setWindowTitle(f"Bidding logs: Board {left.board_number}")
        apply_dialog_style(self)
        from .dialog_style import make_detachable
        make_detachable(self)
        self.resize(900, 520)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(10, 10, 10, 10)
        layout.setSpacing(8)

        dealer_idx = self._derive_shared_dealer_idx(left, right)

        splitter = QSplitter(Qt.Orientation.Horizontal)
        splitter.addWidget(_BiddingLogPanel(left, left_label, dealer_idx=dealer_idx))
        splitter.addWidget(_BiddingLogPanel(right, right_label, dealer_idx=dealer_idx))
        splitter.setSizes([1, 1])
        layout.addWidget(splitter, stretch=1)

        bottom = QHBoxLayout()
        bottom.addStretch()
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(self.accept)
        bottom.addWidget(close_btn)
        layout.addLayout(bottom)

    @staticmethod
    def _derive_shared_dealer_idx(left: BenBoardRun, right: BenBoardRun) -> int:
        from backend.models import BoardState
        for run in (left, right):
            board_no = getattr(run, 'board_number', 0) or 0
            if board_no > 0:
                try:
                    dealer, _ = BoardState._board_dealer_vuln(board_no)
                    return dealer.value
                except Exception:
                    pass
        return 0


class CompareReplayDialog(QDialog):

    def __init__(self, left: BenBoardRun, right: BenBoardRun,
                 left_label: str = "Open room: you + biq",
                 right_label: str = "Closed room: biq + biq",
                 parent=None):
        super().__init__(parent)
        self.left_run = left
        self.right_run = right

        self.setWindowTitle(
            f"Compare: Board {left.board_number}"
            if left.board_number == right.board_number
            else f"Compare: {left.board_number} vs {right.board_number}"
        )

        apply_dialog_style(self)

        self._step = 0

        layout = QVBoxLayout(self)
        layout.setSpacing(8)

        skew = self._version_skew_warnings(left, right)
        self._warn = None
        if skew:
            warn = QLabel(
                '<div style="background:#fff3cd; border:1px solid '
                '#c49a00; padding:8px 12px; color:#5a3500;'
                ' font-size:13px;"><b>System metadata check:</b><br>'
                + "<br>".join(skew)
                + '</div>'
            )
            warn.setTextFormat(Qt.TextFormat.RichText)
            warn.setWordWrap(True)
            layout.addWidget(warn)
            self._warn = warn

        splitter = QSplitter(Qt.Orientation.Horizontal)
        self.left_panel = _ReplayPanel(left, left_label)
        self.right_panel = _ReplayPanel(right, right_label)
        self.left_panel.fallback_hands = dict(right.original_hands or {})
        self.right_panel.fallback_hands = dict(left.original_hands or {})
        splitter.addWidget(self.left_panel)
        splitter.addWidget(self.right_panel)
        splitter.setSizes([1, 1])
        layout.addWidget(splitter, stretch=1)

        self.nav = nav = QFrame()
        nav.setStyleSheet(
            "QFrame { background-color: #f0f0f0; border: 1px solid #c0c0c0;"
            " border-radius: 4px; padding: 2px; }"
        )
        nav_layout = QHBoxLayout(nav)
        nav_layout.setContentsMargins(6, 3, 6, 3)

        self.start_btn = QPushButton("|<")
        self.start_btn.setToolTip("Jump to start (Home)")
        self.start_btn.clicked.connect(self._on_start)
        nav_layout.addWidget(self.start_btn)

        self.prev_trick_btn = QPushButton("<< Prev Trick")
        self.prev_trick_btn.clicked.connect(self._on_prev_trick)
        nav_layout.addWidget(self.prev_trick_btn)

        self.prev_btn = QPushButton("< Prev card")
        self.prev_btn.clicked.connect(self._on_prev)
        nav_layout.addWidget(self.prev_btn)

        nav_layout.addStretch()
        self.position_lbl = QLabel("0")
        self.position_lbl.setFont(QFont("Arial", 11, QFont.Weight.Bold))
        nav_layout.addWidget(self.position_lbl)
        nav_layout.addStretch()

        self.next_btn = QPushButton("Next card >")
        self.next_btn.clicked.connect(self._on_next)
        nav_layout.addWidget(self.next_btn)

        self.next_trick_btn = QPushButton("Next Trick >>")
        self.next_trick_btn.clicked.connect(self._on_next_trick)
        nav_layout.addWidget(self.next_trick_btn)

        self.end_btn = QPushButton(">|")
        self.end_btn.setToolTip("Jump to end (End)")
        self.end_btn.clicked.connect(self._on_end)
        nav_layout.addWidget(self.end_btn)

        self.next_dd_btn = QPushButton(dd_review.NEXT_LABEL)
        self.next_dd_btn.setToolTip(dd_review.NEXT_TIP + " Both rooms count.")
        self.next_dd_btn.clicked.connect(self._on_next_dd)
        self.next_dd_btn.setEnabled(False)
        nav_layout.addWidget(self.next_dd_btn)
        self.left_panel.jump.connect(self._on_jump)
        self.right_panel.jump.connect(self._on_jump)

        from .whatif_dialog import TRY_LABEL, TRY_TIP, human_seats
        from backend.whatif_play import controlled_seats
        humans = human_seats(parent)
        for panel in (self.left_panel, self.right_panel):
            panel.controlled = (controlled_seats(panel.run.contract, humans)
                                if panel.run.contract else set())
            panel.try_card.connect(lambda step, card, p=panel: self._on_try(p, step, card))
        self.try_btn = QPushButton("Play on: open room (O)")
        self.try_btn.setToolTip(TRY_TIP + " This button starts from the open room at this position. Key: O.")
        self.try_btn.clicked.connect(lambda: self._on_try(self.left_panel, self._step, None))
        nav_layout.addWidget(self.try_btn)
        self.try_closed_btn = QPushButton("Play on: closed room (C)")
        self.try_closed_btn.setToolTip(TRY_TIP + " This button starts from the closed room at this position "
                                       "(you take your seats there). Key: C.")
        self.try_closed_btn.clicked.connect(lambda: self._on_try(self.right_panel, self._step, None))
        nav_layout.addWidget(self.try_closed_btn)
        from .whatif_bid_dialog import TRY_CALL_LABEL, TRY_CALL_TIP
        self.try_call_btn = QPushButton(TRY_CALL_LABEL)
        self.try_call_btn.setToolTip(TRY_CALL_TIP + " It starts from the open room's auction.")
        self.try_call_btn.clicked.connect(lambda: self._on_try_call(self.left_panel))
        nav_layout.addWidget(self.try_call_btn)

        layout.addWidget(nav)

        bottom = QHBoxLayout()
        self.dd_cb = QCheckBox("Double-dummy tricks per card")
        self.dd_cb.setChecked(True)
        self.dd_cb.setToolTip(
            "As in bcalc: every card the player to move holds carries the most tricks "
            "that side can take if it plays that card (all four hands seen). Green = a "
            "best card, red = a card that gives tricks away. The line under each table "
            "says how many tricks declarer can still take from there.")
        self.dd_cb.toggled.connect(self._on_dd_toggled)
        bottom.addWidget(self.dd_cb)
        self.bidding_btn = QPushButton("Bidding logs")
        self.bidding_btn.setToolTip(
            "Open both auction logs in a separate window so you can drag "
            "them to a second monitor while the play replay continues here."
        )
        self.bidding_btn.clicked.connect(self._on_show_bidding_logs)
        bottom.addWidget(self.bidding_btn)

        self.biq_compare_btn = QPushButton("biq comparison")
        self.biq_compare_btn.setToolTip(
            "biq's own side-by-side write-up of the two rooms — contracts, "
            "result, IMP swing, and where the auctions/leads diverged. "
            "Instant, offline, no AI needed."
        )
        self.biq_compare_btn.clicked.connect(self._on_biq_comparison)
        bottom.addWidget(self.biq_compare_btn)

        from PyQt6.QtWidgets import QMenu
        self.transcript_btn = QPushButton("AI comparison ▾")
        self.transcript_btn.setToolTip(
            "Ask the local AI model to compare your table with the closed room. Pick a scope — a quick "
            "verdict or one topic returns fast; the full critique is "
            "thorough but slow."
        )
        critique_menu = QMenu(self.transcript_btn)
        for _scope in ('key', 'quick', 'bidding', 'play', 'full'):
            _lbl = self._SCOPE_META[_scope][0]
            act = critique_menu.addAction(_lbl)
            act.triggered.connect(
                lambda _checked=False, s=_scope: self._on_annotated_transcript(s))
        self.transcript_btn.setMenu(critique_menu)
        bottom.addWidget(self.transcript_btn)

        self.engine_compare_btn = QPushButton("Engine compare")
        self.engine_compare_btn.setToolTip(
            "Walk every call in BOTH auctions through the native bidder "
            "using each side's recorded system, and report each "
            "divergence between what was actually played and what our "
            "current rule-based engine would have bid. Use this to "
            "rule out 'the rooms bid differently because each engine's "
            "spec is reading the system slightly differently'."
        )
        self.engine_compare_btn.clicked.connect(self._on_engine_compare)
        bottom.addWidget(self.engine_compare_btn)

        bottom.addStretch()
        self.close_btn = close_btn = QPushButton("Close")
        close_btn.setDefault(True)
        close_btn.clicked.connect(self.accept)
        bottom.addWidget(close_btn)
        layout.addLayout(bottom)

        self._left_label = left_label
        self._right_label = right_label
        self._bidding_dialog = None

        self._refresh()
        self._fit_to_screen(parent)
        QTimer.singleShot(50, self._compute_lost)

    TITLE_BAR = 56
    HAND_FONTS = (28, 26, 24, 22, 20, 18, 16, 15, 14, 13, 12)

    def _fit_to_screen(self, parent=None, avail=None):
        if avail is None:
            scr = None
            try:
                scr = parent.screen() if parent is not None else None
            except Exception:
                scr = None
            g = (scr or QApplication.primaryScreen()).availableGeometry()
            avail = (g.width(), g.height())
        max_w, max_h = avail[0] - 8, avail[1] - self.TITLE_BAR
        for fs in self.HAND_FONTS:
            for panel in (self.left_panel, self.right_panel):
                panel.set_font_size(fs)
            self._refresh()
            if self._needed_height() <= max_h:
                break
        self.hand_font = fs
        from PyQt6.QtCore import QEvent
        QApplication.sendPostedEvents(None, QEvent.Type.LayoutRequest.value)
        self.layout().invalidate()
        self.layout().activate()
        self._target_size = (min(max_w, max(1100, int(avail[0] * 0.9))),
                             min(max_h, max(self._needed_height(), max_h)))
        self.resize(*self._target_size)

    def showEvent(self, event):
        super().showEvent(event)
        if not getattr(self, "_shown_once", False):
            self._shown_once = True
            QTimer.singleShot(0, self._apply_target_size)

    def _apply_target_size(self):
        try:
            if self.height() > self._target_size[1]:
                self.resize(*self._target_size)
        except (RuntimeError, AttributeError):
            pass

    def _needed_height(self) -> int:
        lm = self.layout().contentsMargins()
        return (max(p.needed_height() for p in (self.left_panel, self.right_panel))
                + self.nav.sizeHint().height() + self.close_btn.sizeHint().height()
                + 2 * self.layout().spacing() + lm.top() + lm.bottom() + 8
                + ((self._warn.sizeHint().height() + self.layout().spacing()) if self._warn else 0))

    def _compute_lost(self):
        try:
            for panel in (self.left_panel, self.right_panel):
                panel.compute_lost()
        except RuntimeError:
            return
        self._refresh()

    def _on_next_dd(self):
        nxt = dd_review.next_step(
            [p.lost or [] for p in (self.left_panel, self.right_panel)], self._step)
        if nxt is not None:
            self._step = nxt
            self._refresh()

    def _on_prev_dd(self):
        before = [d["step"] for p in (self.left_panel, self.right_panel) for d in (p.lost or [])
                  if d["step"] < self._step]
        if before:
            self._step = max(before)
            self._refresh()

    def go_first_dd(self):
        if any(p.lost is None for p in (self.left_panel, self.right_panel)):
            self._compute_lost()
        steps = [d["step"] for p in (self.left_panel, self.right_panel) for d in (p.lost or [])]
        if not steps:
            return False
        self._step = min(steps)
        self._refresh()
        return True

    def _on_jump(self, step: int):
        self._step = step
        self._refresh()

    def _on_try(self, panel, step: int, card):
        from .whatif_dialog import open_whatif
        run = panel.run
        open_whatif(self, panel._hands(), run.contract, run.auction, run.tricks, step,
                    board_number=run.board_number, vulnerability=run.vulnerability,
                    record_declarer_tricks=run.declarer_tricks if run.played else None,
                    first_card=card, title=f"Board {run.board_number}, {panel.title}",
                    controlled=panel.controlled or None)

    def _on_try_call(self, panel):
        from .whatif_bid_dialog import open_whatif_bid
        from .whatif_dialog import human_seats
        from backend.models import BoardState
        run = panel.run
        dealer, _v = BoardState._board_dealer_vuln(run.board_number or 1)
        open_whatif_bid(self, panel._hands(), dealer, run.vulnerability, run.auction,
                        ns_system=run.ns_bidding_system, ew_system=run.ew_bidding_system,
                        board_number=run.board_number, record_contract=run.contract,
                        record_declarer_tricks=run.declarer_tricks if run.played else None,
                        title=f"Board {run.board_number}, {panel.title}", controlled=human_seats(self))

    def _on_show_bidding_logs(self):
        existing = self._bidding_dialog
        still_visible = False
        if existing is not None:
            try:
                still_visible = existing.isVisible()
            except RuntimeError:
                self._bidding_dialog = None
                existing = None
        if still_visible and existing is not None:
            try:
                existing.raise_()
                existing.activateWindow()
                return
            except RuntimeError:
                self._bidding_dialog = None
        self._bidding_dialog = BiddingLogDialog(
            self.left_run, self.right_run,
            self._left_label, self._right_label, self,
        )
        self._bidding_dialog.show()
        try:
            self._bidding_dialog.raise_()
        except RuntimeError:
            pass

    def _on_dd_toggled(self, on):
        self.left_panel.show_dd = self.right_panel.show_dd = bool(on)
        self._refresh()

    def _max_step(self) -> int:
        return max(self.left_panel.total_steps() + (1 if self.left_panel._claim_note() else 0),
                   self.right_panel.total_steps() + (1 if self.right_panel._claim_note() else 0))

    def _refresh(self):
        max_step = self._max_step()
        self._step = max(0, min(self._step, max_step))
        self.left_panel.set_position(self._step)
        self.right_panel.set_position(self._step)
        trick_no = max(1, ((max(self._step, 1) - 1) // 4) + 1)
        max_tricks = max(1, (max_step + 3) // 4)
        self.position_lbl.setText(
            f"Card {self._step}/{max_step} • "
            f"Trick {trick_no}/{max_tricks}"
        )
        self.start_btn.setEnabled(self._step > 0)
        self.prev_btn.setEnabled(self._step > 0)
        self.prev_trick_btn.setEnabled(self._step > 0)
        self.next_btn.setEnabled(self._step < max_step)
        self.next_trick_btn.setEnabled(self._step < max_step)
        self.end_btn.setEnabled(self._step < max_step)
        if hasattr(self, "next_dd_btn"):
            self.next_dd_btn.setEnabled(self.dd_cb.isChecked() and dd_review.next_step(
                [p.lost or [] for p in (self.left_panel, self.right_panel)], self._step) is not None)

    def _on_start(self):
        self._step = 0
        self._refresh()

    def _on_end(self):
        self._step = self._max_step()
        self._refresh()

    def _on_prev(self):
        self._step = max(0, self._step - 1)
        self._refresh()

    def _on_next(self):
        self._step = min(self._max_step(), self._step + 1)
        self._refresh()

    def _on_prev_trick(self):
        if self._step == 0:
            return
        within = (self._step - 1) % 4
        if within == 0:
            self._step = max(0, self._step - 4)
        else:
            self._step -= within
        self._refresh()

    def _on_next_trick(self):
        within = self._step % 4
        if within == 0:
            self._step = min(self._max_step(), self._step + 4)
        else:
            self._step = min(self._max_step(), self._step + (4 - within))
        self._refresh()

    def _run_to_bdl(self, run: BenBoardRun) -> str:
        try:
            from backend.models import BoardState
            from ..game_logger import build_bdl_snapshot
        except Exception:
            return ""
        try:
            dealer, vuln = BoardState._board_dealer_vuln(run.board_number)
        except Exception:
            dealer = run.original_hands and list(run.original_hands)[0]
            vuln = None
        state = BoardState(
            board_number=run.board_number,
            dealer=dealer,
            vulnerability=vuln,
            hands=dict(run.original_hands),
            auction=list(run.auction),
            contract=run.contract,
            tricks=list(run.tricks),
            declarer_tricks=run.declarer_tricks,
        )
        result_summary = ""
        if run.contract:
            target = run.contract.target_tricks()
            diff = run.declarer_tricks - target
            verdict = ("made exactly" if diff == 0
                       else f"made +{diff}" if diff > 0
                       else f"down {abs(diff)}")
            decl = run.contract.declarer
            decl_side, def_side = ("NS", "EW") if decl.is_ns() else ("EW", "NS")
            result_summary = (
                f"Result: declarer {decl.name.title()} ({decl_side} declare, "
                f"{def_side} defend) {verdict} "
                f"({run.declarer_tricks} tricks); "
                f"NS {run.ns_score:+d}, EW {run.ew_score:+d}."
            )
        else:
            result_summary = "Result: passed out (no play)."
        bdl = build_bdl_snapshot(
            state,
            original_hands=run.original_hands,
            viewer_seat=None,
            phase='finished' if run.played else None,
            contract=run.contract,
            result_summary=result_summary,
            deal_id=run.pavlicek_id or "",
            include_footer=False,
        )
        full = [t for t in run.tricks if len(t.cards) == 4]
        if run.contract and run.played and 0 < len(full) < 13:
            decl_ns = run.contract.declarer.is_ns()
            won = sum(1 for t in full if t.winner is not None and t.winner.is_ns() == decl_ns)
            rest = 13 - len(full)
            result_summary += (f" The play record stops after trick {len(full)} because the hand was "
                               f"CLAIMED: declarer had {won} tricks and took {run.declarer_tricks - won} "
                               f"of the last {rest}. The result above is the real result.")
        return bdl + ("\n" + result_summary if result_summary else "")

    _SCOPE_META = {
        'key':     ("Key points (short)", 360, True),
        'quick':   ("Quick verdict (fast)", 300, False),
        'bidding': ("Bidding only", 360, True),
        'play':    ("Card play only", 360, True),
        'full':    ("Full critique (slow)", 900, True),
    }

    def _auction_facts_text(self, run: BenBoardRun, label: str) -> str:
        try:
            from backend import ai_analysis as ai
            from backend.models import BoardState
            dealer, vuln = BoardState._board_dealer_vuln(run.board_number or 1)
            lines = ai.auction_facts(run.original_hands, dealer, vuln, list(run.auction),
                                     getattr(run, 'ns_bidding_system', '') or 'SAYC',
                                     getattr(run, 'ew_bidding_system', '') or 'SAYC')
        except Exception:
            return ""
        if not lines:
            return ""
        return (f"=== AUCTION FACTS: {label.upper()} (call numbers count from the dealer; 'the system's own "
                "call' is the rule-book call for that hand at that point) ===\n"
                + "\n".join(lines) + "\n\n")

    def _scores_text(self) -> str:
        try:
            from backend.models import diff_to_imps
            L, R = self.left_run, self.right_run
            d = L.ns_score - R.ns_score
            imps = diff_to_imps(abs(d)) * (1 if d > 0 else -1 if d < 0 else 0)
            return ("=== SCORES ===\n"
                    f"  Open room: {self._fmt_contract(L)}, {self._fmt_result(L)}, N/S {L.ns_score:+d}\n"
                    f"  Closed room: {self._fmt_contract(R)}, {self._fmt_result(R)}, N/S {R.ns_score:+d}\n"
                    f"  IMP swing for N/S (open room minus closed room): {imps:+d}"
                    + (" (the rooms scored the same)" if d == 0 else "") + "\n\n")
        except Exception:
            return ""

    def _build_transcript_prompt(self, scope: str = 'full') -> str:
        from backend import ai_analysis as ai
        left_bdl = self._run_to_bdl(self.left_run) or "(no left BDL available)"
        right_bdl = self._run_to_bdl(self.right_run) or "(no right BDL available)"
        try:
            from ui.teaching_view import signalling_conventions_text
            signals = (signalling_conventions_text()
                       + "\n  (These apply at every seat biq or the human "
                       "defended, in both rooms.)\n\n")
        except Exception:
            signals = ""
        dd_facts = self._dd_facts_text()
        d = self._declarers()
        return (
            "You are reviewing the SAME bridge deal played at two different "
            "tables in a teams match, to help a human bridge player improve.\n\n"
            "Use FULL hindsight (every hand is visible, both rooms "
            "are complete). Open room = the table where a human played at "
            "one or more seats with a biq partner. Closed room = the same "
            "deal with biq at all four seats; it is the yardstick.\n\n"
            f"{signals}"
            f"{ai.roles_text([(self._left_label, d.get('open')), (self._right_label, d.get('closed'))])}"
            f"=== {self._left_label.upper()} ===\n"
            f"{left_bdl}\n\n"
            f"=== {self._right_label.upper()} ===\n"
            f"{right_bdl}\n\n"
            f"{self._scores_text()}"
            f"{self._auction_facts_text(self.left_run, self._left_label)}"
            f"{self._auction_facts_text(self.right_run, self._right_label)}"
            f"{dd_facts}"
            f"{ai.analysis_question(scope, True, self._room_verdict())}"
        )

    def _room_verdict(self) -> str:
        from backend import ai_analysis as ai
        return ai.room_verdict(self.left_run.ns_score, self.right_run.ns_score)

    def _declarers(self) -> dict:
        out = {}
        for room, run in (("open", self.left_run), ("closed", self.right_run)):
            if run.contract:
                out[room] = run.contract.declarer.to_char()
        return out

    def _lost_index(self):
        from backend import ai_analysis as ai
        rooms = {}
        for room, panel in (("open", self.left_panel), ("closed", self.right_panel)):
            try:
                if panel.lost is None:
                    panel.compute_lost()
            except Exception:
                return None
            if panel.run.contract and panel.lost is not None:
                rooms[room] = panel.lost
        return ai.lost_index(rooms) if rooms else None

    def _dd_facts_text(self) -> str:
        from backend import ai_analysis as ai_mod
        lines = []
        for label, panel in ((self._left_label, self.left_panel),
                             (self._right_label, self.right_panel)):
            if panel.lost is None:
                panel.compute_lost()
            if not panel.run.contract or panel.lost is None:
                continue
            if not panel.lost:
                lines.append(f"  {label}: every card double-dummy optimal.")
                continue
            for d in panel.lost:
                best = ", ".join(c.to_str() for c in d["best"])
                lines.append(ai_mod.dd_fact_line(label, d['trick'], d['seat'].to_char(), d['card'].to_str(),
                                                 d['lost'], best, panel.run.contract.declarer.to_char()))
                lines += ["      " + x for x in dd_review.why_lines(
                    panel._hands(), panel.run.tricks, panel.run.contract, d)]
        if not lines:
            return ""
        return ("=== DOUBLE-DUMMY SOLVER FACTS (exact, all four hands) ===\n"
                "Cards that gave tricks away; every other card was double-dummy "
                "optimal. Do not contradict these; explain them. A finesse works only "
                "when the finessing card plays AFTER the defender holding the honour "
                "(clockwise from the leader), and the lead needs an entry in the other "
                "hand. " + dd_review.DD_LINE_NOTE + "\n"
                + "\n".join(lines) + "\n\n")

    @staticmethod
    def _version_skew_warnings(left: BenBoardRun, right: BenBoardRun):
        msgs = []
        l_ns = (getattr(left, 'ns_bidding_system', '') or '').strip()
        r_ns = (getattr(right, 'ns_bidding_system', '') or '').strip()
        l_ew = (getattr(left, 'ew_bidding_system', '') or '').strip()
        r_ew = (getattr(right, 'ew_bidding_system', '') or '').strip()

        if l_ns and r_ns and l_ns != r_ns:
            msgs.append(
                f"NS system tag DIFFERS — open=<b>{l_ns}</b>, "
                f"closed=<b>{r_ns}</b>. The two rooms were recorded "
                "under different NS specs; bid divergence is "
                "expected.")
        if l_ew and r_ew and l_ew != r_ew:
            msgs.append(
                f"EW system tag DIFFERS — open=<b>{l_ew}</b>, "
                f"closed=<b>{r_ew}</b>. The two rooms were recorded "
                "under different EW specs; bid divergence is "
                "expected.")
        if not l_ns and not r_ns:
            msgs.append(
                "NS system tag is blank on BOTH runs — the bot "
                "version that actually played the deals isn't "
                "recoverable from the BDL metadata.")
        elif not l_ns:
            msgs.append(
                f"NS system tag is blank on the open-room run "
                f"(closed=<b>{r_ns}</b>).")
        elif not r_ns:
            msgs.append(
                f"NS system tag is blank on the closed-room run "
                f"(open=<b>{l_ns}</b>).")

        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
            cur_default = (getattr(prefs, 'native_bidding_system', '')
                           or '').strip()
            cur_ns = (getattr(prefs, 'ns_bidding_system', '')
                      or '').strip() or cur_default
            cur_ew = (getattr(prefs, 'ew_bidding_system', '')
                      or '').strip() or cur_default
        except Exception:
            cur_ns = cur_ew = ''

        if cur_ns and l_ns and cur_ns != l_ns:
            msgs.append(
                f"Open-room NS was recorded as <b>{l_ns}</b> but the "
                f"current preference is <b>{cur_ns}</b> — replaying "
                "this deal now would use a different system.")
        if cur_ns and r_ns and cur_ns != r_ns:
            msgs.append(
                f"Closed-room NS was recorded as <b>{r_ns}</b> but "
                f"the current preference is <b>{cur_ns}</b>.")
        if cur_ew and l_ew and cur_ew != l_ew:
            msgs.append(
                f"Open-room EW was recorded as <b>{l_ew}</b> but the "
                f"current preference is <b>{cur_ew}</b>.")
        if cur_ew and r_ew and cur_ew != r_ew:
            msgs.append(
                f"Closed-room EW was recorded as <b>{r_ew}</b> but "
                f"the current preference is <b>{cur_ew}</b>.")
        return msgs

    def _on_engine_compare(self):
        from PyQt6.QtWidgets import QDialog, QVBoxLayout, QTextEdit, QPushButton
        from PyQt6.QtGui import QFont

        left_trace = _replay_auction_through_native_bidder(self.left_run)
        right_trace = _replay_auction_through_native_bidder(self.right_run)

        html = ['<div style="font-family: monospace; font-size: 13pt;">']
        html.append(
            f"<h2>Engine decision-tree compare — Board "
            f"{self.left_run.board_number}</h2>"
        )
        skew = self._version_skew_warnings(self.left_run, self.right_run)
        if skew:
            html.append(
                '<div style="background:#fff3cd; border:1px solid '
                '#c49a00; padding:8px 12px; color:#5a3500;'
                ' margin-bottom:12px;"><b>System metadata check:'
                '</b><br>' + "<br>".join(skew) + '</div>'
            )
        html.append(
            "<p>Each row is one call in the auction. <b>Actual</b> "
            "is the bid that landed in the room; <b>Native</b> is "
            "what our rule-based bidder would pick given the same "
            "auction-so-far, hand, and the system tag recorded for "
            "that side. Rows highlighted red are divergences worth "
            "investigating — that's where the rule-based "
            "interpretation of the recorded system differs from "
            "whatever engine actually drove the deal.</p>"
        )

        def render(side_label, trace):
            if not trace:
                return f"<h3>{side_label}</h3><p>(no auction data)</p>"
            rows = [f"<h3>{side_label}</h3>"]
            rows.append(
                '<table cellpadding="6" cellspacing="0" border="1" '
                'style="border-collapse: collapse; width: 100%;">'
            )
            rows.append(
                "<tr style='background:#e0e0e0;'>"
                "<th>#</th><th>Seat</th><th>Side</th>"
                "<th>System</th><th>Actual</th><th>Native</th>"
                "<th>Why (Native)</th></tr>"
            )
            for i, row in enumerate(trace):
                colour = "#ffe0e0" if not row['matches'] else "#ffffff"
                actual_str = row['actual'].symbol() if row['actual'] else "—"
                native_str = (row['native'].symbol()
                              if row['native'] else "—")
                marker = "✗" if not row['matches'] else "✓"
                rows.append(
                    f"<tr style='background:{colour};'>"
                    f"<td>{i + 1}</td>"
                    f"<td>{row['seat'].to_char()}</td>"
                    f"<td>{row['side']}</td>"
                    f"<td>{row['system_name']}</td>"
                    f"<td><b>{actual_str}</b></td>"
                    f"<td><b>{native_str}</b> {marker}</td>"
                    f"<td>{row['explanation'] or ''}</td>"
                    f"</tr>"
                )
            rows.append("</table>")
            misses = sum(1 for r in trace if not r['matches'])
            rows.append(
                f"<p style='color:#444;'><b>{misses}</b> of "
                f"<b>{len(trace)}</b> calls diverged from the "
                f"native bidder.</p>"
            )
            return "".join(rows)

        html.append(render(self._left_label, left_trace))
        html.append(render(self._right_label, right_trace))
        html.append("</div>")

        dlg = QDialog(self)
        dlg.setWindowTitle(
            f"Engine decision-tree compare — Board {self.left_run.board_number}"
        )
        dlg.resize(1100, 800)
        from .dialog_style import make_detachable
        make_detachable(dlg)
        v = QVBoxLayout(dlg)
        view = QTextEdit()
        view.setReadOnly(True)
        view.setHtml("".join(html))
        view.setFont(QFont("Arial", 11))
        v.addWidget(view, stretch=1)
        close = QPushButton("Close")
        close.clicked.connect(dlg.close)
        v.addWidget(close)
        dlg.show()

    @staticmethod
    def _fmt_contract(run: BenBoardRun) -> str:
        c = run.contract
        if c is None:
            return "passed out"
        dbl = ("XX" if getattr(c, 'redoubled', False)
               else "X" if getattr(c, 'doubled', False) else "")
        try:
            strain = c.suit.symbol()
        except Exception:
            strain = str(getattr(c, 'suit', ''))
        return f"{c.level}{strain}{dbl} by {c.declarer.to_char()}"

    @staticmethod
    def _fmt_result(run: BenBoardRun) -> str:
        c = run.contract
        if c is None:
            return "—"
        try:
            diff = run.declarer_tricks - c.target_tricks()
        except Exception:
            return f"{run.declarer_tricks} tricks"
        made = ("made exactly" if diff == 0
                else f"made +{diff}" if diff > 0 else f"down {abs(diff)}")
        return f"{run.declarer_tricks} tricks — {made}"

    @staticmethod
    def _opening_lead(run: BenBoardRun) -> str:
        try:
            first = run.tricks[0].cards[0]
            return first.symbol() if hasattr(first, 'symbol') else str(first)
        except Exception:
            return "—"

    def _build_biq_comparison_html(self) -> str:
        from backend.models import diff_to_imps, BoardState, Seat
        L, R = self.left_run, self.right_run
        l_ns, r_ns = L.ns_score, R.ns_score
        swing = diff_to_imps(abs(l_ns - r_ns))
        if l_ns > r_ns:
            verdict = (f"Open room is <b>{swing} IMP</b> better for N/S."
                       if swing else "Rooms are level for N/S.")
        elif r_ns > l_ns:
            verdict = (f"Closed room is <b>{swing} IMP</b> better for N/S."
                       if swing else "Rooms are level for N/S.")
        else:
            verdict = "Both rooms scored the same — flat board."

        h = ['<div style="font-family: Arial; font-size: 12pt;">']
        h.append(f"<h2>biq comparison — Board {L.board_number}</h2>")
        h.append(f"<p style='font-size:13pt;'>{verdict}</p>")

        h.append('<table cellpadding="6" cellspacing="0" border="1" '
                 'style="border-collapse:collapse; width:100%;">')
        h.append("<tr style='background:#e0e0e0;'><th></th>"
                 f"<th>{self._left_label}</th>"
                 f"<th>{self._right_label}</th></tr>")

        def row(label, lv, rv, hi=False):
            bg = " style='background:#fff3cd;'" if hi else ""
            return (f"<tr{bg}><td><b>{label}</b></td>"
                    f"<td>{lv}</td><td>{rv}</td></tr>")

        lc, rc = self._fmt_contract(L), self._fmt_contract(R)
        h.append(row("Contract", lc, rc, hi=(lc != rc)))
        h.append(row("Result", self._fmt_result(L), self._fmt_result(R)))
        ll, rl = self._opening_lead(L), self._opening_lead(R)
        h.append(row("Opening lead", ll, rl, hi=(ll != rl)))
        h.append(row("N/S score", f"{l_ns:+d}", f"{r_ns:+d}"))
        h.append(row("E/W score", f"{L.ew_score:+d}", f"{R.ew_score:+d}"))
        h.append("</table>")

        try:
            dealer, _ = BoardState._board_dealer_vuln(L.board_number)
        except Exception:
            dealer = Seat.NORTH

        def _bid_str(b):
            try:
                return b.symbol()
            except Exception:
                return str(b)

        la, ra = list(L.auction), list(R.auction)
        h.append("<h3>Auction</h3>")
        if la == ra:
            h.append("<p>Both rooms bid <b>identically</b>.</p>")
        else:
            h.append('<table cellpadding="6" cellspacing="0" border="1" '
                     'style="border-collapse:collapse; width:100%;">')
            h.append("<tr style='background:#e0e0e0;'><th>#</th><th>Seat</th>"
                     "<th>Open</th><th>Closed</th></tr>")
            for i in range(max(len(la), len(ra))):
                seat = Seat((int(dealer) + i) % 4)
                lb = _bid_str(la[i]) if i < len(la) else "—"
                rb = _bid_str(ra[i]) if i < len(ra) else "—"
                bg = " style='background:#ffe0e0;'" if lb != rb else ""
                h.append(f"<tr{bg}><td>{i + 1}</td>"
                         f"<td>{seat.to_char()}</td>"
                         f"<td><b>{lb}</b></td><td><b>{rb}</b></td></tr>")
            h.append("</table>")
            h.append("<p style='color:#444;'>Rows in red are where the two "
                     "rooms made a different call.</p>")

        h.append("<p style='color:#666; font-size:10pt;'>biq's own read — "
                 "no AI. For a coached critique use "
                 "<b>AI comparison</b>.</p>")
        h.append("</div>")
        return "".join(h)

    def _on_biq_comparison(self):
        from PyQt6.QtWidgets import QDialog, QVBoxLayout, QTextEdit, QPushButton
        from PyQt6.QtGui import QFont
        from .dialog_style import make_detachable
        try:
            html = self._build_biq_comparison_html()
        except Exception as ex:
            html = f"<p>Could not build the comparison: {ex!r}</p>"
        dlg = QDialog(self)
        dlg.setWindowTitle(f"biq comparison — Board {self.left_run.board_number}")
        dlg.resize(1000, 760)
        make_detachable(dlg)
        v = QVBoxLayout(dlg)
        view = QTextEdit()
        view.setReadOnly(True)
        view.setHtml(html)
        view.setFont(QFont("Arial", 11))
        v.addWidget(view, stretch=1)
        close = QPushButton("Close")
        close.clicked.connect(dlg.close)
        v.addWidget(close)
        dlg.show()

    def _on_annotated_transcript(self, scope: str = 'full'):
        from backend import ai_analysis as ai
        prompt = self._build_transcript_prompt(scope)
        label = self._SCOPE_META.get(scope, self._SCOPE_META['full'])[0]
        host = self._find_main_window()
        title = (f"AI comparison ({label}) — Board "
                 f"{self.left_run.board_number}"
                 if self.left_run.board_number == self.right_run.board_number
                 else (f"AI comparison ({label}) — "
                       f"{self.left_run.board_number} vs "
                       f"{self.right_run.board_number}"))
        wait = "The local model is comparing the two rooms…"
        schema = ai.analysis_schema(scope, True)
        n_calls = max(len(self.left_run.auction), len(self.right_run.auction))
        lost_idx = self._lost_index()
        check = ai.analysis_check(scope, n_calls=n_calls, verdict=self._room_verdict(),
                                  lost=lost_idx, declarers=self._declarers())
        render = (lambda ans: ai.render_analysis(ans, lost=lost_idx))
        if host is not None and hasattr(host, '_run_ai_with_dialog'):
            host._run_ai_with_dialog(
                prompt=prompt, title=title, wait_label=wait, schema=schema,
                render=render, check=check, system=ai.SYSTEM_PROMPT)
            return
        self._run_local_inline_fallback(prompt, title, schema, check, render)

    def _find_main_window(self):
        node = self.parent()
        while node is not None:
            if hasattr(node, '_run_ai_with_dialog'):
                return node
            try:
                node = node.parent()
            except Exception:
                return None
        return None

    def _run_local_inline_fallback(self, prompt: str, title: str, schema: dict, check, render=None):
        from backend import local_llm
        from backend import ai_analysis as ai
        ok, _model, why = local_llm.status()
        if not ok:
            text = ai.no_model_text(why)
        else:
            try:
                text = (render or ai.render_analysis)(
                    local_llm.ask_json(prompt, schema, system=ai.SYSTEM_PROMPT, check=check))
            except Exception as ex:
                text = f"(the local model did not answer: {ex})"
        self._show_text_dialog(title, text)

    def _show_text_dialog(self, title: str, text: str):
        from PyQt6.QtWidgets import QTextEdit, QVBoxLayout, QPushButton
        dlg = QDialog(self)
        dlg.setWindowTitle(title)
        dlg.resize(900, 700)
        layout = QVBoxLayout(dlg)
        view = QTextEdit()
        view.setReadOnly(True)
        view.setPlainText(text or "(no response)")
        view.setFont(QFont("Courier", 11))
        layout.addWidget(view)
        close = QPushButton("Close")
        close.clicked.connect(dlg.accept)
        layout.addWidget(close)
        from .dialog_style import show_modeless
        show_modeless(dlg)

    def keyPressEvent(self, event):
        key = event.key()
        if key == Qt.Key.Key_Right:
            self._on_next()
        elif key == Qt.Key.Key_Left:
            self._on_prev()
        elif key == Qt.Key.Key_PageDown or key == Qt.Key.Key_Down:
            self._on_next_trick()
        elif key == Qt.Key.Key_PageUp or key == Qt.Key.Key_Up:
            self._on_prev_trick()
        elif key == Qt.Key.Key_Home:
            self._on_start()
        elif key == Qt.Key.Key_End:
            self._on_end()
        elif key == Qt.Key.Key_F and event.modifiers() & Qt.KeyboardModifier.ShiftModifier:
            self._on_prev_dd()
        elif key == Qt.Key.Key_F:
            self._on_next_dd()
        elif key == Qt.Key.Key_O:
            self._on_try(self.left_panel, self._step, None)
        elif key == Qt.Key.Key_C:
            self._on_try(self.right_panel, self._step, None)
        elif key == Qt.Key.Key_B:
            self._on_try_call(self.left_panel)
        elif key == Qt.Key.Key_Escape:
            self.accept()
        else:
            super().keyPressEvent(event)
