#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse, os, re, subprocess

ap = argparse.ArgumentParser()
ap.add_argument('--dc', default=os.path.expanduser('~/bob-test/drive_c'))
ap.add_argument('--bin', default=os.path.expanduser('~/bob/build/bob'))
ap.add_argument('--out', default=os.path.expanduser('~/bob-gates/crawl'))
ap.add_argument('--max-runs', type=int, default=500)
ap.add_argument('--depth', type=int, default=3)
A = ap.parse_args()
GD = A.dc + '/Program Files/Rowan Software/Battle Of Britain'
os.makedirs(A.out + '/runs', exist_ok=True)
nruns = 0

def parse_last(txt):
    i = txt.rfind('[hittargets] menu rects:')
    if i < 0: return None
    out = []
    for ln in txt[i:].split('\n'):
        if not ln.startswith('[hittargets]'):
            if out or 'menu rects' not in ln: break
            continue
        m = re.match(r'\[hittargets\]\s+menu\[(\d+)\] = \((-?\d+),(-?\d+) (\d+)x(\d+)\)', ln)
        if m and int(m.group(4)) > 0: out.append(('menu%s' % m.group(1), m.group(1))); continue
        m = re.match(r'\[hittargets\]\s+id=(-?\d+)\s+rect=\((-?\d+),(-?\d+) (\d+)x(\d+)\)', ln)
        if m and int(m.group(4)) > 0 and int(m.group(5)) > 0 and int(m.group(1)) > 0:
            out.append(('#%s' % m.group(1), '#%s' % m.group(1)))
    return out

def run(steps, tag):
    global nruns
    nruns += 1
    secs = 30 + 6 * len(steps)
    log = '%s/runs/%s.log' % (A.out, tag)
    if not os.environ.get('GATES_ON_PO_SCREEN') and not os.environ.get('BOB_GATES_IN_CAGE'):
        os.environ.pop('WAYLAND_DISPLAY', None); os.environ.pop('DISPLAY', None)
    os.environ.setdefault('BOB_PLAYER_DIR', os.path.join(os.environ.get('BOB_GATES_DIR', os.path.expanduser('~/bob-gates')), 'player'))
    os.makedirs(os.environ['BOB_PLAYER_DIR'], exist_ok=True)
    env = dict(os.environ, BOB_RUN_INIT='1', BOB_FRONTEND='1', BOB_OLE_DRAW='1',
               BOB_DRIVE_C=A.dc, BOB_DUMP_HITTARGETS='1', BOB_NO_EXIT_PREFSAVE='1',
               BOB_SHOT_PATH='%s/runs/%s.ppm' % (A.out, tag))
    env['BOB_SHOT'] = str(120 * (len(steps) + 1) + 120)
    if steps: env['BOB_AUTOCLICK'] = ','.join(steps)
    with open(log, 'wb') as f:
        p = subprocess.run(['timeout', '-k', '5', '-s', 'INT', str(secs), A.bin], cwd=GD, env=env, stdout=f, stderr=subprocess.STDOUT)
    txt = open(log, 'rb').read().decode('latin-1')
    crash = txt.count('=== CRASH') + txt.count('Segmentation fault') + txt.count('Aborted')
    fired = txt.count('autoclick step') + txt.count('-> menu item')
    shot = '[hittargets] menu rects:' in txt
    if crash: state = 'CRASH'
    elif p.returncode == 0 and shot: state = 'ok'
    elif p.returncode in (124, 130, -2, 137): state = 'stalled' if fired < len(steps) else 'hang'
    else: state = 'exited(%d)' % p.returncode
    return state, parse_last(txt), fired, log

tsv = open(A.out + '/crawl.tsv', 'a')
state, top, _, _ = run([], 'main')
print('main targets:', [n for n, _ in top or []], flush=True)
frontier = [([], top, 'main')]
seen = {tuple(sorted(n for n, _ in top or []))}
for depth in range(A.depth):
    nxt = []
    for steps, targets, pdesc in frontier:
        for name, step in targets or []:
            if nruns >= A.max_runs: break
            path = steps + [step]
            tag = re.sub(r'[^A-Za-z0-9]+', '_', '%s_%s' % (pdesc, name))[-120:]
            st, after, fired, lg = run(path, tag)
            key = tuple(sorted(n for n, _ in after)) if after else ()
            new = bool(after) and key not in seen
            tsv.write('\t'.join(['%s > %s' % (pdesc, name), st, 'newscreen' if new else 'same', 'fired=%d/%d' % (fired, len(path)), os.path.basename(lg)]) + '\n'); tsv.flush()
            print('%-60s %-10s %-9s fired=%d/%d' % (('%s > %s' % (pdesc, name))[:60], st, 'newscreen' if new else 'same', fired, len(path)), flush=True)
            if st == 'ok' and new:
                seen.add(key); nxt.append((path, after, '%s > %s' % (pdesc, name)))
    frontier = nxt
print('=== CRAWL COMPLETE runs=%d screens=%d ===' % (nruns, len(seen)), flush=True)
