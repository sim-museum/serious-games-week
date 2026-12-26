# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from dataclasses import dataclass, field
from typing import List, Optional, Set

from backend.models import Seat, Suit, Rank, Contract, BoardState

from ui.teaching_view import (
    SUIT_ROWS, known_layout, side_top_tricks, suit_loser_ranks,
    winners_in_hand, losing_trick_count, holdup_rule_of_seven, danger_info,
    finesse_hints, boss_rank, _holder_of, split_odds,
)


@dataclass
class PlanStep:
    kind: str
    text: str
    suit: Optional[Suit] = None


@dataclass
class WholeDealPlan:
    perspective: str
    target: int
    trump: Optional[Suit] = None
    top_tricks: Optional[int] = None
    losers: Optional[int] = None
    steps: List[PlanStep] = field(default_factory=list)

    def headline(self) -> str:
        if self.perspective == "declarer":
            bits = [f"need {self.target}"]
            if self.top_tricks is not None:
                bits.append(f"{self.top_tricks} on top")
            if self.losers is not None:
                bits.append(f"~{self.losers} losers")
            return "Declarer plan — " + ", ".join(bits) + "."
        return f"Defenders' plan — need {self.target} tricks to beat it."


def _combined_losers(declarer, dummy, visible, layout) -> Optional[int]:
    rem = layout["rem_ranks"]
    total = 0
    seen = False
    for su in SUIT_ROWS:
        holds = [layout["known"][hs][su] for hs in (declarer, dummy)
                 if hs is not None and hs in visible]
        if not holds:
            continue
        seen = True
        longer = max(holds, key=len)
        total += len(suit_loser_ranks(longer, rem[su])
                     - winners_in_hand(longer, rem[su]))
    return total if seen else None


def _longest_combined_suit(declarer, dummy, layout):
    best, best_len = None, 0
    for su in SUIT_ROWS:
        n = len(layout["known"][declarer][su]) + len(layout["known"][dummy][su])
        if n > best_len:
            best, best_len = su, n
    return best, best_len


def _declarer_steps(board, contract, declarer, dummy, visible, layout, trump):
    steps: List[PlanStep] = []
    rem = layout["rem_ranks"]

    if trump is None:
        steps.append(PlanStep(
            "count", "No-trump: count sure winners, then build the rest in "
            "your longest combined suit before cashing."))
        su, n = _longest_combined_suit(declarer, dummy, layout)
        if su is not None and n >= 6:
            steps.append(PlanStep(
                "establish", f"Develop {su.symbol()} ({n} together) for length "
                f"tricks — knock out the high cards while you hold entries.",
                suit=su))
        hu = holdup_rule_of_seven(board, contract, declarer, dummy, visible, layout)
        if hu is not None and hu["n_total"] > 0:
            steps.append(PlanStep(
                "holdup", f"Hold up {hu['suit'].symbol()}A (Rule of 7: duck "
                f"{hu['n_total']}, {hu['remaining']} to go) to cut the defence's "
                f"link.", suit=hu["suit"]))
    else:
        held = (len(layout["known"][declarer][trump]) +
                len(layout["known"][dummy][trump]))
        out = max(0, len(rem[trump]) - held)
        boss_t = boss_rank(rem, trump)
        holder = _holder_of(layout, trump, boss_t, visible)
        opp_has_master = (boss_t is not None and holder is not None
                          and holder not in (declarer, dummy))
        if opp_has_master:
            steps.append(PlanStep(
                "draw_trumps", f"An opponent holds the master trump "
                f"({trump.symbol()}{boss_t.to_char()}) — keep trump control; "
                f"don't blindly draw all {out}.", suit=trump))
        else:
            odds = split_odds(out) if out else None
            tail = (f" — {odds[0][0]} likely ({odds[0][1]}%)"
                    if odds else "")
            steps.append(PlanStep(
                "draw_trumps", f"Shall I draw trumps? {out} out{tail}. Draw "
                f"them unless you need a ruff or an entry first.", suit=trump))
        su, n = _longest_combined_suit(declarer, dummy, layout)
        if su is not None and su != trump and n >= 7:
            steps.append(PlanStep(
                "establish", f"Side length in {su.symbol()} ({n}) — set it up "
                f"and use trumps as entries/ruffs.", suit=su))

    dgr = None
    try:
        dgr = danger_info(board, contract, declarer, visible, layout, {})
    except Exception:
        dgr = None
    if dgr is not None:
        ds = dgr["seat"].to_char()
        if dgr.get("mode") == "ruff":
            steps.append(PlanStep(
                "danger", f"Danger: {ds} is void in {dgr['threat'].symbol()} "
                f"and can ruff — draw trumps before conceding the lead."))
        else:
            steps.append(PlanStep(
                "danger", f"Keep {ds} off lead (can run "
                f"{dgr['threat'].symbol()}); don't finesse into {ds}."))

    for h in finesse_hints(declarer, dummy, visible, layout):
        steps.append(PlanStep("finesse", h))

    entries = []
    for hand_seat, tag in ((declarer, "your hand"), (dummy, "dummy")):
        suits = [su.symbol() for su in SUIT_ROWS
                 if (b := boss_rank(rem, su)) is not None
                 and b in layout["known"][hand_seat][su]]
        if suits:
            entries.append(f"{tag}: {''.join(suits)}")
    if entries:
        steps.append(PlanStep("entry", "Sure entries — " + "; ".join(entries) +
                              ". Cash from the short hand first."))
    return steps


def _defender_steps(board, contract, seat, dummy, visible, layout, trump,
                    set_target):
    steps: List[PlanStep] = []
    dummy_seen = dummy is not None and dummy in visible
    if trump is None:
        steps.append(PlanStep(
            "lead_philosophy", "Defending no-trump: establish your (or "
            "partner's) longest suit — fourth-best from length, top of a "
            "sequence. Count declarer's tricks and hold up your stoppers."))
    else:
        steps.append(PlanStep(
            "lead_philosophy", "Defending a suit contract: cash or set up "
            "winners before they're discarded; consider a forcing lead or a "
            "ruff. Lead trumps if declarer is cross-ruffing."))
    if dummy_seen:
        long_dummy = max(SUIT_ROWS, key=lambda su: len(layout["known"][dummy][su]))
        if len(layout["known"][dummy][long_dummy]) >= 5:
            steps.append(PlanStep(
                "establish", f"Dummy's long suit is {long_dummy.symbol()} "
                f"({len(layout['known'][dummy][long_dummy])}) — attack entries "
                f"or force it before that suit runs.", suit=long_dummy))
    steps.append(PlanStep(
        "count", f"You need {set_target} tricks to set it — count partner's "
        f"likely cards from the bidding and signals; signal honestly to share "
        f"the count."))
    return steps


def whole_deal_plan(board: BoardState, seat: Optional[Seat],
                    declarer: Optional[Seat], dummy: Optional[Seat],
                    contract: Optional[Contract], visible: Set[Seat],
                    layout=None) -> Optional[WholeDealPlan]:
    if contract is None or declarer is None:
        return None
    visible = set(visible or set())
    if layout is None:
        layout = known_layout(board, visible)
    trump = contract.suit if contract.suit != Suit.NOTRUMP else None
    target = contract.target_tricks()

    declarer_side = (seat is None) or (seat.is_ns() == declarer.is_ns())
    if declarer_side:
        if dummy is None or declarer not in visible or dummy not in visible:
            return None
        plan = WholeDealPlan(
            perspective="declarer", target=target, trump=trump,
            top_tricks=side_top_tricks(board, (declarer, dummy), visible, layout),
            losers=_combined_losers(declarer, dummy, visible, layout),
            steps=_declarer_steps(board, contract, declarer, dummy, visible,
                                  layout, trump))
        return plan

    if seat is not None and seat not in visible:
        return None
    set_target = 14 - target
    return WholeDealPlan(
        perspective="defender", target=set_target, trump=trump,
        steps=_defender_steps(board, contract, seat, dummy, visible, layout,
                              trump, set_target))


def render_whole_deal_plan(plan: Optional[WholeDealPlan], html: bool = False
                           ) -> str:
    if plan is None:
        return ""
    sep = "<br>" if html else "\n"
    head = f"<b>{plan.headline()}</b>" if html else plan.headline()
    lines = [head]
    for i, st in enumerate(plan.steps, 1):
        lines.append(f"{i}. {st.text}")
    return sep.join(lines)
