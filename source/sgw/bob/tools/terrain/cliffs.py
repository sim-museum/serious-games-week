#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terrlib

PIPE = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'pipeline')
DL = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'dl')

CORRIDOR = 350.0
STEP = 20.0
TOP_IN = 400.0
CHUNK = 500.0
DOVER_BOX = (370542.0, 377949.0, 313540.0, 317153.0)

STRETCHES = [
    ('warren', 'Folkestone Warren to Shakespeare Cliff', 'chalk above the Warren landslip; Abbot\'s Cliff and Shakespeare Cliff',
     [(51.0905, 1.2040), (51.0950, 1.2230), (51.0995, 1.2400), (51.1045, 1.2600), (51.1090, 1.2790), (51.1115, 1.2900)]),
    ('foreland', 'Langdon Cliffs to Kingsdown', 'South Foreland, St Margaret\'s; the cliffs end at Kingsdown',
     [(51.1320, 1.3400), (51.1370, 1.3580), (51.1400, 1.3720), (51.1470, 1.3830), (51.1580, 1.3920), (51.1700, 1.3990),
      (51.1840, 1.4040)]),
    ('thanet', 'Isle of Thanet', 'Cliftonville, Foreness, the North Foreland, Broadstairs, Ramsgate, Pegwell',
     [(51.3925, 1.3950), (51.3945, 1.4150), (51.3935, 1.4330), (51.3840, 1.4470), (51.3740, 1.4490), (51.3650, 1.4450),
      (51.3560, 1.4430), (51.3450, 1.4320), (51.3340, 1.4250), (51.3290, 1.4080), (51.3260, 1.3920)]),
    ('rottingdean', 'Black Rock to Newhaven', 'Ovingdean, Rottingdean, Saltdean, Peacehaven',
     [(50.8150, -0.1000), (50.8070, -0.0750), (50.8000, -0.0580), (50.7975, -0.0400), (50.7930, -0.0150), (50.7900, 0.0050),
      (50.7860, 0.0300), (50.7840, 0.0450)]),
    ('sevensisters', 'Seaford Head, the Seven Sisters and Beachy Head', 'Seaford Head, Haven Brow to Went Hill, Belle Tout, Beachy Head',
     [(50.7650, 0.1130), (50.7590, 0.1280), (50.7600, 0.1450), (50.7590, 0.1580), (50.7530, 0.1720), (50.7470, 0.1900),
      (50.7430, 0.2020), (50.7380, 0.2200), (50.7345, 0.2400), (50.7400, 0.2580), (50.7520, 0.2730)]),
    ('needles', 'The Needles to Freshwater Bay', 'Isle of Wight chalk: Scratchell\'s Bay, Tennyson Down, Freshwater Bay',
     [(50.6625, -1.5860), (50.6640, -1.5600), (50.6660, -1.5350), (50.6690, -1.5150)]),
    ('culver', 'Culver Cliff', 'Isle of Wight chalk at Whitecliff Bay',
     [(50.6650, -1.1030), (50.6680, -1.0950), (50.6730, -1.0910)]),
    ('oldharry', 'Ballard Down and Old Harry', 'Purbeck chalk: Ballard Cliff, Handfast Point',
     [(50.6250, -1.9420), (50.6330, -1.9370), (50.6420, -1.9230), (50.6450, -1.9300)]),
    ('blancnez', 'Cap Blanc-Nez', 'the chalk from Sangatte to Escalles',
     [(50.9376, 1.7272), (50.9329, 1.7196), (50.9286, 1.7129), (50.9254, 1.7062), (50.9223, 1.6994)]),
    ('albatre', 'Cap de la Heve to Ault', 'the chalk coast of the Pays de Caux and the Vimeu: Etretat, Fecamp, Dieppe, Le Treport',
     [(49.5130, 0.0680), (49.5500, 0.0900), (49.6000, 0.1100), (49.6650, 0.1580), (49.7080, 0.1960), (49.7380, 0.3150),
      (49.7640, 0.3640), (49.8100, 0.4900), (49.8550, 0.6000), (49.8740, 0.7120), (49.8770, 0.8000), (49.9050, 0.9300),
      (49.9190, 1.0300), (49.9300, 1.0800), (49.9400, 1.1200), (49.9650, 1.1900), (50.0000, 1.2600), (50.0300, 1.3100),
      (50.0450, 1.3400), (50.0630, 1.3700), (50.0700, 1.3900), (50.1000, 1.4500)]),
]

HARBOURS = [
    ('folkestone', 51.0790, 1.1900, 700.0), ('dover', 51.1185, 1.3260, 1500.0), ('ramsgate', 51.3275, 1.4190, 700.0),
    ('broadstairs', 51.3585, 1.4400, 250.0), ('margate', 51.3900, 1.3830, 700.0), ('newhaven', 50.7860, 0.0580, 900.0),
    ('brighton', 50.8197, -0.1366, 900.0), ('eastbourne', 50.7663, 0.2908, 900.0), ('calais', 50.9680, 1.8600, 2000.0),
    ('le_havre', 49.4850, 0.1050, 2500.0), ('fecamp', 49.7650, 0.3700, 700.0), ('st_valery', 49.8710, 0.7120, 500.0),
    ('dieppe', 49.9280, 1.0850, 1000.0), ('le_treport', 50.0620, 1.3720, 700.0), ('yport', 49.7380, 0.3150, 250.0),
]


class Sea:
    def __init__(self):
        at, px = terrlib.load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
        self.at, self.res, self.top = at, 1310.72 / px, 512 * 1310.72
        self.win = None

    def window(self, u0, u1, v0, v1):
        from scipy import ndimage
        res, TOP = self.res, self.top
        c0, c1 = max(int(u0 / res) - 4, 0), min(int(u1 / res) + 5, self.at.shape[1])
        r0, r1 = max(int((TOP - v1) / res) - 4, 0), min(int((TOP - v0) / res) + 5, self.at.shape[0])
        A = (self.at[r0:r1, c0:c1] & 0x1F) == 20
        self.win = (c0, r0, ndimage.gaussian_filter(A.astype(float), 1.0))

    def __call__(self, u, v):
        c0, r0, S = self.win
        x = np.asarray(u) / self.res - c0 - 0.5; y = (self.top - np.asarray(v)) / self.res - r0 - 0.5
        i = np.clip(np.floor(x).astype(int), 0, S.shape[1] - 2); j = np.clip(np.floor(y).astype(int), 0, S.shape[0] - 2)
        fx = np.clip(x - i, 0, 1); fy = np.clip(y - j, 0, 1)
        return (S[j, i] * (1 - fx) * (1 - fy) + S[j, i + 1] * fx * (1 - fy) + S[j + 1, i] * (1 - fx) * fy + S[j + 1, i + 1] * fx * fy)


def polyline_near(P, u, v):
    best, st, acc = 1e18, 0.0, 0.0
    for k in range(len(P) - 1):
        a, b = P[k], P[k + 1]; d = b - a; L2 = float(d @ d); L = math.sqrt(L2)
        t = min(max(((u - a[0]) * d[0] + (v - a[1]) * d[1]) / L2, 0.0), 1.0)
        dd = math.hypot(u - a[0] - t * d[0], v - a[1] - t * d[1])
        if dd < best:
            best, st = dd, acc + t * L
        acc += L
    return best, st, acc


def pier_circles(path):
    out = []
    if path and os.path.exists(path):
        for line in open(path):
            p = line.split()
            if len(p) >= 6 and p[0] == 'landmark' and 'pier' in p[1]:
                out.append((float(p[2]), float(p[3]), float(p[5]) + 150.0))
    return out


def split(P, max_m=6000.0):
    out, cur, st0, acc = [], [P[0]], 0.0, 0.0
    for k in range(1, len(P)):
        L = float(np.hypot(*(P[k] - P[k - 1])))
        if len(cur) > 1 and acc + L - st0 > max_m:
            out.append((np.array(cur), st0)); cur, st0 = [P[k - 1]], acc
        cur.append(P[k]); acc += L
    out.append((np.array(cur), st0))
    return out


def fit_shift(sea, P, reach=2400.0):
    from scipy import ndimage
    res, TOP = sea.res, sea.top
    u0, u1 = P[:, 0].min() - reach - 700, P[:, 0].max() + reach + 700
    v0, v1 = P[:, 1].min() - reach - 700, P[:, 1].max() + reach + 700
    c0, r0 = max(int(u0 / res), 0), max(int((TOP - v1) / res), 0)
    A = (sea.at[r0:int((TOP - v0) / res) + 1, c0:int(u1 / res) + 1] & 0x1F) == 20
    big = ndimage.uniform_filter(A.astype(float), 9) >= 0.3
    edge = A & big & ~ndimage.binary_erosion(A, border_value=1)
    edge &= ndimage.binary_dilation(~A, iterations=1)
    D = ndimage.distance_transform_edt(~edge) * res
    pts = []
    for k in range(len(P) - 1):
        L = float(np.hypot(*(P[k + 1] - P[k]))); n = max(int(L / 50.0), 1)
        for t in np.arange(n) / n:
            pts.append(P[k] + t * (P[k + 1] - P[k]))
    pts.append(P[-1]); Q = np.array(pts)
    def score(du, dv):
        c = np.clip(((Q[:, 0] + du) / res - c0).astype(int), 0, D.shape[1] - 1)
        r = np.clip(((TOP - Q[:, 1] - dv) / res - r0).astype(int), 0, D.shape[0] - 1)
        d = np.minimum(D[r, c], 600.0)
        return d.mean() + 0.05 * math.hypot(du, dv), float(np.median(d))
    best = min((score(du, dv)[0], du, dv) for du in np.arange(-reach, reach + 1, 80) for dv in np.arange(-reach, reach + 1, 80))
    b = min((score(best[1] + a, best[2] + c)[0], best[1] + a, best[2] + c) for a in np.arange(-80, 81, 20) for c in np.arange(-80, 81, 20))
    return float(b[1]), float(b[2]), score(b[1], b[2])[1]


def stretch_pieces(sea, keep, P, du, dv, seen, st0):
    out = []
    P = P + np.array([du, dv])
    for k in range(len(P) - 1):
        a, b = P[k], P[k + 1]
        u0, u1 = min(a[0], b[0]) - CORRIDOR - 400, max(a[0], b[0]) + CORRIDOR + 400
        v0, v1 = min(a[1], b[1]) - CORRIDOR - 400, max(a[1], b[1]) + CORRIDOR + 400
        sea.window(u0, u1, v0, v1)
        us = np.arange(math.floor(u0 / STEP) * STEP, u1, STEP); vs = np.arange(math.floor(v0 / STEP) * STEP, v1, STEP)
        U, V = np.meshgrid(us, vs); F = sea(U, V) - 0.5
        s = F > 0
        cross = (s[:-1, :-1] != s[:-1, 1:]) | (s[:-1, :-1] != s[1:, :-1]) | (s[1:, 1:] != s[:-1, 1:]) | (s[1:, 1:] != s[1:, :-1])
        for j, i in zip(*np.nonzero(cross)):
            key = (int(round(us[i] / STEP)), int(round(vs[j] / STEP)))
            if key in seen:
                continue
            c = [(us[i], vs[j], F[j, i]), (us[i + 1], vs[j], F[j, i + 1]), (us[i + 1], vs[j + 1], F[j + 1, i + 1]), (us[i], vs[j + 1], F[j + 1, i])]
            pts = []
            for q in range(4):
                p0, p1 = c[q], c[(q + 1) % 4]
                if (p0[2] > 0) != (p1[2] > 0):
                    t = p0[2] / (p0[2] - p1[2]); pts.append((p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])))
            if len(pts) != 2:
                continue
            (pa, pb) = pts
            mu, mv = (pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2
            L = math.hypot(pb[0] - pa[0], pb[1] - pa[1])
            if L < 2:
                continue
            d, st, tot = polyline_near(P, mu, mv)
            if d > CORRIDOR or st <= 1.0 or st >= tot - 1.0:
                continue
            seen.add(key)
            if not keep(mu, mv, du, dv):
                continue
            tu, tv = (pb[0] - pa[0]) / L, (pb[1] - pa[1]) / L
            nu, nv = -tv, tu
            if sea(mu + nu * 20, mv + nv * 20) > sea(mu - nu * 20, mv - nv * 20):
                nu, nv = -nu, -nv
            if min(sea(mu - nu * 150, mv - nv * 150), sea(mu - nu * 300, mv - nv * 300)) < 0.9:
                continue
            if max(sea(mu + nu * 60, mv + nv * 60), sea(mu + nu * 150, mv + nv * 150)) > 0.1:
                continue
            out.append((mu, mv, L, math.degrees(math.atan2(nu, nv)) % 360.0, st0 + st))
    return out


def build(bobmrk, log=print):
    cal = terrlib.load_calib(os.path.join(PIPE, 'calib_all.txt'))
    sea = Sea()
    harb = [(float(u), float(v), r) for (_, la, lo, r) in HARBOURS for (u, v) in [cal.ll2uv(la, lo)]]
    piers = pier_circles(bobmrk)
    def keep(u, v, du, dv):
        if DOVER_BOX[0] <= u <= DOVER_BOX[1] and DOVER_BOX[2] <= v <= DOVER_BOX[3]:
            return False
        if any(min((u - du - cu) ** 2 + (v - dv - cv) ** 2, (u - cu) ** 2 + (v - cv) ** 2) <= r * r for (cu, cv, r) in harb):
            return False
        return all((u - cu) ** 2 + (v - cv) ** 2 > r * r for (cu, cv, r) in piers)
    res = []
    for (sid, name, note, ll) in STRETCHES:
        P = np.array([[float(x) for x in cal.ll2uv(la, lo)] for (la, lo) in ll])
        seen, pcs, fits = set(), [], []
        for (S, st0) in split(P):
            du, dv, med = fit_shift(sea, S)
            fits.append((du, dv, med))
            pcs += stretch_pieces(sea, keep, S, du, dv, seen, st0)
        tot = polyline_near(P, P[0][0], P[0][1])[2]
        res.append((sid, name, note, P, tot, pcs, fits))
    return res


def resample(pcs, gap_m=60.0, half_m=40.0, step_m=20.0):
    out, runs, cur = [], [], []
    for q in pcs:
        if cur and q[4] - cur[-1][4] > gap_m:
            runs.append(cur); cur = []
        cur.append(q)
    if cur:
        runs.append(cur)
    for r in runs:
        st = np.array([q[4] for q in r]); M = np.array([[q[0], q[1]] for q in r])
        S = np.array([M[(st >= t - half_m) & (st <= t + half_m)].mean(axis=0) for t in st])
        seg = np.hypot(*np.diff(S, axis=0).T) if len(S) > 1 else np.zeros(0)
        arc = np.concatenate([[0.0], np.cumsum(seg)])
        if arc[-1] < step_m:
            continue
        for a in np.arange(step_m / 2, arc[-1], step_m):
            k = min(int(np.searchsorted(arc, a)), len(S) - 1); k = max(k, 1)
            t = (a - arc[k - 1]) / max(arc[k] - arc[k - 1], 1e-6)
            P = S[k - 1] + t * (S[k] - S[k - 1]); T = S[k] - S[k - 1]; T = T / max(np.hypot(*T), 1e-6)
            nu, nv = -T[1], T[0]
            q0 = r[min(k, len(r) - 1)]
            if nu * math.sin(math.radians(q0[3])) + nv * math.cos(math.radians(q0[3])) < 0:
                nu, nv = -nu, -nv
            out.append((float(P[0]), float(P[1]), step_m, math.degrees(math.atan2(nu, nv)) % 360.0, float(r[0][4] + a)))
    return out


def smooth_bearings(pcs, half_m=60.0):
    st = np.array([q[4] for q in pcs]); nu = np.array([math.sin(math.radians(q[3])) for q in pcs]); nv = np.array([math.cos(math.radians(q[3])) for q in pcs])
    out = []
    for k, q in enumerate(pcs):
        lo, hi = np.searchsorted(st, q[4] - half_m), np.searchsorted(st, q[4] + half_m, side='right')
        a, b = nu[lo:hi].sum(), nv[lo:hi].sum()
        out.append((q[0], q[1], q[2], math.degrees(math.atan2(a, b)) % 360.0 if a * a + b * b > 1e-6 else q[3], q[4]))
    return out


def write(out, bobmrk):
    lines = ['BOBCLF1', '# TERRAIN-PG-CLIFFS-2: white chalk cliff faces on the 1940 chalk coasts (tools/terrain/cliffs.py; FORMAT.md BOBCLF1).',
             '# The records are BOBMRK1 records; every part is a cliff face on the game\'s drawn sea edge.',
             'colour chalk 0.97 0.97 0.93']
    n = 0
    for (sid, name, note, P, tot, pcs, fits) in build(bobmrk):
        pcs = smooth_bearings(resample(sorted(pcs, key=lambda q: q[4])))
        groups = {}
        for q in pcs:
            groups.setdefault(int(q[4] // CHUNK), []).append(q)
        L = sum(q[2] for q in pcs)
        ft = ' '.join(f'({du:+.0f},{dv:+.0f} m, {med:.0f})' for (du, dv, med) in fits)
        print(f'  {sid:13s} {name}: line {tot / 1000:.1f} km, {len(pcs)} pieces, {L / 1000:.1f} km of face in {len(groups)} records; fit {ft}')
        lines.append(f'# {sid}: {name}; cliff line {tot / 1000:.1f} km; laid on the drawn coast by (du, dv, median distance after) {ft}')
        for g, qs in sorted(groups.items()):
            ou = sum(q[0] for q in qs) / len(qs); ov = sum(q[1] for q in qs) / len(qs)
            rad = max(math.hypot(q[0] - ou, q[1] - ov) for q in qs) + 40.0 + TOP_IN
            lines.append(f'# {name}, {g * CHUNK / 1000:.1f} km along: 1940 {note}')
            lines.append(f'landmark cliff_{sid}_{g} {ou:.1f} {ov:.1f} 0.00 {rad:.0f} 160 "{name}"')
            for (mu, mv, Lq, b, st) in qs:
                cu, cv = mu + 2.0 * math.sin(math.radians(b)), mv + 2.0 * math.cos(math.radians(b))
                lines.append(f'part box {cu - ou:.2f} {TOP_IN:.2f} {cv - ov:.2f} 4.00 0.50 {Lq + 6.0:.2f} {b - 90.0:.1f} chalk chalkface')
            lines.append('end')
            n += 1
    with open(out, 'w') as f:
        f.write('\n'.join(lines) + '\n')
    print(f'{out}: {n} records')


def draw_map(sid, out):
    from PIL import Image, ImageDraw
    ll = next(s[3] for s in STRETCHES if s[0] == sid)
    fr = ll[0][1] > 1.55 and ll[0][0] < 51.0 or ll[0][0] < 50.2
    z, d, pre = (15, os.path.join(DL, 'ign', 'scan50_z15'), '15_') if fr else (14, os.path.join(DL, 'npe_z14'), '14_')
    la = np.array([p[0] for p in ll]); lo = np.array([p[1] for p in ll])
    x, y = terrlib.ll2px(la, lo, z)
    x0, x1, y0, y1 = int(x.min()) - 300, int(x.max()) + 300, int(y.min()) - 300, int(y.max()) + 300
    im = Image.new('RGB', (x1 - x0, y1 - y0), (255, 0, 255))
    for tx in range(x0 // 256, x1 // 256 + 1):
        for ty in range(y0 // 256, y1 // 256 + 1):
            for ext in ('.png', '.jpg'):
                f = os.path.join(d, f'{pre}{tx}_{ty}{ext}')
                if os.path.exists(f):
                    im.paste(Image.open(f).convert('RGB'), (tx * 256 - x0, ty * 256 - y0))
    dr = ImageDraw.Draw(im)
    dr.line([(float(a) - x0, float(b) - y0) for a, b in zip(x, y)], fill=(255, 0, 0), width=2)
    im.save(out)
    print(out, im.size)


if __name__ == '__main__':
    a = sys.argv[1:]
    if '--map' in a:
        k = a.index('--map'); draw_map(a[k + 1], a[k + 2]); sys.exit(0)
    bm = os.path.join(PIPE, 'bobmrk1.txt')
    if '--bobmrk' in a:
        k = a.index('--bobmrk'); bm = a[k + 1]; del a[k:k + 2]
    write(a[0] if a else 'bobclf1.txt', bm)
