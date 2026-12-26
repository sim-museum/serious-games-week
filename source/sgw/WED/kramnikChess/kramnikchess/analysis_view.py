# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math

from PyQt6.QtCore import QPointF, QRectF, QSettings, Qt, pyqtSignal
from PyQt6.QtGui import QColor, QFont, QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import (QAbstractItemView, QCheckBox, QGridLayout, QHeaderView, QLabel, QListWidget,
                             QListWidgetItem, QScrollArea, QTableWidget, QTableWidgetItem, QVBoxLayout, QWidget)

from . import engine as E, insight
from .boardview import loss_colour

THREAT_MIN = 150

TOGGLES = (
    ("moves", "Suggested moves", False, "The engine's best moves: the table, the dots on the board, and the best move "
     "in the headline. Off, you find the move yourself."),
    ("book", "Opening book", True, "The grandmasters' moves in this position, as a list: click a move to play it."),
    ("bookboard", "Book on board", False, "The opening book on the board: its moves ringed, and the line under "
     "the pointer drawn as numbered arrows."),
    ("eval", "Evaluation", False, "Who stands better, and the graph over the game."),
    ("threat", "Threat", False, "What the opponent would play if it were their move, as a red arrow."),
    ("advice", "General advice", True, "The ideas that fit the position, most urgent first."),
    ("rows", "Imbalances", False, "The two sides' material, pawns, pieces and king, side by side."),
    ("heat", "Control map", False, "Who controls each square: green yours, red theirs."),
)


MOVES_TEXT = ("<b>Suggested moves</b> <span style='color:gray'>(dots on the board: blue best, then green → purple "
              "as a move gives more away; point at a row for its line, click to play)</span>")
MOVES_NOT_YOURS = ("<b>Suggested moves</b> <span style='color:gray'>: for your own moves only, not the "
                   "computer's.</span>")


def _store():
    return QSettings("sim-museum", "kramnikChess")


class EvalGraph(QWidget):
    clicked = pyqtSignal(int)

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setMinimumHeight(120)
        self.evals = {}
        self.current = 0
        self.plies = 0
        self.now = None

    def set(self, evals, plies, current, now):
        self.evals, self.plies, self.current, self.now = dict(evals), plies, current, now
        self.update()

    @staticmethod
    def squash(cp):
        return math.tanh((cp or 0) / 500.0)

    def mousePressEvent(self, ev):
        w = self.width() - 34
        if self.plies <= 0 or ev.position().x() < 30:
            return
        ply = round((ev.position().x() - 30) / max(1, w) * self.plies)
        self.clicked.emit(max(0, min(self.plies, ply)))

    def paintEvent(self, _ev):
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        W, H = self.width(), self.height()
        p.fillRect(self.rect(), QColor("#1c2230"))
        v = self.squash(self.now) if self.now is not None else 0.0
        split = H * (1 - (v + 1) / 2)
        p.fillRect(QRectF(4, 4, 18, split - 4), QColor("#2a2a2a"))
        p.fillRect(QRectF(4, split, 18, H - 4 - split), QColor("#f2f2f2"))
        if self.now is not None:
            f = QFont(self.font())
            f.setPixelSize(10)
            p.setFont(f)
            p.setPen(QColor("#ffcc66"))
            txt = ("M" if abs(self.now) >= 9000 else "%+.1f" % (self.now / 100.0))
            p.drawText(QRectF(0, H / 2 - 7, 26, 14), Qt.AlignmentFlag.AlignCenter, txt)
        x0, w = 30, W - 34
        p.setPen(QPen(QColor("#556070"), 1))
        p.drawLine(QPointF(x0, H / 2), QPointF(x0 + w, H / 2))
        if self.plies > 0 and self.evals:
            path = QPainterPath()
            pts = sorted((k, cp) for k, cp in self.evals.items() if k <= self.plies)
            for n, (k, cp) in enumerate(pts):
                pt = QPointF(x0 + w * k / self.plies, H / 2 - (H / 2 - 6) * self.squash(cp))
                if n == 0:
                    path.moveTo(pt)
                else:
                    path.lineTo(pt)
            p.setPen(QPen(QColor("#7fb2ff"), 2))
            p.drawPath(path)
            for k, cp in pts:
                if k > 0 and (k - 1) in self.evals:
                    swing = (self.evals[k] - self.evals[k - 1]) * (1 if k % 2 == 1 else -1)
                    if swing < -150:
                        p.setBrush(QColor("#ef5a1f"))
                        p.setPen(Qt.PenStyle.NoPen)
                        p.drawEllipse(QPointF(x0 + w * k / self.plies, H / 2 - (H / 2 - 6) * self.squash(cp)), 3.5, 3.5)
            cx = x0 + w * self.current / self.plies
            p.setPen(QPen(QColor("#ffcc66"), 1, Qt.PenStyle.DashLine))
            p.drawLine(QPointF(cx, 2), QPointF(cx, H - 2))
        p.end()


class AnalysisPanel(QWidget):

    def __init__(self, main):
        super().__init__(main)
        self.main = main
        self.engine = None
        self.fs = None
        self.pos = None
        self.lines = []
        self.threat_move = None
        self.threat_cp = None
        self.evals = {}
        self.selected = None
        self.hover_line = None
        self.allowed = True
        self.for_human = True
        self._ideas = []
        outer = QVBoxLayout(self)
        outer.setContentsMargins(0, 0, 0, 0)
        scroll = QScrollArea()
        scroll.setWidgetResizable(True)
        body = self._body = QWidget()
        v = QVBoxLayout(body)
        v.setContentsMargins(2, 2, 6, 2)
        scroll.setWidget(body)
        outer.addWidget(scroll)
        head = QLabel("Analysis")
        head.setStyleSheet("font-size: 15pt; font-weight: bold")
        v.addWidget(head)
        self.boxes = {}
        grid = QGridLayout()
        grid.setContentsMargins(0, 0, 0, 4)
        for i, (key, label, default, tip) in enumerate(TOGGLES):
            b_ = QCheckBox(label)
            b_.setToolTip(tip)
            b_.setChecked(default)
            b_.toggled.connect(lambda on, k=key: self._toggled(k, on))
            grid.addWidget(b_, i // 3, i % 3)
            self.boxes[key] = b_
        self.show_cands, self.show_threat, self.show_heat = self.boxes["moves"], self.boxes["threat"], self.boxes["heat"]
        v.addLayout(grid)
        self.book_box = None
        self.title = QLabel()
        self.title.setWordWrap(True)
        self.title.setTextFormat(Qt.TextFormat.RichText)
        self.title.setStyleSheet("QLabel { background: #fff7e0; border: 1px solid #e0c060; border-radius: 4px; "
                                 "padding: 6px; font-size: 13pt; }")
        v.addWidget(self.title)
        self._v = v
        self.graph = EvalGraph()
        self.graph.clicked.connect(lambda ply: self.main.go_to(ply))
        v.addWidget(self.graph)
        lab = self.moves_lab = QLabel(MOVES_TEXT)
        lab.setWordWrap(True)
        v.addWidget(lab)
        self.table = QTableWidget(0, 4)
        self.table.setHorizontalHeaderLabels(["Move", "Eval", "Loss", "Line"])
        self.table.verticalHeader().setVisible(False)
        self.table.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.table.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.table.setMouseTracking(True)
        self.table.cellEntered.connect(lambda r, _c: self._show_line(r))
        self.table.cellClicked.connect(lambda r, _c: self._play(r))
        hh = self.table.horizontalHeader()
        for c, mode in enumerate((QHeaderView.ResizeMode.ResizeToContents,) * 3 + (QHeaderView.ResizeMode.Stretch,)):
            hh.setSectionResizeMode(c, mode)
        self.table.setMinimumHeight(170)
        v.addWidget(self.table)
        self.threat = QLabel()
        self.threat.setWordWrap(True)
        self.threat.setTextFormat(Qt.TextFormat.RichText)
        v.addWidget(self.threat)
        lab = self.ideas_lab = QLabel("<b>General advice</b> <span style='color:gray'>(click one to see its squares)</span>")
        v.addWidget(lab)
        self.ideas = QListWidget()
        self.ideas.setWordWrap(True)
        self.ideas.itemClicked.connect(lambda it: self._pick(("idea", self.ideas.row(it))))
        self.ideas.setMinimumHeight(220)
        v.addWidget(self.ideas)
        lab = self.rows_lab = QLabel("<b>Imbalances</b> <span style='color:gray'>(click a row to see it on the board)</span>")
        v.addWidget(lab)
        self.rows = QTableWidget(0, 3)
        self.rows.setHorizontalHeaderLabels(["", "White", "Black"])
        self.rows.verticalHeader().setVisible(False)
        self.rows.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.rows.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.rows.cellClicked.connect(lambda r, _c: self._pick(("row", r)))
        self.rows.setWordWrap(True)
        hh = self.rows.horizontalHeader()
        hh.setSectionResizeMode(0, QHeaderView.ResizeMode.ResizeToContents)
        hh.setSectionResizeMode(1, QHeaderView.ResizeMode.Stretch)
        hh.setSectionResizeMode(2, QHeaderView.ResizeMode.Stretch)
        self.rows.setMinimumHeight(330)
        v.addWidget(self.rows)
        self.reading = QLabel()
        self.reading.setWordWrap(True)
        self.reading.setStyleSheet("color: gray")
        v.addWidget(self.reading)
        v.addStretch()
        self._apply()

    def add_book(self, box):
        self._v.insertWidget(self._v.indexOf(self.title) + 1, box)
        self.book_box = box
        self._apply()

    def on(self, key):
        return self.boxes[key].isChecked()

    def moves_on(self):
        return self.on("moves") and self.for_human

    def asked(self):
        return any(b_.isChecked() for b_ in self.boxes.values())

    def needs_engine(self):
        return any(self.on(k) for k in ("moves", "eval", "threat"))

    def _toggled(self, key, on):
        if self.needs_engine():
            self.pos = None
        else:
            self.stop()
        if key in ("moves", "threat"):
            self.hover_line = None
            self._fill_ideas()
        self._apply()
        self._title()
        self.main.render()

    def _apply(self):
        self.moves_lab.setText(MOVES_TEXT if self.for_human else MOVES_NOT_YOURS)
        self.moves_lab.setVisible(self.on("moves"))
        self.table.setVisible(self.moves_on())
        for key, ws in (("eval", (self.graph,)),
                        ("threat", (self.threat,)), ("advice", (self.ideas_lab, self.ideas, self.reading)),
                        ("rows", (self.rows_lab, self.rows))):
            for w in ws:
                w.setVisible(self.on(key))
        if self.book_box is not None:
            self.book_box.setVisible(self.on("book"))
        asked = self.asked()
        self.title.setVisible(asked)
        self._body.adjustSize()
        self.setMaximumHeight(16777215 if asked else self._body.sizeHint().height() + 6)

    def start(self):
        if self.engine is None:
            from .analysis_engine import AnalysisEngine
            if not AnalysisEngine.available():
                return False
            try:
                self.engine = AnalysisEngine(self)
            except (OSError, RuntimeError):
                self.engine = None
                return False
            self.engine.lines.connect(self._got_lines)
            self.engine.threat.connect(self._got_threat)
            self.engine.graph.connect(self._got_graph)
        return True

    def stop(self):
        if self.engine is not None:
            self.engine.close()
            self.engine = None

    def update_position(self, board, turn, ep, ply, history, allowed, for_human=True):
        self.allowed = allowed
        if for_human != self.for_human:
            self.for_human = for_human
            self.hover_line = None
            self._apply()
            self._fill_ideas()
            self._title()
        if not allowed:
            self.pos = None
            self.title.setText("<span style='color:gray'>No analysis during a rated game or against another "
                               "player.</span>")
            self.table.setRowCount(0)
            self.rows.setRowCount(0)
            self.ideas.clear()
            self.threat.setText("")
            return
        key = (tuple(board), turn, ep)
        if self.pos is not None and self.pos[4] == key:
            self.graph.set(self.evals, len(history) - 1 if history else ply, ply, self._now())
            return
        self.pos = (list(board), turn, ep, ply, key)
        self.lines, self.threat_move, self.threat_cp = [], None, None
        self.selected, self.hover_line = None, None
        self.fs = insight.features(board, turn)
        self._fill_rows()
        self._fill_ideas()
        self.table.setRowCount(0)
        self.threat.setText("<span style='color:gray'>Looking for their threat…</span>")
        self._title()
        missing = [h for h in history if h[0] not in self.evals and h[0] != ply]
        if not self.needs_engine():
            self.threat.setText("")
        elif self.start():
            self.engine.analyse(board, turn, ep, missing[-60:])
        else:
            self.title.setText("The analysis engine is not built (engine/build_engine.sh); the imbalances and ideas "
                               "below still apply.")
        self.graph.set(self.evals, len(history) - 1 if history else ply, ply, self._now())

    def _now(self):
        return self.evals.get(self.pos[3]) if self.pos else None

    def _got_lines(self, tok, res, depth):
        if self.pos is None or self.engine is None or tok != self.engine.token:
            return
        b, turn, ep, ply, _k = self.pos
        out = []
        for pv, cp, mate in res:
            mv, bb, tt, ee, seq = None, b, turn, ep, []
            for u in pv[:8]:
                m = insight.move_of(bb, tt, ee, u)
                if m is None:
                    break
                seq.append((m, E.san_of(bb, m, ee)))
                bb, ee, tt = E.apply_move(bb, m), E.ep_after(m), E.opp(tt)
            if not seq:
                continue
            out.append((seq[0][0], seq[0][1], cp, mate, seq))
        if not out:
            return
        self.lines = out
        best = out[0][2]
        self.evals[ply] = best if turn == "w" else -best
        self.table.setRowCount(len(out))
        from .openings import line_text
        for r, (m, san, cp, mate, seq) in enumerate(out):
            loss = max(0, best - cp)
            ev = ("mate in %d" % abs(mate)) if mate else "%+.2f" % ((cp if turn == "w" else -cp) / 100.0)
            cells = [san, ev, "best" if r == 0 else "-%.2f" % (loss / 100.0), line_text(seq[1:], ply + 1)]
            for c, text in enumerate(cells):
                it = QTableWidgetItem(text)
                if c == 0:
                    it.setBackground(loss_colour(loss, 1 if r == 0 else 0))
                    it.setForeground(QColor("white"))
                    f = it.font()
                    f.setBold(True)
                    it.setFont(f)
                self.table.setItem(r, c, it)
        self._fill_ideas()
        self._title()
        self.main.render()

    def _got_threat(self, tok, uci, cp):
        if self.pos is None or self.engine is None or tok != self.engine.token:
            return
        b, turn, ep, ply, _k = self.pos
        m = insight.move_of(b, E.opp(turn), None, uci) if uci else None
        from .coach import move_outcome
        gain = 0
        real = False
        if m is not None:
            them = E.opp(turn)
            won = move_outcome(b, them, None, m) if m.kind != "self" else 0
            check = E.in_check(E.apply_move(b, m), turn)
            mate = cp is not None and cp >= 9000
            real = won >= 1 or check or mate
            gain = won * 100 if won >= 1 else (cp or 0)
        self.threat_move = m if real else None
        self.threat_cp = cp
        if real:
            them = "White" if turn == "b" else "Black"
            them_name = "White" if turn == "b" else "Black"
            what = ("mate" if cp is not None and cp >= 9000 else "check" if E.in_check(E.apply_move(b, m), turn)
                    else "winning about %d pawn%s" % (gain // 100, "" if gain // 100 == 1 else "s"))
            self.threat.setText("<b style='color:#c03030'>Threat:</b> if it were %s's move: <b>%s</b> (%s)"
                                % (them_name, E.san_of(b, m, None), what))
        else:
            self.threat.setText("<b>Threat:</b> <span style='color:gray'>nothing serious; a free move would not win "
                                "them anything.</span>")
        self._fill_ideas()
        self._title()
        self.main.render()

    def _got_graph(self, ply, cp):
        self.evals[ply] = cp
        if self.pos is not None:
            self.graph.set(self.evals, max(self.evals) if self.evals else 0, self.pos[3], self._now())

    def _title(self):
        if self.pos is None or self.fs is None:
            return
        b, turn, ep, ply, _k = self.pos
        side = "White" if turn == "w" else "Black"
        t = self._ideas[0][0] if self._ideas and self.on("advice") else ""
        ev = ""
        if self.lines and self.on("eval"):
            cp = self.lines[0][2]
            mate = self.lines[0][3]
            if mate:
                ev = "%s mates in %d" % (side if mate > 0 else ("Black" if turn == "w" else "White"), abs(mate))
            else:
                s = cp / 100.0
                ev = ("about level" if abs(s) < 0.4 else "%s is better (%+.1f)" % (side, s) if s > 0
                      else "%s is worse (%+.1f)" % (side, s))
        if self.lines and self.moves_on():
            ev += (" · " if ev else "") + "best: <b>%s</b>" % self.lines[0][1]
        self.title.setText("<b>%s to move.</b> %s%s" % (side, t, ("<br>" + ev) if ev else ""))

    def _fill_rows(self):
        rs = insight.rows(self.fs)
        self._rows = rs
        self.rows.setRowCount(len(rs))
        for r, (key, label, wv, bv, edge) in enumerate(rs):
            for c, text in enumerate((label, wv, bv)):
                it = QTableWidgetItem(text)
                if c and edge == ("w" if c == 1 else "b"):
                    it.setBackground(QColor(60, 180, 90, 70))
                    f = it.font()
                    f.setBold(True)
                    it.setFont(f)
                self.rows.setItem(r, c, it)
        self.rows.resizeRowsToContents()

    def _fill_ideas(self):
        if self.pos is None:
            return
        b, turn, ep, ply, _k = self.pos
        best = self.lines[0][0] if self.lines and self.moves_on() else None
        self._ideas = insight.ideas(b, self.fs, best=best, threat=self.threat_move if self.on("threat") else None)
        self.ideas.clear()
        for title, text, src, _z, _a in self._ideas:
            it = QListWidgetItem("%s — %s" % (title, text))
            it.setToolTip("Further reading: " + insight.SOURCES.get(src, src))
            self.ideas.addItem(it)
        srcs = sorted({insight.SOURCES[i[2]] for i in self._ideas if i[2] in insight.SOURCES})
        self.reading.setText("Further reading: " + "; ".join(srcs) if srcs else "")

    def _pick(self, what):
        self.selected = None if self.selected == what else what
        self.main.render()

    def _show_line(self, r):
        self.hover_line = r if 0 <= r < len(self.lines) else None
        self.main.render()

    def leaveEvent(self, ev):
        if self.hover_line is not None:
            self.hover_line = None
            self.main.render()
        super().leaveEvent(ev)

    def _play(self, r):
        g = self.main.game
        if not (0 <= r < len(self.lines)) or self.main.review is not None or g.over or not g.local_to_move():
            return
        m = self.lines[r][0]
        legal = [x for x in g.legal() if x.frm == m.frm and x.to == m.to and x.promo == m.promo]
        if legal:
            self.hover_line = None
            self.main.do_move(legal[0])

    def decorate(self, bw):
        bw.cands, bw.heat = [], {}
        if not self.allowed or self.pos is None:
            return
        b, turn, ep, ply, _k = self.pos
        if list(bw.board) != b:
            return
        if self.moves_on() and self.lines:
            best = self.lines[0][2]
            bw.cands = [(m.frm, m.to, max(0, best - cp), k + 1) for k, (m, _s, cp, _mt, _seq) in enumerate(self.lines)]
        zones, arrows = {}, []
        if self.selected and self.selected[0] == "row" and self.fs is not None and self.selected[1] < len(self._rows):
            zones, arrows = insight.overlay(self.fs, self._rows[self.selected[1]][0])
        elif self.selected and self.selected[0] == "idea" and self.selected[1] < len(self._ideas):
            zones, arrows = dict(self._ideas[self.selected[1]][3]), list(self._ideas[self.selected[1]][4])
        if self.show_threat.isChecked() and self.threat_move is not None:
            arrows = arrows + [(self.threat_move.frm, self.threat_move.to, "capture", "fat")]
        if self.show_heat.isChecked():
            me = turn
            for s in range(64):
                a = len(insight.attackers(b, s, me)) - len(insight.attackers(b, s, E.opp(me)))
                if a:
                    bw.heat[s] = max(-1.0, min(1.0, a / 3.0))
        bw.zones = zones or bw.zones
        bw.arrows = arrows
        if self.hover_line is not None and self.hover_line < len(self.lines):
            seq = self.lines[self.hover_line][4]
            bw.preview = [(m.frm, m.to, 1 if j % 2 == 0 else 3, str(j + 1)) for j, (m, _s) in enumerate(seq[:6])]
