#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os

out = sys.argv[1]
H = {}
S1 = {}
S2 = {}
for l in open(os.path.join(out, 'host.trace')):
    f = l.split()
    if l.startswith('[host]'):
        t = int(f[1].split('=')[1])
        H[t] = [tuple(map(float, p.split(','))) for p in f[7:21]]
        S1[t] = tuple(map(float, f[5].split('=')[1].split(',')))
    elif l.startswith('[stk]'):
        t = int(f[1].split('=')[1])
        for x in f[2:]:
            if x.startswith('s2='):
                S2[t] = tuple(map(float, x[3:].split(',')))

def recv(name):
    return sum(1 for l in open(os.path.join(out, name)) if l.startswith('[recv]'))

print(f'snapshots received: joiner1 {recv("join.trace")}, joiner2 {recv("join2.trace")}')
ticks = sorted(H)
ok = True
best = {}
for name, S in (('joiner1', S1), ('joiner2', S2)):
    res = []
    for axis, label in ((0, 'x'), (1, 'z')):
        tot = [0.0] * 7
        n = 0
        for a, b in zip(ticks, ticks[1:]):
            if a not in S:
                continue
            s_ = S[a]
            if abs(s_[axis]) > 0.5 and abs(s_[1 - axis]) < 0.5:
                n += 1
                sg = 1 if s_[axis] > 0 else -1
                for i in range(7):
                    tot[i] += sg * (H[b][i][axis] - H[a][i][axis])
        if n:
            jb = max(range(7), key=lambda i: tot[i])
            rest = sorted(tot[i] for i in range(7) if i != jb)
            print(f'{name} stick {label}: held {n} ticks; player {jb} moved {tot[jb]:.1f} m along it, team-mates at most {rest[-1]:.1f} m')
            res.append((jb, tot[jb], rest[-1]))
    if not res:
        print(f'{name}: no stick window seen on the host'); ok = False
        continue
    jb, d, nb = max(res, key=lambda r: r[1])
    best[name] = jb
    if d < 3.0 or d < 1.5 * max(nb, 0.1):
        print(f'{name}: NOT a clear steered player ({d:.1f} m vs {nb:.1f} m)'); ok = False
if len(best) == 2:
    same = best['joiner1'] == best['joiner2']
    print(f'steered players: joiner1 -> {best["joiner1"]}, joiner2 -> {best["joiner2"]}: {"SAME (bad)" if same else "different (good)"}')
    ok = ok and not same
if S2 and best.get('joiner1') is not None:
    gone = max(S2)
    jb = best['joiner1']
    n = 0
    mv = 0.0
    for a, b in zip(ticks, ticks[1:]):
        if a > gone and abs(S1[a][1]) > 0.5:
            n += 1
            mv += (1 if S1[a][1] > 0 else -1) * (H[b][jb][1] - H[a][jb][1])
    print(f'after joiner2 left (host tick {gone}): joiner1 still steered {n} ticks, player {jb} moved {mv:.1f} m along its stick')
    if n < 60 or mv < 2.0:
        ok = False
print('RESULT', 'ok' if ok else 'FAIL')
sys.exit(0 if ok else 1)
