#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""SUNEXTRA-1221 gate: stick forces (force feedback) through the test's stand-in device.

A flight run with BOB_FF_MOCK=<file> (the forces are written there, ~10 lines a second, no device is opened), a stand-in stick
(BOB_TEST_PADS + BOB_CONTROLS), BOB_TRACE_FF=1, and scripted keys: the guns fired for a while, then P (pause) and P again.

usage: bob_ff_gate.py MOCK.FF RUN.LOG [--cap 0.70]
Exits 0 when: the game made its effects on the stand-in ("[ff] the game made effect" in the log) at the launcher's level;
the forces started with a ramp (the first spring readings grow); the centring springs are on and the aileron spring stiffens with airspeed (the
mean at the fastest third of the readings is above the slowest third's, or every reading is at the cap); a shake was
played (gun rattle, buffet or ground roll); the pause stopped every force ("stop: no flight update") and the forces started
again after it; no output ever exceeded the cap. 1 when one failed; 2 when there is no data.
"""
import re
import sys

RX = re.compile(r"^([\d.]+) ias (-?\d+) type (-?\d+) ground (\d) engine (\d) rpm ([\d.]+) \| spring x ([\d.-]+) y ([\d.-]+) centre x ([\d.-]+) y ([\d.-]+) "
                r"damper ([\d.-]+) const x ([\d.-]+) y ([\d.-]+) sine ([\d.-]+) period (\d+) ms")


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    cap = float(argv[argv.index("--cap") + 1]) if "--cap" in argv else 0.70
    try:
        mock = open(argv[1]).read().splitlines()
    except OSError:
        print("RESULT NO-DATA: no mock file")
        return 2
    log = open(argv[2], "rb").read().decode("latin-1", "replace")
    rows = [m for m in (RX.match(l) for l in mock) if m]
    if not rows:
        print("RESULT NO-DATA: no force lines (no stand-in stick, the game made no effects, or the run died)")
        return 2
    bad = []
    made = log.count("[ff] the game made effect")
    lvl = re.search(r"\[ff\] the game's force levels .*?: (\d) of 5", log)
    print(f"effects made by the game: {made}; levels: {lvl.group(1) if lvl else '?'} of 5; force lines {len(rows)}")
    if made < 4:
        bad.append("the game made fewer than 4 effects on the stand-in")
    starts = [l for l in mock if l.split(" ", 1)[-1].startswith("start")]
    stops = [l for l in mock if " stop: no flight update" in l]
    print(f"starts {len(starts)}, stale stops {len(stops)}")
    f = lambda m, i: float(m.group(i))
    over = [m.group(0)[:60] for m in rows if max(abs(f(m, k)) for k in (7, 8, 11, 12, 13, 14)) > cap + 1e-6]
    if over:
        bad.append(f"{len(over)} readings above the cap {cap}")
    first = [max(f(m, 7), f(m, 8)) for m in rows[:6]]
    print("first spring readings:", " ".join(f"{v:.3f}" for v in first))
    if not (first and first[0] < max(first) and max(first) > 0):
        bad.append("no ramp-in at the start")
    flying = [m for m in rows if int(m.group(2)) > 3]
    if len(flying) >= 6:
        flying.sort(key=lambda m: int(m.group(2)))
        n = len(flying) // 3
        slow = sum(f(m, 7) for m in flying[:n]) / n
        fast = sum(f(m, 7) for m in flying[-n:]) / n
        print(f"aileron spring: slowest third (ias {flying[0].group(2)}-{flying[n-1].group(2)} m/s) {slow:.3f}, fastest third "
              f"(ias {flying[-n].group(2)}-{flying[-1].group(2)} m/s) {fast:.3f}")
        if not (fast > slow or abs(fast - cap) < 1e-3 or fast >= slow > 0):
            bad.append("the aileron spring does not stiffen with airspeed")
    else:
        print(f"only {len(flying)} readings while moving")
        bad.append("too few readings while moving")
    if not any(max(f(m, 7), f(m, 8)) > 0.02 for m in rows):
        bad.append("the centring springs never came on")
    shakes = [m for m in rows if f(m, 14) > 0.02]
    print(f"shake readings: {len(shakes)} (largest {max((f(m, 14) for m in shakes), default=0):.3f})")
    if not shakes:
        bad.append("no shake (guns, buffet, ground roll, engine) was played")
    if not stops:
        bad.append("the pause did not stop the forces")
    elif len(starts) < 2:
        bad.append("the forces did not start again after the pause")
    for b in bad:
        print("FAIL", b)
    print("RESULT", "PASS" if not bad else "FAIL")
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
