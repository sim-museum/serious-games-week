#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import zlib

sys.dont_write_bytecode = True
ROOT = os.environ.get("KRAMNIK_ROOT", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, ROOT)
from kramnikchess import engine as E, kansas as K

LOG = os.environ.get("FAKE_UCI_LOG")
state = {"pos": "startpos", "variant": "kramnik", "multipv": 1}


def log(line):
    if LOG:
        fd = os.open(LOG, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)
        os.write(fd, (line + "\n").encode())
        os.close(fd)


def out(s):
    sys.stdout.write(s + "\n")
    sys.stdout.flush()


def position():
    toks = state["pos"].split()
    if toks[0] == "startpos":
        start, rest = K.START, toks[1:]
    else:
        start, rest = " ".join(toks[1:7]), toks[7:]
    moves = rest[1:] if rest[:1] == ["moves"] else []
    return K.replay(moves, start)


def legal():
    b, turn, ep, half, full = position()
    ms = E.legal_moves(b, turn, ep)
    if state["variant"] == "kramniknosc":
        ms = [m for m in ms if m.kind != "self"]
    return [K.uci_of(m) for m in ms]


def score(mv):
    salt = state["variant"] if os.environ.get("FAKE_UCI_SALT") == "1" else ""
    h = zlib.crc32((state["pos"] + " " + mv + salt).encode())
    if h % 17 == 0:
        n = h // 17 % 5 + 1
        return ("mate", n if h % 2 else -n)
    return ("cp", h % 120 - 60)


def key(s):
    return s[1] if s[0] == "cp" else (100000 - abs(s[1])) * (1 if s[1] > 0 else -1)


def go(args):
    if args[:2] == ["perft", "1"]:
        mv = legal()
        for m in mv:
            out("%s: 1" % m)
        out("")
        out("Nodes searched: %d" % len(mv))
        return
    mv = legal()
    if "searchmoves" in args:
        sm = args[args.index("searchmoves") + 1:]
        mv = [m for m in mv if m in sm]
    if not mv:
        out("bestmove (none)")
        return
    ranked = sorted(mv, key=lambda m: (-key(score(m)), m))
    for k, m in enumerate(ranked[:state["multipv"]], 1):
        if k == 1:
            out("info depth 6 seldepth 7 multipv 1 score cp 0 nodes 50 nps 1000 time 1 pv %s" % ranked[-1])
        s = score(m)
        out("info depth 12 seldepth 14 multipv %d score %s %d nodes 1000 nps 2000 time 2 pv %s" % (k, s[0], s[1], m))
    out("bestmove %s ponder %s" % (ranked[0], ranked[-1]))


def main():
    for raw in sys.stdin:
        line = raw.rstrip("\n")
        log(line)
        t = line.split()
        if not t:
            continue
        c = t[0]
        if c == "uci":
            out("id name FakeFish")
            out("option name Hash type spin default 16 min 1 max 1024")
            out("option name MultiPV type spin default 1 min 1 max 500")
            if os.environ.get("FAKE_UCI_CM21") == "1":
                out("option name CM Randomness type spin default 0 min 0 max 100")
            out("uciok")
        elif c == "isready":
            out("readyok")
        elif c == "setoption" and "name" in t:
            i = t.index("name")
            j = t.index("value") if "value" in t else len(t)
            name, val = " ".join(t[i + 1:j]), " ".join(t[j + 1:])
            if name == "UCI_Variant":
                state["variant"] = val
            elif name == "MultiPV":
                state["multipv"] = int(val)
        elif c == "position":
            state["pos"] = " ".join(t[1:])
        elif c == "go":
            marker = os.environ.get("FAKE_UCI_CRASH_ONCE")
            if marker and not os.path.exists(marker):
                open(marker, "w").close()
                os._exit(3)
            go(t[1:])
        elif c == "quit":
            return


if __name__ == "__main__":
    main()
