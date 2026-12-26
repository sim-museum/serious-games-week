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
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u11_shots")
os.makedirs(OUT, exist_ok=True)

import diff_analysis as da

app = da._setup_qt()
app.setStyle("Fusion")
app.setStyleSheet("QWidget { font-size: 13px; }")
from PyQt6.QtWidgets import QInputDialog, QMessageBox, QTabWidget


def shot(w, name):
    w.show()
    for _ in range(5):
        app.processEvents()
    w.grab().save(os.path.join(OUT, name))
    print("saved", name)
    w.close()


def tabs(w, base, names):
    t = w.findChildren(QTabWidget)[0]
    for i, n in enumerate(names):
        t.setCurrentIndex(i)
        shot(w, f"{base}_{n}.png") if False else None
        w.show()
        for _ in range(5):
            app.processEvents()
        w.grab().save(os.path.join(OUT, f"{base}_{n}.png"))
        print("saved", f"{base}_{n}.png")
    w.close()


from backend.models import Bid, BoardState, Hand, Seat, Suit, Trick, Vulnerability
from ui.dialogs.dealer_vul import BoardNumberDialog, DealerVulnerabilityDialog
from ui.dialogs.deal_converter import DealConverterDialog
from ui.dialogs.remark_dialog import RemarkDialog
from ui.dialogs import info_tables as T
from ui.dialogs.auction_tricks_dialog import AuctionTricksDialog
from ui.dialogs.lead_signal_dialog import ConfigCheckDialog
from ui.dialogs.programming_help import ProgrammingHelpDialog

shot(DealerVulnerabilityDialog(Seat.EAST, Vulnerability.EW), "pyqt_dealer_vul.png")
shot(BoardNumberDialog(6), "pyqt_board_number.png")
dlg = QInputDialog()
dlg.setWindowTitle("Load Pavlicek Deal")
dlg.setLabelText("Enter Pavlicek deal number (base-72 format, e.g., 6agBeN!sWCn#IdjB):")
dlg.resize(520, 140)
shot(dlg, "pyqt_load_number.png")

rng = random.Random(3)
from backend.models import Card, Rank
deck = [Card(Suit(s), Rank(r)) for s in range(4) for r in range(13)]
rng.shuffle(deck)
hands = {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}
conv = DealConverterDialog()
conv.set_deal(hands)
shot(conv, "pyqt_convert.png")
rem = RemarkDialog(None, board=BoardState(board_number=5), remark={"text": "Count the losers before the first call", "show_start": True, "show_end": True})
shot(rem, "pyqt_remark.png")
shot(T.IMPTableDialog(), "pyqt_imp.png")
tabs(T.ProbabilitiesDialog(), "pyqt_prob", ["breaks", "hcp", "finesses"])
tabs(T.ScoringReferenceDialog(), "pyqt_scoring", ["tricks", "undertricks", "bonuses"])

bids = [Bid(level=1, suit=Suit.NOTRUMP), Bid.make_pass(), Bid(level=3, suit=Suit.NOTRUMP), Bid.make_pass(), Bid.make_pass(), Bid.make_pass()]
tricks, rem_cards = [], {s: list(h.cards) for s, h in hands.items()}
leader = Seat.EAST
for _ in range(4):
    tr = Trick(cards=[], leader=leader)
    for k in range(4):
        seat = Seat((leader + k) % 4)
        hand = rem_cards[seat]
        legal = [c for c in hand if tr.cards and c.suit == tr.cards[0].suit] or hand
        c = rng.choice(legal)
        hand.remove(c)
        tr.add_card(c, None)
    tricks.append(tr)
    leader = tr.winner
board = BoardState(board_number=5, dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, hands={s: Hand(cards=rem_cards[s]) for s in Seat}, auction=bids, tricks=tricks)
tinfo = [{"leader": t.leader.to_char(), "cards": {Seat((t.leader + k) % 4).to_char(): c for k, c in enumerate(t.cards)}, "winner": t.winner.to_char()} for t in tricks]
shot(AuctionTricksDialog(None, board=board, tricks=tinfo, visible_seats={Seat.SOUTH}), "pyqt_record.png")
shot(ConfigCheckDialog(), "pyqt_check_config.png")
shot(ProgrammingHelpDialog(), "pyqt_rosetta.png")
import inspect
from ui.main_window import MainWindow
import re
src = inspect.getsource(MainWindow._on_help)
txt = re.search(r'help_text = """(.*?)"""', src, re.S).group(1)
mb = QMessageBox(QMessageBox.Icon.Information, "Help", txt)
shot(mb, "pyqt_help.png")
try:
    from ui.dialogs.preferences import PreferencesDialog
    pd = PreferencesDialog(None)
    pd.resize(760, 640)
    t = pd.findChildren(QTabWidget)[0]
    for i in range(t.count()):
        if "isplay" in t.tabText(i) or "able" in t.tabText(i):
            t.setCurrentIndex(i)
    shot(pd, "pyqt_prefs.png")
except Exception as ex:
    print("preferences not shown:", repr(ex))
sys.stdout.flush()
os._exit(0)
