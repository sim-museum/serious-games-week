#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_analysis as da

app = da._setup_qt()
import ui.teaching_view as tv
from backend.models import Seat

pos = json.load(open(sys.argv[1]))[int(sys.argv[2])]
detail = da.DETAILS[int(sys.argv[3])]
import random
_ = random
from backend.models import BoardState, Card, Contract, Hand, Suit, Trick, Vulnerability, Bid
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
tv.bayes_distribution = lambda *a, **k: (_ for _ in ()).throw(RuntimeError("off"))
view = tv.TeachingView()
view.resize(1400, 780)
view.ns_carding_combo.setCurrentText(pos["carding"][0])
view.ew_carding_combo.setCurrentText(pos["carding"][1])
view.smith_combo.setCurrentText(pos["carding"][2])
view.detail_combo.setCurrentText(detail)
view.refresh(board=board, contract=contract, declarer=contract.declarer, dummy=contract.declarer.partner(),
             visible_seats={Seat(s) for s in pos["visible"]}, ns_system=None, ew_system=None)
view.show()
for _i in range(5):
    app.processEvents()
if len(sys.argv) > 5:
    cell = view.numpad_zoom_cells()[int(sys.argv[5])]
    pm = cell.grab()
else:
    pm = view.grab()
pm.save(sys.argv[4])
print("saved", sys.argv[4])
