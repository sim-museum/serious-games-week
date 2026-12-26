# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import socket
import threading

PORT = 47071


def broadcast_addresses():
    dests = {"255.255.255.255", "127.0.0.1"}
    try:
        import subprocess
        out = subprocess.run(["ip", "-4", "-o", "addr", "show"], capture_output=True, text=True, timeout=2).stdout
        for line in out.splitlines():
            parts = line.split()
            if "brd" in parts:
                dests.add(parts[parts.index("brd") + 1])
    except (OSError, ValueError, IndexError, subprocess.SubprocessError):
        pass
    return sorted(dests)


def message(game, name, port, info=None):
    msg = {"game": game, "name": name, "port": int(port), "joined": 0, "sgw": 1}
    if info is not None:
        try:
            msg.update(info() or {})
        except Exception as e:
            print("[sgwplay] beacon info:", e, flush=True)
    return json.dumps(msg).encode()


class StdBeacon:
    def __init__(self, game, name, port, info=None, every_s=1.0):
        self.game, self.name, self.port, self.info, self.every = game, name, int(port), info, every_s
        self._stop = threading.Event()
        self._sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self._sock.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
        self._dests = broadcast_addresses()
        self._thread = threading.Thread(target=self._run, daemon=True)
        self._thread.start()

    @property
    def proc(self):
        return not self._stop.is_set()

    def _run(self):
        while not self._stop.is_set():
            data = message(self.game, self.name, self.port, self.info)
            for d in self._dests:
                try:
                    self._sock.sendto(data, (d, PORT))
                except OSError:
                    pass
            self._stop.wait(self.every)

    def stop(self):
        self._stop.set()
        try:
            self._sock.close()
        except OSError:
            pass
