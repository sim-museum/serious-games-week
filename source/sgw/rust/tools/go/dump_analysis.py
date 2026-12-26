# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import base64
import gzip
import glob
import json
import os
import types

from common import *
import katrain.core.shapes as shapes_mod
from katrain.core.game_node import analysis_dumps

gzip.time = types.SimpleNamespace(time=lambda: 0)
shapes_mod.node_shape_name = lambda node: None

NODES = 40
RESP = os.path.join(HERE, "responses")


def jd(x):
    return json.dumps(x)


def ana_text(n):
    a = n.analysis
    return jd([a["moves"], a["root"], a["ownership"], a["policy"], a["completed"]])


def main():
    rows = []
    for rf in sorted(glob.glob(os.path.join(RESP, "rec_*.jsonl"))):
        events = [json.loads(l) for l in open(rf)]
        games = []
        for e in events:
            if e["f"] not in games:
                games.append(e["f"])
        for name in games:
            root = load(os.path.join(CORPUS, name))
            g = new_base_game(root)
            nodes = root.nodes_in_tree[:NODES]
            hashes = []
            for e in events:
                if e["f"] != name:
                    continue
                n = nodes[e["node"]]
                refine = Move.from_gtp(e["refine"], player=n.next_player) if e["refine"] else None
                n.set_analysis(json.loads(e["resp"]), refine, e["alt"], e["roi"], e["partial"])
                hashes.append(fnv1a(ana_text(n)))
            rows.append({"t": "ev", "f": name, "h": hashes})
            for i, n in enumerate(nodes):
                r = {"t": "node", "f": name, "n": i, "exists": n.analysis_exists, "complete": n.analysis_complete}
                r["ana"] = fnv1a(ana_text(n))
                r["visits"] = n.root_visits
                r["req"] = n.analysis_visits_requested
                cands = n.candidate_moves
                r["cand"] = fnv1a(jd(cands))
                r["cand_n"] = len(cands)
                r["cand0"] = jd(cands[0]) if cands else None
                pr = n.policy_ranking
                r["pol"] = None if pr is None else fnv1a(jd([[float(p), m.gtp()] for p, m in pr]))
                r["pol3"] = None if pr is None else jd([[float(p), m.gtp()] for p, m in pr[:3]])
                r["pl"] = jd(n.points_lost)
                r["ppl"] = jd(n.parent_realized_points_lost)
                r["score"] = jd(n.score)
                r["wr"] = jd(n.winrate)
                r["fscore"] = n.format_score()
                r["fwr"] = n.format_winrate()
                rank, prob, ranking = n.move_policy_stats()
                r["mps"] = jd([rank, prob, len(ranking)])
                r["c_sgf"] = n.comment(sgf=True, interactive=False)
                r["c_det"] = n.comment(details=True, interactive=False)
                r["c_teach"] = n.comment(teach=True)
                r["c_def"] = n.comment()
                if n.analysis_exists:
                    kt = analysis_dumps(n.analysis)
                    r["kt"] = [fnv1a(x) for x in kt]
                    r["kt_len"] = [len(x) for x in kt]
                    before = ana_text(n)
                    n.analysis_from_sgf = kt
                    saved = n.analysis
                    n.clear_analysis()
                    ok = n.load_analysis()
                    r["kt_load"] = [ok, fnv1a(jd([n.analysis["moves"], n.analysis["root"], n.analysis["ownership"], n.analysis["policy"], n.analysis["completed"]]))]
                    n.analysis = saved
                    assert ana_text(n) == before
                rows.append(r)
    write_jsonl("analysis.jsonl", rows)


if __name__ == "__main__":
    main()
