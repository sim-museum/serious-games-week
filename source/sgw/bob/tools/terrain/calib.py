#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, struct, math
import numpy as np
from PIL import Image
hm = sys.argv[1]; z = 11; X0, Y0 = 1029, 683
d = open(hm, 'rb').read(); x0, nxb, nzb, s = struct.unpack('<4i', d[6:22]); nx, nz = nxb*s, nzb*s
h = np.frombuffer(d[22:22+nx*nz*2], dtype='<u2').reshape(nz, nx); land = h > 0; cell = 1310.72 / s
a = np.asarray(Image.open('scan50_z11.png').convert('RGBA')).astype(int)[::3, ::3]
r, g, b, al = a[..., 0], a[..., 1], a[..., 2], a[..., 3]
water = (b > r + 40) & (b > 140)
unknown = ((r > 245) & (g > 245) & (b > 245)) | ((r > 240) & (g < 30) & (b > 240)) | (al < 128)
H, W = water.shape
py, px = np.mgrid[0:H, 0:W]; py = py * 3 + 1.5; px = px * 3 + 1.5
n = 256 * 2 ** z
lon = (X0 * 256 + px) / n * 360 - 180
lat = np.degrees(np.arctan(np.sinh(np.pi * (1 - 2 * (Y0 * 256 + py) / n))))
lat0, lon0 = 50.9, 1.6
E = (lon - lon0) * 111320 * math.cos(math.radians(lat0)); N = (lat - lat0) * 111132
k = ~unknown; E, N, Wt = E[k], N[k], water[k]
def score(th, sc, tu, tv):
    c, sn = math.cos(th), math.sin(th)
    u = sc * (c * E - sn * N) + tu; v = sc * (sn * E + c * N) + tv
    i = np.clip((u / cell).astype(int), 0, nx - 1); j = np.clip((v / cell).astype(int), 0, nz - 1)
    return np.mean(land[j, i] == ~Wt)
gE = (1.5839 - lon0) * 111320 * math.cos(math.radians(lat0)); gN = (50.8695 - lat0) * 111132
best = None
for th in np.radians(np.arange(-8, 8.1, 2)):
    for sc in np.arange(0.80, 1.21, 0.05):
        tu0 = 1202.5 * cell - sc * (math.cos(th) * gE - math.sin(th) * gN); tv0 = 890.5 * cell - sc * (math.sin(th) * gE + math.cos(th) * gN)
        for du in range(-6000, 6001, 1000):
            for dv in range(-6000, 6001, 1000):
                sco = score(th, sc, tu0 + du, tv0 + dv)
                if best is None or sco > best[0]: best = (sco, th, sc, tu0 + du, tv0 + dv)
print('coarse', best[0], math.degrees(best[1]), best[2], best[3], best[4])
sco, th, sc, tu, tv = best
for step in (300, 100, 30):
    imp = True
    while imp:
        imp = False
        for dth, dsc, du, dv in [(0.002,0,0,0),(-0.002,0,0,0),(0,0.005,0,0),(0,-0.005,0,0),(0,0,step,0),(0,0,-step,0),(0,0,0,step),(0,0,0,-step)]:
            s2 = score(th+dth, sc+dsc, tu+du, tv+dv)
            if s2 > sco: sco, th, sc, tu, tv = s2, th+dth, sc+dsc, tu+du, tv+dv; imp = True
print(f'fit agreement={sco:.4f} rot={math.degrees(th):.2f} deg scale={sc:.4f} tu={tu:.0f} tv={tv:.0f}  (lat0 {lat0} lon0 {lon0})')
def ll2game(la, lo):
    e = (lo - lon0) * 111320 * math.cos(math.radians(lat0)); nn = (la - lat0) * 111132
    return sc * (math.cos(th) * e - math.sin(th) * nn) + tu, sc * (math.sin(th) * e + math.cos(th) * nn) + tv
for name, la, lo in [('Cap Gris-Nez', 50.8695, 1.5839), ('Wissant', 50.8853, 1.6625), ('Calais', 50.9513, 1.8587)]:
    print(name, ['%.0f' % q for q in ll2game(la, lo)])
open('calib.txt', 'w').write(f'{lat0} {lon0} {math.degrees(th)} {sc} {tu} {tv}\n')
