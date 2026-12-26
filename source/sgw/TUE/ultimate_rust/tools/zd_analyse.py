# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import json, sys, glob, statistics as st
tag = sys.argv[1]
T = []; poss = goals = turns = 0
for f in sorted(glob.glob(f"{sys.argv[2]}/zd_{tag}_*.json")):
    d = json.load(open(f)); T += d["throws"]; poss += d["poss"]; goals += d["goals"]; turns += d["turns"]
tm = 0.8
n = len(T)
back = [t for t in T if t["gain"] < 3]
fwd = [t for t in T if t["gain"] >= 5]
def open_(fw, k=0.0, blocked_ok=False):
    return bool(fw) and fw["margin"] >= tm + k and (blocked_ok or not fw["blocked"])
print(f"{tag}: throws {n}, possessions {poss}, goals {goals}, turnovers {turns}, throws/possession {n/max(poss,1):.1f}")
print(f"  swings/dumps (<3 m): {len(back)} ({100*len(back)/n:.0f}%), forward 5+ m: {len(fwd)} ({100*len(fwd)/n:.0f}%)")
for lab, key in (("at the throw", "fw_now"), ("this hold", "fw_hold")):
    a = sum(open_(t[key]) for t in back); b = sum(open_(t[key], 1.0) for t in back); c = sum(open_(t[key], 0, True) for t in back)
    print(f"  swings/dumps with a forward look open {lab}: {a} (wide open +1 s: {b}); counting shut/break lanes too: {c}")
sw = [t for t in T if t["swung"]]
print(f"  thrown just after a swing's catch: {len(sw)}; forward 5+: {sum(t['gain']>=5 for t in sw)}; back/flat with forward open: {sum(t['gain']<3 and open_(t['fw_now']) for t in sw)}")
sh = [t for t in back if t["fw_now"] and t["fw_now"]["margin"] >= tm and t["fw_now"]["blocked"]]
print(f"  of the back/flat throws, forward looks open by the race but 'blocked' (through/over a defender, lane shut): {len(sh)}")
roles = {}
for t in T: roles[t["role"]] = roles.get(t["role"], 0) + 1
print("  by receiver slot", roles)
kinds = {}
for t in fwd: kinds[t["kind"]] = kinds.get(t["kind"], 0) + 1
print("  forward throws' kinds", kinds)
ex = [t for t in back if open_(t["fw_now"])][:8]
for t in ex:
    f = t["fw_now"]
    print(f"   e.g. threw {t['role']} gain {t['gain']:.1f} margin {t['margin']:.2f} score {t['score']:.2f} swinging {t['swinging']} hold {t['hold']:.1f} stall {t['stall']:.1f}"
          f" | forward {f['role']} +{f['gain']:.1f} m margin {f['margin']:.2f} score {f['score']:.2f} kind '{f['kind']}'")
outs = {}
for t in T:
    o = t.get("out", "")
    if o.startswith("turn"):
        k = ("turn", t["role"], "fwd" if t["gain"] >= 5 else "back/flat", t["kind"])
    elif o == "goal":
        k = ("goal", t["role"], "", "")
    else:
        continue
    outs[k] = outs.get(k, 0) + 1
print("  how possessions ended (the last throw):")
for k, v in sorted(outs.items(), key=lambda x: -x[1])[:16]:
    print("   ", v, k)
tt = [t.get("out","")[5:] for t in T if t.get("out","").startswith("turn")]
import collections
print("  turnover notes:", collections.Counter(x.split(" ")[0] + " " + " ".join(x.split(" ")[1:3]) for x in tt).most_common(8))
