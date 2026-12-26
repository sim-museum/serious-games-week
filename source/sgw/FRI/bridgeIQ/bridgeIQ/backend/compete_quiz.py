# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import gzip
import json
import random
from pathlib import Path
from typing import List, Optional

from .local_paths import LIVE_RUNS, PACKS

DEFAULT_PACK = PACKS / "compete_pack.jsonl"
DD_CACHE = LIVE_RUNS / "dd_cache.json.gz"
SEATS = "NESW"
_SYM = {"S": "♠", "H": "♥", "D": "♦", "C": "♣", "N": "NT", "NT": "NT"}
_T = [20, 50, 90, 130, 170, 220, 270, 320, 370, 430, 500, 600, 750, 900, 1100, 1300,
      1500, 1750, 2000, 2250, 2500, 3000, 3500, 4000]


def _imp(d: int) -> int:
    return sum(abs(d) >= t for t in _T) * (1 if d > 0 else -1)


def _score(level: int, strain: str, dbl: int, decl: str, tricks: int, vul: str) -> int:
    from .bid_sim import duplicate_score
    from .models import Suit
    su = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS, "NT": Suit.NOTRUMP}[strain]
    ns = decl in "NS"
    v = vul == "Both" or (vul == "N/S" and ns) or (vul == "E/W" and not ns)
    s = duplicate_score(level, su, tricks, v, dbl)
    return s if ns else -s


def _bid(tok: str):
    t = tok.upper()
    if t in ("P", "PASS", "X", "XX"):
        return None
    return int(t[0]), ("NT" if t[1:] in ("N", "NT") else t[1:])


def make_pack(runs: List[str], out: Path = DEFAULT_PACK) -> int:
    tab = json.load(gzip.open(DD_CACHE, "rt")) if DD_CACHE.exists() else {}
    bc = LIVE_RUNS
    n = 0
    with open(out, "w") as f:
        for run in runs:
            p = Path(run) if Path(run).is_dir() else bc / run
            for line in open(p / "results.jsonl"):
                if not line.strip():
                    continue
                r = json.loads(line)
                c = (r.get("contract") or "").split()
                if len(c) < 2 or "X" not in c[0] or "XX" in c[0] or r["deal"] not in tab:
                    continue
                calls = r["auction"].split()
                d0 = SEATS.index(r["dealer"])
                seat_of = lambda i: SEATS[(d0 + i) % 4]
                decl_side = c[1] in "NS"
                bids = [(i, seat_of(i), _bid(t)) for i, t in enumerate(calls) if _bid(t)]
                ours = [b for b in bids if (b[1] in "NS") == decl_side]
                theirs = [b for b in bids if (b[1] in "NS") != decl_side]
                if not ours or not theirs:
                    continue
                last_i, bidder, (lv, st) = ours[-1]
                before = [b for b in theirs if b[0] < last_i]
                if not before or before[-1][0] < max((b[0] for b in ours[:-1]), default=-1):
                    continue
                _ti, tdecl_seat, (tlv, tst) = before[-1]
                tdecl = next(s for _i, s, b in theirs if b[1] == tst)
                ddt = tab[r["deal"]]
                ours_tr = ddt[c[1]][st]
                their_tr = ddt[tdecl][tst]
                between = [t.upper() for t in calls[_ti + 1:last_i]]
                tdbl = 2 if "XX" in between else (1 if "X" in between else 0)
                ours_ns = _score(lv, st, 1, c[1], ours_tr, r["vul"])
                theirs_ns = _score(tlv, tst, tdbl, tdecl, their_tr, r["vul"])
                sign = 1 if bidder in "NS" else -1
                hands = r["deal"][2:].split()
                first = SEATS.index(r["deal"][0])
                hand = hands[(SEATS.index(bidder) - first) % 4]
                f.write(json.dumps({
                    "seat": bidder, "hand": hand, "dealer": r["dealer"], "vul": r["vul"],
                    "auction": calls[:last_i], "bid": calls[last_i],
                    "ours": [lv, st, c[1], ours_tr], "theirs": [tlv, tst, tdecl, their_tr, tdbl],
                    "bid_score": sign * ours_ns, "pass_score": sign * theirs_ns,
                    "imp_bid_vs_pass": _imp(sign * (ours_ns - theirs_ns)), "deal": r["deal"]}) + "\n")
                n += 1
    return n


def load_pack(path: Optional[Path] = None, seed: Optional[int] = None) -> List[dict]:
    p = Path(path or DEFAULT_PACK)
    if not p.exists():
        return []
    rows = [json.loads(x) for x in open(p) if x.strip()]
    random.Random(seed).shuffle(rows)
    return rows


def contract_text(level: int, strain: str, decl: str, dbl: int = 0) -> str:
    x = {0: "", 1: " doubled", 2: " redoubled"}[int(dbl)]
    who = dict(N="North", E="East", S="South", W="West")[decl]
    return f"{level}{_SYM[strain]}{x} by {who}"


def hand_text(hand: str) -> str:
    return "  ".join(s + (h or "-") for s, h in zip("♠♥♦♣", hand.split(".")))


def auction_text(p: dict) -> str:
    return " ".join("Pass" if t.upper() in ("P", "PASS") else t.upper().replace("NT", "NT") for t in p["auction"])


def answer_text(p: dict, choice: str) -> str:
    lv, st, decl, tr = p["ours"]
    tlv, tst, tdecl, ttr = p["theirs"][:4]
    tdbl = p["theirs"][4] if len(p["theirs"]) > 4 else 0
    best = "bid" if p["bid_score"] > p["pass_score"] else ("pass" if p["pass_score"] > p["bid_score"] else "either")
    you = p["bid_score"] if choice == "bid" else p["pass_score"]
    other = p["pass_score"] if choice == "bid" else p["bid_score"]
    d = _imp(you - other)
    verdict = ("Right." if best in (choice, "either") else "Wrong.")
    return (f"{verdict} Double dummy: {contract_text(lv, st, decl, 1)} takes {tr} tricks "
            f"({p['bid_score']:+d} for your side); defending {contract_text(tlv, tst, tdecl, tdbl)} it takes "
            f"{ttr} ({p['pass_score']:+d}). Your choice scores {d:+d} IMP against the other.")
