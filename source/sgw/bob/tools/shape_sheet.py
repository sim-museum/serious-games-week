#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import sys, glob, os
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.collections import PolyCollection

def load(path):
    V, F, hdr = [], [], []
    for ln in open(path):
        t = ln.split()
        if ln.startswith("#"): hdr.append(ln.strip())
        elif t and t[0] == "v": V.append(tuple(float(x) for x in t[1:4]))
        elif t and t[0] == "f": F.append((int(t[1])-1, int(t[2])-1, int(t[3])-1, tuple(int(x)/255 for x in t[4:7])))
    return V, F, hdr

def view(ax, V, F, ia, ib, depth, sign, title):
    polys, cols, keys = [], [], []
    for a, b, c, rgb in F:
        p = [V[a], V[b], V[c]]
        polys.append([(q[ia], q[ib]) for q in p])
        keys.append(sign * sum(q[depth] for q in p) / 3)
        cols.append(rgb)
    order = sorted(range(len(polys)), key=lambda i: keys[i])
    pc = PolyCollection([polys[i] for i in order], facecolors=[cols[i] for i in order], edgecolors="k", linewidths=0.15)
    ax.add_collection(pc)
    ax.set_aspect("equal"); ax.autoscale_view(); ax.set_title(title, fontsize=6); ax.tick_params(labelsize=5)

def main():
    d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "SRC", "replaylab", "shapes")
    out = sys.argv[2] if len(sys.argv) > 2 else "shape_sheet.png"
    files = sorted(glob.glob(os.path.join(d, "*.mesh")))
    fig, axs = plt.subplots(len(files), 3, figsize=(9, 2.3*len(files)))
    for r, f in enumerate(files):
        V, F, hdr = load(f)
        name = os.path.basename(f)[:-5]
        view(axs[r][0], V, F, 1, 0, 2, 1, name + " top (nose up)")
        view(axs[r][1], V, F, 0, 2, 1, -1, "side (nose right)")
        view(axs[r][2], V, F, 1, 2, 0, 1, "front")
    fig.tight_layout()
    fig.savefig(out, dpi=110)
    print(out)

main()
