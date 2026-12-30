#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, math, zlib
import numpy as np
from scipy import ndimage as ndi
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gamemap
import keepzones as kz
from objects import Luc

NBLK = 512
BLOCK_M = 1310.72
PX = 256
CELL = BLOCK_M / PX
AT_GOLF, AT_WOODS, AT_AIRFIELD = 4, 15, 30
OPEN_AT = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 17, 18, 19}
TUFT_CLEAR_TRACK = 6.0
TUFT_CLEAR_ITEM = 20.0
OBJ_CLEAR_TRACK = 30.0
OBJ_CLEAR_ITEM = 90.0
CORRIDOR_HALF = 110.0
CORRIDOR_BEYOND = 1200.0
CORRIDOR_BEHIND = 300.0
LUC_DEFAULT = '/home/user/sgw/out/bob-terrain/bobluc1.bin'
K_HANGAR, K_HUT, K_BOWSER, K_TRACTOR, K_CREW, K_TREE = 1, 2, 10, 11, 12, 30
K_PEN_U, K_PEN_E, K_DUMP, K_SOCK = 40, 41, 50, 60
K_OFFICE = -2
TREE_CLEAR_ITEM = 40.0
SIZE = {K_PEN_U: (20.0, 26.0, 2.6), K_PEN_E: (20.0, 46.0, 2.6), K_DUMP: (12.0, 18.0, 3.2), K_SOCK: (4.0, 1.0, 7.5),
        K_OFFICE: (10.0, 6.0, 4.4),
        K_HANGAR: (46.0, 30.0, 10.5), K_HUT: (18.0, 7.0, 4.2), K_BOWSER: (7.5, 2.4, 2.6), K_TRACTOR: (3.4, 1.9, 2.0),
        K_CREW: (0.5, 0.35, 1.75)}


def splitmix64(x):
    x = (x + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    z = x
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return z ^ (z >> 31)


def gamedir():
    g = kz.find_gamedir()
    if not g:
        raise SystemExit('no game directory: set BOB_GAMEDIR (needs Landscap/ and GRPBIN/)')
    return g


def seg_dist(px, py, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay; L2 = dx * dx + dy * dy
    t = np.clip(((px - ax) * dx + (py - ay) * dy) / max(L2, 1e-9), 0.0, 1.0)
    return np.hypot(px - (ax + t * dx), py - (ay + t * dy))


def load_sites():
    keep = json.load(open(os.path.join(kz.PIPE, 'keepzones.json')))
    tg, _, _ = kz.collect()
    pos = {}
    for t in tg:
        pos[(t['name'], t['band'])] = list(zip(t['group'], t['groupv']))
    sites = {}
    for t in keep['targets']:
        if t['kind'] != 'airfield':
            continue
        s = sites.setdefault(t['site'], {'uid': t['site'], 'main': None, 'items': [], 'runway': [], 'elements': 0})
        s['items'].append((t['u'], t['v'])); s['items'] += pos.get((t['name'], t['band']), [])
        s['elements'] += t['group_elements']
        if t['band'].startswith('Runway'):
            s['runway'].append((t['u'], t['v']))
        if t['band'] in kz.MAIN_AF and (t['uid'] or t['name']) == t['site']:
            s['main'] = (t['u'], t['v'], t['band'])
    for z in keep['zones']:
        if z['kind'] == 'airfield' and z['uid'] in sites:
            sites[z['uid']].setdefault('polys', []).append(z['poly'])
    return [s for s in sites.values() if s['main'] and s.get('polys')]


def field_rasters(gm, s):
    P = np.array([p for pl in s['polys'] for p in pl])
    xb0, xb1 = int(P[:, 0].min() // BLOCK_M), int(P[:, 0].max() // BLOCK_M)
    zb0, zb1 = int(P[:, 1].min() // BLOCK_M), int(P[:, 1].max() // BLOCK_M)
    nbx, nbz = xb1 - xb0 + 1, zb1 - zb0 + 1
    W, H = nbx * PX, nbz * PX
    at = np.full((H, W), 255, np.uint8); route = np.zeros((H, W), bool)
    for zb in range(zb0, zb1 + 1):
        for xb in range(xb0, xb1 + 1):
            polys = gm.block(xb, zb)
            if polys is None:
                continue
            a = gamemap.raster_block(polys, PX)[::-1]
            im = Image.new('L', (PX, PX), 0); dr = ImageDraw.Draw(im)
            for typ, pts in polys:
                if typ >= 128 and len(pts) >= 3:
                    dr.polygon([(x * PX / 256.0, y * PX / 256.0) for x, y in pts], fill=1)
            r = np.asarray(im, bool)[::-1]
            r0, c0 = (zb - zb0) * PX, (xb - xb0) * PX
            at[r0:r0 + PX, c0:c0 + PX] = a; route[r0:r0 + PX, c0:c0 + PX] = r
    u0, v0 = xb0 * BLOCK_M, zb0 * BLOCK_M
    g = kz.Grid(u0 + 0.01, v0 + 0.01, u0 + W * CELL - 0.01, v0 + H * CELL - 0.01, CELL)
    g.u0, g.v1, g.w, g.h = u0, v0 + H * CELL, W, H
    zone = kz.zone_mask(g, polys=s['polys'])[::-1]
    return u0, v0, W, H, at, route, zone


def luc_shows_game(luc, xb0, zb0, nbx, nbz):
    """row 0 = south, 256 px per block: True where the ground drawn with the period ground on is grass: the game's own
    ground (class 0 none, 1 keep, 2 sea, or a block absent from the file; bob_period_ground.h keep rules) or the period
    classes 5 pasture and 7 heath. Arable and the rest (terrlib.py CLASSES) get no tufts."""
    m = np.ones((nbz * PX, nbx * PX), bool)
    if luc is None:
        return m
    for zb in range(zb0, zb0 + nbz):
        for xb in range(xb0, xb0 + nbx):
            c = luc.block(xb, zb)
            if c is None:
                continue
            if c.shape[0] != PX:
                c = np.repeat(np.repeat(c, PX // c.shape[0], 0), PX // c.shape[1], 1)
            r0, c0 = (zb - zb0) * PX, (xb - xb0) * PX
            m[r0:r0 + PX, c0:c0 + PX] = ((c <= 2) | (c == 5) | (c == 7))[::-1]
    return m

AA_ON = os.environ.get('AFD_AA', '1') != '0'
K_GUNPIT, K_SLIGHT, K_AMMO, K_PREDICT = 80, 81, 82, 83
OPEN_CLASSES = {4, 5, 7, 15}
LONDON_C = (287000.0, 351000.0)


def aa_sites(sites, luc, fields, objs, stats):
    import json as _json
    from scipy.spatial import cKDTree
    roads = _json.load(open(os.path.join(os.path.dirname(LUC_DEFAULT), 'roads.json')))
    pts = np.array([q for l in roads['lines'] for q in l['pts']], float)
    rtree = cKDTree(pts)
    keep = _json.load(open(os.path.join(kz.PIPE, 'keepzones.json')))
    kpolys = [(np.array(z['poly']), np.array(z['poly']).min(0), np.array(z['poly']).max(0)) for z in keep['zones']]
    bcache = {}
    zat = np.load(os.path.join(kz.PIPE, 'game_atmap32.npz')); gat = zat['at']; gpx = BLOCK_M / int(zat['px'])

    def game_open(u, v):
        c, r = int(u / gpx), gat.shape[0] - 1 - int(v / gpx)
        return 0 <= r < gat.shape[0] and 0 <= c < gat.shape[1] and int(gat[r, c]) in OPEN_AT

    def cls(u, v):
        xb, zb = int(u // BLOCK_M), int(v // BLOCK_M)
        if (xb, zb) not in bcache:
            bcache[(xb, zb)] = luc.block(xb, zb) if luc is not None else None
        c = bcache[(xb, zb)]
        if c is None:
            return 0
        n = c.shape[0]; i = min(int((u - xb * BLOCK_M) / BLOCK_M * n), n - 1); j = min(int(((zb + 1) * BLOCK_M - v) / BLOCK_M * n), n - 1)
        return int(c[j, i])

    def in_keep(u, v, margin):
        for P, lo, hi in kpolys:
            if lo[0] - margin <= u <= hi[0] + margin and lo[1] - margin <= v <= hi[1] + margin:
                if kz.point_in_poly(u, v, P.tolist()) or kz.dist_to_poly(u, v, P) < margin:
                    return True
        return False

    def open_spot(u, v, rad):
        for du, dv in ((0, 0), (rad, 0), (-rad, 0), (0, rad), (0, -rad), (rad * .7, rad * .7), (-rad * .7, rad * .7), (rad * .7, -rad * .7), (-rad * .7, -rad * .7)):
            if cls(u + du, v + dv) not in OPEN_CLASSES:
                return False
        for du, dv in ((0, 0), (rad + 40, 0), (-rad - 40, 0), (0, rad + 40), (0, -rad - 40)):
            if not game_open(u + du, v + dv):
                return False
        if rtree.query([u, v])[0] < rad + 15.0:
            return False
        return not in_keep(u, v, rad + 50.0)

    def find(u, v, rad, seed, reach=1500.0, used=()):
        for t in range(200):
            h = splitmix64(seed * 1000 + t)
            r = reach * math.sqrt(((h & 0xFFFF) / 65535.0)) if t else 0.0
            a = ((h >> 16) & 0xFFFF) / 65536.0 * 2 * math.pi
            pu, pv = u + r * math.cos(a), v + r * math.sin(a)
            if any(math.hypot(pu - qu, pv - qv) < sep for qu, qv, sep in used):
                continue
            if open_spot(pu, pv, rad):
                return pu, pv
        return None

    def add_field(cu, cv, rad):
        fields.append((cu - 2.56, cv - 2.56, 1, 1, bytes([0]), cu, cv, rad, 0))
        return len(fields) - 1

    def manned(pu, pv, rin, ncrew, nbox, h, fi):
        for k in range(ncrew):
            a = 2 * math.pi * (k + 0.5 * ((h >> (k * 3)) & 7) / 7.0) / ncrew
            objs.append((K_CREW, fi, pu + rin * math.cos(a), pv + rin * math.sin(a), math.degrees(a) + 180.0 + ((h >> (20 + k)) & 31) - 16.0,
                         0.5, 0.35, 1.72 + 0.06 * ((h >> (30 + k)) & 1), (h >> 8) & 0xFFFFFFFF))
        for k in range(nbox):
            a = 2 * math.pi * (k + 0.25) / max(nbox, 1) + ((h >> 40) & 0xFF) / 255.0
            objs.append((K_AMMO, fi, pu + (rin + 0.7) * math.cos(a), pv + (rin + 0.7) * math.sin(a), math.degrees(a), 1.0, 0.6, 0.55, (h >> 12) & 0xFFFFFFFF))

    def heavy(u, v, seed):
        fi = add_field(u, v, 80.0)
        h = splitmix64(seed ^ 0xAA5)
        rot = (h & 0xFFFF) / 65536.0 * 90.0
        th = math.radians(rot); c, s_ = math.cos(th), math.sin(th)
        for k, (a, b2) in enumerate(((-22, -22), (22, -22), (-22, 22), (22, 22))):
            pu, pv = u + a * c + b2 * s_, v - a * s_ + b2 * c
            objs.append((K_GUNPIT, fi, pu, pv, rot + 45.0 + 90.0 * k + ((h >> (8 + k)) & 15), 9.0, 9.0, 5.0, (h >> 16) & 0xFFFFFFFF))
            manned(pu, pv, 2.3, 4, 3, splitmix64(h ^ (k + 1)), fi)
        objs.append((K_HUT, fi, u, v, rot, 9.0, 5.0, 3.6, h & 0xFFFFFFFF))
        pu, pv = u + 9.0 * s_, v + 9.0 * c
        objs.append((K_PREDICT, fi, pu, pv, rot + 90.0, 4.0, 4.0, 2.2, h & 0xFFFFFFFF))
        manned(pu, pv, 2.6, 3, 0, splitmix64(h ^ 0x9E), fi)

    def slight(u, v, fi, seed):
        h = splitmix64(seed ^ 0x51)
        objs.append((K_SLIGHT, fi, u, v, ((h & 0xFFFF) / 65536.0) * 360.0, 7.0, 7.0, 2.6, (h >> 16) & 0xFFFFFFFF))
        manned(u, v, 1.6, 3, 1, splitmix64(h ^ 0x5C), fi)
        a = ((h >> 20) & 0xFFFF) / 65536.0 * 2 * math.pi
        objs.append((K_HUT, fi, u + 14.0 * math.cos(a), v + 14.0 * math.sin(a), math.degrees(a), 4.0, 3.0, 2.6, h & 0xFFFFFFFF))

    used = []; nh = ns = 0
    targets = []
    for k in range(24):
        h = splitmix64(0xA0A0 + k); a = 2 * math.pi * (k + ((h & 0xFF) / 255.0 - 0.5) * 0.4) / 24
        r = 13000.0 + 5000.0 * (((h >> 8) & 0xFF) / 255.0)
        targets.append((LONDON_C[0] + r * math.cos(a), LONDON_C[1] + r * math.sin(a), 0xA100 + k))
    est = [(305000.0, 352000.0), (345000.0, 350000.0)]
    for k in range(8):
        t = k / 7.0; side = 1 if k % 2 else -1
        targets.append((est[0][0] + t * (est[1][0] - est[0][0]), est[0][1] + t * (est[1][1] - est[0][1]) + side * 2500.0, 0xA200 + k))
    for s in sites:
        if s['main'][2] != 'RAF_FighterAFBAND':
            continue
        mu, mv = s['main'][0], s['main'][1]
        hh = splitmix64(zlib.crc32(s['uid'].encode()))
        for k in range(1 + (hh & 1)):
            a = ((hh >> (8 + 16 * k)) & 0xFFFF) / 65536.0 * 2 * math.pi
            targets.append((mu + 2200.0 * math.cos(a), mv + 2200.0 * math.sin(a), (hh >> 4) ^ (0xA300 + k)))
    for (u, v, seed) in targets:
        q = find(u, v, 45.0, seed, 1500.0, used)
        if q:
            heavy(q[0], q[1], seed); used.append((q[0], q[1], 400.0)); nh += 1
    for gz in range(5):
        for gx in range(12):
            h = splitmix64(0x5EA0 + gz * 64 + gx)
            cu = 215000.0 + gx * 12000.0 + ((h & 0xFFF) / 4095.0 - 0.5) * 6000.0
            cv = 290000.0 + gz * 11000.0 + (((h >> 12) & 0xFFF) / 4095.0 - 0.5) * 6000.0
            if (cu - 337948.0) * 129703.0 - (cv - 235685.0) * 89883.0 > 0.0:
                continue
            if math.hypot(cu - LONDON_C[0], cv - LONDON_C[1]) < 11000.0:
                continue
            got = []
            for k in range(3):
                a = 2 * math.pi * k / 3 + ((h >> 24) & 0xFF) / 255.0
                q = find(cu + 900.0 * math.cos(a), cv + 900.0 * math.sin(a), 25.0, (h >> 4) + k, 600.0, used)
                if q:
                    got.append(q); used.append((q[0], q[1], 300.0))
            if got:
                fi = add_field(sum(g[0] for g in got) / len(got), sum(g[1] for g in got) / len(got), 1700.0)
                for k, (pu, pv) in enumerate(got):
                    slight(pu, pv, fi, (h >> 8) + k); ns += 1
    stats.append('AA-SITES-1: %d heavy AA sites (4 gun pits and a command hut each), %d searchlight sites' % (nh, ns))
    print(stats[-1], flush=True)


def build(out, lucpath=LUC_DEFAULT):
    gm = gamemap.GameMap(gamedir())
    luc = Luc(lucpath) if lucpath and lucpath != 'none' else None
    sites = sorted(load_sites(), key=lambda s: s['uid'])
    fields = []; objs = []; stats = []
    for fi, s in enumerate(sites):
        u0, v0, W, H, at, route, zone = field_rasters(gm, s)
        cu, cv = (np.arange(W) + 0.5) * CELL + u0, (np.arange(H) + 0.5) * CELL + v0
        UU, VV = np.meshgrid(cu, cv)
        track = (at == AT_AIRFIELD) | route
        d_track = ndi.distance_transform_edt(~track) * CELL if track.any() else np.full(at.shape, 1e9)
        items = np.zeros(at.shape, bool)
        for u, v in s['items']:
            c, r = int((u - u0) / CELL), int((v - v0) / CELL)
            if 0 <= r < H and 0 <= c < W:
                items[r, c] = True
        d_item = ndi.distance_transform_edt(~items) * CELL if items.any() else np.full(at.shape, 1e9)
        grass = (at == AT_GOLF) & zone
        shows = luc_shows_game(luc, int(round(u0 / BLOCK_M)), int(round(v0 / BLOCK_M)), W // PX, H // PX)
        tuft = grass & shows & (d_track >= TUFT_CLEAR_TRACK) & (d_item >= TUFT_CLEAR_ITEM)
        mu, mv, band = s['main']
        ends = list(s['runway']) + [(mu, mv - 250.0), (mu, mv + 250.0)]
        corr = np.zeros(at.shape, bool)
        for (pu, pv) in ends:
            dx, dy = mu - pu, mv - pv; L = math.hypot(dx, dy)
            if L < 30.0:
                continue
            dx, dy = dx / L, dy / L
            a = (pu - dx * CORRIDOR_BEHIND, pv - dy * CORRIDOR_BEHIND); b = (mu + dx * CORRIDOR_BEYOND, mv + dy * CORRIDOR_BEYOND)
            corr |= seg_dist(UU, VV, a[0], a[1], b[0], b[1]) <= CORRIDOR_HALF
        for i in range(len(s['runway'])):
            for j in range(i + 1, len(s['runway'])):
                (au, av), (bu, bv) = s['runway'][i], s['runway'][j]
                corr |= seg_dist(UU, VV, au, av, bu, bv) <= CORRIDOR_HALF
        corr |= np.hypot(UU - mu, VV - mv) <= 150.0
        openg = np.isin(at, list(OPEN_AT)) & zone
        d_closed = ndi.distance_transform_edt(openg) * CELL
        d_grass_edge = ndi.distance_transform_edt(grass) * CELL
        d_to_grass = ndi.distance_transform_edt(~grass) * CELL
        ok = openg & ~corr & (d_track >= OBJ_CLEAR_TRACK) & (d_item >= OBJ_CLEAR_ITEM)
        edge = ok & (((d_grass_edge > 0) & (d_grass_edge <= 70.0)) | ((d_to_grass > 0) & (d_to_grass <= 60.0)))
        rs, cs = np.nonzero(edge)
        order = sorted(range(len(rs)), key=lambda k: splitmix64((fi << 32) ^ (int(rs[k]) << 16) ^ int(cs[k])))
        placed = []

        def free(r, c, rad, sep):
            if d_closed[r, c] < rad + 4.0 or d_track[r, c] < OBJ_CLEAR_TRACK + rad or d_item[r, c] < OBJ_CLEAR_ITEM + rad:
                return False
            u, v = cu[c], cv[r]
            r0, r1 = max(0, r - int(rad / CELL) - 1), min(H, r + int(rad / CELL) + 2)
            c0, c1 = max(0, c - int(rad / CELL) - 1), min(W, c + int(rad / CELL) + 2)
            if corr[r0:r1, c0:c1].any():
                return False
            return all(math.hypot(u - pu, v - pv) >= sep + prad for pu, pv, prad in placed)

        def heading_to_centre(u, v):
            return math.degrees(math.atan2(mu - u, mv - v))

        nh = ntree = ngrp = 0
        treeok = np.isin(at, list(OPEN_AT | {AT_WOODS}))

        def cell_of(u, v):
            return int((v - v0) / CELL), int((u - u0) / CELL)

        def free_uv(u, v, rad):
            r, c = cell_of(u, v)
            return 0 <= r < H and 0 <= c < W and free(r, c, rad, 0.0)

        def tree_ok(u, v):
            r, c = cell_of(u, v)
            if not (0 <= r < H and 0 <= c < W) or not treeok[r, c]:
                return False
            if d_track[r, c] < OBJ_CLEAR_TRACK or d_item[r, c] < TREE_CLEAR_ITEM:
                return False
            k = int(8.0 / CELL) + 1
            return not corr[max(0, r - k):r + k + 1, max(0, c - k):c + k + 1].any()

        cand = order if order else []
        if not cand:
            rs, cs = np.nonzero(ok)
            dd = np.hypot(cu[cs] - mu, cv[rs] - mv)
            sel = (dd >= 200.0) & (dd <= 900.0)
            rs, cs = rs[sel], cs[sel]
            cand = sorted(range(len(rs)), key=lambda k: splitmix64((fi << 32) ^ (int(rs[k]) << 16) ^ int(cs[k])))
        L, Wd, Ht = SIZE[K_HANGAR]; hrad = math.hypot(L, Wd) / 2
        tries = [(6, 24.0, k) for k in cand] + [(3, 16.0, k) for k in cand]
        for min_trees, gap, k in tries:
            r, c = int(rs[k]), int(cs[k]); u, v = float(cu[c]), float(cv[r])
            h = splitmix64((fi << 40) ^ (r << 20) ^ c)
            if not free(r, c, hrad, 0.0):
                continue
            hd = heading_to_centre(u, v)
            th = math.radians(hd); fx, fz = math.sin(th), math.cos(th); sx, sz = fz, -fx
            gu, gv = u + fx * (L / 2 + gap), v + fz * (L / 2 + gap)
            if not free_uv(gu, gv, 12.0):
                continue
            trees = []
            for t in range(11):
                lat = -65.0 + 13.0 * t + (((h >> (t * 4)) & 15) / 15.0 - 0.5) * 5.0
                back = L / 2 + 28.0 + (((h >> (t * 4 + 2)) & 15) / 15.0) * 9.0
                tu, tv = u + lat * sx - back * fx, v + lat * sz - back * fz
                if tree_ok(tu, tv):
                    trees.append((tu, tv, t))
            if len(trees) < min_trees:
                continue
            objs.append((K_HANGAR, fi, u, v, hd, L, Wd, Ht, h & 0xFFFFFFFF)); nh = 1
            for tu, tv, t in trees:
                ht = splitmix64(h ^ (t + 1))
                sp = 9.0 + 5.0 * ((ht & 0xFF) / 255.0); tt = 12.0 + 6.0 * (((ht >> 8) & 0xFF) / 255.0)
                objs.append((K_TREE, fi, tu, tv, ((ht >> 16) & 0xFFFF) / 65536.0 * 360.0, sp, sp, tt, ht & 0xFFFFFFFF)); ntree += 1
            gh = hd + 180.0
            def at_(a, b):
                return gu + a * sx + b * fx, gv + a * sz + b * fz
            for kind, a, b, dh in ((K_BOWSER, -6.0, 0.0, 90.0), (K_TRACTOR, 6.0, -1.0, 70.0), (K_CREW, -2.0, -4.0, 0.0),
                                   (K_CREW, -0.8, -4.6, 20.0), (K_CREW, 2.5, 3.0, 150.0), (K_CREW, 0.5, 6.0, 200.0)):
                pu, pv = at_(a, b); Lk, Wk, Hk = SIZE[kind]
                objs.append((kind, fi, pu, pv, gh + dh, Lk, Wk, Hk * (0.96 + 0.08 * ((h >> (40 + int(a + 8) % 16)) & 1)) if kind == K_CREW else Hk,
                             (h >> 4) & 0xFFFFFFFF))
            ngrp = 1
            placed.append((u, v, hrad)); placed.append((gu, gv, 12.0))
            placed.extend((tu, tv, 7.0) for tu, tv, t in trees)
            break
        nhut = 0
        npen = ndump = noff = nman = 0
        want = [K_OFFICE, K_DUMP, K_PEN_E, K_PEN_U, K_PEN_U]
        for kind in want:
            Lk, Wk, Hk = SIZE[kind]; rad = math.hypot(Lk, Wk) / 2
            sep = {K_OFFICE: 20.0, K_DUMP: 35.0}.get(kind, 30.0)
            for k in cand:
                r, c = int(rs[k]), int(cs[k]); u, v = float(cu[c]), float(cv[r])
                if not free(r, c, rad, sep):
                    continue
                h = splitmix64((fi << 40) ^ (r << 20) ^ c ^ (kind << 8))
                hd = heading_to_centre(u, v)
                if kind == K_OFFICE:
                    th = math.radians(hd); fx, fz = math.sin(th), math.cos(th); sx, sz = fz, -fx
                    wu, wv = u + 14.0 * sx + 4.0 * fx, v + 14.0 * sz + 4.0 * fz
                    if not free_uv(wu, wv, 2.0):
                        continue
                    objs.append((K_HUT, fi, u, v, hd + 90.0, Lk, Wk, Hk, h & 0xFFFFFFFF))
                    Ls, Ws, Hs = SIZE[K_SOCK]
                    objs.append((K_SOCK, fi, wu, wv, 225.0 + ((h >> 8) & 63) - 32.0, Ls, Ws, Hs, (h >> 16) & 0xFFFFFFFF))
                    placed.append((wu, wv, 2.0)); noff += 1
                else:
                    objs.append((kind, fi, u, v, hd, Lk, Wk, Hk * (0.9 + 0.2 * ((h & 0xFF) / 255.0)), h & 0xFFFFFFFF))
                    if kind == K_DUMP: ndump += 1
                    else:
                        npen += 1
                        th = math.radians(hd); fx, fz = math.sin(th), math.cos(th); sx, sz = fz, -fx
                        bays = (-11.5, 11.5) if kind == K_PEN_E else (0.0,)
                        for bi, bx in enumerate(bays):
                            hb = splitmix64(h ^ (0xBA7 + bi))
                            for k2, a, b2, dh in ((K_TRACTOR, bx + 3.5, 1.5, 90.0), (K_CREW, bx - 2.0, -2.5, 20.0), (K_CREW, bx - 0.8, -3.2, 200.0)):
                                pu, pv = u + a * sx + b2 * fx, v + a * sz + b2 * fz
                                Lk2, Wk2, Hk2 = SIZE[k2]
                                objs.append((k2, fi, pu, pv, hd + dh + ((hb >> 8) & 31) - 16.0, Lk2, Wk2, Hk2, (hb >> 16) & 0xFFFFFFFF))
                                nman += 1
                placed.append((u, v, rad))
                break
        flat = tuft.ravel().astype(np.uint8)
        rl = bytearray(); i = 0; n = flat.size
        while i < n:
            val = flat[i]; j = i
            while j < n and j - i < 128 and flat[j] == val:
                j += 1
            rl.append((int(val) << 7) | (j - i - 1)); i = j
        rad = max(math.hypot(W * CELL, H * CELL) / 2, 1.0)
        fields.append((u0, v0, W, H, bytes(rl), u0 + W * CELL / 2, v0 + H * CELL / 2, rad, int(tuft.sum())))
        stats.append('%-26s %-20s grass %6d cells (period ground not grass %6d)  tufts %6d cells (%.2f km2)  game elements %3d  runway items %d  '
                     'hangar %d trees %d groups %d pens %d dump %d office %d pen crew/tractors %d' % (s['uid'], band, int(grass.sum()), int((grass & ~shows).sum()), int(tuft.sum()),
                     tuft.sum() * CELL * CELL / 1e6, s['elements'], len(s['runway']), nh, ntree, ngrp, npen, ndump, noff, nman))
        print(stats[-1], flush=True)
    if AA_ON:
        aa_sites(sites, luc, fields, objs, stats)
    hdr_len, frec, orec = 64, 40, 36
    field_off = hdr_len; obj_off = field_off + frec * len(fields); mask_off = obj_off + orec * len(objs)
    body = bytearray(); fr = bytearray(); off = mask_off
    for (u0, v0, W, H, rl, cu_, cv_, rad, nset) in fields:
        fr += struct.pack('<ffHHIIfffI', u0, v0, W, H, off, len(rl), cu_, cv_, rad, nset) + b'\0' * 4
        body += rl; off += len(rl)
    ob = bytearray()
    for (kind, fi, u, v, hd, L, Wd, Ht, var) in objs:
        ob += struct.pack('<HHffffffII', kind, fi, u, v, hd % 360.0, L, Wd, Ht, var, 0)
    hdr = struct.pack('<8sIIIIIIf', b'BOBAFD1\0', 1, len(fields), field_off, len(objs), obj_off, PX, CELL)
    hdr += b'\0' * (hdr_len - len(hdr))
    data = hdr + bytes(fr) + bytes(ob) + bytes(body)
    with open(out, 'wb') as f:
        f.write(data)
    with open(out + '.stats.txt', 'w') as f:
        f.write('BOBAFD1 %s: %d airfields, %d objects, %d bytes; class raster %s\n' % (out, len(fields), len(objs), len(data), lucpath))
        f.write('\n'.join(stats) + '\n')
    print('wrote %s: %d airfields, %d objects, %d bytes' % (out, len(fields), len(objs), len(data)))


def read(path):
    b = open(path, 'rb').read()
    magic, ver, nf, foff, no, ooff, px, cell = struct.unpack_from('<8sIIIIIIf', b, 0)
    assert magic == b'BOBAFD1\0' and ver == 1
    fields = []
    for i in range(nf):
        u0, v0, W, H, mo, ml, cu, cv, rad, nset = struct.unpack_from('<ffHHIIfffI', b, foff + 40 * i)
        rl = b[mo:mo + ml]; flat = np.zeros(W * H, np.uint8); k = 0
        for x in rl:
            run = (x & 127) + 1; flat[k:k + run] = x >> 7; k += run
        assert k == W * H and int(flat.sum()) == nset
        fields.append((u0, v0, W, H, flat.reshape(H, W), cu, cv))
    objs = [struct.unpack_from('<HHffffffII', b, ooff + 36 * i) for i in range(no)]
    return cell, fields, objs


def view(path, uid, out):
    cell, fields, objs = read(path)
    sites = sorted(load_sites(), key=lambda s: s['uid'])
    fi = [s['uid'] for s in sites].index(uid)
    s = sites[fi]
    gm = gamemap.GameMap(gamedir())
    u0, v0, W, H, at, route, zone = field_rasters(gm, s)
    pal = kz.palette()
    img = pal[at][::-1].copy()
    m = fields[fi][4][::-1]
    img[m.astype(bool)] = (img[m.astype(bool)] * 0.55 + np.array([20, 90, 20]) * 0.45).astype(np.uint8)
    img[route[::-1]] = (90, 90, 90)
    im = Image.fromarray(img); dr = ImageDraw.Draw(im)
    col = {K_PEN_U: (150, 120, 60), K_PEN_E: (150, 120, 60), K_DUMP: (60, 60, 60), K_SOCK: (255, 120, 0), K_TREE: (20, 70, 20), K_HANGAR: (120, 60, 20), K_HUT: (200, 120, 40), K_BOWSER: (255, 0, 0), K_TRACTOR: (0, 0, 255), K_CREW: (0, 0, 0)}
    for (kind, f, u, v, hd, L, Wd, Ht, var, _) in objs:
        if f != fi:
            continue
        th = math.radians(hd); fx, fz = math.sin(th), math.cos(th); sx, sz = fz, -fx
        pts = []
        for a, b2 in ((-Wd / 2, -L / 2), (Wd / 2, -L / 2), (Wd / 2, L / 2), (-Wd / 2, L / 2)):
            pu, pv = u + a * sx + b2 * fx, v + a * sz + b2 * fz
            pts.append(((pu - u0) / cell, H - (pv - v0) / cell))
        dr.polygon(pts, fill=col[kind])
    for (u, v) in s['items']:
        x, y = (u - u0) / cell, H - (v - v0) / cell; dr.rectangle([x - 2, y - 2, x + 2, y + 2], outline=(255, 0, 0))
    for (u, v) in s['runway']:
        x, y = (u - u0) / cell, H - (v - v0) / cell; dr.ellipse([x - 5, y - 5, x + 5, y + 5], outline=(255, 255, 0))
    im.save(out)
    print('wrote', out)


if __name__ == '__main__':
    if len(sys.argv) >= 3 and sys.argv[1] == 'build':
        build(sys.argv[2], sys.argv[4] if len(sys.argv) >= 5 and sys.argv[3] == '--luc' else LUC_DEFAULT)
    elif len(sys.argv) >= 5 and sys.argv[1] == 'view':
        view(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        raise SystemExit(__doc__ or 'usage: airfield_dress.py build OUT.bin | view OUT.bin UID OUT.png')
