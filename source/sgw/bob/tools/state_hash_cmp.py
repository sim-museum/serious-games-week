#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, re, io
def load(p):
    op = open
    if p.endswith('.zst'):
        import subprocess; data = subprocess.run(['zstd','-dc',p],capture_output=True).stdout.decode('latin-1')
    else: data = open(p,'rb').read().decode('latin-1')
    sh, ac = {}, {}
    for l in data.splitlines():
        if l.startswith('[shash] '):
            d = dict(kv.split('=',1) for kv in l[8:].split()); sh[int(d['f'])] = d
        elif l.startswith('[shac] '):
            d = dict(kv.split('=',1) for kv in l[7:].split()); ac[(int(d['f']),int(d['id']))] = d
    return sh, ac
(sa, aa), (sb, ab) = load(sys.argv[1]), load(sys.argv[2])
common = sorted(set(sa) & set(sb))
print('ticks compared: %d (to f=%s); A has %d, B has %d' % (len(common), common[-1] if common else '-', len(sa), len(sb)))
for k in ('nac','nm','ac','fdm','mob','rnd','rc'):
    first = next((f for f in common if sa[f].get(k) != sb[f].get(k)), None)
    print('  %-4s first split: %s' % (k, 'none' if first is None else 'f=%d (%.2f s)' % (first, first*0.02)))
for k in ('a','fdm'):
    keys = sorted(set(aa) & set(ab))
    first = next(((f,i) for (f,i) in keys if aa[(f,i)][k] != ab[(f,i)][k]), None)
    if first:
        f,i = first; A, B = aa[first], ab[first]
        print('  per-ac %-3s first split: f=%d id=%d  A x=%s y=%s z=%s mc=%s man=%s | B x=%s y=%s z=%s mc=%s man=%s' % (k, f, i, A['x'],A['y'],A['z'],A['mc'],A['man'], B['x'],B['y'],B['z'],B['mc'],B['man']))
    else: print('  per-ac %-3s: no split' % k)
