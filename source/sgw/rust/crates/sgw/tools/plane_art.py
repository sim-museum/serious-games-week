#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math, os
import numpy as np
from PIL import Image
from numba import njit, prange
from scipy.interpolate import PchipInterpolator
from scipy import ndimage


def opt(name, d):
    for a in reversed(sys.argv[2:]):
        if a.startswith(name + "="):
            v = a.split("=", 1)[1]
            return v if isinstance(d, str) else type(d)(v)
    return d

FUS, SPIN, CANOPY, RAD, WING, TAIL, FIN, PROP = range(8)

def grid_tris(P, closed_u):
    ni, nj = P.shape[:2]
    tris = []
    jn = nj if closed_u else nj - 1
    for i in range(ni - 1):
        for j in range(jn):
            j2 = (j + 1) % nj
            a, b, c, d = P[i, j], P[i, j2], P[i + 1, j], P[i + 1, j2]
            tris.append((a, c, b))
            tris.append((b, c, d))
    return np.array(tris)


def vertex_normals(P, closed_u):
    du = np.roll(P, -1, 1) - np.roll(P, 1, 1)
    if not closed_u:
        du[:, 0] = P[:, 1] - P[:, 0]
        du[:, -1] = P[:, -1] - P[:, -2]
    dv = np.zeros_like(P)
    dv[1:-1] = P[2:] - P[:-2]
    dv[0] = P[1] - P[0]
    dv[-1] = P[-1] - P[-2]
    n = np.cross(dv, du)
    ln = np.linalg.norm(n, axis=-1, keepdims=True)
    return n / np.maximum(ln, 1e-12)


def superellipse_ring(cx, cz, w, ht, db, pu, pl, nj):
    t = np.linspace(0, 2 * np.pi, nj, endpoint=False)
    c, s = np.cos(t), np.sin(t)
    y = w * np.sign(c) * np.abs(c) ** (2 / pu)
    up = s >= 0
    z = np.where(up, cz + ht * np.abs(s) ** (2 / pu), cz - db * np.abs(s) ** (2 / pl))
    y = np.where(up, y, w * np.sign(c) * np.abs(c) ** (2 / pl))
    return np.stack([np.full(nj, cx), y, z], -1)


def loft(xs, w, top, bot, pu, pl, ni=120, nj=128, shoulder=0.55):
    X = np.linspace(xs[0], xs[-1], ni)
    f = lambda v: PchipInterpolator(xs, v)(X)
    W, T, B = f(w), f(top), f(bot)
    Z = B + shoulder * (T - B)
    rings = [superellipse_ring(-X[i], Z[i], max(W[i], 1e-4), max(T[i] - Z[i], 1e-4), max(Z[i] - B[i], 1e-4), pu, pl, nj)
             for i in range(ni)]
    return np.array(rings)


def naca(n, tc, m=0.02, p=0.4):
    b = np.linspace(0, np.pi, n // 2 + 1)
    xc = 0.5 * (1 - np.cos(b))
    yt = 5 * tc * (0.2969 * np.sqrt(xc) - 0.1260 * xc - 0.3516 * xc ** 2 + 0.2843 * xc ** 3 - 0.1036 * xc ** 4)
    yc = np.where(xc < p, m / p ** 2 * (2 * p * xc - xc ** 2), m / (1 - p) ** 2 * ((1 - 2 * p) + 2 * p * xc - xc ** 2))
    up = np.stack([xc, yc + yt], -1)[::-1]
    lo = np.stack([xc, yc - yt], -1)[1:-1]
    return np.concatenate([up, lo])


def lifting_surface(span_y, le, te, zc, tc, camber, nseg=70, nc=96, tip_round=0.5, tip_p=3.0, vertical=False, y0=0.0):
    ys = y0 + (span_y - y0) * (1 - np.cos(np.linspace(0, np.pi / 2, nseg))) ** 0.85
    ys = np.unique(np.concatenate([ys, [span_y]]))
    rings = []
    for y in ys:
        a, b = le(y), te(y)
        mid = 0.5 * (a + b)
        k = 1.0
        if y > span_y - tip_round:
            q = min(1.0, (y - (span_y - tip_round)) / tip_round)
            k = max(1e-3, (1 - q ** tip_p)) ** (1 / tip_p)
        c = (b - a) * k
        a2 = mid - (mid - a) * k
        af = naca(nc, tc(y) * (0.6 + 0.4 * k), camber)
        x = -(a2 + af[:, 0] * c)
        z = zc(y) + af[:, 1] * (b - a)
        if vertical:
            rings.append(np.stack([x, z * 0 + af[:, 1] * (b - a), y + 0 * x], -1))
        else:
            rings.append(np.stack([x, np.full_like(x, y), z], -1))
    return np.array(rings)


def build(blades=3, propang=0.0):
    parts = []

    def add(G, closed, pid, flip=False):
        T = grid_tris(G, closed)
        Nv = vertex_normals(G, closed)
        TN = grid_tris(Nv, closed)
        if flip:
            TN = -TN
        parts.append((T, TN, pid))

    xs = [0.0, 0.12, 0.30, 0.46, 0.9, 1.6, 2.3, 2.8, 3.4, 3.9, 4.4, 5.2, 6.3, 7.4, 8.3, 8.9, 9.2]
    w = [0.0, 0.13, 0.24, 0.36, 0.43, 0.46, 0.47, 0.48, 0.48, 0.47, 0.46, 0.41, 0.32, 0.22, 0.14, 0.09, 0.05]
    top = [0.0, 0.11, 0.22, 0.34, 0.45, 0.53, 0.58, 0.60, 0.62, 0.90, 0.86, 0.75, 0.61, 0.51, 0.44, 0.40, 0.36]
    bot = [0.0, -0.11, -0.22, -0.36, -0.50, -0.57, -0.62, -0.65, -0.66, -0.66, -0.65, -0.57, -0.42, -0.24, -0.06, 0.07, 0.15]
    w = [v * 1.10 for v in w]
    top = [v * 1.10 for v in top]
    bot = [v * 1.10 for v in bot]
    G = loft(xs, w, top, bot, 2.3, 2.9, ni=150, nj=128)
    X = -G[:, 0, 0]
    k = int(np.searchsorted(X, 0.46))
    add(G[:k + 1], True, SPIN)
    add(G[k:], True, FUS)
    cs = [2.70, 2.95, 3.15, 3.55, 3.90]
    cw = [0.18, 0.24, 0.27, 0.27, 0.25]
    ct = [0.68, 0.99, 1.10, 1.11, 1.02]
    cb = [0.62, 0.62, 0.63, 0.64, 0.66]
    Gc = loft(cs, cw, ct, cb, 2.2, 2.2, ni=60, nj=96, shoulder=0.05)
    add(Gc, True, CANOPY)
    rs = [3.15, 3.45, 3.9, 4.4, 4.85]
    rw = [0.20, 0.29, 0.31, 0.30, 0.22]
    rt = [-0.60, -0.60, -0.60, -0.60, -0.60]
    rb = [-0.76, -1.00, -1.06, -1.03, -0.79]
    Gr = loft(rs, rw, rt, rb, 3.0, 3.5, ni=50, nj=64, shoulder=0.6)
    add(Gr, True, RAD)
    half = 6.095
    le = lambda y: 1.95 + 0.105 * y
    te = lambda y: 4.45 - 0.085 * y
    zc = lambda y: -0.42 + max(0.0, y - 1.6) * math.tan(math.radians(3.5))
    tc = lambda y: 0.19 - 0.07 * min(1.0, y / half)
    Gw = lifting_surface(half, le, te, zc, tc, 0.02, nseg=80, nc=120, tip_round=0.55, tip_p=2.6)
    add(Gw, True, WING)
    Gw2 = Gw.copy()
    Gw2[..., 1] *= -1
    add(Gw2[:, ::-1], True, WING)
    th = 1.70
    Gt = lifting_surface(th, lambda y: 7.85 + 0.25 * y, lambda y: 9.05 - 0.05 * y, lambda y: 0.22, lambda y: 0.10, 0.0,
                         nseg=40, nc=80, tip_round=0.45, tip_p=2.2)
    add(Gt, True, TAIL)
    Gt2 = Gt.copy()
    Gt2[..., 1] *= -1
    add(Gt2[:, ::-1], True, TAIL)
    Gf = lifting_surface(1.72, lambda z: 7.75 + 0.62 * max(0.0, z - 0.3), lambda z: 9.38 + 0.05 * min(z, 1.0) - 0.0, lambda z: 0.0,
                         lambda z: 0.10, 0.0, nseg=40, nc=80, tip_round=0.55, tip_p=2.0, vertical=True, y0=0.2)
    add(Gf, True, FIN)
    R = 1.67 if blades == 3 else 1.68
    broad = 1.0 if blades == 3 else 1.3
    for kb in range(blades):
        ang = math.radians(20 + propang + 360 / blades * kb)
        rs_ = np.linspace(0.16, R, 40)
        rings = []
        for r in rs_:
            q = (r - 0.16) / (R - 0.16)
            wdt = (0.11 + 0.15 * math.sin(math.pi * min(1.0, q * 1.25) * 0.75) - 0.06 * max(0.0, q - 0.8) / 0.2) * broad
            if q > 0.92:
                wdt *= max(0.05, (1 - ((q - 0.92) / 0.08) ** 2)) ** 0.5
            pitch = math.radians(55 - 32 * q)
            af = naca(40, 0.10, 0.0)
            cx = (af[:, 0] - 0.4) * wdt
            cz = af[:, 1] * wdt
            u = cx * math.cos(pitch)
            xx = -0.30 + cx * math.sin(pitch) + cz * math.cos(pitch)
            tang = u - cz * math.sin(pitch)
            yy = r * math.cos(ang) - tang * math.sin(ang)
            zz = r * math.sin(ang) + tang * math.cos(ang)
            rings.append(np.stack([xx * 0 - 0.30 + (cx * math.sin(pitch) + cz * math.cos(pitch)), yy, zz], -1))
        add(np.array(rings), True, PROP)
    T = np.concatenate([p[0] for p in parts])
    N = np.concatenate([p[1] for p in parts])
    ids = np.concatenate([np.full(len(p[0]), p[2]) for p in parts])
    return T, N, ids

@njit(cache=False)
def camo(x, y, z):
    s = y + 0.6 * z
    f = math.sin(1.15 * x + 0.85 * s + 0.4) + 0.75 * math.sin(0.62 * x - 1.35 * s + 1.9) + 0.35 * math.sin(2.1 * x + 1.7 * s + 0.2)
    return 1.0 if f > 0.05 else 0.0

P_GREEN, P_EARTH, P_SKY, P_RED, P_BLUE, P_WHITE, P_YELLOW, P_BLACK, P_GLASS, P_FRAME = range(10)
LOOKS = {
    "leaf": (((62, 116, 50), (164, 112, 66), (196, 224, 198), (206, 22, 32), (18, 44, 138), (248, 248, 242), (250, 204, 36),
              (28, 28, 30), (150, 196, 228), (62, 116, 50)), 0.45, (1.0, 0.96, 0.88)),
    "bottle": (((34, 104, 62), (156, 104, 58), (188, 222, 204), (200, 20, 30), (16, 40, 132), (246, 246, 242), (248, 196, 30),
                (26, 26, 28), (140, 190, 226), (34, 104, 62)), 0.40, (1.0, 0.97, 0.92)),
    "sunny": (((78, 128, 54), (184, 130, 74), (206, 232, 206), (214, 26, 34), (20, 48, 144), (250, 250, 245), (252, 210, 44),
               (30, 30, 32), (160, 204, 234), (78, 128, 54)), 0.50, (1.0, 0.93, 0.80)),
    "old": None,
}
LOOK = "leaf"

AUTH = ((66, 80, 48), (126, 100, 68), (188, 204, 168), (170, 36, 38), (36, 50, 110), (232, 232, 226), (232, 186, 40),
        (24, 24, 26), (14, 18, 22), (66, 80, 48))
FRESH = ((60, 86, 46), (138, 104, 66), (194, 212, 174), (178, 34, 38), (34, 50, 118), (238, 238, 232), (236, 190, 40),
         (22, 22, 24), (14, 18, 22), (60, 86, 46))
SUN, SKYC = (1.0, 0.95, 0.86), (0.90, 0.95, 1.0)
SCHEMES = {
    "a-sky": ("A pattern, Sky undersides (Aug-Oct 1940)", AUTH, 0.30, SUN, SKYC, (1, 0, 0, 0, 1, 1, 1, 110), 3),
    "b-sky": ("B pattern (mirror), Sky undersides (Aug-Oct 1940)", AUTH, 0.30, SUN, SKYC, (2, 0, 0, 0, 1, 1, 1, 110), 3),
    "a-bw": ("A pattern, black/white undersides, Watts two-blade (spring 1940)", AUTH, 0.30, SUN, SKYC, (1, 1, 0, 0, 0, 1, 1, 110), 2),
    "fresh": ("New from the maker, summer 1940 (A, Sky)", FRESH, 0.45, (1.0, 0.94, 0.82), SKYC, (1, 0, 0, 0, 1, 1, 1, 110), 3),
    "winter": ("Winter 1940-41: Sky spinner and band, port wing black (B)", AUTH, 0.30, SUN, SKYC, (2, 2, 1, 1, 1, 1, 1, 110), 3),
}


def look_pal(name):
    def lin(cols, k):
        c = np.array(cols, float) / 255.0
        return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4) / k
    one = np.array([1.0, 1.0, 1.0])
    if name in SCHEMES:
        _, cols, gloss, sunc, skyc, V, blades = SCHEMES[name]
        return lin(cols, 1.0), gloss, np.array(sunc, float), np.array(skyc, float), np.array(V, np.int64), blades
    if LOOKS[name] is None:
        pal = np.array([(0.060, 0.075, 0.035), (0.115, 0.083, 0.038), (0.50, 0.58, 0.42), (0.40, 0.025, 0.025),
                        (0.015, 0.03, 0.15), (0.75, 0.75, 0.72), (0.70, 0.52, 0.06), (0.02, 0.02, 0.02),
                        (0.025, 0.035, 0.045), (0.06, 0.06, 0.05)])
        return pal, 0.25, one, one, np.array([0, 0, 0, 0, 0, 0, 0, 0], np.int64), 3
    cols, gloss, sunc = LOOKS[name]
    return lin(cols, 1.6), gloss, np.array(sunc, float), one, np.array([0, 0, 1, 1, 0, 0, 0, 0], np.int64), 3


@njit(cache=False)
def smooth(d, f):
    t = min(1.0, max(0.0, (d + f) / (2 * f)))
    return t * t * (3 - 2 * t)


@njit(cache=False)
def sxor(a, b):
    return a + b - 2 * a * b


@njit(cache=False)
def wing_line(ax, ay, yle, yte, le0, le1, te0, te1):
    x0, y0 = le0 + le1 * yle, yle
    x1, y1 = te0 + te1 * yte, yte
    dx, dy = x1 - x0, y1 - y0
    ln = math.sqrt(dx * dx + dy * dy)
    d = ((ax - x0) * dy - (ay - y0) * dx) / ln
    return d if dx > 0 else -d


@njit(cache=False)
def side_line(ax, z, a, b):
    return (ax - (a + b * z)) / math.sqrt(1 + b * b)


@njit(cache=False)
def pattern(pid, ax, y, z, scheme):
    if scheme == 2:
        y = -y
    f = 0.035
    port = y >= 0
    ay = abs(y)
    if pid == WING:
        if port:
            g = 1.0
            g = sxor(g, smooth(wing_line(ax, ay, 2.2, 3.4, 1.95, 0.105, 4.45, -0.085), f))
            g = sxor(g, smooth(wing_line(ax, ay, 4.9, 4.2, 1.95, 0.105, 4.45, -0.085), f))
        else:
            g = 0.0
            g = sxor(g, smooth(wing_line(ax, ay, 2.9, 1.9, 1.95, 0.105, 4.45, -0.085), f))
            g = sxor(g, smooth(wing_line(ax, ay, 4.6, 5.4, 1.95, 0.105, 4.45, -0.085), f))
        return g
    if pid == TAIL:
        if port:
            return sxor(0.0, smooth(wing_line(ax, ay, 0.9, 0.5, 7.85, 0.25, 9.05, -0.05), f))
        return sxor(1.0, smooth(wing_line(ax, ay, 0.6, 1.1, 7.85, 0.25, 9.05, -0.05), f))
    if port:
        g = 0.0
        g = sxor(g, smooth(side_line(ax, z, 1.3, 0.8), f))
        g = sxor(g, smooth(side_line(ax, z, 6.85, -0.6), f))
        g = sxor(g, smooth(side_line(ax, z, 8.0, 0.5), f))
    else:
        g = 1.0
        g = sxor(g, smooth(side_line(ax, z, 1.9, -0.7), f))
        g = sxor(g, smooth(side_line(ax, z, 4.4, 0.9), f))
        g = sxor(g, smooth(side_line(ax, z, 7.3, -0.4), f))
    return g


@njit(cache=False)
def ring_a(r, kind, ro):
    if r > ro:
        return -1
    q = r / ro
    if kind == 0:
        return 0 if q < 0.4 else 1
    if kind == 1:
        if q < 1 / 7:
            return 0
        if q < 3 / 7:
            return 2
        if q < 5 / 7:
            return 1
        return 3
    if q < 0.2:
        return 0
    if q < 0.6:
        return 2
    return 1


@njit(cache=False)
def ring_col(r, kind):
    if kind == 0:
        if r < 0.26:
            return 0
        if r < 0.64:
            return 1
        return -1
    if r < 0.15:
        return 0
    if r < 0.30:
        return 2
    if r < 0.46:
        return 1
    if r < 0.54:
        return 3
    return -1


@njit(cache=False)
def line_dark(d, w):
    a = abs(d)
    return 0.0 if a > w else 1 - a / w


@njit(cache=False)
def paint(pid, x, y, z, nz, PAL, pgloss, V):
    GREEN = (PAL[0, 0], PAL[0, 1], PAL[0, 2])
    EARTH = (PAL[1, 0], PAL[1, 1], PAL[1, 2])
    SKY = (PAL[2, 0], PAL[2, 1], PAL[2, 2])
    RED = (PAL[3, 0], PAL[3, 1], PAL[3, 2])
    BLUE = (PAL[4, 0], PAL[4, 1], PAL[4, 2])
    WHITE = (PAL[5, 0], PAL[5, 1], PAL[5, 2])
    YELLOW = (PAL[6, 0], PAL[6, 1], PAL[6, 2])
    BLACK = (PAL[7, 0], PAL[7, 1], PAL[7, 2])
    ROUND = (RED, BLUE, WHITE, YELLOW)
    scheme, undk, spin, band, uwr, detail, glass = V[0], V[1], V[2], V[3], V[4], V[5], V[6]
    ax = -x
    if pid == SPIN:
        if spin == 1:
            return SKY[0], SKY[1], SKY[2], 0.6
        return BLACK[0], BLACK[1], BLACK[2], 0.6
    if pid == PROP:
        rr = math.sqrt(y * y + z * z)
        if rr > (1.55 if V[5] == 1 else 1.50):
            return YELLOW[0], YELLOW[1], YELLOW[2], 0.4
        return BLACK[0], BLACK[1], BLACK[2], 0.35
    frame = False
    if pid == CANOPY:
        if abs(ax - 2.96) < 0.025 or abs(ax - 3.30) < 0.02 or abs(ax - 3.62) < 0.02 or z < 0.62:
            if glass == 0:
                return PAL[9, 0], PAL[9, 1], PAL[9, 2], 0.3
            frame = True
        else:
            return PAL[8, 0], PAL[8, 1], PAL[8, 2], 1.0
    under = nz < -0.25
    if pid == FUS or pid == RAD:
        under = nz < -0.35 or pid == RAD
    if pid == FIN or frame:
        under = False
    ay = abs(y)
    if under:
        c = SKY
        if undk == 1:
            c = BLACK if y > 0 else WHITE
        elif undk == 2 and pid == WING and y > 0:
            c = BLACK
    else:
        if scheme == 0:
            c = GREEN if camo(x, y, z) > 0.5 else EARTH
        else:
            g = pattern(pid if not frame else FUS, ax, y, z, scheme)
            c = (GREEN[0] * g + EARTH[0] * (1 - g), GREEN[1] * g + EARTH[1] * (1 - g), GREEN[2] * g + EARTH[2] * (1 - g))
    if pid == FUS and band == 1 and 7.15 < ax < 7.62:
        c = SKY
    if pid == WING:
        cx = 1.95 + 0.105 * 4.1 + 0.5 * ((4.45 - 0.085 * 4.1) - (1.95 + 0.105 * 4.1))
        rw = math.sqrt((ax - cx) ** 2 + (ay - 4.1) ** 2)
        if not under:
            k = ring_a(rw, 0, 0.64) if detail == 1 else ring_col(rw, 0)
            if k >= 0:
                c = ROUND[k]
        elif uwr == 1:
            k = ring_a(rw, 2, 0.64)
            if k >= 0:
                c = ROUND[k]
    if pid == FUS and not under and abs(nz) < 0.85:
        rf = math.sqrt((ax - 6.15) ** 2 + (z - 0.08) ** 2)
        k = ring_a(rf, 1, 0.52) if detail == 1 else ring_col(rf, 1)
        if k >= 0:
            c = ROUND[k]
        if 0.95 < ax < 1.75 and 0.12 < z < 0.27:
            q = (ax - 0.95) / 0.8 * 3
            if q - math.floor(q) < 0.62:
                c = (BLACK[0] * 1.4, BLACK[1] * 1.2, BLACK[2]) if detail == 1 else BLACK
    if pid == FIN:
        if detail == 1:
            if z > 0.42:
                if 8.27 <= ax < 8.45:
                    c = WHITE
                elif 8.45 <= ax < 8.63:
                    c = BLUE
                elif ax < 8.27:
                    c = RED
        elif 0.45 < z < 1.15:
            lead = 7.75 + 0.62 * max(0.0, z - 0.3)
            d = ax - lead
            if 0.05 < d < 0.29:
                c = RED
            elif 0.29 <= d < 0.53:
                c = WHITE
            elif 0.53 <= d < 0.77:
                c = BLUE
    gloss = pgloss
    if pid == RAD and ax < 3.25:
        c = (BLACK[0], BLACK[1], BLACK[2])
    if detail == 1:
        dk = 0.0
        if pid == WING:
            le = 1.95 + 0.105 * ay
            te = 4.45 - 0.085 * ay
            ch = te - le
            if ax - le < 0.07 and 2.38 < ay < 3.06:
                q = (ay - 2.38) / 0.17
                if abs(q - math.floor(q) - 0.5) < 0.3:
                    c = RED
            dk = max(dk, line_dark(ay - 1.6, 0.012))
            if 3.95 < ay < 5.85:
                dk = max(dk, line_dark(ax - (te - 0.26 * ch), 0.010))
            if abs(ay - 3.95) < 0.012 or abs(ay - 5.85) < 0.012:
                if ax > te - 0.26 * ch:
                    dk = 1.0
            if 0.4 < ay < 3.95:
                dk = max(dk, 0.7 * line_dark(ax - (te - 0.2 * ch), 0.008))
            dk = max(dk, 0.6 * line_dark(ax - (le + 0.35 * ch), 0.008))
        elif pid == TAIL:
            dk = line_dark(ax - (9.05 - 0.05 * ay - 0.40 * ((9.05 - 0.05 * ay) - (7.85 + 0.25 * ay))), 0.010)
        elif pid == FIN:
            dk = line_dark(ax - 8.63, 0.010)
        elif pid == FUS:
            if ax > 4.35:
                q = (z / 0.105) if abs(nz) < 0.6 else (y / 0.105)
                dk = 0.45 * line_dark(q - math.floor(q + 0.5), 0.10)
                dk = max(dk, line_dark(ax - 4.35, 0.012))
            else:
                for px in (0.95, 1.75, 2.55, 3.4):
                    dk = max(dk, line_dark(ax - px, 0.010))
                if ax < 2.55 and abs(nz) < 0.7:
                    dk = max(dk, 0.8 * line_dark(z - 0.30, 0.010))
        f = 1 - 0.28 * dk
        c = (c[0] * f, c[1] * f, c[2] * f)
    return c[0], c[1], c[2], gloss

@njit(cache=False)
def raster(TP, N, tri_depth, tri_id, bary, ox, oy):
    H, W = tri_depth.shape
    for t in range(TP.shape[0]):
        x0, y0, z0 = TP[t, 0, 0], TP[t, 0, 1], TP[t, 0, 2]
        x1, y1, z1 = TP[t, 1, 0], TP[t, 1, 1], TP[t, 1, 2]
        x2, y2, z2 = TP[t, 2, 0], TP[t, 2, 1], TP[t, 2, 2]
        if z0 <= 0 or z1 <= 0 or z2 <= 0:
            continue
        den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
        if abs(den) < 1e-12:
            continue
        bx0 = max(0, int(math.floor(min(x0, x1, x2))))
        bx1 = min(W - 1, int(math.ceil(max(x0, x1, x2))))
        by0 = max(0, int(math.floor(min(y0, y1, y2))))
        by1 = min(H - 1, int(math.ceil(max(y0, y1, y2))))
        for py in range(by0, by1 + 1):
            for px in range(bx0, bx1 + 1):
                X = px + 0.5
                Y = py + 0.5
                l0 = ((y1 - y2) * (X - x2) + (x2 - x1) * (Y - y2)) / den
                l1 = ((y2 - y0) * (X - x2) + (x0 - x2) * (Y - y2)) / den
                l2 = 1 - l0 - l1
                if l0 < -1e-7 or l1 < -1e-7 or l2 < -1e-7:
                    continue
                iz = l0 / z0 + l1 / z1 + l2 / z2
                z = 1 / iz
                if z < tri_depth[py, px]:
                    tri_depth[py, px] = z
                    tri_id[py, px] = t
                    bary[py, px, 0] = l0 / z0 * z
                    bary[py, px, 1] = l1 / z1 * z
                    bary[py, px, 2] = l2 / z2 * z


@njit(cache=False)
def raster_depth(SP, depth):
    H, W = depth.shape
    for t in range(SP.shape[0]):
        x0, y0, z0 = SP[t, 0, 0], SP[t, 0, 1], SP[t, 0, 2]
        x1, y1, z1 = SP[t, 1, 0], SP[t, 1, 1], SP[t, 1, 2]
        x2, y2, z2 = SP[t, 2, 0], SP[t, 2, 1], SP[t, 2, 2]
        den = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2)
        if abs(den) < 1e-12:
            continue
        bx0 = max(0, int(math.floor(min(x0, x1, x2))))
        bx1 = min(W - 1, int(math.ceil(max(x0, x1, x2))))
        by0 = max(0, int(math.floor(min(y0, y1, y2))))
        by1 = min(H - 1, int(math.ceil(max(y0, y1, y2))))
        for py in range(by0, by1 + 1):
            for px in range(bx0, bx1 + 1):
                X = px + 0.5
                Y = py + 0.5
                l0 = ((y1 - y2) * (X - x2) + (x2 - x1) * (Y - y2)) / den
                l1 = ((y2 - y0) * (X - x2) + (x0 - x2) * (Y - y2)) / den
                l2 = 1 - l0 - l1
                if l0 < -1e-7 or l1 < -1e-7 or l2 < -1e-7:
                    continue
                z = l0 * z0 + l1 * z1 + l2 * z2
                if z < depth[py, px]:
                    depth[py, px] = z


@njit(parallel=True, cache=False)
def shade(tri_id, bary, TW, NW, TO, ids, M, eye, L, smap, sm_o, sm_u, sm_v, sm_w, sm_scale, sun, sky, exposure, PAL, pgloss,
          V, sunc, skyc):
    H, W = tri_id.shape
    out = np.zeros((H, W, 4))
    SH, SW = smap.shape
    for py in prange(H):
        for px in range(W):
            t = tri_id[py, px]
            if t < 0:
                continue
            b0, b1, b2 = bary[py, px, 0], bary[py, px, 1], bary[py, px, 2]
            wx = b0 * TW[t, 0, 0] + b1 * TW[t, 1, 0] + b2 * TW[t, 2, 0]
            wy = b0 * TW[t, 0, 1] + b1 * TW[t, 1, 1] + b2 * TW[t, 2, 1]
            wz = b0 * TW[t, 0, 2] + b1 * TW[t, 1, 2] + b2 * TW[t, 2, 2]
            nx = b0 * NW[t, 0, 0] + b1 * NW[t, 1, 0] + b2 * NW[t, 2, 0]
            ny = b0 * NW[t, 0, 1] + b1 * NW[t, 1, 1] + b2 * NW[t, 2, 1]
            nz = b0 * NW[t, 0, 2] + b1 * NW[t, 1, 2] + b2 * NW[t, 2, 2]
            ln = math.sqrt(nx * nx + ny * ny + nz * nz)
            nx /= ln
            ny /= ln
            nz /= ln
            ox = b0 * TO[t, 0, 0] + b1 * TO[t, 1, 0] + b2 * TO[t, 2, 0]
            oy = b0 * TO[t, 0, 1] + b1 * TO[t, 1, 1] + b2 * TO[t, 2, 1]
            oz = b0 * TO[t, 0, 2] + b1 * TO[t, 1, 2] + b2 * TO[t, 2, 2]
            vx, vy, vz = eye[0] - wx, eye[1] - wy, eye[2] - wz
            vl = math.sqrt(vx * vx + vy * vy + vz * vz)
            vx /= vl
            vy /= vl
            vz /= vl
            ndv = nx * vx + ny * vy + nz * vz
            if ndv < 0:
                nx, ny, nz = -nx, -ny, -nz
                ndv = -ndv
            onz = M[0, 2] * nx + M[1, 2] * ny + M[2, 2] * nz
            r, g, b, gloss = paint(ids[t], ox, oy, oz, onz, PAL, pgloss, V)
            su = (wx - sm_o[0]) * sm_u[0] + (wy - sm_o[1]) * sm_u[1] + (wz - sm_o[2]) * sm_u[2]
            sv = (wx - sm_o[0]) * sm_v[0] + (wy - sm_o[1]) * sm_v[1] + (wz - sm_o[2]) * sm_v[2]
            sd = (wx - sm_o[0]) * sm_w[0] + (wy - sm_o[1]) * sm_w[1] + (wz - sm_o[2]) * sm_w[2]
            mx = su * sm_scale
            my = sv * sm_scale
            lit = 0.0
            for j in range(-2, 3):
                for i in range(-2, 3):
                    qx = int(mx) + i * 2
                    qy = int(my) + j * 2
                    if qx < 0 or qy < 0 or qx >= SW or qy >= SH:
                        lit += 1.0
                    elif sd <= smap[qy, qx] + 0.03:
                        lit += 1.0
            lit /= 25.0
            ndl = nx * L[0] + ny * L[1] + nz * L[2]
            sunv = max(ndl, 0.0) * sun * lit
            amb = sky * (0.55 + 0.45 * nz)
            amb += sky * V[7] / 100.0 * max(-nz, 0.0) * 0.5
            hx, hy, hz = L[0] + vx, L[1] + vy, L[2] + vz
            hl = math.sqrt(hx * hx + hy * hy + hz * hz)
            ndh = max((nx * hx + ny * hy + nz * hz) / hl, 0.0)
            rough = 0.55 - 0.35 * gloss
            a2 = rough ** 4
            dd = ndh * ndh * (a2 - 1) + 1
            D = a2 / (math.pi * dd * dd)
            F0 = 0.04
            Fh = F0 + (1 - F0) * (1 - max((vx * hx + vy * hy + vz * hz) / hl, 0.0)) ** 5
            spec = D * Fh / (4 * max(ndv, 0.15)) * sunv
            Fv = F0 + (1 - F0) * (1 - ndv) ** 5
            rz = 2 * ndv * nz - vz
            env = sky * (0.75 + 0.35 * max(rz, 0.0)) if rz >= 0 else sky * 0.35
            refl = env * Fv * (0.4 + 0.6 * gloss)
            kd = 1 - Fv
            out[py, px, 0] = (r * (amb * skyc[0] + sunv * sunc[0]) * kd + spec * sunc[0] + refl * skyc[0]) * exposure
            out[py, px, 1] = (g * (amb * skyc[1] + sunv * sunc[1]) * kd + spec * sunc[1] + refl * skyc[1]) * exposure
            out[py, px, 2] = (b * (amb * skyc[2] + sunv * sunc[2]) * kd + spec * sunc[2] + refl * skyc[2]) * exposure
            out[py, px, 3] = 1.0
    return out


def rot(axis, deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    if axis == "x":
        return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
    if axis == "y":
        return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def main():
    outp = sys.argv[1]
    PAL, pgloss, sunc, skyc, V, blades = look_pal(opt("look", LOOK))
    size, ss = opt("size", 640), opt("ss", 4)
    N = size * ss
    spin = opt("spin", 0)
    if spin > 0:
        period = 360.0 / blades
        angs = [period * i / spin for i in range(spin)]
        a0, wd, gh = opt("ghost_at", 40.0), opt("ghost_w", 9.0), opt("ghost", 1.2)
        def cdist(u):
            v = abs(u - a0) % period
            return min(v, period - v)
        wts = [1.0 + gh * math.exp(-(cdist(u) / wd) ** 2) for u in angs]
    else:
        angs, wts = [0.0], [1.0]
    M = rot("z", opt("yaw", 0.0)) @ rot("y", -opt("pitch", 4.0)) @ rot("x", -opt("roll", 25.0))
    TU = np.concatenate([build(blades, u)[0] for u in ((0.0,) if spin == 0 else np.linspace(0, 360.0 / blades, 9)[:-1])])
    TU = (TU + np.array([4.6, 0.0, 0.0])) @ M.T
    az, el = math.radians(opt("azim", 125.0)), math.radians(opt("elev", 25.0))
    d = np.array([math.cos(el) * math.cos(az), math.cos(el) * math.sin(az), math.sin(el)])
    fov = math.radians(opt("fov", 22.0))
    rad = np.linalg.norm(TU.reshape(-1, 3), axis=1).max()
    dist = rad / math.sin(fov / 2) * 1.05
    eye = d * dist
    fwd = -d
    right = np.cross(fwd, [0, 0, 1.0])
    right /= np.linalg.norm(right)
    up = np.cross(right, fwd)
    f = 1 / math.tan(fov / 2)
    PU = TU - eye
    zu = PU @ fwd
    sxu = (PU @ right) / zu * f
    syu = (PU @ up) / zu * f
    lo_x, hi_x, lo_y, hi_y = sxu.min(), sxu.max(), syu.min(), syu.max()
    sc = 0.86 * N / max(hi_x - lo_x, hi_y - lo_y)
    L = np.array([float(v) for v in opt("sun", "0.35,0.55,0.75").split(",")])
    L /= np.linalg.norm(L)
    sw = -L
    su = np.cross(sw, [0.0, 0.0, 1.0]) if abs(sw[2]) < 0.95 else np.cross(sw, [1.0, 0.0, 0.0])
    su /= np.linalg.norm(su)
    sv = np.cross(sw, su)
    Q = TU.reshape(-1, 3)
    o = np.array([Q @ su, Q @ sv, Q @ sw]).min(1)
    o = o[0] * su + o[1] * sv + o[2] * sw - 0.1 * (su + sv + sw)
    R = Q - o
    extent = max((R @ su).max(), (R @ sv).max())
    SM = 3000
    scale = (SM - 2) / extent
    img = None
    for u, wt in zip(angs, wts):
        T, TN, ids = build(blades, u)
        T0 = T.copy()
        T = T + np.array([4.6, 0.0, 0.0])
        TW = T @ M.T
        NW = TN @ M.T
        P = TW - eye
        zc = P @ fwd
        sx = (P @ right) / zc * f
        sy = (P @ up) / zc * f
        px = (sx - (lo_x + hi_x) / 2) * sc + N / 2
        py = N / 2 - (sy - (lo_y + hi_y) / 2) * sc - 0.04 * N
        TP = np.stack([px, py, zc], -1).astype(np.float64)
        depth = np.full((N, N), np.inf)
        tid = np.full((N, N), -1, np.int64)
        bary = np.zeros((N, N, 3))
        raster(TP, NW, depth, tid, bary, 0, 0)
        SP = np.stack([((TW - o) @ su) * scale, ((TW - o) @ sv) * scale, (TW - o) @ sw], -1).astype(np.float64)
        smap = np.full((SM, SM), np.inf)
        raster_depth(SP, smap)
        one = shade(tid, bary, TW.astype(np.float64), NW.astype(np.float64), T0.astype(np.float64), ids.astype(np.int64),
                    M.astype(np.float64), eye.astype(np.float64), L, smap, o, su, sv, sw, scale, opt("sunk", 1.8),
                    opt("sky", 0.7), opt("exposure", 0.85), PAL, pgloss, V, sunc, skyc)
        img = one * (wt / sum(wts)) if img is None else img + one * (wt / sum(wts))
    print("triangles:", len(T), "passes:", len(angs), file=sys.stderr)
    pre = img.reshape(size, ss, size, ss, 4).mean((1, 3))
    a = pre[..., 3:4]
    rgb = np.where(a > 1e-6, pre[..., :3] / np.maximum(a, 1e-6), 0)
    rgb = np.maximum(rgb, 0)
    rgb = rgb * (1 + rgb / 4) / (1 + rgb)
    rgb = np.where(rgb <= 0.0031308, 12.92 * rgb, 1.055 * np.power(np.maximum(rgb, 0), 1 / 2.4) - 0.055)
    A = np.concatenate([rgb.clip(0, 1), a.clip(0, 1)], -1).astype(np.float32)
    a0 = A[..., 3]
    ys, xs = np.nonzero(a0 > 0.01)
    hgt = ys.max() - ys.min()
    if opt("edge", 0.25) > 0:
        inner = ndimage.gaussian_filter(ndimage.grey_erosion(a0, size=(3, 3)), 0.7)
        A[..., :3] *= (1 - opt("edge", 0.25) * np.clip(a0 - inner, 0, 1))[..., None]
    sh = np.zeros_like(a0)
    if opt("shadow", 0.26) > 0:
        dy, dxs = round(opt("drop", 0.10) * hgt), round(0.02 * hgt)
        sh = np.roll(np.roll(a0, dy, 0), dxs, 1)
        sh = ndimage.gaussian_filter(sh, opt("soft", 0.035) * hgt) * opt("shadow", 0.26)
    sc_ = np.array([0.30, 0.27, 0.23], np.float32)
    out_a = a0 + sh * (1 - a0)
    out_rgb = (A[..., :3] * a0[..., None] + sc_ * (sh * (1 - a0))[..., None]) / np.maximum(out_a, 1e-6)[..., None]
    im = Image.fromarray((np.concatenate([out_rgb, out_a[..., None]], -1).clip(0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")
    bb = im.getchannel("A").point(lambda v: 255 if v > 2 else 0).getbbox()
    m = opt("margin", 3)
    im = im.crop((max(0, bb[0] - m), max(0, bb[1] - m), min(size, bb[2] + m), min(size, bb[3] + m)))
    im.save(outp, optimize=True)
    print(outp, im.size, os.path.getsize(outp), "bytes")


if __name__ == "__main__":
    main()
