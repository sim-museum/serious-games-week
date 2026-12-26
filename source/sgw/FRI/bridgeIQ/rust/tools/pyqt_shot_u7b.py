#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import shutil
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
OUT = os.environ.get("BIQ_SHOT_DIR", "/home/user/sgw/out/u7b_shots")

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication([])
_APP.setStyle("Fusion")
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_u7b_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_u7b_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)


def pump(sec=0.5):
    end = time.time() + sec
    while time.time() < end:
        _APP.processEvents()
        time.sleep(0.01)


def main():
    from backend.models import BenBoardRun, BoardState, diff_to_imps
    from backend.scoring import BoardResult, ScoringTable
    from ui.dialogs.scoring_table import ScoringTableDialog
    boards = json.load(open(os.path.join(OUT, "u7b_boards.json")))
    t = ScoringTable()
    for b in boards:
        o = BenBoardRun.from_dict(b["open"])
        c = BenBoardRun.from_dict(b["closed"])
        dealer, vul = BoardState._board_dealer_vuln(o.board_number)
        swing = diff_to_imps(o.ns_score - c.ns_score)
        t.results.append(BoardResult(board_number=o.board_number, pavlicek_id=o.pavlicek_id, dealer=dealer, vulnerability=vul,
                                     contract=o.contract, declarer=o.contract.declarer if o.contract else None,
                                     tricks_made=o.declarer_tricks, ns_score=o.ns_score, ew_score=o.ew_score, imps=swing, board_run=o))
        t.results.append(BoardResult(board_number=o.board_number, pavlicek_id=o.pavlicek_id, dealer=dealer, vulnerability=vul,
                                     contract=c.contract, declarer=c.contract.declarer if c.contract else None,
                                     tricks_made=c.declarer_tricks or 0, ns_score=c.ns_score, ew_score=c.ew_score, imps=-swing,
                                     notes="Closed room", board_run=c))
    d = ScoringTableDialog(t)
    d.resize(1100, 520)
    d.show()
    pump(1.5)
    p = os.path.join(OUT, "pyqt_scores.png")
    print("saved", p, d.grab().save(p), flush=True)
    d.close()


try:
    main()
finally:
    sys.stdout.flush()
    os._exit(0)
