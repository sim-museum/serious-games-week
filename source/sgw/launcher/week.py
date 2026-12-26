#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import datetime
import json
import os
import glob
import subprocess
import sys
import time

from PyQt6.QtCore import Qt, QTimer
from PyQt6.QtGui import QFontDatabase
from PyQt6.QtWidgets import (QApplication, QDialog, QGridLayout, QLabel, QMessageBox, QPlainTextEdit, QPushButton,
                             QVBoxLayout, QWidget)

HERE = os.path.dirname(os.path.realpath(__file__))
SGW_ROOT = os.environ.get("SGW_ROOT") or os.path.dirname(HERE)
SGW_DAY = os.path.join(SGW_ROOT, "bin", "sgw-day")


def _sgwplay_path():
    for d in (os.path.join(SGW_ROOT, "shared", "serious-games-week"), os.path.join(SGW_ROOT, "FRI", "bridgeIQ", "bridgeIQ")):
        if os.path.isfile(os.path.join(d, "sgwplay", "lobby.py")):
            return d
    return None

LOBBY = {
    "FRI": dict(game="bridgeiq", title="bridgeIQ", seat_names=["North", "East", "South", "West"], port=7777,
                max_here=4, layout="own_screen"),
    "SAT": dict(game="juliaracer", title="julia racer", seat_names=["Car 1", "Car 2", "Car 3", "Car 4"], port=47700,
                max_here=1, layout="own_screen"),
}

def racer_log_root():
    if os.path.isdir(os.path.join(SGW_ROOT, "SAT", "racer.AppDir")):
        return os.environ.get("JR_HOME") or os.path.join(
            os.environ.get("SGW_HOME") or os.path.expanduser("~/.local/share/sgw"), "racer")
    return os.path.join(SGW_ROOT, "SAT", "jrpkg", "juliaRacer", "data")


def coach_files(root, pattern):
    return glob.glob(os.path.join(glob.escape(root), "**", pattern), recursive=True)


class Report(QDialog):
    def __init__(self, path, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Driving report: " + os.path.basename(path).replace(".coach.txt", ""))
        self.path = path
        lay = QVBoxLayout(self)
        self.text = QPlainTextEdit(self); self.text.setReadOnly(True)
        self.text.setFont(QFontDatabase.systemFont(QFontDatabase.SystemFont.FixedFont))
        with open(path, encoding="utf-8", errors="replace") as f:
            body = f.read()
        if "\nCOACH" in body:
            facts, coach = body.split("\nCOACH", 1)
            body = "COACH" + coach.rstrip() + "\n\n" + facts.strip() + "\n"
        self.text.setPlainText(body)
        lay.addWidget(self.text)
        b = QPushButton("Close"); b.clicked.connect(self.close); lay.addWidget(b, alignment=Qt.AlignmentFlag.AlignRight)
        self.resize(900, 640)


WEEK = [
    ("MON", "Monday", "pokerIQ", "Texas hold'em poker"),
    ("TUE", "Tuesday", "Vancouver Ultimate", "ultimate"),
    ("WED", "Wednesday", "Kramnik chess", "chess"),
    ("THU", "Thursday", "KaTrain", "Go"),
    ("FRI", "Friday", "bridgeIQ", "bridge"),
    ("SAT", "Saturday", "julia racer", "motor racing"),
    ("SUN", "Sunday", "Battle of Britain", "air combat, 1940"),
]


class Week(QWidget):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Serious Games Week")
        self.children_ = []
        today = datetime.date.today().weekday()
        lay = QVBoxLayout(self)
        title = QLabel("Serious Games Week")
        f = title.font(); f.setPointSize(f.pointSize() + 8); f.setBold(True); title.setFont(f)
        lay.addWidget(title, alignment=Qt.AlignmentFlag.AlignHCenter)
        grid = QGridLayout(); lay.addLayout(grid)
        for i, (code, day, game, what) in enumerate(WEEK):
            mark = "  (today)" if i == today else ""
            b = QPushButton(f"{day}{mark}\n{game}")
            b.setToolTip(what)
            b.setMinimumSize(220, 70)
            if i == today:
                bf = b.font(); bf.setBold(True); b.setFont(bf); b.setDefault(True); b.setFocus()
            b.clicked.connect(lambda _=False, c=code, g=game: self.start(c, g))
            grid.addWidget(b, i // 4, i % 4)
        note = QLabel("Any game can be played on any day.")
        lay.addWidget(note, alignment=Qt.AlignmentFlag.AlignHCenter)
        self.status = QLabel(""); lay.addWidget(self.status, alignment=Qt.AlignmentFlag.AlignHCenter)
        self.report_btn = QPushButton("Last driving report"); self.report_btn.clicked.connect(self.last_report)
        lay.addWidget(self.report_btn, alignment=Qt.AlignmentFlag.AlignHCenter)
        self.report_btn.setEnabled(bool(coach_files(racer_log_root(), "*.coach.txt")))
        self.racer_runs = []
        self.shown = set()
        self.reports_ = []
        self.timer = QTimer(self); self.timer.timeout.connect(self.watch_reports); self.timer.start(3000)

    def watch_reports(self):
        if not self.racer_runs:
            return
        root = racer_log_root()
        waiting = False
        for p, t0 in list(self.racer_runs):
            if p.poll() is None:
                continue
            new = [f for f in coach_files(root, "*.coach.txt") if os.path.getmtime(f) >= t0 and f not in self.shown]
            busy = [f for f in coach_files(root, "*.coach.log") if os.path.getmtime(f) >= t0
                    and not os.path.exists(f[:-len(".coach.log")] + ".coach.txt")]
            for f in sorted(new, key=os.path.getmtime):
                self.shown.add(f); self.open_report(f)
            ended = getattr(p, "ended_at", None) or setattr(p, "ended_at", time.time()) or p.ended_at
            if new or (not busy and time.time() - ended > 60) or time.time() - ended > 900:
                self.racer_runs.remove((p, t0))
            elif busy:
                waiting = True
        self.status.setText("The local model is writing your driving report..." if waiting else "")
        self.report_btn.setEnabled(bool(coach_files(root, "*.coach.txt")))

    def open_report(self, path):
        r = Report(path, self); r.show(); self.reports_.append(r)

    def last_report(self):
        files = coach_files(racer_log_root(), "*.coach.txt")
        if files:
            self.open_report(max(files, key=os.path.getmtime))

    def plan_for(self, code):
        if code not in LOBBY:
            return ""
        path = _sgwplay_path()
        if path is None:
            return ""
        if path not in sys.path:
            sys.path.insert(0, path)
        from sgwplay.lobby import Lobby
        from sgwplay.pads import Pads
        from sgwplay.seats import Rules
        if getattr(self, "pads_", None) is None:
            self.pads_ = Pads(self)
        name = (os.environ.get("SGW_NAME") or os.environ.get("USER") or "Player")[:12]
        dlg = Lobby(Rules(**LOBBY[code]), self, pads=self.pads_, name=name)
        if not dlg.exec():
            return None
        return dlg.plan().to_json()

    def start(self, code, game):
        plan = self.plan_for(code)
        if plan is None:
            return
        env = dict(os.environ)
        if plan:
            env["SGW_PLAN"] = plan
        try:
            p = subprocess.Popen([SGW_DAY, code], start_new_session=True, env=env)
        except OSError as e:
            QMessageBox.warning(self, "Serious Games Week", f"{game} could not start:\n{e}")
            return
        self.children_.append(p)
        if code == "SAT":
            self.racer_runs.append((p, time.time()))


def main():
    if len(sys.argv) > 1 and sys.argv[1] in ("--self-test",):
        ok = os.access(SGW_DAY, os.X_OK)
        print("sgw-day:", SGW_DAY, "ok" if ok else "MISSING")
        return 0 if ok else 1
    app = QApplication(sys.argv)
    w = Week(); w.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
