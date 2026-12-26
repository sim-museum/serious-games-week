#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import importlib.util
import json
import os
import queue
import sys
import time

SRC = os.environ.get("KATRAIN_NETPLAY", "/home/user/sgw/THU/katrain-fork/katrain/core/netplay.py")


def wait_for(q, events, pred, timeout=20.0):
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
    port = int(sys.argv[1])
    password = sys.argv[2] if len(sys.argv) > 2 else ""
    os.environ.pop("SGW_BUILD", None)
    spec = importlib.util.spec_from_file_location("netplay", SRC)
    netplay = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(netplay)
    q = queue.Queue()
    link = netplay.NetLink("PyGuest", q.put, password=password)
    events = []
    is_move = lambda n: (lambda m: m.get("t") == "move" and m.get("n") == n)
    link.join("127.0.0.1", port)
    start = wait_for(q, events, lambda m: m.get("t") in ("start", "closed"))
    if start and start.get("t") == "start":
        link.send(t="move", n=0, gtp="Q16")
        if wait_for(q, events, is_move(1)):
            link.send(t="move", n=2, gtp="D16")
            if wait_for(q, events, is_move(3)):
                link.send(t="chat", text="good game")
                link.send(t="resign")
                wait_for(q, events, lambda m: m.get("t") == "closed", 3)
    time.sleep(0.2)
    print("RESULT " + json.dumps({"events": events, "peer": link.peer_name}), flush=True)
    link.close()
    os._exit(0)


if __name__ == "__main__":
    main()
