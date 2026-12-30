#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, zlib, math
import numpy as np

BLOCK_M = 1310.72
NB = 512
TEX_M = BLOCK_M / 256.0
UNIT = 16
MARGIN = 6.0
MASK_RES = 64
WIDTH_Q = {'main': 32, 'secondary': 24}
CLASS_ID = {'main': 1, 'secondary': 2}
SAMPLE_M = 2.0


def seglen(p):
    return np.hypot(*np.diff(p, axis=0).T)

class Zones:
    def __init__(self, zones):
        self.polys = [np.asarray(z['poly'], dtype=np.float64) for z in zones if len(z['poly']) >= 3]
        self.bbox = np.array([[p[:, 0].min(), p[:, 1].min(), p[:, 0].max(), p[:, 1].max()] for p in self.polys]) \
            if self.polys else np.zeros((0, 4))

    def inside(self, pts):
        """even-odd test of pts (N x 2) against every zone; True where inside any zone"""
        out = np.zeros(len(pts), dtype=bool)
        if not len(pts):
            return out
        lo = pts.min(axis=0); hi = pts.max(axis=0)
        for k in np.nonzero((self.bbox[:, 0] <= hi[0]) & (self.bbox[:, 2] >= lo[0]) &
                            (self.bbox[:, 1] <= hi[1]) & (self.bbox[:, 3] >= lo[1]))[0]:
            b = self.bbox[k]
            sel = np.nonzero(~out & (pts[:, 0] >= b[0]) & (pts[:, 0] <= b[2]) & (pts[:, 1] >= b[1]) & (pts[:, 1] <= b[3]))[0]
            if not len(sel):
                continue
            x = pts[sel, 0]; y = pts[sel, 1]
            P = self.polys[k]; Q = np.roll(P, -1, axis=0)
            c = np.zeros(len(sel), dtype=bool)
            for (x1, y1), (x2, y2) in zip(P, Q):
                if y1 == y2:
                    continue
                m = (y1 > y) != (y2 > y)
                xi = x1 + (y - y1) * (x2 - x1) / (y2 - y1)
                c ^= m & (x < xi)
            out[sel] = c
        return out


def cut_by_zones(pts, zones):
    """-> list of polylines: pts with every part inside a keep zone removed (2 m sampling)"""
    lo = pts.min(axis=0); hi = pts.max(axis=0)
    if not len(zones.bbox) or not np.any((zones.bbox[:, 0] <= hi[0]) & (zones.bbox[:, 2] >= lo[0]) &
                                         (zones.bbox[:, 1] <= hi[1]) & (zones.bbox[:, 3] >= lo[1])):
        return [pts]
    seq = []; orig = []
    for a, b in zip(pts[:-1], pts[1:]):
        n = max(1, int(math.ceil(math.hypot(*(b - a)) / SAMPLE_M)))
        t = np.arange(n) / n
        seq.append(a + (b - a) * t[:, None]); o = np.zeros(n, dtype=bool); o[0] = True; orig.append(o)
    seq.append(pts[-1:]); orig.append(np.array([True]))
    S = np.concatenate(seq); O = np.concatenate(orig)
    ins = zones.inside(S)
    if not ins.any():
        return [pts]
    out = []
    i = 0; n = len(S)
    while i < n:
        if ins[i]:
            i += 1; continue
        j = i
        while j + 1 < n and not ins[j + 1]:
            j += 1
        keep = O[i:j + 1].copy(); keep[0] = keep[-1] = True
        run = S[i:j + 1][keep]
        if len(run) >= 2 and seglen(run).sum() > 1.0:
            out.append(run)
        i = j + 1
    return out

def clip_seg(x0, y0, x1, y1, xmin, ymin, xmax, ymax):
    """Liang-Barsky; -> (t0, t1) or None"""
    t0, t1 = 0.0, 1.0
    dx, dy = x1 - x0, y1 - y0
    for p, q in ((-dx, x0 - xmin), (dx, xmax - x0), (-dy, y0 - ymin), (dy, ymax - y0)):
        if p == 0:
            if q < 0:
                return None
        else:
            r = q / p
            if p < 0:
                if r > t1: return None
                if r > t0: t0 = r
            else:
                if r < t0: return None
                if r < t1: t1 = r
    return t0, t1


def clip_to_blocks(pts):
    """pts in texels (world) -> {(bx, bz): [polyline in texels relative to the block's SW corner]}"""
    res = {}
    lo = pts.min(axis=0) - MARGIN; hi = pts.max(axis=0) + MARGIN
    for bz in range(max(0, int(lo[1] // 256)), min(NB - 1, int(hi[1] // 256)) + 1):
        for bx in range(max(0, int(lo[0] // 256)), min(NB - 1, int(hi[0] // 256)) + 1):
            ox, oy = bx * 256.0, bz * 256.0
            box = (ox - MARGIN, oy - MARGIN, ox + 256 + MARGIN, oy + 256 + MARGIN)
            cur = []
            for a, b in zip(pts[:-1], pts[1:]):
                c = clip_seg(a[0], a[1], b[0], b[1], *box)
                if c is None:
                    if len(cur) >= 2: res.setdefault((bx, bz), []).append(np.array(cur) - (ox, oy))
                    cur = []; continue
                p0 = a + (b - a) * c[0]; p1 = a + (b - a) * c[1]
                if cur and c[0] == 0.0:
                    cur.append(tuple(p1))
                else:
                    if len(cur) >= 2: res.setdefault((bx, bz), []).append(np.array(cur) - (ox, oy))
                    cur = [tuple(p0), tuple(p1)]
                if c[1] < 1.0:
                    res.setdefault((bx, bz), []).append(np.array(cur) - (ox, oy)); cur = []
            if len(cur) >= 2:
                res.setdefault((bx, bz), []).append(np.array(cur) - (ox, oy))
    return res


def block_mask(zones, bx, bz):
    """-> 64 x 64 bool (row 0 = south) of cell centres inside a zone, or None when no zone touches the block"""
    u0, v0 = bx * BLOCK_M, bz * BLOCK_M
    b = zones.bbox
    if not len(b) or not np.any((b[:, 0] <= u0 + BLOCK_M) & (b[:, 2] >= u0) & (b[:, 1] <= v0 + BLOCK_M) & (b[:, 3] >= v0)):
        return None
    c = (np.arange(MASK_RES) + 0.5) * BLOCK_M / MASK_RES
    U, V = np.meshgrid(u0 + c, v0 + c)
    m = zones.inside(np.stack([U.ravel(), V.ravel()], axis=1)).reshape(MASK_RES, MASK_RES)
    return m if m.any() else None

HDR = struct.Struct('<8s11I12x')
IDX = struct.Struct('<IHBBI')
LINE = struct.Struct('<BBBBHH')


def build(roads_path, keep_path, out_path, max_bridge_m):
    R = json.load(open(roads_path))
    if R.get('format') != 'roads1':
        raise SystemExit('%s: not roads1' % roads_path)
    K = json.load(open(keep_path))
    if K.get('format') != 'keep1':
        raise SystemExit('%s: not keep1' % keep_path)
    zones = Zones(K['zones'])
    blocks = {}
    st = dict(lines=0, dropped_bridge=0, dropped_bridge_km=0.0, km_in=0.0, km_cut_keep=0.0, km_out=0.0)
    for ln in R['lines']:
        p = np.asarray(ln['pts'], dtype=np.float64)
        if len(p) < 2:
            continue
        L = seglen(p).sum(); st['km_in'] += L / 1000
        if ln['bridge'] and L > max_bridge_m:
            st['dropped_bridge'] += 1; st['dropped_bridge_km'] += L / 1000
            continue
        pieces = cut_by_zones(p, zones)
        kept = sum(seglen(q).sum() for q in pieces); st['km_cut_keep'] += (L - kept) / 1000; st['km_out'] += kept / 1000
        cls = CLASS_ID[ln['class']]; w = WIDTH_Q[ln['class']]; fl = 1 if ln['bridge'] else 0
        for q in pieces:
            for key, polys in clip_to_blocks(q / TEX_M).items():
                for pl in polys:
                    blocks.setdefault(key, []).append((cls, w, fl, pl))
        st['lines'] += 1
    masks = {}
    for b in zones.bbox:
        for bz in range(max(0, int(b[1] // BLOCK_M)), min(NB - 1, int(b[3] // BLOCK_M)) + 1):
            for bx in range(max(0, int(b[0] // BLOCK_M)), min(NB - 1, int(b[2] // BLOCK_M)) + 1):
                if (bx, bz) not in masks:
                    masks[(bx, bz)] = block_mask(zones, bx, bz)
    masks = {k: m for k, m in masks.items() if m is not None}
    data = bytearray(); idx = bytearray(IDX.size * NB * NB)
    nlines = npts = 0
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
                data += LINE.pack(cls, w, fl, 0, len(q), 0) + q.tobytes()
                nlines += 1; npts += len(q); cnt += 1
            m = masks.get((bx, bz)); keepk = 0; moff = 0xFFFFFFFF
            if m is not None:
                if m.all():
                    keepk = 1
                else:
                    keepk = 2; moff = len(data)
                    data += np.packbits(m.ravel(), bitorder='little').tobytes()
            IDX.pack_into(idx, IDX.size * (bz * NB + bx), loff if cnt else 0, cnt, keepk, 0, moff)
    body = bytes(idx) + bytes(data)
    z = zlib.compress(body, 9)
    with open(out_path, 'wb') as f:
        f.write(HDR.pack(b'BOBRTE1\0', 1, NB, NB, 131072, UNIT, MASK_RES, nlines, npts, len(masks), len(z), len(body)))
        f.write(z)
    print('wrote %s: %d bytes (body %d), %d block lines, %d points, %d blocks with lines, %d keep masks'
          % (out_path, 64 + len(z), len(body), nlines, npts, sum(1 for v in blocks.values() if v), len(masks)))
    print('roads in %.1f km; bridge runs over %.0f m dropped: %d (%.1f km); cut by keep zones %.1f km; kept %.1f km; zones %d'
          % (st['km_in'], max_bridge_m, st['dropped_bridge'], st['dropped_bridge_km'], st['km_cut_keep'], st['km_out'],
             len(zones.polys)))


def read(path):
    b = open(path, 'rb').read()
    h = HDR.unpack_from(b, 0)
    if h[0] != b'BOBRTE1\0' or h[1] != 1:
        raise SystemExit('not a BOBRTE1 v1 file')
    body = zlib.decompress(b[64:64 + h[10]])
    assert len(body) == h[11]
    return h, body


def check(path):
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
            d = seglen(q).sum() * TEX_M / 1000; km += d; cls[(c, w, fl)] = cls.get((c, w, fl), 0) + d
    print('header', h[1:10], 'lines', nl, 'points', npt, 'blocks with keep', nk,
          'km (block pieces, overlaps counted twice) %.0f' % km)
    for k in sorted(cls):
        print('  class %d width %d bridge %d: %.0f km' % (k[0], k[1], k[2], cls[k]))


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'check':
        check(a[1])
    elif len(a) >= 3:
        mb = 500.0
        if '--max-bridge-m' in a:
            mb = float(a[a.index('--max-bridge-m') + 1])
        build(a[0], a[1], a[2], mb)
    else:
        print(__doc__ or 'usage: routes_bin.py ROADS.json KEEPZONES.json OUT.bin | check OUT.bin')
        sys.exit(2)
