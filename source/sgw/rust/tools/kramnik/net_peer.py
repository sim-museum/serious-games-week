#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ.get("KRAMNIK_ROOT", "/home/user/sgw/WED/kramnikChess"))
role, port, build, pw, outfile = sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
os.environ["SGW_BUILD"] = build
from PyQt6.QtCore import QCoreApplication, QTimer
from kramnikchess import net

SANS = ["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "d3", "d6", "Nc3", "Nf6"]
app = QCoreApplication([])
sent, events = [], []

orig_send, orig_refuse = net.Link.send, net.Link._refuse


def send(self, **msg):
    if self.sock is not None:
        sent.append(json.dumps(msg))
    orig_send(self, **msg)


def refuse(self, why_peer, why_here):
    if self.sock is not None:
        sent.append(json.dumps({"t": "bye", "why": why_peer}))
    orig_refuse(self, why_peer, why_here)


net.Link.send, net.Link._refuse = send, refuse
link = net.Link("Host" if role == "host" else "Guest", password=pw)


def finish():
    with open(outfile, "w") as f:
        json.dump({"sent": sent, "events": events}, f)
    app.quit()


def closed(why):
    events.append("closed " + why)
    link.close()
    QTimer.singleShot(100, finish)


link.closed.connect(closed)
link.connected.connect(lambda n: events.append("connected " + n))
link.started.connect(lambda c: events.append("started " + c))
link.moved.connect(lambda p, s: events.append("moved %d %s" % (p, s)))
link.draw_offered.connect(lambda: events.append("draw_offered"))
link.draw_answered.connect(lambda b: events.append("draw_answered %s" % b))
link.resigned.connect(lambda: events.append("resigned"))
link.chat.connect(lambda t: events.append("chat " + t))

if role == "host":
    def on_connected(name):
        link.start_game("b")
        link.send(t="move", ply=0, san=SANS[0])

    def on_moved(ply, san):
        if ply % 2 == 1:
            nxt = ply + 1
            if nxt < 10:
                if nxt == 4:
                    link.send(t="draw_offer")
                link.send(t="move", ply=nxt, san=SANS[nxt])
            else:
                link.send(t="resign")

    def on_chat(text):
        if text == "thanks":
            link.send(t="chat", text="gg é 世界 \U0001F642")
            link.close()

    link.connected.connect(on_connected)
    link.moved.connect(on_moved)
    link.chat.connect(on_chat)
    assert link.host(port, "127.0.0.1")
    print("READY", flush=True)
else:
    link.moved.connect(lambda ply, san: link.send(t="move", ply=ply + 1, san=SANS[ply + 1]) if ply % 2 == 0 else None)
    link.draw_offered.connect(lambda: link.send(t="draw_decline"))
    link.resigned.connect(lambda: link.send(t="chat", text="thanks"))
    link.join("127.0.0.1", port)

QTimer.singleShot(20000, lambda: (events.append("timeout"), finish()))
app.exec()
