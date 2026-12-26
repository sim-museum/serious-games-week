# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import atexit
import os
import shutil
import sys
from dataclasses import dataclass

from PyQt6.QtCore import QObject, QProcess, QProcessEnvironment, QTimer, pyqtSignal
from PyQt6.QtWidgets import QApplication

from .discovery import parse_address


@dataclass
class ChildRole:
    host: str
    port: int
    seat: int
    screen: int
    pad: str
    name: str
    password: str


def child_role(default_port=0):
    if not os.environ.get("SGW_CHILD"):
        return None
    host, port = parse_address(os.environ.get("SGW_JOIN", ""), default_port)
    def num(key, default):
        try:
            return int(os.environ.get(key, default))
        except ValueError:
            return default
    return ChildRole(host or "127.0.0.1", port or default_port, num("SGW_SEAT", -1), num("SGW_SCREEN", 0),
                     os.environ.get("SGW_PAD", ""), os.environ.get("SGW_NAME", ""), os.environ.get("SGW_PASSWORD", ""))


def is_child():
    return bool(os.environ.get("SGW_CHILD"))


_ALL = []


def _kill_all():
    for players in list(_ALL):
        players.stop_all()


atexit.register(_kill_all)


class LocalPlayers(QObject):
    ended = pyqtSignal(int, int)

    def __init__(self, command, game, parent=None, cwd=None, env=None, config_copy=()):
        super().__init__(parent)
        self.command = list(command)
        self.game = game
        self.cwd = cwd
        self.env = dict(env or {})
        self.config_copy = list(config_copy)
        self.procs = {}
        _ALL.append(self)
        app = QApplication.instance()
        if app is not None:
            app.aboutToQuit.connect(self.stop_all)

    def log_path(self, seat_index):
        d = os.path.expanduser("~/.cache/sgw")
        os.makedirs(d, exist_ok=True)
        return os.path.join(d, "%s_seat%d.log" % (self.game, seat_index))

    def config_home(self, seat_index):
        real = os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config")
        d = os.path.join(os.path.expanduser("~/.cache/sgw/copies"), "%s_seat%d" % (self.game, seat_index))
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d, exist_ok=True)
        for name in list(self.config_copy) + ["sgw"]:
            src = os.path.join(real, name)
            dst = os.path.join(d, name)
            try:
                if os.path.isdir(src):
                    shutil.copytree(src, dst)
                elif os.path.isfile(src):
                    os.makedirs(os.path.dirname(dst), exist_ok=True)
                    shutil.copy2(src, dst)
            except OSError as e:
                print("[sgwplay] settings copy:", e, flush=True)
        return d

    def start(self, seat, host, port, password="", extra_env=None):
        self.stop(seat.index)
        proc = QProcess(self)
        env = QProcessEnvironment.systemEnvironment()
        values = {"SGW_CHILD": "1", "SGW_JOIN": "%s:%d" % (host, port), "SGW_SEAT": str(seat.index),
                  "SGW_SCREEN": str(seat.screen), "SGW_PAD": "" if seat.device == "keyboard" else seat.device,
                  "SGW_NAME": seat.name or "", "SGW_PASSWORD": password or ""}
        if self.config_copy:
            values["XDG_CONFIG_HOME"] = self.config_home(seat.index)
        values.update(self.env)
        values.update(extra_env or {})
        for k, v in values.items():
            env.insert(k, str(v))
        proc.setProcessEnvironment(env)
        if self.cwd:
            proc.setWorkingDirectory(self.cwd)
        proc.setProcessChannelMode(QProcess.ProcessChannelMode.MergedChannels)
        proc.setStandardOutputFile(self.log_path(seat.index))
        proc.finished.connect(lambda code, _status, i=seat.index: self._finished(i, code))
        proc.start(self.command[0], self.command[1:])
        self.procs[seat.index] = proc
        return proc

    def _finished(self, index, code):
        self.procs.pop(index, None)
        self.ended.emit(index, code)

    def stop(self, index):
        proc = self.procs.pop(index, None)
        if proc is None:
            return
        try:
            proc.finished.disconnect()
        except (TypeError, RuntimeError):
            pass
        if proc.state() != QProcess.ProcessState.NotRunning:
            proc.terminate()
            if not proc.waitForFinished(1500):
                proc.kill()
                proc.waitForFinished(500)

    def stop_all(self):
        for i in list(self.procs):
            self.stop(i)

    def running(self):
        return sorted(self.procs)


def python_command(module=None, script=None):
    if module:
        return [sys.executable, "-m", module]
    return [sys.executable, script or os.path.abspath(sys.argv[0])]


def watch_host(socket_like_closed_signal, app=None):
    def bye(*_):
        QTimer.singleShot(1500, (app or QApplication.instance()).quit)
    socket_like_closed_signal.connect(bye)
