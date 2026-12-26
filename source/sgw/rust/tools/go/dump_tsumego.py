# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from common import *
from katrain.core.tsumego_frame import katrain_sgf_from_ijs, tsumego_frame, tsumego_frame_from_katrain_game

SETTINGS = [(True, False, 5), (False, True, 3), (True, True, 7)]


def main():
    rows = []
    wrapped = 0
    for fi, p in enumerate(corpus_files()):
        name = corpus_name(p)
        try:
            root = load(p)
            g = new_base_game(root)
        except Exception:
            continue
        main_line = [root]
        while main_line[-1].children:
            main_line.append(main_line[-1].children[0])
        for k in sorted({0, len(main_line) // 2, len(main_line) - 1}):
            node = main_line[k]
            try:
                g.set_current_node(node)
            except Exception:
                continue
            bw = [[g.chains[c][0].player if c >= 0 else "-" for c in line] for line in g.board]
            ni = root.nodes_in_tree.index(node)
            for btp, ko, margin in SETTINGS:
                blacks, whites, region = tsumego_frame(bw, 6.5, btp, ko, margin)
                isize, jsize = len(bw), len(bw[0])
                row = {"f": name, "n": ni, "btp": btp, "ko": ko, "margin": margin,
                       "blacks": fnv1a(json.dumps(blacks)), "whites": fnv1a(json.dumps(whites)), "nb": len(blacks), "nw": len(whites),
                       "region": json.dumps(region), "sgf_b": katrain_sgf_from_ijs(blacks, isize, jsize, "B")[:6]}
                rows.append(row)
            if fi % 10 == 0:
                played, region = tsumego_frame_from_katrain_game(g, 6.5, True, False, 5)
                rows.append({"f": name, "n": ni, "wrapped": True, "ab": played.properties.get("AB"), "aw": played.properties.get("AW"),
                             "region": json.dumps(region)})
                node.children.remove(played)
                wrapped += 1
    write_jsonl("tsumego.jsonl", rows)
    print("wrapped", wrapped)


if __name__ == "__main__":
    main()
