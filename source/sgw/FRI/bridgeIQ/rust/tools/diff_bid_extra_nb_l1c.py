#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import itertools
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
import diff_bid_extra_nb_l0 as L0
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

ADAPTERS = ['_respond_to_1nt', '_respond_to_2nt', '_respond_to_strong_2c', '_respond_to_strong_2c_neg2d',
            '_respond_to_weak_two', '_respond_to_preempt', '_respond_to_minor', '_respond_to_major',
            '_xfer_4c_4m', '_stayman_2nt_game', '_xfer_2nt_sa', '_prec_1c_resp2', '_prec_1c1d_resp2',
            '_multi_landy_overcall', '_overcall_over_preempt', '_overcall_strong_1c', '_adv_after_cue']
EXTRAS = ['_respond_to_1nt', '_respond_to_2nt', '_xfer_4c_4m', '_nt_top_inv_game', '_stayman_2nt_game',
          '_p1c1d_nt_rebid', '_precision_2c_rebid', '_precision_2d_rebid', '_precision_2d_relay_followup',
          '_stayman_3s_slam_try', '_jacoby_3m_cont', '_weak_two_2nt_rebid', '_nmf_responder_rebid',
          '_minor_3m_seq', '_multi_landy_overcall', '_advance_new_suit_or_nt', '_legalize_bid']
PORTED = sorted(set(ADAPTERS) | set(EXTRAS))
SYSTEMS = ['SAYC', 'TwoOverOne', 'StandardAcol', 'StandardFrench', 'Precision90M', 'Rival']

ROLES = ['me', 'lho', 'pd', 'rho']
SUITS = 'SHDC'
RANKS = 'AKQJT98765432'


def tup(b):
    if b is None:
        return None
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def canon(x):
    if isinstance(x, tuple) and not (x and x[0] == 'Bid'):
        return tuple(canon(y) for y in x)
    return D.canon(x)

def rand_hand(rng):
    mode = rng.random()
    if mode < 0.4:
        cards = list(range(52))
        rng.shuffle(cards)
        cards = cards[:13]
    else:
        hon = rng.choice([0.0, 1.0, 3.0, 6.0])
        stack = [rng.choice([0.0, 0.0, 1.0, 3.0, 8.0]) for _ in range(4)]
        keyed = []
        for c in range(52):
            s, r = divmod(c, 13)
            w = 1.0 + (hon if r < 4 else 0.0) * (4 - r) / 2 + stack[s]
            keyed.append((rng.random() ** (1.0 / w), c))
        keyed.sort(reverse=True)
        cards = [c for _, c in keyed[:13]]
    by = [[], [], [], []]
    for c in sorted(cards):
        by[c // 13].append(RANKS[c % 13])
    return '.'.join(''.join(x) for x in by)


def deal_for(rng, me_hand):
    return me_hand

def build(spec, rng):
    ri = rng.randrange(4)
    seq = []
    for item in spec:
        role, call = item[0], item[1]
        alert = item[2] if len(item) > 2 else False
        expl = item[3] if len(item) > 3 else ('x' if call not in ('P',) and rng.random() < 0.3 else '')
        guard = 0
        while ROLES[ri] != role:
            seq.append(['P', False, '', ''])
            ri = (ri + 1) % 4
            guard += 1
        seq.append([call, alert, expl, ''])
        ri = (ri + 1) % 4
    while ROLES[ri] != 'me':
        seq.append(['P', False, '', ''])
        ri = (ri + 1) % 4
    return seq


def pick(rng, xs):
    return rng.choice(xs)


def opp_call(rng, role, p_none=0.6):
    if rng.random() < p_none:
        return []
    c = pick(rng, ['X', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '4H', 'XX', 'P'])
    return [(role, c)]


def mk(rng, fam):
    s = []
    if fam == 'weak2':
        o = pick(rng, ['2H', '2S', '2D', '2H', '2S', '2C'])
        s = [('pd', o, rng.random() < 0.2)] + opp_call(rng, 'rho', 0.5)
        if rng.random() < 0.15:
            s = opp_call(rng, 'lho', 0.3)[:1] + s
    elif fam == 'weak2_me':
        o = pick(rng, ['2H', '2S', '2D'])
        s = [('me', o)] + opp_call(rng, 'lho', 0.7) + [('pd', pick(rng, ['2NT', '2NT', '3H', '3S', '4H', '3NT', '2S', 'X']))] + opp_call(rng, 'rho', 0.8)
    elif fam == 'preempt':
        o = pick(rng, ['3C', '3D', '3H', '3S', '4C', '4D', '4H', '4S', '3NT'])
        s = [('pd', o)] + opp_call(rng, 'rho', 0.55)
    elif fam == 'minor':
        o = pick(rng, ['1C', '1D', '1C', '1D', '2C', '2D'])
        s = [('pd', o, rng.random() < 0.2)] + opp_call(rng, 'rho', 0.55)
        if rng.random() < 0.2:
            s += [('me', pick(rng, ['1H', '1S', 'P', '1NT', '2C'])), ('pd', pick(rng, ['1H', '1S', '1NT', '2D', '2C', '3C'])), ] + opp_call(rng, 'rho', 0.7)
    elif fam == 'major':
        o = pick(rng, ['1H', '1S'])
        s = [('pd', o)] + opp_call(rng, 'rho', 0.55)
        if rng.random() < 0.2:
            s += [('me', pick(rng, ['1NT', '2C', '2D', 'P', '2H', '2S', '3H'])), ('pd', pick(rng, ['2H', '2S', '1NT', '2C', '2D', '3C', '3H', '2NT']))] + opp_call(rng, 'rho', 0.7)
    elif fam == 'nt1':
        s = [('pd', '1NT', rng.random() < 0.1)] + opp_call(rng, 'rho', 0.6)
    elif fam == 'nt2':
        s = [('pd', pick(rng, ['2NT', '2NT', '1NT']))] + opp_call(rng, 'rho', 0.7)
    elif fam == 'xfer4c':
        s = [('pd', '1NT'), ('me', '2D', True), ('pd', pick(rng, ['2H', '3H', '2H', '2S'])), ('me', pick(rng, ['P', '3S', '2NT', '3NT', '4D', '3C'])),
             ('pd', pick(rng, ['4C', '4C', '4D', '3NT'])),]
        if rng.random() < 0.15:
            s.insert(rng.randrange(1, 4), ('rho', pick(rng, ['X', '2C', 'P'])))
    elif fam == 'stayman2nt':
        s = [(pick(rng, ['pd', 'pd', 'pd', 'me']), '2NT'), ('me', '3C', True), ('pd', pick(rng, ['3H', '3S', '3D', '3H', '3S']))] + opp_call(rng, 'rho', 0.85)
        if s[0][0] == 'me':
            s = [('me', '2NT'), ('pd', '3C', True), ('me', pick(rng, ['3H', '3S', '3D']))]
    elif fam == 'stayman3s':
        lv = pick(rng, [1, 2])
        s = [('me', f'{lv}NT'), ('pd', f'{lv + 1}C', True), ('me', pick(rng, [f'{lv + 1}D', f'{lv + 1}H', f'{lv + 1}H', f'{lv + 1}S'])),
             ('pd', pick(rng, ['3S', '3S', '3NT', '4H', '3H']))]
        if rng.random() < 0.15:
            s.insert(rng.randrange(1, 5), ('rho', pick(rng, ['X', '2C', 'P'])))
        if rng.random() < 0.4:
            s[2] = ('me', f'{lv + 1}H')
    elif fam == 'jacoby3m':
        m = pick(rng, ['H', 'S'])
        sh = pick(rng, ['3C', '3D', '3H', '3S', '4C', '4D', 'X', '3NT'])
        s = [('me', f'1{m}'), ('pd', '2NT', True), ('me', sh), ('pd', pick(rng, [f'3{m}', f'3{m}', '3NT', '4' + m, '3S']))]
        if rng.random() < 0.15:
            s.insert(rng.randrange(1, 4), ('rho', pick(rng, ['X', '2C', 'P'])))
        if rng.random() < 0.2:
            sw = {'me': 'pd', 'pd': 'me', 'rho': 'lho', 'lho': 'rho'}
            s = [(sw[x[0]], *x[1:]) for x in s]
    elif fam == 'minor3m':
        m = pick(rng, ['C', 'D'])
        mj = pick(rng, ['H', 'S'])
        opener = pick(rng, ['me', 'pd'])
        resp = 'pd' if opener == 'me' else 'me'
        chain = [(opener, f'1{m}', m == 'C' and rng.random() < 0.4), (resp, f'1{mj}'), (opener, f'2{m}'), (resp, f'3{m}')]
        k = pick(rng, [2, 3, 4, 4, 4])
        s = chain[:k]
        if rng.random() < 0.12:
            s.insert(rng.randrange(1, len(s) + 1), ('lho', pick(rng, ['X', '1S', 'P'])))
        if rng.random() < 0.1:
            s.append((pick(rng, ['me', 'pd']), pick(rng, ['3NT', '4H', 'P', '3H', '4S'])))
    elif fam == 'xfer2nt':
        op = pick(rng, ['me', 'pd'])
        re_ = 'pd' if op == 'me' else 'me'
        b1 = pick(rng, ['2D', '2H', '2D', '2H', '2S'])
        M = 'H' if b1 == '2D' else 'S'
        chain = [(op, '1NT'), (re_, b1, True), (op, pick(rng, ['2NT', '2NT', '2' + M, '3' + M, 'X'])), (re_, pick(rng, ['3' + b1[1], '3' + b1[1], '3' + M, 'P'])),
                 (op, pick(rng, ['3' + M, '3' + M, '3NT'])), (re_, pick(rng, ['3' + M, '4NT', '4' + M, 'P'])), (op, pick(rng, ['5D', '4' + M, 'P']))]
        s = chain[:pick(rng, [2, 2, 3, 3, 4, 5, 5, 6, 7])]
    elif fam == 'xfer2nt_full' or fam == 'xfer2nt_open':
        b1 = pick(rng, ['2D', '2H'])
        M = 'H' if b1 == '2D' else 'S'
        if fam == 'xfer2nt_open':
            s = [('me', '1NT'), ('pd', b1, True)]
        else:
            s = [('pd', '1NT'), ('me', b1, True), ('pd', '2NT'), ('me', '3' + b1[1]), ('pd', '3' + M)]
            if rng.random() < 0.5:
                s = s[:3] if rng.random() < 0.5 else s
    elif fam == 'p2c':
        s = [('me', '2C'), ('pd', pick(rng, ['2D', '2H', '2S', '2NT', '3C', '3NT', '3D', '4H']))] + opp_call(rng, 'rho', 0.9)
    elif fam == 'p2d':
        s = [('me', '2D', True), ('pd', pick(rng, ['2H', '2S', '2NT', '3H', '3S', '4H', '4S', '3C', 'P', '3NT']))] + opp_call(rng, 'rho', 0.9)
    elif fam == 'p2d_relay':
        s = [('pd', '2D', True), ('me', '2NT'), ('pd', pick(rng, ['3C', '4C', '3D', '3NT', '3H', '3S', '4H', '2H']))] + opp_call(rng, 'rho', 0.9)
    elif fam == 'p1c_resp':
        a = pick(rng, ['1H', '1S', '1NT', '2C', '2D', '1D', '2H'])
        r = pick(rng, ['2C', '2D', '2H', '2S', '2NT', '3C', '2D', '2H', '2S', 'X'])
        ex = pick(rng, ['', 'x', '1C-1H-1S: five+ spades', '1C-1H-1S: five+ spades'])
        s = [('pd', '1C', True), ('me', a, rng.random() < 0.3), ('pd', r, rng.random() < 0.3, ex)] + opp_call(rng, 'rho', 0.9)
    elif fam == 'p1c1d':
        r = pick(rng, ['1H', '1S', '2C', '2D', '1NT', '2H', '3C'])
        s = [('pd', '1C', True), ('me', '1D', rng.random() < 0.2), ('pd', r, rng.random() < 0.25)] + opp_call(rng, 'rho', 0.9)
    elif fam == 'p1c1d_me':
        mm = pick(rng, ['1H', '1S', '1H', '1S', '1NT', '2C'])
        s = [('me', '1C', True), ('pd', '1D', rng.random() < 0.1), ('me', mm), ('pd', pick(rng, ['1NT', '1NT', '1NT', '2D', '3C']))] + opp_call(rng, 'lho', 0.9)
        if rng.random() < 0.2:
            s.insert(rng.randrange(1, 4), ('rho', pick(rng, ['X', 'P'])))
    elif fam == 's1c':
        s = [(pick(rng, ['rho', 'rho', 'lho']), '1C', True)] + opp_call(rng, 'lho' if rng.random() < 0.5 else 'rho', 0.7)
        if rng.random() < 0.15:
            s = [('rho', 'P')] + s
    elif fam == 'overpre':
        o = pick(rng, ['3C', '3D', '3H', '3S', '4C', '4D', '3C', '3D', '3H', '3S', '3NT', '1NT', '4H'])
        mode = rng.random()
        if mode < 0.45:
            s = [('rho', o)]
        elif mode < 0.8:
            s = [('lho', o), ('pd', 'P'), ('rho', 'P')]
        else:
            s = [('lho', o), ('pd', pick(rng, ['P', 'X', '4C'])), ('rho', pick(rng, ['P', '4H', 'X']))]
    elif fam == 'cue':
        opp = pick(rng, ['lho', 'rho'])
        oc = pick(rng, ['1C', '1D', '1H', '1S'])
        sc_ = oc[1]
        pd_ = pick(rng, ['1H', '1S', '2C', '2D', 'X', '1NT', '2H', '1D'])
        cue = pick(rng, [f'2{sc_}', f'3{sc_}', f'2{sc_}', f'2{sc_}', '2H', '3C', 'X'])
        s = [(opp, oc)]
        if opp == 'lho':
            s = [('lho', oc)]
        s += [('pd', pd_)] + opp_call(rng, 'rho' if opp == 'lho' else 'lho', 0.5)
        s += [('me', cue)]
        nxt = pick(rng, ['P', 'X', 'X', 'X', '3C', '4H', '2S'])
        s += [('lho', nxt)]
        pc = pick(rng, ['2H', '2S', '2NT', '3H', '3S', '3C', '3D', '4H', 'P', 'P', 'P', 'X', '1S', '2D', '3NT', '4S'])
        s += [('pd', pc)]
        if rng.random() < 0.4:
            s += [('rho', pick(rng, ['P', 'P', 'X', '4C', '3S']))]
        if rng.random() < 0.15:
            s += [('me', pick(rng, ['P', '3H']))]
    elif fam == 'advance':
        opp = 'rho' if rng.random() < 0.6 else 'lho'
        oc = pick(rng, ['1C', '1D', '1H', '1S', '1NT', '2H', '2S'])
        s = [(opp, oc)]
        if opp == 'lho':
            s = [('lho', oc)]
        s += [('pd', pick(rng, ['1H', '1S', '2C', '2D', '1NT', '2H', '1D', '3C']))] + opp_call(rng, 'rho', 0.6)
        if rng.random() < 0.1:
            s += [('me', pick(rng, ['P', '1NT'])), ('rho', 'P'), ('pd', 'P'), ('lho', 'P')]
    elif fam == 'slam7':
        s = [('rho', pick(rng, ['6NT', '7C', '7D', '7H', '7S', '7NT', '6S', '5NT']))]
    elif fam == 'nmf':
        s = [('pd', pick(rng, ['1H', '1S'])), ('me', pick(rng, ['1NT', '2C', '2D'])), ('pd', pick(rng, ['2H', '2S', '2NT', '3H', '3NT']))]
    else:
        raise KeyError(fam)
    return s


FAMS = ['weak2', 'weak2_me', 'preempt', 'minor', 'major', 'nt1', 'nt2', 'xfer4c', 'stayman2nt', 'stayman3s', 'jacoby3m',
        'minor3m', 'xfer2nt', 'p2c', 'p2d', 'p2d_relay', 'p1c_resp', 'p1c1d', 'p1c1d_me', 's1c', 'overpre', 'cue', 'advance', 'nmf', 'slam7', 'xfer2nt_full', 'xfer2nt_open']


def synth_bids_small():
    out = []
    for level in range(1, 8):
        for su in (0, 1, 2, 3, 4):
            out.append(Bid(level=level, suit=Suit(su), explanation='x', alert=(level + su) % 3 == 0))
    out += [Bid(is_pass=True), Bid(is_double=True), Bid(is_redouble=True)]
    return out


SYN = synth_bids_small()


def positions(rng, reps, corpus_recs, limit):
    for fam in FAMS:
        for i in range(reps * 3 if fam.startswith('xfer2nt') else reps):
            spec = mk(rng, fam)
            calls = build(spec, rng)
            if len(calls) > 24:
                continue
            yield {'system': 'Precision90M' if fam.startswith('xfer2nt') and rng.random() < 0.85 else pick(rng, SYSTEMS), 'hand': rand_hand(rng), 'seat': rng.randrange(4), 'vul': pick(rng, ['None', 'N-S', 'E-W', 'Both']),
                   'calls': calls, 'fam': fam}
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

class Cov:
    def __init__(self, names):
        self.names = set(names)
        self.executed = {}
        self.codes = {}
        mon = sys.monitoring
        self.tool = mon.COVERAGE_ID
        mon.use_tool_id(self.tool, 'l1c')
        mon.register_callback(self.tool, mon.events.LINE, self.on_line)
        for n in names:
            f = getattr(nb, n)
            self.collect(f.__code__, n)
            mon.set_local_events(self.tool, f.__code__, mon.events.LINE)
        self.walk_set()

    def collect(self, code, root):
        self.codes[code] = root
        for c in code.co_consts:
            if hasattr(c, 'co_code'):
                self.collect(c, root)

    def walk_set(self):
        mon = sys.monitoring
        for code in self.codes:
            mon.set_local_events(self.tool, code, mon.events.LINE)

    def on_line(self, code, line):
        root = self.codes.get(code)
        if root is not None:
            self.executed.setdefault(root, set()).add(line)
        return sys.monitoring.DISABLE

    def report(self):
        import linecache
        bad = 0
        for n in sorted(self.names):
            f = getattr(nb, n)
            lines = set()
            for code, root in self.codes.items():
                if root == n:
                    for _, _, ln in code.co_lines():
                        if ln:
                            lines.add(ln)
            first = f.__code__.co_firstlineno
            miss = sorted(l for l in lines - self.executed.get(n, set()) if l > first)
            src = [(l, linecache.getline(nb.__file__, l).rstrip()) for l in miss]
            src = [(l, t) for l, t in src if t.strip() and not t.strip().startswith(('#', '"""', "'''"))]
            if src:
                bad += len(src)
                print(f'  NOT EXECUTED in {n}: {len(src)} lines')
                for l, t in src[:40]:
                    print(f'      {l}: {t[:110]}')
        return bad

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--reps', type=int, default=600)
    ap.add_argument('--limit', type=int, default=0, help='corpus decision points (0 = none)')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--per-file', type=int, default=0, help='corpus decision points per file (instead of --limit)')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--seed', type=int, default=20261201)
    ap.add_argument('--coverage', action='store_true')
    ap.add_argument('--only', nargs='*')
    a = ap.parse_args()
    rng = random.Random(a.seed)
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_2.jsonl.zst')))
    corpus_recs = D.records(paths, a.per_file) if (a.limit or a.per_file) else iter(())
    cov = Cov(PORTED) if a.coverage else None
    stats = {}
    seen = {}
    shown = [0]
    adapters = {n: getattr(nb, n) for n in ADAPTERS}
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
            r = re.sub(r'\d', '#', r[7]) + str(r[1:3])[:0]
        seen.setdefault(key, set()).add(repr(r)[:80])
        if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
            s[1] += 1
            if shown[0] < a.show:
                shown[0] += 1
                print(f'FAIL {key} {label}:\n  python {py!r}\n  rust   {rs!r}')

    points = 0
    for pos in positions(rng, a.reps, corpus_recs, a.limit):
        system_name = pos['system']
        system = sysobj.setdefault(system_name, D.get_system(system_name))
        seat = Seat(pos['seat'])
        calls = pos['calls']
        dealer = Seat(pos['dealer']) if 'dealer' in pos else Seat((int(seat) - len(calls)) % 4)
        vul = Vulnerability(pos['vul'])
        auction, auction_in = [], []
        for (call, alert, expl, reason) in calls:
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            auction_in.append((b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble, bool(alert), expl, reason))
        hand = Hand.from_pbn(pos['hand'])
        state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
        e = nb.evaluate_hand(hand)
        ci = ([c.code52() for c in hand.cards], int(seat), int(dealer), vul.value, list(auction_in), system_name, D.SYSTEMS_DIR)
        lab = f'{pos["fam"]} {system_name} seat {int(seat)} auction {[c[0] for c in calls]} hand {pos["hand"]}'
        points += 1

        def rsx(name, args):
            return lambda: biq_rs.nb_l1c_extra_call(name, *ci, tuple(args))

        ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
        for n in ADAPTERS:
            f, order = D.resolve('native_bidder.' + n)
            check(n, ci, lambda: f(*[ctx[o] for o in order]),
                  lambda: biq_rs.bidder_call('native_bidder.' + n, *ci[:3], vul.value, ci[4], system_name, D.SYSTEMS_DIR), lab)

        for kind, ctor in ((0, lambda s: s), (1, nb._NTOvercallRange), (2, nb._NTOvercallRange16)):
            v = ctor(system)
            check('_respond_to_1nt', ci, lambda: nb._respond_to_1nt(e, v), rsx('_respond_to_1nt', [kind]), lab + f' view {kind}')
            check('_respond_to_2nt', ci, lambda: nb._respond_to_2nt(e, v), rsx('_respond_to_2nt', [kind]), lab + f' view {kind}')
            check('_xfer_4c_4m', ci, lambda: nb._xfer_4c_4m(state, e, v), rsx('_xfer_4c_4m', [kind]), lab + f' view {kind}')
            th = nb._nt_response_thresholds(v)
            for hc in {e.hcp, th['invite_hi'], th['invite_hi'] + 1}:
                check('_nt_top_inv_game', ci, lambda: nb._nt_top_inv_game(state, hc, v), rsx('_nt_top_inv_game', [hc, kind]), lab + f' view {kind} hcp {hc}')
        check('_nt_top_inv_game', ci, lambda: nb._nt_top_inv_game(state, e.hcp, None), rsx('_nt_top_inv_game', [e.hcp, -1]), lab)

        for none_, a2c, a1c in ((False, False, False), (True, False, False), (False, True, False), (False, False, True)):
            st2 = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
            if a2c:
                st2._nt_after_2c = True
            if a1c:
                st2._nt_after_1c = 2
            check('_stayman_2nt_game', ci, lambda: nb._stayman_2nt_game(st2, e, None if none_ else system),
                  rsx('_stayman_2nt_game', [none_, a2c, a1c]), lab + f' flags {none_, a2c, a1c}')

        plast_c = []
        if state.partner_bids:
            plast_c.append(state.partner_bids[-1])
        if auction:
            plast_c.append(auction[-1] if auction[-1] is not None else None)
        plast_c.append(rng.choice(SYN))
        if rng.random() < 0.5:
            plast_c.append(rng.choice(SYN))
        op_c = []
        if state.opening_bid is not None:
            op_c.append(state.opening_bid)
        if state.my_bids:
            op_c.append(state.my_bids[0])
        op_c.append(rng.choice(SYN[:25]))
        for pl in plast_c:
            for nme in ('_p1c1d_nt_rebid', '_precision_2c_rebid', '_precision_2d_rebid', '_precision_2d_relay_followup'):
                f = getattr(nb, nme)
                if nme == '_precision_2d_rebid':
                    check(nme, ci, lambda: f(state, e, pl, system), rsx(nme, [tup(pl)]), lab + f' p_last {pl.to_str()}')
                else:
                    check(nme, ci, lambda: f(state, e, pl), rsx(nme, [tup(pl)]), lab + f' p_last {pl.to_str()}')
            for op in op_c:
                check('_stayman_3s_slam_try', ci, lambda: nb._stayman_3s_slam_try(state, e, op, pl), rsx('_stayman_3s_slam_try', [tup(op), tup(pl)]),
                      lab + f' op {op.to_str()} p_last {pl.to_str()}')
                check('_jacoby_3m_cont', ci, lambda: nb._jacoby_3m_cont(state, e, op, pl, system), rsx('_jacoby_3m_cont', [tup(op), tup(pl)]),
                      lab + f' op {op.to_str()} p_last {pl.to_str()}')
        for op in op_c:
            check('_weak_two_2nt_rebid', ci, lambda: nb._weak_two_2nt_rebid(state, e, op, system), rsx('_weak_two_2nt_rebid', [tup(op)]), lab + f' op {op.to_str()}')
        for ob in plast_c:
            for mm in (None, 0, 1, 2, 3, 4):
                check('_nmf_responder_rebid', ci, lambda: nb._nmf_responder_rebid(state, e, ob, None if mm is None else Suit(mm), system),
                      rsx('_nmf_responder_rebid', [tup(ob), mm]), lab + f' rebid {ob.to_str()} major {mm}')
        for side in (True, False):
            for uses in (False, True):
                check('_minor_3m_seq', ci, lambda: nb._minor_3m_seq(state, side, system if uses else None),
                      rsx('_minor_3m_seq', [side, uses]), lab + f' side {side} sys {uses}')
        for adj in (0, 1, 2, -1, 3):
            check('_multi_landy_overcall', ci, lambda: nb._multi_landy_overcall(e, adj), rsx('_multi_landy_overcall', [adj]), lab + f' adj {adj}')
        for _ in range(3):
            levels = [rng.choice([1, 2, 2, 3, 3, 4]) for _ in range(5)]
            levels[4] = rng.choice([1, 1, 2, 3, 4])
            exclude = rng.choice([[], [], [0], [1], [2, 3]])
            check('_advance_new_suit_or_nt', ci,
                  lambda: nb._advance_new_suit_or_nt(state, e, lambda s_: levels[int(s_)], frozenset(Suit(x) for x in exclude)),
                  rsx('_advance_new_suit_or_nt', [levels, exclude]), lab + f' levels {levels} excl {exclude}')
        for chosen in [None] + [x for x in SYN if rng.random() < 0.45] + [x for _, x in state.bids[-2:]]:
            check('_legalize_bid', ci, lambda: nb._legalize_bid(chosen, state), rsx('_legalize_bid', [tup(chosen)]),
                  lab + f' chosen {None if chosen is None else chosen.to_str()}')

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
