#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
from kramnikchess import game as G, engine as E, kansas as K

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "logic_d.jsonl")
rnd = random.Random(20261130)
recs = [json.loads(l) for l in open(os.path.join(HERE, "corpus.jsonl"))]
pos = [r for r in recs if r["t"] == "pos"]
games = [r for r in recs if r["t"] == "game"]
rows = []


def uci(m):
    return K.uci_of(m) if m else None

for r in rnd.sample(pos, 300):
    b, turn, ep, half, full = K.from_fen(r["fen"])
    rows.append(dict(t="eval", fen=r["fen"], v=E.evaluate(b)))

def run(fen, d, drive=False, banned=()):
    b, turn, ep, half, full = K.from_fen(fen)
    st = {}
    m = E.best_move(b, turn, ep, t=1000, d=d, banned=banned, stats=st, drive=drive)
    return dict(move=uci(m), v=getattr(m, "v", None) if m else None, nodes=st.get("nodes"), depth=st.get("depth"))


sample = rnd.sample(pos, 150)
n = 0
for i, r in enumerate(sample):
    d = 2 if i < 80 else 3 if i < 140 else 4
    rows.append(dict(t="best", fen=r["fen"], d=d, drive=False, banned=[], **run(r["fen"], d)))
    n += 1
for r in sample[:20]:
    rows.append(dict(t="best", fen=r["fen"], d=3, drive=True, banned=[], **run(r["fen"], 3, drive=True)))
    n += 1
nb = 0
for r in sample:
    if nb >= 12:
        break
    b, turn, ep, half, full = K.from_fen(r["fen"])
    res = run(r["fen"], 3)
    if res["v"] is not None and res["v"] > 50 and res["move"]:
        m = K.find(b, turn, ep, res["move"])
        key = E.pos_key(E.apply_move(b, m), E.opp(turn), m.dbl)
        rows.append(dict(t="best", fen=r["fen"], d=3, drive=False, banned=[key], **run(r["fen"], 3, banned=[key])))
        nb += 1
print("best_move", n, "banned", nb)

G.MAX_DEPTH = 3
nr = n_asked = 0
for gi in rnd.sample(range(len(games)), len(games)):
    if nr >= 45 and n_asked >= 15:
        break
    ucis = games[gi]["ucis"]
    g = G.Game("ai", "w", seed=1, book_mem={})
    ply = rnd.randrange(16, min(len(ucis), 120) + 1) if len(ucis) > 16 else len(ucis)
    ok = True
    for u in ucis[:ply]:
        m = K.find(g.board, g.turn, g.ep, u)
        if m is None:
            ok = False
            break
        g.do_move(m)
    if not ok or g.over:
        continue
    asked = len(g.history) >= 16 and g.material_balance() <= -500
    if (asked and n_asked >= 15) or (not asked and nr >= 45):
        continue
    n_asked += asked
    rows.append(dict(t="resign_value", ucis=ucis[:ply], asked=asked, v=g.resign_value(t=1000)))
    if not asked or n_asked <= 6:
        m = g.think(t=1000)
        rows.append(dict(t="think", ucis=ucis[:ply], move=uci(m), v=getattr(m, "v", None), banned=g.banned_keys()))
    nr += not asked
print("games", nr, "asked", n_asked)
with open(OUT, "w") as f:
    for r in rows:
        f.write(json.dumps(r) + "\n")
print(len(rows), "records ->", OUT)
