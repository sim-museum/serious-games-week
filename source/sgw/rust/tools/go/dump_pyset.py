# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
rng = random.Random(20261130)


def pt():
    return [rng.randrange(19), rng.randrange(19)]


def pts(n):
    return [pt() for _ in range(n)]


def run(ops):
    regs = [set() for _ in range(4)]
    trace = []
    for op in ops:
        k = op[0]
        r = op[1]
        t = tuple
        if k == "lit":
            s = set()
            for p in op[2]:
                s.add(t(p))
            regs[r] = s
        elif k == "setlist":
            regs[r] = set(t(p) for p in op[2])
        elif k == "add":
            regs[r].add(t(op[2]))
        elif k == "discard":
            regs[r].discard(t(op[2]))
        elif k == "pop":
            trace.append(["popped", list(regs[r].pop())])
        elif k == "ior":
            regs[r] |= regs[op[2]]
        elif k == "or":
            regs[r] = regs[op[2]] | regs[op[3]]
        elif k == "sub":
            regs[r] = regs[op[2]] - regs[op[3]]
        elif k == "copy":
            regs[r] = set(regs[op[2]])
        elif k == "setdict":
            regs[r] = set({t(p): 1 for p in op[2]})
        elif k == "subdict":
            regs[r] = regs[op[2]] - set({t(p): 1 for p in op[3]})
        elif k == "comp":
            regs[r] = {(x, y) for x in range(op[2]) for y in range(op[3])}
        trace.append([list(p) for p in regs[r]])
    return trace


def gen():
    ops, sizes = [], [0] * 4
    for _ in range(rng.randrange(20, 60)):
        r = rng.randrange(4)
        k = rng.choice(["lit", "setlist", "add", "add", "add", "discard", "discard", "pop", "ior", "or", "sub", "copy", "setdict", "subdict", "comp"])
        if k in ("lit", "setlist", "setdict"):
            ops.append([k, r, pts(rng.choice([0, 1, 2, 5, 9, 20, 60]))])
        elif k in ("add", "discard"):
            ops.append([k, r, pt()])
        elif k == "pop":
            ops.append([k, r])
        elif k in ("ior", "copy"):
            ops.append([k, r, rng.randrange(4)])
        elif k in ("or", "sub"):
            ops.append([k, r, rng.randrange(4), rng.randrange(4)])
        elif k == "subdict":
            ops.append([k, r, rng.randrange(4), pts(rng.choice([0, 3, 30, 120]))])
        else:
            ops.append(["comp", r, rng.randrange(1, 20), rng.randrange(1, 20)])
    good, regs = [], [set() for _ in range(4)]
    for op in ops:
        if op[0] == "pop":
            cand = regs[op[1]]
            if not cand:
                continue
        good.append(op)
        run_ops = good
        run(run_ops)
        regs = None
        break
    return ops


def valid(ops):
    out = []
    regs = [set() for _ in range(4)]
    for op in ops:
        if op[0] == "pop" and not regs[op[1]]:
            continue
        out.append(op)
        t = tuple
        k, r = op[0], op[1]
        if k == "lit" or k == "setlist":
            regs[r] = set(t(p) for p in op[2])
        elif k == "add":
            regs[r].add(t(op[2]))
        elif k == "discard":
            regs[r].discard(t(op[2]))
        elif k == "pop":
            regs[r].pop()
        elif k == "ior":
            regs[r] |= regs[op[2]]
        elif k == "or":
            regs[r] = regs[op[2]] | regs[op[3]]
        elif k == "sub":
            regs[r] = regs[op[2]] - regs[op[3]]
        elif k == "copy":
            regs[r] = set(regs[op[2]])
        elif k == "setdict":
            regs[r] = set({t(p): 1 for p in op[2]})
        elif k == "subdict":
            regs[r] = regs[op[2]] - set({t(p): 1 for p in op[3]})
        elif k == "comp":
            regs[r] = {(x, y) for x in range(op[2]) for y in range(op[3])}
    return out


rows = []
for _ in range(400):
    ops = valid(gen())
    rows.append({"ops": ops, "trace": run(ops)})
with open(os.path.join(HERE, "golden", "pyset.jsonl"), "w") as f:
    for r in rows:
        f.write(json.dumps(r) + "\n")
print(len(rows), "programs,", sum(len(r["ops"]) for r in rows), "operations", sys.version.split()[0])
