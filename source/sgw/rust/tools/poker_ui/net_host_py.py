#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile
import time

tmp = tempfile.mkdtemp(prefix="pnethost_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["POKERIQ_SCREEN"] = "2560x1440"
SRC = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, SRC)
os.chdir(tmp)

port = int(sys.argv[1])
seed = int(sys.argv[2])
hands = int(sys.argv[3])
out_path = sys.argv[4]
seats = int(sys.argv[5]) if len(sys.argv) > 5 else 6
password = sys.argv[6] if len(sys.argv) > 6 else ""
seat_wait = float(sys.argv[7]) if len(sys.argv) > 7 else 30.0

from PyQt6.QtWidgets import QApplication, QDialog, QMessageBox
from PyQt6.QtCore import QTimer

app = QApplication(sys.argv[:1])
app.setApplicationName("PokerIQ")
QDialog.exec = lambda self: 0
YES = QMessageBox.StandardButton.Yes
QMessageBox.exec = lambda self: YES
QMessageBox.information = staticmethod(lambda *a, **k: QMessageBox.StandardButton.Ok)
QMessageBox.question = staticmethod(lambda *a, **k: YES)

vq = []
vnow = [0]
vseq = [0]


def sim_single_shot(ms, *rest):
    vseq[0] += 1
    vq.append((vnow[0] + int(ms), vseq[0], rest[-1]))


QTimer.singleShot = staticmethod(sim_single_shot)

import pokerIQ as P
from network.server import PokerServer

random.seed(seed)
lineup = P._make_random_bot_lineup()
state = random.getstate()
P._make_random_bot_lineup = lambda: lineup
win = P.PokerWindow()
win._confirm_big_bet = lambda *a, **k: True
win.show()
app.processEvents()
del vq[:]

wire = []
orig_send = PokerServer._send_to_client


def logged_send(self, client_id, msg):
    wire.append({"c": client_id, "l": msg.to_json().rstrip("\n")})
    return orig_send(self, client_id, msg)


PokerServer._send_to_client = logged_send

server = PokerServer(server_name="Table", num_seats=seats, host_seat=0, host_name="Host", app_version="", password=password)
assert server.start(port, "127.0.0.1"), "listen failed"
win._begin_hosting(server, "Host", show_addresses=False)
print("listening", port, flush=True)

t0 = time.time()
while not win.network_human_seats and time.time() - t0 < seat_wait:
    app.processEvents()
    time.sleep(0.005)
if not win.network_human_seats:
    print("no guest seated", flush=True)
    json.dump(wire, open(out_path, "w"))
    os._exit(2)
for _ in range(40):
    app.processEvents()
    time.sleep(0.005)
random.setstate(state)
if os.environ.get("SGW_NET_TOM"):
    win.tom_cb.setChecked(True)

n_hands = 0
guard = 0
while n_hands < hands:
    win._sgw_consensus_deal = True
    win.deal_hand()
    win._sgw_consensus_deal = False
    n_hands += 1
    t_wait = time.time()
    while win._hand_in_progress:
        guard += 1
        if guard > 100000:
            raise RuntimeError("driver stuck")
        if vq:
            vq.sort(key=lambda t: (t[0], t[1]))
            due, _, fn = vq.pop(0)
            vnow[0] = max(vnow[0], due)
            fn()
            continue
        if win.waiting_for_human:
            nxt = getattr(win, "next_card_btn", None)
            if nxt is not None and nxt.isVisibleTo(win):
                win._on_next_card_clicked()
            else:
                hero = win.players[0]
                owe = win.current_bet - hero.bet_in_round
                win.human_action("f" if owe > 20 else "c", 0)
            continue
        app.processEvents()
        time.sleep(0.001)
        if time.time() - t_wait > 60:
            raise RuntimeError("guest did not answer")
    app.processEvents()
for _ in range(100):
    app.processEvents()
    time.sleep(0.002)
json.dump({"wire": wire, "stacks": [p.stack for p in win.players], "names": [p.name for p in win.players],
           "hands": n_hands}, open(out_path, "w"))
print("done", n_hands, flush=True)
os._exit(0)
