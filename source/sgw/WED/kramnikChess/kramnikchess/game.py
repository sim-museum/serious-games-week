# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import re
import time

from . import engine as E

BOOK_PLIES = 24
AI_NAME = "Kramnik (capture-anything/no-castle AI)"
THINK_S = 1.8
MAX_DEPTH = 12
RESIGN_CP = 900
RESIGN_TURNS = 2
RESIGN_MIN_PLY = 16
RESIGN_QUICK_CP = 500
SHORT_OF_TIME_MS = 30000

_BOOK = None


def book():
    global _BOOK
    if _BOOK is None:
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "book.json")) as f:
            _BOOK = json.load(f)
    return _BOOK


def _mem_path():
    base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    return os.path.join(base, "kramnikChess", "bookmem.json")


def load_book_mem():
    try:
        with open(_mem_path()) as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def save_book_mem(mem):
    try:
        os.makedirs(os.path.dirname(_mem_path()), exist_ok=True)
        with open(_mem_path(), "w") as f:
            json.dump(mem, f)
    except OSError:
        pass


def strip_checks(san):
    return san.replace("+", "").replace("#", "")


class Game:

    def __init__(self, mode="ai", human="w", seed=None, book_mem=None):
        self.mode, self.human = mode, human
        self.board, self.turn, self.ep = E.init_board(), "w", None
        self.history = []
        self.over = None
        self.keys, self.half = [], 0
        self.offers = {"count": 0, "last_ply": -99}
        self.opp_book = None
        self.p_offer = {"pending": False, "last_ply": -99}
        self.hopeless = {"w": 0, "b": 0}
        self.rand = random.Random(time.time_ns() if seed is None else seed)
        self.book_mem = load_book_mem() if book_mem is None else book_mem
        self.check_end()

    def legal(self):
        return E.legal_moves(self.board, self.turn, self.ep)

    def in_check(self):
        return E.in_check(self.board, self.turn)

    def board_at(self, ply):
        return self.board if ply >= len(self.history) else self.history[ply]["board"]

    def computer_to_move(self):
        if self.over:
            return False
        return self.mode == "self" or (self.mode == "ai" and self.turn != self.human)

    def local_to_move(self):
        if self.over or self.mode == "self":
            return False
        return self.mode == "human" or self.turn == self.human

    def rebuild_clocks(self):
        self.keys = [E.pos_key(E.init_board(), "w", None)]
        half = 0
        for i, h in enumerate(self.history):
            half = 0 if (h["board"][h["m"].frm][1] == "p" or h["m"].kind != "move") else half + 1
            nxt = self.history[i + 1] if i + 1 < len(self.history) else None
            if nxt:
                self.keys.append(E.pos_key(nxt["board"], nxt["turn"], nxt["ep"]))
            else:
                self.keys.append(E.pos_key(self.board, self.turn, self.ep))
        self.half = half

    def occurrences(self, key):
        return self.keys.count(key)

    def check_end(self):
        self.rebuild_clocks()
        if not self.legal():
            self.over = ({"type": "mate", "winner": E.opp(self.turn)} if self.in_check() else {"type": "stalemate"})
            return
        if self.occurrences(self.keys[-1]) >= 3:
            self.over = {"type": "draw", "reason": "threefold repetition"}
        elif self.half >= 100:
            self.over = {"type": "draw", "reason": "fifty-move rule"}
        elif E.insufficient_material(self.board):
            self.over = {"type": "draw", "reason": "insufficient material"}
        else:
            self.over = None

    def do_move(self, m):
        san = E.san_of(self.board, m, self.ep)
        self.history.append({"m": m, "board": self.board, "ep": self.ep, "turn": self.turn, "san": san,
                             "self": m.kind == "self"})
        self.board = E.apply_move(self.board, m)
        self.ep = m.dbl
        self.turn = E.opp(self.turn)
        self.check_end()
        return san

    def move_from_san(self, san):
        want = normalize_san(san)
        for m in self.legal():
            if normalize_san(E.san_of(self.board, m, self.ep)) == want:
                return m
        return None

    def undo(self):
        if not self.history:
            return False
        while True:
            h = self.history.pop()
            self.board, self.ep, self.turn = h["board"], h["ep"], h["turn"]
            if not (self.mode == "ai" and self.turn != self.human and self.history):
                break
        self.over = None
        self.p_offer["pending"] = False
        self.hopeless = {"w": 0, "b": 0}
        self.check_end()
        return True

    def _book_key(self):
        return " ".join(strip_checks(h["san"]) for h in self.history)

    def book_move(self):
        if len(self.history) >= BOOK_PLIES:
            return None
        key = self._book_key()
        gm = book().get(key) or {}
        opts = {m: n for m, n in ((self.opp_book or {}).get(key) or {}).items() if n > 0 and m in gm} or gm
        if not opts:
            return None
        pool = dict(opts)
        if len(pool) > 1 and key in self.book_mem:
            pool.pop(self.book_mem[key], None)
        r, want = self.rand.random() * sum(pool.values()), None
        for want, n in sorted(pool.items()):
            r -= n
            if r < 0:
                break
        for m in self.legal():
            if strip_checks(E.san_of(self.board, m, self.ep)) == want:
                self.book_mem[key] = want
                save_book_mem(self.book_mem)
                return m
        return None

    def book_hints(self):
        if self.over or len(self.history) >= BOOK_PLIES:
            return []
        wants = set(book().get(self._book_key(), ()))
        if not wants:
            return []
        return [m for m in self.legal() if strip_checks(E.san_of(self.board, m, self.ep)) in wants]

    def book_stats(self, ply=None):
        hist = self.history if ply is None else self.history[:ply]
        if len(hist) >= BOOK_PLIES:
            return []
        opts = book().get(" ".join(strip_checks(h["san"]) for h in hist), {})
        total = sum(opts.values())
        return [(m, n, 100.0 * n / total) for m, n in sorted(opts.items(), key=lambda kv: -kv[1])]

    def banned_keys(self):
        seen = {}
        for k in self.keys:
            seen[k] = seen.get(k, 0) + 1
        return [k for k, n in seen.items() if n >= 2]

    def think(self, cancel=None, t=THINK_S):
        return E.best_move(self.board, self.turn, self.ep, t=t, d=MAX_DEPTH, banned=self.banned_keys(), cancel=cancel)

    def ai_offers_draw(self, m):
        if self.mode == "self" or self.offers["count"] >= 2 or len(self.history) - self.offers["last_ply"] < 20:
            return False
        v = m.v
        if v is None or v > 60:
            return False
        nk = E.pos_key(E.apply_move(self.board, m), E.opp(self.turn), m.dbl)
        rep_after = self.occurrences(nk) + 1
        if rep_after >= 3:
            return False
        if rep_after == 2:
            return True
        return self.half >= 60 and abs(v) <= 30

    def material_balance(self, colour=None):
        colour = colour or self.turn
        return sum((E.VAL[p[1]] if p[0] == colour else -E.VAL[p[1]]) for p in self.board if p)

    def can_mate(self, colour):
        pieces = [p[1] for p in self.board if p and p[0] == colour and p[1] != "k"]
        return bool(pieces) and not (len(pieces) == 1 and pieces[0] in "nb")

    def resign_value(self, t=0.3):
        if len(self.history) < RESIGN_MIN_PLY or self.material_balance() > -RESIGN_QUICK_CP:
            return None
        m = E.best_move(self.board[:], self.turn, self.ep, t=t, d=MAX_DEPTH)
        return getattr(m, "v", None) if m is not None else None

    def ai_resigns(self, v, opponent_short_of_time=False):
        side, other = self.turn, E.opp(self.turn)
        lost = (v is not None and v <= -RESIGN_CP and len(self.history) >= RESIGN_MIN_PLY
                and self.can_mate(other))
        self.hopeless[side] = self.hopeless[side] + 1 if lost else 0
        return self.hopeless[side] >= RESIGN_TURNS and not opponent_short_of_time

    def ai_accepts_draw(self, m):
        return m is not None and m.v is not None and m.v <= 30 and len(self.history) >= 20

    def result_str(self):
        if not self.over:
            return "*"
        if self.over["type"] in ("mate", "resign", "time"):
            return "1-0" if self.over["winner"] == "w" else "0-1"
        return "1/2-1/2"

    def names(self, me="Player", them="Opponent"):
        if self.mode == "ai":
            return (me, AI_NAME) if self.human == "w" else (AI_NAME, me)
        if self.mode == "self":
            return AI_NAME, AI_NAME
        if self.mode == "net":
            return (me, them) if self.human == "w" else (them, me)
        return "White", "Black"

    def pgn(self, white="White", black="Black", site="local"):
        today = time.strftime("%Y.%m.%d")
        res = self.result_str()
        words = []
        for i, h in enumerate(self.history):
            if i % 2 == 0:
                words.append("%d." % (i // 2 + 1))
            words.append(h["san"])
        words.append(res)
        lines, line = [], ""
        for w in words:
            if len((line + " " + w).strip()) > 80:
                lines.append(line.strip())
                line = w
            else:
                line += " " + w
        lines.append(line.strip())
        hdr = ['[Event "Kramnik Chess Variant"]', '[Site "%s"]' % site, '[Date "%s"]' % today,
               '[White "%s"]' % white, '[Black "%s"]' % black, '[Result "%s"]' % res,
               '[Variant "Capture-anything / No-castling"]']
        return "\n".join(hdr) + "\n\n" + "\n".join(lines) + "\n"


def normalize_san(s):
    s = re.sub(r"[+#!?]", "", s)
    s = re.sub(r"\(self\)", "", s, flags=re.I)
    return re.sub(r"e\.p\.?", "", s, flags=re.I)


def pgn_headers(text):
    return dict(re.findall(r'\[(\w+)\s+"([^"]*)"\]', text))


def pgn_tokens(text):
    text = re.sub(r"\[[^\]]*\]", " ", text)
    text = re.sub(r"\{[^}]*\}", " ", text)
    text = re.sub(r";[^\n]*", " ", text)
    text = re.sub(r"\$\d+", " ", text)
    prev = None
    while prev != text:
        prev, text = text, re.sub(r"\([^()]*\)", " ", text)
    out = []
    for tk in text.split():
        tk = re.sub(r"^\d+\.(\.\.)?", "", tk)
        if not tk or re.fullmatch(r"1-0|0-1|1/2-1/2|\*", tk) or tk.isdigit():
            continue
        out.append(tk)
    return out


def load_pgn(text, mode=None, human=None):
    hdr = pgn_headers(text)
    if mode is None:
        mode, human = "human", "w"
        if "White" in hdr or "Black" in hdr:
            w_ai = bool(re.search(r"\bAI\b", hdr.get("White", "")))
            b_ai = bool(re.search(r"\bAI\b", hdr.get("Black", "")))
            mode = "self" if (w_ai and b_ai) else "ai" if (w_ai or b_ai) else "human"
            human = "b" if (w_ai and not b_ai) else "w"
    g = Game(mode, human or "w")
    for tk in pgn_tokens(text):
        m = g.move_from_san(tk)
        if m is None:
            return g, tk
        g.do_move(m)
    return g, None
