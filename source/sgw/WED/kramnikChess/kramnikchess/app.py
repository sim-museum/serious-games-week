# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import threading
import time
import sys
from struct import error as struct_error

from PyQt6.QtCore import QPointF, QRectF, QSettings, Qt, QThread, QTimer, pyqtSignal
from PyQt6.QtGui import QAction, QActionGroup, QColor, QFont
from PyQt6.QtWidgets import (QAbstractItemView, QApplication, QCheckBox, QComboBox, QDialog, QDialogButtonBox, QFileDialog, QFrame,
                             QGridLayout, QGroupBox, QHBoxLayout, QHeaderView, QInputDialog, QLabel, QLineEdit, QListWidget, QListWidgetItem,
                             QMainWindow, QMessageBox, QPlainTextEdit, QPushButton, QSpinBox, QStackedWidget,
                             QTableWidget,
                             QTableWidgetItem, QTextBrowser,
                             QVBoxLayout, QWidget)

from . import APP_NAME, VERSION
from . import engine as E
from .game import AI_NAME, MAX_DEPTH, SHORT_OF_TIME_MS, THINK_S, Game, load_pgn, strip_checks
from . import academy, analysis, clock as clocks, cmbook, coach, legacy, openings, personalities, postgame, rating, tourney_ui, uci_engine
from .together import LanAnnouncer, TogetherMixin
from .net import Link
from .boardview import BoardWidget, opening_colour

OVERLAYS = (("Off", ""), ("Danger zones", "danger"), ("Safe zones", "safe"), ("Danger and safe zones", "both"),
            ("Coverage (yours green, theirs red, both amber)", "coverage"))
CUE_MENU = (("capture", "Moves: &capture moves (and the defenders of attacked pieces)"),
            ("pin", "Moves: &pin and skewer moves"), ("check", "Moves: chec&k and checkmate moves"))


def settings():
    return QSettings("sim-museum", "kramnikChess")


def player_name():
    return (os.environ.get("SGW_NAME") or os.environ.get("USER") or "Player")[:24]


def think_time(clk, turn, ply, u):
    if not clk:
        return 0.8 + 2.2 * u
    rem = clk["wtime" if turn == "w" else "btime"] / 1000.0
    inc = clk["winc" if turn == "w" else "binc"] / 1000.0
    to_go = max(30, 50 - ply // 4)
    return max(0.4, min((rem / to_go + 0.6 * inc) * (0.4 + 1.2 * u), 0.08 * rem))


ENGINE_FAILED = object()


class ThinkThread(QThread):
    done = pyqtSignal(int, object)

    def __init__(self, token, think, parent=None):
        super().__init__(parent)
        self.token, self.think = token, think

    def run(self):
        self.done.emit(self.token, self.think())


class OpponentDialog(QDialog):

    def __init__(self, people, current, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Choose your opponent")
        self.resize(760, 520)
        self.people = people
        v = QVBoxLayout(self)
        row = QHBoxLayout()
        self.kind = QComboBox()
        for label, key in (("All opponents", ""), ("Self-capture specialists", "kansas"),
                           ("Neural networks (Leela, Maia)", "leela")):
            self.kind.addItem(label, key)
        self.lo, self.hi = QSpinBox(), QSpinBox()
        for sb, val in ((self.lo, 0), (self.hi, 3000)):
            sb.setRange(0, 3000); sb.setSingleStep(100); sb.setValue(val)
        self.search = QLineEdit()
        self.search.setPlaceholderText("name or style, e.g. attacker")
        for w in (QLabel("Show"), self.kind, QLabel("rated"), self.lo, QLabel("to"), self.hi, self.search):
            row.addWidget(w)
        v.addLayout(row)
        body = QHBoxLayout()
        self.list = QListWidget()
        self.bio = QTextBrowser()
        body.addWidget(self.list, 3)
        body.addWidget(self.bio, 4)
        v.addLayout(body)
        bb = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel)
        bb.accepted.connect(self.accept)
        bb.rejected.connect(self.reject)
        v.addWidget(bb)
        for w in (self.kind, self.lo, self.hi):
            (w.currentIndexChanged if w is self.kind else w.valueChanged).connect(self.refill)
        self.search.textChanged.connect(self.refill)
        self.list.currentItemChanged.connect(self.show_bio)
        self.list.itemDoubleClicked.connect(lambda *_: self.accept())
        self.refill(select=current)

    def matches(self, p):
        k = self.kind.currentData()
        if k == "leela" and p.engine != "leela":
            return False
        if k == "kansas" and not getattr(p, "kansas", 0):
            return False
        if k in ("Chessmaster", "Kramnik chess") and (p.source != k or p.engine == "leela"):
            return False
        if not self.lo.value() <= p.rating <= self.hi.value():
            return False
        q = self.search.text().strip().lower()
        return not q or q in p.name.lower() or q in (p.style or "").lower()

    def refill(self, *_, select=None):
        keep = select or self.chosen()
        self.list.clear()
        for p in self.people:
            if self.matches(p):
                it = QListWidgetItem("%-24s %4d   %s" % (p.name, p.rating, p.style[:40]))
                it.setData(Qt.ItemDataRole.UserRole, p.name)
                self.list.addItem(it)
                if p.name == keep:
                    self.list.setCurrentItem(it)
        if self.list.currentItem() is None and self.list.count():
            self.list.setCurrentRow(0)

    def chosen(self):
        it = self.list.currentItem() if hasattr(self, "list") else None
        return it.data(Qt.ItemDataRole.UserRole) if it else None

    def show_bio(self, *_):
        p = next((p for p in self.people if p.name == self.chosen()), None)
        if p is None:
            self.bio.setHtml("")
            return
        self.bio.setHtml("<h3>%s</h3><p><b>Rated %d</b></p><p><i>%s</i></p><p>%s</p>"
                         % (p.name, p.rating, p.style or "", (p.bio or "").replace("\n", "<br>")))


_MENTOR = None
_MENTOR_DONE = {}


def _load_mentor():
    path = cmbook.find_book(personalities.chessmaster_dir() or "", "Mentor.OBK")
    try:
        comments = (cmbook.read_comments(path) or {}) if path else {}
    except (OSError, ValueError, struct_error):
        comments = {}
    _MENTOR_DONE["comments"] = comments


class MainWindow(TogetherMixin, QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle(APP_NAME)
        self.game = Game("ai", "w")
        self._resign_values = {}
        self.orient = "w"
        self.review = None
        self.token = 0
        self.threads = []
        self._restarts = 0
        self._postgame_done, self.postgame = False, None
        self.tourney, self.tourney_game = None, None
        self.engine = None
        self.prober = None
        self.profile = rating.Profile.load()
        self.rated = None
        self.clock = clocks.Clock()
        self.note = ""
        self.link = None
        self.announcer = None
        self.my_name = player_name()
        self._together_init()
        self._build()
        self.new_game()

    def _build(self):
        central = QWidget()
        h = QHBoxLayout(central)
        self.board_stack = QStackedWidget()
        self.board2d = BoardWidget()
        self.board3d = None
        self._wire_board(self.board2d)
        self.board_stack.addWidget(self.board2d)
        self.boardw = self.board2d
        h.addWidget(self.board_stack, 5)
        side = QVBoxLayout()
        col_b = QVBoxLayout()
        self.status = QLabel()
        self.status.setWordWrap(True)
        self.status.setTextFormat(Qt.TextFormat.RichText)
        self.status.setMinimumHeight(84)
        self.status.setStyleSheet("font-size: 15pt")
        side.addWidget(self.status)
        grid = QGridLayout()
        self.mode = QComboBox()
        self.mode.addItem("Vs Computer", "ai")
        self.mode.addItem("Two Players (hotseat)", "human")
        self.mode.addItem("Computer vs Computer (watch)", "self")
        self.side = QComboBox()
        self.side.addItem("White", "w")
        self.side.addItem("Black", "b")
        grid.addWidget(QLabel("Opponent"), 0, 0)
        grid.addWidget(self.mode, 0, 1)
        grid.addWidget(QLabel("Play as"), 1, 0)
        grid.addWidget(self.side, 1, 1)
        side.addLayout(grid)
        self.who = QComboBox()
        self.who.setSizeAdjustPolicy(QComboBox.SizeAdjustPolicy.AdjustToMinimumContentsLengthWithIcon)
        self.who.setMinimumContentsLength(18)
        self.people = sorted((p for p in personalities.roster()
                              if p.engine != "leela" or uci_engine.leela_available(p.net)),
                             key=lambda p: p.rating) if uci_engine.available() else []
        self.field_people = personalities.tournament_pool() if self.people else []
        for p in self.people:
            self.who.addItem("%s (%d)%s" % (p.name, p.rating, " — " + p.style if p.style else ""), p.name)
        if not self.people:
            self.who.addItem(APP_NAME + " classic (engine not built)", None)
        self.who.setCurrentIndex(self._default_opponent())
        grid.addWidget(QLabel("Computer"), 2, 0)
        pick = QHBoxLayout()
        pick.addWidget(self.who, 1)
        choose = QPushButton("Choose…")
        choose.setEnabled(bool(self.people))
        choose.clicked.connect(self.choose_opponent)
        pick.addWidget(choose)
        grid.addLayout(pick, 2, 1)
        self.rated_box = QCheckBox("Rated game")
        self.rated_box.setToolTip("No take-backs and no advice; your rating changes")
        self.rated_box.setChecked(settings().value("rated", "false") == "true")
        self.rated_box.toggled.connect(lambda on: (settings().setValue("rated", "true" if on else "false"),
                                                   self._show_opponent()))
        grid.addWidget(self.rated_box, 3, 0, 1, 2)
        self.tc = QComboBox()
        for label, kind, args in clocks.PRESETS:
            self.tc.addItem(label, (kind, args))
        self.tc.setCurrentIndex(int(settings().value("timecontrol", 0)))
        self.tc.currentIndexChanged.connect(lambda i: settings().setValue("timecontrol", i))
        grid.addWidget(QLabel("Time"), 4, 0)
        grid.addWidget(self.tc, 4, 1)
        self.coach_box = QCheckBox("Coach: self-capture chances and traps")
        self.coach_box.setToolTip("On your turn in an unrated game, a quick search with self-capture on and off. "
                                  "Off in rated games, which allow no advice.")
        self.coach_box.setChecked(settings().value("coach", "true") == "true")
        self.coach_box.toggled.connect(lambda on: (settings().setValue(
            "coach", "true" if on else "false"), self.maybe_coach()))
        grid.addWidget(self.coach_box, 5, 0, 1, 2)
        self.coach_label = QLabel("")
        self.coach_label.setWordWrap(True)
        self.coach_rs, self.coach_thread, self.coach_lock = None, None, threading.Lock()
        self.clock_box = QWidget()
        crow = QHBoxLayout(self.clock_box)
        crow.setContentsMargins(0, 2, 0, 2)
        crow.setSpacing(8)
        self.clock_labels = {}
        for col in ("w", "b"):
            lab = QLabel()
            lab.setAlignment(Qt.AlignmentFlag.AlignCenter)
            lab.setMinimumWidth(120)
            lab.setMinimumHeight(40)
            crow.addWidget(lab, 1)
            self.clock_labels[col] = lab
        self.clock_label = self.clock_labels["w"]
        self.clock_box.hide()
        side.addWidget(self.clock_box)
        self._coach_at = side.count()
        self.book_box = QWidget(self)
        bk = QVBoxLayout(self.book_box)
        bk.setContentsMargins(0, 0, 0, 0)
        head = QLabel("Opening book")
        head.setStyleSheet("font-size: 15pt; font-weight: bold")
        bk.addWidget(head)
        self.openings = QLabel()
        self.openings.setWordWrap(True)
        self.openings.setTextFormat(Qt.TextFormat.RichText)
        bk.addWidget(self.openings)
        self.book_table = QTableWidget(0, 5)
        self.book_table.setHorizontalHeaderLabels(["#", "Move", "Games", "%", "Usual continuation"])
        self.book_table.verticalHeader().setVisible(False)
        self.book_table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.book_table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.book_table.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.book_table.setMouseTracking(True)
        self.book_table.cellEntered.connect(lambda r, _c: self._book_preview(r))
        self.book_table.cellClicked.connect(lambda r, _c: self._book_play(r))
        self.book_table.viewport().installEventFilter(self)
        hh = self.book_table.horizontalHeader()
        for col, mode in enumerate((QHeaderView.ResizeMode.ResizeToContents,) * 4 + (QHeaderView.ResizeMode.Stretch,)):
            hh.setSectionResizeMode(col, mode)
        self.book_table.setMinimumHeight(230)
        bk.addWidget(self.book_table, 2)
        self.book_preview_label = QLabel("Point at a move in the table to see the line the grandmasters usually "
                                         "played. Click a move to play it. (Tick <b>Book on board</b> to see "
                                         "the book's moves and lines on the board as well.)")
        self.book_preview_label.setWordWrap(True)
        self.book_preview_label.setTextFormat(Qt.TextFormat.RichText)
        self.book_preview_label.setMinimumHeight(56)
        self.book_preview_label.setStyleSheet("QLabel { background: #f4f6f8; border: 1px solid #ccd; border-radius: 4px;"
                                              " padding: 6px; }")
        bk.addWidget(self.book_preview_label)
        self.book_box.hide()
        book_note = QLabel("<span style='color:gray'>The opening book, best moves and ideas: tick them under "
                           "<b>Analysis</b>, on the right.</span>")
        book_note.setWordWrap(True)
        col_b.addWidget(book_note)
        self._book_rows = []
        self.mentor = QLabel()
        self.mentor.setWordWrap(True)
        self.mentor.setTextFormat(Qt.TextFormat.RichText)
        col_b.addWidget(self.mentor)
        col_b.addWidget(self.coach_label)
        self.tick = QTimer(self)
        self.tick.timeout.connect(self._on_tick)
        self.tick.start(200)
        self.blurb = QLabel()
        self.blurb.setWordWrap(True)
        self.blurb.setStyleSheet("color: gray")
        col_b.addWidget(self.blurb)
        self.who.currentIndexChanged.connect(self._show_opponent)
        self._show_opponent()
        self.new_btn = QPushButton("New Game")
        self.new_btn.clicked.connect(self.new_game)
        from .analysis_view import AnalysisPanel
        self.analysis = AnalysisPanel(self)
        self.analysis.add_book(self.book_box)
        nrow = QHBoxLayout()
        nrow.addWidget(self.new_btn, 1)
        side.addLayout(nrow)
        row = QHBoxLayout()
        self.undo_btn = QPushButton("Undo")
        self.undo_btn.clicked.connect(self.undo)
        flip = QPushButton("Flip")
        flip.clicked.connect(self.flip)
        self.offer_btn = QPushButton("Offer draw")
        self.offer_btn.clicked.connect(self.offer_draw)
        self.resign_btn = QPushButton("Resign")
        self.resign_btn.clicked.connect(self.resign)
        for b in (self.undo_btn, flip, self.offer_btn, self.resign_btn):
            row.addWidget(b)
        side.addLayout(row)
        row = QHBoxLayout()
        save = QPushButton("Save PGN")
        save.clicked.connect(self.save_pgn)
        load = QPushButton("Load PGN")
        load.clicked.connect(self.load_pgn_file)
        row.addWidget(save)
        row.addWidget(load)
        side.addLayout(row)
        row = QHBoxLayout()
        for label, fn in (("⏮", lambda: self.go_to(0)), ("◀", lambda: self.nav(-1)),
                          ("▶", lambda: self.nav(1)), ("⏭", lambda: self.go_to(len(self.game.history)))):
            b = QPushButton(label)
            b.clicked.connect(fn)
            row.addWidget(b)
        side.addLayout(row)
        self.offer_bar = QFrame()
        ob = QHBoxLayout(self.offer_bar)
        self.offer_label = QLabel("Your opponent offers a draw.")
        acc = QPushButton("Accept")
        acc.clicked.connect(self.accept_draw)
        dec = QPushButton("Decline")
        dec.clicked.connect(self.decline_draw)
        ob.addWidget(self.offer_label, 1)
        ob.addWidget(acc)
        ob.addWidget(dec)
        self.offer_bar.setStyleSheet("QFrame { background: #fff3c4; border-radius: 4px; }")
        self.offer_bar.hide()
        side.addWidget(self.offer_bar)
        legend = QLabel("<span style='color:#555'>●</span> legal move &nbsp; "
                        "<span style='color:#d04040'>◯</span> capture enemy<br>"
                        "<span style='color:#9b4dca'>◯</span> capture your own piece (legal here!)<br>"
                        "<span style='color:#dc2828'>■</span> / <span style='color:#28aa46'>■</span> the Coach menu's "
                        "danger / safe zones: a move there loses / keeps material")
        legend.setWordWrap(True)
        col_b.addWidget(legend)
        self.moves = QTextBrowser()
        self.moves.setOpenLinks(False)
        self.moves.anchorClicked.connect(lambda url: self.go_to(int(url.toString().lstrip("#"))))
        side.addWidget(self.moves, 1)
        self.chat_box = QGroupBox("Chat")
        cl = QVBoxLayout(self.chat_box)
        self.chat_log = QPlainTextEdit()
        self.chat_log.setReadOnly(True)
        self.chat_log.setMaximumHeight(110)
        self.chat_in = QLineEdit()
        self.chat_in.setPlaceholderText("Say something to your opponent, then Enter")
        self.chat_in.returnPressed.connect(self.send_chat)
        cl.addWidget(self.chat_log)
        cl.addWidget(self.chat_in)
        self.chat_box.hide()
        side.addWidget(self.chat_box)
        sw = QWidget()
        cols = QHBoxLayout(sw)
        cols.setContentsMargins(0, 0, 0, 0)
        cols.setSpacing(14)
        side.insertLayout(self._coach_at, col_b)
        wa, wb = QWidget(), QWidget()
        wa.setLayout(side)
        right = QVBoxLayout(wb)
        right.setContentsMargins(0, 0, 0, 0)
        right.addWidget(self.analysis, 1)
        right.addStretch(0)
        self.right_col = wb
        side.setContentsMargins(0, 0, 0, 0)
        col_b.setContentsMargins(0, 0, 0, 0)
        wa.setMinimumWidth(340)
        wb.setMinimumWidth(360)
        cols.addWidget(wa, 9)
        cols.addWidget(wb, 10)
        sw.setMaximumWidth(1000)
        h.addWidget(sw, 4)
        self.setCentralWidget(central)
        net = self.menuBar().addMenu("&Players")
        self.lobby_act = QAction("&Who is playing (pads, monitors)...", self)
        self.lobby_act.setShortcut("Ctrl+L")
        self.lobby_act.triggered.connect(lambda: self.open_lobby("local"))
        self.host_act = QAction("&Host a game (LAN or Tailscale)...", self)
        self.host_act.triggered.connect(self.host_dialog)
        self.join_act = QAction("&Join a game...", self)
        self.join_act.triggered.connect(self.join_dialog)
        self.leave_act = QAction("&Leave the network game", self)
        self.leave_act.triggered.connect(self.leave_network)
        self.leave_act.setEnabled(False)
        for a in (self.lobby_act, self.host_act, self.join_act, self.leave_act):
            net.addAction(a)
        rm = self.menuBar().addMenu("&Rating")
        hist = QAction("Rating &history...", self)
        hist.triggered.connect(self.rating_history)
        rm.addAction(hist)
        cm = self.menuBar().addMenu("&Coach")
        hints = QAction("&Self-capture chances and traps (KS-6)", self, checkable=True)
        hints.setChecked(self.coach_box.isChecked())
        hints.toggled.connect(self.coach_box.setChecked)
        self.coach_box.toggled.connect(hints.setChecked)
        cm.addAction(hints)
        cm.addSeparator()
        from PyQt6.QtGui import QActionGroup
        group, saved = QActionGroup(self), settings().value("overlay", "")
        self.overlay = saved if saved in [k for _, k in OVERLAYS] else ""
        for label, key in OVERLAYS:
            act = QAction("Board: " + label.lower() if key else "Board overlay off", self, checkable=True)
            act.setChecked(key == self.overlay)
            act.triggered.connect(lambda _c=False, k=key: self._set_overlay(k))
            group.addAction(act)
            cm.addAction(act)
        cm.addSeparator()
        saved_cues = [k for k in str(settings().value("cues", "")).split(",") if k in coach.CUES]
        self.cue_acts = {}
        for key, label in CUE_MENU:
            act = QAction(label, self, checkable=True)
            act.setChecked(key in saved_cues)
            act.toggled.connect(self._cues_changed)
            self.cue_acts[key] = act
            cm.addAction(act)
        self.pawn_act = QAction("Pieces: &isolated and passed pawns (drawn faint)", self, checkable=True)
        self.pawn_act.setChecked(settings().value("pawn_hints", "false") == "true")
        self.pawn_act.toggled.connect(lambda on: (settings().setValue("pawn_hints", "true" if on else "false"),
                                                  self.render()))
        cm.addAction(self.pawn_act)
        self.cue_other = QAction("Show the move hints for the &other side", self, checkable=True)
        self.cue_other.setShortcut("Ctrl+Tab")
        self.cue_other.setToolTip("As Chessmaster's Tab key: the same hints for your opponent, to see what it "
                                  "threatens")
        self.cue_other.toggled.connect(self._cues_changed)
        cm.addAction(self.cue_other)
        cm.addSeparator()
        self.alert_act = QAction("&Blunder alert (offers a take-back)", self, checkable=True)
        self.alert_act.setChecked(settings().value("blunder_alert", "false") == "true")
        self.alert_act.toggled.connect(lambda on: settings().setValue(
            "blunder_alert", "true" if on else "false"))
        cm.addAction(self.alert_act)
        thr = QAction("Blunder alert &threshold...", self)
        thr.triggered.connect(self._set_threshold)
        cm.addAction(thr)
        tm = self.menuBar().addMenu("&Tournament")
        for label, fn in (("&New tournament...", self.tournament_new), ("&Resume the saved tournament",
                                                                          self.tournament_resume),
                          ("&Show the tournament window", self.tournament_show)):
            act = QAction(label, self)
            act.triggered.connect(fn)
            tm.addAction(act)
        am = self.menuBar().addMenu("&Academy")
        tour = QAction("&Getting started: Kramnik chess in five minutes...", self)
        tour.triggered.connect(self.tour_open)
        am.addAction(tour)
        acad = QAction("Kramnik &Academy: lessons on self-capture...", self)
        acad.triggered.connect(self.academy_open)
        am.addAction(acad)
        puz = QAction("Self-capture &puzzles...", self)
        puz.triggered.connect(self.puzzles_open)
        am.addAction(puz)
        self.academy, self.puzzles, self.tour = None, None, None
        vm = self.menuBar().addMenu("&View")
        self.analysis_act = QAction("&Analysis (the right-hand column)", self, checkable=True)
        self.analysis_act.setShortcut("F4")
        self.analysis_act.setChecked(True)
        self.analysis_act.toggled.connect(self.set_analysis)
        vm.addAction(self.analysis_act)
        self.targets_act = QAction("Show where a &piece can go", self, checkable=True)
        self.targets_act.setChecked(self.boardw.show_targets)
        self.targets_act.toggled.connect(self.set_show_targets)
        vm.addAction(self.targets_act)
        vm.addSeparator()
        vg = QActionGroup(self)
        self.style_acts = {}
        for key, label in (("2d", "&2D board"), ("3d", "&3D board (wooden set)")):
            act = QAction(label, self, checkable=True)
            act.setChecked(key == "2d")
            act.triggered.connect(lambda _c=False, k=key: self.set_board_style(k))
            vg.addAction(act)
            vm.addAction(act)
            self.style_acts[key] = act
        self.resize(1600, 960)
        if str(settings().value("board_style", "2d")) == "3d":
            QTimer.singleShot(0, lambda: self.set_board_style("3d"))

    def set_analysis(self, on):
        self.analysis.setVisible(on)
        self.right_col.setVisible(on)
        self.render()

    def set_show_targets(self, on):
        settings().setValue("show_targets", "true" if on else "false")
        self.boardw.show_targets = on
        self.boardw.update()

    def _analysis_on(self):
        a = getattr(self, "analysis", None)
        return a is not None and not a.isHidden() and a.asked()

    def _analysis_render(self, ply):
        g = self.game
        allowed = not self._advice_off() and g.mode != "net" and self.link is None
        live = self.review is None
        board = g.board if live else g.board_at(ply)
        turn = g.turn if live else ("w" if ply % 2 == 0 else "b")
        ep = g.ep if live else None
        hist = [(k, g.board_at(k), "w" if k % 2 == 0 else "b", None) for k in range(len(g.history) + 1)]
        for_human = g.mode == "human" or (g.mode == "ai" and turn == g.human)
        self.analysis.update_position(board, turn, ep, ply, hist, allowed, for_human)
        self.analysis.decorate(self.boardw)
        self.boardw.update()

    def _wire_board(self, bw):
        bw.clicked.connect(self.on_square)
        bw.hovered.connect(self._board_hover)

    def set_board_style(self, style):
        old = self.boardw
        if style == "3d":
            if self.board3d is None:
                try:
                    from .boardgl import Board3D
                    self.board3d = Board3D()
                except Exception as e:
                    self.note = "The 3D board cannot start here (%s); showing the 2D board." % e
                    return self.set_board_style("2d")
                self._wire_board(self.board3d)
                self.board3d.gl_failed.connect(self._gl_failed)
                self.board_stack.addWidget(self.board3d)
            new = self.board3d
        else:
            new = self.board2d
        if new is not old:
            new.copy_state(old)
            new._shown = list(new.board) if hasattr(new, "_shown") else None
            self.boardw = new
            self.board_stack.setCurrentWidget(new)
        settings().setValue("board_style", style)
        for key, act in getattr(self, "style_acts", {}).items():
            act.setChecked(key == style)
        self.render()

    def _gl_failed(self, why):
        self.note = "The 3D board cannot start here (%s); showing the 2D board." % why
        self.set_board_style("2d")

    def _book_ply(self):
        return len(self.game.history) if self.review is None else self.review

    def _fill_book(self, stats, ply):
        g, bw, t = self.game, self.boardw, self.book_table
        rows = []
        if stats:
            board = g.board if self.review is None else g.board_at(ply)
            turn = "w" if ply % 2 == 0 else "b"
            ep = g.ep if self.review is None else None
            key = " ".join(strip_checks(h["san"]) for h in g.history[:ply])
            for rank, san, n, pct in openings.ranked(stats)[:12]:
                rows.append((rank, san, n, pct, openings.line(board, turn, ep, key, san)))
        self._book_rows = rows
        t.setRowCount(len(rows))
        for r, (rank, san, n, pct, ln) in enumerate(rows):
            col = opening_colour(rank)
            tint = QColor(col)
            tint.setAlpha(60)
            cells = [str(r + 1), san, str(n), "%.1f%%" % pct, openings.line_text(ln[1:], ply + 1) if len(ln) > 1 else ""]
            for c, text in enumerate(cells):
                it = QTableWidgetItem(text)
                it.setBackground(col if c == 0 else tint)
                if c == 0:
                    it.setForeground(QColor("white"))
                    it.setTextAlignment(Qt.AlignmentFlag.AlignCenter)
                if c == 1:
                    f = it.font()
                    f.setBold(True)
                    it.setFont(f)
                t.setItem(r, c, it)
        bw.book, bw.book_to = {}, {}
        if bw.hints:
            for rank, san, _n, _pct, ln in rows:
                if not ln:
                    continue
                m = ln[0][0]
                bw.book[m.frm] = min(bw.book.get(m.frm, 9), rank)
                bw.book_to[m.to] = min(bw.book_to.get(m.to, 9), rank)
        bw.update()

    def _book_preview(self, row):
        bw = self.boardw
        if not (0 <= row < len(self._book_rows)):
            bw.preview = []
            bw.update()
            return
        rank, san, n, pct, ln = self._book_rows[row]
        ply = self._book_ply()
        bw.preview = ([(m.frm, m.to, rank if j == 0 else 3, str(j + 1)) for j, (m, _s) in enumerate(ln)]
                      if self.analysis is not None and self.analysis.on("bookboard") else [])
        self.book_preview_label.setText("<b>%s</b> — played in %d game%s (%.1f%%)<br>Usual line: %s"
                                        % (san, n, "s" if n != 1 else "", pct, openings.line_text(ln, ply)))
        bw.update()

    def _board_hover(self, sq):
        bw = self.boardw
        if sq in bw.book:
            for r, row in enumerate(self._book_rows):
                if row[4] and row[4][0][0].frm == sq:
                    self._book_preview(r)
                    self.book_table.selectRow(r)
                    return
        if bw.preview and sq not in bw.book:
            bw.preview = []
            self.book_table.clearSelection()
            bw.update()

    def _book_play(self, row):
        g = self.game
        if not (0 <= row < len(self._book_rows)) or self.review is not None or g.over or not g.local_to_move():
            return
        ln = self._book_rows[row][4]
        if not ln:
            return
        m = ln[0][0]
        legal = [x for x in g.legal() if x.frm == m.frm and x.to == m.to and x.promo == m.promo]
        if legal:
            self.boardw.preview = []
            self.boardw.selected, self.boardw.targets = None, []
            self.do_move(legal[0])

    def eventFilter(self, obj, ev):
        from PyQt6.QtCore import QEvent
        if obj is getattr(getattr(self, "book_table", None), "viewport", lambda: None)() and ev.type() == QEvent.Type.Leave:
            self.boardw.preview = []
            self.boardw.update()
        return super().eventFilter(obj, ev)

    def _set_overlay(self, key):
        self.overlay = key
        settings().setValue("overlay", key)
        self.render()

    def _cues_changed(self, _on=False):
        settings().setValue("cues", ",".join(k for k, act in self.cue_acts.items() if act.isChecked()))
        self.render()

    def _cues(self):
        g = self.game
        kinds = tuple(k for k, act in getattr(self, "cue_acts", {}).items() if act.isChecked())
        if not kinds or not self._coach_on() or self.review is not None or not g.local_to_move() or g.over:
            return []
        if self.cue_other.isChecked():
            return coach.cues(g.board, E.opp(g.turn), None, kinds)
        return coach.cues(g.board, g.turn, g.ep, kinds)

    def _threshold(self):
        return int(settings().value("blunder_threshold", coach.THRESHOLD))

    def _set_threshold(self):
        v, ok = QInputDialog.getDouble(self, "Blunder alert", "Warn when a move loses more than (pawns):",
                                       self._threshold() / 100, 0.5, 9.0, 1)
        if ok:
            settings().setValue("blunder_threshold", round(v * 100))

    def _coach_on(self):
        g = self.game
        return g.mode in ("ai", "human") and self.link is None and not self._advice_off()

    def _zones(self):
        g, bw = self.game, self.boardw
        if not self.overlay or not self._coach_on() or self.review is not None or not g.local_to_move() or g.over:
            return {}
        if self.overlay == "coverage":
            return coach.coverage(g.board, g.turn)
        moves = bw.targets if bw.selected is not None else g.legal()
        z = coach.zones(g.board, g.turn, g.ep, moves)
        return z if self.overlay == "both" else {k: v for k, v in z.items() if v == self.overlay}

    def _blunder_alert(self, m):
        g = self.game
        if not self.alert_act.isChecked() or g.mode != "ai" or not self._coach_on():
            return False
        if self.prober is None:
            self.prober = coach.prober()
            if self.prober is None:
                return False
        uci = lambda mv: E.sqname(mv.frm) + E.sqname(mv.to) + (mv.promo or "")
        moves = [uci(h["m"]) for h in g.history]
        try:
            best, before = self.prober.probe(moves)
            _, reply = self.prober.probe(moves + [uci(m)])
        except (OSError, RuntimeError, ValueError):
            self.prober = None
            return False
        loss = coach.alert(best, uci(m), before, -reply, self._threshold(), forced=len(g.legal()) == 1)
        if not loss:
            return False
        self.clock.stop()
        box = QMessageBox(self)
        box.setWindowTitle("Blunder alert")
        box.setText("%s loses about %.1f pawns: the evaluation goes from %+.1f to %+.1f for you. Take it back?"
                    % (E.san_of(g.board, m, g.ep), loss / 100, before / 100, -reply / 100))
        back = box.addButton("Take it back", QMessageBox.ButtonRole.RejectRole)
        box.addButton("Play it", QMessageBox.ButtonRole.AcceptRole)
        box.exec()
        self.clock.start(g.turn)
        if box.clickedButton() is back:
            self.boardw.selected, self.boardw.targets = None, []
            self.note = "Move taken back after the blunder alert."
            self.render()
            return True
        return False
    def welcome(self):
        if self.profile is None and not academy.load_state():
            self.note = ("New to Kramnik chess? It looks like ordinary chess, but it isn't. Academy → Getting "
                         "started shows the difference in five minutes.")
            self.render()
            if os.environ.get("KRAMNIK_TOUR", "1") != "0":
                self.tour_open()

    def tour_open(self):
        if self.tour is None:
            self.tour = academy.TourWindow(self)
        self.tour.show(); self.tour.raise_()

    def academy_open(self):
        if self.academy is None:
            self.academy = academy.AcademyWindow(self)
        self.academy.show(); self.academy.raise_()

    def puzzles_open(self):
        if self.puzzles is None:
            self.puzzles = academy.PuzzleWindow(self)
        self.puzzles.show(); self.puzzles.raise_()

    def choose_opponent(self):
        d = OpponentDialog(self.people, self.who.currentData(), self)
        if d.exec() and d.chosen():
            self.who.setCurrentIndex(self.who.findData(d.chosen()))

    def _default_opponent(self):
        last = settings().value("opponent", "")
        names = [p.name for p in self.people]
        if last in names:
            return names.index(last)
        return min(range(len(self.people)), key=lambda i: abs(self.people[i].rating - 1500)) if self.people else 0

    def _opp_name(self):
        return self.engine.p.name if self.engine is not None else "The computer"

    def _opponent(self):
        name = self.who.currentData()
        return next((p for p in self.people if p.name == name), None)

    def _show_opponent(self):
        p = self._opponent()
        if p is None:
            self.blurb.setText(APP_NAME + "'s own engine at full strength. Build the personality engine "
                               "(engine/build_engine.sh) to choose opponents by rating and style.")
            return
        text = "%s, rated %d. %s" % (p.name, p.rating, p.style + "." if p.style else "")
        if getattr(self, "rated_box", None) is not None and self.rated_box.isChecked():
            if self.profile is None:
                text += "<br>Your first rated game: you will be asked about your experience for a starting rating."
            else:
                loss, draw, win = self.profile.preview(p.rating)
                text += ("<br>Your rating %d%s. This game: loss %+d, draw %+d, win %+d."
                         % (self.profile.rating, " (provisional, %d of %d games)" % (self.profile.games, rating.PROVISIONAL)
                            if self.profile.provisional else "", loss, draw, win))
        self.blurb.setText(text)
        self.who.setToolTip(p.bio or p.style)
        settings().setValue("opponent", p.name)

    def _start_engine(self):
        p = self._opponent()
        if self.engine is not None and (p is None or self.engine.p is not p):
            self.engine.stop()
            self.engine.close()
            self.engine = None
        if p is not None and self.engine is None:
            try:
                self.engine = (uci_engine.LeelaEngine(p) if p.engine == "leela" else uci_engine.PersonalityEngine(p))
            except OSError:
                self.engine = None
        elif self.engine is not None:
            try:
                self.engine.stop()
                self.engine.new_game()
            except (OSError, RuntimeError, ValueError):
                try:
                    self.engine.close()
                except Exception:
                    pass
                self.engine = None
                self._start_engine()

    def _on_tick(self):
        g, c = self.game, self.clock
        if not c.timed:
            self.clock_box.hide()
            return
        self.clock_box.show()
        f = c.check_flag()
        if f and not g.over:
            winner = E.opp(f)
            if self._cannot_mate(winner):
                g.over = {"type": "draw", "reason": "flag fall, but the other side cannot mate"}
            else:
                g.over = {"type": "time", "winner": winner}
            c.stop()
            self.token += 1
            if self.engine is not None:
                self.engine.stop()
            self.render()
        for col, name in (("w", "White"), ("b", "Black")):
            running = c.running == col and not g.over
            lab = self.clock_labels[col]
            lab.setText("%s %s" % (name, clocks.fmt(c.remaining(col))))
            lab.setStyleSheet("QLabel { font-family: monospace; font-size: 17pt; font-weight: bold; padding: 4px 6px;"
                              " border-radius: 6px; %s }" % ("background: #2f7de1; color: white;" if running else
                                                            "background: #e8ebef; color: #333;"))

    def _short_of_time(self, colour):
        c = self.clock
        if not c.timed:
            return False
        left = c.remaining(colour)
        return left is not None and left < SHORT_OF_TIME_MS

    def _cannot_mate(self, colour):
        pieces = [p[1] for p in self.game.board if p and p[0] == colour and p[1] != "k"]
        return not pieces or (len(pieces) == 1 and pieces[0] in "nb")

    def _opponent_book(self):
        p = self._opponent()
        if p is None or p.source != "Chessmaster" or not p.book:
            return None
        cache = self.__dict__.setdefault("_books", {})
        if p.book not in cache:
            path = cmbook.find_book(personalities.chessmaster_dir() or "", p.book)
            try:
                cache[p.book] = cmbook.read_obk(path) if path else None
            except (OSError, ValueError):
                cache[p.book] = None
        return cache[p.book]

    def _mentor_comments(self):
        global _MENTOR
        if _MENTOR is None:
            _MENTOR = {}
            threading.Thread(target=_load_mentor, daemon=True).start()
        return _MENTOR_DONE.get("comments", {})

    def _mentor_html(self, ply):
        if self._advice_off():
            return ""
        hist = self.game.history[:ply]
        key = " ".join(strip_checks(h["san"]) for h in hist)
        c = self._mentor_comments().get(key) if key else None
        if not c:
            return ""
        head = " ".join(x for x in (c["eco"], c["name"]) if x)
        return "<b>Mentor%s</b>%s" % (": " + head if head else "", (": " + c["text"]) if c["text"] else "")

    def _advice_off(self):
        r = self.rated
        return r is not None and not r["recorded"] and not self.game.over

    def _rated_in_progress(self):
        r = self.rated
        return r is not None and not r["recorded"] and not self.game.over and self.game.history

    def _record_rated(self, score, why=""):
        r = self.rated
        if r is None or r["recorded"] or self.profile is None:
            return
        r["recorded"] = True
        me, them = player_name(), "%s (%d)" % (r["opponent"], r["rating"])
        pgn = self.game.pgn(*((me, them) if r["colour"] == "w" else (them, me)))
        d = self.profile.record(r["opponent"], r["rating"], score, r["colour"], len(self.game.history), pgn)
        self.note = "Rated%s: your rating %+d → %d." % (" (" + why + ")" if why else "", d, self.profile.rating)
        r["line"] = "Your rating: %+d → %d." % (d, self.profile.rating)
        self._show_opponent()

    def _ensure_profile(self):
        if self.profile is not None:
            return True
        labels = [l for l, _ in rating.LEVELS]
        choice, ok = QInputDialog.getItem(self, "Your first rated game",
                                          "Chessmaster-style ratings start from an estimate. How much chess do you play?",
                                          labels, 2, False)
        if not ok:
            return False
        self.profile = rating.Profile(player_name(), dict(rating.LEVELS)[choice])
        self.profile.save()
        return True

    def _adjourn(self):
        r, g, c = self.rated, self.game, self.clock
        c.stop()
        rating.save_adjourned({"opponent": r["opponent"], "rating": r["rating"], "colour": r["colour"],
                               "sans": [h["san"] for h in g.history],
                               "clock": {"kind": c.kind, "args": list(c.args), "left": c.left, "moves": c.moves}})
        r["recorded"] = True

    def _resume_adjourned(self, state):
        i = next((i for i in range(self.who.count()) if self.who.itemData(i) == state["opponent"]), -1)
        if i < 0:
            QMessageBox.information(self, "Adjourned game", "%s is no longer available; the game cannot be resumed."
                                    % state["opponent"])
            rating.clear_adjourned()
            return False
        self.who.setCurrentIndex(i)
        self.mode.setCurrentIndex(self.mode.findData("ai"))
        self.side.setCurrentIndex(self.side.findData(state["colour"]))
        self._start_engine()
        self.game = Game("ai", state["colour"])
        self.game.opp_book = self._opponent_book()
        for san in state["sans"]:
            m = self.game.move_from_san(san)
            if m is None:
                break
            self.game.do_move(m)
        ck = state["clock"]
        self.clock = clocks.Clock(ck["kind"], ck["args"])
        self.clock.left, self.clock.moves = {k: float(v) for k, v in ck["left"].items()}, dict(ck["moves"])
        self.clock.start(self.game.turn)
        self.rated = {"opponent": state["opponent"], "rating": state["rating"], "colour": state["colour"],
                      "recorded": False}
        rating.clear_adjourned()
        return True

    def new_game(self):
        if self._rated_in_progress():
            box = QMessageBox(self)
            box.setWindowTitle("The rated game is not finished")
            box.setText("Adjourn it to finish later, or resign it (a loss)?")
            adj = box.addButton("Adjourn", QMessageBox.ButtonRole.AcceptRole)
            res = box.addButton("Resign", QMessageBox.ButtonRole.DestructiveRole)
            box.addButton(QMessageBox.StandardButton.Cancel)
            box.exec()
            if box.clickedButton() is adj:
                self._adjourn()
            elif box.clickedButton() is res:
                self._record_rated(0, "resigned")
            else:
                return
        if self.link is None and self.rated_box.isChecked() and self.mode.currentData() == "ai":
            st = rating.load_adjourned()
            if st and QMessageBox.question(self, "Adjourned game",
                                           "Resume your adjourned rated game against %s (after %d moves)?"
                                           % (st["opponent"], len(st["sans"]))) == QMessageBox.StandardButton.Yes:
                self.token += 1
                self.review = None
                if self._resume_adjourned(st):
                    self.orient = self.game.human
                    self.boardw.selected, self.boardw.targets = None, []
                    self.note = "Resumed: rated game against %s." % st["opponent"]
                    self.offer_bar.hide()
                    self.render()
                    self.maybe_ai()
                    return
        if self.link is not None:
            if not self.link.is_host or self.link.sock is None:
                return
            colour = "w" if self.game.human == "b" else "b"
            self.link.start_game(E.opp(colour))
            self._start_net_game(colour)
            return
        self.token += 1
        self.review = None
        self._restarts = 0
        self._postgame_done = False
        self.tourney_game = None
        self._start_engine()
        self.game = Game(self.mode.currentData(), self.side.currentData())
        self.game.opp_book = self._opponent_book()
        self.rated = None
        p = self._opponent()
        if self.rated_box.isChecked() and self.game.mode == "ai" and p is not None and self._ensure_profile():
            self.rated = {"opponent": p.name, "rating": p.rating, "colour": self.game.human, "recorded": False}
            self._show_opponent()
        kind, args = self.tc.currentData()
        if self.rated is not None and kind == "untimed":
            kind, args = "fischer", (10, 3)
            self._pending_note = "Rated games are timed: Fischer 10+3."
        self.clock = clocks.Clock(kind, args)
        self.clock.start("w")
        self.orient = "w" if self.game.mode == "self" else self.game.human
        self.boardw.selected, self.boardw.targets = None, []
        self.note, self._pending_note = getattr(self, "_pending_note", ""), ""
        self.offer_bar.hide()
        self.render()
        self.maybe_ai()

    def do_move(self, m, remote=False):
        self.offer_bar.hide()
        self.note = ""
        mover = self.game.turn
        said = self._self_capture_words(m) if m.kind == "self" and not self.rated else ""
        san = self.game.do_move(m)
        if said:
            self.note = "%s %s: %s." % (san, said[0], said[1])
        if self.game.over:
            self.clock.stop()
        elif self.clock.moved(mover):
            self._on_tick()
        self.boardw.selected, self.boardw.targets = None, []
        if self.link is not None and not remote:
            self.link.send(t="move", ply=len(self.game.history) - 1, san=san)
        self.render()
        self.maybe_ai()
        self.maybe_coach()

    def _self_capture_words(self, m):
        from . import kansas as K
        g = self.game
        who = ("you" if g.mode == "ai" and g.turn == g.human else self._opp_name() if g.mode == "ai" else
               "White" if g.turn == "w" else "Black")
        return "by " + who, K.phrase(K.motif(g.board, g.turn, g.ep, m), g.board[m.frm][1], g.board[m.to][1])

    def maybe_coach(self):
        g = self.game
        self.coach_label.setText("")
        if (not self.coach_box.isChecked() or self.rated or g.mode != "ai" or g.over or not g.local_to_move()
                or self.review is not None or not analysis.available()):
            return
        from . import kansas as K
        fen, ply = K.to_fen(g.board, g.turn, g.ep, g.half, len(g.history) // 2 + 1), len(g.history)

        def look():
            with self.coach_lock:
                if self.coach_rs is None:
                    self.coach_rs = K.RuleSwitch(analysis.BINARY, analysis.VARIANTS, 30000)
                try:
                    return K.coach(fen, self.coach_rs)
                except (OSError, RuntimeError, ValueError):
                    return None
        th = ThinkThread(ply, look)
        th.done.connect(self._coached)
        th.finished.connect(lambda: self.threads.remove(th) if th in self.threads else None)
        self.threads.append(th)
        th.start()

    def _coached(self, ply, word):
        g = self.game
        if word is None or ply != len(g.history) or g.over or not g.local_to_move() or self.rated:
            return
        colour = "#1a7f37" if word[0] == "chance" else "#b35900"
        self.coach_label.setText("<span style='color:%s'><b>Coach:</b> %s</span>" % (colour, word[1]))

    def on_square(self, i, by=None):
        g = self.game
        if self.review is not None or not g.local_to_move() or not self.mouse_may_move(by):
            return
        if self.link is not None and self.link.sock is None:
            return
        bw = self.boardw
        if bw.selected is not None:
            hits = [m for m in bw.targets if m.to == i]
            if hits:
                m = self.ask_promo(hits) if len(hits) > 1 and hits[0].promo else hits[0]
                if m is not None and not self._blunder_alert(m):
                    self.do_move(m)
                return
        p = g.board[i]
        if p and p[0] == g.turn:
            bw.selected = i
            bw.targets = [m for m in g.legal() if m.frm == i]
        else:
            bw.selected, bw.targets = None, []
        self.render()

    def ask_promo(self, hits):
        d = QDialog(self)
        d.setWindowTitle("Promote to")
        row = QHBoxLayout(d)
        chosen = []
        for t in "qrbn":
            b = QPushButton(E.GLYPH[self.game.turn][t])
            b.setFont(QFont("DejaVu Sans", 28))
            b.clicked.connect(lambda _c=False, t=t: (chosen.append(t), d.accept()))
            row.addWidget(b)
        d.exec()
        return next((m for m in hits if chosen and m.promo == chosen[0]), None)

    def maybe_ai(self):
        g = self.game
        if self.review is not None or not g.computer_to_move():
            return
        self.render(thinking=True)
        tok, turn = self.token, g.turn
        bm = g.book_move()
        if bm is not None:
            declines = g.p_offer["pending"]
            g.p_offer["pending"] = False

            def play():
                if tok != self.token or g is not self.game or g.over or g.turn != turn:
                    return
                self.do_move(bm)
                if declines:
                    self.note = "%s declines your draw offer — far too early." % self._opp_name()
                    self.render()
            QTimer.singleShot(300 + int(random.random() * 400), play)
            return
        if self.engine is not None:
            clk = self.clock.uci() if self.clock.timed else None
            moves, eng, legal = [E.sqname(h["m"].frm) + E.sqname(h["m"].to) + (h["m"].promo or "") for h in g.history], \
                self.engine, g.legal()

            target = think_time(clk, turn, len(moves), random.random())
            ply = len(g.history)

            def think():
                t0 = time.monotonic()
                try:
                    u = eng.choose(moves, clock=clk) if clk else eng.choose(moves, movetime_ms=int(THINK_S * 1000))
                except (OSError, RuntimeError, ValueError):
                    return ENGINE_FAILED
                if u is None and legal:
                    return ENGINE_FAILED
                m = next((m for m in legal if E.sqname(m.frm) + E.sqname(m.to) + (m.promo or "") == u), None)
                if m is not None:
                    try:
                        self._resign_values[ply] = g.resign_value()
                    except Exception:
                        self._resign_values[ply] = None
                while time.monotonic() - t0 < target and self.token == tok:
                    time.sleep(0.05)
                return m
        else:
            board, turn_, ep, banned = g.board[:], g.turn, g.ep, g.banned_keys()

            def think():
                return E.best_move(board, turn_, ep, t=THINK_S, d=MAX_DEPTH, banned=banned,
                                   cancel=lambda: self.token != tok)
        th = ThinkThread(tok, think)
        th.done.connect(self._thought)
        th.finished.connect(lambda: self.threads.remove(th) if th in self.threads else None)
        self.threads.append(th)
        th.start()

    def _thought(self, tok, m):
        g = self.game
        if tok != self.token or g.over:
            return
        if m is ENGINE_FAILED:
            if self._restarts < 1:
                self._restarts += 1
                name = self._opp_name()
                try:
                    self.engine.close()
                except Exception:
                    pass
                self.engine = None
                self._start_engine()
                self.note = "%s's engine stopped and was restarted." % name
                self.maybe_ai()
            else:
                self.note = "The opponent's engine failed again. Save the game (Save PGN) and start a new one."
                self.render()
            return
        if m is None:
            g.check_end()
            self.render()
            return
        if g.p_offer["pending"]:
            g.p_offer["pending"] = False
            if g.ai_accepts_draw(m):
                g.over = {"type": "draw", "reason": "by agreement"}
                self.render()
                return
            self.do_move(m)
            if not g.over:
                self.note = "%s declines your draw offer — play on." % self._opp_name()
                self.render()
            return
        v = self._resign_values.pop(len(g.history), None) if self.engine is not None else getattr(m, "v", None)
        self._resign_values.clear()
        if g.ai_resigns(v, self._short_of_time(E.opp(g.turn))):
            self.token += 1
            g.over = {"type": "resign", "winner": E.opp(g.turn)}
            self.clock.stop()
            self.offer_bar.hide()
            self.render()
            return
        offer = g.ai_offers_draw(m)
        self.do_move(m)
        if offer and not g.over:
            g.offers = {"count": g.offers["count"] + 1, "last_ply": len(g.history)}
            self.offer_label.setText("%s offers a draw." % self._opp_name())
            self.offer_bar.show()

    def undo(self):
        if self.link is not None or not self.game.history:
            return
        if self._rated_in_progress():
            self.note = "No take-backs in a rated game."
            self.render()
            return
        self.token += 1
        self.review = None
        self.game.undo()
        self.boardw.selected, self.boardw.targets = None, []
        self.offer_bar.hide()
        if self.game.mode == "self":
            self.note = "Self-play paused — press ⏭ to resume."
        self.render()

    def flip(self):
        self.orient = E.opp(self.orient)
        self.render()

    def go_to(self, ply):
        self.review = None if ply >= len(self.game.history) else max(0, ply)
        self.boardw.selected, self.boardw.targets = None, []
        self.render()
        if self.review is None:
            self.maybe_ai()

    def nav(self, delta):
        n = len(self.game.history)
        self.go_to(max(0, (n if self.review is None else self.review) + delta))

    def offer_draw(self):
        g = self.game
        if g.over or self.review is not None:
            return
        if g.mode == "self":
            self.note = "You are only watching — they decide."
        elif g.mode == "human":
            self.offer_label.setText("%s offers a draw." % ("White" if g.turn == "w" else "Black"))
            self.offer_bar.show()
        elif g.mode == "net":
            if self.link and self.link.sock is not None:
                self.link.send(t="draw_offer")
                self.note = "Draw offered — waiting for %s." % self.link.peer_name
        elif g.turn != g.human or g.p_offer["pending"]:
            return
        elif len(g.history) - g.p_offer["last_ply"] < 12:
            self.note = "Too soon to offer again."
        else:
            g.p_offer = {"pending": True, "last_ply": len(g.history)}
            self.note = "Draw offered — make your move; %s will answer with theirs." % self._opp_name()
        self.render()

    def accept_draw(self):
        if self.game.over or not self.offer_bar.isVisible():
            return
        self.token += 1
        if self.game.mode == "net" and self.link:
            self.link.send(t="draw_accept")
        self.game.over = {"type": "draw", "reason": "by agreement"}
        self.offer_bar.hide()
        self.render()

    def decline_draw(self):
        if self.game.mode == "net" and self.link:
            self.link.send(t="draw_decline")
        self.offer_bar.hide()

    def resign(self, confirm=True):
        g = self.game
        if g.over or self.review is not None:
            return
        if g.mode == "self":
            self.note = "You are only watching — they decide."
            self.render()
            return
        loser = g.turn if g.mode == "human" else g.human
        if confirm and QMessageBox.question(self, "Resign", "%s resigns — are you sure?" %
                                            ("White" if loser == "w" else "Black")) != QMessageBox.StandardButton.Yes:
            return
        self.token += 1
        if g.mode == "net" and self.link:
            self.link.send(t="resign")
        g.over = {"type": "resign", "winner": E.opp(loser)}
        g.p_offer["pending"] = False
        self.offer_bar.hide()
        self.render()

    def _pgn_dir(self):
        d = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "savedGames")
        return d if os.path.isdir(d) else os.path.expanduser("~")

    def save_pgn(self):
        import time
        name = "kramnik_%s.pgn" % time.strftime("%Y%m%d_%H%M")
        path, _ = QFileDialog.getSaveFileName(self, "Save PGN", os.path.join(self._pgn_dir(), name),
                                              "PGN (*.pgn)")
        if path:
            peer = self.link.peer_name if self.link else "Opponent"
            with open(path, "w") as f:
                f.write(self.game.pgn(*self.game.names(self.my_name, peer)))

    def load_pgn_file(self):
        if self.link is not None:
            return
        path, _ = QFileDialog.getOpenFileName(self, "Load PGN", self._pgn_dir(), "PGN (*.pgn *.txt)")
        if path:
            with open(path, errors="replace") as f:
                self.load_pgn_text(f.read())

    def load_pgn_text(self, text):
        self.token += 1
        g, bad = load_pgn(text)
        self.game = g
        self.mode.setCurrentIndex(max(0, self.mode.findData(g.mode)))
        self.side.setCurrentIndex(max(0, self.side.findData(g.human)))
        self.orient = "w" if g.mode == "self" else g.human
        self.review = None
        self.offer_bar.hide()
        self.render()
        if bad:
            QMessageBox.warning(self, "Load PGN", "Loaded %d move(s); could not interpret \"%s\". The rest was "
                                "skipped." % (len(g.history), bad))
        self.maybe_ai()

    def host_dialog(self):
        self.open_lobby("host")

    def join_dialog(self):
        self.open_lobby("join")

    def _net_ui(self, on):
        for w in (self.mode, self.side, self.undo_btn):
            w.setEnabled(not on)
        self.host_act.setEnabled(not on)
        self.join_act.setEnabled(not on)
        self.lobby_act.setEnabled(not on)
        self.leave_act.setEnabled(on)
        self.chat_box.setVisible(on)

    def start_hosting(self, name, port, colour, password="", address=None):
        self.my_name = name
        link = Link(name, self, password)
        if not link.host(port, address):
            QMessageBox.warning(self, "Host", "Could not listen on TCP port %d." % port)
            return False
        self.link, self.host_colour = link, colour
        link.connected.connect(self._guest_arrived)
        self._wire(link)
        self._net_ui(True)
        self.token += 1
        self.game = Game("net", colour)
        self.clock = clocks.Clock()
        self.rated = None
        self.orient = colour
        self._announce()
        self.note = "Hosting on TCP %d — waiting for an opponent%s." % (
            link.port, " (heard on the LAN; over Tailscale they type this computer's address)"
            if self.announcer and self.announcer.proc else "")
        self.render()
        return True

    def _announce(self):
        if self.sgw_local_net:
            return
        if self.announcer is None:
            self.announcer = LanAnnouncer()
        self.announcer.start(self.link.port, "%s's %s game" % (self.my_name, APP_NAME), name=self.my_name, max_players=2,
                             version=VERSION)

    def _guest_arrived(self, peer):
        if self.announcer:
            self.announcer.stop()
        self.chat_log.appendPlainText("%s joined." % peer)
        self.link.start_game(E.opp(self.host_colour))
        self._start_net_game(self.host_colour)

    def start_joining(self, name, host, port, password=""):
        self.my_name = name
        link = Link(name, self, password)
        self.link = link
        link.started.connect(self._start_net_game)
        link.connected.connect(lambda peer: self.chat_log.appendPlainText("Playing %s." % peer))
        self._wire(link)
        self._net_ui(True)
        self.token += 1
        self.note = "Connecting to %s:%d ..." % (host, port)
        self.render()
        link.join(host, port)

    def _wire(self, link):
        link.moved.connect(self._remote_move)
        link.draw_offered.connect(self._remote_offer)
        link.draw_answered.connect(self._remote_answer)
        link.resigned.connect(self._remote_resign)
        link.chat.connect(lambda text: self.chat_log.appendPlainText("%s: %s" % (link.peer_name, text)))
        link.closed.connect(self._peer_gone)

    def _start_net_game(self, colour):
        self.token += 1
        self.review = None
        self.game = Game("net", colour)
        self.clock = clocks.Clock()
        self.rated = None
        self.orient = colour
        self.boardw.selected, self.boardw.targets = None, []
        self.offer_bar.hide()
        self.note = "New game against %s — you play %s." % (self.link.peer_name,
                                                                 "White" if colour == "w" else "Black")
        self.new_btn.setEnabled(self.link.is_host)
        self.render()

    def _remote_move(self, ply, san):
        g = self.game
        m = g.move_from_san(san) if (ply == len(g.history) and not g.over and g.turn != g.human) else None
        if m is None:
            why = "%s sent a move this board cannot play (%s at ply %d); the connection was closed." % (
                self.link.peer_name, san, ply)
            self.chat_log.appendPlainText(why)
            self.link.close()
            self.note = why
            self.render()
            return
        self.review = None
        self.do_move(m, remote=True)

    def _remote_offer(self):
        if not self.game.over:
            self.offer_label.setText("%s offers a draw." % self.link.peer_name)
            self.offer_bar.show()

    def _remote_answer(self, accepted):
        if accepted and not self.game.over:
            self.game.over = {"type": "draw", "reason": "by agreement"}
        self.note = "" if accepted else "%s declines the draw — play on." % self.link.peer_name
        self.render()

    def _remote_resign(self):
        if not self.game.over:
            self.game.over = {"type": "resign", "winner": self.game.human}
            self.render()

    def _peer_gone(self, why):
        self.chat_log.appendPlainText(why)
        if self.link and self.link.is_host:
            self.note = "%s — waiting for another opponent." % why
            self.new_btn.setEnabled(False)
            self._announce()
        else:
            self.note = why
        self.render()

    def send_chat(self):
        text = self.chat_in.text().strip()
        if text and self.link and self.link.sock is not None:
            self.link.send(t="chat", text=text[:300])
            self.chat_log.appendPlainText("%s: %s" % (self.my_name, text))
        self.chat_in.clear()

    def leave_network(self):
        if self.announcer:
            self.announcer.stop()
        if self.sgw_players is not None:
            self.sgw_players.stop_all()
        self.sgw_local_net = False
        if self.link:
            self.link.close()
            self.link.deleteLater()
        self.link = None
        self._net_ui(False)
        self.new_btn.setEnabled(True)
        self.new_game()

    def closeEvent(self, ev):
        if getattr(self, "analysis", None) is not None:
            self.analysis.stop()
        if getattr(self, "board3d", None) is not None:
            self.board3d.cleanup_gl()
        self.token += 1
        if self.postgame is not None:
            self.postgame.close()
        if self.tourney is not None:
            self.tourney.close()
        if self.announcer:
            self.announcer.stop()
        if self.link:
            self.link.close()
        if self._rated_in_progress():
            self._adjourn()
        if self.engine is not None:
            self.engine.stop()
        for th in list(self.threads):
            th.wait(3000)
        if self.engine is not None:
            self.engine.close()
        if self.prober is not None:
            self.prober.close()
        if self.coach_rs is not None:
            self.coach_rs.close()
        for w in (self.academy, self.puzzles, self.tour):
            if w is not None:
                w.close()
        super().closeEvent(ev)

    def render(self, thinking=False):
        g = self.game
        live = self.review is None
        ply = len(g.history) if live else self.review
        bw = self.boardw
        bw.board = g.board if live else g.board_at(ply)
        bw.orient = self.orient
        self._pad_show()
        bw.last = g.history[ply - 1]["m"] if ply > 0 else None
        bw.hints = g.book_hints() if (live and g.local_to_move() and g.mode != "net" and not self._advice_off()
                                      and self._analysis_on() and self.analysis is not None
                                      and self.analysis.on("book") and self.analysis.on("bookboard")) else []
        if not live:
            bw.selected, bw.targets = None, []
        bw.zones = self._zones()
        bw.arrows = self._cues()
        bw.faded = (set(coach.pawn_hints(bw.board)) if getattr(self, "pawn_act", None) and self.pawn_act.isChecked()
                    and self._coach_on() else set())
        bw.update()
        self.status.setText(self._status_html(thinking))
        self._render_moves(ply)
        stats = g.book_stats(ply)
        bw.preview = []
        if self._advice_off():
            self.openings.setText("<span style='color:gray'>No advice during a rated game.</span>")
            self._fill_book([], ply)
        elif stats:
            total = sum(n for _, n, _ in stats)
            self.openings.setText("Grandmasters here (%d game%s), most played first:" % (total, "s" if total != 1 else ""))
            self._fill_book(stats, ply)
        else:
            self.openings.setText("<span style='color:gray'>Out of the grandmaster book.</span>" if ply else "")
            self._fill_book([], ply)
        self.mentor.setText(self._mentor_html(ply))
        if self._analysis_on():
            self._analysis_render(ply)
        else:
            bw.cands, bw.heat = [], {}
            bw.book, bw.book_to = {}, {}
            if getattr(self, "analysis", None) is not None:
                self.analysis.stop()
                self.analysis.pos = None
        self.offer_btn.setEnabled(not g.over)
        self.resign_btn.setEnabled(not g.over)
        if g.over and self.rated is not None and not self.rated["recorded"]:
            w = g.over.get("winner")
            self._record_rated(0.5 if w is None else 1.0 if w == self.rated["colour"] else 0.0)
            self.status.setText(self._status_html(thinking))
        self.undo_btn.setEnabled(not self._rated_in_progress())
        if g.over and self.tourney_game is not None and self.tourney is not None:
            w = g.over.get("winner")
            self.tourney.game_over(0.5 if w is None else 1.0 if w == "w" else 0.0)
        if g.over and g.mode == "ai" and not self._postgame_done and g.history:
            self._postgame_done = True
            self._show_postgame()

    def rating_history(self):
        if self.profile is None:
            self.note = "No rated games yet: tick \"Rated game\" to start a rating."
            self.render()
            return
        self.history_dlg = postgame.RatingHistoryDialog(self, self.profile, rating.PROVISIONAL)
        self.history_dlg.show()

    def tournament_new(self):
        if not self.people:
            return
        w = tourney_ui.new_tournament(self)
        if w is not None:
            if self.tourney is not None:
                self.tourney.close()
            self.tourney = w
            w.show()

    def tournament_resume(self):
        w = tourney_ui.resume(self)
        if w is None:
            self.note = "No saved tournament."
            self.render()
            return
        if self.tourney is not None:
            self.tourney.close()
        self.tourney = w
        w.show()

    def tournament_show(self):
        if self.tourney is not None:
            self.tourney.show(); self.tourney.raise_()

    def _show_postgame(self):
        if not analysis.available() or os.environ.get("KRAMNIK_POSTGAME", "1") == "0":
            return
        g = self.game
        w = g.over.get("winner")
        result = 0.5 if w is None else 1.0 if w == "w" else 0.0
        opp = self._opp_name()
        white, black = (player_name(), opp) if g.human == "w" else (opp, player_name())
        moves = [E.sqname(h["m"].frm) + E.sqname(h["m"].to) + (h["m"].promo or "") for h in g.history]
        sans = [h["san"] for h in g.history]
        mine = self.profile.rating if self.profile is not None else (self._opponent().rating if self._opponent() else 1400)
        line = self.rated.get("line", "") if self.rated else ""
        if self.postgame is not None:
            self.postgame.close()
        self.postgame = postgame.PostGameDialog(self, moves, sans, result, white, black, self.people, opp, mine, line)
        self.postgame.show()

    def _status_html(self, thinking):
        g = self.game
        if self.review is not None:
            return ("<span style='color:#2f7de1'>Reviewing</span> — after %d of %d plies<br><small>◀ ▶ "
                    "to step, click a move, ⏭ returns to the game</small>" % (self.review, len(g.history)))
        note = "<br><small style='color:#2f7de1'>%s</small>" % self.note if self.note else ""
        if g.over:
            o = g.over
            won = "White" if o.get("winner") == "w" else "Black"
            lost = "Black" if o.get("winner") == "w" else "White"
            text = {"mate": "Checkmate — <b>%s wins!</b>" % won,
                    "time": "%s ran out of time — <b>%s wins!</b>" % (lost, won),
                    "resign": "%s resigns — <b>%s wins!</b>" % (lost, won),
                    "stalemate": "Stalemate — <b>draw.</b>"}.get(o["type"], "Draw — <b>%s.</b>" % o.get("reason"))
            return text + note
        side = "White" if g.turn == "w" else "Black"
        chk = " <span style='color:#e06666'>(in check)</span>" if g.in_check() else ""
        who = ""
        if g.mode == "ai":
            who = " — your move" if g.turn == g.human else (" — thinking…" if thinking else " — %s to move" % self._opp_name())
        elif g.mode == "self":
            who = " — thinking…" if thinking else ""
        elif g.mode == "net" and self.link is not None:
            who = " — your move" if g.turn == g.human else " — %s to move" % (self.link.peer_name or "opponent")
        return ("<span style='color:#2f7de1'>%s to move</span>%s%s%s<br><small>No castling · capturing your "
                "own pieces is allowed</small>" % (side, chk, who, note))

    def _render_moves(self, cur):
        parts = []
        for i, h in enumerate(self.game.history):
            if i % 2 == 0:
                parts.append("<span style='color:gray'>%d.</span>" % (i // 2 + 1))
            style = "color:#9b4dca;" if h["self"] else "color:inherit;"
            if i + 1 == cur:
                style += "background:#ffe58a;"
            parts.append("<a href='#%d' style='text-decoration:none;%s'>%s%s</a>" % (
                i + 1, style, h["san"], "<small>(self)</small>" if h["self"] else ""))
        self.moves.setHtml(" ".join(parts) or "<span style='color:gray'>No moves yet.</span>")


def main(argv=None):
    try:
        from PyQt6.QtGui import QSurfaceFormat
        from .boardgl import surface_format
        QApplication.setAttribute(Qt.ApplicationAttribute.AA_ShareOpenGLContexts)
        QSurfaceFormat.setDefaultFormat(surface_format())
    except Exception:
        pass
    app = QApplication(sys.argv if argv is None else argv)
    app.setApplicationName("kramnikChess")
    app.setApplicationDisplayName(APP_NAME)
    f = app.font()
    f.setPointSizeF(max(f.pointSizeF(), 12.5))
    app.setFont(f)
    from . import numpad_zoom
    numpad_zoom.install(app)
    from .together import start_child, lobby_on_start
    w = MainWindow()
    if start_child(w):
        pass
    else:
        legacy.migrate()
        w.showMaximized()
        w.welcome()
        lobby_on_start(w)
    ret = app.exec()
    if getattr(w, "board3d", None) is not None:
        w.board3d.cleanup_gl()
    from PyQt6 import sip
    sip.delete(w)
    return ret
