# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import re
from dataclasses import dataclass
from typing import List, Optional, Tuple

from .models import (
    Bid, Card, Contract, Hand, Rank, Seat, Suit, Vulnerability,
)

_RANK_TOKEN = {
    Rank.ACE: "A", Rank.KING: "K", Rank.QUEEN: "Q", Rank.JACK: "J",
    Rank.TEN: "T", Rank.NINE: "9", Rank.EIGHT: "8", Rank.SEVEN: "7",
    Rank.SIX: "6", Rank.FIVE: "5", Rank.FOUR: "4", Rank.THREE: "3",
    Rank.TWO: "2",
}
_RANK_ORDER = (
    Rank.ACE, Rank.KING, Rank.QUEEN, Rank.JACK, Rank.TEN,
    Rank.NINE, Rank.EIGHT, Rank.SEVEN, Rank.SIX, Rank.FIVE,
    Rank.FOUR, Rank.THREE, Rank.TWO,
)


def _suit_cards(hand: Hand, suit: Suit) -> List[Card]:
    return sorted((c for c in hand.cards if c.suit == suit),
                  key=lambda c: _RANK_ORDER.index(c.rank))


def _suit_token_string(cards: List[Card]) -> str:
    return "".join(_RANK_TOKEN[c.rank] for c in cards)

def _partner_suits(auction: List[Bid], leader: Seat, dealer: Seat
                   ) -> List[Suit]:
    partner = leader.partner()
    out = _bid_suits_by_seat(auction, dealer, partner)
    order = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES]
    seat, opening = dealer, None
    for b in auction:
        if not b.is_pass and opening is None:
            opening = (seat, b)
        elif (seat == partner and opening is not None
              and opening[0] not in (partner, leader)
              and not b.is_pass and not b.is_double and not b.is_redouble
              and opening[1].suit not in (None, Suit.NOTRUMP)
              and opening[1].level == 1):
            op_suit = opening[1].suit
            shown: List[Suit] = []
            if b.level == 2 and b.suit == Suit.NOTRUMP:
                shown = [x for x in order if x != op_suit][:2]
            elif b.level == 2 and b.suit == op_suit:
                if op_suit in (Suit.CLUBS, Suit.DIAMONDS):
                    shown = [Suit.HEARTS, Suit.SPADES]
                else:
                    shown = [Suit.SPADES if op_suit == Suit.HEARTS
                             else Suit.HEARTS]
                if op_suit in shown:
                    shown = []
            for x in shown:
                if x not in out:
                    out.append(x)
            if op_suit in out and b.suit == op_suit:
                out.remove(op_suit)
            break
        seat = seat.next()
    return out


def _opp_suits(auction: List[Bid], leader: Seat, dealer: Seat
               ) -> List[Suit]:
    opps = (leader.next(), leader.next().next().next())
    ours = (leader, leader.partner())
    out: List[Suit] = []
    our_suits: List[Suit] = []
    their_nt = False
    their_4nt = False
    seat = dealer
    first_call = True
    strong_2c = False
    for b in auction:
        natural = (not b.is_pass and not b.is_double and not b.is_redouble
                   and b.suit is not None)
        if natural and seat in ours and b.suit != Suit.NOTRUMP:
            if b.suit not in our_suits:
                our_suits.append(b.suit)
        elif natural and seat in opps:
            if b.suit == Suit.NOTRUMP:
                their_nt = True
                if b.level == 4:
                    their_4nt = True
            else:
                artificial = (b.suit in our_suits or their_nt or their_4nt
                              or (first_call and b.level == 2
                                  and b.suit == Suit.CLUBS)
                              or (strong_2c and b.level == 2
                                  and b.suit == Suit.DIAMONDS))
                if first_call and b.level == 2 and b.suit == Suit.CLUBS:
                    strong_2c = True
                if not artificial and b.suit not in out:
                    out.append(b.suit)
        if not b.is_pass:
            first_call = False
        seat = seat.next()
    return out


def _declarer_suits(auction: List[Bid], dealer: Seat, declarer: Seat
                    ) -> List[Suit]:
    return _bid_suits_by_seat(auction, dealer, declarer)


def _bid_suits_by_seat(auction: List[Bid], dealer: Seat,
                       target: Seat) -> List[Suit]:
    out: List[Suit] = []
    seat = dealer
    for b in auction:
        if seat == target and not b.is_pass and not b.is_double \
                and not b.is_redouble \
                and b.suit is not None and b.suit != Suit.NOTRUMP:
            if b.suit not in out:
                out.append(b.suit)
        seat = seat.next()
    return out

def _pick_card_from_suit(cards: List[Card], is_trump_contract: bool,
                         partners_suit: bool = False,
                         trump_suit: Optional[Suit] = None) -> Card:
    n = len(cards)
    if n == 0:
        raise ValueError("can't lead from an empty suit")
    token = _suit_token_string(cards)
    is_nt = not is_trump_contract

    if n == 1:
        return cards[0]

    if n == 2:
        if token == "AK":
            return cards[0]
        if token in ("KQ", "QJ", "JT", "T9"):
            return cards[0]
        first_is_honor = cards[0].rank in (Rank.ACE, Rank.KING,
                                            Rank.QUEEN, Rank.JACK)
        if first_is_honor:
            return cards[0] if is_trump_contract else cards[1]
        return cards[0]

    SEQUENCES_TOP = ("AKQ", "AKJ", "KQJ", "QJT", "JT9", "T98")
    for seq in SEQUENCES_TOP:
        if token.startswith(seq):
            return cards[0]
    if token.startswith("AK"):
        return cards[0]
    if token.startswith("KQ"):
        return cards[0]
    if token.startswith("QJ"):
        return cards[0]
    if token.startswith("JT"):
        return cards[0]
    if token.startswith("KJT"):
        return cards[1]
    if token.startswith("AJT"):
        return cards[1]
    if token.startswith("AT9"):
        return cards[1]

    if all(c.rank not in (Rank.ACE, Rank.KING, Rank.QUEEN, Rank.JACK)
           for c in cards):
        if n == 3:
            return cards[1]
        return cards[1] if is_nt else cards[0]

    if cards[0].rank == Rank.ACE \
            and Rank.KING not in (c.rank for c in cards) \
            and Rank.QUEEN not in (c.rank for c in cards):
        if is_trump_contract and not partners_suit:
            return cards[0]
        return _fourth_best(cards)

    if cards[0].rank in (Rank.KING, Rank.QUEEN, Rank.JACK):
        if is_nt:
            return _fourth_best(cards)
        return _fourth_best(cards)

    return _fourth_best(cards)


def _fourth_best(cards: List[Card]) -> Card:
    return cards[3] if len(cards) >= 4 else cards[-1]

@dataclass
class _SuitScore:
    suit: Suit
    score: float
    explanation: str


def _score_suit_for_lead(hand: Hand, suit: Suit, contract: Contract,
                         partner_suits: List[Suit],
                         opp_suits: List[Suit],
                         vul: bool) -> Optional[_SuitScore]:
    cards = _suit_cards(hand, suit)
    if not cards:
        return None
    n = len(cards)
    token = _suit_token_string(cards)
    is_nt = (contract.suit == Suit.NOTRUMP)
    is_trump_suit = (suit == contract.suit and not is_nt)
    bid_by_partner = suit in partner_suits
    bid_by_opp = suit in opp_suits

    score = 0.0
    parts: List[str] = []

    if is_trump_suit:
        return None

    if bid_by_partner:
        score += 50
        parts.append("partner bid")

    if bid_by_opp and not bid_by_partner:
        score -= 20
        parts.append("opps bid")

    if is_nt:
        score += n * 6
        parts.append(f"length-{n}")
        for seq, bonus in (("AKQ", 30), ("KQJ", 28), ("QJT", 25),
                           ("JT9", 22), ("AKJ", 20), ("KQT", 18),
                           ("AK", 12), ("KQ", 12), ("QJ", 10)):
            if token.startswith(seq):
                score += bonus
                parts.append(f"+seq {seq}")
                break
        honors = sum(1 for c in cards if c.rank in (Rank.ACE, Rank.KING,
                                                    Rank.QUEEN, Rank.JACK))
        score += honors * 3
    else:
        trump_len = len(_suit_cards(hand, contract.suit))
        if n == 1 and not bid_by_opp and trump_len <= 3:
            score += 35
            parts.append("singleton")
        for seq, bonus in (("AKQ", 30), ("KQJ", 30), ("QJT", 28),
                           ("JT9", 22), ("AK", 25), ("KQ", 20),
                           ("QJ", 15), ("JT", 10)):
            if token.startswith(seq):
                score += bonus
                parts.append(f"+seq {seq}")
                break
        if n == 2 and cards[0].rank.value > Rank.TEN.value \
                and not bid_by_opp:
            pass
        if n == 2 and all(c.rank not in (Rank.ACE, Rank.KING, Rank.QUEEN,
                                          Rank.JACK) for c in cards) \
                and not bid_by_opp:
            score += 8
            parts.append("doubleton-xx")
        score += n * 1.5
        if cards[0].rank == Rank.ACE \
                and Rank.KING not in (c.rank for c in cards) \
                and not bid_by_partner:
            score -= 8
            parts.append("Axxx (avoid underlead)")
        if vul and n >= 4 and all(c.rank not in (Rank.ACE, Rank.KING,
                                                  Rank.QUEEN) for c in cards):
            score -= 3

    return _SuitScore(suit=suit, score=score,
                      explanation=", ".join(parts) if parts else "neutral")

@dataclass
class LeadDecision:
    card: Card
    suit_choice_reason: str
    card_choice_reason: str


def select_opening_lead(hand: Hand, contract: Contract,
                        auction: List[Bid], dealer: Seat,
                        leader: Seat,
                        vulnerability: Vulnerability) -> LeadDecision:
    partner_suits = _partner_suits(auction, leader, dealer)
    opp_suits = _opp_suits(auction, leader, dealer)
    vul = vulnerability.is_vulnerable(leader)

    decl_suits = [x for x in _declarer_suits(auction, dealer, contract.declarer)
                  if x in opp_suits]
    my_suits = _bid_suits_by_seat(auction, dealer, leader)
    candidates: List[_SuitScore] = []
    for suit in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        sc = _score_suit_for_lead(hand, suit, contract,
                                  partner_suits, opp_suits, vul)
        if sc is not None:
            if suit in decl_suits and suit not in partner_suits:
                sc.score -= 12
                sc.explanation += ", declarer's suit"
            if (contract.suit == Suit.NOTRUMP and suit in my_suits
                    and suit not in opp_suits and len(_suit_cards(hand, suit)) >= 5):
                sc.score += 10
                sc.explanation += ", my suit"
            candidates.append(sc)

    if not candidates:
        return LeadDecision(card=hand.cards[0],
                            suit_choice_reason="fallback",
                            card_choice_reason="first card available")

    candidates.sort(key=lambda s: s.score, reverse=True)
    best = candidates[0]
    cards_in_suit = _suit_cards(hand, best.suit)
    is_trump = (contract.suit != Suit.NOTRUMP)
    partners = (best.suit in partner_suits)
    card = _pick_card_from_suit(cards_in_suit, is_trump,
                                partners_suit=partners,
                                trump_suit=contract.suit
                                if is_trump else None)
    holding = _suit_token_string(cards_in_suit)
    return LeadDecision(
        card=card,
        suit_choice_reason=f"{best.suit.to_char()} {best.explanation} "
                           f"(score {best.score:.1f})",
        card_choice_reason=f"from {holding}: lead "
                           f"{_RANK_TOKEN[card.rank]}",
    )
