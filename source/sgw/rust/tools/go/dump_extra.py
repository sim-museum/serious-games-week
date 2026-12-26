# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from types import SimpleNamespace

from common import *
from dump_query import FE
from katrain.core.game import Game

VARIANTS = ["none", "full", "nopolicy", "incomplete", "emptymoves"]
MODES = ["sweep", "equalize", "alternative", "local", "extra"]
NODES_PER_GAME = 3


class Lcg:
    def __init__(self, seed):
        self.s = seed & 0x7FFFFFFF

    def next(self):
        self.s = (self.s * 1103515245 + 12345) & 0x7FFFFFFF
        return self.s / 2147483648.0


def synth(node, variant, seed, sx, sy, occupied):
    node.clear_analysis()
    node.analysis_visits_requested = (seed * 37) % 300
    if variant == "none":
        return
    r = Lcg(seed)
    policy = []
    for k in range(sx * sy):
        ry, x = divmod(k, sx)
        y = sy - 1 - ry
        policy.append(-1.0 if (x, y) in occupied else int(r.next() * 20) / 1000.0)
    policy.append(int(r.next() * 20) / 1000.0)
    moves = {}
    if variant != "emptymoves":
        for _ in range(6):
            x = int(r.next() * sx)
            y = int(r.next() * sy)
            g = Move((x, y)).gtp()
            v = int(r.next() * 60)
            if g not in moves:
                moves[g] = {"move": g, "visits": v}
    node.analysis = {
        "moves": moves,
        "root": {"visits": 100, "scoreLead": 0.5, "winrate": 0.5},
        "ownership": None,
        "policy": None if variant == "nopolicy" else policy,
        "completed": variant != "incomplete",
    }


def run(g, node, eng, mode, status):
    eng.sent = []
    eng.counter = 0
    status.clear()
    stub = SimpleNamespace(
        stones=g.stones, current_node=node, engines={"B": eng, "W": eng}, board_size=g.board_size,
        root=g.root, region_of_interest=None,
        katrain=SimpleNamespace(
            pondering=False, config=lambda *a, **k: None,
            controls=SimpleNamespace(set_status=lambda text, *a, **k: status.append(text)),
        ),
    )
    Game.analyze_extra(stub, mode)
    texts = [eng.wire(q) for q in eng.sent]
    return {"q": len(texts), "h": fnv1a("\n".join(texts)), "s": status[0] if status else None}


def main():
    eng = FE()
    eng.config["max_visits"] = 500
    status = []
    rows = []
    total = 0
    for p in corpus_files():
        name = corpus_name(p)
        try:
            root = load(p)
            had_ab = "AB" in root.properties
            g = new_base_game(root)
        except Exception:
            continue
        eng.unordered = ("AB" in root.properties and not had_ab) or any(
            ":" in v for n in root.nodes_in_tree for k in ("AB", "AW", "AE") for v in n.get_list_property(k, [])
        )
        nodes = root.nodes_in_tree
        picks = sorted({round(i * (len(nodes) - 1) / (NODES_PER_GAME - 1)) for i in range(NODES_PER_GAME)})
        sx, sy = g.board_size
        for ni in picks:
            node = nodes[ni]
            try:
                g.set_current_node(node)
            except Exception:
                continue
            occupied = {m.coords for m in g.stones}
            for vi, v in enumerate(VARIANTS):
                for mode in MODES:
                    synth(node, v, ni * 7919 + vi, sx, sy, occupied)
                    try:
                        out = run(g, node, eng, mode, status)
                    except Exception as e:
                        out = {"e": type(e).__name__}
                    total += 1
                    rows.append({"f": name, "n": ni, "v": v, "m": mode, "u": eng.unordered, **out})
            node.clear_analysis()
    write_jsonl("extra.jsonl", rows)
    print("cases:", total, "errors:", sum(1 for r in rows if "e" in r))


if __name__ == "__main__":
    main()
