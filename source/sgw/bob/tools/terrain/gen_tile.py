#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math
import numpy as np
from PIL import Image
(om, oz, ox0, oy0, mm, mz, mx0, my0, calib, U0, V0, S, PX, out) = sys.argv[1:15]
oz, ox0, oy0, mz, mx0, my0 = map(int, (oz, ox0, oy0, mz, mx0, my0)); U0, V0, S = float(U0), float(V0), float(S); PX = int(PX)
lat0, lon0, th, sc, tu, tv = map(float, open(calib).read().split()); th = math.radians(th)
O = np.asarray(Image.open(om).convert('LA')).astype(np.float32); M = np.asarray(Image.open(mm).convert('RGB')).astype(np.float32)
j, i = np.mgrid[0:PX, 0:PX].astype(np.float64)
u = U0 + (i + 0.5) * S / PX; v = V0 + S - (j + 0.5) * S / PX
du, dv = (u - tu) / sc, (v - tv) / sc
E = math.cos(th) * du + math.sin(th) * dv; N = -math.sin(th) * du + math.cos(th) * dv
lat = lat0 + N / 111132; lon = lon0 + E / (111320 * math.cos(math.radians(lat0)))
def merc(lat, lon, z, x0, y0):
    n = 256 * 2 ** z
    x = (lon + 180) / 360 * n - x0 * 256
    y = (1 - np.log(np.tan(np.radians(lat)) + 1 / np.cos(np.radians(lat))) / math.pi) / 2 * n - y0 * 256
    return x, y
def sample(img, x, y):
    h, w = img.shape[:2]; x = np.clip(x, 0, w - 1.001); y = np.clip(y, 0, h - 1.001)
    x0 = x.astype(int); y0 = y.astype(int); fx = (x - x0)[..., None] if img.ndim == 3 else x - x0; fy = (y - y0)[..., None] if img.ndim == 3 else y - y0
    return (img[y0, x0] * (1 - fx) * (1 - fy) + img[y0, x0 + 1] * fx * (1 - fy) + img[y0 + 1, x0] * (1 - fx) * fy + img[y0 + 1, x0 + 1] * fx * fy)
ox, oy = merc(lat, lon, oz, ox0, oy0); mx, my = merc(lat, lon, mz, mx0, my0)
o = sample(O, ox, oy); L = o[..., 0] / 255.0; valid = o[..., 1] > 128
m = sample(M, mx, my); r, g, b = m[..., 0], m[..., 1], m[..., 2]
from scipy import ndimage as ndi
water = ndi.binary_opening((b > r + 40) & (b > 140), iterations=8)
wood = ndi.binary_closing(ndi.binary_opening((g > r + 25) & (g > b + 5), iterations=2), iterations=2)
inside = (ox >= 0) & (oy >= 0) & (ox < O.shape[1] - 1) & (oy < O.shape[0] - 1)
valid = valid & inside
ramp_t = np.array([0.0, 0.25, 0.45, 0.62, 0.80, 1.0])
ramp_c = np.array([[52, 62, 34], [74, 92, 44], [106, 118, 58], [150, 142, 82], [186, 168, 104], [206, 194, 150]], np.float32)
Lc = np.clip((L - 0.12) / 0.75, 0, 1)
col = np.stack([np.interp(Lc, ramp_t, ramp_c[:, k]) for k in range(3)], -1)
wt = np.array((46, 62, 36), np.float32) * (0.7 + 0.6 * Lc[..., None])
col = np.where(wood[..., None], wt, col)
valid = valid & ~water
alpha = np.where(valid, 255, 0).astype(np.uint8)
e = np.minimum(np.minimum(i, PX - 1 - i), np.minimum(j, PX - 1 - j)) / (PX * 0.06)
alpha = (alpha * np.clip(e, 0, 1)).astype(np.uint8)
rgba = np.dstack([np.clip(col, 0, 255).astype(np.uint8), alpha])
Image.fromarray(rgba, 'RGBA').save(out.rsplit('.', 1)[0] + '.png')
with open(out, 'wb') as f:
    f.write(f'BOBOVL1 {PX} {PX} {U0:.1f} {V0:.1f} {S:.1f}\n'.encode()); f.write(rgba.tobytes())
print('wrote', out, 'water %.0f%% wood %.0f%% valid %.0f%%' % (water.mean()*100, wood.mean()*100, valid.mean()*100))
