# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import subprocess

from . import engine as E

VALUE = {"p": 1, "n": 3, "b": 3, "r": 5, "q": 9, "k": 100}
DECIDED = 500
THRESHOLD = 300


def _see(b, turn, ep, sq):
    target = b[sq]
    if not target or target[0] == turn:
        return 0
    caps = [m for m in E.legal_moves(b, turn, ep) if m.to == sq]
    if not caps:
        return 0
    m = min(caps, key=lambda m: (VALUE[b[m.frm][1]], m.promo not in (None, "q")))
    return max(0, VALUE[target[1]] - _see(E.apply_move(b, m), E.opp(turn), E.ep_after(m), sq))


def move_outcome(b, turn, ep, m):
    victim = b[m.to]
    gained = VALUE[victim[1]] if victim and victim[0] != turn and m.kind != "self" else 0
    if m.kind == "ep":
        gained = 1
    after = E.apply_move(b, m)
    return gained - _see(after, E.opp(turn), E.ep_after(m), m.to)


def zones(b, turn, ep, moves):
    best = {}
    for m in moves:
        v = move_outcome(b, turn, ep, m)
        best[m.to] = max(best.get(m.to, v), v)
    return {sq: "danger" if v < 0 else "safe" for sq, v in best.items()}


def naive_zones(b, turn, moves):
    them = E.opp(turn)
    return {m.to: "danger" if E.attacked(b, m.to, them) else "safe" for m in moves}


def alert(expected, played, before, after, threshold=THRESHOLD, forced=False):
    if forced or played == expected or abs(before) >= DECIDED:
        return 0
    loss = before - after
    return loss if loss > threshold else 0


class Prober:
    def __init__(self, binary, variants, nodes=40000):
        self.nodes = nodes
        self.p = subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                  text=True, bufsize=1)
        for c in ("uci", "setoption name VariantPath value " + variants, "setoption name UCI_Variant value kramnik",
                  "isready"):
            self._send(c)
        self._wait("readyok")

    def _send(self, s):
        self.p.stdin.write(s + "\n"); self.p.stdin.flush()

    def _wait(self, tok):
        for line in self.p.stdout:
            if line.startswith(tok):
                return line
        raise RuntimeError("analysis engine ended")

    def probe(self, moves):
        self._send("position startpos" + (" moves " + " ".join(moves) if moves else ""))
        self._send("go nodes %d" % self.nodes)
        score = 0
        for line in self.p.stdout:
            if line.startswith("info") and " score " in line:
                t = line.split()
                k = t.index("score")
                score = int(t[k + 2]) if t[k + 1] == "cp" else (10000 if int(t[k + 2]) > 0 else -10000)
            elif line.startswith("bestmove"):
                return line.split()[1], score
        raise RuntimeError("analysis engine ended")

    def close(self):
        try:
            self._send("quit")
            self.p.wait(timeout=3)
        except Exception:
            self.p.kill()
        for f in (self.p.stdin, self.p.stdout):
            try:
                f.close()
            except Exception:
                pass


def prober():
    from . import analysis
    if not analysis.available():
        return None
    try:
        return Prober(analysis.BINARY, analysis.VARIANTS)
    except OSError:
        return None

CUES = ("capture", "pin", "check")
SLIDERS = {"b": E.DIAG_RAYS, "r": E.ORTH_RAYS, "q": E.QUEEN_RAYS}


def _line_pairs(b, sq, color):
    piece = b[sq]
    rays = SLIDERS.get(piece[1]) if piece else None
    out = set()
    for ray in (rays[sq] if rays else ()):
        front = None
        for f in ray:
            q = b[f]
            if not q:
                continue
            if q[0] == color:
                break
            if front is None:
                front = f
                continue
            if VALUE[b[front][1]] != VALUE[q[1]] and (b[front][1] != "p" or q[1] in "kq"):
                out.add((front, f))
            break
    return out


def cues(b, turn, ep, kinds=CUES):
    them, out, seen = E.opp(turn), [], set()

    def add(frm, to, kind, weight="thin"):
        if (frm, to, kind) not in seen:
            seen.add((frm, to, kind))
            out.append((frm, to, kind, weight))

    moves = E.legal_moves(b, turn, ep)
    if "capture" in kinds:
        for m in moves:
            if m.kind in ("enemy", "ep"):
                v = move_outcome(b, turn, ep, m)
                if v >= 0:
                    add(m.frm, m.to, "capture", "fat" if v > 0 else "thin")
        for m in E.pseudo_moves(b, turn, ep):
            if m.kind == "self" and E.attacked(b, m.to, them):
                add(m.frm, m.to, "defend")
    if "pin" in kinds or "check" in kinds:
        for m in moves:
            after = E.apply_move(b, m)
            if "check" in kinds and E.in_check(after, them):
                mate = not E.legal_moves(after, them, E.ep_after(m))
                add(m.frm, m.to, "check", "fat" if mate else "thin")
            if ("pin" in kinds and m.kind != "self"
                    and _line_pairs(after, m.to, turn) - _line_pairs(b, m.frm, turn)
                    and move_outcome(b, turn, ep, m) >= 0):
                add(m.frm, m.to, "pin")
    return out

def pawn_hints(b):
    files = {"w": set(), "b": set()}
    for i, p in enumerate(b):
        if p and p[1] == "p":
            files[p[0]].add(i & 7)
    out = {}
    for i, p in enumerate(b):
        if not p or p[1] != "p":
            continue
        color, r, c = p[0], i >> 3, i & 7
        isolated = not ({c - 1, c + 1} & files[color])
        ahead = range(r - 1, -1, -1) if color == "w" else range(r + 1, 8)
        enemy = "b" + "p" if color == "w" else "wp"
        passed = not any(b[rr * 8 + cc] == enemy for rr in ahead for cc in (c - 1, c, c + 1) if 0 <= cc < 8)
        if isolated or passed:
            out[i] = "both" if isolated and passed else ("isolated" if isolated else "passed")
    return out


def coverage(b, turn):
    them, out = E.opp(turn), {}
    for sq in range(64):
        mine, theirs = E.attacked(b, sq, turn), E.attacked(b, sq, them)
        if mine or theirs:
            out[sq] = "contested" if (mine and theirs) else ("own" if mine else "opp")
    return out
