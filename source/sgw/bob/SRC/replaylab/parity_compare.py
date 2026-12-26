# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import re
import sys

NUM = re.compile(r"^[-+]?(\d|nan|inf)")


def tokens(line):
    return re.split(r"[ ]", line.rstrip("\n"))


ABS_FLOOR = 1e-7


def gs_map(lines):
    m = {}
    for ln in lines:
        t = ln.split(" ")
        if t[0] == "CH" and t[3] == "gs":
            m[(t[1], t[2])] = float(t[4])
    return m


def main():
    a, b = open(sys.argv[1], encoding="utf-8").read().splitlines(), open(sys.argv[2], encoding="utf-8").read().splitlines()
    tol = float(sys.argv[3]) if len(sys.argv) > 3 else 1e-6
    if len(a) != len(b):
        print("LINE COUNT DIFFERS: cpp %d, python %d" % (len(a), len(b)))
    nnum = ntext = ncirc = ndegen = nfloor = 0
    gsa, gsb = gs_map(a), gs_map(b)
    worst = (0.0, "")
    maxabs = [0.0, ""]
    bad = []
    for i, (x, y) in enumerate(zip(a, b), 1):
        tx, ty = tokens(x), tokens(y)
        if len(tx) != len(ty):
            bad.append((i, x, y)); continue
        ok = True
        degen = tx[0] == "CH" and tx[3] in ("course", "fpa", "turn") and min(gsa.get((tx[1], tx[2]), 1), gsb.get((ty[1], ty[2]), 1)) < 1e-6
        for p, q in zip(tx, ty):
            if p == q:
                if NUM.match(p) and p not in ("nan",):
                    nnum += 1
                elif p == "nan":
                    nnum += 1
                else:
                    ntext += 1
                continue
            try:
                fp, fq = float(p), float(q)
            except ValueError:
                ok = False; break
            nnum += 1
            if math.isnan(fp) != math.isnan(fq):
                ok = False; break
            d = abs(fp - fq)
            if tx[0] == "CH" and tx[3] == "course" and p is tx[4]:
                d = abs((fp - fq + 180.0) % 360.0 - 180.0)
                if d <= ABS_FLOOR and abs(fp - fq) > ABS_FLOOR: ncirc += 1
            if not (degen and p is tx[4]) and d > maxabs[0]:
                maxabs[:] = [d, "line %d: %s" % (i, x[:90])]
            if degen and p is tx[4]:
                ndegen += 1; continue
            if d <= ABS_FLOOR and d > 0:
                nfloor += 1; continue
            rel = d / max(abs(fp), abs(fq), 1e-9)
            if d > 1e-9 and rel > worst[0]:
                worst = (rel, "line %d: %s" % (i, x[:110]))
            if d > 1e-9 and rel > tol:
                ok = False
        if not ok:
            bad.append((i, x, y))
    print("lines compared: %d; numeric fields: %d; text fields: %d" % (min(len(a), len(b)), nnum, ntext))
    print("accepted: %d on the circle, %d degenerate-direction (gs<1e-6), %d at or below the %g absolute floor" % (ncirc, ndegen, nfloor, ABS_FLOOR))
    print("max absolute difference (degenerate excluded): %.3g  at %s" % tuple(maxabs))
    print("max relative difference (|d|>1e-9): %.3g  at %s" % worst)
    print("MISMATCHES: %d" % len(bad))
    for i, x, y in bad[:15]:
        print(" line %d\n  cpp: %s\n  py : %s" % (i, x[:200], y[:200]))
    return 1 if bad or len(a) != len(b) else 0


sys.exit(main())
