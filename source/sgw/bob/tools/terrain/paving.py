#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, json, struct, math, time, zlib
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from streets import rdp, clip_seg

NBLK = 512
BLOCK_M = 1310.72
WORLD = NBLK * BLOCK_M
TEX_M = BLOCK_M / 256.0
UNIT = 16
MARGIN_T = 10.0

HW = {1: 5.5, 2: 4.5, 3: 3.5}
STREET_W = {1: 10.0, 2: 8.0, 3: 6.0}
RURAL_W = {1: 7.5, 2: 6.5, 4: 4.5, 5: 3.5, 6: 5.0}




def log(t0, *a):
    print(f'[{time.time() - t0:6.0f} s]', *a, flush=True)

BOX = None


def load_bld(path):
    nv = int(np.fromfile(path, '<u4', 1, offset=12)[0]) or 8
    a = np.fromfile(path, '<f4', offset=16).reshape(-1, nv)
    if BOX:
        a = a[(a[:, 0] >= BOX[0]) & (a[:, 0] < BOX[2]) & (a[:, 1] >= BOX[1]) & (a[:, 1] < BOX[3])]
    return a




def cut_line(P, A, a0, a1):
    inner = (A > a0) & (A < a1)
    AA = np.concatenate([[a0], A[inner], [a1]])
    return np.stack([np.interp(AA, A, P[:, 0]), np.interp(AA, A, P[:, 1])], 1)


class Raster:
    def __init__(self, luc_path, atmap_path, afg):
        from build_raster import Reader
        self.luc = Reader(luc_path) if luc_path and os.path.exists(luc_path) else None
        self.cache = {}
        self.afkeys = afg if afg is not None and len(afg) else None

    def luc_block(self, xb, zb):
        k = (xb, zb)
        if k not in self.cache:
            if len(self.cache) > 4000:
                self.cache.clear()
            self.cache[k] = self.luc.block(xb, zb) if self.luc else None
        return self.cache[k]

    def water(self, P):
        out = np.zeros(len(P), bool)
        if self.luc is not None and len(P):
            xb = np.floor(P[:, 0] / BLOCK_M).astype(np.int64); zb = np.floor(P[:, 1] / BLOCK_M).astype(np.int64)
            key = zb * NBLK + xb
            o = np.argsort(key, kind='stable'); ks = key[o]
            starts = np.concatenate([[0], np.nonzero(np.diff(ks))[0] + 1, [len(ks)]])
            for s0, s1 in zip(starts[:-1], starts[1:]):
                k0 = int(ks[s0]); bz, bx = divmod(k0, NBLK)
                if not (0 <= bx < NBLK and 0 <= bz < NBLK):
                    continue
                blk = self.luc_block(bx, bz)
                if blk is None:
                    continue
                res = blk.shape[0]; m = o[s0:s1]
                i = np.clip(((P[m, 0] - bx * BLOCK_M) / BLOCK_M * res).astype(int), 0, res - 1)
                j = np.clip(res - 1 - ((P[m, 1] - bz * BLOCK_M) / BLOCK_M * res).astype(int), 0, res - 1)
                c = blk[j, i]
                out[m] = (c == 2) | (c == 3)
        return out

    def airfield(self, P):
        out = np.zeros(len(P), bool)
        if self.afkeys is None or not len(P):
            return out
        gx = np.floor(P[:, 0] / TEX_M).astype(np.int64); gz = np.floor(P[:, 1] / TEX_M).astype(np.int64)
        k = (gx << 20) | gz
        pos = np.clip(np.searchsorted(self.afkeys, k), 0, len(self.afkeys) - 1)
        return self.afkeys[pos] == k


def airfield_keys(afd_path, atmap_path, t0):
    from scipy import ndimage as ndi
    raw = open(afd_path, 'rb').read()
    nf, foff = struct.unpack_from('<II', raw, 12)
    cell = struct.unpack_from('<f', raw, 32)[0]
    at = np.load(atmap_path)['at'] if atmap_path and os.path.exists(atmap_path) else None
    keys = []
    for k in range(nf):
        u0, v0, w, h, moff, mlen = struct.unpack_from('<ffHHII', raw, foff + 40 * k)
        b = np.frombuffer(raw, np.uint8, mlen, moff)
        m = np.repeat(b >> 7, (b & 127).astype(np.int64) + 1)[:w * h].reshape(h, w).astype(bool)
        m = ndi.binary_dilation(m, iterations=3)
        gx0, gz0 = int(round(u0 / cell)), int(round(v0 / cell))
        if at is not None:
            N = at.shape[0]; pxm = WORLD / N; f = int(round(pxm / cell))
            c0, r0 = gx0 // f - 20, gz0 // f - 20; c1, r1 = (gx0 + w) // f + 20, (gz0 + h) // f + 20
            sub = at[N - 1 - r1:N - r0, c0:c1 + 1] & 0x1F
            g = ((sub == 4) | (sub == 30))[::-1]
            lab, nl = ndi.label(g, structure=np.ones((3, 3), bool))
            jj, ii = np.nonzero(m)
            pj = (gz0 + jj) // f - r0; pi = (gx0 + ii) // f - c0
            okp = (pj >= 0) & (pi >= 0) & (pj < g.shape[0]) & (pi < g.shape[1])
            hit = np.unique(lab[pj[okp], pi[okp]]); hit = hit[hit > 0]
            if len(hit):
                gj, gi = np.nonzero(np.isin(lab, hit))
                for dz in range(f):
                    for dx in range(f):
                        keys.append((((c0 + gi) * f + dx).astype(np.int64) << 20) | ((r0 + gj) * f + dz))
        jj, ii = np.nonzero(m)
        keys.append(((gx0 + ii).astype(np.int64) << 20) | (gz0 + jj))
    out = np.unique(np.concatenate(keys)) if keys else np.zeros(0, np.int64)
    log(t0, f'airfield ground: {nf} airfields, {len(out)} cells of 5.12 m ({len(out) * cell * cell / 1e6:.0f} km2)')
    return out


def runs(mask):
    if not mask.any():
        return []
    d = np.diff(np.concatenate([[0], mask.astype(np.int8), [0]]))
    return list(zip(np.nonzero(d == 1)[0], np.nonzero(d == -1)[0]))


def resample(P, step):
    seg = np.hypot(*np.diff(P, axis=0).T); A = np.concatenate([[0.0], np.cumsum(seg)])
    n = max(2, int(math.ceil(A[-1] / step)) + 1)
    S = np.linspace(0.0, A[-1], n)
    return np.stack([np.interp(S, A, P[:, 0]), np.interp(S, A, P[:, 1])], 1), S, A


def seg_hits_boxes(p, q, boxes, grow=1.5):
    for cx, cy, ax, ay, hf, hd in boxes:
        L = math.hypot(q[0] - p[0], q[1] - p[1]); n = max(2, int(L) + 1)
        t = np.linspace(0, 1, n)
        x = p[0] + t * (q[0] - p[0]) - cx; y = p[1] + t * (q[1] - p[1]) - cy
        if np.any((np.abs(x * ax + y * ay) < hf + grow) & (np.abs(-x * ay + y * ax) < hd + grow)):
            return True
    return False

def street_lines(path):
    f = open(path, 'rb'); h = f.read(64)
    data_off = struct.unpack_from('<I', h, 40)[0]
    f.seek(64); idx = np.frombuffer(f.read(NBLK * NBLK * 8), '<u4').reshape(-1, 2)
    acc = {}
    for e in np.nonzero(idx[:, 1])[0]:
        zb, xb = divmod(int(e), NBLK)
        if BOX and not (BOX[0] - BLOCK_M <= xb * BLOCK_M <= BOX[2] and BOX[1] - BLOCK_M <= zb * BLOCK_M <= BOX[3]):
            continue
        f.seek(data_off + int(idx[e, 0])); b = zlib.decompress(f.read(int(idx[e, 1]))[4:])
        n = struct.unpack_from('<I', b, 0)[0]; p = 4
        for _ in range(n):
            c, fl, np_, lid, a0 = struct.unpack_from('<BBHIf', b, p); p += 12
            xy = np.frombuffer(b, '<i2', 2 * np_, p).reshape(-1, 2).astype(float) / 16.0 + [xb * BLOCK_M, zb * BLOCK_M]; p += 4 * np_
            arc = a0 + np.concatenate([[0.0], np.cumsum(np.hypot(*np.diff(xy, axis=0).T))])
            acc.setdefault(lid, [c, fl, []])[2].append((arc, xy))
    out = []
    for lid in sorted(acc):
        c, fl, pcs = acc[lid]
        pcs.sort(key=lambda t: t[0][0])
        run_a, run_p = [], []
        end = -1e18
        for arc, xy in pcs:
            if run_a and arc[0] > end + 0.5:
                last = run_p[-1][-1] if run_a[-1][-1] >= end - 1e-6 else max(zip(run_a, run_p), key=lambda t: t[0][-1])[1][-1]
                gap = arc[0] - end
                if not (gap <= 60.0 and np.hypot(*(xy[0] - last)) >= 0.8 * gap):
                    out.append(_merge(run_a, run_p, c, fl)); run_a, run_p = [], []
            run_a.append(arc); run_p.append(xy); end = max(end, arc[-1])
        if run_a:
            out.append(_merge(run_a, run_p, c, fl))
    return [o for o in out if o is not None]


def _merge(run_a, run_p, c, fl):
    A = np.concatenate(run_a); P = np.concatenate(run_p)
    o = np.argsort(A, kind='stable'); A = A[o]; P = P[o]
    keep = np.concatenate([[True], np.diff(A) > 0.05])
    A = A[keep]; P = P[keep]
    if len(P) < 2 or A[-1] - A[0] < 1.0:
        return None
    if BOX and not ((P[:, 0] >= BOX[0]) & (P[:, 0] < BOX[2]) & (P[:, 1] >= BOX[1]) & (P[:, 1] < BOX[3])).any():
        return None
    return (P, int(c), int(fl) & 1)


def map_lines(path):
    rd = json.load(open(path))
    out = []
    for ln in rd['lines']:
        P = np.asarray(ln['pts'], float)
        if len(P) < 2:
            continue
        if BOX and not ((P[:, 0] >= BOX[0]) & (P[:, 0] < BOX[2]) & (P[:, 1] >= BOX[1]) & (P[:, 1] < BOX[3])).any():
            continue
        out.append((P, 1 if ln['class'] == 'main' else 2, 1 if ln.get('bridge') else 0))
    return out


def game_lines(gamedir, t0):
    import gamemap
    gm = gamemap.GameMap(gamedir)
    out = []
    for zb in range(NBLK):
        if BOX and not (BOX[1] - BLOCK_M <= zb * BLOCK_M <= BOX[3]):
            continue
        for g in range(8):
            off, ln = gm.ind[((zb & 0x1FF) << 3) + (g & 7)]
            if ln == 0:
                continue
            p = off; end = off + ln
            for i in range(64):
                if p >= end:
                    break
                lines = []
                try:
                    polys, p, st = gamemap.decode_block(gm.dat, p, lines)
                except (gamemap.DecodeError, IndexError):
                    break
                xb = g * 64 + i
                if BOX and not (BOX[0] - BLOCK_M <= xb * BLOCK_M <= BOX[2]):
                    continue
                for rt, pts in lines:
                    if rt not in (128, 129, 130) or len(pts) < 2:
                        continue
                    q = np.asarray(pts, float)
                    P = np.stack([xb * BLOCK_M + q[:, 0] * TEX_M, (zb + 1) * BLOCK_M - q[:, 1] * TEX_M], 1)
                    out.append((P, {128: 1, 129: 2, 130: 3}[rt], 0))
    log(t0, f'game roads: {len(out)} lines')
    return out

SRC_STREET, SRC_MAP, SRC_GAME = 0, 1, 2
STEP = 8.0
THROUGH = os.environ.get('PAVING_THROUGH', '1') != '0'


def build(out, bld_path, str_path, roads_path, gamedir, luc_path, afd_path, atmap_path):
    from scipy.spatial import cKDTree
    from scipy.sparse import csr_matrix
    from scipy.sparse.csgraph import dijkstra, connected_components
    t0 = time.time()
    B = load_bld(bld_path)
    log(t0, f'{len(B)} buildings ({int((B[:, 7] > 0).sum())} in farmsteads)')
    afg = airfield_keys(afd_path, atmap_path, t0) if afd_path and os.path.exists(afd_path) else None
    R = Raster(luc_path, None, afg)
    W = []
    for P, c, fl in street_lines(str_path):
        W.append((P, SRC_STREET, c, fl))
    for P, c, fl in map_lines(roads_path):
        W.append((P, SRC_MAP, c, fl))
    if gamedir:
        for P, c, fl in game_lines(gamedir, t0):
            W.append((P, SRC_GAME, c, fl))
    log(t0, f'ways: {sum(1 for w in W if w[1] == 0)} street lines, {sum(1 for w in W if w[1] == 1)} map roads, '
            f'{sum(1 for w in W if w[1] == 2)} game roads')

    SX, SY, SWAY, SARC, TX, TY = [], [], [], [], [], []
    wfirst = np.zeros(len(W), np.int64); wlast = np.zeros(len(W), np.int64); n = 0
    WA = []
    for wi, (P, src, c, fl) in enumerate(W):
        seg = np.hypot(*np.diff(P, axis=0).T); A = np.concatenate([[0.0], np.cumsum(seg)]); WA.append(A)
        k = max(2, int(math.ceil(A[-1] / STEP)) + 1)
        a = np.linspace(0.0, A[-1], k)
        x = np.interp(a, A, P[:, 0]); y = np.interp(a, A, P[:, 1])
        tx = np.gradient(x); ty = np.gradient(y); tl = np.maximum(np.hypot(tx, ty), 1e-9)
        SX.append(x); SY.append(y); SWAY.append(np.full(k, wi)); SARC.append(a); TX.append(tx / tl); TY.append(ty / tl)
        wfirst[wi] = n; wlast[wi] = n + k - 1; n += k
    SX = np.concatenate(SX); SY = np.concatenate(SY); SWAY = np.concatenate(SWAY); SARC = np.concatenate(SARC)
    TX = np.concatenate(TX); TY = np.concatenate(TY)
    S = np.stack([SX, SY], 1)
    wsrc = np.array([w[1] for w in W]); wcls = np.array([w[2] for w in W]); wbr = np.array([w[3] for w in W])
    ssrc = wsrc[SWAY]; scls = wcls[SWAY]; sbr = wbr[SWAY]
    log(t0, f'{len(S)} samples')

    valid = np.ones(len(S), bool)
    st_idx = np.nonzero(ssrc == SRC_STREET)[0]
    t_st = cKDTree(S[st_idx]) if len(st_idx) else None
    mp = np.nonzero(ssrc == SRC_MAP)[0]
    if t_st is not None and len(mp):
        d, _ = t_st.query(S[mp], distance_upper_bound=22.0); valid[mp[np.isfinite(d)]] = False
    gmi = np.nonzero(ssrc == SRC_GAME)[0]
    if len(gmi):
        better = np.nonzero(((ssrc == SRC_STREET) | (ssrc == SRC_MAP)) & valid)[0]
        d, _ = cKDTree(S[better]).query(S[gmi], distance_upper_bound=30.0); valid[gmi[np.isfinite(d)]] = False
    FA, FW = [], []
    for wi in range(len(W)):
        A = WA[wi]
        fa = np.arange(0.0, A[-1] + 1e-9, 2.0)
        FA.append(fa); FW.append(np.full(len(fa), wi, np.int64))
    FA = np.concatenate(FA); FWAY = np.concatenate(FW)
    FX = np.empty(len(FA)); FY = np.empty(len(FA))
    fstart = np.concatenate([[0], np.nonzero(np.diff(FWAY))[0] + 1, [len(FWAY)]])
    for f0, f1 in zip(fstart[:-1], fstart[1:]):
        wi = FWAY[f0]; P = W[wi][0]; A = WA[wi]
        FX[f0:f1] = np.interp(FA[f0:f1], A, P[:, 0]); FY[f0:f1] = np.interp(FA[f0:f1], A, P[:, 1])
    FP = np.stack([FX, FY], 1)
    fwet = R.water(FP); faf = R.airfield(FP)
    del FX, FY
    bridge_s = sbr.astype(bool).copy()
    cnt = {'water_cut': 0, 'tunnel': 0, 'bridged': 0}
    def mark(wi, a0, a1, arr, val):
        a, b = wfirst[wi], wlast[wi] + 1
        m = (SARC[a:b] >= a0 - STEP) & (SARC[a:b] <= a1 + STEP)
        arr[a:b][m] = val
    for (f0, f1) in zip(fstart[:-1], fstart[1:]):
        wi = FWAY[f0]
        if fwet[f0:f1].any():
            for r0, r1 in runs(fwet[f0:f1]):
                L = (r1 - r0) * 2.0
                if L <= 12.0:
                    continue
                a0, a1 = FA[f0 + r0], FA[f0 + r1 - 1]
                if W[wi][3]:
                    if L > 350.0:
                        mark(wi, a0, a1, valid, False); cnt['tunnel'] += 1
                    continue
                if W[wi][2] in (1, 2) and L <= 120.0 and r0 > 0 and r1 < f1 - f0:
                    mark(wi, a0, a1, bridge_s, True); cnt['bridged'] += 1
                    continue
                mark(wi, a0, a1, valid, False); cnt['water_cut'] += 1
        if faf[f0:f1].any():
            for r0, r1 in runs(faf[f0:f1]):
                a, b = wfirst[wi], wlast[wi] + 1
                m = (SARC[a:b] >= FA[f0 + r0] - STEP) & (SARC[a:b] <= FA[f0 + r1 - 1] + STEP)
                valid[a:b][m] = False
    onaf = R.airfield(S)
    valid &= ~onaf
    del FP, FA, FWAY, fwet, faf
    bt = cKDTree(B[:, :2])
    halfw = np.where(ssrc == SRC_STREET, np.where(scls == 1, 5.0, np.where(scls == 2, 4.0, 3.0)),
                     np.where(scls == 1, RURAL_W[1] * 0.5, np.where(scls == 2, RURAL_W[2] * 0.5, RURAL_W[4] * 0.5))) + 0.3
    need = np.where(ssrc == SRC_STREET, halfw, 12.0)
    near_bld = np.zeros(len(S), bool)
    seg_ok = np.concatenate([SWAY[1:] == SWAY[:-1], [False]])
    for t in (0.0, 0.25, 0.5, 0.75):
        cand = np.nonzero(valid & (seg_ok | (t == 0.0)))[0]
        nxt = np.minimum(cand + 1, len(S) - 1)
        P = S[cand] + t * (S[nxt] - S[cand]) * seg_ok[cand][:, None]
        dk, ik = bt.query(P, k=10, distance_upper_bound=30.0)
        for k in range(dk.shape[1]):
            ok = np.isfinite(dk[:, k]); ii = np.nonzero(ok)[0]; j = ik[ii, k]
            x = P[ii, 0] - B[j, 0]; y = P[ii, 1] - B[j, 1]; ax = np.sin(B[j, 2]); ay = np.cos(B[j, 2])
            da = np.maximum(np.abs(x * ax + y * ay) - B[j, 4] * 0.5, 0); db_ = np.maximum(np.abs(-x * ay + y * ax) - B[j, 3] * 0.5, 0)
            hit = cand[ii[np.hypot(da, db_) < need[cand[ii]]]]
            near_bld[hit] = True
            if t > 0.0:
                near_bld[np.minimum(hit + 1, len(S) - 1)[seg_ok[hit]]] = True
    valid &= ~near_bld
    log(t0, f'samples too near a building (streets: their strip; map and game roads: 12 m): {int(near_bld.sum())}')
    log(t0, f'usable samples {int(valid.sum())} of {len(S)}; {cnt}; on airfield ground {int(onaf.sum())}')

    houses = np.nonzero((B[:, 7] == 0) & np.isin(B[:, 6].astype(int), (1, 2, 3, 7)))[0]
    HB = B[houses]
    served_arc = np.full(len(houses), np.nan); served_s = np.full(len(houses), -1, np.int64)
    if t_st is not None:
        dist, idx = t_st.query(HB[:, :2], k=8, distance_upper_bound=45.0)
        best = np.full(len(houses), np.inf)
        yu = np.sin(HB[:, 2]); yv = np.cos(HB[:, 2])
        for kq in range(idx.shape[1]):
            ok = np.isfinite(dist[:, kq]); ii = np.nonzero(ok)[0]
            s = st_idx[idx[ii, kq]]
            px = HB[ii, 0] - SX[s]; py = HB[ii, 1] - SY[s]
            along = px * TX[s] + py * TY[s]; perp = np.abs(-px * TY[s] + py * TX[s])
            cosr = np.abs(yu[ii] * TX[s] + yv[ii] * TY[s])
            hw = np.where(scls[s] == 1, 5.5, np.where(scls[s] == 2, 4.5, 3.5))
            face = perp - HB[ii, 3] * 0.5
            good = (np.abs(along) <= STEP * 0.5 + 0.5) & (cosr >= 0.9) & (face >= hw - 1.5) & (face <= hw + 16.0) & (perp < best[ii])
            g = ii[good]
            best[g] = perp[good]; served_s[g] = s[good]; served_arc[g] = SARC[s[good]] + along[good]
    asg = served_s >= 0
    log(t0, f'houses fronting a street: {int(asg.sum())} of {len(houses)} ({100.0 * asg.mean():.1f} %)')
    keep = np.zeros(len(S), np.int8)
    hw_way = SWAY[served_s[asg]]
    order = np.argsort(hw_way, kind='stable')
    ws = hw_way[order]; lo = served_arc[asg][order] - HB[asg, 4][order] * 0.5; hi = served_arc[asg][order] + HB[asg, 4][order] * 0.5
    ff = HB[asg, 4][order]
    street_ways = []
    if len(ws):
        uw, fi = np.unique(ws, return_index=True)
        cnt_h = np.diff(np.concatenate([fi, [len(ws)]]))
        smin = np.minimum.reduceat(lo, fi); smax = np.maximum.reduceat(hi, fi); sfr = np.add.reduceat(ff, fi)
        for w, c_, a0, a1, fr_ in zip(uw, cnt_h, smin, smax, sfr):
            if c_ < 2 and fr_ < 15.0:
                continue
            a, b = wfirst[w], wlast[w] + 1
            m = (SARC[a:b] >= a0 - 6.0) & (SARC[a:b] <= a1 + 6.0)
            keep[a:b][m & valid[a:b]] = 1
            street_ways.append(w)
    log(t0, f'paved streets: {len(street_ways)} ways, {int((keep == 1).sum())} samples')

    fac = np.select([keep == 1, (ssrc == SRC_MAP) & (scls == 1), ssrc == SRC_MAP, (ssrc == SRC_GAME) & (scls == 1),
                     (ssrc == SRC_GAME) & (scls == 2), ssrc == SRC_GAME, scls <= 2], [0.6, 0.8, 0.9, 1.0, 1.1, 1.3, 1.0], 1.4)
    e_a = np.nonzero((SWAY[1:] == SWAY[:-1]) & valid[1:] & valid[:-1])[0]
    e_b = e_a + 1
    e_w = (SARC[e_b] - SARC[e_a]) * 0.5 * (fac[e_a] + fac[e_b])
    vi = np.nonzero(valid)[0]
    tv = cKDTree(S[vi])
    pr = tv.query_pairs(6.0, output_type='ndarray')
    pr = vi[pr]
    pr = pr[SWAY[pr[:, 0]] != SWAY[pr[:, 1]]]
    jd = np.hypot(*(S[pr[:, 0]] - S[pr[:, 1]]).T)
    endp = np.nonzero(valid & (np.concatenate([[True], (SWAY[1:] != SWAY[:-1]) | ~valid[:-1]]) |
                               np.concatenate([(SWAY[1:] != SWAY[:-1]) | ~valid[1:], [True]])))[0]
    ce_a, ce_b = [], []
    dd, jj = tv.query(S[endp], k=12, distance_upper_bound=45.0)
    def blocked_s(Pl, grow):
        for i, nb in enumerate(bt.query_ball_point(Pl, 30.0 + grow)):
            for j in nb:
                bx, by = Pl[i, 0] - B[j, 0], Pl[i, 1] - B[j, 1]; ax, ay = math.sin(B[j, 2]), math.cos(B[j, 2])
                if abs(bx * ax + by * ay) < B[j, 4] * 0.5 + grow and abs(-bx * ay + by * ax) < B[j, 3] * 0.5 + grow:
                    return True
        return False
    for r, e in enumerate(endp):
        for k in range(dd.shape[1]):
            if not np.isfinite(dd[r, k]):
                break
            o = vi[jj[r, k]]
            if SWAY[o] != SWAY[e]:
                if dd[r, k] > 3.0:
                    Pl, _, _ = resample(np.array([S[e], S[o]]), 2.0)
                    if blocked_s(Pl, 4.0) or R.water(Pl).sum() * 2.0 > 12.0:
                        continue
                ce_a.append(e); ce_b.append(o); break
    ce_a = np.array(ce_a, np.int64); ce_b = np.array(ce_b, np.int64)
    cd = np.hypot(*(S[ce_a] - S[ce_b]).T) if len(ce_a) else np.zeros(0)
    J_a = np.concatenate([pr[:, 0], ce_a]); J_b = np.concatenate([pr[:, 1], ce_b])
    J_d = np.concatenate([jd, cd])
    J_w = J_d * 2.0 + 5.0
    allA = np.concatenate([e_a, J_a]); allB = np.concatenate([e_b, J_b]); allW = np.concatenate([e_w, J_w])
    GM = csr_matrix((np.concatenate([allW, allW]) + 1e-3, (np.concatenate([allA, allB]), np.concatenate([allB, allA]))), shape=(len(S), len(S)))
    log(t0, f'search graph: {len(e_a)} way edges, {len(pr)} junctions, {len(ce_a)} end joins')

    def group_cells(idx, cs):
        key = (np.floor(B[idx, 0] / cs).astype(np.int64) << 20) | np.floor(B[idx, 1] / cs).astype(np.int64)
        ku, kinv = np.unique(key, return_inverse=True)
        rows, cols = [], []
        for dx, dz in ((1, 0), (0, 1), (1, 1), (1, -1)):
            kk = ku + (dx << 20) + dz
            pos = np.clip(np.searchsorted(ku, kk), 0, len(ku) - 1)
            mm = ku[pos] == kk
            rows.append(np.nonzero(mm)[0]); cols.append(pos[mm])
        rows = np.concatenate(rows); cols = np.concatenate(cols)
        nl, lab = connected_components(csr_matrix((np.ones(len(rows)), (rows, cols)), shape=(len(ku), len(ku))), directed=False)
        return nl, lab[kinv]
    nf = np.nonzero(B[:, 7] == 0)[0]
    ncc, blab = group_cells(nf, 50.0)
    lab_of_bld = np.full(len(B), -1, np.int64); lab_of_bld[nf] = blab
    bcount = np.bincount(blab, minlength=ncc)
    cxs = np.bincount(blab, B[nf, 0], ncc) / np.maximum(1, bcount); cys = np.bincount(blab, B[nf, 1], ncc) / np.maximum(1, bcount)
    src_s = served_s[asg]; src_l = lab_of_bld[houses[asg]]
    ok = keep[src_s] == 1
    src_s = src_s[ok]; src_l = src_l[ok]
    has_st = np.zeros(ncc, bool); has_st[src_l] = True
    is_set = (bcount >= 6) | has_st
    lone = np.nonzero(is_set & ~has_st)[0]
    if len(lone):
        dl, il = tv.query(np.stack([cxs[lone], cys[lone]], 1), distance_upper_bound=400.0)
        okl = np.isfinite(dl)
        src_s = np.concatenate([src_s, vi[il[okl]]]); src_l = np.concatenate([src_l, lone[okl]])
    _, fi = np.unique(src_s, return_index=True); src_s = src_s[fi]; src_l = src_l[fi]
    log(t0, f'places: {int(is_set.sum())} ({len(np.unique(src_l))} reachable), {len(src_s)} source samples')

    D, PRED, SRCN = dijkstra(GM, directed=False, indices=src_s, return_predecessors=True, min_only=True, limit=9000.0)
    lab_arr = np.full(len(S), -1, np.int64); lab_arr[src_s] = src_l
    lab_of = np.full(len(S), -1, np.int64); okn = SRCN >= 0; lab_of[okn] = lab_arr[SRCN[okn]]
    la, lb = lab_of[allA], lab_of[allB]
    m = (la >= 0) & (lb >= 0) & (la != lb)
    pc = D[allA[m]] + allW[m] + D[allB[m]]
    p1 = np.minimum(la[m], lb[m]); p2 = np.maximum(la[m], lb[m])
    o = np.lexsort((pc, p2, p1))
    p1, p2, pc, ua, ub = p1[o], p2[o], pc[o], allA[m][o], allB[m][o]
    fp = np.concatenate([[True], (p1[1:] != p1[:-1]) | (p2[1:] != p2[:-1])])
    p1, p2, pc, ua, ub = p1[fp], p2[fp], pc[fp], ua[fp], ub[fp]
    straight = np.hypot(cxs[p1] - cxs[p2], cys[p1] - cys[p2])
    good = (pc <= 15000.0) & (pc <= 2.5 * straight + 1000.0)
    used_j = set()
    traced = np.zeros(len(S), bool)

    def mark(x):
        while x >= 0 and not traced[x]:
            traced[x] = True
            if keep[x] == 0: keep[x] = 2
            pv = int(PRED[x])
            if pv >= 0 and SWAY[pv] != SWAY[x]:
                used_j.add((min(x, pv), max(x, pv)))
            x = pv
    for u, v in zip(ua[good], ub[good]):
        u = int(u); v = int(v)
        if SWAY[u] != SWAY[v]:
            used_j.add((min(u, v), max(u, v)))
        mark(u); mark(v)
    log(t0, f'place pairs linked: {int(good.sum())} of {len(good)}; link samples {int((keep == 2).sum())}')

    thr_cls = np.zeros(len(S), np.int8)
    if THROUGH:
        thr = (ssrc == SRC_MAP) & valid & (keep == 0)
        keep[thr] = 4; thr_cls[thr] = scls[thr]
        mpa = np.nonzero(ssrc == SRC_MAP)[0]
        nst = 0
        if len(mpa) and t_st is not None:
            d, ii = cKDTree(S[mpa]).query(S[st_idx], distance_upper_bound=22.0)
            hit = np.isfinite(d)
            sx_ = st_idx[hit]; cl_ = scls[mpa[ii[hit]]]
            free = valid[sx_] & (keep[sx_] == 0)
            keep[sx_[free]] = 4; thr_cls[sx_[free]] = cl_[free]; nst = int(free.sum())
        log(t0, f'through routes: {int(thr.sum())} map-road samples ({int(thr.sum()) * STEP / 1000.0:.0f} km), '
                f'{nst} street samples in their place ({nst * STEP / 1000.0:.0f} km)')

    filled = 0
    for rnd in range(3):
      jpart = np.zeros(len(S), bool)
      jk = (keep[J_a] > 0); jpart[J_b[jk]] = True
      jk = (keep[J_b] > 0); jpart[J_a[jk]] = True
      for wi in range(len(W)):
          a, b = wfirst[wi], wlast[wi] + 1
          k = keep[a:b] > 0
          if not k.any() or k.all():
              continue
          kk = np.nonzero(k)[0]
          for i0, i1 in zip(kk[:-1], kk[1:]):
              if i1 - i0 > 1 and (SARC[a + i1] - SARC[a + i0]) <= 120.0 and valid[a + i0:a + i1].all():
                  keep[a + i0 + 1:a + i1] = 3; filled += i1 - i0 - 1
          for end, step in ((kk[0], -1), (kk[-1], 1)):
              j = end + step; run = []
              while 0 <= j < b - a and valid[a + j] and abs(SARC[a + j] - SARC[a + end]) <= 120.0 and keep[a + j] == 0:
                  run.append(j)
                  if jpart[a + j]:
                      keep[a + np.array(run)] = 3; filled += len(run); break
                  j += step
    log(t0, f'gap and junction fills: {filled} samples')

    near_b = np.isfinite(bt.query(S, distance_upper_bound=40.0)[0])
    kept = keep > 0
    ka = np.concatenate([e_a, J_a]); kb = np.concatenate([e_b, J_b])
    def kept_graph():
        m = kept[ka] & kept[kb]
        return ka[m], kb[m]
    ga, gb = kept_graph()
    deg = np.bincount(ga, minlength=len(S)) + np.bincount(gb, minlength=len(S))
    adj = {}
    for x, y in zip(ga.tolist(), gb.tolist()):
        adj.setdefault(x, []).append(y); adj.setdefault(y, []).append(x)
    stack = [int(x) for x in np.nonzero(kept & (deg <= 1) & ~near_b)[0]]
    trimmed = 0
    while stack:
        x = stack.pop()
        if not kept[x] or deg[x] > 1 or near_b[x]:
            continue
        kept[x] = False; trimmed += 1
        for y in adj.get(x, ()):
            if kept[y]:
                deg[y] -= 1
                if deg[y] <= 1 and not near_b[y]:
                    stack.append(y)
    ga, gb = kept_graph()
    kn = np.nonzero(kept)[0]
    nc, cl = connected_components(csr_matrix((np.ones(len(ga)), (ga, gb)), shape=(len(S), len(S))), directed=False)
    hasb = np.zeros(nc, bool); hasb[cl[kn[near_b[kn]]]] = True
    orphan = kept & ~hasb[cl]
    kept &= ~orphan
    keep[~kept] = 0
    log(t0, f'dead-end samples cut: {trimmed}; orphan samples: {int(orphan.sum())}; paved samples {int(kept.sum())}')

    extra = []
    def network_tree():
        pts = [S[keep > 0]] + [resample(e[0], 5.0)[0] for e in extra]
        return cKDTree(np.concatenate(pts))
    NT = network_tree()
    btree = bt

    def blocked(Pl, grow):
        for i, nb in enumerate(btree.query_ball_point(Pl, 30.0 + grow)):
            for j in nb:
                bx, by = Pl[i, 0] - B[j, 0], Pl[i, 1] - B[j, 1]; ax, ay = math.sin(B[j, 2]), math.cos(B[j, 2])
                if abs(bx * ax + by * ay) < B[j, 4] * 0.5 + grow and abs(-bx * ay + by * ax) < B[j, 3] * 0.5 + grow:
                    return True
        return False

    def clear_line(p, q, grow=1.0):
        Pl, _, _ = resample(np.array([p, q]), 1.0)
        if R.water(Pl).sum() * 1.0 > 12.0 or R.airfield(Pl).any():
            return False
        return not (len(Pl) > 1 and blocked(Pl[1:], grow))

    nfr = 0
    if B.shape[1] >= 13:
        fsid = B[:, 8].copy().view('<u4')
        fr = np.zeros(len(B), bool); fr[houses[~asg]] = True
        fr &= fsid != 0xFFFFFFFF
        fi = np.nonzero(fr)[0]
        o = np.argsort(fsid[fi], kind='stable'); fi = fi[o]
        ids, st_, ct_ = np.unique(fsid[fi], return_index=True, return_counts=True)
        frame_pieces = []
        if len(fi):
            a_lo = np.minimum.reduceat(B[fi, 9] - B[fi, 4] * 0.5, st_); a_hi = np.maximum.reduceat(B[fi, 9] + B[fi, 4] * 0.5, st_)
            fsum = np.add.reduceat(B[fi, 4], st_)
            for k in np.nonzero((ct_ >= 2) | (fsum >= 15.0))[0]:
                b0 = fi[st_[k]]
                ox, oy, th = B[b0, 10], B[b0, 11], B[b0, 12]
                du, dv = math.sin(th), math.cos(th)
                a0, a1 = a_lo[k] - 6.0, a_hi[k] + 6.0
                aa = np.linspace(a0, a1, max(2, int((a1 - a0) / 2.0) + 1))
                Sx = np.stack([ox + du * aa, oy + dv * aa], 1)
                bad = R.water(Sx) | R.airfield(Sx)
                for i, nb in enumerate(btree.query_ball_point(Sx, 30.0)):
                    if bad[i]: continue
                    for j in nb:
                        bx, by = Sx[i, 0] - B[j, 0], Sx[i, 1] - B[j, 1]; ax, ay = math.sin(B[j, 2]), math.cos(B[j, 2])
                        if abs(bx * ax + by * ay) < B[j, 4] * 0.5 + 3.5 and abs(-bx * ay + by * ax) < B[j, 3] * 0.5 + 3.5:
                            bad[i] = True; break
                for r0, r1 in runs(~bad):
                    if aa[r1 - 1] - aa[r0] >= 15.0:
                        frame_pieces.append(np.array([Sx[r0], Sx[r1 - 1]]))
        done = np.zeros(len(frame_pieces), bool)
        nconn = nlane = 0
        def conn(pt, tree, maxd):
            dn, inn = tree.query(pt)
            if dn > maxd:
                return None
            q = tree.data[inn]
            return q if dn < 1.0 or clear_line(pt, q, STREET_W[3] * 0.5 + 0.5) else None
        for rnd in range(3):
            tree = cKDTree(np.concatenate([NT.data] + [resample(frame_pieces[i], 5.0)[0] for i in np.nonzero(done)[0]]))
            for i, P in enumerate(frame_pieces):
                if done[i]: continue
                for end in (0, 1):
                    q = conn(P[end], tree, 80.0)
                    if q is not None:
                        done[i] = True
                        if np.hypot(*(q - P[end])) >= 1.0:
                            extra.append([np.array([q, P[end]]), 3, STREET_W[3], 0, 'framejoin']); nconn += 1
        cells = {}
        def add_pts(P):
            for x, y in resample(P, 5.0)[0]:
                cells.setdefault((int(x // 250.0), int(y // 250.0)), []).append((x, y))
        class Two:
            data = None
            def query(self, pt):
                dn, inn = tree.query(pt); q = tree.data[inn]
                cx, cy = int(pt[0] // 250.0), int(pt[1] // 250.0)
                for gx in (cx - 1, cx, cx + 1):
                    for gy in (cy - 1, cy, cy + 1):
                        for x, y in cells.get((gx, gy), ()):
                            d_ = math.hypot(x - pt[0], y - pt[1])
                            if d_ < dn: dn = d_; q = np.array([x, y])
                self.data = {0: q}
                return dn, 0
        two = Two()
        rest = [i for i in range(len(frame_pieces)) if not done[i]]
        rest.sort(key=lambda i: min(tree.query(frame_pieces[i][0])[0], tree.query(frame_pieces[i][1])[0]))
        for _ in range(2):
            for i in rest:
                if done[i]: continue
                P = frame_pieces[i]
                cand = [(np.hypot(*(q - P[end])), end, q) for end in (0, 1) for q in [conn(P[end], two, 250.0)] if q is not None]
                if cand:
                    dq, end, q = min(cand, key=lambda c: c[0])
                    done[i] = True; add_pts(P)
                    if dq >= 1.0:
                        extra.append([np.array([q, P[end]]), 4, RURAL_W[4], 0, 'framelane']); nlane += 1
        for i in rest:
            if done[i]: continue
            P = frame_pieces[i]
            Q = resample(P, 10.0)[0]
            cand = []
            for pt in Q:
                dn, _ = two.query(pt)
                cand.append((dn, pt))
            for dn, pt in sorted(cand, key=lambda c: c[0])[:4]:
                q = conn(pt, two, 600.0)
                if q is not None:
                    done[i] = True; add_pts(P)
                    if np.hypot(*(q - pt)) >= 1.0:
                        extra.append([np.array([q, pt]), 4, RURAL_W[4], 0, 'framelane']); nlane += 1
                    break
        for i, P in enumerate(frame_pieces):
            extra.append([P, 3, STREET_W[3], 0, 'frame']); nfr += 1
        log(t0, f'frame streets: {len(frame_pieces)}, joined to the paving {int(done.sum())} ({nconn} joins, {nlane} lanes); '
                f'the others run along their houses on their own')
        NT = network_tree()

    kn = np.nonzero(keep > 0)[0]
    D2, PRED2, _ = dijkstra(GM, directed=False, indices=kn, return_predecessors=True, min_only=True, limit=2500.0) if len(kn) else (None, None, None)
    lanes = {'straight': 0, 'graph': 0, 'none': 0}
    for rnd in range(3):
        groups = {}
        if rnd > 0:
            NT = network_tree()
        fb = np.nonzero(B[:, 7] > 0)[0]
        if len(fb):
            _, fl_ = group_cells(fb, 60.0)
            for k, b in zip(fl_.tolist(), fb.tolist()):
                groups.setdefault(('f', k), []).append(b)
        dnet, _ = NT.query(B[nf, :2])
        far = nf[dnet > 30.0]
        if len(far):
            _, hl_ = group_cells(far, 25.0)
            for k, b in zip(hl_.tolist(), far.tolist()):
                groups.setdefault(('h', k), []).append(b)
        if rnd == 2:
            lanes['none'] = 0
        for g, bl in sorted(groups.items()):
            Bg = B[bl]
            if g[0] == 'f':
                c = Bg[:, :2].mean(0)
                rad = max(8.0, float(np.max(np.hypot(Bg[:, 0] - c[0], Bg[:, 1] - c[1]) + 0.5 * np.hypot(Bg[:, 3], Bg[:, 4]))))
            else:
                dd_, _ = NT.query(Bg[:, :2])
                t = int(np.argmin(dd_)); c = Bg[t, :2]
                rad = 0.5 * math.hypot(Bg[t, 3], Bg[t, 4])
            boxes = [(b[0], b[1], math.sin(b[2]), math.cos(b[2]), b[4] * 0.5, b[3] * 0.5) for b in Bg]
            d0, _ = NT.query(c)
            if d0 < rad + 3.0:
                continue
            cands = []
            for k in range(8):
                th = k * math.pi / 4
                ap = c + (rad + 4.0) * np.array([math.cos(th), math.sin(th)])
                dn, inn = NT.query(ap)
                if dn <= (350.0, 600.0, 900.0)[rnd]:
                    cands.append((dn, ap, NT.data[inn]))
            best = None
            for dn, ap, q in sorted(cands, key=lambda t: t[0]):
                if seg_hits_boxes(q, ap, boxes, RURAL_W[5] * 0.5 + 0.5) or not clear_line(q, ap, RURAL_W[5] * 0.5 + 0.5):
                    continue
                inner = c if (g[0] == 'f' and not seg_hits_boxes(c, ap, boxes, 2.0)) else None
                best = (q, ap, inner); break
            if best is not None:
                pts = [best[0], best[1]] + ([best[2]] if best[2] is not None else [])
                extra.append([np.array(pts), 5, RURAL_W[5], 0, 'farm' if g[0] == 'f' else 'house'])
                lanes['straight'] += 1
                continue
            if D2 is None:
                lanes['none'] += 1; continue
            dn, inn = tv.query(c, distance_upper_bound=(300.0, 450.0, 600.0)[rnd])
            if not np.isfinite(dn):
                lanes['none'] += 1; continue
            nd = int(vi[inn])
            if not np.isfinite(D2[nd]):
                lanes['none'] += 1; continue
            ndp = S[nd]
            dirn = (c - ndp) / max(1e-6, np.hypot(*(c - ndp)))
            ap = c - dirn * (rad + 4.0)
            if not clear_line(ndp, ap, RURAL_W[5] * 0.5 + 0.5):
                lanes['none'] += 1; continue
            x = nd
            while x >= 0 and keep[x] == 0:
                keep[x] = 4; x = int(PRED2[x])
            extra.append([np.array([ndp, ap]), 5, RURAL_W[5], 0, 'farm' if g[0] == 'f' else 'house'])
            lanes['graph'] += 1
    log(t0, f'farm and house tracks: {lanes}')

    naf = 0
    if afd_path and os.path.exists(afd_path):
        NT = network_tree()
        raw = open(afd_path, 'rb').read()
        nobj, ooff = struct.unpack_from('<II', raw, 20)
        for k in range(nobj):
            kind, fi_, u, v, hd, ln, wd, ht = struct.unpack_from('<HHffffff', raw, ooff + 36 * k)
            if kind != 1 or (BOX and not (BOX[0] <= u < BOX[2] and BOX[1] <= v < BOX[3])):
                continue
            th = math.radians(hd); ax, ay = math.sin(th), math.cos(th)
            boxes = [(u, v, ax, ay, ln * 0.5, wd * 0.5)]
            rad = 0.5 * math.hypot(ln, wd)
            best = None
            for ring in (8.0, 25.0, 50.0):
                for kk in range(8):
                    a_ = kk * math.pi / 4
                    ap = np.array([u + (rad + ring) * math.cos(a_), v + (rad + ring) * math.sin(a_)])
                    dn, inn = NT.query(ap)
                    if dn > 2000.0:
                        continue
                    q = NT.data[inn]
                    Pl, _, _ = resample(np.array([q, ap]), 2.5)
                    near_h = np.hypot(Pl[:, 0] - u, Pl[:, 1] - v) < rad + 60.0
                    if (R.airfield(Pl) & ~near_h).any() or R.water(Pl).sum() * 2.5 > 12.0 or \
                       seg_hits_boxes(q, ap, boxes, 3.0) or blocked(Pl[1:-1], RURAL_W[6] * 0.5 + 0.5):
                        continue
                    if best is None or dn < best[0]:
                        best = (dn, q, ap)
                if best is not None:
                    break
            if best is not None:
                extra.append([np.array([best[1], best[2]]), 6, RURAL_W[6], 0, 'airfield']); naf += 1
    log(t0, f'airfield roads: {naf}')

    outp = []
    km = {}
    def kind_of(wi):
        src, c = W[wi][1], W[wi][2]
        if src == SRC_STREET:
            return 3, STREET_W[c]
        if src == SRC_MAP:
            return (1, RURAL_W[1]) if c == 1 else (2, RURAL_W[2])
        return (1, RURAL_W[1]) if c == 1 else (2, RURAL_W[2]) if c == 2 else (4, RURAL_W[4])
    kp = keep > 0
    rural = np.where((keep == 4) & (ssrc == SRC_STREET), thr_cls, 0)
    for wi in range(len(W)):
        a, b = wfirst[wi], wlast[wi] + 1
        kd0, w0 = kind_of(wi)
        for r0, r1 in runs(kp[a:b]):
            br = bridge_s[a + r0:a + r1]; ru_ = rural[a + r0:a + r1]
            cuts = [0] + [i for i in range(1, len(br)) if br[i] != br[i - 1] or ru_[i] != ru_[i - 1]] + [len(br)]
            for c0, c1 in zip(cuts[:-1], cuts[1:]):
                i0 = r0 + c0; i1 = r0 + c1 - 1
                if c0 > 0: i0 -= 1
                a0, a1 = SARC[a + i0], SARC[a + i1]
                if a1 - a0 < 1.0:
                    continue
                kd, w = (kd0, w0) if not ru_[c0] else ((1, RURAL_W[1]) if ru_[c0] == 1 else (2, RURAL_W[2]))
                if ru_[c0]: w = min(w, w0)
                Q = cut_line(W[wi][0], WA[wi], a0, a1)
                Q = Q[rdp(Q, 0.5)]
                outp.append((Q, kd, w, 1 if br[c0] else 0))
                km[kd] = km.get(kd, 0.0) + (a1 - a0) / 1000.0
    nj = 0
    for x, y, isend in zip(J_a.tolist(), J_b.tolist(), [False] * len(pr) + [True] * len(ce_a)):
        if not (kp[x] and kp[y]) or SWAY[x] == SWAY[y]:
            continue
        if isend and (min(x, y), max(x, y)) not in used_j and not (kp[x] and (x == wfirst[SWAY[x]] or x == wlast[SWAY[x]] or not kp[x - 1] or not kp[x + 1])):
            continue
        if np.hypot(*(S[x] - S[y])) < 0.5:
            continue
        kd, w = kind_of(SWAY[x])
        Pl, _, _ = resample(np.array([S[x], S[y]]), 1.0)
        if blocked_s(Pl, w * 0.5 + 0.3):
            continue
        outp.append((np.array([S[x], S[y]]), kd, w, 0)); nj += 1
    for P, kd, w, fl, org in extra:
        outp.append((P, kd, w, fl))
        km[kd] = km.get(kd, 0.0) + float(np.hypot(*np.diff(P, axis=0).T).sum()) / 1000.0
    def sample_tree():
        QS, QL = [], []
        for li, (P, kd, w, fl) in enumerate(outp):
            Q = resample(P, 2.5)[0]; QS.append(Q); QL.append(np.full(len(Q), li))
        QS = np.concatenate(QS); QL = np.concatenate(QL)
        return QS, QL, cKDTree(QS)
    QS, QL, qt = sample_tree()
    drop = set()
    for li, (P, kd, w, fl) in enumerate(outp):
        if fl & 1:
            for p_ in (P[0], P[-1]):
                if not any(QL[j] != li for j in qt.query_ball_point(p_, 2.5)):
                    drop.add(li); break
    if drop:
        outp = [o for li, o in enumerate(outp) if li not in drop]
    log(t0, f'bridges not joined at both ends, not drawn: {len(drop)}')
    QS, QL = [], []
    for li, (P, kd, w, fl) in enumerate(outp):
        Q = resample(P, 2.5)[0]; QS.append(Q); QL.append(np.full(len(Q), li))
    QS = np.concatenate(QS); QL = np.concatenate(QL)
    qt = cKDTree(QS)
    nclose = 0
    for li in range(len(outp)):
        P, kd, w, fl = outp[li]
        if kd not in (1, 2, 3, 4):
            continue
        for p_ in (P[0], P[-1]):
            nb = qt.query_ball_point(p_, 25.0)
            others = [j for j in nb if QL[j] != li]
            if not others:
                continue
            j = min(others, key=lambda j: (QS[j, 0] - p_[0]) ** 2 + (QS[j, 1] - p_[1]) ** 2)
            dj = math.hypot(QS[j, 0] - p_[0], QS[j, 1] - p_[1])
            if dj <= 2.5:
                continue
            Pl, _, _ = resample(np.array([p_, QS[j]]), 1.0)
            if blocked_s(Pl, w * 0.5 + 0.3) or R.water(Pl).any() or R.airfield(Pl).any():
                continue
            outp.append((np.array([p_, QS[j]]), kd, w, 0)); nclose += 1
    log(t0, f'road ends joined to the paving they stopped short of: {nclose}')
    for rnd in range(6):
        QS, QL, qt = sample_tree()
        nb_ok = np.isfinite(bt.query(QS, distance_upper_bound=40.0)[0])
        cut_n = 0; new = []
        starts = np.concatenate([[0], np.nonzero(np.diff(QL))[0] + 1, [len(QL)]])
        for li in range(len(outp)):
            P, kd, w, fl = outp[li]
            s0, s1 = starts[li], starts[li + 1]
            def joined(j):
                return any(QL[k] != li for k in qt.query_ball_point(QS[j], 2.5))
            lo, hi = s0, s1 - 1
            while lo <= hi and not nb_ok[lo] and not joined(lo):
                lo += 1
            while hi >= lo and not nb_ok[hi] and not joined(hi):
                hi -= 1
            if lo == s0 and hi == s1 - 1:
                new.append(outp[li]); continue
            cut_n += 1
            if hi - lo < 1:
                continue
            Q, SA, A = resample(P, 2.5)
            new.append((cut_line(P, A, SA[lo - s0], SA[hi - s0]), kd, w, fl))
        outp = new
        if not cut_n:
            break
        log(t0, f'tidy round {rnd}: {cut_n} lines cut back at ends in empty ground')
    QS, QL, qt = sample_tree()
    nb_ok = np.isfinite(bt.query(QS, distance_upper_bound=40.0)[0])
    pr2 = qt.query_pairs(2.5, output_type='ndarray')
    cons = np.nonzero(QL[1:] == QL[:-1])[0]
    rr = np.concatenate([pr2[:, 0], cons]); cc = np.concatenate([pr2[:, 1], cons + 1])
    ncq, lq = connected_components(csr_matrix((np.ones(len(rr)), (rr, cc)), shape=(len(QS), len(QS))), directed=False)
    hb = np.zeros(ncq, bool); hb[lq[nb_ok]] = True
    keep_l = np.zeros(len(outp), bool); keep_l[QL[hb[lq]]] = True
    log(t0, f'orphan lines (no building near their connected piece): {int((~keep_l).sum())}')
    outp = [o for li, o in enumerate(outp) if keep_l[li]]
    log(t0, f'drawn: {len(outp)} lines ({nj} junction joins); km by kind: { {k: round(v) for k, v in sorted(km.items())} }')
    write(out, outp, {'km': {str(k): round(v, 1) for k, v in sorted(km.items())}, 'water': cnt, 'lanes': lanes,
                      'airfield_roads': naf, 'houses': int(len(houses)), 'houses_fronting': int(asg.sum()),
                      'frame_streets': nfr, 'places': int(is_set.sum()), 'links': int(good.sum()),
                      'dead_end_samples_cut': trimmed, 'orphan_samples': int(orphan.sum())}, t0)
    if not os.environ.get('PAVING_NO_SHORE'):
        import shore
        tot = shore.pave_cut(out, out, luc_path, log=lambda m: log(t0, m))
        with open(out + '.stats.txt', 'a') as f:
            f.write(json.dumps({'shore_cut_m': tot}) + '\n')


def write(out, outp, st, t0):
    blocks = {}
    npts = 0; nl = 0
    M = MARGIN_T * TEX_M
    for Q, kd, w, fl in outp:
        xb0 = int(math.floor((Q[:, 0].min() - M) / BLOCK_M)); xb1 = int(math.floor((Q[:, 0].max() + M) / BLOCK_M))
        zb0 = int(math.floor((Q[:, 1].min() - M) / BLOCK_M)); zb1 = int(math.floor((Q[:, 1].max() + M) / BLOCK_M))
        for zb in range(max(0, zb0), min(NBLK - 1, zb1) + 1):
            for xb in range(max(0, xb0), min(NBLK - 1, xb1) + 1):
                bx0, by0 = xb * BLOCK_M - M, zb * BLOCK_M - M
                bx1, by1 = (xb + 1) * BLOCK_M + M, (zb + 1) * BLOCK_M + M
                cur = []; pcs = []
                for i in range(len(Q) - 1):
                    c = clip_seg(Q[i, 0], Q[i, 1], Q[i + 1, 0], Q[i + 1, 1], bx0, by0, bx1, by1)
                    if c is None:
                        if cur: pcs.append(cur); cur = []
                        continue
                    ta, tb = c
                    pa = (Q[i, 0] + ta * (Q[i + 1, 0] - Q[i, 0]), Q[i, 1] + ta * (Q[i + 1, 1] - Q[i, 1]))
                    pb = (Q[i, 0] + tb * (Q[i + 1, 0] - Q[i, 0]), Q[i, 1] + tb * (Q[i + 1, 1] - Q[i, 1]))
                    if not cur:
                        cur = [pa]
                    elif abs(cur[-1][0] - pa[0]) > 1e-6 or abs(cur[-1][1] - pa[1]) > 1e-6:
                        pcs.append(cur); cur = [pa]
                    cur.append(pb)
                    if tb < 1.0:
                        pcs.append(cur); cur = []
                if cur: pcs.append(cur)
                for pc in pcs:
                    pts = [(int(round((x - xb * BLOCK_M) / TEX_M * UNIT)), int(round((y - zb * BLOCK_M) / TEX_M * UNIT))) for x, y in pc]
                    dd = [pts[0]] + [q for p, q in zip(pts, pts[1:]) if q != p]
                    if len(dd) < 2:
                        continue
                    rec = struct.pack('<BBBBHH', kd, int(round(w * 10)), fl, 0, len(dd), 0) + b''.join(struct.pack('<hh', x, y) for x, y in dd)
                    blocks.setdefault((xb, zb), []).append(rec)
                    nl += 1; npts += len(dd)
    index = np.zeros((NBLK * NBLK, 2), '<u4')
    data = bytearray(); data_off = 64 + index.nbytes
    for (xb, zb), recs in sorted(blocks.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        raw = struct.pack('<I', len(recs)) + b''.join(recs)
        z = struct.pack('<I', len(raw)) + zlib.compress(raw, 9)
        index[zb * NBLK + xb] = (len(data), len(z)); data += z
    hdr = b'BOBPAV1\0' + struct.pack('<10I', 1, NBLK, NBLK, 131072, UNIT, nl, npts, 64, data_off, int(MARGIN_T)) + bytes(16)
    assert len(hdr) == 64
    with open(out + '.tmp', 'wb') as f:
        f.write(hdr); f.write(index.tobytes()); f.write(data)
    os.replace(out + '.tmp', out)
    st.update({'lines': nl, 'points': npts, 'blocks': len(blocks)})
    open(out + '.stats.txt', 'w').write(json.dumps(st, indent=1) + '\n')
    log(t0, f'wrote {out}: {os.path.getsize(out) / 1e6:.1f} MB, {nl} block lines, {npts} points, {len(blocks)} blocks')


def read_block(path, xb, zb):
    f = open(path, 'rb'); h = f.read(64)
    data_off = struct.unpack_from('<I', h, 40)[0]
    f.seek(64 + (zb * NBLK + xb) * 8); off, ln = struct.unpack('<II', f.read(8))
    if not ln:
        return []
    f.seek(data_off + off); b = zlib.decompress(f.read(ln)[4:])
    n = struct.unpack_from('<I', b, 0)[0]; p = 4; out = []
    for _ in range(n):
        kd, w, fl, _z, np_, _z2 = struct.unpack_from('<BBBBHH', b, p); p += 8
        xy = np.frombuffer(b, '<i2', 2 * np_, p).reshape(-1, 2) / UNIT * TEX_M; p += 4 * np_
        out.append((kd, w / 10.0, fl, xy))
    return out


def view(path, xb0, zb0, n, out, bld=None, px=1024):
    from PIL import Image, ImageDraw
    S = px
    sc = S / BLOCK_M
    im = Image.new('RGB', (S * n, S * n), (196, 214, 170)); dr = ImageDraw.Draw(im)
    col = {1: (70, 70, 70), 2: (90, 90, 90), 3: (110, 108, 104), 4: (140, 130, 110), 5: (170, 150, 110), 6: (200, 60, 60)}

    def tp(x, y, xb, zb):
        return ((xb - xb0) * S + x * sc, (zb0 + n - 1 - zb) * S + (BLOCK_M - y) * sc)
    for zb in range(zb0, zb0 + n):
        for xb in range(xb0, xb0 + n):
            for kd, w, fl, xy in read_block(path, xb, zb):
                pts = [tp(x, y, xb, zb) for x, y in xy]
                dr.line(pts, fill=(60, 110, 200) if fl & 1 else col.get(kd, (0, 0, 0)), width=max(1, int(round(w * sc))))
    im2 = im.copy(); d2 = ImageDraw.Draw(im2)
    if bld:
        B = load_bld(bld)
        x0, y0 = xb0 * BLOCK_M, zb0 * BLOCK_M; x1, y1 = x0 + n * BLOCK_M, y0 + n * BLOCK_M
        m = (B[:, 0] > x0 - 30) & (B[:, 0] < x1 + 30) & (B[:, 1] > y0 - 30) & (B[:, 1] < y1 + 30)
        for b in B[m]:
            u, v, yaw, d, f = b[0], b[1], b[2], b[3], b[4]
            ax, ay = math.sin(yaw), math.cos(yaw); bx, by = ay, -ax
            cs = []
            for sa, sb in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                x = u + ax * sa * f / 2 + bx * sb * d / 2; y = v + ay * sa * f / 2 + by * sb * d / 2
                cs.append(((x - x0) * sc, (y1 - y) * sc))
            d2.polygon(cs, fill=(150, 60, 40) if b[7] == 0 else (200, 120, 0))
    im2.save(out); print(out)


if __name__ == '__main__':
    a = sys.argv[1:]
    if a and a[0] == 'build':
        TD = os.environ.get('BOB_TERRAIN_DIR', os.path.expanduser('~/sgw/out/bob-terrain'))
        opt = {'--bld': None, '--str': os.path.join(TD, 'bobstr1.bin'), '--roads': os.path.join(TD, 'roads.json'),
               '--game': None, '--luc': os.path.join(TD, 'bobluc1.bin'), '--afd': os.path.join(TD, 'bobafd1.bin'),
               '--atmap': None}
        i = 2
        while i < len(a):
            if a[i] in opt: opt[a[i]] = a[i + 1]; i += 2
            elif a[i] == '--box': BOX = [float(x) for x in a[i + 1:i + 5]]; i += 5
            else: sys.exit('unknown argument ' + a[i])
        build(a[1], opt['--bld'], opt['--str'], opt['--roads'], opt['--game'], opt['--luc'], opt['--afd'], opt['--atmap'])
    elif a and a[0] == 'view':
        view(a[1], int(a[2]), int(a[3]), int(a[4]), a[5], a[6] if len(a) > 6 else None)
    else:
        print(open(__file__).read().split('\nimport')[0])
