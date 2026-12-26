# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import re
from PyQt6.QtWidgets import (
    QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QGridLayout,
    QSplitter, QMenuBar, QMenu, QStatusBar, QToolBar, QLabel,
    QProgressBar, QMessageBox, QFileDialog, QApplication,
    QDockWidget, QPushButton, QFrame, QSizePolicy, QInputDialog,
    QDialog, QStackedWidget, QTextEdit
)
from PyQt6.QtCore import Qt, QTimer, pyqtSignal, QThread, pyqtSlot, QPoint
from PyQt6.QtGui import QAction, QKeySequence, QFont, QIcon

from .table_view import TableView, COLORS
from .bidding_box import BiddingBox
from .game_logger import GameLogger
from .dialogs.player_config import PlayerConfigDialog
from .dialogs.match_control import MatchControlDialog
from .dialogs.deal_filter import DealFilterDialog
from .dialogs.score_table import ScoreTableDialog
from .dialogs.simulation import SimulationDialog
from .dialogs.refprog_simulation import RefProgSimulationDialog
from .dialogs.preferences import PreferencesDialog
from .dialogs.deal_entry import DealEntryDialog
from .dialogs.scoring_table import ScoringTableDialog
from .dialogs.info_tables import IMPTableDialog, ProbabilitiesDialog, ScoringReferenceDialog
from .dialogs.bidding_system import BiddingSystemDialog
from .dialogs.end_of_hand import EndOfHandDialog, PassedOutDialog
from .dialogs.teams_score import TeamsScoreDialog
from .dialogs.replay_view import ReplayViewDialog
from .dialogs.deal_converter import DealConverterDialog
from .together import TogetherMixin
from .dialogs.connect_server_dialog import ConnectServerDialog
from .dialogs.network_lobby_dialog import NetworkLobbyDialog
from .dialogs.programming_help import ProgrammingHelpDialog

from backend import BridgeEngine, BoardState
from network import NetworkGameController
from backend.models import (
    Seat, Suit, Rank, Vulnerability, Bid, Card, Contract, Hand, PlayerType, Player, Trick,
    BenTable, BenBoardRun, BenTeamsMatch
)
from backend.pavlicek import number_to_deal, parse_deal_number, deal_to_number, format_deal_base72, int_to_base72
from backend.config import get_config_manager, ConfigManager
from backend.scoring import ScoringTable, ScoringType, BoardResult, calculate_contract_score
from backend.match_controller import TeamsMatchController

from typing import Optional, Dict, List


class EngineWorker(QThread):

    bid_ready = pyqtSignal(object)
    card_ready = pyqtSignal(object)
    error = pyqtSignal(str)

    def __init__(self, engine: BridgeEngine, parent=None):
        super().__init__(parent)
        self.engine = engine
        self.task = None
        self.board = None
        self.seat = None
        self.trick_cards = None

    def request_bid(self, board: BoardState, seat: Seat):
        if self.isRunning():
            return
        self.task = 'bid'
        self.board = board
        self.seat = seat
        self.start()

    def request_card(self, board: BoardState, seat: Seat, trick_cards=None):
        if self.isRunning():
            return False
        self.task = 'card'
        self.board = board
        self.seat = seat
        self.trick_cards = trick_cards or []
        self.start()
        return True

    def run(self):
        try:
            if self.task == 'bid':
                bidder = self.engine
                try:
                    from backend.config import get_config_manager
                    prefs = get_config_manager().config.preferences
                    if getattr(prefs, 'bidding_engine', 'BEN') == 'native':
                        from backend.native_bidder import NativeBiddingEngine
                        from backend import side_systems
                        names = side_systems.set_from_prefs(prefs)
                        bidder = NativeBiddingEngine(
                            system=names["NS" if self.seat.is_ns() else "EW"])
                except Exception:
                    bidder = self.engine
                response = bidder.get_bid(self.board, self.seat)
                self.bid_ready.emit(response)
            elif self.task == 'card':
                from backend.config import get_config_manager
                prefs = get_config_manager().config.preferences
                try:
                    from backend import side_systems, bid_sim
                    side_systems.set_from_prefs(prefs)
                    bid_sim.set_table_system_from_prefs(prefs)
                except Exception:
                    pass
                if getattr(prefs, 'use_nopeek_play', True):
                    from backend import nopeek
                    from backend.engine import EngineResponse
                    explain = {}
                    card = nopeek.decide(self.board, self.seat, self.trick_cards,
                                         explain=explain)
                    self.card_ready.emit(EngineResponse(
                        action=card, who="no-peek",
                        reason=explain.get("reason", ""),
                        reason_tag=explain.get("tag", "")))
                    return
                is_opening_lead = (
                    len(self.board.tricks) == 0 and
                    (not self.board.current_trick or len(self.board.current_trick.cards) == 0)
                )
                if is_opening_lead:
                    response = self.engine.get_opening_lead(self.board)
                else:
                    if prefs.use_monte_carlo_play:
                        response = self.engine.get_mc_card_play(
                            self.board, self.seat, self.trick_cards
                        )
                    elif prefs.use_double_dummy_play:
                        response = self.engine.get_dd_card_play(
                            self.board, self.seat, self.trick_cards
                        )
                    else:
                        response = self.engine.get_card_play(
                            self.board, self.seat, self.trick_cards
                        )
                self.card_ready.emit(response)
        except Exception as e:
            import traceback
            traceback.print_exc()
            self.error.emit(str(e))


class GameController:

    def __init__(self, engine: BridgeEngine):
        self.engine = engine
        self.board: Optional[BoardState] = None
        self.players: Dict[Seat, Player] = {}
        self.current_phase = 'idle'
        self.current_seat: Optional[Seat] = None
        self.declarer: Optional[Seat] = None
        self.dummy: Optional[Seat] = None
        self.opening_leader: Optional[Seat] = None
        self.human_controls_declarer = False

        for seat in Seat:
            self.players[seat] = Player(
                seat=seat,
                player_type=PlayerType.COMPUTER if seat != Seat.SOUTH else PlayerType.HUMAN
            )
        try:
            from backend import learned_infer
            learned_infer.set_seat_provider(lambda: learned_infer.types_from_players(self.players))
        except Exception:
            pass

    def new_deal(self, board_number: int = None) -> BoardState:
        self.board = self.engine.random_deal(board_number)
        self.current_phase = 'bidding'
        self.current_seat = self.board.dealer
        self.declarer = None
        self.dummy = None
        self.opening_leader = None
        self.human_controls_declarer = False
        return self.board

    def load_deal(self, pbn: str, board_number: int = 1) -> BoardState:
        self.board = BoardState.from_pbn_deal(pbn, board_number)
        self.current_phase = 'bidding'
        self.current_seat = self.board.dealer
        self.declarer = None
        self.dummy = None
        return self.board

    def is_human_turn(self) -> bool:
        if self.current_seat is None:
            return False

        if self.current_phase == 'play':
            result = self._human_controls_seat(self.current_seat)
            return result
        else:
            pass

        return self.players[self.current_seat].player_type == PlayerType.HUMAN

    def _human_controls_seat(self, seat: Seat) -> bool:
        if self.players[seat].player_type == PlayerType.HUMAN:
            return True

        if self.human_controls_declarer:
            result = seat in (self.declarer, self.dummy)
            return result

        return False

    def make_bid(self, bid: Bid) -> bool:
        if self.current_phase != 'bidding':
            return False

        self.board.auction.append(bid)

        if self.board.is_auction_complete():
            if self.board.is_passed_out():
                self.current_phase = 'finished'
            else:
                self._setup_play()
            return True

        self.current_seat = self.current_seat.next()
        return True

    def set_contract_direct(self, contract: Contract):
        self.board.contract = contract
        self.board.auction = [Bid(level=contract.level,
                                  suit=contract.suit,
                                  is_double=contract.doubled,
                                  is_redouble=contract.redoubled)]
        self.declarer = contract.declarer
        self.dummy = contract.declarer.partner()
        self.opening_leader = contract.declarer.next()
        self.current_seat = self.opening_leader
        self.current_phase = 'play'

        human_seat = next((s for s, p in self.players.items()
                           if p.player_type == PlayerType.HUMAN), None)
        if human_seat is not None:
            self.human_controls_declarer = human_seat in (self.declarer,
                                                          self.dummy)

    def _setup_play(self):
        auction = self.board.auction

        level = 0
        suit = None
        declarer = None
        doubled = False
        redoubled = False

        for i, bid in enumerate(auction):
            if not bid.is_pass and not bid.is_double and not bid.is_redouble:
                level = bid.level
                suit = bid.suit
                doubled = False
                redoubled = False
                bidder_seat = Seat((self.board.dealer.value + i) % 4)

                side_ns = bidder_seat.is_ns()
                for j, b in enumerate(auction[:i+1]):
                    if not b.is_pass and not b.is_double and not b.is_redouble:
                        if b.suit == suit:
                            b_seat = Seat((self.board.dealer.value + j) % 4)
                            if b_seat.is_ns() == side_ns:
                                declarer = b_seat
                                break
            elif bid.is_double:
                doubled = True
                redoubled = False
            elif bid.is_redouble:
                redoubled = True

        self.board.contract = Contract(
            level=level,
            suit=suit,
            doubled=doubled,
            redoubled=redoubled,
            declarer=declarer
        )

        self.declarer = declarer
        self.dummy = declarer.partner()
        self.opening_leader = declarer.next()
        try:
            auc = " ".join(b.symbol() for b in auction)
            print(f"[_setup_play] board={self.board.board_number} "
                  f"dealer={self.board.dealer.to_char()} "
                  f"auction=[{auc}] "
                  f"contract={self.board.contract.to_str()} "
                  f"declarer={declarer.to_char()} "
                  f"opening_leader={self.opening_leader.to_char()}",
                  flush=True)
        except Exception:
            pass

        human_seat = None
        for seat, player in self.players.items():
            if player.player_type == PlayerType.HUMAN:
                human_seat = seat
                break

        if human_seat is not None:
            self.human_controls_declarer = (human_seat == self.declarer or human_seat == self.dummy)
        else:
            pass

        self.current_phase = 'play'
        self.current_seat = self.opening_leader

    def play_card(self, card: Card) -> bool:
        if self.current_phase != 'play':
            return False

        if self.current_seat in self.board.hands:
            self.board.hands[self.current_seat].remove_card(card)

        if not self.board.current_trick:
            self.board.current_trick = Trick(leader=self.current_seat)

        trump = self.board.contract.suit if self.board.contract.suit != Suit.NOTRUMP else None
        self.board.current_trick.add_card(card, trump)

        if self.board.current_trick.is_complete():
            winner = self.board.current_trick.winner
            self.board.tricks.append(self.board.current_trick)

            if winner.is_ns() == self.board.contract.declarer.is_ns():
                self.board.declarer_tricks += 1
            else:
                self.board.defense_tricks += 1

            if len(self.board.tricks) == 13:
                self.current_phase = 'finished'
                self._review_human_signals()
                self._review_partner_discards()
                return True

            self.current_phase = 'waiting_next'
            self.current_seat = winner
            return True
        else:
            self.current_seat = self.current_seat.next()

        return True

    def _review_human_signals(self):
        try:
            from backend import signal_read, signal_trust
            c = self.board.contract
            if c is None:
                return
            decl = c.declarer
            trump = c.suit if c.suit != Suit.NOTRUMP else None
            humans = [s for s, p in self.players.items()
                      if p.player_type == PlayerType.HUMAN
                      and s.is_ns() != decl.is_ns()]
            for h in humans:
                recs = signal_read.read(self.board, h.partner(), decl, trump)
                signal_trust.review_hand(recs, set())
        except Exception:
            pass

    def _review_partner_discards(self):
        try:
            from backend import signal_trust
            c = self.board.contract
            if c is None:
                return
            decl = c.declarer
            trump = c.suit if c.suit != Suit.NOTRUMP else None
            for s, p in self.players.items():
                if p.player_type != PlayerType.HUMAN and s.is_ns() != decl.is_ns():
                    signal_trust.review_board(self.board, s, decl, trump)
        except Exception:
            pass

    def advance_to_next_trick(self):
        if self.current_phase == 'waiting_next':
            self.board.current_trick = None
            self.current_phase = 'play'

    def get_lead_suit(self) -> Optional[Suit]:
        if self.board.current_trick and self.board.current_trick.cards:
            return self.board.current_trick.cards[0].suit
        return None

    def get_trick_winner(self) -> Optional[Seat]:
        if self.board.tricks:
            return self.board.tricks[-1].winner
        return None


class BiddingFlowchartDialog(QDialog):

    def __init__(self, parent, board, seat, system):
        super().__init__(parent)
        self.setWindowTitle("Bidding flowchart")
        self.resize(960, 720)
        layout = QVBoxLayout(self)
        header = QLabel(
            f"<b>Seat:</b> {seat.name} &nbsp;&nbsp;&nbsp; "
            f"<b>System:</b> "
            f"{getattr(system, 'name', '—') if system else '—'}")
        header.setStyleSheet("padding: 4px;")
        layout.addWidget(header)
        from backend import bidding_flowchart
        import subprocess
        try:
            puml, commentary = bidding_flowchart.flowchart_for(
                board, seat, system)
        except Exception as ex:
            puml, commentary = "", f"Couldn't build flowchart: {ex!r}"
        png_bytes = b""
        if puml:
            try:
                out = subprocess.run(
                    ["plantuml", "-pipe", "-tpng"],
                    input=puml.encode("utf-8"),
                    capture_output=True, timeout=15)
                png_bytes = out.stdout if out.returncode == 0 else b""
            except Exception as ex:
                commentary = (commentary + "\n\n(plantuml render "
                              f"failed: {ex!r})")
        from PyQt6.QtWidgets import QScrollArea
        from PyQt6.QtGui import QPixmap
        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        image_label = QLabel()
        if png_bytes:
            pix = QPixmap()
            pix.loadFromData(png_bytes)
            image_label.setPixmap(pix)
        else:
            image_label.setText(
                "(no flowchart available for this auction position)")
            image_label.setStyleSheet("padding: 24px; color: #888;")
        scroll.setWidget(image_label)
        layout.addWidget(scroll, stretch=1)
        if commentary:
            from PyQt6.QtWidgets import QPlainTextEdit
            com = QPlainTextEdit(commentary)
            com.setReadOnly(True)
            com.setMaximumHeight(120)
            layout.addWidget(com)
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(self.accept)
        bot = QHBoxLayout()
        bot.addStretch()
        bot.addWidget(close_btn)
        layout.addLayout(bot)


class AuctionInterpretationDialog(QDialog):

    def __init__(self, parent, board, system):
        super().__init__(parent)
        self.setWindowTitle("Auction interpretation")
        self.resize(960, 560)
        self.setStyleSheet("""
            QDialog { background-color: #fafafa; color: #111; }
            QLabel { color: #111; }
            QTableWidget {
                background-color: #ffffff;
                alternate-background-color: #f0f4f8;
                color: #111;
                font-size: 14px;
                gridline-color: #c0c0c0;
            }
            QHeaderView::section {
                background-color: #d0d8e0;
                color: #111;
                font-weight: bold;
                font-size: 14px;
                padding: 4px;
                border: 1px solid #a0a0a0;
            }
            QPushButton {
                background-color: #e0e0e0;
                color: #111;
                padding: 6px 14px;
                font-size: 14px;
            }
        """)
        layout = QVBoxLayout(self)
        from backend.models import Seat as _Seat, Suit as _Suit
        dealer_name = {
            _Seat.NORTH: "North", _Seat.EAST: "East",
            _Seat.SOUTH: "South", _Seat.WEST: "West",
        }.get(board.dealer, str(board.dealer))
        vul_name = str(board.vulnerability).replace(
            "Vulnerability.", "")
        system_name = getattr(system, "name", "—") if system else "—"
        header = QLabel(
            f"<b>Dealer:</b> {dealer_name} &nbsp;&nbsp; "
            f"<b>Vul:</b> {vul_name} &nbsp;&nbsp; "
            f"<b>System:</b> {system_name}")
        header.setStyleSheet(
            "padding: 6px; font-size: 15px;")
        layout.addWidget(header)
        from PyQt6.QtWidgets import (
            QTableWidget, QTableWidgetItem, QHeaderView, QAbstractItemView)
        self.table = QTableWidget()
        self.table.setAlternatingRowColors(True)
        self.table.setColumnCount(3)
        self.table.setHorizontalHeaderLabels(
            ["Bidder", "Bid", "Meaning"])
        self.table.verticalHeader().setDefaultSectionSize(28)
        self.table.setEditTriggers(
            QAbstractItemView.EditTrigger.NoEditTriggers)
        self.table.setSelectionBehavior(
            QAbstractItemView.SelectionBehavior.SelectRows)
        h = self.table.horizontalHeader()
        h.setSectionResizeMode(
            0, QHeaderView.ResizeMode.ResizeToContents)
        h.setSectionResizeMode(
            1, QHeaderView.ResizeMode.ResizeToContents)
        h.setSectionResizeMode(
            2, QHeaderView.ResizeMode.Stretch)
        layout.addWidget(self.table, stretch=1)
        try:
            from backend import auction_inference
            rows = auction_inference.explain_each_bid(board, system)
        except Exception:
            rows = []
        self.table.setRowCount(len(rows))
        for r, step in enumerate(rows):
            seat_c = step["bidder"].name[0]
            self.table.setItem(r, 0, QTableWidgetItem(seat_c))
            self.table.setItem(r, 1, QTableWidgetItem(
                self._bid_str(step["bid"])))
            meaning = "; ".join(step["reasons"])
            if not meaning:
                if step["bid"].is_pass:
                    meaning = "Pass"
                elif step["bid"].is_double:
                    meaning = "Double"
                elif step["bid"].is_redouble:
                    meaning = "Redouble"
                else:
                    meaning = "(no specific rule fired — bid stands "
                    "on its natural meaning)"
            item = QTableWidgetItem(meaning)
            item.setToolTip(meaning)
            self.table.setItem(r, 2, item)
        self.table.resizeRowsToContents()
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(self.accept)
        bot = QHBoxLayout()
        bot.addStretch()
        bot.addWidget(close_btn)
        layout.addLayout(bot)

    @staticmethod
    def _bid_str(b):
        from backend.models import Suit
        if b.is_pass:
            return "Pass"
        if b.is_double:
            return "Dbl"
        if b.is_redouble:
            return "Rdbl"
        if b.suit is None:
            suit_c = "?"
        elif b.suit == Suit.NOTRUMP:
            suit_c = "NT"
        else:
            suit_c = b.suit.to_char()
        return f"{b.level}{suit_c}"


class ToolbarButton(QPushButton):

    def __init__(self, text: str, parent=None):
        super().__init__(text, parent)
        self.setFont(QFont("Arial", 11, QFont.Weight.Bold))
        self.setMinimumWidth(85)
        self.setMinimumHeight(30)
        self.setStyleSheet(f"""
            QPushButton {{
                background-color: {COLORS['button_bg']};
                color: {COLORS['button_text']};
                border: 1px solid #2f4256;
                border-radius: 4px;
                padding: 4px 10px;
            }}
            QPushButton:hover {{
                background-color: #34465c;
                border: 1px solid {COLORS['gold']};
            }}
            QPushButton:pressed {{
                background-color: #22303f;
            }}
            QPushButton:disabled {{
                background-color: #1a2330;
                color: #5a6675;
            }}
        """)


NETWORK_TRICK_SHOW_MS = 2500


class MainWindow(TogetherMixin, QMainWindow):

    def __init__(self):
        super().__init__()
        self.together_init()

        self.setWindowTitle("BridgeIQ")
        self.setMinimumSize(1200, 920)

        self.setStyleSheet(f"""
            QMainWindow {{ background-color: {COLORS['background']}; }}
            QWidget#centralArea {{
                background: qradialgradient(cx:0.5, cy:0.30, radius:1.15,
                    fx:0.5, fy:0.30, stop:0 #18262f, stop:0.8 {COLORS['background']});
            }}
            QMenuBar {{ background-color: {COLORS['background']}; color: #eef3f7; }}
            QMenuBar::item {{ background: transparent; padding: 4px 11px; }}
            QMenuBar::item:selected {{ background-color: #34465c; }}
            QMenu {{
                background-color: #f0f0f0;
                color: #000000;
                border: 1px solid #606060;
                padding: 4px;
            }}
            QMenu::item {{
                background-color: #f0f0f0;
                padding: 6px 30px 6px 20px;
                color: #000000;
            }}
            QMenu::item:selected {{
                background-color: #3070b0;
                color: #ffffff;
            }}
            QMenu::item:disabled {{
                color: #808080;
            }}
            QMenu::separator {{
                height: 1px;
                background-color: #a0a0a0;
                margin: 4px 10px;
            }}
            QComboBox QAbstractItemView {{
                background-color: #f0f0f0;
                color: #000000;
                selection-background-color: #3070b0;
                selection-color: #ffffff;
            }}
        """)

        self.engine = BridgeEngine(verbose=False)
        self.controller = GameController(self.engine)
        self._sync_keep_warm()

        self.engine_worker = None

        self.game_logger = GameLogger()
        self.original_hands: Optional[Dict[Seat, Hand]] = None
        self.card_history: List[tuple] = []

        self.scoring_table = ScoringTable(ScoringType.TEAMS)

        self.teams_match: Optional[BenTeamsMatch] = None
        self.match_controller: Optional[TeamsMatchController] = None

        self._pending_closed_room: Optional[dict] = None
        self._closed_room_async_started: Optional[int] = None
        self._claude_pending: Optional[dict] = None
        self._claude_hand_logs: Dict[tuple, dict] = {}

        self._user_seat: Seat = Seat.SOUTH

        self._one_player_active: bool = False
        self._one_player_known_seats: set = set()

        self.network_controller = NetworkGameController(self)
        self._setup_network_signals()

        self.config_manager = get_config_manager()

        from .styles import set_suit_color_mode, SuitColorMode
        if self.config_manager.config.preferences.legacy_colors:
            set_suit_color_mode(SuitColorMode.TRADITIONAL)
        else:
            set_suit_color_mode(SuitColorMode.FOUR_COLOR)

        try:
            from . import table_view as _tv
            _scr = QApplication.primaryScreen().availableGeometry()
            _tv.set_card_scale(min(_scr.width() / 1920, (_scr.height() + 40) / 1080))
        except Exception:
            pass

        self._setup_ui()
        self._setup_menus()
        self._setup_bottom_toolbar()
        self._setup_statusbar()
        self._setup_bid_info_window()
        self._embed_bid_info_panel()
        self._apply_bid_info_visibility()
        self._apply_refprog_visibility()

        self._connect_signals()

        try:
            from .flow_bar import install as _install_flow
            _install_flow(self)
        except Exception as e:
            import traceback
            traceback.print_exc()
            print(f"flow bar unavailable: {e}", flush=True)

        self._maybe_restore_saved_match()

        QTimer.singleShot(100, self._initialize_engine)

    def _setup_ui(self):
        central = QWidget()
        central.setObjectName("centralArea")
        self.setCentralWidget(central)

        main_layout = QVBoxLayout(central)
        main_layout.setContentsMargins(0, 0, 0, 0)
        main_layout.setSpacing(0)

        content_widget = QWidget()
        content_widget.setStyleSheet("background: transparent;")
        content_layout = QHBoxLayout(content_widget)
        content_layout.setContentsMargins(5, 5, 5, 5)

        self.table_view = TableView()
        from .teaching_view import TeachingView
        self.teaching_view = TeachingView()
        self.table_stack = QStackedWidget()
        self.table_stack.addWidget(self.table_view)
        from PyQt6.QtWidgets import QScrollArea as _QScrollArea, QFrame as _QFrame
        self._teaching_scroll = _QScrollArea()
        self._teaching_scroll.setWidgetResizable(True)
        self._teaching_scroll.setFrameShape(_QFrame.Shape.NoFrame)
        self._teaching_scroll.setWidget(self.teaching_view)
        self.table_stack.addWidget(self._teaching_scroll)
        content_layout.addWidget(self.table_stack, stretch=3)
        self._teaching_timer = QTimer(self)
        self._teaching_timer.setInterval(500)
        self._teaching_timer.timeout.connect(self._refresh_teaching_view)
        app = QApplication.instance()
        if app is not None:
            app.installEventFilter(self)

        self.right_panel = QWidget()
        self.right_panel.setStyleSheet("background: transparent;")
        self.right_panel.setMaximumWidth(280)
        right_layout = QVBoxLayout(self.right_panel)
        right_layout.setContentsMargins(5, 5, 5, 5)

        self.bidding_box = BiddingBox(self.table_view)
        self.bidding_box.setObjectName("biddingBoxPanel")
        self.bidding_box.setAttribute(Qt.WidgetAttribute.WA_StyledBackground, True)
        self.bidding_box.setStyleSheet(
            "#biddingBoxPanel { background-color: #f4f6f8;"
            " border: 1px solid #d9b25b; border-radius: 6px; }"
            " #biddingBoxPanel QLabel { color: #1a1f29; }")
        from .drag_panel import GripBar, PanelDragger
        bb_grip = GripBar("Bidding box")
        bb_lay = self.bidding_box.layout()
        bb_lay.insertWidget(0, bb_grip)
        m = bb_lay.contentsMargins()
        bb_lay.setContentsMargins(m.left(), 0, m.right(), m.bottom())
        PanelDragger(self.bidding_box, "bidding_box", [bb_grip, self.bidding_box.bidder_label],
                     on_reset=self._place_bidding_overlays)

        self.analysis_label = QLabel("")
        self.analysis_label.setWordWrap(True)
        self.analysis_label.setFont(QFont("Monospace", 14))
        self.analysis_label.setStyleSheet(f"""
            QLabel {{
                background-color: #121922;
                border: 1px solid #243447;
                padding: 8px;
                font-family: monospace;
                font-size: 22px;
                color: {COLORS['text_white']};
            }}
        """)
        self.analysis_label.setMinimumHeight(100)
        right_layout.addWidget(self.analysis_label)

        self.analysis_label.setVisible(self.config_manager.config.preferences.show_ben_bid_analysis)

        self.book_note = QTextEdit()
        self.book_note.setReadOnly(True)
        self.book_note.setVisible(False)
        self.book_note.setMaximumHeight(360)
        self.book_note.setMinimumWidth(252)
        self.book_note.setStyleSheet(f"""
            QTextEdit {{
                background-color: #1b2330;
                border: 1px solid #c8a24a;
                border-radius: 4px;
                padding: 8px;
                font-family: 'DejaVu Sans', Arial, sans-serif;
                font-size: 14px;
                color: {COLORS['text_white']};
            }}
        """)
        right_layout.addWidget(self.book_note)

        right_layout.addStretch()
        content_layout.addWidget(self.right_panel)

        from backend.models import Seat as _Seat
        self.inference_boxes = {
            _Seat.WEST: self.table_view.west_inference_box,
            _Seat.EAST: self.table_view.east_inference_box,
        }

        main_layout.addWidget(content_widget, stretch=1)

        self._setup_status_strip(main_layout)

        self.toolbar_container = QFrame()
        self.toolbar_container.setStyleSheet(f"""
            QFrame {{
                background-color: {COLORS['panel_teal']};
                border-top: 2px solid #243447;
            }}
        """)
        self.toolbar_container.setFixedHeight(45)

        main_layout.addWidget(self.toolbar_container)

    def _setup_status_strip(self, main_layout):
        self.status_strip = QFrame()
        self.status_strip.setStyleSheet(
            "QFrame { background-color: #0d141c; "
            "border-top: 1px solid #243447; } QLabel { color: #9aa7b4; }")
        self.status_strip.setFixedHeight(24)
        row = QHBoxLayout(self.status_strip)
        row.setContentsMargins(8, 0, 8, 0)
        self.deal_info_label = QLabel("Deal: —")
        self.deal_info_label.setFont(QFont("Arial", 10))
        self.systems_strip_label = QLabel("")
        self.systems_strip_label.setFont(QFont("Arial", 10, QFont.Weight.Bold))
        row.addWidget(self.deal_info_label)
        row.addStretch(1)
        row.addWidget(self.systems_strip_label)
        main_layout.addWidget(self.status_strip)
        self._refresh_status_strip()

    def _deal_source_str(self):
        board = getattr(getattr(self, 'controller', None), 'board', None)
        if board is None:
            return None, None
        num = getattr(board, 'board_number', None)
        src = getattr(board, '_pavlicek_src', None)
        if src is None:
            try:
                hands = board.hands
                if hands and sum(len(hands[s].cards) for s in Seat) == 52:
                    src = format_deal_base72(deal_to_number(hands))
                    board._pavlicek_src = src
            except Exception:
                src = None
        return num, src

    def _refresh_status_strip(self):
        if not hasattr(self, 'deal_info_label'):
            return
        num, src = self._deal_source_str()
        net = (getattr(self, 'network_controller', None) is not None
               and getattr(self.network_controller, 'is_active', False))
        origin = "network" if net else "local"
        parts = []
        if num is not None:
            parts.append(f"Deal #{num}")
        parts.append(f"src {origin}:{src}" if src else f"src {origin}")
        self.deal_info_label.setText("   ·   ".join(parts))
        try:
            ns = self._active_bidding_system('NS')
            ew = self._active_bidding_system('EW')
            self.systems_strip_label.setText(
                f"NS: {ns.name}      EW: {ew.name}")
        except Exception:
            self.systems_strip_label.setText("")

    def _push_seat_types_to_table(self):
        try:
            mapping = {s: self.controller.players[s].player_type for s in Seat}
            self.table_view.set_seat_types(mapping)
        except Exception:
            pass

    def _setup_menus(self):
        menubar = self.menuBar()
        menubar.setStyleSheet("""
            QMenuBar {
                background-color: #d0d0d0;
                color: #000000;
                border-bottom: 1px solid #808080;
                padding: 2px;
                font-size: 14px;
            }
            QMenuBar::item {
                background-color: transparent;
                padding: 4px 8px;
                color: #000000;
            }
            QMenuBar::item:selected {
                background-color: #4080c0;
                color: #ffffff;
            }
            QMenuBar::item:pressed {
                background-color: #3060a0;
                color: #ffffff;
            }
        """)

        self._menu_style = """
            QMenu {
                background-color: #f0f0f0;
                color: #000000;
                border: 1px solid #606060;
                padding: 4px;
            }
            QMenu::item {
                background-color: #f0f0f0;
                padding: 6px 30px 6px 20px;
                color: #000000;
            }
            QMenu::item:selected {
                background-color: #3070b0;
                color: #ffffff;
            }
            QMenu::item:disabled {
                color: #808080;
            }
            QMenu::separator {
                height: 1px;
                background-color: #a0a0a0;
                margin: 4px 10px;
            }
        """

        file_menu = menubar.addMenu("&File")
        file_menu.setStyleSheet(self._menu_style)

        new_action = QAction("&New Deal", self)
        new_action.setShortcut(QKeySequence.StandardKey.New)
        new_action.triggered.connect(self._on_menu_new_deal)
        file_menu.addAction(new_action)

        open_action = QAction("&Open Deal File...", self)
        open_action.setShortcut(QKeySequence.StandardKey.Open)
        open_action.triggered.connect(self._on_open_file)
        file_menu.addAction(open_action)

        save_action = QAction("&Save Deals...", self)
        save_action.setShortcut(QKeySequence.StandardKey.Save)
        save_action.triggered.connect(self._on_save_file)
        file_menu.addAction(save_action)

        file_menu.addSeparator()

        export_action = QAction("&Export HTML...", self)
        export_action.triggered.connect(self._on_export_html)
        file_menu.addAction(export_action)

        print_action = QAction("&Print Current Hand...", self)
        print_action.setShortcut(QKeySequence("Ctrl+P"))
        print_action.triggered.connect(self._on_print_current_hand)
        file_menu.addAction(print_action)

        file_menu.addSeparator()

        restore_action = QAction("&Restore Score Table...", self)
        restore_action.setToolTip(
            "Load a saved rubber scorecard (or other score table) "
            "to continue a match where you left off."
        )
        restore_action.triggered.connect(self._on_restore_score_table)
        file_menu.addAction(restore_action)

        file_menu.addSeparator()

        save_exit_action = QAction("Save &Match + Exit", self)
        save_exit_action.setToolTip(
            "Save the current scoring table so the next start resumes it, "
            "then close.")
        save_exit_action.triggered.connect(self._on_save_match_and_exit)
        file_menu.addAction(save_exit_action)

        exit_action = QAction("E&xit", self)
        exit_action.setShortcut(QKeySequence.StandardKey.Quit)
        exit_action.triggered.connect(self.close)
        file_menu.addAction(exit_action)

        config_menu = menubar.addMenu("&Configuration")
        config_menu.setStyleSheet(self._menu_style)

        players_action = QAction("&Players...", self)
        players_action.triggered.connect(self._on_configure_players)
        config_menu.addAction(players_action)

        systems_action = QAction("Bidding &Systems...", self)
        systems_action.triggered.connect(self._on_configure_systems)
        config_menu.addAction(systems_action)

        config_menu.addSeparator()

        lead_ns_action = QAction("&Lead/Signals N/S...", self)
        lead_ns_action.triggered.connect(lambda: self._on_lead_signal("NS"))
        config_menu.addAction(lead_ns_action)

        lead_ew_action = QAction("Lead/Signals &E/W...", self)
        lead_ew_action.triggered.connect(lambda: self._on_lead_signal("EW"))
        config_menu.addAction(lead_ew_action)

        config_menu.addSeparator()

        strength_action = QAction("Playing &Strength...", self)
        strength_action.triggered.connect(self._on_strength)
        config_menu.addAction(strength_action)

        config_menu.addSeparator()

        check_action = QAction("&Check Configuration!", self)
        check_action.triggered.connect(self._on_config_check)
        config_menu.addAction(check_action)

        config_menu.addSeparator()

        save_cfg_action = QAction("Sa&ve Configuration...", self)
        save_cfg_action.triggered.connect(self._on_save_configuration)
        config_menu.addAction(save_cfg_action)

        retrieve_cfg_action = QAction("&Retrieve Configuration...", self)
        retrieve_cfg_action.triggered.connect(self._on_retrieve_configuration)
        config_menu.addAction(retrieve_cfg_action)

        config_menu.addSeparator()

        prefs_action = QAction("&Preferences...", self)
        prefs_action.triggered.connect(self._on_preferences)
        config_menu.addAction(prefs_action)

        deal_menu = menubar.addMenu("&Deal")
        deal_menu.setStyleSheet(self._menu_style)

        match_control_action = QAction("&Match Control...", self)
        match_control_action.triggered.connect(self._on_match_control)
        deal_menu.addAction(match_control_action)

        repeat_action = QAction("&Repeat Deal", self)
        repeat_action.setShortcut(Qt.Key.Key_F5)
        repeat_action.triggered.connect(self._on_repeat_deal)
        deal_menu.addAction(repeat_action)

        variations_action = QAction("&Variations…", self)
        variations_action.triggered.connect(self._on_deal_variations)
        deal_menu.addAction(variations_action)

        next_deal_action = QAction("&Next Deal", self)
        next_deal_action.triggered.connect(self._on_next_deal)
        deal_menu.addAction(next_deal_action)

        prev_deal_action = QAction("&Previous Deal", self)
        prev_deal_action.setShortcut(Qt.Key.Key_F4)
        prev_deal_action.triggered.connect(self._on_previous_deal)
        deal_menu.addAction(prev_deal_action)

        multiplay_action = QAction("Computer &Multiplay...", self)
        multiplay_action.triggered.connect(self._on_multiplay)
        deal_menu.addAction(multiplay_action)

        deal_menu.addSeparator()

        filter_action = QAction("Deal &Filter...", self)
        filter_action.triggered.connect(self._on_deal_filter)
        deal_menu.addAction(filter_action)

        lesson_action = QAction("&Lesson Deck...", self)
        lesson_action.setToolTip("Practise one situation: a run of deals built around it "
                                 "(for example partner's weak two and South's 11-14).")
        lesson_action.triggered.connect(self._on_lesson_deck)
        deal_menu.addAction(lesson_action)

        deal_menu.addSeparator()

        load_pavlicek_action = QAction("Load &Pavlicek Deal...", self)
        load_pavlicek_action.triggered.connect(self._on_load_pavlicek)
        deal_menu.addAction(load_pavlicek_action)

        convert_action = QAction("&Convert hand code / PBN...", self)
        convert_action.triggered.connect(self._on_convert_deal)
        deal_menu.addAction(convert_action)

        deal_menu.addSeparator()

        dealer_vul_action = QAction("&Dealer and Vulnerability...", self)
        dealer_vul_action.triggered.connect(self._on_set_dealer_vul)
        deal_menu.addAction(dealer_vul_action)

        board_num_action = QAction("Set &Board Number...", self)
        board_num_action.triggered.connect(self._on_set_board_number)
        deal_menu.addAction(board_num_action)

        own_deals_menu = menubar.addMenu("&Own Deals")
        own_deals_menu.setStyleSheet(self._menu_style)

        enter_deal_action = QAction("&Enter Deal...", self)
        enter_deal_action.triggered.connect(self._on_enter_deal)
        own_deals_menu.addAction(enter_deal_action)

        save_deals_action = QAction("&Save Entered Deals...", self)
        save_deals_action.triggered.connect(self._on_save_entered_deals)
        own_deals_menu.addAction(save_deals_action)

        own_deals_menu.addSeparator()

        use_own_action = QAction("&Use Own Deals File...", self)
        use_own_action.triggered.connect(self._on_use_own_deals)
        own_deals_menu.addAction(use_own_action)

        view_menu = menubar.addMenu("&View")
        view_menu.setStyleSheet(self._menu_style)

        show_all_action = QAction("&Open All Hands", self)
        show_all_action.setShortcut(Qt.Key.Key_F2)
        show_all_action.triggered.connect(self._on_show_all_hands)
        view_menu.addAction(show_all_action)

        self.bid_info_action = QAction("&Bidding Information", self)
        self.bid_info_action.setShortcut(Qt.Key.Key_F3)
        self.bid_info_action.setCheckable(True)
        self.bid_info_action.setChecked(True)
        self.bid_info_action.triggered.connect(self._on_toggle_bid_info)
        view_menu.addAction(self.bid_info_action)

        self.teaching_panel_action = QAction(
            "Show &auction inferences (teaching)", self)
        self.teaching_panel_action.setCheckable(True)
        self.teaching_panel_action.setChecked(False)
        self.teaching_panel_action.triggered.connect(
            self._on_toggle_teaching_panel)
        view_menu.addAction(self.teaching_panel_action)

        self.auto_claim_action = QAction(
            "Auto-&claim when DDS proves the rest", self)
        self.auto_claim_action.setCheckable(True)
        self.auto_claim_action.setChecked(False)
        view_menu.addAction(self.auto_claim_action)

        self.auction_interp_action = QAction(
            "&Interpret current auction…", self)
        self.auction_interp_action.setShortcut("Ctrl+I")
        self.auction_interp_action.triggered.connect(
            self._on_show_auction_interpretation)
        view_menu.addAction(self.auction_interp_action)

        self.flowchart_action = QAction(
            "Show bidding &flowchart…", self)
        self.flowchart_action.setShortcut("Ctrl+Shift+I")
        self.flowchart_action.triggered.connect(
            self._on_show_bidding_flowchart)
        view_menu.addAction(self.flowchart_action)

        self.signal_meaning_action = QAction(
            "Explain last &signal…", self)
        self.signal_meaning_action.setShortcut("Ctrl+Shift+S")
        self.signal_meaning_action.triggered.connect(
            self._on_explain_last_signal)
        view_menu.addAction(self.signal_meaning_action)

        view_menu.addSeparator()

        scores_action = QAction("&Score Table...", self)
        scores_action.triggered.connect(self._on_show_scores)
        view_menu.addAction(scores_action)

        teams_score_action = QAction("&Teams Match Score...", self)
        teams_score_action.triggered.connect(self._on_view_teams_score)
        view_menu.addAction(teams_score_action)

        rubber_action = QAction("&Rubber Scorecard...", self)
        rubber_action.setToolTip(
            "View the running rubber bridge scorecard."
        )
        rubber_action.triggered.connect(self._on_view_rubber)
        view_menu.addAction(rubber_action)

        dd_action = QAction("&Double Dummy Analysis", self)
        dd_action.triggered.connect(self._on_dd_analysis)
        view_menu.addAction(dd_action)

        simulation_action = QAction("Bid &Simulation...", self)
        simulation_action.triggered.connect(self._on_simulation)
        view_menu.addAction(simulation_action)

        self.refprog_sim_action = QAction("Bid Simulation &Pop-up...", self)
        self.refprog_sim_action.setToolTip(
            "Open the slam simulation pop-up "
            "(auto-opens on the user's turn when slam is in scope)."
        )
        self.refprog_sim_action.triggered.connect(self._on_refprog_simulation)
        view_menu.addAction(self.refprog_sim_action)

        auction_tricks_action = QAction("&Auction and Played Tricks...", self)
        auction_tricks_action.triggered.connect(self._on_view_auction_tricks)
        view_menu.addAction(auction_tricks_action)

        view_menu.addSeparator()

        hand_log_action = QAction("&Hand Log (AI Analysis)", self)
        hand_log_action.setToolTip(
            "Reopen the AI-annotated BDL log for the current hand. "
            "Cached after the first run so reselecting doesn't trigger "
            "another model call."
        )
        hand_log_action.triggered.connect(self._on_show_hand_log)
        view_menu.addAction(hand_log_action)

        edit_remark_action = QAction("&Edit Remark...", self)
        edit_remark_action.triggered.connect(self._on_edit_remark)
        view_menu.addAction(edit_remark_action)

        view_remark_action = QAction("View &Remark", self)
        view_remark_action.triggered.connect(self._on_view_remark)
        view_menu.addAction(view_remark_action)

        view_menu.addSeparator()

        show_log_action = QAction("Show &Current Log File", self)
        show_log_action.triggered.connect(self._on_show_current_log)
        view_menu.addAction(show_log_action)

        show_prev_logs_action = QAction("Show &Previous Log Files...", self)
        show_prev_logs_action.triggered.connect(self._on_show_previous_logs)
        view_menu.addAction(show_prev_logs_action)

        view_menu.addSeparator()

        imp_table_action = QAction("&IMP Conversion Table...", self)
        imp_table_action.triggered.connect(self._on_show_imp_table)
        view_menu.addAction(imp_table_action)

        prob_action = QAction("&Probabilities Table...", self)
        prob_action.triggered.connect(self._on_show_probabilities)
        view_menu.addAction(prob_action)

        scoring_ref_action = QAction("Scoring &Reference...", self)
        scoring_ref_action.triggered.connect(self._on_show_scoring_reference)
        view_menu.addAction(scoring_ref_action)

        extras_menu = menubar.addMenu("&Extras")
        extras_menu.setStyleSheet(self._menu_style)

        defence_trainer_action = QAction("&Defence Trainer...", self)
        defence_trainer_action.setToolTip("Real defensive positions where a card gave tricks away: "
                                          "pick your card, then see the double-dummy answer.")
        defence_trainer_action.triggered.connect(self._on_defence_trainer)
        extras_menu.addAction(defence_trainer_action)

        compete_quiz_action = QAction("&Compete or Pass Quiz...", self)
        compete_quiz_action.setToolTip("Real auctions where a side bid on over the opponents and was "
                                       "doubled: bid or pass? Answered double dummy.")
        compete_quiz_action.triggered.connect(self._on_compete_quiz)
        extras_menu.addAction(compete_quiz_action)

        self.minibridge_action = QAction(
            "&One Player and MiniBridge Mode...", self)
        self.minibridge_action.setCheckable(True)
        self.minibridge_action.triggered.connect(self._on_minibridge)
        extras_menu.addAction(self.minibridge_action)

        self.check_actions_action = QAction("&Check User Actions", self)
        self.check_actions_action.setCheckable(True)
        try:
            self.check_actions_action.setChecked(bool(
                self.config_manager.config.preferences.blunder_check_enabled))
        except Exception:
            pass
        self.check_actions_action.toggled.connect(self._on_check_user_actions)
        extras_menu.addAction(self.check_actions_action)

        extras_menu.addSeparator()

        rubber_action = QAction("&Rubber Scoring...", self)
        rubber_action.triggered.connect(self._on_rubber_scoring)
        extras_menu.addAction(rubber_action)

        extras_menu.addSeparator()

        self.send_to_harness_action = QAction(
            "Send Current Deal to GUI &Harness", self)
        self.send_to_harness_action.setToolTip(
            "Launch the GUI harness preloaded with the current deal's "
            "hands, dealer, and vulnerability so it can be played in "
            "an external bridge program for closed-room comparison.")
        self.send_to_harness_action.triggered.connect(
            self._on_send_current_to_harness)
        extras_menu.addAction(self.send_to_harness_action)

        self.ingest_refprog_action = QAction("&Ingest External Closed Room...", self)
        self.ingest_refprog_action.triggered.connect(self._on_ingest_refprog_closed_room)
        extras_menu.addAction(self.ingest_refprog_action)
        self._refresh_refprog_ingest_action_state()

        self.ingest_lin_action = QAction("Load &Closed-Room Database (LIN)...", self)
        self.ingest_lin_action.setToolTip(
            "Load a vugraph LIN file. Played-out deals are ingested as "
            "closed-room results; IMPs vs the human's open room are then "
            "shown in the score table.")
        self.ingest_lin_action.triggered.connect(self._on_load_lin_database)
        extras_menu.addAction(self.ingest_lin_action)

        extras_menu.addSeparator()
        self.kill_wine_action = QAction("&Kill all wine processes", self)
        self.kill_wine_action.setToolTip(
            "Force-quit the external program and ALL wine processes (wineserver -k + pkill).\n"
            "Use when biq E/W can't attach to the external program's network because a "
            "previous session left a stale socket open.")
        self.kill_wine_action.triggered.connect(self._on_kill_all_wine)
        extras_menu.addAction(self.kill_wine_action)

        network_menu = menubar.addMenu("&Network")
        network_menu.setStyleSheet(self._menu_style)

        lobby_action = QAction("&Who is playing (pads, monitors)...", self)
        lobby_action.triggered.connect(lambda: self.open_lobby("local"))
        network_menu.addAction(lobby_action)

        start_server_action = QAction("&Host a Table (LAN or Tailscale)...", self)
        start_server_action.triggered.connect(self._on_start_server)
        network_menu.addAction(start_server_action)

        connect_server_action = QAction("&Join a Table...", self)
        connect_server_action.triggered.connect(self._on_connect_server)
        network_menu.addAction(connect_server_action)

        network_menu.addSeparator()

        self.disconnect_action = QAction("&Disconnect", self)
        self.disconnect_action.triggered.connect(self._on_network_disconnect)
        self.disconnect_action.setEnabled(False)
        network_menu.addAction(self.disconnect_action)

        help_menu = menubar.addMenu("&Help")
        help_menu.setStyleSheet(self._menu_style)

        about_action = QAction("&About...", self)
        about_action.triggered.connect(self._on_about)
        help_menu.addAction(about_action)

        help_action = QAction("&Help Contents", self)
        help_action.setShortcut(QKeySequence.StandardKey.HelpContents)
        help_action.triggered.connect(self._on_help)
        help_menu.addAction(help_action)

        rosetta_action = QAction(
            "&Bridge for Programmers (Rosetta Stone)…", self)
        rosetta_action.triggered.connect(
            self._on_programming_rosetta)
        help_menu.addAction(rosetta_action)

    def _setup_bottom_toolbar(self):
        layout = QHBoxLayout(self.toolbar_container)
        layout.setContentsMargins(10, 5, 10, 5)
        layout.setSpacing(10)

        toolbar_button_style = """
            QPushButton {
                background-color: #2b3a4d;
                color: #eef3f7;
                border: 1px solid #2f4256;
                border-radius: 3px;
                padding: 5px 15px;
                font-size: 12px;
                min-width: 90px;
            }
            QPushButton:hover {
                background-color: #34465c;
                border: 1px solid #d9b25b;
            }
            QPushButton:pressed {
                background-color: #22303f;
            }
        """

        primary_button_style = """
            QPushButton {
                background-color: #2a7d4f;
                color: #06121f;
                border: 1px solid #3fb950;
                border-radius: 3px;
                padding: 5px 15px;
                font-size: 12px;
                font-weight: 600;
                min-width: 90px;
            }
            QPushButton:hover { background-color: #34995f; border: 1px solid #d9b25b; }
            QPushButton:pressed { background-color: #226340; }
        """

        self.opening_buttons = []

        self.first_deal_btn = QPushButton("First deal")
        self.first_deal_btn.setStyleSheet(primary_button_style)
        self.first_deal_btn.clicked.connect(self._on_first_deal)
        layout.addWidget(self.first_deal_btn)
        self.opening_buttons.append(self.first_deal_btn)

        self.pair_tourn_btn = QPushButton("Pair tourn.")
        self.pair_tourn_btn.setStyleSheet(toolbar_button_style)
        self.pair_tourn_btn.clicked.connect(self._on_pair_tournament)
        layout.addWidget(self.pair_tourn_btn)
        self.opening_buttons.append(self.pair_tourn_btn)

        self.team_tourn_btn = QPushButton("Team tourn.")
        self.team_tourn_btn.setStyleSheet(toolbar_button_style)
        self.team_tourn_btn.clicked.connect(self._on_team_tournament)
        layout.addWidget(self.team_tourn_btn)
        self.opening_buttons.append(self.team_tourn_btn)

        self.match_control_btn = QPushButton("Match control")
        self.match_control_btn.setStyleSheet(toolbar_button_style)
        self.match_control_btn.clicked.connect(self._on_match_control)
        layout.addWidget(self.match_control_btn)
        self.opening_buttons.append(self.match_control_btn)

        self.opening_help_btn = QPushButton("Help")
        self.opening_help_btn.setStyleSheet(toolbar_button_style)
        self.opening_help_btn.clicked.connect(self._on_help)
        layout.addWidget(self.opening_help_btn)
        self.opening_buttons.append(self.opening_help_btn)

        self.closed_room_toolbar_btn = QPushButton("Closed Room")
        self.closed_room_toolbar_btn.setStyleSheet(toolbar_button_style)
        self.closed_room_toolbar_btn.clicked.connect(self._on_closed_room_start)
        layout.addWidget(self.closed_room_toolbar_btn)
        self.opening_buttons.append(self.closed_room_toolbar_btn)

        self.ingame_buttons = []

        self.next_deal_btn = ToolbarButton("Next deal")
        self.next_deal_btn.setStyleSheet(primary_button_style)
        self.next_deal_btn.clicked.connect(self._on_next_deal)
        layout.addWidget(self.next_deal_btn)
        self.ingame_buttons.append(self.next_deal_btn)

        self.next_card_btn = ToolbarButton("Next card")
        self.next_card_btn.clicked.connect(self._on_next_card)
        self.next_card_btn.setEnabled(False)
        layout.addWidget(self.next_card_btn)
        self.ingame_buttons.append(self.next_card_btn)

        from PyQt6.QtGui import QShortcut
        from PyQt6.QtCore import Qt as _Qt
        self._next_card_shortcut = QShortcut(QKeySequence(_Qt.Key.Key_Space), self)
        self._next_card_shortcut.setContext(_Qt.ShortcutContext.WindowShortcut)
        self._next_card_shortcut.activated.connect(self._on_next_card_shortcut)

        self.hint_btn = ToolbarButton("Hint")
        self.hint_btn.clicked.connect(self._on_hint)
        self.hint_btn.setEnabled(False)
        layout.addWidget(self.hint_btn)
        self.ingame_buttons.append(self.hint_btn)

        self.undo_btn = ToolbarButton("Undo")
        self.undo_btn.clicked.connect(self._on_undo)
        self.undo_btn.setEnabled(False)
        layout.addWidget(self.undo_btn)
        self.ingame_buttons.append(self.undo_btn)

        self.claim_btn = ToolbarButton("Claim")
        self.claim_btn.clicked.connect(self._on_claim)
        self.claim_btn.setEnabled(False)
        layout.addWidget(self.claim_btn)
        self.ingame_buttons.append(self.claim_btn)

        self.evaluate_btn = ToolbarButton("Evaluate")
        self.evaluate_btn.clicked.connect(self._on_evaluate)
        layout.addWidget(self.evaluate_btn)
        self.ingame_buttons.append(self.evaluate_btn)

        self.autoplay_btn = ToolbarButton("Autoplay")
        self.autoplay_btn.setCheckable(True)
        self.autoplay_btn.toggled.connect(self._on_auto_play_toggle)
        layout.addWidget(self.autoplay_btn)
        self.ingame_buttons.append(self.autoplay_btn)

        self.review_btn = ToolbarButton("Review")
        self.review_btn.clicked.connect(self._on_review)
        self.review_btn.setEnabled(False)
        layout.addWidget(self.review_btn)
        self.ingame_buttons.append(self.review_btn)

        self.closed_room_btn = ToolbarButton("Closed room")
        self.closed_room_btn.setToolTip(
            "Closed room: four biq bots play this same deal in parallel.\n"
            "Start it for the current deal, or — once it's running — view\n"
            "the open-vs-closed (IMP) comparison.")
        self.closed_room_btn.clicked.connect(self._on_closed_room_button)
        layout.addWidget(self.closed_room_btn)
        self.ingame_buttons.append(self.closed_room_btn)

        self.teaching_btn = ToolbarButton("Analysis view")
        self.teaching_btn.setCheckable(True)
        self.teaching_btn.setToolTip(
            "Toggle the analysis view: per-hand Known/Other suit grid, "
            "count, signals, entries, plan and coaching.")
        self.teaching_btn.toggled.connect(self._on_toggle_teaching_view)
        layout.addWidget(self.teaching_btn)
        self.ingame_buttons.append(self.teaching_btn)

        self.help_btn = ToolbarButton("Help")
        self.help_btn.clicked.connect(self._on_about)
        layout.addWidget(self.help_btn)
        self.ingame_buttons.append(self.help_btn)

        layout.addStretch()

        self._set_toolbar_mode('opening')

    def _set_toolbar_mode(self, mode: str):
        if mode == 'opening':
            for btn in self.opening_buttons:
                btn.setVisible(True)
            for btn in self.ingame_buttons:
                btn.setVisible(False)
        else:
            for btn in self.opening_buttons:
                btn.setVisible(False)
            for btn in self.ingame_buttons:
                btn.setVisible(True)

    def _on_first_deal(self):
        self.teams_match = None
        self.match_controller = None
        self._set_toolbar_mode('ingame')
        self._on_new_deal()

    def _on_closed_room_button(self):
        if self.teams_match is not None and self.match_controller is not None:
            if self.controller.current_phase == 'finished':
                self._on_next_deal()
            else:
                self._on_view_teams_score()
        else:
            self._on_closed_room_start()

    def _on_closed_room_start(self):
        if not self._refprog_available():
            self._set_toolbar_mode('ingame')
            self._on_closed_room()
            return
        box = QMessageBox(self)
        from .dialogs.dialog_style import MESSAGEBOX_STYLESHEET
        box.setStyleSheet(MESSAGEBOX_STYLESHEET)
        box.setWindowTitle("Closed Room")
        box.setText("How should the closed room be played?")
        box.setInformativeText(
            "Internal all-biq — biq plays all four seats double-dummy, "
            "instantly, without leaving bridgeIQ.\n\n"
            "External program (harness) — launch the test harness to play it "
            "out live: biq sits E/W, the external program sits N/S.")
        internal_btn = box.addButton(
            "Internal all-biq", QMessageBox.ButtonRole.AcceptRole)
        real_btn = box.addButton(
            "External program (harness)…", QMessageBox.ButtonRole.ActionRole)
        box.addButton(QMessageBox.StandardButton.Cancel)
        box.setDefaultButton(internal_btn)
        for b in box.buttons():
            b.setMinimumWidth(b.sizeHint().width() + 16)
        box.exec()
        clicked = box.clickedButton()
        if clicked is internal_btn:
            self._set_toolbar_mode('ingame')
            self._on_closed_room()
        elif clicked is real_btn:
            self._launch_real_closed_room()

    def _launch_real_closed_room(self):
        board = self.controller.board
        if board is None:
            self._on_new_deal()
            board = self.controller.board
            if board is None:
                return
        self._launch_refprog_harness(board, closed_room=True)
        self.status_label.setText(
            "Launched test harness — Closed Room (biq E/W, external program N/S). "
            "Follow the numbered steps in the harness window."
        )

    def _on_menu_new_deal(self):
        if self.match_controller:
            self.match_controller.stop_closed_room()
        self.teams_match = None
        self.match_controller = None
        self._return_to_opening_screen()
        self.status_label.setText("Choose an option to start a new deal")

    def _on_next_deal(self):
        if self.sgw_vote_instead():
            return
        self._dismiss_end_of_hand_dialogs()
        try:
            self.table_view.clear_end_of_hand_view()
        except Exception:
            pass

        still_in_bidding = (self.controller.current_phase == 'bidding' or
                           (self.controller.board and not self.controller.board.contract))

        queue = getattr(self, '_deal_queue', None)
        if queue and getattr(self, '_deal_queue_pos', 0) < len(queue):
            self._on_new_deal()
            return

        if self.teams_match is not None and self.match_controller is not None:
            if still_in_bidding:
                self.match_controller.stop_closed_room()
                self.teams_match = None
                self.match_controller = None
                self._return_to_opening_screen()
                self.status_label.setText("Hand discarded. Choose an option to start a new deal")
                return

            next_board = self.teams_match.current_board + 1
            if next_board <= self.teams_match.num_boards:
                self.teams_match.current_board = next_board
                self._start_teams_board(next_board)
            else:
                self._on_view_teams_score()
                self.status_label.setText("Teams match complete!")
                self.teams_match = None
                self.match_controller = None
                self._return_to_opening_screen()
            return

        self._on_new_deal()
        self.status_label.setText("Choose an option to start a new deal")

    def _return_to_opening_screen(self):
        self.bidding_box.setVisible(False)
        self.right_panel.setVisible(False)
        self.bid_info_dock.hide()

        for seat in Seat:
            self.table_view.set_hand_visible(seat, False)
        self.table_view.clear_trick()

        self.controller.board = None
        self.controller.current_phase = None

        self._set_toolbar_mode('opening')

    def _setup_bid_info_window(self):
        self.bid_info_dock = QWidget()
        self.bid_info_dock.setObjectName("bidInfoPanel")
        self.bid_info_dock.setStyleSheet(
            "#bidInfoPanel { background-color: #f4f6f8;"
            " border: 1px solid #d9b25b; border-radius: 6px; }")

        bid_info_widget = self.bid_info_dock
        bid_info_layout = QVBoxLayout(bid_info_widget)
        bid_info_layout.setContentsMargins(5, 0, 5, 5)
        bid_info_layout.setSpacing(2)
        from .drag_panel import GripBar, PanelDragger
        bi_grip = GripBar("Bidding information")
        bid_info_layout.addWidget(bi_grip)

        self.bid_info_system_label = QLabel()
        self.bid_info_system_label.setFont(QFont("Arial", 12, QFont.Weight.Bold))
        self.bid_info_system_label.setStyleSheet(
            "background-color: #d8e8f8; border: 1px solid #889; padding: 3px;"
        )
        self.bid_info_system_label.setWordWrap(True)
        bid_info_layout.addWidget(self.bid_info_system_label)
        self._refresh_bid_info_system_label()
        PanelDragger(self.bid_info_dock, "bid_info", [bi_grip, self.bid_info_system_label],
                     on_reset=self._place_bidding_overlays)

        header_frame = QFrame()
        header_frame.setStyleSheet("background-color: #e0e0e0; border: 1px solid #999;")
        header_layout = QHBoxLayout(header_frame)
        header_layout.setContentsMargins(5, 3, 5, 3)
        header_layout.setSpacing(0)

        for col_name, width in [("Bid", 100), ("Points", 100), ("Help", 220)]:
            lbl = QLabel(col_name)
            lbl.setFont(QFont("Arial", 16, QFont.Weight.Bold))
            lbl.setFixedWidth(width)
            lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
            header_layout.addWidget(lbl)

        bid_info_layout.addWidget(header_frame)

        from PyQt6.QtWidgets import QScrollArea
        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        scroll.setMinimumHeight(90)
        scroll.setStyleSheet("QScrollArea { border: 1px solid #ccc; }")

        self.bid_history_widget = QWidget()
        self.bid_history_layout = QVBoxLayout(self.bid_history_widget)
        self.bid_history_layout.setContentsMargins(0, 0, 0, 0)
        self.bid_history_layout.setSpacing(1)
        self.bid_history_layout.addStretch()

        scroll.setWidget(self.bid_history_widget)
        bid_info_layout.addWidget(scroll, stretch=2)

        self.avail_label = QLabel("Available bids:")
        self.avail_label.setFont(QFont("Arial", 14, QFont.Weight.Bold))
        self.avail_label.setStyleSheet("margin-top: 5px;")
        bid_info_layout.addWidget(self.avail_label)

        avail_scroll = QScrollArea()
        avail_scroll.setWidgetResizable(True)
        avail_scroll.setMinimumHeight(120)
        avail_scroll.setStyleSheet(
            "QScrollArea { border: 1px solid #ccc; background-color: #fff; }")

        self.available_bids_widget = QWidget()
        self.available_bids_widget.setStyleSheet("background-color: #fff;")
        self.available_bids_layout = QVBoxLayout(self.available_bids_widget)
        self.available_bids_layout.setContentsMargins(5, 3, 5, 3)
        self.available_bids_layout.setSpacing(0)

        avail_scroll.setWidget(self.available_bids_widget)
        bid_info_layout.addWidget(avail_scroll, stretch=5)

    def _setup_statusbar(self):
        statusbar = self.statusBar()
        statusbar.setStyleSheet(f"""
            QStatusBar {{
                background-color: {COLORS['panel_teal']};
                color: {COLORS['text_white']};
                font-size: 14px;
            }}
        """)

        self.status_label = QLabel("Ready")
        self.status_label.setFont(QFont("Arial", 14))
        self.status_label.setStyleSheet(f"color: {COLORS['text_white']};")
        statusbar.addWidget(self.status_label, stretch=1)

        self.progress_bar = QProgressBar()
        self.progress_bar.setMaximumWidth(150)
        self.progress_bar.setVisible(False)
        statusbar.addPermanentWidget(self.progress_bar)

        self.engine_status = QLabel("Starting…")
        self.engine_status.setFont(QFont("Arial", 14))
        self.engine_status.setStyleSheet(f"color: {COLORS['text_white']};")
        statusbar.addPermanentWidget(self.engine_status)

        self.signal_flag = QLabel("")
        self.signal_flag.setFont(QFont("Arial", 14, QFont.Weight.Bold))
        self.signal_flag.setStyleSheet("color: #ffcc00;")
        statusbar.addPermanentWidget(self.signal_flag)

    def _on_signal_note(self, msg: str):
        try:
            from backend import signal_trust
            self.status_label.setText(msg)
            self.signal_flag.setText(signal_trust.status_flag() or "")
            mis = signal_trust.last_mis_signals()
        except Exception:
            return
        prefs = self.config_manager.config.preferences
        if mis and not getattr(prefs, 'signal_help_shown', False):
            prefs.signal_help_shown = True
            try:
                self.config_manager.save_preferences()
            except Exception:
                pass
            QTimer.singleShot(700, lambda m=mis: self._show_signal_help(m))

    def _show_signal_help(self, mis):
        from backend import signals
        ranks = "AKQJT98765432"
        syms = {0: "♠", 1: "♥", 2: "♦", 3: "♣"}

        def card(c52):
            r = ranks[c52 % 13]
            return syms[c52 // 13] + ("10" if r == "T" else r)

        this_hand = "".join(
            f"<li>Trick {m['trick'] + 1}: you played <b>{card(m['played52'])}</b>; "
            f"biq's conventions call for <b>{card(m['expected52'])}</b>.</li>"
            for m in mis[:3])
        if signals.is_udca():
            att = "a <b>low</b> spot encourages, a <b>high</b> spot discourages"
            cnt = "<b>low-high</b> shows an even number, high-low an odd number"
        else:
            att = "a <b>high</b> spot encourages, a <b>low</b> spot discourages"
            cnt = "<b>high-low</b> shows an even number, low-high an odd number"
        text = (
            "<p>biq reads its partner's defensive signals to defend better, so it "
            "helps to know what it expects. On this hand:</p>"
            f"<ul>{this_hand}</ul>"
            "<p><b>biq's signalling conventions</b> (first round of a suit only):</p>"
            "<ul>"
            f"<li><b>Attitude</b>, when partner leads a suit: {att}. biq encourages "
            "only with the honour that matters: after the ace, the king; after "
            "the king, the ace or queen (or the jack from J-x / J-x-x); after a "
            "spot lead, the A, K or Q.</li>"
            f"<li><b>Count</b>, when declarer leads a suit: {cnt}. Given only while "
            "the suit's ace or king is out of sight (not in dummy, not yet played). "
            "A high count card keeps the 9 back, except in fourth seat.</li>"
            "<li><b>Discards</b>: Lavinthal suit preference (a high discard asks "
            "for the higher of the other two suits).</li>"
            "<li>No trump echo, no Smith echo. Honours, the ten, and cards that "
            "could win the trick are never signals. With nothing to show, play "
            "your lowest spot.</li>"
            "</ul>"
            "<p>If several of your signals in a row don't fit, biq stops reading "
            "them (the ⛔ note at the bottom right) until your carding fits again. "
            "Standard or upside-down carding is set in "
            "Configuration ▸ Preferences ▸ Carding.</p>"
            "<p style='color:#555'>This explanation is shown once.</p>")
        from PyQt6.QtWidgets import QDialog, QVBoxLayout, QLabel, QDialogButtonBox
        dlg = QDialog(self)
        dlg.setWindowTitle("biq's signalling conventions")
        dlg.setStyleSheet("QDialog { background-color: #f4f6f8; }"
                          " QLabel { color: #1a1f29; }")
        lay = QVBoxLayout(dlg)
        lbl = QLabel(text)
        lbl.setTextFormat(Qt.TextFormat.RichText)
        lbl.setWordWrap(True)
        lbl.setFont(QFont("Arial", 12))
        lbl.setFixedWidth(640)
        lay.addWidget(lbl)
        buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok)
        buttons.accepted.connect(dlg.accept)
        lay.addWidget(buttons)
        dlg.setModal(False)
        dlg.show()
        dlg.raise_()
        self._signal_help_box = dlg

    def _connect_signals(self):
        self.table_view.card_played.connect(self._on_card_played)
        self.bidding_box.bid_selected.connect(self._on_bid_made)
        self.table_view.explain_bid_requested.connect(self._on_explain_bid)
        self.table_view.explain_card_requested.connect(self._on_explain_card)
        self._sync_explain_enabled()

    def _sync_explain_enabled(self):
        try:
            on = bool(self.config_manager.config.preferences
                      .explain_actions_enabled)
        except Exception:
            on = False
        self.table_view.set_explain_enabled(on)

    def _seat_is_biq(self, seat: Seat) -> bool:
        try:
            return (self.controller.players[seat].player_type
                    != PlayerType.HUMAN)
        except Exception:
            return False

    def _show_explanation(self, explanation):
        from .dialogs import ExplanationDialog
        dlg = ExplanationDialog(explanation, self)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dlg)

    def _on_explain_bid(self, seat: Seat, bid):
        try:
            from backend import explain
            from backend.bid_descriptions import system_for_prefs
            board = self.controller.board
            auction = list(getattr(board, "auction", []) or [])
            idx = next((i for i, b in enumerate(auction) if b is bid), None)
            if idx is None:
                idx = len(auction)
            before = auction[:idx]
            prefs = self.config_manager.config.preferences
            side = 'NS' if seat.is_ns() else 'EW'
            system = system_for_prefs(prefs, side)
            who = "native" if self._seat_is_biq(seat) else ""
            ex = explain.explain_bid(bid, before, seat, board.dealer,
                                     system, engine_who=who)
            self._show_explanation(ex)
        except Exception as e:
            self.status_label.setText(f"Could not explain bid: {e}")

    def _biq_reason_store(self):
        bn = getattr(getattr(self.controller, "board", None), "board_number", None)
        if (getattr(self, "_biq_reasons_board", object()) != bn
                or not hasattr(self, "_biq_card_reasons")):
            self._biq_card_reasons = {}
            self._biq_reasons_board = bn
        return self._biq_card_reasons

    def _record_biq_card_reason(self, card, response):
        if card is None:
            return
        reason = getattr(response, "reason", "") or ""
        if not reason:
            return
        try:
            self._biq_reason_store()[card.code52()] = (
                reason, getattr(response, "reason_tag", "") or "")
        except Exception:
            pass

    def _on_explain_card(self, seat: Seat, card):
        if not self._seat_is_biq(seat):
            self.status_label.setText(
                "Explanations describe biq's actions; this was your own play.")
            return
        try:
            from backend import explain
            board = self.controller.board
            tricks = list(getattr(board, "tricks", []) or [])
            cur = getattr(board, "current_trick", None)
            if cur is not None and getattr(cur, "cards", None):
                tricks = tricks + [cur]
            found_trick = found_pos = None
            for t_i, trick in enumerate(tricks):
                for c_i, c in enumerate(trick.cards):
                    if c.suit == card.suit and c.rank == card.rank:
                        found_trick, found_pos = (t_i, trick), c_i
                        break
                if found_trick is not None:
                    break
            if found_trick is None:
                return
            t_i, trick = found_trick
            before = list(trick.cards[:found_pos])
            is_opening_lead = (t_i == 0 and found_pos == 0)
            who = self._current_play_engine_label()
            stored = self._biq_reason_store().get(card.code52())
            engine_reason, engine_tag = stored if stored else ("", "")
            ex = explain.explain_card(
                card, seat, before, trick.leader,
                getattr(board, "contract", None), is_opening_lead,
                engine_who=who, engine_reason=engine_reason,
                engine_tag=engine_tag)
            self._show_explanation(ex)
        except Exception as e:
            self.status_label.setText(f"Could not explain card: {e}")

    def _current_play_engine_label(self) -> str:
        try:
            p = self.config_manager.config.preferences
            if getattr(p, "use_nopeek_play", False):
                return "no-peek"
            if getattr(p, "use_monte_carlo_play", False):
                return "MC"
            if getattr(p, "use_double_dummy_play", False):
                return "DDS"
        except Exception:
            pass
        return ""

    def _setup_network_signals(self):
        self.network_controller.connection_established.connect(self._on_network_connected)
        self.network_controller.connection_lost.connect(self._on_network_disconnected)
        self.network_controller.client_joined.connect(self._on_network_client_joined)
        self.network_controller.server_started.connect(self._on_network_server_started)
        self.network_controller.deal_received.connect(self._on_network_deal_received)
        self.network_controller.dummy_revealed.connect(self._on_network_dummy_revealed)
        self.network_controller.remote_bid_received.connect(self._on_network_remote_bid)
        self.network_controller.remote_card_received.connect(self._on_network_remote_card)
        self.network_controller.trick_clear_received.connect(self._on_network_trick_clear)
        self.network_controller.error_occurred.connect(self._on_network_error)
        self.network_controller.closed_room_ingested.connect(self._on_network_closed_room_ingested)
        self.network_controller.claim_received.connect(self._on_network_claim)
        self.network_controller.seat_map_changed.connect(self._on_network_seat_map)
        self.network_controller.game_starting.connect(self._on_network_game_starting)
        self.network_controller.seat_request_rejected.connect(
            self._on_network_seat_rejected)

    def _initialize_engine(self):
        self.status_label.setText("Initializing engine...")
        self.progress_bar.setVisible(True)
        self.progress_bar.setRange(0, 0)

        QApplication.processEvents()

        success = self.engine.initialize()

        self.progress_bar.setVisible(False)

        if success:
            self.engine_status.setText("Ready")
            self.engine_status.setStyleSheet("color: #3fb950;")
            self.status_label.setText("Ctrl+M: closed-room match.  Ctrl+N: a deal.  Ctrl+K: every command.  "
                                      "?: keys.")

            self.engine_worker = EngineWorker(self.engine)
            self.engine_worker.bid_ready.connect(self._on_engine_bid)
            self.engine_worker.card_ready.connect(self._on_engine_card)
            self.engine_worker.error.connect(self._on_engine_error)
        else:
            self.engine_status.setText("Not ready")
            self.engine_status.setStyleSheet("color: #f85149;")
            self.status_label.setText("Could not start — see the log file.")

    def _update_window_title(self):
        if self.controller.board:
            self.setWindowTitle(f"BridgeIQ - Board #{self.controller.board.board_number}")
        else:
            self.setWindowTitle("BridgeIQ")

    def _on_new_deal(self):
        if self.sgw_vote_instead():
            return
        if not self.engine.is_ready:
            QMessageBox.warning(self, "Engine Not Ready",
                              "The bridge engine is not yet initialized.")
            return

        try:
            from backend import signal_trust
            if not getattr(self, '_signal_trust_init', False):
                signal_trust.reset(on_message=self._on_signal_note)
                self._signal_trust_init = True
                self.signal_flag.setText("")
        except Exception:
            pass

        queue = getattr(self, '_deal_queue', None)
        if queue and getattr(self, '_deal_queue_pos', 0) < len(queue):
            self._play_next_queued_deal()
            return

        if self.teams_match is not None and self.match_controller is not None:
            next_board = self.teams_match.current_board + 1
            if next_board <= self.teams_match.num_boards:
                self.teams_match.current_board = next_board
                self._start_teams_board(next_board)
            else:
                self._on_view_teams_score()
                self.status_label.setText("Teams match complete!")
            return

        board = self.controller.new_deal()

        flt = getattr(self, '_active_deal_filter', None)
        if flt:
            attempts = 0
            while attempts < 5000 and not self._deal_passes_filter(board, flt):
                board = self.controller.new_deal()
                attempts += 1
            if not self._deal_passes_filter(board, flt):
                self.status_label.setText(
                    "Deal filter: no matching deal in 5000 tries — "
                    "using the last deal (loosen the filter?).")

        self._present_fresh_board(board)

    def _play_next_queued_deal(self):
        import copy
        queue = self._deal_queue
        pos = getattr(self, '_deal_queue_pos', 0)
        if pos >= len(queue):
            self.status_label.setText(
                "Tournament file complete — all deals played.")
            try:
                self._on_show_scores()
            except Exception:
                pass
            return
        board = copy.deepcopy(queue[pos])
        self._deal_queue_pos = pos + 1
        if not getattr(board, 'board_number', 0):
            board.board_number = pos + 1
        self.controller.board = board
        self.controller.current_phase = 'bidding'
        self.controller.current_seat = board.dealer
        self.controller.declarer = None
        self.controller.dummy = None
        self.controller.opening_leader = None
        self.controller.human_controls_declarer = False
        self._present_fresh_board(board)
        self.status_label.setText(
            f"Tournament deal {pos + 1}/{len(queue)}: "
            f"{board.dealer.to_char()} deals")

    def _present_fresh_board(self, board):
        try:
            self._set_toolbar_mode('ingame')
        except Exception:
            pass

        try:
            if self.autoplay_btn.isChecked():
                self.autoplay_btn.setChecked(False)
        except Exception:
            pass
        note = (getattr(board, '_commentary', '') or '').strip()
        try:
            if note:
                self.book_note.setPlainText(note)
                self.book_note.setVisible(True)
            else:
                self.book_note.clear()
                self.book_note.setVisible(False)
        except Exception:
            pass

        is_practice = bool(note)
        try:
            self.closed_room_btn.setEnabled(not is_practice)
            self.closed_room_btn.setToolTip(
                "Not available for practice-deck hands"
                if is_practice else "")
        except Exception:
            pass

        self.original_hands = {}
        for seat, hand in board.hands.items():
            self.original_hands[seat] = Hand(cards=list(hand.cards))

        self.card_history = []
        self.undo_btn.setEnabled(False)

        self._slam_popup_shown_for_board = None

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.right_panel.setVisible(True)
        self.next_deal_btn.setVisible(True)
        self.analysis_label.setText("")
        if hasattr(self, "inference_boxes"):
            self._update_inferences_panel(None)
        self._clear_bid_info()
        self._update_available_bids()
        self._update_window_title()

        if self.bid_info_action.isChecked():
            self._apply_bid_info_visibility()

        for seat in Seat:
            player = self.controller.players[seat]
            visible = player.player_type == PlayerType.HUMAN
            self.table_view.set_hand_visible(seat, visible)

        self.table_view.set_hand_visible(self._user_seat, True)

        self.next_card_btn.setEnabled(False)

        self.status_label.setText(f"Board {board.board_number}: {board.dealer.to_char()} deals")
        self._refresh_status_strip()

        try:
            self._maybe_run_one_player_entry(board)
        except Exception as ex:
            print(f"[one-player] runtime failed: {ex!r}", flush=True)

        try:
            self._maybe_run_minibridge_rounds(board)
        except Exception as ex:
            print(f"[minibridge] runtime failed: {ex!r}", flush=True)

        try:
            self._maybe_play_from_preset_contract(board)
        except Exception as ex:
            print(f"[preset-contract] runtime failed: {ex!r}", flush=True)

        if self.network_controller.is_active and self.network_controller.is_server:
            self.network_controller.broadcast_deal(board)

        self._advance_game()

    def _on_open_file(self):
        filename, _ = QFileDialog.getOpenFileName(
            self, "Open Deal File", "",
            "Bridge files (*.pbn *.bdl);;PBN Files (*.pbn);;BDL Files (*.bdl);;All Files (*)"
        )
        if filename:
            self._on_open_file_path(filename)

    def _on_save_file(self):
        if self.controller.board is None:
            QMessageBox.information(
                self, "Save", "There's no deal to save yet — "
                "deal a hand or enter one first.")
            return
        filename, _ = QFileDialog.getSaveFileName(
            self, "Save Deal", "",
            "PBN Files (*.pbn);;All Files (*)"
        )
        if not filename:
            return
        if not filename.lower().endswith('.pbn'):
            filename = filename + '.pbn'
        try:
            from backend.pbn_exporter import PBNExporter
            from pathlib import Path
            PBNExporter().export_deal(
                self.controller.board, Path(filename))
            self.status_label.setText(
                f"Saved: {os.path.basename(filename)}")
        except Exception as ex:
            QMessageBox.warning(
                self, "Save failed",
                f"Could not write PBN file:\n{ex!r}")

    def _on_export_html(self):
        if self.controller.board is None:
            QMessageBox.information(
                self, "Export HTML",
                "There's no deal to export yet.")
            return
        filename, _ = QFileDialog.getSaveFileName(
            self, "Export HTML", "",
            "HTML Files (*.html);;All Files (*)"
        )
        if not filename:
            return
        if not filename.lower().endswith(('.html', '.htm')):
            filename = filename + '.html'
        try:
            html = self._render_board_html(self.controller.board)
            with open(filename, 'w', encoding='utf-8') as f:
                f.write(html)
            self.status_label.setText(
                f"Exported: {os.path.basename(filename)}")
        except Exception as ex:
            QMessageBox.warning(
                self, "Export failed",
                f"Could not write HTML file:\n{ex!r}")

    def _render_board_html(self, board) -> str:
        from html import escape

        suit_glyph = {0: '♠', 1: '♥', 2: '♦', 3: '♣'}
        rank_glyph = {0: 'A', 1: 'K', 2: 'Q', 3: 'J', 4: 'T',
                      5: '9', 6: '8', 7: '7', 8: '6', 9: '5',
                      10: '4', 11: '3', 12: '2'}

        def hand_block(seat):
            hand = board.hands.get(seat)
            if hand is None:
                return '<em>(hidden)</em>'
            by_suit = {0: [], 1: [], 2: [], 3: []}
            for c in hand.cards:
                by_suit[c.suit.value].append(c.rank.value)
            rows = []
            for s_val in (0, 1, 2, 3):
                ranks = sorted(by_suit[s_val])
                rstr = ''.join(rank_glyph[r] for r in ranks) or '—'
                color = '#c00' if s_val in (1, 2) else '#000'
                rows.append(
                    f'<div><span style="color:{color}">'
                    f'{suit_glyph[s_val]}</span> {escape(rstr)}</div>')
            return '\n'.join(rows)

        from backend.models import Seat as _Seat
        n_block = hand_block(_Seat.NORTH)
        e_block = hand_block(_Seat.EAST)
        s_block = hand_block(_Seat.SOUTH)
        w_block = hand_block(_Seat.WEST)

        auction_rows_html = ''
        if board.auction:
            cells_per_row = ['', '', '', '']
            order = [_Seat.NORTH, _Seat.EAST,
                     _Seat.SOUTH, _Seat.WEST]
            dealer_idx = order.index(board.dealer)
            cells = ['—'] * dealer_idx + [
                b.symbol() for b in board.auction]
            rows = []
            for i in range(0, len(cells), 4):
                row_cells = cells[i:i + 4]
                while len(row_cells) < 4:
                    row_cells.append('')
                rows.append(
                    '<tr>' + ''.join(
                        f'<td>{escape(c)}</td>'
                        for c in row_cells) + '</tr>')
            auction_rows_html = (
                '<table class="auction">'
                '<thead><tr><th>N</th><th>E</th><th>S</th><th>W</th>'
                '</tr></thead><tbody>'
                + ''.join(rows) + '</tbody></table>')

        play_html = ''
        if board.tricks:
            play_rows = []
            for i, trick in enumerate(board.tricks, start=1):
                cards_in_order = []
                for j, c in enumerate(trick.cards):
                    seat = _Seat((trick.leader + j) % 4)
                    glyph = (
                        f'{suit_glyph[c.suit.value]}'
                        f'{rank_glyph[c.rank.value]}')
                    cards_in_order.append(
                        f'<span title="{seat.to_char()}">'
                        f'{escape(glyph)}</span>')
                play_rows.append(
                    f'<tr><td>{i}</td>'
                    f'<td>{trick.leader.to_char()}</td>'
                    f'<td>{" ".join(cards_in_order)}</td>'
                    f'<td>{trick.winner.to_char() if trick.winner else ""}</td>'
                    f'</tr>')
            play_html = (
                '<h2>Play</h2><table class="play">'
                '<thead><tr><th>#</th><th>Lead</th>'
                '<th>Cards (N E S W order from leader)</th>'
                '<th>Won</th></tr></thead><tbody>'
                + ''.join(play_rows) + '</tbody></table>')

        contract_line = '—'
        if board.contract:
            contract_line = (
                f'{escape(board.contract.to_str())} by '
                f'{board.contract.declarer.to_char()}')
            if len(board.tricks) == 13:
                contract_line += (
                    f' — {board.declarer_tricks} tricks '
                    f'({board.declarer_tricks - 6 - board.contract.level:+d})')

        vul_map = {'None': 'None', 'NS': 'N-S', 'EW': 'E-W',
                   'Both': 'Both'}
        vul = vul_map.get(board.vulnerability.value,
                          str(board.vulnerability.value))

        return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<title>Board {board.board_number}</title>
<style>
  body {{ font: 14px sans-serif; max-width: 720px; margin: 1em auto;
          color: #111; }}
  .deal {{ display: grid;
           grid-template-columns: 1fr 1fr 1fr;
           gap: 4px; text-align: center;
           border: 1px solid #888; padding: 12px;
           background: #fafafa; }}
  .deal > div {{ font-family: monospace; line-height: 1.45;
                 white-space: pre; min-width: 8em; }}
  .deal .north {{ grid-column: 2; }}
  .deal .west  {{ grid-column: 1; text-align: right; }}
  .deal .east  {{ grid-column: 3; text-align: left; }}
  .deal .south {{ grid-column: 2; }}
  table {{ border-collapse: collapse; margin-top: 12px; }}
  th, td {{ border: 1px solid #ccc; padding: 3px 8px;
            text-align: center; }}
  .auction td {{ font-family: monospace; }}
  .play td:nth-child(3) {{ font-family: monospace; }}
  h1, h2 {{ margin-bottom: 4px; }}
</style></head>
<body>
<h1>Board {board.board_number}</h1>
<p><strong>Dealer:</strong> {board.dealer.to_char()} &nbsp;
   <strong>Vul:</strong> {escape(vul)} &nbsp;
   <strong>Contract:</strong> {contract_line}</p>
<div class="deal">
  <div class="north">N<br>{n_block}</div>
  <div class="west">W<br>{w_block}</div>
  <div class="east">E<br>{e_block}</div>
  <div class="south">S<br>{s_block}</div>
</div>
{('<h2>Auction</h2>' + auction_rows_html) if auction_rows_html else ''}
{play_html}
</body></html>
"""

    def _maybe_run_one_player_entry(self, board):
        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
        except Exception:
            self._one_player_active = False
            self._one_player_known_seats = set()
            return
        if getattr(prefs, 'play_mode', 'off') != 'one_player':
            self._one_player_active = False
            self._one_player_known_seats = set()
            return
        seat_char = getattr(prefs, 'one_player_seat', 'S')
        try:
            target = Seat.from_char(seat_char)
        except Exception:
            target = Seat.SOUTH

        from .dialogs.one_player_hand_entry import OnePlayerHandEntryDialog
        dlg = OnePlayerHandEntryDialog(
            seat_char=target.to_char(), parent=self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            self._one_player_active = False
            self._one_player_known_seats = set()
            return
        new_hand = dlg.get_hand()
        if new_hand is None or not new_hand.cards:
            self._one_player_active = False
            self._one_player_known_seats = set()
            return

        try:
            from backend.models import Hand
            board.hands[target] = new_hand
            for s in Seat:
                if s != target:
                    board.hands[s] = Hand(cards=[])
            for s in Seat:
                self.controller.players[s].player_type = PlayerType.HUMAN
            self._user_seat = target
            self.controller.human_controls_declarer = True
            self._one_player_active = True
            self._one_player_known_seats = {target}
            self.original_hands = {
                s: Hand(cards=list(board.hands[s].cards))
                for s in Seat
            }
            self.table_view.set_board(board)
            for s in Seat:
                self.table_view.set_hand_visible(s, s == target)
        except Exception as ex:
            print(f"[one-player] hand swap failed: {ex!r}", flush=True)
            self._one_player_active = False
            self._one_player_known_seats = set()
            return

        self.status_label.setText(
            f"One-Player Mode active — engine sees only "
            f"{target.to_char()}'s hand (+ dummy after the lead). "
            "You enter bids and cards for the other seats manually."
        )

    def _one_player_seat_known(self, seat) -> bool:
        if not getattr(self, '_one_player_active', False):
            return True
        return seat in getattr(self, '_one_player_known_seats', set())

    def _one_player_played_pairs(self) -> set:
        board = self.controller.board
        out = set()
        if board is None:
            return out
        suit_char = {0: 'S', 1: 'H', 2: 'D', 3: 'C'}
        for trick in board.tricks:
            for c in trick.cards:
                try:
                    out.add((suit_char[c.suit.value], c.rank.to_char()))
                except Exception:
                    pass
        ct = board.current_trick
        if ct is not None:
            for c in ct.cards:
                try:
                    out.add((suit_char[c.suit.value], c.rank.to_char()))
                except Exception:
                    pass
        return out

    def _one_player_maybe_enter_dummy(self) -> bool:
        if not getattr(self, '_one_player_active', False):
            return True
        dummy_seat = self.controller.dummy
        if dummy_seat is None:
            return True
        if dummy_seat in self._one_player_known_seats:
            return True
        from .dialogs.one_player_hand_entry import OnePlayerHandEntryDialog
        dlg = OnePlayerHandEntryDialog(
            seat_char=dummy_seat.to_char(), parent=self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return False
        hand = dlg.get_hand()
        if hand is None or not hand.cards:
            return False
        played_by_dummy = set()
        suit_char = {0: 'S', 1: 'H', 2: 'D', 3: 'C'}
        board = self.controller.board
        for trick in board.tricks:
            for i, c in enumerate(trick.cards):
                from backend.models import Seat as _Seat
                seat = _Seat((trick.leader + i) % 4)
                if seat == dummy_seat:
                    played_by_dummy.add((c.suit, c.rank))
        ct = board.current_trick
        if ct is not None:
            from backend.models import Seat as _Seat
            for i, c in enumerate(ct.cards):
                seat = _Seat((ct.leader + i) % 4)
                if seat == dummy_seat:
                    played_by_dummy.add((c.suit, c.rank))
        remaining = [c for c in hand.cards
                     if (c.suit, c.rank) not in played_by_dummy]
        from backend.models import Hand
        board.hands[dummy_seat] = Hand(cards=remaining)
        self._one_player_known_seats.add(dummy_seat)
        try:
            self.original_hands[dummy_seat] = Hand(cards=list(hand.cards))
        except Exception:
            pass
        try:
            self.table_view.set_board(board)
        except Exception:
            pass
        return True

    def _one_player_run_card_entry(self, seat) -> bool:
        from .dialogs.one_player_card_entry import OnePlayerCardEntryDialog
        lead_suit = None
        ct = self.controller.board.current_trick
        if ct is not None and ct.cards:
            lead_suit = ct.cards[0].suit.to_char()
        dlg = OnePlayerCardEntryDialog(
            seat_char=seat.to_char(),
            played=self._one_player_played_pairs(),
            lead_suit=lead_suit,
            parent=self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return False
        card = dlg.get_card()
        if card is None:
            return False
        from backend.models import Hand
        hand = self.controller.board.hands.get(seat)
        if hand is None:
            hand = Hand(cards=[])
            self.controller.board.hands[seat] = hand
        if not any(c.suit == card.suit and c.rank == card.rank
                   for c in hand.cards):
            hand.cards.append(card)
        try:
            self._on_card_played(seat, card)
        except Exception as ex:
            print(f"[one-player] card entry commit failed: {ex!r}",
                  flush=True)
            return False
        return True

    def _minibridge_auto_contract(self, board, declarer, dummy):
        from backend.models import Suit, Contract
        hcp = board.hands[declarer].hcp() + board.hands[dummy].hcp()

        def lengths(seat):
            d = {Suit.SPADES: 0, Suit.HEARTS: 0,
                 Suit.DIAMONDS: 0, Suit.CLUBS: 0}
            for c in board.hands[seat].cards:
                d[c.suit] += 1
            return d
        a, b = lengths(declarer), lengths(dummy)
        comb = {su: a[su] + b[su] for su in a}

        strain = Suit.NOTRUMP
        for su in (Suit.SPADES, Suit.HEARTS):
            if comb[su] >= 8:
                strain = su
                break
        else:
            for su in (Suit.DIAMONDS, Suit.CLUBS):
                if comb[su] >= 9:
                    strain = su
                    break

        is_major = strain in (Suit.SPADES, Suit.HEARTS)
        is_minor = strain in (Suit.DIAMONDS, Suit.CLUBS)
        if hcp >= 37:
            level = 7
        elif hcp >= 33:
            level = 6
        elif hcp >= 25:
            level = 4 if is_major else (5 if is_minor else 3)
        elif hcp >= 23:
            level = 3 if is_major else 2
        elif hcp >= 19:
            level = 2 if (is_major or is_minor) else 1
        else:
            level = 1
        level = max(1, min(7, level))
        return Contract(level=level, suit=strain, declarer=declarer)

    def _maybe_run_minibridge_rounds(self, board):
        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
        except Exception:
            return
        if getattr(prefs, 'play_mode', 'off') != 'minibridge':
            return

        try:
            self.bidding_box.setVisible(False)
        except Exception:
            pass

        from .dialogs.minibridge_rounds import (
            MiniBridgePointsDialog, MiniBridgeContractDialog)

        user_seat = self._user_seat
        partner_seat = user_seat.partner()
        try:
            user_hp = board.hands[user_seat].hcp()
            partner_hp = board.hands[partner_seat].hcp()
        except Exception:
            user_hp = partner_hp = None

        from backend.models import Suit, Contract

        try:
            hps = {s: board.hands[s].hcp() for s in Seat}
        except Exception:
            return
        ns = hps[Seat.NORTH] + hps[Seat.SOUTH]
        ew = hps[Seat.EAST] + hps[Seat.WEST]
        if ns >= ew:
            declarer = (Seat.NORTH if hps[Seat.NORTH] >= hps[Seat.SOUTH]
                        else Seat.SOUTH)
        else:
            declarer = (Seat.EAST if hps[Seat.EAST] >= hps[Seat.WEST]
                        else Seat.WEST)
        dummy = declarer.partner()
        suit_map = {'S': Suit.SPADES, 'H': Suit.HEARTS,
                    'D': Suit.DIAMONDS, 'C': Suit.CLUBS,
                    'NT': Suit.NOTRUMP}

        if declarer == user_seat:
            try:
                self.table_view.set_hand_visible(dummy, True)
            except Exception:
                pass
            round1 = MiniBridgePointsDialog(
                seat_char=user_seat.to_char(),
                hint_hp=hps[declarer] + hps[dummy], parent=self)
            if round1.exec() != QDialog.DialogCode.Accepted:
                return
            auto = self._minibridge_auto_contract(board, declarer, dummy)
            round2 = MiniBridgeContractDialog(
                hint_level=auto.level,
                hint_suit=('NT' if auto.suit == Suit.NOTRUMP
                           else auto.suit.to_char()),
                parent=self)
            if round2.exec() != QDialog.DialogCode.Accepted:
                return
            cd = round2.get_contract()
            if cd is None:
                return
            level, suit_char, doubled, redoubled = cd
            contract = Contract(
                level=level, suit=suit_map.get(suit_char, Suit.NOTRUMP),
                doubled=bool(doubled), redoubled=bool(redoubled),
                declarer=declarer)
        else:
            contract = self._minibridge_auto_contract(board, declarer, dummy)
            QMessageBox.information(
                self, "MiniBridge",
                f"{declarer.to_char()} has the stronger side "
                f"({max(ns, ew)} HCP) and declares {contract.to_str()}.")

        self.controller.set_contract_direct(contract)
        try:
            self.table_view.update_auction(
                self.controller.board.auction,
                self.controller.board.dealer)
        except Exception:
            pass
        try:
            self.table_view.set_contract(
                contract.to_str(), declarer.to_char())
        except Exception:
            pass
        self.status_label.setText(
            f"MiniBridge: {contract.to_str()} by "
            f"{declarer.to_char()} — opening lead")
        try:
            self._advance_game()
        except Exception:
            pass

    def _maybe_play_from_preset_contract(self, board):
        if self.controller.current_phase != 'bidding':
            return
        contract = getattr(board, 'contract', None)
        declarer = getattr(contract, 'declarer', None) if contract else None
        if contract is None or declarer is None:
            return
        auction = getattr(board, 'auction', None) or []
        if len(auction) > 1:
            return

        self.controller.set_contract_direct(contract)

        try:
            self.bidding_box.setVisible(False)
        except Exception:
            pass
        try:
            self.table_view.update_auction(
                self.controller.board.auction, self.controller.board.dealer)
        except Exception:
            pass
        try:
            self.table_view.set_contract(
                contract.to_str(), declarer.to_char())
        except Exception:
            pass

        leader = declarer.next()
        self.status_label.setText(
            f"Board {board.board_number}: {contract.to_str()} by "
            f"{declarer.to_char()} (from deal file) — {leader.to_char()} "
            f"leads. Auction skipped.")

    def _on_print_current_hand(self):
        board = self.controller.board
        if board is None:
            from PyQt6.QtWidgets import QMessageBox
            QMessageBox.information(
                self, "Print",
                "No deal is open to print. Start or open a deal first."
            )
            return
        contract = getattr(board, 'contract', None)
        result_str = ""
        banner_text = ""
        try:
            if contract is not None and getattr(
                    board, 'tricks', None):
                tricks = board.declarer_tricks
                target = contract.target_tricks()
                if tricks >= target:
                    overtricks = tricks - target
                    result_str = "Made" if overtricks == 0 else f"+{overtricks}"
                else:
                    result_str = f"-{target - tricks}"
                seat_full = {'N': 'North', 'E': 'East',
                             'S': 'South', 'W': 'West'}
                seat_char = contract.declarer.to_char()
                seat_name = seat_full.get(seat_char, seat_char)
                if result_str.startswith('-'):
                    n = -int(result_str)
                    tw = 'trick' if n == 1 else 'tricks'
                    spelled = {1: 'one', 2: 'two', 3: 'three',
                               4: 'four', 5: 'five', 6: 'six',
                               7: 'seven'}.get(n, str(n))
                    banner_text = (
                        f"playing finished: {seat_name} was set "
                        f"{spelled} {tw} in {contract.to_str()}"
                    )
                elif result_str.startswith('+'):
                    banner_text = (
                        f"playing finished: {seat_name} made "
                        f"{contract.to_str()} {result_str} overtricks"
                    )
                else:
                    banner_text = (
                        f"playing finished: {seat_name} made "
                        f"{contract.to_str()}"
                    )
        except Exception:
            pass
        try:
            remark = (self._remark_for_current_board()
                      if hasattr(self, '_remark_for_current_board')
                      else "")
        except Exception:
            remark = ""

        from .dialogs.print_dialog import PrintCurrentHandDialog
        dlg = PrintCurrentHandDialog(
            board=board,
            original_hands=self.original_hands,
            contract=contract,
            result_str=result_str,
            banner_text=banner_text,
            remark=remark,
            parent=self,
        )
        dlg.exec()

    def _on_pair_tournament(self):
        dialog = MatchControlDialog(self)
        try:
            dialog.mp_radio.setChecked(True)
        except Exception:
            pass
        if dialog.exec():
            settings = dialog.get_settings()
            self.teams_match = None
            self.match_controller = None
            self._apply_match_settings(settings)
            self.status_label.setText("Pairs tournament started")
            self._on_new_deal()

    def _on_closed_room(self):
        if getattr(self, '_one_player_active', False):
            QMessageBox.information(
                self, "Closed room unavailable",
                "Closed-room play needs all four hands, but One-Player "
                "Mode hides three of them from the engine. Switch "
                "play mode off in Preferences to enable closed room.")
            return

        if not self.controller.board:
            self._on_new_deal()
            if not self.controller.board:
                return

        board = self.controller.board
        board_num = board.board_number

        if self.teams_match is None or self.match_controller is None:
            import uuid
            self.teams_match = BenTeamsMatch(
                match_id=str(uuid.uuid4()),
                num_boards=board_num + 100000,
                current_board=board_num,
                ns_bidding_system=self._current_pair_systems()[0],
                ew_bidding_system=self._current_pair_systems()[1],
            )
            self.match_controller = TeamsMatchController(self.engine, self.teams_match)

            if not self.original_hands:
                self.original_hands = {}
                for seat, hand in board.hands.items():
                    self.original_hands[seat] = Hand(cards=list(hand.cards))

            self.match_controller.start_board(board_num, board)

        self._closed_room_async_started = None
        self._begin_parallel_closed_room(board_num)

    def _begin_parallel_closed_room(self, board_num: int):
        if self.teams_match is None or self.match_controller is None:
            return
        if self._closed_room_async_started == board_num:
            return
        try:
            self.match_controller.start_closed_room_async(
                board_num, callback=self._on_closed_room_complete)
            self._closed_room_async_started = board_num
            self.status_label.setText(
                f"Board {board_num} — closed room (4 biq bots) is playing "
                f"alongside you.")
        except Exception as e:
            self._closed_room_async_started = None
            print(f"parallel closed room failed to start: {e!r}", flush=True)
            self.status_label.setText(
                f"Board {board_num} — play your hand; closed room runs after.")

    def _on_team_tournament(self):
        dialog = MatchControlDialog(self)
        if dialog.exec():
            settings = dialog.get_settings()
            if settings.get('source') == 'file' and settings.get('file_path'):
                self.teams_match = None
                self.match_controller = None
                if self._apply_match_settings(settings):
                    self._on_new_deal()
            elif settings.get('comparison') == 'closed_room':
                self._start_teams_match(settings)
            else:
                self.teams_match = None
                self.match_controller = None
                if self._apply_match_settings(settings):
                    self._on_new_deal()
            self.status_label.setText("Teams tournament started")

    def _on_help(self):
        help_text = """BridgeIQ - Quick Help

The bar at the top runs the usual session:
  ▶ Closed-room match (Ctrl+M) - you + biq in the open room, four biq bots
      play the same deal in the closed room
  Bid > Play - light up as the board goes
  Compare (Ctrl+R) - both rooms side by side, card by card
  DD review (Ctrl+D) - the first card that lost a trick double dummy;
      F / Shift+F next / previous, O / C play on from there in the
      open / closed room
  Next board (Ctrl+N)
  ▾ next to the match button: single deal, tournaments, match control,
      deal files, lesson decks
  ☰ - every menu;  Ctrl+K - type any command;  ? - all the keys

Views: Ctrl+1 table, Ctrl+2 analysis, Ctrl+3 compare;
  numpad 0 / F10 flips table and analysis;
  numpad 1-9 / F1-F9 magnify part of the window.

Bids: 1C-7N, P = pass, X = double.  Cards: suit then rank.
Ctrl+H open all hands, Ctrl+B bidding information."""
        QMessageBox.information(self, "Help", help_text)

    def _on_compete_quiz(self):
        from .dialogs.compete_quiz import CompeteQuizDialog
        from .dialogs.dialog_style import show_modeless
        show_modeless(CompeteQuizDialog(self))

    def _on_defence_trainer(self):
        from .dialogs.defence_trainer import DefenceTrainerDialog
        from .dialogs.dialog_style import show_modeless
        show_modeless(DefenceTrainerDialog(self))

    def _on_programming_rosetta(self):
        dialog = ProgrammingHelpDialog(self)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _apply_match_settings(self, settings: dict):
        from backend.scoring import ScoringType
        smap = {'rubber': ScoringType.RUBBER, 'imp': ScoringType.TEAMS,
                'mp': ScoringType.PAIRS}
        st = smap.get(settings.get('scoring'))
        if st is not None and not self.scoring_table.results:
            self.scoring_table.scoring_type = st
        self._deal_queue = []
        self._deal_queue_pos = 0
        self._field_results = {}
        self._comparison_mode = settings.get('comparison')
        if 'deal_filter' in settings:
            self._active_deal_filter = settings.get('deal_filter')
        if settings.get('source') == 'file' and settings.get('file_path'):
            boards = self._load_deal_queue_from_file(settings['file_path'])
            if boards:
                self._deal_queue = boards
                self._deal_queue_pos = max(
                    0, int(settings.get('first_deal', 1)) - 1)
                self.status_label.setText(
                    f"Tournament file: {len(boards)} deals loaded "
                    f"(starting at #{self._deal_queue_pos + 1}).")
                return True
            self.status_label.setText(
                "Tournament file: no playable deals found.")
        return False

    def _load_deal_queue_from_file(self, path: str):
        from pathlib import Path
        p = Path(path)
        out = []
        recs = []
        try:
            if p.suffix.lower() == '.bdl':
                from backend.bdl_reader import BDLReader
                deals = BDLReader().read_file(p)
                for d in deals:
                    bs = d.to_board_state()
                    bs._commentary = getattr(d, 'commentary', '') or ''
                    out.append(bs)
                    recs.append(d if d.contract is not None else None)
            elif p.suffix.lower() == '.pbn':
                from backend.pbn_exporter import PBNParser
                out = list(PBNParser().parse_file(p))
                recs = [None] * len(out)
        except Exception as e:
            print(f"deal-queue load failed: {e!r}", flush=True)
        good = []
        if not hasattr(self, '_field_results'):
            self._field_results = {}
        seq = 0
        for b, rec in zip(out, recs + [None] * (len(out) - len(recs))):
            hands = getattr(b, 'hands', None) or {}
            if not (len(hands) >= 4 and all(
                    len(getattr(hands[s], 'cards', [])) == 13 for s in hands)):
                continue
            seq += 1
            b.board_number = seq
            good.append(b)
            if rec is not None:
                self._field_results.setdefault(b.board_number, []).append({
                    'ns_score': rec.ns_score, 'ew_score': rec.ew_score,
                    'contract': rec.contract, 'declarer': rec.declarer,
                    'tricks_made': rec.tricks_made})
        return good

    def _on_match_control(self):
        dialog = MatchControlDialog(self)
        if dialog.exec():
            settings = dialog.get_settings()

            if settings.get('source') == 'file' and settings.get('file_path'):
                self.teams_match = None
                self.match_controller = None
                if self._apply_match_settings(settings):
                    self._on_new_deal()
            elif settings.get('comparison') == 'closed_room':
                self._start_teams_match(settings)
            else:
                self.teams_match = None
                self.match_controller = None
                if self._apply_match_settings(settings):
                    self._on_new_deal()

    def _start_teams_match(self, settings: dict):
        import uuid

        start_num = settings.get('start_number', 1)

        ns_sys_name, ew_sys_name = self._current_pair_systems()
        self.teams_match = BenTeamsMatch(
            match_id=str(uuid.uuid4()),
            num_boards=settings.get('num_boards', 16),
            current_board=start_num,
            ns_bidding_system=ns_sys_name,
            ew_bidding_system=ew_sys_name,
        )

        self.match_controller = TeamsMatchController(self.engine, self.teams_match)

        print(f"Starting teams match: {self.teams_match.num_boards} boards, starting at {start_num}", flush=True)

        self._start_teams_board(start_num)

    def _start_teams_board(self, board_num: int):
        if self.teams_match is None or self.match_controller is None:
            print(f"ERROR: _start_teams_board called but teams_match or match_controller is None", flush=True)
            return

        print(f"Starting teams board {board_num}", flush=True)

        try:
            self.book_note.clear()
            self.book_note.setVisible(False)
            self.closed_room_btn.setEnabled(True)
            self.closed_room_btn.setToolTip("")
            if self.autoplay_btn.isChecked():
                self.autoplay_btn.setChecked(False)
        except Exception:
            pass

        board = self.controller.new_deal(board_num)

        self.original_hands = {}
        for seat, hand in board.hands.items():
            self.original_hands[seat] = Hand(cards=list(hand.cards))

        self.match_controller.start_board(board_num, board)

        self._closed_room_async_started = None
        self._begin_parallel_closed_room(board_num)

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.right_panel.setVisible(True)
        self._clear_bid_info()
        self._update_available_bids()
        self._update_window_title()

        if self.bid_info_action.isChecked():
            self._apply_bid_info_visibility()

        for seat in Seat:
            player = self.controller.players[seat]
            visible = player.player_type == PlayerType.HUMAN
            self.table_view.set_hand_visible(seat, visible)

        self.table_view.set_hand_visible(self._user_seat, True)
        self.next_card_btn.setEnabled(False)
        self.next_deal_btn.setVisible(True)

        self.status_label.setText(
            f"Teams Match - Board {board_num}/{self.teams_match.num_boards}: "
            f"{board.dealer.to_char()} deals"
        )

        self._advance_game()

    def _on_closed_room_complete(self, result: BenBoardRun):
        if result:
            print(f"Closed room complete: Board {result.board_number}, "
                  f"Contract: {result.contract.to_str() if result.contract else 'Passed'}, "
                  f"NS Score: {result.ns_score}", flush=True)

            try:
                self.game_logger.log_board_run(result)
            except Exception as e:
                print(f"Error logging closed room hand: {e}", flush=True)

            if self.teams_match:
                imp_swing = self.teams_match.get_imp_swing(result.board_number)
                if imp_swing is not None:
                    self.status_label.setText(
                        f"Closed room complete. IMP swing: {imp_swing:+d}"
                    )
        else:
            print("Closed room complete: No result returned", flush=True)

    def _on_view_teams_score(self):
        if self.teams_match is None:
            QMessageBox.information(
                self, "No Teams Match",
                "No teams match is active.\n\n"
                "To start a teams match, go to Deal > Match Control\n"
                "and select 'Against Closed Room (BridgeIQ vs BridgeIQ)' under Comparison."
            )
            return

        dialog = TeamsScoreDialog(self.teams_match, self)
        dialog.contract_clicked.connect(self._on_replay_board)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_replay_board(self, board_num: int, table: BenTable):
        if self.match_controller is None:
            return

        if table == BenTable.OPEN:
            run = self.match_controller.get_open_room_result(board_num)
        else:
            run = self.match_controller.get_closed_room_result(board_num)

        if run and run.played:
            dialog = ReplayViewDialog(run, self)
            from .dialogs.dialog_style import show_modeless
            show_modeless(dialog)
        else:
            QMessageBox.information(self, "Not Available",
                                   f"The {table.value} room result for board {board_num} "
                                   "is not yet available.")

    def _on_explain_last_signal(self):
        board = self.controller.board
        if (board is None or board.contract is None
                or not (board.tricks or board.current_trick)):
            QMessageBox.information(
                self, "No defensive card yet",
                "Play has to be under way for a signal to interpret.")
            return
        from backend.signal_explainer import (
            SignalConfig, explain_defensive_card,
        )
        declarer = board.contract.declarer
        defensive_side_ns = not declarer.is_ns()
        last_def_card = None
        last_def_seat = None
        last_def_trick_idx = None
        last_def_position = None
        candidate_tricks = []
        if board.current_trick and board.current_trick.cards:
            candidate_tricks.append(
                (len(board.tricks), board.current_trick))
        for ti, tr in reversed(list(enumerate(board.tricks))):
            candidate_tricks.append((ti, tr))
        for trick_idx, trick in candidate_tricks:
            seat = trick.leader
            for pos, c in enumerate(trick.cards):
                if seat.is_ns() == defensive_side_ns:
                    last_def_card = c
                    last_def_seat = seat
                    last_def_trick_idx = trick_idx
                    last_def_position = pos
                seat = seat.next()
            if last_def_card is not None:
                break
        if last_def_card is None:
            QMessageBox.information(
                self, "No defensive card",
                "No defensive card has been played yet.")
            return
        trick = (board.tricks[last_def_trick_idx]
                 if last_def_trick_idx < len(board.tricks)
                 else board.current_trick)
        led_suit = trick.cards[0].suit if trick.cards else None
        partner_seat = last_def_seat.partner()
        led_by_partner = (trick.leader == partner_seat)
        trump = (board.contract.suit
                 if board.contract.suit != Suit.NOTRUMP else None)
        prior_in_suit: list = []
        for t in board.tricks[:last_def_trick_idx] + (
                [board.current_trick]
                if (last_def_trick_idx >= len(board.tricks)
                    and board.current_trick is not None) else []):
            if t is None or not t.cards:
                continue
            seat = t.leader
            for c in t.cards:
                if (seat == last_def_seat
                        and c.suit == last_def_card.suit
                        and c is not last_def_card):
                    prior_in_suit.append(c)
                seat = seat.next()
        is_discard = (led_suit is not None
                      and last_def_card.suit != led_suit
                      and last_def_card.suit != trump)
        cfg_mgr = get_config_manager()
        cfg = cfg_mgr.config
        sig_str = (cfg.signal_conventions_ns.signal_string
                   if last_def_seat.is_ns()
                   else cfg.signal_conventions_ew.signal_string)
        sig_cfg = SignalConfig.from_signal_string(sig_str)
        explanation = explain_defensive_card(
            card=last_def_card,
            defender=last_def_seat,
            trick_index=last_def_trick_idx,
            position_in_trick=last_def_position,
            led_by_partner=led_by_partner,
            led_suit=led_suit,
            trump_suit=trump,
            prior_cards_in_suit_by_defender=prior_in_suit,
            is_discard=is_discard,
            signal_config=sig_cfg,
        )
        if explanation is None:
            explanation = ("No clean signal applies to this card "
                           "(forced play or third-and-later card).")
        QMessageBox.information(
            self, f"Signal — {last_def_seat.to_char()}",
            f"Trick {last_def_trick_idx + 1}, position "
            f"{last_def_position + 1}: {last_def_seat.to_char()} "
            f"played\n\n  {explanation}")

    def _on_deal_variations(self):
        if not self.controller.board:
            QMessageBox.information(
                self, "No deal", "Start a deal first.")
            return
        from .dialogs.deal_variations import (
            DealVariationsDialog, apply_variation,
        )
        dlg = DealVariationsDialog(self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return
        key = dlg.chosen_key()
        if key is None:
            return
        try:
            new_board = apply_variation(self.controller.board, key)
        except ValueError as ex:
            QMessageBox.warning(
                self, "Variation failed", str(ex))
            return
        board = self.controller.board
        for s in Seat:
            if s in new_board.hands:
                board.hands[s] = Hand(
                    cards=list(new_board.hands[s].cards))
        board.tricks = []
        board.current_trick = None
        board.declarer_tricks = 0
        board.defense_tricks = 0
        board.auction = []
        board.contract = None
        self.controller.current_phase = 'bidding'
        self.controller.current_seat = board.dealer
        self.controller.declarer = None
        self.controller.dummy = None
        self.original_hands = {
            s: Hand(cards=list(board.hands[s].cards))
            for s in Seat if s in board.hands
        }
        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.status_label.setText(
            f"Variation applied ({key}) — replay this hand and "
            "compare to the original")
        self._advance_game()

    def _on_repeat_deal(self):
        if not self.controller.board:
            return
        from .dialogs.repeat_deal import RepeatDealDialog
        rows = (list(self.scoring_table.results)
                if getattr(self, 'scoring_table', None) is not None
                else [])
        dlg = RepeatDealDialog(
            parent=self,
            have_first_row=len(rows) >= 1,
            have_second_row=len(rows) >= 2,
        )
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return
        self._dismiss_end_of_hand_dialogs()
        choice = dlg.get_choice()

        board = self.controller.board
        original = (self.original_hands if self.original_hands
                    else {s: Hand(cards=list(board.hands[s].cards))
                          for s in Seat
                          if s in board.hands})
        if choice.entry_mode == 'replace1' and rows:
            try:
                self.scoring_table.results.remove(rows[0])
            except Exception:
                pass
        elif choice.entry_mode == 'replace2' and len(rows) >= 2:
            try:
                self.scoring_table.results.remove(rows[1])
            except Exception:
                pass

        for s in Seat:
            if s in original:
                board.hands[s] = Hand(cards=list(original[s].cards))
        board.tricks = []
        board.current_trick = None
        board.declarer_tricks = 0
        board.defense_tricks = 0
        self.original_hands = {
            s: Hand(cards=list(board.hands[s].cards))
            for s in Seat if s in board.hands
        }

        if choice.start_with_play and board.contract is not None:
            self.controller.set_contract_direct(board.contract)
        else:
            board.auction = []
            board.contract = None
            self.controller.current_phase = 'bidding'
            self.controller.current_seat = board.dealer
            self.controller.declarer = None
            self.controller.dummy = None

        if not choice.by_user:
            try:
                self.autoplay_btn.setChecked(choice.computer_stepwise is False)
            except Exception:
                pass

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction(
            list(board.auction), board.dealer)
        self.bidding_box.setVisible(
            self.controller.current_phase == 'bidding')
        self.status_label.setText(
            f"Repeat of board {board.board_number} — "
            + ("play phase" if choice.start_with_play
               else "auction restart"))
        self._advance_game()

    def _on_deal_filter(self):
        dialog = DealFilterDialog(self)
        if dialog.exec():
            self._active_deal_filter = dialog.get_filter()
            if self._active_deal_filter:
                self.status_label.setText(
                    "Deal filter active — new random deals will match it "
                    "(open the dialog and disable it to clear).")
            else:
                self.status_label.setText("Deal filter cleared.")

    def _on_lesson_deck(self):
        from PyQt6.QtWidgets import QInputDialog
        try:
            from backend import lesson_decks
            ns_sys, _ew = self._current_pair_systems()
            decks = lesson_decks.decks_for(ns_sys)
        except Exception as ex:
            QMessageBox.warning(self, "Lesson deck", f"Lesson decks are not available:\n{ex}")
            return
        if not decks:
            QMessageBox.information(self, "Lesson deck", "No lesson decks for this system.")
            return
        labels = [d[1][0].upper() + d[1][1:] for d in decks]
        label, ok = QInputDialog.getItem(self, "Lesson deck", f"Situation ({ns_sys}):", labels, 0, False)
        if not ok:
            return
        n, ok = QInputDialog.getInt(self, "Lesson deck", "Number of deals:", 10, 1, 50)
        if not ok:
            return
        fam = decks[labels.index(label)][0]
        try:
            boards = lesson_decks.make_deck(fam, n)
        except Exception as ex:
            QMessageBox.warning(self, "Lesson deck", f"Could not deal the lesson deck:\n{ex}")
            return
        self._deal_queue = boards
        self._deal_queue_pos = 0
        self.status_label.setText(f"Lesson deck: {n} deals - {label}. Next deal moves through them.")
        self._play_next_queued_deal()

    def _deal_passes_filter(self, board, flt) -> bool:
        if not flt:
            return True
        try:
            from backend.models import Seat, Suit, Rank
            hands = board.hands
            seatmap = {'North': Seat.NORTH, 'East': Seat.EAST,
                       'South': Seat.SOUTH, 'West': Seat.WEST}

            def hcp(seat):
                return hands[seat].hcp()

            def lengths(seat):
                d = {Suit.SPADES: 0, Suit.HEARTS: 0,
                     Suit.DIAMONDS: 0, Suit.CLUBS: 0}
                for c in hands[seat].cards:
                    d[c.suit] += 1
                return d

            for name, rng in (flt.get('hcp_ranges') or {}).items():
                lo, hi = rng
                if name in seatmap:
                    v = hcp(seatmap[name])
                elif name == 'N+S':
                    v = hcp(Seat.NORTH) + hcp(Seat.SOUTH)
                elif name == 'E+W':
                    v = hcp(Seat.EAST) + hcp(Seat.WEST)
                else:
                    continue
                if not (lo <= v <= hi):
                    return False

            suitkey = {'S': Suit.SPADES, 'H': Suit.HEARTS,
                       'D': Suit.DIAMONDS, 'C': Suit.CLUBS}
            for who, store in (('South', flt.get('south_lengths')),
                               ('North', flt.get('north_lengths'))):
                if not store:
                    continue
                L = lengths(seatmap[who])
                for sl, suit in suitkey.items():
                    mn = store.get(f"{who}_{sl}_Min", 0)
                    mx = store.get(f"{who}_{sl}_Max", 13)
                    if not (mn <= L[suit] <= mx):
                        return False

            feats = flt.get('features') or {}
            sl = lengths(Seat.SOUTH)
            shape = tuple(sorted(sl.values(), reverse=True))
            ns = hcp(Seat.NORTH) + hcp(Seat.SOUTH)
            if feats.get('south_balanced') and shape not in (
                    (4, 3, 3, 3), (4, 4, 3, 2), (5, 3, 3, 2)):
                return False
            if feats.get('south_5_major') and not (
                    sl[Suit.SPADES] >= 5 or sl[Suit.HEARTS] >= 5):
                return False
            if feats.get('south_2c_opener') and hcp(Seat.SOUTH) < 22:
                return False
            if feats.get('slam_zone') and ns < 33:
                return False
            if feats.get('game_zone') and ns < 25:
                return False
            if feats.get('south_stoppers'):
                for suit in suitkey.values():
                    ranks = {c.rank for c in hands[Seat.SOUTH].cards
                             if c.suit == suit}
                    n = sl[suit]
                    has = (Rank.ACE in ranks
                           or (Rank.KING in ranks and n >= 2)
                           or (Rank.QUEEN in ranks and n >= 3)
                           or (Rank.JACK in ranks and n >= 4))
                    if not has:
                        return False
            return True
        except Exception:
            return True

    def _on_set_dealer_vul(self):
        if self.controller.board is None:
            QMessageBox.information(
                self, "Dealer & Vulnerability",
                "Deal a hand first.")
            return
        from .dialogs.dealer_vul import DealerVulnerabilityDialog
        board = self.controller.board
        dlg = DealerVulnerabilityDialog(
            initial_dealer=board.dealer,
            initial_vul=board.vulnerability,
            parent=self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return
        new_dealer, new_vul = dlg.get_choice()
        board.dealer = new_dealer
        board.vulnerability = new_vul
        board.auction = []
        board.contract = None
        board.tricks = []
        board.current_trick = None
        board.declarer_tricks = 0
        board.defense_tricks = 0
        self.controller.current_phase = 'bidding'
        self.controller.current_seat = new_dealer
        self.controller.declarer = None
        self.controller.dummy = None
        self.controller.opening_leader = None
        self.bidding_box.clear()
        self.bidding_box.set_auction([], new_dealer)
        self.bidding_box.setVisible(True)
        self.table_view.set_board(board)
        self.status_label.setText(
            f"Dealer {new_dealer.to_char()}, vul {new_vul.value} — "
            "auction reset.")
        self._advance_game()

    def _on_set_board_number(self):
        if self.controller.board is None:
            QMessageBox.information(
                self, "Set Board Number",
                "Deal a hand first.")
            return
        from .dialogs.dealer_vul import BoardNumberDialog
        board = self.controller.board
        dlg = BoardNumberDialog(
            initial=board.board_number, parent=self)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return
        new_num = dlg.get_board_number()
        board.board_number = new_num
        if dlg.apply_rotation():
            new_dealer, new_vul = BoardState._board_dealer_vuln(new_num)
            board.dealer = new_dealer
            board.vulnerability = new_vul
            board.auction = []
            board.contract = None
            board.tricks = []
            board.current_trick = None
            board.declarer_tricks = 0
            board.defense_tricks = 0
            self.controller.current_phase = 'bidding'
            self.controller.current_seat = new_dealer
            self.controller.declarer = None
            self.controller.dummy = None
            self.bidding_box.clear()
            self.bidding_box.set_auction([], new_dealer)
            self.bidding_box.setVisible(True)
            self._advance_game()
        self.table_view.set_board(board)
        self.status_label.setText(
            f"Board {new_num} — "
            f"dealer {board.dealer.to_char()}, "
            f"vul {board.vulnerability.value}.")
        self._update_window_title()

    def _on_load_pavlicek(self):
        if not self.engine.is_ready:
            QMessageBox.warning(self, "Engine Not Ready",
                              "The bridge engine is not yet initialized.")
            return

        text, ok = QInputDialog.getText(
            self, "Load Pavlicek Deal",
            "Enter Pavlicek deal number (base-72 format, e.g., 6agBeN!sWCn#IdjB):"
        )
        if not ok or not text.strip():
            return

        try:
            deal_number = parse_deal_number(text.strip())
            hands = number_to_deal(deal_number)

            board = BoardState(
                board_number=self.controller.board.board_number + 1 if self.controller.board else 1,
                dealer=Seat.NORTH,
                vulnerability=Vulnerability.NONE,
                hands=hands
            )

            dealer, vuln = BoardState._board_dealer_vuln(board.board_number)
            board.dealer = dealer
            board.vulnerability = vuln

            self.controller.board = board
            self.controller.current_seat = board.dealer

            self.original_hands = {}
            for seat, hand in board.hands.items():
                self.original_hands[seat] = Hand(cards=list(hand.cards))

            self.table_view.set_board(board)
            self.bidding_box.clear()
            self.bidding_box.set_auction([], board.dealer)
            self.bidding_box.setVisible(True)
            self.right_panel.setVisible(True)
            self.next_deal_btn.setVisible(True)
            self.analysis_label.setText("")
            self._clear_bid_info()
            self._update_available_bids()
            self._update_window_title()

            if self.bid_info_action.isChecked():
                self._apply_bid_info_visibility()

            for seat in Seat:
                player = self.controller.players[seat]
                visible = player.player_type == PlayerType.HUMAN
                self.table_view.set_hand_visible(seat, visible)

            self.table_view.set_hand_visible(self._user_seat, True)
            self.next_card_btn.setEnabled(False)

            self.status_label.setText(f"Board {board.board_number}: {board.dealer.to_char()} deals")
            self._refresh_status_strip()
            self._advance_game()

        except ValueError as e:
            QMessageBox.warning(self, "Invalid Deal Number",
                              f"Could not parse deal number: {e}")
        except Exception as e:
            QMessageBox.warning(self, "Error",
                              f"Error loading deal: {e}")

    def _on_convert_deal(self):
        dialog = DealConverterDialog(self)

        if self.controller.board and self.original_hands:
            dialog.set_deal(self.original_hands)

        dialog.load_deal.connect(self._load_converted_deal)
        dialog.exec()

    def _load_converted_deal(self, board: BoardState):
        self._load_entered_board(board)

    def _on_enter_deal(self):
        dialog = DealEntryDialog(self)
        if dialog.exec():
            board = dialog.get_board()
            if board:
                if not hasattr(self, '_entered_deals'):
                    self._entered_deals = []
                self._entered_deals.append(board)
                self._load_entered_board(board)

    def _load_entered_board(self, board: BoardState):
        if not self.engine.is_ready:
            QMessageBox.warning(self, "Engine Not Ready",
                              "The bridge engine is not yet initialized.")
            return

        self.controller.board = board
        self.controller.current_phase = 'bidding'
        self.controller.current_seat = board.dealer

        self.original_hands = {}
        for seat, hand in board.hands.items():
            self.original_hands[seat] = Hand(cards=list(hand.cards))

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.right_panel.setVisible(True)
        self.next_deal_btn.setVisible(True)
        self.analysis_label.setText("")
        self._clear_bid_info()
        self._update_available_bids()
        self._update_window_title()

        if self.bid_info_action.isChecked():
            self._apply_bid_info_visibility()

        for seat in Seat:
            player = self.controller.players[seat]
            visible = player.player_type == PlayerType.HUMAN
            self.table_view.set_hand_visible(seat, visible)

        self.table_view.set_hand_visible(self._user_seat, True)
        self.next_card_btn.setEnabled(False)

        self.status_label.setText(f"Board {board.board_number}: {board.dealer.to_char()} deals")
        self._refresh_status_strip()
        self._advance_game()

    def _on_save_entered_deals(self):
        deals = list(getattr(self, '_entered_deals', []))
        if not deals:
            QMessageBox.information(
                self, "Save Deals",
                "No manually-entered deals yet. Use "
                "Own Deals → Enter Deal first.")
            return
        filename, _ = QFileDialog.getSaveFileName(
            self, "Save Entered Deals", "DATA/",
            "PBN Files (*.pbn);;All Files (*)"
        )
        if not filename:
            return
        if not filename.lower().endswith('.pbn'):
            filename = filename + '.pbn'
        try:
            from backend.pbn_exporter import PBNExporter
            from pathlib import Path
            PBNExporter().export_session(deals, Path(filename))
            self.status_label.setText(
                f"Saved {len(deals)} deal(s) to "
                f"{os.path.basename(filename)}")
        except Exception as ex:
            QMessageBox.warning(
                self, "Save failed",
                f"Could not write PBN file:\n{ex!r}")

    def _on_use_own_deals(self):
        filename, _ = QFileDialog.getOpenFileName(
            self, "Open Deals File", "DATA/",
            "PBN Files (*.pbn);;BDL Files (*.bdl);;All Files (*)"
        )
        if filename:
            try:
                self._on_open_file_path(filename)
            except Exception as e:
                QMessageBox.warning(self, "Error", f"Could not load file: {e}")

    def _on_open_file_path(self, filepath: str):
        from pathlib import Path
        p = Path(filepath)

        if p.suffix.lower() == '.bdl':
            try:
                from backend.bdl_reader import BDLReader
                reader = BDLReader()
                deals = reader.read_file(p)
                if not deals:
                    QMessageBox.warning(self, "BDL Error", "No deals found in file.")
                    return

                self._show_bdl_replay(deals, p.name)
                self.status_label.setText(f"Loaded {len(deals)} deal(s) from {p.name}")
            except Exception as exc:
                QMessageBox.warning(self, "BDL Error", str(exc))

        elif p.suffix.lower() == '.pbn':
            try:
                from backend.pbn_exporter import PBNParser
                boards = PBNParser.parse_file(str(p))
                if boards:
                    self.status_label.setText(f"Loaded {len(boards)} board(s) from {p.name}")
                else:
                    QMessageBox.warning(self, "PBN Error", "No boards found in file.")
            except Exception as exc:
                QMessageBox.warning(self, "PBN Error", str(exc))

    def _show_bdl_replay(self, deals, filename):
        from PyQt6.QtWidgets import QDialog, QVBoxLayout, QHBoxLayout, QListWidget, QTextEdit, QPushButton, QLabel, QSplitter
        from PyQt6.QtCore import Qt

        dialog = QDialog(self)
        dialog.setWindowTitle(f"BDL Replay — {filename}")
        dialog.resize(900, 650)

        layout = QVBoxLayout(dialog)

        splitter = QSplitter(Qt.Orientation.Horizontal)

        list_widget = QListWidget()
        for i, deal in enumerate(deals):
            label = f"Deal {i+1}"
            if deal.contract:
                label += f" — {deal.contract}"
            if deal.commentary:
                label += " [+commentary]"
            list_widget.addItem(label)
        splitter.addWidget(list_widget)

        detail = QTextEdit()
        detail.setReadOnly(True)
        detail.setFontFamily("monospace")
        splitter.addWidget(detail)

        splitter.setSizes([250, 650])
        layout.addWidget(splitter)

        def show_deal(idx):
            if idx < 0 or idx >= len(deals):
                return
            deal = deals[idx]
            text = []
            text.append(f"{'='*50}")
            text.append(f"Deal {idx+1}")
            if deal.pavlicek_id:
                text.append(f"Pavlicek ID: {deal.pavlicek_id}")
            text.append(f"Dealer: {deal.dealer.name}    Vulnerability: {deal.vulnerability.name}")
            text.append("")

            for seat in [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]:
                hand = deal.hands.get(seat)
                if hand:
                    suits = []
                    for suit in [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]:
                        suit_cards = sorted([c for c in hand.cards if c.suit == suit],
                                            key=lambda c: c.rank, reverse=True)
                        symbol = {Suit.SPADES: '♠', Suit.HEARTS: '♥',
                                  Suit.DIAMONDS: '♦', Suit.CLUBS: '♣'}[suit]
                        suits.append(f"{symbol} {''.join(c.rank.to_char() for c in suit_cards)}")
                    text.append(f"  {seat.name:5s}: {' '.join(suits)}")

            text.append("")
            if deal.contract:
                text.append(f"Contract: {deal.contract}")
            if deal.tricks_made:
                text.append(f"Tricks made: {deal.tricks_made}")
            if deal.ns_score or deal.ew_score:
                text.append(f"Score: NS={deal.ns_score}  EW={deal.ew_score}")

            if deal.commentary:
                text.append("")
                text.append(f"{'─'*50}")
                text.append("CLAUDE ANALYSIS:")
                text.append(deal.commentary)

            detail.setPlainText("\n".join(text))

        list_widget.currentRowChanged.connect(show_deal)
        if deals:
            list_widget.setCurrentRow(0)

        btn_layout = QHBoxLayout()
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(dialog.accept)
        btn_layout.addStretch()
        btn_layout.addWidget(close_btn)
        layout.addLayout(btn_layout)

        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_configure_players(self):
        dialog = PlayerConfigDialog(self.controller.players, self)
        if dialog.exec():
            self.controller.players = dialog.get_players()

    def _on_configure_systems(self):
        try:
            prefs = get_config_manager().config.preferences
            current_system = getattr(
                self, '_current_bidding_system',
                prefs.native_bidding_system or 'SAYC')
        except Exception:
            current_system = getattr(self, '_current_bidding_system', 'SAYC')
        cur_ns, cur_ew = self._current_pair_systems()
        dialog = BiddingSystemDialog(self, cur_ns or current_system, ns_system=cur_ns, ew_system=cur_ew)
        if dialog.exec():
            new_system = dialog.get_system()
            self._current_bidding_system = new_system
            self._ns_bidding_system = dialog.get_ns_system()
            self._ew_bidding_system = dialog.get_ew_system()
            self._active_conventions = dialog.get_conventions()

            try:
                cm = get_config_manager()
                cm.config.preferences.native_bidding_system = new_system
                ns_sys = self._ns_bidding_system or new_system
                ew_sys = self._ew_bidding_system or new_system
                if ns_sys == ew_sys:
                    cm.config.preferences.ns_bidding_system = ""
                    cm.config.preferences.ew_bidding_system = ""
                else:
                    cm.config.preferences.ns_bidding_system = ns_sys
                    cm.config.preferences.ew_bidding_system = ew_sys
                cm.save_preferences()
            except Exception:
                pass
            self._refresh_active_system()

            self.status_label.setText(f"Setting bidding system: {new_system}...")
            QApplication.processEvents()

            if self.engine.set_bidding_system(new_system):
                ns_sys = self._ns_bidding_system
                ew_sys = self._ew_bidding_system
                if ns_sys == ew_sys:
                    self.status_label.setText(f"Bidding system: {new_system}")
                else:
                    self.status_label.setText(f"Systems: N/S={ns_sys}, E/W={ew_sys}")
            else:
                self.status_label.setText(f"Failed to set bidding system")

    def _on_preferences(self):
        dialog = PreferencesDialog(self)
        dialog.settings_applied.connect(self._refresh_suit_colors)
        if dialog.exec() == QDialog.DialogCode.Accepted:
            self._refresh_suit_colors()

    def _refresh_suit_colors(self):
        self.bidding_box.refresh_colors()
        if hasattr(self.table_view, 'refresh_colors'):
            self.table_view.refresh_colors()
        self.analysis_label.setVisible(self.config_manager.config.preferences.show_ben_bid_analysis)
        self._sync_explain_enabled()
        self._refresh_active_system()
        self._sync_keep_warm()
        self._apply_refprog_visibility()
        self._apply_bid_info_visibility()
        tv = getattr(self, "teaching_view", None)
        if tv is not None and hasattr(tv, "reload_carding_defaults"):
            tv.reload_carding_defaults()

    def _on_show_all_hands(self):
        for seat in Seat:
            self.table_view.set_hand_visible(seat, True)
        self._refresh_teaching_view()

    def _on_toggle_teaching_view(self, checked: bool):
        stack = getattr(self, 'table_stack', None)
        if stack is None:
            return
        self.teaching_btn.setText("Default view" if checked else "Analysis view")
        stack.setCurrentIndex(1 if checked else 0)
        if checked:
            self._refresh_teaching_view()
            self._teaching_timer.start()
        else:
            self._teaching_timer.stop()

    def _refresh_teaching_view(self):
        view = getattr(self, 'teaching_view', None)
        stack = getattr(self, 'table_stack', None)
        if view is None or stack is None or stack.currentIndex() != 1:
            return
        board = self.controller.board if getattr(self, 'controller', None) else None
        contract = getattr(board, 'contract', None) if board else None
        declarer = getattr(self.controller, 'declarer', None)
        dummy = getattr(self.controller, 'dummy', None)
        if declarer is None and contract is not None:
            declarer = contract.declarer
        if dummy is None and declarer is not None:
            dummy = declarer.partner()
        try:
            visible = self.table_view.face_up_seats()
        except Exception:
            visible = set()
        try:
            ns_sys = self._active_bidding_system('NS')
            ew_sys = self._active_bidding_system('EW')
        except Exception:
            ns_sys = ew_sys = None
        try:
            view.refresh(board=board, contract=contract, declarer=declarer,
                         dummy=dummy, visible_seats=visible,
                         ns_system=ns_sys, ew_system=ew_sys)
        except Exception as e:
            print(f"[teaching view] refresh failed: {e}", flush=True)

    def _embed_bid_info_panel(self):
        dock = getattr(self, "bid_info_dock", None)
        host = getattr(self, "table_view", None)
        if dock is None or host is None:
            return
        try:
            dock.setParent(host)
            dock.move(10, 10)
            dock.raise_()
        except Exception:
            pass
        self._place_bidding_overlays()

    def _place_bidding_overlays(self):
        host = getattr(self, 'table_view', None)
        if host is None:
            return
        try:
            ta = host.trick_area
            green = ta._green_rect.translated(ta.mapTo(host, QPoint(0, 0)))
            bottom = host.south_label.mapTo(host, QPoint(0, 0)).y() - 8
        except Exception:
            return
        if bottom < 200:
            bottom = host.height() - 10
        def dragged(panel):
            drag = getattr(panel, '_dragger', None)
            if drag is None:
                return False
            if drag.active:
                return True
            pos = drag.saved_pos(host)
            if pos is None:
                return False
            panel.move(drag._clamped(pos))
            panel.raise_()
            return True

        dock = getattr(self, 'bid_info_dock', None)
        if dock is not None and dock.parent() is host:
            width = max(320, min(440, green.left() - 24))
            dock.resize(width, max(260, bottom - 10))
            if not dragged(dock):
                dock.move(10, 10)
            dock.raise_()
        bb = getattr(self, 'bidding_box', None)
        if bb is not None and bb.parent() is host:
            hint = bb.sizeHint()
            bb.resize(hint)
            if dragged(bb):
                return
            x = host.width() - hint.width() - 10
            try:
                el = host.east_label
                east_right = el.mapTo(host, QPoint(0, 0)).x() + el.width()
            except Exception:
                east_right = green.right()
            if x < east_right + 10:
                x = min(green.right() + 14, x)
            y = green.center().y() - hint.height() // 2
            y = max(10, min(y, bottom - hint.height()))
            bb.setGeometry(x, y, hint.width(), hint.height())
            bb.raise_()

    def _bid_info_pref(self) -> bool:
        try:
            from backend.config import get_config_manager
            return bool(getattr(get_config_manager().config.preferences,
                                "show_bid_info_panel", True))
        except Exception:
            return True

    def _apply_bid_info_visibility(self):
        dock = getattr(self, "bid_info_dock", None)
        if dock is None:
            return
        want = self._bid_info_pref()
        act = getattr(self, "bid_info_action", None)
        if act is not None:
            act.setEnabled(want)
            want = want and act.isChecked()
        phase = getattr(getattr(self, "controller", None), "current_phase", None)
        if phase != 'bidding':
            want = False
        dock.setVisible(want)
        if want:
            dock.raise_()
        if want:
            self._place_bidding_overlays()

    def _on_toggle_bid_info(self, checked: bool):
        self._apply_bid_info_visibility()

    def _active_bidding_system(self, side: str = None):
        if not hasattr(self, '_cached_bidding_systems'):
            self._cached_bidding_systems = {}
        key = side or 'default'
        cached = self._cached_bidding_systems.get(key)
        if cached is not None:
            return cached
        try:
            from backend.bid_descriptions import system_for_prefs
            prefs = get_config_manager().config.preferences
            spec = system_for_prefs(prefs, side=side)
        except Exception:
            from backend.bidding_systems import get_system
            spec = get_system('SAYC')
        self._cached_bidding_systems[key] = spec
        return spec

    def _refresh_active_system(self):
        self._cached_bidding_systems = {}
        if getattr(self, 'bid_info_dock', None) is not None:
            self._refresh_bid_info_system_label()
            try:
                self._refresh_bid_history_descriptions()
            except Exception:
                pass
            self._update_available_bids()
        self._refresh_status_strip()

    @staticmethod
    def _format_system_summary(spec) -> str:
        if spec.strong_open_call == "1C":
            return (
                f"strong-club: 1♣ = {spec.strong_open_min_hcp}+ any shape; "
                f"1♦ = {spec.one_diamond_min_hcp}-"
                f"{spec.one_diamond_max_hcp} (catch-all); 1♥/1♠ = "
                f"{spec.precision_two_clubs_min_hcp}-"
                f"{spec.one_nt_max_hcp} with 5+ in the suit; "
                f"1NT = {spec.one_nt_min_hcp}-"
                f"{spec.one_nt_max_hcp} balanced; "
                f"2♣ = {spec.precision_two_clubs_min_hcp}-"
                f"{spec.precision_two_clubs_max_hcp} with 6+ clubs; "
                f"2♦ = Precision three-suiter "
                f"({spec.precision_two_diamonds_shape}); "
                f"2♥/2♠ = weak two; 1♣-1♦ = 0-7 negative; positive "
                f"responses 8+ HCP; RKC = {spec.rkc_variant}"
            )
        return (
            f"5-card majors; strong 1NT {spec.one_nt_min_hcp}-"
            f"{spec.one_nt_max_hcp} balanced; "
            f"2NT {spec.two_nt_min_hcp}-{spec.two_nt_max_hcp} balanced; "
            f"2♣ Stayman; Jacoby transfers; weak 2♦/2♥/2♠ "
            f"({spec.weak_two_min_hcp}-{spec.weak_two_max_hcp}); "
            f"strong 2♣ = {spec.strong_open_min_hcp}+ HCP; "
            f"2/1 ≥ {spec.two_over_one_min_hcp}; "
            f"Blackwood 4NT for aces; negative doubles through 2♠; "
            f"standard takeout doubles; RKC = {spec.rkc_variant}"
        )

    def _refresh_bid_info_system_label(self):
        lbl = getattr(self, 'bid_info_system_label', None)
        if lbl is None:
            return
        ns = self._active_bidding_system('NS')
        ew = self._active_bidding_system('EW')
        from backend.bidding_systems import display_name
        if ns.name == ew.name:
            lbl.setText(display_name(ns.name))
        else:
            lbl.setText(f"NS: {display_name(ns.name)}\nEW: {display_name(ew.name)}")

    def _get_bid_interpretation(self, bid: Bid, auction: List[Bid], bidder: Seat) -> tuple:
        try:
            from backend.bid_descriptions import describe_bid
            sys_ = self._active_bidding_system()
            dealer = (self.controller.board.dealer
                      if self.controller.board is not None
                      else Seat.NORTH)
            return describe_bid(bid, list(auction), bidder, dealer, sys_)
        except Exception:
            pass

        if bid.is_pass:
            if len(auction) == 0:
                return ("0-11", "", "No opening values", False)
            has_opening = any(not b.is_pass and not b.is_double and not b.is_redouble for b in auction)
            if has_opening:
                return ("0-5", "", "Weak, no bid", False)
            return ("0-11", "", "Pass", False)

        if bid.is_double:
            last_suit_bid = None
            for b in reversed(auction):
                if not b.is_pass and not b.is_double and not b.is_redouble:
                    last_suit_bid = b
                    break
            if last_suit_bid and len(auction) <= 3:
                return ("12+", "3+ other suits", "Takeout double", False)
            return ("10+", "", "Penalty/Cooperative", False)

        if bid.is_redouble:
            return ("10+", "", "Strength, redouble", False)

        level = bid.level
        suit = bid.suit

        if len(auction) == 0 or all(b.is_pass for b in auction):
            if level == 1:
                if suit == Suit.CLUBS:
                    return ("12-21", "♣ 3+", "1♣ opening, 3+ clubs", False)
                elif suit == Suit.DIAMONDS:
                    return ("12-21", "♦ 3+", "1♦ opening, 3+ diamonds", False)
                elif suit == Suit.HEARTS:
                    return ("12-21", "♥ 5+", "1♥ opening, 5+ hearts", False)
                elif suit == Suit.SPADES:
                    return ("12-21", "♠ 5+", "1♠ opening, 5+ spades", False)
                elif suit == Suit.NOTRUMP:
                    return ("15-17", "Balanced", "1NT opening, balanced", False)
            elif level == 2:
                if suit == Suit.CLUBS:
                    return ("22+", "Any", "Strong 2♣, game force", True)
                elif suit == Suit.NOTRUMP:
                    return ("20-21", "Balanced", "2NT opening", False)
                else:
                    sym = suit.symbol()
                    return ("5-10", f"{sym} 6+", f"Weak 2, 6+ {sym}", False)
            elif level == 3:
                sym = suit.symbol()
                return ("5-10", f"{sym} 7+", f"Preempt, 7+ {sym}", False)

        opening_bid = None
        for b in auction:
            if not b.is_pass and not b.is_double and not b.is_redouble:
                opening_bid = b
                break

        if opening_bid and opening_bid.level == 1:
            if level == 1 and suit != Suit.NOTRUMP:
                sym = suit.symbol()
                return ("6+", f"{sym} 4+", f"New suit, 4+ {sym}", False)
            elif level == 1 and suit == Suit.NOTRUMP:
                return ("6-10", "Balanced", "1NT response", False)
            elif level == 2:
                if suit == opening_bid.suit:
                    return ("6-10", f"{suit.symbol()} 3+", "Simple raise", False)
                elif suit == Suit.NOTRUMP:
                    return ("11-12", "Balanced", "Invitational", False)
                else:
                    sym = suit.symbol()
                    return ("10+", f"{sym} 4+", f"New suit, game force", False)
            elif level == 3:
                if suit == opening_bid.suit:
                    return ("10-12", f"{suit.symbol()} 4+", "Limit raise", False)

        if bid.level == 2 and bid.suit == Suit.CLUBS:
            for i, b in enumerate(auction):
                if b.level == 1 and b.suit == Suit.NOTRUMP:
                    return ("8+", "4+ major", "Stayman, asks for 4-card major", True)

        if bid.level == 2 and bid.suit in (Suit.DIAMONDS, Suit.HEARTS):
            for b in auction:
                if b.level == 1 and b.suit == Suit.NOTRUMP:
                    if bid.suit == Suit.DIAMONDS:
                        return ("0+", "♥ 5+", "Transfer to hearts", True)
                    elif bid.suit == Suit.HEARTS:
                        return ("0+", "♠ 5+", "Transfer to spades", True)

        sym = suit.symbol() if suit != Suit.NOTRUMP else "NT"
        if suit == Suit.NOTRUMP:
            pts = f"{10 + level * 3}-{12 + level * 3}"
            return (pts, "Balanced", f"{level}NT bid", False)
        else:
            pts = f"{8 + level * 2}+"
            length = "4+" if level <= 2 else "5+"
            return (pts, f"{sym} {length}", f"{level}{sym} bid", False)

    def _add_bid_to_info(self, seat: Seat, bid: Bid, points_est: str = "", help_text: str = ""):
        if not points_est and not help_text:
            auction_before = self.controller.board.auction[:-1] if self.controller.board else []
            points_est, suit_len, help_text, is_artificial = self._get_bid_interpretation(bid, auction_before, seat)
            if suit_len:
                points_est = f"{points_est}  {suit_len}"

        row_frame = QFrame()
        row_frame.setStyleSheet("background-color: #fff; border-bottom: 1px solid #ddd;")
        row_layout = QHBoxLayout(row_frame)
        row_layout.setContentsMargins(5, 3, 5, 3)
        row_layout.setSpacing(0)

        bid_text = f"{seat.to_char()}: {bid.symbol()}"
        bid_lbl = QLabel(bid_text)
        bid_lbl.setFont(QFont("Arial", 14))
        bid_lbl.setFixedWidth(100)
        if hasattr(bid, 'suit') and bid.suit is not None:
            from .styles import get_suit_color
            suit_names = {Suit.SPADES: 'spades', Suit.HEARTS: 'hearts',
                         Suit.DIAMONDS: 'diamonds', Suit.CLUBS: 'clubs'}
            color = get_suit_color(suit_names.get(bid.suit, 'spades'))
            bid_lbl.setStyleSheet(f"color: {color};")
        row_layout.addWidget(bid_lbl)

        pts_lbl = QLabel(points_est if points_est else "-")
        pts_lbl.setFont(QFont("Arial", 14))
        pts_lbl.setFixedWidth(100)
        row_layout.addWidget(pts_lbl)

        help_lbl = QLabel(help_text if help_text else "-")
        help_lbl.setFont(QFont("Arial", 14))
        help_lbl.setWordWrap(True)
        row_layout.addWidget(help_lbl, stretch=1)

        self.bid_history_layout.insertWidget(self.bid_history_layout.count() - 1, row_frame)

    def _update_available_bids(self):
        while self.available_bids_layout.count():
            item = self.available_bids_layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()

        if not self.controller.board:
            lbl = QLabel("-")
            lbl.setFont(QFont("Arial", 10))
            self.available_bids_layout.addWidget(lbl)
            return

        if self.controller.current_phase != 'bidding':
            lbl = QLabel("Bidding complete")
            lbl.setFont(QFont("Arial", 10))
            self.available_bids_layout.addWidget(lbl)
            return

        auction = self.controller.board.auction
        try:
            next_seat = self.controller.board.get_current_bidder()
        except Exception:
            next_seat = Seat.SOUTH
        if getattr(self, 'avail_label', None) is not None:
            self.avail_label.setText(f"Available bids for {next_seat.name.title()}:")
        min_level = 0
        min_suit_idx = -1
        suit_order = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]

        can_double = False
        can_redouble = False
        last_non_pass = None
        passes_after_last = 0

        for bid in reversed(auction):
            if bid.is_pass:
                passes_after_last += 1
            elif bid.is_double:
                can_redouble = passes_after_last in (0, 2)
                break
            elif bid.is_redouble:
                break
            else:
                last_non_pass = bid
                can_double = passes_after_last in (0, 2)
                break

        for bid in auction:
            if not bid.is_pass and not bid.is_double and not bid.is_redouble:
                min_level = bid.level
                min_suit_idx = suit_order.index(bid.suit)

        available_bids = []

        pts, suit_len, help_txt, _ = self._get_bid_interpretation(Bid.make_pass(), auction, next_seat)
        available_bids.append(("Pass", pts, help_txt))

        if can_double:
            pts, suit_len, help_txt, _ = self._get_bid_interpretation(Bid.make_double(), auction, next_seat)
            available_bids.append(("X", pts, help_txt))

        if can_redouble:
            pts, suit_len, help_txt, _ = self._get_bid_interpretation(Bid.make_redouble(), auction, next_seat)
            available_bids.append(("XX", pts, help_txt))

        count = 0
        for level in range(1, 8):
            for suit in suit_order:
                suit_idx = suit_order.index(suit)
                if level > min_level or (level == min_level and suit_idx > min_suit_idx):
                    bid = Bid(level=level, suit=suit)
                    pts, suit_len, help_txt, is_art = self._get_bid_interpretation(bid, auction, next_seat)
                    bid_str = bid.symbol()
                    if suit_len == "Balanced":
                        suit_len = "bal."
                    display_pts = f"{pts}  {suit_len}" if suit_len else pts
                    if is_art:
                        help_txt = f"[Art] {help_txt}"
                    available_bids.append((bid_str, display_pts, help_txt))
                    count += 1
                    if count >= 12:
                        break
            if count >= 12:
                break

        for bid_str, pts, help_txt in available_bids:
            row = QHBoxLayout()
            row.setSpacing(5)
            row.setContentsMargins(2, 1, 2, 1)

            bid_lbl = QLabel(bid_str)
            bid_lbl.setFont(QFont("Arial", 14, QFont.Weight.Bold))
            bid_lbl.setFixedWidth(48)
            from .styles import get_suit_color
            if '♠' in bid_str:
                bid_lbl.setStyleSheet(f"color: {get_suit_color('spades')};")
            elif '♥' in bid_str:
                bid_lbl.setStyleSheet(f"color: {get_suit_color('hearts')};")
            elif '♦' in bid_str:
                bid_lbl.setStyleSheet(f"color: {get_suit_color('diamonds')};")
            elif '♣' in bid_str:
                bid_lbl.setStyleSheet(f"color: {get_suit_color('clubs')};")
            row.addWidget(bid_lbl)

            pts_lbl = QLabel(pts)
            pts_lbl.setFont(QFont("Arial", 13))
            pts_lbl.setFixedWidth(110)
            row.addWidget(pts_lbl)

            help_lbl = QLabel(help_txt)
            help_lbl.setFont(QFont("Arial", 13))
            help_lbl.setWordWrap(True)
            row.addWidget(help_lbl, stretch=1)

            row_widget = QWidget()
            row_widget.setLayout(row)
            self.available_bids_layout.addWidget(row_widget)
        self.available_bids_layout.addStretch()

    def _clear_bid_info(self):
        while self.bid_history_layout.count() > 1:
            item = self.bid_history_layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()
        while self.available_bids_layout.count():
            item = self.available_bids_layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()

    def _refresh_bid_history_descriptions(self):
        if self.controller.board is None:
            return
        while self.bid_history_layout.count() > 1:
            item = self.bid_history_layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()
        auction = list(self.controller.board.auction)
        dealer = self.controller.board.dealer
        bidder = dealer
        for b in auction:
            self._add_bid_to_info(bidder, b, "", "")
            bidder = bidder.next()

    def _on_view_rubber(self):
        if not hasattr(self, 'rubber_score') or self.rubber_score is None:
            from backend.scoring import RubberScore
            self.rubber_score = RubberScore()
        existing = getattr(self, '_rubber_dialog', None)
        try:
            still_visible = (existing is not None
                             and existing.isVisible())
        except RuntimeError:
            still_visible = False
            existing = None
        if not still_visible:
            from .dialogs.minibridge_dialog import RubberScoringDialog
            existing = RubberScoringDialog(
                self.rubber_score, parent=self)
            existing.setModal(False)
            self._rubber_dialog = existing
        else:
            existing.set_rubber(self.rubber_score)
        existing.show()
        existing.raise_()
        existing.activateWindow()

    def _on_restore_score_table(self):
        from PyQt6.QtWidgets import QFileDialog, QMessageBox
        from pathlib import Path
        default_dir = (Path(__file__).parent.parent
                       / "DATA" / "RUBBERS")
        if not default_dir.exists():
            default_dir = Path.home()
        filename, _ = QFileDialog.getOpenFileName(
            self, "Restore score table",
            str(default_dir),
            "Rubber scorecard (*.json);;All files (*)",
        )
        if not filename:
            return
        try:
            from backend.scoring import RubberScore
            self.rubber_score = RubberScore.load(filename)
        except Exception as ex:
            QMessageBox.warning(
                self, "Restore failed",
                f"Could not load score table:\n{ex}")
            return
        self._on_view_rubber()

    def _on_show_scores(self):
        if self.teams_match is not None:
            self._scores_dialog = TeamsScoreDialog(self.teams_match, self)
            self._scores_dialog.contract_clicked.connect(self._on_replay_board)
        else:
            self._scores_dialog = ScoringTableDialog(self.scoring_table, self)
        self._scores_dialog.show()
        self._scores_dialog.raise_()

    def _on_dd_analysis(self):
        if not self.controller.board:
            self.status_label.setText("No deal loaded - press Ctrl+N for new deal")
            return

        board = self.controller.board
        missing_hands = []
        for seat_char in ['N', 'E', 'S', 'W']:
            from backend.models import Seat
            seat = Seat.from_char(seat_char)
            if seat not in board.hands or not board.hands[seat].cards:
                missing_hands.append(seat_char)

        if missing_hands:
            self.status_label.setText(f"DD analysis requires all hands (missing: {', '.join(missing_hands)})")
            return

        self.status_label.setText("Running double dummy analysis...")
        QApplication.processEvents()

        try:
            results = self.engine.analyze_double_dummy(board)

            if results:
                panel_text = "Double Dummy\nAnalysis:\n\n"
                panel_text += "    NT  S  H  D  C\n"
                for seat in ['N', 'E', 'S', 'W']:
                    panel_text += f"{seat}:  "
                    for strain in ['NT', 'S', 'H', 'D', 'C']:
                        tricks = results.get(seat, {}).get(strain, '-')
                        panel_text += f"{tricks:>2} "
                    panel_text += "\n"

                self.analysis_label.setText(panel_text)
                self.status_label.setText("Double dummy analysis complete")

                from PyQt6.QtWidgets import QDialog, QVBoxLayout, QTableWidget, QTableWidgetItem, QDialogButtonBox
                from PyQt6.QtCore import Qt
                from .dialogs.dialog_style import apply_dialog_style

                dialog = QDialog(self)
                dialog.setWindowTitle("Double Dummy Analysis")
                dialog.setMinimumWidth(350)
                apply_dialog_style(dialog)

                layout = QVBoxLayout(dialog)

                table = QTableWidget(4, 5)
                table.setHorizontalHeaderLabels(['NT', '♠', '♥', '♦', '♣'])
                table.setVerticalHeaderLabels(['North', 'East', 'South', 'West'])
                table.setStyleSheet("""
                    QTableWidget {
                        background-color: #ffffff;
                        color: #000000;
                        gridline-color: #c0c0c0;
                        font-size: 14px;
                    }
                    QTableWidget::item {
                        padding: 8px;
                        text-align: center;
                    }
                    QHeaderView::section {
                        background-color: #e0e0e0;
                        color: #000000;
                        padding: 6px;
                        font-weight: bold;
                        border: 1px solid #c0c0c0;
                    }
                """)

                seat_list = ['N', 'E', 'S', 'W']
                strain_list = ['NT', 'S', 'H', 'D', 'C']
                for row, seat in enumerate(seat_list):
                    for col, strain in enumerate(strain_list):
                        tricks = results.get(seat, {}).get(strain, '-')
                        item = QTableWidgetItem(str(tricks))
                        item.setTextAlignment(Qt.AlignmentFlag.AlignCenter)
                        table.setItem(row, col, item)

                table.resizeColumnsToContents()
                table.resizeRowsToContents()
                layout.addWidget(table)

                buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok)
                buttons.accepted.connect(dialog.accept)
                buttons.setStyleSheet("QPushButton { background-color: #e0e0e0; color: #000000; padding: 6px 20px; }")
                layout.addWidget(buttons)

                from .dialogs.dialog_style import show_modeless
                show_modeless(dialog)
            else:
                self.status_label.setText("DD analysis returned no results - check engine")
        except Exception as e:
            self.status_label.setText(f"DD analysis error: {str(e)[:50]}")
            import traceback
            traceback.print_exc()

    def _on_simulation(self):
        if not self.controller.board:
            QMessageBox.warning(self, "No Board",
                              "Please start a new deal first.")
            return

        if self.controller.current_phase != 'bidding':
            QMessageBox.warning(self, "Not Bidding",
                              "Simulation is only available during bidding.")
            return

        dialog = SimulationDialog(
            self.engine, self.controller.board,
            self.controller.current_seat, self
        )
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_refprog_simulation(self):
        if not self.controller.board:
            QMessageBox.warning(self, "No Board",
                                "Please start a new deal first.")
            return
        if self.controller.current_phase != 'bidding':
            QMessageBox.warning(
                self, "Not Bidding",
                "Simulation is only available during bidding.")
            return
        seat = self.controller.current_seat or self.controller.board.dealer
        dialog = RefProgSimulationDialog(
            self.engine, self.controller.board, seat, self)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _maybe_popup_slam_simulation(self):
        if not getattr(self, '_slam_popup_enabled', True):
            return
        board = self.controller.board
        if board is None:
            return
        shown_id = getattr(self, '_slam_popup_shown_for_board', None)
        if shown_id == id(board):
            return
        try:
            from backend.slam_opportunity import has_slam_opportunity
        except Exception:
            return
        seat = self.controller.current_seat
        if seat is None:
            return
        try:
            if not has_slam_opportunity(board, seat):
                return
        except Exception:
            return
        self._slam_popup_shown_for_board = id(board)
        try:
            dialog = RefProgSimulationDialog(
                self.engine, board, seat, self)
            from .dialogs.dialog_style import show_modeless
            show_modeless(dialog)
        except Exception as e:
            print(f"[refprog sim popup] failed: {e}", flush=True)

    def _on_show_imp_table(self):
        self._imp_dialog = IMPTableDialog(self)
        self._show_detached(self._imp_dialog)

    def _on_show_probabilities(self):
        self._prob_dialog = ProbabilitiesDialog(self)
        self._show_detached(self._prob_dialog)

    def _on_show_scoring_reference(self):
        self._scoring_ref_dialog = ScoringReferenceDialog(self)
        self._show_detached(self._scoring_ref_dialog)

    def _show_detached(self, dialog):
        from .dialogs.dialog_style import make_detachable
        make_detachable(dialog)
        dialog.show()
        dialog.raise_()

    def _on_about(self):
        msg = QMessageBox(self)
        msg.setWindowTitle("About BridgeIQ")
        msg.setIcon(QMessageBox.Icon.Information)
        msg.setTextFormat(Qt.TextFormat.RichText)
        msg.setText(
            "<h2 style='margin:0'>BridgeIQ</h2>"
            "<p>A bridge playing and analysis application "
            "powered by the BridgeIQ engine.</p>"
            "<p>Classic desktop Bridge interface.</p>"
            "<p><b>Engine:</b> biq (native, rule-based)<br>"
            "<b>UI:</b> PyQt6</p>"
        )
        msg.setStandardButtons(QMessageBox.StandardButton.Ok)
        msg.setStyleSheet(
            "QMessageBox { background-color: #f0f0f0; }"
            "QMessageBox QLabel { color: #000; background-color: transparent;"
            " font-size: 14px; min-width: 380px; padding: 4px; }"
            "QMessageBox QPushButton { background-color: #e0e0e0;"
            " color: #000; border: 1px solid #999; padding: 6px 18px;"
            " border-radius: 3px; min-width: 80px; }"
            "QMessageBox QPushButton:hover { background-color: #d0d0d0; }"
        )
        msg.exec()

    def _on_start_server(self):
        if self.network_controller.is_active:
            from .dialogs.dialog_style import styled_warning
            styled_warning(
                self, "Already Connected",
                "You are already in a network game. Disconnect first."
            )
            return

        self.open_lobby("host")

    def _open_host_lobby(self, settings: dict):
        from sgwplay.discovery import addresses
        ip_addresses = [(ip, what) for ip, what in addresses() if what in ("Tailscale", "LAN")]

        self._lobby_dialog = NetworkLobbyDialog(
            host_name=settings['name'],
            host_seat=settings['seat'],
            port=settings['port'],
            ip_addresses=ip_addresses,
            parent=self,
        )
        self._lobby_dialog.start_game_requested.connect(self._on_lobby_start_clicked)
        self._lobby_dialog.rejected.connect(self._on_lobby_cancelled)
        self._lobby_dialog.update_seat_map(self.network_controller.current_seat_map())
        self._lobby_dialog.show()

    def _on_lobby_start_clicked(self):
        self._lobby_dialog = None
        self.network_controller.start_game()
        QTimer.singleShot(200, self._start_network_game)

    def _on_lobby_cancelled(self):
        self._lobby_dialog = None
        if self.network_controller.is_active:
            self.network_controller.disconnect()
        self.status_label.setText("Lobby cancelled. Server stopped.")

    def _on_connect_server(self):
        if self.network_controller.is_active:
            from .dialogs.dialog_style import styled_warning
            styled_warning(
                self, "Already Connected",
                "You are already in a network game. Disconnect first."
            )
            return

        self.open_lobby("join")

    def _do_connect_to_server(self, host: str, port: int, name: str):
        pw = self._connect_dialog.password_edit.text() if getattr(self, "_connect_dialog", None) else ""
        self.network_controller.connect_to_server(host, port, name,
                                                   requested_seat="", password=pw)

    def _on_lobby_seat_clicked(self, seat: Seat):
        self.network_controller.request_seat(seat.to_char())

    def _on_network_disconnect(self):
        if self.network_controller.is_active:
            self._leaving_network = True
            QTimer.singleShot(3000, lambda: setattr(self, "_leaving_network", False))
            self.network_controller.disconnect()
            self.disconnect_action.setEnabled(False)
            self.status_label.setText("Disconnected from network game")
            self._configure_single_player()
            self._refresh_refprog_ingest_action_state()

    def _on_network_connected(self, mode: str, my_seat: str, partner_seat: str, client_role: str):
        self.disconnect_action.setEnabled(True)
        self._refresh_refprog_ingest_action_state()

        seat = Seat.from_char(my_seat)
        partner = Seat.from_char(partner_seat)

        self._user_seat = seat

        connect = getattr(self, '_connect_dialog', None)
        if mode == "client" and connect is not None:
            connect.enter_lobby(seat)

        self.table_view.set_local_seat(seat)

        self._configure_network_players()

        role_desc = "partner" if client_role == "partner" else "opponent"
        if mode == "server":
            status = f"Hosting game. You play {my_seat}/{partner_seat}. Waiting for {role_desc} to connect..."
        else:
            status = f"Connected as {role_desc}! You play {my_seat}/{partner_seat}. Ready to play!"

        self.status_label.setText(status)

        mode_str = "Host" if mode == "server" else f"Guest ({role_desc})"
        self.setWindowTitle(f"BridgeIQ - LAN Game ({mode_str}: {my_seat}/{partner_seat})")

    def _on_network_client_joined(self, client_name: str, client_role: str):
        role_desc = "as your partner" if client_role == "partner" else "as your opponent"
        self.status_label.setText(
            f"'{client_name}' has joined {role_desc}!"
        )
        self._configure_network_players()

        if getattr(self, '_lobby_dialog', None) is not None:
            return

        already_in_progress = (
            self.controller.board is not None
            and self.controller.current_phase in ('bidding', 'play', 'waiting_next')
        )
        if already_in_progress:
            self.network_controller.broadcast_deal(self.controller.board)
            if (self.controller.dummy is not None
                    and self.controller.current_phase != 'bidding'):
                dummy_hand = self.controller.board.hands.get(self.controller.dummy)
                if dummy_hand is not None and dummy_hand.cards:
                    self.network_controller.broadcast_dummy_reveal(
                        self.controller.dummy, dummy_hand)
        else:
            QTimer.singleShot(500, self._start_network_game)

    def _on_network_seat_map(self, seats: dict):
        lobby = getattr(self, '_lobby_dialog', None)
        if lobby is not None:
            lobby.update_seat_map(seats)
        connect = getattr(self, '_connect_dialog', None)
        if connect is not None:
            my_seat = self.network_controller.my_seat
            connect.update_seat_map(
                seats,
                host_seat=self.network_controller.host_seat_char(),
                my_seat=my_seat,
            )
            if connect._stack.currentIndex() == 0:
                connect.set_connecting(False)
                connect.enter_lobby(my_seat)

    def _on_network_seat_rejected(self, reason: str):
        connect = getattr(self, '_connect_dialog', None)
        if connect is not None:
            connect.show_seat_taken_error(reason)
            connect.show_lobby_status("Pick another seat.")

    def _on_network_game_starting(self):
        connect = getattr(self, '_connect_dialog', None)
        if connect is not None:
            try:
                connect.accept()
            except Exception:
                pass
            self._connect_dialog = None

    def _on_network_server_started(self, port: int):
        self.disconnect_action.setEnabled(True)
        self._refresh_refprog_ingest_action_state()

    def _on_network_disconnected(self, reason: str):
        from .dialogs.dialog_style import styled_info

        if getattr(self, "_leaving_network", False):
            return
        if self.network_controller.is_server:
            self._configure_network_players()
            self.status_label.setText(
                f"Guest disconnected ({reason}); BridgeIQ now controls the freed seat."
            )
            if self.controller.current_phase in ('bidding', 'play', 'waiting_next'):
                self._advance_game()
            return

        if self.sgw_retry_host(reason):
            return
        self._host_lost_offline(reason)

    def _host_lost_offline(self, reason: str):
        from .dialogs.dialog_style import styled_info
        my_seat = self._user_seat
        if my_seat is None:
            my_seat = self.network_controller.my_seat
        if my_seat is None:
            my_seat = Seat.SOUTH
        self.disconnect_action.setEnabled(False)
        styled_info(
            self, "Host Disconnected",
            f"Lost connection to the host ({reason}). "
            f"biq will take over the other three seats so you can finish the hand."
        )
        try:
            self.network_controller.disconnect()
        except Exception:
            pass
        for seat in Seat:
            if seat == my_seat:
                self.controller.players[seat].player_type = PlayerType.HUMAN
            else:
                self.controller.players[seat].player_type = PlayerType.COMPUTER
        self.table_view.set_local_seat(my_seat)
        self.setWindowTitle(f"BridgeIQ (offline — {my_seat.to_char()})")
        self.status_label.setText(
            f"Host disconnected; you are now playing offline as {my_seat.to_char()}."
        )
        self.next_card_btn.setEnabled(False)
        self.bidding_box.set_enabled(False)
        if self.controller.current_phase in ('bidding', 'play', 'waiting_next'):
            self._advance_game()
        self._refresh_hint_button_state()

    def _on_network_deal_received(self, board: BoardState):
        self.controller.board = board
        self.controller.current_phase = 'bidding'
        self.controller.current_seat = board.dealer
        self._refresh_status_strip()

        try:
            my_seat = self.network_controller.my_seat
            print(f"[net deal] my_seat={my_seat.to_char() if my_seat is not None else None}, "
                  f"dealer={board.dealer.to_char()}, "
                  f"table_view._local_seat={self.table_view._local_seat.to_char()}, "
                  f"rotation_quarters={self.table_view._rotation_quarters}",
                  flush=True)
            for s in Seat:
                hand = board.hands.get(s)
                n = len(hand.cards) if hand else 0
                print(f"  hand[{s.to_char()}]: {n} cards", flush=True)
        except Exception as ex:
            print(f"[net deal] diagnostic failed: {ex}", flush=True)

        try:
            ms = self.network_controller.my_seat
            if ms is not None and self.table_view._local_seat != ms:
                print(f"[net deal] late set_local_seat({ms.to_char()})", flush=True)
                self.table_view.set_local_seat(ms)
        except Exception:
            pass

        self.original_hands = {}
        for seat, hand in board.hands.items():
            if hand.cards:
                self.original_hands[seat] = Hand(cards=list(hand.cards))

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.right_panel.setVisible(True)
        self._clear_bid_info()
        self._update_available_bids()
        self._update_window_title()

        for seat in Seat:
            visible = self.network_controller.is_my_seat(seat)
            self.table_view.set_hand_visible(seat, visible)

        if self.bid_info_action.isChecked():
            self._apply_bid_info_visibility()

        self._set_toolbar_mode('ingame')
        self._advance_game()

    def _on_network_remote_bid(self, seat_char: str, bid: Bid):
        seat = Seat.from_char(seat_char)

        self.controller.board.auction.append(bid)
        self.bidding_box.add_bid(bid)
        self.table_view.update_auction(self.controller.board.auction, self.controller.board.dealer)
        self._add_bid_to_info(seat, bid, "", "")

        if self.controller.board.is_auction_complete():
            if self.controller.board.is_passed_out():
                self.controller.current_phase = 'finished'
            else:
                self.controller._setup_play()
        else:
            self.controller.current_seat = self.controller.current_seat.next()

        self._advance_game()

    def _on_network_remote_card(self, seat_char: str, card: Card):
        seat = Seat.from_char(seat_char)

        if self.controller.board is not None:
            self.controller.current_seat = seat

        self.table_view.play_card_to_trick(seat, card)
        self.controller.play_card(card)
        self._advance_game()

    def _on_network_dummy_revealed(self, dummy_seat: Seat, dummy_hand: Hand):
        try:
            n_cards = len(dummy_hand.cards) if dummy_hand else 0
            tv_decl = self.table_view.declarer
            print(
                f"[guest dummy_reveal] dummy_seat={dummy_seat.to_char()} "
                f"cards={n_cards} controller.dummy={self.controller.dummy} "
                f"table_view.declarer={tv_decl} "
                f"phase={self.controller.current_phase}",
                flush=True,
            )
        except Exception:
            pass
        self.controller.board.hands[dummy_seat] = dummy_hand
        self.table_view.set_hand_visible(dummy_seat, True)
        try:
            ds = self.table_view._display_seat(dummy_seat)
            w = self.table_view.hand_widgets[ds]
            print(
                f"[guest dummy_reveal] widget at physical {ds}: "
                f"visible={w.isVisible()} "
                f"hand_cards={len(w.hand.cards) if getattr(w, 'hand', None) else 0} "
                f"size={w.size().width()}x{w.size().height()}",
                flush=True,
            )
        except Exception as ex:
            print(f"[guest dummy_reveal] post-set diag failed: {ex}", flush=True)

    def _on_network_closed_room_ingested(self, run):
        try:
            self._attach_closed_room_run(run)
            self.status_label.setText(
                f"Closed room received from host (board {run.board_number})."
            )
        except Exception as e:
            print(f"[net closed_room_ingested] error: {e}", flush=True)

    def _on_network_error(self, error: str):
        from .dialogs.dialog_style import styled_warning
        if getattr(self, "_sgw_retry", None) is not None:
            return
        styled_warning(self, "Network Error", error)
        if hasattr(self, '_connect_dialog') and self._connect_dialog:
            self._connect_dialog.show_error(error)

    def _on_network_trick_clear(self):
        self.table_view.clear_trick()
        self.next_card_btn.setEnabled(False)

        if self.controller.current_phase == 'waiting_next':
            self.controller.advance_to_next_trick()
            self._advance_game()

    def _configure_network_players(self):
        for seat in Seat:
            player_type = self.network_controller.get_player_type_for_seat(seat)
            self.controller.players[seat].player_type = player_type
        self._push_seat_types_to_table()
        self._refresh_status_strip()

    def _configure_single_player(self):
        for seat in Seat:
            if seat == Seat.SOUTH:
                self.controller.players[seat].player_type = PlayerType.HUMAN
            else:
                self.controller.players[seat].player_type = PlayerType.COMPUTER
        self._user_seat = Seat.SOUTH
        self.table_view.set_local_seat(Seat.SOUTH)
        self._push_seat_types_to_table()
        self._refresh_status_strip()

    def _start_network_game(self):
        if not self.network_controller.is_server:
            return
        self.sgw_you_card_once()

        if not self.engine.is_ready:
            QMessageBox.warning(self, "Engine Not Ready",
                              "The bridge engine is not yet initialized.")
            return

        board = self.controller.new_deal()

        self.original_hands = {}
        for seat, hand in board.hands.items():
            self.original_hands[seat] = Hand(cards=list(hand.cards))

        self.network_controller.broadcast_deal(board)

        self.table_view.set_board(board)
        self.bidding_box.clear()
        self.bidding_box.set_auction([], board.dealer)
        self.bidding_box.setVisible(True)
        self.right_panel.setVisible(True)
        self._clear_bid_info()
        self._update_available_bids()
        self._update_window_title()

        for seat in Seat:
            visible = self.network_controller.is_my_seat(seat)
            self.table_view.set_hand_visible(seat, visible)

        if self.bid_info_action.isChecked():
            self._apply_bid_info_visibility()

        self._set_toolbar_mode('ingame')
        self.status_label.setText(f"Board {board.board_number}: {board.dealer.to_char()} deals")
        self._refresh_status_strip()
        self._advance_game()

    def _is_waiting_for_remote(self) -> bool:
        if not self.network_controller.is_active:
            return False

        current_seat = self.controller.current_seat
        if current_seat is None:
            return False

        return not self.network_controller.is_my_seat(current_seat)

    def _on_auto_play_toggle(self, checked: bool):
        if not checked:
            return
        phase = self.controller.current_phase
        if phase == 'waiting_next':
            self._on_next_card()
        elif phase not in ('idle', 'finished', None):
            self._advance_game()

    def _is_local_user_turn(self) -> bool:
        seat = self.controller.current_seat
        if seat is None:
            return False
        if self.network_controller.is_active:
            phase = self.controller.current_phase
            if phase == 'play':
                dummy = self.controller.dummy
                declarer = self.controller.declarer
                actual = declarer if (dummy is not None and seat == dummy
                                      and declarer is not None) else seat
                return self.network_controller.is_my_seat(actual)
            return self.network_controller.is_my_seat(seat)
        return self.controller.is_human_turn()

    def _on_hint(self):
        board = self.controller.board
        seat = self.controller.current_seat
        phase = self.controller.current_phase
        if board is None or seat is None or phase not in ('bidding', 'play'):
            return
        if not self._is_local_user_turn():
            self.status_label.setText(
                "Hint is only available when it's your turn."
            )
            return

        engine_text = ""
        try:
            if phase == 'play':
                hand = board.hands.get(seat)
                if hand and hand.cards:
                    trick_cards = board.current_trick.cards if board.current_trick else []
                    card, reason = self._biq_card_choice(board, seat, trick_cards)
                    if card is not None:
                        engine_text = f"biq suggests: play {card.to_str()}"
                        if reason:
                            engine_text += f"\nWhy: {reason}"
        except Exception as e:
            engine_text = f"(BEN engine error: {e!r})"

        system_preamble = ""
        try:
            ns_spec = self._active_bidding_system('NS')
            ew_spec = self._active_bidding_system('EW')
            if ns_spec.name == ew_spec.name:
                desc = ns_spec.description or ns_spec.name
                system_preamble = (
                    f"Bidding system: {ns_spec.name} — {desc}"
                )
            else:
                ns_d = ns_spec.description or ns_spec.name
                ew_d = ew_spec.description or ew_spec.name
                system_preamble = (
                    f"Bidding systems — NS: {ns_spec.name} ({ns_d}); "
                    f"EW: {ew_spec.name} ({ew_d})"
                )
        except Exception:
            pass

        state_text = self._build_hint_state_text(board, seat, phase)
        try:
            hint_facts = self._hint_facts(board, seat, phase)
        except Exception as e:
            print(f"[hint] facts failed: {e!r}", flush=True)
            hint_facts = {'legal': [], 'biq': '', 'biq_reason': '', 'meanings': []}
        if phase == 'bidding' and hint_facts['biq']:
            from backend import ai_analysis as _ai
            engine_text = f"biq suggests: bid {_ai._sym_call(hint_facts['biq'])}"
            if hint_facts['biq_reason']:
                engine_text += f"\nWhy: {hint_facts['biq_reason']}"
        prompt = self._build_hint_prompt(phase, seat, state_text, engine_text, hint_facts)

        preamble_parts = [p for p in (system_preamble, engine_text) if p]
        preamble_text = ("\n\n".join(preamble_parts) + "\n\n"
                         if preamble_parts else "")
        import hashlib as _hashlib
        hint_cache_key = (
            "hint:"
            + _hashlib.sha1(prompt.encode('utf-8')).hexdigest()
        )

        note, plan_text, topics = "", "", []
        try:
            from . import coach_notes
            from . import whole_deal_plan as wdp_mod
            ns_spec = self._active_bidding_system('NS')
            ew_spec = self._active_bidding_system('EW')
            visible = set(self.table_view.face_up_seats())
            note, topics = coach_notes.coaching_context(
                board, seat, phase, ns_spec, ew_spec, visible)
            if phase == 'play' and coach_notes.is_play_start(board):
                declarer = board.contract.declarer if board.contract else None
                dummy = declarer.partner() if declarer is not None else None
                plan = wdp_mod.whole_deal_plan(
                    board, seat, declarer, dummy, board.contract, visible)
                plan_text = wdp_mod.render_whole_deal_plan(plan)
        except Exception as e:
            note = note or f"(coach note unavailable: {e!r})"

        engine_line = ""
        if phase == 'play' and engine_text:
            engine_line = engine_text.splitlines()[0]

        self._record_advice(note, plan_text)

        def _ask_claude():
            grounded = prompt
            try:
                from . import coach_notes
                passages = coach_notes.book_passages(topics, limit=3)
                if passages:
                    blocks = "\n\n".join(
                        f"[{p['book']}]\n{p['text']}" for p in passages)
                    grounded = prompt.replace(
                        "FACTS FOR",
                        "BOOK CONTEXT (excerpts from the player's bridge library; "
                        "use as grounding, do not quote verbatim):\n"
                        + blocks + "\n\nFACTS FOR", 1)
            except Exception:
                grounded = prompt
            from backend import ai_analysis as ai
            if not hint_facts['legal']:
                self._show_plain_dialog("Hint", "No legal calls or cards are known here, so the local model "
                                        "has nothing to choose between.", error=True)
                return
            biq_choice = hint_facts['biq']
            self._run_ai_with_dialog(
                prompt=grounded,
                title=f"AI hint — {'bidding' if phase == 'bidding' else 'card play'}",
                wait_label=f"The local model is thinking about your {'bid' if phase == 'bidding' else 'card'}...",
                schema=ai.hint_schema(phase, hint_facts['legal']),
                render=lambda ans: ai.render_hint(ans, phase, biq_choice),
                check=lambda ans: ai.hint_check(ans, biq_choice),
                system=ai.SYSTEM_PROMPT,
                preamble=preamble_text,
                bdl_text=state_text,
                cache_key=hint_cache_key,
            )

        self._show_coach_dialog(note, plan_text, phase, _ask_claude,
                                next_card=engine_line)

    def _record_advice(self, note: str, plan_text: str = ""):
        parts = [p for p in (note, plan_text) if p and not p.startswith("(")]
        if not parts:
            return
        text = "\n".join(parts)
        if not hasattr(self, '_recorded_advice'):
            self._recorded_advice = set()
        key = hash(text)
        if key in self._recorded_advice:
            return
        self._recorded_advice.add(key)
        try:
            self.game_logger._append_commentary_to_bdl("Coach — " + text)
        except Exception:
            pass
        try:
            self.scoring_table.record_comment("Coach — " + text)
        except Exception:
            pass

    def _show_coach_dialog(self, note: str, plan_text: str, phase: str,
                           ask_claude_cb, next_card: str = ""):
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QLabel, QPushButton,
                                      QScrollArea, QWidget, QHBoxLayout)
        from PyQt6.QtGui import QFont

        dlg = QDialog(self)
        dlg.setWindowTitle(
            f"Hint — {'bidding' if phase == 'bidding' else 'card play'}")
        dlg.setMinimumWidth(560)
        dlg.setStyleSheet("background-color: #e8e8f0; color: #000;")
        lay = QVBoxLayout(dlg)

        hdr = QLabel("Coaching note")
        hdr.setFont(QFont("Arial", 11, QFont.Weight.Bold))
        lay.addWidget(hdr)
        note_lbl = QLabel(note or "No specific note for this situation.")
        note_lbl.setWordWrap(True)
        note_lbl.setFont(QFont("Arial", 12))
        lay.addWidget(note_lbl)

        if next_card:
            card_lbl = QLabel("▶ " + next_card)
            card_lbl.setWordWrap(True)
            card_lbl.setFont(QFont("Arial", 12, QFont.Weight.Bold))
            card_lbl.setStyleSheet("color:#1a5e1a;")
            lay.addWidget(card_lbl)

        if plan_text:
            ph = QLabel("Whole-deal plan")
            ph.setFont(QFont("Arial", 11, QFont.Weight.Bold))
            lay.addWidget(ph)
            plan_lbl = QLabel(plan_text)
            plan_lbl.setWordWrap(True)
            plan_lbl.setFont(QFont("Arial", 11))
            area = QScrollArea()
            area.setWidgetResizable(True)
            inner = QWidget()
            il = QVBoxLayout(inner)
            il.addWidget(plan_lbl)
            area.setWidget(inner)
            area.setMaximumHeight(220)
            lay.addWidget(area)

        btn_row = QHBoxLayout()
        ask_btn = QPushButton("Ask the AI for deeper advice")

        def _on_ask():
            if self._claude_enabled():
                dlg.accept()
                ask_claude_cb()
                return
            from PyQt6.QtWidgets import QMessageBox
            box = QMessageBox(dlg)
            box.setWindowTitle("AI analysis is turned off")
            box.setIcon(QMessageBox.Icon.Information)
            box.setText("Deeper AI advice uses the local language model — an opt-in "
                        "feature (it needs a model server and isn't needed for "
                        "ordinary play).")
            box.setInformativeText("Enable it in Preferences → AI & Network?")
            open_btn = box.addButton("Open Preferences…",
                                     QMessageBox.ButtonRole.AcceptRole)
            box.addButton("Not now", QMessageBox.ButtonRole.RejectRole)
            box.exec()
            if box.clickedButton() is open_btn:
                dlg.accept()
                self._on_preferences()
                if self._claude_enabled():
                    ask_claude_cb()

        ask_btn.clicked.connect(_on_ask)
        ask_btn.setToolTip("Deeper AI advice from the local model "
                           "(opt-in; enable in Preferences → AI & Network).")
        btn_row.addWidget(ask_btn)
        close_btn = QPushButton("Close")
        close_btn.clicked.connect(dlg.reject)
        btn_row.addWidget(close_btn)
        lay.addLayout(btn_row)

        from .dialogs.dialog_style import show_modeless
        show_modeless(dlg)

    def _build_hint_state_text(self, board, seat, phase) -> str:
        from .game_logger import build_bdl_snapshot

        dummy_visible = (phase == 'play'
                         and getattr(self.table_view, 'dummy_revealed', True))

        deal_id = ""
        try:
            hands_for_pavlicek = self.original_hands or board.hands
            if all(s in hands_for_pavlicek for s in Seat):
                deal_id = format_deal_base72(deal_to_number(hands_for_pavlicek))
        except Exception:
            deal_id = ""

        bdl = build_bdl_snapshot(
            board,
            original_hands=self.original_hands,
            viewer_seat=seat,
            phase=phase,
            dummy_visible_to_viewer=dummy_visible,
            deal_id=deal_id,
            current_seat=seat,
            include_footer=False,
        )
        return bdl

    def _hint_facts(self, board, seat, phase) -> dict:
        from backend import ai_analysis as ai
        from backend import whatif_bid
        facts = {'legal': [], 'biq': '', 'biq_reason': '', 'meanings': []}
        if phase == 'bidding':
            facts['legal'] = [b.to_str() for b in whatif_bid.legal_calls(list(board.auction), board.dealer)]
            facts['meanings'] = ai.public_call_meanings(list(board.auction), board.dealer)
            try:
                from backend.config import get_config_manager
                from backend import side_systems
                prefs = get_config_manager().config.preferences
                name = side_systems.for_seat(seat, None)
                name = getattr(name, 'name', name) or prefs.native_bidding_system
                b, why = ai.system_call(name, seat, board.hands.get(seat), board.dealer,
                                        board.vulnerability, list(board.auction))
                if b is not None:
                    facts['biq'], facts['biq_reason'] = b.to_str(), why
            except Exception:
                pass
        else:
            hand = board.hands.get(seat)
            trick_cards = board.current_trick.cards if board.current_trick else []
            facts['legal'] = [c.to_str() for c in ai.legal_cards(hand.cards if hand else [], trick_cards)]
            card, reason = self._biq_card_choice(board, seat, trick_cards)
            if card is not None:
                facts['biq'], facts['biq_reason'] = card.to_str(), reason or ''
        return facts

    def _build_hint_prompt(self, phase: str, seat, state_text: str, engine_text: str,
                           facts: Optional[dict] = None) -> str:
        from backend import ai_analysis as ai
        seat_names = {Seat.NORTH: 'N', Seat.EAST: 'E', Seat.SOUTH: 'S', Seat.WEST: 'W'}
        action = "bid" if phase == 'bidding' else "card to play"
        facts = facts or {'legal': [], 'biq': '', 'biq_reason': '', 'meanings': []}
        question = ai.hint_question(phase, seat, facts['legal'], facts['biq'], facts['biq_reason'],
                                    facts['meanings'])

        system_clause = ""
        if phase == 'bidding':
            try:
                ns_spec = self._active_bidding_system('NS')
                ew_spec = self._active_bidding_system('EW')
                ns_text = self._format_system_summary(ns_spec)
                ew_text = self._format_system_summary(ew_spec)
                ns_pretty = ns_spec.description or ns_spec.name
                ew_pretty = ew_spec.description or ew_spec.name
                if ns_spec.name == ew_spec.name:
                    system_clause = (
                        f" The table is playing strict **{ns_pretty}** at "
                        f"BOTH pairs. Apply only this system's bid "
                        f"meanings — {ns_text}. Do NOT mix in conventions "
                        "from any other system."
                    )
                else:
                    system_clause = (
                        f"\n\nSYSTEMS IN USE (different per pair — "
                        "interpret each side's bids ONLY through the "
                        "matching system):\n"
                        f"  • NS plays **{ns_pretty}** — {ns_text}\n"
                        f"  • EW plays **{ew_pretty}** — {ew_text}\n"
                        "When commenting on an NS call, apply ONLY NS's "
                        "system. When commenting on an EW call, apply "
                        "ONLY EW's system. Never describe a bid using "
                        "the other pair's conventions."
                    )
            except Exception:
                pass
        signal_clause = ""
        if phase == 'play':
            try:
                from .teaching_view import signalling_conventions_text
                signal_clause = "\n\n" + signalling_conventions_text()
            except Exception:
                signal_clause = ""
        return (
            f"You are a bridge teacher advising {seat_names[seat]} on the next {action}."
            f"{system_clause}{signal_clause}\n\n"
            "Read seat letters straight off the N/E/S/W column headers in "
            "the Bids block and the leader/winner markers in the Tricks "
            "block; do not infer seats from order alone. '?' means a hand "
            "this seat cannot see.\n\n"
            f"BDL:\n{state_text}\n\n{question}"
        )

    def _sync_keep_warm(self) -> None:
        try:
            from backend import local_llm
            local_llm.keep_warm(self._claude_enabled())
        except Exception:
            pass

    def _claude_enabled(self) -> bool:
        try:
            from backend.config import get_config_manager
            return bool(get_config_manager().config.preferences.claude_code_enabled)
        except Exception:
            return False

    def _claude_disabled_notice(self):
        from PyQt6.QtWidgets import QMessageBox
        box = QMessageBox(self)
        try:
            from .dialogs.dialog_style import MESSAGEBOX_STYLESHEET
            box.setStyleSheet(MESSAGEBOX_STYLESHEET)
        except Exception:
            pass
        box.setIcon(QMessageBox.Icon.Information)
        box.setWindowTitle("AI analysis is off")
        box.setText("AI analysis is disabled — it's an opt-in feature.")
        box.setInformativeText(
            "Enable it in Preferences → AI & Network to use post-hand "
            "analysis, annotated transcripts and AI hints.")
        open_btn = box.addButton("Open Preferences…",
                                 QMessageBox.ButtonRole.AcceptRole)
        box.addButton("OK", QMessageBox.ButtonRole.RejectRole)
        for b in box.buttons():
            b.setMinimumWidth(b.sizeHint().width() + 16)
        from PyQt6.QtWidgets import QLabel, QSpacerItem, QSizePolicy
        for lbl in box.findChildren(QLabel):
            if lbl.objectName() in ("qt_msgbox_label",
                                    "qt_msgbox_informativelabel"):
                lbl.setWordWrap(True)
                lbl.setAlignment(Qt.AlignmentFlag.AlignLeft
                                 | Qt.AlignmentFlag.AlignVCenter)
        grid = box.layout()
        try:
            text_col = grid.columnCount() - 1
            for i in range(grid.count()):
                w = grid.itemAt(i).widget()
                if w is not None and w.objectName() == "qt_msgbox_label":
                    text_col = grid.getItemPosition(i)[1]
                    break
            grid.addItem(
                QSpacerItem(460, 0, QSizePolicy.Policy.Minimum,
                            QSizePolicy.Policy.Minimum),
                grid.rowCount(), text_col)
        except Exception:
            pass
        box.exec()
        if box.clickedButton() is open_btn:
            try:
                self._on_preferences()
            except Exception:
                pass

    def _refprog_availability(self) -> str:
        try:
            from backend.config import get_config_manager
            return getattr(get_config_manager().config.preferences,
                           "refprog_availability", "none")
        except Exception:
            return "none"

    def _refprog_available(self) -> bool:
        return self._refprog_availability() != "none"

    def _apply_refprog_visibility(self):
        avail = self._refprog_available()
        for attr in ("ingest_refprog_action", "ingest_lin_action",
                     "refprog_sim_action", "kill_wine_action"):
            a = getattr(self, attr, None)
            if a is not None:
                a.setVisible(avail)

    def _on_kill_all_wine(self):
        import subprocess
        from .dialogs.dialog_style import MESSAGEBOX_STYLESHEET
        box = QMessageBox(self)
        box.setStyleSheet(MESSAGEBOX_STYLESHEET)
        box.setWindowTitle("Kill all wine processes?")
        box.setText(
            "Force-quit the external program and ALL wine processes?\n\n"
            "This clears a stale listen socket and any hung external program so "
            "biq E/W can attach cleanly next time. Any unsaved score "
            "table there is lost.")
        box.setStandardButtons(QMessageBox.StandardButton.Yes
                               | QMessageBox.StandardButton.No)
        box.setDefaultButton(QMessageBox.StandardButton.No)
        if box.exec() != QMessageBox.StandardButton.Yes:
            return
        import shlex
        from backend import refprog
        prefix = str(refprog.wine_prefix())
        kills = "".join(f"pkill -9 -f {shlex.quote(p)}; " for p in refprog.kill_patterns())
        script = (f'WINEPREFIX={shlex.quote(prefix)} wineserver -k 2>/dev/null; sleep 0.3; '
                  + kills)
        try:
            subprocess.run(["bash", "-c", script], timeout=15)
            self.status_label.setText(
                "Exited the external program and killed its wine session — socket cleared.")
        except Exception as e:
            self.status_label.setText(f"Kill wine failed: {e}")

    def _ask_local_model(self, prompt: str, schema: dict, check=None, system: str = "",
                         title: str = "AI", wait_label: str = "The local model is thinking...",
                         timeout_hint: str = ""):
        import threading
        import time as _time
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QLabel, QPushButton, QProgressBar)
        from PyQt6.QtGui import QFont
        from PyQt6.QtWidgets import QApplication as _QApp
        from backend import local_llm
        from backend import ai_analysis as ai

        ok, _model, why = local_llm.status()
        if not ok:
            return None, ai.no_model_text(why), False

        progress = QDialog(_QApp.activeModalWidget() or self)
        progress.setWindowTitle(title)
        progress.setFixedSize(460, 120)
        progress.setStyleSheet("background-color: #e8e8f0; color: #000;")
        p_layout = QVBoxLayout(progress)
        p_label = QLabel(wait_label)
        p_label.setFont(QFont("Arial", 12))
        p_label.setStyleSheet("color: #000;")
        p_layout.addWidget(p_label)
        p_bar = QProgressBar()
        p_bar.setRange(0, 0)
        p_layout.addWidget(p_bar)
        state = {'cancelled': False, 'done': False}
        cancel_btn = QPushButton("Cancel")

        def _cancel():
            if state['done']:
                return
            state['cancelled'] = True
            try:
                cancel_btn.setEnabled(False)
                p_label.setText("Cancelling…")
            except RuntimeError:
                pass
        cancel_btn.clicked.connect(_cancel)
        progress.rejected.connect(_cancel)
        p_layout.addWidget(cancel_btn)
        progress.show()
        QApplication.processEvents()

        result = {'ans': None, 'error': None}

        def _run():
            try:
                result['ans'] = local_llm.ask_json(prompt, schema, system=system, check=check)
            except local_llm.LocalLLMError as ex:
                result['error'] = str(ex)
            except Exception as ex:
                result['error'] = f"{ex!r}"

        thread = threading.Thread(target=_run, daemon=True)
        t0 = _time.monotonic()
        thread.start()
        while thread.is_alive() and not state['cancelled']:
            QApplication.processEvents()
            thread.join(timeout=0.1)
            el = int(_time.monotonic() - t0)
            try:
                p_label.setText(f"{wait_label} {el // 60}:{el % 60:02d}"
                                + (f" {timeout_hint}" if timeout_hint else ""))
            except RuntimeError:
                _cancel()
                break
        if not state['cancelled']:
            state['done'] = True
        try:
            progress.close()
        except Exception:
            pass
        if state['cancelled']:
            return None, None, True
        return result['ans'], result['error'], False

    def _run_ai_with_dialog(self, prompt: str, title: str, wait_label: str,
                            schema: dict, render, check=None, system: str = "",
                            preamble: str = "", bdl_text: str = "",
                            cache_key: str | None = None):
        if not self._claude_enabled():
            self._claude_disabled_notice()
            return
        if cache_key is not None:
            cached = getattr(self, '_ai_cache', {}).get(cache_key)
            if cached is not None:
                if bdl_text:
                    preface = preamble.rstrip()
                    self._show_annotated_bdl_dialog(
                        title=title, bdl_text=(preface + "\n\n" + bdl_text) if preface else bdl_text,
                        claude_text=cached, error=False)
                else:
                    self._show_plain_dialog(title, f"{preamble}{cached}", error=False)
                return
        ans, error, cancelled = self._ask_local_model(
            prompt, schema, check=check, system=system, title=title, wait_label=wait_label)
        if cancelled:
            try:
                self.status_label.setText("AI request cancelled.")
            except Exception:
                pass
            return
        text = None
        if ans is not None:
            try:
                text = render(ans)
            except Exception as ex:
                error = f"the answer could not be shown ({ex!r})"
        if cache_key is not None and text:
            if not hasattr(self, '_ai_cache'):
                self._ai_cache = {}
            self._ai_cache[cache_key] = text

        try:
            if bdl_text:
                preface = preamble.rstrip()
                framed = (preface + "\n\n" + bdl_text) if preface else bdl_text
                self._show_annotated_bdl_dialog(title=title, bdl_text=framed, claude_text=text or "",
                                                error=not text)
                if not text:
                    self._show_plain_dialog(
                        title + " (no answer)",
                        f"The local model did not answer.\n\n{error or 'No output received.'}", error=True)
                return
            if text:
                self._show_plain_dialog(title, f"{preamble}{text}", error=False)
            else:
                self._show_plain_dialog(
                    title, f"{preamble}The local model did not answer.\n\n{error or 'No output received.'}",
                    error=True)
        except Exception as ex:
            import traceback
            traceback.print_exc()
            try:
                self._show_plain_dialog(title + " (display error)",
                                        f"The local model answered, but showing the result failed:\n{ex!r}",
                                        error=True)
            except Exception:
                pass

    _PLANTUML_FENCE_RE = re.compile(
        r'```\s*(?:plantuml|uml)\s*\n(.*?)\n```',
        re.DOTALL | re.IGNORECASE,
    )

    @staticmethod
    def _plantuml_encode(text: str) -> str:
        import zlib
        deflated = zlib.compress(text.encode('utf-8'))
        raw = deflated[2:-4]

        def enc6(b: int) -> str:
            if b < 10:
                return chr(48 + b)
            b -= 10
            if b < 26:
                return chr(65 + b)
            b -= 26
            if b < 26:
                return chr(97 + b)
            b -= 26
            if b == 0:
                return '-'
            if b == 1:
                return '_'
            return '?'

        out = []
        for i in range(0, len(raw), 3):
            b1 = raw[i]
            b2 = raw[i + 1] if i + 1 < len(raw) else 0
            b3 = raw[i + 2] if i + 2 < len(raw) else 0
            out.append(enc6(b1 >> 2))
            out.append(enc6(((b1 & 0x3) << 4) | (b2 >> 4)))
            out.append(enc6(((b2 & 0xF) << 2) | (b3 >> 6)))
            out.append(enc6(b3 & 0x3F))
        return ''.join(out)

    def _render_plantuml(self, uml_text: str):
        if not hasattr(self, '_plantuml_cache'):
            self._plantuml_cache = {}
        cached = self._plantuml_cache.get(uml_text)
        if cached is not None:
            return cached or None
        import shutil
        import subprocess
        png = None
        if shutil.which('plantuml'):
            try:
                r = subprocess.run(
                    ['plantuml', '-tpng', '-pipe'],
                    input=uml_text.encode('utf-8'),
                    capture_output=True, timeout=30,
                )
                if r.returncode == 0 and r.stdout:
                    png = r.stdout
            except Exception:
                png = None
        if png is None:
            try:
                import urllib.request
                encoded = self._plantuml_encode(uml_text)
                url = (
                    'https://www.plantuml.com/plantuml/png/' + encoded
                )
                with urllib.request.urlopen(url, timeout=30) as resp:
                    png = resp.read()
            except Exception:
                png = None
        self._plantuml_cache[uml_text] = png or b''
        return png

    def _replace_plantuml_with_images(self, text: str):
        import base64

        chunks = []
        images = []
        last = 0
        for i, m in enumerate(self._PLANTUML_FENCE_RE.finditer(text)):
            chunks.append(text[last:m.start()])
            uml = m.group(1)
            png = self._render_plantuml(uml)
            if png:
                placeholder = f"\n<<<PLANTUML_IMG_{i}>>>\n"
                images.append((placeholder, png))
                chunks.append(placeholder)
            else:
                chunks.append(
                    "\n[PlantUML diagram — render failed; raw source below]\n"
                    f"```plantuml\n{uml}\n```\n"
                )
            last = m.end()
        chunks.append(text[last:])
        return ''.join(chunks), images

    def _show_annotated_bdl_dialog(self, title: str, bdl_text: str,
                                    claude_text: str, error: bool = False):
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QPushButton,
                                      QTextEdit)
        from PyQt6.QtGui import QFont, QTextCharFormat, QColor, QTextCursor

        plantuml_images = []
        if claude_text:
            claude_text, plantuml_images = self._replace_plantuml_with_images(
                claude_text)

        if claude_text and ">>" in claude_text:
            body_text = claude_text.rstrip() + "\n"
        else:
            extra = (claude_text or "").strip()
            if not extra:
                extra = "(The local model gave no response.)"
            body_text = (
                bdl_text.rstrip() + "\n\n"
                ">> AI (local model):\n"
                + "\n".join(
                    ">> " + line if line.strip() else ">>"
                    for line in extra.splitlines()
                )
                + "\n"
            )

        from PyQt6.QtWidgets import QApplication as _QApp
        dialog = QDialog(_QApp.activeModalWidget() or self)
        dialog.setWindowTitle(title)
        dialog.setWindowFlags(dialog.windowFlags()
                              | Qt.WindowType.WindowMaximizeButtonHint)
        dialog.setMinimumSize(960, 640)
        dialog.resize(1280, 860)
        dialog.setStyleSheet("QDialog { background-color: #e8e8f0; color: #000; }")
        layout = QVBoxLayout(dialog)

        from html import escape
        BDL_FONT_PT = 22
        ANN_FONT_PT = 22
        BDL_COLOR   = "#202020"
        ANN_COLOR   = "#1a6020"
        BG_COLOR    = "#f8f8f8"

        html_parts = []

        def flush_bdl(buf):
            if not buf:
                return
            text = "\n".join(buf)
            html_parts.append(
                f'<pre style="font-family: Monospace; font-size: {BDL_FONT_PT}pt; '
                f'color: {BDL_COLOR}; margin: 0; line-height: 1.3; '
                f'white-space: pre-wrap; word-wrap: break-word;">'
                f'{escape(text)}</pre>'
            )
            buf.clear()

        import base64
        placeholder_to_img = {}
        for placeholder, png_bytes in plantuml_images:
            try:
                b64 = base64.b64encode(png_bytes).decode('ascii')
                placeholder_to_img[placeholder.strip()] = (
                    f'<div style="margin: 12px 0; text-align: center;">'
                    f'<img src="data:image/png;base64,{b64}" '
                    f'style="max-width: 100%; border: 1px solid #aaa;'
                    f' border-radius: 4px; background: #fff;"/>'
                    f'</div>'
                )
            except Exception:
                pass

        bdl_buf: list[str] = []
        for line in body_text.splitlines():
            stripped_line = line.strip()
            if stripped_line in placeholder_to_img:
                flush_bdl(bdl_buf)
                html_parts.append(placeholder_to_img[stripped_line])
                continue
            if line.lstrip().startswith('>>'):
                flush_bdl(bdl_buf)
                rest = line.lstrip()[2:]
                if rest.startswith(' '):
                    rest = rest[1:]
                html_parts.append(
                    f'<div style="font-family: Monospace; '
                    f'font-size: {ANN_FONT_PT}pt; color: {ANN_COLOR}; '
                    f'font-style: italic; font-weight: bold; '
                    f'margin: 2px 0; padding-left: 3ch; '
                    f'text-indent: -3ch; white-space: normal; '
                    f'word-wrap: break-word; line-height: 1.3;">'
                    f'&gt;&gt; {escape(rest)}</div>'
                )
            else:
                bdl_buf.append(line)
        flush_bdl(bdl_buf)

        editor = QTextEdit()
        editor.setReadOnly(True)
        editor.setStyleSheet(
            f"QTextEdit {{ background-color: {BG_COLOR}; color: #000;"
            f" border: 1px solid #aaa; padding: 14px; }}"
        )
        from PyQt6.QtGui import QTextOption
        editor.setLineWrapMode(QTextEdit.LineWrapMode.WidgetWidth)
        editor.setWordWrapMode(QTextOption.WrapMode.WrapAtWordBoundaryOrAnywhere)
        editor.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        editor.setHtml("".join(html_parts))
        editor.moveCursor(QTextCursor.MoveOperation.Start)

        layout.addWidget(editor, stretch=1)

        ok_btn = QPushButton("OK")
        ok_btn.setFixedSize(140, 48)
        ok_btn.setStyleSheet(
            "QPushButton { background-color: #d0d0d0; color: #000;"
            " border: 1px solid #999; border-radius: 3px; font-size: 18px; }"
        )
        ok_btn.clicked.connect(dialog.accept)
        layout.addWidget(ok_btn)

        from .dialogs.dialog_style import make_detachable
        make_detachable(dialog)
        dialog.show()
        dialog.raise_()
        if not hasattr(self, '_annotated_bdl_dialogs'):
            self._annotated_bdl_dialogs = []

        survivors = []
        for d in self._annotated_bdl_dialogs:
            try:
                if d.isVisible():
                    survivors.append(d)
            except RuntimeError:
                pass
        survivors.append(dialog)
        self._annotated_bdl_dialogs = survivors

    def _show_plain_dialog(self, title: str, body: str, error: bool = False):
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QLabel, QPushButton,
                                      QScrollArea)
        from PyQt6.QtGui import QFont

        from PyQt6.QtWidgets import QApplication as _QApp
        dialog = QDialog(_QApp.activeModalWidget() or self)
        dialog.setWindowTitle(title)
        dialog.setMinimumSize(700, 350)
        dialog.resize(800, 450)
        dialog.setStyleSheet("QDialog { background-color: #e8e8f0; color: #000; }")
        layout = QVBoxLayout(dialog)

        from PyQt6.QtWidgets import QTextBrowser
        view = QTextBrowser()
        view.setOpenExternalLinks(True)
        view.setFont(QFont("Arial", 14 if error else 16))
        view.setStyleSheet(
            f"QTextBrowser {{ color: {'#803030' if error else '#000'};"
            " background-color: #f8f8f8; border: 1px solid #aaa; padding: 10px; }"
        )
        if error:
            view.setPlainText(body)
        else:
            view.setMarkdown(body)
        layout.addWidget(view, stretch=1)

        ok_btn = QPushButton("OK")
        ok_btn.setFixedSize(120, 40)
        ok_btn.setStyleSheet("QPushButton { background-color: #d0d0d0; color: #000; "
                             "border: 1px solid #999; border-radius: 3px; font-size: 16px; }")
        ok_btn.clicked.connect(dialog.close)
        layout.addWidget(ok_btn)

        from .dialogs.dialog_style import make_detachable
        make_detachable(dialog)
        dialog.show()
        dialog.raise_()

        if not hasattr(self, '_plain_dialogs'):
            self._plain_dialogs = []
        survivors = []
        for d in self._plain_dialogs:
            try:
                if d.isVisible():
                    survivors.append(d)
            except RuntimeError:
                pass
        survivors.append(dialog)
        self._plain_dialogs = survivors

    def _on_undo(self):
        if self.network_controller.is_active:
            self.status_label.setText("Undo not available during network play")
            return
        board = self.controller.board
        if board is None:
            self.status_label.setText("Nothing to undo")
            return
        phase = self.controller.current_phase
        if phase == 'bidding':
            self._undo_last_user_bid(board)
        elif phase in ('play', 'waiting_next', 'finished'):
            self._undo_last_user_card(board)
        else:
            self.status_label.setText(
                "Undo is available during bidding and card play")

    def _seat_at(self, base, offset):
        from backend.models import Seat as _Seat
        return _Seat((int(base) + int(offset)) % 4)

    def _has_user_play(self, board) -> bool:
        seen = set()
        seqs = list(getattr(board, 'tricks', None) or [])
        ct = getattr(board, 'current_trick', None)
        if ct is not None:
            seqs.append(ct)
        for tr in seqs:
            if id(tr) in seen:
                continue
            seen.add(id(tr))
            for i in range(len(tr.cards)):
                if self.controller._human_controls_seat(
                        self._seat_at(tr.leader, i)):
                    return True
        return False

    def _undo_one_card(self, board):
        ct = getattr(board, 'current_trick', None)
        if ct is not None and ct.cards:
            if board.tricks and board.tricks[-1] is ct:
                board.tricks.pop()
                self._reverse_trick_credit(board, ct.winner)
            ct.winner = None
            idx = len(ct.cards) - 1
            card = ct.cards.pop(idx)
            seat = self._seat_at(ct.leader, idx)
            board.hands[seat].cards.append(card)
            if not ct.cards:
                board.current_trick = None
            return seat
        if getattr(board, 'tricks', None):
            tr = board.tricks.pop()
            self._reverse_trick_credit(board, tr.winner)
            tr.winner = None
            idx = len(tr.cards) - 1
            card = tr.cards.pop(idx)
            seat = self._seat_at(tr.leader, idx)
            board.hands[seat].cards.append(card)
            board.current_trick = tr if tr.cards else None
            return seat
        return None

    def _reverse_trick_credit(self, board, winner):
        if winner is None or getattr(board, 'contract', None) is None:
            return
        if winner.is_ns() == board.contract.declarer.is_ns():
            board.declarer_tricks = max(0, board.declarer_tricks - 1)
        else:
            board.defense_tricks = max(0, board.defense_tricks - 1)

    def _undo_last_user_card(self, board):
        if not self._has_user_play(board):
            self.status_label.setText("Nothing of yours to take back.")
            return
        if self.autoplay_btn.isChecked():
            self.autoplay_btn.setChecked(False)
        last_seat = None
        count = 0
        for _ in range(64):
            seat = self._undo_one_card(board)
            if seat is None:
                break
            last_seat = seat
            count += 1
            if self.controller._human_controls_seat(seat):
                break
        self.controller.current_phase = 'play'
        if last_seat is not None:
            self.controller.current_seat = last_seat
        self._refresh_after_undo(board)
        try:
            self._advance_game()
        except Exception:
            pass
        who = last_seat.to_char() if last_seat is not None else ''
        self.status_label.setText(
            f"Took back {count} card{'s' if count != 1 else ''} — "
            f"your play ({who})")

    def _undo_last_user_bid(self, board):
        auction = getattr(board, 'auction', None) or []
        if not any(self.controller._human_controls_seat(self._seat_at(board.dealer, i))
                   for i in range(len(auction))):
            self.status_label.setText("Nothing of yours to take back.")
            return
        last_seat = None
        while auction:
            i = len(auction) - 1
            seat = self._seat_at(board.dealer, i)
            auction.pop()
            last_seat = seat
            if self.controller._human_controls_seat(seat):
                break
        self.controller.current_phase = 'bidding'
        if last_seat is not None:
            self.controller.current_seat = last_seat
        try:
            self.bidding_box.set_auction(list(auction), board.dealer)
        except Exception:
            pass
        try:
            self._update_available_bids()
        except Exception:
            pass
        try:
            self._advance_game()
        except Exception:
            pass
        who = last_seat.to_char() if last_seat is not None else ''
        self.status_label.setText(f"Took back your last bid — your bid ({who})")

    def _refresh_after_undo(self, board):
        for s in Seat:
            try:
                self.table_view.hand_widgets[s].set_hand(board.hands[s])
            except Exception:
                pass
        try:
            self.table_view.clear_trick()
            ct = getattr(board, 'current_trick', None)
            if ct:
                for i, c in enumerate(ct.cards):
                    self.table_view.play_card_to_trick(
                        self._seat_at(ct.leader, i), c)
        except Exception:
            pass
        try:
            self._update_button_states()
        except Exception:
            pass

    def _on_next_card(self):

        last_winner = self.controller.get_trick_winner()
        if last_winner and self.controller.current_seat != last_winner:
            pass

        if self.controller.current_phase == 'waiting_next':
            if self.network_controller.is_active:
                self.network_controller.broadcast_trick_clear()

            self.controller.advance_to_next_trick()
            self.table_view.clear_trick()
            self.next_card_btn.setEnabled(False)
            self._advance_game()
        else:
            pass

    def _on_next_card_shortcut(self):
        if self.next_card_btn.isVisible() and self.next_card_btn.isEnabled():
            self._on_next_card()

    def _on_bid_made(self, bid: Bid):
        if self.controller.current_phase != 'bidding':
            return

        if not self.controller.is_human_turn():
            return

        bidder = self.controller.current_seat

        if not self._maybe_warn_bid_blunder(bidder, bid):
            return

        self.controller.make_bid(bid)
        self.bidding_box.add_bid(bid)
        self.table_view.update_auction(self.controller.board.auction, self.controller.board.dealer)

        self._blunder_warned_bids = set()

        if self.network_controller.is_active:
            self.network_controller.broadcast_bid(bidder, bid)

        self._add_bid_to_info(bidder, bid, "", "")
        self._update_available_bids()

        self._advance_game()

    def keyPressEvent(self, event):
        if self._handle_play_key(event):
            return
        super().keyPressEvent(event)

    def eventFilter(self, obj, event):
        try:
            from PyQt6.QtCore import QEvent
            if event.type() == QEvent.Type.KeyPress and self._handle_play_key(event):
                return True
            if (event.type() in (QEvent.Type.Resize, QEvent.Type.Move,
                                 QEvent.Type.Show)
                    and obj in (getattr(self, 'table_view', None),
                                getattr(getattr(self, 'table_view', None),
                                        'trick_area', None),
                                getattr(self, 'bidding_box', None))):
                QTimer.singleShot(0, self._place_bidding_overlays)
        except Exception:
            pass
        return super().eventFilter(obj, event)

    def numpad_zoom_flip(self):
        flow = getattr(self, 'flow', None)
        if flow is not None:
            flow.flip()
        elif getattr(self, 'teaching_btn', None) is not None:
            self.teaching_btn.toggle()

    def palette_commands(self):
        flow = getattr(self, 'flow', None)
        return flow.palette_commands() if flow is not None else []

    def _handle_play_key(self, event) -> bool:
        flow = getattr(self, 'flow', None)
        if flow is not None and flow.view == 'compare':
            return False
        c = getattr(self, 'controller', None)
        if c is None or getattr(c, 'current_phase', None) != 'play':
            return False
        if not c.is_human_turn():
            return False
        seat = c.current_seat
        if seat is None or not c.board:
            return False
        text = (event.text() or "").upper()
        suit_map = {'S': Suit.SPADES, 'H': Suit.HEARTS,
                    'D': Suit.DIAMONDS, 'C': Suit.CLUBS}
        if text in suit_map:
            self._kbd_play_suit = suit_map[text]
            self.status_label.setText(
                f"{text} — now press a rank (A K Q J T 9–2).")
            return True
        rank_chars = "AKQJT0987654321"
        if text and text in rank_chars and len(text) == 1:
            try:
                rank = Rank.from_char('T' if text in ('0', '1') else text)
            except Exception:
                return False
            suit = getattr(self, '_kbd_play_suit', None)
            hand = c.board.hands.get(seat)
            if suit is None:
                led = c.get_lead_suit()
                if led and hand and any(cd.suit == led for cd in hand.cards):
                    suit = led
            if suit is None:
                self.status_label.setText(
                    "Press a suit first (S/H/D/C), then the rank.")
                return True
            self._kbd_play_suit = None
            actual = next((cd for cd in (hand.cards if hand else [])
                           if cd.suit == suit and cd.rank == rank), None)
            if actual is None:
                self.status_label.setText(
                    f"No {text} of {suit.to_char()} in your hand.")
                return True
            self._on_card_played(seat, actual)
            return True
        return False

    def _on_card_played(self, seat: Seat, card: Card):

        if self.controller.current_phase != 'play':
            return

        if seat != self.controller.current_seat:
            return

        if not self.controller.is_human_turn():
            return

        lead_suit = self.controller.get_lead_suit()
        hand = self.controller.board.hands.get(seat)
        if hand and lead_suit:
            has_suit = any(c.suit == lead_suit for c in hand.cards)
            if has_suit and card.suit != lead_suit:
                self.status_label.setText("Must follow suit!")
                return

        if not self._maybe_warn_card_blunder(seat, card):
            return

        self.card_history.append((seat, card, True))
        self.undo_btn.setEnabled(True)

        is_opening_lead = (len(self.controller.board.tricks) == 0 and
                          (not self.controller.board.current_trick or
                           len(self.controller.board.current_trick.cards) == 0))

        self.table_view.play_card_to_trick(seat, card)
        self.controller.play_card(card)
        self._blunder_warned_cards = set()

        if self.network_controller.is_active:
            self.network_controller.broadcast_card(seat, card)

        self._advance_game()

    def _maybe_reveal_dummy_after_lead(self):
        board = self.controller.board
        if board is None:
            return
        ct = board.current_trick
        if len(board.tricks) != 0 or ct is None or len(ct.cards) < 1:
            return

        if not getattr(self.table_view, 'dummy_revealed', True):
            self.table_view.reveal_dummy()

        try:
            self._one_player_maybe_enter_dummy()
        except Exception as ex:
            print(f"[one-player] dummy entry failed: {ex!r}",
                  flush=True)

        if (self.network_controller.is_active
                and self.network_controller.is_server
                and self.controller.dummy is not None
                and not getattr(self, '_dummy_broadcasted_for_board', False)):
            dummy_seat = self.controller.dummy
            dummy_hand = board.hands.get(dummy_seat)
            if dummy_hand is not None and dummy_hand.cards:
                try:
                    self.network_controller.broadcast_dummy_reveal(
                        dummy_seat, dummy_hand
                    )
                    self._dummy_broadcasted_for_board = True
                except Exception as e:
                    print(f"[dummy reveal] broadcast failed: {e}", flush=True)

    BLUNDER_TRICK_THRESHOLD = 1.0
    BLUNDER_MC_SAMPLES = 15

    def _maybe_warn_bid_blunder(self, seat: 'Seat', bid: 'Bid') -> bool:
        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
            if not getattr(prefs, 'blunder_check_enabled', True):
                return True
        except Exception:
            pass

        if not getattr(self, '_blunder_warned_bids', None):
            self._blunder_warned_bids = set()
        key = (seat, bid.symbol())
        if key in self._blunder_warned_bids:
            return True

        try:
            from backend.bidding_systems import get_system
            from backend.native_bidder import NativeBidder
            from backend.models import Seat as _Seat
            ns_name, ew_name = self._current_pair_systems()
            sys_name = (ns_name
                        if seat in (_Seat.NORTH, _Seat.SOUTH)
                        else ew_name)
            spec = get_system(sys_name or 'SAYC')
        except Exception:
            return True

        try:
            resp = NativeBidder(spec).get_bid(
                self.controller.board, seat)
            engine_bid = resp.action if resp else None
        except Exception:
            return True

        if engine_bid is None:
            return True
        if self._bids_match(bid, engine_bid):
            return True

        self._blunder_warned_bids.add(key)
        return self._show_bid_blunder_dialog(
            seat, bid, engine_bid,
            getattr(engine_bid, 'explanation', '') or
            getattr(resp, 'who', '') or '',
            sys_name,
        )

    @staticmethod
    def _bids_match(a, b) -> bool:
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

    def _show_bid_blunder_dialog(self, seat, user_bid, engine_bid,
                                  explanation: str,
                                  sys_name: str) -> bool:
        from PyQt6.QtWidgets import QMessageBox
        msg = QMessageBox(self)
        msg.setIcon(QMessageBox.Icon.NoIcon)
        msg.setWindowTitle("Possible bidding blunder")
        msg.setTextFormat(Qt.TextFormat.RichText)
        why = (f"<div style='font-size:15px; color:#555;"
               f" margin-top:8px;'>"
               f"Why ({sys_name or 'system'}): {explanation}"
               f"</div>") if explanation else ""
        msg.setText(
            f"<div style='font-size:22px; font-weight:bold;"
            f" color:#000;'>"
            f"From {seat.to_char()} the native bidder would call "
            f"<b>{engine_bid.symbol()}</b>, not "
            f"<b>{user_bid.symbol()}</b>.</div>"
            f"<div style='font-size:18px; color:#333; margin-top:10px;'>"
            f"Get a hint (full AI explanation) or cancel and "
            f"re-bid? Re-clicking the same call after dismissing "
            f"this dialog commits your original bid.</div>"
            f"{why}"
        )
        msg.setStyleSheet(
            "QMessageBox { background-color: #f0f0f0; }"
            "QMessageBox QLabel { color: #000;"
            " background-color: transparent; min-width: 720px;"
            " padding: 14px 10px; }"
            "QMessageBox QPushButton { font-size: 16px;"
            " padding: 8px 22px; min-width: 110px;"
            " background-color: #e0e0e0; color: #000;"
            " border: 1px solid #a0a0a0; border-radius: 3px; }"
            "QMessageBox QPushButton:hover { background-color: #d0d0d0; }"
            "QMessageBox QPushButton:pressed { background-color: #c0c0c0; }"
            "QMessageBox QPushButton:default { border: 2px solid #3070b0; }"
        )
        hint_btn = msg.addButton(
            "Hint", QMessageBox.ButtonRole.ActionRole)
        sim_btn = msg.addButton(
            "Simulate both calls", QMessageBox.ButtonRole.ActionRole)
        sim_btn.setToolTip("Deal hands for the other players that fit the auction, bid both "
                           "calls on and compare the results (Why not my call?).")
        cancel_btn = msg.addButton(
            "Cancel (re-bid)", QMessageBox.ButtonRole.RejectRole)
        msg.setDefaultButton(hint_btn)
        msg.exec()
        clicked = msg.clickedButton()
        if clicked is sim_btn:
            self._show_call_comparison(seat, user_bid, engine_bid, sys_name)
            return False
        if clicked is hint_btn:
            try:
                self._on_hint()
            except Exception:
                pass
        return False

    def _show_call_comparison(self, seat, user_bid, engine_bid, sys_name: str):
        from PyQt6.QtWidgets import QMessageBox, QApplication
        from PyQt6.QtGui import QCursor
        board = self.controller.board
        QApplication.setOverrideCursor(QCursor(Qt.CursorShape.WaitCursor))
        try:
            from backend import bid_sim, native_bidder as nb
            from backend.bidding_systems import get_system
            hand = board.hands.get(seat)
            state = nb.parse_auction(seat=seat, dealer=board.dealer, auction=board.auction,
                                     vulnerability=board.vulnerability)
            res = bid_sim.compare_calls(state, hand, get_system(sys_name or 'SAYC'),
                                        [engine_bid, user_bid])
            txt = bid_sim.compare_text(res, user_bid.symbol(), engine_bid.symbol())
        except Exception as ex:
            txt = f"Could not run the comparison: {ex}"
        finally:
            QApplication.restoreOverrideCursor()
        box = QMessageBox(self)
        box.setWindowTitle(f"Why not {user_bid.symbol()}?")
        box.setText(txt)
        box.setModal(False)
        box.show()
        self._call_comparison_box = box

    @staticmethod
    def _current_pair_systems() -> tuple:
        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
            default = (getattr(prefs, 'native_bidding_system', '')
                       or 'SAYC') or 'SAYC'
            ns = (getattr(prefs, 'ns_bidding_system', '')
                  or default)
            ew = (getattr(prefs, 'ew_bidding_system', '')
                  or default)
            return ns, ew
        except Exception:
            return 'SAYC', 'SAYC'

    def _maybe_warn_card_blunder(self, seat: 'Seat', card: 'Card') -> bool:
        try:
            from backend.config import get_config_manager
            prefs = get_config_manager().config.preferences
            if not getattr(prefs, 'blunder_check_enabled', True):
                return True
        except Exception:
            pass

        if not getattr(self, '_blunder_warned_cards', None):
            self._blunder_warned_cards = set()
        key = (seat, card.to_str())
        if key in self._blunder_warned_cards:
            return True

        try:
            board = self.controller.board
            trick_cards = []
            if board.current_trick and board.current_trick.cards:
                trick_cards = list(board.current_trick.cards)
        except Exception:
            return True

        try:
            hand = board.hands.get(seat)
            lead_suit = (trick_cards[0].suit if trick_cards else None)
            if hand is None or not hand.cards:
                return True
            legal = [c for c in hand.cards
                     if lead_suit is None or c.suit == lead_suit]
            if not legal:
                legal = list(hand.cards)
            if len(legal) <= 1:
                return True
        except Exception:
            return True

        try:
            self.status_label.setText(
                "Checking for blunders (Monte-Carlo + DDS)…")
            QApplication.processEvents()
            resp = self.engine.get_mc_card_play(
                board, seat, trick_cards,
                num_samples=self.BLUNDER_MC_SAMPLES,
            )
        except Exception:
            return True
        finally:
            try:
                self.status_label.setText("")
            except Exception:
                pass

        if not resp or not getattr(resp, 'candidates', None):
            return True

        best = None
        user = None
        for cand in resp.candidates:
            c = getattr(cand, 'card', None)
            if c is None:
                continue
            if best is None or cand.score > best.score:
                best = cand
            if user is None and c == card:
                user = cand
        if best is None or user is None:
            return True

        loss = best.score - user.score
        if loss < self.BLUNDER_TRICK_THRESHOLD:
            return True

        biq_card, _ = self._biq_card_choice(board, seat, trick_cards)
        if biq_card is None or biq_card == card:
            return True
        biq = next((c for c in resp.candidates
                    if getattr(c, 'card', None) == biq_card), None)
        if biq is None:
            return True
        loss = biq.score - user.score
        if loss < self.BLUNDER_TRICK_THRESHOLD:
            return True
        best = biq

        self._blunder_warned_cards.add(key)
        return self._show_card_blunder_dialog(seat, card, best.card, loss)

    def _biq_card_choice(self, board, seat, trick_cards):
        key = (seat, sum(len(t.cards) for t in board.tricks),
               tuple(c.to_str() for c in trick_cards))
        cache = getattr(self, '_biq_card_cache', None)
        if cache is None or cache[0] != id(board):
            cache = self._biq_card_cache = (id(board), {})
        if key not in cache[1]:
            try:
                from backend import nopeek
                explain = {}
                card = nopeek.decide(board, seat, list(trick_cards),
                                     explain=explain)
                cache[1][key] = (card, explain.get("reason", ""))
            except Exception:
                return None, ""
        return cache[1][key]

    def _show_card_blunder_dialog(self, seat, user_card, best_card,
                                   trick_loss) -> bool:
        from PyQt6.QtWidgets import QMessageBox
        msg = QMessageBox(self)
        msg.setIcon(QMessageBox.Icon.NoIcon)
        msg.setWindowTitle("Possible blunder")
        msg.setTextFormat(Qt.TextFormat.RichText)
        msg.setText(
            f"<div style='font-size:22px; font-weight:bold; color:#000;'>"
            f"Playing {user_card.to_str()} from "
            f"{seat.to_char()} looks like a blunder.</div>"
            f"<div style='font-size:18px; color:#333; margin-top:10px;'>"
            f"Monte-Carlo + double-dummy says it loses about "
            f"<b>{trick_loss:.1f} trick"
            f"{'s' if trick_loss >= 1.5 else ''}</b> on average "
            f"compared with the best play.</div>"
            f"<div style='font-size:18px; color:#333; margin-top:8px;'>"
            f"Get a hint (BridgeIQ's recommendation + the AI's "
            f"explanation), or cancel and pick again? "
            f"Re-clicking the same card after dismissing this "
            f"dialog will commit your original play.</div>"
        )
        msg.setStyleSheet(
            "QMessageBox { background-color: #f0f0f0; }"
            "QMessageBox QLabel { color: #000;"
            " background-color: transparent; min-width: 720px;"
            " padding: 14px 10px; }"
            "QMessageBox QPushButton { font-size: 16px;"
            " padding: 8px 22px; min-width: 110px;"
            " background-color: #e0e0e0; color: #000;"
            " border: 1px solid #a0a0a0; border-radius: 3px; }"
            "QMessageBox QPushButton:hover { background-color: #d0d0d0; }"
            "QMessageBox QPushButton:pressed { background-color: #c0c0c0; }"
            "QMessageBox QPushButton:default { border: 2px solid #3070b0; }"
        )
        hint_btn = msg.addButton(
            "Hint", QMessageBox.ButtonRole.ActionRole)
        cancel_btn = msg.addButton(
            "Cancel (pick again)", QMessageBox.ButtonRole.RejectRole)
        msg.setDefaultButton(hint_btn)
        msg.exec()
        clicked = msg.clickedButton()
        if clicked is hint_btn:
            try:
                self._on_hint()
            except Exception:
                pass
        return False

    def _advance_game(self):
        self._maybe_reveal_dummy_after_lead()
        if self.controller.current_phase == 'bidding':
            self._advance_bidding()
        elif self.controller.current_phase == 'play':
            self._advance_play()
        elif self.controller.current_phase == 'waiting_next':
            self._handle_trick_complete()
        elif self.controller.current_phase == 'finished':
            self._show_result()
        self._refresh_hint_button_state()
        try:
            self._update_button_states()
        except Exception:
            pass

    def _refresh_hint_button_state(self):
        if not hasattr(self, 'hint_btn'):
            return
        try:
            self.hint_btn.setEnabled(self._is_local_user_turn())
        except Exception:
            pass

    def _advance_bidding(self):
        self.bidding_box.set_current_bidder(self.controller.current_seat)

        current_seat = self.controller.current_seat

        if self.network_controller.is_active:
            is_mine = self.network_controller.is_my_seat(current_seat)
            is_remote = self.network_controller.is_remote_seat(current_seat)
            if is_mine:
                self.bidding_box.set_enabled(True)
                self.status_label.setText(
                    f"Your bid ({current_seat.to_char()})"
                )
                return
            elif is_remote:
                self.bidding_box.set_enabled(False)
                self.status_label.setText(self._waiting_text(current_seat))
                return
            else:
                if self.network_controller.is_client:
                    self.bidding_box.set_enabled(False)
                    self.status_label.setText(self._waiting_text(current_seat))
                    return

        autoplay_active = self.autoplay_btn.isChecked()
        if self.controller.is_human_turn() and not autoplay_active:
            self.bidding_box.set_enabled(True)
            self.status_label.setText(
                f"Your bid ({current_seat.to_char()})"
            )
            QTimer.singleShot(0, self._maybe_popup_slam_simulation)
        else:
            if (getattr(self, '_one_player_active', False)
                    and not self._one_player_seat_known(current_seat)):
                self.bidding_box.set_enabled(True)
                self.status_label.setText(
                    f"One-Player: enter the bid {current_seat.to_char()} "
                    "made at the table.")
                return

            self.bidding_box.set_enabled(False)
            self.status_label.setText(
                f"Thinking ({current_seat.to_char()})..."
            )

            if self.engine_worker:
                self.engine_worker.request_bid(
                    self.controller.board, current_seat
                )

    def _advance_play(self):
        trick = self.controller.board.current_trick
        trick_info = f"cards={[c.to_str() for c in trick.cards]}, leader={trick.leader}" if trick else "None"
        self.bidding_box.set_enabled(False)

        if (self.controller.board.contract
                and self.table_view.declarer is None):
            self.table_view.human_controls_declarer = bool(
                getattr(self.controller, 'human_controls_declarer', False)
            )
            self._dummy_broadcasted_for_board = False
            self.table_view.setup_declarer_play(self.controller.board.contract)
            self.table_view.set_auction_complete("bidding finished")
            has_book_note = bool(
                getattr(self, 'book_note', None)
                and self.book_note.toPlainText().strip())
            self.right_panel.setVisible(has_book_note)
            self.bidding_box.setVisible(False)
            if has_book_note:
                self.analysis_label.setVisible(False)
                self.book_note.setVisible(True)
            self.next_deal_btn.setVisible(False)
            if (hasattr(self, "teaching_panel_action")
                    and self.teaching_panel_action.isChecked()):
                self._refresh_inferences_from_board()
            self.bid_info_dock.hide()
            try:
                self.table_view.set_left_inset(0)
            except Exception:
                pass

        self.table_view.update_tricks(
            self.controller.board.declarer_tricks,
            self.controller.board.defense_tricks
        )

        lead_suit = self.controller.get_lead_suit()

        for seat in Seat:
            self.table_view.set_hand_selectable(seat, False)

        current_seat = self.controller.current_seat
        is_human = self.controller.is_human_turn()
        autoplay_active = self.autoplay_btn.isChecked()

        if self.network_controller.is_active:
            declarer = self.controller.declarer
            dummy = self.controller.dummy

            actual_player = declarer if current_seat == dummy else current_seat


            if self.network_controller.is_my_seat(actual_player):
                self.table_view.set_hand_selectable(current_seat, True, lead_suit)
                if current_seat == dummy:
                    self.status_label.setText(f"Play dummy ({current_seat.to_char()})")
                else:
                    self.status_label.setText(f"Your play ({current_seat.to_char()})")
                return
            elif self.network_controller.is_remote_seat(actual_player):
                self.status_label.setText(self._waiting_text(current_seat))
                return
            else:
                if self.network_controller.is_client:
                    self.status_label.setText(self._waiting_text(current_seat))
                    return

        if (getattr(self, '_one_player_active', False)
                and not self._one_player_seat_known(current_seat)):
            self.status_label.setText(
                f"One-Player: enter the card {current_seat.to_char()} "
                "played at the table.")
            QTimer.singleShot(
                0,
                lambda s=current_seat:
                    self._one_player_run_card_entry(s))
            return

        if is_human and not autoplay_active:
            self.table_view.set_hand_selectable(
                current_seat, True, lead_suit
            )
            self.status_label.setText(
                f"Your play ({current_seat.to_char()})"
            )
        else:
            self.status_label.setText(
                f"Thinking ({current_seat.to_char()})..."
            )

            if self.engine_worker:
                trick_cards = []
                if self.controller.board.current_trick:
                    trick_cards = self.controller.board.current_trick.cards
                started = self.engine_worker.request_card(
                    self.controller.board, current_seat, trick_cards
                )
                if not started:
                    QTimer.singleShot(200, self._advance_play)
                else:
                    self._engine_card_token = (
                        getattr(self, '_engine_card_token', 0) + 1
                    )
                    self._engine_card_seat = current_seat
                    token = self._engine_card_token
                    QTimer.singleShot(
                        20_000,
                        lambda t=token, s=current_seat:
                            self._engine_card_watchdog(t, s)
                    )
            else:
                pass

    def _engine_card_watchdog(self, token: int, seat: 'Seat'):
        if getattr(self, '_engine_card_token', 0) != token:
            return
        if self.controller.current_phase != 'play':
            return
        if self.controller.current_seat != seat:
            return

        report_path = None
        try:
            report_path = self._capture_engine_freeze_report(seat)
        except Exception as e:
            print(f"[engine watchdog] freeze report capture failed: {e!r}",
                  flush=True)

        hand = self.controller.board.hands.get(seat)
        if not hand or not hand.cards:
            return
        try:
            lead_suit = self.controller.get_lead_suit()
        except Exception:
            lead_suit = None
        if lead_suit is not None:
            same_suit = [c for c in hand.cards if c.suit == lead_suit]
            card = same_suit[0] if same_suit else hand.cards[0]
        else:
            card = hand.cards[0]
        print(f"[engine watchdog] {seat.to_char()} timed out; "
              f"playing {card.to_str()} as fallback", flush=True)
        try:
            self.table_view.play_card_to_trick(seat, card)
            self.controller.play_card(card)
            if (self.network_controller.is_active
                    and self.network_controller.is_server):
                self.network_controller.broadcast_card(seat, card)
        except Exception as e:
            print(f"[engine watchdog] fallback play failed: {e!r}", flush=True)
            return
        msg = f"Engine timeout for {seat.to_char()} — fallback played."
        if report_path:
            msg += f"  Freeze report: {report_path}"
        self.status_label.setText(msg)
        QTimer.singleShot(200, self._advance_game)

    def _capture_engine_freeze_report(self, seat: 'Seat') -> str:
        import os
        import sys
        import datetime
        import traceback as tb_mod
        from pathlib import Path

        ts = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
        try:
            log_dir = Path(self.game_logger.log_dir).parent / "freeze_reports"
        except Exception:
            log_dir = Path(os.path.expanduser(
                "~/.bridgeIQ/freeze_reports"))
        log_dir.mkdir(parents=True, exist_ok=True)
        path = log_dir / f"freeze-{ts}-{seat.to_char()}.txt"

        lines = []
        lines.append(f"BridgeIQ engine-freeze report")
        lines.append(f"timestamp:   {datetime.datetime.now().isoformat()}")
        lines.append(f"pid:         {os.getpid()}")
        lines.append(f"frozen seat: {seat.to_char()}")

        try:
            board = self.controller.board
            lines.append("")
            lines.append("=== Game state ===")
            lines.append(f"board #:       {getattr(board, 'board_number', '?')}")
            lines.append(f"dealer:        {board.dealer.to_char() if board else '?'}")
            lines.append(f"vulnerability: "
                         f"{board.vulnerability.name if board else '?'}")
            lines.append(f"current phase: {self.controller.current_phase}")
            lines.append(f"current seat:  "
                         f"{self.controller.current_seat.to_char() if self.controller.current_seat else '?'}")
            if self.controller.declarer is not None:
                lines.append(f"declarer:      {self.controller.declarer.to_char()}")
            if self.controller.dummy is not None:
                lines.append(f"dummy:         {self.controller.dummy.to_char()}")
            if board and board.contract:
                lines.append(f"contract:      {board.contract.to_str()} "
                             f"by {board.contract.declarer.to_char()}")
            lines.append("")
            lines.append("Hands (current):")
            from backend.models import Suit as _Suit
            for s in [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]:
                h = board.hands.get(s) if board else None
                if h is None:
                    lines.append(f"  {s.to_char()}: (unknown)")
                    continue
                suit_strs = []
                for suit in [_Suit.SPADES, _Suit.HEARTS,
                             _Suit.DIAMONDS, _Suit.CLUBS]:
                    cards = sorted([c for c in h.cards if c.suit == suit],
                                   key=lambda c: c.rank)
                    sym = {_Suit.SPADES: 'S', _Suit.HEARTS: 'H',
                           _Suit.DIAMONDS: 'D', _Suit.CLUBS: 'C'}[suit]
                    text = ''.join(c.rank.to_char() for c in cards) or '-'
                    suit_strs.append(f"{sym}:{text}")
                lines.append(f"  {s.to_char()}: {' '.join(suit_strs)}")
            ct = getattr(board, 'current_trick', None) if board else None
            if ct and ct.cards and ct.leader is not None:
                played = []
                for j, card in enumerate(ct.cards):
                    p_seat = Seat((ct.leader.value + j) % 4)
                    played.append(f"{p_seat.to_char()}:{card.to_str()}")
                lines.append(f"current trick: {' '.join(played)}  "
                             f"(leader {ct.leader.to_char()})")
            tricks = getattr(board, 'tricks', []) if board else []
            lines.append(f"tricks completed: {len(tricks)}")
            if board and board.auction:
                bidder = board.dealer
                auction = []
                for bid in board.auction:
                    auction.append(f"{bidder.to_char()}:{bid.to_str()}")
                    bidder = bidder.next()
                lines.append("auction: " + " ".join(auction))
        except Exception as e:
            lines.append(f"(game-state capture failed: {e!r})")

        try:
            prefs = self.config_manager.config.preferences
            lines.append("")
            lines.append("=== Preferences ===")
            for attr in ('use_monte_carlo_play', 'use_double_dummy_play',
                         'bidding_engine', 'native_bidding_system',
                         'nosearch'):
                if hasattr(prefs, attr):
                    lines.append(f"  {attr}: {getattr(prefs, attr)}")
        except Exception as e:
            lines.append(f"(prefs capture failed: {e!r})")

        lines.append("")
        lines.append("=== Python thread stacks (sys._current_frames) ===")
        try:
            import threading
            tid_to_name = {t.ident: t.name for t in threading.enumerate()}
            for tid, frame in sys._current_frames().items():
                name = tid_to_name.get(tid, f"tid {tid}")
                lines.append("")
                lines.append(f"--- Thread: {name} (tid {tid}) ---")
                stack = tb_mod.format_stack(frame)
                lines.extend(s.rstrip() for s in stack)
        except Exception as e:
            lines.append(f"(thread-stack capture failed: {e!r})")

        lines.append("")
        lines.append("=== Native backtrace (gdb -batch) ===")
        try:
            import shutil
            import subprocess
            if shutil.which('gdb') is None:
                lines.append("(gdb not installed — skipped)")
            else:
                gdb_cmd = [
                    'gdb', '-p', str(os.getpid()), '-batch',
                    '-ex', 'set pagination off',
                    '-ex', 'thread apply all bt',
                    '-ex', 'detach',
                ]
                r = subprocess.run(gdb_cmd, capture_output=True,
                                   text=True, timeout=10)
                if r.returncode == 0 and r.stdout:
                    lines.append(r.stdout)
                else:
                    err = (r.stderr or '').splitlines()[:5]
                    lines.append(
                        "(gdb attach failed — likely "
                        "/proc/sys/kernel/yama/ptrace_scope blocks "
                        "self-attach. Run\n"
                        "   echo 0 | sudo tee /proc/sys/kernel/yama/"
                        "ptrace_scope\n"
                        "to allow gdb here for the next freeze.)\n"
                        "stderr head:\n  " + "\n  ".join(err))
        except subprocess.TimeoutExpired:
            lines.append("(gdb attach timed out after 10s — skipped)")
        except Exception as e:
            lines.append(f"(gdb attach failed: {e!r})")

        try:
            path.write_text("\n".join(lines) + "\n")
        except Exception as e:
            print(f"[freeze report] write failed: {e!r}", flush=True)
            return ""
        print(f"[engine watchdog] freeze report saved to {path}",
              flush=True)
        return str(path)

    def _handle_trick_complete(self):
        winner = self.controller.get_trick_winner()
        if winner is None:
            return

        self.table_view.show_trick_winner(winner)
        self.table_view.update_tricks(
            self.controller.board.declarer_tricks,
            self.controller.board.defense_tricks
        )

        human_side_won = self._winner_is_local_partnership(winner)

        if self.network_controller.is_active:
            last_trick = (self.controller.board.tricks[-1]
                          if self.controller.board.tricks else None)
            if last_trick and len(last_trick.cards) == 4:
                last_player_seat = Seat((last_trick.leader.value + 3) % 4)
                declarer = self.controller.declarer
                dummy = self.controller.dummy
                actual_player = (declarer if last_player_seat == dummy
                                 else last_player_seat)
                remote_played_last = self.network_controller.is_remote_seat(
                    actual_player
                )
                if remote_played_last:
                    self.next_card_btn.setEnabled(False)
                    who = ("partner"
                           if self.network_controller.client_role == "partner"
                           else "opponent")
                    self.status_label.setText(
                        f"Trick won by {winner.to_char()}. Waiting for {who}..."
                    )
                    return

                if human_side_won or self.autoplay_btn.isChecked():
                    self.next_card_btn.setEnabled(True)
                    self.status_label.setText(f"Trick won by {winner.to_char()}.")
                    QTimer.singleShot(NETWORK_TRICK_SHOW_MS, self._on_next_card)
                else:
                    self.next_card_btn.setEnabled(True)
                    self.status_label.setText(
                        f"Trick won by {winner.to_char()}. "
                        "Press Next card (or Space)."
                    )
                return

        if (hasattr(self, "auto_claim_action")
                and self.auto_claim_action.isChecked()
                and self._maybe_offer_claim(winner)):
            return

        if human_side_won or self.autoplay_btn.isChecked():
            self.next_card_btn.setEnabled(False)
            self.status_label.setText(f"Trick won by {winner.to_char()}.")
            QTimer.singleShot(400, self._on_next_card)
        else:
            self.next_card_btn.setEnabled(True)
            self.status_label.setText(
                f"Trick won by {winner.to_char()}. Press Next card (or Space)."
            )

    def _maybe_offer_claim(self, winner: Seat) -> bool:
        try:
            claim = self.engine.can_claim_remaining(
                self.controller.board)
        except Exception:
            return False
        if claim is None:
            return False
        ns = "North-South" if claim.claimer_side == "NS" else "East-West"
        reply = QMessageBox.question(
            self, "Claim",
            f"{ns} make the rest ({claim.tricks_to_claim} tricks).\n\n"
            "Skip the remaining cardplay?",
            QMessageBox.StandardButton.Ok
            | QMessageBox.StandardButton.Cancel,
            QMessageBox.StandardButton.Ok)
        if reply != QMessageBox.StandardButton.Ok:
            return False
        board = self.controller.board
        board.declarer_tricks = claim.declarer_side_tricks
        board.defense_tricks = claim.defense_side_tricks
        self.controller.current_phase = 'finished'
        self.table_view.update_tricks(
            board.declarer_tricks, board.defense_tricks)
        self.status_label.setText(
            f"Claim accepted — {ns} took the rest.")
        QTimer.singleShot(400, self._show_result)
        return True

    def _winner_is_local_partnership(self, winner: Seat) -> bool:
        if self.network_controller.is_active:
            try:
                if self.network_controller.is_my_seat(winner):
                    return True
                my_seats = list(self.network_controller.my_seats or [])
                if my_seats and any(s.partner() == winner for s in my_seats):
                    return True
            except Exception:
                pass
            return False
        return bool(self.controller._human_controls_seat(winner))

    def _play_story(self, board) -> str:
        try:
            from backend import play_narrator, dd_cards
            from backend.models import Suit
            steps = play_narrator.narrate_board(board)
            c = board.contract
            trump = None if c is None or c.suit == Suit.NOTRUMP else c.suit
            orig = getattr(self, "original_hands", None) or {}
            lost = dd_cards.tricks_lost(orig, list(board.tricks), trump) if orig else []
            key = {(x["trick"], x["seat"], x["card"].suit, x["card"].rank): x["lost"] for x in lost}
            for st in steps:
                k = key.pop((st.trick, st.seat, st.card.suit, st.card.rank), 0)
                if k:
                    st.notes.append(f"<span style='color:#c0392b'>gave away {k} trick{'s' if k > 1 else ''}"
                                    f" (double dummy)</span>")
            html = play_narrator.story_html(steps)
            ours = {c.declarer, c.declarer.partner()} if c is not None else set()
            rest = [x for x in lost if (x["trick"], x["seat"], x["card"].suit, x["card"].rank) in key]
            defence = [x for x in rest if x["seat"] not in ours]
            decl_other = [x for x in rest if x["seat"] in ours]
            if decl_other:
                html += "<br>" + "<br>".join(
                    f"Trick {x['trick']}: {x['seat'].name.title()} {x['card'].to_str()} gave away {x['lost']} (double dummy)"
                    for x in decl_other)
            if defence:
                html += "<br><b>Defence:</b> " + "; ".join(
                    f"trick {x['trick']} {x['seat'].name.title()} {x['card'].to_str()} -{x['lost']}" for x in defence)
            return html
        except Exception:
            return ""

    def _wire_end_of_hand_dialog(self, dialog):
        try:
            dialog.review_requested.connect(self._on_review)
        except Exception:
            pass
        try:
            dialog.score_requested.connect(self._on_show_scores)
        except Exception:
            pass
        try:
            dialog.repeat_requested.connect(self._on_repeat_deal)
        except Exception:
            pass

        help_handler = getattr(self, '_on_show_help', None)
        if callable(help_handler):
            try:
                dialog.help_requested.connect(help_handler)
            except Exception:
                pass

        try:
            dialog.generate_closed_room_requested.connect(
                self._on_dialog_generate_closed_room)
        except Exception:
            pass
        if not self._refprog_available():
            for attr in ("gen_closed_btn",):
                b = getattr(dialog, attr, None)
                if b is not None:
                    b.hide()

        try:
            dialog.claude_analysis_requested.connect(
                self._on_dialog_claude_analysis)
        except Exception:
            pass
        if not self._claude_enabled():
            b = getattr(dialog, "claude_btn", None)
            if b is not None:
                b.hide()

        try:
            dialog.next_deal_requested.connect(self._on_next_deal)
        except Exception:
            pass

    def _dismiss_end_of_hand_dialogs(self):
        for d in list(getattr(self, '_end_of_hand_dialogs', []) or []):
            try:
                d.close()
            except Exception:
                pass
        self._end_of_hand_dialogs = []

    def _show_end_of_hand_dialog(self, dialog):
        from PyQt6.QtCore import Qt as _Qt
        try:
            dialog.setParent(self)
            dialog.setWindowFlags(
                _Qt.WindowType.Window
                | _Qt.WindowType.WindowTitleHint
                | _Qt.WindowType.WindowSystemMenuHint
                | _Qt.WindowType.WindowCloseButtonHint)
            dialog.setModal(False)
        except Exception:
            pass
        dialog.adjustSize()
        try:
            ds = dialog.sizeHint()
            g = self.frameGeometry()
            x = g.x() + max(0, (g.width() - ds.width()) // 2)
            y = g.y() + max(0, (g.height() - ds.height()) // 3)
            dialog.move(x, y)
        except Exception:
            pass
        dialog.show()
        dialog.raise_()
        try:
            dialog.activateWindow()
        except Exception:
            pass
        if not hasattr(self, '_end_of_hand_dialogs'):
            self._end_of_hand_dialogs = []
        survivors = []
        for d in self._end_of_hand_dialogs:
            try:
                if d is not dialog and d.isVisible():
                    d.close()
            except RuntimeError:
                pass
        survivors.append(dialog)
        self._end_of_hand_dialogs = survivors

    def _on_dialog_generate_closed_room(self):
        if self.controller.board is None:
            return
        self._launch_refprog_harness(self.controller.board, closed_room=True)
        self.status_label.setText(
            "Launched closed-room harness — external program N/S, biq E/W. Follow "
            "the steps, then Extras → Ingest External Closed Room for the swing."
        )

    def _on_send_current_to_harness(self):
        if self.controller.board is None:
            QMessageBox.information(
                self, "No deal",
                "Start a deal first — there's nothing to send.")
            return
        bde_path = self._write_current_deal_as_bde(self.controller.board)
        self._launch_refprog_harness(self.controller.board)
        if bde_path is not None:
            self.status_label.setText(
                f"Wrote {os.path.basename(bde_path)} to OWN-DEALS/. "
                f"In the external program: Own Deals → Open → pick that file."
            )
        else:
            self.status_label.setText(
                "Launched GUI harness with the current deal."
            )

    def _write_current_deal_as_bde(self, board) -> Optional[str]:
        import os
        from backend import refprog
        install = refprog.refprog_install_dir()
        own_dir = (str(install / refprog.profile().get("own_deals_subdir", "DATA/OWN-DEALS"))
                   if install is not None else None)
        if own_dir is None or not os.path.isdir(own_dir):
            return None
        hands_src = self.original_hands or board.hands
        if not all(s in hands_src and len(hands_src[s].cards) == 13 for s in Seat):
            return None

        rank_chars = {0: 'A', 1: 'K', 2: 'Q', 3: 'J', 4: 'T',
                      5: '9', 6: '8', 7: '7', 8: '6',
                      9: '5', 10: '4', 11: '3', 12: '2'}
        suit_chars = {Suit.SPADES: 'S', Suit.HEARTS: 'H',
                      Suit.DIAMONDS: 'D', Suit.CLUBS: 'C'}
        VULN_TO_BDE = {'None': '---', 'N-S': 'N/S',
                       'E-W': 'E/W', 'Both': 'All'}
        DEALER_TO_BDE = {'N': 'North', 'E': 'East',
                         'S': 'South', 'W': 'West'}

        def _suit_line(cards_for_suit):
            ranks = sorted((c.rank.value for c in cards_for_suit))
            return ' '.join(rank_chars[r] for r in ranks) or '-'

        def _seat_suits(seat):
            cards = hands_src[seat].cards
            return {
                Suit.SPADES:   [c for c in cards if c.suit == Suit.SPADES],
                Suit.HEARTS:   [c for c in cards if c.suit == Suit.HEARTS],
                Suit.DIAMONDS: [c for c in cards if c.suit == Suit.DIAMONDS],
                Suit.CLUBS:    [c for c in cards if c.suit == Suit.CLUBS],
            }

        n = _seat_suits(Seat.NORTH)
        e = _seat_suits(Seat.EAST)
        s = _seat_suits(Seat.SOUTH)
        w = _seat_suits(Seat.WEST)
        suit_order = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]

        label = f"BB-board-{board.board_number}"
        dealer = DEALER_TO_BDE.get(board.dealer.to_char(), 'North')
        vuln = VULN_TO_BDE.get(board.vulnerability.value, '---')

        out = []
        out.append("DOCTYPE: BDL 7.1")
        out.append('.description.eng = "Relayed from bridgeIQ"')
        out.append("")
        out.append(f"Deal         :   {label}")
        out.append(f"Dealer       :   {dealer}")
        out.append(f"Vuln         :   {vuln}")
        out.append(f"Cards        :                  {_suit_line(n[suit_order[0]])}")
        for su in suit_order[1:]:
            out.append(f"             :                  {_suit_line(n[su])}")
        for su in suit_order:
            wcol = _suit_line(w[su])
            ecol = _suit_line(e[su])
            out.append(f"             :   {wcol:<30}{ecol}")
        for su in suit_order:
            out.append(f"             :                  {_suit_line(s[su])}")
        out.append("")
        out.append("*********************************************************")

        path = os.path.join(own_dir, "BRIDGEIQ_RELAY.BDE")
        try:
            with open(path, "w", encoding="latin-1") as f:
                f.write("\n".join(out) + "\n")
        except Exception as ex:
            print(f"[bde write] failed: {ex!r}", flush=True)
            return None
        return path

    def _on_dialog_claude_analysis(self):
        self._maybe_run_pending_claude()

    def _show_result(self):
        board = self.controller.board
        QTimer.singleShot(900, self.sgw_board_finished)

        self.next_card_btn.setEnabled(False)
        self.next_deal_btn.setVisible(True)
        self.right_panel.setVisible(True)

        self.table_view.update_tricks(
            board.declarer_tricks,
            board.defense_tricks
        )

        try:
            self.table_view.clear_trick()
        except Exception:
            pass
        try:
            if self.original_hands:
                self.table_view.show_end_of_hand_view(
                    self.original_hands,
                    list(board.tricks) if board.tricks else [],
                )
        except Exception as ex:
            print(f"end-of-hand view failed: {ex!r}", flush=True)
        try:
            self.table_view.hide_all_hands()
        except Exception as ex:
            print(f"hide_all_hands failed: {ex!r}", flush=True)

        if board.is_passed_out():
            self.status_label.setText("Passed out")
            self.analysis_label.setText("All four players passed.\nNo score.")

            if self.teams_match is not None:
                dialog = PassedOutDialog(self)
                dialog.exec()
            return

        contract = board.contract
        tricks = board.declarer_tricks
        vulnerable = board.vulnerability.is_vulnerable(contract.declarer)

        score = self.engine.calculate_score(contract, tricks, vulnerable)

        result_str = ""
        target = contract.target_tricks()
        if tricks >= target:
            overtricks = tricks - target
            if overtricks == 0:
                result_str = "Made"
            else:
                result_str = f"+{overtricks}"
        else:
            undertricks = target - tricks
            result_str = f"-{undertricks}"

        text = f"Contract: {contract.to_str()} by {contract.declarer.to_char()}\n"
        text += f"Result: {tricks} tricks ({result_str})\n"
        text += f"Score: {score:+d}\n"

        self.analysis_label.setText(text)
        self.status_label.setText(f"Deal complete: {contract.to_str()} {result_str}")

        try:
            rubber = getattr(self, 'rubber_score', None)
            if rubber is not None and not rubber.rubber_complete:
                rubber.add_hand_result(
                    contract=contract,
                    tricks_made=tricks,
                    declarer_is_ns=contract.declarer.is_ns(),
                )
                rd = getattr(self, '_rubber_dialog', None)
                if rd is not None:
                    try:
                        if rd.isVisible():
                            rd.refresh()
                    except RuntimeError:
                        self._rubber_dialog = None
        except Exception as ex:
            print(f"[rubber] auto-add failed: {ex!r}", flush=True)

        if self.teams_match is not None and self.match_controller is not None:
            self.match_controller.complete_open_room(board.board_number, board)

            self._closed_room_result = None
            if self._closed_room_async_started != board.board_number:
                self.status_label.setText("Running closed room...")
                QApplication.processEvents()
                self.match_controller.start_closed_room_async(
                    board.board_number,
                    callback=self._on_closed_room_complete
                )
            else:
                self.status_label.setText("Joining closed room (4 biq bots)...")
                QApplication.processEvents()
            self._closed_room_async_started = None

            if not self.match_controller.wait_for_closed_room(
                    board.board_number, timeout_ms=60000):
                print("Closed room timeout", flush=True)

            ns_score = score if contract.declarer.is_ns() else -score

            imp_swing = None
            if self.match_controller.is_board_complete(board.board_number):
                imp_swing = self.teams_match.get_imp_swing(board.board_number)

            dialog = EndOfHandDialog(
                contract_str=contract.to_str(),
                declarer=contract.declarer.to_char(),
                result_str=result_str,
                score=ns_score,
                imp_swing=imp_swing,
                is_teams_match=True,
                parent=self,
                play_story=self._play_story(board)
            )
            dialog.view_other_table.connect(self._on_view_teams_score)
            flow = getattr(self, 'flow', None)
            if flow is not None:
                dialog.compare_requested.connect(lambda: flow.show_view("compare"))
                dialog.dd_review_requested.connect(lambda: flow.show_view("compare", dd=True))
            self._wire_end_of_hand_dialog(dialog)
            self._show_end_of_hand_dialog(dialog)
        else:
            ns_score_sp = score if contract.declarer.is_ns() else -score
            sp_dialog = EndOfHandDialog(
                contract_str=contract.to_str(),
                declarer=contract.declarer.to_char(),
                result_str=result_str,
                score=ns_score_sp,
                imp_swing=None,
                is_teams_match=False,
                parent=self,
                play_story=self._play_story(board)
            )
            self._wire_end_of_hand_dialog(sp_dialog)
            self._show_end_of_hand_dialog(sp_dialog)

        if not (self.network_controller.is_active
                and not self.network_controller.is_server):
            try:
                self.game_logger.log_hand(board, self.original_hands)
            except Exception as e:
                print(f"Error logging hand: {e}", flush=True)

        try:
            ns_score = score if contract.declarer.is_ns() else -score
            ew_score = -ns_score

            hands_for_pavlicek = self.original_hands or board.hands
            try:
                pavlicek_id = format_deal_base72(deal_to_number(hands_for_pavlicek))
            except Exception:
                pavlicek_id = ""

            ns_sys_name, ew_sys_name = self._current_pair_systems()
            from backend.models import BenBoardRun, BenTable
            board_run = BenBoardRun(
                table=BenTable.OPEN,
                board_number=board.board_number,
                pavlicek_id=pavlicek_id,
                original_hands=self.original_hands or board.hands,
                auction=list(board.auction) if board.auction else [],
                tricks=list(board.tricks) if board.tricks else [],
                contract=contract,
                declarer_tricks=tricks,
                ns_score=ns_score,
                ew_score=ew_score,
                played=True,
                ns_bidding_system=ns_sys_name,
                ew_bidding_system=ew_sys_name,
                vulnerability=getattr(board, "vulnerability", None),
            )

            result = BoardResult(
                board_number=board.board_number,
                pavlicek_id=pavlicek_id,
                dealer=board.dealer,
                vulnerability=board.vulnerability,
                contract=contract,
                declarer=contract.declarer,
                tricks_made=tricks,
                ns_score=ns_score,
                ew_score=ew_score,
                board_run=board_run,
            )
            self.scoring_table.add_result(result)
            self._apply_field_comparison(result)
        except Exception as e:
            print(f"Error adding to scoring table: {e}", flush=True)

        is_guest = (self.network_controller.is_active
                    and not self.network_controller.is_server)
        if self.teams_match is None and self.match_controller is None:
            if not is_guest:
                self._claude_pending = {
                    'board': board,
                    'contract': contract,
                    'tricks': tricks,
                    'result_str': result_str,
                    'score': score,
                    'analyzed': False,
                }
            sd = getattr(self, '_scores_dialog', None)
            try:
                if sd is not None and sd.isVisible() and hasattr(sd, '_populate_table'):
                    sd._populate_table()
            except RuntimeError:
                self._scores_dialog = None

    def _launch_refprog_harness(self, board, closed_room: bool = False):
        import os
        import subprocess
        try:
            hands = self.original_hands or board.hands
            if not all(s in hands and len(hands[s].cards) == 13 for s in Seat):
                return
            code = int_to_base72(deal_to_number(hands))
            script = os.path.normpath(os.path.join(
                os.path.dirname(__file__), "..", "..", "..", "bridgeHarness.sh"
            ))
            if not os.path.isfile(script):
                return
            dealer_char = board.dealer.to_char()
            vuln_map = {
                'None': 'None',
                'N-S':  'NS',
                'E-W':  'EW',
                'Both': 'Both',
            }
            vuln_token = vuln_map.get(board.vulnerability.value, 'None')
            cmd = [script, "--base72", code,
                   "--dealer", dealer_char,
                   "--vuln", vuln_token]
            if closed_room:
                cmd.append("--closed-room")
            subprocess.Popen(
                cmd,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                start_new_session=True,
            )
        except Exception as e:
            print(f"[refprog harness] launch failed: {e}", flush=True)

    def _show_claude_hand_analysis(self, board, contract, tricks, result_str, score):
        if not self._claude_enabled():
            self._claude_disabled_notice()
            return
        import shutil
        import subprocess
        import threading
        from PyQt6.QtWidgets import (QDialog, QVBoxLayout, QLabel, QPushButton,
                                      QScrollArea, QProgressBar)
        from PyQt6.QtGui import QFont
        from PyQt6.QtCore import QTimer

        try:
            hands_for_pavlicek = self.original_hands or board.hands
            if all(s in hands_for_pavlicek for s in Seat):
                cache_pavlicek = format_deal_base72(deal_to_number(hands_for_pavlicek))
            else:
                cache_pavlicek = ""
        except Exception:
            cache_pavlicek = ""
        cache_key = (board.board_number, cache_pavlicek)
        cached = self._claude_hand_logs.get(cache_key)
        if cached is not None:
            self._show_annotated_bdl_dialog(
                title="AI Analysis (cached)",
                bdl_text=cached.get('bdl', ''),
                claude_text=cached.get('claude', ''),
                error=False,
            )
            return

        seat_names = {Seat.NORTH: 'N', Seat.EAST: 'E', Seat.SOUTH: 'S', Seat.WEST: 'W'}
        suit_symbols = {Suit.SPADES: 'S', Suit.HEARTS: 'H', Suit.DIAMONDS: 'D',
                        Suit.CLUBS: 'C', Suit.NOTRUMP: 'NT'}

        from .game_logger import build_bdl_snapshot
        deal_id = ""
        try:
            hands_for_pavlicek = self.original_hands or board.hands
            if all(s in hands_for_pavlicek for s in Seat):
                deal_id = format_deal_base72(deal_to_number(hands_for_pavlicek))
        except Exception:
            deal_id = ""

        result_summary = (
            f"Result: {tricks} tricks ({result_str}), declarer-side score "
            f"{score:+d}."
        )
        full = [t for t in (board.tricks or []) if len(t.cards) == 4]
        if contract is not None and 0 < len(full) < 13:
            won = sum(1 for t in full if t.winner is not None
                      and t.winner.is_ns() == contract.declarer.is_ns())
            result_summary += (f" The play record stops after trick {len(full)} because the hand was "
                               f"CLAIMED: declarer had {won} tricks and took {tricks - won} of the last "
                               f"{13 - len(full)}. The result above is the real result.")
        hand_text = build_bdl_snapshot(
            board,
            original_hands=self.original_hands,
            viewer_seat=None,
            phase='finished',
            dummy_visible_to_viewer=True,
            contract=contract,
            result_summary=result_summary,
            deal_id=deal_id,
        ) + "\n"

        closed_run = None
        imp_swing = None
        for r in self.scoring_table.results:
            if r.board_number != board.board_number:
                continue
            if (r.notes and "Closed room" in r.notes
                    and r.board_run is not None
                    and getattr(r.board_run, 'played', False)):
                closed_run = r.board_run
                break

        closed_summary = ""
        hand_verdict = ""
        if closed_run and closed_run.contract:
            c_target = closed_run.contract.target_tricks()
            c_diff = closed_run.declarer_tricks - c_target
            c_result = f"+{c_diff}" if c_diff > 0 else ("=" if c_diff == 0 else str(c_diff))
            ns_open = score if contract.declarer.is_ns() else -score
            ns_diff = ns_open - closed_run.ns_score
            from backend.ai_analysis import room_verdict
            hand_verdict = room_verdict(ns_open, closed_run.ns_score)
            from backend.scoring import diff_to_imps
            try:
                imp_swing = diff_to_imps(ns_diff)
            except Exception:
                imp_swing = None
            closed_summary = (
                f"\nClosed room: "
                f"{closed_run.contract.to_str()} by {closed_run.contract.declarer.to_char()}, "
                f"{closed_run.declarer_tricks} tricks ({c_result}), "
                f"NS {closed_run.ns_score:+d}"
            )
            if imp_swing is not None:
                closed_summary += (
                    f"\nIMP swing of open vs closed (NS perspective): "
                    f"{imp_swing:+d}"
                )
            closed_summary += "\n"
        hand_text += closed_summary

        hand_lost = {}
        from backend import ai_analysis as ai
        try:
            from .dialogs import dd_review
            dd_lines = []
            rooms = [("Open room", self.original_hands or {}, list(board.tricks or []), contract)]
            if closed_run and closed_run.contract and getattr(closed_run, 'original_hands', None):
                rooms.append(("Closed room", closed_run.original_hands,
                              list(closed_run.tricks or []), closed_run.contract))
            for label, hands_, tricks_, contract_ in rooms:
                lost_ = dd_review.compute_lost(hands_, tricks_, contract_)
                if lost_ is not None:
                    hand_lost["open" if label == "Open room" else "closed"] = lost_
                for d in lost_:
                    dd_lines.append(ai.dd_fact_line(
                        label, d['trick'], d['seat'].to_char(), d['card'].to_str(), d['lost'],
                        ', '.join(c.to_str() for c in d['best']), contract_.declarer.to_char()))
                    dd_lines += ["      " + x for x in
                                 dd_review.why_lines(hands_, tricks_, contract_, d)]
            if dd_lines:
                hand_text += ("\nDouble-dummy solver facts (exact; every card not listed was "
                              "double-dummy optimal; do not contradict them, explain them; a "
                              "finesse works only when the finessing card plays after the "
                              "defender holding the honour). " + dd_review.DD_LINE_NOTE
                              + "\n" + "\n".join(dd_lines) + "\n")
        except Exception as e:
            print(f"[claude] dd facts failed: {e}", flush=True)

        from .teaching_view import instrumentation_summary
        instr_summary = ""
        closed_instr = ""
        try:
            decl = contract.declarer if contract is not None else None
            dmy = decl.partner() if decl is not None else None
            if self.original_hands and decl is not None:
                instr_summary = instrumentation_summary(
                    self.original_hands, board, contract, decl, dmy)
        except Exception as e:
            print(f"[claude] open-room instrumentation failed: {e}", flush=True)
        if closed_run and closed_run.contract and getattr(closed_run, 'original_hands', None):
            try:
                from backend.models import BoardState as _BS, Hand as _H
                cb = _BS(board_number=closed_run.board_number, dealer=board.dealer,
                         vulnerability=board.vulnerability,
                         hands={s: _H(cards=[]) for s in Seat})
                cb.tricks = list(closed_run.tricks or [])
                cb.contract = closed_run.contract
                cdecl = closed_run.contract.declarer
                cdmy = cdecl.partner() if cdecl is not None else None
                closed_instr = instrumentation_summary(
                    closed_run.original_hands, cb, closed_run.contract, cdecl, cdmy)
            except Exception as e:
                print(f"[claude] closed-room instrumentation failed: {e}", flush=True)

        try:
            _pf = self.config_manager.config.preferences
            open_ns_sys = (_pf.ns_bidding_system or _pf.native_bidding_system or "SAYC")
            open_ew_sys = (_pf.ew_bidding_system or _pf.native_bidding_system or "SAYC")
        except Exception:
            open_ns_sys = open_ew_sys = "SAYC"
        closed_ns_sys = (getattr(closed_run, 'ns_bidding_system', '') or "?") if closed_run else ""
        closed_ew_sys = (getattr(closed_run, 'ew_bidding_system', '') or "?") if closed_run else ""
        systems_text = (f"Open room systems — N/S: {open_ns_sys}, E/W: {open_ew_sys}."
                        + (f" Closed room systems — N/S: {closed_ns_sys}, E/W: {closed_ew_sys}."
                           if closed_run else ""))

        human_seats = [f"{seat_names[s]} ({p.name})"
                       for s, p in self.controller.players.items()
                       if p.player_type == PlayerType.HUMAN]
        human_desc = ", ".join(human_seats) if human_seats else "South"

        try:
            for seat in Seat:
                hw = self.table_view.hand_widgets.get(seat)
                if hw:
                    hw.clear()
            last_trick = board.tricks[-1] if board.tricks else None
            if last_trick and len(last_trick.cards) == 4:
                self.table_view.clear_trick()
                for i, card in enumerate(last_trick.cards):
                    seat = Seat((last_trick.leader.value + i) % 4)
                    is_winner = (seat == last_trick.winner)
                    self.table_view.play_card_to_trick(seat, card, is_winner)
            QApplication.processEvents()
        except Exception:
            pass

        pidfile = None
        pid_dir = os.environ.get('CRITIQUE_PID_DIR')
        if pid_dir:
            try:
                os.makedirs(pid_dir, exist_ok=True)
                pidfile = os.path.join(pid_dir, f"{os.getpid()}-{id(board)}.pid")
                with open(pidfile, 'w') as f:
                    f.write(str(os.getpid()))
            except Exception:
                pidfile = None

        from backend import ai_analysis as ai
        has_closed = bool(closed_run and closed_run.contract)
        comparison_note = ""
        if has_closed:
            comparison_note = (
                " Compare the open-room result (the human player's table) "
                "with the closed-room result (the same deal at the other table).")

        try:
            from .teaching_view import signalling_conventions_text
            signals_text = signalling_conventions_text() + "\n"
            if closed_run:
                signals_text += ("  (biq cards by the same agreements in "
                                 "the closed room.)\n")
        except Exception:
            signals_text = ""

        facts_text = ""
        try:
            lines = ai.auction_facts(self.original_hands or board.hands, board.dealer, board.vulnerability,
                                     list(board.auction), open_ns_sys, open_ew_sys)
            if lines:
                facts_text += ("AUCTION FACTS — OPEN ROOM (call numbers count from the dealer; 'the system's own "
                               "call' is the rule-book call for that hand at that point):\n"
                               + "\n".join(lines) + "\n\n")
            if has_closed and getattr(closed_run, 'original_hands', None):
                lines = ai.auction_facts(closed_run.original_hands, board.dealer, board.vulnerability,
                                         list(closed_run.auction), closed_ns_sys if closed_ns_sys != "?" else "SAYC",
                                         closed_ew_sys if closed_ew_sys != "?" else "SAYC")
                if lines:
                    facts_text += "AUCTION FACTS — CLOSED ROOM:\n" + "\n".join(lines) + "\n\n"
        except Exception as e:
            print(f"[ai] auction facts failed: {e}", flush=True)

        declarers = {}
        rooms_roles = []
        if contract is not None:
            declarers["open"] = contract.declarer.to_char()
            rooms_roles.append(("Open room", declarers["open"]))
        if has_closed:
            declarers["closed"] = closed_run.contract.declarer.to_char()
            rooms_roles.append(("Closed room", declarers["closed"]))
        roles_text = ai.roles_text(rooms_roles)
        analysis_prompt = ai.hand_analysis_prompt(
            systems_text=systems_text, signals_text=signals_text, human_desc=human_desc,
            comparison_note=comparison_note, instr_open=instr_summary, instr_closed=closed_instr,
            facts_text=facts_text, hand_text=hand_text, has_closed=has_closed,
            verdict=hand_verdict if has_closed else "", roles_text=roles_text)
        n_calls = max([len(board.auction)] + ([len(closed_run.auction)] if has_closed else []))
        ans, error, cancelled = self._ask_local_model(
            analysis_prompt, ai.analysis_schema('hand', has_closed),
            check=ai.analysis_check('hand', n_calls=n_calls, verdict=hand_verdict if has_closed else "",
                                    lost=ai.lost_index(hand_lost) if hand_lost else None,
                                    declarers=declarers or None),
            system=ai.SYSTEM_PROMPT,
            title="AI Analysis", wait_label="The local model is analyzing the hand...",
            timeout_hint="(usually 1-3 minutes)")

        if cancelled:
            if pidfile:
                try:
                    os.unlink(pidfile)
                except OSError:
                    pass
            try:
                self.status_label.setText("AI analysis cancelled.")
            except Exception:
                pass
            return

        critique = None
        if ans is not None:
            try:
                critique = ai.render_analysis(ans, lost=ai.lost_index(hand_lost) if hand_lost else None)
            except Exception as e:
                error = f"the answer could not be shown ({e!r})"

        if critique:
            try:
                self.game_logger._append_commentary_to_bdl(critique)
            except Exception as e:
                print(f"Failed to append commentary to BDL: {e}", flush=True)

        if pidfile:
            try:
                os.unlink(pidfile)
            except OSError:
                pass

        summary_header = ""
        if closed_run and closed_run.contract:
            c_target = closed_run.contract.target_tricks()
            c_diff = closed_run.declarer_tricks - c_target
            c_result = (f"+{c_diff}" if c_diff > 0
                        else ("=" if c_diff == 0 else str(c_diff)))
            ns_open = score if contract.declarer.is_ns() else -score
            summary_header = (
                f"Open room:   {contract.to_str()} by {contract.declarer.to_char()}  "
                f"{tricks} tricks ({result_str})  NS {ns_open:+d}\n"
                f"Closed room: {closed_run.contract.to_str()} by "
                f"{closed_run.contract.declarer.to_char()}  "
                f"{closed_run.declarer_tricks} tricks ({c_result})  "
                f"NS {closed_run.ns_score:+d}"
            )
            if imp_swing is not None:
                side = 'N/S' if imp_swing >= 0 else 'E/W'
                summary_header += f"\nIMP: {imp_swing:+d} ({side})"
            summary_header += "\n\n"

        framed_bdl = (summary_header + hand_text) if summary_header else hand_text
        self._show_annotated_bdl_dialog(
            title="AI Analysis",
            bdl_text=framed_bdl,
            claude_text=critique or "",
            error=not critique,
        )
        if critique:
            self._claude_hand_logs[cache_key] = {
                'bdl': framed_bdl,
                'claude': critique,
                'board_number': board.board_number,
                'pavlicek_id': cache_pavlicek,
            }
        if not critique:
            self._show_plain_dialog(
                "AI Analysis (no answer)",
                "The local model did not return an analysis for this hand.\n\n"
                f"{error or 'No output received.'}",
                error=True,
            )

    def _start_parallel_closed_room(self, board):
        if self.teams_match is not None or self.match_controller is not None:
            return
        self._cancel_pending_closed_room()
        try:
            import uuid
            from backend.models import BenTeamsMatch
            from backend.match_controller import TeamsMatchController

            board_num = board.board_number
            temp_match = BenTeamsMatch(
                match_id=str(uuid.uuid4()),
                num_boards=1,
                current_board=board_num,
            )
            temp_controller = TeamsMatchController(self.engine, temp_match)
            temp_controller.start_board(board_num, board)
            temp_controller.start_closed_room_async(board_num)
            self._pending_closed_room = {
                'controller': temp_controller,
                'match': temp_match,
                'board_num': board_num,
            }
            self.status_label.setText(
                f"Board {board_num}: closed room (AI) started in background"
            )
        except Exception as e:
            print(f"Failed to start parallel closed room: {e}", flush=True)
            self._pending_closed_room = None

    def _cancel_pending_closed_room(self):
        pending = getattr(self, '_pending_closed_room', None)
        if not pending:
            return
        try:
            pending['controller'].stop_closed_room()
        except Exception:
            pass
        self._pending_closed_room = None

    def _auto_closed_room(self, board, contract, tricks, result_str, score):
        import time
        import uuid
        from backend.models import BenTeamsMatch, BenTable
        from backend.match_controller import TeamsMatchController
        from PyQt6.QtWidgets import QDialog, QVBoxLayout, QLabel, QProgressBar
        from PyQt6.QtGui import QFont

        board_num = board.board_number
        ns_score = score if contract.declarer.is_ns() else -score

        pending = getattr(self, '_pending_closed_room', None)
        if pending and pending.get('board_num') == board_num:
            temp_controller = pending['controller']
            temp_match = pending['match']
            try:
                temp_controller.complete_open_room(board_num, board)
            except Exception:
                pass
        else:
            temp_match = BenTeamsMatch(
                match_id=str(uuid.uuid4()),
                num_boards=1,
                current_board=board_num,
            )
            temp_controller = TeamsMatchController(self.engine, temp_match)
            temp_controller.start_board(board_num, board)
            temp_controller.complete_open_room(board_num, board)
            temp_controller.start_closed_room_async(board_num)

        waiting_dialog = None
        if not temp_controller.is_board_complete(board_num):
            waiting_dialog = QDialog(self)
            waiting_dialog.setWindowTitle("Closed Room")
            waiting_dialog.setFixedSize(400, 110)
            waiting_dialog.setStyleSheet("background-color: #e8e8f0; color: #000;")
            w_layout = QVBoxLayout(waiting_dialog)
            w_label = QLabel("Finishing closed room (AI vs AI)...")
            w_label.setFont(QFont("Arial", 12))
            w_label.setStyleSheet("color: #000;")
            w_layout.addWidget(w_label)
            w_bar = QProgressBar()
            w_bar.setRange(0, 0)
            w_bar.setStyleSheet("QProgressBar { border: 1px solid #aaa; border-radius: 3px; }"
                                "QProgressBar::chunk { background-color: #4a9; }")
            w_layout.addWidget(w_bar)
            waiting_dialog.show()
            QApplication.processEvents()

        self.status_label.setText("Waiting for closed room (all AI)...")
        QApplication.processEvents()

        if not temp_controller.wait_for_closed_room(
                board_num, timeout_ms=120000):
            self.status_label.setText("Closed room timed out")
            if waiting_dialog is not None:
                waiting_dialog.close()
            self._pending_closed_room = None
            return

        if waiting_dialog is not None:
            waiting_dialog.close()

        imp_swing = temp_match.get_imp_swing(board_num)
        closed_run = temp_match.board_runs.get(board_num, {}).get(BenTable.CLOSED)
        self._pending_closed_room = None

        if self.scoring_table.results:
            last_result = self.scoring_table.results[-1]
            if last_result.board_number == board_num:
                last_result.imps = imp_swing
                if closed_run and closed_run.played:
                    if closed_run.contract:
                        closed_summary_text = (
                            f"Closed: {closed_run.contract.to_str()} "
                            f"by {closed_run.contract.declarer.to_char()} "
                            f"({closed_run.declarer_tricks} tricks, "
                            f"NS {closed_run.ns_score:+d}). "
                            f"IMP: {imp_swing:+d}"
                        )
                    else:
                        closed_summary_text = (
                            f"Closed: passed out (NS {closed_run.ns_score:+d}). "
                            f"IMP: {imp_swing:+d}"
                        )
                    last_result.notes = closed_summary_text
                    last_result.closed_room_run = closed_run

        try:
            if closed_run:
                self.game_logger.log_board_run(closed_run)
        except Exception:
            pass

        if closed_run and closed_run.played:
            if closed_run.contract:
                closed_target = closed_run.contract.target_tricks()
                closed_diff = closed_run.declarer_tricks - closed_target
                if closed_diff > 0:
                    closed_result_diff = f"+{closed_diff}"
                elif closed_diff == 0:
                    closed_result_diff = "="
                else:
                    closed_result_diff = str(closed_diff)
                closed_display = (
                    f"{closed_run.contract.to_str()} by "
                    f"{closed_run.contract.declarer.to_char()} — "
                    f"{closed_run.declarer_tricks} tricks ({closed_result_diff})"
                )
            else:
                closed_display = "Passed out"

            imp_text = f"IMP: {imp_swing:+d} {'(N/S)' if imp_swing >= 0 else '(E/W)'}"

            self.analysis_label.setText(
                f"Contract: {contract.to_str()} by {contract.declarer.to_char()}\n"
                f"Result: {tricks} tricks ({result_str})\n"
                f"Score: {ns_score:+d} (N/S)\n\n"
                f"Closed room: {closed_display}\n"
                f"Score: {closed_run.ns_score:+d} (N/S)\n\n"
                f"{imp_text}"
            )

        if closed_run and closed_run.played:
            pav_id = (self.scoring_table.results[-1].pavlicek_id
                      if self.scoring_table.results else "")
            closed_result_obj = BoardResult(
                board_number=board_num,
                pavlicek_id=pav_id,
                dealer=board.dealer,
                vulnerability=board.vulnerability,
                contract=closed_run.contract,
                declarer=closed_run.contract.declarer if closed_run.contract else None,
                tricks_made=closed_run.declarer_tricks or 0,
                ns_score=closed_run.ns_score,
                ew_score=closed_run.ew_score,
                imps=-imp_swing if imp_swing is not None else None,
                notes="Closed room",
                board_run=closed_run,
            )
            self.scoring_table.results.append(closed_result_obj)

        self.status_label.setText(
            f"Deal complete: {contract.to_str()} {result_str}"
            + (f" | IMP: {imp_swing:+d}" if imp_swing is not None else "")
        )

    @pyqtSlot(object)
    def _on_engine_bid(self, response):
        if self.controller.current_phase != 'bidding':
            return

        bid = response.action
        bidder = self.controller.current_seat
        self.controller.make_bid(bid)
        self.bidding_box.add_bid(bid)
        self.table_view.update_auction(self.controller.board.auction, self.controller.board.dealer)

        if self.network_controller.is_active and self.network_controller.is_server:
            self.network_controller.broadcast_bid(bidder, bid)

        text = f"biq bid: {bid.symbol()}\n"
        if response.candidates:
            text += "\nCandidates:\n"
            for cand in response.candidates[:5]:
                text += f"  {cand.bid.symbol()}: {cand.score:.3f}\n"
        self.analysis_label.setText(text)

        self._add_bid_to_info(bidder, bid)
        self._update_available_bids()

        QTimer.singleShot(300, self._advance_game)

    @pyqtSlot(object)
    def _update_inferences_panel(self, constraints_dict):
        from backend.models import Seat as _Seat
        wants_visible = (hasattr(self, "teaching_panel_action")
                         and self.teaching_panel_action.isChecked())
        is_play = (self.controller is not None
                   and getattr(self.controller, "current_phase", None)
                   == "play")
        if not constraints_dict or not (is_play and wants_visible):
            for box in self.inference_boxes.values():
                box.update_from(None)
                box.setVisible(False)
            return
        board = self.controller.board if self.controller else None
        known_seats = set()
        if (board is not None
                and getattr(board, "contract", None) is not None
                and getattr(self.table_view, "dummy_revealed", False)):
            declarer = board.contract.declarer
            known_seats.add(declarer.partner())
        played_by_seat = {s: [] for s in _Seat}
        if board is not None:
            for trick in (getattr(board, "tricks", None) or []):
                if not trick.cards:
                    continue
                s = trick.leader
                for c in trick.cards:
                    played_by_seat[s].append(c)
                    s = _Seat((s + 1) % 4)
            cur = getattr(board, "current_trick", None)
            if cur is not None and cur.cards:
                s = cur.leader
                for c in cur.cards:
                    played_by_seat[s].append(c)
                    s = _Seat((s + 1) % 4)
        for seat, box in self.inference_boxes.items():
            if seat in known_seats:
                box.setVisible(False)
                continue
            box.update_from(constraints_dict.get(seat), None,
                            played_cards=played_by_seat[seat])
            box.setVisible(True)

    def _on_show_bidding_flowchart(self):
        board = self.controller.board if self.controller else None
        if board is None:
            QMessageBox.information(
                self, "No board",
                "No board loaded — deal first.")
            return
        from backend.models import Seat as _Seat
        seat = (self.table_view._local_seat
                if hasattr(self.table_view, "_local_seat")
                else _Seat.SOUTH)
        if board.hands.get(seat) is None or not board.hands[seat].cards:
            QMessageBox.information(
                self, "No hand",
                f"Seat {seat.name} doesn't have a hand yet.")
            return
        system = None
        try:
            from backend.bidding_systems import get_system
            system = get_system(self.engine.current_system)
        except Exception:
            pass
        dlg = BiddingFlowchartDialog(self, board, seat, system)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dlg)

    def _on_show_auction_interpretation(self):
        board = self.controller.board if self.controller else None
        if board is None or not getattr(board, "auction", None):
            QMessageBox.information(
                self, "No auction",
                "There's no auction yet on the current board.")
            return
        system = None
        try:
            from backend.bidding_systems import get_system
            system = get_system(self.engine.current_system)
        except Exception:
            pass
        dlg = AuctionInterpretationDialog(self, board, system)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dlg)

    def _on_toggle_teaching_panel(self, checked: bool):
        if not checked:
            for box in self.inference_boxes.values():
                box.setVisible(False)
            return
        if (self.controller is not None
                and getattr(self.controller, "current_phase", None)
                == "play"):
            self._refresh_inferences_from_board()
        else:
            for box in self.inference_boxes.values():
                box.setVisible(False)

    def _refresh_inferences_from_board(self):
        try:
            from backend import auction_inference
            board = self.controller.board if self.controller else None
            if board is None or not getattr(board, "auction", None):
                self._update_inferences_panel(None)
                return
            system = None
            try:
                from backend.bidding_systems import get_system
                system = get_system(self.engine.current_system)
            except Exception:
                pass
            constraints = auction_inference.infer_constraints(
                board, system)
            constraints = auction_inference.tighten_from_play(
                board, constraints)
            self._update_inferences_panel(constraints)
        except Exception:
            self._update_inferences_panel(None)

    def _on_engine_card(self, response):
        requested_seat = self.engine_worker.seat if self.engine_worker else None

        if self.controller.current_phase != 'play':
            return

        if (hasattr(self, "teaching_panel_action")
                and self.teaching_panel_action.isChecked()):
            self._refresh_inferences_from_board()

        if (requested_seat is not None
                and requested_seat != self.controller.current_seat):
            QTimer.singleShot(100, self._advance_game)
            return

        if not response.action:
            self.status_label.setText(f"Engine error: {response.who}. Trying fallback...")
            seat = self.controller.current_seat
            hand = self.controller.board.hands.get(seat)
            if hand and hand.cards:
                lead_suit = self.controller.get_lead_suit()
                if lead_suit is not None:
                    suit_cards = [c for c in hand.cards if c.suit == lead_suit]
                    card = suit_cards[0] if suit_cards else hand.cards[0]
                else:
                    card = hand.cards[0]
                self.table_view.play_card_to_trick(seat, card)
                self.controller.play_card(card)
                if (self.network_controller.is_active
                        and self.network_controller.is_server):
                    from PyQt6.QtCore import QDateTime
                    print(f"[host engine_card-fallback] "
                          f"t={QDateTime.currentMSecsSinceEpoch()} "
                          f"seat={seat.to_char()} card={card.to_str()}",
                          flush=True)
                    self.network_controller.broadcast_card(seat, card)
                QTimer.singleShot(300, self._advance_game)
            else:
                self.status_label.setText("Error: No cards available to play")
            return

        card = response.action
        seat = self.controller.current_seat

        self._record_biq_card_reason(card, response)

        is_opening_lead = (len(self.controller.board.tricks) == 0 and
                          (not self.controller.board.current_trick or
                           len(self.controller.board.current_trick.cards) == 0))

        self.table_view.play_card_to_trick(seat, card)
        self.controller.play_card(card)

        if self.network_controller.is_active and self.network_controller.is_server:
            from PyQt6.QtCore import QDateTime
            print(f"[host engine_card] t={QDateTime.currentMSecsSinceEpoch()} "
                  f"seat={seat.to_char()} card={card.to_str()} "
                  f"is_opening_lead={is_opening_lead}",
                  flush=True)
            self.network_controller.broadcast_card(seat, card)

        if self.controller.current_phase == 'waiting_next':
            QTimer.singleShot(500, self._advance_game)
        else:
            QTimer.singleShot(300, self._advance_game)

    @pyqtSlot(str)
    def _on_engine_error(self, error: str):
        self.status_label.setText(f"Engine error: {error}")

    def _on_evaluate(self):
        self._show_evaluate_dialog()

    def _show_evaluate_dialog(self):
        from .dialogs import EvaluateDialog, HandEvaluationDialog

        my_seat = getattr(self.table_view, "_local_seat", Seat.SOUTH)
        dialog = EvaluateDialog(self, current_seat=self.controller.current_seat,
                                my_seat=my_seat)
        result = dialog.exec()

        if result == QDialog.DialogCode.Accepted:
            if (dialog.want_conventional or dialog.want_tricks_hidden
                    or dialog.want_tricks_open):
                if dialog.want_conventional:
                    self._on_explain_last_signal()
                if dialog.want_tricks_hidden:
                    self._show_expected_tricks_hidden()
                if dialog.want_tricks_open:
                    self._on_dd_analysis()
                return
            if dialog.own_hand:
                ask_seat = about_seat = my_seat
            else:
                ask_seat, about_seat = dialog.ask_who, dialog.about_whom
            self._show_hand_view(ask_seat, about_seat)

    def _show_hand_view(self, ask_seat, about_seat):
        from .dialogs import HandEvaluationDialog
        from backend import hand_evaluation
        from backend.bid_descriptions import system_for_prefs
        from backend.config import get_config_manager
        board = self.controller.board
        if board is None or ask_seat is None or about_seat is None:
            return
        prefs = get_config_manager().config.preferences
        QApplication.setOverrideCursor(Qt.CursorShape.WaitCursor)
        try:
            view = hand_evaluation.evaluate(
                board, ask_seat, about_seat,
                system_for_prefs(prefs, 'NS'), system_for_prefs(prefs, 'EW'))
        except Exception as ex:
            QApplication.restoreOverrideCursor()
            self._show_plain_dialog("Evaluate", f"Could not evaluate: {ex!r}",
                                    error=True)
            return
        QApplication.restoreOverrideCursor()
        if not view.get("samples"):
            self._show_plain_dialog(
                "Evaluate", f"{ask_seat.name.capitalize()} has no consistent "
                f"picture of {about_seat.name.capitalize()}'s hand.")
            return
        bid_round = len(board.auction) // 4 + 1
        from .dialogs.dialog_style import show_modeless
        show_modeless(HandEvaluationDialog(self, seat=about_seat, hand=view.get("hand"),
                             bid_round=bid_round, board=board,
                             ask_seat=ask_seat, view=view))

    def _show_expected_tricks_hidden(self):
        board = self.controller.board
        seat = self.controller.current_seat
        if (board is None or seat is None
                or self.controller.current_phase != 'play'):
            self._show_plain_dialog(
                "Expected tricks (hidden hands)",
                "Available during card play, on the turn of the player to act.")
            return
        try:
            trick = (board.current_trick.cards
                     if board.current_trick else [])
            resp = self.engine.get_mc_card_play(board, seat, trick)
            cands = getattr(resp, 'candidates', None) or []
            lines = [f"Expected tricks (hidden hands) for {seat.to_char()} — "
                     f"MC+DDS over sampled layouts:", ""]
            for c in cands:
                lines.append(f"   {c.card.to_str()}:  {c.score:.2f}")
            if not cands and getattr(resp, 'action', None):
                lines.append(f"   suggested: {resp.action.to_str()}")
            self._show_plain_dialog("Expected tricks (hidden hands)",
                                    "\n".join(lines))
        except Exception as ex:
            self._show_plain_dialog("Expected tricks (hidden hands)",
                                    f"Could not compute: {ex!r}", error=True)

    def _apply_field_comparison(self, result):
        if getattr(self, '_comparison_mode', None) != 'file':
            return
        field = getattr(self, '_field_results', {}).get(result.board_number)
        if not field:
            return
        from backend.scoring import diff_to_imps, ScoringType
        field_ns = [f['ns_score'] for f in field]
        if self.scoring_table.scoring_type == ScoringType.TEAMS:
            imp = diff_to_imps(result.ns_score - field_ns[0])
            result.imps = imp
            self.status_label.setText(
                f"Board {result.board_number}: your N/S {result.ns_score:+d} "
                f"vs file {field_ns[0]:+d}  →  {imp:+d} IMP")
        elif self.scoring_table.scoring_type == ScoringType.PAIRS:
            mp = 0.0
            for s in field_ns:
                if result.ns_score > s:
                    mp += 2
                elif result.ns_score == s:
                    mp += 1
            top = 2 * len(field_ns)
            result.matchpoints = mp
            pct = (100.0 * mp / top) if top else 0.0
            self.status_label.setText(
                f"Board {result.board_number}: {mp:.0f}/{top} MP "
                f"({pct:.0f}%) vs the field")

    def _on_view_auction_tricks(self):
        from .dialogs import AuctionTricksDialog

        if not self.controller.board:
            self.status_label.setText("No deal loaded")
            return

        tricks = []
        board = self.controller.board
        if board.tricks:
            for trick in board.tricks:
                cards_dict = {}
                for i, card in enumerate(trick.cards):
                    seat = Seat((trick.leader.value + i) % 4)
                    seat_char = seat.to_char()
                    cards_dict[seat_char] = card

                trick_info = {
                    'leader': trick.leader.to_char(),
                    'cards': cards_dict,
                    'winner': trick.winner.to_char() if trick.winner else ''
                }
                tricks.append(trick_info)

        existing = getattr(self, '_record_dialog', None)
        if existing is not None:
            try:
                if existing.isVisible():
                    existing.close()
            except RuntimeError:
                self._record_dialog = None
            except Exception:
                pass

        viewer_seat = None
        try:
            viewer_seat = self.table_view._local_seat
        except Exception:
            viewer_seat = None
        dummy_seat = None
        try:
            if getattr(self.table_view, 'dummy_revealed', False):
                dummy_seat = self.controller.dummy
        except Exception:
            dummy_seat = None
        visible_seats = set()
        try:
            for physical_seat, widget in self.table_view.hand_widgets.items():
                if widget.isVisible():
                    visible_seats.add(
                        self.table_view._logical_seat(physical_seat)
                    )
        except Exception:
            visible_seats = {s for s in (viewer_seat, dummy_seat)
                             if s is not None}
        self._record_dialog = AuctionTricksDialog(
            self,
            board=self.controller.board,
            tricks=tricks,
            viewer_seat=viewer_seat,
            dummy_seat=dummy_seat,
            visible_seats=visible_seats,
        )
        self._record_dialog.show()
        self._record_dialog.raise_()

    def _on_show_hand_log(self):
        pending = self._claude_pending
        if pending and pending.get('analyzed'):
            board = pending.get('board')
            try:
                hands = self.original_hands or board.hands
                pav = (format_deal_base72(deal_to_number(hands))
                       if board and all(s in hands for s in Seat) else "")
            except Exception:
                pav = ""
            if board is not None:
                key = (board.board_number, pav)
                cached = self._claude_hand_logs.get(key)
                if cached is None:
                    for k, v in self._claude_hand_logs.items():
                        if k[0] == board.board_number:
                            cached = v
                            break
                if cached is not None:
                    self._show_annotated_bdl_dialog(
                        title=f"Hand Log — Board {board.board_number} (cached)",
                        bdl_text=cached.get('bdl', ''),
                        claude_text=cached.get('claude', ''),
                        error=False,
                    )
                    return

        if pending is not None:
            pending['analyzed'] = False
            self._maybe_run_pending_claude()
            return

        self.status_label.setText(
            "No hand analysis yet — finish a hand first."
        )

    def _on_edit_remark(self):
        from .dialogs import RemarkDialog

        if not self.controller.board:
            self.status_label.setText("No deal loaded")
            return

        remark = getattr(self.controller.board, 'remark', None) or {}

        dialog = RemarkDialog(self, board=self.controller.board, remark=remark)
        if dialog.exec() == QDialog.DialogCode.Accepted:
            self.controller.board.remark = dialog.get_remark()
            self.status_label.setText("Remark saved")

    def _on_view_remark(self):
        from .dialogs import ViewRemarkDialog

        if not self.controller.board:
            self.status_label.setText("No deal loaded")
            return

        remark = getattr(self.controller.board, 'remark', None)
        if not remark or not remark.get('text'):
            self.status_label.setText("No remark for this deal")
            return

        dialog = ViewRemarkDialog(self, board=self.controller.board, remark=remark)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_show_current_log(self):
        from .dialogs.log_viewer_dialog import LogViewerDialog
        import os

        current_log = self.game_logger.current_log_file

        if current_log and os.path.exists(current_log):
            dialog = LogViewerDialog(self, str(current_log), "Current Session Log")
            from .dialogs.dialog_style import show_modeless
            show_modeless(dialog)
        else:
            self.status_label.setText(f"No log file found - play a hand to create one")

    def _on_show_previous_logs(self):
        from .dialogs.log_viewer_dialog import PreviousLogsDialog

        log_dir = str(self.game_logger.log_dir)
        os.makedirs(log_dir, exist_ok=True)

        dialog = PreviousLogsDialog(self, log_dir)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_bid_list(self):
        from .dialogs import BidListDialog

        if self.controller.current_phase != 'bidding':
            self.status_label.setText("List is only available during bidding")
            return

        dialog = BidListDialog(
            self,
            seat=self.controller.current_seat,
            auction=self.controller.board.auction if self.controller.board else []
        )
        if dialog.exec() == QDialog.DialogCode.Accepted:
            selected_bid = dialog.get_selected_bid()
            if selected_bid:
                self.status_label.setText(f"Selected: {selected_bid}")

    def _on_claim(self):
        from .dialogs import ClaimDialog

        if self.controller.current_phase not in ('play', 'waiting_next'):
            self.status_label.setText("Claim is only available during play")
            return

        if not self.controller.board or not self.controller.board.contract:
            return

        board = self.controller.board
        declarer_tricks = getattr(board, 'declarer_tricks', 0)
        defense_tricks = getattr(board, 'defense_tricks', 0)
        remaining = 13 - declarer_tricks - defense_tricks

        if remaining <= 0:
            self.status_label.setText("No tricks remaining to claim")
            return

        declarer = board.contract.declarer
        current = self.controller.current_seat
        is_declarer_side = (current is not None
                            and current.is_ns() == declarer.is_ns())

        dialog = ClaimDialog(
            self,
            remaining_tricks=remaining,
            declarer_tricks=declarer_tricks,
            defense_tricks=defense_tricks,
            is_declarer=is_declarer_side
        )

        if dialog.exec() != QDialog.DialogCode.Accepted:
            return

        claimed = max(0, min(remaining, dialog.get_claimed_tricks()))
        final_declarer = declarer_tricks + claimed
        final_defense = defense_tricks + (remaining - claimed)
        if self.network_controller.is_active:
            self.network_controller.broadcast_claim(final_declarer, final_defense)
        self._finish_by_claim(final_declarer, final_defense,
                              "verified" if dialog.verify else "accepted")

    def _finish_by_claim(self, final_declarer, final_defense, verb="accepted", who=""):
        board = self.controller.board
        if board is None or self.controller.current_phase == 'finished':
            return
        board.declarer_tricks = final_declarer
        board.defense_tricks = final_defense
        self.controller.current_phase = 'finished'
        try:
            self.table_view.update_tricks(final_declarer, final_defense)
        except Exception:
            pass
        self.status_label.setText(
            f"Claim {verb}{' by ' + who if who else ''}: Declarer {final_declarer}, Defense {final_defense}")
        QTimer.singleShot(400, self._show_result)

    def _on_network_claim(self, payload: dict):
        try:
            self._finish_by_claim(int(payload.get("declarer_tricks", 0)), int(payload.get("defense_tricks", 0)),
                                  "accepted", str(payload.get("by", "")))
        except Exception as e:
            print(f"[net claim] {e!r}", flush=True)

    def _waiting_text(self, seat):
        name = self.network_controller.seat_names().get(seat.to_char())
        return (f"Waiting for {name} ({seat.to_char()})..." if name
                else f"Waiting for the computer ({seat.to_char()})...")

    def _update_button_states(self):
        phase = self.controller.current_phase

        if hasattr(self, 'undo_btn'):
            can_undo = False
            board = self.controller.board
            if board is not None and not self.network_controller.is_active:
                if phase == 'bidding':
                    auction = getattr(board, 'auction', None) or []
                    can_undo = any(
                        self.controller._human_controls_seat(
                            self._seat_at(board.dealer, i))
                        for i in range(len(auction)))
                elif phase in ('play', 'waiting_next', 'finished'):
                    can_undo = self._has_user_play(board)
            self.undo_btn.setEnabled(can_undo)

        if hasattr(self, 'claim_btn'):
            self.claim_btn.setEnabled(phase in ('play', 'waiting_next'))

        if hasattr(self, 'review_btn'):
            self.review_btn.setEnabled(phase == 'finished')

    def _on_review(self):
        from .dialogs import ReviewDialog
        from .dialogs.dialog_style import make_detachable

        if not self.controller.board:
            self.status_label.setText("No deal to review")
            return

        tricks = list(self.controller.board.tricks or [])

        contract_str = None
        if self.controller.board.contract:
            contract_str = self.controller.board.contract.to_str()

        dialog = ReviewDialog(
            self,
            board=self.controller.board,
            auction=self.controller.board.auction,
            tricks=tricks,
            contract=contract_str,
            engine=getattr(self, 'engine', None),
            original_hands=getattr(self, 'original_hands', None),
            table_view=self.table_view,
        )
        make_detachable(dialog)
        dialog.show()
        dialog.raise_()
        if not hasattr(self, '_review_dialogs'):
            self._review_dialogs = []
        survivors = []
        for d in self._review_dialogs:
            try:
                if d.isVisible():
                    survivors.append(d)
            except RuntimeError:
                pass
        survivors.append(dialog)
        self._review_dialogs = survivors

    def _on_previous_deal(self):
        if not self.controller.board:
            self.status_label.setText("No current deal")
            return

        current_num = self.controller.board.board_number
        if current_num <= 1:
            self.status_label.setText("Already at first deal")
            return
        prev_num = current_num - 1

        if self.teams_match is not None and self.match_controller is not None:
            self.teams_match.current_board = prev_num
            self._start_teams_board(prev_num)
            return

        board = self.controller.new_deal(prev_num)
        self._present_fresh_board(board)
        self.status_label.setText(f"Deal #{prev_num} loaded")

    def _on_lead_signal(self, pair: str):
        from .dialogs import LeadSignalDialog

        dialog = LeadSignalDialog(self, pair=pair)
        dialog.exec()

    def _on_strength(self):
        from .dialogs import StrengthDialog

        dialog = StrengthDialog(self)
        if dialog.exec() == QDialog.DialogCode.Accepted:
            self.status_label.setText("Strength settings saved")

    def _on_config_check(self):
        from .dialogs import ConfigCheckDialog

        dialog = ConfigCheckDialog(self)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _on_save_configuration(self):
        from PyQt6.QtWidgets import QFileDialog, QMessageBox
        from pathlib import Path
        import shutil
        dest = QFileDialog.getExistingDirectory(
            self, "Save configuration to folder", str(Path.home()))
        if not dest:
            return
        try:
            self.config_manager.save_all()
            src = self.config_manager.config_dir
            n = 0
            for cfg in ("B-INIT.CFG", "B-MATCH.CFG", "B-PREFER.CFG"):
                p = src / cfg
                if p.exists():
                    shutil.copy(p, Path(dest) / cfg)
                    n += 1
            self.status_label.setText(
                f"Configuration saved to {dest} ({n} files).")
        except Exception as ex:
            QMessageBox.warning(self, "Save configuration failed", str(ex))

    def _on_retrieve_configuration(self):
        from PyQt6.QtWidgets import QFileDialog, QMessageBox
        from pathlib import Path
        import shutil
        src = QFileDialog.getExistingDirectory(
            self, "Retrieve configuration from folder", str(Path.home()))
        if not src:
            return
        srcp = Path(src)
        if not any((srcp / c).exists() for c in
                   ("B-INIT.CFG", "B-MATCH.CFG", "B-PREFER.CFG")):
            QMessageBox.warning(
                self, "Retrieve configuration",
                "That folder has no B-*.CFG configuration files.")
            return
        try:
            dst = self.config_manager.config_dir
            for cfg in ("B-INIT.CFG", "B-MATCH.CFG", "B-PREFER.CFG"):
                p = srcp / cfg
                if p.exists():
                    shutil.copy(p, dst / cfg)
            self.config_manager.load_all()
            try:
                self._refresh_suit_colors()
            except Exception:
                pass
            self.status_label.setText(
                "Configuration retrieved. Player/system changes apply "
                "from the next deal.")
        except Exception as ex:
            QMessageBox.warning(self, "Retrieve configuration failed", str(ex))

    def _on_check_user_actions(self, checked: bool):
        try:
            self.config_manager.config.preferences.blunder_check_enabled = bool(
                checked)
            self.config_manager.save_preferences()
        except Exception:
            pass
        self.status_label.setText(
            f"Check user actions: {'ON' if checked else 'OFF'}.")

    def _on_save_match_and_exit(self):
        try:
            self.config_manager.save_all()
            path = self.config_manager.config_dir / "SAVED-MATCH.qss"
            self.scoring_table.save(str(path))
        except Exception as ex:
            from PyQt6.QtWidgets import QMessageBox
            QMessageBox.warning(self, "Save Match failed",
                                f"Could not save the match:\n{ex}")
            return
        self._match_saved_on_exit = True
        self.close()

    def _maybe_restore_saved_match(self):
        try:
            from backend.scoring import ScoringTable
            path = self.config_manager.config_dir / "SAVED-MATCH.qss"
            if not path.exists():
                return
            self.scoring_table = ScoringTable.load(str(path))
            path.replace(path.with_name("SAVED-MATCH.qss.restored"))
            self.status_label.setText(
                "Resumed saved match (Save Match + Exit).")
        except Exception as e:
            print(f"saved-match restore failed: {e!r}", flush=True)

    def _on_minibridge(self):
        from .dialogs import MiniBridgeDialog
        from backend.config import get_config_manager
        prefs = get_config_manager().config.preferences
        dialog = MiniBridgeDialog(self, prefs=prefs)
        if dialog.exec() != QDialog.DialogCode.Accepted:
            return
        mode = dialog.play_mode
        self.minibridge_action.setChecked(mode != 'off')
        if mode == 'minibridge':
            self.status_label.setText("MiniBridge mode active")
        elif mode == 'one_player':
            seat = prefs.one_player_seat
            self.status_label.setText(
                f"One-Player mode active (seat {seat})")
        else:
            self.status_label.setText("Standard Bridge mode")

    def _on_multiplay(self):
        from .dialogs import MultiplayDialog

        dialog = MultiplayDialog(self)
        if dialog.exec() == QDialog.DialogCode.Accepted:
            settings = dialog.get_settings()
            self.status_label.setText(
                f"Computer multiplay: {settings['num_deals']} deals"
            )
            for seat in Seat:
                self.controller.players[seat].player_type = PlayerType.COMPUTER

            if settings['num_deals'] > 0:
                self._on_new_deal()
                self.autoplay_btn.setChecked(True)

    def _on_rubber_scoring(self):
        from .dialogs import RubberScoringDialog

        dialog = RubberScoringDialog(getattr(self, "rubber_score", None), parent=self)
        from .dialogs.dialog_style import show_modeless
        show_modeless(dialog)

    def _maybe_run_pending_claude(self):
        if not self._claude_enabled():
            return
        pending = self._claude_pending
        if not pending or pending.get('analyzed'):
            return
        pending['analyzed'] = True
        try:
            self._show_claude_hand_analysis(
                pending['board'],
                pending['contract'],
                pending['tricks'],
                pending['result_str'],
                pending['score'],
            )
        except Exception as e:
            print(f"[claude] deferred analysis failed: {e}", flush=True)

    def _refresh_refprog_ingest_action_state(self):
        if not hasattr(self, 'ingest_refprog_action'):
            return
        try:
            from backend.refprog import refprog_available
            installed = refprog_available()
        except Exception:
            installed = False
        is_guest = (self.network_controller.is_active
                    and not self.network_controller.is_server)
        enabled = installed and not is_guest
        self.ingest_refprog_action.setEnabled(enabled)
        if not installed:
            self.ingest_refprog_action.setToolTip(
                "No external bridge program is installed."
            )
        elif is_guest:
            self.ingest_refprog_action.setToolTip(
                "Closed-room ingest happens on the host; the result will appear here automatically."
            )
        else:
            self.ingest_refprog_action.setToolTip("")

    def _on_load_lin_database(self):
        from backend.lin_reader import (
            load_lin_file, lin_deal_to_board_run
        )
        from backend.models import BenTable

        filename, _ = QFileDialog.getOpenFileName(
            self, "Select LIN file (vugraph)", "",
            "LIN files (*.lin);;All files (*)"
        )
        if not filename:
            return

        try:
            deals = load_lin_file(filename)
        except Exception as e:
            QMessageBox.warning(self, "LIN Read Error",
                                f"Could not parse LIN file:\n{e}")
            return
        if not deals:
            QMessageBox.warning(self, "Empty LIN",
                                "No deals were found in the selected LIN file.")
            return

        ingested = 0
        skipped = 0
        for deal in deals:
            run = lin_deal_to_board_run(deal, table=BenTable.CLOSED)
            if run is None:
                skipped += 1
                continue
            try:
                self._attach_closed_room_run(run, replace_ai_run=True)
                ingested += 1
            except Exception as e:
                print(f"[lin ingest] attach failed for board "
                      f"{deal.board_number}: {e}", flush=True)
                skipped += 1

        if (self.network_controller.is_active
                and self.network_controller.is_server):
            for deal in deals:
                run = lin_deal_to_board_run(deal, table=BenTable.CLOSED)
                if run is None:
                    continue
                try:
                    self.network_controller.broadcast_closed_room_ingested(run)
                except Exception as e:
                    print(f"[lin ingest] broadcast failed: {e}", flush=True)

        self.status_label.setText(
            f"Loaded {ingested} LIN deal(s) as closed room"
            + (f" ({skipped} skipped — no contract / no hands)" if skipped else "")
        )

        scores = getattr(self, '_scores_dialog', None)
        if scores is not None and scores.isVisible():
            try:
                scores._populate_table()
            except Exception:
                pass

    def _on_ingest_refprog_closed_room(self):
        from backend.refprog import refprog_bdl_log_dir, newest_bdl_path
        from backend.bdl_reader import (load_bdl_file, load_qss_file,
                                        bdl_deal_to_board_run)
        from backend.models import BenTable

        log_dir = refprog_bdl_log_dir()
        default_path = ""
        newest = newest_bdl_path()
        if newest is not None:
            default_path = str(newest)
        elif log_dir is not None:
            default_path = str(log_dir)

        filename, _ = QFileDialog.getOpenFileName(
            self, "Select closed-room file", default_path,
            "Closed-room files (*.bdl *.qss);;BDL log (*.bdl);;"
            "QSS score export (*.qss);;All files (*)"
        )
        if not filename:
            return

        from .dialogs.dialog_style import styled_warning, styled_info
        try:
            if filename.lower().endswith(".qss"):
                deals = load_qss_file(filename)
            else:
                deals = load_bdl_file(filename)
        except Exception as e:
            styled_warning(self, "Read error",
                           f"Could not parse the file:\n{e}")
            return
        if not deals:
            styled_warning(self, "Nothing to load",
                           "No deals were found in the selected file.")
            return

        chosen = self._pick_bdl_deal_for_ingest(deals)
        if chosen is None:
            return

        run = bdl_deal_to_board_run(chosen, table=BenTable.CLOSED)
        if run is None:
            styled_warning(
                self, "Deal not played out",
                "That deal has only the hands recorded — no contract or card "
                "play — so there's nothing to compare against the open room.\n\n"
                "Pick a deal that was actually bid and played (it shows a "
                "contract in the list).")
            return

        attached = self._attach_closed_room_run(run, replace_ai_run=True)
        if not attached:
            styled_info(
                self, "Closed room loaded",
                f"Loaded board {run.board_number}, but no matching open-room "
                "result was found — added as a standalone score-sheet entry."
            )
        else:
            self.status_label.setText(
                f"Closed room ingested for board {run.board_number}."
            )
            self._open_compare_for_board(run.board_number)

        if (self.network_controller.is_active
                and self.network_controller.is_server):
            try:
                self.network_controller.broadcast_closed_room_ingested(run)
            except Exception as e:
                print(f"[ingest refprog] broadcast failed: {e}", flush=True)

    def _open_compare_for_board(self, board_number: int):
        try:
            from .dialogs.compare_replay import CompareReplayDialog
        except Exception:
            return
        from backend.models import BenTable
        open_run = None
        closed_run = None
        for r in (self.scoring_table.results if self.scoring_table else []):
            if r.board_number != board_number:
                continue
            run = getattr(r, 'board_run', None)
            if run is None:
                continue
            if getattr(run, 'table', None) == BenTable.CLOSED:
                closed_run = run
            else:
                open_run = run
        if open_run is None or closed_run is None:
            return
        try:
            dlg = CompareReplayDialog(open_run, closed_run, parent=self)
            from .dialogs.dialog_style import make_detachable
            try:
                make_detachable(dlg)
            except Exception:
                pass
            dlg.show()
            dlg.raise_()
            if not hasattr(self, '_compare_dialogs'):
                self._compare_dialogs = []
            survivors = []
            for d in self._compare_dialogs:
                try:
                    if d.isVisible():
                        survivors.append(d)
                except RuntimeError:
                    pass
            survivors.append(dlg)
            self._compare_dialogs = survivors
        except Exception as e:
            print(f"[compare auto-open] failed: {e}", flush=True)

    def _pick_bdl_deal_for_ingest(self, deals):
        if len(deals) == 1:
            return deals[0]

        existing = list(self.scoring_table.results) if self.scoring_table else []
        existing_pavs = {r.pavlicek_id for r in existing if r.pavlicek_id}
        existing_boards = {r.board_number for r in existing}

        for d in deals:
            if d.pavlicek_id and d.pavlicek_id in existing_pavs:
                return d
        if existing_pavs:
            for d in deals:
                try:
                    if d.hands and all(s in d.hands for s in Seat):
                        if format_deal_base72(deal_to_number(d.hands)) in existing_pavs:
                            return d
                except Exception:
                    pass
        for d in deals:
            if d.board_number in existing_boards:
                return d

        def _label(i, d):
            name = (d.pavlicek_id
                    or (f"Board {d.board_number}" if d.board_number
                        else f"Deal {i + 1}"))
            if d.contract:
                dec = d.declarer or d.contract.declarer
                tail = d.contract.to_str() + (f" by {dec.to_char()}" if dec else "")
            else:
                tail = "no contract / not played — can't ingest"
            return f"{i + 1}. {name} — {tail}"

        labels = [_label(i, d) for i, d in enumerate(deals)]
        default_idx = next((i for i, d in enumerate(deals) if d.contract), 0)

        from PyQt6.QtWidgets import QInputDialog, QDialog
        from .dialogs.dialog_style import apply_dialog_style
        dlg = QInputDialog(self)
        dlg.setWindowTitle("Pick deal")
        dlg.setLabelText("Multiple deals in this file — which is the closed "
                         "room?")
        dlg.setComboBoxItems(labels)
        dlg.setComboBoxEditable(False)
        dlg.setTextValue(labels[default_idx])
        apply_dialog_style(dlg)
        if dlg.exec() != QDialog.DialogCode.Accepted:
            return None
        return deals[labels.index(dlg.textValue())]

    def _attach_closed_room_run(self, run, replace_ai_run: bool = True) -> bool:
        from backend.scoring import BoardResult
        from backend.models import BenTable

        if self.scoring_table is None:
            return False

        def _is_closed(r):
            return r.notes and "Closed room" in (r.notes or "")

        results = self.scoring_table.results

        match_idx = None
        if run.pavlicek_id:
            for i, r in enumerate(results):
                if (not _is_closed(r)
                        and r.pavlicek_id
                        and r.pavlicek_id == run.pavlicek_id):
                    match_idx = i
                    break

        if match_idx is None:
            for i, r in enumerate(results):
                if not _is_closed(r) and r.board_number == run.board_number:
                    match_idx = i
                    break

        if match_idx is None:
            paired_boards = {r.board_number for r in results if _is_closed(r)}
            for i in range(len(results) - 1, -1, -1):
                r = results[i]
                if not _is_closed(r) and r.board_number not in paired_boards:
                    match_idx = i
                    break

        if match_idx is not None:
            target_board = results[match_idx].board_number
            try:
                run.board_number = target_board
            except Exception:
                pass
        else:
            target_board = run.board_number

        if replace_ai_run:
            self.scoring_table.results = [
                r for r in self.scoring_table.results
                if not (r.board_number == target_board and _is_closed(r))
            ]

        closed_result = BoardResult(
            board_number=target_board,
            pavlicek_id=run.pavlicek_id,
            dealer=Seat.NORTH,
            vulnerability=Vulnerability.NONE,
            contract=run.contract,
            declarer=run.contract.declarer if run.contract else None,
            tricks_made=run.declarer_tricks,
            ns_score=run.ns_score,
            ew_score=run.ew_score,
            notes="Closed room",
            board_run=run,
        )
        self.scoring_table.add_result(closed_result)

        scores = getattr(self, '_scores_dialog', None)
        if scores is not None and scores.isVisible():
            try:
                scores._populate_table()
            except Exception as e:
                print(f"[ingest refprog] score dialog refresh failed: {e}",
                      flush=True)

        return match_idx is not None

    def closeEvent(self, event):
        try:
            from backend import local_llm
            local_llm.keep_warm(False)
        except Exception:
            pass
        if self.scoring_table and self.scoring_table.results:
            try:
                path = self.scoring_table.save_to_local_matches()
                print(f"Match scores auto-saved to {path}")
            except Exception as e:
                print(f"Could not auto-save scores: {e}")

        if self.engine_worker is not None:
            if self.engine_worker.isRunning():
                self.engine_worker.quit()
                if not self.engine_worker.wait(2000):
                    self.engine_worker.terminate()
                    self.engine_worker.wait()

        if self.engine is not None:
            self.engine.cleanup()

        event.accept()
