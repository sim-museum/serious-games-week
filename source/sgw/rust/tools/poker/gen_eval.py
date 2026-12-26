#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import itertools, random, sys
import eval7

RANKS = "23456789TJQKA"
SUITS = "cdhs"
DECK = [r + s for r in RANKS for s in SUITS]
rng = random.Random(20261130)
hands = []

edge = [
    "AsKsQsJsTs", "As2s3s4s5s", "6s5s4s3s2s", "AhAdAcAsKd", "AhAdAcAsKdKh2c", "AhAdAcKdKhKs2c",
    "AhAdKcKsQdQh2c", "AhAdKcKsQdQhJc", "AhAdKcKsQdQh3c", "2c2d3h3s4c4d5h", "2c2d2h3s3c3d4h", "9h9d9c8s8c8d2h",
    "AcKcQcJc9c2c3c", "AcKcQcJc9c8c3d", "Ac2c3c4c5c9d9h", "As2s3s4s5s6s7s", "As2d3c4s5h9d9h", "6c5d4h3s2cAd2h",
    "AhKdQcJsTh9d8h", "AhKdQcJsTh2d2h", "9h8d7c6s5h5d5c", "9h8d7c6s5h5d4c", "KsQsJsTs9sAd2d", "KsQsJsTs8sAs2d",
    "2c3d4h5s7c9dKh", "AcKdQhJs9c8d7h", "AhAdAcKdQhJs9c", "AhAdKcQdJh9s8c", "2c2d3h3s4c4d4h", "TsJsQsKs9s8s7d",
    "5h5d5c4s4c3s3d", "AhAdAcKdKhKs2c", "8h7d6c5s4h3dAc", "7h7d7c7s6h6d6c", "3c3d3h2s2c2d2h",
]
hands += edge
for _ in range(200000):
    hands.append("".join(rng.sample(DECK, 7)))
for _ in range(60000):
    rs = rng.sample(RANKS, rng.choice([4, 5, 6]))
    ss = rng.sample(SUITS, rng.choice([2, 3, 4]))
    pool = [r + s for r in rs for s in ss]
    n = min(7, len(pool))
    hands.append("".join(rng.sample(pool, n)))
for _ in range(10000):
    hands.append("".join(rng.sample(DECK, 5)))
for _ in range(10000):
    hands.append("".join(rng.sample(DECK, 6)))

counts = {}
with open(sys.argv[1], "w") as f:
    for h in hands:
        cs = [eval7.Card(h[i:i + 2]) for i in range(0, len(h), 2)]
        v = eval7.evaluate(cs)
        t = eval7.handtype(v)
        counts[t] = counts.get(t, 0) + 1
        f.write(f"{h} {v} {t}\n")
print(len(hands), counts)
