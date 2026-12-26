#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="psave_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["POKERIQ_SCREEN"] = "2560x1440"
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.chdir(tmp)

seed, hands, out_path = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]

from PyQt6.QtWidgets import QApplication, QDialog, QMessageBox, QInputDialog
from PyQt6.QtCore import QTimer

app = QApplication(sys.argv[:1])
app.setApplicationName("PokerIQ")
QDialog.exec = lambda self: 0
YES = QMessageBox.StandardButton.Yes
QMessageBox.exec = lambda self: YES
msgs = []
QMessageBox.information = staticmethod(lambda parent, title, text, *a, **k: msgs.append((title, text)) or QMessageBox.StandardButton.Ok)
QMessageBox.question = staticmethod(lambda *a, **k: YES)
asked = []
want_amount = [0]


def get_int(parent, title, label, value=0, min=0, max=0, step=1):
    asked.append({"title": title, "label": label, "value": value, "min": min, "max": max, "step": step})
    return want_amount[0], want_amount[0] > 0


QInputDialog.getInt = staticmethod(get_int)

vq = []
vnow = [0]
vseq = [0]


def sim_single_shot(ms, *rest):
    vseq[0] += 1
    vq.append((vnow[0] + int(ms), vseq[0], rest[-1]))


QTimer.singleShot = staticmethod(sim_single_shot)

import pokerIQ as P

random.seed(seed)
lineup = P._make_random_bot_lineup()
state = random.getstate()
P._make_random_bot_lineup = lambda: lineup
win = P.PokerWindow()
win._confirm_big_bet = lambda *a, **k: True
win.show()
app.processEvents()
del vq[:]
random.setstate(state)

prng = random.Random(seed * 99991 + 5)
out = open(out_path, "w")


def jd(x):
    return json.loads(json.dumps(x))


def save(tag):
    p = win._build_save_state()
    out.write(json.dumps({"k": "save", "seed": seed, "tag": tag, "payload": jd(p), "text": json.dumps(p, indent=2)}) + "\n")


def buy(tag):
    asked.clear()
    del msgs[:]
    saved = (win.players[0].stack, dict(getattr(win, "starting_stacks", {})))
    if not win._hand_in_progress:
        win.players[0].stack = prng.choice([0, 13, 150, 199, 200, 380, 5000, saved[0]])
    before = {"stack": win.players[0].stack, "blind_level": win.blind_level, "in_progress": bool(win._hand_in_progress)}
    amt = prng.choice([0, 1, 7, 50, 200, 999])
    want_amount[0] = amt
    win._menu_buy_more_chips()
    out.write(json.dumps({"k": "buy", "seed": seed, "tag": tag, "before": before, "amount": amt, "asked": list(asked),
                          "msgs": [list(m) for m in msgs], "after": {"stack": win.players[0].stack,
                          "start": getattr(win, "starting_stacks", {}).get(win.players[0].name)}}) + "\n")
    win.players[0].stack = saved[0]
    if hasattr(win, "starting_stacks"):
        win.starting_stacks.clear()
        win.starting_stacks.update(saved[1])


def pump_until_hero_or_over(prob_save):
    guard = 0
    while True:
        guard += 1
        if guard > 5000:
            raise RuntimeError("stuck")
        if vq:
            vq.sort(key=lambda t: (t[0], t[1]))
            due, _, fn = vq.pop(0)
            vnow[0] = max(vnow[0], due)
            fn()
            continue
        if win.waiting_for_human:
            nxt = getattr(win, "next_card_btn", None)
            if nxt is not None and nxt.isVisibleTo(win):
                win._on_next_card_clicked()
                continue
            if prng.random() < prob_save:
                save(f"hero_turn_street{win.street_idx}")
                buy("mid_hand")
            hero = win.players[0]
            owe = win.current_bet - hero.bet_in_round
            r = prng.random()
            if r < 0.2 and owe > 0:
                win.human_action("f", 0)
            elif r < 0.45:
                win.human_action("r", owe + prng.choice([2, 6, 20]))
            else:
                win.human_action("c", 0)
            continue
        if not win._hand_in_progress:
            return


save("fresh")
buy("fresh")
for h in range(hands):
    win.deal_hand()
    if not win._hand_in_progress and win.hand_number == 0:
        break
    pump_until_hero_or_over(0.5)
    save(f"after_hand_{h + 1}")
    buy("between_hands")
print("done", seed)
out.close()
os._exit(0)
