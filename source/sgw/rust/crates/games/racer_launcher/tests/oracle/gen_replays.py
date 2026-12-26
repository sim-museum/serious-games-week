# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, shutil, sys, time, types
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.join(HERE, "rruns"); shutil.rmtree(T, ignore_errors=True); os.makedirs(T)
os.environ["QT_QPA_PLATFORM"] = "offscreen"; os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
from PyQt6.QtWidgets import QApplication
from PyQt6.QtCore import QProcess, QSettings
app = QApplication([])
import juliaRacer as jr
jr.JoyReader.stop_reader = lambda self, *a, **k: None
started = []
QProcess.start = lambda self, prog, args=None: started.append((self, prog, args))
BASE = 1_700_000_000
def rec(track, n, stamp): return f"replay_{track} {n}ai {stamp}.jmr"
FILES = [rec("watglen", 5, "2026-10-05 08-54-36"), rec("monza", 0, "2026-10-06 19-01-02"), rec("nurburgring", 6, "2026-11-30 07-30-00"), rec("spa", 1, "2026-11-30 21-15-59"),
         rec("zandvoort", 3, "2026-12-01 09-00-00"), rec("skidpad", 0, "2026-12-01 09-10-00"), rec("laguna", 2, "2026-12-01 10-00-00"), "odd name.jmr", "replay_monza 2ai.jmr", "notes.txt", "x.jmr.bak"]
cases = []
def case(name, files, ops, conf=None, env=None, sysimg=False): cases.append(dict(name=name, files=files, ops=ops, conf=conf or {}, extra_env=env or {}, sysimg=sysimg))
def spec(names, jrt=()): return [[n, BASE + 100 * i, n[:-4] + ".jrt" in jrt] for i, n in enumerate(names)]
case("empty", [], [["refresh"], ["watch"], ["select", 0]])
case("list_and_labels", spec(FILES), [["refresh"]])
case("select_and_analyse", spec(FILES, jrt=[FILES[2][:-4] + ".jrt", FILES[4][:-4] + ".jrt"]), [["select", 0], ["select", 2], ["select", 4], ["select", 99]])
for i in range(len(FILES) - 2):
    case(f"watch_{i}", spec(FILES), [["select", i], ["watch"], ["done"]])
case("watch_sysimage_and_hud", spec(FILES), [["select", 4], ["watch"]], conf={"hud/segnames": "false", "hud/delta": "false", "hud/timing": "false", "hud/trackmap": "false", "scene/spectators": "true"}, sysimg=True)
case("watch_timing_preset", spec(FILES), [["select", 4], ["watch"]], env={"JM_TIMING": "0", "TRACK": "x"})
case("watch_bad_name", spec(FILES), [["select", 6], ["watch"], ["select", 7], ["watch"]])
case("watch_twice", spec(FILES), [["select", 4], ["watch"], ["done"], ["watch"]])
case("progress_milestones", spec(FILES), [["select", 4], ["watch"], ["out", "loading Classic data\n", 5], ["out", "[texcache] first run on this track: preparing textures, 12 of 90\n", 65], ["out", "extracting geometry... loading textures", 130],
                                           ["out", "placed 1200 objects", 190], ["out", "loading textures again", 200], ["out", "AI car models begin\nphysics build\nREPLAY: ready", 250], ["out", "", 260], ["done"]])
case("show_latest", spec(FILES), [["latest", None], ["latest", BASE + 1000.0], ["latest", BASE + 99999.0], ["select", 3], ["refresh"]])
case("show_latest_empty", [], [["latest", None]])
STEPS = [("zero", None), ("garbage", "abc"), ("1.0", 1.0), ("1.2", 1.2), ("2.4", 2.4), ("0.1", 0.1), ("9", 9)]
for nm, start in STEPS:
    case(f"textsize_{nm}", [], [["scale"], ["step", 1], ["step", 1], ["step", -1], ["step", 0], ["step", -1], ["step", -1], ["step", -1], ["step", -1], ["step", -1], ["step", 1]] + [["step", -1]] * 3, conf={} if start is None else {"ui/text_scale": start})
case("textsize_top", [], [["step", 1]] * 10, conf={"ui/text_scale": 2.0})

def run(c):
    d = os.path.join(T, c["name"]); rd = os.path.join(d, "rec"); shutil.rmtree(d, ignore_errors=True); os.makedirs(rd)
    os.makedirs(os.path.join(d, "cfg", "juliaRacer"), exist_ok=True)
    for f, mt, jrt in c["files"]:
        p = os.path.join(rd, f); open(p, "w").write("x"); os.utime(p, (mt, mt))
        if jrt: open(os.path.join(rd, f[:-4] + ".jrt"), "w").write("x")
    for k in ("cfg",): pass
    s = QSettings("juliaRacer", "launcher"); s.clear()
    for k, v in c["conf"].items(): s.setValue(k, v)
    s.sync()
    jr.HERE = d
    if c["sysimg"]: open(os.path.join(d, "jlracer.so"), "w").close()
    base = {"PATH": d + "/bin:/nonexistent", "HOME": d + "/home"}; base.update(c["extra_env"]); os.environ.clear(); os.environ.update(base); os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
    t = jr.ReplayTab(jr.JoyReader()); t.dir = rd; t.refresh(); states = []; started.clear(); tmono = [time.monotonic()]
    class Proc:
        def __init__(s, txt): s.txt = txt
        def readAllStandardOutput(s): return s.txt.encode()
    norm = lambda x: x.replace(d, "@T@").replace(T, "@R@") if isinstance(x, str) else x
    def snap():
        st = [[t.combo.itemText(i), t.combo.itemData(i)] for i in range(t.combo.count())], t.combo.currentIndex(), t.latest_l.text(), t.analyse_b.isEnabled(), t.analyse_b.toolTip(), \
             [t.progress.value(), t.progress.format(), not t.progress.isHidden()], norm(t.log.toPlainText()), t.watch_b.isEnabled(), t.stop_b.isEnabled()
        s = list(st)
        if started:
            pr, prog, args = started[-1]; e = pr.processEnvironment()
            s.append([norm(prog), [norm(a) for a in args], norm(pr.workingDirectory()), {k: norm(e.value(k)) for k in e.keys()}])
        states.append(s)
    for op in c["ops"]:
        o = op[0]
        if o == "refresh": t.refresh()
        elif o == "select": t.combo.setCurrentIndex(op[1]) if op[1] < t.combo.count() else None
        elif o == "watch": t.watch()
        elif o == "done": t._done(); t.proc = None
        elif o == "out":
            t._t0 = time.monotonic() - op[2]; real = t.proc; t.proc = Proc(op[1]); t._log(); t.proc = real
        elif o == "latest": t.show_latest(op[1])
        elif o == "scale": states.append(["scale", jr.text_scale()]); continue
        elif o == "step": k = jr.step_text_scale(app, op[1]); states.append(["step", k, str(QSettings("juliaRacer", "launcher").value("ui/text_scale"))]); continue
        snap()
    return dict(case=c, expected=dict(states=states))
out = [run(c) for c in cases]
json.dump({"cases": out}, open(os.path.join(HERE, "oracle_replays.json"), "w"))
print(len(out), "cases")
