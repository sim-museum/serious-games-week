# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import math
import os
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Set, Tuple

try:
    import numpy as np
except Exception:
    np = None

FILE = Path(os.environ.get("BIQ_DECL_INFER_FILE",
                           str(Path.home() / "bridge_data" / "learned_infer" / "s15" / "decl_infer.npz")))
_HCP = [4, 3, 2, 1] + [0] * 9
HON = 4

LEAD_SUIT_BASE = ["len1", "len2", "len3", "len4", "len5", "len6p", "hA", "hK", "hQ", "hJ", "hT",
                  "seq2", "seq3", "AnoK", "KnoAQ", "AQnoK", "hcp", "long_hon", "short_hon",
                  "trump", "p_bid", "me_bid", "decl_bid", "dummy_bid", "unbid"]
N_LS = 2 * len(LEAD_SUIT_BASE)


def _suit_ranks(cards, s):
    return sorted(c % 13 for c in cards if c // 13 == s)


def lead_suit_feats(ranks: List[int], ctx: dict, s: int) -> List[float]:
    n = len(ranks)
    held = set(ranks)
    hA, hK, hQ, hJ, hT = (r in held for r in range(5))
    top = ranks[0]
    seq2 = n >= 2 and ranks[1] == top + 1 and top <= 3
    seq3 = n >= 3 and seq2 and ranks[2] == top + 2
    hcp = sum(_HCP[r] for r in ranks) / 4.0
    anyh = hA or hK or hQ
    p, m, d, du = (s in ctx["p_suits"], s in ctx["me_suits"], s in ctx["decl_suits"],
                   s in ctx["dummy_suits"])
    f = [n == 1, n == 2, n == 3, n == 4, n == 5, n >= 6, hA, hK, hQ, hJ, hT, seq2, seq3,
         hA and not hK, hK and not hA and not hQ, hA and hQ and not hK, hcp,
         n >= 4 and anyh, n <= 2 and anyh, s == ctx["trump"], p, m, d, du,
         not (p or m or d or du)]
    return f

LEAD_CARD_BASE = ["i0", "i1", "i2", "i3", "i4p", "low", "low2", "hon", "seqtop", "seqmem"]
_LC_CLASSES = 4
N_LC = 2 * _LC_CLASSES * len(LEAD_CARD_BASE) + 3


def _seq_flags(ranks_desc: List[int], i: int, gone: Set[int] = frozenset()) -> Tuple[bool, bool]:
    held = set(ranks_desc)
    r = ranks_desc[i]
    if r > HON + 1:
        return False, False

    def touch(x):
        return x in held or x in gone
    below = r + 1 <= 12 and touch(r + 1)
    above = r - 1 >= 0 and touch(r - 1)
    return (below and not above and r <= HON), (above and r <= HON + 1)


def lead_card_feats(ranks_desc: List[int], i: int, nt: bool, partners_suit: bool) -> List[float]:
    n = len(ranks_desc)
    st, sm = _seq_flags(ranks_desc, i)
    base = [i == 0, i == 1, i == 2, i == 3, i >= 4, i == n - 1, n >= 3 and i == n - 2,
            ranks_desc[i] <= HON, st, sm]
    cls = min(n, 5) - 2
    out = [0.0] * N_LC
    off = ((0 if nt else 1) * _LC_CLASSES + cls) * len(LEAD_CARD_BASE)
    for k, v in enumerate(base):
        out[off + k] = float(v)
    if partners_suit:
        out[-3], out[-2], out[-1] = float(i == 0), float(i == n - 1), float(n >= 3 and i == n - 2)
    return out


def lead_context(board, leader: int) -> dict:
    from . import native_lead
    from .models import Seat
    auction = list(board.auction or [])
    L = Seat(leader)
    decl = board.contract.declarer
    p = native_lead._partner_suits(auction, L, board.dealer)
    return {"nt": board.contract.suit.value == 4,
            "trump": None if board.contract.suit.value == 4 else board.contract.suit.value,
            "p_suits": {x.value for x in p},
            "me_suits": {x.value for x in native_lead._bid_suits_by_seat(auction, board.dealer, L)},
            "decl_suits": {x.value for x in native_lead._bid_suits_by_seat(auction, board.dealer, decl)},
            "dummy_suits": {x.value for x in native_lead._bid_suits_by_seat(auction, board.dealer,
                                                                            decl.partner())}}

FOLLOW_BASE = ["low", "low2", "low3", "high", "hon", "win", "cheapwin", "overtake", "eqlow", "eqhigh"]
FOLLOW_CTX = ["k3", "k2f_e", "k2f_o", "k4f_e", "k4f_o", "k2l", "k4l", "ktr"]
N_FOL = len(FOLLOW_BASE) * len(FOLLOW_CTX)
DISC_BASE = ["tr_win", "tr_cheap", "tr_overp", "tr_lose", "len1", "len2", "len3", "len4", "len5p",
             "low", "low2", "high", "hon", "hcp", "plsuit", "dumlong", "oppbid"]
N_DIS = 2 * len(DISC_BASE)


def _beats(a: int, b: int, trump: Optional[int]) -> bool:
    if a // 13 == b // 13:
        return a % 13 < b % 13
    return trump is not None and a // 13 == trump


def _win_idx(cards: Sequence[int], trump: Optional[int]) -> int:
    w = 0
    for i in range(1, len(cards)):
        if _beats(cards[i], cards[w], trump):
            w = i
    return w


def follow_ctx(pos: int, first_in_suit: bool, n: int, trump_follow: bool) -> int:
    if trump_follow:
        return 7
    if pos == 2:
        return 0
    if pos == 1:
        return (1 if n % 2 == 0 else 2) if first_in_suit else 5
    return (3 if n % 2 == 0 else 4) if first_in_suit else 6


def follow_feats(hold: List[int], trick: Sequence[int], trump: Optional[int], ctx: int,
                 gone: Set[int]) -> List[List[float]]:
    hs = sorted(hold, key=lambda c: c % 13)
    n = len(hs)
    wi = _win_idx(trick, trump)
    winc = trick[wi]
    pos = len(trick)
    partner_winning = (pos - wi) == 2
    beat = [(_beats(c, winc, trump)) for c in hs]
    cheap = None
    if not partner_winning:
        bs = [c for c, b in zip(hs, beat) if b]
        cheap = bs[-1] if bs else None
    ranks = [c % 13 for c in hs]
    held = set(ranks)
    gr = {x % 13 for x in gone if x // 13 == hs[0] // 13}
    rows = []
    for i, c in enumerate(hs):
        r = c % 13
        up = r - 1
        while up >= 0 and up in gr:
            up -= 1
        dn = r + 1
        while dn <= 12 and dn in gr:
            dn += 1
        eq_up = up >= 0 and up in held
        eq_dn = dn <= 12 and dn in held
        base = [i == n - 1, i == n - 2, n >= 3 and i == n - 3, i == 0, r <= HON,
                beat[i] and not partner_winning, c == cheap, beat[i] and partner_winning,
                eq_up and not eq_dn, eq_dn and not eq_up]
        row = [0.0] * N_FOL
        off = ctx * len(FOLLOW_BASE)
        for k, v in enumerate(base):
            row[off + k] = float(v)
        rows.append((c, row))
    return rows


def discard_feats(hand: List[int], trick: Sequence[int], trump: Optional[int], nt: bool,
                  pub: dict) -> List[Tuple[int, List[float]]]:
    wi = _win_idx(trick, trump)
    winc = trick[wi]
    pos = len(trick)
    partner_winning = (pos - wi) == 2
    by = [[] for _ in range(4)]
    for c in hand:
        by[c // 13].append(c)
    for s in range(4):
        by[s].sort(key=lambda c: c % 13)
    cheap = None
    if trump is not None and not partner_winning:
        ws = [c for c in by[trump] if _beats(c, winc, trump)]
        cheap = ws[-1] if ws else None
    rows = []
    off = 0 if nt else len(DISC_BASE)
    for s in range(4):
        hs = by[s]
        n = len(hs)
        hcp = sum(_HCP[c % 13] for c in hs) / 4.0
        for i, c in enumerate(hs):
            row = [0.0] * N_DIS
            if trump is not None and s == trump:
                b = _beats(c, winc, trump)
                base = [b and not partner_winning, c == cheap, b and partner_winning, not b] + [0] * 13
            else:
                base = [0, 0, 0, 0, n == 1, n == 2, n == 3, n == 4, n >= 5, i == n - 1,
                        n >= 3 and i == n - 2, n >= 2 and i == 0, c % 13 <= HON, hcp,
                        s in pub["pl_suits"], pub["dummy_len"][s] >= 4, s in pub["opp_suits"]]
            for k, v in enumerate(base):
                row[off + k] = float(v)
            rows.append((c, row))
    return rows

class Model:
    def __init__(self, path: Path = FILE):
        z = np.load(path)
        self.w = {k: z[k] for k in ("lead_suit", "lead_card", "follow", "discard") if k in z}
        self.alpha = {k[6:]: float(z[k]) for k in z.files if k.startswith("alpha_")}
        self.extra = {k: z[k] for k in z.files if k == "lead_miss"}

    @staticmethod
    def _logsoft(w, rows):
        sc = [sum(wi * xi for wi, xi in zip(w, r) if xi) for r in rows]
        m = max(sc)
        lse = m + math.log(sum(math.exp(x - m) for x in sc))
        return [x - lse for x in sc]

    def lead_logp(self, hand: Set[int], lead: int, ctx: dict) -> float:
        suits = [s for s in range(4) if any(c // 13 == s for c in hand)]
        ls = lead // 13
        if ls not in suits:
            return -30.0
        lp = 0.0
        if len(suits) > 1 and "lead_suit" in self.w:
            w = self.w["lead_suit"]
            rows = []
            for s in suits:
                f = lead_suit_feats(_suit_ranks(hand, s), ctx, s)
                row = [0.0] * N_LS
                off = 0 if ctx["nt"] else len(LEAD_SUIT_BASE)
                for k, v in enumerate(f):
                    row[off + k] = float(v)
                rows.append(row)
            lp += self._logsoft(w, rows)[suits.index(ls)]
        rd = _suit_ranks(hand, ls)
        if len(rd) > 1 and "lead_card" in self.w:
            rows = [lead_card_feats(rd, i, ctx["nt"], ls in ctx["p_suits"]) for i in range(len(rd))]
            lp += self._logsoft(self.w["lead_card"], rows)[rd.index(lead % 13)]
        return lp

    def follow_logp(self, hold: List[int], card: int, trick, trump, ctx: int, gone) -> float:
        if len(hold) <= 1:
            return 0.0
        rows = follow_feats(hold, trick, trump, ctx, gone)
        lp = self._logsoft(self.w["follow"], [r for _, r in rows])
        return lp[[c for c, _ in rows].index(card)]

    def discard_logp(self, hand: List[int], card: int, trick, trump, nt, pub) -> float:
        if len(hand) <= 1:
            return 0.0
        rows = discard_feats(hand, trick, trump, nt, pub)
        lp = self._logsoft(self.w["discard"], [r for _, r in rows])
        return lp[[c for c, _ in rows].index(card)]


_MODEL = None
_TRIED = False


def available() -> bool:
    return model() is not None


def model() -> Optional[Model]:
    global _MODEL, _TRIED
    if not _TRIED:
        _TRIED = True
        try:
            if np is not None and FILE.exists():
                _MODEL = Model(FILE)
        except Exception:
            _MODEL = None
    return _MODEL

def play_events(tricks, hidden: Sequence[int], trump: Optional[int], dummy_orig: Set[int],
                opp_suits: Set[int]):
    ev = []
    gone: Set[int] = set()
    seen_suit = {d: set() for d in hidden}
    dummy_rem = set(dummy_orig)
    nplay = {d: 0 for d in hidden}
    led_by = {d: set() for d in hidden}
    for t, (leader, cards) in enumerate(tricks):
        for i, c in enumerate(cards):
            who = (leader + i) % 4
            if who in hidden and i > 0:
                led = cards[0] // 13
                if c // 13 == led:
                    ev.append((who, "f", c, list(cards[:i]), (i, led not in seen_suit[who]),
                               nplay[who], frozenset(gone)))
                else:
                    part = (who + 2) % 4
                    pub = {"pl_suits": set(led_by.get(part, ())),
                           "dummy_len": [sum(1 for x in dummy_rem if x // 13 == s) for s in range(4)],
                           "opp_suits": opp_suits}
                    ev.append((who, "d", c, list(cards[:i]), pub, nplay[who], frozenset(gone)))
            if who in hidden:
                seen_suit[who].add(c // 13)
                nplay[who] += 1
                if i == 0:
                    led_by[who].add(c // 13)
            dummy_rem.discard(c)
            gone.add(c)
    return ev


def plays_of(tricks, seat: int) -> List[int]:
    return [c for leader, cards in tricks for i, c in enumerate(cards) if (leader + i) % 4 == seat]


def events_logp(m: Model, ev, remaining: Dict[int, Set[int]], plays: Dict[int, List[int]],
                trump: Optional[int], nt: bool) -> float:
    lp = 0.0
    for who, kind, c, trick, info, k, gone in ev:
        hand = set(remaining[who]) | set(plays[who][k:])
        if kind == "f":
            hold = [x for x in hand if x // 13 == c // 13]
            pos, first = info
            ctx = follow_ctx(pos, first, len(hold), trump is not None and c // 13 == trump)
            lp += m.follow_logp(hold, c, trick, trump, ctx, gone)
        else:
            lp += m.discard_logp(sorted(hand), c, trick, trump, nt, info)
    return lp
