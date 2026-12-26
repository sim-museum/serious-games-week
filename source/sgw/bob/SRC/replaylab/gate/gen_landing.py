# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import random
import sys

R = 6371008.8
LON0, LAT0 = 119.5, 32.0
DT = 0.05


def flight(y_off, v_app, glide, sag, seed):
    rnd = random.Random(seed)
    rows = []
    x = -9000.0
    alt = 1.7 + (-x) * math.tan(math.radians(glide)) + sag
    t, v = 0.0, v_app
    rolling = False
    td_t = 0.0
    while t < 400:
        if not rolling:
            gp = 1.7 + max(-x, 0.0) * math.tan(math.radians(glide)) + sag * min(1.0, max(-x, 1.0) / 6000.0)
            if -x < 220:
                alt = max(1.7, alt - 0.6 * DT)
                if alt <= 1.7 + 1e-9:
                    rolling, td_t = True, t
            else:
                alt += (gp - alt) * 0.5 * DT
            v = v_app - (v_app - 62.0) * min(1.0, max(0.0, 1 - (-x) / 9000.0))
            pitch = 4.0 + 1.5 * math.sin(t / 7.0)
        else:
            alt = 1.7
            v = max(0.0, v - 4.0 * DT)
            pitch = 0.0
        yy = y_off * max(0.0, min(1.0, (-x) / 6000.0)) + rnd.uniform(-0.05, 0.05)
        rows.append((t, x, yy, alt, pitch, 90.0, v))
        x += v * DT
        t += DT
        if rolling and v <= 0.0 and t - td_t > 30:
            break
    return rows


def main(path):
    gold = flight(0.0, 78.0, 3.0, 0.0, 1)
    mine = flight(40.0, 84.0, 3.0, 25.0, 2)
    out = ["FileType=text/acmi/tacview", "FileVersion=2.2", "0,ReferenceTime=1950-06-25T00:00:00Z", "0,ReferenceLongitude=%.6f" % LON0,
           "0,ReferenceLatitude=%.6f" % LAT0, "0,DataSource=synthetic landing", "0,Title=RL-5 gate"]
    n = max(len(gold), len(mine))
    events = {400: "Message|2|hit by 1", 401: "Message|2|hit by 1", 402: "Message|2|hit by 1", 430: "Message|1|hit by 2", 600: "Message|2|hit by 1"}
    for k in range(n):
        out.append("#%.2f" % (k * DT))
        if k in events:
            out.append("0,Event=" + events[k])
        for oid, rows, pilot, colour in (("1", gold, False, "Red"), ("2", mine, True, "Blue")):
            if k >= len(rows):
                continue
            t, x, y, alt, pitch, hdg, v = rows[k]
            lon = LON0 + math.degrees(x / (R * math.cos(math.radians(LAT0))))
            lat = LAT0 + math.degrees(y / R)
            out.append("%s,T=%.7f|%.7f|%.2f|0.00|%.2f|%.2f|%.2f|%.2f|%.2f,Name=F-86,Type=Air+FixedWing,Color=%s%s,IAS=%.2f,AGL=%.2f,CallSign=%s" % (
                oid, lon, lat, alt, pitch, hdg, x + 413000, y + 890000, hdg, colour, ",Pilot=Player" if pilot else "", v, alt,
                "GOLD" if oid == "1" else "ME"))
    open(path, "w").write("\n".join(out) + "\n")


main(sys.argv[1])
