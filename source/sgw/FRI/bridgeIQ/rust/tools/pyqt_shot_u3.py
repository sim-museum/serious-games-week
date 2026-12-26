#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import runpy
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
os.environ.setdefault("BIQ_SHOT_DIR", "/home/user/sgw/out/u3_shots")
src = open(os.path.join(HERE, "pyqt_shot.py")).read()

src = src.replace('''                shot(w, "pyqt_3_mid_play.png")
                done_b = True''', '''                shot(w, "pyqt_3_mid_play.png")
                done_b = True
                evaluate_shots(w, c)''')
src = src.replace('''            if done_b:
                shot(w, "pyqt_4_score.png")
            break''', '''            if done_b:
                shot(w, "pyqt_4_score.png")
                after_shots(w)
            break''')
src = src.replace("def main():", '''def top_levels(cls_name):
    return [x for x in QApplication.topLevelWidgets() if type(x).__name__ == cls_name and x.isVisible()]


def grab_widget(x, name):
    pump(0.5)
    p = os.path.join(OUT, name)
    print("saved", p, x.grab().save(p), flush=True)


def evaluate_shots(w, c):
    from ui.dialogs import EvaluateDialog
    d = EvaluateDialog(w, current_seat=c.current_seat, my_seat=Seat.SOUTH)
    d.show()
    grab_widget(d, "pyqt_u3_5_evaluate_dialog.png")
    d.close()
    w._show_hand_view(Seat.SOUTH, Seat.EAST)
    pump(1.0)
    for x in top_levels("HandEvaluationDialog"):
        grab_widget(x, "pyqt_u3_6_evaluate_result.png")
        x.close()


def after_shots(w):
    pump(1.0)
    for x in top_levels("EndOfHandDialog"):
        grab_widget(x, "pyqt_u3_1_score_dialog.png")
    grab_widget(w, "pyqt_u3_1_score_main.png")
    w._on_review()
    pump(0.5)
    dlg = w._review_dialogs[-1]
    t0 = time.time()
    while dlg.lost is None and time.time() - t0 < 120:
        pump(0.3)
    print("lost cards:", None if dlg.lost is None else len(dlg.lost), flush=True)
    dlg._go_next_dd()
    pump(0.5)
    grab_widget(dlg, "pyqt_u3_2_ddreview_first_error_dialog.png")
    grab_widget(w, "pyqt_u3_2_ddreview_first_error_main.png")
    dlg._go_card_step(26)
    pump(0.5)
    grab_widget(dlg, "pyqt_u3_3_ddreview_mid_dialog.png")
    grab_widget(w, "pyqt_u3_3_ddreview_mid_main.png")


def main():''', 1)
exec(compile(src, os.path.join(HERE, "pyqt_shot.py"), "exec"))
