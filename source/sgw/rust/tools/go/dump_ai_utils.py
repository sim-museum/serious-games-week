# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random

from common import *
import katrain.core.constants as C
from katrain.core.ai import interp1d, interp2d
from katrain.core.utils import evaluation_class, format_visits, var_to_grid, weighted_selection_without_replacement


def main():
    rows = []
    for case in range(400):
        cr = random.Random(case * 7919 + 1)
        n = cr.randint(1, 40)
        ws = []
        for _ in range(n):
            k = cr.random()
            ws.append(0.0 if k < 0.05 else cr.random() * 10 ** cr.randint(-6, 2))
        pick_n = cr.choice([1, 1, 1, 2, 5, 15, 60])
        seed = cr.randint(0, 2**40)
        random.seed(seed)
        items = [(i, w) for i, w in enumerate(ws)]
        sel = [t[0] for t in weighted_selection_without_replacement(items, pick_n)]
        rows.append({"t": "wsel", "w": ws, "n": pick_n, "seed": seed, "sel": sel, "next": random.random()})
    tables1 = {"CALIBRATED_RANK_ELO": C.CALIBRATED_RANK_ELO, "AI_WEIGHTED_ELO": C.AI_WEIGHTED_ELO, "AI_SCORELOSS_ELO": C.AI_SCORELOSS_ELO}
    for name, tab in tables1.items():
        lo, hi = tab[0][0], tab[-1][0]
        xs = [lo - (hi - lo) * 0.2 + (hi - lo) * 1.4 * k / 60 for k in range(61)] + [p[0] for p in tab]
        rows.append({"t": "i1", "name": name, "xs": xs, "ys": [interp1d(tab, x) for x in xs]})
    grids = {n: getattr(C, n) for n in ["AI_LOCAL_ELO_GRID", "AI_TENUKI_ELO_GRID", "AI_TERRITORY_ELO_GRID", "AI_INFLUENCE_ELO_GRID", "AI_PICK_ELO_GRID"]}
    for name, g in grids.items():
        pts = []
        for k in range(120):
            cr = random.Random(k + 31)
            pts.append((cr.random() * 1.3 - 0.1, cr.random() * 70 - 5))
        pts += [(a, b) for a in g[0] for b in g[1]]
        rows.append({"t": "i2", "name": name, "pts": pts, "vals": [interp2d(g, x, y) for x, y in pts]})
    th = [10.0, 5.0, 2.0, 1.0, 0.5, 0.0]
    for pl in [-3, 0, 0.1, 0.5, 0.99, 1, 1.5, 2, 3.7, 5, 7, 9.99, 10, 40]:
        rows.append({"t": "ec", "pl": pl, "th": th, "r": evaluation_class(pl, th)})
    for n in [0, 5, 999, 1000, 1049, 1050, 12345, 99999, 100000, 100499, 100500, 999999, 1000000, 2500000, 123456789]:
        rows.append({"t": "fv", "n": n, "r": format_visits(n)})
    for sx, sy in [(19, 19), (9, 9), (13, 9), (7, 11)]:
        arr = list(range(sx * sy + 1))
        g = var_to_grid(arr, (sx, sy))
        rows.append({"t": "v2g", "sx": sx, "sy": sy, "g": g})
    write_jsonl("ai_utils.jsonl", rows)


if __name__ == "__main__":
    main()
