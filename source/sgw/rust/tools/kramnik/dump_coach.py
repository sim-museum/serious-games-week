#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import tempfile

from dumplib import *
from kramnikchess import coach as C, engine as E, kansas as K

FAKE = os.path.join(HERE, "fake_uci.py")


def one(fen):
    b, turn, ep, *_ = K.from_fen(fen)
    moves = E.legal_moves(b, turn, ep)
    z = C.zones(b, turn, ep, moves)
    nz = C.naive_zones(b, turn, moves)
    outc = [C.move_outcome(b, turn, ep, m) for m in moves]
    first = next((m.frm for m in moves), None)
    sel = [m for m in moves if m.frm == first]
    zs = C.zones(b, turn, ep, sel)
    cu = {k: [list(a) for a in C.cues(b, turn, ep, kinds)] for k, kinds in
          (("all", C.CUES), ("capture", ("capture",)), ("pin", ("pin",)), ("check", ("check",)))}
    other = [list(a) for a in C.cues(b, E.opp(turn), None, C.CUES)]
    return dict(zones=[[k, v] for k, v in z.items()], naive=[[k, v] for k, v in nz.items()], outcomes=outc,
                sel=[[k, v] for k, v in zs.items()], cues=cu, other=other,
                hints=[[k, v] for k, v in C.pawn_hints(b).items()], cover=[[k, v] for k, v in C.coverage(b, turn).items()])


recs = corpus()
pos = [r["fen"] for r in recs if r["t"] == "pos"][::7]
rows = []
for n, fen in enumerate(pos):
    c = one(fen)
    rec = dict(t="pos", fen=fen, h=sha([sha(v) for v in c.values()]))
    if n < 10:
        rec["full"] = c
    rows.append(rec)

grid = []
for expected, played in (("e2e4", "e2e4"), ("e2e4", "d2d4")):
    for before in (-900, -500, -499, 0, 20, 300, 499, 500, 700):
        for after in (-1000, -400, -200, 0, 100, 400):
            for thr in (300, 150):
                for forced in (False, True):
                    grid.append([expected, played, before, after, thr, forced,
                                 C.alert(expected, played, before, after, threshold=thr, forced=forced)])
rows.append(dict(t="alert", grid=grid))

games = [r for r in recs if r["t"] == "game"]
log = os.path.join(tempfile.mkdtemp(prefix="kr-coach-"), "log")
os.environ["FAKE_UCI_LOG"] = log
p = C.Prober(FAKE, "kramnik.ini", nodes=1234)
res = []
for g in games[:6]:
    for k in (0, 1, 2, 5, 9, 14, 20):
        if k <= len(g["ucis"]):
            res.append(list(p.probe(g["ucis"][:k])))
p.close()
rows.append(dict(t="prober", results=res, log=open(log).read().splitlines()))
write("coach.jsonl", rows)
