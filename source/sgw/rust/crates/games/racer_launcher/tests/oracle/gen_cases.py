# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, subprocess, sys, itertools, shutil
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
CARS = ["lotus", "eagle", "ferrari", "brabham", "cooper", "honda", "brm"]
TRK = ["zandvoort", "skidpad", "nurburgring", "watglen", "monza", "spa"]
XP = {f"{c}|{t}": f"/cs/{c}_{t}.set" for c in CARS for t in TRK}
IMP = {p: f"/gar/{os.path.basename(p)}.toml" for p in XP.values()}
IMP["/cl/wg.set"] = "/gar/wg.toml"; IMP["/cl/spa.set"] = "/gar/spa.toml"
WXP = {"crossply_setup": XP, "classic_import": IMP, "garage_file": "/gar/working.toml",
       "classic": [{"path": "/cl/wg.set"}, {"path": "/cl/spa.set", "car": "eagle"}],
       "saved": [{"name": "Mine", "path": "/sv/mine.toml", "base": "default"}, {"name": "Loose", "path": "/sv/loose.toml", "base": "ww103", "car": "lotus"}]}
W55 = dict(WXP, has55=True, cars55=[["Lancia D50", "55a"], ["Maserati 250F", "55b"], ["Mercedes W196", "55c"], ["Vanwall", "55d"],
                                    ["Ferrari 555", "55e"], ["Gordini", "55f"], ["Connaught", "55g"], ["Cooper T40", "55h"]])
C = []
def case(name, **kw): kw["name"] = name; C.append(kw)
case("defaults")
for t in range(6):
    for m in (0, 1): case(f"track{t}_mode{m}", ops=[["track", t], ["mode", m]])
case("race_on_skidpad_saved", conf={"session/track": 1, "session/mode": 1})
case("race_ai0_bumps_to_full", ops=[["ai", 0], ["mode", 1]])
case("practice_skidpad_ai", ops=[["track", 1], ["ai", 4]])
case("laps_ai_pct", ops=[["mode", 1], ["laps", 12], ["ai", 3], ["ai_pct", 87]])
case("ai_pct_then_track_resets", ops=[["ai_pct", 99], ["track", 4]], world={"ai_pct_preset": 71})
case("qual_race", ops=[["mode", 1], ["qual", True]])
case("qual_practice_hidden", conf={"session/qual": "true"})
case("wet", ops=[["wet", 1]])
case("wet_no_radial", ops=[["wet", 1]], world={"radial": False})
case("wet_skidpad", ops=[["track", 1], ["wet", 1]])
case("saved_wetness_6", conf={"session/wetness": "6"})
case("racecraft", ops=[["ai_style", "racecraft"], ["aggr", 0.35]])
case("racecraft_saved", conf={"session/ai_style": "racecraft", "session/ai_aggression": "0.7"})
case("line_with_aggr", ops=[["aggr", 0.9]])
case("incidents", ops=[["inclim", 0], ["incmax", 120]])
case("manual_fullfuel", ops=[["gearbox", 1], ["fuel", 1]])
for c in CARS: case(f"player_{c}", ops=[["player", c]])
case("ai_v1_five_becomes_six", conf={"session/ai": 5, "session/ai_v": "1"})
case("ai_v2_five_kept", conf={"session/ai": 5, "session/ai_v": "2"})
case("ai_saved_9_clamped", conf={"session/ai": 9, "session/ai_v": "2"})
case("tyre_crossply", ops=[["tyre", "crossply"]], world=WXP)
case("tyre_crossply_each_track", ops=[["tyre", "crossply"], ["track", 3]], world=WXP)
case("tyre_crossply_track_then_car", ops=[["tyre", "crossply"], ["track", 4], ["player", "ferrari"]], world=WXP)
case("tyre_crossply_saved", conf={"car/tyre": "crossply"}, world=WXP)
case("tyre_back_to_radial", ops=[["tyre", "crossply"], ["tyre", "radial"]], world=WXP)
case("crossply_only_tree", world=dict(WXP, radial=False))
case("crossply_no_data", ops=[["tyre", "crossply"]], world={"crossply": False})
case("setup_ww103", ops=[["setup", "ww103"]], world=WXP)
case("setup_ww103_other_car", ops=[["player", "eagle"], ["setup", "ww103"]], world=WXP)
case("setup_saved", ops=[["setup", "saved:Mine"]], world=WXP)
case("setup_saved_ww103_base", ops=[["setup", "saved:Loose"]], world=WXP)
case("setup_classic", ops=[["setup", "classic:/cl/wg.set"]], world=WXP)
case("setup_classic_other_car_dropped", conf={"car/setup_choice": "classic:/cl/spa.set"}, world=WXP)
case("setup_saved_choice_loaded", conf={"car/setup_choice": "ww103", "car/setup": 1}, world=WXP)
case("setup_unknown_saved_choice", conf={"car/setup_choice": "saved:Gone"}, world=WXP)
case("setup_xp_with_ww103", ops=[["setup", "ww103"], ["tyre", "crossply"]], world=WXP)
case("garage_file", world=dict(garage_file="/gar/working.toml"))
case("carset55", ops=[["carset", "55"]], world=W55)
case("carset55_saved", conf={"car/set": "55", "session/ai55": 5, "car/player55": "55c"}, world=W55)
case("carset55_ai_then_back", ops=[["carset", "55"], ["ai", 7], ["carset", "67"]], world=W55)
case("carset55_race", ops=[["carset", "55"], ["ai", 0], ["mode", 1]], world=W55)
case("carset55_radial", ops=[["carset", "55"], ["tyre", "radial"]], world=W55)
case("carset55_no_mod", ops=[["carset", "55"]], conf={"car/set": "55"})
case("carset55_player", ops=[["carset", "55"], ["player", "55d"], ["track", 3]], world=W55)
case("prefs_off", ops=[["drivelog", False], ["replay", False]])
case("prefs_on", ops=[["mute", True], ["noffb", True], ["d2", True], ["telemetry", True]])
for i, o in enumerate([[["res", 1], ["msaa", 2]], [["full", False], ["res", 4]], [["msaa", 3], ["segnames", False]],
                       [["hud0", False], ["hud1", False], ["hud2", False]], [["spect", True]], [["res", 5]]]):
    case(f"gfx_{i}", ops=o)
case("gfx_saved", conf={"gfx/res": "1920x1080", "gfx/full": "false", "gfx/msaa": "4", "hud/segnames": "false", "hud/delta": "false", "scene/spectators": "true"})
case("gfx_saved_unknown", conf={"gfx/res": "640x480", "gfx/msaa": "16"})
case("net_host", ops=[["net_mode", 1], ["net_port", 47800]])
case("net_host_pw", ops=[["net_mode", 1], ["net_pw", "  pit  "]])
case("net_join", ops=[["net_mode", 2], ["net_host", " 192.168.1.20 "], ["net_pw", "box"]])
case("net_join_empty_host", ops=[["net_mode", 2]])
case("net_join_spaces_host", ops=[["net_mode", 2], ["net_host", "   "]])
case("net_saved_join", conf={"net/mode": 2, "net/host": "10.0.0.5", "net/port": 47710})
case("net_port_clamped", ops=[["net_mode", 1], ["net_port", 80]])
case("net_port_saved_garbage", conf={"net/port": 99999})
def seat(i, k, n=""): return {"index": i, "kind": k, "device": "", "screen": 0, "name": n}
case("plan_host", plan={"game": "juliaracer", "mode": "host", "port": 47720, "password": "pit", "name": "Ann", "address": "",
                        "seats": [seat(0, "here", "Ann"), seat(1, "net"), seat(2, "net"), seat(3, "ai")]})
case("plan_host_one_human", plan={"game": "juliaracer", "mode": "host", "name": "Bo", "seats": [seat(0, "here")]})
case("plan_host_no_port", plan={"mode": "host", "seats": []})
case("plan_host_then_race", ops=[["mode", 1], ["track", 3], ["laps", 5]], plan={"game": "juliaracer", "mode": "host", "port": 47730, "name": "Cy", "seats": [seat(0, "here"), seat(1, "net")]})
case("plan_join_addr_port", plan={"game": "juliaracer", "mode": "join", "address": "192.168.1.9:47750", "password": "x", "name": "Di"})
case("plan_join_addr_only", plan={"game": "juliaracer", "mode": "join", "address": "192.168.1.9", "port": 47760})
case("plan_join_addr_only_no_port", plan={"game": "juliaracer", "mode": "join", "address": " host.lan "})
case("plan_join_bad_port_in_addr", plan={"game": "juliaracer", "mode": "join", "address": "host:abc"})
case("plan_join_port_too_big", plan={"game": "juliaracer", "mode": "join", "address": "h:99999"})
case("plan_join_empty_address", plan={"game": "juliaracer", "mode": "join", "address": ""})
case("plan_local", plan={"game": "juliaracer", "mode": "local", "name": "Ed"})
case("plan_other_game", plan={"game": "bridgeiq", "mode": "host", "port": 47999})
case("plan_not_json", plan="{not json")
case("plan_default_game_host", plan={"mode": "host", "port": 47740, "name": "Flo"})
case("plan_join_with_saved_net", conf={"net/mode": 1, "net/host": "old", "net/port": 47705}, plan={"game": "juliaracer", "mode": "join", "address": "1.2.3.4:47751"})
case("plan_password_number", plan={"game": "juliaracer", "mode": "host", "password": 1234})
case("julia_on_path", julia="path")
case("julia_juliaup", julia="juliaup")
case("sysimage", sysimage=True, julia="path")
case("timing_preset", extra_env={"JM_TIMING": "0"})
case("track_preset_in_env", extra_env={"TRACK": "old", "JM_MODE": "stale"})
case("everything_a", ops=[["track", 2], ["mode", 1], ["laps", 7], ["ai", 5], ["ai_pct", 120], ["qual", True], ["wet", 1], ["ai_style", "racecraft"], ["aggr", 0.2],
                          ["inclim", 8], ["incmax", 20], ["player", "honda"], ["gearbox", 1], ["fuel", 1], ["telemetry", True], ["mute", True], ["d2", True],
                          ["res", 3], ["full", False], ["msaa", 1], ["hud1", False], ["spect", True], ["net_mode", 1], ["net_pw", "z"]], world=WXP)
case("everything_b_55_join", ops=[["carset", "55"], ["track", 5], ["ai", 3], ["tyre", "crossply"], ["net_mode", 2], ["net_host", "h"], ["replay", False]], world=W55)

def run(c):
    d = os.path.join(HERE, "runs", c["name"]); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    cj = os.path.join(d, "case.json"); json.dump(c, open(cj, "w"))
    r = subprocess.run([sys.executable, os.path.join(HERE, "oracle_case.py"), cj, os.path.join(d, "out.json"), d],
                       capture_output=True, text=True, timeout=180)
    if r.returncode: return c["name"], None, r.stderr[-600:]
    return c["name"], json.load(open(os.path.join(d, "out.json"))), ""
with ThreadPoolExecutor(6) as ex: res = list(ex.map(run, C))
out = []
for c, (n, o, err) in zip(C, res):
    if o is None: print("HARNESS FAIL", n, err); continue
    out.append({"case": c, "expected": o})
json.dump({"cases": out}, open(os.path.join(HERE, "oracle.json"), "w"), indent=0)
print(len(out), "cases of", len(C))
