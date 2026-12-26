#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, zlib
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from routes_bin import (Zones, cut_by_zones, clip_to_blocks, block_mask, seglen, HDR, IDX, LINE, NB, BLOCK_M, TEX_M,
                        UNIT, MASK_RES)

MAGIC = b'BOBRIV1\0'
CLASS_ID = {'river': 3, 'stream': 4}


def width_q(cls, width_m):
    """full strip width in quarter texels. The game draws every river line with one strip 8 texels wide (32), whose
    band shows water about a third of it. Rivers: 32, or up to 48 for map ink over 25 m wide (double-line rivers);
    streams: 24 (3/4 of the game's strip)."""
    if cls == 'stream':
        return 24
    w = 32 + (width_m - 25.0) * 0.8 if width_m > 25.0 else 32
    return int(max(32, min(48, round(w))))


class GameWater:
    """the game's own drawn water (rivers.py gamewater: 40.96 m cells, row 0 = north) grown by margin_m, in the Zones
    interface of routes_bin.py (bbox, inside), so cut_by_zones cuts map lines where they come near the game's water"""
    def __init__(self, path, margin_m):
        from scipy import ndimage as ndi
        z = np.load(path)
        shape = tuple(int(v) for v in z['shape']); self.px = int(z['px'])
        w = np.unpackbits(z['water'])[:shape[0] * shape[1]].reshape(shape).astype(bool)
        self.cell = BLOCK_M / self.px; self.nrow = shape[0]
        r = int(np.ceil(margin_m / self.cell))
        yy, xx = np.mgrid[-r:r + 1, -r:r + 1]
        disk = (xx * xx + yy * yy) * self.cell * self.cell <= margin_m * margin_m
        self.grown = ndi.binary_dilation(w, structure=disk)
        self.bbox = np.array([[0.0, 0.0, NB * BLOCK_M, NB * BLOCK_M]])
        self.water_frac = float(w.mean()); self.grown_frac = float(self.grown.mean())

    def inside(self, pts):
        c = np.floor(pts[:, 0] / self.cell).astype(np.int64); r = (self.nrow - 1) - np.floor(pts[:, 1] / self.cell).astype(np.int64)
        ok = (c >= 0) & (c < self.grown.shape[1]) & (r >= 0) & (r < self.nrow)
        out = np.zeros(len(pts), bool); out[ok] = self.grown[r[ok], c[ok]]
        return out


def river_masks(R, zones, near_m):
    """R: the map line pieces that are drawn (after the keep and water cuts). -> {(bx, bz): 64 x 64 bool, row 0 = south}:
    True (the game keeps its own river lines) where the cell centre is inside a keep zone or has no drawn map river
    within near_m metres. Blocks not in the dict
    have no map river within near_m anywhere: kept whole."""
    from scipy.spatial import cKDTree
    pts = []
    for p in R:
        if len(p) < 2:
            continue
        seg = seglen(p); c = np.concatenate([[0], np.cumsum(seg)])
        ss = np.arange(0.0, c[-1] + 1e-9, 10.0)
        pts.append(np.stack([np.interp(ss, c, p[:, 0]), np.interp(ss, c, p[:, 1])], 1))
    P = np.concatenate(pts) if pts else np.zeros((0, 2))
    tree = cKDTree(P)
    cand = set()
    g = np.floor(P / BLOCK_M).astype(int); r = int(np.ceil(near_m / BLOCK_M))
    for k in {(int(a), int(b)) for a, b in g}:
        for dx in range(-r, r + 1):
            for dz in range(-r, r + 1):
                if 0 <= k[0] + dx < NB and 0 <= k[1] + dz < NB:
                    cand.add((k[0] + dx, k[1] + dz))
    cand = sorted(cand)
    c = (np.arange(MASK_RES) + 0.5) * BLOCK_M / MASK_RES
    out = {}
    for i in range(0, len(cand), 512):
        chunk = cand[i:i + 512]
        Q = np.concatenate([np.stack(np.meshgrid(bx * BLOCK_M + c, bz * BLOCK_M + c), -1).reshape(-1, 2) for bx, bz in chunk])
        d, _ = tree.query(Q, distance_upper_bound=near_m, workers=8)
        far = ~np.isfinite(d)
        for j, (bx, bz) in enumerate(chunk):
            m = far[j * MASK_RES * MASK_RES:(j + 1) * MASK_RES * MASK_RES].reshape(MASK_RES, MASK_RES)
            zm = block_mask(zones, bx, bz)
            out[(bx, bz)] = m | zm if zm is not None else m
    return out


def build(riv_path, keep_path, out_path, min_m=150.0, near_m=400.0, water_path=None, water_m=300.0):
    R = json.load(open(riv_path))
    if R.get('format') != 'rivers1':
        raise SystemExit('%s: not rivers1' % riv_path)
    K = json.load(open(keep_path))
    if K.get('format') != 'keep1':
        raise SystemExit('%s: not keep1' % keep_path)
    zones = Zones(K['zones'])
    water = GameWater(water_path, water_m) if water_path else None
    blocks = {}; drawn = []
    st = dict(lines=0, short=0, km_in=0.0, km_cut_keep=0.0, km_cut_water=0.0, km_out=0.0, km_cls={'river': 0.0, 'stream': 0.0})
    for ln in R['lines']:
        p = np.asarray(ln['pts'], dtype=np.float64)
        if len(p) < 2:
            continue
        L = seglen(p).sum(); st['km_in'] += L / 1000
        if L < min_m:
            st['short'] += 1
            continue
        pieces = cut_by_zones(p, zones)
        kept = sum(seglen(q).sum() for q in pieces); st['km_cut_keep'] += (L - kept) / 1000
        if water is not None:
            pieces = [r for q in pieces for r in cut_by_zones(q, water)]
            k2 = sum(seglen(q).sum() for q in pieces); st['km_cut_water'] += (kept - k2) / 1000; kept = k2
        st['km_out'] += kept / 1000
        drawn += pieces
        st['km_cls'][ln['class']] += kept / 1000
        cls = CLASS_ID[ln['class']]; w = width_q(ln['class'], float(ln.get('width_m', 0.0)))
        for q in pieces:
            for key, polys in clip_to_blocks(q / TEX_M).items():
                for pl in polys:
                    blocks.setdefault(key, []).append((cls, w, 0, pl))
        st['lines'] += 1
    masks = river_masks(drawn, zones, near_m)
    data = bytearray(); idx = bytearray(IDX.size * NB * NB)
    nlines = npts = nmask = 0
    for bz in range(NB):
        for bx in range(NB):
            lst = blocks.get((bx, bz), [])
            loff = len(data); cnt = 0
            for cls, w, fl, pl in lst:
                q = np.clip(np.round(pl * UNIT), -32768, 32767).astype('<i2')
                keep = np.ones(len(q), dtype=bool); keep[1:] = np.any(q[1:] != q[:-1], axis=1)
                q = q[keep]
                if len(q) < 2:
                    continue
                if len(q) > 65535:
                    raise SystemExit('a block line with over 65535 points')
                data += LINE.pack(cls, w, fl, 0, len(q), 0) + q.tobytes()
                nlines += 1; npts += len(q); cnt += 1
            if cnt > 65535:
                raise SystemExit('block %d,%d: over 65535 lines' % (bx, bz))
            m = masks.get((bx, bz)); keepk = 1; moff = 0xFFFFFFFF
            if m is not None:
                if m.all():
                    keepk = 1
                elif not m.any():
                    keepk = 0
                else:
                    keepk = 2; moff = len(data); nmask += 1
                    data += np.packbits(m.ravel(), bitorder='little').tobytes()
            IDX.pack_into(idx, IDX.size * (bz * NB + bx), loff if cnt else 0, cnt, keepk, 0, moff)
    body = bytes(idx) + bytes(data)
    z = zlib.compress(body, 9)
    with open(out_path, 'wb') as f:
        f.write(HDR.pack(MAGIC, 1, NB, NB, 131072, UNIT, MASK_RES, nlines, npts, nmask, len(z), len(body)))
        f.write(z)
    print('wrote %s: %d bytes (body %d), %d block lines, %d points, %d blocks with lines, %d keep masks'
          % (out_path, 64 + len(z), len(body), nlines, npts, sum(1 for v in blocks.values() if v), nmask))
    print('rivers in %.1f km; lines under %.0f m dropped: %d; cut by keep zones %.1f km; cut within %.0f m of the game\'s '
          'water %.1f km%s; kept %.1f km (river %.1f, stream %.1f); zones %d'
          % (st['km_in'], min_m, st['short'], st['km_cut_keep'], water_m, st['km_cut_water'],
             ' (water %.2f %% of the map, grown %.2f %%)' % (water.water_frac * 100, water.grown_frac * 100) if water else ' (no water file)',
             st['km_out'], st['km_cls']['river'], st['km_cls']['stream'], len(zones.polys)))


def read(path):
    b = open(path, 'rb').read()
    h = HDR.unpack_from(b, 0)
    if h[0] != MAGIC or h[1] != 1:
        raise SystemExit('not a BOBRIV1 v1 file')
    body = zlib.decompress(b[64:64 + h[10]])
    assert len(body) == h[11]
    return h, body


def check(path, dump=None):
    """summary; with dump = [(bx, bz), ...] also print those blocks' lines and keep cells (the C++ harness compares)"""
    h, body = read(path)
    data = memoryview(body)[IDX.size * NB * NB:]
    nl = npt = nk = 0; km = 0.0; cls = {}
    for i in range(NB * NB):
        loff, n, keep, _, moff = IDX.unpack_from(body, IDX.size * i)
        nk += keep != 0
        o = loff
        for _ in range(n):
            c, w, fl, _, np_, _ = LINE.unpack_from(data, o); o += LINE.size
            q = np.frombuffer(data[o:o + 4 * np_], dtype='<i2').reshape(-1, 2).astype(float) / UNIT; o += 4 * np_
            nl += 1; npt += np_
            d = seglen(q).sum() * TEX_M / 1000; km += d; cls[(c, w)] = cls.get((c, w), 0) + d
    print('header', h[1:10], 'lines', nl, 'points', npt, 'blocks with keep', nk,
          'km (block pieces, overlaps counted twice) %.0f' % km)
    for k in sorted(cls):
        print('  class %d width %d: %.0f km' % (k[0], k[1], cls[k]))


def dump(path, bx, bz):
    """one block as text, in the format of tools/bob_period_rivers_test.cpp's dump (the unit test compares them)"""
    h, body = read(path)
    data = memoryview(body)[IDX.size * NB * NB:]
    loff, n, keep, _, moff = IDX.unpack_from(body, IDX.size * (bz * NB + bx))
    print('block %d,%d keep %d lines %d' % (bx, bz, keep, n))
    o = loff
    for i in range(n):
        c, w, fl, _, np_, _ = LINE.unpack_from(data, o); o += LINE.size
        q = np.frombuffer(data[o:o + 4 * np_], dtype='<i2').reshape(-1, 2); o += 4 * np_
        print('line %d cls %d w %d fl %d n %d:%s' % (i, c, w, fl, np_, ''.join(' %d,%d' % (x, y) for x, y in q)))
    rows = []
    for r in range(0, 64, 4):
        row = ''
        for c in range(0, 64, 4):
            if keep == 1: k = 1
            elif keep == 2:
                b = r * 64 + c; k = (data[moff + (b >> 3)] >> (b & 7)) & 1
            else: k = 0
            row += str(k)
        rows.append(row)
    print('mask ' + ' '.join(rows))


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'check':
        check(a[1])
    elif a and a[0] == 'dump':
        dump(a[1], int(a[2]), int(a[3]))
    elif len(a) >= 3:
        mm = float(a[a.index('--min-m') + 1]) if '--min-m' in a else 150.0
        nm = float(a[a.index('--near-m') + 1]) if '--near-m' in a else 400.0
        wp = a[a.index('--water') + 1] if '--water' in a else None
        wm = float(a[a.index('--water-m') + 1]) if '--water-m' in a else 300.0
        build(a[0], a[1], a[2], mm, nm, wp, wm)
    else:
        print(__doc__ or 'usage: rivers_bin.py RIVERS.json KEEPZONES.json OUT.bin | check OUT.bin')
        sys.exit(2)
