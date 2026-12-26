#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="pload_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["POKERIQ_SCREEN"] = "2560x1440"
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.chdir(tmp)

from PyQt6.QtWidgets import QApplication, QDialog, QMessageBox

app = QApplication(sys.argv[:1])
QDialog.exec = lambda self: 0
QMessageBox.exec = lambda self: QMessageBox.StandardButton.Yes
import pokerIQ as P

import random
random.seed(1)
win = P.PokerWindow()
win.show()
app.processEvents()
for path in sys.argv[1:]:
    payload = json.load(open(path))
    win._apply_save_state(payload)
    s = {
        "players": [[p.name, p.style, p.stack, [str(c) for c in p.hand], p.active, p.bet_in_round, p.actions_this_round,
                     p.total_invested] for p in win.players],
        "board": [str(c) for c in win.board], "pot": win.pot, "dealer_idx": win.dealer_idx, "current_bet": win.current_bet,
        "street_idx": win.street_idx, "current_player_idx": win.current_player_idx, "last_raiser": win.last_raiser,
        "last_raise_size": win.last_raise_size, "raises_this_round": win.raises_this_round,
        "hand_number": win.hand_number, "blind_level": win.blind_level, "at_showdown": win.at_showdown,
        "action_log": list(win.action_log), "action_history": list(win.action_history),
        "starting_stacks": dict(win.starting_stacks),
    }
    print(json.dumps(s))
sys.stdout.flush()
os._exit(0)
