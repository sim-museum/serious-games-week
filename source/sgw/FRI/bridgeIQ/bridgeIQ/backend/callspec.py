# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Callable, Dict, List, Optional, Tuple

from .models import Bid, Suit

S, H, D, C = Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS


@dataclass
class Ctx:
    system: object
    state: object = None

    def nb(self):
        from . import native_bidder
        return native_bidder


@dataclass
class Ask:
    text: str
    test: Callable[[object, Ctx], bool]


@dataclass
class Shows:
    hcp: Tuple[int, int] = (0, 37)
    lengths: Dict[Suit, Tuple[int, int]] = field(default_factory=dict)
    balanced: Optional[bool] = None
    notes: str = ""


@dataclass
class CallSpec:
    name: str
    asks: List[Ask]
    call: object
    reason: str
    shows: Optional[Callable[[object], Shows]] = None
    level: str = "beginner"
    switch: Optional[str] = None
    alert: bool = False
    calls: Optional[List[str]] = None
    shows_for: Optional[Callable[[str, object], Optional["Shows"]]] = None

    def call_keys(self) -> Optional[List[str]]:
        if callable(self.call):
            return self.calls
        if self.call == "PASS":
            return ["P"]
        lvl, suit = self.call
        return [f"{lvl}{'NT' if suit == Suit.NOTRUMP else suit.to_char()}"]

    def active(self, ctx: Ctx) -> bool:
        return self.switch is None or bool(getattr(ctx.nb(), self.switch, False))

    def make(self, e, ctx: Ctx) -> Optional[Bid]:
        nb = ctx.nb()
        if callable(self.call):
            return self.call(e, ctx)
        if self.call == "PASS":
            return nb.passb(why=self.reason.format(**_fmt(e, ctx)))
        lvl, suit = self.call
        return nb.bid(lvl, suit, alert=self.alert, why=self.reason.format(**_fmt(e, ctx)))


def _fmt(e, ctx: Ctx) -> dict:
    s = ctx.system
    lens = sorted(e.suit_lengths.values(), reverse=True)
    return {"hcp": e.hcp, "r20": e.hcp + lens[0] + lens[1], "strong": s.strong_open_min_hcp,
            "nt_lo": s.one_nt_min_hcp, "nt_hi": s.one_nt_max_hcp, "c2_lo": s.precision_two_clubs_min_hcp,
            "c2_hi": s.precision_two_clubs_max_hcp, "n2_lo": s.two_nt_min_hcp, "n2_hi": s.two_nt_max_hcp,
            "lp": sum(max(0, x - 4) for x in e.suit_lengths.values()), "ctl": e.controls}


def choose(chart: List[CallSpec], e, system, state=None) -> Tuple[Optional[CallSpec], Optional[Bid]]:
    ctx = Ctx(system, state)
    for spec in chart:
        if not spec.active(ctx):
            continue
        if all(a.test(e, ctx) for a in spec.asks):
            b = spec.make(e, ctx)
            if b is not None:
                return spec, b
    return None, None


def walk(chart: List[CallSpec], e, system, state=None, level: str = "advanced"):
    ctx = Ctx(system, state)
    out = []
    for spec in chart:
        if not spec.active(ctx):
            continue
        answers = []
        ok = True
        for a in spec.asks:
            v = bool(a.test(e, ctx))
            answers.append((a, v))
            if not v:
                ok = False
                break
        made = spec.make(e, ctx) if ok else None
        if level == "advanced" or spec.level == "beginner" or made is not None:
            out.append((spec, answers, made is not None))
        if made is not None:
            break
    return out

def _L(e, s):
    return e.suit_lengths[s]


def _nt_pts(e, ctx):
    nb = ctx.nb()
    return e.hcp + (1 if nb.PREC_NT_LEN and max(e.suit_lengths.values()) == 5 else 0)


def _solid_minor_4nt(e, ctx):
    s = ctx.system
    if not s.has("open.4nt.solid_minor"):
        return None
    for minor in (C, D):
        if (_L(e, minor) >= 8 and e.suit_hcp[minor] >= 9 and 15 <= e.hcp <= 22
                and _L(e, S) <= 3 and _L(e, H) <= 3):
            return ctx.nb().bid(4, Suit.NOTRUMP, alert=True,
                                why=f"Solid-minor 4NT: 8+ solid {minor.to_char()}, {e.hcp} HCP")
    return None


def _two_nt_ok(e, ctx):
    s, L = ctx.system, e.suit_lengths
    return (ctx.nb().PREC_2NT_OPEN and s.two_nt_min_hcp <= e.hcp <= s.two_nt_max_hcp
            and min(L.values()) >= 2 and max(L.values()) <= 6 and L[H] <= 4 and L[S] <= 4
            and sum(1 for x in L.values() if x == 2) <= 2
            and not any(L[x] == 2 and e.has_queen[x] and not e.has_ace[x] and not e.has_king[x] for x in L))


def _strong_nt_band(e, ctx):
    s = ctx.system
    return e.is_balanced and s.one_nt_min_hcp <= _nt_pts(e, ctx) <= s.one_nt_max_hcp


def _strong_5m(e, ctx):
    nb = ctx.nb()
    return ((nb.PREC_NT_5M_Q and any(_L(e, M) == 5 and e.suit_hcp.get(M, 0) >= 5 for M in (H, S)))
            or (nb.PREC_NT_5M_7 and any(_L(e, M) == 5 and e.suit_hcp.get(M, 0) >= 7 for M in (H, S))))


def _nt_shape_ok(e, ctx):
    s, nb = ctx.system, ctx.nb()
    weak_six_minor = (s.one_nt_allow_six_card_minor
                      and tuple(sorted(e.suit_lengths.values(), reverse=True)) == (6, 3, 2, 2)
                      and any(_L(e, m) == 6 and e.suit_hcp[m] < 7 for m in (C, D)))
    five_major = ((s.one_nt_allow_five_card_heart and _L(e, H) == 5 and e.distribution == (5, 3, 3, 2)
                   and nb._nt_five_major_quality_ok(s, e, H))
                  or (s.one_nt_allow_five_card_spade and _L(e, S) == 5 and e.distribution == (5, 3, 3, 2)
                      and nb._nt_five_major_quality_ok(s, e, S)))
    return e.is_balanced or e.is_semi_balanced or weak_six_minor or five_major


def _no_bad_5m(e, ctx):
    nb = ctx.nb()
    return not any(_L(e, M) == 5 and not nb._nt_five_major_quality_ok(ctx.system, e, M) for M in (H, S))


def _nt_reason(e, ctx):
    s, nb = ctx.system, ctx.nb()
    five_major = ((s.one_nt_allow_five_card_heart and _L(e, H) == 5 and e.distribution == (5, 3, 3, 2)
                   and nb._nt_five_major_quality_ok(s, e, H))
                  or (s.one_nt_allow_five_card_spade and _L(e, S) == 5 and e.distribution == (5, 3, 3, 2)
                      and nb._nt_five_major_quality_ok(s, e, S)))
    weak_six_minor = (s.one_nt_allow_six_card_minor
                      and tuple(sorted(e.suit_lengths.values(), reverse=True)) == (6, 3, 2, 2)
                      and any(_L(e, m) == 6 and e.suit_hcp[m] < 7 for m in (C, D)))
    tag = ("with 5-card major (5-3-3-2)" if five_major else
           "(incl. weak 6-minor)" if weak_six_minor else "balanced")
    return nb.bid(1, Suit.NOTRUMP, alert=True,
                  why=f"Precision: {s.one_nt_min_hcp}-{s.one_nt_max_hcp} {tag}")


def _light5332(e, ctx):
    return (ctx.nb().PREC_OPEN_11_5332 and e.hcp == 11 and e.distribution == (5, 3, 3, 2)
            and (max(_L(e, S), _L(e, H)) == 5 or e.controls >= 4))


def _one_major_strength(e, ctx):
    nb, st = ctx.nb(), ctx.state
    lens = sorted(e.suit_lengths.values(), reverse=True)
    ok = e.hcp >= 12 or (e.hcp >= 10 and e.hcp + lens[0] + lens[1] >= 20) or _light5332(e, ctx)
    passes = st is not None and st.bids and all(b.is_pass for _s, b in st.bids)
    if nb.LIGHT_OPEN and passes and len(st.bids) == 2 and e.hcp >= 10:
        ok = ok or any(_L(e, m) >= 5 and e.suit_hcp.get(m, 0) >= 3 for m in (S, H))
    if nb.LIGHT_OPEN and passes and len(st.bids) == 3 and e.hcp >= 10:
        ok = ok or e.hcp + _L(e, S) >= 15
    return ok


def _rule20_1d(e, ctx):
    lens = sorted(e.suit_lengths.values(), reverse=True)
    return e.hcp >= 12 or (e.hcp >= 10 and e.hcp + lens[0] + lens[1] >= 20)


def _sh(hcp, **kw):
    return lambda s: Shows(hcp=hcp(s) if callable(hcp) else hcp, **kw)


def preempt_shows(call: str, system) -> Optional[Shows]:
    lvl, st = int(call[0]), call[1:]
    suit = {"C": C, "D": D, "H": H, "S": S}.get(st)
    if suit is None:
        return None
    if lvl == 2:
        return Shows(hcp=(7 if suit == D else 5, 10), lengths={suit: (6, 7)}, notes="weak two")
    if lvl == 3:
        return Shows(hcp=(0, 9), lengths={suit: (7, 7)}, notes="preempt, seven cards")
    if lvl >= 4:
        return Shows(hcp=(4, 8), lengths={suit: (8, 13)}, notes="preempt, eight+ cards")
    return None


def precision_openings() -> List[CallSpec]:
    nb_flag = None
    return [
        CallSpec("4NT solid minor",
                 [Ask("Does the system play 4NT for a solid minor, and do you hold 8+ solid cards in a minor "
                      "with 15-22 HCP and at most three cards in each major?",
                      lambda e, c: _solid_minor_4nt(e, c) is not None)],
                 _solid_minor_4nt, "Solid-minor 4NT", level="advanced", calls=["4NT"],
                 shows=_sh((15, 22), notes="8+ solid minor; asks for aces")),
        CallSpec("1C on shape",
                 [Ask("14-15 HCP, unbalanced, and HCP + length points (one per card past four) at least 18?",
                      lambda e, c: (14 <= e.hcp < c.system.strong_open_min_hcp and not e.is_balanced
                                    and e.hcp + sum(max(0, x - 4) for x in e.suit_lengths.values()) >= 18))],
                 (1, C), "Precision 1C: {hcp} HCP + {lp} length points", alert=True, level="advanced",
                 switch="PREC_OPEN_SHAPE",
                 shows=_sh((14, 37), notes="strong: 16+ HCP, or 14-15 with a very shapely hand")),
        CallSpec("2NT",
                 [Ask("{n2_lo}-{n2_hi} HCP and balanced (no five-card major, no singleton, no bare Qx)?",
                      lambda e, c: e.hcp >= c.system.strong_open_min_hcp and _two_nt_ok(e, c))],
                 (2, Suit.NOTRUMP), "2NT: {hcp} HCP balanced ({n2_lo}-{n2_hi})", switch="PREC_2NT_OPEN",
                 shows=_sh(lambda s: (s.two_nt_min_hcp, s.two_nt_max_hcp), balanced=True,
                           lengths={S: (2, 4), H: (2, 4), D: (2, 6), C: (2, 6)})),
        CallSpec("1C strong",
                 [Ask("{strong}+ HCP?", lambda e, c: e.hcp >= c.system.strong_open_min_hcp),
                  Ask("Not a balanced hand in the 1NT range?", lambda e, c: not _strong_nt_band(e, c))],
                 (1, C), "Precision: {strong}+ HCP, any shape", alert=True,
                 shows=_sh(lambda s: (s.strong_open_min_hcp, 37), notes="artificial and forcing")),
        CallSpec("Gambling 3NT",
                 [Ask("A solid seven-card minor and little outside (the gambling 3NT)?",
                      lambda e, c: ((e.hcp < c.system.strong_open_min_hcp or _strong_nt_band(e, c))
                                    and c.nb()._gambling_3nt_open(e, c.system) is not None))],
                 lambda e, c: c.nb()._gambling_3nt_open(e, c.system), "Gambling 3NT", level="advanced",
                 calls=["3NT"]),
        CallSpec("Preempt",
                 [Ask("Fewer than {c2_lo} HCP?", lambda e, c: e.hcp < c.system.precision_two_clubs_min_hcp),
                  Ask("A long suit for a weak two or a preempt? (go to the preempt chart)",
                      lambda e, c: c.nb()._preempt_bid(e, c.state, c.system) is not None)],
                 lambda e, c: c.nb()._preempt_bid(e, c.state, c.system), "Preempt",
                 calls=["2D", "2H", "2S", "3C", "3D", "3H", "3S", "4C", "4D", "4H", "4S", "5C", "5D"],
                 shows_for=preempt_shows),
        CallSpec("Pass (too weak)",
                 [Ask("Fewer than 10 HCP?", lambda e, c: e.hcp < 10 and e.hcp < c.system.precision_two_clubs_min_hcp)],
                 "PASS", "", shows=_sh((0, 9))),
        CallSpec("1NT",
                 [Ask("{nt_lo}-{nt_hi} HCP (a five-card suit counts one more)?",
                      lambda e, c: c.system.one_nt_min_hcp <= _nt_pts(e, c) <= c.system.one_nt_max_hcp),
                  Ask("Balanced, or 5-3-3-2 with a five-card major the system allows, or a weak 6-3-2-2 minor?",
                      lambda e, c: _nt_shape_ok(e, c)),
                  Ask("No five-card major that is too good (or too weak) for 1NT?",
                      lambda e, c: not _strong_5m(e, c) and _no_bad_5m(e, c))],
                 _nt_reason, "Precision 1NT", alert=True, calls=["1NT"],
                 shows=_sh(lambda s: (s.one_nt_min_hcp - 1, s.one_nt_max_hcp), balanced=True,
                           lengths={S: (2, 5), H: (2, 5), D: (2, 6), C: (2, 6)},
                           notes="13 only with a five-card suit")),
        CallSpec("2NT (other)",
                 [Ask("{n2_lo}-{n2_hi} HCP, balanced or 5-3-3-2?",
                      lambda e, c: (c.system.two_nt_min_hcp <= e.hcp <= c.system.two_nt_max_hcp
                                    and (e.is_balanced or e.is_semi_balanced)))],
                 (2, Suit.NOTRUMP), "{n2_lo}-{n2_hi} balanced", level="advanced",
                 shows=_sh(lambda s: (s.two_nt_min_hcp, s.two_nt_max_hcp))),
        CallSpec("NAMYATS",
                 [Ask("Does the system play 4C / 4D as transfers to 4H / 4S, with 6-12 HCP and an 8-card major "
                      "with 5+ HCP in it?",
                      lambda e, c: (c.system.has("open.4minor.south_african_texas") and 6 <= e.hcp <= 12
                                    and any(_L(e, m) >= 8 and e.suit_hcp.get(m, 0) >= 5 for m in (S, H))))],
                 lambda e, c: next((c.nb().bid(4, C if m == H else D, alert=True,
                                               why=f"NAMYATS 4{(C if m == H else D).to_char()}: 8+ "
                                                   f"{m.to_char()}, {e.hcp} HCP")
                                    for m in (S, H) if _L(e, m) >= 8 and e.suit_hcp.get(m, 0) >= 5), None),
                 "NAMYATS", level="advanced", calls=["4C", "4D"],
                 shows_for=lambda call, sy: Shows(hcp=(6, 12), lengths={H if call == "4C" else S: (8, 13)},
                                                  notes="transfer: eight+ cards in the major above")),
        CallSpec("2C on six clubs (10+)",
                 [Ask("Six+ clubs, longer than either major, {c2_lo}-{c2_hi} HCP (from 10)?",
                      lambda e, c: (_L(e, C) >= 6 and _L(e, C) > max(_L(e, H), _L(e, S))
                                    and 10 <= e.hcp <= c.system.precision_two_clubs_max_hcp))],
                 (2, C), "Precision 2C: 6+ clubs, {hcp} HCP", alert=True, switch="PREC_OPEN_SHAPE",
                 shows=_sh(lambda s: (10, s.precision_two_clubs_max_hcp), lengths={C: (6, 13)})),
        CallSpec("1S",
                 [Ask("Opening strength: 12+ HCP, or 10-11 with the Rule of 20 (HCP + the two longest suits)?",
                      _one_major_strength),
                  Ask("Five+ spades, at least as many as hearts?",
                      lambda e, c: _L(e, S) >= 5 and _L(e, S) >= _L(e, H))],
                 (1, S), "Precision 1S: {hcp} HCP, Rule of 20 = {r20}", alert=True,
                 shows=_sh(lambda s: (10, s.one_nt_max_hcp), lengths={S: (5, 13)})),
        CallSpec("1H",
                 [Ask("Opening strength (as for 1S)?", _one_major_strength),
                  Ask("Five+ hearts?", lambda e, c: _L(e, H) >= 5)],
                 (1, H), "Precision: {c2_lo}-{nt_hi} HCP, 5+ hearts", alert=True,
                 shows=_sh(lambda s: (10, s.one_nt_max_hcp), lengths={H: (5, 13), S: (0, 6)}, notes="spades shorter than hearts")),
        CallSpec("2D three-suiter",
                 [Ask("Does the system play 2D as a three-suiter, and do you hold {c2_lo}-{c2_hi} HCP, at most "
                      "one diamond, and 3+ cards in each major with seven between them?",
                      lambda e, c: (any(k.startswith("open.2d.three_suiter") for k in c.system.raw_rules)
                                    and c.system.precision_two_clubs_min_hcp <= e.hcp
                                    <= c.system.precision_two_clubs_max_hcp
                                    and _L(e, D) <= 1 and _L(e, H) + _L(e, S) >= 7
                                    and _L(e, H) >= 3 and _L(e, S) >= 3))],
                 lambda e, c: c.nb().bid(2, D, alert=True,
                                         why=f"Precision 2♦ three-suiter: {e.hcp} HCP, majors "
                                             f"{_L(e, S)}-{_L(e, H)}, short diamond"),
                 "Precision 2D three-suiter", calls=["2D"],
                 shows=_sh(lambda s: (s.precision_two_clubs_min_hcp, s.precision_two_clubs_max_hcp),
                           lengths={D: (0, 1), S: (3, 5), H: (3, 5)})),
        CallSpec("2C long clubs",
                 [Ask("Six+ clubs and {c2_lo}-{c2_hi} HCP?",
                      lambda e, c: (_L(e, C) >= 6 and c.system.precision_two_clubs_min_hcp <= e.hcp
                                    <= c.system.precision_two_clubs_max_hcp))],
                 (2, C), "Precision: {c2_lo}-{c2_hi}, 6+ clubs", alert=True,
                 shows=_sh(lambda s: (s.precision_two_clubs_min_hcp, s.precision_two_clubs_max_hcp),
                           lengths={C: (6, 13)})),
        CallSpec("1D",
                 [Ask("At most the 1D maximum, and either two+ diamonds or an unbalanced hand?",
                      lambda e, c: (e.hcp <= c.system.one_diamond_max_hcp
                                    and (_L(e, D) >= 2 or not (e.is_balanced or e.is_semi_balanced)))),
                  Ask("12+ HCP, or 10-11 with the Rule of 20?", _rule20_1d)],
                 (1, D), "Precision 1D: {hcp} HCP, Rule of 20 = {r20}", alert=True,
                 shows=_sh(lambda s: (10, s.one_diamond_max_hcp), lengths={D: (0, 13), S: (0, 4), H: (0, 4)},
                           notes="can be short in diamonds")),
        CallSpec("1D (11-count 5-3-3-2)",
                 [Ask("At most the 1D maximum, and either two+ diamonds or an unbalanced hand?",
                      lambda e, c: (e.hcp <= c.system.one_diamond_max_hcp
                                    and (_L(e, D) >= 2 or not (e.is_balanced or e.is_semi_balanced)))),
                  Ask("11 HCP 5-3-3-2 with a five-card major or 4+ controls?", _light5332)],
                 (1, D), "Precision 1D: 11 HCP 5-3-3-2, {ctl} controls", alert=True, level="advanced",
                 switch="PREC_OPEN_11_5332"),
        CallSpec("Pass", [], "PASS", "", shows=_sh((0, 15))),
    ]


def _p1c_weak_minor_bal(e, ctx):
    nb, st = ctx.nb(), ctx.state
    if not nb.P1C_WEAK_MINOR_BAL or (st is not None and any(not b.is_pass for b in st.rho_bids)):
        return False
    for m in (D, C):
        if _L(e, m) == 5 and e.distribution == (5, 3, 3, 2) and \
                sum((e.has_ace[m], e.has_king[m], e.has_queen[m])) < 2:
            return True
    return False


def _weak_minor_reason(e, ctx):
    m = next(m for m in (D, C) if _L(e, m) == 5)
    return ctx.nb().bid(1, Suit.NOTRUMP, alert=True,
                        why=f"Precision: 8-13 HCP balanced, weak five-card {m.to_char()}")


def precision_1c_responses(system=None) -> List[CallSpec]:
    sw = True
    if system is not None:
        from . import native_bidder as nb
        sw = nb._has_switch_1c(system)
    h_call, bal_call = ((1, Suit.NOTRUMP), (1, H)) if sw else ((1, H), (1, Suit.NOTRUMP))
    h_tag = " [1C-1NT: 5+ hearts]" if sw else ""
    b_tag = " [1C-1H: balanced]" if sw else ""
    return [
        CallSpec("1D negative", [Ask("0-7 HCP?", lambda e, c: e.hcp <= 7)],
                 (1, D), "Precision: 0-7 HCP negative response to 1C", alert=True,
                 shows=_sh((0, 7), notes="artificial: says nothing about diamonds")),
        CallSpec("Five hearts", [Ask("Five+ hearts?", lambda e, c: _L(e, H) >= 5)],
                 h_call, "Precision: 8+ HCP, 5+ hearts" + h_tag, alert=True,
                 shows=_sh((8, 37), lengths={H: (5, 13)},
                           notes="1NT shows the hearts (the answers are switched)" if sw else "")),
        CallSpec("Five spades", [Ask("Five+ spades?", lambda e, c: _L(e, S) >= 5)],
                 (1, S), "Precision: 8+ HCP, 5+ spades", alert=True,
                 shows=_sh((8, 37), lengths={S: (5, 13), H: (0, 4)})),
        CallSpec("Balanced 14+", [Ask("Balanced with 14+ HCP?", lambda e, c: e.is_balanced and e.hcp >= 14)],
                 bal_call, "Precision: 8+ balanced" + b_tag, alert=True, switch=None if sw else "_NEVER",
                 shows=_sh((14, 37), balanced=True, lengths={S: (2, 4), H: (2, 4)})),
        CallSpec("Balanced, weak five-card minor",
                 [Ask("5-3-3-2 with a five-card minor holding fewer than two of the top three honours?",
                      _p1c_weak_minor_bal)],
                 lambda e, c: c.nb().bid(bal_call[0], bal_call[1], alert=True,
                                         why=f"Precision: 8-13 HCP balanced, weak five-card "
                                             f"{next(m for m in (D, C) if _L(e, m) == 5).to_char()}" + b_tag),
                 "balanced", level="advanced", switch="P1C_WEAK_MINOR_BAL",
                 calls=["1H" if sw else "1NT"], shows=_sh((8, 13), balanced=True)),
        CallSpec("Five diamonds", [Ask("Five+ diamonds?", lambda e, c: _L(e, D) >= 5)],
                 (2, D), "Precision: 8+ HCP, 5+ diamonds", alert=True,
                 shows=_sh((8, 37), lengths={D: (5, 13), H: (0, 4), S: (0, 4)})),
        CallSpec("Five clubs", [Ask("Five+ clubs?", lambda e, c: _L(e, C) >= 5)],
                 (2, C), "Precision: 8+ HCP, 5+ clubs", alert=True,
                 shows=_sh((8, 37), lengths={C: (5, 13), D: (0, 4), H: (0, 4), S: (0, 4)})),
        CallSpec("Balanced 8-13", [], bal_call, "Precision: 8-13 HCP balanced, no 5-card suit" + b_tag,
                 alert=True,
                 shows=_sh((8, 37), lengths={S: (0, 4), H: (0, 4), D: (0, 4), C: (0, 4)},
                           notes="no five-card suit (8-13 when balanced)")),
    ]


def _p1d_light(e, ctx):
    st = ctx.state
    sp, he, di = _L(e, S), _L(e, H), _L(e, D)
    return (ctx.nb().P1D_LIGHT and e.hcp <= 5 and (st is None or not st.rho_bids)
            and max(sp, he) >= 5 and ((e.hcp >= 4 and di <= 2) or (e.hcp == 3 and di <= 1)))


def _p1d_light_call(e, ctx):
    M = S if _L(e, S) >= _L(e, H) else H
    return ctx.nb().bid(1, M, why=f"1{M.to_char()}: five-card major, short diamonds ({e.hcp} HCP)")


def _p1d_jump_shift(e, ctx):
    for side in (C, H, S):
        if _L(e, side) >= 5:
            lvl = 3 if side == C else 2
            return ctx.nb().bid(lvl, side, alert=True,
                                why=f"Precision 1D-{lvl}{side.to_char()}: jump-shift, 16+ HCP + "
                                    f"5+ {side.to_char()} (GF)")
    return None


def precision_1d_responses(system=None) -> List[CallSpec]:
    return [
        CallSpec("1M on a weak five-card major",
                 [Ask("3-5 HCP, a five-card major and two or fewer diamonds (one with 3 HCP)?", _p1d_light)],
                 _p1d_light_call, "light major", level="advanced", switch="P1D_LIGHT", calls=["1H", "1S"],
                 shows=_sh((3, 5), notes="five-card major, short diamonds")),
        CallSpec("Pass", [Ask("5 HCP or fewer?", lambda e, c: e.hcp <= 5)],
                 "PASS", "Precision 1D: insufficient values", shows=_sh((0, 5))),
        CallSpec("1H", [Ask("6-18 HCP?", lambda e, c: 6 <= e.hcp <= 18),
                        Ask("Four+ hearts, at least as many as spades?",
                            lambda e, c: _L(e, H) >= 4 and _L(e, H) >= _L(e, S))],
                 (1, H), "Precision 1D: 4+ hearts, 6+ HCP", shows=_sh((6, 18), lengths={H: (4, 13)})),
        CallSpec("1S", [Ask("6-18 HCP and four+ spades?", lambda e, c: 6 <= e.hcp <= 18 and _L(e, S) >= 4)],
                 (1, S), "Precision 1D: 4+ spades, 6+ HCP",
                 shows=_sh((6, 18), lengths={S: (4, 13), H: (0, 6)}, notes="hearts shorter than spades")),
        CallSpec("2D raise", [Ask("6-10 HCP and four+ diamonds?", lambda e, c: 6 <= e.hcp <= 10 and _L(e, D) >= 4)],
                 (2, D), "Precision 1D: 6-10 raise (4+ diamonds)",
                 shows=_sh((6, 10), lengths={D: (4, 13), H: (0, 3), S: (0, 3)})),
        CallSpec("1NT", [Ask("6-10 HCP?", lambda e, c: 6 <= e.hcp <= 10)],
                 (1, Suit.NOTRUMP), "Precision 1D: 6-10 balanced",
                 shows=_sh((6, 10), lengths={H: (0, 3), S: (0, 3), D: (0, 3)},
                           notes="no four-card major")),
        CallSpec("2D constructive", [Ask("11-12 HCP, five+ diamonds and a singleton or void?",
                                         lambda e, c: 11 <= e.hcp <= 12 and _L(e, D) >= 5
                                         and (e.singletons > 0 or e.voids > 0))],
                 (2, D), "Precision 1D: 11-12 constructive raise (5+ diamonds, unbalanced)", level="advanced",
                 shows=_sh((11, 12), lengths={D: (5, 13)})),
        CallSpec("2NT invitational", [Ask("11-12 HCP?", lambda e, c: 11 <= e.hcp <= 12)],
                 (2, Suit.NOTRUMP), "Precision 1D: 11-12 invitational",
                 shows=_sh((11, 12), lengths={H: (0, 3), S: (0, 3)}, notes="no four-card major")),
        CallSpec("3D", [Ask("13-15 HCP, four+ diamonds and an unbalanced hand?",
                            lambda e, c: 13 <= e.hcp <= 15 and _L(e, D) >= 4
                            and not e.is_balanced and not e.is_semi_balanced)],
                 (3, D), "Precision 1D: 13-15 unbalanced + diamond fit",
                 shows=_sh((13, 15), lengths={D: (4, 13)})),
        CallSpec("3NT", [Ask("13-15 HCP?", lambda e, c: 13 <= e.hcp <= 15)],
                 (3, Suit.NOTRUMP), "Precision 1D: 13-15 balanced game",
                 shows=_sh((13, 15), lengths={H: (0, 3), S: (0, 3)}, notes="no four-card major")),
        CallSpec("Jump shift", [Ask("16+ HCP and a five-card club, heart or spade suit?",
                                    lambda e, c: _p1d_jump_shift(e, c) is not None)],
                 _p1d_jump_shift, "jump shift", shows=_sh((16, 37), notes="game forcing, five+ cards"),
                 calls=["3C", "2H", "2S"]),
        CallSpec("2NT (16+)", [], (2, Suit.NOTRUMP), "Precision 1D: 16+ HCP, exploring slam",
                 shows=_sh((16, 37), notes="game forcing, slam interest")),
    ]


def _t(ctx):
    return ctx.nb()._nt_response_thresholds(ctx.system)


def _ntt(system):
    from . import native_bidder
    return native_bidder._nt_response_thresholds(system)


def _weak_nt_answer(e, ctx):
    nb, sysm, t = ctx.nb(), ctx.system, _t(ctx)
    if not nb._nt_transfers(sysm):
        return None
    if e.hcp <= 7:
        if _L(e, C) >= 6 and _L(e, C) >= _L(e, D) and sysm.has("nt.minor_transfer_2s_for_clubs"):
            return nb.bid(2, S, alert=True, why="Minor-suit transfer to clubs (6+ C, weak)")
        if _L(e, D) >= 6 and sysm.has("nt.minor_transfer_3c_for_diamonds"):
            return nb.bid(3, C, alert=True, why="Minor-suit transfer to diamonds (6+ D, weak)")
        for m in (D, C):
            if _L(e, m) >= 6:
                if nb.NT1_JUMPS and sysm.has("nt.3minor_invitational"):
                    if e.hcp >= 6 and e.suit_hcp.get(m, 0) >= 4:
                        return nb.bid(3, m, why=f"3{m.to_char()}: invitational long minor ({e.hcp} HCP)")
                    return nb.passb(why=f"Pass 1NT: weak long {m.to_char()} (3{m.to_char()} would invite)")
                return nb.bid(3, m, why=f"3{m.to_char()}: preemptive 6+ minor sign-off after 1NT (0-7 HCP)")
    return nb.passb(why=f"0-{t['pass_max']} HCP, no 4cM/5cM \u2192 pass 1NT")


def _three_suiter(e, ctx):
    nb, L = ctx.nb(), e.suit_lengths
    if nb.NT1_JUMPS and ctx.system.has("nt.3major_three_suiter") and 10 <= e.hcp <= 15:
        for M in (H, S):
            if L[M] <= 1 and all(L[x] >= 4 for x in L if x != M):
                return nb.bid(3, M, alert=True, why=f"3{M.to_char()}: three-suiter, short {M.to_char()}")
    return None


def _texas(e, ctx):
    nb, sysm, t = ctx.nb(), ctx.system, _t(ctx)
    if not (sysm.has("nt.texas") or sysm.has("nt.south_african_texas")):
        return None
    if _L(e, H) >= 6 and e.hcp >= t["texas_min"]:
        return nb.bid(4, D, alert=True, why=f"Texas: 6+ hearts, {t['texas_min']}+ HCP (GF)")
    if _L(e, S) >= 6 and e.hcp >= t["texas_min"]:
        return nb.bid(4, H, alert=True, why=f"Texas: 6+ spades, {t['texas_min']}+ HCP (GF)")
    return None


def _flat_4333(e, ctx):
    t = _t(ctx)
    return (ctx.nb().FLAT_NO_STAYMAN and (_L(e, S) == 4 or _L(e, H) == 4) and e.hcp < t["quant_lo"]
            and sorted(e.suit_lengths.values()) == [3, 3, 3, 4])


def _flat_answer(e, ctx):
    nb, t = ctx.nb(), _t(ctx)
    if e.hcp <= t["invite_lo"]:
        return nb.passb(why=f"Pass 1NT: 4-3-3-3, {e.hcp} HCP (no Stayman)")
    if e.hcp <= t["invite_hi"]:
        return nb.bid(2, Suit.NOTRUMP, why=f"2NT invite: 4-3-3-3, {e.hcp} HCP (no Stayman)")
    return nb.bid(3, Suit.NOTRUMP, why=f"3NT: 4-3-3-3, {e.hcp} HCP (no Stayman)")


def _invite_answer(e, ctx):
    nb, t, sysm = ctx.nb(), _t(ctx), ctx.system
    if not (_L(e, S) >= 4 or _L(e, H) >= 4) and not sysm.has("nt.minor_transfer_3c_for_diamonds"):
        for m in (D, C):
            if _L(e, m) >= 6:
                return nb.bid(3, m, why=f"3{m.to_char()}: 6+ {m.to_char()} with invitational values ({e.hcp} HCP) "
                                        f"after partner's 1NT \u2014 better than 2NT (unbalanced shape)")
    if (e.hcp == t["invite_lo"] and sysm.one_nt_max_hcp <= 16 and not any(x >= 5 for x in e.suit_lengths.values())):
        return nb.passb(why=f"Pass {e.hcp} HCP flat vs {sysm.one_nt_max_hcp}-NT (no source)")
    if e.hcp == t["invite_hi"]:
        return nb.bid(3, Suit.NOTRUMP, why=f"3NT: {e.hcp} HCP, top of the invitational range")
    return nb.bid(2, Suit.NOTRUMP, why=f"Invitational {t['invite_lo']}-{t['invite_hi']} HCP")


def nt_responses(system=None) -> List[CallSpec]:
    return [
        CallSpec("3M three-suiter", [Ask("10-15 HCP, short in a major and four+ in each other suit?",
                                         lambda e, c: _three_suiter(e, c) is not None)],
                 _three_suiter, "three-suiter", level="advanced", calls=["3H", "3S"],
                 shows=_sh((10, 15), notes="short in the major bid, four+ in each other suit")),
        CallSpec("Weak, no five-card major",
                 [Ask("At most {nt_pass} HCP and no five-card major?",
                      lambda e, c: e.hcp <= _t(c)["pass_max"] and not e.five_card_majors
                      and c.nb()._nt_transfers(c.system))],
                 _weak_nt_answer, "Pass (or a long minor)", shows=lambda s: Shows(hcp=(0, _ntt(s)["pass_max"]), notes="pass, or a six-card minor"),
                 calls=["P", "2S", "3C", "3D"]),
        CallSpec("Stayman with 5-4 majors",
                 [Ask("Five cards in one major, four in the other, and 10+ HCP?",
                      lambda e, c: e.hcp >= 10 and ((_L(e, H) >= 5 and _L(e, S) == 4)
                                                    or (_L(e, S) >= 5 and _L(e, H) == 4)))],
                 lambda e, c: c.nb().bid(2, C, alert=True, why=f"Stayman with 5-4 majors ({e.hcp} HCP) \u2014 "
                                                                 f"Smolen 3M over 2D if no fit"),
                 "Stayman", level="advanced", calls=["2C"],
                 shows=_sh((10, 37), notes="five cards in one major, four in the other")),
        CallSpec("Texas", [Ask("A six-card major and game values (from {texas})?",
                               lambda e, c: (_L(e, H) >= 5 or _L(e, S) >= 5) and _texas(e, c) is not None)],
                 _texas, "Texas transfer to game", shows=lambda s: Shows(hcp=(_ntt(s)["texas_min"], 37), notes="six+ cards in the major, game"),
                 calls=["4D", "4H"]),
        CallSpec("Transfer to hearts", [Ask("Five+ hearts?", lambda e, c: _L(e, H) >= 5)],
                 (2, D), "Jacoby transfer to hearts", alert=True, shows=_sh((0, 37), lengths={H: (5, 13)}, notes="five+ hearts, any strength")),
        CallSpec("Transfer to spades", [Ask("Five+ spades?", lambda e, c: _L(e, S) >= 5)],
                 (2, H), "Jacoby transfer to spades", alert=True, shows=_sh((0, 37), lengths={S: (5, 13)}, notes="five+ spades, any strength")),
        CallSpec("4-3-3-3 with the major", [Ask("4-3-3-3 with a four-card major, below slam values?", _flat_4333)],
                 _flat_answer, "no Stayman", level="advanced", calls=["P", "2NT", "3NT"],
                 shows=lambda s: Shows(hcp=(0, _ntt(s)["quant_lo"] - 1), balanced=True,
                                       notes="4-3-3-3 with a four-card major")),
        CallSpec("Stayman", [Ask("A four-card major and at least invitational values ({nt_inv}+)?",
                                 lambda e, c: e.hcp >= _t(c)["invite_lo"] and (_L(e, S) == 4 or _L(e, H) == 4))],
                 (2, C), "Stayman, asks for 4cM", alert=True,
                 shows=lambda s: Shows(hcp=(_ntt(s)["invite_lo"], 37), notes="a four-card major")),
        CallSpec("Invitational", [Ask("Invitational values ({nt_inv}-{nt_inv_hi} HCP)?",
                                      lambda e, c: _t(c)["invite_lo"] <= e.hcp <= _t(c)["invite_hi"])],
                 _invite_answer, "2NT invite", shows=lambda s: Shows(hcp=(_ntt(s)["invite_lo"], _ntt(s)["invite_hi"]), notes="no four-card major"),
                 calls=["P", "2NT", "3NT", "3C", "3D"]),
        CallSpec("3NT", [Ask("Game values ({nt_game}+), below slam?",
                             lambda e, c: _t(c)["game_lo"] <= e.hcp < _t(c)["quant_lo"])],
                 (3, Suit.NOTRUMP), "To-play game in NT", shows=lambda s: Shows(hcp=(_ntt(s)["game_lo"], _ntt(s)["quant_lo"] - 1), notes="no four-card major")),
        CallSpec("4NT quantitative", [Ask("Slam interest ({nt_quant}-{nt_quant_hi} HCP)?",
                                          lambda e, c: _t(c)["quant_lo"] <= e.hcp <= _t(c)["quant_hi"])],
                 (4, Suit.NOTRUMP), "Quantitative slam invite", alert=True, shows=lambda s: Shows(hcp=(_ntt(s)["quant_lo"], _ntt(s)["quant_hi"]))),
        CallSpec("6NT", [Ask("Slam values ({nt_slam}+)?", lambda e, c: e.hcp >= _t(c)["slam_lo"])],
                 (6, Suit.NOTRUMP), "Slam values, no major fit", shows=lambda s: Shows(hcp=(_ntt(s)["slam_lo"], 37))),
        CallSpec("Pass", [], "PASS", "Below invitational values, no 4cM",
                 shows=lambda s: Shows(hcp=(0, _ntt(s)["pass_max"]))),
    ]

def _sayc_strong(e, ctx):
    nb, sysm = ctx.nb(), ctx.system
    s2 = nb._strong_two_open(e, sysm)
    if s2 is not None:
        return s2
    smin = sysm.strong_open_min_hcp
    unbal = (e.hcp >= smin - 2 and e.controls >= 5 and e.quick_tricks >= 5
             and not (e.is_balanced or e.is_semi_balanced))
    if (nb.ACOL_S2_LIMITS and e.hcp == smin - 1 and smin >= 23 and getattr(sysm, "strong_two_majors", False)
            and not (e.is_balanced or e.is_semi_balanced)):
        unbal = True
    if e.hcp >= smin or unbal:
        if nb._benjamin(sysm):
            return nb._benj_open(e)
        return nb.bid(2, C, alert=True, why=f"Strong, artificial, GF unless 2C-2D-2NT ({smin}+ HCP)")
    return None


def _sayc_nt_shape(e, ctx):
    sysm, nb = ctx.system, ctx.nb()
    five = ((sysm.one_nt_allow_five_card_heart and _L(e, H) == 5 and e.distribution == (5, 3, 3, 2)
             and nb._nt_five_major_quality_ok(sysm, e, H))
            or (sysm.one_nt_allow_five_card_spade and _L(e, S) == 5 and e.distribution == (5, 3, 3, 2)
                and nb._nt_five_major_quality_ok(sysm, e, S)))
    six = (sysm.one_nt_allow_six_card_minor and (_L(e, C) == 6 or _L(e, D) == 6)
           and e.distribution in ((6, 3, 2, 2), (6, 2, 2, 3)) and _L(e, H) < 4 and _L(e, S) < 4)
    return (e.is_balanced or e.is_semi_balanced or five or six), five, six


def _sayc_nt_hcp(e, ctx):
    sysm = ctx.system
    if (e.distribution == (5, 3, 3, 2) and e.hcp == sysm.one_nt_min_hcp - 1 and sysm.one_nt_min_hcp >= 14
            and max(_L(e, C), _L(e, D)) == 5):
        return e.hcp + 1
    return e.hcp


def _sayc_nt(e, ctx):
    nb, sysm = ctx.nb(), ctx.system
    ok, five, six = _sayc_nt_shape(e, ctx)
    if not ok:
        return None
    h = _sayc_nt_hcp(e, ctx)
    weak5 = any(_L(e, M) == 5 and not nb._nt_five_major_quality_ok(sysm, e, M) for M in (H, S))
    lo, hi = sysm.one_nt_min_hcp, sysm.one_nt_max_hcp
    if lo <= h <= hi and not weak5:
        tag = "5-3-3-2 with 5-card major" if five else "with 6-card minor" if six else "balanced"
        return nb.bid(1, Suit.NOTRUMP, why=f"{lo}-{hi} {tag}")
    if sysm.two_nt_min_hcp <= h <= sysm.two_nt_max_hcp:
        return nb.bid(2, Suit.NOTRUMP, why=f"{sysm.two_nt_min_hcp}-{sysm.two_nt_max_hcp} balanced")
    if 25 <= h <= 27:
        return nb.bid(3, Suit.NOTRUMP, why="25-27 balanced")
    return None


def _sayc_oh(e, ctx):
    nb = ctx.nb()
    if nb.SHORT_HONOUR_OPEN and e.hcp <= 12 and any(
            n == 1 and 1 <= e.suit_hcp[s_] <= 3 for s_, n in e.suit_lengths.items()):
        return e.hcp - 1
    return e.hcp


def _sayc_pearson(e, ctx):
    st = ctx.state
    fourth = st is not None and len(st.bids) == 3 and all(b.is_pass for _, b in st.bids)
    return fourth and e.hcp >= 10 and e.hcp + _L(e, S) >= 15


def _sayc_too_weak(e, ctx):
    nb, oh = ctx.nb(), _sayc_oh(e, ctx)
    lens = sorted(e.suit_lengths.values(), reverse=True)
    if oh < 12 and not nb._has_preempt(e) and oh + lens[0] + lens[1] < 20 and not _sayc_pearson(e, ctx):
        return True
    return False


def _sayc_too_weak2(e, ctx):
    oh = _sayc_oh(e, ctx)
    lens = sorted(e.suit_lengths.values(), reverse=True)
    return e.hcp < 10 or (oh < 12 and oh + lens[0] + lens[1] < 20 and not _sayc_pearson(e, ctx))


def _sayc_longest_minor(e, ctx):
    nb, sysm = ctx.nb(), ctx.system
    maj_min = getattr(sysm, "one_major_card_min", 5)
    lm = max(_L(e, C), _L(e, D))
    acol = nb.ACOL_LONG_MINOR and maj_min <= 4 and lm == 5 and max(_L(e, S), _L(e, H)) == 4
    return lm if (lm >= 6 or acol) else 0


def _sayc_acol4441(e, ctx):
    nb, sysm = ctx.nb(), ctx.system
    if nb.ACOL_4441 and getattr(sysm, "one_major_card_min", 5) <= 4 and e.distribution == (4, 4, 4, 1):
        short = next(s_ for s_, n in e.suit_lengths.items() if n == 1)
        first = {S: C, H: D, C: H, D: C}[short]
        return nb.bid(1, first, why=f"Acol 4-4-4-1, singleton {short.to_char()}: 1{first.to_char()}")
    return None


def _sayc_third_seat_major(e, ctx):
    sysm, st = ctx.system, ctx.state
    if (sysm is not None and sysm.has("open.major.five_cards_seats_1_2") and st is not None
            and len(st.bids) >= 2 and all(b.is_pass for _, b in st.bids) and max(e.suit_lengths.values()) <= 4):
        for M in (H, S):
            if _L(e, M) == 4 and e.has_king.get(M) and (e.has_ace.get(M) or e.has_queen.get(M)):
                return ctx.nb().bid(1, M, why=f"Third/fourth seat: strong four-card {M.to_char()}")
    return None


def _mm(sysm):
    return getattr(sysm, "one_major_card_min", 5)


def standard_openings(system=None) -> List[CallSpec]:
    return [
        CallSpec("Strong 2C", [Ask("{strong}+ HCP, or a strong unbalanced hand (5+ controls, 5+ quick tricks)?",
                                   lambda e, c: _sayc_strong(e, c) is not None)],
                 _sayc_strong, "Strong 2C",
                 calls=(["2C", "2D", "2H", "2S"] if system is None or getattr(system, "strong_two_majors", False)
                        or getattr(system, "strong_two_diamonds", False) or system.has("open.2d.strong")
                        or getattr(system, "benjamin", False)
                        else ["2C"]),
                 shows=lambda s: Shows(hcp=((15 if getattr(s, "strong_two_majors", False) else s.strong_open_min_hcp - 2), 37),
                                       notes="strong, artificial, forcing (Acol: strong twos)")),
        CallSpec("Notrump", [Ask("Balanced (or 5-3-3-2 / 6-3-2-2 the system allows) in a notrump range?",
                                 lambda e, c: _sayc_nt(e, c) is not None)],
                 _sayc_nt, "notrump", calls=["1NT", "2NT", "3NT"],
                 shows=lambda s: Shows(hcp=(s.one_nt_min_hcp - 1, 27), notes="balanced"),
                 shows_for=lambda call, s: Shows(hcp=(
                     (s.one_nt_min_hcp - 1, s.one_nt_max_hcp) if call == "1NT"
                     else (s.two_nt_min_hcp, s.two_nt_max_hcp) if call == "2NT"
                     else (25, 27)), notes="balanced")),
        CallSpec("Too weak", [Ask("Below the opening line: under 12 and the Rule of 20 fails (no preempt)?",
                                  _sayc_too_weak)],
                 lambda e, c: (c.nb()._gambling_3nt_open(e, c.system) or c.nb().passb(why="Insufficient values")),
                 "Insufficient values", calls=["P", "3NT"],
                 shows_for=lambda call, sy: Shows(hcp=(0, 12)) if call == "P" else None),
        CallSpec("Gambling 3NT", [Ask("A solid seven-card minor (gambling 3NT)?",
                                      lambda e, c: c.nb()._gambling_3nt_open(e, c.system) is not None)],
                 lambda e, c: c.nb()._gambling_3nt_open(e, c.system), "Gambling 3NT", level="advanced",
                 calls=["3NT"]),
        CallSpec("Preempt", [Ask("A long suit for a weak two or a preempt? (go to the preempt chart)",
                                 lambda e, c: c.nb()._preempt_bid(e, c.state, c.system) is not None)],
                 lambda e, c: c.nb()._preempt_bid(e, c.state, c.system), "Preempt",
                 calls=["2D", "2H", "2S", "3C", "3D", "3H", "3S", "4C", "4D", "4H", "4S", "5C", "5D"],
                 shows_for=preempt_shows),
        CallSpec("Pass", [Ask("Fewer than 10 HCP, or under 12 without the Rule of 20?", _sayc_too_weak2)],
                 "PASS", "", shows=_sh((0, 11))),
        CallSpec("Acol 4-4-4-1", [Ask("4-4-4-1 in a four-card-major system?",
                                      lambda e, c: _sayc_acol4441(e, c) is not None)],
                 _sayc_acol4441, "Acol 4-4-4-1", level="advanced", calls=["1C", "1D", "1H"],
                 shows=_sh((10, 21), notes="4-4-4-1")),
        CallSpec("1S", [Ask("Five+ spades (four in Acol), at least as many as hearts and the longest minor?",
                            lambda e, c: _L(e, S) >= _mm(c.system) and _L(e, S) >= _L(e, H)
                            and _L(e, S) >= _sayc_longest_minor(e, c))],
                 lambda e, c: c.nb().bid(1, S, why=f"{_mm(c.system)}+ spades"), "1S", calls=["1S"],
                 shows=lambda s: Shows(hcp=(10, 21), lengths={S: (_mm(s), 13)})),
        CallSpec("1H", [Ask("Five+ hearts (four in Acol), at least as many as the longest minor?",
                            lambda e, c: _L(e, H) >= _mm(c.system) and _L(e, H) >= _sayc_longest_minor(e, c))],
                 lambda e, c: c.nb().bid(1, H, why=f"{_mm(c.system)}+ hearts"), "1H", calls=["1H"],
                 shows=lambda s: Shows(hcp=(10, 21), lengths={H: (_mm(s), 13)})),
        CallSpec("Strong four-card major, third or fourth seat",
                 [Ask("Third or fourth seat with a four-card major headed by AK or KQ?",
                      lambda e, c: _sayc_third_seat_major(e, c) is not None)],
                 _sayc_third_seat_major, "third seat major", level="advanced", calls=["1H", "1S"],
                 shows=_sh((10, 21), notes="four-card major, third or fourth seat")),
        CallSpec("1D (longer)", [Ask("More diamonds than clubs?", lambda e, c: _L(e, D) > _L(e, C))],
                 (1, D), "Better minor", shows=_sh((10, 21), lengths={D: (3, 13)})),
        CallSpec("1C (longer)", [Ask("More clubs than diamonds?", lambda e, c: _L(e, C) > _L(e, D))],
                 (1, C), "Better minor", shows=_sh((10, 21), lengths={C: (3, 13)})),
        CallSpec("1D (4-4)", [Ask("Four-four in the minors?", lambda e, c: _L(e, C) >= 4)],
                 (1, D), "4-4 minors \u2192 1D", shows=_sh((10, 21), lengths={D: (4, 13)})),
        CallSpec("1C (3-3)", [], (1, C), "3-3 minors \u2192 1C", shows=_sh((10, 21), lengths={C: (3, 13)})),
    ]


def precision_shown(name: str, system) -> Optional[Shows]:
    for spec in precision_openings():
        if spec.name == name and spec.shows is not None:
            return spec.shows(system)
    return None


def ask_text(ask: Ask, system) -> str:
    class _E:
        hcp, suit_lengths, controls = 0, {S: 0, H: 0, D: 0, C: 0}, 0
    try:
        f = _fmt(_E, Ctx(system))
        t = Ctx(system).nb()._nt_response_thresholds(system)
        f.update(nt_pass=t["pass_max"], nt_inv=t["invite_lo"], nt_inv_hi=t["invite_hi"], nt_game=t["game_lo"],
                 nt_quant=t["quant_lo"], nt_quant_hi=t["quant_hi"], nt_slam=t["slam_lo"], texas=t["texas_min"])
        return ask.text.format(**f)
    except Exception:
        return ask.text

def plantuml(chart: List[CallSpec], system, route=None, level: str = "beginner",
             title: str = "Opening the bidding (Precision)") -> str:
    ctx = Ctx(system)
    on_route, chosen_names = {}, set()
    if route:
        for spec, answers, chosen in route:
            on_route[spec.name] = (answers, chosen)
            if chosen:
                chosen_names.add(spec.name)
    lines = ["@startuml", "skinparam defaultFontName DejaVu Sans", "skinparam shadowing false",
             "skinparam activityBackgroundColor #FFFFFF", "skinparam activityDiamondBackgroundColor #EEF3FA",
             f"title {title}", "start"]
    shown = [s for s in chart if s.active(ctx) and (level == "advanced" or s.level == "beginner"
                                                  or s.name in chosen_names)]
    depth = 0
    for spec in shown:
        call_txt = (spec.name if callable(spec.call) else
                    "Pass" if spec.call == "PASS" else f"{spec.call[0]}{spec.call[1].to_char() if spec.call[1] != Suit.NOTRUMP else 'NT'}")
        sh = spec.shows(system) if spec.shows else None
        leaf = f"**{call_txt}**"
        if sh is not None:
            leaf += f"\\n{sh.hcp[0]}-{sh.hcp[1]} HCP" + (f"\\n{sh.notes}" if sh.notes else "")
        hit = on_route.get(spec.name)
        colour = "#C8E6C9" if hit and hit[1] else ""
        if not spec.asks:
            lines.append(f"{colour}:{leaf};" if colour else f":{leaf};")
            continue
        for k, a in enumerate(spec.asks):
            q = ask_text(a, system).replace('"', "'")
            ans = None
            if hit and k < len(hit[0]):
                ans = hit[0][k][1]
            mark = " (you: yes)" if ans is True else " (you: no)" if ans is False else ""
            lines.append(f"if ({_wrap(q)}{mark}) then (yes)")
            depth += 1
        lines.append(f"{colour}:{leaf};" if colour else f":{leaf};")
        lines.append("stop")
        for _ in spec.asks:
            lines.append("else (no)")
            lines.append("endif")
        lines = _close_noops(lines)
    lines += ["stop", "@enduml"]
    return "\n".join(lines)


def _close_noops(lines):
    return lines


def _wrap(q: str, width: int = 38) -> str:
    import textwrap
    return "\\n".join(textwrap.wrap(q, width))

def call_key(b) -> str:
    if b.is_pass:
        return "P"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return f"{b.level}{'NT' if b.suit == Suit.NOTRUMP else b.suit.to_char()}"


def shown_by_call(chart: List[CallSpec], call: str, system, ctx_state=None) -> Optional[Shows]:
    ctx = Ctx(system, ctx_state)
    lo, hi, lens, any_spec = 37, 0, None, False
    for spec in chart:
        if not spec.active(ctx):
            continue
        keys = spec.call_keys()
        if keys is None:
            return None
        if call not in keys:
            continue
        sh = spec.shows_for(call, system) if spec.shows_for else (spec.shows(system) if spec.shows else None)
        if sh is None:
            return None
        any_spec = True
        lo, hi = min(lo, sh.hcp[0]), max(hi, sh.hcp[1])
        cur = {s_: sh.lengths.get(s_) for s_ in (S, H, D, C)}
        if lens is None:
            lens = {k: v for k, v in cur.items() if v is not None}
        else:
            lens = {k: (min(lens[k][0], cur[k][0]), max(lens[k][1], cur[k][1]))
                    for k in lens if cur.get(k) is not None}
    if not any_spec:
        return None
    return Shows(hcp=(lo, hi), lengths=lens or {})
