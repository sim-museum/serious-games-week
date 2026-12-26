# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys
import numpy as np
from typing import Optional, List, Dict, Any, Tuple
from dataclasses import dataclass

os.environ['TF_CPP_MIN_LOG_LEVEL'] = '2'
os.environ["GRPC_VERBOSITY"] = "ERROR"
os.environ["GLOG_minloglevel"] = "2"
os.environ["TF_ENABLE_ONEDNN_OPTS"] = "0"

import warnings
warnings.filterwarnings("ignore")

from .models import (
    BoardState, Card, Hand, Bid, Contract, Trick,
    Seat, Suit, Vulnerability, PlayerType
)


@dataclass
class BidCandidate:
    bid: Bid
    score: float = 0.0
    expected_tricks: Optional[float] = None
    expected_score: Optional[float] = None
    alert: bool = False
    explanation: str = ""


@dataclass
class CardCandidate:
    card: Card
    score: float = 0.0
    expected_tricks: Optional[float] = None
    expected_score: Optional[float] = None


@dataclass
class EngineResponse:
    action: Any
    candidates: List[Any] = None
    quality: float = 0.0
    who: str = "BEN"
    samples: List[str] = None
    hcp_estimate: Optional[List[float]] = None
    shape_estimate: Optional[List[float]] = None
    auction_inferences: Optional[List[str]] = None
    reason: str = ""
    reason_tag: str = ""


class BridgeEngine:

    SYSTEM_CONFIGS = {
        'SAYC': 'SAYC',
        '2/1': '2/1',
        '21GF': '21GF',
        '2/1GF': '2/1GF',
        'Precision90M': 'Precision90M',
        'StandardAcol': 'StandardAcol',
        'StandardFrench': 'StandardFrench',
        'DEFAULT': 'SAYC',
    }

    def __init__(self, config_path: Optional[str] = None, verbose: bool = False):
        import threading
        self._lock = threading.RLock()
        self.verbose = verbose
        self.models = None
        self.sampler = None
        self.dds = None
        self.config = None
        self._initialized = False
        self.current_system = 'DEFAULT'
        self.cardplay_relax_inference = 0

        self.config_path = config_path

    def initialize(self) -> bool:
        if self._initialized:
            return True

        try:
            from . import dds as _dds_mod
            self.dds = _dds_mod.DDSolver()
            self.models = None
            self.sampler = None
            self.config = None
            self._initialized = True
            if self.verbose:
                print("Engine initialized (DDS only, NN-free).")
                print(f"DDS Solver version: {self.dds.version()}")
            return True

        except Exception as e:
            print(f"Failed to initialize engine: {e}")
            import traceback
            traceback.print_exc()
            return False

    def set_bidding_system(self, system_name: str) -> bool:
        self.current_system = system_name
        try:
            from . import bid_sim
            bid_sim.set_play_system(system_name)
        except Exception:
            pass
        if self.verbose:
            print(f"Bidding system set to: {system_name}")
        return True

    @staticmethod
    def _all_hands_visible(board: BoardState) -> bool:
        played_by_seat = {s: 0 for s in Seat}
        for trick in board.tricks:
            for i, _c in enumerate(trick.cards):
                seat = Seat((trick.leader + i) % 4)
                played_by_seat[seat] += 1
        if board.current_trick is not None:
            for i, _c in enumerate(board.current_trick.cards):
                seat = Seat((board.current_trick.leader + i) % 4)
                played_by_seat[seat] += 1
        for seat in Seat:
            hand = board.hands.get(seat)
            remaining = len(hand.cards) if hand else 0
            if remaining + played_by_seat[seat] == 0:
                return False
        return True

    def get_available_systems(self) -> List[str]:
        return list(self.SYSTEM_CONFIGS.keys())

    def get_current_system(self) -> str:
        return self.current_system

    def get_bid(self, board: BoardState, seat: Seat) -> EngineResponse:
        try:
            from . import native_bidder
            from .config import get_config_manager

            sys_name = "SAYC"
            try:
                prefs = get_config_manager().config.preferences
                sys_name = getattr(prefs, "native_bidding_system",
                                   "SAYC") or "SAYC"
            except Exception:
                pass
            ne = native_bidder.NativeBiddingEngine(system=sys_name)
            return ne.get_bid(board, seat)
        except Exception as e:
            if self.verbose:
                print(f"Error getting bid: {e}")
                import traceback
                traceback.print_exc()
            return EngineResponse(action=Bid.make_pass(), who="Error")

    def get_opening_lead(self, board: BoardState) -> EngineResponse:
        try:
            from . import native_lead
            if not board.contract:
                return EngineResponse(action=None, who="NoContract")
            leader = board.contract.declarer.next()
            hand = board.hands.get(leader)
            if not hand:
                return EngineResponse(action=None, who="NoHand")
            decision = native_lead.select_opening_lead(
                hand=hand,
                contract=board.contract,
                auction=board.auction,
                dealer=board.dealer,
                leader=leader,
                vulnerability=board.vulnerability,
            )
            reason = " ".join(
                r for r in (getattr(decision, "suit_choice_reason", ""),
                            getattr(decision, "card_choice_reason", ""))
                if r).strip()
            from . import lead_sim
            sim = lead_sim.choose_opening_lead(board, leader, decision.card)
            if sim is not None:
                return EngineResponse(
                    action=sim[0], who="sim-lead",
                    candidates=[CardCandidate(card=sim[0], score=1.0)],
                    reason=sim[1], reason_tag="Opening lead")
            return EngineResponse(
                action=decision.card,
                who="native-lead",
                candidates=[CardCandidate(card=decision.card, score=1.0)],
                reason=reason or "Opening lead from the standard lead tables.",
                reason_tag="Opening lead",
            )
        except Exception as e:
            if self.verbose:
                print(f"Error getting opening lead: {e}")
                import traceback
                traceback.print_exc()
            return EngineResponse(action=None, who="Error")

    def get_card_play(self, board: BoardState, seat: Seat,
                      current_trick_cards: List[Card] = None,
                      played_tricks: List[Trick] = None) -> EngineResponse:
        hand = board.hands.get(seat)
        if not hand or not hand.cards:
            return EngineResponse(action=None, who="NoCards")
        lead_suit = (current_trick_cards[0].suit
                     if current_trick_cards else None)
        if lead_suit is not None:
            suit_cards = [c for c in hand.cards if c.suit == lead_suit]
            legal_cards = suit_cards if suit_cards else hand.cards[:]
        else:
            legal_cards = hand.cards[:]
        if not legal_cards:
            return EngineResponse(action=None, who="NoCards")
        if board.contract is not None:
            from .cardplay_plan import planned_card
            planned = planned_card(board, seat, current_trick_cards)
            if planned is not None and any(
                    c.suit == planned.suit and c.rank == planned.rank
                    for c in legal_cards):
                return EngineResponse(
                    action=planned, who="Fallback-Planner",
                    reason="Following the strategic card-play plan for this "
                           "deal (the double-dummy solve was unavailable here).",
                    reason_tag="Card-play plan")
        is_discard = (lead_suit is not None
                      and not any(c.suit == lead_suit for c in legal_cards))
        if is_discard and board.contract is not None:
            from .cardplay_planner import filter_safe_discards
            safe = filter_safe_discards(
                legal_cards, board, seat,
                current_trick_cards or [],
                board.contract.declarer)
            pick = max(safe, key=lambda c: (c.rank.value, c.suit.value))
            return EngineResponse(
                action=pick, who="Fallback",
                reason="Void in the led suit — discarding the lowest safe card, "
                       "keeping our winners and guards.",
                reason_tag="Discard")
        return EngineResponse(
            action=legal_cards[0], who="Fallback",
            reason="Following suit with a low card.",
            reason_tag="Follow suit")

    def analyze_double_dummy(self, board: BoardState) -> Dict[str, Dict[str, int]]:
        if not self._all_hands_visible(board):
            return {}

        if not self._initialized and not self.initialize():
            return {}

        with self._lock:
            try:
                from . import dds as _dds_mod
                return _dds_mod.DDSolver().solve_dd_table(board.to_pbn_deal())
            except Exception as e:
                if self.verbose:
                    print(f"Error in DD analysis: {e}")
                return {}

    def can_claim_remaining(self, board: BoardState
                             ) -> Optional["ClaimInfo"]:
        from collections import namedtuple
        ClaimInfo = namedtuple(
            "ClaimInfo",
            ["claimer_side", "tricks_to_claim",
             "declarer_side_tricks", "defense_side_tricks"])
        if not self._all_hands_visible(board):
            return None
        contract = getattr(board, "contract", None)
        if contract is None:
            return None
        played = (board.declarer_tricks + board.defense_tricks)
        if played >= 13:
            return None
        remaining = 13 - played
        if remaining < 2:
            return None
        cur_trick = getattr(board, "current_trick", None)
        cards_in_cur = (cur_trick.cards
                        if cur_trick is not None else [])
        if cur_trick is not None and len(cards_in_cur) > 0:
            leader_seat = cur_trick.leader
        else:
            last = board.tricks[-1] if board.tricks else None
            if last is None or last.winner is None:
                return None
            leader_seat = last.winner
        with self._lock:
            try:
                from . import dds as _dds_mod
                remaining_cards = {s: list(board.hands[s].cards)
                                    for s in Seat}
                played_cards: List[Card] = []
                for tk in (board.tricks or []):
                    played_cards.extend(tk.cards)
                if cur_trick is not None:
                    played_cards.extend(cur_trick.cards)
                def _drop(seat, card):
                    bucket = remaining_cards[seat]
                    for i, x in enumerate(bucket):
                        if (x.suit == card.suit
                                and x.rank == card.rank):
                            bucket.pop(i)
                            return
                for tk in (board.tricks or []):
                    s = tk.leader
                    for c in tk.cards:
                        _drop(s, c)
                        s = Seat((s + 1) % 4)
                if cur_trick is not None:
                    s = cur_trick.leader
                    for c in cur_trick.cards:
                        _drop(s, c)
                        s = Seat((s + 1) % 4)
                rank_char = "AKQJT98765432"
                def _hand_pbn(cards):
                    by_suit = {Suit.SPADES: [], Suit.HEARTS: [],
                               Suit.DIAMONDS: [], Suit.CLUBS: []}
                    for c in cards:
                        by_suit[c.suit].append(c.rank.value)
                    parts = []
                    for su in (Suit.SPADES, Suit.HEARTS,
                               Suit.DIAMONDS, Suit.CLUBS):
                        ranks = sorted(by_suit[su])
                        parts.append("".join(rank_char[r] for r in ranks)
                                     or "-")
                    return ".".join(parts)
                pbn = "N:" + " ".join(
                    _hand_pbn(remaining_cards[s])
                    for s in (Seat.NORTH, Seat.EAST,
                              Seat.SOUTH, Seat.WEST))
                strain_map = {Suit.SPADES: 1, Suit.HEARTS: 2,
                              Suit.DIAMONDS: 3, Suit.CLUBS: 4,
                              Suit.NOTRUMP: 5}
                strain_i = strain_map[contract.suit]
                cur_trick_c52: List[int] = []
                for c in cards_in_cur:
                    cur_trick_c52.append(c.suit.value * 13 + c.rank.value)
                solver = self.dds
                if solver is None:
                    solver = _dds_mod.DDSolver(dds_mode=1)
                results = solver.solve(
                    strain_i, leader_seat.value,
                    cur_trick_c52, [pbn], solutions=3)
                if not results:
                    return None
                sane = [t for v in results.values() for t in v
                        if 0 <= t <= 13]
                if not sane:
                    return None
                max_tricks = max(sane)
            except Exception:
                return None
        if max_tricks < remaining:
            return None
        leader_is_ns = leader_seat.is_ns()
        declarer = contract.declarer
        declarer_is_ns = declarer.is_ns()
        leader_is_declarer_side = (leader_is_ns == declarer_is_ns)
        if leader_is_declarer_side:
            declarer_takes = remaining
            defense_takes = 0
        else:
            declarer_takes = 0
            defense_takes = remaining
        return ClaimInfo(
            claimer_side=("NS" if leader_is_ns else "EW"),
            tricks_to_claim=remaining,
            declarer_side_tricks=(board.declarer_tricks
                                   + declarer_takes),
            defense_side_tricks=(board.defense_tricks
                                  + defense_takes))

    def get_dd_tricks(self, board: BoardState, suit: Suit, seat: Seat) -> Optional[int]:
        if not self._all_hands_visible(board):
            return None
        if not self._initialized:
            if not self.initialize():
                return None
        with self._lock:
            try:
                from . import dds as _dds_mod
                table = _dds_mod.DDSolver().solve_dd_table(board.to_pbn_deal())
                seat_char = ["N", "E", "S", "W"][seat.value]
                strain_char = ["S", "H", "D", "C", "NT"][suit.value]
                return table[seat_char][strain_char]
            except Exception as e:
                if self.verbose:
                    print(f"Error in DD solve: {e}")
                return None

    def get_mc_card_play(self, board: BoardState, seat: Seat,
                         current_trick_cards: List[Card] = None,
                         num_samples: int = 40) -> EngineResponse:
        import random

        _debug_log = os.environ.get("MC_DEBUG_LOG")
        def _log_fb(reason):
            if _debug_log:
                with open(_debug_log, "a") as f:
                    f.write(f"{reason}\n")

        if not self._initialized:
            if not self.initialize():
                return EngineResponse(action=None, who="Error")

        with self._lock:
            try:
                from .dds import DDSolver

                hand = board.hands.get(seat)
                if not hand or not hand.cards:
                    return EngineResponse(action=None, who="NoCards")

                lead_suit = None
                if current_trick_cards:
                    lead_suit = current_trick_cards[0].suit
                if lead_suit is not None:
                    suit_cards = [c for c in hand.cards if c.suit == lead_suit]
                    legal_cards = suit_cards if suit_cards else hand.cards[:]
                else:
                    legal_cards = hand.cards[:]

                if len(legal_cards) <= 1:
                    return EngineResponse(
                        action=legal_cards[0] if legal_cards else None,
                        who="MC-Forced",
                        reason="Only one legal card to play.",
                        reason_tag="Forced",
                    )

                from .cardplay_plan import planned_card
                planned = planned_card(board, seat, current_trick_cards)
                if planned is not None:
                    if any(c.suit == planned.suit
                           and c.rank == planned.rank
                           for c in legal_cards):
                        return EngineResponse(
                            action=planned,
                            who="MC-Planner",
                            reason="Following the strategic card-play plan for "
                                   "this deal (e.g. drawing trumps) — textbook "
                                   "knowledge the double-dummy score can't see "
                                   "at the single-card level.",
                            reason_tag="Card-play plan",
                        )

                my_cards = set(c.code52() for c in hand.cards)

                known_cards = {}
                known_cards[seat] = set(my_cards)

                if board.contract:
                    dummy_seat = board.contract.declarer.partner()
                    dummy_hand = board.hands.get(dummy_seat)
                    if dummy_hand and dummy_hand.cards:
                        known_cards[dummy_seat] = set(c.code52() for c in dummy_hand.cards)
                    if seat == dummy_seat:
                        decl_hand = board.hands.get(board.contract.declarer)
                        if decl_hand and decl_hand.cards:
                            known_cards[board.contract.declarer] = set(
                                c.code52() for c in decl_hand.cards)

                played_cards = set()
                for trick in board.tricks:
                    for c in trick.cards:
                        played_cards.add(c.code52())
                if current_trick_cards:
                    for c in current_trick_cards:
                        played_cards.add(c.code52())

                shown_out = {s: set() for s in Seat}
                for trick in board.tricks:
                    if trick.cards:
                        led_s = trick.cards[0].suit
                        for i, c in enumerate(trick.cards):
                            player = Seat((trick.leader + i) % 4)
                            if c.suit != led_s:
                                shown_out[player].add(led_s)

                all_known = set()
                for s_cards in known_cards.values():
                    all_known |= s_cards
                all_known |= played_cards
                unknown_cards = [c for c in range(52) if c not in all_known]

                unknown_seats = [s for s in Seat if s not in known_cards]

                cards_per_seat = {}
                total_remaining = 52 - len(played_cards)
                played_per_seat = {s: 0 for s in Seat}
                for trick in board.tricks:
                    for i, _c in enumerate(trick.cards):
                        ps = Seat((trick.leader + i) % 4)
                        played_per_seat[ps] += 1
                if current_trick_cards:
                    cur_leader = Seat(
                        (seat - len(current_trick_cards)) % 4)
                    for i, _c in enumerate(current_trick_cards):
                        ps = Seat((cur_leader + i) % 4)
                        played_per_seat[ps] += 1
                for s in Seat:
                    if s in known_cards:
                        cards_per_seat[s] = len(known_cards[s])
                    else:
                        orig_hand = board.hands.get(s)
                        if orig_hand and orig_hand.cards:
                            cards_per_seat[s] = len(orig_hand.cards)
                        else:
                            cards_per_seat[s] = max(
                                0, 13 - played_per_seat[s])

                trump_suit = board.contract.suit if board.contract else Suit.NOTRUMP

                if current_trick_cards:
                    trick_leader = Seat((seat - len(current_trick_cards)) % 4)
                else:
                    trick_leader = seat

                current_trick_52 = []
                if current_trick_cards:
                    for c in current_trick_cards:
                        current_trick_52.append(c.code52())

                effective_shown_out = {s: set(shown_out[s])
                                       for s in Seat}
                for su in Suit:
                    if su == Suit.NOTRUMP:
                        continue
                    has_in_pool = any(c // 13 == su.value
                                      for c in unknown_cards)
                    if not has_in_pool:
                        continue
                    eligible = [s for s in unknown_seats
                                if su not in effective_shown_out[s]]
                    if not eligible:
                        for s in unknown_seats:
                            effective_shown_out[s].discard(su)

                from .bidding_systems import get_system as _get_system
                try:
                    sys_obj = _get_system(self.current_system)
                except Exception:
                    sys_obj = None
                try:
                    from . import auction_inference
                    _ai_constraints = auction_inference.infer_constraints(
                        board, sys_obj)
                    _ai_constraints = (
                        auction_inference.tighten_from_play(
                            board, _ai_constraints))
                    hcp_ranges = (
                        auction_inference
                        .hcp_ranges_from_constraints(_ai_constraints))
                    shape_ranges = (
                        auction_inference
                        .shape_ranges_from_constraints(_ai_constraints))
                except Exception:
                    hcp_ranges = _derive_hcp_constraints(board, sys_obj)
                    shape_ranges = _derive_shape_constraints(board, sys_obj)
                if self.cardplay_relax_inference:
                    slack = self.cardplay_relax_inference
                    if _debug_log:
                        _log_fb(f"pre-relax-hcp "
                                f"ranges={ {s.name: hcp_ranges[s] for s in hcp_ranges} }")
                    hcp_ranges = {
                        s: (max(0, lo - slack), min(37, hi + slack))
                        for s, (lo, hi) in hcp_ranges.items()}
                    shape_ranges = {}
                    if _debug_log:
                        _log_fb(f"post-relax-hcp slack={slack} "
                                f"ranges={ {s.name: hcp_ranges[s] for s in hcp_ranges} }")
                _hcp_of_c52 = [0] * 52
                for i in range(52):
                    rank = i % 13
                    _hcp_of_c52[i] = (4, 3, 2, 1)[rank] if rank < 4 else 0
                known_hcp_by_seat = {}
                for s in Seat:
                    kc = known_cards.get(s, set())
                    known_hcp_by_seat[s] = sum(_hcp_of_c52[c] for c in kc)

                sample_hands_pbn = []
                for relax_level in (0, 1, 2):
                    if sample_hands_pbn:
                        break
                    active_shown_out = (
                        {s: set() for s in Seat} if relax_level >= 2
                        else effective_shown_out)
                    active_hcp_ranges = (
                        hcp_ranges if relax_level == 0 else None)
                    active_shape_ranges = (
                        shape_ranges if relax_level == 0 else None)
                    for _ in range(num_samples):
                        pool = list(unknown_cards)
                        random.shuffle(pool)

                        sample = dict(known_cards)
                        remaining = {s: cards_per_seat.get(s, 0)
                                     for s in unknown_seats}
                        valid = True
                        for c52 in pool:
                            c_suit = Suit(c52 // 13)
                            eligible = [s for s in unknown_seats
                                        if remaining[s] > 0
                                        and c_suit not in active_shown_out[s]]
                            if not eligible:
                                valid = False
                                break
                            chosen = random.choices(
                                eligible,
                                weights=[remaining[s] for s in eligible],
                                k=1)[0]
                            sample.setdefault(chosen, set()).add(c52)
                            remaining[chosen] -= 1

                        if not valid or any(remaining[s] > 0
                                             for s in unknown_seats):
                            continue

                        if active_hcp_ranges is not None:
                            ok = True
                            for s in unknown_seats:
                                lo, hi = active_hcp_ranges.get(
                                    s, (0, 37))
                                hcp = known_hcp_by_seat[s] + sum(
                                    _hcp_of_c52[c]
                                    for c in sample.get(s, []))
                                if hcp < lo or hcp > hi:
                                    ok = False
                                    break
                            if not ok:
                                if _debug_log:
                                    _log_fb(f"sample-rejected-hcp")
                                continue

                        if active_shape_ranges is not None:
                            ok = True
                            for s in unknown_seats:
                                seat_shape = active_shape_ranges.get(s)
                                if not seat_shape:
                                    continue
                                seat_cards = sample.get(s, set())
                                seat_cards = seat_cards | known_cards.get(s, set())
                                for suit_val, (mn, mx) in seat_shape.items():
                                    n = sum(1 for c in seat_cards
                                            if c // 13 == suit_val)
                                    if n < mn or n > mx:
                                        ok = False
                                        break
                                if not ok:
                                    break
                            if not ok:
                                if _debug_log:
                                    _log_fb(f"sample-rejected-shape")
                                continue

                        hand_strs = []
                        for s in [Seat.NORTH, Seat.EAST,
                                  Seat.SOUTH, Seat.WEST]:
                            suits = [[], [], [], []]
                            for c52 in sorted(sample.get(s, [])):
                                si = c52 // 13
                                ri = c52 % 13
                                suits[si].append('AKQJT98765432'[ri])
                            hand_strs.append('.'.join(
                                ''.join(s) if s else '-' for s in suits))
                        pbn = 'N:' + ' '.join(hand_strs)
                        sample_hands_pbn.append(pbn)

                if not sample_hands_pbn:
                    _log_fb(
                        f"no-valid-samples seat={seat.name} "
                        f"trump={trump_suit.name} leader={trick_leader.name} "
                        f"unknown_seats={[s.name for s in unknown_seats]} "
                        f"cards_per_seat={ {s.name: cards_per_seat[s] for s in Seat} } "
                        f"shown_out={ {s.name: [x.name for x in shown_out[s]] for s in Seat if shown_out[s]} } "
                        f"unknown_cards_n={len(unknown_cards)} "
                        f"cur_trick={current_trick_52}")
                    return self.get_card_play(board, seat, current_trick_cards)

                local_dds = DDSolver(dds_mode=1)
                try:
                    dd_results = local_dds.solve(
                        trump_suit.value + 1,
                        trick_leader.value,
                        current_trick_52,
                        sample_hands_pbn,
                        3
                    )
                except Exception as e:
                    if self.verbose:
                        print(f"MC DDS solve error: {e}")
                    _log_fb(f"dds-exception:{type(e).__name__}:{e}")
                    return self.get_card_play(board, seat, current_trick_cards)

                if not dd_results:
                    _log_fb("dds-empty-result")
                    return self.get_card_play(board, seat, current_trick_cards)

                avg_tricks = {}
                for card52, tricks_list in dd_results.items():
                    avg_tricks[card52] = sum(tricks_list) / len(tricks_list)

                legal_codes = set(c.code52() for c in legal_cards)
                legal_results = {c: t for c, t in avg_tricks.items() if c in legal_codes}

                if (current_trick_cards and board.contract is not None
                        and not any(c.suit == current_trick_cards[0].suit
                                    for c in legal_cards)):
                    from .cardplay_planner import filter_safe_discards
                    legal_card_objs = [Card.from_code52(c)
                                        for c in legal_codes]
                    safe = filter_safe_discards(
                        legal_card_objs, board, seat,
                        current_trick_cards,
                        board.contract.declarer)
                    if os.environ.get("PLANNER_TRACE"):
                        print(f"[planner] seat={seat.name} "
                              f"legal={[str(c) for c in legal_card_objs]} "
                              f"safe={[str(c) for c in safe]}",
                              file=sys.stderr)
                    safe_codes = set(c.code52() for c in safe)
                    filtered = {c: t for c, t in legal_results.items()
                                if c in safe_codes}
                    if filtered:
                        legal_results = filtered

                if not legal_results:
                    _log_fb(
                        f"no-legal-results seat={seat.name} "
                        f"dds_keys={sorted(avg_tricks)} "
                        f"legal={sorted(legal_codes)} "
                        f"trump={trump_suit.name} leader={trick_leader.name} "
                        f"cur_trick={current_trick_52} "
                        f"sample_pbn[0]={sample_hands_pbn[0] if sample_hands_pbn else None}")
                    return self.get_card_play(board, seat, current_trick_cards)

                best_score = max(legal_results.values())
                tied = [c for c, s in legal_results.items()
                        if best_score - s < 0.01]
                legal_in_suit = [c.code52() for c in legal_cards
                                 if c.suit == lead_suit]
                override = _position_override_card(
                    tied, board, seat, current_trick_cards,
                    lead_suit, board.contract.declarer if board.contract else None,
                    legal_in_suit=legal_in_suit)
                if override is not None:
                    best_card52 = override
                    if _debug_log:
                        _log_fb(f"override-present-count")
                else:
                    best_card52 = max(tied, key=lambda c: c % 13)
                best_card = Card.from_code52(best_card52)

                candidates = []
                for c52, avg in sorted(legal_results.items(), key=lambda x: x[1], reverse=True):
                    c = Card.from_code52(c52)
                    candidates.append(CardCandidate(
                        card=c,
                        score=avg,
                        expected_tricks=avg
                    ))

                inferences = None
                try:
                    from . import auction_inference
                    inferences = auction_inference.explain(board, sys_obj)
                    if not inferences:
                        inferences = None
                except Exception:
                    pass
                best_avg = legal_results.get(best_card52)
                reason = (
                    "Monte-Carlo + double-dummy: generated random layouts "
                    "consistent with the bidding and the cards played, solved "
                    "each double-dummy, and picked the card with the highest "
                    "average trick count")
                if best_avg is not None:
                    reason += f" ({best_avg:.2f} expected tricks)."
                else:
                    reason += "."
                return EngineResponse(
                    action=best_card,
                    candidates=candidates,
                    who="MC",
                    auction_inferences=inferences,
                    reason=reason,
                    reason_tag="Monte-Carlo + DDS",
                )

            except Exception as e:
                if self.verbose:
                    print(f"Error in MC card play: {e}")
                    import traceback
                    traceback.print_exc()
                _log_fb(f"outer-exception:{type(e).__name__}:{e}")
                return self.get_card_play(board, seat, current_trick_cards)

    def get_dd_card_play(self, board: BoardState, seat: Seat,
                         current_trick_cards: List[Card] = None) -> EngineResponse:
        if not self._all_hands_visible(board):
            return EngineResponse(action=None, who="NoDD")
        if not self._initialized:
            if not self.initialize():
                return EngineResponse(action=None, who="Error")

        with self._lock:
            try:
                hand = board.hands.get(seat)
                if not hand or not hand.cards:
                    return EngineResponse(action=None, who="NoCards")

                lead_suit = None
                if current_trick_cards:
                    lead_suit = current_trick_cards[0].suit

                if lead_suit is not None:
                    suit_cards = [c for c in hand.cards if c.suit == lead_suit]
                    legal_cards = suit_cards if suit_cards else hand.cards
                else:
                    legal_cards = hand.cards[:]

                if not legal_cards:
                    return EngineResponse(action=None, who="NoCards")

                if len(legal_cards) == 1:
                    return EngineResponse(action=legal_cards[0], who="DD-Forced")

                best_card = None
                best_tricks = -1
                candidates = []

                for card in legal_cards:
                    if lead_suit is None:
                        suit_len = hand.suit_length(card.suit)
                        score = suit_len * 10 + (13 - card.rank.value)
                    elif card.suit == lead_suit:
                        score = 13 - card.rank.value
                    else:
                        suit_len = hand.suit_length(card.suit)
                        score = -suit_len * 10 + card.rank.value

                    candidates.append(CardCandidate(
                        card=card,
                        score=float(score),
                        expected_tricks=None
                    ))

                    if score > best_tricks:
                        best_tricks = score
                        best_card = card

                candidates.sort(key=lambda c: c.score, reverse=True)
                return EngineResponse(
                    action=best_card or legal_cards[0],
                    candidates=candidates,
                    who="DD"
                )

            except Exception as e:
                if self.verbose:
                    print(f"Error in DD card play: {e}")
                    import traceback
                    traceback.print_exc()

        return self.get_card_play(board, seat, current_trick_cards)

    def calculate_score(self, contract: Contract, tricks: int,
                       vulnerable: bool) -> int:
        try:
            from .scoring import calculate_contract_score
            return calculate_contract_score(contract, tricks, vulnerable)
        except Exception as e:
            if self.verbose:
                print(f"Error calculating score: {e}")
            return 0

    def random_deal(self, board_number: int = None) -> BoardState:
        if board_number is None:
            board_number = np.random.randint(1, 1000)

        np.random.seed(board_number)

        all_cards = list(range(52))
        np.random.shuffle(all_cards)

        board = BoardState(board_number=board_number)
        dealer, vuln = BoardState._board_dealer_vuln(board_number)
        board.dealer = dealer
        board.vulnerability = vuln

        for i, seat in enumerate([Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]):
            cards = [Card.from_code52(c) for c in all_cards[i*13:(i+1)*13]]
            board.hands[seat] = Hand(cards)

        return board

    @property
    def is_ready(self) -> bool:
        return self._initialized

    def cleanup(self):
        self.models = None
        self.sampler = None
        self.dds = None
        self._initialized = False

    def shutdown(self):
        self.cleanup()


def _position_override_card(tied_cards, board, seat,
                            current_trick_cards, lead_suit,
                            declarer, legal_in_suit=None):
    from .models import Seat

    if declarer is None or lead_suit is None or not tied_cards:
        return None

    dummy = declarer.partner()
    is_defender = seat != declarer and seat != dummy
    if not is_defender:
        return None

    if current_trick_cards:
        trick_leader = Seat(
            (seat - len(current_trick_cards)) % 4)
    else:
        return None

    trump = board.contract.suit if board.contract else None
    if trump is not None and lead_suit == trump:
        return None

    tied_in_suit = [c for c in tied_cards if c // 13 == lead_suit.value]
    if not tied_in_suit:
        hand_d = board.hands.get(seat)
        if hand_d is None:
            return None
        from .models import Suit as _Suit
        by_suit = {}
        for c in tied_cards:
            by_suit.setdefault(c // 13, []).append(c)
        best_suit, best_hcp = None, 0
        for su in by_suit:
            sv = _Suit(su)
            if trump is not None and sv == trump:
                continue
            shcp = sum((4 - c.rank.value) if c.rank.value <= 3 else 0
                       for c in hand_d.cards if c.suit == sv)
            if shcp > best_hcp:
                best_hcp, best_suit = shcp, su
        if best_suit is not None and best_hcp >= 2:
            small = [c for c in by_suit[best_suit] if c % 13 >= 4]
            if small:
                return min(small, key=lambda c: c % 13)
        return max(tied_cards, key=lambda c: c % 13)

    played_in_suit = 0
    for trick in board.tricks:
        for i, c in enumerate(trick.cards):
            ps = Seat((trick.leader + i) % 4)
            if ps == seat and c.suit == lead_suit:
                played_in_suit += 1

    if played_in_suit > 1:
        return None
    if played_in_suit == 0 and trick_leader.partner() != seat:
        return None

    hand = board.hands.get(seat)
    remaining_in_suit = (
        sum(1 for c in hand.cards if c.suit == lead_suit)
        if hand else 0)
    original_count = played_in_suit + remaining_in_suit

    led_card = current_trick_cards[0]
    led_is_honor = (led_card.rank.value <= 1)
    if played_in_suit == 0 and trick_leader.partner() == seat \
            and led_is_honor:
        suit_hcp_held = sum(
            (4 - c.rank.value) if c.rank.value <= 3 else 0
            for c in hand.cards if c.suit == lead_suit)
        pool = (legal_in_suit if legal_in_suit else tied_in_suit)
        small_pool = [c for c in pool if c % 13 >= 4]
        if small_pool:
            if suit_hcp_held >= 1:
                return min(small_pool, key=lambda c: c % 13)
            return max(small_pool, key=lambda c: c % 13)
        return None

    if original_count in (2, 4, 6):
        return max(tied_in_suit, key=lambda c: c % 13)
    if original_count in (3, 5):
        small_tied = [c for c in tied_in_suit if c % 13 >= 4]
        if small_tied:
            return min(small_tied, key=lambda c: c % 13)
        return None

    return None


def _derive_hcp_constraints(board, system) -> dict:
    from .models import Seat, Suit

    ranges = {s: (0, 37) for s in Seat}
    if not getattr(board, "auction", None):
        return ranges

    nt_min = getattr(system, "one_nt_min_hcp", 15) if system else 15
    nt_max = getattr(system, "one_nt_max_hcp", 17) if system else 17
    strong_call = getattr(system, "strong_open_call", "2C") \
        if system else "2C"
    raw_rules = getattr(system, "raw_rules", set()) if system else set()
    precision_2d_three_suiter = any(
        k.startswith("open.2d.three_suiter") for k in raw_rules)

    first_action = {s: None for s in Seat}
    first_action_idx = {s: None for s in Seat}
    cur = board.dealer
    for i, b in enumerate(board.auction):
        if first_action[cur] is None and not b.is_pass:
            first_action[cur] = b
            first_action_idx[cur] = i
        cur = Seat((cur + 1) % 4)

    def _range_for(b):
        if b is None:
            return (0, 9)
        if b.is_double or b.is_redouble:
            return (0, 37)
        if b.suit is None:
            return (0, 37)
        if b.level == 1:
            if b.suit == Suit.NOTRUMP:
                return (nt_min, nt_max)
            if strong_call == "1C" and b.suit == Suit.CLUBS:
                return (16, 37)
            if strong_call == "1C":
                return (10, 15)
            return (10, 21)
        if b.level == 2:
            if b.suit == Suit.CLUBS:
                if strong_call == "2C":
                    return (22, 37)
                return (11, 15)
            if b.suit == Suit.DIAMONDS:
                if precision_2d_three_suiter:
                    return (11, 15)
                return (5, 11)
            if b.suit == Suit.NOTRUMP:
                return (20, 22)
            return (5, 11)
        if b.level == 3:
            if b.suit == Suit.NOTRUMP:
                return (0, 21)
            return (4, 10)
        if b.level == 4:
            if b.suit == Suit.NOTRUMP:
                return (0, 37)
            return (4, 10)
        return (0, 37)

    for s in Seat:
        ranges[s] = _range_for(first_action[s])

    return ranges


def _derive_shape_constraints(board, system) -> dict:
    from .models import Seat, Suit

    shapes: dict = {s: {} for s in Seat}
    if not getattr(board, "auction", None):
        return shapes

    strong_call = getattr(system, "strong_open_call", "2C") \
        if system else "2C"
    raw_rules = getattr(system, "raw_rules", set()) if system else set()
    precision_2d_three_suiter = any(
        k.startswith("open.2d.three_suiter") for k in raw_rules)
    five_card_majors = True
    open_1m_min_clubs = 3 if strong_call == "2C" else 2

    first_action = {s: None for s in Seat}
    cur = board.dealer
    for b in board.auction:
        if first_action[cur] is None and not b.is_pass:
            first_action[cur] = b
        cur = Seat((cur + 1) % 4)

    def _shape_for(b):
        if b is None or b.is_pass or b.is_double or b.is_redouble:
            return {}
        if b.suit is None:
            return {}
        if b.level == 1 and b.suit == Suit.NOTRUMP:
            return {su.value: (2, 5) for su in (Suit.SPADES, Suit.HEARTS,
                                                Suit.DIAMONDS, Suit.CLUBS)}
        if b.level == 1 and b.suit in (Suit.HEARTS, Suit.SPADES):
            if five_card_majors:
                return {b.suit.value: (5, 13)}
        if b.level == 1 and b.suit in (Suit.CLUBS, Suit.DIAMONDS):
            if strong_call == "1C" and b.suit == Suit.CLUBS:
                return {}
            return {b.suit.value: (open_1m_min_clubs, 13),
                    Suit.HEARTS.value: (0, 4),
                    Suit.SPADES.value: (0, 4)}
        if b.level == 2:
            if b.suit == Suit.CLUBS:
                if strong_call == "2C":
                    return {}
                return {b.suit.value: (6, 13)}
            if b.suit == Suit.DIAMONDS:
                if precision_2d_three_suiter:
                    return {Suit.DIAMONDS.value: (0, 1),
                            Suit.HEARTS.value: (3, 6),
                            Suit.SPADES.value: (3, 6)}
                return {b.suit.value: (5, 6)}
            if b.suit == Suit.NOTRUMP:
                return {su.value: (2, 5) for su in (Suit.SPADES, Suit.HEARTS,
                                                    Suit.DIAMONDS, Suit.CLUBS)}
            return {b.suit.value: (5, 6)}
        if b.level == 3 and b.suit != Suit.NOTRUMP:
            return {b.suit.value: (6, 7)}
        if b.level == 4 and b.suit in (Suit.HEARTS, Suit.SPADES,
                                       Suit.CLUBS, Suit.DIAMONDS):
            return {b.suit.value: (6, 8)}
        return {}

    for s in Seat:
        shapes[s] = _shape_for(first_action[s])

    return shapes
