#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Differential check of the Rust analysis view (biq_ui::analysis) against PyQt's TeachingView, no window shown.

  venv/bin/python rust/tools/diff_analysis.py gen   N SEED POSITIONS.json   random positions + the Python panes (3 detail levels)
  venv/bin/python rust/tools/diff_analysis.py check POSITIONS.json RUST.json   compare the Rust example's output with them
  venv/bin/python rust/tools/diff_analysis.py run   N SEED WORKDIR          gen, run `analysis_dump`, check (cargo by full path)

A position is a random deal, a random legal auction, the contract the auction ends in and k random legal cards played
(k = 0..52), seen from a random seat (that seat, dummy once the opening lead is out, everyone sometimes). Texts are
compared with all whitespace removed (the panes are rich text; the words, numbers and symbols must agree).
The Python panes are read from the real TeachingView (offscreen Qt, temp CONFIG / QSettings / HOME). Two things are
switched off in the Python side because they are not ported (listed in the report): the Monte-Carlo posterior
(random; Expert only) and the book-grounded coaching note / whole-deal plan / play narrator line (BIQ_U8_COACH=0 switches them off; U8c ported them).
"""
import html as _html
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
REAL_HOME = os.path.expanduser("~")
DETAILS = ["Beginner", "Intermediate", "Expert"]


def plain(h):
    h = re.sub(r"<(br|hr|/tr|/td|/div|/p)[^>]*>", " ", h or "", flags=re.I)
    h = re.sub(r"<[^>]+>", "", h)
    h = _html.unescape(h).replace(" ", " ").replace("　", " ")
    return re.sub(r"\s+", "", h)


def _setup_qt():
    from PyQt6.QtCore import QSettings
    from PyQt6.QtWidgets import QApplication
    app = QApplication.instance() or QApplication([])
    tmp = tempfile.mkdtemp(prefix="diff_analysis_")
    os.environ["HOME"] = tmp
    import backend.config as cfg
    d = os.path.join(tmp, "CONFIG")
    shutil.copytree(cfg.ConfigManager.CONFIG_DIR, d)
    cfg.ConfigManager.CONFIG_DIR = cfg.Path(d)
    QSettings.setDefaultFormat(QSettings.Format.IniFormat)
    for fmt in (QSettings.Format.IniFormat, QSettings.Format.NativeFormat):
        QSettings.setPath(fmt, QSettings.Scope.UserScope, tmp)
    return app


def _bid_json(b):
    if b.is_pass:
        return {"p": 1}
    if b.is_double:
        return {"d": 1}
    if b.is_redouble:
        return {"r": 1}
    return {"l": b.level, "s": b.suit.to_char()}


def make_position(rng, i):
    from backend.models import (Bid, BoardState, Card, Contract, Hand, Rank, Seat, Suit, Trick, Vulnerability)
    from backend.bid_sim import final_contract
    codes = list(range(52))
    rng.shuffle(codes)
    hands = {}
    for s in Seat:
        hands[s] = Hand([Card.from_code52(c) for c in codes[s * 13:(s + 1) * 13]])
    dealer = Seat(rng.randrange(4))
    vul = rng.choice(list(Vulnerability))
    while True:
        auction, seat, high, last_bid_seat, dbl, passes = [], dealer, None, None, 0, 0
        p_pass = rng.choice([0.4, 0.55, 0.7])
        for _ in range(60):
            opts = ["p"]
            if rng.random() > p_pass:
                opts = ["b"]
            if high is not None and last_bid_seat is not None and last_bid_seat.is_ns() != seat.is_ns() and dbl == 0 and rng.random() < 0.1:
                opts = ["d"]
            if dbl == 1 and last_bid_seat is not None and last_bid_seat.is_ns() == seat.is_ns() and rng.random() < 0.3:
                opts = ["r"]
            if opts[0] == "b":
                cands = [(lv, st) for lv in range(1, 8) for st in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP)
                         if high is None or (lv, [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP].index(st)) > high]
                cands = [c for c in cands if c[0] <= (high[0] + 2 if high else 3) or rng.random() < 0.05]
                if not cands:
                    opts = ["p"]
                else:
                    lv, st = rng.choice(cands[:6]) if rng.random() < 0.8 else rng.choice(cands)
                    auction.append(Bid(level=lv, suit=st))
                    high = (lv, [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP].index(st))
                    last_bid_seat, dbl, passes = seat, 0, 0
                    seat = seat.next()
                    continue
            if opts[0] == "d":
                auction.append(Bid.make_double()); dbl = 1; passes = 0
            elif opts[0] == "r":
                auction.append(Bid.make_redouble()); dbl = 2; passes = 0
            else:
                auction.append(Bid.make_pass()); passes += 1
            seat = seat.next()
            if high is not None and passes >= 3:
                break
            if high is None and passes >= 4:
                break
        if high is not None and passes >= 3:
            break
    lv, st, decl, d = final_contract(auction, dealer)
    contract = Contract(lv, st, doubled=d == 1, redoubled=d == 2, declarer=decl)
    trump = None if st == Suit.NOTRUMP else st
    k = rng.choice([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 50, 51, 52])
    k = min(52, max(0, k + rng.randrange(-1, 2)))
    live = {s: Hand(list(h.cards)) for s, h in hands.items()}
    tricks, cur, plays = [], Trick(cards=[], leader=decl.next()), []
    dt = dft = 0
    for _ in range(k):
        seat = Seat((cur.leader + len(cur.cards)) % 4)
        cs = live[seat].cards
        if cur.cards:
            f = [c for c in cs if c.suit == cur.cards[0].suit]
            cs = f or cs
        c = rng.choice(cs)
        live[seat].remove_card(c)
        plays.append(c.code52())
        cur.add_card(c, trump)
        if len(cur.cards) == 4:
            tricks.append(cur)
            if cur.winner.is_ns() == decl.is_ns():
                dt += 1
            else:
                dft += 1
            cur = Trick(cards=[], leader=cur.winner)
    dummy = decl.partner()
    human = rng.choice([Seat.SOUTH, Seat.SOUTH, Seat.NORTH, Seat.EAST, Seat.WEST])
    vis = {human}
    if k >= 1:
        vis.add(dummy)
    if rng.random() < 0.15 or k == 52:
        vis = set(Seat)
    board = BoardState(board_number=i + 1, dealer=dealer, vulnerability=vul, hands=live, auction=auction,
                       contract=contract, tricks=tricks, current_trick=cur, declarer_tricks=dt, defense_tricks=dft)
    pos = {"id": i, "board": i + 1, "dealer": int(dealer), "vul": vul.name,
           "hands": {s.to_char(): hands[s].to_pbn() for s in Seat},
           "auction": [_bid_json(b) for b in auction],
           "contract": {"level": lv, "suit": st.to_char(), "dbl": int(d == 1), "rdbl": int(d == 2), "declarer": int(decl)},
           "plays": plays, "visible": sorted(int(s) for s in vis)}
    return pos, board, contract, decl, dummy, vis


def panes(view):
    out = {"contract": plain(view.p_contract.body.text()), "plan": plain(view.p_plan.body.text()),
           "count": plain(view.p_count.body.text()), "coach": plain(view.p_coach.body.text()),
           "centre": plain(view.centre.body.text())}
    for s in range(4):
        hw = view.hands[list(view.hands)[s]]
        st = hw._state
        out[f"h{s}"] = {"title": plain(st["title"]), "shape": plain(st["shape"]),
                        "rows": [[plain(st["rows"][su][0]), plain(st["rows"][su][1]), bool(st["rows"][su][2])]
                                 for su in sorted(st["rows"], key=int)]}
    return out


def post_json(p):
    """The posterior as plain lists (order kept where the Python's dict order decides a tie)."""
    if not p:
        return None
    return {"samples": p["samples"], "signals": bool(p["signals"]),
            "length": [[int(st), int(su), [[ln, v] for ln, v in d.items()]] for st, m in p["length"].items() for su, d in m.items()],
            "honour": sorted([[int(su) * 13 + int(r), sorted([[int(st), v] for st, v in m.items()])] for (su, r), m in p["honour"].items()]),
            "card": sorted([[int(c), sorted([[int(st), v] for st, v in m.items()])] for c, m in p["card"].items()]),
            "exp": [[int(st), int(su), v] for st, m in p["exp_length"].items() for su, v in m.items()]}


def whatif_ref(pos, board):
    """What the Python what-if line (backend/whatif_play.py) says at the position: seat to play, double dummy at the branch, every
    legal card's double-dummy tricks, the double-dummy card it would play."""
    from backend import whatif_play as wp
    from backend.models import Hand, Seat
    hands = {s: Hand.from_pbn(pos["hands"][s.to_char()]) for s in Seat}
    rec = list(board.tricks)
    if board.current_trick is not None and board.current_trick.cards:
        rec.append(board.current_trick)
    line = wp.WhatIfLine(hands, board.contract, board.auction, rec, len(pos["plays"]), {Seat.SOUTH},
                         board_number=board.board_number, dealer=board.dealer, vulnerability=board.vulnerability)
    tp = line.to_play()
    got = line.dd()
    cards = sorted([int(su) * 13 + int(r), v] for (su, r), v in got[1].items()) if got else []
    dc = line.dd_card() if tp is not None else None
    return {"to_play": None if tp is None else int(tp), "start_dd": line.start_dd, "cards": cards,
            "dd_card": None if dc is None else dc.code52()}


def gen(n, seed, path):
    app = _setup_qt()
    import ui.teaching_view as tv
    from backend.models import Seat
    if os.environ.get("BIQ_U8_COACH") == "0":
        import ui.coach_notes as cn
        cn.coaching_note = lambda *a, **k: ""
        cn.is_play_start = lambda b: False
        import backend.play_narrator as pn
        pn.narrate_board = lambda *a, **k: []
        pn.line_summary = lambda *a, **k: ""
    _orig_bayes = tv.bayes_distribution
    _seed = [0]
    if os.environ.get("BIQ_U8_POST") == "0":
        tv.bayes_distribution = lambda *a, **k: (_ for _ in ()).throw(RuntimeError("posterior off"))
    else:
        tv.bayes_distribution = lambda *a, **k: _orig_bayes(*a, rng=random.Random(_seed[0]), **k)
    view = tv.TeachingView()
    ns_c, ew_c, smith = (os.environ.get("BIQ_U8_CARDING", "Standard,Standard,Off").split(",") + ["Off"])[:3]
    view.ns_carding_combo.setCurrentText(ns_c)
    view.ew_carding_combo.setCurrentText(ew_c)
    view.smith_combo.setCurrentText(smith)
    biq = {"udca": bool(tv._app_default_udca()), "signalling": bool(tv._app_signalling_enabled())}
    rng = random.Random(seed)
    res = []
    for i in range(n):
        pos, board, contract, decl, dummy, vis = make_position(rng, i)
        pos["ref"] = {}
        pos["seed"] = _seed[0] = 1000 + i
        pos["carding"] = [ns_c, ew_c, smith]
        pos["biq"] = biq
        for d in DETAILS:
            view.detail_combo.setCurrentText(d)
            view.refresh(board=board, contract=contract, declarer=decl, dummy=dummy, visible_seats=set(vis),
                         ns_system=None, ew_system=None)
            pos["ref"][d] = panes(view)
            if d == "Expert":
                pos["ref"][d]["post"] = post_json(view._posterior)
                bl = []
                for st in Seat:
                    view._zoom_seat = st
                    view._render_beliefs()
                    bl.append(plain(view.p_belief.body.text()))
                view._zoom_seat = None
                pos["ref"][d]["beliefs"] = bl
                from backend.belief_quiz import pick_question, QuizSession, Question
                hid = [st for st in Seat if st not in vis]
                pk = pick_question(view._posterior or {}, hid)
                qr = random.Random(i)
                steps, qs = [], QuizSession()
                for _ in range(qr.randrange(0, 6)):
                    cid = qr.randrange(52)
                    s0, s1 = sorted(qr.sample(range(4), 2))
                    pf = round(qr.random(), 3)
                    g = qr.choice([0, 1, None])
                    t = qr.choice([s0, s1, None])
                    steps.append([cid, s0, s1, pf, g, t])
                    qs.questions.append(Question(1, 1, cid, (Seat(s0), Seat(s1)), pf,
                                                 None if g is None else Seat((s0, s1)[g]), None if t is None else Seat(t)))
                pos["qsteps"] = steps
                pos["ref"][d]["quiz"] = {"pick": None if pk is None else [pk[0], [int(pk[1][0]), int(pk[1][1])], pk[2]],
                                         "summary": plain(qs.summary_html()),
                                         "resolved": plain(qs.resolved_html(qs.questions))}
        if os.environ.get("BIQ_U8_WHATIF", "1") == "1":
            pos["wi"] = whatif_ref(pos, board)
        res.append(pos)
    with open(path, "w") as f:
        json.dump(res, f)
    print(f"wrote {n} positions to {path}")


def check(pos_path, rust_path):
    pos = json.load(open(pos_path))
    rust = json.load(open(rust_path))
    bad = 0
    counts = {}
    for p, r in zip(pos, rust):
        for d in DETAILS:
            for k, v in p["ref"][d].items():
                got = r[d][k]
                counts[k] = counts.get(k, 0) + 1
                if got != v:
                    bad += 1
                    if bad <= 12:
                        print(f"MISMATCH pos {p['id']} {d} {k}\n  python: {json.dumps(v, ensure_ascii=False)[:900]}\n  rust:   {json.dumps(got, ensure_ascii=False)[:900]}")
    wi_bad = 0
    for p, r in zip(pos, rust):
        if "wi" in p and p["wi"] != r.get("wi"):
            wi_bad += 1
            if wi_bad <= 6:
                print(f"WHAT-IF MISMATCH pos {p['id']}\n  python: {p['wi']}\n  rust:   {r.get('wi')}")
    if "wi" in pos[0]:
        print(f"what-if line (double dummy per card, branch value, dd card): {len(pos)} positions: {wi_bad} differences")
    bad += wi_bad
    print(f"compared {len(pos)} positions x 3 detail levels, {sum(counts.values())} panes: {bad} differences")
    return 1 if bad else 0


def run(n, seed, work):
    os.makedirs(work, exist_ok=True)
    pp, rp = os.path.join(work, "positions.json"), os.path.join(work, "rust.json")
    gen(n, seed, pp)
    env = dict(os.environ, HOME=REAL_HOME)
    subprocess.check_call([os.path.join(REAL_HOME, ".cargo/bin/cargo"), "run", "--release", "-q", "-j", "6", "-p", "biq_ui",
                           "--example", "analysis_dump", "--", pp, rp], cwd=os.path.join(ROOT, "rust"), env=env)
    return check(pp, rp)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "gen":
        gen(int(a[1]), int(a[2]), a[3])
    elif a and a[0] == "check":
        sys.exit(check(a[1], a[2]))
    elif a and a[0] == "run":
        sys.exit(run(int(a[1]), int(a[2]), a[3]))
    else:
        print(__doc__)
        sys.exit(2)
