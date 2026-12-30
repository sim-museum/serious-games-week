#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, math, time
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from terrlib import *
from classify import SOURCES, SCRATCH, CH

PIPE = os.path.join(SCRATCH, 'pipeline')
PATCH_KM = 12.0


class Game:
    def __init__(self):
        at, px = load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
        self.gw = (at == 20) | (at == 21); self.cell = BLOCK_M / px; self.nrow = at.shape[0]
    def water(self, u, v):
        c = np.floor(u / self.cell).astype(np.int64); r = (self.nrow - 1) - np.floor(v / self.cell).astype(np.int64)
        ok = (c >= 0) & (c < self.gw.shape[1]) & (r >= 0) & (r < self.nrow)
        out = np.zeros(np.shape(u), bool)
        out[ok] = self.gw[r[ok], c[ok]]
        return out


def source_cells(src, rivers=False):
    S = SOURCES[src]; z = np.load(os.path.join(PIPE, src, 'coarse.npz'))
    fw, fv = z['water'], z['valid']; co = int(z['co']); cx0, cy0 = int(z['cx0']), int(z['cy0'])
    ok = fv > 0.95
    water = (fw > 0.5) & ok
    land = (fw < 0.2) & ok
    k = max(1, int(round(1500 / (S['mpp'] * co))))
    near = dilate(water, k) & dilate(land, k) & (water | land)
    k2 = max(1, int(round(500 / (S['mpp'] * co))))
    tight = dilate(water, k2) & dilate(land, k2)
    sea = water & (box(water, int(round(3000 / (S['mpp'] * co)))) > 0.25)
    seazone = dilate(sea, int(round(3000 / (S['mpp'] * co))))
    if rivers:
        big = water & (box(water, int(round(1000 / (S['mpp'] * co)))) > 0.10)
        near &= dilate(big, int(round(1000 / (S['mpp'] * co)))) & ~seazone
    else:
        near &= seazone
    jj, ii = np.nonzero(near)
    gx = cx0 * CH * 256 + (ii + 0.5) * co; gy = cy0 * CH * 256 + (jj + 0.5) * co
    lat, lon = px2ll(gx, gy, S['z'])
    e, n = ll2en(lat, lon)
    return e, n, water[jj, ii], tight[jj, ii]


def find_patches(e, n, w, tg, src, per, rng, fwmin=0.15):
    out = []
    P = PATCH_KM * 1000
    ke = np.floor(e / P).astype(int); kn = np.floor(n / P).astype(int)
    for a, b in sorted(set(zip(ke.tolist(), kn.tolist()))):
        core = np.nonzero((ke == a) & (kn == b))[0]
        if len(core) < 200:
            continue
        fw = w[core].mean()
        if fw < fwmin or fw > 0.85:
            continue
        pick = core if len(core) <= per else rng.choice(core, per, replace=False)
        out.append(dict(src=src, ce=(a + 0.5) * P, cn=(b + 0.5) * P, e=e[pick], n=n[pick], w=w[pick], tg=tg[pick], ncore=len(core)))
    return out


def agreement(cal, game, E, N, W):
    u, v = cal.en2uv(E, N)
    return float(np.mean(game.water(u, v) == W))


def sim_calib(s, th, tu, tv):
    c, sn = math.cos(th), math.sin(th)
    return Calib([[s * c, -s * sn, tu], [s * sn, s * c, tv]])


def fit_similarity(seed, game, E, N, W, log):
    s0, th0, tu0, tv0 = seed
    best = (-1, None)
    ae, an = ll2en(50.8695, 1.5839)
    au, av = sim_calib(s0, th0, tu0, tv0).en2uv(ae, an)
    for s in np.arange(s0 - 0.08, s0 + 0.081, 0.02):
        for th in np.radians(np.arange(math.degrees(th0) - 4, math.degrees(th0) + 4.01, 1.0)):
            bu, bv = sim_calib(s, th, 0, 0).en2uv(ae, an)
            for du in range(-8000, 8001, 2000):
                for dv in range(-8000, 8001, 2000):
                    p = (s, th, float(au - bu + du), float(av - bv + dv))
                    a = agreement(sim_calib(*p), game, E, N, W)
                    if a > best[0]:
                        best = (a, p)
    log.append(f'similarity grid: best agreement {best[0]:.4f} at scale {best[1][0]:.3f} rotation {math.degrees(best[1][1]):.2f} deg')
    a, (s, th, tu, tv) = best
    for steps in ((0.005, 0.004, 500), (0.002, 0.001, 150), (0.0005, 0.0003, 40), (0.0002, 0.0001, 15)):
        imp = True
        while imp:
            imp = False
            for d in ((steps[0], 0, 0, 0), (-steps[0], 0, 0, 0), (0, steps[1], 0, 0), (0, -steps[1], 0, 0),
                      (0, 0, steps[2], 0), (0, 0, -steps[2], 0), (0, 0, 0, steps[2]), (0, 0, 0, -steps[2])):
                p = (s + d[0], th + d[1], tu + d[2], tv + d[3])
                a2 = agreement(sim_calib(*p), game, E, N, W)
                if a2 > a + 1e-6:
                    a, (s, th, tu, tv) = a2, p; imp = True
    log.append(f'similarity: agreement {a:.4f}, scale {s:.4f}, rotation {math.degrees(th):.3f} deg, shift ({tu:.0f}, {tv:.0f})')
    return sim_calib(s, th, tu, tv), a


def fit_affine(cal, game, E, N, W, log):
    A = cal.A.copy(); a = agreement(Calib(A), game, E, N, W)
    for lin, sh in ((2e-3, 400), (5e-4, 100), (1.5e-4, 30), (5e-5, 10)):
        imp = True
        while imp:
            imp = False
            for (i, j, st) in [(0, 0, lin), (0, 1, lin), (1, 0, lin), (1, 1, lin), (0, 2, sh), (1, 2, sh)]:
                for sg in (1, -1):
                    B = A.copy(); B[i, j] += sg * st
                    a2 = agreement(Calib(B), game, E, N, W)
                    if a2 > a + 1e-6:
                        A, a = B, a2; imp = True
    log.append(f'affine: agreement {a:.4f}')
    return Calib(A), a


def local_shift(cal, game, p):
    t = p['tg']
    u0, v0 = cal.en2uv(p['e'][t], p['n'][t]); ww = p['w'][t]
    def ag(du, dv):
        return float(np.mean(game.water(u0 + du, v0 + dv) == ww))
    a0 = ag(0, 0); best = (a0, 0.0, 0.0)
    for span, step in ((4000, 250), (300, 50), (60, 10)):
        cu, cv = best[1], best[2]
        for du in np.arange(cu - span, cu + span + 1, step):
            for dv in np.arange(cv - span, cv + span + 1, step):
                a = ag(du, dv)
                if a > best[0]:
                    best = (a, float(du), float(dv))
    a, du, dv = best
    def width(axis):
        ok = [d for d in np.arange(-3000, 3001, 50) if ag(du + (d if axis == 0 else 0), dv + (d if axis == 1 else 0)) >= a - 0.003]
        return (max(ok) - min(ok)) / 2
    return a0, a, du, dv, width(0), width(1)


def main():
    args = sys.argv[1:]
    seedp = args[args.index('--seed') + 1] if '--seed' in args else os.path.join(SCRATCH, 'dl/ign/calib.txt')
    srcs = (args[args.index('--sources') + 1] if '--sources' in args else 'ign50,npe').split(',')
    per = int(args[args.index('--per-patch') + 1]) if '--per-patch' in args else 3000
    lat0, lon0, th, sc, tu, tv = map(float, open(seedp).read().split())
    assert abs(lat0 - LAT0) < 1e-9 and abs(lon0 - LON0) < 1e-9
    seed = (sc, math.radians(th), tu, tv)
    game = Game(); rng = np.random.RandomState(1)
    patches = []
    log = [f'seed {seedp}: scale {sc:.4f} rotation {th:.2f} deg']
    for s in srcs:
        if not os.path.exists(os.path.join(PIPE, s, 'coarse.npz')):
            log.append(f'{s}: no classified data'); continue
        e, n, w, tg = source_cells(s)
        ps = find_patches(e, n, w, tg, s, per, rng)
        log.append(f'{s}: {len(e)} coastal cells, {len(ps)} patches')
        patches += ps
    E = np.concatenate([p['e'] for p in patches]); N = np.concatenate([p['n'] for p in patches]); W = np.concatenate([p['w'] for p in patches])
    t = time.time()
    seedcal = sim_calib(*seed)
    log.append(f'seed agreement over all patches {agreement(seedcal, game, E, N, W):.4f}')
    cal_s, a_s = fit_similarity(seed, game, E, N, W, log)
    cal_a, a_a = fit_affine(cal_s, game, E, N, W, log)
    log.append(f'fit time {time.time()-t:.0f}s')
    rep = [f'# calib_all {time.strftime("%Y-%m-%d %H:%M")}'] + ['# ' + l for l in log]
    sx, sy, rx, ry = cal_a.scale_rot()
    rep.append(f'# affine: scale E {sx:.4f} N {sy:.4f}, rotation of the E axis {rx:.3f} deg, of the N axis {ry:.3f} deg')
    rep.append('# per patch: agreement with the fitted affine, then with the best local shift on top; the local shift')
    rep.append('# (= the residual of the affine at that patch) and the half-width of the agreement peak along u and v (m)')
    rep.append('# src      lat     lon  cells  agr_fit agr_loc   shift_u shift_v  width_u width_v')
    rows = []
    for p in patches:
        a0, a1, du, dv, wu, wv = local_shift(cal_a, game, p)
        la, lo = en2ll(p['ce'], p['cn'])
        rows.append((p, a0, a1, du, dv, wu, wv))
        rep.append(f"{p['src']:6s} {float(la):8.4f} {float(lo):7.4f} {p['ncore']:6d}  {a0:.3f}   {a1:.3f}  {du:+8.0f} {dv:+7.0f}  {wu:7.0f} {wv:7.0f}")
    rms = lambda x: math.sqrt(np.mean(np.square(x))) if len(x) else float('nan')
    for s in srcs + ['all']:
        sel = [r for r in rows if (s == 'all' or r[0]['src'] == s) and r[2] >= 0.85]
        if not sel:
            continue
        ru = [r[3] for r in sel if r[5] < 500]; rv = [r[4] for r in sel if r[6] < 500]
        rep.append(f'# {s}: {len(sel)} patches with local agreement >= 0.85; RMS residual u {rms(ru):.0f} m ({len(ru)} pinned on u), '
                   f'v {rms(rv):.0f} m ({len(rv)} pinned on v); max |residual| {max(math.hypot(r[3], r[4]) for r in sel):.0f} m')
    named = [('Cap Gris-Nez', 50.8695, 1.5839, 392634, 293778), ('Calais', 50.9513, 1.8587, 408658, 303033),
             ('Dover cliffs', 51.1295, 1.3375, 375816, 319576), ('Beachy Head', 50.7394, 0.2422, 310110, 274919),
             ('Tangmere', 50.8461, -0.7064, 250589, 282681), ('London', 51.5074, -0.1278, 283266, 352748)]
    rep.append("# named places: fitted (u, v) vs the port's BOB_TEST_COARSE_AGL table (MIGLAND.CPP; provenance unrecorded), metres")
    for nm, la, lo, gu, gv in named:
        u, v = cal_a.ll2uv(la, lo)
        rep.append(f'#   {nm:14s} fit ({float(u):8.0f}, {float(v):8.0f})  table ({gu}, {gv})  diff ({float(u)-gu:+6.0f}, {float(v)-gv:+6.0f})')
    open(os.path.join(PIPE, 'calib_report.txt'), 'w').write('\n'.join(rep) + '\n')
    print('\n'.join(rep))
    with open(os.path.join(PIPE, 'calib_all.txt'), 'w') as f:
        f.write('# terrain calibration (calib_all.py): u = A0 . (E, N, 1), v = A1 . (E, N, 1); E, N metres east/north of lat0/lon0\n')
        f.write('# (equirectangular: E = (lon-lon0)*111320*cos(lat0), N = (lat-lat0)*111132); u, v game world metres (X east, Z north)\n')
        f.write(f'lat0 {LAT0}\nlon0 {LON0}\nmodel affine\n')
        f.write('A ' + ' '.join(f'{x:.9g}' for x in cal_a.A.ravel()) + '\n')
        f.write(f'agreement {a_a:.4f}\npatches {len(patches)}\n')
        f.write('# W e n du dv wu wv: residual warp control points (terrlib.Calib.warp)\n')
        nw = 0
        for p, a0, a1, du, dv, wu, wv in rows:
            if a1 >= 0.70 and a1 - a0 >= 0.03 and max(abs(du), abs(dv)) < 3900:
                f.write(f"W {float(p['ce']):.0f} {float(p['cn']):.0f} {du:.0f} {dv:.0f} {1.0 if wu < 500 else 0.1} {1.0 if wv < 500 else 0.1}\n")
                nw += 1
        nr = 0
        for s_ in srcs:
            if '--no-rivers' in args or not os.path.exists(os.path.join(PIPE, s_, 'coarse.npz')):
                continue
            e_, n_, w_, tg_ = source_cells(s_, rivers=True)
            for p in find_patches(e_, n_, w_, tg_, s_ + '-river', per, rng, fwmin=0.05):
                a0, a1, du, dv, wu, wv = local_shift(cal_a, game, p)
                la, lo = en2ll(p['ce'], p['cn'])
                ok = a1 >= 0.70 and a1 - a0 >= 0.03 and max(abs(du), abs(dv)) < 3900
                rep.append(f"{p['src']:6s} {float(la):8.4f} {float(lo):7.4f} {p['ncore']:6d}  {a0:.3f}   {a1:.3f}  {du:+8.0f} {dv:+7.0f}  {wu:7.0f} {wv:7.0f}{'  W' if ok else ''}")
                if ok:
                    f.write(f"W {float(p['ce']):.0f} {float(p['cn']):.0f} {du:.0f} {dv:.0f} {1.0 if wu < 500 else 0.1} {1.0 if wv < 500 else 0.1}\n")
                    nw += 1; nr += 1
        open(os.path.join(PIPE, 'calib_report.txt'), 'w').write('\n'.join(rep) + f'\n# river control points: {nr}\n')
    if '--no-warp' not in args:
        cw = load_calib(os.path.join(PIPE, 'calib_all.txt'))
        aw = agreement(cw, game, E, N, W)
        line = f'# residual warp: {nw} control points; agreement over all patches {a_a:.4f} (affine) -> {aw:.4f} (with the warp)'
        for s_ in srcs:
            sel = np.concatenate([np.full(len(p['e']), p['src'] == s_) for p in patches])
            if sel.any():
                line += f'; {s_} {agreement(cal_a, game, E[sel], N[sel], W[sel]):.4f} -> {agreement(cw, game, E[sel], N[sel], W[sel]):.4f}'
        print(line)
        open(os.path.join(PIPE, 'calib_report.txt'), 'a').write(line + '\n')
    print('wrote', os.path.join(PIPE, 'calib_all.txt'))


if __name__ == '__main__':
    main()
