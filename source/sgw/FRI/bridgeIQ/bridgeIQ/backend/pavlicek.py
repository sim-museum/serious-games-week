# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from math import comb
from typing import Dict, List, Tuple
from .models import Card, Hand, Seat, Suit, Rank

TOTAL_DEALS = comb(52, 13) * comb(39, 13) * comb(26, 13) * comb(13, 13)


def card_to_index(card: Card) -> int:
    return card.suit * 13 + card.rank


def index_to_card(idx: int) -> Card:
    return Card(Suit(idx // 13), Rank(idx % 13))


def _encode_hand(card_indices: List[int], available: List[int]) -> int:
    positions = []
    for card_idx in sorted(card_indices):
        pos = available.index(card_idx)
        positions.append(pos)

    index = 0
    for i, pos in enumerate(sorted(positions)):
        index += comb(pos, i + 1)

    return index


def _decode_hand(index: int, available: List[int], num_cards: int = 13) -> List[int]:
    n = len(available)
    positions = []

    remaining = index
    for k in range(num_cards, 0, -1):
        for p in range(n - 1, k - 2, -1):
            c = comb(p, k)
            if c <= remaining:
                positions.append(p)
                remaining -= c
                break

    positions.reverse()

    return [available[p] for p in positions]


def deal_to_number(hands: Dict[Seat, Hand]) -> int:
    n_cards = sorted([card_to_index(c) for c in hands[Seat.NORTH].cards])
    e_cards = sorted([card_to_index(c) for c in hands[Seat.EAST].cards])
    s_cards = sorted([card_to_index(c) for c in hands[Seat.SOUTH].cards])

    available = list(range(52))

    n_index = _encode_hand(n_cards, available)

    for card in n_cards:
        available.remove(card)

    e_index = _encode_hand(e_cards, available)

    for card in e_cards:
        available.remove(card)

    s_index = _encode_hand(s_cards, available)

    deal_number = (n_index * comb(39, 13) * comb(26, 13) +
                   e_index * comb(26, 13) +
                   s_index)

    return deal_number


def number_to_deal(deal_number: int) -> Dict[Seat, Hand]:
    if deal_number < 0 or deal_number >= TOTAL_DEALS:
        raise ValueError(f"Deal number must be between 0 and {TOTAL_DEALS-1}")

    c26_13 = comb(26, 13)
    c39_13 = comb(39, 13)

    s_index = deal_number % c26_13
    remainder = deal_number // c26_13

    e_index = remainder % c39_13

    n_index = remainder // c39_13

    available = list(range(52))

    n_cards = _decode_hand(n_index, available)
    for card in n_cards:
        available.remove(card)

    e_cards = _decode_hand(e_index, available)
    for card in e_cards:
        available.remove(card)

    s_cards = _decode_hand(s_index, available)
    for card in s_cards:
        available.remove(card)

    w_cards = available

    hands = {
        Seat.NORTH: Hand([index_to_card(i) for i in n_cards]),
        Seat.EAST: Hand([index_to_card(i) for i in e_cards]),
        Seat.SOUTH: Hand([index_to_card(i) for i in s_cards]),
        Seat.WEST: Hand([index_to_card(i) for i in w_cards]),
    }

    return hands


def deal_number_to_hex(deal_number: int) -> str:
    return f"{deal_number:024x}"


def hex_to_deal_number(hex_str: str) -> int:
    return int(hex_str, 16)


def format_deal_number(deal_number: int, separator: str = "-") -> str:
    hex_str = deal_number_to_hex(deal_number)
    chunks = [hex_str[i:i+4] for i in range(0, len(hex_str), 4)]
    return separator.join(chunks).upper()


def parse_deal_number(formatted: str) -> int:
    cleaned = formatted.replace("-", "").replace(" ", "")

    if any(ch in "!@#$%^&*()" for ch in cleaned):
        return base72_to_int(cleaned)

    try:
        n72 = base72_to_int(cleaned)
        if 0 <= n72 < TOTAL_DEALS:
            return n72
    except ValueError:
        pass

    try:
        n62 = base62_to_int(cleaned)
        if 0 <= n62 < TOTAL_DEALS:
            return n62
    except ValueError:
        pass

    try:
        return int(cleaned.lower(), 16)
    except ValueError:
        pass

    return base62_to_int(cleaned)

BASE62_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"
BASE62_CHAR_TO_VAL = {c: i for i, c in enumerate(BASE62_CHARS)}


def int_to_base62(number: int) -> str:
    if number == 0:
        return "A"

    result = []
    while number > 0:
        result.append(BASE62_CHARS[number % 62])
        number //= 62

    return "".join(reversed(result))


def base62_to_int(s: str) -> int:
    result = 0
    for char in s:
        if char not in BASE62_CHAR_TO_VAL:
            raise ValueError(f"Invalid base-62 character: {char}")
        result = result * 62 + BASE62_CHAR_TO_VAL[char]
    return result


def format_deal_base62(deal_number: int) -> str:
    return int_to_base62(deal_number)


def format_deal_base72(deal_number: int) -> str:
    return int_to_base72(deal_number)

BASE72_CHARS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!@#$%^&*()"
BASE72_CHAR_TO_VAL = {c: i for i, c in enumerate(BASE72_CHARS)}


def int_to_base72(number: int) -> str:
    if number == 0:
        return "0"

    result = []
    while number > 0:
        result.append(BASE72_CHARS[number % 72])
        number //= 72

    return "".join(reversed(result))


def base72_to_int(s: str) -> int:
    result = 0
    for char in s:
        if char not in BASE72_CHAR_TO_VAL:
            raise ValueError(f"Invalid base-72 character: {char}")
        result = result * 72 + BASE72_CHAR_TO_VAL[char]
    return result


def deal_to_hand_code(hands: Dict[Seat, Hand]) -> str:
    deal_number = deal_to_number(hands)
    return int_to_base72(deal_number)


def hand_code_to_deal(code: str) -> Dict[Seat, Hand]:
    deal_number = base72_to_int(code)
    return number_to_deal(deal_number)

def pbn_to_deal_number(pbn: str) -> int:
    from .models import BoardState
    board = BoardState.from_pbn_deal(pbn)
    return deal_to_number(board.hands)


def deal_number_to_pbn(deal_number: int) -> str:
    hands = number_to_deal(deal_number)
    hand_strs = []
    for seat in [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]:
        hand_strs.append(hands[seat].to_pbn())
    return f"N:{' '.join(hand_strs)}"


if __name__ == "__main__":
    import random

    print(f"Total possible deals: {TOTAL_DEALS:,}")
    print(f"That's approximately {TOTAL_DEALS:.2e}")
    print()

    cards = list(range(52))
    random.shuffle(cards)

    test_hands = {
        Seat.NORTH: Hand([index_to_card(i) for i in sorted(cards[0:13])]),
        Seat.EAST: Hand([index_to_card(i) for i in sorted(cards[13:26])]),
        Seat.SOUTH: Hand([index_to_card(i) for i in sorted(cards[26:39])]),
        Seat.WEST: Hand([index_to_card(i) for i in sorted(cards[39:52])]),
    }

    print("Original deal:")
    for seat in [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]:
        print(f"  {seat.name}: {test_hands[seat].to_pbn()}")

    deal_num = deal_to_number(test_hands)
    print(f"\nDeal number: {deal_num}")
    print(f"Formatted: {format_deal_number(deal_num)}")

    decoded_hands = number_to_deal(deal_num)
    print("\nDecoded deal:")
    for seat in [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]:
        print(f"  {seat.name}: {decoded_hands[seat].to_pbn()}")

    match = all(
        set(card_to_index(c) for c in test_hands[seat].cards) ==
        set(card_to_index(c) for c in decoded_hands[seat].cards)
        for seat in Seat if seat != Seat.WEST or True
    )
    print(f"\nRound-trip verification: {'PASSED' if match else 'FAILED'}")
