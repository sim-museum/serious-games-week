# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import json
import random
from pathlib import Path
from typing import Dict, List, Optional

from .models import Card, Hand, Rank, Seat, Suit, Trick

from .local_paths import PACKS

DEFAULT_PACK = PACKS / "defence_pack.jsonl"
_RK = "AKQJT98765432"
_S = {"N": Seat.NORTH, "E": Seat.EAST, "S": Seat.SOUTH, "W": Seat.WEST}
_SU = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS}
_STRAIN = {"s": Suit.SPADES, "h": Suit.HEARTS, "d": Suit.DIAMONDS, "c": Suit.CLUBS, "nt": Suit.NOTRUMP}
_SYM = {Suit.SPADES: "♠", Suit.HEARTS: "♥", Suit.DIAMONDS: "♦", Suit.CLUBS: "♣"}


def _card(name: str) -> Card:
    return Card(_SU[name[0]], Rank(_RK.index(name[1])))


def card_text(c: Card) -> str:
    return f"{_SYM[c.suit]}{_RK[c.rank.value]}"


def load_pack(path: Optional[Path] = None) -> List[dict]:
    p = Path(path or DEFAULT_PACK)
    if not p.exists():
        return []
    return [json.loads(x) for x in open(p) if x.strip()]


def make_pack(positions_path: Path, out: Path, n: int = 300, seed: int = 1104) -> int:
    rows = [json.loads(x) for x in open(positions_path) if x.strip()]
    rows = [r for r in rows if r.get("loss", 0) > 0 and (r["tricks"] or r["trick"])]
    random.Random(seed).shuffle(rows)
    rows = rows[:n]
    with open(out, "w") as f:
        for r in rows:
            f.write(json.dumps(r) + "\n")
    return len(rows)


class Position:

    def __init__(self, p: dict):
        self.p = p
        level, strain, decl, dbl = p["contract"]
        self.level, self.strain, self.declarer = level, _STRAIN[strain], _S[decl]
        self.doubled = dbl
        self.trump = None if self.strain == Suit.NOTRUMP else self.strain
        self.seat = _S[p["seat"]]
        self.dummy = self.declarer.partner()
        self.hands: Dict[Seat, Hand] = {}
        for ch, hs in p["hands"].items():
            cards = [Card(su, Rank(_RK.index(r))) for su, part in zip(
                (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS), hs.split(".")) for r in part if r in _RK]
            self.hands[_S[ch]] = Hand(cards=cards)
        self.tricks: List[Trick] = []
        for leader, names in p["tricks"]:
            t = Trick(leader=_S[leader])
            for nm in names:
                t.add_card(_card(nm), self.trump)
            self.tricks.append(t)
        cur = Trick(leader=_S[p["leader"]])
        for nm in p["trick"]:
            cur.add_card(_card(nm), self.trump)
        self.tricks.append(cur)
        self.step = 4 * len(p["tricks"]) + len(p["trick"])
        self.played = _card(p["played"])

    def remaining(self, seat: Seat) -> List[Card]:
        used = {(c.suit, c.rank) for t in self.tricks for i, c in enumerate(t.cards)
                if Seat((t.leader.value + i) % 4) == seat}
        return sorted((c for c in self.hands[seat].cards if (c.suit, c.rank) not in used),
                      key=lambda c: (c.suit.value, c.rank.value))

    def legal(self) -> List[Card]:
        mine = self.remaining(self.seat)
        cur = self.tricks[-1].cards
        if cur:
            follow = [c for c in mine if c.suit == cur[0].suit]
            if follow:
                return follow
        return mine

    def hand_text(self, seat: Seat) -> str:
        cards = self.remaining(seat)
        return "  ".join(_SYM[su] + ("".join(_RK[c.rank.value] for c in cards if c.suit == su) or "-")
                         for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS))

    def contract_text(self) -> str:
        st = "NT" if self.strain == Suit.NOTRUMP else _SYM[self.strain]
        x = {0: "", 1: " doubled", 2: " redoubled"}.get(self.doubled, "") if isinstance(self.doubled, int) \
            else {"": "", "x": " doubled", "xx": " redoubled"}.get(self.doubled, "")
        return f"{self.level}{st}{x} by {self.declarer.name.title()}"

    def auction_text(self) -> str:
        return " ".join(c.rstrip("~").upper().replace("P", "Pass") for c in self.p.get("calls", []))

    def play_text(self) -> List[str]:
        out = []
        for k, t in enumerate(self.tricks, 1):
            if not t.cards:
                continue
            cards = ", ".join(f"{Seat((t.leader.value + i) % 4).name[0]} {card_text(c)}"
                              for i, c in enumerate(t.cards))
            out.append(f"Trick {k}: {cards}")
        return out

    def dummy_visible(self) -> bool:
        return self.step >= 1

    def declarer_tricks_so_far(self) -> int:
        return sum(1 for t in self.tricks if len(t.cards) == 4 and t.winner is not None
                   and t.winner.is_ns() == self.declarer.is_ns())

    def evaluate(self, card: Card) -> dict:
        from . import dd_cards
        got = dd_cards.card_tricks(self.hands, self.tricks, self.step, self.strain)
        if not got:
            return {}
        _seat, tr = got
        vals = {card_text(Card(s, r)): v for (s, r), v in tr.items()}
        best = max(tr.values())
        best_cards = sorted((Card(s, r) for (s, r), v in tr.items() if v == best),
                            key=lambda c: (c.suit.value, c.rank.value))
        yours = tr.get((card.suit, card.rank))
        line = ""
        try:
            line = dd_cards.line_text(dd_cards.dd_line(self.hands, self.tricks, self.step, self.trump,
                                                       best_cards[0]))
        except Exception:
            pass
        return {"values": vals, "yours": yours, "best": best,
                "best_cards": [card_text(c) for c in best_cards],
                "lost": (best - yours) if yours is not None else None, "line": line,
                "played_live": card_text(self.played)}
