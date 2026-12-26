#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.abspath(os.path.join(HERE, '..', '..', 'bridgeIQ'))
RANKS = 'AKQJT98765432'


def pbn_of(hands, first=0):
    parts = []
    for h in hands:
        parts.append('.'.join(''.join(RANKS[c % 13] for c in sorted(x for x in h if x // 13 == s)) or '-' for s in range(4)))
    return 'NESW'[first] + ':' + ' '.join(parts)


def ending(rng, ms=(1, 2, 3)):
    m = rng.choice(ms)
    k = rng.choice([0, 0, 1, 2, 3])
    leader = rng.randrange(4)
    deck = list(range(52))
    rng.shuffle(deck)
    trick = deck[:k]
    pos = k
    hands = [[] for _ in range(4)]
    for i in range(4):
        seat = (leader + i) % 4
        n = m - 1 if i < k else m
        hands[seat] = deck[pos:pos + n]
        pos += n
    return {'strain_i': rng.randrange(1, 6), 'leader': leader, 'trick': trick, 'pbn': pbn_of(hands), 'sol': rng.choice([1, 2, 3])}


def table_deal(rng):
    m = rng.choice([1, 2, 3])
    deck = list(range(52))
    rng.shuffle(deck)
    return pbn_of([deck[m * i:m * i + m] for i in range(4)])


def libdds_solve(items):
    from backend.dds import DDSolver
    s = DDSolver()
    out = []
    for it in items:
        if it[0] == 'solve':
            r = s.solve(it[1], it[2], it[3], [it[4]], it[5])
            out.append({str(k): v for k, v in r.items()})
        else:
            out.append(s.solve_dd_table(it[1]))
    return out


def child(path):
    sys.path.insert(0, APP)
    items = json.load(open(path))
    print(json.dumps(libdds_solve(items)))


def run_child(items, tmp):
    p = os.path.join(tmp, f'in_{os.getpid()}_{random.random()}.json')
    json.dump(items, open(p, 'w'))
    try:
        r = subprocess.run([sys.executable, '-I', os.path.abspath(__file__), '--child', p], capture_output=True, text=True, timeout=600)
    finally:
        os.remove(p)
    if r.returncode != 0:
        print('child failed', r.returncode, r.stderr[-300:], file=sys.stderr)
        return None
    return json.loads(r.stdout.strip().splitlines()[-1])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--n', type=int, default=300)
    ap.add_argument('--seed', type=int, default=20)
    ap.add_argument('--fresh', type=int, default=150)
    ap.add_argument('--tables', type=int, default=100)
    ap.add_argument('--child')
    a = ap.parse_args()
    if a.child:
        return child(a.child)
    sys.path.insert(0, APP)
    from backend import biq_rs
    import tempfile
    tmp = tempfile.mkdtemp(prefix='dd_tiny_', dir=os.path.expanduser('~/sgw/out'))
    rng = random.Random(a.seed)
    pos = [ending(rng) for _ in range(a.n)]
    items = [('solve', p['strain_i'], p['leader'], p['trick'], p['pbn'], p['sol']) for p in pos]
    fill = [ending(rng, (4, 5, 6)) for _ in range(a.n)]
    inter = []
    for f, it in zip(fill, items):
        inter += [('solve', f['strain_i'], f['leader'], f['trick'], f['pbn'], 3), it]
    seq = run_child(inter, tmp)
    assert seq is not None, 'sequential libdds child failed'
    seq = seq[1::2]

    def rust(p):
        r = biq_rs.dds_solve(p['strain_i'], p['leader'], p['trick'], [p['pbn']], p['sol'])
        return {str(k): v for k, v in r.items()}

    def norm(d, sol):
        if sol == 3:
            return {k: sorted(v) for k, v in d.items()}
        return max((v[0] for v in d.values()), default=None)
    bad_seq = bad_fresh = unstable = bad_stable = 0
    shown = 0
    nf = min(a.fresh, a.n)
    for i, p in enumerate(pos):
        r = norm(rust(p), p['sol'])
        s = norm(seq[i], p['sol'])
        f = None
        if i < nf:
            fr = run_child([items[i]], tmp)
            f = None if fr is None else norm(fr[0], p['sol'])
            if f != r:
                bad_fresh += 1
            if f != s:
                unstable += 1
            if f == s and f != r:
                bad_stable += 1
        if s != r:
            bad_seq += 1
        if (s != r or (f is not None and f != r)) and shown < 5:
            shown += 1
            print(f'case {i}: strain {p["strain_i"]} leader {p["leader"]} trick {p["trick"]} {p["pbn"]} solutions {p["sol"]}\n'
                  f'   minimax {r}\n   libdds fresh {f}\n   libdds sequential {s}')
    print(f'solve: {a.n} endings; sequential libdds differs from minimax in {bad_seq}; of the first {nf} solved fresh: fresh differs '
          f'in {bad_fresh}, fresh differs from sequential in {unstable}; minimax differs from a self-consistent libdds in {bad_stable}')
    rng = random.Random(a.seed + 1)
    deals = [table_deal(rng) for _ in range(a.tables)]
    warm_deal = pbn_of([[(i * 4 + s) % 52 for i in range(13)] for s in range(4)])
    tf = tw = tu = tcrash = tstable = 0
    shown = 0
    by_m = {1: [0, 0], 2: [0, 0], 3: [0, 0]}
    for i, d in enumerate(deals):
        r = biq_rs.dds_solve_dd_table(d)
        m = sum(ch in RANKS for ch in d.split(':')[1].split(' ')[0])
        fr = run_child([('table', d)], tmp)
        wr = run_child([('table', warm_deal), ('table', d)], tmp)
        f = None if fr is None else fr[0]
        w = None if wr is None else wr[1]
        tcrash += f is None or w is None
        tf += f != r
        tw += w != r
        tu += f != w
        tstable += (f == w and f is not None and f != r and m >= 2)
        by_m[m][0] += 1
        by_m[m][1] += (f != r or w != r)
        if (w != r or f != r) and shown < 3:
            shown += 1
            print(f'table {d}\n   minimax {r}\n   libdds fresh {f}\n   libdds after a full-deal solve {w}')
    print(f'tables: {a.tables} deals at 1-3 cards a hand; libdds fresh differs from minimax in {tf}, after a warm-up in {tw}; fresh v warm {tu}; '
          f'libdds crashed (signal) in {tcrash}; minimax differs from a self-consistent libdds in {tstable}; '
          f'per cards-a-hand [deals, differing]: {by_m}')
    print('NOTE: a table row of libdds at m cards a hand counts 13 - m phantom tricks for every declarer side; the minimax reproduces that offset')
    sys.exit(1 if (bad_stable or tstable) else 0)


if __name__ == '__main__':
    main()
