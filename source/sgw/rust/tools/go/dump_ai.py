# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import copy
import glob
import json
import os
import random
from types import SimpleNamespace

from common import *
import katrain.core.ai as ai
import katrain.core.constants as C
from katrain.core.ai import STRATEGY_REGISTRY, ai_rank_estimation, ai_should_resign, generate_ai_move, position_hopeless

NODES = 40
RESP = os.path.join(HERE, "responses")
DEFAULTS = json.load(open(os.path.join(KATRAIN, "katrain", "config.json")))["ai"]

SIMPLE = dict(DEFAULTS["ai:simple"])
STRATS = [
    C.AI_DEFAULT, C.AI_HANDICAP, C.AI_ANTIMIRROR, C.AI_JIGO, C.AI_SCORELOSS, C.AI_SIMPLE_OWNERSHIP, C.AI_SETTLE_STONES,
    C.AI_POLICY, C.AI_WEIGHTED, C.AI_PICK, C.AI_RANK, C.AI_INFLUENCE, C.AI_TERRITORY, C.AI_LOCAL, C.AI_TENUKI, C.AI_HUMAN,
    C.AI_PRO,
]


def variants():
    d = DEFAULTS
    v = {
        C.AI_DEFAULT: [{}],
        C.AI_ANTIMIRROR: [{}],
        C.AI_HANDICAP: [d[C.AI_HANDICAP], {"automatic": False, "pda": 1.5}, {"automatic": False, "pda": -2}, {"automatic": True, "pda": 0}, {}],
        C.AI_JIGO: [d[C.AI_JIGO], {"target_score": -3}, {"target_score": 8.25}, {}],
        C.AI_SCORELOSS: [d[C.AI_SCORELOSS], {"strength": 0.0}, {"strength": 1}, {"strength": 0.5}, {}],
        C.AI_POLICY: [d[C.AI_POLICY], {"opening_moves": 0}, {"opening_moves": 50}, {}],
        C.AI_SIMPLE_OWNERSHIP: [
            SIMPLE,
            {"max_points_lost": 5, "settled_weight": 2.0, "opponent_fac": -1, "min_visits": 1, "attach_penalty": -1.0, "tenuki_penalty": 3},
            {"max_points_lost": 0.1, "settled_weight": 0.25, "opponent_fac": 1.0, "min_visits": 9, "attach_penalty": 5.0, "tenuki_penalty": -1.0},
            {"max_points_lost": 1.75, "settled_weight": 1.0, "opponent_fac": 0.5},
        ],
        C.AI_WEIGHTED: [
            d[C.AI_WEIGHTED],
            {"weaken_fac": 0.5, "pick_override": 0, "lower_bound": 0.0},
            {"weaken_fac": 3, "pick_override": 0.5, "lower_bound": 0.05},
            {"weaken_fac": 2, "pick_override": 1, "lower_bound": 0.001},
            {"weaken_fac": 0, "pick_override": 1.0, "lower_bound": 0.0},
            {},
        ],
        C.AI_PICK: [
            d[C.AI_PICK],
            {"pick_override": 0.5, "pick_n": 0, "pick_frac": 0.0},
            {"pick_override": 0.99, "pick_n": 25, "pick_frac": 1.0},
            {"pick_override": 0, "pick_n": 3, "pick_frac": 0.1, "pick_override_two": 0.7},
            {"pick_override": 0.9},
            {"pick_override": 0.9, "pick_frac": None},
        ],
        C.AI_RANK: [d[C.AI_RANK], {"kyu_rank": 15}, {"kyu_rank": -2}, {"kyu_rank": 8}, {"kyu_rank": 1.5}, {}],
        C.AI_INFLUENCE: [
            d[C.AI_INFLUENCE],
            {"pick_override": 0.5, "pick_n": 1, "pick_frac": 0.1, "threshold": 3, "line_weight": 2, "endgame": 0.05},
            {"pick_override": 0, "pick_n": 5, "pick_frac": 0.5, "threshold": 2.5, "line_weight": 0.5, "endgame": 0.4},
            {"pick_override": 0.5, "pick_n": 5, "pick_frac": 0.3, "threshold": 4, "line_weight": 0, "endgame": 0.4},
            {"pick_override": 0.5, "pick_n": 5, "pick_frac": 0.3, "threshold": 4.0, "line_weight": 3.0},
        ],
        C.AI_TERRITORY: [
            d[C.AI_TERRITORY],
            {"pick_override": 0.5, "pick_n": 1, "pick_frac": 0.1, "threshold": 3, "line_weight": 2, "endgame": 0.05},
            {"pick_override": 0, "pick_n": 5, "pick_frac": 0.5, "threshold": 2.5, "line_weight": 0.5, "endgame": 0.4},
            {"pick_override": 0.5, "pick_n": 5, "pick_frac": 0.3, "threshold": 4, "line_weight": 0.0, "endgame": 0.4},
        ],
        C.AI_LOCAL: [
            d[C.AI_LOCAL],
            {"pick_override": 0.5, "stddev": 3, "pick_n": 5, "pick_frac": 0.2, "endgame": 0.05},
            {"pick_override": 0.0, "stddev": 0.5, "pick_n": 0, "pick_frac": 0.0, "endgame": 0.3},
            {"pick_override": 0.5, "stddev": 0, "pick_n": 5, "pick_frac": 0.2, "endgame": 0.5},
            {"pick_override": 0.5, "stddev": 2.0, "pick_n": 5, "pick_frac": 0.2},
        ],
        C.AI_TENUKI: [
            d[C.AI_TENUKI],
            {"pick_override": 0.5, "stddev": 3, "pick_n": 5, "pick_frac": 0.2, "endgame": 0.05},
            {"pick_override": 0.0, "stddev": 10.0, "pick_n": 0, "pick_frac": 0.0, "endgame": 0.3},
            {"pick_override": 0.5, "stddev": 0.0, "pick_n": 5, "pick_frac": 0.2, "endgame": 0.5},
        ],
        C.AI_HUMAN: [d[C.AI_HUMAN], {"human_kyu_rank": -2, "modern_style": True}, {"human_kyu_rank": 5.5, "modern_style": 1}, {"human_kyu_rank": 6.5, "modern_style": False}, {"human_kyu_rank": 0, "modern_style": True}, {}],
        C.AI_PRO: [d[C.AI_PRO], {"pro_year": 1990.5}, {"pro_year": 2020}, {}],
    }
    v[C.AI_SETTLE_STONES] = v[C.AI_SIMPLE_OWNERSHIP]
    return v


VARIANTS = variants()

def perturb(ana, mode, r):
    pol = ana["policy"]
    if mode in (1, 7) and pol:
        ana["policy"] = [p * (r.random() * 2) if p > 0 else p for p in pol]
    if mode == 2 and pol:
        ana["policy"] = [p * 0.5 if p > 0 else p for p in pol]
        ana["policy"][-1] = 0.3 + 0.4 * r.random()
    if mode in (3, 7):
        for m in ana["moves"].values():
            m["scoreLead"] = m["scoreLead"] + (r.random() - 0.5) * 6
            m["winrate"] = min(1.0, max(0.0, m["winrate"] + (r.random() - 0.5) * 0.2))
            m["visits"] = int(r.random() * 20) + 1
            if r.random() < 0.1 and "ownership" in m:
                del m["ownership"]
        if ana["root"] is not None:
            ana["root"]["scoreLead"] = ana["root"]["scoreLead"] + (r.random() - 0.5) * 4
    if mode == 4:
        ana["moves"] = {}
    if mode == 5:
        ana["policy"] = None


def stub_answer(resp_text, seed):
    a = json.loads(resp_text)
    r2 = random.Random(seed * 131 + 3)
    if seed % 5 == 0:
        r2.shuffle(a["moveInfos"])
    a["rootInfo"]["scoreLead"] = a["rootInfo"]["scoreLead"] + (r2.random() - 0.5) * 8
    a["rootInfo"]["winrate"] = min(1.0, max(0.0, a["rootInfo"]["winrate"] + (r2.random() - 0.5) * 0.3))
    hp = list(a["policy"])
    if seed % 7 == 0:
        hp = [x * (r2.random() * 2) if x > 0 else x for x in hp]
    a["humanPolicy"] = hp
    mod = seed % 19
    if mod == 0:
        return None
    if mod == 1:
        a["moveInfos"] = []
    if mod == 2:
        del a["humanPolicy"]
    return a


class StubEngine:
    query_generation = 0

    def __init__(self):
        self.answer = None
        self.last = None

    def request_analysis(self, node, callback, error_callback=None, priority=0, ownership=None, extra_settings=None, include_policy=True, **kw):
        self.last = [extra_settings, ownership, include_policy]
        if self.answer is None:
            error_callback("stub failure")
        else:
            callback(copy.deepcopy(self.answer), False)

    def check_alive(self, exception_if_dead=False):
        return True


ERRORS = []


def install_log():
    katrain().log = lambda message, level=C.OUTPUT_INFO: ERRORS.append(message) if level == C.OUTPUT_ERROR else None


def load_games():
    games = []
    for rf in sorted(glob.glob(os.path.join(RESP, "rec_*.jsonl"))):
        events = [json.loads(l) for l in open(rf)]
        names = []
        for e in events:
            if e["f"] not in names:
                names.append(e["f"])
        for name in names:
            root = load(os.path.join(CORPUS, name))
            g = new_base_game(root)
            nodes = root.nodes_in_tree[:NODES]
            final = {}
            for e in events:
                if e["f"] != name:
                    continue
                n = nodes[e["node"]]
                refine = Move.from_gtp(e["refine"], player=n.next_player) if e["refine"] else None
                n.set_analysis(json.loads(e["resp"]), refine, e["alt"], e["roi"], e["partial"])
                if not e["partial"] and e["refine"] is None and not e["alt"] and e["roi"] is None:
                    final[e["node"]] = e["resp"]
            games.append((name, g, nodes, final))
    return games


def decide(game, node, strat, settings, seed, stub, resp_text):
    ERRORS.clear()
    random.seed(seed)
    stub.answer = stub_answer(resp_text, seed) if resp_text else None
    stub.last = None
    game.set_current_node(node)
    row = {}
    try:
        strategy = STRATEGY_REGISTRY[strat](game, settings)
        move, thoughts = strategy.generate_move()
        row["mv"] = move.gtp()
        row["h"] = fnv1a(thoughts)
        row["tl"] = len(thoughts)
        row["_th"] = thoughts
    except Exception as e:
        row["x"] = f"{type(e).__name__}: {e}"
    row["rng"] = random.random()
    row["er"] = list(ERRORS)
    row["rq"] = json.dumps(stub.last) if stub.last is not None else None
    return row


def main():
    install_log()
    games = load_games()
    stub = StubEngine()
    rows = []
    counts = {}
    gi = 0
    nd = 0
    for name, game, nodes, final in games:
        game.engines = {"B": stub, "W": stub}
        for i, node in enumerate(nodes):
            if not node.analysis_complete or i not in final:
                continue
            for si, strat in enumerate(STRATS):
                vs = VARIANTS[strat]
                for pm_kind in (0, 1):
                    pm = 0 if pm_kind == 0 else 1 + (gi + si) % 7
                    vi = (gi * 5 + si * 3 + pm_kind * 7 + i) % len(vs)
                    seed = (gi * 1000003 + i * 9176 + si * 101 + pm_kind) % (2**31)
                    saved = copy.deepcopy(node.analysis)
                    if pm:
                        perturb(node.analysis, pm, random.Random(seed * 31 + 7))
                    row = decide(game, node, strat, vs[vi], seed, stub, final[i])
                    node.analysis = saved
                    th = row.pop("_th", None)
                    row.update({"t": "d", "g": name, "n": i, "s": strat, "v": vi, "seed": seed, "pm": pm})
                    if th is not None and gi % 3 == 0 and i % 4 == 0:
                        row["th"] = th
                    rows.append(row)
                    counts[strat] = counts.get(strat, 0) + 1
                    gi += 1
            nd += 1
    print("decisions", len(rows), "complete nodes", nd)
    print({k: v for k, v in sorted(counts.items())})
    print("errors", sum(1 for r in rows if "x" in r), "logged", sum(1 for r in rows if r["er"]))

    play_rows = []
    for name, game, nodes, final in games:
        game.engines = {"B": stub, "W": stub}
        done = 0
        for i, node in enumerate(nodes):
            if not node.analysis_complete or i not in final or done >= 14:
                continue
            for strat in (C.AI_DEFAULT, C.AI_RANK, C.AI_WEIGHTED, C.AI_HUMAN, C.AI_HANDICAP):
                seed = 77 + i * 13 + done
                ERRORS.clear()
                random.seed(seed)
                stub.answer = stub_answer(final[i], seed)
                game.set_current_node(node)
                before = len(node.children)
                r = {"t": "p", "g": name, "n": i, "s": strat, "seed": seed}
                try:
                    mv, played = generate_ai_move(game, strat, VARIANTS[strat][0])
                    r["mv"] = None if mv is None else mv.gtp()
                    r["pl"] = None if played is None else [played.depth, played.ai_thoughts and fnv1a(played.ai_thoughts), played.move.gtp()]
                    r["cur"] = game.current_node is played
                except Exception as e:
                    r["x"] = f"{type(e).__name__}: {e}"
                r["er"] = list(ERRORS)
                r["rng"] = random.random()
                r["nc"] = [before, len(node.children)]
                play_rows.append(r)
                game.set_current_node(node)
            done += 1
    rows += play_rows
    print("play rows", len(play_rows))

    rank_rows = []
    sweeps = []
    for strat in STRATS + ["ai:foo"]:
        for s in VARIANTS.get(strat, [{}]):
            sweeps.append((strat, s))
    for k, _ in C.AI_OPTION_VALUES["kyu_rank"]:
        sweeps.append((C.AI_RANK, {"kyu_rank": k}))
    for k, _ in C.AI_OPTION_VALUES["human_kyu_rank"]:
        sweeps.append((C.AI_HUMAN, {"human_kyu_rank": k}))
    for x in C.AI_OPTION_VALUES["strength"]:
        sweeps.append((C.AI_SCORELOSS, {"strength": x}))
    for x in C.AI_OPTION_VALUES["weaken_fac"]:
        sweeps.append((C.AI_WEIGHTED, {"weaken_fac": x}))
    for strat in (C.AI_PICK, C.AI_LOCAL, C.AI_TENUKI, C.AI_TERRITORY, C.AI_INFLUENCE):
        for pf in C.AI_OPTION_VALUES["pick_frac"]:
            for pn in C.AI_OPTION_VALUES["pick_n"]:
                sweeps.append((strat, {"pick_frac": pf, "pick_n": pn}))
    for strat, s in sweeps:
        r = {"t": "r", "s": strat, "st": s}
        try:
            r["v"] = float(ai_rank_estimation(strat, s))
        except Exception as e:
            r["x"] = f"{type(e).__name__}: {e}"
        rank_rows.append(r)
    rows += rank_rows
    print("rank rows", len(rank_rows))

    rs = 0
    pos = 0
    for path in corpus_files():
        name = corpus_name(path)
        try:
            root = load(path)
            game = new_base_game(root)
        except Exception:
            rows.append({"t": "rs", "g": name, "skip": True})
            continue
        try:
            line = [root]
            while line[-1].children:
                line.append(line[-1].children[0])
            r = random.Random(zlib_crc(name))
            c = r.randint(5, max(6, len(line)))
            loser = r.choice("BW")
            for k, n in enumerate(line):
                if r.random() < 0.05:
                    continue
                if k >= c and r.random() < 0.9:
                    if loser == "B":
                        wr, sl = r.random() * 0.05, -(10 + r.random() * 30)
                    else:
                        wr, sl = 1 - r.random() * 0.05, 10 + r.random() * 30
                else:
                    wr, sl = 0.2 + 0.6 * r.random(), (r.random() - 0.5) * 20
                n.analysis["root"] = {"winrate": wr, "scoreLead": sl, "visits": 10}
            res = ""
            for k, n in enumerate(line):
                a = ai_should_resign(game, n, False)
                b = ai_should_resign(game, n, k % 5 == 0)
                game.current_node = n
                c2 = ai_should_resign(game)
                res += "".join("1" if x else "0" for x in (a, b, c2, position_hopeless(n, "B"), position_hopeless(n, "W")))

        except Exception:
            rows.append({"t": "rs", "g": name, "skip": True})
            continue
        rs += res.count("1")
        pos += 1
        rows.append({"t": "rs", "g": name, "res": res})
    print("resign games", pos, "ones", rs)
    write_jsonl("ai.jsonl", rows)
    json.dump({k: v for k, v in VARIANTS.items()}, open(os.path.join(GOLDEN, "ai_settings.json"), "w"), indent=0)


def zlib_crc(name):
    import zlib

    return zlib.crc32(name.encode())


if __name__ == "__main__":
    main()
