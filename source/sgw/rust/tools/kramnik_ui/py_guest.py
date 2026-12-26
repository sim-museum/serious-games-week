#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="kguest_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
root = os.environ.get("KRAMNIK_ROOT")
if not root:
    sys.exit("set KRAMNIK_ROOT to the folder with the kramnikchess package")
sys.path.insert(0, root)

from PyQt6.QtCore import QCoreApplication, QTimer
from kramnikchess.game import Game
from kramnikchess.net import Link

port = int(sys.argv[1])
password = sys.argv[2] if len(sys.argv) > 2 else ""
app = QCoreApplication(sys.argv[:1])
link = Link("PyGuest", None, password)
state = {"game": None, "replies": ["e5", "Nc6"], "code": 1}


def finish(code, text):
    print(text, flush=True)
    state["code"] = code
    link.close()
    QTimer.singleShot(100, app.quit)


def started(colour):
    state["game"] = Game("net", colour)
    print("guest started as", colour, flush=True)


def moved(ply, san):
    g = state["game"]
    m = g.move_from_san(san) if g is not None and ply == len(g.history) else None
    if m is None:
        return finish(1, "guest: bad move %s at ply %d" % (san, ply))
    g.do_move(m)
    print("guest saw", ply, san, flush=True)
    if g.turn == g.human and state["replies"]:
        mv = g.move_from_san(state["replies"].pop(0))
        mine = g.do_move(mv)
        link.send(t="move", ply=len(g.history) - 1, san=mine)
    if len(g.history) >= 4:
        finish(0, "guest done " + " ".join(h["san"] for h in g.history))


link.started.connect(started)
link.moved.connect(moved)
link.closed.connect(lambda why: print("guest closed:", why, flush=True))
QTimer.singleShot(35000, lambda: finish(1, "guest: timeout"))
link.join("127.0.0.1", port)
app.exec()
sys.exit(state["code"])
