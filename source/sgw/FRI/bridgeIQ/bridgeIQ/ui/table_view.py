# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtWidgets import (
    QWidget, QVBoxLayout, QHBoxLayout, QGridLayout,
    QLabel, QFrame, QPushButton, QSizePolicy, QSpacerItem
)
from PyQt6.QtCore import Qt, pyqtSignal, QSize, QTimer, QRect, QPoint, QRectF, QPointF
from PyQt6.QtGui import (
    QFont, QColor, QPalette, QPainter, QBrush, QPen, QPolygon, QFontMetrics,
    QPixmap, QImage, QRadialGradient
)
import os

from backend.models import (
    BoardState, Card, Hand, Seat, Suit, Trick, Vulnerability, Contract, Rank,
    PlayerType
)
from typing import Optional, List, Dict

COLORS = {
    'background': '#0c1117',
    'table_green': '#15543a',
    'felt_hi': '#1d7a52',
    'felt_rail': '#4a3420',
    'panel_teal': '#0d141c',
    'card_back': '#5e1414',
    'card_border': '#d9b25b',
    'card_face': '#f6f7f9',
    'text_white': '#eef3f7',
    'text_muted': '#9aa7b4',
    'text_black': '#1a1f29',
    'gold': '#d9b25b',
    'accent': '#58a6ff',
    'pos': '#3fb950',
    'vuln_red': '#f85149',
    'highlight': '#d9b25b',
    'button_bg': '#2b3a4d',
    'button_text': '#eef3f7',
    'selectable_border': '#d9b25b',
    'line': '#2c4a3a',
}

CARD_WIDTH = 160
CARD_HEIGHT = 224
CARD_OVERLAP = 84
SUIT_GAP = 105


def set_card_scale(scale: float) -> None:
    global CARD_WIDTH, CARD_HEIGHT, CARD_OVERLAP, SUIT_GAP
    scale = max(0.55, min(1.0, scale))
    CARD_WIDTH = round(160 * scale)
    CARD_HEIGHT = round(224 * scale)
    CARD_OVERLAP = round(84 * scale)
    SUIT_GAP = round(105 * scale)


def card_scale() -> float:
    return CARD_WIDTH / 160


class CardWidget(QWidget):

    card_clicked = pyqtSignal(object)
    card_pressed = pyqtSignal(object)

    SUIT_SYMBOLS = {
        Suit.SPADES: '♠',
        Suit.HEARTS: '♥',
        Suit.DIAMONDS: '♦',
        Suit.CLUBS: '♣',
    }

    _image_cache: Dict[str, QPixmap] = {}
    _back_pixmap: Optional[QPixmap] = None
    _images_dir: Optional[str] = None

    @classmethod
    def _get_images_dir(cls) -> str:
        if cls._images_dir is None:
            here = os.path.dirname(os.path.abspath(__file__))
            candidate = os.path.join(here, 'assets', 'deck',
                                     'width 100')
            cls._images_dir = os.path.normpath(candidate)
        return cls._images_dir

    @classmethod
    def _legacy_colors(cls) -> bool:
        from backend.config import get_config_manager
        try:
            return bool(get_config_manager().config.preferences.legacy_colors)
        except Exception:
            return False

    @classmethod
    def _svg_card_bytes(cls, card: 'Card') -> Optional[bytes]:
        import gzip
        suit_char = {Suit.SPADES: 'S', Suit.HEARTS: 'H',
                     Suit.DIAMONDS: 'D', Suit.CLUBS: 'C'}[card.suit]
        rank = card.rank.to_char()
        rank = '10' if rank == 'T' else rank
        path = os.path.join(os.path.dirname(cls._get_images_dir()), 'svg',
                            f"{rank}{suit_char}.svgz")
        try:
            with gzip.open(path, 'rb') as f:
                text = f.read().decode('utf-8')
        except OSError:
            return None
        if not cls._legacy_colors():
            if card.suit == Suit.DIAMONDS:
                text = text.replace('fill:#df0000', 'fill:#0000cc')
                text = text.replace('stop-color:#df0000', 'stop-color:#0000cc')
            elif card.suit == Suit.CLUBS:
                for red_or_black in ('fill:#000000', 'fill:#df0000',
                                     'fill:#a6152a'):
                    text = text.replace(red_or_black, 'fill:#006400')
                text = text.replace('stop-color:#000000', 'stop-color:#006400')
        return text.encode('utf-8')

    @classmethod
    def _get_card_pixmap(cls, card: 'Card', w: int = None, h: int = None,
                         dpr: float = 1.0) -> Optional[QPixmap]:
        w = w or CARD_WIDTH
        h = h or CARD_HEIGHT
        suit_char = {Suit.SPADES: 'S', Suit.HEARTS: 'H',
                     Suit.DIAMONDS: 'D', Suit.CLUBS: 'C'}[card.suit]
        rank_num = 14 - card.rank.value
        key = f"{suit_char}{rank_num}"
        cache_key = (key, w, h, round(dpr, 2))
        if cache_key in cls._image_cache:
            return cls._image_cache[cache_key]

        data = cls._svg_card_bytes(card)
        if data is not None:
            from PyQt6.QtSvg import QSvgRenderer
            from PyQt6.QtCore import QByteArray, QRectF
            renderer = QSvgRenderer(QByteArray(data))
            if renderer.isValid():
                pw, ph = max(1, round(w * dpr)), max(1, round(h * dpr))
                img = QImage(pw, ph, QImage.Format.Format_ARGB32_Premultiplied)
                img.fill(Qt.GlobalColor.transparent)
                painter = QPainter(img)
                painter.setRenderHint(QPainter.RenderHint.Antialiasing)
                renderer.render(painter, QRectF(0, 0, pw, ph))
                painter.end()
                pm = QPixmap.fromImage(img)
                pm.setDevicePixelRatio(dpr)
                cls._image_cache[cache_key] = pm
                return pm

        path = os.path.join(cls._get_images_dir(), f"{key}.png")
        if not os.path.exists(path):
            return None
        img = QImage(path)
        img = img.scaled(CARD_WIDTH, CARD_HEIGHT,
                         Qt.AspectRatioMode.IgnoreAspectRatio,
                         Qt.TransformationMode.SmoothTransformation)
        if cls._legacy_colors():
            if card.suit == Suit.DIAMONDS:
                cls._recolor_blue_to_red(img)
            elif card.suit == Suit.CLUBS:
                cls._recolor_green_to_black(img)
        cls._image_cache[cache_key] = QPixmap.fromImage(img)
        return cls._image_cache[cache_key]

    @classmethod
    def _get_back_pixmap(cls, w: int = None, h: int = None,
                         dpr: float = 1.0) -> QPixmap:
        w = w or CARD_WIDTH
        h = h or CARD_HEIGHT
        cache_key = ('back', w, h, round(dpr, 2))
        if cache_key in cls._image_cache:
            return cls._image_cache[cache_key]
        pw, ph = max(1, round(w * dpr)), max(1, round(h * dpr))
        img = QImage(pw, ph, QImage.Format.Format_ARGB32_Premultiplied)
        img.fill(Qt.GlobalColor.transparent)
        p = QPainter(img)
        p.setRenderHint(QPainter.RenderHint.Antialiasing)
        p.scale(dpr, dpr)
        radius = w * 0.06
        p.setPen(QPen(QColor('#555555'), 1))
        p.setBrush(QBrush(QColor('#ffffff')))
        p.drawRoundedRect(QRectF(0.5, 0.5, w - 1, h - 1), radius, radius)
        inset = w * 0.07
        p.setPen(Qt.PenStyle.NoPen)
        p.setBrush(QBrush(QColor('#1a3a8c')))
        p.drawRoundedRect(QRectF(inset, inset, w - 2 * inset, h - 2 * inset),
                          radius * 0.6, radius * 0.6)
        p.setClipRect(QRectF(inset, inset, w - 2 * inset, h - 2 * inset))
        p.setPen(QPen(QColor('#4f6fc4'), max(1.0, w / 90)))
        step = w / 9
        x = -h
        while x < w + h:
            p.drawLine(QPointF(x, 0), QPointF(x + h, h))
            p.drawLine(QPointF(x + h, 0), QPointF(x, h))
            x += step
        p.end()
        pm = QPixmap.fromImage(img)
        pm.setDevicePixelRatio(dpr)
        cls._image_cache[cache_key] = pm
        return pm

    @staticmethod
    def _recolor_blue_to_red(img: QImage):
        for y in range(img.height()):
            for x in range(img.width()):
                px = img.pixelColor(x, y)
                r, g, b, a = px.red(), px.green(), px.blue(), px.alpha()
                if a < 10:
                    continue
                if b > 40 and b > r * 1.3 and b > g * 1.3 and r + g + b < 650:
                    lum = (r + g + b) / 3.0
                    f = (255 - lum) / 255.0
                    nr = int(220 * f + lum * (1 - f))
                    ng = int(20 * f + lum * (1 - f))
                    nb = int(20 * f + lum * (1 - f))
                    img.setPixelColor(x, y, QColor(nr, ng, nb, a))

    @staticmethod
    def _recolor_green_to_black(img: QImage):
        for y in range(img.height()):
            for x in range(img.width()):
                px = img.pixelColor(x, y)
                r, g, b, a = px.red(), px.green(), px.blue(), px.alpha()
                if a < 10:
                    continue
                if g > 40 and g > r * 1.3 and g > b * 1.3 and r + g + b < 650:
                    img.setPixelColor(x, y, QColor(0, 0, 0, a))

    @staticmethod
    def _recolor_image(img: QImage, suit: 'Suit', to_color: QColor):
        tr, tg, tb = to_color.red(), to_color.green(), to_color.blue()

        for y in range(img.height()):
            for x in range(img.width()):
                px = img.pixelColor(x, y)
                r, g, b, a = px.red(), px.green(), px.blue(), px.alpha()
                if a < 10:
                    continue

                is_match = False
                if suit == Suit.DIAMONDS:
                    is_match = (r > 40 and r > g * 1.3 and r > b * 1.3
                                and r + g + b < 650)
                elif suit == Suit.CLUBS:
                    mx = max(r, g, b)
                    is_match = (mx < 170 and r + g + b < 450
                                and abs(r - g) < 40 and abs(r - b) < 40)

                if is_match:
                    lum = (r + g + b) / 3.0
                    target_lum = (tr + tg + tb) / 3.0
                    if lum < 40:
                        scale = max(0.7, lum / max(1.0, target_lum))
                    else:
                        scale = lum / max(1.0, target_lum)
                    nr = min(255, int(tr * scale))
                    ng = min(255, int(tg * scale))
                    nb = min(255, int(tb * scale))
                    img.setPixelColor(x, y, QColor(nr, ng, nb, a))

    @staticmethod
    def get_suit_color(suit: Suit) -> str:
        from .styles import get_suit_color
        suit_names = {
            Suit.SPADES: 'spades',
            Suit.HEARTS: 'hearts',
            Suit.DIAMONDS: 'diamonds',
            Suit.CLUBS: 'clubs',
        }
        return get_suit_color(suit_names.get(suit, 'spades'))

    @classmethod
    def clear_image_cache(cls):
        cls._image_cache.clear()
        cls._back_pixmap = None

    def __init__(self, card: Card = None, face_up: bool = True, parent=None):
        super().__init__(parent)
        self.card = card
        self.face_up = face_up
        self.selectable = False
        self.highlighted = False
        self.is_trick_winner = False
        self.is_dd_lost = False
        self.setFixedSize(CARD_WIDTH, CARD_HEIGHT)
        self.setCursor(Qt.CursorShape.ArrowCursor)
        self.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, False)
        self.setMouseTracking(True)

    def set_card(self, card: Card, face_up: bool = True):
        self.card = card
        self.face_up = face_up
        self.update()

    def set_selectable(self, selectable: bool):
        self.selectable = selectable
        self.setCursor(Qt.CursorShape.PointingHandCursor if selectable else Qt.CursorShape.ArrowCursor)
        self.update()

    def set_highlighted(self, highlighted: bool):
        self.highlighted = highlighted
        self.update()

    def set_trick_winner(self, is_winner: bool):
        if self.is_trick_winner == is_winner:
            return
        self.is_trick_winner = is_winner
        self.update()

    def set_dd_lost(self, lost: bool):
        if self.is_dd_lost == lost:
            return
        self.is_dd_lost = lost
        self.update()

    def mousePressEvent(self, event):
        if self.card and event.button() == Qt.MouseButton.LeftButton:
            self.card_pressed.emit(self.card)
            if self.selectable:
                self.card_clicked.emit(self.card)

    def enterEvent(self, event):
        if self.selectable:
            self.highlighted = True
            self.update()
        super().enterEvent(event)

    def leaveEvent(self, event):
        if self.highlighted:
            self.highlighted = False
            self.update()
        super().leaveEvent(event)

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
        w, h = self.width(), self.height()

        if not self.card or not self.face_up:
            back = self._get_back_pixmap(w, h, self.devicePixelRatioF())
            painter.drawPixmap(0, 0, back)
        else:
            pixmap = self._get_card_pixmap(self.card, w, h,
                                           self.devicePixelRatioF())
            if pixmap:
                painter.drawPixmap(0, 0, pixmap)
            else:
                painter.setBrush(QBrush(QColor('#fffff8')))
                painter.setPen(QPen(QColor('#000000'), 1))
                painter.drawRoundedRect(1, 1, w-2, h-2, 6, 6)
                color = QColor(self.get_suit_color(self.card.suit))
                painter.setPen(color)
                rank_char = self.card.rank.to_char()
                suit_sym = self.SUIT_SYMBOLS.get(self.card.suit, '?')
                painter.setFont(QFont("Arial", 24, QFont.Weight.Bold))
                painter.drawText(8, 28, rank_char)
                painter.setFont(QFont("Arial", 20))
                painter.drawText(8, 50, suit_sym)

            if self.selectable:
                painter.setPen(QPen(QColor(COLORS['selectable_border']), 3))
                painter.setBrush(Qt.BrushStyle.NoBrush)
                painter.drawRoundedRect(1, 1, w-2, h-2, 6, 6)

            if self.highlighted:
                painter.setBrush(QBrush(QColor(255, 255, 200, 60)))
                painter.setPen(Qt.PenStyle.NoPen)
                painter.drawRoundedRect(1, 1, w-2, h-2, 6, 6)

            if self.is_trick_winner:
                painter.setBrush(Qt.BrushStyle.NoBrush)
                painter.setPen(QPen(QColor(220, 30, 30), 3))
                painter.drawRoundedRect(1, 1, w - 2, h - 2, 6, 6)
            if self.is_dd_lost:
                pen = QPen(QColor(255, 140, 0), 4)
                pen.setStyle(Qt.PenStyle.DashLine)
                painter.setBrush(Qt.BrushStyle.NoBrush)
                painter.setPen(pen)
                painter.drawRoundedRect(5, 5, w - 10, h - 10, 5, 5)


class FannedHandWidget(QWidget):

    card_selected = pyqtSignal(object, object)

    def __init__(self, seat: Seat, horizontal: bool = True, parent=None):
        super().__init__(parent)
        self.seat = seat
        self.logical_seat = seat
        self.hand: Optional[Hand] = None
        self.face_up = True
        self.selectable = False
        self.horizontal = horizontal
        self.card_widgets: List[CardWidget] = []
        self.is_dummy = False
        self.is_declarer = False
        self.is_human = False
        self.four_column_layout = False
        self.compact = False
        self.compact_step = None
        self.row_width_limit = None
        self._zoom_twin = None

        self._setup_ui()

    def _setup_ui(self):
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)

        self.label = QLabel()
        self.label.setFont(QFont("Arial", 18, QFont.Weight.Bold))
        self.label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.label.setMinimumWidth(200)
        self.label.setTextInteractionFlags(Qt.TextInteractionFlag.NoTextInteraction)
        self._update_label()
        layout.addWidget(self.label, alignment=Qt.AlignmentFlag.AlignCenter)

        self.cards_container = QWidget()
        self.cards_container.setAttribute(Qt.WidgetAttribute.WA_TransparentForMouseEvents, False)
        if self.horizontal:
            fan_width = self._fan_width()
            self.cards_container.setMinimumSize(fan_width, CARD_HEIGHT + 10)
            self.setMinimumWidth(fan_width)
        layout.addWidget(self.cards_container)

    def _fan_metrics(self):
        if self.compact:
            step = max(22, round(CARD_WIDTH * 0.19))
            if self.compact_step:
                step = min(step, self.compact_step)
            return step, max(6, round(CARD_WIDTH * 0.06))
        return CARD_WIDTH - CARD_OVERLAP, SUIT_GAP

    def _fan_width(self) -> int:
        step, gap = self._fan_metrics()
        return CARD_WIDTH + 12 * step + 3 * gap

    def set_compact(self, on: bool):
        on = bool(on)
        if self.compact == on:
            return
        self.compact = on
        if self.horizontal and not self.four_column_layout:
            self.cards_container.setMinimumSize(self._fan_width(), CARD_HEIGHT + 10)
            self.setMinimumWidth(self._fan_width())
        if self.hand:
            self._rebuild_cards()

    def set_compact_step(self, step):
        if step == self.compact_step:
            return
        self.compact_step = step
        if self.compact and self.horizontal and not self.four_column_layout:
            self.cards_container.setMinimumSize(self._fan_width(), CARD_HEIGHT + 10)
            self.setMinimumWidth(self._fan_width())
            if self.hand:
                self._rebuild_cards()

    def numpad_zoom_view(self):
        if not self.compact or self.four_column_layout or not self.hand or not self.card_widgets:
            return None
        twin = self._zoom_twin
        if twin is None:
            twin = self._zoom_twin = FannedHandWidget(self.seat, horizontal=True)
            twin.label.setVisible(False)
            twin.setStyleSheet(self.styleSheet())
            twin.card_selected.connect(self.card_selected.emit)
        twin.logical_seat = self.logical_seat
        state = (tuple((cw.card.suit, cw.card.rank, cw.selectable, cw.is_dd_lost,
                        getattr(cw, 'is_trick_winner', False)) for cw in self.card_widgets),
                 self.face_up)
        if getattr(twin, '_twin_state', None) != state:
            twin.selectable = self.selectable
            twin.set_hand(self.hand, face_up=self.face_up)
            for tw, cw in zip(twin.card_widgets, self.card_widgets):
                tw.set_selectable(cw.selectable)
                tw.set_dd_lost(cw.is_dd_lost)
                if getattr(cw, 'is_trick_winner', False):
                    tw.set_trick_winner(True)
            twin._twin_state = state
            twin.resize(twin._fan_width(), CARD_HEIGHT + 10)
            twin.cards_container.setGeometry(0, 0, twin._fan_width(), CARD_HEIGHT + 10)
        return twin

    def _update_label(self):
        if self.is_dummy:
            text = f"{self.seat.to_char()} / Dummy"
            style = "background-color: #14202c; color: #3fb950; padding: 3px 10px; border-radius: 4px;"
        elif self.is_declarer:
            text = f"{self.seat.to_char()} / Declarer"
            style = "background-color: #14202c; color: #d9b25b; padding: 3px 10px; border-radius: 4px;"
        elif self.is_human:
            text = f"{self.seat.to_char()}: HUMAN"
            style = "background-color: #14202c; color: #58a6ff; padding: 3px 10px; border-radius: 4px;"
        else:
            text = f"{self.seat.to_char()}: biq"
            style = "background-color: #14202c; color: #eef3f7; padding: 3px 10px; border-radius: 4px;"
        self.label.setText(text)
        self.label.setStyleSheet(f"QLabel {{ {style} }}")

    def set_player_info(self, is_human: bool = False, is_dummy: bool = False, is_declarer: bool = False):
        self.is_human = is_human
        self.is_dummy = is_dummy
        self.is_declarer = is_declarer
        self._update_label()

    def set_hand(self, hand: Hand, face_up: bool = True):
        self.hand = hand
        self.face_up = face_up
        self._rebuild_cards()

    def set_trick_winners(self, winning_cards):
        keys = set()
        for c in (winning_cards or []):
            try:
                keys.add((c.suit, c.rank))
            except AttributeError:
                pass
        for cw in self.card_widgets:
            try:
                k = (cw.card.suit, cw.card.rank) if cw.card else None
            except AttributeError:
                k = None
            cw.set_trick_winner(k is not None and k in keys)

    def clear_trick_winners(self):
        for cw in self.card_widgets:
            cw.set_trick_winner(False)

    def set_dd_lost(self, keys):
        keys = set(keys or ())
        for cw in self.card_widgets:
            k = (cw.card.suit, cw.card.rank) if cw.card else None
            cw.set_dd_lost(k is not None and k in keys)

    def set_row_width_limit(self, width):
        width = int(width) if width else None
        if width == self.row_width_limit:
            return
        self.row_width_limit = width
        if self.four_column_layout and self.face_up and self.hand:
            self._rebuild_cards()

    def set_four_column_layout(self, enabled: bool):
        if self.four_column_layout == enabled:
            return
        self.four_column_layout = enabled
        if self.hand:
            self._rebuild_cards()

    def set_selectable(self, selectable: bool):
        self.selectable = selectable
        for cw in self.card_widgets:
            cw.set_selectable(selectable and self.face_up)

    def clear(self):
        for cw in self.card_widgets:
            cw.deleteLater()
        self.card_widgets.clear()

    def _rebuild_cards(self):
        self.clear()
        if not self.hand:
            return

        if self.four_column_layout and self.face_up:
            self._rebuild_cards_four_columns()
            return
        if self.horizontal:
            self.cards_container.setMinimumSize(self._fan_width(), CARD_HEIGHT + 10)
            self.setMinimumWidth(self._fan_width())

        sorted_cards = sorted(self.hand.cards, key=lambda c: (c.suit, c.rank))

        step, suit_gap = self._fan_metrics()
        x_pos = 0
        prev_suit = None

        for card in sorted_cards:
            if self.face_up and prev_suit is not None and card.suit != prev_suit:
                x_pos += suit_gap

            cw = CardWidget(card, self.face_up, self.cards_container)
            cw.set_selectable(self.selectable and self.face_up)
            cw.card_clicked.connect(lambda c, s=self.logical_seat: self.card_selected.emit(s, c))
            cw.move(int(x_pos), 0)
            cw.show()
            cw.raise_()
            self.card_widgets.append(cw)

            x_pos += step
            prev_suit = card.suit

    def _rebuild_cards_four_columns(self):
        h_step = CARD_WIDTH - CARD_OVERLAP
        row_v_step = max(30, round(60 * card_scale()))

        by_suit: Dict[Suit, List[Card]] = {s: [] for s in
                                           (Suit.SPADES, Suit.HEARTS,
                                            Suit.DIAMONDS, Suit.CLUBS)}
        for c in self.hand.cards:
            if c.suit in by_suit:
                by_suit[c.suit].append(c)
        for s in by_suit:
            by_suit[s].sort(key=lambda c: c.rank)

        suits_order = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]

        max_cards_in_row = max((len(by_suit[s]) for s in suits_order),
                               default=0)
        edge = max(18, round(CARD_WIDTH * 0.19))
        def row_step(n):
            if not self.row_width_limit or n < 2:
                return h_step
            return max(edge, min(h_step, (self.row_width_limit - CARD_WIDTH) / (n - 1)))
        widest = 0
        for row_idx, suit in enumerate(suits_order):
            cards = by_suit[suit]
            y = row_idx * row_v_step
            x = 0
            step_here = row_step(len(cards))
            if cards:
                widest = max(widest, CARD_WIDTH + (len(cards) - 1) * step_here)
            for card in cards:
                cw = CardWidget(card, True, self.cards_container)
                cw.set_selectable(self.selectable)
                cw.card_clicked.connect(
                    lambda c, s=self.logical_seat: self.card_selected.emit(s, c)
                )
                cw.move(int(x), int(y))
                cw.show()
                cw.raise_()
                self.card_widgets.append(cw)
                x += step_here

        total_w = int(widest) if max_cards_in_row > 0 else CARD_WIDTH
        total_h = (len(suits_order) - 1) * row_v_step + CARD_HEIGHT
        self.cards_container.setMinimumSize(total_w, total_h + 10)
        self.cards_container.resize(total_w, total_h + 10)
        self.setMinimumWidth(max(total_w, 1))

    def remove_card(self, card: Card):
        if self.hand:
            self.hand.remove_card(card)
            self._rebuild_cards()

    def highlight_legal(self, lead_suit: Optional[Suit]):
        if not self.hand:
            return
        has_suit = lead_suit is not None and any(c.suit == lead_suit for c in self.hand.cards)
        for cw in self.card_widgets:
            if lead_suit is None:
                cw.set_selectable(self.selectable)
            elif has_suit:
                cw.set_selectable(self.selectable and cw.card.suit == lead_suit)
            else:
                cw.set_selectable(self.selectable)


class TrickAreaWidget(QFrame):

    DESIGN_BAND   = 44
    DESIGN_GREEN_W = 460
    DESIGN_GREEN_H = 360
    AREA_WIDTH  = DESIGN_GREEN_W + 2 * DESIGN_BAND
    AREA_HEIGHT = DESIGN_GREEN_H + 2 * DESIGN_BAND
    MIN_SCALE = 0.74
    BID_W, BID_H = 320, 260
    MIN_PLAY_H = 240

    card_explain_requested = pyqtSignal(object, object)

    def __init__(self, parent=None):
        super().__init__(parent)
        self._explain_enabled = False
        self.setMinimumSize(round(self.AREA_WIDTH * self.MIN_SCALE), self.MIN_PLAY_H)
        self.setSizePolicy(QSizePolicy.Policy.Preferred,
                           QSizePolicy.Policy.Expanding)
        self.setStyleSheet("QFrame { background: transparent; border: none; }")
        self.setAttribute(Qt.WidgetAttribute.WA_TranslucentBackground, False)
        self.played_cards: Dict[Seat, Card] = {}
        self.winner: Optional[Seat] = None
        self.card_widgets: Dict[Seat, CardWidget] = {}
        self.show_bidding = False
        self.auction = []
        self.dealer = Seat.NORTH
        self.bidding_status = ""
        self._green_rect = QRect(self.DESIGN_BAND, self.DESIGN_BAND,
                                 self.DESIGN_GREEN_W, self.DESIGN_GREEN_H)
        self._setup_ui()

    def sizeHint(self) -> QSize:
        return QSize(self.AREA_WIDTH, self.AREA_HEIGHT)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self._relayout()

    CROSS_H_OFF_F = 0.56
    CROSS_V_OFF_F = 0.30
    ARROW_CHEVRON = 22

    def _relayout(self):
        W, H = self.width(), self.height()
        cx, cy = W / 2.0, H / 2.0

        chev0 = self.ARROW_CHEVRON
        pad = (chev0 + 6) + 14
        full_w = CARD_WIDTH * (1 + 2 * self.CROSS_H_OFF_F)
        full_h = CARD_HEIGHT * (1 + 2 * self.CROSS_V_OFF_F)
        fit = min(1.0, (W - 2 * pad) / full_w, (H - 2 * pad) / full_h)
        scale = max(0.35, fit)

        cw, ch = round(CARD_WIDTH * scale), round(CARD_HEIGHT * scale)
        h_off = round(cw * self.CROSS_H_OFF_F)
        v_off = round(ch * self.CROSS_V_OFF_F)

        card_geom = {
            Seat.NORTH: (cx - cw / 2, cy - v_off - ch / 2),
            Seat.SOUTH: (cx - cw / 2, cy + v_off - ch / 2),
            Seat.WEST:  (cx - h_off - cw / 2, cy - ch / 2),
            Seat.EAST:  (cx + h_off - cw / 2, cy - ch / 2),
        }
        for seat in (Seat.WEST, Seat.NORTH, Seat.EAST, Seat.SOUTH):
            x, y = card_geom[seat]
            w = self.card_widgets.get(seat)
            if w is not None:
                w.setFixedSize(cw, ch)
                w.move(round(x), round(y))
                w.raise_()

        cross_w = cw + 2 * h_off
        cross_h = ch + 2 * v_off
        gm = round(14 * scale)
        chev = round(self.ARROW_CHEVRON * scale)
        gw = min(W - 2 * (chev + 4), cross_w + 2 * gm)
        gh = min(H - 2 * (chev + 4), cross_h + 2 * gm)
        green = QRect(round(cx - gw / 2), round(cy - gh / 2),
                      round(gw), round(gh))
        self._green_rect = green

        arrow_geom = {
            'N': (cx - chev / 2, green.top() - chev - 2),
            'S': (cx - chev / 2, green.bottom() + 2),
            'W': (green.left() - chev - 2, cy - chev / 2),
            'E': (green.right() + 2, cy - chev / 2),
        }
        for d, (x, y) in arrow_geom.items():
            a = getattr(self, "arrows", {}).get(d)
            if a is not None:
                a.setFixedSize(chev, chev)
                a.move(round(x), round(y))
                a.raise_()

        if getattr(self, "bidding_widget", None) is not None:
            self.bidding_widget.move(round(cx - self.BID_W / 2),
                                     round(cy - self.BID_H / 2))

    def paintEvent(self, event):
        super().paintEvent(event)
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        g = self._green_rect
        grad = QRadialGradient(float(g.center().x()), float(g.center().y()),
                               float(max(g.width(), g.height())) / 1.4)
        grad.setColorAt(0.0, QColor(COLORS['felt_hi']))
        grad.setColorAt(1.0, QColor(COLORS['table_green']))
        painter.setPen(QPen(QColor(COLORS['felt_rail']), 7))
        painter.setBrush(QBrush(grad))
        painter.drawRoundedRect(g, 14, 14)

    def _setup_ui(self):
        for seat in Seat:
            cw_widget = CardWidget(parent=self)
            cw_widget.setVisible(False)
            cw_widget.card_pressed.connect(
                lambda _c, s=seat: self._on_played_card_pressed(s))
            self.card_widgets[seat] = cw_widget

        self.arrows: Dict[str, DirectionArrow] = {}
        for d in ('N', 'S', 'W', 'E'):
            self.arrows[d] = DirectionArrow(d, self)

        self.bidding_widget = BiddingTableWidget(self)
        self.bidding_widget.setFixedSize(self.BID_W, self.BID_H)

        self._relayout()

    def set_explain_enabled(self, on: bool):
        self._explain_enabled = bool(on)
        cursor = (Qt.CursorShape.PointingHandCursor if on
                  else Qt.CursorShape.ArrowCursor)
        for cw in self.card_widgets.values():
            cw.setCursor(cursor)
        self.bidding_widget.set_explain_enabled(on)

    def _on_played_card_pressed(self, seat: Seat):
        if not self._explain_enabled:
            return
        card = self.played_cards.get(seat)
        if card is not None:
            self.card_explain_requested.emit(seat, card)

    def set_show_bidding(self, show: bool):
        self.show_bidding = show
        self.bidding_widget.setVisible(show)
        if show:
            for cw in self.card_widgets.values():
                cw.setVisible(False)

    def set_auction(self, auction, dealer: Seat):
        self.auction = auction
        self.dealer = dealer
        self.bidding_widget.set_auction(auction, dealer)

    def set_bidding_status(self, status: str):
        self.bidding_status = status
        self.bidding_widget.set_status(status)

    def play_card(self, seat: Seat, card: Card, is_winner: bool = False,
                  dd_lost: bool = False):
        self.played_cards[seat] = card
        cw = self.card_widgets[seat]
        cw.set_card(card, True)
        cw.set_highlighted(is_winner)
        cw.set_dd_lost(dd_lost)
        cw.setVisible(True)

    def set_winner(self, seat: Seat):
        self.winner = seat
        for s, cw in self.card_widgets.items():
            cw.set_highlighted(s == seat)

    def clear_trick(self):
        self.played_cards.clear()
        self.winner = None
        for cw in self.card_widgets.values():
            cw.setVisible(False)
            cw.set_highlighted(False)
            cw.set_dd_lost(False)
        self.update()

    def set_vulnerability(self, vuln: 'Vulnerability'):
        ns_vul = vuln in (Vulnerability.NS, Vulnerability.BOTH)
        ew_vul = vuln in (Vulnerability.EW, Vulnerability.BOTH)
        vul_by_dir = {'N': ns_vul, 'S': ns_vul, 'E': ew_vul, 'W': ew_vul}
        for d, arrow in self.arrows.items():
            arrow.set_vulnerable(vul_by_dir.get(d, False))


class DirectionArrow(QWidget):
    def __init__(self, direction: str, parent=None):
        super().__init__(parent)
        self.direction = direction
        self.setFixedSize(40, 40)
        self._vulnerable = False

    def set_vulnerable(self, vulnerable: bool):
        if self._vulnerable != bool(vulnerable):
            self._vulnerable = bool(vulnerable)
            self.update()

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        if self._vulnerable:
            TRI_COLOR = QColor('#ff9aa8')
        else:
            TRI_COLOR = QColor('#9a9a9a')
        LETTER_COLOR = QColor('#202020')
        painter.setPen(QPen(TRI_COLOR, 2))
        painter.setBrush(QBrush(TRI_COLOR))

        w, h = self.width(), self.height()
        pts = {
            'N': [QPoint(w//2, 3), QPoint(w-3, h-3), QPoint(3, h-3)],
            'S': [QPoint(w//2, h-3), QPoint(3, 3), QPoint(w-3, 3)],
            'E': [QPoint(w-3, h//2), QPoint(3, 3), QPoint(3, h-3)],
            'W': [QPoint(3, h//2), QPoint(w-3, 3), QPoint(w-3, h-3)],
        }
        painter.drawPolygon(QPolygon(pts.get(self.direction, [])))

        painter.setPen(LETTER_COLOR)
        font_pt = max(10, int(min(w, h) * 0.36))
        painter.setFont(QFont("Arial", font_pt, QFont.Weight.Bold))
        verts = pts.get(self.direction, [])
        if verts:
            cx = sum(p.x() for p in verts) // 3
            cy = sum(p.y() for p in verts) // 3
            fm = painter.fontMetrics()
            tw = fm.horizontalAdvance(self.direction)
            th = fm.ascent()
            painter.drawText(cx - tw // 2, cy + th // 2 - 1, self.direction)


class BiddingTableWidget(QFrame):

    bid_clicked = pyqtSignal(object, object)

    _CELL_W = 70
    _CELL_H = 40
    _HEADER_FS = 18
    _CELL_FS = 18

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setStyleSheet(
            "QFrame { background-color: #f0f0f0; border: 1px solid #555;"
            " border-radius: 6px; }"
        )
        self.setMinimumSize(260, 180)
        self._explain_enabled = False
        self._bid_cells = []
        self._setup_ui()

    def set_explain_enabled(self, on: bool):
        self._explain_enabled = bool(on)
        for cell in self._bid_cells:
            cell.setCursor(Qt.CursorShape.PointingHandCursor if on
                           else Qt.CursorShape.ArrowCursor)

    def eventFilter(self, obj, event):
        from PyQt6.QtCore import QEvent
        if (self._explain_enabled
                and event.type() == QEvent.Type.MouseButtonPress
                and event.button() == Qt.MouseButton.LeftButton
                and getattr(obj, "_biq_bid", None) is not None):
            self.bid_clicked.emit(obj._biq_seat, obj._biq_bid)
            return True
        return super().eventFilter(obj, event)

    def _setup_ui(self):
        layout = QVBoxLayout(self)
        layout.setContentsMargins(8, 8, 8, 8)
        layout.setSpacing(4)

        self.header_layout = QHBoxLayout()
        self.header_layout.setSpacing(2)
        layout.addLayout(self.header_layout)

        self.bids_widget = QWidget()
        self.bids_layout = QVBoxLayout(self.bids_widget)
        self.bids_layout.setContentsMargins(0, 0, 0, 0)
        self.bids_layout.setSpacing(2)
        layout.addWidget(self.bids_widget)

        self.status_label = QLabel("")
        self.status_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.status_label.setFont(QFont("Arial", 12))
        layout.addWidget(self.status_label)

        self._render_header(Seat.NORTH)

    def _clear_layout(self, layout):
        while layout.count():
            item = layout.takeAt(0)
            if item.widget():
                item.widget().deleteLater()
            elif item.layout():
                self._clear_layout(item.layout())

    def _render_header(self, dealer: Seat):
        self._clear_layout(self.header_layout)
        seat_chars = ['N', 'E', 'S', 'W']
        for offset in range(4):
            seat_char = seat_chars[(dealer.value + offset) % 4]
            lbl = QLabel(seat_char)
            lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
            lbl.setFont(QFont("Arial", self._HEADER_FS, QFont.Weight.Bold))
            lbl.setFixedSize(self._CELL_W, self._CELL_H - 6)
            lbl.setStyleSheet(
                "background-color: #d8d8d8; color: #000;"
                " border: 1px solid #888; border-radius: 3px;"
            )
            self.header_layout.addWidget(lbl)

    def _make_cell(self, text: str, *, kind: str = 'bid',
                   suit=None) -> QLabel:
        lbl = QLabel(text)
        lbl.setAlignment(Qt.AlignmentFlag.AlignCenter)
        lbl.setFont(QFont("Arial", self._CELL_FS,
                          QFont.Weight.Bold if kind != 'pad' else QFont.Weight.Normal))
        lbl.setFixedSize(self._CELL_W, self._CELL_H)
        if kind == 'pass':
            style = "color: #006400;"
        elif kind == 'double':
            style = "color: blue; font-weight: bold;"
        elif kind == 'redouble':
            style = "color: #00008B; font-weight: bold;"
        elif kind == 'suit' and suit is not None:
            from .styles import get_suit_color
            suit_names = {Suit.SPADES: 'spades', Suit.HEARTS: 'hearts',
                          Suit.DIAMONDS: 'diamonds', Suit.CLUBS: 'clubs'}
            color = get_suit_color(suit_names.get(suit, 'spades'))
            style = f"color: {color}; font-weight: bold;"
        elif kind == 'next':
            style = "color: #777; font-weight: bold;"
        elif kind == 'pad':
            style = "color: #888;"
        else:
            style = "color: #111;"
        lbl.setStyleSheet(
            "QLabel { background-color: #ffffff; border: 1px solid #bbb;"
            f" border-radius: 3px; padding: 2px; {style} }}"
        )
        return lbl

    def set_auction(self, auction, dealer: Seat):
        self._render_header(dealer)

        self._clear_layout(self.bids_layout)
        self._bid_cells = []

        col = 0
        current_row = None

        def _new_row():
            nonlocal current_row
            current_row = QHBoxLayout()
            current_row.setSpacing(2)

        for i, bid in enumerate(auction):
            if col == 0:
                _new_row()
            if getattr(bid, 'is_pass', False):
                cell = self._make_cell("Pass", kind='pass')
            elif getattr(bid, 'is_double', False):
                cell = self._make_cell("X", kind='double')
            elif getattr(bid, 'is_redouble', False):
                cell = self._make_cell("XX", kind='redouble')
            elif getattr(bid, 'suit', None) is not None:
                text = bid.symbol() if hasattr(bid, 'symbol') else str(bid)
                cell = self._make_cell(text, kind='suit', suit=bid.suit)
            else:
                text = bid.symbol() if hasattr(bid, 'symbol') else str(bid)
                cell = self._make_cell(text, kind='bid')
            cell._biq_seat = Seat((dealer.value + i) % 4)
            cell._biq_bid = bid
            cell.installEventFilter(self)
            if self._explain_enabled:
                cell.setCursor(Qt.CursorShape.PointingHandCursor)
            self._bid_cells.append(cell)
            current_row.addWidget(cell)
            col += 1
            if col >= 4:
                self.bids_layout.addLayout(current_row)
                current_row = None
                col = 0

        if not auction and col == 0:
            _new_row()
        if col == 0 and auction:
            _new_row()
        if current_row is not None or not auction:
            if current_row is None:
                _new_row()
            current_row.addWidget(self._make_cell("?", kind='next'))
            col += 1
            while col < 4:
                current_row.addWidget(self._make_cell("", kind='pad'))
                col += 1
            self.bids_layout.addLayout(current_row)

    def set_status(self, text: str):
        self.status_label.setText(text)


class InfoPanel(QFrame):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setStyleSheet(f"""
            QFrame {{ background-color: {COLORS['panel_teal']}; border: 1px solid #243447; border-radius: 4px; }}
            QLabel {{ color: {COLORS['text_white']}; }}
        """)


class SeatInferenceBox(QFrame):

    _SUIT_GLYPH = {0: "♠", 1: "♥", 2: "♦", 3: "♣"}
    _SUIT_COLOR = {0: "#101010", 1: "#c01010",
                   2: "#c01010", 3: "#101010"}

    def __init__(self, seat, label_text: str, parent=None):
        super().__init__(parent)
        self.seat = seat
        self.setStyleSheet("""
            QFrame {
                background-color: #f4f4ee;
                border: 1px solid #8a8a82;
                border-radius: 3px;
            }
            QLabel { color: #111; }
        """)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(6, 4, 6, 4)
        layout.setSpacing(1)
        self.name_label = QLabel(label_text)
        self.name_label.setFont(QFont("Sans Serif", 10,
                                      QFont.Weight.Bold))
        layout.addWidget(self.name_label)
        self.hcp_label = QLabel("Points: —")
        self.hcp_label.setFont(QFont("Sans Serif", 9))
        layout.addWidget(self.hcp_label)
        self.suit_labels = {}
        for suit_val in (0, 1, 2, 3):
            lbl = QLabel(f"{self._SUIT_GLYPH[suit_val]} —")
            lbl.setFont(QFont("Sans Serif", 9))
            lbl.setStyleSheet(
                f"QLabel {{ color: {self._SUIT_COLOR[suit_val]}; }}")
            self.suit_labels[suit_val] = lbl
            layout.addWidget(lbl)
        self.setMinimumWidth(110)
        self.setMaximumWidth(140)

    _RANK_CHAR = "AKQJT98765432"

    def update_from(self, constraints, known_hand=None,
                    played_cards=None):
        played = {(c.suit.value, c.rank.value)
                  for c in (played_cards or [])}
        if known_hand is not None:
            hcp = 0
            length = {0: 0, 1: 0, 2: 0, 3: 0}
            honors = {0: [], 1: [], 2: [], 3: []}
            for c in known_hand.cards:
                if (c.suit.value, c.rank.value) in played:
                    continue
                length[c.suit.value] += 1
                if c.rank.value <= 3:
                    hcp += (4, 3, 2, 1)[c.rank.value]
                    honors[c.suit.value].append(c.rank.value)
            self.hcp_label.setText(f"Points: {hcp}")
            for suit_val in (0, 1, 2, 3):
                glyph = self._SUIT_GLYPH[suit_val]
                honor_chars = "".join(
                    self._RANK_CHAR[r]
                    for r in sorted(honors[suit_val]))
                if honor_chars:
                    self.suit_labels[suit_val].setText(
                        f"{glyph} {length[suit_val]}  {honor_chars}")
                else:
                    self.suit_labels[suit_val].setText(
                        f"{glyph} {length[suit_val]}")
            self.setToolTip("Known exact hand (honors after length)")
            return
        if constraints is None:
            self.hcp_label.setText("Points: —")
            for suit_val in (0, 1, 2, 3):
                self.suit_labels[suit_val].setText(
                    f"{self._SUIT_GLYPH[suit_val]} —")
            self.setToolTip("")
            return
        lo, hi = constraints.hcp_min, constraints.hcp_max
        if (lo, hi) == (0, 37):
            self.hcp_label.setText("Points: —")
        elif lo == hi:
            self.hcp_label.setText(f"Points: {lo}")
        else:
            self.hcp_label.setText(f"Points: {lo}..{hi}")
        for suit_val in (0, 1, 2, 3):
            lo_s, hi_s = constraints.suit_len.get(suit_val, (0, 13))
            if (lo_s, hi_s) == (0, 13):
                txt = f"{self._SUIT_GLYPH[suit_val]} —"
            elif lo_s == hi_s:
                txt = f"{self._SUIT_GLYPH[suit_val]} {lo_s}"
            else:
                txt = f"{self._SUIT_GLYPH[suit_val]} {lo_s}..{hi_s}"
            self.suit_labels[suit_val].setText(txt)
        if constraints.reasons:
            tooltip = "Why:\n" + "\n".join(
                f"• {r}" for r in constraints.reasons)
            self.setToolTip(tooltip)
        else:
            self.setToolTip("")


class TableView(QWidget):

    card_played = pyqtSignal(object, object)
    explain_bid_requested = pyqtSignal(object, object)
    explain_card_requested = pyqtSignal(object, object)

    def __init__(self, parent=None):
        super().__init__(parent)
        self.board: Optional[BoardState] = None
        self.declarer: Optional[Seat] = None
        self.dummy: Optional[Seat] = None
        self.human_controls_declarer = False
        self._local_seat: Seat = Seat.SOUTH
        self._seat_types: Dict[Seat, PlayerType] = {
            s: (PlayerType.HUMAN if s == Seat.SOUTH else PlayerType.COMPUTER)
            for s in Seat
        }
        self._rotation_quarters: int = 0
        self.is_play_phase = False
        self.dummy_revealed = True

        self.setStyleSheet(
            "TableView { background: qradialgradient(cx:0.5, cy:0.32,"
            " radius:1.1, fx:0.5, fy:0.32, stop:0 #16242e,"
            f" stop:0.75 {COLORS['background']}); }}")
        self._setup_ui()

    def _display_seat(self, logical_seat: Seat) -> Seat:
        return Seat((logical_seat.value + self._rotation_quarters) % 4)

    def _logical_seat(self, physical_seat: Seat) -> Seat:
        return Seat((physical_seat.value - self._rotation_quarters) % 4)

    def _setup_ui(self):
        layout = QVBoxLayout(self)
        layout.setSpacing(0)
        layout.setContentsMargins(5, 0, 5, 0)

        self.hand_widgets = {}
        for seat in Seat:
            self.hand_widgets[seat] = FannedHandWidget(seat, horizontal=True)
            self.hand_widgets[seat].label.setVisible(False)
        for seat in (Seat.EAST, Seat.WEST):
            self.hand_widgets[seat].set_compact(True)

        north_row = QHBoxLayout()
        north_row.setSpacing(0)
        north_row.setContentsMargins(0, 0, 0, 0)

        self.north_label = QLabel("N: biq")
        self.north_label.setFont(QFont("Arial", 13, QFont.Weight.Bold))
        self.north_label.setStyleSheet("QLabel { background-color: #14202c; color: #eef3f7; padding: 2px 8px; border:1px solid #3fb950; border-radius: 4px; }")
        self.north_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.north_label.setFixedWidth(180)

        self.hand_widgets[Seat.NORTH].set_player_info(is_human=False)
        self.hand_widgets[Seat.NORTH].setVisible(False)

        self.info_panel = InfoPanel()
        il = QVBoxLayout(self.info_panel)
        il.setContentsMargins(8, 2, 8, 2)
        self.dealer_label = QLabel("Dealer:")
        self.dealer_label.setFont(QFont("Arial", 11))
        il.addWidget(self.dealer_label)
        self.vuln_label = QLabel("Vul.:")
        self.vuln_label.setFont(QFont("Arial", 11))
        il.addWidget(self.vuln_label)

        from PyQt6.QtWidgets import QSizePolicy
        self.info_panel.setMinimumWidth(140)
        self.info_panel.setSizePolicy(QSizePolicy.Policy.Preferred,
                                      QSizePolicy.Policy.Preferred)
        north_spacer_left = QWidget()
        north_spacer_left.setFixedWidth(140)
        north_row.addWidget(north_spacer_left, alignment=Qt.AlignmentFlag.AlignTop)
        north_row.addStretch()
        north_combo = QVBoxLayout()
        north_combo.setContentsMargins(0, 0, 0, 0)
        north_combo.setSpacing(2)
        north_combo.addWidget(self.north_label,
                              alignment=Qt.AlignmentFlag.AlignHCenter)
        north_combo.addWidget(self.hand_widgets[Seat.NORTH])
        north_row.addLayout(north_combo)
        north_row.addStretch()
        north_row.addWidget(self.info_panel, alignment=Qt.AlignmentFlag.AlignTop)
        layout.addLayout(north_row)

        middle_layout = QHBoxLayout()
        middle_layout.setSpacing(10)
        self._middle_layout = middle_layout

        self.west_column = QWidget()
        west_vbox = QVBoxLayout(self.west_column)
        west_vbox.setContentsMargins(0, 0, 0, 0)
        self.west_label = QLabel("W: biq")
        self.west_label.setFont(QFont("Arial", 13, QFont.Weight.Bold))
        self.west_label.setMinimumWidth(180)
        self.west_label.setStyleSheet("QLabel { background-color: #14202c; color: #eef3f7; padding: 3px 8px; border:1px solid #3fb950; border-radius: 4px; }")
        self.west_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        west_vbox.addStretch()
        west_hbox = QHBoxLayout()
        west_hbox.setContentsMargins(0, 0, 0, 0)
        west_hbox.setSpacing(6)
        west_hbox.addStretch()
        west_hbox.addWidget(self.hand_widgets[Seat.WEST])
        west_hbox.addWidget(self.west_label,
                            alignment=Qt.AlignmentFlag.AlignVCenter)
        west_vbox.addLayout(west_hbox)
        self.hand_widgets[Seat.WEST].setVisible(False)
        self.west_inference_box = SeatInferenceBox(Seat.WEST, "West")
        self.west_inference_box.setVisible(False)
        west_inf_row = QHBoxLayout()
        west_inf_row.setContentsMargins(0, 0, 0, 0)
        west_inf_row.addStretch()
        west_inf_row.addWidget(self.west_inference_box)
        west_inf_row.addStretch()
        west_vbox.addLayout(west_inf_row)
        west_vbox.addStretch()
        middle_layout.addWidget(self.west_column, stretch=1)

        trick_container_widget = QWidget()
        trick_container_widget.setSizePolicy(QSizePolicy.Policy.Preferred,
                                             QSizePolicy.Policy.Expanding)
        trick_container = QVBoxLayout(trick_container_widget)
        trick_container.setContentsMargins(0, 0, 0, 0)
        trick_h_wrapper = QHBoxLayout()
        trick_h_wrapper.addStretch()
        self.trick_area = TrickAreaWidget()
        self.trick_area.card_explain_requested.connect(
            self.explain_card_requested)
        self.trick_area.bidding_widget.bid_clicked.connect(
            self.explain_bid_requested)
        trick_h_wrapper.addWidget(self.trick_area)
        trick_h_wrapper.addStretch()
        trick_container.addLayout(trick_h_wrapper, stretch=1)
        middle_layout.addWidget(trick_container_widget, stretch=0)

        self.east_column = QWidget()
        east_vbox = QVBoxLayout(self.east_column)
        east_vbox.setContentsMargins(0, 0, 0, 0)
        self.east_label = QLabel("E: biq")
        self.east_label.setFont(QFont("Arial", 13, QFont.Weight.Bold))
        self.east_label.setMinimumWidth(180)
        self.east_label.setStyleSheet("QLabel { background-color: #14202c; color: #eef3f7; padding: 3px 8px; border:1px solid #3fb950; border-radius: 4px; }")
        self.east_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        east_vbox.addStretch()
        east_hbox = QHBoxLayout()
        east_hbox.setContentsMargins(0, 0, 0, 0)
        east_hbox.setSpacing(6)
        east_hbox.addWidget(self.east_label,
                            alignment=Qt.AlignmentFlag.AlignVCenter)
        east_hbox.addWidget(self.hand_widgets[Seat.EAST])
        east_hbox.addStretch()
        east_vbox.addLayout(east_hbox)
        self.hand_widgets[Seat.EAST].setVisible(False)
        self.east_inference_box = SeatInferenceBox(Seat.EAST, "East")
        self.east_inference_box.setVisible(False)
        east_inf_row = QHBoxLayout()
        east_inf_row.setContentsMargins(0, 0, 0, 0)
        east_inf_row.addStretch()
        east_inf_row.addWidget(self.east_inference_box)
        east_inf_row.addStretch()
        east_vbox.addLayout(east_inf_row)
        east_vbox.addStretch()
        middle_layout.addWidget(self.east_column, stretch=1)

        layout.addLayout(middle_layout, stretch=1)

        self.south_label = QLabel("S: HUMAN")
        self.south_label.setFont(QFont("Arial", 13, QFont.Weight.Bold))
        self.south_label.setStyleSheet("QLabel { background-color: #14202c; color: #58a6ff; padding: 2px 8px; border:1px solid #58a6ff; border-radius: 4px; }")
        self.south_label.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.south_label.setFixedWidth(180)

        self.hand_widgets[Seat.SOUTH].set_player_info(is_human=True)

        south_label_row = QHBoxLayout()
        south_label_row.setContentsMargins(0, 0, 0, 0)
        south_label_row.addStretch()
        south_label_row.addWidget(self.south_label,
                                  alignment=Qt.AlignmentFlag.AlignHCenter)
        south_label_row.addStretch()
        layout.addLayout(south_label_row)

        layout.addSpacing(6)

        self.contract_panel = InfoPanel()
        cl = QVBoxLayout(self.contract_panel)
        cl.setContentsMargins(10, 5, 10, 5)
        self.contract_title = QLabel("Contract:")
        self.contract_title.setFont(QFont("Arial", 12))
        cl.addWidget(self.contract_title)
        self.contract_label = QLabel("")
        self.contract_label.setFont(QFont("Arial", 16, QFont.Weight.Bold))
        cl.addWidget(self.contract_label)

        self.tricks_panel = InfoPanel()
        tl = QVBoxLayout(self.tricks_panel)
        tl.setContentsMargins(10, 5, 10, 5)
        self.tricks_title = QLabel("Tricks:")
        self.tricks_title.setFont(QFont("Arial", 12))
        tl.addWidget(self.tricks_title)
        self._decl_ns = None
        self.tricks_label = QLabel("NS 0 – EW 0")
        self.tricks_label.setFont(QFont("Arial", 16, QFont.Weight.Bold))
        tl.addWidget(self.tricks_label)

        south_row = QGridLayout()
        south_row.setSpacing(0)
        south_row.setContentsMargins(0, 0, 0, 4)
        south_row.addWidget(self.contract_panel, 0, 0,
                            Qt.AlignmentFlag.AlignLeft | Qt.AlignmentFlag.AlignBottom)
        south_row.addWidget(self.hand_widgets[Seat.SOUTH], 0, 1,
                            Qt.AlignmentFlag.AlignHCenter | Qt.AlignmentFlag.AlignBottom)
        south_row.addWidget(self.tricks_panel, 0, 2,
                            Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignBottom)
        south_row.setColumnStretch(0, 1)
        south_row.setColumnStretch(2, 1)
        layout.addLayout(south_row)

        for seat, hw in self.hand_widgets.items():
            hw.card_selected.connect(self._on_card_selected)

        self.tricks_panel.setVisible(False)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self._fit_compact_fans()

    def _fit_compact_fans(self):
        try:
            hw = self.hand_widgets[Seat.WEST]
            spacing = self._middle_layout.spacing()
            m = self.layout().contentsMargins()
            felt = max(self.trick_area.minimumWidth(), self.trick_area.minimumSizeHint().width(), 300)
            avail = (self.width() - m.left() - m.right() - felt - 2 * spacing
                     - self.west_label.width() - self.east_label.width() - 2 * 6 - 8)
            per_side = avail // 2
            for seat in (Seat.EAST, Seat.WEST):
                self.hand_widgets[seat].set_row_width_limit(max(CARD_WIDTH + 4 * 18, per_side - 8))
            gap = max(6, round(CARD_WIDTH * 0.06))
            full = max(22, round(CARD_WIDTH * 0.19))
            step = int((per_side - CARD_WIDTH - 3 * gap) // 12)
            step = None if step >= full else max(18, step)
        except Exception:
            return
        if step != hw.compact_step:
            for seat in (Seat.EAST, Seat.WEST):
                self.hand_widgets[seat].set_compact_step(step)
            self._balance_side_columns()

    def set_explain_enabled(self, on: bool):
        self.trick_area.set_explain_enabled(on)

    def set_local_seat(self, seat: Seat):
        if seat is None:
            seat = Seat.SOUTH
        self._local_seat = seat
        self._rotation_quarters = (Seat.SOUTH.value - seat.value) % 4
        for physical_seat in Seat:
            self.hand_widgets[physical_seat].logical_seat = self._logical_seat(physical_seat)
        if self.board is not None:
            self._reapply_orientation()

    def _reapply_orientation(self):
        if self.board is None:
            return
        for physical_seat in Seat:
            logical = self._logical_seat(physical_seat)
            widget = self.hand_widgets[physical_seat]
            widget.logical_seat = logical
            hand = self.board.hands.get(logical)
            face_up = (logical == self._local_seat) or widget.isVisible()
            if hand is not None and widget.isVisible():
                widget.set_hand(hand, face_up=face_up)
        self._refresh_seat_labels()

    _TYPE_ICON = {
        PlayerType.HUMAN: "👤",
        PlayerType.COMPUTER: "🖥",
        PlayerType.EXTERNAL: "🖧",
    }
    _TYPE_BG = {
        PlayerType.HUMAN: "#58a6ff",
        PlayerType.COMPUTER: "#eef3f7",
        PlayerType.EXTERNAL: "#3fb950",
    }

    def set_left_inset(self, px: int):
        lay = getattr(self, '_middle_layout', None)
        if lay is None:
            return
        m = lay.contentsMargins()
        lay.setContentsMargins(max(0, int(px)), m.top(), m.right(), m.bottom())

    def set_seat_types(self, mapping: Dict[Seat, PlayerType]):
        for s in Seat:
            if s in mapping and mapping[s] is not None:
                self._seat_types[s] = mapping[s]
        self._refresh_seat_labels()

    def _seat_label_markup(self, logical: Seat):
        char = {Seat.NORTH: 'N', Seat.EAST: 'E',
                Seat.SOUTH: 'S', Seat.WEST: 'W'}[logical]
        ptype = self._seat_types.get(logical, PlayerType.COMPUTER)
        icon = self._TYPE_ICON.get(ptype, "🖥")
        if logical == self._local_seat and ptype == PlayerType.HUMAN:
            who = "You"
        else:
            who = {PlayerType.HUMAN: "Human",
                   PlayerType.COMPUTER: "Computer",
                   PlayerType.EXTERNAL: "Network"}.get(ptype, "Computer")
        fg = self._TYPE_BG.get(ptype, "#eef3f7")
        style = (f"QLabel {{ background-color: #14202c; color: {fg}; "
                 f"padding: 2px 8px; border-radius: 3px; }}")
        return f"{char}: {icon} {who}", style

    def _refresh_seat_labels(self):
        labels = {
            Seat.NORTH: self.north_label,
            Seat.EAST: self.east_label,
            Seat.SOUTH: self.south_label,
            Seat.WEST: self.west_label,
        }
        for physical_seat, label in labels.items():
            logical = self._logical_seat(physical_seat)
            text, style = self._seat_label_markup(logical)
            label.setText(text)
            label.setStyleSheet(style)

    def _on_card_selected(self, seat: Seat, card: Card):
        self.card_played.emit(seat, card)

    def set_board(self, board: BoardState):
        self.board = board
        self.declarer = None
        self.dummy = None
        self.is_play_phase = False

        self.dealer_label.setText(f"Dealer: {board.dealer.to_char()}")
        vuln_map = {Vulnerability.NONE: 'None', Vulnerability.NS: 'N-S', Vulnerability.EW: 'E-W', Vulnerability.BOTH: 'Both'}
        self.vuln_label.setText(f"Vul.: {vuln_map[board.vulnerability]}")
        try:
            self.trick_area.set_vulnerability(board.vulnerability)
        except Exception:
            pass

        self._refresh_seat_labels()

        local_physical = self._display_seat(self._local_seat)
        for physical_seat in Seat:
            logical = self._logical_seat(physical_seat)
            widget = self.hand_widgets[physical_seat]
            widget.logical_seat = logical
            widget.set_player_info(is_human=(logical == self._local_seat))
            if physical_seat == local_physical and logical in board.hands:
                widget.setVisible(True)
                widget.set_hand(board.hands[logical], face_up=True)
            else:
                widget.setVisible(False)
                widget.clear()

        self.trick_area.clear_trick()
        self.trick_area.set_show_bidding(True)
        self.trick_area.set_auction([], board.dealer)
        self.trick_area.set_bidding_status("")
        self._decl_ns = None
        self.tricks_label.setText("NS 0 – EW 0")
        self.contract_label.setText("")

        self.tricks_panel.setVisible(False)

        self._balance_side_columns()

    def update_auction(self, auction, dealer: Seat):
        self.trick_area.set_auction(auction, dealer)

    def set_auction_complete(self, msg: str = "bidding finished"):
        self.trick_area.set_bidding_status(msg)

    def setup_declarer_play(self, contract: Contract):
        self.declarer = contract.declarer
        self.dummy = contract.declarer.partner()
        self.is_play_phase = True

        local = self._local_seat
        char_names = {Seat.NORTH: 'N', Seat.EAST: 'E',
                      Seat.SOUTH: 'S', Seat.WEST: 'W'}

        for physical_seat in Seat:
            logical = self._logical_seat(physical_seat)
            self.hand_widgets[physical_seat].logical_seat = logical
            self.hand_widgets[physical_seat].set_player_info(
                is_human=(logical == local),
                is_dummy=(logical == self.dummy),
                is_declarer=(logical == self.declarer),
            )

        local_widget = self.hand_widgets[self._display_seat(local)]
        local_widget.setVisible(True)
        if local in self.board.hands:
            local_widget.set_hand(self.board.hands[local], face_up=True)

        dummy_widget = self.hand_widgets[self._display_seat(self.dummy)]
        opposing_side_declared = (
            self.dummy != local and self.dummy != local.partner()
        )
        for hw in self.hand_widgets.values():
            if hw is not dummy_widget:
                hw.set_four_column_layout(False)
        dummy_widget.set_four_column_layout(opposing_side_declared)

        self.dummy_revealed = self.dummy == local
        if self.dummy_revealed and self.dummy in self.board.hands:
            dummy_widget.set_hand(self.board.hands[self.dummy], face_up=True)
            dummy_widget.setVisible(True)
        else:
            dummy_widget.setVisible(False)
            dummy_widget.clear()

        if self.human_controls_declarer and self.declarer in self.board.hands:
            dec_widget = self.hand_widgets[self._display_seat(self.declarer)]
            dec_widget.set_hand(self.board.hands[self.declarer], face_up=True)
            dec_widget.setVisible(True)

        labels = {
            Seat.NORTH: self.north_label,
            Seat.EAST: self.east_label,
            Seat.SOUTH: self.south_label,
            Seat.WEST: self.west_label,
        }
        styles = {
            'declarer': "QLabel { background-color: #14202c; color: #d9b25b; padding: 3px 8px; border-radius: 3px; }",
            'dummy':    "QLabel { background-color: #14202c; color: #3fb950; padding: 3px 8px; border-radius: 3px; }",
            'human':    "QLabel { background-color: #14202c; color: #58a6ff; padding: 2px 8px; border-radius: 3px; }",
            'ai':       "QLabel { background-color: #14202c; color: #eef3f7; padding: 3px 8px; border-radius: 3px; }",
        }
        for physical_seat, label in labels.items():
            logical = self._logical_seat(physical_seat)
            char = char_names[logical]
            if logical == self.declarer and logical == local:
                label.setText(f"{char}: Declarer (you)")
                label.setStyleSheet(styles['declarer'])
            elif logical == self.declarer:
                label.setText(f"{char}: Declarer")
                label.setStyleSheet(styles['declarer'])
            elif logical == self.dummy and logical == local:
                label.setText(f"{char}: Dummy (you)")
                label.setStyleSheet(styles['dummy'])
            elif logical == self.dummy:
                label.setText(f"{char}: Dummy")
                label.setStyleSheet(styles['dummy'])
            elif logical == local:
                label.setText(f"{char}: HUMAN")
                label.setStyleSheet(styles['human'])
            else:
                label.setText(f"{char}: biq")
                label.setStyleSheet(styles['ai'])

        self.contract_label.setText(f"{contract.declarer.to_char()} {contract.to_str()}")
        self._decl_ns = contract.declarer.is_ns()
        self.trick_area.set_show_bidding(False)
        self.tricks_panel.setVisible(True)

        self._balance_side_columns()

    def _balance_side_columns(self):
        try:
            w_hint = self.west_column.sizeHint().width()
            e_hint = self.east_column.sizeHint().width()
            target = max(w_hint, e_hint, 90)
            self.west_column.setMinimumWidth(target)
            self.east_column.setMinimumWidth(target)
        except Exception:
            pass

    def reveal_dummy(self):
        if self.dummy_revealed or self.dummy is None or self.board is None:
            return
        self.dummy_revealed = True
        if self.dummy in self.board.hands:
            dummy_widget = self.hand_widgets[self._display_seat(self.dummy)]
            dummy_widget.set_hand(self.board.hands[self.dummy], face_up=True)
            dummy_widget.setVisible(True)
        self._balance_side_columns()

    def face_up_seats(self) -> set:
        out = set()
        for logical in Seat:
            try:
                w = self.hand_widgets[self._display_seat(logical)]
                if (not w.isHidden()) and getattr(w, "face_up", False):
                    out.add(logical)
            except (KeyError, AttributeError):
                continue
        return out

    def set_hand_visible(self, seat: Seat, visible: bool):
        if self.board and seat in self.board.hands:
            ds = self._display_seat(seat)
            self.hand_widgets[ds].setVisible(visible)
            if ds in (Seat.EAST, Seat.WEST):
                self._fit_compact_fans()
                self._balance_side_columns()
            if visible:
                hand = self.board.hands[seat]
                if not getattr(hand, "cards", None):
                    snap = getattr(self, "_eoh_hands", None)
                    if snap and snap.get(seat) is not None:
                        hand = snap[seat]
                self.hand_widgets[ds].set_hand(hand, face_up=True)
                if seat == self.dummy:
                    self.dummy_revealed = True

    def hide_all_hands(self):
        for widget in self.hand_widgets.values():
            try:
                widget.setVisible(False)
            except Exception:
                pass
        self._balance_side_columns()
        self.clear_trick()

    def set_hand_selectable(self, seat: Seat, selectable: bool, lead_suit: Optional[Suit] = None):
        ds = self._display_seat(seat)
        self.hand_widgets[ds].set_selectable(selectable)
        if selectable:
            self.hand_widgets[ds].highlight_legal(lead_suit)

    def play_card_to_trick(self, seat: Seat, card: Card, is_winner: bool = False):
        ds = self._display_seat(seat)
        self.trick_area.play_card(ds, card, is_winner)
        self.hand_widgets[ds].remove_card(card)

    def show_trick_winner(self, winner: Seat):
        self.trick_area.set_winner(self._display_seat(winner))

    def clear_trick(self):
        self.trick_area.clear_trick()

    def update_tricks(self, dec_tricks: int, def_tricks: int):
        decl_ns = getattr(self, '_decl_ns', None)
        if decl_ns is None:
            self.tricks_label.setText(f"Decl {dec_tricks} – Def {def_tricks}")
            return
        ns, ew = (dec_tricks, def_tricks) if decl_ns else (def_tricks, dec_tricks)
        self.tricks_label.setText(f"NS {ns} – EW {ew}")

    def show_end_of_hand_view(self, original_hands, tricks):
        if not original_hands:
            return
        self._eoh_hands = dict(original_hands)
        declaring = {s for s in (self.declarer, self.dummy) if s is not None}
        for physical_seat, widget in self.hand_widgets.items():
            logical = self._logical_seat(physical_seat)
            hand = original_hands.get(logical)
            if hand is None:
                continue
            widget.set_hand(hand, face_up=True)
            if not declaring or logical in declaring:
                try:
                    widget.setVisible(True)
                except Exception:
                    pass
            widget.set_selectable(False)

        winners_by_seat = {seat: [] for seat in self.hand_widgets}
        for tr in tricks or []:
            if (tr.winner is None or tr.leader is None
                    or not tr.cards):
                continue
            try:
                idx = (tr.winner.value - tr.leader.value) % 4
                if 0 <= idx < len(tr.cards):
                    winning_card = tr.cards[idx]
                    physical = self._display_seat(tr.winner)
                    if physical in winners_by_seat:
                        winners_by_seat[physical].append(winning_card)
            except Exception:
                continue

        for physical_seat, winning_cards in winners_by_seat.items():
            widget = self.hand_widgets.get(physical_seat)
            if widget is not None:
                widget.set_trick_winners(winning_cards)

        try:
            self.trick_area.clear_trick()
        except Exception:
            pass

    def clear_end_of_hand_view(self):
        self._eoh_hands = None
        for widget in self.hand_widgets.values():
            try:
                widget.clear_trick_winners()
            except Exception:
                pass

    def end_review(self):
        saved = getattr(self, "_review_saved_layout", None)
        if saved is None:
            return
        for physical_seat, flag in saved.items():
            try:
                self.hand_widgets[physical_seat].set_four_column_layout(flag)
            except Exception:
                pass
        self._review_saved_layout = None

    def show_review_position(self, original_hands, tricks, cards_played: int,
                             dd_lost=None):
        if not original_hands or not tricks:
            return
        cards_played = max(0, int(cards_played))

        remaining = {seat: list(h.cards) for seat, h in original_hands.items()}
        played_so_far = 0
        current_trick = None
        completed_tricks = []
        winner_cards = {seat: [] for seat in original_hands}
        for tr in tricks:
            if played_so_far >= cards_played:
                break
            cards_list = list(getattr(tr, 'cards', []) or [])
            leader = getattr(tr, 'leader', None)
            if leader is None or not cards_list:
                continue
            leader_idx = int(leader.value) if hasattr(leader, 'value') else 0
            in_this_trick = []
            for j, c in enumerate(cards_list):
                if played_so_far + j >= cards_played:
                    break
                seat_val = (leader_idx + j) % 4
                seat = Seat(seat_val)
                hand_cards = remaining.get(seat, [])
                try:
                    hand_cards.remove(c)
                except ValueError:
                    pass
                in_this_trick.append((seat, c))
            consumed = len(in_this_trick)
            if consumed == len(cards_list):
                winner = getattr(tr, 'winner', None)
                if (winner is not None and hasattr(winner, 'value')
                        and len(cards_list) == 4):
                    win_idx = (int(winner.value) - leader_idx) % 4
                    if 0 <= win_idx < len(cards_list):
                        winner_cards.setdefault(winner, []).append(
                            cards_list[win_idx])
                completed_tricks.append(tr)
                current_trick = None
            else:
                current_trick = in_this_trick
            played_so_far += consumed

        from backend.models import Hand
        dd_lost = set(dd_lost or ())
        if getattr(self, "_review_saved_layout", None) is None:
            self._review_saved_layout = {
                s: self.hand_widgets[s].four_column_layout
                for s in (Seat.EAST, Seat.WEST) if s in self.hand_widgets}
        for physical_seat, widget in self.hand_widgets.items():
            if physical_seat in (Seat.EAST, Seat.WEST):
                widget.four_column_layout = True
            logical = self._logical_seat(physical_seat)
            cards = remaining.get(logical, [])
            widget.set_hand(Hand(cards=cards), face_up=True)
            widget.set_selectable(False)
            widget.set_dd_lost({(su, r) for (se, su, r) in dd_lost if se == logical})
            try:
                widget.setVisible(True)
            except Exception:
                pass
            wins = winner_cards.get(logical, [])
            try:
                if wins:
                    widget.set_trick_winners(wins)
                else:
                    widget.clear_trick_winners()
            except Exception:
                pass

        self._balance_side_columns()

        try:
            self.trick_area.clear_trick()
            if current_trick:
                for seat, card in current_trick:
                    self.trick_area.play_card(
                        self._display_seat(seat), card, is_winner=False,
                        dd_lost=(seat, card.suit, card.rank) in dd_lost)
        except Exception:
            pass

    def set_contract(self, contract_str: str, declarer: str):
        self.contract_label.setText(f"{declarer} {contract_str}")
        if declarer and declarer[0] in "NSEW":
            self._decl_ns = declarer[0] in "NS"
