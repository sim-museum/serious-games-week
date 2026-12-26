# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import math
import os
import sys

from common import *
import katrain.core.go_insight as gi
from katrain.core.go_story import position_insight

sys.path.insert(0, os.path.join(os.path.dirname(KATRAIN), "katrain-fork", "tests"))
RESP = os.path.join(HERE, "responses")


def pl(p):
    return None if p is None else list(p)


def ser_insight(ins):
    return {"summary": ins.summary, "ideas": [{"title": i.title, "text": i.text, "concepts": i.concepts,
                                               "points": [[p[0], p[1], v] for p, v in i.points.items()]} for i in ins.ideas]}


def ser_played(m):
    return {"number": m.number, "player": m.player, "coords": pl(m.coords), "shape": m.shape, "lost": m.lost, "best": pl(m.best)}


class LCG:
    def __init__(self, seed):
        self.x = seed & 0x7FFFFFFF

    def next(self):
        self.x = (self.x * 1103515245 + 12345) & 0x7FFFFFFF
        return self.x / 2147483648.0


def fl3(v):
    return math.floor(v * 1000) / 1000.0


def synth_analysis(node, seed, w, h):
    r = LCG(seed)
    score = fl3((r.next() - 0.5) * 40)
    wr = fl3(r.next())
    own = []
    for _ in range(w * h):
        v = r.next() * 2 - 1
        v = math.copysign(min(1.0, abs(v) * 1.6), v)
        own.append(fl3(v))
    moves = {}
    for order in range(2):
        x, y = int(r.next() * w), int(r.next() * h)
        g = Move((x, y)).gtp()
        moves[g] = {"move": g, "order": order, "visits": 50 - order, "scoreLead": fl3(score + (r.next() - 0.5) * 3),
                    "winrate": fl3(r.next()), "pv": [g]}
    node.analysis = {"moves": moves, "root": {"scoreLead": score, "winrate": wr, "visits": 100}, "ownership": own,
                     "policy": None, "completed": True}


class PI:
    def __init__(self, human):
        self.human = human


class KT:
    def __init__(self, game, human_b, human_w, learn_start=None):
        self.game = game
        self.players_info = {"B": PI(human_b), "W": PI(human_w)}
        self.learn_start = learn_start


def fixtures():
    import test_go_insight as T

    calls = []
    orig = gi.analyse

    def rec(*a, **k):
        r = orig(*a, **k)
        calls.append((a, k, r))
        return r

    gi.analyse = rec
    for nm in sorted(dir(T)):
        if nm.startswith("test_"):
            try:
                getattr(T, nm)()
            except Exception:
                pass
    gi.analyse = orig
    rows = []
    for i, (a, k, r) in enumerate(calls):
        stones, size, to_play = a[0], a[1], a[2]
        kw = dict(k)
        hist = [ser_played(m) for m in (kw.pop("history", None) or [])]
        own = kw.pop("ownership", None)
        row = {"t": "fixture", "i": i, "stones": [[p[0], p[1], c] for p, c in stones.items()], "size": list(size), "to_play": to_play,
               "ownership": own, "history": hist, "out": ser_insight(r)}
        for key in ("score", "last", "last_player", "last_shape", "captured", "move_number", "komi", "perspective", "problem"):
            if key in kw:
                v = kw.pop(key)
                row[key] = [list(p) for p in v] if key == "captured" else (pl(v) if key == "last" else v)
        row["extra"] = sorted(kw)
        rows.append(row)
    return rows


def main():
    rows = fixtures()
    print(len(rows), "fixture calls")
    recorded = {}
    for rf in sorted(glob.glob(os.path.join(RESP, "rec_*.jsonl"))):
        for l in open(rf):
            e = json.loads(l)
            recorded.setdefault(e["f"], []).append(e)
    for fi, p in enumerate(corpus_files()):
        name = corpus_name(p)
        try:
            root = load(p)
            g = new_base_game(root)
        except Exception:
            continue
        nodes = root.nodes_in_tree
        h = []
        for n in nodes[:60]:
            try:
                g.set_current_node(n)
                h.append(fnv1a(";".join(f"{m.player}{m.coords[0]},{m.coords[1]}" for m in g.stones)))
            except Exception:
                h.append("EXC")
        rows.append({"t": "stones", "f": name, "h": h})
        main_line = [root]
        while main_line[-1].children:
            main_line.append(main_line[-1].children[0])
        picks = sorted({len(main_line) // 2, len(main_line) - 1})
        w, hh = g.board_size
        is_problem = "problems_" in name
        for k in picks:
            node = main_line[k]
            ni = nodes.index(node)
            try:
                g.set_current_node(node)
            except Exception:
                continue
            for mode, hb, hw in (("stones", True, False), ("both", True, True)):
                try:
                    ins = position_insight(KT(g, hb, hw), use_engine=False)
                    rows.append({"t": "pos", "f": name, "n": ni, "mode": mode, "out": ser_insight(ins)})
                except Exception as e:
                    rows.append({"t": "pos", "f": name, "n": ni, "mode": mode, "exc": type(e).__name__})
            if is_problem:
                xs = [m.coords[0] for n in main_line[:1] for m in n.placements if m.coords]
                ys = [m.coords[1] for n in main_line[:1] for m in n.placements if m.coords]
                if xs:
                    root.problem_region = (max(0, min(xs) - 2), min(w - 1, max(xs) + 2), max(0, min(ys) - 2), min(hh - 1, max(ys) + 2))
                    try:
                        ins = position_insight(KT(g, True, False, learn_start=root), use_engine=False)
                        rows.append({"t": "pos", "f": name, "n": ni, "mode": "problem", "out": ser_insight(ins)})
                    except Exception as e:
                        rows.append({"t": "pos", "f": name, "n": ni, "mode": "problem", "exc": type(e).__name__})
                    del root.problem_region
            if fi % 3 == 0:
                path = node.nodes_from_root
                for pn in path:
                    synth_analysis(pn, 1000 * fi + nodes.index(pn) + 7, w, hh)
                try:
                    ins = position_insight(KT(g, True, False), use_engine=True)
                    rows.append({"t": "pos", "f": name, "n": ni, "mode": "synth", "out": ser_insight(ins)})
                except Exception as e:
                    rows.append({"t": "pos", "f": name, "n": ni, "mode": "synth", "exc": type(e).__name__})
                for pn in path:
                    pn.clear_analysis()
    for name, evs in recorded.items():
        root = load(os.path.join(CORPUS, name))
        g = new_base_game(root)
        nodes = root.nodes_in_tree[:40]
        for e in evs:
            n = nodes[e["node"]]
            refine = Move.from_gtp(e["refine"], player=n.next_player) if e["refine"] else None
            n.set_analysis(json.loads(e["resp"]), refine, e["alt"], e["roi"], e["partial"])
        for i, n in enumerate(nodes):
            g.set_current_node(n)
            try:
                ins = position_insight(KT(g, True, False), use_engine=True)
                rows.append({"t": "pos", "f": name, "n": i, "mode": "real", "out": ser_insight(ins)})
            except Exception as ex:
                rows.append({"t": "pos", "f": name, "n": i, "mode": "real", "exc": type(ex).__name__})
    write_jsonl("insight.jsonl", rows)


if __name__ == "__main__":
    main()
