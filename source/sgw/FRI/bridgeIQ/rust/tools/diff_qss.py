#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import os
import random
import subprocess
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
WT = os.path.normpath(os.path.join(HERE, "..", ".."))
PYQT_APP = os.path.join(WT, "bridgeIQ")
sys.path.insert(0, PYQT_APP)

from backend.scoring import ScoringTable, ScoringType, BoardResult
from backend.models import Contract, Seat, Suit, Vulnerability
from ui.dialogs.scoring_table import ScoringTableDialog

TMP = os.environ.get("BIQ_DIFF_TMP") or os.path.expanduser("~/sgw/out/u7b_diff")
os.makedirs(TMP, exist_ok=True)
SLOTS = ["N", "E", "S", "W", "NS", "EW"]
VIEWS = [ScoringTableDialog.VIEW_IMP, ScoringTableDialog.VIEW_MP, ScoringTableDialog.VIEW_CROSS_IMP, ScoringTableDialog.VIEW_3WAY]


def py_dump(t):
    rows = [{"number": r.board_number, "pavlicek": r.pavlicek_id, "tricks": r.tricks_made, "ns": r.ns_score, "ew": r.ew_score,
             "imps": r.imps, "mp": r.matchpoints} for r in t.results]
    views = []
    for r in t.results:
        cells = []
        for v in VIEWS:
            fake = types.SimpleNamespace(scoring_table=t, _view_mode=v, VIEW_MP=ScoringTableDialog.VIEW_MP, VIEW_CROSS_IMP=ScoringTableDialog.VIEW_CROSS_IMP,
                                         VIEW_3WAY=ScoringTableDialog.VIEW_3WAY, VIEW_IMP=ScoringTableDialog.VIEW_IMP)
            m = ScoringTableDialog._row_metric(fake, r)
            cells.append(m)
        views.append(cells)
    return {"method": t.scoring_type.value, "date": t.date, "names": [t.player_names.get(s, "") for s in SLOTS], "rows": rows, "views": views}


def norm(x):
    if isinstance(x, float) and x == int(x) and abs(x) < 1e15:
        return float(x)
    return x


def same(a, b):
    return json.dumps(a, sort_keys=True) == json.dumps(b, sort_keys=True)


def rust(tool, *args):
    return subprocess.run([tool, *args], capture_output=True, text=True, check=True).stdout


def fix_north(text):
    out, contract = [], False
    for l in text.splitlines(keepends=True):
        if ".contract = " in l:
            contract = True
        elif ".declarer = " in l and contract and l.rstrip("\r\n").endswith("= "):
            l = l.rstrip("\r\n") + "N" + l[len(l.rstrip("\r\n")):]
            NORTHS[0] += 1
        if ".declarer = " in l or ".tricks = " in l:
            contract = False
        out.append(l)
    return "".join(out)


NORTHS = [0]


def strip_comments(text):
    return "".join(l for l in text.splitlines(keepends=True) if not l.strip().startswith("#"))


def main():
    tool = sys.argv[1] if len(sys.argv) > 1 else os.path.join(WT, "rust", "target", "release", "examples", "qss_tool")
    files = sys.argv[2:]
    if not files:
        base = os.path.join(os.path.expanduser("~"), "sgw/FRI/bridgeIQ/bridgeIQ")
        files = sorted(glob.glob(os.path.join(base, "CONFIG", "*.qss*")) + glob.glob(os.path.join(base, "DATA", "LOCAL-MATCHES", "*.qss")))
    fails = 0
    ok_load = ok_rt = ok_pyrt = 0
    for f in files:
        orig = open(f, encoding="utf-8", errors="replace").read()
        try:
            pt = ScoringTable.load(f)
            pd = py_dump(pt)
        except Exception as e:
            out = json.loads(rust(tool, "dump", f))
            good = "error" in out
            print(("ok   " if good else "FAIL ") + f"{os.path.basename(f)}: PyQt raises ({e!r}); Rust {'errors too' if good else 'does not'}")
            fails += 0 if good else 1
            continue
        rd = json.loads(rust(tool, "dump", f))
        if same(json.loads(json.dumps(pd)), rd):
            ok_load += 1
        else:
            fails += 1
            print(f"FAIL {os.path.basename(f)}: PyQt and Rust load different tables")
            for k in pd:
                if not same(json.loads(json.dumps(pd[k])), rd.get(k)):
                    print(f"   {k}: PyQt {json.dumps(pd[k])[:300]} | Rust {json.dumps(rd.get(k))[:300]}")
        rt = os.path.join(TMP, "rt_" + os.path.basename(f))
        rust(tool, "roundtrip", f, rt)
        rtext = open(rt, encoding="utf-8").read()
        if strip_comments(rtext) == fix_north(strip_comments(orig)):
            ok_rt += 1
        else:
            fails += 1
            print(f"FAIL {os.path.basename(f)}: the Rust re-write is not the file minus its comments")
            a, b = rtext.splitlines(), fix_north(strip_comments(orig)).splitlines()
            for i, (x, y) in enumerate(zip(a, b)):
                if x != y:
                    print(f"   line {i + 1}: Rust {x!r} | file {y!r}")
                    break
            else:
                print(f"   lengths {len(a)} | {len(b)}")
        if same(py_dump(ScoringTable.load(rt)), pd):
            ok_pyrt += 1
        else:
            fails += 1
            print(f"FAIL {os.path.basename(f)}: PyQt loads the Rust re-write to a different table")
    print(f"files: {len(files)}; same table in PyQt and Rust: {ok_load}; Rust re-write = file minus comments: {ok_rt}; PyQt loads the re-write to the same table: {ok_pyrt}")

    rnd = random.Random(20261202)
    sys_names = ["BEN-NN", "SAYC", "Precision90M", "2/1 GF"]
    n_write = n_html = n_tables = 0
    for k in range(700):
        teams = rnd.random() < 0.8
        t = ScoringTable(ScoringType.TEAMS if teams else ScoringType.PAIRS)
        t.date = rnd.choice(["", "2026-12-02", "2026-11-01"])
        names = {s: (rnd.choice(["", "Ann", "Bo Li", "C. D'Arcy"]) if rnd.random() < 0.3 else "") for s in SLOTS}
        t.player_names = names
        spec = {"method": t.scoring_type.value, "date": t.date, "names": [names[s] for s in SLOTS], "rows": []}
        for i in range(rnd.randint(0, 9)):
            number = rnd.randint(1, 999)
            if rnd.random() < 0.15:
                contract, declarer = None, None
            else:
                contract = Contract(level=rnd.randint(1, 7), suit=rnd.choice(list(Suit)), doubled=False, redoubled=False,
                                    declarer=rnd.choice(list(Seat)))
                d = rnd.random()
                contract.doubled, contract.redoubled = (d < 0.15, False) if d < 0.15 else ((False, True) if d < 0.2 else (False, False))
                declarer = contract.declarer
            tricks = rnd.randint(0, 13)
            ns = rnd.choice([-1, 1]) * rnd.choice([0, 50, 100, 420, 620, 1430, 2000, 140, 90])
            pav = rnd.choice(["", "73ZkpA%R3pWLt)^C", "4LCVkvlN)Q$QCjB2"])
            imps = rnd.randint(-24, 24) if (teams and (rnd.random() < 0.85 or True)) else None
            if teams and rnd.random() < 0.1:
                imps = None
            mp = rnd.choice([0.0, 0.5, 1.0, 12.5, 2.0]) if (not teams and rnd.random() < 0.8) else None
            r = BoardResult(board_number=number, pavlicek_id=pav, dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, contract=contract,
                            declarer=declarer, tricks_made=tricks, ns_score=ns, ew_score=-ns, imps=imps, matchpoints=mp,
                            ns_bidding_system=rnd.choice(sys_names), ew_bidding_system=rnd.choice(sys_names))
            t.results.append(r)
            spec["rows"].append({"number": number, "pavlicek": pav, "contract": contract.to_str() if contract else None,
                                 "declarer": declarer.to_char() if declarer is not None else "", "tricks": tricks, "ns": ns, "ew": -ns,
                                 "ns_system": r.ns_bidding_system, "ew_system": r.ew_bidding_system, "imps": imps, "mp": mp})
        sp = os.path.join(TMP, f"spec_{k}.json")
        json.dump(spec, open(sp, "w"))
        n_tables += 1
        want = fix_north(t.to_qss_format())
        outp = os.path.join(TMP, f"w_{k}.qss")
        rust(tool, "write", sp, outp)
        if open(outp, encoding="utf-8").read() == want:
            n_write += 1
        else:
            fails += 1
            open(os.path.join(TMP, f"py_{k}.qss"), "w", encoding="utf-8").write(want)
            print(f"FAIL random table {k}: the Rust writer differs from to_qss_format")
        if not any(names.values()) and not any(r.contract and r.declarer == Seat.NORTH for r in t.results) and all((r.imps is not None) if teams else (r.matchpoints is not None) for r in t.results):
            hp = os.path.join(TMP, f"py_{k}.html")
            ScoringTableDialog._export_html(types.SimpleNamespace(scoring_table=t), hp)
            hr = os.path.join(TMP, f"rs_{k}.html")
            rust(tool, "html", sp, hr)
            if open(hp, encoding="utf-8").read() == open(hr, encoding="utf-8").read():
                n_html += 1
            else:
                fails += 1
                print(f"FAIL random table {k}: the Rust HTML export differs from _export_html")
    print(f"North declarers PyQt wrote empty (fixed in Rust, normalised above): {NORTHS[0]}")
    print(f"random PyQt-built tables: {n_tables}; writer byte-identical: {n_write}; HTML byte-identical: {n_html}")
    print("DIFF_QSS " + ("PASSED" if fails == 0 else f"FAILED ({fails})"))
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()
