# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QEvent, QObject, QPoint, QPointF, QRect, QRectF, Qt, QTimer
from PyQt6.QtGui import QColor, QFont, QMouseEvent, QPainter, QPixmap, QRegion, QWheelEvent
from PyQt6.QtWidgets import (
    QAbstractSpinBox, QApplication, QComboBox, QLineEdit, QPlainTextEdit, QTextEdit, QWidget,
)

_K = Qt.Key
CELLS = {
    _K.Key_7: (0, 0), _K.Key_8: (1, 0), _K.Key_9: (2, 0),
    _K.Key_4: (0, 1), _K.Key_5: (1, 1), _K.Key_6: (2, 1),
    _K.Key_1: (0, 2), _K.Key_2: (1, 2), _K.Key_3: (2, 2),
    _K.Key_Home: (0, 0), _K.Key_Up: (1, 0), _K.Key_PageUp: (2, 0),
    _K.Key_Left: (0, 1), _K.Key_Clear: (1, 1), _K.Key_Right: (2, 1),
    _K.Key_End: (0, 2), _K.Key_Down: (1, 2), _K.Key_PageDown: (2, 2),
}
FKEYS = {
    _K.Key_F7: (0, 0), _K.Key_F8: (1, 0), _K.Key_F9: (2, 0),
    _K.Key_F4: (0, 1), _K.Key_F5: (1, 1), _K.Key_F6: (2, 1),
    _K.Key_F1: (0, 2), _K.Key_F2: (1, 2), _K.Key_F3: (2, 2),
}
FLIP_PAD = (_K.Key_0, _K.Key_Insert)
FLIP_F = _K.Key_F10
DIGIT = {(0, 0): 7, (1, 0): 8, (2, 0): 9, (0, 1): 4, (1, 1): 5, (2, 1): 6, (0, 2): 1, (1, 2): 2, (2, 2): 3}
CELL_OF = {d: c for c, d in DIGIT.items()}

MIN_KID = 0.012
MIN_COVER = 0.12
PANEL_MAX = 0.55
WRAPPER = 0.85
TILE = 0.20
MIN_GAIN = 1.3
HOME_GAIN = 1.08


def _area(r: QRect) -> int:
    return max(0, r.width()) * max(0, r.height())


def _rect_in(window: QWidget, w: QWidget, clip: QRect) -> QRect:
    return QRect(w.mapTo(window, QPoint(0, 0)), w.size()).intersected(clip)


def _kids(window: QWidget, node: QWidget, clip: QRect, skip) -> list:
    floor = MIN_KID * window.width() * window.height()
    out = []
    for c in node.children():
        if (not isinstance(c, QWidget) or c is skip or isinstance(c, ZoomOverlay) or c.isWindow()
                or not c.isVisible()):
            continue
        r = _rect_in(window, c, clip)
        if _area(r) >= floor and min(r.width(), r.height()) >= 20:
            out.append((c, r))
    return out


def _choose(kids: list, cell: QRect):
    best, best_score, floor = None, 0.0, MIN_COVER * _area(cell)
    for i, (w, r) in enumerate(kids):
        part = r.intersected(cell)
        cover = _area(part)
        for _w2, r2 in kids[i + 1:]:
            cover -= _area(part.intersected(r2))
        if cover <= floor:
            continue
        score = cover * (cover / max(1, _area(r)))
        if score > best_score:
            best, best_score = (w, r), score
    return best


def _gain(full: QRect, r: QRect) -> float:
    return min(full.width() / max(1, r.width()), full.height() / max(1, r.height()))


def _whole(full: QRect, r: QRect, col: int, row: int) -> bool:
    g = _gain(full, r)
    return g >= MIN_GAIN or (g >= HOME_GAIN and _home_cell(full, r) == (col, row))


def _home_cell(full: QRect, r: QRect) -> tuple:
    c = r.center()
    return (min(2, max(0, int(3 * c.x() / max(1, full.width())))),
            min(2, max(0, int(3 * c.y() / max(1, full.height())))))


def pick(window: QWidget, col: int, row: int, skip=None):
    full = window.rect()
    total = _area(full)
    if total <= 0:
        return window, None
    cw, ch = full.width() / 3.0, full.height() / 3.0
    cell = QRect(int(col * cw), int(row * ch), int(cw), int(ch))
    node, nrect = window, full
    while True:
        kids = _kids(window, node, nrect, skip)
        got = _choose(kids, cell) if kids else None
        if got is None:
            break
        w, r = got
        if (node is not window and _area(nrect) <= PANEL_MAX * total and _area(r) >= WRAPPER * _area(nrect)
                and not _kids(window, w, r, skip)):
            break
        if _area(r) < WRAPPER * _area(nrect) and _area(nrect) <= PANEL_MAX * total:
            tiles = sum(1 for _w, kr in kids if _area(kr) >= TILE * _area(nrect))
            if tiles < 2 and _whole(full, nrect, col, row):
                break
        node, nrect = w, r
    if node is not window and _area(nrect) <= PANEL_MAX * total and (
            _whole(full, nrect, col, row)
            or min(nrect.width(), nrect.height()) < 0.25 * min(full.width(), full.height())):
        return node, None
    rw, rh = min(nrect.width(), full.width() / 2.0), min(nrect.height(), full.height() / 2.0)
    cx = min(max(cell.center().x(), nrect.x() + rw / 2.0), nrect.right() - rw / 2.0)
    cy = min(max(cell.center().y(), nrect.y() + rh / 2.0), nrect.bottom() - rh / 2.0)
    region = QRect(int(cx - rw / 2.0), int(cy - rh / 2.0), int(rw), int(rh))
    region.translate(-node.mapTo(window, QPoint(0, 0)))
    return node, region


def _hooked(window, target, region):
    w = target
    while w is not None and w is not window:
        if hasattr(w, "numpad_zoom_view"):
            return w, None
        w = w.parentWidget()
    inside = [c for c in target.findChildren(QWidget)
              if hasattr(c, "numpad_zoom_view") and c.isVisible()]
    inside = [c for c in inside if not any(o is not c and o.isAncestorOf(c) for o in inside)]
    if len(inside) == 1:
        return inside[0], None
    return target, region


def _visible_area(w: QWidget) -> int:
    try:
        return _area(w.visibleRegion().boundingRect()) if w.isVisible() else 0
    except RuntimeError:
        return 0


def board_of(window: QWidget):
    best, best_a = None, 0
    cands = [window] + window.findChildren(QWidget)
    for w in cands:
        if not hasattr(w, "numpad_zoom_cells") or isinstance(w, ZoomOverlay):
            continue
        a = _visible_area(w) if w is not window else _area(w.rect())
        if a > best_a:
            best, best_a = w, a
    return best


def board_pane(window: QWidget, digit: int):
    board = board_of(window)
    if board is None:
        return None
    try:
        cells = board.numpad_zoom_cells() or {}
    except Exception:
        return None
    pane = cells.get(digit)
    try:
        if pane is not None and pane.isVisible() and window.isAncestorOf(pane):
            return pane
    except RuntimeError:
        pass
    return None


def flip_hook(window: QWidget):
    fn = getattr(window, "numpad_zoom_flip", None)
    if callable(fn):
        return fn
    for w in window.findChildren(QWidget):
        fn = getattr(w, "numpad_zoom_flip", None)
        if callable(fn) and w.isVisible():
            return fn
    return None


class ZoomOverlay(QWidget):

    REFRESH_MS = 140
    CAPTION_H = 22

    def __init__(self, window: QWidget, target: QWidget, region, digit: int, on_gone):
        super().__init__(window)
        self.window_ = window
        self.target = target
        self.region = region
        self.digit = digit
        self._on_gone = on_gone
        self._pm = None
        self._scale = 1.0
        self._origin = QPointF(0, 0)
        self._grabbed = None
        self.setMouseTracking(True)
        self.setAttribute(Qt.WidgetAttribute.WA_OpaquePaintEvent, True)
        self.setFocusPolicy(Qt.FocusPolicy.NoFocus)
        self.setGeometry(window.rect())
        window.installEventFilter(self)
        self._timer = QTimer(self)
        self._timer.timeout.connect(self.refresh)
        self._timer.start(self.REFRESH_MS)
        self.refresh()
        self.show()
        self.raise_()

    def _view(self) -> QWidget:
        hook = getattr(self.target, "numpad_zoom_view", None)
        if hook is not None:
            try:
                view = hook()
            except Exception:
                view = None
            if view is not None:
                return view
        return self.target

    def _source(self) -> QRect:
        r = self._view().rect()
        return r.intersected(self.region) if self.region is not None else r

    def refresh(self):
        try:
            if not self.target.isVisible() or not self.window_.isAncestorOf(self.target):
                return self._on_gone(self)
            view = self._view()
            src = self._source()
        except RuntimeError:
            return self._on_gone(self)
        if src.width() < 2 or src.height() < 2 or self.width() < 10 or self.height() < 10:
            return
        avail_w, avail_h = self.width(), self.height() - self.CAPTION_H
        k = min(avail_w / src.width(), avail_h / src.height()) * 0.97
        dpr = self.devicePixelRatioF()
        pm = QPixmap(max(1, int(src.width() * k * dpr)), max(1, int(src.height() * k * dpr)))
        pm.fill(self._backdrop())
        p = QPainter(pm)
        p.setRenderHints(QPainter.RenderHint.Antialiasing | QPainter.RenderHint.TextAntialiasing
                         | QPainter.RenderHint.SmoothPixmapTransform)
        p.scale(k * dpr, k * dpr)
        p.translate(-src.x(), -src.y())
        try:
            flags = QWidget.RenderFlag.DrawChildren
            if view is self.target:
                flags |= QWidget.RenderFlag.DrawWindowBackground
            view.render(p, QPoint(src.x(), src.y()), QRegion(src), flags)
        finally:
            p.end()
        pm.setDevicePixelRatio(dpr)
        self._pm = pm
        self._scale = k
        self._origin = QPointF((avail_w - src.width() * k) / 2.0,
                               self.CAPTION_H + (avail_h - src.height() * k) / 2.0)
        self.raise_()
        self.update()

    def _backdrop(self) -> QColor:
        w = self.target
        try:
            while w is not None:
                back = getattr(w, "numpad_zoom_backdrop", None)
                if back is not None:
                    return QColor(back() if callable(back) else back)
                if w.autoFillBackground() or w.isWindow():
                    return w.palette().color(w.backgroundRole())
                w = w.parentWidget()
        except RuntimeError:
            pass
        return QColor("#202020")

    def paintEvent(self, _event):
        p = QPainter(self)
        back = self._backdrop()
        p.fillRect(self.rect(), back)
        if self._pm is not None:
            p.drawPixmap(self._origin, self._pm)
        light = back.lightness() < 128
        p.fillRect(QRect(0, 0, self.width(), self.CAPTION_H), QColor(0, 0, 0, 150) if light
                   else QColor(255, 255, 255, 190))
        p.setPen(QColor("#f0f0f0") if light else QColor("#202020"))
        f = QFont(self.font())
        f.setPixelSize(13)
        p.setFont(f)
        p.drawText(QRect(8, 0, self.width() - 16, self.CAPTION_H),
                   Qt.AlignmentFlag.AlignVCenter | Qt.AlignmentFlag.AlignLeft,
                   self.caption())
        p.end()

    def caption(self) -> str:
        fk = _instance is not None and _instance.function_keys
        d = self.digit
        text = f"Zoom: numpad {d}" + (f" / F{d}" if fk else "")
        text += "     same key, Esc or numpad Enter = normal view     other keys = other panes"
        if flip_hook(self.window_) is not None:
            text += "     numpad 0" + (" / F10" if fk else "") + " = other board"
        return text

    def eventFilter(self, obj, event):
        if obj is self.window_ and event.type() == QEvent.Type.Resize:
            self.setGeometry(self.window_.rect())
            QTimer.singleShot(0, self._safe_refresh)
        return False

    def _safe_refresh(self):
        try:
            self.refresh()
        except RuntimeError:
            pass

    def close_zoom(self):
        try:
            self._timer.stop()
            self.window_.removeEventFilter(self)
        except RuntimeError:
            pass
        self.hide()
        self.deleteLater()

    def _to_target(self, pos: QPointF):
        try:
            view = self._view()
            src = self._source()
            tx = (pos.x() - self._origin.x()) / self._scale + src.x()
            ty = (pos.y() - self._origin.y()) / self._scale + src.y()
            tp = QPoint(int(tx), int(ty))
            child = self._grabbed
            if child is None:
                if not src.contains(tp):
                    return None, None
                child = view.childAt(tp) or view
            return child, QPointF(child.mapFrom(view, tp) if child is not view else QPointF(tp))
        except RuntimeError:
            return None, None

    def _forward_mouse(self, event, kind):
        child, local = self._to_target(event.position())
        if child is None:
            return
        if kind == QEvent.Type.MouseButtonPress or kind == QEvent.Type.MouseButtonDblClick:
            self._grabbed = child
        ev = QMouseEvent(kind, local, QPointF(child.mapToGlobal(local.toPoint())), event.button(),
                         event.buttons(), event.modifiers())
        try:
            QApplication.sendEvent(child, ev)
        except RuntimeError:
            pass
        if kind == QEvent.Type.MouseButtonRelease:
            self._grabbed = None
        if kind != QEvent.Type.MouseMove or event.buttons() != Qt.MouseButton.NoButton:
            QTimer.singleShot(0, self._safe_refresh)

    def mousePressEvent(self, event):
        self._forward_mouse(event, QEvent.Type.MouseButtonPress)

    def mouseReleaseEvent(self, event):
        self._forward_mouse(event, QEvent.Type.MouseButtonRelease)

    def mouseDoubleClickEvent(self, event):
        self._forward_mouse(event, QEvent.Type.MouseButtonDblClick)

    def mouseMoveEvent(self, event):
        self._forward_mouse(event, QEvent.Type.MouseMove)

    def wheelEvent(self, event):
        child, local = self._to_target(event.position())
        if child is None:
            return
        ev = QWheelEvent(local, QPointF(child.mapToGlobal(local.toPoint())), event.pixelDelta(),
                         event.angleDelta(), event.buttons(), event.modifiers(), event.phase(),
                         event.inverted())
        try:
            QApplication.sendEvent(child, ev)
        except RuntimeError:
            pass
        QTimer.singleShot(0, self._safe_refresh)


class NumpadZoom(QObject):

    def __init__(self, app, function_keys=False):
        super().__init__(app)
        self._zooms = {}
        self.function_keys = bool(function_keys)
        app.installEventFilter(self)

    def overlay_for(self, window):
        ov = self._zooms.get(window)
        if ov is None:
            return None
        try:
            ov.isVisible()
            window.isVisible()
        except RuntimeError:
            self._zooms.pop(window, None)
            return None
        return ov

    def zoom(self, window: QWidget, col: int, row: int):
        old = self.overlay_for(window)
        digit = DIGIT[(col, row)]
        if old is not None:
            same = old.digit == digit
            self.restore(window)
            if same:
                return None
        pane = board_pane(window, digit)
        if pane is not None:
            target, region = pane, None
        else:
            target, region = pick(window, col, row)
            target, region = _hooked(window, target, region)
        if target is window and region is None:
            return None
        ov = ZoomOverlay(window, target, region, digit, self._gone)
        self._zooms[window] = ov
        return ov

    def restore(self, window: QWidget) -> bool:
        ov = self._zooms.pop(window, None)
        if ov is None:
            return False
        try:
            ov.close_zoom()
        except RuntimeError:
            pass
        return True

    def flip(self, window: QWidget) -> bool:
        fn = flip_hook(window)
        if fn is None:
            return False
        old = self.overlay_for(window)
        digit = old.digit if old is not None else None
        self.restore(window)
        fn()
        if digit is not None:
            def again(w=window, d=digit):
                try:
                    if w.isVisible() and self.overlay_for(w) is None:
                        self.zoom(w, *CELL_OF[d])
                except RuntimeError:
                    pass
            QTimer.singleShot(0, again)
        return True

    def _gone(self, overlay):
        for win, ov in list(self._zooms.items()):
            if ov is overlay:
                self.restore(win)

    @staticmethod
    def _typing(widget, window=None) -> bool:
        w = widget
        try:
            if w is None or (window is not None and w.window() is not window):
                return False
        except RuntimeError:
            return False
        if isinstance(w, (QLineEdit, QAbstractSpinBox)):
            return not (isinstance(w, QLineEdit) and w.isReadOnly())
        if isinstance(w, (QTextEdit, QPlainTextEdit)):
            return not w.isReadOnly()
        if isinstance(w, QComboBox):
            return w.isEditable()
        return False

    def _fkey(self, event):
        if not self.function_keys:
            return None
        if event.modifiers() & (Qt.KeyboardModifier.ControlModifier | Qt.KeyboardModifier.AltModifier
                                | Qt.KeyboardModifier.MetaModifier | Qt.KeyboardModifier.ShiftModifier):
            return None
        key = event.key()
        if key == FLIP_F:
            return ("flip", None)
        try:
            cell = FKEYS.get(Qt.Key(key))
        except ValueError:
            cell = None
        return ("cell", cell) if cell is not None else None

    def eventFilter(self, obj, event):
        et = event.type()
        if et not in (QEvent.Type.KeyPress, QEvent.Type.ShortcutOverride) or not isinstance(obj, QWidget):
            return False
        window = obj.window()
        if window is None or QApplication.activePopupWidget() is not None:
            return False
        fk = self._fkey(event)
        if et == QEvent.Type.ShortcutOverride:
            if fk is not None and (fk[0] == "cell" or flip_hook(window) is not None):
                event.accept()
                return True
            return False
        key = event.key()
        zoomed = self.overlay_for(window) is not None
        if fk is not None:
            if event.isAutoRepeat():
                return True
            if fk[0] == "flip":
                return self.flip(window)
            self.zoom(window, *fk[1])
            return True
        if zoomed and key == Qt.Key.Key_Escape:
            self.restore(window)
            return True
        if not (event.modifiers() & Qt.KeyboardModifier.KeypadModifier):
            return False
        if key == Qt.Key.Key_Enter:
            if zoomed:
                self.restore(window)
                return True
            return False
        if key in FLIP_PAD and not (event.modifiers() & (Qt.KeyboardModifier.ControlModifier
                                                         | Qt.KeyboardModifier.AltModifier)):
            if not zoomed and self._typing(QApplication.focusWidget(), window):
                return False
            if event.isAutoRepeat():
                return flip_hook(window) is not None
            return self.flip(window)
        try:
            cell = CELLS.get(Qt.Key(key))
        except ValueError:
            cell = None
        if cell is None:
            return False
        if event.modifiers() & (Qt.KeyboardModifier.ControlModifier | Qt.KeyboardModifier.AltModifier
                                | Qt.KeyboardModifier.MetaModifier):
            return False
        if not zoomed and self._typing(QApplication.focusWidget(), window):
            return False
        if not event.isAutoRepeat():
            self.zoom(window, *cell)
        return True


_instance = None


def install(app=None, function_keys=False):
    global _instance
    app = app or QApplication.instance()
    if app is None:
        return None
    try:
        stale = _instance is None or _instance.parent() is not app
    except RuntimeError:
        stale = True
    if stale:
        _instance = NumpadZoom(app, function_keys)
    elif function_keys:
        _instance.function_keys = True
    return _instance
