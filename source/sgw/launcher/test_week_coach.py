#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import tempfile
import time
import unittest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from PyQt6.QtWidgets import QApplication

import week

app = QApplication.instance() or QApplication([])


class FakeProc:
    def __init__(self):
        self.code = None
        self.pid = 0

    def poll(self):
        return self.code


class CoachReportTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self._root = week.racer_log_root
        week.racer_log_root = lambda: self.root
        self.procs = []
        self._popen = week.subprocess.Popen
        week.subprocess.Popen = lambda argv, **kw: (self.procs.append(FakeProc()) or self.procs[-1])
        self.w = week.Week()
        self.w.plan_for = lambda code: ""

    def tearDown(self):
        week.subprocess.Popen = self._popen
        week.racer_log_root = self._root
        self.tmp.cleanup()

    def test_report_after_a_session(self):
        self.assertFalse(self.w.report_btn.isEnabled(), "no report yet")
        self.w.start("SAT", "julia racer")
        self.assertEqual(len(self.w.racer_runs), 1)
        d = os.path.join(self.root, "THU", "data", "juliaracer"); os.makedirs(d)
        base = os.path.join(d, "lotus49_zandvoort 2026-12-01 10-00-00")
        self.w.watch_reports()
        self.assertEqual(self.w.status.text(), "", "still driving: nothing said")
        self.procs[0].code = 0
        open(base + ".coach.log", "w").close()
        self.w.watch_reports()
        self.assertIn("writing your driving report", self.w.status.text())
        with open(base + ".coach.txt", "w") as f:
            f.write("GAME: julia racer\nBest lap: lap 2 in 1:57.474.\n\nCOACH (local model m)\nSession: a good session.\n")
        self.w.watch_reports()
        self.assertEqual(len(self.w.reports_), 1, "the report opened")
        txt = self.w.reports_[0].text.toPlainText()
        self.assertTrue(txt.startswith("COACH"), txt[:40])
        self.assertIn("Best lap: lap 2", txt)
        self.assertEqual(self.w.racer_runs, [])
        self.assertEqual(self.w.status.text(), "")
        self.assertTrue(self.w.report_btn.isEnabled())
        self.w.last_report()
        self.assertEqual(len(self.w.reports_), 2, "Last driving report reopens it")

    def test_old_reports_are_not_reopened_and_other_games_not_watched(self):
        d = os.path.join(self.root, "x"); os.makedirs(d)
        old = os.path.join(d, "old.coach.txt"); open(old, "w").write("facts\n")
        os.utime(old, (time.time() - 3600, time.time() - 3600))
        self.w.start("FRI" if "FRI" not in week.LOBBY else "WED", "game")
        self.assertEqual(self.w.racer_runs, [], "only racer sessions are watched")
        self.w.start("SAT", "julia racer"); self.procs[-1].code = 0
        self.w.watch_reports()
        self.assertEqual(self.w.reports_, [], "a report from before the session is not opened")


if __name__ == "__main__":
    unittest.main(verbosity=1)
