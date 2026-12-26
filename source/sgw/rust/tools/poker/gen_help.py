#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="phelp_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.chdir(tmp)

from PyQt6.QtWidgets import QApplication, QDialog, QTextEdit

app = QApplication(sys.argv[:1])
QDialog.show = lambda self: None
cap = []
orig = QTextEdit.setHtml


def rec(self, html):
    orig(self, html)
    cap.append({"html": html, "plain": self.toPlainText()})


QTextEdit.setHtml = rec
import pokerIQ as P

win = P.PokerWindow()
win.show_help()
win.show_about()
help_, about = cap[-2], cap[-1]
print(json.dumps({"help": help_, "about": about}, ensure_ascii=False, indent=1))
sys.stdout.flush()
os._exit(0)
