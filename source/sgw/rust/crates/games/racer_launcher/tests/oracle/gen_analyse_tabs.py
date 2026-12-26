# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, sys
os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native")
from PyQt6.QtWidgets import QApplication
app = QApplication(sys.argv[:1])
import analyser as an

jrt = sys.argv[1]
shots = sys.argv[2] if len(sys.argv) > 2 else None
w = an.AnalyserWindow(jrt)
t = w.table
rows = []
for r in range(t.rowCount()):
    rows.append(dict(driver=t.item(r, 1).text(), lap=t.item(r, 2).text(), time=t.item(r, 3).text(),
                     checked=t.cellWidget(r, 0).isChecked(), hidden=t.isRowHidden(r)))
times = [[w.times.item(r, c).text() for c in range(w.times.columnCount())] for r in range(w.times.rowCount())]
heading = [l.text() for l in w.findChildren(an.QLabel) if "timed lap" in l.text()][0]
reports = {name: fn(w.rep) for name, fn in an.REPORTS}
out = dict(file=os.path.basename(jrt), title=w.windowTitle(), heading=heading, rows=rows, times=times, reports=reports,
           ncar=w.rep.ncar, show_ai=w.show_ai.isChecked(), show_unf=w.show_unf.isChecked())
json.dump(out, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "oracle_analyse_tabs.json"), "w"), indent=1, ensure_ascii=False)
if shots:
    os.makedirs(shots, exist_ok=True)
    w.show()
    for i in range(w.tabs.count()):
        w.tabs.setCurrentIndex(i)
        for _ in range(5):
            app.processEvents()
        w.grab().save(os.path.join(shots, f"julia_{i}_{w.tabs.tabText(i).replace(' ', '_').replace('+', 'and')}.png"))
print(len(rows), "lap rows;", len(times), "split rows;", sum(1 for r in rows if r["checked"]), "ticked")
