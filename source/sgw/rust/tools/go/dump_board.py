# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from common import *


def main():
    rows = []
    for p in corpus_files():
        r = {"f": corpus_name(p)}
        try:
            root = load(p)
            g = new_base_game(root)
        except Exception as e:
            r["err"] = type(e).__name__
            rows.append(r)
            continue
        r["err"] = None
        r["ab"] = sorted(root.get_list_property("AB", []))
        r["ru"] = root.get_property("RU")
        nodes = []
        for i, node in enumerate(root.nodes_in_tree):
            n = {"i": i}
            try:
                g.set_current_node(node)
                n["d"] = node.depth
                n["np"] = node.next_player
                n["pl"] = node.player
                n["ip"] = bool(node.is_pass)
                n["h"] = state_hash(g)
                pc = g.prisoner_count
                n["pc"] = [pc["B"], pc["W"]]
            except Exception as e:
                n["err"] = type(e).__name__
            nodes.append(n)
        r["nodes"] = nodes
        rows.append(r)
    write_jsonl("board.jsonl", rows)
    print("nodes:", sum(len(r.get("nodes", [])) for r in rows), "node errors:", sum(1 for r in rows for n in r.get("nodes", []) if "err" in n))


if __name__ == "__main__":
    main()
