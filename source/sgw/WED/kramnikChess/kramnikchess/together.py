# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import secrets

from PyQt6.QtCore import QTimer

from sgwplay import discovery, local, screens
from sgwplay.lobby import Lobby
from sgwplay.padnav import PadDriver
from sgwplay.padscreens import Screen, ScreenPad
from sgwplay.pads import Pads
from sgwplay.seats import KEYBOARD, Rules, plan_from_env

from .net import DEFAULT_PORT

RULES = Rules("kramnikchess", "Kramnik chess", ["White", "Black"], DEFAULT_PORT, max_here=2, layout="shared")
COLOURS = ["w", "b"]
STEP = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}


class LanAnnouncer:

    def __init__(self):
        self.proc = None

    def start(self, port, title, name="", max_players=2, version=""):
        self.stop()
        self.proc = discovery.Beacon(RULES.game, name, port,
                                     info=lambda: {"title": title, "seats": max_players, "free": 1, "joined": 1,
                                                   "version": version})

    def stop(self):
        if self.proc is not None:
            self.proc.stop()
            self.proc.deleteLater()
            self.proc = None


class TogetherMixin:

    def _together_init(self):
        self.sgw_pads = None
        self.sgw_drivers = []
        self.sgw_cursor = {}
        self.sgw_mouse_colour = None
        self.sgw_players = None
        self.sgw_local_net = False

    def pads(self):
        if self.sgw_pads is None:
            self.sgw_pads = Pads(self)
        return self.sgw_pads

    def open_lobby(self, mode=None):
        dlg = Lobby(RULES, self, pads=self.pads(), name=self.my_name)
        if mode in dlg.mode_buttons:
            dlg.mode_buttons[mode].setChecked(True)
        if not dlg.exec():
            return None
        plan = dlg.plan()
        self.apply_plan(plan)
        return plan

    def _together_reset(self):
        for d, _c in self.sgw_drivers:
            d.detach()
            d.deleteLater()
        self.sgw_drivers = []
        self.sgw_cursor = {}
        self.sgw_mouse_colour = None
        if getattr(self, "sgw_screens", None) is not None:
            self.sgw_screens.key.hide()
        if self.sgw_players is not None:
            self.sgw_players.stop_all()
        self.sgw_local_net = False
        if self.link is not None:
            self.leave_network()

    def apply_plan(self, plan):
        self._together_reset()
        name = lambda s: (s.name or self.my_name) if s.device == KEYBOARD else (s.name or "Pad player")
        if plan.mode == "join":
            host, port = discovery.parse_address(plan.address, RULES.port)
            self.start_joining(plan.name or self.my_name, host, port, plan.password)
            return
        here = plan.here()
        if plan.mode == "host":
            seat = here[0]
            if not self.start_hosting(name(seat), plan.port or RULES.port, COLOURS[seat.index], plan.password):
                return
            self._attach_pads([seat], net=True)
            return
        children = plan.child_seats()
        if children:
            main, other = plan.main_seat(), children[0]
            token = secrets.token_hex(8)
            self.sgw_local_net = True
            if not self.start_hosting(name(main), 0, COLOURS[main.index], token, address="127.0.0.1"):
                return
            self._attach_pads([main], net=True)
            if self.sgw_players is None:
                self.sgw_players = local.LocalPlayers(local.python_command(module="kramnikchess"), RULES.game, self,
                                                      config_copy=["sim-museum"])
            other.name = name(other)
            self.sgw_players.start(other, "127.0.0.1", self.link.port, token)
            self.note = "The second player's board opens on monitor %d." % (other.screen + 1)
            self.render()
            return
        if len(here) == 2:
            self.mode.setCurrentIndex(max(0, self.mode.findData("human")))
            kb = [s for s in here if s.device == KEYBOARD]
            self.sgw_mouse_colour = COLOURS[kb[0].index] if kb else None
        else:
            self.mode.setCurrentIndex(max(0, self.mode.findData("ai")))
            self.side.setCurrentIndex(max(0, self.side.findData(COLOURS[here[0].index])))
        self._attach_pads(here)
        self.new_game()

    def _attach_pads(self, seats, net=False):
        pads = self.pads()
        for s in seats:
            if s.device == KEYBOARD:
                continue
            pad = pads.by_path(s.device)
            if pad is None:
                continue
            colour = "net" if net else COLOURS[s.index]
            d = PadDriver(pad, self, handler=lambda n, r, c=colour: self.pad_key_press(c, n, r))
            self.sgw_drivers.append((d, colour))
            self.pad_key()
        self.render()

    def pad_key(self):
        sp = getattr(self, "sgw_screens", None)
        if sp is None:
            sp = self.sgw_screens = ScreenPad(self, [Screen("Board", lambda: True, lambda: None)], None,
                                              lambda _i: [("dpad", "move the frame", None),
                                                          ("a", "pick up / put down", None),
                                                          ("b", "let go of the piece", None)], start_label=None)
        sp.key.show()
        return sp

    def pad_key_press(self, colour, name, repeat):
        sp = self.pad_key()
        sp.key.pressed(name)
        return self._pad_press(colour, name, repeat)

    def _pad_colour(self, colour):
        return self.game.human if colour == "net" else colour

    def _pad_press(self, colour, name, repeat):
        c = self._pad_colour(colour)
        bw = self.boardw
        if name in STEP:
            i = self.sgw_cursor.get(c)
            if i is None:
                i = self._pad_home(c)
            dc, dr = bw._rc(i)
            sx, sy = STEP[name]
            dc, dr = max(0, min(7, dc + sx)), max(0, min(7, dr + sy))
            self.sgw_cursor[c] = bw._sq(dc, dr)
            self.render()
            return True
        if name == "a" and not repeat:
            if self.game.turn != c:
                return True
            i = self.sgw_cursor.get(c)
            if i is None:
                self.sgw_cursor[c] = self._pad_home(c)
                self.render()
                return True
            self.on_square(i, by=c)
            return True
        if name == "b":
            bw.selected, bw.targets = None, []
            self.render()
            return True
        return False

    def _pad_home(self, colour):
        for i, p in enumerate(self.game.board):
            if p and p[0] == colour and p[1] == "k":
                return i
        return 4 if colour == "w" else 60

    def _pad_show(self):
        bw = self.boardw
        colours = [self._pad_colour(c) for _d, c in self.sgw_drivers]
        if not colours:
            bw.pad_cursor = None
            return
        turn = self.game.turn
        c = turn if turn in colours else colours[0]
        if c not in self.sgw_cursor:
            self.sgw_cursor[c] = self._pad_home(c)
        bw.pad_cursor = self.sgw_cursor[c]
        bw.pad_cursor_live = c == turn and not self.game.over

    def mouse_may_move(self, by):
        return by is not None or self.sgw_mouse_colour is None or self.game.turn == self.sgw_mouse_colour


def start_child(window):
    role = local.child_role(DEFAULT_PORT)
    if role is None:
        return False
    screens.place(window, role.screen)
    window.start_joining(role.name or "Pad player", role.host, role.port, role.password)
    if role.pad:
        pads = window.pads()
        pad = pads.by_path(role.pad)
        if pad is not None:
            d = PadDriver(pad, window, handler=lambda n, r: window.pad_key_press("net", n, r))
            window.sgw_drivers.append((d, "net"))
            window.pad_key()
    local.watch_host(window.link.closed)
    return True


def lobby_on_start(window):
    plan = plan_from_env()
    if plan is not None:
        QTimer.singleShot(0, lambda: window.apply_plan(plan))
    elif os.environ.get("SGW_LOBBY"):
        QTimer.singleShot(0, window.open_lobby)
