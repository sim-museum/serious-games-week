# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
import os
from typing import Callable, List, Optional, Tuple

from . import signal_read

_WARN_AT = 3.0
_DISABLE_AT = 5.0

_RANKS = "AKQJT98765432"
_SUIT_SYM = {0: "♠", 1: "♥", 2: "♦", 3: "♣"}


def _card(c52: int) -> str:
    return _SUIT_SYM[c52 // 13] + _RANKS[c52 % 13]


class SignalTrust:
    def __init__(self, on_message: Optional[Callable[[str], None]] = None):
        self.pressure = 0.0
        self.disabled = False
        self.on_message = on_message
        self.total_mis = 0
        self.hands = 0
        self.last_mis: List[dict] = []

    def reset(self):
        self.pressure = 0.0
        self.disabled = False
        self.total_mis = 0
        self.hands = 0

    def reading_active(self) -> bool:
        return not self.disabled

    def status_flag(self) -> Optional[str]:
        return "⛔ Not reading partner signals (unreliable carding)" \
            if self.disabled else None

    def review_hand(self, records: List[dict],
                    partner_actual_remaining: set) -> Tuple[str, List[str]]:
        self.hands += 1
        mis = signal_read.mis_signals(records, partner_actual_remaining)
        self.last_mis = list(mis)
        msgs: List[str] = []
        if mis:
            self.total_mis += len(mis)
            self.pressure += len(mis)
        elif records:
            self.pressure = max(0.0, self.pressure - 1.0)

        was_disabled = self.disabled
        if self.pressure >= _DISABLE_AT:
            self.disabled = True
        elif self.disabled and self.pressure == 0.0:
            self.disabled = False
            msgs.append("✅ Your signals look reliable again — biq will read "
                        "them once more.")

        if mis:
            detail = "; ".join(
                f"trick {m['trick'] + 1} you played {_card(m['played52'])}, "
                f"standard is {_card(m['expected52'])}" for m in mis[:3])
            if self.disabled and not was_disabled:
                level = "DISABLED"
                msgs.append(f"⛔ Signals off: too many mis-signals "
                            f"({self.total_mis}). biq will stop reading your "
                            f"carding until it's reliable. Latest — {detail}.")
            elif self.pressure >= _WARN_AT:
                level = "WARN"
                msgs.append(f"⚠ Watch your signals — {detail}. If this keeps "
                            f"up biq will stop trusting them.")
            else:
                level = "COMPLAIN"
                msgs.append(f"Note: {detail}. (Standard attitude/count signals.)")
        else:
            level = "DISABLED" if self.disabled else "TRUSTING"

        for m in msgs:
            if self.on_message:
                self.on_message(m)
        return level, msgs

_TRUST = SignalTrust()


def reset(on_message: Optional[Callable[[str], None]] = None):
    _TRUST.on_message = on_message
    _TRUST.reset()
    _DISC.update(pressure=0.0, disabled=False, total=0, hands=0)
    _DISC_BY.clear()

_DISC: dict = {"pressure": 0.0, "disabled": False, "total": 0, "hands": 0}


def review_discards(records, partner_actual_remaining) -> int:
    from . import disc_read
    _DISC["hands"] += 1
    miss = disc_read.consistent_misses(records, partner_actual_remaining) if records else 0
    if miss:
        _DISC["total"] += miss
        _DISC["pressure"] += miss
    elif records:
        _DISC["pressure"] = max(0.0, _DISC["pressure"] - 1.0)
    if _DISC["pressure"] >= _DISABLE_AT:
        _DISC["disabled"] = True
    elif _DISC["disabled"] and _DISC["pressure"] == 0.0:
        _DISC["disabled"] = False
    return miss

def _ff(env: str, default: float) -> float:
    try:
        return float(os.environ.get(env, default))
    except ValueError:
        return default


DISC_TRUST: dict = {"mode": (os.environ.get("BIQ_DISC_TRUST", "auto").strip().lower() or "auto"),
                    "k": _ff("BIQ_DISC_TRUST_K", 0.3), "h": _ff("BIQ_DISC_TRUST_H", 6.0)}
_DISC_BY: dict = {}


def trust_method(ptype: Optional[str]) -> str:
    mode = DISC_TRUST.get("mode", "auto")
    if mode == "model":
        return "model"
    if mode == "auto" and ptype in ("refprog", "rival"):
        return "model"
    return "emitter"


def _key(partner, ptype):
    return (int(getattr(partner, "value", partner)), str(ptype))


def discard_reading_active(partner=None, ptype: Optional[str] = None) -> bool:
    if partner is None or DISC_TRUST.get("mode") == "emitter":
        return not _DISC["disabled"]
    st = _DISC_BY.get(_key(partner, ptype))
    if not st:
        return True
    if trust_method(ptype) == "model":
        return st.get("C", 0.0) < DISC_TRUST["h"]
    return not st.get("disabled", False)


def review_partner_discards(records, partner_actual_remaining, partner, ptype: str):
    if DISC_TRUST.get("mode") == "emitter":
        return review_discards(records, partner_actual_remaining)
    from . import disc_read
    st = _DISC_BY.setdefault(_key(partner, ptype), {"pressure": 0.0, "disabled": False, "total": 0,
                                                    "hands": 0, "C": 0.0, "n": 0})
    st["hands"] += 1
    if trust_method(ptype) == "emitter":
        miss = disc_read.consistent_misses(records, partner_actual_remaining) if records else 0
        if miss:
            st["total"] += miss
            st["pressure"] += miss
        elif records:
            st["pressure"] = max(0.0, st["pressure"] - 1.0)
        if st["pressure"] >= _DISABLE_AT:
            st["disabled"] = True
        elif st["disabled"] and st["pressure"] == 0.0:
            st["disabled"] = False
        return miss
    w = disc_read.trust_weights(ptype)
    if w is None or not records:
        return 0.0
    x, n = disc_read.surprise(records, partner_actual_remaining, w, DISC_TRUST["k"])
    st["C"] = max(0.0, st["C"] + x)
    st["n"] += n
    return x


def review_board(board, seat, declarer, trump, measure: bool = False) -> Optional[str]:
    from . import disc_read
    if disc_read.CFG.get("mode", "off") in ("", "off", "0") and not measure:
        return None
    partner = seat.partner()
    ptype = disc_read.partner_type(partner)
    if ptype not in ("biq", "refprog", "rival"):
        return None
    if DISC_TRUST.get("mode") != "emitter" and not measure and disc_read.reader_for(ptype) is None:
        return None
    recs = disc_read.records(board, seat, declarer, trump, [])
    r = review_partner_discards(recs, set(), partner, ptype)
    on = discard_reading_active(partner, ptype)
    return (f"discards of {partner.name.lower()} ({ptype}, {trust_method(ptype)} trust): {len(recs)} "
            f"reviewed, step {r:+.2f}, reading {'on' if on else 'OFF'}")


def reading_active() -> bool:
    return _TRUST.reading_active()


def status_flag() -> Optional[str]:
    return _TRUST.status_flag()


def review_hand(records, partner_actual_remaining):
    return _TRUST.review_hand(records, partner_actual_remaining)


def last_mis_signals() -> List[dict]:
    return list(_TRUST.last_mis)
