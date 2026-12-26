#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import unittest

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from PyQt6.QtWidgets import QApplication

import week

app = QApplication.instance() or QApplication([])
sys.path.insert(0, week._sgwplay_path())
from sgwplay import lobby as lobby_mod
from sgwplay.seats import Plan


class Started(list):
    def __call__(self, argv, **kw):
        self.append((argv, kw.get("env") or {}))

        class P:
            pid = 0
        return P()


class WeekTests(unittest.TestCase):
    def setUp(self):
        self.started = Started()
        self._popen = week.subprocess.Popen
        week.subprocess.Popen = self.started
        self._exec = lobby_mod.Lobby.exec
        self.w = week.Week()

    def tearDown(self):
        week.subprocess.Popen = self._popen
        lobby_mod.Lobby.exec = self._exec
        self.w.close()

    def test_bridge_goes_through_the_lobby(self):
        seen = {}

        def accept(dlg):
            seen["rules"] = dlg.rules if hasattr(dlg, "rules") else None
            dlg.mode_buttons["host"].setChecked(True)
            return 1
        lobby_mod.Lobby.exec = accept
        self.w.start("FRI", "bridgeIQ")
        self.assertEqual(len(self.started), 1)
        argv, env = self.started[0]
        self.assertEqual(argv[1:], ["FRI"])
        plan = Plan.from_json(env["SGW_PLAN"])
        self.assertEqual(plan.game, "bridgeiq")
        self.assertEqual(plan.mode, "host")
        self.assertEqual(len(plan.seats), 4)

    def test_closed_lobby_starts_nothing(self):
        lobby_mod.Lobby.exec = lambda dlg: 0
        self.w.start("FRI", "bridgeIQ")
        self.assertEqual(self.started, [])

    def test_other_games_start_as_before(self):
        lobby_mod.Lobby.exec = lambda dlg: self.fail("no lobby for this game yet")
        self.w.start("SUN", "Battle of Britain")
        self.assertEqual(len(self.started), 1)
        self.assertNotIn("SGW_PLAN", self.started[0][1])

    def test_rules_match_the_game(self):
        src = open(os.path.join(week.SGW_ROOT, "FRI", "bridgeIQ", "bridgeIQ", "ui", "together.py")).read()
        r = week.LOBBY["FRI"]
        self.assertIn('Rules("%s", "%s", %s, DEFAULT_PORT, max_here=%d,' % (
            r["game"], r["title"], json.dumps(r["seat_names"]), r["max_here"]), src)
        self.assertIn("DEFAULT_PORT = %d" % r["port"], src)
        self.assertIn('layout="%s"' % r["layout"], src)

    def test_racer_rules_match_the_game(self):
        src = open(os.path.join(week.SGW_ROOT, "SAT", "jrpkg", "juliaRacer", "demo", "native", "juliaRacer.py")).read()
        r = week.LOBBY["SAT"]
        self.assertIn("NET_PORT_DEFAULT = %d" % r["port"], src)
        self.assertIn('"game": "%s"' % r["game"], src)
        self.assertEqual(r["max_here"], 1)


if __name__ == "__main__":
    unittest.main()
