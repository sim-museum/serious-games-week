# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import array
import errno
import fcntl
import glob
import json
import os
import stat
import struct

from PyQt6.QtCore import QObject, QSocketNotifier, QTimer, pyqtSignal

EVENT = struct.Struct("<IhBB")
JS_BUTTON, JS_AXIS, JS_INIT = 0x01, 0x02, 0x80
JSIOCGAXES, JSIOCGBUTTONS = 0x80016A11, 0x80016A12


def _jsiocgname(length):
    return 0x80006A13 + (length << 16)


XPAD_BUTTONS = ["a", "b", "x", "y", "lb", "rb", "back", "start", "guide", "ls", "rs"]
XPAD_AXES = {0: "lx", 1: "ly", 2: "lt", 3: "rx", 4: "ry", 5: "rt", 6: "hatx", 7: "haty"}
DIRECTIONS = ("up", "down", "left", "right")
NAMES = tuple(XPAD_BUTTONS) + ("lt", "rt") + DIRECTIONS

REPEAT_DELAY = 350
REPEAT_EVERY = 110
STICK_ON, STICK_OFF = 0.55, 0.35
TRIGGER_ON = 0.5

CONFIG = os.path.expanduser("~/.config/sgw/pads.json")


def _layouts():
    try:
        with open(CONFIG) as f:
            data = json.load(f)
        return data if isinstance(data, dict) else {}
    except (OSError, ValueError):
        return {}


def layout_for(name, n_axes):
    buttons, axes = list(XPAD_BUTTONS), dict(XPAD_AXES)
    if n_axes and n_axes < 8 and n_axes >= 2:
        axes = {0: "lx", 1: "ly"}
        if n_axes >= 4:
            axes[n_axes - 2], axes[n_axes - 1] = "hatx", "haty"
        if n_axes >= 6:
            axes[2], axes[3] = "rx", "ry"
    swap = False
    for key, spec in _layouts().items():
        if key and key.lower() in (name or "").lower() and isinstance(spec, dict):
            if isinstance(spec.get("buttons"), list):
                buttons = [str(b) for b in spec["buttons"]]
            if isinstance(spec.get("axes"), dict):
                axes = {int(k): str(v) for k, v in spec["axes"].items()}
            swap = bool(spec.get("swap_ab"))
    if swap:
        buttons = ["b" if b == "a" else "a" if b == "b" else b for b in buttons]
    return buttons, axes


def device_paths():
    env = os.environ.get("SGW_PADS")
    if env is not None:
        return [p for p in (s.strip() for s in env.split(",")) if p]
    def num(p):
        tail = p.rsplit("js", 1)[-1]
        return int(tail) if tail.isdigit() else 999
    return sorted(glob.glob("/dev/input/js*"), key=num)


class Pad(QObject):
    pressed = pyqtSignal(str, bool)
    released = pyqtSignal(str)
    lost = pyqtSignal()

    def __init__(self, path, parent=None):
        super().__init__(parent)
        self.path = path
        self.name = os.path.basename(path)
        self.fd = None
        self._notifier = None
        self._buf = b""
        self._held = set()
        self._axis = {}
        self._repeat_dir = None
        self._repeat = QTimer(self)
        self._repeat.timeout.connect(self._on_repeat)
        self._fifo = False
        self.buttons, self.axes = list(XPAD_BUTTONS), dict(XPAD_AXES)
        self._open()

    def _open(self):
        try:
            self._fifo = stat.S_ISFIFO(os.stat(self.path).st_mode)
            self.fd = os.open(self.path, os.O_RDONLY | os.O_NONBLOCK)
        except OSError:
            self.fd = None
            return
        n_axes = 8
        try:
            buf = array.array("B", [0] * 128)
            fcntl.ioctl(self.fd, _jsiocgname(128), buf)
            self.name = buf.tobytes().split(b"\0", 1)[0].decode("utf-8", "replace") or self.name
            a = array.array("B", [0])
            fcntl.ioctl(self.fd, JSIOCGAXES, a)
            n_axes = a[0]
        except OSError:
            pass
        self.buttons, self.axes = layout_for(self.name, n_axes)
        self._notifier = QSocketNotifier(self.fd, QSocketNotifier.Type.Read, self)
        self._notifier.activated.connect(self._readable)

    @property
    def ok(self):
        return self.fd is not None

    def close(self):
        self._repeat.stop()
        if self._notifier is not None:
            self._notifier.setEnabled(False)
            self._notifier.deleteLater()
            self._notifier = None
        if self.fd is not None:
            try:
                os.close(self.fd)
            except OSError:
                pass
            self.fd = None

    def _readable(self, *_):
        try:
            data = os.read(self.fd, EVENT.size * 64)
        except OSError as e:
            if e.errno in (errno.EAGAIN, errno.EWOULDBLOCK):
                return
            self._gone()
            return
        if not data:
            if self._fifo:
                self.close()
                self._open()
                return
            self._gone()
            return
        self._buf += data
        while len(self._buf) >= EVENT.size:
            _t, value, kind, number = EVENT.unpack_from(self._buf)
            self._buf = self._buf[EVENT.size:]
            self._event(value, kind, number)

    def _gone(self):
        self.close()
        for name in list(self._held):
            self.released.emit(name)
        self._held.clear()
        self.lost.emit()

    def _event(self, value, kind, number):
        init = bool(kind & JS_INIT)
        kind &= ~JS_INIT
        if kind == JS_BUTTON:
            if number < len(self.buttons):
                name = self.buttons[number]
                if init:
                    return
                self._set(name, bool(value))
        elif kind == JS_AXIS:
            axis = self.axes.get(number)
            if axis is None:
                return
            self._axis[axis] = value / 32767.0
            if init:
                return
            if axis in ("lt", "rt"):
                self._set(axis, self._axis[axis] > TRIGGER_ON)
            else:
                self._directions()

    def _directions(self):
        def held(neg_name, pos_name, hat, stick):
            h = self._axis.get(hat, 0.0)
            s = self._axis.get(stick, 0.0)
            for name, sign in ((neg_name, -1), (pos_name, 1)):
                on = sign * h > 0.5 or sign * s > (STICK_OFF if name in self._held else STICK_ON)
                self._set(name, on)
        held("left", "right", "hatx", "lx")
        held("up", "down", "haty", "ly")

    def _set(self, name, on):
        if on and name not in self._held:
            self._held.add(name)
            self.pressed.emit(name, False)
            if name in DIRECTIONS:
                self._repeat_dir = name
                self._repeat.start(REPEAT_DELAY)
        elif not on and name in self._held:
            self._held.discard(name)
            if name == self._repeat_dir:
                self._repeat.stop()
                self._repeat_dir = None
            self.released.emit(name)

    def _on_repeat(self):
        if self._repeat_dir in self._held:
            self.pressed.emit(self._repeat_dir, True)
            self._repeat.start(REPEAT_EVERY)
        else:
            self._repeat.stop()

    def is_held(self, name):
        return name in self._held


class Pads(QObject):
    changed = pyqtSignal()

    def __init__(self, parent=None, watch=True):
        super().__init__(parent)
        self.pads = []
        self.rescan()
        self._timer = QTimer(self)
        self._timer.timeout.connect(self.rescan)
        if watch:
            self._timer.start(2000)

    def rescan(self):
        paths = device_paths()
        before = [p.path for p in self.pads]
        keep = [p for p in self.pads if p.path in paths and p.ok]
        for p in self.pads:
            if p not in keep:
                p.close()
                p.deleteLater()
        have = {p.path for p in keep}
        for path in paths:
            if path not in have:
                pad = Pad(path, self)
                if pad.ok:
                    keep.append(pad)
                else:
                    pad.deleteLater()
        keep.sort(key=lambda p: paths.index(p.path))
        self.pads = keep
        if [p.path for p in self.pads] != before:
            self.changed.emit()

    def by_path(self, path):
        for p in self.pads:
            if p.path == path:
                return p
        return None

    def labels(self):
        return [(p.path, "Pad %d (%s)" % (i + 1, p.name)) for i, p in enumerate(self.pads)]


def write_event(fd, name, value=1, buttons=None, axes=None):
    buttons = buttons or XPAD_BUTTONS
    if name in buttons:
        os.write(fd, EVENT.pack(0, 1 if value else 0, JS_BUTTON, buttons.index(name)))
        return
    axes = axes or XPAD_AXES
    inv = {v: k for k, v in axes.items()}
    if name in ("lt", "rt"):
        os.write(fd, EVENT.pack(0, 32767 if value else -32767, JS_AXIS, inv[name]))
        return
    hat, sign = {"left": ("hatx", -1), "right": ("hatx", 1), "up": ("haty", -1), "down": ("haty", 1)}[name]
    os.write(fd, EVENT.pack(0, sign * 32767 if value else 0, JS_AXIS, inv[hat]))
