# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import os

from common import *
from katrain.core.shapes import node_shape_name

RESP = os.path.join(HERE, "responses")
NODES = 40


def main():
    rows = []
    for p in corpus_files():
        name = corpus_name(p)
        try:
            root = load(p)
            new_base_game(root)
        except Exception:
            rows.append({"t": "names", "f": name, "err": True})
            continue
        def shape(n):
            try:
                return node_shape_name(n)
            except Exception:
                return "EXC"

        rows.append({"t": "names", "f": name, "names": [shape(n) for n in root.nodes_in_tree]})
    for rf in sorted(glob.glob(os.path.join(RESP, "rec_*.jsonl"))):
        events = [json.loads(l) for l in open(rf)]
        games = []
        for e in events:
            if e["f"] not in games:
                games.append(e["f"])
        for name in games:
            root = load(os.path.join(CORPUS, name))
            new_base_game(root)
            nodes = root.nodes_in_tree[:NODES]
            for e in events:
                if e["f"] != name:
                    continue
                n = nodes[e["node"]]
                refine = Move.from_gtp(e["refine"], player=n.next_player) if e["refine"] else None
                n.set_analysis(json.loads(e["resp"]), refine, e["alt"], e["roi"], e["partial"])
            for i, n in enumerate(nodes):
                rows.append({"t": "comment", "f": name, "n": i, "c_def": n.comment(), "c_det": n.comment(details=True, interactive=False),
                             "c_teach": n.comment(teach=True), "c_sgf": n.comment(sgf=True, interactive=False)})
    write_jsonl("shapes.jsonl", rows)


if __name__ == "__main__":
    main()
