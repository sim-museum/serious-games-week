# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Dict, List, Optional, Set, Tuple


@dataclass(frozen=True)
class SystemFlag:

    name: str
    enabled: bool
    value: Optional[int] = None
    raw: str = ""

    def matches(self, prefix: str) -> bool:
        return self.name == prefix or self.name.startswith(prefix + ".") \
            or self.name.startswith(prefix + "-")

@dataclass
class BiddingSystem:

    name: str
    description: str = ""

    one_nt_min_hcp: int = 15
    one_nt_max_hcp: int = 17
    one_nt_allow_five_card_heart: bool = False
    one_nt_allow_five_card_spade: bool = False
    one_nt_allow_six_card_minor: bool = False
    two_nt_min_hcp: int = 20
    two_nt_max_hcp: int = 21
    strong_open_call: str = "2C"
    strong_open_min_hcp: int = 22
    one_major_card_min: int = 5
    weak_two_diamonds: bool = True
    weak_two_majors: bool = True
    strong_two_diamonds: bool = False
    strong_two_majors: bool = False
    benjamin: bool = False
    weak_two_min_hcp: int = 6
    weak_two_max_hcp: int = 11
    one_diamond_min_hcp: int = 11
    one_diamond_max_hcp: int = 15
    precision_two_clubs_min_hcp: int = 11
    precision_two_clubs_max_hcp: int = 15
    precision_two_diamonds_shape: str = "4-4-1"

    two_over_one_min_hcp: int = 10
    one_nt_response_min_hcp: int = 6
    one_nt_response_max_hcp: int = 9
    rebid_one_nt_range: Tuple[int, int] = (12, 14)
    jump_rebid_two_nt_range: Tuple[int, int] = (18, 19)

    rkc_variant: str = "1430"

    conventions: Set[str] = field(default_factory=set)

    raw_rules: Dict[str, SystemFlag] = field(default_factory=dict)

    source_path: str = ""

    def has(self, flag: str) -> bool:
        return flag in self.conventions

    def value(self, flag: str, default: Optional[int] = None) -> Optional[int]:
        rule = self.raw_rules.get(flag)
        return rule.value if (rule is not None and rule.value is not None) else default

    def summary(self) -> str:
        return (
            f"{self.name}: 1NT={self.one_nt_min_hcp}-{self.one_nt_max_hcp}, "
            f"strong-open={self.strong_open_call} ({self.strong_open_min_hcp}+), "
            f"2/1≥{self.two_over_one_min_hcp}, RKC={self.rkc_variant}, "
            f"{len(self.conventions)} conventions enabled"
        )

def _apply_one_nt_range(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    mn = rules.get("open.1nt.min_hcp_nv") or rules.get("open.1nt.min_hcp_vul")
    mx = rules.get("open.1nt.max_hcp_nv") or rules.get("open.1nt.max_hcp_vul")
    if mn is not None and mn.value is not None:
        sys_.one_nt_min_hcp = mn.value
    if mx is not None and mx.value is not None:
        sys_.one_nt_max_hcp = mx.value


def _apply_two_nt_range(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    for key in rules:
        m = re.match(r"open\.2nt\.range-(\d+)-(\d+)$", key)
        if m and rules[key].enabled:
            sys_.two_nt_min_hcp = int(m.group(1))
            sys_.two_nt_max_hcp = int(m.group(2))
            return


def _apply_strong_open(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    if any(k.startswith("open.strong_1c") for k in rules):
        sys_.strong_open_call = "1C"
        for k in rules:
            m = re.match(r"open\.strong_1c\.min_hcp-(\d+)$", k)
            if m:
                sys_.strong_open_min_hcp = int(m.group(1))
                return
        sys_.strong_open_min_hcp = 16
    else:
        sys_.strong_open_call = "2C"
        sys_.strong_open_min_hcp = max(22, sys_.two_nt_max_hcp + 1)


def _apply_two_diamonds(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    if "open.2d.weak" in rules:
        sys_.weak_two_diamonds = True
    elif "open.2d.strong" in rules:
        sys_.weak_two_diamonds = False
        sys_.strong_two_diamonds = True
    elif "open.strong_2c.benjamin" in rules:
        sys_.weak_two_diamonds = False
        sys_.benjamin = True
    elif any(k.startswith("open.2d.three_suiter") for k in rules):
        sys_.weak_two_diamonds = False
        for k in rules:
            m = re.match(r"open\.2d\.three_suiter\.majors-(\d)-(\d)$", k)
            if m:
                sys_.precision_two_diamonds_shape = f"{m.group(1)}-{m.group(2)}-1"


def _apply_rkc(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    if os.environ.get("BIQ_CLASSIC_BW", "1") == "1" and "slam.blackwood_classic" in rules:
        sys_.rkc_variant = "classic"
        return
    for k in rules:
        if k.startswith("slam.rkc."):
            tail = k.split(".")[-1]
            if tail.endswith("1430"):
                sys_.rkc_variant = "1430"
                return
            if tail.endswith("0314"):
                sys_.rkc_variant = "0314"
                return
    for r in rules.values():
        nm = (getattr(r, "name", "") or "").lower()
        if "blackwood" in nm and "ace-ask" in nm:
            sys_.rkc_variant = "classic"
            return


def _apply_two_over_one(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    for k in rules:
        m = re.match(r"resp\.two_over_one\.min_hcp-(\d+)$", k)
        if m:
            sys_.two_over_one_min_hcp = int(m.group(1))
            return


def _apply_rebid_1nt(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    for k in rules:
        m = re.match(r"rebid\.2nt_jump\.range-(\d+)-(\d+)$", k)
        if m:
            sys_.jump_rebid_two_nt_range = (int(m.group(1)), int(m.group(2)))
    if sys_.one_nt_max_hcp <= 14:
        sys_.rebid_one_nt_range = (sys_.one_nt_max_hcp + 1,
                                   sys_.jump_rebid_two_nt_range[0] - 1)
        return
    for k in rules:
        m = re.match(r"rebid\.1nt_after_1_1\.width-(\d+)$", k)
        if m:
            width = int(m.group(1))
            sys_.rebid_one_nt_range = (12, 12 + width - 1)
            return


def _apply_major_open_card_min(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    if "open.major.five_cards" in rules \
            or "open.major.five_cards_always" in rules:
        sys_.one_major_card_min = 5
        return
    if "open.major.five_cards_seats_1_2" in rules \
            or "open.major.five_cards_unpassed" in rules:
        sys_.one_major_card_min = 5
        return
    sys_.one_major_card_min = 4


def _apply_one_nt_style(sys_: BiddingSystem, rules: Dict[str, SystemFlag]) -> None:
    sys_.one_nt_allow_five_card_heart = (
        "open.1nt.weak_five_heart" in rules
        or "open.1nt.five_heart" in rules
    )
    sys_.one_nt_allow_five_card_spade = (
        "open.1nt.weak_five_spade" in rules
        or "open.1nt.five_spade" in rules
    )
    sys_.one_nt_allow_six_card_minor = "open.1nt.weak_six_minor" in rules

_SNAPSHOT_DIR = Path(__file__).resolve().parent / "data" / "systems"


def _snapshot_path(name: str) -> Path:
    return _SNAPSHOT_DIR / f"{name}.json"


def _build_from_snapshot(name: str) -> Optional[BiddingSystem]:
    import json
    path = _snapshot_path(name)
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    rules = {key: SystemFlag(name=key, enabled=bool(on), value=value)
             for key, on, value in data.get("settings", [])}
    return _build_from_rules(name, rules, data.get("description", ""),
                             str(path))


def _build_from_rules(name: str, rules: Dict[str, SystemFlag], description: str,
                      source_path: str) -> BiddingSystem:
    enabled = {k for k, r in rules.items() if r.enabled}
    sys_ = BiddingSystem(
        name=name,
        description=description,
        conventions=enabled,
        raw_rules=rules,
        source_path=source_path,
    )
    _apply_one_nt_range(sys_, rules)
    _apply_two_nt_range(sys_, rules)
    _apply_strong_open(sys_, rules)
    _apply_two_diamonds(sys_, rules)
    _apply_rkc(sys_, rules)
    _apply_two_over_one(sys_, rules)
    _apply_rebid_1nt(sys_, rules)
    _apply_one_nt_style(sys_, rules)
    _apply_major_open_card_min(sys_, rules)
    _apply_weak_two_majors(sys_, rules)
    _synthesize_convention_aliases(sys_)
    return sys_


def _apply_weak_two_majors(sys_: BiddingSystem,
                           rules: Dict[str, SystemFlag]) -> None:
    sys_.weak_two_majors = "open.2major.weak" in rules
    sys_.strong_two_majors = "open.2major.strong" in rules


def _synthesize_convention_aliases(sys_: BiddingSystem) -> None:
    if "resp.major.2nt_four_card_gf" in sys_.conventions \
            or "resp.major.2nt_j2nt" in sys_.conventions:
        sys_.conventions.add("resp.major.jacoby_2nt")

def _fallback_sayc() -> BiddingSystem:
    return BiddingSystem(
        name="SAYC",
        description="Standard American Yellow Card (built-in fallback)",
        one_nt_min_hcp=15, one_nt_max_hcp=17,
        two_nt_min_hcp=20, two_nt_max_hcp=21,
        strong_open_call="2C", strong_open_min_hcp=22,
        weak_two_diamonds=True, weak_two_majors=True,
        weak_two_min_hcp=6, weak_two_max_hcp=11,
        two_over_one_min_hcp=10,
        rebid_one_nt_range=(12, 14),
        jump_rebid_two_nt_range=(18, 19),
        rkc_variant="1430",
        conventions=set(_FALLBACK_SAYC_CONVENTIONS),
    )


def _fallback_precision90m() -> BiddingSystem:
    return BiddingSystem(
        name="Precision90M",
        description="Precision Club 90 modern (built-in fallback)",
        one_nt_min_hcp=14, one_nt_max_hcp=16,
        two_nt_min_hcp=20, two_nt_max_hcp=21,
        strong_open_call="1C", strong_open_min_hcp=16,
        weak_two_diamonds=False, weak_two_majors=True,
        weak_two_min_hcp=6, weak_two_max_hcp=11,
        one_diamond_min_hcp=11, one_diamond_max_hcp=15,
        precision_two_clubs_min_hcp=11, precision_two_clubs_max_hcp=15,
        precision_two_diamonds_shape="4-4-1",
        two_over_one_min_hcp=10,
        rebid_one_nt_range=(12, 14),
        jump_rebid_two_nt_range=(18, 19),
        rkc_variant="1430",
        conventions=set(_FALLBACK_PRECISION_CONVENTIONS),
    )


def _fallback_two_over_one() -> BiddingSystem:
    s = _fallback_sayc()
    s.name = "TwoOverOne"
    s.description = "2/1 game forcing (built-in fallback)"
    s.two_over_one_min_hcp = 11
    return s


def _fallback_acol() -> BiddingSystem:
    s = _fallback_sayc()
    s.name = "StandardAcol"
    s.description = "standard Acol (built-in fallback)"
    s.one_nt_min_hcp = 12
    s.one_nt_max_hcp = 14
    s.one_major_card_min = 4
    s.two_over_one_min_hcp = 9
    return s


def _fallback_standard_french() -> BiddingSystem:
    s = _fallback_sayc()
    s.name = "StandardFrench"
    s.description = "modern Standard French (built-in fallback)"
    return s

_FALLBACK_SAYC_CONVENTIONS = {
    "nt.stayman", "nt.transfers.always",
    "nt.texas",
    "resp.major.splinters", "resp.major.truscott_2nt", "resp.major.jacoby_2nt",
    "resp.strong_2c.2d_negative",
    "comp.negative_double.through-2S",
    "gen.new_minor_forcing", "gen.fourth_suit_forcing",
    "def.michaels", "def.unusual_nt", "def.1nt.landy",
    "def.weak_jump_overcalls.all_suits",
    "slam.rkc.1430", "slam.gerber",
    "open.2nt.range-20-21",
    "open.2major.weak", "open.2d.weak",
}


_FALLBACK_PRECISION_CONVENTIONS = (_FALLBACK_SAYC_CONVENTIONS | {
    "open.strong_1c.min_hcp-16",
    "resp.strong_1c.switch_1h_1nt",
    "open.2d.three_suiter.majors-4-3",
    "def.strong_1c.double_majors",
}) - {"resp.strong_2c.2d_negative", "open.2d.weak"}


_CATALOG: List[Tuple[str, str, "callable"]] = [
    ("SAYC",            "A-SAYC-I", _fallback_sayc),
    ("TwoOverOne",      "A-2-1-A",  _fallback_two_over_one),
    ("StandardAcol",    "B-ACL-S",  _fallback_acol),
    ("StandardFrench",  "F-FRA-M",  _fallback_standard_french),
    ("Precision90M",    "P-P90M-A", _fallback_precision90m),
    ("Rival",        "W-RIVAL",    _fallback_standard_french),
]

_ALIASES = {
    "Precision": "Precision90M",
    "Precision Club": "Precision90M",
    "Precision Club 90 modern": "Precision90M",
    "Precision - Modern Precision": "Precision90M",
    "Modern Precision": "Precision90M",
    "Standard American": "SAYC",
    "Std. Amer.": "SAYC",
    "2/1": "TwoOverOne",
    "SEF": "StandardFrench",
    "ACOL": "StandardAcol",
    "Acol": "StandardAcol",
    "La Majeure 5eme": "StandardFrench",
    "La Majeure Cinquieme": "StandardFrench",
}


_SYSTEM_CACHE: Dict[str, BiddingSystem] = {}

DISPLAY_NAMES = {"Precision90M": "Precision",
                 "Rival": "Standard French (robot settings)"}
FULL_NAMES = {"Precision90M": "Precision - Modern Precision"}
_DISPLAY_SUBS = [
    ("Precision90M — Precision Club 90 modern", "Precision"),
    ("Precision90M - Precision Club 90 modern", "Precision"),
    ("Precision Club 90 modern", "Precision"),
    ("Precision90M", "Precision"),
]


def display_name(name: str) -> str:
    return DISPLAY_NAMES.get(name, name)


def full_name(name: str) -> str:
    if name in FULL_NAMES:
        return FULL_NAMES[name]
    try:
        desc = get_system(name).description
    except Exception:
        desc = ""
    return f"{name} — {desc}" if desc else name


def display_text(text):
    if not isinstance(text, str) or "Precision" not in text:
        return text
    for old, new in _DISPLAY_SUBS:
        if old in text:
            text = text.replace(old, new)
    return text


def list_systems() -> List[str]:
    return [name for name, _, _ in _CATALOG]


def system_name_for_refprog_code(code: str) -> Optional[str]:
    if not code:
        return None
    key = str(code).strip().upper()
    for name, code_, _ in _CATALOG:
        if code_.upper() == key:
            return name
    if key in _ALIASES:
        return _ALIASES[key]
    if "SAYC" in key:
        return "SAYC"
    if "2-1" in key or "2/1" in key or "TWO" in key:
        return "TwoOverOne"
    if "ACL" in key or "ACOL" in key:
        return "StandardAcol"
    if "FRA" in key or "FRENCH" in key:
        return "StandardFrench"
    if key.startswith("P-") or "P90" in key or "PREC" in key:
        return "Precision90M"
    return None


def get_system(name: str) -> BiddingSystem:
    canonical = _ALIASES.get(name, name)
    if canonical in _SYSTEM_CACHE:
        return _SYSTEM_CACHE[canonical]

    for cname, fname, fallback in _CATALOG:
        if cname == canonical:
            sys_ = _build_from_snapshot(cname) or fallback()
            _SYSTEM_CACHE[cname] = sys_
            return sys_

    return get_system("SAYC")
