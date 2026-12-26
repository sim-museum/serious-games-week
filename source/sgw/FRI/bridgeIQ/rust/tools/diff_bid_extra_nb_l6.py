#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import os
import random
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_extra_helpers as X
import diff_bid_extra_nb_l34b as L
import diff_bid_extra_nb_l5b as F
from diff_bid_extra_helpers import SYSNAMES, DATA_DIR, Point, bid_json, mkbid, with_current
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs
from backend import native_bidder as nb
from backend.bidding_systems import get_system
from backend.models import Bid, Seat

ADAPTERS = ['_overcall', '_convention_followups', '_overcaller_rebid']
CASES = {}


def case(name, rate=1.0):
    def deco(f):
        CASES[name] = (rate, f)
        return f
    return deco


trivial = L.trivial
tpl = L.tpl
SUITS = ['C', 'D', 'H', 'S']
MAJ = ['H', 'S']
HANDS = ['AKQJ2.AK3.K72.A5', 'KQ8752.A.AQJ3.K4', 'A9876.KQ.AKJ5.Q3', 'AK.AKQ53.KJ7.AQ4', 'Q7542.AK4.A3.KJ5', 'KJ73.A8.AQ2.AK54',
         'A2.KQJ98.AKQ.543', 'T8.AKQJ97.A5.K32', 'AKJ5.J9.95.Q9763', 'KJ76.862.5.A6532', 'AQJ983.K8.8.QJ74', 'T97.A542.AK2.K97',
         'AJ82.AT85.K643.K', 'AT62.985.A82.AK9', '85.KQ984.AJ65.T4', 'AT5.AJ532.J65.92', 'KJ9862.K86.A9.42', '7.AKJ8543.K95.KJ',
         'K432.J9.82.AQ753', 'KQ3.63.AKT86542.-', 'AQ.KJ5.QJ97.AQ63', '-.AQJT872.QT95.AK', 'J7.K98.9873.AK54', 'KT.AQ.KJ7654.AJ6',
         'K3.63.AKJ842.Q54', 'QJ.Q3.KJ9842.A65', 'K3.63.Q54.AKJ842', 'Q3.A3.54.KQJ9842', 'AKQ983.K8.8.QJ74', 'KQJ1098.A8.8.Q74'.replace('1098', 'T98'),
         'KQT986.AQ.54.K32', 'AQJT92.K85.K3.54', 'Q4.AKJT93.A52.65', 'K5.KJT983.AQ.Q73']

def s_slam(rng):
    m = rng.choice(MAJ)
    op = rng.choice([f'1{m}', f'1{m}', '1C', '1D', '1NT', '2NT', '2C', f'2{m}', '1C'])
    r1 = rng.choice([f'3{m}', f'2{m}', f'4{m}', '2C', '2D', '3C', '3D', '2NT', '3NT', '1S', '1H', '1NT', '2H', '2S', f'1{m}'])
    o2 = rng.choice([f'4{m}', '3NT', f'3{m}', '2NT', '3C', '3D', '4C', '4D', f'2{m}', '2S', '2H', '3H', '3S', '4NT', '5C', '5D', '5H', '5S', '2D', '2C'])
    r2 = rng.choice(['3NT', f'4{m}', '4NT', '3C', '3D', '4C', '4D', '5C', '5D', f'3{m}', '2NT', 'P', '3H', '3S', '2S', '2H'])
    o3 = rng.choice(['4NT', f'4{m}', '3NT', '5C', '5D', '6C', '6D', f'6{m}', '6NT', '5NT', f'5{m}', 'P', '4C', '4D'])
    return tpl(rng, [[op], ['P'], [r1], ['P'], [o2], ['P'], [r2], ['P'], [o3], ['P']][:rng.choice([3, 5, 7, 9, 5, 7, 4, 6, 8])], 0.25)


def s_game(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '1NT', '1D', '1H', '2C', '2NT'])
    ov = rng.choice(['P', 'P', 'P', '1H', '1S', 'X', '2C', '2D', '1NT'])
    r1 = rng.choice(['1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', 'X', '2C', '3H', '3S'])
    o2 = rng.choice(['1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', 'X', '1H'])
    r2 = rng.choice(['2H', '2S', '2NT', '3C', '3D', '3H', '3S', 'P', '1S', '2D', '3NT', '4C', '4D', 'X'])
    o3 = rng.choice(['2S', '3C', '3D', '3H', '3S', '2NT', '3NT', 'P', 'X', '2H'])
    return tpl(rng, [[op], [ov], [r1], [rng.choice(['P', 'P', '2H', '2S', 'X', '3C'])], [o2], [rng.choice(['P', 'P', 'P', '3H', 'X'])],
                     [r2], ['P'], [o3], ['P']][:rng.choice([3, 5, 7, 9, 6, 4])], 0.2)


def s_conv(rng):
    kind = rng.choice(['bergen', 'w2ask', 'w2d', 'p1d', 'inv', 'p1c', 'trus', 'w2ask', 'bergen', 'inv'])
    m = rng.choice(MAJ)
    if kind == 'bergen':
        return tpl(rng, [[f'1{m}'], ['P'] * 5 + ['X'], ['3C', '3D', '3C', '3D', '2C', '3H', '3S'], ['P']][:rng.randrange(3, 5)], 0.5)
    if kind == 'w2ask':
        return tpl(rng, [[f'2{m}', f'2{m}', '2H', '2S'], ['P'] * 6 + ['X', '3C'], ['2NT'], ['P'], ['3C', '3D', '3H', '3S', '3NT', '3C', '3D', f'3{m}', f'3{m}'], ['P'], ['4H', '4S', '3NT', '4NT', 'P', '5H']][:rng.randrange(5, 7)], 0.3)
    if kind == 'w2d':
        return tpl(rng, [['2D'], ['P'] * 6 + ['X'], ['2NT'], ['P'], ['3C', '3D', '3H', '3S', '3NT', '3D'], ['P']][:rng.randrange(5, 7)], 0.3)
    if kind == 'p1d':
        return tpl(rng, [['1D', '1D', '1D', '1H'], ['P'] * 6 + ['X'], ['2NT', '2NT', '1NT', '2C'], ['P'], ['3C', '3D', '3NT', '2H', '3H'], ['P']][:rng.randrange(3, 6)], 0.3)
    if kind == 'inv':
        mm = rng.choice(['C', 'D'])
        return tpl(rng, [[f'1{mm}'], ['P'] * 6 + ['1H', 'X'], [f'2{mm}'], ['P'], ['2NT', '3NT', '2H', '2S', '3C', '3D', '4D']][:rng.randrange(3, 6)], 0.4)
    if kind == 'p1c':
        return tpl(rng, [['1C'], ['P'], ['2C', '2D', '1D', '2D', '2C'], ['P'], ['2H', '2S', '2NT', '3C', '3D', '4C', '4NT', '1S', '2D'], ['P'], ['2NT', '4C', '4NT', '3NT', '3C', '3D', 'P'], ['P']][:rng.randrange(3, 8)], 0.4)
    return tpl(rng, [[f'1{m}'], ['P'], ['3NT'], ['P'], ['4NT', '4C', '4D', '4H', '4S', '5C'], ['P']][:rng.randrange(3, 7)], 0.3)


def s_ovc(rng):
    kind = rng.choice(['std', 'std', 'nt', 'landy', 'ml', 'mich', 'ucb', 'tox', 'cx', 'ijo', 'pre'])
    if kind == 'std':
        op = rng.choice(['1C', '1D', '1H', '1S', '1C', '1D'])
        ov = rng.choice(['1H', '1S', '2C', '2D', '2H', '2S', '1D', '1NT'])
        mine = ov[1] if ov[1] in 'CDHS' else rng.choice('HS')
        adv = rng.choice(['P', '2' + mine, '3' + mine, '4' + mine, '2NT', '3NT', '1S', '2S', '2H', '3C', '3D', '3H', '3S', '4C', '4D', 'X',
                          '2D', '1NT', '4' + op[1] if op[1] in 'CDHS' else '4D', '3' + op[1] if op[1] in 'CDHS' else '3D', '2' + op[1] if op[1] in 'CDHS' else '2D'])
        return tpl(rng, [[op], [ov], [rng.choice(['P', 'P', 'P', '1H', '1S', '2C', '2D', '2H', 'X', '2NT', '3C', '3H', '4H', '3D'])], [adv],
                         [rng.choice(['P', 'P', '2S', '3H', '3S', '3C', '4H', 'X', '4S', '2NT'])], ['P'], [rng.choice(['3S', 'P', '4S'])], ['P']][:rng.choice([4, 5, 5, 5, 6])], 0.25)
    if kind == 'nt':
        return tpl(rng, [['1C', '1D', '1H', '1S', '2D', '2H'], ['1NT', '1NT', '2NT'], ['P', '2C', '2D', '2H', '3C', 'X', '2S'], ['P', 'X', '2H', '2S', '3C', '3D', '2D'],
                         ['P', '2D', '2H', '2S', '3C', '3H', '3S', '2NT', '3NT', 'X'], ['P'], ['2S', '3C', '3D', '3H', '3S', 'X', 'P']][:rng.choice([4, 5, 5, 6, 7])], 0.3)
    if kind == 'landy':
        return tpl(rng, [['1NT'], ['2C', '2C', '2D', '2H', '2S'], ['P', 'X', '2H', '2S', '2D'], ['2D', '2D', '2H', '2S', '3C', '2NT'], ['P'] * 3 + ['2H', '3H', '3S'], ['P']][:rng.choice([4, 5, 5, 5, 6])], 0.7)
    if kind == 'ml':
        return tpl(rng, [['1NT'], ['2D', '2D', '2C', '2NT'], ['P', 'X'], ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', 'P'], ['P', '3C', '3D'], ['P'], ['3C', '3D', '3H', '3S', 'P']][:rng.choice([4, 5, 5, 6])], 0.8)
    if kind == 'mich':
        m = rng.choice(MAJ)
        return tpl(rng, [[f'1{m}'], [f'2{m}', '2NT', '3C'], ['P', 'X', '3H', '3S'], ['2NT', '3C', '3D', '3H', '3S', '2S', '2H', 'P'], ['P', '3C', '3D', '3H'], ['P'], ['3C', '3D', 'P']][:rng.choice([4, 5, 5, 6])], 0.8)
    if kind == 'ucb':
        op = rng.choice(['1C', '1D', '1H', '1S'])
        m = rng.choice([x for x in 'HS' if x != op[1]])
        return tpl(rng, [[op], [f'1{m}', f'2{m}', '1H', '1S'], ['P'], [f'2{op[1]}', f'3{op[1]}', f'4{op[1]}', '2C', '2D', '3C', '3D'], ['P', f'2{m}', '3S', '3H', '4H', '4S', 'X'],
                         ['P'], [f'3{m}', '3NT', f'4{m}', 'P'], ['P']][:rng.choice([4, 5, 5, 5, 6])], 0.3)
    if kind == 'tox':
        op = rng.choice(['1C', '1D', '1H', '1S'])
        return tpl(rng, [[op], ['X'], [rng.choice(['P', '1H', '2H', '2D', '1S', '2C', 'XX'])], [rng.choice(['1H', '1S', '2C', '2D', '2H', '2S', '1NT', '2NT', '3C', '3D', 'P'])],
                         ['P', '2H', '3H', '3S', '4H', '3C', '3D', '2S'], ['P'], [rng.choice(['3H', '3S', '4H', 'P', '3NT', '3D', '5D'])], ['P'], ['P']][:rng.choice([4, 5, 5, 5, 6, 7])], 0.2)
    if kind == 'cx':
        op = rng.choice(['1C', '1D', '1H', '1S', '1NT'])
        ov = rng.choice(['2D', '2H', '2S', '3C', '3D', '1S', '1H', '1NT', '2C'])
        return tpl(rng, [[op], [ov], [rng.choice(['P', '2D', '2H', '3C', '3H', '2C', '2S', '3D', 'X'])], ['X', 'X', 'P', '3H', '3D'],
                         [rng.choice(['P', 'XX', '3S', '3C', '3H'])], ['P'], [rng.choice(['P', '3S', '3D', '3H', '4D'])], ['P']][:rng.choice([4, 5, 5, 6, 7])], 0.2)
    if kind == 'ijo':
        op = rng.choice(['1C', '1D', '1H', '1S'])
        m = rng.choice('HS')
        ov = rng.choice(['2H', '2S', '3C', '3D', '3H', '2D', '3S'])
        return tpl(rng, [[op], [ov], ['P'], [rng.choice(['2NT', '3H', '3S', '3D', '3C', '2H', '4H', '4S', 'P'])], ['P'], ['P'], ['P']][:rng.choice([4, 5, 5])], 0.3)
    m = rng.choice(MAJ)
    return tpl(rng, [[f'3{m}', f'3{m}', '3C', '3D', f'4{m}'], [f'4{o}' for o in 'HS'] + ['3NT', '4C', '4D'], ['P', f'4{m}', '4S', '4H', '5C', 'X'], [rng.choice(['P', '4H', '4S', '5H', '5S', 'X', '4NT', '5C'])],
                     ['P'], ['P'], ['5H', '5S', 'P']][:rng.choice([4, 5, 5, 6])], 0.2)


def s_chain(rng):
    m = rng.choice(MAJ)
    kind = rng.choice(['qa', 'qb', 'void', 'place', 'ks'])
    base = [[f'1{m}'], ['P'], [f'3{m}', f'2{m}', f'4{m}'], ['P'], ['4NT'], ['P']]
    if kind == 'qa':
        seq = [[f'1{m}'], ['P'], [f'3{m}', f'2{m}'], ['P'], ['4NT'], ['P'], ['5C', '5D'], ['P'], ['5D', '5H', '5S', '5NT'], ['P']]
    elif kind == 'qb':
        seq = base + [['5C', '5D'], ['P'], ['5D', '5H'], ['P'], [f'5{m}', '5S', '5NT', '6C', '6D', f'6{m}', '7' + m], ['P']]
    elif kind == 'void':
        seq = base + [['5NT', '6C', '6D', '6H', '6S', '5C', '5D'], ['P']]
    elif kind == 'place':
        seq = base + [['5C', '5D', '5H', '5S'], ['P'], ['6C', '6D', f'6{m}', f'7{m}', '5NT', f'5{m}'], ['P']]
    else:
        seq = base + [['5C', '5D', '5H', '5S'], ['P'], ['5NT'], ['P'], ['6C', '6D', '6H', '6S', f'7{m}', f'6{m}'], ['P']]
    out = tpl(rng, seq, 0.3)
    k = rng.randrange(0, 4)
    if rng.random() < 0.7:
        out = out[:len(out) - k * 0]
    return out


def s_six9(rng):
    return tpl(rng, [[rng.choice(['1C', '1D', '1H', '1S', '1D', '1H', '1S'])]], 0.0)


def s_pre4(rng):
    op = rng.choice(['3C', '3D', '3H', '3S'])
    m = rng.choice([x for x in 'HS' if x != op[1]])
    return tpl(rng, [[op], [f'4{m}'], [rng.choice([f'4{op[1]}', f'4{op[1]}', f'5{op[1]}', '4S', 'X'])], ['P'], ['P']], 0.1)


def s_tox(rng):
    m = rng.choice('HS')
    op = rng.choice(['1C', '1D', '1H', '1S'])
    ans = rng.choice([f'1{m}', f'2{m}', f'2{m}', '2C', '2D', '1NT'])
    return tpl(rng, [[op], ['X'], [rng.choice(['P', 'P', 'P', 'XX'])], [ans], ['P'], [rng.choice([f'2{ans[1]}', f'3{ans[1]}', f'3{ans[1]}', f'4{ans[1]}', '3NT'])], ['P']][:7], 0.1)


def s_mlb(rng):
    return tpl(rng, [['1NT'], ['2H', '2S'], ['P'], ['2NT'], ['P'], ['3C', '3D', '3H', '3S', '2S'], ['P']], 0.5)


def s_raise(rng):
    m = rng.choice('HS')
    op = rng.choice(['1C', '1D', '1H', '1S', '2D', '2H', '2S', '1D', '3C'])
    if op[1] == m:
        m = 'S' if m == 'H' else 'H'
    ov = rng.choice([f'1{m}', f'2{m}', f'1{m}', f'3{m}', f'2{m}'])
    return tpl(rng, [[op], [ov], ['P'], [f'{lv}{m}' for lv in (2, 3, 3, 4, 4, 5)], ['P']], 0.1)


def s_ucb(rng):
    op = rng.choice(['1C', '1D', '1H', '1S'])
    m = rng.choice([x for x in 'HSDC' if x != op[1]])
    return tpl(rng, [[op], [f'1{m}' if m in 'HSD' else '2C'], ['P'], [f'2{op[1]}', f'3{op[1]}', f'2{op[1]}'], ['P']], 0.2)


def s_ijo(rng):
    op = rng.choice(['1C', '1D', '1H', '1S'])
    m = rng.choice(['H', 'S'] if op[1] not in 'HS' else [x for x in 'HS' if x != op[1]])
    ov = rng.choice([f'2{m}', f'3{m}', f'2{m}', '3C', '3D'])
    return tpl(rng, [[op], [ov], ['P'], [rng.choice(['2NT', f'3{ov[1]}', f'3{ov[1]}', '2NT'])], ['P']], 0.1)


MYSYNTHS = [s_chain, s_slam, s_game, s_conv, s_conv, s_ovc, s_ovc, s_ovc, s_pre4, s_tox, s_mlb, s_raise, s_ucb, s_ijo, s_six9]
STREAM_PER_FILE = [0]


CRAFTED = [
    ('SAYC', '1H', 'K3.63.AJ9842.Q54'), ('SAYC', '1S', 'Q3.63.KJ9842.A54'), ('TwoOverOne', '1H', 'J3.J3.AQ9842.K54'),
    ('SAYC', '1S', 'K3.63.Q54.AKJ842'), ('StandardAcol', '1H', 'K3.63.AJ9842.Q54'),
    ('SAYC', '1D 1NT 2H X P', 'KJ75.QJ53.Q32.54'), ('SAYC', '1D 1NT 2H X P', 'KJ75.J3.Q32.Q542'), ('TwoOverOne', '1C 1NT 2S X P', 'Q54.KJ53.J32.K54'),
    ('SAYC', '1D 1NT 2H X P', 'KJ7.Q3.Q32.KJ542'), ('SAYC', '1D 1NT 2S X P', 'QJ5.KJ95.Q32.K54'), ('StandardAcol', '1D 1NT 2H X P', 'AJ75.J3.Q32.Q542'),
    ('SAYC', '2S 3H P 4H P', '-.AQJT872.QT95.AK'), ('SAYC', '2S 3H P 4H P', 'K.AKQJT2.J76.K98'), ('SAYC', '1S 3H P 4H P', '4.AKQJT2.J76.K98'),
    ('SAYC', '1C 1H P 2C P', 'K32.AQJT9.54.K32'), ('SAYC', '1C 1S P 2C P', 'AQJT9.K32.54.K32'), ('SAYC', '1C 1S P 2C P', 'AQJT9.K32.54.K3Q'.replace('Q', '2')),
    ('StandardAcol', '1H 2D P 3D P', 'K3.Q32.AKQ842.A4'), ('StandardAcol', '1H 2D P 2NT P', 'K3.Q32.AKQ842.A4'), ('StandardAcol', '1H 2S P 3S P', 'AKQ942.52.A5.K32'),
    ('StandardAcol', '1D 2H P 2NT P', 'K3.AQJ842.A5.K32'), ('StandardAcol', '1D 2H P 3H P', 'K3.AQJ842.A5.K32'), ('StandardAcol', '1D 2H P 3H P', '3.QJ9842.A52.K32'),
    ('SAYC', '3S 4H 4S P P', '-.AQJT872.QT95.AK'), ('SAYC', '3S 4H 4S P P', '7.AKJ8543.K95.KJ'), ('SAYC', '3D 4S 4D P P', 'AKQJ872.3.-.K9763'), ('SAYC', '3D 4S 4D P P', 'AKQJ872.-.54.K9763'),
    ('SAYC', '1H', 'A3.63.QJ9842.K54'), ('SAYC', '1S', 'A3.63.QJ9842.K54'), ('SAYC', '1D', 'A3.63.K54.QJ9842'), ('SAYC', '1H', 'A3.63.K54.QJ9842'),
    ('TwoOverOne', '1NT 2D P 2H P', 'AQ932.K5.J54.Q32'), ('TwoOverOne', '1NT 2D P 2H P', 'K5.AQ932.J54.Q32'), ('TwoOverOne', '1NT 2D P 2S P', 'AQ932.K5.J54.Q32'),
    ('TwoOverOne', '1NT 2D P 2S P', 'K5.AQ932.J54.Q32'), ('TwoOverOne', '1NT 2D P 2NT P', 'K5.AQ932.J54.Q32'), ('TwoOverOne', '1NT 2D P 3D P', 'AQ932.K5.J54.Q32'),
    ('TwoOverOne', '1NT 2H P 2NT P', 'K5.A93.J54.AQ932'), ('TwoOverOne', '1NT 2H P 2NT P', 'K5.A93.AQJ932.Q2'), ('Rival', '1NT 2D P 2H P', 'K5.AQ932.J54.Q32'),
    ('TwoOverOne', '1NT 2H P 2NT P 3C P', 'K5.A93.J54.AQ932'), ('TwoOverOne', '1NT 2S P 2NT P 3D P', 'K5.A93.AJ932.Q32'), ('Rival', '1NT 2S P 2NT P 3C P', 'K53.A93.AJ93.Q32'),
    ('TwoOverOne', '1NT 2S P 2NT P 3D P', 'J5.A93.AJ932.Q32'), ('TwoOverOne', '1NT 2S P 2NT P 3C P', 'J5.A93.AJ93.KQ32'), ('TwoOverOne', '1NT 2H P 2NT P 3D P', 'J53.A93.AJ932.Q3'),
    ('SAYC', '2H P 2NT P 3NT P', 'AK53.A93.AJ93.Q32'), ('SAYC', '2H P 2NT P 3C P', 'AK53.3.AJ93.KQ32'), ('SAYC', '2H P 2NT P 3C P', 'AKQ3.32.AJ93.KQ3'),
    ('SAYC', '2D P 2NT P 3NT P', 'AK53.A93.AJ93.Q32'), ('SAYC', '2D P 2NT P 3H P', 'AK53.3.AJ93.KQ32'), ('SAYC', '2D P 2NT P 3H P', 'AK3.3.AQJ93.KQ32'),
    ('SAYC', '2D P 2NT P 3D P', 'AK3.3.AQ93.KQ932'), ('SAYC', '2D P 2NT P 3S P', 'AK3.3.QJ93.KQ932'), ('SAYC', '2H P 2NT P 3H P', 'AK53.QJ93.AJ3.Q32'),
    ('SAYC', '2S P 2NT P 3S P', 'AK53.QJ93.AJ3.Q32'), ('SAYC', '2S P 2NT P 3S P', 'QJ53.AQ93.AJ3.K32'), ('SAYC', '2S P 2NT P 3H P', 'QJ53.AQ93.AJ3.K32'),
    ('Precision90M', '1D P 2NT P', 'AK3.4.Q32.KQJ842'), ('Precision90M', '1D P 2NT P', 'AK3.4.KQJ842.Q32'), ('Precision90M', '1D P 2NT P', 'AK3.AK3.KQ32.Q32'),
    ('Precision90M', '1C P 2D P', 'AKQ3.AK4.KJ53.A2'), ('Precision90M', '1C P 2C P', 'AKQ3.AK4.A2.KJ53'), ('Precision90M', '1C P 2D P', 'AKQ3.A4.KJ532.AK'),
    ('Precision90M', '1C P 2D P 2H P 4D P', 'AKQ3.A4.KJ532.AK'), ('Precision90M', '1C P 2C P 2H P 4C P', 'AKQ3.A4.AK.KJ532'),
    ('Precision90M', '1C P 1D P 2NT P', 'J532.Q432.K43.54'), ('Precision90M', '1C P 1D P 2NT P', 'J532.Q432.K43.54'),
    ('Precision90M', '1H P 3NT P 4NT P', 'KQ5.A432.K43.A54'), ('Rival', '1S P 3NT P 4NT P', 'KQ5.A432.K43.A54'), ('Precision90M', '1S P 3NT P 4NT P', 'A32.KQ432.K43.A5'),
    ('SAYC', '1S P 2D P 3S P 3NT P', 'AKQJ93.K3.AQ.K32'), ('TwoOverOne', '1S P 2H P 3S P 3NT P', 'AKQJ93.K3.AQ.K32'),
    ('SAYC', '2C P 2D P 3D P', 'KJ76.862.5.A6532'), ('SAYC', '2C P 2D P 3D P', 'KJ76.A62.5.K6532'), ('TwoOverOne', '2C P 2D P 3D P', 'KJ76.862.5.A6532'),
    ('SAYC', '1C 1H 2D X P', 'A32.KQ984.J65.T4'), ('SAYC', '1C 1H 2D X P', 'A32.KQ984.J65.T4'), ('SAYC', '1C 1S 2D X P', 'KQ984.A32.J65.T4'),
    ('SAYC', '1C 1H 2C P P X P 2S P', 'KQ984.AJ5.65.T43'), ('SAYC', '1C 1H 2C P P X P 2S P', 'Q984.AKJ5.65.T43'),
    ('TwoOverOne', '1NT 2D! P 2H P', 'AQ932.K5.J54.Q32'), ('Rival', '1NT 2D! P 2H P', 'AQ932.K5.J54.Q32'), ('TwoOverOne', '1NT 2D! P 2S P', 'K5.AQ932.J54.Q32'),
    ('Rival', '1NT 2D! P 2S P', 'K5.AQ932.J54.Q32'), ('TwoOverOne', '1NT 2D! P 2S P', 'AQ932.K5.J54.Q32'), ('Rival', '1NT 2D! P 2H P', 'K5.AQ932.J54.Q32'),
    ('StandardAcol', '1C 2D P 3D P', 'K3.Q32.AKQ842.A4'), ('SAYC', '2H P 2NT P 3NT P', 'AKQ53.-.AJ93.KQ32'),
    ('SAYC', '2NT P 3NT P', 'AKQ.AK3.KQ4.AQ32'), ('TwoOverOne', '1S P 2C P 2D P 3S P 4NT P 5C P', 'AKQ.AK3.KQ4.AQ32'),
]
CRAFTED_FLIPPED_SYS = ['SAYC', 'TwoOverOne', 'StandardAcol', 'Precision90M', 'StandardFrench', 'Rival']


def crafted_points():
    for i, (sysname, auc, hand) in enumerate(CRAFTED):
        h = D.Hand.from_pbn(hand)
        seqs = [mkbid(t) if t in ('P', 'X', 'XX') else (mkbid(t[:-1], True) if t.endswith('!') else Bid.from_str(t)) for t in auc.split()]
        for sname in dict.fromkeys([sysname] + CRAFTED_FLIPPED_SYS):
            for dealer in (0, 1, 2, 3):
                sd = Seat(dealer)
                st = Seat((dealer + len(seqs)) % 4)
                yield Point(sname, get_system(sname), st, sd, D.Vulnerability('None'), list(seqs), h), random.Random(f'craft{i}{dealer}')


def point_stream(paths, limit):
    sys_cache = {}
    points = 0
    for item in crafted_points():
        yield item
    for rec in D.records(paths, STREAM_PER_FILE[0]):
        system_name = rec['system']
        system = sys_cache.setdefault(system_name, get_system(system_name))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = D.Vulnerability(rec['vul'])
        auction = []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = D.Hand.from_pbn(hands[int(seat)])
            rng = random.Random(f'l6/{system_name}/{rec["seed"]}/{rec["i"]}/{k}')
            yield Point(system_name, system, seat, dealer, vul, auction, hand), rng
            for _ in range(3):
                r = rng.random()
                gen = rng.choice(MYSYNTHS) if r < 0.75 else (rng.choice(F.MYSYNTHS) if r < 0.9 else rng.choice(L.SYNTHS))
                synth = gen(rng)
                sd = Seat(rng.randrange(4))
                st = Seat((int(sd) + len(synth)) % 4) if rng.random() < 0.9 else Seat(rng.randrange(4))
                hh = D.Hand.from_pbn(hands[rng.randrange(4)])
                if rng.random() < 0.55:
                    hh = D.Hand.from_pbn(rng.choice(HANDS))
                sname = system_name if rng.random() < 0.5 else rng.choice(SYSNAMES + ['Rival'])
                ssys = sys_cache.setdefault(sname, get_system(sname))
                yield Point(sname, ssys, st, sd, vul, synth, hh), rng
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            points += 1
        if limit and points >= limit:
            break

def adapter_case(n):
    @case('native_bidder.' + n)
    def _(P, rng):
        f2, order = D.resolve('native_bidder.' + n)
        ctx = {'state': P.state, 'e': P.e, 'system': P.system, 'hand': P.hand}
        return [({'_adapter': True}, lambda: f2(*[ctx[o] for o in order]))]


for _n in ADAPTERS:
    adapter_case(_n)


def cur_args(rng):
    return None if rng.random() < 0.4 else rng.choice(SYSNAMES)


def cur_case(n):
    @case('native_bidder.' + n + '.cur', rate=0.5)
    def _(P, rng):
        cur = cur_args(rng)
        return [({'current': cur}, lambda: with_current(cur, lambda: getattr(nb, n)(P.state, P.e, P.system)))]


for _n in ADAPTERS:
    cur_case(_n)


def plain_case(n, rate=1.0):
    @case('native_bidder.' + n, rate)
    def _(P, rng):
        cur = cur_args(rng)
        return [({'current': cur, 'data_dir': DATA_DIR}, lambda: with_current(cur, lambda: getattr(nb, n)(P.state, P.e, P.system)))]


for _n in ['_maybe_slam_try', '_try_rkc_pipeline', '_game_values_net']:
    plain_case(_n)


def out_candidates(P, rng):
    c = []
    extra = rng.choice(['4D', '5H', '3H', '4C', '5S', '5NT', '6C', '6S', '2NT'])
    c.append(Bid.from_str(extra))
    for t in ('3NT', '3NT', '4H', '4S', '5C', '5D', '3NT', '4H', '4S', '4S'):
        c.append(Bid.from_str(t))
    if rng.random() < 0.15:
        c[rng.randrange(len(c))].alert = True
    if rng.random() < 0.2:
        c.append(rng.choice([Bid.from_str('2NT'), Bid.from_str('4C'), Bid.make_pass(), Bid.make_double(), Bid.from_str('6NT')]))
    return c


def out_case(n):
    @case('native_bidder.' + n)
    def _(P, rng):
        res = []
        for out in rng.sample(out_candidates(P, rng), 6):
            cur = cur_args(rng)
            res.append(({'out': bid_json(out), 'current': cur, 'data_dir': DATA_DIR},
                        lambda out=out, cur=cur: with_current(cur, lambda: getattr(nb, n)(P.state, P.e, P.system, out))))
        return res


for _n in ['_nt_slam_net', '_suit_slam_net']:
    out_case(_n)

def run_points(points, names, stats, a, shown):
    for P, rng in points:
        for n in names:
            rate, gen = CASES[n]
            if rate < 1.0 and rng.random() >= rate:
                continue
            for item in gen(P, rng):
                args, thunk = item
                st = stats.setdefault(n, [0, 0, 0, 0])
                try:
                    py = ('ok', canon(thunk()))
                except Exception as ex:
                    py = ('exc', type(ex).__name__)
                    st[2] += 1
                if args.get('_adapter'):
                    rs = biq_rs.bidder_call(n, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in, P.system_name, SYSTEMS_DIR)
                else:
                    rs = biq_rs.nb_l6_extra_call(n, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in,
                                                 P.system_name, SYSTEMS_DIR, json.dumps(args))
                if rs[0] == 'exc' and str(rs[1]).startswith(('not ported', 'unknown')):
                    print(f'ERROR {n}: {rs[1]}')
                    sys.exit(2)
                rs = (rs[0], canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
                st[0] += 1
                same = py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])
                if py[0] == 'ok' and not trivial(py[1]):
                    st[3] += 1
                if not same:
                    st[1] += 1
                    if shown[0] < a.show:
                        shown[0] += 1
                        print(f'FAIL {n} {P.system_name} seat {int(P.seat)} dealer {int(P.dealer)} auction {[b.to_str() for b in P.auction]} '
                              f'hand {P.hand.to_pbn()} args {json.dumps(args)[:300]}:\n  python {str(py)[:500]}\n  rust   {str(rs)[:500]}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0)
    ap.add_argument('--per-file', type=int, default=0)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--no-flip', action='store_true')
    ap.add_argument('names', nargs='*')
    a = ap.parse_args()
    names = a.names or list(CASES)
    for n in names:
        if n not in CASES:
            print('unknown case', n)
            sys.exit(2)
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_15.jsonl.zst')))
    STREAM_PER_FILE[0] = a.per_file
    stats, shown = {}, [0]
    run_points(point_stream(paths, a.limit), names, stats, a, shown)
    bad, weak = 0, 0
    for n in sorted(stats):
        c, m, e, nt = stats[n]
        bad += m
        print(f'{"OK  " if m == 0 else "DIFF"} {n}: {c} checks, {m} mismatches, {e} python exceptions, {nt} non-trivial results')
        if nt == 0 and not os.environ.get('BIQ_EXTRA_CHILD'):
            weak += 1
            print(f'  NO NON-TRIVIAL RESULT for {n}')
    untested = [n for n in names if n not in stats]
    for n in untested:
        print(f'UNTESTED {n}: 0 checks')
    print(f'cases {len(stats)}, mismatches {bad}, untested {len(untested)}, never non-trivial {weak}')
    rc = 1 if bad or untested or weak else 0
    if not a.no_flip and not os.environ.get('BIQ_EXTRA_CHILD'):
        print('--- every module-level switch flipped')
        env = X.flipped_env()
        env['BIQ_EXTRA_CHILD'] = '1'
        cmd = [sys.executable, os.path.abspath(__file__), '--no-flip', '--show', str(a.show), '--per-file',
               str(max(300, a.per_file // 4) if a.per_file else 0)]
        if a.limit:
            cmd += ['--limit', str(max(1000, a.limit // 4))]
        rc |= subprocess.run(cmd + a.names + (['--corpus'] + a.corpus if a.corpus else []), env=env).returncode
    sys.exit(rc)


if __name__ == '__main__':
    main()
