#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, zlib, math, time
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fields
from fields import mix, u01

HERE = os.path.dirname(os.path.abspath(__file__))
BLOCK = 1310.72
TEX = 5.12
BASES = [4, 5, 7, 8]


def read_table(path):
    cl = ll = None
    for ln in open(path, encoding='latin-1'):
        t = ln.split('#')[0].split()
        if not t: continue
        if t[0] == 'country_line': cl = [float(x) for x in t[1:5]]
        if t[0] == 'latlon': ll = [float(x) for x in t[1:7]]
    return cl, ll


def regions_at(u, v, regs, cl, ll):
    gx = np.floor(u / TEX).astype(np.int64); gz = np.floor(v / TEX).astype(np.int64)
    cu = ((gx & ~7) + 4) * TEX; cv = ((gz & ~7) + 4) * TEX
    country = np.where((cu - cl[0]) * cl[3] - (cv - cl[1]) * cl[2] <= 0.0, 0, 1)
    lat = ll[0] * cu + ll[1] * cv + ll[2]; lon = ll[3] * cu + ll[4] * cv + ll[5]
    best = np.zeros(u.shape, np.int32); bd = np.full(u.shape, np.inf)
    for i, r in enumerate(regs):
        d = (lat - r['lat']) ** 2 + ((lon - r['lon']) * 0.6293203910498375) ** 2
        ok = (country == r['country']) & (d < bd)
        best[ok] = i; bd[ok] = d[ok]
    return best


def cum_of(sh):
    s = np.array([sh['arable'], sh['pasture'], sh['orchard'], sh['rough']], float)
    return np.cumsum(s / s.sum())


G = {}


def init(g):
    G.update(g)


def work(item):
    xb, zb, kind, payload = item
    res = 256 if kind == 3 else 128
    cu = np.array([xb, xb + 1, xb, xb + 1]) * BLOCK; cv = np.array([zb, zb, zb + 1, zb + 1]) * BLOCK
    cl = G['cl']
    if (((cu - cl[0]) * cl[3] - (cv - cl[1]) * cl[2]) <= 0.0).all():
        return xb, zb, None, dict(px=0, changed=0, orchard_kept=0, orchard_mosaic=0, agree=0, mos457=0)
    lab = np.frombuffer(zlib.decompress(payload), np.uint8).reshape(res, res).copy()
    g = (np.arange(res) + 0.5) * BLOCK / res
    u, v = np.meshgrid(xb * BLOCK + g, (zb + 1) * BLOCK - g)
    newr = regions_at(u, v, G['new'], G['cl'], G['ll'])
    fur = np.array([r['field'].get('pattern') == 'furlong' for r in G['new']])[newr]
    base = lab.astype(np.int32).copy()
    over = np.zeros(lab.shape, np.int32)
    for k, b in enumerate(BASES):
        for o in (16, 20):
            m = lab == o + k
            base[m] = b; over[m] = o
    cand = fur & np.isin(base, BASES)
    st = dict(px=int(cand.sum()), changed=0, orchard_kept=0, orchard_mosaic=0, agree=0, mos457=0)
    if not cand.any():
        return xb, zb, None, st
    uu, vv = u[cand], v[cand]
    oldr = regions_at(uu, vv, G['old'], G['cl'], G['ll'])
    olduse = np.zeros(uu.shape, np.int64)
    for i in np.unique(oldr):
        r = G['old'][i]; m = oldr == i
        fid = fields.field_ids(uu[m], vv[m], r['field']['width_m'], r['field']['length_m'])
        olduse[m] = np.searchsorted(r['cum_old'], u01(mix(fid, 5)), side='right').clip(0, 3)
    bc = base[cand]
    mosaic = np.isin(bc, [4, 5, 7]) | ((bc == 8) & (olduse == 2))
    m457 = np.isin(bc, [4, 5, 7])
    st['mos457'] = int(m457.sum()); st['agree'] = int((m457 & (np.array([4, 5, 8, 7])[olduse] == bc)).sum())
    st['orchard_kept'] = int(((bc == 8) & (olduse != 2)).sum()); st['orchard_mosaic'] = int(((bc == 8) & (olduse == 2)).sum())
    nr = newr[cand]
    newuse = np.zeros(uu.shape, np.int64)
    for i in np.unique(nr):
        r = G['new'][i]; m = nr == i
        pid, frl, _, _, sole, _ = fields.furlong_ids(uu[m], vv[m], r['field'])
        newuse[m] = fields.furlong_use(pid, frl, sole, r['cum'])
    nb = np.array([4, 5, 8, 7])[newuse]
    out = bc.copy(); out[mosaic] = nb[mosaic]
    ov = over[cand]
    ki = np.searchsorted(np.array(BASES), out)
    fin = np.where(ov > 0, ov + ki, out).astype(np.uint8)
    old = lab[cand]
    st['changed'] = int((fin != old).sum())
    if not st['changed']:
        return xb, zb, None, st
    lab[cand] = fin
    return xb, zb, zlib.compress(lab.tobytes(), 9), st


def orchards(obj_in, obj_out, luc_path, table):
    cl, ll = read_table(table)
    data = open(obj_in, 'rb').read()
    assert data[:8] == b'BOBOBJ1\0'
    ver, nx, nz, bcm, cells, ioff, nobj, ooff, flags, i2 = struct.unpack_from('<10I', data, 8)
    assert flags & 1 and flags & 2
    idx2 = np.frombuffer(data[i2:i2 + nx * nz * 8], '<u4').reshape(-1, 2)
    f = open(luc_path, 'rb').read()
    io, iz, do = struct.unpack('<3I', f[28:40])
    lidx = np.frombuffer(zlib.decompress(f[io:io + iz]), '<u4').reshape(-1, 2)
    def dec(raw):
        out = []
        for c in raw: out += [c >> 4] * ((c & 15) + 1)
        return np.array(out, np.uint8).reshape(64, 64)
    from objects import rle16
    new = {}; st = dict(blocks=0, cleared=0, kept=0)
    for k in range(nx * nz):
        off, ln = int(idx2[k, 0]), int(idx2[k, 1])
        if not ln: continue
        xb, zb = k % nx, k // nx
        cu = np.array([xb, xb + 1, xb, xb + 1]) * BLOCK; cv = np.array([zb, zb, zb + 1, zb + 1]) * BLOCK
        if (((cu - cl[0]) * cl[3] - (cv - cl[1]) * cl[2]) <= 0.0).all(): continue
        raw = data[off:off + ln]; fr, body = raw[:32], raw[32:]
        bc = dec(body)
        if not (bc == 13).any(): continue
        lo, w = lidx[k]; kind = (w >> 24) & 15
        if kind in (2, 3):
            res = 256 if kind == 3 else 128
            lab = np.frombuffer(zlib.decompress(f[do + lo:do + lo + (w & 0xFFFFFF)]), np.uint8).reshape(res, res)
            r = res // 64
            orc = np.isin(lab, (8, 19, 23)).reshape(64, r, 64, r).mean(axis=(1, 3)) >= 0.5
        else:
            orc = np.full((64, 64), kind == 1 and ((w >> 28) & 15) == 8)
        m = (bc == 13) & orc
        win = m[:-1, :-1] & m[1:, :-1] & m[:-1, 1:] & m[1:, 1:]
        keep = np.zeros_like(m); keep[:-1, :-1] |= win; keep[1:, :-1] |= win; keep[:-1, 1:] |= win; keep[1:, 1:] |= win
        drop = (bc == 13) & ~keep
        if not drop.any(): continue
        st['blocks'] += 1; st['cleared'] += int(drop.sum()); st['kept'] += int(keep.sum())
        bc = bc.copy(); bc[drop] = 0
        new[k] = fr + rle16(bc)
    body2 = bytearray(); index2 = idx2.copy(); d2 = i2 + idx2.nbytes
    for k in range(nx * nz):
        off, ln = int(idx2[k, 0]), int(idx2[k, 1])
        if not ln: continue
        b = new.get(k, data[off:off + ln])
        index2[k] = (d2 + len(body2), len(b)); body2 += b
    oo = d2 + len(body2)
    hdr = bytearray(data[:64]); struct.pack_into('<10I', hdr, 8, ver, nx, nz, bcm, cells, ioff, nobj, oo, flags, i2)
    with open(obj_out, 'wb') as o:
        o.write(hdr); o.write(data[64:i2]); o.write(index2.astype('<u4').tobytes()); o.write(body2)
        o.write(data[ooff:ooff + nobj * 32])
    print(json.dumps(st)); json.dump(st, open(obj_out + '.refield.txt', 'w'))


def main():
    a = sys.argv[1:]
    if a and a[0] == 'orchards':
        table = a[a.index('--table') + 1] if '--table' in a else os.path.join(HERE, 'class_textures.txt')
        orchards(a[1], a[2], a[3], table); return
    if len(a) < 2:
        print(open(__file__).read().split('import sys')[0]); sys.exit(2)
    src, dst = a[0], a[1]
    table = a[a.index('--table') + 1] if '--table' in a else os.path.join(HERE, 'class_textures.txt')
    jobs = int(a[a.index('--jobs') + 1]) if '--jobs' in a else 8
    p = fields.load_params()
    cl, ll = read_table(table)
    G['cl'], G['ll'] = cl, ll
    G['new'] = p['regions']
    old = [r for r in p['regions'] if r['country'] == 0 or 'shares_1208' in r]
    for r in old:
        r['cum_old'] = cum_of(r.get('shares_1208', r['shares']))
    G['old'] = old
    f = open(src, 'rb').read()
    assert f[:8] == b'BOBLUC1\0'
    hdr = list(struct.unpack('<11I', f[8:52]))
    ver, nx, nz, bcm, flags, io, iz, do = hdr[:8]
    assert flags & 1 == 0
    idx = np.frombuffer(zlib.decompress(f[io:io + iz]), '<u4').reshape(nz * nx, 2).copy()
    items = []
    for k in range(nx * nz):
        off, w = idx[k]; kind = (w >> 24) & 15
        if kind in (2, 3):
            items.append((k % nx, k // nx, int(kind), f[do + off:do + off + (w & 0xFFFFFF)]))
    t0 = time.time()
    from multiprocessing import Pool
    with Pool(jobs, initializer=init, initargs=(dict(G),)) as pool:
        res = pool.map(work, items, chunksize=32)
    newpay = {}
    tot = dict(px=0, changed=0, orchard_kept=0, orchard_mosaic=0, agree=0, mos457=0, blocks_changed=0)
    for xb, zb, pay, st in res:
        for kk in st: tot[kk] += st[kk]
        if pay is not None:
            newpay[zb * nx + xb] = pay; tot['blocks_changed'] += 1
    data = bytearray(); nidx = np.zeros_like(idx)
    for k in range(nx * nz):
        off, w = idx[k]; kind = (w >> 24) & 15
        if kind in (2, 3):
            pay = newpay.get(k, f[do + off:do + off + (w & 0xFFFFFF)])
            nidx[k] = (len(data), (w & 0xFF000000) | len(pay)); data += pay
        else:
            nidx[k] = (0, w)
    zi = zlib.compress(nidx.astype('<u4').tobytes(), 9)
    hdr[5] = 64; hdr[6] = len(zi); hdr[7] = 64 + len(zi)
    with open(dst, 'wb') as o:
        o.write(b'BOBLUC1\0' + struct.pack('<11I', *hdr) + f[52:64]); o.write(zi); o.write(data)
    tot['seconds'] = round(time.time() - t0, 1); tot['size'] = os.path.getsize(dst)
    json.dump(tot, open(dst + '.stats.txt', 'w'), indent=1)
    print(json.dumps(tot))


if __name__ == '__main__':
    main()
