#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import random
import types
from dataclasses import asdict
from types import SimpleNamespace as NS

from dumplib import *
os.environ["QT_QPA_PLATFORM"] = "offscreen"
import secrets
from PyQt6.QtWidgets import QApplication
APP = QApplication.instance() or QApplication([])
from kramnikchess import together as T, kansas as K
from kramnikchess.boardview import BoardMarks
from sgwplay import seats as S, beacon as B, local as L

secrets.token_hex = lambda n: "tok%d" % n
rnd = random.Random(20261205)
recs = corpus()
fens = [r["fen"] for r in recs if r["t"] == "pos"]
rows = []
CUR = [None]


class Drv:
    def __init__(self, path, win):
        self.path, self.win = path, win

    def detach(self): self.win.rec("detach", self.path)
    def deleteLater(self): pass


def make_driver(pad, window, handler=None):
    colour = handler.__defaults__[0] if getattr(handler, "__defaults__", None) else "net"
    window.rec("driver", pad.path, colour)
    return Drv(pad.path, window)


T.PadDriver = make_driver


class Board:
    def __init__(self, win, orient):
        object.__setattr__(self, "win", win)
        object.__setattr__(self, "orient", orient)
        object.__setattr__(self, "selected", 3)
        object.__setattr__(self, "targets", [1, 2])
        self._rc = lambda i: BoardMarks._rc(self, i)
        self._sq = lambda dc, dr: BoardMarks._sq(self, dc, dr)

    def __setattr__(self, k, v):
        object.__setattr__(self, k, v)
        if k == "selected":
            self.win.rec("clear")
        elif k in ("pad_cursor", "pad_cursor_live"):
            self.win.rec(k, v)


class Win:
    def __init__(self, avail=(), host_ok=True, board=None, turn="w", human="w", orient="w", over=False):
        object.__setattr__(self, "calls", [])
        self.my_name, self.avail, self.host_ok = "Me", set(avail), host_ok
        self.link = None
        b = board or K.from_fen(K.START)[0]
        self.game = NS(turn=turn, board=b, human=human, over=over)
        self.boardw = Board(self, orient)
        T.TogetherMixin._together_init(self)
        self.sgw_players = NS(stop_all=lambda: self.rec("stop_all"),
                              start=lambda seat, host, port, token: self.rec("start_player", asdict(seat), host, port, token))
        self.mode = NS(findData=lambda d: {"human": 1, "ai": 0}[d], setCurrentIndex=lambda i: self.rec("mode", i))
        self.side = NS(findData=lambda d: {"w": 0, "b": 1}[d], setCurrentIndex=lambda i: self.rec("side", i))
        for n in ("_together_reset", "apply_plan", "_attach_pads", "pad_key_press", "_pad_colour", "_pad_press", "_pad_home",
                  "_pad_show", "mouse_may_move"):
            object.__setattr__(self, n, types.MethodType(getattr(T.TogetherMixin, n), self))

    def rec(self, *a):
        self.calls.append(list(a))

    def __setattr__(self, k, v):
        object.__setattr__(self, k, v)
        if k == "note":
            self.rec("note", v)

    def pads(self): return NS(by_path=lambda p: NS(path=p) if p in self.avail else None)
    def pad_key(self):
        self.rec("pad_key")
        if getattr(self, "sgw_screens", None) is None:
            object.__setattr__(self, "sgw_screens", NS(key=NS(hide=lambda: self.rec("hide_key"), pressed=lambda n: self.rec("key_pressed", n))))
        return self.sgw_screens
    def start_joining(self, name, host, port, password): self.rec("join", name, host, port, password)
    def start_hosting(self, name, port, colour, password, address=None):
        self.rec("host", name, port, colour, password, address)
        if self.host_ok:
            self.link = NS(port=40000 + len(self.calls), closed=None)
        return self.host_ok
    def leave_network(self):
        self.rec("leave_network")
        self.link = None
    def render(self): self.rec("render")
    def new_game(self): self.rec("new_game")
    def on_square(self, i, by=None): self.rec("on_square", i, by)
    def state(self):
        return dict(local_net=self.sgw_local_net, mouse=self.sgw_mouse_colour, cursor=[[k, v] for k, v in self.sgw_cursor.items()],
                    drivers=[[d.path, c] for d, c in self.sgw_drivers])


T.secrets = secrets

PADS = ["/dev/input/js0", "/dev/input/js1", "/dev/input/js2"]
skipped = 0
for k in range(260):
    mode = rnd.choice(("local", "local", "host", "join"))
    seats_ = []
    for i in range(2):
        kind = rnd.choice(("ai", "here", "here", "net"))
        dev = rnd.choice(["keyboard"] + PADS) if kind == "here" else ""
        seats_.append(S.Seat(i, kind, dev, rnd.choice((0, 0, 1)), rnd.choice(("", "", "Ann"))))
    plan = S.Plan(T.RULES.game, mode, seats_, address=rnd.choice(("", "h", "h:99", "h:x", "[::1]:5")), port=rnd.choice((0, 47900)),
                  password=rnd.choice(("", "pw")), name=rnd.choice(("", "Bob")))
    avail = [p for p in PADS if rnd.random() < 0.6]
    prior = k % 2 == 1
    w = Win(avail=avail, host_ok=rnd.random() > 0.2)
    CUR[0] = w
    if prior:
        w.sgw_drivers = [(Drv("/dev/input/js7", w), "w")]
        w.sgw_cursor = {"w": 5}
        w.sgw_mouse_colour = "w"
        w.sgw_local_net = True
        w.link = NS(port=1, closed=None)
        w.pad_key()
        w.calls.clear()
    try:
        w.apply_plan(plan)
    except Exception as e:
        skipped += 1
        continue
    rows.append(dict(t="apply", plan=plan.to_json(), avail=avail, host_ok=w.host_ok, prior=prior, calls=w.calls, state=w.state(),
                     note=getattr(w, "note", None)))
print("skipped apply_plan scenarios (Python raised):", skipped)

for k in range(150):
    fen = rnd.choice(fens)
    b = K.from_fen(fen)[0]
    orient = rnd.choice(("w", "b"))
    human = rnd.choice(("w", "b"))
    drivers = rnd.choice([[("/dev/input/js0", "w")], [("/dev/input/js0", "w"), ("/dev/input/js1", "b")], [("/dev/input/js0", "net")],
                          [("/dev/input/js1", "b")], []])
    over = rnd.random() < 0.15
    w = Win(board=b, turn="w", human=human, orient=orient, over=over)
    w.sgw_drivers = [(Drv(p, w), c) for p, c in drivers]
    acts = []
    for _ in range(rnd.randint(4, 40)):
        r = rnd.random()
        if r < 0.15:
            t = rnd.choice(("w", "b"))
            w.game.turn = t
            acts.append(["turn", t])
        elif r < 0.25:
            acts.append(["show"])
            w._pad_show()
        elif r < 0.3:
            by = rnd.choice((None, "w", "b"))
            acts.append(["mouse", by, w.mouse_may_move(by)])
        else:
            colour = rnd.choice(["w", "b", "net"])
            name = rnd.choice(("up", "down", "left", "right", "a", "a", "b", "x", "start"))
            rep = rnd.random() < 0.2
            res = w.pad_key_press(colour, name, rep)
            acts.append(["press", colour, name, rep, res])
            w.boardw.selected, w.boardw.targets = 3, [1]
    if rnd.random() < 0.5:
        w.sgw_mouse_colour = None
    rows.append(dict(t="pad", fen=fen, orient=orient, human=human, drivers=drivers, over=over, acts=acts, calls=w.calls,
                     state=w.state()))

for fen in fens[:60]:
    b = K.from_fen(fen)[0]
    w = Win(board=b)
    homes = [w._pad_home("w"), w._pad_home("b")]
    mm = []
    for mouse in (None, "w", "b"):
        w.sgw_mouse_colour = mouse
        for turn in ("w", "b"):
            w.game.turn = turn
            for by in (None, "w"):
                mm.append([mouse, turn, by, w.mouse_may_move(by)])
    rows.append(dict(t="home", fen=fen, homes=homes, mm=mm))
nok = Win(board=[None] * 64)
rows.append(dict(t="home_empty", homes=[nok._pad_home("w"), nok._pad_home("b")]))

for k in range(60):
    env = {}
    if rnd.random() < 0.85:
        env["SGW_CHILD"] = "1"
    if rnd.random() < 0.8:
        env["SGW_JOIN"] = rnd.choice(("127.0.0.1:7778", "h:5", "h", "h:x", "  "))
    if rnd.random() < 0.7:
        env["SGW_PAD"] = rnd.choice(PADS + [""])
    for key in ("SGW_SCREEN", "SGW_NAME", "SGW_PASSWORD"):
        if rnd.random() < 0.6:
            env[key] = rnd.choice(("1", "x", "Ann", "pw", ""))
    avail = [p for p in PADS if rnd.random() < 0.6]
    for kk in [x for x in os.environ if x.startswith("SGW_")]:
        del os.environ[kk]
    os.environ.update(env)
    w = Win(avail=avail)
    w.link = NS(port=7778, closed=None)
    T.screens = NS(place=lambda win, screen: win.rec("place", screen))
    T.local = NS(child_role=L.child_role, watch_host=lambda sig: CUR[0].rec("watch_host"))
    CUR[0] = w
    res = T.start_child(w)
    rows.append(dict(t="child", env=env, avail=avail, res=res, calls=w.calls, state=w.state()))
for kk in [x for x in os.environ if x.startswith("SGW_")]:
    del os.environ[kk]
PLAN = S.Plan(T.RULES.game, "host", [S.Seat(0, "here", "keyboard"), S.Seat(1, "net")], port=47900).to_json()
T.QTimer = NS(singleShot=lambda ms, f: f())
for planenv in (None, PLAN, "{bad", "  "):
    for lobby in (None, "1", ""):
        for kk in [x for x in os.environ if x.startswith("SGW_")]:
            del os.environ[kk]
        if planenv is not None:
            os.environ["SGW_PLAN"] = planenv
        if lobby is not None:
            os.environ["SGW_LOBBY"] = lobby
        w = Win()
        w.apply_plan = lambda plan, w=w: w.rec("apply_plan", plan.to_json())
        w.open_lobby = lambda w=w: w.rec("open_lobby")
        T.lobby_on_start(w)
        rows.append(dict(t="start", plan=planenv, lobby=lobby, calls=w.calls))
for kk in [x for x in os.environ if x.startswith("SGW_")]:
    del os.environ[kk]

class FakeBeacon:
    log = []

    def __init__(self, game, name, port, info=None):
        FakeBeacon.log.append(["start", B.message(game, name, port, info).decode()])

    def stop(self): FakeBeacon.log.append(["stop"])
    def deleteLater(self): FakeBeacon.log.append(["deleted"])


T.discovery = NS(Beacon=FakeBeacon)
a = T.LanAnnouncer()
for port, title, name, mp, ver in ((47810, "Kramnik chess", "Zoë", 2, "1.0"), (5, "", "", 2, ""), (47810, "t", "n", 4, "9.9")):
    a.start(port, title, name, mp, ver)
    FakeBeacon.log.append(["running", a.proc is not None])
a.stop()
FakeBeacon.log.append(["running", a.proc is not None])
a.stop()
rows.append(dict(t="announcer", log=FakeBeacon.log))
write("together.jsonl", rows)
