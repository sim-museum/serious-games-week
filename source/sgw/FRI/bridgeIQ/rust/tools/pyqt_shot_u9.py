#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "bridgeIQ"))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ["HOME"] = tempfile.mkdtemp(prefix="biq_u9_home_")
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/sgw/out/u9_shots")
os.makedirs(OUT, exist_ok=True)

import diff_analysis as da

app = da._setup_qt()
app.setStyle("Fusion")
import diff_u9 as U
from backend import side_systems
from backend.models import BoardState
from ui.dialogs import deal_analysis as DA

D = DA.DealAnalysisDialog


def shot(d, name):
    d.show()
    for _ in range(5):
        app.processEvents()
    d.grab().save(os.path.join(OUT, name))
    print("saved", name)
    d.close()


rng = random.Random(5)
a = None
for cand in U._auctions(12, 3):
    if U._play(cand, rng) is not None and any(not b.is_pass for b in cand["auction"]):
        a = cand
        break
contract, tricks = U._play(a, rng)
board = BoardState(dealer=a["dealer"], vulnerability=a["vul"], hands={}, auction=list(a["auction"]), contract=contract, tricks=tricks)
side_systems.set_sides(ns=a["ns"], ew=a["ew"])
from backend.config import get_config_manager
get_config_manager().config.preferences.native_bidding_system = a["ns"]
import backend.bidding_systems as BS
_gs = BS.get_system
BS.get_system = lambda n: n if not isinstance(n, str) else _gs(n)
dlg = D(None, board=board, auction=board.auction, tricks=tricks, engine=None, original_hands=a["hands"])
shot(dlg, "pyqt_eval_setup.png")


class Stub:
    _fmt_bid = staticmethod(D._fmt_bid)
    _fmt_card = staticmethod(D._fmt_card)


st = Stub()
st.board, st.auction, st.tricks, st.original_hands = board, board.auction, tricks, a["hands"]
dd = D._dd_by_card(st)
rows = []
for i, b in enumerate(board.auction):
    if (int(a["dealer"]) + i) % 4 != 2:
        continue
    sysc = D._system_call(st, i)
    played = D._fmt_bid(b)
    text = "the system's own call" if sysc.split(" (", 1)[0].strip() == played.strip() else f"You called {played}."
    rows.append((f"#{i + 1:02d}  bid  {played}", "good" if text.startswith("the") else "neutral", D._system_note((sysc, played) if sysc else None, text)))
for ti, t in enumerate(tricks, start=1):
    for ci, card in enumerate(t.cards):
        if (int(t.leader) + ci) % 4 != 2:
            continue
        info = dd.get((ti, ci))
        status, text = ("good", "optimal") if not (info and info["lost"]) else ("good", f"This card gave away {info['lost']} trick(s).")
        status, text = D._dd_grade(status, text, info if info else False)
        rows.append((f"#{ti:02d}.{ci + 1}  S {D._fmt_card(card)}", status, text))
shot(DA.EvaluationOfActionsDialog(None, [(l, s, t, "") for l, s, t in rows]), "pyqt_eval_list.png")
sys.stdout.flush()
os._exit(0)
