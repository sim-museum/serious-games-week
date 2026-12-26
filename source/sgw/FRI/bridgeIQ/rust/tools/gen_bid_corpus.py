#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

os.environ['BIQ_BID_SIM'] = '0'
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'bridgeIQ'))

from backend.models import BoardState, Bid
from backend.native_bidder import NativeBiddingEngine

RANKS = 'AKQJT98765432'


def deal_pbn(rng):
    d = list(range(52))
    rng.shuffle(d)
    hands = []
    for i in range(4):
        h = d[i * 13:(i + 1) * 13]
        hands.append('.'.join(''.join(RANKS[c % 13] for c in sorted(x for x in h if x // 13 == s)) or ''
                              for s in range(4)))
    return 'N:' + ' '.join(hands)


def run_auction(engine, pbn, board_num):
    board = BoardState.from_pbn_deal(pbn, board_num)
    seat = board.dealer
    calls = []
    while not board.is_auction_complete() and len(calls) < 60:
        r = engine.get_bid(board, seat)
        b = r.action
        if r.who.startswith('NativeError'):
            calls.append(['ERR', False, r.who, ''])
            break
        board.auction.append(b)
        calls.append([b.to_str(), bool(b.alert), b.explanation, b.rule_reason])
        seat = seat.next()
    return board, calls


def main():
    system, seed, n, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    env = {k: v for k, v in sorted(os.environ.items()) if k.startswith('BIQ_')}
    engine = NativeBiddingEngine(system=system)
    rng = random.Random(seed)
    with open(out, 'w') as f:
        for i in range(n):
            board_num = i % 16 + 1
            pbn = deal_pbn(rng)
            board, calls = run_auction(engine, pbn, board_num)
            f.write(json.dumps({'system': system, 'seed': seed, 'i': i, 'board': board_num, 'pbn': pbn,
                                'dealer': board.dealer.to_char(), 'vul': board.vulnerability.value,
                                'calls': calls, 'env': env}, ensure_ascii=False) + '\n')


if __name__ == '__main__':
    main()
