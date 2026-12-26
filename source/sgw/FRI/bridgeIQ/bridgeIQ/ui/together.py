# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import secrets
import shutil
import sys
import time
from pathlib import Path

from PyQt6.QtCore import Qt, QTimer

from backend.models import Seat, Suit
from sgwplay import discovery, local, screens
from sgwplay.lobby import Lobby
from sgwplay.padnav import PadDriver
from sgwplay.padscreens import Screen, ScreenPad
from sgwplay.pads import Pads
from sgwplay.youare import YouAre
from sgwplay.seats import KEYBOARD, Rules, plan_from_env

DEFAULT_PORT = 7777
RULES = Rules("bridgeiq", "bridgeIQ", ["North", "East", "South", "West"], DEFAULT_PORT, max_here=4,
              layout="own_screen")
SEAT_CHARS = "NESW"
STRAINS = [Suit.CLUBS, Suit.DIAMONDS, Suit.HEARTS, Suit.SPADES, Suit.NOTRUMP]
HERE = Path(__file__).resolve().parent.parent


class TogetherMixin:

    def together_init(self):
        self.sgw_pads = None
        self.sgw_drivers = []
        self.sgw_players = None
        self.sgw_waiting = set()
        self.sgw_bid = (1, 0)
        self.sgw_card = 0
        self.sgw_screens = None
        self.sgw_you = None
        self._sgw_card_due = False
        self._sgw_device = "keyboard"

    KEYBOARD_CONTROLS = [
        ("Click", "a bid in the bidding box, or a card"),
        ("Ctrl+N", "next board (dealt when everyone is ready)"),
        ("Ctrl+K", "every command"),
        ("Numpad 1-9", "zoom a panel (or F1-F9); 0 or F10: back"),
        ("Tab", "hold: who is playing"),
        ("Esc", "leave the table, settings"),
    ]
    PAD_CONTROLS = [
        ("dpad", "choose a bid or a card"),
        ("a", "bid / play the one chosen"),
        ("x", "Pass"),
        ("y", "Double"),
        ("back", "next board (dealt when everyone is ready)"),
        ("start", "every command"),
        ("lb / rb", "the other screens"),
        ("lb+rb", "hold: who is playing"),
    ]

    def you_are(self):
        if self.sgw_you is None:
            self.sgw_you = YouAre(self, "bridgeIQ", controls_key=None)
            self.sgw_you.set_controls(self.KEYBOARD_CONTROLS, self.PAD_CONTROLS)
            self.sgw_you.on_menu = self._sgw_game_menu
            nc = self.network_controller
            nc.connection_established.connect(self._sgw_you_seat)
            nc.seat_map_changed.connect(self._sgw_you_players)
            nc.game_starting.connect(self.sgw_you_card_once)
        self.sgw_you.set_enabled(True)
        self._sgw_card_due = True
        self._sgw_gen = getattr(self, "_sgw_gen", 0) + 1
        return self.sgw_you

    def _sgw_game_menu(self):
        from ui import numpad_zoom
        z = numpad_zoom._instance
        if z is not None and z.overlay_for(self) is not None:
            return False
        items = []
        if self.network_controller.is_active:
            items.append(("Leave the table", self._on_network_disconnect))
        items.append(("Settings...", self._on_preferences))
        self.sgw_you.show_menu(items)
        return True

    RETRY_SECONDS = 30
    RETRY_EVERY = 3

    def sgw_retry_host(self, reason):
        if getattr(self, "_sgw_retry", None) is not None:
            return True
        last = getattr(self.network_controller, "last_connect", None)
        if self.sgw_you is None or not self.sgw_you.enabled or not last:
            return False
        seat = getattr(self, "_sgw_my_seat", "") or last.get("requested_seat", "")
        host = getattr(self, "_sgw_host_name", "") or "the host"
        self._sgw_retry = {"until": time.monotonic() + self.RETRY_SECONDS, "host": host, "seat": seat,
                           "last": dict(last), "reason": reason}
        self.sgw_you.say("Lost %s's game. Trying again..." % host, seconds=self.RETRY_SECONDS + 2)
        self.status_label.setText("Lost %s's game. Trying again..." % host)
        self.network_controller.connection_established.connect(self._sgw_retry_ok)
        self._sgw_retry_timer = QTimer(self)
        self._sgw_retry_timer.timeout.connect(self._sgw_retry_step)
        self._sgw_retry_timer.start(int(self.RETRY_EVERY * 1000))
        return True

    def _sgw_retry_step(self):
        r = self._sgw_retry
        if r is None:
            return
        if time.monotonic() >= r["until"]:
            self._sgw_retry_end()
            self._host_lost_offline(r["reason"])
            self.sgw_you.label.hide()
            self.sgw_you.say("Could not reach %s's game." % r["host"], seconds=8)
            gen = self._sgw_gen
            QTimer.singleShot(8000, lambda: self.sgw_you.set_enabled(False)
                              if self._sgw_retry is None and self._sgw_gen == gen else None)
            return
        L = r["last"]
        self.network_controller.connect_to_server(L["host"], L["port"], L["name"], requested_seat=r["seat"],
                                                  role=L["role"], password=L["password"])

    def _sgw_retry_ok(self, mode, *_):
        r = self._sgw_retry
        if r is None or mode != "client":
            return
        self._sgw_retry_end()
        self.sgw_you.say("Back in %s's game." % r["host"], seconds=5)
        self.status_label.setText("Back in %s's game." % r["host"])

    def _sgw_retry_end(self):
        self._sgw_retry = None
        t = getattr(self, "_sgw_retry_timer", None)
        if t is not None:
            t.stop()
        try:
            self.network_controller.connection_established.disconnect(self._sgw_retry_ok)
        except TypeError:
            pass

    def _sgw_you_seat(self, _mode, my_seat, _partner, _role):
        if self.sgw_you is None or not my_seat:
            return
        self._sgw_my_seat = my_seat
        self._sgw_you_label()
        if self._sgw_device != "keyboard" and self.sgw_you._pad is None:
            pad = self.pads().by_path(self._sgw_device)
            if pad is not None:
                self.sgw_you.attach_pad(pad)

    def _sgw_you_label(self):
        c = getattr(self, "_sgw_my_seat", "")
        if c not in SEAT_CHARS:
            return
        i = SEAT_CHARS.index(c)
        name = (getattr(self, "_sgw_seat_names", {}) or {}).get(c) or ""
        self.sgw_you.set_you(name, RULES.seat_names[i], colour_index=i, device=self._sgw_device)

    def _sgw_you_players(self, seats):
        if self.sgw_you is None:
            return
        before = getattr(self, "_sgw_seat_names", None) or {}
        self._sgw_seat_names = dict(seats)
        hc = self.network_controller.host_seat_char() if not self.network_controller.is_server else ""
        if hc and seats.get(hc):
            self._sgw_host_name = seats[hc]
        for name, c, computer in YouAre.who_left(before, seats):
            seat = RULES.seat_names[SEAT_CHARS.index(c)] if c in SEAT_CHARS else c
            text = "%s left; %s plays %s" % (name, "the computer" if computer else seats.get(c), seat)
            self.sgw_you.say(text)
            if hasattr(self, "status_label"):
                self.status_label.setText(text)
        rows = []
        for i, c in enumerate(SEAT_CHARS):
            if c not in seats:
                continue
            who = seats.get(c)
            if who == "(computer)":
                rows.append((RULES.seat_names[i], "", "the computer"))
            else:
                rows.append((RULES.seat_names[i], who or "", "playing" if who else "open"))
        self.sgw_you.set_players(rows)
        self._sgw_you_label()

    def sgw_you_card_once(self):
        if self.sgw_you is not None and self._sgw_card_due and self.sgw_you.enabled:
            self._sgw_card_due = False
            self.sgw_you.show_card()

    def pads(self):
        if self.sgw_pads is None:
            self.sgw_pads = Pads(self)
        return self.sgw_pads

    def open_lobby(self, mode=None):
        name = (os.environ.get("SGW_NAME") or os.environ.get("USER") or "Player")[:12]
        dlg = Lobby(RULES, self, pads=self.pads(), name=name)
        if mode in dlg.mode_buttons:
            dlg.mode_buttons[mode].setChecked(True)
        if dlg.exec():
            self.apply_plan(dlg.plan())

    def _together_reset(self):
        for d in self.sgw_drivers:
            d.detach()
            d.deleteLater()
        self.sgw_drivers = []
        self.sgw_waiting = set()
        if self.sgw_screens is not None:
            self.sgw_screens.key.hide()
            self.sgw_screens.frame.hide()
        if self.network_controller.is_active:
            self._on_network_disconnect()
        if self.sgw_players is not None:
            self.sgw_players.stop_all()
        if self.sgw_you is not None:
            self.sgw_you.set_enabled(False)

    def _local_players(self):
        if self.sgw_players is None:
            from network.network_controller import APP_VERSION
            self.sgw_players = local.LocalPlayers([sys.executable, str(HERE / "main.py")], RULES.game, self,
                                                  cwd=str(HERE), config_copy=["bridgeIQ"],
                                                  env={"SGW_BUILD": APP_VERSION})
        return self.sgw_players

    def apply_plan(self, plan):
        self._together_reset()
        self.sgw_wire_votes()
        main_seat = plan.main_seat()
        self._sgw_device = main_seat.device if main_seat is not None and main_seat.device else "keyboard"
        if plan.mode == "join":
            self.you_are()
            host, port = discovery.parse_address(plan.address, RULES.port)
            from .dialogs.connect_server_dialog import ConnectServerDialog
            self._connect_dialog = ConnectServerDialog(self)
            self._connect_dialog.connect_requested.connect(self._do_connect_to_server)
            self._connect_dialog.seat_clicked.connect(self._on_lobby_seat_clicked)
            self._connect_dialog.host_edit.setText(host)
            self._connect_dialog.port_spin.setValue(port)
            self._connect_dialog.name_edit.setText(plan.name or "Guest")
            self._connect_dialog.password_edit.setText(plan.password)
            self._connect_dialog.show()
            self._connect_dialog._on_connect_clicked()
            for extra in plan.extra:
                extra.name = extra.name or "Pad player"
                extra.index = -1
                self._local_players().start(extra, host, port, plan.password)
            return
        here = plan.here()
        main = plan.main_seat()
        children = plan.child_seats()
        self._attach_pad(main)
        if plan.mode == "local" and not children:
            if self.sgw_you is not None:
                self.sgw_you.set_enabled(False)
            return
        self.you_are()
        local_only = plan.mode == "local"
        password = secrets.token_hex(8) if local_only else plan.password
        name = (main.name or plan.name or "Host")[:12]
        port = 0 if local_only else (plan.port or RULES.port)
        closed = [Seat.from_char(SEAT_CHARS[s.index]) for s in plan.seats if s.kind == "ai"]
        ok = self.network_controller.start_server(port, name, Seat.from_char(SEAT_CHARS[main.index]), password,
                                                  address="127.0.0.1" if local_only else None,
                                                  closed_seats=closed, announce=not local_only)
        if not ok:
            self.status_label.setText("Could not open the table: TCP port %s is busy." % (plan.port or RULES.port))
            return
        port = self.network_controller.server_port()
        for s in children:
            s.name = s.name or "Pad player"
            self._local_players().start(s, "127.0.0.1", port, password)
        if local_only:
            self.sgw_waiting = {SEAT_CHARS[s.index] for s in children}
            self.status_label.setText("Opening %d more player%s on their monitors..." % (
                len(children), "" if len(children) == 1 else "s"))
            self.network_controller.seat_map_changed.connect(self._sgw_seat_map)
        else:
            self._open_host_lobby({"name": name, "seat": Seat.from_char(SEAT_CHARS[main.index]), "port": port})
        del here

    def sgw_wire_votes(self):
        if getattr(self, "_sgw_votes_wired", False):
            return
        self._sgw_votes_wired = True
        self.network_controller.next_board_voted.connect(self._sgw_vote_from)
        self.network_controller.next_board_votes.connect(self._sgw_votes_received)
        self.network_controller.seat_map_changed.connect(lambda _m: self._sgw_check_votes())

    def sgw_vote_instead(self):
        nc = self.network_controller
        if not nc.is_active or getattr(self, "_sgw_consensus_deal", False):
            return False
        self.sgw_wire_votes()
        self._sgw_i_voted = True
        if nc.is_server:
            self._sgw_board_votes().add(nc.my_seat.to_char())
            self._sgw_check_votes()
        else:
            nc.send_next_board_vote()
            self.status_label.setText("You are ready for the next board: waiting for the others.")
        return True

    def _sgw_board_votes(self):
        if not hasattr(self, "_sgw_votes_set"):
            self._sgw_votes_set = set()
        return self._sgw_votes_set

    def _sgw_vote_from(self, seat_char):
        if seat_char:
            self._sgw_board_votes().add(seat_char.upper())
            self._sgw_check_votes()

    def _sgw_check_votes(self):
        nc = self.network_controller
        if not nc.is_active or not nc.is_server:
            return
        humans = nc.human_seats()
        votes = self._sgw_board_votes()
        votes &= set(humans)
        if not votes:
            return
        order = [c for c in SEAT_CHARS if c in humans]
        ready = [humans[c] for c in order if c in votes]
        waiting = [humans[c] for c in order if c not in votes]
        if waiting:
            nc.broadcast_next_board_votes(ready, waiting)
            self.status_label.setText("Ready for the next board: %s. Waiting for: %s"
                                      % (", ".join(ready), ", ".join(waiting)))
            return
        if self.sgw_closed_room_running():
            nc.broadcast_next_board_votes(ready, ["the closed room"])
            self.status_label.setText("Everyone is ready: the next board comes once the closed room is played.")
            return
        votes.clear()
        self._sgw_i_voted = False
        nc.broadcast_next_board_votes([], [])
        self._sgw_consensus_deal = True
        try:
            flow = getattr(self, "flow", None)
            if flow is not None:
                flow.next_board()
            else:
                self._on_next_deal()
        finally:
            self._sgw_consensus_deal = False

    def _sgw_votes_received(self, ready, waiting):
        if not ready and not waiting:
            self._sgw_i_voted = False
            return
        self.status_label.setText("Ready for the next board: %s. Waiting for: %s" % (", ".join(ready), ", ".join(waiting)))

    def sgw_board_finished(self):
        try:
            old = getattr(self, "_scores_dialog", None)
            if old is not None and old.isVisible():
                old.close()
            self._on_show_scores()
        except Exception as e:
            print("[sgw] score table:", e, flush=True)
        nc = self.network_controller
        if nc.is_active and nc.is_server:
            self.sgw_closed_room_start()

    def sgw_closed_room_running(self):
        w = getattr(self, "_sgw_closed_worker", None)
        return w is not None and w.isRunning()

    def sgw_closed_room_start(self):
        import copy
        from backend.match_controller import ClosedRoomWorker
        from backend.models import Hand
        board = self.controller.board
        hands = getattr(self, "original_hands", None)
        if board is None or not hands or self.sgw_closed_room_running():
            return
        deal = copy.deepcopy(board)
        deal.hands = {seat: Hand(cards=list(h.cards)) for seat, h in hands.items()}
        for attr, empty in (("auction", []), ("tricks", []), ("contract", None), ("current_trick", None)):
            if hasattr(deal, attr):
                setattr(deal, attr, empty)
        for attr in ("declarer_tricks", "defense_tricks"):
            if hasattr(deal, attr):
                setattr(deal, attr, 0)
        ns, ew = self._current_pair_systems()
        worker = ClosedRoomWorker(self.engine, deal, ns, ew, self)
        self._sgw_closed_worker = worker
        worker.finished.connect(self._sgw_closed_room_done)
        worker.error.connect(lambda msg: print("[sgw] closed room:", msg, flush=True))
        worker.start()
        self.status_label.setText("Playing the closed room (biq at all four seats) for Compare...")

    def _sgw_closed_room_done(self, run):
        try:
            self._attach_closed_room_run(run, replace_ai_run=True)
            if self.network_controller.is_active and self.network_controller.is_server:
                self.network_controller.broadcast_closed_room_ingested(run)
            self.status_label.setText("The closed room is played: Compare shows both rooms.")
            if getattr(self, "flow", None) is not None:
                self.flow.refresh()
            old = getattr(self, "_scores_dialog", None)
            if old is not None and old.isVisible():
                old.close()
                self._on_show_scores()
        except Exception as e:
            print("[sgw] closed room attach:", e, flush=True)
        if self._sgw_board_votes():
            self._sgw_check_votes()

    def _sgw_seat_map(self, seats):
        if not self.sgw_waiting:
            return
        if all(seats.get(c) for c in self.sgw_waiting):
            self.sgw_waiting = set()
            try:
                self.network_controller.seat_map_changed.disconnect(self._sgw_seat_map)
            except TypeError:
                pass
            self.network_controller.start_game()
            QTimer.singleShot(200, self._start_network_game)

    def _attach_pad(self, seat):
        if seat is None or not seat.device or seat.device == KEYBOARD:
            return
        pad = self.pads().by_path(seat.device)
        if pad is not None:
            self.sgw_drivers.append(PadDriver(pad, self, handler=self.pad_handler))
            self.screen_pad().key.show()

    def screen_pad(self):
        if self.sgw_screens is None:
            from ui import numpad_zoom as nz
            flow = getattr(self, "flow", None)

            def on(name):
                return lambda: flow is not None and flow.view == name

            def show(name):
                return lambda: flow.show_view(name) if flow is not None else None
            self.sgw_screens = ScreenPad(self, [
                Screen("Table", on("table"), show("table")),
                Screen("Analysis", on("analysis"), show("analysis"), board=True),
                Screen("Compare", on("compare"), show("compare")),
            ], nz, self._pad_commands, swallow=("a", "x", "y", "back"))
            self.sgw_screens.mark = self._pad_mark
        return self.sgw_screens

    def _pad_mark(self):
        c = getattr(self, "controller", None)
        if c is not None and getattr(c, "current_phase", None) == "play":
            return None
        box = getattr(self, "bidding_box", None)
        if box is not None and box.isEnabled() and box.isVisible():
            return self._bid_button(box, *self.sgw_bid)
        return None

    def pad_handler(self, name, repeat):
        sp = self.screen_pad()
        if sp.pointing():
            return sp.handle(name, repeat)
        if sp.current() == 0 and name not in ("lb", "rb", "start") and self._pad_press(name, repeat):
            sp.key.pressed(name)
            sp.refresh()
            return True
        return sp.handle(name, repeat)

    def _pad_commands(self, screen):
        flow = getattr(self, "flow", None)
        out = []
        if screen == 0:
            c = getattr(self, "controller", None)
            phase = getattr(c, "current_phase", None) if c is not None else None
            box = getattr(self, "bidding_box", None)
            nxt = getattr(self, "next_card_btn", None)
            if phase == "waiting_next" and nxt is not None and nxt.isEnabled():
                out.append(("a", "Next card (clear the trick)", nxt.click))
            if phase == "play":
                seat, cards = self._playable(c)
                if cards:
                    out += [("dpad", "left / right: choose a card (lit), up / down: the buttons", None),
                            ("a", "play it", None)]
                else:
                    out.append(("", "(waiting for your turn)", None))
            elif box is not None and box.isEnabled() and box.isVisible():
                b = self._bid_button(box, *self.sgw_bid)
                what = b.text().replace("&", "") if b is not None else "the bid"
                out += [("dpad", "choose a bid (past the edge: the buttons)", None), ("a", "bid %s" % what, None),
                        ("x", "Pass", None),
                        ("y", "Double", None)]
        if flow is not None and flow.steps["next"].isEnabled():
            label = "Next board" if not self.network_controller.is_active else (
                "ready (voted)" if getattr(self, "_sgw_i_voted", False) else "Next board (when everyone is ready)")
            out.append(("back", label, flow.next_board))
        return out

    def _pad_press(self, name, repeat):
        c = getattr(self, "controller", None)
        phase = getattr(c, "current_phase", None) if c is not None else None
        if phase == "play":
            return self._pad_play(c, name, repeat)
        if phase == "waiting_next":
            return False
        box = getattr(self, "bidding_box", None)
        if box is not None and box.isEnabled() and box.isVisible():
            return self._pad_bid(box, name, repeat)
        return False

    def _bid_button(self, box, level, col):
        if level == 0:
            return [box.pass_btn, box.double_btn, box.redouble_btn][min(col, 2)]
        for b in box.bid_buttons:
            if b.bid.level == level and b.bid.suit == STRAINS[col]:
                return b
        return None

    def _pad_bid(self, box, name, repeat):
        level, col = self.sgw_bid
        if name in ("up", "down", "left", "right"):
            last = 2 if level == 0 else 4
            if (name == "up" and level == 0) or (name == "down" and level == 7) or \
                    (name == "left" and col == 0) or (name == "right" and col == last):
                return False
            if name == "up":
                level = max(0, level - 1)
            elif name == "down":
                level = min(7, level + 1)
            elif name == "left":
                col = max(0, col - 1)
            else:
                col = min(2 if level == 0 else 4, col + 1)
            col = min(col, 2) if level == 0 else col
            self.sgw_bid = (level, col)
            b = self._bid_button(box, level, col)
            if b is not None:
                b.setFocus(Qt.FocusReason.TabFocusReason)
            return True
        if repeat:
            return name in ("a", "x", "y")
        if name == "a":
            b = self._bid_button(box, level, col)
            if b is not None and b.isEnabled():
                b.animateClick()
            return True
        if name == "x":
            if box.pass_btn.isEnabled():
                box.pass_btn.animateClick()
            return True
        if name == "y":
            for b in (box.redouble_btn, box.double_btn):
                if b.isEnabled():
                    b.animateClick()
                    break
            return True
        return False

    def _playable(self, c):
        seat = c.current_seat
        if seat is None or not c.is_human_turn():
            return seat, []
        hw = getattr(self.table_view, "hand_widgets", {}).get(seat)
        if hw is None:
            return seat, []
        return seat, [cw for cw in hw.card_widgets if getattr(cw, "selectable", False) and cw.card is not None]

    def _pad_play(self, c, name, repeat):
        seat, cards = self._playable(c)
        if not cards:
            return False
        if name in ("up", "down"):
            return False
        if name in ("left", "right"):
            step = -1 if name == "left" else 1
            self.sgw_card = (self.sgw_card + step) % len(cards)
            for i, cw in enumerate(cards):
                cw.set_highlighted(i == self.sgw_card)
            return True
        if name == "a" and not repeat:
            cw = cards[min(self.sgw_card, len(cards) - 1)]
            cw.set_highlighted(False)
            self.sgw_card = 0
            self._on_card_played(seat, cw.card)
            return True
        return False


def isolate_child():
    role = local.child_role(DEFAULT_PORT)
    if role is None:
        return None
    from backend.config import ConfigManager
    base = Path(os.path.expanduser("~/.cache/sgw/copies")) / ("bridgeiq_seat%d" % role.seat)
    cfg = base / "CONFIG"
    shutil.rmtree(cfg, ignore_errors=True)
    shutil.copytree(ConfigManager.CONFIG_DIR, cfg)
    for p in cfg.glob("SAVED-MATCH*"):
        p.unlink()
    ConfigManager.CONFIG_DIR = cfg
    from backend import config_io
    config_io.DEFAULT_CONFIG_DIR = cfg
    config_io.DEFAULT_PREFS_FILE = cfg / "B-PREFER.CFG"
    config_io.DEFAULT_PREFS_JSON = cfg / "preferences.json"
    logs = base / "LOG"
    logs.mkdir(parents=True, exist_ok=True)
    from ui import game_logger
    orig = game_logger.GameLogger.__init__

    def init(self, log_dir=None, *a, **k):
        orig(self, str(logs), *a, **k)
    game_logger.GameLogger.__init__ = init
    return role


def start_child(window, role):
    screens.place(window, role.screen)
    nc = window.network_controller
    window.sgw_wire_votes()
    window._sgw_device = role.pad or "keyboard"
    window.you_are()
    want = SEAT_CHARS[role.seat] if 0 <= role.seat < 4 else ""
    state = {"asked": bool(want)}

    def seat_map(seats):
        if state["asked"]:
            return
        free = [c for c in SEAT_CHARS if c in seats and not seats[c]]
        if free:
            state["asked"] = True
            nc.request_seat(free[0])
    nc.seat_map_changed.connect(seat_map)
    from PyQt6.QtWidgets import QApplication
    nc.connection_lost.connect(lambda _why: QTimer.singleShot(1500, QApplication.instance().quit))
    shot = os.environ.get("SGW_SHOT")
    if shot:
        QTimer.singleShot(int(float(os.environ.get("SGW_SHOT_DELAY", "20")) * 1000),
                          lambda: window.grab().save(shot))
    nc.connect_to_server(role.host, role.port, role.name or "Pad player", requested_seat=want, password=role.password)
    if role.pad:
        pad = window.pads().by_path(role.pad)
        if pad is not None:
            window.sgw_drivers.append(PadDriver(pad, window, handler=window.pad_handler))
            window.screen_pad().key.show()


def plan_on_start(window):
    plan = plan_from_env()
    if plan is not None:
        QTimer.singleShot(1500, lambda: window.apply_plan(plan))
    elif os.environ.get("SGW_LOBBY"):
        QTimer.singleShot(1500, window.open_lobby)
