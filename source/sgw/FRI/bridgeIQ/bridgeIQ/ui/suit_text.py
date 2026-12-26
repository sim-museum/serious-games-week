# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import html
import re

from PyQt6.QtCore import QEvent, QObject, QRectF, Qt
from PyQt6.QtGui import QBrush, QColor, QTextDocument
from PyQt6.QtWidgets import (
    QAbstractItemView, QApplication, QLabel, QMessageBox, QStyle, QStyledItemDelegate,
    QStyleOptionViewItem, QTextEdit,
)

_NAMES = {"♠": "spades", "♥": "hearts", "♦": "diamonds", "♣": "clubs",
          "♤": "spades", "♡": "hearts", "♢": "diamonds", "♧": "clubs"}
_SUITS = "".join(_NAMES)
SUIT_RE = re.compile(f"[{_SUITS}]")
_HTML_RE = re.compile(f"(<[^<>]*color[^<>]*>\\s*)?([{_SUITS}])", re.I)
_LOOKS_HTML = re.compile(r"<[a-zA-Z/!][^<>]*>")


def _display(text):
    try:
        from backend.bidding_systems import display_text
        return display_text(text)
    except Exception:
        return text


def suit_color(symbol: str) -> str:
    from .styles import get_suit_color
    return get_suit_color(_NAMES[symbol])


def _span(symbol: str) -> str:
    return f'<span style="color:{suit_color(symbol)}">{symbol}</span>'


def has_suit(text) -> bool:
    return isinstance(text, str) and bool(SUIT_RE.search(text))


def color_html(text: str) -> str:
    return _HTML_RE.sub(lambda m: m.group(0) if m.group(1) else _span(m.group(2)), text)


def suit_html(text: str) -> str:
    if _LOOKS_HTML.search(text):
        return color_html(text)
    esc = html.escape(text, quote=False).replace("\n", "<br>")
    esc = re.sub(r"  +", lambda m: "&nbsp;" * (len(m.group(0)) - 1) + " ", esc)
    return SUIT_RE.sub(lambda m: _span(m.group(0)), esc)


class SuitColorDelegate(QStyledItemDelegate):

    HIGHLIGHT = QColor("#d3e4f6")

    def initStyleOption(self, option, index):
        super().initStyleOption(option, index)
        option.text = _display(option.text)

    def paint(self, painter, option, index):
        text = _display(index.data(Qt.ItemDataRole.DisplayRole))
        selected = bool(option.state & QStyle.StateFlag.State_Selected)
        plain_cell = (index.data(Qt.ItemDataRole.DecorationRole) is None
                      and index.data(Qt.ItemDataRole.CheckStateRole) is None)
        if text is None:
            text = ""
        if not isinstance(text, str) or not (has_suit(text) or (selected and plain_cell)):
            return super().paint(painter, option, index)
        opt = QStyleOptionViewItem(option)
        self.initStyleOption(opt, index)
        style = opt.widget.style() if opt.widget is not None else QApplication.style()
        opt.text = ""
        opt.state &= ~QStyle.StateFlag.State_Selected
        style.drawControl(QStyle.ControlElement.CE_ItemViewItem, opt, painter, opt.widget)
        if selected:
            painter.fillRect(opt.rect, self.HIGHLIGHT)

        fg = index.data(Qt.ItemDataRole.ForegroundRole)
        if isinstance(fg, QBrush):
            fg = fg.color()
        if not isinstance(fg, QColor):
            fg = opt.palette.color(opt.palette.ColorRole.Text)
        doc = QTextDocument()
        doc.setDefaultFont(opt.font)
        doc.setDocumentMargin(0)
        doc.setHtml(f'<span style="color:{fg.name()}">{suit_html(text)}</span>')

        opt.text = text
        rect = style.subElementRect(QStyle.SubElement.SE_ItemViewItemText, opt, opt.widget)
        if not rect.isValid() or rect.width() < 4:
            rect = opt.rect.adjusted(4, 0, -4, 0)
        size = doc.size()
        align = opt.displayAlignment
        if align & Qt.AlignmentFlag.AlignHCenter:
            x = rect.x() + (rect.width() - size.width()) / 2
        elif align & Qt.AlignmentFlag.AlignRight:
            x = rect.right() - size.width()
        else:
            x = rect.x()
        if align & Qt.AlignmentFlag.AlignTop:
            y = rect.y()
        elif align & Qt.AlignmentFlag.AlignBottom:
            y = rect.bottom() - size.height()
        else:
            y = rect.y() + (rect.height() - size.height()) / 2
        painter.save()
        painter.setClipRect(opt.rect)
        painter.translate(max(x, rect.x()), y)
        doc.drawContents(painter, QRectF(0, 0, max(size.width(), 1), max(size.height(), 1)))
        painter.restore()


class _Polisher(QObject):

    def eventFilter(self, obj, event):
        if event.type() == QEvent.Type.Polish:
            try:
                if isinstance(obj, QAbstractItemView):
                    if type(obj.itemDelegate()) is QStyledItemDelegate:
                        obj.setItemDelegate(SuitColorDelegate(obj))
                elif isinstance(obj, QLabel):
                    if has_suit(obj.text()):
                        obj.setText(obj.text())
            except Exception:
                pass
        return False


_installed = None


def install(app=None):
    global _installed
    app = app or QApplication.instance()
    if _installed is not None or app is None:
        return
    _installed = _Polisher(app)
    app.installEventFilter(_installed)

    label_set = QLabel.setText

    def set_label_text(self, text):
        if has_suit(text) and self.textFormat() != Qt.TextFormat.PlainText:
            text = suit_html(text)
        return label_set(self, text)
    QLabel.setText = set_label_text

    def wrap_html(cls, name):
        orig = getattr(cls, name)

        def setter(self, text, *a, **kw):
            if has_suit(text):
                text = color_html(text) if name == "setHtml" else suit_html(text)
            return orig(self, text, *a, **kw)
        setattr(cls, name, setter)

    wrap_html(QTextEdit, "setHtml")
    wrap_html(QMessageBox, "setText")
    wrap_html(QMessageBox, "setInformativeText")
