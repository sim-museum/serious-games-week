# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, numpy as np
sys.path.insert(0, '/home/user/sgw/out/ult-data-1216/tools')
from field import load
R = '/home/user/sgw/out/ult-data-1216/tracks/'
pairs = [('S1392', 'cal_1391'), ('T1825', 'cal_1825'), ('U1130', 'cal_1128'), ('S1370', 'cal_1370'), ('S2095', 'cal_2093'),
         ('T3575', 'cal_3575'), ('P1700', 'cal_1698'), ('P3980', 'cal_3975'), ('P5930', 'cal_5928'), ('P7590', 'cal_7588')]
longs, reps, prior = [], [], []
for seg, cal in pairs:
    tr, ts = load(R + seg, R + cal + '.npy')
    tr = {i: o for i, o in tr.items() if (np.abs(o['Y']) < 18.8).mean() > 0.95 and (np.abs(o['X']) < 52).mean() > 0.95 and o['team'] in 'WM'}
    for i, o in tr.items():
        t, sp = o['t'], o['sp']
        if t[-1] - t[0] < 3: continue
        hi = sp > 4.0; j = 0; runs = []
        while j < len(sp):
            if not hi[j]: j += 1; continue
            a = j
            while j < len(sp) and hi[j]: j += 1
            b = j - 1
            if t[b] - t[a] < 0.3: continue
            runs.append((a, b))
        for a, b in runs:
            d = t[b] - t[a]
            pk = a + int(np.argmax(sp[a:b + 1]))
            w = (t >= t[a] - 10) & (t < t[a])
            cover = (t[a] - t[0]) >= 6
            hard = float(np.sum(hi[w]) / 30.0)
            if cover: prior.append((hard, float(sp[pk])))
            if d >= 1.5:
                end = sp[(t > t[b] - 0.5) & (t <= t[b])].mean()
                m = (t >= t[pk]) & (t <= t[b])
                longs.append((d, float(sp[pk]), float(end), float(t[b] - t[pk])))
        for k in range(1, len(runs)):
            a0, b0 = runs[k - 1]; a1, b1 = runs[k]
            reps.append((float(t[a1] - t[b0]), float(sp[a0:b0 + 1].max()), float(sp[a1:b1 + 1].max())))
longs = np.array(longs); reps = np.array(reps); prior = np.array(prior)
print('long runs (>= 1.5 s over 4 m/s): n', len(longs))
for d, pk, end, after in longs: print('  over4 %.1f s  peak %.2f  last 0.5 s %.2f  peak->end %.1f s' % (d, pk, end, after))
print('repeated runs of one player: n', len(reps))
if len(reps):
    r = reps[:, 2] / reps[:, 1]
    print('  2nd peak / 1st peak: median %.2f mean %.2f (gap median %.1f s)' % (np.median(r), r.mean(), np.median(reps[:, 0])))
    for lo, hi_ in [(0, 3), (3, 6), (6, 20)]:
        m = (reps[:, 0] >= lo) & (reps[:, 0] < hi_)
        if m.sum(): print('  gap %g-%g s: n %d ratio median %.2f' % (lo, hi_, m.sum(), np.median(r[m])))
print('run peak against hard running in the 10 s before (tracks covering >= 6 s before): n', len(prior))
for lo, hi_ in [(0, 0.01), (0.01, 1.0), (1.0, 2.0), (2.0, 10)]:
    m = (prior[:, 0] >= lo) & (prior[:, 0] < hi_)
    if m.sum(): print('  hard %.2f-%.1f s: n %3d peak median %.2f mean %.2f' % (lo, hi_, m.sum(), np.median(prior[m, 1]), prior[m, 1].mean()))
if len(prior) > 3: print('  correlation %.2f' % np.corrcoef(prior[:, 0], prior[:, 1])[0, 1])
