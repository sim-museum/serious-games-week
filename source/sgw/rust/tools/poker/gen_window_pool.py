#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import tempfile

tmp = tempfile.mkdtemp(prefix="pwin_")
for k in ("HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"):
    os.environ[k] = tmp
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["SGW_OFF"] = "1"
os.environ["POKERIQ_SCREEN"] = "2560x1440"
SRC = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, SRC)
os.chdir(tmp)

seed = int(sys.argv[1])
hands = int(sys.argv[2])
out_path = sys.argv[3]
fixed_policy = sys.argv[4] if len(sys.argv) > 4 and sys.argv[4] != '-' else None
prefs_arg = sys.argv[5] if len(sys.argv) > 5 else ''

from PyQt6.QtWidgets import QApplication, QDialog, QMessageBox
from PyQt6.QtCore import QTimer

app = QApplication(sys.argv[:1])
app.setApplicationName("PokerIQ")
QDialog.exec = lambda self: 0
YES = QMessageBox.StandardButton.Yes
QMessageBox.exec = lambda self: YES
QMessageBox.information = staticmethod(lambda *a, **k: QMessageBox.StandardButton.Ok)
QMessageBox.question = staticmethod(lambda *a, **k: YES)

vq = []
vnow = [0]
vseq = [0]
cb_names = {}


def sim_single_shot(ms, *rest):
    fn = rest[-1]
    vseq[0] += 1
    vq.append((vnow[0] + int(ms), vseq[0], fn))


QTimer.singleShot = staticmethod(sim_single_shot)

import pokerIQ as P
P.POKER_IQ_AVAILABLE = False

random.seed(seed)
lineup = P._make_random_bot_lineup()
state = random.getstate()
P._make_random_bot_lineup = lambda: lineup
win = P.PokerWindow()
win._confirm_big_bet = lambda *a, **k: True
win.show()
app.processEvents()
del vq[:]
prefs = {}
for kv in [x for x in prefs_arg.split(',') if x]:
    k, v = kv.split('=')
    prefs[int(k)] = v
    win.bot_preferences[int(k)] = v
win.beat_defaults_unlocked = True
win._apply_bot_preferences()
random.setstate(state)

eq_trace = []


def _from_bot():
    f = sys._getframe(2)
    for _ in range(6):
        if f is None:
            return False
        if f.f_code.co_name == "get_bot_action":
            return True
        f = f.f_back
    return False


def wrap_eq(name, kind):
    orig = getattr(P, name)

    def w(*a, **k):
        if not _from_bot():
            if kind == "m":
                eq_trace.append(["m", int(k.get("iterations", a[2] if len(a) > 2 else 500)), len(a[0])])
            elif kind == "p":
                eq_trace.append(["p", int(k.get("iterations", a[3] if len(a) > 3 else 100)), len([h for h in a[1] if h])])
            else:
                eq_trace.append(["h", int(k.get("iterations", a[2] if len(a) > 2 else 100)), int(k.get("num_opponents", a[3] if len(a) > 3 else 1))])
        return orig(*a, **k)
    setattr(P, name, w)


wrap_eq("calc_equity_hidden", "h")
wrap_eq("calc_equity_perfect", "p")
wrap_eq("calc_multiway_equity", "m")

ev = []
orig_process = win.process_action


def process_action(player, idx, action, amount):
    to_call = max(0, win.current_bet - player.bet_in_round)
    ev.append(["act", idx, action, int(amount), win.pot, player.stack, to_call, win.street_idx])
    return orig_process(player, idx, action, amount)


win.process_action = process_action
orig_ebr = win.end_betting_round


def end_betting_round():
    ev.append(["street_end", win.street_idx, win.pot])
    return orig_ebr()


win.end_betting_round = end_betting_round
go = {}
orig_go = win.show_game_over


def show_game_over(winner):
    go["winner"] = winner.name
    go["stacks"] = [p.stack for p in win.players]
    return orig_go(winner)


win.show_game_over = show_game_over

POLICIES = ["caller", "foldy", "raiser", "mixed", "shover", "bust"]
prng = random.Random(seed * 1000003 + 17)


def policy_for(h):
    if fixed_policy:
        return fixed_policy
    return POLICIES[(seed + h // 20) % len(POLICIES)]


def hero_action(pol):
    hero = win.players[0]
    to_call = max(0, int(win.current_bet - hero.bet_in_round))
    stack = int(hero.stack)
    pot = int(win.pot)
    r = prng.random()
    if pol == "caller":
        return ("c", 0)
    if pol == "foldy":
        if to_call > 0 and r < 0.7:
            return ("f", 0)
        if r > 0.92:
            return ("r", to_call + 4)
        return ("c", 0)
    if pol == "raiser":
        if r < 0.5:
            return ("r", to_call + max(2, int(pot * prng.uniform(0.5, 1.5))))
        return ("c", 0)
    if pol == "shover" or pol == "bust":
        if pol == "bust" or r < 0.6:
            return ("r", stack)
        return ("c", 0)
    if r < 0.25 and to_call > 0:
        return ("f", 0)
    if r < 0.55:
        return ("r", to_call + max(2, int(pot * prng.uniform(0.3, 1.0))))
    if r < 0.6:
        return ("r", stack)
    return ("c", 0)


def next_card_visible():
    b = getattr(win, "next_card_btn", None)
    return b is not None and b.isVisibleTo(win)


class Livelock(Exception):
    pass


def pump(pol, rec):
    guard = 0
    while True:
        guard += 1
        if guard > 5000:
            raise RuntimeError("driver stuck")
        if vq:
            vq.sort(key=lambda t: (t[0], t[1]))
            due, _, fn = vq.pop(0)
            vnow[0] = max(vnow[0], due)
            nm = getattr(fn, "__name__", repr(fn))
            cb_names[nm] = cb_names.get(nm, 0) + 1
            fn()
            if len(ev) >= 2 and ev[-1][0] == "act" and ev[-1] == ev[-2]:
                raise Livelock()
            continue
        if win.waiting_for_human:
            if next_card_visible():
                ev.append(["next_card"])
                win._on_next_card_clicked()
                continue
            a, amt = hero_action(pol)
            hero = win.players[0]
            if a == "f" and win.current_bet - hero.bet_in_round <= 0:
                a, amt = "c", 0
            ev.append(["hero", a, int(amt)])
            win.human_action(a, amt)
            continue
        if not win._hand_in_progress:
            return


def peek_next():
    st = random.getstate()
    v = random.random()
    random.setstate(st)
    return repr(v)


out = open(out_path, "w")
out.write(json.dumps({"seed": seed, "lineup": [[p.name, p.style] for p in win.players], "unlock": True, "prefs": prefs}) + "\n")
n_hand = 0
stop = False
while n_hand < hands and not stop:
    n_hand += 1
    pol = policy_for(n_hand)
    del ev[:]
    del eq_trace[:]
    go.clear()
    pre_dealer = win.dealer_idx
    pre_stacks = [p.stack for p in win.players]
    hero_bust = win.players[0].stack <= 0
    win.deal_hand()
    rec = {"k": "hand", "n": n_hand, "pol": pol, "dealer_before": pre_dealer, "stacks_before": pre_stacks}
    if not win._hand_in_progress and win.hand_number == 0 and hero_bust:
        rec["k"] = "reset"
        rec["why"] = "hero_busted"
        rec["stacks"] = [p.stack for p in win.players]
        rec["rng"] = peek_next()
        rec["eq"] = list(eq_trace)
        out.write(json.dumps(rec) + "\n")
        out.flush()
        continue
    rec["lineup"] = [[p.name, p.style] for p in win.players]
    rec["hole"] = [[str(c) for c in p.hand] for p in win.players]
    rec["hand_number"] = win.hand_number
    rec["blind_level_dealt"] = win.blind_level
    try:
        pump(pol, rec)
    except Livelock:
        rec["k"] = "livelock"
        rec["events"] = list(ev)
        rec["eq"] = list(eq_trace)
        rec["rng"] = peek_next()
        rec["stacks"] = [p.stack for p in win.players]
        out.write(json.dumps(rec) + "\n")
        out.flush()
        break
    rec["events"] = list(ev)
    rec["eq"] = list(eq_trace)
    rec["board"] = [str(c) for c in win.board]
    rec["pots"] = [[b["label"], b["amount"], b["winners"], b["uncalled"]] for b in win.last_pot_breakdown]
    rec["stacks"] = go["stacks"] if go else [p.stack for p in win.players]
    rec["dealer"] = win.dealer_idx
    rec["blind_level"] = win.blind_level
    rec["spect"] = bool(win._hero_folded_spectating)
    rec["rng"] = peek_next()
    if go:
        rec["game_over"] = go["winner"]
    out.write(json.dumps(rec) + "\n")
    out.flush()
print("done", seed, n_hand, cb_names)
sys.stdout.flush()
os._exit(0)
