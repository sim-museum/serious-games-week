# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Optional

from .models import Seat

_SIDES = {"NS": None, "EW": None}


def _resolve(s):
    if s is None or s == "":
        return None
    if isinstance(s, str):
        from .bidding_systems import get_system
        return get_system(s)
    return s


def set_sides(ns=None, ew=None) -> None:
    _SIDES["NS"] = _resolve(ns)
    _SIDES["EW"] = _resolve(ew)


def clear() -> None:
    set_sides(None, None)


def active() -> bool:
    return _SIDES["NS"] is not None or _SIDES["EW"] is not None


def side_of(seat: Seat) -> str:
    return "NS" if seat.is_ns() else "EW"


def for_seat(seat: Seat, default=None):
    s = _SIDES[side_of(seat)]
    return default if s is None else s


def opponents_of(seat: Seat, default=None):
    return for_seat(seat.next(), default)


def names() -> dict:
    return {k: (getattr(v, "name", None) if v is not None else None) for k, v in _SIDES.items()}


def same(a, b) -> bool:
    if a is b:
        return True
    na, nb_ = getattr(a, "name", a), getattr(b, "name", b)
    return na is not None and na == nb_


def side_names_from_prefs(prefs) -> dict:
    native = (getattr(prefs, "native_bidding_system", "") or "Precision90M") if prefs else "Precision90M"
    return {"NS": (getattr(prefs, "ns_bidding_system", "") or native) if prefs else native,
            "EW": (getattr(prefs, "ew_bidding_system", "") or native) if prefs else native}


def set_from_prefs(prefs) -> dict:
    n = side_names_from_prefs(prefs)
    if n["NS"] == n["EW"]:
        clear()
    else:
        set_sides(ns=n["NS"], ew=n["EW"])
    return n
