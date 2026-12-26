#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import importlib.util
import json
import os
import queue
import socket
import sys
import time

SRC = "/home/user/sgw/THU/katrain-fork/katrain/core/netplay.py"

SENT = []
RECV = []
_send, _recv = socket.socket.sendall, socket.socket.recv


def rec_send(self, data, *a):
    SENT.append(bytes(data).decode("ascii"))
    return _send(self, data, *a)


def rec_recv(self, n, *a):
    data = _recv(self, n, *a)
    RECV.append(data.decode("ascii"))
    return data


socket.socket.sendall = rec_send
socket.socket.recv = rec_recv


def wait_for(q, events, pred, timeout=10.0):
    end = time.time() + timeout
    while time.time() < end:
        try:
            m = q.get(timeout=0.05)
        except queue.Empty:
            continue
        events.append(m)
        if pred(m):
            return m
    return None


def main():
    role, scenario, port, name, password, build = sys.argv[1:7]
    port = int(port)
    if build:
        os.environ["SGW_BUILD"] = build
    else:
        os.environ.pop("SGW_BUILD", None)
    spec = importlib.util.spec_from_file_location("netplay", SRC)
    netplay = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(netplay)
    q = queue.Queue()
    link = netplay.NetLink(name, q.put, password=password)
    events = []
    is_t = lambda t: (lambda m: m.get("t") == t)
    if role == "host":
        link.host(port, "127.0.0.1")
        print(f"PORT {link.port}", flush=True)
        if scenario == "game":
            if wait_for(q, events, is_t("hello")):
                link.send(t="start", name=name, you="W", size=[19, 19], komi=6.5, rules="japanese", handicap=0)
                if wait_for(q, events, is_t("move")):
                    link.send(t="move", n=1, gtp="D4")
                    link.send(t="chat", text='héllo ✓ "q" \\ ]')
                    if wait_for(q, events, is_t("resign")):
                        link.drop_peer("done")
        elif scenario == "refuse":
            wait_for(q, events, is_t("closed"), 6)
        elif scenario == "full-host":
            if wait_for(q, events, is_t("hello")):
                wait_for(q, events, lambda m: False, 2.5)
                link.drop_peer("end")
        time.sleep(0.4)
    else:
        link.join("127.0.0.1", port)
        if scenario == "game":
            if wait_for(q, events, is_t("start")):
                link.send(t="move", n=0, gtp="Q16")
                got = {"move": False, "chat": False}

                def both(m):
                    if m.get("t") in got:
                        got[m["t"]] = True
                    return all(got.values())

                if wait_for(q, events, both):
                    link.send(t="resign")
                    wait_for(q, events, is_t("closed"), 6)
        elif scenario in ("refuse", "hold", "late"):
            wait_for(q, events, is_t("closed"), 8)
        time.sleep(0.2)
    print("RESULT " + json.dumps({"events": events, "sent": "".join(SENT), "recv": "".join(RECV), "peer": link.peer_name}), flush=True)
    link.close()
    os._exit(0)


if __name__ == "__main__":
    main()
