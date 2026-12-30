#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import functools, math, os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import terrlib

PIPE = os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'pipeline')

LONDON_FIT = dict(cu=285500.0, cv=351500.0, du=75.0, dv=-460.0, rot=1.0, s=0.9875)
DOVER_SHIFT = (470.0, 700.0)
PARL = dict(u=284238.4, v=350900.96, rot=32.0, axis=41.0, sw=60.0, closer=10.0)

COLOURS = {
    'stone':      (0.74, 0.72, 0.66),
    'limestone':  (0.70, 0.64, 0.50),
    'whitestone': (0.80, 0.78, 0.71),
    'ragstone':   (0.53, 0.51, 0.46),
    'granite':    (0.60, 0.58, 0.55),
    'brick':      (0.52, 0.32, 0.25),
    'concrete':   (0.84, 0.83, 0.79),
    'lead':       (0.42, 0.44, 0.47),
    'slate':      (0.30, 0.32, 0.35),
    'iron':       (0.25, 0.26, 0.28),
    'steel':      (0.38, 0.38, 0.40),
    'chalk':      (0.90, 0.90, 0.86),
    'paving':     (0.55, 0.53, 0.49),
    'yard':       (0.33, 0.31, 0.28),
    'darkbrick':  (0.40, 0.25, 0.20),
    'lightbrick': (0.64, 0.44, 0.34),
    'gravel':     (0.64, 0.60, 0.52),
    'grass':      (0.29, 0.38, 0.19),
    'timber':     (0.42, 0.33, 0.24),
    'abbeystone': (0.80, 0.76, 0.66),
    'abbeylight': (0.88, 0.85, 0.76),
    'abbeystone2': (0.74, 0.70, 0.60),
    'embankment': (0.70, 0.69, 0.65),
    'moat':       (0.20, 0.27, 0.30),
    'tile':       (0.50, 0.27, 0.19),
    'coping':     (0.82, 0.81, 0.77),
    'window':     (0.33, 0.34, 0.37),
    'gasholder':  (0.36, 0.34, 0.31),
}

class Model:
    def __init__(self):
        self.parts = []

    def add(self, mesh, x, y, z, sx, sy, sz, col, yaw=0.0, own=False):
        assert col in COLOURS, col
        self.parts.append((mesh, x, y, z, sx, sy, sz, yaw, col, own))

    def box(self, x0, x1, z0, z1, y0, y1, col, **kw):
        self.add('box', (x0 + x1) / 2, y0, (z0 + z1) / 2, x1 - x0, y1 - y0, z1 - z0, col, **kw)

    def roof(self, x0, x1, z0, z1, y0, y1, col, along_x=False, **kw):
        if along_x:
            self.add('roof', (x0 + x1) / 2, y0, (z0 + z1) / 2, z1 - z0, y1 - y0, x1 - x0, col, yaw=90.0, **kw)
        else:
            self.add('roof', (x0 + x1) / 2, y0, (z0 + z1) / 2, x1 - x0, y1 - y0, z1 - z0, col, **kw)

    def plate(self, x0, x1, z0, z1, col, **kw):
        self.box(x0, x1, z0, z1, -0.5, 0.3, col, **kw)

    def round(self, mesh, x, z, r, y0, y1, col, **kw):
        self.add(mesh, x, y0, z, 2 * r, y1 - y0, 2 * r, col, **kw)


def tower_bridge():
    m = Model()
    for s in (-1, 1):
        zc = s * (30.5 + 9.5)
        m.box(-17, 17, zc - 15, zc + 15, -4, 7, 'granite')
        m.box(-11, 11, zc - 9.5, zc + 9.5, 7, 50, 'stone')
        m.add('pyr', 0, 50, zc, 18, 9, 15, 'slate')
        for tx in (-9.5, 9.5):
            for tz in (-8, 8):
                m.round('cyl8', tx, zc + tz, 2.6, 7, 56, 'stone')
                m.round('pyr8', tx, zc + tz, 2.9, 56, 65, 'slate')
        z0, z1 = s * 49.5, s * 131.0
        m.box(-10, 10, min(z0, z1), max(z0, z1), 8.0, 10.0, 'steel')
        for k in range(8):
            a, b = z0 + (z1 - z0) * k / 8, z0 + (z1 - z0) * (k + 1) / 8
            t = (k + 0.5) / 8
            yc = 44.0 - 33.0 * t - 8.0 * t * (1 - t)
            for cx in (-10.5, 10.5):
                m.box(cx - 0.6, cx + 0.6, min(a, b), max(a, b), max(yc - 1.2, 10), max(yc + 1.2, 12), 'steel')
        zs = s * 138.0
        m.box(-9, 9, zs - 7, zs + 7, -2, 22, 'stone')
        m.add('pyr', 0, 22, zs, 16, 6, 12, 'slate')
        m.box(-10, 10, min(zs, s * 175), max(zs, s * 175), 7.5, 10.0, 'granite')
    m.box(-10, 10, -30.5, 30.5, 8.0, 10.0, 'steel')
    for wx in (-7.5, 7.5):
        m.box(wx - 1.8, wx + 1.8, -30.5, 30.5, 41.0, 46.0, 'steel')
    return m


def st_pauls():
    m = Model()
    m.plate(-48, 48, -112, 82, 'paving'); m.plate(-48, -30, -60, 60, 'grass'); m.plate(30, 48, -60, 60, 'grass')
    m.box(-18.5, 18.5, -80, -15, 0, 30, 'stone'); m.roof(-17, 17, -80, -15, 30, 36, 'lead')
    m.box(-18.5, 18.5, 15, 62, 0, 30, 'stone'); m.roof(-17, 17, 15, 62, 30, 36, 'lead')
    m.round('cyl', 0, 62, 12, 0, 26, 'stone'); m.round('dome', 0, 62, 12, 26, 33, 'lead')
    m.box(-37.5, 37.5, -15, 15, 0, 30, 'stone'); m.roof(-37.5, 37.5, -14, 14, 30, 36, 'lead', along_x=True)
    for s in (-1, 1):
        m.round('cyl', s * 37.5, 0, 9, 0, 20, 'stone')
    m.box(-17, 17, -17, 17, 30, 36, 'stone')
    m.round('cyl', 0, 0, 21, 30, 48, 'stone')
    m.round('cyl', 0, 0, 17.5, 48, 58, 'stone')
    m.round('dome', 0, 0, 17.0, 58, 85, 'lead')
    m.round('cyl8', 0, 0, 3.6, 84, 98, 'stone')
    m.round('dome', 0, 0, 3.6, 98, 103, 'lead')
    m.round('cyl', 0, 0, 0.9, 103, 108, 'stone'); m.round('cyl', 0, 0, 0.35, 108, 111, 'stone')
    m.box(-28, 28, -92, -80, 0, 22, 'stone')
    m.box(-16, 16, -95, -80, 22, 34, 'stone'); m.roof(-16, 16, -95, -88, 34, 41, 'lead')
    for s in (-1, 1):
        m.box(s * 22 - 6, s * 22 + 6, -92, -80, 0, 40, 'stone')
        m.round('cyl8', s * 22, -86, 5.2, 40, 56, 'stone')
        m.round('dome', s * 22, -86, 4.8, 56, 62, 'lead')
        m.round('pyr8', s * 22, -86, 1.6, 62, 67, 'lead')
    return m


def westminster():
    m = Model()
    m.plate(-75, 42, -128, 150, 'paving'); m.plate(42, 50, -128, 128, 'paving')
    m.box(20, 42, -125, 125, 0, 24, 'limestone'); m.roof(20, 42, -125, 125, 24, 30, 'iron')
    m.box(-48, -28, -105, 105, 0, 22, 'limestone'); m.roof(-48, -28, -105, 105, 22, 28, 'iron')
    for zc in (-105, -55, 0, 55, 105):
        m.box(-28, 20, zc - 8, zc + 8, 0, 22, 'limestone'); m.roof(-28, 20, zc - 8, zc + 8, 22, 28, 'iron', along_x=True)
    m.box(-70, -50, 30, 103, 0, 26, 'ragstone'); m.roof(-70, -50, 30, 103, 26, 41, 'slate')
    m.round('cyl8', 0, 0, 9, 22, 70, 'limestone'); m.round('pyr8', 0, 0, 9.5, 70, 91, 'iron')
    zc, xc = 140.0, -8.0
    m.box(xc - 6, xc + 6, zc - 6, zc + 6, 0, 55, 'limestone')
    m.box(xc - 6.8, xc + 6.8, zc - 6.8, zc + 6.8, 55, 70, 'limestone')
    m.box(xc - 5.5, xc + 5.5, zc - 5.5, zc + 5.5, 70, 78, 'limestone')
    m.add('pyr', xc, 78, zc, 11, 18, 11, 'iron')
    zv, xv = -112.0, -30.0
    m.box(xv - 11.5, xv + 11.5, zv - 11.5, zv + 11.5, 0, 88, 'limestone')
    for tx in (-10.5, 10.5):
        for tz in (-10.5, 10.5):
            m.round('cyl8', xv + tx, zv + tz, 1.8, 80, 92, 'limestone'); m.round('pyr8', xv + tx, zv + tz, 1.9, 92, 98, 'iron')
    m.add('pyr', xv, 88, zv, 20, 5, 20, 'iron')
    return m


def tower_of_london():
    m = Model()
    ox, oz = -12.0, -8.0
    m.plate(ox - 150, ox + 150, oz - 128, oz + 135, 'grass', own=True)
    m.plate(ox - 118, ox + 118, oz - 103, oz + 103, 'paving', own=True)
    m.plate(ox - 95, ox + 95, oz - 80, oz + 80, 'grass', own=True)
    m.plate(ox - 150, ox + 150, oz - 150, oz - 128, 'paving', own=True)
    m.box(-18, 18, -16.25, 16.25, 0, 27, 'whitestone')
    for tx, tz, rnd in ((-16, -14.25, 0), (16, -14.25, 0), (-16, 14.25, 0), (16, 14.25, 1)):
        if rnd:
            m.round('cyl', tx, tz, 4.5, 0, 31, 'whitestone')
        else:
            m.box(tx - 3, tx + 3, tz - 3, tz + 3, 0, 31, 'whitestone')
        m.round('dome', tx, tz, 3.4, 31, 36, 'lead'); m.round('cyl', tx, tz, 0.3, 36, 39, 'lead')
    for (hx, hz, h, t, col) in ((95, 80, 11, 4, 'ragstone'), (118, 103, 7, 3, 'ragstone')):
        m.box(ox - hx, ox + hx, oz + hz - t, oz + hz, 0, h, col, own=True)
        m.box(ox - hx, ox + hx, oz - hz, oz - hz + t, 0, h, col, own=True)
        m.box(ox - hx, ox - hx + t, oz - hz, oz + hz, 0, h, col, own=True)
        m.box(ox + hx - t, ox + hx, oz - hz, oz + hz, 0, h, col, own=True)
    for tx, tz in ((-95, -80), (95, -80), (-95, 80), (95, 80), (0, 80), (0, -80), (-95, 0), (95, 0)):
        m.round('cyl', ox + tx, oz + tz, 6.5, 0, 16, 'ragstone', own=True)
    return m


def buckingham():
    m = Model()
    m.plate(-75, 75, 58, 100, 'gravel'); m.plate(-36, 36, -38, 38, 'gravel')
    m.plate(-120, 120, -160, -62, 'grass')
    m.box(-54, 54, 38, 58, 0, 24, 'stone'); m.box(-53, 53, 39, 57, 24, 25.5, 'lead')
    m.box(-10, 10, 54, 60, 24, 28, 'stone')
    m.box(-70, 70, -62, -38, 0, 23, 'stone'); m.box(-69, 69, -61, -39, 23, 24.5, 'lead')
    for s in (-1, 1):
        x0, x1 = sorted((s * 36.0, s * 54.0))
        m.box(x0, x1, -38, 38, 0, 22, 'stone'); m.box(x0 + 1, x1 - 1, -37, 37, 22, 23.5, 'lead')
    return m


def battersea():
    m = Model()
    m.plate(-100, 12, -95, 95, 'yard')
    m.box(-86, -44, -70, 70, 0, 34, 'brick'); m.roof(-86, -44, -70, 70, 34, 38, 'slate')
    m.box(-86.3, -43.7, -70.3, 70.3, 0, 6, 'darkbrick')
    m.box(-44, 0, -66, 66, 0, 46, 'brick')
    m.box(-41, -3, -63, 63, 46, 51, 'brick'); m.box(-38, -6, -60, 60, 51, 53, 'lightbrick')
    m.box(-44.3, 0.3, -66.3, 66.3, 0, 7, 'darkbrick'); m.box(-44.2, 0.2, -66.2, 66.2, 40, 43, 'lightbrick')
    for zf in (-66.6, 66.0):
        x = -40.0
        while x <= -4.0:
            m.box(x - 0.9, x + 0.9, zf, zf + 0.6, 7, 46, 'lightbrick'); x += 4.5
    zl = -60.0
    while zl <= 60.0:
        m.box(0.0, 0.6, zl - 0.9, zl + 0.9, 7, 46, 'lightbrick'); zl += 6.0
    for s in (-1, 1):
        zc = s * 70.0
        m.box(-52, -32, zc - 10, zc + 10, 0, 50, 'brick'); m.box(-52.3, -31.7, zc - 10.3, zc + 10.3, 0, 7, 'darkbrick')
        m.box(-50, -34, zc - 8, zc + 8, 50, 56, 'brick'); m.box(-48, -36, zc - 6, zc + 6, 56, 60, 'lightbrick')
        m.round('cyl8', -42, zc, 4.6, 60, 64, 'concrete')
        m.round('cyl8', -42, zc, 4.2, 64, 98, 'concrete')
        m.round('cyl8', -42, zc, 4.7, 98, 101, 'concrete'); m.round('cyl', -42, zc, 4.3, 101, 103, 'concrete')
    return m


def dover_castle():
    m = Model()
    m.plate(-52, 52, -44, 44, 'grass', own=True)
    m.box(-15, 15, -15, 15, 0, 26, 'ragstone', own=True)
    for tx in (-13.5, 13.5):
        for tz in (-13.5, 13.5):
            m.box(tx - 2.5, tx + 2.5, tz - 2.5, tz + 2.5, 0, 30, 'ragstone', own=True)
    hx, hz, t = 52, 44, 3
    for (a, b, c, d) in ((-hx, hx, hz - t, hz), (-hx, hx, -hz, -hz + t), (-hx, -hx + t, -hz, hz), (hx - t, hx, -hz, hz)):
        m.box(a, b, c, d, 0, 9, 'ragstone', own=True)
    for tx, tz in ((-hx, -hz), (hx, -hz), (-hx, hz), (hx, hz), (0, hz), (0, -hz), (-hx, 0), (hx, 0)):
        m.box(tx - 4, tx + 4, tz - 4, tz + 4, 0, 13, 'ragstone', own=True)
    ring_wall(m, 150, 230, 8, 30, 'ragstone', towers=3, tower_r=5.0, tower_h=12)
    m.box(-157, -143, -52, -28, 0, 16, 'ragstone', own=True)
    for tz in (-52, -28):
        m.round('cyl8', -150, tz, 5, 0, 19, 'ragstone', own=True)
    m.round('cyl8', 140, 165, 5, 0, 13, 'ragstone', own=True)
    m.box(150, 170, 140, 185, 0, 10, 'ragstone', own=True); m.roof(150, 170, 140, 185, 10, 15, 'slate', own=True)
    m.box(152, 168, 120, 138, 0, 18, 'ragstone', own=True)
    return m


def dover_cliffs(water, chunk_m=500.0, step_m=20.0):
    from scipy import ndimage
    at, res, TOP = water.at, water.res, water.top
    u0, u1, v0, v1 = 367500.0, 379500.0, 311500.0, 319500.0
    c0, c1, r0, r1 = int(u0 / res), int(u1 / res), int((TOP - v1) / res), int((TOP - v0) / res)
    A = at[r0:r1, c0:c1] & 0x1F
    sea = ndimage.gaussian_filter((A == 20).astype(float), 1.0)
    chalk = ndimage.binary_dilation(A == 29, iterations=2)
    def field(u, v):
        x = u / res - c0 - 0.5; y = (TOP - v) / res - r0 - 0.5
        i = np.clip(np.floor(x).astype(int), 0, sea.shape[1] - 2); j = np.clip(np.floor(y).astype(int), 0, sea.shape[0] - 2)
        fx = np.clip(x - i, 0, 1); fy = np.clip(y - j, 0, 1)
        return (sea[j, i] * (1 - fx) * (1 - fy) + sea[j, i + 1] * fx * (1 - fy) + sea[j + 1, i] * (1 - fx) * fy + sea[j + 1, i + 1] * fx * fy)
    us = np.arange(u0 + 60, u1 - 60, step_m); vs = np.arange(v0 + 60, v1 - 60, step_m)
    U, V = np.meshgrid(us, vs); F = field(U, V) - 0.5
    segs = []
    for j in range(len(vs) - 1):
        for i in range(len(us) - 1):
            c = [(us[i], vs[j], F[j, i]), (us[i + 1], vs[j], F[j, i + 1]), (us[i + 1], vs[j + 1], F[j + 1, i + 1]), (us[i], vs[j + 1], F[j + 1, i])]
            pts = []
            for k in range(4):
                a, b = c[k], c[(k + 1) % 4]
                if (a[2] > 0) != (b[2] > 0):
                    t = a[2] / (a[2] - b[2]); pts.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
            if len(pts) == 2:
                segs.append(pts)
    out = []
    for (pa, pb) in segs:
        mu, mv = (pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2
        L = math.hypot(pb[0] - pa[0], pb[1] - pa[1])
        if L < 2:
            continue
        tu, tv = (pb[0] - pa[0]) / L, (pb[1] - pa[1]) / L
        nu, nv = -tv, tu
        if field(np.array(mu + nu * 20), np.array(mv + nv * 20)) > field(np.array(mu - nu * 20), np.array(mv - nv * 20)):
            nu, nv = -nu, -nv
        ci = int((mu + nu * 60) / res) - c0; cj = int((TOP - (mv + nv * 60)) / res) - r0
        if not (0 <= cj < chalk.shape[0] and 0 <= ci < chalk.shape[1] and chalk[cj, ci]):
            continue
        out.append((mu, mv, L, math.degrees(math.atan2(nu, nv)) % 360.0))
    out.sort(key=lambda q: (q[0], q[1]))
    groups = {}
    for q in out:
        groups.setdefault(int(q[0] // chunk_m), []).append(q)
    res_l = []
    for g, qs in sorted(groups.items()):
        ou = sum(q[0] for q in qs) / len(qs); ov = sum(q[1] for q in qs) / len(qs)
        m = Model()
        for (mu, mv, L, b) in qs:
            cu, cv = mu + 2.0 * math.sin(math.radians(b)), mv + 2.0 * math.cos(math.radians(b))
            m.add('box', cu - ou, 70.0, cv - ov, 4.0, 0.5, L + 3.0, 'chalk', yaw=b - 90.0, own='cliff')
        res_l.append((f'dover_cliffs_{g}', 'Dover chalk cliffs', ou, ov, m))
    return res_l


def water_edge(water, box, step_m=20.0, codes=(20, 21)):
    from scipy import ndimage
    at, res, TOP = water.at, water.res, water.top
    u0, u1, v0, v1 = box
    c0, c1, r0, r1 = int(u0 / res) - 2, int(u1 / res) + 2, int((TOP - v1) / res) - 2, int((TOP - v0) / res) + 2
    A = np.isin(at[r0:r1, c0:c1] & 0x1F, codes)
    sea = ndimage.gaussian_filter(A.astype(float), 1.0)
    def field(u, v):
        x = np.asarray(u) / res - c0 - 0.5; y = (TOP - np.asarray(v)) / res - r0 - 0.5
        i = np.clip(np.floor(x).astype(int), 0, sea.shape[1] - 2); j = np.clip(np.floor(y).astype(int), 0, sea.shape[0] - 2)
        fx = np.clip(x - i, 0, 1); fy = np.clip(y - j, 0, 1)
        return (sea[j, i] * (1 - fx) * (1 - fy) + sea[j, i + 1] * fx * (1 - fy) + sea[j + 1, i] * (1 - fx) * fy + sea[j + 1, i + 1] * fx * fy)
    us = np.arange(u0, u1, step_m); vs = np.arange(v0, v1, step_m)
    U, V = np.meshgrid(us, vs); F = field(U, V) - 0.5
    out = []
    for j in range(len(vs) - 1):
        for i in range(len(us) - 1):
            c = [(us[i], vs[j], F[j, i]), (us[i + 1], vs[j], F[j, i + 1]), (us[i + 1], vs[j + 1], F[j + 1, i + 1]), (us[i], vs[j + 1], F[j + 1, i])]
            pts = []
            for k in range(4):
                a, b = c[k], c[(k + 1) % 4]
                if (a[2] > 0) != (b[2] > 0):
                    t = a[2] / (a[2] - b[2]); pts.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
            if len(pts) != 2:
                continue
            (pa, pb) = pts
            L = math.hypot(pb[0] - pa[0], pb[1] - pa[1])
            if L < 2:
                continue
            mu, mv = (pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2
            nu, nv = -(pb[1] - pa[1]) / L, (pb[0] - pa[0]) / L
            if field(mu + nu * 20, mv + nv * 20) > field(mu - nu * 20, mv - nv * 20):
                nu, nv = -nu, -nv
            out.append((mu, mv, L, math.degrees(math.atan2(nu, nv)) % 360.0))
    return out

EMBANKMENTS = [
    ('victoria_embankment', 'Victoria Embankment', 1, [(51.50100, -0.12350), (51.50630, -0.12130), (51.50980, -0.11700),
                                                    (51.51080, -0.11200), (51.51030, -0.10450)]),
    ('albert_embankment', 'Albert Embankment', 1, [(51.50030, -0.12050), (51.49450, -0.12220), (51.48680, -0.12520)]),
    ('chelsea_embankment', 'Chelsea Embankment', -1, [(51.48550, -0.14980), (51.48320, -0.16650), (51.48180, -0.17300)]),
]


def embankments(cal, water, corridor_m=130.0):
    res_l = []
    for lid, name, side, pts in EMBANKMENTS:
        line = [london_T(*map(float, cal.ll2uv(la, lo))) for la, lo in pts]
        us = [p[0] for p in line]; vs = [p[1] for p in line]
        box = (min(us) - 400, max(us) + 400, min(vs) - 400, max(vs) + 400)
        def near(q):
            best, bd = 1e9, None
            for (a, b) in zip(line, line[1:]):
                dx, dy = b[0] - a[0], b[1] - a[1]; t = max(0.0, min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / (dx * dx + dy * dy)))
                dd = math.hypot(q[0] - a[0] - t * dx, q[1] - a[1] - t * dy)
                if dd < best: best, bd = dd, (dx, dy)
            left = (-bd[1], bd[0])
            return best < corridor_m and side * (math.sin(math.radians(q[3])) * left[0] + math.cos(math.radians(q[3])) * left[1]) > 0
        pieces = [q for q in water_edge(water, box, 10.0) if near(q)]
        if not pieces:
            print(f'  {lid}: no drawn water edge near its line'); continue
        ou = sum(q[0] for q in pieces) / len(pieces); ov = sum(q[1] for q in pieces) / len(pieces)
        m = Model()
        for (mu, mv, L, b) in pieces:
            cu, cv = mu + 0.25 * math.sin(math.radians(b)), mv + 0.25 * math.cos(math.radians(b))
            m.add('box', cu - ou, -3.0, cv - ov, 1.5, 6.4, L + 1.0, 'embankment', yaw=b - 90.0, own=True)
            m.add('box', cu - ou, 3.4, cv - ov, 2.0, 0.45, L + 1.0, 'coping', yaw=b - 90.0, own=True)
        span = max(math.hypot(q[0] - ou, q[1] - ov) for q in pieces)
        res_l.append((lid, name, ou, ov, m, span, line))
    return res_l

def westminster_abbey():
    m = Model()
    m.plate(-48, 30, -125, 105, 'grass'); m.plate(14, 62, -86, -28, 'grass')
    for (z0, z1) in ((-92, -10), (10, 52)):
        m.box(-6.5, 6.5, z0, z1, 0, 31, 'abbeystone'); m.roof(-6.8, 6.8, z0, z1, 31, 40, 'lead')
        for yb in (16.6, 30.4):
            m.box(-6.8, 6.8, z0, z1, yb, yb + 0.8, 'abbeylight')
        for sx in (-1, 1):
            x0, x1 = sorted((sx * 6.5, sx * 13.0))
            zz, k = z0, 0
            while zz < z1 - 0.1:
                m.box(x0, x1, zz, min(zz + 9.0, z1), 0, 17, 'abbeystone' if k % 2 else 'abbeystone2'); zz += 9.0; k += 1
            m.roof(x0, x1, z0, z1, 17, 20, 'lead')
            sx0, sx1 = sorted((sx * 12.9, sx * 13.25)); m.box(sx0, sx1, z0, z1, 3.0, 3.6, 'abbeylight')
            zb = z0 + 5
            while zb < z1 - 2:
                bx0, bx1 = sorted((sx * 13.0, sx * 15.5))
                m.box(bx0, bx1, zb - 0.9, zb + 0.9, 0, 26, 'abbeylight')
                m.round('pyr8', sx * 14.2, zb, 1.1, 26, 31, 'abbeylight')
                if zb + 8 < z1:
                    wx0, wx1 = sorted((sx * 6.5, sx * 6.8)); m.box(wx0, wx1, zb + 2.0, zb + 7.0, 19.5, 29.0, 'window')
                    ax0, ax1 = sorted((sx * 13.0, sx * 13.3)); m.box(ax0, ax1, zb + 2.0, zb + 7.0, 4.0, 13.5, 'window')
                zb += 9
    m.box(-40, 40, -10, 10, 0, 31, 'abbeystone'); m.roof(-40, 40, -9, 9, 31, 40, 'lead', along_x=True)
    for sx in (-1, 1):
        m.round('pyr8', sx * 40, -8, 1.6, 31, 42, 'abbeylight'); m.round('pyr8', sx * 40, 8, 1.6, 31, 42, 'abbeylight')
        ex0, ex1 = sorted((sx * 40.0, sx * 40.3)); m.box(ex0, ex1, -5, 5, 12, 28, 'window')
        m.round('cyl', sx * 40.15, 0, 4.5, 28.5, 29.0, 'window')
    m.box(-8, 8, -8, 8, 31, 46, 'abbeystone'); m.add('pyr', 0, 46, 0, 16, 3, 16, 'lead')
    for tx in (-7.5, 7.5):
        for tz in (-7.5, 7.5):
            m.round('pyr8', tx, tz, 1.2, 46, 50, 'abbeylight')
    m.round('cyl8', 0, 52, 11, 0, 31, 'abbeystone'); m.round('pyr8', 0, 52, 11.5, 31, 39, 'lead')
    m.box(-12, 12, 62, 97, 0, 24, 'abbeystone'); m.roof(-12, 12, 62, 97, 24, 29, 'lead')
    m.round('cyl8', 0, 97, 10, 0, 24, 'abbeystone')
    for tx in (-12, 12):
        for k in range(4):
            m.round('pyr8', tx, 66 + k * 9, 1.0, 24, 31, 'abbeylight')
    for sx in (-1, 1):
        x0, x1 = sorted((sx * 4.0, sx * 15.0))
        m.box(x0, x1, -104, -92, 0, 54, 'abbeystone')
        for bx in (x0 + 0.7, x1 - 0.7):
            m.box(bx - 0.7, bx + 0.7, -104.6, -103.9, 0, 54, 'abbeylight')
            m.box(bx - 0.7, bx + 0.7, -92.1, -91.4, 0, 54, 'abbeylight')
        for yb in (20.0, 37.5):
            m.box(x0 - 0.2, x1 + 0.2, -104.3, -91.7, yb, yb + 0.9, 'abbeylight')
        m.box(x0 + 0.5, x1 - 0.5, -103.5, -92.5, 54, 58, 'abbeylight')
        for tx in (x0 + 1, x1 - 1):
            for tz in (-103, -93):
                m.round('cyl8', tx, tz, 1.3, 54, 61, 'abbeylight'); m.round('pyr8', tx, tz, 1.4, 61, 69, 'abbeylight')
        for k in range(2):
            m.round('pyr8', (x0 + x1) / 2 + (k - 0.5) * 4.0, -103, 0.8, 58, 64, 'abbeylight')
        xc = (x0 + x1) / 2
        m.box(xc - 2.5, xc + 2.5, -104.3, -104.0, 40, 50, 'window'); m.box(xc - 1.5, xc + 1.5, -104.3, -104.0, 24, 32, 'window')
        ox0, ox1 = sorted((sx * 15.0, sx * 15.3)); m.box(ox0, ox1, -100.5, -95.5, 40, 50, 'window')
    m.box(-4, 4, -103, -92, 0, 38, 'abbeystone'); m.roof(-4, 4, -103, -92, 38, 44, 'lead')
    m.box(-3, 3, -103.4, -103.0, 14, 33, 'window'); m.box(-1.8, 1.8, -103.4, -103.0, 3, 11, 'window')
    for (a, b, c, d) in ((14, 62, -86, -80), (14, 62, -34, -28), (14, 20, -86, -28), (56, 62, -86, -28)):
        m.box(a, b, c, d, 0, 9, 'abbeystone'); m.roof(a, b, c, d, 9, 12, 'slate', along_x=(b - a > d - c))
    return m

def cathedral(L, nave_w, wall_h, roof_h, tower_xyz, west_towers=None, spire=None, transept=None, col='abbeystone', lead='lead'):
    m = Model()
    m.plate(-nave_w - 25, nave_w + 25, -L / 2 - 25, L / 2 + 25, 'grass')
    hw = nave_w / 2
    m.box(-hw, hw, -L / 2, L / 2, 0, wall_h, col); m.roof(-hw - 0.3, hw + 0.3, -L / 2, L / 2, wall_h, wall_h + roof_h, lead)
    for sx in (-1, 1):
        x0, x1 = sorted((sx * hw, sx * (hw + 7)))
        m.box(x0, x1, -L / 2 + 6, L / 2 - 10, 0, wall_h * 0.55, col); m.roof(x0, x1, -L / 2 + 6, L / 2 - 10, wall_h * 0.55, wall_h * 0.55 + 3, lead)
        z = -L / 2 + 10
        while z < L / 2 - 12:
            bx0, bx1 = sorted((sx * (hw + 7), sx * (hw + 9)))
            m.box(bx0, bx1, z - 0.8, z + 0.8, 0, wall_h * 0.8, 'abbeylight'); z += 9
    if transept:
        tl, tz = transept
        m.box(-tl / 2, tl / 2, tz - 9, tz + 9, 0, wall_h, col); m.roof(-tl / 2, tl / 2, tz - 9, tz + 9, wall_h, wall_h + roof_h, lead, along_x=True)
    tw, th, tz = tower_xyz
    m.box(-tw / 2, tw / 2, tz - tw / 2, tz + tw / 2, wall_h, th, col)
    for tx in (-tw / 2 + 1, tw / 2 - 1):
        for tzz in (tz - tw / 2 + 1, tz + tw / 2 - 1):
            m.round('pyr8', tx, tzz, 1.3, th, th + 6, 'abbeylight')
    if spire:
        m.round('pyr8', 0, tz, tw * 0.42, th, th + spire, lead)
    if west_towers:
        ww, wh = west_towers
        for sx in (-1, 1):
            cx = sx * (hw + 2)
            m.box(cx - ww / 2, cx + ww / 2, -L / 2 - ww, -L / 2, 0, wh, col)
            for tx in (cx - ww / 2 + 1, cx + ww / 2 - 1):
                m.round('pyr8', tx, -L / 2 - ww + 1, 1.1, wh, wh + 5, 'abbeylight'); m.round('pyr8', tx, -L / 2 - 1, 1.1, wh, wh + 5, 'abbeylight')
    return m


def canterbury():
    m = cathedral(160.0, 14.0, 24.0, 9.0, (16.0, 66.0, -5.0), west_towers=(11.0, 46.0), transept=(56.0, -5.0))
    m.box(-25, 25, 30, 48, 0, 22, 'abbeystone'); m.roof(-25, 25, 30, 48, 22, 30, 'lead', along_x=True)
    m.round('cyl8', 0, 82, 10, 0, 20, 'abbeystone'); m.round('pyr8', 0, 82, 10.5, 20, 26, 'lead')
    return m


def rochester_castle():
    m = Model()
    m.plate(-60, 60, -50, 60, 'grass', own=True)
    m.box(-10.5, 10.5, -10.5, 10.5, 0, 34, 'ragstone', own=True)
    for tx, tz, rnd in ((-10.5, -10.5, 0), (10.5, -10.5, 1), (-10.5, 10.5, 0), (10.5, 10.5, 0)):
        if rnd:
            m.round('cyl8', tx, tz, 3.4, 0, 38, 'ragstone', own=True)
        else:
            m.box(tx - 3, tx + 3, tz - 3, tz + 3, 0, 38, 'ragstone', own=True)
    for (a, b, c, d) in ((-58, 58, 56, 59), (-58, -55, -48, 58), (55, 58, -48, 58)):
        m.box(a, b, c, d, 0, 8, 'ragstone', own=True)
    return m


def rochester_bridge():
    m = Model()
    m.box(-10, 10, -95, 95, 6.0, 8.0, 'steel')
    for zc in (-28.0, 28.0):
        m.box(-11, 11, zc - 4, zc + 4, -4, 6, 'granite')
    for (z0, z1) in ((-85, -28), (-28, 28), (28, 85)):
        n = 8
        for k in range(n):
            a, b = z0 + (z1 - z0) * k / n, z0 + (z1 - z0) * (k + 1) / n
            t = (k + 0.5) / n; yc = 8 + 14 * 4 * t * (1 - t)
            for cx in (-9.5, 9.5):
                m.box(cx - 0.6, cx + 0.6, a, b, yc - 0.8, yc + 0.8, 'steel')
    return m


def royal_pavilion():
    m = Model()
    m.plate(-70, 70, -40, 40, 'grass')
    m.box(-60, 60, -12, 12, 0, 12, 'whitestone'); m.box(-60, 60, -12.5, -12, 0, 12, 'whitestone')
    m.round('cyl8', 0, 0, 11, 12, 18, 'whitestone'); m.round('dome', 0, 0, 13, 18, 34, 'whitestone')
    m.round('pyr8', 0, 0, 1.5, 34, 39, 'whitestone')
    for tx in (-38, 38):
        m.round('cyl8', tx, 0, 7, 12, 16, 'whitestone'); m.round('dome', tx, 0, 8, 16, 26, 'whitestone')
    for tx in (-58, -22, 22, 58):
        for tz in (-11, 11):
            m.round('cyl8', tx, tz, 1.0, 12, 22, 'whitestone'); m.round('pyr8', tx, tz, 1.2, 22, 26, 'whitestone')
    return m


def arundel_castle():
    m = Model()
    m.plate(-90, 90, -70, 70, 'grass', own=True)
    m.round('cyl8', -70, 40, 18, 0, 14, 'ragstone', own=True); m.round('cyl8', -70, 40, 22, -8, 0, 'grass', own=True)
    m.box(-40, 60, -40, 30, 0, 18, 'ragstone', own=True); m.roof(-40, 60, -40, 30, 18, 24, 'slate', along_x=True, own=True)
    for (tx, tz) in ((-40, -40), (60, -40), (-40, 30), (60, 30)):
        m.box(tx - 6, tx + 6, tz - 6, tz + 6, 0, 26, 'ragstone', own=True)
    m.box(10, 24, -46, -34, 0, 32, 'ragstone', own=True)
    return m


def chichester():
    m = cathedral(125.0, 12.0, 20.0, 8.0, (13.0, 40.0, 0.0), spire=44.0, transept=(48.0, 0.0), col='abbeystone')
    m.box(-38, -28, -60, -50, 0, 36, 'abbeystone')
    return m


def ring_wall(m, rx, rz, h, n, col, towers=0, tower_r=4.0, tower_h=None, gap=None):
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        if gap and gap[0] <= k < gap[1]:
            continue
        am = (a0 + a1) / 2
        x, z = rx * math.sin(am), rz * math.cos(am)
        seg = math.hypot(rx * (math.sin(a1) - math.sin(a0)), rz * (math.cos(a1) - math.cos(a0))) + 1
        yaw = math.degrees(math.atan2(rx * math.cos(am), -rz * math.sin(am)))
        m.add('box', x, 0, z, 2.5, h, seg, col, yaw=yaw, own=True)
        if towers and k % towers == 0:
            m.round('cyl8', rx * math.sin(a0), rz * math.cos(a0), tower_r, 0, tower_h or h + 3, col, own=True)


def pevensey():
    m = Model()
    m.plate(-130, 130, -90, 90, 'grass', own=True)
    ring_wall(m, 125, 85, 7, 28, 'ragstone', towers=3, tower_r=4.5, tower_h=8, gap=(9, 11))
    m.plate(50, 110, -70, -20, 'grass', own=True)
    for (a, b, c, d) in ((50, 110, -72, -69), (50, 53, -72, -20), (107, 110, -72, -20), (50, 110, -23, -20)):
        m.box(a, b, c, d, 0, 10, 'ragstone', own=True)
    for (tx, tz) in ((50, -20), (110, -20), (50, -72), (80, -20)):
        m.round('cyl8', tx, tz, 5, 0, 14, 'ragstone', own=True)
    return m


def hastings_castle():
    m = Model()
    m.plate(-60, 60, -35, 35, 'grass', own=True)
    ring_wall(m, 55, 32, 6, 16, 'ragstone', towers=4, tower_r=3.5, tower_h=9, gap=(5, 9))
    m.box(-10, 10, 0, 6, 0, 14, 'ragstone', own=True); m.box(-3, 3, 0.5, 5.5, 0, 9, 'window', own=True)
    return m


def lewes_castle():
    m = Model()
    m.round('cyl', 0, 0, 30, -6, 6, 'grass', own=True)
    ring_wall(m, 20, 20, 8, 12, 'ragstone', towers=6, tower_r=5, tower_h=16)
    m.box(-12, 12, -70, -60, 0, 16, 'ragstone', own=True)
    for tx in (-11, 11):
        m.round('cyl8', tx, -70, 3.5, 0, 19, 'ragstone', own=True)
    return m


def tudor_castle(lunettes=6, keep_r=11.0, ring_r=30.0):
    m = Model()
    m.round('cyl', 0, 0, ring_r + 14, -3, -2.5, 'grass', own=True)
    m.round('cyl8', 0, 0, keep_r, 0, 15, 'ragstone', own=True)
    m.round('cyl8', 0, 0, keep_r * 0.6, 15, 19, 'ragstone', own=True)
    for k in range(lunettes):
        a = 2 * math.pi * k / lunettes
        m.round('cyl8', ring_r * math.sin(a), ring_r * math.cos(a), 10, 0, 9, 'ragstone', own=True)
        b = a + math.pi / lunettes
        m.round('cyl8', (keep_r + 7) * math.sin(b), (keep_r + 7) * math.cos(b), 6, 0, 12, 'ragstone', own=True)
    return m


def dover_harbour(water):
    at, res, TOP = water.at, water.res, water.top
    u0, u1, v0, v1 = 375500.0, 378500.0, 314800.0, 317200.0
    c0, c1, r0, r1 = int(u0 / res), int(u1 / res), int((TOP - v1) / res), int((TOP - v0) / res)
    sea = np.isin(at[r0:r1, c0:c1] & 0x1F, (20, 21))
    thin = []
    for j in range(1, sea.shape[0] - 1):
        for i in range(1, sea.shape[1] - 1):
            if sea[j, i]:
                continue
            if ((sea[j, i - 1] and sea[j, i + 1]) or (sea[j - 1, i] and sea[j + 1, i]) or (sea[j - 1, i - 1] and sea[j + 1, i + 1])
                    or (sea[j - 1, i + 1] and sea[j + 1, i - 1])):
                thin.append((i, j))
    left = set(thin); runs = []
    while left:
        seed = left.pop(); run = [seed]; stack = [seed]
        while stack:
            a = stack.pop()
            for b in list(left):
                if abs(a[0] - b[0]) <= 3 and abs(a[1] - b[1]) <= 3:
                    left.discard(b); run.append(b); stack.append(b)
        if len(run) >= 3:
            runs.append(run)
    m = Model(); ou = (u0 + u1) / 2; ov = (v0 + v1) / 2
    for run in runs:
        P = np.array([((c0 + i + 0.5) * res, TOP - (r0 + j + 0.5) * res) for i, j in run])
        c = P.mean(axis=0); _, _, vt = np.linalg.svd(P - c); d = vt[0]
        t = (P - c) @ d; L = t.max() - t.min() + res; mid = c + d * (t.max() + t.min()) / 2
        if L < 80:
            continue
        b = math.degrees(math.atan2(d[0], d[1]))
        m.add('box', mid[0] - ou, -3.0, mid[1] - ov, 12.0, 11.0, L, 'granite', yaw=b, own=True)
        m.add('box', mid[0] - ou, 8.0, mid[1] - ov, 13.0, 0.6, L, 'coping', yaw=b, own=True)
    return ou, ov, m


def bodiam():
    m = Model()
    m.plate(-62, 62, -62, 66, 'moat', own=True)
    m.plate(-30, 30, -28, 28, 'grass', own=True)
    for (a, b, c, d) in ((-27, 27, 24, 28), (-27, 27, -28, -24), (-28, -24, -27, 27), (24, 28, -27, 27)):
        m.box(a, b, c, d, 0, 13, 'ragstone', own=True)
    for tx in (-27, 27):
        for tz in (-27, 27):
            m.round('cyl8', tx, tz, 5.5, 0, 18, 'ragstone', own=True)
    for (tx, tz) in ((0, -27), (-27, 0), (27, 0)):
        m.box(tx - 4, tx + 4, tz - 4, tz + 4, 0, 17, 'ragstone', own=True)
    for tx in (-6, 6):
        m.box(tx - 4, tx + 4, 24, 32, 0, 20, 'ragstone', own=True)
    m.box(-2, 2, 32, 62, 1.0, 2.5, 'ragstone', own=True)
    return m


def leeds_castle():
    m = Model()
    m.add('cyl', -5, -0.5, 0, 230.0, 0.8, 190.0, 'moat', own=True)
    m.add('cyl', -5, -0.4, -2, 112.0, 0.8, 95.0, 'grass', own=True)
    m.box(-40, 25, -25, 15, 0, 15, 'ragstone', own=True); m.roof(-40, 25, -25, 15, 15, 21, 'slate', along_x=True, own=True)
    for (tx, tz) in ((-40, -25), (25, -25), (-40, 15), (25, 15)):
        m.box(tx - 4, tx + 4, tz - 4, tz + 4, 0, 20, 'ragstone', own=True)
    m.plate(28, 60, 0, 32, 'grass', own=True)
    m.round('cyl8', 44, 16, 15, 0, 14, 'ragstone', own=True); m.round('pyr8', 44, 16, 15.5, 14, 19, 'slate', own=True)
    return m


def lancing_chapel():
    m = Model()
    m.plate(-25, 25, -70, 65, 'grass', own=True)
    m.box(-11, 11, -55, 45, 0, 33, 'abbeystone', own=True); m.roof(-11.3, 11.3, -55, 45, 33, 45, 'slate', own=True)
    m.round('cyl8', 0, 45, 11, 0, 33, 'abbeystone', own=True); m.round('pyr8', 0, 45, 11.5, 33, 43, 'slate', own=True)
    z = -50
    while z < 44:
        for sx in (-1, 1):
            x0, x1 = sorted((sx * 11.0, sx * 15.0))
            m.box(x0, x1, z - 0.9, z + 0.9, 0, 28, 'abbeylight', own=True)
            m.round('pyr8', sx * 13.0, z, 1.2, 28, 34, 'abbeylight', own=True)
        z += 9.5
    m.box(-12, 12, -58, -55, 0, 40, 'abbeystone', own=True)
    m.box(-4, 4, -58.4, -58.0, 10, 34, 'window', own=True)
    return m


def rochester_cathedral():
    return cathedral(100.0, 10.0, 18.0, 7.0, (11.0, 30.0, 10.0), spire=17.0, transept=(42.0, 10.0), col='abbeystone')


def herstmonceux():
    m = Model()
    m.plate(-60, 60, -62, 58, 'moat', own=True)
    m.plate(-34, 34, -34, 34, 'grass', own=True)
    for (a, b, c, d) in ((-32, 32, 29, 32), (-32, 32, -32, -29), (-32, -29, -32, 32), (29, 32, -32, 32)):
        m.box(a, b, c, d, 0, 12, 'brick', own=True)
    for k in range(-2, 3):
        for (tx, tz) in ((k * 15, 32), (-32, k * 15), (32, k * 15)):
            m.round('cyl8', tx, tz, 2.6, 0, 15, 'brick', own=True)
    for tx in (-5, 5):
        m.round('cyl8', tx, -33, 3.2, 0, 24, 'brick', own=True)
    m.box(-5, 5, -35, -30, 0, 19, 'brick', own=True)
    m.box(-1.5, 1.5, -58, -35, 0.5, 2.0, 'brick', own=True)
    return m


def battle_abbey():
    m = Model()
    m.plate(-40, 120, -150, 10, 'grass', own=True)
    m.box(-12, 12, -8, 8, 0, 16, 'ragstone', own=True)
    for tx in (-12, 12):
        for tz in (-8, 8):
            m.round('cyl8', tx, tz, 2.4, 0, 22, 'ragstone', own=True)
    m.box(12, 90, -6, 6, 0, 9, 'ragstone', own=True); m.roof(12, 90, -6, 6, 9, 13, 'slate', along_x=True, own=True)
    m.box(-30, -15, -80, -10, 0, 14, 'ragstone', own=True); m.roof(-30, -15, -80, -10, 14, 19, 'slate', own=True)
    m.box(20, 30, -140, -60, 0, 12, 'ragstone', own=True)
    return m


def rye_church():
    m = Model()
    m.box(-10, 10, -30, 25, 0, 13, 'ragstone', own=True); m.roof(-10.3, 10.3, -30, 25, 13, 19, 'tile', own=True)
    m.box(-17, 17, -6, 6, 0, 13, 'ragstone', own=True); m.roof(-17, 17, -6, 6, 13, 18, 'tile', along_x=True, own=True)
    m.box(-5, 5, -5, 5, 13, 26, 'ragstone', own=True); m.add('pyr', 0, 26, 0, 10.5, 4, 10.5, 'lead', own=True)
    m.box(60, 72, -90, -78, 0, 12, 'ragstone', own=True)
    for (tx, tz) in ((60, -90), (72, -90), (60, -78), (72, -78)):
        m.round('cyl8', tx, tz, 2.4, 0, 14, 'ragstone', own=True)
    return m


def st_bartholomews():
    m = Model()
    m.box(-9, 9, -40, 30, 0, 32, 'brick'); m.roof(-9.3, 9.3, -40, 30, 32, 42, 'slate')
    m.box(-9.2, 9.2, -40.4, -40.0, 18, 30, 'window')
    return m


def boulogne_basilica():
    m = Model()
    m.box(-12, 12, -60, 20, 0, 24, 'whitestone'); m.roof(-12.3, 12.3, -60, 20, 24, 32, 'slate')
    m.box(-28, 28, -8, 8, 0, 24, 'whitestone'); m.roof(-28, 28, -8, 8, 24, 31, 'slate', along_x=True)
    m.round('cyl8', 0, 0, 14, 24, 62, 'whitestone')
    m.round('dome', 0, 0, 13.5, 62, 86, 'lead')
    m.round('cyl8', 0, 0, 3.5, 86, 96, 'whitestone'); m.round('dome', 0, 0, 3.5, 96, 101, 'lead')
    m.box(-14, 14, -66, -60, 0, 30, 'whitestone')
    return m


def calais_town_hall():
    m = Model()
    m.plate(-50, 50, -60, 40, 'paving')
    m.box(-45, 45, -12, 12, 0, 16, 'brick'); m.roof(-45, 45, -12, 12, 16, 26, 'slate', along_x=True)
    for tx in (-45, 45):
        m.box(tx - 5, tx + 5, -12, 12, 0, 24, 'brick'); m.roof(tx - 5, tx + 5, -12, 12, 24, 30, 'slate')
    m.box(-6, 6, -6, 6, 0, 50, 'brick'); m.box(-6.5, 6.5, -6.5, 6.5, 50, 55, 'whitestone')
    m.round('cyl8', 0, 0, 5.0, 55, 63, 'brick'); m.round('dome', 0, 0, 5.2, 63, 68, 'lead'); m.round('pyr8', 0, 0, 1.5, 68, 75, 'lead')
    return m


def lighthouse_tower(h, r, col='whitestone', lantern_col='iron'):
    m = Model()
    m.round('cyl8', 0, 0, r, 0, h * 0.5, col, own=True); m.round('cyl8', 0, 0, r * 0.85, h * 0.5, h * 0.88, col, own=True)
    m.round('cyl8', 0, 0, r * 1.05, h * 0.88, h * 0.9, lantern_col, own=True)
    m.round('cyl8', 0, 0, r * 0.6, h * 0.9, h * 0.97, 'window', own=True); m.round('dome', 0, 0, r * 0.62, h * 0.97, h, lantern_col, own=True)
    m.box(-r - 2, r + 6, -r - 2, r + 2, 0, 5, 'whitestone', own=True)
    return m


def dunkirk_belfry():
    m = Model()
    m.box(-7, 7, -7, 7, 0, 44, 'brick'); m.box(-7.3, 7.3, -7.3, 7.3, 44, 46, 'whitestone')
    for tx in (-6, 6):
        for tz in (-6, 6):
            m.round('pyr8', tx, tz, 1.2, 46, 52, 'brick')
    m.round('cyl8', 0, 0, 4.5, 46, 52, 'brick'); m.round('pyr8', 0, 0, 4.8, 52, 58, 'lead')
    return m


def tilbury_fort():
    m = Model()
    m.add('cyl8', 0, -0.5, 0, 300.0, 0.8, 270.0, 'moat', own=True)
    m.add('cyl8', 0, -0.4, 0, 210.0, 0.8, 190.0, 'grass', own=True)
    n = 5; R = 85.0
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        x0, z0, x1, z1 = R * math.sin(a0), R * math.cos(a0), R * math.sin(a1), R * math.cos(a1)
        L = math.hypot(x1 - x0, z1 - z0); yaw = math.degrees(math.atan2(x1 - x0, z1 - z0))
        m.add('box', (x0 + x1) / 2, 0, (z0 + z1) / 2, 4.0, 7.0, L, 'brick', yaw=yaw, own=True)
        bx, bz = (R + 14) * math.sin(a0), (R + 14) * math.cos(a0)
        m.add('pyr', bx, 0, bz, 34.0, 7.0, 34.0, 'grass', yaw=math.degrees(a0) + 45, own=True)
        m.add('box', bx, 0, bz, 26.0, 6.5, 26.0, 'brick', yaw=math.degrees(a0) + 45, own=True)
    m.box(-9, 9, -120, -110, 0, 12, 'stone', own=True)
    m.box(-30, 30, -20, 20, 0, 9, 'brick', own=True); m.roof(-30, 30, -20, 20, 9, 13, 'slate', along_x=True, own=True)
    return m


def upnor_castle():
    m = Model()
    m.box(-12, 12, 0, 20, 0, 14, 'ragstone', own=True); m.roof(-12, 12, 0, 20, 14, 19, 'tile', along_x=True, own=True)
    m.box(-4, 4, 20, 30, 0, 16, 'ragstone', own=True)
    m.add('pyr', 0, 0, -14, 34.0, 6.0, 26.0, 'ragstone', own=True); m.box(-14, 14, -20, 0, 0, 5, 'ragstone', own=True)
    return m

def crystal_palace_towers():
    m = Model()
    for zc in (0.0, 530.0):
        m.plate(-14, 14, zc - 14, zc + 14, 'paving')
        m.round('cyl8', 0, zc, 8.5, 0, 6, 'brick')
        m.round('cyl8', 0, zc, 6.5, 6, 58, 'concrete')
        m.round('cyl8', 0, zc, 5.6, 58, 72, 'concrete')
        m.round('cyl8', 0, zc, 7.2, 72, 82, 'iron')
        m.round('pyr8', 0, zc, 7.4, 82, 87, 'iron')
    return m


def wembley():
    m = Model()
    m.plate(-95, 95, -60, 60, 'grass')
    n = 20
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        ax, az = 135 * math.cos((a0 + a1) / 2), 100 * math.sin((a0 + a1) / 2)
        seg = math.hypot(135 * (math.cos(a1) - math.cos(a0)), 100 * (math.sin(a1) - math.sin(a0))) + 2
        am = (a0 + a1) / 2
        yaw = math.degrees(math.atan2(-135 * math.sin(am), 100 * math.cos(am)))
        m.add('box', ax, 0, az, 26.0, 18.0, seg, 'concrete', yaw=yaw)
        m.add('roof', ax, 18, az, 26.0, 3.0, seg, 'slate', yaw=yaw)
    for tx in (-22, 22):
        m.box(tx - 6, tx + 6, 100, 112, 0, 27, 'concrete')
        m.round('cyl8', tx, 106, 5.0, 27, 31, 'concrete')
        m.round('dome', tx, 106, 5.0, 31, 37, 'concrete')
        m.round('cyl', tx, 106, 0.3, 37, 46, 'iron')
    m.box(-16, 16, 101, 111, 0, 14, 'concrete')
    return m


def alexandra_palace():
    m = Model()
    m.plate(-150, 150, -80, 75, 'paving', own=True)
    m.box(-140, 140, -60, 60, 0, 22, 'brick', own=True); m.roof(-140, 140, -55, 55, 22, 34, 'slate', along_x=True, own=True)
    m.box(-35, 35, -60, 60, 22, 30, 'brick', own=True); m.roof(-35, 35, -60, 60, 30, 44, 'slate', own=True)
    for tx in (-140, 140):
        for tz in (-60, 60):
            m.box(tx - 9, tx + 9, tz - 9, tz + 9, 0, 28, 'brick', own=True)
            m.add('pyr', tx, 28, tz, 18, 6, 18, 'slate', own=True)
    m.box(126, 150, -72, -48, 28, 34, 'brick', own=True)
    m.add('pyr', 138, 34, -60, 10, 62, 10, 'steel', own=True)
    m.round('cyl', 138, -60, 0.4, 92, 100, 'steel', own=True)
    return m


def pier(length, width=10.0, head=(40.0, 30.0), gap=None, pavilion=True, deck=7.0):
    m = Model()
    z = 0.0
    while z < length:
        z1 = min(z + 40.0, length)
        if not (gap and z < gap[0] + gap[1] and z1 > gap[0]):
            m.box(-width / 2, width / 2, z, z1, deck, deck + 0.8, 'timber')
        elif gap:
            if z < gap[0]:
                m.box(-width / 2, width / 2, z, gap[0], deck, deck + 0.8, 'timber')
            if z1 > gap[0] + gap[1]:
                m.box(-width / 2, width / 2, gap[0] + gap[1], z1, deck, deck + 0.8, 'timber')
        for px in (-width / 2 + 0.6, width / 2 - 0.6):
            m.box(px - 0.5, px + 0.5, z1 - 0.5, z1 + 0.5, -4, deck, 'iron')
        z = z1
    hw, hl = head
    m.box(-hw / 2, hw / 2, length, length + hl, deck, deck + 0.8, 'timber')
    for px in (-hw / 2 + 1, hw / 2 - 1):
        for pz in (length + 2, length + hl - 2):
            m.box(px - 0.6, px + 0.6, pz - 0.6, pz + 0.6, -4, deck, 'iron')
    if pavilion:
        m.box(-hw / 2 + 3, hw / 2 - 3, length + 4, length + hl - 4, deck + 0.8, deck + 9, 'whitestone')
        m.round('dome', 0, length + hl / 2, min(hw, hl) * 0.3, deck + 9, deck + 15, 'lead')
    return m


def gasholders():
    m = Model()
    for (cx, cz, d, h, fill) in ((0, 0, 62, 40, 0.70), (-75, 25, 48, 32, 0.55), (-55, -45, 42, 30, 0.80), (40, -65, 40, 28, 0.45)):
        m.round('cyl', cx, cz, d / 2 - 1, 0, h * fill, 'gasholder')
        n = 16 if d > 50 else 12
        for k in range(n):
            a = 2 * math.pi * k / n
            m.box(cx + d / 2 * math.cos(a) - 0.8, cx + d / 2 * math.cos(a) + 0.8, cz + d / 2 * math.sin(a) - 0.8, cz + d / 2 * math.sin(a) + 0.8, 0, h, 'iron')
    return m


def senate_house():
    m = Model()
    m.plate(-40, 40, -110, 110, 'paving')
    m.box(-30, 30, -100, 100, 0, 22, 'stone'); m.box(-29, 29, -99, 99, 22, 23, 'lead')
    m.box(-24, 24, -22, 22, 22, 40, 'stone')
    m.box(-19, 19, -17, 17, 40, 52, 'stone')
    m.box(-14, 14, -12, 12, 52, 61, 'stone')
    m.box(-9, 9, -7, 7, 61, 64, 'stone')
    return m


def naval_college():
    m = Model()
    m.plate(-125, 125, -125, 135, 'grass'); m.plate(-125, 125, 115, 135, 'paving')
    for sx in (-1, 1):
        x0, x1 = sorted((sx * 45.0, sx * 115.0))
        m.box(x0, x1, 25, 110, 0, 18, 'stone'); m.roof(x0, x1, 25, 110, 18, 24, 'slate')
        m.box(x0, x1, -110, -10, 0, 17, 'stone'); m.roof(x0, x1, -110, -10, 17, 23, 'slate')
        cx0, cx1 = sorted((sx * 39.0, sx * 45.0))
        m.box(cx0, cx1, -110, -10, 0, 12, 'stone')
        dx = sx * 52.0
        m.box(dx - 8, dx + 8, -14, 2, 0, 22, 'stone')
        m.round('cyl', dx, -6, 7.5, 22, 34, 'stone')
        m.round('dome', dx, -6, 7.5, 34, 44, 'lead')
        m.round('cyl8', dx, -6, 2.0, 44, 49, 'stone'); m.round('pyr8', dx, -6, 2.2, 49, 52, 'lead')
    return m


def folkestone_viaduct():
    m = Model()
    L, n = 231.0, 19
    m.box(-4.5, 4.5, -L / 2, L / 2, 26.0, 30.0, 'brick')
    m.box(-4.8, -4.0, -L / 2, L / 2, 30.0, 31.2, 'brick'); m.box(4.0, 4.8, -L / 2, L / 2, 30.0, 31.2, 'brick')
    for k in range(n + 1):
        z = -L / 2 + L * k / n
        m.box(-4.5, 4.5, z - 1.8, z + 1.8, -40.0, 27.0, 'brick')
    return m

PENDING = set()
OVERRIDE = {'rochester_bridge': (325210.0, 341300.0, 100.0), 'rochester_castle': (325357.0, 341056.0, 0.0),
            'rochester_cathedral': (325357.0 + 111.0, 341056.0 - 78.0, 80.0)}
GAME_HAS = {
    'tower_bridge': 'M_TBRIDG, UID_BR_TOWERBRIDGE', 'tower_of_london': 'M_TOWER, UID_BR_TOWERLONDON',
    'st_pauls': 'M_STPAUL, UID_HS_STPAULS', 'westminster': 'M_PARLMT with the clock and Victoria towers, UID_HS_HOUSESPARLIAMENT',
    'buckingham': 'M_PALACE, UID_HS_BUCKINGHAM'}

LANDMARKS = [
    ('tower_bridge', 'Tower Bridge', 51.50546, -0.07537, 1.0, 'london', tower_bridge, 180,
     'opened 1894; standing and in use in 1940 (bascules down)'),
    ('st_pauls', "St Paul's Cathedral", 51.51381, -0.09840, 86.0, 'london', st_pauls, 100,
     'completed 1710; stood through 1940 (the December 1940 fire raid spared it)'),
    ('westminster', 'Palace of Westminster', 51.49950, -0.12460, 352.0, 'london', westminster, 160,
     'rebuilt 1840-70; intact in 1940 (the Commons chamber burned in May 1941)'),
    ('tower_of_london', 'Tower of London', 51.50812, -0.07595, 0.0, 'london', tower_of_london, 140,
     'medieval; the White Tower and both curtain walls stood in 1940'),
    ('buckingham', 'Buckingham Palace', 51.50140, -0.14190, 70.0, 'london', buckingham, 90,
     'east front refaced 1913; intact in 1940 (first bombed September 1940, the shape unchanged)'),
    ('battersea', 'Battersea power station (station A)', 51.48180, -0.14460, 0.0, 'london', battersea, 110,
     'station A 1929-35 with two chimneys; B approved 1937, built mostly after the war, four chimneys from 1955: in 1940 two'),
    ('dover_castle', 'Dover Castle', 51.12950, 1.32140, 0.0, 'dover', dover_castle, 260,
     'medieval keep and walls, garrisoned in 1940'),
    ('westminster_abbey', 'Westminster Abbey', 51.49933, -0.12750, 82.0, 'parl', westminster_abbey, 140,
     'standing in 1940 (damaged in the raid of 10/11 May 1941); placed in its real relation to the game\'s own Houses of '
     'Parliament model (item UID_HS_HOUSESPARLIAMENT, its model centre taken as the Central Lobby, 51.49955 N 0.12470 W)'),
    ('crystal_palace', 'Crystal Palace water towers', 51.41980, -0.07690, 12.0, 'london', crystal_palace_towers, 300,
     'the palace burned 1936; both towers stood in summer 1940 (south one taken down autumn 1940, north one blown up April 1941); '
     'south tower base listed at 51.4198 N 0.0769 W, north tower ~530 m along the terrace (estimated)'),
    ('wembley', 'Wembley (Empire Stadium)', 51.55600, -0.27960, 0.0, 'london', wembley, 160, 'opened 1923; in use in 1940'),
    ('alexandra_palace', 'Alexandra Palace and the television mast', 51.59420, -0.13080, 345.0, 'london', alexandra_palace, 170,
     'rebuilt 1875; BBC mast 1936 (the service closed in September 1939; mast and palace stood)'),
    ('kennington_gas', 'Kennington gasholders', 51.48300, -0.11350, 0.0, 'london', gasholders, 120,
     'frames 1847-79, in use in 1940'),
    ('senate_house', 'Senate House', 51.52080, -0.12870, 355.0, 'london', senate_house, 110,
     'completed 1937; the Ministry of Information in 1940'),
    ('naval_college', 'Royal Naval College, Greenwich', 51.48300, -0.00580, 0.0, 'london', naval_college, 180,
     'built 1696-1751; the Royal Naval College 1873-1998, in use in 1940'),
    ('southend_pier', 'Southend pier', 51.53450, 0.71720, 175.0, 'pier', functools.partial(pier, 2100.0, 8.0, (60.0, 40.0)), 1100,
     '1830-1929, ~2.16 km; in naval use from 1939 (HMS Leigh), not cut'),
    ('herne_bay_pier', 'Herne Bay pier', 51.37380, 1.11900, 0.0, 'pier', functools.partial(pier, 1110.0, 6.0, (40.0, 25.0), (300.0, 20.0)), 600,
     '1899, ~1.15 km; a section removed in 1940'),
    ('brighton_palace_pier', 'Brighton Palace Pier', 50.81970, -0.13660, 175.0, 'pier', functools.partial(pier, 480.0, 15.0, (60.0, 55.0), (150.0, 15.0)), 300,
     '1899, ~536 m; a section removed in 1940'),
    ('brighton_west_pier', 'Brighton West Pier', 50.82250, -0.15170, 180.0, 'pier', functools.partial(pier, 300.0, 10.0, (45.0, 40.0), (110.0, 15.0)), 200,
     '1866, ~340 m; a section removed in 1940'),
    ('worthing_pier', 'Worthing pier', 50.81000, -0.36970, 180.0, 'pier', functools.partial(pier, 260.0, 9.0, (35.0, 30.0), (110.0, 15.0)), 180,
     '1862, ~290 m; a hole blown in it in 1940'),
    ('eastbourne_pier', 'Eastbourne pier', 50.76630, 0.29080, 135.0, 'pier', functools.partial(pier, 270.0, 10.0, (40.0, 35.0), (100.0, 15.0)), 180,
     '1870, ~300 m; decking removed in 1940'),
    ('hastings_pier', 'Hastings pier', 50.85330, 0.57380, 180.0, 'pier', functools.partial(pier, 245.0, 12.0, (45.0, 35.0), (100.0, 15.0)), 170,
     '1872, ~280 m; a section removed in 1940'),
    ('folkestone_pier', 'Folkestone Victoria Pier', 51.07700, 1.16900, 160.0, 'pier', functools.partial(pier, 190.0, 8.0, (25.0, 20.0), (80.0, 12.0), False), 130,
     '1888, ~208 m; standing in 1940 (burned 1945, demolished 1954)'),
    ('folkestone_viaduct', 'Foord viaduct, Folkestone', 51.08320, 1.17520, 70.0, 'kent', folkestone_viaduct, 130,
     'built 1844, 19 arches; in use in 1940'),
    ('canterbury_cathedral', 'Canterbury Cathedral', 51.27980, 1.08280, 80.0, 'kent', canterbury, 110,
     'stood in 1940 (damaged in the raid of 1 June 1942)'),
    ('rochester_bridge', 'Rochester Bridge', 51.39200, 0.49950, 135.0, 'medway', rochester_bridge, 110,
     'the 1856 bridge rebuilt 1914 with arches above the roadway; in use in 1940'),
    ('rochester_castle', 'Rochester Castle', 51.38980, 0.50160, 0.0, 'kent', rochester_castle, 70, 'the Norman keep, a ruin since the 17th c.'),
    ('royal_pavilion', 'Royal Pavilion, Brighton', 50.82250, -0.13750, 90.0, 'kent', royal_pavilion, 80, 'completed 1823; standing in 1940'),
    ('arundel_castle', 'Arundel Castle', 50.85600, -0.55370, 0.0, 'kent', arundel_castle, 110, 'rebuilt 1870-1900; standing in 1940'),
    ('pevensey_castle', 'Pevensey Castle', 50.81930, 0.33430, 0.0, 'kent', pevensey, 140, 'Roman fort and medieval castle; ruin, garrisoned in 1940'),
    ('hastings_castle', 'Hastings Castle', 50.85660, 0.58680, 0.0, 'kent', hastings_castle, 70, 'cliff-top ruin'),
    ('lewes_castle', 'Lewes Castle', 50.87360, 0.00830, 0.0, 'kent', lewes_castle, 80, 'shell keep and barbican, ruin'),
    ('deal_castle', 'Deal Castle', 51.21960, 1.40400, 0.0, 'kent', functools.partial(tudor_castle, 6, 11.0, 30.0), 50, 'Henrician (1540), standing in 1940'),
    ('walmer_castle', 'Walmer Castle', 51.20090, 1.40240, 0.0, 'kent', functools.partial(tudor_castle, 4, 12.0, 28.0), 50, 'Henrician (1540), standing in 1940'),
    ('rochester_cathedral', 'Rochester Cathedral', 51.38910, 0.50320, 80.0, 'kent', rochester_cathedral, 70,
     'the spire of 1904 on the central tower; standing in 1940'),
    ('bodiam_castle', 'Bodiam Castle', 50.94350, 0.54350, 0.0, 'kent', bodiam, 70, 'ruin in its moat (National Trust from 1925)'),
    ('leeds_castle', 'Leeds Castle', 51.24890, 0.63050, 0.0, 'kent', leeds_castle, 120, 'standing in 1940 (a private house; a hospital in the war)'),
    ('lancing_chapel', 'Lancing College Chapel', 50.84330, -0.31010, 80.0, 'kent', lancing_chapel, 70, 'built 1868-1911; standing in 1940'),
    ('herstmonceux_castle', 'Herstmonceux Castle', 50.86890, 0.33830, 0.0, 'kent', herstmonceux, 70, 'restored 1913-33; standing in 1940'),
    ('battle_abbey', 'Battle Abbey', 50.91370, 0.48730, 0.0, 'kent', battle_abbey, 110, 'gatehouse and west range (a school), ruins'),
    ('rye_church', "St Mary's, Rye, and the Ypres Tower", 50.95020, 0.73400, 80.0, 'kent', rye_church, 110, 'standing in 1940'),
    ('st_bartholomews', "St Bartholomew's, Brighton", 50.83280, -0.14000, 80.0, 'kent', st_bartholomews, 50, 'built 1874; standing in 1940'),
    ('boulogne_basilica', 'Notre-Dame de Boulogne', 50.72660, 1.61430, 90.0, 'kent', boulogne_basilica, 80, 'completed 1875; standing in 1940'),
    ('calais_town_hall', 'Calais town hall and belfry', 50.95300, 1.85300, 0.0, 'kent', calais_town_hall, 70, 'built 1911-25; standing in 1940'),
    ('calais_lighthouse', 'Calais lighthouse', 50.96030, 1.85160, 0.0, 'kent', functools.partial(lighthouse_tower, 58.0, 5.0), 30, 'lit 1848; standing in 1940'),
    ('gris_nez_lighthouse', 'Cap Gris-Nez lighthouse', 50.87160, 1.58350, 0.0, 'kent', functools.partial(lighthouse_tower, 31.0, 3.5), 30,
     'the 1837 tower, standing in 1940 (blown up in 1944)'),
    ('dunkirk_belfry', 'Belfry of St-Eloi, Dunkirk', 51.03470, 2.37700, 0.0, 'kent', dunkirk_belfry, 30, 'survived the battle of May-June 1940'),
    ('tilbury_fort', 'Tilbury Fort', 51.46270, 0.37130, 0.0, 'kent', tilbury_fort, 160, 'the 17th-c. fort, an army depot in 1940'),
    ('upnor_castle', 'Upnor Castle', 51.40670, 0.52740, 0.0, 'kent', upnor_castle, 40, 'Elizabethan artillery fort, a naval magazine in 1940'),
    ('chichester_cathedral', 'Chichester Cathedral', 50.83650, -0.78100, 80.0, 'kent', chichester, 90,
     'spire rebuilt 1866 after the 1861 collapse; standing in 1940'),
]


NO_EXCLUDE = ('pier', 'viaduct')


def exclusion_circles(mdl, r=35.0, step=45.0):
    fp = []
    for (mesh, x, y, z, sx, sy, sz, yaw, col, own) in mdl.parts:
        a = math.radians(yaw); hw, hl = sx / 2, sz / 2
        cs = [(x + math.cos(a) * dx + math.sin(a) * dz, z - math.sin(a) * dx + math.cos(a) * dz) for dx in (-hw, hw) for dz in (-hl, hl)]
        fp.append((min(c[0] for c in cs), max(c[0] for c in cs), min(c[1] for c in cs), max(c[1] for c in cs)))
    x0, x1 = min(f[0] for f in fp), max(f[1] for f in fp); z0, z1 = min(f[2] for f in fp), max(f[3] for f in fp)
    out = []
    zz = z0
    while zz <= z1 + 1e-6:
        xx = x0
        while xx <= x1 + 1e-6:
            if any(f[0] - r < xx < f[1] + r and f[2] - r < zz < f[3] + r for f in fp):
                out.append((xx, zz, r))
            xx += step
        zz += step
    return out


def london_T(u, v, f=LONDON_FIT):
    a = math.radians(f['rot']); x, y = u - f['cu'], v - f['cv']
    return (f['cu'] + f['du'] + f['s'] * (math.cos(a) * x - math.sin(a) * y),
            f['cv'] + f['dv'] + f['s'] * (math.sin(a) * x + math.cos(a) * y))


def to_game(cal, region, lat, lon, heading):
    def one(la, lo):
        u, v = cal.ll2uv(la, lo); u, v = float(u), float(v)
        if region == 'london':
            return london_T(u, v)
        if region == 'parl':
            lu, lv = cal.ll2uv(51.49955, -0.12470); lu, lv = float(lu), float(lv)
            du, dv = u - lu, v - lv
            a = math.radians(-PARL['rot']); ru, rv = du * math.cos(a) - dv * math.sin(a), du * math.sin(a) + dv * math.cos(a)
            ax = math.radians(PARL['axis'])
            return (PARL['u'] + ru - PARL['sw'] * math.sin(ax) + PARL['closer'] * math.cos(ax),
                    PARL['v'] + rv - PARL['sw'] * math.cos(ax) - PARL['closer'] * math.sin(ax))
        return (u + DOVER_SHIFT[0], v + DOVER_SHIFT[1]) if region == 'dover' else (u, v)
    u, v = one(lat, lon)
    if region == 'parl':
        return u, v, (heading + PARL['rot']) % 360.0
    d = 200.0 / 111132.0
    la2 = lat + d * math.cos(math.radians(heading)); lo2 = lon + d * math.sin(math.radians(heading)) / math.cos(math.radians(lat))
    u2, v2 = one(la2, lo2)
    return u, v, math.degrees(math.atan2(u2 - u, v2 - v)) % 360.0


def fit_london():
    from scipy import ndimage
    import build_raster as br
    cal = terrlib.load_calib(os.path.join(PIPE, 'calib_all.txt'))
    at, px = terrlib.load_atmap(os.path.join(PIPE, 'game_atmap32.npz')); res = 1310.72 / px; TOP = 512 * 1310.72
    W = np.isin(at & 0x1F, (20, 21))
    u0, v1 = 276000, 358000; c0, r0 = int(u0 / res), int((TOP - v1) / res)
    W = W[r0:r0 + int(14000 / res), c0:c0 + int(24000 / res)]
    dist = ndimage.distance_transform_edt(~W) * res
    def gs(u, v):
        c = np.clip((u / res - c0).astype(int), 0, W.shape[1] - 1); r = np.clip(((TOP - v) / res - r0).astype(int), 0, W.shape[0] - 1)
        return dist[r, c]
    lat = np.linspace(51.465, 51.525, 600); lon = np.linspace(-0.20, 0.02, 1100); LA, LO = np.meshgrid(lat, lon, indexing='ij')
    lab = br.SourceLabels('npe').sample(LA.ravel(), LO.ravel()).reshape(LA.shape)
    m = lab == 3
    pu, pv = map(np.asarray, cal.ll2uv(LA[m], LO[m]))
    sel = np.random.RandomState(0).choice(len(pu), min(4000, len(pu)), replace=False); pu, pv = pu[sel], pv[sel]
    br_ll = [(51.50550, -0.07535), (51.50794, -0.08778), (51.50845, -0.09453), (51.50975, -0.10425), (51.50870, -0.11690),
             (51.50630, -0.12130), (51.50085, -0.12190), (51.49445, -0.12360), (51.48780, -0.12700), (51.48455, -0.14970)]
    bu, bv = map(np.asarray, cal.ll2uv(np.array([b[0] for b in br_ll]), np.array([b[1] for b in br_ll])))
    def T(u, v, p):
        return london_T(u, v, dict(cu=285500.0, cv=351500.0, du=p[0], dv=p[1], rot=p[2], s=p[3]))
    def score(p):
        a, b = T(pu, pv, p); a2, b2 = T(bu, bv, p)
        return np.mean(np.minimum(gs(np.asarray(a), np.asarray(b)), 400)) + 2 * np.mean(np.minimum(gs(np.asarray(a2), np.asarray(b2)), 400))
    best = min((score((du, dv, r, s)), (du, dv, r, s)) for r in np.arange(-4, 4.01, 1.0) for s in (0.96, 0.98, 1.0, 1.02, 1.04)
               for du in range(-800, 801, 40) for dv in range(-1600, 0, 40))
    p = list(best[1])
    for _ in range(3):
        for k, steps in enumerate([np.arange(-40, 41, 5), np.arange(-40, 41, 5), np.arange(-1, 1.01, 0.1), np.arange(-0.02, 0.021, 0.0025)]):
            p = min((score(p[:k] + [p[k] + s] + p[k + 1:]), p[:k] + [p[k] + s] + p[k + 1:]) for s in steps)[1]
    print('LONDON_FIT = dict(cu=285500.0, cv=351500.0, du=%.1f, dv=%.1f, rot=%.2f, s=%.4f)  score %.1f' % (p[0], p[1], p[2], p[3], score(p)))

SHIFT_LIKE = {'st_bartholomews': 'brighton_palace_pier', 'royal_pavilion': 'brighton_palace_pier', 'hastings_castle': 'hastings_pier',
              }
BANK = {'tilbury_fort': ('near', 150.0, 20.0, 0.0), 'upnor_castle': ('near', 25.0, 5.0, 0.0), 'rochester_bridge': ('across', 0.0, 0.0, 0.0), 'naval_college': ('+z', 135.0, 5.0, 115.0), 'westminster': ('+x', 42.0, 5.0, 120.0), 'battersea': ('+z', 78.0, 40.0, 80.0), 'tower_of_london': ('-z', 103.0, 25.0, 110.0),
        'tower_bridge': ('across', 0.0, 0.0, 0.0)}


class Water:
    def __init__(self):
        at, px = terrlib.load_atmap(os.path.join(PIPE, 'game_atmap32.npz'))
        self.at, self.res, self.top = at, 1310.72 / px, 512 * 1310.72

    def __call__(self, u, v):
        return (self.at[int((self.top - v) / self.res), int(u / self.res)] & 0x1F) in (20, 21)


def bank_snap(lid, u, v, hdg, water):
    if lid not in BANK:
        return 0.0, 0.0
    side, face, gap, half = BANK[lid]
    th = math.radians(hdg); ax = (math.cos(th), -math.sin(th)); az = (math.sin(th), math.cos(th))
    if side == 'near':
        for r in range(0, 2501, 10):
            for a in range(0, 360, 3):
                if water(u + r * math.sin(math.radians(a)), v + r * math.cos(math.radians(a))):
                    d = r - face - gap
                    return d * math.sin(math.radians(a)), d * math.cos(math.radians(a))
        return 0.0, 0.0
    if side == 'across':
        mu, mv = 0.0, 0.0
        if not water(u, v):
            for r in range(10, 801, 10):
                hit = None
                for a in range(0, 360, 5):
                    uu, vv = u + r * math.sin(math.radians(a)), v + r * math.cos(math.radians(a))
                    if water(uu, vv):
                        hit = (uu - u, vv - v); break
                if hit:
                    mu, mv = hit; break
            u, v = u + mu, v + mv
        ends = []
        for sg in (1, -1):
            d = 0.0
            while d < 800 and water(u + sg * az[0] * d, v + sg * az[1] * d):
                d += 2.0
            ends.append(sg * d)
        mid = (ends[0] + ends[1]) / 2
        return mu + az[0] * mid, mv + az[1] * mid
    n = {'+x': ax, '-x': (-ax[0], -ax[1]), '+z': az, '-z': (-az[0], -az[1])}[side]
    t = az if side[1] == 'x' else ax
    ds = []
    for k in range(-2, 3):
        fu = u + n[0] * face + t[0] * half * k / 2; fv = v + n[1] * face + t[1] * half * k / 2
        d = -600.0
        while d < 800 and not water(fu + n[0] * d, fv + n[1] * d):
            d += 2.0
        if d < -598:
            d = 0.0
            while d > -800 and water(fu + n[0] * d, fv + n[1] * d):
                d -= 2.0
        ds.append(d)
    shift = min(ds) - gap
    return n[0] * shift, n[1] * shift


def pier_snap(u, v, water):
    best = None
    for r in range(0, 2001, 10):
        for a in range(0, 360, 4 if r < 400 else 2):
            uu, vv = u + r * math.sin(math.radians(a)), v + r * math.cos(math.radians(a))
            if water(uu, vv):
                best = (uu, vv); break
        if best:
            break
    if not best:
        return u, v, None
    su, sv, n = 0.0, 0.0, 0
    for r in range(40, 401, 40):
        for a in range(0, 360, 10):
            uu, vv = best[0] + r * math.sin(math.radians(a)), best[1] + r * math.cos(math.radians(a))
            if water(uu, vv):
                su += uu - best[0]; sv += vv - best[1]; n += 1
    b = math.degrees(math.atan2(su, sv)) % 360.0
    d = -300.0
    while d < 300 and not water(best[0] + d * math.sin(math.radians(b)), best[1] + d * math.cos(math.radians(b))):
        d += 2.0
    eu, ev = best[0] + (d - 30.0) * math.sin(math.radians(b)), best[1] + (d - 30.0) * math.cos(math.radians(b))
    return eu, ev, b


def write(out, only=None, with_game=False):
    cal = terrlib.load_calib(os.path.join(PIPE, 'calib_all.txt'))
    water = Water()
    lines = ['BOBMRK1', '# LANDMARKS-1 (tools/terrain/landmarks.py): in-house low-poly landmark models; format in FORMAT.md (BOBMRK1)']
    for k, (r, g, b) in COLOURS.items():
        lines.append(f'colour {k} {r:.3f} {g:.3f} {b:.3f}')
    n = 0; snapped = {}
    for (lid, name, lat, lon, hdg, region, fn, radius, note) in LANDMARKS:
        if only and lid not in only:
            continue
        if lid in PENDING and not with_game:
            print(f'  {lid:16s} skipped: pending (placement not checked in flight)'); continue
        if lid in GAME_HAS and not with_game:
            print(f'  {lid:16s} skipped: the game draws its own model ({GAME_HAS[lid]})')
            continue
        u, v, gh = to_game(cal, region, lat, lon, hdg)
        if lid in OVERRIDE:
            u, v, gh = OVERRIDE[lid]
        su, sv = bank_snap(lid, u, v, gh, water)
        if lid in SHIFT_LIKE:
            su, sv = snapped.get(SHIFT_LIKE[lid], (0.0, 0.0))
        if region == 'pier':
            pu, pv, pb = pier_snap(u, v, water)
            if pb is None:
                print(f'  {lid:16s} skipped: no drawn sea within 2 km'); continue
            su, sv = pu - u, pv - v
            dd = (gh - pb + 180.0) % 360.0 - 180.0
            if abs(dd) > 40.0:
                gh = pb
        snapped[lid] = (su, sv)
        u, v = u + su, v + sv
        mdl = fn()
        top = max(p[2] + p[5] for p in mdl.parts)
        lines.append(f'# {name}: real {lat:.5f} {lon:.5f} heading {hdg:.1f}; moved {math.hypot(su, sv):.0f} m onto the drawn river or coast; 1940: {note}')
        lines.append(f'landmark {lid} {u:.1f} {v:.1f} {gh:.2f} {radius:.0f} {top:.0f} "{name}"')
        for (mesh, x, y, z, sx, sy, sz, yaw, col, own) in mdl.parts:
            lines.append(f'part {mesh} {x:.2f} {y:.2f} {z:.2f} {sx:.2f} {sy:.2f} {sz:.2f} {yaw:.1f} {col}' + (f' {own}' if isinstance(own, str) else ' own' if own else ''))
        if not any(t in lid for t in NO_EXCLUDE):
            for (ex, ez, er) in exclusion_circles(mdl):
                lines.append(f'exclude {ex:.1f} {ez:.1f} {er:.1f}')
        lines.append('end')
        n += 1
        print(f'  {lid:16s} u {u:9.1f} v {v:9.1f} heading {gh:6.2f} ({len(mdl.parts)} parts, top {top:.0f} m), bank snap {su:+6.0f} {sv:+6.0f} m')
    if not only or 'dover_harbour' in only:
        hu, hv, hm = dover_harbour(water)
        lines.append("# Dover's Admiralty Harbour breakwaters, on the game's own drawn breakwater lines; 1940: all standing")
        lines.append(f'landmark dover_harbour {hu:.1f} {hv:.1f} 0.00 1500 12 "Dover harbour breakwaters"')
        for (mesh, x, y, z, sx, sy, sz, yaw, col, own) in hm.parts:
            lines.append(f'part {mesh} {x:.2f} {y:.2f} {z:.2f} {sx:.2f} {sy:.2f} {sz:.2f} {yaw:.1f} {col} own')
        lines.append('end'); n += 1
        print(f'  dover_harbour    u {hu:9.1f} v {hv:9.1f} ({len(hm.parts) // 2} breakwater pieces, {sum(p[6] for p in hm.parts if p[8] == "granite"):.0f} m)')
    if not only or 'embankments' in only:
        for (lid, name, u, v, mdl, span, line) in embankments(cal, water):
            ends = ' to '.join(f'({p[0]:.0f}, {p[1]:.0f})' for p in (line[0], line[-1]))
            lines.append(f'# {name}: granite river wall on the game\'s drawn Thames edge along the real embankment (laid on the game {ends}); 1940: built 1864-74')
            lines.append(f'landmark {lid} {u:.1f} {v:.1f} 0.00 {span:.0f} 7 "{name}"')
            for (mesh, x, y, z, sx, sy, sz, yaw, col, own) in mdl.parts:
                lines.append(f'part {mesh} {x:.2f} {y:.2f} {z:.2f} {sx:.2f} {sy:.2f} {sz:.2f} {yaw:.1f} {col} own')
            lines.append('end')
            n += 1
            print(f'  {lid:16s} u {u:9.1f} v {v:9.1f} ({sum(1 for p in mdl.parts if p[8] == 'embankment')} wall pieces, {sum(p[6] for p in mdl.parts if p[8] == 'embankment'):.0f} m), ends {ends}')
    if not only or 'dover_cliffs' in only:
        for (lid, name, u, v, mdl) in dover_cliffs(water):
            lines.append(f'# {name}: faces along the game\'s own chalk coast (area type whiteChalk next to sea); 1940: as today')
            lines.append(f'landmark {lid} {u:.1f} {v:.1f} 0.00 400 120 "{name}"')
            for (mesh, x, y, z, sx, sy, sz, yaw, col, own) in mdl.parts:
                lines.append(f'part {mesh} {x:.2f} {y:.2f} {z:.2f} {sx:.2f} {sy:.2f} {sz:.2f} {yaw:.1f} {col} {own}')
            lines.append('end')
            n += 1
            print(f'  {lid:16s} u {u:9.1f} v {v:9.1f} ({len(mdl.parts)} faces)')
    with open(out, 'w') as f:
        f.write('\n'.join(lines) + '\n')
    print(f'{out}: {n} landmarks')


if __name__ == '__main__':
    a = sys.argv[1:]
    if '--fit-london' in a:
        fit_london(); sys.exit(0)
    only = None; wg = '--with-game-duplicates' in a
    if wg:
        a.remove('--with-game-duplicates')
    if '--only' in a:
        only = set(a[a.index('--only') + 1].split(',')); del a[a.index('--only'):a.index('--only') + 2]
    write(a[0] if a else 'bobmrk1.txt', only, wg)
