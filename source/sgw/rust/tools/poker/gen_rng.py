#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, random, struct, sys

SEEDS = [0, 1, 42, 2**32, 2**40 + 7, 123456789012345678901234567890]
N = 10000


def f2b(x):
    return struct.unpack('<Q', struct.pack('<d', x))[0]


out = []
for seed in SEEDS:
    r = random.Random()
    r.seed(seed)
    rec = {"seed": str(seed)}
    rec["random"] = [f2b(r.random()) for _ in range(N)]
    r.seed(seed)
    rec["getrandbits"] = [r.getrandbits(k) for k in (1, 5, 17, 32, 33, 64) for _ in range(N // 6)]
    r.seed(seed)
    rec["randbelow"] = [r._randbelow(n) for n in (1, 2, 3, 7, 52, 1000, 2**31 + 5, 2**40 + 3) for _ in range(N // 8)]
    r.seed(seed)
    rec["randint"] = [r.randint(a, b) for a, b in ((1, 6), (-5, 5), (0, 2**33), (10, 10)) for _ in range(N // 4)]
    r.seed(seed)
    rec["randrange"] = [r.randrange(*a) for a in ((10,), (3, 100), (0, 100, 7), (50, 0, -3)) for _ in range(N // 4)]
    r.seed(seed)
    rec["choice"] = [r.choice(range(0, 52 * 3, 3)) for _ in range(N)]
    r.seed(seed)
    sh = []
    for n in (2, 3, 10, 52):
        for _ in range(N // 4 // n + 1):
            x = list(range(n))
            r.shuffle(x)
            sh.append(x)
    rec["shuffle"] = sh
    r.seed(seed)
    sa = []
    for (n, k) in ((52, 7), (10, 3), (30, 25), (100, 5), (1000, 4), (5, 5)):
        for _ in range(200):
            sa.append(r.sample(range(n), k))
    rec["sample"] = sa
    r.seed(seed)
    rec["uniform"] = [f2b(r.uniform(a, b)) for a, b in ((0.9, 1.1), (-3.0, 7.5)) for _ in range(N // 2)]
    r.seed(seed)
    rec["gauss"] = [f2b(r.gauss(mu, s)) for mu, s in ((0, 1), (5, 2.5)) for _ in range(N // 2)]
    r.seed(seed)
    mixed = []
    for i in range(N):
        t = i % 4
        mixed.append(f2b(r.random()) if t == 0 else r.getrandbits(7) if t == 1
                     else r.randint(0, 51) if t == 2 else f2b(r.uniform(0.5, 0.75)))
    rec["mixed"] = mixed
    out.append(rec)

with open(sys.argv[1], "w") as f:
    for rec in out:
        f.write(json.dumps(rec, separators=(",", ":")) + "\n")
