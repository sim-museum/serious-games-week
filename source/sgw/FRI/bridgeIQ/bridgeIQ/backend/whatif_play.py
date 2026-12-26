# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from typing import Dict, List, Optional, Set, Tuple

from .models import BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability

BIQ = "biq"
DD = "dd"


def _trump(contract: Contract) -> Optional[Suit]:
    return None if contract.suit == Suit.NOTRUMP else contract.suit


def controlled_seats(contract: Contract, human_seats) -> Set[Seat]:
    seats = set(human_seats or {Seat.SOUTH})
    if contract is not None:
        decl = contract.declarer
        if decl in seats or decl.partner() in seats:
            seats |= {decl, decl.partner()}
    return seats


class WhatIfLine:

    def __init__(self, hands: Dict[Seat, Hand], contract: Contract, auction, record_tricks: List[Trick],
                 step: int, controlled: Set[Seat], board_number: int = 1, dealer: Optional[Seat] = None,
                 vulnerability: Optional[Vulnerability] = None, others: str = BIQ):
        if contract is None:
            raise ValueError("no contract")
        if any(not hands.get(s) or len(hands[s].cards) != 13 for s in Seat):
            raise ValueError("all four hands are needed")
        self.hands13 = {s: Hand(cards=list(hands[s].cards)) for s in Seat}
        self.contract = contract
        self.trump = _trump(contract)
        self.auction = list(auction or [])
        self.controlled = set(controlled)
        self.others = others
        self.board_number = board_number
        if dealer is None or vulnerability is None:
            d, v = BoardState._board_dealer_vuln(board_number or 1)
            dealer = d if dealer is None else dealer
            vulnerability = v if vulnerability is None else vulnerability
        self.dealer = dealer
        self.vulnerability = vulnerability
        self.tricks: List[Trick] = []
        self.played: List[Tuple[Seat, Card, str]] = []
        left = step
        for t in record_tricks:
            if left <= 0:
                break
            for c in t.cards:
                if left <= 0:
                    break
                self._add(c, "record")
                left -= 1
        self.start = len(self.played)
        self.start_dd = self.declarer_dd()

    def _leader(self) -> Seat:
        if not self.tricks:
            return self.contract.declarer.next()
        last = self.tricks[-1]
        if len(last.cards) < 4:
            return last.leader
        return last.winner

    def current_cards(self) -> List[Card]:
        if self.tricks and len(self.tricks[-1].cards) < 4:
            return list(self.tricks[-1].cards)
        return []

    def to_play(self) -> Optional[Seat]:
        if len(self.played) >= 52:
            return None
        if self.tricks and len(self.tricks[-1].cards) < 4:
            t = self.tricks[-1]
            return Seat((t.leader.value + len(t.cards)) % 4)
        return self._leader()

    def remaining(self, seat: Seat) -> List[Card]:
        gone = {(c.suit, c.rank) for s, c, _ in self.played if s == seat}
        return [c for c in self.hands13[seat].cards if (c.suit, c.rank) not in gone]

    def legal(self, seat: Optional[Seat] = None) -> List[Card]:
        seat = seat or self.to_play()
        if seat is None:
            return []
        cards = self.remaining(seat)
        cur = self.current_cards()
        if cur:
            follow = [c for c in cards if c.suit == cur[0].suit]
            if follow:
                return follow
        return cards

    def user_to_play(self) -> bool:
        s = self.to_play()
        return s is not None and s in self.controlled

    def _add(self, card: Card, who: str):
        seat = self.to_play()
        if not self.tricks or len(self.tricks[-1].cards) == 4:
            self.tricks.append(Trick(leader=self._leader()))
        self.tricks[-1].add_card(card, self.trump)
        self.played.append((seat, card, who))

    def play(self, card: Card, who: str = "you"):
        seat = self.to_play()
        if seat is None:
            raise ValueError("the hand is over")
        if not any(c.suit == card.suit and c.rank == card.rank for c in self.legal(seat)):
            raise ValueError(f"{card.to_str()} is not a legal card for {seat.to_char()}")
        self._add(card, who)

    def undo(self) -> bool:
        idx = max((i for i, (_, _, w) in enumerate(self.played) if w == "you" and i >= self.start),
                  default=None)
        if idx is None:
            return False
        keep = self.played[:idx]
        self._rebuild(keep)
        return True

    def _rebuild(self, keep):
        self.tricks, self.played = [], []
        for _s, c, w in keep:
            self._add(c, w)

    def board_for(self, seat: Seat) -> BoardState:
        done = [t for t in self.tricks if len(t.cards) == 4]
        hands = {s: Hand(cards=self.remaining(s)) for s in Seat}
        b = BoardState(board_number=self.board_number, dealer=self.dealer,
                       vulnerability=self.vulnerability, hands=hands, auction=list(self.auction),
                       contract=self.contract, tricks=done)
        if self.tricks and len(self.tricks[-1].cards) < 4:
            b.current_trick = self.tricks[-1]
        won = sum(1 for t in done if t.winner is not None
                  and t.winner.is_ns() == self.contract.declarer.is_ns())
        b.declarer_tricks, b.defense_tricks = won, len(done) - won
        return b

    def biq_card(self) -> Optional[Card]:
        seat = self.to_play()
        if seat is None:
            return None
        legal = self.legal(seat)
        if len(legal) == 1:
            return legal[0]
        try:
            from . import nopeek
            card = nopeek.decide(self.board_for(seat), seat, self.current_cards())
        except Exception:
            card = None
        if card is None or not any(c.suit == card.suit and c.rank == card.rank for c in legal):
            return self.dd_card()
        return card

    def dd(self) -> Optional[Tuple[Seat, Dict[Tuple[Suit, object], int]]]:
        from . import dd_cards
        if self.to_play() is None:
            return None
        tricks = list(self.tricks)
        if not tricks or len(tricks[-1].cards) == 4:
            tricks.append(Trick(leader=self._leader()))
        return dd_cards.card_tricks(self.hands13, tricks, len(self.played), self.contract.suit)

    def dd_card(self) -> Optional[Card]:
        got = self.dd()
        legal = self.legal()
        if not got:
            return legal[0] if legal else None
        _seat, tr = got
        top = max(tr.values())
        best = [c for c in legal if tr.get((c.suit, c.rank)) == top]
        if not best:
            return legal[0] if legal else None
        return min(best, key=lambda c: (c.rank.value * -1, c.suit.value))

    def next_other_card(self) -> Optional[Card]:
        return self.dd_card() if self.others == DD else self.biq_card()

    def tricks_won(self) -> Tuple[int, int]:
        dec = self.contract.declarer.is_ns()
        done = [t for t in self.tricks if len(t.cards) == 4 and t.winner is not None]
        d = sum(1 for t in done if t.winner.is_ns() == dec)
        return d, len(done) - d

    def declarer_dd(self) -> Optional[int]:
        got = self.dd()
        if not got:
            if self.to_play() is None:
                return self.tricks_won()[0]
            return None
        seat, tr = got
        best = max(tr.values())
        return best if seat.is_ns() == self.contract.declarer.is_ns() else 13 - best

    def finished(self) -> bool:
        return self.to_play() is None
