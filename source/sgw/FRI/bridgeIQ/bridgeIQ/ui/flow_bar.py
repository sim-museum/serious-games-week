# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QObject, QSettings, Qt, QTimer
from PyQt6.QtGui import QAction, QKeySequence, QShortcut
from PyQt6.QtWidgets import (
    QButtonGroup, QFrame, QHBoxLayout, QLabel, QMenu, QMessageBox, QPushButton, QStackedWidget,
    QToolButton, QVBoxLayout, QWidget,
)

SETTINGS = ("bridgeIQ", "layout")

KEYS = {
    "match": "Ctrl+M", "compare": "Ctrl+R", "dd": "Ctrl+D", "next": "Ctrl+N",
    "table": "Ctrl+1", "analysis": "Ctrl+2", "compare_view": "Ctrl+3", "palette": "Ctrl+K",
    "score": "Ctrl+G", "help": "?",
}

MOVED_KEYS = {
    "&Open All Hands": "Ctrl+H",
    "&Bidding Information": "Ctrl+B",
    "&Previous Deal": "Ctrl+PgUp",
    "&Repeat Deal": "Ctrl+Shift+R",
    "&Help Contents": "",
    "&New Deal": "",
}

KEYS_HELP = """bridgeIQ keys (pokerIQ uses the same ones where it can)

The flow
  Ctrl+M        start a closed-room match (biq plays the same deal in the closed room)
  Ctrl+N        next board (in a match: the next comparison board; otherwise a new deal)
  Ctrl+R        compare the rooms side by side (the last board both rooms finished)
  Ctrl+D        DD review: the compare view at the first card that lost a trick double dummy
  Ctrl+G        match score (teams score)

Views
  Ctrl+1 / Ctrl+2 / Ctrl+3   table / analysis (3 x 3 board) / compare
  numpad 0 or F10            table <-> analysis (pokerIQ: the other Theory of Mind board)
  numpad 1-9 or F1-F9        magnify that part of the window (analysis view: that pane);
                             the same key, Esc or numpad Enter returns. F7 F8 F9 = top row,
                             F4 F5 F6 = middle, F1 F2 F3 = bottom, like the numpad.

In the compare view
  Left / Right  card back / on       Up / Down (PgUp / PgDn)  trick back / on
  Home / End    start / end          F / Shift+F              next / previous DD error
  O / C         play on from here in the open room / the closed room
  B             try another call     Esc                      back to the table

Commands
  Ctrl+K        command palette: every menu command, by typing part of its name
  ?             this list
  Ctrl+H open all hands, Ctrl+B bidding information, Ctrl+PgUp previous deal, Ctrl+Shift+R repeat deal,
  Ctrl+I interpret the auction, Space next card, bids: 1c-7n, p = pass, x = double; cards: suit then rank
"""


_PILL = """
QPushButton {{ background: #1b2734; color: #8fa1b3; border: 1px solid #2f4152; border-radius: 14px;
              padding: 4px 14px; font-size: 13px; font-weight: 600; }}
QPushButton:hover {{ border-color: #d9b25b; color: #e8eef6; }}
QPushButton:disabled {{ color: #4d5d6c; border-color: #22303d; }}
QPushButton[state="now"] {{ background: #d9b25b; color: #10161d; border-color: #f0cf7a; }}
QPushButton[state="done"] {{ background: #1f3b2c; color: #9fe0b5; border-color: #2f6b47; }}
QPushButton[state="go"] {{ background: #2a7d4f; color: #f4fff8; border-color: #3fb950; }}
{extra}
"""


def _pill(text, tip, extra=""):
    b = QPushButton(text)
    b.setStyleSheet(_PILL.format(extra=extra))
    b.setToolTip(tip)
    b.setCursor(Qt.CursorShape.PointingHandCursor)
    b.setFocusPolicy(Qt.FocusPolicy.NoFocus)
    return b


def _set_state(btn, state):
    if btn.property("state") != state:
        btn.setProperty("state", state)
        btn.style().unpolish(btn)
        btn.style().polish(btn)


def compare_runs(win, board_number=None):
    from backend.models import BenTable
    found = {}
    tm = getattr(win, "teams_match", None)
    if tm is not None:
        for bn, runs in tm.board_runs.items():
            o, c = runs.get(BenTable.OPEN), runs.get(BenTable.CLOSED)
            if o is not None and c is not None and getattr(o, "played", False) and getattr(c, "played", False):
                found[bn] = (o, c)
    st = getattr(win, "scoring_table", None)
    pairs = {}
    for r in (st.results if st is not None else []):
        run = getattr(r, "board_run", None)
        if run is None:
            continue
        side = "c" if getattr(run, "table", None) == BenTable.CLOSED else "o"
        pairs.setdefault(r.board_number, {})[side] = run
    for bn, d in pairs.items():
        if "o" in d and "c" in d and bn not in found:
            found[bn] = (d["o"], d["c"])
    if not found:
        return None
    if board_number is None:
        cur = getattr(getattr(getattr(win, "controller", None), "board", None), "board_number", None)
        board_number = cur if cur in found else list(found)[-1]
    if board_number not in found:
        return None
    o, c = found[board_number]
    return o, c, board_number


class FlowController(QObject):

    def __init__(self, win):
        super().__init__(win)
        self.win = win
        self.view = "table"
        self.compare = None
        self.compare_board = None
        self._build_views()
        self._build_bar()
        self._tidy_toolbar()
        self._menus()
        self._keys()
        self._timer = QTimer(self)
        self._timer.setInterval(400)
        self._timer.timeout.connect(self.refresh)
        self._timer.start()
        self.refresh()

    def _build_views(self):
        win = self.win
        lay = win.centralWidget().layout()
        content = lay.itemAt(0).widget()
        lay.removeWidget(content)
        self.stack = QStackedWidget()
        self.stack.addWidget(content)
        self.compare_page = QWidget()
        self.compare_page.setObjectName("comparePage")
        v = QVBoxLayout(self.compare_page)
        v.setContentsMargins(4, 4, 4, 4)
        v.setSpacing(0)
        self.compare_empty = QLabel("No board has been played in both rooms yet.\n\n"
                                    "Start a closed-room match (Ctrl+M), bid and play the board, then "
                                    "Compare (Ctrl+R).")
        self.compare_empty.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.compare_empty.setStyleSheet("color: #c9d4df; font-size: 18px;")
        v.addWidget(self.compare_empty)
        self.stack.addWidget(self.compare_page)
        lay.insertWidget(0, self.stack, 1)
        win.view_stack = self.stack

    def _build_bar(self):
        win = self.win
        bar = QFrame()
        bar.setObjectName("flowBar")
        bar.setStyleSheet("#flowBar { background: #0d141c; border-bottom: 1px solid #243447; }"
                          "#flowBar QLabel { color: #8fa1b3; }")
        bar.setFixedHeight(46)
        h = QHBoxLayout(bar)
        h.setContentsMargins(10, 6, 10, 6)
        h.setSpacing(6)
        title = QLabel("bridgeIQ")
        title.setStyleSheet("color: #d9b25b; font-size: 16px; font-weight: 700; padding-right: 8px;")
        h.addWidget(title)

        self.start_btn = _pill("▶ Closed-room match",
                               "Start a closed-room match (Ctrl+M): you and biq play the open room while "
                               "four biq bots play the same deal in the closed room; IMPs board by board.")
        _set_state(self.start_btn, "go")
        self.start_btn.clicked.connect(self.start_match)
        h.addWidget(self.start_btn)
        self.other_btn = QToolButton()
        self.other_btn.setText("▾")
        self.other_btn.setToolTip("Other ways to play: a single deal, tournaments, match control, "
                                  "deal files, lesson decks")
        self.other_btn.setPopupMode(QToolButton.ToolButtonPopupMode.InstantPopup)
        self.other_btn.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.other_btn.setStyleSheet("QToolButton { color: #c9d4df; background: #1b2734; border: 1px solid "
                                     "#2f4152; border-radius: 12px; padding: 3px 8px; }"
                                     "QToolButton::menu-indicator { image: none; }")
        m = QMenu(self.other_btn)
        for text, fn in (("Single deal (no closed room)", self.single_deal),
                         ("Pairs tournament", win._on_pair_tournament),
                         ("Teams tournament", win._on_team_tournament),
                         ("Match control…", win._on_match_control),
                         ("Open deal file…", win._on_open_file),
                         ("Lesson deck…", win._on_lesson_deck)):
            m.addAction(text, fn)
        self.other_btn.setMenu(m)
        h.addWidget(self.other_btn)
        h.addSpacing(10)

        self.steps = {}
        specs = (
            ("bid", "Bid", "The auction: use the bidding box or type 1c-7n, p, x."),
            ("play", "Play", "Card play: click a card or type suit then rank (S then K). Space = next card."),
            ("compare", "Compare", "Compare the open room (you + biq) with the closed room (biq + biq) "
                                   "side by side, card by card (Ctrl+R)."),
            ("dd", "DD review", "Where play disagreed with double dummy, in both rooms: jumps to the first "
                                "card that lost a trick; F / Shift+F next / previous, O / C play on from "
                                "there in the open / closed room (Ctrl+D)."),
            ("next", "Next board ▶", "The next board (Ctrl+N): in a closed-room match the next comparison "
                                     "board, otherwise a new deal."),
        )
        for i, (key, text, tip) in enumerate(specs):
            if i:
                arrow = QLabel("›")
                arrow.setStyleSheet("color: #4d5d6c; font-size: 18px;")
                h.addWidget(arrow)
            b = _pill(text, tip)
            self.steps[key] = b
            h.addWidget(b)
        self.steps["bid"].clicked.connect(lambda: self.show_view("table"))
        self.steps["play"].clicked.connect(lambda: self.show_view("table"))
        self.steps["compare"].clicked.connect(lambda: self.show_view("compare"))
        self.steps["dd"].clicked.connect(lambda: self.show_view("compare", dd=True))
        self.steps["next"].clicked.connect(self.next_board)
        h.addStretch(1)

        seg_css = ("QPushButton { background: #16202b; color: #8fa1b3; border: 1px solid #2f4152; "
                   "padding: 4px 12px; font-size: 12px; font-weight: 600; }"
                   "QPushButton:checked { background: #34506e; color: #fff; border-color: #6a8fb5; }"
                   "QPushButton:disabled { color: #4d5d6c; }")
        self.view_btns = {}
        group = QButtonGroup(bar)
        group.setExclusive(True)
        for name, text, key in (("table", "Table", "Ctrl+1"), ("analysis", "Analysis", "Ctrl+2"),
                                ("compare", "Compare", "Ctrl+3")):
            b = QPushButton(text)
            b.setCheckable(True)
            b.setStyleSheet(seg_css)
            b.setFocusPolicy(Qt.FocusPolicy.NoFocus)
            b.setToolTip({"table": "The table (Ctrl+1).",
                          "analysis": "The analysis view: a 3 x 3 board of panes (Ctrl+2; numpad 0 / F10 "
                                      "flips table and analysis; numpad 1-9 / F1-F9 magnify a pane).",
                          "compare": "Both rooms side by side (Ctrl+3)."}[name])
            b.clicked.connect(lambda _c=False, n=name: self.show_view(n))
            group.addButton(b)
            self.view_btns[name] = b
            h.addWidget(b)
        self.view_btns["table"].setChecked(True)
        h.addSpacing(8)

        self.score_btn = _pill("", "The match score so far (Ctrl+G opens the teams score: every board, "
                                   "Compare, Session report, Lessons).")
        self.score_btn.clicked.connect(win._on_view_teams_score)
        h.addWidget(self.score_btn)

        self.palette_btn = _pill("⌘ Commands  Ctrl+K", "Every command, by typing part of its name.")
        self.palette_btn.clicked.connect(self.open_palette)
        h.addWidget(self.palette_btn)
        self.help_btn = _pill("?", "Keys")
        self.help_btn.clicked.connect(self.show_keys)
        h.addWidget(self.help_btn)
        self.menu_btn = QToolButton()
        self.menu_btn.setText("☰")
        self.menu_btn.setToolTip("All menus (File, Configuration, Deal, Own Deals, View, Extras, Network, "
                                 "Help)")
        self.menu_btn.setPopupMode(QToolButton.ToolButtonPopupMode.InstantPopup)
        self.menu_btn.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.menu_btn.setStyleSheet("QToolButton { color: #e8eef6; background: #1b2734; border: 1px solid "
                                    "#2f4152; border-radius: 6px; padding: 3px 10px; font-size: 16px; }"
                                    "QToolButton::menu-indicator { image: none; }")
        h.addWidget(self.menu_btn)

        win.centralWidget().layout().insertWidget(0, bar)
        self.bar = bar
        win.flow_bar = bar

    def _tidy_toolbar(self):
        win = self.win
        for name in ("closed_room_btn", "teaching_btn", "help_btn"):
            b = getattr(win, name, None)
            if b is not None and b in win.ingame_buttons:
                win.ingame_buttons.remove(b)
                b.hide()
        for b in list(win.opening_buttons):
            win.opening_buttons.remove(b)
            b.hide()
        hint = QLabel("Start from the bar above: ▶ Closed-room match (Ctrl+M) or Next board / new deal "
                      "(Ctrl+N).   Every command: Ctrl+K.   Keys: ?")
        hint.setStyleSheet("color: #c9d4df; font-size: 13px; background: transparent; border: none;")
        win.toolbar_container.layout().insertWidget(0, hint)
        win.opening_buttons.append(hint)
        mode_visible = any(b.isVisible() for b in win.ingame_buttons)
        hint.setVisible(not mode_visible)

    def _menus(self):
        win = self.win
        bar = win.menuBar()
        for m in bar.actions():
            if m.menu() is not None:
                for a in self._leaves(m.menu()):
                    win.addAction(a)
        for a in self._leaves_bar():
            new = MOVED_KEYS.get(a.text())
            if new is not None:
                a.setShortcut(QKeySequence(new) if new else QKeySequence())
        menu = QMenu(self.menu_btn)
        for m in bar.actions():
            if m.menu() is not None:
                menu.addMenu(m.menu())
        menu.addSeparator()
        menu.addAction("Command palette…\tCtrl+K", self.open_palette)
        menu.addAction("Keys…\t?", self.show_keys)
        self.classic_act = QAction("Show classic menu bar", menu)
        self.classic_act.setCheckable(True)
        self.classic_act.setChecked(self._classic_saved())
        self.classic_act.toggled.connect(self.set_classic_menu)
        menu.addAction(self.classic_act)
        self.menu_btn.setMenu(menu)
        self.set_classic_menu(self.classic_act.isChecked())

    @staticmethod
    def _leaves(menu):
        out = []
        for a in menu.actions():
            if a.isSeparator():
                continue
            if a.menu() is not None:
                out.extend(FlowController._leaves(a.menu()))
            else:
                out.append(a)
        return out

    def _leaves_bar(self):
        out = []
        for m in self.win.menuBar().actions():
            if m.menu() is not None:
                out.extend(self._leaves(m.menu()))
        return out

    @staticmethod
    def _classic_saved():
        try:
            return QSettings(*SETTINGS).value("classic_menu_bar", False, type=bool)
        except Exception:
            return False

    def set_classic_menu(self, on):
        self.win.menuBar().setVisible(bool(on))
        try:
            QSettings(*SETTINGS).setValue("classic_menu_bar", bool(on))
        except Exception:
            pass

    def _keys(self):
        win = self.win
        binds = (
            (KEYS["match"], self.start_match), (KEYS["next"], self.next_board),
            (KEYS["compare"], lambda: self.show_view("compare")),
            (KEYS["dd"], lambda: self.show_view("compare", dd=True)),
            (KEYS["table"], lambda: self.show_view("table")),
            (KEYS["analysis"], lambda: self.show_view("analysis")),
            (KEYS["compare_view"], lambda: self.show_view("compare")),
            (KEYS["score"], win._on_view_teams_score),
            (KEYS["help"], self.show_keys),
        )
        self._shortcuts = []
        for k, fn in binds:
            sc = QShortcut(QKeySequence(k), win)
            sc.setContext(Qt.ShortcutContext.WindowShortcut)
            sc.activated.connect(fn)
            self._shortcuts.append(sc)
        from . import command_palette
        command_palette.install(win)

    def _phase(self):
        c = getattr(self.win, "controller", None)
        if c is None or getattr(c, "board", None) is None:
            return "idle"
        return getattr(c, "current_phase", "idle") or "idle"

    def _match_on(self):
        return self.win.teams_match is not None and self.win.match_controller is not None

    def refresh(self):
        try:
            self._refresh()
        except RuntimeError:
            self._timer.stop()
        except Exception as ex:
            print(f"[flow] refresh: {ex}", flush=True)

    def _refresh(self):
        win = self.win
        phase = self._phase()
        match = self._match_on()
        runs = compare_runs(win)
        cur = getattr(getattr(win.controller, "board", None), "board_number", None)
        self.start_btn.setVisible(not match)
        self.score_btn.setVisible(match)
        if match:
            tm = win.teams_match
            done = len([1 for bn in tm.board_runs if compare_runs(win, bn) is not None])
            ns, ew = tm.get_total_imps()
            net = ns - ew
            self.score_btn.setText(f"Match: {done} board{'s' if done != 1 else ''} · "
                                   f"{net:+d} IMP" if done else "Match: board 1")
        s = self.steps
        _set_state(s["bid"], "now" if phase == "bidding" else "done" if phase in ("play", "finished") else "")
        _set_state(s["play"], "now" if phase == "play" else "done" if phase == "finished" else "")
        s["bid"].setEnabled(phase != "idle")
        s["play"].setEnabled(phase in ("play", "finished"))
        board_done = runs is not None and (runs[2] == cur or phase in ("finished", "idle"))
        for key in ("compare", "dd"):
            s[key].setEnabled(runs is not None)
        label = f"Compare {runs[2]}" if runs is not None and runs[2] != cur else "Compare"
        s["compare"].setText(label)
        _set_state(s["compare"], "now" if self.view == "compare" else ("go" if board_done and phase == "finished"
                                                                       and self.view != "compare" else ""))
        _set_state(s["dd"], "")
        can_next = phase in ("finished", "idle", "waiting_next")
        s["next"].setEnabled(can_next)
        s["next"].setText("Next board ▶" if match else "New deal ▶")
        _set_state(s["next"], "go" if can_next and phase != "idle" else "")
        self.view_btns["compare"].setEnabled(runs is not None or self.view == "compare")
        want = self.view
        if want != "compare":
            want = "analysis" if getattr(win, "teaching_btn", None) is not None and win.teaching_btn.isChecked() \
                else "table"
            self.view = want
        if not self.view_btns[want].isChecked():
            self.view_btns[want].setChecked(True)

    def start_match(self):
        win = self.win
        if self._match_on():
            win.status_label.setText("A closed-room match is already running: Next board (Ctrl+N).")
            return
        self.show_view("table")
        win._set_toolbar_mode("ingame")
        if self._phase() in ("finished", "waiting_next"):
            win._on_new_deal()
        win._on_closed_room_start()
        self.refresh()

    def single_deal(self):
        self.show_view("table")
        self.win._on_first_deal()
        self.refresh()

    def next_board(self):
        win = self.win
        phase = self._phase()
        if phase in ("bidding", "play"):
            win.status_label.setText("Finish this board first (or Ctrl+K for every command).")
            return
        self.show_view("table")
        if win.controller.board is None:
            win._on_first_deal()
        else:
            win._set_toolbar_mode("ingame")
            win._on_next_deal()
        self.refresh()

    def show_view(self, name, dd=False, board_number=None):
        win = self.win
        if name == "compare":
            if not self._show_compare(dd=dd, board_number=board_number):
                return
            self.stack.setCurrentIndex(1)
        else:
            self.stack.setCurrentIndex(0)
            tb = getattr(win, "teaching_btn", None)
            if tb is not None and tb.isChecked() != (name == "analysis"):
                tb.setChecked(name == "analysis")
        self.view = name
        self.refresh()

    def flip(self):
        self.show_view("table" if self.view != "table" else "analysis")

    def _show_compare(self, dd=False, board_number=None):
        win = self.win
        runs = compare_runs(win, board_number)
        if runs is None:
            win.status_label.setText("No board has been played in both rooms yet.")
            if self.compare is None:
                self.stack.setCurrentIndex(1)
                self.view = "compare"
                self.refresh()
            return False
        o, c, bn = runs
        if self.compare is None or self.compare_board != bn:
            self._close_compare()
            self.compare = make_embedded_compare(win, o, c, self._back_to_table)
            self.compare_board = bn
            self.compare_empty.hide()
            self.compare_page.layout().addWidget(self.compare)
            self.compare.show()
        if dd:
            self.compare.go_first_dd()
        self.compare.setFocus()
        return True

    def _close_compare(self):
        if self.compare is not None:
            try:
                self.compare.hide()
                self.compare.setParent(None)
                self.compare.deleteLater()
            except RuntimeError:
                pass
        self.compare = None
        self.compare_board = None
        self.compare_empty.show()

    def _back_to_table(self):
        self.show_view("table")

    def open_palette(self):
        from . import command_palette
        command_palette.open_palette(self.win)

    def show_keys(self):
        box = QMessageBox(self.win)
        box.setWindowTitle("bridgeIQ keys")
        box.setTextFormat(Qt.TextFormat.PlainText)
        box.setText(KEYS_HELP)
        box.setStyleSheet("QLabel { font-family: monospace; font-size: 13px; }")
        box.setModal(False)
        box.show()
        self._keys_box = box

    def palette_commands(self):
        return [
            ("Closed-room match: start", self.start_match, KEYS["match"], "Flow"),
            ("Next board / new deal", self.next_board, KEYS["next"], "Flow"),
            ("Compare rooms side by side", lambda: self.show_view("compare"), KEYS["compare"], "Flow"),
            ("DD review: first card that lost a trick double dummy", lambda: self.show_view("compare", dd=True),
             KEYS["dd"], "Flow"),
            ("Match score (teams score)", self.win._on_view_teams_score, KEYS["score"], "Flow"),
            ("View: table", lambda: self.show_view("table"), KEYS["table"], "View"),
            ("View: analysis (3 x 3 board)", lambda: self.show_view("analysis"), KEYS["analysis"], "View"),
            ("View: compare", lambda: self.show_view("compare"), KEYS["compare_view"], "View"),
            ("Single deal (no closed room)", self.single_deal, "", "Flow"),
            ("Keys", self.show_keys, KEYS["help"], "Help"),
            ("Show classic menu bar (toggle)", lambda: self.classic_act.toggle(), "", "View"),
        ]


def make_embedded_compare(win, open_run, closed_run, on_close):
    from .dialogs.compare_replay import CompareReplayDialog

    class EmbeddedCompare(CompareReplayDialog):
        def accept(self):
            on_close()

        def reject(self):
            on_close()

        def _fit_to_screen(self, parent=None, avail=None):
            sz = win.view_stack.size() if getattr(win, "view_stack", None) is not None else win.size()
            super()._fit_to_screen(parent, avail=(sz.width() + 8, sz.height() + self.TITLE_BAR))

    dlg = EmbeddedCompare(open_run, closed_run, parent=win)
    dlg.setWindowFlags(Qt.WindowType.Widget)
    dlg.close_btn.setText("Back to the table (Esc)")
    return dlg


def install(win):
    ctl = FlowController(win)
    win.flow = ctl
    return ctl
