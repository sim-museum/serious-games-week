#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_analysis as da

app = da._setup_qt()
from backend.models import BenBoardRun, BenTable, BenTeamsMatch, Seat
from ui.dialogs.session_lessons import SessionLessonsDialog

s = json.load(open(sys.argv[1]))[int(sys.argv[2])]
m = BenTeamsMatch(match_id="shot")
for b in s["boards"]:
    runs = {BenTable.OPEN: BenBoardRun.from_dict(b["open"])}
    if b["closed"] is not None:
        runs[BenTable.CLOSED] = BenBoardRun.from_dict(b["closed"])
    m.board_runs[b["board"]] = runs
dlg = SessionLessonsDialog(m, human={Seat(h) for h in s["human"]})
dlg.show()
import time
t0 = time.time()
while dlg.result is None and time.time() - t0 < 120:
    app.processEvents()
    time.sleep(0.05)
for _ in range(10):
    app.processEvents()
dlg.grab().save(sys.argv[3])
print("saved", sys.argv[3])
os._exit(0)
