# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from dataclasses import dataclass
from typing import Callable

from PyQt6.QtCore import QPoint, QRect, Qt, QTimer
from PyQt6.QtGui import QColor, QPainter, QPen
from PyQt6.QtWidgets import QAbstractButton, QLabel, QToolBar, QWidget

GLYPH = {"a": ("A", "#2e9d48"), "b": ("B", "#d23c3c"), "x": ("X", "#2f6fd6"), "y": ("Y", "#d9a400"),
         "lb": ("LB", "#666"), "rb": ("RB", "#666"), "back": ("Back", "#666"), "start": ("Start", "#666"),
         "dpad": ("✚", "#666"), "lt": ("LT", "#666"), "rt": ("RT", "#666")}
STEP = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}


def chip(button):
    text, colour = GLYPH.get(button, (button.upper(), "#666"))
    return ("<span style='background:%s;color:white;font-weight:bold;border-radius:9px;padding:1px 7px;'>%s</span>"
            % (colour, text))


@dataclass
class Screen:
    name: str
    is_on: Callable[[], bool]
    show: Callable[[], object]
    board: bool = False


class CellFrame(QWidget):

    def __init__(self, window):
        super().__init__(window)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.setAttribute(Qt.WidgetAttribute.WA_NoSystemBackground)
        self.rect_ = QRect()
        self.hide()

    def show_at(self, rect):
        self.rect_ = rect
        self.setGeometry(self.parentWidget().rect())
        self.raise_()
        self.show()
        self.update()

    def paintEvent(self, _e):
        if self.rect_.isNull():
            return
        p = QPainter(self)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.setPen(QPen(QColor("#ffcc33"), 6))
        p.drawRoundedRect(self.rect_.adjusted(3, 3, -3, -3), 10, 10)
        p.end()


class PadKey(QToolBar):

    def __init__(self, window):
        super().__init__("Gamepad", window)
        self.setObjectName("sgwplay_pad_key")
        self.setMovable(False)
        self.setFloatable(False)
        self.label = QLabel()
        self.label.setTextFormat(Qt.TextFormat.RichText)
        self.label.setStyleSheet("QLabel { font-size: 15px; padding: 4px 8px; }")
        self.addWidget(self.label)
        self.setStyleSheet("QToolBar { background: #1d2a22; border-top: 2px solid #3c6; } QLabel { color: #eee; }")
        window.addToolBar(Qt.ToolBarArea.BottomToolBarArea, self)
        self.show()
        self.last = ""
        self._fade = QTimer(self)
        self._fade.setSingleShot(True)
        self._fade.timeout.connect(self._clear_last)
        self.parts = ("", "")

    def show_parts(self, screens_html, commands_html):
        self.parts = (screens_html, commands_html)
        self._render()

    def pressed(self, name):
        self.last = name
        self._render()
        self._fade.start(900)

    def _clear_last(self):
        self.last = ""
        self._render()

    def _render(self):
        dot = ("<span style='color:#ffcc33;font-weight:bold;'>● %s</span>&nbsp;&nbsp;"
               % GLYPH.get(self.last, (self.last.upper(),))[0]) if self.last else \
            "<span style='color:#557;'>●</span>&nbsp;&nbsp;"
        sep = " &nbsp;&nbsp;│&nbsp;&nbsp; " if self.parts[0] else ""
        self.label.setText("<b>Your pad</b>&nbsp; %s%s%s%s" % (dot, self.parts[0], sep, self.parts[1]))


class ScreenPad:
    def __init__(self, window, screens, zoom_module=None, commands=None, start_label="every command", zoom_button="a",
                 swallow=()):
        self.window = window
        self.screens = list(screens)
        self.nz = zoom_module
        self.commands = commands or (lambda i: [])
        self.start_label = start_label
        self.swallow = tuple(swallow)
        self.zoom_button = zoom_button
        self.mark = None
        self.pointer = None
        self.cell = {}
        self.frame = CellFrame(window)
        self.key = PadKey(window)
        self._timer = QTimer(window)
        self._timer.timeout.connect(self.refresh)
        self._timer.start(400)
        self._last_screen = None
        self.refresh()

    def current(self):
        for i, s in enumerate(self.screens):
            try:
                if i and s.is_on():
                    return i
            except RuntimeError:
                pass
        return 0

    def zoomed(self):
        inst = getattr(self.nz, "_instance", None) if self.nz else None
        return inst is not None and inst.overlay_for(self.window) is not None

    def _clickables(self):
        out = []
        for w in self.window.findChildren(QAbstractButton):
            try:
                if (not w.isVisible() or not w.isEnabled() or w.width() < 8 or w.height() < 8
                        or w.window() is not self.window or self.key.isAncestorOf(w)):
                    continue
            except RuntimeError:
                continue
            out.append(w)
        return out

    def _rect(self, w):
        return QRect(w.mapTo(self.window, QPoint(0, 0)), w.size())

    def point(self, direction):
        cands = self._clickables()
        if not cands:
            return False
        if self.pointer in cands:
            o = self._rect(self.pointer)
        else:
            c = self.window.rect().center()
            o = QRect(c.x(), c.y(), 1, 1)
        best, best_d = None, None
        for w in cands:
            if w is self.pointer:
                continue
            r = self._rect(w)
            dx, dy = r.center().x() - o.center().x(), r.center().y() - o.center().y()
            if direction == "down":
                ok, main, side = r.top() >= o.bottom() - 2, dy, abs(dx)
            elif direction == "up":
                ok, main, side = r.bottom() <= o.top() + 2, -dy, abs(dx)
            elif direction == "right":
                ok, main, side = r.left() >= o.right() - 2 and abs(dy) < max(24, o.height()), dx, abs(dy)
            else:
                ok, main, side = r.right() <= o.left() + 2 and abs(dy) < max(24, o.height()), -dx, abs(dy)
            if not ok or main <= 0:
                continue
            d = main + 2.0 * side
            if best_d is None or d < best_d:
                best, best_d = w, d
        if best is None:
            return self.pointer is not None
        self.pointer = best
        self.refresh()
        return True

    def go(self, i):
        i %= len(self.screens)
        self.pointer = None
        self._unzoom()
        self.screens[i].show()
        QTimer.singleShot(60, self.refresh)

    def _pane_rect(self, col, row):
        if not self.nz:
            return QRect()
        pane = self.nz.board_pane(self.window, self.nz.DIGIT[(col, row)])
        if pane is None or not pane.isVisible():
            return QRect()
        tl = pane.mapTo(self.window, pane.rect().topLeft())
        return QRect(tl, pane.size())

    def _zoom(self, col, row):
        inst = getattr(self.nz, "_instance", None) if self.nz else None
        if inst is not None:
            inst.zoom(self.window, col, row)

    def _unzoom(self):
        inst = getattr(self.nz, "_instance", None) if self.nz else None
        if inst is not None and inst.overlay_for(self.window) is not None:
            inst.restore(self.window)
            return True
        return False

    def pointing(self):
        try:
            return self.pointer is not None and self.pointer.isVisible() and self.pointer.isEnabled()
        except RuntimeError:
            return False

    def handle(self, name, repeat):
        self.key.pressed(name)
        i = self.current()
        if self.pointer is not None and not self.pointing():
            self.pointer = None
        if self.pointing() and name not in ("lb", "rb", "start"):
            if name in STEP:
                self.point(name)
            elif name == "a" and not repeat:
                self.pointer.animateClick()
                QTimer.singleShot(150, self.refresh)
            elif name == "b":
                self.pointer = None
                self.refresh()
            return True
        if name in ("lb", "rb") and not repeat:
            self.go(i + (1 if name == "rb" else -1))
            return True
        for button, _label, fn in self.commands(i):
            if button == name and fn is not None:
                if not repeat:
                    fn()
                    QTimer.singleShot(60, self.refresh)
                return True
        if name in STEP and not self.screens[i].board:
            return self.point(name)
        if self.screens[i].board:
            col, row = self.cell.get(i, (1, 1))
            if name in STEP:
                dc, dr = STEP[name]
                col, row = max(0, min(2, col + dc)), max(0, min(2, row + dr))
                self.cell[i] = (col, row)
                if self.zoomed():
                    self._unzoom()
                    self._zoom(col, row)
                self.refresh()
                return True
            if name == self.zoom_button and not repeat:
                if self.zoomed():
                    self._unzoom()
                else:
                    self._zoom(col, row)
                self.refresh()
                return True
            if name == "b" and not repeat:
                if not self._unzoom():
                    self.go(0)
                self.refresh()
                return True
        return name in self.swallow

    def refresh(self):
        if self.key.isHidden():
            self.frame.hide()
            return
        try:
            i = self.current()
        except RuntimeError:
            return
        s = self.screens[i]
        if self.pointing():
            self.frame.show_at(self._rect(self.pointer))
            name = (self.pointer.text() or self.pointer.toolTip() or "this button").replace("&", "").split("\n")[0]
            self.key.show_parts("<b>%s</b>" % name[:40],
                                "&nbsp;&nbsp; ".join(["%s move to another button" % chip("dpad"),
                                                      "%s press it" % chip("a"), "%s stop pointing" % chip("b")]))
            return
        from .padnav import open_box, text_area
        box = open_box(self.window)
        if box is not None and box.isVisible():
            self.frame.hide()
            title = box.windowTitle() or "this box"
            cmds = ["%s point at a button or list (a list: up / down its rows; an amount: left / right)" % chip("dpad"),
                    "%s press / open it" % chip("a"), "%s close" % chip("b")]
            if text_area(box) is not None:
                cmds.insert(1, "%s %s scroll" % (chip("lt"), chip("rt")))
            self.key.show_parts("<b>%s</b>" % title, "&nbsp;&nbsp; ".join(cmds))
            return
        if s.board and not self.zoomed():
            r = self._pane_rect(*self.cell.get(i, (1, 1)))
            if r.isNull():
                self.frame.hide()
            else:
                self.frame.show_at(r)
        else:
            w = None
            try:
                w = self.mark() if self.mark is not None else None
            except RuntimeError:
                w = None
            if w is not None and w.isVisible() and not s.board:
                self.frame.show_at(QRect(w.mapTo(self.window, w.rect().topLeft()), w.size()))
            else:
                self.frame.hide()
        tabs = []
        for k, sc in enumerate(self.screens):
            if k == i:
                tabs.append("<span style='background:#3c6;color:#000;font-weight:bold;padding:1px 6px;'>%s</span>"
                            % sc.name)
            else:
                tabs.append("<span style='color:#9a9;'>%s</span>" % sc.name)
        screens_html = ("%s %s %s" % (chip("lb"), " ".join(tabs), chip("rb")) if len(self.screens) > 1
                        else "")
        cmds = ["%s %s" % (chip(b), label) for b, label, _fn in self.commands(i)]
        if s.board:
            z = chip(self.zoom_button)
            if self.zoomed():
                cmds += ["%s next pane" % chip("dpad"), "%s back to the board" % z, "%s back" % chip("b")]
            else:
                cmds += ["%s choose a pane" % chip("dpad"), "%s magnify it" % z,
                         "%s back to %s" % (chip("b"), self.screens[0].name)]
        if self.start_label:
            cmds.append("%s %s" % (chip("start"), self.start_label))
        self.key.show_parts(screens_html, "&nbsp;&nbsp; ".join(cmds))
