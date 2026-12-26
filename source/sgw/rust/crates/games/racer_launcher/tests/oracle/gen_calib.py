# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import inspect, json, math, os, random, re, shutil, sys, time, types
HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.join(HERE, "kruns"); shutil.rmtree(T, ignore_errors=True); os.makedirs(T)
os.environ["QT_QPA_PLATFORM"] = "offscreen"; os.environ["XDG_CONFIG_HOME"] = os.path.join(T, "cfg")
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
from PyQt6.QtWidgets import QApplication, QMessageBox
app = QApplication([])
import juliaRacer as jr
QMessageBox.information = staticmethod(lambda *a, **k: None); QMessageBox.warning = staticmethod(lambda *a, **k: None)
jr.time = types.SimpleNamespace(strftime=lambda f: "2026-12-01", monotonic=time.monotonic, time=time.time)
DM = re.search(r'"([a-z0-9 ]+)" in lab\.lower\(\)', inspect.getsource(jr.resolve)).group(1)
def neutral(s): return re.sub(r"\b[A-Z]\dD default", "default joystick profile", s.replace(DM, "@DM@"))

def conf_text(**kw):
    m = jr.JoyMap()
    for k, v in kw.get("map", {}).items(): setattr(m, k, v)
    p = os.path.join(T, "tmp.conf"); m.save(p, kw.get("meta")); return open(p).read()
BUILTIN = {"a.conf": "# built-in\nlabel Wheel Alpha\nmatch wheel alpha\nsteer.axis 1\nsteer.a -0.9\nsteer.b 0.9\nthrottle.axis 2\nthrottle.a 1.0\nthrottle.b -1.0\nbrake.axis 3\nbrake.a 1.0\nbrake.b -1.0\nclutch.axis 4\nclutch.a 1.0\nclutch.b -1.0\nup_btn 2\ndn_btn 1\nclutch_btn 0\ndeadzone 0.05\n",
           "b.conf": "label Stick Beta\nmatch stick beta\nsteer.axis 1\nthrottle.axis 2\nthrottle.a 0.0\nthrottle.b -1.0\nbrake.axis 2\nbrake.a 0.0\nbrake.b 1.0\nup_btn 1\ndn_btn 2\n",
           "c.conf": "label Test @DM@\nmatch @DM@\nsteer.axis 3\nsteer.a -0.5\nsteer.b 0.5\n",
           "notes.txt": "ignored\n"}
def wheel_map(**kw): return conf_text(map=dict(steer=jr.Ctrl(1, -0.8, 0.8), throttle=jr.Ctrl(2, 1.0, -1.0), brake=jr.Ctrl(3, 1.0, -0.5), clutch=jr.Ctrl(4, 1.0, -1.0), up_btn=2, dn_btn=1, wheel_half_deg=225.0, **kw.get("extra", {})), meta=kw.get("meta"))
cases = []
def case(name, files=None, ops=None, builtin=True):
    f = dict(files or {})
    if builtin: f.update({f"controller_profiles/{k}": v for k, v in BUILTIN.items()})
    cases.append(dict(name=name, files=f, ops=ops or []))

DEVS = ["", "Wheel Alpha 1", "Stick Beta Pro", "Unknown Pad", "Wheel Alpha 2", "My Mystery"]
R = [["resolve", d] for d in DEVS]
case("res_no_conf", ops=R)
case("res_no_conf_no_builtin", ops=R, builtin=False)
case("res_mode_profile", {"joystick.conf": conf_text(map=dict(up_btn=5), meta={"mode": "profile", "label": "Wheel Alpha"})}, R)
case("res_mode_profile_nolabel", {"joystick.conf": conf_text(meta={"mode": "profile"})}, R)
case("res_autodetect_device", {"joystick.conf": wheel_map(meta={"mode": "autodetect", "device": "Wheel Alpha 1"})}, R)
case("res_autodetect_nodevice", {"joystick.conf": wheel_map(meta={"mode": "autodetect"})}, R)
case("res_autodetect_with_device_file", {"joystick.conf": wheel_map(meta={"mode": "autodetect", "device": "Wheel Alpha 1"}),
                                         "joystick_profiles/Pad_Beta.conf": conf_text(map=dict(up_btn=7), meta={"device": "Pad Beta", "label": "Pad Beta 2026-01-01"})}, R + [["resolve", "Pad Beta"]])
case("res_legacy_unowned", {"joystick.conf": wheel_map()}, R)
case("res_legacy_owned", {"joystick.conf": wheel_map(), "joystick_profiles/Wheel_Alpha_1.conf": wheel_map(meta={"device": "Wheel Alpha 1"})}, R)
case("res_legacy_owner_other", {"joystick.conf": wheel_map(), "joystick_profiles/Pad_Beta.conf": wheel_map(meta={"device": "Pad Beta"})}, R + [["resolve", "Pad Beta"]])
case("res_device_files_only", {"joystick_profiles/Wheel_Alpha_1.conf": conf_text(map=dict(up_btn=9))}, R)
case("res_default_label", ops=R, builtin=True)
case("res_numeric_label_quirk", {"joystick.conf": conf_text(meta={"mode": "profile", "label": "123"})}, R[:2])
case("res_garbage_lines", {"joystick.conf": "# x\nmode autodetect\ndevice Wheel Alpha 1\nsteer.axis 2.5\nsteer.a abc\nsteer.b 0.7 extra\nup_btn 3.5\nup_btn 4.5\ndeadzone 1e-1\nlonely\n"}, R)
case("res_unicode_device", {"joystick_profiles/Pad__.conf": conf_text(map=dict(up_btn=6))}, [["resolve", "Pad éè"], ["resolve", "Pad  "]])
case("saved_profiles_list", {"joystick_profiles/Pad_Beta.conf": conf_text(meta={"device": "Pad Beta"}), "joystick_profiles/x_y.conf": conf_text(), "joystick_profiles/z.conf": conf_text(meta={"label": "Zed"})}, [["profiles"]])

def noise(r, v, a=0.003): return v + r.uniform(-a, a)
class Dev:
    def __init__(s, name, rest, press, wheel=0, nbtn=12, seed=1, jit=0.003):
        s.name, s.rest, s.press, s.wheel, s.nbtn, s.r, s.jit = name, rest, press, wheel, nbtn, random.Random(seed), jit
    def fr(s, axes_override=None, btns=()):
        ax = [noise(s.r, v, s.jit) for v in s.rest]
        for i, v in (axes_override or {}).items(): ax[i] = noise(s.r, v, s.jit)
        return ["joy", True, s.name, [round(a, 5) for a in ax], [1 if i + 1 in btns else 0 for i in range(s.nbtn)]]
    def hold(s, n, ov=None, btns=()): return [s.fr(ov, btns) for _ in range(n)]
    def ramp(s, i, a, b, n, extra=None, btns=()):
        out = []
        for k in range(n):
            ov = dict(extra or {}); ov[i] = a + (b - a) * (k + 1) / n; out.append(s.fr(ov, btns))
        return out
    def there_and_back(s, i, to, n=10): return s.ramp(i, s.rest[i], to, n) + s.ramp(i, to, s.rest[i], n)

def wizard(d, order=("throttle", "brake", "clutch"), axes=None, quarter=0.3, clutch="axis", btn_seq=(("up", 2), ("dn", 1), ("fs", 5), ("map", 6), ("aidrive", 7), ("pause", 8)),
           skips=(), sweep_wheel=True, sweep_pedals=True, weak=None, hold_btn=None, stop_after=None, wheel_sweep_left=-0.9, wheel_sweep_right=0.6, noclutch=False):
    ops = []; A = axes or {"wheel": d.wheel, "throttle": 1, "brake": 3, "clutch": 2}
    ops += d.hold(3)
    ops.append(["start"]); ops += d.hold(6); ops.append(["capture"])
    if sweep_wheel:
        ops += d.ramp(A["wheel"], d.rest[A["wheel"]], wheel_sweep_left, 12); ops += d.ramp(A["wheel"], wheel_sweep_left, wheel_sweep_right, 16); ops += d.ramp(A["wheel"], wheel_sweep_right, d.rest[A["wheel"]], 8)
    if sweep_pedals:
        for k in ("throttle", "brake", "clutch"):
            if k in A: ops += d.there_and_back(A[k], d.press[A[k]] if weak is None or k != weak else d.rest[A[k]] + (d.press[A[k]] - d.rest[A[k]]) * 0.12, 8)
    ops += d.hold(3); ops.append(["capture"])
    if stop_after == "sweep": return ops
    ops += d.hold(25); ops += d.ramp(A["wheel"], d.rest[A["wheel"]], -quarter, 8); ops += d.hold(2, {A["wheel"]: -quarter})
    if stop_after == "steer": return ops
    ops += d.hold(3, {A["wheel"]: -quarter}); ops.append(["capture"]) if "wheel90" not in skips else ops.append(["skip"])
    for k in order:
        if stop_after == k: return ops
        ops += d.hold(25)
        if k == "clutch" and (clutch != "axis" or noclutch):
            if noclutch: ops.append(["clutch_skip"]); continue
            ops.append(["clutch_btn"]); ops += d.hold(3); ops += d.hold(3, btns=(3,)); ops += d.hold(3); continue
        if k in A: ops += d.ramp(A[k], d.rest[A[k]], d.press[A[k]], 8); ops += d.hold(3, {A[k]: d.press[A[k]]}); ops += d.ramp(A[k], d.press[A[k]], d.rest[A[k]], 8)
    for step, b in btn_seq:
        if stop_after == step: return ops
        if step in skips: ops.append(["skip"]); continue
        ops += d.hold(2, btns=(hold_btn,) if hold_btn else ()); ops += d.hold(3, btns=tuple(x for x in (b, hold_btn) if x)); ops += d.hold(2, btns=(hold_btn,) if hold_btn else ())
    return ops
tx = lambda seed=1, j=0.003: Dev("Test Wheel One", [0.0, 1.0, 1.0, 1.0], [None, -1.0, -1.0, -0.2], wheel=0, seed=seed, jit=j)
stick = lambda seed=2: Dev("Test Stick Two", [0.0, 0.0, 0.0, 1.0], [None, -1.0, 1.0, -1.0], wheel=0, seed=seed)
for i, seed in enumerate((1, 2, 3)):
    d = tx(seed); case(f"wiz_wheel_full_{i}", ops=wizard(d) + [["save"], ["resolve", "Test Wheel One"], ["resolve", "Other"], ["resolve", ""]])
d = tx(4); case("wiz_wheel_noclutch", ops=wizard(d, noclutch=True) + [["save"]])
d = tx(5); case("wiz_wheel_clutch_button", ops=wizard(d, clutch="button") + [["save"]])
d = tx(6); case("wiz_wheel_skips", ops=wizard(d, skips=("wheel90", "fs", "map", "aidrive", "pause")) + [["save"]])
d = tx(7); case("wiz_wheel_held_button", ops=wizard(d, hold_btn=9) + [["save"]])
d = tx(8); case("wiz_weak_brake", ops=wizard(d, weak="brake", stop_after="brake") + [["capture"]])
d = tx(9); case("wiz_wheel_hard_jitter", ops=wizard(d) + [["save"]]); cases[-1]["ops"] = wizard(tx(9, 0.02)) + [["save"]]
d = tx(10); case("wiz_wheel_asym_sweep", ops=wizard(d, wheel_sweep_left=-1.0, wheel_sweep_right=0.35) + [["save"]])
d = tx(11); case("wiz_wheel_stop_at_sweep_nothing_moved", ops=wizard(d, sweep_wheel=False, sweep_pedals=False, stop_after="sweep") + [["capture"]])
d = tx(12); case("wiz_wheel_pedal_order_swap", ops=wizard(d, order=("brake", "throttle", "clutch")) + [["save"]])
d = tx(13); case("wiz_wheel_wheel90_not_turned", ops=wizard(d, quarter=0.3, stop_after="wheel90")[:] + [["capture"]])
def stick_run(seed):
    d = stick(seed); ops = d.hold(3) + [["start"]] + d.hold(6) + [["capture"]]
    ops += d.ramp(0, 0, -0.8, 10) + d.ramp(0, -0.8, 0.8, 14) + d.ramp(0, 0.8, 0, 6)
    ops += d.ramp(1, 0, -1.0, 8) + d.ramp(1, -1.0, 1.0, 14) + d.ramp(1, 1.0, 0, 8)
    ops += d.ramp(3, 1.0, -1.0, 10) + d.ramp(3, -1.0, 1.0, 10)
    ops += d.hold(2) + [["capture"]] + d.hold(25) + d.ramp(0, 0, -0.5, 6) + d.hold(2, {0: -0.5}) + [["skip"]]
    ops += d.hold(25) + d.ramp(1, 0, -1.0, 8) + d.hold(3, {1: -1.0}) + d.ramp(1, -1.0, 0, 8)
    ops += d.hold(25) + d.ramp(1, 0, 1.0, 8) + d.hold(3, {1: 1.0}) + d.ramp(1, 1.0, 0, 8)
    ops += d.hold(25) + d.ramp(3, 1.0, -1.0, 8) + d.hold(3, {3: -1.0}) + d.ramp(3, -1.0, 1.0, 8)
    for b in (2, 1, 4, 5, 6, 3): ops += d.hold(2) + d.hold(3, btns=(b,)) + d.hold(2)
    return ops + [["save"]]
case("wiz_stick_0", ops=stick_run(14)); case("wiz_stick_1", ops=stick_run(15))
d = tx(20)
case("sw_autodetect_fresh", ops=[["autodetect"], ["resolve", ""]])
case("sw_autodetect_from_legacy", {"joystick.conf": wheel_map()}, [["autodetect"], ["resolve", ""], ["resolve", "Wheel Alpha 1"]])
case("sw_autodetect_from_device", {"joystick.conf": wheel_map(meta={"mode": "autodetect", "device": "Wheel Alpha 1"})}, [["autodetect"], ["resolve", "Pad"]])
case("sw_autodetect_from_profile_mode", {"joystick.conf": wheel_map(meta={"mode": "profile", "label": "Wheel Alpha"})}, [["autodetect"]])
case("sw_use_profile", ops=[["profiles"], ["profile", 0], ["resolve", "Anything"], ["profile", 1], ["profile", 7], ["profile", 2]])
case("sw_use_profile_device_cal", {"joystick_profiles/Pad_Beta.conf": conf_text(map=dict(up_btn=7), meta={"device": "Pad Beta"})}, [["profiles"], ["profile", 3], ["autodetect"]])
case("dev_appears_idle", {"joystick.conf": wheel_map(meta={"mode": "autodetect", "device": "Test Wheel One"})}, [tx(1).fr(), tx(1).fr(), ["joy", False, "", [], []], ["joy", True, "Other Dev", [0.0, 0.0], [0, 0]]])
case("wizard_without_device", ops=[["start"], ["joy", False, "", [], []], ["start"]])

def run_case(c):
    d = os.path.join(T, c["name"]); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    for rel, txt in c["files"].items():
        p = os.path.join(d, rel); os.makedirs(os.path.dirname(p), exist_ok=True); open(p, "w").write(txt.replace("@DM@", DM))
    jr.HERE = d; jr.CONF = os.path.join(d, "joystick.conf"); jr.PROFILE_DIR = os.path.join(d, "joystick_profiles"); jr.BUILTIN_DIR = os.path.join(d, "controller_profiles")
    joy = jr.JoyReader(); t = jr.CalibrateTab(joy, lambda: None); states = []; extra = []
    def snap(): states.append([t.step, neutral(t.capl.text()).replace(d, '@T@'), neutral(t.usingl.text()).replace(d, '@T@')])
    for op in c["ops"]:
        o = op[0]
        if o == "joy":
            joy.present, joy.name, joy.axes, joy.buttons = op[1], op[2], list(op[3]), list(op[4]); t.refresh()
        elif o == "start": t.start_wizard()
        elif o == "capture": t.capture()
        elif o == "skip": t.skip()
        elif o == "clutch_btn": t.clutch_use_button()
        elif o == "clutch_skip": t.clutch_skip()
        elif o == "save": t.save()
        elif o == "autodetect": t.set_autodetect()
        elif o == "profile": t.profile.setCurrentIndex(op[1]); t.use_profile()
        elif o == "profiles": extra.append(["profiles", [[neutral(l), neutral(p.replace(d, "@T@"))] for l, p in jr.saved_profiles()]])
        elif o == "resolve":
            m, src = jr.resolve(jr.CONF, op[1]); extra.append(["resolve", op[1], neutral(src), jr.JoyMap.__dict__ and [[m.steer.axis, m.steer.a, m.steer.b], [m.throttle.axis, m.throttle.a, m.throttle.b], [m.brake.axis, m.brake.a, m.brake.b], [m.clutch.axis, m.clutch.a, m.clutch.b], m.up_btn, m.dn_btn, m.clutch_btn, m.fullscreen_btn, m.map_btn, m.aidrive_btn, m.pause_btn, m.deadzone, m.wheel_half_deg]])
        snap()
    files = {}
    for dp, dn, fn in os.walk(d):
        for f in fn:
            rel = os.path.relpath(os.path.join(dp, f), d)
            if rel.startswith("controller_profiles") or rel == "joystick_wizard_trace.jsonl": continue
            files[rel] = neutral(open(os.path.join(dp, f), "rb").read().decode("utf-8"))
    return dict(case=c, expected=dict(states=states, extra=extra, files=files))
out = [run_case(c) for c in cases]
json.dump({"cases": out}, open(os.path.join(HERE, "oracle_calib.json"), "w"))
print(len(out), "cases;", sum(len(o["case"]["ops"]) for o in out), "ops")
