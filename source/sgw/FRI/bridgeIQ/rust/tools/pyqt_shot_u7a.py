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
OUT = os.environ.get("BIQ_SHOT_DIR", "/home/user/sgw/out/u7a_shots")
STEP = int(os.environ.get("BIQ_SHOT_STEP", "9"))

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication([])
_APP.setStyle("Fusion")
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_u7a_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_u7a_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)


def pump(sec=0.5):
    end = time.time() + sec
    while time.time() < end:
        _APP.processEvents()
        time.sleep(0.01)


def main():
    from backend.models import BenBoardRun, diff_to_imps
    from ui.dialogs.compare_replay import CompareReplayDialog
    from ui.dialogs.end_of_hand import EndOfHandDialog
    o = BenBoardRun.from_dict(json.load(open(os.path.join(OUT, "u7a_open.json"))))
    c = BenBoardRun.from_dict(json.load(open(os.path.join(OUT, "u7a_closed.json"))))
    print("loaded: open", o.contract.to_str() if o.contract else "Pass", o.ns_score, "| closed", c.contract.to_str() if c.contract else "Pass", c.ns_score, flush=True)
    d = CompareReplayDialog(o, c)
    d.resize(1400, 860)
    d.show()
    pump(1.5)
    d._step = STEP
    d._refresh()
    pump(1.0)
    p = os.path.join(OUT, "pyqt_compare_mid.png")
    print("saved", p, d.grab().save(p), flush=True)
    d.close()
    swing = diff_to_imps(o.ns_score - c.ns_score)
    ct = o.contract
    made = o.declarer_tricks - ct.target_tricks() if ct else 0
    res = "Made" if made == 0 else (f"+{made}" if made > 0 else str(made))
    e = EndOfHandDialog(ct.to_str() if ct else "Pass", ct.declarer.to_char() if ct else "-", res,
                        abs(o.ns_score), imp_swing=swing, is_teams_match=True)
    e.show()
    pump(1.0)
    p = os.path.join(OUT, "pyqt_score.png")
    print("saved", p, e.grab().save(p), flush=True)
    e.close()


try:
    main()
finally:
    sys.stdout.flush()
    os._exit(0)
