# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from common import *


def tree(root):
    nodes = root.nodes_in_tree
    ix = {id(n): i for i, n in enumerate(nodes)}
    return [
        {
            "p": ix[id(n.parent)] if n.parent is not None else -1,
            "props": [[k, [str(v) for v in vs]] for k, vs in n.properties.items()],
            "note": n.note,
            "tb": n.taken_back,
            "kt": n.analysis_from_sgf,
        }
        for n in nodes
    ]


def main():
    rows = []
    for p in corpus_files():
        r = {"f": corpus_name(p)}
        try:
            root = load(p)
        except Exception as e:
            r["err"] = "parse"
            r["msg"] = type(e).__name__
            rows.append(r)
            continue
        r["tree"] = tree(root)
        try:
            r["sgf"] = root.sgf()
            r["err"] = None
        except Exception as e:
            r["err"] = "write"
            r["msg"] = type(e).__name__
        rows.append(r)
    write_jsonl("sgf.jsonl", rows)
    print("parse errors:", sum(1 for r in rows if r.get("err") == "parse"), "write errors:", sum(1 for r in rows if r.get("err") == "write"))


if __name__ == "__main__":
    main()
