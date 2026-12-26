#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math, bisect
def spd(series, ts, t):
    j = bisect.bisect_right(ts, t) - 1; i = bisect.bisect_right(ts, t - 1.0) - 1
    if i < 0 or j <= i: return None
    a, b = series[i], series[j]; d = b[0] - a[0]
    return math.sqrt((b[1] - a[1]) ** 2 + (b[2] - a[2]) ** 2 + (b[3] - a[3]) ** 2) / d if d > 0.2 else None

def parse(path):
    objs = {}; names = {}; t = 0.0; hits = {}
    with open(path, 'r', encoding='latin-1') as f:
        for ln in f:
            if ln.startswith('#'):
                try: t = float(ln[1:])
                except ValueError: pass
                continue
            if ln.startswith('0,Event=Message|'):
                p = ln.split('|')
                if len(p) > 2 and 'hit by' in p[2]: hits[p[1]] = hits.get(p[1], 0) + 1
                continue
            if ',T=' not in ln: continue
            oid, rest = ln.split(',', 1)
            fld = rest.split(',')
            T = fld[0][2:].split('|')
            if len(T) < 9: continue
            try:
                alt, roll, pitch, yaw, u, v = float(T[2]), float(T[3]), float(T[4]), float(T[5]), float(T[6]), float(T[7])
            except ValueError: continue
            for x in fld[1:]:
                if x.startswith('Name='): names[oid] = x[5:].strip()
                if x.startswith('Color='): names[oid] = names.get(oid, '') + '/' + x[6:].strip()
            objs.setdefault(oid, []).append((t, u, v, alt, roll, pitch, yaw))
    return objs, names, hits

def at(series, t, i):
    while i + 1 < len(series) and series[i + 1][0] <= t: i += 1
    return i

def metrics(path):
    objs, names, hits = parse(path)
    red = [o for o in objs if 'Red' in names.get(o, '') and 'Bf-109' in names.get(o, '')]
    blue = [o for o in objs if 'Blue' in names.get(o, '') and len(objs[o]) > 100]
    if not red or not blue: return None
    r, b = objs[red[0]], objs[blue[0]]
    dt = 0.2; t = max(r[0][0], b[0][0]); tend = min(r[-1][0], b[-1][0])
    ir = ib = 0; astern = 0.0; track = 0.0; lowcirc = 0; turn = 0.0; lowc1k = 0; turn1k = 0.0; lowexp = 0.0; turnlow = 0.0; prevyaw = None; lowt = 0.0; minalt = 1e9; tlow = None
    rts = [x[0] for x in r]; bts = [x[0] for x in b]; sep = 0.0; sumR = 0.0; nR = 0; sumE = 0.0; nE = 0; maxR = 0.0; t0 = t
    while t <= tend:
        ir = at(r, t, ir); ib = at(b, t, ib)
        _, ru, rv, ra, rr, rp, ry = r[ir]; _, bu, bv, ba, br, bp, by = b[ib]
        dx, dy, dz = bu - ru, bv - rv, ba - ra
        R = math.sqrt(dx * dx + dy * dy + dz * dz) + 0.01
        cy, sy, cp, sp = math.cos(math.radians(ry)), math.sin(math.radians(ry)), math.cos(math.radians(rp)), math.sin(math.radians(rp))
        fx, fy, fz = sy * cp, cy * cp, sp
        aot = math.degrees(math.acos(max(-1, min(1, -(dx * fx + dy * fy + dz * fz) / R))))
        if R < 600 and aot < 60:
            astern += dt
            cyb, syb, cpb, spb = math.cos(math.radians(by)), math.sin(math.radians(by)), math.cos(math.radians(bp)), math.sin(math.radians(bp))
            if -(dx * syb * cpb + dy * cyb * cpb + dz * spb) / R > math.cos(math.radians(10)): track += dt
        minalt = min(minalt, ra)
        sumR += R; nR += 1
        if R > 1500: sep += dt
        if t - t0 > 30: maxR = max(maxR, R)
        vr, vb = spd(r, rts, t), spd(b, bts, t)
        if vr is not None and vb is not None: sumE += (ra + vr * vr / 19.62) - (ba + vb * vb / 19.62); nE += 1
        if ra < 500:
            lowt += dt
            if tlow is None: tlow = t
        if prevyaw is not None and ra < 500 and abs(rp) < 20:
            d = ry - prevyaw
            while d > 180: d -= 360
            while d < -180: d += 360
            turn += d
            if abs(turn) >= 360: lowcirc += 1; turn = 0.0
        else: turn = 0.0
        if prevyaw is not None and ra < 1000 and abs(rp) < 20:
            d = ry - prevyaw
            while d > 180: d -= 360
            while d < -180: d += 360
            turn1k += d; turnlow += abs(d) / 360.0
            if R < 1500 and aot < 90: lowexp += dt
            if abs(turn1k) >= 360: lowc1k += 1; turn1k = 0.0
        else: turn1k = 0.0
        prevyaw = ry
        t += dt
    rl = r[-1][3] < 8 or (b[-1][0] - r[-1][0]) > 2
    bl = b[-1][3] < 8 or (r[-1][0] - b[-1][0]) > 2
    return dict(f=path, dur=tend - r[0][0], astern=astern, track=track, lowcirc=lowcirc, lowc1k=lowc1k, turnlow=turnlow, lowexp=lowexp, low_s=lowt, tlow=tlow if tlow is not None else -1,
                minalt=minalt, hits109=hits.get(red[0], 0), hitsBlue=hits.get(blue[0], 0),
                lost109=int(rl), lostB=int(bl), gnd109=int(r[-1][3] < 8), gndB=int(b[-1][3] < 8),
                sep=sep, meanR=sumR / max(1, nR), dEs=sumE / max(1, nE), maxR=maxR)

KEYS = ['dur', 'astern', 'track', 'lowcirc', 'lowc1k', 'turnlow', 'lowexp', 'low_s', 'tlow', 'minalt', 'hits109', 'hitsBlue', 'lost109', 'lostB', 'gnd109', 'gndB', 'sep', 'meanR', 'dEs', 'maxR']
if __name__ == '__main__':
    import os
    rows = [m for m in (metrics(p) for p in sys.argv[1:] if os.path.exists(p)) if m]
    print('run'.ljust(26) + ''.join(k.rjust(9) for k in KEYS))
    for m in rows:
        parts = m['f'].rstrip('/').split('/')
        print((parts[-2] if len(parts) > 1 else parts[-1])[:26].ljust(26) + ''.join(('%9.1f' % m[k]) for k in KEYS))
    if rows:
        n = len(rows); print(('MEAN n=%d' % n).ljust(26) + ''.join(('%9.1f' % (sum(m[k] for m in rows) / n)) for k in KEYS))
