# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QObject, pyqtSignal, QTimer
from PyQt6.QtNetwork import QTcpSocket, QAbstractSocket

from .protocol import (
    NetworkMessage, MessageType,
    make_connect_request, make_disconnect, make_seat_request,
    make_heartbeat, make_heartbeat_ack,
    DEFAULT_PORT, CONNECTION_TIMEOUT_MS, HEARTBEAT_INTERVAL_MS, HEARTBEAT_TIMEOUT_MS,
)
from backend.models import Seat

from typing import Optional
import logging

logger = logging.getLogger(__name__)


class BridgeClient(QObject):

    connected = pyqtSignal(str, str, str, str)
    disconnected = pyqtSignal()
    connection_failed = pyqtSignal(str)
    message_received = pyqtSignal(object)
    connecting = pyqtSignal()
    seat_map_changed = pyqtSignal(dict)
    game_starting = pyqtSignal()
    seat_request_rejected = pyqtSignal(str)

    def __init__(self, parent=None, app_version: str = "", password: str = ""):
        super().__init__(parent)

        self.app_version: str = (app_version or "").strip()
        from .protocol import password_hash
        self.pw: str = password_hash(password)

        self._socket: Optional[QTcpSocket] = None
        self._buffer = b""

        self._client_name = "Guest"
        self._role = "partner"
        self._requested_seat = ""
        self._my_seat: Optional[Seat] = None
        self._partner_seat: Optional[Seat] = None
        self._server_name = ""
        self._host_seat_char: str = ""

        self._connection_pending = False

        self._connection_timer = QTimer(self)
        self._connection_timer.setSingleShot(True)
        self._connection_timer.timeout.connect(self._on_connection_timeout)

        self._heartbeat_timer = QTimer(self)
        self._heartbeat_timer.timeout.connect(self._send_heartbeat)
        self._last_heartbeat_received = 0
        self._heartbeat_check_timer = QTimer(self)
        self._heartbeat_check_timer.timeout.connect(self._check_heartbeat_timeout)

        self._last_sequence = 0

    @property
    def is_connected(self) -> bool:
        return (self._socket is not None and
                self._socket.state() == QTcpSocket.SocketState.ConnectedState and
                not self._connection_pending)

    @property
    def my_seat(self) -> Optional[Seat]:
        return self._my_seat

    @property
    def partner_seat(self) -> Optional[Seat]:
        return self._partner_seat

    @property
    def server_name(self) -> str:
        return self._server_name

    @property
    def host_seat_char(self) -> str:
        return self._host_seat_char

    @property
    def client_name(self) -> str:
        return self._client_name

    def connect_to_server(self, host: str, port: int = DEFAULT_PORT,
                          name: str = "Guest",
                          requested_seat: str = "",
                          role: str = "partner") -> bool:
        if self._socket is not None:
            self.disconnect_from_server()

        self._client_name = name
        self._requested_seat = requested_seat
        self._role = role
        self._connection_pending = True

        self._socket = QTcpSocket(self)
        self._socket.connected.connect(self._on_socket_connected)
        self._socket.disconnected.connect(self._on_socket_disconnected)
        self._socket.readyRead.connect(self._on_ready_read)
        self._socket.errorOccurred.connect(self._on_socket_error)

        logger.info(f"Connecting to {host}:{port} as '{name}' (requested seat: {requested_seat or '<legacy role>'})")
        self.connecting.emit()

        self._socket.connectToHost(host, port)
        self._connection_timer.start(CONNECTION_TIMEOUT_MS)

        return True

    def disconnect_from_server(self):
        self._heartbeat_timer.stop()
        self._heartbeat_check_timer.stop()
        self._connection_timer.stop()

        sock = self._socket
        if sock is not None:
            if sock.state() == QTcpSocket.SocketState.ConnectedState:
                self.send_message(make_disconnect("Client disconnecting"))
                sock.disconnectFromHost()
            sock.deleteLater()
            self._socket = None

        self._cleanup()

    def request_seat(self, seat_char: str) -> bool:
        if self._socket is None or self._socket.state() != QTcpSocket.SocketState.ConnectedState:
            return False
        try:
            data = make_seat_request(seat_char).to_bytes()
            return self._socket.write(data) != -1
        except Exception as ex:
            logger.error(f"Failed to send SEAT_REQUEST: {ex}")
            return False

    def send_message(self, message: NetworkMessage) -> bool:
        if not self.is_connected:
            return False

        data = message.to_bytes()
        bytes_written = self._socket.write(data)

        if bytes_written == -1:
            logger.error(f"Failed to send message: {self._socket.errorString()}")
            return False

        return True

    def _on_socket_connected(self):
        logger.info(
            f"Socket connected, sending connect request (seat: {self._requested_seat or '<auto>'})"
        )
        self._connection_timer.stop()

        request = make_connect_request(
            self._client_name,
            requested_seat=self._requested_seat,
            role=self._role,
            app_version=self.app_version,
            pw=self.pw,
        )
        data = request.to_bytes()
        self._socket.write(data)

        self._connection_timer.start(CONNECTION_TIMEOUT_MS)

    def _on_socket_disconnected(self):
        logger.info("Socket disconnected")
        self._cleanup()
        self.disconnected.emit()

    def _on_socket_error(self, error):
        if self._socket:
            error_str = self._socket.errorString()
            print(f"[client sock_err] t={self._get_timestamp()} "
                  f"qt_err={error} str={error_str!r}",
                  flush=True)
            logger.error(f"Socket error: {error_str}")

            if self._connection_pending:
                self._connection_timer.stop()
                self._cleanup()
                self.connection_failed.emit(error_str)

    def _on_connection_timeout(self):
        logger.warning("Connection timeout")
        if self._connection_pending:
            self._cleanup()
            self.connection_failed.emit("Connection timed out")

    def _on_ready_read(self):
        if self._socket is None:
            return

        self._buffer += bytes(self._socket.readAll())

        while b'\n' in self._buffer:
            line, self._buffer = self._buffer.split(b'\n', 1)
            if line:
                try:
                    message = NetworkMessage.from_bytes(line)
                    self._handle_message(message)
                except Exception as e:
                    logger.error(f"Failed to parse message: {e}")

    def _handle_message(self, message: NetworkMessage):
        logger.debug(f"Client received: {message.type.value}")

        if message.sequence > 0:
            if message.sequence > self._last_sequence + 1:
                logger.warning(f"Sequence gap detected: expected {self._last_sequence + 1}, got {message.sequence}")
            self._last_sequence = message.sequence

        if message.type == MessageType.CONNECT_ACCEPT:
            self._handle_connect_accept(message)
        elif message.type == MessageType.CONNECT_REJECT:
            self._handle_connect_reject(message)
        elif message.type == MessageType.DISCONNECT:
            self._handle_disconnect(message)
        elif message.type == MessageType.HEARTBEAT:
            self.send_message(make_heartbeat_ack())
        elif message.type == MessageType.HEARTBEAT_ACK:
            self._last_heartbeat_received = self._get_timestamp()
        elif message.type == MessageType.SEAT_LIST:
            seats = message.payload.get("seats") or {}
            self._host_seat_char = (message.payload.get("host_seat") or "").upper()
            self.seat_map_changed.emit(seats)
        elif message.type == MessageType.GAME_START:
            self.game_starting.emit()
        else:
            self.message_received.emit(message)

    def _handle_connect_accept(self, message: NetworkMessage):
        self._connection_timer.stop()
        self._connection_pending = False

        payload = message.payload
        self._server_name = payload.get("server_name", "Host")
        self._my_seat = Seat.from_char(payload.get("client_seat", "N"))
        self._partner_seat = Seat.from_char(payload.get("client_partner_seat", "S"))
        self._role = payload.get("role", "partner")

        self._last_heartbeat_received = self._get_timestamp()
        self._heartbeat_timer.start(HEARTBEAT_INTERVAL_MS)
        self._heartbeat_check_timer.start(HEARTBEAT_INTERVAL_MS)

        logger.info(f"Connected to '{self._server_name}' as {self._my_seat.to_char()} (role: {self._role})")
        self.connected.emit(
            self._server_name,
            self._my_seat.to_char(),
            self._partner_seat.to_char(),
            self._role
        )

    def _handle_connect_reject(self, message: NetworkMessage):
        payload = message.payload
        code = (payload.get("code") or "").strip()
        reason = payload.get("reason", "Connection rejected")
        free_seats = payload.get("free_seats") or []

        if code == "seat_taken":
            if free_seats:
                pretty = ", ".join(free_seats)
                reason = f"{reason}. Free seats: {pretty}."
            logger.info(f"Soft seat rejection: {reason}")
            self.seat_request_rejected.emit(reason)
            return

        self._connection_timer.stop()
        if free_seats:
            pretty = ", ".join(free_seats)
            reason = f"{reason}. Free seats: {pretty}."
        logger.warning(f"Connection rejected: {reason}")
        self._cleanup()
        self.connection_failed.emit(reason)

    def _handle_disconnect(self, message: NetworkMessage):
        reason = message.payload.get("reason", "")
        logger.info(f"Server disconnected: {reason}")
        self._cleanup()
        self.disconnected.emit()

    def _cleanup(self):
        self._connection_pending = False
        self._heartbeat_timer.stop()
        self._heartbeat_check_timer.stop()
        self._connection_timer.stop()
        self._buffer = b""
        self._my_seat = None
        self._partner_seat = None
        self._server_name = ""
        self._last_sequence = 0

        if self._socket is not None:
            self._socket.deleteLater()
            self._socket = None

    def _send_heartbeat(self):
        if self.is_connected:
            print(f"[client hb] send t={self._get_timestamp()}", flush=True)
            self.send_message(make_heartbeat())

    def _check_heartbeat_timeout(self):
        if not self.is_connected:
            return

        elapsed = self._get_timestamp() - self._last_heartbeat_received
        print(f"[client hb] check elapsed={elapsed}ms timeout={HEARTBEAT_TIMEOUT_MS}",
              flush=True)
        if elapsed > HEARTBEAT_TIMEOUT_MS:
            logger.warning("Server heartbeat timeout")
            self._cleanup()
            self.disconnected.emit()

    def _get_timestamp(self) -> int:
        from PyQt6.QtCore import QDateTime
        return QDateTime.currentMSecsSinceEpoch()
