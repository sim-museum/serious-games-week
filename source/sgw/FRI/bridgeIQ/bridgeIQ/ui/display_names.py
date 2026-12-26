# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QEvent, QObject
from PyQt6.QtGui import QIcon
from PyQt6.QtWidgets import (
    QAbstractButton, QApplication, QComboBox, QGroupBox, QLabel, QMessageBox, QTabWidget, QTextEdit,
    QWidget,
)

from backend.bidding_systems import display_text

_installed = False
_polisher = None


class _Polisher(QObject):
    def eventFilter(self, obj, event):
        if event.type() == QEvent.Type.Polish and isinstance(obj, (QLabel, QAbstractButton)):
            try:
                text = obj.text()
                if display_text(text) != text:
                    obj.setText(text)
            except Exception:
                pass
        return False


def _wrap_first_str(cls, name, index=0):
    orig = getattr(cls, name)

    def setter(self, *args, **kw):
        if len(args) > index and isinstance(args[index], str):
            args = args[:index] + (display_text(args[index]),) + args[index + 1:]
        elif index == 0 and len(args) > 1 and isinstance(args[0], QIcon) and isinstance(args[1], str):
            args = (args[0], display_text(args[1])) + args[2:]
        return orig(self, *args, **kw)
    setattr(cls, name, setter)


def install(app=None):
    global _installed
    app = app or QApplication.instance()
    if _installed or app is None:
        return
    _installed = True
    for cls, name, index in (
            (QLabel, "setText", 0),
            (QAbstractButton, "setText", 0),
            (QGroupBox, "setTitle", 0),
            (QWidget, "setWindowTitle", 0),
            (QWidget, "setToolTip", 0),
            (QTextEdit, "setHtml", 0),
            (QTextEdit, "setPlainText", 0),
            (QTextEdit, "setText", 0),
            (QTextEdit, "append", 0),
            (QMessageBox, "setText", 0),
            (QMessageBox, "setInformativeText", 0),
            (QMessageBox, "setDetailedText", 0),
            (QComboBox, "addItem", 0),
            (QComboBox, "insertItem", 1),
            (QComboBox, "setItemText", 1),
            (QTabWidget, "setTabText", 1)):
        _wrap_first_str(cls, name, index)

    orig_items = QComboBox.addItems

    def add_items(self, texts):
        return orig_items(self, [display_text(t) for t in texts])
    QComboBox.addItems = add_items

    global _polisher
    _polisher = _Polisher(app)
    app.installEventFilter(_polisher)

    orig_tab = QTabWidget.addTab

    def add_tab(self, widget, *args):
        args = tuple(display_text(a) if isinstance(a, str) else a for a in args)
        return orig_tab(self, widget, *args)
    QTabWidget.addTab = add_tab
