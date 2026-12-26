# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import math
import os

from PyQt6.QtCore import QPointF, QRectF, QSettings, Qt, pyqtSignal
from PyQt6.QtGui import (QBrush, QColor, QFont, QImage, QPainter, QPainterPath, QPen, QPixmap, QPolygonF,
                         QRadialGradient, QTransform)
from PyQt6.QtWidgets import QWidget

from . import engine as E

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "assets")

FRAME2D, FRAME2D_TEXT = QColor("#12506e"), QColor("#a9cbe0")
LIGHT, DARK = QColor("#dcdfdf"), QColor("#aab4b3")
LAST, SEL = QColor(150, 180, 245, 120), QColor(90, 160, 255, 150)
MOVE_DOT, ENEMY_RING, SELF_RING = QColor(20, 20, 20, 90), QColor("#d04040"), QColor("#9b4dca")
PAD_CURSOR = "#1e88e5"
ZONE = {"danger": QColor(220, 40, 40, 85), "safe": QColor(40, 170, 70, 75),
        "own": QColor(40, 170, 70, 60), "opp": QColor(220, 40, 40, 60), "contested": QColor(230, 170, 30, 70)}
ARROW = {"capture": QColor(215, 40, 40, 200), "pin": QColor(215, 40, 40, 200), "defend": QColor(40, 160, 70, 200),
         "check": QColor(170, 70, 200, 210)}
OPENING_COLOURS = {1: QColor("#3fbf4f"), 2: QColor("#ef8a1c"), 3: QColor("#a64fc4")}


def loss_colour(loss, rank=0):
    if rank == 1 or loss <= 5:
        return QColor("#2f7de1")
    for lim, col in ((30, "#2ecc40"), (80, "#a8c800"), (150, "#f0a000"), (300, "#ef5a1f")):
        if loss <= lim:
            return QColor(col)
    return QColor("#b0339a")


def show_targets_setting():
    return str(QSettings("sim-museum", "kramnikChess").value("show_targets", "false")).lower() == "true"


def opening_colour(rank):
    return OPENING_COLOURS[min(3, max(1, rank))]


class BoardMarks:

    def _init_state(self):
        self.board = E.init_board()
        self.orient = "w"
        self.last = None
        self.selected = None
        self.targets = []
        self.show_targets = show_targets_setting()
        self.hints = []
        self.book = {}
        self.book_to = {}
        self.preview = []
        self.zones = {}
        self.arrows = []
        self.faded = set()
        self.cands = []
        self.heat = {}
        self.font_family = "DejaVu Sans"
        self._hover = -1
        self.pad_cursor = None
        self.pad_cursor_live = True

    def _rc(self, i):
        r, c = i >> 3, i & 7
        return (c, r) if self.orient == "w" else (7 - c, 7 - r)

    def _sq(self, dc, dr):
        r, c = (dr, dc) if self.orient == "w" else (7 - dr, 7 - dc)
        return r * 8 + c

    def _targets(self):
        out = {}
        for m in (self.targets if self.show_targets else ()):
            out.setdefault(m.to, m.kind)
        return out

    def _marks(self, p, cell, i, targets, hint_to):
        sq = cell.width()
        h = self.heat.get(i)
        if h:
            c = QColor(40, 170, 70) if h > 0 else QColor(220, 50, 40)
            c.setAlpha(int(25 + 110 * min(1.0, abs(h))))
            p.fillRect(cell, c)
        if self.last and i in (self.last.frm, self.last.to):
            p.fillRect(cell, LAST)
        if i == self.selected:
            p.fillRect(cell, SEL)
        if i in self.zones:
            p.fillRect(cell, ZONE[self.zones[i]])
        if i in self.book and self.board[i]:
            c = QColor(opening_colour(self.book[i]))
            g = QRadialGradient(cell.center(), sq * 0.5)
            c.setAlpha(235)
            g.setColorAt(0.0, c)
            g.setColorAt(0.82, c)
            c2 = QColor(c)
            c2.setAlpha(0)
            g.setColorAt(1.0, c2)
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(QBrush(g))
            p.drawEllipse(cell.center(), sq * 0.48, sq * 0.48)
            p.setBrush(Qt.BrushStyle.NoBrush)

    def _marks_over(self, p, cell, i, targets, hint_to):
        sq = cell.width()
        here = [cd for cd in self.cands if cd[1] == i]
        if here:
            frm, to, loss, rank = min(here, key=lambda cd: cd[2])
            col = loss_colour(loss, rank)
            r = sq * 0.27
            ctr = QPointF(cell.right() - r * 1.05, cell.top() + r * 1.05)
            p.setPen(QPen(QColor(255, 255, 255, 235), sq * 0.03))
            p.setBrush(col)
            p.drawEllipse(ctr, r, r)
            p.setBrush(Qt.BrushStyle.NoBrush)
            label = "%d" % rank if rank == 1 else ("%.1f" % (loss / 100.0)).replace("0.", ".")
            self._text(p, QRectF(ctr.x() - r, ctr.y() - r, 2 * r, 2 * r), label, QColor("white"), fill=0.6)
        if i in self.book_to:
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(opening_colour(self.book_to[i]))
            p.drawEllipse(cell.center(), sq * 0.12, sq * 0.12)
        elif i in hint_to:
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(opening_colour(3))
            p.drawEllipse(cell.center(), sq * 0.09, sq * 0.09)
        kind = targets.get(i)
        if kind == "move":
            p.setPen(Qt.PenStyle.NoPen)
            p.setBrush(MOVE_DOT)
            p.drawEllipse(cell.center(), sq * 0.15, sq * 0.15)
        elif kind:
            p.setPen(QPen(SELF_RING if kind == "self" else ENEMY_RING, max(0.02, sq * 0.07)))
            p.setBrush(Qt.BrushStyle.NoBrush)
            p.drawEllipse(cell.center(), sq * 0.42, sq * 0.42)
        p.setBrush(Qt.BrushStyle.NoBrush)
        if i == self.pad_cursor:
            col = QColor(PAD_CURSOR)
            if not self.pad_cursor_live:
                col.setAlpha(110)
            p.setPen(QPen(col, max(0.02, sq * 0.075)))
            inset = sq * 0.06
            p.drawRect(cell.adjusted(inset, inset, -inset, -inset))
            p.setPen(Qt.PenStyle.NoPen)

    def _arrow(self, p, a, b, colour, sq, fat=False, dotted=False, label=""):
        dx, dy = b.x() - a.x(), b.y() - a.y()
        n = math.hypot(dx, dy) or 1.0
        ux, uy = dx / n, dy / n
        width = sq * (0.13 if fat else 0.075)
        head = sq * (0.34 if fat else 0.28)
        tip = QPointF(b.x() - ux * sq * 0.16, b.y() - uy * sq * 0.16)
        base = QPointF(tip.x() - ux * head, tip.y() - uy * head)
        pen = QPen(colour, width)
        pen.setCapStyle(Qt.PenCapStyle.RoundCap)
        if dotted:
            pen.setStyle(Qt.PenStyle.DotLine)
        p.setPen(pen)
        p.drawLine(QPointF(a.x() + ux * sq * 0.2, a.y() + uy * sq * 0.2), base)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(colour)
        w = head * 0.62
        p.drawPolygon(QPolygonF([tip, QPointF(base.x() - uy * w, base.y() + ux * w),
                                 QPointF(base.x() + uy * w, base.y() - ux * w)]))
        p.setBrush(Qt.BrushStyle.NoBrush)
        if label:
            r = sq * 0.2
            c = QPointF(a.x() + dx * 0.5, a.y() + dy * 0.5)
            p.setPen(QPen(QColor(255, 255, 255, 230), sq * 0.025))
            p.setBrush(colour)
            p.drawEllipse(c, r, r)
            p.setBrush(Qt.BrushStyle.NoBrush)
            self._text(p, QRectF(c.x() - r, c.y() - r, 2 * r, 2 * r), label, QColor("white"))

    def _text(self, p, rect, text, colour, bold=True, fill=0.62):
        f = QFont(self.font_family)
        f.setPixelSize(100)
        f.setBold(bold)
        path = QPainterPath()
        path.addText(0, 0, f, text)
        br = path.boundingRect()
        if br.height() <= 0:
            return
        k = rect.height() * fill / 100.0
        t = QTransform()
        t.translate(rect.center().x() - br.center().x() * k, rect.center().y() - br.center().y() * k)
        t.scale(k, k)
        p.fillPath(t.map(path), colour)

    def _all_arrows(self, p, centre, sq):
        for frm, to, kind, weight in self.arrows:
            self._arrow(p, centre(frm), centre(to), ARROW[kind], sq, fat=weight == "fat", dotted=kind == "pin")
        for frm, to, rank, label in self.preview:
            c = QColor(opening_colour(rank))
            c.setAlpha(215)
            self._arrow(p, centre(frm), centre(to), c, sq, label=label)

    STATE = ("board", "orient", "last", "selected", "targets", "hints", "book", "book_to", "preview", "zones", "arrows",
             "faded", "cands", "heat", "show_targets")

    def copy_state(self, other):
        for k in self.STATE:
            setattr(self, k, getattr(other, k))


class BoardWidget(BoardMarks, QWidget):
    clicked = pyqtSignal(int)
    hovered = pyqtSignal(int)
    style = "2d"

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setMinimumSize(360, 360)
        self.setMouseTracking(True)
        self._init_state()
        self._pix2d = {}

    def geometry_(self):
        side = min(self.width(), self.height())
        sq = side / 9.1
        frame = sq * 0.55
        ox = (self.width() - side) / 2 + frame
        oy = (self.height() - side) / 2 + frame
        return ox, oy, sq

    def square_at(self, x, y):
        ox, oy, sq = self.geometry_()
        dc, dr = int((x - ox) // sq), int((y - oy) // sq)
        if not (0 <= dc < 8 and 0 <= dr < 8):
            return None
        return self._sq(dc, dr)

    def mousePressEvent(self, ev):
        i = self.square_at(ev.position().x(), ev.position().y())
        if i is not None:
            self.clicked.emit(i)

    def mouseMoveEvent(self, ev):
        i = self.square_at(ev.position().x(), ev.position().y())
        i = -1 if i is None else i
        if i != self._hover:
            self._hover = i
            self.hovered.emit(i)

    def leaveEvent(self, _ev):
        if self._hover != -1:
            self._hover = -1
            self.hovered.emit(-1)

    def paintEvent(self, _ev):
        p = QPainter(self)
        p.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.SmoothPixmapTransform
                         | QPainter.RenderHint.TextAntialiasing)
        self._paint2d(p)
        p.end()

    def _piece2d(self, piece, size):
        key = (piece, size)
        pm = self._pix2d.get(key)
        if pm is None:
            src = QPixmap(os.path.join(ASSETS, "pieces2d", "%s%s.png" % (piece[0], piece[1].upper())))
            pm = src.scaled(size, size, Qt.AspectRatioMode.KeepAspectRatio,
                            Qt.TransformationMode.SmoothTransformation) if not src.isNull() else src
            self._pix2d[key] = pm
        return pm

    def _paint2d(self, p):
        ox, oy, sq = self.geometry_()
        frame = sq * 0.55
        outer = QRectF(ox - frame, oy - frame, sq * 8 + 2 * frame, sq * 8 + 2 * frame)
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(FRAME2D)
        p.drawRoundedRect(outer, sq * 0.12, sq * 0.12)
        targets = self._targets()
        hint_to = {m.to for m in self.hints}
        size = max(8, int(sq * 0.94))
        for dr in range(8):
            for dc in range(8):
                i = self._sq(dc, dr)
                r, c = i >> 3, i & 7
                cell = QRectF(ox + dc * sq, oy + dr * sq, sq, sq)
                p.fillRect(cell, LIGHT if (r + c) % 2 == 0 else DARK)
                self._marks(p, cell, i, targets, hint_to)
                piece = self.board[i]
                if piece:
                    pm = self._piece2d(piece, size)
                    if i in self.faded:
                        p.setOpacity(0.45)
                    if not pm.isNull():
                        p.drawPixmap(QPointF(cell.center().x() - pm.width() / 2, cell.center().y() - pm.height() / 2), pm)
                    else:
                        p.setPen(QColor("#111"))
                        p.setFont(QFont(self.font_family, max(10, int(sq * 0.6))))
                        p.drawText(cell, Qt.AlignmentFlag.AlignCenter, E.GLYPH[piece[0]][piece[1]])
                    p.setOpacity(1.0)
                self._marks_over(p, cell, i, targets, hint_to)
        files = "ABCDEFGH" if self.orient == "w" else "HGFEDCBA"
        for k in range(8):
            self._text(p, QRectF(ox + k * sq, oy + 8 * sq, sq, frame), files[k], FRAME2D_TEXT, bold=False, fill=0.5)
            rank = 8 - k if self.orient == "w" else k + 1
            self._text(p, QRectF(ox - frame, oy + k * sq, frame, sq), str(rank), FRAME2D_TEXT, bold=False,
                       fill=0.5 * frame / sq)
        centre = lambda i: QPointF(ox + (self._rc(i)[0] + 0.5) * sq, oy + (self._rc(i)[1] + 0.5) * sq)
        self._all_arrows(p, centre, sq)
