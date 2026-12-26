#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
os.environ["SGW_OFF"] = "1"
from kramnikchess import game as G, engine as E, kansas as K, cmbook, openings

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "logic_b.jsonl")
OBK = os.path.join(HERE, "obk")
os.makedirs(OBK, exist_ok=True)
rows = []
rnd = random.Random(20261130)
bk = G.book()


def replay(sans, seed, mem):
    g = G.Game("ai", "w", seed=seed, book_mem=dict(mem))
    for s in sans:
        m = g.move_from_san(s)
        if m is None:
            return None
        g.do_move(m)
    return g

keys = sorted(bk)
sample = [""] + rnd.sample(keys, 500) + [k for k in rnd.sample(keys, 200) if len(k.split()) >= 18]
scen = [k.split() for k in sample]
for k in rnd.sample(keys, 120):
    g = replay(k.split(), 1, {})
    if g is None:
        continue
    cand = [G.strip_checks(E.san_of(g.board, m, g.ep)) for m in g.legal()]
    off = [c for c in cand if c not in bk.get(k, {})]
    if off:
        scen.append(k.split() + [rnd.choice(off)])
for n in range(60):
    scen.append([])
done = 0
for i, sans in enumerate(scen):
    seed = rnd.randrange(1, 10 ** 9)
    mem0 = {}
    key = " ".join(sans)
    if rnd.random() < 0.3 and key in bk:
        mem0[key] = rnd.choice(sorted(bk[key]))
    if rnd.random() < 0.2:
        mem0["x y z"] = "e4"
    g = replay(sans, seed, mem0)
    if g is None:
        continue
    opp = None
    if rnd.random() < 0.35:
        o = {}
        for kk in {key, " ".join(sans[:-1])}:
            if kk in bk or rnd.random() < 0.5:
                d = {m: rnd.randrange(0, 4) for m in list(bk.get(kk, {}))[:6]}
                if rnd.random() < 0.5:
                    d["Zz9"] = 3
                o[kk] = d
        opp = o
        g.opp_book = o
    with tempfile.TemporaryDirectory() as d:
        os.environ["XDG_CONFIG_HOME"] = d
        stats = [[m, n, p] for m, n, p in g.book_stats()]
        sp = []
        for ply in (0, len(sans) // 2, len(sans) + 3, 23, 24):
            sp.append([ply, [[m, n, p] for m, n, p in g.book_stats(ply)]])
        hints = [K.uci_of(m) for m in g.book_hints()]
        calls = []
        for _ in range(3):
            m = g.book_move()
            calls.append([K.uci_of(m) if m else None, dict(g.book_mem)])
        mp = os.path.join(d, "kramnikChess", "bookmem.json")
        mem_text = open(mp).read() if os.path.exists(mp) else None
    line = None
    if key in bk and bk[key]:
        first = sorted(bk[key])[0]
        mv = openings.line(g.board, g.turn, g.ep, key, first)
        line = [[[K.uci_of(m), s] for m, s in mv], openings.line_text(mv, len(sans)),
                [list(x) for x in openings.ranked(g.book_stats())]]
        mv2 = openings.line(g.board, g.turn, g.ep, key, first, 12)
        line.append([[K.uci_of(m), s] for m, s in mv2])
    rows.append(dict(t="book", sans=sans, seed=seed, mem0=mem0, opp_book=opp, stats=stats, stats_ply=sp, hints=hints,
                     calls=calls, mem_text=mem_text, line=line))
    done += 1
print("book scenarios", done)

def cm_sq(i):
    return (7 - (i >> 3)) * 8 + (i & 7)


def gen_tree(r, max_nodes, depth_max, bogus, long=False):
    out = []
    legal_pos = []

    def kids(b, turn, ep, depth, dead):
        if depth >= depth_max or len(out) >= max_nodes:
            return []
        n = r.choice([0, 1, 1, 2, 3]) if depth > 0 else r.choice([2, 3])
        if long and depth > 0:
            n = r.choice([1, 1, 1, 1, 2])
        if depth >= depth_max - 1:
            n = r.choice([0, 1])
        ks = []
        if not dead:
            ms = [m for m in E.legal_moves(b, turn, ep) if m.kind != "self"]
            r.shuffle(ms)
            for m in ms[:n]:
                ks.append((m.frm, m.to, m, False))
            if bogus and ks and r.random() < 0.25:
                kq = E.king_sq(b, turn)
                ks.append((kq, kq + 2 if kq % 8 < 6 else kq - 2, None, True))
            if bogus and ks and r.random() < 0.15:
                own = [i for i in range(64) if b[i] and b[i][0] == turn]
                a, c = r.sample(own, 2)
                ks.append((a, c, None, True))
        else:
            for _ in range(n):
                ks.append((r.randrange(64), r.randrange(64), None, True))
        return ks

    def replay_rec(b, turn, ep, depth, dead, ks):
        for ci, (frm, to, m, bad) in enumerate(ks):
            if bad or dead:
                nb, nt, ne, nd = b, turn, ep, True
            else:
                nb, nt, ne, nd = E.apply_move(b, m), E.opp(turn), E.ep_after(m), False
            sub = kids(nb, nt, ne, depth + 1, nd)
            leaf = not sub
            w = r.randrange(0, 4)
            out.append(bytes([cm_sq(frm) | (0x40 if ci == len(ks) - 1 else 0) | (0x80 if leaf else 0),
                              cm_sq(to) | (w << 6)]))
            if not nd:
                legal_pos.append(len(out))
            replay_rec(nb, nt, ne, depth + 1, nd, sub)

    replay_rec(E.init_board(), "w", None, 0, False, kids(E.init_board(), "w", None, 0, False))
    return out, legal_pos


def cp1252(s):
    return s.encode("cp1252")


def records(r, positions):
    recs = bytearray()
    texts = ["{W:clip}:1. e4 {H:e2d3c4} is natural. {A:Nf2f4} {S:f3g1} {O}{R} Next “quote” café.",
             ": Plain text without tags.", "{H:a1h8z9}{A:Wf3e5}{G:WPf4} tail {broken",
             "x" * 300 + " long text " + "y" * 270]
    for pos in r.sample(positions, min(len(positions), 14)):
        for kind, text in ((0, "Name %d. {W:v}" % pos), (2, "B%02d " % (pos % 100)),
                           (1, r.choice(texts))):
            raw = cp1252(text)
            for j in range(0, max(1, len(raw)), 255):
                chunk = raw[j:j + 255]
                recs += pos.to_bytes(4, "little") + (0x8000 | (kind << 8) | len(chunk)).to_bytes(2, "little") + chunk
    return bytes(recs)


files = {}
for name, fmt, seed, mx, dep, bogus, comments in [("a", "UGWS", 1, 60, 8, True, True), ("b", "BOO!", 2, 90, 30, True, True),
                                                     ("c", "UGWS", 3, 400, 40, False, False),
                                                     ("d", "UGWS", 4, 25, 5, True, False)]:
    r = random.Random(seed)
    nodes, legal_pos = gen_tree(r, mx, dep, bogus, name == "c")
    n = len(nodes)
    head = b"UGWS" + n.to_bytes(2, "little") + b"\0\0" if fmt == "UGWS" else b"BOO!" + n.to_bytes(4, "little") + b"\0\0\0\0"
    data = head + b"".join(nodes) + (records(r, legal_pos) if comments else b"")
    files[name] = data
files["bad"] = b"XXXXsomething"
files["short"] = b"UGWS" + (500).to_bytes(2, "little") + b"\0\0" + b"\x01\x02" * 5
for name, data in files.items():
    p = os.path.join(OBK, name + ".obk")
    with open(p, "wb") as f:
        f.write(data)
    book = cmbook.read_obk(p)
    try:
        comm = cmbook.read_comments(p)
    except Exception as e:
        comm = "error"
    rows.append(dict(t="obk", file=name + ".obk", book=book,
                     comments=None if comm is None else (comm if comm == "error" else comm),
                     book12=cmbook.read_obk(p, max_plies=12)))
with tempfile.TemporaryDirectory() as d:
    os.makedirs(os.path.join(d, "Data", "Opening Books"))
    open(os.path.join(d, "Data", "Opening Books", "AbC.OBK"), "w").close()
    rows.append(dict(t="find", found=[os.path.basename(cmbook.find_book(d, n) or "") for n in ("abc.obk", "ABC.OBK", "x.obk", "")]))

with open(OUT, "w") as f:
    for r in rows:
        f.write(json.dumps(r) + "\n")
print(len(rows), "records ->", OUT)
