#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math, os, sys, struct
import numpy as np
from scipy import ndimage
from scipy.spatial import cKDTree

STEP = 5.12
BLOCK = 1310.72
RAY_IN = 400.0
BEACH = 18.0
MIN_FACE = 8.0
GENTLE = 200.0
TAPER = 40.0
BRIDGE = 500.0
DIVE = 300
FALL = 0.35
CHUNK = 2500.0
MARGIN = 520.0
AT_SEA, AT_STREAM = 20, 21


def stations(td):
    runs = []
    for fn, want in (('bobclf1.txt', 'chalkface'), ('bobmrk1.txt', 'chalk cliff')):
        cur, key = [], None
        U = V = H = 0.0
        for line in open(os.path.join(td, fn), encoding='utf-8', errors='replace'):
            if line.startswith('landmark '):
                p = line.split(); U, V, H = float(p[2]), float(p[3]), float(p[4]); k = p[1].rsplit('_', 1)[0]
                if k != key and cur: runs.append((key, cur)); cur = []
                key = k
            elif line.startswith('part box ') and want in line:
                p = line.split(); x, z, hd = float(p[2]), float(p[4]), float(p[8])
                th = math.radians(H); c, s = math.cos(th), math.sin(th)
                pt = (U + c * x + s * z, V - s * x + c * z, H + hd)
                if cur:
                    gap = math.hypot(pt[0] - cur[-1][0], pt[1] - cur[-1][1])
                    if 60.0 < gap <= BRIDGE:
                        q0 = cur[-1]; nn = int(gap // 20.0)
                        db = (pt[2] - q0[2] + 180.0) % 360.0 - 180.0
                        for k in range(1, nn):
                            t = k / nn
                            cur.append((q0[0] + (pt[0] - q0[0]) * t, q0[1] + (pt[1] - q0[1]) * t, q0[2] + db * t))
                    elif gap > BRIDGE:
                        runs.append((key, cur)); cur = []
                cur.append(pt)
        if cur: runs.append((key, cur))
    return [(k, np.array(r, float)) for k, r in runs if len(r) >= 5]


def load_ground(path):
    b = open(path, 'rb').read(); assert b[:8] == b'BOBGND1\0', 'not a BOB_DUMP_GROUND file'
    n = struct.unpack_from('<i', b, 8)[0]; p = 12; out = {}
    for _ in range(n):
        xb, zb = struct.unpack_from('<2i', b, p); p += 8
        h = np.frombuffer(b, '<i4', 65536, p).reshape(256, 256); p += 262144
        t = np.frombuffer(b, 'u1', 65536, p).reshape(256, 256); p += 65536
        out[(xb, zb)] = (h, t)
    return out


class Window:
    def __init__(self, G, I0, J0, I1, J1):
        self.I0, self.J0 = I0, J0
        self.h = np.full((J1 - J0, I1 - I0), np.nan, np.float64); self.t = np.full((J1 - J0, I1 - I0), AT_SEA, np.uint8)
        for xb in range(I0 // 256, (I1 - 1) // 256 + 1):
            for zb in range(J0 // 256, (J1 - 1) // 256 + 1):
                g = G.get((xb, zb))
                if g is None: continue
                a0, b0 = xb * 256, zb * 256
                ia, ib = max(a0, I0), min(a0 + 256, I1); ja, jb = max(b0, J0), min(b0 + 256, J1)
                self.h[ja - J0:jb - J0, ia - I0:ib - I0] = g[0][ja - b0:jb - b0, ia - a0:ib - a0] / 100.0
                self.t[ja - J0:jb - J0, ia - I0:ib - I0] = g[1][ja - b0:jb - b0, ia - a0:ib - a0] & 31
        self.known = ~np.isnan(self.h)
        self.h[~self.known] = 0.0
        water = (self.t == AT_SEA) | ~self.known
        self.D = ndimage.distance_transform_edt(~water) * STEP
        Ds = ndimage.gaussian_filter(self.D, 2.0)
        gy, gx = np.gradient(Ds)
        self.head = (np.round(np.arctan2(gx, gy) / (2 * math.pi) * 64).astype(int)) & 63

    def at(self, u, v, a):
        i = np.clip(np.round(np.asarray(u) / STEP).astype(int) - self.I0, 0, a.shape[1] - 1)
        j = np.clip(np.round(np.asarray(v) / STEP).astype(int) - self.J0, 0, a.shape[0] - 1)
        return a[j, i]


def noise(I, J, cell, seed):
    def h(a, b):
        x = (a.astype(np.int64) * 374761393 + b.astype(np.int64) * 668265263 + seed * 2654435761) & 0xFFFFFFFF
        x = ((x ^ (x >> 13)) * 1274126177) & 0xFFFFFFFF
        return ((x ^ (x >> 16)) & 0xFFFF) / 32767.5 - 1.0
    a, b = np.floor_divide(I, cell), np.floor_divide(J, cell)
    fx, fy = (I - a * cell) / cell, (J - b * cell) / cell
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    return (h(a, b) * (1 - fx) * (1 - fy) + h(a + 1, b) * fx * (1 - fy) + h(a, b + 1) * (1 - fx) * fy + h(a + 1, b + 1) * fx * fy)


def station_fields(W, S):
    th = np.radians(S[:, 2]); n = np.stack([np.cos(th), -np.sin(th)], 1)
    d = np.arange(-150.0, RAY_IN + 0.1, STEP / 2)
    out = []
    for k in range(len(S)):
        u = S[k, 0] + n[k, 0] * d; v = S[k, 1] + n[k, 1] * d
        land = W.at(u, v, W.D) > 0
        e0 = None
        for q in range(0, len(d) - 12):
            if d[q] > 150: break
            if land[q:q + 12].all(): e0 = d[q]; break
        if e0 is None: out.append((S[k, 0], S[k, 1], 0.0, 1e9, 0.0)); continue
        eu, ev = S[k, 0] + n[k, 0] * e0, S[k, 1] + n[k, 1] * e0
        dd = np.arange(0.0, RAY_IN + 0.1, STEP / 2)
        g = W.at(eu + n[k, 0] * dd, ev + n[k, 1] * dd, W.h)
        foot = float(np.median(g[(dd >= 5) & (dd <= 30)]))
        gs = ndimage.uniform_filter1d(g, 9, mode='nearest')
        sl = np.gradient(gs, dd)
        steep = np.nonzero(sl > 0.15)[0]
        if len(steep) == 0:
            q = int(np.argmax(np.where(dd <= GENTLE, g, -1e9))); T, dl = float(g[q]), float(dd[q])
        else:
            ease = np.nonzero((sl < 0.06) & (np.arange(len(dd)) > steep[0]))[0]
            q = int(ease[0]) if len(ease) else len(dd) - 1
            q = int(np.argmax(g[:q + 1]))
            T, dl = float(g[q]), float(dd[q])
        out.append((eu, ev, T, dl, foot))
    F = np.array(out, float)
    return F, n


def smooth_run(F, step_m):
    from scipy.ndimage import median_filter, gaussian_filter1d
    T = gaussian_filter1d(median_filter(F[:, 2], 5, mode='nearest'), 2.0, mode='nearest')
    dl = gaussian_filter1d(median_filter(np.minimum(F[:, 3], RAY_IN), 5, mode='nearest'), 3.0, mode='nearest')
    foot = gaussian_filter1d(median_filter(F[:, 4], 5, mode='nearest'), 2.0, mode='nearest')
    L = np.concatenate([[0], np.cumsum(np.hypot(np.diff(F[:, 0]), np.diff(F[:, 1])))])
    end = np.minimum(L, L[-1] - L)
    f = np.clip(end / TAPER, 0, 1); f = f * f * (3 - 2 * f)
    T = foot + (T - foot) * f
    T = np.minimum(T, 165.0)
    ok = (T - foot) >= MIN_FACE
    r = np.minimum(0.04, 0.12 * (T - foot) / np.maximum(dl - BEACH, 10.0))
    return T, dl, foot, r, ok


class Out:
    def __init__(self):
        self.blocks = {}

    def put(self, I, J, M, F):
        I = np.asarray(I, np.int64); J = np.asarray(J, np.int64); M = np.asarray(M, np.int64); F = np.asarray(F, np.uint8)
        for ox in (0, 1):
            for oz in (0, 1):
                m = np.ones(len(I), bool)
                if ox: m &= (I % 256) == 0
                if oz: m &= (J % 256) == 0
                xb = I[m] // 256 - ox; zb = J[m] // 256 - oz
                a = I[m] - xb * 256; c = J[m] - zb * 256
                Mm, Fm = M[m], F[m]
                keys = xb * 4096 + zb
                for key in np.unique(keys):
                    q = keys == key
                    kb = (int(key // 4096), int(key % 4096))
                    b = self.blocks.get(kb)
                    if b is None:
                        b = self.blocks[kb] = (np.zeros((257, 257), np.int32), np.full((257, 257), 255, np.uint8))
                    aa, cc, mm, ff = a[q], c[q], Mm[q], Fm[q]
                    old = b[1][cc, aa]; oldM = b[0][cc, aa]
                    newtop = (ff & 0x80) != 0; oldtop = (old != 255) & ((old & 0x80) != 0)
                    take = (old == 255) | (newtop & ~oldtop) | ((newtop == oldtop) & (mm > oldM))
                    b[0][cc[take], aa[take]] = mm[take]; b[1][cc[take], aa[take]] = ff[take]


def rasterize(G, run_id, S, out, stats, log):
    W0 = None
    L = np.concatenate([[0], np.cumsum(np.hypot(np.diff(S[:, 0]), np.diff(S[:, 1])))])
    nch = max(1, int(math.ceil(L[-1] / CHUNK)))
    Fs, ns = [], []
    bounds = [(int(np.searchsorted(L, c * CHUNK)), int(np.searchsorted(L, (c + 1) * CHUNK))) for c in range(nch)]
    bounds = [(a, max(b, a + 1)) for a, b in bounds if a < len(S)]
    wins = []
    for a, b in bounds:
        P = S[a:b]
        u0, u1 = P[:, 0].min() - MARGIN, P[:, 0].max() + MARGIN; v0, v1 = P[:, 1].min() - MARGIN, P[:, 1].max() + MARGIN
        W = Window(G, int(u0 // STEP), int(v0 // STEP), int(u1 // STEP) + 1, int(v1 // STEP) + 1)
        F, n = station_fields(W, P); Fs.append(F); ns.append(n); wins.append(W)
    F = np.concatenate(Fs); n = np.concatenate(ns)
    T, dl, foot, r, ok = smooth_run(F, 20.0)
    tvec = np.stack([n[:, 1], -n[:, 0]], 1)
    E = F[:, :2]
    tree = cKDTree(E)
    stats[run_id] = stats.get(run_id, []) + [(T[k] - foot[k]) for k in range(len(T)) if ok[k]]
    for (a, b), W in zip(bounds, wins):
        H, Wd = W.h, W.D
        ny, nx = H.shape
        JJ, II = np.mgrid[W.J0:W.J0 + ny, W.I0:W.I0 + nx]
        u = II * STEP; v = JJ * STEP
        dist, idx = tree.query(np.stack([u.ravel(), v.ravel()], 1), k=6, distance_upper_bound=600.0)
        own = (idx[:, 0] >= a) & (idx[:, 0] < b)
        sel = np.nonzero(own)[0]
        if len(sel) == 0: continue
        idx = idx[sel]; dist = dist[sel]
        valid = np.isfinite(dist)
        idc = np.where(valid, idx, 0)
        pu = u.ravel()[sel][:, None]; pv = v.ravel()[sel][:, None]
        dpar = (pu - E[idc, 0]) * tvec[idc, 0] + (pv - E[idc, 1]) * tvec[idc, 1]
        dperp = (pu - E[idc, 0]) * n[idc, 0] + (pv - E[idc, 1]) * n[idc, 1]
        w = np.exp(-dpar ** 2 / (2 * 15.0 ** 2)) * valid * (dperp > -80.0) * ok[idc]
        sw = w.sum(1)
        live = sw > 1e-3
        sw1 = np.where(live, sw, 1.0)
        Tp = (w * T[idc]).sum(1) / sw1; dlp = (w * dl[idc]).sum(1) / sw1
        fp = (w * foot[idc]).sum(1) / sw1; rp = (w * r[idc]).sum(1) / sw1
        cov = np.clip(sw / 1.2, 0, 1); cov = cov * cov * (3 - 2 * cov)
        Tp = fp + (Tp - fp) * cov
        Iv, Jv = II.ravel()[sel], JJ.ravel()[sel]
        g = H.ravel()[sel]; D = Wd.ravel()[sel]; hd = W.head.ravel()[sel]
        known = W.known.ravel()[sel]
        bw = np.clip(BEACH + 5.0 * noise(Iv, Jv, 8, 11) + 3.5 * noise(Iv, Jv, 3, 12) + 2.0 * noise(Iv, Jv, 2, 13), 8.0, 32.0)
        P = Tp - rp * np.maximum(0.0, dlp - D) - FALL * np.maximum(0.0, D - dlp)
        top = live & known & (D >= bw) & (P >= g + 0.3) & (Tp - fp >= MIN_FACE)
        tg = np.zeros((ny, nx), bool); tg.ravel()[sel[top]] = True
        tg = ndimage.binary_opening(tg, np.ones((3, 3), bool))
        tg = ndimage.binary_closing(tg, np.ones((3, 3), bool))
        top = tg.ravel()[sel] & live & known & (D > 0) & (Tp - fp >= MIN_FACE)
        foot_ = live & ~top & (D < bw)
        low = np.where(live & ~foot_ & np.isfinite(P), np.minimum(g, P), g)
        M = np.where(top, np.round(P * 100), np.round(low * 100) - DIVE).astype(np.int64)
        Fl = (np.where(top, 0x80, 0) | np.where(foot_, 0x40, 0) | (hd & 63)).astype(np.uint8)
        topgrid = np.zeros((ny, nx), bool); topgrid.ravel()[sel[top]] = True
        keepgrid = ndimage.binary_dilation(topgrid, np.ones((3, 3), bool))
        keep = keepgrid.ravel()[sel] & live
        out.put(Iv[keep], Jv[keep], M[keep], Fl[keep])
    log(f'{run_id}: {len(S)} stations, {L[-1] / 1000:.1f} km, cliff at {ok.sum()} stations, height over the foot median '
        f'{np.median((T - foot)[ok]) if ok.any() else 0:.0f} m, max {(T - foot).max():.0f} m')


def write(out, path):
    blocks = sorted(out.blocks)
    body = bytearray(); index = []
    for key in blocks:
        h, f = out.blocks[key]
        if not ((f != 255) & ((f & 0x80) != 0)).any(): continue
        runs = []
        for j in range(257):
            row = f[j] != 255
            i = 0
            while i < 257:
                if not row[i]: i += 1; continue
                i0 = i
                while i < 257 and row[i]: i += 1
                runs.append((j, i0, i - i0))
        blk = bytearray(struct.pack('<I', len(runs)))
        for j, i0, nn in runs:
            blk += struct.pack('<3H', j, i0, nn)
            blk += np.clip(h[j, i0:i0 + nn], -32768, 32767).astype('<i2').tobytes()
            blk += f[j, i0:i0 + nn].astype('u1').tobytes()
        index.append((key[0], key[1], len(body), len(blk)))
        body += blk
    hdr = b'BOBCLF2\0' + struct.pack('<2I', 1, len(index))
    idx = b''.join(struct.pack('<2h2I', a, b, 16 + 12 * len(index) + o, s) for a, b, o, s in index)
    open(path, 'wb').write(hdr + idx + bytes(body))
    return len(index), len(body)


def main(argv):
    if argv[1] == '--blocks':
        bl = set()
        for _, S in stations(argv[2]):
            for u, v, _h in S:
                bx, bz = int(u // BLOCK), int(v // BLOCK)
                for dx in (-1, 0, 1):
                    for dz in (-1, 0, 1): bl.add((bx + dx, bz + dz))
        open(argv[3], 'w').write(''.join(f'{a} {b}\n' for a, b in sorted(bl)))
        print(len(bl), 'blocks'); return
    G = load_ground(argv[1]); runs = stations(argv[2])
    out = Out(); stats = {}
    for rid, S in runs:
        rasterize(G, rid, S, out, stats, print)
    nb, nbytes = write(out, argv[3])
    print(f'wrote {argv[3]}: {nb} blocks, {nbytes} bytes of runs')


if __name__ == '__main__':
    main(sys.argv)
