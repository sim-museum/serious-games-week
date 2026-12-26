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
WT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(WT, "bridgeIQ"))

from backend.scoring import ScoringTable, ScoringType, BoardResult, RubberScore, calculate_contract_score
from backend.models import Contract, Seat, Suit, Vulnerability
from backend.bdl_reader import BDLReader
from backend.pbn_exporter import PBNParser
from pathlib import Path

TMP = os.environ.get("BIQ_DIFF_TMP") or os.path.expanduser("~/sgw/out/u7c_diff")
os.makedirs(TMP, exist_ok=True)
TOOL = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u7c_target/release/examples/match_tool")
SUITS = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS, Suit.NOTRUMP]
SUIT_CH = ["S", "H", "D", "C", "N"]
SEATS = [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]
fails = []


def check(ok, what):
    print(("ok   " if ok else "FAIL ") + what)
    if not ok:
        fails.append(what)


def tool(*args):
    r = subprocess.run([TOOL, *map(str, args)], capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stderr)
        raise SystemExit("match_tool failed: %s" % (args,))


def rand_contract(rng):
    return Contract(level=rng.randint(1, 7), suit=rng.choice(SUITS), doubled=rng.random() < 0.2, redoubled=False, declarer=rng.choice(SEATS))

def tables():
    rng = random.Random(7)
    total, bad = 0, 0
    for method, st in (("Teams", ScoringType.TEAMS), ("Pairs", ScoringType.PAIRS)):
        for t in range(160):
            rows, spec = [], []
            nb = rng.randint(1, 6)
            for _ in range(rng.randint(2, 14)):
                b = rng.randint(1, nb)
                c = rand_contract(rng)
                made = rng.randint(max(0, c.level + 6 - 4), min(13, c.level + 6 + 2))
                vul = rng.random() < 0.3
                sc = calculate_contract_score(c, made, vul)
                ns = sc if c.declarer in (Seat.NORTH, Seat.SOUTH) else -sc
                if rng.random() < 0.15 and rows:
                    ns = rows[-1][1]
                closed = method == "Teams" and rng.random() < 0.4
                rows.append((b, ns, closed))
                spec.append({"board": b, "ns": ns, "closed": closed})
            tb = ScoringTable(st)
            for b, ns, closed in rows:
                tb.add_result(BoardResult(board_number=b, pavlicek_id="", dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, contract=None, declarer=None,
                                          tricks_made=0, ns_score=ns, ew_score=-ns, notes="Closed room" if closed else ""))
            json.dump({"method": method, "rows": spec}, open(os.path.join(TMP, "mp_in.json"), "w"))
            tool("mp", os.path.join(TMP, "mp_in.json"), os.path.join(TMP, "mp_out.json"))
            out = json.load(open(os.path.join(TMP, "mp_out.json")))
            want_imps = [r.imps for r in tb.results]
            want_mp = [r.matchpoints for r in tb.results]
            total += len(rows)
            if method == "Teams":
                ok = out["imps"] == want_imps and all(m is None for m in out["mp"])
            else:
                ok = [float(x) for x in out["mp"]] == [float(x) for x in want_mp] and all(i is None for i in out["imps"])
            ok = ok and out["ns_total"] == tb.get_ns_total()
            if not ok:
                bad += 1
                if bad < 4:
                    print("  mismatch", method, spec, out, want_imps, want_mp)
    check(bad == 0, "(1) Teams and Pairs recalculation: IMPs, matchpoints and totals equal PyQt's on %d random results (%d differing tables)" % (total, bad))

def rubbers():
    rng = random.Random(11)
    bad, hands_total = 0, 0
    for _ in range(2000):
        hands = []
        for _ in range(rng.randint(1, 14)):
            c = Contract(level=rng.randint(1, 7), suit=rng.choice(SUITS), doubled=rng.random() < 0.25, redoubled=False, declarer=rng.choice(SEATS))
            if c.doubled and rng.random() < 0.3:
                c.doubled, c.redoubled = False, True
            made = max(0, min(13, c.level + 6 + rng.choice([-5, -3, -2, -1, 0, 0, 0, 1, 1, 2, 3])))
            hands.append((c, made))
        rs = RubberScore()
        used = []
        for c, made in hands:
            if rs.rubber_complete:
                break
            rs.add_hand_result(contract=c, tricks_made=made, declarer_is_ns=c.declarer.is_ns())
            used.append([c.level, SUIT_CH[SUITS.index(c.suit)], c.doubled, c.redoubled, c.declarer.to_char(), made])
        hands_total += len(used)
        json.dump({"hands": used}, open(os.path.join(TMP, "rb_in.json"), "w"))
        tool("rubber", os.path.join(TMP, "rb_in.json"), os.path.join(TMP, "rb_out.json"))
        out = json.load(open(os.path.join(TMP, "rb_out.json")))
        want = {
            "entries": [[e.side, e.line, e.points, e.label] for e in rs.entries],
            "games": [rs.games_won_ns, rs.games_won_ew],
            "dividers": rs.game_dividers,
            "below": [rs.current_below_ns, rs.current_below_ew],
            "complete": rs.rubber_complete,
            "totals": [rs.total('NS'), rs.total('EW'), rs.above_total('NS'), rs.above_total('EW'), rs.below_total('NS'), rs.below_total('EW')],
        }
        if out != want:
            bad += 1
            if bad < 3:
                print("  mismatch", used, out, want)
    check(bad == 0, "(2) rubber scorecard: entries, labels, games, dividers, totals equal PyQt's on 2000 random rubbers (%d hands, %d differing)" % (hands_total, bad))

def deal_files():
    base = os.path.join(TMP, "deals")
    tool("bdl", 5, 60, base)
    for ext in ("bdl", "pbn"):
        tool("deals", base + "." + ext, os.path.join(TMP, "deals_" + ext + ".json"))
    rb = json.load(open(os.path.join(TMP, "deals_bdl.json")))
    rp = json.load(open(os.path.join(TMP, "deals_pbn.json")))
    pb = [b for b in PBNParser().parse_file(Path(base + ".pbn")) if len(b.hands) >= 4 and all(len(h.cards) == 13 for h in b.hands.values())]
    bd = [d for d in BDLReader().read_file(Path(base + ".bdl")) if len(d.hands) >= 4 and all(len(h.cards) == 13 for h in d.hands.values())]
    check(len(rp) == len(pb) == 60 and len(rb) == len(bd) == 60, "(3) the Rust board log's PBN and BDL: both readers see 60 deals (%d / %d PBN, %d / %d BDL)" % (len(rp), len(pb), len(rb), len(bd)))

    def pyhands(hs):
        return [sorted((int(c.suit), c.rank.to_char()) for c in hs[Seat.from_char(s)].cards) for s in ("N", "E", "S", "W")]

    def rshands(strs):
        out = []
        for h in strs:
            cards = []
            for si, part in enumerate(h.split(".")):
                for ch in part:
                    if ch != "-":
                        cards.append((si, ch))
            out.append(sorted(cards))
        return out

    def norm(l):
        return [sorted((s, "T" if r == "10" else r) for s, r in x) for x in l]

    ok_h = all(norm(pyhands(pb[i].hands)) == norm(rshands(rp[i]["hands"])) for i in range(len(pb)))
    ok_d = all(pb[i].dealer.to_char() == rp[i]["dealer"] for i in range(len(pb)))
    vmap = {"NONE": "None", "NS": "N-S", "EW": "E-W", "BOTH": "Both"}
    ok_v = all(vmap[pb[i].vulnerability.name] == rp[i]["vul"] for i in range(len(pb)))
    check(ok_h and ok_d and ok_v, "(3) PBN: hands, dealer and vulnerability of all 60 deals equal PyQt's")
    ok_h = all(norm(pyhands(bd[i].hands)) == norm(rshands(rb[i]["hands"])) for i in range(len(bd)))
    ok_d = all(bd[i].dealer.to_char() == rb[i]["dealer"] for i in range(len(bd)))
    ok_v = all(vmap[bd[i].vulnerability.name] == rb[i]["vul"] for i in range(len(bd)))
    ok_c = all((bd[i].contract.to_str() if bd[i].contract else None) == rb[i]["contract"] and (bd[i].declarer.to_char() if bd[i].declarer is not None else None) == rb[i]["declarer"] for i in range(len(bd)))
    check(ok_h and ok_d and ok_v and ok_c, "(3) BDL: hands, dealer, vulnerability, contract and declarer of all 60 deals equal PyQt's")
    same = diff = 0
    bad = 0
    for i in range(len(bd)):
        ns_decl = bd[i].declarer in (Seat.NORTH, Seat.SOUTH)
        want = bd[i].ns_score if ns_decl else -bd[i].ns_score
        if rb[i]["ns_score"] != want:
            bad += 1
        if ns_decl and rb[i]["ns_score"] == bd[i].ns_score:
            same += 1
        elif not ns_decl:
            diff += 1
    check(bad == 0 and same > 0 and diff > 0, "(3) BDL result: the score is PyQt's for a North-South declarer (%d) and its negation for East-West (%d, the named fix)" % (same, diff))
    txt = ('[Event "x"]\r\n[Board "5"]\r\n[Dealer "W"]\r\n[Vulnerable "Love"]\r\n[Deal "W:AKQJ.T98.765.432 T987.AKQ.J32.AK5 6543.J76.AKQ.QJ6 2.5432.T984.T987"]\r\n\r\n'
           '[Board "6"]\r\n[Vulnerable "-"]\r\n[Deal "N:AKQJ.T98.765.432 T987.AKQ.J32.AK5 6543.J76.AKQ.QJ6 2.5432.T984.T987"]\r\n')
    p = os.path.join(TMP, "hand.pbn")
    open(p, "w", newline="").write(txt)
    tool("deals", p, os.path.join(TMP, "hand.json"))
    r = json.load(open(os.path.join(TMP, "hand.json")))
    first = PBNParser().parse_file(Path(p))
    check(len(r) == 2 and r[0]["dealer"] == "W" and r[0]["vul"] == "None" and r[1]["vul"] == "None" and r[1]["dealer"] == "E",
          "(3) hand-written PBN with Windows line ends, W: first seat, Love and '-' is read (PyQt read %d record(s))" % len(first))
    check(r[0]["hands"][3] == "AKQJ.T98.765.432", "(3) a W: deal starts at West")


tables()
rubbers()
deal_files()
print("diff_match: %d failure(s)" % len(fails))
sys.exit(1 if fails else 0)
