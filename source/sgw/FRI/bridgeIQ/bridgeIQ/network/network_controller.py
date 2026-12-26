# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from PyQt6.QtCore import QObject, pyqtSignal
from typing import Optional, List

from .server import BridgeServer
from .client import BridgeClient
from .protocol import (
    NetworkMessage, MessageType, NetworkRole,
    make_deal_start, make_bid_made, make_card_played,
    make_trick_complete, make_trick_clear, make_board_complete,
    make_closed_room_ingested,
)
from backend.models import Seat, Bid, Card, BoardState, Hand, PlayerType, BenBoardRun

import logging
import os
import subprocess

logger = logging.getLogger(__name__)


def get_app_version() -> str:
    if os.environ.get("SGW_BUILD"):
        return os.environ["SGW_BUILD"].strip()
    here = os.path.dirname(os.path.abspath(__file__))
    try:
        result = subprocess.run(
            ['git', '-C', here, 'rev-parse', '--short=12', 'HEAD'],
            capture_output=True, text=True, timeout=2,
        )
        if result.returncode == 0:
            v = result.stdout.strip()
            if v:
                return v
    except Exception:
        pass
    try:
        return f"mtime:{int(os.path.getmtime(os.path.abspath(__file__)))}"
    except Exception:
        return "unknown"


APP_VERSION = get_app_version()


class NetworkGameController(QObject):

    connection_established = pyqtSignal(str, str, str, str)
    connection_lost = pyqtSignal(str)
    client_joined = pyqtSignal(str, str)
    server_started = pyqtSignal(int)

    seat_map_changed = pyqtSignal(dict)
    next_board_voted = pyqtSignal(str)
    next_board_votes = pyqtSignal(list, list)
    claim_received = pyqtSignal(dict)
    game_starting = pyqtSignal()
    seat_request_rejected = pyqtSignal(str)

    deal_received = pyqtSignal(object)
    dummy_revealed = pyqtSignal(object, object)
    remote_bid_received = pyqtSignal(str, object)
    remote_card_received = pyqtSignal(str, object)
    trick_completed = pyqtSignal(str, int, int)
    trick_clear_received = pyqtSignal()
    board_completed = pyqtSignal(dict)
    closed_room_ingested = pyqtSignal(object)

    error_occurred = pyqtSignal(str)

    def __init__(self, parent=None):
        super().__init__(parent)

        self._server: Optional[BridgeServer] = None
        self._client: Optional[BridgeClient] = None
        self._role: Optional[NetworkRole] = None

        self._my_seat: Optional[Seat] = None
        self._partner_seat: Optional[Seat] = None

        self._client_role = "partner"

        self._remote_seats: List[Seat] = []

        self._my_name = ""

        self._current_board: Optional[BoardState] = None

    @property
    def is_active(self) -> bool:
        if self._role == NetworkRole.SERVER:
            return self._server is not None and self._server.is_running
        elif self._role == NetworkRole.CLIENT:
            return self._client is not None and self._client.is_connected
        return False

    @property
    def is_server(self) -> bool:
        return self._role == NetworkRole.SERVER

    @property
    def is_client(self) -> bool:
        return self._role == NetworkRole.CLIENT

    @property
    def my_seat(self) -> Optional[Seat]:
        return self._my_seat

    @property
    def partner_seat(self) -> Optional[Seat]:
        return self._partner_seat

    @property
    def client_role(self) -> str:
        return self._client_role

    @property
    def my_seats(self) -> List[Seat]:
        if self._my_seat is None:
            return []
        return [self._my_seat]

    @property
    def remote_seats(self) -> List[Seat]:
        return self._remote_seats

    @property
    def ai_seats(self) -> List[Seat]:
        all_seats = set(Seat)
        controlled = set(self.my_seats) | set(self._remote_seats)
        return list(all_seats - controlled)

    def is_my_seat(self, seat: Seat) -> bool:
        result = seat in self.my_seats
        logger.debug(f"is_my_seat({seat}): _my_seat={self._my_seat}, _client_role={self._client_role}, my_seats={self.my_seats}, result={result}")
        return result

    def is_remote_seat(self, seat: Seat) -> bool:
        if not self.is_active:
            return False
        result = seat in self._remote_seats
        logger.debug(f"is_remote_seat({seat}): remote_seats={self._remote_seats}, result={result}")
        return result

    def is_ai_seat(self, seat: Seat) -> bool:
        if not self.is_active:
            return False
        return seat in self.ai_seats

    def start_server(self, port: int, name: str, seat: Seat, password: str = "", address: str = None,
                     closed_seats=(), announce: bool = True) -> bool:
        if self._server is not None or self._client is not None:
            self.disconnect()

        self._server = BridgeServer(self, app_version=APP_VERSION, password=password)
        self._server.client_connected.connect(self._on_client_connected)
        self._server.client_disconnected.connect(self._on_client_disconnected)
        self._server.seat_swap.connect(self._on_seat_swap)
        self._server.seat_map_changed.connect(self.seat_map_changed)
        self._server.message_received.connect(self._on_message_received)
        self._server.error_occurred.connect(self._on_error)
        self._server.server_started.connect(self._on_server_started)

        self._server.close_seats(closed_seats)
        if self._server.start(port, name, seat, address):
            self._role = NetworkRole.SERVER
            self._my_seat = seat
            self._partner_seat = seat.partner()
            self._my_name = name
            if announce:
                from sgwplay.discovery import Announcer
                self._matchmaker = Announcer("bridgeiq")
                self._matchmaker.start(self.server_port(), "%s's bridge table" % name, name=name, max_players=4,
                                       version=APP_VERSION, free=lambda: len(self._server.free_seats())
                                       if self._server is not None else 0)
            return True

        self._server = None
        return False

    def _on_server_started(self, port: int):
        logger.info(f"Server started on port {port}")
        self.server_started.emit(port)

    def _on_client_connected(self, client_name: str, client_role: str):
        logger.info(f"Client connected: {client_name} as {client_role}")
        self._client_role = client_role

        self._remote_seats = list(self._server.client_seats)

        self.client_joined.emit(client_name, client_role)
        self.connection_established.emit(
            "server",
            self._my_seat.to_char(),
            self._partner_seat.to_char(),
            client_role
        )

    def _on_client_disconnected(self):
        logger.info("Client disconnected")
        if self._server is not None:
            self._remote_seats = list(self._server.client_seats)
        self.connection_lost.emit("Client disconnected")

    def _on_seat_swap(self, seat_char: str, old_label: str, new_label: str):
        logger.info(f"[seat swap] {seat_char}: {old_label} → {new_label}")

    def connect_to_server(self, host: str, port: int, name: str,
                          requested_seat: str = "",
                          role: str = "partner", password: str = "") -> bool:
        if self._server is not None or self._client is not None:
            self.disconnect()
        self.last_connect = dict(host=host, port=port, name=name, requested_seat=requested_seat, role=role,
                                 password=password)

        self._client = BridgeClient(self, app_version=APP_VERSION, password=password)
        self._client.connected.connect(self._on_connected_to_server)
        self._client.disconnected.connect(self._on_disconnected_from_server)
        self._client.connection_failed.connect(self._on_connection_failed)
        self._client.message_received.connect(self._on_message_received)
        self._client.seat_map_changed.connect(self.seat_map_changed)
        self._client.seat_map_changed.connect(self._people_from_map)
        self._client.game_starting.connect(self.game_starting)
        self._client.seat_request_rejected.connect(self.seat_request_rejected)

        self._my_name = name
        self._client_role = role
        return self._client.connect_to_server(host, port, name,
                                              requested_seat=requested_seat,
                                              role=role)

    def _on_connected_to_server(self, server_name: str, my_seat: str, partner_seat: str, role: str):
        logger.info(f"_on_connected_to_server: received my_seat={my_seat}, partner_seat={partner_seat}, role={role}")
        self._role = NetworkRole.CLIENT
        self._my_seat = Seat.from_char(my_seat)
        self._partner_seat = Seat.from_char(partner_seat)
        self._client_role = role
        logger.info(f"_on_connected_to_server: set _my_seat={self._my_seat}, _partner_seat={self._partner_seat}, _client_role={self._client_role}")

        host_char = (self._client.host_seat_char or "").upper() if self._client else ""
        try:
            host_seat = Seat.from_char(host_char) if host_char else None
        except Exception:
            host_seat = None
        self._remote_seats = [host_seat] if host_seat is not None else [self._partner_seat]
        logger.info(f"_on_connected_to_server: remote_seats={self._remote_seats}")
        if getattr(self, "_people", None):
            self._people_from_map(self._people)

        logger.info(f"Connected to '{server_name}' as {my_seat}, partner {partner_seat}, role {role}")
        self.connection_established.emit("client", my_seat, partner_seat, role)

    def _on_disconnected_from_server(self):
        logger.info("Disconnected from server")
        self.connection_lost.emit("Disconnected from server")
        self._cleanup()

    def _on_connection_failed(self, reason: str):
        logger.warning(f"Connection failed: {reason}")
        self.error_occurred.emit(reason)
        self._cleanup()

    def server_port(self) -> int:
        if self._server is not None and getattr(self._server, "_server", None) is not None:
            return self._server._server.serverPort()
        return 0

    def current_seat_map(self) -> dict:
        if self._server is not None:
            return self._server.seat_map()
        return {}

    def host_seat_char(self) -> str:
        if self._role == NetworkRole.SERVER and self._my_seat is not None:
            return self._my_seat.to_char()
        if self._client is not None:
            return self._client.host_seat_char
        return ""

    def start_game(self):
        if self._role == NetworkRole.SERVER and self._server is not None:
            self._server.broadcast_game_start()

    def request_seat(self, seat_char: str) -> bool:
        if self._client is not None:
            return self._client.request_seat(seat_char)
        return False

    def disconnect(self):
        if self._server is not None:
            if getattr(self, "_matchmaker", None):
                self._matchmaker.stop()
                self._matchmaker = None
            self._server.stop()
            self._server = None

        if self._client is not None:
            self._client.disconnect_from_server()
            self._client = None

        self._cleanup()

    def _cleanup(self):
        self._role = None
        self._my_seat = None
        self._partner_seat = None
        self._current_board = None
        self._client_role = "partner"
        self._remote_seats = []

    def _on_error(self, error: str):
        logger.error(f"Network error: {error}")
        self.error_occurred.emit(error)

    def _on_message_received(self, message: NetworkMessage):
        logger.debug(f"Message received: {message.type.value}")

        if message.type == MessageType.DEAL_START:
            self._handle_deal_start(message)
        elif message.type == MessageType.BID_MADE:
            self._handle_bid_made(message)
        elif message.type == MessageType.CARD_PLAYED:
            self._handle_card_played(message)
        elif message.type == MessageType.TRICK_COMPLETE:
            self._handle_trick_complete(message)
        elif message.type == MessageType.TRICK_CLEAR:
            self._handle_trick_clear(message)
        elif message.type == MessageType.BOARD_COMPLETE:
            self._handle_board_complete(message)
        elif message.type == MessageType.CLOSED_ROOM_INGESTED:
            self._handle_closed_room_ingested(message)
        elif message.type == MessageType.NEXT_BOARD_VOTE:
            if self._role == NetworkRole.SERVER:
                self.next_board_voted.emit(str(message.payload.get("seat", "")))
        elif message.type == MessageType.CLAIM_MADE:
            self.claim_received.emit(dict(message.payload))
        elif message.type == MessageType.NEXT_BOARD_VOTES:
            if self._role == NetworkRole.CLIENT:
                self.next_board_votes.emit(list(message.payload.get("ready") or []),
                                           list(message.payload.get("waiting") or []))

    def send_next_board_vote(self) -> bool:
        if self._client is None or self._my_seat is None:
            return False
        return self._client.send_message(NetworkMessage(type=MessageType.NEXT_BOARD_VOTE,
                                                        payload={"seat": self._my_seat.to_char()}))

    def broadcast_next_board_votes(self, ready, waiting) -> bool:
        if self._server is None:
            return False
        return self._server.send_message(NetworkMessage(type=MessageType.NEXT_BOARD_VOTES,
                                                        payload={"ready": list(ready), "waiting": list(waiting)}))

    def broadcast_claim(self, declarer_tricks: int, defense_tricks: int) -> bool:
        msg = NetworkMessage(type=MessageType.CLAIM_MADE,
                             payload={"declarer_tricks": int(declarer_tricks), "defense_tricks": int(defense_tricks),
                                      "by": self._my_seat.to_char() if self._my_seat is not None else ""})
        if self._server is not None:
            return self._server.send_message(msg)
        if self._client is not None:
            return self._client.send_message(msg)
        return False

    def seat_names(self) -> dict:
        if self._server is not None:
            return {c: n for c, n in self._server.seat_map().items() if n and n != "(computer)"}
        return dict(getattr(self, "_people", {}))

    def _people_from_map(self, seats: dict):
        people = {c: n for c, n in (seats or {}).items() if n and n != "(computer)"}
        self._people = people
        if self._role == NetworkRole.CLIENT and self._my_seat is not None:
            mine = self._my_seat.to_char()
            self._remote_seats = [Seat.from_char(c) for c in people if c != mine]

    def human_seats(self) -> dict:
        if self._server is None:
            return {}
        smap = self._server.seat_map()
        out = {}
        if self._my_seat is not None:
            out[self._my_seat.to_char()] = self._my_name or smap.get(self._my_seat.to_char()) or "Host"
        for seat in self._server.client_seats:
            out[seat.to_char()] = smap.get(seat.to_char()) or seat.to_char()
        return out

    def _handle_deal_start(self, message: NetworkMessage):
        payload = message.payload

        if payload.get("reveal_dummy"):
            dummy_seat = Seat.from_char(payload["dummy_seat"])
            dummy_hand = Hand.from_dict(payload["dummy_hand"])
            self.dummy_revealed.emit(dummy_seat, dummy_hand)
            return

        board = BoardState.from_dict(payload)
        self._current_board = board
        self.deal_received.emit(board)

    def _handle_bid_made(self, message: NetworkMessage):
        payload = message.payload
        bidder = payload.get("bidder")
        bid = Bid.from_dict(payload.get("bid", {}))
        self.remote_bid_received.emit(bidder, bid)

    def _handle_card_played(self, message: NetworkMessage):
        payload = message.payload
        player = payload.get("player")
        card = Card.from_dict(payload.get("card", {}))
        self.remote_card_received.emit(player, card)

    def _handle_trick_complete(self, message: NetworkMessage):
        payload = message.payload
        winner = payload.get("winner")
        declarer_tricks = payload.get("declarer_tricks", 0)
        defense_tricks = payload.get("defense_tricks", 0)
        self.trick_completed.emit(winner, declarer_tricks, defense_tricks)

    def _handle_board_complete(self, message: NetworkMessage):
        self.board_completed.emit(message.payload)

    def _handle_trick_clear(self, message: NetworkMessage):
        logger.debug("Received trick clear from remote player")
        self.trick_clear_received.emit()

    def _handle_closed_room_ingested(self, message: NetworkMessage):
        try:
            run_data = message.payload.get("board_run") or {}
            run = BenBoardRun.from_dict(run_data)
            self.closed_room_ingested.emit(run)
        except Exception as ex:
            logger.warning(f"Failed to deserialize closed-room run: {ex}")

    def _send_message(self, message: NetworkMessage) -> bool:
        if self._role == NetworkRole.SERVER and self._server:
            return self._server.send_message(message)
        elif self._role == NetworkRole.CLIENT and self._client:
            return self._client.send_message(message)
        return False

    def broadcast_deal(self, board: BoardState):
        if self._role != NetworkRole.SERVER:
            logger.warning("Only server can broadcast deals")
            return

        self._current_board = board

        hands_dict = {
            seat.to_char(): board.hands[seat].to_dict(hidden=False)
            for seat in board.hands
        }
        try:
            seats = list(self._server.client_seats) if self._server else []
            print(f"[host broadcast_deal] connected guest seats: "
                  f"{[s.to_char() for s in seats]}", flush=True)
            for k, v in hands_dict.items():
                n = len(v.get('cards') or [])
                print(f"  pre-mask hand[{k}]: {n} cards", flush=True)
        except Exception as ex:
            print(f"[host broadcast_deal] diagnostic failed: {ex}", flush=True)

        message = make_deal_start(
            board_number=board.board_number,
            dealer=board.dealer.to_char(),
            vulnerability=board.vulnerability.value,
            hands=hands_dict,
            sequence=self._server.get_next_sequence()
        )
        self._send_message(message)

    def broadcast_dummy_reveal(self, dummy_seat: Seat, dummy_hand: 'Hand'):
        from .protocol import NetworkMessage, MessageType
        message = NetworkMessage(
            type=MessageType.DEAL_START,
            payload={
                "reveal_dummy": True,
                "dummy_seat": dummy_seat.to_char(),
                "dummy_hand": dummy_hand.to_dict(hidden=False),
            }
        )
        self._send_message(message)

    def broadcast_bid(self, seat: Seat, bid: Bid):
        message = make_bid_made(
            bidder=seat.to_char(),
            bid=bid.to_dict(),
        )
        self._send_message(message)

    def broadcast_card(self, seat: Seat, card: Card):
        message = make_card_played(
            player=seat.to_char(),
            card=card.to_dict(),
        )
        self._send_message(message)

    def broadcast_trick_complete(self, winner: Seat, declarer_tricks: int, defense_tricks: int):
        message = make_trick_complete(
            winner=winner.to_char(),
            trick_cards=[],
            declarer_tricks=declarer_tricks,
            defense_tricks=defense_tricks,
        )
        self._send_message(message)

    def broadcast_board_complete(self, contract_dict: dict, declarer_tricks: int,
                                  ns_score: int, ew_score: int):
        message = make_board_complete(
            contract=contract_dict,
            declarer_tricks=declarer_tricks,
            ns_score=ns_score,
            ew_score=ew_score,
        )
        self._send_message(message)

    def broadcast_trick_clear(self):
        message = make_trick_clear()
        self._send_message(message)

    def broadcast_closed_room_ingested(self, run: BenBoardRun):
        if self._role != NetworkRole.SERVER:
            logger.warning("Only server can broadcast closed_room_ingested")
            return
        message = make_closed_room_ingested(
            run.to_dict(),
            sequence=self._server.get_next_sequence(),
        )
        self._send_message(message)

    def get_player_type_for_seat(self, seat: Seat) -> PlayerType:
        if not self.is_active:
            return PlayerType.COMPUTER

        if self.is_my_seat(seat):
            return PlayerType.HUMAN
        elif self.is_remote_seat(seat):
            return PlayerType.EXTERNAL
        else:
            return PlayerType.COMPUTER

    def configure_players_for_network(self, players: dict) -> dict:
        if not self.is_active:
            return players

        for seat, player in players.items():
            player.player_type = self.get_player_type_for_seat(seat)

        return players
