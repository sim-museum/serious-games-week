# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob, hashlib, json, os, struct, sys
from concurrent.futures import ProcessPoolExecutor
os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
D = "/home/user/sgw/SAT/jrpkg/userstate/drives/juliaracer"
sha = lambda b: hashlib.sha256(b).hexdigest()
def fl(v): return sha(struct.pack("<%dd" % len(v), *v))
def lapd(lp):
    chn = list(lp.ch)
    return dict(car=lp.car, driver=lp.driver, num=lp.num, t0=lp.t0, t1=lp.t1, time=lp.time, i0=lp.i0, i1=lp.i1, start=lp.start, reached=lp.reached, full=lp.full, clean=lp.clean,
                splits=list(lp.splits), n=len(lp.dist), chn=chn, dist=fl(lp.dist), ch=[fl(lp.ch[k]) for k in chn], xs=fl(lp.xs), zs=fl(lp.zs), ds=fl(lp.ds), label=lp.label())
def one(f):
    import analyser as an
    rep = an.Replay(os.path.join(D, f))
    out = dict(file=f, n=rep.n, ncar=rep.ncar, laplen=rep.laplen, race=bool(rep.race), restarts=sorted(rep.restarts), laps=[lapd(l) for l in rep.laps], unfinished=[lapd(l) for l in rep.unfinished], cars_hash=[])
    for c in rep.cars: out["cars_hash"].append([fl(c["x"]), fl(c["z"]), fl(c["heading"]), fl(c["glong"]), fl(c["glat"]), fl(c["dist"])])
    out["t"] = fl(rep.t)
    out["reports"] = {name: sha(fn(rep).encode()) for name, fn in an.REPORTS}
    pairs = []
    ls = rep.laps
    for a, b in zip(ls, ls[1:])[:0] if False else list(zip(ls, ls[1:]))[:6]:
        if a.car == b.car or True:
            pairs.append(dict(sector_a=an.sector_times(a, rep.laplen), sector_b=an.sector_times(b, rep.laplen), delta=fl(an.delta(a, b)) if len(a.ch["time"]) == len(b.ch["time"]) else None))
    out["pairs"] = pairs
    return out
if __name__ == "__main__":
    files = sorted(os.path.basename(f) for f in glob.glob(os.path.join(D, "*.jrt")))
    with ProcessPoolExecutor(6) as ex: res = list(ex.map(one, files))
    json.dump({"dir": "recordings", "files": res}, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "oracle_analyser.json"), "w"))
    print(len(res), "recordings;", sum(len(r["laps"]) for r in res), "timed laps;", sum(len(r["unfinished"]) for r in res), "unfinished")
