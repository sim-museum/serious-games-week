# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
from typing import Dict, List, Optional, Tuple

RK = "AKQJT98765432"
ORDER = "NESW"


def nxt(s: str, k: int = 1) -> str:
    return ORDER[(ORDER.index(s) + k) % 4]


def rk(c: str) -> int:
    return RK.index(c[1])


def winner_idx(trick: List[str], trump: Optional[str]) -> int:
    b = 0
    for i in range(1, len(trick)):
        a, w = trick[i], trick[b]
        if a[0] == w[0]:
            if rk(a) < rk(w):
                b = i
        elif trump and a[0] == trump:
            b = i
    return b


def beats(c: str, w: str, trump: Optional[str]) -> bool:
    if c[0] == w[0]:
        return rk(c) < rk(w)
    return bool(trump) and c[0] == trump and w[0] != trump


def classes(cards: List[str], suit: str, mine_all: set, gone: set, cur: set) -> List[List[str]]:
    cs = sorted([c for c in cards if c[0] == suit], key=rk)
    out: List[List[str]] = []
    for c in cs:
        if out:
            prev = out[-1][-1]
            between = [suit + RK[r] for r in range(rk(prev) + 1, rk(c))]
            if all((x in gone and x not in cur) or x in mine_all for x in between):
                out[-1].append(c)
                continue
        out.append([c])
    return out


def analyse_core(me: str, decl: str, trump: Optional[str], leader: str, trick: List[str],
                 tricks: List[Tuple[str, List[str]]], mine: List[str], dum: List[str]):
    dummy = nxt(decl, 2)
    partner = nxt(me, 2)
    pos = len(trick)
    led = trick[0][0]
    gone = set(n for _, cs in tricks for n in cs)
    cur = set(trick)
    legal = [c for c in mine if c[0] == led] or list(mine)
    wi = winner_idx(trick, trump)
    wcard = trick[wi]
    wseat = nxt(leader, wi)
    seats_played = [nxt(leader, k) for k in range(pos)]
    dummy_before = dummy in seats_played
    lrole = "partner" if leader == partner else ("dummy" if leader == dummy else "decl")
    follow = any(c[0] == led for c in mine)
    has_trump = trump is not None and any(c[0] == trump for c in mine)
    if follow:
        dtype = {1: "2nd", 2: "3rd", 3: "4th"}[pos]
    elif has_trump and led != trump:
        dtype = "ruffdisc"
    else:
        dtype = "disc"
    tno = len(tricks) + 1
    f = {"type": dtype, "strain": "NT" if trump is None else "suit", "pos": pos, "lrole": lrole,
         "pw": wseat == partner, "t1": tno == 1, "tno": tno, "dummy_before": dummy_before,
         "trump_led": trump is not None and led == trump,
         "hon_led": rk(trick[0]) <= 4 and leader != partner}
    psuits, dsuits = set(), set()
    for ldr, cs in tricks:
        if ldr == partner:
            psuits.add(cs[0][0])
        elif ldr in (decl, dummy):
            dsuits.add(cs[0][0])
    if leader == partner:
        psuits.add(led)
    elif leader in (decl, dummy):
        dsuits.add(led)
    kinds: Dict[str, str] = {}
    if follow:
        cl = classes(legal, led, set(mine), gone | cur, cur)
        beat = [i for i, g in enumerate(cl) if beats(g[0], wcard, trump)]
        cheapest = max(beat) if beat else None
        lowest = len(cl) - 1
        for i, g in enumerate(cl):
            if i in beat:
                k = "beat_cheap" if i == cheapest else "beat_high"
            else:
                k = "duck_low" if i == lowest else "duck_high"
            for c in g:
                kinds[c] = k
        f["dummy_after"] = (not dummy_before) and dummy != me and pos < 3
        dl = [c for c in dum if c[0] == led]
        f["dummy_can_top"] = bool(f["dummy_after"] and dl and cl and rk(min(dl, key=rk)) < rk(cl[0][0]))
        f["n_classes"] = len(cl)
        f["my_len"] = len([c for c in mine if c[0] == led])
    else:
        mylen = {s: sum(1 for c in mine if c[0] == s) for s in "SHDC"}
        dlen = {s: sum(1 for c in dum if c[0] == s) for s in "SHDC"}

        def dcat(s):
            if s in psuits:
                return "P"
            if dlen[s] >= 2 and mylen[s] == dlen[s]:
                return "brk"
            hs = [rk(c) for c in mine if c[0] == s and rk(c) <= 3]
            if hs and mylen[s] - 1 <= min(hs):
                return "ung"
            if s in dsuits:
                return "D"
            return "free"
        if dtype == "ruffdisc":
            tcl = classes(legal, trump, set(mine), gone | cur, cur)
            beat = [i for i, g in enumerate(tcl) if beats(g[0], wcard, trump)]
            cheapest = max(beat) if beat else None
            for i, g in enumerate(tcl):
                k = ("ruff" if i == cheapest else "ruff_high") if i in beat else "underruff"
                for c in g:
                    kinds[c] = k
        for c in legal:
            if c not in kinds:
                kinds[c] = "disc:" + dcat(c[0])
        f["dummy_after"] = (not dummy_before) and dummy != me
    f["avail"] = tuple(sorted(set(kinds.values())))
    f["mine"] = tuple(mine)
    f["psuits"] = tuple(sorted(psuits))
    return f, kinds


def keys(f) -> List[str]:
    t, st = f["type"], f["strain"]
    k1 = f"{t}|{st}"
    if t in ("2nd", "3rd", "4th"):
        k2 = f"{k1}|lead:{f['lrole']}|pw:{int(f['pw'])}|honled:{int(f['hon_led'])}|tl:{int(f['trump_led'])}"
        k3 = (f"{k2}|t1:{int(f['t1'])}|dafter:{int(f['dummy_after'])}|dtop:{int(f['dummy_can_top'])}"
              f"|avail:{','.join(f['avail'])}")
    else:
        k2 = f"{k1}|dafter:{int(f['dummy_after'])}|avail:{','.join(f['avail'])}"
        k3 = f"{k2}|t:{'early' if f['tno'] <= 6 else 'late'}"
    return [k1, k2, k3]


def _name(c) -> str:
    return "SHDC"[c.suit.value] + RK[c.rank.value]


def analyse_board(b, seat, trick):
    from .models import Suit
    decl = ORDER[b.contract.declarer.value]
    trump = None if b.contract.suit == Suit.NOTRUMP else "SHDC"[b.contract.suit.value]
    me = ORDER[seat.value]
    leader = ORDER[(seat.value - len(trick)) % 4]
    tricks = [(ORDER[t.leader.value], [_name(c) for c in t.cards]) for t in b.tricks]
    mine = [_name(c) for c in b.hands[seat].cards]
    dseat = b.contract.declarer.partner()
    dum = [_name(c) for c in b.hands[dseat].cards] if dseat in b.hands and dseat != seat else []
    return analyse_core(me, decl, trump, leader, [_name(c) for c in trick], tricks, mine, dum)

_EPS = 1e-9


def _cheap_order(c: str, avg, kinds) -> tuple:
    return (avg[c], kinds.get(c) in ("beat_cheap", "ruff"), rk(c))


def _beats_now(k: str) -> bool:
    return k.startswith("beat") or k in ("ruff", "ruff_high")


def _tie_beat(f, kinds, avg, pick) -> Optional[str]:
    if _beats_now(kinds.get(pick, "")):
        return None
    best = max(avg.values())
    cands = [c for c, v in avg.items() if _beats_now(kinds.get(c, "")) and v >= best - _EPS]
    if not cands:
        return None
    return max(cands, key=lambda c: _cheap_order(c, avg, kinds))


def third_tie(f, kinds, avg, pick) -> Optional[str]:
    if f["type"] == "3rd" or (f["type"] == "ruffdisc" and f["pos"] == 2 and f["lrole"] == "partner"
                              and not f["pw"]):
        return _tie_beat(f, kinds, avg, pick)
    return None


def fourth_tie(f, kinds, avg, pick) -> Optional[str]:
    if f["type"] == "4th" and not f["pw"]:
        return _tie_beat(f, kinds, avg, pick)
    return None

_KEEP_PSUIT_MARGIN = float(os.environ.get("BIQ_DEF_F_DISC_MARGIN", "0.15"))


def keep_psuit(f, kinds, avg, pick) -> Optional[str]:
    if f["type"] not in ("disc", "ruffdisc") or kinds.get(pick) != "disc:P":
        return None
    if any(c[0] == pick[0] and rk(c) <= 3 for c in f["mine"]):
        return None
    best = max(avg.values())
    cands = [c for c, v in avg.items() if kinds.get(c, "").startswith("disc:") and kinds[c] != "disc:P"
             and v >= best - _KEEP_PSUIT_MARGIN - _EPS]
    if not cands:
        return None
    return max(cands, key=lambda c: (avg[c], rk(c)))


def parity_suit(f, kinds, avg, pick) -> Optional[str]:
    if f["type"] != "disc" or f["strain"] != "suit" or f["dummy_after"]:
        return None
    if set(f["avail"]) != {"disc:P", "disc:brk"} or kinds.get(pick) != "disc:brk":
        return None
    best = max(avg.values())
    cands = [c for c, v in avg.items() if kinds.get(c) == "disc:P" and v >= best - _KEEP_PSUIT_MARGIN - _EPS]
    if not cands:
        return None
    return max(cands, key=lambda c: (avg[c], rk(c)))

RULES: Dict[str, tuple] = {
    "third_tie": ("BIQ_DEF_F_THIRD_TIE", third_tie, "1"),
    "fourth_tie": ("BIQ_DEF_F_FOURTH_TIE", fourth_tie, "1"),
    "keep_psuit": ("BIQ_DEF_F_KEEP_PSUIT", keep_psuit, "0"),
    "parity_suit": ("BIQ_DEF_F_PARITY_SUIT", parity_suit, "0"),
}
ENABLED: Dict[str, bool] = {n: os.environ.get(e, d) == "1" for n, (e, _, d) in RULES.items()}
SHADOW: set = set()


def any_on() -> bool:
    return any(ENABLED.values())


def apply_rules(f, kinds, avg_names: Dict[str, float], pick_name: str, names=None):
    for name, (_, fn, _d) in RULES.items():
        if names is None and not ENABLED.get(name):
            continue
        if names is not None and name not in names:
            continue
        c = fn(f, kinds, avg_names, pick_name)
        if c is not None and c != pick_name and c in kinds:
            return c, name
    return None


def rule_pick(b, seat, trick, avg: Dict[int, float], pick, only: Optional[str] = None):
    from .models import Card
    try:
        f, kinds = analyse_board(b, seat, trick)
    except Exception:
        return None
    avg_n = {_name(Card.from_code52(c)): v for c, v in avg.items()}
    r = apply_rules(f, kinds, avg_n, _name(pick), names=None if only is None else {only})
    if r is None:
        return None
    c, name = r
    return "SHDC".index(c[0]) * 13 + RK.index(c[1]), name
