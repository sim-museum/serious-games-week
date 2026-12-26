# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
from dataclasses import dataclass, field
from enum import Enum, auto
from typing import Any, Dict, Optional


class MessageType(Enum):
    CONNECT_REQUEST = "connect_request"
    CONNECT_ACCEPT = "connect_accept"
    CONNECT_REJECT = "connect_reject"
    DISCONNECT = "disconnect"

    HEARTBEAT = "heartbeat"
    HEARTBEAT_ACK = "heartbeat_ack"

    SEAT_LIST = "seat_list"
    SEAT_REQUEST = "seat_request"
    GAME_START = "game_start"

    DEAL_START = "deal_start"

    BID_MADE = "bid_made"

    CARD_PLAYED = "card_played"
    TRICK_COMPLETE = "trick_complete"
    TRICK_CLEAR = "trick_clear"
    BOARD_COMPLETE = "board_complete"

    CLOSED_ROOM_INGESTED = "closed_room_ingested"

    STATE_REQUEST = "state_request"
    STATE_RESPONSE = "state_response"

    CHAT_MESSAGE = "chat_message"

    NEXT_BOARD_VOTE = "next_board_vote"
    NEXT_BOARD_VOTES = "next_board_votes"
    CLAIM_MADE = "claim_made"


class NetworkRole(Enum):
    SERVER = auto()
    CLIENT = auto()


@dataclass
class NetworkMessage:
    type: MessageType
    payload: Dict[str, Any] = field(default_factory=dict)
    sequence: int = 0

    def to_json(self) -> str:
        data = {
            "type": self.type.value,
            "payload": self.payload,
            "sequence": self.sequence,
        }
        return json.dumps(data) + "\n"

    def to_bytes(self) -> bytes:
        return self.to_json().encode('utf-8')

    @classmethod
    def from_json(cls, json_str: str) -> 'NetworkMessage':
        data = json.loads(json_str.strip())
        return cls(
            type=MessageType(data["type"]),
            payload=data.get("payload", {}),
            sequence=data.get("sequence", 0),
        )

    @classmethod
    def from_bytes(cls, data: bytes) -> 'NetworkMessage':
        return cls.from_json(data.decode('utf-8'))

def password_hash(password: str) -> str:
    import hashlib
    p = (password or "").strip()
    return hashlib.sha256(p.encode()).hexdigest() if p else ""


def make_connect_request(player_name: str, requested_seat: str = "",
                          role: str = "partner",
                          app_version: str = "", pw: str = "") -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.CONNECT_REQUEST,
        payload={
            "player_name": player_name,
            "requested_seat": requested_seat,
            "role": role,
            "app_version": app_version,
            "pw": pw,
        }
    )


def make_connect_accept(
    server_name: str,
    server_seat: str,
    client_seat: str,
    client_partner_seat: str,
    role: str = "partner"
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.CONNECT_ACCEPT,
        payload={
            "server_name": server_name,
            "server_seat": server_seat,
            "client_seat": client_seat,
            "client_partner_seat": client_partner_seat,
            "role": role,
        }
    )


def make_connect_reject(reason: str, free_seats: Optional[list] = None,
                         code: str = "") -> NetworkMessage:
    payload = {"reason": reason}
    if free_seats is not None:
        payload["free_seats"] = list(free_seats)
    if code:
        payload["code"] = code
    return NetworkMessage(
        type=MessageType.CONNECT_REJECT,
        payload=payload,
    )


def make_seat_list(seats: Dict[str, Optional[str]],
                    host_seat: str = "") -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.SEAT_LIST,
        payload={
            "seats": dict(seats),
            "host_seat": host_seat,
        },
    )


def make_seat_request(seat: str) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.SEAT_REQUEST,
        payload={"requested_seat": (seat or "").upper()},
    )


def make_game_start() -> NetworkMessage:
    return NetworkMessage(type=MessageType.GAME_START)


def make_disconnect(reason: str = "") -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.DISCONNECT,
        payload={"reason": reason}
    )


def make_heartbeat() -> NetworkMessage:
    return NetworkMessage(type=MessageType.HEARTBEAT)


def make_heartbeat_ack() -> NetworkMessage:
    return NetworkMessage(type=MessageType.HEARTBEAT_ACK)

def make_deal_start(
    board_number: int,
    dealer: str,
    vulnerability: str,
    hands: Dict[str, Any],
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.DEAL_START,
        payload={
            "board_number": board_number,
            "dealer": dealer,
            "vulnerability": vulnerability,
            "hands": hands,
        },
        sequence=sequence
    )


def make_bid_made(
    bidder: str,
    bid: Dict[str, Any],
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.BID_MADE,
        payload={
            "bidder": bidder,
            "bid": bid,
        },
        sequence=sequence
    )


def make_card_played(
    player: str,
    card: Dict[str, Any],
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.CARD_PLAYED,
        payload={
            "player": player,
            "card": card,
        },
        sequence=sequence
    )


def make_trick_complete(
    winner: str,
    trick_cards: list,
    declarer_tricks: int,
    defense_tricks: int,
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.TRICK_COMPLETE,
        payload={
            "winner": winner,
            "trick_cards": trick_cards,
            "declarer_tricks": declarer_tricks,
            "defense_tricks": defense_tricks,
        },
        sequence=sequence
    )


def make_trick_clear(sequence: int = 0) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.TRICK_CLEAR,
        payload={},
        sequence=sequence
    )


def make_board_complete(
    contract: Dict[str, Any],
    declarer_tricks: int,
    ns_score: int,
    ew_score: int,
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.BOARD_COMPLETE,
        payload={
            "contract": contract,
            "declarer_tricks": declarer_tricks,
            "ns_score": ns_score,
            "ew_score": ew_score,
        },
        sequence=sequence
    )


def make_closed_room_ingested(board_run: Dict[str, Any], sequence: int = 0) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.CLOSED_ROOM_INGESTED,
        payload={"board_run": board_run},
        sequence=sequence,
    )


def make_state_request() -> NetworkMessage:
    return NetworkMessage(type=MessageType.STATE_REQUEST)


def make_state_response(
    board_state: Dict[str, Any],
    sequence: int = 0
) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.STATE_RESPONSE,
        payload={"board_state": board_state},
        sequence=sequence
    )


def make_chat_message(sender: str, message: str) -> NetworkMessage:
    return NetworkMessage(
        type=MessageType.CHAT_MESSAGE,
        payload={"sender": sender, "message": message}
    )

DEFAULT_PORT = 7777
HEARTBEAT_INTERVAL_MS = 5000
HEARTBEAT_TIMEOUT_MS = 60000
CONNECTION_TIMEOUT_MS = 10000
