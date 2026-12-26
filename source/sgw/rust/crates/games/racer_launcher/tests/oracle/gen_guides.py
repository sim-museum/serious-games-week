# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import hashlib, json, os, random, sys
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
import trackguide as tg
sha = lambda s: hashlib.sha256(s.encode()).hexdigest()
class Lap:
    def __init__(self, laplen, seed, dm=10.0):
        r = random.Random(seed); n = int(laplen / dm) + 1
        self.dist = [i * dm for i in range(n)]
        v = 150.0; kmh = []; t = [0.0]
        for i in range(n):
            v = min(260.0, max(60.0, v + r.uniform(-9, 9))); kmh.append(v)
            if i: t.append(t[-1] + dm / (v / 3.6))
        self.ch = {"kmh": kmh, "time": t}
LAPLEN = {"nurburgring": 22835.0, "watglen": 5430.0, "monza": 5750.0, "spa": 6950.0, "zandvoort": 4260.0}
out = {}
for track in tg.LOR:
    lor, fs = tg.guide_paths(track)
    text = tg.pdf_text(lor); fst = tg.fs_text(track)
    secs_ = tg.current_sections(track, LAPLEN[track])
    names = [b for a, b in secs_]
    ent = tg.parse_lor(text, names, track)
    res = {"sections": secs_, "names": names, "guide_lap": tg.guide_lap(text), "replay": __import__("re").search(r"replay is (\d+:\d+\.\d+)", text) and __import__("re").search(r"replay is (\d+:\d+\.\d+)", text).group(1),
           "fs_sha": sha(fst) if fst else None, "text_sha": sha(text), "entries": [], "placed": []}
    for e in ent: res["entries"].append({k: (sha(v) if k == "advice" else v) for k, v in e.items()})
    for seed in (1, 2):
        lap = Lap(LAPLEN[track], seed)
        import copy
        pl = tg.place(copy.deepcopy(ent), lap, secs_, LAPLEN[track], tg.guide_lap(text) if seed != 2 else None)
        rows = tg.compare(pl, lap)
        res["placed"].append({"seed": seed, "time": lap.ch["time"], "kmh": lap.ch["kmh"], "dm": 10.0, "use_guide_lap": seed != 2, "rows": [{k: (sha(v) if k == "advice" else v) for k, v in r.items()} for r in rows]})
    out[track] = res
json.dump(out, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "oracle_guides.json"), "w"))
print({t: len(r["entries"]) for t, r in out.items()})
