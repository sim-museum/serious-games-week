#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["HOME"] = tempfile.mkdtemp(prefix="biq_u14_home_")
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ["BIQ_REAL_HOME"] if "BIQ_REAL_HOME" in os.environ else "/home/user", "sgw/out/u14_shots")
os.makedirs(OUT, exist_ok=True)

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication, QTabWidget

app = QApplication.instance() or QApplication([])
app.setStyle("Fusion")
import ui.game_logger as _gl
_orig_init = _gl.GameLogger.__init__
_LOGS = tempfile.mkdtemp(prefix="biq_u14_logs_")
_gl.GameLogger.__init__ = lambda self, log_dir=None, *a, **k: _orig_init(self, _LOGS, *a, **k)
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_u14_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_u14_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)

from backend.config import get_config_manager
from ui.dialogs.minibridge_dialog import MiniBridgeDialog
from ui.dialogs.one_player_hand_entry import OnePlayerHandEntryDialog
from ui.dialogs.one_player_card_entry import OnePlayerCardEntryDialog
from ui.dialogs.bid_meaning_editor import BidMeaningEditorDialog, BidMeaningForm
from ui.dialogs.lead_signal_dialog import LeadSignalDialog


def shot(w, name):
    w.show()
    for _ in range(8):
        app.processEvents()
    p = os.path.join(OUT, name)
    print("saved", p, w.grab().save(p), flush=True)


prefs = get_config_manager().config.preferences
prefs.play_mode = "one_player"
prefs.one_player_seat = "S"
d = MiniBridgeDialog(None, prefs=prefs)
shot(d, "pyqt_one_mode.png")
d.close()

d = OnePlayerHandEntryDialog(seat_char="S", initial={"S": "AKQ75", "H": "KJ4", "D": "T92", "C": "83"})
shot(d, "pyqt_one_hand.png")
d.close()
d = OnePlayerHandEntryDialog(seat_char="S", initial={"S": "AKQ75", "H": "KJ4"})
shot(d, "pyqt_one_hand_error.png")
d.close()

d = OnePlayerCardEntryDialog("E", played={("S", "A"), ("H", "K"), ("H", "5")}, lead_suit="H")
shot(d, "pyqt_one_card.png")
d.close()

shipped = json.load(open(os.path.join(ROOT, "bridgeIQ", "CONFIG", "BIDRULE", "SAYC.json")))
form = BidMeaningForm()
for k, v in shipped["1C"].items():
    setattr(form, k, v)
d = BidMeaningEditorDialog(system_key="SAYC", bid="1C", existing=form)
shot(d, "pyqt_rules.png")
d.close()

d = LeadSignalDialog(None, pair="NS")
tabs = d.findChild(QTabWidget)
for i, name in enumerate(("leads", "signals", "discards")):
    tabs.setCurrentIndex(i)
    shot(d, f"pyqt_lead_{name}.png")
d.suit_ak_combo.setCurrentIndex(1)
d.att_upside.setChecked(True)
d._on_ok()
print("PyQt saves:", d.lead_conv.suit_lead, d.signal_conv.signal_string, "(whatever was chosen)")
d2 = LeadSignalDialog(None, pair="NS")
print("PyQt reopened shows AK combo index", d2.suit_ak_combo.currentIndex(), "and upside-down attitude", d2.att_upside.isChecked(), "(the choices are not loaded back)")
d.close()
d2.close()
