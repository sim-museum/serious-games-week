# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from typing import List, Optional
from .models import Card, Hand, Suit, Rank, Seat, BoardState

from dataclasses import dataclass


@dataclass
class PlannerConfig:
    phase_1_trump_lead: bool = True
    phase_2_defender_follow: bool = True
    phase_3_opening_lead: bool = True
    phase_4d_defender_cover: bool = True
    phase_5_cash_short: bool = True
    phase_7_8_plan_unblock: bool = True
    phase_9_length_dev: bool = True
    phase_11_return_partner: bool = True
    phase_13_4th_best: bool = True
    phase_15_extended_cover: bool = True
    phase_23_entries: bool = True
    phase_25_k_loc_finesse: bool = False


_active_config = PlannerConfig()


def set_planner_config(config: PlannerConfig) -> None:
    global _active_config
    _active_config = config


def get_planner_config() -> PlannerConfig:
    return _active_config

_RANK_HI_TO_LO = [Rank.ACE, Rank.KING, Rank.QUEEN, Rank.JACK,
                  Rank.TEN, Rank.NINE, Rank.EIGHT, Rank.SEVEN,
                  Rank.SIX, Rank.FIVE, Rank.FOUR, Rank.THREE,
                  Rank.TWO]


def _partner(seat: Seat) -> Seat:
    return Seat((seat + 2) % 4)


def _is_declarer_side(seat: Seat, declarer: Seat) -> bool:
    return seat == declarer or seat == _partner(declarer)


def _trump_cards_sorted_high(hand: Hand, trump: Suit) -> List[Card]:
    return sorted([c for c in hand.cards if c.suit == trump],
                  key=lambda c: c.rank.value)


def _played_trump_ranks(board: BoardState, trump: Suit,
                         current_trick_cards: List[Card]) -> set:
    played = set()
    for trick in getattr(board, "tricks", []) or []:
        for c in (getattr(trick, "cards", []) or []):
            if c.suit == trump:
                played.add(c.rank)
    for c in current_trick_cards or []:
        if c.suit == trump:
            played.add(c.rank)
    return played


def _highest_outstanding_opp_trump(board: BoardState, seat: Seat,
                                    declarer: Seat, trump: Suit,
                                    current_trick_cards: List[Card]
                                    ) -> Optional[Rank]:
    visible_ranks = set(_played_trump_ranks(board, trump,
                                              current_trick_cards))
    own_side = (declarer, _partner(declarer))
    for s in own_side:
        for c in board.hands[s].cards:
            if c.suit == trump:
                visible_ranks.add(c.rank)
    for r in _RANK_HI_TO_LO:
        if r not in visible_ranks:
            return r
    return None


def _opponent_trump_count(board: BoardState, declarer: Seat,
                           trump: Suit,
                           current_trick_cards: List[Card]) -> int:
    own_side = (declarer, _partner(declarer))
    own_count = sum(1 for s in own_side
                    for c in board.hands[s].cards
                    if c.suit == trump)
    played_count = len(_played_trump_ranks(board, trump,
                                            current_trick_cards))
    return max(0, 13 - own_count - played_count)


def planned_lead(board: BoardState, seat: Seat,
                  current_trick_cards: Optional[List[Card]] = None
                  ) -> Optional[Card]:
    if board.contract is None:
        return None
    if current_trick_cards:
        return None
    trump = board.contract.suit
    if trump == Suit.NOTRUMP:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    opp_trumps = _opponent_trump_count(board, declarer, trump,
                                        current_trick_cards or [])
    if opp_trumps <= 0:
        return None
    my_trumps = _trump_cards_sorted_high(board.hands[seat], trump)
    if not my_trumps:
        return None
    my_highest = my_trumps[0]
    opp_highest = _highest_outstanding_opp_trump(
        board, seat, declarer, trump, current_trick_cards or [])
    if opp_highest is None:
        return None
    if my_highest.rank.value < opp_highest.value:
        return my_highest
    return None


def _card_beats(candidate: Card, current_winner: Card,
                 lead_suit: Suit, trump: Optional[Suit]) -> bool:
    cand_is_trump = trump is not None and candidate.suit == trump
    win_is_trump = trump is not None and current_winner.suit == trump
    if cand_is_trump and not win_is_trump:
        return True
    if win_is_trump and not cand_is_trump:
        return False
    if cand_is_trump and win_is_trump:
        return candidate.rank.value < current_winner.rank.value
    if candidate.suit != lead_suit:
        return False
    if current_winner.suit != lead_suit:
        return True
    return candidate.rank.value < current_winner.rank.value


def _winning_index(trick_cards: List[Card],
                    trump: Optional[Suit]) -> int:
    if not trick_cards:
        return 0
    lead = trick_cards[0].suit
    best_idx = 0
    best = trick_cards[0]
    for i in range(1, len(trick_cards)):
        if _card_beats(trick_cards[i], best, lead, trump):
            best_idx = i
            best = trick_cards[i]
    return best_idx


def _lowest_in_suit(cards: List[Card]) -> Card:
    return max(cards, key=lambda c: c.rank.value)


def _highest_in_suit(cards: List[Card]) -> Card:
    return min(cards, key=lambda c: c.rank.value)


def _max_opp_rank_in_suit(suit: Suit, board: BoardState, seat: Seat,
                           current_trick_cards: List[Card],
                           declarer: Seat) -> Optional[Rank]:
    visible = set()
    visible |= {c.rank for c in board.hands[seat].cards if c.suit == suit}
    dummy = Seat((declarer + 2) % 4)
    if _is_declarer_side(seat, declarer):
        partner = _partner(seat)
        visible |= {c.rank for c in board.hands[partner].cards
                    if c.suit == suit}
    else:
        visible |= {c.rank for c in board.hands[dummy].cards
                    if c.suit == suit}
    for trick in getattr(board, "tricks", []) or []:
        for c in (getattr(trick, "cards", []) or []):
            if c.suit == suit:
                visible.add(c.rank)
    for c in current_trick_cards or []:
        if c.suit == suit:
            visible.add(c.rank)
    for r in _RANK_HI_TO_LO:
        if r not in visible:
            return r
    return None


def _partner_safe(partner_card: Card, board: BoardState, seat: Seat,
                   declarer: Seat, current_trick_cards: List[Card],
                   trump: Optional[Suit]) -> bool:
    lead_suit = current_trick_cards[0].suit if current_trick_cards else partner_card.suit
    opp_max_lead = _max_opp_rank_in_suit(
        lead_suit, board, seat, current_trick_cards, declarer)
    if opp_max_lead is not None:
        if partner_card.suit == lead_suit:
            if partner_card.rank.value > opp_max_lead.value:
                return False
        else:
            if partner_card.suit == trump:
                opp_max_tr = _max_opp_rank_in_suit(
                    trump, board, seat, current_trick_cards, declarer)
                if opp_max_tr is not None and opp_max_tr.value < partner_card.rank.value:
                    return False
    if (trump is not None and partner_card.suit != trump):
        opp_max_trump = _max_opp_rank_in_suit(
            trump, board, seat, current_trick_cards, declarer)
        if opp_max_trump is not None:
            return False
    return True


def _cover_honor_with_next(my_in_suit: List[Card],
                            lead_card: Card) -> Optional[Card]:
    if lead_card.suit not in (Suit.SPADES, Suit.HEARTS,
                                Suit.DIAMONDS, Suit.CLUBS):
        return None
    cover_options = {
        Rank.JACK: [Rank.QUEEN, Rank.KING],
        Rank.QUEEN: [Rank.KING, Rank.ACE],
        Rank.KING: [Rank.ACE],
    }.get(lead_card.rank)
    if not cover_options:
        return None
    for target in cover_options:
        for c in my_in_suit:
            if c.rank == target:
                return c
    return None


def _unblock_card(my_in_suit: List[Card], winning_card: Card,
                   board: BoardState, seat: Seat,
                   declarer: Seat) -> Optional[Card]:
    if not _is_declarer_side(seat, declarer):
        return None
    if len(my_in_suit) > 2:
        return None
    partner = _partner(seat)
    suit = winning_card.suit
    partner_count = sum(1 for c in board.hands[partner].cards
                        if c.suit == suit)
    if partner_count < 3:
        return None
    if winning_card.rank.value > 4:
        return None
    higher = [c for c in my_in_suit
              if c.rank.value < winning_card.rank.value]
    if not higher:
        return None
    return _lowest_in_suit(higher)


def planned_follow(board: BoardState, seat: Seat,
                    current_trick_cards: List[Card]) -> Optional[Card]:
    if not current_trick_cards:
        return None
    if board.contract is None:
        return None
    lead_suit = current_trick_cards[0].suit
    my_in_suit = [c for c in board.hands[seat].cards
                  if c.suit == lead_suit]
    if not my_in_suit:
        return None
    if len(my_in_suit) == 1:
        return my_in_suit[0]
    declarer = board.contract.declarer
    trump = (board.contract.suit
             if board.contract.suit != Suit.NOTRUMP else None)
    position = len(current_trick_cards) + 1
    leader = Seat((seat.value - (position - 1)) % 4)
    win_idx = _winning_index(current_trick_cards, trump)
    winning_seat = Seat((leader.value + win_idx) % 4)
    winning_card = current_trick_cards[win_idx]
    partner_seat = Seat((seat.value + 2) % 4)
    is_defender = not _is_declarer_side(seat, declarer)

    if winning_seat == partner_seat:
        unblock = _plan_aware_unblock(board, seat, declarer,
                                       winning_card, my_in_suit)
        if unblock is not None:
            return unblock

    if winning_seat == partner_seat:
        if _partner_safe(winning_card, board, seat, declarer,
                          current_trick_cards, trump):
            return _lowest_in_suit(my_in_suit)

    if not is_defender:
        return None

    if position == 2:
        lead_card = current_trick_cards[0]
        cover = _cover_honor_with_next(my_in_suit, lead_card)
        if cover is not None:
            return cover

    if position == 2:
        return _lowest_in_suit(my_in_suit)

    if position == 3:
        if _card_beats(_highest_in_suit(my_in_suit), winning_card,
                        lead_suit, trump):
            return _highest_in_suit(my_in_suit)
        return _lowest_in_suit(my_in_suit)

    if position == 4:
        beat = [c for c in my_in_suit
                if _card_beats(c, winning_card, lead_suit, trump)]
        if beat:
            return _lowest_in_suit(beat)
        return _lowest_in_suit(my_in_suit)

    return None


def _cards_by_suit(hand) -> dict:
    out = {Suit.SPADES: [], Suit.HEARTS: [],
           Suit.DIAMONDS: [], Suit.CLUBS: []}
    for c in hand.cards:
        out[c.suit].append(c)
    return out


def _three_card_sequence_top(cards: List[Card]) -> Optional[Card]:
    if len(cards) < 3:
        return None
    sorted_cards = sorted(cards, key=lambda c: c.rank.value)
    for i in range(len(sorted_cards) - 2):
        a, b, c = sorted_cards[i], sorted_cards[i+1], sorted_cards[i+2]
        if (a.rank.value + 1 == b.rank.value
                and b.rank.value + 1 == c.rank.value):
            return a
    return None


def _partner_bid_suit(board: BoardState, seat: Seat) -> Optional[Suit]:
    auction = getattr(board, "auction", None) or []
    if not auction:
        return None
    dealer = board.dealer
    partner = _partner(seat)
    for i, bid in enumerate(auction):
        bidder = Seat((dealer.value + i) % 4)
        if bidder != partner:
            continue
        if bid.is_pass or bid.is_double or bid.is_redouble:
            continue
        if bid.suit is None or bid.suit == Suit.NOTRUMP:
            continue
        return bid.suit
    return None


from dataclasses import dataclass


@dataclass
class SuitAnalysis:
    suit: Suit
    declarer_count: int
    dummy_count: int
    own_count: int
    opp_count: int
    top_winners: int
    length_winners: int
    expected_winners: int
    entries_declarer: int = 0
    entries_dummy: int = 0


@dataclass
class DeclarerPlan:
    contract: object
    target_tricks: int
    per_suit: dict
    total_winners: int
    deficit: int


def build_declarer_plan(board: BoardState,
                          declarer: Seat) -> Optional[DeclarerPlan]:
    if board.contract is None:
        return None
    contract = board.contract
    target = contract.level + 6
    dummy = _partner(declarer)
    per_suit = {}
    for suit in (Suit.SPADES, Suit.HEARTS,
                 Suit.DIAMONDS, Suit.CLUBS):
        d_count = sum(1 for c in board.hands[declarer].cards
                      if c.suit == suit)
        dum_count = sum(1 for c in board.hands[dummy].cards
                        if c.suit == suit)
        own = d_count + dum_count
        opp = 13 - own
        combined_ranks = set()
        for s in (declarer, dummy):
            for c in board.hands[s].cards:
                if c.suit == suit:
                    combined_ranks.add(c.rank)
        top = _count_top_winners(combined_ranks)
        played_ranks = set()
        max_opp_holding = (opp + 1) // 2
        if top >= max_opp_holding:
            length = max(0, own - top - max_opp_holding)
        else:
            length = 0
        top_rank_set = set()
        if top > 0:
            collected = 0
            for r in _RANK_HI_TO_LO:
                if collected >= top:
                    break
                if r in combined_ranks:
                    top_rank_set.add(r)
                    collected += 1
                elif r in played_ranks:
                    continue
                else:
                    break
        entries_d = sum(1 for c in board.hands[declarer].cards
                        if c.suit == suit and c.rank in top_rank_set)
        entries_dum = sum(1 for c in board.hands[dummy].cards
                          if c.suit == suit and c.rank in top_rank_set)
        per_suit[suit] = SuitAnalysis(
            suit=suit, declarer_count=d_count, dummy_count=dum_count,
            own_count=own, opp_count=opp, top_winners=top,
            length_winners=length, expected_winners=top + length,
            entries_declarer=entries_d, entries_dummy=entries_dum)
    total = sum(s.expected_winners for s in per_suit.values())
    return DeclarerPlan(
        contract=contract, target_tricks=target,
        per_suit=per_suit, total_winners=total,
        deficit=target - total)


def _plan_aware_unblock(board: BoardState, seat: Seat,
                          declarer: Seat,
                          winning_card: Card,
                          my_in_suit: List[Card]) -> Optional[Card]:
    if not _is_declarer_side(seat, declarer):
        return None
    plan = build_declarer_plan(board, declarer)
    if plan is None:
        return None
    suit = winning_card.suit
    sa = plan.per_suit.get(suit)
    if sa is None or sa.length_winners == 0:
        return None
    partner = _partner(seat)
    partner_count = sum(1 for c in board.hands[partner].cards
                        if c.suit == suit)
    if len(my_in_suit) >= partner_count:
        return None
    higher = [c for c in my_in_suit
              if c.rank.value < winning_card.rank.value]
    if not higher:
        return None
    partner_other_entries = 0
    for other_suit in (Suit.SPADES, Suit.HEARTS,
                       Suit.DIAMONDS, Suit.CLUBS):
        if other_suit == suit:
            continue
        other_sa = plan.per_suit.get(other_suit)
        if other_sa is None:
            continue
        partner_other_entries += (
            other_sa.entries_declarer if partner == declarer
            else other_sa.entries_dummy)
    if partner_other_entries > 0:
        return None
    return _lowest_in_suit(higher)


def _count_top_winners(combined_ranks: set,
                        played_ranks: Optional[set] = None) -> int:
    played = played_ranks or set()
    count = 0
    for r in _RANK_HI_TO_LO:
        if r in combined_ranks:
            count += 1
        elif r in played:
            continue
        else:
            break
    return count


def planned_lead_cash_short_side(board: BoardState, seat: Seat
                                   ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    contract_suit = board.contract.suit
    partner = _partner(seat)
    best = None
    best_asymmetry = 0
    for suit in (Suit.SPADES, Suit.HEARTS,
                 Suit.DIAMONDS, Suit.CLUBS):
        if suit == contract_suit:
            continue
        my_cards = [c for c in board.hands[seat].cards
                    if c.suit == suit]
        partner_cards = [c for c in board.hands[partner].cards
                         if c.suit == suit]
        if not my_cards or len(my_cards) >= len(partner_cards):
            continue
        combined_ranks = {c.rank for c in my_cards + partner_cards}
        top_count = _count_top_winners(combined_ranks)
        if top_count == 0:
            continue
        my_top = [c for c in my_cards if c.rank.value < top_count]
        if not my_top:
            continue
        asymmetry = len(partner_cards) - len(my_cards)
        if asymmetry > best_asymmetry:
            best_asymmetry = asymmetry
            best = max(my_top, key=lambda c: c.rank.value)
    return best


def _opp_who_bid_suit(board: BoardState, suit: Suit,
                       declarer: Seat) -> Optional[Seat]:
    auction = getattr(board, "auction", None) or []
    if not auction:
        return None
    dealer = board.dealer
    for i, bid in enumerate(auction):
        bidder = Seat((dealer.value + i) % 4)
        if _is_declarer_side(bidder, declarer):
            continue
        if bid.is_pass or bid.is_double or bid.is_redouble:
            continue
        if bid.suit == suit:
            return bidder
    return None


def infer_k_with_rho(board: BoardState, suit: Suit,
                      declarer: Seat) -> bool:
    bidder = _opp_who_bid_suit(board, suit, declarer)
    if bidder is None:
        return False
    rho_of_declarer = Seat((declarer.value + 3) % 4)
    return bidder == rho_of_declarer


def planned_lead_finesse(board: BoardState, seat: Seat
                          ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    contract_suit = board.contract.suit
    if contract_suit != Suit.NOTRUMP:
        opp_trumps = _opponent_trump_count(
            board, declarer, contract_suit, [])
        if opp_trumps > 0:
            return None
    partner = _partner(seat)
    for suit in (Suit.SPADES, Suit.HEARTS,
                 Suit.DIAMONDS, Suit.CLUBS):
        if suit == contract_suit:
            continue
        my_cards = [c for c in board.hands[seat].cards
                    if c.suit == suit]
        partner_cards = [c for c in board.hands[partner].cards
                         if c.suit == suit]
        if not my_cards or not partner_cards:
            continue
        my_ranks = {c.rank for c in my_cards}
        partner_ranks = {c.rank for c in partner_cards}
        combined = my_ranks | partner_ranks
        if (Rank.ACE in partner_ranks
                and Rank.QUEEN in partner_ranks
                and Rank.KING not in combined
                and Rank.ACE not in my_ranks
                and Rank.QUEEN not in my_ranks):
            if infer_k_with_rho(board, suit, declarer):
                return _lowest_in_suit(my_cards)
    return None


def planned_lead_develop_length(board: BoardState, seat: Seat
                                  ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    contract_suit = board.contract.suit
    if contract_suit != Suit.NOTRUMP:
        opp_trumps = _opponent_trump_count(
            board, declarer, contract_suit, [])
        if opp_trumps > 0:
            return None
    plan = build_declarer_plan(board, declarer)
    if plan is None or plan.deficit <= 0:
        return None
    best_suit = None
    best_length = 0
    for suit, sa in plan.per_suit.items():
        if suit == contract_suit:
            continue
        if sa.length_winners > best_length:
            best_length = sa.length_winners
            best_suit = suit
    if best_suit is None:
        return None
    sa = plan.per_suit[best_suit]
    is_long_side = ((seat == declarer
                     and sa.declarer_count > sa.dummy_count)
                    or (seat == _partner(declarer)
                        and sa.dummy_count > sa.declarer_count))
    if not is_long_side:
        return None
    my_cards = [c for c in board.hands[seat].cards
                if c.suit == best_suit]
    if not my_cards:
        return None
    return _lowest_in_suit(my_cards)


def planned_lead_toward_partner_trump(board: BoardState, seat: Seat
                                        ) -> Optional[Card]:
    if board.contract is None:
        return None
    if board.contract.suit == Suit.NOTRUMP:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    trump = board.contract.suit
    opp_trumps = _opponent_trump_count(board, declarer, trump, [])
    if opp_trumps <= 0:
        return None
    opp_top = _highest_outstanding_opp_trump(
        board, seat, declarer, trump, [])
    if opp_top is None:
        return None
    my_trumps = [c for c in board.hands[seat].cards if c.suit == trump]
    if not my_trumps:
        return None
    my_top = min(my_trumps, key=lambda c: c.rank.value)
    if my_top.rank.value < opp_top.value:
        return None
    partner = _partner(seat)
    partner_trumps = [c for c in board.hands[partner].cards
                      if c.suit == trump]
    if not partner_trumps:
        return None
    partner_top = min(partner_trumps, key=lambda c: c.rank.value)
    if partner_top.rank.value >= opp_top.value:
        return None
    return max(my_trumps, key=lambda c: c.rank.value)


def planned_lead_trump_disrupt(board: BoardState, seat: Seat
                                 ) -> Optional[Card]:
    if board.contract is None:
        return None
    if board.contract.suit == Suit.NOTRUMP:
        return None
    declarer = board.contract.declarer
    if _is_declarer_side(seat, declarer):
        return None
    if not getattr(board, "tricks", None):
        return None
    trump = board.contract.suit
    dummy = Seat((declarer.value + 2) % 4)
    dummy_max_side = max(
        (sum(1 for c in board.hands[dummy].cards if c.suit == s)
         for s in (Suit.SPADES, Suit.HEARTS,
                   Suit.DIAMONDS, Suit.CLUBS)
         if s != trump), default=0)
    if dummy_max_side < 5:
        return None
    my_trumps = [c for c in board.hands[seat].cards
                 if c.suit == trump]
    if len(my_trumps) < 3:
        return None
    return _lowest_in_suit(my_trumps)


def planned_lead_partner_bid_suit(board: BoardState, seat: Seat
                                    ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if _is_declarer_side(seat, declarer):
        return None
    if not getattr(board, "tricks", None):
        return None
    partner_suit = _partner_bid_suit(board, seat)
    if partner_suit is None:
        return None
    trump = (board.contract.suit
             if board.contract.suit != Suit.NOTRUMP else None)
    if trump is not None and partner_suit == trump:
        return None
    my_cards = [c for c in board.hands[seat].cards
                if c.suit == partner_suit]
    if not my_cards:
        return None
    if len(my_cards) >= 4:
        sorted_cards = sorted(my_cards, key=lambda c: c.rank.value)
        return sorted_cards[3]
    if len(my_cards) == 3:
        return _lowest_in_suit(my_cards)
    if len(my_cards) == 2:
        return _highest_in_suit(my_cards)
    return my_cards[0]


def planned_lead_defender_continuation(board: BoardState, seat: Seat
                                        ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if _is_declarer_side(seat, declarer):
        return None
    if not getattr(board, "tricks", None):
        return None
    trump = (board.contract.suit
             if board.contract.suit != Suit.NOTRUMP else None)
    hand = board.hands[seat]
    by_suit = _cards_by_suit(hand)
    non_trump_lengths = {
        s: len(cs) for s, cs in by_suit.items()
        if s != trump}
    if not non_trump_lengths:
        return None
    longest = max(non_trump_lengths, key=non_trump_lengths.get)
    if non_trump_lengths[longest] < 4:
        return None
    cards = sorted(by_suit[longest], key=lambda c: c.rank.value)
    return cards[3]


def planned_lead_toward_strength(board: BoardState, seat: Seat
                                  ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if not _is_declarer_side(seat, declarer):
        return None
    contract_suit = board.contract.suit
    if contract_suit != Suit.NOTRUMP:
        opp_trumps = _opponent_trump_count(
            board, declarer, contract_suit, [])
        if opp_trumps > 0:
            return None
    partner = _partner(seat)
    honor_blockers = {
        Rank.KING: {Rank.ACE},
        Rank.QUEEN: {Rank.ACE, Rank.KING},
        Rank.JACK: {Rank.ACE, Rank.KING, Rank.QUEEN},
    }
    for suit in (Suit.SPADES, Suit.HEARTS,
                 Suit.DIAMONDS, Suit.CLUBS):
        if suit == contract_suit:
            continue
        my_cards = [c for c in board.hands[seat].cards
                    if c.suit == suit]
        partner_cards = [c for c in board.hands[partner].cards
                         if c.suit == suit]
        if not my_cards or not partner_cards:
            continue
        my_ranks = {c.rank for c in my_cards}
        partner_ranks = {c.rank for c in partner_cards}
        for honor, blockers in honor_blockers.items():
            if honor in partner_ranks and not (my_ranks & blockers):
                return _lowest_in_suit(my_cards)
    return None


def planned_lead_return_partner_suit(board: BoardState, seat: Seat
                                       ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if _is_declarer_side(seat, declarer):
        return None
    tricks = getattr(board, "tricks", None)
    if not tricks:
        return None
    t1 = tricks[0]
    t1_cards = getattr(t1, "cards", None) or []
    if not t1_cards:
        return None
    t1_leader = getattr(t1, "leader", None)
    partner = _partner(seat)
    if t1_leader != partner:
        return None
    t1_lead_suit = t1_cards[0].suit
    my_cards = [c for c in board.hands[seat].cards
                if c.suit == t1_lead_suit]
    if not my_cards:
        return None
    return _lowest_in_suit(my_cards)


def planned_opening_lead(board: BoardState, seat: Seat
                          ) -> Optional[Card]:
    if board.contract is None:
        return None
    declarer = board.contract.declarer
    if _is_declarer_side(seat, declarer):
        return None
    if seat != Seat((declarer.value + 1) % 4):
        return None
    if getattr(board, "tricks", None):
        return None
    hand = board.hands[seat]
    trump = (board.contract.suit
             if board.contract.suit != Suit.NOTRUMP else None)
    by_suit = _cards_by_suit(hand)

    partner_suit = _partner_bid_suit(board, seat)
    if partner_suit is not None and by_suit.get(partner_suit):
        cards = by_suit[partner_suit]
        if trump is None or partner_suit != trump:
            seq = _three_card_sequence_top(cards)
            if seq is not None:
                return seq
            if len(cards) >= 4:
                sorted_hi_lo = sorted(cards, key=lambda c: c.rank.value)
                return sorted_hi_lo[3]
            if len(cards) == 2:
                return min(cards, key=lambda c: c.rank.value)
            if len(cards) == 3:
                return max(cards, key=lambda c: c.rank.value)
            if len(cards) == 1:
                return cards[0]

    for suit, cards in by_suit.items():
        if suit == trump:
            continue
        seq = _three_card_sequence_top(cards)
        if seq is not None:
            return seq

    non_trump_lengths = {
        s: len(cs) for s, cs in by_suit.items()
        if s != trump}
    if non_trump_lengths:
        longest = max(non_trump_lengths, key=non_trump_lengths.get)
        if non_trump_lengths[longest] >= 4:
            cards = sorted(by_suit[longest], key=lambda c: c.rank.value)
            return cards[3]

    return None


def planned_card(board: BoardState, seat: Seat,
                  current_trick_cards: Optional[List[Card]] = None
                  ) -> Optional[Card]:
    cfg = get_planner_config()
    if current_trick_cards:
        return planned_follow(board, seat, current_trick_cards)
    if cfg.phase_3_opening_lead:
        op_lead = planned_opening_lead(board, seat)
        if op_lead is not None:
            return op_lead
    if cfg.phase_11_return_partner:
        p11 = planned_lead_return_partner_suit(board, seat)
        if p11 is not None:
            return p11
    if cfg.phase_13_4th_best:
        p13 = planned_lead_defender_continuation(board, seat)
        if p13 is not None:
            return p13
    if cfg.phase_1_trump_lead:
        p1 = planned_lead(board, seat, current_trick_cards)
        if p1 is not None:
            return p1
    if cfg.phase_5_cash_short:
        p5 = planned_lead_cash_short_side(board, seat)
        if p5 is not None:
            return p5
    if cfg.phase_9_length_dev:
        p9 = planned_lead_develop_length(board, seat)
        if p9 is not None:
            return p9
    if cfg.phase_25_k_loc_finesse:
        p25 = planned_lead_finesse(board, seat)
        if p25 is not None:
            return p25
    return None
