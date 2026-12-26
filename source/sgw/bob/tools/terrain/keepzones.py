#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, re, json, glob, struct, math
import numpy as np
from scipy import ndimage as ndi
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.environ.get('BOB_SRC', os.path.normpath(os.path.join(HERE, '..', '..', 'SRC')))
SCRATCH = os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch')
PIPE = os.path.join(SCRATCH, 'pipeline')
BLOCK_M = 1310.72
WORLD_M = 512 * BLOCK_M
CELL = 5.0
SIMPLIFY = 2.5

KINDS = {
    'airfield': (['RAF_FighterAFBAND', 'RAF_BomberAFBAND', 'RAF_CoastalAFBAND', 'LUF_FighterLF2BAND', 'LUF_FighterLF3BAND',
                  'LUF_BomberLF2BAND', 'LUF_BomberLF3BAND', 'RunwaySBAND', 'RunwayEBAND', 'AfStaffBAND', 'AfStoresBAND',
                  'AfFieldBAND'], 400.0),
    'docks': (['DocksBAND', 'PortBAND', 'NavalBaseBAND'], 500.0),
    'radar': (['CLRadarBAND', 'CHRadarBAND'], 300.0),
    'factory': (['AircraftFactoryBAND', 'PowerStationBAND', 'OilRefineryBAND', 'IndustryBAND'], 300.0),
    'bridge': (['BritBridgeBAND'], 400.0),
    'historic': (['BritHistoricBAND'], 300.0),
}
BAND_KIND = {b: k for k, (bs, _) in KINDS.items() for b in bs}
MAIN_AF = set(KINDS['airfield'][0][:7])

def read_text(p):
    with open(p, 'rb') as f:
        return f.read().decode('latin-1')

def load_bands():
    """band name -> value (H/UNIQUEID.H), the uidbandbase order (Persons2.cpp), UID name -> value (H/UIDVALS.G)"""
    val = {}
    for line in read_text(os.path.join(SRC, 'H', 'UNIQUEID.H')).splitlines():
        if line.lstrip().startswith('//'):
            continue
        for m in re.finditer(r'(\w+BAND|\w+Band)\s*=\s*(0x[0-9a-fA-F]+|\d+)', line.split('//')[0]):
            val.setdefault(m.group(1), int(m.group(2), 0))
    t = read_text(os.path.join(SRC, 'BFIELDS', 'Persons2.cpp'))
    body = t[t.index('Persons2::uidbandbase[UIDTABLESIZE]'):]
    body = body[body.index('{') + 1:body.index('};')]
    order = [w for w in re.findall(r'^\s*(\w+)\s*,', re.sub(r'//[^\n]*', '', body), re.M)]
    base = []
    for name in order:
        v = 0 if name == 'PilotedAcBAND' and name not in val else val.get(name)
        if v is None:
            raise SystemExit('band %s has no value in UNIQUEID.H' % name)
        base.append((name, v))
    uids = {m.group(1): int(m.group(2), 0) for m in
            re.finditer(r'^\s*(UID_\w+)\s*=\s*(0x[0-9a-fA-F]+|\d+)', read_text(os.path.join(SRC, 'H', 'UIDVALS.G')), re.M)}
    return val, base, uids

def band_from_uid(base, uid):
    """Persons2::getbandfromUID: walk the table from the end, the first base <= uid wins"""
    for name, v in reversed(base):
        if uid >= v:
            return name
    return 'IllegalBAND'

TOK = re.compile(r'"[^"]*"|-?\d+|\w+|[{}=,]')

def bfi_files():
    b = os.path.join(SRC, 'BFIELDS')
    fs = [os.path.join(b, 'MAINWLD.BFI')]
    for d in ('RAFAF', 'LUFAF', 'INDUSTRY', 'RADAR'):
        fs += sorted(f for f in glob.glob(os.path.join(b, d, '*')) if f.upper().endswith('.BFI')
                     and not (d == 'RAFAF' and os.path.basename(f).upper() == 'MAINWLD.BFI'))
    return fs

def parse_bfi(path):
    """every `Kind Name = { ... }` block that carries UIDBand or SetUID: dict with name, line, kind, band, uid, shape,
    X, Z (None when the position is not a plain Abs) and parent (the Target of the nearest enclosing ItemGroup)"""
    text = read_text(path)
    toks = []
    for ln, line in enumerate(text.splitlines(), 1):
        for m in TOK.finditer(line.split('//')[0]):
            toks.append((m.group(0), ln))
    items = []
    stack = []
    i = 0; n = len(toks)
    while i < n:
        t, ln = toks[i]
        if t == '{':
            ent = {'target': None, 'item': None}
            if i >= 3 and toks[i - 1][0] == '=' and re.match(r'^[A-Za-z]\w*$', toks[i - 2][0]) \
                    and re.match(r'^[A-Z][A-Za-z]*$', toks[i - 3][0]):
                ent['item'] = {'kind': toks[i - 3][0], 'name': toks[i - 2][0], 'line': toks[i - 3][1], 'depth': len(stack)}
            stack.append(ent)
        elif t == '}':
            ent = stack.pop()
            it = ent['item']
            if it is not None and ('band' in it or 'uid' in it):
                it['parent'] = next((e['target'] for e in reversed(stack) if e['target']), None)
                items.append(it)
        elif t == 'Target' and i + 1 < n and stack:
            stack[-1]['target'] = toks[i + 1][0]
        elif stack:
            it = next((e['item'] for e in reversed(stack) if e['item'] is not None), None)
            if it is not None and len(stack) - 1 == it['depth']:
                nxt = toks[i + 1][0] if i + 1 < n else ''
                if t == 'UIDBand':
                    it['band'] = nxt
                elif t == 'SetUID':
                    it['uid'] = nxt
                elif t == 'Shape':
                    it['shape'] = nxt
                elif t == 'Posn' and 'X' not in it:
                    w = [toks[j][0] for j in range(i + 1, min(i + 30, n))]
                    def value(k):
                        if k < len(w) and re.match(r'^-?\d+$', w[k]):
                            return int(w[k]), k + 1
                        if w[k:k + 2] == ['{', 'Select']:
                            e = w.index('}', k); a = [int(q) for q in w[k + 2:e] if q != ',']
                            if 3 <= len(a) <= 4:
                                b, m, st = a[:3]; d = a[3] if len(a) == 4 and a[3] else 1
                                return b + int(st * m / d), e + 1
                        return None, k
                    it['X'] = it['Z'] = None
                    if w[:4] == ['{', 'Abs', '{', 'X']:
                        x, k = value(4)
                        if x is not None and w[k:k + 2] == [',', 'Z']:
                            z, k = value(k + 2)
                            if z is not None:
                                it['X'], it['Z'] = x, z
                                if 'Select' in w[:k]:
                                    it['select'] = True
        i += 1
    return items

_shape_cache = {}

def find_gamedir():
    for c in [os.environ.get('BOB_GAMEDIR'), os.path.join(SCRATCH, 'gamedir')]:
        if c and os.path.isdir(os.path.join(c, 'GRPBIN')):
            return c
    return None

def group_offsets(gamedir, shape):
    """the DOGROUP element offsets (dx, dz) in cm of a group shape, [] for a plain shape, None if not found"""
    if shape in _shape_cache:
        return _shape_cache[shape]
    res = None
    if gamedir and shape and shape != 'EMPTY':
        for d in ('GRPBIN', 'GRPBIN2'):
            dd = os.path.join(gamedir, d)
            if not os.path.isdir(dd):
                continue
            hit = [f for f in os.listdir(dd) if f.upper() == shape.upper() + '.BIN']
            if not hit:
                continue
            b = open(os.path.join(dd, hit[0]), 'rb').read()
            sd = 2
            scaletype = (b[sd + 2] >> 5) & 3
            res = []
            if scaletype == 3:
                p = sd + struct.unpack_from('<H', b, sd + 19)[0]
                while p + 29 <= len(b) and b[p] == 12:
                    _, shp, xo, yo, zo, ang = struct.unpack_from('<BHihih', b, p + 1)
                    res.append((xo, zo))
                    p += 29
            break
        if res is None:
            res = []
    _shape_cache[shape] = res
    return res

class Grid:
    """a local raster: cell (r, c) centred at u = u0 + (c + .5) * cell, v = v1 - (r + .5) * cell (row 0 north)"""
    def __init__(self, umin, vmin, umax, vmax, cell=CELL):
        self.cell = cell; self.u0 = math.floor(umin / cell) * cell; self.v1 = math.ceil(vmax / cell) * cell
        self.w = int(math.ceil((umax - self.u0) / cell)) + 1; self.h = int(math.ceil((self.v1 - vmin) / cell)) + 1

    def to_px(self, u, v):
        return ((np.asarray(u) - self.u0) / self.cell, (self.v1 - np.asarray(v)) / self.cell)

    def to_uv(self, x, y):
        return (self.u0 + np.asarray(x) * self.cell, self.v1 - np.asarray(y) * self.cell)

def zone_mask(grid, points=(), polys=(), lines=(), margin=0.0):
    """footprint (points, polygons [[u,v],...], polylines) grown by margin metres; holes filled"""
    img = Image.new('L', (grid.w, grid.h), 0); dr = ImageDraw.Draw(img)
    m = np.zeros((grid.h, grid.w), bool)
    for pl in polys:
        a = np.asarray(pl, float)
        x, y = grid.to_px(a[:, 0], a[:, 1])
        c0, c1 = max(int(np.floor(x.min())), 0), min(int(np.ceil(x.max())) + 1, grid.w)
        r0, r1 = max(int(np.floor(y.min())), 0), min(int(np.ceil(y.max())) + 1, grid.h)
        if c0 >= c1 or r0 >= r1:
            continue
        cx = np.arange(c0, c1) + 0.5; cy = (np.arange(r0, r1) + 0.5)[:, None]
        inside = np.zeros((r1 - r0, c1 - c0), bool)
        for (xa, ya), (xb, yb) in zip(zip(x, y), zip(np.roll(x, -1), np.roll(y, -1))):
            if ya == yb:
                continue
            spans = (ya > cy) != (yb > cy)
            xc = xa + (cy - ya) * (xb - xa) / (yb - ya)
            inside ^= spans & (cx < xc)
        m[r0:r1, c0:c1] |= inside
    for ln in lines:
        x, y = grid.to_px([p[0] for p in ln], [p[1] for p in ln]); x = x - 0.5; y = y - 0.5
        dr.line(list(zip(x.tolist(), y.tolist())), fill=1, width=1)
    m |= np.array(img, bool)
    for u, v in points:
        x, y = grid.to_px(u, v)
        m[min(max(int(y), 0), grid.h - 1), min(max(int(x), 0), grid.w - 1)] = True
    if margin > 0:
        m = ndi.distance_transform_edt(~m) * grid.cell <= margin
    return ndi.binary_fill_holes(m)

def trace(mask):
    """outer outlines of a boolean mask as closed loops of pixel-corner points (x right, y down), counter-clockwise
    in the u/v frame; one loop per 8-connected component (pixels touching only at a corner are kept apart)"""
    lab, n = ndi.label(mask, structure=np.ones((3, 3)))
    loops = []; objs = ndi.find_objects(lab)
    for k in range(1, n + 1):
        sl = objs[k - 1]
        m = np.pad(lab[sl] == k, 1)
        oy, ox = sl[0].start - 1, sl[1].start - 1
        nxt = {}
        inner = m[1:-1, 1:-1]
        for dy, dx, a, b in ((-1, 0, (1, 0), (0, 0)), (1, 0, (0, 1), (1, 1)), (0, -1, (0, 0), (0, 1)), (0, 1, (1, 1), (1, 0))):
            ys, xs = np.nonzero(inner & ~m[1 + dy:m.shape[0] - 1 + dy, 1 + dx:m.shape[1] - 1 + dx])
            ys = ys + 1; xs = xs + 1
            for y, x in zip(ys.tolist(), xs.tolist()):
                nxt.setdefault((x + a[0], y + a[1]), []).append((x + b[0], y + b[1]))
        best = None
        while nxt:
            start = min(nxt)
            loop = [start]; cur = start; prev_d = None
            while True:
                outs = nxt[cur]
                if len(outs) > 1 and prev_d is not None:
                    outs.sort(key=lambda q: ((math.atan2(q[1] - cur[1], q[0] - cur[0]) - prev_d) % (2 * math.pi)))
                q = outs.pop(0)
                if not outs:
                    del nxt[cur]
                prev_d = math.atan2(q[1] - cur[1], q[0] - cur[0]) + math.pi
                cur = q
                if cur == start:
                    break
                loop.append(cur)
            a = ring_area(loop)
            if best is None or abs(a) > abs(best[0]):
                best = (a, loop)
        loops.append([(x + ox, y + oy) for x, y in best[1]])
    return loops

def ring_area(pts):
    """signed shoelace area (positive = counter-clockwise in a y-up frame)"""
    a = np.asarray(pts, float)
    x, y = a[:, 0], a[:, 1]
    return 0.5 * float(np.dot(x, np.roll(y, -1)) - np.dot(np.roll(x, -1), y))

def simplify(pts, tol):
    """Douglas-Peucker on a closed ring"""
    a = np.asarray(pts, float)
    if len(a) < 4:
        return a
    i0 = 0; i1 = int(np.argmax(((a - a[0]) ** 2).sum(1)))
    def dp(s, e):
        idx = np.arange(s, e + 1) % len(a); seg = a[idx]
        p, q = seg[0], seg[-1]; d = q - p; L = math.hypot(*d)
        dist = (np.abs(d[0] * (seg[:, 1] - p[1]) - d[1] * (seg[:, 0] - p[0])) / L if L > 0
                else np.hypot(seg[:, 0] - p[0], seg[:, 1] - p[1]))
        k = int(np.argmax(dist))
        if dist[k] > tol and 0 < k < len(seg) - 1:
            return dp(s, s + k)[:-1] + dp(s + k, e)
        return [s % len(a), e % len(a)]
    keep = dp(i0, i1)[:-1] + dp(i1, i0 + len(a))[:-1]
    return a[keep]

def mask_polys(grid, mask):
    """outline polygons [[u, v], ...] in metres, counter-clockwise (u east, v north), simplified"""
    out = []
    for loop in trace(mask):
        x = np.array([p[0] for p in loop], float); y = np.array([p[1] for p in loop], float)
        u, v = grid.to_uv(x, y)
        ring = simplify(np.stack([u, v], 1), SIMPLIFY)
        if ring_area(ring) < 0:
            ring = ring[::-1]
        out.append([[round(float(a), 1), round(float(b), 1)] for a, b in ring])
    return out

def point_in_poly(u, v, poly):
    a = np.asarray(poly, float); x, y = a[:, 0], a[:, 1]; x2, y2 = np.roll(x, -1), np.roll(y, -1)
    c = ((y > v) != (y2 > v)) & (u < (x2 - x) * (v - y) / np.where(y2 != y, y2 - y, 1e-30) + x)
    return bool(np.count_nonzero(c) & 1)

def dist_to_poly(u, v, poly):
    """0 inside, else the distance to the nearest edge, metres"""
    if point_in_poly(u, v, poly):
        return 0.0
    a = np.asarray(poly, float); b = np.roll(a, -1, 0); d = b - a
    t = np.clip(((u - a[:, 0]) * d[:, 0] + (v - a[:, 1]) * d[:, 1]) / np.maximum((d ** 2).sum(1), 1e-12), 0, 1)
    return float(np.min(np.hypot(a[:, 0] + t * d[:, 0] - u, a[:, 1] + t * d[:, 1] - v)))

def load_atmap():
    z = np.load(os.path.join(PIPE, 'game_atmap32.npz'))
    hdr, pts = z['af_hdr'], z['af_pts']
    polys = []; o = 0
    for xb, zb, npt in hdr.tolist():
        p = pts[o:o + npt].astype(float); o += npt
        polys.append(np.stack([xb * BLOCK_M + p[:, 0] * 5.12, (zb + 1) * BLOCK_M - p[:, 1] * 5.12], 1))
    return z['at'], int(z['px']), polys

def collect():
    val, base, uids = load_bands()
    gamedir = find_gamedir()
    rel = lambda p: os.path.relpath(p, SRC)
    targets = {}; unplaced = []; mismatch = []
    for f in bfi_files():
        for it in parse_bfi(f):
            if 'uid' in it and it['uid'] in uids:
                band = band_from_uid(base, uids[it['uid']])
                if it.get('band') and it['band'] != band:
                    mismatch.append((it['uid'], it['band'], band, '%s:%d' % (rel(f), it['line'])))
            elif 'uid' in it:
                band = it.get('band'); mismatch.append((it['uid'], it.get('band'), 'unknown UID', '%s:%d' % (rel(f), it['line'])))
            else:
                band = it.get('band')
            if band not in BAND_KIND:
                continue
            src = '%s:%d' % (rel(f), it['line'])
            if it.get('X') is None:
                unplaced.append({'name': it['name'], 'uid': it.get('uid'), 'band': band, 'src': src}); continue
            key = it.get('uid') or (band, it['X'], it['Z'], it.get('shape'))
            if key in targets:
                targets[key]['dups'] += 1; continue
            shape = it.get('shape', '')
            offs = group_offsets(gamedir, shape)
            targets[key] = {'uid': it.get('uid'), 'name': it['name'], 'parent': it.get('parent'), 'band': band,
                            'kind': BAND_KIND[band], 'u': it['X'] / 100.0, 'v': it['Z'] / 100.0, 'shape': shape,
                            'group': [(it['X'] + dx) / 100.0 for dx, dz in offs or []],
                            'groupv': [(it['Z'] + dz) / 100.0 for dx, dz in offs or []],
                            'shape_found': offs is not None, 'src': src, 'dups': 0}
    return list(targets.values()), unplaced, mismatch

def footprint(t):
    return [(t['u'], t['v'])] + list(zip(t['group'], t['groupv']))

def build():
    tg, unplaced, mismatch = collect()
    at, px, afpolys = load_atmap()
    afc = np.array([p.mean(0) for p in afpolys])
    by_uid = {t['uid']: t for t in tg if t['uid']}
    afs = [t for t in tg if t['band'] in MAIN_AF]
    sites = {}; far = []
    for t in tg:
        if t['kind'] == 'bridge':
            key = 'LONDON_BRIDGES'
        elif t['kind'] == 'airfield':
            if t['band'] in MAIN_AF:
                key = t['uid'] or t['name']
            elif t['parent'] in by_uid and by_uid[t['parent']]['band'] in MAIN_AF and \
                    math.hypot(by_uid[t['parent']]['u'] - t['u'], by_uid[t['parent']]['v'] - t['v']) < 5000:
                key = t['parent']
            else:
                if t['parent'] in by_uid:
                    far.append((t['name'], t['band'], t['parent'], round(t['u']), round(t['v']), t['src']))
                d = [(math.hypot(a['u'] - t['u'], a['v'] - t['v']), a) for a in afs]
                dmin, a = min(d, key=lambda q: q[0]) if d else (1e9, None)
                key = (a['uid'] or a['name']) if dmin < 3000 else (t['uid'] or t['name'])
        else:
            key = t['uid'] or t['name']
        t['site'] = key
        sites.setdefault(key, []).append(t)
    zones = []; afcheck = []
    for key, mem in sorted(sites.items(), key=lambda kv: str(kv[0])):
        main = next((m for m in mem if (m['uid'] or m['name']) == key), mem[0])
        kind = main['kind']; margin = max(KINDS[m['kind']][1] for m in mem)
        pts = [p for m in mem for p in footprint(m)]
        polys = []; lines = []
        if kind == 'airfield':
            P = np.array(pts)
            near = [i for i in range(len(afpolys)) if np.min(np.hypot(*(P - afc[i]).T)) < 4000]
            if near:
                cand = [afpolys[i] for i in near]
                allp = np.concatenate(cand + [P])
                g = Grid(allp[:, 0].min() - 50, allp[:, 1].min() - 50, allp[:, 0].max() + 50, allp[:, 1].max() + 50, 10.0)
                m = zone_mask(g, polys=[c.tolist() for c in cand])
                lab, n = ndi.label(m, structure=np.ones((3, 3)))
                seed = zone_mask(g, points=pts, margin=600.0)
                hit = set(np.unique(lab[seed & (lab > 0)]).tolist())
                for i, c in zip(near, cand):
                    x, y = g.to_px(c[:, 0], c[:, 1])
                    xi = np.clip(x.astype(int), 0, g.w - 1); yi = np.clip(y.astype(int), 0, g.h - 1)
                    cx, cy = g.to_px(*c.mean(0))
                    labs = set(lab[yi, xi].tolist()) | {lab[min(int(cy), g.h - 1), min(int(cx), g.w - 1)]}
                    if labs & hit:
                        polys.append(c.tolist())
            for m_ in mem:
                if m_['band'] in MAIN_AF:
                    d = min((dist_to_poly(m_['u'], m_['v'], p) for p in afpolys
                             if abs(p[:, 0].mean() - m_['u']) < 6000 and abs(p[:, 1].mean() - m_['v']) < 6000), default=None)
                    afcheck.append((m_['uid'] or m_['name'], m_['band'], m_['u'], m_['v'], d, len(polys)))
        elif kind == 'bridge':
            br = [m for m in mem if m['uid'] != 'UID_BR_TOWERLONDON'] or mem
            order = chain_west_to_east([(m['u'], m['v']) for m in br])
            lines.append(order)
            L = np.array(order)
            g0 = Grid(L[:, 0].min() - 600, L[:, 1].min() - 600, L[:, 0].max() + 600, L[:, 1].max() + 600, WORLD_M / at.shape[0])
            near = zone_mask(g0, lines=[order], margin=500.0)
            c0 = int(round(g0.u0 / g0.cell)); r0 = int(round((WORLD_M - g0.v1) / g0.cell))
            sub = at[r0:r0 + g0.h, c0:c0 + g0.w]
            wet = np.isin(sub, (20, 21)) & near[:sub.shape[0], :sub.shape[1]]
            ys, xs = np.nonzero(wet)
            uu, vv = g0.to_uv(xs + 0.5, ys + 0.5)
            pts = pts + list(zip(uu.tolist(), vv.tolist()))
        P = np.array(pts + [q for p in polys for q in p])
        ext = max(np.ptp(P[:, 0]), np.ptp(P[:, 1]))
        if ext > 15000:
            print('  warning: site %s spans %.0f m (%d members)' % (key, ext, len(mem)), flush=True)
        pad = margin + 30
        g = Grid(P[:, 0].min() - pad, P[:, 1].min() - pad, P[:, 0].max() + pad, P[:, 1].max() + pad)
        mask = zone_mask(g, points=pts, polys=polys, lines=lines, margin=margin)
        for poly in mask_polys(g, mask):
            zones.append({'id': len(zones), 'kind': kind, 'band': main['band'], 'uid': main['uid'] or main['name'],
                          'margin_m': margin, 'src': main['src'], 'members': len(mem),
                          'airfield_polys': len(polys) if kind == 'airfield' else None,
                          'area_km2': round(abs(ring_area(poly)) / 1e6, 4), 'poly': poly})
    out = {'format': 'keep1',
           'units': 'game metres; u east, v north from the world south-west corner (FORMAT.md common frame)',
           'source': 'SRC/BFIELDS MAINWLD.BFI, RAFAF/, LUFAF/, INDUSTRY/, RADAR/ (RAFAF/MAINWLD.BFI skipped, stale); '
                     'GRPBIN group shapes; game_atmap32.npz AT_airField polygons and area types',
           'margins_m': {k: m for k, (_, m) in KINDS.items()},
           'zones': zones,
           'targets': [{'uid': t['uid'], 'name': t['name'], 'parent': t['parent'], 'band': t['band'], 'kind': t['kind'],
                        'u': round(t['u'], 2), 'v': round(t['v'], 2), 'shape': t['shape'], 'group_elements': len(t['group']),
                        'site': str(t['site']), 'src': t['src']} for t in sorted(tg, key=lambda t: (t['band'], t['src']))],
           'unplaced': unplaced}
    os.makedirs(PIPE, exist_ok=True)
    path = os.path.join(PIPE, 'keepzones.json')
    with open(path, 'w') as f:
        json.dump(out, f, separators=(',', ':'))
    from collections import Counter
    print('wrote', path, 'targets', len(tg), 'zones', len(zones), 'unplaced', len(unplaced))
    for b, c in sorted(Counter(t['band'] for t in tg).items()):
        print(f'  {b:22s} {c}')
    print('zones per kind', dict(Counter(z['kind'] for z in zones)))
    print('group shapes', sum(1 for t in tg if t['group']), 'shape not found', sorted({t['shape'] for t in tg if not t['shape_found'] and t['shape'] not in ('', 'EMPTY')})[:20])
    print('airfield parts placed > 5 km from their airfield (zoned on their own):', far)
    print('band mismatches (UIDBand vs getbandfromUID)', len(mismatch), mismatch[:8])
    ds = [d for *_, d, _ in afcheck if d is not None]
    print('airfield item -> nearest AT_airField polygon: %d items, inside %d, median %.0f m, max %.0f m' %
          (len(afcheck), sum(1 for d in ds if d == 0), float(np.median(ds)) if ds else -1, max(ds) if ds else -1))
    for a in sorted(afcheck, key=lambda a: -(a[4] if a[4] is not None else 1e9))[:12]:
        print('   %-28s %-20s u %9.1f v %9.1f  dist %s  parts %d' % (a[0], a[1], a[2], a[3], 'none' if a[4] is None else '%.0f' % a[4], a[5]))
    with open(os.path.join(PIPE, 'keepzones_afcheck.txt'), 'w') as f:
        for a in afcheck:
            f.write('%s %s %.1f %.1f %s %d\n' % (a[0], a[1], a[2], a[3], 'none' if a[4] is None else '%.1f' % a[4], a[5]))

def chain_west_to_east(pts):
    """order points into one line: start at the westmost, then always the nearest unused point"""
    left = list(pts); cur = min(left); left.remove(cur); out = [cur]
    while left:
        cur = min(left, key=lambda p: math.hypot(p[0] - cur[0], p[1] - cur[1])); left.remove(cur); out.append(cur)
    return [list(p) for p in out]

def palette():
    pal = np.zeros((256, 3), np.uint8); pal[:] = (150, 185, 120)
    pal[[0, 1, 2, 18, 19]] = (130, 175, 105); pal[3:5] = (160, 195, 130); pal[5:15] = (185, 200, 135)
    pal[15] = (60, 120, 60); pal[16] = (110, 140, 120); pal[17] = (150, 160, 110)
    pal[20] = (70, 100, 170); pal[21] = (60, 130, 230); pal[22] = (190, 170, 150); pal[[23, 24]] = (170, 150, 140)
    pal[[25, 26, 27, 31]] = (140, 130, 130); pal[28] = (225, 215, 160); pal[29] = (240, 240, 235); pal[30] = (230, 110, 230)
    pal[255] = (0, 0, 0)
    return pal

COL = {'airfield': (255, 0, 0), 'docks': (255, 140, 0), 'radar': (0, 0, 0), 'factory': (120, 0, 160),
       'bridge': (255, 255, 0), 'historic': (0, 90, 255)}

def view(out):
    d = json.load(open(os.path.join(PIPE, 'keepzones.json')))
    at, px, _ = load_atmap(); pal = palette(); mpp = BLOCK_M / px
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)

    def render(u0, v0, u1, v1, scale, path, width=1, dots=False):
        c0, c1 = int(u0 / mpp), int(math.ceil(u1 / mpp)); r0, r1 = int((WORLD_M - v1) / mpp), int(math.ceil((WORLD_M - v0) / mpp))
        sub = at[max(r0, 0):r1, max(c0, 0):c1]
        if scale < 1:
            k = int(round(1 / scale)); sub = sub[::k, ::k]; f = 1.0 / (mpp * k)
        else:
            sub = np.repeat(np.repeat(sub, int(scale), 0), int(scale), 1); f = scale / mpp
        img = Image.fromarray(pal[sub]); dr = ImageDraw.Draw(img)
        X = lambda u: (u - c0 * mpp) * f; Y = lambda v: ((WORLD_M - v) - r0 * mpp) * f
        for z in d['zones']:
            p = [(X(a), Y(b)) for a, b in z['poly']]
            dr.line(p + p[:1], fill=COL[z['kind']], width=width)
        if dots:
            for t in d['targets']:
                x, y = X(t['u']), Y(t['v'])
                dr.rectangle([x - 2, y - 2, x + 2, y + 2], outline=(0, 0, 0), fill=COL[t['kind']])
        img.save(path); print('wrote', path, img.size)

    base, ext = os.path.splitext(out)
    render(0, 0, WORLD_M, WORLD_M, 1 / 8, out, width=2)
    br = [t for t in d['targets'] if t['kind'] == 'bridge']
    cu = np.mean([t['u'] for t in br]); cv = np.mean([t['v'] for t in br])
    render(cu - 7000, cv - 5000, cu + 7000, cv + 5000, 4, base + '_london' + ext, width=2, dots=True)
    af = next((t for t in d['targets'] if t['uid'] == 'UID_AF_BIGGINHILL'), None) or \
        next(t for t in d['targets'] if t['band'] in MAIN_AF)
    render(af['u'] - 3500, af['v'] - 3500, af['u'] + 3500, af['v'] + 3500, 6,
           base + '_' + (af['uid'] or af['name']).replace('UID_AF_', '').lower() + ext, width=2, dots=True)


if __name__ == '__main__':
    a = sys.argv[1:]
    if not a or a[0] == 'build':
        build()
    elif a[0] == 'view' and len(a) > 1:
        view(a[1])
    else:
        raise SystemExit(__doc__ or 'usage: keepzones.py [build] | view OUT.png')
