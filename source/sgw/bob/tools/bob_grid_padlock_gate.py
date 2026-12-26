#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""SUNEXTRA-1221 gate: the quick padlock from the grid (S).

Reads the engine log of a flight run with BOB_TRACE_GRIDPAD=1 BOB_TRACE_PADKEY=1 and S presses scripted (BOB_SDL_KEY_MS).
The engine logs (VIEWSEL.CPP, OVERLAY.CPP):
  [gridpad] S pressed: view V target T                           a press (target 1: the view was padlocked on an enemy)
  [gridpad] aircraft 0x.. at screen X,Y depth D: inside|outside the centre square X0-X1 x Y0-Y1
  [gridpad] candidate 0x.. range R m: visible|not visible ...      the padlock keys' visibility rule for each one inside
  [gridpad] N in the square: padlocked the nearest visible|none to padlock
  [padkey] status: "..."                                         the message line

usage: bob_grid_padlock_gate.py RUN.LOG
Exits 0 when: at least one press locked ("Padlock: enemy ... (S again: off)"), every lock took the nearest VISIBLE aircraft
whose drawn position was inside the centre square and nothing outside it, every press with none visible inside said "No enemy
aircraft in the sight square", and every press while padlocked let go ("Padlock off"); 1 when one of these failed; 2 when the
log has no [gridpad] line (nothing was measured).
"""
import re
import sys

RX_PRESS = re.compile(r"\[gridpad\] S pressed: view (\d+) target (\d+)")
RX_AC = re.compile(r"\[gridpad\] aircraft (\S+) at screen (-?[\d.]+),(-?[\d.]+) depth (-?[\d.]+): (inside|outside)")
RX_CAND = re.compile(r"\[gridpad\] candidate (\S+) range (-?[\d.]+) m: (visible|not visible)")
RX_RES = re.compile(r"\[gridpad\] (\d+) in the square: (padlocked the nearest visible|none to padlock)")
RX_STATUS = re.compile(r'\[padkey\] status: "(.*)"')


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    lines = open(argv[1], "rb").read().decode("latin-1", "replace").splitlines()
    if not any("[gridpad]" in l for l in lines):
        print("RESULT NO-DATA: no [gridpad] line (BOB_TRACE_GRIDPAD off, S never reached the flight, or the run died)")
        return 2
    presses = []
    cur = None
    for l in lines:
        m = RX_PRESS.search(l)
        if m:
            cur = {"target": int(m.group(2)), "inside": [], "outside": [], "cand": {}, "result": None, "status": None}
            presses.append(cur)
            continue
        if cur is None:
            continue
        m = RX_AC.search(l)
        if m:
            (cur["inside"] if m.group(5) == "inside" else cur["outside"]).append(m.group(1))
            continue
        m = RX_CAND.search(l)
        if m:
            cur["cand"][m.group(1)] = (float(m.group(2)), m.group(3) == "visible")
            continue
        m = RX_RES.search(l)
        if m:
            cur["result"] = m.group(2)
            continue
        m = RX_STATUS.search(l)
        if m and cur["status"] is None:
            cur["status"] = m.group(1)
    bad, locks, offs, nones = [], 0, 0, 0
    for k, p in enumerate(presses, 1):
        st = p["status"] or ""
        if p["target"] == 1:
            offs += 1
            if st != "Padlock off":
                bad.append(f"press {k}: padlocked before, S must let go; said {st!r}")
            continue
        vis = {i: r for i, (r, v) in p["cand"].items() if v}
        if any(i not in p["inside"] for i in p["cand"]):
            bad.append(f"press {k}: a candidate outside the centre square")
        if vis:
            locks += 1
            if not st.startswith("Padlock: enemy") or "(S again: off)" not in st:
                bad.append(f"press {k}: {len(vis)} visible inside, no lock; said {st!r}")
            if p["result"] != "padlocked the nearest visible":
                bad.append(f"press {k}: result {p['result']!r}")
        else:
            nones += 1
            if st != "No enemy aircraft in the sight square":
                bad.append(f"press {k}: none visible inside; said {st!r}")
        print(f"press {k}: inside {len(p['inside'])} outside {len(p['outside'])} visible {len(vis)} -> {st!r}")
    print(f"presses {len(presses)}: locks {locks}, let go {offs}, none in the square {nones}")
    if locks == 0:
        bad.append("no press found an enemy in the square: nothing locked (fly the run so a bandit is ahead)")
    for b in bad:
        print("FAIL", b)
    print("RESULT", "PASS" if not bad else "FAIL")
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
