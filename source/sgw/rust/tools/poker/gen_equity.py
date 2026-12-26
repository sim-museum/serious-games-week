#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, random, struct, sys

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REPO = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, REPO)
os.chdir("/tmp")
import builtins
import eval7
import pokerIQ as pk

N = 5000


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def cs(cards):
    return "".join(str(c) for c in cards)


def main(out_path):
    gen = random.Random(20261130)
    out = open(out_path, "w")
    real_print = builtins.print
    builtins.print = lambda *a, **k: None
    try:
        for kind in "hpm":
            for q in range(N):
                deck = [eval7.Card(r + s) for r in "23456789TJQKA" for s in "cdhs"]
                gen.shuffle(deck)
                nboard = gen.choice([0, 0, 3, 3, 4, 5])
                it = gen.choice([1, 2, 5, 17, 40, 60, 100, 150])
                seed = 1000 * (ord(kind) - 96) + q
                rec = {"k": kind, "seed": seed, "it": it}
                if kind == "h":
                    nopp = gen.randint(1, 5)
                    hero, board = deck[:2], deck[2:2 + nboard]
                    rec.update(hero=cs(hero), board=cs(board), n=nopp)
                    random.seed(seed)
                    eq = pk.calc_equity_hidden(hero, [str(c) for c in board], iterations=it, num_opponents=nopp)
                    res = [bits(eq)]
                elif kind == "p":
                    nv = gen.randint(1, 5)
                    hero = deck[:2]
                    vil = [deck[2 + 2 * i:4 + 2 * i] for i in range(nv)]
                    board = deck[2 + 2 * nv:2 + 2 * nv + nboard]
                    rec.update(hero=cs(hero), vil=[cs(v) for v in vil], board=cs(board))
                    random.seed(seed)
                    eq = pk.calc_equity_perfect(hero, vil, [str(c) for c in board], iterations=it)
                    res = [bits(eq)]
                else:
                    nh = gen.randint(2, 6)
                    hands = [deck[2 * i:2 * i + 2] for i in range(nh)]
                    board = deck[2 * nh:2 * nh + nboard]
                    rec.update(hands=[cs(h) for h in hands], board=cs(board))
                    random.seed(seed)
                    d = pk.calc_multiway_equity(list(enumerate(hands)), [str(c) for c in board], iterations=it)
                    res = [bits(d[i]) for i in range(nh)]
                rec["eq"] = res
                rec["nx"] = bits(random.random())
                out.write(json.dumps(rec, separators=(",", ":")) + "\n")
    finally:
        builtins.print = real_print
        out.close()


if __name__ == "__main__":
    main(os.path.abspath(sys.argv[1]))
