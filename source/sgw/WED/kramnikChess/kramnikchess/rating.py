# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import time

PROVISIONAL = 20
LEVELS = [
    ("I know how the pieces move", 800),
    ("I play now and then", 1100),
    ("I play regularly, with a club or online", 1500),
    ("I am a strong club player", 1700),
    ("I am an expert or tournament player", 2000),
    ("I hold a master title", 2300),
]


def expected(r, opp):
    return 1 / (1 + 10 ** ((opp - r) / 400))


def k_factor(opp_games=PROVISIONAL):
    return 32.0 * min(PROVISIONAL, max(3, opp_games)) / PROVISIONAL


def change(r, opp, games, score, opp_games=PROVISIONAL):
    if games < PROVISIONAL:
        return (r * games + opp + 400 * (2 * score - 1)) / (games + 1) - r
    return k_factor(opp_games) * (score - expected(r, opp))


def changes(r, opp, games, opp_games=PROVISIONAL):
    return tuple(round(change(r, opp, games, s, opp_games)) for s in (0.0, 0.5, 1.0))


def profile_path():
    base = os.environ.get("KRAMNIK_HOME") or os.path.join(os.path.expanduser("~"), ".local", "share", "kramnikChess")
    return os.path.join(base, "profile.json")


class Profile:
    def __init__(self, name="Player", rating=1500, games=0, history=None, path=None):
        self.name, self.rating, self.games = name, rating, games
        self.history = history or []
        self.path = path or profile_path()

    @property
    def provisional(self):
        return self.games < PROVISIONAL

    def preview(self, opp_rating):
        return changes(self.rating, opp_rating, self.games)

    def record(self, opponent, opp_rating, score, colour="", plies=0, pgn=""):
        delta = round(change(self.rating, opp_rating, self.games, score))
        before = self.rating
        self.rating = max(100, self.rating + delta)
        self.games += 1
        self.history.append({"time": int(time.time()), "opponent": opponent, "opponent_rating": opp_rating,
                             "result": score, "before": before, "after": self.rating, "colour": colour, "plies": plies,
                             "pgn": pgn})
        self.save()
        return self.rating - before

    def save(self):
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        tmp = self.path + ".tmp"
        with open(tmp, "w") as f:
            json.dump({"name": self.name, "rating": self.rating, "games": self.games, "history": self.history}, f, indent=1)
        os.replace(tmp, self.path)

    @classmethod
    def load(cls, path=None):
        p = path or profile_path()
        try:
            with open(p) as f:
                d = json.load(f)
            return cls(d.get("name", "Player"), int(d["rating"]), int(d.get("games", 0)), d.get("history", []), p)
        except (OSError, ValueError, KeyError):
            return None

def _adjourned_path():
    return os.path.join(os.path.dirname(profile_path()), "adjourned.json")


def save_adjourned(state):
    p = _adjourned_path()
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p + ".tmp", "w") as f:
        json.dump(state, f)
    os.replace(p + ".tmp", p)


def load_adjourned():
    try:
        with open(_adjourned_path()) as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def clear_adjourned():
    try:
        os.remove(_adjourned_path())
    except OSError:
        pass
