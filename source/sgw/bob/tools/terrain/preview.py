#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
import build_raster as br
import fields, gamemap
from classify import SOURCES, tile_path

REGIONS = {
    'wissant': (50.875, 1.68, 8.0),
    'dover': (51.105, 1.25, 8.0),
    'tangmere': (50.846, -0.706, 8.0),
    'bigginhill': (51.331, 0.032, 8.0),
    'thames': (51.495, 0.15, 10.0),
    'london': (51.507, -0.10, 6.0),
}
TITLES = {'wissant': 'Wissant and Cap Gris-Nez', 'dover': 'Dover and Folkestone', 'tangmere': 'Tangmere',
          'bigginhill': 'Biggin Hill', 'thames': 'Thames estuary and docks', 'london': 'Central London bridges'}

AT2CLS = np.full(256, NONE, np.uint8)
for a in (0, 1, 2, 4, 19): AT2CLS[a] = PASTURE
AT2CLS[3] = ORCHARD
for a in range(5, 15): AT2CLS[a] = ARABLE
AT2CLS[15] = WOODS; AT2CLS[16] = MARSH; AT2CLS[17] = HEATH; AT2CLS[18] = HEATH
AT2CLS[20] = SEA; AT2CLS[21] = WATER; AT2CLS[22] = VILLAGE; AT2CLS[23] = TOWN; AT2CLS[24] = TOWN
for a in (25, 26, 27): AT2CLS[a] = CITY
AT2CLS[28] = SAND; AT2CLS[29] = CHALK; AT2CLS[30] = KEEP; AT2CLS[31] = TOWN


class MapRGB:
    def __init__(self, src):
        self.src = src; self.S = SOURCES[src]; self.cache = {}

    def tile(self, tx, ty):
        k = (tx, ty)
        if k not in self.cache:
            p = tile_path(self.src, tx, ty)
            try:
                self.cache[k] = np.asarray(Image.open(p).convert('RGB'))
            except (OSError, FileNotFoundError):
                self.cache[k] = None
        return self.cache[k]

    def sample(self, lat, lon):
        x, y = ll2px(lat, lon, self.S['z'])
        xi = np.floor(x).astype(np.int64); yi = np.floor(y).astype(np.int64)
        out = np.zeros(lat.shape + (3,), np.uint8); got = np.zeros(lat.shape, bool)
        tx, ty = xi // 256, yi // 256
        for k in set(zip(tx.ravel().tolist(), ty.ravel().tolist())):
            t = self.tile(*k)
            if t is None:
                continue
            m = (tx == k[0]) & (ty == k[1])
            out[m] = t[yi[m] % 256, xi[m] % 256]; got[m] = True
        return out, got


def render(name, outdir, ctx):
    lat, lon, km = REGIONS[name]
    cal, gm, srcs, coastal, detailed = ctx
    u0, v0 = cal.ll2uv(np.array([lat]), np.array([lon])); u0, v0 = float(u0[0]), float(v0[0])
    half = km * 500.0
    res = 128; step = BLOCK_M / res
    xb0 = int(math.floor((u0 - half) / BLOCK_M)); xb1 = int(math.floor((u0 + half) / BLOCK_M))
    zb0 = int(math.floor((v0 - half) / BLOCK_M)); zb1 = int(math.floor((v0 + half) / BLOCK_M))
    nx, nz = xb1 - xb0 + 1, zb1 - zb0 + 1
    new = np.zeros((nz * res, nx * res), np.uint8); game = np.zeros_like(new); covered = np.zeros_like(new, dtype=bool)
    for zb in range(zb0, zb1 + 1):
        for xb in range(xb0, xb1 + 1):
            r0 = (zb1 - zb) * res; c0 = (xb - xb0) * res
            polys = gm.block(xb, zb) or []
            game[r0:r0 + res, c0:c0 + res] = AT2CLS[gamemap.raster_block(polys, res)]
            lab, _ = br.build_block(xb, zb, res, srcs, gm, cal, bool(coastal[zb, xb]), bool(detailed[zb, xb]))
            if lab is not None:
                new[r0:r0 + res, c0:c0 + res] = lab; covered[r0:r0 + res, c0:c0 + res] = lab != NONE
    ci = int(round((u0 - half - xb0 * BLOCK_M) / step)); n = int(round(km * 1000 / step))
    ri = int(round(((zb1 + 1) * BLOCK_M - (v0 + half)) / step))
    sl = (slice(ri, ri + n), slice(ci, ci + n))
    new, game, covered = new[sl], game[sl], covered[sl]
    cols = (np.arange(n) + ci + 0.5) * step + xb0 * BLOCK_M
    rows = (zb1 + 1) * BLOCK_M - (np.arange(n) + ri + 0.5) * step
    uu, vv = np.meshgrid(cols, rows)
    la, lo = cal.uv2ll(uu, vv)
    mp = np.full((n, n, 3), 255, np.uint8)
    for s in ctx_maps:
        rgb, got = s.sample(la, lo)
        fill = got & (mp == 255).all(axis=2)
        mp[fill] = rgb[fill]
    p2 = PALETTE[game]
    p3 = PALETTE[new].copy()
    p3[~covered] = (PALETTE[game][~covered] * 0.55).astype(np.uint8)
    keep = new == KEEP
    edge = keep & ~erode(keep, 1)
    p3[edge] = (255, 0, 255)
    W = n; gap = 10; head = 26
    im = Image.new('RGB', (3 * W + 2 * gap, W + head + 40), (255, 255, 255))
    d = ImageDraw.Draw(im)
    for k, (pic, cap) in enumerate([(mp, 'period map'), (p2, "the game's own ground"), (p3, 'new period ground (keep zones magenta)')]):
        im.paste(Image.fromarray(pic), (k * (W + gap), head))
        d.text((k * (W + gap) + 4, 6), cap, fill=(0, 0, 0))
    if ctx_roads:
        x0p = 2 * (W + gap); u_lo, u_hi = cols[0], cols[-1]; v_lo, v_hi = rows[-1], rows[0]
        for l in ctx_roads:
            q = np.asarray(l['pts'])
            if q[:, 0].max() < u_lo or q[:, 0].min() > u_hi or q[:, 1].max() < v_lo or q[:, 1].min() > v_hi:
                continue
            xy = [(x0p + (uu - cols[0]) / step, head + (rows[0] - vv) / step) for uu, vv in q]
            col = (220, 0, 0) if l['bridge'] else ((0, 0, 0) if l['class'] == 'main' else (70, 70, 70))
            d.line(xy, fill=col, width=2 if l['class'] == 'main' else 1)
    used = [c for c in CLASSES if (new == c[0]).any() or (game == c[0]).any()]
    for k, (i, nm, c, _) in enumerate(used):
        x = 4 + k * 110; y = head + W + 8
        d.rectangle([x, y, x + 12, y + 12], fill=c, outline=(0, 0, 0)); d.text((x + 16, y), nm, fill=(0, 0, 0))
    d.text((3 * W + 2 * gap - 330, head + W + 26), f'{TITLES[name]}: {km:g} km square, north up, {step:.1f} m/px', fill=(0, 0, 0))
    out = os.path.join(outdir, f'preview_{name}.png')
    im.save(out)
    shares = {CLASSES[i][1]: round(float((new[covered] == i).mean() * 100), 1) for i in range(16) if (new[covered] == i).any()}
    print(f'wrote {out}: map cover {covered.mean() * 100:.0f} %, new classes {shares}')


ctx_maps = []
ctx_roads = []


def main():
    args = sys.argv[1:]
    outdir = os.path.join(br.PIPE, 'previews')
    if '--out' in args:
        outdir = args[args.index('--out') + 1]
    os.makedirs(outdir, exist_ok=True)
    br.FIELDS = None if ('--fields' in args and args[args.index('--fields') + 1] == 'game') else fields.load_params()
    names = [a for a in args if a in REGIONS] or list(REGIONS)
    gd = find_gamedir(); gm = gamemap.GameMap(gd)
    cal = load_calib(args[args.index('--calib') + 1] if '--calib' in args else os.path.join(br.PIPE, 'calib_all.txt'))
    at, px = load_atmap(os.path.join(br.PIPE, 'game_atmap32.npz'))
    band, coast, af = br.block_bands(at, px)
    coastal = dilate(coast, 4)
    nb = at.shape[0] // px
    fieldblk = ((at >= 5) & (at <= 14)).reshape(nb, px, nb, px).any(axis=(1, 3))[::-1]
    detailed = dilate(fieldblk, 3)
    if '--roads' in args:
        import json
        ctx_roads.extend(json.load(open(os.path.join(br.PIPE, 'roads.json')))['lines'])
    srcs = [br.SourceLabels(s) for s in SOURCES if os.path.exists(os.path.join(br.outdir(s), 'coarse.npz'))]
    ctx_maps.extend(MapRGB(s) for s in SOURCES)
    for nm in names:
        render(nm, outdir, (cal, gm, srcs, coastal, detailed))


if __name__ == '__main__':
    main()
