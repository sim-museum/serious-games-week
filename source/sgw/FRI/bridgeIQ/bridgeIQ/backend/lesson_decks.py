# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import random
import sys
from pathlib import Path
from typing import List, Optional, Tuple

from .local_paths import TOOLS as _TOOLS

_SYSTEM_PREFIXES = [
    (("p1c", "p2c", "p1d", "p2d"), ("Precision",)),
    (("acol_", "s2_", "wnt_", "benj"), ("Acol",)),
    (("two_one", "kokish", "f1nt"), ("TwoOverOne",)),
    (("drury",), ("TwoOverOne", "SAYC", "Precision")),
]


def _planner():
    if str(_TOOLS) not in sys.path:
        sys.path.insert(0, str(_TOOLS))
    import biq_planner
    return biq_planner


def _fits(family: str, system: Optional[str]) -> bool:
    if not system:
        return True
    for prefixes, systems in _SYSTEM_PREFIXES:
        if family.startswith(prefixes):
            return any(system.startswith(s) for s in systems)
    return True


def decks_for(system: Optional[str] = None) -> List[Tuple[str, str]]:
    fams = _planner().FAMILIES
    out = [(f, v[0]) for f, v in fams.items() if _fits(f, system)]
    return sorted(out, key=lambda x: x[1].lower())


def make_deck(family: str, n: int = 10, seed: Optional[int] = None):
    from .models import BoardState, Seat, Vulnerability
    pl = _planner()
    rng = random.Random(seed)
    vmap = {"None": Vulnerability.NONE, "NS": Vulnerability.NS, "EW": Vulnerability.EW,
            "Both": Vulnerability.BOTH}
    boards = []
    for i in range(n):
        d = pl.make_deal(rng, family)
        b = BoardState.from_pbn_deal(d["deal"], i + 1)
        b.dealer = Seat.from_char(d["dealer"])
        b.vulnerability = vmap.get(d["vul"], Vulnerability.NONE)
        boards.append(b)
    return boards
