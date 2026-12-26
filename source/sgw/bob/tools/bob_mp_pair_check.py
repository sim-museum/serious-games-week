#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import collections, math, os, re, sys

out = sys.argv[1]
who = [w for w in ("host", "guest", "guest2") if os.path.exists(f"{out}/{w}.log")]
txt = {w: open(f"{out}/{w}.log", errors="replace").read() for w in who}
fail = 0
def say(k, v):
    global fail
    print(f"  {k:<48} {v}")
    if v.startswith("FAIL"): fail = 1
uids = {}
for w in who:
    t = txt[w]
    say(f"{w} enters 3-D", "PASS" if re.search(r"InThe3D ?= ?1", t) else "FAIL")
    m = re.search(r"=== CRASH.*", t)
    say(f"{w} survives", f"FAIL ({m.group(0)[:80]})" if m else "PASS")
    m = re.search(r"\[psq\] player aircraft uid=(\d+)|\[mpcamp\] 3D: my aircraft uid=(\d+)", t)
    uids[w] = (m.group(1) or m.group(2)) if m else None
    if "[agg]" in t:
        say(f"{w} comms-synced (csync=1)", "PASS" if "synched=1 csync=1" in t else "FAIL")
vals = [u for u in uids.values() if u]
say("every player in own aircraft", ("PASS" if len(vals) == len(who) and len(set(vals)) == len(vals) else "FAIL") + f" ({uids})")
D, own, dead = {}, {}, {}
for w in who:
    d = collections.defaultdict(dict)
    for l in txt[w].splitlines():
        m = re.match(r"\[mppos\] t=(\d+) frame=\d+ slot=(\d+)(\(me\))? uid=\S+ pos=\((-?\d+),(-?\d+),(-?\d+)\).*? dead=(\d+)", l)
        if m:
            d[int(m.group(2))][int(m.group(1))] = tuple(int(x) for x in m.group(4, 5, 6))
            dead[(w, int(m.group(2)), int(m.group(1)))] = int(m.group(7))
            if m.group(3): own[int(m.group(2))] = w
    D[w] = d
def path(ser, ts): return sum(math.dist(ser[a], ser[b]) for a, b in zip(ts, ts[1:])) / 100
worst = 0.0
for slot, owner in own.items():
    for viewer in who:
        if viewer == owner: continue
        ts = sorted(set(D[owner].get(slot, {})) & set(D[viewer].get(slot, {})))
        flips = {t for t in ts if dead.get((owner, slot, t)) != dead.get((owner, slot, t - 1), dead.get((owner, slot, t)))}
        skip = {t for t in ts if t in flips or t - 1 in flips}
        for t in ts:
            if t not in skip: worst = max(worst, math.dist(D[owner][slot][t], D[viewer][slot][t]) / 100)
        po, ps = path(D[owner][slot], ts), path(D[viewer][slot], ts)
        v = "SKIP" if po < 100 else ("PASS" if ps >= 0.5 * po else "FAIL")
        say(f"{viewer} sees {owner}'s aircraft move", f"{v} (own path {po:.0f} m, seen {ps:.0f} m over {len(ts)} s)")
if own:
    say("peers agree on every aircraft (<= 50 m)", f"{'PASS' if worst <= 50 else 'FAIL'} (worst {worst:.1f} m)")
for slot, owner in own.items():
    for viewer in who:
        if viewer == owner:
            continue
        both = [t for (w, sl, t) in dead if w == viewer and sl == slot and (owner, slot, t) in dead]
        stale = sum(1 for t in both if dead[(owner, slot, t)] == 0 and dead[(viewer, slot, t)] == 1)
        say(f"{viewer} has {owner}'s aircraft alive", f"{'PASS' if stale <= 5 else 'FAIL'} (removed {stale} s of {len(both)} s it flew)")
for viewer in who:
    tl = [l for l in txt[viewer].splitlines() if l.startswith("[threat] ")]
    if not tl:
        continue
    for owner, uid in uids.items():
        if owner == viewer or not uid:
            continue
        ok = bad = seen = 0
        for l in tl:
            m = re.search(r" %s/(?:ac|sag)/n\d+/(\d+)m/(\w+)" % uid, l)
            if not m:
                continue
            seen += 1
            if m.group(2) == "listed":
                ok += 1
            elif m.group(2) not in ("far", "dead"):
                bad += 1
        v = "FAIL (not in the trace)" if not seen else "FAIL" if bad else "PASS" if ok else "SKIP (never within 8 km)"
        say(f"{viewer}'s indicator shows {owner}", f"{v} (listed {ok}, missing {bad}, of {len(tl)} looks)")
print("  BOB-MP PAIR:", "PASS" if not fail else "FAIL")
sys.exit(fail)
