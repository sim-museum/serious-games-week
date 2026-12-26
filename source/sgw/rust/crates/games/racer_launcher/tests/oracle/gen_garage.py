# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, subprocess, sys, shutil, glob
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "setups")
SETS = sorted(os.path.relpath(f, ROOT) for f in glob.glob(os.path.join(ROOT, "*", "*")))
C = []
def case(name, actions, **kw): C.append(dict(kw, name=name, actions=actions))
case("untouched", [["launch"], ["modified"]])
for key, i, v in [("spring", 0, 27.0), ("spring", 3, 41.0), ("perch", 1, 170.0), ("perch", 2, 110.5), ("camber", 0, -1.2), ("pressure", 2, 160.0),
                  ("bump", 1, 7.4), ("rebound", 3, 2.6), ("packer", 0, 0.7), ("spring", 0, 18.01)]:
    case(f"corner_{key}{i}_{v}", [["corner", key, i, v], ["modified"], ["launch"]])
for key, v in [("toe_front", -2.0), ("toe_rear", 1.5), ("fuel", 80.0), ("brake_bias", 56.0), ("diff_plates", 5.4), ("diff_preload", 90), ("diff_drive", 45), ("diff_coast", 70.0)]:
    case(f"scalar_{key}", [["scalar", key, v], ["modified"], ["launch"]])
for key, idx in [("final_drive", 3), ("final_drive", 99), ("steering_ratio", 2), ("farb_dia", 1), ("farb_arm", 4), ("rarb_dia", 0), ("rarb_arm", 6)]:
    case(f"option_{key}_{idx}", [["option", key, idx], ["launch"]])
for n, idx in [(1, 2), (3, 0), (5, 4), (2, 99)]:
    case(f"gear_{n}_{idx}", [["gear", n, idx], ["launch"]])
case("snap_to_session", [["corner", "spring", 0, 27.0], ["corner", "camber", 0, -0.3871532473936842 + 0.02]])
case("use_off", [["scalar", "fuel", 60.0], ["use", False], ["launch"], ["use", True], ["launch"]])
case("reset_after_edit", [["corner", "spring", 1, 30.0], ["reset"], ["modified"], ["launch"]])
case("base_ww103", [["choice", "ww103", None], ["scalar", "fuel", 61.0], ["launch"], ["choice", "default", None], ["launch"], ["choice", "ww103", None], ["launch"]])
case("resume_working_copy", [["scalar", "fuel", 70.0], ["load", False], ["modified"], ["load", True], ["modified"], ["launch"]])
case("save_plain", [["scalar", "fuel", 70.0], ["save", "My Setup", False, None, None], ["setups", None, None]])
case("save_track_in_name", [["scalar", "fuel", 70.0], ["save", "fast Monza run", False, None, "zandvoort"]])
case("save_track_tag", [["scalar", "fuel", 70.0], ["save", "Wet", False, None, None]], track="spa")
case("save_car_track", [["scalar", "fuel", 70.0], ["save", "Edgy", False, "eagle", "nurburgring"], ["setups", "eagle", None], ["setups", "lotus", None], ["setups", "eagle", "monza"]])
case("save_odd_chars", [["scalar", "fuel", 70.0], ["save", "a/b:c*d?", False, None, None], ["save", "  ", False, None, None], ["save", "Ünï", False, None, None]])
case("save_twice_unique", [["scalar", "fuel", 70.0], ["save", "dup", True, None, None], ["save", "dup", True, None, None], ["scalar", "fuel", 71.0], ["save", "dup", True, None, None], ["save", "dup", False, None, None]])
case("save_removes_working_copy", [["scalar", "fuel", 70.0], ["save", "Alpha", False, None, None], ["choice", "default", "Alpha"], ["scalar", "fuel", 90.0], ["save", "Alpha", False, None, None], ["load", True], ["modified"]])
case("named_choice_edit_launch", [["scalar", "fuel", 70.0], ["save", "Beta", False, None, None], ["choice", "default", "Beta"], ["modified"], ["launch"], ["corner", "spring", 0, 31.0], ["launch"], ["choice", "default", None], ["choice", "default", "Beta"], ["launch"]])
case("tags_from_name", [["tags", "x"], ["track_in_name", "Zandvort run"], ["track_in_name", "Nurburgring-test"], ["track_in_name", "no clue"], ["track_in_name", "SPA fast"]],
     files={"fs_monza_lot.toml": 'base = "default"\n[knobs]\nfuel = 40.0\n', "x.toml": 'base = "default"\ncar = "brm"\ntrack = "spa"\n[knobs]\nfuel = 40.0\n'})
case("named_listing", [["setups", None, None], ["setups", "lotus", None], ["setups", "lotus", "monza"], ["setups", "ferrari", "spa"], ["setups", None, "spa"]],
     files={"fs_monza_lot.toml": 'base = "default"\n[knobs]\nfuel = 40.0\n', "Eagle Spa.toml": 'base = "ww103"\n[knobs]\nfuel = 40.0\n',
            "bad.toml": "this is [not toml", "other.toml": 'base = "weird"\n[knobs]\nfuel = 1.0\n', "current_default.toml": 'base = "default"\n[knobs]\nfuel = 1.0\n',
            "Brm anywhere.toml": 'base = "default"\ncar = "honda"\n[knobs]\nfuel = 1.0\n'})
case("src_follows_changed_setup", [["choice", "default", "S1"], ["scalar", "fuel", 77.0], ["corner", "spring", 2, 44.0], ["launch"],
                                   ["choice", "default", "S1", True], ["launch"]],
     files={"S1.toml": 'base = "default"\n[knobs]\nfuel = 50.0\n'})
case("src_changed_underneath", [["choice", "default", "S1"], ["scalar", "fuel", 77.0], ["scalar", "toe_front", -3.0], ["modified"]],
     files={"S1.toml": 'base = "default"\n[knobs]\nfuel = 50.0\n'})
case("wc_src_other_file", [["choice", "default", "S2"], ["modified"], ["launch"]],
     files={"S1.toml": 'base = "default"\n[knobs]\nfuel = 50.0\nbump = [1, 1, 1, 1]\n', "S2.toml": 'base = "default"\n[knobs]\nfuel = 60.0\nbump = [2, 2, 2, 2]\n',
            "current_default@S2.toml": None})
case("garagesrc_off", [["choice", "default", "S1"], ["scalar", "fuel", 77.0], ["load", True], ["modified"]], env={"JM_GARAGESRC": "0"},
     files={"S1.toml": 'base = "default"\n[knobs]\nfuel = 50.0\n'})
for rel in SETS:
    case("import_radial_" + rel.replace("/", "_"), [["import", rel], ["modified"], ["launch"]])
for rel in SETS[::2]:
    case("import_xp_" + rel.replace("/", "_"), [["import", rel], ["launch"]], crossply=True)
case("import_twice_same", [["import", SETS[0]], ["import", SETS[0]], ["import", SETS[1]], ["setups", None, None]])
case("import_same_stem_diff_file", [["import", "monza/questor_monza_12671.kg1"], ["import", "monza/questor_monza_12776.kn1"]])
case("import_on_ww103", [["choice", "ww103", None], ["import", SETS[3]], ["launch"]])
case("import_then_choose", [["import", SETS[4]], ["choice", "default", "x"]], files={})
case("import_then_edit_radial", [["import", SETS[5]], ["corner", "spring", 0, 29.0], ["scalar", "toe_front", -1.0], ["launch"]])
for j, rel in enumerate(SETS[1::7]):
    case(f"xp_edit_units_{j}", [["import", rel], ["corner", "spring", 0, 120.0], ["corner", "bump", 2, 4.0], ["corner", "rebound", 1, 1.0], ["scalar", "toe_rear", 0.5],
                                 ["corner", "spring", 3, 999.0], ["launch"]], crossply=True)
case("xp_edit_knob_syncs_table", [["import", SETS[2]], ["option", "farb_dia", 0], ["option", "farb_arm", 3], ["gear", 1, 1], ["launch"]], crossply=True)
case("xp_classicunits_off", [["import", SETS[2]], ["corner", "spring", 0, 120.0], ["launch"]], crossply=True, env={"JM_XPLY_CLASSICUNITS": "0"})
case("xp_ramps_old", [["import", SETS[6]], ["launch"]], crossply=True, env={"JM_XPLY_RAMPS": "0"})
case("xp_resume_wc", [["import", SETS[2]], ["choice", "default", "x"], ["corner", "spring", 1, 100.0], ["load", True], ["launch"]], crossply=True)
case("xp_then_radial_edit", [["import", SETS[2]], ["crossply", False], ["corner", "spring", 1, 31.0], ["launch"]], crossply=True)
case("xp_car_lotus_import", [["import", [s for s in SETS if s.endswith("kj1")][0]], ["launch"]], crossply=True)

case("export_default", [["export", "d.kj1"]])
case("export_default_xp", [["export", "d.kj1"]], crossply=True)
case("export_ww103", [["choice", "ww103", None], ["export", "w.kj1"]])
case("export_edited", [["corner", "spring", 0, 27.0], ["corner", "camber", 1, -1.4], ["corner", "pressure", 2, 170.0], ["corner", "bump", 0, 9.0], ["scalar", "fuel", 90.0],
                       ["scalar", "brake_bias", 57.4], ["scalar", "diff_drive", 55], ["option", "final_drive", 1], ["gear", 2, 3], ["option", "farb_dia", 2], ["option", "rarb_arm", 1], ["export", "e.kj1"]])
case("export_edited_xp_no_table", [["corner", "spring", 0, 27.0], ["scalar", "toe_rear", 2.0], ["export", "e.kj1"]], crossply=True)
for j, rel in enumerate(SETS[::3]):
    case(f"export_import_untouched_{j}", [["import", rel], ["export", "u.kj1"]], crossply=True)
    case(f"export_import_radial_{j}", [["import", rel], ["export", "r.kj1"]])
for j, rel in enumerate(SETS[1::6]):
    case(f"export_import_edited_{j}", [["import", rel], ["corner", "pressure", 1, 175.0], ["scalar", "fuel", 100.0], ["scalar", "brake_bias", 58.0], ["scalar", "diff_plates", 2.0],
                                      ["scalar", "diff_drive", 40], ["gear", 1, 2], ["option", "final_drive", 2], ["option", "steering_ratio", 1], ["corner", "camber", 0, -2.0],
                                      ["scalar", "toe_front", 1.0], ["corner", "spring", 1, 90.0], ["corner", "bump", 3, 2.0], ["export", "x.kj1"]], crossply=True)
case("export_import_knob_edit_table_follows", [["import", SETS[2]], ["option", "farb_dia", 0], ["export", "k.kj1"]], crossply=True)

def run(c):
    d = os.path.join(HERE, "gruns", c["name"][:80]); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
    gd = os.path.join(d, "cfg", "juliaRacer", "garage"); os.makedirs(gd)
    cj = os.path.join(d, "case.json")
    c2 = dict(c); c2["files"] = {k: v for k, v in c.get("files", {}).items() if v is not None}
    json.dump(c2, open(cj, "w"))
    r = subprocess.run([sys.executable, os.path.join(HERE, "garage_case.py"), cj, os.path.join(d, "out.json"), d, ROOT], capture_output=True, text=True, timeout=300)
    if r.returncode: return c["name"], None, r.stderr[-800:]
    return c["name"], json.load(open(os.path.join(d, "out.json"))), ""
with ThreadPoolExecutor(6) as ex: res = list(ex.map(run, C))
out = []
for c, (n, o, err) in zip(C, res):
    if o is None: print("HARNESS FAIL", n, err); continue
    out.append({"case": dict(c, files={k: v for k, v in c.get("files", {}).items() if v is not None}), "expected": o})
json.dump({"cases": out}, open(os.path.join(HERE, "oracle_garage.json"), "w"))
print(len(out), "cases of", len(C))
