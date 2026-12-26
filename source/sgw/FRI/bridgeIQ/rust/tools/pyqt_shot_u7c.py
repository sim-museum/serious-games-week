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
OUT = os.environ.get("BIQ_SHOT_DIR", "/home/user/sgw/out/u7c_shots")

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication([])
_APP.setStyle("Fusion")
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_u7c_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_u7c_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)


def pump(sec=0.5):
    end = time.time() + sec
    while time.time() < end:
        _APP.processEvents()
        time.sleep(0.01)


def grab(w, name):
    p = os.path.join(OUT, name)
    print("saved", p, w.grab().save(p), flush=True)


def main():
    from ui.dialogs.match_control import MatchControlDialog
    d = MatchControlDialog()
    d.show()
    pump(0.8)
    grab(d, "pyqt_match_dialog.png")
    d.src_dealfile.setChecked(True)
    d.rubber_radio.setChecked(True)
    pump(0.5)
    grab(d, "pyqt_match_dialog_file_rubber.png")
    d.close()

    from backend.models import BenBoardRun, BenTable, BenTeamsMatch
    from ui.dialogs.teams_score import TeamsScoreDialog
    boards = json.load(open(os.path.join(OUT, "u7c_boards.json")))
    t = BenTeamsMatch(match_id="u7c", num_boards=len(boards))
    for b in boards:
        o = BenBoardRun.from_dict(b["open"])
        c = BenBoardRun.from_dict(b["closed"])
        t.board_runs[o.board_number] = {BenTable.OPEN: o, BenTable.CLOSED: c}
    dlg = TeamsScoreDialog(t)
    dlg.resize(900, 520)
    dlg.show()
    pump(1.0)
    grab(dlg, "pyqt_match_end.png")
    dlg.close()


try:
    main()
finally:
    sys.stdout.flush()
    os._exit(0)
