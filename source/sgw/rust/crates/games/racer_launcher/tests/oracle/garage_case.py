# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, sys, glob
case = json.load(open(sys.argv[1])); outp = sys.argv[2]; T = sys.argv[3]; ROOT = sys.argv[4]
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
for k, v in case.get("env", {}).items(): os.environ[k] = v
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
from PyQt6.QtWidgets import QApplication
app = QApplication([])
import garage as gm, garage_tab as gt, classic_setup as cs
def stub(K, P=None):
    rh = [140.0 - 0.8 * float(K["perch"][i]) + 0.05 * float(K["spring"][i]) for i in range(4)]
    return dict(cw=[200.0] * 4, rh=rh, shock=[50.0] * 4, shock_max=[100.0] * 4, camber=[float(x) for x in K["camber"]],
                cross=50.0, toe_front=float(K["toe_front"]), ok=True)
if not os.environ.get('ORACLE_STUB'): pass
else: gm.solve_static = stub
GD = gt.garage_dir()
def sub(s): return s.replace("@G@", GD)
for name, text in case.get("files", {}).items():
    open(os.path.join(GD, name), "w").write(sub(text))
choice = [("default", None, None)]
t = gt.GarageTab(lambda: choice[0])
t.get_track = lambda: case.get("track")
xp = [bool(case.get("crossply"))]
t.get_crossply = lambda: xp[0]
t.on_setups_changed = None
log = []
def norm(x): return x.replace(T, "@T@") if isinstance(x, str) else x
def path_of(name): return os.path.join(GD, name + ".toml") if name else None
for a in case.get("actions", []):
    op = a[0]
    if op == "choice":
        choice[0] = (a[1], path_of(a[2]), a[2]); t.load_session(keep_saved=a[3] if len(a) > 3 else True)
    elif op == "corner": t._set_corner(a[1], a[2], a[3])
    elif op == "scalar": t._set_scalar(a[1], a[2])
    elif op == "option": t._set_option(a[1], a[2])
    elif op == "gear": t._set_gear(a[1], a[2])
    elif op == "reset": t.reset()
    elif op == "save": log.append(["save", t.save_named(a[1], unique=a[2], car=a[3], track=a[4])])
    elif op == "import":
        log.append(["import", t.import_classic_file(os.path.join(ROOT, a[1]))]); log.append(["status", t.status.text()])
    elif op == "load": t.load_session(keep_saved=a[1])
    elif op == "launch": log.append(["launch", norm(t.garage_file_for_launch())])
    elif op == "use": t.use.setChecked(a[1])
    elif op == "car": t.set_car(a[1])
    elif op == "track": case["track"] = a[1]
    elif op == "crossply": xp[0] = a[1]
    elif op == "export":
        os.makedirs(os.path.join(T, "export"), exist_ok=True)
        fn = os.path.join(T, "export", a[1]); notes = t.export_classic_file(fn)
        log.append(["export", notes, open(fn, "rb").read().hex()])
    elif op == "modified": log.append(["modified", bool(t.is_modified())])
    elif op == "setups": log.append(["setups", [[n, norm(p), b] for n, p, b in gt.named_setups(*a[1:3])]])
    elif op == "tags": log.append(["tags", list(gt.setup_tags(path_of(a[1]), a[1]))])
    elif op == "track_in_name": log.append(["track_in_name", gt.track_in_name(a[1])])
files = {}
for f in sorted(glob.glob(os.path.join(GD, "*"))):
    files[os.path.basename(f)] = norm(open(f, "rb").read().decode("latin1"))
json.dump({"files": files, "log": json.loads(json.dumps(log, default=str).replace(T, "@T@"))}, open(outp, "w"))
os._exit(0)
