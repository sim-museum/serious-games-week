#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import types

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u8d_shots")
PACKS = os.path.expanduser("~/sgw/FRI/biq_harness/tools/runs/mine")
os.makedirs(OUT, exist_ok=True)

import diff_analysis as da

app = da._setup_qt()
app.setStyle("Fusion")
import random
from backend.models import Bid, Card, Contract, Hand, Player, PlayerType, Rank, Seat, Suit, Trick, Vulnerability
from ui.dialogs.deal_filter import DealFilterDialog
from ui.dialogs.player_config import PlayerConfigDialog
from ui.dialogs.print_dialog import PrintCurrentHandDialog
from ui.dialogs.compete_quiz import CompeteQuizDialog
from ui.dialogs.defence_trainer import DefenceTrainerDialog
from backend import compete_quiz as CQ, defence_trainer as DT


def shot(d, name):
    d.show()
    for _ in range(5):
        app.processEvents()
    d.grab().save(os.path.join(OUT, name))
    print("saved", name)
    d.close()


shot(DealFilterDialog(), "pyqt_form_deal_filter.png")
players = {s: Player(seat=s, player_type=PlayerType.HUMAN if s == Seat.SOUTH else PlayerType.COMPUTER, name=n, visible=True)
           for s, n in zip(Seat, ["North", "East", "South", "West"])}
shot(PlayerConfigDialog(players), "pyqt_form_players.png")

rng = random.Random(3)
cards = [Card(Suit(s), Rank(r)) for s in range(4) for r in range(13)]
rng.shuffle(cards)
hands = {Seat(i): Hand(cards=cards[i * 13:(i + 1) * 13]) for i in range(4)}
auction = [Bid(level=1, suit=Suit.CLUBS), Bid(is_pass=True), Bid(level=1, suit=Suit.SPADES), Bid(is_pass=True), Bid(level=4, suit=Suit.SPADES),
           Bid(is_pass=True), Bid(is_pass=True), Bid(is_pass=True)]
tricks = []
pool = list(cards)
for t in range(3):
    tr = Trick(leader=Seat((t + 1) % 4))
    for _ in range(4):
        tr.add_card(pool.pop(), Suit.SPADES)
    tricks.append(tr)
contract = Contract(level=4, suit=Suit.SPADES, declarer=Seat.SOUTH)
board = types.SimpleNamespace(board_number=7, dealer=Seat.NORTH, vulnerability=Vulnerability.NS, auction=auction, tricks=tricks, contract=contract)
shot(PrintCurrentHandDialog(board, original_hands=hands, contract=contract, result_str="Made", banner_text="playing finished: South made 4S"), "pyqt_form_print.png")

pk = os.path.join(PACKS, "compete_pack.jsonl")
if os.path.exists(pk):
    d = CompeteQuizDialog(pack=CQ.load_pack(pk, seed=0))
    d.answer("bid")
    shot(d, "pyqt_form_compete_answer.png")
pk = os.path.join(PACKS, "defence_pack.jsonl")
if os.path.exists(pk):
    d = DefenceTrainerDialog(pack=DT.load_pack(pk), seed=None)
    d.answer(d.pos.legal()[0])
    shot(d, "pyqt_form_defence_answer.png")
sys.stdout.flush()
os._exit(0)
