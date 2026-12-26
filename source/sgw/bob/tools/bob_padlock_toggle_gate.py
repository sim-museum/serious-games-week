#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""PADLOCKWIN-1219 gate: each padlock key (F1 enemy, F2 friendly, F3 ground target, F4 waypoint) pressed twice must lock on
and then let go, and the message line must say so.

Reads the engine log of a flight run with BOB_TRACE_PADKEY=1 and the presses scripted (BOB_SDL_KEY_MS, or real Win32
presses under Wine).  The engine logs (VIEWSEL.CPP, bob_video.cpp, OVERLAY.CPP):
  [padkey] sdl down F1 scancode 58 repeat 0 ...                  the key event as SDL delivered it
  [padkey] key 132: view 0 target 1 tracked 0x... not-available 0  a press that locked (target = the key's kind)
  [padkey] key 132 again: padlock (target kind 1) cancelled, ...  the same key again: let go
  [padkey] status: "Padlock: enemy Bf 109E"                       what the message line shows from then on

usage: bob_padlock_toggle_gate.py RUN.LOG [--keys F1,F2,F3,F4]
Exits 0 when, for every key asked, the first press locked (the status names the padlock), the next press of the same key
let go (status "Padlock off") and no "View Not Available" was shown for either press; 1 when a key failed; 2 when the log
has no [padkey] line at all (nothing was measured: tracing off, the keys never reached the flight, or the run died).
"""
import re
import sys

KEYVAL = {"F1": 132, "F2": 134, "F3": 136, "F4": 138}
KIND = {"F1": 1, "F2": 2, "F3": 3, "F4": 4}

RX_SDL = re.compile(r"\[padkey\] sdl (down|up) (F\d+) .*repeat (\d)")
RX_LOCK = re.compile(r"\[padkey\] key (\d+): view (\d+) target (\d+) tracked (\S+) not-available (\d)")
RX_CANCEL = re.compile(r"\[padkey\] key (\d+) again: padlock \(target kind (\d+)\) cancelled")
RX_STATUS = re.compile(r'\[padkey\] status: "(.*)"')
RX_NOVIEW = re.compile(r"\[padkey\] message: View Not Available")


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    path = argv[1]
    keys = ["F1", "F2", "F3", "F4"]
    if "--keys" in argv:
        keys = [k.strip().upper() for k in argv[argv.index("--keys") + 1].split(",") if k.strip()]
    lines = open(path, "rb").read().decode("latin-1", "replace").splitlines()
    pad = [l for l in lines if "[padkey]" in l]
    if not pad:
        print(f"NOTHING LOGGED: no [padkey] line in {path} (BOB_TRACE_PADKEY=1 not set, no key reached the flight, or the run died)")
        return 2

    ev = []
    for l in pad:
        m = RX_SDL.search(l)
        if m:
            if m.group(1) == "down" and m.group(3) == "0":
                ev.append(("press", m.group(2)))
            continue
        m = RX_CANCEL.search(l)
        if m:
            ev.append(("cancel", int(m.group(1))))
            continue
        m = RX_LOCK.search(l)
        if m:
            ev.append(("lock", int(m.group(1)), int(m.group(3)), m.group(4), int(m.group(5))))
            continue
        m = RX_STATUS.search(l)
        if m:
            ev.append(("status", m.group(1)))
            continue
        if RX_NOVIEW.search(l):
            ev.append(("noview",))

    windows = []
    for e in ev:
        if e[0] == "press":
            windows.append([e[1], []])
        elif windows:
            windows[-1][1].append(e)

    fails = 0
    for k in keys:
        kv, kind = KEYVAL[k], KIND[k]
        ws = [w for w in windows if w[0] == k]
        if len(ws) < 2:
            print(f"{k}: FAIL pressed {len(ws)} time(s) as SDL saw it (need 2)")
            fails += 1
            continue
        a, b = ws[0][1], ws[1][1]
        lock = [e for e in a if e[0] == "lock" and e[1] == kv]
        locked = bool(lock) and lock[-1][2] == kind and lock[-1][3] not in ("(nil)", "0", "0x0") and lock[-1][4] == 0
        st_a = [e[1] for e in a if e[0] == "status"]
        st_b = [e[1] for e in b if e[0] == "status"]
        cancelled = any(e[0] == "cancel" and e[1] == kv for e in b)
        noview_a = any(e[0] == "noview" for e in a)
        noview_b = any(e[0] == "noview" for e in b)
        ok_status_a = bool(st_a) and st_a[-1].lower().startswith("padlock:")
        ok_status_b = bool(st_b) and st_b[-1].lower().startswith("padlock off")
        ok = locked and cancelled and not noview_a and not noview_b and ok_status_a and ok_status_b
        print(f"{k}: {'PASS' if ok else 'FAIL'}  press 1: {'locked' if locked else 'NOT locked'}"
              f"{' + View Not Available' if noview_a else ''}, status {st_a[-1]!r}" if st_a else
              f"{k}: {'PASS' if ok else 'FAIL'}  press 1: {'locked' if locked else 'NOT locked'}"
              f"{' + View Not Available' if noview_a else ''}, status (none)", end="")
        print(f" | press 2: {'let go' if cancelled else 'NOT let go'}{' + View Not Available' if noview_b else ''}, "
              f"status {st_b[-1]!r}" if st_b else f" | press 2: {'let go' if cancelled else 'NOT let go'}"
              f"{' + View Not Available' if noview_b else ''}, status (none)")
        if not ok:
            fails += 1
    print(f"RESULT: {'PASS' if not fails else 'FAIL'} ({len(keys) - fails}/{len(keys)} keys)")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
