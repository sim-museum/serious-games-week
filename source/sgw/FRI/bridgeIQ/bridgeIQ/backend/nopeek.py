# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
from typing import List, Optional, Dict

from .models import Seat, Suit, Rank, Card, Hand, BoardState, Contract, Vulnerability
from .cardplay_planner import (is_boss_card, filter_safe_discards,
                               own_side_ranks_in_suit)
from . import cardplay_plan


def _why(explain: Optional[dict], tag: str, reason: str) -> None:
    if explain is not None:
        explain["tag"] = tag
        explain["reason"] = reason

def _dummy_seat(board: BoardState) -> Optional[Seat]:
    return board.contract.declarer.partner() if board.contract else None


def _dummy_exposed(board: BoardState, current_trick_cards: List[Card]) -> bool:
    return bool(board.tricks) or bool(current_trick_cards)


def redact(board: BoardState, seat: Seat,
           current_trick_cards: List[Card]) -> BoardState:
    entitled = {seat}
    if board.contract is not None:
        decl = board.contract.declarer
        dummy = decl.partner()
        if _dummy_exposed(board, current_trick_cards):
            entitled.add(dummy)
        if seat == decl:
            entitled.add(dummy)
        if seat == dummy:
            entitled.add(decl)
    hands = {s: (Hand(cards=list(board.hands[s].cards))
                 if s in entitled and s in board.hands else Hand(cards=[]))
             for s in Seat}
    return BoardState(board_number=board.board_number, dealer=board.dealer,
                      vulnerability=board.vulnerability, hands=hands,
                      auction=list(board.auction), contract=board.contract,
                      tricks=board.tricks)

def _legal(hand: Hand, lead_suit: Optional[Suit]) -> List[Card]:
    if lead_suit is not None:
        follow = [c for c in hand.cards if c.suit == lead_suit]
        if follow:
            return _hi_lo(follow)
    return _hi_lo(hand.cards)


def _hi_lo(cards: List[Card]) -> List[Card]:
    return sorted(cards, key=lambda c: (c.suit.value, c.rank.value))


def _by_suit(cards: List[Card]) -> Dict[Suit, List[Card]]:
    out: Dict[Suit, List[Card]] = {}
    for c in cards:
        out.setdefault(c.suit, []).append(c)
    for s in out:
        out[s] = sorted(out[s], key=lambda c: c.rank.value)
    return out


def _winning_index(trick: List[Card], trump: Optional[Suit]) -> int:
    lead = trick[0].suit
    wi, wc = 0, trick[0]
    for i, c in enumerate(trick[1:], 1):
        c_t = trump is not None and c.suit == trump
        w_t = trump is not None and wc.suit == trump
        if c_t and not w_t:
            wi, wc = i, c
        elif c_t and w_t and c.rank.value < wc.rank.value:
            wi, wc = i, c
        elif not c_t and not w_t and c.suit == lead \
                and c.rank.value < wc.rank.value:
            wi, wc = i, c
    return wi


def _beats(card: Card, win_card: Card, lead: Suit, trump: Optional[Suit]) -> bool:
    win_is_trump = trump is not None and win_card.suit == trump
    if win_is_trump and card.suit != trump:
        return False
    if card.suit == win_card.suit:
        return card.rank.value < win_card.rank.value
    return False

def _opening_lead(board: BoardState, seat: Seat,
                  explain: Optional[dict] = None) -> Card:
    from . import native_lead
    try:
        d = native_lead.select_opening_lead(
            hand=board.hands[seat], contract=board.contract,
            auction=board.auction, dealer=board.dealer, leader=seat,
            vulnerability=board.vulnerability)
        if d is not None and d.card is not None:
            from . import lead_sim
            sim = lead_sim.choose_opening_lead(board, seat, d.card)
            if sim is not None:
                _why(explain, "Opening lead", sim[1])
                return sim[0]
            reason = " ".join(r for r in (getattr(d, "suit_choice_reason", ""),
                                          getattr(d, "card_choice_reason", ""))
                              if r).strip()
            _why(explain, "Opening lead",
                 reason or "Opening lead from the standard lead tables.")
            return d.card
    except Exception:
        pass
    _why(explain, "Opening lead", "Low from the longest suit.")
    return _by_suit(board.hands[seat].cards)[
        max(_by_suit(board.hands[seat].cards),
            key=lambda s: len(_by_suit(board.hands[seat].cards)[s]))][-1]


def _safe_defender_lead(board: BoardState, seat: Seat, legal: List[Card],
                        trump: Optional[Suit],
                        explain: Optional[dict] = None) -> Card:
    by = _by_suit([c for c in legal if c.suit != trump]) or _by_suit(legal)

    def seq_top(cards):
        v = [c.rank.value for c in cards]
        for i in range(len(cards) - 2):
            if v[i] + 1 == v[i + 1] and v[i + 1] + 1 == v[i + 2] \
                    and cards[i].rank.value <= 3:
                return cards[i]
        if trump is not None and len(cards) >= 2 \
                and cards[0].rank == Rank.ACE and cards[1].rank == Rank.KING:
            return cards[1]
        return None

    for s in sorted(by, key=lambda s: -len(by[s])):
        top = seq_top(by[s])
        if top is not None:
            _why(explain, "Safe defensive lead",
                 "Leading the top of a touching-honour sequence (or an A-K) — "
                 "a safe, aggressive lead that never gives declarer a trick by "
                 "underleading an honour.")
            return top
    partner = seat.partner()
    partner_suit = None
    for t in board.tricks:
        if getattr(t, "cards", None) and t.leader == partner:
            partner_suit = t.cards[0].suit
            break
    if partner_suit is not None and partner_suit != trump and partner_suit in by:
        cards = by[partner_suit]
        _why(explain, "Return partner's suit",
             "Continuing the suit partner attacked — returning the higher of a "
             "remaining doubleton, otherwise low to preserve count.")
        return cards[0] if len(cards) == 2 else cards[-1]
    if trump is not None:
        for s in by:
            if len(by[s]) == 1:
                _why(explain, "Singleton lead (ruff try)",
                     "Leading a singleton in a side suit, hoping to ruff the "
                     "next round.")
                return by[s][0]
    honourless = [s for s in by if all(c.rank.value > 2 for c in by[s])]
    if honourless:
        s = max(honourless, key=lambda s: len(by[s]))
        _why(explain, "Safe low lead",
             "Leading low from a suit with no honour to protect — a passive, "
             "safe exit that gives nothing away.")
        return by[s][-1]
    s = max(by, key=lambda s: len(by[s]))
    _why(explain, "Passive lead",
         "No safe attacking lead available — leading low from the longest suit.")
    return by[s][-1]


def _played_values(board: BoardState, suit: Suit) -> set:
    return {c.rank.value for t in board.tricks for c in t.cards
            if c.suit == suit}


def _develop_finesse(board: BoardState, seat: Seat, legal: List[Card],
                     trump: Optional[Suit], declarer: Seat,
                     explain: Optional[dict] = None) -> Optional[Card]:
    dummy = declarer.partner()
    other = declarer if seat == dummy else dummy
    if other not in board.hands:
        return None
    best_card, best_len = None, -1
    for suit in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if suit == trump:
            continue
        mine = [c for c in legal if c.suit == suit]
        if not mine:
            continue
        ov = {c.rank.value for c in board.hands[other].cards if c.suit == suit}
        mv = {c.rank.value for c in board.hands[seat].cards if c.suit == suit}
        played = _played_values(board, suit)
        finesse = any(v in ov and (v + 2) in ov and (v + 1) <= 4
                      and (v + 1) not in ov and (v + 1) not in mv
                      and (v + 1) not in played
                      for v in range(0, 11))
        if finesse and len(mine) > best_len:
            best_card, best_len = mine[-1], len(mine)
    if best_card is not None:
        _why(explain, "Finesse",
             "Leading a low card toward a split tenace in the other hand "
             "(e.g. A-Q or K-J), taking the finesse against the missing honour.")
    return best_card


def _establish_suit(board: BoardState, seat: Seat, legal: List[Card],
                    trump: Optional[Suit], declarer: Seat,
                    explain: Optional[dict] = None) -> Optional[Card]:
    dummy = declarer.partner()
    other = declarer if seat == dummy else dummy
    best, blen = None, 4
    for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
        if su == trump:
            continue
        mine = [c for c in board.hands[seat].cards if c.suit == su]
        pard = ([c for c in board.hands[other].cards if c.suit == su]
                if other in board.hands else [])
        comb = len(mine) + len(pard)
        tops = {c.rank.value for c in mine + pard if c.rank.value <= 3}
        if comb >= 5 and len(tops) >= 2 and comb > blen:
            best, blen = su, comb
    if best is None:
        return None
    here = sorted((c for c in legal if c.suit == best), key=lambda c: c.rank.value)
    if not here:
        return None
    top = here[0]
    if is_boss_card(top, board, seat, [], declarer):
        _why(explain, "Establish long suit",
             "Attacking our longest combined side suit to set up length tricks "
             "— cashing the top winner in it.")
        return top
    if (len(here) >= 2 and top.rank.value <= 3
            and here[1].rank.value == top.rank.value + 1):
        _why(explain, "Establish long suit",
             "Establishing our longest side suit — leading the top of a "
             "touching-honour sequence to force out the missing honour.")
        return top
    _why(explain, "Establish long suit",
         "Establishing our longest side suit — conceding a low round now to set "
         "up length winners later.")
    return here[-1]


def _outstanding_trumps(board: BoardState, trump: Optional[Suit],
                        declarer: Seat) -> int:
    if trump is None:
        return 0
    dummy = declarer.partner()
    ours = sum(1 for s in (declarer, dummy) if s in board.hands
               for c in board.hands[s].cards if c.suit == trump)
    played = sum(1 for t in board.tricks for c in t.cards if c.suit == trump)
    return max(0, 13 - ours - played)


def _lead(board: BoardState, seat: Seat, legal: List[Card],
          trump: Optional[Suit], declarer: Seat,
          explain: Optional[dict] = None) -> Card:
    decl_side = seat.is_ns() == declarer.is_ns()
    if decl_side:
        if trump is not None and _outstanding_trumps(board, trump, declarer) > 0:
            my_trumps = sorted((c for c in legal if c.suit == trump),
                               key=lambda c: c.rank.value)
            if my_trumps:
                _why(explain, "Draw trumps",
                     "Drawing trumps — the defenders still hold some, so leading "
                     "a high trump forces theirs out and stops them ruffing our "
                     "winners.")
                return my_trumps[0]
        planned = cardplay_plan.planned_lead(board, seat, [])
        if planned is not None and any(c.suit == planned.suit
                                       and c.rank == planned.rank
                                       for c in legal):
            _why(explain, "Declarer plan",
                 "Following the pre-computed declarer plan for this deal.")
            return planned
        est = _establish_suit(board, seat, legal, trump, declarer, explain)
        if est is not None:
            return est
        bosses = [c for c in legal
                  if is_boss_card(c, board, seat, [], declarer)]
        if bosses:
            by = _by_suit(bosses)
            longest = max(by, key=lambda s: (len(by[s]), -s.value))
            _why(explain, "Cash a winner",
                 "Cashing a guaranteed winner (a master card), taking it from "
                 "our longest such suit to keep communications.")
            return by[longest][0]
        fin = _develop_finesse(board, seat, legal, trump, declarer, explain)
        if fin is not None:
            return fin
        from . import declarer_plan
        pc = declarer_plan.plan_lead(board, seat, declarer, trump)
        if pc is not None and any(c.suit == pc.suit and c.rank == pc.rank
                                  for c in legal):
            _why(explain, "Cross to the other hand",
                 "Crossing to the partner (dummy/declarer) hand, which holds the "
                 "winners we want to reach.")
            return pc
        by = _by_suit([c for c in legal if c.suit != trump]) or _by_suit(legal)
        if by:
            longest = max(by, key=lambda s: (len(by[s]), -s.value))
            _why(explain, "Passive lead",
                 "Nothing active to do — leading low from our longest side suit.")
            return by[longest][-1]
        _why(explain, "Forced lead", "Leading our lowest remaining card.")
        return legal[-1]
    return _safe_defender_lead(board, seat, legal, trump, explain)


def _should_holdup(board: BoardState, seat: Seat, trick: List[Card],
                   declarer: Seat, legal: List[Card]) -> bool:
    if seat.is_ns() != declarer.is_ns():
        return False
    pos = len(trick)
    leader = Seat((seat.value - pos) % 4)
    if leader.is_ns() == seat.is_ns():
        return False
    led = trick[0].suit
    my = [c for c in legal if c.suit == led]
    if len(my) < 2:
        return False
    dummy = declarer.partner()
    other = declarer if seat == dummy else dummy
    comb = [c for c in board.hands[seat].cards if c.suit == led]
    if other in board.hands:
        comb += [c for c in board.hands[other].cards if c.suit == led]
    comb.sort(key=lambda c: c.rank.value)
    if not is_boss_card(comb[0], board, seat, trick, declarer):
        return False
    if len(comb) >= 2 and is_boss_card(comb[1], board, seat, trick, declarer):
        return False
    small = len(comb) - 1
    rounds_already = sum(1 for t in board.tricks
                         if t.cards and t.cards[0].suit == led)
    return small >= 1 and rounds_already < small


def _follow(board: BoardState, seat: Seat, legal: List[Card],
            trick: List[Card], trump: Optional[Suit], declarer: Seat,
            explain: Optional[dict] = None) -> Card:
    led = trick[0].suit
    pos = len(trick)
    wi = _winning_index(trick, trump)
    win_card = trick[wi]
    win_seat = Seat((Seat((seat.value - pos) % 4).value + wi) % 4)
    our_side_winning = win_seat.is_ns() == seat.is_ns()
    low = legal[-1]
    high = legal[0]

    from . import signals
    if our_side_winning and pos in (2, 3):
        _why(explain, "Signal",
             "Our side already wins this trick, so the card is free — playing "
             "the standard signal (attitude in partner's suit, count in "
             "declarer's) to tell partner about this suit.")
        return signals.choose_signal_card(legal, board, seat, trick, declarer,
                                           trump)
    beating = [c for c in legal if _beats(c, win_card, led, trump)]
    if not beating:
        _why(explain, "Signal",
             "Can't beat the card that's winning, so this trick is lost anyway "
             "— playing the standard signal to inform partner.")
        return signals.choose_signal_card(legal, board, seat, trick, declarer,
                                           trump)
    if trump is None and _should_holdup(board, seat, trick, declarer, legal):
        _why(explain, "Hold-up",
             "Hold-up play: ducking with our single stopper to sever the "
             "defenders' communications before we have to win.")
        return low
    cheapest = beating[-1]
    if pos == 1:
        led_card = trick[0]
        if led_card.rank.value in (1, 2, 3):
            honours = [c for c in beating if c.rank.value <= 3]
            leader = Seat((seat.value - pos) % 4)
            lh = board.hands.get(leader)
            seq = bool(lh and any(c.suit == led and
                                  c.rank.value == led_card.rank.value + 1
                                  for c in lh.cards))
            if honours and not seq:
                _why(explain, "Cover an honour",
                     "Covering the led honour with an honour to promote our "
                     "side's spot cards.")
                return honours[-1]
        _why(explain, "Second hand low",
             "Second hand low — no reason to spend an honour before seeing what "
             "third hand does.")
        return low
    if pos == 2:
        _why(explain, "Third hand high",
             "Third hand high — playing the cheapest card that still wins the "
             "trick for our side.")
        return cheapest
    _why(explain, "Fourth hand",
         "Fourth hand — winning as cheaply as possible.")
    return cheapest


def _discard(board: BoardState, seat: Seat, legal: List[Card],
             trick: List[Card], declarer: Seat,
             explain: Optional[dict] = None) -> Card:
    from . import signals
    safe = filter_safe_discards(legal, board, seat, trick, declarer)
    trump = (board.contract.suit
             if board.contract and board.contract.suit != Suit.NOTRUMP
             else None)
    _why(explain, "Discard",
         "Void in the led suit and can't ruff usefully — pitching a safe card "
         "that also signals (suit-preference / attitude) while keeping our "
         "winners and guards intact.")
    return signals.choose_signal_card(safe, board, seat, trick, declarer, trump)

import math
import os
import time
_AMU_WORLDS = int(os.environ.get("BIQ_AMU_WORLDS", "40"))
_AMU_DEPTH = int(os.environ.get("BIQ_AMU_DEPTH", "2"))
_AMU_BUDGET = float(os.environ.get("BIQ_AMU_BUDGET", "12"))
_AMU_SOLVES = int(os.environ.get("BIQ_AMU_SOLVES", "5000"))
AMU_EFFORT: list = []
_AMU_DEFENSE = os.environ.get("BIQ_AMU_DEFENSE", "1") == "1"
_DEF_PIMC = int(os.environ.get("BIQ_DEF_PIMC", "60"))
_DEF_PIMC_WEIGHT = os.environ.get("BIQ_DEF_PIMC_WEIGHT", "0") == "1"
_DEF_ALGO = os.environ.get("BIQ_DEF_ALGO", "pimc")
_DEF_LINE_K = int(os.environ.get("BIQ_DEF_LINE_K", "4"))
_DEF_LINE_SOLVES = int(os.environ.get("BIQ_DEF_LINE_SOLVES", "1000"))
_DEF_LINE_FROM = int(os.environ.get("BIQ_DEF_LINE_FROM", "1"))
DEF_LINE_STATS: dict = {"calls": 0, "changed": 0, "solves": 0, "secs": 0.0, "mismatch": 0,
                        "capped": 0}
DEF_LAST: dict = {}
_DEF_SIG_SOFT = float(os.environ.get("BIQ_DEF_SIG_SOFT", "0"))
_DEF_ONLEAD_BEST = os.environ.get("BIQ_DEF_ONLEAD_BEST", "1") == "1"
_SIG_M_BASE = ("disc", "ruffdisc", "read", "unread", "unread2")
_SIG_M_KEYS = _SIG_M_BASE + tuple(f"{k}_{s}" for k in _SIG_M_BASE for s in ("nt", "suit"))
_SIG_M_DEFAULT = {"disc": "0"}


def _env_margin(key: str):
    v = os.environ.get("BIQ_SIG_M_" + key.upper(), _SIG_M_DEFAULT.get(key, "")).strip()
    return float(v) if v else None


SIG_M: dict = {k: _env_margin(k) for k in _SIG_M_KEYS}
SIG_M_SHADOW: dict = {}
DISC_SHADOW: dict = {}


def _sig_situation(b: BoardState, seat: Seat, trick: List[Card], trump: Optional[Suit]) -> Optional[str]:
    if not trick:
        return None
    led = trick[0].suit
    hand = b.hands[seat].cards
    if any(c.suit == led for c in hand):
        from . import signal_read
        if signal_read.readable_now(b, seat, trick, trump):
            return "read"
        return "unread2" if len(trick) == 1 else "unread"
    if trump is not None and led != trump and any(c.suit == trump for c in hand):
        return "ruffdisc"
    return "disc"


def _sig_margin(b, seat, trick, trump, base: float, cfg=None) -> float:
    cfg = SIG_M if cfg is None else cfg
    if not trick or not any(v is not None for v in cfg.values()):
        return base
    sit = _sig_situation(b, seat, trick, trump)
    v = cfg.get(f"{sit}_{'nt' if trump is None else 'suit'}")
    if v is None:
        v = cfg.get(sit)
    return base if v is None else v

_DEF_SIG_FILL = float(os.environ.get("BIQ_DEF_SIG_FILL", "0"))
_DEF_ROLLOUT = os.environ.get("BIQ_DEF_ROLLOUT", "0") == "1"
_DEF_ROLLOUT_LEAF = os.environ.get("BIQ_DEF_ROLLOUT_LEAF", "0") == "1"
_READ_SIGNALS = os.environ.get("BIQ_READ_SIGNALS", "1") == "1"
_SIGNAL_MARGIN = float(os.environ.get("BIQ_SIGNAL_MARGIN", "0.15"))
_SIGNAL_SAFE = os.environ.get("BIQ_SIGNAL_SAFE", "1") == "1"
_SECOND_LOW = float(os.environ.get("BIQ_SECOND_LOW", "0.8"))
_PLAY_WEIGHT = os.environ.get("BIQ_PLAY_WEIGHT", "1") == "1"
_PLAY_SIG_MISS = float(os.environ.get("BIQ_PLAY_SIG_MISS", "0.25"))
_PLAY_SIG_CLEAR = os.environ.get("BIQ_PLAY_SIG_CLEAR", "0") == "1"
_PLAY_LEAD = os.environ.get("BIQ_PLAY_LEAD", "1") == "1"
_PLAY_HDISC = os.environ.get("BIQ_PLAY_HDISC", "0") == "1"
_PLAY_THIRD_LOW = os.environ.get("BIQ_PLAY_THIRD_LOW", "0") == "1"
_PLAY_FOURTH_WIN = os.environ.get("BIQ_PLAY_FOURTH_WIN", "0") == "1"
_DECL_INFER = {x.strip() for x in os.environ.get("BIQ_DECL_INFER", "all").lower().replace("all", "lead,card")
               .split(",") if x.strip() and x.strip() != "off"}
_DECL_PIMC = int(os.environ.get("BIQ_DECL_PIMC", "60"))
_DECL_GOAL = os.environ.get("BIQ_DECL_GOAL", "tricks").strip().lower()
_FORK_RESEED = os.environ.get("BIQ_FORK_RESEED", "0") == "1"
_FORK_SEED_SALT = os.environ.get("BIQ_FORK_SEED_SALT", "")


def decision_seed(board: BoardState, seat: Seat, trick: Optional[List[Card]] = None,
                  salt: str = "") -> int:
    import hashlib
    played = [c for t in (board.tricks or []) for c in t.cards] + list(trick or [])
    gone = {(int(c.suit), int(c.rank)) for c in played}
    own = sorted((int(c.suit), int(c.rank)) for c in board.hands[seat].cards
                 if (int(c.suit), int(c.rank)) not in gone)
    c = board.contract
    key = "|".join([
        str(salt), seat.name,
        ",".join(f"{s}{r:02d}" for s, r in own),
        " ".join(b.to_str() for b in (board.auction or [])),
        (f"{c.to_str()}{c.declarer.name[0]}" if c is not None else "-"),
        " ".join(x.to_str() for x in played)])
    return int(hashlib.sha1(key.encode()).hexdigest()[:16], 16)


def fork_reseed(board: BoardState, seat: Seat, trick: Optional[List[Card]] = None) -> bool:
    if not _FORK_RESEED:
        return False
    import random as _random
    _random.seed(decision_seed(board, seat, trick, _FORK_SEED_SALT))
    return True


_DDS = None


def _goal_utility(b: BoardState, seat: Seat, trick: List[Card], trump: Optional[Suit]):
    c = b.contract
    if c is None:
        return None
    from .bid_sim import duplicate_score
    from .scoring import diff_to_imps
    decl_ns = c.declarer.is_ns()
    from .declarer_search import _winner
    won = 0
    for t in b.tricks:
        w = t.winner
        if w is None and len(t.cards) == 4:
            w = _winner(list(t.cards), t.leader, trump)
        won += w is not None and w.is_ns() == decl_ns
    v = b.vulnerability
    vul = (v == Vulnerability.BOTH or (v == Vulnerability.NS and decl_ns)
           or (v == Vulnerability.EW and not decl_ns))
    dbl = 2 if c.redoubled else (1 if c.doubled else 0)
    base = duplicate_score(c.level, c.suit, c.level + 6, vul, dbl)
    left = 13 - len(b.tricks)
    return [diff_to_imps(duplicate_score(c.level, c.suit, min(13, won + r), vul, dbl) - base)
            for r in range(left + 1)]


def _get_dds():
    global _DDS
    if _DDS is None:
        from .dds import DDSolver
        _DDS = DDSolver()
    return _DDS


def _natural_declarer_card(tied: List[Card], b: BoardState, seat: Seat,
                           trick: List[Card],
                           trump: Optional[Suit]) -> Optional[Card]:
    if not tied:
        return None
    if trick:
        lead = trick[0].suit
        follow = [c for c in tied if c.suit == lead]
        if follow:
            wi = _winning_index(trick, trump)
            leader = Seat((seat.value - len(trick)) % 4)
            ours = Seat((leader.value + wi) % 4).is_ns() == seat.is_ns()
            winners = [c for c in follow if _beats(c, trick[wi], lead, trump)]
            pool = winners if (winners and not ours) else follow
            return max(pool, key=lambda c: c.rank.value)
        ruffs = [c for c in tied if trump is not None and c.suit == trump]
        if ruffs and len(ruffs) == len(tied):
            return max(ruffs, key=lambda c: c.rank.value)
        non_trump = [c for c in tied if c.suit != trump] or tied
        return max(non_trump, key=lambda c: c.rank.value)
    gone = {(c.suit, c.rank) for t in b.tricks for c in t.cards}
    gone |= {(x.suit, x.rank) for h in b.hands.values() for x in h.cards}
    for c in sorted(tied, key=lambda c: c.rank.value):
        if all((c.suit, r) in gone for r in Rank if r.value < c.rank.value):
            return c
    first_suit = tied[0].suit
    same = [c for c in tied if c.suit == first_suit]
    return max(same, key=lambda c: c.rank.value)


def play_weights(b: BoardState, seat: Seat, trick: List[Card], declarer: Seat,
                 trump: Optional[Suit], samples: list, hidden) -> List[float]:
    from . import signal_read, signals as _signals
    hidden = list(hidden)
    recs = {}
    if _signals.is_enabled():
        for d in hidden:
            try:
                recs[d] = signal_read.read(b, d.partner(), declarer, trump)
            except Exception:
                recs[d] = []
    from . import play_belief
    plays = play_belief.plays_so_far(b, trick, seat)
    tlist = play_belief.tricks_so_far(b, trick, seat) if (_PLAY_THIRD_LOW or _PLAY_FOURTH_WIN) else []
    t_i = None if trump is None else trump.value
    lead_seat = b.tricks[0].leader if b.tricks else None
    played_by = {d: {c for who, c, _ in plays if who == d} for d in hidden}
    fit = _decl_infer_setup(b, seat, trick, declarer, trump, hidden) if _DECL_INFER else None
    use_lead = fit is not None and "lead" in fit
    use_card = fit is not None and "card" in fit
    use_recal = fit is not None and "recal" in fit and not use_lead
    if use_card:
        recs = {}
    out = []
    lws = []
    for a in samples:
        w = 1.0
        lw = 0.0
        if fit is not None:
            lw = _decl_infer_logw(fit, a, hidden)
        lws.append(lw)
        for d in hidden:
            rem = set(a[d])
            for rec in recs.get(d, []):
                held = signal_read._hand_at(rec, rem)
                conv = signal_read._convention_card(rec, held)
                if conv is not None and conv != rec["card52"]:
                    if _PLAY_SIG_CLEAR and not signal_read.is_clear_spot(rec, held):
                        continue
                    w *= _PLAY_SIG_MISS
        for d in hidden if not use_card else ():
            w *= play_belief.restricted_choice(plays, d, set(a[d]))[0]
            if _PLAY_HDISC:
                w *= play_belief.honour_discard(plays, d, set(a[d]))[0]
            if _PLAY_THIRD_LOW:
                w *= play_belief.third_hand_low(tlist, d, set(a[d]), t_i)[0]
            if _PLAY_FOURTH_WIN:
                w *= play_belief.fourth_hand_wins(tlist, d, set(a[d]), t_i)[0]
        if _PLAY_LEAD and lead_seat in hidden and not use_lead:
            if use_recal:
                w *= play_belief.lead_factor(b, set(a[lead_seat]) | played_by[lead_seat],
                                             misses=fit["recal"])
            else:
                w *= play_belief.lead_factor(b, set(a[lead_seat]) | played_by[lead_seat])
        out.append(w)
    if fit is not None and lws:
        top = max(lws)
        out = [w * math.exp(lw - top) for w, lw in zip(out, lws)]
    return out


def _decl_infer_setup(b: BoardState, seat: Seat, trick: List[Card], declarer: Seat,
                      trump: Optional[Suit], hidden) -> Optional[dict]:
    from . import decl_infer, play_belief
    m = decl_infer.model()
    if m is None:
        return None
    tl = play_belief.tricks_so_far(b, trick, seat)
    hid = [d.value for d in hidden]
    t_i = None if trump is None else trump.value
    out = {"m": m, "hid": hid, "trump": t_i, "nt": t_i is None}
    if "lead" in _DECL_INFER and tl and tl[0][1] and tl[0][0] in hid and b.contract is not None:
        try:
            out["lead"] = (tl[0][0], tl[0][1][0], decl_infer.lead_context(b, tl[0][0]),
                           _alpha("LEAD", m, "lead"))
        except Exception:
            pass
    if "card" in _DECL_INFER and "follow" in m.w and "discard" in m.w:
        dummy = declarer.partner()
        d_orig = {c.code52() for c in b.hands[dummy].cards} | set(
            decl_infer.plays_of(tl, dummy.value))
        opp = set()
        try:
            from . import native_lead
            for s_ in (declarer, dummy):
                opp |= {x.value for x in native_lead._bid_suits_by_seat(list(b.auction or []), b.dealer, s_)}
        except Exception:
            pass
        out["card"] = (decl_infer.play_events(tl, hid, t_i, d_orig, opp), _alpha("CARD", m, "card"))
    if "recal" in _DECL_INFER and "lead_miss" in getattr(m, "extra", {}):
        out["recal"] = tuple(float(x) for x in m.extra["lead_miss"])
    out["plays"] = {d: decl_infer.plays_of(tl, d) for d in hid}
    return out


def _alpha(env: str, m, key: str) -> float:
    v = os.environ.get(f"BIQ_DECL_INFER_ALPHA_{env}")
    if v:
        return float(v)
    return float(m.alpha.get(key, 1.0))


def _decl_infer_logw(fit: dict, a, hidden) -> float:
    from . import decl_infer
    m = fit["m"]
    lw = 0.0
    rem = {d.value: set(a[d]) for d in hidden}
    if "lead" in fit:
        leader, card, ctx, al = fit["lead"]
        orig = rem[leader] | set(fit["plays"][leader])
        lw += al * m.lead_logp(orig, card, ctx)
    if "card" in fit:
        ev, al = fit["card"]
        lw += al * decl_infer.events_logp(m, ev, rem, fit["plays"], fit["trump"], fit["nt"])
    return lw


def _alphamu_card(b: BoardState, seat: Seat, trick: List[Card],
                  declarer: Seat, trump: Optional[Suit],
                  explain: Optional[dict] = None) -> Optional[Card]:
    from . import declarer_search, alphamu
    dummy = declarer.partner()
    defending = seat.is_ns() != declarer.is_ns()
    if defending:
        if dummy not in b.hands or not b.hands[dummy].cards:
            return None
        known_seats, biq_seats = {seat, dummy}, {seat}
    else:
        known_seats, biq_seats = {declarer, dummy}, {declarer, dummy}
        if _DECL_PIMC > 0:
            samples, hidden = declarer_search._sample_defenders(
                b, seat, trick, declarer, _DECL_PIMC, known_seats=known_seats)
            if samples:
                pbns = []
                for a in samples:
                    w = {s: (frozenset(a[s]) if s in hidden else
                             frozenset(c.code52() for c in b.hands[s].cards))
                         for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)}
                    pbns.append(alphamu._pbn(w))
                leader = Seat((seat.value - len(trick)) % 4)
                res = _get_dds().solve(alphamu._strain_i(trump), leader.value,
                                       [c.code52() for c in trick], pbns,
                                       solutions=3)
                wts = (play_weights(b, seat, trick, declarer, trump, samples, hidden)
                       if _PLAY_WEIGHT else None)
                if res:
                    n = min(len(v) for v in res.values())
                    if n > 0 and wts is not None and sum(wts[:n]) > 0:
                        tw = sum(wts[:n])
                        avg = {c: sum(w * x for w, x in zip(wts[:n], v[:n])) / tw
                               for c, v in res.items()}
                    elif n > 0:
                        avg = {c: sum(v[:n]) / n for c, v in res.items()}
                    util = (_goal_utility(b, seat, trick, trump)
                            if n > 0 and _DECL_GOAL == "imp" else None)
                    if util is not None:
                        ww = (wts[:n] if wts is not None and sum(wts[:n]) > 0 else [1.0] * n)
                        tw = sum(ww)
                        uavg = {c: sum(w * util[min(x, len(util) - 1)] for w, x in zip(ww, v[:n])) / tw
                                for c, v in res.items()}
                        ubest = max(uavg.values())
                        avg = {c: m for c, m in avg.items() if uavg[c] >= ubest - 1e-9}
                    if n > 0:
                        best = max(avg.values())
                        tied = [Card.from_code52(c) for c, m in avg.items()
                                if m >= best - 1e-9]
                        pick = _natural_declarer_card(tied, b, seat, trick, trump) \
                            if len(tied) > 1 else tied[0]
                        _why(explain, "Monte-Carlo search",
                             f"Double-dummy average over {len(pbns)} sampled layouts.")
                        return pick
    from . import signal_trust, signals as _signals
    signalling = _signals.is_enabled()
    nw = _DEF_PIMC if (defending and _DEF_PIMC > 0) else _AMU_WORLDS
    sig_wts = None
    if defending and _READ_SIGNALS and signalling and signal_trust.reading_active():
        from . import signal_read
        recs = signal_read.read(b, seat, declarer, trump)
        raw, hidden = declarer_search._sample_defenders(
            b, seat, trick, declarer, nw * 4, known_seats=known_seats)
        if recs and raw and _DEF_SIG_SOFT > 0 and defending and _DEF_PIMC > 0:
            partner = seat.partner()
            samples = raw
            sig_wts = [_DEF_SIG_SOFT ** _signal_misses(recs, set(a[partner])) for a in raw]
        elif recs and raw:
            partner = seat.partner()
            ok = [signal_read.consistent(recs, set(a[partner])) for a in raw]
            kept = [a for a, o in zip(raw, ok) if o]
            if _DEF_SIG_FILL > 0 and defending and _DEF_PIMC > 0 and len(kept) < nw:
                rest = [a for a, o in zip(raw, ok) if not o]
                miss = [_signal_misses(recs, set(a[partner])) for a in rest]
                fill = sorted(range(len(rest)), key=lambda i: (miss[i], i))[:nw - len(kept)]
                samples = kept + [rest[i] for i in fill]
                sig_wts = [1.0] * len(kept) + [_DEF_SIG_FILL ** max(1, miss[i]) for i in fill]
            else:
                samples = kept[:nw] if len(kept) >= 2 \
                    else raw[:nw]
        else:
            samples = raw[:nw]
    else:
        samples, hidden = declarer_search._sample_defenders(
            b, seat, trick, declarer, nw, known_seats=known_seats)
    if not samples:
        return None
    disc_shadow = None
    if defending and _DEF_PIMC > 0 and signalling and _READ_SIGNALS:
        try:
            dw, dvar = _disc_weights(b, seat, trick, declarer, trump, samples)
        except Exception:
            dw, dvar = None, {}
        if DISC_SHADOW:
            disc_shadow = {nm: (sig_wts if w is None else
                                (list(w) if sig_wts is None else [x * y for x, y in zip(sig_wts, w)]),
                                DISC_SHADOW[nm])
                           for nm, w in dvar.items()}
        if dw is not None:
            sig_wts = list(dw) if sig_wts is None else [x * y for x, y in zip(sig_wts, dw)]
    if defending and _DEF_PIMC > 0:
        kw = {"disc_shadow": disc_shadow} if disc_shadow else {}
        pick = _defence_pimc(b, seat, trick, declarer, trump, samples, hidden, signalling,
                             sig_wts=sig_wts, **kw)
        if pick is not None:
            _why(explain, "Monte-Carlo defence",
                 f"Double-dummy average over {len(samples)} sampled layouts of declarer's and "
                 "partner's hands consistent with the bidding and play"
                 + (" (ties broken by the standard signal)." if signalling else "."))
            return pick
    worlds = []
    for a in samples:
        w = {}
        for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST):
            if s in hidden:
                w[s] = frozenset(a[s])
            else:
                w[s] = frozenset(c.suit.value * 13 + c.rank.value
                                 for c in b.hands[s].cards)
        worlds.append(w)
    amu = alphamu.AlphaMu(trump, declarer, _get_dds(), depth=_AMU_DEPTH,
                          time_budget=_AMU_BUDGET, biq_seats=biq_seats,
                          defense_rollout_leaf=(defending and _DEF_ROLLOUT_LEAF),
                          vul=b.vulnerability,
                          signal_margin=(_SIGNAL_MARGIN if signalling
                                         and defending else 0.0),
                          second_low_margin=(_SECOND_LOW if defending
                                             and trump is None else 0.0),
                          solve_budget=_AMU_SOLVES)
    tb = None
    if defending and signalling:
        from . import signals
        tb = lambda tied: signals.choose_signal_card(
            tied, b, seat, trick, declarer, trump)
    elif not defending:
        tb = lambda tied: _natural_declarer_card(tied, b, seat, trick, trump)
    _t0 = time.time()
    chosen = amu.choose(b, seat, trick, worlds, tiebreak=tb)
    if len(AMU_EFFORT) < 100000:
        AMU_EFFORT.append((amu.effort(), round(time.time() - _t0, 2), amu.hang_guard_fired))
    if chosen is not None:
        side = "defence" if defending else "declarer play"
        _why(explain, "Alpha-mu search",
             f"Alpha-mu single-dummy search ({side}): sampled {len(worlds)} "
             "hidden layouts consistent with the play so far, double-dummy "
             "evaluated each, and committed to the one line that maximises "
             "tricks across all of them"
             + (" — ties broken by the standard signal."
                if defending and signalling else "."))
    return chosen


def _disc_weights(b, seat, trick, declarer, trump, samples):
    from . import disc_read, signal_trust
    partner = seat.partner()
    ptype = disc_read.partner_type(partner)
    live = disc_read.reader_for(ptype) if signal_trust.discard_reading_active(partner, ptype) else None
    shadow = {nm: disc_read.reader_for(ptype, v.get("disc") or {"mode": "off"})
              for nm, v in DISC_SHADOW.items()}
    if live is None and not any(shadow.values()):
        return None, {nm: None for nm in shadow}
    recs = disc_read.records(b, seat, declarer, trump, trick)
    if not recs:
        return None, {nm: None for nm in shadow}
    hands = [set(a[partner]) for a in samples]
    cache = {}

    def w_for(reader, alpha):
        if reader is None:
            return None
        k = (reader, alpha)
        if k not in cache:
            cache[k] = disc_read.weights(recs, hands, reader, ptype, alpha)
        return cache[k]
    dw = w_for(live, float(disc_read.CFG.get("alpha", 1.0)))
    dvar = {nm: w_for(r, float((DISC_SHADOW[nm].get("disc") or {}).get("alpha", 1.0)))
            for nm, r in shadow.items()}
    return dw, dvar


def _variant_margin(b, seat, trick, trump, signalling, sigm=None) -> float:
    margin = _SIGNAL_MARGIN if signalling else 0.0
    if signalling and trick:
        margin = _sig_margin(b, seat, trick, trump, margin, {**SIG_M, **(sigm or {})})
    if _DEF_ONLEAD_BEST and not trick and b.tricks:
        margin = 0.0
    return margin


def _final_card(avg, margin, b, seat, trick, declarer, trump, signalling) -> Card:
    from . import def_follow
    pick = _pimc_pick(avg, margin, signalling, b, seat, trick, declarer, trump)
    if trick and def_follow.any_on():
        alt = def_follow.rule_pick(b, seat, trick, avg, pick)
        if alt is not None:
            return Card.from_code52(alt[0])
    if not trick and b.tricks:
        from . import def_onlead
        try:
            alt = def_onlead.choose(b, seat, declarer, trump, avg, pick.code52())
        except Exception:
            alt = None
        if alt is not None:
            return Card.from_code52(alt)
    return pick


def _signal_misses(recs, partner_remaining: set) -> int:
    from . import signal_read
    n = 0
    for rec in recs:
        conv = signal_read._convention_card(rec, signal_read._hand_at(rec, partner_remaining))
        if conv is not None and conv != rec["card52"]:
            n += 1
    return n


def _defence_pimc(b: BoardState, seat: Seat, trick: List[Card], declarer: Seat,
                  trump: Optional[Suit], samples, hidden, signalling: bool,
                  sig_wts=None, disc_shadow=None) -> Optional[Card]:
    from . import alphamu
    pbns = []
    for a in samples:
        w = {s_: (frozenset(a[s_]) if s_ in hidden else
                  frozenset(c.code52() for c in b.hands[s_].cards))
             for s_ in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)}
        pbns.append(alphamu._pbn(w))
    leader = Seat((seat.value - len(trick)) % 4)
    res = _get_dds().solve(alphamu._strain_i(trump), leader.value,
                           [c.code52() for c in trick], pbns, solutions=3)
    if not res:
        return None
    n = min(len(v) for v in res.values())
    if n <= 0:
        return None
    wts = _defence_weights(b, seat, trick, declarer, samples, hidden) if _DEF_PIMC_WEIGHT else None
    wts0 = wts
    if sig_wts is not None:
        wts = list(sig_wts) if wts is None else [x * y for x, y in zip(wts, sig_wts)]
    if wts is not None and sum(wts[:n]) > 0:
        tw = sum(wts[:n])
        avg = {c: sum(w * x for w, x in zip(wts[:n], v[:n])) / tw for c, v in res.items()}
    else:
        avg = {c: sum(v[:n]) / n for c, v in res.items()}
    margin = _SIGNAL_MARGIN if signalling else 0.0
    if signalling and trick:
        margin = _sig_margin(b, seat, trick, trump, margin)
    if _DEF_ONLEAD_BEST and not trick and b.tricks:
        margin = 0.0
    if _DEF_ALGO == "line" and len(avg) > 1 and len(b.tricks) + 1 >= _DEF_LINE_FROM:
        line = _defence_line(b, seat, trick, declarer, trump, samples, hidden, res, avg, n,
                             wts, margin)
        if line is not None:
            avg = line
    DEF_LAST.clear()
    DEF_LAST.update(avg=dict(avg), n=n, margin=margin)
    pick = _pimc_pick(avg, margin, signalling, b, seat, trick, declarer, trump)
    from . import def_follow
    if trick and signalling and SIG_M_SHADOW:
        mine = pick
        if def_follow.any_on():
            alt = def_follow.rule_pick(b, seat, trick, avg, pick)
            if alt is not None:
                mine = Card.from_code52(alt[0])
        DEF_LAST["mshadow"] = {}
        for nm, cfg in SIG_M_SHADOW.items():
            m2 = _sig_margin(b, seat, trick, trump, _SIGNAL_MARGIN, cfg)
            if m2 == margin:
                continue
            c2 = _pimc_pick(avg, m2, signalling, b, seat, trick, declarer, trump)
            if def_follow.any_on():
                alt = def_follow.rule_pick(b, seat, trick, avg, c2)
                if alt is not None:
                    c2 = Card.from_code52(alt[0])
            if c2.code52() != mine.code52():
                DEF_LAST["mshadow"][nm] = c2.code52()
    if trick and def_follow.SHADOW:
        DEF_LAST["shadow"] = {}
        for nm in def_follow.SHADOW:
            r = def_follow.rule_pick(b, seat, trick, avg, pick, only=nm)
            if r is not None:
                DEF_LAST["shadow"][nm] = r[0]
    result = pick
    if trick and def_follow.any_on():
        alt = def_follow.rule_pick(b, seat, trick, avg, pick)
        if alt is not None:
            card, name = alt
            DEF_LAST["rule"] = {"name": name, "orig": pick.code52()}
            result = Card.from_code52(card)
    elif not trick and b.tricks:
        from . import def_onlead
        try:
            alt = def_onlead.choose(b, seat, declarer, trump, avg, pick.code52())
        except Exception:
            alt = None
        if alt is not None:
            result = Card.from_code52(alt)
    if disc_shadow and _DEF_ALGO != "line":
        DEF_LAST["dshadow"] = {}
        for nm, (sw, cfg) in disc_shadow.items():
            wv = wts0
            if sw is not None:
                wv = list(sw) if wv is None else [x * y for x, y in zip(wv, sw)]
            if wv is not None and sum(wv[:n]) > 0:
                tv = sum(wv[:n])
                av = {c: sum(w * x for w, x in zip(wv[:n], v[:n])) / tv for c, v in res.items()}
            else:
                av = {c: sum(v[:n]) / n for c, v in res.items()}
            mv = _variant_margin(b, seat, trick, trump, signalling, cfg.get("sigm"))
            cv = _final_card(av, mv, b, seat, trick, declarer, trump, signalling)
            if cv.code52() != result.code52():
                DEF_LAST["dshadow"][nm] = cv.code52()
    return result


def _pimc_pick(avg, margin, signalling, b, seat, trick, declarer, trump):
    best = max(avg.values())
    tied = [Card.from_code52(c) for c, m in avg.items() if m >= best - max(margin, 1e-9)]
    if len(tied) == 1:
        return tied[0]
    if signalling:
        from . import signals
        pick = signals.choose_signal_card(tied, b, seat, trick, declarer, trump)
        if pick is not None:
            return pick
    exact = [Card.from_code52(c) for c, m in avg.items() if m >= best - 1e-9]
    return max(exact, key=lambda c: c.rank.value)


def _line_tiebreak(cards):
    return max(cards, key=lambda c: (c % 13, -(c // 13)))


def _line_play_on(hands, trick, leader, me, card, strain_i, trump_i, dds):
    from . import alphamu
    hands = {s_: set(h) for s_, h in hands.items()}
    hands[me].discard(card)
    trick = list(trick) + [(me, card)]
    seen, won, solves = [], 0, 0
    nxt = me.next()
    while True:
        if len(trick) == 4:
            win = alphamu._trick_winner(trick, trump_i)
            if win.is_ns() == me.is_ns():
                won += 1
            trick, leader, nxt = [], win, win
            if not any(hands.values()):
                return tuple(seen), won, None, solves
        pbn = alphamu._pbn({s_: frozenset(h) for s_, h in hands.items()})
        cur = [c for _, c in trick]
        if nxt == me:
            res = dds.solve(strain_i, leader.value, cur, [pbn], solutions=3)
            solves += 1
            return tuple(seen), won, {c: v[0] for c, v in res.items() if v}, solves
        res = dds.solve(strain_i, leader.value, cur, [pbn], solutions=2)
        solves += 1
        if not res:
            return None, won, None, solves
        pick = _line_tiebreak(list(res))
        hands[nxt].discard(pick)
        trick.append((nxt, pick))
        seen.append(pick)
        nxt = nxt.next()


def _defence_line(b: BoardState, seat: Seat, trick: List[Card], declarer: Seat,
                  trump: Optional[Suit], samples, hidden, res, avg, n, wts, margin):
    from collections import defaultdict
    from . import alphamu
    t0 = time.time()
    DEF_LINE_STATS["calls"] += 1
    dds = _get_dds()
    strain_i = alphamu._strain_i(trump)
    trump_i = None if trump is None else trump.value
    leader = Seat((seat.value - len(trick)) % 4)
    cur = [(Seat((leader.value + i) % 4), c.code52()) for i, c in enumerate(trick)]
    worlds = []
    for a in samples[:n]:
        worlds.append({s_: (set(a[s_]) if s_ in hidden else
                            {c.code52() for c in b.hands[s_].cards})
                       for s_ in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)})
    w = list(wts[:n]) if (wts is not None and sum(wts[:n]) > 0) else [1.0] * n
    tw = sum(w)
    order = sorted(avg, key=lambda c: -avg[c])
    reps, same = [], {}
    for c in order:
        for r in reps:
            if r // 13 == c // 13 and res[r][:n] == res[c][:n]:
                same.setdefault(r, []).append(c)
                break
        else:
            reps.append(c)
    out, best_line = {}, None
    solves = 0
    first_cost = None
    for c in reps[:max(_DEF_LINE_K, 1)]:
        if best_line is not None and avg[c] < best_line - margin - 1e-9:
            break
        if first_cost is not None and _DEF_LINE_SOLVES > 0 and solves + first_cost > _DEF_LINE_SOLVES:
            DEF_LINE_STATS["capped"] += 1
            break
        before = solves
        groups = defaultdict(list)
        for i, wd in enumerate(worlds):
            seen, won, nxt, k = _line_play_on(wd, cur, leader, seat, c, strain_i, trump_i, dds)
            solves += k
            if seen is None:
                groups = None
                break
            if nxt is not None and won + max(nxt.values()) != res[c][i]:
                DEF_LINE_STATS["mismatch"] += 1
            groups[seen].append((i, won, nxt))
        if groups is None:
            DEF_LINE_STATS["solves"] += solves
            DEF_LINE_STATS["secs"] += time.time() - t0
            return None
        tot = 0.0
        for g in groups.values():
            if g[0][2] is None:
                tot += sum(w[i] * won for i, won, _ in g)
                continue
            keys = set.intersection(*(set(x[2]) for x in g))
            if not keys:
                tot += sum(w[i] * (won + max(nx.values())) for i, won, nx in g)
                continue
            tot += max(sum(w[i] * (won + nx[k]) for i, won, nx in g) for k in keys)
        if first_cost is None:
            first_cost = solves - before
        v = tot / tw
        out[c] = v
        for e in same.get(c, []):
            out[e] = v
        best_line = v if best_line is None else max(best_line, v)
    DEF_LINE_STATS["solves"] += solves
    DEF_LINE_STATS["secs"] += time.time() - t0
    if not out:
        return None
    gap = avg[reps[0]] - out[reps[0]]
    for c in avg:
        if c not in out:
            out[c] = avg[c] - gap
    pimc_best = max(avg.values())
    if max(out, key=lambda c: (out[c], avg[c])) not in [c for c in avg if avg[c] >= pimc_best - 1e-9]:
        DEF_LINE_STATS["changed"] += 1
    return out


def _defence_weights(b: BoardState, seat: Seat, trick: List[Card], declarer: Seat,
                     samples, hidden) -> List[float]:
    from . import play_belief
    hidden = list(hidden)
    plays = play_belief.plays_so_far(b, trick, seat)
    lead_seat = b.tricks[0].leader if b.tricks else None
    played_by = {d: {c for who, c, _ in plays if who == d} for d in hidden}
    out = []
    for a in samples:
        w = 1.0
        for d in hidden:
            w *= play_belief.restricted_choice(plays, d, set(a[d]))[0]
        if _PLAY_LEAD and lead_seat in hidden and lead_seat != declarer:
            w *= play_belief.lead_factor(b, set(a[lead_seat]) | played_by[lead_seat])
        out.append(w)
    return out


def _defense_rollout_card(b: BoardState, seat: Seat, trick: List[Card],
                          declarer: Seat, trump: Optional[Suit],
                          legal: List[Card]) -> Optional[Card]:
    from . import defender_search
    return defender_search.best_defense(
        b, seat, trick, declarer, trump, legal, _get_dds(),
        samples=_AMU_WORLDS, time_budget=_AMU_BUDGET)


def _lead_candidates(legal: List[Card]) -> List[Card]:
    by = _by_suit(legal)
    out = []
    for s in by:
        cs = by[s]
        out.append(cs[0])
        if cs[-1] is not cs[0]:
            out.append(cs[-1])
    return out


def decide(board: BoardState, seat: Seat,
           current_trick_cards: Optional[List[Card]] = None,
           search: bool = True,
           explain: Optional[dict] = None) -> Optional[Card]:
    trick = list(current_trick_cards or [])
    b = redact(board, seat, trick)
    hand = b.hands[seat]
    if not hand.cards:
        return None
    lead_suit = trick[0].suit if trick else None
    legal = _legal(hand, lead_suit)
    if len(legal) == 1:
        _why(explain, "Forced", "Only one legal card to play.")
        return legal[0]

    trump = (board.contract.suit
             if board.contract and board.contract.suit != Suit.NOTRUMP
             else None)
    declarer = board.contract.declarer if board.contract else seat
    on_lead = not trick
    opening = on_lead and not board.tricks

    if opening:
        return _opening_lead(b, seat, explain)
    if search and board.contract is not None:
        defending = seat.is_ns() != declarer.is_ns()
        from . import signals as _sigsw
        spots_only = (not _SIGNAL_SAFE
                      or all(c.rank.value >= 6 for c in legal))
        if (defending and _sigsw.is_enabled() and lead_suit is not None
                and legal and legal[0].suit == lead_suit and spots_only):
            wi = _winning_index(trick, trump)
            if not any(_beats(c, trick[wi], lead_suit, trump) for c in legal):
                from . import signals as _sig
                _why(explain, "Signal",
                     "Following suit but unable to win this trick, so the choice "
                     "of spot is free — playing the standard signal (attitude / "
                     "count) so partner can read our holding.")
                return _sig.choose_signal_card(legal, b, seat, trick,
                                               declarer, trump)
        amc = None
        if defending and _DEF_ROLLOUT:
            amc = _defense_rollout_card(b, seat, trick, declarer, trump, legal)
            if amc is not None:
                _why(explain, "Defensive rollout",
                     "Chose the defensive card by Monte-Carlo rollout against a "
                     "realistic (no-peek) partner.")
        elif not defending or _AMU_DEFENSE:
            amc = _alphamu_card(b, seat, trick, declarer, trump, explain)
        if amc is not None and any(c.suit == amc.suit and c.rank == amc.rank
                                   for c in legal):
            return amc
    if on_lead:
        return _lead(b, seat, legal, trump, declarer, explain)
    if any(c.suit == lead_suit for c in legal):
        return _follow(b, seat, legal, trick, trump, declarer, explain)
    return _discard(b, seat, legal, trick, declarer, explain)
