#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile
import types

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
from kramnikchess import personalities as P, rating as R, clock as C

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "logic_a.jsonl")
rows = []


def add(**kw):
    rows.append(kw)

ratings = [x / 1.0 for x in range(-500, 3500, 7)] + [r + 0.37 for r in range(-400, 3400, 53)] + list(range(-400, 3400, 11))
for r in ratings:
    lv = P.level_for(r)
    add(t="ladder", rating=r, level_for=[lv[0], lv[1]], noise_for=list(P.noise_for(r)), blunder_for=P.blunder_for(r))
for band in range(800, 2300, 25):
    add(t="maia", band=band, rating=P.maia_rating(band))
for seed, n, taken in [(1123, 10, []), (1123, 25, ["Ethan Wong", "Kevin Zhang"]), (5, 18, ["Emily Wang"]), (99, 12, [])]:
    add(t="names", seed=seed, n=n, taken=taken, names=P.contest_names(n, taken, seed))
pool = P.tournament_pool()
add(t="pool", names=[[p.name, p.rating] for p in pool])
add(t="roster", names=[[p.name, p.rating, p.net, p.net_name, p.style, p.bio] for p in P.roster()])
for name, p in P.by_name().items():
    add(t="p", name=name, rating=p.rating, style=p.style, bio=p.bio, engine=p.engine, net=p.net, nodes=p.nodes,
        net_name=p.net_name, randomness=p.randomness, kansas=p.kansas, motif=p.motif, adjust=p.adjust, reach=p.reach,
        weights=[{k: list(v) for k, v in w.items()} for w in p.weights()],
        opts=[[k, str(v)] for k, v in p.engine_options().items()], eff=p.effective_rating(),
        search_nodes=p.search_nodes(), total_randomness=p.total_randomness(), search_noise=p.search_noise(),
        blunder_rate=p.blunder_rate(), style_cost=P.style_cost(p), features=list(P.style_features(p)))

for r in (100, 800, 1500, 2300, 3100):
    for opp in (100, 900, 1500, 2300, 3100):
        for games in (0, 1, 5, 19, 20, 25, 100):
            for og in (0, 3, 10, 20, 50):
                for s in (0, 0.5, 1):
                    add(t="chg", r=r, opp=opp, games=games, og=og, score=s, change=R.change(r, opp, games, s, og))
                add(t="chgs", r=r, opp=opp, games=games, og=og, changes=list(R.changes(r, opp, games, og)),
                    expected=R.expected(r, opp), k=R.k_factor(og))
clock_t = [1000]
R.time = types.SimpleNamespace(time=lambda: clock_t[0])
rnd = random.Random(20261130)
for seq in range(60):
    start = rnd.choice([800, 1100, 1500, 1700, 2000, 2300, 150])
    steps = []
    for _ in range(rnd.randint(0, 70)):
        steps.append([rnd.choice(["Ethan Wong", "Daniel Park", "Lucas Novak", "Ünïcode"]), rnd.randrange(300, 3000),
                      rnd.choice([0, 0.5, 1]), rnd.choice(["w", "b"]), rnd.randrange(0, 120), rnd.choice(["", "1. e4 e5"])])
    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "profile.json")
        clock_t[0] = 1000
        prof = R.Profile("Player", start, path=path)
        out = []
        for st in steps:
            clock_t[0] += 17
            prev = prof.preview(st[1])
            ch = prof.record(*st)
            out.append([list(prev), ch, prof.rating, prof.games, prof.provisional])
        text = open(path).read() if steps else None
    add(t="profile", start=start, steps=steps, out=out, text=text)
add(t="adjourned", state={"opponent": "Daniel Park", "rating": 1500, "colour": "w", "sans": ["e4", "e5", "Nf3"],
                          "clock": ["fischer", [10, 3], [599000.5, 600000.0], [2, 1]], "u": "é"})
with tempfile.TemporaryDirectory() as d:
    os.environ["KRAMNIK_HOME"] = d
    R.save_adjourned(rows[-1]["state"])
    rows[-1]["text"] = open(os.path.join(d, "adjourned.json")).read()
    rows[-1]["loaded"] = R.load_adjourned()
    R.clear_adjourned()
    rows[-1]["after_clear"] = R.load_adjourned()

kinds = [(l, k, list(a)) for l, k, a in C.PRESETS] + [("x", "fischer", [1, 0]), ("x", "moves", [2, 1]),
                                                         ("x", "game", [1]), ("x", "moves", [3, 2])]
for n in range(300):
    _, kind, args = kinds[n % len(kinds)]
    t = [0.0]
    clk = C.Clock(kind, args, now=lambda: t[0])
    ops, outs = [], []
    for _ in range(rnd.randint(5, 60)):
        op = rnd.choice(["adv", "adv", "adv", "start", "stop", "moved", "moved", "flag", "rem", "uci"])
        col = rnd.choice(["w", "b"])
        if op == "adv":
            arg = rnd.choice([0, 1, 250, 999, 1000, 5000, 9999, 10000, 30000, 61000, 400000])
            t[0] += arg
            ops.append([op, arg])
            res = None
        else:
            ops.append([op, col])
            res = {"start": lambda: clk.start(col), "stop": clk.stop, "moved": lambda: clk.moved(col),
                   "flag": clk.check_flag, "rem": lambda: [clk.remaining("w"), clk.remaining("b")],
                   "uci": lambda: clk.uci() if clk.timed else None}[op]()
        outs.append([res, [clk.left["w"], clk.left["b"]], [clk.moves["w"], clk.moves["b"]], clk.running, clk.flagged,
                     C.fmt(clk.remaining("w")), C.fmt(clk.remaining("b"))])
    add(t="clock", kind=kind, args=args, ops=ops, outs=outs)
for ms in [None, 0, 1, 999, 1000, 9999, 10000, 59999, 60000, 3599000, 3661000.5, 123456789]:
    add(t="fmt", ms=ms, text=C.fmt(ms))

with open(OUT, "w") as f:
    for r in rows:
        f.write(json.dumps(r) + "\n")
print(len(rows), "records ->", OUT)
