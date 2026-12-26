#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
import os
import sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))

GAP = 3.0
TURN = 60.0
FAST = 4.0


def runs_of(t, sp, vx, vy):
    hi = sp > FAST
    out, j = [], 0
    while j < len(sp):
        if not hi[j]:
            j += 1
            continue
        a = j
        while j < len(sp) and hi[j]:
            j += 1
        b = j - 1
        if t[b] - t[a] >= 0.3:
            h = np.degrees(np.arctan2(vy[a:b + 1].mean(), vx[a:b + 1].mean()))
            out.append((t[a], t[b], h))
    return out


def measure(pieces):
    n_runs, n_second, gaps, turns, secs = 0, 0, [], [], 0.0
    for t, X, Y in pieces:
        if t[-1] - t[0] < 3:
            continue
        vx, vy = np.gradient(X, t), np.gradient(Y, t)
        sp = np.hypot(vx, vy)
        secs += t[-1] - t[0]
        rs = runs_of(t, sp, vx, vy)
        n_runs += len(rs)
        for k in range(1, len(rs)):
            gap = rs[k][0] - rs[k - 1][1]
            dh = abs((rs[k][2] - rs[k - 1][2] + 180) % 360 - 180)
            if gap <= GAP and dh >= TURN:
                n_second += 1
                gaps.append(gap)
                turns.append(dh)
    mins = secs / 60
    print(f"  player-minutes {mins:.1f} | runs {n_runs} ({n_runs / max(mins, 1e-9):.2f} per player-minute) | second cuts {n_second} "
          f"({n_second / max(mins, 1e-9):.2f} per player-minute, {100 * n_second / max(n_runs, 1):.1f}% of runs) | gap median "
          f"{np.median(gaps) if gaps else float('nan'):.2f} s | turn median {np.median(turns) if turns else float('nan'):.0f} deg")


def footage():
    data = os.environ.get('ULT_DATA')
    if not data:
        sys.exit("footage_recuts.py footage: set ULT_DATA to the ult-data-1216 folder (its tools/ and tracks/)")
    sys.path.insert(0, os.path.join(data, 'tools'))
    from field import load
    R = os.path.join(data, 'tracks') + os.sep
    pairs = [('S1392', 'cal_1391'), ('T1825', 'cal_1825'), ('U1130', 'cal_1128'), ('S1370', 'cal_1370'), ('S2095', 'cal_2093'),
             ('T3575', 'cal_3575'), ('P1700', 'cal_1698'), ('P3980', 'cal_3975'), ('P5930', 'cal_5928'), ('P7590', 'cal_7588')]
    pieces = []
    for seg, cal in pairs:
        tr, _ = load(R + seg, R + cal + '.npy')
        for o in tr.values():
            if (np.abs(o['Y']) < 18.8).mean() > 0.95 and (np.abs(o['X']) < 52).mean() > 0.95 and o['team'] in 'WM':
                pieces.append((o['t'], o['X'], o['Y']))
    print("footage [S26] (both teams):")
    measure(pieces)


def sim(paths):
    sys.path.insert(0, HERE)
    from sim_footage import load
    for p in paths:
        tr = load(p)
        print(f"sim {p} (both teams, the footage's smoothing and pieces):")
        measure([(o['t'], o['X'], o['Y']) for o in tr.values()])


if __name__ == '__main__':
    if sys.argv[1] == 'footage':
        footage()
    else:
        sim(sys.argv[2:])
