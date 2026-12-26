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
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["IQ_LLM_BASE_URL"] = "http://127.0.0.1:9/v1"
os.environ["IQ_LLM_KEEP_WARM"] = "0"
os.environ.setdefault("BIQ_TOOLS_DIR", os.path.expanduser("~/sgw/FRI/biq_harness/tools"))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u10_shots")
os.makedirs(OUT, exist_ok=True)

import diff_analysis as da

app = da._setup_qt()
app.setStyle("Fusion")
app.setStyleSheet("QWidget { font-size: 13px; }")


def shot(w, name):
    w.show()
    for _ in range(5):
        app.processEvents()
    w.grab().save(os.path.join(OUT, name))
    print("saved", name)
    w.close()


from ui.dialogs.bidding_system import BiddingSystemDialog

d = BiddingSystemDialog(None, "Precision90M", ns_system="Precision90M", ew_system="SAYC")
d.resize(760, 600)
shot(d, "pyqt_systems.png")
d = BiddingSystemDialog(None, "Precision90M", ns_system="Precision90M", ew_system="SAYC")
d.resize(760, 600)
for t in d.findChildren(__import__("PyQt6.QtWidgets", fromlist=["QTabWidget"]).QTabWidget):
    t.setCurrentIndex(2)
shot(d, "pyqt_systems_pairs.png")

if len(sys.argv) > 2 and sys.argv[2] == "infer":
    import diff_u10_infer as DI
    DI.shot_boxes(app, OUT)
    from backend import lesson_decks
    from PyQt6.QtWidgets import QInputDialog
    decks = lesson_decks.decks_for("SAYC")
    labels = [d[1][0].upper() + d[1][1:] for d in decks]
    dlg = QInputDialog()
    dlg.setWindowTitle("Lesson deck")
    dlg.setLabelText("Situation (SAYC):")
    dlg.setComboBoxItems(labels)
    dlg.setComboBoxEditable(False)
    dlg.resize(560, 140)
    shot(dlg, "pyqt_deck_pick.png")
sys.stdout.flush()
os._exit(0)
