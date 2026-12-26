#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
import diff_bid_extra_nb_l0 as L0
import diff_bid_extra_nb_l1c as L1
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

ADAPTERS = ['_benj_2d_answer', '_strong_2c_second', '_partner_min_hcp', '_reopen_1nt_advance', '_minor_probe_answer',
            '_minor_probe_follow', '_minor_3m_opener_signoff', '_minor_3m_resp_cont', '_strong_two_auction',
            '_overcall_over_strong_two', '_overcall_over_1nt', '_respond_to_1nt_competitive_rules',
            '_respond_to_major_competitive', '_respond_to_minor_competitive', '_respond_to_precision_1c_competitive',
            '_safe_forced_bid', '_open_sayc', '_open_precision']
EXTRAS = ['_benj_2c_second', '_benj_view', '_nt_after_1c_view', '_nt_after_2c_view', '_switch_1c_view',
          '_minor_3m_invite_read']
PORTED = sorted(set(ADAPTERS) | set(EXTRAS))
SYSTEMS = L1.SYSTEMS
ROLES = L1.ROLES
pick = L1.pick
tup = L1.tup
canon = L1.canon
SYN = L1.SYN


def bids_canon(st):
    return tuple((int(s), b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
                  bool(b.alert), b.explanation, b.rule_reason) for s, b in st.bids)


def view_canon(state, view, attr, mode):
    if view is state:
        return ('same', None, None, mode, None, None)
    return ('view', bids_canon(view), getattr(view, attr, None) if attr else None, mode,
            None if view.opener_seat is None else int(view.opener_seat), view.last_level)


SHAPES = [(4, 4, 3, 2), (5, 3, 3, 2), (5, 4, 2, 2), (5, 4, 3, 1), (6, 3, 2, 2), (6, 3, 3, 1), (6, 4, 2, 1), (6, 4, 3, 0), (7, 3, 2, 1),
          (7, 2, 2, 2), (7, 4, 1, 1), (8, 3, 1, 1), (5, 5, 2, 1), (4, 4, 4, 1), (5, 4, 4, 0), (4, 3, 3, 3), (5, 5, 3, 0), (6, 5, 2, 0),
          (6, 6, 1, 0), (6, 2, 2, 3), (4, 4, 5, 0), (7, 5, 1, 0), (8, 2, 2, 1), (5, 3, 3, 2), (4, 4, 3, 2), (6, 3, 2, 2)]


def rand_hand2(rng, long_suit=None, lens=None, solid=False):
    if long_suit is None and lens is None and rng.random() < 0.3:
        return L1.rand_hand(rng)
    if lens is None:
        shape = list(rng.choice(SHAPES))
        if long_suit is not None:
            shape = list(rng.choice([x for x in SHAPES if x[0] >= 6]))
        rest = shape[1:]
        rng.shuffle(rest)
        lens = [0, 0, 0, 0]
        if long_suit is not None:
            lens[long_suit] = shape[0]
            others = [x for x in range(4) if x != long_suit]
            for x, n in zip(others, rest):
                lens[x] = n
        else:
            order = list(range(4))
            rng.shuffle(order)
            for x, n in zip(order, shape[:1] + rest):
                lens[x] = n
    w = rng.choice([0.0, 1.0, 2.0, 4.0, 8.0])
    no_ace = rng.random() < 0.25
    by = []
    for su in range(4):
        forced = [0, 1, 2][:min(3, lens[su])] if (solid and su == long_suit) else []
        keyed = []
        for r in range(13):
            if r in forced:
                continue
            wt = 1.0 + (w if r < 4 else 0.0) * (4 - r) / 2
            if no_ace and r == 0:
                wt = 1e-9
            keyed.append((rng.random() ** (1.0 / wt), r))
        keyed.sort(reverse=True)
        picked = sorted(forced + [r for _, r in keyed[:lens[su] - len(forced)]])
        by.append(''.join(L1.RANKS[r] for r in picked))
    return '.'.join(by)


def opp(rng, role, p_none=0.6):
    return L1.opp_call(rng, role, p_none)


def other(role):
    return {'me': 'pd', 'pd': 'me', 'rho': 'lho', 'lho': 'rho'}[role]


def mk2(rng, fam):
    s = []
    if fam == 'open':
        s = []
    elif fam == 'strong2':
        o = pick(rng, ['2D', '2H', '2S'])
        M = o[1]
        who = pick(rng, ['pd', 'me'])
        rs = 'me' if who == 'pd' else 'pd'
        kind = rng.random()
        side = [x for x in '2C 2D 2H 2S 3C 3D 3H 3S'.split()]
        if kind < 0.45:
            resp = '2NT'
            reb = pick(rng, ['3' + M, '3' + M, '4' + M, '3NT', '3C', '3D', '3H', '3S', '4C', '4D', 'P', 'X', '4NT', '5' + M, '2NT', '2S', '2H'])
            thr = pick(rng, ['3' + M, '4' + M, '3NT', '4NT', '5' + M, 'P', '3S', '4H', '4S', '3C', '3D', '4C', '4D', '3H'])
            fou = pick(rng, ['4' + M, '5' + M, 'P', '6' + M, '4NT', '3NT', '3C', '3D', '3H', '3S', '4C'])
            if rng.random() < 0.3:
                thr = reb
        else:
            resp = pick(rng, ['3' + M, '3' + M, '3' + M, '4' + M, '3NT', '3NT', '3C', '3D', '3H', '3S', '2S', '2H', '4C', '4D', '4NT', 'P', 'X', '4S', '2NT', '5C', '4H', '3C'])
            reb = pick(rng, ['3' + M, '4' + M, '3NT', '3C', '3D', '3H', '3S', '4NT', 'P', '6' + M, '4C', '4D', '5C'])
            thr = pick(rng, ['4' + M, '3NT', '4NT', '5' + M, 'P', '3S', '4H', '5C', '3' + M, '4S', '6' + M])
            fou = pick(rng, ['4' + M, '5' + M, 'P', '6' + M, '4NT', '3NT'])
        chain = [(who, o, False), (rs, resp), (who, reb), (rs, thr), (who, fou)]
        s = chain[:pick(rng, [1, 2, 2, 3, 3, 3, 4, 5])]
        if rng.random() < 0.1:
            s = [('me', pick(rng, ['2D', '2D', '2H', '2S'])), ('pd', pick(rng, ['3D', '3H', '3S', '3NT', '4H', '4S', '2NT']))]
            s[1] = (s[1][0], s[1][1].replace('D', s[0][1][1]) if s[1][1] in ('3D', '3H', '3S') and rng.random() < 0.8 else s[1][1])
        if rng.random() < 0.25:
            k = rng.randrange(1, len(s) + 1)
            s.insert(k, (pick(rng, ['lho', 'rho']), pick(rng, ['X', '2S', '2H', '3C', '3D', '3H', '3S', '4C', '4H'])))
    elif fam == 'overstrong2':
        o = pick(rng, ['2D', '2H', '2S', '2C', '2D', '2H', '2S'])
        mode = rng.random()
        if mode < 0.5:
            s = [('rho', o)]
        elif mode < 0.85:
            s = [('lho', o), ('pd', 'P'), ('rho', 'P')]
        else:
            s = [('lho', o), ('pd', pick(rng, ['P', 'X', '3C'])), ('rho', pick(rng, ['P', '3H', 'X']))]
    elif fam == 'strong2c':
        b = pick(rng, ['pd', 'pd', 'pd', 'me'])
        r = other(b)
        X = pick(rng, ['2H', '2S', '3C', '3D', '2NT', '3H', '3S', '4H', '2D', '4S'])
        if rng.random() < 0.7:
            s = [(b, '2C', True), (r, '2D', True), (b, X), (r, pick(rng, ['P', '3H', '4H', '3S', '3NT'])), (b, pick(rng, ['4H', 'P', '4NT', '3NT']))]
            s = s[:pick(rng, [3, 3, 3, 4, 5])]
        else:
            s = [('pd', '2C', True), ('rho', pick(rng, ['X', '2H', '2S', '3C', 'P', '1S'])), ('me', 'P'), ('lho', pick(rng, ['2S', '2H', 'P', '3C', 'X'])), ('pd', X)]
            s = s[:pick(rng, [2, 4, 5, 5])]
    elif fam == 'benj':
        b = pick(rng, ['pd', 'pd', 'me'])
        r = other(b)
        op = pick(rng, ['2C', '2D', '2D', '2D'])
        if op == '2D':
            rb = pick(rng, ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '2D', '4H', '3NT', 'P'])
            chain = [(b, '2D', True), (r, pick(rng, ['2H', '2S', '2NT', '3C', '3H', '3S', '4H', '4S']), True), (b, rb),
                     (r, pick(rng, ['P', '3H', '4H', '3S', '2S', '3NT', '2NT', '3C', '3D'])), (b, pick(rng, ['4H', 'P', '4NT', '3NT'])), (r, pick(rng, ['P', '5H', '3NT']))]
        else:
            rb = pick(rng, ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '2D', '4H', '3NT', 'P'])
            chain = [(b, '2C', True), (r, '2D', True), (b, rb), (r, pick(rng, ['P', '3H', '4H', '3S', '2S', '3NT', '2NT', '3C', '3D'])),
                     (b, pick(rng, ['4H', 'P', '4NT', '3NT'])), (r, pick(rng, ['P', '5H', '3NT']))]
        s = chain[:pick(rng, [1, 2, 3, 3, 3, 4, 5, 6])]
        if rng.random() < 0.3:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['X', '2H', '2S', '3C', '3D', '3H', '4H', 'P'])))
    elif fam == 'probe':
        b = pick(rng, ['pd', 'me'])
        r = other(b)
        m = pick(rng, ['C', 'D'])
        M = pick(rng, ['H', 'S'])
        mode = rng.random()
        if mode < 0.15:
            s = [('pd', '1C', True), ('me', pick(rng, ['2C', '2C', '2D'])), ('pd', '2' + M), ('me', pick(rng, ['3C', '3C', '3D'])), ('pd', '3' + M)]
            s = s[:pick(rng, [4, 5, 5])]
        elif mode < 0.5:
            s = [(b, '1C', True), (r, pick(rng, ['1NT', '1D', '1H', '1S', '2C', '2D'])), (b, '2' + m), (r, '3' + m), (b, '3' + M), (r, '4' + m), (b, '4' + M)]
            s = s[:pick(rng, [4, 5, 5, 6, 6, 7])]
        elif mode < 0.8:
            s = [(b, '2C', True), (r, '2D', True), (b, '2' + M), (r, '2NT'), (b, '3' + m), (r, '3' + M), (b, pick(rng, ['3NT', '4' + m, 'P']))]
            s = s[:pick(rng, [5, 6, 6, 7])]
        else:
            s = [(b, '1' + M, False), (r, '2C'), (b, '2' + M), (r, '3' + m), (b, '3' + M), (r, '4' + m)]
            s = s[:pick(rng, [3, 4, 5, 6])]
        if rng.random() < 0.08:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['X', 'P', '2S'])))
    elif fam == 'm3m':
        op = pick(rng, ['me', 'pd'])
        rs = other(op)
        m = pick(rng, ['C', 'D'])
        M = pick(rng, ['H', 'S'])
        x = pick(rng, ['C', 'D', 'H', 'S'])
        chain = [(op, '1' + m, False), (rs, '1' + M), (op, '2' + m), (rs, '3' + m), (op, '3' + x), (rs, pick(rng, ['4' + m, '3NT', '3' + M, 'P', '4' + M])),
                 (op, pick(rng, ['P', '4' + M, '5' + m]))]
        s = chain[:pick(rng, [3, 4, 4, 5, 5, 6, 6, 7])]
        if rng.random() < 0.08:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['X', 'P'])))
    elif fam == 'nt1_ovc':
        mode = rng.random()
        if mode < 0.3:
            s = [('rho', '1NT', rng.random() < 0.1)]
        elif mode < 0.55:
            s = [('lho', '1NT'), ('pd', 'P')]
        elif mode < 0.8:
            s = [('lho', '1NT'), ('pd', pick(rng, ['P', '2D', '2H', 'X'])), ('rho', pick(rng, ['2C', '2D', '2H', '3C', 'P', '2NT']))]
        else:
            s = [('rho', '1NT'), ('me', 'P'), ('lho', pick(rng, ['2C', '2D', '2H', 'P'])), ('pd', pick(rng, ['P', 'X', '2S'])), ('rho', pick(rng, ['2D', '2H', 'P', '3C']))]
        if rng.random() < 0.1:
            s = [('rho', 'P'), ('lho', 'P')] + s if False else s
    elif fam == 'nt1_comp':
        ov = pick(rng, ['X', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', 'P', '2C', '2D', '2H', '2S', 'XX'])
        s = [('pd', '1NT', rng.random() < 0.05), ('rho', ov, rng.random() < 0.5)]
        if rng.random() < 0.15:
            s = [('me', 'P'), ('lho', 'P')] + s
    elif fam == 'comp_major':
        ov = pick(rng, ['X', '1NT', '1S', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '4C', '4D', '1H', 'P', 'XX'])
        s = [('pd', pick(rng, ['1H', '1S', '1H', '1S', '2H']))] + [('rho', ov)]
        if rng.random() < 0.15:
            s = [('rho', 'P')] + s
    elif fam == 'comp_minor':
        ov = pick(rng, ['X', '1NT', '1H', '1S', '1D', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '4C', '4D', 'P', '2NT'])
        s = [('pd', pick(rng, ['1C', '1D', '1C', '1D', '2C', '2D']), rng.random() < 0.1), ('rho', ov)]
        if rng.random() < 0.2:
            s = [('rho', 'P')] + s
        if rng.random() < 0.1:
            s = [('me', 'P'), ('lho', 'P')] + s
    elif fam == 'comp_p1c':
        ov = pick(rng, ['X', '1NT', '1D', '1H', '1S', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '4C', '4H', 'P'])
        s = [('pd', '1C', True), ('rho', ov)]
        if rng.random() < 0.15:
            s = [('rho', 'P')] + s
    elif fam == 'chain':
        first = pick(rng, ['me', 'pd'])
        sec = other(first)
        calls = ['1C', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', '4H', '4S', 'X']
        n = pick(rng, [2, 3, 3, 4, 4, 5, 6])
        roles = [first, sec, first, sec, first, sec]
        s = []
        lastv = 0
        for k in range(n):
            c = pick(rng, calls)
            s.append((roles[k], c, rng.random() < 0.12))
        if rng.random() < 0.2:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['P', 'X', '1S', '2H'])))
        if s[-1][0] != 'pd' and rng.random() < 0.8:
            s.append(('pd', pick(rng, calls)))
    elif fam == 'reopen':
        M = pick(rng, ['C', 'D', 'H', 'S'])
        s = [('rho', '1' + M), ('pd', pick(rng, ['1NT', '1NT', '1NT', '2NT', '1S', 'X']))]
        if rng.random() < 0.15:
            s = [('rho', 'P')] + s
    elif fam == 'switch':
        b = pick(rng, ['pd', 'me'])
        r = other(b)
        ans = pick(rng, ['1H', '1NT', '1H', '1NT', '1S', '2C', '2D', '1D'])
        chain = [(b, '1C', True)]
        if rng.random() < 0.15:
            chain.append(((other(b) if False else 'rho' if b == 'pd' else 'lho'), pick(rng, ['X', 'P'])))
        chain += [(r, ans, True), (b, pick(rng, ['1S', '1NT', '2NT', '2C', '2S', '2H', '3NT', '2D', '4NT'])),
                  (r, pick(rng, ['2C', '3NT', '2D', '2NT', '3H', '4NT', 'P'])), (b, pick(rng, ['2D', '3NT', 'P', '2H']))]
        s = chain[:pick(rng, [2, 3, 3, 4, 5, 6])]
    elif fam == 'nt_view1c':
        b = pick(rng, ['pd', 'me'])
        r = other(b)
        kind = rng.random()
        if kind < 0.35:
            chain = [(b, '1C', True), (r, '1D'), (b, pick(rng, ['1NT', '2NT', '1NT'])), (r, pick(rng, ['2C', '2D', '2H', '3C', '3NT', 'P', '2NT'])),
                     (b, pick(rng, ['2D', '2H', '3H', '2S', 'P', '3NT'])), (r, pick(rng, ['2S', '3NT', '4H', 'P']))]
        elif kind < 0.7:
            chain = [(b, '1C', True), (r, '1D'), (b, '2H'), (r, '2S'), (b, '2NT'), (r, pick(rng, ['3C', '3D', '3H', '3S', '3NT', '4H', 'P'])),
                     (b, pick(rng, ['3D', '3H', '4H', '3NT', 'P'])), (r, pick(rng, ['3NT', '4H', 'P']))]
        else:
            chain = [(b, '1C', True), (r, '1D'), (b, pick(rng, ['1NT', '2NT', '2H'])), (r, pick(rng, ['2C', '3NT'])), (b, '2D'), (r, '2NT')]
        s = chain[:pick(rng, [4, 5, 5, 6, 6, 7, 8])]
        if rng.random() < 0.1:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['P', 'X', '2H'])))
    elif fam == 'nt_view2c':
        b = pick(rng, ['pd', 'me'])
        r = other(b)
        chain = [(b, '2C', True), (r, '2D', True), (b, pick(rng, ['2NT', '2NT', '2H'])), (r, pick(rng, ['3C', '3D', '3H', '3S', '3NT', '4H', 'P'])),
                 (b, pick(rng, ['3D', '3H', '4H', '3NT', 'P'])), (r, pick(rng, ['3NT', '4H', 'P']))]
        s = chain[:pick(rng, [3, 4, 5, 5, 6])]
    else:
        raise KeyError(fam)
    return s


FAMS2 = ['open', 'strong2', 'overstrong2', 'strong2c', 'benj', 'probe', 'nt1_ovc', 'nt1_comp', 'comp_major', 'comp_minor',
         'comp_p1c', 'chain', 'reopen', 'm3m', 'switch', 'nt_view1c', 'nt_view2c']
SYS_FOR = {
    'strong2': ['StandardAcol'] * 6 + ['SAYC', 'TwoOverOne'],
    'overstrong2': ['StandardAcol'] * 6 + ['SAYC', 'TwoOverOne'],
    'strong2c': ['SAYC', 'StandardAcol', 'TwoOverOne', 'StandardFrench', 'Rival'],
    'benj': ['StandardFrench', 'Rival', 'StandardFrench', 'SAYC', 'StandardAcol'],
    'probe': ['Precision90M'] * 5 + ['SAYC', 'TwoOverOne', 'StandardAcol'],
    'comp_p1c': ['Precision90M'] * 6 + ['SAYC'],
    'switch': ['Precision90M'] * 6 + ['SAYC'],
    'nt_view1c': ['Precision90M'] * 6 + ['SAYC'],
    'nt_view2c': ['SAYC', 'StandardAcol', 'TwoOverOne', 'StandardFrench', 'Rival', 'Precision90M'],
    'open': SYSTEMS + ['Precision90M', 'StandardAcol', 'SAYC'],
    'comp_major': SYSTEMS + ['Precision90M'] * 3,
    'm3m': SYSTEMS,
    'comp_minor': SYSTEMS + ['Precision90M'] * 2,
    'nt1_ovc': SYSTEMS + ['StandardAcol', 'Precision90M'],
}


def positions(rng, reps, corpus_recs, limit):
    for fam in FAMS2:
        for i in range(reps * (8 if fam == 'open' else 1)):
            spec = mk2(rng, fam)
            calls = L1.build(spec, rng)
            if len(calls) > 24:
                continue
            if fam == 'open' and len(calls) > 3:
                continue
            ls = None
            lens = None
            solid = False
            if fam == 'strong2' and spec and spec[0][0] == 'me' and rng.random() < 0.85:
                ls = 'SHDC'.index(spec[0][1][1])
            if fam == 'open' and rng.random() < 0.12:
                ls = pick(rng, [2, 3])
                solid = True
            if fam == 'comp_major' and len(spec) >= 2 and spec[0][0] == 'pd' and spec[1][1] in ('1H', '1S') and rng.random() < 0.35:
                th = 'SHDC'.index(spec[1][1][1])
                mn = pick(rng, [2, 3])
                lens = [0, 0, 0, 0]
                lens[th] = 4
                lens[mn] = 6
                restl = [x for x in range(4) if x not in (th, mn)]
                lens[restl[0]] = rng.randint(0, 3)
                lens[restl[1]] = 3 - lens[restl[0]]
            yield {'system': pick(rng, SYS_FOR.get(fam, SYSTEMS)), 'hand': rand_hand2(rng, ls, lens, solid), 'seat': rng.randrange(4),
                   'vul': pick(rng, ['None', 'N-S', 'E-W', 'Both']), 'calls': calls, 'fam': fam}
    for fam in ['major', 'minor', 'nt1', 'nt2', 'p2c', 'p1c_resp', 'p1c1d', 'p1c1d_me', 's1c', 'cue', 'advance', 'minor3m', 'jacoby3m']:
        for i in range(max(1, reps // 3)):
            spec = L1.mk(rng, fam)
            calls = L1.build(spec, rng)
            if len(calls) > 24:
                continue
            yield {'system': pick(rng, SYSTEMS), 'hand': rand_hand2(rng), 'seat': rng.randrange(4),
                   'vul': pick(rng, ['None', 'N-S', 'E-W', 'Both']), 'calls': calls, 'fam': fam}
    for rec in L0.limited(corpus_recs, limit):
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        for k, c in enumerate(rec['calls']):
            if c[0] == 'ERR':
                break
            seat = (int(dealer) + k) % 4
            yield {'system': rec['system'], 'hand': hands[seat], 'seat': seat, 'vul': rec['vul'], 'calls': [list(x) for x in rec['calls'][:k]],
                   'dealer': int(dealer), 'fam': 'corpus'}
    for rec in L0.synthetic_records(max(200, reps * 3)):
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        for k in range(len(rec['calls'])):
            seat = (int(dealer) + k) % 4
            yield {'system': rec['system'], 'hand': hands[seat], 'seat': seat, 'vul': rec['vul'], 'calls': [list(x) for x in rec['calls'][:k]],
                   'dealer': int(dealer), 'fam': 'synth'}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--reps', type=int, default=600)
    ap.add_argument('--limit', type=int, default=0, help='corpus decision points (0 = none)')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--per-file', type=int, default=0, help='corpus decision points per file (instead of --limit)')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--seed', type=int, default=20261203)
    ap.add_argument('--coverage', action='store_true')
    a = ap.parse_args()
    rng = random.Random(a.seed)
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_5.jsonl.zst')))
    corpus_recs = D.records(paths, a.per_file) if (a.limit or a.per_file) else iter(())
    cov = L1.Cov(PORTED + ['_benj_2c_second']) if a.coverage else None
    stats = {}
    seen = {}
    shown = [0]
    sysobj = {}

    def check(key, ci, py_call, rs_call, label):
        s = stats.setdefault(key, [0, 0, 0])
        try:
            py = ('ok', canon(py_call()))
        except Exception as ex:
            py = ('exc', type(ex).__name__)
            s[2] += 1
        rs = rs_call()
        rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
        s[0] += 1
        r = py[1] if py[0] == 'ok' else 'EXC'
        if isinstance(r, tuple) and r and r[0] == 'Bid':
            r = re.sub(r'\d', '#', r[7])
        seen.setdefault(key, set()).add(repr(r)[:80])
        if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
            s[1] += 1
            if shown[0] < a.show:
                shown[0] += 1
                print(f'FAIL {key} {label}:\n  python {py!r}\n  rust   {rs!r}')

    def ci_of(hand, seat, dealer, vul, auction_list, system_name):
        ai = [(b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble, bool(b.alert),
               b.explanation, b.rule_reason) for b in auction_list]
        return ([c.code52() for c in hand.cards], int(seat), int(dealer), vul.value, ai, system_name, D.SYSTEMS_DIR)

    points = 0
    for pos in positions(rng, a.reps, corpus_recs, a.limit):
        system_name = pos['system']
        system = sysobj.setdefault(system_name, D.get_system(system_name))
        seat = Seat(pos['seat'])
        calls = pos['calls']
        dealer = Seat(pos['dealer']) if 'dealer' in pos else Seat((int(seat) - len(calls)) % 4)
        vul = Vulnerability(pos['vul'])
        auction = []
        for (call, alert, expl, reason) in calls:
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
        hand = Hand.from_pbn(pos['hand'])
        state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
        e = nb.evaluate_hand(hand)
        ci = ci_of(hand, seat, dealer, vul, auction, system_name)
        lab = f'{pos["fam"]} {system_name} seat {int(seat)} auction {[c[0] for c in calls]} hand {pos["hand"]}'
        points += 1

        def rsx(name, args, ci=ci):
            return lambda: biq_rs.nb_l2_extra_call(name, *ci, tuple(args))

        ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
        for n in ADAPTERS:
            f, order = D.resolve('native_bidder.' + n)
            check(n, ci, lambda: f(*[ctx[o] for o in order]),
                  lambda: biq_rs.bidder_call('native_bidder.' + n, *ci[:3], vul.value, ci[4], system_name, D.SYSTEMS_DIR), lab)

        for uses in (False, True):
            check('_partner_min_hcp', ci, lambda: nb._partner_min_hcp(state, system if uses else None), rsx('_partner_min_hcp', [uses]), lab + f' sys {uses}')
            check('_minor_3m_opener_signoff', ci, lambda: nb._minor_3m_opener_signoff(state, e, system if uses else None),
                  rsx('_minor_3m_opener_signoff', [uses]), lab + f' sys {uses}')
            check('_minor_3m_resp_cont', ci, lambda: nb._minor_3m_resp_cont(state, e, system if uses else None),
                  rsx('_minor_3m_resp_cont', [uses]), lab + f' sys {uses}')
            check('_open_sayc', ci, lambda: nb._open_sayc(e, system, state if uses else None), rsx('_open_sayc', [uses]), lab + f' state {uses}')
            check('_open_precision', ci, lambda: nb._open_precision(e, system, state if uses else None), rsx('_open_precision', [uses]), lab + f' state {uses}')

        for nme, attr in (('_benj_view', '_benj_gf'), ('_switch_1c_view', None)):
            def pyv(nme=nme, attr=attr):
                v, mode = getattr(nb, nme)(state, system)
                return view_canon(state, v, attr, mode)
            check(nme, ci, pyv, rsx(nme, []), lab)
        for nme, attr in (('_nt_after_1c_view', '_nt_after_1c'), ('_nt_after_2c_view', '_nt_after_2c')):
            def pyv2(nme=nme, attr=attr):
                v = getattr(nb, nme)(state, system)
                return view_canon(state, v, attr, None)
            check(nme, ci, pyv2, rsx(nme, []), lab)
        bv, _bm = nb._benj_view(state, system)
        if bv is not state:
            ci_v = ci_of(hand, seat, dealer, vul, [b for _, b in bv.bids], system_name)
            check('_strong_2c_second', ci, lambda: nb._strong_2c_second(bv, e, system),
                  lambda: biq_rs.nb_l2_extra_call('_strong_2c_second', *ci_v, (True,)), lab + ' benj view')
        else:
            check('_strong_2c_second', ci, lambda: nb._strong_2c_second(state, e, system), rsx('_strong_2c_second', [False]), lab + ' plain')

        xs = []
        if state.partner_bids:
            xs.append(state.partner_bids[-1])
        if auction:
            xs.append(auction[-1])
        xs.append(rng.choice(SYN))
        if rng.random() < 0.5:
            xs.append(rng.choice(SYN))
        for x in xs:
            check('_benj_2c_second', ci, lambda: nb._benj_2c_second(state, e, system, x), rsx('_benj_2c_second', [tup(x)]), lab + f' X {x.to_str()}')
        ops = [None, Suit.CLUBS, Suit.DIAMONDS]
        if state.opening_bid is not None and state.opening_bid.suit is not None:
            ops.append(state.opening_bid.suit)
        for op in ops:
            for uses in (False, True):
                p_last = xs[0]
                check('_minor_3m_invite_read', ci, lambda: nb._minor_3m_invite_read(state, e, op, p_last, system if uses else None),
                      rsx('_minor_3m_invite_read', [None if op is None else int(op), uses]), lab + f' op {op} sys {uses}')

    bad = 0
    for n, (c, m, ex) in sorted(stats.items()):
        bad += m
        flag = 'OK  ' if m == 0 and c else 'DIFF'
        print(f'{flag} {n}: {c} checks, {m} mismatches, {ex} python exceptions, {len(seen.get(n, ()))} distinct results')
    missing = [n for n in PORTED if n not in stats or stats[n][0] == 0]
    print(f'positions {points}, functions {len(stats)}, mismatches {bad}, unexercised {missing}')
    if cov is not None:
        sys.monitoring.free_tool_id(cov.tool)
        print('line coverage of the Python functions (lines never executed):')
        cov.report()
    sys.exit(1 if bad or missing else 0)


if __name__ == '__main__':
    main()
