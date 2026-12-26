# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import tempfile
import time

from common import *
from katrain.core.engine import KataGoEngine

FAKE = os.path.join(HERE, "fake_katago.py")
PAUSE = 0.5


def main():
    import faulthandler

    faulthandler.dump_traceback_later(60, exit=True, file=sys.__stderr__)
    root = load(os.path.join(CORPUS, "repo/tests_data_ogs.sgf"))
    new_base_game(root)
    nodes = root.nodes_in_tree[:8]
    d = tempfile.mkdtemp()
    stdin_log = os.path.join(d, "stdin.log")
    config = {"altcommand": f"exec python3 {FAKE} {stdin_log}", "backend": "custom", "allow_recovery": False,
              "max_visits": 50, "fast_visits": 5, "max_time": 8.0, "wide_root_noise": 0.04, "_enable_ownership": True}
    engine = KataGoEngine(katrain(), config)
    events = []

    def request(i, **kw):
        node = nodes[i]
        refine = kw.pop("refine_move", None)
        alt = kw.get("find_alternatives", False)

        def cb(res, partial):
            node.set_analysis(res, refine, alt, None, partial)
            events.append(f"{i}|{res['id']}|{partial}|{res['rootInfo']['visits']}")

        def ecb(a):
            events.append(f"{i}|ERR|{a['id']}|{a['error']}")

        engine.request_analysis(node, callback=cb, error_callback=ecb, priority=100, next_move=refine, report_every=1, **kw)
        time.sleep(PAUSE)

    request(0)
    request(5)
    request(6)
    request(3, ponder=True)
    request(3, ponder=True)
    request(4, ponder=True)
    engine.stop_pondering()
    time.sleep(PAUSE)
    request(2)
    request(7, ponder=True)
    engine.terminate_queries()
    time.sleep(PAUSE)
    engine.on_new_game()
    request(1)
    engine.restart()
    time.sleep(PAUSE)
    request(2)
    request(2, refine_move=Move((3, 3), player=nodes[2].next_player))
    request(0, find_alternatives=True)
    request(1, analyze_fast=True)
    time.sleep(PAUSE)
    stats = {
        "queries": len(engine.queries),
        "idle": engine.is_idle(),
        "ponder": engine.ponder_query is not None,
        "counter": engine.query_counter,
        "base_priority": engine.base_priority,
        "generation": engine.query_generation,
        "visits_requested": [n.analysis_visits_requested for n in nodes],
        "ana": [fnv1a(json.dumps(n.analysis)) for n in nodes],
    }
    engine.shutdown(finish=False)
    out = {"stdin": open(stdin_log, "rb").read().decode(), "events": events, "stats": stats}
    with open(os.path.join(GOLDEN, "client_session.json"), "w") as f:
        json.dump(out, f, indent=1)
    print(len(out["stdin"].splitlines()), "stdin lines,", len(events), "events", stats)


if __name__ == "__main__":
    main()
