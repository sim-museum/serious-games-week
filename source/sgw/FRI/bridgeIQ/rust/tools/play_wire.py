#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""Card-play positions for the differential tests, and the BoardState wire format the Rust side reads
(rust/biq_py/src/wire.rs).

    from play_wire import board_to_wire, play_positions
    for board, info in play_positions(paths, per_file=500, seed=1):     # mid-play BoardStates
        rust_result = biq_rs.something(board_to_wire(board), ...)

play_positions: each corpus deal with its recorded auction and final contract (passed-out deals skipped), then a
random LEGAL play (follow suit when able) from the opening lead (declarer's left) to a random point, 0..51 cards:
board.hands lose the played cards (as in the app), completed tricks carry their winner, the trick in progress is
board.current_trick (None between tricks), declarer_tricks / defense_tricks count the completed tricks.
info = {"system", "original_hands", "seed", "i", "played"}.

    play_wire.py --check [CORPUS...]     round-trips positions through Rust (biq_rs.board_roundtrip): exit 0 if equal
"""
import copy
import io
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)

from backend.models import Bid, BoardState, Contract, Hand, Seat, Suit, Trick, Vulnerability

CORPUS_DIR = os.path.join(HERE, '..', 'corpus', 'bid')


def bid_wire(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def trick_wire(t):
    return (int(t.leader), [c.code52() for c in t.cards], None if t.winner is None else int(t.winner))


def board_to_wire(board):
    c = board.contract
    return {
        "board_number": board.board_number,
        "dealer": int(board.dealer),
        "vul": None if board.vulnerability is None else board.vulnerability.value,
        "hands": [None if board.hands.get(s) is None else [x.code52() for x in board.hands[s].cards] for s in Seat],
        "auction": [bid_wire(b) for b in board.auction],
        "contract": None if c is None else (c.level, int(c.suit), bool(c.doubled), bool(c.redoubled), int(c.declarer)),
        "tricks": [trick_wire(t) for t in board.tricks],
        "current": None if board.current_trick is None else trick_wire(board.current_trick),
        "declarer_tricks": board.declarer_tricks,
        "defense_tricks": board.defense_tricks,
    }


def contract_of(auction, dealer):
    last, dbl, rdbl = None, False, False
    for i, b in enumerate(auction):
        if b.is_double:
            dbl, rdbl = True, False
        elif b.is_redouble:
            rdbl = True
        elif not b.is_pass:
            last, dbl, rdbl = (i, b), False, False
    if last is None:
        return None
    i, b = last
    side = (int(dealer) + i) % 2
    first = next(j for j, x in enumerate(auction)
                 if not x.is_pass and not x.is_double and not x.is_redouble and x.suit == b.suit
                 and (int(dealer) + j) % 2 == side)
    return Contract(level=b.level, suit=b.suit, doubled=dbl and not rdbl, redoubled=rdbl,
                    declarer=Seat((int(dealer) + first) % 4))


def records(path, limit):
    data = subprocess.run(['zstd', '-dc', path], capture_output=True, check=True).stdout.decode('utf-8')
    for n, line in enumerate(io.StringIO(data)):
        if limit and n >= limit:
            break
        yield json.loads(line)


def play_positions(paths=None, per_file=200, seed=1, min_played=0):
    import glob
    paths = paths or sorted(glob.glob(os.path.join(CORPUS_DIR, '*_1.jsonl.zst')))
    rng = random.Random(seed)
    for path in paths:
        for rec in records(path, per_file):
            board = BoardState.from_pbn_deal(rec['pbn'], rec['board'])
            board.dealer, board.vulnerability = Seat.from_char(rec['dealer']), Vulnerability(rec['vul'])
            board.auction = []
            for call, alert, expl, reason in rec['calls']:
                if call == 'ERR':
                    break
                b = Bid.from_str(call)
                b.alert, b.explanation, b.rule_reason = alert, expl, reason
                board.auction.append(b)
            board.contract = contract_of(board.auction, board.dealer)
            if board.contract is None:
                continue
            original = copy.deepcopy(board.hands)
            trump = None if board.contract.suit == Suit.NOTRUMP else board.contract.suit
            decl = board.contract.declarer
            n_play = rng.randrange(min_played, 52)
            leader = decl.next()
            seat = leader
            board.current_trick = None
            for _ in range(n_play):
                if board.current_trick is None:
                    board.current_trick = Trick(leader=seat)
                hand = board.hands[seat]
                t = board.current_trick
                follow = [c for c in hand.cards if t.cards and c.suit == t.cards[0].suit]
                card = rng.choice(follow or hand.cards)
                hand.remove_card(card)
                t.add_card(card, trump)
                if t.is_complete():
                    board.tricks.append(t)
                    if t.winner in (decl, decl.partner()):
                        board.declarer_tricks += 1
                    else:
                        board.defense_tricks += 1
                    seat = t.winner
                    board.current_trick = None
                else:
                    seat = seat.next()
            yield board, {"system": rec['system'], "original_hands": original, "seed": rec.get('seed'),
                          "i": rec.get('i'), "played": n_play, "to_play": seat}


def main():
    if '--check' not in sys.argv:
        print(__doc__)
        return 0
    from backend import biq_rs
    paths = [a for a in sys.argv[1:] if not a.startswith('--')] or None
    n = bad = 0
    for board, _info in play_positions(paths, per_file=300, seed=7):
        w = board_to_wire(board)
        back = biq_rs.board_roundtrip(w)
        norm = lambda d: json.loads(json.dumps(d))
        n += 1
        if norm(back) != norm(w):
            bad += 1
            if bad <= 3:
                print('DIFF', json.dumps(norm(w))[:300], '\n     ', json.dumps(norm(back))[:300])
    print(f'positions {n}, round-trip differences {bad}')
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
