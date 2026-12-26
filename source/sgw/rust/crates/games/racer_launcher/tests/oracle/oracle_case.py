# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, sys, types
case = json.load(open(sys.argv[1])); outp = sys.argv[2]; T = sys.argv[3]
NAT = os.environ.get("ORACLE_NATIVE")
os.environ["QT_QPA_PLATFORM"] = "offscreen"
for d in ("here", "bin", "home", "cfg"):
    os.makedirs(os.path.join(T, d), exist_ok=True)
os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
sys.path.insert(0, os.environ.get("JR_NATIVE_DIR", "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"))
from PyQt6.QtWidgets import QApplication, QMessageBox
from PyQt6.QtCore import QProcess, QSettings
app = QApplication([])
import juliaRacer as jr

W = case.get("world", {})
jr.HERE = os.path.join(T, "here")
if case.get("sysimage"): open(os.path.join(T, "here", "jlracer.so"), "w").close()
if case.get("julia") == "path":
    p = os.path.join(T, "bin", "julia"); open(p, "w").write("#!/bin/sh\n"); os.chmod(p, 0o755)
if case.get("julia") == "juliaup":
    os.makedirs(os.path.join(T, "home", ".juliaup", "bin")); open(os.path.join(T, "home", ".juliaup", "bin", "julia"), "w").close()
jr._radial_present = lambda: W.get("radial", True)
jr._crossply_present = lambda: W.get("crossply", True)
cars55 = [tuple(c) for c in W.get("cars55", [])]
jr.carset_mod = types.SimpleNamespace(present=lambda s: bool(W.get("has55")) and s == "55", cars=lambda s: cars55) if W.get("has55") else None
def _named(car=None):
    return [(s["name"], s["path"], s["base"]) for s in W.get("saved", []) if s.get("car") in (None, car) or car is None]
jr.named_setups = _named
jr.setup_tags = lambda p, n: (None, None)
jr.track_in_name = lambda n: None
jr.classic_tip = lambda p: ""
jr.classic_setup.find_classic_setups_all = lambda car, first=None: [(os.path.basename(c["path"]), c["path"], "mod", "watglen") for c in W.get("classic", []) if c.get("car") in (None, car)]
def _xp(car, tk):
    p = W.get("crossply_setup", {}).get(f"{car}|{tk}")
    return (p, "label") if p else (None, None)
jr.classic_setup.crossply_setup = _xp
jr.classic_import = lambda path, write=True, crossply=False: ((W.get("classic_import", {})[path], "n") if path in W.get("classic_import", {}) else None)
jr.preset_ai_pct = lambda k: W.get("ai_pct_preset", 60)
jr.JoyReader.start_reader = lambda self, *a, **k: None
jr.JoyReader.stop_reader = lambda self, *a, **k: None
jr.DriveTab._beacon_start = lambda self: None
jr.DriveTab._lobby_fetch = lambda self: False
jr.DriveTab._lan_addresses = staticmethod(lambda: [])
started = []; warned = []
QProcess.start = lambda self, prog, args=None: started.append((self, prog, args))
QMessageBox.warning = staticmethod(lambda *a, **k: warned.append(a[1:3]))

def conf_dict():
    s = QSettings("juliaRacer", "launcher"); s.sync()
    return {k: str(s.value(k)) for k in s.allKeys()}
s = QSettings("juliaRacer", "launcher")
for k, v in case.get("conf", {}).items(): s.setValue(k, v)
s.sync()
base = {"PATH": os.path.join(T, "bin") + ":/nonexistent", "HOME": os.path.join(T, "home"),
        "XDG_CONFIG_HOME": os.path.join(T, "cfg")}
base.update(case.get("extra_env", {}))
if "plan" in case: base["SGW_PLAN"] = case["plan"] if isinstance(case["plan"], str) else json.dumps(case["plan"])
os.environ.clear(); os.environ.update(base)

joy = jr.JoyReader()
d = jr.DriveTab(joy)
d.garage_file = lambda: W.get("garage_file")
saved_load = conf_dict()
def idx(combo, data):
    i = combo.findData(data); combo.setCurrentIndex(i if i >= 0 else combo.currentIndex())
OPS = {
 "track": lambda v: d.track.setCurrentIndex(v), "mode": lambda v: d.mode.setCurrentIndex(v),
 "laps": lambda v: d.laps.setValue(v), "ai": lambda v: d.ai.setValue(v), "ai_pct": lambda v: d.ai_pct.setValue(v),
 "qual": lambda v: d.qual.setChecked(v), "wet": lambda v: d.wet.setCurrentIndex(v),
 "ai_style": lambda v: idx(d.aistyle, v), "aggr": lambda v: d.aiaggr.setValue(v),
 "inclim": lambda v: d.inclim.setValue(v), "incmax": lambda v: d.incmax.setValue(v),
 "carset": lambda v: idx(d.carset, v), "player": lambda v: idx(d.playercar, v), "setup": lambda v: idx(d.carsetup, v),
 "gearbox": lambda v: d.gearbox.setCurrentIndex(v), "fuel": lambda v: d.fuel.setCurrentIndex(v), "tyre": lambda v: idx(d.tyre, v),
 "telemetry": lambda v: d.telemetry.setChecked(v), "mute": lambda v: d.mute.setChecked(v), "noffb": lambda v: d.noffb.setChecked(v),
 "drivelog": lambda v: d.drivelog.setChecked(v), "replay": lambda v: d.replay.setChecked(v), "d2": lambda v: d.d2.setChecked(v),
 "res": lambda v: d.gfx_res.setCurrentIndex(v), "full": lambda v: d.gfx_full.setChecked(v), "msaa": lambda v: d.gfx_msaa.setCurrentIndex(v),
 "segnames": lambda v: d.gfx_segnames.setChecked(v), "hud0": lambda v: d.gfx_hud["hud/delta"].setChecked(v),
 "hud1": lambda v: d.gfx_hud["hud/timing"].setChecked(v), "hud2": lambda v: d.gfx_hud["hud/trackmap"].setChecked(v),
 "spect": lambda v: d.gfx_spect.setChecked(v),
 "net_mode": lambda v: d.net_mode.setCurrentIndex(v), "net_host": lambda v: d.net_host.setText(v),
 "net_port": lambda v: d.net_port.setValue(v), "net_pw": lambda v: d.net_pw.setText(v),
}
for name, v in case.get("ops", []): OPS[name](v)
d.launch()
out = {"saved_load": saved_load, "refused": bool(warned), "native": [app.primaryScreen().size().width(), app.primaryScreen().size().height()]}
if started:
    pr, prog, args = started[0]
    e = pr.processEnvironment()
    out.update(env={k: e.value(k) for k in e.keys()}, program=prog, args=list(args), cwd=pr.workingDirectory(), saved=conf_dict())
else:
    out["saved"] = conf_dict()
txt = json.dumps(out).replace(T, "@T@")
open(outp, "w").write(txt)
os._exit(0)
