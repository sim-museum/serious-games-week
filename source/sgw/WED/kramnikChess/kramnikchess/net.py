# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import hashlib
import json
import os

from PyQt6.QtCore import QObject, pyqtSignal
from PyQt6.QtNetwork import QHostAddress, QTcpServer, QTcpSocket

DEFAULT_PORT = 47810
PROTOCOL = 1


def password_hash(password):
    p = (password or "").strip()
    return hashlib.sha256(p.encode()).hexdigest() if p else ""


class Link(QObject):
    connected = pyqtSignal(str)
    started = pyqtSignal(str)
    moved = pyqtSignal(int, str)
    draw_offered = pyqtSignal()
    draw_answered = pyqtSignal(bool)
    resigned = pyqtSignal()
    chat = pyqtSignal(str)
    closed = pyqtSignal(str)

    def __init__(self, name, parent=None, password=""):
        self.build = os.environ.get("SGW_BUILD", "").strip()
        super().__init__(parent)
        self.name = name
        self.peer_name = ""
        self.server = None
        self.sock = None
        self.buf = b""
        self.is_host = False
        self.port = 0
        self.pw = password_hash(password)

    def host(self, port=DEFAULT_PORT, address=None):
        self.is_host = True
        self.server = QTcpServer(self)
        where = QHostAddress(address) if address else QHostAddress(QHostAddress.SpecialAddress.Any)
        if not self.server.listen(where, port):
            return False
        self.port = self.server.serverPort()
        self.server.newConnection.connect(self._accept)
        return True

    def _accept(self):
        s = self.server.nextPendingConnection()
        if self.sock is not None:
            s.write(b'{"t":"bye","why":"this table is full"}\n')
            s.disconnectFromHost()
            return
        self._attach(s)

    def join(self, host, port=DEFAULT_PORT):
        self._attach(QTcpSocket(self))
        self.sock.connected.connect(lambda: self.send(t="hello", name=self.name, version=PROTOCOL, build=self.build,
                                                                    pw=self.pw))
        self.sock.connectToHost(host, port)

    def _attach(self, s):
        self.sock, self.buf = s, b""
        s.readyRead.connect(self._read)
        s.disconnected.connect(self._gone)
        s.errorOccurred.connect(lambda _e: self._gone(s.errorString()))

    def _refuse(self, why_peer, why_here):
        s, self.sock = self.sock, None
        if s is None:
            return
        s.write((json.dumps({"t": "bye", "why": why_peer}) + "\n").encode())
        s.flush()
        s.disconnected.connect(s.deleteLater)
        s.disconnectFromHost()
        self.closed.emit(why_here)

    def _gone(self, why="the other player left"):
        if self.sock is None:
            return
        self.sock.deleteLater()
        self.sock = None
        self.closed.emit(why)

    def send(self, **msg):
        if self.sock is not None:
            self.sock.write((json.dumps(msg) + "\n").encode())

    def start_game(self, guest_colour):
        self.send(t="start", name=self.name, you=guest_colour)

    def close(self):
        self.send(t="bye")
        if self.sock is not None:
            self.sock.flush()
            self.sock.disconnectFromHost()
        if self.server is not None:
            self.server.close()

    def _read(self):
        self.buf += bytes(self.sock.readAll())
        while b"\n" in self.buf:
            line, self.buf = self.buf.split(b"\n", 1)
            try:
                msg = json.loads(line)
            except ValueError:
                continue
            self._dispatch(msg)
            if self.sock is None:
                return

    def _dispatch(self, msg):
        t = msg.get("t")
        if t == "hello" and self.is_host:
            peer_build = str(msg.get("build") or "")[:64]
            if self.build and peer_build != self.build:
                self._refuse("Different builds: this table runs %s and you run %s. Both players need the same "
                             "build of Kramnik Chess." % (self.build, peer_build or "an unknown build"),
                             "Refused %s: a different build (%s)." % (str(msg.get("name", "Guest"))[:24],
                                                                      peer_build or "unknown"))
                return
            if self.pw and str(msg.get("pw") or "") != self.pw:
                who = str(msg.get("name", "Guest"))[:24]
                self._refuse("This table needs a password." if not msg.get("pw") else "Wrong password for this table.",
                             "Refused %s: wrong password." % who)
                return
            self.peer_name = str(msg.get("name", "Guest"))[:24]
            self.connected.emit(self.peer_name)
        elif t == "start" and not self.is_host:
            self.peer_name = str(msg.get("name", "Host"))[:24]
            self.connected.emit(self.peer_name)
            self.started.emit("b" if msg.get("you") == "b" else "w")
        elif t == "move":
            self.moved.emit(int(msg.get("ply", -1)), str(msg.get("san", "")))
        elif t == "draw_offer":
            self.draw_offered.emit()
        elif t in ("draw_accept", "draw_decline"):
            self.draw_answered.emit(t == "draw_accept")
        elif t == "resign":
            self.resigned.emit()
        elif t == "chat":
            self.chat.emit(str(msg.get("text", ""))[:300])
        elif t == "bye":
            self._gone(msg.get("why") or "%s left" % (self.peer_name or "the other player"))
