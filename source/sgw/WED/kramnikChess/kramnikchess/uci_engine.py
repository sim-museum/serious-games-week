# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import random
import subprocess
import threading

from . import kansas as K

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BINARY = os.environ.get("KRAMNIK_ENGINE", os.path.join(ROOT, "engine", "fairy-stockfish-kramnik"))
VARIANTS = os.path.join(ROOT, "engine", "kramnik.ini")
SC_BONUS = 100
DEFAULT_MS = 1000


def available():
    return os.access(BINARY, os.X_OK) and os.path.exists(VARIANTS)


class PersonalityEngine:
    def __init__(self, personality, seed=None):
        self.p = personality
        self.rand = random.Random(seed)
        self.lock = threading.Lock()
        self.proc = subprocess.Popen([BINARY], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.DEVNULL, text=True, bufsize=1)
        self._send("uci")
        self.cm21 = "CM Randomness" in self._options()
        self._send("setoption name VariantPath value " + VARIANTS)
        self._send("setoption name UCI_Variant value kramnik")
        for k, v in personality.engine_options().items():
            self._send("setoption name %s value %s" % (k, v))
        if self.cm21 and seed is not None:
            self._send("setoption name CM Seed value %d" % (1 + abs(hash(seed)) % 2147483646))
        self.rnd_level = personality.total_randomness() if hasattr(personality, "total_randomness") else personality.randomness
        self.blunder = personality.blunder_rate() if hasattr(personality, "blunder_rate") else 0.0
        if not self.cm21:
            from .personalities import blunder_for
            self.blunder = max(self.blunder, blunder_for(personality.effective_rating()))
        self.nodes = personality.search_nodes() if hasattr(personality, "search_nodes") else 0
        self.multipv = 4 if self.rnd_level > 0 and not self.cm21 else 1
        self.kansas = getattr(personality, "kansas", 0)
        if self.kansas > 0:
            self.multipv = max(self.multipv, 6)
        self.off = None
        self.last_kansas = None
        self._send("setoption name MultiPV value %d" % self.multipv)
        self._send("isready"); self._wait("readyok")

    def _send(self, s):
        self.proc.stdin.write(s + "\n")
        self.proc.stdin.flush()

    def _options(self):
        names = set()
        for line in self.proc.stdout:
            if line.startswith("uciok"):
                return names
            if line.startswith("option name "):
                names.add(line[12:].split(" type ")[0].strip())
        raise RuntimeError("engine ended")

    def _wait(self, tok):
        for line in self.proc.stdout:
            if line.startswith(tok):
                return line
        raise RuntimeError("engine ended")

    def new_game(self):
        with self.lock:
            self._send("ucinewgame"); self._send("isready"); self._wait("readyok")

    def stop(self):
        try:
            self._send("stop")
        except (OSError, ValueError):
            pass

    def choose(self, moves, movetime_ms=None, clock=None):
        with self.lock:
            self._send("position startpos" + (" moves " + " ".join(moves) if moves else ""))
            go = "go"
            if self.p.max_depth and self.p.max_depth < 99:
                go += " depth %d" % self.p.max_depth
            if self.nodes:
                go += " nodes %d" % (self.nodes * self.multipv)
            elif clock:
                go += " wtime %d btime %d winc %d binc %d" % (clock["wtime"], clock["btime"], clock["winc"], clock["binc"])
            else:
                go += " movetime %d" % (movetime_ms or DEFAULT_MS)
            self._send(go)
            lines = {}
            for line in self.proc.stdout:
                if line.startswith("info") and " multipv " in line and " pv " in line and " score " in line:
                    t = line.split()
                    k = int(t[t.index("multipv") + 1])
                    s = t[t.index("score") + 1:t.index("score") + 3]
                    cp = int(s[1]) if s[0] == "cp" else (100000 - abs(int(s[1]))) * (1 if int(s[1]) > 0 else -1)
                    lines[k] = (cp, t[t.index("pv") + 1])
                elif line.startswith("bestmove"):
                    best = line.split()[1]
                    break
            else:
                return None
        if best in ("(none)", "0000"):
            return None
        if self.blunder > 0 and self.rand.random() < self.blunder:
            root = self._root_moves(moves)
            if root:
                return self.rand.choice(sorted(root))
        if self.kansas > 0 and len(lines) > 1:
            pick = self._kansas_pick(moves, lines, best)
            if pick and pick != best:
                return pick
        r = 0 if self.cm21 else self.rnd_level
        if r > 0 and len(lines) > 1 and self.rand.random() < r / 200:
            top = max(cp for cp, _ in lines.values())
            near = [mv for cp, mv in lines.values() if top - cp <= 10 + 2 * r and mv != best]
            if near:
                return self.rand.choice(near)
        return best

    def _kansas_pick(self, moves, lines, best):
        top = max(cp for cp, _ in lines.values())
        window, reach = 10 + self.kansas // 2, getattr(self.p, "reach", 0)
        b, turn, ep, half, full = K.replay(moves)
        own = set(filter(None, getattr(self.p, "motif", "").split(",")))

        def own_sc(mv):
            return own and K.is_self_capture(b, turn, mv) and K.motif(b, turn, ep, K.find(b, turn, ep, mv)) in own

        cands = [(cp, mv) for cp, mv in lines.values()
                 if top - cp <= window or (reach and top - cp <= window + reach and own_sc(mv))]
        if len(cands) < 2:
            return None
        sc = {mv for _, mv in cands if K.is_self_capture(b, turn, mv)}
        off = self._off_scores(K.to_fen(b, turn, ep, half, full), [mv for _, mv in cands if mv not in sc])

        bonus = {mv: SC_BONUS + reach * 100 // max(1, self.kansas) if own_sc(mv) else SC_BONUS if not own
                 else SC_BONUS // 4 for mv in sc}

        def gain(cp, mv):
            return bonus[mv] if mv in sc else (K.cap(cp) - K.cap(off[mv]) if mv in off else 0)

        cp, mv = max(cands, key=lambda c: c[0] + self.kansas / 100.0 * gain(*c))
        if mv != best:
            self.last_kansas = (mv, best, gain(cp, mv))
        return mv

    def _off_scores(self, fen, cands):
        if not cands:
            return {}
        if self.off is None:
            self.off = subprocess.Popen([BINARY], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.DEVNULL, text=True, bufsize=1)
            for c in ["uci", "setoption name VariantPath value " + VARIANTS, "setoption name UCI_Variant value kramniknosc"] + \
                     ["setoption name %s value %s" % kv for kv in self.p.engine_options().items()]:
                self.off.stdin.write(c + "\n")
        w = self.off.stdin.write
        w("setoption name MultiPV value %d\n" % len(cands))
        w("position fen %s\n" % fen)
        w("go nodes %d searchmoves %s\n" % ((self.nodes or 100000) * len(cands), " ".join(cands)))
        self.off.stdin.flush()
        out = {}
        for line in self.off.stdout:
            if line.startswith("info") and " multipv " in line and " pv " in line and " score " in line:
                t = line.split()
                s = t[t.index("score") + 1:t.index("score") + 3]
                out[t[t.index("pv") + 1]] = int(s[1]) if s[0] == "cp" else (100000 - abs(int(s[1]))) * (1 if int(s[1]) > 0 else -1)
            elif line.startswith("bestmove"):
                break
        return out

    def _root_moves(self, moves):
        with self.lock:
            self._send("position startpos" + (" moves " + " ".join(moves) if moves else ""))
            self._send("go perft 1")
            out = []
            for line in self.proc.stdout:
                if line.startswith("Nodes searched"):
                    return out
                tok = line.split(":")[0].strip()
                if ":" in line and 4 <= len(tok) <= 5:
                    out.append(tok)
        return out

    def close(self):
        if getattr(self, "off", None) is not None:
            try:
                self.off.stdin.write("quit\n"); self.off.stdin.flush(); self.off.wait(timeout=3)
            except Exception:
                self.off.kill()
            for f in (self.off.stdin, self.off.stdout):
                try:
                    f.close()
                except Exception:
                    pass
        try:
            self._send("quit")
            self.proc.wait(timeout=3)
        except Exception:
            self.proc.kill()
        for f in (self.proc.stdin, self.proc.stdout):
            try:
                f.close()
            except Exception:
                pass

NETS = os.path.join(ROOT, "engine", "nets")


def leela_available(net):
    from . import lc0_backend
    return os.access(lc0_backend.choose()[0], os.X_OK) and bool(net) and os.path.exists(net)


class LeelaEngine(PersonalityEngine):

    def __init__(self, personality, seed=None):
        self.p = personality
        self.rand = random.Random(seed)
        self.lock = threading.Lock()
        from . import lc0_backend
        binary, backend, _ = lc0_backend.choose()
        args = [binary, "--weights=" + personality.net, "--backend=" + backend, "--threads=2"]
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                     text=True, bufsize=1, env=lc0_backend.run_env(backend))
        self._send("uci"); self._wait("uciok")
        if personality.randomness:
            self._send("setoption name Temperature value %.2f" % (personality.randomness / 100.0))
            self._send("setoption name TempDecayMoves value 0")
        self.multipv = 1
        self._send("isready"); self._wait("readyok")

    def choose(self, moves, movetime_ms=None, clock=None):
        with self.lock:
            self._send("position startpos" + (" moves " + " ".join(moves) if moves else ""))
            go = "go"
            if getattr(self.p, "nodes", 0):
                go += " nodes %d" % self.p.nodes
            elif clock:
                go += " wtime %d btime %d winc %d binc %d" % (clock["wtime"], clock["btime"], clock["winc"], clock["binc"])
            else:
                go += " movetime %d" % (movetime_ms or DEFAULT_MS)
            self._send(go)
            for line in self.proc.stdout:
                if line.startswith("bestmove"):
                    best = line.split()[1]
                    break
            else:
                return None
        return None if best in ("(none)", "0000") else best
