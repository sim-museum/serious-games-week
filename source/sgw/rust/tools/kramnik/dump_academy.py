#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import shutil
import tempfile

os_environ_set = None
from dumplib import *
os.environ["QT_QPA_PLATFORM"] = "offscreen"
HOME = tempfile.mkdtemp(prefix="kr-acad-")
os.environ["KRAMNIK_HOME"] = HOME
os.environ["XDG_CONFIG_HOME"] = tempfile.mkdtemp(prefix="kr-acad-cfg-")
os.environ["TZ"] = "UTC"
from PyQt6.QtWidgets import QApplication
APP = QApplication.instance() or QApplication([])
from kramnikchess import academy, engine as E, kansas as K
from kramnikchess.lessons import LESSONS, Exercise
from kramnikchess.rating import Profile

rows = []


def files():
    out = {}
    for name in ("academy.json", "puzzle_ratings.json", "profile.json"):
        p = os.path.join(HOME, name)
        if os.path.exists(p):
            out[name] = open(p).read()
    return out


def wipe():
    for name in os.listdir(HOME):
        os.remove(os.path.join(HOME, name))


def sol_clicks(ex):
    b, turn, ep, *_ = K.from_fen(ex.fen)
    m = K.find(b, turn, ep, ex.solutions[0])
    return [["click", m.frm], ["click", m.to]]


def snap(v):
    bw = v.board
    return dict(sel=bw.selected, nt=len(bw.targets), solved=v.solved, tries=v.tries, fb=v.feedback.text(),
                counter=v.counter.text(), prompt=v.prompt.text(), orient=bw.orient,
                fen=K.to_fen(bw.board, "w", None, 0, 1).split()[0], last=[bw.last.frm, bw.last.to] if bw.last else None)


def run_actions(v, actions):
    snaps, fin = [snap(v)], []
    v.finished.connect(lambda ft: fin.append(ft))
    for a in actions:
        if a[0] == "click":
            v.on_square(a[1])
        else:
            v.reveal()
        snaps.append(snap(v))
    return snaps, fin


def sequences(ex):
    b, turn, ep, *_ = K.from_fen(ex.fen)
    legal = E.legal_moves(b, turn, ep)
    wrong = [m for m in legal if K.uci_of(m) not in ex.solutions]
    sol = sol_clicks(ex)
    w1 = [["click", wrong[0].frm], ["click", wrong[0].to]] if wrong else []
    w2 = [["click", wrong[-1].frm], ["click", wrong[-1].to]] if wrong else []
    empty = next(i for i in range(64) if b[i] is None)
    enemy = next((i for i in range(64) if b[i] and b[i][0] != turn), empty)
    own = [i for i in range(64) if b[i] and b[i][0] == turn and any(m.frm == i for m in legal)]
    stray = [["click", empty], ["click", enemy], ["click", own[0]], ["click", empty], ["click", own[-1]],
             ["click", own[0]]] + sol
    return {"plain": sol, "wrong": w1 + w2 + w1 + sol, "reveal": [["reveal"], ["reveal"], ["click", empty]], "stray": stray}


def view_record(name, ex, counter):
    out = []
    for k, acts in sequences(ex).items():
        v = academy.ExerciseView()
        v.load(ex, counter)
        snaps, fin = run_actions(v, acts)
        out.append(dict(t="view", name=name, seq=k, ex=dict(fen=ex.fen, prompt=ex.prompt, solutions=ex.solutions,
                                                            explain=ex.explain, quiz=ex.quiz),
                        counter=counter, actions=acts, h=sha([snaps, fin]), full=[snaps, fin]))
    return out

rows.append(dict(t="lessons", lessons=[dict(key=l.key, title=l.title, level=l.level, text=l.text, opponent=l.opponent,
                                            exercises=[dict(fen=e.fen, prompt=e.prompt, solutions=list(e.solutions),
                                                            explain=e.explain, source=e.source, quiz=e.quiz)
                                                       for e in l.exercises]) for l in LESSONS]))
puzzles = academy.load_puzzles()
rows.append(dict(t="puzzles", n=len(puzzles), h=sha(puzzles),
                 ratings=[[p["id"], academy.puzzle_rating(p, {})] for p in puzzles]))
rows.append(dict(t="puzzle_k", v=[[n, academy.puzzle_k(n)] for n in (0, 1, 5, 10, 11, 25, 40, 100, 1000)]))
adj = {"1": {"r": 900, "n": 30, "base": 1100, "fen": "f"}, "2": {"r": 900, "n": 30, "base": 1163, "fen": "g"}}
rows.append(dict(t="record", cases=[[{"id": 1, "fen": "f", "rating": 1163}, academy.puzzle_rating({"id": 1, "fen": "f", "rating": 1163}, adj)],
                                    [{"id": 2, "fen": "g", "rating": 1163}, academy.puzzle_rating({"id": 2, "fen": "g", "rating": 1163}, adj)],
                                    [{"id": 3, "fen": "g", "rating": 1163}, academy.puzzle_rating({"id": 3, "fen": "g", "rating": 1163}, adj)]],
                 adj=adj))

full = 0
for l in LESSONS:
    for i, ex in enumerate(l.exercises):
        for r in view_record("lesson %s %d" % (l.key, i), ex, "Position %d of %d · " % (i + 1, len(l.exercises))):
            if full >= 8:
                r.pop("full")
            full += 1
            rows.append(r)
for p in puzzles[::7]:
    ex = Exercise(p["fen"], academy.PUZZLE_TEXT[p["kind"]], p["solution"], p["explain"])
    for r in view_record("puzzle %d" % p["id"], ex, "Puzzle %d · rated %d · " % (p["id"], p["rating"])):
        r.pop("full")
        rows.append(r)

wipe()
w = academy.AcademyWindow()
trace = [dict(items=[w.list.item(i).text() for i in range(w.list.count())], text=w.text.toHtml() and None,
              index=w.index, prev=w.prev_btn.isEnabled(), next=w.next_btn.isEnabled(), counter=w.view.counter.text())]
for row in range(len(LESSONS)):
    w.list.setCurrentRow(row)
    lesson = LESSONS[row]
    step = dict(row=row, play=w.play_btn.text(), play_visible=not w.play_btn.isHidden(), counter=w.view.counter.text(),
                prev=w.prev_btn.isEnabled(), next=w.next_btn.isEnabled())
    w.go(-5); step["go_lo"] = [w.index, w.prev_btn.isEnabled(), w.next_btn.isEnabled()]
    w.go(99); step["go_hi"] = [w.index, w.prev_btn.isEnabled(), w.next_btn.isEnabled()]
    w.go(0)
    fb = []
    for i, ex in enumerate(lesson.exercises):
        w.go(i)
        if row == 2 and i == 0:
            w.view.reveal()
        else:
            for a in sol_clicks(ex):
                w.on_square(a[1])
        fb.append([w.solved, w.feedback.text(), w.index])
    step["fb"] = fb
    step["items"] = [w.list.item(j).text() for j in range(w.list.count())]
    step["files"] = files()
    trace.append(step)
w.close()
w2 = academy.AcademyWindow()
trace.append(dict(items=[w2.list.item(i).text() for i in range(w2.list.count())], reopened=True))
w2.close()
lesson_html = []
w3 = academy.AcademyWindow()
for row in range(len(LESSONS)):
    w3.list.setCurrentRow(row)
    lesson_html.append(["<h2>%s</h2><p><i>%s</i></p>%s" % (LESSONS[row].title, LESSONS[row].level, LESSONS[row].text), w3.play_btn.text()])
w3.close()
rows.append(dict(t="academy", trace=trace, lesson_html=lesson_html))

wipe()
Profile("Pat", 1710).save()
rows.append(dict(t="profile", files=files()))
trace = []
w = academy.PuzzleWindow(seed=11)
trace.append(dict(rating=w.rating, head=w.head.text(), counter=w.view.counter.text(), specialist=w.specialist,
                  play=w.play_btn.text(), cur=w.current["id"]))
for i in range(45):
    p = w.current
    ex = Exercise(p["fen"], academy.PUZZLE_TEXT[p["kind"]], p["solution"], p["explain"])
    b, turn, ep, *_ = K.from_fen(ex.fen)
    legal = E.legal_moves(b, turn, ep)
    wrong = next(m for m in legal if K.uci_of(m) not in ex.solutions)
    how = ("right", "wrong", "show")[i % 3]
    if how == "right":
        acts = sol_clicks(ex)
    elif how == "wrong":
        acts = [["click", wrong.frm], ["click", wrong.to], ["reveal"]]
    else:
        acts = [["reveal"]]
    for a in acts:
        w.view.on_square(a[1]) if a[0] == "click" else w.view.reveal()
    step = dict(i=i, id=p["id"], how=how, acts=acts, rating=w.rating, head=w.head.text(), solved=w.view.solved,
                files=files(), seen=sorted(w.seen), solved_ids=sorted(w.solved_ids))
    w.next_puzzle()
    step.update(next_id=w.current["id"], counter=w.view.counter.text(), specialist=w.specialist, play=w.play_btn.text(),
                head2=w.head.text())
    trace.append(step)
w.close()
w2 = academy.PuzzleWindow(seed=12)
trace.append(dict(resumed=True, rating=w2.rating, head=w2.head.text(), cur=w2.current["id"], seen=sorted(w2.seen),
                  counter=w2.view.counter.text(), adj=w2.adj))
w2.on_finished(True)
trace.append(dict(again=True, rating=w2.rating, files=files()))
w2.close()
rows.append(dict(t="puzzle_window", trace=trace))

TRAP = {"kind": "trap", "ply": 36, "side": "w", "san": "Qc8+", "best": "Be3", "best_uci": "c1e3", "loss": 203,
        "why": "Kxf7 (takes its own pawn)", "fen": "4kb1r/1Qp2p2/p4nnp/2q1p1p1/4P3/2P2NNP/PP3PK1/R1B4r w - - 0 19"}
PLAYED = {"kind": "played", "ply": 5, "side": "w", "san": "Qxe2", "motif": "attack", "piece": "q", "victim": "b",
          "loss": 300, "fen": K.START, "best_uci": "e2e4"}
MISSED = {"kind": "missed", "ply": 7, "side": "b", "san": "Nf6", "best": "Rxa7", "best_uci": "a8a7", "motif": "activation",
          "piece": "r", "victim": "p", "gain": 150, "loss": 120,
          "fen": "r2q1rk1/p2nbpp1/5n2/2p4p/2N2B1P/5Q2/P3NPP1/3R1RK1 b - - 0 19"}
cases = []
for ms, side in (([TRAP, PLAYED, dict(TRAP, side="b")], "w"), ([TRAP, dict(TRAP, side="b")], None),
                 ([MISSED, TRAP, PLAYED], "b"), ([MISSED, TRAP], "w"), ([], None), ([PLAYED], None)):
    exs = academy.practice_exercises(ms, side=side)
    cases.append(dict(moments=ms, side=side, exs=[dict(fen=e.fen, prompt=e.prompt, solutions=e.solutions, explain=e.explain,
                                                       source=e.source, quiz=e.quiz) for e in exs]))
d = academy.PracticeDialog(academy.practice_exercises([MISSED, TRAP]))
pr = []
for i in (0, 1, 5, -3):
    d.go(i)
    pr.append([d.index, d.next_btn.isEnabled(), d.view.counter.text(), d.view.prompt.text()])
d.close()
rows.append(dict(t="practice", cases=cases, practice=pr))

wipe()
steps = academy.tour_steps()
rows.append(dict(t="tour_steps", steps=[[k, p if isinstance(p, str) else dict(fen=p.fen, prompt=p.prompt, solutions=p.solutions,
                                                                             explain=p.explain, quiz=p.quiz)] for k, p in steps]))
trace = []


def page(t):
    return dict(step=t.step, head=t.head.text(), text_hidden=t.text.isHidden(), view_hidden=t.view.isHidden(),
                show_hidden=t.show_btn.isHidden(), next_hidden=t.next_btn.isHidden(), play_hidden=t.play_btn.isHidden(),
                next_enabled=t.next_btn.isEnabled(), play=t.play_btn.text())


t = academy.TourWindow()
trace.append(page(t))
for target in (3,):
    while t.step < target:
        kind, ex = t.steps[t.step]
        if kind == "ex":
            for a in sol_clicks(ex):
                t.view.on_square(a[1])
            trace.append(dict(solved=t.view.solved, next_enabled=t.next_btn.isEnabled(), fb=t.view.feedback.text()))
        t.go(t.step + 1)
        trace.append(page(t))
t.close()
trace.append(dict(files=files()))
t2 = academy.TourWindow()
trace.append(page(t2))
while t2.step < len(t2.steps) - 1:
    kind, ex = t2.steps[t2.step]
    if kind == "ex":
        t2.view.reveal()
        trace.append(dict(solved=t2.view.solved, next_enabled=t2.next_btn.isEnabled(), fb=t2.view.feedback.text()))
    t2.go(t2.step + 1)
    trace.append(page(t2))
trace.append(dict(files=files()))
t2._done()
trace.append(dict(files=files()))
t2.close()
t3 = academy.TourWindow()
trace.append(page(t3))
t3.close()
rows.append(dict(t="tour", trace=trace))

shutil.rmtree(HOME, ignore_errors=True)
write("academy.jsonl", rows)
