# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import gzip
import json
import random
import types

from common import *
import katrain.core.shapes as shapes_mod
from katrain.core.ai import game_report
from dump_ai import NODES, RESP, perturb

gzip.time = types.SimpleNamespace(time=lambda: 0)
shapes_mod.node_shape_name = lambda node: None

THRESHOLDS = [[12, 6, 3, 1.5, 0.5, 0], [10.0, 5.0, 2.0, 1.0, 0.5, 0.0], [8, 4, 1, 0]]
DEPTH_FILTERS = [None, (0, 0.3), (0.02, 0.5), (0.0, 0.1)]
TRAINERS = [
    {"save_feedback": [True, True, True, True, False, False], "eval_thresholds": [12, 6, 3, 1.5, 0.5, 0], "save_analysis": False, "save_marks": False, "show": {"B": True, "W": True}},
    {"save_feedback": [True, True, True, True, False, False], "eval_thresholds": [12, 6, 3, 1.5, 0.5, 0], "save_analysis": True, "save_marks": False, "show": {"B": True, "W": True}},
    {"save_feedback": [True] * 6, "eval_thresholds": [12, 6, 3, 1.5, 0.5, 0], "save_analysis": True, "save_marks": True, "show": {"B": True, "W": True}},
    {"save_feedback": [False, False, True, True, True, True], "eval_thresholds": [10.0, 5.0, 2.0, 1.0, 0.5, 0.0], "save_analysis": False, "save_marks": True, "show": {"B": True, "W": False}},
    {"save_feedback": [True, True, True, True, True, True], "eval_thresholds": [12, 6, 3, 1.5, 0.5, 0], "save_analysis": True, "save_marks": False, "show": {"B": False, "W": True}},
]


def games_with_analysis():
    out = []
    for rf in sorted(glob.glob(os.path.join(RESP, "rec_*.jsonl"))):
        events = [json.loads(l) for l in open(rf)]
        names = []
        for e in events:
            if e["f"] not in names:
                names.append(e["f"])
        for name in names:
            root = load(os.path.join(CORPUS, name))
            g = new_base_game(root)
            nodes = root.nodes_in_tree[:NODES]
            for e in events:
                if e["f"] != name:
                    continue
                n = nodes[e["node"]]
                refine = Move.from_gtp(e["refine"], player=n.next_player) if e["refine"] else None
                n.set_analysis(json.loads(e["resp"]), refine, e["alt"], e["roi"], e["partial"])
            out.append((name, root, g, nodes))
    return out


def report_text(game, th, df):
    sum_stats, hist, ptl = game_report(game, th, depth_filter=df)
    return json.dumps([sum_stats, hist, ptl])


def main():
    rows = []
    games = games_with_analysis()
    for path in corpus_files():
        if "kt_prop" not in path:
            continue
        name = corpus_name(path)
        root = load(path)
        g = new_base_game(root)
        nodes = root.nodes_in_tree
        for n in nodes:
            n.load_analysis()
        games.append((name, root, g, nodes))
    for gi, (name, root, game, nodes) in enumerate(games):
        analysed = [n for n in nodes if n.analysis_exists]
        for variant in range(4):
            r = random.Random(gi * 100 + variant)
            saved = [(n, n.analysis, n.note, n.taken_back) for n in nodes]
            import copy

            for n in nodes:
                n.analysis = copy.deepcopy(n.analysis)
            if variant:
                for n in nodes:
                    if n.analysis_exists and n.analysis["moves"]:
                        perturb(n.analysis, 3, r)
                    if r.random() < 0.12:
                        n.note = f"note {variant} ] \\ x\n"
                if len(nodes) > 5 and variant == 3:
                    nodes[3].taken_back = True
            for ci in range(3):
                cur = nodes[min(len(nodes) - 1, [0, 12, 39][ci])]
                game.current_node = cur
                for ti, th in enumerate(THRESHOLDS):
                    for di, df in enumerate(DEPTH_FILTERS):
                        if (ti + di + ci + variant) % 3:
                            continue
                        rows.append({"t": "rep", "g": name, "v": variant, "cur": ci, "th": ti, "df": di, "r": report_text(game, th, df)})
            for ti, tr in enumerate(TRAINERS):
                text = root.sgf(
                    save_comments_player=tr["show"],
                    save_comments_class=tr["save_feedback"],
                    eval_thresholds=tr["eval_thresholds"],
                    save_analysis=tr["save_analysis"],
                    save_marks=tr["save_marks"],
                )
                row = {"t": "sgf", "g": name, "v": variant, "tr": ti, "h": fnv1a(text), "len": len(text), "kt": text.count("KT[")}
                if variant == 1 and ti in (2, 3) and gi % 4 == 0:
                    row["text"] = text
                rows.append(row)
                if tr["save_analysis"] and variant in (0, 1):
                    root2 = KaTrainSGF.parse_sgf(text)
                    g2 = new_base_game(root2)
                    n2 = root2.nodes_in_tree
                    for n in n2:
                        n.load_analysis()
                    g2.current_node = n2[min(len(n2) - 1, 12)]
                    rows.append({"t": "rt", "g": name, "v": variant, "tr": ti, "r": report_text(g2, THRESHOLDS[0], None), "an": sum(1 for n in n2 if n.analysis_exists)})
            for n, a, note, tb in saved:
                n.analysis, n.note, n.taken_back = a, note, tb
    write_jsonl("report.jsonl", rows)
    print({t: sum(1 for r in rows if r["t"] == t) for t in ("rep", "sgf", "rt")})


if __name__ == "__main__":
    main()
