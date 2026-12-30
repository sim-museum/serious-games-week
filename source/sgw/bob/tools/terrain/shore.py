#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, math, time, zlib
import numpy as np
from scipy import ndimage as ndi
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gamemap, terrlib
from objects import Luc

NBLK, BLOCK_M, TEX = 512, 1310.72, 5.12
T_SEA, T_SAND = 0.15, 0.02
SIG = 12.0 / TEX
KER = np.exp(-np.arange(-7, 8) ** 2 / (2 * SIG * SIG)); KER /= KER.sum()
BAND_SEA, BAND_SAND, BAND_IN = 28.0, 24.0, 6.0
CHK_SEA, CHK_SAND, CHK_IN = 25.0, 20.0, 5.2
LAND_SAND = np.zeros(256, bool); LAND_SAND[[0, 1, 2, 4, 5, 6, 7, 8, 13, 15] + list(range(16, 24))] = True
PAD = 8
FP = 15


class ShoreMap:
    def __init__(self, luc_path, gamedir=None):
        self.luc = Luc(luc_path)
        self.gm = gamemap.GameMap(terrlib.find_gamedir(gamedir))
        self.c_cls, self.c_at, self.c_inl = {}, {}, {}

    def _lru(self, d, cap=600):
        if len(d) > cap:
            for k in list(d.keys())[:cap // 2]:
                del d[k]

    def cls(self, xb, zb):
        k = (xb, zb)
        if k in self.c_cls: return self.c_cls[k]
        if not (0 <= xb < NBLK and 0 <= zb < NBLK): a = np.zeros((256, 256), np.uint8)
        else:
            off, w = self.luc.idx[zb * NBLK + xb]; kind = (int(w) >> 24) & 15
            b = self.luc.block(xb, zb)
            a = np.zeros((256, 256), np.uint8) if b is None else (b if b.shape[0] == 256 else np.kron(b, np.ones((2, 2), np.uint8)))
        self._lru(self.c_cls); self.c_cls[k] = a
        return a

    def at(self, xb, zb):
        k = (xb, zb)
        if k in self.c_at: return self.c_at[k]
        polys = self.gm.block(xb, zb) if (0 <= xb < NBLK and 0 <= zb < NBLK) else None
        a = gamemap.raster_block(polys, 256) if polys else np.full((256, 256), 20, np.uint8)
        self._lru(self.c_at); self.c_at[k] = a
        return a

    def inland(self, xb, zb):
        """the period ground's water rule (SHORE-1214): coastal when any block of the 5 x 5 round it is at least 75 %
        class 2 (a uniform-sea or absent block counts as all sea)"""
        k = (xb, zb)
        if k in self.c_inl: return self.c_inl[k]
        coastal = False
        for dz in (-2, -1, 0, 1, 2):
            for dx in (-2, -1, 0, 1, 2):
                x, z = xb + dx, zb + dz
                if not (0 <= x < NBLK and 0 <= z < NBLK): coastal = True; break
                off, w = self.luc.idx[z * NBLK + x]; kind, c = (int(w) >> 24) & 15, (int(w) >> 28) & 15
                if kind == 0 or (kind == 1 and c == 2): coastal = True; break
                if kind >= 2:
                    b = self.luc.block(x, z)
                    if (b == 2).sum() * 4 >= 3 * b.size: coastal = True; break
            if coastal: break
        r = not coastal
        self.c_inl[k] = r
        return r

    def window(self, fn, xb, zb, pad):
        """fn(x, z) -> 256 x 256 (row 0 north); the block with pad texels of its neighbours"""
        n = 256 + 2 * pad; out = None
        for dz in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if pad == 0 and (dx or dz): continue
                a = fn(xb + dx, zb + dz)
                if out is None: out = np.zeros((n, n), a.dtype)
                r0 = pad - 256 * dz
                c0 = pad + 256 * dx
                rs, cs = max(0, r0), max(0, c0); re, ce = min(n, r0 + 256), min(n, c0 + 256)
                if rs < re and cs < ce:
                    out[rs:re, cs:ce] = a[rs - r0:re - r0, cs - c0:ce - c0]
        return out

    def field(self, xb, zb, pad):
        """the smooth sea field f of the block with pad texels round it"""
        c2 = (self.window(self.cls, xb, zb, pad + 7) == 2).astype(np.float64)
        f = ndi.correlate1d(ndi.correlate1d(c2, KER, axis=1, mode='constant'), KER, axis=0, mode='constant')
        return f[7:-7, 7:-7]

    def masks(self, xb, zb, pad=PAD):
        """(sea, inland water, sand, chalk) of the block with pad texels round it"""
        cl = self.window(self.cls, xb, zb, pad); at = self.window(self.at, xb, zb, pad)
        wat = np.isin(at, (20, 21)) | ((cl == 3) & ~np.isin(at, (20, 21, 30)))
        sand = ((cl == 13) & ~wat & ~np.isin(at, (15, 30))) | ((cl <= 2) & (at == 28))
        chalk = ((cl == 14) & ~wat) | ((cl <= 2) & (at == 29))
        sea = np.zeros_like(wat)
        coast = np.zeros_like(wat)
        for dz in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if pad == 0 and (dx or dz): continue
                if not self.inland(xb + dx, zb + dz):
                    r0 = pad - 256 * dz; c0 = pad + 256 * dx; n = 256 + 2 * pad
                    coast[max(0, r0):min(n, r0 + 256), max(0, c0):min(n, c0 + 256)] = True
        if coast.any():
            f = self.field(xb, zb, pad)
            sea = coast & ((at == 20) | ((f >= T_SEA) & ~np.isin(at, (15, 21))))
            band = coast & (f >= T_SAND) & (f < T_SEA) & LAND_SAND[cl] & ~np.isin(at, (15, 20, 21, 30))
            sand |= band
        inw = wat & ~sea
        return sea, inw, sand & ~sea, chalk & ~sea

    def dists(self, xb, zb):
        sea, inw, sand, chalk = self.masks(xb, zb)
        def d(m):
            if not m.any(): return np.full((256, 256), 1e9)
            return ndi.distance_transform_edt(~m)[PAD:-PAD, PAD:-PAD] * TEX
        return d(sea), d(inw), d(sand | chalk)

    def band_cells(self, xb, zb, split=False):
        ds, di, dd = self.dists(xb, zb)
        tc = ((ds <= BAND_SEA) | (dd <= BAND_SAND)).reshape(64, 4, 64, 4).any(axis=(1, 3))
        ti = (di <= BAND_IN).reshape(64, 4, 64, 4).any(axis=(1, 3))
        wet = ((ds <= 0) | (di <= 0)).reshape(64, 4, 64, 4).all(axis=(1, 3))
        if split: return tc, ti, wet
        return tc | ti


def candidates(sm):
    """blocks whose 3 x 3 neighbourhood holds any water, sand or chalk (game polygons via game_atmap32, raster classes)"""
    atp = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'pipeline', 'game_atmap32.npz')
    at, px = terrlib.load_atmap(atp)
    a = np.isin(at & 31, (20, 21, 28, 29)).reshape(NBLK, px, NBLK, px).any(axis=(1, 3))[::-1]
    for zb in range(NBLK):
        for xb in range(NBLK):
            off, w = sm.luc.idx[zb * NBLK + xb]; kind, c = (int(w) >> 24) & 15, (int(w) >> 28) & 15
            if kind == 1 and c in (2, 3, 13, 14): a[zb, xb] = True
            elif kind >= 2:
                b = sm.luc.block(xb, zb)
                if np.isin(b, (2, 3, 13, 14)).any(): a[zb, xb] = True
    return ndi.binary_dilation(a, iterations=1)


def _check_rows(args):
    rows, scn_path, luc_path, nlist = args
    sm = ShoreMap(luc_path)
    rec = np.memmap(scn_path, dtype='<f4', mode='r', offset=16).reshape(-1, 8)
    blk = np.load(scn_path + '.blk.npy', mmap_mode='r')
    order = np.load(scn_path + '.ord.npy', mmap_mode='r')
    starts = np.load(scn_path + '.st.npy')
    cand = np.load(scn_path + '.cand.npy')
    keys = ('water_sea', 'water_in', 'sand', 'near_sea', 'near_sand', 'near_in')
    cnt = {k: [0, 0, 0] for k in keys}; lst = []
    for zb in rows:
        for xb in range(NBLK):
            if not cand[zb, xb]: continue
            k = zb * NBLK + xb; s, e = starts[k], starts[k + 1]
            if s == e: continue
            idx = order[s:e]; R = np.asarray(rec[np.sort(idx)])
            src = R[:, 7].view('<u4'); bld = src > 0; stand = ~bld & (R[:, 6] < 4.0)
            sea, inw, sand, chalk = sm.masks(xb, zb)
            ds = ndi.distance_transform_edt(~sea) * TEX if sea.any() else None
            di = ndi.distance_transform_edt(~inw) * TEX if inw.any() else None
            dd = ndi.distance_transform_edt(~(sand | chalk)) * TEX if (sand | chalk).any() else None
            if ds is None and di is None and dd is None: continue
            u, v, yaw, sxz, sz = R[:, 0], R[:, 1], R[:, 2], R[:, 3], R[:, 4]
            pts = [(u, v)]
            au, av = np.sin(yaw), np.cos(yaw)
            for c in range(4):
                sa = np.where(c & 1, 0.5, -0.5); sb = np.where(c & 2, 0.5, -0.5)
                pu = np.where(bld, u + au * sa * sz + av * sb * sxz, u + (0.5 * sxz if c == 0 else -0.5 * sxz if c == 1 else 0))
                pv = np.where(bld, v + av * sa * sz - au * sb * sxz, v + (0.5 * sxz if c == 2 else -0.5 * sxz if c == 3 else 0))
                pts.append((pu, pv))
            mins = {'s': np.full(len(u), 1e9), 'i': np.full(len(u), 1e9), 'd': np.full(len(u), 1e9)}
            for pu, pv in pts:
                col = np.clip(np.floor((pu - xb * BLOCK_M) / TEX).astype(int) + PAD, 0, 255 + 2 * PAD)
                row = np.clip(PAD + 255 - np.floor((pv - zb * BLOCK_M) / TEX).astype(int), 0, 255 + 2 * PAD)
                if ds is not None: mins['s'] = np.minimum(mins['s'], ds[row, col])
                if di is not None: mins['i'] = np.minimum(mins['i'], di[row, col])
                if dd is not None: mins['d'] = np.minimum(mins['d'], dd[row, col])
            cats = {'water_sea': mins['s'] <= 0, 'water_in': mins['i'] <= 0, 'sand': mins['d'] <= 0}
            cats['near_sea'] = ~cats['water_sea'] & (mins['s'] <= CHK_SEA)
            cats['near_sand'] = ~cats['sand'] & (mins['d'] <= CHK_SAND)
            cats['near_in'] = ~cats['water_in'] & (mins['i'] <= CHK_IN)
            for kk in keys:
                m = cats[kk]; cnt[kk][0] += int((m & ~bld & ~stand).sum()); cnt[kk][1] += int((m & bld).sum()); cnt[kk][2] += int((m & stand).sum())
            bad = (cats['water_sea'] | cats['water_in'] | cats['sand'] | cats['near_sea'] | cats['near_sand']) & ~stand
            if bad.any() and len(lst) < nlist:
                for q in np.nonzero(bad)[0][:3]:
                    lst.append((round(float(u[q])), round(float(v[q])), int(bld[q]), round(float(mins['s'][q]), 1),
                                round(float(mins['d'][q]), 1), round(float(mins['i'][q]), 1)))
    return cnt, lst


def check(scn_path, nlist=40, out=None, procs=8):
    from multiprocessing import Pool
    t0 = time.time()
    luc_path = os.environ.get('SHORE_LUC', '/home/user/sgw/out/bob-terrain/bobluc1.bin')
    with open(scn_path, 'rb') as f:
        h = f.read(16); assert h[:8] == b'BOBSCN1\0'
    rec = np.memmap(scn_path, dtype='<f4', mode='r', offset=16).reshape(-1, 8)
    if not os.path.exists(scn_path + '.st.npy'):
        blk = (np.floor(rec[:, 1] / BLOCK_M).astype(np.int64).clip(0, NBLK - 1) * NBLK +
               np.floor(rec[:, 0] / BLOCK_M).astype(np.int64).clip(0, NBLK - 1))
        order = np.argsort(blk, kind='stable')
        starts = np.searchsorted(blk[order], np.arange(NBLK * NBLK + 1))
        np.save(scn_path + '.ord.npy', order); np.save(scn_path + '.st.npy', starts); np.save(scn_path + '.blk.npy', blk[:1])
        print(f'indexed {len(rec)} instances ({time.time() - t0:.0f} s)', flush=True)
    cand = candidates(ShoreMap(luc_path)); np.save(scn_path + '.cand.npy', cand)
    print(f'{int(cand.sum())} candidate blocks ({time.time() - t0:.0f} s)', flush=True)
    rows = [list(range(z, NBLK, procs * 4)) for z in range(procs * 4)]
    with Pool(procs) as p:
        res = p.map(_check_rows, [(r, scn_path, luc_path, nlist) for r in rows])
    tot = {}; lst = []
    for c, l in res:
        for k, v in c.items(): tot[k] = [a + b for a, b in zip(tot.get(k, [0, 0, 0]), v)]
        lst += l
    print(f'checked in {time.time() - t0:.0f} s; [trees, buildings, the game\'s own woods (stand clumps)] per kind:')
    for k, v in tot.items(): print(f'  {k:10s} {v}')
    for x in lst[:nlist]: print('  e.g. u %d v %d bld %d: sea %.1f m, sand %.1f m, inland water %.1f m' % x)
    if out:
        json.dump({'counts': tot, 'examples': lst[:nlist], 'margins_m': {'sea': CHK_SEA, 'sand': CHK_SAND, 'inland': CHK_IN}},
                  open(out, 'w'), indent=1)
    return tot


def _band_rows(args):
    rows, luc_path, cand = args
    sm = ShoreMap(luc_path); out = {}
    for zb in rows:
        for xb in range(NBLK):
            if cand[zb, xb]:
                tc, ti, wet = sm.band_cells(xb, zb, split=True)
                if (tc | ti).any() and not wet.all(): out[(xb, zb)] = (np.packbits(tc), np.packbits(ti))
    return out


def band_file(in_path, out_path, luc_path, procs=8, log=print):
    """the shore band into a BOBOBJ1 file (FORMAT.md "Shore band"): in every band cell the tree layer is cleared and the
    building layer set to 14; header flags bit 4. objects.py build runs it on its output."""
    import struct
    from multiprocessing import Pool
    t0 = time.time()
    data = bytearray(open(in_path, 'rb').read())
    h = data[:64]
    assert h[:8] == b'BOBOBJ1\0'
    ver, nx, nz, bcm, cells, ioff, nobj, ooff, flags, i2 = struct.unpack_from('<10I', h, 8)
    idx = np.frombuffer(bytes(data[ioff:ioff + NBLK * NBLK * 8]), '<u4').reshape(-1, 2).copy()
    idx2 = np.frombuffer(bytes(data[i2:i2 + NBLK * NBLK * 8]), '<u4').reshape(-1, 2).copy()
    objs = bytes(data[ooff:ooff + nobj * 32])
    cand = candidates(ShoreMap(luc_path))
    rows = [list(range(z, NBLK, procs * 4)) for z in range(procs * 4)]
    band = {}
    with Pool(procs) as p:
        for d in p.map(_band_rows, [(r, luc_path, cand) for r in rows]): band.update(d)
    log(f'shore band in {len(band)} blocks, {sum(int(np.unpackbits(b[0]).sum() + np.unpackbits(b[1]).sum()) for b in band.values())} cells ({time.time() - t0:.0f} s)')
    st = {'tree_cleared': [0, 0, 0, 0], 'bld_set': [0] * 16, 'blocks': len(band)}
    tree, bld = {}, {}
    for k in range(NBLK * NBLK):
        xb, zb = k % NBLK, k // NBLK
        off, ln = int(idx[k, 0]), int(idx[k, 1])
        if ln: tree[(xb, zb)] = bytes(data[off:off + ln])
        off2, ln2 = int(idx2[k, 0]), int(idx2[k, 1])
        if ln2: bld[(xb, zb)] = bytes(data[off2:off2 + ln2])
    def dec(raw, vb):
        out = []
        for c in raw: out += [c >> vb] * ((c & ((1 << vb) - 1)) + 1)
        return np.array(out, np.uint8).reshape(64, 64)
    from objects import rle, rle16
    for (xb, zb), (pc, pi) in band.items():
        bc_ = np.unpackbits(pc)[:4096].reshape(64, 64).astype(bool); bi_ = np.unpackbits(pi)[:4096].reshape(64, 64).astype(bool)
        b = bc_ | bi_
        if (xb, zb) in tree:
            raw = tree[(xb, zb)]; raw = zlib.decompress(raw) if flags & 4 else raw
            tc = dec(raw, 6)
            for v in (2, 3): st['tree_cleared'][v] += int((b & (tc == v)).sum())
            st['stand_kept_coast'] = st.get('stand_kept_coast', 0) + int((bc_ & (tc == 1)).sum())
            st['stand_kept_inland'] = st.get('stand_kept_inland', 0) + int((bi_ & ~bc_ & (tc == 1)).sum())
            tc[b & (tc != 1)] = 0
            tree[(xb, zb)] = zlib.compress(rle(tc), 9) if flags & 4 else rle(tc)
            if not tc.any(): del tree[(xb, zb)]
        fr = bytes([255, 0] * 16)
        if (xb, zb) in bld:
            raw = bld[(xb, zb)]
            if flags & 2: fr, raw = raw[:32], raw[32:]
            bc = dec(raw, 4)
        else:
            bc = np.zeros((64, 64), np.uint8)
        for v in range(16): st['bld_set'][v] += int((b & (bc == v)).sum())
        bc[b] = 14
        bld[(xb, zb)] = (fr if flags & 2 else b'') + rle16(bc)
    index = np.zeros((NBLK * NBLK, 2), '<u4'); body = bytearray(); doff = 64 + index.nbytes
    for (xb, zb), bb in sorted(tree.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        index[zb * NBLK + xb] = (doff + len(body), len(bb)); body += bb
    index2 = np.zeros((NBLK * NBLK, 2), '<u4'); i2n = doff + len(body); body2 = bytearray(); d2 = i2n + index2.nbytes
    for (xb, zb), bb in sorted(bld.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        index2[zb * NBLK + xb] = (d2 + len(body2), len(bb)); body2 += bb
    oo = d2 + len(body2)
    hdr = bytearray(h); struct.pack_into('<10I', hdr, 8, ver, nx, nz, bcm, cells, ioff, nobj, oo, flags | 16 | 1, i2n)
    with open(out_path, 'wb') as f:
        f.write(hdr); f.write(index.tobytes()); f.write(body); f.write(index2.tobytes()); f.write(body2); f.write(objs)
    log(f'wrote {out_path}: tree cells cleared (stand, copse/clump, hedgerow) {st["tree_cleared"][1:]}, building-layer cells '
        f'set to 14 by old value {dict((v, n) for v, n in enumerate(st["bld_set"]) if n)} ({time.time() - t0:.0f} s)')
    return st


def _pave_rows(args):
    rows, pav_path, luc_path, cut = args
    import struct
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import paving
    sm = ShoreMap(luc_path); out = {}; st = {'sea_m': 0.0, 'sand_m': 0.0, 'inland_m': 0.0, 'cut_lines': 0, 'dropped_m': 0.0}
    f = open(pav_path, 'rb'); h = f.read(64); idx = np.frombuffer(f.read(NBLK * NBLK * 8), '<u4').reshape(-1, 2)
    P = 12
    for zb in rows:
        for xb in range(NBLK):
            if not idx[zb * NBLK + xb, 1]: continue
            lines = paving.read_block(pav_path, xb, zb)
            sea, inw, sand, chalk = sm.masks(xb, zb, pad=P)
            recs = []
            for kd, w, fl, xy in lines:
                if len(xy) < 2: continue
                seg = np.diff(xy, axis=0); L = np.hypot(seg[:, 0], seg[:, 1])
                pts = [xy[0]]
                for k in range(len(seg)):
                    n = max(1, int(math.ceil(L[k] / 1.0)))
                    t = (np.arange(1, n + 1) / n)[:, None]
                    pts.append(xy[k] + t * seg[k])
                S = np.vstack([np.atleast_2d(q) for q in pts])
                col = np.clip(np.floor(S[:, 0] / TEX).astype(int) + P, 0, 255 + 2 * P)
                row = np.clip(P + 255 - np.floor(S[:, 1] / TEX).astype(int), 0, 255 + 2 * P)
                ws, wi, wd = sea[row, col], inw[row, col], sand[row, col]
                ds = np.r_[0, np.cumsum(np.hypot(*np.diff(S, axis=0).T))]
                inside = (S[:, 0] >= 0) & (S[:, 0] < BLOCK_M) & (S[:, 1] >= 0) & (S[:, 1] < BLOCK_M)
                step = np.r_[0, np.diff(ds)]
                if not (fl & 1):
                    st['sea_m'] += float((step * (ws & inside)).sum()); st['sand_m'] += float((step * (wd & ~ws & inside)).sum())
                bad_in = np.zeros(len(S), bool)
                i = 0
                while i < len(S):
                    if wi[i]:
                        j = i
                        while j + 1 < len(S) and wi[j + 1]: j += 1
                        if ds[j] - ds[i] > 12.0: bad_in[i:j + 1] = True
                        i = j + 1
                    else: i += 1
                if not (fl & 1): st['inland_m'] += float((step * (bad_in & inside)).sum())
                bad = (ws | wd | bad_in) if not (fl & 1) else np.zeros(len(S), bool)
                if not cut or not bad.any():
                    recs.append((kd, w, fl, xy)); continue
                st['cut_lines'] += 1
                i = 0
                while i < len(S):
                    if bad[i]: i += 1; continue
                    j = i
                    while j + 1 < len(S) and not bad[j + 1]: j += 1
                    if ds[j] - ds[i] >= 25.0:
                        piece = S[i:j + 1]
                        keep = [0] + [k for k in range(1, len(piece) - 1) if np.min(np.hypot(*(xy - piece[k]).T)) < 1e-6] + [len(piece) - 1]
                        recs.append((kd, w, fl, piece[keep]))
                    else:
                        st['dropped_m'] += float(ds[j] - ds[i])
                    i = j + 1
            if cut:
                out[(xb, zb)] = recs
    return out, st


def pave_cut(in_path, out_path, luc_path, cut=True, procs=8, log=print):
    """the paving off the beach and the water (SHORE-1214): every non-bridge line of BOBPAV1 sampled every metre on the
    drawn shore (masks above); the runs over SEA or SAND, and over inland water longer than 12 m (a culvert stays), are
    cut out; the pieces left under 25 m dropped. cut=False: only measure."""
    import struct
    from multiprocessing import Pool
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import paving
    t0 = time.time()
    rows = [list(range(z, NBLK, procs * 4)) for z in range(procs * 4)]
    blocks = {}; tot = {}
    with Pool(procs) as p:
        for o, st in p.map(_pave_rows, [(r, in_path, luc_path, cut) for r in rows]):
            blocks.update(o)
            for k, v in st.items(): tot[k] = tot.get(k, 0) + v
    log('paving on the drawn shore (m, non-bridge, inside each block): ' + ', '.join(f'{k} {v:.0f}' for k, v in tot.items()) +
        f' ({time.time() - t0:.0f} s)')
    if not cut: return tot
    h = bytearray(open(in_path, 'rb').read(64))
    index = np.zeros((NBLK * NBLK, 2), '<u4'); data = bytearray(); nl = npts = 0
    for (xb, zb), recs in sorted(blocks.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        rr = []
        for kd, w, fl, xy in recs:
            q = np.round(xy / TEX * paving.UNIT).astype(int)
            dd = [tuple(q[0])] + [tuple(b) for a, b in zip(q, q[1:]) if tuple(b) != tuple(a)]
            if len(dd) < 2: continue
            rr.append(struct.pack('<BBBBHH', kd, int(round(w * 10)), fl, 0, len(dd), 0) + b''.join(struct.pack('<hh', x, y) for x, y in dd))
            nl += 1; npts += len(dd)
        if not rr: continue
        raw = struct.pack('<I', len(rr)) + b''.join(rr)
        z = struct.pack('<I', len(raw)) + zlib.compress(raw, 9)
        index[zb * NBLK + xb] = (len(data), len(z)); data += z
    struct.pack_into('<2I', h, 28, nl, npts)
    with open(out_path, 'wb') as f:
        f.write(h); f.write(index.tobytes()); f.write(data)
    log(f'wrote {out_path}: {nl} block lines, {npts} points')
    return tot


def view(xb0, zb0, n, out):
    sm = ShoreMap(os.environ.get('SHORE_LUC', '/home/user/sgw/out/bob-terrain/bobluc1.bin'))
    im = np.zeros((256 * n, 256 * n, 3), np.uint8)
    for dz in range(n):
        for dx in range(n):
            xb, zb = xb0 + dx, zb0 + dz
            sea, inw, sand, chalk = [m[PAD:-PAD, PAD:-PAD] for m in sm.masks(xb, zb)]
            c = np.full((256, 256, 3), (150, 180, 110), np.uint8)
            c[sand] = (230, 210, 140); c[chalk] = (250, 250, 250); c[inw] = (60, 110, 200); c[sea] = (30, 50, 120)
            b = np.kron(sm.band_cells(xb, zb), np.ones((4, 4), bool))
            c[b & ~sea & ~inw] = (c[b & ~sea & ~inw] * 0.6 + np.array([200, 60, 60]) * 0.4).astype(np.uint8)
            r0 = (n - 1 - dz) * 256; im[r0:r0 + 256, dx * 256:dx * 256 + 256] = c
    Image.fromarray(im).save(out); print(out)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'check':
        nl = int(a[a.index('--list') + 1]) if '--list' in a else 40
        out = a[a.index('--out') + 1] if '--out' in a else None
        check(a[1], nl, out)
    elif a and a[0] == 'band':
        st = band_file(a[1], a[2], a[3] if len(a) > 3 else os.environ.get('SHORE_LUC', '/home/user/sgw/out/bob-terrain/bobluc1.bin'))
        json.dump(st, open(a[2] + '.shore.json', 'w'), indent=1)
    elif a and a[0] in ('pavecut', 'pavecheck'):
        luc = os.environ.get('SHORE_LUC', '/home/user/sgw/out/bob-terrain/bobluc1.bin')
        tot = pave_cut(a[1], a[2] if a[0] == 'pavecut' else None, luc, cut=a[0] == 'pavecut')
        if a[0] == 'pavecut': json.dump(tot, open(a[2] + '.shore.json', 'w'), indent=1)
    elif a and a[0] == 'view':
        view(int(a[1]), int(a[2]), int(a[3]), a[4])
    else:
        print(__doc__ if __doc__ else open(__file__).read().split('\nimport')[0]); sys.exit(2)
