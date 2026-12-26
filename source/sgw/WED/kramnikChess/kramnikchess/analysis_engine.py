# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import queue
import subprocess
import threading

from PyQt6.QtCore import QObject, pyqtSignal

from . import analysis, engine as E, insight

MULTIPV = 5
NODES = 400000
THREAT_NODES = 120000
GRAPH_NODES = 30000


class AnalysisEngine(QObject):
    lines = pyqtSignal(int, object, int)
    threat = pyqtSignal(int, object, int)
    graph = pyqtSignal(int, int)

    def __init__(self, parent=None):
        super().__init__(parent)
        self.p = subprocess.Popen([analysis.BINARY], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL, text=True, bufsize=1)
        self.jobs = queue.Queue()
        self.token = 0
        self.lock = threading.Lock()
        for c in ("uci", "setoption name VariantPath value " + analysis.VARIANTS,
                  "setoption name UCI_Variant value kramnik", "isready"):
            self._send(c)
        self._wait("readyok")
        self.alive = True
        self.thread = threading.Thread(target=self._run, daemon=True)
        self.thread.start()

    @staticmethod
    def available():
        return analysis.available()

    def _send(self, s):
        try:
            self.p.stdin.write(s + "\n")
            self.p.stdin.flush()
        except (BrokenPipeError, OSError, ValueError):
            self.alive = False

    def _wait(self, tok):
        for line in self.p.stdout:
            if line.startswith(tok):
                return line
        raise RuntimeError("analysis engine ended")

    def _search(self, fen, nodes, multipv, tok):
        self._send("setoption name MultiPV value %d" % multipv)
        self._send("position fen " + fen)
        self._send("go nodes %d" % nodes)
        best, depth = {}, 0
        stopped = False
        for line in self.p.stdout:
            if line.startswith("bestmove") or not self.alive:
                break
            if not stopped and tok != self.token:
                self._send("stop")
                stopped = True
            if line.startswith("info") and " pv " in line and " score " in line:
                t = line.split()
                k = int(t[t.index("multipv") + 1]) if "multipv" in t else 1
                s = t.index("score")
                cp = mate = None
                if t[s + 1] == "cp":
                    cp = int(t[s + 2])
                else:
                    mate = int(t[s + 2])
                    cp = 10000 - abs(mate) if mate > 0 else -10000 + abs(mate)
                if "depth" in t:
                    depth = int(t[t.index("depth") + 1])
                best[k] = (t[t.index("pv") + 1:], cp, mate)
        return sorted(best.values(), key=lambda x: -x[1]), depth, stopped

    def _run(self):
        while self.alive:
            job = self.jobs.get()
            if job is None:
                break
            kind = job[0]
            try:
                if kind == "position":
                    _, tok, b, turn, ep = job
                    res, depth, stopped = self._search(insight.fen(b, turn, ep), NODES, MULTIPV, tok)
                    if not stopped and tok == self.token:
                        self.lines.emit(tok, res, depth)
                        tres, _d, stopped = self._search(insight.fen(b, E.opp(turn), None), THREAT_NODES, 1, tok)
                        if not stopped and tok == self.token and tres:
                            pv, cp, _m = tres[0]
                            self.threat.emit(tok, pv[0] if pv else None, cp)
                elif kind == "graph":
                    _, tok, ply, b, turn, ep = job
                    if tok != self.token:
                        continue
                    res, _d, stopped = self._search(insight.fen(b, turn, ep), GRAPH_NODES, 1, tok)
                    if res and not stopped:
                        cp = res[0][1]
                        self.graph.emit(ply, cp if turn == "w" else -cp)
            except (OSError, ValueError, RuntimeError, BrokenPipeError):
                self.alive = False
                break

    def analyse(self, b, turn, ep, history_boards=()):
        with self.lock:
            self.token += 1
            tok = self.token
        while True:
            try:
                self.jobs.get_nowait()
            except queue.Empty:
                break
        self.jobs.put(("position", tok, list(b), turn, ep))
        for ply, hb, ht, he in history_boards:
            self.jobs.put(("graph", tok, ply, list(hb), ht, he))
        return tok

    def close(self):
        self.token += 1
        self.jobs.put(None)
        self._send("stop")
        self._send("quit")
        self.alive = False
        try:
            self.p.wait(timeout=3)
        except Exception:
            self.p.kill()
        self.thread.join(timeout=3)
        for f in (self.p.stdin, self.p.stdout):
            try:
                f.close()
            except Exception:
                pass
