#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, random, sys

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
from kramnikchess import engine as E, game as G

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "draws.jsonl")


def uci(m):
    return E.sqname(m.frm) + E.sqname(m.to) + (m.promo or "")


def status_of(g):
    o = g.over
    if not o:
        return "none"
    return o["type"] + (":" + o["winner"] if o["type"] == "mate" else ":" + o["reason"] if o["type"] == "draw" else "")


def new():
    return G.Game("human", "w", seed=1, book_mem={})


def play(g, u):
    g.do_move(next(m for m in g.legal() if uci(m) == u))


def replay(name, ucis):
    g = new()
    stats = []
    for u in ucis:
        play(g, u)
        stats.append([status_of(g), g.half, g.occurrences(g.keys[-1])])
    return {"name": name, "ucis": ucis, "stats": stats}


def walk(rng, opening, plies):
    g = new()
    out = []
    for u in opening:
        play(g, u)
        out.append(u)
    for _ in range(plies):
        cands = []
        for m in g.legal():
            if m.kind != "move" or g.board[m.frm][1] == "p":
                continue
            nk = E.pos_key(E.apply_move(g.board, m), E.opp(g.turn), m.dbl)
            if g.keys.count(nk) >= 2:
                continue
            cands.append(m)
        if not cands:
            return None
        m = rng.choice(cands)
        g.do_move(m)
        out.append(uci(m))
        if g.over and len(out) < len(opening) + plies:
            return None
    return out


def main():
    recs = []
    sh = ["g1f3", "g8f6", "f3g1", "f6g8"]
    recs.append(replay("threefold-from-start", sh * 2))
    recs.append(replay("twofold-only", sh + sh[:3]))
    recs.append(replay("threefold-after-pawn-move",
                       ["e2e4", "g8f6", "b1c3", "f6g8", "c3b1", "g8f6", "b1c3", "f6g8", "c3b1", "g8f6"]))
    recs.append(replay("threefold-after-capture",
                       ["e2e4", "d7d5", "e4d5", "d8d5", "b1c3", "d5d8", "c3b1", "d8d5", "b1c3", "d5d8", "c3b1", "d8d5"]))
    recs.append(replay("ep-square-capturable-then-gone",
                       ["e2e4", "a7a5", "e4e5", "d7d5", "b1c3", "g8f6", "c3b1", "f6g8", "b1c3", "g8f6", "c3b1", "f6g8",
                        "b1c3"]))
    opening = ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "g8f6"]
    n = 0
    for seed in range(1, 400):
        w = walk(random.Random(seed), opening, 96)
        if not w:
            continue
        n += 1
        recs.append(replay("fifty-seed%d" % seed, w))
        g = new()
        for u in w[:-1]:
            play(g, u)
        push = [uci(m) for m in g.legal() if g.board[m.frm][1] == "p" and m.kind == "move"]
        if push:
            recs.append(replay("fifty-seed%d-pawn-at-last" % seed, w[:-1] + [push[0]]))
        recs.append(replay("fifty-seed%d-one-short" % seed, w[:-1]))
        if n >= 4:
            break
    assert n >= 4, n
    with open(OUT, "w") as f:
        for r in recs:
            f.write(json.dumps(r, separators=(",", ":")) + "\n")
    print(len(recs), "records")


if __name__ == "__main__":
    main()
