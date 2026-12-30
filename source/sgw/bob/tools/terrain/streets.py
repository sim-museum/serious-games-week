#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, math, time, zlib
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

NBLK = 512
BLOCK_M = 1310.72
CELLS = 64
CELL_M = BLOCK_M / CELLS
UNIT = 16
MARGIN = 40.0
SAMPLE = 5.0
GROW = 2
CLASS = {'trunk': 1, 'trunk_link': 1, 'primary': 1, 'primary_link': 1,
         'secondary': 2, 'secondary_link': 2, 'tertiary': 2, 'tertiary_link': 2,
         'unclassified': 3, 'residential': 3, 'living_street': 3, 'road': 3, 'pedestrian': 3}
SCRATCH = os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch')
PIPE = os.path.join(SCRATCH, 'pipeline')


def extract(pbf, out):
    import osmium
    t0 = time.time()
    cls, flg, offs, lat, lon = [], [], [0], [], []
    fp = osmium.FileProcessor(pbf).with_locations().with_filter(osmium.filter.EntityFilter(osmium.osm.WAY)) \
        .with_filter(osmium.filter.KeyFilter('highway'))
    n = 0
    for w in fp:
        c = CLASS.get(w.tags.get('highway', ''))
        if not c:
            continue
        try:
            pts = [(nd.location.lat, nd.location.lon) for nd in w.nodes if nd.location.valid()]
        except osmium.InvalidLocationError:
            continue
        if len(pts) < 2:
            continue
        f = 0
        if w.tags.get('bridge', 'no') not in ('no', '0') or w.tags.get('tunnel', 'no') not in ('no', '0') or \
           w.tags.get('covered', 'no') == 'yes':
            f |= 1
        cls.append(c); flg.append(f)
        for a, b in pts:
            lat.append(a); lon.append(b)
        offs.append(len(lat)); n += 1
        if n % 500000 == 0:
            print(f'  {n} ways, {len(lat)} points ({time.time() - t0:.0f} s)', flush=True)
    np.savez_compressed(out, cls=np.array(cls, np.uint8), flags=np.array(flg, np.uint8), offs=np.array(offs, np.int64),
                        lat=np.array(lat, np.float64), lon=np.array(lon, np.float64))
    print(f'{pbf}: {n} ways, {len(lat)} points -> {out} ({time.time() - t0:.0f} s)')


def read_bcells(f, i2, flags, xb, zb):
    f.seek(i2 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return None
    f.seek(off); raw = f.read(ln)
    if flags & 2:
        raw = raw[32:]
    b = np.frombuffer(raw, np.uint8)
    return np.repeat(b >> 4, (b & 15).astype(np.int64) + 1).reshape(CELLS, CELLS)


def builtup_ids(obj_path):
    """sorted global cell ids (row-major on the 32768 x 32768 world cell grid, row 0 south) of the built-up cells (values
    1..12 of the building layer) grown by GROW cells"""
    f = open(obj_path, 'rb'); h = f.read(64)
    flags, i2 = struct.unpack_from('<II', h, 40)
    f.seek(i2); idx = np.frombuffer(f.read(NBLK * NBLK * 8), '<u4').reshape(-1, 2)
    ids = []
    W = NBLK * CELLS
    for e in np.nonzero(idx[:, 1])[0]:
        zb, xb = divmod(int(e), NBLK)
        c = read_bcells(f, i2, flags, xb, zb)
        if c is None:
            continue
        m = (c >= 1) & (c <= 12)
        if not m.any():
            continue
        jj, ii = np.nonzero(m)
        gx = xb * CELLS + ii; gz = zb * CELLS + (CELLS - 1 - jj)
        for dz in range(-GROW, GROW + 1):
            for dx in range(-GROW, GROW + 1):
                ids.append((gz + dz).astype(np.int64) * W + (gx + dx))
    a = np.unique(np.concatenate(ids))
    print(f'built-up cells grown by {GROW}: {len(a)}')
    return a


def rdp(p, eps):
    """Ramer-Douglas-Peucker on an (n, 2) array; returns the kept indices"""
    keep = np.zeros(len(p), bool); keep[0] = keep[-1] = True
    st = [(0, len(p) - 1)]
    while st:
        i, j = st.pop()
        if j <= i + 1:
            continue
        a, b = p[i], p[j]; d = b - a; L = math.hypot(d[0], d[1])
        q = p[i + 1:j] - a
        dist = np.abs(q[:, 0] * d[1] - q[:, 1] * d[0]) / L if L > 1e-9 else np.hypot(q[:, 0], q[:, 1])
        k = int(np.argmax(dist))
        if dist[k] > eps:
            keep[i + 1 + k] = True; st.append((i, i + 1 + k)); st.append((i + 1 + k, j))
    return np.nonzero(keep)[0]


def clip_seg(x0, y0, x1, y1, xmin, ymin, xmax, ymax):
    """Liang-Barsky: (t0, t1) of the part of the segment inside the box, or None"""
    dx, dy = x1 - x0, y1 - y0; t0, t1 = 0.0, 1.0
    for p, q in ((-dx, x0 - xmin), (dx, xmax - x0), (-dy, y0 - ymin), (dy, ymax - y0)):
        if p == 0:
            if q < 0:
                return None
        else:
            r = q / p
            if p < 0:
                if r > t1: return None
                t0 = max(t0, r)
            else:
                if r < t0: return None
                t1 = min(t1, r)
    return t0, t1


def build(out, raws, obj_path, calib_path):
    import terrlib
    t0 = time.time()
    cal = terrlib.load_calib(calib_path)
    bu = builtup_ids(obj_path)
    W = NBLK * CELLS
    blocks = {}
    nlines = 0; npts = 0; km = {1: 0.0, 2: 0.0, 3: 0.0}; km_in = {1: 0.0, 2: 0.0, 3: 0.0}
    lid = 0
    for raw in raws:
        d = np.load(raw)
        cls, flg, offs = d['cls'], d['flags'], d['offs']
        u, v = cal.ll2uv(d['lat'], d['lon'])
        u = np.asarray(u, float); v = np.asarray(v, float)
        print(f'{raw}: {len(cls)} ways, {len(u)} points in game metres ({time.time() - t0:.0f} s)', flush=True)
        for w in range(len(cls)):
            a, b = int(offs[w]), int(offs[w + 1])
            P = np.stack([u[a:b], v[a:b]], 1)
            if (P[:, 0].max() < 0 or P[:, 1].max() < 0 or P[:, 0].min() > NBLK * BLOCK_M or P[:, 1].min() > NBLK * BLOCK_M):
                continue
            seg = np.hypot(*(P[1:] - P[:-1]).T)
            if seg.sum() < 1.0:
                continue
            arc = np.concatenate([[0.0], np.cumsum(seg)])
            km[int(cls[w])] += arc[-1] / 1000.0
            ns = max(2, int(arc[-1] / SAMPLE) + 1)
            sa = np.linspace(0.0, arc[-1], ns)
            su = np.interp(sa, arc, P[:, 0]); sv = np.interp(sa, arc, P[:, 1])
            gx = np.floor(su / CELL_M).astype(np.int64); gz = np.floor(sv / CELL_M).astype(np.int64)
            ok = (gx >= 0) & (gz >= 0) & (gx < W) & (gz < W)
            gid = gz * W + gx
            pos = np.searchsorted(bu, gid); pos[pos >= len(bu)] = 0
            inb = ok & (bu[pos] == gid)
            if not inb.any():
                continue
            runs = []
            k = 0
            while k < ns:
                if not inb[k]:
                    k += 1; continue
                s = k
                while k < ns and inb[k]:
                    k += 1
                runs.append((sa[max(0, s - 1)], sa[min(ns - 1, k)]))
            this_id = lid; lid += 1
            for ra, rb in runs:
                if rb - ra < 10.0:
                    continue
                km_in[int(cls[w])] += (rb - ra) / 1000.0
                inner = (arc > ra) & (arc < rb)
                A = np.concatenate([[ra], arc[inner], [rb]])
                Q = np.stack([np.interp(A, arc, P[:, 0]), np.interp(A, arc, P[:, 1])], 1)
                ki = rdp(Q, 1.0); Q = Q[ki]; A = A[ki]
                xb0 = int(math.floor((Q[:, 0].min() - MARGIN) / BLOCK_M)); xb1 = int(math.floor((Q[:, 0].max() + MARGIN) / BLOCK_M))
                zb0 = int(math.floor((Q[:, 1].min() - MARGIN) / BLOCK_M)); zb1 = int(math.floor((Q[:, 1].max() + MARGIN) / BLOCK_M))
                for zb in range(max(0, zb0), min(NBLK - 1, zb1) + 1):
                    for xb in range(max(0, xb0), min(NBLK - 1, xb1) + 1):
                        bx0, by0 = xb * BLOCK_M - MARGIN, zb * BLOCK_M - MARGIN
                        bx1, by1 = (xb + 1) * BLOCK_M + MARGIN, (zb + 1) * BLOCK_M + MARGIN
                        cur = []; pieces = []
                        for i in range(len(Q) - 1):
                            c = clip_seg(Q[i, 0], Q[i, 1], Q[i + 1, 0], Q[i + 1, 1], bx0, by0, bx1, by1)
                            if c is None:
                                if cur: pieces.append(cur); cur = []
                                continue
                            ta, tb = c
                            pa = (Q[i, 0] + ta * (Q[i + 1, 0] - Q[i, 0]), Q[i, 1] + ta * (Q[i + 1, 1] - Q[i, 1]), A[i] + ta * (A[i + 1] - A[i]))
                            pb = (Q[i, 0] + tb * (Q[i + 1, 0] - Q[i, 0]), Q[i, 1] + tb * (Q[i + 1, 1] - Q[i, 1]), A[i] + tb * (A[i + 1] - A[i]))
                            if not cur:
                                cur = [pa]
                            elif abs(cur[-1][0] - pa[0]) > 1e-6 or abs(cur[-1][1] - pa[1]) > 1e-6:
                                pieces.append(cur); cur = [pa]
                            cur.append(pb)
                            if tb < 1.0:
                                pieces.append(cur); cur = []
                        if cur: pieces.append(cur)
                        for pc in pieces:
                            if len(pc) < 2 or pc[-1][2] - pc[0][2] < 0.5:
                                continue
                            xs = [int(round((p[0] - xb * BLOCK_M) * UNIT)) for p in pc]
                            ys = [int(round((p[1] - zb * BLOCK_M) * UNIT)) for p in pc]
                            pts = [(x, y) for x, y in zip(xs, ys)]
                            dd = [pts[0]] + [q for p, q in zip(pts, pts[1:]) if q != p]
                            if len(dd) < 2:
                                continue
                            rec = struct.pack('<BBHIf', int(cls[w]), int(flg[w]), len(dd), this_id, float(pc[0][2])) + \
                                b''.join(struct.pack('<hh', x, y) for x, y in dd)
                            blocks.setdefault((xb, zb), []).append(rec)
                            nlines += 1; npts += len(dd)
            if w % 200000 == 0:
                print(f'  way {w}: {nlines} pieces in {len(blocks)} blocks ({time.time() - t0:.0f} s)', flush=True)
    index = np.zeros((NBLK * NBLK, 2), '<u4')
    data = bytearray(); data_off = 64 + index.nbytes
    for (xb, zb), recs in sorted(blocks.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        raw = struct.pack('<I', len(recs)) + b''.join(recs)
        z = struct.pack('<I', len(raw)) + zlib.compress(raw, 9)
        index[zb * NBLK + xb] = (len(data), len(z)); data += z
    hdr = b'BOBSTR1\0' + struct.pack('<10I', 1, NBLK, NBLK, 131072, UNIT, nlines, npts, 64, data_off, int(MARGIN)) + bytes(16)
    assert len(hdr) == 64
    with open(out, 'wb') as f:
        f.write(hdr); f.write(index.tobytes()); f.write(data)
    st = {'pieces': nlines, 'points': npts, 'blocks': len(blocks), 'lines': lid,
          'km_all': {k: round(x) for k, x in km.items()}, 'km_kept': {k: round(x) for k, x in km_in.items()},
          'sources': [os.path.basename(r) for r in raws]}
    open(out + '.stats.txt', 'w').write(json.dumps(st, indent=1) + '\n')
    print(f'wrote {out}: {os.path.getsize(out) / 1e6:.1f} MB, {st} ({time.time() - t0:.0f} s)')


def read_block(path, xb, zb):
    """[(class, flags, line_id, arc0, pts (n, 2) block-local metres)]"""
    f = open(path, 'rb'); h = f.read(64)
    data_off = struct.unpack_from('<I', h, 40)[0]
    f.seek(64 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return []
    f.seek(data_off + off); b = zlib.decompress(f.read(ln)[4:])
    n = struct.unpack_from('<I', b, 0)[0]; p = 4; out = []
    for _ in range(n):
        c, fl, np_, lid, a0 = struct.unpack_from('<BBHIf', b, p); p += 12
        xy = np.frombuffer(b, '<i2', 2 * np_, p).reshape(-1, 2) / UNIT; p += 4 * np_
        out.append((c, fl, lid, a0, xy))
    return out


def view(path, xb0, zb0, n, out, obj=None):
    from PIL import Image, ImageDraw
    S = 512
    im = Image.new('RGB', (S * n, S * n), (235, 235, 225)); dr = ImageDraw.Draw(im)
    if obj:
        f = open(obj, 'rb'); h = f.read(64); flags, i2 = struct.unpack_from('<II', h, 40)
        for zb in range(zb0, zb0 + n):
            for xb in range(xb0, xb0 + n):
                c = read_bcells(f, i2, flags, xb, zb)
                if c is None: continue
                for j in range(CELLS):
                    for i in range(CELLS):
                        v = c[j, i]
                        if 1 <= v <= 12:
                            col = (200, 170, 150) if v == 1 else (180, 140, 120) if v in (2, 12) or 4 <= v <= 7 else (150, 110, 100)
                            x = (xb - xb0) * S + i * S // CELLS; y = (zb0 + n - 1 - zb) * S + j * S // CELLS
                            dr.rectangle([x, y, x + S // CELLS - 1, y + S // CELLS - 1], fill=col)
    colc = {1: (200, 0, 0), 2: (220, 120, 0), 3: (40, 40, 40)}
    for zb in range(zb0, zb0 + n):
        for xb in range(xb0, xb0 + n):
            for c, fl, lid, a0, xy in read_block(path, xb, zb):
                pts = [((xb - xb0) * S + x * S / BLOCK_M, (zb0 + n - 1 - zb) * S + (BLOCK_M - y) * S / BLOCK_M) for x, y in xy]
                dr.line(pts, fill=(0, 120, 255) if fl & 1 else colc[c], width=2 if c < 3 else 1)
    im.save(out); print(out)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'extract':
        extract(a[1], a[2])
    elif a and a[0] == 'build':
        obj = os.path.join(PIPE, '..', 'pack', 'bobobj1.bin')
        cal = os.path.join(PIPE, 'calib_all.txt')
        rest = []; i = 2
        while i < len(a):
            if a[i] == '--obj': obj = a[i + 1]; i += 2
            elif a[i] == '--calib': cal = a[i + 1]; i += 2
            else: rest.append(a[i]); i += 1
        build(a[1], rest, obj, cal)
    elif a and a[0] == 'view':
        view(a[1], int(a[2]), int(a[3]), int(a[4]), a[5], a[6] if len(a) > 6 else None)
    else:
        print(__doc__ or open(__file__).read().split('\nimport')[0])
