# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import os
import sys

sys.path.insert(0, os.environ.get("REPLAYLAB_HOME", os.path.expanduser("~/replaylab")))
from replaylab import acmi, identity, terrain, track


def num(v):
    return " nan" if not math.isfinite(v) else " %.17g" % v


def attitude(tr, q, at):
    get = (lambda c: tr.at(c, q)) if at else (lambda c: tr[c][q])
    ch = "heading" if "heading" in tr.ch else ("yaw" if "yaw" in tr.ch else "course")
    import numpy as np
    yaw = np.radians(get(ch))
    pitch = np.radians(get("pitch") if "pitch" in tr.ch else get("fpa"))
    roll = np.radians(get("roll")) if "roll" in tr.ch else np.zeros_like(yaw)
    return float(yaw), float(pitch), float(roll)


def main():
    out = sys.stdout
    rec = acmi.read(sys.argv[1])
    air = rec.aircraft()
    out.write("REC objects=%d aircraft=%d projectiles=%d events=%d%s%s\n" % (
        len(rec.objects), len(air), len(rec.projectiles()), len(rec.events), num(rec.ref_lon), num(rec.ref_lat)))
    ids = identity.assign(air)
    for o in air:
        d = ids[o.id]
        out.write("ID %s|%s|%s|%s|%s|%d|%d|%s|%d|%s|%d\n" % (
            o.id, d.display, d.colour, identity.kind_of(o.name), d.side, d.flight, d.element, d.role,
            1 if d.player else 0, d.group, len(o.t)))
    hm = terrain.provider_for(rec.globals, sys.argv[2] if len(sys.argv) > 2 else None)
    out.write("TERRAIN %s\n" % ("loaded" if hm else "none"))
    if hm:
        pts = [(413593.91, 890149.14), (411323.91, 895782.06), (0, 0), (-5000, 3000), (500000, 700000),
               (300000.5, 800000.25), (1e7, 1e7), (-1e7, -1e7), (420000, 880000), (380000, 920000)]
        for u, v in pts:
            out.write("TG %.17g %.17g%s\n" % (u, v, num(float(hm.height_at(u, v)))))
    shown, done = 0, set()
    for o in air:
        player = ids[o.id].player
        if not o.t or (shown >= 6 and not player) or o.id in done:
            continue
        done.add(o.id)
        shown += 1
        tr = track.Track(o)
        t0, t1 = float(tr.t[0]), float(tr.t[-1])
        dur = t1 - t0
        out.write("TRK %s|%s|%d|%d|%s|%s%s\n" % (o.id, tr.label, tr.t.size, len(tr.segments), tr.frame, num(t0), num(t1)))
        times = [t0 + k * (dur / 8.0) for k in range(9)] + [t0 - 1.0, t1 + 1.0, t0 + dur / 2 + 0.0137]
        for t in times:
            out.write("AT %s%s %d\n" % (o.id, num(t), 1 if track_at_clock(tr, t) else 0))
            for name in tr.channels:
                out.write("CH %s%s %s%s\n" % (o.id, num(t), name, num(float(tr.at(name, t)))))
            y, p, r = attitude(tr, t, True)
            out.write("ATT %s%s%s%s%s\n" % (o.id, num(t), num(y), num(p), num(r)))
            if hm:
                x, yy = float(tr.at("x", t)), float(tr.at("y", t))
                out.write("TH %s%s%s\n" % (o.id, num(t), num(float(hm.height_at(x, yy))) if math.isfinite(x) and math.isfinite(yy) else " nan"))
        for i in (0, tr.t.size // 2, tr.t.size - 1):
            y, p, r = attitude(tr, i, False)
            out.write("ATI %s %d%s%s%s\n" % (o.id, i, num(y), num(p), num(r)))
        for a, b in tr.segments:
            out.write("SEG %s %d %d\n" % (o.id, a, b))


def track_at_clock(tr, t):
    return bool(math.isfinite(t)) and tr.t[0] <= t <= tr.t[-1]


main()
