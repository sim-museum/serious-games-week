# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import math
import os
from pathlib import Path
from typing import Dict, List, Optional, Sequence

from . import learned_infer as li

try:
    import numpy as np
except Exception:
    np = None

DIR = Path(os.environ.get("BIQ_PLAY_INFER_DIR",
                          os.environ.get("BIQ_LEARNED_INFER_DIR",
                                         str(Path.home() / "bridge_data" / "learned_infer"))))
FILE = "play_model.npz"

HONOURS = 5
HON_CARDS = [s * 13 + r for s in range(4) for r in range(HONOURS)]
HON_INDEX = {c: i for i, c in enumerate(HON_CARDS)}
HCP_OF_RANK = li.HCP_OF_RANK

_o = li.N_FEAT
OFF_PLAYED = _o; _o += 4 * 52
OFF_POS = _o; _o += 52 * 4
OFF_WHEN = _o; _o += 52 * 4
OFF_LED = _o; _o += 13 * 4
OFF_WON = _o; _o += 13 * 4
OFF_SHOW = _o; _o += 4 * 4
OFF_SEQ = _o; _o += 2 * 4 * 3 * 13
OFF_DISC = _o; _o += 2 * 2 * 52
OFF_NTR = _o; _o += 13
OFF_NCUR = _o; _o += 4
OFF_DUMMY = _o; _o += 52
OFF_DUMLEN = _o; _o += 4 * 14
OFF_DECL = _o; _o += 2
OFF_CONTRACT = _o; _o += 7 + 5 + 3
N_FEAT = _o

GROUPS = [14, 14, 14, 14, 38] + [2] * len(HON_CARDS)
GROUP_OFF = []
_p = 0
for _g in GROUPS:
    GROUP_OFF.append((_p, _p + _g))
    _p += _g
N_OUT = _p
N_HEADS = len(GROUPS)
MASK = 255


def _bucket(t: int) -> int:
    return 0 if t == 0 else (1 if t <= 2 else (2 if t <= 5 else 3))


def _trick_winner(leader: int, cards: Sequence[int], trump: Optional[int]) -> int:
    wi, wc = 0, cards[0]
    led = cards[0] // 13
    for i, c in enumerate(cards[1:], 1):
        ct = trump is not None and c // 13 == trump
        wt = trump is not None and wc // 13 == trump
        if ct and not wt:
            wi, wc = i, c
        elif ct == wt and c // 13 == wc // 13 and c % 13 < wc % 13:
            wi, wc = i, c
    return (leader + wi) % 4


def features(calls, dealer: int, viewer: int, vul_ns: bool, vul_ew: bool, my_cards, declarer: int,
             dummy_cards, tricks, seat_types, seat_sys, contract) -> List[int]:
    f = li.active_features(calls, dealer, viewer, vul_ns, vul_ew, my_cards, seat_types, seat_sys,
                           done=True)
    dummy = (declarer + 2) % 4
    role = {viewer: 0, (viewer + 2) % 4: 1, declarer: 2, dummy: 3}
    level, strain, dbl = contract
    trump = None if strain == 4 else strain
    seq = {(r, s): 0 for r in (1, 2) for s in range(4)}
    disc = {1: 0, 2: 0}
    shown = set()
    ncomplete = 0
    ncur = 0
    for t, (leader, cards) in enumerate(tricks):
        if not cards:
            continue
        led = cards[0] // 13
        f.append(OFF_LED + t * 4 + role[leader])
        for j, c in enumerate(cards):
            p = (leader + j) % 4
            r = role[p]
            f.append(OFF_PLAYED + r * 52 + c)
            f.append(OFF_POS + c * 4 + j)
            f.append(OFF_WHEN + c * 4 + _bucket(t))
            s = c // 13
            if j and s != led:
                if (r, led) not in shown:
                    shown.add((r, led))
                    f.append(OFF_SHOW + r * 4 + led)
                if r in (1, 2) and disc[r] < 2:
                    f.append(OFF_DISC + ((r - 1) * 2 + disc[r]) * 52 + c)
                    disc[r] += 1
            if r in (1, 2) and seq[(r, s)] < 3:
                f.append(OFF_SEQ + (((r - 1) * 4 + s) * 3 + seq[(r, s)]) * 13 + c % 13)
                seq[(r, s)] += 1
        if len(cards) == 4:
            ncomplete += 1
            f.append(OFF_WON + t * 4 + role[_trick_winner(leader, cards, trump)])
        else:
            ncur = len(cards)
    f.append(OFF_NTR + min(12, ncomplete))
    f.append(OFF_NCUR + ncur)
    lens = [0, 0, 0, 0]
    for c in dummy_cards:
        f.append(OFF_DUMMY + c)
        lens[c // 13] += 1
    for s in range(4):
        f.append(OFF_DUMLEN + s * 14 + lens[s])
    f.append(OFF_DECL + (0 if (declarer - viewer) % 4 == 1 else 1))
    f.append(OFF_CONTRACT + level - 1)
    f.append(OFF_CONTRACT + 7 + strain)
    f.append(OFF_CONTRACT + 12 + dbl)
    return f


def targets(decl_cards, my_cards, dummy_cards, played) -> List[int]:
    lens = [0, 0, 0, 0]
    hcp = 0
    for c in decl_cards:
        lens[c // 13] += 1
        hcp += HCP_OF_RANK[c % 13]
    seen = set(my_cards) | set(dummy_cards) | set(played)
    dc = set(decl_cards)
    hon = [MASK if c in seen else (1 if c in dc else 0) for c in HON_CARDS]
    return lens + [hcp] + hon

_MODEL = None
_TRIED = False


def model():
    global _MODEL, _TRIED
    if not _TRIED:
        _TRIED = True
        p = DIR / FILE
        if np is not None and p.exists():
            try:
                m = li.MLP.load(p)
                if m.W[0].shape[0] == N_FEAT and m.W[-1].shape[1] == N_OUT:
                    _MODEL = m
            except Exception:
                _MODEL = None
    return _MODEL


def available() -> bool:
    return model() is not None


def group_log_softmax(logits):
    out = []
    for a, b in GROUP_OFF:
        z = logits[:, a:b]
        z = z - z.max(axis=1, keepdims=True)
        out.append(z - np.log(np.exp(z).sum(axis=1, keepdims=True)))
    return out


def predict_features(active: Sequence[int], base=None):
    m = model()
    if m is None:
        return None
    x = np.zeros((1, N_FEAT), np.float32)
    x[0, list(active)] = 1.0
    z = m.forward(x)
    if getattr(m, "meta", {}).get("residual"):
        if base is None:
            return None
        z = z + base[None, :]
    lp = group_log_softmax(z)
    return {"len": np.stack([lp[s][0] for s in range(4)]), "hcp": lp[4][0],
            "hon": np.stack([lp[5 + i][0] for i in range(len(HON_CARDS))])}


def _c52(card) -> int:
    return card.suit.value * 13 + card.rank.value


def board_view(board, seat, current_trick):
    from .models import Seat, Suit, Vulnerability
    c = board.contract
    if c is None:
        return None
    declarer = int(c.declarer.value)
    v = int(seat.value)
    if v in (declarer, (declarer + 2) % 4):
        return None
    auction = list(getattr(board, "auction", []) or [])
    if len(auction) < 4:
        return None
    tl = [(int(t.leader.value), [_c52(x) for x in t.cards]) for t in board.tricks]
    if current_trick:
        tl.append(((v - len(current_trick)) % 4, [_c52(x) for x in current_trick]))
    if not tl:
        return None
    played = {s: [] for s in range(4)}
    for leader, cards in tl:
        for j, x in enumerate(cards):
            played[(leader + j) % 4].append(x)
    dummy = (declarer + 2) % 4
    try:
        mine = [_c52(x) for x in board.hands[seat].cards] + played[v]
        dum = [_c52(x) for x in board.hands[Seat(dummy)].cards] + played[dummy]
    except Exception:
        return None
    if len(mine) != 13 or len(dum) != 13:
        return None
    from . import bid_sim, side_systems
    ps = bid_sim.play_system()
    name = getattr(ps, "name", None) or "SAYC"
    systems = []
    for s in range(4):
        try:
            sys_s = side_systems.for_seat(Seat(s), ps) if side_systems.active() else None
        except Exception:
            sys_s = None
        systems.append(getattr(sys_s, "name", None) or name)
    types = li.seat_types()
    systems = [("RIVAL" if types[i] == "rival" else systems[i]) for i in range(4)]
    vul = board.vulnerability
    vns = vul in (Vulnerability.NS, Vulnerability.BOTH)
    vew = vul in (Vulnerability.EW, Vulnerability.BOTH)
    strain = {Suit.SPADES: 0, Suit.HEARTS: 1, Suit.DIAMONDS: 2, Suit.CLUBS: 3,
              Suit.NOTRUMP: 4}[c.suit]
    dbl = 2 if getattr(c, "redoubled", False) else (1 if getattr(c, "doubled", False) else 0)
    calls = [li.call_code(b) for b in auction]
    f = features(calls, int(board.dealer.value), v, vns, vew, mine, declarer, dum, tl, types, systems,
                 (c.level, strain, dbl))
    return f, mine, declarer, base_vector(v, declarer, mine, dum, tl)


def tables(board, seat, current_trick):
    if not available():
        return None
    try:
        bv = board_view(board, seat, current_trick)
        if bv is None:
            return None
        f, mine, declarer, base = bv
        p = predict_features(f, base)
        if p is None:
            return None
        return {"len": p["len"], "hcp": p["hcp"],
                "hon": {c: (float(p["hon"][i][0]), float(p["hon"][i][1]))
                        for i, c in enumerate(HON_CARDS)}, "declarer": declarer}
    except Exception:
        return None

def uniform_tables(fixed_d: Sequence[int], free: Sequence[int], need_d: int, played_d: Sequence[int]):
    base_len = [0, 0, 0, 0]
    base_hcp = 0
    for c in list(fixed_d) + list(played_d):
        base_len[c // 13] += 1
        base_hcp += HCP_OF_RANK[c % 13]
    n = len(free)
    L = np.full((4, 14), -np.inf)
    for s in range(4):
        u = sum(1 for c in free if c // 13 == s)
        tot = math.comb(n, need_d)
        for k in range(0, min(u, need_d) + 1):
            if need_d - k <= n - u and base_len[s] + k <= 13:
                L[s, base_len[s] + k] = math.log(math.comb(u, k) * math.comb(n - u, need_d - k) / tot)
    pts = [HCP_OF_RANK[c % 13] for c in free if HCP_OF_RANK[c % 13] > 0]
    spots = n - len(pts)
    ways = np.zeros((len(pts) + 1, 38))
    ways[0, 0] = 1.0
    for p_ in pts:
        for j in range(len(pts) - 1, -1, -1):
            ways[j + 1, p_:] += ways[j, :38 - p_]
    h = np.zeros(38)
    for j in range(0, min(need_d, len(pts)) + 1):
        if need_d - j <= spots:
            h += ways[j] * math.comb(spots, need_d - j)
    H = np.full(38, -np.inf)
    if h.sum() > 0:
        h /= h.sum()
        for x in range(38):
            if h[x] > 0 and base_hcp + x < 38:
                H[base_hcp + x] = math.log(h[x])
    pd = need_d / n if n else 0.0
    return {"len": L, "hcp": H, "p_decl": pd}


def split_state(viewer: int, declarer: int, my_cards, dummy_cards, tricks):
    partner = (viewer + 2) % 4
    played = {declarer: [], partner: []}
    shown = {declarer: set(), partner: set()}
    gone = set()
    for leader, cards in tricks:
        for j, c in enumerate(cards):
            p = (leader + j) % 4
            gone.add(c)
            if p in played:
                played[p].append(c)
                if j and c // 13 != cards[0] // 13:
                    shown[p].add(cards[0] // 13)
    seen = set(my_cards) | set(dummy_cards) | gone
    unseen = [c for c in range(52) if c not in seen]
    fixed_d, fixed_p, free = [], [], []
    for c in unseen:
        s = c // 13
        if s in shown[declarer] and s in shown[partner]:
            return None
        if s in shown[partner]:
            fixed_d.append(c)
        elif s in shown[declarer]:
            fixed_p.append(c)
        else:
            free.append(c)
    need_d = 13 - len(played[declarer]) - len(fixed_d)
    if need_d < 0 or need_d > len(free):
        return None
    return fixed_d, fixed_p, free, need_d, played[declarer]


BASE_FLOOR = -30.0


def base_vector(viewer: int, declarer: int, my_cards, dummy_cards, tricks):
    out = np.zeros(N_OUT, np.float32)
    st = split_state(viewer, declarer, my_cards, dummy_cards, tricks)
    if st is None:
        return out
    fixed_d, fixed_p, free, need_d, played_d = st
    u = uniform_tables(fixed_d, free, need_d, played_d)
    for s in range(4):
        a, b = GROUP_OFF[s]
        out[a:b] = np.maximum(u["len"][s], BASE_FLOOR)
    a, b = GROUP_OFF[4]
    out[a:b] = np.maximum(u["hcp"], BASE_FLOOR)
    fs = set(free)
    fd = set(fixed_d)
    fp = set(fixed_p)
    pd = u["p_decl"]
    for i, c in enumerate(HON_CARDS):
        a, b = GROUP_OFF[5 + i]
        if c in fs and 0 < pd < 1:
            out[a], out[a + 1] = math.log(1 - pd), math.log(pd)
        elif c in fs:
            out[a], out[a + 1] = (0.0, BASE_FLOOR) if pd == 0 else (BASE_FLOOR, 0.0)
        elif c in fd:
            out[a], out[a + 1] = BASE_FLOOR, 0.0
        elif c in fp:
            out[a], out[a + 1] = 0.0, BASE_FLOOR
    return out


def ratio_terms(tab, uni, free, eps: float = 0.02, lo: float = -8.0, hi: float = 6.0,
                w_len: float = 1.0, w_hcp: float = 1.0, w_hon: float = 1.0):
    def mix(lp, lq):
        q = np.exp(lq)
        m = (1 - eps) * np.exp(lp) + eps * q
        with np.errstate(divide="ignore", invalid="ignore"):
            r = np.where(q > 0, np.log(np.maximum(m, 1e-300)) - lq, 0.0)
        return np.clip(r, lo, hi)
    Lr = w_len * mix(tab["len"], uni["len"])
    Hr = w_hcp * mix(tab["hcp"], uni["hcp"])
    pd = uni["p_decl"]
    hw = {}
    if w_hon and 0 < pd < 1:
        for c in free:
            if c in tab["hon"]:
                lp_p, lp_d = tab["hon"][c]
                rd = math.log((1 - eps) * math.exp(lp_d) + eps * pd) - math.log(pd)
                rp = math.log((1 - eps) * math.exp(lp_p) + eps * (1 - pd)) - math.log(1 - pd)
                hw[c] = w_hon * (min(hi, max(lo, rd)) - min(hi, max(lo, rp)))
    return Lr, Hr, hw
