#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math, os
import numpy as np
from PIL import Image, ImageFilter

CLASSES = [
    (0, 'none', (0, 0, 0), 'no source data: the game keeps its own ground'),
    (1, 'keep', (255, 0, 255), "the game's own airfield (AT_airField) or a coast mismatch: never overdrawn"),
    (2, 'sea', (40, 70, 160), "the game's own sea (AT_sea): never overdrawn"),
    (3, 'water', (70, 130, 230), 'inland water from the map (lakes, wide rivers, docks)'),
    (4, 'arable', (214, 190, 110), 'arable field'),
    (5, 'pasture', (140, 190, 90), 'pasture / meadow'),
    (6, 'woods', (30, 100, 40), 'woods'),
    (7, 'heath', (150, 120, 90), 'heath / rough grazing'),
    (8, 'orchard', (110, 160, 60), 'orchard / garden'),
    (9, 'village', (200, 120, 100), 'village / scattered buildings'),
    (10, 'town', (170, 60, 60), 'town'),
    (11, 'city', (110, 20, 30), 'city'),
    (12, 'marsh', (90, 140, 130), 'marsh / wet meadow with drains'),
    (13, 'sand', (236, 226, 160), 'sand / dunes / beach'),
    (14, 'chalk', (245, 245, 240), 'chalk (cliffs and chalk scars; from the game data)'),
    (15, 'open', (235, 235, 205), 'open land, arable or pasture not shown by the map (classify output only)'),
]
NONE, KEEP, SEA, WATER, ARABLE, PASTURE, WOODS, HEATH, ORCHARD, VILLAGE, TOWN, CITY, MARSH, SAND, CHALK, OPEN = range(16)
SANDCAND = 16
NCLS = 17
PALETTE = np.zeros((256, 3), np.uint8)
for _i, _n, _c, _d in CLASSES:
    PALETTE[_i] = _c
PALETTE[SANDCAND] = (200, 150, 120)
PALETTE[255] = (255, 255, 255)

def ll2px(lat, lon, z):
    n = 256.0 * 2 ** z
    lat = np.clip(lat, -85, 85)
    x = (np.asarray(lon) + 180.0) / 360.0 * n
    y = (1 - np.log(np.tan(np.radians(lat)) + 1 / np.cos(np.radians(lat))) / math.pi) / 2 * n
    return x, y

def px2ll(x, y, z):
    n = 256.0 * 2 ** z
    lon = np.asarray(x) / n * 360.0 - 180.0
    lat = np.degrees(np.arctan(np.sinh(math.pi * (1 - 2 * np.asarray(y) / n))))
    return lat, lon

LAT0, LON0 = 50.9, 1.6
KX = 111320.0 * math.cos(math.radians(LAT0)); KY = 111132.0

def ll2en(lat, lon):
    return (np.asarray(lon) - LON0) * KX, (np.asarray(lat) - LAT0) * KY

def en2ll(e, n):
    return LAT0 + np.asarray(n) / KY, LON0 + np.asarray(e) / KX

def load_calib(path):
    d = {}
    for line in open(path):
        p = line.split()
        if p and not p[0].startswith('#'):
            d[p[0]] = p[1:]
    A = np.array([float(v) for v in d['A']]).reshape(2, 3)
    Q = np.array([float(v) for v in d['Q']]).reshape(2, 3) if 'Q' in d else np.zeros((2, 3))
    W = [[float(v) for v in line.split()[1:7]] for line in open(path) if line.startswith('W ')]
    return Calib(A, Q, W or None)

class Calib:
    SQ = 1e5
    WSIG = 10000.0
    WPRIOR = 0.25
    def __init__(self, A, Q=None, W=None):
        self.A = np.asarray(A, float); self.Q = np.zeros((2, 3)) if Q is None else np.asarray(Q, float)
        self.W = np.zeros((0, 6)) if W is None else np.asarray(W, float).reshape(-1, 6)
    def warp(self, e, n):
        if not len(self.W):
            return 0.0, 0.0
        su = np.full(np.shape(e), 0.0); sv = np.full(np.shape(e), 0.0); ku = np.full(np.shape(e), self.WPRIOR); kv = ku.copy()
        for ce, cn, du, dv, wu, wv in self.W:
            k = np.exp(-((e - ce) ** 2 + (n - cn) ** 2) / (2 * self.WSIG ** 2))
            su += k * wu * du; ku += k * wu; sv += k * wv * dv; kv += k * wv
        return su / ku, sv / kv
    def en2uv(self, e, n):
        e = np.asarray(e, float); n = np.asarray(n, float)
        es, ns = e / self.SQ, n / self.SQ
        u = self.A[0, 0] * e + self.A[0, 1] * n + self.A[0, 2] + self.SQ * (self.Q[0, 0] * es * es + self.Q[0, 1] * es * ns + self.Q[0, 2] * ns * ns)
        v = self.A[1, 0] * e + self.A[1, 1] * n + self.A[1, 2] + self.SQ * (self.Q[1, 0] * es * es + self.Q[1, 1] * es * ns + self.Q[1, 2] * ns * ns)
        if len(self.W):
            du, dv = self.warp(e, n)
            u = u + du; v = v + dv
        return u, v
    def uv2en(self, u, v):
        u = np.asarray(u, float); v = np.asarray(v, float)
        M = self.A[:, :2]; Mi = np.linalg.inv(M)
        e = Mi[0, 0] * (u - self.A[0, 2]) + Mi[0, 1] * (v - self.A[1, 2])
        n = Mi[1, 0] * (u - self.A[0, 2]) + Mi[1, 1] * (v - self.A[1, 2])
        if np.any(self.Q) or len(self.W):
            for _ in range(8):
                uu, vv = self.en2uv(e, n)
                du, dv = u - uu, v - vv
                e = e + Mi[0, 0] * du + Mi[0, 1] * dv
                n = n + Mi[1, 0] * du + Mi[1, 1] * dv
        return e, n
    def ll2uv(self, lat, lon):
        return self.en2uv(*ll2en(lat, lon))
    def uv2ll(self, u, v):
        return en2ll(*self.uv2en(u, v))
    def scale_rot(self):
        M = self.A[:, :2]
        sx = math.hypot(M[0, 0], M[1, 0]); sy = math.hypot(M[0, 1], M[1, 1])
        return sx, sy, math.degrees(math.atan2(M[1, 0], M[0, 0])), math.degrees(math.atan2(-M[0, 1], M[1, 1]))

BLOCK_M = 1310.72
NBLK = 512

def find_gamedir(arg=None):
    for c in [arg, os.environ.get('BOB_GAMEDIR'),
              os.path.join(os.environ.get('TERR_SCRATCH', '/home/user/bob-wt/terr23-scratch'), 'gamedir')]:
        if c and os.path.isdir(os.path.join(c, 'Landscap')):
            return c
    raise SystemExit('game directory with Landscap/ not found: pass it or set BOB_GAMEDIR')

def load_atmap(path):
    z = np.load(path)
    return z['at'], int(z['px'])

def box(mask, r):
    if r <= 0:
        return mask.astype(np.float32)
    a = np.pad(mask.astype(np.float64 if np.issubdtype(np.asarray(mask).dtype, np.floating) else np.int32), r + 1, mode='edge')
    c = a.cumsum(0).cumsum(1)
    k = 2 * r + 1
    s = c[k:, k:] - c[:-k, k:] - c[k:, :-k] + c[:-k, :-k]
    return (s[:mask.shape[0], :mask.shape[1]] / float(k * k)).astype(np.float32)

def dilate(mask, r):
    return box(mask, r) > 0

def erode(mask, r):
    return box(mask, r) >= 1.0 - 1e-6

def mode_filter(lab, size):
    return np.array(Image.fromarray(lab.astype(np.uint8), 'L').filter(ImageFilter.ModeFilter(size)))
