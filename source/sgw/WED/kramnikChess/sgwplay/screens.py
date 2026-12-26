# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtGui import QGuiApplication


def count():
    return max(1, len(QGuiApplication.screens()))


def labels():
    out = []
    for i, s in enumerate(_ordered()):
        g = s.geometry()
        size = "%dx%d" % (g.width(), g.height())
        out.append("Monitor %d (%s)" % (i + 1, "%s, %s" % (s.name(), size) if s.name() else size))
    return out


def _ordered():
    screens = list(QGuiApplication.screens())
    primary = QGuiApplication.primaryScreen()
    if primary in screens:
        screens.remove(primary)
        screens.insert(0, primary)
    return screens[:1] + sorted(screens[1:], key=lambda s: (s.geometry().x(), s.geometry().y()))


def screen(index):
    screens = _ordered()
    return screens[index] if 0 <= index < len(screens) else (screens[0] if screens else None)


def place(window, index, maximize=True):
    s = screen(index)
    if s is None:
        return
    g = s.availableGeometry()
    handle = window.windowHandle()
    if handle is not None:
        handle.setScreen(s)
    if window.isMaximized() or window.isFullScreen():
        window.showNormal()
    w = min(window.width(), g.width())
    h = min(window.height(), g.height())
    window.setGeometry(g.x() + (g.width() - w) // 2, g.y() + (g.height() - h) // 2, w, h)
    if maximize:
        window.showMaximized()
    else:
        window.show()
