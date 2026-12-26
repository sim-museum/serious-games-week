#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import shutil
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ.pop("BIQ_BID_SIM_BUDGET", None)
OUT = os.environ.get("BIQ_SHOT_DIR", "/home/user/sgw/out/u6c_shots/pyqt")
BOARD = int(os.environ.get("BIQ_SHOT_BOARD", "3"))
WIN_W = int(os.environ.get("BIQ_SHOT_W", "1800"))
WIN_H = int(os.environ.get("BIQ_SHOT_H", "1000"))
SCALE = float(os.environ.get("BIQ_SHOT_SCALE", "0") or 0) or min(WIN_W / 1920, (WIN_H + 40) / 1080)
os.makedirs(OUT, exist_ok=True)

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication([])
_APP.setStyle("Fusion")
import ui.game_logger as _gl
_orig_init = _gl.GameLogger.__init__
_LOGS = tempfile.mkdtemp(prefix="biq_shot_logs_")


def _logger_init(self, log_dir=None, *a, **k):
    _orig_init(self, _LOGS, *a, **k)


_gl.GameLogger.__init__ = _logger_init
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_shot_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_shot_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)

from backend.models import Bid, Suit, Seat
from backend.ai_analysis import legal_cards

T0 = time.time()
CAP = 7 * 60
SUITS = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]


def pump(sec=0.2):
    end = time.time() + sec
    while time.time() < end:
        _APP.processEvents()
        time.sleep(0.01)


def shot(w, name):
    pump(0.8)
    p = os.path.join(OUT, name)
    print("saved", p, w.grab().save(p), flush=True)


def rank(b):
    return (b.level - 1) * 5 + SUITS.index(b.suit)


def cheapest(auction):
    last = max((rank(b) for b in auction if b.level and not b.is_pass and not b.is_double
                and not b.is_redouble), default=-1)
    r = last + 1
    return Bid(level=r // 5 + 1, suit=SUITS[r % 5])


def main():
    from ui.main_window import MainWindow
    from PyQt6.QtCore import QRect

    class _Screen:
        def availableGeometry(self):
            return QRect(0, 0, int(SCALE * 1920), int(SCALE * 1080 - 40))
    _real_screen = QApplication.primaryScreen
    QApplication.primaryScreen = staticmethod(lambda: _Screen())
    try:
        w = MainWindow()
    finally:
        QApplication.primaryScreen = _real_screen
    w.resize(WIN_W, WIN_H)
    w.show()
    pump(1.5)
    c = w.controller
    from PyQt6.QtCore import QTimer

    def _dismiss():
        m = QApplication.activeModalWidget()
        if m is not None:
            print("modal:", type(m).__name__, m.windowTitle(), flush=True)
            m.close()
    _tm = QTimer()
    _tm.timeout.connect(_dismiss)
    _tm.start(500)
    board = c.new_deal(BOARD)
    w._present_fresh_board(board)
    pump(1.0)
    print("board", c.board.board_number, "dealer", c.board.dealer, flush=True)
    done_a = done_b = False
    south_calls = 0
    last_log = time.time()
    while time.time() - T0 < CAP:
        pump(0.3)
        ph = c.current_phase
        if ph == 'bidding' and c.current_seat == Seat.SOUTH and c.is_human_turn():
            auc = c.board.auction
            if south_calls == 0 and not done_a:
                sp = w.screen_pad()
                w.pad_handler("down", False)
                w.pad_handler("right", False)
                sp.key.show()
                sp.refresh()
                shot(w, "pyqt_pad_mid_auction.png")
                done_a = True
            b = cheapest(auc) if south_calls == 0 else Bid.make_pass()
            south_calls += 1
            print("South calls", b, "auction len", len(auc), flush=True)
            w.bidding_box.bid_selected.emit(b)
            pump(0.5)
        elif ph == 'play' and c.is_human_turn():
            tr = getattr(c.board, 'tricks', [])
            if len(tr) >= 2 and not done_b:
                sp = w.screen_pad()
                w.pad_handler("right", False)
                sp.key.show()
                sp.refresh()
                shot(w, "pyqt_pad_mid_play.png")
                done_b = True
            hand = c.board.hands.get(c.current_seat)
            cur = c.board.current_trick.cards if c.board.current_trick else []
            cards = sorted(legal_cards(hand.cards, cur), key=lambda x: (x.suit, x.rank))
            if cards:
                w._on_card_played(c.current_seat, cards[0])
                pump(0.5)
        elif ph == 'waiting_next':
            w._on_next_card()
            pump(0.5)
        elif ph == 'finished':
            print("finished", flush=True)
            break
        if time.time() - last_log > 20:
            last_log = time.time()
            print("t", int(time.time() - T0), ph, c.current_seat, flush=True)
    print("done_a", done_a, "done_b", done_b, flush=True)


try:
    main()
finally:
    sys.stdout.flush()
    os._exit(0)
