#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'bridgeIQ'))

from backend import biq_rs
from backend.models import Card, Contract, Hand, Rank, Seat, Suit, Trick, Vulnerability
from backend.scoring import calculate_contract_score, diff_to_imps

fails = []
counts = {}


def check(name, inp, py, rs):
    counts[name] = counts.get(name, 0) + 1
    if py != rs and len(fails) < 20:
        fails.append(f"{name} {inp!r}: python={py!r} rust={rs!r}")
    elif py != rs:
        fails.append(None)

for level in range(1, 8):
    for suit in Suit:
        for dbl in (False, True):
            for rdbl in (False, True):
                for tricks in range(14):
                    for vul in (False, True):
                        c = Contract(level, suit, dbl, rdbl, Seat.SOUTH)
                        check('score', (level, int(suit), dbl, rdbl, tricks, vul),
                              calculate_contract_score(c, tricks, vul),
                              biq_rs.calculate_contract_score(level, int(suit), dbl, rdbl, tricks, vul))

for d in range(-8000, 8001):
    check('imps', d, diff_to_imps(d), biq_rs.diff_to_imps(d))

for v in Vulnerability:
    for s in Seat:
        check('vul', (v.value, int(s)), v.is_vulnerable(s), biq_rs.is_vulnerable(v.value, int(s)))

for sc in 'SHDCshdc':
    for rk in list('AKQJT98765432') + ['10'] + list('akqjt'):
        s = sc + rk
        check('card', s, Card.from_str(s).code52(), biq_rs.card_from_str(s))

rng = random.Random(20261130)
deck = list(range(52))
for _ in range(50000):
    rng.shuffle(deck)
    for seat in range(4):
        codes = deck[seat * 13:(seat + 1) * 13]
        h = Hand([Card.from_code52(c) for c in codes])
        pbn = h.to_pbn()
        check('to_pbn', codes, pbn, biq_rs.hand_to_pbn(codes))
        check('from_pbn', pbn, [c.code52() for c in Hand.from_pbn(pbn).cards], biq_rs.hand_from_pbn(pbn))
        check('hcp', codes, h.hcp(), biq_rs.hand_hcp(codes))
    k = rng.randrange(0, 14)
    codes = deck[:k]
    h = Hand([Card.from_code52(c) for c in codes])
    check('to_pbn', codes, h.to_pbn(), biq_rs.hand_to_pbn(codes))

for _ in range(200000):
    codes = rng.sample(range(52), 4)
    leader = rng.randrange(4)
    trump = rng.choice([None, 0, 1, 2, 3])
    t = Trick(leader=Seat(leader))
    for c in codes:
        t.add_card(Card.from_code52(c), None if trump is None else Suit(trump))
    check('trick', (codes, leader, trump), int(t.winner), biq_rs.trick_winner(codes, leader, trump))

n_fail = len(fails)
for f in fails:
    if f:
        print('FAIL', f)
print('checks:', ', '.join(f'{k} {v}' for k, v in counts.items()), f'| mismatches {n_fail}')
sys.exit(1 if n_fail else 0)
