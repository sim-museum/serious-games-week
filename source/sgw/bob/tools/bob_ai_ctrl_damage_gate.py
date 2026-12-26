#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import re, sys, argparse


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('log'); ap.add_argument('--expect', required=True, choices=['run', 'bail', 'land', 'panic', 'none', 'dive', 'nodive', 'forced', 'water'])
    ap.add_argument('--id', type=int, default=None); ap.add_argument('--max-n-p2p', type=float, default=1.5)
    ap.add_argument('--max-vs-p2p', type=float, default=12.0); ap.add_argument('--span', type=float, default=120.0)
    ap.add_argument('--floor', type=float, default=600.0)
    a = ap.parse_args()
    dec, frames = [], []
    with open(a.log, 'rb') as f:
        for raw in f:
            if raw.startswith(b'[ai-ctrl-damage]'):
                dec.append(raw.decode('latin-1').rstrip())
            elif raw.startswith(b'[cdtr]'):
                kv = dict(p.split('=', 1) for p in raw.decode('latin-1').split()[1:] if '=' in p)
                frames.append(kv)
    for d in dec:
        print(d)
    if not dec:
        print('FAIL: no [ai-ctrl-damage] line (reaction not run, or BOB_TRACE_CTRLDMG unset)'); return 2
    txt = '\n'.join(dec)
    ok = True
    def need(cond, msg):
        nonlocal ok
        print(('ok   ' if cond else 'FAIL ') + msg); ok = ok and cond
    if a.expect == 'run':
        need('decision RUN FOR HOME' in txt, 'decision RUN FOR HOME')
        need('BAILS OUT' not in txt, 'no bail-out')
    elif a.expect == 'bail':
        need('BAILS OUT' in txt, 'bails out')
        need(' OUT:' in txt or 'out at once' in txt, 'pilot out of the aircraft')
    elif a.expect == 'land':
        need('STEER FOR LAND' in txt, 'steers for land first')
        need('BAILS OUT over land' in txt, 'bails out over land')
    elif a.expect == 'panic':
        need('PANICKING' in txt, 'panicking pilot logged')
        m = re.search(r'PANICKING.*\n', txt + '\n'); first_dec = re.search(r'decision ', txt)
        need(not first_dec or (m and m.start() < first_dec.start()), 'no plan while panicking (any plan comes after the panic)')
    elif a.expect in ('dive', 'nodive'):
        need('decision RUN FOR HOME' in txt or 'STEER FOR LAND' in txt, 'a plan (RUN FOR HOME / STEER FOR LAND)')
        if a.expect == 'nodive':
            need(' DIVE ' not in txt, 'no dive')
        else:
            need(' DIVE ' in txt, 'dives (a bandit behind him, pitch authority, height)')
            need(' PULL OUT ' in txt, 'pulls out')
            lv = [float(x) for x in re.findall(r' LEVEL at (\d+) m', txt)]
            need(bool(lv) and min(lv) >= a.floor - 50.0, 'levels out at or above the floor: %s m (floor %.0f)' % (lv, a.floor))
    elif a.expect == 'forced':
        need('FORCED LANDING' in txt, 'forced landing')
        need('BAILS OUT' not in txt, 'no bail-out')
    elif a.expect == 'water':
        need('WATER LANDING' in txt, 'controlled water landing')
        need('BAILS OUT' not in txt, 'no bail-out')
    elif a.expect == 'none':
        need('decision' not in txt and 'BAILS OUT' not in txt, 'no decision')
    dives = []
    for m in re.finditer(r't=([\d.]+) id=\d+ (DIVE|LEVEL)', txt):
        if m.group(2) == 'DIVE':
            dives.append([float(m.group(1)), 1e9])
        elif dives:
            dives[-1][1] = float(m.group(1)) + 5.0
    if a.expect in ('run', 'dive', 'nodive'):
        m = re.search(r't=([\d.]+) id=(\d+) decision RUN FOR HOME', txt)
        if m:
            t0 = float(m.group(1)) + 10.0; ident = a.id if a.id is not None else int(m.group(2))
            fr = [(float(k['t']), float(k['n']), float(k['vy']), int(k['fman']), float(k['alt']), int(k['mc'])) for k in frames if int(k['id']) == ident and float(k['t']) >= t0 and float(k['t']) < t0 + a.span]
            need(len(fr) > 100, 'frames traced after the decision: %d' % len(fr))
            w = t0
            while w < t0 + a.span and fr:
                seg = sorted(x for x in fr if w <= x[0] < w + 30.0)
                if any(d0 < w + 30.0 and d1 > w for d0, d1 in dives):
                    print('skip %.0f-%.0f s: his dive and its pull-out' % (w, w + 30))
                elif any(x[3] == 140 for x in seg):
                    print('skip %.0f-%.0f s: a panic episode flies him (the PO exception)' % (w, w + 30))
                elif any(x[5] in (1, 8, 9, 10, 11, 17) for x in seg):
                    print('skip %.0f-%.0f s: shot down (the game death sequence) or out of the fight' % (w, w + 30))
                elif seg and min(x[4] for x in seg) < 30.0:
                    print('skip %.0f-%.0f s: on the ground / in the sea' % (w, w + 30))
                elif len(seg) > 50:
                    def p2p(v):
                        v = sorted(v); return v[int(0.98 * (len(v) - 1))] - v[int(0.02 * (len(v) - 1))]
                    pn, pv = p2p([s[1] for s in seg]), p2p([s[2] for s in seg])
                    need(pn < a.max_n_p2p and pv < a.max_vs_p2p, 't %.0f-%.0f s: load factor swing %.2f g (< %.1f), vertical speed swing %.1f m/s (< %.0f)' % (w, w + 30, pn, a.max_n_p2p, pv, a.max_vs_p2p))
                w += 30.0
    print('RESULT', 'PASS' if ok else 'FAIL')
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
