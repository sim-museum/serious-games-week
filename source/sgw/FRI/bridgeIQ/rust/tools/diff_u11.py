#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Differential checks of the Rust U11 features against the PyQt code, no window shown (example `u11_dump`, built already).

  venv/bin/python rust/tools/diff_u11.py tables WORKDIR          the three reference dialogs' data (IMP table, Probabilities, Scoring Reference) v the
                                                                 Rust tables, and PyQt's numbers v the scoring engine / exact counting (PyQt bugs listed)
  venv/bin/python rust/tools/diff_u11.py convert N SEED WORKDIR  DealConverterDialog (code -> PBN, PBN -> code, the deal info) v Rust on N random deals
  venv/bin/python rust/tools/diff_u11.py record N SEED WORKDIR   AuctionTricksDialog (auction grid, tricks grid, the cards-still-out lines, built on an
                                                                 offscreen QApplication) v Rust on N random positions
  venv/bin/python rust/tools/diff_u11.py export N SEED WORKDIR   MainWindow._render_board_html v Rust export_html, byte for byte
  venv/bin/python rust/tools/diff_u11.py help WORKDIR            Bridge for Programmers (the Markdown, byte for byte) and the Quick Help lines kept
  venv/bin/python rust/tools/diff_u11.py config WORKDIR          ConfigManager.get_config_summary v config_summary on several settings
Exit 0 only when nothing differs (the PyQt bugs the checks find are printed as "PyQt bug" and are not differences: Rust has the fix).
"""
import ast
import html
import json
import os
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
os.environ["BIQ_BID_SIM"] = "0"
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u11_dump")
ENV = dict(os.environ, IQ_LLM_BASE_URL="http://127.0.0.1:9/v1", IQ_LLM_KEEP_WARM="0")

BUGS = []
DIFFS = []


def run_rust(cmd, inp, work):
    os.makedirs(work, exist_ok=True)
    rs_in, rs_out = os.path.join(work, f"{cmd}_in.json"), os.path.join(work, f"{cmd}_rust.json")
    json.dump(inp, open(rs_in, "w"))
    subprocess.check_call([EX, cmd, rs_in, rs_out], env=ENV)
    return json.load(open(rs_out))


def diff(what, a, b):
    if a != b:
        DIFFS.append(what)
        if len(DIFFS) <= 12:
            print("DIFF", what, "\n   python:", repr(a)[:300], "\n   rust:  ", repr(b)[:300])


def bug(text):
    BUGS.append(text)
    print("PyQt bug:", text)


def strip(t):
    return html.unescape(re.sub(r"<[^>]+>", "", t))


def source_literal(path, func, var):
    """The literal assigned to `var` inside function `func` of a source file (the dialogs keep some tables in local variables)."""
    tree = ast.parse(open(os.path.join(ROOT, "bridgeIQ", path), encoding="utf-8").read())
    for fn in ast.walk(tree):
        if isinstance(fn, ast.FunctionDef) and fn.name == func:
            for n in ast.walk(fn):
                if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == var for t in n.targets):
                    return ast.literal_eval(n.value)
    raise KeyError(var)

def check_tables(work):
    from backend.models import Contract, Suit, Seat
    from backend.scoring import calculate_contract_score, diff_to_imps
    from ui.dialogs import info_tables as T

    r = run_rust("tables", [], work)
    diff("imp rows", [[a, b] for a, b in T.IMPTableDialog.IMP_TABLE], r["imp"])
    bad = []
    for d in range(0, 6001, 10):
        want = None
        for label, imps in T.IMPTableDialog.IMP_TABLE:
            if label.endswith("+"):
                lo, hi = int(label[:-1]), 10**9
            else:
                lo, hi = (int(x) for x in label.split("-"))
            if lo <= d <= hi:
                want = imps
        if want != diff_to_imps(d):
            bad.append((d, want, diff_to_imps(d)))
    if bad:
        bug(f"IMP table rows disagree with diff_to_imps at {len(bad)} differences, first {bad[:3]}")
    diff("imp rust v engine", [], r["imp_mismatch"])

    py_trick = [list(x) for x in T.ScoringReferenceDialog.TRICK_SCORES]
    diff("trick scores", py_trick, r["trick_scores"])
    suits = {"1♣/1♦": (1, Suit.CLUBS), "1♥/1♠": (1, Suit.HEARTS), "1NT": (1, Suit.NOTRUMP), "2♣/2♦": (2, Suit.CLUBS),
             "2♥/2♠": (2, Suit.HEARTS), "2NT": (2, Suit.NOTRUMP), "3♣/3♦": (3, Suit.CLUBS), "3♥/3♠": (3, Suit.HEARTS),
             "3NT": (3, Suit.NOTRUMP)}
    for lab, u, d, rd in py_trick:
        lv, su = suits[lab]
        s0 = calculate_contract_score(Contract(lv, su, False, False, Seat.SOUTH), 6 + lv, False)
        t = s0 - (300 if s0 >= 400 else 50)
        dd = calculate_contract_score(Contract(lv, su, True, False, Seat.SOUTH), 6 + lv, False) - 50 - (300 if 2 * t >= 100 else 50)
        rr = calculate_contract_score(Contract(lv, su, False, True, Seat.SOUTH), 6 + lv, False) - 100 - (300 if 4 * t >= 100 else 50)
        if (str(t), str(dd), str(rr)) != (u, d, rd):
            bug(f"trick score row {lab}: PyQt {u}/{d}/{rd}, engine {t}/{dd}/{rr}")

    eng = []
    for down in range(1, 6):
        row = [f"{down} down"]
        for dbl in (0, 1, 2):
            for vul in (False, True):
                row.append(str(-calculate_contract_score(Contract(4, Suit.HEARTS, dbl == 1, dbl == 2, Seat.SOUTH), 10 - down, vul)))
        eng.append(row)
    diff("undertricks (rust v engine)", eng, r["undertricks"])
    pyq = [list(x) for x in T.ScoringReferenceDialog.UNDERTRICKS]
    cells = [(i, j, pyq[i][j], eng[i][j]) for i in range(5) for j in range(7) if pyq[i][j] != eng[i][j]]
    if cells:
        bug(f"Undertricks table: {len(cells)} cells differ from the engine (row, column, PyQt, engine): {cells}")
    diff("undertrick diff list", [list(c) for c in cells], [[a, b, c, d] for a, b, c, d in r["undertrick_diffs"]])

    py_bonus = source_literal("ui/dialogs/info_tables.py", "_setup_ui", "bonuses") if False else None
    tree = ast.parse(open(os.path.join(ROOT, "bridgeIQ/ui/dialogs/info_tables.py"), encoding="utf-8").read())
    for n in ast.walk(tree):
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "bonuses" for t in n.targets):
            py_bonus = [list(x) for x in ast.literal_eval(n.value)]
    diff("bonuses", py_bonus, r["bonuses"])
    fin = None
    for n in ast.walk(tree):
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "finesses" for t in n.targets):
            fin = [list(x) for x in ast.literal_eval(n.value)]
    diff("finesses", fin, r["finesses"])

    py_breaks = [[n, d, f"{p}"] for n, ds in T.ProbabilitiesDialog.PROBABILITIES for d, p in ds]
    diff("suit breaks", py_breaks, [[b["n"], b["dist"], b["pyqt"]] for b in r["breaks"]])
    worst = max(abs(float(b["pyqt"]) - b["exact"]) for b in r["breaks"])
    for b in r["breaks"]:
        if abs(float(b["pyqt"]) - b["exact"]) > 0.75:
            bug(f"Suit break {b['n']} cards {b['dist']}: PyQt {b['pyqt']}%, exact {b['exact']:.2f}%")
    print(f"suit breaks: {len(r['breaks'])} rows, worst PyQt error {worst:.2f} points")
    diff("hcp rows", [[h, p] for h, p in T.ProbabilitiesDialog.HCP_DISTRIBUTION], [[h["hcp"], h["pyqt"]] for h in r["hcp"]])
    badh = []
    for h in r["hcp"]:
        e, p = h["exact"], h["pyqt"]
        if abs(e - p) > max(0.006, 0.05 * e):
            badh.append((h["hcp"], p, round(e, 6)))
        py_cell = f"{p:.4f}%" if p < 0.01 else f"{p:.2f}%"
        if p < 0.01 and py_cell != h["cell"] and p >= 0.0001:
            DIFFS.append("hcp cell format")
    if badh:
        bug(f"HCP distribution: {len(badh)} rows more than 5% (or 0.006 points) off the exact chance: {badh}")
    tiny = [h["hcp"] for h in r["hcp"] if h["pyqt"] < 0.0001]
    if tiny:
        bug(f"HCP rows {tiny} print as 0.0000% in PyQt (f'{{p:.4f}}%'); Rust prints them in scientific form")
    print("tables: rows compared", len(py_trick) + len(pyq) + len(py_bonus) + len(py_breaks) + len(r["hcp"]) + len(fin) + len(T.IMPTableDialog.IMP_TABLE))
    return len(py_trick) + len(pyq) + len(py_bonus) + len(py_breaks) + len(r["hcp"]) + len(fin) + len(T.IMPTableDialog.IMP_TABLE)

def rand_deal(rng):
    from backend.models import Card, Hand, Rank, Seat, Suit
    deck = [Card(Suit(s), Rank(r)) for s in range(4) for r in range(13)]
    rng.shuffle(deck)
    return {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}


def cstr(c):
    return c.suit.to_char() + c.rank.to_char()


def hands_json(hands):
    return {s.to_char(): [cstr(c) for c in h.cards] for s, h in hands.items()}

def check_convert(n, seed, work):
    from backend.models import Seat
    from backend.pavlicek import deal_to_hand_code
    from ui.dialogs.deal_converter import DealConverterDialog as D

    rng = random.Random(seed)

    class Fake:
        _get_distribution = D._get_distribution
        _hands_to_pbn = D._hands_to_pbn
        _pbn_to_hands = D._pbn_to_hands

        class _L:
            def __init__(self):
                self.t = ""

            def setText(self, t):
                self.t = t

        def __init__(self):
            self.deal_info = Fake._L()

    D_show = D._show_deal_info
    cases, exp = [], []
    for i in range(n):
        hands = rand_deal(rng)
        f = Fake()
        pbn = f._hands_to_pbn(hands)
        code = deal_to_hand_code(hands)
        D_show(f, hands)
        info = f.deal_info.t
        cases.append({"op": "code2pbn", "arg": code})
        exp.append({"ok": True, "out": pbn, "info": info})
        first = rng.choice("NESW")
        order = [Seat((Seat.from_char(first) + k) % 4) for k in range(4)]
        text = first + ":" + " ".join(hands[s].to_pbn() for s in order)
        if first == "N" and rng.random() < 0.3:
            text = " ".join(hands[s].to_pbn() for s in order)
        f2 = Fake()
        h2 = f2._pbn_to_hands(text)
        D_show(f2, h2)
        cases.append({"op": "pbn2code", "arg": text})
        exp.append({"ok": True, "out": deal_to_hand_code(h2), "info": f2.deal_info.t})
    junk = [("pbn2code", "N:AKQ.JT9.87.6543 QJT.876.543.AKQJ 987.AKQ.AKQ.T987"), ("pbn2code", "garbage"), ("code2pbn", "ZZZ-not")]
    for op, arg in junk:
        cases.append({"op": op, "arg": arg})
    res = run_rust("convert", cases, work)
    for i, (c, e, g) in enumerate(zip(cases, exp, res)):
        diff(f"convert {i} {c['op']} {c['arg'][:30]}", e, {k: g.get(k) for k in e})
    f = Fake()
    try:
        f._pbn_to_hands("N:AKQ.JT9.87.6543 QJT.876.543.AKQJ 987.AKQ.AKQ.T987")
        h = f._pbn_to_hands("N:AKQ.JT9.87.6543 QJT.876.543.AKQJ 987.AKQ.AKQ.T987 -.-.-.-")
        deal_to_hand_code(h)
        bug("PBN -> Code: a deal whose hands do not hold 13 cards each is converted without a word")
    except Exception as ex:
        bug(f"PBN -> Code: an invalid deal ends in {type(ex).__name__} (no message); Rust says what is wrong")
    for g in res[-3:]:
        if g["ok"] and g is res[-3]:
            DIFFS.append("rust accepted an invalid PBN deal")
    print("convert: cases", len(cases))
    return len(cases)

def rand_play(rng, hands, ncomplete, ncur):
    from backend.models import Seat, Suit, Trick
    trump = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
    rem = {s: list(h.cards) for s, h in hands.items()}
    leader = Seat(rng.randrange(4))
    tricks = []
    cur = None
    for t in range(ncomplete + (1 if ncur else 0)):
        tr = Trick(cards=[], leader=leader)
        want = 4 if t < ncomplete else ncur
        for k in range(want):
            seat = Seat((leader + k) % 4)
            hand = rem[seat]
            legal = hand
            if tr.cards:
                follow = [c for c in hand if c.suit == tr.cards[0].suit]
                legal = follow or hand
            c = rng.choice(legal)
            hand.remove(c)
            tr.add_card(c, trump)
        if t < ncomplete:
            tricks.append(tr)
            leader = tr.winner
        else:
            cur = tr
    return tricks, cur, rem


def rand_auction(rng):
    from backend.models import Bid, Suit
    kind = rng.random()
    toks = []
    if kind < 0.1:
        toks = ["P"] * 4
    elif kind < 0.25:
        toks = []
    else:
        n = rng.randint(1, 12)
        lvl = 1
        for _ in range(n):
            r = rng.random()
            if r < 0.35:
                toks.append("P")
            elif r < 0.42:
                toks.append("X")
            elif r < 0.46:
                toks.append("XX")
            else:
                toks.append(f"{min(7, lvl)}{rng.choice('CDHSN')}")
                if rng.random() < 0.4:
                    lvl += 1
        if rng.random() < 0.5:
            toks += ["P", "P", "P"]
    bids = []
    for t in toks:
        if t == "P":
            bids.append(Bid.make_pass())
        elif t == "X":
            bids.append(Bid.make_double())
        elif t == "XX":
            bids.append(Bid.make_redouble())
        else:
            suit = {"C": Suit.CLUBS, "D": Suit.DIAMONDS, "H": Suit.HEARTS, "S": Suit.SPADES, "N": Suit.NOTRUMP}[t[1]]
            bids.append(Bid(level=int(t[0]), suit=suit))
    return toks, bids


def trick_json(tr):
    return {"leader": tr.leader.to_char(), "cards": [cstr(c) for c in tr.cards], "winner": tr.winner.to_char() if tr.winner else ""}


def check_record(n, seed, work):
    from PyQt6.QtWidgets import QApplication, QLabel
    from backend.models import BoardState, Seat, Suit, Vulnerability, Hand
    from ui.dialogs.auction_tricks_dialog import AuctionTricksDialog

    spade_bids = [0]

    app = QApplication.instance() or QApplication([])
    rng = random.Random(seed)
    cases, exp = [], []
    for i in range(n):
        hands = rand_deal(rng)
        ncomplete = rng.choice([0, 0, 1, 2, 3, 5, 8, 11, 13])
        ncur = 0 if ncomplete == 13 else rng.choice([0, 0, 1, 2, 3])
        tricks, cur, rem = rand_play(rng, hands, ncomplete, ncur)
        toks, bids = rand_auction(rng)
        dealer = Seat(rng.randrange(4))
        vis = [rng.random() < 0.5 for _ in range(4)]
        if rng.random() < 0.15:
            vis = [False] * 4
        if rng.random() < 0.15:
            vis = [True] * 4
        board = BoardState(board_number=1, dealer=dealer, vulnerability=Vulnerability.NONE,
                           hands={s: Hand(cards=list(rem[s])) for s in Seat}, auction=bids, tricks=tricks, current_trick=cur)
        tinfo = []
        for tr in tricks:
            tinfo.append({"leader": tr.leader.to_char(), "cards": {Seat((tr.leader + k) % 4).to_char(): c for k, c in enumerate(tr.cards)},
                          "winner": tr.winner.to_char() if tr.winner else ""})
        dlg = AuctionTricksDialog(None, board=board, tricks=tinfo, visible_seats={Seat(k) for k in range(4) if vis[k]})
        ac = {}
        g = dlg.auction_grid
        for k in range(g.count()):
            r, c, _, _ = g.getItemPosition(k)
            ac[(r, c)] = strip(g.itemAt(k).widget().text())
        tc = {}
        if tricks:
            g = dlg.tricks_grid
            for k in range(g.count()):
                r, c, _, _ = g.getItemPosition(k)
                tc[(r, c)] = strip(g.itemAt(k).widget().text())
        lines = []
        fr = dlg._build_remaining_frame()
        if fr is not None:
            lay = fr.layout()
            for k in range(lay.count()):
                w = lay.itemAt(k).widget()
                if isinstance(w, QLabel):
                    lines.append(strip(w.text()))
        for idx, bd in enumerate(bids):
            if not (bd.is_pass or bd.is_double or bd.is_redouble) and bd.suit == Suit.SPADES:
                pos = divmod(int(dealer) + idx, 4)
                assert ac[pos] == f"{bd.level}NT"
                ac[pos] = f"{bd.level}\u2660"
                spade_bids[0] += 1
        passed_out = bool(bids) and len(bids) >= 4 and all(b.is_pass for b in bids)
        if passed_out:
            ac = {k: v for k, v in ac.items() if v != "?"}
        exp.append({"auction": ac, "tricks": tc, "lines": lines, "passed_out": passed_out})
        cases.append({"dealer": dealer.to_char(), "auction": toks, "tricks": [trick_json(t) for t in tricks],
                      "current": trick_json(cur) if cur else None, "hands": hands_json({s: Hand(cards=rem[s]) for s in Seat}), "visible": vis})
        dlg.deleteLater()
    res = run_rust("record", cases, work)
    n_cells = 0
    for i, (e, g) in enumerate(zip(exp, res)):
        rc = {}
        for r, row in enumerate(g["auction"]):
            for c, t in enumerate(row):
                if t != "":
                    rc[(r, c)] = t
        n_cells += len(rc)
        diff(f"record {i} auction", e["auction"], rc)
        tc = {}
        for r, (lead, cards, win) in enumerate(g["tricks"]):
            tc[(r, 0)] = lead
            for c, t in enumerate(cards):
                tc[(r, c + 1)] = t
        n_cells += len(tc)
        diff(f"record {i} tricks", e["tricks"], tc)
        lines = [f"{s} {l}" for s, l in g["unseen"]]
        n_cells += len(lines)
        diff(f"record {i} still-out lines", e["lines"], lines)
    if spade_bids[0]:
        bug(f"Record: a spade bid is drawn as 'NT' (`if suit:` is False for SPADES = 0): {spade_bids[0]} bids in {n} auctions; Rust draws the spade")
    po = sum(1 for e in exp if e["passed_out"])
    if po:
        bug(f"Record: after a passed-out auction PyQt still shows a '?' for the next bidder ({po} of {n} cases); Rust shows none")
    print("record: cases", n, "cells/lines compared", n_cells)
    return n

def check_export(n, seed, work):
    from backend.models import BoardState, Contract, Hand, Seat, Suit, Vulnerability, Bid
    from ui.main_window import MainWindow

    rng = random.Random(seed)
    cases, exp = [], []
    for i in range(n):
        hands = rand_deal(rng)
        ncomplete = rng.choice([0, 0, 3, 13, 13])
        tricks, cur, rem = rand_play(rng, hands, ncomplete, 0)
        toks, bids = rand_auction(rng)
        dealer = Seat(rng.randrange(4))
        vul = rng.choice(list(Vulnerability))
        contract = None
        if rng.random() < 0.7:
            contract = Contract(rng.randint(1, 7), rng.choice(list(Suit)), rng.random() < 0.2, False, Seat(rng.randrange(4)))
            if contract.doubled and rng.random() < 0.3:
                contract = Contract(contract.level, contract.suit, False, True, contract.declarer)
        dt = rng.randint(0, 13)
        board = BoardState(board_number=rng.randint(1, 999), dealer=dealer, vulnerability=vul, hands=hands, auction=bids, tricks=tricks,
                           contract=contract, declarer_tricks=dt)
        exp.append(MainWindow._render_board_html(None, board))
        cases.append({"number": board.board_number, "dealer": dealer.to_char(), "vul": vul.value, "hands": hands_json(hands), "auction": toks,
                      "tricks": [trick_json(t) for t in tricks], "declarer_tricks": dt,
                      "contract": None if contract is None else {"level": contract.level, "suit": contract.suit.to_char(), "doubled": contract.doubled,
                                                                    "redoubled": contract.redoubled, "declarer": contract.declarer.to_char()}})
    res = run_rust("export", cases, work)
    for i, (e, g) in enumerate(zip(exp, res)):
        diff(f"export {i}", e, g)
    print("export: boards", n, "bytes compared", sum(len(e) for e in exp))
    return n

def check_help(work):
    from ui.dialogs.programming_help import ROSETTA_HELP_MARKDOWN
    r = run_rust("help", [], work)
    diff("rosetta markdown", ROSETTA_HELP_MARKDOWN, r["rosetta_md"])
    tree = ast.parse(open(os.path.join(ROOT, "bridgeIQ/ui/main_window.py"), encoding="utf-8").read())
    help_text = None
    for fn in ast.walk(tree):
        if isinstance(fn, ast.FunctionDef) and fn.name == "_on_help":
            for n in ast.walk(fn):
                if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "help_text" for t in n.targets):
                    help_text = ast.literal_eval(n.value)
    py_lines = set(help_text.split("\n"))
    rust_lines = r["help"].split("\n")
    for k in r["kept"]:
        if k not in py_lines:
            DIFFS.append(f"kept line is not PyQt's: {k}")
        if k not in rust_lines:
            DIFFS.append(f"kept line missing from the Rust help: {k}")
    dropped = [l for l in help_text.split("\n") if l.strip() and l not in rust_lines]
    print(f"help: {len(r['kept'])} PyQt lines kept word for word, {len(dropped)} replaced (they describe PyQt's flow bar: {dropped[:2]}...)")
    text = r["rosetta_text"]
    for needle in ("Rust", "Precision", "IPC"):
        if needle not in text:
            DIFFS.append(f"rosetta text lost {needle}")
    return 1 + len(r["kept"])

def check_config(work):
    from types import SimpleNamespace as NS
    from backend.config import ConfigManager, SuitLayout
    cases, exp = [], []
    rng = random.Random(7)
    for i in range(8):
        pl = [(rng.choice(["HUMAN", "COMPUTER"]), rng.choice(["SAYC", "TwoOverOne", "Precision90M", "StandardAcol"])) for _ in range(4)]
        v = dict(version=rng.choice(["17.1", "0.1.0"]), players=[list(p) for p in pl], strength_ns=rng.choice(["a", "b c"]), strength_ew="d", system_ns=pl[0][1], system_ew=pl[1][1],
                 scoring=rng.choice(["imp", "mp", "rubber"]), deal_source=rng.choice(["number", "file"]), comparison=rng.choice(["closed room", "none"]),
                 single_click=rng.random() < 0.5, shdc=rng.random() < 0.5, swap_ns=rng.random() < 0.5, logging=rng.random() < 0.5, cheating=rng.choice(["never", "open hands"]))
        cfg = NS(version=v["version"],
                 north=NS(player_type=NS(name=pl[0][0]), bidding_system=pl[0][1]), east=NS(player_type=NS(name=pl[1][0]), bidding_system=pl[1][1]),
                 south=NS(player_type=NS(name=pl[2][0]), bidding_system=pl[2][1]), west=NS(player_type=NS(name=pl[3][0]), bidding_system=pl[3][1]),
                 strength_ns=v["strength_ns"], strength_ew=v["strength_ew"], bidding_system_ns=v["system_ns"], bidding_system_ew=v["system_ew"],
                 match=NS(scoring_method=NS(value=v["scoring"]), deal_source=v["deal_source"], comparison=NS(value=v["comparison"])),
                 preferences=NS(single_click=v["single_click"], suit_layout=SuitLayout.SHDC if v["shdc"] else SuitLayout.SHCD, swap_ns_declarer=v["swap_ns"], log_enabled=v["logging"]),
                 cheating=NS(value=v["cheating"]))
        exp.append(ConfigManager.get_config_summary(NS(config=cfg)))
        cases.append(v)
    res = run_rust("config", cases, work)
    for i, (e, g) in enumerate(zip(exp, res)):
        diff(f"config {i}", e.replace("BridgeIQ Configuration Summary", "Bridge Configuration Summary", 1), g)
    print("config: summaries", len(cases), "lines", sum(len(e.split(chr(10))) for e in exp))
    return len(cases)


def main():
    a = sys.argv[1:]
    cmd = a[0]
    total = 0
    if cmd == "tables":
        total = check_tables(a[1])
    elif cmd == "convert":
        total = check_convert(int(a[1]), int(a[2]), a[3])
    elif cmd == "record":
        total = check_record(int(a[1]), int(a[2]), a[3])
    elif cmd == "export":
        total = check_export(int(a[1]), int(a[2]), a[3])
    elif cmd == "help":
        total = check_help(a[1])
    elif cmd == "config":
        total = check_config(a[1])
    else:
        print(__doc__)
        os._exit(2)
    print(f"{cmd}: {total} items compared, {len(DIFFS)} differences, {len(BUGS)} PyQt bugs noted")
    sys.stdout.flush()
    os._exit(1 if DIFFS else 0)


if __name__ == "__main__":
    main()
