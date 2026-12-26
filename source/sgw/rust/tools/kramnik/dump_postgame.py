#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random
import types
from types import SimpleNamespace as NS

from dumplib import *
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["TZ"] = "UTC"
import time
time.tzset()
from PyQt6.QtCore import QPointF, Qt
from PyQt6.QtWidgets import QApplication, QLabel, QTableWidget
APP = QApplication.instance() or QApplication([])
from kramnikchess import postgame as PG, analysis as A, kansas as K

rnd = random.Random(20261203)
recs = corpus()
games = [r for r in recs if r["t"] == "game"]
rows = []


def curve(n):
    v, out = 0, []
    for i in range(n + 1):
        v += rnd.randint(-200, 200)
        v = max(-10000, min(10000, v))
        out.append(v if rnd.random() > 0.05 else rnd.choice((-9990, 9990, 10000, -10000, 5000, -5000)))
    return out

for _ in range(120):
    ev = curve(rnd.randint(0, 90))
    g = rnd.choice(games)
    sans = (g["sans"] * 3)[:max(0, len(ev) - 1)]
    w, h = rnd.choice((520, 700, 333, 1001)), rnd.choice((200, 333, 411))
    st = NS(evals=ev, sans=sans, width=lambda w=w: w, height=lambda h=h: h)
    pts = [[PG.Chart._pt(st, i, v).x(), PG.Chart._pt(st, i, v).y()] for i, v in enumerate(ev)]
    desc = [PG.Chart.describe(st, i) for i in range(len(ev))]
    hov = []
    for x in [rnd.uniform(-30, w + 30) for _ in range(12)] + [10.0, 10 + (w - 20) / 2, float(w - 10)]:
        s2 = NS(evals=ev, sans=sans, width=lambda w=w: w, hover=None, readout=None, update=lambda: None)
        PG.Chart.mouseMoveEvent(s2, NS(position=lambda x=x: QPointF(x, 0)))
        hov.append([x, s2.hover])
    rows.append(dict(t="chart", evals=ev, sans=sans, w=w, h=h, pts=pts, desc=desc, hover=hov))

PEOPLE = [NS(name=n, rating=r) for n, r in (("Ada", 1100), ("Bo", 1300), ("Cy", 1450), ("Di", 1500), ("Ed", 1500),
                                          ("Flo", 1650), ("Gus", 1900), ("Hal", 2300), ("Ida", 950))]


class Btn:
    def __init__(self):
        self.text, self.enabled, self.shown = None, None, False

    def setText(self, t): self.text = t
    def setEnabled(self, e): self.enabled = e
    def show(self): self.shown = True


class Lab:
    def __init__(self): self.text = None
    def setText(self, t): self.text = t


class Lst:
    def __init__(self): self.items, self.shown = [], False
    def addItem(self, it): self.items.append([it.text(), it.data(Qt.ItemDataRole.UserRole)])
    def show(self): self.shown = True


PG.Chart = lambda *a, **k: NS(readout=None)
for _ in range(80):
    n = rnd.randint(1, 100)
    ev = curve(n)
    result = rnd.choice((1.0, 0.0, 0.5))
    g = rnd.choice(games)
    sans = (g["sans"] * 3)[:n]
    human = rnd.choice(("w", "b"))
    cur = rnd.choice([p.name for p in PEOPLE] + ["nobody"])
    my = rnd.randint(800, 2500)
    line = rnd.choice(("", "Rating 1500 -> 1516 (+16)"))
    dlg = NS(sans=sans, result=result, white="Wanda", black="Bruno", people=PEOPLE, current=cur, my_rating=my,
             rating_line=line, suggest_btn=Btn(), head=Lab(), v=NS(insertWidget=lambda *a: None), kansas=Lab(), klist=Lst(),
             practise_btn=Btn(), adjustSize=lambda: None, parent=lambda human=human: NS(game=NS(human=human, mode="ai")))
    dlg._my_score = types.MethodType(PG.PostGameDialog._my_score, dlg)
    PG.PostGameDialog._show(dlg, ev)
    rows.append(dict(t="show", evals=ev, result=result, sans=sans, current=cur, my=my, human=human, line=line,
                     head=dlg.head.text, kind=dlg.kind, suggested=None if dlg.suggested is None else dlg.suggested.name,
                     button=[dlg.suggest_btn.text, dlg.suggest_btn.enabled]))

TRAP = {"kind": "trap", "ply": 36, "side": "w", "san": "Qc8+", "best": "Be3", "best_uci": "c1e3", "loss": 203,
        "why": "Kxf7 (takes its own pawn)", "fen": "4kb1r/1Qp2p2/p4nnp/2q1p1p1/4P3/2P2NNP/PP3PK1/R1B4r w - - 0 19"}
PLAYED = {"kind": "played", "ply": 5, "side": "w", "san": "Qxe2", "motif": "attack", "piece": "q", "victim": "b",
          "loss": 300, "fen": K.START, "best_uci": "e2e4"}
PLAYED2 = dict(PLAYED, side="b", ply=8, loss=80, motif="escape", piece="k", victim="p", san="Kxe7")
MISSED = {"kind": "missed", "ply": 7, "side": "b", "san": "Nf6", "best": "Rxa7", "best_uci": "a8a7", "motif": "activation",
          "piece": "r", "victim": "p", "gain": 150, "loss": 120,
          "fen": "r2q1rk1/p2nbpp1/5n2/2p4p/2N2B1P/5Q2/P3NPP1/3R1RK1 b - - 0 19"}
SPOTTED = {"kind": "spotted", "ply": 12, "side": "w", "san": "Rg3", "off": "Qh5", "why": "Qxh5 (takes its own queen)",
           "loss": 175, "fen": K.START, "best_uci": "g1f3"}
SETS = [[], [PLAYED], [PLAYED, PLAYED2], [MISSED, TRAP], [TRAP, PLAYED, MISSED, SPOTTED, PLAYED2],
        [TRAP, dict(TRAP, side="b", ply=37)], [SPOTTED], [MISSED], [PLAYED2, SPOTTED, TRAP, MISSED, PLAYED]]
for ms in SETS:
    for human, mode in (("w", "ai"), ("b", "ai"), ("w", "human"), (None, "ai"), ("b", "net"), ("w", "self")):
        d = NS(white="Wanda", black="Bruno", kansas=Lab(), klist=Lst(), practise_btn=Btn(), adjustSize=lambda: None,
               parent=lambda human=human, mode=mode: NS(game=NS(human=human, mode=mode)))
        d._exercises = types.MethodType(PG.PostGameDialog._exercises, d)
        PG.PostGameDialog._show_kansas(d, ms)
        rows.append(dict(t="kansas", moments=ms, human=human, mode=mode, head=d.kansas.text, items=d.klist.items,
                         shown=d.klist.shown, practise=[d.practise_btn.text, d.practise_btn.shown]))

for case in range(25):
    h = []
    r = rnd.randint(900, 2200)
    for i in range(rnd.randint(0, 30)):
        res = rnd.choice((1, 0.5, 0, 1.0, 0.0))
        after = max(100, r + rnd.randint(-60, 60))
        e = dict(time=rnd.choice((0, 86399, 86400, 951782400, 1709164800, 1709251199, 1767225600, 1796000000, rnd.randint(0, 2 ** 31))),
                 opponent=rnd.choice(("Ada Ng", "Zoë Müller", "Bo")), opponent_rating=rnd.randint(800, 2600), result=res,
                 before=r, after=after, plies=rnd.randint(1, 120))
        if rnd.random() > 0.15:
            e["colour"] = rnd.choice(("w", "b"))
        h.append(e)
        r = after
    games_n = len(h) + rnd.choice((0, 0, 5, 19, 20, 21))
    prof = NS(name=rnd.choice(("Pat", "Zoë")), rating=r, games=games_n, history=h, provisional=games_n < 20)
    dlg = PG.RatingHistoryDialog(None, prof, rnd.choice((0, 5, 20)))
    labs = dlg.findChildren(QLabel)
    tbl = dlg.findChildren(QTableWidget)[0]
    cells = [[tbl.item(i, j).text() for j in range(5)] for i in range(tbl.rowCount())]
    chart = []
    if len(dlg.points) >= 1:
        w, hgt = rnd.choice((520, 640)), rnd.choice((200, 333))
        st = NS(points=dlg.points, width=lambda w=w: w, height=lambda hgt=hgt: hgt)
        chart = [w, hgt] + [[PG.RatingChart._pt(st, i, v).x(), PG.RatingChart._pt(st, i, v).y()] for i, v in enumerate(dlg.points)]
    rows.append(dict(t="rating", name=prof.name, rating=prof.rating, games=prof.games, history=h, prov=dlg.chart.provisional,
                     header=labs[0].text(), points=dlg.points, cells=cells, chart=chart))
    dlg.close()

rows.append(dict(t="progress", v=[[i, n, "Analysing the game… move %d of %d" % ((i + 1) // 2, (n + 1) // 2)] for i, n in
                                  ((0, 0), (1, 10), (2, 10), (9, 10), (10, 10), (5, 61))]))
write("postgame.jsonl", rows)
