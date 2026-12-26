# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from dataclasses import dataclass, field
from typing import List, Optional

from .models import Bid, Card, Seat, Suit, Contract


@dataclass
class Explanation:
    title: str = ""
    subtitle: str = ""
    headline: str = ""
    points: List[str] = field(default_factory=list)
    citation: str = ""
    note: str = ""


_SEAT_NAME = {
    Seat.NORTH: "North", Seat.EAST: "East",
    Seat.SOUTH: "South", Seat.WEST: "West",
}

_KNOWN_CONVENTIONS = [
    "Roman Key Card", "RKCB", "RKC", "Jacoby 2NT", "Jacoby transfer",
    "Texas transfer", "Garbage Stayman", "Stayman", "Smolen", "Lebensohl",
    "Gerber", "Blackwood", "Splinter", "Michaels", "Unusual NT",
    "Drury", "Negative double", "Takeout double", "Quantitative",
    "weak two", "Weak two", "preempt", "cuebid", "cue-bid", "transfer",
]


def _citation_from_text(text: str) -> str:
    if not text:
        return ""
    low = text.lower()
    for name in _KNOWN_CONVENTIONS:
        if name.lower() in low:
            return name
    return ""

def explain_bid(bid: Bid,
                auction_before: List[Bid],
                seat: Seat,
                dealer: Seat,
                system,
                engine_who: str = "") -> Explanation:
    ex = Explanation()
    ex.title = f"{_SEAT_NAME[seat]} bids {bid.symbol()}"
    sysname = getattr(system, "name", "") if system is not None else ""
    ex.subtitle = f"Bidding system: {sysname}" if sysname else ""

    points = length = help_ = ""
    artificial = False
    if system is not None:
        try:
            from .bid_descriptions import describe_bid
            points, length, help_, artificial = describe_bid(
                bid, list(auction_before), seat, dealer, system)
        except Exception:
            pass

    why = (getattr(bid, "explanation", "") or "").strip()

    ex.headline = why or (help_ or "Natural call.")

    sys_label = sysname or "this system"
    if help_ and help_.strip() and help_.strip() != ex.headline:
        ex.points.append(f"In {sys_label}, this call means: {help_}.")
    rng = ""
    if points:
        rng = f"Shows about {points} HCP"
        if length:
            rng += f", {length}"
    elif length:
        rng = length
    if rng:
        ex.points.append(rng + ".")
    if artificial or getattr(bid, "alert", False):
        ex.points.append(
            "Conventional / alertable call — it carries an agreed message "
            "rather than naturally showing the named denomination.")
    if why and (help_ or points):
        ex.points.append(
            "The system constraints above are WHAT the call shows; the "
            "headline is WHY biq chose it from the available calls.")

    ex.citation = (_citation_from_text(why)
                   or _citation_from_text(help_))
    ex.note = _engine_note(engine_who, bidding=True)
    return ex

def _beats(card: Card, other: Card, led: Suit, trump: Optional[Suit]) -> bool:
    c_tr = trump is not None and card.suit == trump
    o_tr = trump is not None and other.suit == trump
    if c_tr != o_tr:
        return c_tr
    if c_tr and o_tr:
        return card.rank < other.rank
    if card.suit == led and other.suit != led:
        return True
    if card.suit != led and other.suit == led:
        return False
    if card.suit == led and other.suit == led:
        return card.rank < other.rank
    return False


def _winning_index(trick: List[Card], trump: Optional[Suit]) -> int:
    if not trick:
        return 0
    led = trick[0].suit
    best = 0
    for i in range(1, len(trick)):
        if _beats(trick[i], trick[best], led, trump):
            best = i
    return best


def explain_card(card: Card,
                 seat: Seat,
                 trick_before: List[Card],
                 leader: Seat,
                 contract: Optional[Contract],
                 is_opening_lead: bool,
                 engine_who: str = "",
                 engine_reason: str = "",
                 engine_tag: str = "") -> Explanation:
    recon = _reconstruct_card(card, seat, trick_before, leader, contract,
                              is_opening_lead, engine_who)
    if not engine_reason:
        return recon

    ex = Explanation()
    ex.title = recon.title
    ex.subtitle = recon.subtitle
    ex.headline = engine_reason
    ex.citation = engine_tag or "biq's line"
    if engine_tag in ("Alpha-mu search", "Monte-Carlo + DDS") and recon.headline:
        ex.points.append(f"In technique terms: {recon.headline}")
        ex.points.extend(recon.points)
    ex.note = _engine_note(engine_who, bidding=False)
    return ex


def _reconstruct_card(card: Card,
                      seat: Seat,
                      trick_before: List[Card],
                      leader: Seat,
                      contract: Optional[Contract],
                      is_opening_lead: bool,
                      engine_who: str = "") -> Explanation:
    ex = Explanation()
    ex.title = f"{_SEAT_NAME[seat]} plays {card.symbol()}"

    trump = None
    declarer = seat
    if contract is not None:
        if contract.suit != Suit.NOTRUMP:
            trump = contract.suit
        declarer = contract.declarer
        ex.subtitle = (f"Contract: {contract.to_str()} "
                       f"by {_SEAT_NAME[declarer]}")

    defender = seat.is_ns() != declarer.is_ns()
    role = "defending" if defender else "for the declaring side"

    if is_opening_lead:
        ex.headline = "Opening lead."
        ex.points.append(
            "biq picks the opening lead from standard lead tables — top of a "
            "sequence, fourth-best from a long suit, the unbid-suit guides, "
            "etc. — chosen before seeing any concealed hand.")
        ex.citation = "Opening-lead conventions"
        ex.note = _engine_note(engine_who, bidding=False)
        return ex

    on_lead = not trick_before
    if on_lead:
        ex.headline = f"Leading to the trick ({role})."
        if not defender:
            ex.points.append(
                "Declarer leads to advance the plan for the contract — "
                "drawing trumps, establishing a long suit, or taking a "
                "marked finesse, as the position calls for.")
        else:
            ex.points.append(
                "On lead as a defender, biq continues the defence — often "
                "returning partner's suit or leading through declarer's "
                "strength toward partner's.")
        ex.citation = "Card-play technique"
        ex.note = _engine_note(engine_who, bidding=False)
        return ex

    led = trick_before[0].suit
    following = card.suit == led
    win_idx = _winning_index(trick_before, trump)
    winner_seat = Seat((leader.value + win_idx) % 4)
    partner_winning = winner_seat.is_ns() == seat.is_ns()
    now_winning = _beats(card, trick_before[win_idx], led, trump)
    pos = len(trick_before) + 1
    pos_name = {2: "second hand", 3: "third hand", 4: "fourth hand"}.get(pos, "")
    winning_card = trick_before[win_idx]

    if not following:
        if trump is not None and card.suit == trump:
            ex.headline = "Ruffing — out of the led suit, trumping in to win."
            ex.points.append(
                f"Could not follow {led.symbol()}, so biq plays a trump to "
                "win or contest the trick.")
            ex.citation = "Ruff"
        else:
            ex.headline = f"Discarding — void of, or out of, {led.symbol()}."
            ex.points.append(
                "Unable to follow and not ruffing, biq throws from another "
                "suit, keeping its winners and guards intact.")
            if defender:
                ex.points.append(
                    "A defender's discard also carries a signal to partner "
                    "(standard attitude / suit-preference carding).")
            ex.citation = "Discard"
        ex.note = _engine_note(engine_who, bidding=False)
        return ex

    if now_winning:
        if pos == 4:
            ex.headline = "Winning the trick as cheaply as it can (last hand)."
            ex.points.append(
                "Last to play and able to win, biq takes the trick with the "
                "cheapest card that does the job.")
        elif partner_winning:
            ex.headline = "Overtaking — going past partner's winner deliberately."
            ex.points.append(
                "biq plays higher than partner's card on purpose, usually to "
                "keep the lead in the right hand or to unblock a suit.")
        else:
            ex.headline = "Playing high to win or contest the trick."
            ex.points.append(
                f"biq beats {winning_card.symbol()} to try to win the trick.")
        ex.citation = "Card-play technique"
    else:
        if partner_winning:
            ex.headline = "Partner is winning — no need to spend a high card."
            ex.points.append(
                f"{_SEAT_NAME[winner_seat]} (partner) already holds the "
                f"trick with {winning_card.symbol()}, so biq plays low and "
                "keeps its higher cards.")
            if defender:
                ex.points.append(
                    "Among equal spot-cards biq plays the standard "
                    "attitude / count signal for partner.")
        elif pos == 2:
            ex.headline = "Second hand low — keeping high cards for later."
            ex.points.append(
                "An opponent led; with nothing to gain by rising, biq follows "
                "low and saves its honours for when they matter (the classic "
                "'second hand low' guideline).")
        else:
            ex.headline = f"Cannot beat {winning_card.symbol()} — following low."
            ex.points.append(
                "biq cannot win this trick, so it follows with a low card and "
                "preserves its higher ones.")
            if defender:
                ex.points.append(
                    "The exact spot also carries biq's standard signal to "
                    "partner.")
        ex.citation = "Card-play technique"

    if pos_name and pos != 4:
        ex.subtitle = (ex.subtitle + f"  ·  {pos_name} to play"
                       if ex.subtitle else f"{pos_name.capitalize()} to play")
    ex.note = _engine_note(engine_who, bidding=False)
    return ex


def _engine_note(engine_who: str, *, bidding: bool) -> str:
    who = (engine_who or "").lower()
    if bidding:
        if not who:
            return ""
        return ("Chosen by biq's rule-based bidder; the reason above is the "
                "exact rule that fired.")
    if "no-peek" in who or "alpha" in who or "amu" in who:
        return ("Chosen by biq's no-peek engine (alpha-mu search over sampled "
                "layouts) — it never sees the concealed cards.")
    if "mc" in who or "monte" in who or "dds" in who:
        return ("Chosen by biq's Monte-Carlo + double-dummy card-play engine.")
    if who:
        return f"Chosen by biq's card-play engine ({engine_who})."
    return ""
