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
sys.path.insert(0, HERE)
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
os.environ["BIQ_BID_SIM"] = "0"
os.environ["BIQ_RS_FIXES"] = "0"
os.environ["BIQ_REASON_TEXT"] = "0"
EX = os.path.join(ROOT, "rust", "target", "release", "examples", "u9_dump")
SYSNAMES = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench"]
SEATC = "NESW"


def _hand_str(cards):
    by = [[], [], [], []]
    for c in cards:
        by[c.suit.value].append("AKQJT98765432"[c.rank.value])
    return ".".join("".join(x) for x in by)


def _bid_code(b):
    if b.is_pass:
        return "P"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}{'SHDCN'[b.suit.value]}"


def _auctions(n, seed):
    from backend import native_bidder as nb
    from backend.models import BoardState, Card, Hand, Rank, Seat, Suit, Vulnerability

    class A:
        MAX_CALLS = 80

        @staticmethod
        def finished(auction):
            if len(auction) == 4 and all(b.is_pass for b in auction):
                return True
            k = next((i for i, b in enumerate(auction) if not b.is_pass), None)
            return k is not None and len(auction) >= k + 4 and all(b.is_pass for b in auction[-3:])

        @staticmethod
        def random_hands(rng):
            deck = [Card(su, r) for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) for r in Rank]
            rng.shuffle(deck)
            return {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}
    rng = random.Random(seed)
    engines = {}
    out = []
    while len(out) < n:
        ns, ew = rng.choice(SYSNAMES), rng.choice(SYSNAMES)
        if rng.random() < 0.5:
            ew = ns
        hands = A.random_hands(rng)
        dealer = Seat(rng.randrange(4))
        vul = rng.choice(list(Vulnerability))
        board = BoardState(dealer=dealer, vulnerability=vul, hands=hands, auction=[])
        for k in range(A.MAX_CALLS):
            if A.finished(board.auction):
                break
            seat = Seat((int(dealer) + k) % 4)
            name = ns if seat in (Seat.NORTH, Seat.SOUTH) else ew
            if name not in engines:
                engines[name] = nb.NativeBiddingEngine(name)
            r = engines[name].get_bid(board, seat)
            if r.who.startswith("NativeError"):
                break
            board.auction.append(r.action)
        else:
            continue
        if not A.finished(board.auction):
            continue
        out.append({"hands": hands, "dealer": dealer, "vul": vul, "ns": ns, "ew": ew, "auction": list(board.auction)})
    return out


KNOWN_BUG = [0]


def gen_tips(n, seed, path):
    from backend.bid_descriptions import describe_bid
    from backend.bidding_systems import get_system
    from backend.models import Seat
    inp, exp = [], []
    for a in _auctions(n, seed):
        dealer = a["dealer"]
        inp.append({"dealer": SEATC[dealer], "ns": a["ns"], "ew": a["ew"], "auction": [_bid_code(b) for b in a["auction"]]})
        row = {"all": [], "nohcp": [], "nolen": [], "off": [""] * len(a["auction"]), "panel": []}
        for i, b in enumerate(a["auction"]):
            seat = Seat((int(dealer) + i) % 4)
            sysobj = get_system(a["ns"] if seat in (Seat.NORTH, Seat.SOUTH) else a["ew"])
            pts, ln, help_, _art = describe_bid(b, a["auction"][:i], seat, dealer, sysobj)
            if ln == "NT 5+" and help_ == "Overcall of 1NT" and not b.is_pass and b.suit is not None and int(b.suit) == 0:
                ln = "\u2660 5+"
                KNOWN_BUG[0] += 1

            def panel(hcp, lens):
                p = pts if hcp else ""
                l = ln if lens else ""
                return f"{p}  {l}" if (p and l) else (p or l)

            for key, hcp, lens in (("all", True, True), ("nohcp", False, True), ("nolen", True, False)):
                lines = [f"{seat.to_char()}: {b.symbol()}"]
                t = panel(hcp, lens)
                if t:
                    lines.append(t)
                if help_:
                    lines.append(help_)
                row[key].append("\n".join(lines))
            row["panel"].append(panel(True, True))
        exp.append(row)
    json.dump({"in": inp, "exp": exp, "known_bug": KNOWN_BUG[0]}, open(path, "w"))
    print(f"(PyQt spade-overcall-of-1NT bug corrected in the expectation {KNOWN_BUG[0]} times)")


def _legal(hand, lead_suit):
    if lead_suit is not None:
        follow = [c for c in hand if c.suit == lead_suit]
        if follow:
            return follow
    return list(hand)


def _play(a, rng):
    from backend.models import Card, Contract, Seat, Suit, Trick
    auc = a["auction"]
    last = None
    for i, b in enumerate(auc):
        if not (b.is_pass or b.is_double or b.is_redouble):
            last = i
    if last is None:
        return None
    b = auc[last]
    dealer = int(a["dealer"])
    doubled = redoubled = False
    for c in auc[last + 1:]:
        if c.is_double:
            doubled = True
        if c.is_redouble:
            redoubled = True
    side = (dealer + last) % 2
    decl = None
    for i, c in enumerate(auc):
        if not (c.is_pass or c.is_double or c.is_redouble) and c.suit == b.suit and (dealer + i) % 2 == side:
            decl = Seat((dealer + i) % 4)
            break
    contract = Contract(level=b.level, suit=b.suit, doubled=doubled and not redoubled, redoubled=redoubled, declarer=decl)
    trump = None if b.suit == Suit.NOTRUMP else b.suit
    hands = {s: list(a["hands"][s].cards) for s in Seat}
    leader = Seat((int(decl) + 1) % 4)
    tricks = []
    for _ in range(13):
        t = Trick(cards=[], leader=leader)
        for k in range(4):
            seat = Seat((int(leader) + k) % 4)
            c = rng.choice(_legal(hands[seat], t.cards[0].suit if t.cards else None))
            hands[seat].remove(c)
            t.add_card(c, trump)
        tricks.append(t)
        leader = t.winner
    return contract, tricks


def gen_eval(n, seed, path):
    from backend.models import BoardState, Seat
    from ui.dialogs import deal_analysis as DA
    D = DA.DealAnalysisDialog
    rng = random.Random(seed + 1)
    inp, exp = [], []
    for a in _auctions(n, seed):
        pl = _play(a, rng)
        if pl is None:
            continue
        contract, tricks = pl
        board = BoardState(dealer=a["dealer"], vulnerability=a["vul"], hands={}, auction=list(a["auction"]), contract=contract, tricks=tricks)

        class Stub:
            _fmt_bid = staticmethod(D._fmt_bid)
            _fmt_card = staticmethod(D._fmt_card)
        st = Stub()
        st.board, st.auction, st.tricks, st.original_hands = board, board.auction, tricks, a["hands"]
        st.original_hands = a["hands"]
        from backend import side_systems
        side_systems.set_sides(ns=a["ns"], ew=a["ew"]) if a["ns"] != a["ew"] else side_systems.clear()
        from backend.config import get_config_manager
        get_config_manager().config.preferences.native_bidding_system = a["ns"]
        import backend.bidding_systems as BS
        if not getattr(BS, "_u9_patched", False):
            _gs = BS.get_system
            BS.get_system = lambda n, _gs=_gs: n if not isinstance(n, str) else _gs(n)
            BS._u9_patched = True
        dd = D._dd_by_card(st)
        base = {"hands": [_hand_str(a["hands"][s].cards) for s in Seat], "dealer": SEATC[a["dealer"]], "vul": {"NONE": "None", "NS": "NS", "EW": "EW", "BOTH": "Both"}[a["vul"].name],
                "ns": a["ns"], "ew": a["ew"], "auction": [_bid_code(b) for b in a["auction"]],
                "contract": {"level": contract.level, "suit": "SHDCN"[contract.suit.value], "doubled": contract.doubled, "redoubled": contract.redoubled, "declarer": SEATC[contract.declarer]},
                "tricks": [{"leader": SEATC[t.leader], "cards": ["SHDCN"[c.suit.value] + "AKQJT98765432"[c.rank.value] for c in t.cards], "winner": SEATC[t.winner]} for t in tricks]}
        for seat_c in SEATC:
            for aon, con in ((True, False), (False, True), (True, True)):
                rows = []
                if aon:
                    for i, b in enumerate(board.auction):
                        if SEATC[(int(a["dealer"]) + i) % 4] != seat_c:
                            continue
                        key = f"#{i + 1:02d}"
                        played = D._fmt_bid(b)
                        sysc = D._system_call(st, i)
                        if not sysc:
                            status, text = "neutral", "no system call to compare with"
                        elif sysc.split(" (", 1)[0].strip() == played.strip():
                            status, text = "good", "the system's own call"
                        else:
                            status, text = "neutral", f"You called {played}."
                        text = D._system_note((sysc, played) if sysc else None, text)
                        rows.append({"key": key, "label": f"{key}  bid  {played}", "status": status, "detail": text})
                if con:
                    card_seats = {seat_c}
                    decl = contract.declarer
                    if seat_c in (decl.to_char(), decl.partner().to_char()):
                        card_seats = {decl.to_char(), decl.partner().to_char()}
                    for ti, t in enumerate(tricks, start=1):
                        for ci, card in enumerate(t.cards):
                            who = SEATC[(int(t.leader) + ci) % 4]
                            if who not in card_seats:
                                continue
                            key = f"#{ti:02d}.{ci + 1}"
                            info = dd.get((ti, ci))
                            if not info:
                                status, text = "neutral", "not checked: no double-dummy result"
                            elif info["lost"]:
                                n_ = info["lost"]
                                status, text = "good", f"This card gave away {n_} trick{'s' if n_ > 1 else ''}."
                            else:
                                status, text = "good", "optimal"
                            status, text = D._dd_grade(status, text, info if info else False)
                            rows.append({"key": key, "label": f"{key}  {who} {D._fmt_card(card)}", "status": status, "detail": text})
                inp.append(dict(base, seat=seat_c, auction_on=aon, cards_on=con))
                exp.append(rows)
    json.dump({"in": inp, "exp": exp}, open(path, "w"))


def child(args):
    if args[0] == "tips":
        gen_tips(int(args[1]), int(args[2]), args[3])
    else:
        gen_eval(int(args[1]), int(args[2]), args[3])
    sys.stdout.flush()
    os._exit(0)


def main(a):
    kind, n, seed, work = a[0], int(a[1]), int(a[2]), a[3]
    os.makedirs(work, exist_ok=True)
    py, rs_in, rs_out = (os.path.join(work, f"{kind}_py.json"), os.path.join(work, f"{kind}_in.json"), os.path.join(work, f"{kind}_rust.json"))
    subprocess.check_call([sys.executable, "-I", os.path.abspath(__file__), "--child", kind, str(n), str(seed), py], env=dict(os.environ, PYTHONPATH=""))
    d = json.load(open(py))
    if os.environ.get("U9_ONLY") and kind != "tips":
        k = int(os.environ["U9_ONLY"]) * 12
        d["in"], d["exp"] = d["in"][k:k + 12], d["exp"][k:k + 12]
    json.dump(d["in"], open(rs_in, "w"))
    subprocess.check_call([EX, kind, rs_in, rs_out], env=dict(os.environ, IQ_LLM_BASE_URL="http://127.0.0.1:9/v1", IQ_LLM_KEEP_WARM="0"))
    got = json.load(open(rs_out))
    bad = []
    total = 0
    for i, (e, g) in enumerate(zip(d["exp"], got)):
        if kind == "tips":
            for k in ("all", "nohcp", "nolen", "off", "panel"):
                total += len(e[k])
                if e[k] != g[k]:
                    bad.append((i, k, [(x, y) for x, y in zip(e[k], g[k]) if x != y][:2]))
        else:
            total += max(1, len(e))
            if e != g:
                bad.append((i, d["in"][i]["seat"], [(x, y) for x, y in zip(e, g) if x != y][:2] or (len(e), len(g))))
    print(f"{kind}: {len(d['exp'])} cases, {total} items compared, {len(bad)} differences")
    for b in bad[:6]:
        print("  ", str(b)[:700])
    return 1 if bad else 0


if __name__ == "__main__":
    if sys.argv[1] == "--child":
        child(sys.argv[2:])
    sys.exit(main(sys.argv[1:]))
