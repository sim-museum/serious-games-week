# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import re
from dataclasses import dataclass, field
from typing import List, Optional, Dict, Any

_VARIABLES = [
    'mS1', 'mS2', 'mS3', 'mS4',
    'S1', 'S2', 'S3', 'S4',
    'TP(S1)',
    'TP(C)', 'TP(D)', 'TP(H)', 'TP(S)',
    'HP~C', 'HP~D', 'HP~H', 'HP~S',
    '(>SH)', '(<SH)', '(>DC)', '(<DC)',
    'mC', 'mD', 'mH', 'mS',
    'sC', 'sD', 'sH', 'sS',
    'HP', 'LP', 'TP',
    'C', 'D', 'H', 'S',
]


@dataclass
class Atom:
    variable: str
    comparator: str
    value: float

    def __str__(self):
        v = self.value
        v_str = (str(int(v)) if v == int(v) else f"{v:g}")
        op = '=' if self.comparator == '==' else self.comparator
        return f"{self.variable} {op} {v_str}"

    def evaluate(self, ctx: Dict[str, Any]) -> Optional[bool]:
        actual = ctx.get(self.variable)
        if actual is None:
            return None
        try:
            actual = float(actual)
        except (TypeError, ValueError):
            return None
        op = self.comparator
        if op == '=' or op == '==':
            return actual == self.value
        if op == '!=':
            return actual != self.value
        if op == '>=':
            return actual >= self.value
        if op == '<=':
            return actual <= self.value
        if op == '>':
            return actual > self.value
        if op == '<':
            return actual < self.value
        return None


@dataclass
class Clause:
    atoms: List[Atom] = field(default_factory=list)

    def __str__(self):
        return ' & '.join(str(a) for a in self.atoms)

    def evaluate(self, ctx: Dict[str, Any]) -> Optional[bool]:
        saw_unknown = False
        for a in self.atoms:
            r = a.evaluate(ctx)
            if r is False:
                return False
            if r is None:
                saw_unknown = True
        return None if saw_unknown else True


@dataclass
class Dependency:
    antecedent: Clause
    consequent: Optional[Clause] = None

    def __str__(self):
        ant = str(self.antecedent)
        if self.consequent is None:
            return ant
        return f"{ant} -> {self.consequent}"

    def evaluate(self, ctx: Dict[str, Any]) -> Optional[bool]:
        a = self.antecedent.evaluate(ctx)
        if self.consequent is None:
            return a
        if a is False:
            return True
        if a is None:
            b = self.consequent.evaluate(ctx)
            return True if b is True else None
        return self.consequent.evaluate(ctx)


class ParseError(ValueError):
    pass

_VAR_RE = re.compile(
    '|'.join(re.escape(v) for v in _VARIABLES),
)
_COMPARATOR_RE = re.compile(r'(>=|<=|==|!=|=|>|<)')
_NUMBER_RE = re.compile(r'[+-]?\d+(?:\.\d+)?')


def _parse_atom(text: str) -> Atom:
    text = text.strip()
    if not text:
        raise ParseError("empty atom")
    m = _VAR_RE.match(text)
    if not m or m.start() != 0:
        raise ParseError(
            f"unknown variable at start of {text!r} — "
            f"expected one of {_VARIABLES}")
    var = m.group(0)
    rest = text[m.end():].lstrip()
    m = _COMPARATOR_RE.match(rest)
    if not m:
        raise ParseError(
            f"missing comparator after {var!r} in {text!r}")
    comp = m.group(0)
    rest = rest[m.end():].lstrip()
    m = _NUMBER_RE.match(rest)
    if not m:
        raise ParseError(
            f"missing numeric value after {comp!r} in {text!r}")
    value = float(m.group(0))
    trailing = rest[m.end():].strip()
    if trailing:
        raise ParseError(
            f"unexpected trailing text {trailing!r} in atom "
            f"{text!r}")
    return Atom(variable=var, comparator=comp, value=value)


def _parse_clause(text: str) -> Clause:
    parts = [p.strip() for p in text.split('&')]
    return Clause(atoms=[_parse_atom(p) for p in parts if p])


def parse_dependency(text: str) -> Dependency:
    text = (text or "").strip()
    if not text:
        raise ParseError("empty dependency")
    if '->' in text:
        ant, _, cons = text.partition('->')
        return Dependency(
            antecedent=_parse_clause(ant),
            consequent=_parse_clause(cons),
        )
    return Dependency(antecedent=_parse_clause(text))


def parse_dependencies(text: str) -> List[Dependency]:
    out: List[Dependency] = []
    for i, raw in enumerate((text or "").splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith('#'):
            continue
        try:
            out.append(parse_dependency(line))
        except ParseError as ex:
            raise ParseError(f"line {i}: {ex}") from ex
    return out

def hand_to_context(hand, trump: str = None) -> Dict[str, Any]:
    from .models import Suit, Rank

    suit_map = {'S': Suit.SPADES, 'H': Suit.HEARTS,
                'D': Suit.DIAMONDS, 'C': Suit.CLUBS}
    lengths: Dict[str, int] = {}
    suit_hcp: Dict[str, int] = {}
    has_ace: Dict[str, bool] = {}
    has_king: Dict[str, bool] = {}
    has_queen: Dict[str, bool] = {}

    for k, suit in suit_map.items():
        cards = hand.get_suit_cards(suit) or []
        lengths[k] = len(cards)
        suit_hcp[k] = sum(max(0, 4 - c.rank.value) for c in cards)
        has_ace[k] = any(c.rank == Rank.ACE for c in cards)
        has_king[k] = any(c.rank == Rank.KING for c in cards)
        has_queen[k] = any(c.rank == Rank.QUEEN for c in cards)

    hp = hand.hcp()
    lp = sum(max(0, l - 4) for l in lengths.values())

    def tp_for(trump_char):
        if trump_char is None or trump_char == 'NT':
            return hp + lp
        dist = 0
        for kk, l in lengths.items():
            if kk == trump_char:
                continue
            if l == 0:
                dist += 3
            elif l == 1:
                dist += 2
            elif l == 2:
                dist += 1
        return hp + lp + dist

    sorted_keys = sorted(lengths,
                         key=lambda k: (-lengths[k], k))
    s1, s2, s3, s4 = sorted_keys

    def mod_length(k):
        return lengths[k] + suit_hcp[k] / 10.0

    def stopper_score(k):
        if has_ace[k]:
            return 1.0
        if has_king[k] and lengths[k] >= 2:
            return 1.0
        if has_queen[k] and lengths[k] >= 3:
            return 0.5
        if has_king[k] or (has_queen[k] and lengths[k] >= 2):
            return -0.5
        return -1.0

    ctx: Dict[str, Any] = {
        'HP': hp,
        'LP': lp,
        'TP': tp_for(trump),
    }
    for k in ('C', 'D', 'H', 'S'):
        ctx[k] = lengths[k]
        ctx['m' + k] = mod_length(k)
        ctx['s' + k] = stopper_score(k)
        ctx['HP~' + k] = hp - suit_hcp[k]
        ctx[f'TP({k})'] = tp_for(k)
    for i, k in enumerate((s1, s2, s3, s4), start=1):
        ctx[f'S{i}'] = lengths[k]
        ctx[f'mS{i}'] = mod_length(k)
    ctx['TP(S1)'] = tp_for(s1)
    ctx['(>SH)'] = max(lengths['S'], lengths['H'])
    ctx['(<SH)'] = min(lengths['S'], lengths['H'])
    ctx['(>DC)'] = max(lengths['D'], lengths['C'])
    ctx['(<DC)'] = min(lengths['D'], lengths['C'])
    return ctx


def evaluate_dependencies(text: str, hand,
                           trump: str = None) -> List[Dict[str, Any]]:
    deps = parse_dependencies(text)
    ctx = hand_to_context(hand, trump=trump)
    return [{'line': str(d), 'result': d.evaluate(ctx)} for d in deps]
