# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os, random, sys
ROOT = "/home/user/sgw/WED/kramnikChess"
sys.dont_write_bytecode = True
sys.path.insert(0, ROOT); sys.path.insert(0, os.path.join(ROOT, "tools"))
from kramnikchess.personalities import by_name, Personality, LADDER
from kramnikchess.uci_engine import PersonalityEngine
import uci_match as U

games, nodes = int(sys.argv[1]), int(sys.argv[2])
anchor = U.Engine("fsf%d: engine/fairy-stockfish-kramnik | VariantPath=engine/kramnik.ini;UCI_Variant=kramnik;Threads=1;Hash=16 | nodes %d" % (nodes, nodes))
people = by_name()
for name in sys.argv[3:]:
    p = people[name] if name in people else Personality(name, int(name[1:]))
    print("%s: rating %s, effective %s, nodes %s, total randomness %s, blunder %.3f, kansas %s, options %s" % (
        name, p.rating, p.effective_rating(), p.search_nodes(), p.total_randomness(), p.blunder_rate(),
        getattr(p, "kansas", 0), p.engine_options()), flush=True)
    class A:
        def __init__(s): s.e, s.name = PersonalityEngine(p, seed=11), name
        def best(s, moves): return s.e.choose(moves)
        def new_game(s): s.e.new_game()
    a = A()
    rnd, score = random.Random(7), 0.0
    self_caps = 0
    for g in range(games):
        if g % 2 == 0:
            start = U.opening(rnd)
        a.new_game(); anchor.new_game()
        moves = []
        rw = U.play(a, anchor, start, moves) if g % 2 == 0 else U.play(anchor, a, start, moves)
        score += rw if g % 2 == 0 else 1 - rw
    d, ci = U.elo(score / games, games)
    print("%s vs fsf@%d nodes: %.1f / %d (%.0f%%), Elo vs the anchor %+.0f +/- %.0f -> about %.0f" % (
        name, nodes, score, games, 100 * score / games, d, ci, dict(LADDER).get(nodes, 0) + d if nodes in dict(LADDER) else d), flush=True)
