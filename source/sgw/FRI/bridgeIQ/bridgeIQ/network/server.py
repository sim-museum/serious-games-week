# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QObject, pyqtSignal, QTimer
from PyQt6.QtNetwork import QTcpServer, QTcpSocket, QHostAddress

from .protocol import (
    NetworkMessage, MessageType,
    make_connect_accept, make_connect_reject, make_disconnect,
    make_heartbeat, make_heartbeat_ack, make_seat_list, make_game_start,
    make_seat_request,
    DEFAULT_PORT, HEARTBEAT_INTERVAL_MS, HEARTBEAT_TIMEOUT_MS,
)
from backend.models import Seat

from typing import Optional
import logging

logger = logging.getLogger(__name__)


class BridgeServer(QObject):

    client_connected = pyqtSignal(str, str)
    client_disconnected = pyqtSignal()
    seat_swap = pyqtSignal(str, str, str)
    seat_map_changed = pyqtSignal(dict)
    message_received = pyqtSignal(object)
    error_occurred = pyqtSignal(str)
    server_started = pyqtSignal(int)
    server_stopped = pyqtSignal()

    def __init__(self, parent=None, app_version: str = "", password: str = ""):
        super().__init__(parent)

        self.app_version: str = (app_version or "").strip()
        from .protocol import password_hash
        self.pw: str = password_hash(password)

        self._server: Optional[QTcpServer] = None
        self._buffer = b""

        self._clients: dict = {}
        self._client_names: dict = {}
        self._socket_buffers: dict = {}
        self._pending_sockets: list = []
        self._lobby_pending: dict = {}

        self._server_name = "Host"
        self._server_seat: Optional[Seat] = None
        self._client_name = ""
        self._client_seat: Optional[Seat] = None
        self._client_partner_seat: Optional[Seat] = None
        self._client_role = "partner"

        self._heartbeat_timer = QTimer(self)
        self._heartbeat_timer.timeout.connect(self._send_heartbeat)
        self._last_heartbeat_received = 0
        self._heartbeat_check_timer = QTimer(self)
        self._heartbeat_check_timer.timeout.connect(self._check_heartbeat_timeout)

        self._sequence = 0

    @property
    def is_running(self) -> bool:
        return self._server is not None and self._server.isListening()

    @property
    def is_client_connected(self) -> bool:
        return any(
            s is not None and s.state() == QTcpSocket.SocketState.ConnectedState
            for s in self._clients.values()
        )

    @property
    def num_clients(self) -> int:
        return len(self._clients)

    def close_seats(self, seats):
        self._closed_seats = set(seats or ())

    def occupied_seats(self) -> list:
        occ = []
        if self._server_seat is not None:
            occ.append(self._server_seat)
        occ.extend(s for s in getattr(self, "_closed_seats", ()) if s != self._server_seat
                   and s not in self._clients)
        occ.extend(self._clients.keys())
        return occ

    def free_seats(self) -> list:
        occupied = set(self.occupied_seats())
        return [s for s in Seat if s not in occupied]

    def seat_map(self) -> dict:
        out = {s.to_char(): None for s in Seat}
        for s in getattr(self, "_closed_seats", ()):
            out[s.to_char()] = "(computer)"
        if self._server_seat is not None:
            out[self._server_seat.to_char()] = self._server_name
        for seat, name in self._client_names.items():
            out[seat.to_char()] = name
        return out

    def broadcast_seat_list(self):
        if not self._clients:
            return
        host_char = self._server_seat.to_char() if self._server_seat is not None else ""
        msg = make_seat_list(self.seat_map(), host_seat=host_char)
        self.send_message(msg)

    def broadcast_game_start(self):
        self.send_message(make_game_start())

    @property
    def server_seat(self) -> Optional[Seat]:
        return self._server_seat

    @property
    def client_seat(self) -> Optional[Seat]:
        return self._client_seat

    @property
    def client_seats(self) -> list:
        return list(self._clients.keys())

    @property
    def client_partner_seat(self) -> Optional[Seat]:
        return self._client_partner_seat

    @property
    def client_role(self) -> str:
        return self._client_role

    @property
    def server_name(self) -> str:
        return self._server_name

    @property
    def client_name(self) -> str:
        return self._client_name

    def start(self, port: int = DEFAULT_PORT, name: str = "Host", seat: Seat = Seat.SOUTH,
              address: Optional[str] = None) -> bool:
        if self._server is not None:
            self.stop()

        self._server_name = name
        self._server_seat = seat

        self._server = QTcpServer(self)
        self._server.newConnection.connect(self._on_new_connection)

        where = QHostAddress(address) if address else QHostAddress(QHostAddress.SpecialAddress.Any)
        if not self._server.listen(where, port):
            error = self._server.errorString()
            logger.error(f"Failed to start server: {error}")
            self.error_occurred.emit(f"Failed to start server: {error}")
            self._server = None
            return False

        port = self._server.serverPort()
        logger.info(f"Server started on port {port}, seat: {seat.to_char()}")
        self.server_started.emit(port)
        return True

    def stop(self):
        self._heartbeat_timer.stop()
        self._heartbeat_check_timer.stop()

        for seat, sock in list(self._clients.items()):
            try:
                if sock.state() == QTcpSocket.SocketState.ConnectedState:
                    sock.write(make_disconnect("Server shutting down").to_bytes())
                    sock.disconnectFromHost()
                sock.deleteLater()
            except Exception:
                pass
        self._clients.clear()
        self._client_names.clear()
        self._socket_buffers.clear()

        for sock in list(self._pending_sockets):
            try:
                sock.disconnectFromHost()
                sock.deleteLater()
            except Exception:
                pass
        self._pending_sockets.clear()

        if self._server is not None:
            self._server.close()
            self._server.deleteLater()
            self._server = None

        self._buffer = b""
        self._sequence = 0
        self._client_name = ""
        self._client_seat = None
        self._client_partner_seat = None
        logger.info("Server stopped")
        self.server_stopped.emit()

    def send_message(self, message: NetworkMessage, target_seat: Optional[Seat] = None) -> bool:
        if not self.is_client_connected:
            return False

        if message.type not in (MessageType.HEARTBEAT, MessageType.HEARTBEAT_ACK):
            self._sequence += 1
            message.sequence = self._sequence

        if target_seat is not None and target_seat in self._clients:
            target_pairs = [(target_seat, self._clients[target_seat])]
        else:
            target_pairs = list(self._clients.items())
        ok = False
        for seat, sock in target_pairs:
            try:
                if sock.state() != QTcpSocket.SocketState.ConnectedState:
                    continue
                out = self._personalize(message, seat)
                if sock.write(out.to_bytes()) != -1:
                    ok = True
            except Exception as ex:
                logger.error(f"Failed to send to {sock}: {ex}")
        return ok

    def _personalize(self, message: NetworkMessage,
                     recipient_seat: Seat) -> NetworkMessage:
        if message.type != MessageType.DEAL_START:
            return message
        if message.payload.get("reveal_dummy"):
            return message
        hands = message.payload.get("hands") or {}
        my_char = recipient_seat.to_char() if recipient_seat is not None else ""
        masked = {}
        for seat_char, hand_data in hands.items():
            if seat_char == my_char:
                masked[seat_char] = hand_data
            else:
                count = 13
                if isinstance(hand_data, dict) and "cards" in hand_data:
                    try:
                        count = len(hand_data["cards"])
                    except Exception:
                        count = 13
                masked[seat_char] = {"hidden": True, "count": count}
        new_payload = dict(message.payload)
        new_payload["hands"] = masked
        return NetworkMessage(
            type=message.type, payload=new_payload, sequence=message.sequence
        )

    def get_next_sequence(self) -> int:
        return self._sequence + 1

    def _on_new_connection(self):
        sock = self._server.nextPendingConnection()

        if len(self._clients) >= 3:
            try:
                sock.write(make_connect_reject(
                    "Table is full (host + 3 guests)",
                    free_seats=[s.to_char() for s in self.free_seats()],
                ).to_bytes())
                sock.flush()
                sock.disconnectFromHost()
            except Exception:
                pass
            logger.info("Rejected connection - table full")
            return

        self._pending_sockets.append(sock)
        self._socket_buffers[id(sock)] = b""
        sock.readyRead.connect(lambda s=sock: self._on_ready_read(s))
        sock.disconnected.connect(lambda s=sock: self._on_client_disconnected(s))
        sock.errorOccurred.connect(lambda _err, s=sock: self._on_socket_error(s))

        try:
            logger.info(f"Incoming connection from {sock.peerAddress().toString()}")
        except Exception:
            pass

    def _on_ready_read(self, sock: QTcpSocket):
        if sock is None:
            return
        buf = self._socket_buffers.get(id(sock), b"") + bytes(sock.readAll())
        while b'\n' in buf:
            line, buf = buf.split(b'\n', 1)
            if line:
                try:
                    message = NetworkMessage.from_bytes(line)
                    self._handle_message(message, sock)
                except Exception as e:
                    logger.error(f"Failed to parse message: {e}")
        self._socket_buffers[id(sock)] = buf

    def _handle_message(self, message: NetworkMessage, sock: QTcpSocket):
        logger.debug(f"Server received: {message.type.value}")

        if message.type == MessageType.CONNECT_REQUEST:
            self._handle_connect_request(message, sock)
        elif message.type == MessageType.SEAT_REQUEST:
            self._handle_seat_request(message, sock)
        elif message.type == MessageType.DISCONNECT:
            self._handle_disconnect(message, sock)
        elif message.type == MessageType.HEARTBEAT:
            try:
                sock.write(make_heartbeat_ack().to_bytes())
            except Exception:
                pass
        elif message.type == MessageType.HEARTBEAT_ACK:
            self._last_heartbeat_received = self._get_timestamp()
        else:
            self._relay_to_others(message, sock)
            self.message_received.emit(message)

    def _relay_to_others(self, message: NetworkMessage, source_sock: QTcpSocket):
        for seat, s in list(self._clients.items()):
            if s is source_sock:
                continue
            try:
                if s.state() == QTcpSocket.SocketState.ConnectedState:
                    s.write(message.to_bytes())
            except Exception as ex:
                logger.error(f"Failed to relay to {seat}: {ex}")

    def _seat_of_socket(self, sock: QTcpSocket) -> Optional[Seat]:
        for seat, s in self._clients.items():
            if s is sock:
                return seat
        return None

    def _handle_connect_request(self, message: NetworkMessage, sock: QTcpSocket):
        payload = message.payload
        player_name = payload.get("player_name", "Guest")
        requested = (payload.get("requested_seat") or "").upper()
        legacy_role = payload.get("role", "partner")
        client_version = (payload.get("app_version") or "").strip()

        if self.app_version and client_version != self.app_version:
            shown_client = client_version or "unknown"
            try:
                sock.write(make_connect_reject(
                    f"Version mismatch: host is on '{self.app_version}', "
                    f"you are on '{shown_client}'. Update both sides to "
                    "the same bridgeIQ revision and reconnect.",
                    code="version_mismatch",
                ).to_bytes())
                sock.flush()
                sock.disconnectFromHost()
            except Exception:
                pass
            logger.info(
                f"Rejected '{player_name}' — version mismatch "
                f"(host {self.app_version!r} vs client {client_version!r})")
            return

        client_pw = str(payload.get("pw") or "")
        if self.pw and client_pw != self.pw:
            try:
                sock.write(make_connect_reject(
                    "Wrong password for this table." if client_pw else "This table needs a password.",
                    code="wrong_password",
                ).to_bytes())
                sock.flush()
                sock.disconnectFromHost()
            except Exception:
                pass
            logger.info(f"Rejected '{player_name}' -- wrong password")
            return

        if requested not in ("N", "E", "S", "W"):
            self._lobby_pending[id(sock)] = player_name
            try:
                host_char = self._server_seat.to_char() if self._server_seat is not None else ""
                sock.write(make_seat_list(self.seat_map(), host_seat=host_char).to_bytes())
            except Exception as ex:
                logger.error(f"Failed to send lobby SEAT_LIST: {ex}")
            logger.info(f"'{player_name}' joined lobby, waiting for SEAT_REQUEST")
            return

        try:
            target_seat = Seat.from_char(requested)
        except Exception:
            target_seat = None

        self._seat_client(sock, player_name, target_seat)

    def _seat_client(self, sock: QTcpSocket, player_name: str,
                     target_seat: Optional[Seat]) -> bool:
        occupied = set(self.occupied_seats())
        if target_seat is None or target_seat in occupied:
            free_chars = [s.to_char() for s in self.free_seats()]
            seat_label = target_seat.to_char() if target_seat else "?"
            try:
                sock.write(make_connect_reject(
                    f"Seat {seat_label} is already taken",
                    free_seats=free_chars,
                    code="seat_taken",
                ).to_bytes())
                sock.flush()
            except Exception:
                pass
            logger.info(f"Rejected '{player_name}' -> seat {seat_label} already taken")
            return False

        if sock in self._pending_sockets:
            self._pending_sockets.remove(sock)
        self._lobby_pending.pop(id(sock), None)
        self._clients[target_seat] = sock
        self._client_names[target_seat] = player_name

        self._client_name = player_name
        self._client_seat = target_seat
        self._client_partner_seat = target_seat.partner()
        if target_seat == self._server_seat.partner():
            self._client_role = "partner"
        else:
            self._client_role = "opponent"

        try:
            sock.write(make_connect_accept(
                server_name=self._server_name,
                server_seat=self._server_seat.to_char(),
                client_seat=target_seat.to_char(),
                client_partner_seat=target_seat.partner().to_char(),
                role=self._client_role,
            ).to_bytes())
        except Exception as ex:
            logger.error(f"Failed to send accept to new client: {ex}")
            return False

        self._last_heartbeat_received = self._get_timestamp()
        if not self._heartbeat_timer.isActive():
            self._heartbeat_timer.start(HEARTBEAT_INTERVAL_MS)
            self._heartbeat_check_timer.start(HEARTBEAT_INTERVAL_MS)

        logger.info(f"Client '{player_name}' seated at {target_seat.to_char()} ({self._client_role})")
        try:
            self.seat_swap.emit(target_seat.to_char(), "AI", player_name)
        except Exception:
            pass
        self.client_connected.emit(player_name, self._client_role)
        self.broadcast_seat_list()
        self.seat_map_changed.emit(self.seat_map())
        return True

    def _handle_seat_request(self, message: NetworkMessage, sock: QTcpSocket):
        player_name = self._lobby_pending.get(id(sock))
        if player_name is None:
            logger.warning("SEAT_REQUEST from unknown socket, ignoring")
            return
        requested = (message.payload.get("requested_seat") or "").upper()
        if requested not in ("N", "E", "S", "W"):
            try:
                free_chars = [s.to_char() for s in self.free_seats()]
                sock.write(make_connect_reject(
                    "Invalid seat", free_seats=free_chars,
                ).to_bytes())
            except Exception:
                pass
            return
        try:
            target_seat = Seat.from_char(requested)
        except Exception:
            target_seat = None
        self._seat_client(sock, player_name, target_seat)

    def _handle_disconnect(self, message: NetworkMessage, sock: QTcpSocket):
        reason = message.payload.get("reason", "")
        seat = self._seat_of_socket(sock)
        logger.info(f"Client ({seat}) disconnected: {reason}")
        self._cleanup_client(sock)

    def _on_client_disconnected(self, sock: QTcpSocket):
        logger.info("Client socket disconnected")
        self._cleanup_client(sock)

    def _on_socket_error(self, sock: QTcpSocket):
        try:
            error_str = sock.errorString()
        except Exception:
            error_str = "unknown"
        print(f"[server sock_err] t={self._get_timestamp()} err={error_str!r}",
              flush=True)
        logger.error(f"Socket error: {error_str}")
        self.error_occurred.emit(f"Connection error: {error_str}")

    def _cleanup_client(self, sock: Optional[QTcpSocket] = None):
        if sock is None:
            targets = list(self._clients.values()) + list(self._pending_sockets)
        else:
            targets = [sock]

        for s in targets:
            seat = self._seat_of_socket(s)
            if seat is not None:
                old_name = self._client_names.get(seat, "Guest")
                self._clients.pop(seat, None)
                self._client_names.pop(seat, None)
                try:
                    self.seat_swap.emit(seat.to_char(), old_name, "AI")
                except Exception:
                    pass
            if s in self._pending_sockets:
                self._pending_sockets.remove(s)
            self._lobby_pending.pop(id(s), None)
            self._socket_buffers.pop(id(s), None)
            try:
                s.deleteLater()
            except Exception:
                pass

        if not self._clients:
            for t in (self._heartbeat_timer, self._heartbeat_check_timer):
                try:
                    t.stop()
                except RuntimeError:
                    pass
            self._client_name = ""
            self._client_seat = None
            self._client_partner_seat = None

        self.client_disconnected.emit()
        try:
            self.broadcast_seat_list()
            self.seat_map_changed.emit(self.seat_map())
        except Exception:
            pass

    def _send_heartbeat(self):
        if self.is_client_connected:
            print(f"[server hb] send t={self._get_timestamp()}", flush=True)
            self.send_message(make_heartbeat())

    def _check_heartbeat_timeout(self):
        if not self.is_client_connected:
            return

        elapsed = self._get_timestamp() - self._last_heartbeat_received
        print(f"[server hb] check elapsed={elapsed}ms timeout={HEARTBEAT_TIMEOUT_MS}",
              flush=True)
        if elapsed > HEARTBEAT_TIMEOUT_MS:
            logger.warning("Client heartbeat timeout")
            self.error_occurred.emit("Connection lost: heartbeat timeout")
            self._cleanup_client()

    def _get_timestamp(self) -> int:
        from PyQt6.QtCore import QDateTime
        return QDateTime.currentMSecsSinceEpoch()
