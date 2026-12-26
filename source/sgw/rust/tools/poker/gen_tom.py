#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Generate the fixed Theory-of-Mind / hero-outs / replay corpora (run once; never regenerate):

  tools/poker/tom_corpus.jsonl      sessions of TheoryOfMindPanel.update_analysis over replayed real hands
  tools/poker/outs_corpus.jsonl     HeroOutsTab.update_outs states (real hands at every street + odd values)
  tools/poker/replay_corpus/        session log files (+ annotated companions) and the replay_log_file
                                    transcripts (stdout) for scripted command lists

  SGW_OFF=1 QT_QPA_PLATFORM=offscreen venv/bin/python gen_tom.py tom SESSION OUT_PART.jsonl
  SGW_OFF=1 QT_QPA_PLATFORM=offscreen venv/bin/python gen_tom.py outs OUT.jsonl
  SGW_OFF=1 QT_QPA_PLATFORM=offscreen venv/bin/python gen_tom.py replay OUT_DIR
  SGW_OFF=1 QT_QPA_PLATFORM=offscreen venv/bin/python gen_tom.py bump OUT.jsonl

The oracle is the real Python: a real TheoryOfMindPanel / TheoryOfMindTab / HeroOutsTab / HandRangeGrid /
PlayerHistoryGrid (offscreen), with only the dashboard and the odds tab swapped for recorders and the
QPainter wrapped to record the operations of the two grids. Each session is one process with one
random.seed(); states are the decision points of recorded hands (real_corpus.jsonl) replayed line by
line. Floats are hex bit patterns ("f:..."); long strings are stored as "<utf8 length>:<fnv1a64>". The
pokerIQ repo is only imported, never modified.
"""
import io
import json
import os
import random
import re
import struct
import sys
import tempfile
from types import SimpleNamespace

HOME = tempfile.mkdtemp(prefix="piq_home_")
os.environ["HOME"] = HOME
os.environ["XDG_CONFIG_HOME"] = HOME + "/.config"
os.environ.setdefault("SGW_OFF", "1")
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REPO = "/home/user/sgw/MON/pokerIQ"
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, REPO)
os.chdir(tempfile.mkdtemp(prefix="piq_gen_"))

SUITS = "shdc"


def F(x):
    return "f:%016x" % struct.unpack(">Q", struct.pack(">d", x))[0]


def fnv(b):
    h = 0xcbf29ce484222325
    for c in b:
        h ^= c
        h = (h * 0x100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h


def H(text):
    b = text.encode("utf-8")
    return "%d:%016x" % (len(b), fnv(b))


def J(s):
    return json.dumps(s)


def V(x):
    """canonical scalar"""
    if x is None:
        return "None"
    if isinstance(x, bool):
        return "True" if x else "False"
    if isinstance(x, float):
        return F(x)
    if isinstance(x, int):
        return str(x)
    if isinstance(x, str):
        return J(x)
    raise TypeError(type(x))


def canon_items(items):
    return ";".join("%s=%s" % (k, F(v)) for k, v in items)


def normalise(text, ambig):
    """Python's set order picks which of two tied suits comes first in 'flush draw on X'."""
    return re.sub(r"flush draw on [shdc] ", "flush draw on ? ", text) if ambig else text


def suit_ambiguous(board):
    suits = [c[1] for c in board]
    return len({s for s in suits if suits.count(s) >= 2}) >= 2

class Painter:
    current = None
    first = None

    def __init__(self, dev):
        from PyQt6.QtGui import QPainter
        Painter.RenderHint = QPainter.RenderHint
        self._p = QPainter(dev)
        Painter.current = []
        if Painter.first is None:
            Painter.first = Painter.current

    def fillRect(self, x, y, w, h, c):
        Painter.current.append("F %d %d %d %d %d %d %d" % (x, y, w, h, c.red(), c.green(), c.blue()))
        return self._p.fillRect(x, y, w, h, c)

    def setPen(self, pen):
        from PyQt6.QtGui import QPen
        if isinstance(pen, QPen):
            c = pen.color()
            Painter.current.append("P %d %d %d %d" % (c.red(), c.green(), c.blue(), pen.width()))
        else:
            Painter.current.append("p %d %d %d" % (pen.red(), pen.green(), pen.blue()))
        return self._p.setPen(pen)

    def drawRect(self, x, y, w, h):
        Painter.current.append("R %d %d %d %d" % (x, y, w, h))
        return self._p.drawRect(x, y, w, h)

    def drawText(self, rect, align, text):
        Painter.current.append("T %r %r %r %r %s" % (rect.x(), rect.y(), rect.width(), rect.height(), text))
        return self._p.drawText(rect, align, text)

    def __getattr__(self, name):
        return getattr(self._p, name)


def grab_ops(pk, widget, w, h):
    Painter.first = None
    widget.resize(w, h)
    widget.grab()
    ops = Painter.first or []
    return ops, widget.width(), widget.height()

def load_real():
    path = os.path.join(HERE, "real_corpus.jsonl")
    recs = [json.loads(l) for l in open(path)]
    lineup = {}
    for r in recs:
        if "lineup" in r:
            lineup[r["match"]] = r["lineup"]
    return recs, lineup


ACTION = re.compile(r"^(?P<n>.+?): (?P<a>Folds|Checks|Calls \$(?P<c>\d+).*|Raises to \$(?P<r>\d+).*|Bets \$(?P<b>\d+).*)$")
POST = re.compile(r"^(?P<n>.+?) posts \$(?P<p>\d+)")


def replay_points(rec, names, styles):
    """Yield one decision point per replayed message of the hand: the state after that line."""
    log = rec["log"]
    i = 0
    while i < len(log) and not log[i].startswith("Hole Cards Dealt"):
        i += 1
    i += 1
    while i < len(log) and log[i].startswith("  "):
        i += 1
    n = len(names)
    invested = {nm: 0 for nm in names}
    rnd = {nm: 0 for nm in names}
    folded = set()
    street = "Preflop"
    board = []
    hist = []
    sa = {}
    pts = []
    while i < len(log):
        line = log[i]
        m = POST.match(line)
        a = ACTION.match(line)
        if m and m.group("n") in invested:
            amt = int(m.group("p"))
            invested[m.group("n")] += amt
            rnd[m.group("n")] += amt
        elif a and a.group("n") in invested:
            nm = a.group("n")
            act = a.group("a")
            if act == "Folds":
                folded.add(nm)
            elif a.group("c"):
                amt = int(a.group("c"))
                invested[nm] += amt
                rnd[nm] += amt
            elif a.group("r"):
                t = int(a.group("r"))
                invested[nm] += max(0, t - rnd[nm])
                rnd[nm] = t
            elif a.group("b"):
                amt = int(a.group("b"))
                invested[nm] += amt
                rnd[nm] = amt
            sa.setdefault(street, []).append(line)
        elif line.startswith("--- "):
            street = line.split()[1]
            rnd = {nm: 0 for nm in names}
        elif line.startswith("Board: "):
            board = line[7:].split()
        else:
            break
        hist.append(line)
        pts.append({
            "street": street, "board": list(board), "hist": list(hist),
            "sa": {k: list(v) for k, v in sa.items()},
            "invested": dict(invested), "rnd": dict(rnd), "folded": sorted(folded),
        })
        i += 1
    return pts


def synthetic_points(rec, names, rg):
    """Invented action lines (long raising wars, barrels, check-raises, bets) over the hand's real cards."""
    n = len(names)
    full = rec["board"].split()
    live = [k for k in range(n) if rec["hole"][k]]
    invested = {nm: 0 for nm in names}
    rnd = {nm: 0 for nm in names}
    folded = set(nm for k, nm in enumerate(names) if k not in live)
    hist, sa, pts = [], {}, []
    street, board = "Preflop", []

    def add(line, record=True):
        hist.append(line)
        if record:
            sa.setdefault(street, []).append(line)
        pts.append({"street": street, "board": list(board), "hist": list(hist),
                    "sa": {k: list(v) for k, v in sa.items()}, "invested": dict(invested), "rnd": dict(rnd),
                    "folded": sorted(folded)})
    bb = rec["bb"]
    sbn, bbn = names[live[0]], names[live[1 % len(live)]]
    invested[sbn] += rec["sb"]
    rnd[sbn] += rec["sb"]
    add("%s posts $%d" % (sbn, rec["sb"]), False)
    invested[bbn] += bb
    rnd[bbn] += bb
    add("%s posts $%d" % (bbn, bb), False)
    streets = ["Preflop", "Flop", "Turn", "River"][:rg.choice([1, 2, 3, 4, 4])]
    for si, st in enumerate(streets):
        street = st
        if si:
            rnd = {nm: 0 for nm in names}
            board = full[:2 + si] if si else []
            add("--- %s ---" % st, False)
            add("Board: " + " ".join(board), False)
        top = 0 if si else bb
        for _ in range(rg.randint(2, 10 if si == 0 else 7)):
            cand = [names[k] for k in live if names[k] not in folded]
            if len(cand) < 2:
                break
            nm = rg.choice(cand)
            r = rg.random()
            if si == 0:
                verb = "raise" if r < 0.45 else "call" if r < 0.8 else "fold"
            else:
                verb = "bet" if r < 0.3 else "raise" if r < 0.45 else "call" if r < 0.7 else "check" if r < 0.9 else "fold"
            if verb == "raise" or (verb == "bet" and top == 0):
                top = max(top * 2 + rg.randint(0, 5), top + 2) if top else rg.randint(2, 12)
                invested[nm] += max(0, top - rnd[nm])
                rnd[nm] = top
                add("%s: %s" % (nm, ("Raises to $%d" if top and verb == "raise" or verb == "bet" and False else "Bets $%d") % top) if verb == "raise" else "%s: Bets $%d" % (nm, top))
            elif verb == "bet":
                top = max(top * 2, top + 2)
                invested[nm] += max(0, top - rnd[nm])
                rnd[nm] = top
                add("%s: Raises to $%d" % (nm, top))
            elif verb == "call" and top > rnd[nm]:
                amt = top - rnd[nm]
                invested[nm] += amt
                rnd[nm] = top
                add("%s: Calls $%d" % (nm, amt))
            elif verb == "call" or verb == "check":
                add("%s: Checks" % nm)
            else:
                folded.add(nm)
                add("%s: Folds" % nm)
    return pts


def pos_of(seat, dealer, n):
    labels = ["BTN", "SB", "BB", "UTG", "MP", "CO"]
    return labels[(seat - dealer) % n]

def make_window_ctx(rg, names, hero):
    """Pseudo session history of the 169 grid (full cells), the hub and the counters."""
    hands169 = []
    for i, r1 in enumerate("AKQJT98765432"):
        for j, r2 in enumerate("AKQJT98765432"):
            hands169.append(f"{r1}{r2}s" if i < j else f"{r2}{r1}o" if i > j else f"{r1}{r2}")
    hist = {}
    for nm in names + [hero]:
        if rg.random() < 0.15:
            continue
        d = {}
        for _ in range(rg.randint(0, 40)):
            hk = rg.choice(hands169)
            seen = rg.randint(0, 6)
            played = rg.randint(0, seen)
            raised = rg.randint(0, played)
            folded = rg.randint(0, seen - played) if seen > played else 0
            won = rg.randint(0, seen)
            lost = rg.randint(0, seen - won)
            d[hk] = {"seen": seen, "played": played, "raised": raised, "called": played - raised,
                     "folded": folded, "won": won, "lost": lost, "net_cash": rg.randint(-300, 300)}
        hist[nm] = d
    hub = None
    if rg.random() < 0.6:
        hub = {"tilt": rg.choice([None, rg.randint(0, 100)]),
               "stats": None if rg.random() < 0.2 else {
                   "ror": rg.choice([None, rg.random() * 0.3, 0.0]),
                   "hands": rg.randint(0, 400), "min": rg.choice([50, 100, 200])}}
    return {"hist": hist, "hub": hub, "agg": rg.randint(0, 12), "pas": rg.randint(0, 12),
            "rsum": rg.choice([0.0, rg.random() * 50]), "raw": rg.choice([0.0, rg.random() * 60]),
            "n": rg.randint(0, 8)}


def tom_session(sid, out_path):
    import eval7
    import pokerIQ as pk
    from PyQt6.QtWidgets import QApplication
    app = QApplication([])
    pk.QPainter = Painter

    recs, lineup_by_match = load_real()
    rg = random.Random(7000 + sid)
    seed = 100 + sid
    mode = ["neutral", "loose", "tight"][sid % 3]
    vis = (sid % 4) != 3
    match = sid % 4 + 1
    ms = [r for r in recs if r["match"] == match]
    start = rg.randint(0, len(ms) - 60)
    lineup = lineup_by_match[match]
    names = [n for n, _ in lineup]
    styles = [s for _, s in lineup]
    hero = "Hero (You)"
    seat0 = names[0]
    pnames = [hero] + names[1:]
    pstyles = ["human"] + styles[1:]

    bankroll = rg.choice([None, 500, 3500])
    if bankroll is not None:
        d = HOME + "/.config/sgl"
        os.makedirs(d, exist_ok=True)
        open(d + "/pokerIQ_lifetime.conf", "w").write("[General]\nbankroll=%d\n" % bankroll)
    win_data = make_window_ctx(rg, pnames[1:], hero) if rg.random() < 0.7 else None

    panel = pk.TheoryOfMindPanel()
    panel.range_mode = mode
    panel.use_visible_cards_only = vis
    tabs = {}
    calls = []
    for nm, st in zip(pnames, pstyles):
        if st == "human":
            continue
        tab = pk.TheoryOfMindTab(nm, st)
        orig = tab.update_analysis

        def wrapped(range_dict, notation, explanation, board_hits=None, _o=orig, _n=nm):
            calls.append((_n, list(range_dict.items()), notation, explanation,
                          list(board_hits.items()) if board_hits else []))
            return _o(range_dict, notation, explanation, board_hits=board_hits)
        tab.update_analysis = wrapped
        tabs[nm] = tab
    panel.bot_tabs = tabs
    dash = []
    panel.dashboard = SimpleNamespace(update_metrics=lambda **kw: dash.append(kw))
    wsop = []
    panel.wsop_tab = SimpleNamespace(set_state=lambda *a: wsop.append(a))
    if win_data is not None:
        hub = None
        if win_data["hub"] is not None:
            h = win_data["hub"]
            hub = SimpleNamespace()
            if h["tilt"] is not None:
                hub.tilt = SimpleNamespace(score=lambda t=h["tilt"]: (t, "x"))
            if h["stats"] is not None:
                st = h["stats"]
                hub.stats = SimpleNamespace(risk_of_ruin=lambda b, r=st["ror"]: r,
                                            lifetime_hands=st["hands"], ROR_MIN_HANDS=st["min"])
        panel._owner_window = SimpleNamespace(
            _player_169_history={k: {hk: dict(c) for hk, c in v.items()} for k, v in win_data["hist"].items()},
            _learning_hub=hub, _hero_aggressive_acts=win_data["agg"], _hero_passive_acts=win_data["pas"],
            _hero_realized_sum=win_data["rsum"], _hero_raw_equity_sum=win_data["raw"], _hero_equity_n=win_data["n"])

    random.seed(seed)
    out = open(out_path, "w")
    out.write(json.dumps({"t": "session", "s": sid, "seed": seed, "mode": mode, "vis": vis,
                          "pnames": pnames, "pstyles": pstyles, "bankroll": bankroll if bankroll else 2000,
                          "win": win_data}) + "\n")
    idx = 0
    n_hands = 0
    for rec in ms[start:start + 60]:
        if n_hands >= 24:
            break
        n_hands += 1
        holes = [h.split() for h in rec["hole"]]
        out_of_hand = {pnames[k] for k in range(len(pnames)) if not holes[k]}
        rename = {seat0: hero}
        pts = replay_points(rec, names, styles) if sid < 6 else synthetic_points(rec, names, rg)
        for pt in pts:
            hist = [re.sub(re.escape(seat0), hero, l) for l in pt["hist"]]
            sa = {k: [re.sub(re.escape(seat0), hero, l) for l in v] for k, v in pt["sa"].items()}
            inv = {rename.get(k, k): v for k, v in pt["invested"].items()}
            rnd = {rename.get(k, k): v for k, v in pt["rnd"].items()}
            folded = {rename.get(k, k) for k in pt["folded"]} | out_of_hand
            bb = rec["bb"]
            players = []
            for seat, nm in enumerate(pnames):
                st0 = rec["stacks0"][seat]
                players.append({"name": nm, "style": pstyles[seat], "active": nm not in folded,
                                "stack": max(0, st0 - inv[nm]), "inv": inv[nm], "hand": holes[seat]})
            pot = sum(inv.values())
            cb = max(rnd.values())
            hb = rnd[hero]
            hero_hand = holes[0] if (holes[0] and rg.random() > 0.05) else None
            pot_arg = None if rg.random() < 0.08 else pot
            sa_arg = {} if rg.random() < 0.05 else sa
            pos = pos_of(0, rec["dealer"], len(pnames))
            street = pt["street"]
            board = pt["board"]
            inp = {"street": street, "board": board, "hero": hero_hand, "hist": hist, "pot": pot_arg, "cb": cb,
                   "hb": hb, "pos": pos, "bb": bb, "sa": sa_arg, "players": players}

            class P:
                pass
            plist = []
            for p in players:
                o = P()
                o.name, o.style, o.active, o.stack, o.total_invested = p["name"], p["style"], p["active"], p["stack"], p["inv"]
                o.hand = [eval7.Card(c) for c in p["hand"]]
                plist.append(o)
            calls.clear()
            dash.clear()
            wsop.clear()
            hero_cards = [eval7.Card(c) for c in hero_hand] if hero_hand else None
            board_cards = [eval7.Card(c) for c in board]
            panel.update_analysis(plist, street, board_cards, hero_cards, list(hist), pot_arg, current_bet=cb,
                                  hero_bet=hb, hero_position=pos, bb_amount=bb, street_actions=sa_arg)
            st = random.getstate()
            nxt = random.random()
            random.setstate(st)

            ambig = bool(board) and 3 <= len(board) <= 4 and street != "River" and suit_ambiguous(board)
            lines = []
            for (nm, ritems, notation, expl, hits) in calls:
                g = tabs[nm].range_grid
                lines.append("t|%s|%s|%s|%s|%d:%s|%d:%s|%s|%s" % (
                    nm, J(notation), J(normalise(tabs[nm].headline.text(), ambig)), H(normalise(expl, ambig)),
                    len(ritems), H(canon_items(ritems)), len(hits), H(canon_items(hits)),
                    H(canon_items(g.range_weights.items())), H(canon_items(g.board_hits.items()))))
            for key, lab in (("pot", panel.pot_label), ("equity", panel.equity_label), ("potodds", panel.pot_odds_label),
                             ("implied", panel.implied_odds_label), ("outs", panel.outs_label),
                             ("scare", panel.scare_cards_label), ("texture", panel.board_texture_label),
                             ("made", panel.hero_made_label)):
                lines.append("l|%s|%s" % (key, J(normalise(lab.text(), False))))
            for key, lab in (("outs", panel.outs_label), ("scare", panel.scare_cards_label), ("equity", panel.equity_label)):
                lines.append("s|%s|%s" % (key, H(lab.styleSheet())))
            lines.append("adv|%s" % H(panel.advisor_advice.text()))
            lines.append("advs|%s" % H(panel.advisor_summary.text()))
            lines.append("act|%s" % H(panel.actions_label.text()))
            ht = panel.hero_tab
            lines.append("hero|count|%s" % J(ht._outs_count_label.text()))
            lines.append("hero|text|%s" % J(ht._outs_text.text()))
            lines.append("hero|made|%s" % J(ht._made_label.text()))
            lines.append("hero|c|%s" % H("\n".join(w.text() for w in (ht._commit_ratio, ht._commit_spr, ht._commit_equity, ht._commit_math))))
            if dash:
                lines.append("d|" + "|".join("%s=%s" % (k, V(dash[0][k])) for k in sorted(dash[0]) if k != "hero_hand"))
            else:
                lines.append("d|none")
            if wsop:
                lines.append("w|" + "|".join(V(x) for x in wsop[0]))
            else:
                lines.append("w|none")
            lines.append("fin|" + "|".join("%s=%d:%s" % (nm, len(rd), H(canon_items(rd.items()))) for nm, rd in panel.final_range_estimates.items()))
            lines.append("eqv|%s" % V(getattr(panel, "last_hero_equity_vs_ranges", None)))
            for key, hh in (("fh", panel.fiona_history), ("hh", panel.hero_history)):
                lines.append("%s|%d|%d|%d|%s" % (key, hh["vpip"], hh["pfr"], hh["hands"], H(",".join(map(str, hh["aggression"])))))
            lines.append("rng|%s" % F(nxt))

            if os.environ.get("DUMP_STATE") == "%d:%d" % (sid, idx):
                open(os.environ.get("DUMP_DIR", ".") + "/py_adv.txt", "w").write(panel.advisor_advice.text())
            grid = None
            if idx % 7 == 0 and calls:
                w, h = rg.choice([(520, 480), (300, 300), (1000, 700), (180, 200), (13 * 40, 13 * 40 + 9)])
                gname = calls[idx // 7 % len(calls)][0]
                ops, w, h = grab_ops(pk, tabs[gname].range_grid, w, h)
                hg_name = rg.choice(pnames)
                hgrid = pk.PlayerHistoryGrid()
                hdata = (win_data["hist"].get(hg_name, {}) if win_data else {})
                hgrid.set_history(hdata)
                w2, h2 = rg.choice([(420, 420), (300, 280), (1300, 1300), (200, 230)])
                hops, w2, h2 = grab_ops(pk, hgrid, w2, h2)
                if os.environ.get("DUMP_STATE") == "%d:%d" % (sid, idx):
                    open(os.environ.get("DUMP_DIR", ".") + "/py_ops.txt", "w").write("\n".join(ops))
                    open(os.environ.get("DUMP_DIR", ".") + "/py_hops.txt", "w").write("\n".join(hops))
                grid = {"tab": gname, "w": w, "h": h, "n": len(ops), "ops": H("\n".join(ops)),
                        "hist_player": hg_name, "hw": w2, "hh": h2, "hn": len(hops), "hops": H("\n".join(hops))}
            rec_out = {"t": "state", "s": sid, "i": idx, "in": inp, "out": lines, "ambig": ambig, "grid": grid}
            out.write(json.dumps(rec_out) + "\n")
            idx += 1
    out.close()

def outs_states(out_path):
    import pokerIQ as pk
    from PyQt6.QtWidgets import QApplication
    app = QApplication([])
    recs, _ = load_real()
    tab = pk.HeroOutsTab()
    roles = {}
    orig = tab._paint_cell

    def pc(cell, role):
        roles[id(cell)] = role
        return orig(cell, role)
    tab._paint_cell = pc
    rg = random.Random(424242)
    deck = [r + s for r in "23456789TJQKA" for s in "cdhs"]
    out = open(out_path, "w")
    n = 0

    def run(hero, board, dead, pot, to_call, stack, eq):
        nonlocal n
        roles.clear()
        tab.update_outs([c for c in hero] if hero is not None else hero, list(board), dead_cards=dead,
                        pot=pot, to_call=to_call, hero_stack=stack, equity_pct=eq)
        code = {"unknown": "u", "hole": "h", "board": "b", "out": "o", "dead": "d"}
        rs = "".join(code[roles[id(tab._cell_widgets[k])]] for k in tab._cell_widgets)
        rec = {"hero": hero, "board": board, "dead": dead, "pot": pot, "tc": to_call, "stk": stack,
               "eq": None if eq is None else F(eq),
               "made": tab._made_label.text(), "count": tab._outs_count_label.text(), "text": tab._outs_text.text(),
               "roles": rs, "c": [tab._commit_ratio.text(), tab._commit_spr.text(), tab._commit_equity.text(), tab._commit_math.text()]}
        out.write(json.dumps(rec) + "\n")
        n += 1

    def num():
        return rg.choice([None, 0, rg.randint(1, 30), rg.randint(10, 400), rg.randint(100, 5000), rg.randint(1000, 400000)])
    for r in recs[:900]:
        hero = r["hole"][0].split()
        full = r["board"].split()
        for k in (0, 3, 4, 5):
            if k and len(full) < k:
                continue
            board = full[:k]
            dead = []
            if rg.random() < 0.4:
                for h in r["hole"][1:]:
                    if rg.random() < 0.7:
                        dead.extend(h.split())
            eq = rg.choice([None, rg.random() * 100, 0.0, 100.0, rg.randint(5, 95) + 0.5])
            run(hero, board, dead, num(), num(), num(), eq)
    for _ in range(2500):
        k = rg.choice([0, 1, 2, 3, 3, 3, 4, 4, 4, 5])
        cards = rg.sample(deck, 2 + k + rg.randint(0, 4))
        hero = cards[:2] if rg.random() > 0.05 else (cards[:1] if rg.random() < 0.5 else [])
        board = cards[2:2 + k]
        dead = cards[2 + k:]
        eq = rg.choice([None, rg.random() * 100, rg.random() * 100])
        run(hero, board, dead, num(), num(), num(), eq)
    out.close()

def bump_states(out_path):
    import pokerIQ as pk
    from PyQt6.QtWidgets import QApplication
    app = QApplication([])
    rg = random.Random(31337)
    out = open(out_path, "w")
    W = pk.PokerWindow
    for case in range(300):
        stub = SimpleNamespace(_player_169_history={}, _hand_pfr_seen=set(), _hand_vpip_seen=set(),
                               _fresh_169_cell=W._fresh_169_cell)
        ops = []
        keys = ["AA", "AKs", "T9o", "72o", "??", "", "KQs"]
        pls = ["Hero", "Tim", "Fiona"]
        for _ in range(rg.randint(5, 60)):
            kind = rg.choice(["seen", "action", "action", "outcome", "newhand"])
            p, k = rg.choice(pls), rg.choice(keys)
            if kind == "seen":
                op = ["seen", p, k]
                W._bump_169_seen(stub, p, k)
            elif kind == "action":
                op = ["action", p, k, rg.choice("fcr"), rg.choice(pk.STREETS)]
                W._bump_169_action(stub, op[1], op[2], op[3], op[4])
            elif kind == "outcome":
                op = ["outcome", p, k, rg.randint(-50, 80), rg.random() < 0.4]
                W._bump_169_outcome(stub, op[1], op[2], op[3], op[4])
            else:
                op = ["newhand"]
                stub._hand_pfr_seen.clear()
                stub._hand_vpip_seen.clear()
            ops.append(op)
        res = [[nm, [[hk, [c[f] for f in ("seen", "played", "raised", "called", "folded", "won", "lost", "net_cash")]]
                     for hk, c in d.items()]] for nm, d in stub._player_169_history.items()]
        out.write(json.dumps({"ops": ops, "res": res}) + "\n")
    cls = []
    ranks = "23456789TJQKA"
    for r1 in ranks:
        for r2 in ranks:
            for s1 in "cdhs":
                for s2 in "cdhs":
                    if r1 + s1 == r2 + s2:
                        continue
                    cls.append([[r1 + s1, r2 + s2], W._hand_class([r1 + s1, r2 + s2])])
    out.write(json.dumps({"hand_class": cls}) + "\n")
    out.close()

def replay_cases(out_dir):
    import pokerIQ as pk
    os.makedirs(out_dir, exist_ok=True)
    recs, lineup = load_real()
    rg = random.Random(99)
    cases = []
    stdin_real = sys.stdin
    out_real = sys.stdout

    def run(path, cmds):
        sys.stdin = io.StringIO("".join(c + "\n" for c in cmds))
        buf = io.StringIO()
        sys.stdout = buf
        try:
            pk.replay_log_file(path)
        finally:
            sys.stdout = out_real
            sys.stdin = stdin_real
        return buf.getvalue()

    def session_log(match, first, count, header=True, crlf=False, with_hand_hdr=True):
        ms = [r for r in recs if r["match"] == match][first:first + count]
        parts = []
        if header:
            parts.append("=" * 60 + "\nPOKER LEARNING GAME - SESSION LOG\nStarted: 2026-11-30 10:30:15\n" + "=" * 60 + "\n")
        for k, r in enumerate(ms):
            if with_hand_hdr:
                parts.append("\n" + "=" * 60 + "\n")
                parts.append("HAND #%d - %02d:%02d:%02d\n" % (first + k + 1, 10, k % 60, (k * 7) % 60))
                parts.append("=" * 60 + "\n")
            for l in r["log"]:
                parts.append(l + "\n")
        t = "".join(parts)
        return t.replace("\n", "\r\n") if crlf else t

    def annotation(match, first, count, style):
        ms = [r for r in recs if r["match"] == match][first:first + count]
        parts = ["Annotated session\n"]
        for k, r in enumerate(ms):
            parts.append("\n" + "=" * 60 + "\nHAND #%d - 10:00:00\n" % (first + k + 1) + "=" * 60 + "\n")
            parts.extend(l + "\n" for l in r["log"][:8])
            if (k + style) % 3 == 0:
                parts.append("HAND INTERPRETATION\nClaude analysis of the pot:\n  the raise was a squeeze.\n"
                             "STRATEGIC mini review follows\nNote: the call was thin.\n")
            elif (k + style) % 3 == 1:
                parts.append("commentary: fold earlier\nSecond line\n\n")
            else:
                parts.append("nothing special here\n")
        return "".join(parts)

    n = 0
    for case in range(40):
        match = case % 4 + 1
        first = rg.randint(0, 900)
        count = rg.choice([1, 2, 3, 5, 9, 20])
        name = "session_%02d.txt" % case
        crlf = case % 9 == 4
        text = session_log(match, first, count, header=case % 5 != 3, crlf=crlf)
        if case == 7:
            text = "no hands in here\njust text\n"
        if case == 8:
            text = ""
        if case == 11:
            text = "=" * 61 + "\nHAND #4\nabc\n" + "=" * 60 + "\nHAND #x\n" + session_log(match, first, 2, header=False)
        path = os.path.join(out_dir, name)
        open(path, "w", newline="").write(text)
        if case % 3 == 0 or case == 11:
            open(os.path.join(out_dir, name.replace(".txt", "_annotated.txt")), "w").write(annotation(match, first, count, case))
        nh = text.count("HAND #")
        cmds_sets = [[], ["q"], [""] * (count + 2), ["3", "", "", "q"], ["1", "2", "999", "", "Q"],
                     ["  ", "x", "00002", "0", "", ""], ["%d" % (first + 2), "%d" % (first + 1), ""]]
        for cmds in cmds_sets:
            expect = run(path, cmds)
            cases.append({"file": name, "cmds": cmds, "out": expect})
            n += 1
    cases.append({"file": "does_not_exist.txt", "cmds": [], "out": run("does_not_exist.txt", []), "relative": True})
    json.dump(cases, open(os.path.join(out_dir, "expected.json"), "w"), indent=0)
    print("cases", len(cases))


def main():
    mode = sys.argv[1]
    if mode == "tom":
        tom_session(int(sys.argv[2]), sys.argv[3])
    elif mode == "outs":
        outs_states(sys.argv[2])
    elif mode == "bump":
        bump_states(sys.argv[2])
    elif mode == "replay":
        replay_cases(sys.argv[2])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
