#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import sys
import tempfile
import time

tmp = tempfile.mkdtemp(prefix="pshot_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["POKERIQ_SCREEN"] = "2560x1440"
SRC = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, SRC)
out = os.path.abspath(sys.argv[1])
os.chdir(tmp)
seed = int(sys.argv[2])
actions = [a for a in (sys.argv[3] if len(sys.argv) > 3 else "").replace(" ", ",").split(",") if a]
w_, h_ = (int(sys.argv[4]), int(sys.argv[5])) if len(sys.argv) > 5 else (1800, 1000)
aids = [a for a in (sys.argv[6] if len(sys.argv) > 6 else "").split(",") if a]

from PyQt6.QtWidgets import QApplication, QDialog, QMessageBox
from PyQt6.QtGui import QColor, QPalette

app = QApplication(sys.argv[:1])
app.setApplicationName("PokerIQ")
app.setStyleSheet("QToolTip { font-size: 18pt; font-weight: normal; color: #ddd; background-color: #1a1a1a;"
                  " border: 1px solid #555; padding: 8px; }")
app.setStyle("Fusion")
p = app.palette()
for role, c in (("Window", (53, 53, 53)), ("WindowText", (255, 255, 255)), ("Base", (25, 25, 25)),
                ("AlternateBase", (53, 53, 53)), ("ToolTipBase", (255, 255, 255)),
                ("ToolTipText", (255, 255, 255)), ("Text", (255, 255, 255)), ("Button", (53, 53, 53)),
                ("ButtonText", (255, 255, 255)), ("BrightText", (255, 0, 0)), ("Link", (42, 130, 218)),
                ("Highlight", (42, 130, 218)), ("HighlightedText", (0, 0, 0))):
    p.setColor(getattr(QPalette.ColorRole, role), QColor(*c))
app.setPalette(p)

QDialog.exec = lambda self: 0
QMessageBox.exec = lambda self: QMessageBox.StandardButton.Ok
QMessageBox.information = staticmethod(lambda *a, **k: QMessageBox.StandardButton.Ok)
QMessageBox.question = staticmethod(lambda *a, **k: QMessageBox.StandardButton.Yes)

import pokerIQ as P

random.seed(seed)
lineup = P._make_random_bot_lineup()
state = random.getstate()
P._make_random_bot_lineup = lambda: lineup
win = P.PokerWindow()
win._confirm_big_bet = lambda *a, **k: True
win.resize(w_, h_)
win.show()
app.processEvents()
random.setstate(state)
win.deal_hand()


def pump(sec):
    t = time.monotonic()
    while time.monotonic() - t < sec:
        app.processEvents()
        time.sleep(0.01)


deadline = time.monotonic() + 120
while time.monotonic() < deadline:
    pump(0.1)
    if getattr(win, "waiting_for_human", False):
        if not actions:
            break
        a = actions.pop(0)
        hero = win.players[0]
        to_call = max(0, int(win.current_bet - hero.bet_in_round))
        if a[0] == "r":
            win.human_action("r", to_call + int(a[1:]))
        else:
            win.human_action(a[0], 0)
    elif not getattr(win, "_hand_in_progress", False):
        break
pump(1.0)
if "god" in aids:
    win.god_mode_cb.setChecked(True)
if "stats" in aids:
    win.stats_cb.setChecked(True)
if "tom" in aids:
    win.tom_cb.setChecked(True)
if "board2" in aids:
    win.tom_panel.show_board(1)
pump(1.0)
for what in ("jam", "variance", "lobby"):
    if what in aids:
        if what == "jam":
            dlg = P.JamOrFoldTrainer(win)
        elif what == "variance":
            dlg = P.VarianceDashboard(win._learning_hub.stats, win)
        else:
            from together import RULES
            from sgwplay.lobby import Lobby
            dlg = Lobby(RULES, win, pads=win.pads(), name="Hero")
            dlg.mode_buttons["host"].setChecked(True)
        dlg.show()
        pump(0.8)
        dlg.grab().save(out)
        print("dialog saved", out)
        sys.stdout.flush()
        os._exit(0)
for what, fn in (("summary", "show_hand_summary"), ("prefs", "show_preferences")):
    if what in aids:
        QDialog.exec = lambda self: (self.show(), app.processEvents(), pump(0.5), self.grab().save(out), 0)[-1]
        getattr(win, fn)()
        print("dialog saved", out)
        sys.stdout.flush()
        os._exit(0)
win.grab().save(out)
print("saved", out, win.size().width(), win.size().height(), [p.name for p in win.players],
      [str(c) for c in win.players[0].hand], [p.stack for p in win.players])
sys.stdout.flush()
os._exit(0)
