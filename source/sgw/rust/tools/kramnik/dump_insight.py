#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from dumplib import *
from kramnikchess import engine as E, insight as I, kansas as K


def zones_ideas(ids):
    return [[t, x, s, zl(z), [list(a) for a in ar]] for t, x, s, z, ar in ids]


def one(fen):
    b, turn, ep, half, full = K.from_fen(fen)
    fs = I.features(b, turn)
    rows = [list(r) for r in I.rows(fs)]
    ov = {}
    for r in rows:
        z, ar = I.overlay(fs, r[0])
        ov[r[0]] = [zl(z), [list(a) for a in ar]]
    opp = E.opp(turn)
    th = next(iter(E.legal_moves(b, opp, None)), None)
    mine = E.legal_moves(b, turn, ep)
    bm = next((m for m in mine if m.kind == "self"), None) or (mine[0] if mine else None)
    ids = [zones_ideas(I.ideas(b, fs, best, thr)) for best in (None, bm) for thr in (None, th)]
    ucis = [K.uci_of(m) for m in mine[:5]] + ["e1e3", "zz"]
    mo = []
    for u in ucis:
        try:
            m = I.move_of(b, turn, ep, u)
        except Exception:
            mo.append("err")
            continue
        mo.append(None if m is None else [m.frm, m.to, m.kind, m.promo])
    return dict(features=fs, rows=rows, overlay=ov, ideas=ids, fen=I.fen(b, turn, ep), move_of=mo)


recs = corpus()
fens = [r["fen"] for r in recs if r["t"] == "pos"][::2]
for g in [r for r in recs if r["t"] == "game"][:300]:
    fens += g["fens"][::13]
rows = []
for n, fen in enumerate(fens):
    c = one(fen)
    rec = dict(fen=fen, h=sha([sha(v) for v in c.values()]))
    if n < 25:
        rec["full"] = c
    rows.append(rec)
write("insight.jsonl", rows)
