#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import time

sys.dont_write_bytecode = True
ROOT = os.environ.get("KRAMNIK_ROOT", "/home/user/sgw/WED/kramnikChess")
sys.path.insert(0, ROOT)
os.environ.setdefault("SGW_OFF", "1")
from kramnikchess import personalities as P, uci_engine as U, kansas as K, engine as E


def leela_personality(name):
    nodes, rnd = {"L800": (800, 0), "L1": (1, 30), "L0": (0, 0)}[name]
    return P.Personality(name, 2850, "leela test", engine="leela", net="/nets/test.pb.gz", nodes=nodes, randomness=rnd)


def play(eng, plies):
    moves = []
    for i in range(plies):
        if i == 5:
            eng.new_game() if hasattr(eng, "new_game") else None
        if i % 3 == 0:
            u = eng.choose(moves, movetime_ms=500)
        elif i % 3 == 1:
            u = eng.choose(moves, clock={"wtime": 60000 - i * 100, "btime": 59000, "winc": 1000, "binc": 1000})
        else:
            u = eng.choose(moves)
        if u is None:
            break
        moves.append(u)
    return moves


def analysis(plies):
    from PyQt6.QtCore import QCoreApplication
    from kramnikchess import analysis_engine as A, analysis
    analysis.BINARY = os.environ["KRAMNIK_ENGINE"]
    app = QCoreApplication([])
    got = []
    ae = A.AnalysisEngine()
    ae.lines.connect(lambda t, r, d: got.append(["lines", t, r, d]))
    ae.threat.connect(lambda t, u, c: got.append(["threat", t, u, c]))
    ae.graph.connect(lambda p, c: got.append(["graph", p, c]))
    b, turn, ep = E.init_board(), "w", None
    hist, moves = [], []
    for i in range(plies):
        ms = E.legal_moves(b, turn, ep)
        m = ms[(i * 7) % len(ms)]
        hist.append((i, list(b), turn, ep))
        moves.append(K.uci_of(m))
        b, ep, turn = E.apply_move(b, m), E.ep_after(m), E.opp(turn)
    ae.analyse(b, turn, ep, hist[:3])
    t0 = time.time()
    while len(got) < 5 and time.time() - t0 < 30:
        app.processEvents()
        time.sleep(0.01)
    ae.close()
    return {"moves": moves, "got": got}


def main():
    if sys.argv[1] == "names":
        print(json.dumps({n: p.rating for n, p in P.by_name().items()}))
        return
    mode, name, seed, plies = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    if mode == "analysis":
        print(json.dumps(analysis(plies)))
        return
    p = leela_personality(name) if mode == "leela" else P.by_name()[name]
    eng = (U.LeelaEngine if mode == "leela" else U.PersonalityEngine)(p, seed)
    moves = play(eng, plies)
    lk = getattr(eng, "last_kansas", None)
    eng.close()
    print(json.dumps({"moves": moves, "last_kansas": lk}))


main()
