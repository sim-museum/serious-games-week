#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, math, struct, zlib, json, time
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import paving
from paving import BLOCK_M, NBLK, TEX_M, UNIT, read_block, load_bld, runs


def main(a):
    from scipy.spatial import cKDTree
    from scipy.sparse import csr_matrix
    from scipy.sparse.csgraph import connected_components
    t0 = time.time()
    pav, bld, luc, afd = a[:4]
    box = None; nlist = 0
    if '--box' in a:
        i = a.index('--box'); box = [float(x) for x in a[i + 1:i + 5]]
    if '--list' in a:
        nlist = int(a[a.index('--list') + 1])
    f = open(pav, 'rb'); h = f.read(64)
    f.seek(64); idx = np.frombuffer(f.read(NBLK * NBLK * 8), '<u4').reshape(-1, 2)
    L = []
    for e in np.nonzero(idx[:, 1])[0]:
        zb, xb = divmod(int(e), NBLK)
        if box and not (box[0] - 3 * BLOCK_M <= xb * BLOCK_M <= box[2] + 2 * BLOCK_M and box[1] - 3 * BLOCK_M <= zb * BLOCK_M <= box[3] + 2 * BLOCK_M):
            continue
        x0, y0 = xb * BLOCK_M, zb * BLOCK_M
        for kd, w, fl, xy in read_block(pav, xb, zb):
            P = xy + [x0, y0]
            cur = []
            for i in range(len(P) - 1):
                c = paving.clip_seg(P[i, 0], P[i, 1], P[i + 1, 0], P[i + 1, 1], x0, y0, x0 + BLOCK_M, y0 + BLOCK_M)
                if c is None:
                    if len(cur) > 1: L.append((np.array(cur), kd, w, fl))
                    cur = []; continue
                pa = P[i] + c[0] * (P[i + 1] - P[i]); pb = P[i] + c[1] * (P[i + 1] - P[i])
                if not cur or np.hypot(*(np.array(cur[-1]) - pa)) > 1e-6:
                    if len(cur) > 1: L.append((np.array(cur), kd, w, fl))
                    cur = [pa]
                cur.append(pb)
                if c[1] < 1.0:
                    if len(cur) > 1: L.append((np.array(cur), kd, w, fl))
                    cur = []
            if len(cur) > 1: L.append((np.array(cur), kd, w, fl))
    S, SL, SW, SF, first, last = [], [], [], [], [], []
    n = 0
    for li, (P, kd, w, fl) in enumerate(L):
        Q = paving.resample(P, 2.5)[0]
        S.append(Q); SL.append(np.full(len(Q), li)); SW.append(np.full(len(Q), w)); SF.append(np.full(len(Q), fl))
        first.append(n); last.append(n + len(Q) - 1); n += len(Q)
    S = np.concatenate(S); SL = np.concatenate(SL); SW = np.concatenate(SW); SF = np.concatenate(SF)
    first = np.array(first); last = np.array(last)
    print(f'{len(L)} line pieces, {len(S)} samples ({time.time() - t0:.0f} s)', flush=True)
    st = cKDTree(S)
    B = load_bld(bld)
    if box:
        B = B[(B[:, 0] >= box[0] - 3000) & (B[:, 0] < box[2] + 3000) & (B[:, 1] >= box[1] - 3000) & (B[:, 1] < box[3] + 3000)]
    bt = cKDTree(B[:, :2])
    pr = st.query_pairs(2.5, output_type='ndarray')
    pr = pr[SL[pr[:, 0]] != SL[pr[:, 1]]]
    cons = np.nonzero(SL[1:] == SL[:-1])[0]
    rows = np.concatenate([pr[:, 0], cons]); cols = np.concatenate([pr[:, 1], cons + 1])
    G = csr_matrix((np.ones(2 * len(rows)), (np.concatenate([rows, cols]), np.concatenate([cols, rows]))), shape=(len(S), len(S)))
    ncomp, lab = connected_components(G, directed=False)
    joined = np.zeros(len(S), bool); joined[pr[:, 0]] = True; joined[pr[:, 1]] = True
    D = {}
    ex = {}

    def add(k, pt):
        if box and not (box[0] <= pt[0] < box[2] and box[1] <= pt[1] < box[3]):
            return
        D[k] = D.get(k, 0) + 1
        if nlist and len(ex.setdefault(k, [])) < nlist:
            ex[k].append((round(float(pt[0])), round(float(pt[1]))))
    atm = a[a.index('--atmap') + 1] if '--atmap' in a else None
    R = paving.Raster(luc, None, paving.airfield_keys(afd, atm, t0) if afd else None)
    db, _ = bt.query(S, distance_upper_bound=40.0)
    for li in range(len(L)):
        for e in (first[li], last[li]):
            p = S[e]
            gx, gy = p[0] / BLOCK_M, p[1] / BLOCK_M
            if min(abs(gx - round(gx)), abs(gy - round(gy))) * BLOCK_M < 0.6:
                continue
            if joined[e]:
                continue
            if SF[e] & 1:
                add('bridge_end', p); continue
            if not np.isfinite(db[e]):
                add('dead_end', p)
            if L[li][1] in (5, 6):
                continue
            seen = {e: 0.0}; front = [e]
            while front:
                x = front.pop()
                for y in G.indices[G.indptr[x]:G.indptr[x + 1]]:
                    dxy = seen[x] + float(np.hypot(*(S[y] - S[x])))
                    if dxy <= 60.0 and dxy < seen.get(y, 1e9):
                        seen[y] = dxy; front.append(y)
            nb = [j for j in st.query_ball_point(p, 25.0) if SL[j] != SL[e] and j not in seen]
            if nb:
                j = min(nb, key=lambda j: (S[j, 0] - p[0]) ** 2 + (S[j, 1] - p[1]) ** 2)
                Pl = paving.resample(np.array([p, S[j]]), 1.0)[0]
                hit = False
                for q in Pl:
                    for b in bt.query_ball_point(q, 30.0):
                        x, y = q[0] - B[b, 0], q[1] - B[b, 1]; ax, ay = math.sin(B[b, 2]), math.cos(B[b, 2])
                        g = L[li][2] * 0.5 + 0.3
                        if abs(x * ax + y * ay) < B[b, 4] * 0.5 + g and abs(-x * ay + y * ax) < B[b, 3] * 0.5 + g:
                            hit = True; break
                    if hit: break
                if not hit and (R.water(Pl).any() or R.airfield(Pl).any()):
                    add('end_at_water', p); continue
                add('end_at_houses' if hit else 'near_miss', p)
    has_b = np.zeros(ncomp, bool); has_b[lab[np.isfinite(db)]] = True
    for c in np.nonzero(~has_b)[0]:
        add('orphan', S[np.nonzero(lab == c)[0][0]])
    wet = R.water(S)
    af = R.airfield(S)
    for li, (P, kd, w, fl) in enumerate(L):
        sl = slice(first[li], last[li] + 1)
        if fl & 1:
            if not wet[sl].any():
                add('bridge_dry', S[first[li]])
            continue
        for r0, r1 in runs(wet[sl]):
            add('into_water' if (r1 - r0) >= 6 else 'culvert', S[first[li] + r0])
        if kd != 6 and af[sl].any():
            add('airfield', S[first[li] + np.nonzero(af[sl])[0][0]])
    house = (B[:, 7] == 0) & np.isin(B[:, 6].astype(int), (1, 2, 3, 7))
    for bi in range(len(B)):
        u, v, yaw, d, fr = B[bi, :5]
        ax, ay = math.sin(yaw), math.cos(yaw)
        r = 0.5 * math.hypot(d, fr) + 6.0
        nb = st.query_ball_point((u, v), r)
        on = False
        for j in nb:
            x, y = S[j, 0] - u, S[j, 1] - v
            a_ = abs(x * ax + y * ay); b_ = abs(-x * ay + y * ax)
            hw = SW[j] * 0.5
            dx_ = max(a_ - (fr * 0.5 - 0.3), 0.0); dy_ = max(b_ - (d * 0.5 - 0.3), 0.0)
            if math.hypot(dx_, dy_) < hw:
                on = True; break
        if on:
            add('on_paving', (u, v))
        if not house[bi]:
            continue
        dd, j = st.query((u, v), distance_upper_bound=60.0)
        if not np.isfinite(dd):
            add('unserved', (u, v)); continue
        nb = st.query_ball_point((u, v), 0.5 * d + 12.0 + 6.0)
        if nb:
            along = across = False
            for jj in nb:
                li = SL[jj]
                if L[li][1] not in (1, 2, 3, 4):
                    continue
                k2 = jj + 1 if jj < last[li] else jj - 1
                if k2 < first[li] or k2 == jj:
                    continue
                tx, ty = S[k2] - S[jj]; tl = math.hypot(tx, ty)
                if tl < 1e-6:
                    continue
                c = abs(tx * ax + ty * ay) / tl
                if c >= 0.9: along = True; break
                if c < 0.4: across = True
            if across and not along:
                add('barn_end_on' if fr >= 16.5 and 8.0 <= d <= 11.0 else 'faces_away', (u, v))
    print(json.dumps({'lines': len(L), 'samples': int(len(S)), 'components': int(ncomp), 'buildings': int(len(B)),
                      'houses': int(house.sum()), 'defects': D}, indent=1))
    if nlist:
        print(json.dumps(ex))
    print(f'({time.time() - t0:.0f} s)')


if __name__ == '__main__':
    main(sys.argv[1:])
