# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob, hashlib, json, os, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.join(HERE, "cruns"); shutil.rmtree(T, ignore_errors=True); os.makedirs(T)
os.environ["QT_QPA_PLATFORM"] = "offscreen"; os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
os.environ["JM_CLASSIC_SETUPS_ROOT"] = os.path.join(T, "gamesetups"); os.environ["JR_CLASSIC"] = os.path.join(T, "gamedata")
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
from PyQt6.QtWidgets import QApplication
app = QApplication([])
import juliaRacer as jr, classic_setup as cs, garage_tab as gt
SAMPLES = os.path.join(HERE, "setups_classic")
TRK = {"monza", "nurburg", "spa", "watglen", "zandvort"}
tree = []
samples = sorted(os.path.relpath(f, SAMPLES) for f in glob.glob(os.path.join(SAMPLES, "*", "*")))
n = 0
for rel in samples:
    d, f = rel.split("/", 1)
    if d not in TRK: continue
    n += 1
    tree.append([f"gamesetups/67x__Driver/setups/{d}/{f}", rel])
    if n % 3 == 0: tree.append([f"gamesetups/67__Driver/setups/{d}/{f}", rel])
    if n % 4 == 0: tree.append([f"gamesetups/old/dark__Driver/setups/{d}/{f}", rel])
    if n % 5 == 0: tree.append([f"gamesetups/zz__Driver/setups/setups/{d}/{f}", rel])
firstof = lambda ext, d: next((r for r in samples if r.startswith(d + "/") and r.endswith(ext)), None)
for dest, d, ext in [("julia_x.kj1", "nurburg", ".kj1"), ("dp2_t.kg1", "monza", ".kg1"), ("dark 67v1 z.ka1", "spa", ".ka1"), ("Julia_WW103_xp.kj1", "watglen", ".kj1"), ("julia_a.kn1", "spa", ".kn1")]:
    s = firstof(ext, d) or firstof(ext, "spa") or firstof(ext, "monza")
    if s: tree.append([f"gamesetups/67x__Driver/setups/{d}/{dest}", s])
for ext in (".kj1", ".kc1", ".ka1"):
    s = next(r for r in samples if r.endswith(ext)); tree.append([f"gamedata/setups/setupX67/SETUX67{ext.upper()}".replace(ext.upper(), "setux67" + ext), s])
for dest, rel in tree:
    p = os.path.join(T, dest); os.makedirs(os.path.dirname(p), exist_ok=True); shutil.copy(os.path.join(SAMPLES, rel), p)
os.makedirs(os.path.join(T, "gamesetups/67x__Driver/setups/monza"), exist_ok=True)
open(os.path.join(T, "gamesetups/67x__Driver/setups/monza/broken.kj1"), "wb").write(b"not a setup")
tree.append(["gamesetups/67x__Driver/setups/monza/broken.kj1", None])
root = os.path.join(T, "gamesetups"); norm = lambda x: x.replace(T, "@T@") if isinstance(x, str) else x
CARS = ["lotus", "eagle", "ferrari", "brabham", "cooper", "honda", "brm"]; TRACKS = ["zandvoort", "skidpad", "nurburgring", "watglen", "monza", "spa"]
out = {"tree": tree, "all": {}, "xp": {}, "import": []}
for car in CARS:
    for first in (None, "monza", "spa"):
        out["all"][f"{car}|{first}"] = [[s, norm(p), m, t] for s, p, m, t in cs.find_classic_setups_all(car, first=first, root=root)]
    for tr in TRACKS:
        r = cs.crossply_setup(car, tr, root); out["xp"][f"{car}|{tr}"] = [norm(r[0]), r[1]] if r[0] else None
paths = [p for s, p, m, t in cs.find_classic_setups_all("lotus", root=root)][:30] + [p for s, p, m, t in cs.find_classic_setups_all("honda", root=root)][:8]
paths.append(os.path.join(T, "gamesetups/67x__Driver/setups/watglen/Julia_WW103_xp.kj1")); paths.append(os.path.join(T, "gamesetups/67x__Driver/setups/monza/broken.kj1")); paths.append(os.path.join(T, "nonexistent.kj1"))
for p in paths:
    for xp in (False, True):
        for write in ((True, False) if p == paths[0] else (True,)):
            r = jr.classic_import(p, write=write, crossply=xp)
            out["import"].append([norm(p), xp, write, None if r is None else [norm(r[0]), r[1], r[2]]])
cd = os.path.join(T, "cfg", "juliaRacer", "garage", "classic")
out["files"] = {f: open(os.path.join(cd, f), "rb").read().decode("latin1") for f in sorted(os.listdir(cd))} if os.path.isdir(cd) else {}
out["md5"] = [[p, hashlib.md5(p.encode()).hexdigest()] for p in ("", "abc", "a" * 100)]
json.dump(out, open(os.path.join(HERE, "oracle_classic.json"), "w"))
print(len(tree), "files in the fake install;", sum(len(v) for v in out["all"].values()), "listed;", len(out["import"]), "imports;", len(out["files"]), "cache files")
