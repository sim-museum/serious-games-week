# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
from typing import Dict, List, Optional

_ORDER = "NESW"
_RK = "AKQJT98765432"
SU = "SHDC"


def nxt(s: str, k: int = 1) -> str:
    return _ORDER[(_ORDER.index(s) + k) % 4]


def _winner(leader: str, cards: List[str], trump: Optional[str]) -> str:
    best = 0
    for k in range(1, len(cards)):
        a, b = cards[k], cards[best]
        if a[0] == b[0]:
            if _RK.index(a[1]) < _RK.index(b[1]):
                best = k
        elif trump is not None and a[0] == trump:
            best = k
    return nxt(leader, best)


def suit_of(cs, su):
    return [c for c in cs if c[0] == su]


def make_view(me: str, decl: str, level: int, trump: Optional[str], mine: List[str],
              dummy_cards: List[str], tricks: List[tuple]) -> dict:
    plays = []
    for t, (ld, cs) in enumerate(tricks):
        for k, c in enumerate(cs):
            plays.append((t, k, nxt(ld, k), c, cs[0][0]))
    shown_out = {s: set() for s in _ORDER}
    for _t, _k, s, c, led in plays:
        if c[0] != led:
            shown_out[s].add(led)
    def_tricks = 0
    for ld, cs in tricks:
        w = _winner(ld, cs, trump)
        if (w in "NS") != (decl in "NS"):
            def_tricks += 1
    dummy = nxt(decl, 2)
    return dict(level=level, trump=trump, decl=decl, dummy=dummy, me=me, partner=nxt(me, 2),
                mine=list(mine), dummy_cards=list(dummy_cards), tricks=list(tricks), plays=plays,
                played={c for _t, _k, _s, c, _l in plays}, shown_out=shown_out,
                def_tricks=def_tricks, need=14 - (level + 6) - def_tricks, tno=len(tricks) + 1)


def view_from_board(b, seat, declarer, trump_suit) -> Optional[dict]:
    if not b.tricks or b.contract is None:
        return None

    def s(c):
        return SU[c.suit.value] + _RK[c.rank.value]
    tricks = [(t.leader.name[0], [s(c) for c in t.cards]) for t in b.tricks if len(t.cards) == 4]
    dummy = declarer.partner()
    trump = None if trump_suit is None else SU[trump_suit.value]
    return make_view(seat.name[0], declarer.name[0], b.contract.level, trump,
                     [s(c) for c in b.hands[seat].cards],
                     [s(c) for c in b.hands[dummy].cards] if dummy in b.hands else [], tricks)


def is_master(v: dict, card: str) -> bool:
    mine = set(v["mine"])
    for r in _RK:
        c = card[0] + r
        if c == card:
            return True
        if c not in v["played"] and c not in mine:
            return False
    return True


def sure_winners(v: dict) -> int:
    n = 0
    trump = v["trump"]
    dtr = bool(trump and suit_of(v["dummy_cards"], trump))
    for su in SU:
        mine = suit_of(v["mine"], su)
        if not mine:
            continue
        k = 0
        for r in _RK:
            c = su + r
            if c in v["played"]:
                continue
            if c in mine:
                k += 1
            else:
                break
        if trump and su != trump:
            if dtr:
                k = min(k, len(suit_of(v["dummy_cards"], su)))
            if su in v["shown_out"][v["decl"]]:
                k = 0
        n += k
    return n


def situation(v: dict) -> dict:
    me, partner, decl, dummy = v["me"], v["partner"], v["decl"], v["dummy"]
    last_ld, last_cs = v["tricks"][-1]
    prev_by = {me: "me", partner: "pd", decl: "decl", dummy: "dummy"}[last_ld]
    prev_suit = last_cs[0][0]
    op_ld, op_cs = v["tricks"][0]
    sw = sure_winners(v)
    same = suit_of(v["mine"], prev_suit)
    same_top = min(same, key=lambda c: _RK.index(c[1])) if same else None
    dsame = suit_of(v["dummy_cards"], prev_suit)
    trump = v["trump"]
    led_by = {}
    for _t, k, s, c, _l in v["plays"]:
        if k == 0:
            led_by.setdefault(c[0], set()).add(s)
    return dict(nt=trump is None, seatrel="LHO" if me == nxt(decl) else "RHO", prev_by=prev_by,
                prev_suit=prev_suit, op_by="me" if op_ld == me else "pd", op_suit=op_cs[0][0],
                tno=v["tno"], need=v["need"], sure=sw, cashout=sw >= v["need"] > 0,
                have_same=bool(same), same_len=len(same),
                same_master=bool(same_top and is_master(v, same_top)),
                dummy_same=len(dsame),
                decl_out_same=prev_suit in v["shown_out"][decl],
                dummy_trumps=bool(trump and suit_of(v["dummy_cards"], trump)),
                my_trumps=len(suit_of(v["mine"], trump)) if trump else 0,
                led_by=led_by)


def card_kind(v: dict, sit: dict, card: str) -> dict:
    me, partner, decl, dummy, trump = v["me"], v["partner"], v["decl"], v["dummy"], v["trump"]
    su = card[0]
    led_by = sit["led_by"]
    if trump and su == trump:
        sk = "trump"
    elif trump and not suit_of(v["dummy_cards"], su) and su in v["shown_out"][decl] \
            and suit_of(v["dummy_cards"], trump):
        sk = "ruffsluff"
    elif su == sit["prev_suit"]:
        sk = "same"
    elif partner in led_by.get(su, ()):
        sk = "pdsuit"
    elif me in led_by.get(su, ()):
        sk = "mysuit"
    elif led_by.get(su):
        sk = "theirsuit"
    else:
        sk = "new"
    mine = sorted(suit_of(v["mine"], su), key=lambda c: _RK.index(c[1]))
    i = mine.index(card) if card in mine else 0
    lvl = "only" if len(mine) == 1 else ("top" if i == 0 else ("low" if i == len(mine) - 1 else "mid"))
    dm = suit_of(v["dummy_cards"], su)
    dlen = "dv" if not dm else ("ds" if len(dm) <= 2 else ("dm" if len(dm) == 3 else "dl"))
    return dict(suit=sk, lvl=lvl, win=is_master(v, card), dlen=dlen,
                dhon=any(c[1] in "AKQ" for c in dm))

RULES: List[dict] = []
LAST: Dict = {}


def _on(name: str) -> bool:
    return os.environ.get(f"BIQ_DEF_ONLEAD_{name}", RULE_DEFAULTS.get(name, "0")) == "1"


RULE_DEFAULTS: Dict[str, str] = {}


def choose(b, seat, declarer, trump_suit, avg: Dict[int, float], current: int) -> Optional[int]:
    LAST.clear()
    if not RULES:
        return None
    v = view_from_board(b, seat, declarer, trump_suit)
    if v is None:
        return None
    sit = situation(v)

    def nm(c52):
        return SU[c52 // 13] + _RK[c52 % 13]
    for rule in RULES:
        if not rule["match"](sit):
            continue
        kinds = {c: card_kind(v, sit, nm(c)) for c in avg}
        if rule["kind"](kinds[current]):
            LAST.update(rule=rule["name"], fired=False, why="already that kind")
            return None
        cands = [c for c in avg if rule["kind"](kinds[c])]
        if not cands:
            continue
        best = max(avg.values())
        pick = max(cands, key=lambda c: (avg[c], rule.get("order", _low_first)(c)))
        gap = best - avg[pick]
        LAST.update(rule=rule["name"], cand=nm(pick), gap=round(gap, 4),
                    on=_on(rule["name"]), fired=False)
        if gap > rule["margin"] + 1e-9:
            LAST["why"] = "margin"
            return None
        if not _on(rule["name"]):
            LAST["why"] = "switch off"
            return None
        LAST["fired"] = True
        return pick
    return None


def _low_first(c52: int) -> int:
    return c52 % 13

RULES.append(dict(name="NOCONT_DUMMY_NT",
                  match=lambda s: s["nt"] and s["prev_by"] == "dummy" and s["have_same"],
                  kind=lambda k: k["suit"] != "same",
                  margin=0.2))
