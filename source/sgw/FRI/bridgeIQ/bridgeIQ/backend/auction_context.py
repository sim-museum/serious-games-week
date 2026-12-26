# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
from dataclasses import dataclass, field
from enum import Enum
from typing import Dict, List, Optional, Set, Tuple, TYPE_CHECKING

from .models import Bid, Seat, Suit

if TYPE_CHECKING:
    from .native_bidder import AuctionState


class TrumpMechanism(Enum):
    DIRECT_RAISE = "direct_raise"
    JUMP_RAISE = "jump_raise"
    SPLINTER = "splinter"
    JACOBY_2NT = "jacoby_2nt"
    TRANSFER_ACCEPT = "transfer_accept"
    REBID_AGREEMENT = "rebid_agreement"


class ForcingContext(Enum):
    NONE = "none"
    INVITATIONAL = "invitational"
    FORCING_ONE_ROUND = "forcing_one_round"
    GAME_FORCE = "game_force"
    SLAM_FORCE = "slam_force"
    COMPETITIVE = "competitive"


@dataclass
class TrumpAgreement:
    suit: Suit
    level: int
    mechanism: TrumpMechanism
    setter: Seat
    bid_index: int


@dataclass
class AuctionContext:
    trump: Optional[TrumpAgreement] = None

    gf_established: bool = False
    slam_zone_entered: bool = False

    controls_shown: Dict[Seat, List[Suit]] = field(default_factory=dict)

    last_4nt_bidder: Optional[Seat] = None
    last_4nt_is_rkc: bool = False
    last_4nt_is_quantitative: bool = False

    opener_rebid_nt: bool = False

    opening_bid: Optional[Bid] = None
    opener_seat: Optional[Seat] = None
    opening_was_strong_artificial: bool = False

    forcing: ForcingContext = ForcingContext.NONE

    convention: Optional[str] = None
    convention_step: int = 0

    captain: Optional[Seat] = None

    last_4c_is_gerber: bool = False
    last_4c_bidder: Optional[Seat] = None

    fallback_last_suit: Optional[Suit] = None

_NT = Suit.NOTRUMP
_MAJORS = (Suit.HEARTS, Suit.SPADES)

STRONG_2C_4NT_RKC = os.environ.get("BIQ_STRONG_2C_4NT_RKC", "1") == "1"
BERGEN_NOT_GF = os.environ.get("BIQ_BERGEN_OPENER", "1") == "1"
A1_NOT_RAISE = os.environ.get("BIQ_FORCING_FIXES", "1") == "1"

GF_BERGEN_FSF = os.environ.get("BIQ_GF_BERGEN_FSF", "1") == "1"
GF_P2NT_RAISE = os.environ.get("BIQ_GF_P2NT_RAISE", "1") == "1"
GF_P21_PREF = os.environ.get("BIQ_GF_P21_PREF", "1") == "1"


def _sys_has(system, flag) -> bool:
    sy = system if system is not None else _CURRENT_SYSTEM
    return sy is not None and hasattr(sy, "has") and sy.has(flag)


def _strong_club_sys(system) -> bool:
    sy = system if system is not None else _CURRENT_SYSTEM
    return sy is not None and getattr(sy, "strong_open_call", "2C") == "1C"


def _real_calls(bids, seat):
    return [b for s, b in bids if s == seat and not b.is_pass]


def _p21_preference(state, opener, system) -> bool:
    if not (GF_P21_PREF and _strong_club_sys(system)):
        return False
    resp = opener.partner()
    if any(not b.is_pass for s, b in state.bids if s not in (opener, resp)):
        return False
    o, r = _real_calls(state.bids, opener), _real_calls(state.bids, resp)
    if len(o) != 2 or len(r) != 2:
        return False
    op, r1, o2, r2 = o[0], r[0], o[1], r[1]
    if not (op.level == 1 and op.suit in _MAJORS):
        return False
    if next(b for s, b in state.bids if s == resp).is_pass:
        return False
    if not (r1.level == 2 and r1.suit not in (None, _NT, op.suit)
            and _CUEBID_SUIT_RANK[r1.suit] < _CUEBID_SUIT_RANK[op.suit]):
        return False
    if o2.level != 2 or o2.suit is None:
        return False
    if o2.suit == _NT:
        cheapest = 3
    elif o2.suit not in (op.suit, r1.suit) and _CUEBID_SUIT_RANK[o2.suit] < _CUEBID_SUIT_RANK[op.suit]:
        cheapest = 2
    else:
        return False
    return r2.suit == op.suit and r2.level == cheapest and not r2.alert

_CURRENT_SYSTEM = None


def set_current_system(system) -> None:
    global _CURRENT_SYSTEM
    _CURRENT_SYSTEM = system


def _weak_minor_transfer(opening, b) -> bool:
    sy = _CURRENT_SYSTEM
    return (opening is not None and opening.level == 1 and opening.suit == Suit.NOTRUMP
            and b.level == 3 and b.suit == Suit.CLUBS and sy is not None
            and hasattr(sy, "has") and sy.has("nt.minor_transfer_3c_for_diamonds"))


def _plays_transfers(system, nt_level: int) -> bool:
    rr = getattr(system, "raw_rules", None) if system is not None else None
    if not rr:
        return True
    pre = "nt.transfers" if nt_level == 1 else "nt2.transfers"
    return any(k.startswith(pre) for k in rr)
_SUITS_LO_TO_HI = (Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES)
_CUEBID_SUIT_RANK = {Suit.CLUBS: 0, Suit.DIAMONDS: 1,
                     Suit.HEARTS: 2, Suit.SPADES: 3,
                     Suit.NOTRUMP: 4}


def derive_context(state: 'AuctionState', system=None) -> AuctionContext:
    ctx = AuctionContext()

    for s, b in state.bids:
        if b.is_pass:
            continue
        ctx.opener_seat = s
        ctx.opening_bid = b
        ctx.opening_was_strong_artificial = (
            b.level == 1 and b.suit == Suit.CLUBS and b.alert
        )
        break

    if ctx.opener_seat is None:
        return ctx

    partner_of_opener = ctx.opener_seat.partner()
    opener_side = {ctx.opener_seat, partner_of_opener}
    my_side = {state.seat, state.seat.partner()}
    ns = {Seat.NORTH, Seat.SOUTH}

    seats_bid_suit: Dict[Suit, Set[Seat]] = {}
    cuebids_after_trump: Dict[Seat, List[Suit]] = {}

    opener_post_first_bids: List[Bid] = []
    opener_first_seen = False

    first_4nt_idx = None
    p21_pref = None
    fallback_natural = False
    for idx, (s, b) in enumerate(state.bids):
        if b.level == 4 and b.suit == _NT and not b.is_pass:
            first_4nt_idx = idx
            break

    for idx, (s, b) in enumerate(state.bids):
        if (s == ctx.opener_seat
                and not b.is_pass
                and not b.is_double
                and not b.is_redouble
                and (first_4nt_idx is None or idx < first_4nt_idx)):
            if not opener_first_seen:
                opener_first_seen = True
            else:
                opener_post_first_bids.append(b)
        if first_4nt_idx is not None and idx >= first_4nt_idx:
            continue
        if b.is_pass or b.is_double or b.is_redouble:
            continue

        if (not ctx.gf_established
                and ctx.opening_was_strong_artificial
                and s == partner_of_opener and s in my_side
                and b.suit == _NT
                and len(opener_post_first_bids) == 0
                and not any(not pb.is_pass for ps, pb in state.bids[:idx]
                            if ps == s)):
            ctx.gf_established = True

        if b.suit is None or b.suit == _NT:
            continue
        if s not in my_side:
            continue

        if not b.alert:
            ctx.fallback_last_suit = b.suit
            fallback_natural = True
        elif not fallback_natural:
            ctx.fallback_last_suit = b.suit

        if ctx.trump is None:
            if b.suit in _MAJORS:
                prior_seats = seats_bid_suit.get(b.suit, set())
                if prior_seats and s not in prior_seats:
                    prior_levels = []
                    for ps, pb in state.bids[:idx]:
                        if (ps in my_side
                                and pb.suit == b.suit
                                and not pb.is_pass):
                            prior_levels.append(pb.level)
                    min_prior = min(prior_levels) if prior_levels else 1
                    if b.level - min_prior >= 2:
                        mech = TrumpMechanism.JUMP_RAISE
                    else:
                        mech = TrumpMechanism.DIRECT_RAISE
                    if (s == ctx.opener_seat
                            and len(opener_post_first_bids) == 1
                            and opener_post_first_bids[0] is b):
                        mech = TrumpMechanism.REBID_AGREEMENT
                    ctx.trump = TrumpAgreement(
                        suit=b.suit, level=b.level, mechanism=mech,
                        setter=s, bid_index=idx,
                    )
                    if mech in (TrumpMechanism.JUMP_RAISE,):
                        ctx.slam_zone_entered = b.level >= 4

        seats_bid_suit.setdefault(b.suit, set()).add(s)

        if not ctx.gf_established:
            partner_of_bidder = s.partner()
            if p21_pref is None:
                p21_pref = _p21_preference(state, ctx.opener_seat, system)
            if (ctx.opening_bid is not None
                    and ctx.opening_bid.level == 1
                    and ctx.opening_bid.suit in _MAJORS
                    and s == partner_of_opener
                    and len(opener_post_first_bids) == 0
                    and b.level == 2
                    and b.suit is not None
                    and b.suit != _NT
                    and b.suit != ctx.opening_bid.suit
                    and not p21_pref):
                ctx.gf_established = True

            sy = system if system is not None else _CURRENT_SYSTEM
            if (ctx.opening_bid is not None
                    and ctx.opening_bid.level == 1
                    and ctx.opening_bid.suit not in (None, _NT)
                    and s == partner_of_opener
                    and len(opener_post_first_bids) == 0
                    and b.level == 2 and b.suit not in (None, _NT)
                    and _CUEBID_SUIT_RANK[b.suit] > _CUEBID_SUIT_RANK[ctx.opening_bid.suit]
                    and not any(not (x.is_pass) for s2, x in state.bids[:idx]
                                if s2 not in opener_side)
                    and sy is not None and hasattr(sy, "has")
                    and sy.has("resp.jump_shift_strong")):
                ctx.gf_established = True

            if (ctx.opening_bid is not None
                    and ctx.opening_bid.level == 1
                    and s == partner_of_opener
                    and len(opener_post_first_bids) == 0
                    and b.suit is not None
                    and b.suit != _NT
                    and b.suit != ctx.opening_bid.suit
                    and b.level >= 3
                    and b.alert
                    and not _weak_minor_transfer(ctx.opening_bid, b)
                    and not (BERGEN_NOT_GF and b.level == 3
                             and ctx.opening_bid.suit in (Suit.HEARTS, Suit.SPADES)
                             and b.suit in (Suit.CLUBS, Suit.DIAMONDS))):
                ctx.gf_established = True

            if (ctx.opening_was_strong_artificial
                    and s == partner_of_opener
                    and len(opener_post_first_bids) == 0
                    and not (b.level == 1 and b.suit == Suit.DIAMONDS)):
                ctx.gf_established = True

            if (ctx.opening_bid is not None
                    and ctx.opening_bid.level == 2
                    and ctx.opening_bid.suit == Suit.CLUBS
                    and ctx.opening_bid.alert
                    and s == partner_of_opener
                    and len(opener_post_first_bids) == 0
                    and not (b.level == 2 and b.suit == Suit.DIAMONDS)):
                ctx.gf_established = True

            if (s == ctx.opener_seat
                    and len(opener_post_first_bids) == 1
                    and opener_post_first_bids[0] is b
                    and b.level == 2
                    and b.suit is not None
                    and b.suit != _NT
                    and ctx.opening_bid is not None
                    and ctx.opening_bid.suit is not None
                    and ctx.opening_bid.suit != _NT
                    and _CUEBID_SUIT_RANK.get(b.suit, -1)
                        > _CUEBID_SUIT_RANK.get(ctx.opening_bid.suit, 99)):
                pass

        if ctx.trump is not None and b.suit not in (ctx.trump.suit, _NT):
            if (b.level >= 4 or
                    (b.level >= 3 and b.suit != ctx.trump.suit)):
                cuebids_after_trump.setdefault(s, []).append(b.suit)
                ctx.slam_zone_entered = True

    if (ctx.trump is None and ctx.opening_bid is not None
            and ctx.opener_seat in my_side):
        opener_major = (ctx.opening_bid.suit
                        if ctx.opening_bid.level == 1
                        and ctx.opening_bid.suit in _MAJORS else None)
        if opener_major is not None:
            for idx, (s, b) in enumerate(state.bids):
                if (s == partner_of_opener and b.suit == _NT
                        and b.level == 2 and b.alert):
                    ctx.trump = TrumpAgreement(
                        suit=opener_major, level=2,
                        mechanism=TrumpMechanism.JACOBY_2NT,
                        setter=s, bid_index=idx,
                    )
                    ours_after = [(s2, b2) for s2, b2 in state.bids[idx + 1:]
                                  if s2 in (ctx.opener_seat, s) and not b2.is_pass]
                    if not (GF_P2NT_RAISE
                            and _sys_has(system, "resp.major.2nt_three_card_raise")
                            and ours_after and ours_after[-1][0] == ctx.opener_seat
                            and ours_after[-1][1].level == 3
                            and ours_after[-1][1].suit == opener_major):
                        ctx.gf_established = True
                        ctx.slam_zone_entered = True
                    break

    if ctx.trump is None and ctx.opening_bid is not None:
        opener_major = (ctx.opening_bid.suit
                        if ctx.opening_bid.level == 1
                        and ctx.opening_bid.suit in _MAJORS else None)
        if opener_major is not None:
            for idx, (s, b) in enumerate(state.bids):
                if (s == partner_of_opener
                        and b.alert
                        and b.level >= 3
                        and b.suit is not None
                        and b.suit not in (_NT, opener_major)
                        and not (BERGEN_NOT_GF and b.level == 3
                                 and b.suit in (Suit.CLUBS, Suit.DIAMONDS))):
                    ctx.trump = TrumpAgreement(
                        suit=opener_major, level=b.level,
                        mechanism=TrumpMechanism.SPLINTER,
                        setter=s, bid_index=idx,
                    )
                    ctx.gf_established = True
                    break

    ctx.opener_rebid_nt = any(
        b.suit == _NT for b in opener_post_first_bids)

    if cuebids_after_trump:
        ctx.controls_shown = dict(cuebids_after_trump)

    if (ctx.opening_bid is not None
            and ctx.opening_bid.suit == _NT
            and ctx.opening_bid.level in (1, 2)
            and ctx.opener_seat in my_side):
        partner_first_response = None
        partner_first_idx = None
        for idx, (s, b) in enumerate(state.bids):
            if s != partner_of_opener:
                continue
            if b.is_pass or b.is_double or b.is_redouble:
                continue
            partner_first_response = b
            partner_first_idx = idx
            break
        if partner_first_response is not None:
            if (partner_first_response.suit == Suit.CLUBS
                    and partner_first_response.level
                        == ctx.opening_bid.level + 1):
                ctx.convention = "STAYMAN"
            elif not _plays_transfers(system if system is not None else _CURRENT_SYSTEM,
                                      ctx.opening_bid.level):
                pass
            elif (partner_first_response.suit == Suit.DIAMONDS
                    and partner_first_response.level
                        == ctx.opening_bid.level + 1):
                ctx.convention = "JACOBY_TRANSFER"
            elif (partner_first_response.suit == Suit.HEARTS
                    and partner_first_response.level
                        == ctx.opening_bid.level + 1):
                ctx.convention = "JACOBY_TRANSFER"
            elif (ctx.opening_bid.level == 1
                    and partner_first_response.level == 4
                    and partner_first_response.suit
                        in (Suit.DIAMONDS, Suit.HEARTS)
                    and partner_first_response.alert):
                ctx.convention = "JACOBY_TRANSFER"

    if ctx.convention is None and first_4nt_idx is None:
        partnership_suits_bid = set()
        last_partner_bid_idx = None
        last_partner_bid = None
        for idx, (s, b) in enumerate(state.bids):
            if s not in my_side:
                continue
            if b.is_pass or b.is_double or b.is_redouble:
                continue
            if b.suit in (None, _NT):
                continue
            partnership_suits_bid.add(b.suit)
            if s == partner_of_opener:
                last_partner_bid_idx = idx
                last_partner_bid = b
        if (last_partner_bid is not None
                and len(partnership_suits_bid) == 4
                and last_partner_bid.suit in partnership_suits_bid
                and last_partner_bid.level >= 2
                and len({_b.suit for _s, _b in state.bids[:last_partner_bid_idx]
                         if _s in my_side
                         and _b.suit not in (None, _NT)
                         and not _b.is_pass}) == 3
                and not (GF_BERGEN_FSF and _bergen_raise_first(state, ctx, last_partner_bid_idx))):
            ctx.convention = "FOURTH_SUIT_FORCING"
            ctx.gf_established = True

    if (not ctx.gf_established
            and ctx.opening_bid is not None
            and ctx.opening_bid.level == 1
            and ctx.opening_bid.suit not in (None, _NT)
            and not any(s not in my_side and not b.is_pass
                        for s, b in state.bids)):
        resp = [(i, b) for i, (s, b) in enumerate(state.bids)
                if s == partner_of_opener and not b.is_pass
                and not b.is_double and not b.is_redouble]
        if (len(resp) == 2
                and not resp[0][1].alert
                and resp[0][1].level == 1
                and resp[0][1].suit not in (None, _NT)
                and resp[1][1].level == 3
                and resp[1][1].suit not in (None, _NT)
                and resp[1][1].suit not in (ctx.opening_bid.suit,
                                            resp[0][1].suit)
                and not (A1_NOT_RAISE and resp[1][1].suit in
                         {b.suit for s, b in state.bids[:resp[1][0]]
                          if s == ctx.opener_seat})):
            idx3, b3 = resp[1]
            prior = [b for s, b in state.bids[:idx3]
                     if not b.is_pass and not b.is_double
                     and not b.is_redouble and b.suit is not None]
            if prior:
                pc = prior[-1]
                r3 = _CUEBID_SUIT_RANK.get(b3.suit, -1)
                rpc = _CUEBID_SUIT_RANK.get(pc.suit, 99)
                min_lvl = pc.level + (0 if r3 > rpc else 1)
                if b3.level == min_lvl:
                    ctx.gf_established = True

    for idx, (s, b) in enumerate(state.bids):
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if not (b.level == 4 and b.suit == Suit.CLUBS):
            continue
        if s != partner_of_opener:
            continue
        if not (ctx.opening_bid is not None
                and ctx.opening_bid.suit == _NT
                and ctx.opening_bid.level <= 3):
            break
        sy = system if system is not None else _CURRENT_SYSTEM
        if (ctx.opening_bid.level == 3 and sy is not None and hasattr(sy, "has")
                and sy.has("open.3nt.gambling")):
            break
        opp_acted = False
        for _idx, (_s, _b) in enumerate(state.bids[:idx]):
            if _s in opener_side:
                continue
            if not (_b.is_pass or _b.is_double or _b.is_redouble):
                opp_acted = True
                break
        if opp_acted:
            break
        partner_pre_bids = [(_s, _b) for _s, _b in state.bids[:idx]
                            if _s == s
                            and not _b.is_pass
                            and not _b.is_double
                            and not _b.is_redouble]
        if partner_pre_bids:
            break
        ctx.last_4c_is_gerber = True
        ctx.last_4c_bidder = s
        ctx.convention = "GERBER"
        break

    if ctx.slam_zone_entered:
        ctx.forcing = ForcingContext.SLAM_FORCE
    elif ctx.gf_established:
        ctx.forcing = ForcingContext.GAME_FORCE
    else:
        opps_acted = False
        for s, b in state.bids:
            if s not in my_side and not b.is_pass:
                opps_acted = True
                break
        if opps_acted:
            ctx.forcing = ForcingContext.COMPETITIVE
        else:
            if (len(opener_post_first_bids) >= 1
                    and ctx.opening_bid is not None
                    and ctx.opening_bid.suit not in (None, _NT)):
                r = opener_post_first_bids[0]
                if (r.level == 2 and r.suit not in (None, _NT,
                                                     ctx.opening_bid.suit)
                        and _CUEBID_SUIT_RANK.get(r.suit, -1)
                            > _CUEBID_SUIT_RANK.get(ctx.opening_bid.suit, 99)):
                    ctx.forcing = ForcingContext.FORCING_ONE_ROUND

    if ctx.opener_seat is not None:
        ctx.captain = ctx.opener_seat
        if ctx.trump is not None and ctx.trump.setter == partner_of_opener:
            if ctx.trump.mechanism in (
                    TrumpMechanism.SPLINTER,
                    TrumpMechanism.JACOBY_2NT):
                ctx.captain = partner_of_opener
        if ctx.last_4nt_bidder is not None and ctx.last_4nt_is_rkc:
            ctx.captain = ctx.last_4nt_bidder

    if first_4nt_idx is not None:
        s_4nt, _b_4nt = state.bids[first_4nt_idx]
        ctx.last_4nt_bidder = s_4nt
        ctx.slam_zone_entered = True

        prev_natural_nt = False
        for _k in range(first_4nt_idx - 1, -1, -1):
            _ps, _pb = state.bids[_k]
            if _pb.is_pass or _pb.is_double or _pb.is_redouble:
                continue
            prev_natural_nt = (_pb.suit == _NT)
            break

        if ctx.trump is None and ctx.fallback_last_suit is None:
            ctx.last_4nt_is_quantitative = True
        elif (ctx.trump is None
                and ctx.opener_rebid_nt
                and not ctx.opening_was_strong_artificial
                and not (STRONG_2C_4NT_RKC
                         and _suit_at_4_after_strong_2c_nt(state, ctx, first_4nt_idx))):
            ctx.last_4nt_is_quantitative = True
        elif ctx.trump is None and prev_natural_nt:
            ctx.last_4nt_is_quantitative = True
        else:
            ctx.last_4nt_is_rkc = True

    return ctx


def _bergen_raise_first(state: 'AuctionState', ctx: AuctionContext, idx4: int) -> bool:
    op = ctx.opening_bid
    if not (op is not None and op.level == 1 and op.suit in _MAJORS):
        return False
    r = _real_calls(state.bids, ctx.opener_seat.partner())
    if not (r and r[0].level == 3 and r[0].suit in (Suit.CLUBS, Suit.DIAMONDS) and r[0].alert):
        return False
    after = _real_calls(state.bids[idx4 + 1:], ctx.opener_seat)
    return len(after) == 1 and after[0].level == 3 and after[0].suit == op.suit


def _suit_at_4_after_strong_2c_nt(state: 'AuctionState', ctx: AuctionContext,
                                  idx_4nt: int) -> bool:
    op = ctx.opening_bid
    if not (op is not None and op.level == 2 and op.suit == Suit.CLUBS and op.alert):
        return False
    side = {ctx.opener_seat, ctx.opener_seat.partner()}
    nt = [i for i, (s, b) in enumerate(state.bids[:idx_4nt])
          if s == ctx.opener_seat and b.suit == _NT and not b.is_pass
          and not b.is_double and not b.is_redouble]
    return bool(nt) and any(
        s in side and b.level == 4 and b.suit not in (None, _NT)
        and not b.is_pass and not b.is_double and not b.is_redouble
        for s, b in state.bids[nt[-1] + 1:idx_4nt])


def trump_set_via(state: 'AuctionState') -> Optional[TrumpAgreement]:
    return derive_context(state).trump
