#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, time, math, glob
import numpy as np
from PIL import Image
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *

SCRATCH = os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch')
CH = 16
MG = 1

PAPER, BLUE, GREEN, DARK, BROWN, GRID, ROADF, TINT, NODATA, GREYT = range(10)
INK_NAMES = ['paper', 'water blue', 'wood green', 'black', 'brown', 'grid magenta', 'road fill', 'sea tint', 'no data', 'grey tint']


def ink_ign50(a):
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    lum = (r + g + b) / 3; mx = np.maximum(np.maximum(r, g), b); mn = np.minimum(np.minimum(r, g), b)
    ink = np.zeros(r.shape, np.uint8)
    ink[(b > r + 32) & (b >= g)] = BLUE
    ink[(g > r + 15) & (g > b + 12)] = GREEN
    ink[(r > g + 45) & (b > g + 35)] = GRID
    ink[(r > b + 35) & (r > g + 15) & (ink == 0)] = BROWN
    ink[(lum < 105) & (mx - mn < 60)] = DARK
    return ink


def ink_npe(a):
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    lum = (r + g + b) / 3; mx = np.maximum(np.maximum(r, g), b); mn = np.minimum(np.minimum(r, g), b)
    ink = np.zeros(r.shape, np.uint8)
    gr = box(g - r, 2); br = box(b - r, 2); lm = box(lum, 2)
    cool = (gr > -2.5) & (lm > 150) & (lm < 235)
    ink[cool & (br > -20) & (br < -6)] = TINT
    ink[cool & (br >= -6)] = GREYT
    ink[(b > r + 15) & (b > g)] = BLUE
    ink[(g > r - 8) & (g > b + 45) & (lum > 120)] = GREEN
    warm = (r > b + 35) & (r > g + 20) & (ink != BLUE) & (lum >= 100)
    blackish = (lum < 100) & ~warm
    road = warm & (dilate(erode(warm, 1), 1) | dilate(blackish, 2))
    ink[road] = ROADF
    ink[warm & ~road & (ink != GREEN)] = BROWN
    ink[(lum < 100) & ~((r > b + 90) & (r > 120))] = DARK
    return ink


SOURCES = {
    'ign50': dict(z=15, dir='dl/ign/scan50_z15', ext='.jpg', ink=ink_ign50, mpp=3.0, solid_r=2,
                  title='IGN SCAN 50 "Carte 1950" (zoom 15, ~3 m/px)', region='France',
                  bbox=(49.25, 51.10, 0.05, 3.00)),
    'npe': dict(z=14, dir='dl/npe_z14', ext='.png', ink=ink_npe, mpp=5.9, solid_r=1, bld_warm=33, paper_sea=True,
                title='OS One-inch New Popular Edition (zoom 14, ~6 m/px)', region='England',
                bbox=(50.55, 52.35, -2.00, 1.80)),
}
LEGEND_TEXT = {
    'ign50': [
        ('water blue', 'b > r+32 and b >= g', 'lakes, rivers, canals, sea; fill (185,209,228), lines (84,154,203)'),
        ('wood green', 'g > r+15 and g > b+12', 'woods (156,183,149); orchards are sparse green dots'),
        ('grid magenta', 'r > g+45 and b > g+35', 'kilometric grid and grid numbers: ignored'),
        ('brown', 'r > b+35 and r > g+15', 'contours (ignored) and dune stipple (sand near the coast)'),
        ('black', 'mean < 105 and chroma < 60', 'buildings, hatched built-up blocks; also lettering, road casings, rail'),
        ('paper', 'anything else', 'open land; the grey hill shading is paper'),
    ],
    'npe': [
        ('sea tint', '5x5 mean: g-r > -2.5, -20 < b-r < -6, 150 < mean < 235', 'sea and estuary tint (207,208,194) vs paper (212,204,187)'),
        ('grey tint', '5x5 mean: g-r > -2.5, b-r >= -6, 150 < mean < 235', 'grey stipple of heaths, commons and parks (188,193,186): heath / rough'),
        ('water blue', 'b > r+15 and b > g', 'rivers, lakes, marsh drains'),
        ('wood green', 'g > r-8 and g > b+45 and mean > 120', 'woods (211,214,141)'),
        ('road fill', 'r > b+90 and r > 150', 'A/B road fill, red and orange: ignored'),
        ('brown', 'r > b+35 and r > g+20 and mean >= 100', 'contours: ignored'),
        ('black', 'mean < 100 (not road fill)', 'buildings (109,78,59), lettering, casings, rail, National Grid lines'),
        ('paper', 'anything else', 'open land; fold shading is paper'),
    ]}


def rad(m, mpp):
    return max(1, int(round((m / mpp - 1) / 2)))


def settlements(built, dark, mpp, stats=None, warmth=None, warm_min=None, road=None):
    st = np.ones((3, 3), bool)
    bl, nb = ndi.label(built, st)
    if nb == 0:
        return built
    nbld = np.zeros(nb + 1, np.int64)
    cl, n = ndi.label(dark, st)
    if n:
        sl = ndi.find_objects(cl)
        y0 = np.array([q[0].start for q in sl]); y1 = np.array([q[0].stop for q in sl])
        x0 = np.array([q[1].start for q in sl]); x1 = np.array([q[1].stop for q in sl])
        hh = y1 - y0; ww = x1 - x0
        idx = np.arange(1, n + 1)
        cnt = np.bincount(cl.ravel(), minlength=n + 1)[1:]
        fill = cnt / (hh * ww); mx = np.maximum(hh, ww); mn = np.minimum(hh, ww)
        minpx = max(2, int(round(6 / mpp)))
        isb = (fill >= 0.55) & (mn >= minpx) & (mx <= 3 * mn) & ((mx * mpp <= 50) | (fill >= 0.8))
        if warm_min is not None:
            isb &= ndi.mean(warmth, cl, idx) >= warm_min
        if road is not None:
            isb &= ndi.sum(dilate(road, 1), cl, idx) < 0.5 * cnt
        cy = (y0 + y1) // 2; cx = (x0 + x1) // 2
        nbld = np.bincount(bl[cy[isb], cx[isb]], minlength=nb + 1)
    keep = nbld >= 3
    gl, ng = ndi.label(dilate(built, rad(60, mpp)), st)
    garea = np.bincount(gl[built], minlength=ng + 1) * mpp * mpp
    bg = np.zeros(nb + 1, np.int64)
    ys, xs = np.nonzero(built)
    bg[bl[ys, xs]] = gl[ys, xs]
    gb = np.bincount(bg[1:], weights=nbld[1:], minlength=ng + 1)
    town = (garea >= 1e5) & (gb >= 8)
    town[0] = False
    keep[np.unique(bl[built & town[gl]])] = True
    keep[0] = False
    if stats is not None:
        stats.update(blobs=int(nb), kept=int(keep[1:].sum()), buildings=int(nbld[1:].sum()), town_groups=int(town.sum()))
    return keep[bl]


def label_chunk(rgb, valid, src):
    S = SOURCES[src]; mpp = S['mpp']
    ink = S['ink'](rgb)
    ink[~valid] = NODATA
    blue = (ink == BLUE) if S.get('paper_sea') else ((ink == BLUE) | (ink == TINT))
    water = box(blue, rad(40, mpp)) >= 0.6
    water = dilate(erode(water, 1), 1)
    if S.get('paper_sea'):
        t = ndi.binary_opening(ink == TINT, np.ones((5, 5), bool))
        tl, tn = ndi.label(t)
        if tn:
            tsz = ndi.sum(t, tl, range(1, tn + 1))
            bigt = np.isin(tl, 1 + np.nonzero(tsz * mpp * mpp >= 3e4)[0])
            water |= erode(dilate(bigt, rad(60, mpp)), rad(60, mpp)) & valid & (ink != GREEN)
    green = ink == GREEN
    gd = box(green, rad(21, mpp))
    woods = gd >= 0.35
    woods = erode(dilate(woods, rad(30, mpp)), rad(30, mpp))
    woods = dilate(erode(woods, 1), 1) & ~water
    orch = (box(green, rad(45, mpp)) >= 0.06) & ~woods & ~water
    dark = ink == DARK
    solid = dilate(erode(dark, S['solid_r']), S['solid_r'])
    hatch = box(dark, rad(39, mpp)) >= 0.42
    built = ((box(solid, rad(45, mpp)) >= 0.25) | hatch) & ~water
    built = erode(dilate(built, rad(24, mpp)), rad(24, mpp))
    built = dilate(erode(built, rad(24, mpp)), rad(24, mpp))
    if not os.environ.get('TERR_NO_PASS2'):
        built = settlements(built, solid, mpp, warmth=rgb[..., 0] - rgb[..., 2], warm_min=S.get('bld_warm'), road=ink == ROADF, stats=P2STATS)
    bl = (ink == BLUE) & ~water
    bld = box(bl, rad(150, mpp))
    marsh = (bld >= 0.12) & ~water & ~built
    wet = ((bld >= 0.04) | dilate(bl | water, rad(60, mpp))) & ~water & ~built & ~marsh
    heath = (box(ink == GREYT, rad(45, mpp)) >= 0.5) & ~water & ~woods & ~built
    heath = dilate(erode(heath, 1), 1)
    sandc = (box((ink == BROWN) & ~dilate(ink == ROADF, 2), rad(45, mpp)) >= 0.22) & ~water & ~woods & ~built
    lab = np.full(ink.shape, OPEN, np.uint8)
    lab[wet] = PASTURE
    lab[orch] = ORCHARD
    lab[heath] = HEATH
    lab[sandc] = SANDCAND
    lab[marsh] = MARSH
    lab[woods] = WOODS
    lab[built] = VILLAGE
    lab[water] = WATER
    lab = mode_filter(lab, 5)
    lab = mode_filter(lab, 3)
    inked = (ink != PAPER) & (ink != NODATA)
    blank = box(inked, rad(900, mpp)) < 0.002
    lab[blank & (lab == OPEN)] = NONE
    if S.get('paper_sea'):
        dk = ink == DARK
        lines = ndi.binary_opening(dk, np.ones((1, 25), bool)) | ndi.binary_opening(dk, np.ones((25, 1), bool))
        land = np.isin(ink, [DARK, BROWN, ROADF, GREEN]) & ~(dilate(lines, 1) & dk)
        sea0 = box(land, rad(900, mpp)) < 0.06
        sl_, ns_ = ndi.label(sea0)
        if ns_:
            big = np.bincount(sl_.ravel(), minlength=ns_ + 1) * mpp * mpp >= 3e6; big[0] = False
            sea0 = big[sl_]
        sea = dilate(sea0, rad(900, mpp)) & (box(land, rad(80, mpp)) < 0.03) & valid
        sea = erode(dilate(sea, rad(100, mpp)), rad(100, mpp)) & dilate(sea0, rad(900, mpp)) & valid
        lab[sea & np.isin(lab, [NONE, OPEN, PASTURE, HEATH, MARSH, ORCHARD, SANDCAND])] = WATER
        isl, ni = ndi.label(~sea)
        if ni:
            size = np.bincount(isl.ravel(), minlength=ni + 1)
            edge = np.unique(np.concatenate([isl[0], isl[-1], isl[:, 0], isl[:, -1]]))
            small = size * mpp * mpp < 5e4; small[edge] = False; small[0] = False
            lab[small[isl] & valid] = WATER
    lab[~valid] = NONE
    return lab, ink


def tile_path(src, x, y):
    S = SOURCES[src]
    return os.path.join(SCRATCH, S['dir'], f"{S['z']}_{x}_{y}{S['ext']}")


def list_tiles(src):
    S = SOURCES[src]; d = os.path.join(SCRATCH, S['dir']); pre = f"{S['z']}_"
    have = set(); miss = set()
    for f in os.listdir(d):
        if not f.startswith(pre):
            continue
        if f.endswith(S['ext']):
            _, x, y = f[:-len(S['ext'])].split('_'); have.add((int(x), int(y)))
        elif f.endswith('.404'):
            _, x, y = f[:-len(S['ext']) - 4].split('_'); miss.add((int(x), int(y)))
    return have, miss


def outdir(src):
    d = os.path.join(SCRATCH, 'pipeline', src); os.makedirs(d, exist_ok=True); return d


def load_region(src, tx0, ty0, nx, ny, have):
    rgb = np.full((ny * 256, nx * 256, 3), 255, np.int16); valid = np.zeros((ny * 256, nx * 256), bool)
    for j in range(ny):
        for i in range(nx):
            if (tx0 + i, ty0 + j) in have:
                try:
                    a = np.asarray(Image.open(tile_path(src, tx0 + i, ty0 + j)).convert('RGB'), np.int16)
                except OSError:
                    continue
                rgb[j * 256:(j + 1) * 256, i * 256:(i + 1) * 256] = a; valid[j * 256:(j + 1) * 256, i * 256:(i + 1) * 256] = True
    return rgb, valid


def pass1(src, only=None, force=False):
    have, miss = list_tiles(src)
    chunks = sorted({(x // CH, y // CH) for x, y in have})
    if only:
        chunks = [c for c in chunks if c in only]
    od = outdir(src); t = time.time(); done = 0
    for cx, cy in chunks:
        tx0, ty0 = cx * CH - MG, cy * CH - MG; n = CH + 2 * MG
        cnt = sum((tx0 + i, ty0 + j) in have for j in range(n) for i in range(n))
        meta = os.path.join(od, f'c_{cx}_{cy}.json')
        if not force and os.path.exists(meta) and json.load(open(meta)).get('tiles') == cnt:
            continue
        rgb, valid = load_region(src, tx0, ty0, n, n, have)
        lab, ink = label_chunk(rgb, valid, src)
        m = MG * 256; core = lab[m:-m, m:-m]
        Image.fromarray(core, 'L').save(os.path.join(od, f'c_{cx}_{cy}_raw.png'), optimize=False, compress_level=6)
        json.dump({'tiles': cnt, 'core_tiles': sum((cx * CH + i, cy * CH + j) in have for j in range(CH) for i in range(CH))}, open(meta, 'w'))
        done += 1
        print(f'{src} chunk {cx},{cy}: {cnt} tiles, {time.time()-t:.0f}s', flush=True)
    print(f'{src} pass 1: {done} chunks redone of {len(chunks)}')

P2STATS = {}

CO = 16

def resolve(src):
    S = SOURCES[src]; mpp = S['mpp']; od = outdir(src)
    raws = sorted(glob.glob(os.path.join(od, 'c_*_raw.png')))
    keys = [tuple(int(v) for v in os.path.basename(p)[2:-8].split('_')) for p in raws]
    if not keys:
        print('no chunks'); return
    cx0 = min(k[0] for k in keys); cy0 = min(k[1] for k in keys)
    ncx = max(k[0] for k in keys) - cx0 + 1; ncy = max(k[1] for k in keys) - cy0 + 1
    cs = CH * 256 // CO
    fb = np.zeros((ncy * cs, ncx * cs), np.float32); fw = np.zeros_like(fb); fv = np.zeros_like(fb)
    for (cx, cy), p in zip(keys, raws):
        lab = np.asarray(Image.open(p))
        def cm(m):
            return m.reshape(cs, CO, cs, CO).mean(axis=(1, 3))
        sl = (slice((cy - cy0) * cs, (cy - cy0 + 1) * cs), slice((cx - cx0) * cs, (cx - cx0 + 1) * cs))
        fb[sl] = cm(lab == VILLAGE); fw[sl] = cm(lab == WATER); fv[sl] = cm(lab != NONE)
    cmpp = mpp * CO
    fl = np.maximum(fv - fw, 1e-3)
    town = box(fb, rad(1000, cmpp)) / np.maximum(box(fl, rad(1000, cmpp)), 1e-3) >= 0.35
    city = box(fb, rad(3000, cmpp)) / np.maximum(box(fl, rad(3000, cmpp)), 1e-3) >= 0.55
    seaish = (box(fw, rad(3000, cmpp)) >= 0.25) & (fw > 0.5)
    coast = dilate(seaish, rad(1500, cmpp))
    for (cx, cy), p in zip(keys, raws):
        lab = np.array(Image.open(p))
        sl = (slice((cy - cy0) * cs, (cy - cy0 + 1) * cs), slice((cx - cx0) * cs, (cx - cx0 + 1) * cs))
        up = lambda m: np.repeat(np.repeat(m[sl], CO, 0), CO, 1)
        v = lab == VILLAGE
        lab[v & up(town)] = TOWN
        lab[v & up(city)] = CITY
        op = lab == OPEN
        lab[op & up(town) & dilate(v, rad(40, mpp))] = TOWN
        lab[op & up(city)] = CITY
        sea_fine = (lab == WATER) & up(dilate(seaish, 1))
        lab[(lab == MARSH) & dilate(sea_fine, rad(400, mpp))] = SAND
        sc = lab == SANDCAND
        lab[sc & up(coast)] = SAND
        lab[sc & ~up(coast)] = OPEN
        op = lab == OPEN
        lab[op & dilate(v, rad(25, mpp))] = ORCHARD
        Image.fromarray(lab, 'L').save(p.replace('_raw.png', '.png'), compress_level=6)
    np.savez_compressed(os.path.join(od, 'coarse.npz'), built=fb, water=fw, valid=fv, cx0=cx0, cy0=cy0, co=CO, ch=CH)
    print(f'{src} resolve: {len(keys)} chunks, coarse grid {fb.shape}, town cells {town.sum()}, city cells {city.sum()}')


def read_labels(src, x0, y0, w, h, final=True):
    od = outdir(src); out = np.zeros((h, w), np.uint8); cp = CH * 256
    for cy in range(y0 // cp, (y0 + h - 1) // cp + 1):
        for cx in range(x0 // cp, (x0 + w - 1) // cp + 1):
            p = os.path.join(od, f'c_{cx}_{cy}.png' if final else f'c_{cx}_{cy}_raw.png')
            if not os.path.exists(p):
                continue
            lab = np.asarray(Image.open(p))
            ax0, ay0 = max(x0, cx * cp), max(y0, cy * cp); ax1, ay1 = min(x0 + w, (cx + 1) * cp), min(y0 + h, (cy + 1) * cp)
            out[ay0 - y0:ay1 - y0, ax0 - x0:ax1 - x0] = lab[ay0 - cy * cp:ay1 - cy * cp, ax0 - cx * cp:ax1 - cx * cp]
    return out


def check(src, lat, lon, km, out):
    S = SOURCES[src]; z = S['z']
    x, y = ll2px(lat, lon, z)
    half = int(km * 1000 / S['mpp'] / 2)
    x0, y0 = int(x) - half, int(y) - half; w = h = 2 * half
    have, _ = list_tiles(src)
    tx0, ty0 = x0 // 256, y0 // 256; nx = (x0 + w) // 256 - tx0 + 1; ny = (y0 + h) // 256 - ty0 + 1
    rgb, valid = load_region(src, tx0, ty0, nx, ny, have)
    rgb = rgb[y0 - ty0 * 256:y0 - ty0 * 256 + h, x0 - tx0 * 256:x0 - tx0 * 256 + w].astype(np.uint8)
    lab = read_labels(src, x0, y0, w, h)
    col = PALETTE[lab]
    im = Image.new('RGB', (2 * w + 8, h), (255, 255, 255))
    im.paste(Image.fromarray(rgb), (0, 0)); im.paste(Image.fromarray(col), (w + 8, 0))
    used = [c for c in CLASSES if (lab == c[0]).any()]
    lg = Image.new('RGB', (2 * w + 8, 18 * ((len(used) + 3) // 4) + 4), (255, 255, 255))
    from PIL import ImageDraw
    d = ImageDraw.Draw(lg)
    for k, (i, n, c, _) in enumerate(used):
        xx = (k % 4) * ((2 * w + 8) // 4) + 4; yy = (k // 4) * 18 + 2
        d.rectangle([xx, yy, xx + 14, yy + 14], fill=c, outline=(0, 0, 0)); d.text((xx + 20, yy + 2), f'{i} {n} {100*(lab==i).mean():.1f}%', fill=(0, 0, 0))
    full = Image.new('RGB', (im.width, im.height + lg.height), (255, 255, 255)); full.paste(im, (0, 0)); full.paste(lg, (0, im.height))
    full.save(out)
    print('wrote', out, {CLASSES[i][1]: round(float((lab == i).mean() * 100), 1) for i in range(16) if (lab == i).any()})


def legend(src):
    S = SOURCES[src]
    p = os.path.join(os.path.dirname(os.path.abspath(__file__)), f'legend_{src}.txt')
    with open(p, 'w') as f:
        f.write(f'# Ink legend of {S["title"]} ({S["region"]}), used by classify.py ink_{src}().\n')
        f.write('# Colours are 8-bit RGB as delivered by the tile server; "mean" = (r+g+b)/3, "chroma" = max-min.\n')
        f.write('# ink | rule | what it is on the map\n')
        for n, rule, what in LEGEND_TEXT[src]:
            f.write(f'{n} | {rule} | {what}\n')
        f.write('# Area classes written (terrlib.CLASSES): id name check-colour meaning\n')
        for i, n, c, d in CLASSES:
            f.write(f'# {i:2d} {n:8s} {c} {d}\n')
    print('wrote', p)

FH_DEN, FH_MIN_HA = 8.0, 10.0
FH_BUILT_M = float(os.environ.get('FH_BUILT_M', 150)); FH_MIN_HA2 = float(os.environ.get('FH_MIN_HA2', 25))
FH_PATCH_DEN = float(os.environ.get('FH_PATCH_DEN', 9)); FH_OPEN_M = float(os.environ.get('FH_OPEN_M', 60))


def heath_symbols(rgb, valid, src, lab):
    S = SOURCES[src]; mpp = S['mpp']
    if src != 'npe':
        return np.zeros(lab.shape, bool)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    lum = (r + g + b) / 3
    chroma = np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b)
    cl, n = ndi.label((lum < 170) & (chroma < 45) & valid)
    if not n:
        return np.zeros(lab.shape, bool)
    sl = ndi.find_objects(cl)
    hh = np.array([q[0].stop - q[0].start for q in sl]); ww = np.array([q[1].stop - q[1].start for q in sl])
    cnt = np.bincount(cl.ravel(), minlength=n + 1)[1:]
    small = (hh <= 3) & (ww <= 8) & (cnt >= 2) & (cnt <= 14)
    cy = np.array([(q[0].start + q[0].stop) // 2 for q in sl]); cx = np.array([(q[1].start + q[1].stop) // 2 for q in sl])
    pts = np.zeros(lab.shape, np.float32); np.add.at(pts, (cy[small], cx[small]), 1)
    den = box(pts, rad(250, mpp)) * 1000
    ok = np.isin(lab, [OPEN, PASTURE, HEATH, ORCHARD, ARABLE]) & valid
    h = (den >= FH_DEN) & ok
    h = dilate(erode(h, rad(60, mpp)), rad(60, mpp)) & ok
    hl, hn = ndi.label(h)
    if hn:
        big = np.bincount(hl.ravel(), minlength=hn + 1) * mpp * mpp >= FH_MIN_HA * 1e4; big[0] = False
        h = big[hl]
    if FH_BUILT_M > 0:
        h &= ~dilate(np.isin(lab, [VILLAGE, TOWN, CITY]), rad(FH_BUILT_M, mpp))
    if FH_OPEN_M > 0:
        h = dilate(erode(h, rad(FH_OPEN_M, mpp)), rad(FH_OPEN_M, mpp)) & h
    hl, hn = ndi.label(h)
    if hn:
        idx = np.arange(1, hn + 1)
        area = np.bincount(hl.ravel(), minlength=hn + 1)[1:] * mpp * mpp
        mden = ndi.mean(den, hl, idx)
        keep = np.zeros(hn + 1, bool); keep[1:] = (area >= FH_MIN_HA2 * 1e4) & (mden >= FH_PATCH_DEN)
        h = keep[hl]
    return h


def farmsteads(rgb, valid, src, lab):
    S = SOURCES[src]; mpp = S['mpp']
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    lum = (r + g + b) / 3
    chroma = np.maximum(np.maximum(r, g), b) - np.minimum(np.minimum(r, g), b)
    k = 2 if src == 'npe' else 3
    dark = (lum < 110) & (chroma < 70) & valid
    solid = ndi.binary_opening(dark, np.ones((k, k), bool))
    cl, n = ndi.label(solid, np.ones((3, 3), bool))
    if not n:
        return [], []
    sl = ndi.find_objects(cl)
    y0 = np.array([q[0].start for q in sl]); y1 = np.array([q[0].stop for q in sl])
    x0 = np.array([q[1].start for q in sl]); x1 = np.array([q[1].stop for q in sl])
    hh = y1 - y0; ww = x1 - x0; idx = np.arange(1, n + 1)
    cnt = np.bincount(cl.ravel(), minlength=n + 1)[1:]
    fill = cnt / (hh * ww); mx = np.maximum(hh, ww); mn = np.minimum(hh, ww)
    if src == 'npe':
        isb = (fill >= 0.7) & (mn >= k) & (2 * mx <= 3 * mn) & (mx <= 3 * k)
    else:
        isb = (fill >= 0.6) & (mn >= k + 1) & (2 * mx <= 5 * mn) & (mx * mpp <= 60)
    near = ndi.label(dilate(solid, 2), np.ones((3, 3), bool))[0]
    per = np.bincount(near[(y0 + y1 - 1) // 2, (x0 + x1 - 1) // 2], minlength=near.max() + 1)
    isb &= per[near[(y0 + y1 - 1) // 2, (x0 + x1 - 1) // 2]] <= 3
    land = np.isin(lab, [OPEN, PASTURE, HEATH, ARABLE])
    isb &= ndi.mean(land, cl, idx) >= 0.5
    ring_dk = box(dark, 4).astype(np.float32) * 81 - box(dark, 1).astype(np.float32) * 9
    if src != 'npe':
        isb &= ring_dk[(y0 + y1 - 1) // 2, (x0 + x1 - 1) // 2] < 0.12 * (81 - 9)
    dl_, dn_ = ndi.label(dark, np.ones((3, 3), bool))
    if dn_ and isb.any():
        from scipy.spatial import cKDTree
        dsl = ndi.find_objects(dl_)
        dyx = np.array([[(q[0].start + q[0].stop - 1) / 2.0, (q[1].start + q[1].stop - 1) / 2.0] for q in dsl])
        dsz = np.array([max(q[0].stop - q[0].start, q[1].stop - q[1].start) for q in dsl])
        tr = cKDTree(dyx[dsz <= 4 * k])
        cyx = np.stack([(y0 + y1 - 1) / 2.0, (x0 + x1 - 1) / 2.0], 1)
        for i_ in np.nonzero(isb)[0]:
            ns = tr.query_ball_point(cyx[i_], 10.0)
            vs = [tr.data[j] - cyx[i_] for j in ns]
            vs = [v for v in vs if np.hypot(*v) > 1.5]
            hit = False
            for a_ in range(len(vs)):
                for b_ in range(a_ + 1, len(vs)):
                    da, db = np.hypot(*vs[a_]), np.hypot(*vs[b_])
                    if np.dot(vs[a_], vs[b_]) / (da * db) < -0.866 and max(da, db) < 1.6 * min(da, db):
                        hit = True; break
                if hit:
                    break
            if hit:
                isb[i_] = False
    if not isb.any():
        return [], []
    keepb = np.zeros(n + 1, bool); keepb[1:] = isb
    bm = keepb[cl]
    by = (y0 + y1 - 1) / 2.0; bx = (x0 + x1 - 1) / 2.0
    blds = [(float(by[k_]), float(bx[k_]), float(mx[k_] * mpp)) for k_ in np.nonzero(isb)[0]]
    gl, gn = ndi.label(dilate(bm, rad(35, mpp)), np.ones((3, 3), bool))
    nearbuilt = dilate(np.isin(lab, [VILLAGE, TOWN, CITY]), rad(120, mpp))
    bad = np.zeros(gn + 1, bool)
    bad[np.unique(gl[nearbuilt & bm])] = True
    farms = []
    members = {}
    for k_ in np.nonzero(isb)[0]:
        members.setdefault(int(gl[int(by[k_]), int(bx[k_])]), []).append(k_)
    for g_, ks in members.items():
        if g_ == 0 or bad[g_] or len(ks) > 10:
            continue
        ys = np.concatenate([np.nonzero(cl[y0[q]:y1[q], x0[q]:x1[q]] == q + 1)[0] + y0[q] for q in ks]).astype(float)
        xs = np.concatenate([np.nonzero(cl[y0[q]:y1[q], x0[q]:x1[q]] == q + 1)[1] + x0[q] for q in ks]).astype(float)
        ext = max(ys.max() - ys.min() + 1, xs.max() - xs.min() + 1) * mpp
        if ext > 220:
            continue
        cyy, cxx = ys.mean(), xs.mean()
        ax = 0.0
        if len(ys) > 2:
            w_, v_ = np.linalg.eigh(np.cov(np.vstack([xs - cxx, ys - cyy])))
            ax = math.degrees(math.atan2(v_[1, 1], v_[0, 1]))
        farms.append((float(cyy), float(cxx), len(ks), float(ext), float(ax)))
    return blds, farms


def _fh_chunk(job):
    src, cx, cy = job
    have = _FH_HAVE
    od = outdir(src)
    tx0, ty0 = cx * CH - MG, cy * CH - MG; n = CH + 2 * MG
    rgb, valid = load_region(src, tx0, ty0, n, n, have)
    lab = read_labels(src, tx0 * 256, ty0 * 256, n * 256, n * 256)
    valid &= lab != NONE
    m = MG * 256
    h = heath_symbols(rgb, valid, src, lab)
    Image.fromarray((h[m:-m, m:-m]).astype(np.uint8), 'L').save(os.path.join(od, f'fh_{cx}_{cy}.png'), optimize=False, compress_level=6)
    blds, farms = farmsteads(rgb, valid, src, lab)
    lo, hi = m, m + CH * 256
    gx, gy = tx0 * 256, ty0 * 256
    inside = lambda y, x: lo <= y < hi and lo <= x < hi
    out = {'buildings': [[round(gx + x, 1), round(gy + y, 1), round(s, 1)] for y, x, s in blds if inside(y, x)],
           'farms': [dict(x=round(gx + x, 1), y=round(gy + y, 1), n=k, extent_m=round(e, 1), axis_deg=round(a, 1))
                     for y, x, k, e, a in farms if inside(y, x)]}
    json.dump(out, open(os.path.join(od, f'fh_{cx}_{cy}.json'), 'w'))
    return cx, cy, int(h[m:-m, m:-m].sum()), len(out['buildings']), len(out['farms'])


_FH_HAVE = None

def farmheath(src, jobs=8, only=None):
    global _FH_HAVE
    _FH_HAVE, _ = list_tiles(src)
    od = outdir(src)
    keys = sorted(tuple(int(v) for v in os.path.basename(p)[2:-4].split('_'))
                  for p in glob.glob(os.path.join(od, 'c_*.png')) if not p.endswith('_raw.png'))
    if only:
        keys = [k for k in keys if k in only]
    t = time.time(); tot = [0, 0, 0]
    import multiprocessing as mp
    with mp.get_context('fork').Pool(jobs) as pool:
        for cx, cy, hp, nb, nf in pool.imap_unordered(_fh_chunk, [(src, cx, cy) for cx, cy in keys]):
            tot[0] += hp; tot[1] += nb; tot[2] += nf
            print(f'{src} farmheath {cx},{cy}: heath {hp * SOURCES[src]["mpp"] ** 2 / 1e6:.2f} km2 (source px), '
                  f'buildings {nb}, farmsteads {nf}, {time.time()-t:.0f}s', flush=True)
    print(f'{src} farmheath: {len(keys)} chunks; heath {tot[0] * SOURCES[src]["mpp"] ** 2 / 1e6:.1f} km2 (source px, '
          f'Mercator), buildings {tot[1]}, farmsteads {tot[2]}')


def main():
    src = sys.argv[1]
    if src not in SOURCES:
        raise SystemExit('source: ' + ', '.join(SOURCES))
    args = sys.argv[2:]
    if args and args[0] == 'resolve':
        resolve(src)
    elif args and args[0] == 'check':
        check(src, float(args[1]), float(args[2]), float(args[3]), args[4])
    elif args and args[0] == 'legend':
        legend(src)
    elif args and args[0] == 'farmheath':
        only = None
        if '--chunks' in args:
            only = {tuple(int(v) for v in c.split(',')) for c in args[args.index('--chunks') + 1].split(';')}
        farmheath(src, int(args[args.index('--jobs') + 1]) if '--jobs' in args else 8, only)
    else:
        only = None; force = '--force' in args
        if '--chunks' in args:
            only = {tuple(int(v) for v in c.split(',')) for c in args[args.index('--chunks') + 1].split(';')}
        pass1(src, only, force)


if __name__ == '__main__':
    main()
