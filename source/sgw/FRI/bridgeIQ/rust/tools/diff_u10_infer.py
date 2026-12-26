# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_u9 as U
import diff_analysis as da

SEATC = "NESW"


def _app():
    return da._setup_qt()


def _card_code(c):
    return "SHDCN"[c.suit.value] + "AKQJT98765432"[c.rank.value]


def _box_texts(box):
    return {"points": box.hcp_label.text(), "suits": [box.suit_labels[i].text() for i in range(4)], "why": box.toolTip()}


def _cases(n, seed):
    from backend import auction_inference as AI
    from backend import side_systems
    from backend.bidding_systems import get_system
    from backend.models import BoardState, Seat, Trick
    rng = random.Random(seed + 11)
    for a in U._auctions(n, seed):
        pl = U._play(a, rng)
        if pl is None:
            continue
        contract, tricks = pl
        ks = sorted({0, 1 + rng.randrange(3), 4, 4 * rng.randrange(1, 12) + rng.randrange(4), 4 * rng.randrange(1, 12) + rng.randrange(4), 48 + rng.randrange(5)})
        for k in ks:
            full = k // 4
            done = [Trick(cards=list(t.cards), leader=t.leader) for t in tricks[:full]]
            for t, o in zip(done, tricks[:full]):
                t.winner = o.winner
            cur = None
            if k % 4 and full < 13:
                cur = Trick(cards=list(tricks[full].cards[:k % 4]), leader=tricks[full].leader)
            board = BoardState(dealer=a["dealer"], vulnerability=a["vul"], hands=a["hands"], auction=list(a["auction"]), contract=contract, tricks=done)
            board.current_trick = cur
            side_systems.set_sides(ns=a["ns"], ew=a["ew"]) if a["ns"] != a["ew"] else side_systems.clear()
            cons = AI.infer_constraints(board, get_system(a["ns"]))
            cons = AI.tighten_from_play(board, cons)
            yield a, board, cons, done, cur


def gen(n, seed):
    from ui.table_view import SeatInferenceBox
    from backend.models import Seat
    app = _app()
    if os.environ.get("U10_NEG") == "1":
        SeatInferenceBox._SUIT_GLYPH = {0: "S", 1: "H", 2: "D", 3: "C"}
    boxes = {s: SeatInferenceBox(s, s.name.title()) for s in Seat}
    inp, exp = [], []
    for a, board, cons, done, cur in _cases(n, seed):
        inp.append({"dealer": SEATC[a["dealer"]], "ns": a["ns"], "ew": a["ew"], "auction": [U._bid_code(b) for b in a["auction"]],
                    "tricks": [{"leader": SEATC[t.leader], "cards": [_card_code(c) for c in t.cards]} for t in done],
                    "current": None if cur is None else {"leader": SEATC[cur.leader], "cards": [_card_code(c) for c in cur.cards]}})
        row = {}
        for s in Seat:
            boxes[s].update_from(cons.get(s))
            row[SEATC[s]] = _box_texts(boxes[s])
        exp.append(row)
    return inp, exp


def shot_boxes(app, out):
    from ui.table_view import SeatInferenceBox
    from backend.models import Seat
    from PyQt6.QtWidgets import QHBoxLayout, QWidget
    got = None
    for a, board, cons, done, cur in _cases(30, 3):
        if len(done) >= 3 and cons[Seat.WEST].reasons and cons[Seat.EAST].reasons:
            got = cons
            break
    if got is None:
        for a, board, cons, done, cur in _cases(30, 3):
            if len(done) >= 3:
                got = cons
                break
    w = QWidget()
    lay = QHBoxLayout(w)
    for s in (Seat.WEST, Seat.EAST):
        b = SeatInferenceBox(s, s.name.title())
        b.update_from(got.get(s))
        lay.addWidget(b)
    w.setStyleSheet("background: #16242e;")
    w.resize(320, 150)
    w.show()
    for _ in range(5):
        app.processEvents()
    w.grab().save(os.path.join(out, "pyqt_infer_box.png"))
    print("saved pyqt_infer_box.png")


PLANNER_TOOLS = os.path.expanduser("~/sgw/FRI/biq_harness/tools")
DECK_SYSTEMS = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench", "Rival", ""]


def gen_deck(arg=""):
    os.environ["BIQ_TOOLS_DIR"] = os.environ.get("BIQ_TOOLS_DIR", PLANNER_TOOLS)
    from backend import lesson_decks as LD
    pl = LD._planner()
    if os.environ.get("U10_NEG") == "1":
        v = pl.FAMILIES["wk2_mid"]
        pl.FAMILIES["wk2_mid"] = (v[0], v[1], {"N": v[2]["N"], "S": {"ok": pl._band(11, 15)}}, v[3], v[4])
    inp, exp = [], []
    orig_fits = LD._fits

    def fixed_fits(family, system):
        return orig_fits(family, system[len("Standard"):] if system and system.startswith("Standard") else system)
    for system in DECK_SYSTEMS:
        for legacy in (True, False):
            LD._fits = orig_fits if legacy else fixed_fits
            inp.append({"kind": "decks", "system": system, "legacy": legacy})
            exp.append({"families": [[f, d] for f, d in LD.decks_for(system)], "all": len(pl.FAMILIES)})
    LD._fits = orig_fits
    import random
    from backend.models import Seat
    for fam in pl.FAMILIES:
        for seed in range(1, 7):
            n = 4
            inp.append({"kind": "deal", "family": fam, "n": n, "seed": seed})
            rng = random.Random(seed)
            boards = []
            for _ in range(n):
                d = pl.make_deal(rng, fam)
                boards.append([d["deal"], d["dealer"], d["vul"]])
            exp.append({"boards": boards})
            decks = LD.make_deck(fam, n, seed)
            for b, (pbn, dealer, vul) in zip(decks, boards):
                assert b.dealer == Seat.from_char(dealer), (fam, seed)
    return inp, exp
