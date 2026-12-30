#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, math, time
import numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
from classify import SOURCES, CH, MG, DARK, list_tiles, load_region, outdir

PIPE = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'pipeline')
N8 = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
MIN_PIECE_M = 150.0
GAP_M = 80.0
MAIN, SECONDARY = 1, 2


def _shift(m, dy, dx):
    o = np.zeros_like(m); H, W = m.shape
    o[max(dy, 0):H + min(dy, 0), max(dx, 0):W + min(dx, 0)] = m[max(-dy, 0):H + min(-dy, 0), max(-dx, 0):W + min(-dx, 0)]
    return o


def road_mask(rgb, valid, src):
    S = SOURCES[src]; mpp = S['mpp']
    a = rgb.astype(np.int32); r, g, b = a[..., 0], a[..., 1], a[..., 2]
    lum = a.sum(2) / 3.0
    if src == 'npe':
        warm = (r > b + 35) & (r - g >= 15)
        main = warm & (r - g >= 70)
        sec = warm & (g - b >= 45) & (lum < 175)
        fill = ndi.binary_opening(main | sec, np.ones((3, 3), bool))
        blob_m = 40.0
    else:
        ink = S['ink'](a); dark = ink == DARK
        paper = (lum > 180) & (ink == 0)
        fill = np.zeros_like(dark)
        for dy, dx in ((0, 1), (1, 0), (1, 1), (1, -1)):
            L = np.zeros_like(dark); R = np.zeros_like(dark)
            for k in range(1, 6):
                L |= _shift(dark, k * dy, k * dx); R |= _shift(dark, -k * dy, -k * dx)
            fill |= L & R
        fill = ndi.binary_dilation(fill & paper)
        main = np.zeros_like(fill)
        blob_m = 15.0
    fill &= valid
    rr = max(2, int(round(blob_m / mpp)))
    fill &= ~ndi.binary_dilation(ndi.distance_transform_edt(fill) > rr, iterations=rr + 2)
    lab, nl = ndi.label(fill, np.ones((3, 3)))
    keep = np.zeros(nl + 1, bool)
    for i, s in enumerate(ndi.find_objects(lab)):
        if s is not None and max(s[0].stop - s[0].start, s[1].stop - s[1].start) * mpp >= MIN_PIECE_M:
            keep[i + 1] = True
    road = keep[lab]
    return road, main & road


def river_mask(rgb, valid, src):
    S = SOURCES[src]; mpp = S['mpp']
    a = rgb.astype(np.int32); r, g, b = a[..., 0], a[..., 1], a[..., 2]
    blue = ((b > r + 15) & (b > g)) if src == 'npe' else ((b > r + 32) & (b >= g))
    blue = ndi.binary_closing(blue, np.ones((3, 3), bool)) & valid
    rr = max(2, int(round(20 / mpp)))
    blue &= ~ndi.binary_dilation(ndi.distance_transform_edt(blue) > rr, iterations=rr + 2)
    lab, nl = ndi.label(blue, np.ones((3, 3)))
    keep = np.zeros(nl + 1, bool)
    for i, s in enumerate(ndi.find_objects(lab)):
        if s is not None and max(s[0].stop - s[0].start, s[1].stop - s[1].start) * mpp >= 200.0:
            keep[i + 1] = True
    return keep[lab]


def thin(m):
    m = m.astype(np.uint8).copy()
    while True:
        changed = False
        for step in (0, 1):
            P = np.pad(m, 1)
            p2, p3, p4, p5 = P[:-2, 1:-1], P[:-2, 2:], P[1:-1, 2:], P[2:, 2:]
            p6, p7, p8, p9 = P[2:, 1:-1], P[2:, :-2], P[1:-1, :-2], P[:-2, :-2]
            B = p2.astype(np.int32) + p3 + p4 + p5 + p6 + p7 + p8 + p9
            seq = [p2, p3, p4, p5, p6, p7, p8, p9, p2]
            A = sum(((seq[i] == 0) & (seq[i + 1] == 1)).astype(np.int32) for i in range(8))
            if step == 0:
                c = ((p2 & p4 & p6) == 0) & ((p4 & p6 & p8) == 0)
            else:
                c = ((p2 & p4 & p8) == 0) & ((p2 & p6 & p8) == 0)
            d = (m == 1) & (B >= 2) & (B <= 6) & (A == 1) & c
            if d.any():
                m[d] = 0; changed = True
        if not changed:
            return m.astype(bool)


def trace(sk):
    P = np.pad(sk, 1).astype(np.uint8)
    ring = [P[:-2, 1:-1], P[:-2, 2:], P[1:-1, 2:], P[2:, 2:], P[2:, 1:-1], P[2:, :-2], P[1:-1, :-2], P[:-2, :-2]]
    A = sum(((ring[i] == 0) & (ring[(i + 1) % 8] == 1)).astype(np.int32) for i in range(8))
    node = sk & (A != 2)
    nl, nn = ndi.label(node, np.ones((3, 3)))
    cent = ndi.center_of_mass(node, nl, range(1, nn + 1)) if nn else []
    ys, xs = np.nonzero(sk)
    S = set(zip(ys.tolist(), xs.tolist()))
    nid = {p: int(nl[p]) for p in S if nl[p]}
    def nbrs(p):
        return [(p[0] + dy, p[1] + dx) for dy, dx in N8 if (p[0] + dy, p[1] + dx) in S]
    visited = set(); lines = []
    def walk(start_c, prev, first):
        line = [start_c, first]; visited.add(first); cur = first
        while True:
            cand = [q for q in nbrs(cur) if q != prev and q not in visited]
            hit = [q for q in cand if q in nid]
            if hit:
                line.append(cent[nid[hit[0]] - 1]); return line
            far = [q for q in cand if max(abs(q[0] - prev[0]), abs(q[1] - prev[1])) > 1]
            cand = far or cand
            if not cand:
                return line
            q = cand[0]; visited.add(q); line.append(q); prev, cur = cur, q
    for p, k in nid.items():
        for q in nbrs(p):
            if q not in nid and q not in visited:
                lines.append(walk(cent[k - 1], p, q))
    for p in S:
        if p not in visited and p not in nid:
            q = nbrs(p)
            visited.add(p)
            if q:
                lines.append([p] + walk(p, p, q[0])[1:])
    return [l for l in lines if len(l) >= 2]


def prune(lines, spur):
    for _ in range(2):
        key = lambda p: (int(round(p[0])), int(round(p[1])))
        cnt = {}
        for l in lines:
            for e in (l[0], l[-1]):
                cnt[key(e)] = cnt.get(key(e), 0) + 1
        lines = [l for l in lines if len(l) >= spur or (cnt[key(l[0])] > 1 and cnt[key(l[-1])] > 1)]
    return lines


def dp(pts, tol):
    if len(pts) < 3:
        return pts
    keep = np.zeros(len(pts), bool); keep[0] = keep[-1] = True; stack = [(0, len(pts) - 1)]
    while stack:
        i, j = stack.pop()
        if j <= i + 1:
            continue
        a, b = pts[i], pts[j]; d = b - a; L = math.hypot(*d)
        seg = pts[i + 1:j] - a
        dist = np.abs(seg[:, 0] * d[1] - seg[:, 1] * d[0]) / L if L > 0 else np.hypot(seg[:, 0], seg[:, 1])
        k = int(np.argmax(dist))
        if dist[k] > tol:
            keep[i + 1 + k] = True; stack += [(i, i + 1 + k), (i + 1 + k, j)]
    return pts[keep]


def chunk_lines(src, cx, cy, have):
    tx0, ty0 = cx * CH - MG, cy * CH - MG; n = CH + 2 * MG
    rgb, valid = load_region(src, tx0, ty0, n, n, have)
    road, main = road_mask(rgb, valid, src)
    sk = thin(road)
    m = MG * 256; core = np.zeros_like(sk); core[m:-m, m:-m] = True
    mainz = ndi.binary_dilation(main, iterations=3)
    out = []
    for line in prune(trace(sk), max(4, int(round(60 / SOURCES[src]['mpp'])))):
        run = []
        for p in line + [None]:
            if p is not None and core[int(round(p[0])), int(round(p[1]))]:
                run.append(p); continue
            if len(run) >= 2:
                arr = np.array(run, float)
                mn = float(np.mean([mainz[int(round(q[0])), int(round(q[1]))] for q in run]))
                pts = dp(arr[:, ::-1] + [tx0 * 256 + 0.5, ty0 * 256 + 0.5], 0.8)
                out.append({'pts': np.round(pts, 1).tolist(), 'main': round(mn, 2)})
            run = []
    return out


def run_source(src, force=False):
    have, _ = list_tiles(src)
    chunks = sorted({(x // CH, y // CH) for x, y in have})
    od = outdir(src); t = time.time(); done = 0
    for cx, cy in chunks:
        p = os.path.join(od, f'r_{cx}_{cy}.json')
        if os.path.exists(p) and not force:
            continue
        lines = chunk_lines(src, cx, cy, have)
        json.dump({'src': src, 'lines': lines}, open(p, 'w'))
        done += 1
        print(f'{src} roads chunk {cx},{cy}: {len(lines)} lines, {time.time() - t:.0f}s', flush=True)
    print(f'{src} roads: {done} chunks done of {len(chunks)}')


def join(out=None):
    import glob
    cal = load_calib(os.path.join(PIPE, 'calib_all.txt'))
    at, px = load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
    gw = (at == 20) | (at == 21); cell = BLOCK_M / px; nrow = at.shape[0]
    def game_water(u, v):
        c = np.floor(u / cell).astype(np.int64); r = (nrow - 1) - np.floor(v / cell).astype(np.int64)
        ok = (c >= 0) & (c < gw.shape[1]) & (r >= 0) & (r < nrow); o = np.zeros(np.shape(u), bool); o[ok] = gw[r[ok], c[ok]]
        return o
    res = []; stats = {}
    for src in SOURCES:
        files = sorted(glob.glob(os.path.join(outdir(src), 'r_*.json')))
        if not files:
            continue
        lines = [l for f in files for l in json.load(open(f))['lines']]
        ends = {}
        for i, l in enumerate(lines):
            for e in (0, -1):
                k = (round(l['pts'][e][0] / 2), round(l['pts'][e][1] / 2)); ends.setdefault(k, []).append((i, e))
        alive = [True] * len(lines); pts = [list(map(tuple, l['pts'])) for l in lines]; mainw = [l['main'] * len(l['pts']) for l in lines]; nn = [len(l['pts']) for l in lines]
        parent = list(range(len(lines)))
        def find(i):
            while parent[i] != i:
                parent[i] = parent[parent[i]]; i = parent[i]
            return i
        for k, lst in ends.items():
            if len(lst) != 2:
                continue
            (i, ei), (j, ej) = lst; ri, rj = find(i), find(j)
            if ri == rj:
                continue
            a = pts[ri]; b = pts[rj]
            if a and b:
                if math.dist(a[-1], b[0]) <= 3: c = a + b[1:]
                elif math.dist(a[-1], b[-1]) <= 3: c = a + b[::-1][1:]
                elif math.dist(a[0], b[0]) <= 3: c = a[::-1] + b[1:]
                elif math.dist(a[0], b[-1]) <= 3: c = b + a[1:]
                else: continue
                pts[ri] = c; pts[rj] = []; parent[rj] = ri; mainw[ri] += mainw[rj]; nn[ri] += nn[rj]; alive[rj] = False
        gap = GAP_M / SOURCES[src]['mpp']
        def free_ends():
            cnt = {}
            for i in range(len(lines)):
                if alive[i] and len(pts[i]) >= 2:
                    for e in (0, -1):
                        k = (round(pts[i][e][0] / 3), round(pts[i][e][1] / 3)); cnt[k] = cnt.get(k, 0) + 1
            out = []
            for i in range(len(lines)):
                if alive[i] and len(pts[i]) >= 2:
                    for e in (0, -1):
                        p = pts[i][e]
                        if cnt[(round(p[0] / 3), round(p[1] / 3))] == 1:
                            q = pts[i][1] if e == 0 else pts[i][-2]
                            t = (p[0] - q[0], p[1] - q[1]); L = math.hypot(*t) or 1.0
                            out.append((i, e, p, (t[0] / L, t[1] / L)))
            return out
        fe = free_ends(); grid = {}
        for k, f in enumerate(fe):
            grid.setdefault((int(f[2][0] // gap), int(f[2][1] // gap)), []).append(k)
        cand = []
        cos30 = math.cos(math.radians(30))
        for k, (i, e, p, t) in enumerate(fe):
            gx, gy = int(p[0] // gap), int(p[1] // gap)
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    for k2 in grid.get((gx + dx, gy + dy), []):
                        if k2 <= k:
                            continue
                        i2, e2, p2, t2 = fe[k2]
                        if i2 == i:
                            continue
                        d = math.dist(p, p2)
                        if d < 1e-6 or d > gap:
                            continue
                        c = ((p2[0] - p[0]) / d, (p2[1] - p[1]) / d)
                        if c[0] * t[0] + c[1] * t[1] >= cos30 and -(c[0] * t2[0] + c[1] * t2[1]) >= cos30:
                            cand.append((d, k, k2))
        used = set(); nlink = 0
        for d, k, k2 in sorted(cand):
            if k in used or k2 in used:
                continue
            i, e, p, _ = fe[k]; i2, e2, p2, _ = fe[k2]
            ri, rj = find(i), find(i2)
            if ri == rj or not pts[ri] or not pts[rj]:
                continue
            a = pts[ri]; b = pts[rj]
            if math.dist(a[-1], p) < 1e-6: pass
            elif math.dist(a[0], p) < 1e-6: a = a[::-1]
            else: continue
            if math.dist(b[0], p2) < 1e-6: pass
            elif math.dist(b[-1], p2) < 1e-6: b = b[::-1]
            else: continue
            pts[ri] = a + b; pts[rj] = []; parent[rj] = ri; mainw[ri] += mainw[rj]; nn[ri] += nn[rj]; alive[rj] = False
            used.add(k); used.add(k2); nlink += 1
        print(f'{src}: {nlink} gaps closed (<= {GAP_M:g} m)')
        z = SOURCES[src]['z']; km = {'main': 0.0, 'secondary': 0.0, 'bridge': 0.0}
        for i in range(len(lines)):
            if not alive[i] or len(pts[i]) < 2:
                continue
            p = np.array(pts[i]); la, lo = px2ll(p[:, 0], p[:, 1], z); u, v = cal.ll2uv(la, lo)
            L = float(np.hypot(np.diff(u), np.diff(v)).sum())
            if L < 100:
                continue
            cls = 'main' if mainw[i] / max(nn[i], 1) >= 0.5 else 'secondary'
            seg = np.hypot(np.diff(u), np.diff(v)); s = np.concatenate([[0], np.cumsum(seg)])
            ss = np.linspace(0, s[-1], max(2, int(s[-1] / 10) + 1))
            du = np.interp(ss, s, u); dv = np.interp(ss, s, v); w = game_water(du, dv)
            k = 0
            while k < len(ss) - 1:
                k2 = k
                while k2 < len(ss) - 1 and w[k2 + 1] == w[k]:
                    k2 += 1
                k3 = min(k2 + 1, len(ss) - 1)
                q = dp(np.stack([du[k:k3 + 1], dv[k:k3 + 1]], 1), 2.0)
                br = bool(w[k])
                res.append({'src': src, 'class': cls, 'bridge': br, 'pts': np.round(q, 1).tolist()})
                km['bridge' if br else cls] += (ss[k3] - ss[k]) / 1000
                k = k3
        stats[src] = {kk: round(vv) for kk, vv in km.items()}
    out = out or os.path.join(PIPE, 'roads.json')
    json.dump({'format': 'roads1', 'units': 'game metres: u east, v north from the world south-west corner',
               'source': 'roads.py (item 23): period map road ink through calib_all.txt', 'km': stats, 'lines': res},
              open(out, 'w'), separators=(',', ':'))
    print(f'wrote {out}: {len(res)} lines, km {stats}, {os.path.getsize(out) / 1e6:.1f} MB')


def probe(lat, lon, src, outp, rivers=False):
    from PIL import Image
    S = SOURCES[src]; have, _ = list_tiles(src)
    x, y = ll2px(lat, lon, S['z']); n = 8; tx0, ty0 = int(x) // 256 - n // 2, int(y) // 256 - n // 2
    rgb, valid = load_region(src, tx0, ty0, n, n, have)
    road, main = road_mask(rgb, valid, src)
    if rivers:
        road = river_mask(rgb, valid, src); main = np.zeros_like(road)
    sk = thin(road); lines = prune(trace(sk), max(4, int(round(60 / S['mpp']))))
    im = rgb.astype(np.uint8).copy(); im[road] = (im[road] * 0.4 + np.array([0, 200, 255]) * 0.6).astype(np.uint8)
    im[sk] = (255, 0, 0); im[sk & ndi.binary_dilation(main, iterations=3)] = (160, 0, 160)
    Image.fromarray(im).save(outp)
    print(f'road {road.mean() * 100:.2f} %, skeleton px {int(sk.sum())}, lines {len(lines)}')


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'join':
        join()
    elif a and a[0] == 'probe':
        probe(float(a[1]), float(a[2]), a[3], a[4], rivers='--rivers' in a)
    elif a and a[0] in SOURCES:
        run_source(a[0], '--force' in a)
    else:
        print(open(__file__).read().split('import sys')[0])
