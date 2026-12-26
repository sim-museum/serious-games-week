# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from dataclasses import dataclass, field
from typing import List, Optional, Tuple
from enum import Enum

from .models import Seat, Vulnerability, Contract


class ScoringType(Enum):
    RUBBER = "Rubber"
    CHICAGO = "Chicago"
    PAIRS = "Pairs"
    TEAMS = "Teams"


@dataclass
class BoardResult:
    board_number: int
    pavlicek_id: str
    dealer: Seat
    vulnerability: Vulnerability
    contract: Optional[Contract]
    declarer: Optional[Seat]
    tricks_made: int
    ns_score: int
    ew_score: int
    matchpoints: Optional[float] = None
    imps: Optional[int] = None
    notes: str = ""
    ns_bidding_system: str = "BEN-NN"
    ew_bidding_system: str = "BEN-NN"
    board_run: object = None

IMP_TABLE = [
    (20, 0), (50, 1), (90, 2), (130, 3), (170, 4),
    (220, 5), (270, 6), (320, 7), (370, 8), (430, 9),
    (500, 10), (600, 11), (750, 12), (900, 13), (1100, 14),
    (1300, 15), (1500, 16), (1750, 17), (2000, 18), (2250, 19),
    (2500, 20), (3000, 21), (3500, 22), (4000, 23), (float('inf'), 24)
]


def diff_to_imps(diff: int) -> int:
    abs_diff = abs(diff)
    for threshold, imps in IMP_TABLE:
        if abs_diff < threshold:
            return imps if diff >= 0 else -imps
    return 24 if diff >= 0 else -24


def calculate_contract_score(contract: Contract, tricks_made: int,
                            vulnerable: bool) -> int:
    level = contract.level
    suit = contract.suit
    target = 6 + level
    result = tricks_made - target

    if result < 0:
        undertricks = -result
        if contract.redoubled:
            if vulnerable:
                return -(400 + 600 * (undertricks - 1)) if undertricks > 0 else 0
            else:
                score = 0
                for i in range(undertricks):
                    if i == 0:
                        score += 200
                    elif i < 3:
                        score += 400
                    else:
                        score += 600
                return -score
        elif contract.doubled:
            if vulnerable:
                return -(200 + 300 * (undertricks - 1)) if undertricks > 0 else 0
            else:
                score = 0
                for i in range(undertricks):
                    if i == 0:
                        score += 100
                    elif i < 3:
                        score += 200
                    else:
                        score += 300
                return -score
        else:
            return -50 * undertricks if not vulnerable else -100 * undertricks

    from .models import Suit
    if suit == Suit.NOTRUMP:
        trick_score = 40 + 30 * (level - 1)
    elif suit in (Suit.SPADES, Suit.HEARTS):
        trick_score = 30 * level
    else:
        trick_score = 20 * level

    if contract.doubled:
        trick_score *= 2
    if contract.redoubled:
        trick_score *= 4

    score = trick_score

    if trick_score >= 100:
        score += 500 if vulnerable else 300
    else:
        score += 50

    if level == 6:
        score += 750 if vulnerable else 500
    elif level == 7:
        score += 1500 if vulnerable else 1000

    if contract.doubled:
        score += 50
    if contract.redoubled:
        score += 100

    if result > 0:
        if contract.redoubled:
            score += result * (400 if vulnerable else 200)
        elif contract.doubled:
            score += result * (200 if vulnerable else 100)
        else:
            if suit == Suit.NOTRUMP or suit in (Suit.SPADES, Suit.HEARTS):
                score += result * 30
            else:
                score += result * 20

    return score


class ScoringTable:

    def __init__(self, scoring_type: ScoringType = ScoringType.TEAMS):
        self.scoring_type = scoring_type
        self.results: List[BoardResult] = []
        self.session_name: str = ""
        self.date: str = ""
        self.player_names: dict = {
            'N': '', 'E': '', 'S': '', 'W': '',
            'NS': '', 'EW': '',
        }
        self._pending_comments: List[str] = []

    def add_result(self, result: BoardResult):
        self.results.append(result)

        if self.scoring_type == ScoringType.PAIRS:
            self._calculate_matchpoints()
        elif self.scoring_type == ScoringType.TEAMS:
            self._calculate_imps()

    def _calculate_matchpoints(self):
        boards = {}
        for r in self.results:
            if r.board_number not in boards:
                boards[r.board_number] = []
            boards[r.board_number].append(r)

        for board_num, board_results in boards.items():
            ns_scores = [r.ns_score for r in board_results]
            n = len(ns_scores)

            for result in board_results:
                better = sum(1 for s in ns_scores if result.ns_score > s)
                equal = sum(1 for s in ns_scores if result.ns_score == s) - 1
                result.matchpoints = better + equal / 2.0

    def _calculate_imps(self):
        groups = {}
        for r in self.results:
            g = groups.setdefault(r.board_number,
                                  {"open": None, "closed": None})
            is_closed = bool(r.notes and "Closed room" in r.notes)
            if is_closed:
                g["closed"] = r
            elif g["open"] is None:
                g["open"] = r
            else:
                g["closed"] = r

        for r in self.results:
            r.imps = None

        for pair in groups.values():
            o, c = pair["open"], pair["closed"]
            if o is None or c is None:
                continue
            diff = o.ns_score - c.ns_score
            o.imps = diff_to_imps(diff)
            c.imps = -o.imps

    def cross_imps_for(self, result: 'BoardResult') -> Optional[float]:
        same_board = [r for r in self.results
                      if r.board_number == result.board_number]
        if len(same_board) < 2:
            return None
        others = [r for r in same_board if r is not result]
        avg = sum(r.ns_score for r in others) / len(others)
        diff = result.ns_score - avg
        sign = 1 if diff >= 0 else -1
        abs_diff = abs(diff)
        for threshold, imps in IMP_TABLE:
            if abs_diff < threshold:
                prev_threshold = (
                    IMP_TABLE[IMP_TABLE.index((threshold, imps)) - 1][0]
                    if (threshold, imps) != IMP_TABLE[0] else 0)
                prev_imps = (
                    IMP_TABLE[IMP_TABLE.index((threshold, imps)) - 1][1]
                    if (threshold, imps) != IMP_TABLE[0] else 0)
                span = max(1, threshold - prev_threshold)
                frac = (abs_diff - prev_threshold) / span
                interp = prev_imps + frac * (imps - prev_imps)
                return sign * round(interp, 2)
        return sign * 24.0

    def get_ns_total(self) -> int:
        return sum(r.ns_score for r in self.results)

    def get_ew_total(self) -> int:
        return sum(r.ew_score for r in self.results)

    def get_ns_imps(self) -> int:
        return sum(r.imps or 0 for r in self.results if r.imps is not None)

    def get_ns_matchpoints(self) -> float:
        return sum(r.matchpoints or 0 for r in self.results if r.matchpoints is not None)

    def get_summary(self) -> str:
        lines = [
            f"Session: {self.session_name}" if self.session_name else "Session Results",
            f"Scoring: {self.scoring_type.value}",
            f"Boards: {len(self.results)}",
            "",
        ]

        if self.scoring_type == ScoringType.TEAMS:
            lines.append(f"N/S IMPs: {self.get_ns_imps():+d}")
        elif self.scoring_type == ScoringType.PAIRS:
            lines.append(f"N/S Matchpoints: {self.get_ns_matchpoints():.1f}")
        else:
            lines.append(f"N/S Total: {self.get_ns_total()}")
            lines.append(f"E/W Total: {self.get_ew_total()}")

        return "\n".join(lines)

    def record_comment(self, comment: str):
        if not comment:
            return
        for ln in str(comment).splitlines() or [str(comment)]:
            entry = ln.rstrip()
            if entry and entry not in self._pending_comments:
                self._pending_comments.append(entry)

    def append_comment(self, filepath: str, comment: str):
        if not comment:
            return
        block = "".join(f"# {ln.rstrip()}\n" for ln in str(comment).splitlines())
        with open(filepath, 'a') as f:
            f.write(block)

    def to_qss_format(self) -> str:
        lines = [
            "# BridgeIQ score sheet",
            ".version = 17.1",
            f".date = {self.date}",
            f"scoring.method = {self.scoring_type.value}",
        ]
        for c in self._pending_comments:
            lines.append(f"# {c}")
        for key in ('N', 'E', 'S', 'W', 'NS', 'EW'):
            name = (self.player_names or {}).get(key, '')
            if name:
                lines.append(f"player.{key} = {name}")
        lines.append("")

        for i, r in enumerate(self.results, 1):
            lines.append(f"board.{i}.number = {r.board_number}")
            lines.append(f"board.{i}.pavlicek = {r.pavlicek_id}")
            if r.contract:
                lines.append(f"board.{i}.contract = {r.contract.to_str()}")
                lines.append(f"board.{i}.declarer = {r.declarer.to_char() if r.declarer else ''}")
            lines.append(f"board.{i}.tricks = {r.tricks_made}")
            lines.append(f"board.{i}.ns_score = {r.ns_score}")
            lines.append(f"board.{i}.ew_score = {r.ew_score}")
            lines.append(f"board.{i}.ns_system = {r.ns_bidding_system}")
            lines.append(f"board.{i}.ew_system = {r.ew_bidding_system}")
            if r.imps is not None:
                lines.append(f"board.{i}.imps = {r.imps}")
            if r.matchpoints is not None:
                lines.append(f"board.{i}.mp = {r.matchpoints}")
            lines.append("")

        return "\n".join(lines)

    def save(self, filepath: str):
        content = self.to_qss_format()
        with open(filepath, 'w') as f:
            f.write(content)

    def save_to_local_matches(self, match_name: str = None) -> str:
        from pathlib import Path
        from datetime import datetime

        local_dir = Path(__file__).parent.parent / "DATA" / "LOCAL-MATCHES"
        local_dir.mkdir(parents=True, exist_ok=True)

        if match_name:
            filename = f"{match_name}.qss"
            filepath = local_dir / filename

            counter = 1
            while filepath.exists():
                filename = f"{match_name}-{counter:03d}.qss"
                filepath = local_dir / filename
                counter += 1
        else:
            existing = list(local_dir.glob("match-*.qss"))
            if existing:
                numbers = []
                for f in existing:
                    try:
                        num = int(f.stem.split("-")[1])
                        numbers.append(num)
                    except (IndexError, ValueError):
                        pass
                next_num = max(numbers) + 1 if numbers else 1
            else:
                next_num = 1

            filename = f"match-{next_num:03d}.qss"
            filepath = local_dir / filename

        if not self.date:
            self.date = datetime.now().strftime("%Y-%m-%d")

        self.save(str(filepath))

        return str(filepath)

    @classmethod
    def load(cls, filepath: str) -> 'ScoringTable':
        table = cls()

        with open(filepath, 'r') as f:
            current_board = {}
            for line in f:
                line = line.strip()
                if not line or line.startswith('#'):
                    continue

                if '=' in line:
                    key, _, value = line.partition('=')
                    key = key.strip()
                    value = value.strip()

                    if key == "scoring.method":
                        for st in ScoringType:
                            if st.value == value:
                                table.scoring_type = st
                                break
                    elif key == ".date":
                        table.date = value
                    elif key.startswith("player."):
                        slot = key.split('.', 1)[1].strip().upper()
                        if slot in table.player_names:
                            table.player_names[slot] = value
                    elif key.startswith("board."):
                        parts = key.split('.')
                        if len(parts) == 3:
                            board_idx, field = parts[1], parts[2]
                            if board_idx not in current_board:
                                current_board[board_idx] = {}
                            current_board[board_idx][field] = value

        for idx in sorted(current_board.keys(), key=int):
            data = current_board[idx]
            result = BoardResult(
                board_number=int(data.get('number', 0)),
                pavlicek_id=data.get('pavlicek', ''),
                dealer=Seat.NORTH,
                vulnerability=Vulnerability.NONE,
                contract=None,
                declarer=None,
                tricks_made=int(data.get('tricks', 0)),
                ns_score=int(data.get('ns_score', 0)),
                ew_score=int(data.get('ew_score', 0)),
                imps=int(data['imps']) if 'imps' in data else None,
                matchpoints=float(data['mp']) if 'mp' in data else None,
            )
            table.results.append(result)

        return table

@dataclass
class RubberEntry:
    side: str
    line: str
    points: int
    label: str = ""


@dataclass
class RubberScore:
    entries: List[RubberEntry] = field(default_factory=list)
    games_won_ns: int = 0
    games_won_ew: int = 0
    game_dividers: List[int] = field(default_factory=list)
    current_below_ns: int = 0
    current_below_ew: int = 0
    rubber_complete: bool = False

    def vulnerable(self, side: str) -> bool:
        if side == 'NS':
            return self.games_won_ns >= 1
        if side == 'EW':
            return self.games_won_ew >= 1
        return False

    def total(self, side: str) -> int:
        return sum(e.points for e in self.entries if e.side == side)

    def above_total(self, side: str) -> int:
        return sum(e.points for e in self.entries
                   if e.side == side and e.line == 'above')

    def below_total(self, side: str) -> int:
        return sum(e.points for e in self.entries
                   if e.side == side and e.line == 'below')

    def add(self, side: str, line: str, points: int, label: str = ""):
        if side not in ('NS', 'EW') or line not in ('above', 'below'):
            raise ValueError(
                f"invalid rubber entry side={side} line={line}")
        self.entries.append(RubberEntry(
            side=side, line=line, points=int(points), label=label))
        if line == 'below':
            if side == 'NS':
                self.current_below_ns += int(points)
            else:
                self.current_below_ew += int(points)
            self._maybe_complete_game()

    def add_hand_result(self, contract, tricks_made: int,
                         declarer_is_ns: bool, honours: int = 0):
        if contract is None:
            return
        side = 'NS' if declarer_is_ns else 'EW'
        defender = 'EW' if declarer_is_ns else 'NS'
        vul = self.vulnerable(side)

        target = 6 + contract.level
        result = tricks_made - target
        contract_str = (contract.to_str()
                        if hasattr(contract, 'to_str') else '?')

        if result < 0:
            undertricks = -result
            penalty = self._penalty_points(
                undertricks, contract, vul)
            label = (f"set {undertricks} in {contract_str}"
                     + (" (vul)" if vul else ""))
            self.add(defender, 'above', penalty, label)
            return

        trick_score = self._trick_score(contract)
        overtricks = result
        over_pts, made_bonuses = self._made_bonuses(
            contract, overtricks, vul)
        made_str = ("made" if overtricks == 0 else
                    f"made +{overtricks}")
        self.add(side, 'below', trick_score,
                 f"{contract_str} {made_str}")
        if over_pts:
            self.add(side, 'above', over_pts,
                     f"overtricks +{overtricks}")
        if made_bonuses:
            self.add(side, 'above', made_bonuses,
                     "slam / doubled bonuses")
        if honours > 0:
            self.add(side, 'above', honours, f"{honours} honours")

    def add_rubber_bonus(self):
        if self.rubber_complete:
            return
        winner = None
        bonus = 0
        if self.games_won_ns >= 2:
            winner = 'NS'
            bonus = 700 if self.games_won_ew == 0 else 500
        elif self.games_won_ew >= 2:
            winner = 'EW'
            bonus = 700 if self.games_won_ns == 0 else 500
        if winner and bonus:
            self.add(winner, 'above', bonus,
                     f"rubber bonus ({bonus})")
            self.rubber_complete = True

    def delete_last_entry(self):
        if not self.entries:
            return
        last = self.entries.pop()
        if last.line == 'below':
            if last.side == 'NS':
                self.current_below_ns = max(
                    0, self.current_below_ns - last.points)
            else:
                self.current_below_ew = max(
                    0, self.current_below_ew - last.points)
        if self.game_dividers and self.game_dividers[-1] >= len(
                self.entries):
            self.game_dividers.pop()
            self._recount_game_state_from_entries()
        if last.label.startswith("rubber bonus") or self.rubber_complete:
            self.rubber_complete = (
                self.games_won_ns >= 2 or self.games_won_ew >= 2)

    def clear(self):
        self.entries.clear()
        self.games_won_ns = 0
        self.games_won_ew = 0
        self.game_dividers.clear()
        self.current_below_ns = 0
        self.current_below_ew = 0
        self.rubber_complete = False

    @staticmethod
    def _trick_score(contract) -> int:
        from .models import Suit
        level, suit = contract.level, contract.suit
        if suit == Suit.NOTRUMP:
            base = 40 + 30 * (level - 1)
        elif suit in (Suit.SPADES, Suit.HEARTS):
            base = 30 * level
        else:
            base = 20 * level
        if contract.redoubled:
            base *= 4
        elif contract.doubled:
            base *= 2
        return base

    @staticmethod
    def _made_bonuses(contract, overtricks: int, vul: bool) -> tuple:
        from .models import Suit
        if contract.redoubled:
            over_pts = overtricks * (400 if vul else 200)
        elif contract.doubled:
            over_pts = overtricks * (200 if vul else 100)
        else:
            if contract.suit == Suit.NOTRUMP or \
                    contract.suit in (Suit.SPADES, Suit.HEARTS):
                over_pts = overtricks * 30
            else:
                over_pts = overtricks * 20

        bonuses = 0
        if contract.level == 6:
            bonuses += 750 if vul else 500
        elif contract.level == 7:
            bonuses += 1500 if vul else 1000
        if contract.doubled:
            bonuses += 50
        if contract.redoubled:
            bonuses += 100
        return over_pts, bonuses

    @staticmethod
    def _penalty_points(undertricks: int, contract, vul: bool) -> int:
        if contract.redoubled:
            if vul:
                return 400 + 600 * (undertricks - 1)
            score = 0
            for i in range(undertricks):
                if i == 0:
                    score += 200
                elif i < 3:
                    score += 400
                else:
                    score += 600
            return score
        if contract.doubled:
            if vul:
                return 200 + 300 * (undertricks - 1)
            score = 0
            for i in range(undertricks):
                if i == 0:
                    score += 100
                elif i < 3:
                    score += 200
                else:
                    score += 300
            return score
        return undertricks * (100 if vul else 50)

    def _maybe_complete_game(self):
        if self.current_below_ns >= 100:
            self.games_won_ns += 1
            self.game_dividers.append(len(self.entries) - 1)
            self.current_below_ns = 0
            self.current_below_ew = 0
            if self.games_won_ns >= 2:
                self.add_rubber_bonus()
        elif self.current_below_ew >= 100:
            self.games_won_ew += 1
            self.game_dividers.append(len(self.entries) - 1)
            self.current_below_ns = 0
            self.current_below_ew = 0
            if self.games_won_ew >= 2:
                self.add_rubber_bonus()

    def _recount_game_state_from_entries(self):
        self.games_won_ns = 0
        self.games_won_ew = 0
        self.current_below_ns = 0
        self.current_below_ew = 0
        new_dividers: List[int] = []
        for i, e in enumerate(self.entries):
            if e.line != 'below':
                continue
            if e.side == 'NS':
                self.current_below_ns += e.points
            else:
                self.current_below_ew += e.points
            if self.current_below_ns >= 100:
                self.games_won_ns += 1
                new_dividers.append(i)
                self.current_below_ns = 0
                self.current_below_ew = 0
            elif self.current_below_ew >= 100:
                self.games_won_ew += 1
                new_dividers.append(i)
                self.current_below_ns = 0
                self.current_below_ew = 0
        self.game_dividers = new_dividers

    def to_dict(self) -> dict:
        return {
            'version': 1,
            'entries': [
                {'side': e.side, 'line': e.line,
                 'points': e.points, 'label': e.label}
                for e in self.entries
            ],
            'games_won_ns': self.games_won_ns,
            'games_won_ew': self.games_won_ew,
            'game_dividers': list(self.game_dividers),
            'current_below_ns': self.current_below_ns,
            'current_below_ew': self.current_below_ew,
            'rubber_complete': self.rubber_complete,
        }

    @classmethod
    def from_dict(cls, data: dict) -> 'RubberScore':
        rs = cls()
        for e in data.get('entries', []):
            rs.entries.append(RubberEntry(
                side=e.get('side', 'NS'),
                line=e.get('line', 'above'),
                points=int(e.get('points', 0)),
                label=e.get('label', ''),
            ))
        rs.games_won_ns = int(data.get('games_won_ns', 0))
        rs.games_won_ew = int(data.get('games_won_ew', 0))
        rs.game_dividers = list(data.get('game_dividers', []))
        rs.current_below_ns = int(data.get('current_below_ns', 0))
        rs.current_below_ew = int(data.get('current_below_ew', 0))
        rs.rubber_complete = bool(data.get('rubber_complete', False))
        return rs

    def save(self, filepath: str):
        import json
        with open(filepath, 'w') as f:
            json.dump(self.to_dict(), f, indent=2)

    @classmethod
    def load(cls, filepath: str) -> 'RubberScore':
        import json
        with open(filepath, 'r') as f:
            return cls.from_dict(json.load(f))

SUIT_SPLIT_PROBABILITIES = {
    2: [(1, 1, 52), (2, 0, 48)],
    3: [(2, 1, 78), (3, 0, 22)],
    4: [(2, 2, 40), (3, 1, 50), (4, 0, 10)],
    5: [(3, 2, 68), (4, 1, 28), (5, 0, 4)],
    6: [(3, 3, 36), (4, 2, 48), (5, 1, 15), (6, 0, 1)],
    7: [(4, 3, 62), (5, 2, 31), (6, 1, 7), (7, 0, 0.5)],
    8: [(4, 4, 33), (5, 3, 47), (6, 2, 17), (7, 1, 3), (8, 0, 0.2)],
}


def get_suit_split_probability(missing: int, split: Tuple[int, int]) -> float:
    if missing not in SUIT_SPLIT_PROBABILITIES:
        return 0.0

    a, b = min(split), max(split)
    for left, right, prob in SUIT_SPLIT_PROBABILITIES[missing]:
        if (left, right) == (a, b) or (right, left) == (a, b):
            return prob

    return 0.0
