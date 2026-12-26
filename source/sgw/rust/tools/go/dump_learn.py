# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import os

from common import *
from katrain.core import learn

TEXTS = [
    "Plain text.  \n",
    "See: http://senseis.xmp.net/?BentFourInTheCorner for more",
    "(see http://senseis.xmp.net/?Seki) and more text",
    "http://senseis.xmp.net/?UnknownPage tail",
    "a https://senseis.xmp.net/?MannenKo b http://senseis.xmp.net/?LGroup)  ",
    "Source: https://gogameguru.com/go-problems/easy-1/ \t\n",
    "Unicode éè http://senseis.xmp.net/?TenThousandYearKo 　",
    "See  :   http://senseis.xmp.net/?GoProblemsOnTheInternet",
]


def synth(node, variant):
    kid = next((c.move for c in node.children if c.move is not None), None)
    if kid is None:
        return False
    sign = 1 if node.next_player == "B" else -1
    g = kid.gtp()
    other = "Q16" if g != "Q16" else "D4"
    root = {"scoreLead": 0.0, "winrate": 0.5, "visits": 10}

    def mv(m, order, lost):
        return {"move": m, "order": order, "visits": 10, "scoreLead": -sign * lost, "winrate": 0.5, "pv": [m, "C3", "D3", "E3", "F3", "G3", "H3"]}

    if variant == "agree":
        moves = [mv(g, 0, 0.0), mv(other, 1, 1.0)]
    elif variant == "lost":
        moves = [mv(other, 0, 0.0), mv(g, 1, 3.25)]
    elif variant == "close":
        moves = [mv(other, 0, 0.0), mv(g, 1, 0.25)]
    elif variant == "unread":
        moves = [mv(other, 0, 0.0)]
    else:
        moves = [mv("pass", 0, 0.0), mv(g, 1, 2.0)]
    node.analysis = {"moves": {m["move"]: m for m in moves}, "root": root, "ownership": None, "policy": None, "completed": True}
    return True


def main():
    rows = []
    for t in TEXTS:
        rows.append({"t": "local", "text": t, "out": learn.local_comment(t)})
    ld = learn.LEARN_DIR
    sets = {}
    if os.path.isdir(os.path.join(ld, "problems")):
        for sid, _ in learn.PROBLEM_SETS:
            sets[sid] = [os.path.basename(f) for f in learn.problem_files(sid)]
    rows.append({"t": "files", "sets": sets, "learn_dir": ld})
    for p in sorted(glob.glob(os.path.join(CORPUS, "repo", "katrain_learn_*.sgf"))):
        name = corpus_name(p)
        try:
            tree = learn.problem_tree(p, with_solution=False)
            full = learn.problem_tree(p, with_solution=True)
        except Exception as e:
            rows.append({"t": "tree", "f": name, "err": True})
            continue
        r = {"t": "tree", "f": name, "note": tree.note, "pl": tree.get_property("PL"), "kids": len(tree.children),
             "side": learn.side_to_move_text(tree), "notes": [n.note for n in full.nodes_in_tree],
             "props": json.dumps({k: v for k, v in tree.properties.items()}, ensure_ascii=False)}
        rows.append(r)
        for i, n in enumerate(full.nodes_in_tree[:12]):
            for variant in ("agree", "lost", "close", "unread", "pass"):
                if synth(n, variant):
                    rows.append({"t": "note", "f": name, "n": i, "v": variant, "out": learn.lesson_note(n)})
            n.clear_analysis()
            rows.append({"t": "note", "f": name, "n": i, "v": "none", "out": learn.lesson_note(n)})
    write_jsonl("learn.jsonl", rows)


if __name__ == "__main__":
    main()
