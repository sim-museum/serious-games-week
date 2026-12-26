#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["IQ_LLM_BASE_URL"] = "http://127.0.0.1:9/v1"
os.environ["IQ_LLM_KEEP_WARM"] = "0"
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u13_shots")
os.makedirs(OUT, exist_ok=True)

import diff_analysis as da

app = da._setup_qt()
app.setStyle("Fusion")
app.setStyleSheet("QWidget { font-size: 13px; }")
from PyQt6.QtWidgets import QTabWidget


def shot(w, name):
    w.show()
    for _ in range(5):
        app.processEvents()
    w.grab().save(os.path.join(OUT, name))
    print("saved", name)
    w.close()


from backend.models import Bid, BoardState, Card, Hand, Rank, Seat, Suit, Vulnerability
from ui.dialogs.minibridge_dialog import MiniBridgeDialog, MultiplayDialog
from ui.dialogs.minibridge_rounds import MiniBridgePointsDialog, MiniBridgeContractDialog
from ui.dialogs.bid_list_dialog import BidListDialog
from ui.dialogs.simulation import SimulationDialog
from ui.dialogs.tournament_file_dialog import TournamentFileDialog
from ui.dialogs.lead_signal_dialog import LeadSignalDialog
from ui.dialogs.bid_meaning_editor import BidMeaningEditorDialog

rng = random.Random(5)
deck = [Card(Suit(s), Rank(r)) for s in range(4) for r in range(13)]
rng.shuffle(deck)
hands = {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}

shot(MultiplayDialog(), "pyqt_multiplay.png")
shot(BidListDialog(seat=Seat.SOUTH), "pyqt_bid_list.png")
board = BoardState(board_number=5, dealer=Seat.NORTH, vulnerability=Vulnerability.NS, hands=hands, auction=[])
shot(SimulationDialog(None, board, Seat.SOUTH), "pyqt_bid_simulation.png")
shot(MiniBridgeDialog(), "pyqt_minibridge_mode.png")
shot(MiniBridgePointsDialog(seat_char="S", hint_hp=24), "pyqt_minibridge_round1.png")
shot(MiniBridgeContractDialog(hint_level=3, hint_suit="NT"), "pyqt_minibridge_round2.png")
shot(TournamentFileDialog(), "pyqt_tournament_file.png")
dlg = LeadSignalDialog(pair="NS")
t = dlg.findChildren(QTabWidget)[0]
for i, n in enumerate(["lead", "signal", "discard"][: t.count()]):
    t.setCurrentIndex(i)
    dlg.show()
    for _ in range(5):
        app.processEvents()
    dlg.grab().save(os.path.join(OUT, f"pyqt_lead_signal_{n}.png"))
    print("saved", f"pyqt_lead_signal_{n}.png")
dlg.close()
shot(BidMeaningEditorDialog(system_key="SAYC", bid="1NT"), "pyqt_bid_meaning_editor.png")

try:
    from ui.main_window import BiddingFlowchartDialog
    from backend.bidding_systems import get_system
    shot(BiddingFlowchartDialog(None, board, Seat.SOUTH, get_system("SAYC")), "pyqt_flowchart.png")
except Exception as e:
    print("no flowchart picture:", e)
