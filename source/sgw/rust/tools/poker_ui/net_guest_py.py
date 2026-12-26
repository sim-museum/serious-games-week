#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import time

os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
SRC = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, SRC)

port, name, seat, hands, out = int(sys.argv[1]), sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
password = sys.argv[6] if len(sys.argv) > 6 else ""
version = sys.argv[7] if len(sys.argv) > 7 else ""
timeout = float(sys.argv[8]) if len(sys.argv) > 8 else 90.0

from PyQt6.QtCore import QCoreApplication
from network.client import PokerClient
from network.protocol import NetworkMessage, MessageType

app = QCoreApplication(sys.argv[:1])
rec = {"connected": False, "reject": None, "seat": None, "rx": [], "tx": [], "hands": 0}
cl = PokerClient(player_name=name, app_version=version, password=password)

orig_handle = cl._handle_message
orig_send = cl._send


def handle(msg):
    rec["rx"].append(msg.to_json().rstrip("\n"))
    if msg.type == MessageType.CONNECT_REJECT:
        rec["reject"] = [msg.payload.get("reason"), msg.payload.get("code")]
    if msg.type == MessageType.HAND_END:
        rec["hands"] += 1
    return orig_handle(msg)


def send(msg):
    rec["tx"].append(msg.to_json().rstrip("\n"))
    return orig_send(msg)


cl._handle_message = handle
cl._send = send
cl.connected.connect(lambda sn: rec.__setitem__("connected", True))
cl.seat_confirmed.connect(lambda s: rec.__setitem__("seat", s))
cl.connection_failed.connect(lambda why: rec.__setitem__("failed", why))


def on_req(valid, to_call, min_raise, max_raise, pot):
    if to_call > 20 and "fold" in valid:
        cl.send_action("fold", 0)
    else:
        cl.send_action("call" if "call" in valid else "check", 0)


cl.action_requested.connect(on_req)


def seat_when_connected(_sn):
    if seat >= 0:
        cl.request_seat(seat)


cl.connected.connect(seat_when_connected)
cl.connect_to_server("127.0.0.1", port)
t0 = time.time()
while time.time() - t0 < timeout and rec["hands"] < hands:
    app.processEvents()
    if seat < 0 and (rec["connected"] or rec["reject"] or rec.get("failed")) and time.time() - t0 > 0.5:
        break
    time.sleep(0.001)
for _ in range(100):
    app.processEvents()
    time.sleep(0.002)
json.dump(rec, open(out, "w"))
os._exit(0)
