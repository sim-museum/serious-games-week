# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import math
import os
from pathlib import Path
from types import SimpleNamespace
from typing import Dict, List, Optional

from .models import Card, Seat, Suit

_HON = 3


def _f(env: str, default: str) -> float:
    try:
        return float(os.environ.get(env, default))
    except ValueError:
        return float(default)

CFG: dict = {
    "mode": os.environ.get("BIQ_READ_DISCARDS", "off").strip().lower() or "off",
    "alpha": _f("BIQ_READ_DISC_ALPHA", "1"),
}
W_HI = _f("BIQ_READ_DISC_W_HI", "0.12")
W_LO = _f("BIQ_READ_DISC_W_LO", "0.187")
SUIT_BH = _f("BIQ_READ_DISC_SUIT_BH", "4.07")
SUIT_BL = _f("BIQ_READ_DISC_SUIT_BL", "0.82")

FILE = Path(os.environ.get("BIQ_DISC_MODEL_FILE",
                           str(Path.home() / "bridge_data" / "learned_infer" / "s25" / "disc_model.npz")))
_MODEL = None
_TRIED = False

N_EXTRA = 5


def model() -> Optional[dict]:
    global _MODEL, _TRIED
    if not _TRIED:
        _TRIED = True
        try:
            import numpy as np
            if FILE.exists():
                z = np.load(FILE)
                _MODEL = {k[2:]: z[k] for k in z.files if k.startswith("w_")}
        except Exception:
            _MODEL = None
    return _MODEL


def reader_for(ptype: str, cfg: Optional[dict] = None) -> Optional[str]:
    mode = (cfg or CFG).get("mode", "off")
    if mode in ("", "off", "0"):
        return None
    if ptype == "biq" and mode in ("biq", "both"):
        return "biq"
    if ptype == "biq" and mode == "biqfit":
        m = model()
        return "model" if m and "biq" in m else None
    if ptype in ("refprog", "rival") and mode in ("model", "both"):
        m = model()
        if m and (ptype in m or "refprog" in m):
            return "model"
    return None


def partner_type(partner: Seat) -> str:
    try:
        from . import learned_infer
        return str(learned_infer.seat_types()[partner.value]).lower()
    except Exception:
        return "other"

def records(board, seat: Seat, declarer: Seat, trump: Optional[Suit], trick: List[Card]) -> List[dict]:
    partner = seat.partner()
    dummy = declarer.partner()
    t_i = None if trump is None else trump.value
    tl = [(t.leader, list(t.cards)) for t in board.tricks if t.cards and len(t.cards) == 4]
    cur_leader = Seat((seat.value - len(trick)) % 4)
    if trick:
        tl.append((cur_leader, list(trick)))
    pplay = {}
    for i, (ld, cs) in enumerate(tl):
        pos = (partner.value - ld.value) % 4
        if pos < len(cs):
            pplay[i] = cs[pos].code52()
    dummy_now = {c.code52() for c in board.hands[dummy].cards} if board.hands.get(dummy) else set()
    dummy_rem = set(dummy_now)
    for i, (ld, cs) in enumerate(tl):
        pos = (dummy.value - ld.value) % 4
        if pos < len(cs):
            dummy_rem.add(cs[pos].code52())
    opp = set()
    try:
        from . import native_lead
        for s_ in (declarer, dummy):
            opp |= {x.value for x in native_lead._bid_suits_by_seat(list(board.auction or []), board.dealer, s_)}
    except Exception:
        pass
    me_led = set()
    out = []
    for i, (ld, cs) in enumerate(tl):
        if cs and ld == seat:
            me_led.add(cs[0].suit.value)
        pos = (partner.value - ld.value) % 4
        dpos = (dummy.value - ld.value) % 4
        if 0 < pos < len(cs):
            c = cs[pos]
            led = cs[0].suit
            if c.suit != led and not (trump is not None and c.suit == trump):
                drem = set(dummy_rem)
                if dpos < pos:
                    drem.discard(cs[dpos].code52())
                out.append({"t": i, "card": c.code52(), "led": led.value, "trump": t_i,
                            "before": [x.code52() for x in cs[:pos]],
                            "after": [pplay[j] for j in pplay if j >= i],
                            "pub": {"pl_suits": set(me_led),
                                    "dummy_len": [sum(1 for x in drem if x // 13 == s) for s in range(4)],
                                    "opp_suits": set(opp)}})
        if dpos < len(cs):
            dummy_rem.discard(cs[dpos].code52())
    return out

def _cards(c52s):
    return [Card.from_code52(c) for c in c52s]


def emitter_rank(hand: List[int], card: int, trump: Optional[int]):
    s = card // 13
    sp = sorted((c for c in hand if c // 13 == s and c % 13 > _HON + 1), key=lambda c: c % 13)
    if len(sp) < 2 or card not in (sp[0], sp[-1]):
        return False, True, None
    from . import signals
    me = Seat.NORTH
    b = SimpleNamespace(hands={me: SimpleNamespace(cards=_cards(hand))})
    tr = None if trump is None else Suit(trump)
    pick = signals._discard_signal(_cards(sp), b, me, tr).code52()
    return True, pick == card, ("hi" if card == sp[0] else "lo")


def suit_logp(hand: List[int], card: int, led: int, trump: Optional[int]) -> float:
    s0 = card // 13
    cands = [s for s in range(4) if s != led and s != trump and any(c // 13 == s for c in hand)]
    if len(cands) <= 1 or s0 not in cands:
        return 0.0
    sc = {}
    for s in cands:
        cs = [c for c in hand if c // 13 == s]
        honless = not any(c % 13 <= _HON for c in cs)
        sc[s] = SUIT_BH * honless + SUIT_BL * len(cs)
    m = max(sc.values())
    lse = m + math.log(sum(math.exp(v - m) for v in sc.values()))
    return sc[s0] - lse


def biq_logw(rec: dict, hand: List[int]) -> float:
    lw = 0.0
    ap, ok, d = emitter_rank(hand, rec["card"], rec["trump"])
    if ap and not ok:
        lw += math.log(W_HI if d == "hi" else W_LO)
    if SUIT_BH or SUIT_BL:
        lw += suit_logp(hand, rec["card"], rec["led"], rec["trump"])
    return lw

def model_rows(hand: List[int], trick: List[int], trump: Optional[int], pub: dict):
    from . import decl_infer
    nt = trump is None
    rows = decl_infer.discard_feats(sorted(hand), trick, trump, nt, pub)
    by = {}
    for c in hand:
        by.setdefault(c // 13, []).append(c)
    info = {}
    for s, cs in by.items():
        sp = sorted((c for c in cs if c % 13 > _HON + 1), key=lambda c: c % 13)
        hon = any(c % 13 <= _HON for c in cs)
        emit = None
        if len(sp) >= 2:
            emit = emitter_rank(hand, sp[0], trump)
            emit = sp[0] if emit[1] else sp[-1]
        info[s] = (sp, hon, emit)
    out = []
    for c, r in rows:
        if trump is not None and c // 13 == trump:
            continue
        sp, hon, emit = info[c // 13]
        hi = len(sp) >= 2 and c == sp[0]
        lo = len(sp) >= 2 and c == sp[-1]
        ext = [float(hi and hon), float(lo and hon), float(hi and emit == c), float(lo and emit == c),
               float(not hon)]
        out.append((c, list(r) + ext))
    return out


def model_logp(w, hand: List[int], card: int, trick: List[int], trump: Optional[int], pub: dict) -> float:
    rows = model_rows(hand, trick, trump, pub)
    if len(rows) <= 1:
        return 0.0
    sc = [sum(wi * xi for wi, xi in zip(w, r) if xi) for _, r in rows]
    m = max(sc)
    lse = m + math.log(sum(math.exp(x - m) for x in sc))
    for (c, _), x in zip(rows, sc):
        if c == card:
            return x - lse
    return -30.0

def layout_logw(recs: List[dict], partner_remaining, reader: str, ptype: str, alpha: float) -> float:
    if not recs or not reader:
        return 0.0
    rem = set(partner_remaining)
    w = None
    if reader == "model":
        m = model() or {}
        w = m.get(ptype) if ptype == "biq" else m.get(ptype, m.get("refprog"))
        if w is None:
            return 0.0
    lw = 0.0
    for rec in recs:
        hand = sorted(rem | set(rec["after"]))
        if rec["card"] not in hand:
            continue
        if reader == "biq":
            lw += biq_logw(rec, hand)
        else:
            lw += model_logp(w, hand, rec["card"], rec["before"], rec["trump"], rec["pub"])
    return alpha * lw


def weights(recs: List[dict], partner_hands: List, reader: Optional[str], ptype: str,
            alpha: float) -> Optional[List[float]]:
    if not recs or not reader:
        return None
    lws = [layout_logw(recs, h, reader, ptype, alpha) for h in partner_hands]
    m = max(lws)
    return [math.exp(x - m) for x in lws]

def trust_weights(ptype: str):
    m = model() or {}
    return m.get("rival") if ptype == "rival" and "rival" in m else m.get("refprog")


def model_lp_entropy(w, hand: List[int], card: int, trick: List[int], trump: Optional[int], pub: dict):
    rows = model_rows(hand, trick, trump, pub)
    if len(rows) <= 1:
        return None
    sc = [sum(wi * xi for wi, xi in zip(w, r) if xi) for _, r in rows]
    m = max(sc)
    lse = m + math.log(sum(math.exp(x - m) for x in sc))
    lp = [x - lse for x in sc]
    ent = -sum(math.exp(x) * x for x in lp)
    for (c, _), x in zip(rows, lp):
        if c == card:
            return x, ent
    return None


def surprise(recs: List[dict], partner_remaining, w, k: float):
    rem = set(partner_remaining)
    tot, n = 0.0, 0
    for rec in recs:
        hand = sorted(rem | set(rec["after"]))
        if rec["card"] not in hand:
            continue
        r = model_lp_entropy(w, hand, rec["card"], rec["before"], rec["trump"], rec["pub"])
        if r is None:
            continue
        tot += -r[0] - r[1] - k
        n += 1
    return tot, n


def consistent_misses(recs: List[dict], partner_remaining) -> int:
    rem = set(partner_remaining)
    n = 0
    for rec in recs:
        hand = sorted(rem | set(rec["after"]))
        ap, ok, _ = emitter_rank(hand, rec["card"], rec["trump"])
        if ap and not ok:
            n += 1
    return n
