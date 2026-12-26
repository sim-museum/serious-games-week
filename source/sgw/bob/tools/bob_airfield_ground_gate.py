#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""AIRFIELD-GROUND-1217 gate: aircraft on airfields do not overlap and move purposefully.

usage: bob_airfield_ground_gate.py RUN.LOG [--from SECONDS] [--json OUT.json]

Reads the [gnd] (single aircraft within 10 m of the ground) and [gsag] (visible members of unexpanded aircraft groups on
an airfield) lines that BOB_GROUND_LOG=N prints every N sim ticks (25 ticks = 1 s), and checks every logged tick:

  overlap   no two ground aircraft closer than the sum of their radii (radius = half the type's real wingspan; a pair
            closer than that would have interpenetrating wings, whatever their headings);
  ground    no aircraft below the ground (agl < -0.5 m) and, at taxi speeds (< 12 m/s: a Ju 87 flies its final at 22-28 m/s), none hovering (agl > 3 m);
  purpose   no jitter: while an aircraft moves on the ground (1-40 m/s between two samples) its track does not
            reverse (> 120 deg turn between successive samples) and it does not move without its heading following
            (|track - heading| > 60 deg while faster than 2 m/s means sliding sideways or backwards);
            a group member never jumps more than 60 m between two 1 s samples (group re-layout teleports).

Exit 0 = pass, 1 = a check failed, 2 = nothing to check (no ground aircraft logged: a vacuous pass is a failure of the
test, not a pass of the code). Spans: period figures (m), by PlaneTypeSelect (FLYINIT.H)."""
import sys, re, math, json, collections

SPAN = {0: 11.23, 1: 11.23, 2: 12.19, 3: 12.19, 4: 11.99, 5: 17.17, 6: 9.87, 7: 16.25, 8: 13.8, 9: 18.0, 10: 18.25,
        11: 22.6, 12: 23.7}
NAME = {0: 'Spitfire', 1: 'Spitfire', 2: 'Hurricane', 3: 'Hurricane', 4: 'Defiant', 5: 'Blenheim', 6: 'Bf 109',
        7: 'Bf 110', 8: 'Ju 87', 9: 'Do 17', 10: 'Ju 88', 11: 'He 111', 12: 'He 59'}
TICKS_PER_S = 25.0

args = sys.argv[1:]
if not args:
    print(__doc__); sys.exit(2)
log = args[0]
t_from = float(args[args.index('--from') + 1]) if '--from' in args else 0.0
jout = args[args.index('--json') + 1] if '--json' in args else None

kv = re.compile(r'(\w+)=(-?\d+)')
ticks = collections.defaultdict(list)
for line in open(log, errors='replace'):
    if line.startswith('[gnd] ') or line.startswith('[gsag] '):
        d = {k: int(v) for k, v in kv.findall(line)}
        if d['f'] / TICKS_PER_S < t_from:
            continue
        if line.startswith('[gnd] ') and d.get('mc') == 39:
            continue
        if line.startswith('[gnd] '):
            key, agl = ('ac', d['id']), d['agl']
        else:
            key, agl = ('sag', d['id'], d['k']), d.get('aglc', d.get('agl'))
        ticks[d['f']].append((key, d['pt'], d['x'] / 100.0, d['z'] / 100.0, None if agl is None else agl / 100.0,
                              (d['hdg'] % 65536) * 360.0 / 65536.0, d['v'] / 10000.0))

if not ticks:
    print('NO GROUND AIRCRAFT LOGGED (run with BOB_GROUND_LOG=N near an airfield): cannot judge'); sys.exit(2)

fails = collections.Counter(); examples = collections.defaultdict(list)
def fail(kind, msg):
    fails[kind] += 1
    if len(examples[kind]) < 8: examples[kind].append(msg)

frames = sorted(ticks)
npairs = 0; minsep = None
for f in frames:
    rows = ticks[f]
    for i in range(len(rows)):
        ki, pi, xi, zi = rows[i][:4]
        for j in range(i + 1, len(rows)):
            kj, pj, xj, zj = rows[j][:4]
            dx, dz = xi - xj, zi - zj
            if abs(dx) > 40 or abs(dz) > 40:
                continue
            d = math.hypot(dx, dz); need = 0.5 * (SPAN.get(pi, 12) + SPAN.get(pj, 12))
            npairs += 1
            if minsep is None or d - need < minsep[0]:
                minsep = (d - need, f, ki, kj, d, need)
            if d < need:
                fail('overlap', f't={f/TICKS_PER_S:.1f}s {ki} ({NAME.get(pi,pi)}) and {kj} ({NAME.get(pj,pj)}) '
                                f'{d:.1f} m apart, need {need:.1f} m')
    for (k, pt, x, z, agl, hdg, v) in rows:
        if agl is not None:
            if agl < -0.5:
                fail('ground', f't={f/TICKS_PER_S:.1f}s {k} below the ground: agl {agl:.2f} m')
            if agl > 3.0 and v < 12:
                fail('ground', f't={f/TICKS_PER_S:.1f}s {k} hovering at taxi speed: agl {agl:.2f} m v {v:.1f} m/s')

tracks = collections.defaultdict(list)
for f in frames:
    for (k, pt, x, z, agl, hdg, v) in ticks[f]:
        tracks[k].append((f, x, z, hdg, v, agl))
moving = 0
for k, tr in tracks.items():
    prev_trk = None
    for a, b in zip(tr, tr[1:]):
        dt = (b[0] - a[0]) / TICKS_PER_S
        if dt <= 0 or dt > 5:
            prev_trk = None; continue
        dx, dz = b[1] - a[1], b[2] - a[2]; sp = math.hypot(dx, dz) / dt
        if k[0] == 'sag' and math.hypot(dx, dz) > 60:
            fail('jump', f't={b[0]/TICKS_PER_S:.1f}s group member {k} jumped {math.hypot(dx,dz):.0f} m in {dt:.1f} s')
        if sp < 1.0 or sp > 40.0:
            prev_trk = None; continue
        if k[0] == 'ac' and ((a[5] is not None and a[5] > 4.0) or (b[5] is not None and b[5] > 4.0)):
            prev_trk = None; continue
        moving += 1
        trk = math.degrees(math.atan2(dx, dz)) % 360
        if prev_trk is not None:
            turn = abs((trk - prev_trk + 180) % 360 - 180)
            if turn > 120:
                fail('jitter', f't={b[0]/TICKS_PER_S:.1f}s {k} reversed its track by {turn:.0f} deg at {sp:.1f} m/s')
        if sp > 2.0 and k[0] == 'ac':
            slip = abs((trk - b[3] + 180) % 360 - 180)
            if slip > 60:
                fail('jitter', f't={b[0]/TICKS_PER_S:.1f}s {k} moving {slip:.0f} deg off its heading at {sp:.1f} m/s')
        prev_trk = trk

span_s = (frames[-1] - frames[0]) / TICKS_PER_S
nac = len(tracks)
print(f'{log}: {len(frames)} logged ticks over {span_s:.0f} s, {nac} ground aircraft '
      f'({sum(1 for k in tracks if k[0]=="ac")} single, {sum(1 for k in tracks if k[0]=="sag")} group members), '
      f'{npairs} near pairs checked, {moving} moving samples')
if minsep:
    print(f'  closest pair: {minsep[2]} / {minsep[3]} {minsep[4]:.1f} m apart (need {minsep[5]:.1f} m) at t={minsep[1]/TICKS_PER_S:.1f}s')
for kind in ('overlap', 'ground', 'jitter', 'jump'):
    print(f'  {kind}: {fails[kind]} ' + ('FAIL' if fails[kind] else 'ok'))
    for e in examples[kind]:
        print('     ', e)
if jout:
    json.dump({'ticks': len(frames), 'aircraft': nac, 'fails': dict(fails), 'examples': examples,
               'closest': minsep and [minsep[4], minsep[5]]}, open(jout, 'w'), indent=1)
sys.exit(1 if sum(fails.values()) else 0)
