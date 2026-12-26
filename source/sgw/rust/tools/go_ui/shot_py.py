#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="gshot_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["KATRAIN_QT_WINDOWED"] = "1"
ROOT = os.environ.get("KATRAIN_FORK") or os.path.join(os.environ.get("SGW_ROOT", "/home/user/sgw"), "THU", "katrain-fork")
args = sys.argv[1:]
out = os.path.abspath(args.pop(0))
sys.path.insert(0, ROOT)
os.chdir(ROOT)
sgf = None
move = None
form = None
learn = None
lang = "en"
tree = False
nums = []
while args:
    a = args.pop(0)
    if a == "--sgf":
        sgf = os.path.abspath(args.pop(0))
    elif a == "--move":
        move = int(args.pop(0))
    elif a == "--tree":
        tree = True
    elif a == "--lang":
        lang = args.pop(0)
    elif a == "--form":
        form = args.pop(0)
    elif a == "--learn":
        learn = args.pop(0)
    elif a.isdigit():
        nums.append(int(a))
w_, h_ = nums[:2] if len(nums) >= 2 else (1600, 960)

sys.argv = sys.argv[:1]
from PyQt6.QtWidgets import QApplication
import katrain.qt.app as A
from katrain.core.ui_clock import use_backend
from katrain.qt.common import QtClock, init_dispatcher, load_fonts
from katrain.core.lang import i18n
from katrain.qt.widgets import retranslate_all

app = QApplication(sys.argv)
app.setApplicationName("KaTrain")
app.setStyle("Fusion")
init_dispatcher()
use_backend(QtClock())
load_fonts()
A.load_theme_overrides()
app.setPalette(A.dark_palette())
app.setStyleSheet(A.style_sheet())
k = A.KaTrainQt()
i18n.switch_lang(lang)
A.apply_font(i18n.font_name)
retranslate_all()
k.window.resize(w_, h_)
k.window.show()


class NoEngine:

    def __getattr__(self, n):
        return lambda *a, **kw: None

    config = {"max_visits": 100}

    def is_idle(self):
        return True

    def check_alive(self, *a, **kw):
        return True


k.engine = NoEngine()
k.board_gui.trainer_config = k.config("trainer")
from katrain.core.game import Game, KaTrainSGF

if sgf:
    root = KaTrainSGF.parse_file(sgf)
    k.game = Game(k, k.engine, move_tree=root, analyze_fast=False, sgf_filename=sgf)
else:
    k._do_new_game()
if move is not None:
    node = k.game.root
    for _ in range(move):
        if not node.children:
            break
        node = node.ordered_children[0]
    k.game.set_current_node(node)
k.update_state(redraw_board=True)
for _ in range(10):
    app.processEvents()
k.window.centralWidget().relayout()
for _ in range(10):
    app.processEvents()
if tree:
    import time
    k._do_toggle_sabaki_tree()
    k.window.centralWidget().relayout()
    for _ in range(10):
        time.sleep(0.05)
        app.processEvents()
    k.sabaki_tree.canvas.layout_tree(k.game.current_node)
    for _ in range(10):
        app.processEvents()
if learn:
    parts = learn.split(":")
    if parts[0] == "lesson":
        k.learn_open_lesson(int(parts[1]) - 1)
    else:
        k.learn_open_problem(parts[1], int(parts[2]) - 1)
    for _ in range(20):
        app.processEvents()
    k.window.centralWidget().relayout()
    for _ in range(10):
        app.processEvents()
if form == "lobby":
    from katrain.qt.together import RULES
    from katrain.sgwplay.lobby import Lobby
    dlg = Lobby(RULES, k.window, pads=k.pads(), name="Player")
    dlg.show()
    for _ in range(30):
        app.processEvents()
    dlg.grab().save(out)
    print("saved lobby", out, dlg.width(), dlg.height(), flush=True)
    os._exit(0)
if form:
    from katrain.qt import dialogs as D
    cls = {"report": D.GameReportDialog, "ai": D.AIDialog, "clock": D.TimerDialog, "teacher": D.TeacherDialog,
           "config": D.ConfigDialog, "newgame": D.NewGameDialog}[form]
    dlg = cls(k)
    dlg.resize(*getattr(dlg, "size_hint", (760, 700)))
    dlg.show()
    for _ in range(20):
        app.processEvents()
    dlg.grab().save(out)
    print("saved dialog", out, dlg.width(), dlg.height(), flush=True)
    os._exit(0)
k.window.grab().save(out)
print("saved", out, k.window.size().width(), k.window.size().height(), flush=True)
os._exit(0)
