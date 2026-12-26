# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtWidgets import (
    QDialog, QVBoxLayout, QHBoxLayout, QLabel,
    QPushButton, QFrame, QGroupBox, QGridLayout,
    QSplitter, QWidget
)
from PyQt6.QtCore import Qt
from PyQt6.QtGui import QFont
from .dialog_style import apply_dialog_style


class ReviewDialog(QDialog):

    SUIT_SYMBOLS = {
        'S': '\u2660', 'H': '\u2665', 'D': '\u2666', 'C': '\u2663',
        'SPADES': '\u2660', 'HEARTS': '\u2665', 'DIAMONDS': '\u2666', 'CLUBS': '\u2663'
    }
    SUIT_COLORS = {
        'S': '#000000', 'H': '#cc0000', 'D': '#cc0000', 'C': '#000000',
        'SPADES': '#000000', 'HEARTS': '#cc0000', 'DIAMONDS': '#cc0000', 'CLUBS': '#000000'
    }

    def __init__(self, parent=None, board=None, auction=None, tricks=None,
                 contract=None, engine=None, original_hands=None,
                 table_view=None):
        super().__init__(parent)
        self.setWindowTitle("Review")
        self.setMinimumWidth(980)
        self.setMinimumHeight(560)
        apply_dialog_style(self)

        self.board = board
        self.auction = auction or []
        self.tricks = tricks or []
        self.contract = contract
        self.engine = engine
        self.current_position = 0
        self.max_position = len(self.auction) + len(self.tricks) * 4
        self.original_hands = original_hands
        self.table_view = table_view
        self.lost = None
        self._lost_keys = set()

        self._setup_ui()
        self._update_display()
        from PyQt6.QtCore import QTimer
        QTimer.singleShot(50, self._compute_lost)

    def _compute_lost(self):
        from . import dd_review
        contract = getattr(self.board, "contract", None) if self.board is not None else None
        try:
            self.lost = dd_review.compute_lost(self.original_hands or {}, self.tricks, contract)
            self._lost_keys = dd_review.lost_keys(self.lost)
            self._update_display()
        except RuntimeError:
            pass

    def _cards_played(self) -> int:
        return max(0, self.current_position - len(self.auction))

    def _go_card_step(self, step: int):
        self.current_position = min(self.max_position, len(self.auction) + step)
        self._update_display()

    def _on_try(self):
        from .whatif_dialog import open_whatif
        b = self.board
        contract = getattr(b, "contract", None) if b is not None else None
        step = self._cards_played() if self.current_position >= len(self.auction) else 0
        open_whatif(self, self.original_hands or {}, contract, self.auction, self.tricks, step,
                    board_number=getattr(b, "board_number", 1) or 1,
                    vulnerability=getattr(b, "vulnerability", None),
                    record_declarer_tricks=getattr(b, "declarer_tricks", None) if self.tricks else None,
                    title=f"Board {getattr(b, 'board_number', '')}")

    def _on_try_call(self):
        from .whatif_bid_dialog import open_whatif_bid, user_call_steps
        from .whatif_dialog import human_seats
        b = self.board
        if b is None:
            return
        humans = human_seats(self)
        step = None
        if self.current_position < len(self.auction):
            mine = user_call_steps(list(self.auction), b.dealer, humans)
            before = [i for i in mine if i <= self.current_position]
            step = before[-1] if before else (mine[0] if mine else None)
        ns = ew = ""
        try:
            from backend.config import get_config_manager
            from backend import side_systems
            names = side_systems.side_names_from_prefs(get_config_manager().config.preferences)
            ns, ew = names.get("NS", ""), names.get("EW", "")
        except Exception:
            pass
        open_whatif_bid(self, self.original_hands or {}, b.dealer, getattr(b, "vulnerability", None),
                        list(self.auction), step=step, ns_system=ns, ew_system=ew,
                        board_number=getattr(b, "board_number", 1) or 1,
                        record_contract=getattr(b, "contract", None),
                        record_declarer_tricks=getattr(b, "declarer_tricks", None) if self.tricks else None,
                        title=f"Board {getattr(b, 'board_number', '')}", controlled=humans)

    def _go_next_dd(self):
        from . import dd_review
        cur = self._cards_played() if self.current_position >= len(self.auction) else -1
        nxt = dd_review.next_step([self.lost or []], cur)
        if nxt is not None:
            self._go_card_step(nxt)

    def _setup_ui(self):
        layout = QVBoxLayout(self)
        layout.setSpacing(10)

        nav_frame = QFrame()
        nav_frame.setStyleSheet("""
            QFrame {
                background-color: #e8e8e8;
                border: 1px solid #a0a0a0;
                border-radius: 4px;
            }
        """)
        nav_layout = QHBoxLayout(nav_frame)

        self.first_btn = QPushButton("|<")
        self.first_btn.setToolTip("Jump to start of deal")
        self.first_btn.setMaximumWidth(40)
        self.first_btn.clicked.connect(self._go_first)
        nav_layout.addWidget(self.first_btn)

        self.prev_trick_btn = QPushButton("<<")
        self.prev_trick_btn.setToolTip("Back one trick")
        self.prev_trick_btn.setMaximumWidth(40)
        self.prev_trick_btn.clicked.connect(self._go_prev_trick)
        nav_layout.addWidget(self.prev_trick_btn)

        self.prev_btn = QPushButton("<")
        self.prev_btn.setToolTip("Back one card / bid")
        self.prev_btn.setMaximumWidth(40)
        self.prev_btn.clicked.connect(self._go_prev)
        nav_layout.addWidget(self.prev_btn)

        self.position_label = QLabel("Position: 0 / 0")
        self.position_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.position_label.setMinimumWidth(180)
        nav_layout.addWidget(self.position_label)

        self.next_btn = QPushButton(">")
        self.next_btn.setToolTip("Forward one card / bid")
        self.next_btn.setMaximumWidth(40)
        self.next_btn.clicked.connect(self._go_next)
        nav_layout.addWidget(self.next_btn)

        self.next_trick_btn = QPushButton(">>")
        self.next_trick_btn.setToolTip("Forward one trick")
        self.next_trick_btn.setMaximumWidth(40)
        self.next_trick_btn.clicked.connect(self._go_next_trick)
        nav_layout.addWidget(self.next_trick_btn)

        self.last_btn = QPushButton(">|")
        self.last_btn.setToolTip("Jump to end of deal")
        self.last_btn.setMaximumWidth(40)
        self.last_btn.clicked.connect(self._go_last)
        nav_layout.addWidget(self.last_btn)

        from . import dd_review
        self.next_dd_btn = QPushButton(dd_review.NEXT_LABEL)
        self.next_dd_btn.setToolTip(dd_review.NEXT_TIP)
        self.next_dd_btn.clicked.connect(self._go_next_dd)
        self.next_dd_btn.setMinimumWidth(self.next_dd_btn.sizeHint().width() + 12)
        nav_layout.addWidget(self.next_dd_btn)

        from .whatif_dialog import TRY_LABEL, TRY_TIP
        self.try_btn = QPushButton(TRY_LABEL)
        self.try_btn.setToolTip(TRY_TIP.split(" A click on")[0]
                                + " It starts at this position (at your next turn).")
        self.try_btn.setMinimumWidth(self.try_btn.sizeHint().width() + 12)
        self.try_btn.clicked.connect(self._on_try)
        nav_layout.addWidget(self.try_btn)
        from .whatif_bid_dialog import TRY_CALL_LABEL, TRY_CALL_TIP
        self.try_call_btn = QPushButton(TRY_CALL_LABEL)
        self.try_call_btn.setToolTip(TRY_CALL_TIP)
        self.try_call_btn.setMinimumWidth(self.try_call_btn.sizeHint().width() + 12)
        self.try_call_btn.clicked.connect(self._on_try_call)
        nav_layout.addWidget(self.try_call_btn)

        nav_layout.addStretch()

        self.analysis_btn = QPushButton("Analysis")
        self.analysis_btn.clicked.connect(self._on_analysis)
        nav_layout.addWidget(self.analysis_btn)

        self.actions_btn = QPushButton("Actions")
        self.actions_btn.clicked.connect(self._on_actions)
        nav_layout.addWidget(self.actions_btn)

        layout.addWidget(nav_frame)

        content_splitter = QSplitter(Qt.Orientation.Horizontal)

        auction_group = QGroupBox("Auction")
        auction_layout = QVBoxLayout(auction_group)
        self.auction_display = QLabel()
        self.auction_display.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.auction_display.setWordWrap(True)
        self.auction_display.setStyleSheet("""
            QLabel {
                background-color: #ffffff;
                padding: 10px;
                font-family: monospace;
            }
        """)
        auction_layout.addWidget(self.auction_display)
        content_splitter.addWidget(auction_group)

        play_group = QGroupBox("Play")
        play_layout = QVBoxLayout(play_group)
        self.play_display = QLabel()
        self.play_display.setAlignment(Qt.AlignmentFlag.AlignTop)
        self.play_display.setWordWrap(True)
        self.play_display.setStyleSheet("""
            QLabel {
                background-color: #ffffff;
                padding: 10px;
                font-family: monospace;
            }
        """)
        play_layout.addWidget(self.play_display)
        content_splitter.addWidget(play_group)

        layout.addWidget(content_splitter)

        self.lost_list = dd_review.LostList(max_height=150)
        self.lost_list.jump.connect(self._go_card_step)
        layout.addWidget(self.lost_list)

        action_frame = QFrame()
        action_frame.setStyleSheet("""
            QFrame {
                background-color: #f0f0f0;
                border: 1px solid #a0a0a0;
                border-radius: 4px;
            }
        """)
        action_layout = QHBoxLayout(action_frame)
        action_layout.addWidget(QLabel("Current action:"))
        self.action_label = QLabel("<i>Start of deal</i>")
        self.action_label.setStyleSheet("font-weight: bold;")
        action_layout.addWidget(self.action_label)
        action_layout.addStretch()
        layout.addWidget(action_frame)

        if self.contract:
            result_text = f"Contract: {self.contract}"
            result_label = QLabel(f"<b>{result_text}</b>")
            result_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
            layout.addWidget(result_label)

        button_layout = QHBoxLayout()

        self.close_btn = QPushButton("Close")
        self.close_btn.clicked.connect(self.accept)
        self.close_btn.setMinimumWidth(80)
        button_layout.addWidget(self.close_btn)

        button_layout.addStretch()

        self.help_btn = QPushButton("Help")
        self.help_btn.setMinimumWidth(80)
        button_layout.addWidget(self.help_btn)

        layout.addLayout(button_layout)

    def _format_auction(self):
        if not self.auction:
            return "<i>No auction</i>"

        dealer_offset = 0
        if self.board and hasattr(self.board, 'dealer'):
            dealer_offset = self.board.dealer.value

        html = "<table style='border-collapse: collapse;'>"
        html += "<tr><th>N</th><th>E</th><th>S</th><th>W</th></tr>"

        html += "<tr>"
        for i in range(4):
            if i < dealer_offset:
                html += "<td style='padding: 2px 8px; text-align: center;'>-</td>"
            else:
                break

        bids_shown = 0
        for i, bid in enumerate(self.auction):
            pos_in_row = (dealer_offset + i) % 4
            if pos_in_row == 0 and i > 0:
                html += "</tr><tr>"

            bid_num = i + 1
            style = "padding: 2px 8px; text-align: center;"
            if bid_num <= self.current_position:
                bid_str = self._format_bid(bid)
            else:
                bid_str = "?"
                style += " color: #808080;"

            html += f"<td style='{style}'>{bid_str}</td>"

        html += "</tr></table>"
        return html

    def _format_bid(self, bid):
        if hasattr(bid, 'is_pass') and bid.is_pass:
            return "Pass"
        elif hasattr(bid, 'is_double') and bid.is_double:
            return "X"
        elif hasattr(bid, 'is_redouble') and bid.is_redouble:
            return "XX"
        elif hasattr(bid, 'level') and hasattr(bid, 'suit'):
            level = bid.level
            if bid.suit:
                suit_name = bid.suit.name.upper()
                symbol = self.SUIT_SYMBOLS.get(suit_name, suit_name[0])
                color = self.SUIT_COLORS.get(suit_name, '#000000')
                return f"{level}<span style='color:{color}'>{symbol}</span>"
            return f"{level}NT"
        return str(bid)

    def _format_play(self):
        if not self.tricks:
            return "<i>No play</i>"

        cards_in_auction = len(self.auction)
        cards_shown = max(0, self.current_position - cards_in_auction)

        html = ("<table style='border-collapse: collapse;'>"
                "<tr><th>#</th><th>N</th><th>E</th><th>S</th>"
                "<th>W</th></tr>")

        seats = ['N', 'E', 'S', 'W']
        card_count = 0
        for trick_num, trick in enumerate(self.tricks):
            html += (f"<tr><td style='padding: 2px 4px;'>"
                     f"<b>{trick_num + 1}</b></td>")
            cards_list = list(getattr(trick, 'cards', []) or [])
            leader = getattr(trick, 'leader', None)
            winner = getattr(trick, 'winner', None)
            leader_idx = 0
            if leader is not None and hasattr(leader, 'value'):
                leader_idx = int(leader.value)
            winner_char = (seats[int(winner.value)]
                           if winner is not None
                           and hasattr(winner, 'value') else '')
            cards_by_seat = {}
            for j, c in enumerate(cards_list):
                seat_idx = (leader_idx + j) % 4
                cards_by_seat[seats[seat_idx]] = (c, j)
            trick_complete_at = card_count + len(cards_list) - 1
            for seat in seats:
                entry = cards_by_seat.get(seat)
                style = "padding: 2px 8px; text-align: center;"
                if entry is not None:
                    card, j_in_trick = entry
                    card_index_global = card_count + j_in_trick
                    if card_index_global < cards_shown:
                        card_str = self._format_card(card) if card else "-"
                        if (seat == winner_char
                                and trick_complete_at < cards_shown):
                            style += (" font-weight: bold;"
                                      " background-color: #ffd24a;"
                                      " color: #202020;")
                        if self._is_lost(seat, card):
                            style += " border: 2px solid #d32f2f;"
                    else:
                        card_str = "?"
                        style += " color: #808080;"
                else:
                    card_str = ""
                html += f"<td style='{style}'>{card_str}</td>"
            card_count += len(cards_list)
            html += "</tr>"
        html += "</table>"
        return html

    def _is_lost(self, seat_char: str, card) -> bool:
        from backend.models import Seat
        try:
            seat = Seat("NESW".index(seat_char))
            return (seat, card.suit, card.rank) in self._lost_keys
        except (ValueError, AttributeError):
            return False

    def _format_card(self, card):
        if hasattr(card, 'suit') and hasattr(card, 'rank'):
            suit_name = card.suit.name.upper()
            symbol = self.SUIT_SYMBOLS.get(suit_name, suit_name[0])
            color = self.SUIT_COLORS.get(suit_name, '#000000')
            rank_char = self._rank_to_char(card.rank)
            return f"<span style='color:{color}'>{symbol}</span>{rank_char}"
        return str(card) if card else "-"

    def _rank_to_char(self, rank):
        from backend.models import Rank
        if hasattr(rank, 'to_char'):
            return rank.to_char()
        return Rank(int(rank)).to_char()

    def _update_action_label(self):
        if self.current_position == 0:
            self.action_label.setText("<i>Start of deal</i>")
        elif self.current_position <= len(self.auction):
            bid_idx = self.current_position - 1
            if bid_idx < len(self.auction):
                bid = self.auction[bid_idx]
                bid_str = self._format_bid(bid)
                self.action_label.setText(f"Bid: {bid_str}")
        else:
            card_pos = self.current_position - len(self.auction) - 1
            trick_num = card_pos // 4
            card_in_trick = card_pos % 4
            self.action_label.setText(f"Trick {trick_num + 1}, card {card_in_trick + 1}")

    def _go_first(self):
        self.current_position = 0
        self._update_display()

    def _go_prev(self):
        if self.current_position > 0:
            self.current_position -= 1
            self._update_display()

    def _go_next(self):
        if self.current_position < self.max_position:
            self.current_position += 1
            self._update_display()

    def _go_last(self):
        self.current_position = self.max_position
        self._update_display()

    def _trick_boundary(self, n_back: int) -> int:
        auction_len = len(self.auction)
        if self.current_position <= auction_len:
            if n_back > 0:
                return 0
            return min(self.max_position, auction_len + 4)
        cards_in = self.current_position - auction_len
        current_trick = (cards_in - 1) // 4
        target_trick = current_trick - n_back
        if target_trick < 0:
            return auction_len
        target_end = auction_len + (target_trick + 1) * 4
        if target_end > self.max_position:
            target_end = self.max_position
        return max(0, target_end)

    def _go_prev_trick(self):
        self.current_position = self._trick_boundary(1)
        self._update_display()

    def _go_next_trick(self):
        self.current_position = self._trick_boundary(-1)
        self._update_display()

    def _on_analysis(self):
        from .deal_analysis import DealAnalysisDialog
        from .dialog_style import show_modeless
        dlg = DealAnalysisDialog(
            self,
            board=self.board,
            auction=self.auction,
            tricks=self.tricks,
            engine=self.engine,
            original_hands=self.original_hands,
        )
        show_modeless(dlg)

    def closeEvent(self, event):
        if self.table_view is not None and self.original_hands:
            try:
                self.table_view.end_review()
                self.table_view.show_end_of_hand_view(
                    self.original_hands, self.tricks)
                self.table_view.hide_all_hands()
            except Exception:
                pass
        super().closeEvent(event)

    def _on_actions(self):
        from PyQt6.QtWidgets import QMessageBox
        QMessageBox.information(
            self, "Actions",
            "Action preparation isn't implemented in bridgeIQ — "
            "the live blunder check during play covers the same "
            "ground (Configuration → Preferences → "
            "Blunder check).")

    def _update_display(self):
        self.position_label.setText(
            f"Position: {self.current_position} / {self.max_position}")
        self.first_btn.setEnabled(self.current_position > 0)
        self.prev_btn.setEnabled(self.current_position > 0)
        self.next_btn.setEnabled(self.current_position < self.max_position)
        self.last_btn.setEnabled(self.current_position < self.max_position)
        self.prev_trick_btn.setEnabled(
            self.current_position > len(self.auction))
        self.next_trick_btn.setEnabled(
            self.current_position < self.max_position
            and len(self.tricks) > 0)
        self.auction_display.setText(self._format_auction())
        self.play_display.setText(self._format_play())
        self._update_action_label()
        from . import dd_review
        in_play = self.current_position >= len(self.auction)
        if self.lost is None:
            self.lost_list.set_pending()
        else:
            self.lost_list.set_lost(self.lost, self._cards_played() if in_play else None)
        self.next_dd_btn.setEnabled(dd_review.next_step(
            [self.lost or []], self._cards_played() if in_play else -1) is not None)
        self._sync_table_view()

    def _sync_table_view(self):
        if self.table_view is None or not self.original_hands:
            return
        auction_len = len(self.auction)
        cards_played = max(0, self.current_position - auction_len)
        try:
            self.table_view.show_review_position(
                self.original_hands, self.tricks, cards_played,
                dd_lost=self._lost_keys)
        except Exception:
            pass
