#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, math, bisect, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bob_duel_metrics import parse, spd

def nose(y, p):
    cy, sy, cp, sp = math.cos(math.radians(y)), math.sin(math.radians(y)), math.cos(math.radians(p)), math.sin(math.radians(p))
    return sy * cp, cy * cp, sp

def states(log, rid):
    if not os.path.exists(log): return None
    st = {}; ph = 0; weave = False; n = 0
    pat = re.compile(r'^\[fai\] id=(\d+) nat=\d+ man=(\d+)')
    for ln in open(log, encoding='latin-1'):
        if ln.startswith('[edef]') and (' id=%d ' % rid) in ln:
            m = re.search(r' ph=(\d)', ln)
            if m: ph = int(m.group(1))
            m = re.search(r' -> (\d) \(', ln)
            if m: ph = int(m.group(1))
            if ' WEAVE ' in ln: weave = (' WEAVE hard' in ln or ' WEAVE check' in ln)
            if ' OUT (' in ln: weave = False
            continue
        m = pat.match(ln)
        if not m or int(m.group(1)) != rid: continue
        man = int(m.group(2)); n += 1
        if man in (27, 62): k = 'att'
        elif man == 141: k = {0: 'weave' if weave else 'ext', 1: 'bunt', 2: 'bunt', 3: 'brk', 4: 'brk'}.get(ph, 'ext')
        elif man == 142: k = 'pan'
        else: k = 'oth'
        st[k] = st.get(k, 0) + 1
    return st

def run(d):
    path = os.path.join(d, 'acmi.txt')
    if not os.path.exists(path): return None
    objs, names, hits = parse(path)
    red = [o for o in objs if 'Red' in names.get(o, '') and 'Bf-109' in names.get(o, '')]
    blue = [o for o in objs if 'Blue' in names.get(o, '') and len(objs[o]) > 100] or \
           sorted([o for o in objs if o not in red and len(objs[o]) > 100], key=lambda o: -len(objs[o]))
    if not red or not blue: return None
    r, b = objs[red[0]], objs[blue[0]]; rts = [x[0] for x in r]; bts = [x[0] for x in b]
    get = lambda s, ts, t: s[max(0, bisect.bisect_right(ts, t) - 1)]
    dt = 0.2; t = max(r[0][0], b[0][0]) + 2.0; tend = min(r[-1][0], b[-1][0])
    Z = {'fire': [0.0, 0, 0], 'close': [0.0, 0, 0], 'none': [0.0, 0, 0]}
    track = 0.0; prevR = None; lastSide = 0; lastSideT = -99; pt = None; pdir = 0; pext = None
    vs = []; es = []; t0 = t
    while t <= tend:
        _, ru, rv, ra, rr, rp, ry = get(r, rts, t); _, bu, bv, ba, br, bp, by = get(b, bts, t)
        dx, dy, dz = bu - ru, bv - rv, ba - ra; R = math.sqrt(dx * dx + dy * dy + dz * dz) + .01
        fx, fy, fz = nose(ry, rp); gx, gy, gz = nose(by, bp)
        aot = math.degrees(math.acos(max(-1, min(1, -(dx * fx + dy * fy + dz * fz) / R))))
        nz = math.degrees(math.acos(max(-1, min(1, -(dx * gx + dy * gy + dz * gz) / R))))
        clo = (prevR - R) / dt if prevR is not None else 0.0; prevR = R
        z = 'fire' if (R < 600 and aot < 45 and nz < 10) else 'close' if (R < 1200 and aot < 60 and nz < 20 and clo > 2.0) else 'none'
        Z[z][0] += dt
        if R < 600 and nz < 3: track += dt
        side = 1 if rr > 15 else -1 if rr < -15 else 0
        if side and side != lastSide:
            if lastSide and t - lastSideT < 8.0: Z[z][1] += 1
            lastSide = side
        if side: lastSideT = t
        if pt is None: pt = rp; pext = rp
        else:
            dirn = 1 if rp > pt + 0.3 else -1 if rp < pt - 0.3 else 0
            if dirn and dirn != pdir:
                if pdir and abs(pt - pext) >= 4.0: Z[z][2] += 1
                pext = pt; pdir = dirn
            pt = rp
        v = spd(r, rts, t)
        if v is not None and t - t0 >= 18.0: vs.append(v); es.append(ra + v * v / 19.62)
        t += dt
    rid = int(red[0], 16)
    st = states(os.path.join(d, 'run.log'), rid)
    return Z, track, hits.get(red[0], 0), vs, es, st, tend

def main():
    print('%-22s %6s | %6s %5s %5s | %6s %5s %5s | %6s %5s %5s | %5s %4s | %5s %5s %6s %6s | %s' % ('run', 'dur', 'none s', 'rol/m', 'pit/m', 'clos s', 'rol/m', 'pit/m',
          'fire s', 'rol/m', 'pit/m', 'track', 'hits', 'v', 'dv', 'Es', 'dEs', 'states s (att ext weave bunt brk pan oth)'))
    for d in sys.argv[1:]:
        o = run(d)
        if not o: print('%-22s no duel' % os.path.basename(d.rstrip('/'))); continue
        Z, track, hits, vs, es, st, dur = o
        pm = lambda k, i: (60.0 * Z[k][i] / Z[k][0]) if Z[k][0] > 1 else 0.0
        mv = sum(vs) / len(vs) if vs else 0; me = sum(es) / len(es) if es else 0
        sts = ' '.join('%d' % (st.get(k, 0) if st else -1) for k in ('att', 'ext', 'weave', 'bunt', 'brk', 'pan', 'oth'))
        print('%-22s %6.0f | %6.0f %5.1f %5.1f | %6.0f %5.1f %5.1f | %6.0f %5.1f %5.1f | %5.1f %4d | %5.0f %5.0f %6.0f %6.0f | %s' % (os.path.basename(d.rstrip('/')), dur,
              Z['none'][0], pm('none', 1), pm('none', 2), Z['close'][0], pm('close', 1), pm('close', 2), Z['fire'][0], pm('fire', 1), pm('fire', 2),
              track, hits, mv, (vs[-1] - vs[0]) if vs else 0, me, (es[-1] - es[0]) if es else 0, sts))

if __name__ == '__main__': main()
