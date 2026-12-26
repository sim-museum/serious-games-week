#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, math, time, zlib
import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gamemap
import terrlib

NBLK = 512
BLOCK_M = 1310.72
CELLS = 64
CELL_M = BLOCK_M / CELLS
AT_WOODS, AT_SEA, AT_STREAM, AT_AIRFIELD = 15, 20, 21, 30
NO_COPSE_AT = {AT_SEA, AT_STREAM, 22, 23, 24, 25, 26, 27, AT_AIRFIELD, 31}
SCRATCH = os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch')
PIPE = os.path.join(SCRATCH, 'pipeline')


class Luc:
    """minimal BOBLUC1 reader (FORMAT.md)"""
    def __init__(self, path):
        self.f = open(path, 'rb'); h = self.f.read(64)
        assert h[:8] == b'BOBLUC1\0', path
        (ver, self.nx, self.nz, bcm, self.flags, io, il, self.doff, ncls, self.rlo, self.rhi) = struct.unpack('<11I', h[8:52])
        self.f.seek(io); self.idx = np.frombuffer(zlib.decompress(self.f.read(il)), '<u4').reshape(-1, 2)

    def block(self, xb, zb):
        off, w = self.idx[zb * self.nx + xb]; off = int(off); w = int(w)
        ln, kind, cls = w & 0xFFFFFF, (w >> 24) & 15, (w >> 28) & 15
        if kind == 0:
            return None
        if kind == 1:
            return np.full((self.rlo, self.rlo), cls, np.uint8)
        res = self.rhi if kind == 3 else self.rlo
        self.f.seek(self.doff + off); raw = zlib.decompress(self.f.read(ln))
        assert not (self.flags & 1)
        return np.frombuffer(raw, np.uint8).reshape(res, res)


def to_cells(mask):
    """res x res bool (row 0 north) -> 64 x 64 bool, a cell set when at least half its pixels are"""
    r = mask.shape[0] // CELLS
    return mask.reshape(CELLS, r, CELLS, r).mean(axis=(1, 3)) >= 0.5


class BlockMasks:
    """vector layers rasterised per block at 64 px (one pixel = one cell): {(xb, zb): uint8 64x64}"""
    def __init__(self):
        self.m = {}

    def _canvas(self, us, vs, pad):
        xb0 = max(0, int(math.floor((min(us) - pad) / BLOCK_M))); xb1 = min(NBLK - 1, int(math.floor((max(us) + pad) / BLOCK_M)))
        zb0 = max(0, int(math.floor((min(vs) - pad) / BLOCK_M))); zb1 = min(NBLK - 1, int(math.floor((max(vs) + pad) / BLOCK_M)))
        W, H = (xb1 - xb0 + 1) * CELLS, (zb1 - zb0 + 1) * CELLS
        return xb0, xb1, zb0, zb1, W, H

    def _px(self, u, v, xb0, zb1):
        return ((u - xb0 * BLOCK_M) / CELL_M, ((zb1 + 1) * BLOCK_M - v) / CELL_M)

    def _store(self, im, xb0, xb1, zb0, zb1):
        a = np.asarray(im)
        for zb in range(zb0, zb1 + 1):
            for xb in range(xb0, xb1 + 1):
                r0 = (zb1 - zb) * CELLS; c0 = (xb - xb0) * CELLS
                sub = a[r0:r0 + CELLS, c0:c0 + CELLS]
                if sub.any():
                    cur = self.m.get((xb, zb))
                    self.m[(xb, zb)] = sub.copy() if cur is None else (cur | sub)

    def poly(self, pts):
        us = [p[0] for p in pts]; vs = [p[1] for p in pts]
        xb0, xb1, zb0, zb1, W, H = self._canvas(us, vs, 0)
        if W * H > 4096 * 4096:
            return
        im = Image.new('L', (W, H), 0)
        ImageDraw.Draw(im).polygon([self._px(u, v, xb0, zb1) for u, v in pts], fill=1, outline=1)
        self._store(im, xb0, xb1, zb0, zb1)

    def line(self, pts, width_px=1):
        us = [p[0] for p in pts]; vs = [p[1] for p in pts]
        xb0, xb1, zb0, zb1, W, H = self._canvas(us, vs, CELL_M)
        if W * H > 4096 * 4096:
            return
        im = Image.new('L', (W, H), 0)
        ImageDraw.Draw(im).line([self._px(u, v, xb0, zb1) for u, v in pts], fill=1, width=width_px)
        self._store(im, xb0, xb1, zb0, zb1)

    def get(self, xb, zb):
        return self.m.get((xb, zb))


def open2(m):
    """morphological opening with a 2 x 2 square: keeps only cells that belong to some fully set 2 x 2 window"""
    e = np.zeros_like(m)
    e[:-1, :-1] = m[:-1, :-1] & m[1:, :-1] & m[:-1, 1:] & m[1:, 1:]
    d = e.copy()
    d[1:, :] |= e[:-1, :]; d[:, 1:] |= e[:, :-1]; d[1:, 1:] |= e[:-1, :-1]
    return d & m


SETTLE_AT = (22, 23, 24, 25, 26, 27, 31)
RAISED_AT = (23, 25, 26)
FLAT_AT = (22, 24, 27, 31)
REGION = 16
STREET_D = 56.0
EXCL_R = {'docks': 300.0, 'factory': 200.0, 'radar': 150.0, 'historic': 150.0, 'bridge': 60.0}


def speck_mask(luc, xb, zb, cache):
    """the built-up pixels (classes 9..11) of block (xb, zb) at 5.12 m (256 x 256, row 0 north) after the speck rule of
    class_textures.txt: an 8-connected group whose bounding box is at most 28 x 28 pixels and that has fewer than 200
    pixels is not built-up. Groups are labelled over the 3 x 3 blocks around it."""
    from scipy import ndimage as ndi
    def blk(x, z):
        k = (x, z)
        if k not in cache:
            a = luc.block(x, z) if 0 <= x < NBLK and 0 <= z < NBLK else None
            if a is not None and a.shape[0] != 256:
                a = np.kron(a, np.ones((256 // a.shape[0], 256 // a.shape[0]), np.uint8))
            cache[k] = None if a is None else ((a >= 9) & (a <= 11))
        return cache[k]
    c = blk(xb, zb)
    if c is None or not c.any():
        return c, None
    big = np.zeros((768, 768), bool)
    for dz in (-1, 0, 1):
        for dx in (-1, 0, 1):
            m = blk(xb + dx, zb + dz)
            if m is not None:
                big[(1 - dz) * 256:(2 - dz) * 256, (dx + 1) * 256:(dx + 2) * 256] = m
    lab, n = ndi.label(big, np.ones((3, 3), bool))
    keep = np.ones(n + 1, bool); keep[0] = False
    cnt = np.bincount(lab.ravel(), minlength=n + 1)
    for i, sl in enumerate(ndi.find_objects(lab)):
        if sl is None:
            continue
        if sl[0].stop - sl[0].start <= 28 and sl[1].stop - sl[1].start <= 28 and cnt[i + 1] < 200:
            keep[i + 1] = False
    out = keep[lab[256:512, 256:512]]
    return out, lab


def road_frames(roads_path):
    """per region of 327.68 m: the main road direction (degrees clockwise from north, 0..179) and the street phase (m),
    length-weighted over roads.json pieces of at most 40 m; None where the region holds less than 60 m of road"""
    L = json.load(open(roads_path))['lines']
    P0 = []; P1 = []
    for ln in L:
        pts = np.asarray(ln['pts'], float)
        if len(pts) >= 2:
            P0.append(pts[:-1]); P1.append(pts[1:])
    P0 = np.concatenate(P0); P1 = np.concatenate(P1)
    d = P1 - P0; ln = np.hypot(d[:, 0], d[:, 1]); ok = ln > 0.5
    P0, d, ln = P0[ok], d[ok], ln[ok]
    ns = np.maximum(1, np.ceil(ln / 40.0).astype(int))
    idx = np.repeat(np.arange(len(ln)), ns)
    k = np.arange(len(idx)) - np.repeat(np.cumsum(ns) - ns, ns)
    f = (k + 0.5) / ns[idx]
    mid = P0[idx] + d[idx] * f[:, None]
    w = ln[idx] / ns[idx]
    th = np.arctan2(d[idx, 0], d[idx, 1])
    RM = BLOCK_M * REGION / CELLS
    NR = NBLK * CELLS // REGION
    rx = np.floor(mid[:, 0] / RM).astype(int); rz = np.floor(mid[:, 1] / RM).astype(int)
    good = (rx >= 0) & (rx < NR) & (rz >= 0) & (rz < NR)
    mid, w, th, rx, rz = mid[good], w[good], th[good], rx[good], rz[good]
    ri = rz * NR + rx
    C = np.bincount(ri, w * np.cos(2 * th), NR * NR); S = np.bincount(ri, w * np.sin(2 * th), NR * NR)
    W = np.bincount(ri, w, NR * NR)
    ang = (np.degrees(np.arctan2(S, C)) / 2.0) % 180.0
    t = np.radians(ang[ri])
    dth = np.abs(((th - t + np.pi / 2) % np.pi) - np.pi / 2)
    al = dth < np.radians(20)
    cu = (rx + 0.5) * RM; cv = (rz + 0.5) * RM
    b = (mid[:, 0] - cu) * np.cos(t) - (mid[:, 1] - cv) * np.sin(t)
    phi = 2 * np.pi * b / STREET_D
    PC = np.bincount(ri[al], (w * np.cos(phi))[al], NR * NR); PS = np.bincount(ri[al], (w * np.sin(phi))[al], NR * NR)
    ph = (np.arctan2(PS, PC) / (2 * np.pi) * STREET_D) % STREET_D
    from scipy import ndimage as ndi
    C2, S2, W2 = (a.reshape(NR, NR) for a in (C, S, W))
    angf = np.full(NR * NR, -1.0)
    for size in (9, 5):
        cs = ndi.uniform_filter(C2, size, mode='constant') * size * size
        ss = ndi.uniform_filter(S2, size, mode='constant') * size * size
        ws = ndi.uniform_filter(W2, size, mode='constant') * size * size
        ok = (ws.ravel() >= 60.0)
        angf[ok] = (np.degrees(np.arctan2(ss.ravel()[ok], cs.ravel()[ok])) / 2.0) % 180.0
    return ang, ph, W, NR, angf


class HedgeCtx:
    """the field mosaic's regions as class_textures.txt places them (country line, latlon, nearest region)"""
    def __init__(self, path=None):
        path = path or os.path.join(os.path.dirname(os.path.abspath(__file__)), 'class_textures.txt')
        self.regs = []; self.cl = None; self.ll = None
        for ln in open(path):
            w = ln.split('#')[0].split()
            if not w: continue
            if w[0] == 'region': self.regs.append((int(w[1]), float(w[2]), float(w[3]), float(w[4]), float(w[5])))
            elif w[0] == 'country_line': self.cl = [float(x) for x in w[1:5]]
            elif w[0] == 'latlon': self.ll = [float(x) for x in w[1:7]]

    def dims(self, u, v):
        U0, V0, DU, DV = self.cl
        country = 0 if (u - U0) * DV - (v - V0) * DU <= 0 else 1
        A, B, C, D_, E, F = self.ll
        lat = A * u + B * v + C; lon = D_ * u + E * v + F
        best = None
        for c, la, lo, wd, lg in self.regs:
            if c != country: continue
            d = (lat - la) ** 2 + ((lon - lo) * 0.6293203910498375) ** 2
            if best is None or d < best[0]: best = (d, wd, lg)
        return best[1], best[2]


LONDON_PARKS = (262000.0, 308000.0, 333000.0, 372000.0)


def hedge_cells(xb, zb, lab, at, keepm, roadm, hed, excl=None, urban=False, afm=None):
    """cells for hedgerow trees (tree layer value 3): on the edges of the period ground's field mosaic (the field ids of
    class_textures.txt / fields.py) in open land (raster classes arable 4, pasture 5, heath 7, orchard 8), and beside the
    map roads there; never in keep zones, on the game's water, airfields, settlements or woods"""
    import fields
    r = lab.shape[0] // CELLS
    open_c = np.isin(lab, (4, 5, 7, 8)).reshape(CELLS, r, CELLS, r).mean(axis=(1, 3)) >= 0.5
    heath_c = ((lab >= 16) & (lab <= 19)).reshape(CELLS, r, CELLS, r).mean(axis=(1, 3)) >= 0.5
    if heath_c.any():
        jj, ii = np.meshgrid(np.arange(CELLS), np.arange(CELLS), indexing='ij')
        heath_t = heath_c & (clump_noise(xb, zb, 79) > 0.80) & (fields.u01(fields.mix(xb, zb, jj, ii, 79)) < 0.7)
    else:
        heath_t = heath_c
    if not open_c.any():
        hb = np.isin(at, list(NO_COPSE_AT) + [AT_WOODS]).reshape(CELLS, 2, CELLS, 2).any(axis=(1, 3))
        return np.zeros((CELLS, CELLS), bool), heath_t & ~hb & ((keepm == 0) if keepm is not None else True)
    cu = xb * BLOCK_M + (np.arange(CELLS) + 0.5) * CELL_M
    cv = (zb + 1) * BLOCK_M - (np.arange(CELLS) + 0.5) * CELL_M
    U, V = np.meshgrid(cu, cv)
    wd, lg = hed.dims(xb * BLOCK_M + BLOCK_M / 2, zb * BLOCK_M + BLOCK_M / 2)
    fid = fields.field_ids(U, V, wd, lg)
    edge = np.zeros((CELLS, CELLS), bool)
    edge[:, :-1] |= fid[:, :-1] != fid[:, 1:]
    edge[:-1, :] |= fid[:-1, :] != fid[1:, :]
    m = edge & open_c
    clumps = heath_t.copy()
    if roadm is not None:
        rd = roadm > 0
        side = np.zeros_like(rd)
        side[1:, :] |= rd[:-1, :]; side[:-1, :] |= rd[1:, :]; side[:, 1:] |= rd[:, :-1]; side[:, :-1] |= rd[:, 1:]
        m |= side & ~rd & open_c
        m &= ~rd
    bad = np.isin(at, list(NO_COPSE_AT) + [AT_WOODS]).reshape(CELLS, 2, CELLS, 2).any(axis=(1, 3))
    m &= ~bad
    clumps &= ~bad
    if keepm is not None:
        m &= ~(keepm > 0)
        clumps &= ~(keepm > 0)
    if urban:
        park = open_c & ~bad
        edge = np.zeros_like(park)
        edge[1:, :] |= ~park[:-1, :]; edge[:-1, :] |= ~park[1:, :]; edge[:, 1:] |= ~park[:, :-1]; edge[:, :-1] |= ~park[:, 1:]
        jj, ii = np.meshgrid(np.arange(CELLS), np.arange(CELLS), indexing='ij')
        hp = fields.u01(fields.mix(xb, zb, jj, ii, 77))
        r = lab.shape[0] // CELLS
        bu = ((lab >= 9) & (lab <= 11)).reshape(CELLS, r, CELLS, r).any(axis=(1, 3)) | \
            np.isin(at, (22, 23, 24, 25, 26, 27, 31)).reshape(CELLS, 2, CELLS, 2).any(axis=(1, 3))
        from scipy import ndimage as ndi
        near3 = ndi.binary_dilation(bu, iterations=3); near8 = ndi.binary_dilation(bu, iterations=8)
        u0, u1, v0, v1 = LONDON_PARKS
        inner = (u0 <= xb * BLOCK_M + BLOCK_M / 2 <= u1 and v0 <= zb * BLOCK_M + BLOCK_M / 2 <= v1)
        pk = park & np.where(edge, (hp < 0.45) & near3, (clump_noise(xb, zb, 77) > 0.78) & (hp < 0.8) & near8 & inner)
        if afm is not None:
            pk &= ~(afm > 0)
        if excl is not None and len(excl):
            for eu, ev, er in excl:
                if abs(eu - (xb * BLOCK_M + BLOCK_M / 2)) < BLOCK_M and abs(ev - (zb * BLOCK_M + BLOCK_M / 2)) < BLOCK_M:
                    pk &= (U - eu) ** 2 + (V - ev) ** 2 >= 120.0 ** 2
        clumps |= pk
        m &= ~park
    return m, clumps


AFG = {}


def airfield_ground(keep, atmap_path):
    """GROUND-1214 (PO 12-14: airfields completely clear -- the grass round the landing area and the dispersals too):
    per airfield keep zone, the game's own airfield grass and runways (area types 4 and 30 of game_atmap32.npz, 40.96 m)
    in 8-connected pieces that touch the zone, within the zone's box grown by 800 m -- so the aerodrome's grass that runs
    on beyond the keep zone counts (Croydon) and the zone's farmland margin does not. Returns {(xb, zb): 64 x 64 bool},
    row 0 north, a cell (20.48 m) set when its 40.96 m atmap pixel is."""
    from scipy import ndimage as ndi
    at = np.load(atmap_path)['at']; N = at.shape[0]; PXM = NBLK * BLOCK_M / N
    out = {}
    zones = {}
    for z in keep['zones']:
        if z['kind'] == 'airfield':
            zones.setdefault(z['uid'], []).append(z['poly'])
    for uid, polys in zones.items():
        P = np.array([p for pl in polys for p in pl])
        u0, v0 = P.min(0) - 800.0; u1, v1 = P.max(0) + 800.0
        c0, c1 = max(0, int(u0 // PXM)), min(N - 1, int(u1 // PXM)); r0, r1 = max(0, N - 1 - int(v1 // PXM)), min(N - 1, N - 1 - int(v0 // PXM))
        sub = at[r0:r1 + 1, c0:c1 + 1] & 0x1F
        g = (sub == 4) | (sub == 30)
        im = Image.new('L', (c1 - c0 + 1, r1 - r0 + 1), 0); d = ImageDraw.Draw(im)
        for pl in polys:
            d.polygon([(u / PXM - c0 - 0.5, (N - v / PXM) - r0 - 0.5) for u, v in pl], fill=1)
        zm = np.asarray(im, bool)
        lab, n = ndi.label(g, structure=np.ones((3, 3), bool))
        keepl = np.unique(lab[g & zm]); keepl = keepl[keepl > 0]
        m = np.isin(lab, keepl)
        for r, c in zip(*np.nonzero(m)):
            R, Cc = r0 + r, c0 + c
            gz = (N - 1 - R) * 2; gx = Cc * 2
            for dz in (0, 1):
                for dx in (0, 1):
                    zz, xx = gz + dz, gx + dx
                    xb, i = divmod(xx, CELLS); zb, jj = divmod(zz, CELLS)
                    a = out.get((xb, zb))
                    if a is None:
                        a = out[(xb, zb)] = np.zeros((CELLS, CELLS), bool)
                    a[CELLS - 1 - jj, i] = True
    return out


def urban_block(luc, xb, zb, cache):
    """the period ground's parks rule (TERRAIN-PG-PARKS-1): at least 35 % of the raster pixels of the 3 x 3 blocks
    around (xb, zb) are village/town/city (classes 9-11; a 128-pixel chunk's pixel counts 4)"""
    if luc is None:
        return False
    if (xb, zb) in cache:
        return cache[(xb, zb)]
    built = 0; allp = 0
    for dz in (-1, 0, 1):
        for dx in (-1, 0, 1):
            allp += 65536
            b = luc.block(xb + dx, zb + dz)
            if b is None:
                continue
            n = int(((b >= 9) & (b <= 11)).sum())
            built += n * (4 if b.shape[0] == 128 else 1)
    r = built * 100 >= allp * 35
    cache[(xb, zb)] = r
    return r


def clump_noise(xb, zb, salt, step=4):
    """GROUND-1214 (PO 12-14: trees in clumps, never sprinkled): a smooth value noise on the 64 x 64 cells of block
    (xb, zb): u01(mix(gx, gz, salt)) at the world lattice points gx, gz (cells, multiples of `step`), bilinear between
    them. Cells where it is high form irregular clumps of 2-6 cells; FORMAT.md "Tree clumps"."""
    import fields
    j = np.arange(CELLS); i = np.arange(CELLS)
    gz = zb * CELLS + (CELLS - 1 - j)[:, None] + 0.5
    gx = xb * CELLS + i[None, :] + 0.5
    gz = np.broadcast_to(gz, (CELLS, CELLS)); gx = np.broadcast_to(gx, (CELLS, CELLS))
    x0 = np.floor(gx / step).astype(np.int64); z0 = np.floor(gz / step).astype(np.int64)
    fx = gx / step - x0; fz = gz / step - z0
    def L(a, b):
        return fields.u01(fields.mix(a * step, b * step, salt))
    return (L(x0, z0) * (1 - fx) * (1 - fz) + L(x0 + 1, z0) * fx * (1 - fz) + L(x0, z0 + 1) * (1 - fx) * fz +
            L(x0 + 1, z0 + 1) * fx * fz)


ORCHARD_CLS = (8, 19, 23)


def building_layer(gm, luc, keep, roads_path, t0, orch=None):
    """P4 v3 (FORMAT.md, BOBOBJ1 building layer): built-up cells as the period ground's towns rule draws them
    (class_textures.txt TERRAIN-PG-TOWNS-1) and a street frame per region"""
    km = BlockMasks(); ka = BlockMasks()
    excl = []
    if keep:
        for z in keep['zones']:
            if z['kind'] == 'airfield':
                ka.poly(z['poly'])
        for t in keep['targets']:
            if t['kind'] in EXCL_R:
                excl.append((t['u'], t['v'], EXCL_R[t['kind']]))
    excl = np.array(excl) if excl else np.zeros((0, 3))
    frames = road_frames(roads_path) if roads_path and os.path.exists(roads_path) else None
    bld = {}; sb = {'raised': 0, 'map': 0, 'flat': 0, 'speck_px': 0, 'dropped_airfield': 0, 'dropped_target': 0,
                    'dropped_water_woods': 0, 'regions_framed': 0, 'regions_unframed': 0, 'regions_filled': 0, 'orchard': 0}
    cache = {}
    cu = (np.arange(CELLS) + 0.5) * CELL_M
    for zb in range(NBLK):
        for g in range(8):
            for xb, polys, _ in gm.row_group(g, zb):
                has_game = any(t < 128 and (t & 0x1F) in SETTLE_AT for t, _ in polys)
                m5, _ = speck_mask(luc, xb, zb, cache) if luc else (None, None)
                om = orch.get((xb, zb)) if orch else None
                if not has_game and (m5 is None or not m5.any()) and om is None:
                    continue
                full = raster_full(polys, 128)
                at = full & 0x1F; rot = (full >> 5) & 3
                q = lambda m: m.reshape(CELLS, 2, CELLS, 2)
                cells = np.zeros((CELLS, CELLS), np.uint8)
                for code, ats in ((4, (23,)), (8, (25, 26))):
                    m = np.isin(at, ats)
                    anyc = q(m).any(axis=(1, 3))
                    r = np.where(m, rot, 0).reshape(CELLS, 2, CELLS, 2).max(axis=(1, 3))
                    sel = anyc & (cells == 0)
                    cells[sel] = code + r[sel]; sb['raised'] += int(sel.sum())
                lab = luc.block(xb, zb) if luc else None
                if m5 is not None and lab is not None:
                    lab256 = lab if lab.shape[0] == 256 else np.kron(lab, np.ones((256 // lab.shape[0],) * 2, np.uint8))
                    sb['speck_px'] += int(((lab256 >= 9) & (lab256 <= 11) & ~m5).sum())
                    for code, cl in ((1, 9), (2, 10), (3, 11)):
                        m = (m5 & (lab256 == cl)).reshape(CELLS, 4, CELLS, 4).mean(axis=(1, 3)) >= 0.5
                        m &= cells == 0; cells[m] = code; sb['map'] += int(m.sum())
                if lab is not None:
                    lab128 = lab if lab.shape[0] == 128 else lab[::2, ::2]
                    lowc = lab128 <= 2
                else:
                    lowc = np.ones((128, 128), bool)
                m = to_cells(np.isin(at, FLAT_AT) & lowc) & (cells == 0)
                cells[m] = 12; sb['flat'] += int(m.sum())
                if not cells.any() and om is None:
                    continue
                bad = q(np.isin(at, (AT_AIRFIELD, AT_SEA, AT_STREAM, AT_WOODS))).any(axis=(1, 3)) & (cells > 0)
                sb['dropped_water_woods'] += int(bad.sum()); cells[bad] = 0
                k = ka.get(xb, zb)
                if k is not None:
                    bad = (k > 0) & (cells > 0); sb['dropped_airfield'] += int(bad.sum()); cells[bad] = 0
                k = AFG.get((xb, zb))
                if k is not None:
                    bad = k & (cells > 0); sb['dropped_afground'] = sb.get('dropped_afground', 0) + int(bad.sum()); cells[bad] = 0
                if len(excl):
                    u0, v1 = xb * BLOCK_M, (zb + 1) * BLOCK_M
                    near = excl[(np.abs(excl[:, 0] - (u0 + BLOCK_M / 2)) < BLOCK_M / 2 + 300) & (np.abs(excl[:, 1] - (v1 - BLOCK_M / 2)) < BLOCK_M / 2 + 300)]
                    if len(near):
                        U = u0 + cu[None, :]; V = v1 - cu[:, None]
                        for eu, ev, er in near:
                            bad = ((U - eu) ** 2 + (V - ev) ** 2 < er * er) & (cells > 0)
                            sb['dropped_target'] += int(bad.sum()); cells[bad] = 0
                if om is not None:
                    o = om & (cells == 0); cells[o] = 13; sb['orchard'] += int(o.sum())
                if not cells.any():
                    continue
                fr = bytearray(32)
                for rz in range(4):
                    for rx in range(4):
                        ang_b, ph_b = 255, 0
                        if frames is not None:
                            ang, ph, W, NR, angf = frames
                            ri = (zb * 4 + rz) * NR + xb * 4 + rx
                            if W[ri] >= 60.0:
                                ang_b = int(round(ang[ri])) % 180; ph_b = int(round(ph[ri] / STREET_D * 256)) & 255
                            elif angf[ri] >= 0:
                                ang_b = int(round(angf[ri])) % 180; ph_b = 0; sb['regions_filled'] += 1
                        sb['regions_framed' if ang_b != 255 else 'regions_unframed'] += 1
                        fr[2 * (rz * 4 + rx)] = ang_b; fr[2 * (rz * 4 + rx) + 1] = ph_b
                bld[(xb, zb)] = bytes(fr) + rle16(cells)
        if zb % 128 == 127:
            print(f'  buildings row {zb}: {len(bld)} blocks {sb} ({time.time() - t0:.0f} s)')
    return bld, sb




def raster_full(polys, px):
    """as gamemap.raster_block, but the pixel keeps the polygon's whole type byte (rotation bits included)"""
    im = Image.new('L', (px, px), 255)
    dr = ImageDraw.Draw(im); s = px / 256.0
    for typ, pts in polys:
        if typ >= 128 or len(pts) < 3:
            continue
        dr.polygon([(a * s, b * s) for a, b in pts], fill=typ & 0x7F)
    return np.asarray(im)


def rle16(cells):
    """64x64 values 0..15 -> bytes, one byte per run: value << 4 | (run - 1), runs of 1..16 along the rows"""
    flat = cells.reshape(-1); out = bytearray(); i = 0; n = flat.size
    while i < n:
        v = int(flat[i]); j = i + 1
        while j < n and j - i < 16 and flat[j] == v:
            j += 1
        out.append((v << 4) | (j - i - 1)); i = j
    return bytes(out)


def rle(cells):
    """64x64 values 0..3 (row 0 north) -> bytes, one byte per run: value << 6 | (run - 1), runs of 1..64 along the rows"""
    flat = cells.reshape(-1); out = bytearray(); i = 0; n = flat.size
    while i < n:
        v = int(flat[i]); j = i + 1
        while j < n and j - i < 64 and flat[j] == v:
            j += 1
        out.append((v << 6) | (j - i - 1)); i = j
    return bytes(out)


def bridge_decks(keep, atmap_path, gm=None):
    """kind-1 objects: the London target bridges without a shape, deck across the game's own water. With the game map
    (gm) the water test is the game's own sea/stream polygons rasterised at 5.12 m (the towns rule draws exactly those
    as water); else the 41 m area-type map."""
    at, px = terrlib.load_atmap(atmap_path)
    res = BLOCK_M / px; H = at.shape[0]
    water = lambda u, v: (lambda c, r: 0 <= c < at.shape[1] and 0 <= r < H and (at[r, c] & 0x1F) in (AT_SEA, AT_STREAM))(
        int(u / res), int((NBLK * BLOCK_M - v) / res))
    if gm is not None:
        cache = {}
        def water(u, v):
            xb, zb = int(u // BLOCK_M), int(v // BLOCK_M)
            if (xb, zb) not in cache:
                polys = gm.block(xb, zb)
                cache[(xb, zb)] = gamemap.raster_block(polys, 256) if polys else None
            r = cache[(xb, zb)]
            if r is None:
                return False
            c = int((u - xb * BLOCK_M) / 5.12); rr = int(((zb + 1) * BLOCK_M - v) / 5.12)
            return (r[min(255, max(0, rr)), min(255, max(0, c))] & 0x1F) in (AT_SEA, AT_STREAM)
        res = 5.12
    out = []
    for k, t in enumerate(keep['targets']):
        if t['band'] != 'BritBridgeBAND' or t['shape'] != 'EMPTY':
            continue
        u0, v0 = t['u'], t['v']
        ui, vi = u0, v0
        if not water(u0, v0):
            best = None
            for r in range(1, int(820.0 / res) + 1):
                for a in range(0, 360, 5):
                    uu, vv = u0 + r * res * math.sin(math.radians(a)), v0 + r * res * math.cos(math.radians(a))
                    if water(uu, vv):
                        best = (uu, vv); break
                if best:
                    break
            if best is None:
                print(f'  {t["uid"]}: no game water within 820 m -- skipped'); continue
            u0, v0 = best
        bestL, bestA = 1e9, 0
        for a in range(0, 180, 2):
            fx, fz = math.sin(math.radians(a)), math.cos(math.radians(a))
            L = 0.0
            for sgn in (1, -1):
                s = 0.0
                while s < 1500 and water(u0 + sgn * fx * s, v0 + sgn * fz * s):
                    s += 5.0
                L += s
            if L < bestL:
                bestL, bestA = L, a
        fx, fz = math.sin(math.radians(bestA)), math.cos(math.radians(bestA))
        s1 = 0.0
        while s1 < 1500 and water(u0 + fx * s1, v0 + fz * s1):
            s1 += 5.0
        s2 = 0.0
        while s2 < 1500 and water(u0 - fx * s2, v0 - fz * s2):
            s2 += 5.0
        uc, vc = u0 + fx * (s1 - s2) * 0.5, v0 + fz * (s1 - s2) * 0.5
        length = bestL + 40.0
        moved = math.hypot(uc - ui, vc - vi)
        flags = 2 if t['uid'] in ('UID_BR_HUNGERFORDBRIDGE',) else 0
        out.append({'kind': 1, 'flags': flags, 'u': uc, 'v': vc, 'heading': float(bestA), 'length': length, 'width': 20.0, 'height': 6.0,
                    'src': k, 'uid': t['uid'], 'moved_m': round(moved, 1)})
        print(f'  deck {t["uid"]:28s} u {uc:9.1f} v {vc:9.1f} heading {bestA:3d} length {length:6.1f} m, {moved:5.0f} m from its item')
    return out


def build(out_path, luc_path, keep_path, roads_path, atmap_path):
    t0 = time.time()
    gm = gamemap.GameMap(terrlib.find_gamedir())
    luc = Luc(luc_path) if luc_path and os.path.exists(luc_path) else None
    keep = json.load(open(keep_path)) if keep_path and os.path.exists(keep_path) else None
    km = BlockMasks(); kma = BlockMasks()
    if keep:
        for z in keep['zones']:
            km.poly(z['poly'])
            if z['kind'] == 'airfield':
                kma.poly(z['poly'])
    rm = BlockMasks()
    if roads_path and os.path.exists(roads_path):
        for ln in json.load(open(roads_path))['lines']:
            if len(ln['pts']) >= 2:
                rm.line(ln['pts'])
    print(f'keep zones in {len(km.m)} blocks, roads in {len(rm.m)} blocks ({time.time() - t0:.1f} s)')
    blocks = {}
    st = {'stand': 0, 'copse': 0, 'woods_px': 0, 'woods_px_covered': 0, 'copse_dropped_keep': 0, 'copse_dropped_road': 0,
          'copse_dropped_type': 0, 'hedge': 0, 'orchard': 0}
    orch = {}
    ucache = {}
    if keep and atmap_path and os.path.exists(atmap_path):
        AFG.update(airfield_ground(keep, atmap_path))
        print(f'airfield ground in {len(AFG)} blocks, {sum(int(a.sum()) for a in AFG.values())} cells ({time.time() - t0:.0f} s)')
    hed = HedgeCtx()
    texcl = np.array([(t['u'], t['v'], 0.0) for t in keep['targets']]) if keep else None
    for zb in range(NBLK):
        for g in range(8):
            for xb, polys, _ in gm.row_group(g, zb):
                has_woods = any(t < 128 and (t & 0x1F) == AT_WOODS for t, _ in polys)
                lab = luc.block(xb, zb) if luc else None
                has_copse = lab is not None and (lab == 6).any()
                has_open = lab is not None and (np.isin(lab, (4, 5, 7, 8)).any() or (lab >= 16).any())
                if not has_woods and not has_copse and not has_open:
                    continue
                at = gamemap.raster_block(polys, 128)
                wpx = at == AT_WOODS
                stand = to_cells(wpx)
                cells = np.zeros((CELLS, CELLS), np.uint8)
                cells[stand] = 1
                st['woods_px'] += int(wpx.sum())
                st['woods_px_covered'] += int((wpx & np.kron(stand, np.ones((2, 2), bool))).sum())
                if has_copse:
                    copse = to_cells(lab == 6) & ~stand
                    bad = np.isin(at, list(NO_COPSE_AT)).reshape(CELLS, 2, CELLS, 2).any(axis=(1, 3))
                    st['copse_dropped_type'] += int((copse & bad).sum()); copse &= ~bad
                    k = km.get(xb, zb)
                    if k is not None:
                        st['copse_dropped_keep'] += int((copse & (k > 0)).sum()); copse &= ~(k > 0)
                    r = rm.get(xb, zb)
                    if r is not None:
                        st['copse_dropped_road'] += int((copse & (r > 0)).sum()); copse &= ~(r > 0)
                    copse = open2(copse)
                    cells[copse] = 2
                if has_open:
                    hedge, clumps = hedge_cells(xb, zb, lab, at, km.get(xb, zb), rm.get(xb, zb), hed, texcl,
                                                urban_block(luc, xb, zb, ucache), kma.get(xb, zb))
                    hedge &= cells == 0
                    cells[hedge] = 3; st['hedge'] += int(hedge.sum())
                    clumps &= cells == 0
                    cells[clumps] = 2; st['clump'] = st.get('clump', 0) + int(clumps.sum())
                    r = lab.shape[0] // CELLS
                    orc = np.isin(lab, ORCHARD_CLS).reshape(CELLS, r, CELLS, r).mean(axis=(1, 3)) >= 0.5
                    if orc.any():
                        orc &= (cells == 0) & ~np.isin(at, list(NO_COPSE_AT) + [AT_WOODS]).reshape(CELLS, 2, CELLS, 2).any(axis=(1, 3))
                        k = km.get(xb, zb); rd = rm.get(xb, zb)
                        if k is not None: orc &= ~(k > 0)
                        if rd is not None: orc &= ~(rd > 0)
                        orc = open2(orc)
                        if orc.any():
                            orch[(xb, zb)] = orc; st['orchard'] += int(orc.sum())
                afg = AFG.get((xb, zb))
                if afg is not None:
                    bad = afg & (cells >= 2); st['tree_dropped_afground'] = st.get('tree_dropped_afground', 0) + int(bad.sum()); cells[bad] = 0
                    if (xb, zb) in orch:
                        orch[(xb, zb)] = orch[(xb, zb)] & ~afg
                if cells.any():
                    st['stand'] += int((cells == 1).sum()); st['copse'] += int((cells == 2).sum())
                    blocks[(xb, zb)] = zlib.compress(rle(cells), 9)
        if zb % 64 == 63:
            print(f'  row {zb}: {len(blocks)} blocks, {st["stand"]} stand cells, {st["copse"]} copse cells ({time.time() - t0:.0f} s)')
    bld, sb = building_layer(gm, luc, keep, roads_path, t0, orch)
    objs = bridge_decks(keep, atmap_path, gm) if keep and atmap_path and os.path.exists(atmap_path) else []
    index = np.zeros((NBLK * NBLK, 2), '<u4')
    data = bytearray(); data_off = 64 + index.nbytes
    for (xb, zb), b in sorted(blocks.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        index[zb * NBLK + xb] = (data_off + len(data), len(b)); data += b
    index2 = np.zeros((NBLK * NBLK, 2), '<u4')
    index2_off = data_off + len(data)
    data2 = bytearray(); d2_off = index2_off + index2.nbytes
    for (xb, zb), b in sorted(bld.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        index2[zb * NBLK + xb] = (d2_off + len(data2), len(b)); data2 += b
    obj_off = d2_off + len(data2)
    ob = bytearray()
    for o in objs:
        ob += struct.pack('<HHffffffI', o['kind'], o.get('flags', 0), o['u'], o['v'], o['heading'], o['length'], o['width'], o['height'], o['src'])
    hdr = b'BOBOBJ1\0' + struct.pack('<10I', 1, NBLK, NBLK, 131072, CELLS, 64, len(objs), obj_off, 15, index2_off) + bytes(16)
    assert len(hdr) == 64
    with open(out_path, 'wb') as f:
        f.write(hdr); f.write(index.tobytes()); f.write(data); f.write(index2.tobytes()); f.write(data2); f.write(ob)
    cov = st['woods_px_covered'] / max(1, st['woods_px'])
    print(f'wrote {out_path}: {os.path.getsize(out_path) / 1e6:.2f} MB, {len(blocks)} blocks, {st["stand"]} stand cells '
          f'({st["stand"] * CELL_M ** 2 / 1e6:.0f} km2), {st["copse"]} copse cells ({st["copse"] * CELL_M ** 2 / 1e6:.0f} km2), '
          f'{len(objs)} decks; game woods pixels under a stand cell {100 * cov:.1f} %; copse cells dropped: type {st["copse_dropped_type"]}, '
          f'keep {st["copse_dropped_keep"]}, road {st["copse_dropped_road"]}; building cells {sb} in {len(bld)} blocks ({time.time() - t0:.0f} s)')
    with open(out_path + '.stats.txt', 'w') as f:
        f.write(json.dumps({**st, **{'bld_' + k: v for k, v in sb.items()}, 'blocks': len(blocks), 'decks': objs, 'coverage': cov}, indent=1) + '\n')
    if luc_path and os.path.exists(luc_path) and not os.environ.get('OBJECTS_NO_SHORE'):
        import shore
        sst = shore.band_file(out_path, out_path, luc_path)
        with open(out_path + '.stats.txt', 'a') as f:
            f.write(json.dumps({'shore_band': sst}) + '\n')


def read_cells(path, xb, zb):
    f = open(path, 'rb'); flags = struct.unpack_from('<I', f.read(64), 40)[0]
    f.seek(64 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return np.zeros((CELLS, CELLS), np.uint8)
    f.seek(off); b = f.read(ln); out = []
    if flags & 4:
        b = zlib.decompress(b)
    for c in b:
        out += [c >> 6] * ((c & 63) + 1)
    return np.array(out, np.uint8).reshape(CELLS, CELLS)


def read_bcells(path, xb, zb):
    f = open(path, 'rb'); h = f.read(64)
    flags, i2 = struct.unpack_from('<II', h, 40)
    if not (flags & 1):
        return np.zeros((CELLS, CELLS), np.uint8)
    f.seek(i2 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return np.zeros((CELLS, CELLS), np.uint8)
    f.seek(off); out = []; raw = f.read(ln)
    if flags & 2:
        raw = raw[32:]
    for c in raw:
        out += [c >> 4] * ((c & 15) + 1)
    return np.array(out, np.uint8).reshape(CELLS, CELLS)


def read_frames(path, xb, zb):
    """the 16 region frames (angle byte, phase byte) of a block's building layer, or None"""
    f = open(path, 'rb'); h = f.read(64)
    flags, i2 = struct.unpack_from('<II', h, 40)
    if not (flags & 2):
        return None
    f.seek(i2 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return None
    f.seek(off); return f.read(32)


def view(path, xb0, zb0, n, out):
    pal = np.array([[235, 230, 210], [30, 90, 30], [120, 170, 70], [255, 0, 255]], np.uint8)
    bpal = {1: (200, 150, 120), 2: (180, 110, 90), 3: (150, 80, 70), 12: (170, 120, 160)}
    im = np.zeros((n * CELLS, n * CELLS, 3), np.uint8)
    for j in range(n):
        for i in range(n):
            c = read_cells(path, xb0 + i, zb0 + j)
            tile = pal[c].copy()
            b = read_bcells(path, xb0 + i, zb0 + j)
            for v in range(1, 16):
                col = bpal.get(v, (90 + 10 * v, 40, 40) if v < 12 else (255, 0, 255))
                tile[b == v] = col
            im[(n - 1 - j) * CELLS:(n - j) * CELLS, i * CELLS:(i + 1) * CELLS] = tile
    Image.fromarray(im).resize((n * CELLS * 4, n * CELLS * 4), Image.NEAREST).save(out)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'build':
        opt = lambda k, d: a[a.index(k) + 1] if k in a else d
        build(a[1], opt('--luc', os.path.join(PIPE, 'bobluc1.bin')), opt('--keep', os.path.join(PIPE, 'keepzones.json')),
              opt('--roads', os.path.join(PIPE, 'roads.json')), opt('--atmap', os.path.join(PIPE, 'game_atmap32.npz')))
    elif a and a[0] == 'view':
        view(a[1], int(a[2]), int(a[3]), int(a[4]), a[5])
    else:
        print(__doc__ if __doc__ else open(__file__).read().split('\nimport')[0])
