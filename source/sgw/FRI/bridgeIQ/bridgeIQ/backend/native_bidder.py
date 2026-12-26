import os
from dataclasses import dataclass, replace
from typing import Dict, List, Optional, Tuple

from .models import (
    Bid, BoardState, Card, Hand, Seat, Suit, Vulnerability, Rank,
)
from .auction_context import (
    AuctionContext, TrumpAgreement, TrumpMechanism,
    derive_context,
)

@dataclass
class HandEval:
    hcp: int
    suit_lengths: dict
    suit_hcp: dict
    distribution: tuple
    longest_suit: Suit
    second_suit: Optional[Suit]
    is_balanced: bool
    is_semi_balanced: bool
    voids: int
    singletons: int
    doubletons: int
    losers: int
    controls: int
    quick_tricks: float
    playing_tricks: float
    five_card_majors: List[Suit]
    six_card_suits: List[Suit]
    has_ace: dict
    has_king: dict
    has_queen: dict
    top5: dict = None


def evaluate_hand(hand: Hand) -> HandEval:
    by_suit = {s: [] for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)}
    for card in hand.cards:
        by_suit[card.suit].append(card)

    suit_lengths = {s: len(cs) for s, cs in by_suit.items()}
    suit_hcp = {s: sum(_card_hcp(c) for c in cs) for s, cs in by_suit.items()}
    hcp = sum(suit_hcp.values())

    dist = tuple(sorted(suit_lengths.values(), reverse=True))
    is_balanced = dist in ((4, 3, 3, 3), (4, 4, 3, 2), (5, 3, 3, 2))
    is_semi_balanced = dist == (5, 3, 3, 2)

    voids = sum(1 for v in suit_lengths.values() if v == 0)
    singletons = sum(1 for v in suit_lengths.values() if v == 1)
    doubletons = sum(1 for v in suit_lengths.values() if v == 2)

    rank_order = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]
    sorted_suits = sorted(rank_order,
                          key=lambda s: (suit_lengths[s], rank_order.index(s) * -1),
                          reverse=True)
    longest_suit = sorted_suits[0]
    second_suit = sorted_suits[1] if suit_lengths[sorted_suits[1]] >= 4 else None

    losers = _losing_trick_count(by_suit)
    controls = _controls(by_suit)
    quick_tricks = _quick_tricks(by_suit)
    playing_tricks = _playing_tricks(by_suit)

    five_card_majors = [s for s in (Suit.SPADES, Suit.HEARTS) if suit_lengths[s] >= 5]
    six_card_suits = [s for s, n in suit_lengths.items() if n >= 6]

    has_ace = {s: any(c.rank == Rank.ACE for c in cs) for s, cs in by_suit.items()}
    has_king = {s: any(c.rank == Rank.KING for c in cs) for s, cs in by_suit.items()}
    has_queen = {s: any(c.rank == Rank.QUEEN for c in cs) for s, cs in by_suit.items()}

    return HandEval(
        hcp=hcp,
        suit_lengths=suit_lengths,
        suit_hcp=suit_hcp,
        distribution=dist,
        longest_suit=longest_suit,
        second_suit=second_suit,
        is_balanced=is_balanced,
        is_semi_balanced=is_semi_balanced,
        voids=voids,
        singletons=singletons,
        doubletons=doubletons,
        losers=losers,
        controls=controls,
        quick_tricks=quick_tricks,
        playing_tricks=playing_tricks,
        five_card_majors=five_card_majors,
        six_card_suits=six_card_suits,
        has_ace=has_ace,
        has_king=has_king,
        has_queen=has_queen,
        top5={s: sum(1 for c in cs if c.rank in (Rank.ACE, Rank.KING, Rank.QUEEN,
                                                  Rank.JACK, Rank.TEN))
              for s, cs in by_suit.items()},
    )


def _card_hcp(c: Card) -> int:
    return max(0, 4 - c.rank.value)


def _losing_trick_count(by_suit) -> int:
    total = 0
    for cards in by_suit.values():
        n = len(cards)
        if n == 0:
            continue
        ranks_held = {c.rank for c in cards}
        max_losers = min(n, 3)
        loser = max_losers
        if Rank.ACE in ranks_held:
            loser -= 1
        if Rank.KING in ranks_held and max_losers >= 2:
            loser -= 1
        if Rank.QUEEN in ranks_held and max_losers >= 3:
            loser -= 1
        total += loser
    return total


def _controls(by_suit) -> int:
    total = 0
    for cards in by_suit.values():
        for c in cards:
            if c.rank == Rank.ACE:
                total += 2
            elif c.rank == Rank.KING:
                total += 1
    return total


def _quick_tricks(by_suit) -> float:
    total = 0.0
    for cards in by_suit.values():
        ranks = {c.rank for c in cards}
        n = len(cards)
        if Rank.ACE in ranks and Rank.KING in ranks:
            total += 2.0
        elif Rank.ACE in ranks and Rank.QUEEN in ranks:
            total += 1.5
        elif Rank.ACE in ranks:
            total += 1.0
        elif Rank.KING in ranks and Rank.QUEEN in ranks:
            total += 1.0
        elif Rank.KING in ranks and n >= 2:
            total += 0.5
    return total


def _playing_tricks(by_suit) -> float:
    total = 0.0
    for cards in by_suit.values():
        n = len(cards)
        if n == 0:
            continue
        ranks = {c.rank for c in cards}
        has_a = Rank.ACE in ranks
        has_k = Rank.KING in ranks
        has_q = Rank.QUEEN in ranks
        if has_a:
            total += 1.0
        if has_k and n >= 2:
            total += 1.0
        if has_q and n >= 3 and (has_a or has_k):
            total += 1.0
        if n > 3:
            total += n - 3
    return total

@dataclass
class AuctionState:
    seat: Seat
    dealer: Seat
    bids: List[Tuple[Seat, Bid]]
    last_non_pass: Optional[Tuple[Seat, Bid]]
    consecutive_passes: int
    opener_seat: Optional[Seat]
    opening_bid: Optional[Bid]
    partner_bids: List[Bid]
    my_bids: List[Bid]
    rho_bids: List[Bid]
    lho_bids: List[Bid]
    suit_bid_by_partner: List[Suit]
    suit_bid_by_me: List[Suit]
    suit_bid_by_opps: List[Suit]
    opp_overcalled: bool
    is_competitive: bool
    last_suit_bid: Optional[Suit]
    last_level: int
    vulnerability: Vulnerability = Vulnerability.NONE


def parse_auction(seat: Seat, dealer: Seat, auction: List[Bid],
                  vulnerability: Vulnerability = Vulnerability.NONE
                  ) -> AuctionState:
    bids: List[Tuple[Seat, Bid]] = []
    bidder = dealer
    for bid in auction:
        bids.append((bidder, bid))
        bidder = bidder.next()

    last_non_pass = None
    consecutive_passes = 0
    for s, b in reversed(bids):
        if not (b.is_pass):
            last_non_pass = (s, b)
            break
        consecutive_passes += 1

    opener_seat = None
    opening_bid = None
    for s, b in bids:
        if not b.is_pass:
            opener_seat = s
            opening_bid = b
            break

    partner = seat.partner()
    lho = seat.next()
    rho = lho.next().next()

    partner_bids = [b for s, b in bids if s == partner and not b.is_pass]
    my_bids = [b for s, b in bids if s == seat and not b.is_pass]
    rho_bids = [b for s, b in bids if s == rho and not b.is_pass]
    lho_bids = [b for s, b in bids if s == lho and not b.is_pass]

    def _suits(bs: List[Bid]) -> List[Suit]:
        return [b.suit for b in bs if b.suit is not None and b.suit != Suit.NOTRUMP]

    suit_bid_by_partner = _suits(partner_bids)
    suit_bid_by_me = _suits(my_bids)
    suit_bid_by_opps = _suits(rho_bids + lho_bids)

    opp_overcalled = bool(rho_bids + lho_bids)
    is_competitive = opp_overcalled

    last_suit_bid = last_non_pass[1].suit if last_non_pass else None
    last_level = last_non_pass[1].level if last_non_pass else 0

    return AuctionState(
        seat=seat,
        dealer=dealer,
        bids=bids,
        last_non_pass=last_non_pass,
        consecutive_passes=consecutive_passes,
        opener_seat=opener_seat,
        opening_bid=opening_bid,
        partner_bids=partner_bids,
        my_bids=my_bids,
        rho_bids=rho_bids,
        lho_bids=lho_bids,
        suit_bid_by_partner=suit_bid_by_partner,
        suit_bid_by_me=suit_bid_by_me,
        suit_bid_by_opps=suit_bid_by_opps,
        opp_overcalled=opp_overcalled,
        is_competitive=is_competitive,
        last_suit_bid=last_suit_bid,
        last_level=last_level,
        vulnerability=vulnerability,
    )

def bid(level: int, suit: Suit, *, alert: bool = False, why: str = "") -> Bid:
    return Bid(level=level, suit=suit, alert=alert, explanation=why)


def passb(why: str = "") -> Bid:
    return Bid(is_pass=True, explanation=why)


def double(why: str = "") -> Bid:
    return Bid(is_double=True, explanation=why)


_BID_RANK = {Suit.CLUBS: 0, Suit.DIAMONDS: 1, Suit.HEARTS: 2,
             Suit.SPADES: 3, Suit.NOTRUMP: 4}


def is_legal_after(prev_level: int, prev_suit: Optional[Suit],
                   level: int, suit: Suit) -> bool:
    if level > prev_level:
        return True
    if level < prev_level:
        return False
    if prev_suit is None:
        return False
    return _BID_RANK[suit] > _BID_RANK[prev_suit]

def _nt_five_major_quality_ok(system, e: HandEval, M: Suit) -> bool:
    name = "spade" if M == Suit.SPADES else "heart"
    if system is None or not hasattr(system, "has"):
        return True
    if system.has(f"open.1nt.five_{name}"):
        return True
    if system.has(f"open.1nt.weak_five_{name}"):
        return e.suit_hcp.get(M, 0) <= 3
    if system.has("open.1nt.no_five_major"):
        return False
    return True


def open_bid(eval_: HandEval, system=None, state=None) -> Bid:
    from .bidding_systems import BiddingSystem, get_system
    if system is None:
        system = get_system("SAYC")
    elif not isinstance(system, BiddingSystem):
        system = get_system(system)
    if system.strong_open_call == "1C":
        if CALLSPEC_OPEN:
            from . import callspec
            _spec, made = callspec.choose(callspec.precision_openings(), eval_, system, state)
            if made is not None:
                return made
        return _open_precision(eval_, system, state=state)
    if CALLSPEC_OPEN:
        from . import callspec
        _spec, made = callspec.choose(callspec.standard_openings(system), eval_, system, state)
        if made is not None:
            return made
    return _open_sayc(eval_, system, state=state)


def _open_sayc(e: HandEval, system, state=None) -> Bid:
    hcp = e.hcp
    nt_min, nt_max = system.one_nt_min_hcp, system.one_nt_max_hcp
    two_nt_min, two_nt_max = system.two_nt_min_hcp, system.two_nt_max_hcp
    strong_min = system.strong_open_min_hcp

    is_strong_unbal = (
        hcp >= strong_min - 2
        and e.controls >= 5
        and e.quick_tricks >= 5
        and not (e.is_balanced or e.is_semi_balanced)
    )
    s2 = _strong_two_open(e, system)
    if s2 is not None:
        return s2
    if (ACOL_S2_LIMITS and hcp == strong_min - 1 and strong_min >= 23
            and getattr(system, "strong_two_majors", False)
            and not (e.is_balanced or e.is_semi_balanced)):
        is_strong_unbal = True
    if hcp >= strong_min or is_strong_unbal:
        if _benjamin(system):
            return _benj_open(e)
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Strong, artificial, GF unless 2C-2D-2NT ({strong_min}+ HCP)")

    five_card_nt_ok = (
        (system.one_nt_allow_five_card_heart
         and e.suit_lengths[Suit.HEARTS] == 5
         and e.distribution == (5, 3, 3, 2)
         and _nt_five_major_quality_ok(system, e, Suit.HEARTS))
        or
        (system.one_nt_allow_five_card_spade
         and e.suit_lengths[Suit.SPADES] == 5
         and e.distribution == (5, 3, 3, 2)
         and _nt_five_major_quality_ok(system, e, Suit.SPADES))
    )
    six_card_minor_nt_ok = (
        system.one_nt_allow_six_card_minor
        and (e.suit_lengths[Suit.CLUBS] == 6 or e.suit_lengths[Suit.DIAMONDS] == 6)
        and e.distribution in ((6, 3, 2, 2), (6, 2, 2, 3))
        and e.suit_lengths[Suit.HEARTS] < 4
        and e.suit_lengths[Suit.SPADES] < 4
    )
    nt_hcp = hcp
    if (e.distribution == (5, 3, 3, 2) and hcp == nt_min - 1 and nt_min >= 14
            and max(e.suit_lengths[Suit.CLUBS], e.suit_lengths[Suit.DIAMONDS]) == 5):
        nt_hcp = hcp + 1
    if (e.is_balanced or e.is_semi_balanced
            or five_card_nt_ok or six_card_minor_nt_ok):
        hcp_real, hcp = hcp, nt_hcp
        weak5_block = any(e.suit_lengths[M] == 5 and not _nt_five_major_quality_ok(system, e, M)
                          for M in (Suit.HEARTS, Suit.SPADES))
        if nt_min <= hcp <= nt_max and not weak5_block:
            tag = "balanced"
            if five_card_nt_ok:
                tag = "5-3-3-2 with 5-card major"
            elif six_card_minor_nt_ok:
                tag = "with 6-card minor"
            return bid(1, Suit.NOTRUMP,
                       why=f"{nt_min}-{nt_max} {tag}")
        if two_nt_min <= hcp <= two_nt_max:
            return bid(2, Suit.NOTRUMP, why=f"{two_nt_min}-{two_nt_max} balanced")
        if 25 <= hcp <= 27:
            return bid(3, Suit.NOTRUMP, why="25-27 balanced")
        hcp = hcp_real

    is_fourth_seat = (state is not None and len(state.bids) == 3
                      and all(b.is_pass for _, b in state.bids))
    pearson_ok = (is_fourth_seat and hcp >= 10
                  and hcp + e.suit_lengths[Suit.SPADES] >= 15)

    oh = hcp
    if SHORT_HONOUR_OPEN and hcp <= 12 and any(
            n == 1 and 1 <= e.suit_hcp[s] <= 3 for s, n in e.suit_lengths.items()):
        oh = hcp - 1
    if oh < 12 and not _has_preempt(e):
        lens_top2 = sorted(e.suit_lengths.values(), reverse=True)[:2]
        rule_of_20 = oh + lens_top2[0] + lens_top2[1]
        if rule_of_20 < 20 and not pearson_ok:
            gamb = _gambling_3nt_open(e, system)
            if gamb is not None:
                return gamb
            return passb(why="Insufficient values")

    gamb = _gambling_3nt_open(e, system)
    if gamb is not None:
        return gamb

    pre = _preempt_bid(e, state, system)
    if pre is not None:
        return pre

    if hcp < 10:
        return passb()
    if oh < 12:
        lens = sorted(e.suit_lengths.values(), reverse=True)
        rule_of_20 = oh + lens[0] + lens[1]
        if rule_of_20 < 20 and not pearson_ok:
            return passb()

    maj_min = getattr(system, 'one_major_card_min', 5)
    longest_minor = max(e.suit_lengths[Suit.CLUBS], e.suit_lengths[Suit.DIAMONDS])
    acol_long_minor = (ACOL_LONG_MINOR and maj_min <= 4 and longest_minor == 5
                       and max(e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS]) == 4)
    if longest_minor < 6 and not acol_long_minor:
        longest_minor = 0
    if ACOL_4441 and maj_min <= 4 and e.distribution == (4, 4, 4, 1):
        short = next(s for s, n in e.suit_lengths.items() if n == 1)
        first = {Suit.SPADES: Suit.CLUBS, Suit.HEARTS: Suit.DIAMONDS,
                 Suit.CLUBS: Suit.HEARTS, Suit.DIAMONDS: Suit.CLUBS}[short]
        return bid(1, first, why=f"Acol 4-4-4-1, singleton {short.to_char()}: "
                                 f"1{first.to_char()}")
    if (e.suit_lengths[Suit.SPADES] >= maj_min
            and e.suit_lengths[Suit.SPADES] >= e.suit_lengths[Suit.HEARTS]
            and e.suit_lengths[Suit.SPADES] >= longest_minor):
        return bid(1, Suit.SPADES, why=f"{maj_min}+ spades")
    if (e.suit_lengths[Suit.HEARTS] >= maj_min
            and e.suit_lengths[Suit.HEARTS] >= longest_minor):
        return bid(1, Suit.HEARTS, why=f"{maj_min}+ hearts")

    if (system is not None and hasattr(system, "has")
            and system.has("open.major.five_cards_seats_1_2") and state is not None
            and len(state.bids) >= 2 and all(b.is_pass for _, b in state.bids)
            and max(e.suit_lengths.values()) <= 4):
        for M in (Suit.HEARTS, Suit.SPADES):
            if e.suit_lengths[M] == 4 and e.has_king.get(M) and (
                    e.has_ace.get(M) or e.has_queen.get(M)):
                return bid(1, M, why=f"Third/fourth seat: strong four-card "
                                     f"{M.to_char()}")

    cl = e.suit_lengths[Suit.CLUBS]
    di = e.suit_lengths[Suit.DIAMONDS]
    if di > cl:
        return bid(1, Suit.DIAMONDS, why="Better minor")
    if cl > di:
        return bid(1, Suit.CLUBS, why="Better minor")
    if cl >= 4:
        return bid(1, Suit.DIAMONDS, why="4-4 minors → 1D")
    return bid(1, Suit.CLUBS, why="3-3 minors → 1C")


def _open_precision(e: HandEval, system, state=None) -> Bid:
    hcp = e.hcp
    strong_min = system.strong_open_min_hcp
    nt_min, nt_max = system.one_nt_min_hcp, system.one_nt_max_hcp
    two_nt_min, two_nt_max = system.two_nt_min_hcp, system.two_nt_max_hcp
    two_c_min = system.precision_two_clubs_min_hcp
    two_c_max = system.precision_two_clubs_max_hcp
    one_d_min = system.one_diamond_min_hcp
    one_d_max = system.one_diamond_max_hcp
    nt_pts = hcp + (1 if PREC_NT_LEN and max(e.suit_lengths.values()) == 5 else 0)

    if system.has("open.4nt.solid_minor"):
        for minor in (Suit.CLUBS, Suit.DIAMONDS):
            if (e.suit_lengths[minor] >= 8
                    and e.suit_hcp[minor] >= 9
                    and 15 <= hcp <= 22
                    and e.suit_lengths[Suit.SPADES] <= 3
                    and e.suit_lengths[Suit.HEARTS] <= 3):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"Solid-minor 4NT: 8+ solid "
                               f"{minor.to_char()}, {hcp} HCP")

    lp = sum(max(0, x - 4) for x in e.suit_lengths.values())
    if (PREC_OPEN_SHAPE and 14 <= hcp < strong_min and hcp + lp >= 18
            and not e.is_balanced):
        return bid(1, Suit.CLUBS, alert=True,
                   why=f"Precision 1C: {hcp} HCP + {lp} length points")
    if hcp >= strong_min:
        L = e.suit_lengths
        if (PREC_2NT_OPEN and two_nt_min <= hcp <= two_nt_max
                and min(L.values()) >= 2 and max(L.values()) <= 6
                and L[Suit.HEARTS] <= 4 and L[Suit.SPADES] <= 4
                and sum(1 for x in L.values() if x == 2) <= 2
                and not any(L[x] == 2 and e.has_queen[x] and not e.has_ace[x]
                            and not e.has_king[x] for x in L)):
            return bid(2, Suit.NOTRUMP, why=f"2NT: {hcp} HCP balanced "
                                            f"({two_nt_min}-{two_nt_max})")
        if (e.is_balanced
                and nt_min <= nt_pts <= nt_max):
            pass
        else:
            return bid(1, Suit.CLUBS, alert=True,
                       why=f"Precision: {strong_min}+ HCP, any shape")

    if hcp < two_c_min:
        gamb = _gambling_3nt_open(e, system)
        if gamb is not None:
            return gamb
        pre = _preempt_bid(e, state, system)
        if pre is not None:
            return pre
        if hcp < 10:
            return passb()

    gamb = _gambling_3nt_open(e, system)
    if gamb is not None:
        return gamb

    weak_six_minor_ok = (
        system.one_nt_allow_six_card_minor
        and tuple(sorted(e.suit_lengths.values(), reverse=True)) == (6, 3, 2, 2)
        and any(e.suit_lengths[m] == 6
                and e.suit_hcp[m] < 7
                for m in (Suit.CLUBS, Suit.DIAMONDS))
    )
    five_card_major_nt_ok = (
        (system.one_nt_allow_five_card_heart
         and e.suit_lengths[Suit.HEARTS] == 5
         and e.distribution == (5, 3, 3, 2)
         and _nt_five_major_quality_ok(system, e, Suit.HEARTS))
        or
        (system.one_nt_allow_five_card_spade
         and e.suit_lengths[Suit.SPADES] == 5
         and e.distribution == (5, 3, 3, 2)
         and _nt_five_major_quality_ok(system, e, Suit.SPADES))
    )
    strong_5m = ((PREC_NT_5M_Q and any(e.suit_lengths[M] == 5 and e.suit_hcp.get(M, 0) >= 5
                                       for M in (Suit.HEARTS, Suit.SPADES)))
                 or (PREC_NT_5M_7 and any(e.suit_lengths[M] == 5 and e.suit_hcp.get(M, 0) >= 7
                                          for M in (Suit.HEARTS, Suit.SPADES))))
    if nt_min <= nt_pts <= nt_max and not strong_5m and not any(
            e.suit_lengths[M] == 5 and not _nt_five_major_quality_ok(system, e, M)
            for M in (Suit.HEARTS, Suit.SPADES)) and (
            e.is_balanced or e.is_semi_balanced
            or weak_six_minor_ok or five_card_major_nt_ok):
        if five_card_major_nt_ok:
            shape_tag = "with 5-card major (5-3-3-2)"
        elif weak_six_minor_ok:
            shape_tag = "(incl. weak 6-minor)"
        else:
            shape_tag = "balanced"
        return bid(1, Suit.NOTRUMP, alert=True,
                   why=f"Precision: {nt_min}-{nt_max} {shape_tag}")

    if two_nt_min <= hcp <= two_nt_max and (e.is_balanced or e.is_semi_balanced):
        return bid(2, Suit.NOTRUMP,
                   why=f"{two_nt_min}-{two_nt_max} balanced")

    if system.has("open.4minor.south_african_texas") and 6 <= hcp <= 12:
        for major in (Suit.SPADES, Suit.HEARTS):
            if (e.suit_lengths[major] >= 8
                    and e.suit_hcp.get(major, 0) >= 5):
                transfer = (Suit.CLUBS if major == Suit.HEARTS
                            else Suit.DIAMONDS)
                return bid(4, transfer, alert=True,
                           why=f"NAMYATS 4{transfer.to_char()}: "
                               f"8+ {major.to_char()}, {hcp} HCP")

    lens_top2 = sorted(e.suit_lengths.values(), reverse=True)
    rule_of_20 = hcp + lens_top2[0] + lens_top2[1]
    open_one_major_ok = (hcp >= 12) or (hcp >= 10 and rule_of_20 >= 20)
    light5332 = (PREC_OPEN_11_5332 and hcp == 11 and e.distribution == (5, 3, 3, 2)
                 and (max(e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS]) == 5
                      or e.controls >= 4))
    open_one_major_ok = open_one_major_ok or light5332
    passes = (state is not None and state.bids
              and all(b.is_pass for _s, b in state.bids))
    if LIGHT_OPEN and passes and len(state.bids) == 2 and hcp >= 10:
        open_one_major_ok = open_one_major_ok or any(
            e.suit_lengths[m] >= 5 and e.suit_hcp.get(m, 0) >= 3
            for m in (Suit.SPADES, Suit.HEARTS))
    if LIGHT_OPEN and passes and len(state.bids) == 3 and hcp >= 10:
        open_one_major_ok = open_one_major_ok or (
            hcp + e.suit_lengths[Suit.SPADES] >= 15)
    L = e.suit_lengths
    if (PREC_OPEN_SHAPE and L[Suit.CLUBS] >= 6
            and L[Suit.CLUBS] > max(L[Suit.HEARTS], L[Suit.SPADES])
            and 10 <= hcp <= two_c_max):
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Precision 2C: 6+ clubs, {hcp} HCP")
    if open_one_major_ok and e.suit_lengths[Suit.SPADES] >= 5 and e.suit_lengths[Suit.SPADES] >= e.suit_lengths[Suit.HEARTS]:
        return bid(1, Suit.SPADES, alert=True,
                   why=f"Precision 1S: {hcp} HCP, Rule of 20 = {rule_of_20}")
    if open_one_major_ok and e.suit_lengths[Suit.HEARTS] >= 5:
        return bid(1, Suit.HEARTS, alert=True,
                   why=f"Precision: {two_c_min}-{nt_max} HCP, 5+ hearts")

    if (any(k.startswith("open.2d.three_suiter") for k in system.raw_rules)
            and two_c_min <= hcp <= two_c_max
            and e.suit_lengths[Suit.DIAMONDS] <= 1
            and e.suit_lengths[Suit.HEARTS] + e.suit_lengths[Suit.SPADES] >= 7
            and e.suit_lengths[Suit.HEARTS] >= 3
            and e.suit_lengths[Suit.SPADES] >= 3):
        return bid(2, Suit.DIAMONDS, alert=True,
                   why=f"Precision 2♦ three-suiter: {hcp} HCP, "
                       f"majors "
                       f"{e.suit_lengths[Suit.SPADES]}-"
                       f"{e.suit_lengths[Suit.HEARTS]}, "
                       f"short diamond")

    if e.suit_lengths[Suit.CLUBS] >= 6 and two_c_min <= hcp <= two_c_max:
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Precision: {two_c_min}-{two_c_max}, 6+ clubs")

    if hcp <= one_d_max and (
            e.suit_lengths[Suit.DIAMONDS] >= 2 or not (e.is_balanced or e.is_semi_balanced)):
        lens = sorted(e.suit_lengths.values(), reverse=True)
        rule_of_20 = hcp + lens[0] + lens[1]
        if hcp >= 12 or (hcp >= 10 and rule_of_20 >= 20):
            return bid(1, Suit.DIAMONDS, alert=True,
                       why=f"Precision 1D: {hcp} HCP, Rule of 20 = "
                           f"{rule_of_20}")
        if light5332:
            return bid(1, Suit.DIAMONDS, alert=True,
                       why=f"Precision 1D: 11 HCP 5-3-3-2, {e.controls} controls")
    return passb()


def _gambling_3nt_open(e: HandEval, system) -> Optional[Bid]:
    if not (system.has("nt3.transfers")
            or system.has("open.3nt.gambling")
            or system.has("open.3nt.minor_preempt")):
        return None
    if e.hcp > 11:
        return None
    for minor in (Suit.CLUBS, Suit.DIAMONDS):
        if e.suit_lengths[minor] >= 7:
            suit_hcp = e.suit_hcp[minor]
            if suit_hcp >= 4 + 3 + 2:
                return bid(3, Suit.NOTRUMP, alert=True,
                           why=f"Gambling 3NT: solid 7+ {minor.to_char()}")
    return None


def _has_preempt(e: HandEval) -> bool:
    if 6 <= e.hcp <= 10:
        for s, n in e.suit_lengths.items():
            if n >= 6:
                return True
        return False
    if 5 <= e.hcp <= 9:
        for s, n in e.suit_lengths.items():
            if n >= 7:
                return True
    return False


WEAK_TWO_SUIT = os.environ.get("BIQ_WEAK_TWO_SUIT", "1") == "1"
PRE3M_HONOURS = os.environ.get("BIQ_PRE3M_HONOURS", "1") == "1"
SHORT_HONOUR_OPEN = os.environ.get("BIQ_SHORT_HONOUR_OPEN", "0") == "1"


def _preempt_bid(e: HandEval, state=None, system=None) -> Optional[Bid]:
    longest = e.longest_suit
    n = e.suit_lengths[longest]
    suit_hcp = e.suit_hcp[longest]
    am_vul = False
    if state is not None and hasattr(state, 'vulnerability') \
            and state.vulnerability:
        am_vul = state.vulnerability.is_vulnerable(state.seat)

    if n == 6 and longest in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS):
        if longest == Suit.DIAMONDS \
                and system is not None \
                and not getattr(system, 'weak_two_diamonds', True):
            return None
        if longest in (Suit.HEARTS, Suit.SPADES) \
                and system is not None \
                and not getattr(system, 'weak_two_majors', True):
            return None
        other_major = (Suit.HEARTS if longest == Suit.SPADES
                       else Suit.SPADES if longest == Suit.HEARTS
                       else None)
        if other_major is not None \
                and e.suit_lengths.get(other_major, 0) >= 4:
            return None
        min_total = 6 if am_vul else 5
        min_suit = 5 if am_vul else 4
        if e.hcp - suit_hcp >= 4 or (not am_vul and e.hcp >= 7):
            min_suit = min(min_suit, 3 if e.hcp >= 7 else 4)
        elif am_vul and suit_hcp >= 4 and e.hcp >= 7:
            min_suit = 4
        if WEAK_TWO_SUIT:
            if longest == Suit.DIAMONDS:
                min_total = 7
            elif not am_vul and 5 <= e.hcp <= 9:
                min_suit = 0
            elif am_vul and 7 <= e.hcp <= 9:
                min_suit = min(min_suit, 2)
        if min_total <= e.hcp <= 10 and suit_hcp >= min_suit:
            return bid(2, longest,
                       why=f"Weak two: 6 {longest.to_char()}, "
                           f"{e.hcp} HCP, suit-HCP {suit_hcp}, "
                           f"{'vul' if am_vul else 'nvul'}")
        return None
    is_second_seat = (state is not None
                      and getattr(state, "consecutive_passes", 0) == 1
                      and getattr(state, "opener_seat", None) is None)
    fourth_seat = (state is not None and len(getattr(state, "bids", [])) == 3
                   and all(b.is_pass for _, b in state.bids))
    if (PRE3M_HONOURS and n == 7 and longest in (Suit.HEARTS, Suit.SPADES)
            and not is_second_seat and not fourth_seat and e.top5 is not None):
        hon = e.top5[longest]
        if 7 <= e.hcp <= 9 and hon >= 3:
            return bid(3, longest, why=f"Preempt: 7 {longest.to_char()}, {hon} honours, "
                                       f"{e.hcp} HCP")
        if (7 <= e.hcp <= 9 and hon == 2 and suit_hcp <= 2
                and (system is None or getattr(system, 'weak_two_majors', True))):
            return bid(2, longest, why=f"Weak two: 7 {longest.to_char()} "
                                       f"(two honours, suit-HCP {suit_hcp})")
    if (WEAK_TWO_SUIT and n == 7 and longest in (Suit.HEARTS, Suit.SPADES)
            and suit_hcp <= 3 and 5 <= e.hcp <= 6 and not is_second_seat
            and (system is None or getattr(system, 'weak_two_majors', True))):
        return bid(2, longest, why=f"Weak two: 7 {longest.to_char()} "
                                   f"(suit-HCP {suit_hcp}, too weak for three)")
    if n == 7:
        if is_second_seat:
            if e.hcp <= 5 and suit_hcp >= 5:
                return bid(3, longest,
                           why=f"2nd-seat preempt: 7 {longest.to_char()}, "
                               f"≤5 HCP, suit-HCP {suit_hcp}")
            return None
        if 5 <= e.hcp <= 9 and suit_hcp >= 4:
            return bid(3, longest,
                       why=f"Preempt: 7 {longest.to_char()}, suit-HCP {suit_hcp}")
    if n >= 8 and 4 <= e.hcp <= 8 and suit_hcp >= 3:
        if (TEXAS_MINOR8 and longest in (Suit.CLUBS, Suit.DIAMONDS) and system is not None
                and system.has("open.4minor.south_african_texas")):
            lv = 5 if TEXAS_MINOR8 == 1 else 3
            return bid(lv, longest, why=f"Preempt: 8+ {longest.to_char()} "
                                        f"(four of a minor is a transfer)")
        return bid(4, longest,
                   why=f"Preempt: 8+ {longest.to_char()}")
    return None

def _agreed_trump(state: 'AuctionState') -> Optional[Suit]:
    ctx = derive_context(state)
    if ctx.trump is not None:
        return ctx.trump.suit
    return ctx.fallback_last_suit


def _is_rkc_context(state: 'AuctionState', for_bid: 'Bid') -> bool:
    if not (for_bid.level == 4 and for_bid.suit == Suit.NOTRUMP):
        return False
    ctx = derive_context(state)
    if not ctx.last_4nt_is_rkc:
        return False
    side_bids = state.my_bids + state.partner_bids
    has_suit_bid = any(
        b.suit not in (None, Suit.NOTRUMP)
        and not b.is_pass and not b.is_double and not b.is_redouble
        for b in side_bids
    )
    return has_suit_bid


def _keycard_count(e: HandEval, trump: Optional[Suit],
                   system=None) -> int:
    n = sum(1 for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
            if e.has_ace.get(s, False))
    classic = bool(system) and system.has("slam.blackwood_classic")
    if not classic and trump is not None and e.has_king.get(trump, False):
        n += 1
    return n


def _has_trump_queen(e: HandEval, trump: Optional[Suit]) -> bool:
    if trump is None:
        return False
    if e.has_queen.get(trump, False):
        return True
    return e.suit_lengths.get(trump, 0) >= 5


def _rkc_response_levels(variant: str) -> dict:
    if variant == "classic":
        return {
            (0, False): (5, Suit.CLUBS),    (4, False): (5, Suit.CLUBS),
            (0, True):  (5, Suit.CLUBS),    (4, True):  (5, Suit.CLUBS),
            (1, False): (5, Suit.DIAMONDS), (1, True):  (5, Suit.DIAMONDS),
            (2, False): (5, Suit.HEARTS),   (2, True):  (5, Suit.HEARTS),
            (3, False): (5, Suit.SPADES),   (3, True):  (5, Suit.SPADES),
        }
    if variant == "0314":
        return {
            (0, False): (5, Suit.CLUBS),   (3, False): (5, Suit.CLUBS),
            (0, True):  (5, Suit.CLUBS),   (3, True):  (5, Suit.CLUBS),
            (1, False): (5, Suit.DIAMONDS),(4, False): (5, Suit.DIAMONDS),
            (1, True):  (5, Suit.DIAMONDS),(4, True):  (5, Suit.DIAMONDS),
        }
    return {
        (1, False): (5, Suit.CLUBS),   (4, False): (5, Suit.CLUBS),
        (1, True):  (5, Suit.CLUBS),   (4, True):  (5, Suit.CLUBS),
        (0, False): (5, Suit.DIAMONDS),(3, False): (5, Suit.DIAMONDS),
        (0, True):  (5, Suit.DIAMONDS),(3, True):  (5, Suit.DIAMONDS),
    }


RKC_TRUMP = os.environ.get("BIQ_RKC_TRUMP", "1") == "1"
KING_ASK_STEPS = os.environ.get("BIQ_KING_ASK_STEPS", "1") == "1"


def _rkc_trump(state: 'AuctionState', system=None) -> Optional[Suit]:
    if not RKC_TRUMP:
        return _agreed_trump(state)
    me, pd = state.seat, state.seat.partner()
    side = (me, pd)
    i4 = next((i for i, (s_, b) in enumerate(state.bids) if s_ in side
               and b.level == 4 and b.suit == Suit.NOTRUMP and not b.is_pass), len(state.bids))
    prior = state.bids[:i4]
    nat, last = [], None
    for i, (s_, b) in enumerate(prior):
        if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
            continue
        cheapest = 1 if last is None else (last[0] if _BID_RANK[b.suit] > _BID_RANK[last[1]]
                                           else last[0] + 1)
        if s_ in side and b.suit != Suit.NOTRUMP and not b.alert:
            nat.append((i, s_, b, b.level - cheapest))
        last = (b.level, b.suit)
    if not nat:
        return _agreed_trump(state)
    opp_bid = any(s_ not in side and not b.is_pass for s_, b in prior)
    first = next(((s_, b) for s_, b in prior if not b.is_pass), None)
    if (first is not None and first[0] == pd and not opp_bid
            and first[1].suit not in (None, Suit.NOTRUMP)
            and (first[1].level == 3
                 or (first[1].level == 2 and first[1].suit in (Suit.HEARTS, Suit.SPADES))
                 or (first[1].level == 2 and first[1].suit == Suit.DIAMONDS
                     and not _strong_club(system)))):
        mine = [b.suit for _, s_, b, _ in nat if s_ == me]
        raised = [b.suit for _, s_, b, _ in nat if s_ == pd and b.suit in mine]
        return raised[-1] if raised else first[1].suit
    ctx = derive_context(state)
    for k in range(len(nat) - 1, -1, -1):
        i, s_, b, jump = nat[k]
        seen_before = {x[2].suit for x in nat[:k]}
        partner_bids_ = [x[2] for x in nat[:k] if x[1] != s_]
        if (b.suit not in seen_before and partner_bids_ and b.level >= 3 and jump >= 1
                and (jump >= 2 or b.level == 4 or ctx.gf_established
                     or partner_bids_[-1].level >= 2)):
            return partner_bids_[-1].suit
    if ctx.trump is not None and ctx.trump.mechanism != TrumpMechanism.SPLINTER:
        return ctx.trump.suit
    cands, fit = {}, False
    for k, (i, s_, b, jump) in enumerate(nat):
        if b.suit not in cands:
            if b.level >= 4 and fit:
                continue
            cands[b.suit] = {"seats": set(), "n": 0, "last": i}
        c = cands[b.suit]
        c["seats"].add(s_)
        c["n"] += 1
        c["last"] = i
        fit = fit or len(c["seats"]) == 2
    if not cands:
        return _agreed_trump(state)
    return max(cands, key=lambda x: (len(cands[x]["seats"]), cands[x]["n"], cands[x]["last"]))


def _respond_to_rkc(state: 'AuctionState', e: HandEval, system) -> Bid:
    trump = _rkc_trump(state, system)
    keys = _keycard_count(e, trump, system)
    has_q = _has_trump_queen(e, trump)
    variant = getattr(system, "rkc_variant", "1430") or "1430"
    levels = _rkc_response_levels(variant)

    if variant == "classic":
        if (keys, has_q) in levels:
            lvl, suit = levels[(keys, has_q)]
            return bid(lvl, suit, alert=True,
                       why=f"Blackwood: {keys} aces")
        return bid(5, Suit.CLUBS, alert=True,
                   why=f"Blackwood: {keys} aces (fallback)")

    if keys in (2, 5):
        if has_q:
            return bid(5, Suit.SPADES, alert=True,
                       why=f"RKC {variant}: {keys} keys + trump queen")
        return bid(5, Suit.HEARTS, alert=True,
                   why=f"RKC {variant}: {keys} keys, no trump queen")

    if (keys, has_q) in levels:
        lvl, suit = levels[(keys, has_q)]
        return bid(lvl, suit, alert=True,
                   why=f"RKC {variant}: {keys} keycards")

    return bid(5, Suit.CLUBS, alert=True,
               why=f"RKC {variant}: {keys} keys (fallback)")


def _parse_rkc_response(response: 'Bid', variant: str) -> Tuple[Optional[int], Optional[bool]]:
    if variant == "classic":
        if response.suit == Suit.CLUBS and response.level == 5:
            return (0, None)
        if response.suit == Suit.DIAMONDS and response.level == 5:
            return (1, None)
        if response.suit == Suit.HEARTS and response.level == 5:
            return (2, None)
        if response.suit == Suit.SPADES and response.level == 5:
            return (3, None)
        return (None, None)
    if response.suit == Suit.CLUBS and response.level == 5:
        return (1, None) if variant == "1430" else (0, None)
    if response.suit == Suit.DIAMONDS and response.level == 5:
        return (0, None) if variant == "1430" else (1, None)
    if response.suit == Suit.HEARTS and response.level == 5:
        return (2, False)
    if response.suit == Suit.SPADES and response.level == 5:
        return (2, True)
    return (None, None)


def _resolve_rkc_keys(e: HandEval, state: 'AuctionState', resp: 'Bid',
                      variant: str, system=None) -> Tuple[int, Optional[bool]]:
    keys_lo, has_q = _parse_rkc_response(resp, variant)
    if keys_lo is None:
        return (0, has_q)
    if keys_lo == 2:
        return (2, has_q)

    partner = state.seat.partner()
    partner_first_was_pass = False
    partner_pre_bids = []
    seen_partner = False
    for s, b in state.bids:
        if b.level == 4 and b.suit == Suit.NOTRUMP and not b.is_pass:
            break
        if s != partner:
            continue
        if not seen_partner:
            seen_partner = True
            partner_first_was_pass = bool(b.is_pass)
        if not b.is_pass:
            partner_pre_bids.append(b)
    partner_opened = (state.opener_seat == partner)

    high_signal = partner_opened
    for b in partner_pre_bids:
        if (b.suit == Suit.NOTRUMP and b.level >= 2) or b.level >= 3:
            high_signal = True
            break
    if high_signal and system is not None and SLAM_RKC_LEARNED:
        from . import partner_model as PM
        ask = next((i for i, (s_, b) in enumerate(state.bids)
                    if s_ == state.seat and b.level == 4
                    and b.suit == Suit.NOTRUMP), None)
        if ask is not None:
            try:
                ctx = PM.context([PM.call_key(b) for _s, b in state.bids[:ask]],
                                 state.dealer.value, state.seat.value)
                pv = PM.lookup(ctx, PM.system_name(system))
            except Exception:
                pv = None
            if pv is not None and pv["hcp"][4] < {0: 11, 1: 15}.get(keys_lo, 99):
                return (keys_lo, has_q)
    if high_signal:
        return (keys_lo + 3, has_q)
    return (keys_lo, has_q)


def _asker_after_rkc(state: 'AuctionState', e: HandEval, system) -> Bid:
    variant = getattr(system, "rkc_variant", "1430") or "1430"
    trump = _rkc_trump(state, system)
    if trump is None:
        return passb(why="No trump fit detected — RKC fallback pass")
    partner_resp = state.partner_bids[-1] if state.partner_bids else None
    if partner_resp is None:
        return passb(why="RKC asker — no response yet?")

    my_ask = next((b for b in reversed(state.my_bids)
                   if b.level == 4 and b.suit == Suit.NOTRUMP), None)
    asked_for_partner = bool(my_ask is not None and my_ask.explanation
                             and "RKC: partner's" in my_ask.explanation)
    if derive_context(state).trump is None and not asked_for_partner:
        own = next((s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                Suit.CLUBS)
                    if e.suit_lengths.get(s, 0) >= 6
                    and e.suit_hcp.get(s, 0) >= 7
                    and s in state.suit_bid_by_me), None)
        if own is not None and own != trump:
            pk0, _pq0 = _resolve_rkc_keys(e, state, partner_resp, variant, system)
            tot = _keycard_count(e, own, system) + max(0, pk0 - 1)
            if tot >= 4 or (tot == 3 and _has_trump_queen(e, own)):
                cand = bid(6, own, why=f"Slam in my self-sufficient "
                                       f"{own.to_char()} (~{tot}/5 keys)")
            else:
                cand = bid(5, own, why=f"Off 2 keys — 5{own.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
            cand = bid(6, own, why=f"6{own.to_char()}: my self-sufficient suit")
            if _is_legal_bid(cand, state):
                return cand

    pk, pq = _resolve_rkc_keys(e, state, partner_resp, variant, system)
    my_keys = _keycard_count(e, trump, system)
    if variant == "classic":
        pa, _q = _parse_rkc_response(partner_resp, variant)
        pa = pa or 0
        if pa == 0 and my_keys == 0:
            pa = 4
        aces = my_keys + pa
        if aces <= 2:
            cand = bid(5, trump, why=f"Blackwood: off two aces ({aces}/4) - 5{trump.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
            return bid(6, trump, why=f"Blackwood: {aces}/4 aces, past 5{trump.to_char()}")
        if aces == 4 and trump in (Suit.HEARTS, Suit.SPADES):
            return bid(5, Suit.NOTRUMP, alert=True, why="Blackwood: all four aces - asking for kings")
        return bid(6, trump, why=f"Blackwood: {aces}/4 aces - small slam in {trump.to_char()}")
    if my_keys + pk > 5:
        keys_lo, _q = _parse_rkc_response(partner_resp, variant)
        if keys_lo is not None:
            pk = keys_lo
    total = my_keys + pk
    have_q = _has_trump_queen(e, trump) or (pq is True)

    if total <= 2:
        return bid(5, trump, why=f"Off ≥2 keys ({total}/5) — sign off in 5{trump.to_char()}")
    if total == 3 and not have_q:
        return bid(5, trump, why="Off 2 keys + queen missing — sign off in 5")

    partner_first = next((b.suit for s_, b in state.bids
                          if s_ == state.seat.partner() and not b.is_pass
                          and b.suit not in (None, Suit.NOTRUMP)), None)
    real_q = (e.has_queen.get(trump, False) or (pq is True)
              or (partner_first == trump and e.suit_lengths.get(trump, 0) >= 5))
    if total >= 5 and have_q and real_q:
        return bid(5, Suit.NOTRUMP, alert=True,
                   why=f"RKC {variant}: all {total}/5 keys + Q — asking for kings")

    if (RKC_QUEEN_ASK and total == 4 and not e.has_queen.get(trump, False) and pq is not True
            and trump in (Suit.HEARTS, Suit.SPADES) and partner_resp.level == 5
            and partner_resp.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and not (state.partner_bids and state.partner_bids[0].level == 3
                     and state.partner_bids[0].suit == trump)):
        step = Suit.DIAMONDS if partner_resp.suit == Suit.CLUBS else Suit.HEARTS
        if step != trump:
            cand = bid(5, step, alert=True, why=f"Trump-queen ask (4/5 keys, no {trump.to_char()} queen)")
            if _is_legal_bid(cand, state):
                return cand

    if total == 4:
        return bid(6, trump,
                   why=f"4/5 keys (off one) — small slam in {trump.to_char()}")

    return bid(6, trump,
               why=f"All 5 keys — small slam in {trump.to_char()}")


def _respond_to_king_ask(state: 'AuctionState', e: HandEval, system) -> Bid:
    trump = _rkc_trump(state, system)
    if trump is None:
        return passb(why="No trump — can't answer king-ask")
    side_kings = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                  if s != trump and e.has_king.get(s, False)]
    n_kings = len(side_kings)
    if (getattr(system, "rkc_variant", "") == "classic"):
        k = n_kings + bool(e.has_king.get(trump, False))
        if k == 4:
            return bid(6, Suit.NOTRUMP, alert=True, why="Blackwood 5NT: four kings")
        st = (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)[k]
        return bid(6, st, alert=st != trump, why=f"Blackwood 5NT: {k} king{'s' if k != 1 else ''}")
    if KING_ASK_STEPS:
        st = (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)[n_kings]
        return bid(6, st, alert=st != trump,
                   why=f"King-ask: {n_kings} side king{'s' if n_kings != 1 else ''} (step 6{st.to_char()})")
    if n_kings == 0:
        return bid(6, trump, why="King-ask: 0 side kings")
    if n_kings == 3:
        return bid(7, trump, why="King-ask: all 3 side kings → grand")
    rank_order = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES]
    for s in rank_order:
        if s in side_kings:
            return bid(6, s, alert=True,
                       why=f"King-ask: showing {s.to_char()} king "
                           f"({n_kings} total)")
    return bid(6, trump, why="King-ask: no side kings to show")


def _asker_after_king_response(state: 'AuctionState', e: HandEval, system) -> Bid:
    trump = _rkc_trump(state, system)
    if trump is None:
        return passb(why="No trump after king-ask")
    resp = state.partner_bids[-1] if state.partner_bids else None
    if resp is None:
        return passb()
    if KING_ASK_STEPS and resp.level == 6 and resp.suit not in (None, Suit.NOTRUMP):
        n = _BID_RANK[resp.suit]
        has_src = (e.suit_lengths.get(trump, 0) >= 5
                   or any(e.suit_lengths.get(x, 0) >= 5 and e.has_ace.get(x, False)
                          for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)))
        mine_k = sum(1 for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                     if x != trump and e.has_king.get(x, False))
        all_k = (n + mine_k >= 3) or not KING_GRAND_STRICT
        if getattr(system, "rkc_variant", "") == "classic":
            all_k = n + mine_k + bool(e.has_king.get(trump, False)) >= 4 or not KING_GRAND_STRICT
        if has_src and all_k and _keycard_count(e, trump, system) >= 2 and e.hcp >= 12:
            return bid(7, trump, why=f"{n} side king(s) + source of tricks → 7{trump.to_char()}")
        if resp.suit == trump:
            return passb(why=f"{n} side king(s), no clear source — small slam stands")
        for cand in (bid(6, trump, why=f"{n} side king(s), no clear source → 6{trump.to_char()}"),
                     bid(6, Suit.NOTRUMP, why=f"{n} side king(s), past 6{trump.to_char()} → 6NT")):
            if _is_legal_bid(cand, state):
                return cand
        return passb()
    if resp.level == 6 and resp.suit == trump:
        return passb(why="0 side kings — small slam stands")
    if resp.level == 7:
        return passb(why="Partner already at grand")
    has_source = (
        e.suit_lengths.get(trump, 0) >= 5
        or any(e.suit_lengths.get(s, 0) >= 5
               and e.has_ace.get(s, False)
               for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS))
    )
    if (has_source
            and _keycard_count(e, trump, system) >= 2
            and e.hcp >= 12):
        return bid(7, trump, why=f"Side king shown + source of tricks → 7{trump.to_char()}")
    return bid(6, trump, why=f"Side king shown but no clear source → 6{trump.to_char()}")


def _is_gerber_4c(state: 'AuctionState', for_bid: 'Bid') -> bool:
    if not (for_bid.level == 4 and for_bid.suit == Suit.CLUBS):
        return False
    ctx = derive_context(state)
    if not ctx.last_4c_is_gerber:
        return False
    return True


def _respond_to_gerber(state: 'AuctionState', e: HandEval, system) -> Bid:
    n_aces = sum(1 for s in (Suit.SPADES, Suit.HEARTS,
                              Suit.DIAMONDS, Suit.CLUBS)
                 if e.has_ace.get(s, False))
    if n_aces == 0 or n_aces == 4:
        return bid(4, Suit.DIAMONDS, alert=True,
                   why=f"Gerber: {n_aces} aces")
    if n_aces == 1:
        return bid(4, Suit.HEARTS, alert=True, why="Gerber: 1 ace")
    if n_aces == 2:
        return bid(4, Suit.SPADES, alert=True, why="Gerber: 2 aces")
    return bid(4, Suit.NOTRUMP, alert=True, why="Gerber: 3 aces")


def _asker_after_gerber(state: 'AuctionState', e: HandEval, system) -> Bid:
    resp = state.partner_bids[-1] if state.partner_bids else None
    if resp is None:
        return passb()
    if resp.level != 4 or resp.suit is None:
        return passb(why="Unexpected Gerber response")
    step = {Suit.DIAMONDS: 0, Suit.HEARTS: 1,
            Suit.SPADES: 2, Suit.NOTRUMP: 3}.get(resp.suit)
    if step is None:
        return passb(why="Non-step Gerber response")
    if step == 0 and e.hcp >= 16:
        partner_aces = 4
    elif step == 0:
        partner_aces = 0
    else:
        partner_aces = step
    my_aces = sum(1 for s in (Suit.SPADES, Suit.HEARTS,
                               Suit.DIAMONDS, Suit.CLUBS)
                  if e.has_ace.get(s, False))
    total = my_aces + partner_aces
    if total <= 2:
        return bid(4, Suit.NOTRUMP,
                   why=f"Gerber: only {total} aces — sign off in 4NT")
    if total == 3:
        if e.hcp >= 19:
            return bid(6, Suit.NOTRUMP,
                       why=f"Gerber: 3/4 aces, slam values")
        return bid(4, Suit.NOTRUMP,
                   why=f"Gerber: missing 1 ace + thin HCP")
    return bid(6, Suit.NOTRUMP, why="Gerber: all 4 aces — 6NT")


def _try_gerber_pipeline(state: 'AuctionState', e: HandEval,
                         system) -> Optional[Bid]:
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    last_mine = state.my_bids[-1] if state.my_bids else None
    if state.opp_overcalled and state.rho_bids:
        if not state.rho_bids[-1].is_pass:
            return None
    ctx = derive_context(state)
    if (ctx.last_4c_is_gerber
            and ctx.last_4c_bidder == state.seat.partner()
            and last_partner is not None
            and last_partner.level == 4
            and last_partner.suit == Suit.CLUBS):
        already_responded = False
        for s, b in state.bids:
            if b is last_partner:
                continue
            if s != state.seat:
                continue
            if b.is_pass or b.is_double or b.is_redouble:
                continue
            if b.level == 4 and b.suit in (Suit.DIAMONDS, Suit.HEARTS,
                                            Suit.SPADES, Suit.NOTRUMP):
                pre_gerber = True
                for ps, pb in state.bids:
                    if pb is last_partner:
                        pre_gerber = False
                        continue
                    if pb is b:
                        already_responded = not pre_gerber
                        break
        if not already_responded:
            return _respond_to_gerber(state, e, system)
    if (ctx.last_4c_is_gerber
            and ctx.last_4c_bidder == state.seat
            and last_partner is not None
            and last_partner.level == 4
            and last_partner.suit is not None
            and last_partner.suit != Suit.CLUBS):
        return _asker_after_gerber(state, e, system)
    return None


def _my_nt_range(state: 'AuctionState', system) -> Tuple[int, int]:
    one_min = getattr(system, "one_nt_min_hcp", 15) if system is not None else 15
    one_max = getattr(system, "one_nt_max_hcp", 17) if system is not None else 17
    two_min = getattr(system, "two_nt_min_hcp", 20) if system is not None else 20
    two_max = getattr(system, "two_nt_max_hcp", 21) if system is not None else 21
    mine = [b for b in state.my_bids if not b.is_pass and not b.is_double
            and not b.is_redouble and b.level]
    nts = [b for b in mine if b.suit == Suit.NOTRUMP]
    if not mine or not nts:
        return one_min, one_max
    last_nt = nts[-1]
    opened = (state.opening_bid is not None
              and state.opener_seat == state.seat)
    op = state.opening_bid
    if (SLAM_PREC_1C and system is not None and _strong_club(system)
            and op is not None and op.level == 1 and op.suit == Suit.CLUBS
            and state.opener_seat in (state.seat, state.seat.partner())):
        if not opened and mine[0] is last_nt:
            return {1: (8, 13), 2: (14, 16)}.get(last_nt.level, (17, 19))
        if opened:
            neg = bool(state.partner_bids) and (
                state.partner_bids[0].level == 1
                and state.partner_bids[0].suit == Suit.DIAMONDS)
            if last_nt.level == 1:
                return 16, 19
            if last_nt.level == 2:
                return (20, 24) if neg else (16, 19)
            return 19, 21
    if mine[0].suit == Suit.NOTRUMP or not opened:
        if last_nt.level >= 2 and mine[0].suit == Suit.NOTRUMP:
            return two_min, two_max
        return one_min, one_max
    if last_nt.level == 1:
        if one_max <= 14 and system is not None:
            return tuple(system.rebid_one_nt_range)
        return (12, 14) if one_min >= 14 else (15, 17)
    if one_max <= 14 and system is not None:
        return tuple(system.jump_rebid_two_nt_range)
    return 18, 19


def _try_quantitative_4nt_pipeline(state: 'AuctionState', e: HandEval,
                                   system) -> Optional[Bid]:
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    if last_partner is None:
        return None
    if not (last_partner.level == 4 and last_partner.suit == Suit.NOTRUMP):
        return None
    ctx = derive_context(state)
    if ctx.last_4nt_bidder != state.seat.partner():
        return None
    if not ctx.last_4nt_is_quantitative:
        return None
    my_nt = [b for b in state.my_bids
             if b.suit == Suit.NOTRUMP and not b.is_pass]
    if not my_nt:
        return None
    my_real = [b for b in state.my_bids if not b.is_pass]
    if (QUANT_POS_RANGE and system is not None and _strong_club(system)
            and state.opener_seat == state.seat.partner()
            and _is_call(state.opening_bid, 1, Suit.CLUBS)
            and len(my_real) >= 2 and not _is_call(my_real[0], 1, Suit.DIAMONDS)):
        five = any(n >= 5 for n in e.suit_lengths.values())
        if e.hcp >= 10 or (e.hcp == 9 and five):
            return bid(6, Suit.NOTRUMP, why=f"Accepting quantitative 4NT: {e.hcp} HCP "
                                            f"positive opposite the strong 1C")
        return passb(why=f"Declining quantitative 4NT: {e.hcp} HCP positive, minimum")
    nt_min, nt_max = _my_nt_range(state, system)
    midpoint = (nt_min + nt_max) / 2.0
    five = any(n >= 5 for n in e.suit_lengths.values())
    if e.hcp > midpoint or (e.hcp >= midpoint - 0.5 and five):
        return bid(6, Suit.NOTRUMP,
                   why=f"Accepting quantitative 4NT: max of NT range "
                       f"({e.hcp} HCP, {nt_min}-{nt_max})")
    return passb(why=f"Declining quantitative 4NT: min of NT range "
                     f"({e.hcp} HCP, {nt_min}-{nt_max})")


def _is_trump_quality_4d_ask(state: 'AuctionState',
                             for_bid: 'Bid') -> bool:
    if not (for_bid.level == 4 and for_bid.suit == Suit.DIAMONDS):
        return False
    trump = _agreed_trump(state)
    if trump not in (Suit.HEARTS, Suit.SPADES):
        return False
    if _trump_set_level(state) is None:
        return False
    bidder = None
    for s, b in state.bids:
        if b is for_bid:
            bidder = s
            break
    if bidder is None:
        return False
    my_cuebids, partner_cuebids = _cuebids_made_so_far(state, trump)
    if not partner_cuebids and not my_cuebids:
        return False
    if trump == Suit.DIAMONDS:
        return False
    if Suit.DIAMONDS in my_cuebids or Suit.DIAMONDS in partner_cuebids:
        return False
    return True


def _respond_to_trump_quality_ask(state: 'AuctionState', e: HandEval,
                                  system) -> Bid:
    trump = _agreed_trump(state)
    if trump is None:
        return passb()
    top_honours = sum(1 for f in (e.has_ace.get(trump, False),
                                   e.has_king.get(trump, False),
                                   e.has_queen.get(trump, False)) if f)
    trump_length = e.suit_lengths.get(trump, 0)
    solid = top_honours >= 2 or (top_honours >= 1 and trump_length >= 6)
    if solid:
        return bid(4, Suit.NOTRUMP, alert=True,
                   why=f"Trump-quality: solid ({top_honours} top "
                       f"honours, {trump_length} cards)")
    return bid(4, trump, alert=True,
               why=f"Trump-quality: poor ({top_honours} top honours, "
                   f"{trump_length} cards)")


def _try_asking_bid_pipeline(state: 'AuctionState', e: HandEval,
                             system) -> Optional[Bid]:
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    last_mine = state.my_bids[-1] if state.my_bids else None
    if state.opp_overcalled and state.rho_bids:
        if not state.rho_bids[-1].is_pass:
            return None
    if last_partner is not None and _is_trump_quality_4d_ask(state,
                                                              last_partner):
        if last_mine is None or last_mine.level < 4:
            return _respond_to_trump_quality_ask(state, e, system)
    return None


def _try_grand_slam_force_pipeline(state: 'AuctionState', e: HandEval,
                                   system) -> Optional[Bid]:
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    if last_partner is None:
        return None
    if not (last_partner.level == 5 and last_partner.suit == Suit.NOTRUMP):
        return None
    for s, b in state.bids:
        if b.level == 4 and b.suit == Suit.NOTRUMP and not b.is_pass:
            return None
    trump = _agreed_trump(state)
    if trump not in (Suit.HEARTS, Suit.SPADES):
        return None
    trump_set = _trump_set_level(state)
    if trump_set is None:
        return None
    top_honours = sum(1 for f in (e.has_ace.get(trump, False),
                                   e.has_king.get(trump, False),
                                   e.has_queen.get(trump, False)) if f)
    if top_honours >= 2:
        return bid(7, trump, alert=True,
                   why=f"GSF 5NT: {top_honours} of top 3 trump "
                       f"honours → 7{trump.to_char()}")
    return bid(6, trump, alert=True,
               why=f"GSF 5NT: only {top_honours} of top 3 trump "
                   f"honours → 6{trump.to_char()}")


QUEEN_ASK_ANSWER = os.environ.get("BIQ_QUEEN_ASK_ANSWER", "1") == "1"
RKC_VOID_ANSWER = os.environ.get("BIQ_RKC_VOID_ANSWER", "1") == "1"
RKC_ASKER_PLACES = os.environ.get("BIQ_RKC_ASKER_PLACES", "1") == "1"


def _answer_queen_ask(state: 'AuctionState', e: HandEval, system) -> Optional[Bid]:
    calls = [(s, b) for s, b in state.bids]
    if len(calls) < 6 or not all(b.is_pass for _, b in calls[-5::2]):
        return None
    ask, ans, rkc = calls[-2][1], calls[-4][1], calls[-6][1]
    if not (calls[-6][0] == state.seat.partner() and rkc.level == 4
            and rkc.suit == Suit.NOTRUMP and _is_rkc_context(state, rkc)):
        return None
    step = {Suit.CLUBS: Suit.DIAMONDS, Suit.DIAMONDS: Suit.HEARTS}
    if not (ans.level == 5 and ans.suit in step and ask.level == 5
            and ask.suit == step[ans.suit]):
        return None
    T = _rkc_trump(state, system)
    if T not in (Suit.HEARTS, Suit.SPADES) or T == ask.suit:
        return None
    if not e.has_queen.get(T, False):
        cand = bid(5, T, why=f"5{T.to_char()}: no trump queen (answer to the queen ask)")
    elif T == Suit.HEARTS:
        cand = bid(5, Suit.SPADES, alert=True, why="5S: trump queen (answer to the queen ask)")
    elif _keycard_count(e, T, system) == 0:
        cand = bid(5, T, why=f"5{T.to_char()}: trump queen but no keycard")
    else:
        cand = bid(5, Suit.NOTRUMP, alert=True, why="5NT: trump queen (answer to the queen ask)")
    return cand if _is_legal_bid(cand, state) else None


def _try_rkc_pipeline(state: 'AuctionState', e: HandEval, system) -> Optional[Bid]:
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    last_mine = state.my_bids[-1] if state.my_bids else None

    if state.bids and not (state.bids[-1][1].is_pass
                           or state.bids[-1][1].is_double):
        return None

    if last_partner is not None and _is_rkc_context(state, last_partner):
        if not last_mine or last_mine.level < 4 \
                or (last_mine.level == 4 and last_mine.suit != Suit.NOTRUMP):
            return _respond_to_rkc(state, e, system)

    if (RKC_ASKER_PLACES and last_partner is not None and last_partner.level >= 6
            and last_partner.suit is not None and last_mine is not None):
        i4 = next((i for i, (s_, b) in enumerate(state.bids)
                   if s_ == state.seat.partner() and b.level == 4
                   and b.suit == Suit.NOTRUMP and not b.is_pass), None)
        if (i4 is not None and _is_rkc_context(state, state.bids[i4][1])
                and any(s_ == state.seat and not b.is_pass for s_, b in state.bids[i4 + 1:])
                and not any(s_ not in (state.seat, state.seat.partner()) and not b.is_pass
                            for s_, b in state.bids[i4 + 1:])):
            return passb(why="Partner placed the slam after my keycard answer")

    if QUEEN_ASK_ANSWER:
        sub = _answer_queen_ask(state, e, system)
        if sub is not None:
            return sub

    mb, pb_ = state.my_bids, state.partner_bids
    if (RKC_QUEEN_ASK and len(mb) >= 2 and len(pb_) >= 2
            and mb[-2].level == 4 and mb[-2].suit == Suit.NOTRUMP
            and pb_[-2].level == 5 and pb_[-2].suit in (Suit.CLUBS, Suit.DIAMONDS)
            and mb[-1].level == 5
            and mb[-1].suit == (Suit.DIAMONDS if pb_[-2].suit == Suit.CLUBS else Suit.HEARTS)
            and _is_rkc_context(state, mb[-2])):
        T = _rkc_trump(state, system)
        if T in (Suit.HEARTS, Suit.SPADES) and T != mb[-1].suit:
            if last_partner.level == 5 and last_partner.suit == T:
                return passb(why=f"No trump queen: stop in 5{T.to_char()}")
            if last_partner.level == 5 and last_partner.suit in (Suit.SPADES, Suit.NOTRUMP):
                cand = bid(6, T, why=f"Trump queen shown: 6{T.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand
            if last_partner.level >= 6:
                return passb(why="Partner placed the slam after my queen ask")

    if last_mine is not None and _is_rkc_context(state, last_mine):
        if last_partner is not None and last_partner.level == 5 \
                and last_partner.suit in (Suit.CLUBS, Suit.DIAMONDS,
                                          Suit.HEARTS, Suit.SPADES):
            return _asker_after_rkc(state, e, system)

    if (RKC_VOID_ANSWER and last_mine is not None and _is_rkc_context(state, last_mine)
            and last_partner is not None
            and ((last_partner.level == 5 and last_partner.suit == Suit.NOTRUMP)
                 or (last_partner.level == 6
                     and last_partner.suit not in (None, Suit.NOTRUMP)))):
        T = _rkc_trump(state, system)
        if T is not None and T != Suit.NOTRUMP and last_partner.suit != T:
            cand = bid(6, T, why=f"6{T.to_char()}: partner's void-showing answer to 4NT")
            if _is_legal_bid(cand, state):
                return cand

    if (last_partner is not None and last_partner.level == 5
            and last_partner.suit == Suit.NOTRUMP):
        if _rkc_trump(state, system) is not None and last_mine is not None \
                and last_mine.level == 5:
            return _respond_to_king_ask(state, e, system)

    if (last_mine is not None and last_mine.level == 5
            and last_mine.suit == Suit.NOTRUMP):
        if last_partner is not None and last_partner.level in (6, 7):
            return _asker_after_king_response(state, e, system)

    return None

CUE_RANK_FIX = os.environ.get("BIQ_CUE_RANK_FIX", "1") == "1"
C2_CONT_SECOND = os.environ.get("BIQ_2C_CONT_SECOND", "1") == "1"
CUE_TRY_FIX = os.environ.get("BIQ_CUE_TRY_FIX", "1") == "1"
_CUEBID_SUIT_RANK = {Suit.CLUBS: 0, Suit.DIAMONDS: 1,
                     Suit.HEARTS: 2, Suit.SPADES: 3,
                     Suit.NOTRUMP: 4}


def _first_round_controls(e: 'HandEval') -> set:
    out = set()
    for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
        if e.has_ace.get(s, False):
            out.add(s)
        elif e.suit_lengths.get(s, 0) == 0:
            out.add(s)
    return out


def _second_round_controls(e: 'HandEval') -> set:
    out = set()
    for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
        if e.has_king.get(s, False) and not e.has_ace.get(s, False):
            out.add(s)
        elif e.suit_lengths.get(s, 0) == 1:
            out.add(s)
    return out


def _trump_set_level(state: 'AuctionState') -> Optional[Tuple[int, Suit]]:
    t = derive_context(state).trump
    if t is None:
        return None
    return (t.level, t.suit)


def _cuebids_made_so_far(state: 'AuctionState',
                         trump: Suit) -> Tuple[List[Suit], List[Suit]]:
    ctx = derive_context(state)
    partner = state.seat.partner()
    my_cuebids = list(ctx.controls_shown.get(state.seat, []))
    partner_cuebids = list(ctx.controls_shown.get(partner, []))
    return my_cuebids, partner_cuebids


def _cheapest_cuebid(trump: Suit, last_level: int, last_suit: Optional[Suit],
                     candidate_suits: set,
                     excluded: set) -> Optional[Tuple[int, Suit]]:
    pool = {s for s in candidate_suits
            if s != trump
            and s != Suit.NOTRUMP
            and s not in excluded}
    if not pool:
        return None
    if CUE_RANK_FIX:
        last_rank = _CUEBID_SUIT_RANK.get(last_suit, -1) if last_suit is not None else -1
    else:
        last_rank = _CUEBID_SUIT_RANK.get(last_suit, -1) if last_suit else -1
    for level in (last_level, last_level + 1):
        if level < 1 or level > 7:
            continue
        for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
            if s not in pool:
                continue
            if level == last_level:
                if _CUEBID_SUIT_RANK[s] <= last_rank:
                    continue
            if level > 4:
                continue
            return (level, s)
    return None


def _game_try_spot(state: 'AuctionState', system) -> Optional[Tuple[Suit, Suit, bool]]:
    mine = [b for b in state.my_bids if not (b.is_pass or b.is_double or b.is_redouble)]
    his = [b for b in state.partner_bids if not (b.is_pass or b.is_double or b.is_redouble)]
    if len(his) != 2 or his[0].level != 1 or his[0].suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    M, T = his[0].suit, his[1].suit
    if his[1].level != 3 or T in (None, Suit.NOTRUMP) or _BID_RANK[T] >= _BID_RANK[M]:
        return None
    if mine == [] or not _is_call(mine[-1], 2, M):
        return None
    if len(mine) == 1 and state.opener_seat == state.seat.partner():
        return (M, T, True)
    if (len(mine) == 2 and state.opener_seat == state.seat
            and not (_strong_club(system) and _is_call(mine[0], 1, Suit.CLUBS))):
        return (M, T, False)
    return None


def _try_cuebid_pipeline(state: 'AuctionState', e: 'HandEval',
                         system) -> Optional[Bid]:
    ctx = derive_context(state)
    if ctx.trump is None:
        return None
    if ctx.trump.suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    trump = ctx.trump.suit
    if ctx.last_4nt_bidder is not None:
        return None
    spot = _game_try_spot(state, system) if CUE_TRY_FIX else None
    if spot is not None:
        M, T, raiser = spot
        if not raiser:
            return None
        if e.hcp >= 9 or (e.hcp >= 7 and e.suit_lengths[T] <= 1):
            return bid(4, M, why=f"4{M.to_char()}: accept partner's game try in {T.to_char()}")
        c = bid(3, M, why=f"3{M.to_char()}: decline partner's game try in {T.to_char()}")
        return c if _is_legal_bid(c, state) else None
    for s, b in state.bids:
        if b.level >= 5 and not b.is_pass:
            return None
    partner = state.seat.partner()
    my_cuebids = list(ctx.controls_shown.get(state.seat, []))
    partner_cuebids = list(ctx.controls_shown.get(partner, []))
    if not partner_cuebids:
        return None
    last_partner = state.partner_bids[-1] if state.partner_bids else None
    if last_partner is None or last_partner.suit in (None, Suit.NOTRUMP,
                                                     trump):
        return None
    last_natural = None
    for s, b in reversed(state.bids):
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        last_natural = b
        break
    if last_natural is None:
        return None
    excluded = set(my_cuebids) | set(partner_cuebids)
    fr = _first_round_controls(e)
    new_fr = fr - excluded
    cuebid = _cheapest_cuebid(trump, last_natural.level,
                              last_natural.suit, new_fr, excluded)
    if cuebid is not None:
        lvl, suit = cuebid
        return bid(lvl, suit, alert=True,
                   why=f"Cuebid: first-round control in "
                       f"{suit.to_char()} (Italian style, trump "
                       f"{trump.to_char()})")
    total_cuebids = len(my_cuebids) + len(partner_cuebids)
    op_bid = state.opening_bid
    after_strong_2c = (op_bid is not None
                       and op_bid.level == 2
                       and op_bid.suit == Suit.CLUBS
                       and op_bid.alert)
    hcp_threshold_4nt = 6 if after_strong_2c else 11
    if RKC_CUE_GATE and not after_strong_2c:
        from . import auction_context as _actx
        sysm = _actx._CURRENT_SYSTEM
        if e.hcp < 15 or e.hcp + (_partner_floor_hcp if PM_GAME else _partner_min_hcp)(state, sysm) < 27:
            hcp_threshold_4nt = 99
    if total_cuebids >= 2 and e.hcp >= hcp_threshold_4nt:
        if last_natural.level <= 4:
            if (last_natural.level < 4
                    or (last_natural.level == 4
                        and _CUEBID_SUIT_RANK.get(last_natural.suit, -1)
                            < _CUEBID_SUIT_RANK[Suit.NOTRUMP])):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC after cuebid exchange "
                               f"(trump {trump.to_char()})")
    if last_natural.level < 4 or (last_natural.level == 4
                                  and _CUEBID_SUIT_RANK.get(
                                      last_natural.suit, -1)
                                  < _CUEBID_SUIT_RANK[trump]):
        return bid(4, trump,
                   why=f"4{trump.to_char()}: no more first-round "
                       f"controls to show after partner's cuebid")
    return None


def _maybe_initiate_cuebid(state: 'AuctionState', e: 'HandEval',
                           trump: Suit) -> Optional[Bid]:
    if trump not in (Suit.HEARTS, Suit.SPADES):
        return None
    ctx = derive_context(state)
    if ctx.trump is None or ctx.trump.suit != trump:
        return None
    if ctx.trump.mechanism == TrumpMechanism.JACOBY_2NT:
        return None
    fr = _first_round_controls(e)
    fr.discard(trump)
    if not fr:
        return None
    last_natural = None
    for _s, b in reversed(state.bids):
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        last_natural = b
        break
    if last_natural is None:
        return None
    cuebid = _cheapest_cuebid(trump, last_natural.level,
                              last_natural.suit, fr, excluded=set())
    if cuebid is None:
        return None
    lvl, suit = cuebid
    return bid(lvl, suit, alert=True,
               why=f"Cuebid: 1st-round control in {suit.to_char()} "
                   f"(Italian, trump {trump.to_char()})")

def _is_legal_bid(b: Bid, state: AuctionState) -> bool:
    if b is None or b.is_pass:
        return True
    last_seat, last = next(((s_, x) for s_, x in reversed(state.bids)
                            if not x.is_pass), (None, None))
    theirs = (last_seat is not None
              and last_seat.is_ns() != state.seat.is_ns())
    if b.is_double:
        return (last is not None and theirs
                and not last.is_double and not last.is_redouble)
    if b.is_redouble:
        return last is not None and theirs and last.is_double
    if b.suit is None:
        return False
    if b.level < 1 or b.level > 7:
        return False
    last_suit = next((x for _s, x in reversed(state.bids)
                      if not x.is_pass and not x.is_double
                      and not x.is_redouble), None)
    if last_suit is None:
        return True
    if b.level > last_suit.level:
        return True
    if b.level == last_suit.level:
        return _BID_RANK[b.suit] > _BID_RANK[last_suit.suit]
    return False


def _partnership_has_reached_game(state: AuctionState) -> bool:
    for b in state.my_bids + state.partner_bids:
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.suit is None:
            continue
        if b.level >= 6:
            return True
        if b.suit == Suit.NOTRUMP and b.level >= 3:
            return True
        if b.suit in (Suit.HEARTS, Suit.SPADES) and b.level >= 4:
            return True
        if b.suit in (Suit.CLUBS, Suit.DIAMONDS) and b.level >= 5:
            return True
    return False


def _is_partner_signoff_in_game(state: AuctionState) -> bool:
    if not state.partner_bids:
        return False
    pl = state.partner_bids[-1]
    if pl.is_pass or pl.is_double or pl.is_redouble:
        return False
    if pl.suit is None:
        return False
    if pl.suit == Suit.NOTRUMP and pl.level >= 3:
        return True
    if pl.suit in (Suit.HEARTS, Suit.SPADES) and pl.level >= 4:
        return True
    if pl.suit in (Suit.CLUBS, Suit.DIAMONDS) and pl.level >= 5:
        return True
    return False


LAW_TIGHT = os.environ.get("BIQ_LAW_TIGHT", "1") == "1"
LAW_OVC_RAISE = os.environ.get("BIQ_LAW_OVC_RAISE", "0") == "1"
LATE_TOX = os.environ.get("BIQ_LATE_TOX", "0") == "1"
LAW_NO_SAVE_OVER_3NT = os.environ.get("BIQ_LAW_NO_SAVE_OVER_3NT", "0") == "1"


def _law_competitive_bid(state, e) -> Optional[Tuple[int, Suit]]:
    if state.opening_bid is None:
        return None
    our_trump = None
    partner_min_trumps = 0
    if (state.opener_seat == state.seat
            and state.opening_bid.suit in (Suit.HEARTS, Suit.SPADES)
            and state.partner_bids):
        first_pb = state.partner_bids[0]
        if (first_pb.suit == state.opening_bid.suit
                and not first_pb.is_pass):
            our_trump = state.opening_bid.suit
            if first_pb.level == 2:
                partner_min_trumps = 3
            elif first_pb.level == 3:
                partner_min_trumps = 4
            elif first_pb.level == 4:
                partner_min_trumps = 5
            else:
                return None
    elif (state.opener_seat == state.seat.partner()
            and state.opening_bid.suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids):
        my_first = state.my_bids[0]
        if (my_first.suit == state.opening_bid.suit
                and not my_first.is_pass):
            our_trump = state.opening_bid.suit
            partner_min_trumps = 4
    case_c = False
    if (our_trump is None
            and e.hcp <= 11
            and state.opener_seat is not None
            and state.opener_seat not in (state.seat, state.seat.partner())):
        for pb in state.partner_bids:
            if pb.is_pass or pb.suit not in (Suit.HEARTS, Suit.SPADES):
                continue
            if LAW_TIGHT:
                i_pb = next(i for i, (s_, b_) in enumerate(state.bids) if b_ is pb)
                mine_before = [b_ for s_, b_ in state.bids[:i_pb]
                               if s_ == state.seat and not b_.is_pass]
                if mine_before and mine_before[-1].is_double:
                    break
            if e.suit_lengths.get(pb.suit, 0) >= 4:
                our_trump = pb.suit
                partner_min_trumps = 5
                case_c = True
                if LAW_OVC_RAISE:
                    i_pb = next(i for i, (s_, b_) in enumerate(state.bids) if b_ is pb)
                    if any(s_ == state.seat and b_.suit == pb.suit and not b_.is_pass
                           and not b_.is_double and not b_.is_redouble
                           for s_, b_ in state.bids[:i_pb]):
                        partner_min_trumps = 3 if pb.level <= 2 else 4
            break
    if our_trump is None:
        return None
    my_trumps = e.suit_lengths.get(our_trump, 0)
    combined = my_trumps + partner_min_trumps
    opp_level = 0
    opp_bid_recent = False
    for _seat, b in state.bids:
        if _seat == state.seat or _seat == state.seat.partner():
            continue
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.suit is None:
            continue
        if b.level > opp_level:
            opp_level = b.level
    if opp_level == 0:
        return None
    for _seat, b in reversed(state.bids):
        if b.is_pass:
            continue
        if _seat in (state.seat, state.seat.partner()):
            return None
        opp_bid_recent = True
        if (LAW_TIGHT and b.suit == Suit.NOTRUMP and b.level != 2
                and (b.level == 1 or LAW_NO_SAVE_OVER_3NT)):
            return None
        break
    if not opp_bid_recent:
        return None
    margin = 7 if case_c else 6
    if combined < opp_level + margin:
        return None
    if my_trumps < (4 if case_c else 3):
        return None
    next_level = opp_level + 1
    if our_trump in (Suit.HEARTS, Suit.SPADES) and next_level > 4:
        return None
    if our_trump in (Suit.CLUBS, Suit.DIAMONDS) and next_level > 5:
        return None
    if LAW_NO_4 and (next_level >= 4 or e.hcp <= 2):
        return None
    our_highest = 0
    for _seat, b in state.bids:
        if _seat not in (state.seat, state.seat.partner()):
            continue
        if b.is_pass or b.suit != our_trump:
            continue
        if b.level > our_highest:
            our_highest = b.level
    if next_level <= our_highest:
        return None
    if LAW_ONCE:
        pi = next((i for i, (s_, b_) in enumerate(state.bids)
                   if s_ == state.seat.partner() and b_.suit == our_trump), None)
        mine_after = ([b_ for s_, b_ in state.bids[pi + 1:] if s_ == state.seat]
                      if pi is not None else [])
        if any(b_.is_pass or b_.suit == our_trump for b_ in mine_after):
            return None
        if state.opener_seat == state.seat and e.singletons + e.voids == 0:
            return None
    return (next_level, our_trump)


def _our_side_opened_strong_2c(state: AuctionState, system) -> bool:
    op = state.opening_bid
    if op is None or op.is_pass:
        return False
    if not (op.level == 2 and op.suit == Suit.CLUBS):
        return False
    os = state.opener_seat
    if os is None or state.seat is None:
        return False
    if os != state.seat and os != state.seat.partner():
        return False
    name = getattr(system, "name", "") or ""
    if "Precision" in name or "P90" in name:
        return False
    if _benjamin(system) and not getattr(state, "_benj_gf", False):
        return False
    return True


def _partner_was_forcing(state: AuctionState) -> bool:
    if not state.partner_bids:
        return False
    pl = state.partner_bids[-1]
    if pl.is_pass or pl.is_double or pl.is_redouble:
        return False
    op = state.opening_bid
    if op is None:
        return False
    from . import auction_context as _ac
    _sys = getattr(_ac, "_CURRENT_SYSTEM", None)
    if (NFB_NOT_FORCING and _sys is not None and hasattr(_sys, "has")
            and _sys.has("comp.negative_free_bids")
            and state.opener_seat == state.seat and len(state.partner_bids) >= 1
            and len([b for b in state.partner_bids if not b.is_pass]) == 1
            and pl.level == 2 and pl.suit not in (None, Suit.NOTRUMP)
            and state.opp_overcalled
            and op.level == 1 and op.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)):
        return False
    if (NT1_JUMPS and state.opener_seat == state.seat
            and op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.partner_bids) == 1 and pl.level == 3
            and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)):
        return False

    if (WEAK2_NEW_FORCING and state.opener_seat == state.seat and op.level == 2
            and op.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) and not op.alert
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1
            and pl.suit not in (None, Suit.NOTRUMP, op.suit) and pl.level <= 3
            and not (pl.level == 3 and pl.suit in (Suit.HEARTS, Suit.SPADES)
                     and False)
            and not any(not b.is_pass for b in state.rho_bids + state.lho_bids)):
        return True

    if (state.opener_seat == state.seat and op.level == 2
            and op.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) == 1 and pl.level == 2 and pl.suit == Suit.NOTRUMP
            and len([b for b in state.partner_bids if not b.is_pass]) == 1
            and not any(not b.is_pass for b in state.rho_bids + state.lho_bids)):
        return True

    no_interference = not state.rho_bids and not state.lho_bids
    ctx = derive_context(state)
    if ctx.gf_established and no_interference:
        if not _partnership_has_reached_game(state):
            if not _is_partner_signoff_in_game(state):
                return True
    if (ctx.gf_established
            and state.opener_seat == state.seat
            and not _partnership_has_reached_game(state)
            and not _is_partner_signoff_in_game(state)):
        return True

    if (len(state.partner_bids) >= 2
            and pl.level == 2
            and pl.suit is not None
            and pl.suit != Suit.NOTRUMP
            and state.partner_bids[0].suit is not None
            and state.partner_bids[0].suit != Suit.NOTRUMP
            and pl.level > state.partner_bids[0].level
            and _BID_RANK[pl.suit] > _BID_RANK[state.partner_bids[0].suit]
            and pl.suit not in state.suit_bid_by_me
            and not (REVERSE_STRICT and (len(state.partner_bids) != 2
                                         or (state.my_bids and state.my_bids[0].is_double)))
            and not (REV_MY_PASS and _sys is not None and _strong_club(_sys)
                     and all(b.is_pass for b in state.my_bids))
            and not (FORCING_FIXES and state.opener_seat != state.seat.partner()
                     and not (state.opener_seat == state.seat
                              and state.opening_bid is not None
                              and state.opening_bid.level == 1
                              and state.opening_bid.suit == Suit.CLUBS
                              and state.opening_bid.alert))):
        return True

    if (pl.alert and pl.level >= 3
            and pl.suit is not None
            and pl.suit != Suit.NOTRUMP
            and (op.suit is None or pl.suit != op.suit)
            and pl.suit not in [b.suit for b in state.partner_bids[:-1]
                                if b.suit is not None]):
        partner = state.seat.partner()
        pl_idx = None
        for i in range(len(state.bids) - 1, -1, -1):
            sb_seat, sb = state.bids[i]
            if sb_seat == partner and not sb.is_pass:
                pl_idx = i
                break
        highest_lvl, highest_suit = 0, None
        if pl_idx is not None:
            for _seat, b in state.bids[:pl_idx]:
                if b.is_pass or b.is_double or b.is_redouble:
                    continue
                if b.suit is None:
                    continue
                if (b.level > highest_lvl
                        or (b.level == highest_lvl
                            and highest_suit is not None
                            and _BID_RANK[b.suit] > _BID_RANK[highest_suit])):
                    highest_lvl, highest_suit = b.level, b.suit
        if highest_suit is None:
            cheapest = 1
        elif _BID_RANK[pl.suit] > _BID_RANK[highest_suit]:
            cheapest = highest_lvl
        else:
            cheapest = highest_lvl + 1
        if pl.level >= cheapest + 1:
            return True

    if (state.opener_seat == state.seat.partner()
            and len(state.partner_bids) == 2
            and pl.suit is not None
            and pl.suit != Suit.NOTRUMP
            and op is not None
            and op.suit is not None
            and op.suit != Suit.NOTRUMP
            and pl.suit != op.suit
            and len(state.my_bids) == 1
            and state.my_bids[0].suit is not None
            and pl.suit != state.my_bids[0].suit):
        partner = state.seat.partner()
        pl_idx = None
        for i in range(len(state.bids) - 1, -1, -1):
            sb_seat, sb = state.bids[i]
            if sb_seat == partner and not sb.is_pass:
                pl_idx = i
                break
        highest_lvl, highest_suit = 0, None
        if pl_idx is not None:
            for _seat, b in state.bids[:pl_idx]:
                if b.is_pass or b.is_double or b.is_redouble:
                    continue
                if b.suit is None:
                    continue
                if (b.level > highest_lvl
                        or (b.level == highest_lvl
                            and highest_suit is not None
                            and _BID_RANK[b.suit] > _BID_RANK[highest_suit])):
                    highest_lvl, highest_suit = b.level, b.suit
        if highest_suit is None:
            cheapest = 1
        elif _BID_RANK[pl.suit] > _BID_RANK[highest_suit]:
            cheapest = highest_lvl
        else:
            cheapest = highest_lvl + 1
        if pl.level >= cheapest + 1:
            if not _partnership_has_reached_game(state):
                if not _is_partner_signoff_in_game(state):
                    return True

    if (FORCED_NT_FIRST and state.opener_seat == state.seat
            and len(state.partner_bids) >= 2 and len(state.my_bids) >= 2
            and pl.level == 3 and pl.suit not in (None, Suit.NOTRUMP)
            and pl.suit not in state.suit_bid_by_me
            and pl.suit not in [b.suit for b in state.partner_bids[:-1]]
            and not state.rho_bids and not state.lho_bids
            and op.suit != Suit.NOTRUMP
            and not _partner_is_passed_hand(state)
            and not _partnership_has_reached_game(state)):
        return True

    if (state.opener_seat == state.seat
            and op.level == 1
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and len(state.partner_bids) == 1
            and pl.alert
            and pl.level == 2
            and pl.suit == op.suit):
        if not _partnership_has_reached_game(state):
            return True

    return False


def _slam_already_explored(state: AuctionState) -> bool:
    for _s, b in state.bids:
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.level >= 5:
            return True
        if b.level == 4 and b.suit == Suit.NOTRUMP:
            return True
    return False


def _strong_club(system) -> bool:
    return getattr(system, "strong_open_call", "2C") == "1C"


def _their_system(seat: Seat, system):
    from . import side_systems
    return side_systems.opponents_of(seat, system)

STRONG_TWOS = os.environ.get("BIQ_STRONG_TWOS", "1") == "1"
ACOL_S2_LIMITS = os.environ.get("BIQ_ACOL_S2_LIMITS", "1") == "1"
ACOL_1NT_RANGE = os.environ.get("BIQ_ACOL_1NT_RANGE", "1") == "1"
ACOL_LONG_MINOR = os.environ.get("BIQ_ACOL_LONG_MINOR", "1") == "1"
ACOL_4441 = os.environ.get("BIQ_ACOL_4441", "1") == "1"
S2_SPLINTER = os.environ.get("BIQ_S2_SPLINTER", "1") == "1"
S2_3NT_FLAT = os.environ.get("BIQ_S2_3NT_FLAT", "1") == "1"
S2_NO_NET = os.environ.get("BIQ_S2_NO_NET", "1") == "1"
ACOL_IJO = os.environ.get("BIQ_ACOL_IJO", "1") == "1"
S2_OVERCALLS = os.environ.get("BIQ_S2_OVERCALLS", "1") == "1"
S2_RESPONSES = os.environ.get("BIQ_S2_RESPONSES", "1") == "1"
TWO_SUITER_GATE = os.environ.get("BIQ_TWO_SUITER_GATE", "1") == "1"
WEAK_NT_DOUBLE = os.environ.get("BIQ_WEAK_NT_DOUBLE", "1") == "1"
ACOL_ADVANCES = os.environ.get("BIQ_ACOL_ADVANCES", "1") == "1"
NTX_ONCE = os.environ.get("BIQ_NTX_ONCE", "1") == "1"
NAT_1NT_COMP = os.environ.get("BIQ_NAT_1NT_COMP", "1") == "1"


def _ijo(system) -> bool:
    return ACOL_IJO and not any(c.startswith("def.weak_jump_overcalls")
                                for c in getattr(system, "conventions", ()))
NAT_NT_ANSWERS = os.environ.get("BIQ_NAT_NT_ANSWERS", "1") == "1"
_S2_MAJORS = (Suit.HEARTS, Suit.SPADES)


def _strong_two(op, system) -> bool:
    if not STRONG_TWOS or op is None or system is None or op.level != 2 or op.is_pass:
        return False
    if isinstance(system, str):
        from .bidding_systems import get_system
        system = get_system(system)
    if op.suit == Suit.DIAMONDS:
        return bool(getattr(system, "strong_two_diamonds", False))
    if op.suit in _S2_MAJORS:
        return bool(getattr(system, "strong_two_majors", False))
    return False


def _strong_two_open(e: HandEval, system) -> Optional[Bid]:
    if not STRONG_TWOS or system is None:
        return None
    if not (18 <= e.hcp < getattr(system, "strong_open_min_hcp", 23)):
        return None
    longest = max(e.suit_lengths.values())
    cands = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS)
             if e.suit_lengths[s] >= 6 and e.suit_lengths[s] == longest
             and _strong_two(bid(2, s), system)]
    if not cands:
        return None
    s = cands[0]
    if ACOL_S2_LIMITS:
        aces = sum(1 for x in e.has_ace.values() if x)
        to_2c = (e.hcp >= 21 and e.playing_tricks >= 8 or e.hcp >= 22
                 or e.hcp == 20 and (e.playing_tricks >= 10
                                     or e.playing_tricks >= 8 and aces >= 3)
                 or e.playing_tricks >= 11)
    else:
        to_2c = e.hcp >= 22 or (e.hcp >= 20 and e.playing_tricks >= 8)
    if to_2c:
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Strong 2C: {e.hcp} HCP, {e.playing_tricks:g} playing tricks "
                       f"(too strong for a strong two)")
    return bid(2, s, why=f"Strong two: {e.suit_lengths[s]} {s.to_char()}, {e.hcp} HCP "
                         f"(18-21, forcing one round)")


def _s2_opp_acted(state) -> bool:
    us = (state.seat, state.seat.partner())
    return any(s not in us and not b.is_pass for s, b in state.bids)


def _s2_side_suit(e: HandEval, M: Suit) -> Optional[Suit]:
    best = None
    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if s == M:
            continue
        n = e.suit_lengths[s]
        if n >= 5 or (n == 4 and s in _S2_MAJORS):
            if best is None or n > e.suit_lengths[best]:
                best = s
    return best


def _s2_try(cand: Bid, state) -> Optional[Bid]:
    return cand if _is_legal_bid(cand, state) else None


def _strong_two_auction(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if not _strong_two(op, system) or state.opener_seat not in (state.seat, state.seat.partner()):
        return None
    M = op.suit
    major = M in _S2_MAJORS
    hcp = e.hcp
    fit = e.suit_lengths[M]
    mine, his = state.my_bids, state.partner_bids
    contested = _s2_opp_acted(state)

    if state.opener_seat == state.seat.partner():
        if not mine and len(his) == 1:
            if contested:
                if fit >= 3 and hcp >= 4:
                    lvl = _cheapest_level_over_auction(state, M)
                    if lvl <= (4 if major else 5):
                        c = _s2_try(bid(lvl, M, why=f"Support for partner's strong two "
                                                    f"({fit} trumps, {hcp} HCP)"), state)
                        if c:
                            return c
                if hcp >= 8:
                    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
                        if s != M and e.suit_lengths[s] >= 5 and e.suit_hcp[s] >= 3 \
                                and s not in state.suit_bid_by_opps:
                            lvl = _cheapest_level_over_auction(state, s)
                            if lvl <= 3:
                                c = _s2_try(bid(lvl, s, why=f"Natural positive over the "
                                                            f"interference ({hcp} HCP)"), state)
                                if c:
                                    return c
                    if e.is_balanced and all(_has_stopper(e, s) for s in state.suit_bid_by_opps):
                        lvl = _cheapest_level_over_auction(state, Suit.NOTRUMP)
                        c = _s2_try(bid(max(lvl, 3), Suit.NOTRUMP,
                                        why=f"3NT: {hcp} HCP, their suit stopped"), state)
                        if c:
                            return c
                last = state.bids[-1][1]
                if (hcp >= 7 and last.suit is not None and last.level <= 3
                        and any(e.suit_lengths[x] >= 4 and x != M and x not in state.suit_bid_by_opps
                                for x in _S2_MAJORS)):
                    return double(why=f"Double: values ({hcp} HCP) over the interference")
                if fit >= 2 and hcp >= 6:
                    lvl = _cheapest_level_over_auction(state, M)
                    if lvl <= 3:
                        c = _s2_try(bid(lvl, M, why="Preference to partner's strong two"), state)
                        if c:
                            return c
                return passb(why="Partner's strong two was overcalled: nothing to add")
            positive = hcp >= 8 or (hcp >= 7 and e.controls >= 3)
            no_ace = not any(e.has_ace[x] for x in _BJ_SUITS)
            if S2_RESPONSES and major and fit >= 3 and 4 <= hcp <= 9 and no_ace:
                for x in _BJ_SUITS:
                    if x != M and e.suit_lengths[x] == 1:
                        lvl = _cheapest_level_over_auction(state, x) + 1
                        if lvl < 4 or (lvl == 4 and _BID_RANK[x] < _BID_RANK[M]):
                            c = _s2_try(bid(lvl, x, alert=True, why=f"{lvl}{x.to_char()}: splinter "
                                            f"({fit} trumps, singleton {x.to_char()}, no ace)"), state)
                            if c:
                                return c
            if S2_RESPONSES and major and fit == 3 and hcp <= 5 and no_ace:
                return bid(2, Suit.NOTRUMP, alert=True,
                           why=f"2NT: three trumps but only {hcp} HCP (raise later)")
            if (major and fit >= 3 and hcp >= 4
                    and not any(e.has_ace[x] for x in _BJ_SUITS)):
                return bid(4, M, why=f"4{M.to_char()}: {fit} trumps, {hcp} HCP, no ace")
            if fit >= (3 if major else 4) and hcp >= 4 and not positive:
                return bid(3, M, why=f"3{M.to_char()}: raise of the strong two, "
                                     f"{fit} trumps, {hcp} HCP")
            if S2_RESPONSES and not positive and hcp >= 5:
                for x in (Suit.SPADES, Suit.HEARTS):
                    if (x != M and e.suit_lengths[x] >= 5
                            and _cheapest_level_over_auction(state, x) == 2):
                        c = _s2_try(bid(2, x, why=f"2{x.to_char()}: natural, {e.suit_lengths[x]} "
                                                  f"cards, {hcp} HCP"), state)
                        if c:
                            return c
            if not positive:
                return bid(2, Suit.NOTRUMP, alert=True,
                           why=f"2NT: negative answer to partner's strong two ({hcp} HCP)")
            if fit >= (3 if major else 4):
                return bid(3, M, why=f"3{M.to_char()}: positive raise of the strong two, "
                                     f"{fit} trumps, {hcp} HCP (game forcing)")
            own = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                   if s != M and e.suit_lengths[s] >= 5 and e.suit_hcp[s] >= 3]
            own.sort(key=lambda s: -e.suit_lengths[s])
            for s in own:
                lvl = _cheapest_level_over_auction(state, s)
                if S2_RESPONSES and lvl == 3 and e.suit_hcp[s] < 6:
                    continue
                if lvl <= 3:
                    return bid(lvl, s, why=f"{lvl}{s.to_char()}: positive, natural "
                                           f"({e.suit_lengths[s]} cards, {hcp} HCP; game forcing)")
            if (S2_3NT_FLAT and major and hcp <= 13
                    and not (e.is_balanced and fit == 2 and hcp >= 10)):
                return bid(2, Suit.NOTRUMP, alert=True,
                           why=f"2NT: no suit to show over partner's strong two ({hcp} HCP)")
            return bid(3, Suit.NOTRUMP, why=f"3NT: positive answer without a fit or a "
                                            f"good suit ({hcp} HCP)")
        if contested or len(mine) != 1 or len(his) != 2:
            return None
        first, pl = mine[0], his[-1]
        if pl.is_double or pl.is_redouble or pl.suit is None:
            return None
        negative = first.level == 2 and first.suit == Suit.NOTRUMP
        game = ((pl.suit in _S2_MAJORS and pl.level >= 4) or pl.level >= 5
                or (pl.suit == Suit.NOTRUMP and pl.level >= 3))
        if negative:
            if game:
                return passb(why="Partner bid game after my negative")
            if pl.suit == M:
                ruff = e.singletons + e.voids > 0
                if major and ((fit >= 3 and (hcp >= 3 or ruff)) or (fit >= 2 and hcp >= 5)):
                    return bid(4, M, why=f"4{M.to_char()}: raise the minimum strong two "
                                         f"({fit} trumps, {hcp} HCP)")
                if not major and hcp >= 5 and (e.is_balanced or e.is_semi_balanced):
                    return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite 2D-2NT-3D")
                if S2_3NT_FLAT and major and hcp >= 8:
                    return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, no fit for partner's "
                                                    f"strong two")
                return passb(why=f"Pass 3{M.to_char()}: partner's minimum strong two, "
                                 f"{hcp} HCP")
            if pl.suit not in (M, Suit.NOTRUMP):
                S2 = pl.suit
                if e.suit_lengths[S2] >= 4 and (S2 in _S2_MAJORS or (fit <= 2 and hcp >= 3)):
                    lvl = 4 if (S2 in _S2_MAJORS and hcp >= 4) else _cheapest_level_over_auction(state, S2)
                    c = _s2_try(bid(lvl, S2, why=f"Raise partner's second suit "
                                                 f"({e.suit_lengths[S2]} cards, {hcp} HCP)"), state)
                    if c:
                        return c
                if fit >= 2 or e.suit_lengths[S2] < 3:
                    lvl = _cheapest_level_over_auction(state, M)
                    if major and fit >= 3 and hcp >= 4:
                        lvl = max(lvl, 4)
                    c = _s2_try(bid(lvl, M, why=f"Preference to partner's first suit "
                                                f"({fit} cards, {hcp} HCP)"), state)
                    if c:
                        return c
                if hcp >= 4 and (e.is_balanced or e.is_semi_balanced):
                    c = _s2_try(bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, no fit"), state)
                    if c:
                        return c
                lvl = _cheapest_level_over_auction(state, S2)
                return _s2_try(bid(lvl, S2, why="Partner's second suit forces: simple raise"),
                               state) or _s2_try(bid(_cheapest_level_over_auction(state, M), M,
                                                     why="Partner's second suit forces: preference"), state)
            return None
        trump = None
        if pl.suit == first.suit and first.suit != Suit.NOTRUMP:
            trump = first.suit
        elif first.suit == M or (pl.suit == M and fit >= 2):
            trump = M
        if trump is not None and hcp >= 12 and pl.level <= 4 and not (
                pl.suit == Suit.NOTRUMP):
            c = _s2_try(bid(4, Suit.NOTRUMP, alert=True,
                            why=f"Blackwood: {hcp} HCP opposite a strong two, trumps agreed"), state)
            if c:
                return c
        if game:
            return None if hcp >= 14 else passb(why="Game reached after the strong two")
        if trump is not None and trump in _S2_MAJORS:
            return _s2_try(bid(4, trump, why=f"4{trump.to_char()}: game, trumps agreed"), state)
        if pl.suit == Suit.NOTRUMP:
            return None
        if all(_has_stopper(e, s) for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
               if s not in (M, pl.suit, first.suit)):
            c = _s2_try(bid(3, Suit.NOTRUMP, why="3NT: game, side suits stopped"), state)
            if c:
                return c
        if trump is not None:
            return _s2_try(bid(5, trump, why=f"5{trump.to_char()}: game"), state)
        return None

    if contested:
        return None
    if len(mine) == 1 and len(his) == 1:
        pr = his[0]
        if pr.is_double or pr.is_redouble or pr.suit is None:
            return None
        side = _s2_side_suit(e, M)
        if pr.level == 2 and pr.suit == Suit.NOTRUMP:
            if side is not None:
                lvl = _cheapest_level_over_auction(state, side)
                if lvl <= 3:
                    return bid(lvl, side, why=f"{lvl}{side.to_char()}: second suit after the "
                                              f"negative (forcing one round)")
            if major:
                if hcp >= 21 or (fit >= 7 and hcp >= 19) or e.playing_tricks >= 9.5:
                    return bid(4, M, why=f"4{M.to_char()}: game opposite the negative "
                                         f"({hcp} HCP, {fit} trumps)")
                return bid(3, M, why=f"3{M.to_char()}: minimum strong two, not forcing")
            if hcp >= 20 and (e.is_balanced or e.is_semi_balanced
                              or all(_has_stopper(e, s) for s in (Suit.SPADES, Suit.HEARTS, Suit.CLUBS))):
                return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, stoppers")
            return bid(3, M, why=f"3{M.to_char()}: minimum strong two, not forcing")
        if pr.suit == M and pr.level == 4:
            return passb(why=f"Pass 4{M.to_char()}: partner's raise denies an ace")
        if pr.suit == M:
            if hcp >= 22 or (hcp >= 21 and e.controls >= 7):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"Blackwood: raise opposite {hcp} HCP")
            if major:
                return bid(4, M, why=f"4{M.to_char()}: game after the raise")
            if hcp <= 19:
                return passb(why=f"Pass 2D-3D: {hcp} HCP, raise shows 4+")
            return bid(3, Suit.NOTRUMP, why="3NT: game after 2D-3D")
        if pr.suit == Suit.NOTRUMP:
            if S2_3NT_FLAT and major and hcp >= 20 and e.controls >= 6:
                return bid(6, M, why=f"6{M.to_char()}: slam opposite the strong-two 3NT "
                                     f"(10-13, two trumps; {hcp} HCP)")
            if major and fit >= 7:
                return bid(4, M, why=f"4{M.to_char()}: seven-card suit")
            return passb(why="Pass partner's 3NT positive")
        if S2_SPLINTER and major and pr.suit != M:
            cheap = 2 if _BID_RANK[pr.suit] > _BID_RANK[M] else 3
            if pr.level > cheap:
                x = pr.suit
                wasted = bool(e.has_king.get(x) or e.has_queen.get(x))
                if hcp >= 19 and not wasted and e.controls >= 5:
                    return bid(4, Suit.NOTRUMP, alert=True,
                               why=f"Blackwood: partner's splinter in {x.to_char()}, "
                                   f"{hcp} HCP, no wasted honour there")
                return bid(4, M, why=f"4{M.to_char()}: game over partner's splinter "
                                     f"in {x.to_char()}")
        S2 = pr.suit
        need = 3 if S2 in _S2_MAJORS else 4
        if e.suit_lengths[S2] >= need:
            lvl = _cheapest_level_over_auction(state, S2)
            return bid(lvl, S2, why=f"{lvl}{S2.to_char()}: raise partner's positive "
                                    f"({e.suit_lengths[S2]} cards)")
        if side is not None and side != S2 and e.suit_lengths[side] >= 5:
            lvl = _cheapest_level_over_auction(state, side)
            if lvl <= 3:
                return bid(lvl, side, why=f"{lvl}{side.to_char()}: second suit (game forcing)")
        if fit >= 7 or not (e.is_balanced or e.is_semi_balanced) or major:
            lvl = _cheapest_level_over_auction(state, M)
            return bid(lvl, M, why=f"{lvl}{M.to_char()}: rebid the {fit}-card suit (game forcing)")
        return bid(3, Suit.NOTRUMP, why="3NT: game after partner's positive")
    if len(mine) == 2 and len(his) == 2:
        first_resp, pl = his[0], his[-1]
        if not (first_resp.level == 2 and first_resp.suit == Suit.NOTRUMP):
            return None
        if pl.is_double or pl.is_redouble or pl.suit is None:
            return None
        if (pl.suit in _S2_MAJORS and pl.level >= 4) or pl.level >= 5 \
                or (pl.suit == Suit.NOTRUMP and pl.level >= 3):
            return passb(why="Partner placed the contract after the negative")
        if pl.suit == M:
            if hcp >= 20 or fit >= 7:
                lvl = 4 if major else 5
                return _s2_try(bid(lvl, M, why=f"{lvl}{M.to_char()}: game with extras"),
                               state) or passb(why="Preference: no game")
            return passb(why="Preference after the negative: minimum, pass")
        if pl.suit == mine[1].suit:
            S2 = pl.suit
            if S2 in _S2_MAJORS and pl.level == 3:
                return bid(4, S2, why=f"4{S2.to_char()}: game in the second suit")
            if pl.level == 3:
                return _s2_try(bid(3, Suit.NOTRUMP, why="3NT after the minor raise"), state)
        return None
    return None


def _natural_nt_followup(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit != Suit.NOTRUMP
            or state.opener_seat != state.seat.partner() or _nt_transfers(system)
            or _s2_opp_acted(state) or len(state.my_bids) != 1 or len(state.partner_bids) != 2):
        return None
    m, pl = state.my_bids[0], state.partner_bids[-1]
    if not (m.level == 3 and m.suit in (Suit.HEARTS, Suit.SPADES)
            and pl.level == 3 and pl.suit == Suit.NOTRUMP):
        return None
    M, n = m.suit, e.suit_lengths[m.suit]
    if n < 6:
        return None
    tops = sum(1 for d in (e.has_ace, e.has_king, e.has_queen) if d.get(M))
    if tops >= 2 and e.hcp + system.one_nt_min_hcp >= 28:
        return bid(6, M, why=f"6{M.to_char()}: self-sufficient {n}-card suit, "
                             f"{e.hcp} HCP opposite {system.one_nt_min_hcp}-{system.one_nt_max_hcp}")
    return bid(4, M, why=f"4{M.to_char()}: six-card suit")


def _overcall_over_strong_two(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    their = op.suit
    hcp = e.hcp
    for s in sorted((x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if x != their),
                    key=lambda x: -e.suit_lengths[x]):
        n = e.suit_lengths[s]
        lvl = _cheapest_level_over_auction(state, s)
        if S2_OVERCALLS and n >= 8 and s in _S2_MAJORS and lvl <= 4:
            c = _s2_try(bid(4, s, why=f"4{s.to_char()}: {n}-card suit over their strong two"), state)
            if c:
                return c
        if (S2_OVERCALLS and n == 6 and hcp < 10
                and not (lvl == 2 and e.suit_hcp[s] >= 6)):
            continue
        if n >= 6 and e.suit_hcp[s] >= 5 and hcp >= 8:
            if lvl <= 3:
                c = _s2_try(bid(lvl, s, why=f"{lvl}{s.to_char()}: {n}-card suit over their "
                                            f"strong two ({hcp} HCP)"), state)
                if c:
                    return c
    two = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
           if x != their and e.suit_lengths[x] >= 5]
    if len(two) >= 2 and hcp >= (11 if S2_OVERCALLS else 9):
        s = two[0]
        lvl = _cheapest_level_over_auction(state, s)
        if lvl <= 3:
            c = _s2_try(bid(lvl, s, why=f"{lvl}{s.to_char()}: 5-5 over their strong two"), state)
            if c:
                return c
    if hcp >= 15 and e.suit_lengths[their] <= 1 and all(
            e.suit_lengths[x] >= 3 for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
            if x != their):
        return double(why=f"Takeout double of their strong two ({hcp} HCP, short in their suit)")
    return passb(why=f"Pass their strong 2{their.to_char()}: {hcp} HCP, no long suit")

BENJAMIN = os.environ.get("BIQ_BENJAMIN", "1") == "1"
_BJ_SUITS = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)


def _benjamin(system) -> bool:
    if not BENJAMIN or system is None:
        return False
    if isinstance(system, str):
        from .bidding_systems import get_system
        system = get_system(system)
    return bool(getattr(system, "benjamin", False))


def _benj_open(e: HandEval) -> Bid:
    if e.hcp >= 24 or (e.hcp >= 22 and e.controls >= 7
                       and not (e.is_balanced or e.is_semi_balanced)):
        return bid(2, Suit.DIAMONDS, alert=True,
                   why=f"Benjamin 2D: game force ({e.hcp} HCP, 24+ or equivalent)")
    return bid(2, Suit.CLUBS, alert=True,
               why=f"Benjamin 2C: {e.hcp} HCP (22-23 balanced or a strong suit)")


def _benj_solid(e: HandEval, n: int) -> Optional[Suit]:
    for s in _BJ_SUITS:
        if e.suit_lengths[s] >= n and e.has_ace[s] and e.has_king[s] and e.has_queen[s]:
            return s
    return None


def _benj_index(state) -> Optional[int]:
    for i, (seat, b) in enumerate(state.bids):
        if b.is_pass:
            continue
        if seat in (state.seat, state.seat.partner()) and b.level == 2 \
                and b.suit in (Suit.CLUBS, Suit.DIAMONDS):
            return i
        return None
    return None


def _benj_view(state, system):
    if not _benjamin(system):
        return state, None
    k = _benj_index(state)
    if k is None or state.bids[k][1].suit != Suit.DIAMONDS or len(state.bids) <= k + 2:
        return state, None
    calls = [b for _, b in state.bids]
    calls[k] = bid(2, Suit.CLUBS, alert=True)
    mode = None
    r = calls[k + 2]
    if calls[k + 1].is_pass and r.level == 2 and r.suit in (Suit.HEARTS, Suit.SPADES):
        calls[k + 2] = bid(2, Suit.DIAMONDS, alert=True)
        if len(calls) == k + 4:
            mode = "rebid"
    view = parse_auction(state.seat, state.dealer, calls, vulnerability=state.vulnerability)
    view._benj_gf = True
    return view, mode


def _nt_after_2c_view(state, system):
    if not NT_AFTER_2C or _strong_club(system):
        return state
    k = next((i for i, (_, b) in enumerate(state.bids) if not b.is_pass), None)
    if k is None or state.bids[k][0] not in (state.seat, state.seat.partner()):
        return state
    calls = [b for _, b in state.bids]
    if len(calls) < k + 6 or not _is_call(calls[k], 2, Suit.CLUBS):
        return state
    if not (calls[k + 1].is_pass and _is_call(calls[k + 2], 2, Suit.DIAMONDS)
            and calls[k + 3].is_pass and _is_call(calls[k + 4], 2, Suit.NOTRUMP)
            and calls[k + 5].is_pass):
        return state
    calls = calls[:k] + [bid(2, Suit.NOTRUMP)] + calls[k + 5:]
    view = parse_auction(state.seat, state.dealer, calls, vulnerability=state.vulnerability)
    view._nt_after_2c = True
    return view


NT_AFTER_2C = os.environ.get("BIQ_NT_AFTER_2C", "1") == "1"
NT_AFTER_1C = os.environ.get("BIQ_NT_AFTER_1C", "1") == "1"
NT2_AFTER_1C = os.environ.get("BIQ_NT2_AFTER_1C", "1") == "1"
KOKISH_2NT_VIEW = os.environ.get("BIQ_KOKISH_2NT_VIEW", "1") == "1"


def _nt_after_1c_view(state, system):
    if not NT_AFTER_1C or not _strong_club(system):
        return state
    k = next((i for i, (_, b) in enumerate(state.bids) if not b.is_pass), None)
    if k is None or state.bids[k][0] not in (state.seat, state.seat.partner()):
        return state
    calls = [b for _, b in state.bids]
    if len(calls) < k + 6 or not _is_call(calls[k], 1, Suit.CLUBS):
        return state
    lvl = (1 if _is_call(calls[k + 4], 1, Suit.NOTRUMP) else
           2 if NT2_AFTER_1C and _is_call(calls[k + 4], 2, Suit.NOTRUMP) else None)
    cut = 5
    if (KOKISH_2NT_VIEW and lvl is None and len(calls) >= k + 10
            and _is_call(calls[k + 4], 2, Suit.HEARTS) and calls[k + 5].is_pass
            and _is_call(calls[k + 6], 2, Suit.SPADES) and calls[k + 7].is_pass
            and _is_call(calls[k + 8], 2, Suit.NOTRUMP) and calls[k + 9].is_pass
            and calls[k + 1].is_pass and _is_call(calls[k + 2], 1, Suit.DIAMONDS)
            and calls[k + 3].is_pass):
        calls = calls[:k] + [bid(2, Suit.NOTRUMP)] + calls[k + 9:]
        view = parse_auction(state.seat, state.dealer, calls, vulnerability=state.vulnerability)
        view._nt_after_1c = 3
        return view
    if not (calls[k + 1].is_pass and _is_call(calls[k + 2], 1, Suit.DIAMONDS)
            and calls[k + 3].is_pass and lvl is not None
            and calls[k + 5].is_pass):
        return state
    calls = calls[:k] + [bid(lvl, Suit.NOTRUMP)] + calls[k + cut:]
    view = parse_auction(state.seat, state.dealer, calls, vulnerability=state.vulnerability)
    view._nt_after_1c = lvl
    return view


def _nt_after_1c_eval(view, e: HandEval) -> HandEval:
    if not getattr(view, "_nt_after_1c", False):
        return e
    if view.opener_seat == view.seat:
        return replace(e, hcp=min(e.hcp, 21)) if view._nt_after_1c in (2, 3) else e
    return replace(e, hcp=e.hcp + (1 if view._nt_after_1c == 2 else 2))


def _nt_after_1c_fix(b: Bid, view, e: HandEval) -> Bid:
    if not getattr(view, "_nt_after_1c", False) or view.opener_seat == view.seat:
        return b
    if view._nt_after_1c in (2, 3):
        if (not view.my_bids and _is_call(b, 3, Suit.CLUBS) and e.hcp < 3):
            return passb(why=f"{e.hcp} HCP: pass 1C-1D-2NT")
        if (len(view.my_bids) == 1 and b.is_pass and e.hcp >= 4
                and view.my_bids[0].level == 3 and view.partner_bids
                and not _partnership_has_reached_game(view)):
            pl = view.partner_bids[-1]
            if pl.suit in (Suit.HEARTS, Suit.SPADES) and (
                    e.suit_lengths.get(pl.suit, 0) >= 4
                    or (view.my_bids[0].suit != Suit.CLUBS
                        and e.suit_lengths.get(pl.suit, 0) >= 5)):
                cand = bid(4, pl.suit, why=f"4{pl.suit.to_char()}: game opposite 1C-1D-2NT")
            else:
                cand = bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite 1C-1D-2NT (20-24)")
            if _is_legal_bid(cand, view):
                return cand
        if view.my_bids or not b.is_pass or not (
                e.hcp >= 4 or (e.hcp >= 2 and max(e.suit_lengths.values()) >= 6)):
            return b
        return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite 1C-1D-2NT (20-24)")
    if view.my_bids or not b.is_pass or e.hcp < 7:
        return b
    return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite 1C-1D-1NT (16-19)")


def _nt_after_2c_fix(b: Bid, view, real_state, e: HandEval) -> Bid:
    if view is real_state or not b.is_pass or (e.hcp < 3 and not STAYMAN_2C_FIT_LOW):
        return b
    if view.opener_seat != view.seat.partner() or not view.partner_bids:
        return b
    pl = view.partner_bids[-1]
    if pl.suit is None or pl.is_double or pl.level >= 4 or pl.suit == Suit.NOTRUMP and pl.level >= 3:
        return b
    stay = (STAYMAN_2NT_FIT4 and len(view.my_bids) == 1 and _is_call(view.my_bids[0], 3, Suit.CLUBS)
            and pl.level == 3)
    if e.hcp < 3 and not (stay and pl.suit in _S2_MAJORS and e.suit_lengths[pl.suit] >= 4):
        return b
    if pl.suit in _S2_MAJORS and e.suit_lengths[pl.suit] >= (4 if stay else 3):
        c = bid(4, pl.suit, why=f"4{pl.suit.to_char()}: fit opposite 22+ ({e.hcp} HCP)")
    else:
        c = bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite 22+")
    return c if _is_legal_bid(c, real_state) else b


def _benj_out(b: Bid, mode, real_state) -> Bid:
    if mode == "rebid" and b.suit is not None and not b.is_pass \
            and not _is_legal_bid(b, real_state) and b.level < 7:
        return replace(b, level=b.level + 1)
    return b


def _benj_2c_answer(e: HandEval) -> Bid:
    L = e.suit_lengths
    s = _benj_solid(e, 7)
    if s is not None:
        return bid(4, s, why=f"4{s.to_char()}: solid seven-card suit (over Benjamin 2C)")
    s = _benj_solid(e, 6)
    if s is not None:
        return bid(3, s, why=f"3{s.to_char()}: solid six-card suit (over Benjamin 2C)")
    if e.hcp >= 8 and L[Suit.CLUBS] >= 5 and L[Suit.DIAMONDS] >= 5:
        return bid(2, Suit.NOTRUMP, alert=True, why="2NT: 5-5 in the minors, 8+ HCP")
    if e.hcp >= 8 and max(L[Suit.CLUBS], L[Suit.DIAMONDS]) >= 5:
        for M in (Suit.HEARTS, Suit.SPADES):
            if L[M] >= 5:
                return bid(2, M, why=f"2{M.to_char()}: five {M.to_char()} and a five-card minor, 8+ HCP")
    return bid(2, Suit.DIAMONDS, alert=True, why="2D: semi-automatic answer to Benjamin 2C")


def _benj_2c_rebid(e: HandEval) -> Bid:
    L, H = e.suit_lengths, e.suit_hcp
    majors = sorted((M for M in (Suit.SPADES, Suit.HEARTS) if L[M] >= 5),
                    key=lambda M: -L[M])
    minor = Suit.DIAMONDS if L[Suit.DIAMONDS] >= L[Suit.CLUBS] else Suit.CLUBS
    if (e.is_balanced or e.is_semi_balanced) and not (majors and L[majors[0]] >= 6):
        return bid(2, Suit.NOTRUMP, why=f"2NT: {e.hcp} HCP balanced (22-23, passable)")
    if majors:
        M = majors[0]
        if L[minor] > L[M]:
            return bid(3, minor, why=f"3{minor.to_char()}: strong {L[minor]}-card suit")
        if (L[M] >= 6 and H[M] >= 9) or (L[M] >= 7 and H[M] >= 7):
            return bid(3, M, why=f"3{M.to_char()}: strong {L[M]}-card suit, sets trumps")
        return bid(2, M, why=f"2{M.to_char()}: good {L[M]}-card suit (passable)")
    if L[minor] >= 7 and H[minor] >= 9 and all(
            _has_stopper(e, s) for s in _BJ_SUITS if s != minor):
        return bid(3, Suit.NOTRUMP, why=f"3NT: solid {minor.to_char()} with stops")
    return bid(3, minor, why=f"3{minor.to_char()}: strong {L[minor]}-card suit (passable)")


def _benj_2c_second(state, e: HandEval, system, X: Bid) -> Optional[Bid]:
    L, hcp = e.suit_lengths, e.hcp
    if X.suit == Suit.NOTRUMP and X.level == 2:
        if hcp <= 2:
            return passb(why=f"Pass 2NT (22-23): {hcp} HCP")
        r = _respond_to_2nt(e, system)
        if r.is_pass:
            return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite 22-23")
        return r
    if X.level == 2 and X.suit in (Suit.HEARTS, Suit.SPADES):
        M = X.suit
        if L[M] >= 3:
            if hcp <= 2 and L[M] == 3:
                return passb(why=f"Pass 2{M.to_char()}: {hcp} HCP")
            if hcp <= 4:
                return bid(3, M, why=f"3{M.to_char()}: support, {hcp} HCP")
            return bid(4, M, why=f"4{M.to_char()}: support, {hcp} HCP")
        if hcp <= 3:
            return passb(why=f"Pass 2{M.to_char()}: {hcp} HCP, no support")
        if M == Suit.HEARTS and L[Suit.SPADES] >= 5:
            return bid(2, Suit.SPADES, why=f"2S: five spades, {hcp} HCP")
        for s in _BJ_SUITS:
            if s != M and L[s] >= 6 and e.suit_hcp[s] >= 3:
                return bid(3, s, why=f"3{s.to_char()}: six {s.to_char()}, {hcp} HCP")
        if hcp >= 6:
            return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, no fit")
        return bid(2, Suit.NOTRUMP, why=f"2NT: {hcp} HCP, no fit")
    if X.level == 3 and X.suit in (Suit.CLUBS, Suit.DIAMONDS):
        if hcp <= 3:
            return passb(why=f"Pass 3{X.suit.to_char()}: {hcp} HCP")
        for M in (Suit.SPADES, Suit.HEARTS):
            if L[M] >= 5 and hcp >= 5:
                return bid(3, M, why=f"3{M.to_char()}: five {M.to_char()}, {hcp} HCP")
        return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite a strong {X.suit.to_char()}")
    return None


def _benj_2d_answer(state, e: HandEval) -> Bid:
    L, hcp = e.suit_lengths, e.hcp
    bal = e.is_balanced or e.is_semi_balanced
    if _s2_opp_acted(state):
        if hcp <= 7:
            return passb(why=f"Partner's Benjamin 2D was overcalled: {hcp} HCP, pass")
        for s in _BJ_SUITS:
            if L[s] >= 5 and e.suit_hcp[s] >= 4 and s not in state.suit_bid_by_opps:
                c = _s2_try(bid(_cheapest_level_over_auction(state, s), s,
                                why=f"Natural over the interference ({hcp} HCP)"), state)
                if c and c.level <= 3:
                    return c
        return double(why=f"Values over the interference ({hcp} HCP)")
    s = _benj_solid(e, 7)
    if s is not None and s != Suit.DIAMONDS:
        return bid(4, s, why=f"4{s.to_char()}: solid seven-card suit (over Benjamin 2D)")
    if bal and 11 <= hcp <= 13:
        return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP balanced (over Benjamin 2D)")
    if hcp <= 8:
        for s in _BJ_SUITS:
            if L[s] == 6 and e.suit_hcp[s] >= 5:
                return bid(3, s, why=f"3{s.to_char()}: good six-card suit, {hcp} HCP")
    if bal and 8 <= hcp <= 10:
        return bid(2, Suit.NOTRUMP, why=f"2NT: {hcp} HCP balanced (over Benjamin 2D)")
    if hcp >= 8:
        return bid(2, Suit.SPADES, alert=True, why=f"2S: {hcp} HCP (8+, over Benjamin 2D)")
    return bid(2, Suit.HEARTS, alert=True, why=f"2H: {hcp} HCP (0-7, over Benjamin 2D)")


def _benjamin_auction(state, e: HandEval, system) -> Optional[Bid]:
    if not _benjamin(system):
        return None
    if getattr(state, "_benj_gf", False):
        k = _benj_index(state)
        if (k is not None and state.bids[k][0] == state.seat and len(state.bids) == k + 4
                and state.bids[k + 1][1].is_pass and state.bids[k + 3][1].is_pass
                and (e.is_balanced or e.is_semi_balanced)
                and state.bids[k + 2][1].suit == Suit.NOTRUMP):
            lo, hi = (8, 10) if state.bids[k + 2][1].level == 2 else (11, 13)
            if e.hcp + lo >= 33:
                return bid(6, Suit.NOTRUMP, why=f"6NT: {e.hcp} + {lo}-{hi} >= 33")
            if e.hcp + hi >= 33:
                return bid(4, Suit.NOTRUMP, why=f"4NT: quantitative ({e.hcp} + {lo}-{hi})")
            if state.bids[k + 2][1].level == 2:
                return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} + {lo}-{hi}")
        if (k is not None and state.bids[k][0] == state.seat and len(state.bids) == k + 4
                and (e.is_balanced or e.is_semi_balanced) and 24 <= e.hcp <= 27
                and not any(e.suit_lengths[M] >= 5 for M in _S2_MAJORS)):
            lvl = 2 if e.hcp <= 25 else 3
            c = _s2_try(bid(lvl, Suit.NOTRUMP, why=f"{lvl}NT: {e.hcp} HCP balanced "
                                                   f"({'24-25' if lvl == 2 else '26-27'})"), state)
            if c:
                return c
        return None
    k = _benj_index(state)
    if k is None:
        return None
    op = state.bids[k][1]
    rest = state.bids[k + 1:]
    opener_me = state.bids[k][0] == state.seat
    if not opener_me and len(rest) == 1:
        if op.suit == Suit.DIAMONDS:
            return _benj_2d_answer(state, e)
        if rest[0][1].is_pass:
            return _benj_2c_answer(e)
        return None
    if op.suit != Suit.CLUBS or any(b.is_double or b.is_redouble or
                                     (b.suit is not None and i % 2 == 0)
                                     for i, (_, b) in enumerate(rest)):
        return None
    calls = [b for _, b in rest]
    if opener_me and len(calls) == 3 and _is_call(calls[1], 2, Suit.DIAMONDS):
        return _benj_2c_rebid(e)
    if not opener_me and len(calls) == 5 and _is_call(calls[1], 2, Suit.DIAMONDS):
        return _benj_2c_second(state, e, system, calls[3])
    return None


def _splinter_after_1m_response(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if op is None or op.level != 1 or op.suit in (None, Suit.NOTRUMP) or _strong_club(system):
        return None
    if state.opener_seat != state.seat.partner() or len(state.my_bids) != 1:
        return None
    calls = [b for _, b in state.bids]
    k = next(i for i, (_, b) in enumerate(state.bids) if not b.is_pass)
    rest = calls[k + 1:]
    if len(rest) != 5 or not all(rest[i].is_pass for i in (0, 2, 4)):
        return None
    M, y = rest[1], rest[3]
    if (M.level != 1 or M.suit not in _S2_MAJORS or y.level != 4
            or y.suit in (None, Suit.NOTRUMP, op.suit, M.suit)):
        return None
    if y.suit in _S2_MAJORS and _BID_RANK[y.suit] > _BID_RANK[M.suit]:
        return None
    return bid(4, M.suit, why=f"4{M.suit.to_char()}: partner's 4{y.suit.to_char()} is a "
                              f"splinter raise of {M.suit.to_char()}")


def _strong_2c_after_nt_positive(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if (op is None or not _is_call(op, 2, Suit.CLUBS) or _strong_club(system)
            or state.opener_seat != state.seat or len(state.my_bids) != 1
            or not system.has("resp.strong_2c.2d_negative")):
        return None
    calls = [b for _, b in state.bids]
    k = next(i for i, (_, b) in enumerate(state.bids) if not b.is_pass)
    rest = calls[k + 1:]
    if len(rest) != 3 or not (rest[0].is_pass and rest[2].is_pass):
        return None
    r = rest[1]
    if r.suit != Suit.NOTRUMP or r.level not in (2, 3):
        return None
    lo, hi = (8, 10) if r.level == 2 else (11, 13)
    L = e.suit_lengths
    long_ = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if L[x] >= 5]
    if (e.is_balanced or e.is_semi_balanced) or not long_:
        if e.hcp + lo >= 37:
            return bid(7, Suit.NOTRUMP, why=f"7NT: {e.hcp} + {lo}-{hi}")
        if e.hcp + lo >= 33:
            return bid(6, Suit.NOTRUMP, why=f"6NT: {e.hcp} + {lo}-{hi} >= 33")
        if e.hcp + hi >= 33:
            return bid(4, Suit.NOTRUMP, why=f"4NT: quantitative ({e.hcp} + {lo}-{hi})")
        if r.level == 2:
            return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} + {lo}-{hi}")
        return passb(why=f"Pass 3NT: {e.hcp} + {lo}-{hi}")
    x = max(long_, key=lambda s_: (L[s_], s_ in _S2_MAJORS))
    mid = (lo + hi) // 2
    if L[x] >= 6 and (e.hcp + mid >= 32
                      or e.playing_tricks >= (10 if r.level == 3 else 11)):
        return bid(6, x, why=f"6{x.to_char()}: {L[x]} {x.to_char()}, {e.hcp} + {lo}-{hi}")
    if x in _S2_MAJORS and L[x] >= 5:
        return bid(4, x, why=f"4{x.to_char()}: {L[x]} {x.to_char()} opposite the positive {r.level}NT")
    if r.level == 2:
        return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} + {lo}-{hi}")
    return passb(why=f"Pass 3NT: {e.hcp} + {lo}-{hi}")


def _strong_2c_second(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if (op is None or not _is_call(op, 2, Suit.CLUBS) or _strong_club(system)
            or not _our_side_opened_strong_2c(state, system)
            or state.opener_seat != state.seat.partner()):
        return None
    calls = [b for _, b in state.bids]
    k = next(i for i, (_, b) in enumerate(state.bids) if not b.is_pass)
    rest = calls[k + 1:]
    contested = (C2_CONT_SECOND and len(rest) == 5 and not rest[0].is_pass
                 and rest[1].is_pass and rest[4].is_pass)
    if len(rest) != 5 or not (contested or _is_call(rest[1], 2, Suit.DIAMONDS)
                              and rest[0].is_pass and rest[2].is_pass and rest[4].is_pass):
        return None
    X = rest[3]
    if X.suit is None or X.suit == Suit.NOTRUMP or X.level > 3:
        return None
    if contested:
        sub = _strong_2c_second_calls(state, e, system, X)
        return sub if sub is not None and _is_legal_bid(sub, state) else None
    return _strong_2c_second_calls(state, e, system, X)


def _strong_2c_second_calls(state, e: HandEval, system, X: Bid) -> Optional[Bid]:
    L, hcp = e.suit_lengths, e.hcp
    second_neg = system.has("resp.strong_2c.second_negative")
    if X.suit in _S2_MAJORS:
        M = X.suit
        if L[M] >= 3:
            if (S2_SECOND_NEG3 and second_neg and L[M] == 3 and hcp <= 3 and X.level == 2):
                return bid(3, Suit.CLUBS, alert=True, why=f"3C: second negative ({hcp} HCP, three trumps)")
            if hcp <= 7:
                return bid(4, M, why=f"4{M.to_char()}: {L[M]} trumps, weak (partner's 2C, game forced)")
            if X.level == 2:
                return bid(3, M, why=f"3{M.to_char()}: {L[M]} trumps, {hcp} HCP (slam interest)")
            return None
        if second_neg and hcp <= 3 and X.level == 2:
            return bid(3, Suit.CLUBS, alert=True, why=f"3C: second negative ({hcp} HCP)")
        other = Suit.SPADES if M == Suit.HEARTS else Suit.HEARTS
        if L[other] >= 5:
            lvl = 2 if other == Suit.SPADES and X.level == 2 else 3
            return bid(lvl, other, why=f"{lvl}{other.to_char()}: five {other.to_char()}, no fit")
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if L[m] >= 6 and e.suit_hcp[m] >= 4 and not (second_neg and m == Suit.CLUBS):
                return bid(3, m, why=f"3{m.to_char()}: six {m.to_char()}, no fit")
        if X.level == 2:
            return bid(2, Suit.NOTRUMP, why=f"2NT: no fit for {M.to_char()}, {hcp} HCP (waiting)")
        return bid(3, Suit.NOTRUMP, why=f"3NT: no fit for {M.to_char()}")
    m = X.suit
    for M in (Suit.SPADES, Suit.HEARTS):
        if L[M] >= 5:
            return bid(3, M, why=f"3{M.to_char()}: five {M.to_char()} (partner's 2C, game forced)")
    if L[m] >= 4 and not (e.is_balanced or e.is_semi_balanced):
        lvl = 4 if hcp >= 8 else 5
        return bid(lvl, m, why=f"{lvl}{m.to_char()}: {L[m]}-card support")
    return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, no major (partner's 2C, game forced)")


def _gambling_nt_and_minor_transfers(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if op is None or state.opener_seat is None:
        return None
    me, pa = state.my_bids, state.partner_bids
    uncontested = not any(b.suit is not None or b.is_double for s_, b in state.bids
                          if s_ not in (state.seat, state.seat.partner()))
    if not uncontested:
        return None
    if (_is_call(op, 3, Suit.NOTRUMP) and system.has("open.3nt.gambling")):
        if state.opener_seat == state.seat.partner() and not me and len(pa) == 1:
            m = None
            if any((e.has_ace[Suit.CLUBS], e.has_king[Suit.CLUBS], e.has_queen[Suit.CLUBS])):
                m = Suit.DIAMONDS
            elif any((e.has_ace[Suit.DIAMONDS], e.has_king[Suit.DIAMONDS], e.has_queen[Suit.DIAMONDS])):
                m = Suit.CLUBS
            for M in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths[M] >= 7 and e.suit_hcp[M] >= 6:
                    return bid(4, M, why=f"4{M.to_char()}: seven-card major over gambling 3NT")
            if m is not None and all(_has_stopper(e, s) for s in _BJ_SUITS if s != m):
                return passb(why="Pass gambling 3NT: the other three suits stopped")
            return bid(4, Suit.CLUBS, why="4C: pass or correct (gambling 3NT, suits not stopped)")
        if state.opener_seat == state.seat and len(me) == 1 and len(pa) == 1 \
                and _is_call(pa[0], 4, Suit.CLUBS):
            if e.suit_lengths[Suit.CLUBS] >= 7:
                return passb(why="Pass 4C: my suit is clubs")
            return bid(4, Suit.DIAMONDS, why="4D: my suit is diamonds")
    if (_is_call(op, 1, Suit.NOTRUMP) and state.opener_seat == state.seat.partner()
            and len(me) == 1 and len(pa) == 2 and e.hcp <= 7):
        if (_is_call(me[0], 2, Suit.SPADES) and _is_call(pa[1], 3, Suit.CLUBS)
                and system.has("nt.minor_transfer_2s_for_clubs")):
            return passb(why="Pass 3C: weak transfer to clubs completed")
        if (_is_call(me[0], 3, Suit.CLUBS) and _is_call(pa[1], 3, Suit.DIAMONDS)
                and system.has("nt.minor_transfer_3c_for_diamonds")):
            return passb(why="Pass 3D: weak transfer to diamonds completed")
    return None

SLAM_SYS_FLOOR = os.environ.get("BIQ_SLAM_SYS_FLOOR", "1") == "1"


def _opening_min_hcp(b: Bid, system=None) -> int:
    if b.suit is None:
        return 0
    if system is not None and SLAM_SYS_FLOOR and _strong_club(system):
        if b.level == 1 and b.suit == Suit.CLUBS:
            return getattr(system, "strong_open_min_hcp", 16)
        if b.level == 1 and b.suit == Suit.NOTRUMP:
            return system.one_nt_min_hcp
        if PREC_2NT_FLOOR and b.level == 2 and b.suit == Suit.NOTRUMP:
            return system.two_nt_min_hcp
        if b.level == 1 or (b.level == 2 and b.suit in (Suit.CLUBS,
                                                        Suit.DIAMONDS)):
            return 11
        return 5
    if b.level == 1:
        return 15 if b.suit == Suit.NOTRUMP else 12
    if _strong_two(b, system):
        return 18
    if _benjamin(system) and b.level == 2 and b.suit == Suit.DIAMONDS:
        return 22
    if b.level == 2 and b.suit in (Suit.NOTRUMP, Suit.CLUBS):
        return 20
    return 5


def _response_min_hcp(b: Bid, opening: Optional[Bid], system=None) -> int:
    if b.suit is None or opening is None:
        return 6
    if (system is not None and SLAM_SYS_FLOOR and _strong_club(system)
            and opening.level == 1 and opening.suit == Suit.CLUBS):
        return 0 if (b.level == 1 and b.suit == Suit.DIAMONDS) else 8
    if (opening.level == 2 and opening.suit == Suit.CLUBS and b.level == 2
            and b.suit == Suit.DIAMONDS and not (system is not None and _strong_club(system))):
        return 0
    if (opening.level == 2 and opening.suit == Suit.DIAMONDS and b.level == 2
            and b.suit == Suit.HEARTS and _benjamin(system)):
        return 0
    if (opening.level == 1 and opening.suit != Suit.NOTRUMP
            and b.level == 2 and b.suit not in (Suit.NOTRUMP, opening.suit)
            and _BID_RANK[b.suit] < _BID_RANK[opening.suit]):
        return 12
    if (opening.suit in (Suit.HEARTS, Suit.SPADES) and opening.level == 1
            and b.level == 2 and b.suit == Suit.NOTRUMP):
        return 13
    if b.level >= 3 and b.suit == opening.suit:
        return 10
    return 6


def _partner_min_hcp(state: AuctionState, system=None) -> int:
    partner = state.seat.partner()
    if not state.partner_bids:
        return 0
    partner_opened = (state.opener_seat == partner)
    for b in state.partner_bids:
        if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
            continue
        return (_opening_min_hcp(b, system) if partner_opened
                else _response_min_hcp(b, state.opening_bid, system))
    return 0

SLAM_LEARNED = os.environ.get("BIQ_SLAM_LEARNED", "")
PM_FLOOR = os.environ.get("BIQ_PM_FLOOR", "1") == "1"
PM_GAME = os.environ.get("BIQ_PM_GAME", "1") == "1"
SLAM_CONTESTED = os.environ.get("BIQ_SLAM_CONTESTED", "0") == "1"
SLAM_IMPLIED = os.environ.get("BIQ_SLAM_IMPLIED", "1") == "1"
SLAM_IMPLIED_L2 = os.environ.get("BIQ_SLAM_IMPLIED_L2", "1") == "1"
SLAM_IMPLIED_MIN = int(os.environ.get("BIQ_SLAM_IMPLIED_MIN", "30"))
SLAM_FIT_MIN = int(os.environ.get("BIQ_SLAM_FIT_MIN", "30"))
SLAM_SELF_MIN = int(os.environ.get("BIQ_SLAM_SELF_MIN", "31"))
SLAM_NT_MIN = int(os.environ.get("BIQ_SLAM_NT_MIN", "33"))
SLAM_NT6_MIN = int(os.environ.get("BIQ_SLAM_NT6_MIN", "34"))
SLAM_TRY_HCP = int(os.environ.get("BIQ_SLAM_TRY_HCP", "14"))
SLAM_FIT_L2 = os.environ.get("BIQ_SLAM_FIT_L2", "0") == "1"
SLAM_STRONG_RESP = os.environ.get("BIQ_SLAM_STRONG_RESP", "1") == "1"
SLAM_PREC_1C = os.environ.get("BIQ_SLAM_PREC_1C", "1") == "1"
SLAM_RKC_LEARNED = os.environ.get("BIQ_SLAM_RKC_LEARNED", "1") == "1"
LEGALIZE_STRICT = os.environ.get("BIQ_LEGALIZE_STRICT", "1") == "1"
LIGHT_OPEN = os.environ.get("BIQ_LIGHT_OPEN", "1") == "1"
CALLSPEC_OPEN = os.environ.get("BIQ_CALLSPEC_OPEN", "1") == "1"
MAJOR_1C1D = os.environ.get("BIQ_MAJOR_1C1D", "0") == "1"
RAISE_1C1M = os.environ.get("BIQ_RAISE_1C1M", "1") == "1"
CUE_AGREED_STRICT = os.environ.get("BIQ_CUE_AGREED_STRICT", "1") == "1"
NT_1C1D2N = os.environ.get("BIQ_NT_1C1D2N", "1") == "1"
PREC_2NT_FLOOR = os.environ.get("BIQ_PREC_2NT_FLOOR", "1") == "1"
PREC_2NT_OPEN = os.environ.get("BIQ_PREC_2NT_OPEN", "1") == "1"
PREC_NT_LEN = os.environ.get("BIQ_PREC_NT_LEN", "1") == "1"
PREC_OPEN_SHAPE = os.environ.get("BIQ_PREC_OPEN_SHAPE", "1") == "1"
RKC_CUE_GATE = os.environ.get("BIQ_RKC_CUE_GATE", "1") == "1"
KING_GRAND_STRICT = os.environ.get("BIQ_KING_GRAND_STRICT", "1") == "1"
NEG_X_STRICT = os.environ.get("BIQ_NEG_X_STRICT", "1") == "1"
SAVE_NO_SLAM = os.environ.get("BIQ_SAVE_NO_SLAM", "1") == "1"
X_4NT_MINOR = os.environ.get("BIQ_X_4NT_MINOR", "1") == "1"
WEAK2_X_NT = os.environ.get("BIQ_WEAK2_X_NT", "1") == "1"
REOPEN_SHORT = os.environ.get("BIQ_REOPEN_SHORT", "1") == "1"
REOPEN_RAISE3 = os.environ.get("BIQ_REOPEN_RAISE3", "1") == "1"
P1C_RAISE_SLAM = os.environ.get("BIQ_P1C_RAISE_SLAM", "1") == "1"
X1NT_PEN = os.environ.get("BIQ_X1NT_PEN", "1") == "1"
TOX_ADV_LONG = os.environ.get("BIQ_TOX_ADV_LONG", "1") == "1"
S1C_CUE_NET = os.environ.get("BIQ_S1C_CUE_NET", "1") == "1"
PREEMPT_RAISE = os.environ.get("BIQ_PREEMPT_RAISE", "1") == "1"
PREC_LIMITED_PASS = os.environ.get("BIQ_PREC_LIMITED_PASS", "1") == "1"
NT_OPENER_X = os.environ.get("BIQ_NT_OPENER_X", "1") == "1"
WEAK2_NEW_FORCING = os.environ.get("BIQ_WEAK2_NEW_FORCING", "1") == "1"
OVC1NT_8 = os.environ.get("BIQ_OVC1NT_8", "1") == "1"
CUE_CONT_ANY = os.environ.get("BIQ_CUE_CONT_ANY", "1") == "1"
ABANDON_GATES = os.environ.get("BIQ_ABANDON_GATES", "1") == "1"
REBID_2NT_ANS = os.environ.get("BIQ_REBID_2NT_ANS", "1") == "1"
S1C_FORCE_COMP = os.environ.get("BIQ_S1C_FORCE_COMP", "0") == "1"
ABANDON_NOJUMP = os.environ.get("BIQ_ABANDON_NOJUMP", "1") == "1"
OVC_X_ANSWER = os.environ.get("BIQ_OVC_X_ANSWER", "1") == "1"
RAISE_TRY_LTC = os.environ.get("BIQ_RAISE_TRY_LTC", "1") == "1"
LIMIT_ACCEPT_LTC = os.environ.get("BIQ_LIMIT_ACCEPT_LTC", "1") == "1"
LIMIT_ACCEPT_7 = os.environ.get("BIQ_LIMIT_ACCEPT_7", "1") == "1"
LIMIT_RKC_4L = os.environ.get("BIQ_LIMIT_RKC_4L", "0") == "1"
JACOBY_RKC = os.environ.get("BIQ_JACOBY_RKC", "0") == "1"
NT_SLAM_NET = os.environ.get("BIQ_NT_SLAM_NET", "1") == "1"
NT_SLAM_MIN = int(os.environ.get("BIQ_NT_SLAM_MIN", "31"))
SUIT_SLAM_NET = os.environ.get("BIQ_SUIT_SLAM_NET", "1") == "1"
SUIT_SLAM_MIN = int(os.environ.get("BIQ_SUIT_SLAM_MIN", "29"))
NT_FIT_4M = os.environ.get("BIQ_NT_FIT_4M", "1") == "1"
ADV_SAVE_5M = os.environ.get("BIQ_ADV_SAVE_5M", "1") == "1"
LAW_NO_4 = os.environ.get("BIQ_LAW_NO_4", "1") == "1"
UCB_LEVEL_FIX = os.environ.get("BIQ_UCB_LEVEL_FIX", "1") == "1"
ADV_JUMP_RAISE = os.environ.get("BIQ_ADV_JUMP_RAISE", "1") == "1"
JUMPRAISE_GATE = os.environ.get("BIQ_JUMPRAISE_GATE", "1") == "1"
P1C1D_CONT = os.environ.get("BIQ_P1C1D_CONT", "1") == "1"
P1C1D_NT_READ = os.environ.get("BIQ_P1C1D_NT_READ", "0") == "1"
P1C1D_1S_NT = os.environ.get("BIQ_P1C1D_1S_NT", "0") == "1"
TRANSFER_ONCE = os.environ.get("BIQ_TRANSFER_ONCE", "1") == "1"
W2_RESP = os.environ.get("BIQ_W2_RESP", "1") == "1"
OPENER_21_REBID = os.environ.get("BIQ_OPENER_21_REBID", "1") == "1"
W2_ASK_BAL = os.environ.get("BIQ_W2_ASK_BAL", "0") == "1"
W2_ASK_BAL3 = os.environ.get("BIQ_W2_ASK_BAL3", "1") == "1"
W2_BAL_4M = os.environ.get("BIQ_W2_BAL_4M", "1") == "1"
W2_ASK_GAME = os.environ.get("BIQ_W2_ASK_GAME", "1") == "1"
W2_RAISE4_COMP = os.environ.get("BIQ_W2_RAISE4_COMP", "1") == "1"
W2_SEVEN_4M = os.environ.get("BIQ_W2_SEVEN_4M", "1") == "1"
W2_ASK_SHAPE = os.environ.get("BIQ_W2_ASK_SHAPE", "1") == "1"
M_3NT_1516 = os.environ.get("BIQ_M_3NT_1516", "1") == "1"
ADV_JR_OVER_BID = os.environ.get("BIQ_ADV_JR_OVER_BID", "0") == "1"
ADV_RAISE_STALE = os.environ.get("BIQ_ADV_RAISE_STALE", "1") == "1"
XFER_PASSED = os.environ.get("BIQ_XFER_PASSED", "1") == "1"
FALSE_PREF = os.environ.get("BIQ_FALSE_PREF", "1") == "1"
OVC_RAISE_GATE = os.environ.get("BIQ_OVC_RAISE_GATE", "1") == "1"
REVERSE_STRICT = os.environ.get("BIQ_REVERSE_STRICT", "1") == "1"
REV_MY_PASS = os.environ.get("BIQ_REV_MY_PASS", "0") == "1"
RKC_QUEEN_ASK = os.environ.get("BIQ_RKC_QUEEN_ASK", "0") == "1"
COMPETE_WEAK6 = os.environ.get("BIQ_COMPETE_WEAK6", "1") == "1"
OPENER_4M = os.environ.get("BIQ_OPENER_4M", "1") == "1"
P1D_LIGHT = os.environ.get("BIQ_P1D_LIGHT", "1") == "1"
LEGALIZE_2ND = os.environ.get("BIQ_LEGALIZE_2ND", "1") == "1"
WEAK2_X_SHAPE = os.environ.get("BIQ_WEAK2_X_SHAPE", "1") == "1"
X_SLAM_VOID = os.environ.get("BIQ_X_SLAM_VOID", "1") == "1"
FLAT_NO_STAYMAN = os.environ.get("BIQ_FLAT_NO_STAYMAN", "1") == "1"
NEGX_SUPPORT_FIRST = os.environ.get("BIQ_NEGX_SUPPORT_FIRST", "0") == "1"
NEW3_NT = os.environ.get("BIQ_NEW3_NT", "1") == "1"
STAYMAN_3NT_S = os.environ.get("BIQ_STAYMAN_3NT_S", "1") == "1"
WEAK2_COMPETE4 = os.environ.get("BIQ_WEAK2_COMPETE4", "1") == "1"
LEGALIZE_MORE = os.environ.get("BIQ_LEGALIZE_MORE", "1") == "1"
X_LONG_MAJOR = os.environ.get("BIQ_X_LONG_MAJOR", "1") == "1"
LEGALIZE_3RD = os.environ.get("BIQ_LEGALIZE_3RD", "1") == "1"
OVC_RAISE4 = os.environ.get("BIQ_OVC_RAISE4", "1") == "1"
PREEMPT_ONCE = os.environ.get("BIQ_PREEMPT_ONCE", "1") == "1"
PULL_LOWX = os.environ.get("BIQ_PULL_LOWX", "1") == "1"
NT_OVC_16 = os.environ.get("BIQ_NT_OVC_16", "0") == "1"
NT_OVC_16_READ = os.environ.get("BIQ_NT_OVC_16_READ", "0") == "1"
X_TWICE = os.environ.get("BIQ_X_TWICE", "1") == "1"
LEB_DIRECT = os.environ.get("BIQ_LEB_DIRECT", "1") == "1"
SUPERACC_8 = os.environ.get("BIQ_SUPERACC_8", "1") == "1"
CUE_NOT_AGREED = os.environ.get("BIQ_CUE_NOT_AGREED", "1") == "1"
P2NT_LIMIT = os.environ.get("BIQ_P2NT_LIMIT", "1") == "1"
SUPPORT_X_FIRST = os.environ.get("BIQ_SUPPORT_X_FIRST", "1") == "1"
P1C_BOTH_OPPS = os.environ.get("BIQ_P1C_BOTH_OPPS", "1") == "1"
OVC_OVER_XFER = os.environ.get("BIQ_OVC_OVER_XFER", "1") == "1"
XFER_MINOR_3M = os.environ.get("BIQ_XFER_MINOR_3M", "1") == "1"
RESP_LONG_M = os.environ.get("BIQ_RESP_LONG_M", "1") == "1"
ACCEPT_3M_INV = os.environ.get("BIQ_ACCEPT_3M_INV", "1") == "1"
OVC_RAISE4_4T = os.environ.get("BIQ_OVC_RAISE4_4T", "1") == "1"
PREEMPT_NO_REBID = os.environ.get("BIQ_PREEMPT_NO_REBID", "1") == "1"
RAISE_TRY_2NT = os.environ.get("BIQ_RAISE_TRY_2NT", "1") == "1"
WJO_SHAPE = os.environ.get("BIQ_WJO_SHAPE", "1") == "1"
FSF_OPENER = os.environ.get("BIQ_FSF_OPENER", "1") == "1"
CHECKBACK_2NT = os.environ.get("BIQ_CHECKBACK_2NT", "1") == "1"
D1_NT_REBID = os.environ.get("BIQ_D1_NT_REBID", "1") == "1"
RB_MINOR_2NT = os.environ.get("BIQ_RB_MINOR_2NT", "1") == "1"
PASSED_2NT_RAISE = os.environ.get("BIQ_PASSED_2NT_RAISE", "0") == "1"
P1C_1H_STAYMAN = os.environ.get("BIQ_P1C_1H_STAYMAN", "1") == "1"
P1C_1H_FLAT = os.environ.get("BIQ_P1C_1H_FLAT", "1") == "1"
P1C_2D_2H = os.environ.get("BIQ_P1C_2D_2H", "0") == "1"
P1C_2D_2H_READ = os.environ.get("BIQ_P1C_2D_2H_READ", "1") == "1"
W2_RAISE_FLAT = os.environ.get("BIQ_W2_RAISE_FLAT", "1") == "1"
JR_CUE = os.environ.get("BIQ_JR_CUE", "1") == "1"
ML_BACK_MAJOR = os.environ.get("BIQ_ML_BACK_MAJOR", "1") == "1"
WEAK_ESCAPE_1NT = os.environ.get("BIQ_WEAK_ESCAPE_1NT", "1") == "1"
MINOR_3NT_STOP = os.environ.get("BIQ_MINOR_3NT_STOP", "1") == "1"
TEXAS_LOW = os.environ.get("BIQ_TEXAS_LOW", "1") == "1"
XDBL_MAJOR = os.environ.get("BIQ_XDBL_MAJOR", "1") == "1"
STAYMAN_MINOR = os.environ.get("BIQ_STAYMAN_MINOR", "0") == "1"
NEGX_THEIR_MAJOR = os.environ.get("BIQ_NEGX_THEIR_MAJOR", "1") == "1"
NEGX_1S_HEARTS = os.environ.get("BIQ_NEGX_1S_HEARTS", "1") == "1"
W2D_NO_4D = os.environ.get("BIQ_W2D_NO_4D", "1") == "1"
OPENER_F1NT = os.environ.get("BIQ_OPENER_F1NT", "1") == "1"
P_NT_DEF = os.environ.get("BIQ_P_NT_DEF", "1") == "1"
RESP_55_SPADES = os.environ.get("BIQ_RESP_55_SPADES", "1") == "1"
OVC1_SIX = os.environ.get("BIQ_OVC1_SIX", "1") == "1"
OVC_SIX9 = int(os.environ.get("BIQ_OVC_SIX9", "2") or 0)
ADV_COMPETE = int(os.environ.get("BIQ_ADV_COMPETE", "0") or 0)
ML_2D_DOUBLED = os.environ.get("BIQ_ML_2D_DOUBLED", "1") == "1"
P1C_1H_MINOR = os.environ.get("BIQ_P1C_1H_MINOR", "1") == "1"
P1C_WEAK_MINOR_BAL = os.environ.get("BIQ_P1C_WEAK_MINOR_BAL", "0") == "1"
DRURY = os.environ.get("BIQ_DRURY", "1") == "1"
DRURY_11 = os.environ.get("BIQ_DRURY_11", "1") == "1"
FREE_SUPPORT_NEW = os.environ.get("BIQ_FREE_SUPPORT_NEW", "1") == "1"
OVC_EXTRAS_GAME = os.environ.get("BIQ_OVC_EXTRAS_GAME", "1") == "1"
OVC_EXTRAS_PASS = os.environ.get("BIQ_OVC_EXTRAS_PASS", "0") == "1"
LIMITED_PASS_21 = os.environ.get("BIQ_21_LIMITED_PASS", "1") == "1"
OVC_RHO_BID_PASS = os.environ.get("BIQ_OVC_RHO_BID_PASS", "0") == "1"
LEGALIZE_4_LONG = os.environ.get("BIQ_LEGALIZE_4_LONG", "1") == "1"
PREC_OPEN_11_5332 = os.environ.get("BIQ_PREC_OPEN_11_5332", "0") == "1"
SWITCH_1C_X = os.environ.get("BIQ_SWITCH_1C_X", "1") == "1"
M1H_1S = os.environ.get("BIQ_M1H_1S", "0") == "1"
SANDWICH_2S6 = os.environ.get("BIQ_SANDWICH_2S6", "1") == "1"
ML_ADVANCER_FIX = os.environ.get("BIQ_ML_ADVANCER_FIX", "1") == "1"
OVR1NT_RUN6 = os.environ.get("BIQ_OVR1NT_RUN6", "1") == "1"
CUE_RAISE = os.environ.get("BIQ_CUE_RAISE", "1") == "1"
BERGEN_LIMITS = os.environ.get("BIQ_BERGEN_LIMITS", "1") == "1"
NFB_NOT_FORCING = os.environ.get("BIQ_NFB_NOT_FORCING", "1") == "1"
M_OVR1NT_PASS = os.environ.get("BIQ_M_OVR1NT_PASS", "1") == "1"
FORCED_CUE = os.environ.get("BIQ_FORCED_CUE", "0") == "1"
PREC_NT_5M_7 = os.environ.get("BIQ_PREC_NT_5M_7", "0") == "1"
RESP_1D_1NT11 = os.environ.get("BIQ_RESP_1D_1NT11", "1") == "1"
CUE_NO_PASS = os.environ.get("BIQ_CUE_NO_PASS", "1") == "1"
NEGX_RAISE_COMP = os.environ.get("BIQ_NEGX_RAISE_COMP", "1") == "1"
CUE_RAISE3 = os.environ.get("BIQ_CUE_RAISE3", "1") == "1"
P1D_MINORS_3C = os.environ.get("BIQ_P1D_MINORS_3C", "0") == "1"
P1D_1H_1S = os.environ.get("BIQ_P1D_1H_1S", "1") == "1"
P_2NT_LIMIT_ANS = os.environ.get("BIQ_P_2NT_LIMIT_ANS", "1") == "1"
RESP_1S_3H = os.environ.get("BIQ_RESP_1S_3H", "1") == "1"
GAME_1M1N2M = os.environ.get("BIQ_1M1N2M_GAME", "1") == "1"
W2_SINGLETON_PASS = os.environ.get("BIQ_W2_SINGLETON_PASS", "1") == "1"
OVC_JUMP_4T = os.environ.get("BIQ_OVC_JUMP_4T", "1") == "1"
S1C_RAISE3 = os.environ.get("BIQ_S1C_RAISE3", "1") == "1"
X_54_MAJOR = os.environ.get("BIQ_X_54_MAJOR", "1") == "1"
LEGALIZE_1NT_OVC = os.environ.get("BIQ_LEGALIZE_1NT_OVC", "1") == "1"
OVC_REBID_SILENT = os.environ.get("BIQ_OVC_REBID_SILENT", "1") == "1"
S2C_REBID_MINOR = os.environ.get("BIQ_2C_REBID_MINOR", "0") == "1"
UCB_DECLINE_CHEAP = os.environ.get("BIQ_UCB_DECLINE_CHEAP", "0") == "1"
P2C_ASK11 = os.environ.get("BIQ_P2C_ASK11", "1") == "1"
RESP_1NT_MISFIT = os.environ.get("BIQ_RESP_1NT_MISFIT", "1") == "1"
S1C_CLUBS6 = os.environ.get("BIQ_S1C_CLUBS6", "0") == "1"
P_W2_RAISE4 = os.environ.get("BIQ_P_W2_RAISE4", "1") == "1"
COMP_SHOW_MAJOR = os.environ.get("BIQ_COMP_SHOW_MAJOR", "0") == "1"
CUE_ANSWER_SHAPE = os.environ.get("BIQ_CUE_ANSWER_SHAPE", "1") == "1"
X_PASS_6 = os.environ.get("BIQ_X_PASS_6", "0") == "1"
OPEN_4NT_ANS = os.environ.get("BIQ_OPEN_4NT_ANS", "1") == "1"
OPENER_PASS_REBID = os.environ.get("BIQ_OPENER_PASS_REBID", "1") == "1"
LEGALIZE_SAME = os.environ.get("BIQ_LEGALIZE_SAME", "1") == "1"
PRE_OVC_11 = os.environ.get("BIQ_PRE_OVC_11", "1") == "1"
RAISE_FREE_MAJOR = os.environ.get("BIQ_RAISE_FREE_MAJOR", "1") == "1"
NEGX_SUPPORT_21 = os.environ.get("BIQ_NEGX_SUPPORT_21", "1") == "1"
CUE_REPLY_ORDER = os.environ.get("BIQ_CUE_REPLY_ORDER", "1") == "1"
FREE_BID_2NT = os.environ.get("BIQ_FREE_BID_2NT", "1") == "1"
JR_ONE_LEVEL = os.environ.get("BIQ_JR_ONE_LEVEL", "1") == "1"
LEGALIZE_GF_RAISE = os.environ.get("BIQ_LEGALIZE_GF_RAISE", "1") == "1"
LEGALIZE_2C_REBID = os.environ.get("BIQ_LEGALIZE_2C_REBID", "1") == "1"
NT_REVERSE = os.environ.get("BIQ_1NT_REVERSE", "1") == "1"
D2C_MAJOR = os.environ.get("BIQ_1D2C_MAJOR", "1") == "1"
OPENER_21_GF = os.environ.get("BIQ_OPENER_21_GF", "0") == "1"
NEGX_SUPPORT_P = os.environ.get("BIQ_NEGX_SUPPORT_P", "0") == "1"
FREE_2H_21 = os.environ.get("BIQ_FREE_2H_21", "0") == "1"
LEGALIZE_NT_ADV_ONLY = os.environ.get("BIQ_LEGALIZE_NT_ADV_ONLY", "1") == "1"
SANDWICH_1LEVEL = os.environ.get("BIQ_SANDWICH_1LEVEL", "1") == "1"
OPENER_RAISE_6M = os.environ.get("BIQ_OPENER_RAISE_6M", "1") == "1"
OPENER_JUMP_SINGLETON = os.environ.get("BIQ_OPENER_JUMP_SINGLETON", "0") == "1"
OPENER_RAISE_LTC = os.environ.get("BIQ_OPENER_RAISE_LTC", "0") == "1"
KOKISH_2425 = os.environ.get("BIQ_KOKISH_2425", "0") == "1"
P1D_2D_RELAY = os.environ.get("BIQ_P1D_2D_RELAY", "1") == "1"
P1D_2H_MAJORS = os.environ.get("BIQ_P1D_2H_MAJORS", "0") == "1"
P_NT_DEF5 = os.environ.get("BIQ_P_NT_DEF5", "0") == "1"
NT_REBID_ACCEPT = os.environ.get("BIQ_NT_REBID_ACCEPT", "0") == "1"
COMPETE_GAME = os.environ.get("BIQ_COMPETE_GAME", "0") == "1"
COMPETE_GAME7 = os.environ.get("BIQ_COMPETE_GAME7", "1") == "1"
COMPETE_RAISE_PASS = os.environ.get("BIQ_COMPETE_RAISE_PASS", "0") == "1"
NT_RESP_NEGX = os.environ.get("BIQ_NT_RESP_NEGX", "0") == "1"
PREC_NT_5M_Q = os.environ.get("BIQ_PREC_NT_5M_Q", "0") == "1"
INVITE_1M1N2M = os.environ.get("BIQ_INVITE_1M1N2M", "1") == "1"
QUANT_NO_GERBER = os.environ.get("BIQ_QUANT_NO_GERBER", "1") == "1"
TOX_PULL = os.environ.get("BIQ_TOX_PULL", "0") == "1"
NTX_RUN = os.environ.get("BIQ_NTX_RUN", "1") == "1"
BALANCE_ACT = os.environ.get("BIQ_BALANCE_ACT", "1") == "1"
GF_3NT = os.environ.get("BIQ_GF_3NT", "1") == "1"
SHAPE_ACT = os.environ.get("BIQ_SHAPE_ACT", "1") == "1"
BIQ_CUE_NO_PASS = os.environ.get("BIQ_CUE_NO_PASS", "1") == "1"
DBL_RESCUE = os.environ.get("BIQ_DBL_RESCUE", "1") == "1"
GF_MAJOR = os.environ.get("BIQ_GF_MAJOR", "1") == "1"
PREC_4M_RAISE = os.environ.get("BIQ_PREC_4M_RAISE", "1") == "1"
PRE_X_MAJORS = int(os.environ.get("BIQ_PRE_X_MAJORS", "13"))


def _partner_floor_hcp(state: AuctionState, system=None) -> int:
    floor = _partner_min_hcp(state, system)
    mode = SLAM_LEARNED or ("1" if system is not None
                            and (_strong_club(system) or PM_FLOOR) else "0")
    if mode != "0":
        from . import partner_model
        pv = (partner_model.partner_range(state, system) if PM_FLOOR
              else partner_model.partner_view(state, system))
        if pv is not None:
            est = (pv["hcp_mean"] - 1 if mode == "mean"
                   else pv["hcp"][1])
            floor = max(floor, int(est))
    return floor


def _nt_slam_net(state: AuctionState, e: HandEval, system, out: Bid) -> Optional[Bid]:
    if (out.is_pass or out.is_double or out.is_redouble or out.level != 3
            or out.suit != Suit.NOTRUMP or out.alert):
        return None
    if any(not b.is_pass for b in (list(state.rho_bids) + list(state.lho_bids))):
        return None
    if state.opener_seat not in (state.seat, state.seat.partner()) or _slam_already_explored(state):
        return None
    if not any(not b.is_pass for b in state.partner_bids):
        return None
    op_ = state.opening_bid
    if (state.opener_seat == state.seat.partner() and op_ is not None
            and (op_.alert or _strong_two(op_, system)
                 or (_strong_club(system) and op_.level == 1 and op_.suit == Suit.CLUBS)
                 or (op_.level == 2 and op_.suit == Suit.CLUBS
                     and getattr(system, "strong_open_call", "2C") == "2C")
                 or (op_.level == 2 and op_.suit in (Suit.CLUBS, Suit.DIAMONDS) and _benjamin(system)))
            and not any(not b.is_pass for b in state.my_bids)):
        return None
    combined = e.hcp + _partner_floor_hcp(state, system)
    if combined < NT_SLAM_MIN:
        return None
    cand = bid(6, Suit.NOTRUMP, why=f"6NT: {e.hcp} HCP opposite partner's shown {combined - e.hcp}+ "
                                    f"(combined {combined}+), no fit")
    return cand if _is_legal_bid(cand, state) else None


def _nt_fit_4m(state: AuctionState, e: HandEval, system, out: Bid) -> Optional[Bid]:
    if (out.is_pass or out.is_double or out.is_redouble or out.level != 3
            or out.suit != Suit.NOTRUMP or out.alert):
        return None
    if any(not b.is_pass for b in (list(state.rho_bids) + list(state.lho_bids))):
        return None
    if state.opener_seat not in (state.seat, state.seat.partner()) or _slam_already_explored(state):
        return None
    from . import partner_model
    pv = partner_model.partner_view(state, system)
    if pv is None:
        return None
    best = None
    for i, su in ((0, Suit.SPADES), (1, Suit.HEARTS)):
        mine = e.suit_lengths.get(su, 0)
        if not 3 <= mine <= 4:
            continue
        if not any(b.suit == su and not (b.is_pass or b.is_double or b.is_redouble) and not b.alert
                   for b in state.partner_bids):
            continue
        tot = mine + pv["len"][i][1]
        if tot >= 8 and (best is None or tot > best[1]):
            best = (su, tot)
    if best is None:
        return None
    cand = bid(4, best[0], why=f"4{best[0].to_char()}: {e.suit_lengths.get(best[0], 0)} cards opposite partner's "
                               f"{best[0].to_char()} (likely a {best[1]}-card fit), not 3NT")
    return cand if _is_legal_bid(cand, state) else None


def _suit_slam_net(state: AuctionState, e: HandEval, system, out: Bid) -> Optional[Bid]:
    if out.is_pass or out.is_double or out.is_redouble or out.suit in (None, Suit.NOTRUMP) or out.alert:
        return None
    if not ((out.suit in (Suit.HEARTS, Suit.SPADES) and out.level == 4)
            or (out.suit in (Suit.CLUBS, Suit.DIAMONDS) and out.level == 5)):
        return None
    if any(not b.is_pass for b in (list(state.rho_bids) + list(state.lho_bids))):
        return None
    if state.opener_seat not in (state.seat, state.seat.partner()) or _slam_already_explored(state):
        return None
    t = out.suit
    p_has = any(b.suit == t and not b.is_pass and not b.is_double for b in state.partner_bids)
    m_has = any(b.suit == t and not b.is_pass and not b.is_double for b in state.my_bids)
    if not ((p_has and e.suit_lengths.get(t, 0) >= 3) or (m_has and p_has)):
        return None
    if any(b.alert for b in state.partner_bids if b.suit == t):
        return None
    if _rkc_trump(state, system) != t:
        return None
    combined = e.hcp + _partner_floor_hcp(state, system)
    if combined < SUIT_SLAM_MIN:
        return None
    cand = bid(4, Suit.NOTRUMP, alert=True,
               why=f"RKC for {t.to_char()}: {e.hcp} HCP opposite partner's shown {combined - e.hcp}+ "
                   f"(combined {combined}+)")
    return cand if _is_legal_bid(cand, state) else None


def _maybe_slam_try(state: AuctionState, eval_: HandEval,
                    system) -> Optional[Bid]:
    if not SLAM_CONTESTED and any(not b.is_pass for b in
                                  (list(state.rho_bids) + list(state.lho_bids))):
        return None
    if eval_.hcp < SLAM_TRY_HCP or _slam_already_explored(state):
        return None
    last_level = state.last_level or 1
    if not ((3 if not SLAM_IMPLIED_L2 else 2) <= last_level <= 4):
        return None
    combined = eval_.hcp + _partner_floor_hcp(state, system)
    ctx = derive_context(state)
    tr = getattr(ctx, "trump", None)
    _lv3 = 2 if SLAM_FIT_L2 else 3
    if (tr is not None and tr.suit in (Suit.SPADES, Suit.HEARTS,
                                       Suit.DIAMONDS, Suit.CLUBS)
            and eval_.suit_lengths.get(tr.suit, 0) >= 3 and combined >= SLAM_FIT_MIN
            and last_level >= _lv3):
        cand = bid(4, Suit.NOTRUMP, alert=True,
                   why=f"RKC: agreed {tr.suit.to_char()} fit, ~{combined}+ "
                       f"combined HCP")
        if _is_legal_bid(cand, state):
            return cand
    side_suits = [b.suit for _s, b in state.bids
                  if _s in (state.seat, state.seat.partner())
                  and b.suit in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                 Suit.CLUBS)
                  and not (b.is_pass or b.is_double or b.is_redouble)]
    last_side_suit = side_suits[-1] if side_suits else None
    if (SLAM_IMPLIED and tr is None and combined >= SLAM_IMPLIED_MIN
            and last_side_suit is not None
            and last_side_suit in state.suit_bid_by_partner
            and last_side_suit not in state.suit_bid_by_me):
        from . import partner_model
        pv = partner_model.partner_view(state, system)
        i = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
             Suit.CLUBS).index(last_side_suit)
        plen = pv["len"][i][1] if pv is not None else 5
        mine = eval_.suit_lengths.get(last_side_suit, 0)
        if (mine >= 2 and mine + plen >= 8 and (mine >= 3 or plen >= 6)
                and (last_level >= 3 or (mine >= 4 and plen >= 4))):
            cand = bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC: partner's {last_side_suit.to_char()} "
                           f"({plen}+ opposite {mine}), ~{combined}+ HCP")
            if _is_legal_bid(cand, state):
                return cand
    if tr is None and combined >= SLAM_SELF_MIN and last_level >= _lv3:
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if (eval_.suit_lengths.get(s, 0) >= 6
                    and eval_.suit_hcp.get(s, 0) >= 5
                    and s == last_side_suit
                    and any(b.suit == s and not b.is_pass
                            for b in state.my_bids)):
                cand = bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: self-sufficient {s.to_char()}, "
                               f"~{combined}+ HCP")
                if _is_legal_bid(cand, state):
                    return cand
    if (tr is None and (eval_.is_balanced or eval_.is_semi_balanced)
            and combined >= SLAM_NT_MIN and last_level >= _lv3):
        if combined >= SLAM_NT6_MIN and last_level == 3:
            cand = bid(6, Suit.NOTRUMP,
                       why=f"6NT: balanced, {combined}+ combined HCP")
            if _is_legal_bid(cand, state):
                return cand
        cand = bid(4, Suit.NOTRUMP, alert=True,
                   why=f"Quantitative 4NT: balanced, ~{combined}+ combined HCP")
        if _is_legal_bid(cand, state):
            return cand
    return None


SLAM_NT_REBID = os.environ.get("BIQ_SLAM_NT_REBID", "1") == "1"


def _nt_slam_after_partner_nt(state: AuctionState, e: HandEval,
                              system) -> Optional[Bid]:
    if not SLAM_NT_REBID or system is None:
        return None
    if not (e.is_balanced or e.is_semi_balanced) or _slam_already_explored(state):
        return None
    if any(not b.is_pass for b in (list(state.rho_bids) + list(state.lho_bids))):
        return None
    from . import partner_model
    pv = partner_model.partner_view(state, system)
    p_last = state.partner_bids[-1] if state.partner_bids else None
    if pv is not None:
        lo, mean = pv["hcp"][1], pv["hcp_mean"]
    elif (_strong_club(system) and state.opening_bid is not None
          and state.opener_seat == state.seat.partner()
          and state.opening_bid.level == 1
          and state.opening_bid.suit == Suit.CLUBS
          and p_last is not None and p_last.level == 3
          and p_last.suit == Suit.NOTRUMP):
        lo, mean = 19, 20
    else:
        return None
    if e.hcp + lo >= 33:
        cand = bid(6, Suit.NOTRUMP,
                   why=f"Slam: {e.hcp} opposite partner's NT rebid "
                       f"({lo}+, combined {e.hcp + lo}+)")
    elif e.hcp + mean >= 32:
        cand = bid(4, Suit.NOTRUMP, alert=True,
                   why=f"Quantitative 4NT: {e.hcp} opposite partner's NT "
                       f"rebid (~{mean:.0f}), bid 6NT with a maximum")
    else:
        return None
    return cand if _is_legal_bid(cand, state) else None


CUE_CONT = os.environ.get("BIQ_CUE_CONT", "1") == "1"
FORCED_NT_FIRST = os.environ.get("BIQ_FORCED_NT_FIRST", "1") == "1"
OPENER_FALLBACK = os.environ.get("BIQ_OPENER_FALLBACK", "1") == "1"
_REVERSE_MIN = 16 if OPENER_FALLBACK else 17


def _cue_continuation(state: AuctionState, e: HandEval,
                      trump: Optional[Suit] = None, system=None) -> Optional[Bid]:
    if not CUE_CONT or not state.partner_bids:
        return None
    pl = state.partner_bids[-1]
    if pl.is_pass or pl.is_double or pl.is_redouble or pl.suit is None:
        return None
    ours = (state.seat, state.seat.partner())
    if state.last_non_pass is None or state.last_non_pass[0] != state.seat.partner():
        return None
    if pl.suit in state.suit_bid_by_me:
        return None
    if trump is None and not (CUE_CONT_ANY and system is not None and pl.level >= 4):
        first = next((i for i, (s_, b_) in enumerate(state.bids)
                      if s_ in ours and not b_.is_pass), None)
        if first is None or any(s_ not in ours and not b_.is_pass
                                for s_, b_ in state.bids[first:]):
            return None
    if any(b.level >= 6 for b in list(state.my_bids) + list(state.partner_bids)
           if not b.is_pass and b.suit is not None):
        return None
    T = trump
    ctx = derive_context(state)
    if T is None and ctx.trump is not None:
        T = ctx.trump.suit
    op = state.opening_bid
    preempt = (op is not None and state.opener_seat == state.seat
               and op.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.CLUBS)
               and op.level in (2, 3) and not op.alert
               and not (op.level == 2 and op.suit == Suit.CLUBS)
               and len(state.partner_bids) >= 2
               and state.partner_bids[0].suit != op.suit
               and not (state.partner_bids[0].suit == Suit.NOTRUMP
                        and state.partner_bids[0].level >= 3))
    if T is None and preempt:
        T = op.suit
    if T is None and CUE_CONT_FIT:
        mine = {b.suit for b in state.my_bids
                if b.suit not in (None, Suit.NOTRUMP) and not b.alert}
        both = [b.suit for b in state.partner_bids[:-1] if b.suit in mine and not b.alert]
        if both:
            T = both[-1]
    if T is None and CUE_CONT_RKCT and system is not None:
        t = _rkc_trump(state, system)
        if (t is not None and op is not None and state.opener_seat == state.seat.partner()
                and op.suit == t and op.level in (2, 3) and not op.alert
                and not (op.level == 2 and op.suit == Suit.CLUBS)):
            T = t
    if T is None and CUE_CONT_ANY and system is not None and pl.level >= 4:
        t = _rkc_trump(state, system)
        opb = state.opening_bid
        pnb = [b_ for b_ in state.partner_bids if not b_.is_pass]
        if (opb is not None and state.opener_seat == state.seat and opb.level == 1
                and opb.suit in (Suit.HEARTS, Suit.SPADES) and pnb and pnb[0].alert
                and pnb[0].level == 3 and pnb[0].suit in (Suit.CLUBS, Suit.DIAMONDS)):
            t = opb.suit
        bergen = (opb is not None and t == getattr(opb, "suit", None)
                  and pnb and pnb[0].alert and pnb[0].level == 3)
        natural_game = (pl.level == 4 and pl.suit in (Suit.HEARTS, Suit.SPADES)
                        and t not in state.suit_bid_by_partner and not bergen
                        and pl.suit not in state.suit_bid_by_partner[:-1]
                        and not any(b_.level >= 4 for b_ in list(state.my_bids)
                                    + list(state.partner_bids[:-1]) if b_.suit is not None))
        if (t is not None and t != Suit.NOTRUMP and t != pl.suit
                and (t in state.suit_bid_by_me or t in state.suit_bid_by_partner)
                and t not in state.suit_bid_by_opps and pl.suit != Suit.NOTRUMP
                and not natural_game
                and len([b_ for b_ in state.partner_bids if not b_.is_pass]) >= 2):
            T = t
    if T is None or T == Suit.NOTRUMP or pl.suit == T:
        return None
    if pl.suit == Suit.NOTRUMP:
        if pl.level != 5:
            return None
        tops = sum((e.has_ace[T], e.has_king[T], e.has_queen[T]))
        cand = bid(7 if tops >= 2 else 6, T,
                   why=f"Grand slam force: {tops} of the top three {T.to_char()} honours")
        return cand if _is_legal_bid(cand, state) else None
    mine = [b for b in state.my_bids if not b.is_pass and not b.is_double]
    i_cued = (trump is None and (ctx.trump is not None or CUE_CONT_RKCT) and bool(mine)
              and mine[-1].level >= 4 and mine[-1].suit not in (T, Suit.NOTRUMP))
    if (pl.suit in [b.suit for b in state.partner_bids[:-1] if not b.is_pass] and not i_cued
            and not (OVC_CUE2 and pl.suit in state.suit_bid_by_opps)):
        return None
    if pl.level < 4 and not preempt and trump is None:
        return None
    signoff = _cheapest_level_over_auction(state, T)
    game = 4 if T in (Suit.HEARTS, Suit.SPADES) else 5
    if pl.level >= 4:
        for x in sorted((x for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                         if x not in (T, pl.suit) and e.has_ace.get(x, False)),
                        key=lambda x: (_cheapest_level_over_auction(state, x), _BID_RANK[x])):
            lvl = _cheapest_level_over_auction(state, x)
            below_game = lvl < game or (lvl == game and _BID_RANK[x] < _BID_RANK[T])
            if below_game and (lvl < signoff or (lvl == signoff and _BID_RANK[x] < _BID_RANK[T])):
                cand = bid(lvl, x, why=f"Cue-bid: ace of {x.to_char()} "
                                       f"(partner's {pl.level}{pl.suit.to_char()} is a cue)")
                if _is_legal_bid(cand, state):
                    return cand
        signoff = max(signoff, game)
    if signoff > 6:
        return None
    if (CUE_4NT_1C and signoff == 5 and pl.level == 4
            and any(e.has_ace.get(x, False) for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS,
                                                      Suit.SPADES))):
        opb = state.opening_bid
        if (opb is not None and state.opener_seat == state.seat.partner()
                and _is_call(opb, 1, Suit.CLUBS) and system is not None
                and _strong_club(system) and trump is None):
            ask = bid(4, Suit.NOTRUMP, alert=True,
                      why=f"4NT: keycard ask over partner's {pl.level}{pl.suit.to_char()} cue "
                          f"(trump {T.to_char()})")
            if _is_legal_bid(ask, state):
                return ask
    cand = bid(signoff, T, why=f"{signoff}{T.to_char()}: back to trumps over "
                               f"partner's forcing {pl.level}{pl.suit.to_char()}")
    return cand if _is_legal_bid(cand, state) else None


CUE_CONT_FIT = os.environ.get("BIQ_CUE_CONT_FIT", "1") == "1"
CUE_4NT_1C = os.environ.get("BIQ_CUE_4NT_1C", "1") == "1"
CUE_CONT_RKCT = os.environ.get("BIQ_CUE_CONT_RKCT", "1") == "1"
FORCING_FIXES = os.environ.get("BIQ_FORCING_FIXES", "1") == "1"
OPENER_3NT_TO_MAJOR = os.environ.get("BIQ_OPENER_3NT_TO_MAJOR", "1") == "1"


NT2_XFER_CONT = os.environ.get("BIQ_NT2_XFER_CONT", "1") == "1"
OPENER_SIGNOFF_PASS = os.environ.get("BIQ_OPENER_SIGNOFF_PASS", "1") == "1"
BERGEN_OPENER = os.environ.get("BIQ_BERGEN_OPENER", "1") == "1"
OVC_CUE2 = os.environ.get("BIQ_OVC_CUE2", "1") == "1"
TOX_RAISE_TIGHT = os.environ.get("BIQ_TOX_RAISE_TIGHT", "1") == "1"
RESPECT_GAME = os.environ.get("BIQ_RESPECT_GAME", "1") == "1"
LAW_ONCE = os.environ.get("BIQ_LAW_ONCE", "1") == "1"


NT2_MINORS = os.environ.get("BIQ_NT2_MINORS", "1") == "1"
NT1_JUMPS = os.environ.get("BIQ_NT1_JUMPS", "1") == "1"


def _nt1_relay_cont(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NT1_JUMPS or state.opener_seat != state.seat.partner():
        return None
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit != Suit.NOTRUMP
            or len(state.my_bids) != 1 or len(state.partner_bids) != 2):
        return None
    mb, pl = state.my_bids[0], state.partner_bids[1]
    if not (mb.level == 2 and mb.suit == Suit.SPADES
            and pl.level == 3 and pl.suit == Suit.CLUBS):
        return None
    if e.suit_lengths[Suit.DIAMONDS] > e.suit_lengths[Suit.CLUBS]:
        cand = bid(3, Suit.DIAMONDS, why="3D: my long minor after the 2S relay")
        return cand if _is_legal_bid(cand, state) else None
    return None


def _strong_1c_cue_net(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not S1C_CUE_NET or not _strong_club(system) or state.opener_seat != state.seat:
        return None
    op = state.opening_bid
    if op is None or op.level != 1 or op.suit != Suit.CLUBS:
        return None
    pl = state.partner_bids[-1] if state.partner_bids else None
    if (pl is not None and pl.suit not in (None, Suit.NOTRUMP) and not pl.is_double
            and pl.suit not in state.suit_bid_by_opps
            and len(state.my_bids) >= 2 and len(state.partner_bids) >= 2
            and (pl.suit not in state.suit_bid_by_me or pl.level >= 3)
            and not _partnership_has_reached_game(state)):
        return _safe_forced_bid(state, e, system)
    if (pl is None or pl.suit in (None, Suit.NOTRUMP) or pl.is_double
            or pl.suit not in state.suit_bid_by_opps or pl.level > 4):
        return None
    L = e.suit_lengths
    longest = (max(v for x, v in L.items() if x != pl.suit) if S1C_CUE_NET_LONG
               else max(L.values()))
    if longest <= 5 and _has_stopper(e, pl.suit):
        cand = bid(3, Suit.NOTRUMP, why=f"3NT: {pl.suit.to_char()} stopped over "
                                        f"partner's cue (strong 1C)")
        if _is_legal_bid(cand, state):
            return cand
    for x in sorted((Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS),
                    key=lambda x: (-L[x], -_BID_RANK[x])):
        if x == pl.suit or x in state.suit_bid_by_opps or L[x] < 5:
            continue
        lvl = _cheapest_level_over_auction(state, x)
        if lvl <= 5:
            cand = bid(lvl, x, why=f"{lvl}{x.to_char()}: my suit over partner's cue "
                                   f"of theirs (strong 1C)")
            if _is_legal_bid(cand, state):
                return cand
        break
    return None


S1C_FORCING_PASS = os.environ.get("BIQ_S1C_FORCING_PASS", "1") == "1"
NEGX_3CARD_RAISE = os.environ.get("BIQ_NEGX_3CARD_RAISE", "0") == "1"
NEGX_X_OUT = os.environ.get("BIQ_NEGX_X_OUT", "1") == "1"


NEGX_SECOND_X = os.environ.get("BIQ_NEGX_SECOND_X", "1") == "1"


def _negx_second_double(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_SECOND_X:
        return None
    op = state.opening_bid
    if (state.opener_seat != state.seat or op is None or op.level != 1
            or op.suit not in (Suit.CLUBS, Suit.DIAMONDS)):
        return None
    mine = [b for s_, b in state.bids if s_ == state.seat]
    part = [b for s_, b in state.bids if s_ == state.seat.partner()]
    if not (len(mine) == 2 and mine[1].is_pass and len(part) == 2
            and part[0].is_double and part[1].is_double):
        return None
    other = Suit.DIAMONDS if op.suit == Suit.CLUBS else Suit.CLUBS
    order = []
    if e.suit_lengths.get(other, 0) >= 4:
        order.append((other, "the unbid minor"))
    if e.suit_lengths.get(op.suit, 0) >= 5:
        order.append((op.suit, "my own suit"))
    for suit, what in order:
        for lvl in range(2, 5):
            cand = bid(lvl, suit, why=f"{lvl}{suit.to_char()}: partner's second X is "
                                       f"takeout, {what}")
            if _is_legal_bid(cand, state):
                return cand
    return None

REOPEN_1NT = os.environ.get("BIQ_REOPEN_1NT", "1") == "1"


def _reopen_qp(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not REOPEN_1NT:
        return None
    calls = [(s_, b) for s_, b in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 3:
        return None
    (s0, op), (s1, b1), (_s2, b2) = calls
    if (s0 in (state.seat, state.seat.partner()) or op.level != 1
            or op.suit in (None, Suit.NOTRUMP) or op.is_double
            or not b1.is_pass or not b2.is_pass):
        return None
    hcp = e.hcp
    if e.suit_lengths.get(op.suit, 0) >= 4:
        return None
    lens = [e.suit_lengths.get(x, 0) for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)]
    balanced = min(lens) >= 2 and sorted(lens)[1] >= 3 and max(lens) <= 5
    if 11 <= hcp <= 16:
        best = None
        for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if x == op.suit or e.suit_lengths.get(x, 0) < 5:
                continue
            if e.suit_hcp.get(x, 0) < 2:
                continue
            if (balanced and x in (Suit.CLUBS, Suit.DIAMONDS)
                    and e.suit_hcp.get(x, 0) < 5):
                continue
            if best is None or e.suit_lengths[x] > e.suit_lengths[best]:
                best = x
        if best is not None:
            lvl = 1 if _BID_RANK[best] > _BID_RANK[op.suit] else 2
            return bid(lvl, best, why=f"{lvl}{best.to_char()}: reopening, five-card suit")
    if balanced and 11 <= hcp <= 14:
        return bid(1, Suit.NOTRUMP, why="1NT: reopening, balanced 11-14")
    return None


def _negx_opener_x_answer(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_X_OUT:
        return None
    op = state.opening_bid
    if (state.opener_seat != state.seat.partner() or op is None or op.level != 1
            or op.suit not in (Suit.CLUBS, Suit.DIAMONDS)):
        return None
    mine = [b for s_, b in state.bids if s_ == state.seat]
    part = [b for s_, b in state.bids if s_ == state.seat.partner()]
    if not (len(mine) == 1 and mine[0].is_double and len(part) == 2 and part[1].is_double):
        return None
    if state.bids and state.bids[-1][1].is_redouble:
        return None
    theirs = [b for s_, b in state.bids if s_ not in (state.seat, state.seat.partner())
              and not (b.is_pass or b.is_double or b.is_redouble)]
    if not theirs or theirs[0].suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    M = Suit.SPADES if theirs[0].suit == Suit.HEARTS else Suit.HEARTS
    if e.suit_lengths.get(M, 0) >= 4:
        lvl = _cheapest_level_over_auction(state, M)
        if e.hcp >= 10:
            lvl = max(lvl, 4)
        cand = bid(lvl, M, why=f"{lvl}{M.to_char()}: take out partner's double "
                                f"(my negative X showed {M.to_char()})")
        if _is_legal_bid(cand, state):
            return cand
    for m in sorted((Suit.CLUBS, Suit.DIAMONDS), key=lambda x: -e.suit_lengths.get(x, 0)):
        cand = bid(_cheapest_level_over_auction(state, m), m,
                   why=f"{m.to_char()}: take out partner's double, no four-card major")
        if _is_legal_bid(cand, state) and cand.level <= 4:
            return cand
    return None


def _partner_reopened_1nt(state: AuctionState) -> bool:
    calls = list(state.bids)
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) < 4:
        return False
    (s0, op), (_s1, b1), (_s2, b2), (s3, nt) = calls[:4]
    return (s0 not in (state.seat, state.seat.partner()) and op.level == 1
            and op.suit not in (None, Suit.NOTRUMP) and b1.is_pass and b2.is_pass
            and s3 == state.seat.partner() and _is_call(nt, 1, Suit.NOTRUMP))


def _reopen_1nt_advance(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not REOPEN_1NT or not _partner_reopened_1nt(state):
        return None
    mine = [b for s_, b in state.bids if s_ == state.seat]
    if len(mine) != 1 or not state.bids or not state.bids[-1][1].is_pass:
        return None
    theirs = state.opening_bid.suit if state.opening_bid is not None else None
    for M in (Suit.SPADES, Suit.HEARTS):
        if M != theirs and e.suit_lengths.get(M, 0) >= 6:
            cand = bid(4 if e.hcp >= 12 else 2, M,
                       why=f"{M.to_char()}: six-card major opposite partner's reopening 1NT")
            if _is_legal_bid(cand, state):
                return cand
    if e.hcp <= 12:
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if m != theirs and e.suit_lengths.get(m, 0) >= 6:
                cand = bid(2, m, why=f"2{m.to_char()}: six-card minor opposite partner's "
                                     f"reopening 1NT")
                if _is_legal_bid(cand, state):
                    return cand
    if e.hcp >= 13:
        cand = bid(3, Suit.NOTRUMP, why="3NT: opposite partner's reopening 1NT (11-14)")
    elif e.hcp == 12:
        cand = bid(2, Suit.NOTRUMP, why="2NT: invite opposite partner's reopening 1NT (11-14)")
    else:
        return passb(why="Pass partner's reopening 1NT (11-14)")
    return cand if _is_legal_bid(cand, state) else None

P1C_X_RESP = os.environ.get("BIQ_P1C_X_RESP", "1") == "1"
P1C_X_RESP2 = os.environ.get("BIQ_P1C_X_RESP2", "0") == "1"
S1C_X_REBID = os.environ.get("BIQ_S1C_X_REBID", "1" if P1C_X_RESP else "0") == "1"


def _s1c_x_rebid(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (S1C_X_REBID and _strong_club(system)):
        return None
    op = state.opening_bid
    if state.opener_seat != state.seat or op is None or not _is_call(op, 1, Suit.CLUBS):
        return None
    calls = list(state.bids)
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 4:
        return None
    (_s0, _op), (s1, ovc), (s2, x), (_s3, b3) = calls
    if (s1 in (state.seat, state.seat.partner()) or ovc.is_pass or ovc.is_double
            or ovc.is_redouble or ovc.suit in (None, Suit.NOTRUMP)
            or s2 != state.seat.partner() or not x.is_double or not b3.is_pass):
        return None
    t = ovc.suit
    if (P1C_X_RESP and not os.environ.get("BIQ_S1C_X_REBID")
            and ovc.level != 1 and not (P1C_X_RESP2 and ovc.level == 2)):
        return None
    if e.suit_lengths.get(t, 0) >= 5:
        return passb(why=f"Strong 1C, partner's X of {ovc.level}{t.to_char()}: "
                         f"pass, five of their suit")
    order = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]
    cands = [x_ for x_ in order if x_ != t and e.suit_lengths.get(x_, 0) >= 4]
    if not cands:
        return None
    best = max(cands, key=lambda x_: (e.suit_lengths[x_], -order.index(x_)))
    cand = bid(_cheapest_level_over_auction(state, best), best,
               why=f"Strong 1C, partner's X of {ovc.level}{t.to_char()}: my "
                   f"{e.suit_lengths[best]}-card {best.to_char()}")
    return cand if _is_legal_bid(cand, state) and cand.level <= 5 else None


STAYMAN_5M = os.environ.get("BIQ_STAYMAN_5M", "1") == "1"


def _stayman_5m_cont(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (STAYMAN_5M and _strong_club(system)):
        return None
    calls = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(calls) != 3:
        return None
    (s0, op), (s1, st), (s2, ans) = calls
    if not (s0 == state.seat.partner() and _is_call(op, 1, Suit.NOTRUMP)
            and s1 == state.seat and _is_call(st, 2, Suit.CLUBS)
            and s2 == state.seat.partner() and ans.level == 3
            and ans.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    M = ans.suit
    if e.suit_lengths.get(M, 0) >= 3 and e.hcp >= 8:
        return bid(4, M, why=f"4{M.to_char()}: fit with opener's five-card {M.to_char()} (Stayman)")
    if e.suit_lengths.get(M, 0) < 3 and e.hcp >= 9:
        return bid(3, Suit.NOTRUMP, why=f"3NT: no fit for opener's five-card {M.to_char()} (Stayman)")
    return passb(why=f"Pass opener's five-card {M.to_char()} (Stayman, weak)")


def _adv_resave_5m(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not ADV_5M_3LVL:
        return None
    mine = [b for s_, b in state.bids if s_ == state.seat and not b.is_pass]
    part = [b for s_, b in state.bids if s_ == state.seat.partner() and not b.is_pass]
    if not (len(mine) == 1 and len(part) == 1 and mine[0].level == 4
            and mine[0].suit == part[0].suit and part[0].suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    if state.opener_seat in (state.seat, state.seat.partner()):
        return None
    M = part[0].suit
    last = state.last_non_pass
    if (last is None or last[0] in (state.seat, state.seat.partner())
            or last[1].is_double or last[1].is_redouble
            or last[1].suit in (None, Suit.NOTRUMP, M) or last[1].level != 4):
        return None
    t = last[1].suit
    if e.suit_lengths.get(M, 0) >= 3 and e.suit_lengths.get(t, 0) <= 1:
        cand = bid(5, M, why=f"5{M.to_char()} over their 4{t.to_char()} after my game raise "
                             f"(partner's 3-level overcall): {e.suit_lengths[t]} {t.to_char()}")
        if _is_legal_bid(cand, state):
            return cand
    return None


BAL_1M2M = os.environ.get("BIQ_BAL_1M2M", "1") == "1"


def _balance_1m2m(state: AuctionState, e: HandEval, out: Bid) -> Optional[Bid]:
    if not BAL_1M2M or not (out.is_pass or out.is_double):
        return None
    calls = [b for _, b in state.bids]
    while calls and calls[0].is_pass:
        calls = calls[1:]
    if len(calls) != 5 or not (calls[1].is_pass and calls[3].is_pass and calls[4].is_pass):
        return None
    o, r = calls[0], calls[2]
    if not (o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and r.level == 2 and r.suit == o.suit):
        return None
    if state.opener_seat in (state.seat, state.seat.partner()):
        return None
    M = o.suit
    other = Suit.SPADES if M == Suit.HEARTS else Suit.HEARTS
    short = e.suit_lengths.get(M, 0)
    if (short <= 1 and e.hcp >= 9) or (e.suit_lengths.get(other, 0) >= 4 and e.hcp >= 12 and short <= 3):
        return double(why=f"Balancing X of their 1{M.to_char()}-2{M.to_char()} "
                          f"({short} {M.to_char()}, {e.hcp} HCP)")
    if out.is_double:
        return passb(why=f"Balancing: no X of their 2{M.to_char()} with {short} of it")
    return None


OVER_PRE_RAISE = os.environ.get("BIQ_OVER_PRE_RAISE", "1") == "1"


def _over_preempt_raise(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not OVER_PRE_RAISE:
        return None
    calls = [b for _, b in state.bids]
    while calls and calls[0].is_pass:
        calls = calls[1:]
    if len(calls) != 3 or not calls[1].is_pass:
        return None
    o, r = calls[0], calls[2]
    if not (o.level == 3 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and r.level == 4 and r.suit == o.suit):
        return None
    if state.opener_seat in (state.seat, state.seat.partner()):
        return None
    M = o.suit
    cl, di = e.suit_lengths.get(Suit.CLUBS, 0), e.suit_lengths.get(Suit.DIAMONDS, 0)
    longm = Suit.CLUBS if cl >= di else Suit.DIAMONDS
    if e.suit_lengths.get(M, 0) == 0 and e.hcp >= 10:
        if cl >= 5 and di >= 5:
            return bid(4, Suit.NOTRUMP, why=f"4NT over their 4{M.to_char()}: both minors, a void")
        if max(cl, di) >= 6:
            return bid(5, longm, why=f"5{longm.to_char()} over their 4{M.to_char()}: a void, "
                                     f"{max(cl, di)}-card suit")
    if e.suit_lengths.get(M, 0) <= 1 and max(cl, di) >= 8 and e.hcp >= 8:
        return bid(5, longm, why=f"5{longm.to_char()} over their 4{M.to_char()}: "
                                 f"{max(cl, di)}-card suit")
    return None


P1S2C_HEARTS = os.environ.get("BIQ_P1S2C_HEARTS", "1") == "1"


def _p1s2c_hearts(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1S2C_HEARTS or not _strong_club(system):
        return None
    calls = [(s_, b) for s_, b in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 4 or calls[0][0] != state.seat:
        return None
    o, r = calls[0][1], calls[2][1]
    if not (calls[1][1].is_pass and calls[3][1].is_pass
            and _is_call(o, 1, Suit.SPADES) and _is_call(r, 2, Suit.CLUBS)):
        return None
    sp, hr = e.suit_lengths.get(Suit.SPADES, 0), e.suit_lengths.get(Suit.HEARTS, 0)
    if sp >= 6 and hr >= 5:
        return bid(3, Suit.HEARTS, why="1S-2C: six spades and five hearts (3H)")
    if sp >= 6 and hr >= 4:
        return bid(2, Suit.HEARTS, why="1S-2C: four hearts beside the spades (2H)")
    return None


def _p1c_2nt_second_resp(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P1C_POS_REBIDS and _strong_club(system)):
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 5 or seq[0][0] != state.seat.partner() or not _is_call(seq[0][1], 1, Suit.CLUBS):
        return None
    pos, reb, nt, sec = seq[1][1], seq[2][1], seq[3][1], seq[4][1]
    if not (pos.level == 2 and pos.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and reb.level == 2 and reb.suit in (Suit.HEARTS, Suit.SPADES)
            and _is_call(nt, 2, Suit.NOTRUMP) and sec.level == 3
            and sec.suit not in (None, Suit.NOTRUMP, reb.suit) and not sec.is_double):
        return None
    M = reb.suit
    if e.suit_lengths.get(M, 0) >= 3:
        c = bid(3, M, why=f"3{M.to_char()}: three-card support, opener's second suit shows five (strong 1C)")
        if _is_legal_bid(c, state):
            return c
        c = bid(4, M, why=f"4{M.to_char()}: three-card support, opener's second suit shows five (strong 1C)")
        if _is_legal_bid(c, state):
            return c
    return None


P1C_JUMP_CUE = os.environ.get("BIQ_P1C_JUMP_CUE", "1") == "1"
P1C_POS_REBIDS = os.environ.get("BIQ_P1C_POS_REBIDS", "1") == "1"


def _p1c_jump_cue(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1C_JUMP_CUE or not _strong_club(system):
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 4 or seq[0][0] != state.seat or not _is_call(seq[0][1], 1, Suit.CLUBS):
        return None
    pos, reb, p4 = seq[1][1], seq[2][1], seq[3][1]
    if (P1C_REBID6 and _is_call(pos, 1, Suit.HEARTS) and reb.level == 2
            and reb.suit in (Suit.HEARTS, Suit.SPADES) and not p4.is_double
            and p4.suit not in (None, Suit.NOTRUMP, reb.suit) and p4.level <= 3
            and e.suit_lengths.get(reb.suit, 0) >= 6):
        c = bid(_cheapest_level_over_auction(state, reb.suit), reb.suit,
                why=f"Rebid six {reb.suit.to_char()} before raising partner (strong 1C)")
        if c.level <= 3 and _is_legal_bid(c, state):
            return c
    if (P1C_POS_REBIDS and pos.level == 2 and pos.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and reb.level == 2 and _is_call(p4, 2, Suit.NOTRUMP)
            and e.suit_lengths.get(reb.suit, 0) == 5):
        sec = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
               if x not in (reb.suit, pos.suit) and e.suit_lengths.get(x, 0) >= 4]
        if sec:
            c = bid(3, sec[0], why=f"3{sec[0].to_char()}: second suit after partner's 2NT (strong 1C)")
        else:
            c = bid(3, Suit.NOTRUMP, why="3NT: five-card suit only, partner's 2NT (strong 1C)")
        if _is_legal_bid(c, state):
            return c
    if (P1C_POS_REBIDS and _is_call(pos, 1, Suit.HEARTS) and reb.level == 1
            and reb.suit in (Suit.SPADES, Suit.HEARTS) and p4.level == 2
            and p4.suit not in (None, Suit.NOTRUMP, reb.suit) and not p4.is_double
            and e.suit_lengths.get(reb.suit, 0) == 5 and sorted(e.suit_lengths.values()) == [2, 3, 3, 5]):
        c = bid(2, Suit.NOTRUMP, why="2NT: 5-3-3-2 after partner's new suit (strong 1C)")
        if _is_legal_bid(c, state):
            return c
    if pos.is_double or pos.is_redouble or _is_call(pos, 1, Suit.DIAMONDS):
        return None
    if reb.is_double or reb.suit in (None, Suit.NOTRUMP) or reb.level > 3:
        return None
    if p4.is_double or p4.suit in (None, Suit.NOTRUMP) or p4.level != 4:
        return None
    t = reb.suit
    psuit = (Suit.HEARTS if _is_call(pos, 1, Suit.NOTRUMP)
             else None if _is_call(pos, 1, Suit.HEARTS) or pos.suit == Suit.NOTRUMP
             else pos.suit)
    if (P1C_POS_REBIDS and p4.suit == psuit and psuit in (Suit.CLUBS, Suit.DIAMONDS)
            and _cheapest_level_over_auction_before(state, p4) < 4):
        sup = e.suit_lengths.get(psuit, 0)
        hon = e.has_ace.get(psuit) or e.has_king.get(psuit) or e.has_queen.get(psuit)
        lvl = 6 if ((e.hcp >= 17 and sup >= 3 and hon) or (e.hcp >= 18 and sup >= 2 and hon)) else 5
        c = bid(lvl, psuit, why=f"{lvl}{psuit.to_char()}: partner's jump to 4{psuit.to_char()} "
                                f"(strong 1C), {sup} trumps")
        return c if _is_legal_bid(c, state) else None
    if p4.suit in (t, psuit):
        return None
    major = t in (Suit.HEARTS, Suit.SPADES)
    if major and _BID_RANK[p4.suit] > _BID_RANK[t]:
        return None
    def control(x):
        return e.has_ace.get(x) or e.has_king.get(x) or e.suit_lengths.get(x, 0) <= 1
    order = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES]
    for lvl in (4, 5):
        for x in order:
            if x in (t, p4.suit):
                continue
            if lvl == 4 and _BID_RANK[x] <= _BID_RANK[p4.suit]:
                continue
            if _BID_RANK[x] >= _BID_RANK[t] and lvl == 5:
                continue
            if lvl == 4 and major and _BID_RANK[x] >= _BID_RANK[t]:
                continue
            if control(x):
                c = bid(lvl, x, why=f"Cue {lvl}{x.to_char()}: partner's 4{p4.suit.to_char()} "
                                    f"agrees my {t.to_char()} (strong 1C)")
                if _is_legal_bid(c, state):
                    return c
    g = bid(4 if major else 5, t, why=f"Partner's 4{p4.suit.to_char()} agrees my "
                                      f"{t.to_char()}: game (strong 1C)")
    return g if _is_legal_bid(g, state) else None


def _pre3m_new_major(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not PRE3M_MAJOR or e.hcp < 11:
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if (len(seq) != 1 or seq[0][0] != state.seat.partner() or seq[0][1].level != 3
            or seq[0][1].suit not in (Suit.CLUBS, Suit.DIAMONDS)):
        return None
    for M in (Suit.SPADES, Suit.HEARTS):
        if e.suit_lengths.get(M, 0) >= 7:
            c = bid(4, M, why=f"4{M.to_char()}: seven-card suit over partner's preempt, {e.hcp} HCP")
            if _is_legal_bid(c, state):
                return c
    return None


def _cue_after_their_suit(state: AuctionState) -> bool:
    pa = state.seat.partner()
    idx = max(i for i, (s_, b_) in enumerate(state.bids) if s_ == pa and not b_.is_pass)
    su = state.bids[idx][1].suit
    return any(s_ not in (state.seat, pa) and not b_.is_pass and not b_.is_double
               and b_.suit == su for s_, b_ in state.bids[:idx])


NT_REBID_JUMP_F = os.environ.get("BIQ_NT_REBID_JUMP_F", "1") == "1"


def _nt_rebid_jump_forcing(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NT_REBID_JUMP_F:
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 4 or seq[0][0] != state.seat:
        return None
    o, r, n, j = (b_ for _, b_ in seq)
    if not (o.level == 1 and o.suit in (Suit.CLUBS, Suit.DIAMONDS) and r.level == 1
            and r.suit in (Suit.HEARTS, Suit.SPADES) and _is_call(n, 1, Suit.NOTRUMP)
            and j.level == 3 and j.suit not in (None, Suit.NOTRUMP, r.suit, o.suit)
            and _BID_RANK[j.suit] < _BID_RANK[r.suit]):
        return None
    if e.suit_lengths.get(r.suit, 0) >= 3:
        c = bid(3, r.suit, why=f"3{r.suit.to_char()}: three-card support after partner's forcing jump")
        if _is_legal_bid(c, state):
            return c
    return bid(3, Suit.NOTRUMP, why="3NT over partner's forcing jump after my 1NT rebid")


S1C_XADV = os.environ.get("BIQ_S1C_XADV", "1") == "1"
W2_ASK_GAME14 = os.environ.get("BIQ_W2_ASK_GAME14", "1") == "1"


def _s1c_x_majors_advance(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (S1C_XADV and _strong_club(system) and system.has("def.strong_1c.double_majors")):
        return None
    calls = [b_ for _, b_ in state.bids]
    while calls and calls[0].is_pass:
        calls = calls[1:]
    if len(calls) != 3 or not _is_call(calls[0], 1, Suit.CLUBS) or not calls[1].is_double \
            or not calls[2].is_pass:
        return None
    if state.opener_seat in (state.seat, state.seat.partner()):
        return None
    H, S = e.suit_lengths[Suit.HEARTS], e.suit_lengths[Suit.SPADES]
    M = Suit.SPADES if S > H else Suit.HEARTS
    n = max(H, S)
    if n < 3:
        return None
    lvl = 1 if (n == 3 or e.hcp <= 5) else 2 if e.hcp <= 7 else 3
    return bid(lvl, M, why=f"{lvl}{M.to_char()}: advance partner's X of their strong 1C "
                           f"({n} {M.to_char()}, {e.hcp} HCP)")

RESP_1D_2D_INV = os.environ.get("BIQ_RESP_1D_2D_INV", "0") == "1"


def _resp_1d_2d_inv(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not RESP_1D_2D_INV or _strong_club(system) or not 10 <= e.hcp <= 11:
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 3 or seq[0][0] != state.seat.partner():
        return None
    o, r, rb = (b_ for _, b_ in seq)
    if not (_is_call(o, 1, Suit.DIAMONDS) and r.level == 1 and r.suit in (Suit.HEARTS, Suit.SPADES)
            and _is_call(rb, 2, Suit.DIAMONDS)):
        return None
    M = r.suit
    if e.suit_lengths[M] == 4 and e.suit_lengths[Suit.DIAMONDS] >= 3:
        return bid(3, Suit.DIAMONDS, why=f"3D: invitational raise after 1D-1{M.to_char()}-2D ({e.hcp} HCP)")
    if e.suit_lengths[M] == 5 and (e.is_balanced or e.is_semi_balanced):
        return bid(2, Suit.NOTRUMP, why=f"2NT: invitation after 1D-1{M.to_char()}-2D ({e.hcp} HCP)")
    return None


NEGX_JUMP_GAME = os.environ.get("BIQ_NEGX_JUMP_GAME", "1") == "1"


def _negx_jump_accept(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_JUMP_GAME or e.hcp < 8:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 6:
        return None
    (s0, o), (s1, ov), (s2, x), (_s3, p3), (s4, j), (_s5, p5) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit is not None
            and s1 not in (state.seat, state.seat.partner()) and ov.level == 1
            and ov.suit not in (None, Suit.NOTRUMP) and s2 == state.seat and x.is_double
            and p3.is_pass and p5.is_pass and s4 == state.seat.partner()
            and j.level == 3 and j.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    if e.suit_lengths.get(j.suit, 0) >= 4:
        return bid(4, j.suit, why=f"4{j.suit.to_char()}: accept partner's jump after my negative X "
                                  f"({e.hcp} HCP)")
    return None


X_1NT_OVC = os.environ.get("BIQ_X_1NT_OVC", "1") == "1"


def _x_1nt_overcall(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not X_1NT_OVC or e.hcp < 8:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 2:
        return None
    (s0, o), (s1, n) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit not in (None, Suit.NOTRUMP)
            and s1 == state.seat.next().partner() and _is_call(n, 1, Suit.NOTRUMP)):
        return None
    if max(e.suit_lengths[Suit.HEARTS], e.suit_lengths[Suit.SPADES]) >= 6:
        return None
    if o.suit in (Suit.HEARTS, Suit.SPADES) and e.suit_lengths.get(o.suit, 0) >= 4:
        return None
    return double(why=f"X of their 1NT overcall: {e.hcp} HCP")


XRAISE_4M = os.environ.get("BIQ_XRAISE_4M", "1") == "1"


def _xraise_4m(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not XRAISE_4M or not 4 <= e.hcp <= 8:
        return None
    if state.vulnerability is not None and state.vulnerability.is_vulnerable(state.seat):
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 2:
        return None
    (s0, o), (s1, x) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and s1 == state.seat.next().partner() and x.is_double):
        return None
    n = e.suit_lengths.get(o.suit, 0)
    if (n >= 4 and e.voids >= 1) or (n >= 5 and (e.voids + e.singletons) >= 1) or n >= 6:
        return bid(4, o.suit, why=f"4{o.suit.to_char()} over their X: {n} trumps, shape, {e.hcp} HCP")
    return None


M_OVR1NT_RAISE = os.environ.get("BIQ_M_OVR1NT_RAISE", "1") == "1"


def _m_ovr1nt_raise(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not M_OVR1NT_RAISE:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 2:
        return None
    (s0, o), (s1, n) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and s1 == state.seat.next().partner() and _is_call(n, 1, Suit.NOTRUMP)):
        return None
    M, t, h = o.suit, e.suit_lengths.get(o.suit, 0), e.hcp
    if t < 4:
        return None
    if h <= 4:
        return (bid(2, M, why=f"2{M.to_char()} over their 1NT: {t} trumps, weak") if t >= 5
                else passb(why=f"Pass their 1NT: {t} trumps, {h} HCP"))
    if h <= 10:
        lvl = 4 if e.voids >= 1 else 3
        return bid(lvl, M, why=f"{lvl}{M.to_char()} over their 1NT: {t} trumps, {h} HCP")
    return None


NEGX_3M_CONT = os.environ.get("BIQ_NEGX_3M_CONT", "1") == "1"
S2C_3NT_26 = os.environ.get("BIQ_2C_3NT_26", "1") == "1"


def _negx_3m_cont(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_3M_CONT:
        return None
    ours = (state.seat, state.seat.partner())
    mine = [b_ for s_, b_ in state.bids if s_ == state.seat and not b_.is_pass]
    if len(mine) != 1 or not mine[0].is_double:
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) < 5 or seq[0][0] != state.seat.partner() or seq[1][0] in ours:
        return None
    if seq[2] != (state.seat, mine[0]):
        return None
    after = seq[3:]
    p3 = [(i, b_) for i, (s_, b_) in enumerate(after) if s_ == state.seat.partner()]
    if len(p3) != 1:
        return None
    i3, b3 = p3[0]
    if not (b3.level == 3 and b3.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    if any(s_ in ours for s_, _ in after[:i3]):
        return None
    M = b3.suit
    t = e.suit_lengths.get(M, 0)
    rest = after[i3 + 1:]
    if not rest:
        if t >= 4 and e.hcp >= 10:
            return bid(4, M, why=f"4{M.to_char()}: {t} trumps and {e.hcp} after partner's 3{M.to_char()}")
        return None
    if (len(rest) == 1 and rest[0][0] not in ours and rest[0][1].level == 4
            and not rest[0][1].is_double and rest[0][1].suit not in (None, Suit.NOTRUMP, M)):
        if t >= 4 and (e.singletons + e.voids) >= 1:
            c = bid(4, M, why=f"4{M.to_char()}: {t} trumps and shortness over their 4{rest[0][1].suit.to_char()}")
            if _is_legal_bid(c, state):
                return c
        return passb(why=f"Pass their 4{rest[0][1].suit.to_char()}: partner's 3{M.to_char()} was competitive")
    return None


NT_COMP_3M_3NT = os.environ.get("BIQ_NT_COMP_3M_3NT", "1") == "1"
P_LANDY_6GOOD = os.environ.get("BIQ_P_LANDY_6GOOD", "1") == "1"
REOPEN_SIDE4 = os.environ.get("BIQ_REOPEN_SIDE4", "0") == "1"
XFER_COMP_3M = os.environ.get("BIQ_XFER_COMP_3M", "1") == "1"
OVC_JUMP_4T_NEW = os.environ.get("BIQ_OVC_JUMP_4T_NEW", "1") == "1"
P1C_NT_STAYMAN = os.environ.get("BIQ_P1C_NT_STAYMAN", "1") == "1"
P1C_1M_JUMP4 = os.environ.get("BIQ_P1C_1M_JUMP4", "1") == "1"
WJO_2HON = os.environ.get("BIQ_WJO_2HON", "0") == "1"
S2_SECOND_NEG3 = os.environ.get("BIQ_S2_SECOND_NEG3", "1") == "1"
OVC_JUMP_4T_NEW21 = os.environ.get("BIQ_OVC_JUMP_4T_NEW21", "0") == "1"
H1S_SP = os.environ.get("BIQ_1H1S_SP", "0") == "1"


def _opps_bid_since(state: AuctionState, mine: Bid) -> bool:
    k = next((i for i, (s_, b_) in enumerate(state.bids) if s_ == state.seat and b_ is mine), None)
    if k is None:
        return False
    return any(s_ not in (state.seat, state.seat.partner()) and not b_.is_pass
               for s_, b_ in state.bids[k + 1:])

NT_COMP_3M_FORCE = os.environ.get("BIQ_NT_COMP_3M_FORCE", "1") == "1"


def _nt_comp_3M_force(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not NT_COMP_3M_FORCE:
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 3 or not state.bids[-1][1].is_pass:
        return None
    (s0, op), (s1, ov), (s2, pm) = seq
    me, p = state.seat, state.seat.partner()
    if not (s0 == me and _is_call(op, 1, Suit.NOTRUMP) and s1 == state.seat.next()
            and ov.level == 2 and ov.suit in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
            and not ov.is_double and s2 == p and pm.level == 3
            and pm.suit in (Suit.HEARTS, Suit.SPADES) and pm.suit != ov.suit and not pm.alert):
        return None
    M = pm.suit
    if e.suit_lengths.get(M, 0) >= 3:
        c = bid(4, M, why=f"4{M.to_char()}: partner's 3{M.to_char()} over their overcall is forcing; "
                          f"{e.suit_lengths.get(M, 0)} trumps")
    elif _has_stopper(e, ov.suit):
        c = bid(3, Suit.NOTRUMP, why=f"3NT: partner's 3{M.to_char()} is forcing; their {ov.suit.to_char()} stopped")
    else:
        return None
    return c if _is_legal_bid(c, state) else None


def _nt_comp_3m_3nt(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (NT_COMP_3M_3NT and _strong_club(system)):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 3:
        return None
    (s0, op), (s1, ov), (s2, pm) = seq
    me, p = state.seat, state.seat.partner()
    if not (s0 == me and _is_call(op, 1, Suit.NOTRUMP) and s1 not in (me, p)
            and ov.level == 2 and ov.suit in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
            and not ov.is_double and s2 == p and pm.level == 3
            and pm.suit in (Suit.CLUBS, Suit.DIAMONDS) and pm.suit != ov.suit):
        return None
    if not _has_stopper(e, ov.suit):
        return None
    c = bid(3, Suit.NOTRUMP, why=f"3NT: their {ov.suit.to_char()} stopped, partner's 3{pm.suit.to_char()} "
                                 f"over their overcall")
    return c if _is_legal_bid(c, state) else None


def _p1c_nt_stayman(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P1C_NT_STAYMAN and _strong_club(system)):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    me, p = state.seat, state.seat.partner()
    if not _uncontested(state) or len(seq) != 4:
        return None
    if not (seq[0][0] == me and _is_call(seq[0][1], 1, Suit.CLUBS)
            and seq[1][0] == p and _is_call(seq[1][1], 1, Suit.HEARTS)
            and seq[2][0] == me and _is_call(seq[2][1], 1, Suit.NOTRUMP)
            and seq[3][0] == p and _is_call(seq[3][1], 2, Suit.CLUBS)):
        return None
    if e.suit_lengths[Suit.HEARTS] >= 4:
        return bid(2, Suit.HEARTS, why="Stayman after 1C-1H-1NT: 4 hearts")
    if e.suit_lengths[Suit.SPADES] >= 4:
        return bid(2, Suit.SPADES, why="Stayman after 1C-1H-1NT: 4 spades")
    return bid(2, Suit.DIAMONDS, alert=True, why="Stayman after 1C-1H-1NT: no four-card major")


ADV_4M_OVER_4M = os.environ.get("BIQ_ADV_4M_OVER_4M", "1") == "1"


def _adv_4m_over_4m(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not ADV_4M_OVER_4M:
        return None
    me, p = state.seat, state.seat.partner()
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 3 or seq[0][0] in (me, p) or seq[1][0] != p or seq[2][0] in (me, p):
        return None
    ov, jb = seq[1][1], seq[2][1]
    if (ov.is_double or ov.suit not in (Suit.HEARTS, Suit.SPADES) or ov.level > 2
            or jb.is_double or jb.level != 4 or jb.suit not in (Suit.HEARTS, Suit.SPADES)
            or jb.suit == ov.suit or not state.bids[-1][1] is jb):
        return None
    M = ov.suit
    if e.suit_lengths[M] < 4:
        return None
    for lvl in (4, 5):
        c = bid(lvl, M, why=f"{lvl}{M.to_char()}: {e.suit_lengths[M]} trumps for partner's overcall over their "
                            f"4{jb.suit.to_char()}")
        if _is_legal_bid(c, state) and (lvl == 4 or e.suit_lengths[M] >= 5):
            return c
    return None


P_2NT_3C_ANS = os.environ.get("BIQ_P_2NT_3C_ANS", "1") == "1"


def _p_2nt_3c_answer(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P_2NT_3C_ANS and _strong_club(system)):
        return None
    me, p = state.seat, state.seat.partner()
    op = state.opening_bid
    if (op is None or state.opener_seat != p or op.level != 1
            or op.suit not in (Suit.HEARTS, Suit.SPADES)):
        return None
    if len(state.my_bids) != 1 or not _is_call(state.my_bids[0], 2, Suit.NOTRUMP):
        return None
    if len(state.partner_bids) != 2 or not _is_call(state.partner_bids[1], 3, Suit.CLUBS):
        return None
    if not state.bids[-1][1].is_pass or state.last_non_pass[0] != p:
        return None
    if e.hcp >= 12 and e.singletons == 0 and e.voids == 0:
        c = bid(3, Suit.NOTRUMP, why="3NT: answering partner's 3C ask after my 2NT limit raise (12+, no shortness)")
    else:
        c = bid(3, Suit.DIAMONDS, why="3D: answering partner's 3C ask after my 2NT limit raise")
    return c if _is_legal_bid(c, state) else None

P1C_X_PULL = os.environ.get("BIQ_P1C_X_PULL", "0") == "1"


def _p1c_x_pull(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P1C_X_PULL and _strong_club(system)):
        return None
    me, p = state.seat, state.seat.partner()
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 3 or seq[0][0] != me or not _is_call(seq[0][1], 1, Suit.CLUBS):
        return None
    (s1, ov), (s2, x) = seq[1], seq[2]
    if (s1 in (me, p) or ov.is_double or ov.level != 2 or ov.suit in (None, Suit.NOTRUMP)
            or s2 != p or not x.is_double or not state.bids[-1][1].is_pass):
        return None
    if e.suit_lengths[ov.suit] >= 5:
        return None
    order = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
    cands = [x_ for x_ in order if x_ != ov.suit]
    best = max(cands, key=lambda x_: (e.suit_lengths[x_], -_BID_RANK[x_]))
    lvl = _cheapest_level_over_auction(state, best)
    if lvl > 3:
        return None
    c = bid(lvl, best, why=f"{lvl}{best.to_char()}: strong 1C, partner's X of their "
                           f"2{ov.suit.to_char()}, {e.suit_lengths[ov.suit]} of theirs: no penalty pass")
    return c if _is_legal_bid(c, state) else None


NEGX_CUE_ANS = os.environ.get("BIQ_NEGX_CUE_ANS", "1") == "1"


def _negx_cue_answer(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_CUE_ANS:
        return None
    me, p = state.seat, state.seat.partner()
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) < 4 or seq[0][0] != p or seq[1][0] in (me, p) or seq[2] != (me, seq[2][1]):
        return None
    ov, mx = seq[1][1], seq[2][1]
    if ov.is_double or ov.suit in (None, Suit.NOTRUMP) or not mx.is_double:
        return None
    if len(state.my_bids) != 1:
        return None
    last_s, cue = seq[-1]
    if last_s != p or cue.is_double or cue.suit != ov.suit:
        return None
    if (cue.level >= 4 and cue.suit in (Suit.HEARTS, Suit.SPADES)) or cue.level >= 5:
        return None
    if [b_ for s_, b_ in seq if s_ == p][-1] is not cue or len(state.partner_bids) != 2:
        return None
    op = seq[0][1]
    for M in sorted((Suit.SPADES, Suit.HEARTS), key=lambda x: -e.suit_lengths[x]):
        if M in (ov.suit, op.suit) or e.suit_lengths[M] < 4:
            continue
        for lvl in (cue.level, cue.level + 1):
            c = bid(lvl, M, why=f"{lvl}{M.to_char()}: my major, answering partner's cue-bid "
                                f"after my negative X")
            if _is_legal_bid(c, state):
                return c
    if _has_stopper(e, ov.suit):
        c = bid(3, Suit.NOTRUMP, why="3NT: their suit stopped, answering partner's cue-bid after my negative X")
        if _is_legal_bid(c, state):
            return c
    if op.suit not in (None, Suit.NOTRUMP):
        for lvl in (cue.level, cue.level + 1):
            c = bid(lvl, op.suit, why=f"{lvl}{op.suit.to_char()}: back to partner's suit, answering "
                                      f"partner's cue-bid after my negative X")
            if _is_legal_bid(c, state):
                return c
    return None


GF_NO_PASS3 = os.environ.get("BIQ_GF_NO_PASS3", "1") == "1"
NP3_RAISE = os.environ.get("BIQ_NP3_RAISE", "1") == "1"


def _gf_no_pass3(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not GF_NO_PASS3 or not _uncontested(state):
        return None
    me, p = state.seat, state.seat.partner()
    op = state.opening_bid
    if (op is None or state.opener_seat != me or op.level != 1
            or op.suit in (None, Suit.NOTRUMP)):
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    pb = [b_ for s_, b_ in calls if s_ == p and not b_.is_pass]
    if len(pb) < 3 or len(state.my_bids) < 2:
        return None
    first_p = next(i for i, (s_, b_) in enumerate(calls) if s_ == p and not b_.is_pass)
    if any(s_ == p and b_.is_pass for s_, b_ in calls[:first_p]):
        return None
    if _strong_club(system) and _is_call(op, 1, Suit.CLUBS) and _is_call(pb[0], 1, Suit.DIAMONDS):
        return None
    if NP3_RAISE and _is_call(pb[0], 2, op.suit):
        return None
    nonpass = [(s_, b_) for s_, b_ in calls if not b_.is_pass]
    last = pb[-1]
    if nonpass[-1][1] is not last or last.level != 3 or last.suit in (None, Suit.NOTRUMP):
        return None
    X = last.suit
    if X in (Suit.HEARTS, Suit.SPADES):
        twice = sum(1 for b_ in pb if b_.suit == X) >= 2
        if e.suit_lengths[X] >= 3 or (twice and e.suit_lengths[X] >= 2):
            c = bid(4, X, why=f"4{X.to_char()}: game in partner's major (forcing auction, no pass at the three level)")
            if _is_legal_bid(c, state):
                return c
    if any(b_.suit == Suit.NOTRUMP and b_.level >= 3 for _, b_ in nonpass):
        return None
    c = bid(3, Suit.NOTRUMP, why="3NT: forcing auction, no pass at the three level")
    return c if _is_legal_bid(c, state) else None


W2_COMP_RAISE3 = os.environ.get("BIQ_W2_COMP_RAISE3", "1") == "1"


def _w2_comp_raise3(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (W2_COMP_RAISE3 and _strong_club(system)):
        return None
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat.partner() or op.level != 2
            or op.suit not in (Suit.HEARTS, Suit.SPADES)):
        return None
    if any(not b_.is_pass for b_ in state.my_bids) or len(state.partner_bids) != 1:
        return None
    if not state.rho_bids or state.rho_bids[-1].is_pass or state.rho_bids[-1].is_double \
            or state.rho_bids[-1].is_redouble:
        return None
    if any(not b_.is_pass for b_ in state.lho_bids):
        return None
    M = op.suit
    if e.suit_lengths.get(M, 0) != 3 or not (10 <= e.hcp <= 15):
        return None
    short = e.voids + e.singletons >= 1
    if short or e.hcp >= 13:
        c = bid(4, M, why=f"4{M.to_char()}: three trumps over their bid, "
                          f"{'shortness' if short else str(e.hcp) + ' HCP'} (partner's weak two)")
    else:
        c = bid(3, M, why=f"3{M.to_char()}: three trumps over their bid, {e.hcp} HCP (partner's weak two)")
    return c if _is_legal_bid(c, state) else None


RESP_PRE_SHAPE = os.environ.get("BIQ_RESP_PRE_SHAPE", "1") == "1"
P1C_REBID6 = os.environ.get("BIQ_P1C_REBID6", "1") == "1"
ADV_4NT_RKC = os.environ.get("BIQ_ADV_4NT_RKC", "1") == "1"
NT_NO_2ND = os.environ.get("BIQ_NT_NO_2ND", "1") == "1"
RESP_1NT_5H = os.environ.get("BIQ_RESP_1NT_5H", "1") == "1"
F1NT_JUMPSHIFT = os.environ.get("BIQ_F1NT_JUMPSHIFT", "0") == "1"


def _resp_pre_shape(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not RESP_PRE_SHAPE or e.hcp < 9:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 2:
        return None
    (s0, o), (s1, j) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit not in (None, Suit.NOTRUMP)
            and s1 == state.seat.next().partner() and j.level in (3, 4)
            and j.suit in (Suit.HEARTS, Suit.SPADES) and j.suit != o.suit):
        return None
    if e.suit_lengths.get(j.suit, 0) > 1:
        return None
    if o.suit in (Suit.HEARTS, Suit.SPADES) and e.suit_lengths.get(o.suit, 0) >= 4:
        c = bid(_cheapest_level_over_auction(state, o.suit), o.suit,
                why=f"Raise over their jump: four {o.suit.to_char()}, short in theirs")
        if c.level <= 5 and _is_legal_bid(c, state):
            return c
    for x in sorted((Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS),
                    key=lambda x: -e.suit_lengths.get(x, 0)):
        if x == j.suit or e.suit_lengths.get(x, 0) < 6:
            continue
        c = bid(_cheapest_level_over_auction(state, x), x,
                why=f"{x.to_char()} over their jump: six+ cards, short in theirs ({e.hcp} HCP)")
        if c.level <= 5 and _is_legal_bid(c, state):
            return c
        break
    return None


NEGX_RAISE_X = os.environ.get("BIQ_NEGX_RAISE_X", "1") == "1"


def _negx_raise_x(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_RAISE_X:
        return None
    ours = (state.seat, state.seat.partner())
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) != 7 or seq[0][0] != state.seat:
        return None
    o, ov, x1, r1, mm, r2, x2 = (b_ for _, b_ in seq)
    who = [s_ for s_, _ in seq]
    if not (o.level == 1 and o.suit in (Suit.CLUBS, Suit.DIAMONDS) and who[1] not in ours
            and who[2] == state.seat.partner() and x1.is_double and who[3] not in ours
            and who[4] == state.seat and mm.suit in (Suit.HEARTS, Suit.SPADES)
            and who[5] not in ours and r2.level == 3 and who[6] == state.seat.partner()
            and x2.is_double and state.bids[-1][1].is_pass):
        return None
    if e.suit_lengths.get(mm.suit, 0) >= 4:
        c = bid(3, mm.suit, why=f"3{mm.suit.to_char()}: back to my four-card major over partner's second X")
        if _is_legal_bid(c, state):
            return c
    return None

P1D_JUMP_RAISE = os.environ.get("BIQ_P1D_JUMP_RAISE", "0") == "1"


def _p1d_jump_raise(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P1D_JUMP_RAISE and _strong_club(system)) or not 13 <= e.hcp <= 15:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 4 or calls[0][0] != state.seat:
        return None
    o, p1, r, p2 = (b_ for _, b_ in calls)
    if not (_is_call(o, 1, Suit.DIAMONDS) and p1.is_pass and p2.is_pass
            and r.level == 1 and r.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    if e.suit_lengths.get(r.suit, 0) >= 4 and e.suit_lengths.get(Suit.DIAMONDS, 0) >= 5:
        return bid(3, r.suit, why=f"3{r.suit.to_char()}: four-card raise, {e.hcp} HCP (1D-1{r.suit.to_char()})")
    return None

NEGX_2L_MIN8 = os.environ.get("BIQ_NEGX_2L_MIN8", "0") == "1"


def _negx_2l_min8(state: AuctionState, e: HandEval, out: Bid) -> Optional[Bid]:
    if not NEGX_2L_MIN8 or not out.is_double or e.hcp > 7:
        return None
    if "negative" not in (out.explanation or "").lower():
        return None
    calls = [(s_, b_) for s_, b_ in state.bids]
    while calls and calls[0][1].is_pass:
        calls = calls[1:]
    if len(calls) != 2:
        return None
    (s0, o), (s1, ov) = calls
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit not in (None, Suit.NOTRUMP)
            and s1 not in (state.seat, state.seat.partner()) and ov.level == 2
            and ov.suit not in (None, Suit.NOTRUMP)):
        return None
    if o.suit in (Suit.HEARTS, Suit.SPADES) and e.suit_lengths.get(o.suit, 0) >= 4:
        return None
    if max(e.suit_lengths.values()) >= 7:
        return None
    return passb(why=f"Pass: {e.hcp} HCP, too weak for a negative X at the two level")


MINOR_PROBE_ANS = os.environ.get("BIQ_MINOR_PROBE_ANS", "1") == "1"
PROBE_OWN_SUIT = os.environ.get("BIQ_PROBE_OWN_SUIT", "1") == "1"


def _minor_probe_answer(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (MINOR_PROBE and MINOR_PROBE_ANS and _strong_club(system)):
        return None
    if P2C_2S_2NT_3D and _p2c_ask_cont(state, e, system) is not None:
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) < 3:
        return None
    (s1, mine), (s2, probe) = seq[-2], seq[-1]
    if not (s1 == state.seat and s2 == state.seat.partner() and mine.level == 3
            and mine.suit in (Suit.CLUBS, Suit.DIAMONDS) and probe.level == 3
            and probe.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    m = mine.suit
    if not any(s_ == state.seat.partner() and b_.suit == m and b_ is not probe for s_, b_ in seq[:-2]):
        return None
    if (PROBE_OWN_SUIT and len(seq) == 5 and seq[0][0] == state.seat.partner()
            and _is_call(seq[0][1], 1, Suit.CLUBS) and _is_call(seq[1][1], 2, Suit.CLUBS)
            and _is_call(seq[2][1], 2, probe.suit) and _is_call(mine, 3, Suit.CLUBS)):
        if e.suit_lengths.get(probe.suit, 0) >= 2:
            return bid(4, probe.suit, why=f"4{probe.suit.to_char()}: partner rebid the "
                                          f"{probe.suit.to_char()} suit, my support")
        return None
    bid_suits = {b_.suit for _, b_ in seq if b_.suit not in (None, Suit.NOTRUMP)}
    others = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
              if x not in bid_suits]
    if all(_has_stopper(e, x) for x in others):
        return bid(3, Suit.NOTRUMP, why=f"3NT: unbid suits stopped (partner's 3{probe.suit.to_char()} probe)")
    if probe.suit == Suit.HEARTS and Suit.SPADES in others and _has_stopper(e, Suit.SPADES):
        return bid(3, Suit.SPADES, why="3S: spade stopper (answering the 3H probe)")
    c = bid(4, m, why=f"4{m.to_char()}: no stopper for 3NT (partner's probe)")
    return c if _is_legal_bid(c, state) else None


def _opps_bid_after_partner_x(state: AuctionState) -> bool:
    k = max((i for i, (s_, b) in enumerate(state.bids)
             if s_ == state.seat.partner() and b.is_double), default=None)
    if k is None:
        return False
    return any(s_ not in (state.seat, state.seat.partner())
               and not (b.is_pass or b.is_double or b.is_redouble)
               for s_, b in state.bids[k + 1:])


def _s1c_forcing_pass(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (S1C_FORCING_PASS and _strong_club(system)):
        return None
    op = state.opening_bid
    if (state.opener_seat != state.seat.partner() or op is None
            or not _is_call(op, 1, Suit.CLUBS)):
        return None
    mine = [(k, b) for k, (s_, b) in enumerate(state.bids)
            if s_ == state.seat and not b.is_pass]
    if len(mine) != 1:
        return None
    k, ans = mine[0]
    if ans.is_double or ans.is_redouble or _is_call(ans, 1, Suit.DIAMONDS):
        return None
    rest = state.bids[k + 1:]
    if len(rest) != 3:
        return None
    (s1, theirs), (s2, pb), (_s3, b3) = rest
    if (s1 == state.seat.partner() or theirs.is_pass or theirs.is_double
            or theirs.is_redouble or s2 != state.seat.partner()
            or not pb.is_pass or not b3.is_pass or theirs.level >= 4):
        return None
    switch = _has_switch_1c(system)
    balanced = ((switch and _is_call(ans, 1, Suit.HEARTS))
                or (not switch and ans.suit == Suit.NOTRUMP))
    dbl = replace(Bid.make_double(),
                  explanation="Strong 1C, after partner's forcing pass: double")
    if balanced:
        if theirs.suit != Suit.NOTRUMP:
            cand = bid(3, Suit.NOTRUMP,
                       why="Strong 1C, after partner's forcing pass: 3NT, balanced")
            if _is_legal_bid(cand, state):
                return cand
        return dbl if _is_legal_bid(dbl, state) else None
    mysuit = Suit.HEARTS if (switch and _is_call(ans, 1, Suit.NOTRUMP)) else ans.suit
    if mysuit != Suit.NOTRUMP and e.suit_lengths.get(mysuit, 0) >= 8:
        for lvl in range(theirs.level, 5):
            cand = bid(lvl, mysuit,
                       why=f"Strong 1C, after partner's forcing pass: rebid my "
                           f"eight-card {mysuit.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
    return dbl if _is_legal_bid(dbl, state) else None


def _weak2_compete_4(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not WEAK2_COMPETE4:
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(nb) != 2:
        return None
    (s0, op), (s1, ov) = nb
    if not (s0 == state.seat.partner() and op.level == 2 and op.suit in (Suit.HEARTS, Suit.SPADES)
            and s1 == state.seat.next().partner() and ov.level == 4
            and ov.suit not in (None, Suit.NOTRUMP, op.suit) and not op.alert):
        return None
    M = op.suit
    if e.suit_lengths[M] < 3 or not (e.hcp >= 10 or e.suit_lengths.get(ov.suit, 0) <= 1):
        return None
    cand = bid(4, M, why=f"4{M.to_char()}: {e.suit_lengths[M]} trumps opposite the weak two, "
                         f"compete over their 4{ov.suit.to_char()}")
    return cand if _is_legal_bid(cand, state) else None


def _weak2_seven_compete(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not W2_SEVEN_4M or not _strong_club(system):
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    mine = [b for s_, b in nb if s_ == state.seat]
    if len(nb) < 3 or len(mine) != 1 or nb[0][0] != state.seat:
        return None
    op = nb[0][1]
    if not (op.level == 2 and op.suit in (Suit.HEARTS, Suit.SPADES) and not op.alert):
        return None
    M = op.suit
    last_s, last = nb[-1]
    if last_s in (state.seat, state.seat.partner()) or last.is_double or last.is_redouble:
        return None
    if not (last.level == 4 and last.suit not in (None, Suit.NOTRUMP)
            and _BID_RANK[last.suit] < _BID_RANK[M]):
        return None
    if not any(s_ == state.seat.partner() and _is_call(b, 3, M) for s_, b in nb):
        return None
    i3 = max(i for i, (s_, b) in enumerate(state.bids)
             if s_ == state.seat.partner() and _is_call(b, 3, M))
    if any(s_ == state.seat for s_, _ in state.bids[i3:]):
        return None
    if not any(s_ not in (state.seat, state.seat.partner()) and b is not last
               and b.suit == last.suit for s_, b in nb):
        return None
    if e.suit_lengths[M] < 7:
        return None
    cand = bid(4, M, why=f"4{M.to_char()}: seven-card weak two, partner raised, over their "
                         f"4{last.suit.to_char()}")
    return cand if _is_legal_bid(cand, state) else None


def _accept_1nt_3m_invite(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not ACCEPT_3M_INV:
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(nb) != 3 or any(s_ not in (state.seat, state.seat.partner()) for s_, _ in nb):
        return None
    (s0, o), (s1, r), (s2, j) = nb
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and s1 == state.seat and r.level == 1 and r.suit == Suit.NOTRUMP
            and j.level == 3 and j.suit == o.suit):
        return None
    fit = e.suit_lengths[o.suit]
    if (fit >= 3 and e.hcp >= 6) or (fit >= 2 and e.hcp >= 9):
        cand = bid(4, o.suit, why=f"4{o.suit.to_char()}: accept the invitation ({fit} trumps, {e.hcp} HCP)")
        return cand if _is_legal_bid(cand, state) else None
    return None


def _weak_escape_1nt(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not WEAK_ESCAPE_1NT or e.hcp > 9 or min(e.suit_lengths.values()) > 1:
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(nb) != 3 or any(s_ not in (state.seat, state.seat.partner()) for s_, _ in nb):
        return None
    (s0, o), (s1, r), (s2, n) = nb
    if not (s0 == state.seat.partner() and o.level == 1 and o.suit not in (None, Suit.NOTRUMP)
            and s1 == state.seat and r.level == 1 and r.suit not in (None, Suit.NOTRUMP)
            and n.level == 1 and n.suit == Suit.NOTRUMP):
        return None
    L = e.suit_lengths
    y = r.suit
    fives = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
             if s != y and L[s] >= 5]
    cand = None
    if L[y] >= 5 and fives:
        other = fives[0]
        cand = (bid(2, Suit.HEARTS, why="2H: weak 5-5, second suit hearts")
                if other == Suit.HEARTS and y == Suit.SPADES
                else bid(2, y, why=f"2{y.to_char()}: weak two-suiter, rebid my suit"))
    elif L[y] >= 6:
        cand = bid(2, y, why=f"2{y.to_char()}: weak, six-card suit over 1NT")
    elif o.suit in (Suit.CLUBS, Suit.DIAMONDS) and L[o.suit] >= 5:
        cand = bid(2, o.suit, why=f"2{o.suit.to_char()}: weak, five of partner's minor")
    return cand if cand is not None and _is_legal_bid(cand, state) else None


def _xfer_minor_3m(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not XFER_MINOR_3M:
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(nb) != 5 or any(s_ not in (state.seat, state.seat.partner()) for s_, _ in nb):
        return None
    (_, o), (_, t), (_, acc), (_, m), (_, r) = nb
    if not (o.level == 1 and o.suit == Suit.NOTRUMP and t.level == 2
            and t.suit in (Suit.DIAMONDS, Suit.HEARTS) and nb[1][0] == state.seat):
        return None
    M = Suit.HEARTS if t.suit == Suit.DIAMONDS else Suit.SPADES
    if not (acc.suit == M and m.level == 3 and m.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and r.level == 3 and r.suit == M):
        return None
    cand = bid(4, M, why=f"4{M.to_char()}: opener chose my major after my forcing 3{m.suit.to_char()}")
    return cand if _is_legal_bid(cand, state) else None


def _stayman_3nt_spades(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not STAYMAN_3NT_S or e.suit_lengths[Suit.SPADES] < 4:
        return None
    nb = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if [(s_ == state.seat, b.level, b.suit) for s_, b in nb] != [
            (True, 1, Suit.NOTRUMP), (False, 2, Suit.CLUBS),
            (True, 2, Suit.HEARTS), (False, 3, Suit.NOTRUMP)]:
        return None
    if any(s_ not in (state.seat, state.seat.partner()) for s_, _ in nb):
        return None
    cand = bid(4, Suit.SPADES, why="4S: partner's Stayman was for spades (3NT denied hearts)")
    return cand if _is_legal_bid(cand, state) else None


def _partner_new3_nt(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEW3_NT or e.hcp < 10 or not state.partner_bids or not state.my_bids:
        return None
    if state.opener_seat != state.seat.partner():
        return None
    if any(not b.is_pass for s_, b in state.bids if s_ not in (state.seat, state.seat.partner())):
        return None
    pl = state.partner_bids[-1]
    if not (pl.level == 3 and pl.suit not in (None, Suit.NOTRUMP)):
        return None
    if pl.suit in [b.suit for b in state.my_bids] + [b.suit for b in state.partner_bids[:-1]]:
        return None
    if _partner_was_forcing(state):
        return None
    cand = bid(3, Suit.NOTRUMP, why=f"3NT: partner's new 3{pl.suit.to_char()} is forcing ({e.hcp} HCP)")
    return cand if _is_legal_bid(cand, state) else None


def _opener_4m_raised(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not OPENER_4M or not state.my_bids or not state.partner_bids:
        return None
    op = state.my_bids[0]
    pl = state.partner_bids[-1]
    if not (state.opener_seat == state.seat and op.level == 1
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and pl.level == 4 and pl.suit == op.suit
            and not (op.suit == Suit.CLUBS and _strong_club(system))
            and not any(b.suit == Suit.NOTRUMP for b in state.my_bids)):
        return None
    if any(not b.is_pass for s_, b in state.bids if s_ not in (state.seat, state.seat.partner())):
        return None
    m = op.suit
    for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
        if x == m or _BID_RANK[x] <= _BID_RANK[m]:
            continue
        ln = e.suit_lengths.get(x, 0)
        if e.has_ace.get(x, False) or e.has_king.get(x, False) or ln <= 1:
            cand = bid(4, x, alert=True, why=f"Cue {x.to_char()}: control, partner's 4{m.to_char()} raise is forcing")
            if _is_legal_bid(cand, state):
                return cand
    cand = bid(5, m, why=f"5{m.to_char()}: partner's 4{m.to_char()} raise, no control to cue")
    return cand if _is_legal_bid(cand, state) else None


def _checkback_2nt(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not CHECKBACK_2NT or getattr(system, "strong_open_call", "2C") == "1C":
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) < 3 or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    (s0, b0), (s1, b1), (s2, b2) = calls[:3]
    if not (b0.level == 1 and b0.suit in (Suit.DIAMONDS, Suit.HEARTS)
            and b1.level == 1 and b1.suit in (Suit.HEARTS, Suit.SPADES)
            and _BID_RANK[b1.suit] > _BID_RANK[b0.suit]
            and s2 == s0 and b2.level == 2 and b2.suit == Suit.NOTRUMP
            and s1 == s0.partner()):
        return None
    M = b1.suit
    O = Suit.HEARTS if M == Suit.SPADES else Suit.SPADES
    ln = e.suit_lengths
    rest = calls[3:]
    opener = s0 == state.seat
    if not opener and not rest:
        if e.hcp <= 12 and (ln.get(M, 0) == 5 or (ln.get(M, 0) >= 6 and ln.get(O, 0) >= 4)):
            return bid(3, Suit.CLUBS, alert=True,
                       why=f"3C: checkback over the 2NT rebid ({ln.get(M, 0)} {M.to_char()})")
        return None
    if not rest or not (rest[0][1].level == 3 and rest[0][1].suit == Suit.CLUBS):
        return None
    if opener and len(rest) == 1:
        if M == Suit.SPADES and ln.get(Suit.HEARTS, 0) >= 4:
            return bid(3, Suit.HEARTS, why="Checkback answer: four hearts")
        if ln.get(M, 0) >= 3:
            return bid(3, M, why=f"Checkback answer: three {M.to_char()}")
        if M == Suit.HEARTS and ln.get(Suit.SPADES, 0) >= 4:
            return bid(3, Suit.SPADES, why="Checkback answer: four spades")
        return bid(3, Suit.NOTRUMP, why="Checkback answer: no fit")
    a = rest[1][1] if len(rest) >= 2 else None
    if not opener and len(rest) == 2:
        if a.suit == M:
            return bid(4, M, why=f"4{M.to_char()}: opener has three-card support")
        if a.suit == O:
            if ln.get(O, 0) >= 4:
                return bid(4, O, why=f"4{O.to_char()}: four-four fit")
            if M == Suit.SPADES:
                return bid(3, Suit.SPADES, why="3S: five spades, ask for three-card support")
            if ln.get(M, 0) >= 6:
                return bid(4, M, why=f"4{M.to_char()}: six-card suit")
            return bid(3, Suit.NOTRUMP, why="3NT: no major fit")
        if a.suit == Suit.NOTRUMP:
            if ln.get(M, 0) >= 6:
                return bid(4, M, why=f"4{M.to_char()}: six-card suit")
            return passb(why="Pass 3NT: no major fit")
        return None
    if opener and len(rest) == 3:
        c = rest[2][1]
        if a.suit == Suit.HEARTS and c.level == 3 and c.suit == Suit.SPADES:
            if ln.get(Suit.SPADES, 0) >= 3:
                return bid(4, Suit.SPADES, why="4S: three-card spade support")
            return bid(3, Suit.NOTRUMP, why="3NT: two spades")
        if c.level >= 3 and c.suit is not None:
            return passb(why="Partner placed the contract after the checkback")
        return None
    if not opener and len(rest) == 4:
        return passb(why="Opener placed the contract after the checkback")
    return None


def _stayman_minor(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not STAYMAN_MINOR:
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if not calls or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    s0, b0 = calls[0]
    if not (s0 == state.seat.partner() and b0.level == 1 and b0.suit == Suit.NOTRUMP):
        return None
    L = e.suit_lengths
    if max(L[Suit.HEARTS], L[Suit.SPADES]) >= 4 or min(L.values()) > 1:
        return None
    t = _nt_response_thresholds(system)
    if not (t["game_lo"] - 1 <= e.hcp < t["quant_lo"]):
        return None
    rest = calls[1:]
    if not rest:
        return bid(2, Suit.CLUBS, alert=True, why="2C: game values, shortness, no major (Stayman first)")
    if not (rest[0][0] == state.seat and rest[0][1].level == 2 and rest[0][1].suit == Suit.CLUBS):
        return None
    if len(rest) == 2:
        a = rest[1][1]
        m = Suit.CLUBS if L[Suit.CLUBS] >= L[Suit.DIAMONDS] else Suit.DIAMONDS
        if (L[m] >= 6 and a.level == 2
                and not (a.suit in (Suit.HEARTS, Suit.SPADES) and L[a.suit] <= 1)):
            return bid(3, m, why=f"3{m.to_char()}: six-card suit, game forcing after Stayman")
        return bid(3, Suit.NOTRUMP, why="3NT: no major fit after Stayman")
    return None


def _opener_after_f1nt(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not OPENER_F1NT or _strong_club(system):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) not in (2, 3) or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    (s0, o), (s1, r) = calls[:2]
    if not (o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and r.level == 1 and r.suit == Suit.NOTRUMP and s1 == s0.partner()):
        return None
    M = o.suit
    L = e.suit_lengths
    hcp = e.hcp
    if len(calls) == 3:
        if s1 != state.seat:
            return None
        c = calls[2][1]
        if c.level == 2 and c.suit == Suit.NOTRUMP:
            return (bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite 18-19")
                    if hcp >= 7 else passb(why="Pass 2NT: minimum"))
        if (c.level == 2 and c.suit in (Suit.CLUBS, Suit.DIAMONDS) and L[M] == 2
                and hcp <= 10 and L[c.suit] <= 4):
            return bid(2, M, why=f"2{M.to_char()}: preference, doubleton")
        if c.level == 3 and c.suit == M:
            return (bid(4, M, why=f"4{M.to_char()}: {L[M]} trumps, {hcp} HCP opposite the jump rebid")
                    if (L[M] >= 3 and hcp >= 6) or (L[M] >= 2 and hcp >= 9)
                    else passb(why=f"Pass 3{M.to_char()}: minimum"))
        return None
    if s0 != state.seat:
        return None
    flat = e.distribution in ((5, 3, 3, 2), (4, 3, 3, 3))
    if F1NT_JUMPSHIFT and not flat:
        sides = [x for x in (Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if x != M and L[x] >= 4]
        if M == Suit.HEARTS:
            sides = [x for x in (Suit.DIAMONDS, Suit.CLUBS) if L[x] >= 4]
        if sides:
            x = max(sides, key=lambda y: (L[y], _BID_RANK[y]))
            if (hcp >= 15 and (L[M] >= 6 or L[x] >= 5)) or hcp >= 17:
                cand = bid(3, x,
                           why=f"3{x.to_char()}: jump shift over the forcing 1NT ({hcp} HCP, "
                               f"{L[M]}-{L[x]})")
                if _is_legal_bid(cand, state):
                    return cand
    if (L[M] == 6 and 16 <= hcp <= 17 and e.distribution in ((6, 3, 2, 2), (6, 3, 3, 1), (6, 2, 2, 3), (6, 3, 2, 2))
            or L[M] >= 7 and 14 <= hcp <= 17):
        return bid(3, M, why=f"3{M.to_char()}: {L[M]}-card suit, {hcp} HCP over the forcing 1NT")
    if L[M] == 5 and flat:
        if 16 <= hcp <= 19:
            return bid(2, Suit.NOTRUMP, why=f"2NT: {hcp} HCP balanced over the forcing 1NT")
        if 12 <= hcp <= 15:
            m = Suit.CLUBS if L[Suit.CLUBS] >= 3 else Suit.DIAMONDS
            return bid(2, m, why=f"2{m.to_char()}: three-card minor over the forcing 1NT")
        if hcp <= 11:
            return passb(why="Pass 1NT: 5-3-3-2 minimum")
    return None


def _p1d_2h_majors(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not P1D_2H_MAJORS or not _strong_club(system):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if not calls or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    s0, b0 = calls[0]
    if not (b0.level == 1 and b0.suit == Suit.DIAMONDS):
        return None
    L = e.suit_lengths
    if len(calls) == 1 and s0 == state.seat.partner():
        if L[Suit.SPADES] == 5 and L[Suit.HEARTS] in (4, 5) and 5 <= e.hcp <= 9:
            return bid(2, Suit.HEARTS, alert=True, why="2H: both majors (5+S, 4+H), weak")
        return None
    if len(calls) >= 2 and calls[1][1].level == 2 and calls[1][1].suit == Suit.HEARTS \
            and calls[1][0] == s0.partner():
        if len(calls) == 2 and s0 == state.seat:
            if L[Suit.SPADES] >= 2:
                return bid(2, Suit.SPADES, why="2S: preference to partner's spades (both majors)")
            if L[Suit.DIAMONDS] >= 6:
                return bid(3, Suit.DIAMONDS, why="3D: six diamonds, short spades (partner's both majors)")
            return passb(why="Pass 2H: short spades (partner's both majors)")
        if len(calls) == 3 and s0 != state.seat:
            return passb(why="Pass: opener chose the major")
    return None


def _ml_2d_doubled(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not ML_2D_DOUBLED or system is None or not hasattr(system, "has"):
        return None
    ml = _multi_landy_mine(state, system)
    if (ml is None or ml.suit != Suit.DIAMONDS or ml.level != 2
            or len([b for b in state.my_bids if not b.is_pass]) != 1):
        return None
    after = state.bids[next(i for i, (s_, b_) in enumerate(state.bids)
                            if s_ == state.seat and not b_.is_pass) + 1:]
    if not (len(after) == 3 and after[0][1].is_double and after[1][1].is_pass
            and after[2][1].is_pass):
        return None
    M_ = Suit.SPADES if e.suit_lengths[Suit.SPADES] > e.suit_lengths[Suit.HEARTS] else Suit.HEARTS
    return bid(2, M_, why=f"Multi-Landy 2D doubled: show my {M_.to_char()}")


def _m1h_1s(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not M1H_1S or _strong_club(system):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) != 2 or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    (s0, o), (s1, r) = calls
    if not (s0 == state.seat and o.level == 1 and o.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and r.level == 1 and r.suit == Suit.HEARTS):
        return None
    L = e.suit_lengths
    if L[Suit.SPADES] != 4 or L[Suit.HEARTS] >= 4:
        return None
    if e.hcp >= 18 and min(L.values()) <= 1:
        return None
    return bid(1, Suit.SPADES, why="1S: four spades up the line")


def _cue_no_pass(raw: Bid, state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not CUE_NO_PASS or not raw.is_pass or not state.partner_bids:
        return None
    if any(not b_.is_pass for s_, b_ in state.bids
           if s_ not in (state.seat, state.seat.partner())):
        return None
    last_s, last = state.bids[-1] if state.bids else (None, None)
    if last is None or not last.is_pass or len(state.bids) < 2:
        return None
    ps, p = state.bids[-2]
    if ps != state.seat.partner() or p.is_pass or p.is_double or p.is_redouble:
        return None
    if p.level != 4 or p.suit in (None, Suit.NOTRUMP):
        return None
    try:
        ctx = derive_context(state)
    except Exception:
        return None
    t = ctx.trump.suit if ctx.trump is not None else None
    if t is None:
        ours = [(s_, b_) for s_, b_ in state.bids[:-2]
                if s_ in (state.seat, state.seat.partner()) and not b_.is_pass
                and not b_.is_double and not b_.is_redouble
                and b_.suit not in (None, Suit.NOTRUMP)
                and not (b_ is state.opening_bid and b_.alert
                         and b_.suit in (Suit.CLUBS, Suit.DIAMONDS))]
        for i, (s_, b_) in enumerate(ours):
            if any(s2 != s_ and b2.suit == b_.suit for s2, b2 in ours[:i]):
                t = b_.suit
                break
    if t is None or t == Suit.NOTRUMP or p.suit == t:
        return None
    if any(b_.suit == p.suit for b_ in state.my_bids if not b_.is_pass):
        return None
    if any(b_.suit == p.suit for b_ in state.partner_bids[:-1] if not b_.is_pass):
        return None
    major = t in (Suit.HEARTS, Suit.SPADES)
    if major and _BID_RANK[p.suit] > _BID_RANK[t]:
        return None
    cand = bid(4 if major else 5, t,
               why=f"Back to {t.to_char()}: partner's 4{p.suit.to_char()} is a cue below game")
    return cand if _is_legal_bid(cand, state) else None


def _p1d_2d_relay(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1D_2D_RELAY or getattr(system, "strong_open_call", "2C") != "1C":
        return None
    if state.opp_overcalled or any(not b_.is_pass for s_, b_ in state.bids
                                   if s_ not in (state.seat, state.seat.partner())):
        return None
    ours = [b_ for s_, b_ in state.bids if not b_.is_pass]
    if len(ours) < 2 or not (ours[0].level == 1 and ours[0].suit == Suit.DIAMONDS
                             and ours[1].level == 2 and ours[1].suit == Suit.DIAMONDS):
        return None
    opener = state.opener_seat == state.seat
    seq = [(b_.level, b_.suit) for b_ in ours[2:]]
    H2, S2, N2 = (2, Suit.HEARTS), (2, Suit.SPADES), (2, Suit.NOTRUMP)
    bal = e.is_balanced or e.is_semi_balanced
    if opener and not seq:
        if bal and e.hcp <= 14:
            return bid(2, Suit.HEARTS, alert=True,
                       why="Precision 1D-2D: 2H, balanced minimum (2NT after the 2S relay)")
        return None
    if not opener and seq == [H2]:
        if e.hcp >= 8:
            return bid(2, Suit.SPADES, alert=True, why="Precision 1D-2D-2H: 2S relay")
        return None
    if opener and seq == [H2, S2]:
        if bal:
            return bid(2, Suit.NOTRUMP, why="Precision 1D-2D-2H-2S: 2NT, balanced 11-14")
        if e.suit_lengths[Suit.CLUBS] >= 4:
            return bid(3, Suit.CLUBS, why="Precision 1D-2D-2H-2S: four clubs")
        return bid(3, Suit.DIAMONDS, why="Precision 1D-2D-2H-2S: diamonds, unbalanced")
    if not opener and seq == [H2, S2, N2]:
        if e.hcp >= 12:
            return bid(3, Suit.NOTRUMP, why="Precision 1D-2D-2H-2S-2NT: game, 12+")
        return bid(3, Suit.DIAMONDS, why="Precision 1D-2D-2H-2S-2NT: sign off in 3D")
    return None


def _raise_free_major(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not RAISE_FREE_MAJOR:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(calls) != 3 or calls[0][0] != state.seat:
        return None
    op, ov, fr = calls[0][1], calls[1][1], calls[2][1]
    if (op.level != 1 or op.suit in (None, Suit.NOTRUMP)
            or (op.suit == Suit.CLUBS and _strong_club(system))
            or calls[1][0] in (state.seat, state.seat.partner())
            or ov.is_double or ov.level != 1 or ov.suit in (None, Suit.NOTRUMP)
            or calls[2][0] != state.seat.partner()
            or fr.level != 2 or fr.suit not in (Suit.HEARTS, Suit.SPADES)
            or fr.suit in (op.suit, ov.suit)):
        return None
    if e.suit_lengths[fr.suit] < 3:
        if (FREE_BID_2NT and e.hcp <= 14 and _has_stopper(e, ov.suit)
                and fr.level == 2 and _is_legal_bid(bid(2, Suit.NOTRUMP), state)):
            return bid(2, Suit.NOTRUMP, why=f"2NT over partner's free 2{fr.suit.to_char()}: "
                                            f"minimum, {ov.suit.to_char()} stopped")
        return None
    lvl = 4 if e.hcp >= 16 else 3
    return bid(lvl, fr.suit, why=f"Raise partner's free 2{fr.suit.to_char()}: "
                                 f"{e.suit_lengths[fr.suit]} trumps, {e.hcp} HCP")


def _kokish_21(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not KOKISH_21 or getattr(system, "name", "") != "TwoOverOne":
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass and not (KOKISH_21C and (b_.is_double or b_.is_redouble))
           for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if s_ in ours and not b_.is_pass]
    want = [(2, Suit.CLUBS), (2, Suit.DIAMONDS), (2, Suit.HEARTS)]
    if [(b_.level, b_.suit) for _, b_ in seq[:3]] != want or seq[0][0] != state.seat.partner():
        return None
    if len(seq) == 3:
        return bid(2, Suit.SPADES, alert=True, why="Kokish: 2S relay over partner's 2H")
    if (KOKISH_21B and len(seq) == 5 and (seq[3][1].level, seq[3][1].suit) == (2, Suit.SPADES)
            and seq[4][1].level == 3 and seq[4][1].suit in (Suit.CLUBS, Suit.DIAMONDS)
            and e.suit_lengths.get(Suit.HEARTS, 0) >= 3):
        return bid(3, Suit.HEARTS, why="Kokish: 3H, heart support below game (slow)")
    if (len(seq) == 5 and (seq[3][1].level, seq[3][1].suit) == (2, Suit.SPADES)
            and (seq[4][1].level, seq[4][1].suit) == (2, Suit.NOTRUMP)):
        calls = [b_ for _, b_ in state.bids]
        i2h = next(i for i, b_ in enumerate(calls) if b_.level == 2 and b_.suit == Suit.HEARTS)
        reduced = calls[:i2h] + calls[i2h + 4:]
        red = parse_auction(state.seat, state.dealer, reduced, state.vulnerability)
        r = decide_bid(red, e, system)
        if r is not None and _is_legal_bid(r, state):
            return r
    return None


def _kokish_21_opener(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (KOKISH_21 and KOKISH_21B) or getattr(system, "name", "") != "TwoOverOne":
        return None
    ours = (state.seat, state.seat.partner())
    if any(not b_.is_pass and not (KOKISH_21C and (b_.is_double or b_.is_redouble))
           for s_, b_ in state.bids if s_ not in ours):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if s_ in ours and not b_.is_pass]
    want = [(2, Suit.CLUBS), (2, Suit.DIAMONDS), (2, Suit.HEARTS), (2, Suit.SPADES)]
    if (len(seq) != 4 or [(b_.level, b_.suit) for _, b_ in seq] != want
            or seq[0][0] != state.seat):
        return None
    h = e.suit_lengths.get(Suit.HEARTS, 0)
    if h >= 5 and e.suit_lengths.get(Suit.SPADES, 0) >= 4:
        return bid(3, Suit.SPADES, why="Kokish: hearts and S after the relay")
    m = max((Suit.CLUBS, Suit.DIAMONDS), key=lambda x: (e.suit_lengths.get(x, 0), x == Suit.CLUBS))
    if h >= 5 and e.suit_lengths.get(m, 0) >= 4:
        return bid(3, m, why=f"Kokish: hearts and {m.to_char()} after the relay")
    if h < 5 or (h == 5 and e.is_balanced):
        return bid(2, Suit.NOTRUMP, why="Kokish: 2NT, big balanced hand after the relay")
    return None


def _double_slam_save(state: AuctionState) -> Optional[Bid]:
    if not DOUBLE_SLAM_SAVE:
        return None
    ours = (state.seat, state.seat.partner())
    last = state.last_non_pass
    if last is None or last[0] in ours:
        return None
    b = last[1]
    if b.is_double or b.is_redouble or b.suit in (None, Suit.NOTRUMP) or b.level != 6:
        return None
    if sum(1 for s_, c in state.bids if s_ not in ours and not c.is_pass and not c.is_double
           and not c.is_redouble and c.level is not None and c.level >= 6) != 1:
        return None
    calls = state.bids
    if not (len(calls) >= 4 and calls[-4][0] == state.seat and not calls[-4][1].is_pass
            and calls[-4][1].level == 6 and calls[-4][1].suit not in (None, Suit.NOTRUMP, b.suit)
            and calls[-3][1].is_pass and calls[-2][1].is_pass and calls[-1][1] == b):
        return None
    return double(why=f"Double their 6{b.suit.to_char()} save over our slam")


def _open_4nt_answer(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not OPEN_4NT_ANS:
        return None
    nonpass = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if (not nonpass or nonpass[0][0] != state.seat.partner()
            or nonpass[0][1].level != 4 or nonpass[0][1].suit != Suit.NOTRUMP):
        return None
    if len(nonpass) == 3 and nonpass[1][0] == state.seat:
        if nonpass[2][0] == state.seat.partner() and nonpass[2][1].level is not None:
            return passb(why="Partner placed the contract after the 4NT opening")
        return None
    if len(nonpass) != 1:
        return None
    aces = sum(1 for x in e.has_ace.values() if x)
    if aces == 2:
        return bid(5, Suit.HEARTS, why="Answer partner's 4NT opening: two aces")
    if aces in (1, 4):
        return bid(5, Suit.CLUBS, why=f"Answer partner's 4NT opening: {aces} ace{'s' if aces > 1 else ''} (1 or 4)")
    return bid(5, Suit.DIAMONDS, why=f"Answer partner's 4NT opening: {aces} aces (0 or 3)")


def _p1d_minors_3c(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1D_MINORS_3C or getattr(system, "strong_open_call", "2C") != "1C":
        return None
    if state.opener_seat != state.seat or len(state.my_bids) != 1:
        return None
    calls = [b_ for _s, b_ in state.bids if not b_.is_pass]
    if len(calls) != 2 or any(s_ not in (state.seat, state.seat.partner())
                              for s_, b_ in state.bids if not b_.is_pass):
        return None
    o, r = calls
    if not (o.level == 1 and o.suit == Suit.DIAMONDS and r.level == 1
            and r.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    if (e.suit_lengths[Suit.DIAMONDS] >= 5 and e.suit_lengths[Suit.CLUBS] >= 5
            and e.hcp >= 13):
        return bid(3, Suit.CLUBS, why="Precision 1D-1M-3C: five-five+ minors, 13+")
    return None


def _p1d_1h_1s(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1D_1H_1S or getattr(system, "strong_open_call", "2C") != "1C":
        return None
    if state.opener_seat != state.seat or len(state.my_bids) != 1:
        return None
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(calls) != 2 or any(s_ not in (state.seat, state.seat.partner()) for s_, _b in calls):
        return None
    o, r = calls[0][1], calls[1][1]
    if not (o.level == 1 and o.suit == Suit.DIAMONDS and r.level == 1 and r.suit == Suit.HEARTS):
        return None
    if (e.suit_lengths[Suit.SPADES] >= 4 and e.suit_lengths[Suit.HEARTS] <= 3
            and (e.is_balanced or e.is_semi_balanced)):
        return bid(1, Suit.SPADES, why="Precision 1D-1H-1S: four spades, balanced (up the line)")
    return None


def _resp_1s_3h(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not RESP_1S_3H or getattr(system, "strong_open_call", "2C") == "1C":
        return None
    if state.my_bids or state.opener_seat != state.seat.partner():
        return None
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(calls) != 1 or not (calls[0][1].level == 1 and calls[0][1].suit == Suit.HEARTS):
        return None
    if (e.suit_lengths[Suit.HEARTS] == 3 and e.suit_lengths[Suit.SPADES] >= 4
            and 6 <= e.hcp <= 12):
        return bid(1, Suit.SPADES, why="1S response (4+ spades) before showing three hearts")
    return None


def _resp_1nt_misfit(raw: Bid, state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if (not RESP_1NT_MISFIT or not raw.is_pass or state.my_bids
            or not system.has("resp.major.forcing_1nt")
            or state.opener_seat != state.seat.partner()):
        return None
    calls = [b_ for _s, b_ in state.bids if not b_.is_pass]
    if len(calls) != 1 or not (calls[0].level == 1 and calls[0].suit == Suit.SPADES):
        return None
    if (4 <= e.hcp <= 5 and e.suit_lengths[Suit.SPADES] <= 1
            and max(e.suit_lengths[x] for x in (Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)) >= 5):
        cand = bid(1, Suit.NOTRUMP, why="1NT forcing: misfit, a long suit to show (4-5 HCP)")
        return cand if _is_legal_bid(cand, state) else None
    return None


def _negx_raise_comp(raw: Bid, state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NEGX_RAISE_COMP or not raw.is_pass:
        return None
    if state.opener_seat != state.seat.partner():
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    pb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if len(mine) != 1 or not mine[0].is_double or len(pb) != 2:
        return None
    ans = pb[1]
    if ans.is_double or ans.is_redouble or ans.suit in (None, Suit.NOTRUMP):
        return None
    if ans.suit in state.suit_bid_by_opps:
        return None
    ls, lb = state.bids[-1]
    if ls == state.seat.partner() or lb.is_pass or lb.is_double or lb.is_redouble:
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if [b_ for s_, b_ in seq if s_ == state.seat.partner()][-1] is not ans:
        return None
    if e.suit_lengths[ans.suit] < 4 or not (6 <= e.hcp <= 10):
        return None
    lvl = _cheapest_level_over_auction(state, ans.suit)
    if lvl > 3:
        return None
    cand = bid(lvl, ans.suit, why=f"Raise partner's {ans.suit.to_char()} in competition after my "
                                  f"negative X (4 trumps, {e.hcp} HCP)")
    return cand if _is_legal_bid(cand, state) else None


def _cue_raise_answer(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not CUE_RAISE:
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) != 3:
        return None
    (s0, o), (s1, ov), (s2, c) = calls
    if not (s0 == state.seat and o.level == 1 and o.suit in (Suit.HEARTS, Suit.SPADES)
            and s1 in (state.seat.next(), state.seat.next().next().next())
            and s2 == state.seat.partner() and ov.suit not in (None, Suit.NOTRUMP, o.suit)
            and not ov.is_double and ov.level == 2
            and c.level == 3 and c.suit == ov.suit):
        return None
    if not state.bids[-1][1].is_pass:
        return None
    mx = 13 if _strong_club(system) else 14
    shape_ok = CUE_ANSWER_SHAPE and (e.suit_lengths[o.suit] >= 6 or e.singletons or e.voids)
    if e.hcp <= mx and not shape_ok:
        return bid(3, o.suit, why=f"3{o.suit.to_char()}: minimum opposite the cue raise")
    return bid(4, o.suit, why=f"4{o.suit.to_char()}: accept the cue raise ({e.hcp} HCP)")


def _passed_2nt_raise(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not PASSED_2NT_RAISE:
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if not calls or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    s0, b0 = calls[0]
    if not (b0.level == 1 and b0.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    M = b0.suit
    resp = s0.partner()
    idx_open = next(i for i, (s, b) in enumerate(state.bids) if not b.is_pass)
    if not any(s == resp for s, _ in state.bids[:idx_open]):
        return None
    rest = calls[1:]
    if state.seat == resp and not rest:
        if e.suit_lengths.get(M, 0) >= 4 and 9 <= e.hcp <= 12:
            return bid(2, Suit.NOTRUMP, alert=True,
                       why=f"2NT: passed-hand limit raise ({e.suit_lengths.get(M, 0)} trumps, {e.hcp} HCP)")
        return None
    if not rest or not (rest[0][0] == resp and rest[0][1].level == 2
                        and rest[0][1].suit == Suit.NOTRUMP):
        return None
    if state.seat == s0 and len(rest) == 1:
        if e.hcp >= 14:
            return bid(4, M, why=f"4{M.to_char()}: accept the passed-hand limit raise ({e.hcp} HCP)")
        return bid(3, M, why=f"3{M.to_char()}: minimum opposite the passed-hand limit raise")
    if state.seat == resp and len(rest) == 2:
        a = rest[1][1]
        if (a.suit not in (M, Suit.NOTRUMP) and a.level <= 4
                and _BID_RANK[a.suit] < _BID_RANK[M] or a.level == 3 and a.suit not in (M, Suit.NOTRUMP)):
            return bid(4, M, why=f"4{M.to_char()}: accept opener's try after my limit raise")
        if a.suit == M and a.level == 3 and e.hcp >= 11:
            return bid(4, M, why=f"4{M.to_char()}: top of the passed-hand limit raise")
        return passb(why="Pass: opener placed the contract after my limit raise")
    return None


def _drury(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not DRURY or system is None or not any(k.startswith("resp.major.drury")
                                              for k in system.raw_rules):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if not calls or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    s0, b0 = calls[0]
    if not (b0.level == 1 and b0.suit in (Suit.HEARTS, Suit.SPADES)):
        return None
    M = b0.suit
    resp = s0.partner()
    idx_open = next(i for i, (s, b) in enumerate(state.bids) if not b.is_pass)
    if not any(s == resp for s, _ in state.bids[:idx_open]):
        return None
    ln = e.suit_lengths
    rest = calls[1:]
    if state.seat == resp and not rest:
        flat10 = (DRURY_11 and e.hcp == 10
                  and sorted(ln.get(s_, 0) for s_ in Suit if s_ != Suit.NOTRUMP)[0] >= 2
                  and sorted(ln.get(s_, 0) for s_ in Suit if s_ != Suit.NOTRUMP)[1] >= 3)
        if ln.get(M, 0) == 3 and 10 <= e.hcp <= 12 and not flat10:
            return bid(2, Suit.CLUBS, alert=True,
                       why=f"2C: Drury, three-card {M.to_char()} limit raise ({e.hcp} HCP)")
        return None
    if not (rest[0][0] == resp and rest[0][1].level == 2 and rest[0][1].suit == Suit.CLUBS):
        return None
    if state.seat == s0 and len(rest) == 1:
        if e.hcp <= 11:
            return bid(2, M, why=f"2{M.to_char()}: sub-minimum opposite Drury")
        if e.hcp >= 16:
            return bid(2, Suit.NOTRUMP, alert=True, why=f"2NT: {e.hcp} HCP opposite Drury")
        if M == Suit.SPADES and ln.get(Suit.HEARTS, 0) >= 4:
            return bid(2, Suit.HEARTS, why="2H: full opening with four hearts opposite Drury")
        return bid(2, Suit.DIAMONDS, alert=True, why="2D: full opening opposite Drury")
    if len(rest) < 2 or rest[1][0] != s0:
        return None
    a = rest[1][1]
    if state.seat == resp and len(rest) == 2:
        if not (ln.get(M, 0) == 3 and 10 <= e.hcp <= 12):
            return None
        if a.level == 2 and a.suit == M:
            return passb(why=f"Pass: opener's minimum after my Drury")
        if a.level == 2 and a.suit == Suit.DIAMONDS:
            return bid(3, M, why=f"3{M.to_char()}: my Drury limit raise opposite a full opening")
        if a.level == 2 and a.suit == Suit.HEARTS and M == Suit.SPADES:
            if ln.get(Suit.HEARTS, 0) >= 4:
                return bid(3, Suit.HEARTS, why="3H: four hearts opposite opener's second suit")
            return bid(3, M, why=f"3{M.to_char()}: my Drury limit raise opposite a full opening")
        if a.level == 2 and a.suit == Suit.NOTRUMP:
            if e.is_balanced:
                return bid(3, Suit.NOTRUMP, why="3NT: balanced Drury opposite 16+")
            return bid(3, M, why=f"3{M.to_char()}: Drury fit opposite 16+")
        return None
    if state.seat == s0 and len(rest) == 3 and rest[2][0] == resp:
        c = rest[2][1]
        if a.level != 2 or a.suit == M:
            return None
        if c.level == 3 and c.suit in (M, Suit.HEARTS) and c.suit != Suit.NOTRUMP:
            return bid(4, c.suit, why=f"4{c.suit.to_char()}: game opposite the Drury raise")
        if c.level == 3 and c.suit == Suit.NOTRUMP:
            if e.is_balanced:
                return passb(why="Pass 3NT: balanced opposite the Drury raise")
            return bid(4, M, why=f"4{M.to_char()}: unbalanced opposite the Drury raise")
    return None


def _p1c_1h_stayman(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not P1C_1H_STAYMAN or not _strong_club(system):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) < 3 or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    (s0, b0), (s1, b1), (s2, b2) = calls[:3]
    if not (b0.level == 1 and b0.suit == Suit.CLUBS and b1.level == 1 and b1.suit == Suit.HEARTS
            and b2.level == 1 and b2.suit == Suit.NOTRUMP and s2 == s0 and s1 == s0.partner()):
        return None
    rest = calls[3:]
    ln = e.suit_lengths
    four = [m for m in (Suit.HEARTS, Suit.SPADES) if ln.get(m, 0) >= 4]
    if state.seat == s1 and not rest:
        if P1C_1H_FLAT and four and e.distribution == (4, 3, 3, 3) and 8 <= e.hcp <= 13:
            return bid(3, Suit.NOTRUMP, why=f"3NT: flat {e.hcp} opposite 1C-1H-1NT, no Stayman")
        if four and e.hcp <= 13 and ln.get(Suit.HEARTS, 0) <= 4 and ln.get(Suit.SPADES, 0) <= 4:
            return bid(2, Suit.CLUBS, alert=True, why="2C: Stayman over 1C-1H-1NT")
        return None
    if not rest or not (rest[0][1].level == 2 and rest[0][1].suit == Suit.CLUBS):
        return None
    if state.seat == s0 and len(rest) == 1:
        if ln.get(Suit.HEARTS, 0) >= 4:
            return bid(2, Suit.HEARTS, why="Stayman answer: four hearts")
        if ln.get(Suit.SPADES, 0) >= 4:
            return bid(2, Suit.SPADES, why="Stayman answer: four spades")
        return bid(2, Suit.DIAMONDS, alert=True, why="Stayman answer: no four-card major")
    if state.seat == s1 and len(rest) == 2 and four and e.hcp <= 13:
        a = rest[1][1]
        weak = e.hcp <= 9
        if (P1C_2D_2H and a.level == 2 and a.suit == Suit.DIAMONDS
                and ln.get(Suit.HEARTS, 0) == 4 and 8 <= e.hcp):
            return bid(2, Suit.HEARTS, why="2H: four hearts over the 2D denial (game forcing)")
        if a.level == 2 and a.suit in (Suit.HEARTS, Suit.SPADES) and ln.get(a.suit, 0) >= 4:
            return bid(3 if weak else 4, a.suit,
                       why=f"{3 if weak else 4}{a.suit.to_char()}: four-four fit after Stayman")
        return bid(2 if weak else 3, Suit.NOTRUMP,
                   why=f"{2 if weak else 3}NT: no major fit after Stayman")
    if (P1C_2D_2H_READ and state.seat == s1 and len(rest) == 4
            and _is_call(rest[1][1], 2, Suit.DIAMONDS) and rest[2][0] == s1
            and _is_call(rest[2][1], 2, Suit.HEARTS) and _is_call(rest[3][1], 3, Suit.HEARTS)
            and ln.get(Suit.HEARTS, 0) == 4 and e.hcp <= 13):
        return bid(3, Suit.NOTRUMP, why="3NT: opener's 3H shows three hearts, no 4-4 fit")
    if state.seat == s0 and len(rest) == 3:
        a, c = rest[1][1], rest[2][1]
        if c.suit == Suit.NOTRUMP and c.level == 3 and a.suit == Suit.HEARTS \
                and ln.get(Suit.SPADES, 0) >= 4:
            return bid(4, Suit.SPADES, why="4S: partner's Stayman showed spades, I hold four")
        if c.suit == Suit.NOTRUMP and c.level == 2:
            return (bid(3, Suit.NOTRUMP, why="3NT: accept the invitation after Stayman")
                    if e.hcp >= 18 else passb(why="Pass 2NT: minimum after Stayman"))
        if c.level == 3 and c.suit == a.suit and a.suit in (Suit.HEARTS, Suit.SPADES):
            return (bid(4, c.suit, why=f"4{c.suit.to_char()}: accept the invitation after Stayman")
                    if e.hcp >= 18 else passb(why="Pass the invitation: minimum after Stayman"))
        if (c.suit == Suit.NOTRUMP and c.level == 3) or (c.level == 4 and c.suit == a.suit):
            return passb(why="Pass: partner placed the contract after Stayman")
    return None


def _p1c_1h_minor(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not P1C_1H_MINOR or not _strong_club(system):
        return None
    calls = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(calls) != 2 or any(s not in (state.seat, state.seat.partner()) for s, _ in calls):
        return None
    if any(b.is_double or b.is_redouble for _, b in calls):
        return None
    (s0, b0), (s1, b1) = calls
    if not (s0 == state.seat and b0.level == 1 and b0.suit == Suit.CLUBS
            and b1.level == 1 and b1.suit == Suit.HEARTS):
        return None
    L = e.suit_lengths
    lc, ld = L[Suit.CLUBS], L[Suit.DIAMONDS]
    if max(lc, ld) < 5 or e.hcp > 21:
        return None
    short = min(L.values()) <= 1
    if not (short or max(lc, ld) >= 6 or min(lc, ld) >= 4):
        return None
    m = Suit.DIAMONDS if ld >= lc else Suit.CLUBS
    return bid(2, m, why=f"2{m.to_char()}: natural over the balanced 1H, unbalanced / long minor")


def _rebid_2nt_answer(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not REBID_2NT_ANS or state.opener_seat != state.seat:
        return None
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit in (None, Suit.NOTRUMP)
            or (op.suit == Suit.CLUBS and _strong_club(system))):
        return None
    mine = [b for b in state.my_bids if not b.is_pass]
    pts = [b for b in state.partner_bids if not b.is_pass]
    if len(mine) != 2 or not pts:
        return None
    r2, pl = mine[1], pts[-1]
    if (r2.is_double or r2.is_redouble or r2.level != 2 or r2.suit in (None, Suit.NOTRUMP)
            or r2.alert or pl.is_double or pl.is_redouble
            or pl.level != 2 or pl.suit != Suit.NOTRUMP):
        return None
    p1 = pts[0]
    if len(pts) > 2 or (len(pts) == 2 and (p1.is_double or p1.is_redouble
                                           or p1.suit in (None, Suit.NOTRUMP)
                                           or p1.suit == r2.suit or p1.alert)):
        return None
    ln = e.suit_lengths
    lens = [ln.get(x, 0) for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)]
    if e.hcp >= 13 and (e.is_balanced or (min(lens) >= 2 and sum(n >= 4 for n in lens) == 1)):
        x = bid(3, Suit.NOTRUMP, why=f"3NT over partner's 2NT ({e.hcp} HCP)")
        return x if _is_legal_bid(x, state) else None
    if (len(pts) == 2 and p1.suit in (Suit.HEARTS, Suit.SPADES)
            and ln.get(p1.suit, 0) == 3):
        x = bid(4 if e.hcp >= 15 else 3, p1.suit,
                why=f"Three-card support for partner's {p1.suit.to_char()} over 2NT")
        return x if _is_legal_bid(x, state) else None
    long_s = max((Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES),
                 key=lambda x: (ln.get(x, 0), x == op.suit))
    six = ln.get(long_s, 0) >= 6
    if six and e.hcp <= 12:
        x = bid(3, long_s, why=f"Six-card {long_s.to_char()} over partner's 2NT, minimum")
    elif e.hcp >= 13 and (six or e.is_balanced or e.is_semi_balanced):
        x = bid(3, Suit.NOTRUMP, why=f"3NT over partner's 2NT ({e.hcp} HCP)")
    elif e.hcp >= 13:
        x = bid(3, op.suit, why=f"Back to my {op.suit.to_char()} over partner's 2NT ({e.hcp} HCP)")
    else:
        return None
    return x if _is_legal_bid(x, state) else None


NT_OPENER_X_MINOR = os.environ.get("BIQ_NT_OPENER_X_MINOR", "1") == "1"


def _nt_opener_x(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    if not NT_OPENER_X or state.opener_seat != state.seat:
        return None
    op = state.opening_bid
    if op is None or op.level != 1 or op.suit != Suit.NOTRUMP or len(state.my_bids) != 1:
        return None
    last = state.last_non_pass
    theirs = [b_ for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner())
              and not b_.is_pass and not b_.is_redouble]
    if len(theirs) != 1 or theirs[0].suit in (None, Suit.NOTRUMP) or theirs[0].level != 2:
        return None
    t = theirs[0].suit
    pnb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if pnb == [] and last is not None and last[0] not in (state.seat, state.seat.partner()):
        if e.suit_lengths[t] >= 4 and e.suit_hcp.get(t, 0) >= 5:
            return double(why=f"X of their 2{t.to_char()}: four of it behind them")
        return None
    redoubled = (last is not None and last[1].is_redouble
                 and last[0] not in (state.seat, state.seat.partner()))
    if len(pnb) == 1 and pnb[0].is_double and last is not None and (
            last[0] == state.seat.partner() or redoubled):
        for M in (Suit.SPADES, Suit.HEARTS):
            if M != t and e.suit_lengths[M] >= 4:
                cand = bid(_cheapest_level_over_auction(state, M), M,
                           why=f"{M.to_char()}: four-card major for partner's takeout X")
                if _is_legal_bid(cand, state) and cand.level <= 3:
                    return cand
        if NT_OPENER_X_MINOR and not NT_RESP_NEGX and system is not None and _strong_club(system):
            if t in (Suit.DIAMONDS, Suit.HEARTS) and _has_stopper(e, t):
                cand = bid(2, Suit.NOTRUMP, why=f"2NT: no major, {t.to_char()} stopped "
                                                f"(partner's takeout X of 1NT-(2{t.to_char()}))")
                if _is_legal_bid(cand, state):
                    return cand
            for m in sorted((Suit.CLUBS, Suit.DIAMONDS),
                            key=lambda x: (-e.suit_lengths[x], x != Suit.CLUBS)):
                if m != t:
                    cand = bid(_cheapest_level_over_auction(state, m), m,
                               why=f"{m.to_char()}: no major for partner's takeout X of 1NT")
                    if _is_legal_bid(cand, state) and cand.level <= 3:
                        return cand
        if NT_RESP_NEGX:
            if e.suit_lengths[t] >= 4 and e.suit_hcp.get(t, 0) >= 4:
                return None
            if _has_stopper(e, t):
                lvl = 3 if e.hcp >= 16 else 2
                cand = bid(lvl, Suit.NOTRUMP, why=f"{lvl}NT: no major, {t.to_char()} stopped "
                                                  f"(partner's negative X)")
                if _is_legal_bid(cand, state):
                    return cand
            for m in sorted((Suit.CLUBS, Suit.DIAMONDS), key=lambda x: -e.suit_lengths[x]):
                if m != t:
                    cand = bid(_cheapest_level_over_auction(state, m), m,
                               why=f"{m.to_char()}: no major for partner's negative X")
                    if _is_legal_bid(cand, state) and cand.level <= 3:
                        return cand
    return None


def _negx_responder_cont(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NT_RESP_NEGX or state.opener_seat != state.seat.partner():
        return None
    op = state.opening_bid
    if op is None or op.level != 1 or op.suit != Suit.NOTRUMP:
        return None
    if len(state.my_bids) != 1 or not state.my_bids[0].is_double or len(state.partner_bids) != 2:
        return None
    if _partnership_has_reached_game(state) or e.hcp < 10:
        return None
    ans = state.partner_bids[1]
    theirs = [b_ for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner())
              and not b_.is_pass and b_.suit not in (None,)]
    if not theirs:
        return None
    t = theirs[0].suit
    if ans.suit in (Suit.HEARTS, Suit.SPADES) and e.suit_lengths[ans.suit] >= 4:
        cand = bid(4, ans.suit, why=f"4{ans.suit.to_char()}: game on the major fit")
    elif _has_stopper(e, t) or ans.suit == Suit.NOTRUMP:
        cand = bid(3, Suit.NOTRUMP, why="3NT: game values after the negative X")
    else:
        return None
    return cand if _is_legal_bid(cand, state) else None


def _bergen_cont(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not BERGEN_OPENER or state.opener_seat != state.seat.partner():
        return None
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit not in (Suit.HEARTS, Suit.SPADES)
            or len(state.my_bids) != 1 or len(state.partner_bids) != 2
            or state.opp_overcalled):
        return None
    mb, pl = state.my_bids[0], state.partner_bids[1]
    if not (mb.level == 3 and mb.suit in (Suit.CLUBS, Suit.DIAMONDS)):
        return None
    M = op.suit
    if pl.suit in (None, M) or pl.is_double:
        return None
    if pl.suit == Suit.NOTRUMP and pl.level >= 3:
        return None
    lvl = 4 if (pl.level >= 4 or e.hcp >= (10 if mb.suit == Suit.CLUBS else 12)) else 3
    cand = bid(lvl, M, why=f"{lvl}{M.to_char()}: answer to partner's "
                          f"{pl.level}{pl.suit.to_char()} after my Bergen raise")
    return cand if _is_legal_bid(cand, state) else bid(4, M, why="4M after Bergen")


def _nt2_minors_cont(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NT2_MINORS or state.opener_seat != state.seat.partner():
        return None
    op = state.opening_bid
    if (op is None or op.level != 2 or op.suit != Suit.NOTRUMP
            or len(state.my_bids) != 1 or len(state.partner_bids) != 2):
        return None
    if not (state.my_bids[0].level == 3 and state.my_bids[0].suit == Suit.SPADES):
        return None
    pl = state.partner_bids[1]
    if pl.level != 4 or pl.suit is None or pl.suit == Suit.NOTRUMP:
        return None
    L = e.suit_lengths
    m = pl.suit if pl.suit in (Suit.CLUBS, Suit.DIAMONDS) else (
        Suit.CLUBS if L[Suit.CLUBS] >= L[Suit.DIAMONDS] else Suit.DIAMONDS)
    if pl.suit == m and e.hcp >= 10:
        cand = bid(4, Suit.NOTRUMP, alert=True,
                   why=f"RKC for {m.to_char()} after 2NT-3S-4{m.to_char()}")
    else:
        cand = bid(5, m, why=f"5{m.to_char()}: game in the minor after 2NT-3S")
    return cand if _is_legal_bid(cand, state) else None


def _opener_xfer_3nt(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not NT2_XFER_CONT or state.opener_seat != state.seat:
        return None
    op = state.opening_bid
    if (op is None or op.level != 2 or op.suit != Suit.NOTRUMP
            or len(state.my_bids) != 2 or len(state.partner_bids) != 2):
        return None
    x, acc = state.partner_bids[0], state.my_bids[1]
    if not (x.level == 3 and x.suit in (Suit.DIAMONDS, Suit.HEARTS)
            and acc.level == 3 and acc.suit == {Suit.DIAMONDS: Suit.HEARTS, Suit.HEARTS: Suit.SPADES}[x.suit]
            and state.partner_bids[1].level == 3
            and state.partner_bids[1].suit == Suit.NOTRUMP):
        return None
    if any(not b.is_pass for s_, b in state.bids if s_ not in (state.seat, state.seat.partner())):
        return None
    M = acc.suit
    if e.suit_lengths[M] < 3:
        return None
    cand = bid(4, M, why=f"4{M.to_char()}: three-card fit for partner's five")
    return cand if _is_legal_bid(cand, state) else None


def _opener_3nt_to_major(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not OPENER_3NT_TO_MAJOR or state.opener_seat != state.seat:
        return None
    op = state.opening_bid
    pl = state.partner_bids[-1] if state.partner_bids else None
    if (op is None or pl is None or not (pl.level == 3 and pl.suit == Suit.NOTRUMP)
            or op.suit in (None, Suit.NOTRUMP)):
        return None
    if op.level == 1 and op.suit == Suit.CLUBS and _strong_club(system):
        return None
    if op.level == 2:
        if op.suit == Suit.CLUBS or _strong_club(system) or not state.partner_bids \
                or not (state.partner_bids[0].level == 2
                        and state.partner_bids[0].suit == Suit.NOTRUMP):
            return None
    elif op.level != 1:
        return None
    if any(s_ not in (state.seat, state.seat.partner()) and not b.is_pass
           for s_, b in state.bids):
        return None
    if min(e.suit_lengths.values()) > 1:
        return None
    mine = [b for b in state.my_bids if b.suit in (Suit.HEARTS, Suit.SPADES)]
    own = [b.suit for b in mine if e.suit_lengths.get(b.suit, 0) >= 6]
    pm = [b.suit for b in state.partner_bids[:-1]
          if b.suit in (Suit.HEARTS, Suit.SPADES) and not b.alert
          and e.suit_lengths.get(b.suit, 0) >= 3]
    jumped, last, seen = False, None, set()
    for s_, b in state.bids:
        if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
            continue
        if s_ == state.seat and b.suit != Suit.NOTRUMP and b.suit not in seen and last:
            cheapest = last[0] if _BID_RANK[b.suit] > _BID_RANK[last[1]] else last[0] + 1
            jumped = jumped or (b.level - cheapest >= 2
                                and b.suit not in state.suit_bid_by_partner)
        if s_ == state.seat:
            seen.add(b.suit)
        last = (b.level, b.suit)
    M = own[0] if own else (pm[-1] if pm and not jumped else None)
    if M is None:
        return None
    cand = bid(4, M, why=f"4{M.to_char()} over partner's 3NT: "
                         f"{e.suit_lengths[M]} {M.to_char()} and a short suit")
    return cand if _is_legal_bid(cand, state) else None
WEAK_2D_ASK_CONT = os.environ.get("BIQ_WEAK_2D_ASK_CONT", "1") == "1"


MINORS_4NT = os.environ.get("BIQ_MINORS_4NT", "1") == "1"
MINORS_4NT_LOW = os.environ.get("BIQ_MINORS_4NT_LOW", "1") == "1"
ADV_5M_VALUES = os.environ.get("BIQ_ADV_5M_VALUES", "1") == "1"
ADV_5M_3LVL = os.environ.get("BIQ_ADV_5M_3LVL", "1") == "1"
ADV_6M_VOID = os.environ.get("BIQ_ADV_6M_VOID", "1") == "1"
KOKISH_21 = os.environ.get("BIQ_KOKISH_21", "1") == "1"
KOKISH_21B = os.environ.get("BIQ_KOKISH_21B", "1") == "1"
P2D_ANSWERS = os.environ.get("BIQ_P2D_ANSWERS", "1") == "1"
GHESTEM_NO_3C = os.environ.get("BIQ_GHESTEM_NO_3C", "1") == "1"
KOKISH_21C = os.environ.get("BIQ_KOKISH_21C", "1") == "1"
W2D_OVC_LIGHT = os.environ.get("BIQ_W2D_OVC_LIGHT", "1") == "1"
W2_OVC_2S = os.environ.get("BIQ_W2_OVC_2S", "1") == "1"
SMOLEN_2D = os.environ.get("BIQ_SMOLEN_2D", "1") == "1"
QUANT_POS_RANGE = os.environ.get("BIQ_QUANT_POS_RANGE", "1") == "1"
LEAP_MICH_MAJORS = os.environ.get("BIQ_LEAP_MICH_MAJORS", "1") == "1"
W2_NEW6 = os.environ.get("BIQ_W2_NEW6", "1") == "1"
S1C_CUE_NET_LONG = os.environ.get("BIQ_S1C_CUE_NET_LONG", "1") == "1"
REOPEN_X_PASS4 = os.environ.get("BIQ_REOPEN_X_PASS4", "1") == "1"
S2C_POSITIVE = os.environ.get("BIQ_2C_POSITIVE", "1") == "1"
PRE3M_MAJOR = os.environ.get("BIQ_PRE3M_MAJOR", "1") == "1"
NEGX_THEIR_NT = os.environ.get("BIQ_NEGX_THEIR_NT", "1") == "1"
W2_OVC_GAME7 = os.environ.get("BIQ_W2_OVC_GAME7", "1") == "1"
ADV_5M_2T = os.environ.get("BIQ_ADV_5M_2T", "1") == "1"
P1C_INT_1NT = os.environ.get("BIQ_P1C_INT_1NT", "1") == "1"
OVC_4M_ON = os.environ.get("BIQ_OVC_4M_ON", "1") == "1"
ADV_CUE_CONT = os.environ.get("BIQ_ADV_CUE_CONT", "1") == "1"
P2C_ASK_MAJ = os.environ.get("BIQ_P2C_ASK_MAJ", "1") == "1"
P2D_GAME_LONG = os.environ.get("BIQ_P2D_GAME_LONG", "1") == "1"
DOUBLE_SLAM_SAVE = os.environ.get("BIQ_DOUBLE_SLAM_SAVE", "1") == "1"
F1NT_MAJOR = os.environ.get("BIQ_F1NT_MAJOR", "1") == "1"
MINOR_PROBE = os.environ.get("BIQ_MINOR_PROBE", "1") == "1"
MINOR_PROBE_RAISE = os.environ.get("BIQ_MINOR_PROBE_RAISE", "1") == "1"
M3_REBID_MAJ = os.environ.get("BIQ_M3_REBID_MAJ", "1") == "1"


def _uncontested(state: AuctionState) -> bool:
    ours = (state.seat, state.seat.partner())
    return all(b_.is_pass for s_, b_ in state.bids if s_ not in ours)


def _minor_probe_follow(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (MINOR_PROBE and MINOR_PROBE_RAISE and _strong_club(system) and _uncontested(state)):
        return None
    seq = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if len(seq) < 4:
        return None
    (s1, raise_), (s2, probe), (s3, back) = seq[-3:]
    me, p = state.seat, state.seat.partner()
    if not (s1 == p and s2 == me and s3 == p and raise_.level == 3
            and raise_.suit in (Suit.CLUBS, Suit.DIAMONDS) and probe.level == 3
            and probe.suit in (Suit.HEARTS, Suit.SPADES)
            and back.level == 4 and back.suit == raise_.suit
            and _bid_minor_naturally(state, raise_.suit)):
        return None
    c = bid(5, raise_.suit, why=f"5{raise_.suit.to_char()}: partner has no stopper for 3NT (after my probe)")
    return c if _is_legal_bid(c, state) else None


def _bid_minor_naturally(state: AuctionState, m: Suit) -> bool:
    calls = [b_ for _, b_ in state.bids]
    for k, (s_, b_) in enumerate(state.bids):
        if s_ != state.seat or b_.suit != m:
            continue
        if b_.level == 1 and m == Suit.CLUBS and all(c.is_pass for c in calls[:k]):
            continue
        if (b_.level == 1 and m == Suit.DIAMONDS and state.opening_bid is not None
                and _is_call(state.opening_bid, 1, Suit.CLUBS)
                and state.opener_seat == state.seat.partner()):
            continue
        return True
    return False


def _minors_4nt_advance(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not MINORS_4NT or not state.partner_bids:
        return None
    pl = state.partner_bids[-1]
    if not (pl.level == 4 and pl.suit == Suit.NOTRUMP):
        return None
    ours = (state.seat, state.seat.partner())
    if sum(not b.is_pass for s_, b in state.bids if s_ in ours) != 1:
        return None
    opp = [b for s_, b in state.bids if s_ not in ours and not b.is_pass]
    lv_ok = (2, 3, 4) if MINORS_4NT_LOW else (4,)
    if not opp or opp[-1].is_double or opp[-1].level not in lv_ok \
            or opp[-1].suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    L = e.suit_lengths
    m = Suit.DIAMONDS if L[Suit.DIAMONDS] > L[Suit.CLUBS] else Suit.CLUBS
    cand = bid(5, m, why=f"5{m.to_char()}: partner's 4NT over their "
                         f"4{opp[-1].suit.to_char()} is for the minors")
    return cand if _is_legal_bid(cand, state) else None


STRONG_2C_ASK = os.environ.get("BIQ_STRONG_2C_ASK", "1") == "1"


STRONG_2C_ASK_WEAK_RAISE = os.environ.get("BIQ_STRONG_2C_ASK_WEAK_RAISE", "1") == "1"
STRONG_2C_ASK_CONTESTED = os.environ.get("BIQ_STRONG_2C_ASK_CONTESTED", "1") == "1"
STRONG_2C_LONG_MINOR = os.environ.get("BIQ_STRONG_2C_LONG_MINOR", "1") == "1"
STRONG_2C_LATER_FIT = os.environ.get("BIQ_STRONG_2C_LATER_FIT", "1") == "1"


def _strong_2c_long_minor(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not STRONG_2C_LONG_MINOR or getattr(system, "strong_open_call", "2C") == "1C":
        return None
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat or op.level != 2
            or op.suit != Suit.CLUBS or len(state.my_bids) < 2):
        return None
    if any(not b.is_pass for s_, b in state.bids
           if s_ not in (state.seat, state.seat.partner())):
        return None
    m = state.my_bids[1].suit
    if (state.my_bids[1].level != 3 or m not in (Suit.CLUBS, Suit.DIAMONDS)
            or e.suit_lengths.get(m, 0) < 7):
        return None
    pl = state.partner_bids[-1] if state.partner_bids else None
    if pl is None:
        return None
    if pl.level == 3 and pl.suit == Suit.NOTRUMP and len(state.my_bids) == 2:
        cand = bid(4, m, why=f"4{m.to_char()}: {e.suit_lengths[m]}-card suit over partner's 3NT (slam try)")
    elif (pl.level == 5 and pl.suit == m and state.my_bids[-1].level == 4
            and state.my_bids[-1].suit == m):
        cand = bid(6, m, why=f"6{m.to_char()}: partner raised my {e.suit_lengths[m]}-card suit")
    else:
        return None
    return cand if _is_legal_bid(cand, state) else None


def _strong_2c_slam_ask(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not STRONG_2C_ASK or getattr(system, "strong_open_call", "2C") == "1C":
        return None
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat or op.level != 2
            or op.suit != Suit.CLUBS):
        return None
    contested = any(not b.is_pass for s_, b in state.bids
                    if s_ not in (state.seat, state.seat.partner()))
    pl = state.partner_bids[-1] if state.partner_bids else None
    if contested:
        if not (STRONG_2C_ASK_CONTESTED and pl is not None and pl.level == 4
                and pl.suit not in (None, Suit.NOTRUMP)
                and e.suit_lengths.get(pl.suit, 0) >= 4):
            return None
    elif len(state.my_bids) < 2:
        return None
    if any(b.level == 4 and b.suit == Suit.NOTRUMP
           for b in list(state.my_bids) + list(state.partner_bids)):
        return None
    if pl is None or pl.suit in (None, Suit.NOTRUMP) or pl.level != 4:
        return None
    pcalls = [b for b in state.partner_bids if not b.is_pass]
    if (STRONG_2C_ASK_WEAK_RAISE and e.hcp < 25 and pl.suit in (Suit.HEARTS, Suit.SPADES)
            and pl.suit in state.suit_bid_by_me
            and pcalls and pcalls[0].level == 2 and pcalls[0].suit == Suit.DIAMONDS
            and all((b.level == 3 and b.suit == Suit.CLUBS)
                    or (KOKISH_21 and b.level == 2 and b.suit == Suit.SPADES
                        and getattr(system, "name", "") == "TwoOverOne")
                    for b in pcalls[1:-1])):
        return None
    cand = bid(4, Suit.NOTRUMP, alert=True,
               why=f"4NT: strong 2C opener in the slam zone ({e.hcp} HCP)")
    return cand if _is_legal_bid(cand, state) else None

STRONG_2C_NT_SIGNOFF = os.environ.get("BIQ_2C_NT_SIGNOFF", "0") == "1"

P1C1D_STAYMAN_3S = os.environ.get("BIQ_P1C1D_STAYMAN_3S", "0") == "1"


def _p1c1d_stayman_3s(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not P1C1D_STAYMAN_3S or not _strong_club(system) or not _uncontested(state):
        return None
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    me, p = state.seat, state.seat.partner()
    if len(calls) not in (6, 7) or any(s_ not in (me, p) for s_, _ in calls):
        return None
    want = [(1, Suit.CLUBS), (1, Suit.DIAMONDS), (1, Suit.NOTRUMP), (2, Suit.CLUBS), (2, Suit.HEARTS),
            (2, Suit.NOTRUMP), (3, Suit.SPADES)]
    if any(not _is_call(b_, lv, su) for (_, b_), (lv, su) in zip(calls, want)):
        return None
    opener = calls[0][0]
    if len(calls) == 6 and opener == me and e.suit_lengths.get(Suit.SPADES, 0) == 4 and e.hcp <= 17:
        return bid(3, Suit.SPADES, why="3S: four spades too, opposite partner's Stayman 2NT")
    if len(calls) == 7 and opener == p and e.suit_lengths.get(Suit.SPADES, 0) >= 4:
        return bid(4, Suit.SPADES, why="4S: partner's 3S shows four spades, the 4-4 fit")
    return None

P2C_2NT_3D = os.environ.get("BIQ_P2C_2NT_3D", "1") == "1"
P2C_2S_2NT_3D = os.environ.get("BIQ_P2C_2S_2NT_3D", "1") == "1"


def _p2c_ask_cont(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not (P2C_2NT_3D or P2C_2S_2NT_3D) or not _strong_club(system):
        return None
    me, p = state.seat, state.seat.partner()
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if calls and calls[-1][0] not in (me, p) and calls[-1][1].is_double:
        calls = calls[:-1]
    if len(calls) < 4 or any(s_ not in (me, p) for s_, _ in calls):
        return None
    if any(b_.is_double or b_.is_redouble for _, b_ in calls):
        return None
    toks = [b_ for _, b_ in calls]
    if not (_is_call(toks[0], 2, Suit.CLUBS) and _is_call(toks[1], 2, Suit.DIAMONDS)):
        return None
    ln = e.suit_lengths
    if calls[0][0] == me and P2C_2NT_3D and _is_call(toks[2], 2, Suit.NOTRUMP) \
            and _is_call(toks[3], 3, Suit.DIAMONDS):
        if len(toks) == 4 and ln.get(Suit.SPADES, 0) <= 1:
            return bid(3, Suit.HEARTS, alert=True,
                       why="3H: answer to partner's 3D ask, short spades")
        return None
    if calls[0][0] == p and P2C_2NT_3D and len(toks) == 5 and _is_call(toks[2], 2, Suit.NOTRUMP) \
            and _is_call(toks[3], 3, Suit.DIAMONDS) and calls[3][0] == me and _is_call(toks[4], 3, Suit.HEARTS):
        if _has_stopper(e, Suit.SPADES):
            return bid(3, Suit.NOTRUMP, why="3NT: spades stopped opposite partner's short spades")
        return bid(4, Suit.CLUBS, why="4C: partner's short spades, mine unstopped")
    if calls[0][0] == me and P2C_2S_2NT_3D and len(toks) == 6 and _is_call(toks[2], 2, Suit.SPADES) \
            and _is_call(toks[3], 2, Suit.NOTRUMP) and _is_call(toks[4], 3, Suit.DIAMONDS) \
            and _is_call(toks[5], 3, Suit.SPADES) and ln.get(Suit.SPADES, 0) >= 3:
        return bid(4, Suit.SPADES, why="4S: three spades opposite partner's five")
    if calls[0][0] == p and P2C_2S_2NT_3D and len(toks) == 5 and _is_call(toks[2], 2, Suit.SPADES) \
            and _is_call(toks[3], 2, Suit.NOTRUMP) and _is_call(toks[4], 3, Suit.DIAMONDS):
        if ln.get(Suit.SPADES, 0) >= 5:
            return bid(3, Suit.SPADES, why="3S: five spades opposite partner's maximum, no major")
        if _has_stopper(e, Suit.SPADES) and _has_stopper(e, Suit.HEARTS):
            return bid(3, Suit.NOTRUMP, why="3NT: both majors stopped opposite partner's maximum")
        return bid(4, Suit.CLUBS, why="4C: partner's maximum with clubs, a major unstopped")
    return None


def _strong_2c_nt_signoff(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if not STRONG_2C_NT_SIGNOFF or getattr(system, "strong_open_call", "2C") == "1C":
        return None
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat or not _is_call(op, 2, Suit.CLUBS)
            or any(not b.is_pass for s_, b in state.bids if s_ not in (state.seat, state.seat.partner()))):
        return None
    mine = [b for b in state.my_bids if not b.is_pass]
    his = [b for b in state.partner_bids if not b.is_pass]
    if not his or not _is_call(his[0], 2, Suit.DIAMONDS):
        return None
    if len(mine) == 4 and _is_call(mine[1], 2, Suit.HEARTS) and len(his) == 4 and _is_call(his[1], 2, Suit.SPADES):
        mine = [mine[0]] + mine[2:]; his = [his[0]] + his[2:]
    if len(mine) != 3 or len(his) != 3 or not _is_call(mine[1], 2, Suit.NOTRUMP):
        return None
    ask, ans, pl = his[1], mine[2], his[2]
    if ask.level != 3 or ans.level != 3 or pl.level != 4 or pl.suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    if ask.suit == Suit.DIAMONDS:
        M = Suit.HEARTS
    elif ask.suit == Suit.HEARTS:
        M = Suit.SPADES
    elif ask.suit == Suit.CLUBS and ans.suit in (Suit.HEARTS, Suit.SPADES):
        M = ans.suit
    else:
        return None
    if pl.suit != M:
        return None
    return passb(why=f"Pass: partner's 4{M.to_char()} after my 2NT rebid is a sign-off")


ANSWER_OPENER_DBL = os.environ.get("BIQ_ANSWER_OPENER_DBL", "1") == "1"


def _answer_opener_double(state: AuctionState, e: HandEval) -> Optional[Bid]:
    if not ANSWER_OPENER_DBL:
        return None
    me, partner = state.seat, state.seat.partner()
    calls = [(s_, b) for s_, b in state.bids if not b.is_pass]
    if len(calls) < 4 or calls[0][0] != partner or calls[-1][0] != partner \
            or not calls[-1][1].is_double:
        return None
    op = calls[0][1]
    if op.suit is None or op.suit == Suit.NOTRUMP or op.level != 1:
        return None
    mine = [(i, b) for i, (s_, b) in enumerate(calls) if s_ == me]
    if len(mine) != 1 or sum(s_ == partner for s_, _ in calls) != 2:
        return None
    i_m, mb = mine[0]
    if (mb.is_double or mb.is_redouble or mb.suit is None
            or mb.suit in (Suit.NOTRUMP, op.suit)):
        return None
    if mb.level == 2 and i_m == 1:
        return None
    tb = calls[-2][1]
    if (calls[-2][0] in (me, partner) or tb.is_double or tb.is_redouble
            or tb.suit is None or tb.suit == Suit.NOTRUMP or tb.level > 3
            or tb.suit in (op.suit, mb.suit)):
        return None
    L = e.suit_lengths
    if L[tb.suit] > 3:
        return None
    order = []
    if L[op.suit] >= 4:
        order.append((op.suit, f"{L[op.suit]}-card support for partner"))
    order.append((mb.suit, "rebid my suit"))
    if L[op.suit] == 3:
        order.append((op.suit, "3-card preference"))
    for suit, why in order:
        for lvl in (1, 2, 3):
            cand = bid(lvl, suit, why=f"Partner's double of their "
                                      f"{tb.level}{tb.suit.to_char()} is takeout: {why}")
            if _is_legal_bid(cand, state):
                return cand
    return None


def _safe_forced_bid(state: AuctionState, eval_: HandEval,
                     system) -> Optional[Bid]:
    pl = state.partner_bids[-1]
    last_level = state.last_level or 1
    last_suit = state.last_suit_bid

    def _cheapest_legal_level(target: Suit) -> int:
        if last_suit is None:
            return 1
        if _BID_RANK[target] > _BID_RANK[last_suit]:
            return last_level
        return last_level + 1

    my_suits = {b.suit for b in state.my_bids
                if not b.is_pass and b.suit not in (None, Suit.NOTRUMP)
                and not (CUE_AGREED_STRICT and b.alert)}
    agreed = [b.suit for b in state.partner_bids[:-1]
              if not b.is_pass and b.suit in my_suits
              and not (CUE_AGREED_STRICT and b.alert)]
    if CUE_AGREED_STRICT and agreed:
        T0 = agreed[-1]
        top = max((b.level for b in list(state.my_bids) + list(state.partner_bids[:-1])
                   if not b.is_pass and b.suit == T0), default=0)
        if (T0 not in (Suit.HEARTS, Suit.SPADES) or top < 3
                or pl.level is None or pl.level < 3):
            agreed = []
    if (agreed and pl.suit is not None and pl.suit != Suit.NOTRUMP
            and pl.suit not in my_suits and pl.suit != agreed[-1]
            and not state.opp_overcalled):
        T = agreed[-1]
        game = 4 if T in (Suit.HEARTS, Suit.SPADES) else 5
        for x in sorted((x for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                         if x != T and eval_.has_ace.get(x, False)),
                        key=lambda x: (_cheapest_legal_level(x), _BID_RANK[x])):
            lvl = _cheapest_legal_level(x)
            if lvl < game or (lvl == game and _BID_RANK[x] < _BID_RANK[T]):
                cand = bid(lvl, x, why=f"Sanity: partner's {pl.suit.to_char()} is a cue-bid; "
                                       f"cue my ace of {x.to_char()} back")
                if _is_legal_bid(cand, state):
                    return cand
        for lvl in (game, _cheapest_legal_level(T)):
            cand = bid(lvl, T, why=f"Sanity: partner's {pl.suit.to_char()} is a cue-bid; "
                                   f"back to the agreed {T.to_char()}")
            if lvl <= 5 and _is_legal_bid(cand, state):
                return cand

    if (FORCED_NT_FIRST and pl.suit not in (None, Suit.NOTRUMP)
            and (eval_.suit_lengths.get(pl.suit, 0) == 3
                 or (eval_.suit_lengths.get(pl.suit, 0) == 4
                     and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
                     and _cheapest_legal_level(pl.suit) >= 4))
            and pl.suit not in [b.suit for b in state.partner_bids[:-1]]
            and pl.suit not in state.suit_bid_by_me
            and eval_.voids == 0
            and not (state.opening_bid is not None and state.opener_seat == state.seat
                     and state.opening_bid.suit == Suit.NOTRUMP)
            and not any(eval_.suit_lengths[x] >= 6 for x in state.suit_bid_by_me
                        if x in (Suit.HEARTS, Suit.SPADES))
            and all(eval_.suit_lengths[x] >= 2 or x in state.suit_bid_by_partner
                    for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS))
            and not (state.opening_bid is not None and state.opener_seat == state.seat
                     and state.opening_bid.level >= 2
                     and not (state.opening_bid.level == 2
                              and state.opening_bid.suit == Suit.CLUBS))):
        for lvl in (1, 2, 3):
            cand = bid(lvl, Suit.NOTRUMP, why=f"{lvl}NT: notrump hand, partner's new "
                                              f"{pl.suit.to_char()} not raised")
            if _is_legal_bid(cand, state):
                return cand

    if (FORCED_NT_FIRST and pl.suit not in (None, Suit.NOTRUMP)
            and eval_.suit_lengths.get(pl.suit, 0) == 2
            and [b.suit for b in state.partner_bids[:-1] if not b.is_pass].count(pl.suit) >= 1
            and not pl.alert):
        lvl = _cheapest_legal_level(pl.suit)
        if lvl <= (4 if pl.suit in (Suit.HEARTS, Suit.SPADES) else 3):
            cand = bid(lvl, pl.suit, why=f"Sanity: two-card support for partner's "
                                         f"rebid {pl.suit.to_char()}")
            if _is_legal_bid(cand, state):
                return cand

    if (FORCING_FIXES and pl.level == 3 and pl.suit == Suit.CLUBS and not pl.alert):
        ours = set(state.suit_bid_by_me) | set(state.suit_bid_by_partner)
        if all(_has_stopper(eval_, x) for x in
               (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if x not in ours):
            cand = bid(3, Suit.NOTRUMP, why=f"3NT over partner's forcing 3{pl.suit.to_char()}: "
                                            "unbid suits stopped")
            if _is_legal_bid(cand, state):
                return cand

    if (pl.suit is not None and pl.suit != Suit.NOTRUMP
            and eval_.suit_lengths.get(pl.suit, 0) >= 3):
        lvl = _cheapest_legal_level(pl.suit)
        if (FORCED_CUE and lvl == 4 and pl.suit in (Suit.HEARTS, Suit.SPADES)
                and not _partnership_has_reached_game(state)):
            for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS):
                if (_BID_RANK[x] < _BID_RANK[pl.suit] and x not in state.suit_bid_by_partner
                        and (eval_.has_ace.get(x, False) or eval_.has_king.get(x, False))):
                    cand = bid(4, x, alert=True,
                               why=f"Cuebid 4{x.to_char()}: control, fit for partner's {pl.suit.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand
                    break
        if (M3_REBID_MAJ and _strong_club(system) and lvl == 4 and pl.level == 3
                and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and not _bid_minor_naturally(state, pl.suit)
                and not _partnership_has_reached_game(state)
                and not any(b_.suit == Suit.NOTRUMP and b_.level >= 3 for _, b_ in state.bids)):
            op_ = state.opening_bid
            mj = [M for M in (Suit.SPADES, Suit.HEARTS)
                  if M in state.suit_bid_by_me and eval_.suit_lengths.get(M, 0) >= 5
                  and state.opener_seat == state.seat and op_ is not None
                  and _is_call(op_, 1, M)]
            if mj:
                M = mj[0]
                cand = bid(3, M, why=f"3{M.to_char()}: rebid my {eval_.suit_lengths[M]}-card major "
                                     f"over partner's new 3{pl.suit.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand
        if (MINOR_PROBE and _strong_club(system) and lvl == 4 and pl.level == 3
                and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and (not MINOR_PROBE_RAISE or (_bid_minor_naturally(state, pl.suit)
                                               and _uncontested(state)))
                and not any(b_.suit == Suit.NOTRUMP and b_.level >= 3 for _, b_ in state.bids)):
            for M in (Suit.HEARTS, Suit.SPADES):
                cand = bid(3, M, why=f"3{M.to_char()}: probe for 3NT over partner's 3{pl.suit.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand
        if lvl <= 4:
            cand = bid(lvl, pl.suit, why="Sanity: raise partner's suit")
            if _is_legal_bid(cand, state):
                return cand

    own_major5 = any(eval_.suit_lengths.get(m, 0) >= 5
                     and m in state.suit_bid_by_me
                     for m in (Suit.HEARTS, Suit.SPADES))
    nt_ok = eval_.singletons == 0 and eval_.voids == 0
    if (GF_3NT and not nt_ok and eval_.voids == 0 and eval_.singletons == 1
            and state.suit_bid_by_partner):
        single = next(x for x in eval_.suit_lengths
                      if eval_.suit_lengths[x] == 1)
        nt_ok = (single in state.suit_bid_by_partner
                 and all(_has_stopper(eval_, x) or eval_.suit_lengths[x] >= 5
                         for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                   Suit.CLUBS)
                         if x not in state.suit_bid_by_partner))
    if (nt_ok and eval_.hcp >= 9
            and last_level >= 2 and not own_major5):
        cand = bid(3, Suit.NOTRUMP, why="Sanity: 3NT with values")
        if _is_legal_bid(cand, state) and last_level <= 3:
            return cand

    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if eval_.suit_lengths[s] >= 5:
            lvl = _cheapest_legal_level(s)
            if lvl <= 4:
                cand = bid(lvl, s, why=f"Sanity: rebid {s.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand

    if eval_.is_balanced or eval_.is_semi_balanced:
        target_level = max(2, last_level)
        if (last_suit == Suit.NOTRUMP) and target_level == last_level:
            target_level += 1
        if target_level <= 3:
            cand = bid(target_level, Suit.NOTRUMP,
                       why="Sanity: balanced NT")
            if _is_legal_bid(cand, state):
                return cand

    cand = bid(3, Suit.NOTRUMP, why="Sanity: last-resort 3NT")
    if _is_legal_bid(cand, state):
        return cand

    return None


def _forced_continuation(state: AuctionState, eval_: HandEval,
                         system) -> Optional[Bid]:
    pl = state.partner_bids[-1]
    if pl.is_pass or pl.is_double or pl.is_redouble or pl.suit is None:
        return None
    mine = [b for b in state.my_bids
            if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None]
    pnat = [b for b in state.partner_bids
            if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None]
    if not mine:
        return None
    L = eval_.suit_lengths

    def _try(level, suit, why):
        cand = bid(level, suit, why=f"Forcing: {why}")
        return cand if _is_legal_bid(cand, state) else None

    if (state.opener_seat == state.seat and len(mine) == 2 and len(pnat) == 2
            and mine[0].level == 1 and mine[0].suit == Suit.NOTRUMP
            and pnat[0].level == 2 and pnat[0].suit in (Suit.DIAMONDS, Suit.HEARTS)):
        M = Suit.HEARTS if pnat[0].suit == Suit.DIAMONDS else Suit.SPADES
        if (mine[1].level == 3 and mine[1].suit == M
                and pl.suit not in (M, Suit.NOTRUMP) and pl.level <= 4):
            return _try(4, M, f"partner's {pl.level}{pl.suit.to_char()} is a "
                              f"cue-bid after my super-accept; 4{M.to_char()}")

    if (state.opener_seat == state.seat and len(mine) == 2 and len(pnat) == 2
            and mine[0].level == 1 and mine[0].suit == Suit.NOTRUMP
            and pnat[0].level == 2 and pnat[0].suit == Suit.CLUBS
            and mine[1].level == 2
            and pl.level == 3 and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)):
        if L[pl.suit] >= 4:
            return _try(4, pl.suit, f"1NT-2C-x-3{pl.suit.to_char()} is forcing; "
                                    f"raise with {L[pl.suit]}")
        return _try(3, Suit.NOTRUMP, f"1NT-2C-x-3{pl.suit.to_char()} is forcing; 3NT")

    if (state.opener_seat == state.seat and len(mine) == 2 and len(pnat) == 2
            and mine[0].level == 1
            and pnat[0].level == 1 and pnat[0].suit in (Suit.HEARTS, Suit.SPADES)
            and mine[1].level == 2 and mine[1].suit == pnat[0].suit
            and pl.level == 2 and pl.suit == Suit.NOTRUMP):
        M = pnat[0].suit
        short = eval_.singletons + eval_.voids > 0
        if L[M] >= 4 and (eval_.hcp >= 15 or (eval_.hcp >= 13 and short)):
            return _try(4, M, f"accept the 2NT game try ({eval_.hcp} HCP)")
        if L[M] == 3 and eval_.hcp >= 14 and eval_.is_balanced:
            return _try(3, Suit.NOTRUMP, f"accept the 2NT game try, 3-card raise")
        return _try(3, M, f"decline the 2NT game try in 3{M.to_char()}")

    if (pl.level == 4 and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and any(b.suit == Suit.NOTRUMP and b.level <= 3 for b in mine)
            and not derive_context(state, system).last_4c_is_gerber):
        m = pl.suit
        if (m == Suit.CLUBS and len(pnat) == 2 and pnat[0].level == 2
                and pnat[0].suit == Suit.DIAMONDS and mine[0].level == 2
                and mine[0].suit == Suit.CLUBS and _our_side_opened_strong_2c(state, system)):
            for M in (Suit.HEARTS, Suit.SPADES):
                if L[M] >= 4:
                    return _try(4, M, f"answer 4C ask: four {M.to_char()}")
            return _try(4, Suit.DIAMONDS, "answer 4C ask: no four-card major")
        shown = {b.suit for b in pnat[:-1] if b.suit in (Suit.HEARTS, Suit.SPADES)}
        if (pnat and mine[0].suit == Suit.NOTRUMP and mine[0].level in (1, 2)
                and state.opener_seat == state.seat
                and pnat[0].suit in (Suit.DIAMONDS, Suit.HEARTS)
                and pnat[0].level == mine[0].level + 1):
            if not any(b.suit == pnat[0].suit for b in pnat[1:-1]):
                shown.discard(pnat[0].suit)
            shown.add(Suit.HEARTS if pnat[0].suit == Suit.DIAMONDS else Suit.SPADES)
        majors = [M for M in shown if L[M] >= 2]
        if not majors:
            majors = [M for M in (Suit.HEARTS, Suit.SPADES)
                      if L[M] >= 5 and M in state.suit_bid_by_me]
        if majors:
            M = max(majors, key=lambda x: (L[x], x == Suit.SPADES))
            c = _try(4, M, f"partner's 4{m.to_char()} after my NT; back to "
                           f"4{M.to_char()}")
            if c is not None:
                return c
        return _try(5, m, f"partner's 4{m.to_char()} after my NT is a slam "
                          f"try; sign off in 5{m.to_char()}")
    return None


def _legalize(b: Bid, state: AuctionState) -> Optional[Bid]:
    if b is None or b.is_pass or b.suit is None:
        return None
    if b.is_double or b.is_redouble:
        return None
    if LEGALIZE_STRICT and b.alert:
        return None
    if LEGALIZE_2ND and (b.explanation or "").startswith("Second suit"):
        return None
    ex_ = b.explanation or ""
    if LEGALIZE_MORE and ((ex_.startswith("Natural ") and " overcall" in ex_)
                          or ex_.startswith(("Decline UCB", "Landy pass-or-correct",
                                             "Landy preference", "Weak jump overcall",
                                             "Truscott"))):
        return None
    last_suit = next((x for _s, x in reversed(state.bids)
                      if not x.is_pass and not x.is_double
                      and not x.is_redouble), None)
    if last_suit is None:
        return b if _is_legal_bid(b, state) else None
    if (LEGALIZE_3RD and ex_.startswith("Rebid ") and "card suit" in ex_
            and sum(1 for x in state.my_bids if x.suit == b.suit) >= 2
            and "7-card" not in ex_ and "8-card" not in ex_
            and (last_suit.is_double or last_suit.level >= 3
                 or any(x.is_double for _s, x in state.bids[-3:]))):
        return None

    if (LEGALIZE_GF_RAISE and "(GF)" in ex_ and b.suit not in (None, Suit.NOTRUMP)
            and b.suit in state.suit_bid_by_partner):
        game = 4 if b.suit in (Suit.HEARTS, Suit.SPADES) else 5
        for lv in range(b.level, game + 1):
            cand = bid(lv, b.suit, why=f"{b.explanation} [legalized from {b.level}{b.suit.to_char()}]")
            if _is_legal_bid(cand, state):
                return cand
    if (LEGALIZE_2C_REBID and ex_.startswith("Natural rebid 2")
            and b.suit in (Suit.HEARTS, Suit.SPADES) and len(state.my_bids) == 1
            and state.opener_seat == state.seat and state.opening_bid is not None
            and state.opening_bid.level == 2 and state.opening_bid.suit == Suit.CLUBS
            and len(state.partner_bids) == 1 and state.partner_bids[0].level == 2
            and state.partner_bids[0].suit == Suit.DIAMONDS):
        for lv in range(b.level, 5):
            cand = bid(lv, b.suit, why=f"{b.explanation} [legalized from {b.level}{b.suit.to_char()}]")
            if _is_legal_bid(cand, state):
                return cand

    if LEGALIZE_SAME:
        last_seat = next((s_ for s_, x in reversed(state.bids)
                          if not x.is_pass and not x.is_double and not x.is_redouble), None)
        if last_seat == state.seat and last_suit.suit == b.suit and last_suit.level >= b.level:
            return None

    if b.suit == Suit.NOTRUMP:
        if b.level != 1:
            return None
        if LEGALIZE_STRICT and (
                any(x.level == 1 and x.suit == Suit.NOTRUMP
                    for x in state.my_bids)
                ):
            return None
        new_level = (last_suit.level if last_suit.suit != Suit.NOTRUMP
                     else last_suit.level + 1)
        if new_level != 2:
            return None
        if LEGALIZE_1NT_OVC and (b.explanation or "").startswith("1NT overcall"):
            return None
        if LEGALIZE_NT_ADV_ONLY and not (b.explanation or "").startswith("Advance takeout"):
            return None
        upgraded = bid(2, Suit.NOTRUMP,
                       why=f"{b.explanation} [legalized 1NT→2NT]")
        return upgraded if _is_legal_bid(upgraded, state) else None
    if (b.level == last_suit.level
            and _BID_RANK[b.suit] > _BID_RANK[last_suit.suit]):
        return b
    new_level = last_suit.level + (
        0 if _BID_RANK[b.suit] > _BID_RANK[last_suit.suit] else 1)
    if new_level > 7:
        return None
    if new_level - b.level > 1:
        return None
    if new_level >= 5:
        return None
    is_game_now = (
        (b.suit == Suit.NOTRUMP and new_level >= 4)
        or (b.suit in (Suit.HEARTS, Suit.SPADES) and new_level >= 5)
        or (b.suit in (Suit.CLUBS, Suit.DIAMONDS) and new_level >= 6))
    was_game_already = (
        (b.suit == Suit.NOTRUMP and b.level >= 3)
        or (b.suit in (Suit.HEARTS, Suit.SPADES) and b.level >= 4)
        or (b.suit in (Suit.CLUBS, Suit.DIAMONDS) and b.level >= 5))
    if is_game_now and was_game_already:
        return None
    upgraded = bid(new_level, b.suit,
                   why=f"{b.explanation} [legalized from "
                       f"{b.level}{b.suit.to_char()}]")
    return upgraded if _is_legal_bid(upgraded, state) else None


def _sanity_wrap(raw: Bid, state: AuctionState, eval_: HandEval,
                 system) -> Bid:
    try:
        if (X_LONG_MAJOR and raw.is_double
                and (raw.explanation or "").startswith("Takeout double")
                and "NT later" not in (raw.explanation or "")):
            theirs = set(state.suit_bid_by_opps)
            cands = [m for m in (Suit.SPADES, Suit.HEARTS) if m not in theirs
                     and m not in state.suit_bid_by_partner
                     and (eval_.suit_lengths[m] >= 6 and eval_.hcp <= 16
                          or eval_.suit_lengths[m] == 5 and eval_.hcp <= 13)]
            if cands:
                m = max(cands, key=lambda x: eval_.suit_lengths[x])
                lv = _cheapest_level_over_auction(state, m)
                if lv <= (3 if eval_.suit_lengths[m] >= 6 else 2):
                    cand = bid(lv, m, why=f"{lv}{m.to_char()}: {eval_.suit_lengths[m]}-card "
                                          f"major instead of a takeout double ({eval_.hcp} HCP)")
                    if _is_legal_bid(cand, state):
                        return cand
        p3 = _p1d_minors_3c(state, eval_, system)
        if p3 is not None and _is_legal_bid(p3, state):
            return p3
        r13 = _resp_1s_3h(state, eval_, system)
        if r13 is not None and _is_legal_bid(r13, state):
            return r13
        p1s = _p1d_1h_1s(state, eval_, system)
        if p1s is not None and _is_legal_bid(p1s, state):
            return p1s
        dss = _double_slam_save(state)
        if dss is not None and _is_legal_bid(dss, state):
            return dss
        kk = _kokish_21(state, eval_, system)
        if kk is not None and _is_legal_bid(kk, state):
            return kk
        kko = _kokish_21_opener(state, eval_, system)
        if kko is not None and _is_legal_bid(kko, state):
            return kko
        rfm = _raise_free_major(state, eval_, system)
        if rfm is not None and _is_legal_bid(rfm, state):
            return rfm
        o4 = _open_4nt_answer(state, eval_)
        if o4 is not None and _is_legal_bid(o4, state):
            return o4
        pr2 = _p1d_2d_relay(state, eval_, system)
        if pr2 is not None and _is_legal_bid(pr2, state):
            return pr2
        if (X_54_MAJOR and not raw.is_pass and not raw.is_double
                and raw.level == 2 and raw.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and "natural overcall" in (raw.explanation or "")
                and not state.my_bids and not state.partner_bids):
            op_ = state.opening_bid
            if (op_ is not None and op_.level == 1 and op_.suit in (Suit.HEARTS, Suit.SPADES)
                    and len([b_ for _s, b_ in state.bids if not b_.is_pass]) == 1):
                om = Suit.HEARTS if op_.suit == Suit.SPADES else Suit.SPADES
                if (eval_.suit_lengths[raw.suit] == 5 and eval_.suit_lengths[om] >= 4
                        and eval_.suit_lengths[op_.suit] <= 1 and eval_.hcp >= 11):
                    return double(why=f"Takeout X of 1{op_.suit.to_char()}: four "
                                      f"{om.to_char()} and five {raw.suit.to_char()}, short {op_.suit.to_char()}")
        cb = _checkback_2nt(state, eval_, system)
        if cb is not None and _is_legal_bid(cb, state):
            return cb
        of = _opener_after_f1nt(state, eval_, system)
        if of is not None and _is_legal_bid(of, state):
            return of
        sm = _stayman_minor(state, eval_, system)
        if sm is not None and _is_legal_bid(sm, state):
            return sm
        pm = _p1d_2h_majors(state, eval_, system)
        if pm is not None and _is_legal_bid(pm, state):
            return pm
        cr = _cue_raise_answer(state, eval_, system)
        if cr is not None and _is_legal_bid(cr, state):
            return cr
        ms = _m1h_1s(state, eval_, system)
        if ms is not None and _is_legal_bid(ms, state):
            return ms
        md = _ml_2d_doubled(state, eval_, system)
        if md is not None and _is_legal_bid(md, state):
            return md
        pr = _passed_2nt_raise(state, eval_, system)
        if pr is not None and _is_legal_bid(pr, state):
            return pr
        if not _is_legal_bid(raw, state):
            legalized = _legalize(raw, state)
            if (legalized is not None and legalized.level > raw.level
                    and (raw.explanation or "").lower().startswith(("simple raise", "3-card simple raise"))):
                legalized = None
            if (LEGALIZE_4_LONG and legalized is not None and legalized.level >= 4
                    and legalized.level > raw.level and raw.suit not in (None, Suit.NOTRUMP)
                    and "(GF)" not in (raw.explanation or "")
                    and not (raw.explanation or "").startswith("Natural rebid 2")):
                ln_ = eval_.suit_lengths[raw.suit]
                if not (ln_ >= 6 or (raw.suit in state.suit_bid_by_partner and ln_ >= 4)):
                    raw = passb(why=f"Pass: {raw} was outbid and {legalized} needs a longer suit "
                                    f"({ln_} cards); not at the four level")
                    legalized = None
            if raw.is_pass:
                pass
            elif legalized is not None:
                raw = legalized
            else:
                raw = passb(why=f"Sanity: illegal {raw} → pass")

        partner_spoke_last = (state.last_non_pass is not None
                              and state.last_non_pass[0] == state.seat.partner())

        if (raw.is_pass and partner_spoke_last
                and (raw.explanation or "").startswith("Sanity: illegal")):
            sub = (_strong_2c_slam_ask(state, eval_, system)
                   or _strong_2c_long_minor(state, eval_, system))
            if sub is not None:
                return sub
        if raw.is_pass and partner_spoke_last:
            sub = (_cue_continuation(state, eval_, system=system)
                   or _minors_4nt_advance(state, eval_)
                   or _answer_opener_double(state, eval_)
                   or _opener_3nt_to_major(state, eval_, system)
                   or _opener_xfer_3nt(state, eval_)
                   or _nt2_minors_cont(state, eval_)
                   or _nt1_relay_cont(state, eval_)
                   or _bergen_cont(state, eval_)
                   or _strong_1c_cue_net(state, eval_, system)
                   or _nt_opener_x(state, eval_, system)
                   or _negx_responder_cont(state, eval_)
                   or _rebid_2nt_answer(state, eval_, system)
                   or _opener_4m_raised(state, eval_, system)
                   or _minor_3m_resp_cont(state, eval_, system)
                   or _partner_new3_nt(state, eval_)
                   or _stayman_3nt_spades(state, eval_)
                   or _xfer_minor_3m(state, eval_)
                   or _accept_1nt_3m_invite(state, eval_)
                   or _weak_escape_1nt(state, eval_)
                   or _negx_second_double(state, eval_)
                   or _negx_opener_x_answer(state, eval_)
                   or _s1c_x_rebid(state, eval_, system))
            if sub is not None:
                return sub
        if raw.is_pass and not partner_spoke_last:
            sub = (_nt_opener_x(state, eval_, system) or _weak2_compete_4(state, eval_)
                   or _reopen_qp(state, eval_) or _weak2_seven_compete(state, eval_, system))
            if sub is not None:
                return sub

        op_ = state.opening_bid
        prec_2c_raise = (FORCING_FIXES and _strong_club(system) and op_ is not None
                         and op_.level == 2 and op_.suit == Suit.CLUBS
                         and state.opener_seat == state.seat
                         and state.partner_bids and state.partner_bids[-1].suit == Suit.CLUBS)
        if (raw.is_pass and partner_spoke_last and not prec_2c_raise
                and not (SUPERACC_8 and (raw.explanation or "").startswith("Weak: pass the super-accept"))
                and not (P2NT_LIMIT and (raw.explanation or "").startswith("Limit 2NT: pass"))
                and not (OPENER_PASS_REBID and (raw.explanation or "").endswith("rebid: minimum, no fit"))
                and not (LIMITED_PASS_21 and (raw.explanation or "").startswith("Pass partner's 2")
                         and ": not forcing (" in (raw.explanation or ""))
                and _partner_was_forcing(state)):
            sub = _safe_forced_bid(state, eval_, system)
            if sub is not None:
                return sub

        if (raw.is_pass and partner_spoke_last
                and _our_side_opened_strong_2c(state, system)
                and not _partnership_has_reached_game(state)):
            sub = _safe_forced_bid(state, eval_, system)
            if sub is not None:
                return sub

        if (raw.is_pass and state.opp_overcalled and state.my_bids
                and not (raw.explanation or "").startswith("Overcaller rebid — 6+")):
            for mb in state.my_bids:
                s = mb.suit
                if (s is None or s == Suit.NOTRUMP
                        or eval_.suit_lengths.get(s, 0) < 6):
                    continue
                ls = state.last_suit_bid
                if ls is None:
                    lvl = 1
                elif _BID_RANK[s] > _BID_RANK[ls]:
                    lvl = state.last_level
                else:
                    lvl = state.last_level + 1
                long_ = eval_.suit_lengths.get(s, 0)
                partner_silent = all(b.is_pass for b in state.partner_bids)
                times = sum(1 for b in state.my_bids if b.suit == s)
                if (lvl == 3 and partner_silent and long_ < 7
                        and eval_.hcp < 15):
                    continue
                if times >= 2 and long_ < 7:
                    continue
                first_ = next(((s_, b_) for s_, b_ in state.bids if not b_.is_pass), None)
                rho_last = (state.last_non_pass is not None
                            and state.last_non_pass[0] == Seat((state.seat + 3) % 4)
                            and not state.last_non_pass[1].is_pass)
                if (OVC_RHO_BID_PASS and lvl == 3 and partner_silent and rho_last
                        and first_ is not None and first_[0] not in (state.seat, state.seat.partner())
                        and long_ <= 7 and eval_.hcp <= 15):
                    return passb(why=f"Overcaller: RHO bid again, partner silent: no "
                                     f"third-level {s.to_char()} with {eval_.hcp} HCP")
                if (COMPETE_WEAK6 and lvl == 3 and long_ == 6 and eval_.hcp <= 8
                        and not any(b_.suit == s for b_ in state.partner_bids)):
                    continue
                first = next(((s_, b_) for s_, b_ in state.bids if not b_.is_pass), None)
                if (PREEMPT_NO_REBID and partner_silent and first is not None
                        and first[0] == state.seat and first[1].suit == s
                        and s != Suit.CLUBS and first[1].level >= 2
                        and eval_.hcp <= 11):
                    continue
                pnb = [b_ for b_ in state.partner_bids if not b_.is_pass and not b_.is_double]
                raised = any(b_.suit == s for b_ in pnb)
                cue_raised = any(b_.suit in state.suit_bid_by_opps for b_ in pnb)
                if (COMPETE_GAME and s in (Suit.HEARTS, Suit.SPADES) and lvl <= 4
                        and (raised and (eval_.singletons + eval_.voids) >= 1 or cue_raised)):
                    cand = bid(4, s, why=f"4{s.to_char()}: six-card major and partner's "
                                         f"{'cue ' if cue_raised else ''}raise in competition")
                    if _is_legal_bid(cand, state):
                        return cand
                if (COMPETE_GAME7 and s in (Suit.HEARTS, Suit.SPADES) and long_ >= 7
                        and eval_.losers <= 5 and lvl <= 4):
                    cand = bid(4, s, why=f"4{s.to_char()}: {long_}-card major, {eval_.losers} "
                                         f"losers, in competition")
                    if _is_legal_bid(cand, state):
                        return cand
                if 2 <= lvl <= 3:
                    cand = bid(lvl, s,
                               why=f"Compete: rebid own 6+ {s.to_char()} "
                                   f"(don't sell out below game)")
                    if _is_legal_bid(cand, state):
                        return cand

        if (raw.is_pass and not raw.explanation
                and not state.opp_overcalled
                and len(state.my_bids) == 1 and len(state.partner_bids) == 2
                and state.my_bids[0].level == 1
                and state.my_bids[0].suit == Suit.NOTRUMP):
            M, x = state.partner_bids[0], state.partner_bids[1]
            if (M.level == 1 and M.suit in (Suit.HEARTS, Suit.SPADES)
                    and x.level == 2 and x.suit not in (None, Suit.NOTRUMP, M.suit)
                    and _BID_RANK[x.suit] < _BID_RANK[M.suit]):
                lM = eval_.suit_lengths.get(M.suit, 0)
                lx = eval_.suit_lengths.get(x.suit, 0)
                lh = eval_.suit_lengths.get(Suit.HEARTS, 0)
                if (M.suit == Suit.SPADES and x.suit != Suit.HEARTS
                        and lh >= 5 and lM <= 2 and lx <= 2):
                    cand = bid(2, Suit.HEARTS,
                               why="1S-1NT-2m: 5+ hearts, no fit for either suit")
                    if _is_legal_bid(cand, state):
                        return cand
                if lM >= 2 and lM >= lx:
                    cand = bid(2, M.suit,
                               why=f"Preference to opener's major "
                                   f"({lM} {M.suit.to_char()} vs {lx} {x.suit.to_char()})")
                    if _is_legal_bid(cand, state):
                        return cand

        if (raw.is_pass
                and state.opener_seat == state.seat
                and not state.opp_overcalled
                and len(state.my_bids) == 2 and len(state.partner_bids) == 2
                and state.partner_bids[0].level == 1
                and state.partner_bids[0].suit == Suit.NOTRUMP
                and state.my_bids[0].level == 1
                and state.my_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
                and state.my_bids[1].level == 2
                and state.last_non_pass is not None
                and state.last_non_pass[0] == state.seat.partner()):
            M, x, pl = state.my_bids[0].suit, state.my_bids[1].suit, state.partner_bids[1]
            invite = ((pl.level == 2 and pl.suit == Suit.NOTRUMP)
                      or (pl.level == 3 and pl.suit in (M, x)))
            if invite and eval_.hcp >= 15:
                if pl.suit == M or (pl.suit == x and x in (Suit.HEARTS, Suit.SPADES)):
                    cand = bid(4, pl.suit, why=f"Accept the invitation: 4"
                                               f"{pl.suit.to_char()} ({eval_.hcp} HCP)")
                elif (pl.suit == Suit.NOTRUMP and eval_.suit_lengths[M] >= 6):
                    cand = bid(4, M, why=f"Accept 2NT invite: 4{M.to_char()} "
                                         f"with six")
                else:
                    cand = bid(3, Suit.NOTRUMP, why=f"Accept the invitation: "
                                                    f"3NT ({eval_.hcp} HCP)")
                if _is_legal_bid(cand, state):
                    return cand

        if (raw.is_pass and partner_spoke_last
                and not state.opp_overcalled):
            ctx_ = derive_context(state, system)
            pl = state.partner_bids[-1] if state.partner_bids else None
            tr = ctx_.trump.suit if ctx_.trump is not None else None
            both_bid = (pl is not None and pl.suit is not None
                        and pl.suit in state.suit_bid_by_me
                        and pl.suit in [b_.suit for b_ in state.partner_bids[:-1]])
            if (tr is not None and pl is not None and pl.suit is not None
                    and pl.suit not in (tr, Suit.NOTRUMP) and pl.level >= 3
                    and tr in (Suit.HEARTS, Suit.SPADES)
                    and not (CUE_NOT_AGREED and both_bid)
                    and tr in state.suit_bid_by_me + state.suit_bid_by_partner):
                lvl = pl.level if _BID_RANK[tr] > _BID_RANK[pl.suit] else pl.level + 1
                if lvl <= 5:
                    cand = bid(lvl, tr, why=f"Partner's {pl.level}{pl.suit.to_char()} "
                                            f"is a cue-bid: sign off in {lvl}"
                                            f"{tr.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand

        if (raw.is_pass and state.opener_seat == state.seat
                and len(state.my_bids) == 1 and not state.partner_bids
                and state.my_bids[0].level == 1
                and state.my_bids[0].suit not in (None, Suit.NOTRUMP)
                and state.last_non_pass is not None
                and state.last_non_pass[1].is_double
                and state.consecutive_passes == 0):
            ms = state.my_bids[0].suit
            if eval_.suit_lengths.get(ms, 0) >= 6:
                cand = bid(2, ms, why=f"Rebid six {ms.to_char()} over the "
                                      f"reopening double")
                if _is_legal_bid(cand, state):
                    return cand

        if (raw.is_pass
                and state.opener_seat == state.seat
                and len(state.my_bids) == 1
                and len(state.partner_bids) == 1
                and not state.opp_overcalled
                and not (FORCED_NT_FIRST and _partner_is_passed_hand(state)
                         and state.partner_bids[0].level == 1)
                and not (LIMITED_PASS_21 and (raw.explanation or "").startswith("Pass partner's 2")
                         and ": not forcing (" in (raw.explanation or ""))
                and not _partnership_has_reached_game(state)):
            pl = state.partner_bids[0]
            op = state.opening_bid
            nat_nt = (op is not None and op.suit == Suit.NOTRUMP
                      and not _nt_transfers(system, "1NT" if op.level == 1 else "2NT"))
            prec_2d = (FORCING_FIXES and op is not None and op.level == 2
                       and op.suit == Suit.DIAMONDS and _strong_club(system))
            nt_inv = (NT1_JUMPS and op is not None and op.level == 1
                      and op.suit == Suit.NOTRUMP
                      and (pl.level == 3 and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
                           and system.has("nt.3minor_invitational")))
            if (pl.suit is not None and pl.suit != Suit.NOTRUMP
                    and op is not None and pl.suit != op.suit and not nat_nt and not prec_2d
                    and not nt_inv):
                sub = _safe_forced_bid(state, eval_, system)
                if sub is not None:
                    return sub

        if (raw.is_pass
                and state.opener_seat == state.seat
                and len(state.my_bids) == 1
                and len(state.partner_bids) == 1
                and state.opp_overcalled
                and not _partner_is_passed_hand(state)
                and not _partnership_has_reached_game(state)
                and state.last_non_pass is not None
                and state.last_non_pass[0] == state.seat.partner()):
            pl = state.partner_bids[0]
            op = state.opening_bid
            if (pl.suit is not None and pl.suit != Suit.NOTRUMP
                    and op is not None and pl.suit != op.suit
                    and pl.suit not in state.suit_bid_by_opps
                    and pl.level <= 3
                    and not (FORCING_FIXES and op.suit == Suit.NOTRUMP)
                    and not (NFB_NOT_FORCING and pl.level == 2
                             and system.has("comp.negative_free_bids"))):
                sub = _safe_forced_bid(state, eval_, system)
                if sub is not None:
                    return sub

        if raw.is_pass:
            nonpass = [(s, b) for s, b in state.bids if not b.is_pass]
            if len(nonpass) >= 2:
                (dbl_seat, dbl), (pb_seat, pb) = nonpass[-1], nonpass[-2]
                partner = state.seat.partner()
                if (dbl.is_double
                        and dbl_seat not in (state.seat, partner)
                        and pb_seat == partner
                        and pb.suit is not None and pb.suit != Suit.NOTRUMP
                        and not pb.is_double and not pb.is_redouble
                        and eval_.suit_lengths.get(pb.suit, 0) < 3):
                    best = None
                    for s in (Suit.SPADES, Suit.HEARTS,
                              Suit.DIAMONDS, Suit.CLUBS):
                        if s == pb.suit:
                            continue
                        if eval_.suit_lengths.get(s, 0) >= 6 and (
                                best is None
                                or eval_.suit_lengths[s]
                                > eval_.suit_lengths[best]):
                            best = s
                    p_first = next((b_ for s_, b_ in state.bids if s_ == partner and not b_.is_pass), None)
                    weak2_or_ovc = (pb.level <= 2 and p_first is pb
                                    and (state.opener_seat != partner or pb.level == 2))
                    if (PULL_LOWX and best is not None and weak2_or_ovc
                            and dbl_seat == state.seat.next().partner()
                            and eval_.hcp < 10
                            and not (eval_.suit_lengths[best] >= 7
                                     and eval_.suit_hcp.get(best, 0) >= 6)):
                        best = None
                    if best is not None:
                        for lvl in (pb.level, pb.level + 1):
                            if lvl > 4:
                                break
                            cand = bid(lvl, best,
                                       why=f"Pull partner's doubled "
                                           f"{pb.suit.to_char()} to my 6+ "
                                           f"{best.to_char()} "
                                           f"({eval_.suit_lengths[best]} cards)")
                            if _is_legal_bid(cand, state):
                                return cand

        if (raw.is_pass and not state.my_bids
                and state.opening_bid is not None
                and state.opening_bid.level == 1
                and state.opening_bid.suit is not None
                and state.opening_bid.suit != Suit.NOTRUMP
                and state.partner_bids
                and state.partner_bids[0].level == 2
                and state.partner_bids[0].suit == Suit.NOTRUMP):
            partner = state.seat.partner()
            opener_is_opp = state.opener_seat not in (state.seat, partner)
            nonpass = [(s, b) for s, b in state.bids if not b.is_pass]
            live = False
            if nonpass and opener_is_opp:
                ls, lb = nonpass[-1]
                if ls == partner and lb.level == 2 and lb.suit == Suit.NOTRUMP:
                    live = True
                elif (lb.is_double and ls not in (state.seat, partner)
                        and len(nonpass) >= 2):
                    ps, pbd = nonpass[-2]
                    if (ps == partner and pbd.level == 2
                            and pbd.suit == Suit.NOTRUMP):
                        live = True
            if live:
                op_suit = state.opening_bid.suit
                shown = sorted(
                    (s for s in (Suit.CLUBS, Suit.DIAMONDS,
                                 Suit.HEARTS, Suit.SPADES) if s != op_suit),
                    key=lambda s: _BID_RANK[s])[:2]
                best = max(shown, key=lambda s: eval_.suit_lengths.get(s, 0))
                n_best = eval_.suit_lengths.get(best, 0)
                levels = (4, 3) if (n_best >= 5 or (n_best >= 4 and eval_.hcp >= 10)) else (3, 4)
                for lvl in levels:
                    cand = bid(lvl, best,
                               why=f"Advance partner's Unusual 2NT to "
                                   f"{best.to_char()} "
                                   f"({eval_.suit_lengths.get(best, 0)} cards)")
                    if _is_legal_bid(cand, state):
                        return cand

        if (raw.is_pass and state.opener_seat == state.seat
                and state.opp_overcalled and state.partner_bids
                and eval_.hcp >= 12
                and not _partnership_has_reached_game(state)):
            pb = state.partner_bids[-1]
            op = state.opening_bid
            if (pb.suit in (Suit.HEARTS, Suit.SPADES) and not pb.is_double
                    and op is not None and pb.suit != op.suit
                    and not (TRANSFER_ONCE and op.suit == Suit.NOTRUMP)
                    and pb.level >= 2
                    and eval_.suit_lengths.get(pb.suit, 0) >= 4
                    and not (FREE_SUPPORT_NEW
                             and (pb.suit in state.suit_bid_by_me or op.level >= 2))):
                cand = bid(4, pb.suit,
                           why=f"4{pb.suit.to_char()}: 4-card support for "
                               f"partner's free {pb.suit.to_char()} bid, "
                               f"opening values")
                if _is_legal_bid(cand, state):
                    return cand

        if (raw.is_pass and state.opener_seat == state.seat
                and state.opening_bid is not None
                and state.opening_bid.suit in (Suit.HEARTS, Suit.SPADES)
                and state.last_non_pass is not None
                and state.last_non_pass[0] not in (state.seat, state.seat.partner())):
            M = state.opening_bid.suit
            lb = state.last_non_pass[1]
            if (lb.level == 4 and lb.suit not in (None, Suit.NOTRUMP, M)
                    and _BID_RANK[lb.suit] < _BID_RANK[M]
                    and M in state.suit_bid_by_partner
                    and eval_.suit_lengths.get(M, 0) >= 5
                    and eval_.suit_lengths.get(lb.suit, 0) <= 1
                    and eval_.hcp >= 11):
                cand = bid(4, M, why=f"4{M.to_char()}: fit, shortness in "
                                     f"their {lb.suit.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand

        if (raw.is_pass and state.opener_seat == state.seat.partner()
                and state.opening_bid is not None
                and state.opening_bid.level in (3, 4)
                and state.opening_bid.suit in (Suit.HEARTS, Suit.SPADES)
                and not any(not b.is_pass for b in state.my_bids)
                and state.last_non_pass is not None
                and state.last_non_pass[0] not in (state.seat, state.seat.partner())):
            M = state.opening_bid.suit
            total = eval_.suit_lengths.get(M, 0) + (7 if state.opening_bid.level == 3 else 8)
            lvl = _cheapest_level_over_auction(state, M)
            if (eval_.suit_lengths.get(M, 0) >= 3 and lvl <= min(total - 6, 5)
                    and not state.last_non_pass[1].is_double):
                cand = bid(lvl, M, why=f"{lvl}{M.to_char()}: LAW raise of "
                                       f"partner's preempt ({total} trumps)")
                if _is_legal_bid(cand, state):
                    return cand

        if (raw.is_pass and partner_spoke_last and not raw.explanation
                and BIQ_CUE_NO_PASS):
            pl = state.partner_bids[-1]
            p_before = {b.suit for b in state.partner_bids[:-1]
                        if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None}
            ours = set(state.suit_bid_by_me) | p_before
            if (not (pl.is_pass or pl.is_double or pl.is_redouble)
                    and pl.suit not in (None, Suit.NOTRUMP)
                    and pl.suit in state.suit_bid_by_opps and pl.suit not in ours
                    and pl.level <= 5
                    and not (state.opening_bid is not None
                             and state.opener_seat in (state.seat, state.seat.partner())
                             and state.opening_bid.level == 1
                             and state.opening_bid.suit == Suit.NOTRUMP
                             and pl.suit in (Suit.CLUBS, Suit.DIAMONDS))):
                agreed = [s for s in state.suit_bid_by_me if s in p_before]
                order = agreed + [s for s in state.suit_bid_by_me if s not in agreed]
                order = [s for s in order if s != Suit.NOTRUMP]
                cands = []
                if (_has_stopper(eval_, pl.suit) and not agreed
                        and (state.suit_bid_by_me or eval_.hcp >= 10)):
                    cands.append((3, Suit.NOTRUMP))
                for s in order:
                    cands.append((_cheapest_level_over_auction(state, s), s))
                for s in p_before:
                    if s not in (Suit.NOTRUMP, pl.suit) and eval_.suit_lengths.get(s, 0) >= 3:
                        cands.append((_cheapest_level_over_auction(state, s), s))
                for lvl, s in cands:
                    if lvl > 5:
                        continue
                    cand = bid(lvl, s, why=f"Forcing: partner's {pl.level}{pl.suit.to_char()} "
                                           f"is a cue-bid of their suit; {lvl}{s.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand

        if (raw.is_pass and partner_spoke_last
                and (not raw.explanation
                     or raw.explanation.startswith("Sanity: illegal"))
                and not state.opp_overcalled
                and state.opener_seat in (state.seat, state.seat.partner())):
            sub = _forced_continuation(state, eval_, system)
            if sub is not None:
                return sub

        if raw.is_pass:
            law = _law_competitive_bid(state, eval_)
            if law is not None:
                lvl, suit = law
                law_bid = bid(lvl, suit,
                              why=f"LAW compete: {lvl}{suit.to_char()} "
                                  f"(combined trumps justify one more "
                                  f"competitive level over opps)")
                if _is_legal_bid(law_bid, state):
                    return law_bid

        return raw
    except Exception:
        return raw

SWITCH_1C = os.environ.get("BIQ_SWITCH_1C", "1") == "1"
REBID_1C1H = os.environ.get("BIQ_REBID_1C1H", "1") == "1"
_FIVE_SPADES_1C1H = "1C-1H-1S: five+ spades"


def _has_switch_1c(system) -> bool:
    from .bidding_systems import BiddingSystem, get_system
    sys_obj = system if isinstance(system, BiddingSystem) else get_system(system)
    return (SWITCH_1C and getattr(sys_obj, "strong_open_call", "2C") == "1C"
            and sys_obj.has("resp.strong_1c.switch_1h_1nt"))


def _switch_1c_index(state: AuctionState) -> Optional[int]:
    bids = state.bids
    i = next((k for k, (_, b) in enumerate(bids) if not b.is_pass), None)
    if i is None:
        return None
    s, op = bids[i]
    if s not in (state.seat, state.seat.partner()):
        return None
    if op.level != 1 or op.suit != Suit.CLUBS:
        return None
    if len(bids) < i + 2 or not (bids[i + 1][1].is_pass
                                 or (SWITCH_1C_X and bids[i + 1][1].is_double)):
        return None
    return i + 2


def _swap_1c_answer(b: Bid) -> Bid:
    if b.level == 1 and b.suit == Suit.HEARTS and not (b.is_double or b.is_redouble):
        return replace(b, suit=Suit.NOTRUMP, alert=True,
                       explanation=(b.explanation or "") + " [1C-1NT: 5+ hearts]")
    if b.level == 1 and b.suit == Suit.NOTRUMP:
        return replace(b, suit=Suit.HEARTS, alert=True,
                       explanation=(b.explanation or "") + " [1C-1H: balanced]")
    return b


def _is_call(b: Bid, level: int, suit: Suit) -> bool:
    return (not (b.is_pass or b.is_double or b.is_redouble)
            and b.level == level and b.suit == suit)


def _switch_1c_view(state: AuctionState, system):
    if not _has_switch_1c(system):
        return state, None
    k = _switch_1c_index(state)
    if k is None:
        return state, None
    if k == len(state.bids):
        return state, ("answer" if state.bids[k - 2][0] == state.seat.partner()
                       else None)
    calls = [b for _, b in state.bids]
    new = _swap_1c_answer(calls[k])
    if new is calls[k]:
        return state, None
    mode = None
    if _is_call(calls[k], 1, Suit.HEARTS) and len(calls) > k + 1 \
            and calls[k + 1].is_pass:
        if len(calls) == k + 2:
            mode = "rebid"
        elif _is_call(calls[k + 2], 1, Suit.NOTRUMP):
            calls[k + 2] = replace(calls[k + 2], level=2)
        elif _is_call(calls[k + 2], 1, Suit.SPADES) and REBID_1C1H:
            calls[k + 2] = replace(calls[k + 2], level=2,
                                   explanation=_FIVE_SPADES_1C1H)
    calls[k] = new
    return parse_auction(state.seat, state.dealer, calls,
                         vulnerability=state.vulnerability), mode


def _switch_1c_out(b: Bid, mode, hcp: int = 0) -> Bid:
    if mode == "answer":
        return _swap_1c_answer(b)
    if mode == "rebid" and _is_call(b, 2, Suit.NOTRUMP):
        return replace(b, level=1,
                       explanation=(b.explanation or "") + " [1C-1H-1NT: 16-21]")
    if mode == "rebid" and REBID_1C1H:
        if _is_call(b, 2, Suit.SPADES):
            return replace(b, level=1,
                           explanation=(b.explanation or "") + " [1C-1H-1S: 5+ spades]")
        if _is_call(b, 3, Suit.NOTRUMP) or _is_call(b, 4, Suit.NOTRUMP):
            return replace(b, level=1 if hcp <= 21 else 2, alert=False,
                           explanation=(b.explanation or "")
                           + (" [1C-1H-1NT: 16-21]" if hcp <= 21 else " [1C-1H-2NT: 22+]"))
    return b


def _rules_call(state: AuctionState, e: HandEval, system) -> Bid:
    ps = (_p1c_1h_stayman(state, e, system) or _p1c_1h_minor(state, e, system)
          or _drury(state, e, system) or _strong_2c_nt_signoff(state, e, system)
          or _minor_3m_opener_signoff(state, e, system) or _xfer_2nt_sa(state, e, system)
          or _p2c_ask_cont(state, e, system) or _p1c1d_stayman_3s(state, e, system))
    if ps is not None and _is_legal_bid(ps, state):
        return ps
    view, mode = _switch_1c_view(state, system)
    view, bmode = _benj_view(view, system)
    pre_nt = view
    view = _nt_after_2c_view(view, system)
    b = _sanity_wrap(_nt_after_2c_fix(_decide_bid_impl(view, e, system), view, pre_nt, e),
                     view, e, system)
    return _benj_out(_switch_1c_out(b, mode, e.hcp), bmode, state)


_ALERT_CACHE: Dict[tuple, bool] = {}
_ALERT_DECK = None


def _call_key(b: Bid) -> str:
    if b.is_pass:
        return "P"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}{'N' if b.suit == Suit.NOTRUMP else b.suit.to_char()}"


def _rules_alert(seat: Seat, dealer: Seat, prefix: List[Bid], call: Bid,
                 vul, system) -> Optional[bool]:
    global _ALERT_DECK
    sys_name = system.name if hasattr(system, "name") else str(system)
    vul_name = vul.name if hasattr(vul, "name") else str(vul)
    key = (sys_name, seat.value - dealer.value,
           tuple(_call_key(b) + ("!" if b.alert else "") for b in prefix),
           _call_key(call), vul_name)
    if key in _ALERT_CACHE:
        return _ALERT_CACHE[key]
    import random
    import zlib
    from .models import Card, Hand, Rank
    if _ALERT_DECK is None:
        _ALERT_DECK = [Card(su, r) for su in (Suit.SPADES, Suit.HEARTS,
                                               Suit.DIAMONDS, Suit.CLUBS)
                       for r in Rank]
    rng = random.Random(zlib.crc32(repr(key).encode()))
    deck = list(_ALERT_DECK)
    st = parse_auction(seat, dealer, list(prefix), vulnerability=vul)
    want = _call_key(call)
    yes = no = 0
    for _ in range(400):
        rng.shuffle(deck)
        e = evaluate_hand(Hand(cards=deck[:13]))
        try:
            b = _rules_call(st, e, system)
        except Exception:
            continue
        if _call_key(b) == want:
            if b.alert:
                yes += 1
            else:
                no += 1
            if yes + no >= 15:
                break
    out = None if yes + no == 0 else yes > no
    if len(_ALERT_CACHE) > 20000:
        _ALERT_CACHE.clear()
    _ALERT_CACHE[key] = out
    return out


def _mark_system_alerts(state: AuctionState, system) -> AuctionState:
    from .bidding_systems import BiddingSystem, get_system
    sys_obj = system if isinstance(system, BiddingSystem) else get_system(system)
    ours = (state.seat, state.seat.partner())
    calls = [b for _, b in state.bids]
    changed = False
    for i, (s, b) in enumerate(state.bids):
        if s not in ours or b.is_pass or b.alert:
            continue
        if b.is_double or b.is_redouble:
            continue
        a = _rules_alert(s, state.dealer, calls[:i], b,
                         state.vulnerability, sys_obj)
        if a is None:
            a = (getattr(sys_obj, "strong_open_call", "2C") == "1C"
                 and state.opening_bid is b
                 and b.level == 1 and b.suit == Suit.CLUBS)
        if a:
            calls[i] = replace(b, alert=True)
            changed = True
    if not changed:
        return state
    return parse_auction(state.seat, state.dealer, calls,
                         vulnerability=state.vulnerability)


def decide_bid(state: AuctionState, eval_: HandEval, system,
               hand=None) -> Bid:
    wire_state = state
    if NAT_NT_ANSWERS:
        from .bidding_systems import BiddingSystem as _BS, get_system as _gs
        from . import auction_context as _actx
        _actx.set_current_system(system if isinstance(system, _BS) else _gs(system))
    real_state = _mark_system_alerts(state, system)
    state, switch_mode = _switch_1c_view(real_state, system)
    state, benj_mode = _benj_view(state, system)
    pre_nt = state
    state = _nt_after_2c_view(state, system)
    if state is pre_nt:
        state = _nt_after_1c_view(state, system)
        raw = _nt_after_1c_fix(_decide_bid_impl(state, _nt_after_1c_eval(state, eval_), system),
                               state, eval_)
    else:
        raw = _nt_after_2c_fix(_decide_bid_impl(state, eval_, system), state, pre_nt, eval_)
    out = _sanity_wrap(raw, state, eval_, system)
    cn = (_cue_no_pass(out, state, eval_) or _negx_raise_comp(out, state, eval_)
          or _resp_1nt_misfit(out, state, eval_, system))
    if cn is not None:
        out = cn
    net = _learned_game_net(state, eval_, system, out)
    if net is not None:
        out = net
    out = _switch_1c_out(out, switch_mode, eval_.hcp)
    out = _benj_out(out, benj_mode, real_state)
    ps = (_p1c_1h_stayman(real_state, eval_, system) or _p1c_1h_minor(real_state, eval_, system)
          or _drury(real_state, eval_, system) or _strong_2c_nt_signoff(real_state, eval_, system)
          or _minor_3m_opener_signoff(real_state, eval_, system)
          or _xfer_2nt_sa(real_state, eval_, system)
          or _p2c_ask_cont(real_state, eval_, system) or _p1c1d_stayman_3s(real_state, eval_, system))
    if ps is not None and _is_legal_bid(ps, real_state):
        out = ps
    if out.is_pass:
        fp = _s1c_forcing_pass(real_state, eval_, system)
        if fp is not None:
            out = fp
    sm = _stayman_5m_cont(real_state, eval_, system)
    if sm is not None:
        out = sm
    if (S1C_CUE_NET_LONG and _strong_club(system) and real_state.opener_seat == real_state.seat
            and real_state.partner_bids and len([b_ for b_ in real_state.my_bids if not b_.is_pass]) == 1
            and real_state.partner_bids[-1].suit in real_state.suit_bid_by_opps
            and real_state.partner_bids[-1].level <= 3 and not real_state.partner_bids[-1].is_double
            and _cue_after_their_suit(real_state)):
        cn = _strong_1c_cue_net(real_state, eval_, system)
        if cn is not None:
            out = cn
    mpa = _minor_probe_answer(real_state, eval_, system)
    if mpa is not None:
        out = mpa
    mpf = _minor_probe_follow(real_state, eval_, system)
    if mpf is not None and not (out.level == 5 or (out.level == 6 and out.suit is not None)
                                or (out.level == 4 and out.suit == Suit.NOTRUMP)):
        out = mpf
    jc = _p1c_jump_cue(real_state, eval_, system)
    if jc is not None:
        out = jc
    js = _p1c_2nt_second_resp(real_state, eval_, system)
    if js is not None:
        out = js
    pjr = _p1d_jump_raise(real_state, eval_, system)
    if pjr is not None:
        out = pjr
    ph = _p1s2c_hearts(real_state, eval_, system)
    if ph is not None:
        out = ph
    if out.is_pass:
        nja = _negx_jump_accept(real_state, eval_)
        if nja is not None:
            out = nja
    if out.is_pass or out.is_double:
        n3c = _negx_3m_cont(real_state, eval_)
        if n3c is not None:
            out = n3c
    if out.is_pass:
        nrx = _negx_raise_x(real_state, eval_)
        if nrx is not None:
            out = nrx
    if out.is_pass:
        wcr = _w2_comp_raise3(real_state, eval_, system)
        if wcr is not None:
            out = wcr
    pns = _p1c_nt_stayman(real_state, eval_, system)
    if pns is not None:
        out = pns
    p23 = _p_2nt_3c_answer(real_state, eval_, system)
    if p23 is not None:
        out = p23
    if out.is_pass:
        a4m = _adv_4m_over_4m(real_state, eval_)
        if a4m is not None:
            out = a4m
    if out.is_pass:
        pxp = _p1c_x_pull(real_state, eval_, system)
        if pxp is not None:
            out = pxp
    if out.is_pass:
        nca = _negx_cue_answer(real_state, eval_)
        if nca is not None:
            out = nca
    if out.is_pass:
        gnp = _gf_no_pass3(real_state, eval_, system)
        if gnp is not None:
            out = gnp
    if out.is_pass:
        ncm = _nt_comp_3m_3nt(real_state, eval_, system)
        if ncm is not None:
            out = ncm
    if out.is_pass:
        ncM = _nt_comp_3M_force(real_state, eval_, system)
        if ncM is not None:
            out = ncM
    if out.is_pass:
        rps = _resp_pre_shape(real_state, eval_)
        if rps is not None:
            out = rps
    if out.is_pass:
        njf = _nt_rebid_jump_forcing(real_state, eval_)
        if njf is not None:
            out = njf
    if out.is_pass:
        pnm = _pre3m_new_major(real_state, eval_)
        if pnm is not None:
            out = pnm
    if out.is_pass:
        opr = _over_preempt_raise(real_state, eval_)
        if opr is not None:
            out = opr
    m1r = _m_ovr1nt_raise(real_state, eval_)
    if m1r is not None:
        out = m1r
    x4m = _xraise_4m(real_state, eval_)
    if x4m is not None:
        out = x4m
    n8 = _negx_2l_min8(real_state, eval_, out)
    if n8 is not None:
        out = n8
    xno = _x_1nt_overcall(real_state, eval_)
    if xno is not None:
        out = xno
    rdi = _resp_1d_2d_inv(real_state, eval_, system)
    if rdi is not None:
        out = rdi
    xa = _s1c_x_majors_advance(real_state, eval_, system)
    if xa is not None:
        out = xa
    bl = _balance_1m2m(real_state, eval_, out)
    if bl is not None:
        out = bl
    if out.is_pass:
        rs = _adv_resave_5m(real_state, eval_)
        if rs is not None:
            out = rs
    ra = _reopen_1nt_advance(real_state, eval_)
    if ra is not None and (out.is_pass or out.suit is not None):
        out = ra
    if NT_SLAM_NET:
        nsn = _nt_slam_net(real_state, eval_, system, out)
        if nsn is not None:
            out = nsn
    if SUIT_SLAM_NET:
        ssn = _suit_slam_net(real_state, eval_, system, out)
        if ssn is not None:
            out = ssn
    if NT_FIT_4M:
        nfm = _nt_fit_4m(real_state, eval_, system, out)
        if nfm is not None:
            out = nfm
    if ADV_COMPETE and out.is_pass:
        acp = _adv_compete(real_state, eval_, system)
        if acp is not None:
            out = acp
    state = real_state
    if hand is not None:
        from .bidding_systems import BiddingSystem, get_system
        sys_obj = system if isinstance(system, BiddingSystem) else get_system(system)
        from . import bid_sim
        if (not _partner_was_forcing(state)
                and not (out.explanation or "").startswith("Forcing:")):
            out = bid_sim.maybe_override(wire_state, hand, sys_obj, out)
        else:
            out = bid_sim.maybe_slam(wire_state, hand, sys_obj, out)
        if out.is_pass and SAVE_RULE:
            sv = _save_over_preempt_raise(state, eval_, sys_obj)
            if sv is not None and _is_legal_bid(sv, state):
                out = sv
        if out.is_pass and DOUBLE_SAVE:
            dx = _double_their_save(state, sys_obj)
            if dx is not None and _is_legal_bid(dx, state):
                out = dx
    if not _is_legal_bid(out, state):
        out = passb(why=f"Sanity: illegal {out.explanation or 'call'} -> pass")
    if hand is not None:
        from . import reason_text
        out = reason_text.teach(out, wire_state, eval_, system)
    return out

GNET = os.environ.get("BIQ_GAME_NET", "1") == "1"
GNET_MAJOR = float(os.environ.get("BIQ_GNET_MAJOR", "25"))
GNET_NT = float(os.environ.get("BIQ_GNET_NT", "24"))
GNET_MINOR = float(os.environ.get("BIQ_GNET_MINOR", "29"))
GNET_21_PLUS = float(os.environ.get("BIQ_GNET_21_PLUS", "0"))
_PM_IDX = {Suit.SPADES: 0, Suit.HEARTS: 1, Suit.DIAMONDS: 2, Suit.CLUBS: 3}


def _learned_game_net(state: AuctionState, e: HandEval, system,
                      out: Bid) -> Optional[Bid]:
    if not GNET or not out.is_pass or state.opener_seat is None:
        return None
    if REOPEN_1NT and _partner_reopened_1nt(state):
        return None
    if (S2_NO_NET and _strong_two(state.opening_bid, system)
            and state.opener_seat in (state.seat, state.seat.partner())):
        return None
    bump = 0.0 if _strong_club(system) else GNET_21_PLUS
    if ((out.explanation or "").startswith(("Pass the single raise", "Decline the raise",
                                            "Opener's 3", "Pass opener's 3",
                                            "Pass the weak two: misfit"))
            or "minimum after the 2NT ask" in (out.explanation or "")
            or (P1C1D_NT_READ and "(partner 0-7)" in (out.explanation or ""))
            or (NT_OVC_16 and NT_OVC_16_READ
                and (out.explanation or "").startswith("Decline the invitation ("))):
        return None
    if _partnership_has_reached_game(state):
        return None
    natural = [b for b in state.partner_bids
               if not (b.is_pass or b.is_double or b.is_redouble)
               and b.suit is not None]
    if not natural:
        return None
    for b in state.my_bids + state.partner_bids:
        if b.suit == Suit.NOTRUMP and b.level >= 4:
            return None
    p_last = state.partner_bids[-1]
    if p_last.alert or p_last.is_double or p_last.is_redouble:
        return None
    if state.bids and state.bids[-1][1].is_double:
        return None
    from . import partner_model
    pv = partner_model.partner_view(state, system)
    if pv is None:
        return None
    pm = pv["hcp_mean"]
    plen = {s: pv["len_mean"][i] for s, i in _PM_IDX.items()}
    ours = set(state.suit_bid_by_me) | set(state.suit_bid_by_partner)
    shape = e.doubletons + 2 * e.singletons + 3 * e.voids
    opp_suits = set(state.suit_bid_by_opps)

    def tp(m):
        return e.hcp + (shape if e.suit_lengths.get(m, 0) >= 3 else 0)
    why = f"partner's calls show ~{pm:.0f} HCP"
    for m in (Suit.SPADES, Suit.HEARTS):
        fit = e.suit_lengths.get(m, 0) + plen[m]
        if m in ours and m not in opp_suits and fit >= 7.8 \
                and tp(m) + pm >= GNET_MAJOR + bump:
            cand = bid(4, m, why=f"4{m.to_char()}: game values ({tp(m)} TP, "
                                 f"{why}) and a {fit:.0f}-card fit")
            if _is_legal_bid(cand, state):
                return cand
    if e.hcp + pm >= GNET_NT + bump and all(_has_stopper(e, s) for s in opp_suits) \
            and not any(e.suit_lengths.get(m, 0) + plen[m] >= 7.8
                        and m in ours for m in (Suit.SPADES, Suit.HEARTS)):
        cand = bid(3, Suit.NOTRUMP, why=f"3NT: game values ({e.hcp} HCP, "
                                        f"{why})")
        if _is_legal_bid(cand, state):
            return cand
    for m in (Suit.DIAMONDS, Suit.CLUBS):
        fit = e.suit_lengths.get(m, 0) + plen[m]
        if m in ours and m not in opp_suits and fit >= 8.8 \
                and tp(m) + pm >= GNET_MINOR + bump:
            cand = bid(5, m, why=f"5{m.to_char()}: game values ({tp(m)} TP, "
                                 f"{why}) and a {fit:.0f}-card fit")
            if _is_legal_bid(cand, state):
                return cand
    return None


def _convention_followups(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if op is None or state.last_non_pass is None:
        return None
    partner = state.seat.partner()
    if state.last_non_pass[0] != partner:
        return None
    pl = state.partner_bids[-1] if state.partner_bids else None
    if pl is None:
        return None
    hcp = e.hcp
    raw = system.raw_rules

    if (state.opener_seat == state.seat and op.level == 1
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1
            and pl.level == 3 and pl.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and not state.opp_overcalled
            and any(k.startswith("resp.major.bergen") for k in raw)):
        M = op.suit
        if pl.suit == Suit.DIAMONDS and hcp >= 17:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC: {hcp} HCP opposite a Bergen limit raise")
        if pl.suit == Suit.DIAMONDS or hcp >= 14:
            return bid(4, M, why=f"4{M.to_char()}: game opposite Bergen "
                                 f"3{pl.suit.to_char()}")
        return bid(3, M, why=f"3{M.to_char()}: minimum opposite Bergen 3C")

    if state.opener_seat == partner and op.level == 2 \
            and op.suit in (Suit.HEARTS, Suit.SPADES) and not _strong_two(op, system) \
            and len(state.my_bids) == 1 and state.my_bids[0].level == 2 \
            and state.my_bids[0].suit == Suit.NOTRUMP \
            and len(state.partner_bids) == 2 and pl.level == 3:
        M = op.suit
        fit = e.suit_lengths.get(M, 0)
        ogust = system.has("resp.weak2.ogust")
        good_hand = ogust and pl.suit in (Suit.HEARTS, Suit.SPADES)
        good_suit = ogust and pl.suit in (Suit.DIAMONDS, Suit.SPADES)
        if pl.suit == Suit.NOTRUMP:
            if fit >= 1:
                return bid(4, M, why=f"4{M.to_char()}: partner's suit is solid")
            return passb(why="3NT on partner's solid suit")
        if fit >= 2:
            opener_pts = 10 if (good_hand or (not ogust and pl.suit != M)) else 7
            short_pts = (3 * e.voids + 2 * e.singletons) if fit >= 3 else 0
            if hcp + short_pts + opener_pts >= 31 and hcp >= 16:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKCB for {M.to_char()} after the 2NT ask "
                               f"({hcp} HCP + {short_pts} shape + ~{opener_pts})")
            game = (good_hand or hcp >= 17 or (good_suit and hcp >= 15)
                    or (not ogust and hcp >= 15)
                    or (W2_ASK_GAME14 and not ogust and fit >= 4 and hcp >= 14))
            if game:
                return bid(4, M, why=f"4{M.to_char()} after the 2NT ask")
            cand = bid(3, M, why=f"3{M.to_char()}: sign off after the 2NT ask")
            if _is_legal_bid(cand, state):
                return cand
            if W2_RESP and pl.suit == M:
                return passb(why=f"Pass 3{M.to_char()}: minimum after the 2NT ask")
            return bid(4, M, why=f"4{M.to_char()} after the 2NT ask")
        if hcp >= 15:
            return bid(3, Suit.NOTRUMP, why="3NT after the 2NT ask, no fit")
        cand = bid(3, M, why=f"3{M.to_char()}: back to partner's suit")
        return cand if _is_legal_bid(cand, state) else bid(3, Suit.NOTRUMP,
                                                        why="3NT after the 2NT ask")

    if (WEAK_2D_ASK_CONT and state.opener_seat == partner and op.level == 2
            and op.suit == Suit.DIAMONDS and not _strong_two(op, system)
            and not _strong_club(system)
            and len(state.my_bids) == 1 and state.my_bids[0].level == 2
            and state.my_bids[0].suit == Suit.NOTRUMP
            and len(state.partner_bids) == 2 and pl.level == 3
            and not state.opp_overcalled):
        if pl.suit == Suit.NOTRUMP:
            return passb(why="3NT after the 2NT ask over 2D")
        if e.suit_lengths.get(Suit.DIAMONDS, 0) >= 3 and not e.is_balanced and hcp >= 16:
            return bid(5, Suit.DIAMONDS, why="5D after the 2NT ask: diamond fit, unbalanced")
        if pl.suit == Suit.DIAMONDS and hcp < 17:
            return passb(why="Pass 3D (minimum) after the 2NT ask")
        cand = bid(3, Suit.NOTRUMP, why="3NT after the 2NT ask over 2D")
        if _is_legal_bid(cand, state):
            return cand

    if (state.opener_seat == state.seat
            and getattr(system, "strong_open_call", "2C") == "1C"
            and op.level == 1 and op.suit == Suit.DIAMONDS
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1
            and pl.level == 2 and pl.suit == Suit.NOTRUMP
            and not state.opp_overcalled):
        for m in (Suit.CLUBS, Suit.DIAMONDS):
            if e.suit_lengths[m] >= 5 and not e.is_balanced:
                return bid(3, m, why=f"Precision 1D-2NT: 5+ {m.to_char()}, unbalanced")
        return bid(3, Suit.NOTRUMP, why="Precision 1D-2NT: balanced, 3NT")

    if (state.opener_seat == state.seat and op.level == 1
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1
            and pl.level == 2 and pl.suit == op.suit
            and not state.opp_overcalled
            and not (op.suit == Suit.CLUBS
                     and getattr(system, "strong_open_call", "2C") == "1C")
            and any(k.startswith("resp.minor.inverted") for k in raw)):
        bal = e.is_balanced or e.is_semi_balanced
        if bal:
            if hcp <= 14:
                return bid(2, Suit.NOTRUMP, why="Inverted raise: 2NT, 12-14 balanced")
            return bid(3, Suit.NOTRUMP, why="Inverted raise: 3NT, 15+ balanced")
        for x in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS, Suit.CLUBS):
            if x == op.suit or e.suit_lengths[x] < 4:
                continue
            cand = bid(_cheapest_level_over_auction(state, x), x,
                       why=f"Inverted raise: show {x.to_char()} (unbalanced)")
            if cand.level <= 3 and _is_legal_bid(cand, state):
                return cand
        return bid(3, op.suit, why=f"Inverted raise: 3{op.suit.to_char()}, "
                                   f"unbalanced, no side suit")

    if getattr(system, "strong_open_call", "2C") == "1C" and op.level == 1 \
            and op.suit == Suit.CLUBS and not state.opp_overcalled:
        first = state.partner_bids[0] if state.partner_bids else None
        if (state.opener_seat == state.seat and first is not None
                and first.level == 2 and first.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and e.suit_lengths.get(first.suit, 0) >= 4 and hcp >= 19):
            if len(state.my_bids) == 1:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC for {first.suit.to_char()}: {hcp} HCP and a fit")
            if (pl.suit == first.suit and pl.level == 4
                    and not any(b.level == 4 and b.suit == Suit.NOTRUMP
                                for b in state.my_bids)):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC for {first.suit.to_char()}: {hcp} HCP and a fit")
        if (state.opener_seat == partner and len(state.my_bids) == 1
                and state.my_bids[0].level == 1 and state.my_bids[0].suit == Suit.DIAMONDS
                and len(state.partner_bids) == 2 and pl.level == 2
                and pl.suit == Suit.NOTRUMP and hcp >= 4):
            return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite 1C-1D-2NT")

    if (state.opener_seat == partner and op.level == 1
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) == 1 and state.my_bids[0].level == 3
            and state.my_bids[0].suit == Suit.NOTRUMP
            and len(state.partner_bids) == 2
            and pl.level == 4 and pl.suit == Suit.NOTRUMP
            and system.has("resp.major.truscott_3nt")):
        return _respond_to_rkc(state, e, system)
    return None


SAVE_RULE = os.environ.get("BIQ_SAVE_RULE", "1") == "1"
DOUBLE_SAVE = os.environ.get("BIQ_DOUBLE_SAVE", "1") == "1"
DBL_SAVE_PRE = os.environ.get("BIQ_DBL_SAVE_PRE", "1") == "1"
DBL_SAVE_OURS = os.environ.get("BIQ_DBL_SAVE_OURS", "0") == "1"


def _double_their_save(state: AuctionState, system=None) -> Optional[Bid]:
    ours = (state.seat, state.seat.partner())
    game_ours = None
    for s_, b in state.bids:
        if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
            continue
        isgame = ((b.suit in (Suit.HEARTS, Suit.SPADES) and b.level >= 4)
                  or (b.suit in (Suit.CLUBS, Suit.DIAMONDS) and b.level >= 5)
                  or (b.suit == Suit.NOTRUMP and b.level >= 3))
        if game_ours is None and isgame:
            game_ours = s_ in ours
    if not game_ours:
        return None
    if DBL_SAVE_OURS and state.opener_seat not in ours:
        return None
    op = state.opening_bid
    if (op is not None and state.opener_seat in ours and op.suit not in (None, Suit.NOTRUMP)
            and (op.level in (3, 4) or (op.level == 2 and op.suit != Suit.CLUBS))
            and not _strong_two(op, system)):
        return None
    seq_ = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if (DBL_SAVE_PRE and len(seq_) >= 3 and seq_[0][0] == state.seat
            and seq_[0][1].level == 1 and seq_[0][1].suit in (Suit.HEARTS, Suit.SPADES)
            and seq_[1][0] not in ours and not seq_[1][1].is_double
            and seq_[2][0] == state.seat.partner() and _is_call(seq_[2][1], 4, seq_[0][1].suit)):
        return None
    last = state.last_non_pass
    if last is None or last[0] in ours:
        return None
    b = last[1]
    if b.is_double or b.is_redouble or b.suit is None or b.level != 5:
        return None
    if any(s_ not in ours and not c.is_pass and c.suit == Suit.NOTRUMP and c.level == 4
           for s_, c in state.bids):
        return None
    if sum(1 for s_, c in state.bids if s_ not in ours and not c.is_pass and not c.is_double
           and not c.is_redouble and c.suit is not None and c.level >= 5) > 1:
        return None
    return double(why=f"Double their {b.level}{b.suit.to_char()} over our game "
                      f"(a save: 31 of 41 went down in the 2/1 match)")


def _save_over_preempt_raise(state: AuctionState, e: HandEval, system=None) -> Optional[Bid]:
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat.partner() or op.suit is None
            or op.suit == Suit.NOTRUMP or not (op.level == 3 or (op.level == 2 and op.suit != Suit.CLUBS))
            or _strong_two(op, system)):
        return None
    M = op.suit
    mine = [b for b in state.my_bids if not b.is_pass]
    pnat = [b for b in state.partner_bids if not b.is_pass]
    if (len(pnat) != 1 or len(mine) != 1 or mine[0].is_double or mine[0].suit != M
            or mine[0].level < (4 if M in (Suit.HEARTS, Suit.SPADES) else 5)):
        return None
    last = state.last_non_pass
    if last is None or last[0] in (state.seat, state.seat.partner()):
        return None
    b = last[1]
    if b.is_double or b.is_redouble or b.suit in (None, M) or b.level not in (5, 6):
        return None
    if b.suit == Suit.NOTRUMP:
        return None
    if SAVE_NO_SLAM and b.level >= 6:
        return None
    lvl = b.level if _BID_RANK[M] > _BID_RANK[b.suit] else b.level + 1
    if lvl > 6:
        return None
    tr = e.suit_lengths[M]
    qt = 0.0
    for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if su == M:
            continue
        hp, n = e.suit_hcp.get(su, 0), e.suit_lengths[su]
        if hp >= 7 and n >= 2:
            qt += 2
        elif hp >= 6 and n >= 2 and e.has_ace.get(su, False):
            qt += 1.5
        elif e.has_ace.get(su, False):
            qt += 1
        elif hp >= 5 and n >= 2:
            qt += 1
        elif e.has_king.get(su, False) and n >= 2:
            qt += 0.5
    if (tr >= 4 and qt <= 2.5) or (tr == 3 and qt <= 1.5 and e.suit_lengths[b.suit] <= 1):
        return bid(lvl, M, why=f"Save over their {b.level}{b.suit.to_char()}: "
                               f"{tr} trumps, {qt:g} defensive tricks")
    return None


def _decide_bid_impl(state: AuctionState, eval_: HandEval, system) -> Bid:
    from .bidding_systems import BiddingSystem, get_system
    if not isinstance(system, BiddingSystem):
        system = get_system(system)
    if state.opener_seat is None:
        return open_bid(eval_, system=system, state=state)

    if state.last_non_pass is None:
        return passb()
    if state.consecutive_passes >= 3 and state.last_non_pass[0] != state.seat:
        return passb()

    if NTX_RUN and eval_.hcp <= 4 and state.opener_seat == state.seat.partner():
        calls = [b for _, b in state.bids]
        mine = [b for s_, b in state.bids if s_ == state.seat and not b.is_pass]
        op_i = next((i for i, (s_, b) in enumerate(state.bids)
                     if not b.is_pass), None)
        pl = state.partner_bids[-1] if state.partner_bids else None
        if (op_i is not None and calls[op_i].level == 1
                and calls[op_i].suit == Suit.NOTRUMP
                and op_i + 1 < len(calls) and calls[op_i + 1].is_double
                and len(mine) == 1 and mine[0].level == 2
                and mine[0].suit == Suit.CLUBS
                and pl is not None and not pl.is_pass and pl.level == 2
                and pl.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)):
            return passb(why="1NT-X Stayman escape: play partner's answer")

    if DBL_RESCUE:
        rs = _doubled_rescue(state, eval_, system)
        if rs is not None:
            return rs

    rkc = _try_rkc_pipeline(state, eval_, system)
    if rkc is not None:
        return rkc

    grb = _try_gerber_pipeline(state, eval_, system)
    if grb is not None:
        return grb

    cf = _convention_followups(state, eval_, system)
    if cf is not None:
        return cf

    qnt = _try_quantitative_4nt_pipeline(state, eval_, system)
    if qnt is not None:
        return qnt

    gsf = _try_grand_slam_force_pipeline(state, eval_, system)
    if gsf is not None:
        return gsf

    ab = _try_asking_bid_pipeline(state, eval_, system)
    if ab is not None:
        return ab

    cb = _try_cuebid_pipeline(state, eval_, system)
    if cb is not None:
        return cb

    s2 = _strong_two_auction(state, eval_, system)
    if s2 is not None:
        return s2
    bj = _benjamin_auction(state, eval_, system)
    if bj is not None:
        return bj
    sc = _strong_2c_second(state, eval_, system)
    if sc is not None:
        return sc
    sp = _strong_2c_after_nt_positive(state, eval_, system)
    if sp is not None:
        return sp
    spl = _splinter_after_1m_response(state, eval_, system)
    if spl is not None:
        return spl
    gm = _gambling_nt_and_minor_transfers(state, eval_, system)
    if gm is not None:
        return gm
    nf = _natural_nt_followup(state, eval_, system)
    if nf is not None:
        return nf

    sl = _maybe_slam_try(state, eval_, system)
    if sl is not None:
        return sl

    partner = state.seat.partner()
    is_my_partnership_opener = (state.opener_seat in (state.seat, partner))

    if state.opener_seat == partner:
        tko = _answer_partner_reopening_double(state, eval_, system)
        if tko is not None:
            return tko
        if not state.my_bids:
            return _respond_to_partner_opening(state, eval_, system)
        return _responder_rebid(state, eval_, system)

    if state.opener_seat == state.seat:
        return _opener_rebid(state, eval_, system)

    if not is_my_partnership_opener:
        so = _nt_overcall_systems_on(state, eval_, system)
        if so is not None:
            return so
        if state.my_bids:
            first_mine = state.my_bids[0]
            if (not first_mine.is_pass
                    and not first_mine.is_double
                    and not first_mine.is_redouble
                    and first_mine.suit is not None):
                return _overcaller_rebid(state, eval_, system)
        if state.partner_bids:
            return _advance_partner_overcall(state, eval_, system)
        ov = _overcall(state, eval_, system)
        why_ = ov.explanation or ""
        if (LATE_TOX and ov.is_double
                and (why_ == "Takeout double" or why_.startswith("Takeout double of weak 2"))
                and _i_passed_since_opening(state)):
            return passb(why="No delayed takeout double: I passed their opening already")
        return ov

    return passb(why="(unhandled state)")


def _i_passed_since_opening(state: AuctionState) -> bool:
    i_open = next((i for i, (s_, b_) in enumerate(state.bids) if not b_.is_pass), None)
    if i_open is None:
        return False
    mine = [b_ for s_, b_ in state.bids[i_open + 1:] if s_ == state.seat]
    return bool(mine) and all(b_.is_pass for b_ in mine)


class _NTOvercallRange:
    one_nt_min_hcp = 15
    one_nt_max_hcp = 18

    def __init__(self, system):
        self._system = system

    def __getattr__(self, name):
        return getattr(self._system, name)


class _NTOvercallRange16(_NTOvercallRange):
    one_nt_min_hcp = 16


def _nt_overcall_range(system):
    return (_NTOvercallRange16 if (NT_OVC_16 and NT_OVC_16_READ) else _NTOvercallRange)(system)


def _nt_overcall_systems_on(state, e: HandEval, system) -> Optional[Bid]:
    bids = state.bids
    nonpass = [(i, s, b) for i, (s, b) in enumerate(bids) if not b.is_pass]
    if len(nonpass) < 2:
        return None
    i_op, op_seat, op = nonpass[0]
    i_nt, ovc, nt = nonpass[1]
    us = (state.seat, state.seat.partner())
    if (op_seat in us or ovc not in us or i_nt != i_op + 1
            or op.is_double or op.level != 1 or op.suit in (None, Suit.NOTRUMP)
            or nt.is_double or nt.is_redouble
            or nt.level != 1 or nt.suit != Suit.NOTRUMP):
        return None
    ours = []
    contested = False
    for s, b in bids[i_nt + 1:]:
        if s not in us:
            if not b.is_pass:
                if not ours:
                    return None
                contested = True
            continue
        if b.is_double or b.is_redouble:
            return None
        if not b.is_pass:
            ours.append(b)
            last_ours_seat = s
    hcp = e.hcp
    k = len(ours)
    major_of = {Suit.DIAMONDS: Suit.HEARTS, Suit.HEARTS: Suit.SPADES}

    def is_(b, lvl, su):
        return b.level == lvl and b.suit == su

    def legal(b):
        return b if _is_legal_bid(b, state) else None

    def transfer_target(b):
        if (b.level == 2 and b.suit in major_of
                and major_of[b.suit] != op.suit):
            return major_of[b.suit]
        return None

    if contested:
        a1 = ours[0]
        tgt = transfer_target(a1)
        if state.seat == ovc and k == 1:
            if tgt is not None:
                if e.suit_lengths[tgt] >= 3:
                    lvl = _cheapest_level_over_auction(state, tgt)
                    if lvl <= 3:
                        return bid(lvl, tgt, why=f"Complete the transfer over "
                                                 f"interference: "
                                                 f"{e.suit_lengths[tgt]} "
                                                 f"{tgt.to_char()}")
                return passb(why="Transfer interrupted, no fit: pass")
            if is_(a1, 2, Suit.CLUBS):
                for m in (Suit.HEARTS, Suit.SPADES):
                    if (e.suit_lengths[m] >= 4
                            and m not in state.suit_bid_by_opps
                            and _cheapest_level_over_auction(state, m) <= 3):
                        return bid(_cheapest_level_over_auction(state, m), m,
                                   why=f"Stayman interrupted: four "
                                       f"{m.to_char()}")
                return passb(why="Stayman interrupted, no major: pass")
            return None
        if state.seat != ovc and k == 1 and tgt is not None:
            n = e.suit_lengths[tgt]
            lvl = _cheapest_level_over_auction(state, tgt)
            if n >= 6 and hcp >= 10 and lvl <= 4:
                return bid(4, tgt, why=f"Six {tgt.to_char()}, game values")
            if n >= 6 and lvl <= 3:
                return bid(lvl, tgt, why=f"Six {tgt.to_char()}: compete")
            return passb(why="Transfer interrupted, partner passed")
        if state.seat != ovc and k == 2 and tgt is not None and ours[1].suit == tgt:
            if hcp >= 10 or (hcp >= 8 and e.suit_lengths[tgt] >= 6):
                return legal(bid(4, tgt, why="Game after the completed "
                                             "transfer over interference"))
            return passb(why="Transfer completed over interference")
        if last_ours_seat == state.seat:
            return passb(why="Partner passed after our systems-on sequence")
        return None

    r16 = 1 if (NT_OVC_16 and NT_OVC_16_READ) else 0
    if state.seat != ovc:
        if k == 0:
            r = _respond_to_1nt(e, _nt_overcall_range(system))
            if r.is_pass or r.suit is None:
                return r
            target = None
            if r.level == 2 and r.suit in major_of:
                target = major_of[r.suit]
            elif r.level == 4 and r.alert and r.suit in major_of:
                target = major_of[r.suit]
            elif r.level == 2 and r.suit == Suit.SPADES and r.alert:
                return None
            if target == op.suit:
                return None
            if (is_(r, 2, Suit.CLUBS) and op.suit in (Suit.HEARTS, Suit.SPADES)
                    and not any(e.suit_lengths[m] >= 4
                                for m in (Suit.HEARTS, Suit.SPADES)
                                if m != op.suit)):
                if hcp >= 10 - r16:
                    return bid(3, Suit.NOTRUMP, why=f"3NT over partner's 1NT "
                                                    f"overcall ({hcp} HCP)")
                if hcp >= 8 - r16:
                    return bid(2, Suit.NOTRUMP, why=f"Invite over partner's "
                                                    f"1NT overcall ({hcp} HCP)")
                return passb(why="Pass partner's 1NT overcall")
            return legal(r)
        a1, o1 = ours[0], (ours[1] if k >= 2 else None)
        if k == 2:
            if is_(a1, 2, Suit.CLUBS) and o1.level == 2 and o1.suit in (
                    Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
                if hcp <= 7 - r16:
                    return passb(why="Stayman after partner's 1NT overcall: "
                                     "weak, pass")
                return legal(_stayman_responder_rebid(state, e, o1, system))
            if (a1.level == 2 and a1.suit in major_of
                    and major_of[a1.suit] != op.suit and o1.suit == major_of[a1.suit]):
                m = o1.suit
                n = e.suit_lengths[m]
                if o1.level >= 3:
                    return legal(bid(4, m, why="Game after partner's "
                                                "super-accept")) if hcp >= 6 \
                        else passb(why="Super-accept, nothing extra")
                if hcp <= 7 - r16:
                    return passb(why=f"Transfer completed: sign off in 2{m.to_char()}")
                if hcp <= 9 - r16:
                    if n >= 6:
                        return bid(3, m, why=f"Invite: six {m.to_char()} ({hcp} HCP)")
                    return bid(2, Suit.NOTRUMP,
                               why=f"Invite: five {m.to_char()} ({hcp} HCP)")
                if n >= 6:
                    return bid(4, m, why=f"Game: six {m.to_char()} ({hcp} HCP)")
                return bid(3, Suit.NOTRUMP,
                           why=f"Choice of games: five {m.to_char()} ({hcp} HCP)")
            if a1.level == 4 and o1.level == 4:
                return passb(why="Texas completed")
            return None
        if k == 4:
            o2 = ours[3]
            if is_(a1, 2, Suit.CLUBS) and is_(o2, 3, Suit.NOTRUMP):
                return legal(_stayman_responder_rebid(state, e, o2, system))
            return passb(why="Partner placed the contract after our "
                             "systems-on sequence")
        return None

    my_sp, my_hr = e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS]
    if k == 1:
        a1 = ours[0]
        if is_(a1, 2, Suit.CLUBS):
            if my_hr >= 4 and op.suit != Suit.HEARTS:
                return bid(2, Suit.HEARTS, why="Stayman answer: four hearts")
            if my_sp >= 4 and op.suit != Suit.SPADES:
                return bid(2, Suit.SPADES, why="Stayman answer: four spades")
            return bid(2, Suit.DIAMONDS, alert=True,
                       why="Stayman answer: no four-card major")
        if a1.level == 2 and a1.suit in major_of and major_of[a1.suit] != op.suit:
            m = major_of[a1.suit]
            if e.suit_lengths[m] >= 4 and hcp >= 17:
                return bid(3, m, why=f"Super-accept: four {m.to_char()}, {hcp} HCP")
            return bid(2, m, why=f"Complete the transfer to {m.to_char()}")
        if (a1.level == 4 and a1.suit in major_of and a1.alert
                and major_of[a1.suit] != op.suit):
            return legal(bid(4, major_of[a1.suit], why="Complete the Texas transfer"))
        if is_(a1, 2, Suit.NOTRUMP):
            if hcp >= 17:
                return bid(3, Suit.NOTRUMP, why=f"Accept the invitation ({hcp} HCP)")
            return passb(why=f"Decline the invitation ({hcp} HCP)")
        if a1.level >= 3 and (a1.suit == Suit.NOTRUMP and a1.level == 3
                              or a1.level >= 4 and not a1.alert
                              and a1.suit != Suit.NOTRUMP):
            return passb(why="Partner placed the contract")
        return None
    if k == 3:
        a1, o1, a2 = ours
        if is_(a1, 2, Suit.CLUBS):
            if is_(a2, 2, Suit.NOTRUMP):
                if is_(o1, 2, Suit.HEARTS) and my_sp >= 4:
                    return legal(bid(4 if hcp >= 17 else 3, Suit.SPADES,
                                     why="Stayman: partner's four spades fit mine"))
                if hcp >= 17:
                    return bid(3, Suit.NOTRUMP, why=f"Accept the invitation ({hcp} HCP)")
                return passb(why=f"Decline the invitation ({hcp} HCP)")
            if is_(a2, 3, Suit.NOTRUMP):
                if is_(o1, 2, Suit.HEARTS) and my_sp >= 4:
                    return bid(4, Suit.SPADES, why="Stayman: partner's four spades fit mine")
                return passb(why="Partner chose 3NT")
            if a2.level == 3 and o1.suit in (Suit.HEARTS, Suit.SPADES) and a2.suit == o1.suit:
                if hcp >= 17:
                    return bid(4, o1.suit, why=f"Accept the raise ({hcp} HCP)")
                return passb(why=f"Decline the raise ({hcp} HCP)")
            if (is_(o1, 2, Suit.DIAMONDS) and a2.level == 3
                    and a2.suit in (Suit.HEARTS, Suit.SPADES)):
                five = Suit.SPADES if a2.suit == Suit.HEARTS else Suit.HEARTS
                if e.suit_lengths[five] >= 3:
                    return bid(4, five, why=f"Smolen: three {five.to_char()}")
                return bid(3, Suit.NOTRUMP, why="Smolen: no fit")
            if a2.level >= 4 and not (a2.suit == Suit.NOTRUMP and a2.level == 4):
                return passb(why="Partner placed the contract")
            return None
        if (a1.level == 2 and a1.suit in major_of
                and major_of[a1.suit] != op.suit and o1.suit == major_of[a1.suit]):
            m = o1.suit
            fit = e.suit_lengths[m] >= 3
            if is_(a2, 2, Suit.NOTRUMP):
                if fit:
                    return bid(4 if hcp >= 17 else 3, m,
                               why=f"Transfer then 2NT: {e.suit_lengths[m]} {m.to_char()}")
                if hcp >= 17:
                    return bid(3, Suit.NOTRUMP, why=f"Accept the invitation ({hcp} HCP)")
                return passb(why=f"Decline the invitation ({hcp} HCP)")
            if is_(a2, 3, m):
                if hcp >= 17:
                    return bid(4, m, why=f"Accept the invitation ({hcp} HCP)")
                return passb(why=f"Decline the invitation ({hcp} HCP)")
            if is_(a2, 3, Suit.NOTRUMP):
                if fit:
                    return bid(4, m, why=f"Choice of games: {e.suit_lengths[m]} {m.to_char()}")
                return passb(why="Choice of games: 3NT")
            if a2.level == 3 and a2.suit in (Suit.CLUBS, Suit.DIAMONDS):
                return legal(bid(3, Suit.NOTRUMP, why="Transfer then a new suit: 3NT"))
            if a2.level >= 4 and not (a2.suit == Suit.NOTRUMP and a2.level == 4):
                return passb(why="Partner placed the contract")
        return None
    return None


def _michaels_by(state: AuctionState, who: Seat, system=None):
    nonpass = [(s, b) for s, b in state.bids if not b.is_pass]
    if len(nonpass) < 2:
        return None
    (os_, ob), (cs, cb) = nonpass[0], nonpass[1]
    if (os_ not in (who, who.partner()) and cs == who
            and ob.level in (2, 3) and ob.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and not cb.is_double and cb.level == 4 and cb.suit == ob.suit
            and not (ob.level == 2 and ob.suit == Suit.CLUBS)):
        return ([Suit.HEARTS, Suit.SPADES], False)
    if (os_ in (who, who.partner()) or cs != who
            or ob.level != 1 or ob.suit in (None, Suit.NOTRUMP)
            or cb.is_double or cb.level != 2 or cb.suit != ob.suit):
        return None
    if (STRONG1C_DEF and system is not None and _strong_club(_their_system(who, system))
            and ob.suit == Suit.CLUBS):
        return None
    if ob.suit in (Suit.CLUBS, Suit.DIAMONDS):
        return ([Suit.HEARTS, Suit.SPADES], False)
    om = Suit.SPADES if ob.suit == Suit.HEARTS else Suit.HEARTS
    if GHESTEM_NO_3C and system is not None and system.has("def.ghestem_no_3c"):
        return ([om, Suit.CLUBS], False)
    return ([om], True)


def _partner_michaels(state: AuctionState, system=None):
    return _michaels_by(state, state.seat.partner(), system)


def _partner_answer_strength(state: AuctionState) -> int:
    partner = state.seat.partner()
    idx = max(i for i, (s, b) in enumerate(state.bids)
              if s == partner and not b.is_pass)
    ans = state.bids[idx][1]
    xs = [i for i, (s, b) in enumerate(state.bids[:idx])
          if s == state.seat and b.is_double]
    if not xs or ans.suit is None:
        return None
    myx = max(xs)
    free = any(not b.is_pass and s not in (state.seat, partner)
               for s, b in state.bids[myx + 1:idx])
    top = next((b for _s, b in reversed(state.bids[:idx])
                if not (b.is_pass or b.is_double or b.is_redouble)
                and b.suit is not None), None)
    cheapest = (1 if top is None else
                top.level if _BID_RANK[ans.suit] > _BID_RANK[top.suit]
                else top.level + 1)
    before = [b for s, b in state.bids[:myx]]
    balancing = sum(1 for b in before if not b.is_pass) == 1 and \
        len(before) >= 3 and before[-1].is_pass and before[-2].is_pass
    if ans.level > cheapest:
        est = 10
    elif free:
        est = 7
    else:
        est = 4
    return est + (3 if balancing else 0)


def _partner_is_passed_hand(state: AuctionState) -> bool:
    partner = state.seat.partner()
    first = next((b for s, b in state.bids if s == partner), None)
    return first is not None and first.is_pass


def _cheapest_level_over_auction(state: AuctionState, suit: Suit) -> int:
    top = next((b for _s, b in reversed(state.bids)
                if not (b.is_pass or b.is_double or b.is_redouble)
                and b.suit is not None), None)
    if top is None:
        return 1
    return top.level if _BID_RANK[suit] > _BID_RANK[top.suit] else top.level + 1


def _cheapest_level_over_auction_before(state: AuctionState, b: Bid) -> int:
    pa = state.seat.partner()
    idx = next((i for i in range(len(state.bids) - 1, -1, -1)
                if state.bids[i][0] == pa and state.bids[i][1] is b), None)
    if idx is None or b.suit is None:
        return 0
    top = next((x for _s, x in reversed(state.bids[:idx])
                if not (x.is_pass or x.is_double or x.is_redouble) and x.suit is not None), None)
    if top is None:
        return 1
    return top.level if _BID_RANK[b.suit] > _BID_RANK[top.suit] else top.level + 1


def _doubled_rescue(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    calls = state.bids
    if len(calls) < 3:
        return None
    me, pa = state.seat, state.seat.partner()
    (s3, b3), (s2, b2), (s1, b1) = calls[-3], calls[-2], calls[-1]
    ours = [b for s_, b in calls if s_ in (me, pa)]
    ob = state.opening_bid
    if (s3 == me and b3.level == 2 and b3.suit == Suit.NOTRUMP
            and b2.is_double and s1 == pa and b1.is_pass
            and state.opener_seat == pa and ob is not None and ob.level == 1
            and ob.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and system.has("resp.minor.truscott_2nt")
            and [b for b in state.my_bids if not b.is_pass] == [b3]):
        i = next(i for i, (s_, b) in enumerate(calls) if s_ == pa and not b.is_pass)
        if i + 2 < len(calls) and calls[i + 1][1].is_double and calls[i + 2][0] == me:
            return bid(3, ob.suit, why=f"Truscott 2NT doubled: play 3{ob.suit.to_char()}")
    if (s2 == pa and b2.is_double and s1 != pa and b1.is_redouble
            and all(b.is_pass or b.is_double for b in ours)):
        top = next((b for _s, b in reversed(calls)
                    if not (b.is_pass or b.is_double or b.is_redouble)), None)
        if top is None or top.suit in (None, Suit.NOTRUMP) or top.level > 3:
            return None
        if e.suit_lengths.get(top.suit, 0) >= 4 and e.suit_hcp.get(top.suit, 0) >= 3:
            return None
        theirs = {b.suit for s_, b in calls if s_ not in (me, pa)
                  and not (b.is_pass or b.is_double or b.is_redouble)}
        order = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
        cand = [x for x in order if x not in theirs]
        if not cand:
            return None
        best = max(cand, key=lambda x: (e.suit_lengths.get(x, 0),
                                        x in (Suit.SPADES, Suit.HEARTS),
                                        -order.index(x)))
        if e.suit_lengths.get(best, 0) < 3:
            return None
        lv = _cheapest_level_over_auction(state, best)
        if lv <= 3:
            return bid(lv, best, why=f"Partner's takeout double redoubled: run to {best.to_char()}")
    return None


def _answer_partner_reopening_double(state: AuctionState, e: HandEval,
                                     system) -> Optional[Bid]:
    answered = (any(not b.is_pass for b in state.my_bids) if TOX_PULL
                else bool(state.my_bids))
    if answered or state.last_non_pass is None:
        return None
    if state.opening_bid is None or state.opening_bid.suit is None:
        return None
    nt_opening = state.opening_bid.suit == Suit.NOTRUMP
    who, last = state.last_non_pass
    if who != state.seat.partner() or not last.is_double:
        return None
    doubled = None
    for s, b in reversed(state.bids):
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        doubled = (s, b)
        break
    if doubled is None or doubled[0] in (state.seat, state.seat.partner()):
        return None
    t_suit, t_level = doubled[1].suit, doubled[1].level
    if t_suit is None or t_suit == Suit.NOTRUMP or t_level >= 5:
        return None
    tl, th = e.suit_lengths.get(t_suit, 0), e.suit_hcp.get(t_suit, 0)
    if nt_opening:
        if tl > 1 or t_level != 2 or e.hcp > 9:
            return None
        for s_ in sorted((Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS),
                         key=lambda x: -e.suit_lengths.get(x, 0)):
            if s_ == t_suit or e.suit_lengths.get(s_, 0) < 5:
                continue
            lvl = 2 if _BID_RANK[s_] > _BID_RANK[t_suit] else 3
            cand = bid(lvl, s_, why=f"Run from partner's double of "
                                    f"2{t_suit.to_char()}: {tl} trump, "
                                    f"5+ {s_.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
        return None
    if (tl >= 5 and (th >= 3 or tl >= 6 or e.hcp >= 6)) or (tl >= 4 and th >= 3):
        return passb(why=f"Pass partner's double for penalty: "
                         f"{tl} {t_suit.to_char()} with honours")
    opp_first = next((b_ for s_, b_ in state.bids
                      if s_ not in (state.seat, state.seat.partner()) and not b_.is_pass), None)
    if (REOPEN_X_PASS4 and t_level == 3 and tl >= 4
            and opp_first is doubled[1]):
        return passb(why=f"Pass partner's double for penalty: four {t_suit.to_char()} "
                         f"at the three level")
    if e.hcp >= 10 and _has_stopper(e, t_suit) and t_level <= 3:
        cand = bid(3, Suit.NOTRUMP, why=f"3NT over partner's double: "
                                        f"{e.hcp} HCP, {t_suit.to_char()} stopped")
        if _is_legal_bid(cand, state):
            return cand
    plens = _partner_suit_lengths(state, system)
    opp_suits = set(state.suit_bid_by_opps)

    def _cheapest(s: Suit) -> int:
        lvl = t_level if _BID_RANK[s] > _BID_RANK[t_suit] else t_level + 1
        return lvl

    best, best_key = None, None
    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if s in opp_suits:
            continue
        n = e.suit_lengths.get(s, 0)
        fit = n + plens.get(s, 0)
        key = (fit >= 8, n if s not in plens else max(n, fit - 4),
               s in (Suit.SPADES, Suit.HEARTS), -_cheapest(s))
        if best_key is None or key > best_key:
            best, best_key = s, key
    if best is None:
        return None
    lvl = _cheapest(best)
    fit = e.suit_lengths.get(best, 0) + plens.get(best, 0)
    if (best in (Suit.SPADES, Suit.HEARTS) and lvl == 3 and e.hcp >= 9
            and fit >= 8):
        lvl = 4
    if lvl > 4 and not (TOX_PULL and lvl == 5 and t_level == 4 and tl <= 3
                        and th == 0 and e.suit_lengths.get(best, 0) >= 4):
        return None
    cand = bid(lvl, best, why=f"Answer partner's takeout double: "
                              f"{e.suit_lengths.get(best, 0)}-card "
                              f"{best.to_char()} ({e.hcp} HCP)")
    return cand if _is_legal_bid(cand, state) else None

def _respond_to_partner_opening(state, e, system):
    op = state.opening_bid
    rho_intervened = bool(state.rho_bids)

    if getattr(system, "strong_open_call", "2C") == "1C":
        if (op.level == 1 and op.suit == Suit.CLUBS
                and len(state.partner_bids) == 1):
            if rho_intervened:
                return _respond_to_precision_1c_competitive(
                    state, e, system)
            if _has_switch_1c(system) and e.is_balanced and e.hcp >= 14:
                if e.suit_lengths[Suit.HEARTS] >= 5:
                    return bid(1, Suit.HEARTS, alert=True,
                               why="Precision: 8+ HCP, 5+ hearts")
                if e.suit_lengths[Suit.SPADES] >= 5:
                    return bid(1, Suit.SPADES, alert=True,
                               why="Precision: 8+ HCP, 5+ spades")
                return bid(1, Suit.NOTRUMP, alert=True,
                           why="Precision: 8+ balanced")
            return _respond_to_precision_1c(state, e)
        if (op.level == 1 and op.suit == Suit.CLUBS
                and len(state.partner_bids) >= 2):
            r = _after_precision_1c_rebid_over_pass(state, e)
            if r is not None:
                return r
        if op.level == 2 and op.suit == Suit.CLUBS:
            return _respond_to_precision_2c(state, e)
        if (op.level == 2 and op.suit == Suit.DIAMONDS
                and not rho_intervened
                and any(k.startswith("open.2d.three_suiter")
                        for k in system.raw_rules)):
            return _respond_to_precision_2d(state, e, system)
        if (op.level == 2 and op.suit == Suit.DIAMONDS and rho_intervened
                and len(state.partner_bids) == 1
                and any(k.startswith("open.2d.three_suiter") for k in system.raw_rules)):
            rb = [b for b in state.rho_bids if not b.is_pass]
            if rb and rb[-1].is_double:
                if e.suit_lengths[Suit.DIAMONDS] >= 4 and e.hcp >= 8:
                    return Bid(is_redouble=True,
                               explanation="2D three-suiter doubled: XX, "
                                           "diamonds and values to defend")
                m = (Suit.SPADES if e.suit_lengths[Suit.SPADES]
                     >= e.suit_lengths[Suit.HEARTS] else Suit.HEARTS)
                lvl = 3 if e.hcp >= 9 and e.suit_lengths[m] >= 4 else 2
                return bid(lvl, m, why=f"2D three-suiter doubled: "
                                       f"{e.suit_lengths[m]}-card {m.to_char()}")
            return passb(why="2D three-suiter, they bid: nothing to add")
        if (op.level == 4 and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and len(state.partner_bids) == 1
                and system.has("open.4minor.south_african_texas")):
            m = Suit.HEARTS if op.suit == Suit.CLUBS else Suit.SPADES
            cand = bid(4, m, why=f"Complete NAMYATS: 4{m.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
        if op.level == 1 and op.suit == Suit.DIAMONDS:
            if rho_intervened:
                return _respond_to_minor_competitive(state, e, system)
            return _respond_to_precision_1d(state, e)

    if op.level == 1 and op.suit == Suit.NOTRUMP:
        if rho_intervened:
            return _respond_to_1nt_competitive(state, e, system)
        return _respond_to_1nt(e, system)

    if op.level == 2 and op.suit == Suit.NOTRUMP:
        return _respond_to_2nt(e, system)

    if op.level == 2 and op.suit == Suit.CLUBS:
        if rho_intervened and e.hcp <= 7:
            return passb(why="2C-(overcall): pass = waiting, weak")
        if not rho_intervened and system.has("resp.strong_2c.2d_negative"):
            return _respond_to_strong_2c_neg2d(e)
        return _respond_to_strong_2c(e)

    if op.level == 2 and op.suit in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS):
        return _respond_to_weak_two(state, e, system)

    if op.level >= 3 and op.suit is not None and op.suit != Suit.NOTRUMP:
        return _respond_to_preempt(state, e)

    if op.level == 1 and op.suit in (Suit.CLUBS, Suit.DIAMONDS):
        if rho_intervened:
            return _respond_to_minor_competitive(state, e, system)
        return _respond_to_minor(state, e, system)

    if op.level == 1 and op.suit in (Suit.HEARTS, Suit.SPADES):
        if rho_intervened:
            return _respond_to_major_competitive(state, e, system)
        return _respond_to_major(state, e, system)

    return passb()

def _respond_to_precision_1c_competitive(state, e: HandEval, system) -> Bid:
    hcp = e.hcp
    ovc0 = state.rho_bids[-1] if state.rho_bids else None
    if (P1C_X_RESP and 5 <= hcp <= 7 and ovc0 is not None and not ovc0.is_double
            and ovc0.suit not in (None, Suit.NOTRUMP) and ovc0.level == 1
            and e.suit_lengths.get(ovc0.suit, 0) <= 3
            and max(e.suit_lengths.values()) <= 5
            and all(e.suit_lengths[M] <= 4 for M in (Suit.HEARTS, Suit.SPADES))):
        return double(why=f"Precision 1C-(1{ovc0.suit.to_char()}): X, 5-7 HCP")
    if (P1C_X_RESP2 and 5 <= hcp <= 7 and ovc0 is not None and not ovc0.is_double
            and ovc0.suit not in (None, Suit.NOTRUMP) and ovc0.level == 2
            and e.suit_lengths.get(ovc0.suit, 0) <= 1
            and all(e.suit_lengths[M] <= 5 for M in (Suit.HEARTS, Suit.SPADES))):
        return double(why=f"Precision 1C-(2{ovc0.suit.to_char()}): X, 5-7 HCP, short in theirs")
    if hcp <= 7:
        return passb(why="Precision 1C-(intervention): 0-7 HCP, pass")

    overcall = state.rho_bids[-1]
    if overcall.is_double or overcall.suit is None:
        return _respond_to_precision_1c(state, e)

    overcall_suit = overcall.suit
    overcall_level = overcall.level

    if e.is_balanced and _has_stopper(e, overcall_suit):
        if hcp >= 12:
            return bid(3, Suit.NOTRUMP, alert=True,
                       why=f"Precision 1C-({overcall_level}"
                           f"{overcall_suit.to_char()}): 12+ HCP "
                           f"balanced with {overcall_suit.to_char()} "
                           f"stopper, positive to game")
        if P1C_INT_1NT and overcall_level == 1:
            return bid(1, Suit.NOTRUMP, alert=True,
                       why=f"Precision 1C-(1{overcall_suit.to_char()}): 8-11 HCP "
                           f"balanced with {overcall_suit.to_char()} stopper, positive")
        return bid(2, Suit.NOTRUMP, alert=True,
                   why=f"Precision 1C-({overcall_level}"
                       f"{overcall_suit.to_char()}): 8-11 HCP "
                       f"balanced with {overcall_suit.to_char()} "
                       f"stopper, positive (invite)")

    for new_suit in (Suit.HEARTS, Suit.SPADES,
                     Suit.DIAMONDS, Suit.CLUBS):
        if new_suit == overcall_suit:
            continue
        if e.suit_lengths.get(new_suit, 0) < 5:
            continue
        if (P1C_X_RESP and new_suit in (Suit.CLUBS, Suit.DIAMONDS) and overcall_level == 1
                and hcp <= 10 and e.suit_lengths[new_suit] == 5
                and e.suit_hcp.get(new_suit, 0) < 5):
            continue
        if (P1C_X_RESP2 and overcall_level == 2 and hcp <= 10
                and e.suit_lengths[new_suit] == 5 and e.suit_hcp.get(new_suit, 0) <= 2):
            continue
        if (state.last_suit_bid is None
                or _BID_RANK[new_suit] > _BID_RANK[state.last_suit_bid]):
            level = state.last_level
        else:
            level = state.last_level + 1
        if 1 <= level <= 4:
            return bid(level, new_suit, alert=True,
                       why=f"Precision 1C-({overcall_level}"
                           f"{overcall_suit.to_char()}): 8+ HCP, "
                           f"5+ {new_suit.to_char()}, positive "
                           f"(game-forcing)")

    neg_max = _negative_double_max_level(system)
    if overcall_level <= neg_max:
        return double(
            why=f"Precision 1C-({overcall_level}"
                f"{overcall_suit.to_char()}): negative X, 8+ HCP, "
                f"no clear positive bid (Sputnik ≤{neg_max})")

    return passb(
        why=f"Precision 1C-({overcall_level}"
            f"{overcall_suit.to_char()}): 8+ HCP but no legal "
            f"positive call below Sputnik cap")


def _after_precision_1c_rebid_over_pass(state, e: HandEval) -> Optional[Bid]:
    pl = state.partner_bids[-1]
    if (pl.is_pass or pl.is_double or pl.is_redouble or pl.suit is None
            or pl.suit == Suit.NOTRUMP):
        return None
    if state.last_non_pass is None or state.last_non_pass[0] != state.seat.partner():
        return None
    n = e.suit_lengths.get(pl.suit, 0)
    if n >= 3 and e.hcp >= 5 or n >= 4 and e.hcp >= 3:
        lvl = pl.level + (2 if (e.hcp >= 6 and n >= 4 and pl.level <= 2) else 1)
        cand = bid(lvl, pl.suit, why=f"Raise partner's {pl.suit.to_char()} "
                                     f"after the strong 1C ({n} cards, {e.hcp} HCP)")
        if _is_legal_bid(cand, state):
            return cand
    return passb(why="Strong 1C, partner's suit, nothing to add")


def _respond_to_precision_1c(state, e: HandEval) -> Bid:
    hcp = e.hcp
    if hcp <= 7:
        return bid(1, Suit.DIAMONDS, alert=True,
                   why="Precision: 0-7 HCP negative response to 1C")

    if hcp >= 17 and e.is_balanced:
        return bid(3, Suit.NOTRUMP, alert=True,
                   why="Precision: 17+ HCP balanced, slam-going")
    if 14 <= hcp <= 16 and e.is_balanced:
        return bid(2, Suit.NOTRUMP, alert=True,
                   why="Precision: 14-16 HCP balanced")

    if e.suit_lengths[Suit.HEARTS] >= 5:
        return bid(1, Suit.HEARTS, alert=True,
                   why="Precision: 8+ HCP, 5+ hearts")
    if e.suit_lengths[Suit.SPADES] >= 5:
        return bid(1, Suit.SPADES, alert=True,
                   why="Precision: 8+ HCP, 5+ spades")

    if P1C_WEAK_MINOR_BAL and not any(not b.is_pass for b in state.rho_bids):
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if e.suit_lengths[m] != 5:
                continue
            tops = sum((e.has_ace[m], e.has_king[m], e.has_queen[m]))
            if e.distribution == (5, 3, 3, 2) and tops < 2:
                return bid(1, Suit.NOTRUMP, alert=True,
                           why=f"Precision: 8-13 HCP balanced, weak five-card {m.to_char()}")

    if e.suit_lengths[Suit.DIAMONDS] >= 5:
        return bid(2, Suit.DIAMONDS, alert=True,
                   why="Precision: 8+ HCP, 5+ diamonds")
    if e.suit_lengths[Suit.CLUBS] >= 5:
        return bid(2, Suit.CLUBS, alert=True,
                   why="Precision: 8+ HCP, 5+ clubs")

    return bid(1, Suit.NOTRUMP, alert=True,
               why="Precision: 8-13 HCP balanced, no 5-card suit")

def _respond_to_precision_1d(state, e: HandEval) -> Bid:
    hcp = e.hcp

    if P1D_LIGHT and hcp <= 5 and not state.rho_bids:
        sp, he, di = (e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS],
                      e.suit_lengths[Suit.DIAMONDS])
        if max(sp, he) >= 5 and ((hcp >= 4 and di <= 2) or (hcp == 3 and di <= 1)):
            M = Suit.SPADES if sp >= he else Suit.HEARTS
            return bid(1, M, why=f"1{M.to_char()}: five-card major, short diamonds ({hcp} HCP)")
    if hcp <= 5:
        return passb(why="Precision 1D: insufficient values")

    if 6 <= hcp <= 18:
        if e.suit_lengths[Suit.HEARTS] >= 4 and e.suit_lengths[Suit.HEARTS] >= e.suit_lengths[Suit.SPADES]:
            return bid(1, Suit.HEARTS, why="Precision 1D: 4+ hearts, 6+ HCP")
        if e.suit_lengths[Suit.SPADES] >= 4:
            return bid(1, Suit.SPADES, why="Precision 1D: 4+ spades, 6+ HCP")

    if 6 <= hcp <= 10:
        if e.suit_lengths[Suit.DIAMONDS] >= 4:
            return bid(2, Suit.DIAMONDS, why="Precision 1D: 6-10 raise (4+ diamonds)")
        return bid(1, Suit.NOTRUMP, why="Precision 1D: 6-10 balanced")
    if 11 <= hcp <= 12:
        if (e.suit_lengths[Suit.DIAMONDS] >= 5
                and (e.singletons > 0 or e.voids > 0)):
            return bid(2, Suit.DIAMONDS,
                       why="Precision 1D: 11-12 constructive raise "
                           "(5+ diamonds, unbalanced)")
        return bid(2, Suit.NOTRUMP, why="Precision 1D: 11-12 invitational")
    if 13 <= hcp <= 15:
        if (e.suit_lengths[Suit.DIAMONDS] >= 4
                and not e.is_balanced
                and not e.is_semi_balanced):
            return bid(3, Suit.DIAMONDS,
                       why="Precision 1D: 13-15 unbalanced + diamond fit")
        return bid(3, Suit.NOTRUMP, why="Precision 1D: 13-15 balanced game")

    for side in (Suit.CLUBS, Suit.HEARTS, Suit.SPADES):
        if e.suit_lengths.get(side, 0) >= 5:
            return bid(3 if side == Suit.CLUBS
                       else 2, side, alert=True,
                       why=f"Precision 1D-{('3' if side==Suit.CLUBS else '2')}"
                           f"{side.to_char()}: jump-shift, 16+ HCP + "
                           f"5+ {side.to_char()} (GF)")
    return bid(2, Suit.NOTRUMP, why="Precision 1D: 16+ HCP, exploring slam")

def _respond_to_precision_2c(state, e: HandEval) -> Bid:
    hcp = e.hcp
    theirs = [b for b in state.rho_bids if not b.is_pass]
    if (theirs and not theirs[-1].is_double and hcp <= 10
            and e.suit_lengths[Suit.CLUBS] >= 4):
        cand = bid(4, Suit.CLUBS, why=f"Precision 2C-(overcall): 4C, "
                                      f"{e.suit_lengths[Suit.CLUBS]} trumps (LAW)")
        if _is_legal_bid(cand, state):
            return cand
    if hcp <= 7 and e.suit_lengths[Suit.CLUBS] < 3:
        return passb(why="Precision 2C: insufficient values, no fit")

    if (P2C_ASK_MAJ and hcp >= 11 and e.suit_lengths[Suit.SPADES] == 5
            and e.suit_lengths[Suit.HEARTS] == 4):
        return bid(2, Suit.DIAMONDS, alert=True,
                   why="Precision 2C-2D: inquiry, looking for a major fit")
    if hcp >= 8 and e.suit_lengths[Suit.HEARTS] >= 5:
        return bid(2, Suit.HEARTS, why="Precision 2C: natural 5+ hearts")
    if hcp >= 8 and e.suit_lengths[Suit.SPADES] >= 5:
        return bid(2, Suit.SPADES, why="Precision 2C: natural 5+ spades")

    if hcp >= 13 and e.is_balanced or (P2C_ASK11 and hcp >= 11):
        return bid(2, Suit.DIAMONDS, alert=True,
                   why="Precision 2C-2D: GF inquiry asking for shape / 4cM")

    if 6 <= hcp <= 9 and e.suit_lengths[Suit.CLUBS] >= 3:
        return bid(3, Suit.CLUBS, why="Precision 2C: preemptive club raise")

    if 10 <= hcp <= 12 and e.suit_lengths[Suit.CLUBS] >= 3:
        return bid(2, Suit.NOTRUMP, why="Precision 2C: invitational, no major")

    if hcp >= 13 and e.is_balanced:
        return bid(3, Suit.NOTRUMP, why="Precision 2C: game in NT")

    return passb(why="Precision 2C: no clear action")


def _respond_to_precision_2d(state, e: HandEval, system) -> Bid:
    hcp = e.hcp
    sp = e.suit_lengths[Suit.SPADES]
    hr = e.suit_lengths[Suit.HEARTS]

    if hcp >= 13:
        return bid(2, Suit.NOTRUMP, alert=True,
                   why=f"Precision 2D-2NT relay: {hcp} HCP, asking shape")

    if P2D_ANSWERS:
        if hcp >= 11 or (hcp >= 8 and max(sp, hr) >= 6):
            return bid(2, Suit.NOTRUMP, alert=True,
                       why=f"Precision 2D-2NT relay: {hcp} HCP, asking shape")
    elif 8 <= hcp <= 12:
        if sp >= 3 and sp >= hr:
            return bid(3, Suit.SPADES, alert=True,
                       why=f"Precision 2D-3S: {hcp} HCP inv, {sp}cS fit")
        if hr >= 3:
            return bid(3, Suit.HEARTS, alert=True,
                       why=f"Precision 2D-3H: {hcp} HCP inv, {hr}cH fit")

    if sp >= 3 and sp >= hr:
        return bid(2, Suit.SPADES,
                   why=f"Precision 2D-2S: weak escape, {sp}cS fit")
    if hr >= 3:
        return bid(2, Suit.HEARTS,
                   why=f"Precision 2D-2H: weak escape, {hr}cH fit")

    return passb(why="Precision 2D: weak with diamond stack, pass")


def _negative_double_max_level(system) -> int:
    for k in system.raw_rules:
        if k.startswith("comp.negative_double.through-"):
            tail = k[len("comp.negative_double.through-"):]
            if tail and tail[0].isdigit():
                try:
                    return int(tail[0])
                except ValueError:
                    pass
    return 2


def _nt_response_thresholds(system) -> dict:
    nt_max = system.one_nt_max_hcp
    offset = max(0, 17 - nt_max)
    if isinstance(system, _NTOvercallRange16):
        offset -= 1
    return {
        "pass_max":  7 + offset,
        "invite_lo": 8 + offset,
        "invite_hi": 9 + offset,
        "game_lo":  10 + offset,
        "quant_lo": 15 + offset,
        "quant_hi": 16 + offset,
        "slam_lo":  17 + offset,
        "texas_min": (8 if TEXAS_LOW else 10) + offset,
    }


def _nt_transfers(system, after: str = "1NT") -> bool:
    if not NAT_NT_ANSWERS or isinstance(system, _NTOvercallRange):
        return True
    rr = getattr(system, "raw_rules", None)
    if not rr:
        return True
    pre = "nt.transfers" if after == "1NT" else "nt2.transfers"
    return any(k.startswith(pre) for k in rr)


def _respond_to_1nt(e: HandEval, system) -> Bid:
    hcp = e.hcp
    t = _nt_response_thresholds(system)

    has_4S = e.suit_lengths[Suit.SPADES] == 4
    has_4H = e.suit_lengths[Suit.HEARTS] == 4
    has_5S = e.suit_lengths[Suit.SPADES] >= 5
    has_5H = e.suit_lengths[Suit.HEARTS] >= 5

    L = e.suit_lengths
    if (NT1_JUMPS and system.has("nt.3major_three_suiter")
            and 10 <= hcp <= 15):
        for M in (Suit.HEARTS, Suit.SPADES):
            if L[M] <= 1 and all(L[x] >= 4 for x in L if x != M):
                return bid(3, M, alert=True,
                           why=f"3{M.to_char()}: three-suiter, short {M.to_char()}")

    if (hcp <= t["pass_max"] and has_4S and has_4H
            and system.has("nt.stayman_garbage")):
        if e.suit_lengths[Suit.CLUBS] <= 1 and e.suit_lengths[Suit.DIAMONDS] >= 4:
            return bid(2, Suit.CLUBS, alert=True,
                       why="Garbage Stayman: weak 4-4 majors, plan to pass")

    if hcp <= t["pass_max"] and not e.five_card_majors:
        if not _nt_transfers(system):
            dl = e.suit_lengths[Suit.DIAMONDS]
            if dl >= e.suit_lengths[Suit.CLUBS] and (dl >= 6 or (dl == 5 and hcp <= 7)):
                return bid(2, Suit.DIAMONDS, why=f"2D: weak takeout, {e.suit_lengths[Suit.DIAMONDS]} "
                                                 f"diamonds ({hcp} HCP), to play")
        elif hcp <= 7:
            if (e.suit_lengths[Suit.CLUBS] >= 6
                    and e.suit_lengths[Suit.CLUBS] >= e.suit_lengths[Suit.DIAMONDS]
                    and system.has("nt.minor_transfer_2s_for_clubs")):
                return bid(2, Suit.SPADES, alert=True,
                           why="Minor-suit transfer to clubs (6+ C, weak)")
            if (e.suit_lengths[Suit.DIAMONDS] >= 6
                    and system.has("nt.minor_transfer_3c_for_diamonds")):
                return bid(3, Suit.CLUBS, alert=True,
                           why="Minor-suit transfer to diamonds (6+ D, weak)")
            for m in (Suit.DIAMONDS, Suit.CLUBS):
                if e.suit_lengths.get(m, 0) >= 6:
                    if NT1_JUMPS and system.has("nt.3minor_invitational"):
                        if hcp >= 6 and e.suit_hcp.get(m, 0) >= 4:
                            return bid(3, m, why=f"3{m.to_char()}: invitational "
                                                 f"long minor ({hcp} HCP)")
                        return passb(why=f"Pass 1NT: weak long {m.to_char()} "
                                         f"(3{m.to_char()} would invite)")
                    return bid(3, m,
                               why=f"3{m.to_char()}: preemptive 6+ "
                                   f"minor sign-off after 1NT "
                                   f"(0-7 HCP)")
        return passb(why=f"0-{t['pass_max']} HCP, no 4cM/5cM → pass 1NT")

    has_5_4_majors = (
        (has_5H and e.suit_lengths[Suit.SPADES] == 4)
        or (has_5S and e.suit_lengths[Suit.HEARTS] == 4)
    )
    if has_5_4_majors and hcp >= 10:
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Stayman with 5-4 majors ({hcp} HCP) — Smolen "
                       f"3M over 2D if no fit")

    if (has_5H or has_5S) and not _nt_transfers(system):
        M = (Suit.SPADES if e.suit_lengths[Suit.SPADES] >= e.suit_lengths[Suit.HEARTS]
             else Suit.HEARTS)
        n = e.suit_lengths[M]
        pts = hcp + 2 * e.singletons + 3 * e.voids
        if pts <= t["pass_max"]:
            return bid(2, M, why=f"2{M.to_char()}: weak takeout, {n} cards ({hcp} HCP), to play")
        if n >= 6 and pts >= t["game_lo"] and hcp < t["quant_lo"] - 2:
            return bid(4, M, why=f"4{M.to_char()}: {n}-card suit, game values")
        return bid(3, M, why=f"3{M.to_char()}: {n} cards, {hcp} HCP, forcing "
                             f"(opener picks 3NT / 4{M.to_char()})")

    if has_5H or has_5S:
        if (system.has("nt.texas")
                or system.has("nt.south_african_texas")):
            if e.suit_lengths[Suit.HEARTS] >= 6 and hcp >= t["texas_min"]:
                return bid(4, Suit.DIAMONDS, alert=True,
                           why=f"Texas: 6+ hearts, {t['texas_min']}+ HCP (GF)")
            if e.suit_lengths[Suit.SPADES] >= 6 and hcp >= t["texas_min"]:
                return bid(4, Suit.HEARTS, alert=True,
                           why=f"Texas: 6+ spades, {t['texas_min']}+ HCP (GF)")
        if has_5H:
            return bid(2, Suit.DIAMONDS, alert=True, why="Jacoby transfer to hearts")
        return bid(2, Suit.HEARTS, alert=True, why="Jacoby transfer to spades")

    if (hcp <= t["invite_lo"]
            and e.suit_lengths[Suit.CLUBS] >= 6
            and system.has("nt.minor_transfer_2s_for_clubs")):
        return bid(2, Suit.SPADES, alert=True,
                   why="Minor-suit transfer to clubs (6+ ♣)")

    if (FLAT_NO_STAYMAN and (has_4S or has_4H) and hcp < t["quant_lo"]
            and sorted(e.suit_lengths[x] for x in (Suit.SPADES, Suit.HEARTS,
                                                   Suit.DIAMONDS, Suit.CLUBS)) == [3, 3, 3, 4]):
        if hcp <= t["invite_lo"]:
            return passb(why=f"Pass 1NT: 4-3-3-3, {hcp} HCP (no Stayman)")
        if hcp <= t["invite_hi"]:
            return bid(2, Suit.NOTRUMP, why=f"2NT invite: 4-3-3-3, {hcp} HCP (no Stayman)")
        return bid(3, Suit.NOTRUMP, why=f"3NT: 4-3-3-3, {hcp} HCP (no Stayman)")

    if hcp >= t["invite_lo"] and (has_4S or has_4H):
        return bid(2, Suit.CLUBS, alert=True, why="Stayman, asks for 4cM")

    if (t["invite_lo"] <= hcp <= t["invite_hi"]
            and not (has_4S or has_4H)
            and not has_5S and not has_5H
            and not system.has("nt.minor_transfer_3c_for_diamonds")):
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if e.suit_lengths.get(m, 0) >= 6:
                return bid(3, m,
                           why=f"3{m.to_char()}: 6+ {m.to_char()} "
                               f"with invitational values ({hcp} HCP) "
                               f"after partner's 1NT — better than 2NT "
                               f"(unbalanced shape)")

    if t["invite_lo"] <= hcp <= t["invite_hi"]:
        has_5_card_suit = any(
            e.suit_lengths[s] >= 5
            for s in (Suit.CLUBS, Suit.DIAMONDS,
                      Suit.HEARTS, Suit.SPADES))
        if (hcp == t["invite_lo"]
                and system.one_nt_max_hcp <= 16
                and not has_5_card_suit):
            return passb(why=f"Pass {hcp} HCP flat vs "
                             f"{system.one_nt_max_hcp}-NT (no source)")
        if hcp == t["invite_hi"]:
            return bid(3, Suit.NOTRUMP,
                       why=f"3NT: {hcp} HCP, top of the invitational range")
        return bid(2, Suit.NOTRUMP,
                   why=f"Invitational {t['invite_lo']}-{t['invite_hi']} HCP")
    if t["game_lo"] <= hcp < t["quant_lo"]:
        return bid(3, Suit.NOTRUMP, why="To-play game in NT")
    if t["quant_lo"] <= hcp <= t["quant_hi"]:
        if (hcp >= t["quant_hi"] and not QUANT_NO_GERBER
                and (system.has("slam.gerber")
                     or system.has("slam.gerber_roman")
                     or system.has("slam.gerber_keycard"))):
            return bid(4, Suit.CLUBS, alert=True,
                       why="Gerber: ace-asking 4♣ (slam-zone, no major)")
        return bid(4, Suit.NOTRUMP, alert=True, why="Quantitative slam invite")
    if hcp >= t["slam_lo"]:
        return bid(6, Suit.NOTRUMP, why="Slam values, no major fit")
    return passb(why="Below invitational values, no 4cM")


def _respond_to_1nt_competitive(state, e, system):
    r = _respond_to_1nt_competitive_rules(state, e, system)
    ov = state.rho_bids[-1] if state.rho_bids else None
    if (not NT_RESP_NEGX or ov is None or ov.is_double
            or ov.suit in (None, Suit.NOTRUMP) or ov.level != 2):
        return r
    t = ov.suit
    majors = [M for M in (Suit.SPADES, Suit.HEARTS)
              if M != t and e.suit_lengths[M] >= 4]
    strong5 = any(e.suit_lengths[M] >= 5 and e.suit_hcp.get(M, 0) >= 7 for M in majors)
    if majors and not strong5 and 6 <= e.hcp <= 12 and r is not None and not r.is_pass:
        x = double(why=f"Negative X over 1NT-(2{t.to_char()}): four-card major, {e.hcp} HCP")
        if _is_legal_bid(x, state):
            return x
    if r is not None and r.is_double and not majors:
        return passb(why=f"Pass 1NT-(2{t.to_char()}): no major for the negative X")
    return r


def _respond_to_1nt_competitive_rules(state, e, system):
    overcall = state.rho_bids[-1]

    if overcall.is_double:
        hcp = e.hcp
        if (system.has("comp.1nt_doubled.escapes")
                or system.has("comp.1nt_doubled.system_on")):
            if hcp <= 7:
                for suit in (Suit.SPADES, Suit.HEARTS):
                    if e.suit_lengths[suit] >= 5:
                        return bid(2, suit, alert=True,
                                   why=f"1NT-X escape: 5+ "
                                       f"{suit.to_char()}, weak hand")
                if e.suit_lengths[Suit.CLUBS] >= 5:
                    return bid(2, Suit.CLUBS, alert=True,
                               why="1NT-X escape: 5+ clubs, weak hand")
                if (NTX_RUN and hcp <= 2
                        and system.has("comp.1nt_doubled.system_on")
                        and max(e.suit_lengths[Suit.SPADES],
                                e.suit_lengths[Suit.HEARTS]) >= 4):
                    return bid(2, Suit.CLUBS, alert=True,
                               why="1NT-X escape: Stayman with a weak hand "
                                   "and a four-card major")
                if hcp <= 4:
                    return passb(why="1NT-X: weak, no escape — pass")
        return _respond_to_1nt(e, system)

    if overcall.suit is None or overcall.suit == Suit.NOTRUMP:
        return _respond_to_1nt(e, system)

    hcp = e.hcp
    overcall_suit = overcall.suit
    if (NAT_1NT_COMP and overcall.level == 2 and not system.has("comp.lebensohl.after_1nt")
            and not any(s_ == state.seat and b_.is_pass for s_, b_ in state.bids)):
        L, o = e.suit_lengths, overcall_suit
        landy = o == Suit.CLUBS and system.has("def.1nt.landy")
        def two(s):
            return _BID_RANK[s] > _BID_RANK[o]
        for m in (Suit.SPADES, Suit.HEARTS):
            if m != o and L[m] >= 6 and hcp >= 12:
                return bid(3, m, why=f"3{m.to_char()}: six-card major, game values (natural, no Lebensohl)")
        if hcp >= 10:
            for m in (Suit.SPADES, Suit.HEARTS):
                if m != o and L[m] >= 4 and two(m):
                    return bid(2, m, why=f"2{m.to_char()}: four-card major, {hcp} HCP (natural, no Lebensohl)")
        if hcp >= 10 and _has_stopper(e, o) and (landy or not any(L[s] >= 5 for s in (Suit.CLUBS, Suit.DIAMONDS) if s != o)):
            if not (landy and max(L[Suit.CLUBS], L[Suit.DIAMONDS]) < 6 and hcp >= 10 and L[o] <= 3):
                return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, their suit stopped (natural)")
        if landy and hcp >= 10:
            return double(why=f"Double their Landy 2C: values ({hcp} HCP)")
        if not landy and L[o] >= 4 and hcp >= 8:
            return double(why=f"Penalty double of their 2{o.to_char()} ({L[o]} cards, {hcp} HCP)")
        for s in sorted((x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if x != o),
                        key=lambda x: -L[x]):
            if L[s] >= 5 and hcp >= 9:
                return bid(3 if not two(s) or L[s] >= 6 else 2, s,
                           why=f"{s.to_char()}: natural, {L[s]} cards, {hcp} HCP (no Lebensohl)")
            if (L[s] >= 5 and 5 <= hcp <= 8 and two(s)
                    and not (landy and s in (Suit.SPADES, Suit.HEARTS))):
                return bid(2, s, why=f"2{s.to_char()}: five-card suit at the 2 level (to play)")
        if hcp >= 10 and _has_stopper(e, o):
            return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, their suit stopped (natural)")
        return passb(why=f"Pass their 2{o.to_char()}: nothing natural to show ({hcp} HCP)")
    if hcp >= 10 and _has_stopper(e, overcall_suit):
        return bid(3, Suit.NOTRUMP, why="Lebensohl: direct 3NT promises stopper")

    if hcp >= 10:
        majors = [Suit.SPADES, Suit.HEARTS]
        for m in majors:
            if e.suit_lengths[m] >= 4 and m != overcall_suit:
                return bid(overcall.level + 1, overcall_suit,
                           alert=True,
                           why="Lebensohl Stayman cuebid")

    for m in (Suit.SPADES, Suit.HEARTS):
        if e.suit_lengths[m] >= 5 and hcp >= 10 and m != overcall_suit:
            return bid(3, m, why="Long major, game values")

    passed_before = any(s_ == state.seat and b_.is_pass for s_, b_ in state.bids)
    if (LEB_DIRECT and overcall.level == 2 and hcp <= 8 and not passed_before):
        two = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
               if s != overcall_suit and e.suit_lengths[s] >= 5
               and _BID_RANK[s] > _BID_RANK[overcall_suit]]
        if two and hcp >= 5:
            s2 = max(two, key=lambda x: e.suit_lengths[x])
            return bid(2, s2, why=f"2{s2.to_char()}: five-card suit at the 2 level over their "
                                  f"2{overcall_suit.to_char()} (to play)")
        if hcp <= 5 and not any(e.suit_lengths[x] >= 6 for x in
                                (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                                if x != overcall_suit):
            return passb(why="Pass their overcall: weak, no six-card suit")
    if (overcall.level == 2
            and hcp <= 8
            and not passed_before
            and any(e.suit_lengths[s] >= 5 for s in
                    (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                    if s != overcall_suit)):
        return bid(2, Suit.NOTRUMP, alert=True, why="Lebensohl relay (slow → weak)")

    if hcp <= 7:
        return passb(why="Insufficient to compete")

    return double(why="Negative double for takeout (Lebensohl context)")


def _has_stopper(e: HandEval, suit: Suit) -> bool:
    n = e.suit_lengths.get(suit, 0)
    h = e.suit_hcp.get(suit, 0)
    if n >= 1 and h >= 4:
        return True
    if n >= 2 and h >= 3:
        return True
    if n >= 3 and h >= 2:
        return True
    if n >= 4 and h >= 1:
        return True
    return False


def _respond_to_2nt(e: HandEval, system) -> Bid:
    hcp = e.hcp
    nt_max = system.two_nt_max_hcp
    nt_min = getattr(system, "two_nt_min_hcp", nt_max - 1)
    if e.is_balanced or e.is_semi_balanced:
        combined_min = hcp + nt_min
        if combined_min >= 37:
            return bid(7, Suit.NOTRUMP,
                       why=f"7NT count: {hcp}+{nt_min}+ ≥ 37 combined "
                           f"(grand zone, balanced)")
        if (combined_min >= 33
                and e.suit_lengths.get(Suit.HEARTS, 0) < 4
                and e.suit_lengths.get(Suit.SPADES, 0) < 4):
            return bid(6, Suit.NOTRUMP,
                       why=f"6NT count: {hcp}+{nt_min}+ ≥ 33 combined, "
                           f"no 4-card major (small slam zone)")
    if not _nt_transfers(system, "2NT"):
        for M in (Suit.SPADES, Suit.HEARTS):
            other = Suit.HEARTS if M == Suit.SPADES else Suit.SPADES
            if e.suit_lengths[M] >= 5 and e.suit_lengths[M] >= e.suit_lengths[other]:
                if e.suit_lengths[M] >= 6:
                    return bid(4, M, why=f"4{M.to_char()}: six cards over 2NT")
                return bid(3, M, why=f"3{M.to_char()}: five cards over 2NT, forcing")
    if e.suit_lengths[Suit.HEARTS] >= 5:
        return bid(3, Suit.DIAMONDS, alert=True, why="Jacoby transfer to hearts (over 2NT)")
    if e.suit_lengths[Suit.SPADES] >= 5:
        return bid(3, Suit.HEARTS, alert=True, why="Jacoby transfer to spades (over 2NT)")
    L = e.suit_lengths
    if (NT2_MINORS and system.has("nt2.transfers.3s_for_minors")
            and L[Suit.CLUBS] >= 4 and L[Suit.DIAMONDS] >= 4
            and max(L[Suit.CLUBS], L[Suit.DIAMONDS]) >= 5
            and L[Suit.SPADES] < 4 and L[Suit.HEARTS] < 4
            and (hcp >= 4 or L[Suit.CLUBS] + L[Suit.DIAMONDS] >= 11)):
        return bid(3, Suit.SPADES, alert=True, why="3S: both minors over 2NT")
    if (NT2_FLAT and e.distribution == (4, 3, 3, 3) and 4 <= hcp <= 8
            and (e.suit_lengths[Suit.SPADES] == 4 or e.suit_lengths[Suit.HEARTS] == 4)):
        return bid(3, Suit.NOTRUMP, why="3NT: flat 4-3-3-3 opposite 2NT, no Stayman")
    if e.suit_lengths[Suit.SPADES] == 4 or e.suit_lengths[Suit.HEARTS] == 4:
        return bid(3, Suit.CLUBS, alert=True, why="Stayman over 2NT")
    if hcp <= 4:
        return passb(why=f"Pass 2NT: {hcp} HCP — combined < 25 for "
                         f"3NT, partscore safer")
    if hcp >= max(8, 33 - nt_max):
        if hcp + nt_min >= 33:
            return bid(6, Suit.NOTRUMP, why=f"6NT: {hcp}+{nt_min} ≥ 33 combined")
        return bid(4, Suit.NOTRUMP, alert=True, why="Quantitative slam invite")
    return bid(3, Suit.NOTRUMP, why="To-play 3NT")


def _respond_to_strong_2c_neg2d(e: HandEval) -> Bid:
    L, H, hcp = e.suit_lengths, e.suit_hcp, e.hcp
    bal = e.is_balanced or e.is_semi_balanced
    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if L[s] >= 7 and e.has_ace[s] and e.has_king[s] and e.has_queen[s]:
            return bid(4, s, why=f"4{s.to_char()}: solid seven-card suit (over 2C)")
    for s in (Suit.SPADES, Suit.HEARTS):
        if L[s] == 6 and e.has_ace[s] and e.has_king[s] and e.has_queen[s]:
            return bid(3, s, why=f"3{s.to_char()}: solid six-card major (over 2C)")
    if hcp <= 7:
        return bid(2, Suit.DIAMONDS, alert=True, why=f"2D: negative ({hcp} HCP, 0-7)")
    if bal and hcp >= 11 and not any(L[M] >= 5 for M in (Suit.SPADES, Suit.HEARTS)):
        return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP balanced (11-13)")
    if S2C_POSITIVE and hcp <= 9 and not bal:
        top2 = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                if L[s] >= 6 and (e.has_ace[s] + e.has_king[s] + e.has_queen[s]) >= 2]
        if not top2:
            return bid(2, Suit.DIAMONDS, alert=True, why=f"2D: waiting, no good suit ({hcp} HCP)")
    for M in (Suit.SPADES, Suit.HEARTS):
        if L[M] >= 5 and L[M] >= max(L[Suit.DIAMONDS], L[Suit.CLUBS]):
            return bid(2, M, why=f"2{M.to_char()}: five {M.to_char()}, {hcp} HCP")
    for m in (Suit.DIAMONDS, Suit.CLUBS):
        if L[m] >= 5 and H[m] >= 5:
            return bid(3, m, why=f"3{m.to_char()}: good five-card {m.to_char()}, {hcp} HCP")
    if bal and hcp <= 10:
        return bid(2, Suit.NOTRUMP, why=f"2NT: {hcp} HCP balanced (8-10)")
    for M in (Suit.SPADES, Suit.HEARTS):
        if L[M] == 4 and H[M] >= 6:
            return bid(2, M, why=f"2{M.to_char()}: very good four-card {M.to_char()}, {hcp} HCP")
    if bal:
        return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP balanced")
    return bid(2, Suit.DIAMONDS, alert=True, why=f"2D: no natural positive ({hcp} HCP)")


def _respond_to_strong_2c(e: HandEval) -> Bid:
    if e.hcp >= 8:
        for s in (Suit.HEARTS, Suit.SPADES):
            if e.suit_lengths[s] >= 5:
                return bid(2, s, why="Strong response to 2C: 5+ suit, 8+ HCP")
    return bid(2, Suit.DIAMONDS, alert=True, why="Waiting (2D after 2C)")


def _respond_to_weak_two(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    suit = op.suit
    hcp = e.hcp
    fit = e.suit_lengths.get(suit, 0)
    opp_acted = [b_ for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner())
                 and not b_.is_pass]
    comp4 = (W2_RAISE4_COMP and opp_acted and hcp <= 12
             and not any(s_ == state.seat for s_, _ in state.bids)
             and all(b_.is_double or (b_.suit not in (None, Suit.NOTRUMP)) for b_ in opp_acted))
    if (P_W2_RAISE4 and (_strong_club(system) or comp4) and fit >= 4 and hcp >= 8
            and suit in (Suit.HEARTS, Suit.SPADES)
            and not (W2_ASK_GAME and hcp >= 15
                     and _is_legal_bid(bid(2, Suit.NOTRUMP), state))):
        cand = bid(4, suit, why=f"4{suit.to_char()}: four trumps opposite the weak two ({hcp} HCP)")
        if _is_legal_bid(cand, state):
            return cand
    if (W2_ASK_SHAPE and not _strong_club(system) and fit >= 4 and 11 <= hcp <= 12
            and (e.voids + e.singletons) >= 1
            and all(b_.is_pass for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner()))):
        inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
        return bid(2, Suit.NOTRUMP, alert=True, why=f"2NT inquiry ({inquiry}), {fit} trumps and shortness")
    if fit >= 4 and hcp <= 12:
        return bid(3, suit, why="Preemptive raise: 4+ trumps")
    if fit == 3 and hcp <= 9 and not (W2_RAISE_FLAT and e.distribution == (4, 3, 3, 3)):
        return bid(3, suit, why="Preemptive raise: 3 trumps, weak")
    short_pts = (3 * e.voids + 2 * e.singletons) if fit >= 3 else 0
    if (suit in (Suit.HEARTS, Suit.SPADES) and fit >= 2 and hcp >= 16
            and hcp + short_pts >= 18):
        inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
        return bid(2, Suit.NOTRUMP, alert=True,
                   why=f"2NT inquiry ({inquiry}), slam interest: {hcp} HCP, {fit} trumps")
    if fit >= 2 and hcp >= 16 and not (W2D_NO_4D and suit not in (Suit.HEARTS, Suit.SPADES)):
        if (W2_ASK_GAME and suit in (Suit.HEARTS, Suit.SPADES)
                and (fit == 2 or (fit >= 4 and _strong_club(system)))
                and _is_legal_bid(bid(2, Suit.NOTRUMP), state)):
            inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
            return bid(2, Suit.NOTRUMP, alert=True,
                       why=f"2NT inquiry ({inquiry}), game values: {hcp} HCP, {fit} trumps")
        return bid(4, suit, why="Game in major preempt")
    for m in (Suit.SPADES, Suit.HEARTS):
        if m == suit or e.suit_lengths[m] < 5 or fit >= 3:
            continue
        lv = _cheapest_level_over_auction(state, m)
        if (W2_NEW6 and hcp >= 13 and (e.suit_lengths[m] == 6
                                       or (lv == 2 and e.suit_lengths[m] == 7))):
            cand = bid(lv, m, why=f"New suit over the weak two: six {m.to_char()} (forcing), {hcp} HCP")
            if lv <= 3 and _is_legal_bid(cand, state):
                return cand
        if e.suit_lengths[m] >= 6 and hcp >= 13:
            return bid(4, m, why=f"4{m.to_char()}: own six-card suit, {hcp} HCP")
        if hcp >= (13 if W2_RESP else 11):
            cand = bid(_cheapest_level_over_auction(state, m), m,
                       why=f"New suit over the weak two: 5+ {m.to_char()} (forcing)")
            if cand.level <= 3 and _is_legal_bid(cand, state):
                return cand
    if W2_SINGLETON_PASS and fit <= 1 and hcp <= 16:
        return passb(why=f"Pass the weak two: misfit ({fit} trump), {hcp} HCP")
    if hcp >= 14 and not e.is_balanced:
        inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
        return bid(2, Suit.NOTRUMP, alert=True,
                   why=f"2NT inquiry ({inquiry})")
    if hcp >= 15 and e.is_balanced:
        if W2D_NO_4D and suit == Suit.DIAMONDS:
            return bid(2, Suit.NOTRUMP, alert=True, why="2NT inquiry (feature ask), balanced")
        if W2_BAL_4M and suit in (Suit.HEARTS, Suit.SPADES) and fit >= 3:
            return bid(4, suit, why=f"4{suit.to_char()}: {fit} trumps, balanced {hcp}")
        return bid(3, Suit.NOTRUMP, why="3NT to play")
    if (W2_ASK_BAL3 and 12 <= hcp <= 14 and e.is_balanced and fit >= 3
            and all(b_.is_pass for s_, b_ in state.bids
                    if s_ not in (state.seat, state.seat.partner()))
            and _is_legal_bid(bid(2, Suit.NOTRUMP), state)):
        inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
        return bid(2, Suit.NOTRUMP, alert=True, why=f"2NT inquiry ({inquiry}), balanced {hcp}, {fit} trumps")
    if W2_ASK_BAL and hcp >= 13 and e.is_balanced and _is_legal_bid(bid(2, Suit.NOTRUMP), state):
        inquiry = "Ogust" if system.has("resp.weak2.ogust") else "feature ask"
        return bid(2, Suit.NOTRUMP, alert=True, why=f"2NT inquiry ({inquiry}), balanced {hcp}")
    return passb()


PREEMPT_RESP = os.environ.get("BIQ_PREEMPT_RESP", "1") == "1"


def _respond_to_preempt(state, e: HandEval) -> Bid:
    op = state.opening_bid
    suit = op.suit
    fit = e.suit_lengths.get(suit, 0)
    hcp = e.hcp

    if (PREEMPT_RESP and suit in (Suit.HEARTS, Suit.SPADES) and fit >= 3
            and hcp >= 17 and op.level == 3
            and sum(e.has_ace[x] for x in e.has_ace) + e.has_king[suit] >= 2):
        cand = bid(4, Suit.NOTRUMP, alert=True,
                   why=f"RKC for {suit.to_char()} over partner's preempt ({hcp} HCP)")
        if _is_legal_bid(cand, state):
            return cand
    if (PREEMPT_RAISE and op.level == 3 and fit >= 3 and (hcp >= 8 or fit >= 4)
            and not state.opp_overcalled):
        lvl = 4
        cand = bid(lvl, suit, why=f"4{suit.to_char()}: {fit}-card raise of the preempt")
        if _is_legal_bid(cand, state) and (suit in (Suit.HEARTS, Suit.SPADES) or hcp < 16):
            return cand
    if ((fit >= 1 and hcp >= 16 or PREEMPT_RESP and hcp >= 15)
            and suit in (Suit.HEARTS, Suit.SPADES)):
        return bid(4, suit, why="Game raise of preempt")

    if hcp >= 16 and (e.is_balanced or e.is_semi_balanced):
        unbid = [s for s in (Suit.CLUBS, Suit.DIAMONDS,
                             Suit.HEARTS, Suit.SPADES)
                 if s != suit]
        if all(_has_stopper(e, s) for s in unbid):
            return bid(3, Suit.NOTRUMP, why="3NT after preempt: "
                                            "16+ balanced, stoppers")

    if hcp >= 17:
        for m in (Suit.SPADES, Suit.HEARTS):
            if m == suit:
                continue
            if e.suit_lengths[m] >= 6:
                level = (op.level
                         if _BID_RANK[m] > _BID_RANK[suit]
                         else op.level + 1)
                return bid(level, m,
                           why=f"{level}{m.to_char()}: 17+ HCP, "
                               f"6+ {m.to_char()}")

    if (hcp >= 18 and suit in (Suit.CLUBS, Suit.DIAMONDS)
            and fit >= 1):
        return bid(5, suit, why=f"5{suit.to_char()}: 18+ HCP, raise "
                                 "preempt to minor game")

    return passb()


def _respond_to_minor(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    minor = op.suit
    hcp = e.hcp

    inverted = (any(k.startswith("resp.minor.inverted") for k in system.raw_rules)
                and not state.rho_bids)
    fit = e.suit_lengths.get(minor, 0)
    if (RESP_1D_1NT11 and minor == Suit.DIAMONDS and not _strong_club(system)
            and not state.rho_bids and 10 <= hcp <= 11 and e.is_balanced
            and e.suit_lengths[Suit.HEARTS] < 4 and e.suit_lengths[Suit.SPADES] < 4):
        return bid(1, Suit.NOTRUMP, why=f"1NT: {hcp} balanced, no four-card major")
    if inverted and fit >= 4:
        has_4cM = (e.suit_lengths.get(Suit.HEARTS, 0) >= 4
                   or e.suit_lengths.get(Suit.SPADES, 0) >= 4)
        if not has_4cM:
            if hcp >= 10:
                return bid(2, minor, alert=True,
                           why=f"Inverted minor raise (2{minor.to_char()}): "
                               "10+ HCP, 4+ support, forcing")
            if hcp <= 9 and fit >= 5:
                return bid(3, minor, alert=True,
                           why=f"Inverted minor preempt (3{minor.to_char()}): "
                               "0-9 HCP, 5+ support")

    if hcp >= 6:
        h_, s_ = e.suit_lengths[Suit.HEARTS], e.suit_lengths[Suit.SPADES]
        if h_ >= 4 and h_ >= s_ and not (RESP_55_SPADES and h_ == s_ and h_ >= 5):
            return bid(1, Suit.HEARTS, why="4+ hearts, response to minor")
        if e.suit_lengths[Suit.SPADES] >= 4:
            return bid(1, Suit.SPADES, why="4+ spades, response to minor")
    if hcp == 5 and not state.rho_bids:
        for m in (Suit.SPADES, Suit.HEARTS):
            if e.suit_lengths[m] >= 5 and e.suit_hcp[m] >= 3:
                return bid(1, m, why=f"1{m.to_char()}: 5 HCP but a good "
                                     f"5-card {m.to_char()}")

    if hcp <= 5:
        return passb()
    if (minor == Suit.CLUBS and not state.rho_bids and hcp <= 12
            and (e.suit_lengths[Suit.DIAMONDS] >= 6
                 or (e.suit_lengths[Suit.DIAMONDS] >= 5
                     and (e.singletons or e.voids)))
            and e.suit_lengths[Suit.DIAMONDS] >= e.suit_lengths[Suit.CLUBS]):
        return bid(1, Suit.DIAMONDS, why="1D: new suit, forcing (no 4-card major)")
    mfit = e.suit_lengths.get(minor, 0)
    if mfit >= 5 and not (state.rho_bids and any(not b.is_pass for b in state.rho_bids)):
        if 6 <= hcp <= 9:
            return bid(2, minor, why=f"2{minor.to_char()}: raise, {mfit}-card support")
        if 10 <= hcp <= 12:
            return bid(3, minor, why=f"3{minor.to_char()}: limit raise, "
                                     f"{mfit}-card support")
    if 6 <= hcp <= 9:
        return bid(1, Suit.NOTRUMP, why="6-9 balanced, no 4cM, no minor fit")
    if (10 <= hcp and (e.singletons or e.voids)
            and minor == Suit.DIAMONDS and e.suit_lengths[Suit.CLUBS] >= 5
            and not state.rho_bids):
        return bid(2, Suit.CLUBS, why="2C: five+ clubs, unbalanced, 10+")
    if 10 <= hcp <= 12:
        return bid(2, Suit.NOTRUMP, why="10-12 invitational")
    if M_3NT_1516 and getattr(system, "name", "") == "TwoOverOne" and not state.rho_bids:
        if 13 <= hcp <= 14:
            if minor == Suit.DIAMONDS and e.suit_lengths[Suit.CLUBS] >= 4:
                return bid(2, Suit.CLUBS, why=f"2C: {hcp} HCP, game forcing")
        if 15 <= hcp <= 16 and e.is_balanced:
            return bid(3, Suit.NOTRUMP, why=f"3NT: balanced {hcp} (15-16)")
    if 13 <= hcp <= 15:
        return bid(3, Suit.NOTRUMP, why="13-15 game values")
    if 16 <= hcp <= 17:
        if e.longest_suit not in (minor, Suit.NOTRUMP):
            return bid(2, e.longest_suit, why="Strong 2-over-1 forcing")
        return bid(3, Suit.NOTRUMP, why="To play")
    if e.suit_lengths.get(minor, 0) >= 5:
        return bid(3, minor, alert=True,
                   why=f"3{minor.to_char()}: 18+ HCP + 5-card "
                       f"support, strong raise / slam interest")
    if (e.longest_suit not in (minor, Suit.NOTRUMP)
            and e.suit_lengths.get(e.longest_suit, 0) >= 5):
        return bid(2, e.longest_suit, alert=True,
                   why=f"Jump-shift 2{e.longest_suit.to_char()}: "
                       f"18+ HCP, slam interest")
    return bid(3, Suit.NOTRUMP,
               why="3NT: 18+ balanced; opener with extras "
                   "may continue toward slam")


def _respond_to_minor_competitive(state, e: HandEval, system) -> Bid:
    overcall = state.rho_bids[-1]
    hcp = e.hcp
    overcall_suit = overcall.suit
    if overcall.is_double:
        minor = state.opening_bid.suit
        if (system.has("resp.minor.truscott_2nt")
                and minor in (Suit.CLUBS, Suit.DIAMONDS)
                and e.suit_lengths.get(minor, 0) >= 4
                and 8 <= hcp <= 12):
            return bid(2, Suit.NOTRUMP, alert=True,
                       why=f"Truscott 2NT: 4+ {minor.to_char()} "
                           f"raise (8-12)")
        if hcp >= 10:
            return Bid(is_redouble=True, explanation="Redouble: 10+ HCP")
        if XDBL_MAJOR and 4 <= hcp <= 9:
            short = any(e.suit_lengths[x] <= 1 for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                        if x != minor or hcp >= 8)
            ms = sorted((Suit.HEARTS, Suit.SPADES),
                        key=lambda m: (-e.suit_lengths[m], m != Suit.HEARTS))
            for m in ms:
                L_ = e.suit_lengths[m]
                if L_ >= 5 or (L_ == 4 and short and hcp >= 6
                               and max(e.suit_lengths[Suit.CLUBS], e.suit_lengths[Suit.DIAMONDS]) < 6):
                    return bid(1, m, why=f"1{m.to_char()} over the double: "
                                         f"{L_}-card major, {hcp} HCP")
        if hcp >= 7:
            for m in (Suit.HEARTS, Suit.SPADES):
                if (e.suit_lengths[m] >= 4 and e.suit_hcp[m] >= 3
                        and e.suit_lengths[m] >= e.suit_lengths[
                            Suit.SPADES if m == Suit.HEARTS else Suit.HEARTS]):
                    return bid(1, m, why=f"1{m.to_char()} over the double: "
                                         f"natural, {hcp} HCP")
            if (minor == Suit.CLUBS and e.suit_lengths[Suit.DIAMONDS] >= 5):
                return bid(1, Suit.DIAMONDS, why="1D over the double: natural")
            if e.suit_lengths.get(minor, 0) >= 5:
                return bid(2, minor, why=f"2{minor.to_char()}: raise over "
                                         f"the double ({hcp} HCP)")
        return passb(why="Weak, nothing to show over the double")
    if overcall_suit is None:
        return _respond_to_minor(state, e, system)

    neg_max = _negative_double_max_level(system)
    can_neg_dbl = False
    if overcall.level <= neg_max and hcp >= 6:
        if overcall_suit == Suit.HEARTS:
            can_neg_dbl = (e.suit_lengths[Suit.SPADES] >= 4)
        elif overcall_suit == Suit.SPADES:
            can_neg_dbl = (e.suit_lengths[Suit.HEARTS] >= 4)
        elif overcall_suit in (Suit.CLUBS, Suit.DIAMONDS):
            can_neg_dbl = (e.suit_lengths[Suit.HEARTS] >= 4
                           and e.suit_lengths[Suit.SPADES] >= 4)
    if overcall.level <= neg_max and hcp >= 6:
        long_major = None
        if overcall_suit == Suit.HEARTS and e.suit_lengths[Suit.SPADES] >= 5:
            long_major = Suit.SPADES
        elif overcall_suit == Suit.SPADES and e.suit_lengths[Suit.HEARTS] >= 5:
            long_major = Suit.HEARTS
        elif overcall_suit in (Suit.CLUBS, Suit.DIAMONDS):
            for m in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths[m] >= 5:
                    long_major = m
                    break
        if long_major is not None:
            last_lvl = state.last_level or 1
            lvl = (last_lvl if _BID_RANK[long_major] > _BID_RANK[overcall_suit]
                   else last_lvl + 1)
            hl, hh = e.suit_lengths[Suit.HEARTS], e.suit_hcp.get(Suit.HEARTS, 0)
            free_2h = (FREE_2H_21 and not _strong_club(system)
                       and ((hl == 5 and hcp >= 10 and hh >= 4) or (hl == 6 and hcp >= 9)
                            or (hl >= 7 and hcp >= 8)))
            if (NEGX_1S_HEARTS and overcall_suit == Suit.SPADES and overcall.level == 1
                    and long_major == Suit.HEARTS and lvl == 2 and not free_2h):
                return double(why="Negative double: 5+ hearts over their 1S")
            cand = bid(lvl, long_major,
                       why=f"{lvl}{long_major.to_char()} natural "
                           f"({e.suit_lengths[long_major]}+), not a neg double")
            if _is_legal_bid(cand, state):
                return cand

    if can_neg_dbl:
        return double(
            why=f"Negative double (Sputnik ≤{neg_max})")

    minor_op = state.opening_bid.suit
    if (minor_op in (Suit.CLUBS, Suit.DIAMONDS)
            and e.suit_lengths.get(minor_op, 0) >= 4):
        target_level = max(2, overcall.level + 1
                           if _BID_RANK[minor_op] <= _BID_RANK[overcall_suit]
                           else overcall.level)
        if 6 <= hcp <= 9 and target_level <= 3:
            return bid(target_level, minor_op,
                       why=f"Competitive raise of partner's "
                           f"{minor_op.to_char()} ({hcp} HCP, "
                           f"4+ support)")
        if 10 <= hcp <= 12 and target_level + 1 <= 4:
            return bid(target_level + 1, minor_op,
                       why=f"Limit-raise jump in partner's "
                           f"{minor_op.to_char()} ({hcp} HCP, "
                           f"4+ support)")

    nfb = system.has("comp.negative_free_bids")
    for m in (Suit.HEARTS, Suit.SPADES):
        if m != overcall_suit and e.suit_lengths[m] >= 5:
            if (state.last_suit_bid is None
                    or _BID_RANK[m] > _BID_RANK[state.last_suit_bid]):
                level = state.last_level
            else:
                level = state.last_level + 1
            if level <= 1 and (hcp >= 6 or not LEGALIZE_STRICT):
                return bid(level, m,
                           why="1-level new-suit overcall response (forcing)")
            if e.suit_lengths[m] >= 6 and hcp >= 13:
                return bid(4, m,
                           why=f"4{m.to_char()}: 6+ {m.to_char()}, "
                               f"game values, no need to cuebid")
            if (e.suit_lengths[m] >= 5
                    and hcp >= 13
                    and level <= overcall.level):
                return bid(level, m,
                           why=f"Forcing {level}{m.to_char()}: 5+ "
                               f"with game values (preferred over cuebid)")
            if nfb:
                if 8 <= hcp <= 10:
                    return bid(level, m, alert=True,
                               why="Negative free bid (8-10, 5+ in suit, "
                                   "NON-forcing)")
                if hcp >= 13:
                    return bid(overcall.level + 1, overcall_suit, alert=True,
                               why="Cuebid: game-forcing values (NFB system)")
            elif hcp >= 10 and level <= 3:
                return bid(level, m,
                           why=f"Forcing {level}{m.to_char()} "
                               "in unbid major")
    if hcp >= 11 and overcall_suit is not None:
        for m in (Suit.CLUBS, Suit.DIAMONDS):
            if (m in (minor_op, overcall_suit) or e.suit_lengths[m] < 5):
                continue
            lvl = _cheapest_level_over_auction(state, m)
            if lvl <= 2:
                cand = bid(lvl, m, why=f"Forcing {lvl}{m.to_char()}: 5+ "
                                       f"{m.to_char()}, {hcp} HCP")
                if _is_legal_bid(cand, state):
                    return cand
    if hcp >= 13 and _has_stopper(e, overcall_suit):
        cand = bid(3, Suit.NOTRUMP, why="3NT: 13+, stopper in their suit")
        if _is_legal_bid(cand, state):
            return cand
    if hcp >= 10 and _has_stopper(e, overcall_suit):
        return bid(2, Suit.NOTRUMP, why="2NT, 10-12, stopper in opp's suit")
    if (OVR1NT_RUN6 and overcall.level == 1 and overcall.suit == Suit.NOTRUMP
            and 3 <= hcp <= 9 and min(e.suit_lengths.values()) <= 1
            and not any(not b_.is_pass for b_ in state.my_bids)):
        for m in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if e.suit_lengths[m] >= 6:
                cand = bid(2, m, why=f"2{m.to_char()}: six-card suit over their 1NT, to play")
                if _is_legal_bid(cand, state):
                    return cand
    return passb(why="Nothing to add over the overcall")


def _respond_to_major(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    major = op.suit
    hcp = e.hcp
    fit = e.suit_lengths.get(major, 0)

    bergen = any(k.startswith("resp.major.bergen") for k in system.raw_rules)

    maj_min = getattr(system, 'one_major_card_min', 5)
    if (maj_min <= 4
            and major == Suit.HEARTS
            and e.suit_lengths[Suit.SPADES] >= 4
            and e.suit_lengths[Suit.HEARTS] <= 4
            and 6 <= hcp <= 17):
        return bid(1, Suit.SPADES,
                   why=f"Acol up-the-line: 1♠ over 1♥ with 4+♠ "
                       f"({hcp} HCP, finds 4-4 spade fit if "
                       f"opener has it)")

    if fit >= 4:
        has_source_of_tricks = any(
            e.suit_lengths[ss] >= 5 and e.suit_hcp[ss] >= 5
            and ss != major
            for ss in (Suit.CLUBS, Suit.DIAMONDS,
                       Suit.HEARTS, Suit.SPADES)
        )
        if not has_source_of_tricks:
            for short in (Suit.SPADES, Suit.HEARTS,
                           Suit.DIAMONDS, Suit.CLUBS):
                if short == major:
                    continue
                if e.suit_lengths[short] <= 1 and 13 <= hcp <= 15:
                    level = 3 if _BID_RANK[short] > _BID_RANK[major] else 4
                    return bid(level, short, alert=True,
                               why=f"Splinter raise: 4+ "
                                   f"{major.to_char()}, shortness "
                                   f"{short.to_char()}")
        if hcp >= 13 and system.has("resp.major.jacoby_2nt"):
            return bid(2, Suit.NOTRUMP, alert=True,
                       why="Jacoby 2NT: 4+ support, GF")
        if (hcp >= 13
                and any(e.suit_lengths[s] >= 5
                        and e.suit_hcp[s] >= 5
                        and s != major
                        for s in (Suit.CLUBS, Suit.DIAMONDS,
                                   Suit.HEARTS, Suit.SPADES))):
            for s in (Suit.CLUBS, Suit.DIAMONDS):
                if (e.suit_lengths[s] >= 5
                        and e.suit_hcp[s] >= 5
                        and s != major):
                    return bid(2, s, alert=True,
                               why=f"2-over-1 GF in 5+{s.to_char()} "
                                   f"(slam try, 4+{major.to_char()} "
                                   f"+ source-of-tricks)")
            if (major == Suit.SPADES
                    and e.suit_lengths[Suit.HEARTS] >= 5
                    and e.suit_hcp[Suit.HEARTS] >= 5):
                return bid(2, Suit.HEARTS, alert=True,
                           why="2-over-1 GF in 5+H "
                               "(slam try, 4+S + source-of-tricks)")
        if (hcp >= 17 or (hcp >= 15 and fit >= 5)) and e.voids == 0:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC: {hcp} HCP and {fit} trumps opposite an opening")
        if hcp >= 13:
            return bid(4, major,
                       why=f"4+{major.to_char()} game raise "
                           f"(no Jacoby 2NT)")
        if bergen:
            if BERGEN_LIMITS and hcp <= 9 and fit >= 4 and not any(not b_.is_pass for b_ in state.rho_bids) and (
                    e.voids >= 1 or fit >= 6
                    or (fit >= 5 and sorted(e.suit_lengths.values())[-2] >= 5)):
                return bid(4, major, why=f"4{major.to_char()}: weak, {fit} trumps and shape")
            if (BERGEN_LIMITS and hcp <= 6 and fit in (4, 5)
                    and e.distribution in ((4, 3, 3, 3), (5, 3, 3, 2))):
                return bid(2, major, why=f"2{major.to_char()}: flat {fit}-card raise, {hcp} HCP")
            lo3c = 8 if BERGEN_OPENER else 10
            if (BERGEN_LIMITS and not _strong_club(system)
                    and (hcp == 7 or (hcp == 6 and fit >= 5))):
                return bid(3, Suit.CLUBS, alert=True,
                           why=f"Bergen 3♣: constructive raise ({hcp} HCP, {fit} trumps)")
            if lo3c <= hcp <= (10 if BERGEN_OPENER else 11):
                return bid(3, Suit.CLUBS, alert=True,
                           why=f"Bergen 3♣: constructive raise ({lo3c}-"
                               f"{10 if BERGEN_OPENER else 11}, 4+ trumps)")
            if (11 if BERGEN_OPENER else 12) <= hcp <= 13:
                return bid(3, Suit.DIAMONDS, alert=True,
                           why="Bergen 3♦: limit raise (4+ trumps)")
            if hcp < lo3c:
                return bid(3, major, alert=True,
                           why="Bergen 3M: weak preemptive raise (4+ trumps)")
        else:
            if 10 <= hcp <= 12:
                return bid(3, major, why="Limit raise (10-12)")
        if hcp <= 9 and fit >= 5:
            return bid(4, major, why="Weak preemptive jump to game")
        if 6 <= hcp <= 9:
            return bid(2, major, why="Simple raise (6-9)")

    if fit == 3:
        if 6 <= hcp <= 9:
            return bid(2, major, why="3-card simple raise")
        if (10 <= hcp <= 13
                and system.has("resp.major.2nt_three_card_raise")):
            return bid(2, Suit.NOTRUMP, alert=True,
                       why="Precision: 2NT = 3-card limit raise (10-13)")
        if (11 <= hcp <= 12
                and e.is_balanced
                and not system.has("resp.major.jacoby_2nt")
                and not system.has("resp.major.2nt_three_card_raise")
                and not system.has("resp.major.2nt_natural_11_12")
                ):
            return bid(2, Suit.NOTRUMP,
                       why=f"Natural 2NT invite: 11-12 balanced + "
                           f"3-card {major.to_char()} support")
        if (hcp >= 12
                and system.has("resp.major.forcing_1nt")):
            for side in (Suit.CLUBS, Suit.DIAMONDS):
                if e.suit_lengths[side] >= 5 and side != major:
                    return bid(2, side, alert=True,
                               why=f"2/1 GF in 5+{side.to_char()} "
                                   f"({hcp} HCP, 3-card "
                                   f"{major.to_char()} support — "
                                   f"set trumps later)")
            if (major == Suit.SPADES
                    and e.suit_lengths[Suit.HEARTS] >= 5):
                return bid(2, Suit.HEARTS, alert=True,
                           why=f"2/1 GF in 5+♥ ({hcp} HCP, "
                               f"3-card ♠ support — set trumps "
                               f"later)")

        if (10 <= hcp <= 12
                and system.has("resp.major.forcing_1nt")):
            return bid(1, Suit.NOTRUMP, alert=True,
                       why=f"2/1 forcing 1NT response (10-12, "
                           f"3-card {major.to_char()} support — "
                           f"continue with 3M next turn)")
        if (10 <= hcp <= 12
                and getattr(system, "one_major_card_min", 5) <= 4
                and not system.has("resp.major.forcing_1nt")):
            for side in (Suit.CLUBS, Suit.DIAMONDS):
                if e.suit_lengths[side] >= 4 and side != major:
                    return bid(2, side, alert=True,
                               why=f"Acol natural 2{side.to_char()}: "
                                   f"4+ {side.to_char()}, "
                                   f"{hcp} HCP, forcing 1 round")
        if 10 <= hcp <= 12:
            return bid(3, major, why="3-card limit raise")
        if (13 <= hcp <= 15
                and e.is_balanced
                and system.has("resp.major.truscott_3nt")):
            return bid(3, Suit.NOTRUMP, alert=True,
                       why="Truscott 3NT: 13-15 balanced, 3-card support")

    if major == Suit.HEARTS and e.suit_lengths[Suit.SPADES] >= 4 and hcp >= 6:
        return bid(1, Suit.SPADES, why="1S response (4+ spades)")

    if hcp >= 13:
        for s in (Suit.CLUBS, Suit.DIAMONDS):
            if e.suit_lengths[s] >= 4 and (s != major):
                return bid(2, s, alert=True, why="2-over-1 game forcing")
        if major == Suit.SPADES and e.suit_lengths[Suit.HEARTS] >= 5:
            return bid(2, Suit.HEARTS, alert=True, why="2-over-1 GF")
        if (e.is_balanced and hcp >= 16 and SLAM_STRONG_RESP
                and not (state.rho_bids and not state.rho_bids[-1].is_pass)):
            s = (Suit.CLUBS if e.suit_lengths[Suit.CLUBS]
                 >= e.suit_lengths[Suit.DIAMONDS] else Suit.DIAMONDS)
            return bid(2, s, alert=True,
                       why=f"2-over-1 game forcing ({hcp} balanced, "
                           f"slam interest)")
        if e.is_balanced:
            return bid(3, Suit.NOTRUMP, why="13-15 balanced, no fit")
        return bid(2, Suit.NOTRUMP, alert=True, why="Jacoby 2NT? No support — fallback")

    if (not system.has("resp.major.forcing_1nt") and not _strong_club(system)
            and hcp >= system.two_over_one_min_hcp):
        L = e.suit_lengths
        side = [x for x in (Suit.DIAMONDS, Suit.CLUBS) if L[x] >= 5]
        if major == Suit.SPADES and L[Suit.HEARTS] >= 5:
            side.append(Suit.HEARTS)
        if side:
            x = max(side, key=lambda s_: (L[s_], s_ == Suit.HEARTS))
            cand = bid(2, x, why=f"Natural 2{x.to_char()}: {L[x]} {x.to_char()}, {hcp} HCP "
                                 f"(forcing one round)")
            if _is_legal_bid(cand, state):
                return cand
    if (ACOL_1NT_RANGE and 10 <= hcp <= 12
            and getattr(system, "one_major_card_min", 5) <= 4
            and not system.has("resp.major.forcing_1nt")
            and not any(s == state.seat for s, b in state.bids)):
        L = e.suit_lengths
        m = Suit.CLUBS if L[Suit.CLUBS] >= L[Suit.DIAMONDS] else Suit.DIAMONDS
        if L[m] >= 4:
            cand = bid(2, m, why=f"Natural 2{m.to_char()}: {L[m]} {m.to_char()}, {hcp} HCP "
                                 f"(too strong for Acol's 1NT)")
            if _is_legal_bid(cand, state):
                return cand
    if 6 <= hcp <= 12:
        return bid(1, Suit.NOTRUMP, alert=True, why="1NT semi-forcing")

    return passb()


def _respond_to_major_competitive(state, e: HandEval, system) -> Bid:
    overcall = state.rho_bids[-1]
    hcp = e.hcp
    op_suit = state.opening_bid.suit
    other_major = Suit.SPADES if op_suit == Suit.HEARTS else Suit.HEARTS

    if overcall.is_double:
        if hcp >= 10:
            return Bid(is_redouble=True, explanation="Redouble (10+)")
        fit = e.suit_lengths.get(op_suit, 0)
        if fit >= 4 and ((7 <= hcp <= 9) or (3 <= hcp <= 6
                                              and (e.singletons or e.voids))):
            return bid(3, op_suit, why=f"Preemptive raise over the double "
                                       f"({fit} trumps, {hcp} HCP)")
        if fit >= 3 and 5 <= hcp <= 9:
            return bid(2, op_suit, why=f"Raise over the double ({hcp} HCP)")
        return _respond_to_major(state, e, system)

    if (M_OVR1NT_PASS and overcall.suit == Suit.NOTRUMP and overcall.level == 1
            and hcp <= 7 and e.suit_lengths.get(op_suit, 0) <= 2):
        return passb(why="Pass their 1NT: weak, no fit")
    if overcall.suit is None or overcall.suit == Suit.NOTRUMP:
        return _respond_to_major(state, e, system)

    neg_max = _negative_double_max_level(system)
    support_first = ((NEGX_SUPPORT_FIRST or (NEGX_SUPPORT_21 and not _strong_club(system))
                      or (NEGX_SUPPORT_P and _strong_club(system)
                          and (e.suit_lengths.get(op_suit, 0) >= 4 or hcp <= 9)))
                     and e.suit_lengths.get(op_suit, 0) >= 3
                     and hcp <= 12 and overcall.level <= 2
                     and not (NEGX_SUPPORT_21 and not NEGX_SUPPORT_FIRST
                              and e.suit_lengths.get(op_suit, 0) == 3 and hcp >= 11))
    if (hcp >= 6 and overcall.level <= neg_max and not support_first
            and overcall.suit is not None
            and overcall.suit != Suit.NOTRUMP
            and overcall.suit != op_suit):
        if overcall.suit in (Suit.CLUBS, Suit.DIAMONDS):
            if e.suit_lengths[other_major] >= 4:
                return double(why=f"Negative double: 4+ "
                                  f"{other_major.to_char()}")
        elif overcall.suit in (Suit.HEARTS, Suit.SPADES):
            if NEGX_THEIR_MAJOR and other_major == overcall.suit:
                if e.suit_lengths[overcall.suit] >= 4 and not (
                        CUE_RAISE3 and e.suit_lengths.get(op_suit, 0) >= 4 and hcp >= 10):
                    t = overcall.suit
                    th = e.has_ace.get(t) or e.has_king.get(t) or e.has_queen.get(t)
                    if (NEGX_THEIR_NT and _strong_club(system) and hcp >= 10
                            and e.suit_lengths[t] == 4 and th):
                        for m in (Suit.DIAMONDS, Suit.CLUBS):
                            if e.suit_lengths.get(m, 0) >= 6 and hcp <= 12:
                                lv = _cheapest_level_over_auction(state, m)
                                if lv <= 2:
                                    return bid(lv, m, why=f"Free {lv}{m.to_char()}: six-card suit, "
                                                          f"four of their {t.to_char()}")
                        fives = max(e.suit_lengths.values()) >= 5
                        if hcp >= 13 or (hcp == 12 and fives):
                            return bid(3, Suit.NOTRUMP, why=f"3NT: four of their {t.to_char()}, {hcp} HCP")
                        if hcp >= 11:
                            return bid(2, Suit.NOTRUMP, why=f"2NT: four of their {t.to_char()}, {hcp} HCP")
                        return bid(1, Suit.NOTRUMP, why=f"1NT: four of their {t.to_char()}, {hcp} HCP")
                    return passb(why=f"Pass: four+ of their {overcall.suit.to_char()}, "
                                     f"no negative double")
            elif e.suit_lengths[other_major] >= 4:
                return double(why=f"Negative double: 4+ "
                                  f"{other_major.to_char()}")

    fit = e.suit_lengths.get(op_suit, 0)
    if (fit >= 4 and overcall.level <= 2
            and (7 <= hcp <= 9 or (4 <= hcp <= 6 and (e.singletons or e.voids)))):
        cand = bid(3, op_suit, why=f"Competitive jump raise (4 trumps, {hcp} HCP)")
        if _is_legal_bid(cand, state):
            return cand
    if fit >= 3 and (6 <= hcp <= 9 or (support_first and fit == 3 and hcp == 10)) and overcall.level <= 2:
        return bid(2, op_suit, why="Competitive raise")
    cue3 = (CUE_RAISE3 and fit == 3 and hcp >= 14 and overcall.level == 1
            and overcall.suit is not None and e.suit_lengths[overcall.suit] <= 3)
    if (fit >= 4 and hcp >= 10) or cue3:
        if CUE_RAISE and overcall.suit not in (None, Suit.NOTRUMP, op_suit):
            if overcall.level <= 2:
                lv = _cheapest_level_over_auction(state, overcall.suit)
                cand = bid(lv, overcall.suit, alert=True,
                           why=f"Cue raise: {fit} trumps, {hcp} HCP (limit raise+)")
                if lv <= 3 and _is_legal_bid(cand, state):
                    return cand
            elif overcall.level == 3:
                cand = bid(4, op_suit, why=f"4{op_suit.to_char()}: {fit} trumps over their 3-level overcall")
                if _is_legal_bid(cand, state):
                    return cand
        return bid(3, op_suit, why="Limit raise (competitive)")

    if e.suit_lengths[other_major] >= 5 and hcp >= 10:
        return bid(2, other_major, alert=True, why="New suit forcing (competitive)")

    for m in sorted((Suit.DIAMONDS, Suit.CLUBS),
                    key=lambda x: (-e.suit_lengths.get(x, 0), -_BID_RANK[x])):
        if (hcp >= 10 and m != overcall.suit and e.suit_lengths.get(m, 0) >= 5
                and (fit <= 1 or not e.is_balanced)):
            lvl = _cheapest_level_over_auction(state, m)
            if lvl <= 3:
                return bid(lvl, m, why=f"New suit {lvl}{m.to_char()} "
                                       f"(forcing, {e.suit_lengths[m]} cards)")

    if hcp >= 10 and _has_stopper(e, overcall.suit):
        return bid(2, Suit.NOTRUMP, why="2NT, stopper, 10-12 HCP")

    return passb()

def _p1c1d_nt_rebid(state, e: HandEval, p_last: Bid) -> Optional[Bid]:
    if not P1C1D_NT_READ or not _is_call(p_last, 1, Suit.NOTRUMP):
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    his = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if (len(mine) != 2 or len(his) != 2 or not _is_call(mine[0], 1, Suit.CLUBS)
            or not _is_call(his[0], 1, Suit.DIAMONDS) or mine[1].level != 1
            or mine[1].suit not in (Suit.HEARTS, Suit.SPADES) or state.opener_seat != state.seat
            or any(not b_.is_pass for b_ in list(state.rho_bids) + list(state.lho_bids))):
        return None
    M = mine[1].suit
    L = e.suit_lengths
    tag = f"1C-1D-1{M.to_char()}-1NT (partner 0-7)"
    if L.get(M, 0) >= 6:
        return bid(2, M, why=f"{tag}: six-card {M.to_char()}")
    if e.hcp >= 18:
        side = [s_ for s_ in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                if s_ != M and L.get(s_, 0) >= 4]
        if side:
            s_ = max(side, key=lambda x: (L.get(x, 0), -_BID_RANK[x]))
            c = bid(2, s_, why=f"{tag}: four+ {s_.to_char()}, {e.hcp} HCP")
            if _is_legal_bid(c, state):
                return c
    if e.hcp >= 20:
        return bid(2, Suit.NOTRUMP, why=f"{tag}: {e.hcp} HCP, invite")
    return passb(why=f"{tag}: pass, {e.hcp} HCP opposite a negative")


def _precision_1c_rebid(state, e: HandEval, p_last: Bid, system=None) -> Bid:
    hcp = e.hcp
    kokish = bool(system) and system.has("open.kokish")

    nr = _p1c1d_nt_rebid(state, e, p_last)
    if nr is not None:
        return nr

    if p_last.level == 1 and p_last.suit == Suit.DIAMONDS:
        if kokish:
            real_hearts = (e.suit_lengths[Suit.HEARTS] >= 5
                           and 16 <= hcp <= 19
                           and not e.is_balanced)
            strong_bal = (e.is_balanced and 22 <= hcp <= 23)
            if KOKISH_2425:
                real_hearts = False
                strong_bal = e.is_balanced and 24 <= hcp <= 25
            if real_hearts or strong_bal:
                return bid(2, Suit.HEARTS, alert=True,
                           why=("Kokish 2♥: 24-25 balanced; partner relays 2♠" if KOKISH_2425 else
                                "Kokish 2♥: 5+ hearts (16-19) OR "
                                "22-23 balanced; partner relays 2♠"))

        if MAJOR_1C1D and hcp <= 21:
            if e.suit_lengths[Suit.SPADES] >= 5:
                return bid(1, Suit.SPADES, why="Precision 1C-1D: 5+ spades, 16+")
            if e.suit_lengths[Suit.HEARTS] >= 5:
                return bid(1, Suit.HEARTS, why="Precision 1C-1D: 5+ hearts, 16+")
        if not e.is_balanced:
            if e.suit_lengths[Suit.SPADES] >= 5:
                return bid(1, Suit.SPADES, why="Precision 1C-1D: 5+ spades, 16+")
            if e.suit_lengths[Suit.HEARTS] >= 5:
                return bid(1, Suit.HEARTS, why="Precision 1C-1D: 5+ hearts, 16+")
            if e.suit_lengths[Suit.DIAMONDS] >= 5:
                return bid(2, Suit.DIAMONDS, why="Precision 1C-1D: 5+ diamonds, 16+")
            if e.suit_lengths[Suit.CLUBS] >= 5:
                return bid(2, Suit.CLUBS, why="Precision 1C-1D: 5+ clubs, 16+")
        if 16 <= hcp <= 19:
            return bid(1, Suit.NOTRUMP, why="Precision 1C-1D: 16-19 balanced")
        if 20 <= hcp <= 21:
            return bid(2, Suit.NOTRUMP, why="Precision 1C-1D: 20-21 balanced")
        if 22 <= hcp <= 24:
            return bid(2, Suit.NOTRUMP, why="Precision 1C-1D: 22-24 balanced")
        if hcp >= 25:
            return bid(3, Suit.NOTRUMP, why="Precision 1C-1D: 25+ balanced")
        return bid(1, Suit.NOTRUMP, why="Precision 1C-1D: rebid 1NT (no clear shape)")

    if p_last.level == 1 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        major = p_last.suit
        if e.suit_lengths[major] >= 3:
            their_x = any(b_.is_double for s_, b_ in state.bids
                          if s_ not in (state.seat, state.seat.partner()))
            if (P1C_1M_JUMP4 and e.suit_lengths[major] >= 4 and len(state.my_bids) == 1
                    and not their_x):
                return bid(3, major, why=f"Precision 1C-1{major.to_char()}: four+ trumps (3{major.to_char()})")
            if RAISE_1C1M:
                return bid(2, major, why=f"Precision 1C-1{major.to_char()}: "
                                         f"raise, trumps agreed (GF)")
            if e.hcp >= 20 or e.controls >= 5:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why="Precision 1C-1M: RKC after fit, slam interest")
            return bid(3, major, why="Precision 1C-1M: simple raise (GF)")
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if s == major:
                continue
            if e.suit_lengths[s] >= 5:
                level = 2 if _BID_RANK[s] < _BID_RANK[major] else 2
                return bid(level, s, why=f"Precision 1C-1M: own {s.to_char()} suit")
        if hcp <= 19:
            return bid(2, Suit.NOTRUMP, why="Precision 1C-1M: balanced no fit")
        return bid(3, Suit.NOTRUMP, why="Precision 1C-1M: extras balanced")

    if p_last.level == 1 and p_last.suit == Suit.NOTRUMP:
        if REBID_1C1H and hcp <= 22:
            if e.suit_lengths[Suit.SPADES] >= 5:
                return bid(2, Suit.SPADES, why="Precision 1C-1NT: 5+ spades")
            if e.suit_lengths[Suit.HEARTS] >= 5:
                return bid(2, Suit.HEARTS, why="Precision 1C-1NT: 5+ hearts")
        if SLAM_PREC_1C and e.is_balanced and hcp >= 23:
            return bid(6, Suit.NOTRUMP,
                       why=f"Precision 1C-1NT: {hcp} opposite 8-13, slam")
        if e.is_balanced and hcp >= (20 if SLAM_PREC_1C else 22):
            return bid(4, Suit.NOTRUMP, alert=True,
                       why="Precision 1C-1NT: quantitative slam invite")
        if e.suit_lengths[Suit.SPADES] >= 5:
            return bid(2, Suit.SPADES, why="Precision 1C-1NT: 5+ spades")
        if e.suit_lengths[Suit.HEARTS] >= 5:
            return bid(2, Suit.HEARTS, why="Precision 1C-1NT: 5+ hearts")
        if SLAM_PREC_1C and not e.is_balanced and hcp >= 19:
            for m in (Suit.DIAMONDS, Suit.CLUBS):
                if e.suit_lengths[m] >= 6 or (
                        e.suit_lengths[m] >= 5 and e.suit_lengths[
                            Suit.CLUBS if m == Suit.DIAMONDS
                            else Suit.DIAMONDS] >= 5):
                    return bid(3, m, why=f"Precision 1C-1NT: natural "
                                         f"{m.to_char()}, 19+ unbalanced")
        if hcp >= 19:
            return bid(3, Suit.NOTRUMP, why="Precision 1C-1NT: 19+ balanced")
        return bid(2, Suit.NOTRUMP, why="Precision 1C-1NT: invitational")

    if p_last.level == 2 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS):
        minor = p_last.suit
        if e.suit_lengths[Suit.SPADES] >= 5:
            return bid(2, Suit.SPADES,
                       why=f"Precision 1C-2{minor.to_char()}: 5+ spades")
        if e.suit_lengths[Suit.HEARTS] >= 5:
            return bid(2, Suit.HEARTS,
                       why=f"Precision 1C-2{minor.to_char()}: 5+ hearts")
        if not e.is_balanced:
            for m in (Suit.HEARTS, Suit.SPADES):
                if e.suit_lengths[m] == 4:
                    return bid(2, m, why=f"Precision 1C-2{minor.to_char()}: "
                                         f"4 {m.to_char()}, unbalanced")
        if e.is_balanced and hcp >= 22:
            return bid(3, Suit.NOTRUMP,
                       why=f"Precision 1C-2{minor.to_char()}: "
                           f"22+ balanced (game in NT)")
        if e.is_balanced:
            return bid(2, Suit.NOTRUMP,
                       why=f"Precision 1C-2{minor.to_char()}: "
                           f"balanced rebid (16-21, partner inquires)")
        if e.suit_lengths[minor] >= 4:
            return bid(3, minor,
                       why=f"Precision 1C-2{minor.to_char()}: "
                           f"4+ trump fit (unbalanced)")
        return bid(2, Suit.NOTRUMP,
                   why=f"Precision 1C-2{minor.to_char()}: "
                       f"no major, no 4-card fit (NT description)")

    if (SLAM_PREC_1C and p_last.level == 4
            and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and len(state.my_bids) == 2 and state.my_bids[1].level == 3
            and state.my_bids[1].suit == p_last.suit
            and state.partner_bids[0].level == 1
            and state.partner_bids[0].suit == Suit.NOTRUMP
            and not _slam_already_explored(state)):
        if hcp >= 19:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC for {p_last.suit.to_char()}: partner "
                           f"raised, {hcp} HCP")
        return bid(5, p_last.suit, why="Precision: minor-suit game")

    intervention_before_response = False
    if state.partner_bids and state.opener_seat is not None:
        partner_seat = state.seat.partner()
        partner_first_idx = next(
            (i for i, (s, b) in enumerate(state.bids)
             if s == partner_seat and not b.is_pass), None)
        if partner_first_idx is not None:
            intervention_before_response = any(
                not b.is_pass and s != state.opener_seat and s != partner_seat
                for s, b in state.bids[:partner_first_idx])

    if (p_last.level == 2 and p_last.suit == Suit.NOTRUMP
            and len(state.partner_bids) == 1):
        if intervention_before_response:
            if hcp >= 17:
                return bid(3, Suit.NOTRUMP,
                           why="Precision 1C-(intervention)-2NT: "
                               "raise competitive 8-11 to 3NT game "
                               "(opener has extras)")
            return passb(
                why="Precision 1C-(intervention)-2NT: respect "
                    "partner's 8-11 with min opener")
        if hcp >= 18:
            return bid(6, Suit.NOTRUMP,
                       why="Precision 1C-2NT: 22+14 = slam in NT")
        return bid(3, Suit.NOTRUMP,
                   why="Precision 1C-2NT: 22+14 = 3NT game")

    if (p_last.level == 3 and p_last.suit == Suit.NOTRUMP
            and len(state.partner_bids) == 1):
        if intervention_before_response:
            return passb(
                why="Precision 1C-(intervention)-3NT: partner's "
                    "competitive 12+ balanced — game reached, no "
                    "slam push without extras")
        if SLAM_PREC_1C:
            if hcp + 17 >= 37:
                return bid(7, Suit.NOTRUMP,
                           why=f"Precision 1C-3NT: {hcp}+17 = grand slam")
            return bid(6, Suit.NOTRUMP,
                       why=f"Precision 1C-3NT: {hcp}+17 = slam values")
        if hcp >= 22:
            return bid(6, Suit.NOTRUMP,
                       why="Precision 1C-3NT: 22+17 = slam values")
        return passb(why="Precision 1C-3NT: respect signoff")

    if (p_last.level == 3 and p_last.suit == Suit.NOTRUMP
            and len(state.partner_bids) >= 2):
        return passb(why="Partner signed off at 3NT — respect it")

    if (kokish and p_last.level == 2 and p_last.suit == Suit.SPADES
            and any(b.level == 2 and b.suit == Suit.HEARTS
                    for b in state.my_bids)
            and any(b.level == 1 and b.suit == Suit.DIAMONDS
                    for b in state.partner_bids)):
        if e.is_balanced and 22 <= hcp <= 23:
            return bid(2, Suit.NOTRUMP, alert=True,
                       why="Kokish clarification: 22-23 balanced "
                           "(2NT shows it wasn't real hearts)")
        if e.suit_lengths[Suit.HEARTS] >= 5 and 16 <= hcp <= 19:
            if hcp >= 18:
                for side in (Suit.SPADES, Suit.DIAMONDS, Suit.CLUBS):
                    if e.suit_hcp.get(side, 0) >= 3 and e.suit_lengths.get(side, 0) >= 2:
                        return bid(3, side, alert=True,
                                   why=f"Kokish: real hearts (18-19) with "
                                       f"{side.to_char()} feature")
            return bid(3, Suit.HEARTS,
                       why="Kokish: real hearts, minimum (16-17)")

    if (SLAM_PREC_1C and state.partner_bids
            and not (state.partner_bids[0].level == 1
                     and state.partner_bids[0].suit == Suit.DIAMONDS)
            and not state.partner_bids[0].is_pass
            and not state.partner_bids[0].is_double
            and state.last_non_pass is not None
            and (state.last_non_pass[0] == state.seat.partner()
                 or (S1C_FORCE_COMP and state.last_non_pass[0] not in (state.seat, state.seat.partner())
                     and not state.last_non_pass[1].is_redouble))
            and not _partnership_has_reached_game(state)):
        if (PREC_4M_RAISE and p_last.level == 4
                and not state.suit_bid_by_opps
                and not any(b.is_double for s_, b in state.bids
                            if s_ not in (state.seat, state.seat.partner()))
                and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and e.suit_lengths.get(p_last.suit, 0) >= 3):
            if hcp >= 18 and e.controls >= 7 and not _slam_already_explored(state):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC for {p_last.suit.to_char()}: {hcp} HCP, "
                               f"{e.controls} controls opposite a positive")
            return bid(5, p_last.suit,
                       why=f"5{p_last.suit.to_char()}: game in partner's minor")
        fb = _safe_forced_bid(state, e, system)
        if fb is not None:
            return fb
    return passb(why="Precision 1C: no clear rebid")


def _precision_2c_rebid(state, e: HandEval, p_last: Bid) -> Bid:
    hcp = e.hcp

    if p_last.level == 2 and p_last.suit == Suit.DIAMONDS:
        if e.suit_lengths[Suit.SPADES] >= 4:
            return bid(2, Suit.SPADES, why="Precision 2C-2D: 4+ spades")
        if e.suit_lengths[Suit.HEARTS] >= 4:
            return bid(2, Suit.HEARTS, why="Precision 2C-2D: 4+ hearts")
        if 13 <= hcp <= 15:
            return bid(2, Suit.NOTRUMP, why="Precision 2C-2D: max no major")
        return bid(3, Suit.CLUBS, why="Precision 2C-2D: min no major")

    if p_last.level == 2 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        major = p_last.suit
        if e.suit_lengths[major] >= 3:
            if hcp >= 14:
                return bid(4, major, why=f"Precision 2C-2{major.to_char()}: max raise")
            return bid(3, major, why=f"Precision 2C-2{major.to_char()}: simple raise")
        if hcp <= 12:
            return bid(3, Suit.CLUBS, why=f"Precision 2C-2{major.to_char()}: rebid clubs (min)")
        return bid(2, Suit.NOTRUMP, why=f"Precision 2C-2{major.to_char()}: balanced extras")

    if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
        if hcp >= 14:
            return bid(3, Suit.NOTRUMP, why="Precision 2C-2NT: accept invite")
        return bid(3, Suit.CLUBS, why="Precision 2C-2NT: decline invite")

    return passb()


def _precision_2d_rebid(state, e: HandEval, p_last: Bid, system) -> Bid:
    hcp = e.hcp
    cl = e.suit_lengths[Suit.CLUBS]
    sp = e.suit_lengths[Suit.SPADES]
    hr = e.suit_lengths[Suit.HEARTS]
    is_max = hcp >= 13

    if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
        if is_max and cl >= 4:
            return bid(4, Suit.CLUBS, alert=True,
                       why=f"2D-2NT-4C: max {hcp} HCP, {cl} clubs side")
        if not is_max and cl >= 4:
            return bid(3, Suit.CLUBS, alert=True,
                       why=f"2D-2NT-3C: min {hcp} HCP, {cl} clubs side")
        if is_max:
            return bid(3, Suit.NOTRUMP, alert=True,
                       why=f"2D-2NT-3NT: max {hcp} HCP, no long side")
        return bid(3, Suit.DIAMONDS, alert=True,
                   why=f"2D-2NT-3D: min {hcp} HCP, no long side")

    if p_last.level == 3 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        major = p_last.suit
        if is_max and e.suit_lengths[major] >= 3:
            return bid(4, major,
                       why=f"Accept invite: max + {e.suit_lengths[major]} "
                           f"{major.to_char()}")
        return passb(why=f"Decline invite: min, {e.suit_lengths[major]} "
                         f"{major.to_char()}")

    if p_last.level == 2 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        return passb(why="Partner signed off in major fit")

    if p_last.level == 4 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        return passb(why="Partner placed the contract at game")

    return passb()


def _opener_rebid(state, e: HandEval, system: str) -> Bid:
    op = state.opening_bid

    if (op is not None and op.level == 1 and len(state.my_bids) == 1
            and len(state.partner_bids) == 1
            and state.partner_bids[0].level == 1
            and state.partner_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
            and state.partner_bids[0].suit != op.suit
            and state.last_non_pass is not None
            and state.last_non_pass[0] not in (state.seat, state.seat.partner())
            and not state.last_non_pass[1].is_double):
        M = state.partner_bids[0].suit
        sup = e.suit_lengths.get(M, 0)
        ov = state.last_non_pass[1]
        if (SUPPORT_X_FIRST and sup == 3 and system.has("comp.support_double")
                and _strong_club(system)
                and op.suit in (Suit.CLUBS, Suit.DIAMONDS) and e.hcp >= 10
                and ov.level <= 2 and ov.suit is not None and ov.suit != op.suit):
            return double(why=f"Support double — exactly 3-card {M.to_char()}")
        if sup >= 3:
            lvl = _cheapest_level_over_auction(state, M)
            if sup >= 4 and e.hcp >= 15:
                lvl += 1
            if lvl <= 3:
                cand = bid(lvl, M, why=f"{lvl}{M.to_char()}: {sup}-card support "
                                       f"for partner over the overcall")
                if _is_legal_bid(cand, state):
                    return cand

    if (op is not None and op.level == 1 and op.suit != Suit.NOTRUMP
            and state.opp_overcalled and len(state.my_bids) == 1
            and len(state.partner_bids) == 1
            and state.last_non_pass is not None
            and state.last_non_pass[0] == state.seat.partner()
            and not _partner_is_passed_hand(state)):
        pl = state.partner_bids[0]
        if pl.level == 2 and pl.suit == Suit.NOTRUMP:
            if e.hcp >= 14 and (e.is_balanced or e.is_semi_balanced):
                return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} opposite "
                                                f"partner's natural 2NT")
            for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
                if (x != op.suit and x not in state.suit_bid_by_opps
                        and e.suit_lengths.get(x, 0) >= 5):
                    return bid(3, x, why=f"3{x.to_char()}: second 5-card suit "
                                         f"over partner's 2NT")
            if e.suit_lengths.get(op.suit, 0) >= 6:
                return bid(3, op.suit, why=f"3{op.suit.to_char()}: 6-card suit")
            if e.hcp >= 14:
                return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP")
            return passb(why="Minimum: pass partner's natural 2NT")
        if (pl.suit not in (None, Suit.NOTRUMP, op.suit) and pl.level == 3
                and op.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(op.suit, 0) >= 6 and e.hcp >= 16):
            cand = bid(4, op.suit, why=f"4{op.suit.to_char()}: {e.hcp} HCP, "
                                       f"6-card suit, partner forcing")
            if _is_legal_bid(cand, state):
                return cand

    if (op is not None and op.suit != Suit.NOTRUMP and op.level == 1
            and len(state.my_bids) == 2
            and state.my_bids[1].level == 1
            and state.my_bids[1].suit == Suit.NOTRUMP
            and state.partner_bids
            and state.partner_bids[-1].level == 2
            and state.partner_bids[-1].suit == Suit.NOTRUMP
            and state.last_non_pass is not None
            and state.last_non_pass[0] == state.seat.partner()):
        five = any(n >= 5 for n in e.suit_lengths.values())
        lo = 13 if NT_REBID_ACCEPT and not _strong_club(system) else 14
        if e.hcp >= lo or (e.hcp == 13 and five):
            return bid(3, Suit.NOTRUMP, why=f"Accept 2NT invite ({e.hcp} HCP, "
                                            f"top of 12-14)")
        return passb(why=f"Decline 2NT invite ({e.hcp} HCP)")

    if (op is not None and op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.my_bids) == 1
            and len(state.partner_bids) == 1
            and state.partner_bids[0].level == 2
            and state.partner_bids[0].suit == Suit.NOTRUMP):
        nonpass = [(s, b) for s, b in state.bids if not b.is_pass]
        idx = next((i for i, (s, b) in enumerate(nonpass)
                    if s == state.seat.partner()), None)
        if (idx is not None and idx >= 2
                and nonpass[idx - 1][0] not in (state.seat, state.seat.partner())
                and nonpass[idx - 1][1].level == 2
                and nonpass[idx - 1][1].suit not in (None, Suit.NOTRUMP)):
            cand = bid(3, Suit.CLUBS, alert=True,
                       why="Lebensohl: complete partner's 2NT relay with 3C")
            if _is_legal_bid(cand, state):
                return cand

    if (op is not None and op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1):
        pl = state.partner_bids[0]
        theirs = [b for b in state.rho_bids + state.lho_bids
                  if not (b.is_pass or b.is_double or b.is_redouble)]
        if (theirs and theirs[0].level == 2 and theirs[0].suit == pl.suit
                and pl.level == 3 and pl.suit not in (None, Suit.NOTRUMP)):
            x = pl.suit
            for m in (Suit.HEARTS, Suit.SPADES):
                if m != x and e.suit_lengths[m] >= 4:
                    cand = bid(3, m, why=f"Answer the Stayman cue-bid: 4 "
                                         f"{m.to_char()}")
                    if not _is_legal_bid(cand, state):
                        cand = bid(4, m, why=f"Answer the Stayman cue-bid: 4 "
                                             f"{m.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand
            cand = bid(3, Suit.NOTRUMP,
                       why=f"Answer the Stayman cue-bid: no major"
                           f"{', ' + x.to_char() + ' stopped' if _has_stopper(e, x) else ''}")
            if _is_legal_bid(cand, state):
                return cand

    if (RAISE_1C1M and getattr(system, "strong_open_call", "2C") == "1C"
            and op is not None and op.level == 1 and op.suit == Suit.CLUBS
            and len(state.my_bids) == 2 and len(state.partner_bids) == 2
            and state.partner_bids[0].level == 1
            and state.partner_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids[1].level == 2
            and state.my_bids[1].suit == state.partner_bids[0].suit
            and not any(not b.is_pass for b in
                        list(state.lho_bids) + list(state.rho_bids))):
        m = state.partner_bids[0].suit
        pl = state.partner_bids[1]
        slam = e.hcp >= 19 or (e.hcp >= 17 and e.controls >= 6)
        if P1C_RAISE_SLAM:
            slam = e.hcp >= 21
            if pl.level == 3 and pl.suit == Suit.NOTRUMP and e.is_balanced and not slam:
                return passb(why=f"Precision 1C-1x-2{m.to_char()}-3NT: balanced, pass")
        if not (pl.is_double or pl.is_redouble or pl.is_pass) and not (
                pl.level == 4 and pl.suit == Suit.NOTRUMP) and pl.level <= 4:
            if pl.level == 4 and pl.suit == m:
                if e.hcp >= 21 and not _slam_already_explored(state):
                    return bid(4, Suit.NOTRUMP, alert=True,
                               why=f"RKC for {m.to_char()}: {e.hcp} HCP opposite "
                                   f"partner's game bid")
                return passb(why=f"Precision 1C-1{m.to_char()}-2{m.to_char()}-"
                                 f"4{m.to_char()}: partner's minimum")
            if slam and not _slam_already_explored(state):
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC for {m.to_char()}: trumps agreed, {e.hcp} HCP, "
                               f"{e.controls} controls")
            cand = bid(4, m, why=f"Precision 1C-1{m.to_char()}-2{m.to_char()}: game")
            if _is_legal_bid(cand, state):
                return cand

    pb = list(state.partner_bids)
    opps_acted = any(not b.is_pass for b in
                     (list(state.lho_bids) + list(state.rho_bids)))
    raised_it = (len(state.my_bids) >= 2 and pb
                 and state.my_bids[-1].level == 2
                 and state.my_bids[-1].suit == pb[-1].suit)
    if (len(pb) >= 2 and (e.hcp >= 16 or (raised_it and e.hcp >= 14))
            and not opps_acted
            and pb[-1].suit in (Suit.HEARTS, Suit.SPADES)
            and pb[-1].level == 3
            and any(x.suit == pb[-1].suit and x.level == 1 for x in pb[:-1])
            and e.suit_lengths.get(pb[-1].suit, 0) >= 2):
        return bid(4, pb[-1].suit,
                   why=f"Accept invitational jump: 4{pb[-1].suit.to_char()} "
                       f"({e.hcp} HCP + {e.suit_lengths[pb[-1].suit]} support)")

    if not state.partner_bids:
        already_doubled = any(b.is_double for b in state.my_bids)
        if already_doubled:
            return passb(why="Partner couldn't act after my X — "
                             "don't escalate")

        is_precision_1c = (
            getattr(system, "strong_open_call", "2C") == "1C"
            and op is not None and op.level == 1
            and op.suit == Suit.CLUBS)
        opps_acted = any(
            not b.is_pass for b in (list(state.lho_bids)
                                    + list(state.rho_bids)))
        opps_suit = None
        for b in reversed(list(state.lho_bids)
                          + list(state.rho_bids)):
            if (b.suit is not None and b.suit != Suit.NOTRUMP
                    and not b.is_pass):
                opps_suit = b.suit
                break
        if (is_precision_1c and opps_acted
                and len(state.my_bids) == 1):
            hcp = e.hcp
            last_lvl = state.last_level or 1
            last_suit = state.last_suit_bid
            if (last_suit is None
                    or _BID_RANK[Suit.NOTRUMP] > _BID_RANK[last_suit]):
                nt_lvl = last_lvl
            else:
                nt_lvl = last_lvl + 1
            if P1C_BOTH_OPPS:
                both_acted = (any(not b_.is_pass for b_ in state.lho_bids)
                              and any(not b_.is_pass for b_ in state.rho_bids))
                long_red = any(e.suit_lengths[x] >= 5 for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS))
                clubs_lvl = (last_lvl if last_suit is None or _BID_RANK[Suit.CLUBS] > _BID_RANK[last_suit]
                             else last_lvl + 1)
                if (e.suit_lengths[Suit.CLUBS] >= 5 and not long_red
                        and clubs_lvl <= (2 if both_acted else 3)):
                    cand = bid(clubs_lvl, Suit.CLUBS, why=f"Precision 1C-(opps)-P: natural "
                                                          f"{e.suit_lengths[Suit.CLUBS]}-card clubs ({hcp} HCP)")
                    if _is_legal_bid(cand, state):
                        return cand
                if both_acted and hcp <= 19 and not long_red:
                    return passb(why=f"Precision 1C-(opps)-P: both opponents bid, {hcp} HCP — pass")
            if e.is_balanced:
                has_stopper = (opps_suit is None
                               or _has_stopper(e, opps_suit))
                if has_stopper:
                    if 16 <= hcp <= 19 and nt_lvl <= 2:
                        return bid(nt_lvl, Suit.NOTRUMP,
                                   why=f"Precision 1C-(opps)-P: "
                                       f"16-19 balanced, "
                                       f"{opps_suit.to_char() if opps_suit else 'no'} "
                                       f"stopper")
                    if 20 <= hcp <= 21 and nt_lvl <= 3:
                        return bid(max(nt_lvl, 2), Suit.NOTRUMP,
                                   why=f"Precision 1C-(opps)-P: "
                                       f"20-21 balanced")
                    if hcp >= 22 and nt_lvl <= 3:
                        return bid(3, Suit.NOTRUMP,
                                   why=f"Precision 1C-(opps)-P: "
                                       f"22+ balanced")
            for major in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths.get(major, 0) >= 5:
                    if (last_suit is None
                            or _BID_RANK[major] > _BID_RANK[last_suit]):
                        lvl = last_lvl
                    else:
                        lvl = last_lvl + 1
                    if 1 <= lvl <= 4:
                        return bid(lvl, major,
                                   why=f"Precision 1C-(opps)-P: 5+ "
                                       f"{major.to_char()} ({hcp} HCP)")
            if e.suit_lengths.get(Suit.DIAMONDS, 0) >= 5:
                if (last_suit is None
                        or _BID_RANK[Suit.DIAMONDS] > _BID_RANK[last_suit]):
                    lvl = last_lvl
                else:
                    lvl = last_lvl + 1
                if 2 <= lvl <= 4:
                    return bid(lvl, Suit.DIAMONDS,
                               why=f"Precision 1C-(opps)-P: 5+ ♦ "
                                   f"({hcp} HCP)")
            if (opps_suit is not None
                    and e.suit_lengths.get(opps_suit, 0) <= 2
                    and hcp >= 16):
                return double(
                    why=f"Precision 1C-(opps)-P: takeout X — short "
                        f"in opps' {opps_suit.to_char()}, "
                        f"strong ({hcp} HCP)")
        any_opp_bid = state.rho_bids or state.lho_bids
        if any_opp_bid:
            opp_suit = None
            for s_, b in reversed(state.bids):
                if (s_ not in (state.seat, state.seat.partner())
                        and not b.is_pass and not b.is_double
                        and not b.is_redouble and b.suit is not None
                        and b.suit != Suit.NOTRUMP
                        and b.suit not in state.suit_bid_by_me):
                    opp_suit = b.suit
                    break
            seq_ = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
            if (REOPEN_SIDE4 and opp_suit is not None and op.suit not in (None, Suit.NOTRUMP)
                    and len(seq_) == 2 and seq_[0][0] == state.seat
                    and seq_[1][0] not in (state.seat, state.seat.partner())
                    and not (seq_[1][1].is_double or seq_[1][1].is_redouble)
                    and seq_[1][1].suit == opp_suit and seq_[1][1].level <= 2
                    and e.suit_lengths.get(op.suit, 0) == 6):
                side = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                        if x not in (op.suit, opp_suit) and e.suit_lengths[x] >= 4]
                for x in sorted(side, key=lambda x: -e.suit_lengths[x]):
                    cand = bid(2, x, why=f"2{x.to_char()}: reopening with a six-card "
                                         f"{op.suit.to_char()} and four {x.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand
            if (opp_suit is not None and op.suit not in (None, Suit.NOTRUMP)
                    and e.suit_lengths.get(op.suit, 0) >= 6):
                last_lvl = state.last_level or 1
                lvl = (last_lvl if _BID_RANK[op.suit] > _BID_RANK[opp_suit]
                       else last_lvl + 1)
                if e.hcp >= 15 and lvl < 4:
                    lvl += 1
                cand = bid(lvl, op.suit,
                           why=f"{lvl}{op.suit.to_char()}: rebid "
                               f"{e.suit_lengths[op.suit]}-card suit, not X")
                once = sum(1 for b in state.my_bids if b.suit == op.suit) == 1
                long_ = e.suit_lengths.get(op.suit, 0)
                short_theirs = e.suit_lengths.get(opp_suit, 0) <= 1
                if once:
                    ok = (lvl <= 2 or (lvl == 3 and (e.hcp >= 15 or long_ >= 7))
                          or (lvl == 4 and (e.hcp >= 15 or long_ >= 7)))
                    if PREEMPT_ONCE and e.hcp <= 11 and lvl >= 3:
                        ok = False
                else:
                    ok = lvl <= 5 and long_ >= 7 and short_theirs
                if ok and _is_legal_bid(cand, state):
                    return cand
            if (opp_suit is not None and e.hcp <= 16
                    and not (NT_NO_2ND and op.suit == Suit.NOTRUMP)):
                for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
                    if (x not in (op.suit, opp_suit)
                            and e.suit_lengths.get(x, 0) >= 5):
                        lvl = _cheapest_level_over_auction(state, x)
                        if lvl <= 2 or (lvl == 3 and e.hcp >= 15):
                            cand = bid(lvl, x, why=f"{lvl}{x.to_char()}: show "
                                                   f"5-card second suit")
                            if _is_legal_bid(cand, state):
                                return cand
            opp_calls_ = [b for s_, b in state.bids
                          if s_ not in (state.seat, state.seat.partner())
                          and not b.is_pass and not b.is_double and not b.is_redouble]
            their_raise3 = (opp_suit is not None and len(opp_calls_) >= 2
                            and opp_calls_[-1].level == 3 and opp_calls_[-1].suit == opp_suit
                            and opp_calls_[-1] is state.bids[-1][1]
                            and sum(b.suit == opp_suit for b in opp_calls_) >= 2)
            if (opp_suit is not None
                    and e.suit_lengths.get(opp_suit, 0) <= (1 if REOPEN_SHORT else 2)
                    and e.hcp >= (16 if REOPEN_RAISE3 and their_raise3 else 13)
                    and (state.last_level or 1) <= 3):
                return double(why=f"Reopening X: 13+ HCP, short in "
                                  f"opps' {opp_suit.to_char()}")
            if (e.hcp >= 14
                    and op.suit is not None
                    and op.suit != Suit.NOTRUMP):
                best_suit, best_len = None, 0
                for s in (Suit.CLUBS, Suit.DIAMONDS,
                          Suit.HEARTS, Suit.SPADES):
                    if s == op.suit:
                        continue
                    n_in_s = e.suit_lengths.get(s, 0)
                    if n_in_s > best_len:
                        best_len, best_suit = n_in_s, s
                if best_suit is not None and best_len >= 6:
                    lvl = 2 if (opp_suit is None
                                or _BID_RANK[best_suit] > _BID_RANK[opp_suit]
                                ) else 3
                    if lvl <= 3:
                        return bid(lvl, best_suit,
                                   why=f"{lvl}{best_suit.to_char()}: "
                                       f"reopen with 6+ side suit "
                                       f"({e.hcp} HCP)")
        return passb()

    p_last = state.partner_bids[-1]

    sl = _stayman_3s_slam_try(state, e, op, p_last)
    if sl is not None:
        return sl
    jc = _jacoby_3m_cont(state, e, op, p_last, system)
    if jc is not None:
        return jc

    if getattr(system, "strong_open_call", "2C") == "1C":
        if op.level == 1 and op.suit == Suit.CLUBS:
            return _precision_1c_rebid(state, e, p_last, system)
        if op.level == 2 and op.suit == Suit.CLUBS:
            return _precision_2c_rebid(state, e, p_last)
        if (op.level == 2 and op.suit == Suit.DIAMONDS
                and any(k.startswith("open.2d.three_suiter")
                        for k in system.raw_rules)):
            return _precision_2d_rebid(state, e, p_last, system)

    if op.level == 1 and op.suit == Suit.NOTRUMP and p_last.level == 2 and p_last.suit == Suit.CLUBS:
        if e.suit_lengths[Suit.HEARTS] == 4 and e.suit_lengths[Suit.SPADES] == 4:
            if system.has("nt.stayman_2nt_with_both_majors"):
                return bid(2, Suit.NOTRUMP, alert=True, why="Stayman: both majors (2NT)")
            return bid(2, Suit.HEARTS, why="Stayman: 4 hearts (and 4 spades available)")
        if e.suit_lengths[Suit.HEARTS] == 4:
            return bid(2, Suit.HEARTS, why="Stayman: 4 hearts")
        if e.suit_lengths[Suit.SPADES] == 4:
            return bid(2, Suit.SPADES, why="Stayman: 4 spades")
        opp_bid = any(not b_.is_pass for s_, b_ in state.bids
                      if s_ not in (state.seat, state.seat.partner()))
        if STAYMAN_5M and _strong_club(system) and not opp_bid:
            for M in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths[M] == 5:
                    return bid(3, M, why=f"Stayman: five-card {M.to_char()} (3{M.to_char()})")
        return bid(2, Suit.DIAMONDS, alert=True, why="Stayman: no 4cM")

    if (op.level == 1 and op.suit == Suit.NOTRUMP and not _nt_transfers(system)
            and len(state.my_bids) == 1 and len(state.partner_bids) == 1
            and not p_last.is_double and p_last.suit is not None):
        if p_last.level == 2 and p_last.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
            return passb(why=f"Pass 1NT-2{p_last.suit.to_char()}: weak takeout")
        if p_last.level == 3 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
            if e.suit_lengths[p_last.suit] >= 3:
                return bid(4, p_last.suit, why=f"4{p_last.suit.to_char()}: three-card support")
            return bid(3, Suit.NOTRUMP, why="3NT: no three-card support")
        if p_last.level == 3 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS):
            m = p_last.suit
            if e.hcp >= system.one_nt_max_hcp - 1 and (e.has_ace[m] or e.has_king[m] or e.has_queen[m]):
                return bid(3, Suit.NOTRUMP, why=f"3NT: maximum with a {m.to_char()} honour")
            return passb(why=f"Pass 3{m.to_char()}: invitation declined")

    if (op.level == 1 and op.suit == Suit.NOTRUMP and p_last.level == 2
            and p_last.suit in _S2_MAJORS and len(state.my_bids) == 1
            and system.has("comp.1nt_landy_cue_is_stopper")
            and any(_is_call(b, 2, Suit.CLUBS) for s_, b in state.bids
                    if s_ not in (state.seat, state.seat.partner()))):
        if state.rho_bids and not state.rho_bids[-1].is_pass:
            return passb(why=f"Pass: partner's 2{p_last.suit.to_char()} over Landy shows a stopper")
        if e.hcp >= system.one_nt_max_hcp:
            return bid(3, Suit.NOTRUMP, why="3NT: maximum, partner stops their major")
        return bid(2, Suit.NOTRUMP, why="2NT: partner's 2M over Landy shows a stopper")

    if (NT1_JUMPS and op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.partner_bids) == 1 and not state.opp_overcalled
            and not getattr(state, "_nt_after_1c", False)):
        if (p_last.level == 2 and p_last.suit == Suit.SPADES
                and system.has("nt.minor_transfer_2s_for_minors")):
            return bid(3, Suit.CLUBS, alert=True, why="3C: completing the 2S minor relay")
        if (p_last.level == 3 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and system.has("nt.3minor_invitational")):
            if all(_has_stopper(e, x) for x in (Suit.CLUBS, Suit.DIAMONDS,
                                                 Suit.HEARTS, Suit.SPADES)
                   if x != p_last.suit):
                return bid(3, Suit.NOTRUMP, why=f"3NT: accepting the 3{p_last.suit.to_char()} "
                                                f"invitation, other suits stopped")
            return passb(why=f"Pass 1NT-3{p_last.suit.to_char()}: invitational, a suit unstopped")
        if (p_last.level == 3 and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and system.has("nt.3major_three_suiter")):
            M = p_last.suit
            OM = Suit.SPADES if M == Suit.HEARTS else Suit.HEARTS
            if e.suit_lengths[OM] >= 4:
                return bid(4, OM, why=f"4{OM.to_char()}: four-card fit with the three-suiter")
            if _has_stopper(e, M):
                return bid(3, Suit.NOTRUMP, why=f"3NT: {M.to_char()} stopped opposite the three-suiter")
            m = (Suit.CLUBS if e.suit_lengths[Suit.CLUBS] >= e.suit_lengths[Suit.DIAMONDS]
                 else Suit.DIAMONDS)
            return bid(5, m, why=f"5{m.to_char()}: no {M.to_char()} stopper opposite the three-suiter")

    xfer_first = (sum(1 for b_ in state.my_bids if not b_.is_pass) == 1
                  and sum(1 for b_ in state.partner_bids if not b_.is_pass) == 1)
    if (TRANSFER_ONCE and xfer_first and op.level == 1 and op.suit == Suit.NOTRUMP
            and p_last.level == 2 and p_last.suit in (Suit.DIAMONDS, Suit.HEARTS)
            and state.bids and not state.bids[-1][1].is_pass
            and not state.bids[-1][1].is_double and not state.bids[-1][1].is_redouble):
        M = Suit.HEARTS if p_last.suit == Suit.DIAMONDS else Suit.SPADES
        if e.suit_lengths[M] >= 4:
            lv = _cheapest_level_over_auction(state, M)
            if lv <= 3:
                return bid(lv, M, why=f"Transfer over their bid: four {M.to_char()}")
        return passb(why="Transfer over their bid: pass without four")
    if (XFER_PASSED and xfer_first and op.level == 1
            and sum(1 for s_, _ in state.bids if s_ == state.seat) >= 2
            and op.suit == Suit.NOTRUMP and p_last.level == 2
            and p_last.suit in (Suit.DIAMONDS, Suit.HEARTS)):
        M = Suit.HEARTS if p_last.suit == Suit.DIAMONDS else Suit.SPADES
        lv = _cheapest_level_over_auction(state, M)
        if e.suit_lengths[M] >= 4 and lv <= 3:
            return bid(lv, M, why=f"Transfer, passed over their bid: compete with four {M.to_char()}")
        return passb(why="Transfer, passed over their bid: pass")
    mine_nb = [b_ for b_ in state.my_bids if not b_.is_pass]
    if (TRANSFER_ONCE and op.level == 1 and op.suit == Suit.NOTRUMP and len(mine_nb) == 2
            and sum(1 for b_ in state.partner_bids if not b_.is_pass) == 1
            and p_last.level == 2 and p_last.suit in (Suit.DIAMONDS, Suit.HEARTS)
            and mine_nb[1].suit == (Suit.HEARTS if p_last.suit == Suit.DIAMONDS else Suit.SPADES)):
        M = mine_nb[1].suit
        if e.suit_lengths[M] >= 4:
            lv = _cheapest_level_over_auction(state, M)
            if lv <= 3 and _is_legal_bid(bid(lv, M), state):
                return bid(lv, M, why=f"Compete in partner's {M.to_char()}: four trumps")
        return passb(why="Transfer completed: pass")
    if (op.level == 1 and op.suit == Suit.NOTRUMP and p_last.level == 2
            and (xfer_first or not TRANSFER_ONCE)):
        sup_ok = not getattr(state, "_nt_after_1c", False)
        if p_last.suit == Suit.DIAMONDS:
            if sup_ok and e.hcp == 17 and e.suit_lengths[Suit.HEARTS] >= 4:
                return bid(3, Suit.HEARTS, alert=True, why="Super-accept (max + 4 hearts)")
            return bid(2, Suit.HEARTS, why="Accept transfer to hearts")
        if p_last.suit == Suit.HEARTS:
            if sup_ok and e.hcp == 17 and e.suit_lengths[Suit.SPADES] >= 4:
                return bid(3, Suit.SPADES, alert=True, why="Super-accept (max + 4 spades)")
            return bid(2, Suit.SPADES, why="Accept transfer to spades")

    if op.level == 2 and op.suit == Suit.NOTRUMP and p_last.level == 3:
        if p_last.suit == Suit.CLUBS:
            has_4S = e.suit_lengths.get(Suit.SPADES, 0) >= 4
            has_4H = e.suit_lengths.get(Suit.HEARTS, 0) >= 4
            if has_4S and has_4H:
                return bid(3, Suit.SPADES, alert=True,
                           why="2NT-Stayman: 4 spades (and 4 hearts)")
            if has_4S:
                return bid(3, Suit.SPADES, alert=True,
                           why="2NT-Stayman: 4 spades")
            if has_4H:
                return bid(3, Suit.HEARTS, alert=True,
                           why="2NT-Stayman: 4 hearts")
            return bid(3, Suit.DIAMONDS, alert=True,
                       why="2NT-Stayman: no 4-card major")
        if not _nt_transfers(system, "2NT"):
            if p_last.suit in (Suit.HEARTS, Suit.SPADES) and len(state.partner_bids) == 1:
                if e.suit_lengths[p_last.suit] >= 3:
                    return bid(4, p_last.suit, why=f"4{p_last.suit.to_char()}: three-card support")
                return bid(3, Suit.NOTRUMP, why="3NT: no three-card support")
        nt_max = getattr(system, "two_nt_max_hcp", 21)
        is_max = e.hcp >= nt_max
        if p_last.suit == Suit.DIAMONDS:
            if (is_max
                    and e.suit_lengths.get(Suit.HEARTS, 0) >= 4):
                return bid(4, Suit.HEARTS,
                           why=f"Super-accept transfer: 4+ hearts "
                               f"+ max 2NT ({e.hcp})")
            return bid(3, Suit.HEARTS,
                       why="Accept Jacoby transfer to hearts (over 2NT)")
        if p_last.suit == Suit.HEARTS:
            if (is_max
                    and e.suit_lengths.get(Suit.SPADES, 0) >= 4):
                return bid(4, Suit.SPADES,
                           why=f"Super-accept transfer: 4+ spades "
                               f"+ max 2NT ({e.hcp})")
            return bid(3, Suit.SPADES,
                       why="Accept Jacoby transfer to spades (over 2NT)")
        if (NT2_MINORS and p_last.suit == Suit.SPADES and len(state.partner_bids) == 1
                and system.has("nt2.transfers.3s_for_minors")):
            m = (Suit.CLUBS if e.suit_lengths[Suit.CLUBS] >= e.suit_lengths[Suit.DIAMONDS]
                 else Suit.DIAMONDS)
            return bid(4, m, why=f"4{m.to_char()}: my better minor over 2NT-3S (minors)")

    if (op.suit == Suit.NOTRUMP and op.level in (1, 2)
            and len(state.partner_bids) == 1 and p_last.level == 4
            and p_last.suit in (Suit.DIAMONDS, Suit.HEARTS)
            and sum(1 for _s, b in state.bids
                    if not (b.is_pass or b.is_double)) == 2
            and (system.has("nt.texas")
                 or system.has("nt.south_african_texas"))):
        major = Suit.HEARTS if p_last.suit == Suit.DIAMONDS else Suit.SPADES
        return bid(4, major, why=f"Complete Texas transfer to {major.to_char()}")

    if (op.suit == Suit.NOTRUMP and op.level == 1
            and len(state.partner_bids) == 1 and len(state.my_bids) == 1
            and p_last.level == 2 and p_last.suit == Suit.SPADES
            and not state.opp_overcalled
            and system.has("nt.minor_transfer_2s_for_clubs")):
        return bid(3, Suit.CLUBS, alert=True,
                   why="Complete the transfer to clubs")
    if (op.suit == Suit.NOTRUMP and op.level == 1
            and len(state.partner_bids) == 1 and len(state.my_bids) == 1
            and not state.opp_overcalled and p_last.suit is not None):
        if (p_last.level == 3 and p_last.suit == Suit.CLUBS
                and system.has("nt.minor_transfer_3c_for_diamonds")):
            return bid(3, Suit.DIAMONDS, alert=True, why="Complete the transfer to diamonds")
        if (p_last.level == 4 and p_last.suit == Suit.DIAMONDS
                and system.has("nt.4d_both_majors")):
            M = (Suit.SPADES if (e.suit_lengths[Suit.SPADES], e.suit_hcp[Suit.SPADES])
                 > (e.suit_lengths[Suit.HEARTS], e.suit_hcp[Suit.HEARTS]) else Suit.HEARTS)
            return bid(4, M, why=f"4{M.to_char()}: partner's 4D shows both majors")
    if (op.suit == Suit.NOTRUMP and op.level == 1 and len(state.my_bids) == 2
            and _is_call(state.my_bids[1], 2, Suit.NOTRUMP)
            and len(state.partner_bids) == 2 and _is_call(state.partner_bids[0], 2, Suit.CLUBS)
            and p_last.suit in (Suit.HEARTS, Suit.SPADES) and p_last.level == 3
            and system.has("nt.stayman_2nt_with_both_majors")):
        if e.hcp >= system.one_nt_max_hcp - 1:
            return bid(4, p_last.suit, why=f"4{p_last.suit.to_char()}: accept the invitation")
        return passb(why=f"Pass 3{p_last.suit.to_char()}: minimum")

    my_real = [b_ for b_ in state.my_bids if not b_.is_pass]
    if (SMOLEN_2D and op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.partner_bids) >= 2
            and _is_call(state.partner_bids[0], 2, Suit.CLUBS)
            and len(my_real) >= 2 and my_real[1].level == 2
            and my_real[1].suit in (Suit.HEARTS, Suit.SPADES)
            and p_last.level == 3 and p_last.suit == my_real[1].suit
            and not state.opp_overcalled):
        M = p_last.suit
        if e.hcp >= system.one_nt_max_hcp - 1:
            return bid(4, M, why=f"4{M.to_char()}: accept the Stayman invitation")
        return passb(why=f"Pass 3{M.to_char()}: minimum after Stayman")
    if op.level == 1 and op.suit == Suit.NOTRUMP:
        if (len(state.partner_bids) >= 2
                and not (SMOLEN_2D and len(my_real) >= 2
                         and not _is_call(my_real[1], 2, Suit.DIAMONDS))
                and state.partner_bids[0].level == 2
                and state.partner_bids[0].suit == Suit.CLUBS
                and p_last.level == 3
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)):
            shown_major = p_last.suit
            other_major = Suit.SPADES if shown_major == Suit.HEARTS else Suit.HEARTS
            if e.suit_lengths[other_major] >= 3:
                nt_max = (getattr(system, "one_nt_max_hcp", 17)
                          if system is not None else 17)
                if e.hcp >= nt_max - 1:
                    if other_major == Suit.SPADES:
                        return bid(3, Suit.SPADES, alert=True,
                                   why=f"3S preference (Smolen, max NT "
                                       f"{e.hcp} HCP, 3+ S fit) — slam "
                                       f"exploration room")
                return bid(4, other_major,
                           why=f"Smolen accept: 3+ {other_major.to_char()}")
            return bid(3, Suit.NOTRUMP, why="Smolen no fit")

    if (op.level == 1 and op.suit == Suit.NOTRUMP
            and len(state.my_bids) == 2 and len(state.partner_bids) == 2
            and state.partner_bids[0].level == 2
            and state.partner_bids[0].suit in (Suit.DIAMONDS, Suit.HEARTS)
            and not state.opp_overcalled):
        M = Suit.HEARTS if state.partner_bids[0].suit == Suit.DIAMONDS else Suit.SPADES
        if state.my_bids[1].suit == M and state.my_bids[1].level == 2:
            nt_max = getattr(system, "one_nt_max_hcp", 17)
            five = any(n >= 5 for n in e.suit_lengths.values())
            mx = e.hcp >= nt_max - 1 or (e.hcp >= nt_max - 2 and five)
            tr = e.suit_lengths.get(M, 0)
            if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
                if mx:
                    return bid(4 if tr >= 3 else 3, M if tr >= 3 else Suit.NOTRUMP,
                               why=f"Accept transfer invite ({e.hcp} HCP, "
                                   f"{tr} {M.to_char()})")
                if tr >= 3:
                    return bid(3, M, why=f"Decline invite in the {tr}-card fit")
                return passb(why=f"Decline transfer invite ({e.hcp} HCP)")
            if p_last.level == 3 and p_last.suit == M:
                if mx or (e.hcp >= nt_max - 2 and tr >= 3):
                    return bid(4, M, why=f"Accept 6-card invite ({e.hcp} HCP)")
                return passb(why=f"Decline invite ({e.hcp} HCP)")
            if p_last.level == 3 and p_last.suit == Suit.NOTRUMP:
                if tr >= 3:
                    return bid(4, M, why=f"Choice of games: {tr} {M.to_char()}")
                return passb(why="Choice of games: 3NT")
            if (p_last.level == 3 and p_last.suit is not None
                    and p_last.suit not in (M, Suit.NOTRUMP)):
                if tr >= 3:
                    return bid(4, M, why=f"Transfer then a new suit (forcing): "
                                         f"{tr} {M.to_char()}")
                return bid(3, Suit.NOTRUMP,
                           why="Transfer then a new suit (forcing): 3NT")

    if op.level == 2 and not _strong_two(op, system) and (op.suit in (Suit.HEARTS, Suit.SPADES)
                          or (op.suit == Suit.DIAMONDS and system.weak_two_diamonds
                              and system.strong_open_call != "1C")) \
            and p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
        return _weak_two_2nt_rebid(state, e, op, system)

    if op.level == 1 and op.suit != Suit.NOTRUMP:
        return _opener_suit_rebid(state, e, op, p_last, system)

    if op.level == 2 and op.suit == Suit.CLUBS:
        if (STRONG_2C_LATER_FIT and len(state.my_bids) >= 2
                and p_last.level == 3 and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(p_last.suit, 0) >= 4
                and sum(1 for b in state.partner_bids if b.suit == p_last.suit) == 1
                and not any(not b.is_pass for s_, b in state.bids
                            if s_ not in (state.seat, state.seat.partner()))):
            M = p_last.suit
            for x in (Suit.CLUBS, Suit.DIAMONDS):
                if e.has_ace.get(x, False) or e.suit_lengths.get(x, 0) == 0:
                    cand = bid(4, x, alert=True,
                               why=f"4{x.to_char()}: cue-bid, {M.to_char()} fit (4+) after 2C")
                    if _is_legal_bid(cand, state):
                        return cand
            cand = bid(4, M, why=f"4{M.to_char()}: 4+ support for partner's 3{M.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
        if (p_last.level == 2
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(p_last.suit, 0) >= 4):
            return bid(3, p_last.suit,
                       why=f"3{p_last.suit.to_char()}: 4+ support for "
                           f"partner's positive 2{p_last.suit.to_char()} "
                           f"response (slam zone after 2C)")
        if (KOKISH_21 and KOKISH_21C and getattr(system, "name", "") == "TwoOverOne"
                and p_last.level == 2 and p_last.suit == Suit.DIAMONDS):
            Lh, Ls = e.suit_lengths[Suit.HEARTS], e.suit_lengths[Suit.SPADES]
            flat4441 = sorted(e.suit_lengths.values()) == [1, 4, 4, 4]
            if (((e.is_balanced and Ls < 5) or flat4441) and 24 <= e.hcp <= 25) or (Lh >= 5 and Lh > Ls):
                return bid(2, Suit.HEARTS, alert=True,
                           why="Kokish 2H: hearts or a balanced 24+ (2C-2D-2H)")
        L = e.suit_lengths
        mn = Suit.DIAMONDS if L[Suit.DIAMONDS] >= L[Suit.CLUBS] else Suit.CLUBS
        if (p_last.level == 2 and p_last.suit == Suit.DIAMONDS and L[mn] >= 6
                and L[mn] > max(L[Suit.SPADES], L[Suit.HEARTS])):
            return bid(3, mn, why=f"Natural rebid 3{mn.to_char()} ({L[mn]} {mn.to_char()})")
        if e.suit_lengths[Suit.SPADES] >= 5:
            return bid(2, Suit.SPADES, why="Natural rebid 2S (5+ spades)")
        if e.suit_lengths[Suit.HEARTS] >= 5:
            return bid(2, Suit.HEARTS, why="Natural rebid 2H (5+ hearts)")
        if (p_last.level == 2 and p_last.suit == Suit.DIAMONDS and L[mn] >= 5
                and not e.is_balanced):
            return bid(3, mn, why=f"Natural rebid 3{mn.to_char()} ({L[mn]} {mn.to_char()})")
        if e.is_balanced and 22 <= e.hcp <= 24:
            return bid(2, Suit.NOTRUMP, why="22-24 balanced rebid")
        if e.is_balanced and e.hcp >= 25:
            return bid(3, Suit.NOTRUMP, why="25+ balanced rebid")
        if S2C_REBID_MINOR:
            if (L[mn] >= 6 or (L[mn] >= 5 and not e.is_balanced)) and L[mn] > max(L[Suit.SPADES], L[Suit.HEARTS]):
                cand = bid(_cheapest_level_over_auction(state, mn), mn,
                           why=f"Natural rebid {mn.to_char()} after 2C ({L[mn]} {mn.to_char()})")
                if cand.level <= 3 and _is_legal_bid(cand, state):
                    return cand
            if (e.is_balanced or e.is_semi_balanced) and e.hcp <= 21:
                cand = bid(2, Suit.NOTRUMP, why="2NT rebid: balanced 20-21 after 2C")
                if _is_legal_bid(cand, state):
                    return cand
        return bid(3, Suit.NOTRUMP,
                   why="2C catch-all 3NT (no 5+ major, not balanced)")

    return passb()

STAYMAN_3S_CUE = os.environ.get("BIQ_STAYMAN_3S_CUE", "1") == "1"
RESP_6M_GAME = os.environ.get("BIQ_RESP_6M_GAME", "0") == "1"

NT_TOP_INV_GAME = os.environ.get("BIQ_NT_TOP_INV_GAME", "0") == "1"
JUMP_PREF_CTRL = os.environ.get("BIQ_JUMP_PREF_CTRL", "0") == "1"
F1NT_MINOR4 = int(os.environ.get("BIQ_F1NT_MINOR4", "2"))
TEXAS_MINOR8 = int(os.environ.get("BIQ_TEXAS_MINOR8", "2"))
RAISE18_MINOR = int(os.environ.get("BIQ_RAISE18_MINOR", "1"))
NT1_6M_JUMP = os.environ.get("BIQ_1NT_6M_JUMP", "1") == "1"
F1NT_OWN6 = os.environ.get("BIQ_F1NT_OWN6", "1") == "1"
RB_RAISE4 = os.environ.get("BIQ_RB_RAISE4", "1") == "1"
INV10_PASS = os.environ.get("BIQ_INV10_PASS", "1") == "1"

XFER_2NT_OPEN = os.environ.get("BIQ_XFER_2NT_OPEN", "1") == "1"
XFER_2NT_RESP = os.environ.get("BIQ_XFER_2NT_RESP", "0") == "1"
XFER_SUPERACC = os.environ.get("BIQ_XFER_SUPERACC", "0") == "1"
NT2_FLAT = os.environ.get("BIQ_NT2_FLAT", "0") == "1"
STAYMAN_2NT_GAME = os.environ.get("BIQ_STAYMAN_2NT_GAME", "1") == "1"
STAYMAN_2NT_FIT4 = os.environ.get("BIQ_STAYMAN_2NT_FIT4", "1") == "1"
STAYMAN_2C_FIT_LOW = os.environ.get("BIQ_STAYMAN_2C_FIT_LOW", "1") == "1"
XFER_4C_4M = os.environ.get("BIQ_XFER_4C_4M", "1") == "1"


def _xfer_4c_4m(state, e: HandEval, system) -> Optional[Bid]:
    if not XFER_4C_4M or not _nt_transfers(system, "1NT"):
        return None
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit != Suit.NOTRUMP
            or state.opener_seat != state.seat.partner()):
        return None
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner())):
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    pb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if (not mine or not _is_call(mine[0], 2, Suit.DIAMONDS) or len(pb) < 3
            or not (_is_call(pb[1], 2, Suit.HEARTS) or _is_call(pb[1], 3, Suit.HEARTS))
            or not _is_call(pb[-1], 4, Suit.CLUBS)
            or any(b_.suit == Suit.CLUBS for b_ in mine)
            or e.suit_lengths.get(Suit.HEARTS, 0) < 5):
        return None
    c = bid(4, Suit.HEARTS, why="4H: partner's 4C is a cue-bid after my heart transfer; sign off")
    return c if _is_legal_bid(c, state) else None


def _stayman_2nt_game(state, e: HandEval, system) -> Optional[Bid]:
    if not STAYMAN_2NT_GAME or getattr(state, "_nt_after_2c", False) or getattr(state, "_nt_after_1c", False):
        return None
    op = state.opening_bid
    if (op is None or op.level != 2 or op.suit != Suit.NOTRUMP
            or state.opener_seat != state.seat.partner()):
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    pb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if (len(mine) != 1 or not _is_call(mine[0], 3, Suit.CLUBS) or len(pb) != 2
            or pb[1].level != 3 or pb[1].suit not in _S2_MAJORS):
        return None
    if any(not b_.is_pass for s_, b_ in state.bids if s_ not in (state.seat, state.seat.partner())):
        return None
    nt_min = getattr(system, "two_nt_min_hcp", 20) if system is not None else 20
    if e.hcp + nt_min < 24:
        return None
    M = pb[1].suit
    if e.suit_lengths.get(M, 0) >= 4:
        c = bid(4, M, why=f"4{M.to_char()}: four-card fit after Stayman over 2NT ({e.hcp} HCP)")
    else:
        c = bid(3, Suit.NOTRUMP, why=f"3NT: game after Stayman over 2NT, no {M.to_char()} fit ({e.hcp} HCP)")
    return c if _is_legal_bid(c, state) else None


def _xfer_2nt_sa(state, e: HandEval, system) -> Optional[Bid]:
    if not (XFER_2NT_OPEN or XFER_2NT_RESP or XFER_SUPERACC) or not _strong_club(system):
        return None
    me, pa = state.seat, state.seat.partner()
    calls = [(s_, b_) for s_, b_ in state.bids if not b_.is_pass]
    if not calls or any(s_ not in (me, pa) or b_.is_double or b_.is_redouble for s_, b_ in calls):
        return None
    (s0, b0) = calls[0]
    if not (b0.level == 1 and b0.suit == Suit.NOTRUMP) or len(calls) < 2:
        return None
    b1 = calls[1][1]
    if calls[1][0] == s0 or b1.level != 2 or b1.suit not in (Suit.DIAMONDS, Suit.HEARTS):
        return None
    M = Suit.HEARTS if b1.suit == Suit.DIAMONDS else Suit.SPADES
    rest = [b_ for _, b_ in calls[2:]]
    lm = e.suit_lengths.get(M, 0)
    if me == s0 and not rest and XFER_SUPERACC:
        if (lm >= 4 and e.hcp >= 15) or (lm >= 5 and e.hcp >= 14):
            return bid(3, M, alert=True, why=f"Super-accept: {lm} {M.to_char()}, {e.hcp} HCP")
        if lm == 3 and e.hcp >= 15 and e.controls >= 6:
            return bid(2, Suit.NOTRUMP, alert=True,
                       why=f"Super-accept 2NT: three {M.to_char()}, maximum ({e.hcp} HCP, "
                           f"{e.controls} controls)")
        return None
    if not rest or not (rest[0].level == 2 and rest[0].suit == Suit.NOTRUMP):
        return None
    if me != s0 and len(rest) == 1 and XFER_2NT_RESP:
        return bid(3, b1.suit, alert=True,
                   why=f"Re-transfer: partner's 2NT super-accepts {M.to_char()} (three, maximum)")
    if (me == s0 and len(rest) == 2 and XFER_2NT_OPEN
            and rest[1].level == 3 and rest[1].suit == b1.suit):
        return bid(3, M, why=f"Complete the re-transfer: 3{M.to_char()}")
    if (me != s0 and len(rest) == 3 and XFER_2NT_RESP
            and rest[1].level == 3 and rest[1].suit == b1.suit
            and rest[2].level == 3 and rest[2].suit == M):
        if e.hcp >= 15:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC after the 2NT super-accept ({e.hcp} HCP)")
        if e.hcp >= 10:
            return bid(4, M, why=f"4{M.to_char()}: game opposite the super-accept ({e.hcp} HCP)")
        return passb(why=f"Pass 3{M.to_char()}: {e.hcp} HCP opposite the super-accept")
    return None



def _nt_top_inv_game(state, hcp: int, system) -> bool:
    if not NT_TOP_INV_GAME or system is None or isinstance(system, str):
        return False
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit != Suit.NOTRUMP
            or state.opener_seat != state.seat.partner()):
        return False
    if any(not b_.is_pass for b_ in list(state.lho_bids) + list(state.rho_bids)):
        return False
    if getattr(system, "one_nt_min_hcp", 15) < 15 or getattr(system, "one_nt_max_hcp", 17) < 17:
        return False
    return hcp == _nt_response_thresholds(system)["invite_hi"]


def _stayman_3s_slam_try(state, e: HandEval, op: Bid, p_last: Bid) -> Optional[Bid]:
    if not STAYMAN_3S_CUE or op.suit != Suit.NOTRUMP or op.level not in (1, 2):
        return None
    pb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    mb = [b_ for b_ in state.my_bids if not b_.is_pass]
    if (len(pb) != 2 or len(mb) != 2 or state.opp_overcalled
            or any(not b_.is_pass for b_ in list(state.lho_bids) + list(state.rho_bids))):
        return None
    if not (_is_call(pb[0], op.level + 1, Suit.CLUBS) and _is_call(mb[1], op.level + 1, Suit.HEARTS)
            and _is_call(p_last, 3, Suit.SPADES) and e.suit_lengths[Suit.HEARTS] >= 4):
        return None
    if e.has_ace.get(Suit.CLUBS, False):
        return bid(4, Suit.CLUBS, alert=True,
                   why="4C: cue-bid, partner's 3S agrees hearts (slam try)")
    return bid(4, Suit.HEARTS, why="4H: partner's 3S agrees hearts; no club ace to show")

JACOBY_3M_OPENER = os.environ.get("BIQ_JACOBY_3M_OPENER", "0") == "1"
JACOBY_3M_RESP = os.environ.get("BIQ_JACOBY_3M_RESP", "0") == "1"


def _jacoby_uncontested(state) -> bool:
    return not state.opp_overcalled and not any(
        not b_.is_pass for b_ in list(state.lho_bids) + list(state.rho_bids))


def _jacoby_3m_cont(state, e: HandEval, op: Bid, p_last: Bid, system) -> Optional[Bid]:
    if not JACOBY_3M_OPENER or op.level != 1 or op.suit not in (Suit.HEARTS, Suit.SPADES):
        return None
    if not (system.has("resp.major.jacoby_2nt") and not system.has("resp.major.2nt_three_card_raise")):
        return None
    M = op.suit
    pb = [b_ for b_ in state.partner_bids if not b_.is_pass]
    mb = [b_ for b_ in state.my_bids if not b_.is_pass]
    if len(pb) != 2 or len(mb) != 2 or not _jacoby_uncontested(state) or _partner_is_passed_hand(state):
        return None
    short = mb[1]
    if not (_is_call(pb[0], 2, Suit.NOTRUMP) and _is_call(p_last, 3, M) and short.level == 3
            and short.suit is not None and short.suit not in (M, Suit.NOTRUMP)
            and not short.is_double and not short.is_redouble):
        return None
    if e.losers <= 6:
        order = [Suit.SPADES] if M == Suit.HEARTS else []
        order += [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS]
        for s_ in order:
            if s_ in (M, short.suit):
                continue
            if e.has_ace.get(s_, False) or e.has_king.get(s_, False):
                lvl = 3 if s_ == Suit.SPADES else 4
                return bid(lvl, s_, alert=True,
                           why=f"{lvl}{s_.to_char()}: cue-bid, partner's 3{M.to_char()} is a slam "
                               f"try after my shortness ({e.losers} losers)")
    return bid(4, M, why=f"4{M.to_char()}: partner's 3{M.to_char()} is forcing; no slam interest "
                         f"({e.losers} losers)")

MINOR_3M_READ = os.environ.get("BIQ_MINOR_3M_READ", "1") == "1"
MINOR_3M_CALL = os.environ.get("BIQ_MINOR_3M_CALL", "1") == "1"


def _minor_3m_seq(state, opener_side: bool, system=None):
    if not _jacoby_uncontested(state):
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    his = [b_ for b_ in state.partner_bids if not b_.is_pass]
    o, r = (mine, his) if opener_side else (his, mine)
    if len(o) < 2 or len(r) < 2:
        return None
    m = o[0].suit
    if m == Suit.CLUBS and getattr(system, "strong_open_call", "2C") == "1C":
        return None
    if not (o[0].level == 1 and m in (Suit.CLUBS, Suit.DIAMONDS) and r[0].level == 1
            and r[0].suit in (Suit.HEARTS, Suit.SPADES) and _is_call(o[1], 2, m) and _is_call(r[1], 3, m)):
        return None
    return m, r[0].suit


def _minor_3m_invite_read(state, e: HandEval, op_suit, p_last: Bid, system) -> Optional[Bid]:
    if not MINOR_3M_READ or getattr(system, "strong_open_call", "2C") == "1C" and op_suit == Suit.CLUBS:
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    his = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if len(mine) != 2 or len(his) != 2:
        return None
    sq = _minor_3m_seq(state, True, system)
    if sq is None:
        return None
    m, M = sq
    if e.hcp <= 13:
        return passb(why=f"Pass: partner's 3{m.to_char()} is an invitation ({e.hcp} HCP, minimum)")
    unbid = [x for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) if x not in (m, M)]
    stopped = [x for x in unbid if _has_stopper(e, x)]
    if len(stopped) == len(unbid):
        return bid(3, Suit.NOTRUMP, why=f"3NT: accept partner's 3{m.to_char()} invitation, unbid suits stopped")
    if len(stopped) == 1:
        cand = bid(3, stopped[0], why=f"3{stopped[0].to_char()}: accept partner's 3{m.to_char()} "
                                      f"invitation, stopper here (asking for the other suit)")
        if _is_legal_bid(cand, state):
            return cand
    return None


def _minor_3m_opener_signoff(state, e: HandEval, system) -> Optional[Bid]:
    if not MINOR_3M_READ:
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    his = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if len(mine) != 3 or len(his) != 3:
        return None
    sq = _minor_3m_seq(state, True, system)
    if sq is None:
        return None
    m, M = sq
    x, pl = mine[2], state.partner_bids[-1]
    if (x.level != 3 or x.suit in (None, m, M, Suit.NOTRUMP) or x.is_double
            or not _is_call(pl, 4, m) or not _is_call(his[-1], 4, m)):
        return None
    return passb(why=f"Pass: partner's 4{m.to_char()} denies the stopper for 3NT")


def _minor_3m_resp_cont(state, e: HandEval, system=None) -> Optional[Bid]:
    if not MINOR_3M_CALL:
        return None
    mine = [b_ for b_ in state.my_bids if not b_.is_pass]
    his = [b_ for b_ in state.partner_bids if not b_.is_pass]
    if len(mine) != 2 or len(his) != 3:
        return None
    sq = _minor_3m_seq(state, False, system)
    if sq is None:
        return None
    m, M = sq
    x = his[2]
    if x.level != 3 or x.suit in (None, m, M, Suit.NOTRUMP) or x.is_double:
        return None
    last = [s_ for s_ in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) if s_ not in (m, M, x.suit)]
    if last and _has_stopper(e, last[0]):
        return bid(3, Suit.NOTRUMP, why=f"3NT: partner's 3{x.suit.to_char()} asks for a "
                                        f"{last[0].to_char()} stopper; I have it")
    return bid(4, m, why=f"4{m.to_char()}: no {last[0].to_char() if last else ''} stopper for 3NT")


def _weak_two_2nt_rebid(state, e: HandEval, op: Bid, system) -> Bid:
    hcp = e.hcp
    suit = op.suit
    suit_hcp = e.suit_hcp.get(suit, 0)
    good_suit = suit_hcp >= 6
    solid_aks = suit_hcp >= 9

    if system.has("resp.weak2.ogust"):
        if solid_aks:
            return bid(3, Suit.NOTRUMP, alert=True,
                       why=f"Ogust: AKQ solid in {suit.to_char()}")
        if hcp <= 8 and not good_suit:
            return bid(3, Suit.CLUBS, alert=True,
                       why="Ogust: bad hand, bad suit (6-8 HCP)")
        if hcp <= 8 and good_suit:
            return bid(3, Suit.DIAMONDS, alert=True,
                       why="Ogust: bad hand, good suit (6-8 HCP)")
        if hcp >= 9 and not good_suit:
            return bid(3, Suit.HEARTS, alert=True,
                       why="Ogust: good hand, bad suit (9-11 HCP)")
        return bid(3, Suit.SPADES, alert=True,
                   why="Ogust: good hand, good suit (9-11 HCP)")

    if hcp >= 9:
        for side in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if side == suit:
                continue
            sh = e.suit_hcp.get(side, 0)
            sl = e.suit_lengths.get(side, 0)
            if (sh >= 4 and sl >= 1) or (sh >= 3 and sl >= 2):
                return bid(3, side, alert=True,
                           why=f"Feature in {side.to_char()} (Ax/Kxx)")
    return bid(3, suit, why=f"No feature / minimum, rebid {suit.to_char()}")


def _opener_suit_rebid(state, e, op, p_last, system) -> Bid:
    op_suit = op.suit
    hcp = e.hcp

    if (NT_REVERSE and len(state.my_bids) == 2 and len(state.partner_bids) == 2
            and state.partner_bids[0].level == 1
            and state.partner_bids[0].suit == Suit.NOTRUMP
            and state.my_bids[1].level == 2 and state.my_bids[1].suit is not None
            and state.my_bids[1].suit != Suit.NOTRUMP
            and _BID_RANK[state.my_bids[1].suit] > _BID_RANK[op_suit]
            and not any(not b_.is_pass for b_ in state.lho_bids + state.rho_bids)):
        rev = state.my_bids[1].suit
        stopped = all(_has_stopper(e, s) for s in Suit
                      if s not in (Suit.NOTRUMP, op_suit, rev))
        if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
            if hcp >= 17:
                return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite partner's 2NT "
                                                f"after my reverse")
            return passb("Pass 2NT: minimum reverse")
        if p_last.level == 3 and p_last.suit == op_suit:
            if hcp >= 18 and stopped:
                return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP, preference after my reverse")
            if hcp >= 19 and op_suit in (Suit.CLUBS, Suit.DIAMONDS):
                return bid(5, op_suit, why=f"5{op_suit.to_char()}: {hcp} HCP, preference "
                                           f"after my reverse")
            if hcp >= 19:
                return bid(4, op_suit, why=f"4{op_suit.to_char()}: {hcp} HCP, preference "
                                           f"after my reverse")
            return passb(f"Pass 3{op_suit.to_char()}: preference after my reverse")
        if p_last.level == 3 and p_last.suit == rev:
            if hcp >= 17 or rev in (Suit.CLUBS, Suit.DIAMONDS):
                if rev in (Suit.HEARTS, Suit.SPADES):
                    return bid(4, rev, why=f"4{rev.to_char()}: partner raised my reverse")
                if stopped and hcp >= 17:
                    return bid(3, Suit.NOTRUMP, why="3NT: partner raised my minor reverse")
            return passb(f"Pass 3{rev.to_char()}: minimum reverse")
        if p_last.level == 3 and p_last.suit not in (op_suit, rev, Suit.NOTRUMP, None):
            if hcp >= 18 and stopped:
                return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP opposite partner's long "
                                                f"{p_last.suit.to_char()}")
            return passb(f"Pass 3{p_last.suit.to_char()}: partner's long suit, no fit")

    pnb = [b_ for b_ in state.partner_bids if not b_.is_pass and not b_.is_double]
    mnb = [b_ for b_ in state.my_bids if not b_.is_pass and not b_.is_double]
    if (CUE_TRY_FIX and len(mnb) == 2 and len(pnb) == 2 and mnb[1].level == 2
            and not (_strong_club(system) and _is_call(mnb[0], 1, Suit.CLUBS))
            and pnb[0].level == 1 and mnb[1].suit == pnb[0].suit
            and pnb[0].suit in (Suit.HEARTS, Suit.SPADES)
            and p_last.level == 3 and p_last.suit not in (None, Suit.NOTRUMP)
            and _BID_RANK[p_last.suit] < _BID_RANK[pnb[0].suit]):
        M, T = pnb[0].suit, p_last.suit
        helps = e.suit_hcp[T] >= 3 or e.suit_lengths[T] <= 1
        if hcp >= 14 or (hcp >= 12 and helps):
            return bid(4, M, why=f"4{M.to_char()}: accept the game try in {T.to_char()}")
        c = bid(3, M, why=f"3{M.to_char()}: decline the game try in {T.to_char()}")
        if _is_legal_bid(c, state):
            return c

    if (D2C_MAJOR and op_suit == Suit.DIAMONDS and len(state.my_bids) == 2
            and len(state.partner_bids) == 2
            and _is_call(state.partner_bids[0], 2, Suit.CLUBS)
            and state.my_bids[1].level == 2 and state.my_bids[1].suit in (Suit.HEARTS, Suit.SPADES)
            and not any(not b_.is_pass for b_ in state.lho_bids + state.rho_bids)):
        M = state.my_bids[1].suit
        gf = getattr(system, "name", "") == "TwoOverOne" and not any(
            s_ == state.seat.partner() and b_.is_pass for s_, b_ in state.bids[:2])
        held = _has_stopper(e, Suit.SPADES if M == Suit.HEARTS else Suit.HEARTS)
        nt3 = bid(3, Suit.NOTRUMP, why=f"3NT: the unbid suit held after 1D-2C-2{M.to_char()}")
        if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
            if gf or hcp >= 15:
                return nt3
            return passb(f"Pass 2NT: minimum after 1D-2C-2{M.to_char()}")
        if p_last.level == 3 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS) and held \
                and (gf or hcp >= 15):
            return nt3
        if gf and _is_call(p_last, 3, Suit.CLUBS) and e.suit_lengths[Suit.DIAMONDS] >= 5:
            return bid(3, Suit.DIAMONDS, why="3D: five diamonds, the unbid suit not held (game forcing)")

    if (p_last.suit == op_suit
            and op_suit in (Suit.HEARTS, Suit.SPADES)
            and p_last.level == 3
            and len(state.my_bids) >= 2
            and state.my_bids[-1].level == 2
            and state.my_bids[-1].suit is not None
            and state.my_bids[-1].suit != Suit.NOTRUMP
            and state.my_bids[-1].suit != op_suit
            and hcp >= 16):
        cuebid = _maybe_initiate_cuebid(state, e, trump=op_suit)
        if cuebid is not None:
            return cuebid
        return bid(4, Suit.NOTRUMP, alert=True,
                   why=f"RKC after reverse + 3{op_suit.to_char()} "
                       f"trump set ({hcp} HCP, slam zone)")

    opp_overcall_suit = None
    if p_last.is_double:
        all_opp = list(state.rho_bids) + list(state.lho_bids)
        for seat, b in reversed(state.bids):
            if seat in (state.seat, state.seat.partner()):
                continue
            if b.is_pass or b.is_double or b.is_redouble:
                continue
            if b.suit is None or b.suit == Suit.NOTRUMP:
                continue
            if b.suit == op_suit:
                continue
            opp_overcall_suit = b.suit
            break
    is_neg_x = (opp_overcall_suit is not None
                and op.level == 1
                and op_suit != Suit.NOTRUMP)
    if is_neg_x and len(state.my_bids) > 1:
        is_neg_x = False
    if is_neg_x and NEG_X_STRICT:
        pseat = state.seat.partner()
        oi = next(i for i, (s_, b_) in enumerate(state.bids) if not b_.is_pass)
        pcalls = [(i, b_) for i, (s_, b_) in enumerate(state.bids) if s_ == pseat and i > oi]
        xi = pcalls[-1][0] if pcalls else None
        before = [b_ for s_, b_ in state.bids[:xi]
                  if s_ not in (state.seat, pseat) and not b_.is_pass] if xi is not None else []
        after = [b_ for s_, b_ in state.bids[xi + 1:]
                 if s_ not in (state.seat, pseat) and not b_.is_pass] if xi is not None else []
        if (xi is None or len(pcalls) != 1 or not before
                or before[-1].suit in (None, Suit.NOTRUMP) or before[-1].level > 3
                or any(b_.level >= 4 for b_ in after if b_.suit is not None)):
            is_neg_x = False
    if is_neg_x:
        rho_suit = opp_overcall_suit
        unbid_major = None
        if rho_suit == Suit.HEARTS or op_suit == Suit.HEARTS:
            if op_suit != Suit.SPADES and rho_suit != Suit.SPADES:
                unbid_major = Suit.SPADES
        elif rho_suit == Suit.SPADES or op_suit == Suit.SPADES:
            if op_suit != Suit.HEARTS and rho_suit != Suit.HEARTS:
                unbid_major = Suit.HEARTS
        if unbid_major is not None:
            my_major = e.suit_lengths.get(unbid_major, 0)
            if my_major >= 4:
                highest_lvl, highest_suit = 0, None
                for _seat, b in state.bids:
                    if b.is_pass or b.is_double or b.is_redouble:
                        continue
                    if b.suit is None:
                        continue
                    if (b.level > highest_lvl
                            or (b.level == highest_lvl
                                and highest_suit is not None
                                and _BID_RANK[b.suit] > _BID_RANK[highest_suit])):
                        highest_lvl, highest_suit = b.level, b.suit
                if highest_suit is None:
                    from_lvl = 1
                elif _BID_RANK[unbid_major] > _BID_RANK[highest_suit]:
                    from_lvl = highest_lvl
                else:
                    from_lvl = highest_lvl + 1
                if hcp >= 18:
                    return bid(max(4, from_lvl), unbid_major,
                               why=f"{max(4, from_lvl)}"
                                   f"{unbid_major.to_char()}: "
                                   f"max + 4-card fit after partner's "
                                   f"negative X")
                if hcp >= 15 and from_lvl + 1 <= 4:
                    return bid(from_lvl + 1, unbid_major,
                               why=f"{from_lvl+1}{unbid_major.to_char()}: "
                                   f"15-17 + 4-card fit, jump invite "
                                   f"after partner's negative X")
                return bid(from_lvl, unbid_major,
                           why=f"{from_lvl}{unbid_major.to_char()}: "
                               f"4-card fit after partner's negative X")
            if (my_major == 3 and hcp >= 16 and rho_suit is not None
                    and _has_stopper(e, rho_suit)
                    and max(e.suit_lengths[x] for x in (Suit.CLUBS, Suit.DIAMONDS)) >= 6):
                cand = bid(3 if hcp >= 17 else 2, Suit.NOTRUMP,
                           why=f"NT after partner's negative X: {hcp} HCP, "
                               f"long minor, {rho_suit.to_char()} stopped")
                if _is_legal_bid(cand, state):
                    return cand
            if my_major == 3 and NEGX_3CARD_RAISE and _opps_bid_after_partner_x(state):
                own = e.suit_lengths.get(op_suit, 0) if op_suit is not None else 0
                if own >= 7:
                    for lvl in (2, 3):
                        cand = bid(lvl, op_suit, why=f"{lvl}{op_suit.to_char()}: seven-card "
                                                     f"suit, three in partner's major (negative X, they raised)")
                        if _is_legal_bid(cand, state):
                            return cand
                short = rho_suit is not None and e.suit_lengths.get(rho_suit, 3) <= 1
                if hcp >= 14 or (hcp >= 13 and short):
                    x = replace(Bid.make_double(),
                                explanation="X: extras, three in partner's major "
                                            "(negative X, they raised)")
                    if _is_legal_bid(x, state):
                        return x
                return passb(why="Pass: three in partner's major, no extras "
                                 "(negative X, they raised)")
            if my_major == 3:
                highest_lvl, highest_suit = 0, None
                for _seat, b in state.bids:
                    if b.is_pass or b.is_double or b.is_redouble:
                        continue
                    if b.suit is None:
                        continue
                    if (b.level > highest_lvl
                            or (b.level == highest_lvl
                                and highest_suit is not None
                                and _BID_RANK[b.suit] > _BID_RANK[highest_suit])):
                        highest_lvl, highest_suit = b.level, b.suit
                if highest_suit is None:
                    from_lvl = 1
                elif _BID_RANK[unbid_major] > _BID_RANK[highest_suit]:
                    from_lvl = highest_lvl
                else:
                    from_lvl = highest_lvl + 1
                short_in_opp = (rho_suit is not None
                                and e.suit_lengths.get(rho_suit, 3) <= 1)
                extras = hcp >= 15 or (hcp >= 13 and short_in_opp)
                if LEGALIZE_STRICT and from_lvl >= 3 and hcp < 16:
                    extras = False
                if hcp >= 18:
                    lvl = max(4, from_lvl)
                elif extras and from_lvl + 1 <= 4:
                    lvl = from_lvl + 1
                else:
                    lvl = from_lvl
                return bid(lvl, unbid_major,
                           why=f"{lvl}{unbid_major.to_char()}: 3-card support "
                               f"raise after partner's negative X")
        if (rho_suit is not None
                and _has_stopper(e, rho_suit)
                and e.is_balanced):
            if hcp >= 18:
                return bid(2, Suit.NOTRUMP,
                           why=f"2NT: 18-19 balanced with "
                               f"{rho_suit.to_char()} stopper "
                               f"after partner's negative X")
            return bid(1, Suit.NOTRUMP,
                       why=f"1NT: balanced 12-14 with "
                           f"{rho_suit.to_char()} stopper "
                           f"after partner's negative X")
        own_len = e.suit_lengths.get(op_suit, 0)
        if own_len >= 6:
            if hcp >= 15:
                return bid(3, op_suit,
                           why=f"3{op_suit.to_char()}: 6+ own suit, "
                               f"15-17, jump-rebid after negative X")
            return bid(2, op_suit,
                       why=f"2{op_suit.to_char()}: 6+ own suit "
                           f"after partner's negative X")
        for s in (Suit.DIAMONDS, Suit.CLUBS, Suit.HEARTS, Suit.SPADES):
            if s == op_suit or s == rho_suit:
                continue
            if e.suit_lengths.get(s, 0) >= 4:
                lvl = _cheapest_level_over_auction(state, s)
                if lvl <= 3:
                    return bid(lvl, s,
                               why=f"{lvl}{s.to_char()}: 4-card side suit "
                                   f"after partner's negative X")
        if rho_suit is not None and e.suit_lengths.get(rho_suit, 0) <= 2:
            lvl = _cheapest_level_over_auction(state, op_suit)
            if lvl <= 3:
                return bid(lvl, op_suit, why=f"{lvl}{op_suit.to_char()}: "
                                             f"short in their suit, rebid mine")
        return passb(why="No clear bid — convert negative X to penalty")

    if (system.has("gen.new_minor_forcing")
            and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
            and len(state.my_bids) >= 3
            and state.my_bids[1].level == 1
            and state.my_bids[1].suit == Suit.NOTRUMP
            and len(state.partner_bids) >= 3):
        if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
            if e.hcp >= 13:
                return bid(3, Suit.NOTRUMP, why="NMF: accept invite (max)")
            return passb(why="NMF: decline invite (min)")
        if (p_last.level == 3
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and state.partner_bids[0].suit == p_last.suit):
            if e.hcp >= 13:
                return bid(4, p_last.suit, why="NMF: accept inv to 4M (max)")
            return passb(why="NMF: pass 3M invite (min)")

    nmf_minor = (Suit.CLUBS if op_suit == Suit.DIAMONDS
                 else (Suit.DIAMONDS if op_suit == Suit.CLUBS else None))
    if (system.has("gen.new_minor_forcing")
            and nmf_minor is not None
            and len(state.my_bids) >= 2
            and state.my_bids[1].level == 1
            and state.my_bids[1].suit == Suit.NOTRUMP
            and len(state.partner_bids) >= 2
            and state.partner_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
            and state.partner_bids[0].level == 1
            and p_last.level == 2
            and p_last.suit == nmf_minor):
        partner_major = state.partner_bids[0].suit
        other_major = (Suit.SPADES if partner_major == Suit.HEARTS
                       else Suit.HEARTS)
        is_max = e.hcp >= 14
        if e.suit_lengths.get(partner_major, 0) >= 3:
            level = 3 if is_max else 2
            return bid(level, partner_major, alert=True,
                       why=f"NMF reply: 3-card support for "
                           f"{partner_major.to_char()}"
                           f"{', max' if is_max else ''}")
        if e.suit_lengths.get(other_major, 0) >= 4:
            return bid(2, other_major, alert=True,
                       why=f"NMF reply: 4 {other_major.to_char()}, "
                           f"no 3-card {partner_major.to_char()} support")
        if is_max:
            return bid(3, Suit.NOTRUMP, alert=True,
                       why="NMF reply: max, no major fit")
        return bid(2, Suit.NOTRUMP, alert=True,
                   why="NMF reply: minimum, no major fit")

    if p_last.suit == op_suit:
        if p_last.level == 2:
            direct = (sum(1 for b_ in state.my_bids if not b_.is_pass) == 1
                      and sum(1 for b_ in state.partner_bids if not b_.is_pass) == 1
                      and not state.suit_bid_by_opps)
            if (RAISE_TRY_LTC and op_suit in (Suit.HEARTS, Suit.SPADES)
                    and e.hcp < 18 and direct):
                small1 = any(e.suit_lengths.get(x, 0) == 0
                             or (e.suit_lengths.get(x, 0) == 1 and e.suit_hcp.get(x, 0) == 0)
                             for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                             if x != op_suit)
                if e.losers <= 5 and e.hcp >= 16:
                    return bid(4, op_suit, why=f"To-play game: {e.losers} losers, {e.hcp} HCP")
                if not (e.losers <= 5 or (e.losers == 6 and small1
                                          and (e.suit_lengths.get(op_suit, 0) >= 6
                                               or e.hcp >= 14))):
                    return passb(why=f"Pass the single raise: {e.losers} losers")
            elif e.hcp <= 14:
                return passb()
            if e.hcp <= 17:
                if (op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                        and e.is_balanced):
                    return bid(2, Suit.NOTRUMP,
                               why=f"2NT: 15-17 balanced after "
                                   f"partner's simple raise of "
                                   f"{op_suit.to_char()} "
                                   f"(better than 3{op_suit.to_char()})")
                if (system.has("gen.long_suit_trial_bids")
                        and op_suit in (Suit.HEARTS, Suit.SPADES)):
                    for side in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS):
                        if side == op_suit:
                            continue
                        if (e.suit_lengths.get(side, 0) >= 4
                                and e.suit_hcp.get(side, 0) <= 2):
                            if _BID_RANK[side] < _BID_RANK[op_suit]:
                                return bid(3, side, alert=True,
                                           why=f"Trial bid: help in "
                                               f"{side.to_char()} for "
                                               f"3{op_suit.to_char()}")
                return bid(3, op_suit, why="Game try (15-17)")
            if RAISE18_MINOR and op_suit in (Suit.CLUBS, Suit.DIAMONDS):
                shown = {b_.suit for b_ in state.my_bids + state.partner_bids
                         if b_.suit is not None}
                if (RAISE18_MINOR == 1
                        or all(_has_stopper(e, x) for x in (Suit.SPADES, Suit.HEARTS,
                                                              Suit.DIAMONDS, Suit.CLUBS)
                               if x not in shown)):
                    return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite "
                                                    f"partner's raise of my minor")
                return bid(5, op_suit, why=f"5{op_suit.to_char()}: {e.hcp} HCP opposite "
                                           f"partner's raise, a suit unguarded")
            return bid(4, op_suit, why="To-play game (18+)")
        if p_last.level == 3:
            inverted_sys = any(k.startswith("resp.minor.inverted")
                               for k in system.raw_rules)
            if (inverted_sys and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                    and len(state.partner_bids) == 1
                    and not state.opp_overcalled):
                if e.hcp >= 18:
                    if e.is_balanced or e.is_semi_balanced:
                        return bid(3, Suit.NOTRUMP,
                                   why="3NT opposite partner's weak "
                                       "(inverted) raise: 18+ balanced")
                    return bid(5, op_suit, why=f"5{op_suit.to_char()}: 18+ "
                                               f"opposite a weak raise")
                return passb(why="Partner's 1m-3m is the weak inverted raise")
            bergen = any(k.startswith("resp.major.bergen") for k in system.raw_rules)
            if (BERGEN_OPENER and bergen and op_suit in (Suit.HEARTS, Suit.SPADES)
                    and p_last.suit == op_suit and len(state.partner_bids) == 1
                    and not state.opp_overcalled and not _partner_is_passed_hand(state)
                    and not p_last.is_double):
                if e.hcp >= 18:
                    return bid(4, op_suit, why=f"4{op_suit.to_char()}: 18+ opposite "
                                               f"a weak Bergen raise")
                return passb(why=f"Partner's 1{op_suit.to_char()}-3{op_suit.to_char()} "
                                 f"is the weak Bergen raise")
            m3 = _minor_3m_invite_read(state, e, op_suit, p_last, system)
            if m3 is not None:
                return m3
            if (p_last.alert
                    and op_suit in (Suit.CLUBS, Suit.DIAMONDS)):
                if e.hcp >= 14:
                    return bid(4, Suit.NOTRUMP, alert=True,
                               why=f"RKC: 14+ opposite partner's "
                                   f"strong jump-raise (slam)")
                if e.is_balanced:
                    return bid(3, Suit.NOTRUMP,
                               why=f"3NT: 12-13 + partner's "
                                   f"alerted strong jump-raise of "
                                   f"{op_suit.to_char()}")
                return bid(5, op_suit,
                           why=f"5{op_suit.to_char()}: 12-13 + "
                               f"partner's alerted strong "
                               f"jump-raise (game in minor)")
            has_extra_trump = e.suit_lengths.get(op_suit, 0) >= 6
            has_shortness = any(e.suit_lengths.get(s, 0) <= 1
                                for s in (Suit.CLUBS, Suit.DIAMONDS,
                                          Suit.HEARTS, Suit.SPADES)
                                if s != op_suit)
            has_long_side = any(e.suit_lengths.get(s, 0) >= 5
                                for s in (Suit.CLUBS, Suit.DIAMONDS,
                                          Suit.HEARTS, Suit.SPADES)
                                if s != op_suit)
            _lim_direct = (len([b_ for b_ in state.partner_bids if not b_.is_pass]) == 1
                           and not _partner_is_passed_hand(state))
            if (op_suit in (Suit.HEARTS, Suit.SPADES)
                    and not state.opp_overcalled
                    and not _slam_already_explored(state)
                    and (e.hcp >= 19 or (LIMIT_RKC_4L and _lim_direct and e.losers <= 4))):
                cand = bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: {e.hcp} HCP opposite a limit raise "
                               f"(slam zone)")
                if _is_legal_bid(cand, state):
                    return cand
            if (op_suit in (Suit.CLUBS, Suit.DIAMONDS) and e.hcp >= 15
                    and (e.is_balanced or e.is_semi_balanced)
                    and all(_has_stopper(e, x) for x in
                            (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                             Suit.CLUBS) if x != op_suit)):
                cand = bid(3, Suit.NOTRUMP,
                           why=f"3NT: {e.hcp} balanced, all side suits "
                               f"stopped (minor raise)")
                if _is_legal_bid(cand, state):
                    return cand
            if COMPETE_RAISE_PASS and e.hcp <= 16 and op_suit in (Suit.HEARTS, Suit.SPADES):
                last_opp = next((b_ for s_, b_ in reversed(state.bids[:-1])
                                 if s_ not in (state.seat, state.seat.partner()) and not b_.is_pass
                                 and not b_.is_double and b_.suit is not None), None)
                cheap = (last_opp is not None and
                         (p_last.level == last_opp.level and _BID_RANK[op_suit] > _BID_RANK[last_opp.suit]
                          or p_last.level == last_opp.level + 1 and _BID_RANK[op_suit] <= _BID_RANK[last_opp.suit]))
                if (state.opp_overcalled and cheap) or _partner_is_passed_hand(state):
                    return passb(why=f"Pass partner's competitive 3{op_suit.to_char()} ({e.hcp} HCP)")
            p_first = next((b_ for b_ in state.partner_bids if not b_.is_pass), None)
            via_1nt = (p_first is not None and p_first.level == 1
                       and p_first.suit == Suit.NOTRUMP)
            if LIMIT_ACCEPT_LTC and op_suit in (Suit.HEARTS, Suit.SPADES) and not via_1nt:
                contested = any(s_ not in (state.seat, state.seat.partner()) and not b_.is_pass
                                for s_, b_ in state.bids)
                if (e.losers <= 5 or (e.losers == 6 and not contested)
                        or (LIMIT_ACCEPT_7 and e.losers == 7 and not contested and _lim_direct)):
                    return bid(4, op_suit, why=f"Accept the raise: {e.losers} losers ({e.hcp} HCP)")
                return passb(why=f"Decline the raise: {e.losers} losers")
            if e.hcp >= 14:
                return bid(4, op_suit, why="Accept limit raise (14+ HCP)")
            if (op_suit in (Suit.HEARTS, Suit.SPADES) and e.hcp >= 11
                    and e.hcp + 3 * e.voids + 2 * e.singletons >= 14):
                return bid(4, op_suit, why=f"Accept limit raise: {e.hcp} HCP "
                                           f"+ shortness")
            if e.hcp >= 13 and (has_extra_trump or has_shortness
                                 or has_long_side):
                trumps = e.suit_lengths.get(op_suit, 0)
                if (has_long_side and not has_extra_trump
                        and trumps <= 4):
                    return bid(3, Suit.NOTRUMP,
                               why=f"Accept invite via 3NT (13 + "
                                   f"5-card side suit, 4-3 "
                                   f"{op_suit.to_char()} fit)")
                return bid(4, op_suit,
                           why=f"Accept limit raise (13 HCP + "
                               f"distributional extra)")
            return passb()
        if p_last.level == 4:
            return passb()

    rho_or_lho_doubled = any(
        b.is_double for b in state.rho_bids + state.lho_bids)
    if (p_last.level == 2 and p_last.suit == Suit.NOTRUMP
            and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
            and system.has("resp.minor.truscott_2nt")
            and rho_or_lho_doubled
            and len(state.partner_bids) == 1
            and len(state.my_bids) == 1):
        if e.hcp <= 14:
            return bid(3, op_suit,
                       why=f"Truscott 2NT signoff: 3{op_suit.to_char()} "
                           "(minimum)")
        if e.hcp <= 16:
            return bid(4, op_suit,
                       why=f"Truscott 2NT accept: 4{op_suit.to_char()} "
                           "(extras)")
        if e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why="Truscott 2NT extras: 3NT")
        return bid(5, op_suit,
                   why=f"Truscott 2NT extras: 5{op_suit.to_char()}")

    if p_last.level == 1 and p_last.suit == Suit.NOTRUMP:
        is_forcing_1nt = (
            system.has("resp.major.forcing_1nt")
            and op_suit in (Suit.HEARTS, Suit.SPADES))
        if e.is_balanced and 12 <= e.hcp <= 14:
            if is_forcing_1nt:
                return bid(2, op_suit,
                           why=f"2{op_suit.to_char()} forced rebid "
                               f"after partner's forcing 1NT "
                               f"(12-14 with 5+{op_suit.to_char()})")
            return passb()
        if e.is_balanced and 15 <= e.hcp <= 17:
            return bid(2, Suit.NOTRUMP, why="15-17 NT rebid")
        if e.is_balanced and e.hcp >= 18:
            return bid(3, Suit.NOTRUMP, why="18-19 NT rebid")
        if (e.second_suit is not None
                and _BID_RANK[e.second_suit] < _BID_RANK[op_suit]):
            if e.hcp >= 18:
                return bid(3, e.second_suit, why=f"Jump shift 3"
                                                 f"{e.second_suit.to_char()} "
                                                 f"({e.hcp} HCP, forcing)")
            return bid(2, e.second_suit, why="Second suit (lower)")
        if (NT_REVERSE and e.second_suit is not None
                and len(state.my_bids) == 1 and len(state.partner_bids) == 1
                and _BID_RANK[e.second_suit] > _BID_RANK[op_suit]
                and e.hcp >= _REVERSE_MIN):
            cand = bid(2, e.second_suit, why=f"Reverse 2{e.second_suit.to_char()} "
                                             f"({_REVERSE_MIN}+ HCP) over the 1NT response")
            if _is_legal_bid(cand, state):
                return cand
        if e.suit_lengths[op_suit] >= 6:
            if NT1_6M_JUMP and e.hcp >= 16 and op_suit in (Suit.HEARTS, Suit.SPADES):
                if e.hcp >= 19:
                    return bid(4, op_suit, why=f"4{op_suit.to_char()}: {e.hcp} HCP, "
                                               f"6+ {op_suit.to_char()} over the 1NT response")
                return bid(3, op_suit, why=f"Jump rebid 3{op_suit.to_char()} "
                                          f"(16-18 HCP, 6+ {op_suit.to_char()}) over the 1NT response")
            return bid(2, op_suit, why="Rebid 6-card suit")
        if is_forcing_1nt and e.suit_lengths.get(op_suit, 0) >= 5:
            return bid(2, op_suit,
                       why=f"2{op_suit.to_char()} forced (forcing "
                           f"1NT, no other rebid)")
        return passb()

    if (p_last.level == 1 and p_last.suit is not None
            and p_last.suit != Suit.NOTRUMP and p_last.suit != op_suit):
        rho_just_bid = (state.last_non_pass is not None
                        and state.last_non_pass[0] == state.seat.next().next().next()
                        and not state.last_non_pass[1].is_double
                        and state.last_non_pass[1].level <= 2)
        if (system.has("comp.support_double")
                and len(state.my_bids) == 1 and rho_just_bid
                and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and state.rho_bids
                and e.suit_lengths[p_last.suit] == 3
                and 12 <= e.hcp <= 17):
            return double(why=f"Support double — exactly 3-card "
                              f"{p_last.suit.to_char()}")
        if (getattr(system, "strong_open_call", "2C") == "1C"
                and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths[p_last.suit] == 3
                and 12 <= e.hcp <= 14
                and not e.is_balanced
                and not state.rho_bids):
            return bid(2, p_last.suit,
                       why=f"Precision 3-card raise of partner's "
                           f"{p_last.suit.to_char()} (min, unbalanced)")
        if (getattr(system, "strong_open_call", "2C") == "2C"
                and getattr(system, "one_major_card_min", 5) >= 5
                and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths[p_last.suit] == 3
                and 11 <= e.hcp <= 14
                and not e.is_balanced
                and not state.rho_bids
                and not (OPENER_RAISE_6M and e.suit_lengths[op_suit] >= 6)):
            return bid(2, p_last.suit,
                       why=f"3-card raise of partner's "
                           f"{p_last.suit.to_char()} "
                           f"(unbalanced minimum, 5cM system)")
        if (H1S_SP and op_suit == Suit.HEARTS and p_last.level == 1 and p_last.suit == Suit.SPADES
                and len(state.my_bids) == 1 and not state.rho_bids
                and not any(not b_.is_pass for b_ in state.lho_bids)
                and e.suit_lengths[Suit.SPADES] >= 4):
            sp = e.hcp + 3 * e.voids + 2 * e.singletons
            if sp >= 16:
                return bid(4, Suit.SPADES, why=f"4S: four spades, {sp} support points")
            if sp >= 14:
                return bid(3, Suit.SPADES, why=f"3S: four spades, {sp} support points (invitational)")
        if p_last.suit in (Suit.HEARTS, Suit.SPADES) and e.suit_lengths[p_last.suit] >= 4:
            if (OPENER_RAISE_LTC and e.hcp <= 14 and e.losers <= 6 and not state.rho_bids
                    and not any(not b_.is_pass for b_ in state.lho_bids)):
                return bid(3, p_last.suit, why=f"Jump raise: four trumps, {e.losers} losers")
            if (OPENER_JUMP_SINGLETON and 13 <= e.hcp <= 14 and (e.singletons or e.voids)
                    and not state.rho_bids):
                return bid(3, p_last.suit, why="Jump raise: four trumps and a singleton (13-14)")
            if e.hcp <= 14:
                return bid(2, p_last.suit, why="Simple raise of partner's major")
            if e.hcp <= 18:
                return bid(3, p_last.suit, why="Game try / strong raise")
            return bid(4, p_last.suit, why="Game raise (19+ HCP)")
        if (e.second_suit is not None
                and _BID_RANK[e.second_suit] > _BID_RANK[op_suit]
                and _BID_RANK[e.second_suit] < _BID_RANK[Suit.NOTRUMP]
                and e.suit_lengths[e.second_suit] >= 4
                and e.suit_lengths[op_suit] > e.suit_lengths[e.second_suit]
                and e.hcp >= _REVERSE_MIN
                and not (OPENER_FALLBACK and p_last.level == 1
                         and _BID_RANK[e.second_suit] > _BID_RANK[p_last.suit])
                and not (OPENER_FALLBACK and e.is_balanced)):
            return bid(2, e.second_suit,
                       why=f"Reverse 2{e.second_suit.to_char()} "
                           f"({_REVERSE_MIN}+ HCP, longer {op_suit.to_char()})")
        if e.suit_lengths[op_suit] >= 6:
            if e.hcp >= 19 and op_suit in (Suit.HEARTS, Suit.SPADES):
                return bid(4, op_suit,
                           why=f"4{op_suit.to_char()}: 19+ HCP, "
                               f"6+ {op_suit.to_char()}")
            if e.hcp >= 16:
                return bid(3, op_suit,
                           why=f"Jump rebid 3{op_suit.to_char()} "
                               f"(16-18 HCP, 6+ {op_suit.to_char()})")
            return bid(2, op_suit, why="Rebid 6-card suit")
        for side in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
            if side == op_suit or side == p_last.suit:
                continue
            if (e.suit_lengths[side] >= 5
                    and _BID_RANK[side] < _BID_RANK[op_suit]):
                if 12 <= e.hcp <= 17:
                    return bid(2, side,
                               why=f"5+ card side suit at 2-level "
                                   f"({e.suit_lengths[side]} {side.to_char()})")
                if e.hcp >= 18:
                    return bid(3, side,
                               why=f"Jump-shift 3{side.to_char()}: "
                                   f"18+ HCP, 5+ {side.to_char()}, "
                                   f"GF showing both suits")
        target = e.second_suit
        if OPENER_FALLBACK and target == op_suit and not e.is_balanced:
            others = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                      if x not in (op_suit, p_last.suit) and e.suit_lengths[x] >= 4]
            target = next((x for x in others if p_last.level == 1
                           and _BID_RANK[x] > _BID_RANK[p_last.suit]),
                          next((x for x in others if _BID_RANK[x] < _BID_RANK[op_suit]),
                               others[0] if others else None))
        if target is not None and target != op_suit:
            if (p_last.level == 1
                    and _BID_RANK[target] > _BID_RANK[p_last.suit]
                    and _BID_RANK[target] > _BID_RANK[op_suit]
                    and _BID_RANK[target] < _BID_RANK[Suit.NOTRUMP]):
                return bid(1, target,
                           why=f"1{target.to_char()}: 4+ side suit "
                               f"shown at 1-level")
            if (_BID_RANK[target] > _BID_RANK[op_suit] and e.hcp >= _REVERSE_MIN
                    and not (OPENER_FALLBACK and e.is_balanced and e.hcp >= 18)):
                return bid(2, target, why=f"Reverse ({_REVERSE_MIN}+ HCP)")
            if (D1_NT_REBID and op_suit == Suit.DIAMONDS and target == Suit.CLUBS
                    and p_last.level == 1 and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                    and not state.opp_overcalled and min(e.suit_lengths.values()) >= 2
                    and e.hcp <= 15
                    and e.suit_lengths[Suit.DIAMONDS] <= (4 if _strong_club(system) else 5)):
                if p_last.suit == Suit.HEARTS and e.suit_lengths[Suit.SPADES] >= 4:
                    return bid(1, Suit.SPADES, why="1S: four spades, balanced with clubs")
                return bid(1, Suit.NOTRUMP,
                           why=f"1NT: balanced with four clubs ({e.hcp} HCP)")
            if _BID_RANK[target] < _BID_RANK[op_suit]:
                return bid(2, target, why="Second suit")
        if e.is_balanced or e.is_semi_balanced:
            j_lo, j_hi = system.jump_rebid_two_nt_range if system is not None else (18, 19)
            if e.hcp > j_hi:
                return bid(3, Suit.NOTRUMP,
                           why=f"3NT jump rebid ({j_hi + 1}+ HCP balanced)")
            if e.hcp >= j_lo:
                return bid(2, Suit.NOTRUMP,
                           why=f"2NT jump rebid ({j_lo}-{j_hi} HCP balanced)")
            if (system is not None and system.one_nt_max_hcp <= 14
                    and e.hcp < system.rebid_one_nt_range[0]
                    and e.suit_lengths[op_suit] >= 5):
                cand = bid(2, op_suit, why=f"2{op_suit.to_char()}: five-card suit, "
                                           f"{e.hcp} HCP (1NT rebid would show "
                                           f"{system.rebid_one_nt_range[0]}-"
                                           f"{system.rebid_one_nt_range[1]})")
                if _is_legal_bid(cand, state):
                    return cand
            if 12 <= e.hcp <= 14:
                return bid(1, Suit.NOTRUMP, why="12-14 balanced")
            if 15 <= e.hcp <= 17:
                return bid(1, Suit.NOTRUMP,
                           why="15-17 balanced (5cM 5-3-3-2 path)")
        if 12 <= e.hcp <= (_REVERSE_MIN if OPENER_FALLBACK else 15) - 1 and p_last.level == 1:
            return bid(1, Suit.NOTRUMP,
                       why=f"Best-lie 1NT rebid ({e.hcp} HCP, awkward 5-4-2-2-ish shape)")
        return passb()

    if (op_suit in (Suit.HEARTS, Suit.SPADES)
            and p_last.level == 2 and p_last.suit == Suit.NOTRUMP
            and len(state.partner_bids) == 1
            and len(state.my_bids) == 1
            and not state.opp_overcalled):
        if P_2NT_LIMIT_ANS and system is not None and system.has("resp.major.2nt_three_card_raise"):
            bal = e.is_balanced or e.is_semi_balanced
            if (e.suit_lengths[op_suit] >= 6 or e.hcp >= 13
                    or (not bal and e.hcp >= 12)):
                return bid(4, op_suit, why=f"Limit 2NT: 4{op_suit.to_char()}, accept the limit raise")
            return bid(3, op_suit, why=f"Limit 2NT: 3{op_suit.to_char()} sign-off, minimum")
        for short in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
            if short == op_suit:
                continue
            if e.suit_lengths[short] <= 1:
                return bid(3, short, alert=True, why="Jacoby 2NT: shortness")
        if e.hcp >= 18:
            return bid(3, Suit.NOTRUMP, why="J2NT: 18+ extras, balanced")
        if e.hcp >= 16:
            return bid(3, op_suit, why="J2NT: 16-17 extras, no shortness")
        return bid(4, op_suit, why="J2NT: minimum, no shortness")

    if (p_last.alert and p_last.level >= 3
            and p_last.suit is not None and p_last.suit != op_suit
            and op_suit in (Suit.HEARTS, Suit.SPADES)):
        splinter_suit = p_last.suit
        useful_hcp = sum(e.suit_hcp[s] for s in
                         (Suit.SPADES, Suit.HEARTS,
                          Suit.DIAMONDS, Suit.CLUBS)
                         if s != splinter_suit) + (4 if e.has_ace.get(splinter_suit) else 0)
        slam_qualified = (
            (e.playing_tricks >= 6.0 and useful_hcp >= 14)
            or (e.losers <= 5 and e.controls >= 4)
            or (e.hcp >= 15 and e.controls >= 6)
        )
        if slam_qualified:
            cuebid = _maybe_initiate_cuebid(state, e, trump=op_suit)
            if cuebid is not None:
                return cuebid
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC after splinter ({useful_hcp} useful "
                           f"HCP outside {splinter_suit.to_char()}, "
                           f"{e.playing_tricks:.1f} PT)")
        return bid(4, op_suit, why="Sign off after splinter")
    if (p_last.alert and p_last.level >= 3
            and p_last.suit is not None and p_last.suit != op_suit
            and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
            and not (CUE_TRY_FIX and len([b_ for b_ in state.partner_bids if not b_.is_pass]) > 1)):
        partner_suit = p_last.suit
        if e.suit_lengths.get(partner_suit, 0) >= 4:
            if e.hcp >= 14:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC after partner's jump-shift "
                               f"{partner_suit.to_char()} (slam)")
            return bid(4, partner_suit,
                       why=f"4{partner_suit.to_char()}: 4-card "
                           f"support after jump-shift (game)")
        if e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why="3NT: balanced after partner's "
                           "jump-shift (game)")
        if e.suit_lengths.get(op_suit, 0) >= 6:
            return bid(4, op_suit,
                       why=f"4{op_suit.to_char()}: 6+ own suit "
                           f"after partner's jump-shift")
        return bid(3, Suit.NOTRUMP,
                   why="3NT: no clear bid after partner's "
                       "jump-shift")

    opp_3level_preempt = any(
        b.level >= 3 and b.suit is not None and b.suit != Suit.NOTRUMP
        and b.suit != p_last.suit
        for b in (state.rho_bids + state.lho_bids))
    if (p_last.level == 3
            and p_last.suit is not None
            and p_last.suit in (Suit.HEARTS, Suit.SPADES)
            and p_last.suit != op_suit
            and p_last.suit not in state.suit_bid_by_me
            and state.suit_bid_by_partner.count(p_last.suit) == 1
            and not _partner_is_passed_hand(state)
            and not (state.my_bids and state.my_bids[-1].is_double)
            and opp_3level_preempt):
        new_major = p_last.suit
        if e.suit_lengths.get(new_major, 0) >= 2:
            return bid(4, new_major,
                       why=f"4{new_major.to_char()}: support partner's "
                           "forcing 3-level overcall")
        if e.is_balanced and e.hcp >= 12:
            return bid(3, Suit.NOTRUMP,
                       why="3NT after partner's 3-level forcing")
        return bid(4, new_major,
                   why=f"4{new_major.to_char()}: token raise of forcing 3M")

    if p_last.level == 2 and p_last.suit is not None and p_last.suit != Suit.NOTRUMP:
        def _legal_two(s: Suit) -> bool:
            return _BID_RANK[s] > _BID_RANK[p_last.suit]
        if (D2C_MAJOR and op_suit == Suit.DIAMONDS and p_last.suit == Suit.CLUBS
                and len(state.my_bids) == 1 and len(state.partner_bids) == 1
                and not any(not b_.is_pass for b_ in state.lho_bids + state.rho_bids)):
            need = 13 if _strong_club(system) else 14
            h, s = e.suit_lengths[Suit.HEARTS], e.suit_lengths[Suit.SPADES]
            if h >= 4 and (e.hcp >= need or h >= 5) and h >= s:
                return bid(2, Suit.HEARTS, why=f"2H: four+ hearts after 1D-2C ({need}+ HCP or five)")
            if s >= 4 and (e.hcp >= need or s >= 5) and h <= 3:
                return bid(2, Suit.SPADES, why=f"2S: four+ spades after 1D-2C ({need}+ HCP or five)")
        if e.suit_lengths[op_suit] >= 6:
            if _legal_two(op_suit):
                return bid(2, op_suit, why="6-card opener suit rebid")
            return bid(3, op_suit, why="6-card opener suit rebid (3-level forced)")
        mine_nb = [b for b in state.my_bids if not b.is_pass and not b.is_double]
        pa_nb = [b for b in state.partner_bids if not b.is_pass and not b.is_double]
        if (OPENER_SIGNOFF_PASS and len(mine_nb) >= 2 and len(pa_nb) >= 2
                and e.hcp <= 16 and pa_nb[0].suit not in (None, Suit.NOTRUMP)
                and pa_nb[0].level == 1
                and (mine_nb[-1].level == 1 and mine_nb[-1].suit == Suit.NOTRUMP
                     or mine_nb[-1].level == 2 and mine_nb[-1].suit not in (None, Suit.NOTRUMP)
                     and _BID_RANK[mine_nb[-1].suit] <= _BID_RANK[mine_nb[0].suit])
                and (p_last.suit == pa_nb[0].suit
                     or (mine_nb[-1].level == 1 and mine_nb[-1].suit == Suit.NOTRUMP
                         and _BID_RANK[p_last.suit] < _BID_RANK[pa_nb[0].suit]
                         and p_last.suit not in state.suit_bid_by_me))):
            return passb(why=f"Pass partner's 2{p_last.suit.to_char()} sign-off")
        if (OPENER_21_REBID and len(mine_nb) == 2 and len(pa_nb) == 2
                and pa_nb[0].level == 1 and pa_nb[0].suit == Suit.NOTRUMP
                and p_last.suit not in state.suit_bid_by_me and e.hcp <= 16
                and e.suit_lengths[op_suit] <= 5):
            return passb(why=f"Pass partner's 2{p_last.suit.to_char()} after the 1NT answer")
        p_passed = any(s_ == state.seat.partner() and b_.is_pass for s_, b_ in
                       state.bids[:next((i for i, (s_, b_) in enumerate(state.bids)
                                         if s_ == state.seat.partner() and not b_.is_pass), 0)])
        if (OPENER_21_REBID and len(mine_nb) == 1 and len(pa_nb) == 1
                and not state.suit_bid_by_opps and op_suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths[op_suit] == 5
                and not (OPENER_21_GF and (p_passed or getattr(system, "name", "")
                                           not in ("TwoOverOne", "Precision90M")))):
            if e.suit_lengths.get(p_last.suit, 0) >= 4 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS):
                return bid(3, p_last.suit, why=f"Raise partner's 2/1 {p_last.suit.to_char()}: four trumps")
            if p_last.suit == Suit.HEARTS and e.suit_lengths.get(Suit.HEARTS, 0) >= 3:
                return bid(3, Suit.HEARTS, why="Raise partner's 2/1 H: three trumps")
            if e.is_balanced and _is_legal_bid(bid(2, Suit.NOTRUMP), state):
                return bid(2, Suit.NOTRUMP, why=f"2NT: 5-3-3-2 after the 2/1 ({e.hcp} HCP)")
        if (e.second_suit is not None
                and _BID_RANK[e.second_suit] < _BID_RANK[op_suit]
                and _legal_two(e.second_suit)):
            return bid(2, e.second_suit, why="Second suit (2-level)")
        if (e.second_suit is not None
                and _BID_RANK[e.second_suit] > _BID_RANK[op_suit]
                and _BID_RANK[e.second_suit] < _BID_RANK[Suit.NOTRUMP]
                and _legal_two(e.second_suit)
                and e.suit_lengths[e.second_suit] >= 4
                and e.hcp >= 17):
            return bid(2, e.second_suit,
                       why=f"Reverse 2{e.second_suit.to_char()} "
                           f"(17+ HCP, 4+{e.second_suit.to_char()} "
                           f"after 2/1 GF response)")
        if COMP_SHOW_MAJOR and state.opp_overcalled and op_suit in (Suit.CLUBS, Suit.DIAMONDS):
            for M in (Suit.SPADES, Suit.HEARTS):
                if (e.suit_lengths[M] >= 4 and M not in state.suit_bid_by_opps
                        and M not in state.suit_bid_by_partner and _legal_two(M)):
                    return bid(2, M, why=f"2{M.to_char()}: four-card major in competition")
        if e.suit_lengths[op_suit] >= 5:
            if _legal_two(op_suit):
                return bid(2, op_suit,
                           why=f"Rebid 5+{op_suit.to_char()} (2/1 GF)")
            if (RB_MINOR_2NT and op_suit in (Suit.CLUBS, Suit.DIAMONDS)
                    and e.suit_lengths[op_suit] == 5 and len(mine_nb) >= 2
                    and not state.opp_overcalled
                    and not any(b_.suit in (Suit.CLUBS, Suit.DIAMONDS) and b_.suit != op_suit
                                and e.suit_lengths[b_.suit] >= 5 for b_ in mine_nb)):
                r2 = mine_nb[1]
                reverse = (r2.level == 2 and r2.suit not in (None, Suit.NOTRUMP)
                           and _BID_RANK[r2.suit] > _BID_RANK[op_suit])
                ours = set(state.suit_bid_by_me) | {b_.suit for b_ in pa_nb[:-1]}
                if (reverse or p_last.suit not in ours) and _is_legal_bid(bid(2, Suit.NOTRUMP), state):
                    return bid(2, Suit.NOTRUMP,
                               why=f"2NT: five {op_suit.to_char()} already shown, forcing auction")
            if (OPENER_PASS_REBID and op_suit in (Suit.HEARTS, Suit.SPADES)
                    and len(pa_nb) >= 2 and pa_nb[0].level == 1
                    and pa_nb[0].suit not in (None, Suit.NOTRUMP)
                    and p_last.suit == pa_nb[0].suit and p_last.level == 2
                    and e.hcp <= 15 and e.suit_lengths[op_suit] <= 6
                    and e.suit_lengths[p_last.suit] <= 2):
                return passb(why=f"Pass partner's 2{p_last.suit.to_char()} rebid: minimum, no fit")
            return bid(3, op_suit,
                       why=f"Rebid 5+{op_suit.to_char()} at 3-level")
        if e.is_balanced:
            if PREC_LIMITED_PASS and _strong_club(system):
                pa_nb = [b_ for b_ in state.partner_bids if not b_.is_pass and not b_.is_double]
                repeat = len(pa_nb) >= 2 and p_last.suit == pa_nb[0].suit
                jump = (len(pa_nb) == 1 and p_last.level == 2
                        and _BID_RANK[p_last.suit] > _BID_RANK[op_suit])
                contested = state.opp_overcalled
                if repeat or jump or contested:
                    return passb(why=f"Pass partner's non-forcing 2{p_last.suit.to_char()} "
                                     f"(Precision limited opening)")
            if LIMITED_PASS_21 and not _strong_club(system):
                pa_nb = [b_ for b_ in state.partner_bids if not b_.is_pass and not b_.is_double]
                repeat = (len(pa_nb) >= 2 and p_last.suit == pa_nb[0].suit
                          and p_last.level == 2)
                first_call = next(((s_, b_) for s_, b_ in state.bids
                                   if s_ == state.seat.partner()), None)
                passed_hand = first_call is not None and first_call[1].is_pass
                simple_new = (len(pa_nb) == 1 and p_last.level == 2
                              and _BID_RANK[p_last.suit] < _BID_RANK[op_suit])
                if (repeat and e.hcp <= 15) or (passed_hand and simple_new and e.hcp <= 14):
                    return passb(why=f"Pass partner's 2{p_last.suit.to_char()}: not forcing "
                                     f"({'a rebid of the suit' if repeat else 'a passed hand'})")
            if (FSF_OPENER and len(mine_nb) == 2 and len(pa_nb) == 2
                    and pa_nb[0].level == 1 and pa_nb[0].suit in (Suit.HEARTS, Suit.SPADES)
                    and not state.opp_overcalled):
                M = pa_nb[0].suit
                if p_last.suit == mine_nb[-1].suit and e.hcp <= 15:
                    return passb(why=f"Pass partner's raise to 2{p_last.suit.to_char()}")
                if (p_last.suit not in state.suit_bid_by_me and p_last.suit != M
                        and _legal_two(M)
                        and (e.suit_lengths.get(M, 0) >= 3
                             or (e.suit_lengths.get(M, 0) == 2 and e.suit_hcp.get(M, 0) >= 2
                                 and not _has_stopper(e, p_last.suit)))):
                    return bid(2, M, why=f"2{M.to_char()}: partner's major after the fourth suit "
                                         f"({e.suit_lengths.get(M, 0)} cards)")
            return bid(2, Suit.NOTRUMP, why="2NT (balanced rebid in 2/1)")
        if (e.second_suit is not None
                and _BID_RANK[e.second_suit] > _BID_RANK[op_suit]
                and e.hcp >= 17):
            return bid(3, e.second_suit,
                       why="Reverse / 3-level second suit (17+ HCP)")
        if (RB_RAISE4 and p_last.level == 2 and p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(p_last.suit, 0) >= 4 and not p_last.alert):
            c = bid(3, p_last.suit, why=f"3{p_last.suit.to_char()}: four-card support "
                                        f"for partner's {p_last.suit.to_char()}")
            if _is_legal_bid(c, state):
                return c
        return bid(3, op_suit, why="Rebid (constructive)")

    if (len(state.my_bids) >= 2
            and state.my_bids[-1].level == 2
            and state.my_bids[-1].suit is not None
            and state.my_bids[-1].suit != Suit.NOTRUMP
            and state.my_bids[-1].suit != op_suit
            and p_last.level == 3
            and p_last.suit == op_suit
            and op_suit in (Suit.HEARTS, Suit.SPADES)
            and hcp >= 16):
        cuebid = _maybe_initiate_cuebid(state, e, trump=op_suit)
        if cuebid is not None:
            return cuebid
        return bid(4, Suit.NOTRUMP, alert=True,
                   why=f"RKC after my reverse + partner's "
                       f"3{op_suit.to_char()} trump set "
                       f"({hcp} HCP, slam zone)")

    if (len(state.my_bids) >= 2
            and state.my_bids[-1].level == 2
            and state.my_bids[-1].suit is not None
            and state.my_bids[-1].suit != Suit.NOTRUMP
            and state.my_bids[-1].suit != op_suit
            and p_last.level == 3
            and p_last.suit == state.my_bids[-1].suit
            and state.my_bids[-1].suit not in state.suit_bid_by_partner[:-1]
            and not any(s_ not in (state.seat, state.seat.partner())
                        and not b_.is_pass for s_, b_ in state.bids[-3:])):
        second = state.my_bids[-1].suit
        if second in (Suit.HEARTS, Suit.SPADES) and hcp >= 13:
            return bid(4, second,
                       why=f"4{second.to_char()}: accept preference "
                           f"invite (13+ HCP, partner pref. to 2nd "
                           f"suit)")
        if second in (Suit.CLUBS, Suit.DIAMONDS) and hcp >= 14 and e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why="3NT: 14+ balanced, minor preference invite")

    return passb()

RESP2_1C = os.environ.get("BIQ_RESP2_1C", "1") == "1"


def _prec_1c_resp2(state, e: HandEval) -> Optional[Bid]:
    op = state.opening_bid
    if (op is None or op.level != 1 or op.suit != Suit.CLUBS
            or state.opener_seat != state.seat.partner()
            or len(state.my_bids) != 1 or len(state.partner_bids) != 2
            or any(not b.is_pass for b in
                   list(state.rho_bids) + list(state.lho_bids))):
        return None
    a, r = state.my_bids[0], state.partner_bids[1]
    if a.is_pass or a.is_double or a.is_redouble or a.suit is None:
        return None
    if (a.level, a.suit) not in ((1, Suit.HEARTS), (1, Suit.SPADES), (1, Suit.NOTRUMP),
                                 (2, Suit.CLUBS), (2, Suit.DIAMONDS)):
        return None
    if r.is_pass or r.is_double or r.is_redouble or r.suit is None:
        return None
    if r.level != 2 or r.suit == Suit.NOTRUMP:
        return None
    L = e.suit_lengths
    bal = a.suit == Suit.NOTRUMP
    tag = f"Precision 1C-{a.level}{a.suit.to_char() if a.suit != Suit.NOTRUMP else 'NT'}" \
          f"-2{r.suit.to_char()}"

    def ok(b):
        return b if _is_legal_bid(b, state) else None

    if not bal and r.suit == a.suit:
        if L.get(a.suit, 0) >= 6:
            return ok(bid(3, a.suit, why=f"{tag}: six-card suit"))
        return ok(bid(2, Suit.NOTRUMP, why=f"{tag}: five-card suit, waiting"))
    is_major = r.suit in (Suit.HEARTS, Suit.SPADES)
    need = 3 if (bal or a.level == 1 or not is_major) else 4
    if bal and r.suit == Suit.SPADES and (r.explanation or "") != _FIVE_SPADES_1C1H:
        need = 4
    if is_major and L.get(r.suit, 0) >= need:
        lvl = 4 if (bal and r.suit == Suit.SPADES and e.hcp <= 11) else 3
        return ok(bid(lvl, r.suit, why=f"{tag}: support, trumps agreed"))
    for m in (Suit.HEARTS, Suit.SPADES):
        if m not in (a.suit, r.suit) and L.get(m, 0) >= 4:
            b = ok(bid(2, m, why=f"{tag}: four {m.to_char()}"))
            if b is not None:
                return b
    if not is_major and L.get(r.suit, 0) >= 3:
        return ok(bid(3, r.suit, why=f"{tag}: support, trumps agreed"))
    if not bal and L.get(a.suit, 0) >= 6:
        for lvl in (2, 3):
            b = ok(bid(lvl, a.suit, why=f"{tag}: six-card suit"))
            if b is not None:
                return b
    if not bal:
        for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
            if s not in (a.suit, r.suit) and L.get(s, 0) >= 4:
                for lvl in (2, 3):
                    b = ok(bid(lvl, s, why=f"{tag}: second suit"))
                    if b is not None:
                        return b
    return ok(bid(2, Suit.NOTRUMP, why=f"{tag}: no fit, waiting"))


def _prec_1c1d_resp2(state, e: HandEval) -> Optional[Bid]:
    op = state.opening_bid
    if (not P1C1D_CONT or op is None or op.level != 1 or op.suit != Suit.CLUBS
            or state.opener_seat != state.seat.partner()
            or len(state.my_bids) != 1 or len(state.partner_bids) != 2
            or any(not b.is_pass for b in list(state.rho_bids) + list(state.lho_bids))):
        return None
    a, r = state.my_bids[0], state.partner_bids[1]
    if not (a.level == 1 and a.suit == Suit.DIAMONDS):
        return None
    L = e.suit_lengths
    if (r.level == 1 and r.suit in (Suit.HEARTS, Suit.SPADES) and not r.alert
            and not r.is_double and not r.is_redouble):
        tag = f"Precision 1C-1D-1{r.suit.to_char()}"
        if L.get(r.suit, 0) >= 4:
            return bid(3 if e.hcp >= 7 else 2, r.suit, why=f"{tag}: four-card support")
        if r.suit == Suit.HEARTS and L.get(Suit.SPADES, 0) >= 4:
            return bid(1, Suit.SPADES, why=f"{tag}: four spades")
        for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if x != r.suit and L.get(x, 0) >= 6 and e.hcp >= 5:
                c = bid(2, x, why=f"{tag}: six-card {x.to_char()}")
                if _is_legal_bid(c, state):
                    return c
        if (P1C1D_1S_NT and P1C1D_NT_READ and r.suit == Suit.SPADES and e.hcp <= 5
                and L.get(Suit.SPADES, 0) <= 3):
            return bid(1, Suit.NOTRUMP, why=f"{tag}: 1NT, 0-5 HCP and no four spades (1S is forcing)")
        return None
    if (r.is_pass or r.is_double or r.is_redouble or r.level != 2
            or r.suit not in (Suit.CLUBS, Suit.DIAMONDS) or r.alert):
        return None
    if e.hcp <= 3:
        return passb(why=f"Precision 1C-1D-2{r.suit.to_char()}: nothing to add")
    if L.get(r.suit, 0) <= 1 and any(L.get(m, 0) >= 6 for m in (Suit.CLUBS, Suit.DIAMONDS)):
        return passb(why=f"Precision 1C-1D-2{r.suit.to_char()}: misfit, long minor")
    tag = f"Precision 1C-1D-2{r.suit.to_char()}"
    if (L.get(r.suit, 0) >= 4 and e.hcp <= 5
            and not any(L.get(m, 0) >= 5 for m in (Suit.HEARTS, Suit.SPADES))):
        return passb(why=f"{tag}: support, nothing else (T93.K5.J87.T9862)")
    if r.suit == Suit.DIAMONDS:
        for m in (Suit.SPADES, Suit.HEARTS):
            if L.get(m, 0) >= 4:
                return bid(2, m, why=f"{tag}: four {m.to_char()}")
        if e.is_balanced or e.is_semi_balanced:
            return bid(2, Suit.NOTRUMP, why=f"{tag}: balanced, no major")
        return None
    for m in (Suit.SPADES, Suit.HEARTS):
        if L.get(m, 0) >= 5:
            return bid(2, m, why=f"{tag}: five {m.to_char()}")
    return bid(2, Suit.DIAMONDS, why=f"{tag}: waiting")


def _responder_rebid(state, e: HandEval, system) -> Bid:
    if not state.partner_bids or len(state.partner_bids) < 2:
        return passb()

    op = state.opening_bid
    p_last = state.partner_bids[-1]

    if (op.suit == Suit.NOTRUMP and op.level == 1
            and len(state.my_bids) == 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit == Suit.NOTRUMP
            and p_last.level == 3 and p_last.suit == Suit.CLUBS
            and state.last_non_pass is not None
            and state.last_non_pass[0] == state.seat.partner()):
        opp = set(state.suit_bid_by_opps)
        best = max((s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                Suit.CLUBS) if s not in opp),
                   key=lambda s: (e.suit_lengths.get(s, 0), -_BID_RANK[s]))
        if best == Suit.CLUBS:
            return passb(why="Lebensohl: pass 3C, clubs is my suit")
        return bid(3, best, why=f"Lebensohl: sign off in 3{best.to_char()}")

    if op.suit == Suit.NOTRUMP and op.level == 1 and len(state.my_bids) >= 1:
        my_first = state.my_bids[0]
        if my_first.level == 2 and my_first.suit == Suit.CLUBS:
            return _stayman_responder_rebid(state, e, p_last, system)

    if (INVITE_1M1N2M and op.level == 1 and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) == 1 and state.my_bids[0].level == 1
            and state.my_bids[0].suit == Suit.NOTRUMP
            and len(state.partner_bids) == 2
            and p_last.level == 2 and p_last.suit == op.suit
            and not any(not b.is_pass for b in
                        list(state.rho_bids) + list(state.lho_bids))
            and e.suit_lengths.get(op.suit, 0) >= 2):
        if GAME_1M1N2M and e.suit_lengths.get(op.suit, 0) >= 3:
            if e.hcp >= 11 or (e.hcp >= 8 and (e.singletons or e.voids)):
                return bid(4, op.suit, why=f"4{op.suit.to_char()}: three trumps opposite "
                                           f"a six-card major ({e.hcp} HCP)")
            return passb(why=f"Pass 2{op.suit.to_char()}: three trumps, {e.hcp} HCP, no shortness")
        if e.hcp >= 13:
            return bid(4, op.suit, why=f"4{op.suit.to_char()}: 13+ opposite "
                                       f"a six-card major")
        if e.hcp >= 11:
            return bid(3, op.suit, why=f"3{op.suit.to_char()}: 11-12 with "
                                       f"support, invitational")

    if (SLAM_PREC_1C and _strong_club(system)
            and op.level == 1 and op.suit == Suit.CLUBS
            and len(state.my_bids) == 1 and state.my_bids[0].level == 1
            and state.my_bids[0].suit == Suit.NOTRUMP
            and len(state.partner_bids) == 2
            and p_last.level == 3
            and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and not any(not b.is_pass for b in
                        list(state.rho_bids) + list(state.lho_bids))):
        if e.suit_lengths.get(p_last.suit, 0) >= 3:
            return bid(4, p_last.suit,
                       why=f"Precision 1C-1NT-3{p_last.suit.to_char()}: "
                           f"three-card support, forcing")
        return bid(3, Suit.NOTRUMP,
                   why=f"Precision 1C-1NT-3{p_last.suit.to_char()}: "
                       f"no fit, 3NT")

    if RESP2_1C and _strong_club(system):
        r = _prec_1c_resp2(state, e)
        if r is not None:
            return r
    if _strong_club(system):
        r = _prec_1c1d_resp2(state, e)
        if r is not None:
            return r

    if (system.has("open.kokish")
            and op.level == 1 and op.suit == Suit.CLUBS
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit == Suit.DIAMONDS
            and p_last.level == 2 and p_last.suit == Suit.HEARTS):
        return bid(2, Suit.SPADES, alert=True,
                   why="Kokish forced relay (asks opener: real hearts "
                       "or 22-23 balanced?)")

    if (op.level == 2 and op.suit == Suit.DIAMONDS
            and any(k.startswith("open.2d.three_suiter") for k in system.raw_rules)
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit == Suit.NOTRUMP):
        return _precision_2d_relay_followup(state, e, p_last)

    if (op.suit == Suit.NOTRUMP and op.level == 1
            and len(state.my_bids) == 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit in (Suit.DIAMONDS, Suit.HEARTS)):
        major = (Suit.HEARTS if state.my_bids[0].suit == Suit.DIAMONDS
                 else Suit.SPADES)
        mlen = e.suit_lengths.get(major, 0)
        if mlen >= 5 and p_last.suit == major and p_last.level == 3:
            if e.hcp >= 15:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC after super-accept ({e.hcp} HCP)")
            comp = XFER_COMP_3M and _opps_bid_since(state, state.my_bids[0])
            if e.hcp >= (8 if SUPERACC_8 and (mlen <= 5 or comp) else 4):
                return bid(4, major, why=f"4{major.to_char()}: game after "
                                         f"super-accept")
            return passb(why="Weak: pass the super-accept")
        if mlen >= 5 and p_last.suit == major:
            hcp = e.hcp
            if hcp <= 7:
                return passb(why=f"Transfer signoff in {major.to_char()} (weak)")
            if mlen == 5 and _nt_top_inv_game(state, hcp, system):
                return bid(3, Suit.NOTRUMP,
                           why=f"Transfer then game (5 major, choice of games; {hcp} HCP)")
            if hcp <= 9:
                return (bid(3, major, why="Transfer then invite (6+ major)")
                        if mlen >= 6 else
                        bid(2, Suit.NOTRUMP, why="Transfer then invite (5 major)"))
            if hcp >= 16:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"Transfer then quant slam-try ({hcp} HCP)")
            return (bid(4, major, why="Transfer then game (6+ major)")
                    if mlen >= 6 else
                    bid(3, Suit.NOTRUMP,
                        why="Transfer then game (5 major, choice of games)"))

    if (op.level == 1 and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit == Suit.NOTRUMP
            and not state.opp_overcalled
            and not (p_last.is_pass or p_last.is_double or p_last.is_redouble)
            and p_last.suit is not None):
        trump = op.suit
        short_suit = None
        if p_last.suit == Suit.NOTRUMP and p_last.level == 3:
            opener_min = 18
        elif p_last.suit == trump and p_last.level == 3:
            opener_min = 16
        elif p_last.level == 3 and p_last.suit != trump:
            opener_min = 12
            short_suit = p_last.suit
        else:
            opener_min = 12
        combined = e.hcp + opener_min
        short_fits = (short_suit is not None
                      and e.suit_lengths.get(short_suit, 0) >= 3
                      and e.suit_hcp.get(short_suit, 0) <= 3)
        if (not _slam_already_explored(state)
                and (combined >= 30 or (short_fits and combined >= 28)
                     or (JACOBY_RKC and opener_min == 12
                         and combined >= (27 if short_suit is not None else 28)))):
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"Jacoby 2NT slam-try: RKC ({e.hcp}+{opener_min} "
                           f"combined, trump {trump.to_char()})")
        if (JACOBY_3M_RESP and JACOBY_3M_OPENER and short_suit is not None and e.hcp >= 14
                and len([b_ for b_ in state.my_bids if not b_.is_pass]) == 1
                and len([b_ for b_ in state.partner_bids if not b_.is_pass]) == 2
                and system.has("resp.major.jacoby_2nt")
                and not system.has("resp.major.2nt_three_card_raise")
                and _jacoby_uncontested(state)
                and not any(b_.is_pass for b_ in state.my_bids)):
            return bid(3, trump, why=f"3{trump.to_char()}: slam interest over partner's "
                                     f"shortness ({e.hcp} HCP)")
        if p_last.suit == trump and p_last.level >= 4:
            return passb(why=f"Jacoby 2NT: accept 4{trump.to_char()} sign-off")
        if (P2NT_LIMIT and system.has("resp.major.2nt_three_card_raise")
                and p_last.suit == trump and p_last.level == 3 and e.hcp <= 11):
            return passb(why=f"Limit 2NT: pass opener's 3{trump.to_char()} sign-off ({e.hcp} HCP)")
        return bid(4, trump,
                   why=f"Jacoby 2NT: sign off in 4{trump.to_char()} game")

    r = _generic_responder_rebid(state, e, p_last, system)
    if r.is_pass:
        net = _game_values_net(state, e, system)
        if net is not None:
            return net
        if not r.explanation:
            st = _stayman_2nt_game(state, e, system) or _xfer_4c_4m(state, e, system)
            if st is not None:
                return st
    return r


def _partner_suit_lengths(state: AuctionState, system) -> dict:
    out: dict = {}
    five_cm = getattr(system, "one_major_card_min", 5) >= 5 if system else True
    partner = state.seat.partner()
    first = True
    for s, b in state.bids:
        if s != partner or b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.suit is None or b.suit == Suit.NOTRUMP:
            first = False
            continue
        if b.suit in out:
            out[b.suit] = min(out[b.suit] + 1, 7)
        elif first and state.opener_seat == partner and b.level == 1:
            out[b.suit] = (5 if (b.suit in (Suit.HEARTS, Suit.SPADES)
                                 and five_cm) else
                           3 if b.suit in (Suit.CLUBS, Suit.DIAMONDS) else 4)
        elif first and b.level >= 2 and state.opener_seat == partner:
            out[b.suit] = 6 if b.level <= 3 else 7
        else:
            out[b.suit] = 4
        first = False
    mine = [b for s, b in state.bids if s == state.seat and not b.is_pass]
    if mine and mine[0].is_double and state.opener_seat == partner:
        for m in (Suit.SPADES, Suit.HEARTS):
            if out.get(m) == 4:
                out[m] = 3
    return out


def _game_values_net(state: AuctionState, e: HandEval, system) -> Optional[Bid]:
    if state.last_non_pass is None or state.last_non_pass[0] != state.seat.partner():
        return None
    lb = state.last_non_pass[1]
    if lb.is_double or lb.is_redouble or lb.suit is None:
        return None
    if _partnership_has_reached_game(state):
        return None
    partner_min = _partner_min_hcp(state, system)
    if partner_min < 10 and state.opener_seat == state.seat.partner():
        return None
    if PM_GAME:
        partner_min = _partner_floor_hcp(state, system)
    lens = _partner_suit_lengths(state, system)
    raised = [s for s in state.suit_bid_by_me
              if s in state.suit_bid_by_partner and s != Suit.NOTRUMP]
    shape = (3 * e.voids + 2 * e.singletons) if raised else 0
    if e.hcp + shape + partner_min < 25:
        return None
    for m in (Suit.HEARTS, Suit.SPADES):
        other = Suit.SPADES if m == Suit.HEARTS else Suit.HEARTS
        if (e.suit_lengths.get(m, 0) >= 6 and e.suit_hcp.get(m, 0) >= 7
                and e.suit_lengths.get(other, 0) <= 1):
            cand = bid(4, m, why=f"4{m.to_char()}: game values, my own "
                                 f"{e.suit_lengths[m]}-card {m.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
    for m in (Suit.SPADES, Suit.HEARTS):
        if e.suit_lengths.get(m, 0) + lens.get(m, 0) >= 8:
            fit_shape = 3 * e.voids + 2 * e.singletons
            if (e.hcp + fit_shape + partner_min >= 32
                    and not _slam_already_explored(state)):
                cand = bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: {m.to_char()} fit, ~{e.hcp + fit_shape + partner_min}"
                               f" combined")
                if _is_legal_bid(cand, state):
                    return cand
            cand = bid(4, m, why=f"4{m.to_char()}: game values "
                                 f"({e.hcp}+{partner_min}) and a "
                                 f"{e.suit_lengths.get(m, 0)}+{lens.get(m, 0)} fit")
            return cand if _is_legal_bid(cand, state) else None
    for m in (Suit.SPADES, Suit.HEARTS):
        if (e.suit_lengths.get(m, 0) >= 6 and e.suit_hcp.get(m, 0) >= 4
                and m in state.suit_bid_by_me):
            cand = bid(4, m, why=f"4{m.to_char()}: game values, "
                                 f"{e.suit_lengths[m]}-card suit")
            return cand if _is_legal_bid(cand, state) else None
    mine = [b for b in state.my_bids if not b.is_pass]
    if (GF_MAJOR and state.opener_seat == state.seat.partner()
            and not state.suit_bid_by_opps and mine and mine[0].level >= 2):
        for m in (Suit.HEARTS, Suit.SPADES):
            if (e.suit_lengths.get(m, 0) >= 4 and m not in state.suit_bid_by_me
                    and m not in state.suit_bid_by_partner
                    and _cheapest_level_over_auction(state, m) == 2):
                return bid(2, m, why=f"2{m.to_char()}: four {m.to_char()}, "
                                     f"game forcing ({e.hcp}+{partner_min})")
        if _our_side_opened_strong_2c(state, system):
            for m in (Suit.HEARTS, Suit.SPADES):
                if (e.suit_lengths.get(m, 0) >= 4 and m not in state.suit_bid_by_me
                        and m not in state.suit_bid_by_partner
                        and _cheapest_level_over_auction(state, m) == 3):
                    cand = bid(3, m, why=f"3{m.to_char()}: four {m.to_char()} "
                                         f"before 3NT (partner's 2C, game forced)")
                    if _is_legal_bid(cand, state):
                        return cand
    if all(_has_stopper(e, s) for s in set(state.suit_bid_by_opps)):
        cand = bid(3, Suit.NOTRUMP, why=f"3NT: game values "
                                        f"({e.hcp}+{partner_min})")
        if _is_legal_bid(cand, state):
            return cand
    for m in raised:
        if m in (Suit.CLUBS, Suit.DIAMONDS):
            cand = bid(5, m, why=f"5{m.to_char()}: game values with a fit "
                                 f"({e.hcp}+{shape} shape+{partner_min})")
            if _is_legal_bid(cand, state):
                return cand
    for m in (Suit.SPADES, Suit.HEARTS):
        if e.suit_lengths.get(m, 0) + lens.get(m, 0) >= 7 and lens.get(m, 0) >= 3:
            cand = bid(4, m, why=f"4{m.to_char()}: game values, "
                                 f"{e.suit_lengths.get(m, 0)}+{lens.get(m, 0)} "
                                 f"fit, no stopper for 3NT")
            return cand if _is_legal_bid(cand, state) else None
    return None


def _precision_2d_relay_followup(state, e: HandEval, p_last: Bid) -> Bid:
    sp = e.suit_lengths[Suit.SPADES]
    hr = e.suit_lengths[Suit.HEARTS]
    hcp = e.hcp

    if p_last.level == 4 and p_last.suit == Suit.CLUBS:
        if sp >= 4:
            return bid(4, Suit.SPADES,
                       why=f"After max-club show: {sp} spades")
        if hr >= 4:
            return bid(4, Suit.HEARTS,
                       why=f"After max-club show: {hr} hearts")
        if sp >= 3 and sp >= hr:
            return bid(4, Suit.SPADES,
                       why=f"After max-club show: {sp} spades (4-3 fit)")
        if hr >= 3:
            return bid(4, Suit.HEARTS,
                       why=f"After max-club show: {hr} hearts (4-3 fit)")
        return passb(why="No major fit; pass opener's 4C")

    if p_last.level == 3 and p_last.suit == Suit.NOTRUMP:
        return passb(why="Accept opener's 3NT (max balanced)")

    if p_last.level == 3 and p_last.suit in (Suit.HEARTS, Suit.SPADES):
        major = p_last.suit
        if e.suit_lengths[major] >= 3 and hcp >= 14:
            return bid(4, major,
                       why=f"Game in {major.to_char()}: {hcp} HCP + fit")
        return passb(why=f"Pass opener's 3{major.to_char()} (min)")

    if p_last.level == 3 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS):
        if P2D_GAME_LONG:
            M = Suit.HEARTS if hr > sp else Suit.SPADES
            if (e.suit_lengths[M] >= 4 and hcp >= 12) or e.suit_lengths[M] >= 6:
                return bid(4, M, why=f"Game in {M.to_char()}: {hcp} HCP + "
                                     f"{e.suit_lengths[M]} {M.to_char()}")
            if hr > sp and hr >= 3:
                return bid(3, Suit.HEARTS, why=f"Suggest heart game: {hr} hearts")
        if sp >= 4 and hcp >= 14:
            return bid(4, Suit.SPADES,
                       why=f"Game in spades: {hcp} HCP + {sp} spades")
        if hr >= 4 and hcp >= 14:
            return bid(4, Suit.HEARTS,
                       why=f"Game in hearts: {hcp} HCP + {hr} hearts")
        if sp >= 3:
            return bid(3, Suit.SPADES,
                       why=f"Suggest spade game: {sp} spades")
        if hr >= 3:
            return bid(3, Suit.HEARTS,
                       why=f"Suggest heart game: {hr} hearts")
        return passb(why="No major fit, no game")

    return passb(why="No clear action after 2D relay")


def _stayman_responder_rebid(state, e, opener_rebid: Bid,
                             system=None) -> Bid:
    hcp = e.hcp
    if (opener_rebid.level == 2 and opener_rebid.suit == Suit.NOTRUMP
            and system is not None and not isinstance(system, str)
            and system.has("nt.stayman_2nt_with_both_majors")):
        t = _nt_response_thresholds(system)
        M = (Suit.SPADES if e.suit_lengths[Suit.SPADES] >= e.suit_lengths[Suit.HEARTS]
             else Suit.HEARTS)
        if e.suit_lengths[M] >= 4:
            if hcp >= t["game_lo"]:
                return bid(4, M, why=f"4{M.to_char()}: fit with partner's both majors ({hcp} HCP)")
            if hcp >= t["invite_lo"]:
                return bid(3, M, why=f"3{M.to_char()}: fit, invitational ({hcp} HCP)")
            return passb(why="Pass 2NT: weak (garbage Stayman)")
        if hcp >= t["game_lo"]:
            return bid(3, Suit.NOTRUMP, why="3NT: no major fit")
        return passb(why="Pass 2NT: no major fit, invitational")
    if opener_rebid.suit == Suit.DIAMONDS:
        if hcp <= 7:
            return passb(why="Stayman, no fit, weak — pass 2D? actually 2D is artificial")
        if hcp >= 10 and e.suit_lengths[Suit.SPADES] >= 5 and e.suit_lengths[Suit.HEARTS] == 4:
            return bid(3, Suit.HEARTS, alert=True, why="Smolen: shows 5 spades, 4 hearts")
        if hcp >= 10 and e.suit_lengths[Suit.HEARTS] >= 5 and e.suit_lengths[Suit.SPADES] == 4:
            return bid(3, Suit.SPADES, alert=True, why="Smolen: shows 5 hearts, 4 spades")
        if _nt_top_inv_game(state, hcp, system):
            return bid(3, Suit.NOTRUMP, why=f"To-play game: {hcp} HCP, top of the invitational range")
        if 8 <= hcp <= 9:
            return bid(2, Suit.NOTRUMP, why="Invitational")
        if hcp >= 10:
            return bid(3, Suit.NOTRUMP, why="To-play game")
        return passb()
    if opener_rebid.suit in (Suit.HEARTS, Suit.SPADES):
        major = opener_rebid.suit
        fit = e.suit_lengths.get(major, 0)
        is_smolen_continuation = (
            len(state.my_bids) >= 2
            and state.my_bids[1].level == 3
            and state.my_bids[1].suit in (Suit.HEARTS, Suit.SPADES)
            and opener_rebid.level == 3)
        if fit >= 4 or is_smolen_continuation:
            if is_smolen_continuation and fit < 4:
                fit = e.suit_lengths.get(major, 0)
            is_2nt_opening = (state.opening_bid is not None
                              and state.opening_bid.level == 2
                              and state.opening_bid.suit == Suit.NOTRUMP)
            if is_2nt_opening:
                nt_min = (getattr(system, "two_nt_min_hcp", 20)
                          if system is not None else 20)
            else:
                nt_min = (getattr(system, "one_nt_min_hcp", 15)
                          if system is not None else 15)
            slam_threshold = max(0, 32 - nt_min)
            if is_smolen_continuation:
                slam_threshold = max(0, 32 - nt_min - 5)
            if hcp >= slam_threshold:
                cuebid = _maybe_initiate_cuebid(state, e, trump=major)
                if cuebid is not None:
                    return cuebid
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"Blackwood: slam try, 4-4 "
                               f"{major.to_char()} fit found via "
                               f"Stayman, {hcp} HCP (threshold "
                               f"{slam_threshold} for {nt_min}+ "
                               f"NT)")
            if hcp >= 10:
                return bid(4, major, why="Game in major fit")
            if 8 <= hcp <= 9:
                return bid(3, major, why="Invitational major raise")
            return bid(2, major, why="Sign off")
        if _nt_top_inv_game(state, hcp, system):
            return bid(3, Suit.NOTRUMP, why=f"No fit, game: {hcp} HCP, top of the invitational range")
        if hcp >= 10:
            return bid(3, Suit.NOTRUMP, why="No fit, game values")
        if 8 <= hcp <= 9:
            return bid(2, Suit.NOTRUMP, why="No fit, invitational")
        return passb()
    if (opener_rebid.level == 3 and opener_rebid.suit == Suit.NOTRUMP
            and not _slam_already_explored(state)):
        nt_min = (getattr(system, "one_nt_min_hcp", 15)
                  if system is not None else 15)
        pts = hcp + sum(1 for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                    Suit.CLUBS)
                        if e.suit_lengths.get(s, 0) >= 5
                        and e.suit_hcp.get(s, 0) >= 7)
        if nt_min + pts >= 33:
            return bid(6, Suit.NOTRUMP,
                       why=f"6NT: {pts} points opposite {nt_min}+ NT, no fit")
        if nt_min + pts >= 31:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"Quantitative 4NT: {pts} points opposite "
                           f"{nt_min}+ NT, no fit")
        return passb(why="Opener's 3NT, no slam values")
    return passb()


def _nmf_responder_rebid(state, e, opener_rebid, my_major, system):
    hcp = e.hcp
    other_major = (Suit.SPADES if my_major == Suit.HEARTS else Suit.HEARTS)
    if opener_rebid.suit == my_major:
        if opener_rebid.level == 3:
            return bid(4, my_major, why="NMF: max+fit → game")
        if hcp >= 13:
            return bid(4, my_major, why="NMF accept: 13+ HCP")
        return bid(3, my_major, why="NMF inv: 11-12, 5+ in major, opener min")
    if opener_rebid.suit == other_major and opener_rebid.level == 2:
        if e.suit_lengths.get(other_major, 0) >= 4:
            return bid(4, other_major,
                       why=f"NMF: 4-4 fit in {other_major.to_char()}")
        if hcp >= 12:
            return bid(3, Suit.NOTRUMP, why="NMF: no fit, game values")
        return bid(2, Suit.NOTRUMP, why="NMF: no fit, invitational")
    if opener_rebid.suit == Suit.NOTRUMP:
        if opener_rebid.level == 2:
            if hcp >= 12:
                return bid(3, Suit.NOTRUMP, why="NMF: no fit, game values")
            return passb()
        return passb()
    return passb()

NT_REBID_4M = os.environ.get("BIQ_NT_REBID_4M", "1") == "1"


def _generic_responder_rebid(state, e, opener_rebid, system=None):
    hcp = e.hcp
    op = state.opening_bid

    if (op is not None and op.level == 1
            and opener_rebid is not None and opener_rebid.level == 3
            and opener_rebid.suit == op.suit
            and state.my_bids and state.my_bids[0].level == 1
            and state.my_bids[0].suit not in (None, Suit.NOTRUMP)
            and not _slam_already_explored(state)):
        fit = e.suit_lengths.get(op.suit, 0)
        if hcp >= 8:
            combined = hcp + 16
            if combined >= 33 and fit >= 3:
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: opener jump-rebid + {fit}-card support, "
                               f"{hcp} HCP ({combined}+ combined)")
            if e.is_balanced:
                return bid(3, Suit.NOTRUMP,
                           why=f"3NT: game over opener's jump-rebid ({hcp} HCP)")
            if fit >= 3 and op.suit in (Suit.CLUBS, Suit.DIAMONDS):
                return bid(5, op.suit,
                           why=f"5{op.suit.to_char()}: game raise of opener's "
                               f"jump-rebid ({hcp} HCP)")
            return bid(3, Suit.NOTRUMP,
                       why=f"3NT: forced game over opener's jump-rebid "
                           f"({hcp} HCP)")

    if (op is not None
            and op.level == 1
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) >= 2
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit not in (None, Suit.NOTRUMP,
                                               op.suit)
            and state.my_bids[-1].level == 2
            and state.my_bids[-1].suit == Suit.NOTRUMP
            and opener_rebid.level == 3
            and opener_rebid.suit == op.suit):
        fit = e.suit_lengths.get(op.suit, 0)
        if fit >= 2:
            return bid(4, op.suit,
                       why=f"4{op.suit.to_char()}: preference to "
                           f"opener's 3-times-bid major (2+ support, "
                           f"GF context after 2/1 + 2NT relay)")

    if (op is not None
            and op.level == 2 and op.suit == Suit.NOTRUMP
            and state.my_bids
            and state.my_bids[0].level == 3
            and state.my_bids[0].suit in (Suit.DIAMONDS, Suit.HEARTS)
            and opener_rebid.level == 3
            and opener_rebid.suit in (Suit.HEARTS, Suit.SPADES)):
        transfer_major = opener_rebid.suit
        nt_min = (getattr(system, "two_nt_min_hcp", 20)
                  if system is not None else 20)
        combined_min = hcp + nt_min
        if combined_min >= 37:
            return bid(7, transfer_major,
                       why=f"7{transfer_major.to_char()} count after "
                           f"2NT-transfer: {hcp}+{nt_min}+ ≥ 37 combined")
        if combined_min >= 33:
            if e.suit_lengths.get(transfer_major, 0) >= 6:
                cuebid = _maybe_initiate_cuebid(state, e,
                                                 trump=transfer_major)
                if cuebid is not None:
                    return cuebid
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: 2NT-transfer + 6+{transfer_major.to_char()} "
                               f"+ {hcp} HCP ({combined_min}+ combined)")
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"Quant 4NT: 2NT-transfer + 5+"
                           f"{transfer_major.to_char()} + {hcp} HCP "
                           f"({combined_min}+ combined)")
        if (NT2_XFER_CONT and combined_min >= 24
                and e.suit_lengths.get(transfer_major, 0) == 5
                and min(e.suit_lengths.values()) >= 2):
            cand = bid(3, Suit.NOTRUMP, why=f"3NT: choice of games, five "
                                            f"{transfer_major.to_char()} ({hcp} HCP)")
            if _is_legal_bid(cand, state):
                return cand
        if combined_min >= (24 if NT2_XFER_CONT else 26):
            return bid(4, transfer_major,
                       why=f"4{transfer_major.to_char()}: game after "
                           f"2NT-transfer accept ({hcp} HCP)")

    if (system is not None
            and system.has("resp.major.forcing_1nt")
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit == Suit.NOTRUMP
            and opener_rebid.level == 2
            and opener_rebid.suit == op.suit):
        fit = e.suit_lengths.get(op.suit, 0)
        if fit >= 3:
            if hcp >= 10:
                return bid(4, op.suit,
                           why=f"2/1 forcing-1NT follow-up: "
                               f"4{op.suit.to_char()} game with "
                               f"{hcp} HCP + {fit}-card fit")
            if hcp >= 8:
                return bid(3, op.suit,
                           why=f"2/1 forcing-1NT follow-up: "
                               f"3{op.suit.to_char()} invitational")

    if (system is not None
            and getattr(system, "one_major_card_min", 5) <= 4
            and not system.has("resp.major.forcing_1nt")
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit in (Suit.CLUBS, Suit.DIAMONDS)
            and opener_rebid.level == 2
            and opener_rebid.suit == op.suit):
        fit = e.suit_lengths.get(op.suit, 0)
        if fit >= 3:
            return bid(3, op.suit,
                       why=f"Acol preference: 3{op.suit.to_char()} "
                           f"after natural 2-of-minor + opener's "
                           f"major rebid ({hcp} HCP, "
                           f"{fit}-card fit)")

    if (system is not None
            and system.has("gen.new_minor_forcing")
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and len(state.my_bids) >= 2
            and state.my_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids[0].level == 1):
        my_major = state.my_bids[0].suit
        my_nmf = state.my_bids[1]
        nmf_minor = (Suit.CLUBS if op.suit == Suit.DIAMONDS else Suit.DIAMONDS)
        if (my_nmf.level == 2 and my_nmf.suit == nmf_minor):
            return _nmf_responder_rebid(state, e, opener_rebid,
                                        my_major, system)

    if opener_rebid.level == 1 and opener_rebid.suit == Suit.NOTRUMP:
        rb_lo, rb_hi = (system.rebid_one_nt_range if system is not None
                        and op is not None and op.suit != Suit.NOTRUMP else (12, 14))
        sh = 14 - rb_hi
        if hcp <= 7 + sh:
            return passb()
        nmf_available = (
            system is not None
            and system.has("gen.new_minor_forcing")
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and state.my_bids
            and state.my_bids[-1].level == 1
            and state.my_bids[-1].suit in (Suit.HEARTS, Suit.SPADES)
        )
        myM0 = state.my_bids[-1].suit if state.my_bids else None
        if (RESP_LONG_M and myM0 in (Suit.HEARTS, Suit.SPADES) and len(state.my_bids) == 1
                and not state.opp_overcalled and e.suit_lengths.get(myM0, 0) >= 7
                and 9 <= hcp <= 15):
            cand = bid(4, myM0, why=f"4{myM0.to_char()}: {e.suit_lengths[myM0]}-card suit "
                                    f"opposite the 1NT rebid")
            if _is_legal_bid(cand, state):
                return cand
        if (RESP_6M_GAME and myM0 in (Suit.HEARTS, Suit.SPADES) and len(state.my_bids) == 1
                and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and not state.opp_overcalled and e.suit_lengths.get(myM0, 0) == 6
                and 11 + sh <= hcp <= 15 + sh
                and e.suit_lengths.get(Suit.SPADES if myM0 == Suit.HEARTS else Suit.HEARTS, 0) <= 3):
            cand = bid(4, myM0, why=f"4{myM0.to_char()}: six-card suit and game values opposite "
                                    f"the 1NT rebid")
            if _is_legal_bid(cand, state):
                return cand
        if nmf_available and (
                e.suit_lengths.get(state.my_bids[-1].suit, 0) >= 5
                and hcp >= 11 + sh
                or (e.suit_lengths[Suit.SPADES] >= 4
                    and e.suit_lengths[Suit.HEARTS] >= 4
                    and 11 + sh <= hcp <= 12 + sh)):
            nmf_minor = (Suit.CLUBS if op.suit == Suit.DIAMONDS
                         else Suit.DIAMONDS)
            return bid(2, nmf_minor, alert=True,
                       why=f"New Minor Forcing 2{nmf_minor.to_char()}: "
                           "asks about major fit")
        if 8 + sh <= hcp <= 10 + sh and e.suit_lengths.get(op.suit, 0) >= 5:
            return bid(2, op.suit, why="6-9 rebid in opener's suit (NMF substitute)")
        if hcp == 10 + sh:
            if INV10_PASS:
                return passb(why=f"Pass 1NT: {hcp} HCP opposite {rb_lo}-{rb_hi}, no game")
            return bid(2, Suit.NOTRUMP, why=f"Invitational raise ({hcp} HCP opposite {rb_lo}-{rb_hi})")
        myM = state.my_bids[-1].suit if state.my_bids else None
        if (RESP_LONG_M and myM in (Suit.HEARTS, Suit.SPADES) and len(state.my_bids) == 1
                and not state.opp_overcalled):
            Lm = e.suit_lengths.get(myM, 0)
            if Lm >= 6 and hcp <= 9 + sh:
                cand = bid(2, myM, why=f"2{myM.to_char()}: {Lm}-card suit, sign-off over 1NT")
                if _is_legal_bid(cand, state):
                    return cand
        if hcp <= 9 + sh:
            return passb(why=f"Pass 1NT: {hcp} HCP opposite {rb_lo}-{rb_hi}")
        if hcp + rb_lo >= 32:
            return bid(6, Suit.NOTRUMP,
                       why=f"Slam values opposite {rb_lo}-{rb_hi} NT "
                           f"({hcp}+{rb_lo} ≥ 32)")
        if hcp >= 18 + sh:
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"Quantitative slam invite "
                           f"({hcp} opposite {rb_lo}-{rb_hi})")
        if hcp >= 11 + sh:
            return bid(3, Suit.NOTRUMP, why="Game values (3NT)")
        return passb()

    if opener_rebid.level >= 2 and opener_rebid.suit == Suit.NOTRUMP:
        op2 = state.opening_bid
        if (S2C_3NT_26 and KOKISH_21 and KOKISH_21C and getattr(system, "name", "") == "TwoOverOne"
                and op2 is not None and _is_call(op2, 2, Suit.CLUBS)
                and _is_call(opener_rebid, 3, Suit.NOTRUMP) and len(state.partner_bids) == 2
                and [b_ for b_ in state.my_bids if not b_.is_pass] == [state.my_bids[0]]
                and _is_call(state.my_bids[0], 2, Suit.DIAMONDS) and not state.opp_overcalled):
            if hcp >= 7:
                return bid(6, Suit.NOTRUMP, why=f"6NT: {hcp} opposite 2C-2D-3NT (26+)")
            if hcp >= 5:
                return bid(4, Suit.NOTRUMP, alert=True, why=f"4NT: {hcp} opposite 2C-2D-3NT (26+), quantitative")
        sl = _nt_slam_after_partner_nt(state, e, system)
        if sl is not None:
            return sl
        op_ = state.opening_bid
        if (NT_1C1D2N and opener_rebid.level == 2 and _strong_club(system)
                and op_ is not None and op_.level == 1
                and op_.suit == Suit.CLUBS and state.my_bids
                and state.my_bids[0].level == 1
                and state.my_bids[0].suit == Suit.DIAMONDS
                and (hcp >= 4 or (hcp >= 2 and max(e.suit_lengths.values()) >= 6))):
            return bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} opposite 1C-1D-2NT (20-24)")
        if (NT_REBID_4M and _strong_club(system) and _is_call(opener_rebid, 2, Suit.NOTRUMP)
                and op is not None and op.level == 1 and op.suit in (Suit.HEARTS, Suit.SPADES)
                and state.opener_seat == state.seat.partner() and _uncontested(state)
                and len([b_ for b_ in state.my_bids if not b_.is_pass]) == 1
                and len([b_ for b_ in state.partner_bids if not b_.is_pass]) == 2):
            r1 = [b_ for b_ in state.my_bids if not b_.is_pass][0]
            if (r1.level == 2 and r1.suit not in (None, Suit.NOTRUMP, op.suit)
                    and e.suit_lengths.get(op.suit, 0) >= 4):
                return bid(4, op.suit, why=f"4{op.suit.to_char()}: four-card support for partner's "
                                           f"major over the 2NT rebid")
        if hcp >= 8 and opener_rebid.level == 2:
            return bid(3, Suit.NOTRUMP, why="To-play")
        return passb(why="Partner's NT rebid: no game or slam move")

    if (op is not None and op.suit in (Suit.HEARTS, Suit.SPADES,
                                       Suit.DIAMONDS, Suit.CLUBS)
            and opener_rebid.suit == op.suit and opener_rebid.level == 3
            and state.my_bids and state.my_bids[0].suit == op.suit
            and state.my_bids[0].level == 2
            and op.level == 1):
        idx_mine = next(i for i, (s, b) in enumerate(state.bids)
                        if s == state.seat and not b.is_pass)
        contested = any(s not in (state.seat, state.seat.partner())
                        and not b.is_pass
                        for s, b in state.bids[idx_mine:])
        if contested:
            if (state.last_non_pass is not None
                    and state.last_non_pass[0] != state.seat.partner()):
                if (op.suit in (Suit.HEARTS, Suit.SPADES)
                        and e.suit_lengths.get(op.suit, 0) >= 4 and hcp >= 8):
                    cand = bid(4, op.suit, why=f"4{op.suit.to_char()}: 4 trumps, "
                                               f"top of the raise, compete")
                    if _is_legal_bid(cand, state):
                        return cand
                return passb(why="Let partner's competitive decision stand")
            return passb(why=f"Pass partner's competitive "
                             f"3{op.suit.to_char()}")
        shape = (e.suit_lengths.get(op.suit, 0) >= 4
                 or e.singletons >= 1 or e.voids >= 1)
        if op.suit in (Suit.HEARTS, Suit.SPADES) and (
                hcp >= 7 or (hcp >= 6 and shape)):
            return bid(4, op.suit, why=f"Accept game try: upper range "
                                       f"({hcp} HCP)")
        return passb(why=f"Decline game try: minimum raise ({hcp} HCP)")

    if (opener_rebid.suit is not None and state.suit_bid_by_me
            and opener_rebid.suit == state.suit_bid_by_me[-1]
            and not (op is not None and opener_rebid.suit == op.suit)):
        major = opener_rebid.suit
        if opener_rebid.level == 2 and e.suit_lengths.get(major, 0) >= 4:
            if hcp >= 17:
                cuebid = _maybe_initiate_cuebid(state, e, trump=major)
                if cuebid is not None:
                    return cuebid
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC: 17+ HCP + 4+ trumps after "
                               f"partner's raise (slam zone)")
            if (RAISE_TRY_2NT and major in (Suit.HEARTS, Suit.SPADES)
                    and e.suit_lengths.get(major, 0) == 4 and 10 <= hcp <= 16
                    and op is not None and op.level == 1
                    and not (system.strong_open_call == "1C" and op.suit == Suit.CLUBS)
                    and not any(s_ not in (state.seat, state.seat.partner())
                                and not b_.is_pass for s_, b_ in state.bids)):
                if system.strong_open_call == "1C" and hcp <= 11:
                    return passb(why=f"Pass the raise: 4 trumps, {hcp} HCP opposite "
                                     f"a limited opener")
                return bid(2, Suit.NOTRUMP,
                           why=f"2NT: game try after the raise (4 trumps, {hcp} HCP)")
            if hcp >= 10:
                return bid(4, major,
                           why="Game raise after partner's support")
            if (hcp >= 7 and e.suit_lengths.get(major, 0) >= 5
                    and (e.singletons >= 1 or e.voids >= 1)
                    and major in (Suit.HEARTS, Suit.SPADES)):
                return bid(3, major, why=f"3{major.to_char()}: invite, "
                                         f"{hcp} HCP + 5 trumps + shortness")
        if (opener_rebid.level == 2
                and major in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(major, 0) >= 6
                and (e.voids >= 1 or e.singletons >= 1)
                and hcp >= 8):
            return bid(4, major,
                       why=f"4{major.to_char()}: 6+ trumps + shape "
                           f"({hcp} HCP, void/singleton compensates)")
        if (opener_rebid.level == 3 and major in (Suit.HEARTS, Suit.SPADES)
                and not (JR_ONE_LEVEL and not any(b_.level == 1 and b_.suit == major
                                                  for b_ in state.my_bids))):
            after_strong_2c = (op is not None
                               and op.level == 2
                               and op.suit == Suit.CLUBS
                               and op.alert)
            slam_threshold = 6 if after_strong_2c else 15
            if (hcp >= slam_threshold
                    and e.suit_lengths.get(major, 0) >= 5):
                cuebid = _maybe_initiate_cuebid(state, e, trump=major)
                if cuebid is not None:
                    return cuebid
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"RKC after opener's jump-raise: "
                               f"{hcp} HCP + "
                               f"{e.suit_lengths.get(major, 0)}-card "
                               f"{major.to_char()}, slam zone "
                               f"(combined ≥ 31)")
            if JUMPRAISE_GATE:
                mine_n = sum(1 for b_ in state.my_bids if not b_.is_pass)
                pn = [b_ for b_ in state.partner_bids if not b_.is_pass]
                raised = len(pn) >= 2 and pn[-2].suit == major
                if mine_n >= 2 and raised:
                    return passb(why=f"Opener's 3{major.to_char()} declined my try")
            if (JR_CUE and hcp >= 12 and not state.opp_overcalled
                    and opener_rebid.level == 3
                    and any(b_.level == 1 and b_.suit == major for b_ in state.my_bids)):
                ctl = {s for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                       if s != major and (e.has_ace.get(s, False) or e.has_king.get(s, False))}
                order = ([(3, s) for s in (Suit.SPADES,) if _BID_RANK[s] > _BID_RANK[major]]
                         + [(4, s) for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS)
                            if _BID_RANK[s] < _BID_RANK[major]])
                cb = next(((lv, s) for lv, s in order if s in ctl), None)
                if cb is not None:
                    x = bid(cb[0], cb[1], alert=True,
                            why=f"Cuebid: {cb[1].to_char()} control, slam try after "
                                f"opener's jump raise ({hcp} HCP)")
                    if _is_legal_bid(x, state):
                        return x
            if hcp >= 6:
                return bid(4, major,
                           why=f"4{major.to_char()}: game after "
                               f"opener's jump-raise (16-19 + fit)")
        return passb()

    if (opener_rebid.level == 2
            and opener_rebid.suit == op.suit
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit != op.suit):
        my_first_suit = state.my_bids[0].suit
        fit = e.suit_lengths.get(op.suit, 0)
        if fit >= 4:
            if hcp >= 17:
                cuebid = _maybe_initiate_cuebid(state, e, trump=op.suit)
                if cuebid is not None:
                    return cuebid
                return bid(4, Suit.NOTRUMP, alert=True,
                           why=f"Blackwood: slam try, 4+{op.suit.to_char()} "
                               f"support, opener showed 5+")
            if hcp >= 13:
                return bid(4, op.suit,
                           why=f"4{op.suit.to_char()}: game in known fit")
            return bid(4, op.suit,
                       why=f"4{op.suit.to_char()}: 2/1 GF forces "
                           f"game with 4+ trump fit (min responder)")
        other_major = (Suit.SPADES if op.suit == Suit.HEARTS
                       else Suit.HEARTS)
        if (other_major != my_first_suit
                and e.suit_lengths.get(other_major, 0) >= 4
                and _BID_RANK[other_major] > _BID_RANK[op.suit]):
            return bid(2, other_major,
                       why=f"2{other_major.to_char()}: 4-card side suit (GF)")
        unbid = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                 if x not in (op.suit, my_first_suit)]
        if fit <= 2 and all(_has_stopper(e, x) for x in unbid):
            if e.hcp >= 21 and e.voids == 0 and e.singletons == 0:
                return bid(6, Suit.NOTRUMP,
                           why=f"6NT: {e.hcp} HCP opposite an opener (33+)")
            return bid(3, Suit.NOTRUMP,
                       why="3NT: unbid suits stopped, no major fit (2/1 GF)")
        if e.suit_lengths.get(my_first_suit, 0) >= 6:
            return bid(3, my_first_suit,
                       why=f"3{my_first_suit.to_char()}: rebid 6+ own suit")
        if e.is_balanced and hcp >= 12:
            return bid(2, Suit.NOTRUMP,
                       why="2NT (balanced, 2/1 GF context)")
        if e.suit_lengths.get(my_first_suit, 0) >= 5:
            return bid(3, my_first_suit,
                       why=f"3{my_first_suit.to_char()}: rebid 5+ own suit")
        return bid(3, Suit.NOTRUMP,
                   why="3NT (last-resort 2/1 GF game)")

    if (opener_rebid.level == 2
            and opener_rebid.suit == op.suit
            and op.suit in (Suit.HEARTS, Suit.SPADES)
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit is not None
            and state.my_bids[0].suit != Suit.NOTRUMP):
        fit = e.suit_lengths.get(op.suit, 0)
        if fit >= 3:
            if hcp >= 13:
                return bid(4, op.suit,
                           why=f"4{op.suit.to_char()}: 3+ trump support, "
                               f"13+ HCP, game with opener's known 6+")
            if hcp >= 10:
                return bid(3, op.suit,
                           why=f"3{op.suit.to_char()}: 3+ support, "
                               f"10-12 invitational")
            return passb(why=f"Pass 2{op.suit.to_char()}: "
                             f"6-9 with support, accept signoff")
        if hcp >= 13 and e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why=f"3NT: 13+ balanced, "
                           f"no {op.suit.to_char()} fit")
        if 11 <= hcp <= 12 and e.is_balanced:
            return bid(2, Suit.NOTRUMP,
                       why=f"2NT: 11-12 balanced, "
                           f"no {op.suit.to_char()} fit")
        own = state.my_bids[0].suit
        if hcp >= 13 and e.suit_lengths.get(own, 0) >= 5:
            return bid(3, own,
                       why=f"3{own.to_char()}: 13+ HCP, rebid 5+ "
                           f"own suit (no {op.suit.to_char()} fit)")
        return passb(why=f"Pass 2{op.suit.to_char()}: insufficient "
                         f"values to act further")

    if (opener_rebid.level == 2
            and opener_rebid.suit == op.suit
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit in (Suit.HEARTS, Suit.SPADES)):
        my_major = state.my_bids[0].suit
        own_len = e.suit_lengths.get(my_major, 0)
        if own_len >= 6 and hcp >= 10:
            target = 4 if hcp >= 13 else 3
            return bid(target, my_major,
                       why=f"{target}{my_major.to_char()}: rebid "
                           f"6+ own major after opener's 2{op.suit.to_char()}")
        unbid_m3 = [x for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                    if x not in (op.suit, my_major)]
        if (MINOR_3M_CALL and 9 <= hcp <= 11 and e.suit_lengths.get(op.suit, 0) >= 3 and own_len <= 5
                and not all(_has_stopper(e, x) for x in unbid_m3)):
            return bid(3, op.suit, why=f"3{op.suit.to_char()}: invitation, {hcp} HCP with "
                                       f"{e.suit_lengths.get(op.suit, 0)} {op.suit.to_char()}")
        if MINOR_3M_CALL and hcp >= 18 and e.suit_lengths.get(op.suit, 0) >= 3:
            for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
                if x in (op.suit, my_major) or e.suit_lengths.get(x, 0) < 3:
                    continue
                cand = bid(3, x, why=f"3{x.to_char()}: new suit, forcing ({hcp} HCP, "
                                       f"{e.suit_lengths.get(op.suit, 0)} {op.suit.to_char()}; 3"
                                       f"{op.suit.to_char()} would be only an invitation)")
                if _is_legal_bid(cand, state):
                    return cand
        if hcp >= 18 and e.suit_lengths.get(op.suit, 0) >= 3 and not MINOR_3M_CALL:
            return bid(3, op.suit, alert=True,
                       why=f"3{op.suit.to_char()}: 18+ HCP, slam try "
                           f"with 3+ minor support")
        if hcp >= 13 and e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why=f"3NT: 13+ balanced after opener's "
                           f"2{op.suit.to_char()} rebid")
        if 11 <= hcp <= 12 and e.is_balanced:
            return bid(2, Suit.NOTRUMP,
                       why=f"2NT: 11-12 balanced invitational "
                           f"after opener's 2{op.suit.to_char()}")
        if 11 <= hcp <= 12 and own_len >= 5:
            return bid(3, my_major,
                       why=f"3{my_major.to_char()}: 11-12 + 5+ "
                           f"own suit (invitational jump rebid)")
        if own_len >= 6:
            return bid(2, my_major, why=f"2{my_major.to_char()}: rebid "
                                        f"{own_len}-card suit")
        return passb(why=f"Pass 2{op.suit.to_char()}: 6-9 HCP, "
                         f"no game prospects")

    if (op.suit in (Suit.HEARTS, Suit.SPADES)
            and opener_rebid.level == 2
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != op.suit
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit is not None
            and state.my_bids[0].suit != Suit.NOTRUMP):
        fit_major = e.suit_lengths.get(op.suit, 0)
        fit_minor = e.suit_lengths.get(opener_rebid.suit, 0)
        if fit_major >= 3 and 10 <= hcp <= 12:
            return bid(3, op.suit,
                       why=f"Preference to opener's "
                           f"{op.suit.to_char()} ({fit_major}-card "
                           f"support, {hcp} HCP invitational)")
        if fit_major >= 3 and hcp >= 13:
            return bid(4, op.suit,
                       why=f"Game in opener's "
                           f"{op.suit.to_char()} ({fit_major}-card "
                           f"support, {hcp} HCP)")
        if fit_minor >= 4 and hcp >= 12:
            return bid(3, opener_rebid.suit,
                       why=f"Raise opener's second suit "
                           f"({fit_minor}-card fit, {hcp} HCP)")
        if (6 <= hcp <= 9 and _BID_RANK[op.suit] > _BID_RANK[opener_rebid.suit]
                and (fit_major >= 3 or (fit_major >= 2 and fit_major > fit_minor))):
            return bid(2, op.suit, why=f"Preference to opener's "
                                       f"{op.suit.to_char()} ({fit_major} "
                                       f"vs {fit_minor})")

    if (op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and opener_rebid.level == 2
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != op.suit
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit in (Suit.HEARTS, Suit.SPADES)
            and hcp >= 9):
        my_major = state.my_bids[0].suit
        other_major = (Suit.SPADES if my_major == Suit.HEARTS
                       else Suit.HEARTS)
        rebid_suit = opener_rebid.suit
        if (rebid_suit in (Suit.HEARTS, Suit.SPADES)
                and rebid_suit != my_major
                and e.suit_lengths.get(rebid_suit, 0) >= 3):
            if hcp >= 12:
                return bid(4, rebid_suit,
                           why=f"4{rebid_suit.to_char()}: 3+ support "
                               f"for partner's REAL major, {hcp} HCP "
                               f"(strong-1C / reverse → game)")
            if hcp >= 8:
                return bid(3, rebid_suit,
                           why=f"3{rebid_suit.to_char()}: 3+ support "
                               f"for partner's REAL major, {hcp} HCP "
                               f"(invitational raise)")

        if (e.suit_lengths.get(other_major, 0) >= 4
                and _BID_RANK[other_major] != _BID_RANK[rebid_suit]):
            other_lvl = 2 if _BID_RANK[other_major] > _BID_RANK[rebid_suit] else 3
            if hcp >= 11 or other_lvl == 2:
                return bid(other_lvl, other_major,
                           why=f"{other_lvl}{other_major.to_char()}: "
                               f"new suit by responder (F1)")
        own_len = e.suit_lengths.get(my_major, 0)
        if own_len >= 6 and hcp >= 10:
            jump_lvl = 3 if hcp >= 11 else 2
            target_lvl = max(jump_lvl, 3)
            if hcp >= 13:
                return bid(4, my_major,
                           why=f"4{my_major.to_char()}: 6+{my_major.to_char()}, "
                               f"13+ HCP, jump to game")
            return bid(target_lvl, my_major,
                       why=f"{target_lvl}{my_major.to_char()}: 6+ own "
                           f"suit, {hcp} HCP invitational")
        if hcp >= 19 and e.is_balanced and not _slam_already_explored(state):
            return bid(4, Suit.NOTRUMP, alert=True,
                       why=f"4NT quant: {hcp} HCP balanced — invite slam")
        if hcp >= 13 and e.is_balanced:
            return bid(3, Suit.NOTRUMP,
                       why=f"3NT: balanced game values ({hcp} HCP)")
        if 11 <= hcp <= 12 and e.is_balanced:
            return bid(2, Suit.NOTRUMP,
                       why="2NT: 11-12 balanced, invitational")
        if hcp >= 13:
            unbid = None
            for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
                if s not in (op.suit, my_major, rebid_suit):
                    unbid = s
                    break
            if unbid is not None:
                lvl = 2 if _BID_RANK[unbid] > _BID_RANK[rebid_suit] else 3
                return bid(lvl, unbid, alert=True,
                           why=f"4th-suit-forcing {lvl}{unbid.to_char()}: "
                               f"GF inquiry ({hcp} HCP)")

    if (op.suit != Suit.NOTRUMP
            and opener_rebid.level == 2
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != op.suit
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 2
            and state.my_bids[0].suit is not None
            and state.my_bids[0].suit != Suit.NOTRUMP
            and state.my_bids[0].suit != op.suit):
        my_suit = state.my_bids[0].suit
        new_suit = opener_rebid.suit
        if (new_suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(new_suit, 0) >= 4
                and hcp >= 13):
            return bid(4, new_suit,
                       why=f"4{new_suit.to_char()}: 4-card fit in opener's "
                           "new major")
        if (new_suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(new_suit, 0) >= 3
                and hcp >= 11):
            return bid(3, new_suit,
                       why=f"3{new_suit.to_char()}: 3-card support "
                           f"for opener's new major (GF context)")
        if (op.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(op.suit, 0) >= 3
                and hcp >= 11):
            return bid(3, op.suit,
                       why=f"3{op.suit.to_char()}: 3+ support for "
                           f"opener's major after reverse "
                           f"(sets trump, slam zone)")
        if e.is_balanced and hcp >= 12:
            return bid(3, Suit.NOTRUMP,
                       why="3NT in 2/1 GF: balanced, no major fit")
        if e.suit_lengths.get(my_suit, 0) >= 6:
            return bid(3, my_suit,
                       why=f"3{my_suit.to_char()}: rebid 6+ own suit")
        precision_1c = (op.level == 1 and op.suit == Suit.CLUBS
                        and getattr(system, "strong_open_call",
                                    "2C") == "1C")
        if (not precision_1c
                and e.suit_lengths.get(op.suit, 0) >= 2):
            return bid(3, op.suit,
                       why=f"3{op.suit.to_char()}: preference to opener")
        return bid(3, Suit.NOTRUMP,
                   why="3NT in 2/1 GF (last-resort game)")

    if (opener_rebid.level == 2
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != op.suit
            and len(state.my_bids) >= 1
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit == Suit.NOTRUMP):
        new_suit = opener_rebid.suit
        if (F1NT_MAJOR and op.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(op.suit, 0) >= 3 and hcp >= 10):
            if hcp >= 12:
                return bid(4, op.suit,
                           why=f"4{op.suit.to_char()}: three-card support "
                               f"for opener's major and game values")
            if (JUMP_PREF_CTRL and op.suit == Suit.SPADES and hcp == 11
                    and not state.opp_overcalled and e.controls >= 4):
                return bid(4, op.suit,
                           why=f"4{op.suit.to_char()}: three-card support, "
                               f"11 HCP with {e.controls} controls")
            return bid(3, op.suit,
                       why=f"3{op.suit.to_char()}: jump preference, "
                           f"10-12 with 3-card support")
        if e.suit_lengths.get(new_suit, 0) >= 4:
            if (hcp >= 11 and F1NT_MINOR4
                    and new_suit in (Suit.CLUBS, Suit.DIAMONDS)):
                unbid = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                                     Suit.CLUBS) if x not in (op.suit, new_suit)]
                if (F1NT_MINOR4 == 2
                        and all(_has_stopper(e, x) for x in unbid)):
                    return bid(3, Suit.NOTRUMP,
                               why=f"3NT: {hcp} HCP, fit in opener's minor, "
                                   "unbid suits stopped")
                return bid(3, new_suit,
                           why=f"3{new_suit.to_char()}: invitational raise, "
                               f"{hcp} HCP")
            if hcp >= 11:
                return bid(4, new_suit,
                           why=f"4{new_suit.to_char()}: 4+ fit + game values")
            if hcp >= 8:
                return bid(3, new_suit,
                           why=f"3{new_suit.to_char()}: invitational raise")
            return passb(why=f"Pass 2{new_suit.to_char()}: 4-card fit, weak")
        if F1NT_OWN6 and hcp <= 9 and e.suit_lengths.get(new_suit, 0) <= 3:
            for x in (Suit.HEARTS, Suit.DIAMONDS):
                if (x not in (op.suit, new_suit) and e.suit_lengths.get(x, 0) >= 6
                        and _BID_RANK[x] > _BID_RANK[new_suit]):
                    return bid(2, x, why=f"2{x.to_char()}: six-card suit, to play "
                                         f"over the forcing 1NT")
        if e.suit_lengths.get(op.suit, 0) >= 2 and hcp <= 7:
            return bid(2, op.suit,
                       why=f"2{op.suit.to_char()}: preference, weak")
        if hcp >= 10:
            if (op.suit in (Suit.HEARTS, Suit.SPADES)
                    and e.suit_lengths.get(op.suit, 0) >= 3):
                return bid(3, op.suit,
                           why=f"3{op.suit.to_char()}: jump preference, "
                               f"10-12 with 3-card support")
            if hcp >= 13:
                return bid(3, Suit.NOTRUMP, why="3NT: 13 HCP opposite an opener")
            if hcp >= 11:
                return bid(2, Suit.NOTRUMP, why="2NT: 11-12, invitational")

    if (opener_rebid.level == 1
            and opener_rebid.suit is not None
            and opener_rebid.suit != Suit.NOTRUMP
            and opener_rebid.suit != op.suit
            and state.my_bids
            and state.my_bids[0].level == 1
            and state.my_bids[0].suit is not None
            and state.my_bids[0].suit != Suit.NOTRUMP):
        new_major = opener_rebid.suit
        my_first_suit = state.my_bids[0].suit
        if e.suit_lengths.get(new_major, 0) >= 4:
            if hcp >= 13:
                return bid(4, new_major,
                           why=f"4{new_major.to_char()}: 13+ HCP, "
                               f"4-card {new_major.to_char()} fit")
            if hcp >= 10:
                return bid(3, new_major,
                           why=f"3{new_major.to_char()}: 10-12 inv, "
                               f"4-card {new_major.to_char()} fit")
            if hcp >= 6:
                return bid(2, new_major,
                           why=f"2{new_major.to_char()}: 6-9, simple "
                               f"raise of partner's new suit")
        if (RESP_1NT_5H and getattr(system, "name", "") == "TwoOverOne"
                and e.suit_lengths.get(my_first_suit, 0) == 5 and hcp <= 9
                and not state.opp_overcalled):
            if hcp <= 4:
                return passb(why=f"Pass: {hcp} HCP, five {my_first_suit.to_char()} only")
            cand = bid(1, Suit.NOTRUMP, why=f"1NT: 6-9 with five {my_first_suit.to_char()}")
            if _is_legal_bid(cand, state):
                return cand
        if e.suit_lengths.get(my_first_suit, 0) >= 5 and hcp <= 9:
            return bid(2, my_first_suit,
                       why=f"2{my_first_suit.to_char()}: 6-9, rebid "
                           "own 5-card suit")
        is_5cm = (system is not None
                  and getattr(system, "one_major_card_min", 5) >= 5)
        if is_5cm and hcp >= 12 and e.suit_lengths.get(new_major, 0) < 4:
            suits_bid = {op.suit, opener_rebid.suit, my_first_suit}
            fourth = next(
                (s for s in (Suit.CLUBS, Suit.DIAMONDS,
                             Suit.HEARTS, Suit.SPADES)
                 if s not in suits_bid),
                None)
            if (fourth is not None
                    and e.suit_lengths.get(fourth, 0) >= 3):
                return bid(2, fourth, alert=True,
                           why=f"Fourth-suit forcing 2{fourth.to_char()} "
                               f"(GF artificial inquiry)")
        if not e.is_balanced and not e.is_semi_balanced:
            for s6 in (Suit.DIAMONDS, Suit.CLUBS, Suit.HEARTS, Suit.SPADES):
                if (s6 not in (op.suit, opener_rebid.suit, my_first_suit)
                        and e.suit_lengths.get(s6, 0) >= 6):
                    lvl = 3 if hcp >= 10 else 2
                    cand = bid(lvl, s6, why=f"{lvl}{s6.to_char()}: "
                                            f"{e.suit_lengths[s6]}-card suit, "
                                            f"{hcp} HCP")
                    if _is_legal_bid(cand, state):
                        return cand
        if hcp >= 13:
            return bid(3, Suit.NOTRUMP, why="3NT: game values, no fit")
        if hcp >= 11:
            return bid(2, Suit.NOTRUMP, why="2NT: 11-12 inv, no fit")
        if hcp >= 6:
            return bid(1, Suit.NOTRUMP, why="1NT: 6-9, no fit")
        return passb()

    if (state.my_bids and state.my_bids[0].suit not in (None, Suit.NOTRUMP)
            and e.suit_lengths.get(state.my_bids[0].suit, 0) >= 6
            and opener_rebid.suit is not None
            and opener_rebid.suit != state.my_bids[0].suit):
        my_suit = state.my_bids[0].suit
        pl_ = state.partner_bids[-1]
        mine_suits = [b_.suit for b_ in state.my_bids if not b_.is_pass and b_.suit not in (None, Suit.NOTRUMP)]
        if ABANDON_GATES and ((pl_.suit is not None and pl_.suit != my_suit and pl_.suit in mine_suits)
                              or (e.hcp <= 4 and len(mine_suits) >= 1 and len(state.my_bids) >= 2)):
            return passb(why="Pass: partner's preference / my suit already shown")
        pl = state.partner_bids[-1]
        if (RESPECT_GAME and pl.suit is not None and not pl.is_double
                and len(state.my_bids) >= 1
                and (pl.suit == Suit.NOTRUMP and pl.level >= 3
                     or pl.suit in (Suit.HEARTS, Suit.SPADES) and pl.level >= 4
                     or pl.suit in (Suit.CLUBS, Suit.DIAMONDS) and pl.level >= 5
                     or pl.level >= 6)
                and (pl.suit == Suit.NOTRUMP
                     or pl.suit in [b_.suit for b_ in state.partner_bids[:-1]])
                and not any(b_.level >= 4 for b_ in list(state.my_bids)
                            + list(state.partner_bids[:-1]) if b_.suit is not None)
                and e.suit_lengths.get(my_suit, 0) <= 6):
            return passb(why=f"Partner placed the contract in "
                             f"{pl.level}{pl.suit.to_char() if pl.suit != Suit.NOTRUMP else 'NT'}")
        two_level = (state.my_bids[0].level == 2 and op is not None and op.level == 1
                     and state.opener_seat == state.seat.partner()
                     and not state.suit_bid_by_opps)
        if (ABANDON_NOJUMP and op is not None and op.suit in (Suit.HEARTS, Suit.SPADES)
                and state.opener_seat == state.seat.partner()
                and e.suit_lengths.get(op.suit, 0) == 3 and my_suit != op.suit
                and pl.suit != op.suit and op.suit not in state.suit_bid_by_opps):
            for lv in (2, 3):
                cand = bid(lv, op.suit, why=f"Preference: three-card {op.suit.to_char()} "
                                            f"before my {my_suit.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand
        rank = {Suit.CLUBS: 0, Suit.DIAMONDS: 1, Suit.HEARTS: 2,
                Suit.SPADES: 3, Suit.NOTRUMP: 4}
        lvl = (opener_rebid.level if rank[my_suit] > rank[opener_rebid.suit]
               else opener_rebid.level + 1)
        combined = hcp + (_partner_floor_hcp if PM_GAME else _partner_min_hcp)(state, system)
        if (combined >= 31 and e.suit_hcp.get(my_suit, 0) >= 7
                and not _slam_already_explored(state)):
            cand = bid(4, Suit.NOTRUMP, alert=True,
                       why=f"RKC: self-sufficient {my_suit.to_char()} "
                           f"({hcp} HCP, ~{combined} combined)")
            if _is_legal_bid(cand, state):
                return cand
        ours = set(state.suit_bid_by_me) | set(state.suit_bid_by_partner)
        p_prev = [b_.suit for b_ in state.partner_bids[:-1] if not b_.is_pass]
        if (MINOR_3NT_STOP and my_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and sum(1 for b_ in state.my_bids if b_.suit == my_suit) >= 2
                and not state.opp_overcalled
                and opener_rebid.level == 3 and opener_rebid.suit not in (None, Suit.NOTRUMP, my_suit)
                and opener_rebid.suit not in p_prev and opener_rebid.suit not in state.suit_bid_by_me
                and all(_has_stopper(e, x) for x in
                        (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                        if x not in ours)):
            cand = bid(3, Suit.NOTRUMP, why="3NT: partner's stopper bid, my minor already rebid")
            if _is_legal_bid(cand, state):
                return cand
        if (combined >= (23 if ABANDON_NOJUMP and two_level else 25)
                and my_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and all(_has_stopper(e, x) for x in
                        (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                        if x not in ours)):
            cand = bid(3, Suit.NOTRUMP, why=f"3NT: game values, unbid suits "
                                            f"stopped ({hcp} HCP)")
            if _is_legal_bid(cand, state):
                return cand
        if combined >= 25 and my_suit in (Suit.HEARTS, Suit.SPADES):
            cand = bid(4, my_suit, why=f"4{my_suit.to_char()}: game with "
                                       f"{e.suit_lengths[my_suit]}-card suit "
                                       f"({hcp} HCP)")
            if _is_legal_bid(cand, state):
                return cand
        if hcp >= 10 and lvl < 4 and not (ABANDON_NOJUMP and two_level):
            lvl += 1
        if lvl <= 7:
            return bid(lvl, my_suit,
                       why=f"Rebid {e.suit_lengths[my_suit]}-card "
                           f"{my_suit.to_char()} ({hcp} HCP) — don't abandon it")

    pb = state.partner_bids
    if (FALSE_PREF and len(pb) == 2 and len(state.my_bids) == 1 and 6 <= hcp <= 10
            and pb[0].level == 1 and pb[0].suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
            and state.my_bids[0].level == 1 and state.my_bids[0].suit not in (None, Suit.NOTRUMP)
            and pb[1].level == 2 and pb[1].suit not in (None, Suit.NOTRUMP, pb[0].suit,
                                                        state.my_bids[0].suit)
            and _BID_RANK[pb[1].suit] < _BID_RANK[pb[0].suit]
            and all(b_.is_pass for s_, b_ in state.bids
                    if s_ not in (state.seat, state.seat.partner()))):
        x, z = pb[0].suit, pb[1].suit
        lx, lz = e.suit_lengths[x], e.suit_lengths[z]
        if lx >= 2 and lz <= 4 and (lx >= lz - 1 or hcp >= 7):
            return bid(2, x, why=f"Preference to partner's first suit: {lx} {x.to_char()}, "
                                 f"{lz} {z.to_char()}")

    return passb()

def _overcall_over_1nt(state, e: HandEval, system) -> Bid:
    hcp = e.hcp

    partner_acted = any(not b.is_pass for b in state.partner_bids)
    rho_acted = any(not b.is_pass for b in state.rho_bids)
    is_balancing = (not partner_acted and not rho_acted)
    hcp_adjustment = 3 if is_balancing else 0

    has_overcallable_6 = (e.suit_lengths[Suit.SPADES] >= 6
                          or e.suit_lengths[Suit.HEARTS] >= 6
                          or e.suit_lengths[Suit.DIAMONDS] >= 6)
    ntx_ok = not NTX_ONCE or (not any(not b_.is_pass for b_ in state.my_bids)
                              and len([b_ for b_ in state.rho_bids + state.lho_bids if not b_.is_pass]) == 1)
    if (ntx_ok and hcp >= 15 and e.voids == 0 and e.singletons == 0
            and not has_overcallable_6):
        return double(why=f"Penalty double of 1NT ({hcp} HCP, no short suit)")
    if (WEAK_NT_DOUBLE and ntx_ok and getattr(system, "one_nt_max_hcp", 17) <= 14
            and (hcp >= 15 or (hcp == 14 and (e.is_balanced or is_balancing)))):
        return double(why=f"Penalty double of their weak 1NT ({hcp} HCP)")

    _ntr = state.opener_seat.partner() if state.opener_seat is not None else None
    if (system.has("def.1nt.multi_landy") and not system.has("def.1nt.landy")
            and not any(s_ == _ntr and not b_.is_pass for s_, b_ in state.bids)):
        ml = _multi_landy_overcall(e, hcp_adjustment)
        if ml is not None:
            return ml
        return passb(why="Multi-Landy: no two-suiter or six-card major")

    nt_responder = (state.opener_seat.partner()
                    if state.opener_seat is not None else None)
    nt_responder_acted = any(s_ == nt_responder and not b_.is_pass
                             for s_, b_ in state.bids)
    landy_4_4 = (e.suit_lengths[Suit.HEARTS] == 4
                 and e.suit_lengths[Suit.SPADES] == 4)
    landy_hcp_max = 12 if landy_4_4 else 14
    landy_hcp_min = max(0, 9 - hcp_adjustment)
    if landy_4_4 and is_balancing:
        landy_hcp_min = max(landy_hcp_min, 8)
    weak_nt = getattr(system, "one_nt_max_hcp", 17) <= 14
    six_four = weak_nt and any(e.suit_lengths[M] >= 6 for M in (Suit.HEARTS, Suit.SPADES))
    if weak_nt and not landy_4_4:
        landy_hcp_min = min(landy_hcp_min, 8)
    if P_LANDY_6GOOD and _strong_club(system):
        for M in (Suit.SPADES, Suit.HEARTS):
            if (e.suit_lengths[M] >= 6 and e.has_ace.get(M, False)
                    and e.suit_hcp.get(M, 0) >= 5):
                six_four = True
    no_44 = P_NT_DEF and landy_4_4 and _strong_club(system)
    if (system.has("def.1nt.landy") and not six_four and not no_44
            and not (LEGALIZE_STRICT and nt_responder_acted)
            and e.suit_lengths[Suit.HEARTS] >= 4
            and e.suit_lengths[Suit.SPADES] >= 4
            and landy_hcp_min <= hcp <= landy_hcp_max):
        return bid(2, Suit.CLUBS, alert=True,
                   why=f"Landy: both majors (4+/4+, {hcp} HCP, "
                       f"{'balancing' if is_balancing else 'direct'})")

    nat_min = 8 if weak_nt else 9
    their_target = None
    if OVC_OVER_XFER and nt_responder_acted:
        rb = next((b_ for s_, b_ in state.bids if s_ == nt_responder and not b_.is_pass), None)
        if rb is not None and rb.level == 2 and rb.suit == Suit.DIAMONDS:
            their_target = Suit.HEARTS
        elif rb is not None and rb.level == 2 and rb.suit == Suit.HEARTS:
            their_target = Suit.SPADES
        elif (rb is not None and rb.level == 2 and rb.suit == Suit.CLUBS
              and sorted(e.suit_lengths.values())[-2] < 5):
            nat_min = max(nat_min, 10)
    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS):
        if s == their_target:
            continue
        lo = (8 if (OVC1NT_8 and s in (Suit.HEARTS, Suit.SPADES)
                    and (any(e.has_ace.values()) or any(e.has_king.values())))
              else nat_min)
        if OVC_OVER_XFER and nt_responder_acted and sorted(e.suit_lengths.values())[-2] < 5:
            lo = max(lo, nat_min)
        if e.suit_lengths[s] >= 6 and lo <= hcp <= 17:
            return bid(2, s, why=f"Natural 2{s.to_char()} overcall (6+ cards)")
    if P_NT_DEF5 and _strong_club(system) and system.has("def.1nt.landy") and 9 <= hcp <= 14:
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS):
            if (s != their_target and e.suit_lengths[s] == 5 and e.suit_hcp.get(s, 0) >= 6
                    and max(e.suit_lengths.values()) == 5):
                return bid(2, s, why=f"Natural 2{s.to_char()} overcall: good five-card suit")
    if SHAPE_ACT and max(9 - hcp_adjustment, 0) <= hcp <= 16:
        for s in (Suit.SPADES, Suit.HEARTS):
            if s == their_target:
                continue
            if (e.suit_lengths[s] == 5
                    and any(e.suit_lengths[x] >= 5 for x in e.suit_lengths
                            if x != s)):
                return bid(2, s, why=f"Natural 2{s.to_char()} overcall: "
                                     f"5-card major in a two-suiter")

    for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
        if (e.suit_lengths[s] >= 7
                and e.suit_hcp[s] >= 4
                and 6 <= hcp <= 14):
            return bid(3, s,
                       why=f"Preemptive 3{s.to_char()} overcall "
                           f"(7+ cards) over 1NT")

    return passb(why="No suitable overcall over 1NT")


def _multi_landy_overcall(e: HandEval, adj: int = 0) -> Optional[Bid]:
    hcp = e.hcp + adj
    L = e.suit_lengths
    sp, hr = L[Suit.SPADES], L[Suit.HEARTS]
    mn = max(L[Suit.CLUBS], L[Suit.DIAMONDS])
    if sp >= 5 and hr >= 5 and 6 <= hcp <= 15:
        return bid(2, Suit.CLUBS, alert=True, why=f"Multi-Landy 2C: both majors {sp}-{hr}")
    if min(sp, hr) >= 4 and max(sp, hr) >= 5 and 9 <= hcp <= 15:
        return bid(2, Suit.CLUBS, alert=True, why=f"Multi-Landy 2C: both majors {sp}-{hr}")
    for M in (Suit.SPADES, Suit.HEARTS):
        other = Suit.HEARTS if M == Suit.SPADES else Suit.SPADES
        if L[M] >= 6 and L[other] <= 3 and 8 <= hcp <= 16:
            return bid(2, Suit.DIAMONDS, alert=True,
                       why=f"Multi-Landy 2D: one six-card major ({M.to_char()})")
    for M in (Suit.SPADES, Suit.HEARTS):
        other = Suit.HEARTS if M == Suit.SPADES else Suit.SPADES
        if L[M] == 5 and L[other] <= 3 and ((mn >= 5 and hcp >= 8) or (mn == 4 and hcp >= 11)) \
                and hcp <= 15:
            return bid(2, M, alert=True,
                       why=f"Multi-Landy 2{M.to_char()}: five {M.to_char()} and a {mn}-card minor")
    if L[Suit.CLUBS] >= 5 and L[Suit.DIAMONDS] >= 5 and 10 <= hcp <= 15:
        return bid(2, Suit.NOTRUMP, alert=True, why="Multi-Landy 2NT: both minors")
    return None


def _multi_landy_mine(state, system) -> Optional[Bid]:
    op = state.opening_bid
    if (not system.has("def.1nt.multi_landy") or op is None or op.level != 1
            or op.suit != Suit.NOTRUMP
            or state.opener_seat in (state.seat, state.seat.partner())):
        return None
    mine = [b for b in state.my_bids if not b.is_pass]
    if not mine or mine[0].level != 2 or mine[0].suit is None or not mine[0].alert:
        return None
    if ML_ADVANCER_FIX and mine[0].suit != Suit.NOTRUMP:
        i_me = next(i for i, (s_, b_) in enumerate(state.bids)
                    if s_ == state.seat and not b_.is_pass)
        if any(s_ == state.seat.partner() and not b_.is_pass for s_, b_ in state.bids[:i_me]):
            return None
    return mine[0]


def _overcall_over_weak_two(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    hcp = e.hcp
    op_suit = op.suit

    is_precision_2d = (
        op.level == 2 and op.suit == Suit.DIAMONDS
        and any(k.startswith("open.2d.three_suiter")
                for k in system.raw_rules)
    )
    if (is_precision_2d
            and e.suit_lengths[Suit.DIAMONDS] >= 6
            and hcp >= 10
            and e.suit_hcp[Suit.DIAMONDS] >= 6):
        return bid(3, Suit.DIAMONDS,
                   why=f"Natural 3♦ vs Precision 2♦ three-suiter: "
                       f"{hcp} HCP, "
                       f"{e.suit_lengths[Suit.DIAMONDS]}♦")

    if 17 <= hcp <= 19 and e.is_balanced and _has_stopper(e, op_suit):
        if WEAK2_X_NT:
            return double(why=f"Takeout double of weak 2 ({hcp} balanced, NT later)")
        return bid(3, Suit.NOTRUMP, why="3NT direct: 17-19 balanced + stopper")

    if system.has("def.leaping_michaels"):
        for minor in (Suit.CLUBS, Suit.DIAMONDS):
            for major in (Suit.HEARTS, Suit.SPADES):
                if major == op_suit:
                    continue
                if (e.suit_lengths[minor] >= 5
                        and e.suit_lengths[major] >= 5
                        and hcp >= 17):
                    return bid(4, minor, alert=True,
                               why=f"Leaping Michaels: 5-5 in "
                                   f"{minor.to_char()}+{major.to_char()}, 17+")

    if W2_OVC_GAME7 and 14 <= hcp <= 17:
        for M in (Suit.SPADES, Suit.HEARTS):
            if M != op_suit and e.suit_lengths[M] >= 7 and e.suit_hcp[M] >= 6:
                cand = bid(4, M, why=f"4{M.to_char()}: seven-card major, {hcp} HCP over their weak two")
                if _is_legal_bid(cand, state):
                    return cand
    unbid = [s for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
             if s != op_suit]
    om = (Suit.HEARTS if op_suit == Suit.SPADES else Suit.SPADES)
    x_shape_ok = not (WEAK2_X_SHAPE and op_suit in (Suit.HEARTS, Suit.SPADES)
                      and e.suit_lengths.get(op_suit, 0) == 2 and hcp <= 14
                      and (e.suit_lengths.get(om, 0) < 4 or hcp <= 12))
    if hcp >= 12 and e.suit_lengths.get(op_suit, 0) <= 2 and x_shape_ok:
        if sum(1 for s in unbid if e.suit_lengths.get(s, 0) >= 3) >= 3:
            return double(why="Takeout double of weak 2")
    if hcp >= 18 and e.suit_lengths.get(op_suit, 0) <= 2:
        return double(why=f"Strong takeout X of weak 2 ({hcp} HCP, too "
                          f"strong to overcall)")

    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if s == op_suit:
            continue
        if e.suit_lengths[s] >= 6 and 11 <= hcp <= 17 and e.suit_hcp[s] >= 6:
            level = 2 if _BID_RANK[s] > _BID_RANK[op_suit] else 3
            return bid(level, s, why=f"{level}{s.to_char()} natural overcall "
                                     "(weak-2 context, invitational+)")

    best = None
    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if s == op_suit:
            continue
        ln = e.suit_lengths[s]
        if ((ln >= 7 and hcp >= 5)
                or (ln == 6 and 8 <= hcp <= 10 and e.suit_hcp[s] >= 4)):
            if best is None or ln > e.suit_lengths[best]:
                best = s
    if best is not None:
        ln = e.suit_lengths[best]
        level = 2 if _BID_RANK[best] > _BID_RANK[op_suit] else 3
        if (W2_NO_RELAY and ln == 6 and system.has("comp.lebensohl.after_weak_two") and hcp < 11
                and level == 3):
            return passb(why=f"Pass: six-card {best.to_char()} with {hcp} HCP is not worth a "
                             "three-level overcall of their weak two")
        if (not W2_NO_RELAY and ln == 6 and system.has("comp.lebensohl.after_weak_two")
                and hcp < 11):
            return bid(2, Suit.NOTRUMP, alert=True,
                       why="Lebensohl 2NT relay (weak 6-card suit)")
        cand = bid(level, best,
                   why=f"{level}{best.to_char()} competitive overcall "
                       f"({ln}-card suit, {hcp} HCP) over weak 2")
        if _is_legal_bid(cand, state):
            return cand

    nt_shape = (e.is_balanced or e.is_semi_balanced
                or (e.voids == 0 and e.singletons == 1
                    and max(e.suit_lengths.values()) <= 5
                    and any(e.suit_lengths[x] == 1 and e.suit_hcp[x] >= 3
                            for x in e.suit_lengths)))
    if hcp >= 15 and nt_shape and _has_stopper(e, op_suit):
        lvl = 2 if hcp <= 18 else 3
        if (ADV_2NT_2C and lvl == 2 and op_suit == Suit.CLUBS
                and _strong_club(_their_system(state.seat, system))):
            if e.suit_lengths[Suit.CLUBS] >= 4:
                return passb(why=f"Pass over their natural 2C: {hcp} balanced with four+ clubs "
                                 "(2NT would show the red suits)")
            return double(why=f"Takeout X of their natural 2C ({hcp} balanced; 2NT would show the red suits)")
        cand = bid(lvl, Suit.NOTRUMP, why=f"{lvl}NT over weak 2: {hcp} "
                                          f"balanced, stopper")
        if _is_legal_bid(cand, state):
            return cand
    if hcp >= 16:
        for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if x != op_suit and e.suit_lengths[x] >= 5 and e.suit_hcp[x] >= 5:
                lvl = _cheapest_level_over_auction(state, x)
                if lvl <= 3:
                    return bid(lvl, x, why=f"{lvl}{x.to_char()}: {hcp} HCP, "
                                           f"5-card suit over weak 2")
        if e.suit_lengths.get(op_suit, 0) <= 3:
            return double(why=f"Takeout X of weak 2 ({hcp} HCP)")

    if SHAPE_ACT:
        fives = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS,
                             Suit.CLUBS)
                 if x != op_suit and e.suit_lengths[x] >= 5]
        two_suiter = (sum(1 for x in e.suit_lengths
                          if e.suit_lengths[x] >= 5) >= 2)
        for x in fives:
            lvl = 2 if _BID_RANK[x] > _BID_RANK[op_suit] else 3
            if lvl > 3:
                continue
            if ((two_suiter and hcp >= 11)
                    or (e.suit_hcp[x] >= 6 and hcp >= (14 if lvl == 2 else 15))):
                cand = bid(lvl, x, why=f"{lvl}{x.to_char()} overcall over "
                                       f"weak 2: {'two-suiter' if two_suiter else 'good 5-card suit'}"
                                       f", {hcp} HCP")
                if _is_legal_bid(cand, state):
                    return cand

    if W2D_OVC_LIGHT and op_suit == Suit.DIAMONDS and 8 <= hcp <= 11:
        Ls, Lh = e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS]
        m = (Suit.SPADES if Ls >= 6 and Ls >= Lh else Suit.HEARTS if Lh >= 6
             else Suit.SPADES if Ls >= 5 and Lh >= 5 else None)
        if m is not None:
            cand = bid(2, m, why=f"2{m.to_char()} overcall over weak 2D: "
                                 f"{e.suit_lengths[m]}-card suit, {hcp} HCP")
            if _is_legal_bid(cand, state):
                return cand

    if (W2_OVC_2S and op_suit in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS) and not is_precision_2d
            and e.suit_lengths[Suit.SPADES] >= 5
            and (12 <= hcp <= 15 or (10 <= hcp <= 11 and e.suit_hcp[Suit.SPADES] >= 5))):
        cand = bid(2, Suit.SPADES, why=f"2S overcall over their 2{op_suit.to_char()}: "
                                      f"{e.suit_lengths[Suit.SPADES]} spades, {hcp} HCP")
        if _is_legal_bid(cand, state):
            return cand

    return passb(why="No suitable overcall over weak 2")


def _overcall_over_preempt(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    hcp = e.hcp
    opener_suit = op.suit
    unbid = [s for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
             if s != opener_suit]

    if (16 <= hcp <= 19 and e.is_balanced
            and _has_stopper(e, opener_suit)):
        return bid(3, Suit.NOTRUMP, why="3NT overcall: 16-19 balanced, stopper")

    balancing = (op.level == 3 and not state.partner_bids
                 and not state.rho_bids and not state.my_bids
                 and len(state.lho_bids) == 1)
    if (balancing and hcp >= 11
            and e.suit_lengths[opener_suit] <= 1
            and all(e.suit_lengths[s] >= 3 for s in unbid)):
        return double(why=f"Balancing takeout X over {op.level}"
                          f"{opener_suit.to_char()} ({hcp} HCP, short)")

    best_suit = None
    best_score = -1
    for s in unbid:
        length = e.suit_lengths[s]
        suit_hcp = e.suit_hcp[s]
        if length < 6:
            continue
        will_be_3lvl = _BID_RANK[s] > _BID_RANK[opener_suit]
        min_hcp = 10 if (length >= 7 and will_be_3lvl) else 14
        major_ok = (PRE_OVC_11 and s in (Suit.HEARTS, Suit.SPADES)
                    and (suit_hcp >= 5 or length >= 7))
        if major_ok:
            min_hcp = min(min_hcp, 11)
        if hcp < min_hcp:
            continue
        if suit_hcp < 7 and length < 7 and not (hcp >= 14 and suit_hcp >= 3) and not major_ok:
            continue
        is_major = 1 if s in (Suit.HEARTS, Suit.SPADES) else 0
        score = length * 100 + suit_hcp * 10 + is_major
        if score > best_score:
            best_score = score
            best_suit = s
    long_ = [s for s in unbid if e.suit_lengths[s] >= 6]
    if long_ and e.playing_tricks >= 8.5:
        s = max(long_, key=lambda x: (e.suit_lengths[x], e.suit_hcp[x], x in (Suit.SPADES, Suit.HEARTS)))
        for lvl in ((4, 5) if s in (Suit.SPADES, Suit.HEARTS) else (5,)):
            cand = bid(lvl, s, why=f"{lvl}{s.to_char()}: game on {e.playing_tricks:g} playing tricks "
                                   f"over {op.level}{opener_suit.to_char()} preempt")
            if _is_legal_bid(cand, state):
                return cand

    if best_suit is not None:
        if _BID_RANK[best_suit] > _BID_RANK[opener_suit]:
            level = op.level
        else:
            level = op.level + 1
        return bid(level, best_suit,
                   why=f"{level}{best_suit.to_char()} overcall over "
                       f"{op.level}{opener_suit.to_char()} preempt")

    if SHAPE_ACT and best_suit is None and op.level == 3:
        for s in (Suit.SPADES, Suit.HEARTS):
            if (s != opener_suit and e.suit_lengths[s] == 5
                    and e.suit_hcp[s] >= 5
                    and _BID_RANK[s] > _BID_RANK[opener_suit]
                    and hcp >= (13 if balancing else 15)):
                cand = bid(3, s, why=f"3{s.to_char()}: good 5-card major, "
                                     f"{hcp} HCP over the preempt")
                if _is_legal_bid(cand, state):
                    return cand

    if best_suit is None and 8 <= hcp <= 13:
        short_op = e.suit_lengths[opener_suit] <= 1
        dist = None
        for s in unbid:
            if (e.suit_lengths[s] >= 6
                    and _BID_RANK[s] > _BID_RANK[opener_suit]):
                second = any(e.suit_lengths[o] >= 5 for o in unbid if o != s)
                if short_op or second:
                    if dist is None or e.suit_lengths[s] > e.suit_lengths[dist]:
                        dist = s
        if dist is not None:
            cand = bid(op.level, dist,
                       why=f"{op.level}{dist.to_char()} distributional overcall "
                           f"({e.suit_lengths[dist]}-card + shape) over "
                           f"{op.level}{opener_suit.to_char()} preempt")
            if _is_legal_bid(cand, state):
                return cand

    bonus = 3 if op.level == 4 else 0
    short_in_op = e.suit_lengths[opener_suit]

    def _has_4_in_a_major():
        return any(e.suit_lengths[m] >= 4
                   and m != opener_suit
                   for m in (Suit.HEARTS, Suit.SPADES))

    if (hcp >= 15 + bonus
            and short_in_op <= 2
            and all(e.suit_lengths[s] >= 3 for s in unbid)):
        return double(why=f"Takeout double of {op.level}{opener_suit.to_char()} preempt")
    if (hcp >= 17 + bonus
            and short_in_op <= 3
            and _has_4_in_a_major()):
        return double(why=f"Strong takeout X of {op.level}{opener_suit.to_char()} "
                          f"({hcp} HCP, can't pass)")
    if (LEAP_MICH_MAJORS and system.has("def.leaping_michaels") and op.level == 3
            and opener_suit in (Suit.CLUBS, Suit.DIAMONDS) and hcp >= 11
            and e.suit_lengths[Suit.HEARTS] >= 5 and e.suit_lengths[Suit.SPADES] >= 5):
        c = bid(4, opener_suit, alert=True,
                why=f"Leaping Michaels 4{opener_suit.to_char()}: five-five majors, {hcp} HCP")
        if _is_legal_bid(c, state):
            return c
    if (PRE_X_MAJORS and op.level == 3 and hcp >= PRE_X_MAJORS
            and opener_suit in (Suit.CLUBS, Suit.DIAMONDS)
            and short_in_op <= 3
            and e.suit_lengths[Suit.HEARTS] >= 4 and e.suit_lengths[Suit.SPADES] >= 4
            and all(e.suit_lengths[s] >= 2 for s in unbid)):
        return double(why=f"Takeout X of 3{opener_suit.to_char()}: both majors, {hcp} HCP")
    if hcp >= 20 + bonus and short_in_op <= 3:
        return double(why=f"Big-hand takeout X of {op.level}{opener_suit.to_char()} "
                          f"({hcp} HCP)")

    return passb(why=f"No safe action over {op.level}{opener_suit.to_char()} preempt")


STRONG1C_DEF = os.environ.get("BIQ_STRONG1C_DEF", "1") == "1"


def _overcall_strong_1c(state, e: HandEval) -> Bid:
    L, hcp = e.suit_lengths, e.hcp
    hl, sl = L[Suit.HEARTS], L[Suit.SPADES]
    sq = e.suit_hcp[Suit.SPADES]
    spade_ovc = (sl == 5 and sq >= 5) or (sl >= 6 and sq >= 2)
    if hl >= 4 and sl >= 4 and (hl >= sl or not spade_ovc) and hcp >= 8:
        return double(why=f"X of their strong 1C: both majors, overcall ({hcp} HCP)")
    if hcp >= 15:
        return passb(why=f"{hcp} HCP: pass their strong 1C, come in later")
    order = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
    s_ = max(order, key=lambda x: (L[x], -order.index(x)))
    n, q = L[s_], e.suit_hcp[s_]
    cheap = _cheapest_level_over_auction(state, s_)
    if n >= 7 and hcp <= 10 and q >= 3:
        lvl = 3
    elif n >= 7 and hcp > 10 and s_ in (Suit.HEARTS, Suit.SPADES):
        lvl = 4
    elif n == 6 and 6 <= hcp <= 8 and q >= 4 and (hcp == 8 or s_ in (Suit.HEARTS, Suit.SPADES)):
        lvl = cheap + 1
    elif 8 <= hcp <= 14 and ((n == 5 and q >= 5) or (n >= 6 and q >= 2)) and not (
            S1C_CLUBS6 and s_ == Suit.CLUBS and n == 5):
        lvl = cheap
    else:
        return passb(why=f"{hcp} HCP, {n}-card {s_.to_char()}: pass their strong 1C")
    cand = bid(lvl, s_, why=f"{lvl}{s_.to_char()}: natural overcall of their strong 1C "
                            f"({n} cards, {hcp} HCP)")
    return cand if _is_legal_bid(cand, state) else passb()


def _overcall(state, e: HandEval, system) -> Bid:
    b = _overcall_core(state, e, system)
    if OVC_SIX9 and b.is_pass:
        alt = _ovc_six9(state, e, system)
        if alt is not None:
            return alt
    return b


def _ovc_six9(state, e: HandEval, system) -> Optional[Bid]:
    op = state.opening_bid
    if op is None or op.level != 1 or op.suit is None or op.suit == Suit.NOTRUMP:
        return None
    if op.suit == Suit.CLUBS and _strong_club(_their_system(state.seat, system)):
        return None
    if (state.my_bids or state.partner_bids
            or state.opener_seat != state.seat.next().next().next()
            or len([b_ for _, b_ in state.bids if not b_.is_pass]) != 1):
        return None
    if not (10 if OVC_SIX9 == 2 else 9) <= e.hcp <= 16:
        return None
    for s in sorted((x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) if x != op.suit),
                    key=lambda x: (-e.suit_lengths[x], -_BID_RANK[x])):
        if e.suit_lengths[s] < 6:
            break
        if not (e.has_ace.get(s, False) or e.has_king.get(s, False) or e.has_queen.get(s, False)):
            continue
        lvl = 1 if _BID_RANK[s] > _BID_RANK[op.suit] else 2
        if OVC_SIX9 == 2 and lvl != 2:
            continue
        n_ = {6: "six", 7: "seven", 8: "eight"}.get(e.suit_lengths[s], str(e.suit_lengths[s]))
        cand = bid(lvl, s, why=f"{lvl}{s.to_char()} natural overcall: {n_}-card suit, {e.hcp} HCP")
        if _is_legal_bid(cand, state):
            return cand
    return None


def _overcall_core(state, e: HandEval, system) -> Bid:
    op = state.opening_bid
    hcp = e.hcp
    their = _their_system(state.seat, system)

    if op.level == 1 and op.suit == Suit.NOTRUMP:
        return _overcall_over_1nt(state, e, system)

    if op.level == 2 and op.suit in (Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES):
        if _strong_two(op, their) or (op.suit == Suit.DIAMONDS and _benjamin(their)):
            return _overcall_over_strong_two(state, e, system)
        return _overcall_over_weak_two(state, e, system)
    if (BALANCE_ACT and op.level == 2 and op.suit == Suit.CLUBS
            and _strong_club(their)
            and not (e.suit_lengths[Suit.HEARTS] >= 5
                     and e.suit_lengths[Suit.SPADES] >= 5
                     and system.has("def.strong_2c.double_majors"))):
        for s_ in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS):
            if (e.suit_lengths[s_] == 5 and e.suit_hcp[s_] >= 5
                    and 11 <= hcp <= 17
                    and e.suit_lengths[s_] >= max(e.suit_lengths.values())):
                cand = bid(2, s_, why=f"2{s_.to_char()} natural overcall of "
                                      f"their natural 2C ({hcp} HCP)")
                if _is_legal_bid(cand, state):
                    return cand
        return _overcall_over_weak_two(state, e, system)

    if op.level in (3, 4) and op.suit in (Suit.CLUBS, Suit.DIAMONDS,
                                          Suit.HEARTS, Suit.SPADES):
        return _overcall_over_preempt(state, e, system)

    if (op.level == 2 and op.suit == Suit.CLUBS
            and system.has("def.strong_2c.double_majors")
            and e.suit_lengths[Suit.HEARTS] >= 5
            and e.suit_lengths[Suit.SPADES] >= 5
            and 8 <= hcp <= 15):
        return double(why="Defensive X of strong 2♣ — both majors (5-5+)")
    if (op.level == 2 and op.suit == Suit.DIAMONDS
            and system.has("def.strong_2d.double_majors")
            and e.suit_lengths[Suit.HEARTS] >= 5
            and e.suit_lengths[Suit.SPADES] >= 5
            and 8 <= hcp <= 15):
        return double(why="Defensive X of strong 2♦ — both majors (5-5+)")

    if not (op.level == 1 and op.suit is not None and op.suit != Suit.NOTRUMP):
        return passb()

    if (STRONG1C_DEF and op.suit == Suit.CLUBS and _strong_club(their)
            and not state.my_bids and not state.partner_bids
            and len([x for x in state.rho_bids + state.lho_bids if not x.is_pass]) == 1):
        return _overcall_strong_1c(state, e)

    sandwich_spot = (not SANDWICH_1LEVEL
                     or (state.last_non_pass is not None and state.last_non_pass[0] == state.seat.next().next().next()
                         and state.rho_bids and state.rho_bids[-1].level == 1
                         and len([x for _s, x in state.bids if not x.is_pass]) == 2))
    if (system.has("def.sandwich_nt_artificial")
            and sandwich_spot
            and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
            and state.rho_bids
            and not state.rho_bids[-1].is_pass
            and state.rho_bids[-1].suit in (Suit.HEARTS, Suit.SPADES)):
        unbid_minor = (Suit.DIAMONDS if op.suit == Suit.CLUBS
                       else Suit.CLUBS)
        unbid_major = (Suit.SPADES if state.rho_bids[-1].suit == Suit.HEARTS
                       else Suit.HEARTS)
        if (e.suit_lengths[unbid_minor] >= 5
                and e.suit_lengths[unbid_major] >= 5
                and 8 <= hcp <= 14):
            return bid(1, Suit.NOTRUMP, alert=True,
                       why=f"Sandwich 1NT: 5-5 in {unbid_major.to_char()}"
                           f"+{unbid_minor.to_char()}")

    if (op.suit == Suit.CLUBS and op.level == 1
            and system.has("def.strong_1c.double_majors")
            and not state.my_bids
            and 8 <= hcp <= 15):
        hl = e.suit_lengths[Suit.HEARTS]
        sl = e.suit_lengths[Suit.SPADES]
        five_five = (hl >= 5 and sl >= 5)
        four_four_plus_values = (hl >= 4 and sl >= 4 and hcp >= 11)
        if five_five or four_four_plus_values:
            return double(why="Defensive X of strong 1♣ — both majors")

    twos_label = "Ghestem" if system.has("def.ghestem") else "Michaels"
    their_calls = [b for b in state.rho_bids + state.lho_bids if not b.is_pass]
    direct_two_suiter = (len(their_calls) == 1 and not state.my_bids
                         and not state.partner_bids)
    cue_ok = not TWO_SUITER_GATE or system.has("def.michaels") or system.has("def.ghestem")
    unt_ok = not TWO_SUITER_GATE or system.has("def.unusual_nt")
    direct_cue = direct_two_suiter and cue_ok
    if op.suit in (Suit.CLUBS, Suit.DIAMONDS) and direct_cue:
        if (e.suit_lengths[Suit.HEARTS] >= 5
                and e.suit_lengths[Suit.SPADES] >= 5
                and 8 <= hcp <= 16):
            return bid(2, op.suit, alert=True,
                       why=f"{twos_label}: 5-5 majors")
    if op.suit in (Suit.HEARTS, Suit.SPADES) and direct_cue:
        other_major = Suit.SPADES if op.suit == Suit.HEARTS else Suit.HEARTS
        mins = (Suit.CLUBS, Suit.DIAMONDS)
        if GHESTEM_NO_3C and system.has("def.ghestem_no_3c"):
            mins = (Suit.CLUBS,)
        if e.suit_lengths[other_major] >= 5 and 8 <= hcp <= 16:
            for m in mins:
                if e.suit_lengths[m] >= 5:
                    return bid(2, op.suit, alert=True,
                               why=f"{twos_label}: other major + minor (5-5)")

    if (system.has("def.ghestem") and direct_two_suiter
            and not system.has("def.ghestem_no_3c")
            and op.suit != Suit.CLUBS):
        unbid = [s for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                 if s != op.suit]
        unbid_by_rank = sorted(unbid, key=lambda s: _BID_RANK[s])
        low_suit, high_suit = unbid_by_rank[0], unbid_by_rank[-1]
        if (e.suit_lengths[low_suit] >= 5
                and e.suit_lengths[high_suit] >= 5
                and 8 <= hcp <= 16):
            return bid(3, Suit.CLUBS, alert=True,
                       why=f"Ghestem 3♣: 5-5 in "
                           f"{high_suit.to_char()}+{low_suit.to_char()}")

    unbid = [s for s in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
             if s != op.suit]
    unbid_sorted = sorted(unbid, key=lambda s: _BID_RANK[s])
    if (unt_ok and 8 <= hcp <= 16
            and e.suit_lengths[unbid_sorted[0]] >= 5
            and e.suit_lengths[unbid_sorted[1]] >= 5):
        return bid(2, Suit.NOTRUMP, alert=True,
                   why="Unusual 2NT: 5-5, two lower unbid suits")
    if TWO_SUITER_GATE and direct_two_suiter and not (cue_ok and unt_ok) and 8 <= hcp <= 16:
        long5 = [s for s in unbid if e.suit_lengths[s] >= 5]
        if len(long5) >= 2:
            s = max(long5, key=lambda x: (e.suit_lengths[x], _BID_RANK[x]))
            lvl = 1 if _BID_RANK[s] > _BID_RANK[op.suit] else 2
            if lvl == 1 or hcp >= 10 or e.suit_lengths[s] >= 6:
                cand = bid(lvl, s, why=f"{lvl}{s.to_char()}: natural overcall, 5-5 (no two-suited conventions)")
                if _is_legal_bid(cand, state):
                    return cand

    if (hcp >= 19 and e.is_balanced and _has_stopper(e, op.suit)
            and not state.my_bids):
        return double(why="Strong-balanced takeout X (19+ HCP, plan NT rebid)")

    nt_lo = 16 if (NT_OVC_16 and not (len(state.bids) >= 3 and state.bids[-1][1].is_pass
                                      and state.bids[-2][1].is_pass)) else 15
    if nt_lo <= hcp <= 18 and e.is_balanced and _has_stopper(e, op.suit):
        return bid(1, Suit.NOTRUMP, why="1NT overcall: 15-18, stopper")
    long_minor = max(e.suit_lengths[Suit.CLUBS], e.suit_lengths[Suit.DIAMONDS])
    if (15 <= hcp <= 18 and _has_stopper(e, op.suit)
            and long_minor == 5 and e.singletons == 0 and e.voids == 0
            and max(e.suit_lengths[Suit.SPADES], e.suit_lengths[Suit.HEARTS]) <= 4
            and not state.my_bids):
        return bid(1, Suit.NOTRUMP,
                   why=f"1NT overcall: {hcp} HCP, five-card minor, stopper")

    is_4th_seat_reopening = (
        op.level == 1
        and not state.partner_bids
        and not state.rho_bids
        and len(state.lho_bids) == 1
        and state.lho_bids[0].suit == op.suit
        and not state.my_bids
    )
    if (is_4th_seat_reopening
            and 11 <= hcp <= 17
            and e.suit_lengths[op.suit] <= 2
            and all(e.suit_lengths[s] >= 3 for s in unbid)):
        return double(why=f"Reopening (balancing) takeout X "
                          f"({hcp} HCP, short in opener's "
                          f"{op.suit.to_char()})")

    if not state.my_bids:
        for m in (Suit.SPADES, Suit.HEARTS):
            if m != op.suit and e.suit_lengths[m] >= 8 and hcp <= 13:
                cand = bid(4, m, why=f"4{m.to_char()}: 8-card suit preempt")
                if _is_legal_bid(cand, state):
                    return cand

    if (_ijo(system) and 13 <= hcp <= 17 and not state.my_bids and not state.partner_bids
            and state.opener_seat == state.seat.next().next().next()
            and len([b_ for _, b_ in state.bids if not b_.is_pass]) == 1):
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if s == op.suit:
                continue
            lvl = 2 if _BID_RANK[s] > _BID_RANK[op.suit] else 3
            L = e.suit_lengths
            if (L[s] >= 4 + lvl and e.suit_hcp[s] >= 4
                    and not any(L[M] >= 4 for M in (Suit.HEARTS, Suit.SPADES) if M != s)
                    and not any(L[m] >= 5 for m in (Suit.CLUBS, Suit.DIAMONDS) if m != s)):
                cand = bid(lvl, s, why=f"Intermediate jump overcall: {L[s]} {s.to_char()}, {hcp} HCP")
                if _is_legal_bid(cand, state):
                    return cand

    am_vulnerable = state.vulnerability.is_vulnerable(state.seat) \
        if hasattr(state, 'vulnerability') and state.vulnerability \
        else False
    def _cheapest_legal_level(target_suit):
        last_suit = state.last_suit_bid
        last_lvl = state.last_level or 1
        if last_suit is None:
            return 1
        if _BID_RANK[target_suit] > _BID_RANK[last_suit]:
            return last_lvl
        return last_lvl + 1

    for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if s == op.suit:
            continue
        length = e.suit_lengths[s]
        suit_hcp = e.suit_hcp[s]
        if length < 5:
            continue
        level = _cheapest_legal_level(s)
        if (level == 1 and SANDWICH_2S6 and s == Suit.SPADES and length == 6 and 6 <= hcp <= 10
                and len([b_ for b_ in state.rho_bids if not b_.is_pass]) == 1
                and state.rho_bids[-1].level == 1
                and not any(not b_.is_pass for b_ in state.partner_bids)
                and not state.my_bids and state.opener_seat == state.seat.next()):
            cand = bid(2, Suit.SPADES, why="Weak jump overcall (sandwich): 6-card S")
            if _is_legal_bid(cand, state):
                return cand
        if (WJO_2HON and not _ijo(system) and level == 1 and s in (Suit.HEARTS, Suit.SPADES) and length == 6
                and 6 <= hcp <= 8 and state.opener_seat == state.seat.next().next().next()
                and not state.partner_bids and not state.my_bids
                and len([b_ for _, b_ in state.bids if not b_.is_pass]) == 1
                and not any(e.suit_lengths[M] >= 5 for M in (Suit.HEARTS, Suit.SPADES) if M != s)):
            jacks = suit_hcp - 4 * e.has_ace.get(s, False) - 3 * e.has_king.get(s, False) \
                - 2 * e.has_queen.get(s, False)
            tops = (e.has_ace.get(s, False) + e.has_king.get(s, False)
                    + e.has_queen.get(s, False) + (jacks >= 1))
            if tops >= 2:
                cand = bid(2, s, why=f"Weak jump overcall: six {s.to_char()} with two top honours")
                if _is_legal_bid(cand, state):
                    return cand
        if level == 1:
            if ((8 <= hcp <= 16 and (suit_hcp >= 4
                                    or (suit_hcp >= 3 and hcp >= 11)
                                    or (length >= 6 and hcp >= 12)))
                    or (6 <= hcp <= 7 and suit_hcp >= 6 and not am_vulnerable)
                    or (OVC1_SIX and length >= 6 and s in (Suit.HEARTS, Suit.SPADES)
                        and 8 <= hcp <= 10)):
                return bid(level, s,
                           why=f"1{s.to_char()} natural overcall")
        elif level == 2:
            if am_vulnerable:
                ok = ((length >= 6 and suit_hcp >= 5 and hcp >= 11)
                      or (length >= 5 and suit_hcp >= 8 and hcp >= 11)
                      or (length >= 6 and suit_hcp >= 3 and hcp >= 11))
            else:
                ok = ((length >= 6 and suit_hcp >= 4 and hcp >= 10)
                      or (length >= 5 and suit_hcp >= 6 and hcp >= 10)
                      or (length >= 6 and suit_hcp >= 2 and hcp >= 12)
                      or (length >= 6 and suit_hcp >= 3 and hcp >= 11))
            if ok and hcp <= 16:
                return bid(level, s,
                           why=f"2{s.to_char()} natural overcall "
                               f"({'vul' if am_vulnerable else 'nvul'})")

    contract_level = state.last_level or op.level
    if (hcp >= 12 and e.suit_lengths[op.suit] <= 2
            and contract_level <= 3):
        unbid_lengths = [e.suit_lengths[s] for s in unbid]
        if hcp >= 17 and not state.my_bids:
            n_2card = sum(1 for l in unbid_lengths if l == 2)
            if n_2card <= 1 and min(unbid_lengths) >= 2:
                return double(
                    why=f"Strong takeout X ({hcp} HCP, "
                        f"plan strong rebid showing extras)")
        theirs_long = any(e.suit_lengths[x] >= 4
                          for x in set(state.suit_bid_by_opps))
        twice = X_TWICE and hcp <= 13 and any(b_.is_double for b_ in state.my_bids)
        if all(l >= 3 for l in unbid_lengths) and not theirs_long and not twice:
            return double(why="Takeout double")

    rho_seat = state.seat.next().next().next()
    opener_is_rho = state.opener_seat == rho_seat
    opener_1d_is_catchall = (
        getattr(system, "strong_open_call", "2C") == "1C"
        and op.level == 1 and op.suit == Suit.DIAMONDS
    )
    sandwich = (not opener_is_rho and not state.partner_bids
                and len(state.rho_bids) == 1 and state.rho_bids[0].level == 1
                and state.rho_bids[0].suit not in (None, Suit.NOTRUMP)
                and not state.my_bids)
    if sandwich:
        top = state.rho_bids[0]
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if s in (op.suit, top.suit):
                continue
            six_s = (SANDWICH_2S6 and s == Suit.SPADES and e.suit_lengths[s] == 6
                     and 6 <= hcp <= 10)
            if six_s or (e.suit_lengths[s] >= 7 and e.suit_hcp[s] >= 5
                         and 5 <= hcp <= 10):
                lvl = 2 if _BID_RANK[s] > _BID_RANK[top.suit] else 3
                if lvl <= 3:
                    cand = bid(lvl, s, why=f"Weak jump overcall: 7-card "
                                           f"{s.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand
    if opener_is_rho and not _ijo(system):
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if s == op.suit and not opener_1d_is_catchall:
                continue
            length = e.suit_lengths[s]
            suit_hcp = e.suit_hcp[s]
            vul_now = bool(getattr(state, 'vulnerability', None)
                           and state.vulnerability.is_vulnerable(state.seat))
            min_suit_hcp = (4 if length == 6
                            else (3 if vul_now else 1) if length == 7 else 0)
            if (length >= 6
                    and suit_hcp >= min_suit_hcp
                    and 4 <= hcp <= 10):
                if s == op.suit:
                    level = op.level + 2
                else:
                    level = 2 if _BID_RANK[s] > _BID_RANK[op.suit] else 3
                vul_me = bool(getattr(state, 'vulnerability', None)
                              and state.vulnerability.is_vulnerable(state.seat))
                if length <= 7 and level >= 3 and hcp <= 6:
                    continue
                if length <= 7 and level == 2 and vul_me and hcp <= 5:
                    continue
                if length <= 7 and level == 3 and hcp >= 9 and s != op.suit:
                    simple = bid(2, s, why="Overcall: 6+ card suit, 9-10 HCP "
                                          "(too good for a 3-level preempt)")
                    if _is_legal_bid(simple, state):
                        return simple
                if WJO_SHAPE and length == 6 and (
                        (level >= 3 and e.suit_lengths.get(op.suit, 0) >= 3)
                        or any(e.suit_lengths.get(M, 0) >= 4
                               for M in (Suit.HEARTS, Suit.SPADES) if M not in (s, op.suit))):
                    return passb(why=f"No weak jump overcall: six {s.to_char()} with "
                                     f"length in their suit or a side major")
                if level <= 4:
                    return bid(level, s, why="Weak jump overcall")

    if hcp >= 17:
        for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            if s == op.suit:
                continue
            if e.suit_lengths[s] >= 6 and e.suit_hcp[s] >= 5:
                level = _cheapest_legal_level(s)
                if level <= 3:
                    return bid(level, s,
                               why=f"Strong {level}{s.to_char()} overcall "
                                   f"({hcp} HCP, good 6+ suit; rebid shows "
                                   f"extras)")

    if (not state.my_bids and contract_level <= 2
            and e.suit_lengths[op.suit] <= 3):
        unbid_lengths = [e.suit_lengths[s] for s in unbid]
        n_short = sum(1 for n in unbid_lengths if n <= 2)
        if ((hcp >= 15 and min(unbid_lengths) >= 3)
                or (hcp >= 16 and n_short <= 1 and min(unbid_lengths) >= 2)):
            return double(why=f"Takeout X ({hcp} HCP, no better call)")

    return passb()


def _partner_acted_first(state) -> bool:
    partner = state.seat.partner()
    for s, b in state.bids:
        if s in (state.seat, partner) and not b.is_pass:
            return s == partner
    return False


def _advancer_rebid(state, e: HandEval, system) -> Optional[Bid]:
    pl = state.partner_bids[-1] if state.partner_bids else None
    if pl is None or pl.is_pass or pl.is_double or pl.is_redouble or pl.suit is None:
        return None
    if _partnership_has_reached_game(state) and not (
            pl.level == 3 and pl.suit == Suit.NOTRUMP):
        return None
    partner = state.seat.partner()
    p_calls = [b for s, b in state.bids if s == partner and not b.is_pass]
    mine = [b for b in state.my_bids
            if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None]
    if not mine or len(p_calls) < 2:
        return None
    opps = set(state.suit_bid_by_opps)
    L = e.suit_lengths
    doubled = p_calls[0].is_double
    mich = _michaels_by(state, partner, system)

    def _try(level, suit, why):
        cand = bid(level, suit, why=f"Advancer: {why}")
        return cand if _is_legal_bid(cand, state) else None

    p_suits = [b.suit for b in p_calls[:-1]
               if b.suit not in (None, Suit.NOTRUMP) and b.suit not in opps]
    if mich is not None:
        p_suits += mich[0]
    fit = None
    for b in reversed(mine):
        if b.suit in p_suits:
            fit = b.suit
            break
        if (doubled and b.suit in (Suit.HEARTS, Suit.SPADES)
                and b.suit not in opps and b.level >= 2):
            fit = b.suit
            break
        if b.suit in opps and p_suits:
            fit = p_suits[-1]
            break

    new_suit = pl.suit not in (Suit.NOTRUMP, fit) and pl.suit not in mine
    if fit is not None and (pl.suit in opps or (pl.level == 4 and new_suit)):
        if fit in (Suit.HEARTS, Suit.SPADES):
            lvl = _cheapest_level_over_auction(state, fit)
            if lvl <= 4:
                return _try(4, fit, f"partner's {pl.level}{pl.suit.to_char()} "
                                    f"is forcing; game in our {fit.to_char()} fit")
        else:
            if all(_has_stopper(e, x) for x in opps):
                c = _try(3, Suit.NOTRUMP, f"partner's {pl.level}{pl.suit.to_char()} "
                                          f"is forcing; 3NT with their suit stopped")
                if c is not None:
                    return c
            lvl = _cheapest_level_over_auction(state, fit)
            if lvl <= 5:
                return _try(lvl, fit, f"partner's {pl.level}{pl.suit.to_char()} "
                                      f"is forcing; {lvl}{fit.to_char()}")

    if not doubled:
        return None
    my_major = next((b.suit for b in mine if b.suit in (Suit.HEARTS, Suit.SPADES)), None)
    if pl.level == 3 and pl.suit == Suit.NOTRUMP:
        if my_major is not None and L[my_major] >= 5:
            return _try(4, my_major, f"five {my_major.to_char()} opposite "
                                     f"partner's double and 3NT")
        return None
    if _partnership_has_reached_game(state):
        return None
    if pl.suit != Suit.NOTRUMP and pl.suit not in opps and pl.suit not in mine:
        if L[pl.suit] >= 3:
            if pl.suit in (Suit.HEARTS, Suit.SPADES) and e.hcp >= 7:
                return _try(4, pl.suit, f"raise partner's strong "
                                        f"{pl.suit.to_char()} to game")
            lvl = _cheapest_level_over_auction(state, pl.suit)
            if lvl <= 3:
                return _try(lvl, pl.suit, f"raise partner's strong {pl.suit.to_char()}")
    if (pl.level <= 2 and e.hcp >= 7
            and all(_has_stopper(e, x) for x in opps)):
        return _try(3, Suit.NOTRUMP, f"3NT opposite partner's strong double "
                                     f"({e.hcp} HCP, their suit stopped)")
    return None


def _adv_after_cue(state, e: HandEval, system) -> Optional[Bid]:
    if not ADV_CUE_CONT or _partnership_has_reached_game(state):
        return None
    me, pd = state.seat, state.seat.partner()
    bids = state.bids
    ours = [(i, s_, b) for i, (s_, b) in enumerate(bids) if s_ in (me, pd) and not b.is_pass]
    if not ours or ours[0][1] != pd:
        return None
    mi = next((i for i, s_, b in ours if s_ == me), None)
    if mi is None:
        return None
    cue = bids[mi][1]
    their = {b.suit for s_, b in bids[:mi] if s_ not in (me, pd) and not b.is_pass
             and b.suit not in (None, Suit.NOTRUMP)}
    if cue.suit not in their or cue.is_double or cue.is_redouble:
        return None
    if any(s_ == me and not b.is_pass for s_, b in bids[mi + 1:]):
        return None
    p_after = [b for s_, b in bids[mi + 1:] if s_ == pd]
    if not p_after:
        return None
    pl = p_after[-1]
    p_first = ours[0][2]
    if p_first.suit == Suit.NOTRUMP:
        return None
    ps = (p_first.suit if not (p_first.is_double or p_first.is_redouble)
          and p_first.suit not in (None, Suit.NOTRUMP) else None)
    L, hcp = e.suit_lengths, e.hcp
    last = state.last_non_pass

    def at_cheapest(suit, cap, why):
        lvl = _cheapest_level_over_auction(state, suit)
        if lvl > cap:
            return None
        cand = bid(lvl, suit, why=f"Advancer after my cue-bid: {why}")
        return cand if _is_legal_bid(cand, state) else None

    def cap_of(suit):
        return 4 if suit in (Suit.HEARTS, Suit.SPADES) else 3

    if pl.is_pass and last is not None and last[0] not in (me, pd) and last[1].is_double:
        x_idx = max(i for i, (s_, b) in enumerate(bids) if b is last[1])
        if x_idx == mi + 1:
            if ps is not None:
                return at_cheapest(ps, cap_of(ps), f"my cue was doubled and partner passed; "
                                                   f"{L.get(ps, 0)} cards in partner's {ps.to_char()}")
            own = [x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                   if L.get(x, 0) >= 4 and x not in their]
            if own:
                best = max(own, key=lambda x: L[x])
                return at_cheapest(best, 3, f"my cue was doubled and partner passed; "
                                            f"my {L[best]}-card {best.to_char()}")
        return None
    if pl.is_pass or pl.is_double or pl.is_redouble or pl.suit is None:
        return None
    contested = last is not None and last[0] not in (me, pd)
    if pl.suit != Suit.NOTRUMP and pl.suit != ps and pl.suit not in their:
        if L.get(pl.suit, 0) >= 4:
            return at_cheapest(pl.suit, 3 if contested else _game_level(pl.suit),
                               f"four+ {pl.suit.to_char()} for partner's new suit")
        if ps is not None:
            return at_cheapest(ps, 3 if contested else cap_of(ps),
                               f"back to partner's {ps.to_char()}")
        return None
    if contested:
        return None
    if pl.suit == Suit.NOTRUMP and pl.level == 2:
        if ps in (Suit.HEARTS, Suit.SPADES) and L.get(ps, 0) >= 4:
            return at_cheapest(ps, 3, f"four-card support for partner's {ps.to_char()} over 2NT")
        if hcp >= 11:
            cand = bid(3, Suit.NOTRUMP, why="Advancer after my cue-bid: 3NT opposite partner's 2NT")
            return cand if _is_legal_bid(cand, state) else None
        if ps is not None and L.get(ps, 0) >= 3:
            return at_cheapest(ps, 3, f"back to partner's {ps.to_char()} over 2NT")
        return None
    return None


def _game_level(suit: Suit) -> int:
    if suit == Suit.NOTRUMP:
        return 3
    return 4 if suit in (Suit.HEARTS, Suit.SPADES) else 5


def _overcaller_rebid(state, e: HandEval, system) -> Bid:
    if _partner_acted_first(state):
        adv = _advancer_rebid(state, e, system)
        if adv is not None:
            return adv
        adv = _adv_after_cue(state, e, system)
        if adv is not None:
            return adv
    my_first = state.my_bids[0]
    my_suit = my_first.suit
    my_length = e.suit_lengths.get(my_suit, 0)
    op = state.opening_bid
    p_last = state.partner_bids[-1] if state.partner_bids else None
    if (_ijo(system) and p_last is not None and op is not None and op.level == 1
            and op.suit not in (None, Suit.NOTRUMP) and len(state.my_bids) == 1
            and my_suit not in (None, Suit.NOTRUMP)
            and my_first.level == (2 if _BID_RANK[my_suit] > _BID_RANK[op.suit] else 3)
            and len(state.partner_bids) == 1
            and len([b_ for _, b_ in state.bids if not b_.is_pass]) == 3):
        major = my_suit in (Suit.HEARTS, Suit.SPADES)
        good = e.hcp >= 15 or (major and e.losers <= 6)
        if _is_call(p_last, 2, Suit.NOTRUMP):
            if good and not major:
                return bid(3, Suit.NOTRUMP, why="3NT: accept partner's 2NT (intermediate jump, extras)")
            if good:
                return bid(4, my_suit, why=f"4{my_suit.to_char()}: accept partner's 2NT")
            return bid(3, my_suit, why=f"3{my_suit.to_char()}: minimum intermediate jump")
        if _is_call(p_last, 3, my_suit) and my_first.level == 2:
            if good and major:
                return bid(4, my_suit, why=f"4{my_suit.to_char()}: accept partner's invite")
            if good and _has_stopper(e, op.suit):
                return bid(3, Suit.NOTRUMP, why="3NT: accept partner's raise, their suit held")
            return passb(f"Pass 3{my_suit.to_char()}: minimum intermediate jump")
    p_last = state.partner_bids[-1] if state.partner_bids else None
    hcp = e.hcp

    if (OVC_4M_ON and (p_last is None or p_last.is_pass)
            and my_first.level == 4 and my_suit in (Suit.HEARTS, Suit.SPADES)
            and len([b_ for b_ in state.my_bids if not b_.is_pass]) == 1
            and state.last_non_pass is not None
            and state.last_non_pass[0] not in (state.seat, state.seat.partner())):
        theirs = state.last_non_pass[1]
        if (not theirs.is_double and theirs.suit not in (None, Suit.NOTRUMP, my_suit)
                and theirs.level == 4 and my_length >= 7):
            short = e.suit_lengths.get(theirs.suit, 0)
            side5 = any(e.suit_lengths.get(x, 0) >= 5 for x in
                        (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                        if x not in (my_suit, theirs.suit))
            if (short <= 1 and hcp >= 15) or (short == 0 and side5 and hcp >= 13):
                cand = bid(5, my_suit, why=f"5{my_suit.to_char()}: {my_length}-card suit, "
                                           f"short in their {theirs.suit.to_char()}, {hcp} HCP")
                if _is_legal_bid(cand, state):
                    return cand
    if p_last is None or p_last.is_pass:
        return passb(why="Overcaller rebid — no partner action, pass")

    if (my_first.level == 1 and my_first.suit == Suit.NOTRUMP
            and p_last.is_double and not _partner_acted_first(state)
            and sum(1 for b in state.my_bids if not b.is_pass) == 1):
        last = state.last_non_pass
        idx = max(i for i, (s, b) in enumerate(state.bids)
                  if s == state.seat.partner() and b.is_double)
        before = next(((s, b) for s, b in reversed(state.bids[:idx])
                       if not b.is_pass), None)
        if (last is not None and last[0] == state.seat.partner()
                and before is not None
                and before[0] not in (state.seat, state.seat.partner())
                and before[1].level == 2
                and before[1].suit not in (None, Suit.NOTRUMP)):
            theirs = before[1].suit
            if e.suit_lengths[theirs] < 4:
                opps = set(state.suit_bid_by_opps)
                for group, need in (((Suit.HEARTS, Suit.SPADES), 4),
                                    ((Suit.DIAMONDS, Suit.CLUBS), 5)):
                    cands = [s for s in group if s not in opps
                             and e.suit_lengths[s] >= need]
                    if cands:
                        s = max(cands, key=lambda x: (e.suit_lengths[x], e.suit_hcp[x]))
                        lvl = _cheapest_level_over_auction(state, s)
                        if lvl <= 3:
                            cand = bid(lvl, s, why=f"Partner's takeout double "
                                                   f"after my 1NT: {e.suit_lengths[s]} "
                                                   f"{s.to_char()}")
                            if _is_legal_bid(cand, state):
                                return cand

    p_first = next((b for s_, b in state.bids
                    if s_ == state.seat.partner() and not b.is_pass), None)
    if (p_first is not None and p_first.is_double
            and p_last.suit == my_suit and not p_last.is_double
            and hcp >= 8 and not _partnership_has_reached_game(state)):
        opps = list(state.suit_bid_by_opps)
        if (my_suit in (Suit.CLUBS, Suit.DIAMONDS)
                and all(_has_stopper(e, x) for x in opps)):
            cand = bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} HCP after partner "
                                            f"raised my answer")
            if _is_legal_bid(cand, state):
                return cand
        game = 4 if my_suit in (Suit.HEARTS, Suit.SPADES) else 5
        cand = bid(game, my_suit, why=f"{game}{my_suit.to_char()}: {hcp} HCP "
                                      f"after partner raised my answer")
        if _is_legal_bid(cand, state):
            return cand

    ml = _multi_landy_mine(state, system)
    if ml is not None and len(state.my_bids) == 1 and p_last is not None \
            and not p_last.is_pass and not p_last.is_double:
        L = e.suit_lengths
        M = Suit.SPADES if L[Suit.SPADES] > L[Suit.HEARTS] else Suit.HEARTS
        if ml.suit == Suit.DIAMONDS:
            if p_last.level == 2 and p_last.suit == Suit.HEARTS:
                if M == Suit.HEARTS:
                    return passb(why="Multi-Landy: partner's 2H, my major is hearts")
                return bid(2, Suit.SPADES, why="Multi-Landy: correct 2H to my spades")
            if p_last.level == 2 and p_last.suit == Suit.SPADES:
                if M == Suit.SPADES:
                    return passb(why="Multi-Landy: partner's 2S, my major is spades")
                return bid(3, Suit.HEARTS, why="Multi-Landy: correct 2S to my hearts")
            if (p_last.level == 2 and p_last.suit == Suit.NOTRUMP) or \
                    (p_last.level == 3 and p_last.suit == Suit.DIAMONDS):
                lvl = 4 if e.hcp >= 12 else 3
                cand = bid(lvl, M, why=f"Multi-Landy: answer the ask, {lvl}{M.to_char()}")
                if _is_legal_bid(cand, state):
                    return cand
        if ml.suit in (Suit.HEARTS, Suit.SPADES) and p_last.level == 2 \
                and p_last.suit == Suit.NOTRUMP:
            m = Suit.CLUBS if L[Suit.CLUBS] >= L[Suit.DIAMONDS] else Suit.DIAMONDS
            return bid(3, m, why=f"Multi-Landy: my minor is {m.to_char()}")
        pml = next((b_ for b_ in state.partner_bids if not b_.is_pass), None)
        if (ML_BACK_MAJOR and ml.level == 2 and ml.suit == Suit.NOTRUMP and pml is not None
                and pml.level == 2 and pml.suit in (Suit.HEARTS, Suit.SPADES)
                and p_last.level == 3 and p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)):
            M2 = pml.suit
            if L[M2] >= 4 and e.hcp >= 9:
                return bid(4, M2, why=f"Multi-Landy: back to partner's {M2.to_char()} (4 cards)")
            if L[M2] >= 3:
                cand = bid(3, M2, why=f"Multi-Landy: back to partner's {M2.to_char()} (3 cards)")
                if _is_legal_bid(cand, state):
                    return cand
            return passb(why=f"Multi-Landy: partner's {p_last.suit.to_char()}, short in the major")
        if p_last.suit is not None and p_last.level <= 3 and p_last.suit != Suit.NOTRUMP \
                and L[p_last.suit] >= 3 and not (ml.suit == Suit.CLUBS and p_last.suit == Suit.DIAMONDS):
            return passb(why=f"Multi-Landy: partner chose {p_last.suit.to_char()}")

    op = state.opening_bid
    if (my_first.level == 2 and my_first.suit == Suit.CLUBS
            and my_first.alert
            and op is not None and op.level == 1
            and op.suit == Suit.NOTRUMP
            and p_last.level == 2 and p_last.suit == Suit.DIAMONDS):
        sp = e.suit_lengths[Suit.SPADES]
        hr = e.suit_lengths[Suit.HEARTS]
        if hr >= sp:
            return bid(2, Suit.HEARTS,
                       why=f"Landy pass-or-correct → {hr}♥")
        return bid(2, Suit.SPADES,
                   why=f"Landy pass-or-correct → {sp}♠")

    mine = _michaels_by(state, state.seat, system)
    if mine is not None and mine[1]:
        minor = (Suit.CLUBS if e.suit_lengths[Suit.CLUBS] >= e.suit_lengths[Suit.DIAMONDS]
                 else Suit.DIAMONDS)
        if p_last.level == 2 and p_last.suit == Suit.NOTRUMP:
            lvl = _cheapest_level_over_auction(state, minor)
            if lvl <= 4:
                return bid(lvl, minor, why=f"Michaels: my minor is "
                                           f"{minor.to_char()}")
        if p_last.suit == Suit.CLUBS and p_last.level == 3:
            if minor == Suit.CLUBS:
                return passb(why="Michaels: clubs is my minor")
            cand = bid(3, Suit.DIAMONDS, why="Michaels: correct to diamonds")
            if _is_legal_bid(cand, state):
                return cand

    if (OVC_X_ANSWER and p_last.is_double and my_suit not in (None, Suit.NOTRUMP)
            and state.last_non_pass is not None
            and (state.last_non_pass[0] == state.seat.partner()
                 or state.last_non_pass[1].is_redouble)):
        theirs = [b_ for s_, b_ in state.bids
                  if s_ not in (state.seat, state.seat.partner())
                  and not (b_.is_pass or b_.is_double or b_.is_redouble)]
        pbids = [b_ for b_ in state.partner_bids if not b_.is_pass]
        if (theirs and theirs[-1].suit not in (None, Suit.NOTRUMP)
                and 2 <= theirs[-1].level <= 3 and len(pbids) == 1):
            used = ({b_.suit for b_ in theirs} | {my_suit}
                    | {b_.suit for b_ in state.my_bids if not b_.is_pass})
            for x in sorted((x for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                             if x not in used and e.suit_lengths.get(x, 0) >= 4),
                            key=lambda x: (_cheapest_level_over_auction(state, x),
                                           -e.suit_lengths.get(x, 0))):
                lv = _cheapest_level_over_auction(state, x)
                if lv <= 3:
                    return bid(lv, x, why=f"Partner's competitive X: four-card {x.to_char()}")
            lv = _cheapest_level_over_auction(state, my_suit)
            if my_length >= 5 and lv <= 3:
                return bid(lv, my_suit, why=f"Partner's competitive X: rebid my "
                                            f"{my_length}-card {my_suit.to_char()}")

    if p_last.is_double or p_last.is_redouble:
        return passb(why="Overcaller rebid — partner's X/XX, pass")

    if p_last.suit == my_suit:
        if (LIMIT_ACCEPT_LTC and my_suit in (Suit.HEARTS, Suit.SPADES)
                and p_last.level == 3 and p_last.suit == my_suit):
            if e.losers <= 5:
                return bid(4, my_suit, why=f"Accept the raise of my overcall: {e.losers} losers")
            return passb(why=f"Decline the raise: {e.losers} losers")
        if (my_suit in (Suit.HEARTS, Suit.SPADES)
                and p_last.level == 3
                and p_last.level < 5):
            has_void = e.voids >= 1
            has_shortness = e.singletons >= 1 or has_void
            has_extra_trump = my_length >= 6
            has_long_side = any(
                e.suit_lengths.get(s, 0) >= 5
                for s in (Suit.CLUBS, Suit.DIAMONDS,
                          Suit.HEARTS, Suit.SPADES)
                if s != my_suit)
            if hcp >= 14:
                return bid(4, my_suit,
                           why=f"Accept limit raise to 4{my_suit.to_char()} "
                               f"(14+ HCP)")
            if hcp >= 13 and (has_extra_trump or has_long_side
                              or has_shortness):
                return bid(4, my_suit,
                           why=f"Accept limit raise to 4{my_suit.to_char()} "
                               f"(13+ HCP + distributional extras)")
            if (hcp >= 10 and my_length >= 5 and has_long_side
                    and has_void):
                return bid(4, my_suit,
                           why=f"Accept limit raise to 4{my_suit.to_char()} "
                               f"(5-5 with void = playing strength)")
        if OVC_EXTRAS_GAME and hcp >= 15 and my_length >= 6 and p_last.suit == my_suit:
            game = 4 if my_suit in (Suit.HEARTS, Suit.SPADES) else 5
            if p_last.level >= game and OVC_EXTRAS_PASS:
                return passb(why=f"Overcaller rebid — partner bid game, pass")
            if my_suit in (Suit.HEARTS, Suit.SPADES) and p_last.level == 2:
                cand = bid(4, my_suit, why=f"Overcaller rebid — extras + long suit: "
                                           f"game opposite the raise")
                if _is_legal_bid(cand, state):
                    return cand
        if hcp >= 15 and my_length >= 6 \
                and p_last.level < 5:
            return bid(p_last.level + 1, my_suit,
                       why=f"Overcaller rebid — extras + long suit,"
                           f"jump to {p_last.level + 1}{my_suit.to_char()}")
        return passb(why="Overcaller rebid — partner raised, minimum, pass")

    opener_suit = (state.opening_bid.suit
                   if state.opening_bid is not None
                   and state.opening_bid.suit is not None
                   and state.opening_bid.suit != Suit.NOTRUMP
                   else None)
    if (opener_suit is not None
            and p_last.suit == opener_suit
            and my_suit in (Suit.HEARTS, Suit.SPADES,
                            Suit.DIAMONDS, Suit.CLUBS)):
        if hcp >= 16 and my_suit in (Suit.HEARTS, Suit.SPADES):
            for ctrl in (Suit.CLUBS, Suit.DIAMONDS,
                         Suit.HEARTS, Suit.SPADES):
                if ctrl == opener_suit or ctrl == my_suit:
                    continue
                if _BID_RANK[ctrl] < _BID_RANK[my_suit]:
                    return bid(p_last.level + 1, ctrl, alert=True,
                               why="Control bid after UCB (16+ HCP)")
            return bid(4, my_suit,
                       why="Accept UCB to game (16+, no cheap control)")
        if hcp >= 13 and my_suit in (Suit.HEARTS, Suit.SPADES):
            return bid(4, my_suit,
                       why="Accept UCB to 4M (13-15 HCP, sound overcall)")
        if hcp >= 14 and my_suit in (Suit.CLUBS, Suit.DIAMONDS):
            if _has_stopper(e, opener_suit):
                cand = bid(3, Suit.NOTRUMP, why="Accept UCB: 3NT, stopper")
                if _is_legal_bid(cand, state):
                    return cand
            cand = bid(5, my_suit, why=f"Accept UCB: 5{my_suit.to_char()} "
                                       f"({hcp} HCP)")
            if _is_legal_bid(cand, state):
                return cand
        new_level = max(3, p_last.level + 1)
        if UCB_DECLINE_CHEAP and new_level <= 4:
            new_level = _cheapest_level_over_auction(state, my_suit)
        if new_level <= 4:
            return bid(new_level, my_suit,
                       why=f"Decline UCB: {new_level}{my_suit.to_char()} "
                           "(minimum overcall)")

    if p_last.suit is not None and p_last.suit != Suit.NOTRUMP:
        mine_nb = [b_ for b_ in state.my_bids if not b_.is_pass]
        raise_ok = True
        if OVC_RAISE_GATE:
            if not _is_legal_bid(bid(p_last.level + 1, p_last.suit), state):
                raise_ok = False
            elif len(mine_nb) >= 2 and mine_nb[-1].is_double:
                if hcp <= 16 and p_last.level == _cheapest_level_over_auction_before(state, p_last):
                    return passb(why="Overcaller rebid — partner's forced answer to my double: pass")
                raise_ok = False
            elif (mine_nb and mine_nb[0].suit == Suit.NOTRUMP
                  and (mine_nb[0].level == 1
                       or (state.opening_bid is not None and state.opening_bid.level == 1))
                  and p_last.level == _cheapest_level_over_auction_before(state, p_last)):
                raise_ok = False
        if (raise_ok and e.suit_lengths.get(p_last.suit, 0) >= 3
                and hcp >= 13
                and p_last.level < 4):
            return bid(p_last.level + 1, p_last.suit,
                       why=f"Overcaller rebid — raising partner's "
                           f"{p_last.suit.to_char()} with support")
        if (p_last.suit in (Suit.HEARTS, Suit.SPADES)
                and e.suit_lengths.get(p_last.suit, 0) == 2
                and e.suit_hcp.get(p_last.suit, 0) >= 3
                and hcp >= 15 and p_last.level < 4):
            return bid(p_last.level + 1, p_last.suit,
                       why=f"Overcaller rebid — honour-doubleton raise of "
                           f"partner's {p_last.suit.to_char()} ({hcp} HCP)")
        already_rebid = sum(1 for b in state.my_bids if b.suit == my_suit) >= 2
        if my_length >= 6 and hcp >= 11 and not already_rebid:
            new_level = max(my_first.level + 1, p_last.level + 1)
            if OVC_REBID_SILENT and my_length <= 6 and (
                    p_last.suit not in (Suit.HEARTS, Suit.SPADES, Suit.CLUBS, Suit.DIAMONDS)
                    or p_last.suit != my_suit):
                new_level = _cheapest_level_over_auction(state, my_suit)
                if new_level > 3 or (new_level == 3 and hcp < 13):
                    return passb(why=f"Overcaller rebid — 6+ {my_suit.to_char()}, no rebid "
                                     f"at the {new_level} level with {hcp} HCP")
            if new_level <= 4:
                return bid(new_level, my_suit,
                           why=f"Overcaller rebid — 6+ {my_suit.to_char()}")

    if (CUE_CONT and my_suit not in (None, Suit.NOTRUMP)
            and my_length >= (4 if _partner_acted_first(state) else 5)
            and p_last.suit not in (None, Suit.NOTRUMP, my_suit)
            and not p_last.is_double and not p_last.is_redouble
            and (p_last.suit in state.suit_bid_by_opps and p_last.level >= 3
                 or OVC_CUE2 and p_last.level >= 4
                 and any(b.suit == my_suit or b.suit in state.suit_bid_by_opps
                         for b in state.partner_bids[:-1] if not b.is_pass))):
        cue = _cue_continuation(state, e, trump=my_suit)
        if cue is not None:
            return cue
    return passb(why="Overcaller rebid — no clear extras, pass")

ADV_2NT_W2 = os.environ.get("BIQ_ADV_2NT_W2", "0") == "1"
ADV_2NT_2C = os.environ.get("BIQ_ADV_2NT_2C", "1") == "1"
W2_NO_RELAY = os.environ.get("BIQ_W2_NO_RELAY", "0") == "1"


def _adv_2nt_ovc(state, e: HandEval, system) -> Optional[Bid]:
    if not (ADV_2NT_W2 or ADV_2NT_2C):
        return None
    op = state.opening_bid
    if (op is None or state.opener_seat != state.seat.next() or op.level != 2
            or any(not b_.is_pass for b_ in state.my_bids) or len(state.partner_bids) != 1
            or not _is_call(state.partner_bids[0], 2, Suit.NOTRUMP)
            or len([b_ for _, b_ in state.bids if not b_.is_pass]) != 2
            or not state.bids or not state.bids[-1][1].is_pass):
        return None
    L = e.suit_lengths
    if ADV_2NT_W2 and op.suit in (Suit.HEARTS, Suit.SPADES):
        if getattr(state.partner_bids[0], "alert", False):
            return None
        their = _their_system(state.seat, system)
        if _strong_two(op, their):
            return None
        if e.hcp >= 8:
            return bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP opposite partner's natural 2NT over their weak two")
        return None
    if ADV_2NT_2C and op.suit == Suit.CLUBS and _strong_club(_their_system(state.seat, system)):
        if L[Suit.HEARTS] >= 4 and e.hcp >= 9:
            return bid(4, Suit.HEARTS, why="4H: partner's 2NT over their natural 2C shows the red suits; "
                                           f"four hearts, {e.hcp} HCP")
        s_ = Suit.HEARTS if L[Suit.HEARTS] >= L[Suit.DIAMONDS] else Suit.DIAMONDS
        return bid(3, s_, why=f"3{s_.to_char()}: preference, partner's 2NT over their natural 2C "
                              "shows the red suits")
    return None


def _adv_compete_spot(state, e: HandEval, system):
    op = state.opening_bid
    if op is None or op.suit is None or op.suit == Suit.NOTRUMP:
        return None
    if state.opener_seat in (state.seat, state.seat.partner()) or state.my_bids:
        return None
    their = _their_system(state.seat, system)
    if op.level == 1 and op.suit == Suit.CLUBS and _strong_club(their):
        return None
    if op.level == 2 and op.suit == Suit.CLUBS and getattr(their, "strong_open_call", "2C") == "2C":
        return None
    if len(state.partner_bids) != 1:
        return None
    pb = state.partner_bids[0]
    if pb.is_double or pb.is_redouble or pb.suit is None or pb.suit == Suit.NOTRUMP or getattr(pb, "alert", False):
        return None
    P = pb.suit
    pi = next((i for i, (s_, b_) in enumerate(state.bids) if s_ == state.seat.partner() and not b_.is_pass), None)
    if pi is None:
        return None
    opp_seats = (state.seat.next(), state.seat.partner().next())
    if any(s_ in opp_seats and not b_.is_pass and b_.suit == P for s_, b_ in state.bids[:pi]):
        return None
    if not any(s_ in opp_seats and not (b_.is_pass or b_.is_double or b_.is_redouble)
               for s_, b_ in state.bids[pi + 1:]):
        return None
    n = e.suit_lengths[P]
    if n < 3:
        return None
    return P, _cheapest_level_over_auction(state, P), n


def _adv_partner_len(state) -> int:
    pi = next(i for i, (s_, b_) in enumerate(state.bids) if s_ == state.seat.partner() and not b_.is_pass)
    pb = state.bids[pi][1]
    top = next((b_ for _s, b_ in reversed(state.bids[:pi])
                if not (b_.is_pass or b_.is_double or b_.is_redouble) and b_.suit is not None), None)
    cheap = 1 if top is None else (top.level if _BID_RANK[pb.suit] > _BID_RANK[top.suit] else top.level + 1)
    return 6 if pb.level > cheap else 5


def _adv_compete(state, e: HandEval, system) -> Optional[Bid]:
    sp = _adv_compete_spot(state, e, system)
    if sp is None:
        return None
    P, lvl, n = sp
    if ADV_COMPETE == 9:
        ok = lvl <= 5
    elif ADV_COMPETE == 1:
        ok = (lvl <= 3 and lvl <= n + _adv_partner_len(state) - 7
              and not state.vulnerability.is_vulnerable(state.seat))
    else:
        return None
    if not ok:
        return None
    cand = bid(lvl, P, why=f"{lvl}{P.to_char()}: compete in partner's suit, {n} trumps, {e.hcp} HCP")
    return cand if _is_legal_bid(cand, state) else None


def _advance_partner_overcall(state, e: HandEval, system) -> Bid:
    if state.my_bids:
        first_my_bid = state.my_bids[0]
        is_overcall = (
            not first_my_bid.is_pass
            and not first_my_bid.is_double
            and not first_my_bid.is_redouble
            and first_my_bid.suit is not None
            and first_my_bid.suit != Suit.NOTRUMP
        )
        if is_overcall:
            return _overcaller_rebid(state, e, system)

    a2 = _adv_2nt_ovc(state, e, system)
    if a2 is not None:
        return a2

    p_last = state.partner_bids[-1]
    hcp = e.hcp

    op = state.opening_bid
    if (_ijo(system) and op is not None and op.level == 1 and op.suit not in (None, Suit.NOTRUMP)
            and state.opener_seat == state.seat.next()
            and not any(not b_.is_pass for b_ in state.my_bids)
            and len(state.partner_bids) == 1 and p_last.suit not in (None, Suit.NOTRUMP)
            and p_last.level == (2 if _BID_RANK[p_last.suit] > _BID_RANK[op.suit] else 3)
            and len([b_ for _, b_ in state.bids if not b_.is_pass]) == 2):
        P, L = p_last.suit, e.suit_lengths
        if P in (Suit.HEARTS, Suit.SPADES) and L[P] >= 2:
            sp = hcp + (3 * e.voids + 2 * e.singletons + e.doubletons if L[P] >= 3 else 0)
            if hcp >= 10 or (p_last.level == 3 and sp >= 7):
                return bid(4, P, why=f"4{P.to_char()}: game opposite partner's intermediate jump")
            if hcp >= 8 and p_last.level == 2:
                return bid(3, P, why=f"3{P.to_char()}: invite opposite partner's intermediate jump")
        if P in (Suit.CLUBS, Suit.DIAMONDS) and _has_stopper(e, op.suit):
            if hcp >= 11:
                return bid(3, Suit.NOTRUMP, why="3NT: their suit held, partner's intermediate jump")
            if hcp >= 9 and p_last.level == 2:
                return bid(2, Suit.NOTRUMP, why="2NT: invite opposite partner's intermediate jump")
        if P in (Suit.CLUBS, Suit.DIAMONDS) and L[P] >= 2 and hcp >= 13:
            return bid(5, P, why=f"5{P.to_char()}: game opposite partner's intermediate jump")
        if (P in (Suit.CLUBS, Suit.DIAMONDS) and p_last.level == 2
                and (L[P] >= 3 and 8 <= hcp or L[P] == 2 and 10 <= hcp)):
            return bid(3, P, why=f"3{P.to_char()}: raise partner's intermediate jump")

    # Textbook principle: when partner has placed the contract at a
    # game level (4M, 3NT, 5m, or any 6/7), respect their judgment.
    # We've already had our say if we've taken any prior action.
    # Re-bidding after partner's game signoff is the trademark of
    # a panicked auction (deal #31: doubled then cuebid → partner
    # ended in 4H → we "corrected" to 5D for -1400 X-vul). Without
    # a known reason to override (very rare), PASS.
    have_already_spoken = any(
        (not bb.is_pass) for bb in state.my_bids)
    is_partner_game_signoff = (
        not p_last.is_pass and not p_last.is_double
        and not p_last.is_redouble and p_last.suit is not None
        and ((p_last.suit == Suit.NOTRUMP and p_last.level >= 3)
             or (p_last.suit in (Suit.HEARTS, Suit.SPADES)
                 and p_last.level >= 4)
             or (p_last.suit in (Suit.CLUBS, Suit.DIAMONDS)
                 and p_last.level >= 5)
             or p_last.level >= 6))
    if (X_4NT_MINOR and p_last.level == 4 and p_last.suit == Suit.NOTRUMP
            and state.my_bids and all(bb.is_double or bb.is_pass for bb in state.my_bids)
            and any(bb.is_double for bb in state.my_bids)):
        L = e.suit_lengths
        m = Suit.CLUBS if L[Suit.CLUBS] > L[Suit.DIAMONDS] else Suit.DIAMONDS
        cand = bid(5, m, why=f"5{m.to_char()}: my minor for partner's 4NT (both minors)")
        if _is_legal_bid(cand, state):
            return cand
    if (X_SLAM_VOID and have_already_spoken and p_last.level == 5
            and p_last.suit not in (None, Suit.NOTRUMP)
            and all(bb.is_double or bb.is_pass for bb in state.my_bids)
            and any(bb.is_double for bb in state.my_bids)
            and state.opening_bid is not None and state.opening_bid.suit not in (None, Suit.NOTRUMP)
            and state.opening_bid.level >= 3
            and e.suit_lengths.get(state.opening_bid.suit, 0) == 0
            and e.suit_lengths.get(p_last.suit, 0) >= 4 and e.hcp >= 13):
        cand = bid(6, p_last.suit, why=f"6{p_last.suit.to_char()}: void in their suit, "
                                       f"{e.suit_lengths[p_last.suit]} of partner's suit")
        if _is_legal_bid(cand, state):
            return cand
    if have_already_spoken and is_partner_game_signoff:
        return passb(why="Respect partner's game signoff "
                         f"({p_last.level}{p_last.suit.to_char()})")

    op = state.opening_bid
    if (STRONG1C_DEF and _strong_club(_their_system(state.seat, system)) and op is not None
            and op.level == 1 and op.suit == Suit.CLUBS
            and state.opener_seat not in (state.seat, state.seat.partner())
            and len(state.partner_bids) == 1 and not have_already_spoken
            and p_last.suit not in (None, Suit.NOTRUMP) and not p_last.alert
            and 3 <= hcp <= 10):
        n = e.suit_lengths[p_last.suit]
        if n >= 4:
            lvl = min(4, n - 1)
            cand = bid(lvl, p_last.suit, why=f"{lvl}{p_last.suit.to_char()}: "
                                             f"{n}-card raise over their strong 1C")
            if lvl > p_last.level and _is_legal_bid(cand, state):
                return cand
        if S1C_RAISE3 and n == 3 and hcp >= 4:
            lvl = _cheapest_level_over_auction(state, p_last.suit)
            cand = bid(lvl, p_last.suit, why=f"{lvl}{p_last.suit.to_char()}: three-card raise "
                                             f"over their strong 1C")
            if lvl <= 2 and _is_legal_bid(cand, state):
                return cand

    mich = _partner_michaels(state, system)
    if mich is not None and not any(not b.is_pass for b in state.my_bids):
        majors, minor_unknown = mich
        best = max(majors, key=lambda m: (e.suit_lengths.get(m, 0),
                                         m == Suit.HEARTS))
        blen = e.suit_lengths.get(best, 0)
        if blen >= 3 or (not minor_unknown) or blen >= 2 and hcp <= 5:
            lvl = _cheapest_level_over_auction(state, best)
            if hcp >= 13 and blen >= 3:
                lvl = max(lvl, 4)
            elif 10 <= hcp <= 12 and blen >= 3:
                lvl = max(lvl, 3)
            contested = (state.last_non_pass is not None
                         and state.last_non_pass[0] != state.seat.partner())
            if lvl <= 4 and not (contested and lvl >= 4 and hcp < 8 and blen < 4):
                return bid(lvl, best, why=f"Advance Michaels: {blen} "
                                          f"{best.to_char()} ({hcp} HCP)")
        cand = bid(2, Suit.NOTRUMP, alert=True,
                   why="Advance Michaels: 2NT asks for partner's minor")
        if _is_legal_bid(cand, state):
            return cand
        lvl = _cheapest_level_over_auction(state, Suit.CLUBS)
        if lvl <= 3:
            return bid(lvl, Suit.CLUBS, why="Advance Michaels: clubs, "
                                            "pass or correct")

    op = state.opening_bid
    if (op is not None and op.level == 1 and op.suit == Suit.NOTRUMP
            and p_last.level == 2 and p_last.suit == Suit.CLUBS
            and (p_last.alert or system.has("def.1nt.landy"))
            and len(state.partner_bids) == 1):
        sp = e.suit_lengths[Suit.SPADES]
        hr = e.suit_lengths[Suit.HEARTS]
        if sp >= 4 and sp >= hr:
            level = 4 if hcp >= 10 else 2
            return bid(level, Suit.SPADES,
                       why=f"Advance Landy: {sp}♠ ≥ {hr}♥, {hcp} HCP")
        if hr >= 4:
            level = 4 if hcp >= 10 else 2
            return bid(level, Suit.HEARTS,
                       why=f"Advance Landy: {hr}♥, {hcp} HCP")
        if sp >= 3 and sp > hr:
            return bid(2, Suit.SPADES,
                       why=f"Landy preference: {sp}♠ > {hr}♥ "
                           f"({hcp} HCP)")
        if hr >= 3 and hr > sp:
            return bid(2, Suit.HEARTS,
                       why=f"Landy preference: {hr}♥ > {sp}♠ "
                           f"({hcp} HCP)")
        return bid(2, Suit.DIAMONDS, alert=True,
                   why=f"Landy 2♦ pass-or-correct: {sp}-{hr} "
                       f"majors equal, {hcp} HCP")

    if (op is not None and op.level == 1 and op.suit == Suit.NOTRUMP
            and system.has("def.1nt.multi_landy") and p_last.alert
            and p_last.level == 2 and p_last.suit != Suit.CLUBS
            and len(state.partner_bids) == 1 and not state.my_bids):
        sp = e.suit_lengths[Suit.SPADES]
        hr = e.suit_lengths[Suit.HEARTS]
        if p_last.suit == Suit.DIAMONDS:
            if hcp >= 12:
                return bid(3, Suit.DIAMONDS, alert=True,
                           why=f"Multi-Landy 3D: ask for the major ({hcp} HCP)")
            if hr >= 3 and (sp <= 1 or (sp == 2 and hcp >= 9)):
                return bid(2, Suit.SPADES, alert=True,
                           why=f"Multi-Landy 2S: pass with spades, else 3H ({sp}-{hr})")
            return bid(2, Suit.HEARTS, alert=True,
                       why=f"Multi-Landy 2H: pass or correct ({sp}-{hr})")
        if p_last.suit in (Suit.HEARTS, Suit.SPADES):
            M = p_last.suit
            fit = e.suit_lengths[M]
            if fit >= 4 and hcp >= 10:
                return bid(4, M, why=f"Multi-Landy: game in {M.to_char()}, {fit} cards")
            if fit >= 3 and hcp >= 11:
                return bid(3, M, why=f"Multi-Landy: invite in {M.to_char()}")
            if fit >= 2:
                return passb(why=f"Multi-Landy: play 2{M.to_char()} ({fit} cards)")
            return bid(2, Suit.NOTRUMP, alert=True,
                       why="Multi-Landy 2NT: short in the major, which minor?")
        if p_last.suit == Suit.NOTRUMP:
            m = Suit.CLUBS if e.suit_lengths[Suit.CLUBS] >= e.suit_lengths[Suit.DIAMONDS] \
                else Suit.DIAMONDS
            return bid(3, m, why=f"Multi-Landy 2NT: choose {m.to_char()}")

    def _min_legal_level(suit: Suit) -> int:
        highest_level, highest_suit = 0, None
        for _seat, b in state.bids:
            if b.is_pass or b.is_double or b.is_redouble:
                continue
            if b.suit is None:
                continue
            if (b.level > highest_level
                    or (b.level == highest_level
                        and highest_suit is not None
                        and _BID_RANK[b.suit] > _BID_RANK[highest_suit])):
                highest_level, highest_suit = b.level, b.suit
        if highest_suit is None:
            return 1
        if _BID_RANK[suit] > _BID_RANK[highest_suit]:
            return highest_level
        return highest_level + 1

    if p_last.is_double:
        responder_lho = (state.lho_bids
                         and state.opener_seat is not None
                         and state.opener_seat != state.seat.next())
        if (system.has("comp.responsive_double")
                and responder_lho and state.lho_bids):
            lho_last = state.lho_bids[-1]
            opener_suit = state.opening_bid.suit
            if (opener_suit is not None
                    and opener_suit != Suit.NOTRUMP
                    and not lho_last.is_pass
                    and not lho_last.is_double
                    and lho_last.suit == opener_suit
                    and 6 <= hcp <= 10):
                unbid_pair = [s for s in (Suit.SPADES, Suit.HEARTS,
                                          Suit.DIAMONDS, Suit.CLUBS)
                              if s != opener_suit]
                long_pair = sorted(
                    unbid_pair,
                    key=lambda s: e.suit_lengths.get(s, 0),
                    reverse=True,
                )
                if (e.suit_lengths.get(long_pair[0], 0) >= 3
                        and e.suit_lengths.get(long_pair[1], 0) >= 3
                        and _is_legal_bid(double(), state)):
                    return double(why="Responsive double — pick a suit")

        opener_lvl = state.opening_bid.level if state.opening_bid else 1

        if hcp >= 11:
            for m in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths[m] >= 7 and e.losers <= 4:
                    return bid(6, m,
                               why=f"Slam after takeout X: "
                                   f"7+{m.to_char()}, LTC≤4")

        if (hcp >= 12 and opener_lvl >= 3
                and e.suit_lengths.get(state.opening_bid.suit, 0) <= 1):
            for m in (Suit.SPADES, Suit.HEARTS):
                if e.suit_lengths[m] >= 6:
                    cue_lvl = state.opening_bid.level + 1
                    return bid(cue_lvl, state.opening_bid.suit, alert=True,
                               why=f"Cuebid slam try: 6+{m.to_char()}, "
                                   f"{hcp} HCP after takeout X")

        if hcp >= 12 and opener_lvl <= 2:
            return bid(opener_lvl + 1, state.opening_bid.suit, alert=True,
                       why=f"Cuebid {opener_lvl+1}{state.opening_bid.suit.to_char()}: "
                           f"GF after partner's takeout X ({hcp} HCP)")
        op_ = state.opening_bid
        if (X1NT_PEN and op_.level == 1 and op_.suit == Suit.NOTRUMP
                and len(state.partner_bids) == 1 and state.partner_bids[0].is_double
                and not any(not b_.is_pass for b_ in state.rho_bids + state.lho_bids
                            if b_ is not op_) and hcp >= 5):
            return passb(why="Pass partner's penalty X of their 1NT")
        majors = (Suit.SPADES, Suit.HEARTS)
        if TOX_ADV_LONG:
            majors = sorted(majors, key=lambda m: -e.suit_lengths[m])
            for m in majors:
                if (m != state.opening_bid.suit and e.suit_lengths[m] >= 6
                        and 4 <= hcp <= 8 and opener_lvl == 1):
                    cand = bid(3, m, why=f"Advance takeout double: jump in my "
                                         f"{e.suit_lengths[m]}-card {m.to_char()}")
                    if _is_legal_bid(cand, state):
                        return cand
                break
        for m in majors:
            if m == state.opening_bid.suit:
                continue
            if e.suit_lengths[m] >= 4:
                lvl = _min_legal_level(m)
                if 9 <= hcp <= 11 and opener_lvl <= 2:
                    lvl = max(lvl, opener_lvl + 1)
                if opener_lvl >= 3 and e.suit_lengths[m] >= 5 and hcp >= 6:
                    lvl = max(lvl, 4)
                min_hcp_for_lvl = {1: 0, 2: 6, 3: 9, 4: 12}.get(lvl, 14)
                if hcp < min_hcp_for_lvl:
                    continue
                return bid(lvl, m, why=f"Advance takeout double: 4-card major")
        non_opener = [s for s in (Suit.DIAMONDS, Suit.CLUBS,
                                  Suit.HEARTS, Suit.SPADES)
                      if s != state.opening_bid.suit]
        long_first = sorted(non_opener,
                            key=lambda s: -e.suit_lengths.get(s, 0))
        forced_high = opener_lvl >= 3
        if (opener_lvl >= 4 and state.last_non_pass is not None
                and state.last_non_pass[1].is_double
                and state.last_non_pass[0] == state.seat.partner()
                and hcp < 10
                and not any(e.suit_lengths.get(x, 0) >= 5 for x in
                            (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
                            if x != state.opening_bid.suit)):
            return passb(why="Leave partner's double of their 4-level preempt in")
        doubled = next((b for _s, b in reversed(state.bids)
                        if not (b.is_pass or b.is_double or b.is_redouble)),
                       None)
        forced = forced_high or (state.last_non_pass is not None
                                 and state.last_non_pass[0] == state.seat.partner()
                                 and state.last_non_pass[1].is_double
                                 and doubled is not None
                                 and doubled.suit not in (None, Suit.NOTRUMP))
        if forced and doubled is not None and doubled.suit != Suit.NOTRUMP:
            tl = e.suit_lengths.get(doubled.suit, 0)
            one_lvl_ok = not (X_PASS_6 and doubled.level == 1) or tl >= 6
            if one_lvl_ok and (tl >= 5 or (tl >= 4 and e.suit_hcp.get(doubled.suit, 0) >= 4)):
                return passb(why=f"Pass partner's double for penalty: "
                                 f"{tl} {doubled.suit.to_char()}")
        for m in long_first:
            if e.suit_lengths.get(m, 0) >= 5:
                lvl = _min_legal_level(m)
                min_hcp_for_lvl = {1: 0, 2: 6, 3: 9, 4: 12}.get(lvl, 14)
                if forced and (lvl <= 3 or forced_high):
                    min_hcp_for_lvl = 0
                if (forced_high and hcp >= 13 and _has_stopper(e, state.opening_bid.suit)
                        and m in (Suit.CLUBS, Suit.DIAMONDS)):
                    break
                if hcp < min_hcp_for_lvl:
                    continue
                return bid(lvl, m,
                           why=f"Advance takeout double: longest "
                               f"{e.suit_lengths[m]}-card suit "
                               f"({m.to_char()})")
        if hcp >= 8 and _has_stopper(e, state.opening_bid.suit) and e.is_balanced:
            nt_level = 3 if opener_lvl >= 3 else (2 if opener_lvl == 2 else 1)
            return bid(nt_level, Suit.NOTRUMP,
                       why=f"Advance takeout dbl: {nt_level}NT (stopper)")
        if hcp >= 11 and opener_lvl <= 2:
            return bid(opener_lvl + 1, state.opening_bid.suit, alert=True,
                       why="Cuebid: game interest after takeout double")
        opp_suits = set(state.suit_bid_by_opps)
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if m in opp_suits:
                continue
            if e.suit_lengths[m] >= 4:
                lvl = _min_legal_level(m)
                min_hcp_for_lvl = {1: 0, 2: 6, 3: 9, 4: 12}.get(lvl, 14)
                if forced and (lvl <= 3 or forced_high):
                    min_hcp_for_lvl = 0
                if hcp < min_hcp_for_lvl:
                    continue
                return bid(lvl, m, why="Advance takeout double: minor")
        if forced:
            unbid = [x for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                     if x not in opp_suits and e.suit_lengths[x] >= 3]
            if unbid:
                m = max(unbid, key=lambda x: (e.suit_lengths[x], -_min_legal_level(x)))
                lvl = _min_legal_level(m)
                if lvl <= 3:
                    return bid(lvl, m, why=f"Advance takeout double: best unbid suit "
                                           f"({e.suit_lengths[m]} {m.to_char()})")
        return passb()

    i_doubled = any(b.is_double for b in state.my_bids)
    opener_suit_now = state.opening_bid.suit if state.opening_bid else None
    if CUE_REPLY_ORDER and i_doubled:
        idx_x = max(i for i, (s_, b_) in enumerate(state.bids) if s_ == state.seat and b_.is_double)
        cue_after = any(s_ == state.seat.partner() and not b_.is_pass and not b_.is_double
                        for s_, b_ in state.bids[idx_x + 1:])
    else:
        cue_after = True
    if (i_doubled and cue_after
            and state.my_bids[-1].is_double
            and opener_suit_now is not None
            and p_last.suit == opener_suit_now
            and p_last.level > state.opening_bid.level
            and not p_last.is_pass and not p_last.is_double):
        best_major = None
        best_len = 0
        for m in (Suit.SPADES, Suit.HEARTS):
            if CUE_REPLY_ORDER and m in state.suit_bid_by_opps:
                continue
            if e.suit_lengths.get(m, 0) > best_len:
                best_len = e.suit_lengths[m]
                best_major = m
        if best_major is not None and best_len >= 4:
            lvl = _min_legal_level(best_major)
            return bid(lvl, best_major, alert=True,
                       why=f"Reply to cuebid: showing {best_len} "
                           f"{best_major.to_char()} ({hcp} HCP)")
        for m in (Suit.DIAMONDS, Suit.CLUBS):
            if m == opener_suit_now:
                continue
            if e.suit_lengths.get(m, 0) >= 4:
                lvl = _min_legal_level(m)
                return bid(lvl, m, alert=True,
                           why=f"Reply to cuebid: {m.to_char()} suit, "
                               f"no major")
        nt_lvl = _min_legal_level(Suit.NOTRUMP)
        return bid(nt_lvl, Suit.NOTRUMP, alert=True,
                   why="Reply to cuebid: NT, no clear strain")

    est = None
    if (state.my_bids and all(b.is_double for b in state.my_bids)
            and p_last.suit is not None and p_last.suit != Suit.NOTRUMP
            and not p_last.is_double):
        est = _partner_answer_strength(state)
    if est is not None:
        ps = p_last.suit
        support = e.suit_lengths.get(ps, 0)
        game = 3 if ps == Suit.NOTRUMP else (4 if ps in (Suit.HEARTS, Suit.SPADES) else 5)
        if (WEAK2_X_NT and ps in (Suit.CLUBS, Suit.DIAMONDS) and e.is_balanced
                and state.opening_bid is not None and state.opening_bid.level == 2
                and hcp >= 17 and all(_has_stopper(e, x) for x in set(state.suit_bid_by_opps))):
            cand = bid(3, Suit.NOTRUMP, why=f"3NT: {hcp} balanced after my double, "
                                            f"their suit stopped")
            if _is_legal_bid(cand, state):
                return cand
        if support >= 4:
            tight = TOX_RAISE_TIGHT and hcp <= 18
            t = 2 if tight else 0
            total = (hcp + est + (2 * e.voids + e.singletons if tight
                                  else 3 * e.voids + 2 * e.singletons))
            if total >= 25 + t or (game == 5 and total >= 28 + t):
                lvl = game
            elif total >= 23 + t:
                lvl = min(p_last.level + 2, game - 1)
            elif total >= 21 + t:
                lvl = p_last.level + 1
            else:
                lvl = 0
            if lvl and lvl >= _cheapest_level_over_auction(state, ps) and lvl <= game:
                return bid(lvl, ps, why=f"Raise partner's answer to my X: "
                                        f"{support} cards, ~{total} combined")
        opp = list(state.suit_bid_by_opps)
        if hcp >= 18 and all(_has_stopper(e, x) for x in opp):
            nt = _cheapest_level_over_auction(state, Suit.NOTRUMP)
            lvl = 3 if hcp + est >= 25 else 2
            if nt <= lvl:
                return bid(lvl, Suit.NOTRUMP, why=f"{lvl}NT: {hcp} HCP after "
                                                  f"partner answered my double")
        if hcp >= 17:
            for x in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
                if (x not in opp and x != ps and e.suit_lengths.get(x, 0) >= 5
                        and e.suit_hcp.get(x, 0) >= 5):
                    lvl = _cheapest_level_over_auction(state, x)
                    if lvl <= 3:
                        return bid(lvl, x, why=f"Doubler shows a strong "
                                               f"{x.to_char()} suit ({hcp} HCP)")
        return passb(why="Doubler: partner answered my double, no extras — pass")

    if p_last.suit is not None and p_last.suit != Suit.NOTRUMP:
        suit = p_last.suit
        fit = e.suit_lengths.get(suit, 0)
        opener_suit = state.opening_bid.suit
        is_my_first_call = not any(
            (not bb.is_pass) for bb in state.my_bids)
        if (system.has("comp.unassuming_cue_bids")
                and is_my_first_call
                and fit >= 3
                and opener_suit is not None
                and opener_suit != suit
                and 10 <= hcp <= 12
                and p_last.level <= 2):
            cue_level = state.last_level
            if (state.last_suit_bid
                    and _BID_RANK[opener_suit] <= _BID_RANK[state.last_suit_bid]):
                cue_level = state.last_level + 1
            if UCB_LEVEL_FIX:
                cue_level = _cheapest_level_over_auction(state, opener_suit)
                if cue_level > 3:
                    cue_level = 0
            if cue_level:
                return bid(cue_level, opener_suit, alert=True,
                           why=f"Unassuming cue-bid: limit raise+ "
                               f"of {suit.to_char()} (10-12 HCP, 3+ support)")
        rho = state.bids[-1][1] if state.bids else None
        over_bid = (ADV_JR_OVER_BID and rho is not None and rho.suit is not None
                    and rho.suit != Suit.NOTRUMP and rho.suit != suit and rho.level == 2)
        if (ADV_JUMP_RAISE and is_my_first_call and p_last.level == 1
                and suit in (Suit.HEARTS, Suit.SPADES) and fit >= 4
                and 6 <= hcp <= 9
                and rho is not None and (rho.is_pass or over_bid)
                and not (over_bid and any(s_ == state.seat for s_, _ in state.bids))):
            lv = 4 if (fit >= 5 and (e.singletons + e.voids) >= 1) else 3
            if over_bid and e.voids >= 1:
                lv = 4
            x = bid(lv, suit, why=f"{lv}{suit.to_char()}: preemptive raise of the overcall "
                                  f"({fit} trumps, {hcp} HCP)")
            if _is_legal_bid(x, state):
                return x
        rl3 = state.last_non_pass
        if (ADV_5M_3LVL and is_my_first_call and p_last.level == 3
                and suit in (Suit.HEARTS, Suit.SPADES)
                and rl3 is not None and rl3[0] == state.seat.next().partner()
                and not rl3[1].is_double and not rl3[1].is_redouble
                and rl3[1].suit not in (None, Suit.NOTRUMP, suit)
                and rl3[1].level == 4 and hcp >= 6):
            t3 = rl3[1].suit
            short3 = e.suit_lengths.get(t3, 0)
            if fit >= 5 or (fit >= 4 and short3 <= 1) or (fit >= 3 and short3 == 0):
                x = bid(5, suit, why=f"5{suit.to_char()} over their 4{t3.to_char()} "
                                     f"(partner's 3-level overcall): {fit} trumps, {short3} {t3.to_char()}")
                if _is_legal_bid(x, state):
                    return x
        rho_last = state.last_non_pass
        if (ADV_SAVE_5M and is_my_first_call and p_last.level == 4
                and suit in (Suit.HEARTS, Suit.SPADES)
                and rho_last is not None and rho_last[0] == state.seat.next().partner()
                and not rho_last[1].is_double and not rho_last[1].is_redouble
                and rho_last[1].suit not in (None, Suit.NOTRUMP, suit)
                and rho_last[1].level == 4):
            t = rho_last[1].suit
            short = e.suit_lengths.get(t, 0)
            fives = sum(1 for x in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                        if x not in (t, suit) and e.suit_lengths.get(x, 0) >= 5)
            if short == 0 and fit >= 4 and hcp >= 8:
                x = bid(6, suit, why=f"6{suit.to_char()}: void in their {t.to_char()}, "
                                     f"{fit} trumps ({hcp} HCP)")
                if _is_legal_bid(x, state):
                    return x
            side7 = any(e.suit_lengths.get(x_, 0) >= 7 for x_ in
                        (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) if x_ not in (t, suit))
            aces = sum(1 for x_ in (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
                       if e.has_ace.get(x_))
            if (ADV_4NT_RKC and _strong_club(system)
                    and fit >= 3 and short <= 1 and aces >= 1
                    and (hcp >= 10 or (fit >= 4 and hcp >= 7) or side7)):
                x = bid(4, Suit.NOTRUMP, alert=True,
                        why=f"4NT RKC for {suit.to_char()} over their 4{t.to_char()} "
                            f"({fit} trumps, {short} {t.to_char()}, {hcp} HCP)")
                if _is_legal_bid(x, state):
                    return x
            if ((fit >= 3 and short <= 1) or (fit >= 4 and short <= 2)
                    or (fit == 2 and short == 0 and fives >= 2)):
                x = bid(5, suit, why=f"5{suit.to_char()} over their 4{t.to_char()}: "
                                     f"{fit} trumps, {short} {t.to_char()}")
                if _is_legal_bid(x, state):
                    return x
            if fit <= 3 and hcp <= 9 and not (ADV_5M_2T and fit == 2 and short <= 2 and hcp >= 8):
                return passb(why=f"Pass their 4{t.to_char()}: {fit} trumps, {short} {t.to_char()}")
            if ADV_5M_VALUES:
                side7 = any(e.suit_lengths.get(x, 0) >= 7 for x in
                            (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES) if x not in (t, suit))
                if fit == 2 and side7 and hcp >= 11 and (short == 0 or hcp >= 15):
                    x = bid(6, suit, why=f"6{suit.to_char()}: seven-card side suit, {hcp} HCP "
                                         f"over their 4{t.to_char()}")
                    if _is_legal_bid(x, state):
                        return x
                if (fit >= 3 and hcp >= 10) or (ADV_5M_2T and fit == 2 and short <= 2 and hcp >= 8):
                    x = bid(5, suit, why=f"5{suit.to_char()} over their 4{t.to_char()} with values: "
                                         f"{fit} trumps, {hcp} HCP")
                    if _is_legal_bid(x, state):
                        return x
        rl = state.last_non_pass
        if (ADV_6M_VOID and p_last.level == 5 and suit in (Suit.HEARTS, Suit.SPADES)
                and rl is not None and rl[0] not in (state.seat, state.seat.partner())
                and not rl[1].is_double and not rl[1].is_redouble
                and rl[1].suit not in (None, Suit.NOTRUMP, suit) and rl[1].level == 5
                and fit >= 2 and hcp >= 10 and e.voids >= 1):
            x = bid(6, suit, why=f"6{suit.to_char()}: a void, {fit} trumps, {hcp} HCP "
                                 f"over their 5{rl[1].suit.to_char()}")
            if _is_legal_bid(x, state):
                return x
        if fit >= 3:
            if (p_last.level >= 3 and suit in (Suit.HEARTS, Suit.SPADES)
                    and hcp >= 9
                    and _cheapest_level_over_auction(state, suit) <= 4):
                return bid(4, suit, why=f"Raise partner's {p_last.level}"
                                        f"{suit.to_char()} overcall to game "
                                        f"({fit} cards, {hcp} HCP)")
            if 6 <= hcp <= 10:
                if OVC_RAISE4 and p_last.level + 1 >= 4 and fit <= 3:
                    return passb(why=f"Pass partner's {p_last.level}{suit.to_char()}: "
                                     f"three trumps, no raise to the {p_last.level + 1} level")
                if OVC_RAISE4_4T and p_last.level + 1 >= 4:
                    last_real = state.last_non_pass
                    quiet = (fit == 4 and last_real is not None
                             and last_real[0] == state.seat.partner()
                             and last_real[1] == p_last)
                    if quiet or (p_last.level + 1 >= 6 and e.voids == 0):
                        return passb(why=f"Pass partner's {p_last.level}{suit.to_char()}: "
                                         f"{fit} trumps, no raise to the {p_last.level + 1} level")
                lx_s, lx = state.bids[-1] if state.bids else (None, None)
                new_suit = (OVC_JUMP_4T_NEW and lx is not None and not lx.is_pass
                            and not lx.is_double and not lx.is_redouble
                            and lx.level == 2 and lx.suit not in (None, Suit.NOTRUMP, suit)
                            and 5 <= hcp <= 8)
                prec_ = getattr(system, "strong_open_call", "2C") == "1C"
                if (OVC_JUMP_4T and fit >= 4 and p_last.level == 1
                        and suit in (Suit.HEARTS, Suit.SPADES)
                        and lx is not None
                        and ((lx.is_double and prec_)
                             or (new_suit and (prec_ or OVC_JUMP_4T_NEW21)))
                        and lx_s not in (state.seat, state.seat.partner())):
                    j = bid(3, suit, why=f"Preemptive jump raise of the overcall: {fit} trumps "
                                         f"over their {'double' if lx.is_double else 'bid'} ({hcp} HCP)")
                    if _is_legal_bid(j, state):
                        return j
                op_ = state.opening_bid
                nonp_ = [b_ for _, b_ in state.bids if not b_.is_pass]
                if ACOL_ADVANCES and op_ is not None and len([b_ for b_ in state.partner_bids if not b_.is_pass]) == 1:
                    if suit in (Suit.CLUBS, Suit.DIAMONDS):
                        for M in (Suit.SPADES, Suit.HEARTS):
                            if e.suit_lengths[M] >= 7 and M not in state.suit_bid_by_opps:
                                c = bid(_cheapest_level_over_auction(state, M), M,
                                        why=f"{e.suit_lengths[M]}-card {M.to_char()} of my own before "
                                            f"raising partner's minor")
                                if c.level <= 3 and _is_legal_bid(c, state):
                                    return c
                    if (_ijo(system) and hcp < 8 and op_.level == 1
                            and op_.suit not in (None, Suit.NOTRUMP)
                            and state.opener_seat == state.seat.next()
                            and len(nonp_) == 2 and nonp_[-1] is p_last
                            and p_last.level == (2 if _BID_RANK[suit] > _BID_RANK[op_.suit] else 3)):
                        return passb(why=f"Pass partner's intermediate jump: {hcp} HCP")
                    if (_is_call(op_, 1, Suit.NOTRUMP) and state.opener_seat not in
                            (state.seat, state.seat.partner()) and p_last.level == 2
                            and suit in (Suit.HEARTS, Suit.SPADES)
                            and not any(not b_.is_pass for b_ in state.my_bids)
                            and nonp_[-1] is p_last):
                        if fit >= 4 and e.singletons + e.voids >= 1 and hcp >= 8:
                            c = bid(4, suit, why=f"4{suit.to_char()}: {fit} trumps and shortness over "
                                                 f"partner's 2{suit.to_char()} (their 1NT)")
                            if _is_legal_bid(c, state):
                                return c
                        if hcp <= 9:
                            return passb(why=f"Pass partner's 2{suit.to_char()} over their 1NT: "
                                             f"{fit} trumps, {hcp} HCP")
                x = bid(p_last.level + 1, suit, why="Simple raise of overcall")
                if ADV_RAISE_STALE and not _is_legal_bid(x, state):
                    lv = _cheapest_level_over_auction(state, suit)
                    if fit >= 4 and lv <= 3:
                        return bid(lv, suit, why=f"Compete in partner's overcall suit: "
                                                 f"{fit} trumps")
                    return passb(why="Raise of the overcall no longer available: pass")
                return x
            if 11 <= hcp <= 12 and p_last.level <= 2:
                return bid(p_last.level + 2, suit, why="Limit raise of overcall")
            if hcp >= 13 and suit in (Suit.HEARTS, Suit.SPADES):
                return bid(4, suit, why="Game raise of major overcall")
            if (hcp >= 10 and e.is_balanced and p_last.level >= 3
                    and _cheapest_level_over_auction(state, Suit.NOTRUMP) <= 3):
                return bid(3, Suit.NOTRUMP,
                           why=f"3NT advance after partner's "
                               f"{p_last.level}{suit.to_char()} overcall")
        adv = _advance_new_suit_or_nt(state, e, _min_legal_level,
                                      exclude={suit})
        if adv is not None:
            return adv

    if (p_last.suit == Suit.NOTRUMP and p_last.level == 1
            and state.last_non_pass is not None
            and state.last_non_pass[0] not in (state.seat, state.seat.partner())
            and not state.my_bids):
        for s in sorted((Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS),
                        key=lambda x: -e.suit_lengths.get(x, 0)):
            if s in state.suit_bid_by_opps:
                continue
            n = e.suit_lengths.get(s, 0)
            if n < 6:
                break
            lvl = _min_legal_level(s)
            if lvl <= 3 or (lvl == 4 and n >= 7 and hcp >= 6):
                return bid(lvl, s, why=f"Compete in my {n}-card "
                                       f"{s.to_char()} over partner's 1NT")
            break

    return passb()


def _advance_new_suit_or_nt(state, e: HandEval, min_level,
                            exclude=frozenset()) -> Optional[Bid]:
    hcp = e.hcp
    if hcp < 8 or state.my_bids:
        return None
    opps = set(state.suit_bid_by_opps)
    stopped = all(_has_stopper(e, s) for s in opps)
    for s in sorted((Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS),
                    key=lambda x: (-e.suit_lengths.get(x, 0), -_BID_RANK[x])):
        if s in opps or s in exclude:
            continue
        n = e.suit_lengths.get(s, 0)
        if n < 5:
            break
        lvl = min_level(s)
        if (hcp >= 13 and s in (Suit.HEARTS, Suit.SPADES) and n >= 6
                and lvl <= 4):
            return bid(4, s, why=f"4{s.to_char()}: {n}-card suit, "
                                 f"{hcp} HCP opposite an overcall")
        if lvl <= 2 or (lvl == 3 and n >= 6 and hcp >= 10):
            return bid(lvl, s, why=f"Advance: natural {lvl}{s.to_char()} "
                                   f"({n} cards, {hcp} HCP)")
        break
    if stopped and opps:
        nt = min_level(Suit.NOTRUMP)
        if hcp >= 13 and nt <= 3:
            return bid(3, Suit.NOTRUMP, why=f"3NT advance: {hcp} HCP, "
                                            f"their suit stopped")
        if hcp >= 11 and nt <= 2:
            return bid(2, Suit.NOTRUMP, why=f"2NT advance: {hcp} HCP, "
                                            f"their suit stopped")
        if 8 <= hcp <= 11 and nt == 1:
            return bid(1, Suit.NOTRUMP, why=f"1NT advance: {hcp} HCP, "
                                            f"their suit stopped")
    return None

def _highest_strain_bid(auction: List[Bid]) -> Optional[Bid]:
    out = None
    for b in auction:
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if b.suit is None:
            continue
        if out is None:
            out = b
            continue
        if b.level > out.level or (
            b.level == out.level and _BID_RANK[b.suit] > _BID_RANK[out.suit]
        ):
            out = b
    return out


def _legalize_bid(chosen: Bid, state: AuctionState) -> Bid:
    if chosen is None:
        return passb()
    if chosen.is_pass:
        return chosen

    if chosen.is_double:
        last_call = None
        for s, b in reversed(state.bids):
            if not b.is_pass:
                last_call = (s, b)
                break
        if (last_call is None
                or last_call[1].is_double or last_call[1].is_redouble
                or last_call[0] in (state.seat, state.seat.partner())):
            return passb()
        return chosen

    if chosen.is_redouble:
        last_call = None
        for s, b in reversed(state.bids):
            if not b.is_pass:
                last_call = (s, b)
                break
        if last_call is None or not last_call[1].is_double:
            return passb()
        partner = state.seat.partner()
        if last_call[0] in (state.seat, partner):
            return passb()
        return chosen

    high = _highest_strain_bid([b for _, b in state.bids])
    if high is None:
        return chosen

    if chosen.level > high.level or (
        chosen.level == high.level and _BID_RANK[chosen.suit] > _BID_RANK[high.suit]
    ):
        return chosen

    target_level = high.level
    if _BID_RANK[chosen.suit] <= _BID_RANK[high.suit]:
        target_level += 1
    if target_level > 7:
        return passb()
    return Bid(
        level=target_level,
        suit=chosen.suit,
        alert=chosen.alert,
        explanation=chosen.explanation
        + f" [legalized from {chosen.level}{chosen.suit.to_char()}]",
    )


class NativeBiddingEngine:

    def __init__(self, system="SAYC"):
        from .bidding_systems import BiddingSystem, get_system
        self.system: BiddingSystem = (
            system if isinstance(system, BiddingSystem) else get_system(system)
        )

    def set_system(self, system):
        from .bidding_systems import BiddingSystem, get_system
        self.system = (
            system if isinstance(system, BiddingSystem) else get_system(system)
        )

    @property
    def is_ready(self) -> bool:
        return True

    def initialize(self):
        return True

    def shutdown(self):
        pass

    def get_bid(self, board: BoardState, seat: Seat):
        from .engine import EngineResponse, BidCandidate

        try:
            hand = board.hands.get(seat)
            if hand is None or not hand.cards:
                return EngineResponse(action=Bid.make_pass(), who="NoHand")

            eval_ = evaluate_hand(hand)
            state = parse_auction(seat=seat, dealer=board.dealer,
                                  auction=board.auction,
                                  vulnerability=board.vulnerability)
            chosen = decide_bid(state, eval_, system=self.system, hand=hand)
            chosen = _legalize_bid(chosen, state)

            return EngineResponse(
                action=chosen,
                candidates=[BidCandidate(bid=chosen, score=1.0, explanation=chosen.explanation)],
                quality=0.6,
                who=f"Native ({self.system.name})",
                hcp_estimate=None,
                shape_estimate=None,
            )
        except Exception as ex:
            return EngineResponse(action=Bid.make_pass(), who=f"NativeError: {ex}")
