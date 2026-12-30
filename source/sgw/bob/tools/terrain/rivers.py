#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, math, time
import numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
from classify import SOURCES, CH, MG, list_tiles, load_region, outdir
from roads import thin, trace, prune, dp

PIPE = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'pipeline')
MIN_PIECE_M = 200.0
GAP_M = 60.0
MIN_LINE_M = 150.0
BLOB_M = float(os.environ.get('RIV_BLOB_M', '30'))
CLOSE_IT = int(os.environ.get('RIV_CLOSE', '2'))
FRAC = float(os.environ.get('RIV_FRAC', '0.3'))
TMIN = float(os.environ.get('RIV_TMIN', '4'))
RIVER_W_M = 24.0
DENSE_R = 150.0
BANK_MIN, BANK_MAX = 40.0, 200.0
COS25 = math.cos(math.radians(25))
DENSE_M_PER_M2 = float(os.environ.get('RIV_DENSE', '0.012'))
RT_NAMES = {140: 'MajorRiver', 141: 'MinorRiver', 142: 'Tributary'}

def _tile_stats(a, valid, T=256):
    H, W = a.shape[:2]; ny, nx = H // T, W // T
    r, g, b = a[..., 0], a[..., 1], a[..., 2]; lum = a.sum(2) / 3.0
    f = (b + g) / 2.0 - r
    cats = {'paper': (lum > 200), 'dark': (lum < 90), 'water': (f > 15) & (b >= g - 8) & (lum > 90) & (lum < 235)}
    med = {}
    for k, m in cats.items():
        m = m & valid
        out = np.full((ny, nx), np.nan)
        for j in range(ny):
            for i in range(nx):
                y0, y1 = max(0, (j - 1) * T), min(H, (j + 2) * T); x0, x1 = max(0, (i - 1) * T), min(W, (i + 2) * T)
                mm = m[y0:y1:2, x0:x1:2]
                if int(mm.sum()) >= (200 if k == 'water' else 50):
                    out[j, i] = np.median(f[y0:y1:2, x0:x1:2][mm])
        med[k] = out
    paper = np.where(np.isnan(med['paper']), -15.0, med['paper'])
    dark = np.where(np.isnan(med['dark']), paper, med['dark'])
    base = np.maximum(paper, dark) + 3.0
    water = np.where(np.isnan(med['water']), base + 20.0, np.maximum(med['water'], base + 4.0))
    return np.clip(base + FRAC * (water - base), TMIN, 15.0)


def water_ink(rgb, valid, src, old=False):
    a = rgb.astype(np.int32); r, g, b = a[..., 0], a[..., 1], a[..., 2]
    if src != 'npe':
        return ((b > r + 32) & (b >= g)) & valid
    if old:
        return ((b > r + 15) & (b > g)) & valid
    thr = np.kron(_tile_stats(a, valid), np.ones((256, 256)))
    lum = a.sum(2) / 3.0
    rel = ((b + g) / 2.0 - r >= thr) & (b >= g - 8) & (lum > 70) & (lum < 240)
    return (rel | ((b > r + 15) & (b > g))) & valid


def water_mask(rgb, valid, src, old=False):
    S = SOURCES[src]; mpp = S['mpp']
    ink = water_ink(rgb, valid, src, old)
    blue = ndi.binary_closing(ink, np.ones((3, 3), bool), iterations=CLOSE_IT if src == 'npe' else 1) & valid
    rr = max(2, int(round(BLOB_M / mpp)))
    wide = ndi.binary_dilation(ndi.distance_transform_edt(blue) > rr, iterations=rr + 2)
    blue &= ~wide
    lab, nl = ndi.label(blue, np.ones((3, 3)))
    keep = np.zeros(nl + 1, bool)
    sizes = ndi.sum(blue, lab, range(1, nl + 1)) if nl else []
    for i, s in enumerate(ndi.find_objects(lab)):
        if s is None:
            continue
        h, w = s[0].stop - s[0].start, s[1].stop - s[1].start
        ext = max(h, w) * mpp
        if ext < MIN_PIECE_M:
            continue
        if not old and ext < 400.0 and sizes[i] > 0.35 * h * w:
            continue
        keep[i + 1] = True
    return keep[lab], wide & valid, ink

def chunk_lines(src, cx, cy, have, old=False):
    tx0, ty0 = cx * CH - MG, cy * CH - MG; n = CH + 2 * MG
    rgb, valid = load_region(src, tx0, ty0, n, n, have)
    riv, wide, _ = water_mask(rgb, valid, src, old)
    dist = ndi.distance_transform_edt(ndi.binary_closing(riv, np.ones((3, 3), bool)))
    widez = ndi.binary_dilation(wide, iterations=4)
    sk = thin(riv)
    m = MG * 256; core = np.zeros_like(sk); core[m:-m, m:-m] = True
    out = []
    for line in prune(trace(sk), max(4, int(round(60 / SOURCES[src]['mpp'])))):
        run = []
        for p in line + [None]:
            if p is not None and core[int(round(p[0])), int(round(p[1]))]:
                run.append(p); continue
            if len(run) >= 2:
                arr = np.array(run, float)
                ij = np.round(arr).astype(int)
                wpx = 2.0 * dist[ij[:, 0], ij[:, 1]] - 1.0
                wd = float(np.mean(widez[ij[:, 0], ij[:, 1]]))
                pts = dp(arr[:, ::-1] + [tx0 * 256 + 0.5, ty0 * 256 + 0.5], 0.8)
                out.append({'pts': np.round(pts, 1).tolist(), 'w': round(float(np.median(np.maximum(wpx, 1.0))), 2),
                            'n': len(run), 'wide': round(wd, 2)})
            run = []
    return out


def _one(args):
    src, cx, cy, force = args
    p = os.path.join(outdir(src), f'v_{cx}_{cy}.json')
    if os.path.exists(p) and not force:
        return 0
    have, _ = list_tiles(src)
    t = time.time()
    lines = chunk_lines(src, cx, cy, have, old=os.environ.get('RIV_OLD') == '1')
    json.dump({'src': src, 'lines': lines}, open(p + '.tmp', 'w')); os.replace(p + '.tmp', p)
    print(f'{src} rivers chunk {cx},{cy}: {len(lines)} lines, {time.time() - t:.0f}s', flush=True)
    return 1


def run_source(src, force=False, jobs=1):
    have, _ = list_tiles(src)
    chunks = sorted({(x // CH, y // CH) for x, y in have})
    t = time.time()
    if jobs > 1:
        from multiprocessing import Pool
        with Pool(jobs) as pool:
            done = sum(pool.imap_unordered(_one, [(src, cx, cy, force) for cx, cy in chunks]))
    else:
        done = sum(_one((src, cx, cy, force)) for cx, cy in chunks)
    print(f'{src} rivers: {done} chunks done of {len(chunks)}, {time.time() - t:.0f}s')

def _link(lines, mpp):
    pts = [list(map(tuple, l['pts'])) for l in lines]
    wsum = [l['w'] * l['n'] for l in lines]; nn = [l['n'] for l in lines]; wide = [l['wide'] * l['n'] for l in lines]
    alive = [True] * len(lines)
    parent = list(range(len(lines)))
    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]; i = parent[i]
        return i
    def merge(ri, rj, c):
        pts[ri] = c; pts[rj] = []; parent[rj] = ri; alive[rj] = False
        wsum[ri] += wsum[rj]; nn[ri] += nn[rj]; wide[ri] += wide[rj]
    ends = {}
    for i, l in enumerate(lines):
        for e in (0, -1):
            k = (round(l['pts'][e][0] / 2), round(l['pts'][e][1] / 2)); ends.setdefault(k, []).append(i)
    for k, lst in ends.items():
        if len(lst) != 2:
            continue
        ri, rj = find(lst[0]), find(lst[1])
        if ri == rj or not pts[ri] or not pts[rj]:
            continue
        a, b = pts[ri], pts[rj]
        if math.dist(a[-1], b[0]) <= 3: c = a + b[1:]
        elif math.dist(a[-1], b[-1]) <= 3: c = a + b[::-1][1:]
        elif math.dist(a[0], b[0]) <= 3: c = a[::-1] + b[1:]
        elif math.dist(a[0], b[-1]) <= 3: c = b + a[1:]
        else: continue
        merge(ri, rj, c)
    gap = GAP_M / mpp; cos30 = math.cos(math.radians(30))
    cnt = {}
    for i in range(len(lines)):
        if alive[i] and len(pts[i]) >= 2:
            for e in (0, -1):
                k = (round(pts[i][e][0] / 3), round(pts[i][e][1] / 3)); cnt[k] = cnt.get(k, 0) + 1
    fe = []
    for i in range(len(lines)):
        if alive[i] and len(pts[i]) >= 2:
            for e in (0, -1):
                p = pts[i][e]
                if cnt[(round(p[0] / 3), round(p[1] / 3))] == 1:
                    q = pts[i][1] if e == 0 else pts[i][-2]
                    t = (p[0] - q[0], p[1] - q[1]); L = math.hypot(*t) or 1.0
                    fe.append((i, p, (t[0] / L, t[1] / L)))
    grid = {}
    for k, f in enumerate(fe):
        grid.setdefault((int(f[1][0] // gap), int(f[1][1] // gap)), []).append(k)
    cand = []
    for k, (i, p, t) in enumerate(fe):
        gx, gy = int(p[0] // gap), int(p[1] // gap)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for k2 in grid.get((gx + dx, gy + dy), []):
                    if k2 <= k:
                        continue
                    i2, p2, t2 = fe[k2]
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
        i, p, _ = fe[k]; i2, p2, _ = fe[k2]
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
        merge(ri, rj, a + b); used.add(k); used.add(k2); nlink += 1
    res = [(pts[i], wsum[i] / max(nn[i], 1), wide[i] / max(nn[i], 1)) for i in range(len(lines)) if alive[i] and len(pts[i]) >= 2]
    return res, nlink


def _density(cand):
    C = 25.0; acc = {}
    samples = []
    for cls, wm, q, L in cand:
        seg = np.hypot(*np.diff(q, axis=0).T); c = np.concatenate([[0], np.cumsum(seg)])
        ss = np.arange(C / 2, c[-1], C) if c[-1] > C else np.array([c[-1] / 2])
        pu = np.interp(ss, c, q[:, 0]); pv = np.interp(ss, c, q[:, 1])
        keys = list(zip((pu // C).astype(int).tolist(), (pv // C).astype(int).tolist()))
        for k in keys:
            acc[k] = acc.get(k, 0.0) + C
        samples.append(keys)
    r = int(round(DENSE_R / C)); area = ((2 * r + 1) * C) ** 2
    cache = {}
    def box(k):
        if k not in cache:
            cache[k] = sum(acc.get((k[0] + i, k[1] + j), 0.0) for i in range(-r, r + 1) for j in range(-r, r + 1)) / area
        return cache[k]
    return [float(np.median([box(k) for k in keys])) for keys in samples]


def _banks(cand):
    from scipy.spatial import cKDTree
    P = []; D = []; I = []
    for k, (cls, wm, q, L) in enumerate(cand):
        seg = np.hypot(*np.diff(q, axis=0).T); c = np.concatenate([[0], np.cumsum(seg)])
        ss = np.arange(10.0, c[-1], 20.0) if c[-1] > 20 else np.array([c[-1] / 2])
        pu = np.interp(ss, c, q[:, 0]); pv = np.interp(ss, c, q[:, 1])
        j = np.clip(np.searchsorted(c, ss) - 1, 0, len(q) - 2); d = q[j + 1] - q[j]
        d = d / np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-9)[:, None]
        P.append(np.stack([pu, pv], 1)); D.append(d); I.append(np.full(len(ss), k))
    P = np.concatenate(P); D = np.concatenate(D); I = np.concatenate(I)
    tree = cKDTree(P)
    cnt = np.bincount(I, minlength=len(cand)).astype(float)
    pr = tree.query_pairs(BANK_MAX, output_type='ndarray')
    pr = pr[(I[pr[:, 0]] != I[pr[:, 1]]) & (np.abs((D[pr[:, 0]] * D[pr[:, 1]]).sum(1)) >= COS25)]
    off = P[pr[:, 1]] - P[pr[:, 0]]; dd = np.hypot(off[:, 0], off[:, 1])
    across = np.abs(D[pr[:, 0], 0] * off[:, 1] - D[pr[:, 0], 1] * off[:, 0]) >= COS25 * dd
    pr = pr[across]; dd = dd[across]
    both = np.concatenate([pr, pr[:, ::-1]]); dd2 = np.concatenate([dd, dd])
    fpts = np.unique(both[dd2 >= BANK_MIN, 0])
    nm = (dd2 >= 8.0) & (dd2 < BANK_MIN)
    npts = np.unique(both[nm, 0])
    far = np.bincount(I[fpts], minlength=len(cand)); near = np.bincount(I[npts], minlength=len(cand))
    nearpartner = {}
    for k, k2 in set(zip(I[both[nm, 0]].tolist(), I[both[nm, 1]].tolist())):
        nearpartner.setdefault(k, set()).add(k2)
    out = []
    for k, (cls, wm, q, L) in enumerate(cand):
        if far[k] >= 0.6 * cnt[k]:
            out.append(True)
        elif near[k] >= 0.6 * cnt[k]:
            out.append(any(cand[k2][3] > L or (cand[k2][3] == L and k2 < k) for k2 in nearpartner.get(k, ())))
        else:
            out.append(False)
    return out


def join(out=None):
    import glob
    cal = load_calib(os.path.join(PIPE, 'calib_all.txt'))
    res = []; stats = {}
    for src in SOURCES:
        files = sorted(glob.glob(os.path.join(outdir(src), 'v_*.json')))
        if not files:
            continue
        mpp = SOURCES[src]['mpp']
        lines = [l for f in files for l in json.load(open(f))['lines']]
        linked, nlink = _link(lines, mpp)
        print(f'{src}: {len(lines)} pieces, {nlink} gaps closed (<= {GAP_M:g} m)')
        z = SOURCES[src]['z']; km = {'river': 0.0, 'stream': 0.0}; cand = []
        for p, wpx, wide in linked:
            p = np.array(p); la, lo = px2ll(p[:, 0], p[:, 1], z); u, v = cal.ll2uv(la, lo)
            q = dp(np.stack([u, v], 1), 2.0)
            L = float(np.hypot(*np.diff(q, axis=0).T).sum())
            if L < MIN_LINE_M:
                continue
            cls = 'river' if (wpx * mpp >= RIVER_W_M or wide >= 0.3) else 'stream'
            cand.append((cls, wpx * mpp, q, L))
        dens = _density(cand)
        bank = _banks(cand)
        ndrop = 0; kmdrop = 0.0; nbank = 0; kmbank = 0.0
        for (cls, wm, q, L), d, bk in zip(cand, dens, bank):
            if cls == 'stream' and d > DENSE_M_PER_M2:
                ndrop += 1; kmdrop += L / 1000; continue
            if bk:
                nbank += 1; kmbank += L / 1000; continue
            res.append({'src': src, 'class': cls, 'width_m': round(wm, 1), 'pts': np.round(q, 1).tolist()})
            km[cls] += L / 1000
        km['dense_dropped'] = kmdrop; km['bank_dropped'] = kmbank
        print(f'{src}: {ndrop} streams in dense ditch networks dropped ({kmdrop:.0f} km); {nbank} bank lines dropped ({kmbank:.0f} km)')
        stats[src] = {k: round(v) for k, v in km.items()}
    out = out or os.path.join(PIPE, 'rivers.json')
    json.dump({'format': 'rivers1', 'units': 'game metres: u east, v north from the world south-west corner',
               'source': 'rivers.py (item 23): period map water ink through calib_all.txt', 'km': stats, 'lines': res},
              open(out, 'w'), separators=(',', ':'))
    print(f'wrote {out}: {len(res)} lines, km {stats}, {os.path.getsize(out) / 1e6:.1f} MB')

def gamelines(outp):
    import gamemap
    gm = gamemap.GameMap(find_gamedir())
    segs = []; typ = []
    for zb in range(NBLK):
        for g in range(8):
            off, ln = gm.ind[((zb & 0x1FF) << 3) + (g & 7)]
            if ln == 0:
                continue
            p = off; end = off + ln
            for i in range(64):
                if p >= end:
                    break
                lines = []
                try:
                    _, p, _ = gamemap.decode_block(gm.dat, p, lines)
                except (gamemap.DecodeError, IndexError):
                    break
                xb = g * 64 + i
                for t, l in lines:
                    if t not in RT_NAMES or len(l) < 2:
                        continue
                    a = np.array(l, float)
                    u = (xb + a[:, 0] / 256.0) * BLOCK_M; v = (zb + 1 - a[:, 1] / 256.0) * BLOCK_M
                    for k in range(len(a) - 1):
                        segs.append((u[k], v[k], u[k + 1], v[k + 1])); typ.append(t)
    np.savez_compressed(outp, segs=np.array(segs, np.float32), typ=np.array(typ, np.uint8))
    s = np.array(segs); L = np.hypot(s[:, 2] - s[:, 0], s[:, 3] - s[:, 1]); t = np.array(typ)
    print(f'wrote {outp}: {len(segs)} segments; ' + ', '.join(f'{RT_NAMES[k]} {L[t == k].sum() / 1000:.0f} km' for k in RT_NAMES))


RIVER_ROUTE_KINDS = (12, 13, 24, 26, 27, 28)


def gamewater(outp):
    import gamemap
    from PIL import Image, ImageDraw
    at, px = load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
    water = (at == 20) | (at == 21)
    n0 = int(water.sum())
    gm = gamemap.GameMap(find_gamedir())
    nr = 0
    for zb in range(NBLK):
        for g in range(8):
            try:
                for xb, polys, st in gm.row_group(g, zb):
                    rp = [pts for typ, pts in polys if typ >= 128 and ((typ - 128) & 0x1F) in RIVER_ROUTE_KINDS and len(pts) >= 3]
                    if not rp:
                        continue
                    im = Image.new('L', (px, px), 0); dr = ImageDraw.Draw(im); s = px / 256.0
                    for pts in rp:
                        dr.polygon([(a * s, b * s) for a, b in pts], fill=1)
                    r0 = (NBLK - 1 - zb) * px
                    water[r0:r0 + px, xb * px:(xb + 1) * px] |= np.asarray(im, bool)
                    nr += len(rp)
            except (gamemap.DecodeError, IndexError):
                continue
    np.savez_compressed(outp, water=np.packbits(water, axis=None), shape=np.array(water.shape), px=px)
    print(f'wrote {outp}: AT_sea/AT_stream cells {n0}, with {nr} widened river polygons {int(water.sum())} cells '
          f'({water.mean() * 100:.2f} % of the map)')


def recall(glp, rvp, R=400.0):
    from scipy.spatial import cKDTree
    from PIL import Image
    G = np.load(glp); s = G['segs'].astype(float); t = G['typ']
    R_ = json.load(open(rvp))
    P = []
    for l in R_['lines']:
        q = np.array(l['pts']); seg = np.hypot(*np.diff(q, axis=0).T); c = np.concatenate([[0], np.cumsum(seg)])
        ss = np.arange(0, c[-1] + 1e-9, 20.0); P.append(np.stack([np.interp(ss, c, q[:, 0]), np.interp(ss, c, q[:, 1])], 1))
    P = np.concatenate(P) if P else np.zeros((0, 2))
    tree = cKDTree(P) if len(P) else None
    cal = load_calib(os.path.join(PIPE, 'calib_all.txt'))
    mid = np.stack([(s[:, 0] + s[:, 2]) / 2, (s[:, 1] + s[:, 3]) / 2], 1)
    la, lo = cal.uv2ll(mid[:, 0], mid[:, 1])
    covs = {}
    for src, S in SOURCES.items():
        have, _ = list_tiles(src)
        x, y = ll2px(la, lo, S['z'])
        covs[src] = np.array([(int(a) // 256, int(b) // 256) in have for a, b in zip(x, y)])
    covs['ign50'] &= ~covs['npe']
    L = np.hypot(s[:, 2] - s[:, 0], s[:, 3] - s[:, 1])
    n = np.maximum(1, (L / 50).astype(int)); seg = np.repeat(np.arange(len(s)), n)
    f = (np.arange(len(seg)) - np.repeat(np.cumsum(n) - n, n) + 0.5) / n[seg]
    pts = np.stack([s[seg, 0] + (s[seg, 2] - s[seg, 0]) * f, s[seg, 1] + (s[seg, 3] - s[seg, 1]) * f], 1)
    hit = np.zeros(len(s))
    if tree is not None:
        d, _ = tree.query(pts, distance_upper_bound=R)
        hit = np.bincount(seg, weights=np.isfinite(d).astype(float), minlength=len(s)) / n
    out = {}
    for reg, cov in covs.items():
        for name, m in [('all', np.ones(len(s), bool))] + [(RT_NAMES[k], t == k) for k in RT_NAMES]:
            m = m & cov
            out[reg + ':' + name] = (round(float((L[m] * hit[m]).sum() / max(L[m].sum(), 1e-9)), 3), round(float(L[m].sum() / 1000)))
    print(f'recall within {R:g} m (share of the game\'s river line length in map coverage, km): {out}')
    return out


def probe(lat, lon, src, outp, old=False):
    from PIL import Image
    S = SOURCES[src]; have, _ = list_tiles(src)
    x, y = ll2px(lat, lon, S['z']); n = 8; tx0, ty0 = int(x) // 256 - n // 2, int(y) // 256 - n // 2
    rgb, valid = load_region(src, tx0, ty0, n, n, have)
    riv, wide, ink = water_mask(rgb, valid, src, old)
    sk = thin(riv); lines = prune(trace(sk), max(4, int(round(60 / S['mpp']))))
    im = rgb.astype(np.uint8).copy()
    im[ink & ~riv] = (im[ink & ~riv] * 0.5 + np.array([255, 160, 0]) * 0.5).astype(np.uint8)
    im[riv] = (im[riv] * 0.4 + np.array([0, 200, 255]) * 0.6).astype(np.uint8)
    im[ndi.binary_dilation(sk)] = (255, 0, 0)
    Image.fromarray(im).save(outp)
    print(f'{outp}: river px {riv.mean() * 100:.2f} %, skeleton px {int(sk.sum())}, lines {len(lines)}')
    return int(sk.sum())


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'join':
        join(a[1] if len(a) > 1 else None)
    elif a and a[0] == 'probe':
        probe(float(a[1]), float(a[2]), a[3], a[4], old='--old' in a)
    elif a and a[0] == 'gamelines':
        gamelines(a[1])
    elif a and a[0] == 'gamewater':
        gamewater(a[1])
    elif a and a[0] == 'recall':
        recall(a[1], a[2], float(a[3]) if len(a) > 3 else 400.0)
    elif a and a[0] in SOURCES:
        j = int(a[a.index('--jobs') + 1]) if '--jobs' in a else 1
        run_source(a[0], '--force' in a, j)
    else:
        print(open(__file__).read().split('import sys')[0])
