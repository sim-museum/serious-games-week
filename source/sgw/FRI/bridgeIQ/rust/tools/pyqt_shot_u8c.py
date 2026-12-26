#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_analysis as da

app = da._setup_qt()
import ui.teaching_view as tv
from backend.models import Seat, BoardState, Card, Contract, Hand, Suit, Trick, Vulnerability, Bid

pos = json.load(open(sys.argv[1]))[int(sys.argv[2])]
mode = sys.argv[4]
hands = {s: Hand.from_pbn(pos["hands"][s.to_char()]) for s in Seat}
auction = []
for b in pos["auction"]:
    auction.append(Bid.make_pass() if "p" in b else Bid.make_double() if "d" in b else Bid.make_redouble() if "r" in b
                   else Bid(level=b["l"], suit=Suit.from_char(b["s"])))
c = pos["contract"]
contract = Contract(c["level"], Suit.from_char(c["suit"]), doubled=bool(c["dbl"]), redoubled=bool(c["rdbl"]), declarer=Seat(c["declarer"]))
trump = None if contract.suit == Suit.NOTRUMP else contract.suit
tricks, cur = [], Trick(cards=[], leader=contract.declarer.next())
dt = dft = 0
for code in pos["plays"]:
    card = Card.from_code52(code)
    seat = Seat((cur.leader + len(cur.cards)) % 4)
    hands[seat].remove_card(card)
    cur.add_card(card, trump)
    if len(cur.cards) == 4:
        tricks.append(cur)
        if cur.winner.is_ns() == contract.declarer.is_ns():
            dt += 1
        else:
            dft += 1
        cur = Trick(cards=[], leader=cur.winner)
board = BoardState(board_number=pos["board"], dealer=Seat(pos["dealer"]), vulnerability=Vulnerability[pos["vul"]], hands=hands,
                   auction=auction, contract=contract, tricks=tricks, current_trick=cur, declarer_tricks=dt, defense_tricks=dft)
_orig = tv.bayes_distribution
tv.bayes_distribution = lambda *a, **k: _orig(*a, rng=random.Random(pos["seed"]), **k)
view = tv.TeachingView()
view.resize(1400, 780)
view.ns_carding_combo.setCurrentText(pos["carding"][0])
view.ew_carding_combo.setCurrentText(pos["carding"][1])
view.smith_combo.setCurrentText(pos["carding"][2])
view.detail_combo.setCurrentText("Expert")
state = dict(board=board, contract=contract, declarer=contract.declarer, dummy=contract.declarer.partner(),
             visible_seats={Seat(s) for s in pos["visible"]}, ns_system=None, ew_system=None)
view.refresh(**state)
if mode == "quiz":
    view.quiz_on.setChecked(True)
view.show()
if mode.startswith("beliefs:"):
    view.zoom(Seat["NESW".index(mode[8:])] if False else {"N": Seat.NORTH, "E": Seat.EAST, "S": Seat.SOUTH, "W": Seat.WEST}[mode[8:]])
for _i in range(5):
    app.processEvents()
view.grab().save(sys.argv[3])
print("saved", sys.argv[3])
