#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os, re, sys
from PIL import Image, ImageFilter, ImageChops, ImageStat

out = sys.argv[1]
names = open(os.path.join(out, 'names.txt')).read().split()
MAD_MAX = float(os.environ.get('MAD_MAX', '6'))
CHG_MAX = float(os.environ.get('CHG_MAX', '0.003'))


def sessions(arm):
    log = os.path.join(out, arm, 'run.log')
    if not os.path.exists(log):
        return []
    res, cur, steps = [], None, []
    shots = []
    for line in open(log, errors='replace'):
        m = re.match(r'\[cam\] step (\d+) at frame (\d+)', line)
        if m:
            k, f = int(m.group(1)), int(m.group(2))
            if k == 0:
                steps = []
                res.append(steps)
            steps.append((k, f))
            continue
        m = re.match(r'\[shot3d\] frame (\d+) -> (\S+)', line)
        if m:
            shots.append((int(m.group(1)), m.group(2)))
    out_s = []
    for st in res:
        d = {}
        for i, (k, f) in enumerate(st):
            if i + 1 >= len(st):
                break
            nf = st[i + 1][1]
            c = [(fr, p) for fr, p in shots if f < fr < nf - 5 and os.path.exists(p)]
            if c:
                d[k] = max(c)[1]
        out_s.append(d)
    return out_s


def ground(path):
    im = Image.open(path).convert('RGB').resize((960, 540), Image.BILINEAR)
    return im.crop((0, 216, 960, 540))


def stroke(im):
    L = im.convert('L')
    med = L.filter(ImageFilter.MedianFilter(9))
    lp, mp, cp = L.load(), med.load(), im.load()
    w, h = L.size
    n = 0
    for y in range(0, h, 2):
        for x in range(0, w, 2):
            l = lp[x, y]
            if l > 120 and l - mp[x, y] >= 28:
                r, g, b = cp[x, y]
                if max(r, g, b) - min(r, g, b) < 45:
                    n += 1
    return n / float(((w + 1) // 2) * ((h + 1) // 2))


def mad(a, b):
    return sum(ImageStat.Stat(ImageChops.difference(a, b)).mean) / 3.0


def changed(a, b):
    d = ImageChops.difference(a.convert('L'), b.convert('L')).point(lambda v: 255 if v > 12 else 0)
    return ImageStat.Stat(d).mean[0] / 255.0


main = sessions('main')
rep = sessions('replay')
print('sessions: main %d (flight + replay after it), replay %d' % (len(main), len(rep)))
F = main[0] if main else {}
arms = [('D', main[1] if len(main) > 1 else {}), ('P1', rep[0] if rep else {}), ('P2', rep[1] if len(rep) > 1 else {})]
fail, compared = 0, 0
for k, n in enumerate(names):
    if n == 'warmup':
        continue
    ref, refname = (F, 'F') if k in F else ((arms[1][1], 'P1') if k in arms[1][1] else (None, None))
    if ref is None:
        print('%-10s no reference picture' % n)
        continue
    gr = ground(ref[k]); sr = stroke(gr)
    line = '%-10s %s stroke %.4f' % (n, refname, sr)
    tiles = [gr]
    for an, a in arms:
        if k not in a or (an == refname):
            continue
        g = ground(a[k]); sa = stroke(g); d = mad(g, gr); c = changed(g, gr)
        bad = sa > 2 * sr + 0.002 or d > MAD_MAX or c > CHG_MAX
        line += ' | %s stroke %.4f mad %5.1f chg %.4f%s' % (an, sa, d, c, ' FAIL' if bad else '')
        fail |= bad
        compared += 1
        tiles.append(g)
    print(line)
    sheet = Image.new('RGB', (960, 324 * len(tiles)))
    for i, g in enumerate(tiles):
        sheet.paste(g, (0, 324 * i))
    sheet.save(os.path.join(out, '%s_%s.png' % (n, '_'.join([refname] + [an for an, a in arms if k in a and an != refname]))))
if not compared:
    print('### NOTHING CAPTURED: no pose had both a reference and a replay picture (see the arms\' run.log)')
    sys.exit(2)
print('### REPLAY ROADS GATE: %s (%d replay pictures compared)' % ('FAIL' if fail else 'PASS', compared))
sys.exit(1 if fail else 0)
