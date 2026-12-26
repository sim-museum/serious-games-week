#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, "/home/user/sgw/MON/pokerIQ")
from network import protocol as P

out = []


def msg(name, m):
    out.append({"k": "msg", "name": name, "line": m.to_json()})


msg("connect_request", P.make_connect_request("Ünï \"q\"", "abc123", "ff"))
msg("connect_request_empty", P.make_connect_request("", "", ""))
msg("connect_accept", P.make_connect_accept("1a2b3c4d", "Table ♥"))
msg("reject_full", P.make_connect_reject("Table is full.", "full"))
msg("reject_nocode", P.make_connect_reject("x"))
msg("hand_analysis", P.make_hand_analysis([{"player": "A", "seat": 1, "text": "é\n"}], 7))
msg("tom_advice", P.make_tom_advice("Raise 3x", "AA, KK", 4))
msg("tom_advice_default", P.make_tom_advice("a"))
msg("seat_list", P.make_seat_list({0: "Host", 1: None, 2: "Bot", 5: "Zoë"}))
msg("seat_request", P.make_seat_request(3))
msg("seat_confirm", P.make_seat_confirm(3))
msg("hole", P.make_hole_cards(["As", "Td"]))
msg("community", P.make_community_cards(["7c", "8d", "Qh"], "Flop"))
msg("action_request_int", P.make_action_request(3, ["fold", "call", "raise"], 2, 4, 200, 3))
msg("action_request_float", P.make_action_request(3, ["check", "raise"], 0.0, 2.5, 198.25, 1e16))
msg("action_request_tiny", P.make_action_request(0, ["check"], 1e-5, 0.1 + 0.2, 123456789.0, 1e22))
msg("player_action", P.make_player_action("raise", 12.5))
msg("player_action_default", P.make_player_action("fold"))
msg("action_broadcast", P.make_action_broadcast(2, "Loose Bruce", "check", 0, 10))
msg("action_broadcast_f", P.make_action_broadcast(3, "Gus", "call", 0.0, 5))
msg("hand_start", P.make_hand_start(1, 0, (1, 2), {0: 200, 1: 199, 2: 198, 3: 200, 4: 200, 5: 200}))
msg("hand_end", P.make_hand_end([2], 10, {0: ["Qc", "4d"], 2: ["Qs", "8h"]}))
msg("hand_end_summary", P.make_hand_end([1, 2], 40, {1: ["Ah", "Kd"]}, {"street_stats": {"Preflop": [["Host", 0.5, 50.0, 33.3, True, True]]}, "pot_by_street": {"Preflop": 10}}))
msg("hand_end_empty_summary", P.make_hand_end([1], 4, {}, {}))
msg("stack_update", P.make_stack_update({0: 198, "1": 198.5, 2: 0}))
msg("heartbeat", P.make_heartbeat())
msg("heartbeat_ack", P.make_heartbeat_ack())
msg("all_hole", P.make_all_hole_cards({0: ["Qc", "4d"], 3: ["Ts", "6d"]}))
msg("board_snapshot", P.make_board_snapshot("Flop", 1, ["7c", "8d", "Qh"], ["a: Folds", "b: Calls $2"]))
msg("interpretation", P.make_hand_interpretation("Hand #1\n→ text", 1, {"Host": ["God Mode"]}))
msg("interpretation_default", P.make_hand_interpretation("t"))
msg("chat", P.make_chat_message("Zoë", "hi \"there\" \\ \t"))
for t in P.MessageType:
    out.append({"k": "type", "name": t.name, "line": P.NetworkMessage(t, {"n": 1}, 3).to_json()})
out.append({"k": "types", "names": [t.name for t in P.MessageType]})

raw = [
    '{"type": "HEARTBEAT", "payload": {}, "sequence": 0}',
    '{"type":"HOLE_CARDS","payload":{"cards":["As","Kd"]},"sequence":5}\n',
    '{"type": "HOLE_CARDS"}',
    '{"type": "NOPE", "payload": {}}',
    '{"payload": {}}',
    'not json',
    '',
    '[]',
    '{"type": "CHAT_MESSAGE", "payload": {"sender": "a", "text": "\\u00e9\\ud83d\\ude00"}, "sequence": 2}',
    '{"type": "ACTION_REQUEST", "payload": {"to_call": 2.50, "pot": 1e3}, "sequence": 1.0}',
]
for r in raw:
    try:
        import contextlib
        with contextlib.redirect_stdout(sys.stderr):
            m = P.NetworkMessage.from_json(r)
    except Exception as e:
        m = None
    out.append({"k": "parse", "raw": r, "ok": m is not None, "line": m.to_json() if m else None})

for pw in ["", "  ", "abc", " abc ", "pässword", "x" * 100]:
    out.append({"k": "pw", "pw": pw, "hash": P.password_hash(pw)})
for o in out:
    print(json.dumps(o))
