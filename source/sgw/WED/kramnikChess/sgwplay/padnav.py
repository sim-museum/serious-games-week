# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QEvent, QItemSelectionModel, QObject, QPoint, QRect, Qt
from PyQt6.QtGui import QColor, QKeyEvent, QPainter, QPen
from PyQt6.QtWidgets import (QAbstractButton, QAbstractItemView, QAbstractScrollArea, QAbstractSlider,
                             QAbstractSpinBox, QApplication, QComboBox, QDialog, QLineEdit, QMenu, QTextEdit,
                             QPlainTextEdit, QWidget)

import os

DEBUG = bool(os.environ.get("SGW_PAD_DEBUG"))
ARROWS = {"up": Qt.Key.Key_Up, "down": Qt.Key.Key_Down, "left": Qt.Key.Key_Left, "right": Qt.Key.Key_Right}
_TAKES_ARROWS = (QAbstractItemView, QAbstractSlider, QAbstractSpinBox, QComboBox, QLineEdit, QMenu, QTextEdit,
                 QPlainTextEdit)


def send_key(widget, key, mods=Qt.KeyboardModifier.NoModifier, text=""):
    if widget is None:
        return
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QApplication.sendEvent(widget, QKeyEvent(kind, key, mods, text))


def _owned_by(w, window):
    p = w.parentWidget()
    while p is not None:
        if p is window:
            return True
        p = p.parentWidget()
    return False


def open_box(window):
    popup = QApplication.activePopupWidget()
    if popup is not None:
        return popup
    modal = QApplication.activeModalWidget()
    if modal is not None and modal is not window:
        return modal
    boxes = [w for w in QApplication.topLevelWidgets()
             if w is not window and w.isWindow() and w.isVisible() and not isinstance(w, QMenu)
             and (isinstance(w, QDialog) or w.windowType() == Qt.WindowType.Window) and _owned_by(w, window)]
    active = QApplication.activeWindow()
    if active in boxes:
        return active
    return boxes[-1] if boxes else None


POINTABLE = (QAbstractButton, QAbstractSpinBox, QAbstractSlider, QComboBox, QAbstractItemView, QLineEdit)


class PadFrame(QWidget):

    def __init__(self, parent):
        super().__init__(parent)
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
        p.setPen(QPen(QColor("#ffcc33"), 5))
        p.drawRoundedRect(self.rect_.adjusted(2, 2, -2, -2), 8, 8)
        p.end()


def rect_in(top, w):
    return QRect(w.mapTo(top, QPoint(0, 0)), w.size())


def pointables(top):
    out = []
    for w in top.findChildren(QWidget):
        if not isinstance(w, POINTABLE):
            continue
        try:
            if not w.isVisible() or not w.isEnabled() or w.width() < 8 or w.height() < 8 or w.window() is not top.window():
                continue
        except RuntimeError:
            continue
        p, inside = w.parentWidget(), False
        while p is not None and p is not top:
            if isinstance(p, POINTABLE):
                inside = True
                break
            p = p.parentWidget()
        if not inside and not isinstance(w, PadFrame):
            out.append(w)
    return out


def nearest(top, cands, origin, direction, exclude=None):
    best, best_d = None, None
    for w in cands:
        if w is exclude:
            continue
        r = rect_in(top, w)
        dx, dy = r.center().x() - origin.center().x(), r.center().y() - origin.center().y()
        if direction == "down":
            ok, main, side = r.top() >= origin.bottom() - 2, dy, abs(dx)
        elif direction == "up":
            ok, main, side = r.bottom() <= origin.top() + 2, -dy, abs(dx)
        elif direction == "right":
            ok, main, side = r.left() >= origin.right() - 2 and abs(dy) < max(24, origin.height()), dx, abs(dy)
        else:
            ok, main, side = r.right() <= origin.left() + 2 and abs(dy) < max(24, origin.height()), -dx, abs(dy)
        if not ok or main <= 0:
            continue
        d = main + 2.0 * side
        if best_d is None or d < best_d:
            best, best_d = w, d
    return best


def move_focus(top, focus, direction):
    from PyQt6.QtWidgets import QAbstractButton as _B, QCheckBox as _C
    kinds = (_B, _C, QAbstractSpinBox, QAbstractSlider, QComboBox, QLineEdit, QAbstractItemView)
    if focus is None:
        return False
    def centre(w):
        r = w.rect()
        p = w.mapTo(top, r.center())
        return p.x(), p.y(), w.mapTo(top, r.topLeft()).y(), w.mapTo(top, r.bottomLeft()).y()
    fx, fy, ftop, fbot = centre(focus)
    best, best_d = None, None
    for w in top.findChildren(QWidget):
        if w is focus or not isinstance(w, kinds) or not w.isVisible() or not w.isEnabled():
            continue
        if w.focusPolicy() == Qt.FocusPolicy.NoFocus or w.window() is not top.window():
            continue
        x, y, wtop, wbot = centre(w)
        dx, dy = x - fx, y - fy
        if direction == "down":
            ok, main, side = wtop >= fbot - 2, dy, abs(dx)
        elif direction == "up":
            ok, main, side = wbot <= ftop + 2, -dy, abs(dx)
        elif direction == "right":
            ok, main, side = dx > 4 and abs(dy) < max(20, (fbot - ftop)), dx, abs(dy)
        else:
            ok, main, side = dx < -4 and abs(dy) < max(20, (fbot - ftop)), -dx, abs(dy)
        if not ok or main <= 0:
            continue
        d = main + 2.0 * side
        if best_d is None or d < best_d:
            best, best_d = w, d
    if best is None:
        return False
    best.setFocus(Qt.FocusReason.TabFocusReason)
    return True


def text_area(box):
    best, area = None, 0
    for t in box.findChildren(QAbstractScrollArea):
        if not t.isVisible() or isinstance(t, QAbstractItemView) and not isinstance(t, QTextEdit):
            continue
        if not t.verticalScrollBar().maximum():
            continue
        a = t.width() * t.height()
        if a > area:
            best, area = t, a
    return best


class PadDriver(QObject):
    def __init__(self, pad, window, handler=None, menu_key=(Qt.Key.Key_K, Qt.KeyboardModifier.ControlModifier),
                 parent=None):
        super().__init__(parent or window)
        self.pad = pad
        self.window = window
        self.handler = handler
        self.menu_key = menu_key
        self.enabled = True
        self._ptr = {}
        self._frames = {}
        pad.pressed.connect(self._pressed)

    def detach(self):
        try:
            self.pad.pressed.disconnect(self._pressed)
        except (TypeError, RuntimeError):
            pass

    def target(self):
        return open_box(self.window) or self.window

    def _pressed(self, name, repeat):
        if DEBUG:
            print("[sgwplay] pad %s%s -> %s" % (name, " (repeat)" if repeat else "", type(self.target()).__name__),
                  flush=True)
        if not self.enabled:
            return
        top = self.target()
        if top is self.window and self.handler is not None:
            try:
                if self.handler(name, repeat):
                    return
            except Exception as e:
                print("[sgwplay] pad handler:", e, flush=True)
        self.generic(top, name)

    def pointer_in(self, top):
        w = self._ptr.get(top)
        try:
            if w is not None and w.isVisible() and w.isEnabled() and top.isAncestorOf(w):
                return w
        except RuntimeError:
            pass
        self._ptr.pop(top, None)
        return None

    def _point(self, top, w):
        self._ptr[top] = w
        frame = self._frames.get(top)
        try:
            if frame is None or frame.parentWidget() is not top:
                frame = self._frames[top] = PadFrame(top)
        except RuntimeError:
            frame = self._frames[top] = PadFrame(top)
        frame.show_at(rect_in(top, w))
        if w.focusPolicy() != Qt.FocusPolicy.NoFocus:
            w.setFocus(Qt.FocusReason.TabFocusReason)
        if isinstance(w, QAbstractItemView) and not w.currentIndex().isValid() and w.model() is not None \
                and w.model().rowCount() > 0:
            self._select_row(w, 0)

    @staticmethod
    def _select_row(view, row):
        m = view.model()
        col = max(0, view.currentIndex().column())
        idx = m.index(row, col)
        view.setCurrentIndex(idx)
        sm = view.selectionModel()
        if sm is not None:
            sm.select(idx, QItemSelectionModel.SelectionFlag.ClearAndSelect | QItemSelectionModel.SelectionFlag.Rows)
        view.scrollTo(idx)

    def _row_step(self, view, step):
        m = view.model()
        if m is None or m.rowCount() == 0:
            return False
        cur = view.currentIndex().row()
        new = (0 if step > 0 else m.rowCount() - 1) if cur < 0 else cur + step
        if not 0 <= new < m.rowCount():
            return False
        self._select_row(view, new)
        return True

    def box_generic(self, top, name):
        ptr = self.pointer_in(top)
        focus = top.focusWidget()
        reader = text_area(top)
        amounts = (QAbstractSpinBox, QAbstractSlider)
        if name in ARROWS:
            if ptr is None:
                if reader is not None and name in ("up", "down") and not isinstance(focus, amounts + (QAbstractItemView,)):
                    bar = reader.verticalScrollBar()
                    for _ in range(3):
                        bar.triggerAction(QAbstractSlider.SliderAction.SliderSingleStepSub if name == "up"
                                          else QAbstractSlider.SliderAction.SliderSingleStepAdd)
                    return
                if isinstance(focus, amounts) and name in ("left", "right"):
                    send_key(focus, Qt.Key.Key_Up if name == "right" else Qt.Key.Key_Down)
                    return
                cands = pointables(top)
                if focus in cands:
                    origin = rect_in(top, focus)
                else:
                    c = top.rect().center()
                    origin = QRect(c.x(), c.y(), 1, 1)
                nxt = nearest(top, cands, origin, name) or (focus if focus in cands else None)
                if nxt is None and cands:
                    nxt = min(cands, key=lambda w: (rect_in(top, w).center() - origin.center()).manhattanLength())
                if nxt is not None:
                    self._point(top, nxt)
                return
            if isinstance(ptr, amounts) and name in ("left", "right"):
                send_key(ptr, Qt.Key.Key_Up if name == "right" else Qt.Key.Key_Down)
                return
            if isinstance(ptr, QAbstractItemView) and name in ("up", "down") and self._row_step(ptr, -1 if name == "up" else 1):
                return
            nxt = nearest(top, pointables(top), rect_in(top, ptr), name, exclude=ptr)
            if nxt is not None:
                self._point(top, nxt)
            return
        if name == "a":
            if ptr is not None:
                if isinstance(ptr, QAbstractButton):
                    ptr.animateClick()
                elif isinstance(ptr, QAbstractItemView):
                    idx = ptr.currentIndex()
                    if idx.isValid():
                        ptr.activated.emit(idx)
                        ptr.doubleClicked.emit(idx)
                elif isinstance(ptr, QComboBox):
                    ptr.showPopup()
                else:
                    send_key(ptr, Qt.Key.Key_Return, text="\r")
                return
            if isinstance(focus, QAbstractButton) and focus.isEnabled():
                focus.animateClick()
            else:
                send_key(focus or top, Qt.Key.Key_Return, text="\r")
            return
        if name in ("lt", "rt"):
            target = ptr if isinstance(ptr, amounts) else (focus if ptr is None and isinstance(focus, amounts) else None)
            if target is not None:
                send_key(target, Qt.Key.Key_PageUp if name == "rt" else Qt.Key.Key_PageDown)
            elif isinstance(ptr, QAbstractItemView):
                self._row_step(ptr, -1 if name == "lt" else 1)
            elif reader is not None:
                reader.verticalScrollBar().triggerAction(QAbstractSlider.SliderAction.SliderPageStepSub if name == "lt"
                                                         else QAbstractSlider.SliderAction.SliderPageStepAdd)
            return
        if name == "b":
            self._ptr.pop(top, None)
            send_key(focus or top, Qt.Key.Key_Escape)
            return
        if name in ("rb", "lb"):
            top.focusNextPrevChild(name == "rb")
            return
        if name == "start" and self.menu_key:
            send_key(top, self.menu_key[0], self.menu_key[1])

    def generic(self, top, name):
        if top is not self.window and not isinstance(top, QMenu):
            self.box_generic(top, name)
            return
        focus = top.focusWidget() if hasattr(top, "focusWidget") else None
        if isinstance(top, QMenu):
            focus = top
        reader = text_area(top) if top is not self.window else None
        if reader is not None and not isinstance(focus, (QAbstractSpinBox, QAbstractSlider, QAbstractItemView,
                                                          QComboBox, QLineEdit)):
            bar = reader.verticalScrollBar()
            if name in ("up", "down"):
                bar.triggerAction(QAbstractSlider.SliderAction.SliderSingleStepSub if name == "up"
                                  else QAbstractSlider.SliderAction.SliderSingleStepAdd)
                for _ in range(2):
                    bar.triggerAction(QAbstractSlider.SliderAction.SliderSingleStepSub if name == "up"
                                      else QAbstractSlider.SliderAction.SliderSingleStepAdd)
                return
            if name in ("lt", "rt"):
                bar.triggerAction(QAbstractSlider.SliderAction.SliderPageStepSub if name == "lt"
                                  else QAbstractSlider.SliderAction.SliderPageStepAdd)
                return
            if name in ("left", "right"):
                buttons = [b for b in top.findChildren(QAbstractButton) if b.isVisible() and b.isEnabled()
                           and b.focusPolicy() != Qt.FocusPolicy.NoFocus]
                if buttons:
                    buttons.sort(key=lambda b: (b.mapTo(top, b.rect().topLeft()).y() // 20,
                                                b.mapTo(top, b.rect().topLeft()).x()))
                    i = buttons.index(focus) if focus in buttons else (-1 if name == "right" else 0)
                    buttons[(i + (1 if name == "right" else -1)) % len(buttons)].setFocus(Qt.FocusReason.TabFocusReason)
                return
        if name in ARROWS:
            if isinstance(focus, (QAbstractSpinBox, QAbstractSlider)):
                if name in ("left", "right"):
                    send_key(focus, Qt.Key.Key_Up if name == "right" else Qt.Key.Key_Down)
                elif not move_focus(top, focus, name):
                    top.focusNextPrevChild(name == "down")
            elif isinstance(focus, _TAKES_ARROWS):
                send_key(focus, ARROWS[name])
            elif not move_focus(top, focus, name):
                top.focusNextPrevChild(name in ("down", "right"))
        elif name == "a":
            if isinstance(focus, QAbstractButton) and focus.isEnabled():
                focus.animateClick()
            else:
                send_key(focus or top, Qt.Key.Key_Return, text="\r")
        elif name == "b":
            send_key(focus or top, Qt.Key.Key_Escape)
        elif name == "rb":
            top.focusNextPrevChild(True)
        elif name == "lb":
            top.focusNextPrevChild(False)
        elif name in ("lt", "rt") and isinstance(focus, (QAbstractSpinBox, QAbstractSlider)):
            send_key(focus, Qt.Key.Key_PageUp if name == "rt" else Qt.Key.Key_PageDown)
        elif name == "start" and self.menu_key:
            send_key(top, self.menu_key[0], self.menu_key[1])
