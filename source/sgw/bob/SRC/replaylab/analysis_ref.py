# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import datetime
import math
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.environ.get("REPLAYLAB_HOME", os.path.expanduser("~/replaylab")))
from replaylab import acmi, identity, track
from replaylab.align import compare
from replaylab.landing import gate_values, infer_runway, runway_channels, runway_coords, touchdown

out = sys.stdout


def num(v):
    v = float(v)
    return " nan" if not math.isfinite(v) else " %.17g" % v


def clock_text(rec, t):
    try:
        ref_dt = datetime.datetime.fromisoformat(rec.globals["ReferenceTime"].replace("Z", "+00:00"))
    except (KeyError, ValueError):
        ref_dt = None
    if ref_dt is not None:
        return (ref_dt + datetime.timedelta(seconds=float(t))).strftime("%H:%M:%S")
    c = int(t)
    return "%02d:%02d:%02d" % (c // 3600, c // 60 % 60, c % 60)


def hit_bursts(rec, names, gap=1.5):
    cur, res = {}, []
    for et, text in sorted(rec.events, key=lambda e: e[0]):
        m = re.match(r"Message\|\s*([0-9a-fA-F]+)\s*\|\s*hit by\s+([0-9a-fA-F]+)", text)
        if not m:
            continue
        key = (m.group(2).lower(), m.group(1).lower())
        b = cur.get(key)
        if b is not None and et - b["t1"] <= gap:
            b["t1"], b["n"] = et, b["n"] + 1
            continue
        b = dict(t0=et, t1=et, n=1, key=key)
        cur[key] = b
        res.append(b)
    for b in res:
        sh, tg = (names.get(k, (k, "#888888")) for k in b["key"])
        b["col"] = sh[1]
        b["text"] = "%s  %s hit %s%s" % (clock_text(rec, b["t0"]), sh[0], tg[0], " x%d" % b["n"] if b["n"] > 1 else "")
    return res


def safe_axis(c, t):
    try:
        return c.axis_at_ref_time(t)
    except ValueError:
        return float("nan")


def dump_comparison(tag, c, chans):
    n = len(c.axis)
    out.write("CMP %s %d" % (tag, n) + (num(c.axis[0]) + num(c.axis[-1]) if n else "") + "\n")
    if not n:
        return
    for k in chans:
        if k not in c.ref_vals:
            continue
        s = c.stats(k)
        out.write("CS %s %s %d" % (tag, k, s["n"]) + (num(s["mean"]) + num(s["rms"]) + num(s["max_abs"]) if s["n"] else " nan nan nan") + "\n")
        for q in range(6):
            i = q * (n - 1) // 5
            out.write("CV %s %s %d" % (tag, k, i) + num(c.ref_vals[k][i]) + num(c.cmp_vals[k][i]) + num(c.diff[k][i]) + "\n")
    for q in range(6):
        i = q * (n - 1) // 5
        out.write("CT %s %d" % (tag, i) + num(c.extra["ref_t"][i]) + num(c.extra["cmp_t"][i])
                  + (num(c.extra["cross_track"][i]) + num(c.extra["time_delta"][i]) if "cross_track" in c.extra else "") + "\n")
        rt, ct = c.times_at(c.axis[i])
        out.write("CA %s %d" % (tag, i) + num(rt) + num(ct) + num(safe_axis(c, c.extra["ref_t"][i]))
                  + num(np.interp(c.axis[i] + 0.37, c.axis, c.diff[chans[0]])) + "\n")


def main():
    rec = acmi.read(sys.argv[1])
    air = rec.aircraft()
    ids = identity.assign(air)
    names = {o.id.lower(): (ids[o.id].name, ids[o.id].colour) for o in air}
    for b in hit_bursts(rec, names):
        out.write("BURST" + num(b["t0"]) + num(b["t1"]) + " %d %s %s %s|%s\n" % (b["n"], b["key"][0], b["key"][1], b["col"], b["text"]))
    usable = [o for o in air if len(o.t) > 50]
    if len(usable) < 2:
        out.write("NOPAIR\n")
        return
    for o in usable:
        tr = track.Track(o)
        bi = int(np.nanargmax(tr["g"]))
        out.write("GMAX %s %d" % (o.id, bi) + num(tr.t[bi]) + num(tr["g"][bi]) + "\n")
    ro, co = usable[0], None
    if len(sys.argv) > 2:
        ro = rec.find(sys.argv[2])
    if len(sys.argv) > 3:
        co = rec.find(sys.argv[3])
    if co is None:
        for o in usable:
            if o is not ro and ids[o.id].player:
                co = o
    if co is None:
        co = [o for o in usable if o is not ro][0]
    origin = (rec.ref_lon, rec.ref_lat)
    ref, cmp_ = track.Track(ro, origin=origin), track.Track(co, origin=origin)
    out.write("PAIR %s|%s\n" % (ref.label, cmp_.label))
    chans = ["alt", "gs", "vs", "g", "IAS", "roll", "pitch", "course", "fpa", "turn", "AOA", "AGL", "Throttle"]
    chans = [c for c in chans if c in ref.ch and c in cmp_.ch]
    for mode in ("time", "dist", "place"):
        dump_comparison(mode, compare(ref, cmp_, chans, mode=mode), chans)
    pt = (float(ref.x[ref.t.size // 2]), float(ref.y[ref.t.size // 2]))
    c = compare(ref, cmp_, chans, mode="time", point=pt)
    out.write("EV" + num(c.extra["ref_event"]) + num(c.extra["cmp_event"]) + "\n")
    dump_comparison("timept", c, chans)
    dump_comparison("timeev", compare(ref, cmp_, chans, mode="time", ref_event=ref.t[ref.t.size // 3], cmp_event=cmp_.t[cmp_.t.size // 4]), chans)
    try:
        rwy = infer_runway(ref)
    except ValueError as e:
        out.write("RWYERR %s\n" % e)
        return
    out.write("RWY" + num(rwy.x) + num(rwy.y) + num(rwy.heading) + num(rwy.elev) + num(rwy.glide) + " %s|%s\n" % (rwy.source, rwy.describe().replace("\u00b0", " deg")))
    for tr in (ref, cmp_):
        runway_channels(tr, rwy)
    for who, tr in (("ref", ref), ("cmp", cmp_)):
        td = touchdown(tr, ground_alt=None if touchdown(tr) else rwy.elev)
        if td is None:
            out.write("TD %s 0\n" % who)
            continue
        td.rwy_dist, td.rwy_xtrack = runway_coords(rwy, td.x, td.y)
        out.write("TD %s 1" % who + "".join(num(v) for v in (td.t, td.x, td.y, td.gs, td.sink, td.pitch, td.peak_g, td.ground_alt,
                                                              td.rwy_dist, td.rwy_xtrack, td.extrapolated)) + "\n")
    for who, tr in (("ref", ref), ("cmp", cmp_)):
        gv = gate_values(tr)
        for gi, g in enumerate((3.0, 2.0, 1.0, 0.5, 0.0)):
            d = gv[g]
            out.write("GATE %s %d %d" % (who, gi, 1 if d else 0) + ("".join(" %s%s" % (k, num(v)) for k, v in sorted(d.items())) if d else "") + "\n")
    rch = [c for c in ("hat", "gp_dev", "rwy_xtrack", "gs", "vs", "IAS", "pitch", "roll") if c in ref.ch and c in cmp_.ch]
    dump_comparison("runway", compare(ref, cmp_, rch, mode="runway"), rch)


main()
