#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import builtins, json, os, random, sys
OUTARG = sys.argv[1]

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REPO = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, REPO)
os.chdir("/tmp")

STYLES = ["station", "nit", "maniac", "station", "rand", "shover"]
MATCHES = [(1, 2000), (2, 1000), (3, 500)]


def bot(player, gs, god=False):
    pot = gs['pot']
    to_call = max(0, gs['current_bet'] - player.bet_in_round)
    bb = gs['bb_amount']
    st = player.style
    if st == 'station':
        return 'c', 0
    if st == 'rand':
        k = random.choice(['f', 'c', 'c', 'r'])
        if k == 'r':
            return 'r', random.randint(bb, 3 * pot + 1)
        return k, 0
    r = random.random()
    if st == 'nit':
        if to_call == 0:
            return ('r', max(bb, int(pot * 0.5))) if r < 0.1 else ('c', 0)
        if r < 0.6:
            return 'f', 0
        if r > 0.95:
            return 'r', to_call + int(pot * random.uniform(0.5, 0.75))
        return 'c', 0
    if st == 'maniac':
        if r < 0.2:
            return 'r', to_call + int(pot * random.uniform(0.6, 1.1))
        if r < 0.3 and to_call > 0:
            return 'f', 0
        return 'c', 0
    if st == 'shover':
        if r < 0.03:
            return 'r', player.stack
        if to_call > 0 and r < 0.4:
            return 'f', 0
        return 'c', 0
    raise ValueError(st)


def main(out_path):
    import pokerIQ as pk
    real_print = builtins.print
    builtins.print = lambda *a, **k: None
    pk.Player.get_bot_action = lambda self, gs, god=False: bot(self, gs, god)
    out = open(out_path, "w")
    try:
        for seed, hands in MATCHES:
            game = pk.TextModeGame()
            game.players = [pk.Player(f"P{i}", s) for i, s in enumerate(STYLES)]
            game.blind_level = 0
            game.hand_number = 0
            game.dealer_idx = len(game.players) - 1
            log = []
            game.write_log = lambda msg, include_stats=False: (
                None if msg.startswith("HAND #") or msg.startswith("====") else log.append(msg))
            for f in ("display_state", "_pause"):
                setattr(game, f, lambda *a, **k: None)
            game._input = lambda *a, **k: ""
            random.seed(seed)
            for h in range(hands):
                reset = game.players[0].stack <= 0 or sum(1 for p in game.players if p.stack > 0) < 2
                if reset:
                    game._reset_game()
                log.clear()
                level0 = game.blind_level
                stacks0 = [p.stack for p in game.players]
                game.deal_hand()
                rec = {
                    "match": seed, "h": h, "reset": reset, "dealer": game.dealer_idx,
                    "sb": game.sb_idx, "bb": game.bb_idx, "level": level0,
                    "stacks0": stacks0,
                    "hole": [" ".join(str(c) for c in p.hand) for p in game.players],
                    "board": " ".join(str(c) for c in game.board),
                    "log": list(log),
                    "stacks1": [p.stack for p in game.players],
                    "invested": [p.total_invested for p in game.players],
                    "pot": game.pot,
                }
                out.write(json.dumps(rec, separators=(",", ":")) + "\n")
    finally:
        builtins.print = real_print
        out.close()


if __name__ == "__main__":
    main(os.path.abspath(OUTARG))
