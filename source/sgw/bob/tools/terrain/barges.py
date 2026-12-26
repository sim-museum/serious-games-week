#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, numpy as np
at = np.load(sys.argv[1])['at']; N = at.shape[0]; C = 40.96
lm = []
for l in open(sys.argv[2]):
    f = l.split()
    if f and f[0] == 'landmark': lm.append((float(f[2]), float(f[3])))
u0, u1, v0, v1 = 288600.0, 321000.0, 343000.0, 357000.0
c0, c1 = int(u0 / C), int(u1 / C); r0, r1 = N - 1 - int(v1 / C), N - 1 - int(v0 / C)
w = np.isin(at[r0 - 1:r1 + 2, c0 - 1:c1 + 2], (20, 21))
e = w[1:-1, 1:-1].copy()
for dr in (-1, 0, 1):
    for dc in (-1, 0, 1):
        e &= w[1 + dr:w.shape[0] - 1 + dr, 1 + dc:w.shape[1] - 1 + dc]
rr, cc = np.nonzero(e)
U = (c0 + cc + 0.5) * C; V = (N - (r0 + rr) - 0.5) * C
ok = np.ones(len(U), bool)
for (lu, lv) in lm: ok &= (U - lu) ** 2 + (V - lv) ** 2 > 400.0 ** 2
U, V = U[ok], V[ok]
def h(i):
    x = (i * 0x9E3779B97F4A7C15 + 0x1940) & 0xFFFFFFFFFFFFFFFF; x ^= x >> 31; x = (x * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF; return x ^ (x >> 29)
order = sorted(range(len(U)), key=h)
sel = []
for i in order:
    if all((U[i] - U[j]) ** 2 + (V[i] - V[j]) ** 2 > 180.0 ** 2 for j in sel): sel.append(i)
    if len(sel) >= 34: break
wu, wv = np.nonzero(w)
WU = (c0 - 1 + wv + 0.5) * C; WV = (N - (r0 - 1 + wu) - 0.5) * C
print('/* barges.py: %d water cells after erosion, %d away from landmarks; %d sites (u, v m; heading deg clockwise from north) */' % (int(e.sum()), len(U), len(sel)))
print('const float BARGES[][3] = {')
for i in sel:
    m = (WU - U[i]) ** 2 + (WV - V[i]) ** 2 < 200.0 ** 2
    X = np.stack([WU[m] - U[i], WV[m] - V[i]]); ev, evec = np.linalg.eigh(X @ X.T); d = evec[:, 1]
    hd = (np.degrees(np.arctan2(d[0], d[1])) + 360.0) % 180.0
    print('\t{ %.1ff, %.1ff, %.1ff },' % (U[i], V[i], hd))
print('};')
