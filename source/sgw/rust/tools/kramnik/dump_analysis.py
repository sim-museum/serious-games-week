#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random
import tempfile

from dumplib import *
from kramnikchess import analysis as A, engine as E, kansas as K
from types import SimpleNamespace

FAKE = os.path.join(HERE, "fake_uci.py")
A.BINARY, A.VARIANTS = FAKE, "kramnik.ini"
recs = corpus()
games = [r for r in recs if r["t"] == "game"]
rnd = random.Random(20261201)
rows = []

log = os.path.join(tempfile.mkdtemp(prefix="kr-an-"), "log")
os.environ["FAKE_UCI_LOG"] = log
mates = [g for g in games if g["stats"][-1].startswith("mate")][:2]
stale = [g for g in games if g["stats"][-1].startswith("stalemate")][:1]
res = []
for g in games[:6]:
    for k in (0, 4, 13):
        if k <= len(g["ucis"]):
            res.append(A.evaluate_game(g["ucis"][:k], nodes=777))
for g in mates + stale:
    res.append(A.evaluate_game(g["ucis"], nodes=50000))
rows.append(dict(t="evaluate", results=res, log=open(log).read().splitlines(),
                 games=[g["id"] for g in games[:6]], tail=[g["id"] for g in mates + stale]))


def curve(result):
    n = rnd.randint(1, 120)
    v, out = 0, []
    mode = rnd.choice(("quiet", "quiet", "swingy", "decided", "blunder", "blunder", "blunder", "late"))
    sign = 1 if result == 1.0 else -1
    for i in range(n + 1):
        if mode == "quiet":
            v = max(-80, min(80, v + rnd.randint(-30, 30)))
        elif mode == "swingy":
            v += rnd.randint(-250, 250)
        elif mode == "decided":
            v += rnd.randint(-20, 120)
        elif mode == "late":
            v = rnd.randint(-60, 60) if i < n - 3 else sign * rnd.randint(200, 900)
        else:
            v = rnd.randint(-40, 40) if i < n // 2 else sign * rnd.randint(300, 900) + rnd.randint(-30, 30)
        out.append(max(-10000, min(10000, v)) if rnd.random() > 0.01 else rnd.choice((-9990, 9990, 10000, -10000)))
    return out


for _ in range(600):
    result = rnd.choice((1.0, 0.0, 0.5))
    ev = curve(result)
    g = rnd.choice(games)
    sans = (g["sans"] * 4)[:len(ev) - 1]
    kind, text = A.summary(ev, result, sans, "Wanda", "Bruno")
    rows.append(dict(t="curve", evals=ev, result=result, sans=sans, blunders=[list(x) for x in A.blunders(ev)],
                     classify=A.classify(ev, result), summary=[kind, text]))

for g in games[:150]:
    sans = g["sans"]
    for cut in (len(sans), 5, 12):
        rows.append(dict(t="gm", sans=sans[:cut], v=A.gm_plies(sans[:cut])))
bk = A.book()
walk, key = [], ""
for _ in range(14):
    nxt = sorted(bk.get(key, {}).items(), key=lambda kv: (-kv[1], kv[0]))
    if not nxt:
        break
    walk.append(nxt[0][0])
    key = " ".join(walk)
for cut in range(len(walk) + 1):
    rows.append(dict(t="gm", sans=walk[:cut] + ["Zz9"], v=A.gm_plies(walk[:cut] + ["Zz9"])))

for _ in range(300):
    people = [SimpleNamespace(name="P%d" % i, rating=rnd.choice(range(600, 2700, 50))) for i in range(rnd.randint(0, 9))]
    cur = rnd.choice(["P%d" % rnd.randint(0, 9), "nobody"])
    my = rnd.randint(500, 2800)
    score = rnd.choice((1.0, 0.0, 0.5))
    s = A.suggest_opponent(people, cur, my, score)
    rows.append(dict(t="suggest", people=[[p.name, p.rating] for p in people], cur=cur, my=my, score=score,
                     v=None if s is None else s.name))

for kind in ("Blunder", "Dominated", "Disputed", "Balanced"):
    for score in (1.0, 0.5, 0.0):
        for my, opp in ((1500, 1100), (1500, 1300), (1500, 1450), (1500, 1590), (1500, 1650), (1500, 1800), (1500, 1900),
                        (1500, 2100), (1200, 1200), (1000, 1299), (1000, 1300)):
            for sans in (["e4", "e5"], ["d4"], [], ["Nf3", "d5", "c4", "e6", "g3", "Nf6"], ["a3"] * 3, ["h4", "h5"]):
                rows.append(dict(t="comment", kind=kind, score=score, my=my, opp=opp, sans=sans,
                                 band=A.band(my, opp), v=A.comment(kind, score, my, opp, "Opp {X}", sans)))
write("analysis.jsonl", rows)
