# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
import random
import time
from typing import Optional, Tuple

from .models import BoardState, Card, Seat, Suit

ENABLED = os.environ.get("BIQ_LEAD_SIM", "1") == "1"
N_SAMPLES = int(os.environ.get("BIQ_LEAD_SIM_SAMPLES", "48"))
BUDGET = float(os.environ.get("BIQ_LEAD_SIM_BUDGET", "8.0"))
LEAD_STALL = int(os.environ.get("BIQ_LEAD_SAMPLER_STALL", "300"))
MIN_SAMPLES = 16
SIG = os.environ.get("BIQ_LEAD_SIM_SIG", "0") == "1"
SIG_MARGIN = float(os.environ.get("BIQ_LEAD_SIM_MARGIN", "0.5"))
SIG_T = float(os.environ.get("BIQ_LEAD_SIM_T", "2.0"))
LAST: dict = {}

LEARNED = os.environ.get("BIQ_LEARNED_INFER", "sample").strip().lower()
LEARNED_ALPHA = float(os.environ.get("BIQ_LEARNED_INFER_ALPHA", "1.0"))
LEARNED_CAP = float(os.environ.get("BIQ_LEARNED_INFER_CAP", "8.0"))
DIAG = os.environ.get("BIQ_LEAD_SIM_DIAG", "0") == "1"


def _learned_view(board, seat, hand):
    try:
        from . import learned_infer as li, bid_sim, side_systems
        if not li.available():
            return None
        from .models import Vulnerability
        my = [bid_sim._code(c) for c in hand.cards]
        ps = bid_sim.play_system()
        name = getattr(ps, "name", None) or "SAYC"
        systems = []
        for s in range(4):
            st = Seat(s)
            try:
                sys_s = side_systems.for_seat(st, ps) if side_systems.active() else None
            except Exception:
                sys_s = None
            systems.append(getattr(sys_s, "name", None) or name)
        vul = board.vulnerability
        vns = vul in (Vulnerability.NS, Vulnerability.BOTH)
        vew = vul in (Vulnerability.EW, Vulnerability.BOTH)
        pred = li.predict(list(board.auction), int(board.dealer), int(seat), vns, vew, my,
                          systems=systems)
        if pred is None:
            return None
        return li.logratio_tables(pred, li.prior_tables(my)), my
    except Exception:
        return None


def set_enabled(on: bool) -> None:
    global ENABLED
    ENABLED = bool(on)
_DDS_STRAIN = {Suit.SPADES: 1, Suit.HEARTS: 2, Suit.DIAMONDS: 3,
               Suit.CLUBS: 4, Suit.NOTRUMP: 5}


def choose_opening_lead(board: BoardState, seat: Seat, rule_card: Card,
                        system=None) -> Optional[Tuple[Card, str]]:
    if not ENABLED or board.contract is None:
        return None
    try:
        return _choose(board, seat, rule_card, system)
    except Exception:
        return None


def _choose(board, seat, rule_card, system):
    from . import bid_sim, native_bidder as nb, native_lead
    from .bidding_systems import get_system
    from .dds import DDSolver
    hand = board.hands[seat]
    if len(hand.cards) != 13 or len(board.auction) < 4:
        return None
    system = system or bid_sim.sampler_system() or get_system("SAYC")
    t0 = time.time()
    state = nb.parse_auction(seat, board.dealer, list(board.auction),
                             vulnerability=board.vulnerability)
    seed = bid_sim._seed(state, hand) ^ 0x1EAD
    weights = None
    learned = _learned_view(board, seat, hand) if LEARNED in ("weight", "sample") else None
    if learned is not None and LEARNED == "sample":
        layouts = []
    else:
        sampler = bid_sim._Sampler(state, hand, system, random.Random(seed),
                                   t0 + BUDGET * 3,
                                   stall=LEAD_STALL)
        layouts = sampler.sample(N_SAMPLES)
    if learned is not None:
        from . import learned_infer as li
        tables, my = learned
        if LEARNED == "sample":
            layouts = li.sample_layouts(tables, my, int(seat), N_SAMPLES, random.Random(seed),
                                        alpha=LEARNED_ALPHA)
            layouts = [{Seat(k): v for k, v in lay.items()} for lay in layouts]
        elif len(layouts) >= MIN_SAMPLES:
            import math as _m
            lr = [li.layout_logratio(tables, {int(k): v for k, v in lay.items()}, int(seat),
                                     LEARNED_ALPHA) for lay in layouts]
            top = max(lr)
            w = [_m.exp(x - top) for x in lr]
            mean = sum(w) / len(w)
            w = [min(x / mean, LEARNED_CAP) for x in w]
            mean = sum(w) / len(w)
            weights = [x / mean for x in w]
    if DIAG:
        LAST["feats"] = [{int(k): [sum(1 for c in v if c // 13 == s) for s in range(4)]
                          + [sum(bid_sim._HCP[c % 13] for c in v)] for k, v in lay.items()}
                         for lay in layouts]
    if len(layouts) < MIN_SAMPLES:
        return None
    mine = [bid_sim._code(c) for c in hand.cards]
    pbns = []
    for lay in layouts:
        full = dict(lay)
        full[seat] = mine
        pbns.append(bid_sim._pbn(full))
    c = board.contract
    res = DDSolver().solve(_DDS_STRAIN[c.suit], seat.value, [], pbns,
                           solutions=3)
    n = len(pbns)
    dbl = 2 if getattr(c, "redoubled", False) else (1 if getattr(c, "doubled", False) else 0)
    vul = bid_sim._side_vul(board.vulnerability, c.declarer)

    def defence_score(def_tricks: int) -> int:
        return -bid_sim.duplicate_score(c.level, c.suit, 13 - def_tricks, vul, dbl)

    scores = {}
    for code, tricks in res.items():
        if code not in mine or len(tricks) != n:
            continue
        scores[code] = [defence_score(t) for t in tricks]
    rc = bid_sim._code(rule_card)
    if rc not in scores or len(scores) < 2:
        return None
    base = scores[rc]
    wt = weights or [1.0] * n
    gain = {code: sum(w * bid_sim._imp(a - b) for w, a, b in zip(wt, sc, base)) / n
            for code, sc in scores.items()}
    tricks_avg = {code: sum(w * t for w, t in zip(wt, res[code])) / n for code in scores}
    best = max(gain, key=lambda k: (gain[k], tricks_avg[k]))
    per = [w * bid_sim._imp(a - b) for w, a, b in zip(wt, scores[best], base)]
    import math
    var = sum((x - gain[best]) ** 2 for x in per) / max(1, n - 1)
    se = math.sqrt(var / n) if n > 1 else float("inf")
    tval = gain[best] / se if se > 0 else (float("inf") if gain[best] > 0 else 0.0)
    feats = LAST.get("feats")
    LAST.clear()
    if feats is not None:
        LAST["feats"] = feats
    LAST.update({"rule": rc, "best": best, "gain": gain[best], "t": tval, "n": n,
                 "learned": LEARNED if learned is not None else "off",
                 "ess": (round(n * n / sum(w * w for w in wt), 1) if weights else n)})
    if gain[best] <= 0.05:
        return None
    if SIG and (gain[best] < SIG_MARGIN or tval < SIG_T):
        return None
    suit = best // 13
    in_suit = sorted([x for x in mine if x // 13 == suit], key=lambda x: x % 13)
    try:
        conv = native_lead._pick_card_from_suit(
            [bid_sim._CARDS[x] for x in in_suit],
            c.suit != Suit.NOTRUMP,
            trump_suit=c.suit if c.suit != Suit.NOTRUMP else None)
        cc = bid_sim._code(conv)
        if cc in gain and gain[cc] >= gain[best] - 0.05:
            best = cc
    except Exception:
        pass
    card = bid_sim._CARDS[best]
    LAST["final"] = best
    why = (f"Simulated lead: {n} layouts consistent with the auction, "
           f"double-dummy; {card.suit.to_char()}{'AKQJT98765432'[card.rank]} "
           f"averages {tricks_avg[best]:.2f} defensive tricks, "
           f"{gain[best]:+.1f} IMP over the table lead "
           f"({rule_card.suit.to_char()}{'AKQJT98765432'[rule_card.rank]}).")
    return card, why
