#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys
import types

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
os.chdir("/tmp")
import pokerIQ as pk

assert pk.POKER_IQ_AVAILABLE


def table(seed, variant):
    random.seed(seed + 1000 * variant)
    lineup = [("Hero (You)", "human")] + list(pk._make_random_bot_lineup())
    players = [pk.Player(n, s) for n, s in lineup]
    prefs = {}
    if variant == 1:
        prefs = {2: "shark", 4: "piq_improved_equity"}
    if variant == 2:
        prefs = {1: "piq_basic_equity"}
    me = types.SimpleNamespace(players=players, bot_preferences=dict(prefs), randomize_bots_enabled=True,
                               beat_defaults_unlocked=True,
                               original_player_info={i: (p.name, p.style) for i, p in enumerate(players)})
    me._apply_bot_preferences = types.MethodType(pk.PokerWindow._apply_bot_preferences, me)
    me._apply_bot_preferences()
    return me, lineup, prefs


out = open(sys.argv[1], "w")
for variant in range(3):
    for seed in range(1, 61):
        me, lineup, prefs = table(seed, variant)
        random.seed(seed)
        pk.PokerWindow._maybe_randomize_bots_for_game(me)
        rec = {"seed": seed, "variant": variant, "lineup": lineup, "prefs0": {str(k): v for k, v in prefs.items()},
               "prefs": {str(k): v for k, v in sorted(me.bot_preferences.items())},
               "names": [p.name for p in me.players], "styles": [p.style for p in me.players],
               "engine": [p.piq_bot_adapter is not None for p in me.players],
               "next": random.random()}
        out.write(json.dumps(rec, separators=(",", ":")) + "\n")
out.close()
