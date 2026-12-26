#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, os, math, hashlib
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gamemap as gm
import terrlib

BLOCK_M = 1310.72
PX_M = BLOCK_M / 256.0
EDGE_M = 25.0
MARGIN_M = 50.0
LINE_M = 30.0
SPACING_M = 70.0
HARBOURS = [
    ('dover', 51.1185, 1.3260, 750.0, 8, 0.35),
    ('folkestone', 51.0790, 1.1900, 260.0, 3, 0.0),
    ('ramsgate', 51.3275, 1.4190, 300.0, 4, 0.1),
    ('newhaven', 50.7860, 0.0580, 600.0, 3, 0.1),
    ('calais', 50.9680, 1.8600, 500.0, 5, 0.0),
    ('boulogne', 50.7270, 1.5960, 800.0, 5, 0.0),
    ('downs', 51.2300, 1.4300, 2000.0, 4, 0.25),
    ('dover_outer', 51.1120, 1.3380, 600.0, 4, 0.5),
    ('shoreham', 50.8290, -0.2450, 500.0, 3, 0.0),
    ('portsmouth', 50.8000, -1.1100, 900.0, 5, 0.6),
    ('calais_barges', 50.9640, 1.8520, 600.0, 6, -1.0),
    ('boulogne_barges', 50.7250, 1.5900, 800.0, 6, -1.0),
    ('dunkirk', 51.0450, 2.3650, 900.0, 5, 0.0),
    ('dunkirk_barges', 51.0420, 2.3550, 1800.0, 8, -1.0),
    ('dieppe', 49.9280, 1.0850, 1500.0, 4, 0.0),
    ('le_havre', 49.4850, 0.1050, 2500.0, 5, 0.0),
    ('le_havre_barges', 49.4830, 0.1150, 2500.0, 5, -1.0),
    ('cherbourg', 49.6450, -1.6200, 2500.0, 4, 0.0),
    ('st_valery_somme', 50.1850, 1.6350, 900.0, 3, 0.0),
    ('le_crotoy', 50.2150, 1.6250, 900.0, 2, 0.0),
]
KIND_LEN = [48.0, 36.0, 26.0, 34.0, 38.0]


def hval(*k):
    d = hashlib.sha256(('|'.join(str(x) for x in k)).encode()).digest()
    return int.from_bytes(d[:8], 'little') / 2.0 ** 64


def block_data(G, xb, zb):
    off, ln = G.ind[((zb & 0x1FF) << 3) + (xb >> 6)]
    p = off
    for i in range(64):
        if p >= off + ln:
            break
        lines = []
        polys, p, st = gm.decode_block(G.dat, p, lines)
        if (xb >> 6) * 64 + i == xb:
            return polys, lines
    return [], []


def main():
    gamedir, calib, mrk, out = sys.argv[1:5]
    barges = '--barges' in sys.argv[5:]
    G = gm.GameMap(gamedir)
    cal = terrlib.load_calib(calib)
    piers = []
    for line in open(mrk):
        p = line.split()
        if len(p) >= 6 and p[0] == 'landmark' and 'pier' in p[1]:
            u0, v0, h, L = float(p[2]), float(p[3]), math.radians(float(p[4])), float(p[5])
            piers.append((u0, v0, u0 + L * math.sin(h), v0 + L * math.cos(h)))
    res = []
    for name, lat, lon, rad, n, naval in HARBOURS:
        if naval < 0 and not barges:
            continue
        cu, cv = (float(x) for x in cal.ll2uv(lat, lon))
        reach = rad + EDGE_M + MARGIN_M
        bx0, bx1 = int((cu - reach) // BLOCK_M), int((cu + reach) // BLOCK_M)
        bz0, bz1 = int((cv - reach) // BLOCK_M), int((cv + reach) // BLOCK_M)
        W, H = (bx1 - bx0 + 1) * 256, (bz1 - bz0 + 1) * 256
        sea = np.zeros((H, W), bool)
        segs = []
        for zb in range(bz0, bz1 + 1):
            for xb in range(bx0, bx1 + 1):
                polys, lines = block_data(G, xb, zb)
                a = gm.raster_block(polys, 256)
                r0 = (zb - bz0) * 256
                c0 = (xb - bx0) * 256
                sea[r0:r0 + 256, c0:c0 + 256] = (a == gm.AT_SEA)[::-1]
                for t, pts in lines:
                    q = [((xb * 256 + x) * PX_M, (zb * 256 + (256 - y)) * PX_M) for x, y in pts]
                    segs += list(zip(q, q[1:]))
        er = int(math.ceil(EDGE_M / PX_M))
        ok = terrlib.erode(sea, er) if hasattr(terrlib, 'erode') else sea
        segs = np.array(segs, float).reshape(-1, 4) if segs else np.zeros((0, 4))
        placed = []
        for k in range(4000):
            if len(placed) >= n:
                break
            rr = rad * math.sqrt(hval(name, k, 'r'))
            th = 2.0 * math.pi * hval(name, k, 't')
            u, v = cu + rr * math.cos(th), cv + rr * math.sin(th)
            c = int((u - bx0 * BLOCK_M) / PX_M); r = int((v - bz0 * BLOCK_M) / PX_M)
            if not (0 <= r < H and 0 <= c < W) or not ok[r, c]:
                continue
            if len(segs):
                ax, ay, bx, by = segs[:, 0], segs[:, 1], segs[:, 2], segs[:, 3]
                dx, dy = bx - ax, by - ay
                L2 = np.maximum(dx * dx + dy * dy, 1e-9)
                t = np.clip(((u - ax) * dx + (v - ay) * dy) / L2, 0.0, 1.0)
                if np.min(np.hypot(ax + t * dx - u, ay + t * dy - v)) < LINE_M:
                    continue
            near = False
            for pa, pb, pc, pd in piers:
                ex, ey = pc - pa, pd - pb; L2 = max(ex * ex + ey * ey, 1e-9)
                tt = min(1.0, max(0.0, ((u - pa) * ex + (v - pb) * ey) / L2))
                if math.hypot(pa + tt * ex - u, pb + tt * ey - v) < MARGIN_M:
                    near = True; break
            if near:
                continue
            if any(math.hypot(u - a, v - b) < SPACING_M for a, b, _, _ in placed):
                continue
            h = hval(name, k, 'kind')
            kind = 4 if naval < 0 else 3 if h < naval else (0 if h < naval + (1 - naval) * 0.35 else (1 if h < naval + (1 - naval) * 0.7 else 2))
            yaw = 360.0 * hval(name, k, 'yaw')
            placed.append((u, v, yaw, kind))
        print(f'{name}: {len(placed)}/{n} ships (centre u {cu:.0f} v {cv:.0f}, block {int(cu // BLOCK_M)},{int(cv // BLOCK_M)}, water cells {int(ok.sum())})')
        for u, v, yaw, kind in placed:
            res.append((name, u, v, yaw, kind))
    with open(out, 'w') as f:
        f.write('# BOBSHP1 (tools/terrain/ships.py; FORMAT.md): ship HARBOUR U V YAW_DEG KIND LENGTH_M\n')
        f.write('# u east, v north, game metres; kind 0 coaster, 1 trawler, 2 drifter, 3 naval motor launch, 4 barge\n')
        for name, u, v, yaw, kind in res:
            f.write(f'ship {name} {u:.1f} {v:.1f} {yaw:.1f} {kind} {KIND_LEN[kind]:.0f}\n')
    print('wrote', out, len(res), 'ships')


if __name__ == '__main__':
    main()
