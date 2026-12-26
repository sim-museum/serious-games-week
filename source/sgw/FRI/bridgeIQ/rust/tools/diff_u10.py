#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
sys.path.insert(0, HERE)
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
os.environ["BIQ_BID_SIM"] = "0"
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u10_dump")
SYSNAMES = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench", "Rival"]


def run_rust(cmd, inp, work):
    rs_in, rs_out = os.path.join(work, f"{cmd}_in.json"), os.path.join(work, f"{cmd}_rust.json")
    json.dump(inp, open(rs_in, "w"))
    subprocess.check_call([EX, cmd, rs_in, rs_out], env=dict(os.environ, IQ_LLM_BASE_URL="http://127.0.0.1:9/v1", IQ_LLM_KEEP_WARM="0"))
    return json.load(open(rs_out))

def py_catalog():
    from ui.dialogs import bidding_system as B
    cat = B._native_catalog()
    return [{"key": k, "name": v["name"], "short": v["short"], "description": v["description"], "conventions": v["conventions"]} for k, v in cat.items()]


def py_sumlab(n, seed):
    from ui.dialogs import bidding_system as B
    rng = random.Random(seed)
    labelled = list(B._FLAG_TO_LABEL)
    junk = [f"junk.flag{i}" for i in range(20)] + ["open.1nt.range", "gen.misc", ""]
    inp, exp = [], []
    for i in range(n):
        class S:
            pass
        s = S()
        s.name = rng.choice(SYSNAMES + ["Custom"])
        s.description = rng.choice(["", "Standard American", "Precision Club 90 modern", "a b c  d", "2/1 — game forcing"])
        s.one_nt_min_hcp, s.one_nt_max_hcp = rng.randint(10, 17), rng.randint(14, 19)
        s.two_nt_min_hcp, s.two_nt_max_hcp = rng.randint(17, 22), rng.randint(20, 24)
        s.strong_open_call = rng.choice(["2C", "1C", "2D", "1C!"])
        s.strong_open_min_hcp = rng.randint(14, 23)
        s.one_major_card_min = rng.choice([4, 5])
        s.two_over_one_min_hcp = rng.randint(9, 13)
        s.rkc_variant = rng.choice(["1430", "0314", "none", "3014"])
        s.conventions = set(rng.sample(labelled, rng.randint(0, len(labelled)))) | set(rng.sample(junk, rng.randint(0, 6)))
        inp.append({"name": s.name, "description": s.description,
                    "fields": {k: getattr(s, k) for k in ("one_nt_min_hcp", "one_nt_max_hcp", "two_nt_min_hcp", "two_nt_max_hcp", "strong_open_call",
                                                          "strong_open_min_hcp", "one_major_card_min", "two_over_one_min_hcp", "rkc_variant")},
                    "conventions": sorted(s.conventions)})
        exp.append({"description": B._native_system_summary(s), "conventions": B._convention_labels_for(s)})
    return inp, exp


def child(args):
    kind, out = args[0], args[-1]
    if kind == "catalog":
        d = {"exp": py_catalog()}
    elif kind == "sumlab":
        inp, exp = py_sumlab(int(args[1]), int(args[2]))
        d = {"in": inp, "exp": exp}
    elif kind == "infer":
        import diff_u10_infer as DI
        inp, exp = DI.gen(int(args[1]), int(args[2]))
        d = {"in": inp, "exp": exp}
    else:
        import diff_u10_infer as DI
        inp, exp = DI.gen_deck(args[1] if len(args) > 2 else "")
        d = {"in": inp, "exp": exp}
    json.dump(d, open(out, "w"))
    sys.stdout.flush()
    os._exit(0)


def main(a):
    kind = a[0]
    if kind in ("catalog", "deck"):
        n, seed, work = 0, 0, a[1]
    else:
        n, seed, work = int(a[1]), int(a[2]), a[3]
    os.makedirs(work, exist_ok=True)
    py = os.path.join(work, f"{kind}_py.json")
    subprocess.check_call([sys.executable, "-I", os.path.abspath(__file__), "--child", kind, str(n), str(seed), py], env=dict(os.environ, PYTHONPATH=""))
    d = json.load(open(py))
    got = run_rust(kind, d.get("in", []), work)
    exp = d["exp"]
    bad = []
    total = 0
    if kind == "catalog":
        for e, g in zip(exp, got):
            for k in ("key", "name", "short", "description", "conventions"):
                total += 1
                if e[k] != g[k]:
                    bad.append((e["key"], k, e[k], g[k]))
        total += 1
        if len(exp) != len(got):
            bad.append(("count", len(exp), len(got)))
    else:
        if len(exp) != len(got):
            bad.append(("count", len(exp), len(got)))
        for i, (e, g) in enumerate(zip(exp, got)):
            if kind == "sumlab":
                total += 2
                for k in ("description", "conventions"):
                    if e[k] != g[k]:
                        bad.append((i, k, e[k], g[k]))
            else:
                total += 24 if kind == "infer" else 1
                if e != g:
                    bad.append((i, e, g))
    print(f"{kind}: {len(exp)} cases, {total} items compared, {len(bad)} differences")
    for b in bad[:6]:
        print("  ", str(b)[:900])
    return 1 if bad else 0


if __name__ == "__main__":
    if sys.argv[1] == "--child":
        child(sys.argv[2:])
    sys.exit(main(sys.argv[1:]))
