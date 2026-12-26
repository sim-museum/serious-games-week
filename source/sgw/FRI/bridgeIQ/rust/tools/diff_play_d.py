#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import math
import os
import random
import struct
import subprocess
import sys
import time

os.environ['BIQ_RS_FIXES'] = '0'
REAL_NOPEEK = os.environ.get('BIQ_DIFF_REAL_NOPEEK') == '1' or '--real-nopeek' in sys.argv
if REAL_NOPEEK:
    os.environ['BIQ_DIFF_REAL_NOPEEK'] = '1'
    os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
    os.environ['BIQ_AMU_BUDGET'] = '1e9'
os.environ.setdefault('BIQ_BID_SIM', '0')
os.environ.setdefault('BIQ_REASON_TEXT', '0')
for _v in ('BIQ_PLAY_SYSTEM', 'BIQ_PLAY_AUCTION', 'BIQ_PLAY_OVERSAMPLE', 'BIQ_PLAY_MINLEN', 'BIQ_LEARNED_DEF',
           'BIQ_PLAYINF_TERMS', 'BIQ_LEARNED_DEF_ALPHA', 'BIQ_LEARNED_DEF_POOL', 'BIQ_DEF_PARTNER_W', 'BIQ_DEF_PARTNER_OPP',
           'BIQ_DEF_FIT_SOFT', 'BIQ_DEF_MINLEN', 'BIQ_AMU_COLLAPSE', 'BIQ_AMU_ORDER', 'BIQ_SIGNAL_SAME_CLASS',
           'BIQ_AMU_HANG_FACTOR', 'BIQ_LEARNED_INFER_DIR', 'BIQ_PLAY_INFER_DIR', 'BIQ_AMU_DEBUG'):
    os.environ.pop(_v, None)

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

import numpy as np
from play_wire import board_to_wire, play_positions
from backend import biq_rs as rs
from backend import (alphamu as AM, bid_sim, declarer_search as DS, defender_search as DF, learned_infer as LI,
                     lead_sim, nopeek, partner_model, play_infer as PI)
from backend.dds import DDSolver
from backend.models import Bid, BoardState, Card, Hand, Seat, Suit, Trick

SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
DATA_DIR = str(partner_model._DATA)
CORPUS = os.path.join(HERE, '..', 'corpus', 'bid')
if not os.path.isdir(CORPUS):
    CORPUS = '/home/user/sgw/FRI/bridgeIQ/rust/corpus/bid'
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']
FAR = 1e9
ALL = (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)
PARTS = ['minlen', 'raw', 'sample', 'rollout', 'learned', 'defender', 'amu', 'misc']
ENV_STATES = [
    {'BIQ_SAMPLER_SYSTEM': 'sayc'},
    {'BIQ_PLAY_AUCTION': '0', 'BIQ_PLAY_MINLEN': '0'},
    {'BIQ_PLAY_OVERSAMPLE': '3', 'BIQ_DEF_MINLEN': 'smart', 'BIQ_DEF_PARTNER_W': '1', 'BIQ_DEF_FIT_SOFT': '0.4', 'BIQ_DEF_PARTNER_OPP': '1'},
    {'BIQ_DEF_MINLEN': 'loose', 'BIQ_PLAY_SYSTEM': 'Precision90M'},
    {'BIQ_AMU_COLLAPSE': '0', 'BIQ_AMU_ORDER': '0', 'BIQ_SIGNAL_SAME_CLASS': '0', 'BIQ_AMU_HANG_FACTOR': '2'},
    {'BIQ_LEARNED_DEF': 'sample', 'BIQ_LEARNED_DEF_ALPHA': '0.5', 'BIQ_LEARNED_DEF_POOL': '4'},
    {'BIQ_LEARNED_DEF': 'weight', 'BIQ_LEARNED_DEF_ALPHA': '2', 'BIQ_LEARNED_DEF_POOL': '8'},
    {'BIQ_LEARNED_DEF': 'play', 'BIQ_PLAYINF_TERMS': 'len,hon'},
]
rs.d_setup(DATA_DIR, SYSTEMS_DIR)

class Stats:
    def __init__(self, show):
        self.n, self.bad, self.exc, self.triv, self.show, self.shown = {}, {}, {}, {}, show, 0

    def check(self, name, py, rsv, nontrivial, where=''):
        self.n[name] = self.n.get(name, 0) + 1
        if py[0] == 'exc':
            self.exc[name] = self.exc.get(name, 0) + 1
        ok = py == rsv or (py[0] == 'exc' and rsv[0] == 'exc')
        if not ok:
            self.bad[name] = self.bad.get(name, 0) + 1
            if self.shown < self.show:
                self.shown += 1
                print(f'FAIL {name} {where}\n  python {py!r:.700}\n  rust   {rsv!r:.700}', flush=True)
        elif nontrivial:
            self.triv[name] = self.triv.get(name, 0) + 1


def canon(x):
    if isinstance(x, bool):
        return ('b', x)
    if x is None or isinstance(x, str):
        return x
    if isinstance(x, (int, np.integer)):
        return int(x)
    if isinstance(x, (float, np.floating)):
        return ('f', float(x).hex())
    if isinstance(x, np.ndarray):
        return [canon(y) for y in x.tolist()]
    if isinstance(x, (list, tuple)):
        return [canon(y) for y in x]
    if isinstance(x, (set, frozenset)):
        return sorted(canon(y) for y in x)
    if isinstance(x, dict):
        return {str(int(k) if isinstance(k, int) else k): canon(v) for k, v in x.items()}
    return x


def canon_rs(x):
    if isinstance(x, bool):
        return ('b', x)
    if isinstance(x, float):
        return ('f', x.hex())
    if isinstance(x, list):
        return [canon_rs(y) for y in x]
    if isinstance(x, dict):
        return {k: canon_rs(v) for k, v in x.items()}
    return x


def nt(x):
    if x is None or x == [] or x == {} or x == 0 or x == '' or x == ('b', False):
        return False
    if isinstance(x, list) and all(nt_leaf_empty(y) for y in x):
        return False
    return True


def nt_leaf_empty(y):
    return y is None or y == [] or y == {}


ST = None


def pyrun(thunk):
    try:
        return ('ok', canon(thunk()))
    except Exception as e:
        return ('exc', type(e).__name__)


def rsrun(name, wire, args):
    st, js = rs.d_call(name, wire, json.dumps(args))
    return ('ok', canon_rs(json.loads(js))) if st == 'ok' else ('exc', js[:80])


def both(name, thunk, rname, wire, args, seed=None, where='', nontriv=None):
    if seed is not None:
        random.seed(seed)
    p = pyrun(thunk)
    pn = random.random() if seed is not None else None
    if seed is not None:
        rs.rust_random_seed(seed)
    r = rsrun(rname, wire, args)
    rn = rs.rust_random_next() if seed is not None else None
    if pn != rn:
        r = ('draws', rn)
    ST.check(name, p, r, nt(p[1]) if nontriv is None else nontriv(p[1]), where)
    return p


def setting(name, value, mod=DS):
    setattr(mod, name, value)
    rs.d_set(name, ('1' if value else '0') if isinstance(value, bool) else (','.join(sorted(value)) if isinstance(value, set) else str(value)))


def sim(name, args=None):
    return json.loads(rs.sim_setting(name, json.dumps(args if args is not None else []), SYSTEMS_DIR))

def standin(rb, seat, trick, search=False):
    hand = rb.hands[seat].cards
    follow = [c for c in hand if trick and c.suit == trick[0].suit]
    legal = sorted(follow or hand, key=lambda c: c.code52())
    key = len(rb.tricks) + int(seat) * 5 + len(trick) * 7 + int(rb.dealer) * 13 + len(rb.auction) * 19
    if rb.current_trick is not None:
        key += len(rb.current_trick.cards) * 3 + int(rb.current_trick.leader) * 11
    if rb.contract is not None:
        key += int(rb.contract.suit) * 17
    for t in rb.tricks:
        key += int(t.winner) if t.winner is not None else -1
    for s in ALL:
        h = rb.hands.get(s)
        if h is not None:
            key += (int(s) + 1) * sum(c.code52() for c in h.cards)
    return legal[key % len(legal)]


if not REAL_NOPEEK:
    nopeek.decide = standin
    rs.d_nopeek(True)
else:
    rs.d_nopeek(False)

def mins_l(m):
    return [[int(d), [[int(su), n] for su, n in v.items()]] for d, v in m.items()]


def codes(cards):
    return [c.code52() for c in cards]


def hand_codes(board):
    return [codes(board.hands[s].cards) for s in ALL]


def trump_of(board):
    return None if board.contract.suit == Suit.NOTRUMP else board.contract.suit


def tv(t):
    return None if t is None else int(t)


def legal_cards(board, seat, cur):
    hand = board.hands[seat].cards
    follow = [c for c in hand if cur and c.suit == cur[0].suit]
    return follow or list(hand)


def views(board, info):
    decl = board.contract.declarer
    dummy = decl.partner()
    seat = info['to_play']
    out = []
    if seat in (decl, dummy):
        out.append(('decl', seat, None, [s for s in ALL if s not in (decl, dummy)]))
    else:
        out.append(('def', seat, [int(seat), int(dummy)], [s for s in ALL if s not in (seat, dummy)]))
    return out


def with_auction(board, auction):
    b = BoardState(board_number=board.board_number, dealer=board.dealer, vulnerability=board.vulnerability,
                   hands=dict(board.hands), auction=auction, contract=board.contract, tricks=list(board.tricks),
                   current_trick=board.current_trick, declarer_tricks=board.declarer_tricks,
                   defense_tricks=board.defense_tricks)
    return b


def rand_auction(rng):
    out = []
    n = rng.randrange(4, 14)
    for _ in range(n):
        r = rng.random()
        if r < 0.40:
            out.append(Bid.from_str('P'))
        elif r < 0.47:
            out.append(Bid.from_str('X'))
        elif r < 0.50:
            out.append(Bid.from_str('XX'))
        else:
            out.append(Bid.from_str(f'{rng.choice([1, 1, 1, 2, 2, 3, 4, 5])}{rng.choice(["C", "D", "H", "S", "N"])}'))
    return out


def fb(x):
    return struct.unpack('<Q', struct.pack('<d', float(x)))[0]


def stat_tables(rng, hcp_len=41):
    L = np.array([[rng.gauss(0, 0.6) for _ in range(14)] for _ in range(4)], dtype=np.float64)
    H = np.array([rng.gauss(0, 0.6) for _ in range(hcp_len)], dtype=np.float64)
    return L, H


def tabs_json(tabs):
    return json.dumps([[[fb(x) for x in tabs[i][0].reshape(-1).tolist()], [fb(x) for x in tabs[i][1].tolist()]] for i in (1, 2, 3)])

def part_minlen(board, info, rng, pi, args):
    decl = board.contract.declarer
    dummy = decl.partner()
    wire = board_to_wire(board)
    for kind, seat, known, hidden in views(board, info):
        for smart in (False, True):
            both('ds_min_lengths', lambda: mins_l(DS._min_lengths(board, hidden, smart)), 'ds_min_lengths', wire,
                 [[int(s) for s in hidden], smart])
        for mode in ('hard', 'loose', 'five', 'smart', 'off'):
            setting('_DEF_MINLEN', mode)
            for dfn in (False, True):
                both('ds_min_lengths_eff', lambda: mins_l(DS._min_lengths_eff(board, hidden, dfn)), 'ds_min_lengths_eff', wire,
                     [[int(s) for s in hidden], dfn])
        setting('_DEF_MINLEN', 'hard')
    for sysname in (None, 'Precision90M', 'StandardAcol'):
        bid_sim.set_play_system(sysname)
        sim('set_play_system', [sysname])
        for _ in range(3):
            b2 = with_auction(board, rand_auction(rng))
            w2 = board_to_wire(b2)
            for smart in (False, True):
                seats = [int(s) for s in ALL if rng.random() < 0.6] or [0, 1]
                both('ds_min_lengths_synth', lambda: mins_l(DS._min_lengths(b2, [Seat(s) for s in seats], smart)), 'ds_min_lengths', w2,
                     [seats, smart])
    bid_sim.set_play_system(None)
    sim('set_play_system', [None])


def view_args(kind, seat, known, board, cur, k):
    decl = board.contract.declarer
    return [int(seat), codes(cur), int(decl), k, known]


def part_raw(board, info, rng, pi, args):
    decl = board.contract.declarer
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    for kind, seat, known, hidden in views(board, info):
        ks = None if known is None else {Seat(x) for x in known}
        both('ds_played_by_seat', lambda: (lambda d: [d[s] for s in ALL])(DS._played_by_seat(board, seat, cur)), 'ds_played_by_seat', wire, [int(seat), codes(cur)])
        for minlen in (True, False):
            setting('_PLAY_MINLEN', minlen)
            for b2, tag in ((board, ''), (with_auction(board, rand_auction(rng)), '_synth')):
                w2 = wire if tag == '' else board_to_wire(b2)

                def py():
                    out, h = DS._sample_defenders_raw(b2, seat, cur, decl, 3, ks)
                    return [[a[d] for d in h] for a in out], h
                both('ds_sample_defenders_raw' + tag, py, 'ds_sample_defenders_raw', w2, view_args(kind, seat, known, b2, cur, 3),
                     seed=pi * 7 + 1, where=f'{kind} minlen={minlen}')
        setting('_PLAY_MINLEN', True)


def part_sample(board, info, rng, pi, args):
    decl = board.contract.declarer
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    for kind, seat, known, hidden in views(board, info):
        ks = None if known is None else {Seat(x) for x in known}
        st = pi % 6
        setting('_OVERSAMPLE', 4)
        setting('_PLAY_AUCTION', st != 5)
        setting('_DEF_PARTNER_W', [3.0, 1.0, 3.0, 2.0, 3.0, 3.0][st])
        setting('_DEF_PARTNER_OPP', st == 2)
        setting('_DEF_FIT_SOFT', [0.0, 0.5, 0.0, 0.3, 0.0, 0.0][st])
        setting('_DEF_MINLEN', ['hard', 'loose', 'five', 'smart', 'off', 'hard'][st])

        def py():
            out, h = DS._sample_defenders(board, seat, cur, decl, 2, ks)
            return [[a[d] for d in h] for a in out], h
        both('ds_sample_defenders', py, 'ds_sample_defenders', wire, view_args(kind, seat, known, board, cur, 2),
             seed=pi * 7 + 2, where=f'{kind} state={st}')
    setting('_OVERSAMPLE', 8)
    setting('_PLAY_AUCTION', True)
    setting('_DEF_PARTNER_W', 3.0)
    setting('_DEF_PARTNER_OPP', False)
    setting('_DEF_FIT_SOFT', 0.0)
    setting('_DEF_MINLEN', 'hard')
    costs = [float(rng.randrange(0, 7)) + (0.5 if rng.random() < 0.3 else 0.0) for _ in range(rng.randrange(1, 12))]
    k = rng.randrange(1, len(costs) + 1)
    w = rng.choice([0.1, 0.3, 0.5, 0.9])
    both('ds_soft_pick', lambda: DS._soft_pick(costs, k, w), 'ds_soft_pick', None, [[fb(c) for c in costs], k, w], seed=pi * 7 + 3)


def part_rollout(board, info, rng, pi, args):
    decl = board.contract.declarer
    trump = trump_of(board)
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    setting('_PLAY_AUCTION', False)
    for kind, seat, known, hidden in views(board, info):
        ks = None if known is None else {Seat(x) for x in known}
        random.seed(pi * 7 + 4)
        out, h = DS._sample_defenders_raw(board, seat, cur, decl, 2, ks)
        for a in out[:1]:
            cand = rng.choice(legal_cards(board, seat, cur))
            both('ds_rollout', lambda: DS._rollout(board, seat, cur, decl, trump, a, h, cand), 'ds_rollout', wire,
                 [int(seat), codes(cur), int(decl), tv(trump), [[int(d), a[d]] for d in h], [int(d) for d in h], cand.code52()],
                 where=kind)
        if kind == 'decl' and not cur:
            cands = legal_cards(board, seat, cur)
            setting('_PLAY_AUCTION', pi % 5 == 0)
            both('ds_best_lead', lambda: (lambda c: None if c is None else c.code52())(DS.best_lead(board, seat, decl, trump, cands, 3)),
                 'ds_best_lead', wire, [int(seat), int(decl), tv(trump), codes(cands), 3], seed=pi * 7 + 5)
            setting('_PLAY_AUCTION', False)
    setting('_PLAY_AUCTION', True)
    c = Card.from_code52(rng.randrange(52))
    both('ds_c52', lambda: DS._c52(c), 'ds_c52', None, [c.code52()], nontriv=lambda x: True)
    cs = [Card.from_code52(x) for x in rng.sample(range(52), 4)]
    ld = rng.randrange(4)
    tr = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
    both('ds_winner', lambda: DS._winner(cs, Seat(ld), tr), 'ds_winner', None, [codes(cs), ld, tv(tr)], nontriv=lambda x: True)
    sd, dc = rng.randrange(4), rng.randrange(4)
    kn = rng.choice([None, [rng.randrange(4), rng.randrange(4)]])
    both('ds_defending', lambda: DS._defending(Seat(sd), Seat(dc), None if kn is None else {Seat(x) for x in kn}), 'ds_defending',
         None, [sd, dc, kn], nontriv=lambda x: x == ('b', True))
    su = rng.randrange(5)
    both('ds_rank', lambda: DS._rank(Suit(su)), 'ds_rank', None, [su], nontriv=lambda x: True)
    cards = rng.sample(range(52), rng.randrange(0, 14))
    pl = rng.sample(range(52), rng.randrange(0, 10))
    both('ds_orig_stats', lambda: DS._orig_stats(cards, pl), 'ds_orig_stats', None, [cards, pl])
    L, H = stat_tables(rng)
    lens = [rng.randrange(0, 8) for _ in range(4)]
    hcp = rng.randrange(0, 20)
    both('ds_seat_lr', lambda: DS._seat_lr(L, H, lens, hcp), 'ds_seat_lr', None, [[fb(x) for x in L.reshape(-1).tolist()], [fb(x) for x in H.tolist()], lens, hcp])


def inject_learned(tabs, avail=True):
    LI.available = (lambda: avail)
    lead_sim._learned_view = (lambda board, seat, hand: (tabs, None)) if tabs is not None else (lambda board, seat, hand: None)
    rs.d_inject('li_avail', json.dumps(avail))
    rs.d_inject('learned_view', tabs_json(tabs) if tabs is not None else 'null')


def part_learned(board, info, rng, pi, args):
    decl = board.contract.declarer
    dummy = decl.partner()
    trump = trump_of(board)
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    real_av, real_view = LI.available, lead_sim._learned_view
    tabs = {i: stat_tables(rng) for i in (1, 2, 3)}
    for kind, seat, known, hidden in views(board, info):
        if kind != 'def':
            for mode in ('sample',):
                setting('_LEARNED_DEF', mode)
                inject_learned(tabs)
                both('ds_learned_defenders_decl', lambda: DS._learned_defenders(board, seat, cur, decl, 3, None), 'ds_learned_defenders',
                     wire, [int(seat), codes(cur), int(decl), 3, None], seed=pi * 7 + 6, nontriv=lambda x: True)
            setting('_LEARNED_DEF', 'off')
            continue
        ks = {Seat(x) for x in known}
        played = DS._played_by_seat(board, seat, cur)
        pj = [played[s] for s in ALL]
        for av in (True, False):
            inject_learned(tabs, av)
            both('ds_learned_tables', lambda: (lambda t: None if t is None else [[t[i][0].reshape(-1), t[i][1]] for i in (1, 2, 3)])(
                DS._learned_tables(board, seat, played)), 'ds_learned_tables', wire, [int(seat), pj],
                 nontriv=lambda x: x is not None)
        for mode, alpha in (('sample', 1.0), ('sample', 0.5), ('weight', 1.0), ('weight', 0.5)):
            setting('_LEARNED_DEF', mode)
            setting('_LEARNED_DEF_ALPHA', alpha)
            setting('_LEARNED_DEF_POOL', 4 if pi % 2 else 16)
            for avail in (True, False):
                inject_learned(tabs, avail)

                def py():
                    DS.LEARNED_LAST.clear()
                    r = DS._learned_defenders(board, seat, cur, decl, 3, ks)
                    return None if r is None else ([[a[d] for d in r[1]] for a in r[0]], r[1])
                p = both('ds_learned_defenders', py, 'ds_learned_defenders', wire, [int(seat), codes(cur), int(decl), 3, known],
                         seed=pi * 7 + 8, where=f'{mode} alpha={alpha} avail={avail}', nontriv=lambda x: x is not None)
                random.seed(pi * 7 + 8)
                DS.LEARNED_LAST.clear()
                pyrun(lambda: DS._learned_defenders(board, seat, cur, decl, 3, ks))
                py_last = sorted((k, canon(v)) for k, v in DS.LEARNED_LAST.items())
                rs.rust_random_seed(pi * 7 + 8)
                rsrun('ds_last_clear', None, [])
                rsrun('ds_learned_defenders', wire, [int(seat), codes(cur), int(decl), 3, known])
                rs_last = sorted((k, (('f', float.hex(float(v))) if t == 'f' else v)) for k, t, v in json.loads(rs.d_learned_last()))
                ST.check('LEARNED_LAST', ('ok', py_last), ('ok', rs_last), bool(py_last), f'{mode}')
            inject_learned(tabs, True)

            def py2():
                out, h = DS._sample_defenders(board, seat, cur, decl, 2, ks)
                return [[a[d] for d in h] for a in out], h
            both('ds_sample_defenders_learned', py2, 'ds_sample_defenders', wire, [int(seat), codes(cur), int(decl), 2, known],
                 seed=pi * 7 + 9, where=mode)
        setting('_LEARNED_DEF', 'play')
        setting('_LEARNED_DEF_ALPHA', 0.5)
        Lr, Hr = stat_tables(rng)
        hw = {x: round(rng.gauss(0, 0.4), 3) for x in range(52) if x % 13 <= 4 and rng.random() < 0.7}
        for avail in (True, False):
            PI.available = (lambda: avail)
            PI.tables = (lambda b, s, t: object())
            PI.uniform_tables = (lambda *a: object())
            PI.ratio_terms = (lambda tab, uni, free, **kw: (Lr, Hr, hw))
            rs.d_inject('play_infer', json.dumps({'available': avail, 'lr': [fb(x) for x in Lr.reshape(-1).tolist()],
                                                  'hr': [fb(x) for x in Hr.tolist()], 'hw': [[c, fb(w)] for c, w in hw.items()]}))
            hid = [s for s in ALL if s not in ks]
            decl_side = [int(s) for s in ks]
            both('ds_play_start', lambda: (lambda r: None if r is None else (
                [r[0][d] for d in hid], [sorted(r[1][d]) for d in hid], [r[2][d] for d in hid], r[3]))(
                DS._play_start(board, seat, cur, hid, ks, played)), 'ds_play_start', wire,
                [int(seat), codes(cur), [int(d) for d in hid], decl_side, pj], seed=pi * 7 + 10, nontriv=lambda x: x is not None)

            def py3():
                DS.LEARNED_LAST.clear()
                r = DS._play_defenders(board, seat, cur, decl, 3, hid, ks, played)
                return None if r is None else ([[a[d] for d in r[1]] for a in r[0]], r[1])
            both('ds_play_defenders', py3, 'ds_play_defenders', wire,
                 [int(seat), codes(cur), int(decl), 3, [int(d) for d in hid], decl_side, pj], seed=pi * 7 + 11,
                 where=f'avail={avail}', nontriv=lambda x: x is not None)

            def py4():
                out, h = DS._sample_defenders(board, seat, cur, decl, 2, ks)
                return [[a[d] for d in h] for a in out], h
            both('ds_sample_defenders_play', py4, 'ds_sample_defenders', wire, [int(seat), codes(cur), int(decl), 2, known],
                 seed=pi * 7 + 12, where=f'play avail={avail}')
    LI.available, lead_sim._learned_view = real_av, real_view
    rs.d_inject('li_avail', 'null')
    rs.d_inject('learned_view', 'null')
    rs.d_inject('play_infer', 'null')
    setting('_LEARNED_DEF', 'off')
    setting('_LEARNED_DEF_ALPHA', 1.0)
    setting('_LEARNED_DEF_POOL', 16)


def part_defender(board, info, rng, pi, args):
    decl = board.contract.declarer
    dummy = decl.partner()
    trump = trump_of(board)
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    rs.d_cache_clear()
    both('df_strain_i', lambda: DF._strain_i(trump), 'df_strain_i', None, [tv(trump)], nontriv=lambda x: True)
    both('df_pbn', lambda: DF._pbn({s: list(board.hands[s].cards) for s in ALL}), 'df_pbn', None, [hand_codes(board)])
    played = info['played']
    seat = info['to_play']
    strain_i = DF._strain_i(trump)
    if played >= args.dd_min_played:
        leader = Seat((seat - len(cur)) % 4)
        cache = {}
        hands = {s: list(board.hands[s].cards) for s in ALL}
        for rep in range(2):
            p = pyrun(lambda: (DF._dd_card(DDSolver(), strain_i, hands, seat, leader, cur, cache).code52(), len(cache)))
            r = rsrun('df_dd_card', None, [strain_i, hand_codes(board), int(seat), int(leader), codes(cur), pi])
            ST.check('df_dd_card', p, r, True, f'rep{rep}')
        if seat not in (decl, dummy):
            ks = {seat, dummy}
            setting('_PLAY_AUCTION', False)
            random.seed(pi * 7 + 13)
            out, h = DS._sample_defenders_raw(board, seat, cur, decl, 1, ks)
            if out:
                a = out[0]
                world = {s: ([Card.from_code52(x) for x in a[s]] if s in h else list(board.hands[s].cards)) for s in ALL}
                cand = rng.choice(legal_cards(board, seat, cur))
                cache2 = {}
                p = pyrun(lambda: DF._rollout(board, seat, cur, decl, trump, world, cand, DDSolver(), strain_i, cache2))
                r = rsrun('df_rollout', wire, [int(seat), codes(cur), int(decl), tv(trump), [codes(world[s]) for s in ALL],
                                               cand.code52(), strain_i, 1000000 + pi])
                ST.check('df_rollout', p, r, True)
            legal = legal_cards(board, seat, cur)
            both('df_best_defense', lambda: (lambda c: None if c is None else c.code52())(
                DF.best_defense(board, seat, cur, decl, trump, legal, DDSolver(), samples=2, time_budget=FAR)),
                'df_best_defense', wire, [int(seat), codes(cur), int(decl), tv(trump), codes(legal), 2, FAR], seed=pi * 7 + 14)
            setting('_PLAY_AUCTION', True)
        if not cur:
            h52 = {s: frozenset(codes(board.hands[s].cards)) for s in ALL}
            vul = board.vulnerability
            cache3 = {}
            p = pyrun(lambda: (DF.rollout_from(h52, seat, decl, trump, vul, DDSolver(), cache3), len(cache3)))
            r = rsrun('df_rollout_from', None, [[sorted(h52[s]) for s in ALL], int(seat), int(decl), tv(trump),
                                                None if vul is None else vul.value, 2000000 + pi])
            ST.check('df_rollout_from', p, r, True)


def amu_worlds(board, seat, cur, decl, rng, n, pi):
    dummy = decl.partner()
    if seat in (decl, dummy):
        known, ks = {decl, dummy}, None
    else:
        known, ks = {seat, dummy}, {seat, dummy}
    setting('_PLAY_AUCTION', False)
    random.seed(pi * 7 + 15)
    out, h = DS._sample_defenders_raw(board, seat, cur, decl, n, ks)
    setting('_PLAY_AUCTION', True)
    worlds = []
    for a in out:
        worlds.append({s: (frozenset(a[s]) if s in h else frozenset(codes(board.hands[s].cards))) for s in ALL})
    return worlds, known


def wj(worlds):
    return json.dumps([[sorted(w[s]) for s in ALL] for w in worlds])


def tb_py(log):
    def f(cards):
        cs = codes(cards)
        log.append(cs)
        r = tb_core(cs)
        return None if r is None else Card.from_code52(r)
    return f


def tb_rs(log):
    def f(cs):
        log.append(list(cs))
        return tb_core(cs)
    return f


def tb_core(cs):
    return cs[len(cs) // 2] if len(cs) % 3 != 0 else None


def part_amu(board, info, rng, pi, args):
    decl = board.contract.declarer
    dummy = decl.partner()
    trump = trump_of(board)
    cur = list(board.current_trick.cards) if board.current_trick else []
    seat = info['to_play']
    if info['played'] < args.amu_min_played:
        return
    worlds, known = amu_worlds(board, seat, cur, decl, rng, 3, pi)
    if len(worlds) < 2:
        return
    vul = board.vulnerability
    defending = seat not in (decl, dummy)
    st = pi % 8
    setting('_COLLAPSE', st != 3, AM)
    setting('_ORDER', st != 4, AM)
    setting('_SIGNAL_SAME_CLASS', st != 5, AM)
    setting('HANG_FACTOR', 3.0 if st != 6 else 1.0, AM.AlphaMu)
    kw = dict(depth=[2, 1, 2, 2, 2, 2, 2, 3][st], time_budget=FAR,
              biq_seats=({seat} if defending else None), defense_rollout_leaf=defending and st in (1, 2, 7),
              vul=vul, signal_margin=[0.0, 0.0, 0.15, 0.0, 0.1, 0.0, 0.0, 0.0][st],
              second_low_margin=[0.0, 0.0, 0.0, 0.65, 0.2, 0.3, 0.0, 0.0][st],
              solve_budget=[0, 0, 0, 0, 60, 25, 8, 0][st])
    py_inst = AM.AlphaMu(trump, decl, dds=DDSolver(), **kw)
    rs_inst = rs.AmuRs(tv(trump), int(decl), depth=kw['depth'], time_budget=FAR,
                       biq_seats=None if not defending else [int(seat)], defense_rollout_leaf=kw['defense_rollout_leaf'],
                       vul=None if vul is None else vul.value, signal_margin=kw['signal_margin'],
                       second_low_margin=kw['second_low_margin'], solve_budget=kw['solve_budget'])
    use_tb = st in (2, 3, 4, 5, 7)
    lp, lr_ = [], []
    t0 = time.time()
    p = pyrun(lambda: (lambda c: None if c is None else c.code52())(
        py_inst.choose(board, seat, cur, worlds, tiebreak=tb_py(lp) if use_tb else None)))
    try:
        r = ('ok', canon_rs(rs_inst.choose(int(seat), codes(cur), wj(worlds), tb_rs(lr_) if use_tb else None)))
    except Exception as e:
        r = ('exc', str(e)[:80])
    ST.check('am_choose', p, r, p[1] is not None, f'state {st}')
    ST.check('am_choose_tiebreak_calls', ('ok', canon(lp)), ('ok', canon(lr_)), bool(lp))
    ST.check('am_effort', ('ok', canon(py_inst.effort())), ('ok', canon(rs_inst.effort())), bool(py_inst.effort()))
    ST.check('am_state', ('ok', canon((py_inst._solves, py_inst.solves_used, py_inst.hang_guard_fired, py_inst.biq_ns, py_inst._roll_leaf,
                                       int(py_inst.dummy), tv(py_inst.trump), py_inst.strain))),
             ('ok', canon_rs(list(rs_inst.state()))), True)
    ST.n['am_time'] = ST.n.get('am_time', 0) + int((time.time() - t0) * 1000)
    if st in (0, 1, 2) and not cur:
        py2 = AM.AlphaMu(trump, decl, dds=DDSolver(), **{**kw, 'solve_budget': 0})
        rs2 = rs.AmuRs(tv(trump), int(decl), depth=kw['depth'], time_budget=FAR,
                       biq_seats=None if not defending else [int(seat)], defense_rollout_leaf=kw['defense_rollout_leaf'],
                       vul=None if vul is None else vul.value, signal_margin=kw['signal_margin'],
                       second_low_margin=kw['second_low_margin'], solve_budget=0)
        w0 = worlds[0]
        for leader in (Seat(rng.randrange(4)), seat):
            for rep in range(2):
                p = pyrun(lambda: py2._decl_future(w0, leader))
                sj, js = rs2.decl_future(json.dumps([sorted(w0[s]) for s in ALL]), int(leader))
                r = ('ok', canon_rs(json.loads(js))) if sj == 'ok' else ('exc', sj)
                ST.check('am_decl_future', p, r, True)
        ST.check('am_decl_future_solves', ('ok', py2._solves), ('ok', rs2.state()[0]), True)
        for s in ALL:
            if any(w0[s] for w in [w0]):
                trick52 = []
                ld = s
                p = pyrun(lambda: py2._defender_card(w0, s, ld, trick52))
                sj, js = rs2.defender_card(json.dumps([sorted(w0[x]) for x in ALL]), int(s), int(ld), trick52)
                ST.check('am_defender_card', p, ('ok', canon_rs(json.loads(js))) if sj == 'ok' else ('exc', sj), True)
        grp = [(i, dict(w)) for i, w in enumerate(worlds)]
        gjs = json.dumps([[i, [sorted(w[s]) for s in ALL]] for i, w in grp])
        ld = seat if not cur else Seat((seat - len(cur)) % 4)
        if not cur:
            for depth in (1, 2):
                p = pyrun(lambda: sorted(py2._play_trick(grp, ld, 0, depth).items()))
                sj, js = rs2.play_trick(gjs, int(ld), 0, depth)
                ST.check('am_play_trick', p, ('ok', canon_rs(json.loads(js))) if sj == 'ok' else ('exc', sj), True, f'depth {depth}')
            cs = AM._legal(worlds[0][seat], None)
            if cs:
                fc = [rng.choice(cs)]
                p = pyrun(lambda: sorted(py2._play_trick(grp, ld, 0, 1, fc).items()))
                sj, js = rs2.play_trick(gjs, int(ld), 0, 1, fc)
                ST.check('am_play_trick_forced', p, ('ok', canon_rs(json.loads(js))) if sj == 'ok' else ('exc', sj), True)
    if pi % 11 == 0:
        a = AM.AlphaMu(trump, decl, dds=DDSolver(), depth=2, time_budget=FAR, solve_budget=pi % 5 + 1)
        b = rs.AmuRs(tv(trump), int(decl), depth=2, time_budget=FAR, solve_budget=pi % 5 + 1)
        seqp, seqr = [], []
        for ph in (1 / 3, 1.0, 0.5):
            a._start_phase(ph)
            b.start_phase(ph)
            for _ in range(8):
                try:
                    a._tick()
                    seqp.append(0)
                except AM._Budget:
                    seqp.append(1)
                seqr.append(1 if b.tick() else 0)
        ST.check('am_tick_phase', ('ok', seqp), ('ok', seqr), sum(seqp) > 0)
        ST.check('am_tick_effort', ('ok', a.effort()), ('ok', list(b.effort())), True)


def part_misc(board, info, rng, pi, args):
    n = rng.randrange(0, 14)
    cs = rng.sample(range(52), n)
    hand = frozenset(cs)
    lead = rng.choice([None, 0, 1, 2, 3])
    both('am_legal', lambda: AM._legal(hand, lead), 'am_legal', None, [sorted(cs), lead])
    base = rng.randrange(0, 4)
    cs2 = sorted({base * 13 + r for r in rng.sample(range(13), rng.randrange(2, 10))} | set(rng.sample(range(52), rng.randrange(0, 6))))
    if rng.random() < 0.5:
        rng.shuffle(cs2)
    both('am_runs', lambda: [(r, v) for r, v in AM._runs(cs2).items()], 'am_runs', None, [cs2])
    both('am_collapse', lambda: AM._collapse(cs2), 'am_collapse', None, [cs2])
    seats = [rng.randrange(4) for _ in range(4)]
    cards4 = [(Seat(s), c) for s, c in zip(seats, rng.sample(range(52), 4))]
    tr = rng.choice([None, 0, 1, 2, 3])
    both('am_trick_winner', lambda: AM._trick_winner(cards4, tr), 'am_trick_winner', None,
         [[[int(s), c] for s, c in cards4], tr], nontriv=lambda x: True)
    allc = rng.sample(range(52), 52)
    sizes = [rng.randrange(0, 14) for _ in range(4)]
    parts, k = [], 0
    for sz in sizes:
        parts.append(allc[k:k + sz])
        k += sz
        if k > 52:
            break
    if len(parts) == 4:
        hs = {Seat(i): frozenset(p) for i, p in enumerate(parts)}
        both('am_pbn', lambda: AM._pbn(hs), 'am_pbn', None, [[sorted(p) for p in parts]], nontriv=lambda x: True)
    a, b = rng.sample(range(52), 2)
    led = rng.randrange(52) // 13
    both('am_beats52', lambda: AM._beats52(a, b, led, tr), 'am_beats52', None, [a, b, led, tr], nontriv=lambda x: True)
    t2 = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
    both('am_strain_i', lambda: AM._strain_i(t2), 'am_strain_i', None, [tv(t2)], nontriv=lambda x: True)


def part_env(board, info, rng, pi, args):
    decl = board.contract.declarer
    trump = trump_of(board)
    cur = list(board.current_trick.cards) if board.current_trick else []
    wire = board_to_wire(board)
    real = (LI.available, lead_sim._learned_view, PI.available, PI.tables, PI.uniform_tables, PI.ratio_terms)
    tabs = {i: stat_tables(rng) for i in (1, 2, 3)}
    inject_learned(tabs)
    Lr, Hr = stat_tables(rng)
    hw = {x: round(rng.gauss(0, 0.4), 3) for x in range(52) if x % 13 <= 4}
    PI.available, PI.tables, PI.uniform_tables = (lambda: True), (lambda b, s, t: object()), (lambda *a: object())
    PI.ratio_terms = lambda tab, uni, free, **kw: (Lr, Hr, hw)
    rs.d_inject('play_infer', json.dumps({'available': True, 'lr': [fb(x) for x in Lr.reshape(-1).tolist()],
                                          'hr': [fb(x) for x in Hr.tolist()], 'hw': [[c, fb(w)] for c, w in hw.items()]}))
    for kind, seat, known, hidden in views(board, info):
        ks = None if known is None else {Seat(x) for x in known}
        for dfn in (False, True):
            both('env_min_lengths_eff', lambda: mins_l(DS._min_lengths_eff(board, hidden, dfn)), 'ds_min_lengths_eff', wire,
                 [[int(s) for s in hidden], dfn])

        def py():
            out, h = DS._sample_defenders(board, seat, cur, decl, 2, ks)
            return [[a[d] for d in h] for a in out], h
        both('env_sample_defenders', py, 'ds_sample_defenders', wire, view_args(kind, seat, known, board, cur, 2), seed=pi * 7 + 20)
    if info['played'] >= args.amu_min_played and pi % args.heavy_every == 0:
        seat = info['to_play']
        worlds, known = amu_worlds(board, seat, cur, decl, rng, 3, pi)
        if len(worlds) >= 2:
            defending = seat not in (decl, decl.partner())
            py_inst = AM.AlphaMu(trump, decl, dds=DDSolver(), depth=2, time_budget=FAR, biq_seats=({seat} if defending else None),
                                 signal_margin=0.1, second_low_margin=0.3)
            rs_inst = rs.AmuRs(tv(trump), int(decl), depth=2, time_budget=FAR, biq_seats=[int(seat)] if defending else None,
                               signal_margin=0.1, second_low_margin=0.3)
            lp, lr_ = [], []
            p = pyrun(lambda: (lambda c: None if c is None else c.code52())(py_inst.choose(board, seat, cur, worlds, tiebreak=tb_py(lp))))
            r = ('ok', canon_rs(rs_inst.choose(int(seat), codes(cur), wj(worlds), tb_rs(lr_))))
            ST.check('env_am_choose', p, r, p[1] is not None)
            ST.check('env_am_tiebreak_calls', ('ok', canon(lp)), ('ok', canon(lr_)), bool(lp))
    (LI.available, lead_sim._learned_view, PI.available, PI.tables, PI.uniform_tables, PI.ratio_terms) = real
    rs.d_inject('li_avail', 'null')
    rs.d_inject('learned_view', 'null')
    rs.d_inject('play_infer', 'null')


PART_FN = {'env': part_env, 'minlen': part_minlen, 'raw': part_raw, 'sample': part_sample, 'rollout': part_rollout, 'learned': part_learned,
           'defender': part_defender, 'amu': part_amu, 'misc': part_misc}

def corpus_paths(seeds):
    return [os.path.join(CORPUS, f'{s}_{n}.jsonl.zst') for n in seeds for s in SYSNAMES]


def run(args):
    global ST
    ST = Stats(args.show)
    si, sn = (int(x) for x in args.slice.split('/'))
    parts = args.parts.split(',') if args.parts else PARTS
    if args.env_run:
        parts = ['env']
    seeds = [int(x) for x in args.seeds.split(',')]
    paths = corpus_paths(seeds)
    pi = 0
    t0 = time.time()
    for path in paths:
        if not os.path.exists(path):
            print('missing corpus file', path)
            continue
        for board, info in play_positions([path], per_file=args.per_file, seed=seeds[0] * 31 + len(path)):
            pi += 1
            if pi % sn != si:
                continue
            rng = random.Random(pi * 1000003 + 17)
            for part in parts:
                if part in ('amu', 'defender') and pi % args.heavy_every:
                    continue
                if part == 'sample' and pi % args.sample_every:
                    continue
                if part == 'learned' and pi % args.learned_every:
                    continue
                PART_FN[part](board, info, rng, pi, args)
        if args.verbose:
            print(f'  {os.path.basename(path)} done at {time.time() - t0:.0f}s, position {pi}', flush=True)
    return ST, pi


def merge(rows):
    tot = {}
    for r in rows:
        for k in ('n', 'bad', 'exc', 'triv'):
            for name, v in r[k].items():
                tot.setdefault(k, {})[name] = tot.get(k, {}).get(name, 0) + v
    return tot


def report(tot, positions):
    names = sorted(tot.get('n', {}))
    mism = 0
    thin = []
    for k in names:
        n, b, e, t = tot['n'][k], tot.get('bad', {}).get(k, 0), tot.get('exc', {}).get(k, 0), tot.get('triv', {}).get(k, 0)
        mism += b
        if k not in ('am_time',) and t == 0 and b == 0:
            thin.append(k)
        if k == 'am_time':
            continue
        print(f'{"OK  " if b == 0 else "DIFF"} {k}: {n} checks, {t} non-trivial, {b} mismatches, {e} python exceptions')
    print(f'positions {positions}, checks {sum(v for k, v in tot["n"].items() if k != "am_time")}, TOTAL mismatches {mism}')
    if thin:
        print('functions with no non-trivial result:', ', '.join(thin))
    return mism, thin


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=300)
    ap.add_argument('--seeds', default='7,8')
    ap.add_argument('--parts', default='')
    ap.add_argument('--jobs', type=int, default=1)
    ap.add_argument('--slice', default='0/1')
    ap.add_argument('--show', type=int, default=6)
    ap.add_argument('--heavy-every', type=int, default=5, help='amu / defender parts on every Nth position')
    ap.add_argument('--sample-every', type=int, default=4)
    ap.add_argument('--learned-every', type=int, default=3)
    ap.add_argument('--dd-min-played', type=int, default=20)
    ap.add_argument('--amu-min-played', type=int, default=26)
    ap.add_argument('--verbose', action='store_true')
    ap.add_argument('--child', action='store_true')
    ap.add_argument('--env-run', action='store_true', help='the env part only (the module defaults as the environment set them)')
    ap.add_argument('--real-nopeek', action='store_true', help='rollouts call the real nopeek.decide (Python and Rust), not the stand-in')
    ap.add_argument('--env-states', action='store_true', help='re-run the env part under each of ENV_STATES')
    args = ap.parse_args()
    if args.env_states:
        rc = 0
        for envs in ENV_STATES:
            env = dict(os.environ)
            env.update(envs)
            cmd = [sys.executable, os.path.abspath(__file__), '--env-run', '--jobs', str(max(1, args.jobs)), '--per-file', str(args.per_file),
                   '--seeds', args.seeds, '--show', str(args.show), '--heavy-every', str(args.heavy_every),
                   '--amu-min-played', str(args.amu_min_played)]
            out = subprocess.run(cmd, env=env, capture_output=True, text=True).stdout
            tail = [ln for ln in out.splitlines() if ln.startswith(('FAIL', '  python', '  rust', 'DIFF', 'positions', 'functions'))]
            mism = [ln for ln in tail if ln.startswith('positions')]
            print(f'env state {envs}: ' + (mism[-1] if mism else 'NO RESULT\n' + out[-400:]))
            for ln in tail:
                if not ln.startswith('positions'):
                    print('   ', ln)
            rc |= 0 if mism and mism[-1].endswith('mismatches 0') else 1
        return rc
    if args.jobs > 1 and not args.child:
        t0 = time.time()
        procs = []
        for i in range(args.jobs):
            cmd = [sys.executable, os.path.abspath(__file__), '--child', '--slice', f'{i}/{args.jobs}', '--per-file', str(args.per_file),
                   '--seeds', args.seeds, '--parts', args.parts, '--show', str(args.show), '--heavy-every', str(args.heavy_every),
                   '--sample-every', str(args.sample_every), '--learned-every', str(args.learned_every),
                   '--dd-min-played', str(args.dd_min_played), '--amu-min-played', str(args.amu_min_played)] + (['--env-run'] if args.env_run else [])
            procs.append(subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True))
        rows, positions, rc = [], 0, 0
        for p in procs:
            out, _ = p.communicate()
            for line in out.splitlines():
                if line.startswith('RESULT '):
                    d = json.loads(line[7:])
                    rows.append(d)
                    positions = max(positions, d['positions'])
                else:
                    print(line)
            rc |= p.returncode
        tot = merge(rows)
        mism, thin = report(tot, positions)
        print(f'elapsed {time.time() - t0:.0f}s, child exit codes OR {rc}')
        return 1 if (mism or thin or rc) else 0
    st, pi = run(args)
    if args.child:
        print('RESULT ' + json.dumps({'n': st.n, 'bad': st.bad, 'exc': st.exc, 'triv': st.triv, 'positions': pi}))
        return 0
    tot = merge([{'n': st.n, 'bad': st.bad, 'exc': st.exc, 'triv': st.triv}])
    mism, thin = report(tot, pi)
    return 1 if (mism or thin) else 0


if __name__ == '__main__':
    sys.exit(main())
