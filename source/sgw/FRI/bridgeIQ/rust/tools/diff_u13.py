#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u13_dump")
ENV = dict(os.environ, IQ_LLM_BASE_URL="http://127.0.0.1:9/v1", IQ_LLM_KEEP_WARM="0")
DIFFS = []
BUGS = []
RANKS = "AKQJT98765432"


def run_rust(cmd, inp, work):
    os.makedirs(work, exist_ok=True)
    i, o = os.path.join(work, f"{cmd}_in.json"), os.path.join(work, f"{cmd}_rust.json")
    json.dump(inp, open(i, "w"))
    subprocess.check_call([EX, cmd, i, o], env=ENV)
    return json.load(open(o))


def diff(what, a, b):
    if a != b:
        DIFFS.append(what)
        if len(DIFFS) <= 12:
            print("DIFF", what, "\n   python:", repr(a)[:400], "\n   rust:  ", repr(b)[:400])


def bug(t):
    BUGS.append(t)
    print("PyQt bug:", t)


def hand_text(cards, rng):
    by = {}
    for c in cards:
        by.setdefault(c[0], []).append(c[1])
    suits = list("SHDC")
    if rng.random() < 0.2:
        rng.shuffle(suits)
    out = ""
    for s in suits:
        rs = sorted(by.get(s, []), key=RANKS.index)
        if rs or rng.random() < 0.5:
            out += s + "".join(rs)
    return out


def gen_lin(rng):
    deck = [s + r for s in "SHDC" for r in RANKS]
    toks = []
    if rng.random() < 0.3:
        toks += ["pn", "a,b,c,d", "rs", ",".join(rng.choice(["3NTN=", "4HS+1", "5DXE-1", "7CXXW=", "bogus", "1SN-9", "2HE+0"]) for _ in range(rng.randint(0, 6)))]
    for b in range(rng.randint(1, 5)):
        rng.shuffle(deck)
        q = rng.choice(["o%d" % (b + 1), "c%d" % (b + 1), "%d" % (b + 1), "x", "o", "O%d" % (b + 1)])
        toks += ["qx", q]
        hands = [deck[i * 13:(i + 1) * 13] for i in range(4)]
        if rng.random() < 0.95:
            parts = [hand_text(h, rng) for h in hands]
            if rng.random() < 0.7:
                parts = parts[:3]
            md = rng.choice("1234" * 4 + "09x") + ",".join(parts) + rng.choice(["", ","])
            toks += ["md", md]
        if rng.random() < 0.9:
            toks += ["sv", rng.choice(["o", "n", "e", "b", "0", "B", "", "z"])]
        if rng.random() < 0.3:
            toks += ["an", "alert text"]
        for _ in range(rng.randint(0, 16)):
            toks += ["mb", rng.choice(["p", "P", "d", "r", "1n", "1N!", "2c", "2D", "3h!", "3s", "4h", "5n", "6c!", "7s", "zz", "", "p!", "1x", "0n", "9s"])]
        if rng.random() < 0.8:
            cards = list(deck)
            rng.shuffle(cards)
            for c in cards[: rng.choice([0, 4, 8, 20, 52, 52, 52, 51])]:
                toks += ["pc", rng.choice([c, c.lower(), c, " " + c])]
            if rng.random() < 0.1:
                toks += ["pc", "S10", "pc", "X", "pc", ""]
        if rng.random() < 0.3:
            toks += ["pg", ""]
        if rng.random() < 0.2:
            toks += ["rs", ",".join(rng.choice(["3NTN=", "4HS+1", "5DXE-1", "bogus"]) for _ in range(rng.randint(1, 4)))]
    text = "|".join(toks) + "|"
    if rng.random() < 0.3:
        text = text.replace("|qx|", "|\r\nqx|")
    return text


def seat_c(s):
    return s.to_char()


def card_s(c):
    return "SHDC"[c.suit.value] + RANKS[c.rank.value]


def bid_s(b):
    if b.is_pass:
        return "P"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}" + "SHDCN"[b.suit.value]


def py_deal(d):
    from backend.models import Seat, Vulnerability

    hands = []
    for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        h = d.hands.get(s)
        hands.append(None if h is None else [card_s(c) for c in h.cards])
    vm = {Vulnerability.NONE: "None", Vulnerability.NS: "NS", Vulnerability.EW: "EW", Vulnerability.BOTH: "Both"}
    c = d.contract
    return {
        "board": d.board_number,
        "closed": d.room == "closed",
        "dealer": seat_c(d.dealer),
        "vul": vm[d.vulnerability],
        "hands": hands,
        "auction": [bid_s(b) for b in d.auction],
        "tricks": [{"leader": seat_c(t.leader), "cards": [card_s(x) for x in t.cards], "winner": seat_c(t.winner) if t.winner is not None else None} for t in d.tricks],
        "contract": None if c is None else f"{c.level}" + "SHDCN"[c.suit.value] + ("XX" if c.redoubled else "X" if c.doubled else "") + seat_c(c.declarer),
        "declarer": None if d.declarer is None else seat_c(d.declarer),
        "dt": d.declarer_tricks,
        "ns": d.ns_score,
        "ew": d.ew_score,
    }


def check_lin(n, seed, work):
    from backend.lin_reader import parse_lin_text
    from backend.models import Seat

    rng = random.Random(seed)
    texts = [gen_lin(rng) for _ in range(n)]
    want, errs = [], 0
    for t in texts:
        try:
            want.append([py_deal(d) for d in parse_lin_text(t)])
        except Exception:
            errs += 1
            want.append("error")
    ok_texts = [t for t, w in zip(texts, want) if w != "error"]
    ok_want = [w for w in want if w != "error"]
    got = run_rust("lin", ok_texts, work)
    deals = sum(len(w) for w in ok_want)
    for i, (w, g) in enumerate(zip(ok_want, got)):
        diff(f"lin file {i}", w, g)
    print(f"lin: {len(ok_texts)} files ({errs} that PyQt cannot read skipped), {deals} deals compared field by field")
    sample = "qx|o1|md|3SAK2HQJ3D954CAQ76,S87HK94DAKJ2CKJT5,SQJ54H8765DQ6C932,|sv|o|"
    d = parse_lin_text(sample)[0]
    if card_s(d.hands[Seat.NORTH].cards[0]) == "SA":
        bug("LIN md: the digit is taken as the seat of the first hand (South's hand is put with North); LIN lists S W N E after the dealer digit")
    return deals


def check_flow(n, seed, work):
    from backend.bidding_flowchart import flowchart_for
    from backend.bidding_systems import get_system
    from backend.models import Bid, BoardState, Card, Hand, Rank, Seat, Suit, Vulnerability

    rng = random.Random(seed)
    systems = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench"]
    vuls = {"None": Vulnerability.NONE, "N-S": Vulnerability.NS, "E-W": Vulnerability.EW, "Both": Vulnerability.BOTH}
    seats = "NESW"
    sym = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS, "N": Suit.NOTRUMP}

    def mkbid(s):
        if s == "P":
            return Bid(is_pass=True)
        if s == "X":
            return Bid(is_double=True)
        if s == "XX":
            return Bid(is_redouble=True)
        return Bid(level=int(s[0]), suit=sym[s[1]])

    cases = []
    for _ in range(n):
        deck = [s + r for s in "SHDC" for r in RANKS]
        rng.shuffle(deck)
        dealer = rng.choice(seats)
        kind = rng.choice(["open", "open", "nt", "1c", "1d", "other", "other2"])
        if kind == "open":
            auction = ["P"] * rng.randint(0, 3)
        else:
            op = {"nt": "1N", "1c": "1C", "1d": "1D", "other": rng.choice(["1S", "1H", "2C", "1N", "3D"]), "other2": rng.choice(["1C", "1D", "1N", "1S"])}[kind]
            pre = ["P"] * rng.randint(0, 2)
            auction = pre + [op, rng.choice(["P", "P", "P", "X", "2D", "1H", "2C"])]
            if kind == "other2":
                auction += [rng.choice(["P", "2S", "3N"]), rng.choice(["P", "X"])]
        seat = seats[(seats.index(dealer) + len(auction)) % 4]
        cases.append({"hands": {seats[i]: deck[13 * i:13 * i + 13] for i in range(4)}, "dealer": dealer, "vul": rng.choice(list(vuls)), "auction": auction, "seat": seat, "system": rng.choice(systems)})
    got = run_rust("flow", cases, work)
    kinds = {"commentary": 0, "puml": 0, "placeholder": 0}
    for i, (c, g) in enumerate(zip(cases, got)):
        hands = {Seat(seats.index(s)): Hand(cards=[Card(sym[x[0]], Rank(RANKS.index(x[1]))) for x in c["hands"][s]]) for s in seats}
        board = BoardState(dealer=Seat(seats.index(c["dealer"])), vulnerability=vuls[c["vul"]], hands=hands, auction=[mkbid(b) for b in c["auction"]])
        puml, comm = flowchart_for(board, Seat(seats.index(c["seat"])), get_system(c["system"]))
        if puml and "early-stage placeholder" not in puml:
            kinds["puml"] += 1
            diff(f"flow {i} puml {c['system']} {c['auction']}", puml, g["puml"])
        else:
            kinds["placeholder"] += 1
        diff(f"flow {i} commentary {c['system']} {c['auction']}", comm, g["commentary"])
        kinds["commentary"] += 1
    print(f"flow: {len(cases)} positions, PlantUML text compared on {kinds['puml']} (the other {kinds['placeholder']} use PyQt's fixed placeholder tree), commentary on {kinds['commentary']}")


def check_sim(n, seed, work):
    from backend import dds as dds_mod
    from backend.models import Bid, BoardState, Card, Contract, Hand, Rank, Seat, Suit, Vulnerability
    from backend.scoring import calculate_contract_score
    from ui.dialogs.simulation import SimulationWorker

    rng = random.Random(seed)
    seats = "NESW"
    sym = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS, "N": Suit.NOTRUMP}
    vuls = {"None": Vulnerability.NONE, "N-S": Vulnerability.NS, "E-W": Vulnerability.EW, "Both": Vulnerability.BOTH}
    names = ["PASS", "1C", "1D", "1H", "1S", "1NT", "2C", "2D", "2H", "2S", "2NT", "3C", "3D", "3H", "3S", "3NT"]
    solver = dds_mod.DDSolver()

    class Engine:
        def get_dd_tricks(self, board, suit, seat):
            return solver.solve_dd_table(board.to_pbn_deal())["NESW"[seat.value]]["SHDC"[suit.value] if suit.value < 4 else "NT"] if False else \
                solver.solve_dd_table(board.to_pbn_deal())["NESW"[seat.value]][["S", "H", "D", "C", "NT"][suit.value]]

        def calculate_score(self, contract, tricks, vuln):
            return calculate_contract_score(contract, tricks, vuln)

    cases, want = [], []
    for _ in range(n):
        deck = [s + r for s in "SHDC" for r in RANKS]
        rng.shuffle(deck)
        seat = rng.choice(seats)
        dealer = seat
        vul = rng.choice(list(vuls))
        cand = sorted(rng.sample(range(16), rng.randint(2, 6)))
        cn = [names[i] for i in cand]
        samples = []
        for k in range(rng.randint(2, 6)):
            d = list(deck)
            known = d[:13]
            rest = d[13:]
            rng.shuffle(rest)
            h = {seat: known}
            others = [s for s in seats if s != seat]
            for i, s in enumerate(others):
                h[s] = rest[13 * i:13 * i + 13]
            samples.append(h)
        cases.append({"samples": samples, "seat": seat, "dealer": dealer, "vul": vul, "auction": [], "candidates": cn})
        mk = lambda hs: BoardState(dealer=Seat(seats.index(dealer)), vulnerability=vuls[vul], hands={Seat(seats.index(s)): Hand(cards=[Card(sym[x[0]], Rank(RANKS.index(x[1]))) for x in hs[s]]) for s in seats})
        board = BoardState(dealer=Seat(seats.index(dealer)), vulnerability=vuls[vul], hands={Seat(seats.index(seat)): Hand(cards=[Card(sym[x[0]], Rank(RANKS.index(x[1]))) for x in samples[0][seat]])}, auction=[])
        w = SimulationWorker(Engine(), board, Seat(seats.index(seat)), [Bid.from_str(c) for c in cn], len(samples))
        w._generate_sample_board = lambda i, mk=mk, samples=samples: mk(samples[i])
        out = {}
        w.result_ready.connect(lambda r, out=out: out.update(r))
        w.run()
        want.append(out)
    got = run_rust("sim", cases, work)
    figures = 0
    for i, (w, g) in enumerate(zip(want, got)):
        gd = {r["bid"]: r for r in g}
        for key, data in w.items():
            bid_name = key
            r = None
            for cand_name in gd:
                if Bid.from_str(cand_name).to_str() == key:
                    r = gd[cand_name]
            if r is None:
                diff(f"sim {i} missing {key}", key, list(gd))
                continue
            for f in ("avg_score", "avg_imp", "avg_mp", "avg_tricks", "samples"):
                figures += 1
                if abs(data[f] - r[f]) > 1e-9:
                    diff(f"sim {i} {key} {f}", data[f], r[f])
    ds = [rng.uniform(-4500, 4500) for _ in range(3000)] + [float(x) for x in (0, 10, 10.5, 40, 40.01, 3990, 3991, -10, -40.5)]
    imps = run_rust("imp", ds, work)
    for d, r in zip(ds, imps):
        figures += 1
        if SimulationWorker._score_to_imp(d) != r:
            diff(f"imp {d}", SimulationWorker._score_to_imp(d), r)
    print(f"sim: {len(cases)} cases ({sum(len(c['samples']) for c in cases)} deals solved by both), {figures} figures compared")
    bug("Bid Simulation: every candidate is scored as if the bidder declared it; a Pass or Double of the opponents' contract is scored as our own contract (opponents' score read as ours); a call that is not legal is simulated anyway")


def check_mini(n, seed, work):
    from backend.models import Card, Hand, Rank, Seat, Suit, BoardState
    from ui.main_window import MainWindow

    rng = random.Random(seed)
    sym = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS}
    cases, want = [], []
    for _ in range(n):
        deck = [s + r for s in "SHDC" for r in RANKS]
        rng.shuffle(deck)
        seat = rng.choice("NESW")
        d, m = deck[:13], deck[13:26]
        if rng.random() < 0.5:
            suit = rng.choice("SHDC")
            pool = [c for c in deck if c[0] == suit] + [c for c in deck if c[0] != suit]
            d, m = pool[:7], pool[7:14]
            rest = [c for c in deck if c not in d + m]
            d, m = d + rest[:6], m + rest[6:12]
        if rng.random() < 0.6:
            hi = [c for c in deck if c[1] in "AKQJ"]
            lo = [c for c in deck if c[1] not in "AKQJ"]
            rng.shuffle(hi)
            take = hi[:rng.randint(6, 16)]
            lows = lo[:]
            if rng.random() < 0.5:
                suit = rng.choice("SHDC")
                lows = [c for c in lo if c[0] == suit] + [c for c in lo if c[0] != suit]
            pool = take + lows
            pool = pool[:26]
            rng.shuffle(pool)
            d, m = pool[:13], pool[13:26]
        cases.append({"declarer": d, "dummy": m, "seat": seat})
        mk = lambda cs: Hand(cards=[Card(sym[x[0]], Rank(RANKS.index(x[1]))) for x in cs])
        board = BoardState(hands={Seat(0): mk(d), Seat(2): mk(m)})
        c = MainWindow._minibridge_auto_contract(None, board, Seat(0), Seat(2))
        want.append(f"{c.level}" + "SHDCN"[c.suit.value])
    got = run_rust("mini", cases, work)
    for i, (w, g) in enumerate(zip(want, got)):
        if w != g:
            diff(f"mini {i}", w, g)
    from collections import Counter
    print(f"mini: {len(cases)} pairs compared; contracts seen: {dict(Counter(want).most_common(8))}")


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "lin":
        check_lin(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    elif what == "mini":
        check_mini(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    elif what == "sim":
        check_sim(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    elif what == "flow":
        check_flow(int(sys.argv[2]), int(sys.argv[3]), sys.argv[4])
    else:
        sys.exit("unknown check")
    print("differences:", len(DIFFS), "PyQt bugs:", len(BUGS))
    sys.exit(1 if DIFFS else 0)
