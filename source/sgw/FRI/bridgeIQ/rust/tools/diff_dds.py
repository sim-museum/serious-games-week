#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'bridgeIQ'))

from backend import biq_rs
from backend.dds import DDSolver

N_DEALS = int(os.environ.get('DIFF_DDS_DEALS', '300'))
N_POS = int(os.environ.get('DIFF_DDS_POSITIONS', '600'))
rng = random.Random(20261130)
RANKS = 'AKQJT98765432'


def pbn(hands, first=0):
    parts = []
    for h in hands:
        suits = [''.join(RANKS[c % 13] for c in sorted(x for x in h if x // 13 == s)) for s in range(4)]
        parts.append('.'.join(suits))
    return 'NESW'[first] + ':' + ' '.join(parts)


def deal():
    d = list(range(52))
    rng.shuffle(d)
    return [d[i * 13:(i + 1) * 13] for i in range(4)]


fails = []
counts = {}


def check(name, inp, py, rs):
    counts[name] = counts.get(name, 0) + 1
    same = py == rs and (not isinstance(py, dict) or list(py) == list(rs))
    if not same:
        fails.append(f"{name} {inp!r}:\n  python={py!r}\n  rust  ={rs!r}")


solver = DDSolver()
t_py = t_rs = 0.0
deals = [pbn(deal()) for _ in range(N_DEALS)]
for p in deals[:60]:
    check('table', p, solver.solve_dd_table(p), biq_rs.dds_solve_dd_table(p))
for strains in (("S", "H", "D", "C", "NT"), ("NT",), ("H", "S"), ("C", "NT", "D")):
    t0 = time.time(); a = solver.solve_dd_tables(deals, strains); t1 = time.time()
    b = biq_rs.dds_solve_dd_tables(deals, list(strains)); t2 = time.time()
    t_py += t1 - t0; t_rs += t2 - t1
    for p, x, y in zip(deals, a, b):
        check('tables', (p, strains), x, y)
    check('tables_len', strains, len(a), len(b))
for vul in range(4):
    chunk = deals[vul * 30:(vul + 1) * 30]
    a = solver.solve_dd_tables_par(chunk, vul)
    b = biq_rs.dds_solve_dd_tables_par(chunk, vul)
    check('par_len', vul, len(a), len(b))
    for p, x, y in zip(chunk, a, b):
        check('par', (p, vul), x, y)

for _ in range(N_POS):
    hands = [set(h) for h in deal()]
    gone = rng.randrange(0, 13)
    for h in hands:
        for c in rng.sample(sorted(h), gone):
            h.discard(c)
    leader = rng.randrange(4)
    k = rng.randrange(0, 4) if gone < 12 else 0
    trick = []
    for i in range(k):
        seat = (leader + i) % 4
        h = sorted(hands[seat])
        if trick:
            follow = [c for c in h if c // 13 == trick[0] // 13]
            h = follow or h
        c = rng.choice(h)
        hands[seat].discard(c)
        trick.append(c)
    strain_i = rng.randrange(1, 6)
    on_play = (leader + k) % 4
    samples = []
    for _s in range(rng.randrange(1, 6)):
        others = [s for s in range(4) if s != on_play]
        pool = [c for s in others for c in hands[s]]
        rng.shuffle(pool)
        hs = [None] * 4
        hs[on_play] = hands[on_play]
        i = 0
        for s in others:
            n = len(hands[s]); hs[s] = pool[i:i + n]; i += n
        samples.append(pbn(hs, leader))
    for sol in (1, 2, 3):
        t0 = time.time(); a = solver.solve(strain_i, leader, trick, samples, sol); t1 = time.time()
        b = biq_rs.dds_solve(strain_i, leader, trick, samples, sol); t2 = time.time()
        t_py += t1 - t0; t_rs += t2 - t1
        check('solve', (strain_i, leader, trick, samples, sol), a, b)

for f in fails[:10]:
    print('FAIL', f)
print('checks:', ', '.join(f'{k} {v}' for k, v in counts.items()), f'| mismatches {len(fails)}')
print(f'time in libdds calls: python {t_py:.2f} s, rust {t_rs:.2f} s')
sys.exit(1 if fails else 0)
