#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import shutil
import sys
import tempfile
import time

os.environ["BIQ_RUST"] = "1"
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from pathlib import Path
from PyQt6.QtCore import QThread, QTimer, QCoreApplication
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication(sys.argv)

import backend
from backend import config as CFG
from backend import nopeek
from backend.engine import BridgeEngine
from backend.match_controller import ClosedRoomWorker
from backend.models import BoardState, Card, Hand, Seat, Vulnerability

HOLD = os.environ.get("BIQ_RS_HOLD_GIL") == "1"
DEALS = int(os.environ.get("BIQ_RESP_DEALS", "2"))
LONGEST = {"decide": 0.0, "mc": 0.0}


def _timed(owner, name, key):
    orig = getattr(owner, name)

    def wrapper(*a, **k):
        t = time.perf_counter()
        try:
            return orig(*a, **k)
        finally:
            LONGEST[key] = max(LONGEST[key], time.perf_counter() - t)
    setattr(owner, name, wrapper)


def _board(seed):
    rng = random.Random(seed)
    deck = list(range(52))
    rng.shuffle(deck)
    hands = {Seat(i): Hand(cards=[Card.from_code52(c) for c in sorted(deck[13 * i:13 * i + 13])]) for i in range(4)}
    b = BoardState(board_number=seed, hands=hands)
    b.dealer = Seat(seed % 4)
    b.vulnerability = Vulnerability.NONE
    return b


class Worker(QThread):
    def __init__(self, engine, boards):
        super().__init__()
        self.engine, self.boards = engine, boards
        self.secs = 0.0
        self.err = None

    def run(self):
        t0 = time.perf_counter()
        try:
            for b in self.boards:
                random.seed(b.board_number)
                ClosedRoomWorker(self.engine, b, "SAYC", "SAYC")._play_board()
        except Exception as e:
            self.err = repr(e)
        self.secs = time.perf_counter() - t0


def main():
    assert backend.rust_backend._installed, "BIQ_RUST=1 but the Rust backend is not installed"
    tmp = tempfile.mkdtemp(prefix="biq_resp_")
    app_dir = os.path.dirname(os.path.abspath(__file__))
    shutil.copytree(os.path.join(app_dir, "CONFIG"), os.path.join(tmp, "CONFIG"))
    CFG._config_manager = CFG.ConfigManager(config_dir=Path(tmp) / "CONFIG")
    prefs = CFG.get_config_manager().config.preferences
    prefs.bidding_engine = "native"
    prefs.use_nopeek_play = True
    prefs.native_bidding_system = "SAYC"
    engine = BridgeEngine()
    assert engine.initialize()
    _timed(nopeek, "decide", "decide")
    _timed(BridgeEngine, "get_mc_card_play", "mc")
    gaps = []
    last = [time.perf_counter()]

    def tick():
        now = time.perf_counter()
        gaps.append(now - last[0])
        last[0] = now

    timer = QTimer()
    timer.setInterval(50)
    timer.timeout.connect(tick)
    w = Worker(engine, [_board(200 + k) for k in range(DEALS)])
    w.finished.connect(QCoreApplication.quit)
    timer.start()
    last[0] = time.perf_counter()
    w.start()
    _APP.exec()
    timer.stop()
    shutil.rmtree(tmp, ignore_errors=True)
    worst = max(gaps) * 1000 if gaps else float("inf")
    print(f"GIL {'held (control)' if HOLD else 'released'}: worker {w.secs:.1f} s for {DEALS} deals, "
          f"{len(gaps)} ticks, max gap {worst:.0f} ms, mean gap {1000 * sum(gaps) / max(len(gaps), 1):.0f} ms; "
          f"longest nopeek.decide {LONGEST['decide']:.1f} s, longest get_mc_card_play {LONGEST['mc']:.1f} s; error {w.err}")
    st = backend.rust_backend._rs.dds_stats()
    print(f"dds::solve: single-sample {st[0]:.0f} calls {st[1]:.1f} s; multi-sample {st[3]:.0f} calls ({st[5]:.0f} samples) {st[4]:.1f} s; tables {st[6]:.0f} calls ({st[8]:.0f} deals) {st[7]:.1f} s; threads {backend.rust_backend._rs.dds_threads()}")
    assert w.err is None, w.err
    if HOLD:
        ok = worst > 500
        print("CONTROL " + ("OK (the window freezes while the GIL is held)" if ok else "FAILED (no freeze seen)"))
    else:
        ok = worst < 250
        print("PASS" if ok else "FAIL: gap over 250 ms")
    sys.stdout.flush()
    os._exit(0 if ok else 1)


if __name__ == "__main__":
    main()
