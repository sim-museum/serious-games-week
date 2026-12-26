# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

sys.path.insert(0, os.getcwd())
from PyQt6.QtCore import QCoreApplication, QTimer

from backend.models import Bid, Card, Contract, Hand, Seat, Suit, Vulnerability
from backend.scoring import calculate_contract_score
from network.protocol import (MessageType, NetworkMessage, make_bid_made, make_card_played, make_deal_start,
                              make_state_request)

CH = "NESW"


def bid_text(b):
    if b.is_pass:
        return "PASS"
    if b.is_double:
        return "X"
    if b.is_redouble:
        return "XX"
    return "%d%s" % (b.level, "NT" if b.suit == Suit.NOTRUMP else b.suit.to_char())


def card_text(c):
    return c.suit.to_char() + c.rank.to_char()


class Table:

    def __init__(self, me):
        self.me = me
        self.reset()

    def reset(self):
        self.dealer = 0
        self.vul = Vulnerability.NONE
        self.hands = {}
        self.auction = []
        self.contract = None
        self.declarer = None
        self.tricks = []
        self.cur = []
        self.leader = None
        self.plays = []
        self.dummy_known = False
        self.dealt = False

    def to_act(self):
        if self.contract is None:
            return (self.dealer + len(self.auction)) % 4
        return (self.leader + len(self.cur)) % 4

    def phase(self):
        if not self.dealt:
            return "none"
        if self.contract is None and not self._auction_over():
            return "bidding"
        if self.contract is None:
            return "passed"
        return "done" if len(self.tricks) == 13 else "play"

    def _auction_over(self):
        a = self.auction
        if len(a) >= 4 and all(b.is_pass for b in a[:4]) and len(a) == 4:
            return True
        return len(a) >= 4 and all(b.is_pass for b in a[-3:]) and any(not b.is_pass for b in a)

    def call(self, bid):
        self.auction.append(bid)
        if self._auction_over():
            real = [i for i, b in enumerate(self.auction) if not (b.is_pass or b.is_double or b.is_redouble)]
            if not real:
                return
            last = real[-1]
            hb = self.auction[last]
            side = (self.dealer + last) % 2
            first = next(i for i in real if (self.dealer + i) % 2 == side and self.auction[i].suit == hb.suit)
            self.declarer = (self.dealer + first) % 4
            tail = self.auction[last + 1:]
            self.contract = Contract(level=hb.level, suit=hb.suit, doubled=any(b.is_double for b in tail) and not any(b.is_redouble for b in tail),
                                     redoubled=any(b.is_redouble for b in tail), declarer=Seat(self.declarer))
            self.leader = (self.declarer + 1) % 4

    def controller(self):
        s = self.to_act()
        return self.declarer if (self.contract is not None and s == (self.declarer + 2) % 4) else s

    def legal(self, seat):
        hand = self.hands.get(seat, [])
        if self.cur:
            led = self.cur[0].suit
            follow = [c for c in hand if c.suit == led]
            if follow:
                return follow
        return list(hand)

    def play(self, seat, card):
        assert seat == self.to_act(), "out of turn"
        if seat in self.hands:
            self.hands[seat] = [c for c in self.hands[seat] if not (c.suit == card.suit and c.rank == card.rank)]
        self.cur.append(card)
        self.plays.append((seat, card))
        if len(self.cur) == 4:
            trump = self.contract.suit
            led = self.cur[0].suit
            best = 0
            for i, c in enumerate(self.cur):
                b = self.cur[best]
                if c.suit == b.suit and c.rank < b.rank:
                    best = i
                elif c.suit != b.suit and c.suit == trump and trump != Suit.NOTRUMP:
                    best = i
            winner = (self.leader + best) % 4
            self.tricks.append((self.leader, list(self.cur)))
            self.cur = []
            self.leader = winner

    def result(self):
        decl = self.declarer
        tricks = sum(1 for lead, cards in self.tricks if self._winner(lead, cards) % 2 == decl % 2)
        vulnerable = self.vul.is_vulnerable(Seat(decl))
        s = calculate_contract_score(self.contract, tricks, vulnerable)
        ns = s if decl % 2 == 0 else -s
        c = self.contract
        return {
            "auction": [bid_text(b) for b in self.auction],
            "contract": "%d%s%s%s" % (c.level, c.suit.to_char(), "XX" if c.redoubled else ("X" if c.doubled else ""), CH[decl]),
            "declarer_tricks": tricks, "ns_score": ns, "ew_score": -ns,
            "plays": [[CH[s], card_text(c)] for s, c in self.plays],
        }

    def _winner(self, lead, cards):
        trump = self.contract.suit
        best = 0
        for i, c in enumerate(cards):
            b = cards[best]
            if c.suit == b.suit and c.rank < b.rank:
                best = i
            elif c.suit != b.suit and c.suit == trump and trump != Suit.NOTRUMP:
                best = i
        return (lead + best) % 4


def cheapest_call(t, first_bid):
    if first_bid and not any(not (b.is_pass or b.is_double or b.is_redouble) for b in t.auction):
        return Bid(level=1, suit=Suit.CLUBS)
    return Bid(is_pass=True)


def emit(t):
    print("RESULT " + json.dumps(t.result()), flush=True)

def run_guest(host, port, seat_ch, name, first_bid, multi=False, idx=0):
    from network.client import BridgeClient
    app = QCoreApplication(sys.argv)
    me = CH.index(seat_ch)
    t = Table(me)
    client = BridgeClient()
    state = {"done": False, "first": first_bid}

    def act():
        if state["done"]:
            return
        ph = t.phase()
        if ph == "bidding" and t.to_act() == me:
            b = cheapest_call(t, state["first"])
            t.call(b)
            client.send_message(make_bid_made(CH[me], b.to_dict()))
            return act()
        if ph == "play" and t.controller() == me:
            seat = t.to_act()
            if seat not in t.hands or not t.hands[seat]:
                return
            c = t.legal(seat)[0]
            t.play(seat, c)
            client.send_message(make_card_played(CH[seat], c.to_dict()))
            return act()
        if ph in ("done", "passed") and not state["done"]:
            state["done"] = True
            if multi:
                res = t.result() if ph == "done" else {"contract": None}
                res["board"] = t.board
                print("BOARD " + json.dumps(res), flush=True)
                client.send_message(NetworkMessage(type=MessageType.NEXT_BOARD_VOTE, payload={"seat": CH[me]}))
                return
            if ph == "done":
                emit(t)
            QTimer.singleShot(500, app.quit)

    def on_message(m):
        p = m.payload
        if m.type == MessageType.DEAL_START:
            if p.get("reveal_dummy"):
                d = CH.index(p["dummy_seat"])
                t.hands[d] = [Card.from_dict(c) for c in p["dummy_hand"]["cards"]]
                t.dummy_known = True
            else:
                t.reset()
                t.dealt = True
                t.board = p.get("board_number", 0)
                state["done"] = False
                state["first"] = (t.board % 4 == idx) if multi else first_bid
                t.dealer = CH.index(p["dealer"])
                t.vul = {"None": Vulnerability.NONE, "N-S": Vulnerability.NS, "E-W": Vulnerability.EW, "Both": Vulnerability.BOTH}[p["vulnerability"]]
                for k, h in p["hands"].items():
                    if "cards" in h:
                        t.hands[CH.index(k)] = [Card.from_dict(c) for c in h["cards"]]
                assert set(t.hands) == {me}, "this guest was sent a hand that is not its own: %s" % sorted(t.hands)
        elif m.type == MessageType.BID_MADE:
            t.call(Bid.from_dict(p["bid"]))
        elif m.type == MessageType.CARD_PLAYED:
            t.play(CH.index(p["player"]), Card.from_dict(p["card"]))
        act()

    client.message_received.connect(on_message)
    client.connection_failed.connect(lambda r: (print("FAILED " + r, flush=True), app.exit(3)))
    client.disconnected.connect(lambda: (print("DISCONNECTED", flush=True), app.quit()))
    client.connect_to_server(host, int(port), name, requested_seat=seat_ch)
    QTimer.singleShot(4 * 3600 * 1000 if multi else 180000, lambda: (print("TIMEOUT", flush=True), app.exit(2)))
    return app.exec()

def run_host(guest_ch):
    from network.server import BridgeServer
    app = QCoreApplication(sys.argv)
    guest = CH.index(guest_ch)
    host_seat = 2
    t = Table(host_seat)
    server = BridgeServer()
    if not server.start(port=0, name="PyHost", seat=Seat.SOUTH, address="127.0.0.1"):
        print("FAILED start", flush=True)
        return 4
    print("PORT %d" % server._server.serverPort(), flush=True)
    state = {"dealt": False, "dummy_sent": False, "done": False}

    def broadcast(msg):
        server.send_message(msg)

    def deal():
        rng = random.Random(4242)
        deck = [Card(suit=Suit(s), rank=r) for s in range(4) for r in range(13)]
        rng.shuffle(deck)
        t.reset()
        t.dealt = True
        t.dealer = 0
        t.vul = Vulnerability.NONE
        hands = {}
        for i in range(4):
            hands[i] = sorted(deck[i * 13:(i + 1) * 13], key=lambda c: (c.suit, c.rank))
            t.hands[i] = list(hands[i])
        server.broadcast_game_start()
        broadcast(make_deal_start(1, "N", "None", {CH[i]: Hand(cards=hands[i]).to_dict() for i in range(4)}))
        state["dealt"] = True

    def step():
        if state["done"] or not state["dealt"]:
            return
        ph = t.phase()
        if ph in ("done", "passed"):
            state["done"] = True
            if ph == "done":
                emit(t)
            QTimer.singleShot(600, app.quit)
            return
        if ph == "bidding":
            s = t.to_act()
            if s == guest:
                return
            b = Bid(level=1, suit=Suit.NOTRUMP) if (s == 0 and not t.auction) else Bid(is_pass=True)
            t.call(b)
            broadcast(make_bid_made(CH[s], b.to_dict()))
            return step()
        if ph == "play":
            if t.controller() == guest:
                return
            s = t.to_act()
            c = t.legal(s)[0]
            t.play(s, c)
            broadcast(make_card_played(CH[s], c.to_dict()))
            reveal()
            return step()

    def reveal():
        if state["dummy_sent"] or len(t.plays) < 1:
            return
        d = (t.declarer + 2) % 4
        state["dummy_sent"] = True
        broadcast(NetworkMessage(type=MessageType.DEAL_START, payload={"reveal_dummy": True, "dummy_seat": CH[d], "dummy_hand": Hand(cards=t.hands[d] + [c for s, c in t.plays if s == d]).to_dict()}))

    def on_message(m):
        p = m.payload
        if m.type == MessageType.BID_MADE:
            t.call(Bid.from_dict(p["bid"]))
        elif m.type == MessageType.CARD_PLAYED:
            t.play(CH.index(p["player"]), Card.from_dict(p["card"]))
            reveal()
        step()

    def on_seats(seats):
        if not state["dealt"] and seats.get(guest_ch) and seats.get(guest_ch) != "(computer)":
            QTimer.singleShot(300, lambda: (deal(), step()))

    server.message_received.connect(on_message)
    server.seat_map_changed.connect(on_seats)
    QTimer.singleShot(180000, lambda: (print("TIMEOUT", flush=True), app.exit(2)))
    code = app.exec()
    server.stop()
    return code


if __name__ == "__main__":
    mode = sys.argv[1]
    if mode == "guest":
        rc = run_guest(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], sys.argv[6] == "1")
    elif mode == "guestmulti":
        rc = run_guest(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5], False, multi=True, idx=int(sys.argv[6]))
    else:
        rc = run_host(sys.argv[2])
    sys.stdout.flush()
    os._exit(rc or 0)
