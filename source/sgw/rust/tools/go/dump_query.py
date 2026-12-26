# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from common import *
from katrain.core.constants import PRIORITY_DEFAULT
from katrain.core.engine import KataGoEngine


class FE:
    PONDER_KEY = KataGoEngine.PONDER_KEY

    def __init__(self):
        self.config = {
            "max_visits": 500,
            "fast_visits": 25,
            "max_time": 8.0,
            "wide_root_noise": 0.04,
            "_enable_ownership": True,
        }
        self.override_settings = {"reportAnalysisWinratesAs": "BLACK"}
        self.base_priority = 0
        self.katrain = katrain()
        self.sent = []
        self.counter = 0

    get_rules = staticmethod(KataGoEngine.get_rules)

    def send_query(self, query, callback, error_callback, next_move=None, node=None):
        self.sent.append(query)

    request_analysis = KataGoEngine.request_analysis

    unordered = False

    def wire(self, query):
        if self.unordered:
            query["initialStones"] = sorted(query["initialStones"], key=lambda s: (s[0], s[1]))
        self.counter += 1
        query["id"] = f"QUERY:{self.counter}"
        query.pop(self.PONDER_KEY, False)
        return json.dumps(query)


VARIANTS = ["default", "fast", "region", "refine", "opts", "alt"]
SAMPLE_EVERY = 100


def run_variant(eng, node, v):
    eng.sent = []
    if v == "default":
        node.analyze(eng)
    elif v == "fast":
        node.analyze(eng, analyze_fast=True)
    elif v == "region":
        node.analyze(eng, region_of_interest=[1, 4, 2, 6])
    elif v == "refine":
        node.analyze(eng, refine_move=Move((2, 2), player=node.next_player))
    elif v == "opts":
        eng.request_analysis(
            node, callback=None, visits=77, time_limit=False, ownership=False, include_policy=False,
            report_every=None, priority=5, extra_settings={"maxTime": 3, "extra": [1, 2]}
        )
    elif v == "alt":
        node.analysis["moves"] = {"D4": {}, "pass": {}, "Q16": {}}
        node.analyze(eng, find_alternatives=True)
        node.analysis["moves"] = {}
    if not eng.sent:
        return None
    return eng.wire(eng.sent[0])


def main():
    rows = []
    samples = []
    for fi, p in enumerate(corpus_files()):
        name = corpus_name(p)
        r = {"f": name}
        try:
            root = load(p)
            had_ab = "AB" in root.properties
            g = new_base_game(root)
        except Exception as e:
            r["err"] = type(e).__name__
            rows.append(r)
            continue
        r["err"] = None
        eng = FE()
        eng.unordered = ("AB" in root.properties and not had_ab) or any(
            ":" in v for n in root.nodes_in_tree for k in ("AB", "AW", "AE") for v in n.get_list_property(k, [])
        )
        r["unordered"] = eng.unordered
        qs = {v: [] for v in VARIANTS}
        problem = "/problems/" in name or "problems_" in name
        for i, node in enumerate(root.nodes_in_tree):
            for v in VARIANTS:
                if problem and v not in ("default", "region"):
                    continue
                try:
                    w = run_variant(eng, node, v)
                except Exception as e:
                    qs[v].append({"e": type(e).__name__})
                    continue
                qs[v].append(None if w is None else (w if fi % SAMPLE_EVERY == 0 else fnv1a(w)))
        r["q"] = {v: x for v, x in qs.items() if x}
        rows.append(r)
    write_jsonl("query.jsonl", rows)
    print("queries:", sum(len(x) for r in rows for x in r.get("q", {}).values()), "errors:", sum(1 for r in rows for x in r.get("q", {}).values() for q in x if isinstance(q, dict)))


if __name__ == "__main__":
    main()
