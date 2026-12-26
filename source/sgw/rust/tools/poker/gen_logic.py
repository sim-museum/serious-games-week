#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import re
import struct
import sys
import tempfile
import datetime as _dt
from types import SimpleNamespace

os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
os.environ["HOME"] = tempfile.mkdtemp(prefix="piq_home_")
REPO = "/home/user/sgw/MON/pokerIQ"
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, REPO)
os.chdir(tempfile.mkdtemp(prefix="piq_gen_"))

BLINDS = [(1, 2), (2, 4), (3, 6), (5, 10), (10, 20), (15, 30), (25, 50), (50, 100), (75, 150), (100, 200)]
RANKS = "AKQJT98765432"


def F(x):
    return "f:%016x" % struct.unpack(">Q", struct.pack(">d", x))[0]


def enc(v):
    if isinstance(v, bool) or v is None or isinstance(v, (int, str)):
        return v
    if isinstance(v, float):
        return F(v)
    if isinstance(v, (list, tuple)):
        return [enc(x) for x in v]
    if isinstance(v, dict):
        return {k: enc(x) for k, x in v.items()}
    raise TypeError(type(v))


class Dummy:
    def value(self, key, default=None, type=None):
        return default

    def setValue(self, *a):
        pass

    def sync(self):
        pass


def main(out_path):
    import eval7
    import pokerIQ as pk

    pk._lifetime_settings = lambda: Dummy()

    class FakeDT(_dt.datetime):
        @classmethod
        def now(cls, tz=None):
            return cls(2026, 1, 2, 3, 4, 5, 678901)

    pk.datetime = FakeDT

    out = open(out_path, "w")
    counts = {}

    def emit(fn, inp, res):
        counts[fn] = counts.get(fn, 0) + 1
        out.write(json.dumps({"fn": fn, "in": enc(inp), "out": enc(res)}, separators=(",", ":"), ensure_ascii=True) + "\n")

    hands = []
    lineups = {}
    for line in open(os.path.join(HERE, "real_corpus.jsonl")):
        r = json.loads(line)
        if "lineup" in r:
            lineups[r["match"]] = r["lineup"]
        hands.append(r)
    Adv = type("Adv", (), {k: v for k, v in pk.TheoryOfMindPanel.__dict__.items() if not k.startswith("__")})
    adv = Adv()

    rng = random.Random(20261130)

    def position_names(rec):
        n = 6
        pos = {}
        d, sb, bb = rec["dealer"], rec["sb"], rec["bb"]
        pos[(bb + 1) % n] = "UTG"
        pos[(d - 1) % n] = "CO"
        pos[d] = "BTN"
        pos[sb] = "SB"
        pos[bb] = "BB"
        return {i: pos.get(i, "MP") for i in range(n)}

    def mk_num(x):
        return x if rng.random() > 0.06 else x + rng.choice([0.5, 0.25, 0.75, 0.1])

    pick = rng.sample(range(len(hands)), 2400)
    pick.sort()
    nstates = 0
    for hi in pick:
        rec = hands[hi]
        seats = [i for i, h in enumerate(rec["hole"]) if h]
        if not seats:
            continue
        seat = rng.choice(seats)
        hole = rec["hole"][seat].split()
        full_board = rec["board"].split() if rec["board"] else []
        street_choices = ["Preflop"] + (["Flop"] if len(full_board) >= 3 else []) + (["Turn"] if len(full_board) >= 4 else []) \
            + (["River"] if len(full_board) >= 5 else [])
        street = rng.choice(street_choices)
        board = {"Preflop": [], "Flop": full_board[:3], "Turn": full_board[:4], "River": full_board[:5]}[street]
        bb = BLINDS[rec["level"]][1]
        pos = position_names(rec)[seat]
        lineup = lineups[rec["match"]]
        players = [{"name": lineup[i][0], "style": ("human" if i == seat else lineup[i][1])} for i in range(6)]
        opps = [p for i, p in enumerate(players) if i != seat and rec["stacks0"][i] > 0]
        if not opps:
            opps = [p for i, p in enumerate(players) if i != seat]
        n_opps = rng.randint(1, min(5, max(1, len(opps))))
        opps = opps[:n_opps] if rng.random() < 0.5 else rng.sample(opps, n_opps)
        stack0 = rec["stacks0"][seat]
        hero_stack = max(1, stack0 - rng.randint(0, max(0, stack0 // 3)))
        if street == "Preflop":
            current_bet = bb * rng.choice([1, 1, 1, 2, 3, 3, 5, 8, 12, 25])
            pot = int(bb * rng.uniform(1.5, 3) + current_bet * rng.uniform(0.5, 3))
        else:
            current_bet = rng.choice([0, 0, bb * rng.randint(1, 20)])
            pot = int(bb * rng.uniform(4, 60))
        to_call = 0 if current_bet == 0 else rng.choice([current_bet, current_bet, max(0, current_bet - bb), rng.randint(0, current_bet)])
        equity = rng.random() ** rng.choice([0.6, 1, 1.5])
        pot_odds = (to_call / (pot + to_call)) if (pot + to_call) > 0 else 0
        no_peek = rng.random() if rng.random() < 0.85 else None
        texture = None
        if street != "Preflop":
            r = rng.random()
            if r < 0.15:
                texture = {}
            elif r < 0.9:
                texture = {"texture": rng.choice(["DRY", "NEUTRAL", "WET", "VERY WET"])}
                if rng.random() < 0.7:
                    texture["flush"] = rng.choice(["THREE-FLUSH", "NO FLUSH", "TWO-TONE"])
                if rng.random() < 0.7:
                    texture["straight"] = rng.choice(["CONNECTED", "DISCONNECTED", "GAPPED"])
        implied = rng.choice([None, 0, 0.0, 1.5, 4.0])

        emit("classify_board", {"board": board}, pk.classify_board(board))
        emit("hand_strength_percentile", {"hole": hole}, pk.hand_strength_percentile(hole))
        hand_key = adv.hand_to_range_notation(hole)
        emit("hand_key", {"hole": hole}, hand_key)

        sp = rng.randint(1, 400)
        emit("strategy_advice", {"equity": equity, "street": street, "hole": hole, "board": board},
             adv.get_strategy_advice(equity, sp, street, n_opps, hole, board))

        ctx = {"hero_hand": hole, "street": street, "equity": equity, "pot": mk_num(pot), "pot_odds": pot_odds,
               "to_call": mk_num(to_call), "num_opponents": n_opps,
               "opponents": [SimpleNamespace(**o) for o in opps], "board": board,
               "hero_stack": mk_num(hero_stack), "hero_position": pos}
        if texture is not None:
            ctx["texture"] = texture
        if implied is not None:
            ctx["implied_odds"] = implied
        if rng.random() < 0.08:
            ctx.pop("opponents")
        if rng.random() < 0.06:
            ctx.pop("hero_position")
        if rng.random() < 0.05:
            ctx["hero_hand"] = []
        jctx = dict(ctx)
        jctx["opponents"] = [o for o in opps] if "opponents" in ctx else None
        if jctx["opponents"] is None:
            jctx.pop("opponents")
        emit("strategy_advice_v2", {"ctx": jctx}, adv.get_strategy_advice_v2(ctx))

        hctx = {"pot": mk_num(pot), "to_call": mk_num(to_call), "pot_odds": pot_odds, "street": street,
                "bb_amount": rng.choice([bb, bb, 2, None]), "current_bet": mk_num(current_bet),
                "num_opponents": n_opps}
        if no_peek is not None:
            hctx["no_peek_equity"] = no_peek
        if rng.random() < 0.1:
            hctx["pot"] = 0
        for k in list(hctx):
            if hctx[k] is None and k in ("bb_amount",):
                hctx.pop(k)
        emit("pot_odds_header", {"ctx": hctx}, adv._build_pot_odds_header(hctx))

        gctx = {"hero_position": rng.choice([pos, pos, pos, pos.lower(), None, ""]), "street": street,
                "to_call": rng.choice([to_call, to_call, 0, None]), "pot": pot, "equity": equity if rng.random() < 0.95 else 0,
                "pot_odds": pot_odds, "current_bet": current_bet, "num_opponents": n_opps,
                "hero_stack": rng.choice([hero_stack, hero_stack, rng.randint(10, 60), 0, None]),
                "hero_hand": hole, "board": board, "players": [SimpleNamespace(**p) for p in players]}
        if rng.random() < 0.2:
            gctx["players"] = []
            gctx["opponents"] = [SimpleNamespace(**p) for p in players]
        if rng.random() < 0.1:
            gctx.pop("board")
        if rng.random() < 0.18:
            gctx["hero_stack"] = rng.randint(8, 40) * bb
        if street == "Preflop" and rng.random() < 0.2:
            gctx["current_bet"] = bb * rng.choice([1, 2, 4, 6, 9, 14])
        bbv = rng.choice([bb, bb, float(bb), 0])
        has_win = rng.random() < 0.75
        hist = None
        if has_win:
            hist = {}
            for p in players:
                if rng.random() < 0.8:
                    d = {}
                    for k in range(rng.randint(0, 5)):
                        c = {}
                        seen = rng.randint(0, 8)
                        if rng.random() < 0.9:
                            c["seen"] = seen
                        if rng.random() < 0.9:
                            c["played"] = rng.randint(0, seen)
                        if rng.random() < 0.85:
                            c["raised"] = rng.randint(0, seen)
                        d["K%d" % k] = c
                    hist[p["name"]] = d
        adv._owner_window = SimpleNamespace(_player_169_history=hist) if has_win else None
        if not has_win and hasattr(adv, "_owner_window"):
            del adv._owner_window
        jg = {k: v for k, v in gctx.items() if k not in ("players", "opponents")}
        jg["players"] = [p for p in players] if gctx.get("players") else []
        if "opponents" in gctx:
            jg["opponents"] = players
        jhist = None
        if has_win:
            jhist = [[nm, [[c.get("seen", 0), c.get("played", 0), c.get("raised", 0)] for c in d.values()]] for nm, d in hist.items()]
        key = rng.choice([hand_key, hand_key, hand_key, "??", "72o"]) if rng.random() < 0.2 else hand_key
        emit("card_advice", {"ctx": jg, "hand_key": key, "bb": bbv, "history": jhist, "has_window": has_win},
             adv._build_gordon_advice(gctx, key, bbv))

        fh = {"vpip": 0, "pfr": 0, "hands": rng.randint(0, 14), "aggression": [rng.choice([-1, 0, 1]) for _ in range(rng.randint(0, 16))]}
        adv.fiona_history = dict(fh)
        style = rng.choice(["tight", "loose", "aggressive", "tom", "shark", "optimal", "station"])
        nm = rng.choice(["Fluid Fiona", "Fluid Fiona", "Tight Tim", None])
        no = rng.choice([1, 1, 2, 3, 4])
        emit("opponent_advice", {"style": style, "n": no, "name": nm, "fiona": fh}, adv.get_opponent_advice(style, no, nm))

        dts = None if rng.random() < 0.1 else [rng.choice([rng.uniform(0.2, 14.0), round(rng.uniform(0.2, 14.0), 1), rng.choice([1.0, 2.5, 7.0])])
                                              for _ in range(rng.randint(0, 12))]
        last = rng.choice([None, "raise", "bet", "call", "check", "fold"])
        bets = None if rng.random() < 0.15 else [rng.choice([rng.uniform(0.5, 12), round(rng.uniform(0.5, 12), 1), 2.0, 3.0, 6.0])
                                                for _ in range(rng.randint(0, 8))]
        th = [[rng.randint(0, 6), 0, 0] for _ in range(rng.randint(0, 5))]
        th = [[s, rng.randint(0, s), rng.randint(0, s)] for s, _, _ in th]
        shown = None if rng.random() < 0.4 else [adv.hand_to_range_notation(hands[rng.randrange(len(hands))]["hole"][rng.choice([0, 1, 2, 3, 4, 5])].split() or []) or "AA"
                                                for _ in range(rng.randint(0, 7))]
        ns = SimpleNamespace(
            _tell_decision_times={"X": dts} if dts is not None else {},
            _tell_last_action={"X": last} if last is not None else {},
            _tell_bet_sizes_bb={"X": bets} if bets is not None else {},
            _tell_shown_hands={"X": shown} if shown is not None else {},
            _player_169_history={"X": {"k%d" % i: {"seen": s, "played": p, "raised": r} for i, (s, p, r) in enumerate(th)}} if th or rng.random() < 0.5 else {},
        )
        emit("tells_for", {"dt": dts, "last": last, "bets": bets, "hist": th, "shown": shown}, pk.PokerWindow._tells_for(ns, "X"))

        rows = []
        for i, p in enumerate(players):
            geq = rng.choice([None, rng.random()])
            eq = rng.choice([None, rng.random(), rng.random()]) if rng.random() < 0.9 else None
            po = rng.choice([0, 0.0, rng.random() * 0.6, rng.random() * 0.4])
            rows.append((p["name"], geq, eq, float(po), rng.random() < 0.7, i == seat if rng.random() < 0.95 else False))
        gm, tm = rng.random() < 0.4, rng.random() < 0.3
        sns = SimpleNamespace(player_stats=rows, verdict=pk.StatsPanel.verdict)
        emit("action_title", {"rows": [list(r) for r in rows], "god": gm, "tells": tm}, pk.StatsPanel.action_title(sns, gm, tm))

        pl = []
        stacks = rec["stacks0"]
        for i, p in enumerate(players):
            q = pk.Player(p["name"], p["style"])
            q.stack = rng.choice([stacks[i], stacks[i], max(0, stacks[i] - rng.randint(0, 80)), 0])
            q.active = rec["hole"][i] != "" and rng.random() < 0.8
            q.bet_in_round = rng.choice([0, 0, bb, current_bet])
            q.hand = [eval7.Card(c) for c in rec["hole"][i].split()] if rec["hole"][i] else []
            pl.append(q)
        pl[seat].active = True
        pl[seat].stack = max(1, pl[seat].stack)
        pl[seat].hand = [eval7.Card(c) for c in hole]
        pl[seat].bet_in_round = rng.choice([0, bb, to_call and max(0, current_bet - to_call)])
        eo = rng.choice([None, None, rng.random(), 0.0, 1.0])
        seed = rng.randint(0, 10**6)
        gs = {"pot": pot, "current_bet": current_bet, "board": board, "players": pl}
        for code in ("f", "c", "r"):
            ra = rng.choice([0, float(bb * 3), bb * 5, 37.5, 4, rng.randint(0, 300)])
            random.seed(seed)
            ev = pk.hero_action_ev(pl[seat], gs, bbv if bbv else bb, code, ra, eo)
            emit("hero_action_ev", {"players": [{"stack": q.stack, "active": bool(q.active), "bet": q.bet_in_round,
                                                 "hand": [str(c) for c in q.hand], "style": q.style, "name": q.name} for q in pl],
                                    "seat": seat, "pot": pot, "current_bet": current_bet, "board": board,
                                    "bb": float(bbv if bbv else bb), "action": code, "raise": ra, "equity": eo, "seed": seed}, ev)
        nstates += 1

    keys = []
    for i, a in enumerate(RANKS):
        for j, b in enumerate(RANKS):
            if i == j:
                keys.append(a + b)
            elif i < j:
                keys += [a + b + "s", a + b + "o"]
    keys += ["??", "", "72o", "Q3o", "T2o", "J5o", "K9o"]
    for k in keys:
        emit("card_keys", {"key": k},
             {"tier": adv._gordon_tier(k), "desc": adv._gordon_combo_description(k)})
    for pos in ["UTG", "EP", "MP", "CO", "BTN", "SB", "BB", "XX"]:
        for bbv in (2, 4, 0, 6.5, 100):
            emit("open_size", {"pos": pos, "bb": bbv}, adv._gordon_open_size(pos, bbv, 10))

    acts = ["fold", "Call", "raise", "r", "R", "check", "f", "c", "", "Bet"]
    for _ in range(2500):
        a, p = rng.choice(acts), rng.choice(acts)
        vals = [0, 0.0, 10, 37.5, 100, rng.randint(0, 400), rng.uniform(0, 400)]
        aa, pa, pot = rng.choice(vals), rng.choice(vals), rng.choice(vals + [None])
        emit("sklansky_distance", {"a": a, "aa": aa, "p": p, "pa": pa, "pot": pot},
             pk.sklansky_distance(a, aa, p, pa, pot if pot is not None else 0))
    for s in list(range(-3, 80)) + [rng.uniform(0, 40) for _ in range(300)]:
        emit("nash_push_pct", {"s": s}, pk.nash_push_pct(s))

    seat0 = {}
    for r in hands:
        seat0.setdefault(r["match"], []).append(r["stacks1"][0] - r["stacks0"][0])
    for sidx in range(160):
        m = rng.choice(list(seat0))
        res = seat0[m]
        n = rng.randint(20, 420)
        start = rng.randint(0, len(res) - n)
        results = res[start:start + n]
        mode = rng.choice(["int", "int", "float", "mixed"])
        if mode == "float":
            results = [x * rng.choice([0.5, 0.1, 1.5]) for x in results]
        elif mode == "mixed":
            results = [x if rng.random() < 0.6 else x + 0.25 for x in results]
        bbv = rng.choice([2.0, 2.0, 4.0, 2, 10, 0])
        nd = rng.choice([5, 12, 30, 90, 260])
        times = [rng.choice([rng.uniform(0.3, 25.0), round(rng.uniform(0.3, 25.0), 2), rng.uniform(0.3, 25.0)]) for _ in range(nd)]
        if rng.random() < 0.3:
            f = rng.choice([0.2, 4.0])
            times = times[:-6] + [t * f for t in times[-6:]]
        lh = rng.choice([0, 5, 29, 30, 99, 100, 250, 3000])
        lp = rng.uniform(-500, 900) if rng.random() < 0.8 else float(rng.randint(-100, 100))
        lq = rng.uniform(1e3, 5e6)
        s = pk.SessionStats()
        s._save_lifetime = lambda: None
        s.lifetime_hands, s.lifetime_profit, s.lifetime_sumsq = lh, lp, lq
        s.bb_amount = bbv
        tilt = pk.TiltDetector(s)
        checkpoints = sorted(rng.sample(range(1, n + 1), min(n, 5)) + [n])
        ops = []
        ti = 0
        for i, x in enumerate(results, 1):
            s.record_hand_result(x)
            ops.append(["h", x])
            while ti < len(times) and ti * n < i * len(times):
                s.record_decision_time(times[ti])
                ops.append(["d", times[ti]])
                ti += 1
            if i in checkpoints:
                ci = s.edge_confidence_interval()
                outv = {"hands": s.session_hands, "bb100": s.session_bb_per_100, "std": s.session_std,
                        "lbb100": s.lifetime_bb_per_100, "lstd": s.lifetime_std, "ci": list(ci),
                        "ror": [s.risk_of_ruin(b) for b in (250.0, 1000.0, 5000)], "kelly": s.kelly_fraction(),
                        "tilt": list(tilt.score())}
                emit("session", {"id": sidx, "lh": lh, "lp": lp, "lq": lq, "bb": bbv, "ops": list(ops)}, outv)
                ops = []

    jpath = os.path.join(tempfile.mkdtemp(prefix="piq_j_"), "j.jsonl")
    weird = ["plain", "quo\"te", "back\\slash", "tab\there", "nl\nx", "ünï", "日本", "emoji \U0001F600", "\x01ctl", "del\x7f"]
    for jid in range(60):
        j = pk.DecisionJournal(jpath)
        lines = []
        ops = []
        for k in range(rng.randint(3, 25)):
            r = rng.random()
            if r < 0.6:
                fields = {}
                if rng.random() < 0.9:
                    fields["hand_number"] = rng.choice([1, 2, 3, 4, 5.0])
                fields["street"] = rng.choice(["Preflop", "Flop", "Turn", "River"])
                fields["action"] = rng.choice(["fold", "call", "raise"])
                if rng.random() < 0.8:
                    fields["predicted_equity"] = rng.choice([rng.random(), 0.5, 1, 0, None, 1e-7, 0.1 + 0.2])
                if rng.random() < 0.4:
                    fields["rationale"] = rng.choice(weird)
                if rng.random() < 0.3:
                    fields["extra"] = rng.choice([1e16, 1.5e-5, -0.0, 123456789.123456789, 1e22, 5e-324, True, False, None, [1, 2.5, "x"], {"a": 1.25, "b": [None]}])
                if rng.random() < 0.15:
                    fields["ts"] = "override"
                before = os.path.getsize(jpath) if os.path.exists(jpath) else 0
                e = j.record(**fields)
                with open(jpath) as f:
                    f.seek(before)
                    line = f.read().rstrip("\n")
                lines.append(line)
                ops.append(["rec", fields])
            else:
                hn = rng.choice([1, 2, 3, 4, 5, 9])
                res = rng.choice([rng.uniform(-100, 100), 0, 12, -7, 0.0, 33.5])
                j.attach_result(hn, res)
                ops.append(["att", hn, res])
        emit("journal", {"ops": ops}, {"lines": lines, "pred": [list(t) for t in j.session_predictions()],
                                       "pending": [json.dumps(e, default=str) for e in j.pending]})

    act_re = re.compile(r"^(.+?): (Folds|Checks|Calls \$(\d+)|Raises to \$(\d+))")
    for m in sorted(lineups):
        mh = [r for r in hands if r["match"] == m][:320]
        names = [x[0] for x in lineups[m]]
        om = pk.OpponentModel()
        om._save = lambda: None
        events = []
        marks = []
        for hidx, r in enumerate(mh):
            street = "Preflop"
            raises = 0
            for line in r["log"]:
                if line.startswith("--- "):
                    street = line.strip("- ").strip()
                    raises = 0
                    continue
                mm = act_re.match(line)
                if not mm or mm.group(1) not in names:
                    continue
                nm, kind = mm.group(1), mm.group(2)
                word = "fold" if kind.startswith("Fold") else "check" if kind.startswith("Check") else \
                    "call" if kind.startswith("Call") else "raise"
                f3 = raises >= 2 and word != "raise" or (raises >= 3)
                fr = street == "River" and raises >= 1
                om.record_action(nm, word, street, faced_3bet=f3, faced_river_bet=fr)
                events.append(["a", names.index(nm), word, street, f3, fr])
                if word == "raise":
                    raises += 1
            for i, h in enumerate(r["hole"]):
                if h:
                    om.record_hand(names[i])
                    events.append(["h", i])
            if hidx % 8 == 7 or hidx == len(mh) - 1:
                marks.append(len(events))
                emit("opponents", {"match": m, "names": names, "upto": len(events)},
                     {"levels": [om.level_of(n) for n in names], "leaks": [om.biggest_leak(n) for n in names],
                      "json": json.dumps(om.stats), "unknown": [om.level_of("nobody"), om.biggest_leak("nobody")]})
        emit("opponent_events", {"match": m}, events)

    out.close()
    print("states:", nstates, "records:", counts, file=sys.stderr)


if __name__ == "__main__":
    main(os.path.abspath(sys.argv[1]))
