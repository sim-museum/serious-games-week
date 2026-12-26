# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import (QButtonGroup, QComboBox, QDialog, QDialogButtonBox, QFormLayout, QGridLayout,
                             QGroupBox, QHBoxLayout, QLabel, QLineEdit, QListWidget, QListWidgetItem, QRadioButton,
                             QSpinBox, QStackedWidget, QVBoxLayout, QWidget)

from . import screens, seats as seatlib
from .discovery import Browser, addresses, parse_address
from .pads import Pads

MODES = [("local", "Everyone at this computer"), ("host", "Host: others join over the LAN or Tailscale"),
         ("join", "Join a game")]


class Lobby(QDialog):
    def __init__(self, rules, parent=None, plan=None, pads=None, name=""):
        super().__init__(parent)
        self.rules = rules
        self.setWindowTitle("%s: who is playing" % rules.title)
        self.pads = pads if pads is not None else Pads(self)
        self._plan = plan or seatlib.load(rules)
        if name and not self._plan.name:
            self._plan.name = name
        self._plan.port = self._plan.port or rules.port
        self.n_screens = screens.count()
        self._building = False

        outer = QVBoxLayout(self)
        head = QLabel("<b>%s</b> &nbsp; %d seat%s; this computer: %d monitor%s, %s" % (
            rules.title, len(rules.seat_names), "" if len(rules.seat_names) == 1 else "s", self.n_screens,
            "" if self.n_screens == 1 else "s", self._pad_count_text()))
        self.head = head
        outer.addWidget(head)

        row = QHBoxLayout()
        self.mode_group = QButtonGroup(self)
        self.mode_buttons = {}
        for i, (key, text) in enumerate(MODES):
            b = QRadioButton(text)
            self.mode_group.addButton(b, i)
            self.mode_buttons[key] = b
            row.addWidget(b)
        row.addStretch(1)
        outer.addLayout(row)

        self.stack = QStackedWidget()
        outer.addWidget(self.stack, 1)
        self.stack.addWidget(self._seats_page())
        self.stack.addWidget(self._join_page())

        self.trouble = QLabel()
        self.trouble.setWordWrap(True)
        self.trouble.setStyleSheet("color: #b3261e;")
        outer.addWidget(self.trouble)
        hint = QLabel("Press A on a pad to give it a seat. Press any button to see which pad it is.")
        hint.setStyleSheet("color: gray;")
        outer.addWidget(hint)
        self.pad_seen = QLabel()
        self.pad_seen.setStyleSheet("color: #b07800; font-weight: bold;")
        outer.addWidget(self.pad_seen)

        self.buttons = QDialogButtonBox(QDialogButtonBox.StandardButton.Ok | QDialogButtonBox.StandardButton.Cancel)
        self.buttons.accepted.connect(self._accept)
        self.buttons.rejected.connect(self.reject)
        outer.addWidget(self.buttons)

        self.mode_buttons.get(self._plan.mode, self.mode_buttons["local"]).setChecked(True)
        self.mode_group.idToggled.connect(lambda _i, on: on and self._mode_changed())
        self.pads.changed.connect(self._pads_changed)
        self._wire_pads()
        self._mode_changed()

    def _seats_page(self):
        page = QWidget()
        v = QVBoxLayout(page)
        v.setContentsMargins(0, 0, 0, 0)
        grid = QGridLayout()
        for c, t in enumerate(["Seat", "Played by", "Name", "Monitor"]):
            lab = QLabel("<b>%s</b>" % t)
            grid.addWidget(lab, 0, c)
        self.rows = []
        for i, seat_name in enumerate(self.rules.seat_names):
            who = QComboBox()
            name = QLineEdit()
            name.setMaxLength(12)
            name.setPlaceholderText("name")
            mon = QComboBox()
            for t in screens.labels():
                mon.addItem(t)
            grid.addWidget(QLabel(seat_name), i + 1, 0)
            grid.addWidget(who, i + 1, 1)
            grid.addWidget(name, i + 1, 2)
            grid.addWidget(mon, i + 1, 3)
            who.currentIndexChanged.connect(self._changed)
            mon.currentIndexChanged.connect(self._changed)
            name.textChanged.connect(self._changed)
            self.rows.append((who, name, mon))
        grid.setColumnStretch(1, 2)
        grid.setColumnStretch(2, 1)
        v.addLayout(grid)

        self.host_box = QGroupBox("Hosting")
        form = QFormLayout(self.host_box)
        self.port = QSpinBox()
        self.port.setRange(1024, 65535)
        self.port.setValue(int(self._plan.port or self.rules.port))
        self.host_password = QLineEdit(self._plan.password)
        self.host_password.setPlaceholderText("none: anyone may join")
        self.host_password.setEchoMode(QLineEdit.EchoMode.Password)
        self.addr = QLabel()
        self.addr.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        self.addr.setWordWrap(True)
        form.addRow("Port", self.port)
        form.addRow("Password", self.host_password)
        form.addRow("Give the players", self.addr)
        self.port.valueChanged.connect(self._show_addresses)
        v.addWidget(self.host_box)
        v.addStretch(1)
        self._fill_seats()
        return page

    def _join_page(self):
        page = QWidget()
        v = QVBoxLayout(page)
        v.setContentsMargins(0, 0, 0, 0)
        v.addWidget(QLabel("Games on this LAN (a game over Tailscale is joined by its address):"))
        self.found = QListWidget()
        self.found.setMinimumHeight(110)
        self.found.currentItemChanged.connect(self._found_picked)
        self.found.itemDoubleClicked.connect(lambda _it: self._accept())
        v.addWidget(self.found)
        self.seek_note = QLabel()
        self.seek_note.setStyleSheet("color: gray;")
        v.addWidget(self.seek_note)
        form = QFormLayout()
        self.address = QLineEdit(self._plan.address)
        self.address.setPlaceholderText("the host's address: 192.168.1.20, 100.101.102.103, or a name; :port if not %d"
                                        % self.rules.port)
        self.join_name = QLineEdit(self._plan.name)
        self.join_name.setMaxLength(12)
        self.join_password = QLineEdit()
        self.join_password.setEchoMode(QLineEdit.EchoMode.Password)
        self.join_password.setPlaceholderText("if the host set one")
        form.addRow("Address", self.address)
        form.addRow("Your name", self.join_name)
        form.addRow("Password", self.join_password)
        v.addLayout(form)
        self.address.textChanged.connect(self._changed)
        self.join_name.textChanged.connect(self._changed)

        self.extra_box = QGroupBox("More players at this computer (each on a monitor of their own)")
        g = QGridLayout(self.extra_box)
        self.extra_rows = []
        for i in range(max(0, min(self.rules.max_here, len(self.rules.seat_names) - 1) - 1)):
            who = QComboBox()
            name = QLineEdit()
            name.setMaxLength(12)
            name.setPlaceholderText("name")
            mon = QComboBox()
            for t in screens.labels():
                mon.addItem(t)
            g.addWidget(who, i, 0)
            g.addWidget(name, i, 1)
            g.addWidget(mon, i, 2)
            who.currentIndexChanged.connect(self._changed)
            mon.currentIndexChanged.connect(self._changed)
            self.extra_rows.append((who, name, mon))
        v.addWidget(self.extra_box)
        self.extra_box.setVisible(bool(self.extra_rows))
        v.addStretch(1)
        self.browser = Browser(self.rules.game, self)
        self.browser.changed.connect(self._fill_found)
        if self.browser.error:
            self.seek_note.setText("Not listening for LAN games: " + self.browser.error)
        self._fill_extras()
        self._fill_found()
        return page

    def _pad_count_text(self):
        n = len(self.pads.pads)
        return "no pads" if n == 0 else "%d pad%s" % (n, "" if n == 1 else "s")

    def _choices(self, mode):
        out = []
        if self.rules.ai_ok:
            out.append(("ai", "", "The computer"))
        out.append(("here", seatlib.KEYBOARD, "Keyboard and mouse"))
        for path, label in self.pads.labels():
            out.append(("here", path, label))
        if mode == "host":
            out.append(("net", "", "A network player (joins)"))
        return out

    def _mode(self):
        return MODES[max(0, self.mode_group.checkedId())][0]

    def _fill_seats(self):
        self._building = True
        mode = self._mode() if hasattr(self, "mode_group") else self._plan.mode
        choices = self._choices(mode)
        for seat, (who, name, mon) in zip(self._plan.seats, self.rows):
            who.clear()
            for kind, dev, text in choices:
                who.addItem(text, (kind, dev))
            want = (seat.kind, seat.device if seat.kind == "here" else "")
            idx = next((i for i, c in enumerate(choices) if (c[0], c[1]) == want), -1)
            if idx < 0:
                idx = 0
            who.setCurrentIndex(idx)
            name.setText(seat.name)
            mon.setCurrentIndex(min(seat.screen, mon.count() - 1))
        self._building = False

    def _fill_extras(self):
        self._building = True
        for seat_i, (who, name, mon) in enumerate(self.extra_rows):
            keep = who.currentData()
            who.clear()
            who.addItem("nobody", "")
            for path, label in self.pads.labels():
                who.addItem(label, path)
            if seat_i < len(self._plan.extra) and keep is None:
                keep = self._plan.extra[seat_i].device
                name.setText(self._plan.extra[seat_i].name)
                mon.setCurrentIndex(min(self._plan.extra[seat_i].screen, mon.count() - 1))
            i = who.findData(keep) if keep else 0
            who.setCurrentIndex(max(0, i))
            if keep is None and mon.count() > seat_i + 1:
                mon.setCurrentIndex(seat_i + 1)
        self._building = False

    def _fill_found(self):
        keep = self.found.currentItem().data(Qt.ItemDataRole.UserRole) if self.found.currentItem() else None
        self.found.clear()
        for g in self.browser.games():
            parts = [g.get("title") or g.get("name") or "a game", "hosted by %s" % g.get("name", "?")]
            if "free" in g:
                parts.append("%s seat%s free" % (g["free"], "" if g["free"] == 1 else "s"))
            parts.append("%s:%d" % (g["address"], g["port"]))
            it = QListWidgetItem(" · ".join(str(p) for p in parts))
            it.setData(Qt.ItemDataRole.UserRole, "%s:%d" % (g["address"], g["port"]))
            self.found.addItem(it)
            if it.data(Qt.ItemDataRole.UserRole) == keep:
                self.found.setCurrentItem(it)
        if not self.browser.error:
            self.seek_note.setText("Listening…" if self.found.count() == 0 else "")

    def _found_picked(self, item, _prev=None):
        if item is not None:
            self.address.setText(item.data(Qt.ItemDataRole.UserRole))

    def _show_addresses(self):
        port = self.port.value()
        suffix = "" if port == self.rules.port else ":%d" % port
        lines = ["%s%s &nbsp;(%s)" % (a, suffix, what) for a, what in addresses()]
        self.addr.setText("<br>".join(lines) or "no network found")

    def _mode_changed(self):
        mode = self._mode()
        self._read_seats()
        self._plan.mode = mode
        if mode == "join":
            self.stack.setCurrentIndex(1)
        else:
            self.stack.setCurrentIndex(0)
            if mode == "local":
                for s in self._plan.seats:
                    if s.kind == "net":
                        s.kind = "ai" if self.rules.ai_ok else "net"
            self._fill_seats()
            self.host_box.setVisible(mode == "host")
            self._show_addresses()
        ok = self.buttons.button(QDialogButtonBox.StandardButton.Ok)
        ok.setText({"local": "Start", "host": "Host", "join": "Join"}[mode])
        self._changed()

    def _pads_changed(self):
        self.head.setText(self.head.text().rsplit(", ", 1)[0] + ", " + self._pad_count_text())
        self._read_seats()
        if self._mode() != "join":
            self._fill_seats()
        self._fill_extras()
        self._wire_pads()
        self._changed()

    def _wire_pads(self):
        for p in self.pads.pads:
            if not getattr(p, "_lobby_wired", False):
                p.pressed.connect(lambda name, rep, path=p.path: self._pad_pressed(path, name, rep))
                p._lobby_wired = True

    def _pad_pressed(self, path, name, repeat):
        if not repeat and self.isVisible():
            label = dict(self.pads.labels()).get(path, path)
            seat = next((self.rules.seat_names[s.index] for s in self._plan.seats
                         if s.kind == "here" and s.device == path), None)
            self.pad_seen.setText("%s pressed %s%s" % (label, name.upper(), " (it plays %s)" % seat if seat else ""))
        if name != "a" or repeat or not self.isVisible():
            return
        self._read_seats()
        if self._mode() == "join":
            if any(s.device == path for s in self._plan.extra):
                return
            for who, _name, _mon in self.extra_rows:
                if not who.currentData():
                    who.setCurrentIndex(max(0, who.findData(path)))
                    break
            self._changed()
            return
        if any(s.kind == "here" and s.device == path for s in self._plan.seats):
            return
        free = [s for s in self._plan.seats if s.kind == "ai"] or [s for s in self._plan.seats if s.kind == "net"]
        if not free:
            return
        seat = free[0]
        seat.kind, seat.device = "here", path
        used = {s.screen for s in self._plan.here() if s is not seat}
        if self.rules.layout == "own_screen":
            seat.screen = next((i for i in range(self.n_screens) if i not in used), 0)
        else:
            seat.screen = 0
        self._fill_seats()
        self._changed()

    def _read_seats(self):
        if self._building:
            return
        for seat, (who, name, mon) in zip(self._plan.seats, self.rows):
            data = who.currentData()
            if data:
                seat.kind, seat.device = data[0], data[1]
            seat.name = name.text().strip()
            seat.screen = max(0, mon.currentIndex())
        extras = []
        for who, name, mon in getattr(self, "extra_rows", []):
            dev = who.currentData()
            if dev:
                extras.append(seatlib.Seat(-1, "here", dev, max(0, mon.currentIndex()), name.text().strip()))
        self._plan.extra = extras
        if hasattr(self, "address"):
            self._plan.address = self.address.text().strip()
        if hasattr(self, "port"):
            self._plan.port = self.port.value()
        mode = self._mode() if hasattr(self, "mode_group") else self._plan.mode
        if mode == "join" and hasattr(self, "join_name"):
            self._plan.name = self.join_name.text().strip() or self._plan.name
            self._plan.password = self.join_password.text()
        elif hasattr(self, "host_password"):
            self._plan.password = self.host_password.text()

    def _changed(self, *_):
        if self._building:
            return
        self._read_seats()
        trouble = seatlib.problems(self._plan, self.rules, self.n_screens, [p.path for p in self.pads.pads])
        self.trouble.setText("\n".join(trouble))
        self.buttons.button(QDialogButtonBox.StandardButton.Ok).setEnabled(not trouble)

    def _accept(self):
        self._changed()
        if seatlib.problems(self._plan, self.rules, self.n_screens, [p.path for p in self.pads.pads]):
            return
        if self._plan.mode == "join":
            host, port = parse_address(self._plan.address, self.rules.port)
            if host is None:
                self.trouble.setText("That address is not one I can read: host, or host:port.")
                return
        seatlib.save(self._plan)
        self.accept()

    def plan(self):
        return self._plan

    def done(self, r):
        try:
            self.browser.stop()
        except Exception:
            pass
        super().done(r)

    @classmethod
    def ask(cls, rules, parent=None, name="", pads=None):
        dlg = cls(rules, parent, pads=pads, name=name)
        return dlg.plan() if dlg.exec() == QDialog.DialogCode.Accepted else None
