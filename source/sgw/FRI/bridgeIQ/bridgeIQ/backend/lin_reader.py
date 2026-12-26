# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from typing import Dict, List, Optional, Tuple

from .models import (
    Bid, BenBoardRun, BenTable, BoardState, Card, Contract,
    Hand, Rank, Seat, Suit, Trick, Vulnerability
)
from .scoring import calculate_contract_score

_LIN_SEAT_BY_NUM = {
    '1': Seat.SOUTH,
    '2': Seat.WEST,
    '3': Seat.NORTH,
    '4': Seat.EAST,
}

_LIN_VUL = {
    'o': Vulnerability.NONE,
    '0': Vulnerability.NONE,
    'n': Vulnerability.NS,
    'e': Vulnerability.EW,
    'b': Vulnerability.BOTH,
}

_RANK_BY_CHAR = {
    'A': Rank.ACE, 'K': Rank.KING, 'Q': Rank.QUEEN, 'J': Rank.JACK,
    'T': Rank.TEN, '9': Rank.NINE, '8': Rank.EIGHT, '7': Rank.SEVEN,
    '6': Rank.SIX, '5': Rank.FIVE, '4': Rank.FOUR, '3': Rank.THREE,
    '2': Rank.TWO,
}

_SUIT_BY_CHAR = {
    'S': Suit.SPADES, 'H': Suit.HEARTS,
    'D': Suit.DIAMONDS, 'C': Suit.CLUBS,
}


@dataclass
class LinDeal:
    board_number: int = 0
    room: str = "open"
    dealer: Seat = Seat.NORTH
    vulnerability: Vulnerability = Vulnerability.NONE
    hands: Dict[Seat, Hand] = field(default_factory=dict)
    auction: List[Bid] = field(default_factory=list)
    tricks: List[Trick] = field(default_factory=list)
    contract: Optional[Contract] = None
    declarer: Optional[Seat] = None
    declarer_tricks: int = 0
    ns_score: int = 0
    ew_score: int = 0


def _parse_hand_string(text: str) -> Hand:
    cards: List[Card] = []
    current_suit: Optional[Suit] = None
    for ch in text.strip():
        up = ch.upper()
        if up in _SUIT_BY_CHAR:
            current_suit = _SUIT_BY_CHAR[up]
        elif up in _RANK_BY_CHAR and current_suit is not None:
            cards.append(Card(current_suit, _RANK_BY_CHAR[up]))
    return Hand(cards)


def _parse_md(value: str) -> Tuple[Seat, Dict[Seat, Hand]]:
    if not value:
        return Seat.NORTH, {}
    head = value[0]
    rest = value[1:].rstrip(',')
    first_seat = _LIN_SEAT_BY_NUM.get(head, Seat.SOUTH)
    parts = [p for p in rest.split(',') if p]
    hands: Dict[Seat, Hand] = {}
    seat = first_seat
    for part in parts[:4]:
        hands[seat] = _parse_hand_string(part)
        seat = seat.next()

    if len(hands) == 3:
        all_pairs = {(s, r) for s in (Suit.SPADES, Suit.HEARTS,
                                       Suit.DIAMONDS, Suit.CLUBS)
                     for r in (Rank.TWO, Rank.THREE, Rank.FOUR, Rank.FIVE,
                               Rank.SIX, Rank.SEVEN, Rank.EIGHT, Rank.NINE,
                               Rank.TEN, Rank.JACK, Rank.QUEEN, Rank.KING,
                               Rank.ACE)}
        used = {(c.suit, c.rank) for h in hands.values() for c in h.cards}
        missing_seat = next(s for s in Seat if s not in hands)
        leftover = sorted(all_pairs - used,
                          key=lambda sr: (sr[0].value, sr[1].value))
        hands[missing_seat] = Hand([Card(s, r) for s, r in leftover])

    return first_seat, hands


def _parse_bid(token: str) -> Optional[Bid]:
    t = token.split('!', 1)[0].strip().lower()
    if not t:
        return None
    if t == 'p':
        return Bid(is_pass=True)
    if t == 'd':
        return Bid(is_double=True)
    if t == 'r':
        return Bid(is_redouble=True)
    if len(t) >= 2 and t[0].isdigit():
        level = int(t[0])
        suit_char = t[1]
        if suit_char == 'n':
            return Bid(level=level, suit=Suit.NOTRUMP)
        if suit_char in 'shdc':
            return Bid(level=level, suit=_SUIT_BY_CHAR[suit_char.upper()])
    return None


def _parse_card(token: str) -> Optional[Card]:
    t = token.strip().upper()
    if len(t) != 2:
        return None
    if t[0] not in _SUIT_BY_CHAR or t[1] not in _RANK_BY_CHAR:
        return None
    return Card(_SUIT_BY_CHAR[t[0]], _RANK_BY_CHAR[t[1]])


def _derive_contract_and_declarer(
    auction: List[Bid], dealer: Seat
) -> Tuple[Optional[Contract], Optional[Seat]]:
    if not auction:
        return None, None
    seat = dealer
    last_normal_idx = -1
    last_normal_bid: Optional[Bid] = None
    for i, b in enumerate(auction):
        if not (b.is_pass or b.is_double or b.is_redouble):
            last_normal_idx = i
            last_normal_bid = b
        seat = seat.next()
    if last_normal_bid is None:
        return None, None

    winning_side_ns = None
    bidder_at_idx = []
    s = dealer
    for _ in auction:
        bidder_at_idx.append(s)
        s = s.next()
    last_bidder = bidder_at_idx[last_normal_idx]
    winning_side_ns = last_bidder.is_ns()

    declarer: Optional[Seat] = None
    for i, b in enumerate(auction[: last_normal_idx + 1]):
        if (b.is_pass or b.is_double or b.is_redouble
                or b.suit != last_normal_bid.suit):
            continue
        bidder = bidder_at_idx[i]
        if bidder.is_ns() == winning_side_ns:
            declarer = bidder
            break
    if declarer is None:
        declarer = last_bidder

    doubled = False
    redoubled = False
    for b in auction[last_normal_idx + 1:]:
        if b.is_double:
            doubled = True
            redoubled = False
        elif b.is_redouble:
            redoubled = True

    contract = Contract(
        level=last_normal_bid.level,
        suit=last_normal_bid.suit,
        doubled=doubled,
        redoubled=redoubled,
        declarer=declarer,
    )
    return contract, declarer


def _replay_tricks(
    cards_in_order: List[Card],
    contract: Optional[Contract],
    declarer: Optional[Seat],
) -> Tuple[List[Trick], int]:
    if not cards_in_order or contract is None or declarer is None:
        return [], 0

    trump = contract.suit if contract.suit != Suit.NOTRUMP else None
    declarer_side_ns = declarer.is_ns()
    leader = declarer.next()
    tricks: List[Trick] = []
    declarer_tricks = 0

    i = 0
    while i + 4 <= len(cards_in_order):
        cards = cards_in_order[i:i + 4]
        lead_suit = cards[0].suit
        winning_idx = 0
        for j in range(1, 4):
            c = cards[j]
            w = cards[winning_idx]
            if trump is not None and c.suit == trump and w.suit != trump:
                winning_idx = j
            elif c.suit == w.suit and c.rank < w.rank:
                winning_idx = j
        winner = Seat((leader.value + winning_idx) % 4)
        tricks.append(Trick(cards=cards, leader=leader, winner=winner))
        if winner.is_ns() == declarer_side_ns:
            declarer_tricks += 1
        leader = winner
        i += 4

    return tricks, declarer_tricks


def parse_lin_text(text: str) -> List[LinDeal]:
    tokens = text.replace('\r', '').replace('\n', '').split('|')
    pairs: List[Tuple[str, str]] = []
    i = 0
    while i + 1 < len(tokens):
        key = tokens[i].strip().lower()
        val = tokens[i + 1]
        if key:
            pairs.append((key, val))
        i += 2

    deals: List[LinDeal] = []
    current: Optional[LinDeal] = None
    play_buffer: List[Card] = []

    def _commit():
        nonlocal current, play_buffer
        if current is None:
            return
        if current.contract is None and current.auction:
            c, d = _derive_contract_and_declarer(current.auction, current.dealer)
            if c is not None:
                current.contract = c
                current.declarer = d
        tricks, decl_tricks = _replay_tricks(
            play_buffer, current.contract, current.declarer
        )
        if tricks:
            current.tricks = tricks
            current.declarer_tricks = decl_tricks
        if (current.ns_score == 0 and current.ew_score == 0
                and current.contract is not None
                and current.declarer is not None):
            vulnerable = current.vulnerability.is_vulnerable(current.declarer)
            score = calculate_contract_score(
                current.contract, current.declarer_tricks, vulnerable
            )
            if current.declarer.is_ns():
                current.ns_score = score
                current.ew_score = -score
            else:
                current.ew_score = score
                current.ns_score = -score
        deals.append(current)
        current = None
        play_buffer = []

    rs_values: List[str] = []

    for key, val in pairs:
        if key == 'qx':
            _commit()
            current = LinDeal()
            v = val.strip().lower()
            if v.startswith('o') or v.startswith('c'):
                current.room = 'open' if v[0] == 'o' else 'closed'
                num_part = ''.join(ch for ch in v[1:] if ch.isdigit())
                if num_part:
                    current.board_number = int(num_part)
            else:
                num_part = ''.join(ch for ch in v if ch.isdigit())
                if num_part:
                    current.board_number = int(num_part)
            play_buffer = []
            continue

        if current is None:
            if key == 'rs':
                rs_values = [s.strip() for s in val.split(',') if s.strip()]
            continue

        if key == 'md':
            dealer, hands = _parse_md(val)
            current.dealer = dealer
            current.hands = hands
        elif key == 'sv':
            current.vulnerability = _LIN_VUL.get(val.strip().lower(),
                                                 Vulnerability.NONE)
        elif key == 'mb':
            b = _parse_bid(val)
            if b is not None:
                current.auction.append(b)
        elif key == 'pc':
            c = _parse_card(val)
            if c is not None:
                play_buffer.append(c)
        elif key == 'rs':
            rs_values = [s.strip() for s in val.split(',') if s.strip()]

    _commit()

    for idx, deal in enumerate(deals):
        if idx < len(rs_values) and deal.ns_score == 0 and deal.ew_score == 0:
            ns, ew = _interpret_rs(rs_values[idx], deal)
            if ns is not None:
                deal.ns_score = ns
                deal.ew_score = ew or -ns

    return deals


def _interpret_rs(token: str, deal: LinDeal):
    if not token:
        return None, None
    try:
        import re
        m = re.match(r'^(\d)(NT|[CDHS])(XX|X)?([NSEW])(=|-\d+|\+\d+)$',
                     token, flags=re.IGNORECASE)
        if not m:
            return None, None
        level = int(m.group(1))
        strain = m.group(2).upper()
        dbl = (m.group(3) or '').upper()
        decl_char = m.group(4).upper()
        result_part = m.group(5)

        suit = Suit.NOTRUMP if strain == 'NT' else _SUIT_BY_CHAR[strain]
        contract = Contract(
            level=level, suit=suit,
            doubled=(dbl == 'X'),
            redoubled=(dbl == 'XX'),
            declarer=Seat.from_char(decl_char),
        )
        target = contract.target_tricks()
        if result_part == '=':
            tricks_made = target
        elif result_part.startswith('+'):
            tricks_made = target + int(result_part[1:])
        else:
            tricks_made = target + int(result_part)

        vulnerable = deal.vulnerability.is_vulnerable(contract.declarer)
        score = calculate_contract_score(contract, tricks_made, vulnerable)
        if contract.declarer.is_ns():
            return score, -score
        return -score, score
    except Exception:
        return None, None


def lin_deal_to_board_run(deal: LinDeal,
                          table: BenTable = BenTable.CLOSED) -> Optional[BenBoardRun]:
    if not deal.hands or deal.contract is None or deal.declarer is None:
        return None
    contract = deal.contract
    contract.declarer = deal.declarer
    return BenBoardRun(
        table=table,
        board_number=deal.board_number,
        pavlicek_id="",
        original_hands=dict(deal.hands),
        auction=list(deal.auction),
        tricks=list(deal.tricks),
        contract=contract,
        declarer_tricks=deal.declarer_tricks,
        ns_score=deal.ns_score,
        ew_score=deal.ew_score,
        played=bool(deal.tricks),
    )


def load_lin_file(path: str) -> List[LinDeal]:
    return parse_lin_text(Path(path).read_text(encoding='utf-8',
                                                errors='replace'))
