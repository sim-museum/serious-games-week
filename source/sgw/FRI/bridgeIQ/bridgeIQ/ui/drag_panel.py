# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QEvent, QObject, QPoint, QSettings, Qt
from PyQt6.QtGui import QCursor
from PyQt6.QtWidgets import QLabel

_SETTINGS = ("bridgeIQ", "layout")


class GripBar(QLabel):

    def __init__(self, title: str, parent=None):
        super().__init__(f"⠿  {title}", parent)
        self.setToolTip("Drag to move this panel off the cards; double-click to put it back")
        self.setCursor(QCursor(Qt.CursorShape.OpenHandCursor))
        self.setStyleSheet(
            "QLabel { background-color: #2b3a4d; color: #eef3f7; padding: 2px 8px;"
            " border-top-left-radius: 5px; border-top-right-radius: 5px;"
            " font: bold 11px 'Arial'; }")
        self.setFixedHeight(20)


class PanelDragger(QObject):

    def __init__(self, panel, key: str, grips=(), on_reset=None):
        super().__init__(panel)
        self.panel = panel
        self.key = key
        self.grips = list(grips)
        self.on_reset = on_reset
        self.active = False
        self._moved = False
        self._offset = QPoint()
        for w in self.grips + [panel]:
            w.installEventFilter(self)
        panel._dragger = self

    def _room(self, host):
        return (max(1, host.width() - self.panel.width()), max(1, host.height() - self.panel.height()))

    def saved_pos(self, host):
        s = QSettings(*_SETTINGS)
        fx, fy = s.value(f"{self.key}/fx"), s.value(f"{self.key}/fy")
        if fx is None or fy is None:
            return None
        try:
            fx, fy = min(1.0, max(0.0, float(fx))), min(1.0, max(0.0, float(fy)))
        except (TypeError, ValueError):
            return None
        rw, rh = self._room(host)
        return QPoint(round(fx * rw), round(fy * rh))

    def _save(self):
        host = self.panel.parentWidget()
        if host is None:
            return
        rw, rh = self._room(host)
        s = QSettings(*_SETTINGS)
        s.setValue(f"{self.key}/fx", self.panel.x() / rw)
        s.setValue(f"{self.key}/fy", self.panel.y() / rh)

    def forget(self):
        s = QSettings(*_SETTINGS)
        s.remove(self.key)

    def _clamped(self, pos: QPoint) -> QPoint:
        host = self.panel.parentWidget()
        if host is None:
            return pos
        x = min(max(0, pos.x()), max(0, host.width() - self.panel.width()))
        y = min(max(0, pos.y()), max(0, host.height() - self.panel.height()))
        return QPoint(x, y)

    def eventFilter(self, obj, event):
        t = event.type()
        if t == QEvent.Type.MouseButtonDblClick and obj in self.grips:
            self.forget()
            if self.on_reset is not None:
                self.on_reset()
            return True
        if t == QEvent.Type.MouseButtonPress and event.button() == Qt.MouseButton.LeftButton:
            host = self.panel.parentWidget()
            if host is None:
                return False
            self.active = True
            self._moved = False
            self._offset = host.mapFromGlobal(event.globalPosition().toPoint()) - self.panel.pos()
            for g in self.grips:
                g.setCursor(QCursor(Qt.CursorShape.ClosedHandCursor))
            self.panel.raise_()
            return True
        if t == QEvent.Type.MouseMove and self.active:
            host = self.panel.parentWidget()
            if host is not None:
                p = self._clamped(host.mapFromGlobal(event.globalPosition().toPoint()) - self._offset)
                if p != self.panel.pos():
                    self._moved = True
                    self.panel.move(p)
            return True
        if t == QEvent.Type.MouseButtonRelease and self.active:
            self.active = False
            for g in self.grips:
                g.setCursor(QCursor(Qt.CursorShape.OpenHandCursor))
            if self._moved:
                self._save()
            return True
        return False
