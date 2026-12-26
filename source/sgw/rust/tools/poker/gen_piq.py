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
         "station": "Station Stan", "piq_basic_equity": "Equity Eddie", "piq_improved_equity": "Savvy Sarah",
         "piq_external_engine": "Engine Emma"}
MATCHES = {
    7: (300, ["piq_basic_equity", "piq_improved_equity", "tight", "loose", "shark", "piq_basic_equity"]),
    8: (300, ["piq_improved_equity", "piq_basic_equity", "aggressive", "piq_improved_equity", "tom", "icm"]),
    9: (300, ["piq_improved_equity", "optimal", "piq_basic_equity", "exploit", "piq_improved_equity", "station"]),
}


def piq_base(match):
    return 5000 + 10 * int(match)


def main(match, out_path):
    import pokerIQ as pk
    from poker_iq.bots import base_bot
    hands, styles = MATCHES[int(match)]
    real_print = builtins.print
    builtins.print = lambda *a, **k: None
    base = piq_base(match)
    orig_init = base_bot.BaseBot.__init__

    def seeded_init(self, *a, **k):
        orig_init(self, *a, **k)
        self.rng = random.Random(base + self.seat)
    base_bot.BaseBot.__init__ = seeded_init
    out = open(out_path, "w")
    logfile = tempfile.mktemp(prefix="piq_log_", suffix=".txt")
    try:
        game = pk.TextModeGame()
        random.seed(int(match))
        lineup, seen = [], set()
        for i, s in enumerate(styles):
            n = NAMES[s] if NAMES[s] not in seen else "%s (#%d)" % (NAMES[s], i + 1)
            seen.add(n)
            lineup.append((n, "tight" if s.startswith("piq_") else s))
        game.players = [pk.Player(n, s) for n, s in lineup]
        for i, s in enumerate(styles):
            if s.startswith("piq_"):
                game.players[i].set_piq_bot(s, i)
                assert game.players[i].piq_bot_adapter is not None
        game.blind_level = 0
        game.hand_number = 0
        game.dealer_idx = len(game.players) - 1
        log = []
        game.log_filename = logfile

        def write_log(msg, include_stats=False):
            if msg.startswith("HAND #") or msg.startswith("===="):
                return
            log.append(msg)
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
                rec["bots"] = styles
                rec["piq_base"] = base
            out.write(json.dumps(rec, separators=(",", ":")) + "\n")
    finally:
        builtins.print = real_print
        out.close()
        if os.path.exists(logfile):
            os.remove(logfile)


if __name__ == "__main__":
    main(sys.argv[1], os.path.abspath(sys.argv[2]))
