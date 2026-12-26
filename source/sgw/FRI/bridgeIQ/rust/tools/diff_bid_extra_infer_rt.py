#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, records
from backend import auction_inference as AI, reason_text as RT, side_systems
from backend.bidding_systems import get_system
from backend.models import Bid, BoardState, Card, Hand, Seat, Suit, Trick, Vulnerability
from backend.native_bidder import evaluate_hand, parse_auction

BACKEND_DIR = os.path.dirname(os.path.abspath(AI.__file__))
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']
PARTS = ['infer', 'adapters', 'play', 'explain', 'rt']
_SYS = {}


def sysobj(n):
    if n is None:
        return None
    if n not in _SYS:
        _SYS[n] = get_system(n)
    return _SYS[n]


def bidw(b):
    return [b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble, bool(b.alert),
            b.explanation, b.rule_reason]


def mk(call, alert=False, expl='', reason=''):
    b = Bid.from_str(call)
    b.alert, b.explanation, b.rule_reason = alert, expl, reason
    return b


def py_cons(cons):
    return [[cons[s].hcp_min, cons[s].hcp_max, [[k, lo, hi] for k, (lo, hi) in cons[s].suit_len.items()], list(cons[s].reasons)]
            for s in Seat]


class Run:

    def __init__(self, a):
        self.a = a
        self.stats = {}
        self.shown = 0

    def check(self, name, desc, py_fn, args):
        st = self.stats.setdefault(name, [0, 0, 0])
        try:
            py = ('ok', py_fn())
        except Exception as ex:
            py = ('exc', type(ex).__name__)
            st[2] += 1
        rs = biq_rs.infer_rt_call(name, json.dumps(args))
        rs = ('ok', json.loads(rs[1])) if rs[0] == 'ok' else ('exc', None)
        st[0] += 1
        if py[0] == 'ok':
            py = ('ok', json.loads(json.dumps(py[1])))
        same = py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])
        if not same:
            st[1] += 1
            if self.shown < self.a.show:
                self.shown += 1
                print(f'FAIL {name} {desc}:\n  python {py!r}\n  rust   {rs!r}')
        return same


def board_args(system_name, dealer, vul, auction, sides=None, tricks=None, current=None):
    return {'systems_dir': SYSTEMS_DIR, 'system': system_name, 'dealer': int(dealer), 'vul': vul.value,
            'auction': [bidw(b) for b in auction], 'sides': sides, 'tricks': tricks or [], 'current': current}


def py_board(dealer, vul, auction, tricks=None, current=None):
    bs = BoardState(dealer=dealer, vulnerability=vul)
    bs.auction = list(auction)
    bs.tricks = tricks or []
    bs.current_trick = current
    return bs


class Sides:
    def __init__(self, sides):
        self.sides = sides

    def __enter__(self):
        if self.sides is not None:
            side_systems.set_sides(self.sides[0], self.sides[1])

    def __exit__(self, *x):
        if self.sides is not None:
            side_systems.clear()

HCPV = (4, 3, 2, 1)


def random_play(rng, hands, dealer):
    hs = [list(h) for h in hands]
    leader = rng.randrange(4)
    ntr = rng.choice([0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 13])
    tricks, jt = [], []
    for _ in range(ntr):
        tr = []
        lead_suit = None
        for k in range(4):
            seat = (leader + k) % 4
            h = hs[seat]
            if lead_suit is None:
                c = rng.choice(h)
                lead_suit = c // 13
            else:
                follow = [x for x in h if x // 13 == lead_suit]
                c = rng.choice(follow) if follow else rng.choice(h)
            h.remove(c)
            tr.append(c)
        best = 0
        for k in range(1, 4):
            if tr[k] // 13 == lead_suit and (tr[best] // 13 != lead_suit or tr[k] % 13 < tr[best] % 13):
                best = k
        tricks.append(Trick(cards=[Card(Suit(c // 13), c % 13) for c in tr], leader=Seat(leader)))
        jt.append([leader, tr])
        if rng.random() < 0.05:
            tricks.append(Trick(cards=[], leader=Seat(rng.randrange(4))))
            jt.append([tricks[-1].leader, []])
        leader = (leader + best) % 4
    current, jc = None, None
    if ntr < 13 and rng.random() < 0.6:
        n = rng.randrange(0, 4)
        tr = []
        lead_suit = None
        for k in range(n):
            seat = (leader + k) % 4
            h = hs[seat]
            if lead_suit is None:
                c = rng.choice(h)
                lead_suit = c // 13
            else:
                follow = [x for x in h if x // 13 == lead_suit]
                c = rng.choice(follow) if follow else rng.choice(h)
            h.remove(c)
            tr.append(c)
        current = Trick(cards=[Card(Suit(c // 13), c % 13) for c in tr], leader=Seat(leader))
        jc = [leader, tr]
    return tricks, jt, current, jc

SUITS = ['C', 'D', 'H', 'S']
MAJ = ['H', 'S']
POOL = [f'{l}{s}' for l in range(1, 8) for s in SUITS + ['NT']] + ['P', 'P', 'P', 'X', 'XX']


def tpl(rng, slots, p_pass=0.12):
    out = []
    for sl in slots:
        if rng.random() < p_pass:
            out.append('P')
        else:
            out.append(rng.choice(sl))
        if rng.random() < 0.25:
            out.append('P')
    return out


def synth(rng):
    m = rng.choice(MAJ)
    o = 'H' if m == 'S' else 'S'
    mi = rng.choice(['C', 'D'])
    kind = rng.randrange(48)
    if kind < 4:
        return [rng.choice(POOL) for _ in range(rng.randrange(1, 14))]
    if kind == 4:
        return ['P'] * rng.randrange(1, 6)
    if kind == 5:
        return tpl(rng, [['1NT'], ['P', 'X', '2H', '2S'], ['2C', '2D', '2H', '2S', '3H', '3S', '4D', '4H', '4NT', '3C', '3D', '2NT', '3NT'], ['P'],
                         ['2D', '2H', '2S', '3H', '3S', '2NT', '3C', '3D', '3NT', '4H', '4S'], ['P'],
                         ['3NT', '4H', '4S', '2NT', '3H', '3S', '3C', '4NT', '3D', '2H', '2S'], ['P'], ['4H', '4S', '4NT', '5C', '3NT']][:rng.randrange(1, 10)], 0.1)
    if kind == 6:
        return tpl(rng, [[f'1{mi}'], ['P', 'X', f'1{o}'], [f'1{m}', f'1{o}', '1D', '1NT', f'2{m}'], ['P'],
                         ['1NT', '2NT', '3NT', f'2{mi}', f'3{mi}', f'1{o}', f'2{m}', f'2{o}', '2D', '2H', '3S', '4H', '4S'], ['P'],
                         ['2C', '2D', f'2{m}', f'2{o}', '2NT', '3C', '3D', '3H', '3S', '3NT', f'4{m}', '2H', '2S', f'1{o}'], ['P'],
                         [f'2{m}', f'3{m}', f'3{o}', '2NT', '3NT', '4S', '4H', '3C', '3D', '4NT'], ['P'], ['4NT', '5C', '5D', '5H', '5S', '6C']][:rng.randrange(1, 12)], 0.1)
    if kind == 7:
        return tpl(rng, [[f'1{m}'], ['P', 'X', '1NT', '2C', '2D', '2H', '2S', '1S', f'2{o}', '3C'], [f'2{m}', f'3{m}', f'4{m}', '2NT', '3NT', '3C', '3D', '4C', '4D', f'4{o}', '1NT', '2C', '2D', f'2{o}', f'1{o}', '1S', 'X', f'3{o}'], ['P'],
                         [f'3{m}', f'4{m}', '3NT', '4C', '4D', '4NT', f'3{o}', '3C', '3D', '2NT', f'4{o}', f'2{o}', '3S', '3H'], ['P'],
                         ['4NT', f'4{m}', '5C', '5D', f'5{m}', '4C', '4D', '3NT', f'6{m}', 'P'], ['P'], ['5C', '5D', '5H', '5S', '5NT', f'6{m}'], ['P'], ['5NT', '6C', '6D', f'6{m}', '7S']][:rng.randrange(1, 12)], 0.1)
    if kind == 8:
        return tpl(rng, [['2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', '4S', '4C', '4D'], ['P', 'X', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', '4S', '4C', '4D', '3NT'],
                         ['2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S', '5C', '5D', '5H', '5S', 'X', '4C'], ['P'],
                         ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S', '4NT', '5C'], ['P'], ['3NT', '4H', '4S', '4NT', '5C', '5D', '3D', '3S'], ['P'],
                         ['5C', '5D', '5H', '5S', '5NT', '6C']][:rng.randrange(1, 10)], 0.1)
    if kind == 9:
        return tpl(rng, [['1C', '1D', '1H', '1S', '1NT', '2H', '2S', '2D', '3C', '3D', '3H', '3S', '4H', '4S', '2C', '2NT'],
                         ['X', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', '4S', 'P', 'XX', '3NT'],
                         ['X', 'XX', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', '4S', 'P', '3NT', '4C', '4D'], ['P', 'X'],
                         ['X', '1S', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', '4S', 'P', '3NT', '4C', '4D', '5C'], ['P'],
                         ['X', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S', '4NT', '5C', '5D'], ['P'], ['X', '3C', '3D', '3H', '3S', '4H', '4S', '3NT', '5C', '4NT', '5H'], ['P']][:rng.randrange(1, 12)], 0.1)
    if kind == 10:
        return tpl(rng, [['1C', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT'], ['P', 'X', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D'],
                         ['1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S', 'X'], ['P'],
                         ['1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S'], ['P'],
                         ['1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S', '4NT'], ['P'], ['4NT', '5C', '5D', '5H', '5S', '5NT', '6C']][:rng.randrange(1, 10)], 0.1)
    if kind == 11:
        return ['P', 'P'] * rng.randrange(0, 2) + ['P', f'1{m}', 'P', rng.choice(['2C', '2D', f'2{m}', '1NT', '2NT', '3C']), 'P', rng.choice(['2H', '2S', '2NT', '3H', '3S', '4H', '4S', 'P', '3C'])]
    if kind == 12:
        w = rng.choice(['2D', '2H', '2S'])
        return [w, 'X', rng.choice(['2NT', '3C', '3D', '3H', 'P', 'XX', '3S']), 'P'] + [rng.choice(POOL) for _ in range(rng.randrange(0, 5))]
    if kind == 13:
        p = rng.choice(['3C', '3D', '3H', '3S', '4C', '4D', '4H', '4S'])
        return [p, 'P', rng.choice([p[0] + p[1], '5' + p[1], '3NT', '4' + p[1]]), 'P'] + [rng.choice(POOL) for _ in range(rng.randrange(0, 4))]
    if kind == 14:
        return ['1NT', rng.choice(['2C', '2D', 'X', '2H', '2S', '3C']), 'P', rng.choice(['P', '2D', '2H', '3C', 'X']), 'P', 'P'][:rng.randrange(2, 7)]
    if kind == 15:
        return [f'1{m}', 'P', f'3{m}', 'P', '4NT', 'P', rng.choice(['5C', '5D', '5H', '5S']), 'P', rng.choice(['5NT', '6C', f'6{m}']), 'P', rng.choice(['6C', '6D', '6H', '6S', '7S', '6NT'])][:rng.randrange(5, 12)]
    if kind == 16:
        return [rng.choice([f'1{m}', '1NT', '2C']), 'P', rng.choice([f'2{m}', '3C', f'3{m}', '2D']), 'P', rng.choice([f'4{m}', f'3{m}', '4C']), 'P', '4NT', 'P', rng.choice(['5C', '5D', '5H', '5S', '5NT'])]
    if kind == 17:
        a, b, c = rng.sample(SUITS, 3)
        d = [x for x in SUITS if x not in (a, b, c)][0]
        return [f'1{a}', 'P', f'1{b}', 'P', rng.choice([f'1{c}', '1NT']), 'P', rng.choice([f'2{d}', f'2{c}', '2NT', '3NT', f'2{b}']), 'P', rng.choice(POOL)]
    if kind == 18:
        return [f'1{mi}', 'P', f'1{m}', 'P', rng.choice([f'2{m}', f'2{o}', '2D', '2H', '2S']), 'P', rng.choice(['2NT', f'3{mi}', f'2{m}', '3NT', f'3{m}', '3C', '2S']), 'P', rng.choice(POOL)]
    if kind == 19:
        return [f'1{mi}', 'P', f'1{m}', 'P', '1NT', 'P', rng.choice(['2C', '2D']), 'P', rng.choice(['2H', '2S', '2NT', '3H', '3S', '3C', '3D'])]
    if kind == 20:
        return ['1NT', 'P', '2C', 'P', '2D', 'P', rng.choice(['3H', '3S', '3NT', '2NT', '4H', '4S']), 'P', rng.choice(POOL)]
    if kind == 21:
        return ['1NT', 'P', rng.choice(['2D', '2H']), 'P', rng.choice(['2H', '2S']), 'P', rng.choice(['2NT', '3NT', '3H', '3S', '4H', '4S']), 'P', rng.choice(POOL)]
    if kind == 22:
        return [f'1{m}', 'P', '2NT', 'P', rng.choice(['3C', '3D', '3H', '3S', '3NT', '4H', '4S', '4C', '4D']), 'P', rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind == 23:
        return [f'1{m}', 'P', rng.choice(['4C', '4D', f'4{o}']), 'P', rng.choice([f'4{m}', '4NT', '5C', '5D', '4C']), 'P', rng.choice(POOL)]
    if kind == 24:
        return ['2NT', 'P', rng.choice(['3C', '3D', '3H', '3S', '4D', '4H', '3NT']), 'P', rng.choice(['3D', '3H', '3S', '3NT', '4H', '4S']), 'P', rng.choice(['3NT', '4H', '4S', 'P', '3H', '3S', '4C'])]
    if kind == 25:
        return ['2C', 'P', rng.choice(['2D', '2H', '2S', '3C', '3D', '2NT']), 'P', rng.choice(['2NT', '2H', '2S', '3C', '3D', '3H', '3S', '3NT']), 'P', rng.choice(['3C', '3NT', '3H', '3S', '4H', '4S', '4C', '4NT'])]
    if kind == 26:
        return ['1C', 'P', rng.choice(['1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT']), 'P', rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind == 27:
        return [f'1{m}', rng.choice(['1S', '2C', '2D', '2H', 'X', '1NT', f'2{o}']), rng.choice([f'3{m}', f'2{m}', 'X', '3C', f'4{m}', '2NT', '3S', '3D']), 'P', rng.choice(POOL)]
    if kind == 28:
        return [rng.choice(['1C', '1D']), rng.choice(['X', '1H', '1S', '2C', '2D', '1NT']), rng.choice(['X', '1H', '1S', '2C', '2D', '2H', '2S', '1NT', '2NT', 'XX']), rng.choice(['P', '2H', '2S', 'X']), 'P', rng.choice(POOL)]
    if kind == 29:
        return [rng.choice(['1C', '1D', '1H', '1S']), rng.choice(['2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '2NT', 'X']), 'P', rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind in (40, 41):
        return [rng.choice(['1H', '1S', '1C', '1D', '1NT', '2H']), rng.choice(['X', '2C', '2D', '1S', '2H']), rng.choice(['XX', 'X', 'P']), 'P', rng.choice(['XX', '2H', 'P', 'X']), 'P', 'P']
    if kind == 30:
        return [f'1{m}', 'P', f'2{m}', 'P', rng.choice([f'3{o}', '3C', '3D', f'4{m}', '2NT', '3NT']), 'P', rng.choice(POOL)]
    if kind == 31:
        return [rng.choice([f'1{m}', '1C', '1D']), rng.choice([f'1{o}', '1D', '1H', '1S', '2C', '2D', '1NT', '2H', '2S']), 'X', 'P', rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind == 32:
        return [rng.choice(['2D', '2D', '2D', '2C', '2H', '2S']), 'P', rng.choice(['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '2D', '2S', '3NT', '3H']), 'P', rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind == 33:
        return ['1NT', 'P', '2C', 'P', rng.choice(['2H', '2S', '2D']), 'P', rng.choice(['3H', '3S', '4H', '4S', '2NT', '3NT', '3C']), 'P', rng.choice(POOL)]
    if kind in (34, 35):
        out = [rng.choice(POOL) for _ in range(rng.randrange(2, 8))]
        odd = Bid(level=rng.randrange(1, 6), suit=None)
        return out[:rng.randrange(0, len(out))] + [odd] + out[:rng.randrange(0, 3)]
    if kind == 36:
        return [rng.choice(['1C', '1D', '1H', '1S', '1NT', '2C']), 'P', Bid(level=rng.randrange(1, 5), suit=None), 'P', rng.choice(POOL)]
    if kind == 37:
        return [Bid(level=rng.randrange(1, 5), suit=None), rng.choice(POOL), 'P', rng.choice(POOL)]
    if kind == 38:
        return [rng.choice(['1C', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S']), rng.choice(POOL), rng.choice(POOL), rng.choice(POOL), rng.choice(POOL)]
    if kind == 39:
        return [rng.choice(['2NT', '3NT', '4C', '4D', '4H', '4S', '4NT', '5C', '5D', '6C', '7NT', '3C', '3D']), rng.choice(POOL), rng.choice(POOL), 'P']
    return [rng.choice(POOL) for _ in range(rng.randrange(1, 10))]


def stream(paths, per_file, rng, parts):
    for rec in records(paths, per_file):
        name = rec['system']
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        hands = [[c.code52() for c in Hand.from_pbn(h).cards] for h in rec['pbn'][2:].split(' ')]
        auction = []
        calls = [c for c in rec['calls']]
        for k, (call, alert, expl, reason) in enumerate(calls):
            if call == 'ERR':
                break
            yield name, dealer, vul, list(auction), hands, 'corpus', (call, alert, expl, reason)
            auction.append(mk(call, alert, expl, reason))
        yield name, dealer, vul, list(auction), hands, 'corpus_end', None
        for _ in range(2):
            calls = synth(rng)
            try:
                au = [c if isinstance(c, Bid) else mk(c) for c in calls]
            except Exception:
                continue
            sysn = rng.choice(SYSNAMES)
            if au and not au[0].is_pass and au[0].level == 2 and au[0].suit in (Suit.CLUBS, Suit.DIAMONDS) and rng.random() < 0.6:
                sysn = rng.choice(['StandardFrench', 'StandardFrench', 'Rival', 'StandardAcol'])
            yield sysn, Seat(rng.randrange(4)), rng.choice(list(Vulnerability)), au, hands, 'synth', None


def pick_system(rng, name):
    r = rng.random()
    if r < 0.7:
        return name
    if r < 0.8:
        return None
    return rng.choice(SYSNAMES)


def pick_sides(rng, name):
    if rng.random() > 0.17:
        return None
    a = rng.choice([None] + SYSNAMES)
    b = rng.choice([None, a] + SYSNAMES)
    if rng.random() < 0.15:
        return [a, a]
    return [a, b]

def run_infer(R, parts, case, rng):
    name, dealer, vul, auction, hands, tag = case[:6]
    sysname = pick_system(rng, name)
    sides = pick_sides(rng, name)
    sysx = sysobj(sysname)
    args = board_args(sysname, dealer, vul, auction, sides)
    desc = f'{name}/{sysname} sides {sides} dealer {int(dealer)} auction {[bidw(b) for b in auction]}'
    if 'infer' in parts:
        def f():
            with Sides(sides):
                return py_cons(AI.infer_constraints(py_board(dealer, vul, auction), sysx))
        R.check('infer_constraints', desc, f, args)
    if 'adapters' in parts and rng.random() < 0.3:
        def g():
            with Sides(sides):
                c = AI.infer_constraints(py_board(dealer, vul, auction), sysx)
                h = AI.hcp_ranges_from_constraints(c)
                s = AI.shape_ranges_from_constraints(c)
                return [[[int(k), lo, hi] for k, (lo, hi) in h.items()],
                        [[int(k), [[kk, lo, hi] for kk, (lo, hi) in m.items()]] for k, m in s.items()]]
        R.check('adapters', desc, g, args)
    if 'play' in parts and hands is not None and rng.random() < (0.5 if tag != 'synth' else 0.3):
        tricks, jt, cur, jc = random_play(rng, hands, dealer)
        pargs = board_args(sysname, dealer, vul, auction, sides, jt, jc)

        def p():
            with Sides(sides):
                bs = py_board(dealer, vul, auction, tricks, cur)
                c = AI.infer_constraints(bs, sysx)
                AI.tighten_from_play(bs, c)
                return py_cons(c)
        R.check('tighten_from_play', desc + f' tricks {len(jt)} cur {jc}', p, pargs)
    if 'explain' in parts and (tag == 'corpus_end' or rng.random() < 0.04):
        tricks, jt, cur, jc = random_play(rng, hands, dealer) if rng.random() < 0.5 else ([], [], None, None)
        eargs = board_args(sysname, dealer, vul, auction, sides, jt, jc)

        def e1():
            with Sides(sides):
                return AI.explain(py_board(dealer, vul, auction, tricks, cur), sysx)
        R.check('explain', desc, e1, eargs)

        def e2():
            with Sides(sides):
                r = AI.explain_each_bid(py_board(dealer, vul, auction), sysx)
                return [[x['index'], int(x['bidder']), [x['bid'].level, None if x['bid'].suit is None else int(x['bid'].suit),
                                                       x['bid'].is_pass, x['bid'].is_double, x['bid'].is_redouble], x['reasons']] for x in r]
        R.check('explain_each_bid', desc, e2, eargs)

RT_RAWS = [
    '', '  ', '\n',
    'Insufficient values', 'Insufficient values for a bid', 'No suitable overcall', 'Nothing to add over the overcall',
    'Overcaller rebid: partner raised', 'Overcaller rebid: no partner action', 'Overcaller rebid: X/XX', 'Overcaller rebid',
    'Overcaller rebid, Partner Raised the suit', 'Doubler: partner answered my double', "Partner's NT rebid: no game or slam move",
    'Raise of the overcall no longer available', 'Precision 1C: no clear rebid', 'Precision 1C-(intervention): pass',
    'Precision 1C-(intervention):', 'Pass', 'Takeout double', '1S natural', '3NT: game values', 'Better minor',
    "Sanity: illegal Bid(level=3, suit=<Suit.SPADES: 0>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation='3S: rebid')",
    "Sanity: illegal Bid(level=4, suit=<Suit.NOTRUMP: 4>, is_pass=False, is_double=False, is_redouble=False, alert=True, explanation=\"4NT: ask\")",
    "Sanity: illegal Bid(level=0, suit=None, is_pass=True, is_double=False, is_redouble=False, alert=False, explanation='pass x')",
    "Sanity: illegal Bid(level=0, suit=None, is_pass=False, is_double=True, is_redouble=False, alert=False, explanation='dbl')",
    "Sanity: illegal Bid(level=0, suit=None, is_pass=False, is_double=False, is_redouble=True, alert=False, explanation='rdbl')",
    "Sanity: illegal Bid(level=2, suit=<Suit.HEARTS: 1>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation='no close quote",
    "Sanity: illegal Bid(level=2, suit=<Suit.HEARTS: 1>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation='a\nb')",
    "Sanity: illegal Bid(level=2, suit=<Suit.CLUBS: 3>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation='x')\n",
    "Sanity: illegal Bid(level=2, suit=<Suit.CLUBS: 3>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation=",
    "Sanity: illegal Bid(level=2, suit=<Suit.DIAMONDS: 2>, is_pass=False, is_double=False, is_redouble=Falseexplanation='glued'",
    "Sanity: illegal Bid(level=x, suit=None, is_pass=False, is_double=False, is_redouble=False, explanation='z')",
    "Sanity: illegal Bid(level=12, suit=<Suit.SPADES: 0>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation=' padded  ')",
    "prefix Sanity: illegal Bid(level=1, suit=None, is_pass=False, is_double=False, is_redouble=False, explanation='mid')",
    'Sanity: illegal 3S -> pass', 'Sanity: illegal 2H over 3C -> pass\n', 'Sanity: illegal  -> pass', 'Sanity: illegal a\nb -> pass',
    'Sanity: illegal x -> pass y', 'Sanity: illegal x -> pass', "Sanity: raise partner's suit", 'Sanity: two-card support', 'Sanity: rebid S',
    'Sanity: 3NT with values', 'Sanity: balanced NT', 'Sanity: last-resort', "Sanity: partner's 2D cue-bid", "Sanity: partner's 3C raise",
    'Double their 5H over our game', 'Double their 4NT over our game x', 'Double their 6C over our game', 'Double their 5Q over our game',
    'Double their 5 over our game', 'To-play', 'To-play 3NT', 'To-play\n', 'Toplay', 'To-play: x',
    '0-7 HCP, no 4cM/5cM \u2192 pass 1NT', '0-12 HCP, no 4cM/5cM \u2192 pass 1NT\n', '0-x HCP, no 4cM/5cM \u2192 pass 1NT',
    '2S [legalized from 3S]', 'Pass  [legalized from 3NT]', '[legalized from 3C]', 'x [legalized from 7NT]\n', 'x [legalized from 3X]',
    '2S natural [legalized 3S\u21924S]', 'Pass [legalized 3NT\u21924C]', 'Sanity: rebid S [legalized from 3H]', 'a\nb [legalized from 3S]',
    ' \n [legalized from 3S]', 'x [legalized 3S\u21924]', 'x [legalized 3NT\u21924NT]x', 'x [legalized from 3S] ',
]


def rt_sim_raw(rng):
    gain = rng.choice(['+0.8', '-0.8', '+1.25', '-0.05', '+0.25', '+0.35', '+0.', '+.', '+1.2.3', '-0.95', '+12.5', '+0.05', '-0.15', '+0.45', '+7', '+0.0', '-0.0'])
    chosen = rng.choice(['2S', 'P', 'X', '3NT', '1C', '4H', 'XX', 'Pass'])
    rule = rng.choice(['P', '2S', 'X', '3C', 'XX', '1NT', '7NT', '4H', 'Z', '3', ''])
    rules = rng.choice([None, 'no reason given', 'To-play', 'To-play 3NT', "Sanity: rebid S", "Sanity: illegal 3S -> pass",
                        "Sanity: illegal Bid(level=3, suit=<Suit.SPADES: 0>, is_pass=False, is_double=False, is_redouble=False, alert=False, explanation='3S: rebid')",
                        'Simulation: 2S gains +0.8 IMP over the rules\' P on 20 hands consistent with the auction',
                        '2S, game [legalized from 3S]. More', 'Takeout double. More text. Even more', "x [legalized 3S\u21924S", 'Bid(level=3 odd',
                        'Pass over their 1S: 8 HCP', 'Sanity: raise partner\'s suit', 'a (b) c)', '', '  spaced  ', 'To-play\nx', 'x\ny'])
    n = rng.choice(['120', '5', '007', '1'])
    tail = '' if rules is None else f' (rules: {rules}' + rng.choice([')', '', '))'])
    nl = rng.choice(['', '', '', '\n'])
    return f"Simulation: {chosen} gains {gain} IMP over the rules' {rule} on {n} hands consistent with the auction{tail}{nl}"


def rt_args(sysname, dealer, vul, auction, hand, raw, out):
    seat = (int(dealer) + len(auction)) % 4
    return {'systems_dir': SYSTEMS_DIR, 'system': sysname, 'dealer': int(dealer), 'vul': vul.value, 'seat': seat, 'hand': hand,
            'auction': [bidw(b) for b in auction], 'raw': raw, 'out': None if out is None else bidw(out)}


def rt_val(x):
    if isinstance(x, Bid):
        return bidw(x)
    if isinstance(x, tuple):
        return list(x)
    return x


def rt_case(R, case, rng):
    name, dealer, vul, auction, hands, tag, rec = case
    sysname = name if rng.random() < 0.8 else rng.choice(SYSNAMES)
    system = sysobj(sysname)
    seat = (int(dealer) + len(auction)) % 4
    hand_codes = hands[seat]
    hand = Hand(cards=[Card(Suit(c // 13), c % 13) for c in hand_codes])
    desc = f'{name}/{sysname} dealer {int(dealer)} auction {[bidw(b) for b in auction]} seat {seat}'

    def ctx():
        return RT._Ctx(parse_auction(seat=Seat(seat), dealer=dealer, auction=list(auction), vulnerability=vul), evaluate_hand(hand), system)

    a0 = rt_args(sysname, dealer, vul, auction, hand_codes, '', None)
    for nm, fn in (('p_range', lambda: ctx().p_range()), ('_partner_clause', lambda: RT._partner_clause(ctx())),
                   ('_pass_with_partner', lambda: RT._pass_with_partner(ctx())), ('pass_reason', lambda: RT.pass_reason(ctx()))):
        R.check('reason_text.' + nm, desc, lambda fn=fn: rt_val(fn()), a0)
    raws = []
    if rec is not None:
        call, alert, expl, reason = rec
        if reason:
            raws.append(reason)
        if expl:
            raws.append(expl)
    raws.append(rng.choice(RT_RAWS))
    if rng.random() < 0.4:
        raws.append(rt_sim_raw(rng))
    if rng.random() < 0.3:
        raws.append(rng.choice(RT_RAWS))
    outs = []
    if rec is not None and rec[0] != 'ERR':
        outs.append(mk(rec[0], rec[1], '', ''))
    outs.append(Bid.make_pass())
    if rng.random() < 0.5:
        outs.append(mk(rng.choice(['1S', '2H', '3NT', '4C', '2NT', 'X', 'XX', '1C', '5D'])))
    if rng.random() < 0.05:
        outs.append(Bid(level=3, suit=None))
    for raw in raws:
        for out in outs:
            o = Bid(level=out.level, suit=out.suit, is_pass=out.is_pass, is_double=out.is_double, is_redouble=out.is_redouble,
                    alert=out.alert, explanation=raw, rule_reason=out.rule_reason)
            a = rt_args(sysname, dealer, vul, auction, hand_codes, raw, o)
            R.check('reason_text.rewrite', desc + f' raw {raw!r} out {bidw(o)}', lambda: rt_val(RT.rewrite(raw, o, ctx())), a)
            R.check('reason_text._not_why', desc + f' raw {raw!r} out {bidw(o)}', lambda: rt_val(RT._not_why(raw, o, ctx())), a)
            R.check('reason_text.teach', desc + f' raw {raw!r} out {bidw(o)}',
                    lambda: rt_val(RT.teach(o, parse_auction(seat=Seat(seat), dealer=dealer, auction=list(auction), vulnerability=vul),
                                            evaluate_hand(hand), system)), a)


RT_RUNNERS = [rt_case]


def line_cover(fn_iter, paths):
    seen = {p: set() for p in paths}
    _rp = {}

    def tr(frame, event, arg):
        fn = frame.f_code.co_filename
        if fn not in _rp:
            _rp[fn] = os.path.realpath(fn)
        if _rp[fn] not in seen:
            return None
        mine = seen[_rp[fn]]

        def inner(fr, ev, ar):
            if ev == 'line':
                mine.add(fr.f_lineno)
            return inner
        mine.add(frame.f_lineno)
        return inner
    sys.settrace(tr)
    try:
        fn_iter()
    finally:
        sys.settrace(None)
    return seen


def flipped_env():
    flip = {}
    pat = re.compile(r'os\.environ\.get\("(BIQ_[A-Z0-9_]+)", "([^"]*)"\) == "([^"]*)"')
    for f in ('native_bidder.py', 'auction_context.py', 'auction_inference.py'):
        for k, d, v in pat.findall(open(os.path.join(BACKEND_DIR, f), encoding='utf-8').read()):
            flip[k] = 'x' if d == v else v
    flip['BIQ_REASON_TEXT'] = '0'
    env = {k: v for k, v in os.environ.items() if not k.startswith('BIQ_')}
    env.update(flip)
    return env


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=3000, help='at most N corpus decision points from each file')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--seed', type=int, default=7)
    ap.add_argument('--no-flip', action='store_true')
    ap.add_argument('--cover', action='store_true', help='print the lines of auction_inference.py the Python side never ran')
    ap.add_argument('parts', nargs='*')
    a = ap.parse_args()
    parts = a.parts or PARTS
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_1.jsonl.zst')))
    R = Run(a)
    rng = random.Random(a.seed)
    def go():
        for case in stream(paths, a.per_file, rng, parts):
            run_infer(R, parts, case, rng)
            for fn in RT_RUNNERS:
                if 'rt' in parts:
                    fn(R, case, rng)
    cov = None
    if a.cover:
        cov = line_cover(go, [os.path.realpath(AI.__file__), os.path.realpath(RT.__file__)])
    else:
        go()
    bad = 0
    for n in sorted(R.stats):
        c, m, e = R.stats[n]
        bad += m
        print(f'{"OK  " if m == 0 else "DIFF"} {n}: {c} checks, {m} mismatches, {e} python exceptions')
    rt_names = ['reason_text.' + x for x in ('p_range', '_partner_clause', '_pass_with_partner', 'pass_reason', 'rewrite', '_not_why', 'teach')]
    untested = [p for p in rt_names if 'rt' in parts and R.stats.get(p, [0])[0] == 0]
    untested += [p for p in ('infer_constraints', 'adapters', 'tighten_from_play', 'explain', 'explain_each_bid')
                if p in ('infer_constraints' if 'infer' in parts else '', 'adapters' if 'adapters' in parts else '',
                         'tighten_from_play' if 'play' in parts else '', 'explain' if 'explain' in parts else '',
                         'explain_each_bid' if 'explain' in parts else '') and R.stats.get(p, [0])[0] == 0]
    for u in untested:
        print(f'UNTESTED {u}: 0 checks')
    print(f'cases {len(R.stats)}, mismatches {bad}, untested {len(untested)}')
    rc = 1 if bad or untested else 0
    if cov is not None:
        import ast
        for mod in (AI, RT):
            path = os.path.realpath(mod.__file__)
            src = open(path, encoding='utf-8').read().split('\n')
            tree = ast.parse('\n'.join(src))
            stmts = set()
            for node in ast.walk(tree):
                if isinstance(node, ast.stmt) and not isinstance(node, (ast.FunctionDef, ast.ClassDef, ast.Import, ast.ImportFrom)):
                    if not (isinstance(node, ast.Expr) and isinstance(node.value, ast.Constant)):
                        stmts.add(node.lineno)
            miss = sorted(stmts - cov[path])
            print(f'{os.path.basename(path)} statements {len(stmts)}, not reached {len(miss)}')
            for ln in miss:
                print(f'  line {ln}: {src[ln - 1].strip()[:110]}')
    if not a.no_flip and not os.environ.get('BIQ_EXTRA_CHILD') and not a.cover:
        print('--- every module-level switch flipped')
        env = flipped_env()
        env['BIQ_EXTRA_CHILD'] = '1'
        cmd = [sys.executable, os.path.abspath(__file__), '--no-flip', '--show', str(a.show), '--seed', str(a.seed + 1),
               '--per-file', str(max(600, a.per_file // 4))]
        cmd += a.parts
        if a.corpus:
            cmd += ['--corpus'] + a.corpus
        rc |= subprocess.run(cmd, env=env).returncode
    sys.exit(rc)


if __name__ == '__main__':
    main()
