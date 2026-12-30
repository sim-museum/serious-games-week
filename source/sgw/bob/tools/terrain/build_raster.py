#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, time, struct, zlib, math
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
from classify import SOURCES, SCRATCH, CH, outdir
import gamemap
import fields

FIELDS = None

PIPE = os.path.join(SCRATCH, 'pipeline')
MAGIC = b'BOBLUC1\0'
RES_LO, RES_HI = 128, 256
KIND_ABSENT, KIND_UNIFORM, KIND_LO, KIND_HI = 0, 1, 2, 3
FIELD_TYPES = set(range(5, 15))
OPEN_MAP = {}
for _a in range(5, 15): OPEN_MAP[_a] = ARABLE
for _a in (0, 1, 2, 19, 4): OPEN_MAP[_a] = PASTURE
for _a in (17, 18): OPEN_MAP[_a] = HEATH
OPEN_MAP[3] = ORCHARD
OPEN_MAP[16] = MARSH

def pack4(a):
    f = a.astype(np.uint8).ravel()
    return ((f[0::2] << 4) | (f[1::2] & 15)).astype(np.uint8).tobytes()

def unpack4(b, res):
    p = np.frombuffer(b, np.uint8)
    out = np.empty(p.size * 2, np.uint8); out[0::2] = p >> 4; out[1::2] = p & 15
    return out.reshape(res, res)

def encode_block(lab):
    if (lab == lab.flat[0]).all():
        return KIND_UNIFORM, int(lab.flat[0]), b''
    res = lab.shape[0]
    return (KIND_HI if res == RES_HI else KIND_LO), 0, zlib.compress(lab.astype(np.uint8).tobytes(), 9)

def write_file(path, entries, nx=NBLK, nz=NBLK):
    idx = np.zeros((nz * nx, 2), np.uint32); data = bytearray()
    for (xb, zb), (kind, cls, pay) in sorted(entries.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        k = zb * nx + xb
        idx[k, 0] = len(data); idx[k, 1] = (len(pay) & 0xFFFFFF) | (kind << 24) | ((cls & 15) << 28)
        data += pay
    iz = zlib.compress(idx.astype('<u4').tobytes(), 9)
    hdr_len = 64; index_off = hdr_len; data_off = index_off + len(iz)
    hdr = MAGIC + struct.pack('<14I', 1, nx, nz, 131072, 0, index_off, len(iz), data_off, 16, RES_LO, RES_HI, 0, 0, 0)
    assert len(hdr) == 64
    with open(path + '.tmp', 'wb') as f:
        f.write(hdr); f.write(iz); f.write(data)
    os.replace(path + '.tmp', path)
    return 64 + len(iz) + len(data)

class Reader:
    def __init__(self, path):
        self.f = open(path, 'rb'); h = self.f.read(64)
        assert h[:8] == MAGIC, 'not a BOBLUC1 file'
        (self.ver, self.nx, self.nz, self.block_cm, self.flags, io, il, self.data_off, self.ncls, self.rlo, self.rhi) = struct.unpack('<11I', h[8:52])
        self.f.seek(io); self.idx = np.frombuffer(zlib.decompress(self.f.read(il)), '<u4').reshape(-1, 2)
    def entry(self, xb, zb):
        off, w = self.idx[zb * self.nx + xb]
        return int(off), int(w) & 0xFFFFFF, (int(w) >> 24) & 15, (int(w) >> 28) & 15
    def block(self, xb, zb):
        off, ln, kind, cls = self.entry(xb, zb)
        if kind == KIND_ABSENT:
            return None
        if kind == KIND_UNIFORM:
            return np.full((self.rlo, self.rlo), cls, np.uint8)
        res = self.rhi if kind == KIND_HI else self.rlo
        self.f.seek(self.data_off + off)
        raw = zlib.decompress(self.f.read(ln))
        if self.flags & 1:
            return unpack4(raw, res)
        return np.frombuffer(raw, np.uint8).reshape(res, res).copy()

class SourceLabels:
    def __init__(self, src, cache=48):
        self.src = src; self.S = SOURCES[src]; self.z = self.S['z']; self.od = outdir(src); self.cache = {}; self.max = cache
        self.have = {tuple(int(v) for v in f[2:-4].split('_')) for f in os.listdir(self.od)
                     if f.startswith('c_') and f.endswith('.png') and not f.endswith('_raw.png')}
        cz = np.load(os.path.join(self.od, 'coarse.npz')) if os.path.exists(os.path.join(self.od, 'coarse.npz')) else None
        self.cov = None
        if cz is not None:
            self.cov = (cz['valid'] > 0.2, int(cz['cx0']), int(cz['cy0']), int(cz['co']))
    def chunk(self, key):
        c = self.cache.get(key)
        if c is None:
            if len(self.cache) >= self.max:
                self.cache.pop(next(iter(self.cache)))
            c = np.asarray(Image.open(os.path.join(self.od, f'c_{key[0]}_{key[1]}.png')))
            self.cache[key] = c
        return c
    def covers(self, lat, lon):
        if self.cov is None:
            return np.zeros(np.shape(lat), bool)
        v, cx0, cy0, co = self.cov
        x, y = ll2px(lat, lon, self.z)
        i = np.floor((x - cx0 * CH * 256) / co).astype(np.int64); j = np.floor((y - cy0 * CH * 256) / co).astype(np.int64)
        ok = (i >= 0) & (j >= 0) & (i < v.shape[1]) & (j < v.shape[0])
        out = np.zeros(i.shape, bool); out[ok] = v[j[ok], i[ok]]
        return out
    def sample(self, lat, lon):
        x, y = ll2px(lat, lon, self.z)
        xi = np.floor(x).astype(np.int64); yi = np.floor(y).astype(np.int64)
        cp = CH * 256; kx = xi // cp; ky = yi // cp
        out = np.zeros(xi.shape, np.uint8)
        for key in set(zip(kx.ravel().tolist(), ky.ravel().tolist())):
            if key not in self.have:
                continue
            m = (kx == key[0]) & (ky == key[1])
            out[m] = self.chunk(key)[yi[m] - key[1] * cp, xi[m] - key[0] * cp]
        return out


def block_bands(at, px):
    nb = at.shape[0] // px
    a = at.reshape(nb, px, nb, px)
    sea = (a == 20).any(axis=(1, 3)); land = ((a != 20) & (a != 255)).any(axis=(1, 3)); af = (a == 30).any(axis=(1, 3))
    coast = sea & land
    coast, af = coast[::-1], af[::-1]
    band = dilate(coast, 4) | dilate(af, 2)
    return band, coast, af


def build_block(xb, zb, res, srcs, gm, cal, coastal, detailed):
    m = 2; n = res + 2 * m
    step = BLOCK_M / res
    ii = (np.arange(n) - m + 0.5) * step
    u = xb * BLOCK_M + ii[None, :]; v = (zb + 1) * BLOCK_M - ii[:, None]
    u, v = np.broadcast_arrays(u, v)
    lat, lon = cal.uv2ll(u, v)
    lab = np.zeros((n, n), np.uint8); cnt = []; country = np.zeros((n, n), np.int8)
    for s in srcs:
        got = s.sample(lat, lon)
        cnt.append(int((got != NONE).sum()))
        country[(lab == NONE) & (got != NONE)] = 0 if s.src == 'npe' else 1
        lab = np.where(lab == NONE, got, lab)
    if not (lab != NONE).any():
        return None, -1
    lab = mode_filter(lab, 3)[m:-m, m:-m].copy()
    polys = gm.block(xb, zb) or []
    at = gamemap.raster_block(polys, res)
    src_any = lab != NONE
    op = lab == OPEN
    if op.any() and FIELDS is not None:
        crop = (slice(m, -m), slice(m, -m))
        fields.assign(lab, u[crop], v[crop], lat[crop], lon[crop], country[crop], FIELDS)
    elif op.any():
        if detailed:
            mapped = np.full(lab.shape, ARABLE, np.uint8)
            for a_, c_ in OPEN_MAP.items():
                mapped[at == a_] = c_
            lab[op] = mapped[op]
        else:
            lab[op] = ARABLE
    lab[lab == SANDCAND] = ARABLE
    if coastal:
        lab[(lab == WATER) & (at != 20)] = KEEP
    lab[at == 29] = np.where(src_any[at == 29], CHALK, NONE)
    keep = (at == 30)
    keep = dilate(keep, 1) | (at == 21)
    lab[keep & src_any] = KEEP
    lab[at == 20] = np.where(src_any[at == 20], SEA, NONE)
    return lab, int(np.argmax(cnt))


def view(path, xb0, zb0, n, out, px=128):
    r = Reader(path); img = np.zeros((n * px, n * px), np.uint8)
    for j in range(n):
        for i in range(n):
            b = r.block(xb0 + i, zb0 + j)
            if b is None:
                continue
            res = b.shape[0]
            if res != px:
                b = np.asarray(Image.fromarray(b).resize((px, px), Image.NEAREST))
            img[(n - 1 - j) * px:(n - j) * px, i * px:(i + 1) * px] = b
    Image.fromarray(PALETTE[img]).save(out)
    print('wrote', out, {CLASSES[k][1]: round(float((img == k).mean() * 100), 1) for k in range(16) if (img == k).any()})


def main():
    args = sys.argv[1:]
    if args and args[0] == 'view':
        view(args[1], int(args[2]), int(args[3]), int(args[4]), args[5], int(args[6]) if len(args) > 6 else 128)
        return
    out = args[0] if args and not args[0].startswith('--') else os.path.join(PIPE, 'bobluc1.bin')
    region = None
    if '--region' in args:
        region = [int(v) for v in args[args.index('--region') + 1].split(',')]
    only = int(args[args.index('--res-only') + 1]) if '--res-only' in args else None
    global FIELDS
    if not ('--fields' in args and args[args.index('--fields') + 1] == 'game'):
        FIELDS = fields.load_params()
    gd = find_gamedir(); gm = gamemap.GameMap(gd)
    cal = load_calib(os.path.join(PIPE, 'calib_all.txt'))
    at, px = load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
    band, coast, af = block_bands(at, px)
    coastal = dilate(coast, 4)
    nb = at.shape[0] // px
    fieldblk = ((at >= 5) & (at <= 14)).reshape(nb, px, nb, px).any(axis=(1, 3))[::-1]
    detailed = dilate(fieldblk, 3)
    srcs = [SourceLabels(s) for s in SOURCES if os.path.exists(os.path.join(outdir(s), 'coarse.npz'))]
    xb0, zb0, xb1, zb1 = region or (0, 0, NBLK - 1, NBLK - 1)
    per = []
    t = time.time(); entries = {}; st = {'hi': 0, 'lo': 0, 'uniform': 0, 'bytes_hi': 0, 'bytes_lo': 0, 'raw8_zlib': 0}
    cls_count = np.zeros(16, np.int64); area_cls = np.zeros(16, np.float64)
    g = (np.arange(3) + 0.5) / 3 * BLOCK_M
    for zb in range(zb0, zb1 + 1):
        xs = np.arange(xb0, xb1 + 1)
        uu = (xs[:, None] * BLOCK_M + g[None, :]).repeat(3, 1).reshape(len(xs), 9)
        vv = np.tile(zb * BLOCK_M + g, (len(xs), 3))
        la, lo = cal.uv2ll(uu, vv)
        cov = np.zeros(len(xs), bool)
        for s in srcs:
            cov |= s.covers(la, lo).any(1)
        for xb in xs[cov]:
            hi = bool(band[zb, xb])
            res = only or (RES_HI if hi else RES_LO)
            lab, si = build_block(int(xb), zb, res, srcs, gm, cal, bool(coastal[zb, xb]), bool(detailed[zb, xb]))
            if lab is None:
                continue
            kind, c, pay = encode_block(lab)
            entries[(int(xb), zb)] = (kind, c, pay)
            per.append((srcs[si].src, hi, len(pay)))
            bc = np.bincount(lab.ravel(), minlength=16)[:16]
            cls_count += bc; area_cls += bc * (BLOCK_M / res) ** 2
            if kind == KIND_UNIFORM:
                st['uniform'] += 1
            elif kind == KIND_HI:
                st['hi'] += 1; st['bytes_hi'] += len(pay)
            else:
                st['lo'] += 1; st['bytes_lo'] += len(pay)
            if kind != KIND_UNIFORM and '--stats' in args:
                st['raw8_zlib'] += len(zlib.compress(pack4(lab), 9))
        if (zb - zb0) % 32 == 31:
            print(f'row {zb}: {len(entries)} blocks, {time.time()-t:.0f}s', flush=True)
    size = write_file(out, entries)
    land_km2 = area_cls[3:].sum() / 1e6
    print(f'wrote {out}: {size} bytes ({size/1e6:.2f} MB); blocks {len(entries)} (5 m {st["hi"]}, 10 m {st["lo"]}, uniform {st["uniform"]}); '
          f'5 m chunks {st["bytes_hi"]/1e6:.2f} MB, 10 m chunks {st["bytes_lo"]/1e6:.2f} MB; classified land {land_km2:.0f} km2; {time.time()-t:.0f}s')
    if '--stats' in args:
        print(f'  same chunks 4-bit packed before zlib: {st["raw8_zlib"]/1e6:.2f} MB')
    estimate(per, band, at, px, cal, size, out)
    tot = cls_count.sum()
    print('  classes (% of pixels):', {CLASSES[i][1]: round(100 * cls_count[i] / tot, 2) for i in range(16) if cls_count[i]})
    with open(out + '.stats.txt', 'w') as f:
        f.write(f'size {size}\nblocks {len(entries)}\nhi {st["hi"]}\nlo {st["lo"]}\nuniform {st["uniform"]}\nland_km2 {land_km2:.1f}\n'
                f'bytes_hi {st["bytes_hi"]}\nbytes_lo {st["bytes_lo"]}\n')


def estimate(per, band, at, px, cal, size, out):
    nb = at.shape[0] // px
    land = ((at != 20) & (at != 255)).reshape(nb, px, nb, px).any(axis=(1, 3))[::-1]
    zz, xx = np.mgrid[0:NBLK, 0:NBLK]
    la, lo = cal.uv2ll((xx + 0.5) * BLOCK_M, (zz + 0.5) * BLOCK_M)
    lines = []; total = 0.0
    for src, S in SOURCES.items():
        a0, a1, o0, o1 = S['bbox']
        inbox = land & (la >= a0) & (la <= a1) & (lo >= o0) & (lo <= o1)
        for hi in (True, False):
            mine = [b for s, h, b in per if s == src and h == hi]
            nfull = int((inbox & (band if hi else ~band)).sum())
            mean = (sum(mine) / len(mine)) if mine else float('nan')
            est = nfull * mean if mine else float('nan')
            if mine:
                total += est
            lines.append(f'  {src} {"5 m " if hi else "10 m"}: measured {len(mine)} blocks, {sum(mine)/1e6:.2f} MB, {mean/1e3 if mine else 0:.1f} kB/block; '
                         f'full box {nfull} land blocks -> {est/1e6:.1f} MB')
    lines.append(f'  extrapolated packed size for the full download boxes: {total/1e6:.0f} MB (+ index); measured now {size/1e6:.2f} MB')
    print('\n'.join(lines))
    open(out + '.estimate.txt', 'w').write('\n'.join(lines) + '\n')


if __name__ == '__main__':
    main()
