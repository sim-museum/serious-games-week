#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""F6REPLAY-1221 gate: Ctrl+F6, the bogie view (the padlocked aircraft from outside), in a flight and in the game's replay.

Reads the engine log of a run with BOB_TRACE_PADKEY=1 BOB_TRACE_AIDS=1 and keys scripted through BOB_DIK_MS (F1 = 0x3b,
Ctrl+F6 = 0x40 with the modifier 0x1d). The engine logs (VIEWSEL.CPP, bob_video.cpp, bob_aids.cpp):
  [dikms] tap N dik=0x40 mod=0x1d at Tms     a Ctrl+F6 press (dik=0x3b mod=0x00: F1)
  [bogie] Ctrl+F6: view V target T tracked P replay R
  [padkey] status: "..."                     the message line
  [aids] this pilot's aids now: ...          the aids file (BOB_AIDS_FILE)

usage: bob_bogie_view_gate.py RUN.LOG [flight|replay|flightoff] [aidsoff]
  flight: every Ctrl+F6 with an enemy padlocked shows the bogie view, the next one returns, one without a padlock says so;
          the aids file lists padlock_view while the bogie view is on (and only then)
  replay: the same in the game's replay; with aidsoff (BOB_AIDS_OFF=1) F1 still padlocks there and no aid is ever reported
  flightoff: a flight under the host's rule (BOB_AIDS_OFF=1): F1 does not padlock and every Ctrl+F6 says it is not allowed
Exits 0 PASS, 1 FAIL, 2 no data (no Ctrl+F6 reached the game).
"""
import re
import sys

RX_TAP = re.compile(r"\[dikms\] tap \d+ dik=0x([0-9a-f]+) mod=0x([0-9a-f]+)")
RX_STATUS = re.compile(r'\[padkey\] status: "(.*)"')
RX_BOGIE = re.compile(r"\[bogie\] Ctrl\+F6: view (\d+) target (\d+) tracked (\S+) replay (\d)")
RX_AIDS = re.compile(r"\[aids\] this pilot's aids now: (.*)")


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    mode = argv[2] if len(argv) > 2 else "flight"
    aidsoff = "aidsoff" in argv[3:]
    lines = open(argv[1], "rb").read().decode("latin-1", "replace").splitlines()
    events = []
    for l in lines:
        m = RX_TAP.search(l)
        if m:
            dik, mod = m.group(1), m.group(2)
            events.append(("key", "ctrlf6" if (dik == "40" and mod == "1d") else "f1" if dik == "3b" else dik))
            continue
        m = RX_BOGIE.search(l)
        if m:
            events.append(("bogie", int(m.group(4))))
            continue
        m = RX_STATUS.search(l)
        if m:
            events.append(("status", m.group(1)))
            continue
        m = RX_AIDS.search(l)
        if m:
            events.append(("aids", m.group(1).strip()))
    presses = [i for i, e in enumerate(events) if e == ("key", "ctrlf6")]
    if not presses:
        print("RESULT NO-DATA: no Ctrl+F6 press reached the game (BOB_DIK_MS, or the run died first)")
        return 2
    fails = []
    if mode == "flightoff":
        n = 0
        for i, (k, v) in enumerate(events):
            if k == "status" and v.startswith("Padlock: "):
                fails.append("a padlock under the host's rule: \"%s\"" % v)
            if (k, v) == ("key", "ctrlf6"):
                ans = next((e[1] for e in events[i + 1:] if e[0] == "status"), None)
                if ans != "Bogie view not allowed: the host has turned the aids off":
                    fails.append("Ctrl+F6 under the host's rule said \"%s\"" % ans)
                else:
                    n += 1
        print("Ctrl+F6 presses %d: refused %d; mode flightoff" % (len(presses), n))
        for f in fails[:12]:
            print("  FAIL: " + f)
        print("RESULT " + ("FAIL" if fails else "PASS"))
        return 1 if fails else 0
    padlocked = False
    bogie = False
    on = off = refused = 0
    f1_locks = 0
    aids = "none"
    aids_seen_bogie = False
    for i, (k, v) in enumerate(events):
        if k == "status":
            if v.startswith("Padlock: enemy"):
                padlocked = True
                f1_locks += 1
            elif v.startswith("Padlock off") or v.startswith("Padlock lost"):
                padlocked = False
                bogie = False
            elif v.startswith("Padlock not allowed"):
                if mode == "replay":
                    fails.append("the padlock was refused in the replay: \"%s\"" % v)
        elif k == "aids":
            aids = v
            if "padlock_view" in v:
                aids_seen_bogie = True
                if not bogie:
                    fails.append("the aids say padlock_view while the bogie view is off")
            if mode == "replay" and v != "none":
                fails.append("an aid reported while the replay played: %s" % v)
        elif (k, v) == ("key", "ctrlf6"):
            ans = next((e[1] for e in events[i + 1:] if e[0] == "status" or e == ("key", "ctrlf6") or e == ("key", "f1")), None)
            if ans in (None, "ctrlf6", "f1"):
                fails.append("a Ctrl+F6 press got no answer on the message line")
                continue
            if mode == "replay" and not any(e[0] == "bogie" and e[1] == 1 for e in events[i + 1:i + 3]):
                fails.append("the Ctrl+F6 handler did not see a replay (replay 0)")
            if bogie:
                if not ans.startswith("Bogie view off"):
                    fails.append("Ctrl+F6 in the bogie view did not return: \"%s\"" % ans)
                else:
                    bogie = False
                    off += 1
            elif padlocked:
                if not ans.startswith("Bogie view: the "):
                    fails.append("Ctrl+F6 with a padlocked enemy did not show the bogie view: \"%s\"" % ans)
                else:
                    bogie = True
                    on += 1
            else:
                if ans != "Bogie view: padlock an aircraft first (F1)":
                    fails.append("Ctrl+F6 without a padlock said \"%s\"" % ans)
                else:
                    refused += 1
    print("Ctrl+F6 presses %d: bogie view on %d, back %d, without a padlock %d; F1 locks %d; mode %s%s"
          % (len(presses), on, off, refused, f1_locks, mode, " (host's aids off)" if aidsoff else ""))
    if on == 0:
        fails.append("the bogie view never came on")
    if off == 0:
        fails.append("Ctrl+F6 never returned from the bogie view")
    if mode == "flight" and any(e[0] == "aids" for e in events) and not aids_seen_bogie:
        fails.append("the aids file never listed padlock_view")
    if fails:
        for f in fails[:12]:
            print("  FAIL: " + f)
        print("RESULT FAIL")
        return 1
    print("RESULT PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
