#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Differential check of the Rust session lessons (biq_ui::lessons) against `backend/session_lessons.py`, no window.

  venv/bin/python rust/tools/diff_lessons.py gen   N SEED SESSIONS.json   N random sessions (3-7 boards, open and closed room, a human seat)
  venv/bin/python rust/tools/diff_lessons.py check SESSIONS.json RUST.json
  venv/bin/python rust/tools/diff_lessons.py run   N SEED WORKDIR          gen, run `lessons_dump` (built already), check

A session board: a random deal, the open room's random auction and the cards played (tools/diff_analysis.make_position), the closed room
a random other contract on the same deal. The runs go to the Rust side through `BenBoardRun.to_dict` (the same json the network carries).
"""
import json
import os
import random
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_analysis as da

ROOT = da.ROOT


def gen(n, seed, path):
    da._setup_qt()
    from backend.models import (BenBoardRun, BenTable, BenTeamsMatch, Contract, Seat, Suit, Vulnerability, Hand)
    from backend import session_lessons as sl
    rng = random.Random(seed)
    res = []
    for si in range(n):
        match = BenTeamsMatch(match_id=f"m{si}")
        boards = []
        for bi in range(rng.randrange(3, 8)):
            pos, board, contract, decl, dummy, vis = da.make_position(rng, si * 100 + bi)
            bn = bi + 1
            hands0 = {s: Hand.from_pbn(pos["hands"][s.to_char()]) for s in Seat}
            vul = Vulnerability[pos["vul"]]
            tr = [t for t in board.tricks]
            full = len(tr) == 13
            o = BenBoardRun(table=BenTable.OPEN, board_number=bn, pavlicek_id="", original_hands=hands0, auction=list(board.auction),
                            tricks=tr, contract=contract, declarer_tricks=board.declarer_tricks, played=rng.random() < 0.9 or full,
                            vulnerability=vul if rng.random() < 0.7 else None)
            cc = None
            if rng.random() > 0.1:
                cc = Contract(rng.randrange(1, 8), rng.choice(list(Suit)), doubled=rng.random() < 0.1, declarer=Seat(rng.randrange(4)))
            c = BenBoardRun(table=BenTable.CLOSED, board_number=bn, pavlicek_id="", original_hands=hands0, auction=[], tricks=[],
                            contract=cc, played=rng.random() < 0.95, vulnerability=vul)
            if rng.random() < 0.1:
                c = None
            runs = {BenTable.OPEN: o}
            if c is not None:
                runs[BenTable.CLOSED] = c
            match.board_runs[bn] = runs
            boards.append({"board": bn, "open": o.to_dict(), "closed": c.to_dict() if c is not None else None})
        human = rng.choice([[Seat.SOUTH], [Seat.NORTH], [Seat.SOUTH, Seat.NORTH], [Seat.EAST], [Seat.WEST]])
        ref = sl.lessons(match, set(human))
        j = {"contracts": [[x["board"], x["imps"],
                            None if x["open"] is None else [x["open"].level, int(x["open"].suit), x["open"].doubled, x["open"].redoubled, int(x["open"].declarer)],
                            None if x["closed"] is None else [x["closed"].level, int(x["closed"].suit), x["closed"].doubled, x["closed"].redoubled, int(x["closed"].declarer)],
                            x["open_tricks"], x["closed_tricks"], x["open_ns"], x["closed_ns"]] for x in ref["contracts"]],
             "cards": [[x["board"], x["trick"], int(x["seat"]), int(x["card"].suit) * 13 + int(x["card"].rank), x["lost"],
                        [int(c.suit) * 13 + int(c.rank) for c in x["best"]], x["step"]] for x in ref["cards"]]}
        res.append({"boards": boards, "human": [int(s) for s in human], "ref": j})
    with open(path, "w") as f:
        json.dump(res, f)
    print(f"wrote {n} sessions to {path}")


def check(path, rust_path):
    ses = json.load(open(path))
    rust = json.load(open(rust_path))
    bad = nc = nk = 0
    for i, (s, r) in enumerate(zip(ses, rust)):
        nc += len(s["ref"]["contracts"])
        nk += len(s["ref"]["cards"])
        if s["ref"] != r:
            bad += 1
            if bad <= 5:
                print(f"MISMATCH session {i}\n  python: {json.dumps(s['ref'])[:1200]}\n  rust:   {json.dumps(r)[:1200]}")
    print(f"compared {len(ses)} sessions ({nc} contract lessons, {nk} card lessons): {bad} differences")
    return 1 if bad else 0


def run(n, seed, work):
    os.makedirs(work, exist_ok=True)
    sp, rp = os.path.join(work, "sessions.json"), os.path.join(work, "lessons_rust.json")
    gen(n, seed, sp)
    subprocess.check_call([os.path.join(ROOT, "rust", "target", "release", "examples", "lessons_dump"), sp, rp])
    return check(sp, rp)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "gen":
        gen(int(a[1]), int(a[2]), a[3])
    elif a and a[0] == "check":
        sys.exit(check(a[1], a[2]))
    elif a and a[0] == "run":
        sys.exit(run(int(a[1]), int(a[2]), a[3]))
    else:
        print(__doc__)
        sys.exit(2)
