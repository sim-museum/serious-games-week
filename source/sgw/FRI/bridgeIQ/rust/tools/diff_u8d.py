#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Differential checks of the Rust U8d dialogs against the PyQt code, no window shown (example `u8d_dump`, built already).

  venv/bin/python rust/tools/diff_u8d.py filter  N SEED WORKDIR   Deal Filter: N random deals x random filters, MainWindow._deal_passes_filter v dealfilter.rs
  venv/bin/python rust/tools/diff_u8d.py print   N SEED WORKDIR   Print Current Hand: PrintCurrentHandDialog._build_html v printout.rs, byte for byte
  venv/bin/python rust/tools/diff_u8d.py compete PACK WORKDIR     Compete quiz: every problem x both answers, and Random(0).shuffle's order
  venv/bin/python rust/tools/diff_u8d.py defence PACK WORKDIR     Defence trainer: texts, legal cards and the evaluation of each legal card
(the Python part runs in a child process that ends through os._exit: libdds crashes in a normal teardown). Exit 0 only when nothing differs.
"""
import json
import os
import random
import subprocess
import sys
import types

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u8d_dump")
SEATS = "NESW"


def _hand_str(cards):
    by = [[], [], [], []]
    for c in cards:
        by[c.suit.value].append("AKQJT98765432"[c.rank.value])
    return ".".join("".join(x) for x in by)


def _deal(rng):
    from backend.models import Card, Hand, Rank, Seat, Suit
    cards = [Card(Suit(s), Rank(r)) for s in range(4) for r in range(13)]
    rng.shuffle(cards)
    return {Seat(i): Hand(cards=cards[i * 13:(i + 1) * 13]) for i in range(4)}


def _rand_filter(rng):
    names = ["North", "East", "South", "West", "N+S", "E+W"]
    f = {"hcp_ranges": {}, "south_lengths": {}, "north_lengths": {}, "features": {}}
    for n in names:
        top = 40 if "+" in n else 37
        if rng.random() < 0.35:
            lo = rng.randint(0, 22 if "+" in n else 14)
            hi = min(top, lo + rng.randint(0, 22 if "+" in n else 14)) if rng.random() < 0.95 else rng.randint(0, top)
        else:
            lo, hi = 0, top
        f["hcp_ranges"][n] = [lo, hi]
    for who, key in (("South", "south_lengths"), ("North", "north_lengths")):
        for s in "SHDC":
            lo, hi = 0, 13
            if rng.random() < 0.25:
                lo = rng.randint(0, 6)
                hi = rng.randint(lo, 13)
            f[key][f"{who}_{s}_Min"] = lo
            f[key][f"{who}_{s}_Max"] = hi
    for k in ["south_balanced", "south_5_major", "south_stoppers", "south_2c_opener", "slam_zone", "game_zone"]:
        f["features"][k] = rng.random() < 0.18
    return f


def gen_filter(n, seed, path):
    import diff_analysis as da
    da._setup_qt()
    from ui.main_window import MainWindow
    from backend.models import Seat
    rng = random.Random(seed)
    cases, expect = [], []
    for _ in range(n):
        hands = _deal(rng)
        flt = _rand_filter(rng)
        board = types.SimpleNamespace(hands=hands)
        expect.append(bool(MainWindow._deal_passes_filter(None, board, flt)))
        cases.append({"hands": [_hand_str(hands[Seat(i)].cards) for i in range(4)], "filter": flt})
    json.dump({"cases": cases, "expect": expect}, open(path, "w"))


def gen_print(n, seed, path):
    import diff_analysis as da
    app = da._setup_qt()
    from backend.models import Bid, Card, Contract, Rank, Seat, Suit, Trick, Vulnerability
    from ui import styles
    from ui.dialogs.print_dialog import PrintCurrentHandDialog
    rng = random.Random(seed)
    cases, expect = [], []
    for k in range(n):
        hands = _deal(rng)
        if rng.random() < 0.1:
            hands[Seat(rng.randrange(4))].cards = []
        legacy = rng.random() < 0.5
        styles.set_suit_color_mode(styles.SuitColorMode.TRADITIONAL if legacy else styles.SuitColorMode.FOUR_COLOR)
        dealer = Seat(rng.randrange(4))
        vul = rng.choice(list(Vulnerability))
        auction = []
        for _ in range(rng.randrange(0, 17)):
            r = rng.random()
            if r < 0.3:
                auction.append(Bid(is_pass=True))
            elif r < 0.37:
                auction.append(Bid(is_double=True))
            elif r < 0.42:
                auction.append(Bid(is_redouble=True))
            else:
                auction.append(Bid(level=rng.randint(1, 7), suit=rng.choice(list(Suit))))
        trump = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
        tricks = []
        all_cards = [c for s in Seat for c in hands[s].cards]
        rng.shuffle(all_cards)
        for t in range(rng.randrange(0, 14)):
            tr = Trick(leader=Seat(rng.randrange(4)))
            for _ in range(4 if t < 12 or rng.random() < 0.7 else rng.randrange(1, 4)):
                if all_cards:
                    tr.add_card(all_cards.pop(), trump)
            tricks.append(tr)
        contract = None if rng.random() < 0.15 else Contract(level=rng.randint(1, 7), suit=rng.choice(list(Suit)), doubled=rng.random() < 0.2,
                                                             redoubled=rng.random() < 0.05, declarer=Seat(rng.randrange(4)))
        result = rng.choice(["", "Made", "+1", "-2"])
        banner = rng.choice(["", "playing finished: South made 3NT", "East was set one trick in 4S & more"])
        remark = rng.choice(["", "a < b & c > d", "two\nlines", "  "])
        board = types.SimpleNamespace(board_number=rng.randint(1, 999), dealer=dealer, vulnerability=vul, auction=auction, tricks=tricks, contract=contract)
        d = PrintCurrentHandDialog(board, original_hands=hands, contract=contract, result_str=result, banner_text=banner, remark=remark)
        opts = {"diagram": rng.random() < 0.6, "header": rng.random() < 0.8, "contract": rng.random() < 0.8, "auction": rng.random() < 0.8,
                "tricks": rng.random() < 0.8, "remark": rng.random() < 0.7}
        if not opts["diagram"]:
            for s in Seat:
                if not hands[s].cards:
                    hands[s].cards = list(all_cards[:0]) or hands[Seat((s + 1) % 4)].cards[:1]
        d.layout_diagram.setChecked(opts["diagram"])
        d.layout_compact.setChecked(not opts["diagram"])
        d.include_header.setChecked(opts["header"])
        d.include_contract.setChecked(opts["contract"])
        d.include_auction.setChecked(opts["auction"])
        d.include_tricks.setChecked(opts["tricks"])
        d.include_remark.setChecked(opts["remark"])
        expect.append(d._build_html())
        cj = None if contract is None else {"level": contract.level, "suit": contract.suit.to_char() if contract.suit != Suit.NOTRUMP else "N", "doubled": contract.doubled,
                                            "redoubled": contract.redoubled, "declarer": SEATS[contract.declarer.value]}
        aj = [{"kind": "pass"} if b.is_pass else {"kind": "x"} if b.is_double else {"kind": "xx"} if b.is_redouble else
              {"kind": "bid", "level": b.level, "suit": b.suit.to_char() if b.suit != Suit.NOTRUMP else "N"} for b in auction]
        tj = [{"leader": SEATS[t.leader.value], "cards": [c.suit.to_char() + "AKQJT98765432"[c.rank.value] for c in t.cards],
               "winner": None if t.winner is None else SEATS[t.winner.value]} for t in tricks]
        cases.append({"data": {"board_no": board.board_number, "dealer": SEATS[dealer.value], "vul": {"None": "None", "N-S": "NS", "E-W": "EW", "Both": "Both"}[vul.value],
                               "hands": [_hand_str(hands[Seat(i)].cards) for i in range(4)], "contract": cj, "result": result, "banner": banner, "auction": aj,
                               "tricks": tj, "remark": remark, "legacy": legacy}, "opts": opts})
    json.dump({"cases": cases, "expect": expect}, open(path, "w"))


def gen_compete(pack, path):
    from backend import compete_quiz as Q
    rows = [json.loads(x) for x in open(pack) if x.strip()]
    out = []
    for p in rows:
        r = {"head": [f"Auction: {Q.auction_text(p)} - your call", f"Your hand: {Q.hand_text(p['hand'])}"]}
        for c in ("bid", "pass"):
            try:
                r[c] = Q.answer_text(p, c)
            except Exception as e:
                r[c] = "EXC " + type(e).__name__
        r["imp_bid"] = Q._imp(p["bid_score"] - p["pass_score"])
        out.append(r)
    order = [p["deal"] for p in Q.load_pack(pack, seed=0)]
    json.dump({"rows": out, "order": order}, open(path, "w"))


def gen_defence(pack, path):
    from backend import defence_trainer as T
    rows = []
    for p in T.load_pack(pack):
        P = T.Position(p)
        legal = P.legal()
        ev = []
        for c in legal:
            r = P.evaluate(c)
            ev.append({} if not r else {"values": [[k, v] for k, v in r["values"].items()], "yours": r["yours"], "best": r["best"], "best_cards": r["best_cards"],
                                        "lost": r["lost"], "line": r["line"], "played_live": r["played_live"]})
        rows.append({"contract": P.contract_text(), "auction": P.auction_text(), "play": P.play_text(), "dummy_visible": P.dummy_visible(),
                     "declarer_tricks": P.declarer_tricks_so_far(), "seat_hand": P.hand_text(P.seat), "dummy_hand": P.hand_text(P.dummy),
                     "legal": [T.card_text(c) for c in legal], "eval": ev})
    json.dump(rows, open(path, "w"))


def child(args):
    kind = args[0]
    if kind == "filter":
        gen_filter(int(args[1]), int(args[2]), args[3])
    elif kind == "print":
        gen_print(int(args[1]), int(args[2]), args[3])
    elif kind == "compete":
        gen_compete(args[1], args[2])
    elif kind == "defence":
        gen_defence(args[1], args[2])
    sys.stdout.flush()
    os._exit(0)


def py_in_child(*args):
    subprocess.check_call([sys.executable, "-I", os.path.abspath(__file__), "--child", *args], env=dict(os.environ, PYTHONPATH=""))


def report(name, bad, total, show):
    print(f"{name}: {total} compared, {len(bad)} differences")
    for b in bad[:8]:
        print("  ", show(b)[:600])
    return 1 if bad else 0


def main(a):
    kind = a[0]
    if kind in ("filter", "print"):
        n, seed, work = int(a[1]), int(a[2]), a[3]
        os.makedirs(work, exist_ok=True)
        py, rs_in, rs_out = (os.path.join(work, f"{kind}_py.json"), os.path.join(work, f"{kind}_in.json"), os.path.join(work, f"{kind}_rust.json"))
        py_in_child(kind, str(n), str(seed), py)
        d = json.load(open(py))
        json.dump(d["cases"], open(rs_in, "w"))
        subprocess.check_call([EX, kind, rs_in, rs_out])
        got = json.load(open(rs_out))
        bad = [i for i, (x, y) in enumerate(zip(d["expect"], got)) if x != y]
        rc = report(kind, bad, len(got), lambda i: f"case {i}: python {d['expect'][i]!r} rust {got[i]!r}")
        if kind == "filter":
            print(f"  (python passes {sum(d['expect'])} of {len(got)} deals)")
        return rc
    if kind in ("compete", "defence"):
        pack, work = a[1], a[2]
        os.makedirs(work, exist_ok=True)
        py, rs = os.path.join(work, f"{kind}_py.json"), os.path.join(work, f"{kind}_rust.json")
        py_in_child(kind, pack, py)
        subprocess.check_call([EX, kind, pack, rs])
        p, r = json.load(open(py)), json.load(open(rs))
        if kind == "compete":
            bad = [i for i, (x, y) in enumerate(zip(p["rows"], r["rows"])) if x["head"] != y["head"][1:3] or x["bid"] != y["bid"] or x["pass"] != y["pass"] or x["imp_bid"] != y["imp_bid"]]
            rc = report("compete answers", bad, len(r["rows"]), lambda i: f"problem {i}: python {p['rows'][i]} rust {r['rows'][i]}")
            order_ok = p["order"] == r["order"]
            print(f"compete shuffle order (Random(0)): {'same' if order_ok else 'DIFFERENT'}")
            print(f"  python answers that raised: {sum(1 for x in p['rows'] if x['bid'].startswith('EXC') or x['pass'].startswith('EXC'))}")
            return rc or (0 if order_ok else 1)
        bad = [i for i, (x, y) in enumerate(zip(p, r)) if x != y]
        return report("defence", bad, len(r), lambda i: f"problem {i}: python {json.dumps(p[i])} rust {json.dumps(r[i])}")
    print(__doc__)
    return 2


if __name__ == "__main__":
    if sys.argv[1] == "--child":
        child(sys.argv[2:])
    sys.exit(main(sys.argv[1:]))
