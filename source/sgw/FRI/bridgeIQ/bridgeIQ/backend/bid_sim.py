# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import hashlib
import math
import os
import random
import time
from typing import Dict, List, Optional, Tuple

from .models import Bid, BoardState, Card, Hand, Rank, Seat, Suit, Vulnerability

ENABLED = os.environ.get("BIQ_BID_SIM", "1") == "1"
N_SAMPLES = int(os.environ.get("BIQ_BID_SIM_SAMPLES", "64"))
BUDGET = float(os.environ.get("BIQ_BID_SIM_BUDGET", "6.0"))
MARGIN = float(os.environ.get("BIQ_BID_SIM_MARGIN", "0.8"))
MIN_SAMPLES = 12
STALL = int(os.environ.get("BIQ_SAMPLER_STALL", "300"))
T_MIN = float(os.environ.get("BIQ_BID_SIM_TMIN", "2.0"))
KEEP_ACTION = os.environ.get("BIQ_SIM_KEEP_ACTION", "1") == "1"
SIM_SLAM_MODE = os.environ.get("BIQ_SIM_SLAM", "auto")
SIM_SLAM = SIM_SLAM_MODE != "0"


def _slam_on(system) -> bool:
    if not SIM_SLAM:
        return False
    if SIM_SLAM_MODE == "auto" and getattr(system, "strong_open_call", "2C") == "1C":
        return False
    return True
SIM_SLAM_MIN = float(os.environ.get("BIQ_SIM_SLAM_MIN", "30"))
SIM_SLAM_ASK = os.environ.get("BIQ_SIM_SLAM_ASK", "1") == "1"
SIM_PM = os.environ.get("BIQ_SIM_PM", "0") == "1"
SLAM_STATS = {"offered": 0, "checked": 0, "chosen": 0}


def set_enabled(on: bool) -> None:
    global ENABLED
    ENABLED = bool(on)

_SUITS = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
_CARDS = [Card(Suit(c // 13), Rank(c % 13)) for c in range(52)]
_HCP = [4, 3, 2, 1] + [0] * 9
_STRAIN = {Suit.SPADES: "S", Suit.HEARTS: "H", Suit.DIAMONDS: "D",
           Suit.CLUBS: "C", Suit.NOTRUMP: "NT"}
_IMPTAB = [20, 50, 90, 130, 170, 220, 270, 320, 370, 430, 500, 600, 750,
           900, 1100, 1300, 1500, 1750, 2000, 2250, 2500, 3000, 3500, 4000]

_CONVENTIONAL = ("after partner's forcing pass", "rho bid again, partner silent",
                 "partner's second x is takeout",
                 "take out partner's double", "reopening 1nt (11-14)",
                 ": reopening, ", "partner's takeout x of 1nt", "strong 1c, partner's x of", "(partner's 3-level overcall)", "after my game raise (", "kokish: 3h, heart support", "kokish: hearts and ", "balancing x of their 1", "1s-2c: ", ": four of their ", "(strong 1c)", "kokish 2h: hearts or", "overcall over weak 2d: ", "leaping michaels 4", "at the three level", "): x, 5-7 hcp", "x, 5-7 hcp, short in theirs", "advance partner's x of their strong 1c", "accept partner's jump after my negative x", "six-card suit, four of their", "x of their 1nt overcall", " over their x: ", " over their 1nt: ", "pass their 1nt: ", "after partner's 3", "over their jump: ", "4nt rkc for ", "jump shift over the forcing 1nt", "probe for 3nt over partner's 3", "major over partner's new 3", "three trumps over their bid, ", "over their overcall", "reopening with a six-card ", "forcing auction, no pass at the three level", "cue-bid after my negative x", "of theirs: no penalty pass", "ask after my 2nt limit raise", "preemptive jump raise of the overcall: ", "stayman after 1c-1h-1nt", "weak jump overcall: six ", "for partner's overcall over their 4", "for 3nt (after my probe)", "partner's 3h probe", "partner's 3s probe", "answering the 3h probe", "no stopper for 3nt (partner's probe)", "four-card raise, ", "too weak for a negative x at the two level", "back to my four-card major over partner's second x", "and shortness over their 4", "partner's 3h was competitive", "partner's 3s was competitive", "trumps and shortness", "negative x, 8+ hcp, no clear positive", "invitational raise after 1d-1", "invitation after 1d-1", "after partner's forcing jump", "over partner's forcing jump after my 1nt", "over the weak two: six ", "seven-card suit over partner's preempt", "over their 4h: ", "over their 4s: ", "balancing: no x of their", "kokish: 2nt, big balanced", "precision 2d-2nt relay", "stayman: five-card", "(stayman", 
    "is a cue below game", "in competition after my negative x",
    "hcp, no shortness", "pass the weak two: misfit",
    "three trumps opposite a six-card major", ": four h and five", ": four s and five",
    "competitive jump raise (4 trumps",
    "with values: ", "seven-card side suit,",
    "seven-card major, ",
    "-card suit, short in their",
    "rkc", "blackwood", "keycard", "key card", "king", "gerber", "cuebid",
    "cue-bid", "cue bid", "control", "asking", "relay", "stayman", "transfer",
    "jacoby", "lebensohl", "michaels", "landy", "ghestem", "unusual",
    "kokish", "drury", "bergen", "truscott", "splinter", "smolen",
    "new minor", "fourth-suit", "fourth suit", "nmf", "puppet", "waiting",
    "strong, artificial", "strong artificial", "quant", "grand", "slam",
    "super-accept", "negative double", "responsive", "support double",
    "ucb", "unassuming", "sandwich", "forcing",
    "their strong 1c",
    "2nt-3s", "both minors", "three-suiter",
    "for partner's takeout x", "cue of theirs", "behind them",
    "preference to partner's first suit", "instead of a takeout double",
    "no raise to the",
    "accept the invitation (",
    "passed-hand limit raise",
    "Stayman over 1C-1H-1NT", "Stayman answer", "after Stayman",
    "(Stayman first)",
    "2NT inquiry (feature ask), balanced",
    "over the forcing 1NT", "opposite 18-19", "opposite the jump rebid",
    "preference, doubleton", "Pass 1NT: 5-3-3-2 minimum",
    "over the double: 4-card major", "over the double: 5-card major",
    "(partner's both majors)", "both majors (5+S, 4+H)", "opener chose the major",
    "natural over the balanced 1H",
    "Cue raise: ", "opposite the cue raise", "accept the cue raise",
    "six-card suit over their 1NT, to play",
    "balanced with four clubs", "game try after the raise (",
    "control, fit for partner's",
    "slam try after opener's jump raise",
    "No weak jump overcall", "Pass the raise: 4 trumps",
    "weak 5-5", "weak two-suiter", "weak, six-card suit over 1NT", "weak, five of partner's minor",
    "checkback over the 2NT rebid", "Checkback answer",
    "four trumps opposite the weak two", "seven-card weak two, partner raised",
)


def _imp(diff: float) -> int:
    a = abs(diff)
    n = 0
    for t in _IMPTAB:
        if a >= t:
            n += 1
        else:
            break
    return n if diff >= 0 else -n


def _key(b: Bid) -> str:
    if b.is_pass:
        return "P"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}{_STRAIN.get(b.suit, '?')}"


def _hand_of(cards: List[int]) -> Hand:
    return Hand(cards=[_CARDS[c] for c in cards])


def _code(card: Card) -> int:
    return int(card.suit) * 13 + int(card.rank)

def duplicate_score(level: int, suit: Suit, tricks: int, vul: bool,
                    dbl: int) -> int:
    need = level + 6
    if tricks >= need:
        per = 20 if suit in (Suit.CLUBS, Suit.DIAMONDS) else 30
        trick_pts = (per * level + (10 if suit == Suit.NOTRUMP else 0)) * (1, 2, 4)[dbl]
        s = trick_pts + ((500 if vul else 300) if trick_pts >= 100 else 50)
        if level == 6:
            s += 750 if vul else 500
        if level == 7:
            s += 1500 if vul else 1000
        if dbl:
            s += (50, 50, 100)[dbl]
            s += (tricks - need) * (200 if vul else 100) * dbl
        else:
            s += (tricks - need) * per
        return s
    down = need - tricks
    if not dbl:
        return -down * (100 if vul else 50)
    if vul:
        pen = 200 + 300 * (down - 1)
    else:
        pen = 100 + 200 * min(down - 1, 2) + 300 * max(down - 3, 0)
    return -pen * dbl


def _side_vul(vul: Vulnerability, seat: Seat) -> bool:
    return (vul == Vulnerability.BOTH
            or (vul == Vulnerability.NS and seat.is_ns())
            or (vul == Vulnerability.EW and not seat.is_ns()))


def final_contract(auction: List[Bid], dealer: Seat):
    seat, last, last_seat, dbl, first = dealer, None, None, 0, {}
    for b in auction:
        if b.is_double:
            dbl = 1
        elif b.is_redouble:
            dbl = 2
        elif not b.is_pass:
            last, last_seat, dbl = b, seat, 0
            first.setdefault((seat.is_ns(), b.suit), seat)
        seat = seat.next()
    if last is None:
        return None
    return last.level, last.suit, first[(last_seat.is_ns(), last.suit)], dbl


_NOISE = ((-1, 0.2), (0, 0.6), (1, 0.2))
_NOISE_DOWN = ((-2, 0.02), (-1, 0.12), (0, 0.48), (1, 0.27), (2, 0.11))
_DN = os.environ.get("BIQ_SIM_DOWN_NOISE", "0")
DOWN_NOISE = _DN == "1"
DOWN_NOISE_DEF = _DN == "def"
_ORDER = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]
DBL_RISK = os.environ.get("BIQ_SIM_DBL_RISK", "0")


def _exp_score(level, suit, t, vul, dbl, noise=True, down=False) -> float:
    if not noise:
        return float(duplicate_score(level, suit, t, vul, dbl))
    dist = _NOISE_DOWN if ((DOWN_NOISE or down) and t < level + 6) else _NOISE
    return sum(p * duplicate_score(level, suit, max(0, min(13, t + d)), vul, dbl)
               for d, p in dist)


def robust_result(contract, tab, vulnerability, noise: bool = True,
                  competent_ns: Optional[bool] = None, risk: str = "0", down: Optional[bool] = None) -> float:
    if down is None:
        down = DOWN_NOISE_DEF
    if contract is None:
        return 0.0
    level, suit, decl, dbl = contract
    decl_ns = decl.is_ns()
    t = tab[decl.name[0]][_STRAIN[suit]]
    v = _side_vul(vulnerability, decl)
    if competent_ns is not None and competent_ns == decl_ns:
        sc = _exp_score(level, suit, t, v, dbl, noise, down=down)
        if dbl == 1 and risk in ("esc", "1"):
            mine = [s for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST) if s.is_ns() == decl_ns]
            for st in _ORDER:
                if st == suit:
                    continue
                lvl = level if _ORDER.index(st) > _ORDER.index(suit) else level + 1
                if lvl > 7:
                    continue
                for d in mine:
                    try:
                        tt = tab[d.name[0]][_STRAIN[st]]
                    except KeyError:
                        continue
                    alt = min(_exp_score(lvl, st, tt, v, 0, noise), _exp_score(lvl, st, tt, v, 1, noise))
                    if alt > sc:
                        sc = alt
        return sc if decl_ns else -sc
    if dbl == 0 or (dbl == 1 and risk in ("roll", "1")):
        plain = _exp_score(level, suit, t, v, 0, noise)
        doubled = _exp_score(level, suit, t, v, 1, noise)
        decl_score = min(plain, doubled)
    else:
        decl_score = _exp_score(level, suit, t, v, dbl, noise)
    defenders = [s for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)
                 if s.is_ns() != decl_ns]
    dv = _side_vul(vulnerability, defenders[0])
    best_def = -decl_score
    for st in _ORDER:
        lvl = level if _ORDER.index(st) > _ORDER.index(suit) else level + 1
        if lvl > 7:
            continue
        for d in defenders:
            try:
                tt = tab[d.name[0]][_STRAIN[st]]
            except KeyError:
                continue
            sc = min(_exp_score(lvl, st, tt, dv, 0, noise),
                     _exp_score(lvl, st, tt, dv, 1, noise))
            if sc > best_def:
                best_def = sc
    return best_def if not decl_ns else -best_def


def _over(auction: List[Bid]) -> bool:
    if len(auction) >= 4 and all(b.is_pass for b in auction[-4:]):
        return True
    return (len(auction) >= 4 and all(b.is_pass for b in auction[-3:])
            and any(not b.is_pass for b in auction[:-3]))

ALERT_GATE = os.environ.get("BIQ_SIM_ALERT_GATE", "comp")


def _alert_blocks(state, k: int, s: Seat) -> bool:
    if ALERT_GATE == "off":
        return False
    if ALERT_GATE == "any":
        return True
    if ALERT_GATE == "comp":
        return not any(s2 not in (state.seat, state.seat.partner()) and not b2.is_pass
                       for s2, b2 in state.bids)
    if ALERT_GATE == "comp2":
        return not _contested_comp2(state)
    later = any(s2 == s and not b2.is_pass for s2, b2 in state.bids[k + 1:])
    if later:
        return False
    if ALERT_GATE == "partner":
        return s == state.seat.partner()
    return True


def _contested_comp2(state) -> bool:
    ours = (state.seat, state.seat.partner())
    last = None
    for s2, b2 in state.bids:
        if b2.is_pass:
            continue
        if s2 not in ours:
            if not ((b2.is_double or b2.is_redouble) and last is not None
                    and last[0] in ours and last[1].alert):
                return True
        last = (s2, b2)
    return False


def should_simulate(state, rule_bid: Bid, system) -> bool:
    from . import native_bidder as nb
    if state.opener_seat is None:
        return False
    if rule_bid.alert:
        return False
    why = (rule_bid.explanation or "").lower()
    if any(k.lower() in why for k in _CONVENTIONAL):
        return False
    ours = (state.seat, state.seat.partner())
    for k, (s, b) in enumerate(state.bids):
        if b.is_pass or b.is_double or b.is_redouble:
            continue
        if s in ours and b.alert and _alert_blocks(state, k, s):
            return False
        if s in ours and b.suit == Suit.NOTRUMP and b.level >= 4:
            return False
    if (state.last_level or 0) >= 6:
        return False
    partner_opened = state.opener_seat == state.seat.partner()
    if partner_opened and not state.my_bids and not state.opp_overcalled:
        return False
    try:
        if nb._partner_was_forcing(state):
            return False
        if nb._slam_already_explored(state):
            return False
    except Exception:
        return False
    return True

def _refprog_bad(dealer: Seat, auction: List[Bid], idx: int, seat: Seat,
               actual: Bid, cards: List[int]) -> Optional[int]:
    from . import refprog_model
    ctx = refprog_model.context([_key(b) for b in auction[:idx]],
                              dealer.value, seat.value)
    p = refprog_model.profile(ctx, _key(actual))
    if p is None:
        return None
    lens = [0, 0, 0, 0]
    for x in cards:
        lens[x // 13] += 1
    hcp = sum(_HCP[x % 13] for x in cards)
    return 0 if refprog_model.fits(p, hcp, lens) else 1


class _Sampler:

    def __init__(self, state, hand: Hand, system, rng: random.Random,
                 deadline: float, stall: Optional[int] = None):
        from . import native_bidder as nb
        self.nb = nb
        self.state = state
        self.system = system
        self.rng = rng
        self.deadline = deadline
        self.stall = STALL if stall is None else stall
        self.me = state.seat
        self.dealer = state.dealer
        self.vul = state.vulnerability
        self.auction = [b for _s, b in state.bids]
        self.hidden = [s for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)
                       if s != self.me]
        mine = {_code(c) for c in hand.cards}
        self.unknown = [c for c in range(52) if c not in mine]
        self.calls: Dict[Seat, List[Tuple[int, Bid]]] = {s: [] for s in self.hidden}
        seat = self.dealer
        for i, b in enumerate(self.auction):
            if seat in self.calls:
                self.calls[seat].append((i, b))
            seat = seat.next()
        self.cache: Dict[Tuple[Seat, Tuple[int, ...]], int] = {}
        self._nofit: set = set()
        from . import refprog_model
        self.opp_model = refprog_model.enabled()
        self.limits = self._learned_limits()

    def _learned_limits(self):
        written = self._soft_limits()
        out = {}
        for seat in self.hidden:
            if not self.calls[seat]:
                continue
            hits = []
            tries = 0
            while len(hits) < 60 and tries < 2500 and time.time() < self.deadline:
                tries += 1
                cards = self.rng.sample(self.unknown, 13)
                if self._fits(seat, cards):
                    hits.append(cards)
            if len(hits) >= 12:
                hcps = sorted(sum(_HCP[c % 13] for c in h) for h in hits)
                lens = [[sum(1 for c in h if c // 13 == sv) for h in hits]
                        for sv in range(4)]

                class _L:
                    pass
                lim = _L()
                lim.hcp_min, lim.hcp_max = hcps[0], hcps[-1]
                lim.suit_len = {sv: (min(lens[sv]), max(lens[sv]))
                                for sv in range(4)}
                out[seat] = lim
            elif seat in written:
                out[seat] = written[seat]
        return out

    def _soft_limits(self):
        try:
            from .auction_inference import infer_constraints
            board = BoardState(dealer=self.dealer, vulnerability=self.vul,
                               auction=list(self.auction))
            cons = infer_constraints(board, self.system)
            return {s: cons[s] for s in self.hidden}
        except Exception:
            return {}

    def _soft(self, seat: Seat, cards: List[int]) -> float:
        c = self.limits.get(seat)
        if c is None:
            return 0.0
        hcp = sum(_HCP[x % 13] for x in cards)
        v = max(0, c.hcp_min - hcp) + max(0, hcp - c.hcp_max)
        if c.suit_len:
            lens = [0, 0, 0, 0]
            for x in cards:
                lens[x // 13] += 1
            for sv, (lo, hi) in c.suit_len.items():
                v += max(0, lo - lens[sv]) + max(0, lens[sv] - hi)
        return float(v)

    def _mismatch(self, seat: Seat, cards: List[int]) -> int:
        key = (seat, tuple(sorted(cards)))
        got = self.cache.get(key)
        if got is not None:
            return got
        nb = self.nb
        e = None
        bad = 0
        opp_q = self.opp_model and seat not in (self.me, self.me.partner())
        for idx, actual in self.calls[seat]:
            if opp_q:
                q = _refprog_bad(self.dealer, self.auction, idx, seat, actual, cards)
                if q is not None:
                    bad += q
                    continue
            if e is None:
                e = nb.evaluate_hand(_hand_of(cards))
            st = nb.parse_auction(seat, self.dealer, self.auction[:idx],
                                  vulnerability=self.vul)
            try:
                b = nb.decide_bid(st, e, _side_sys(seat, self.system))
            except Exception:
                bad += 1
                continue
            if _key(b) != _key(actual):
                bad += 1
        self.cache[key] = bad
        return bad

    def _fits(self, seat: Seat, cards: List[int]) -> bool:
        key = (seat, tuple(sorted(cards)))
        got = self.cache.get(key)
        if got is not None:
            return got == 0
        if key in self._nofit:
            return False
        nb = self.nb
        e = None
        opp_q = self.opp_model and seat not in (self.me, self.me.partner())
        for idx, actual in self.calls[seat]:
            if opp_q:
                q = _refprog_bad(self.dealer, self.auction, idx, seat, actual, cards)
                if q is not None:
                    if q:
                        self._nofit.add(key)
                        return False
                    continue
            if e is None:
                e = nb.evaluate_hand(_hand_of(cards))
            st = nb.parse_auction(seat, self.dealer, self.auction[:idx],
                                  vulnerability=self.vul)
            try:
                b = nb.decide_bid(st, e, _side_sys(seat, self.system))
            except Exception:
                self._nofit.add(key)
                return False
            if _key(b) != _key(actual):
                self._nofit.add(key)
                return False
        self.cache[key] = 0
        return True

    def _weight_mism(self, seat: Seat, m: int) -> float:
        return (3.0 if seat == self.me.partner() else 1.0) * m

    def _cost(self, hands: Dict[Seat, List[int]]) -> Tuple[float, float]:
        exact = sum(self._weight_mism(s, self._mismatch(s, hands[s]))
                    for s in self.hidden)
        soft = sum(self._soft(s, hands[s]) for s in self.hidden)
        return exact, soft

    def _deal(self) -> Dict[Seat, List[int]]:
        cards = list(self.unknown)
        self.rng.shuffle(cards)
        return {s: cards[13 * i:13 * (i + 1)] for i, s in enumerate(self.hidden)}

    def _swap(self, hands):
        a, b = self.rng.sample(self.hidden, 2)
        i, j = self.rng.randrange(13), self.rng.randrange(13)
        hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
        return a, b, i, j

    def _seat_cost(self, seat: Seat, cards: List[int]) -> Tuple[float, float]:
        return (self._weight_mism(seat, self._mismatch(seat, cards)),
                self._soft(seat, cards))

    def _find_start(self) -> Optional[Tuple[Dict[Seat, List[int]], float]]:
        best = None
        for restart in range(6):
            sw = (0.5, 0.5, 0.25, 0.0, 0.0, 0.0)[restart]
            hands = self._deal()
            cost = {x: self._seat_cost(x, hands[x]) for x in self.hidden}
            exact = sum(c[0] for c in cost.values())
            soft = sum(c[1] for c in cost.values())
            temp = 1.0
            best_here, since = exact, 0
            for _step in range(1500):
                if exact == 0 and (soft <= 2 or sw == 0):
                    break
                if time.time() > self.deadline:
                    break
                if self.stall:
                    if exact < best_here:
                        best_here, since = exact, 0
                    else:
                        since += 1
                        if since > self.stall:
                            break
                a, b, i, j = self._swap(hands)
                ca, cb = self._seat_cost(a, hands[a]), self._seat_cost(b, hands[b])
                e2 = exact - cost[a][0] - cost[b][0] + ca[0] + cb[0]
                s2 = soft - cost[a][1] - cost[b][1] + ca[1] + cb[1]
                old = exact * 4 + soft * sw
                new = e2 * 4 + s2 * sw
                if new <= old or self.rng.random() < math.exp((old - new) / temp):
                    exact, soft = e2, s2
                    cost[a], cost[b] = ca, cb
                else:
                    hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
                temp = max(0.05, temp * 0.995)
            if best is None or exact < best[1]:
                best = ({x: list(h) for x, h in hands.items()}, exact)
            if exact == 0 or time.time() > self.deadline:
                break
            if self.stall and restart >= 3:
                break
        return best

    def sample(self, n: int) -> List[Dict[Seat, List[int]]]:
        start = self._find_start()
        if start is None:
            return []
        hands, level = start
        self.level = level
        exact_of = {x: self._seat_cost(x, hands[x])[0] for x in self.hidden}
        exact = sum(exact_of.values())
        out = []
        thin = 10
        steps = 0
        while len(out) < n and time.time() < self.deadline:
            a, b, i, j = self._swap(hands)
            ea = self._weight_mism(a, self._mismatch(a, hands[a]))
            eb = self._weight_mism(b, self._mismatch(b, hands[b]))
            e2 = exact - exact_of[a] - exact_of[b] + ea + eb
            if e2 > level:
                hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
            else:
                exact, exact_of[a], exact_of[b] = e2, ea, eb
            steps += 1
            if steps % thin == 0:
                out.append({x: list(h) for x, h in hands.items()})
        return out

LEARNED_BID = os.environ.get("BIQ_LEARNED_BID", "off").strip().lower()
LEARNED_BID_POOL = int(os.environ.get("BIQ_LEARNED_BID_POOL", "8"))
LEARNED_BID_ALPHA = float(os.environ.get("BIQ_LEARNED_BID_ALPHA", "1.0"))
LEARNED_BID_BURN = 500
LEARNED_BID_THIN = 10
LEARNED_BID_LAST: Dict[str, object] = {}


def _learned_bid_view(state, hand: Hand, system):
    try:
        from . import learned_infer as li
        if not li.available():
            return None
        types = li.seat_types()
        me = state.seat
        my = [_code(c) for c in hand.cards]
        systems = []
        for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
            so = _side_sys(s, system)
            systems.append(getattr(so, "name", None) or "unknown")
        vul = state.vulnerability
        vns = vul in (Vulnerability.NS, Vulnerability.BOTH)
        vew = vul in (Vulnerability.EW, Vulnerability.BOTH)
        pred = li.predict([b for _s, b in state.bids], state.dealer.value, me.value, vns, vew, my,
                          types=types, systems=systems, done=False)
        if pred is None:
            return None
        tabs = li.logratio_tables(pred, li.prior_tables(my))
        free = {r: tabs[r] for r in (1, 2, 3) if types[(me.value + r) % 4] != "biq"}
        return (free, types) if free else None
    except Exception:
        return None


def _seat_lr(tab, cards: List[int]) -> float:
    L, H = tab
    lens = [0, 0, 0, 0]
    hcp = 0
    for c in cards:
        lens[c // 13] += 1
        hcp += _HCP[c % 13]
    return float(L[0, lens[0]] + L[1, lens[1]] + L[2, lens[2]] + L[3, lens[3]] + H[hcp])


def _layouts(state, hand: Hand, system, rng: random.Random, deadline: float,
             n: int) -> Tuple[List[Dict[Seat, List[int]]], "_Sampler"]:
    sampler = _Sampler(state, hand, system, rng, deadline)
    LEARNED_BID_LAST.clear()
    view = _learned_bid_view(state, hand, system) if LEARNED_BID in ("weight", "sample") else None
    if view is None:
        LEARNED_BID_LAST["mode"] = "off"
        return sampler.sample(n), sampler
    tabs, _types = view
    me = state.seat
    rel = {s: (s.value - me.value) % 4 for s in sampler.hidden}
    free = [s for s in sampler.hidden if rel[s] in tabs]
    alpha = LEARNED_BID_ALPHA
    LEARNED_BID_LAST["mode"] = LEARNED_BID
    LEARNED_BID_LAST["free"] = len(free)
    if LEARNED_BID == "weight":
        raw = sampler.sample(n * max(1, LEARNED_BID_POOL))
        if len(raw) <= n:
            LEARNED_BID_LAST.update(pool=len(raw), ess=float(len(raw)))
            return raw, sampler
        lw = [alpha * sum(_seat_lr(tabs[rel[s]], lay[s]) for s in free) for lay in raw]
        top = max(lw)
        w = [math.exp(x - top) for x in lw]
        tw = sum(w)
        ess = tw * tw / sum(x * x for x in w)
        LEARNED_BID_LAST.update(pool=len(raw), ess=ess)
        sampler.ess = ess
        step = tw / n
        u = rng.random() * step
        out, acc, i = [], w[0], 0
        for j in range(n):
            t = u + j * step
            while acc < t and i < len(w) - 1:
                i += 1
                acc += w[i]
            out.append({s: list(h) for s, h in raw[i].items()})
        rng.shuffle(out)
        return out, sampler
    start = sampler._find_start()
    if start is None:
        return [], sampler
    hands, level = start
    sampler.level = level
    hidden = sampler.hidden
    hard = [s for s in hidden if s not in free]
    cap = {s: sampler._mismatch(s, hands[s]) for s in hard}
    lr = {s: alpha * _seat_lr(tabs[rel[s]], hands[s]) for s in free}
    out: List[Dict[Seat, List[int]]] = []
    steps, acc_n = 0, 0
    total = LEARNED_BID_BURN + n * LEARNED_BID_THIN
    while steps < total and time.time() < deadline:
        a, b, i, j = sampler._swap(hands)
        ok = True
        for s in (a, b):
            if s in cap and sampler._mismatch(s, hands[s]) > cap[s]:
                ok = False
                break
        if ok:
            na = alpha * _seat_lr(tabs[rel[a]], hands[a]) if a in lr else 0.0
            nb_ = alpha * _seat_lr(tabs[rel[b]], hands[b]) if b in lr else 0.0
            d = na + nb_ - lr.get(a, 0.0) - lr.get(b, 0.0)
            if d >= 0 or rng.random() < math.exp(d):
                if a in lr:
                    lr[a] = na
                if b in lr:
                    lr[b] = nb_
                acc_n += 1
            else:
                ok = False
        if not ok:
            hands[a][i], hands[b][j] = hands[b][j], hands[a][i]
        steps += 1
        if steps > LEARNED_BID_BURN and (steps - LEARNED_BID_BURN) % LEARNED_BID_THIN == 0:
            out.append({s: list(h) for s, h in hands.items()})
    LEARNED_BID_LAST.update(steps=steps, accept=acc_n / max(1, steps), hard=len(hard))
    return out, sampler

def _legal(nb, b: Bid, state) -> bool:
    try:
        return nb._is_legal_bid(b, state)
    except Exception:
        return False

def _penx_letters(v: str) -> str:
    v = (v or "").strip().lower()
    return "" if v in ("", "0") else ("hfunrckst" if v == "1" else v)


_PX = os.environ.get("BIQ_SIM_PENX", "0")
PENX = _penx_letters(_PX)
PENX_HCP = int(os.environ.get("BIQ_SIM_PENX_HCP", "6"))
PENX_DT = float(os.environ.get("BIQ_SIM_PENX_DT", "2.0"))
try:
    PENX_BAR = tuple(float(x) for x in os.environ.get("BIQ_SIM_PENX_BAR", "4,4").split(","))[:2]
except ValueError:
    PENX_BAR = (4.0, 4.0)
PENX_ESC = float(os.environ.get("BIQ_SIM_PENX_ESC", "0.5"))
PENX_STATS = {"offered": 0, "chosen": 0}
PENX_TRACE = None


def _strong_artificial(state, system) -> set:
    out = set()
    bids = [(k, s, b) for k, (s, b) in enumerate(state.bids) if not (b.is_pass or b.is_double or b.is_redouble)]
    if not bids:
        return out
    k0, s0, b0 = bids[0]
    if s0 in (state.seat, state.seat.partner()):
        return out
    strong = getattr(_side_sys(s0, system), "strong_open_call", "2C") if system is not None else "2C"
    if _key(b0) != strong:
        return out
    out.add(k0)
    resp = [(k, b) for k, s, b in bids[1:] if s == s0.partner()]
    if resp and resp[0][1].level == b0.level and resp[0][1].suit == Suit.DIAMONDS:
        out.add(resp[0][0])
    return out


def _penx_cat(state, system=None) -> str:
    ours = (state.seat, state.seat.partner())
    art = _strong_artificial(state, system)
    bids = [(k, s, b) for k, (s, b) in enumerate(state.bids)
            if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None]
    if not bids:
        return "ok"
    lk, ls, last = bids[-1]
    first = {}
    for k, s, b in bids:
        if b.suit != Suit.NOTRUMP and b.suit not in first and k not in art:
            first[b.suit] = s
    if last.suit != Suit.NOTRUMP and first.get(last.suit) in ours:
        return "cue"
    if last.level == 4 and last.suit == Suit.NOTRUMP:
        return "ask"
    pseat = ls.partner()
    side = [(k, s, b) for k, s, b in bids if s not in ours and k < lk]
    if side and side[-1][1] == pseat:
        lp = side[-1][2]
        if lp.suit == Suit.NOTRUMP and lp.level in (4, 5):
            return "ask"
        if (lp.level == 4 and lp.suit == Suit.CLUBS and last.suit != Suit.CLUBS
                and any(b.suit == Suit.NOTRUMP for k, s, b in side if s == ls)):
            return "ask"
    if last.suit != Suit.NOTRUMP:
        nat = [(s, b) for k, s, b in side if k not in art]
        escaped = bool(side) and any(s in ours and b.is_double for s, b in state.bids[side[-1][0] + 1:lk])
        if not escaped and not any(b.suit == last.suit for s, b in nat):
            agreed = {b.suit for s, b in nat if s == pseat and b.suit != Suit.NOTRUMP} & \
                     {b.suit for s, b in nat if s == ls and b.suit != Suit.NOTRUMP}
            rank = last.level * 5 + _ORDER.index(last.suit)
            if any(rank < 6 * 5 + _ORDER.index(t) for t in agreed):
                return "ctrl"
    return "ok"


def _penx_dt(state, hand: Hand) -> float:
    last = state.last_non_pass
    st = last[1].suit if last is not None and last[1].suit is not None else None
    dt = 0.0
    for s in _SUITS:
        rk = [c.rank for c in hand.cards if c.suit == s]
        n = len(rk)
        if s == st:
            hon = sum(r in (Rank.ACE, Rank.KING, Rank.QUEEN) for r in rk)
            dt += ((Rank.ACE in rk) + (Rank.KING in rk and n >= 2) + (Rank.QUEEN in rk and n >= 3)
                   + (0.5 if n >= 4 and hon == 0 else 0.0) + 0.5 * max(0, n - 4))
        else:
            dt += (Rank.ACE in rk) + 0.5 * (Rank.KING in rk and n >= 2)
    return dt


def _penx_hand_ok(state, hand: Hand, e=None) -> bool:
    if "t" in PENX and _penx_dt(state, hand) < PENX_DT:
        return False
    return True


def _penx_spot(state, system=None) -> bool:
    last = None
    dbl = False
    ours = (state.seat, state.seat.partner())
    we_bid = False
    for s, b in state.bids:
        if b.is_pass:
            continue
        if b.is_double or b.is_redouble:
            dbl = True
            continue
        last, dbl = (s, b), False
        we_bid = we_bid or s in ours
    if last is None or dbl or last[0] in ours:
        return False
    b = last[1]
    if b.suit is None or not (b.level >= 4 or (b.level == 3 and b.suit == Suit.NOTRUMP)):
        return False
    if "r" in PENX and (not we_bid or (b.level == 3 and b.suit == Suit.NOTRUMP)):
        return False
    if "c" in PENX or "k" in PENX:
        cat = _penx_cat(state, system)
        if ("c" in PENX and cat == "cue") or ("k" in PENX and cat in ("ask", "ctrl")):
            return False
    return True


def maybe_penx(state, hand: Hand, system, rule_bid: Bid, budget: Optional[float] = None) -> Optional[Bid]:
    if "n" not in PENX or not rule_bid.is_pass or not _penx_spot(state, system):
        return None
    from . import native_bidder as nb
    e = nb.evaluate_hand(hand)
    if e.hcp < PENX_HCP or not _penx_hand_ok(state, hand):
        return None
    x = nb.double(why="Simulation candidate: double")
    if not _legal(nb, x, state):
        return None
    PENX_STATS["offered"] += 1
    out = _decide(state, hand, system, rule_bid, BUDGET if budget is None else budget, cands=[rule_bid, x])
    if out.is_double:
        PENX_STATS["chosen"] += 1
        return out
    return None

SIM_SAVE = int(os.environ.get("BIQ_SIM_SAVE", "0") or 0)


def _their_game_stands(state) -> bool:
    ours = (state.seat, state.seat.partner())
    last = None
    for s, b in state.bids:
        if not b.is_pass:
            last = (s, b)
    if last is None or last[0] in ours or last[1].is_double or last[1].is_redouble or last[1].suit is None:
        return False
    b = last[1]
    return (b.level >= 6 or (b.suit == Suit.NOTRUMP and b.level >= 3)
            or (b.suit in (Suit.HEARTS, Suit.SPADES) and b.level >= 4)
            or (b.suit in (Suit.CLUBS, Suit.DIAMONDS) and b.level >= 5))


def _freely_bid_game(state) -> bool:
    ours = (state.seat, state.seat.partner())
    last_bid = None
    our_max = 0
    for s, b in state.bids:
        if b.is_pass or b.is_double or b.is_redouble or b.suit is None:
            continue
        last_bid = (s, b)
        if s in ours:
            our_max = max(our_max, b.level)
    if last_bid is None or last_bid[0] in ours:
        return False
    b = last_bid[1]
    game = (b.level >= 6
            or (b.suit == Suit.NOTRUMP and b.level >= 3)
            or (b.suit in (Suit.HEARTS, Suit.SPADES) and b.level >= 4)
            or (b.suit in (Suit.CLUBS, Suit.DIAMONDS) and b.level >= 5))
    return game and our_max <= 2


def candidates(state, hand: Hand, system, rule_bid: Bid) -> List[Bid]:
    from . import native_bidder as nb
    e = nb.evaluate_hand(hand)
    out: List[Bid] = [rule_bid]
    seen = {_key(rule_bid)}
    try:
        pmin = nb._partner_floor_hcp(state, system) if SIM_PM else nb._partner_min_hcp(state)
    except Exception:
        pmin = 0
    try:
        plens = nb._partner_suit_lengths(state, system)
    except Exception:
        plens = {}

    pmean = [None]
    penx = bool(PENX) and _penx_spot(state, system)
    penx_no_x = penx and not _penx_hand_ok(state, hand)

    def _game_on_mean(b: Bid, fit) -> bool:
        if not SIM_GAME:
            return False
        lv, su = b.level, b.suit
        is_game = ((su == Suit.NOTRUMP and lv == 3) or (su in (Suit.HEARTS, Suit.SPADES) and lv == 4)
                   or (su in (Suit.CLUBS, Suit.DIAMONDS) and lv == 5))
        if not is_game:
            return False
        if pmean[0] is None:
            pmean[0] = _partner_mean(state, system)
        need = SIM_GAME_MIN + (1 if su == Suit.NOTRUMP else 3 if su in (Suit.CLUBS, Suit.DIAMONDS) else 0)
        ok = e.hcp + pmean[0] >= need
        if ok:
            GAME_STATS["offered"] += 1
        return ok

    def justified(b: Bid) -> bool:
        if b.is_pass:
            return True
        if b.level == 6 and not (b.is_double or b.is_redouble):
            return e.hcp + _partner_mean(state, system) >= SIM_SLAM_MIN
        if b.is_double:
            if penx and "h" in PENX and e.hcp >= PENX_HCP:
                return True
            return e.hcp >= 10 or (e.hcp >= 8 and pmin >= 10)
        if b.suit == Suit.NOTRUMP:
            if e.hcp + pmin >= (23 if b.level >= 3 else 19):
                return True
            return _game_on_mean(b, None)
        n = e.suit_lengths.get(b.suit, 0)
        fit = n + plens.get(b.suit, 0)
        if b.level <= 2:
            return n >= 5 or fit >= 8
        if (fit >= b.level + 6 or n >= b.level + 3
                or (fit >= 8 and e.hcp + pmin >= 20 + 2 * (b.level - 3))):
            return True
        return fit >= 8 and _game_on_mean(b, fit)

    op = state.opening_bid
    preempted = (op is not None and state.opener_seat == state.seat
                 and op.suit not in (None, Suit.NOTRUMP)
                 and (op.level == 3 or (op.level == 2 and op.suit != Suit.CLUBS))
                 and all(b.is_pass for b in state.partner_bids))

    def add(b: Bid, force: bool = False):
        k = _key(b)
        if k in seen or not _legal(nb, b, state):
            return
        if preempted and not b.is_pass:
            return
        if not (b.is_pass or b.is_double) and b.level > (6 if SIM_SLAM else 5):
            return
        if not force and not justified(b):
            return
        seen.add(k)
        out.append(b)

    rwhy = (rule_bid.explanation or "").lower()
    keep_action = (KEEP_ACTION and not rule_bid.is_pass
                   and ("advance takeout" in rwhy
                        or ("overcall" in rwhy and "raise" not in rwhy
                            and "rebid" not in rwhy)))
    if not keep_action:
        add(nb.passb(why="Simulation candidate: pass"))
    last = state.last_non_pass
    rule_is_bid = not (rule_bid.is_pass or rule_bid.is_double
                       or rule_bid.is_redouble)
    if (last is not None and last[0] not in (state.seat, state.seat.partner())
            and not rule_is_bid
            and not last[1].is_double and not last[1].is_redouble
            and ((penx and "f" in PENX) or not _freely_bid_game(state))
            and not penx_no_x):
        add(nb.double(why="Simulation candidate: double"))
    opp_suits = set(state.suit_bid_by_opps)
    try:
        plens = nb._partner_suit_lengths(state, system)
    except Exception:
        plens = {}
    suits = []
    for s in _SUITS:
        mine = e.suit_lengths.get(s, 0)
        if s in opp_suits and s not in state.suit_bid_by_partner \
                and s not in state.suit_bid_by_me:
            continue
        if plens.get(s, 0) + mine >= 8 or mine >= 6 \
                or (s in state.suit_bid_by_me and mine >= 5):
            suits.append(s)
    for s in suits:
        lvl = nb._cheapest_level_over_auction(state, s)
        game = 4 if s in (Suit.HEARTS, Suit.SPADES) else 5
        if lvl <= 5:
            add(nb.bid(lvl, s, why=f"Simulation candidate: {lvl}{s.to_char()}"))
        if lvl < game <= 5:
            add(nb.bid(game, s, why=f"Simulation candidate: {game}{s.to_char()}"))
    if SIM_SAVE and _their_game_stands(state):
        for s in suits:
            mine = e.suit_lengths.get(s, 0)
            if mine + plens.get(s, 0) < SIM_SAVE:
                continue
            lvl = nb._cheapest_level_over_auction(state, s)
            game = 4 if s in (Suit.HEARTS, Suit.SPADES) else 5
            for lv in sorted({lvl, max(lvl, game)}):
                if 4 <= lv <= 5:
                    add(nb.bid(lv, s, why=f"Simulation candidate: {lv}{s.to_char()} (save)"), force=True)
    add(nb.bid(3, Suit.NOTRUMP, why="Simulation candidate: 3NT"))
    base = out[:8]
    for b in slam_candidates(state, hand, system):
        k = len(out)
        add(b)
        if len(out) > k:
            base.append(out[-1])
            SLAM_STATS["offered"] += 1
    return base


def _partner_mean(state, system) -> float:
    try:
        from . import partner_model
        pv = partner_model.partner_range(state, system)
        if pv is not None:
            return float(pv["hcp_mean"])
    except Exception:
        pass
    try:
        from . import native_bidder as nb
        return float(nb._partner_floor_hcp(state, system)) + 2.0
    except Exception:
        return 0.0


def _partner_lengths(state, system) -> Dict[Suit, int]:
    from . import native_bidder as nb
    try:
        out = dict(nb._partner_suit_lengths(state, system))
    except Exception:
        out = {}
    try:
        from . import partner_model
        pv = partner_model.partner_range(state, system)
        if pv is not None:
            for i, s in enumerate(_SUITS):
                out[s] = max(out.get(s, 0), int(pv["len"][i][1]))
    except Exception:
        pass
    return out


def slam_candidates(state, hand: Hand, system) -> List[Bid]:
    if not _slam_on(system) or state.opener_seat is None or (state.last_level or 0) >= 6:
        return []
    from . import native_bidder as nb
    ours = (state.seat, state.seat.partner())
    if not any(s in ours and not (b.is_pass or b.is_double or b.is_redouble) for s, b in state.bids):
        return []
    try:
        if nb._slam_already_explored(state):
            return []
    except Exception:
        return []
    e = nb.evaluate_hand(hand)
    pm = _partner_mean(state, system)
    if e.hcp + pm < SIM_SLAM_MIN:
        return []
    plens = _partner_lengths(state, system)
    theirs = set(state.suit_bid_by_opps)
    out: List[Bid] = []
    for s in _SUITS:
        mine = e.suit_lengths.get(s, 0)
        if s in theirs and s not in state.suit_bid_by_partner and s not in state.suit_bid_by_me:
            continue
        if mine + plens.get(s, 0) >= 8 or mine >= 7:
            out.append(nb.bid(6, s, why=f"Simulation candidate: 6{s.to_char()}"))
    if e.hcp + pm >= SIM_SLAM_MIN + 2:
        out.append(nb.bid(6, Suit.NOTRUMP, why="Simulation candidate: 6NT"))
    if SIM_SLAM_ASK and any(b.suit not in (None, Suit.NOTRUMP) for b in out):
        out.insert(0, nb.bid(4, Suit.NOTRUMP, why="Simulation candidate: 4NT (ask for keycards)"))
    return [b for b in out if _legal(nb, b, state)]


def maybe_slam(state, hand: Hand, system, rule_bid: Bid, budget: Optional[float] = None) -> Bid:
    if not (ENABLED and _slam_on(system)) or hand is None or len(hand.cards) != 13:
        return rule_bid
    try:
        if rule_bid.suit == Suit.NOTRUMP and (rule_bid.level or 0) in (4, 5):
            return rule_bid
        if not (rule_bid.is_pass or rule_bid.is_double or rule_bid.is_redouble) and rule_bid.level >= 6:
            return rule_bid
        sc = [b for b in slam_candidates(state, hand, system) if _key(b) != _key(rule_bid)]
        if not sc:
            return rule_bid
        SLAM_STATS["checked"] += 1
        out = _decide(state, hand, system, rule_bid, BUDGET if budget is None else budget,
                      cands=[rule_bid] + sc)
        if _key(out) != _key(rule_bid):
            SLAM_STATS["chosen"] += 1
        return out
    except Exception:
        return rule_bid

SIM_GAME = os.environ.get("BIQ_SIM_GAME", "0") == "1"
SIM_GAME_MIN = float(os.environ.get("BIQ_SIM_GAME_MIN", "22"))
GAME_STATS = {"offered": 0, "checked": 0, "chosen": 0}

def _side_sys(seat: Seat, system):
    from . import side_systems
    return side_systems.for_seat(seat, system)


def _rollout(nb, state, system, hands: Dict[Seat, Hand], evals, first: Bid):
    auction = [b for _s, b in state.bids] + [first]
    seat = state.seat.next()
    for _ in range(24):
        if _over(auction):
            break
        st = nb.parse_auction(seat, state.dealer, list(auction),
                              vulnerability=state.vulnerability)
        try:
            b = nb.decide_bid(st, evals[seat], _side_sys(seat, system))
            b = nb._legalize_bid(b, st)
        except Exception:
            b = nb.passb()
        auction.append(b)
        seat = seat.next()
    return final_contract(auction, state.dealer)

def _seed(state, hand: Hand) -> int:
    key = ",".join(sorted(f"{int(c.suit)}{int(c.rank):02d}" for c in hand.cards))
    key += "|" + " ".join(_key(b) for _s, b in state.bids) + f"|{state.seat.value}"
    return int(hashlib.sha1(key.encode()).hexdigest()[:12], 16)


def maybe_override(state, hand: Hand, system, rule_bid: Bid,
                   budget: Optional[float] = None) -> Bid:
    if not ENABLED or hand is None or not hand.cards or len(hand.cards) != 13:
        return rule_bid
    try:
        if not should_simulate(state, rule_bid, system):
            px = maybe_penx(state, hand, system, rule_bid, budget) if PENX else None
            if px is not None:
                return px
            return maybe_slam(state, hand, system, rule_bid, budget)
        return _decide(state, hand, system, rule_bid,
                       BUDGET if budget is None else budget)
    except Exception:
        return rule_bid


def _decide(state, hand: Hand, system, rule_bid: Bid, budget: float,
            cands: Optional[List[Bid]] = None) -> Bid:
    from . import native_bidder as nb
    from .dds import DDSolver
    t0 = time.time()
    rng = random.Random(_seed(state, hand))
    if cands is None:
        cands = candidates(state, hand, system, rule_bid)
    if len(cands) < 2:
        return rule_bid
    layouts, sampler = _layouts(state, hand, system, rng, t0 + budget * 3, N_SAMPLES)
    if len(layouts) < MIN_SAMPLES:
        return rule_bid
    unexplained = getattr(sampler, "level", 0) > 0
    if unexplained:
        keep_x = "u" in PENX and _penx_spot(state, system)
        keep = [0] + [k for k in range(1, len(cands)) if keep_x or not cands[k].is_double]
        cands = [cands[k] for k in keep]
        if len(cands) < 2:
            return rule_bid
    my_cards = [_code(c) for c in hand.cards]
    results = []
    for lay in layouts:
        hands = {s: _hand_of(lay[s]) for s in lay}
        hands[state.seat] = hand
        evals = {s: nb.evaluate_hand(h) for s, h in hands.items()}
        results.append([_rollout(nb, state, system, hands, evals, c) for c in cands])
        if time.time() > t0 + budget * 3:
            break
    if len(results) < MIN_SAMPLES:
        return rule_bid
    layouts = layouts[:len(results)]
    pbns = []
    for lay in layouts:
        full = dict(lay)
        full[state.seat] = my_cards
        pbns.append(_pbn(full))
    tables = DDSolver().solve_dd_tables(pbns)
    ours_ns = state.seat.is_ns()
    gains = [0.0] * len(cands)
    wins = [0] * len(cands)
    per = [[] for _ in cands]
    for row, tab in zip(results, tables):
        scores = []
        for c in row:
            ns = robust_result(c, tab, state.vulnerability,
                               competent_ns=not ours_ns, risk=DBL_RISK)
            scores.append(ns if ours_ns else -ns)
        base = scores[0]
        for k, sc in enumerate(scores):
            g = _imp(sc - base)
            gains[k] += g
            per[k].append(g)
            wins[k] += 1 if g > 0 else 0
    n = len(results)
    avg = [g / n for g in gains]
    kx = [k for k in range(1, len(cands)) if cands[k].is_double]
    if kx and PENX and _penx_spot(state, system) and ("s" in PENX or PENX_TRACE is not None):
        sx = _penx_scores(results, tables, state, cands)
        if PENX_TRACE is not None:
            PENX_TRACE.append({"cands": [_key(c) for c in cands], "unexplained": bool(unexplained),
                               "ess": getattr(sampler, "ess", None), "scores": sx})
        if "s" in PENX:
            return _penx_two_stage(state, rule_bid, cands, per, avg, n, unexplained, sampler, sx, kx[0])
    best = max(range(len(cands)), key=lambda k: avg[k])
    margin, tmin = MARGIN, T_MIN
    if cands[best].is_double:
        margin, tmin = max(margin, 2.0), max(tmin, 3.0)
    if unexplained:
        margin, tmin = max(margin, 2 * MARGIN), max(tmin, 3.0)
    if best == 0 or avg[best] < margin:
        return rule_bid
    xs = per[best]
    var = sum((x - avg[best]) ** 2 for x in xs) / max(1, n - 1)
    se = math.sqrt(var / n) if n > 1 else float("inf")
    ess = getattr(sampler, "ess", None)
    if ess is not None and 0 < ess < n:
        se *= math.sqrt(n / ess)
    if se > 0 and avg[best] / se < tmin:
        return rule_bid
    chosen = cands[best]
    out = Bid(level=chosen.level, suit=chosen.suit, is_pass=chosen.is_pass,
              is_double=chosen.is_double, is_redouble=chosen.is_redouble,
              explanation=(f"Simulation: {_key(chosen)} gains {avg[best]:+.1f} "
                           f"IMP over the rules' {_key(rule_bid)} on {n} "
                           f"hands consistent with the auction (rules: "
                           f"{rule_bid.explanation or 'no reason given'})"))
    return out


def _penx_scores(results, tables, state, cands) -> Dict[str, List[List[float]]]:
    ours_ns = state.seat.is_ns()
    out = {}
    for name, down, risk in (("std", None, DBL_RISK), ("down", True, DBL_RISK),
                             ("esc", None, "esc"), ("escd", True, "esc")):
        rows = []
        for row, tab in zip(results, tables):
            sc = []
            for c in row:
                ns = robust_result(c, tab, state.vulnerability, competent_ns=not ours_ns, risk=risk, down=down)
                sc.append(round(ns if ours_ns else -ns, 2))
            rows.append(sc)
        out[name] = rows
    return out


def _penx_gain(sx, a: int, b: int, scorer: str, p_esc: float) -> List[float]:
    base = sx[scorer]
    out = [float(_imp(r[a] - r[b])) for r in base]
    if p_esc > 0:
        esc = sx["escd" if scorer == "down" else "esc"]
        out = [(1 - p_esc) * x + p_esc * _imp(r[a] - r[b]) for x, r in zip(out, esc)]
    return out


def _penx_two_stage(state, rule_bid, cands, per, avg, n, unexplained, sampler, sx, ix) -> Bid:
    ess = getattr(sampler, "ess", None)

    def _se(xs, m):
        if len(xs) < 2:
            return float("inf")
        v = sum((x - m) ** 2 for x in xs) / (len(xs) - 1)
        se = math.sqrt(v / len(xs))
        if ess is not None and 0 < ess < len(xs):
            se *= math.sqrt(len(xs) / ess)
        return se
    rest = [k for k in range(len(cands)) if k != ix]
    best = max(rest, key=lambda k: avg[k])
    margin, tmin = MARGIN, T_MIN
    if unexplained:
        margin, tmin = max(margin, 2 * MARGIN), max(tmin, 3.0)
    c0 = 0
    if best != 0 and avg[best] >= margin:
        se = _se(per[best], avg[best])
        if se > 0 and avg[best] / se >= tmin:
            c0 = best
    g = _penx_gain(sx, ix, c0, "down" if "d" in PENX else "std", PENX_ESC if "e" in PENX else 0.0)
    m = sum(g) / len(g)
    se = _se(g, m)
    pm, pt = PENX_BAR
    if m >= pm and (se == 0 or m / se >= pt):
        PENX_STATS["chosen"] += 1
        x = cands[ix]
        return Bid(level=x.level, suit=x.suit, is_pass=False, is_double=True, is_redouble=False,
                   explanation=(f"Simulation: X gains {m:+.1f} IMP (SE {se:.1f}) over {_key(cands[c0])} on "
                                f"{n} hands consistent with the auction (penalty double of their game; rules: "
                                f"{rule_bid.explanation or 'no reason given'})"))
    if c0 == 0:
        return rule_bid
    chosen = cands[c0]
    return Bid(level=chosen.level, suit=chosen.suit, is_pass=chosen.is_pass,
               is_double=chosen.is_double, is_redouble=chosen.is_redouble,
               explanation=(f"Simulation: {_key(chosen)} gains {avg[c0]:+.1f} "
                            f"IMP over the rules' {_key(rule_bid)} on {n} "
                            f"hands consistent with the auction (rules: "
                            f"{rule_bid.explanation or 'no reason given'})"))


def compare_calls(state, hand: Hand, system, calls: List[Bid], n_samples: Optional[int] = None,
                  budget: float = 60.0) -> Optional[dict]:
    from . import native_bidder as nb
    from .dds import DDSolver
    t0 = time.time()
    rng = random.Random(_seed(state, hand))
    layouts, _sampler = _layouts(state, hand, system, rng, t0 + budget, n_samples or N_SAMPLES)
    if len(layouts) < MIN_SAMPLES:
        return None
    my_cards = [_code(c) for c in hand.cards]
    results = []
    for lay in layouts:
        hands = {s_: _hand_of(lay[s_]) for s_ in lay}
        hands[state.seat] = hand
        evals = {s_: nb.evaluate_hand(h) for s_, h in hands.items()}
        results.append([_rollout(nb, state, system, hands, evals, c) for c in calls])
        if time.time() > t0 + budget:
            break
    if len(results) < MIN_SAMPLES:
        return None
    layouts = layouts[:len(results)]
    pbns = []
    for lay in layouts:
        full = dict(lay)
        full[state.seat] = my_cards
        pbns.append(_pbn(full))
    tables = DDSolver().solve_dd_tables(pbns)
    ours_ns = state.seat.is_ns()
    per = [[] for _ in calls]
    seen = [dict() for _ in calls]
    for row, tab in zip(results, tables):
        scores = []
        for k, c in enumerate(row):
            ns = robust_result(c, tab, state.vulnerability, competent_ns=not ours_ns, risk=DBL_RISK)
            scores.append(ns if ours_ns else -ns)
            if c is None:
                txt, made = "passed out", True
            else:
                lvl, suit, decl, dbl = c
                strain = "NT" if suit == Suit.NOTRUMP else suit.to_char()
                txt = f"{lvl}{strain}{'X' * dbl} by {decl.to_char()}"
                made = tab[decl.to_char()][strain] >= lvl + 6
            e = seen[k].setdefault(txt, [0, 0])
            e[0] += 1
            e[1] += made
        for k, sc in enumerate(scores):
            per[k].append(_imp(sc - scores[0]))
    n = len(results)
    out = {"n": n, "calls": []}
    for k, c in enumerate(calls):
        xs = per[k]
        m = sum(xs) / n
        se = math.sqrt(sum((x - m) ** 2 for x in xs) / max(1, n - 1) / n) if n > 1 else 0.0
        top = sorted(seen[k].items(), key=lambda kv: -kv[1][0])[:3]
        out["calls"].append({"call": _key(c), "imp": m, "se": se,
                             "better": sum(1 for x in xs if x > 0), "worse": sum(1 for x in xs if x < 0),
                             "contracts": [(t, v[0] / n, v[1] / v[0]) for t, v in top]})
    return out


def compare_text(res: Optional[dict], your_call: str, biq_call: str) -> str:
    if not res:
        return "Not enough hands consistent with the auction to compare the two calls."
    biq, you = res["calls"][0], res["calls"][1]
    lines = [f"Dealt {res['n']} hands for the other three players that fit the auction so far, "
             f"then bid each on with biq's rules and scored the contract double dummy.", ""]
    for lab, c in ((f"biq's {biq_call}", biq), (f"your {your_call}", you)):
        cs = ", ".join(f"{t} {sh:.0%} (makes {md:.0%})" for t, sh, md in c["contracts"])
        lines.append(f"After {lab}: {cs}")
    d, se = you["imp"], you["se"]
    lines.append("")
    if abs(d) < 2 * se or abs(d) < 0.3:
        verdict = "about the same: the difference is within the simulation's noise"
    elif d > 0:
        verdict = "your call scores better on these hands"
    else:
        verdict = "biq's call scores better on these hands"
    lines.append(f"Your {your_call} vs biq's {biq_call}: {d:+.1f} IMP per deal (± {se:.1f}); better on "
                 f"{you['better']}, worse on {you['worse']} of {res['n']} - {verdict}.")
    return "\n".join(lines)


def _pbn(hands: Dict[Seat, List[int]]) -> str:
    ranks = "AKQJT98765432"
    parts = []
    for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
        by = [[], [], [], []]
        for c in hands[s]:
            by[c // 13].append(c % 13)
        parts.append(".".join("".join(ranks[r] for r in sorted(x)) for x in by))
    return "N:" + " ".join(parts)

_SAYC = None

_PLAY_SYSTEM = None


def set_play_system(name: Optional[str]) -> None:
    global _PLAY_SYSTEM
    name = os.environ.get("BIQ_PLAY_SYSTEM") or name
    if not name:
        _PLAY_SYSTEM = None
        return
    from .bidding_systems import get_system
    _PLAY_SYSTEM = get_system(name)


def play_system():
    if _PLAY_SYSTEM is None and os.environ.get("BIQ_PLAY_SYSTEM"):
        set_play_system(None)
    return _PLAY_SYSTEM

SAMPLER_SYSTEM = os.environ.get("BIQ_SAMPLER_SYSTEM", "table").strip().lower()


def sampler_table() -> bool:
    return SAMPLER_SYSTEM != "sayc"


def sampler_system(given=None):
    if given is not None:
        return given
    if sampler_table():
        return play_system()
    return None


def set_table_system_from_prefs(prefs) -> None:
    if not sampler_table() or prefs is None:
        return
    try:
        from . import side_systems
        set_play_system(side_systems.side_names_from_prefs(prefs)["NS"])
    except Exception:
        pass


def auction_mismatch(dealer: Seat, vul: Vulnerability, auction: List[Bid],
                     seat: Seat, cards: List[int], system=None,
                     cache: Optional[dict] = None, opponent: bool = False) -> int:
    global _SAYC
    from . import native_bidder as nb
    system = _side_sys(seat, system)
    if system is None:
        if _SAYC is None:
            from .bidding_systems import get_system
            _SAYC = get_system("SAYC")
        system = _SAYC
    key = (seat, tuple(sorted(cards)))
    if cache is not None and key in cache:
        return cache[key]
    from . import refprog_model
    opp_q = opponent and refprog_model.enabled()
    e = nb.evaluate_hand(_hand_of(cards))
    bad = 0
    s = dealer
    for i, actual in enumerate(auction):
        if s == seat:
            if opp_q:
                q = _refprog_bad(dealer, auction, i, seat, actual, cards)
                if q is not None:
                    bad += q
                    s = s.next()
                    continue
            st = nb.parse_auction(seat, dealer, auction[:i], vulnerability=vul)
            try:
                b = nb.decide_bid(st, e, system)
            except Exception:
                b = None
            if b is None or _key(b) != _key(actual):
                bad += 1
        s = s.next()
    if cache is not None:
        cache[key] = bad
    return bad
