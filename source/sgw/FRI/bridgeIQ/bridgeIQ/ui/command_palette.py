# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import Qt, QEvent
from PyQt6.QtGui import QAction, QColor, QFont, QKeySequence, QPalette, QShortcut
from PyQt6.QtWidgets import (
    QDialog, QLabel, QLineEdit, QTreeWidget, QTreeWidgetItem, QVBoxLayout, QHeaderView,
    QStyledItemDelegate,
)

KEYS = ("Ctrl+K", "Ctrl+Shift+P")


def _clean(text: str) -> str:
    t = (text or "").replace("&&", "\0").replace("&", "").replace("\0", "&")
    return t.rstrip(".…").strip()


def menu_commands(window):
    out = []
    try:
        bar = window.menuBar()
    except Exception:
        return out

    def walk(actions, where):
        for a in actions:
            if a.isSeparator():
                continue
            menu = a.menu()
            if menu is not None:
                walk(menu.actions(), (where + " › " if where else "") + _clean(a.text()))
            elif a.text():
                out.append((_clean(a.text()), where, a))

    walk(bar.actions(), "")
    return out


class _PlainDelegate(QStyledItemDelegate):
    pass


class _Entry:
    def __init__(self, name, where, run, key="", action=None):
        self.name, self.where, self.run, self.key, self.action = name, where, run, key, action

    def enabled(self):
        return self.action.isEnabled() if self.action is not None else True

    def label(self):
        if self.action is not None and self.action.isCheckable():
            return ("✓ " if self.action.isChecked() else "    ") + self.name
        return self.name


def entries(window):
    out, seen = [], set()
    extra = getattr(window, "palette_commands", None)
    if callable(extra):
        try:
            for item in extra() or []:
                if isinstance(item, QAction):
                    out.append(_Entry(_clean(item.text()), "", item.trigger,
                                      item.shortcut().toString(), item))
                else:
                    name, fn, key, where = (list(item) + ["", ""])[:4]
                    out.append(_Entry(name, where, fn, key))
                seen.add(out[-1].name.lower())
        except Exception:
            pass
    for name, where, act in menu_commands(window):
        if name.lower() in seen and not where:
            continue
        out.append(_Entry(name, where, act.trigger, act.shortcut().toString(
            QKeySequence.SequenceFormat.NativeText), act))
    return out


def matches(entry, query: str) -> bool:
    hay = f"{entry.name} {entry.where} {entry.key}".lower()
    return all(tok in hay for tok in query.lower().split())


class CommandPalette(QDialog):

    def __init__(self, window):
        super().__init__(window, Qt.WindowType.Popup | Qt.WindowType.FramelessWindowHint)
        self.window_ = window
        self.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, True)
        self.setObjectName("commandPalette")
        self.setStyleSheet(
            "#commandPalette { background: #1e2530; border: 2px solid #4a90d9; border-radius: 8px; }"
            "QLineEdit { background: #10151c; color: #f0f0f0; border: 1px solid #3a4a5a;"
            " border-radius: 5px; padding: 8px; font-size: 16pt; }"
            "QTreeWidget { background: #161c24; color: #e8e8e8; border: none; font-size: 13pt; }"
            "QTreeWidget::item { padding: 5px 4px; }"
            "QTreeWidget::item:selected, QTreeWidget::item:selected:!active { background: #2f5f93;"
            " color: #fff; }"
            "QLabel { color: #8a9aaa; font-size: 10pt; }")
        v = QVBoxLayout(self)
        v.setContentsMargins(10, 10, 10, 8)
        v.setSpacing(6)
        self.search = QLineEdit()
        self.search.setPlaceholderText("Type a command (compare, deal, score, keys…)")
        self.search.textChanged.connect(self._fill)
        self.search.installEventFilter(self)
        v.addWidget(self.search)
        self.list = QTreeWidget()
        self.list.setColumnCount(3)
        self.list.setHeaderHidden(True)
        self.list.setRootIsDecorated(False)
        self.list.setUniformRowHeights(True)
        self.list.setItemDelegate(_PlainDelegate(self.list))
        pal = self.list.palette()
        for grp in (QPalette.ColorGroup.Active, QPalette.ColorGroup.Inactive):
            pal.setColor(grp, QPalette.ColorRole.Highlight, QColor("#2f5f93"))
            pal.setColor(grp, QPalette.ColorRole.HighlightedText, QColor("#ffffff"))
        self.list.setPalette(pal)
        self.list.itemActivated.connect(lambda *_: self._run())
        h = self.list.header()
        h.setStretchLastSection(False)
        h.setSectionResizeMode(0, QHeaderView.ResizeMode.Stretch)
        h.setSectionResizeMode(1, QHeaderView.ResizeMode.ResizeToContents)
        h.setSectionResizeMode(2, QHeaderView.ResizeMode.ResizeToContents)
        v.addWidget(self.list, 1)
        hint = QLabel("↑ ↓ choose    Enter run    Esc close    — every menu command is here")
        v.addWidget(hint)
        self._entries = entries(window)
        self._fill("")
        w = min(900, max(560, int(window.width() * 0.6)))
        hgt = min(620, max(360, int(window.height() * 0.7)))
        self.resize(w, hgt)
        top = window.mapToGlobal(window.rect().topLeft())
        self.move(top.x() + (window.width() - w) // 2, top.y() + 60)
        self.search.setFocus()

    def _fill(self, query):
        self.list.clear()
        first = None
        for e in self._entries:
            if query and not matches(e, query):
                continue
            it = QTreeWidgetItem([e.label(), e.where, e.key])
            it.setData(0, Qt.ItemDataRole.UserRole, e)
            it.setForeground(1, QColor("#8a9aaa"))
            it.setForeground(2, QColor("#ffd27a"))
            if not e.enabled():
                for c in range(3):
                    it.setForeground(c, QColor("#5a6470"))
            self.list.addTopLevelItem(it)
            if first is None and e.enabled():
                first = it
        if first is not None:
            self.list.setCurrentItem(first)

    def _run(self):
        it = self.list.currentItem()
        if it is None:
            return
        e = it.data(0, Qt.ItemDataRole.UserRole)
        if e is None or not e.enabled():
            return
        self.close()
        try:
            e.run()
        except Exception as ex:
            print(f"[palette] {e.name}: {ex}")

    def _move(self, step):
        n = self.list.topLevelItemCount()
        if n == 0:
            return
        idx = self.list.indexOfTopLevelItem(self.list.currentItem()) if self.list.currentItem() else -1
        idx = max(0, min(n - 1, idx + step))
        self.list.setCurrentItem(self.list.topLevelItem(idx))

    def eventFilter(self, obj, event):
        if obj is self.search and event.type() == QEvent.Type.KeyPress:
            k = event.key()
            if k in (Qt.Key.Key_Down, Qt.Key.Key_Up):
                self._move(1 if k == Qt.Key.Key_Down else -1)
                return True
            if k in (Qt.Key.Key_PageDown, Qt.Key.Key_PageUp):
                self._move(8 if k == Qt.Key.Key_PageDown else -8)
                return True
            if k in (Qt.Key.Key_Return, Qt.Key.Key_Enter):
                self._run()
                return True
            if k == Qt.Key.Key_Escape:
                self.close()
                return True
        return super().eventFilter(obj, event)


def open_palette(window, query=""):
    pal = CommandPalette(window)
    if query:
        pal.search.setText(query)
    pal.show()
    pal.raise_()
    pal.activateWindow()
    pal.search.setFocus()
    window._command_palette = pal
    return pal


def install(window, keys=KEYS):
    out = []
    for k in keys:
        sc = QShortcut(QKeySequence(k), window)
        sc.setContext(Qt.ShortcutContext.WindowShortcut)
        sc.activated.connect(lambda w=window: open_palette(w))
        out.append(sc)
    window._command_palette_shortcuts = out
    return out


__all__ = ["install", "open_palette", "entries", "menu_commands", "CommandPalette", "KEYS", "QFont"]
