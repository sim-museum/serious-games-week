# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
from dataclasses import asdict, dataclass, field
from typing import List

KEYBOARD = "keyboard"


@dataclass
class Rules:
    game: str
    title: str
    seat_names: List[str]
    port: int
    max_here: int = 4
    layout: str = "own_screen"
    ai_ok: bool = True
    min_humans: int = 1
    max_screens_shared: int = 2


@dataclass
class Seat:
    index: int
    kind: str = "ai"
    device: str = ""
    screen: int = 0
    name: str = ""


@dataclass
class Plan:
    game: str
    mode: str = "local"
    seats: List[Seat] = field(default_factory=list)
    address: str = ""
    port: int = 0
    password: str = ""
    name: str = ""
    extra: List[Seat] = field(default_factory=list)

    def here(self):
        return [s for s in self.seats if s.kind == "here"]

    def main_seat(self):
        here = self.here()
        for s in here:
            if s.device == KEYBOARD:
                return s
        for s in here:
            if s.screen == 0:
                return s
        return here[0] if here else None

    def window_seats(self):
        main = self.main_seat()
        if main is None:
            return []
        return [s for s in self.here() if s is main or s.screen == main.screen]

    def child_seats(self):
        main = self.main_seat()
        return [s for s in self.here() if main is not None and s.screen != main.screen]

    def humans(self):
        return [s for s in self.seats if s.kind in ("here", "net")]

    def to_json(self):
        return json.dumps(asdict(self), indent=1)

    @classmethod
    def from_json(cls, text):
        d = json.loads(text)
        d["seats"] = [Seat(**s) for s in d.get("seats", [])]
        d["extra"] = [Seat(**s) for s in d.get("extra", [])]
        return cls(**d)


def default_plan(rules):
    seats = [Seat(i) for i in range(len(rules.seat_names))]
    seats[0].kind, seats[0].device = "here", KEYBOARD
    if not rules.ai_ok:
        for s in seats[1:]:
            s.kind = "net"
    return Plan(rules.game, "local", seats, port=rules.port)


def problems(plan, rules, n_screens, pad_paths):
    out = []
    here = plan.here()
    if plan.mode == "join":
        players = [Seat(-1, "here", KEYBOARD, 0)] + list(plan.extra)
        if not plan.address.strip():
            out.append("Give the host's address (or pick a game found on the LAN).")
        here = players
    devices = [s.device for s in here]
    if devices.count(KEYBOARD) > 1:
        out.append("Only one player can have the keyboard and mouse.")
    for p in set(d for d in devices if d != KEYBOARD):
        if devices.count(p) > 1:
            out.append("A pad can play one seat only.")
            break
        if p and p not in pad_paths:
            out.append("A pad that was chosen is not plugged in.")
            break
    if any(not s.device for s in here):
        out.append("Choose the keyboard or a pad for each player here.")
    if len(here) > rules.max_here:
        out.append("At most %d players at one computer in %s." % (rules.max_here, rules.title))
    for s in here:
        if not 0 <= s.screen < n_screens:
            out.append("This computer has %d monitor%s." % (n_screens, "" if n_screens == 1 else "s"))
            break
    screens = [s.screen for s in here]
    if rules.layout == "own_screen" and len(set(screens)) < len(screens):
        out.append("Each player here needs a monitor of their own (their cards are private).")
    if rules.layout == "shared" and len(set(screens)) > rules.max_screens_shared:
        out.append("%s uses one or two monitors." % rules.title)
    if plan.mode == "join":
        return out
    if not here:
        out.append("Nobody plays at this computer: give a seat to the keyboard or a pad.")
    nets = [s for s in plan.seats if s.kind == "net"]
    if plan.mode == "local" and nets:
        out.append("Network seats need hosting: choose Host, or give the seat to the computer or a player here.")
    if plan.mode == "host" and not nets:
        out.append("Hosting: open at least one seat for a network player.")
    if len(plan.humans()) < rules.min_humans:
        out.append("%s needs at least %d players." % (rules.title, rules.min_humans))
    if not rules.ai_ok and any(s.kind == "ai" for s in plan.seats):
        out.append("Every seat needs a player.")
    return out


def plan_from_env():
    text = os.environ.get("SGW_PLAN", "").strip()
    if not text:
        return None
    try:
        if not text.startswith("{"):
            with open(text) as f:
                text = f.read()
        return Plan.from_json(text)
    except (OSError, ValueError, TypeError, KeyError):
        print("[sgwplay] SGW_PLAN is not a plan", flush=True)
        return None


def _path(game):
    return os.path.expanduser("~/.config/sgw/lobby_%s.json" % game)


def load(rules):
    try:
        with open(_path(rules.game)) as f:
            plan = Plan.from_json(f.read())
        if len(plan.seats) == len(rules.seat_names):
            return plan
    except (OSError, ValueError, TypeError, KeyError):
        pass
    return default_plan(rules)


def save(plan):
    if os.environ.get("SGW_CHILD"):
        return
    try:
        os.makedirs(os.path.dirname(_path(plan.game)), exist_ok=True)
        keep = Plan.from_json(plan.to_json())
        keep.password = ""
        with open(_path(plan.game), "w") as f:
            f.write(keep.to_json())
    except OSError:
        pass
