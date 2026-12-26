#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="ptrn_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.chdir(tmp)

from PyQt6.QtWidgets import QApplication, QMessageBox, QTextEdit, QWidget
from PyQt6.QtCore import QTimer

app = QApplication(sys.argv[:1])
pending = []
QTimer.singleShot = staticmethod(lambda ms, *rest: pending.append(rest[-1]))

import pokerIQ as P

appended = []
orig_append = QTextEdit.append


def rec_append(self, text):
    appended.append(text)
    return orig_append(self, text)


QTextEdit.append = rec_append
from PyQt6.QtWidgets import QTextBrowser

browser_texts = []
orig_bset = QTextBrowser.setText


def rec_bset(self, text):
    browser_texts.append(text)
    return orig_bset(self, text)


QTextBrowser.setText = rec_bset

out = []


def peek():
    st = random.getstate()
    v = random.random()
    random.setstate(st)
    return repr(v)


def take_log():
    r = list(appended)
    del appended[:]
    return r


def btn(b):
    return [b.text(), bool(b.isEnabled())]

for seed in range(1, 7):
    random.seed(seed)
    prng = random.Random(seed * 7919)
    d = P.AKQGameDialog()
    steps = [{"init": True, "state": d.state_lbl.text(), "score": d.score_lbl.text(), "a": btn(d.act_a), "b": btn(d.act_b),
              "c": btn(d.act_c), "deal": bool(d.deal_btn.isEnabled())}]
    for _ in range(80):
        st = {}
        if d.deal_btn.isEnabled():
            st["op"] = "deal"
            d._deal()
        else:
            which = prng.choice(["a", "b"])
            st["op"] = which
            (d.act_a if which == "a" else d.act_b).click()
        st.update(state=d.state_lbl.text(), score=d.score_lbl.text(), a=btn(d.act_a), b=btn(d.act_b), c=btn(d.act_c),
                  deal=bool(d.deal_btn.isEnabled()), log=take_log(), rng=peek())
        steps.append(st)
    out.append({"k": "akq", "seed": seed, "steps": steps})

for seed in range(1, 7):
    random.seed(seed)
    prng = random.Random(seed * 104729)
    del pending[:]
    j = P.JamOrFoldTrainer()
    steps = [{"scenario": j.scenario_lbl.text(), "cur": [j._current["stack"], [str(c) for c in j._current["hole"]],
                                                      j._current["pct"], j._current["push_band"], j._current["truth"]],
              "rng": peek()}]
    for _ in range(80):
        choice = prng.choice(["push", "fold"])
        del pending[:]
        j._answer(choice)
        st = {"choice": choice, "log": take_log(), "score": j.score_lbl.text()}
        for fn in pending:
            fn()
        del pending[:]
        st.update(scenario=j.scenario_lbl.text(), cur=[j._current["stack"], [str(c) for c in j._current["hole"]],
                                                       j._current["pct"], j._current["push_band"], j._current["truth"]],
                  rng=peek())
        steps.append(st)
    out.append({"k": "jam", "seed": seed, "steps": steps})

v = P.IndifferenceVisualizer()
for bet in range(10, 301, 5):
    for bluff in range(0, 101, 3):
        v.bet_slider.setValue(bet)
        v.bluff_slider.setValue(bluff)
        out.append({"k": "indiff", "bet": bet, "bluff": bluff, "bet_lbl": v.bet_lbl.text(), "bluff_lbl": v.bluff_lbl.text(),
                    "text": v.result.text()})
for bluff in range(0, 101):
    for bet in (10, 25, 100, 300):
        v.bet_slider.setValue(bet)
        v.bluff_slider.setValue(bluff)
        out.append({"k": "indiff", "bet": bet, "bluff": bluff, "bet_lbl": v.bet_lbl.text(), "bluff_lbl": v.bluff_lbl.text(),
                    "text": v.result.text()})

for seed in range(1, 7):
    random.seed(seed)
    prng = random.Random(seed * 15485863)
    m = P.MTTBubbleDrill()
    steps = [{"scenario": m.scenario_lbl.text(), "eq": repr(m._eq), "rng": peek()}]
    for _ in range(60):
        choice = prng.choice(["call", "fold"])
        take_log()
        m._answer(choice)
        st = {"choice": choice, "log": take_log()}
        m._next()
        st.update(scenario=m.scenario_lbl.text(), eq=repr(m._eq), rng=peek())
        steps.append(st)
    out.append({"k": "mtt", "seed": seed, "steps": steps})

prng = random.Random(4242)
for i in range(60):
    s = P.SessionStats()
    nres = prng.choice([0, 1, 2, 5, 40, 150])
    if prng.random() < 0.5:
        results = [prng.randint(-400, 400) for _ in range(nres)]
    else:
        results = [round(prng.uniform(-300, 300), prng.choice([0, 1, 2])) for _ in range(nres)]
    s.hand_results = list(results)
    s.bb_amount = prng.choice([2.0, 4.0, 10.0, 50.0])
    lh = prng.choice([0, 5, 29, 30, 99, 100, 101, 1000, 12345])
    lp = round(prng.uniform(-50000, 90000), prng.choice([0, 2])) if prng.random() < 0.8 else 0.0
    ls = round(prng.uniform(0, 5e8), 1) if lh else 0.0
    s.lifetime_hands, s.lifetime_profit, s.lifetime_sumsq = lh, lp, ls
    del browser_texts[:]
    dlg = P.VarianceDashboard(s)
    for b in (0, 2000, 15000, 1000000):
        dlg.bankroll_box.setValue(b)
        if not browser_texts or dlg.bankroll_box.value() != b:
            dlg._refresh()
        out.append({"k": "variance", "results": results, "bb": s.bb_amount, "lh": lh, "lp": lp, "ls": ls, "bankroll": b,
                    "text": browser_texts[-1]})
        del browser_texts[:]

classes = ["AA", "KK", "AKs", "AKo", "72o", "T9s", "QJo", "55", "J2o", "A5s", "K9o", "84s", "33", "QTs", "98o"]
for i in range(30):
    n = prng.choice([0, 1, 3, 15, 60, 120])
    names = []
    while len(names) < n:
        c = prng.choice(list("AKQJT98765432")) + prng.choice(list("AKQJT98765432")) + prng.choice(["s", "o", ""])
        if c not in names:
            names.append(c)
    stats = {}
    for c in names:
        hp = prng.randint(0, 40)
        net = prng.choice([prng.randint(-300, 300), prng.randint(-5, 5) * 10, round(prng.uniform(-90, 90), 1)])
        stats[c] = {"hands_seen": prng.randint(0, 60), "hands_played": hp, "hands_won": prng.randint(0, 20),
                    "hands_lost": prng.randint(0, 20), "net_cash": net}
    bb = prng.choice([2, 4, 10, 2.5])
    dlg = P.HandClassPnLTable(stats, bb)
    txt = dlg.findChild(QTextEdit).toPlainText()
    out.append({"k": "handclass", "stats": [[c, s] for c, s in stats.items()], "bb": bb, "text": txt})

for i in range(12):
    s = P.SessionStats()
    s.bb_amount = 2.0
    j = P.DecisionJournal(path=os.path.join(tmp, f"j{i}.jsonl"))
    dlg = P.MindsetCoach(j, s)
    ops = [{"op": "init", "emo": dlg.emo.value(), "text": dlg.body.text()}]
    for _ in range(14):
        kind = prng.choice(["emo", "emo", "note", "blank", "hand", "dt"])
        if kind == "emo":
            r = prng.randint(1, 10)
            dlg.emo.setValue(r)
            dlg._log_emotion()
            ops.append({"op": "emo", "r": r})
        elif kind == "note":
            t = prng.choice(["folded the nuts", "  tilted  ", "ok", "Überlegung zu Position"])
            dlg.note.setPlainText(t)
            dlg._save_note()
            ops.append({"op": "note", "t": t})
        elif kind == "blank":
            dlg.note.setPlainText("   ")
            dlg._save_note()
            ops.append({"op": "blank"})
        elif kind == "hand":
            pr = prng.randint(-100, 100)
            s.hand_results.append(pr)
            s.lifetime_hands += 1
            dlg._refresh()
            ops.append({"op": "hand", "p": pr})
        else:
            dtv = round(prng.uniform(0.3, 9.0), 2)
            s.decision_times.append(dtv)
            dlg._refresh()
            ops.append({"op": "dt", "d": dtv})
        ops[-1]["text"] = dlg.body.text()
    out.append({"k": "mindset", "ops": ops})

for i in range(40):
    j = P.DecisionJournal(path=os.path.join(tmp, f"c{i}.jsonl"))
    n = prng.choice([0, 1, 2, 3, 7, 25])
    entries = []
    for h in range(1, n + 1):
        p = prng.choice([round(prng.random(), 3), prng.random(), 0.5, 1.0, 0.0])
        res = prng.choice([prng.randint(-50, 50), 0, 12.5, -3.25])
        has_res = prng.random() < 0.85
        j.record(predicted_equity=p, hand_number=h)
        if has_res:
            j.attach_result(h, res)
        entries.append([h, p, res if has_res else None])
    take_log()
    dlg = P.CalibrationDialog(j)
    from PyQt6.QtWidgets import QLabel
    labels = [lb for lb in dlg.findChildren(QLabel) if lb.text() and "Calibration" not in lb.text()[:12]]
    body = [lb for lb in dlg.findChildren(QLabel)][1].text()
    out.append({"k": "calibration", "entries": entries, "text": body})

acts = ["Hero: Raises to $20", "Tight Tim: Calls $20", "Loose Bruce: Checks", "Aggro Angela: Folds", "--- Flop ---",
        "Betty: Bets $12", "Rae: Calls", "Bettina Raise: Folds", "x: All-in $200", "BET", "Cally: CALLS $4",
        "Check Chuck: checks", "Fold Fred: folds", "=== NEW HAND ===", "Zed posts $1", "Ünï: Raises to $9"]
for i in range(40):
    n = prng.choice([0, 1, 3, 8, 20, 31, 40])
    hist = [prng.choice(acts) for _ in range(n)]
    dlg = P.RangeNarrowingDialog(hist)
    out.append({"k": "range", "history": hist, "text": dlg.findChild(QTextEdit).toPlainText()})

host = QWidget()
host.blind_level = 0
hub = P.PokerLearningHub(host)
boxes = []
QMessageBox.exec = lambda self: boxes.append(self.text()) or 0
for i in range(30):
    n = prng.choice([0, 5, 11, 12, 13, 20, 40])
    base = prng.uniform(1, 6)
    series = [round(max(0.05, prng.gauss(base, 1.0)), 3) for _ in range(n)]
    if n >= 12 and prng.random() < 0.6:
        k = prng.choice([-1, 1])
        series[-6:] = [round(max(0.05, base * (0.3 if k < 0 else 3.0) + prng.gauss(0, 0.2)), 3) for _ in range(6)]
    hub.stats.decision_times.clear()
    hub.stats.decision_times.extend(series)
    hub._show_tilt()
    out.append({"k": "tilt", "times": series, "text": boxes[-1]})

for o in out:
    print(json.dumps(o))
sys.stdout.flush()
os._exit(0)
