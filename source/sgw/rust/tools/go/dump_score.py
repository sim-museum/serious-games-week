# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from collections import Counter

from common import *


class Lcg:
    def __init__(self, seed):
        self.s = seed & 0x7FFFFFFF

    def next(self):
        self.s = (self.s * 1103515245 + 12345) & 0x7FFFFFFF
        return self.s / 2147483648.0


def make_ownership(rng, n):
    out = []
    for _ in range(n):
        r = rng.next()
        v = rng.next() * 2.0 - 1.0
        if r < 0.95:
            out.append(0.95 if v >= 0 else -0.95)
        elif r < 0.985:
            out.append(0.0)
        else:
            out.append(v)
    return out


def analysis(rng, n, with_own, with_score):
    own = make_ownership(rng, n) if with_own else None
    score = (int(rng.next() * 61) - 30) / 2.0 if with_score else None
    return own, score


def set_analysis(node, own, score):
    node.analysis = {"moves": {}, "root": None if score is None else {"scoreLead": score}, "ownership": own, "policy": None, "completed": True}


def main():
    rows = []
    files = [p for p in corpus_files() if "/synth/" in p][:80] + [p for p in corpus_files() if "/edge/" in p][:30]
    for fi, p in enumerate(files):
        try:
            root = load(p)
            g = new_base_game(root)
        except Exception:
            continue
        sx, sy = g.board_size
        n = sx * sy
        for i, node in enumerate(root.nodes_in_tree):
            rng = Lcg(fi * 100003 + i)
            mode = int(rng.next() * 8)
            own_c, sc_c = analysis(rng, n, mode != 0, mode != 2 and mode != 3)
            own_p, sc_p = analysis(rng, n, mode != 1, True)
            try:
                g.set_current_node(node)
            except Exception:
                continue
            set_analysis(node, own_c, sc_c)
            if node.parent:
                set_analysis(node.parent, own_p, sc_p)
            try:
                res = g.manual_score
            except Exception as e:
                res = "EXC:" + type(e).__name__
            rows.append({"f": corpus_name(p), "fi": fi, "i": i, "m": mode, "s": res})
    write_jsonl("score.jsonl", rows)
    print(Counter("none" if r["s"] is None else ("q" if r["s"].endswith("?") else "exc" if r["s"].startswith("EXC") else "own") for r in rows))


if __name__ == "__main__":
    main()
