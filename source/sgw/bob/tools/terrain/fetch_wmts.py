#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, math, os, urllib.request, urllib.error, time
layer, fmt, z, la0, lo0, la1, lo1, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), *map(float, sys.argv[4:8]), sys.argv[8]
def tile(lat, lon, z):
    n = 2 ** z; x = (lon + 180) / 360 * n
    y = (1 - math.log(math.tan(math.radians(lat)) + 1 / math.cos(math.radians(lat))) / math.pi) / 2 * n
    return int(x), int(y)
x0, y0 = tile(max(la0, la1), min(lo0, lo1), z); x1, y1 = tile(min(la0, la1), max(lo0, lo1), z)
os.makedirs(out, exist_ok=True); n = 0; tot = 0
ext = 'jpg' if 'jpeg' in fmt else 'png'
for y in range(y0, y1 + 1):
    for x in range(x0, x1 + 1):
        p = f"{out}/{z}_{x}_{y}.{ext}"
        if os.path.exists(p) or os.path.exists(p + '.404'): continue
        url = (f"https://data.geopf.fr/wmts?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER={layer}&STYLE=normal"
               f"&TILEMATRIXSET=PM&TILEMATRIX={z}&TILEROW={y}&TILECOL={x}&FORMAT={fmt}")
        req = urllib.request.Request(url, headers={"User-Agent": "terrain-research-client"})
        try: d = urllib.request.urlopen(req, timeout=30).read()
        except urllib.error.HTTPError as e:
            if e.code == 404: open(p + '.404', 'w').close(); continue
            raise
        open(p, 'wb').write(d); n += 1; tot += len(d)
        if tot > 200e6: sys.exit("size cap")
        time.sleep(0.05)
print(f"tiles x {x0}..{x1} y {y0}..{y1}: fetched {n}, {tot/1e6:.1f} MB")
from PIL import Image
im = Image.new('RGBA', (256 * (x1 - x0 + 1), 256 * (y1 - y0 + 1)))
for y in range(y0, y1 + 1):
    for x in range(x0, x1 + 1):
        p = f"{out}/{z}_{x}_{y}.{ext}"
        if os.path.exists(p): im.paste(Image.open(p).convert('RGBA'), ((x - x0) * 256, (y - y0) * 256))
im.save(out.rstrip('/') + '.png'); print(f"mosaic {out.rstrip('/')}.png: z={z} x0={x0} y0={y0}")
