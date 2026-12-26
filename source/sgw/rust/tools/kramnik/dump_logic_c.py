#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import zlib

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
from kramnikchess import game as G, engine as E, kansas as K, tournament as T

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "logic_c.jsonl")
rows = []
rnd = random.Random(20261130)


def score_of(r, w, b):
    return [1.0, 0.5, 0.0][zlib.crc32(("%d|%s|%s" % (r, w, b)).encode()) % 3]

cases = 0
for n in range(4, 13):
    for kind, double, rounds in [("rr", False, None), ("rr", True, None), ("swiss", False, None), ("swiss", False, 5),
                                 ("swiss", False, 3)]:
        for seed in (1, 2, 3):
            ratings = [rnd.choice([800, 900, 900, 1200, 1500, 1500, 1500, 2000, 2400]) for _ in range(n)]
            players = [("P%02d" % i, r) for i, r in enumerate(ratings)]
            human = rnd.choice([None, "P01", "P00"]) if kind == "swiss" else None
            t = T.Tournament(players, kind, rounds=rounds, double=double, rated=bool(seed % 2), seed=seed, human=human)
            log = []
            while True:
                pairs = t.pair_next()
                if pairs is None:
                    break
                r = len(t.rounds) - 1
                for w, b in t.pending():
                    t.record(r, w, b, score_of(r, w, b))
                log.append([[list(p) for p in pairs], [list(s) for s in t.standings()], t.finished(),
                            {p: {o: v for o, v in d.items()} for p, d in t.crosstable().items()}])
            extra = {"seed": seed, "note": "é"}
            text = json.dumps(T.to_dict(t, extra))
            t2, ex2 = T.from_dict(json.loads(text))
            rows.append(dict(t="tourney", players=players, kind=kind, double=double, rounds=rounds, seed=seed,
                             rated=bool(seed % 2), human=human, n_rounds=t.n_rounds, log=log, text=text,
                             after_load=[list(s) for s in t2.standings()], finished=t.finished(),
                             games_of=[[list(g) for g in t.games_of(p)] for p, _ in players]))
            cases += 1
print("tournaments", cases)

class Scripted:
    def __init__(self, salt):
        self.salt = salt

    def choose(self, moves):
        b, turn, ep, _h, _f = K.replay(moves)
        legal = E.legal_moves(b, turn, ep)
        h = zlib.crc32((self.salt + " ".join(moves)).encode())
        if h % 97 == 0:
            return None
        if h % 89 == 0:
            return "a1a1"
        return K.uci_of(legal[h % len(legal)])


for i in range(80):
    ws, bs, mx = "w%d" % i, "b%d" % (i * 7), rnd.choice([30, 80, 300])
    rows.append(dict(t="playout", ws=ws, bs=bs, max_plies=mx, score=T.play_out(Scripted(ws), Scripted(bs), mx)))
print("playouts 80")

corpus = [json.loads(l) for l in open(os.path.join(HERE, "corpus.jsonl")) if '"t":"game"' in l]
vs = [None, 100, 61, 60, 59, 30, 31, 0, -30, -31, -150, -500, -899, -900, -901, -1500, 100000 - 3, -(100000 - 3)]
n_dec = 0
for gi in range(1500):
    rec = corpus[rnd.randrange(len(corpus))]
    ucis = rec["ucis"]
    ply = rnd.randrange(0, len(ucis) + 1) if rnd.random() < 0.7 else min(len(ucis), rnd.choice([16, 17, 20, 24, 30, 45]))
    mode = rnd.choice(["ai", "ai", "self", "human"])
    g = G.Game(mode, "w", seed=1, book_mem={})
    ok = True
    for u in ucis[:ply]:
        m = K.find(g.board, g.turn, g.ep, u)
        if m is None:
            ok = False
            break
        g.do_move(m)
    if not ok:
        continue
    legal = g.legal()
    g.offers = {"count": rnd.choice([0, 0, 1, 2]), "last_ply": rnd.choice([-99, -99, 0, 5, 10, len(g.history) - 5, len(g.history) - 25])}
    half_over = rnd.choice([None, None, 60, 61, 100])
    if half_over is not None:
        g.half = half_over
    item = dict(t="decide", ucis=ucis[:ply], mode=mode, offers=dict(g.offers), half=g.half, calls=[], resign=[])
    if legal:
        for _ in range(4):
            m = rnd.choice(legal)
            v = rnd.choice(vs)
            m.v = v
            item["calls"].append([K.uci_of(m), v, g.ai_offers_draw(m), g.ai_accepts_draw(m)])
    h0 = [0, 0]
    g.hopeless = {"w": rnd.choice([0, 1]), "b": rnd.choice([0, 1])}
    item["hopeless0"] = [g.hopeless["w"], g.hopeless["b"]]
    for _ in range(4):
        v, short = rnd.choice(vs), rnd.random() < 0.3
        res = g.ai_resigns(v, short)
        item["resign"].append([v, short, res, g.hopeless["w"], g.hopeless["b"]])
    item["material"] = [g.material_balance("w"), g.material_balance("b"), g.material_balance()]
    item["can_mate"] = [g.can_mate("w"), g.can_mate("b")]
    rows.append(item)
    n_dec += 1
shuffle = ["g1f3", "g8f6", "f3g1", "f6g8"]
for reps in (1, 2):
    for extra in ([], ["d2d4", "d7d5"], ["e2e4", "e7e5"]):
        ucis = extra + shuffle * reps + shuffle[:3 if reps == 1 else 2]
        g = G.Game("ai", "w", seed=1, book_mem={})
        for u in ucis:
            g.do_move(K.find(g.board, g.turn, g.ep, u))
        for offers in ({"count": 0, "last_ply": -99}, {"count": 1, "last_ply": -99}):
            g.offers = dict(offers)
            item = dict(t="decide", ucis=ucis, mode="ai", offers=dict(g.offers), half=g.half, calls=[], resign=[],
                        hopeless0=[0, 0], material=[g.material_balance("w"), g.material_balance("b"), g.material_balance()],
                        can_mate=[g.can_mate("w"), g.can_mate("b")])
            for m in g.legal():
                for v in (None, 0, 30, 61):
                    m.v = v
                    item["calls"].append([K.uci_of(m), v, g.ai_offers_draw(m), g.ai_accepts_draw(m)])
            rows.append(item)
            n_dec += 1
print("decision states", n_dec)

with open(OUT, "w") as f:
    for r in rows:
        f.write(json.dumps(r) + "\n")
print(len(rows), "records ->", OUT)
