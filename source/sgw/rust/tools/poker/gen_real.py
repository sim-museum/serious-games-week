#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import builtins, json, os, random, sys, tempfile

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REPO = "/home/user/sgw/MON/pokerIQ"
sys.path.insert(0, REPO)
os.chdir("/tmp")

NAMES = {"tight": "Tight Tim", "loose": "Loose Bruce", "aggressive": "Aggro Angela", "shark": "Sharkey Steve",
         "tom": "Fluid Fiona", "exploit": "Exploit Eli", "icm": "ICM Ian", "optimal": "Optimal Olivia",
         "station": "Station Stan"}

REAL = {
    1: (1000, ["tight", "loose", "aggressive", "shark", "tom", "exploit"]),
    2: (1000, ["station", "optimal", "icm", "tight", "shark", "exploit"]),
    3: (1000, ["icm", "aggressive", "tom", "loose", "optimal", "station"]),
    4: (1000, None),
}
STATS = {
    5: (500, ["icm", "tight", "station", "aggressive", "tom", "shark"]),
    6: (500, ["optimal", "exploit", "loose", "shark", "aggressive", "icm"]),
}


def main(mode, match, out_path):
    import pokerIQ as pk
    table = REAL if mode == "real" else STATS
    hands, styles = table[int(match)]
    real_print = builtins.print
    builtins.print = lambda *a, **k: None
    out = open(out_path, "w")
    logfile = tempfile.mktemp(prefix="piq_stats_", suffix=".txt")
    try:
        game = pk.TextModeGame()
        random.seed(int(match))
        if styles is None:
            lineup = [(NAMES["exploit"], "exploit")] + list(pk._make_random_bot_lineup())
        else:
            lineup = [(NAMES[s], s) for s in styles]
        game.players = [pk.Player(n, s) for n, s in lineup]
        game.blind_level = 0
        game.hand_number = 0
        game.dealer_idx = len(game.players) - 1
        log = []
        game.log_filename = logfile
        orig_write = pk.TextModeGame.write_log

        def write_log(msg, include_stats=False):
            if msg.startswith("HAND #") or msg.startswith("===="):
                return
            log.append(msg)
            if include_stats and mode == "stats":
                open(logfile, "w").close()
                orig_write(game, msg, True)
                text = open(logfile).read()
                head = msg + "\n"
                assert text.startswith(head)
                log.append(text[len(head):])
        game.write_log = write_log
        for f in ("display_state", "_pause"):
            setattr(game, f, lambda *a, **k: None)
        game._input = lambda *a, **k: ""
        for h in range(hands):
            reset = game.players[0].stack <= 0 or sum(1 for p in game.players if p.stack > 0) < 2
            if reset:
                game._reset_game()
            log.clear()
            level0 = game.blind_level
            stacks0 = [p.stack for p in game.players]
            game.deal_hand()
            rec = {
                "match": int(match), "h": h, "reset": reset, "dealer": game.dealer_idx,
                "sb": game.sb_idx, "bb": game.bb_idx, "level": level0, "stacks0": stacks0,
                "hole": [" ".join(str(c) for c in p.hand) for p in game.players],
                "board": " ".join(str(c) for c in game.board),
                "log": list(log),
                "stacks1": [p.stack for p in game.players],
                "invested": [p.total_invested for p in game.players],
                "pot": game.pot,
            }
            if h == 0:
                rec["lineup"] = [list(x) for x in lineup]
            out.write(json.dumps(rec, separators=(",", ":")) + "\n")
    finally:
        builtins.print = real_print
        out.close()
        if os.path.exists(logfile):
            os.remove(logfile)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], os.path.abspath(sys.argv[3]))
