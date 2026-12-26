#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, random, sys, time

PKG = os.environ.get("KRAMNIK_PY", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, PKG)
sys.dont_write_bytecode = True
from kramnikchess import engine as E, kansas as K, game as G, lessons

SEED = 20261130
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "corpus.jsonl")


def status_of(g):
    o = g.over
    if not o:
        return "none"
    if o["type"] == "mate":
        return "mate:" + o["winner"]
    if o["type"] == "draw":
        return "draw:" + o["reason"]
    return o["type"]


def uci(m):
    return K.uci_of(m)


def pos_record(src, fen):
    b, turn, ep, half, full = K.from_fen(fen)
    g = G.Game("human", "w", seed=1, book_mem={})
    g.board, g.turn, g.ep, g.history = b, turn, ep, []
    g.check_end()
    order = []
    mv = []
    for m in E.legal_moves(b, turn, ep):
        u = uci(m)
        order.append(u)
        nb, nep = E.apply_move(b, m), E.ep_after(m)
        h2 = 0 if (b[m.frm][1] == "p" or m.kind != "move") else half + 1
        f2 = full + (turn == "b")
        mv.append([u, E.san_of(b, m, ep), m.kind, K.to_fen(nb, E.opp(turn), nep, h2, f2)])
    mv.sort(key=lambda x: x[0])
    return {"t": "pos", "src": src, "fen": fen, "order": order, "moves": mv,
            "check": E.in_check(b, turn), "status": status_of(g)}


def perft(b, turn, ep, d):
    if d == 0:
        return 1
    ms = E.legal_moves(b, turn, ep)
    if d == 1:
        return len(ms)
    return sum(perft(E.apply_move(b, m), E.opp(turn), E.ep_after(m), d - 1) for m in ms)


def playout(rng, maxply=160):
    g = G.Game("human", "w", seed=1, book_mem={})
    fens = []
    half, full = 0, 1
    sans, stats, ucis = [], [], []
    while not g.over and len(g.history) < maxply:
        fens.append(K.to_fen(g.board, g.turn, g.ep, half, full))
        m = rng.choice(g.legal())
        half = 0 if (g.board[m.frm][1] == "p" or m.kind != "move") else half + 1
        full += g.turn == "b"
        ucis.append(uci(m))
        sans.append(g.do_move(m))
        stats.append(status_of(g))
    fens.append(K.to_fen(g.board, g.turn, g.ep, half, full))
    return g, fens, ucis, sans, stats


def main():
    rng = random.Random(SEED)
    out = []
    fens = []
    for p in json.load(open(os.path.join(PKG, "kramnikchess", "puzzles.json"))):
        fens.append(("puzzle:%s" % p["id"], p["fen"]))
    for L in lessons.LESSONS:
        for i, ex in enumerate(L.exercises):
            fens.append(("lesson:%s:%d" % (L.key, i), ex.fen))
    fens.append(("start", K.START))
    for name, f in [("kiwipete", "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w - - 0 1"),
                    ("rook-endgame", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"),
                    ("promotions", "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1"),
                    ("en-passant", "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w - f6 0 3"),
                    ("pins", "r6r/1b2k1bq/8/8/7B/8/8/R3K2R b - - 3 2")]:
        fens.append((name, f))
    for s, f in fens:
        out.append(pos_record(s, f))
    games = []
    mid = []
    for gi in range(2000):
        g, pf, ucis, sans, stats = playout(rng)
        pgn = g.pgn("W", "B", "site")
        body = pgn.split("\n\n", 1)[1]
        g2, stop = G.load_pgn(pgn)
        rec = {"t": "game", "id": gi, "ucis": ucis, "sans": sans, "stats": stats, "fens": pf,
               "result": g.result_str(), "movetext": body,
               "pgn_final_fen": K.to_fen(g2.board, g2.turn, g2.ep, 0, 1),
               "pgn_stop": stop, "pgn_status": status_of(g2), "pgn_len": len(g2.history)}
        if gi % 40 == 0 and " " in body:
            head, tail = body.rsplit(" ", 1)
            bad = pgn.split("\n\n", 1)[0] + "\n\n" + head + " Zz9 " + tail
            g3, stop3 = G.load_pgn(bad)
            rec["bad_pgn"] = bad
            rec["bad_stop"] = stop3
            rec["bad_len"] = len(g3.history)
        games.append(rec)
        n = len(pf)
        for k in sorted({rng.randrange(n), rng.randrange(n)}):
            mid.append(("play:%d:%d" % (gi, k), pf[k]))
        if g.over:
            mid.append(("final:%d" % gi, pf[-1]))
    for s, f in mid:
        out.append(pos_record(s, f))
    out.extend(games)
    P = [(s, f) for s, f in fens if s in ("start", "kiwipete", "rook-endgame", "promotions", "en-passant", "pins")]
    P += [fens[i] for i in range(0, 172, 29)][:6]
    P += [mid[i] for i in range(7, len(mid), max(1, len(mid) // 8))][:8]
    for s, f in P:
        b, turn, ep, _, _ = K.from_fen(f)
        counts = []
        for d in range(1, 5):
            t0 = time.time()
            counts.append(perft(b, turn, ep, d))
            if d >= 2 and (counts[-1] > 300000 or time.time() - t0 > 40):
                break
            if d == 3 and counts[-1] > 40000:
                break
        out.append({"t": "perft", "src": s, "fen": f, "counts": counts})
    with open(OUT, "w") as fh:
        for r in out:
            fh.write(json.dumps(r, separators=(",", ":")) + "\n")
    print("wrote", OUT, len(out), "records;", sum(1 for r in out if r["t"] == "pos"), "positions;",
          sum(len(r["moves"]) for r in out if r["t"] == "pos"), "moves;", len(games), "games")


main()
