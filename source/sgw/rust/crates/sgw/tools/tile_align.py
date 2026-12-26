#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math, sys
import numpy as np
from PIL import Image


def png_box(path, frac):
    A = np.asarray(Image.open(path))[..., 3] / 255.0
    H, W = A.shape
    ys, xs = np.nonzero(A > 0.5)
    s = frac / max(W, H)
    ox, oy = (1 - W * s) / 2, (1 - H * s) / 2
    return (ox + xs.min() * s, oy + ys.min() * s, ox + (xs.max() + 1) * s, oy + (ys.max() + 1) * s)


T = float(sys.argv[1].split("=")[1]) if len(sys.argv) > 1 and sys.argv[1].startswith("T=") else 0.70
boxes = {
    "poker": (9 / 100, 18.8 / 100, 87.4 / 100, 83.5 / 100),
    "ultimate": png_box("ui/art/ultimate.png", 0.96),
    "chess": (24 / 100, 15 / 100, 76 / 100, 84 / 100),
    "go": (14 / 100, 14 / 100, 86 / 100, 86 / 100),
    "bridge": (11.9 / 100, 38.4 / 100, 88.1 / 100, 92.1 / 100),
    "racing": png_box("ui/art/cars/55-gordini.png", 0.96),
    "flight": png_box("ui/art/flight.png", 0.90),
}
visual = {"flight": 1.20}
FIT = 0.95
for name in ("k", "cx", "cy"):
    parts = []
    for art, (x0, y0, x1, y1) in boxes.items():
        w, h = x1 - x0, y1 - y0
        k = min(1.2, max(0.75, T / math.sqrt(w * h)))
        if art in visual:
            k = min(k * visual[art], FIT / max(w, h))
        v = {"k": k, "cx": (x0 + x1) / 2, "cy": (y0 + y1) / 2}[name]
        parts.append('root.d.art == "%s" ? %.3f' % (art, v))
    print("    property <float> art-%s: %s : %s;" % (name, " : ".join(parts), "1.0" if name == "k" else "0.5"))
