#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, glob, math, struct, zlib, time
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
from classify import SOURCES, SCRATCH, CH, outdir
from build_raster import Reader, write_file, KIND_ABSENT, KIND_UNIFORM, KIND_LO, KIND_HI, RES_LO

PIPE = os.path.join(SCRATCH, 'pipeline')
BASES = (ARABLE, PASTURE, HEATH, ORCHARD)
HEATH0, FARM0 = 16, 20
LUT_K = np.full(256, -1, np.int16)
for _k, _c in enumerate(BASES):
    LUT_K[_c] = _k


class Mask:
    def __init__(self, src):
        self.src = src; self.z = SOURCES[src]['z']; self.od = outdir(src); self.cache = {}
        self.have = {tuple(int(v) for v in os.path.basename(f)[3:-4].split('_'))
                     for f in glob.glob(os.path.join(self.od, 'fh_*.png'))}
    def chunk(self, key):
        c = self.cache.get(key)
        if c is None:
            if len(self.cache) >= 48:
                self.cache.pop(next(iter(self.cache)))
            c = np.asarray(Image.open(os.path.join(self.od, f'fh_{key[0]}_{key[1]}.png')))
            self.cache[key] = c
        return c
    def sample(self, lat, lon):
        x, y = ll2px(lat, lon, self.z)
        xi = np.floor(x).astype(np.int64); yi = np.floor(y).astype(np.int64)
        cp = CH * 256; kx = xi // cp; ky = yi // cp
        out = np.zeros(xi.shape, bool)
        for key in set(zip(kx.ravel().tolist(), ky.ravel().tolist())):
            if key not in self.have:
                continue
            m = (kx == key[0]) & (ky == key[1])
            out[m] = self.chunk(key)[yi[m] - key[1] * cp, xi[m] - key[0] * cp] > 0
        return out


def mix(*xs):
    h = 0x9E3779B97F4A7C15; M = (1 << 64) - 1
    for x in xs:
        h ^= x & M; h = (h + 0x9E3779B97F4A7C15) & M
        h = ((h ^ (h >> 30)) * 0xBF58476D1CE4E5B9) & M; h = ((h ^ (h >> 27)) * 0x94D049BB133111EB) & M; h ^= h >> 31
    return h


def load_farms(srcs, cal):
    farms = []
    for s in srcs:
        z = SOURCES[s]['z']
        for p in sorted(glob.glob(os.path.join(outdir(s), 'fh_*.json'))):
            J = json.load(open(p))
            bl = J.get('buildings', [])
            for f in J.get('farms', []):
                lat, lon = px2ll(f['x'], f['y'], z)
                u, v = cal.ll2uv(lat, lon)
                u = float(u); v = float(v)
                hsh = mix(int(round(u)), int(round(v)), 77)
                fr = (hsh >> 11) / 2.0 ** 53
                a = min(95.0, max(40.0, f['extent_m'] / 2 + 30.0))
                b = a * (0.65 + 0.30 * fr)
                ang = math.radians(-f['axis_deg']) if f['n'] >= 3 or f['extent_m'] >= 25 else ((hsh >> 20) & 1023) / 1024.0 * math.pi
                farms.append(dict(u=u, v=v, a=a, b=b, ang=ang, lat=float(lat), lon=float(lon), n=f['n'],
                                  ext=f['extent_m'], src=s, x=f['x'], y=f['y']))
            if J.get('farms'):
                import bisect
                bxs = sorted(bl)
                keys = [b_[0] for b_ in bxs]
                for f in farms[len(farms) - len(J['farms']):]:
                    r = f['ext'] / SOURCES[s]['mpp'] + 2
                    i0 = bisect.bisect_left(keys, f['x'] - r); i1 = bisect.bisect_right(keys, f['x'] + r)
                    f['blds'] = [px2ll(b_[0], b_[1], z) + (b_[2],) for b_ in bxs[i0:i1] if abs(b_[1] - f['y']) <= r]
    return farms


G = None
_R = {}

def row(zb):
    R = _R.get('r')
    if R is None:
        R = _R['r'] = Reader(G['base'])
    cal, masks, farms, byblk = G['cal'], G['masks'], G['farms'], G['byblk']
    entries = {}; dr = {}
    st = dict(blocks=0, changed=0, heath_px_m2=0.0, farm_px_m2=0.0, uniform_to_chunk=0)
    for xb in range(R.nx):
        off, ln, kind, cls = R.entry(xb, zb)
        if kind == KIND_ABSENT:
            continue
        st['blocks'] += 1
        if kind == KIND_UNIFORM:
            orig = None
            if LUT_K[cls] < 0:
                entries[(xb, zb)] = (kind, cls, b''); continue
            lab = np.full((RES_LO, RES_LO), cls, np.uint8)
        else:
            R.f.seek(R.data_off + off); orig = R.f.read(ln)
            lab = np.frombuffer(zlib.decompress(orig), np.uint8).reshape((R.rhi if kind == KIND_HI else R.rlo,) * 2).copy()
        k = LUT_K[lab]
        cand = k >= 0
        new = lab.copy()
        res = lab.shape[0]; step = BLOCK_M / res
        if cand.any():
            ii = (np.arange(res) + 0.5) * step
            u = xb * BLOCK_M + ii[None, :]; v = (zb + 1) * BLOCK_M - ii[:, None]
            u, v = np.broadcast_arrays(u, v)
            if masks:
                lat, lon = cal.uv2ll(u, v)
                hm = np.zeros(u.shape, bool)
                for m in masks:
                    hm |= m.sample(lat, lon)
                hm &= cand
                new[hm] = HEATH0 + k[hm]
            for fi in byblk.get((xb, zb), []):
                f = farms[fi]
                du = u - f['u']; dv = v - f['v']; ca, sa = math.cos(f['ang']), math.sin(f['ang'])
                p_ = du * ca + dv * sa; q_ = -du * sa + dv * ca
                ins = ((p_ / f['a']) ** 2 + (q_ / f['b']) ** 2 <= 1.0) & cand
                if ins.any():
                    new[ins] = FARM0 + k[ins]; dr[fi] = dr.get(fi, 0) + int(ins.sum())
        if (new == lab).all():
            entries[(xb, zb)] = (kind, cls, orig if orig is not None else b'')
            continue
        st['changed'] += 1
        if kind == KIND_UNIFORM:
            st['uniform_to_chunk'] += 1; kind = KIND_LO
        st['heath_px_m2'] += float(((new >= HEATH0) & (new < FARM0)).sum()) * step * step
        st['farm_px_m2'] += float((new >= FARM0).sum()) * step * step
        entries[(xb, zb)] = (kind, 0, zlib.compress(new.tobytes(), 9))
    return zb, entries, st, dr


def main():
    args = sys.argv[1:]
    base, out = args[0], args[1]
    srcs = args[args.index('--sources') + 1].split(',') if '--sources' in args else ['npe', 'ign50']
    do_farms = '--no-farms' not in args; do_heath = '--no-heath' not in args
    cal = load_calib(os.path.join(PIPE, 'calib_all.txt'))
    masks = [Mask(s) for s in srcs] if do_heath else []
    farms = load_farms(srcs, cal) if do_farms else []
    byblk = {}
    for i, f in enumerate(farms):
        r = max(f['a'], f['b']) + 1
        for xb in range(int((f['u'] - r) // BLOCK_M), int((f['u'] + r) // BLOCK_M) + 1):
            for zb in range(int((f['v'] - r) // BLOCK_M), int((f['v'] + r) // BLOCK_M) + 1):
                byblk.setdefault((xb, zb), []).append(i)
    global G
    G = dict(base=base, masks=masks, farms=farms, byblk=byblk, cal=cal)
    jobs = int(args[args.index('--jobs') + 1]) if '--jobs' in args else 12
    entries = {}; t = time.time()
    st = dict(blocks=0, changed=0, heath_px_m2=0.0, farm_px_m2=0.0, uniform_to_chunk=0)
    drawn = np.zeros(len(farms), np.int64)
    import multiprocessing as mp
    with mp.get_context('fork').Pool(jobs) as pool:
        for zb, ent, s_, dr in pool.imap_unordered(row, range(NBLK), chunksize=2):
            entries.update(ent)
            for k_ in st: st[k_] += s_[k_]
            for fi, n_ in dr.items(): drawn[fi] += n_
            if zb % 64 == 63:
                print(f'row {zb}: {st["changed"]} changed blocks so far, {time.time()-t:.0f}s', flush=True)
    size = write_file(out, entries)
    nf = int((drawn > 0).sum())
    with open(out + '.stats.txt', 'w') as fo:
        fo.write(f'size {size}\nblocks {st["blocks"]}\nchanged_blocks {st["changed"]}\nuniform_to_chunk {st["uniform_to_chunk"]}\n'
                 f'heath_km2 {st["heath_px_m2"]/1e6:.1f}\nfarmyard_km2 {st["farm_px_m2"]/1e6:.2f}\nfarmsteads_listed {len(farms)}\n'
                 f'farm_enclosures_drawn {nf}\n')
    with open(out + '.farms.tsv', 'w') as fo:
        fo.write('# farmsteads drawn as farmyard enclosures (TERRAIN-PG-FARMHEATH-1): game u v (m from the world SW corner), '
                 'lat lon (WGS84), source, buildings, extent_m; then each building lat,lon,size_m\n')
        for f, d in zip(farms, drawn):
            if d > 0:
                b_ = ' '.join(f'{la:.6f},{lo:.6f},{s:.0f}' for la, lo, s in f.get('blds', []))
                fo.write(f"{f['u']:.1f}\t{f['v']:.1f}\t{f['lat']:.6f}\t{f['lon']:.6f}\t{f['src']}\t{f['n']}\t{f['ext']:.0f}\t{b_}\n")
    print(f'wrote {out}: {size} bytes; {open(out + ".stats.txt").read()}')


if __name__ == '__main__':
    main()
