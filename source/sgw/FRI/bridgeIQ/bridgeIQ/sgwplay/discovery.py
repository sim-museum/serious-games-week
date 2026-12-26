# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import ipaddress
import json
import time

from PyQt6.QtCore import QObject, QTimer, pyqtSignal
from PyQt6.QtNetwork import QAbstractSocket, QHostAddress, QNetworkInterface, QUdpSocket

from .beacon import PORT, StdBeacon, message
EVERY_MS = 1000
FORGET_S = 4.0
TAILSCALE = ipaddress.ip_network("100.64.0.0/10")


def addresses():
    out = []
    for iface in QNetworkInterface.allInterfaces():
        flags = iface.flags()
        if not (flags & QNetworkInterface.InterfaceFlag.IsUp) or (flags & QNetworkInterface.InterfaceFlag.IsLoopBack):
            continue
        for entry in iface.addressEntries():
            ip = entry.ip()
            if ip.protocol() != QAbstractSocket.NetworkLayerProtocol.IPv4Protocol:
                continue
            text = ip.toString()
            try:
                addr = ipaddress.ip_address(text)
            except ValueError:
                continue
            name = iface.humanReadableName() or iface.name()
            if addr in TAILSCALE or name.startswith("tailscale"):
                what = "Tailscale"
            elif addr.is_private and not name.startswith(("proton", "tun", "wg", "docker", "br-", "virbr", "veth")):
                what = "LAN"
            else:
                what = "other (%s)" % name
            out.append((text, what))
    order = {"Tailscale": 0, "LAN": 1}
    out.sort(key=lambda t: order.get(t[1], 2))
    return out


def _broadcasts():
    dests = {"255.255.255.255", "127.0.0.1"}
    for iface in QNetworkInterface.allInterfaces():
        flags = iface.flags()
        if not (flags & QNetworkInterface.InterfaceFlag.IsUp) or not (flags & QNetworkInterface.InterfaceFlag.CanBroadcast):
            continue
        for entry in iface.addressEntries():
            b = entry.broadcast()
            if not b.isNull() and b.protocol() == QAbstractSocket.NetworkLayerProtocol.IPv4Protocol:
                dests.add(b.toString())
    return sorted(dests)


class Beacon(QObject):

    def __init__(self, game, name, port, info=None, parent=None, every_ms=EVERY_MS):
        super().__init__(parent)
        self.game, self.name, self.port = game, name, int(port)
        self.info = info
        self._sock = QUdpSocket(self)
        self._timer = QTimer(self)
        self._timer.timeout.connect(self.send)
        self._dests = _broadcasts()
        self._timer.start(every_ms)
        QTimer.singleShot(0, self.send)

    def message(self):
        return message(self.game, self.name, self.port, self.info)

    def send(self):
        data = self.message()
        for d in self._dests:
            self._sock.writeDatagram(data, QHostAddress(d), PORT)

    def stop(self):
        self._timer.stop()
        self._sock.close()


class Browser(QObject):
    changed = pyqtSignal()

    def __init__(self, game=None, parent=None):
        super().__init__(parent)
        self.game = game
        self.found = {}
        self.error = ""
        self._sock = QUdpSocket(self)
        ok = self._sock.bind(QHostAddress(QHostAddress.SpecialAddress.AnyIPv4), PORT,
                             QUdpSocket.BindFlag.ShareAddress | QUdpSocket.BindFlag.ReuseAddressHint)
        if not ok:
            self.error = "cannot listen on UDP port %d (%s)" % (PORT, self._sock.errorString())
        self._sock.readyRead.connect(self._read)
        self._timer = QTimer(self)
        self._timer.timeout.connect(self._expire)
        self._timer.start(1000)

    def _read(self):
        changed = False
        while self._sock.hasPendingDatagrams():
            data, host, _port = self._sock.readDatagram(65535)
            try:
                msg = json.loads(bytes(data).decode())
            except (ValueError, UnicodeDecodeError):
                continue
            if not isinstance(msg, dict) or (self.game and msg.get("game") != self.game):
                continue
            addr = host.toString()
            if addr.startswith("::ffff:"):
                addr = addr[7:]
            try:
                port = int(msg.get("port", 0))
            except (TypeError, ValueError):
                continue
            key = (str(msg.get("game")), addr, port)
            if key not in self.found:
                changed = True
            elif any(self.found[key].get(k) != msg.get(k) for k in ("name", "joined", "free", "title")):
                changed = True
            msg.update(address=addr, port=port, seen=time.monotonic())
            self.found[key] = msg
        if changed:
            self._collapse_self()
            self.changed.emit()

    def _collapse_self(self):
        mine = {a for a, _ in addresses()}
        for key in [k for k in self.found if k[1] == "127.0.0.1"]:
            if any(k2[0] == key[0] and k2[2] == key[2] and k2[1] in mine for k2 in self.found):
                del self.found[key]

    def _expire(self):
        now = time.monotonic()
        gone = [k for k, v in self.found.items() if now - v["seen"] > FORGET_S]
        for k in gone:
            del self.found[k]
        if gone:
            self.changed.emit()

    def games(self):
        return sorted(self.found.values(), key=lambda v: -v["seen"])

    def stop(self):
        self._timer.stop()
        self._sock.close()


def parse_address(text, default_port):
    text = (text or "").strip()
    if not text:
        return None, None
    if text.startswith("["):
        host, _, rest = text[1:].partition("]")
        port = rest[1:] if rest.startswith(":") else ""
    elif text.count(":") == 1:
        host, port = text.split(":")
    else:
        host, port = text, ""
    if not port:
        return host, int(default_port)
    try:
        p = int(port)
    except ValueError:
        return None, None
    return (host, p) if 0 < p < 65536 else (None, None)


class Announcer:

    def __init__(self, game):
        self.game = game
        self.proc = None

    def start(self, port, title, name="", max_players=2, version="", free=None, joined=None):
        self.stop()

        def info():
            out = {"title": title, "seats": max_players, "version": version}
            if free is not None:
                out["free"] = int(free())
            if joined is not None:
                out["joined"] = int(joined())
            return out
        self.proc = Beacon(self.game, name, port, info=info)

    def stop(self):
        if self.proc is not None:
            self.proc.stop()
            self.proc.deleteLater()
            self.proc = None
