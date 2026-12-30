# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import sys


def main():
    a = open(sys.argv[1], encoding="utf-8").read().splitlines()
    b = open(sys.argv[2], encoding="utf-8").read().splitlines()
    tol = float(sys.argv[3]) if len(sys.argv) > 3 else 1e-6
    floor = float(sys.argv[4]) if len(sys.argv) > 4 else 1e-6
    if len(a) != len(b):
        print("LINE COUNT DIFFERS: cpp %d, python %d" % (len(a), len(b)))
    bad = nnum = ntext = 0
    worst = {}
    for i, (x, y) in enumerate(zip(a, b)):
        tx, ty = x.split(" "), y.split(" ")
        if len(tx) != len(ty):
            bad += 1
            print("FIELDS line %d:\n  cpp %s\n  py  %s" % (i + 1, x[:160], y[:160]))
            continue
        for u, v in zip(tx, ty):
            try:
                fu, fv = float(u), float(v)
            except ValueError:
                ntext += 1
                if u != v:
                    bad += 1
                    print("TEXT line %d: %r vs %r" % (i + 1, u[:80], v[:80]))
                continue
            nnum += 1
            if math.isnan(fu) and math.isnan(fv):
                continue
            d = abs(fu - fv)
            r = d / max(abs(fu), abs(fv), 1e-300)
            if d > floor and r > tol:
                bad += 1
                print("NUM line %d: %s vs %s (rel %.2e)\n  %s" % (i + 1, u, v, r, x[:120]))
            elif d > 0:
                tag = tx[0]
                worst[tag] = max(worst.get(tag, 0.0), min(r, d / floor))
    print("numbers %d text %d mismatches %d" % (nnum, ntext, bad))
    print("worst per tag (min(rel, abs/floor)): " + ", ".join("%s %.1e" % kv for kv in sorted(worst.items())))
    return 1 if bad else 0


sys.exit(main())
