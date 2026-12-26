#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os, sys, json, math
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import ARABLE, PASTURE, ORCHARD, HEATH, OPEN, PALETTE

HERE = os.path.dirname(os.path.abspath(__file__))
CELL_M = 2000.0
M64 = np.uint64(0xFFFFFFFFFFFFFFFF)
USES = [ARABLE, PASTURE, ORCHARD, HEATH]


def mix(*vals):
    """splitmix64 over a sequence of signed ints (numpy arrays or scalars); returns uint64"""
    with np.errstate(over='ignore'):
        h = np.uint64(0x9E3779B97F4A7C15)
        for v in vals:
            h = h ^ np.asarray(v).astype(np.int64).astype(np.uint64)
            h = h + np.uint64(0x9E3779B97F4A7C15)
            h = (h ^ (h >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
            h = (h ^ (h >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
            h = h ^ (h >> np.uint64(31))
        return h


def u01(h):
    """uint64 hash -> [0, 1) from its top 53 bits"""
    return (h >> np.uint64(11)).astype(np.float64) / float(1 << 53)


def load_params(path=None):
    p = json.load(open(path or os.path.join(HERE, 'fields_params.json')))
    regs = p['regions']
    for r in regs:
        s = np.array([r['shares'][k] for k in ('arable', 'pasture', 'orchard', 'rough')], float)
        r['cum'] = np.cumsum(s / s.sum())
    return p


def region_index(lat, lon, country, params):
    """nearest region centroid within the pixel's country (0 England, 1 continent); returns int array"""
    regs = params['regions']
    best = np.full(np.shape(lat), -1, np.int32); bd = np.full(np.shape(lat), np.inf)
    kx = math.cos(math.radians(51.0))
    for i, r in enumerate(regs):
        d = (lat - r['lat']) ** 2 + ((lon - r['lon']) * kx) ** 2
        ok = (country == r['country']) & (d < bd)
        best[ok] = i; bd[ok] = d[ok]
    return best


def field_ids(u, v, width, length):
    """field id (uint64) of each position, for one width/length pair (arrays of metres)"""
    wu = u + 250.0 * np.sin(v * (2 * math.pi / 1700.0) + 1.3)
    wv = v + 250.0 * np.sin(u * (2 * math.pi / 2300.0) + 0.4)
    cx = np.floor(wu / CELL_M).astype(np.int64); cy = np.floor(wv / CELL_M).astype(np.int64)
    ang = u01(mix(cx, cy, 1)) * math.pi
    ca, sa = np.cos(ang), np.sin(ang)
    lu = u - cx * CELL_M; lv = v - cy * CELL_M
    ru = lu * ca + lv * sa; rv = -lu * sa + lv * ca
    row = np.floor(rv / width).astype(np.int64)
    hr = mix(cx, cy, row, 2)
    ln = length * (0.6 + 0.8 * u01(hr))
    off = u01(mix(cx, cy, row, 3)) * ln
    col = np.floor((ru + off) / ln).astype(np.int64)
    return mix(cx, cy, row, col, 4)


def furlong_ids(u, v, f):
    """TERRAIN-1217 (PO 12-17): the continental parcel rule ("furlong" pattern), a pure function of the position.
    f: the region's "field" dict (furlong_m F, band_m B, strips = weights of 1..5 parcels a band, split = share of
    parcels cut once along their length, sole = share of parcels that follow their furlong's crop).
      - furlongs: the nearest of jittered seeds on an F grid (a Voronoi cell), looked up at a gently warped position
        (+-0.08 F) so the furlong edges are not straight lines; each furlong turns its own way: an area angle per 5 F
        square, a quarter turn on 40 % of the furlongs (neighbouring furlongs often at right angles), +-5.7 degrees;
      - inside a furlong, bands B wide across its length, each band cut into k parcels (k from the weights) at
        jittered fractions, so widths run from B down to about B / 5; a `split` share of parcels cut once along the
        length; parcels run the whole furlong otherwise;
      - the crop: a `sole` share of the parcels take their furlong's draw (the old common rotation shows as blocks of
        one crop), the rest their own.
    Returns (pid, fid, ru, rv, sole, k): parcel id, furlong id (uint64), the position along / across the furlong
    (metres from its seed), whether the parcel follows the furlong's crop, the band's parcel count."""
    F = float(f['furlong_m']); B = float(f['band_m'])
    wcum = np.cumsum(np.array(f['strips'], float) / float(np.sum(f['strips'])))
    wu = u + 0.08 * F * np.sin(v * (2 * math.pi / (3.1 * F)) + 0.7)
    wv = v + 0.08 * F * np.sin(u * (2 * math.pi / (2.7 * F)) + 2.1)
    gx = np.floor(wu / F).astype(np.int64); gy = np.floor(wv / F).astype(np.int64)
    bd = np.full(np.shape(u), np.inf); fx = gx.copy(); fy = gy.copy(); sx = np.zeros(np.shape(u)); sy = np.zeros(np.shape(u))
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            cx = gx + dx; cy = gy + dy
            px = (cx + 0.1 + 0.8 * u01(mix(cx, cy, 21))) * F
            py = (cy + 0.1 + 0.8 * u01(mix(cx, cy, 22))) * F
            d = (wu - px) ** 2 + (wv - py) ** 2
            ok = d < bd
            bd = np.where(ok, d, bd); fx = np.where(ok, cx, fx); fy = np.where(ok, cy, fy)
            sx = np.where(ok, px, sx); sy = np.where(ok, py, sy)
    ax = np.floor(sx / (5 * F)).astype(np.int64); ay = np.floor(sy / (5 * F)).astype(np.int64)
    ang = u01(mix(ax, ay, 24)) * math.pi + np.where(u01(mix(fx, fy, 25)) < 0.40, 0.5 * math.pi, 0.0) \
        + (u01(mix(fx, fy, 26)) - 0.5) * 0.2
    ca, sa = np.cos(ang), np.sin(ang)
    lu = u - sx; lv = v - sy
    ru = lu * ca + lv * sa; rv = -lu * sa + lv * ca
    w = rv + u01(mix(fx, fy, 27)) * B
    b = np.floor(w / B).astype(np.int64)
    t = w / B - b
    k = 1 + np.searchsorted(wcum, u01(mix(fx, fy, b, 28)), side='right').clip(0, len(wcum) - 1)
    s = np.zeros(np.shape(u), np.int64)
    for q in range(1, 5):
        bq = (q + 0.4 * (u01(mix(fx, fy, b, q, 29)) - 0.5)) / k
        s += ((q < k) & (t >= bq)).astype(np.int64)
    cut = u01(mix(fx, fy, b, s, 30)) < float(f['split'])
    c = (u01(mix(fx, fy, b, s, 31)) - 0.5) * 0.7 * F
    part = (cut & (ru >= c)).astype(np.int64)
    pid = mix(fx, fy, b, s, part, 32)
    sole = u01(mix(pid, 33)) < float(f['sole'])
    return pid, mix(fx, fy, 34), ru, rv, sole, k


def furlong_use(pid, fid, sole, cum):
    """the parcel's use index (0 arable, 1 pasture, 2 orchard, 3 rough) from the region's cumulative shares"""
    x = np.where(sole, u01(mix(fid, 5)), u01(mix(pid, 5)))
    return np.searchsorted(cum, x, side='right').clip(0, 3)


def assign(lab, u, v, lat, lon, country, params, region=None):
    """replace OPEN in lab (in place) by field uses; u, v, lat, lon, country: arrays of lab's shape.
    Returns the region index array (for statistics and previews)."""
    op = lab == OPEN
    if region is None:
        region = region_index(lat, lon, country, params)
    if not op.any():
        return region
    regs = params['regions']
    out = lab.copy()
    for i in np.unique(region[op]):
        if i < 0:
            continue
        r = regs[i]; m = op & (region == i)
        if r['field'].get('pattern') == 'furlong':
            pid, frl, _, _, sole, _ = furlong_ids(u[m], v[m], r['field'])
            use = furlong_use(pid, frl, sole, r['cum'])
        else:
            fid = field_ids(u[m], v[m], r['field']['width_m'], r['field']['length_m'])
            x = u01(mix(fid, 5))
            use = np.searchsorted(r['cum'], x, side='right').clip(0, 3)
        out[m] = np.array(USES, np.uint8)[use]
    out[op & (region < 0)] = ARABLE
    lab[...] = out
    return region


def check(params):
    """per region: shares over a 12 x 12 km synthetic open area against the targets"""
    n = 1200; g = (np.arange(n) + 0.5) * 10.0
    u, v = np.meshgrid(g + 100000.0, g + 200000.0)
    bad = 0
    for i, r in enumerate(params['regions']):
        lab = np.full(u.shape, OPEN, np.uint8)
        assign(lab, u, v, None, None, None, params, region=np.full(u.shape, i, np.int32))
        got = [float((lab == c).mean()) for c in USES]
        want = np.diff(np.concatenate([[0], r['cum']]))
        err = max(abs(a - b) for a, b in zip(got, want))
        ok = err < 0.06
        bad += not ok
        print(f"{'PASS' if ok else 'FAIL'} {r['name']:<22} arable/pasture/orchard/rough got "
              f"{'/'.join(f'{x:.2f}' for x in got)} want {'/'.join(f'{x:.2f}' for x in want)} ({r['status']})")
    return bad


def main():
    params = load_params()
    if len(sys.argv) > 1 and sys.argv[1] == 'check':
        sys.exit(1 if check(params) else 0)
    if len(sys.argv) > 1 and sys.argv[1] == 'table':
        for r in params['regions']:
            f = r['field']; sh = r['shares']
            ln = f"region {r['country']} {r['lat']:.2f} {r['lon']:.2f} {f['width_m']:g} {f['length_m']:g} {r['name'].replace(' ', '_')}"
            if f.get('pattern') == 'furlong':
                ln += (f" pattern=furlong F={f['furlong_m']:g} B={f['band_m']:g} strips={','.join(f'{x:g}' for x in f['strips'])}"
                       f" split={f['split']:g} sole={f['sole']:g}"
                       f" shares={sh['arable']:g},{sh['pasture']:g},{sh['orchard']:g},{sh['rough']:g}")
            if f.get('hedge_lines', 1.0) != 1.0 or f.get('hedge_trees', 0.25) != 0.25:
                ln += f" hedge_lines={f.get('hedge_lines', 1.0):g} hedge_trees={f.get('hedge_trees', 0.25):g}"
            print(ln)
        return
    if len(sys.argv) > 5 and sys.argv[1] == 'view':
        from PIL import Image
        u0, v0, km, out = float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]), sys.argv[5]
        names = [r['name'] for r in params['regions']]
        ri = names.index(sys.argv[6]) if len(sys.argv) > 6 else 0
        n = int(km * 100); g = (np.arange(n) + 0.5) * 10.0
        u, v = np.meshgrid(u0 + g, v0 + g[::-1])
        lab = np.full(u.shape, OPEN, np.uint8)
        assign(lab, u, v, None, None, None, params, region=np.full(u.shape, ri, np.int32))
        Image.fromarray(PALETTE[lab]).save(out); print('wrote', out, names[ri])
        return
    print(__doc__ if __doc__ else open(__file__).read().split('import os')[0])


if __name__ == '__main__':
    main()
