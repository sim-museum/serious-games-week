#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math, bisect, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bob_duel_metrics import parse, spd

def f(y, p):
    return (math.sin(math.radians(y)) * math.cos(math.radians(p)), math.cos(math.radians(y)) * math.cos(math.radians(p)), math.sin(math.radians(p)))

def main():
    path = sys.argv[1]; STEP = float(sys.argv[2]) if len(sys.argv) > 2 else 2.0
    objs, names, hits = parse(path)
    ht = []; t = 0.0
    for ln in open(path, encoding='latin-1'):
        if ln.startswith('#'):
            try: t = float(ln[1:])
            except ValueError: pass
        elif ln.startswith('0,Event=Message|') and 'hit by' in ln: ht.append((t, ln.split('|')[1]))
    red = [o for o in objs if 'Red' in names.get(o, '') and 'Bf-109' in names.get(o, '')][0]
    blue = [o for o in objs if 'Blue' in names.get(o, '') and len(objs[o]) > 100][0]
    r, b = objs[red], objs[blue]; rts = [x[0] for x in r]; bts = [x[0] for x in b]
    get = lambda s, ts, t: s[max(0, bisect.bisect_right(ts, t) - 1)]
    t = max(r[0][0], b[0][0]); tend = min(r[-1][0], b[-1][0])
    while t <= tend:
        _, ru, rv, ra, rr, rp, ry = get(r, rts, t); _, bu, bv, ba, br, bp, by = get(b, bts, t)
        dx, dy, dz = bu - ru, bv - rv, ba - ra; R = math.sqrt(dx * dx + dy * dy + dz * dz) + .01
        fx, fy, fz = f(ry, rp); gx, gy, gz = f(by, bp)
        aot = math.degrees(math.acos(max(-1, min(1, -(dx * fx + dy * fy + dz * fz) / R))))
        nb = math.degrees(math.acos(max(-1, min(1, -(dx * gx + dy * gy + dz * gz) / R))))
        vr = spd(r, rts, t) or 0; vb = spd(b, bts, t) or 0
        nh = sum(1 for (tt, who) in ht if t - STEP < tt <= t and who == red); nhb = sum(1 for (tt, who) in ht if t - STEP < tt <= t and who != red)
        print('%6.1f R=%5.0f 109 a=%5.0f v=%3.0f p=%4.0f r=%4.0f | B a=%5.0f v=%3.0f | aot=%3.0f nose=%3.0f%s%s' % (t, R, ra, vr, rp, rr, ba, vb, aot, nb,
              ' HIT109x%d' % nh if nh else '', ' HITBx%d' % nhb if nhb else ''))
        t += STEP

if __name__ == '__main__':
    main()
