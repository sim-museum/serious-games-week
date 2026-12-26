#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import shutil
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
OUT = os.environ.get("BIQ_SHOT_DIR", "/home/user/sgw/out/u8a_shots")
os.makedirs(OUT, exist_ok=True)

from PyQt6.QtCore import QSettings
from PyQt6.QtWidgets import QApplication

_APP = QApplication.instance() or QApplication([])
_APP.setStyle("Fusion")
import backend.config as _cfg
_CFG = os.path.join(tempfile.mkdtemp(prefix="biq_shot_cfg_"), "CONFIG")
shutil.copytree(_cfg.ConfigManager.CONFIG_DIR, _CFG)
_cfg.ConfigManager.CONFIG_DIR = _cfg.Path(_CFG)
QSettings.setDefaultFormat(QSettings.Format.IniFormat)
_QS = tempfile.mkdtemp(prefix="biq_shot_qs_")
for _fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
    QSettings.setPath(_fmt, QSettings.Scope.UserScope, _QS)
_LOGS = tempfile.mkdtemp(prefix="biq_shot_logs_")
with open(os.path.join(_LOGS, "log-001.bdl"), "w") as f:
    f.write("DOCTYPE: BDL 17.1\n")
with open(os.path.join(_LOGS, "log-002.bdl"), "w") as f:
    f.write("DOCTYPE: BDL 17.1\n")


def grab(dlg, name):
    dlg.show()
    for _ in range(5):
        _APP.processEvents()
    p = os.path.join(OUT, name)
    dlg.grab().save(p)
    print("saved", p)
    dlg.close()


from ui.dialogs.repeat_deal import RepeatDealDialog
grab(RepeatDealDialog(None, have_first_row=True, have_second_row=True), "pyqt_repeat_deal.png")
from ui.dialogs.log_viewer_dialog import PreviousLogsDialog
grab(PreviousLogsDialog(None, _LOGS), "pyqt_log_previous.png")
from backend.config import ConfigManager
from ui.dialogs.preferences import PreferencesDialog
try:
    cm = ConfigManager()
    dlg = PreferencesDialog(None, cm) if "config_manager" in PreferencesDialog.__init__.__code__.co_varnames else PreferencesDialog(None)
    dlg.resize(760, 760)
    grab(dlg, "pyqt_preferences.png")
except Exception as ex:
    print("preferences dialog not drawn:", repr(ex))
