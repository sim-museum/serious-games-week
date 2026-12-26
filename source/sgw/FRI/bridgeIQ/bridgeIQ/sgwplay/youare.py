# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QEvent, QObject, Qt, QTimer
from PyQt6.QtGui import QAction
from PyQt6.QtWidgets import (QApplication, QFrame, QLabel, QLineEdit, QMenu, QPlainTextEdit, QTextEdit, QVBoxLayout,
                             QWidget)

from .padscreens import chip

PLACE_COLOURS = ["#2f6fd6", "#d23c3c", "#2e9d48", "#c98a00", "#8e44ad", "#16a3a3", "#d35400", "#5d6d7e"]
CARD_SECONDS = 8


def colour(index):
    return PLACE_COLOURS[index % len(PLACE_COLOURS)] if index is not None and index >= 0 else "#5d6d7e"


def _typing(w):
    return isinstance(w, (QLineEdit, QTextEdit, QPlainTextEdit))


class _Overlay(QFrame):

    def __init__(self, window):
        super().__init__(window)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.text = QLabel(self)
        self.text.setTextFormat(Qt.TextFormat.RichText)
        self.text.setWordWrap(True)
        lay = QVBoxLayout(self)
        lay.setContentsMargins(22, 16, 22, 16)
        lay.addWidget(self.text)
        self.hide()

    def show_html(self, html, border):
        self.setStyleSheet("_Overlay, QFrame { background: rgba(20, 24, 28, 235); border: 4px solid %s; "
                           "border-radius: 14px; } QLabel { color: #f2f2f2; border: none; background: transparent; }"
                           % border)
        self.text.setText(html)
        self.place()
        self.show()
        self.raise_()

    def place(self):
        win = self.parentWidget()
        w = min(max(420, win.width() // 2), win.width() - 40)
        self.setFixedWidth(w)
        self.adjustSize()
        self.move((win.width() - w) // 2, max(20, (win.height() - self.height()) // 3))


class YouAre(QObject):
    def __init__(self, window, game_title, controls_key=Qt.Key.Key_F1):
        super().__init__(window)
        self.window = window
        self.game_title = game_title
        self.controls_key = controls_key
        self.name, self.what, self.colour_index = "", "", None
        self.keyboard_rows, self.pad_rows, self.players = [], [], []
        self.device = "keyboard"
        self.card = _Overlay(window)
        self.players_view = _Overlay(window)
        self.label = QLabel(window)
        self.label.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.label.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.label.hide()
        self.banner = QLabel(window)
        self.banner.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents)
        self.banner.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.banner.setStyleSheet("QLabel { background: rgba(20, 24, 28, 230); color: #fff; font-size: 14pt; "
                                  "padding: 8px 18px; border-radius: 10px; }")
        self.banner.hide()
        self._banner_timer = QTimer(self)
        self._banner_timer.setSingleShot(True)
        self._banner_timer.timeout.connect(self.banner.hide)
        self._timer = QTimer(self)
        self._timer.setSingleShot(True)
        self._timer.timeout.connect(self.card.hide)
        self._pad = None
        self.enabled = True
        self.on_menu = None
        self.menu = None
        window.installEventFilter(self)
        QApplication.instance().installEventFilter(self)

    def set_enabled(self, on):
        self.enabled = bool(on)
        if not on:
            for w in (self.card, self.players_view, self.label, self.banner):
                w.hide()

    def set_you(self, name, what, colour_index=None, device="keyboard"):
        self.name, self.what, self.colour_index, self.device = name or "", what or "", colour_index, device
        if not self.what:
            self.label.hide()
            return
        c = colour(colour_index)
        who = ("%s: " % self.name) if self.name else ""
        self.label.setText("<b>%s%s</b>" % (who, self.what))
        self.label.setStyleSheet("QLabel { background: %s; color: white; padding: 3px 12px; border-radius: 8px; }" % c)
        self.label.adjustSize()
        self._place_label()
        self.label.show()
        self.label.raise_()

    def say(self, text, seconds=6):
        if not self.enabled:
            return
        self.banner.setText(text)
        self.banner.adjustSize()
        self.banner.move(max(10, (self.window.width() - self.banner.width()) // 2), 40)
        self.banner.show()
        self.banner.raise_()
        self._banner_timer.start(int(seconds * 1000))

    def show_menu(self, items):
        m = QMenu(self.window)
        m.setStyleSheet("QMenu { font-size: 14pt; padding: 6px; } QMenu::item { padding: 8px 28px; }")
        for text, fn in items:
            a = QAction(text, m)
            a.triggered.connect(fn)
            m.addAction(a)
        m.addSeparator()
        m.addAction(QAction("Back to the game", m))
        self.menu = m
        size = m.sizeHint()
        centre = self.window.mapToGlobal(self.window.rect().center())
        m.popup(centre - type(centre)(size.width() // 2, size.height() // 2))
        return m

    @staticmethod
    def who_left(before, after, computer_mark="(computer)"):
        now = {n for n in after.values() if n and n != computer_mark}
        out = []
        for place, name in before.items():
            if name and name != computer_mark and name not in now and after.get(place) != name:
                out.append((name, place, after.get(place) in (None, computer_mark)))
        return out

    def set_controls(self, keyboard_rows, pad_rows):
        self.keyboard_rows, self.pad_rows = list(keyboard_rows), list(pad_rows)

    def set_players(self, rows):
        self.players = list(rows)
        if self.players_view.isVisible():
            self.show_players()

    def controls_html(self):
        rows = self.pad_rows if self.device != "keyboard" else self.keyboard_rows
        keys = []
        for k, text in rows:
            k_html = chip(k) if self.device != "keyboard" else (
                "<span style='background:#444;color:#fff;font-weight:bold;border-radius:5px;padding:1px 7px;'>%s</span>"
                % k)
            keys.append("<tr><td style='padding:3px 12px 3px 0;'>%s</td><td style='padding:3px 0;'>%s</td></tr>"
                        % (k_html, text))
        return ("<div style='font-size:13pt;margin:8px 0 4px 0;'><b>Your controls</b></div>"
                "<table style='font-size:12pt;'>%s</table>" % "".join(keys))

    def card_html(self):
        c = colour(self.colour_index)
        name = (" (%s)" % self.name) if self.name else ""
        return ("<div style='font-size:22pt;'><b>You are: <span style='color:%s;'>%s</span></b>%s</div>"
                "<div style='color:#bbb;margin-bottom:10px;'>%s</div>%s"
                % (c, self.what or "-", name, self.game_title, self.controls_html()))

    def show_card(self, seconds=CARD_SECONDS):
        self.card.show_html(self.card_html(), colour(self.colour_index))
        if seconds:
            self._timer.start(int(seconds * 1000))
        else:
            self._timer.stop()

    def toggle_card(self):
        if self.card.isVisible():
            self.card.hide()
        else:
            self.show_card(seconds=0)

    def players_html(self):
        rows = "".join("<tr><td style='padding:3px 16px 3px 0;'><b>%s</b></td><td style='padding:3px 16px 3px 0;'>%s"
                       "</td><td style='color:#bbb;'>%s</td></tr>" % (p, n or "-", h) for p, n, h in self.players)
        return ("<div style='font-size:16pt;margin-bottom:8px;'><b>Who is playing</b> "
                "<span style='color:#bbb;font-size:11pt;'>(%s)</span></div><table style='font-size:12pt;'>%s</table>"
                "%s" % (self.game_title, rows or "<tr><td>Only you, with the computer.</td></tr>",
                        self.controls_html()))

    def show_players(self):
        self.players_view.show_html(self.players_html(), colour(self.colour_index))

    def attach_pad(self, pad):
        self._pad = pad
        pad.pressed.connect(self._pad_pressed)
        pad.released.connect(self._pad_released)

    def _pad_pressed(self, name, repeat):
        if self.enabled and not repeat and name in ("lb", "rb") and self._pad.is_held("lb") and self._pad.is_held("rb"):
            self.show_players()

    def _pad_released(self, name):
        if name in ("lb", "rb"):
            self.players_view.hide()

    def _place_label(self):
        self.label.move(self.window.width() - self.label.width() - 12, 6)

    def _ours(self):
        return QApplication.activeWindow() is self.window and not _typing(QApplication.focusWidget())

    def eventFilter(self, obj, ev):
        t = ev.type()
        if obj is self.window and t == QEvent.Type.Resize:
            self._place_label()
            for o in (self.card, self.players_view):
                if o.isVisible():
                    o.place()
            return False
        if not self.enabled or t not in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease) or not self._ours():
            return False
        key = ev.key()
        if key == Qt.Key.Key_Tab and not ev.modifiers():
            if ev.isAutoRepeat():
                return True
            if t == QEvent.Type.KeyPress:
                self.show_players()
            else:
                self.players_view.hide()
            return True
        if key == Qt.Key.Key_Escape and t == QEvent.Type.KeyPress and not ev.modifiers() and self.on_menu is not None:
            return bool(ev.isAutoRepeat() or self.on_menu())
        if self.controls_key is not None and key == self.controls_key and t == QEvent.Type.KeyPress:
            if not ev.isAutoRepeat():
                self.toggle_card()
            return True
        return False
