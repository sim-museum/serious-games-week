# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import textwrap
from dataclasses import dataclass, field
from typing import Callable, List, Optional, Tuple

from .models import BoardState, Seat, Suit, Bid
from .native_bidder import evaluate_hand, HandEval

@dataclass
class Node:
    label: str
    predicate: Optional[Callable[[HandEval], bool]] = None
    yes_child: Optional["Node"] = None
    no_child: Optional["Node"] = None
    bid_label: Optional[str] = None
    commentary: str = ""

    def is_leaf(self) -> bool:
        return self.bid_label is not None

def _opening_tree_sayc(system_min_nt: int = 15,
                       system_max_nt: int = 17) -> Node:
    leaf = lambda lab, why: Node(label=lab, bid_label=lab,
                                 commentary=why)

    pass_leaf = leaf(
        "Pass",
        "Not enough strength for an opening — under ~12 HCP and no "
        "shapely hand for a preempt or weak two.")
    strong_2c = leaf(
        "2♣ (artificial)",
        "22+ HCP balanced, or unbalanced hand with 9+ playing "
        "tricks. Strong, artificial, game-forcing unless 2C-2D-2NT.")
    nt_1 = leaf(
        f"1NT",
        f"{system_min_nt}-{system_max_nt} HCP balanced — flat shape, "
        "no singleton/void, at most one 5-card suit.")
    nt_2 = leaf(
        "2NT",
        "20-21 HCP balanced — too strong for 1NT but not 2♣-strong.")
    one_major = leaf(
        "1 of major",
        "12+ HCP with 5+ cards in the major. Major suits are bid "
        "first because game in a major (10 tricks) is easier than "
        "game in a minor (11 tricks).")
    one_minor = leaf(
        "1 of minor",
        "12+ HCP with no 5-card major. Open the longer minor "
        "(diamonds with 4-4); some systems open 1♣ with 3-3.")
    weak_two = leaf(
        "Weak 2 (2♦ / 2♥ / 2♠)",
        "5-10 HCP with a 6-card suit headed by at least one of the "
        "top three honors. Preemptive — makes life hard for opps.")
    three_preempt = leaf(
        "3-level preempt",
        "5-10 HCP with a 7-card suit, decent quality. Even more "
        "preemptive than a weak two.")
    rule_of_20 = leaf(
        "1 of suit (Rule of 20)",
        "10-11 HCP with sufficient distribution: HCP + length-in-"
        "two-longest-suits ≥ 20. A light opening hand that "
        "qualifies on shape.")

    return Node(
        label="22+ HCP balanced\nor very strong hand?",
        predicate=lambda e: (
            e.hcp >= 22
            or (e.hcp >= 20 and e.controls >= 5
                and e.quick_tricks >= 5
                and not (e.is_balanced or e.is_semi_balanced))),
        yes_child=strong_2c,
        no_child=Node(
            label=f"{system_min_nt}-{system_max_nt} HCP balanced?",
            predicate=lambda e: (
                system_min_nt <= e.hcp <= system_max_nt
                and (e.is_balanced or e.is_semi_balanced)),
            yes_child=nt_1,
            no_child=Node(
                label="20-21 HCP balanced?",
                predicate=lambda e: (
                    20 <= e.hcp <= 21
                    and (e.is_balanced or e.is_semi_balanced)),
                yes_child=nt_2,
                no_child=Node(
                    label="12+ HCP with 5-card major?",
                    predicate=lambda e: (
                        e.hcp >= 12
                        and (e.suit_lengths[Suit.HEARTS] >= 5
                             or e.suit_lengths[Suit.SPADES] >= 5)),
                    yes_child=one_major,
                    no_child=Node(
                        label="12+ HCP?",
                        predicate=lambda e: e.hcp >= 12,
                        yes_child=one_minor,
                        no_child=Node(
                            label="6-card suit, 5-10 HCP\n(weak two)?",
                            predicate=lambda e: (
                                5 <= e.hcp <= 10
                                and any(e.suit_lengths[s] == 6
                                        for s in (Suit.DIAMONDS,
                                                  Suit.HEARTS,
                                                  Suit.SPADES))),
                            yes_child=weak_two,
                            no_child=Node(
                                label="7-card suit, 5-10 HCP\n(3-level preempt)?",
                                predicate=lambda e: (
                                    5 <= e.hcp <= 10
                                    and any(e.suit_lengths[s] == 7
                                            for s in Suit
                                            if s != Suit.NOTRUMP)),
                                yes_child=three_preempt,
                                no_child=Node(
                                    label="10-11 HCP +\nRule of 20?",
                                    predicate=_rule_of_20,
                                    yes_child=rule_of_20,
                                    no_child=pass_leaf))))))))


def _rule_of_20(e: HandEval) -> bool:
    if not (10 <= e.hcp <= 11):
        return False
    lens = sorted(e.suit_lengths.values(), reverse=True)
    return e.hcp + lens[0] + lens[1] >= 20


def _response_tree_sayc() -> Node:
    leaf = lambda lab, why: Node(label=lab, bid_label=lab,
                                 commentary=why)

    return Node(
        label="Did partner open 1NT?",
        predicate=lambda e: False,
        yes_child=Node(
            label="4+ card major +\n8+ HCP?",
            predicate=lambda e: (
                e.hcp >= 8
                and (e.suit_lengths[Suit.HEARTS] >= 4
                     or e.suit_lengths[Suit.SPADES] >= 4)),
            yes_child=leaf(
                "2♣ Stayman",
                "Asks 1NT opener for a 4-card major. Promises 8+ "
                "HCP (invitational+) and at least one 4-card major."),
            no_child=Node(
                label="5+ card major?",
                predicate=lambda e: (
                    e.suit_lengths[Suit.HEARTS] >= 5
                    or e.suit_lengths[Suit.SPADES] >= 5),
                yes_child=leaf(
                    "Jacoby transfer\n(2♦ for ♥ / 2♥ for ♠)",
                    "Tells partner to bid the next major up so the "
                    "stronger NT hand becomes declarer. Any HCP."),
                no_child=Node(
                    label="0-7 HCP balanced?",
                    predicate=lambda e: e.hcp <= 7 and e.is_balanced,
                    yes_child=leaf(
                        "Pass",
                        "Weak balanced hand — 1NT will play fine."),
                    no_child=leaf(
                        "Game/slam exploration",
                        "Stronger balanced or distributional — pick "
                        "from 2NT/3NT (invite/game), 4NT quant, "
                        "Texas transfers, etc.")))),
        no_child=Node(
            label="4+ in partner's major?",
            predicate=lambda e: False,
            yes_child=Node(
                label="HCP for raise?",
                predicate=lambda e: True,
                yes_child=leaf(
                    "Raise of partner's major",
                    "Simple (6-9), limit (10-12, 4-card), or "
                    "Jacoby 2NT (13+, 4-card, GF)."),
                no_child=leaf("Bid new suit",
                              "Look for better strain.")),
            no_child=leaf(
                "Bid new suit / NT response",
                "1NT (6-9 / 6-12 forcing), new suit at 1 (4+ in M, "
                "6+ HCP), or 2-of-suit (2/1 GF in modern style).")))

def walk(tree: Node, e: HandEval) -> List[Node]:
    path = [tree]
    cur = tree
    while not cur.is_leaf():
        if cur.predicate is None:
            break
        nxt = cur.yes_child if cur.predicate(e) else cur.no_child
        if nxt is None:
            break
        path.append(nxt)
        cur = nxt
    return path

def _puml_id(n: int) -> str:
    return f"N{n}"


def render_plantuml(tree: Node, highlight_path: List[Node],
                    title: str) -> str:
    def esc(label: str) -> str:
        return label.replace("\n", "\\n").replace('"', "'")

    lines: List[str] = [
        "@startuml",
        f"title {esc(title)}",
        "skinparam wrapWidth 200",
        "skinparam defaultTextAlignment center",
        "skinparam roundCorner 8",
        "",
    ]
    id_of = {}
    counter = [0]

    def _walk(node: Node):
        if id(node) in id_of:
            return
        counter[0] += 1
        id_of[id(node)] = _puml_id(counter[0])
        if not node.is_leaf():
            if node.yes_child is not None:
                _walk(node.yes_child)
            if node.no_child is not None:
                _walk(node.no_child)

    _walk(tree)
    highlighted = {id(n) for n in highlight_path}

    for node in _all_nodes(tree):
        nid = id_of[id(node)]
        label = esc(node.label)
        if node.is_leaf():
            colour = "#a8d4a0" if id(node) in highlighted else "#e8e8e8"
            lines.append(f'rectangle "{label}" as {nid} {colour}')
        else:
            colour = "#ffd87c" if id(node) in highlighted else "#fffaf0"
            lines.append(f'rectangle "{label}" as {nid} {colour}')

    lines.append("")
    for node in _all_nodes(tree):
        if node.is_leaf():
            continue
        nid = id_of[id(node)]
        if node.yes_child is not None:
            yid = id_of[id(node.yes_child)]
            on_path = (id(node) in highlighted
                       and id(node.yes_child) in highlighted)
            arrow = "-[#22aa55,thickness=3]->" if on_path else "-->"
            lines.append(f"{nid} {arrow} {yid} : Y")
        if node.no_child is not None:
            nzid = id_of[id(node.no_child)]
            on_path = (id(node) in highlighted
                       and id(node.no_child) in highlighted)
            arrow = "-[#22aa55,thickness=3]->" if on_path else "-->"
            lines.append(f"{nid} {arrow} {nzid} : N")

    lines.append("@enduml")
    return "\n".join(lines)


def _all_nodes(root: Node) -> List[Node]:
    out: List[Node] = []
    seen = set()

    def _go(n):
        if id(n) in seen:
            return
        seen.add(id(n))
        out.append(n)
        if not n.is_leaf():
            if n.yes_child is not None:
                _go(n.yes_child)
            if n.no_child is not None:
                _go(n.no_child)

    _go(root)
    return out

def flowchart_for(board: BoardState, seat: Seat, system
                  ) -> Tuple[str, str]:
    hand = board.hands.get(seat)
    if hand is None:
        return "", "Need a hand to render a flowchart."
    e = evaluate_hand(hand)

    auction = list(getattr(board, "auction", None) or [])
    title = ""
    if ((not auction or all(b.is_pass for b in auction))
            and getattr(system, "strong_open_call", "2C") == "1C"):
        from . import callspec, native_bidder as nb
        state = nb.parse_auction(seat, board.dealer, auction,
                                 vulnerability=getattr(board, "vulnerability", None))
        chart = callspec.precision_openings()
        route = callspec.walk(chart, e, system, state)
        sys_name = getattr(system, "name", "Precision")
        puml = callspec.plantuml(chart, system, route=route, level="beginner",
                                 title=f"Deciding on an Opening Bid ({sys_name})")
        spec, made = callspec.choose(chart, e, system, state)
        commentary = ""
        if spec is not None and made is not None:
            commentary = made.explanation or spec.name
            sh = spec.shows(system) if spec.shows else None
            if sh is not None:
                commentary += f". Partner may count on {sh.hcp[0]}-{sh.hcp[1]} HCP"
                if sh.lengths:
                    commentary += ", " + ", ".join(
                        f"{lo}+ {su.name.lower()}" if hi >= 13 else f"{lo}-{hi} {su.name.lower()}"
                        for su, (lo, hi) in sh.lengths.items())
                if sh.notes:
                    commentary += f" ({sh.notes})"
                commentary += "."
        return puml, commentary
    if auction and system is not None:
        from . import callspec, native_bidder as nb
        st = nb.parse_auction(seat, board.dealer, auction,
                              vulnerability=getattr(board, "vulnerability", None))
        op = st.opening_bid
        if (op is not None and op.level == 1 and op.suit == Suit.NOTRUMP and st.opener_seat == seat.partner()
                and len(st.partner_bids) == 1 and not any(not b.is_pass for b in st.rho_bids)
                and not st.my_bids and nb._nt_transfers(system)):
            chart = callspec.nt_responses(system)
            route = callspec.walk(chart, e, system, st)
            lo, hi = system.one_nt_min_hcp, system.one_nt_max_hcp
            puml = callspec.plantuml(chart, system, route=route, level="beginner",
                                     title=f"Answering partner's 1NT ({lo}-{hi})")
            spec, made = callspec.choose(chart, e, system, st)
            return puml, ((made.explanation or spec.name) if made is not None else "")
    if getattr(system, "strong_open_call", "2C") == "1C" and auction:
        from . import callspec, native_bidder as nb
        st = nb.parse_auction(seat, board.dealer, auction,
                              vulnerability=getattr(board, "vulnerability", None))
        op = st.opening_bid
        if (op is not None and op.level == 1 and op.suit in (Suit.CLUBS, Suit.DIAMONDS)
                and st.opener_seat == seat.partner() and len(st.partner_bids) == 1
                and not any(not b.is_pass for b in st.rho_bids) and not st.my_bids):
            if op.suit == Suit.CLUBS:
                chart, ttl = callspec.precision_1c_responses(system), "Answering partner's strong 1C"
            else:
                chart, ttl = callspec.precision_1d_responses(system), "Answering partner's 1D (11-15)"
            route = callspec.walk(chart, e, system, st)
            puml = callspec.plantuml(chart, system, route=route, level="beginner", title=ttl)
            spec, made = callspec.choose(chart, e, system, st)
            commentary = (made.explanation or spec.name) if made is not None else ""
            sh = spec.shows(system) if spec is not None and spec.shows else None
            if sh is not None:
                commentary += f". Partner may count on {sh.hcp[0]}-{sh.hcp[1]} HCP" + \
                    (f" ({sh.notes})" if sh.notes else "") + "."
            return puml, commentary
    if (not auction or all(b.is_pass for b in auction)) and system is not None:
        from . import callspec, native_bidder as nb
        state = nb.parse_auction(seat, board.dealer, auction,
                                 vulnerability=getattr(board, "vulnerability", None))
        chart = callspec.standard_openings(system)
        route = callspec.walk(chart, e, system, state)
        sys_name = getattr(system, "name", "system")
        puml = callspec.plantuml(chart, system, route=route, level="beginner",
                                 title=f"Deciding on an Opening Bid ({sys_name})")
        spec, made = callspec.choose(chart, e, system, state)
        return puml, ((made.explanation or spec.name) if made is not None else "")
    if not auction or all(b.is_pass for b in auction):
        nt_min = getattr(system, "one_nt_min_hcp", 15) if system else 15
        nt_max = getattr(system, "one_nt_max_hcp", 17) if system else 17
        tree = _opening_tree_sayc(nt_min, nt_max)
        sys_name = getattr(system, "name", "system")
        title = f"Deciding on an Opening Bid ({sys_name})"
    else:
        tree = _response_tree_sayc()
        title = "Responding (early-stage placeholder)"

    path = walk(tree, e)
    puml = render_plantuml(tree, path, title)
    leaf = path[-1] if path else None
    commentary = (
        leaf.commentary if (leaf is not None and leaf.commentary)
        else "")
    return puml, commentary
