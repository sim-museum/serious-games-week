#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, re, math, statistics as st

host, join = sys.argv[1], sys.argv[2]
H = {}
send = {}
recv = {}
for l in open(host):
    if l.startswith('[host]'):
        f = l.split()
        tick = int(f[1].split('=')[1])
        pts = [tuple(map(float, p.split(','))) for p in f[7:21]]
        H[tick] = (pts, f[3], f[5].split('=')[1], float(f[6].split('=')[1]))
    elif l.startswith('[send]'):
        m = re.match(r'\[send\] tick=(\d+) wall_ms=([\d.]+) bytes=(\d+)', l)
        send[int(m[1])] = (float(m[2]), int(m[3]))
M = []
for l in open(join):
    if l.startswith('[mirror]'):
        f = l.split()
        rt = float(f[2].split('=')[1])
        pts = [tuple(map(float, p.split(','))) for p in f[4:18]]
        M.append((rt, pts, float(f[3].split('=')[1])))
    elif l.startswith('[recv]'):
        m = re.match(r'\[recv\] tick=(\d+) wall_ms=([\d.]+) from=(\S+)', l)
        recv[int(m[1])] = (float(m[2]), m[3])

print(f'host ticks logged {len(H)}, snapshots sent {len(send)}, received {len(recv)} ({100*len(recv)/max(1,len(send)):.0f}%), mirror frames {len(M)}')
peers = sorted(set(v[1] for v in recv.values()))
print('joiner saw snapshots from', peers)
lat = [recv[t][0] - send[t][0] for t in recv if t in send]
if lat:
    print(f'snapshot one-way latency ms: mean {st.mean(lat):.2f} median {st.median(lat):.2f} max {max(lat):.2f}')
ts = sorted(recv)
gaps = [recv[b][0] - recv[a][0] for a, b in zip(ts, ts[1:])]
if gaps:
    print(f'arrival interval ms: mean {st.mean(gaps):.2f} max {max(gaps):.2f}; sent interval ticks {st.mean([b-a for a,b in zip(ts,ts[1:])]):.2f} (1 tick = 8.33 ms)')
sizes = [v[1] for v in send.values()]
print(f'snapshot bytes: mean {st.mean(sizes):.0f} max {max(sizes)}')
errs = []
for rt, pts, _w in M:
    t0 = math.floor(rt)
    if t0 in H and t0 + 1 in H:
        f = rt - t0
        for i in range(14):
            a, b = H[t0][0][i], H[t0 + 1][0][i]
            tx, tz = a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f
            errs.append(math.hypot(pts[i][0] - tx, pts[i][1] - tz))
if errs:
    errs.sort()
    print(f'mirror vs host truth at the same tick (all players, {len(errs)} samples): mean {st.mean(errs)*100:.2f} cm, p95 {errs[int(.95*len(errs))]*100:.2f} cm, max {errs[-1]*100:.2f} cm')
lag = []
hw = sorted((H[t][3], t) for t in H)
import bisect
wl = [w for w, _ in hw]
lags = []
for rt, pts, w in M:
    k = bisect.bisect_left(wl, w)
    if 0 < k < len(wl):
        (w0, t0), (w1, t1) = hw[k - 1], hw[k]
        host_tick = t0 + (t1 - t0) * (w - w0) / max(1e-9, w1 - w0)
        lags.append((host_tick - rt) * 1000 / 120.0)
if lags:
    lags.sort()
    print(f'joiner picture behind the host (ms): median {lags[len(lags)//2]:.1f}, p95 {lags[int(.95*len(lags))]:.1f}, max {lags[-1]:.1f}  (snapshot interval {1000/60:.1f} ms)')
if M:
    print(f'render tick range {M[0][0]:.1f} .. {M[-1][0]:.1f}')
if len(sys.argv) > 3:
    a, b = int(sys.argv[3]), int(sys.argv[4])
    if a in H and b in H:
        d = [(math.hypot(H[b][0][i][0]-H[a][0][i][0], H[b][0][i][1]-H[a][0][i][1]), i) for i in range(14)]
        d.sort(reverse=True)
        print(f'host ticks {a}->{b}: biggest movers (id, m):', [(i, round(x,2)) for x, i in d[:4]])

ticks = sorted(H)
sx = {t: tuple(map(float, H[t][2].split(','))) for t in ticks}
for name, axis in (('stick right/left (x)', 0), ('stick up/down (z)', 1)):
    tot = [0.0] * 14
    n = 0
    for a, b in zip(ticks, ticks[1:]):
        s_ = sx[a]
        if abs(s_[axis]) > 0.5 and abs(s_[1 - axis]) < 0.5:
            n += 1
            sg = 1 if s_[axis] > 0 else -1
            for i in range(14):
                tot[i] += sg * (H[b][0][i][axis] - H[a][0][i][axis])
    if n:
        best = max(range(14), key=lambda i: tot[i])
        print(f'{name}: held {n} ticks; player {best} moved {tot[best]:.1f} m along it (next best {sorted(tot)[-2]:.1f} m)')
        import os
        team = list(range(0, 7)) if os.environ.get('JOIN_TEAM') == '0' else list(range(7, 14))
        jb = max(team, key=lambda i: tot[i])
        rest = sorted(tot[i] for i in team if i != jb)
        print(f'  within the joiner\'s team: player {jb} moved {tot[jb]:.1f} m along it, team-mates at most {rest[-1]:.1f} m'
              f' (median {rest[len(rest) // 2]:.1f} m)')

B1 = {}
for l in open(host):
    if l.startswith('[stk]'):
        f = l.split()
        t = int(f[1].split('=')[1])
        for x in f[2:]:
            if x.startswith('b1='):
                B1[t] = tuple(map(float, x[3:].split(',')))
if any(abs(v) > 0.5 for st_ in B1.values() for v in st_):
    pick = {}
    for name, S in (('pad 0', sx), ('pad 1 (b1)', B1)):
        best = None
        for axis in (0, 1):
            tot = [0.0] * 14
            n = 0
            for a, b in zip(ticks, ticks[1:]):
                if a not in S:
                    continue
                s_ = S[a]
                if abs(s_[axis]) > 0.5 and abs(s_[1 - axis]) < 0.5:
                    n += 1
                    sg = 1 if s_[axis] > 0 else -1
                    for i in range(14):
                        tot[i] += sg * (H[b][0][i][axis] - H[a][0][i][axis])
            if n:
                jb = max(range(0, 7), key=lambda i: tot[i])
                rest = sorted(tot[i] for i in range(0, 7) if i != jb)
                print(f'two pads, {name} stick {"xz"[axis]}: held {n} ticks; player {jb} moved {tot[jb]:.1f} m along it, team-mates at most {rest[-1]:.1f} m')
                if best is None or tot[jb] > best[1]:
                    best = (jb, tot[jb], rest[-1])
        pick[name] = best
    if all(pick.values()):
        a, b = pick['pad 0'], pick['pad 1 (b1)']
        ok = a[0] != b[0] and a[1] >= 3.0 and b[1] >= 3.0
        print(f'two pads: pad 0 steered player {a[0]}, pad 1 steered player {b[0]}: {"different (good)" if ok else "BAD"}')
        if not ok:
            sys.exit(1)
    else:
        print('two pads: a pad showed no stick window (BAD)')
        sys.exit(1)
