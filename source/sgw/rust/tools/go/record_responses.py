# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import time

KATAGO = "/home/user/sgw/THU/katago-cpu/katago"
MODEL = "/home/user/sgw/THU/katago/main_model.bin.gz"
VISITS = int(os.environ.get("REC_VISITS", "12"))
MAX_NODES = int(os.environ.get("REC_NODES", "40"))

out_path, stdin_log, home = sys.argv[1:4]
files = sys.argv[4:]
os.environ["HOME"] = home
from common import *
import katrain.core.engine as eng_mod
from katrain.core.engine import KataGoEngine

cfgtxt = open("/home/user/sgw/THU/katago/analysis_example.cfg").read().replace("logDir = analysis_logs", f"logDir = {home}/logs")
cfgpath = os.path.join(home, "analysis.cfg")
open(cfgpath, "w").write(cfgtxt)

raw_lines = []


class JsonShim:
    def __getattr__(self, k):
        return getattr(json, k)

    @staticmethod
    def loads(s, *a, **k):
        if isinstance(s, (bytes, str)):
            raw_lines.append(s if isinstance(s, str) else s.decode())
        return json.loads(s, *a, **k)


eng_mod.json = JsonShim()


class LogStdin:
    def __init__(self, f, log):
        self.f, self.log = f, log

    def write(self, b):
        self.log.write(b)
        self.log.flush()
        return self.f.write(b)

    def flush(self):
        return self.f.flush()


kt = katrain()
config = {"katago": KATAGO, "model": MODEL, "config": cfgpath, "max_visits": VISITS, "fast_visits": 5, "max_time": 8.0,
          "wide_root_noise": 0.04, "_enable_ownership": True, "humanlike_model": "", "backend": "local"}
engine = KataGoEngine(kt, config)
engine.katago_process.stdin = LogStdin(engine.katago_process.stdin, open(stdin_log, "wb"))
print("pid", engine.katago_process.pid, flush=True)
out = open(out_path, "w")
cur = {}


def make_cb(name, ni, variant, refine, alt, roi):
    def cb(result, partial):
        line = raw_lines[-1] if raw_lines else None
        out.write(json.dumps({"f": name, "node": ni, "variant": variant, "refine": refine.gtp() if refine else None,
                              "alt": alt, "roi": roi, "partial": partial, "resp": line}) + "\n")
        out.flush()
        node = cur["nodes"][ni]
        node.set_analysis(result, refine, alt, roi, partial)
    return cb


def run(node, name, ni, variant, **kw):
    refine = kw.get("refine_move")
    alt = kw.get("find_alternatives", False)
    roi = kw.get("region_of_interest")
    engine.request_analysis(node, callback=make_cb(name, ni, variant, refine, alt, roi), priority=100,
                            analyze_fast=kw.get("analyze_fast", False), find_alternatives=alt,
                            region_of_interest=roi, next_move=refine, report_every=1)


def wait():
    time.sleep(0.2)
    t0 = time.time()
    while not engine.is_idle() and time.time() - t0 < 120:
        time.sleep(0.1)
    time.sleep(0.3)


for p in files:
    name = corpus_name(p)
    root = load(p)
    g = new_base_game(root)
    nodes = root.nodes_in_tree[:MAX_NODES]
    cur["nodes"] = nodes
    for i, n in enumerate(nodes):
        run(n, name, i, "default")
        wait()
    for i, n in enumerate(nodes):
        if i % 5 == 1:
            run(n, name, i, "fast", analyze_fast=True)
            wait()
        if i % 5 == 2:
            run(n, name, i, "region", region_of_interest=[1, 6, 2, 7])
            wait()
        if i % 5 == 3:
            run(n, name, i, "refine", refine_move=Move((3, 3), player=n.next_player))
            wait()
        if i % 5 == 4:
            run(n, name, i, "alt", find_alternatives=True)
            wait()
    print("done", name, flush=True)
engine.shutdown(finish=None)
