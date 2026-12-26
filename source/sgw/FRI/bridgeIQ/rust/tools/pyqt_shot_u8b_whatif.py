#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import diff_analysis as da

app = da._setup_qt()
from backend.models import Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability
from backend import whatif_play as wp
from ui.dialogs.whatif_dialog import WhatIfDialog

pos = json.load(open(sys.argv[1]))[int(sys.argv[2])]
hands = {s: Hand.from_pbn(pos["hands"][s.to_char()]) for s in Seat}
auction = [Bid.make_pass() if "p" in b else Bid.make_double() if "d" in b else Bid.make_redouble() if "r" in b
           else Bid(level=b["l"], suit=Suit.from_char(b["s"])) for b in pos["auction"]]
c = pos["contract"]
contract = Contract(c["level"], Suit.from_char(c["suit"]), doubled=bool(c["dbl"]), redoubled=bool(c["rdbl"]), declarer=Seat(c["declarer"]))
trump = None if contract.suit == Suit.NOTRUMP else contract.suit
tricks, cur = [], Trick(cards=[], leader=contract.declarer.next())
live = {s: Hand(list(h.cards)) for s, h in hands.items()}
for code in pos["plays"]:
    card = Card.from_code52(code)
    cur.add_card(card, trump)
    if len(cur.cards) == 4:
        tricks.append(cur)
        cur = Trick(cards=[], leader=cur.winner)
rec = tricks + ([cur] if cur.cards else [])
controlled = wp.controlled_seats(contract, {Seat.SOUTH})
dlg = WhatIfDialog(hands, contract, auction, rec, len(pos["plays"]), controlled, board_number=pos["board"],
                   vulnerability=Vulnerability[pos["vul"]], title=f"Board {pos['board']}, Open room")
dlg.resize(1000, 860)
dlg.show()
end = time.time() + 20
while time.time() < end:
    app.processEvents()
    time.sleep(0.02)
    if dlg.line.user_to_play() and not dlg._busy():
        break
for _ in range(10):
    app.processEvents()
dlg.grab().save(sys.argv[3])
print("saved", sys.argv[3])
