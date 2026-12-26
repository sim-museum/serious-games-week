#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random
import tempfile

from dumplib import *
from kramnikchess import engine as E, kansas as K

FAKE = os.path.join(HERE, "fake_uci.py")
recs = corpus()
games = [r for r in recs if r["t"] == "game"]
pos = [r["fen"] for r in recs if r["t"] == "pos"]
rnd = random.Random(20261202)
rows = []

for m in ("promotion", "escape", "king-walk", "king-other", "check", "attack", "activation", "reposition"):
    for piece in "pnbrqk":
        for victim in "pnbrq":
            rows.append(dict(t="phrase", m=m, piece=piece, victim=victim, v=K.phrase(m, piece, victim)))

for fen in pos[::15]:
    b, turn, ep, *_ = K.from_fen(fen)
    bb, tt, ee, pv = b, turn, ep, []
    for _ in range(rnd.randint(1, 10)):
        ms = E.legal_moves(bb, tt, ee)
        if not ms:
            break
        sc = [m for m in ms if m.kind == "self"]
        m = rnd.choice(sc) if sc and rnd.random() < 0.4 else rnd.choice(ms)
        pv.append(K.uci_of(m))
        bb, ee, tt = E.apply_move(bb, m), E.ep_after(m), E.opp(tt)
    if rnd.random() < 0.15:
        pv.insert(rnd.randint(0, len(pv)), "e1e9")
    rows.append(dict(t="pv", fen=fen, pv=pv, san=[K.san_line(b, turn, ep, pv, n) for n in (1, 4, 9)],
                     sc=[K.sc_line(b, turn, ep, pv, n) for n in (1, 3, 8)]))

os.environ["FAKE_UCI_SALT"] = "1"
log = os.path.join(tempfile.mkdtemp(prefix="kr-ks-"), "log")
os.environ["FAKE_UCI_LOG"] = log
rs = K.RuleSwitch(FAKE, "kramnik.ini", 1000)
kinds = {}
for i, g in enumerate(games[:120]):
    ucis = g["ucis"][:36]
    ms = K.moments(ucis, rs)
    desc = [K.describe(m) for m in ms]
    for m in ms:
        kinds[m["kind"]] = kinds.get(m["kind"], 0) + 1
    rec = dict(t="moments", id=g["id"], n=len(ucis), count=len(ms), h=sha([ms, desc]))
    if i < 6:
        rec["full"] = [ms, desc]
    rows.append(rec)
coaches = []
for fen in pos[::30][:150]:
    coaches.append([fen, K.coach(fen, rs)])
rs.close()
lines = sorted(open(log).read().splitlines())
rows.append(dict(t="coach", results=coaches))
rows.append(dict(t="log", n=len(lines), h=sha(lines)))
rows.append(dict(t="kinds", kinds=kinds))
print(kinds, sum(1 for c in coaches if c[1]), "coach words")
write("kansas.jsonl", rows)
