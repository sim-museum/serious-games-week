#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import copy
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
from diff_bid_extra_helpers import SYSNAMES, DATA_DIR, Point, bid_json, mkbid, with_current
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs
from backend import native_bidder as nb
from backend.bidding_systems import get_system
from backend.models import Bid, Seat

ADAPTERS = ['_try_asking_bid_pipeline', '_try_grand_slam_force_pipeline', '_asker_after_king_response', '_advancer_rebid',
            '_overcall_core', '_opener_rebid']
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

def s_rkc(rng):
    m = rng.choice(MAJ + ['C', 'D'] if rng.random() < 0.15 else MAJ)
    op = rng.choice([f'1{m}', f'1{m}', '1C', '1D', f'2{m}', '1NT'])
    return tpl(rng, [[op], ['P'], [f'3{m}', f'2{m}', f'4{m}', '3C', '3D', f'1{m}', '2C'], ['P'],
                     rng.choice([['4NT'], ['4NT'], [f'4{m}', '3NT', '4C', '4D']]), ['P'],
                     ['5C', '5D', '5H', '5S', '5NT', f'5{m}', '6C', '6D', f'6{m}', '4NT'], ['P'],
                     ['5NT', f'6{m}', f'5{m}', '6NT', f'7{m}', '5H', '5S', 'P', '6C', '6D'], ['P'],
                     ['6C', '6D', '6H', '6S', f'7{m}', f'6{m}', '6NT', 'P'], ['P']][:rng.randrange(7, 13)], 0.25)


def s_rkc_open(rng):
    m = rng.choice(MAJ)
    first = rng.choice([['2C'], ['2NT'], [f'2{m}'], [f'3{m}'], ['1NT'], ['1C']])
    return tpl(rng, [first, ['P'], [f'3{m}', f'4{m}', '2D', '3C', f'2{m}', '3D'], ['P'], [f'4{m}', '4NT', '3NT', f'3{m}'], ['P'],
                     ['4NT', f'4{m}', '5C', '5D'], ['P'], ['5C', '5D', '5H', '5S', '5NT', f'5{m}'], ['P'], ['5NT', f'6{m}', '6C', '6D', f'5{m}'],
                     ['P'], ['6C', '6D', '6H', '6S', f'7{m}', '6NT'], ['P']][:rng.randrange(7, 14)], 0.3)


def s_gsf(rng):
    m = rng.choice(MAJ)
    return tpl(rng, [[f'1{m}', f'2{m}', '1C', '1D'], ['P'], [f'3{m}', f'2{m}', f'4{m}', f'1{m}'], ['P'],
                     ['5NT', f'4{m}', '3NT', '4D', '4C'], ['P'], ['5NT', f'6{m}', 'P'], ['P']][:rng.randrange(5, 9)], 0.2)


def s_4d(rng):
    m = rng.choice(MAJ)
    other = [x for x in SUITS if x != m]
    return tpl(rng, [[f'1{m}', '1C', '1D'], ['P'], [f'3{m}', f'2{m}', f'4{m}'], ['P'], [f'4{o}' for o in other if o != 'D'] + ['4C', '3NT'], ['P'],
                     [f'4{o}' for o in other] + ['4D', '4NT'], ['P'], ['4D', '4C', '4H', '4S', '4NT', f'4{m}'], ['P'],
                     [f'4{m}', '4NT', '5C', '4D'], ['P'], ['5C', '5D', f'4{m}', 'P'], ['P']][:rng.randrange(5, 13)], 0.3)


def s_adv(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '1C', '1D', '1H', '1S', '2D', '2H', '2S', '1NT'])
    ovc = rng.choice(['X', 'X', '1H', '1S', '2D', '2H', '2S', '2C', '1NT', '2NT', '3C', f'2{op[1] if op[1] in "CDHS" else "H"}', '1D'])
    ans = rng.choice(['1H', '1S', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '1NT', f'2{op[1] if op[1] in "CDHS" else "D"}',
                      f'3{op[1] if op[1] in "CDHS" else "D"}', 'P'])
    reb = rng.choice(['2H', '2S', '3C', '3D', '3H', '3S', '4C', '4D', '4H', '3NT', '2NT', 'X', f'3{op[1] if op[1] in "CDHS" else "D"}',
                      f'4{op[1] if op[1] in "CDHS" else "D"}', f'2{op[1] if op[1] in "CDHS" else "D"}', '2D', '4S'])
    return tpl(rng, [[op], [ovc], ['P'] * 4 + ['2C', '2D', '3C', 'X'], [ans], ['P'] * 3 + ['2S', '3D', '3H', 'X'], [reb], ['P'] * 5 + ['4S'], ['P'], ['P']][:rng.randrange(6, 10)], 0.25)


def s_nt1(rng):
    kind = rng.choice(['stay', 'xfer', 'xfer2', 'jump', 'texas', 'minor', 'smolen', 'oc', 'lebensohl', 'p1c'])
    if kind == 'stay':
        return tpl(rng, [['1NT'], ['P'] * 3 + ['2D', '2H', '2S', 'X'], ['2C'], ['P'], ['2D', '2H', '2S', '2NT', '3H', '3S'], ['P'],
                         ['2NT', '3D', '3H', '3S', '3NT', '4H', '4S', '2H', '2S'], ['P'], ['3NT', '4H', '4S', 'P']][:rng.randrange(3, 9)], 0.3)
    if kind == 'xfer':
        return tpl(rng, [['1NT', '1NT', '1NT', '2NT'], ['P'] * 3 + ['2C', '2D', '2H', '2S', 'X'], ['2D', '2H', '2S', '3C', '3D', '3H', '3S', '4C', '4D', '4H', '3NT', '2NT'], ['P'] * 3 + ['2S', '3C', '3D', 'X'],
                         ['2H', '2S', '3H', '3S', '3NT', '2NT', '3C', '3D', '4D', '4H'], ['P'],
                         ['2NT', '3H', '3S', '3NT', '3C', '3D', '4H', '4S', '4D'], ['P'], ['4H', '4S', '3NT', 'P', '2NT', '3H']][:rng.randrange(3, 9)], 0.3)
    if kind == 'xfer2':
        return tpl(rng, [['1NT'], ['P'], ['2D', '2H'], ['P'], ['2H', '2S', '3H', '3S'], ['P'], ['2NT', '3H', '3S', '3NT', '3C', '3D'], ['P'], ['4H', '4S', 'P', '3NT']][:rng.randrange(3, 9)], 0.3)
    if kind == 'jump':
        return tpl(rng, [['1NT'], ['P'], ['2S', '3C', '3D', '3H', '3S', '4C', '4D', '4H', '2NT'], ['P'], ['3C', '3NT', '4H', '4S', '5C', '3D', '3H', '4D'], ['P']][:rng.randrange(3, 6)], 0.4)
    if kind == 'texas':
        return tpl(rng, [['1NT', '2NT'], ['P'], ['4D', '4H', '3S', '3NT', '3C', '3D', '3H'], ['P'], ['4H', '4S', 'P', '5C']][:rng.randrange(3, 5)], 0.2)
    if kind == 'minor':
        return tpl(rng, [['1NT'], ['P'], ['2S', '3C', '4D', '3D'], ['P'], ['3C', '3D', '4H', '4S', '3NT']][:rng.randrange(3, 5)], 0.5)
    if kind == 'smolen':
        return tpl(rng, [['1NT'], ['P'], ['2C'], ['P'], ['2D', '2H', '2S'], ['P'], ['3H', '3S', '2NT', '3NT', '4H', '4S'], ['P'], ['3NT', '4H', '4S', 'P', '3S', '3H']][:rng.randrange(5, 9)], 0.3)
    if kind == 'oc':
        return tpl(rng, [['1NT'], ['2C', '2D', '2H', '2S', 'X', '3C', '3D'], ['2NT', '3C', '3D', '3H', '3S', '2H', '2S', 'X', 'P'], ['P'] + ['3C', '3H', '3S', '3D'], ['P'] * 2 + ['3NT', '4H', '4S']][:rng.randrange(3, 6)], 0.3)
    if kind == 'lebensohl':
        return tpl(rng, [['1NT'], ['2H', '2S', '2D', '2C'], ['2NT', '3C', '3D', '3H', '3S', '3NT'], ['P'] * 3 + ['3C', 'X'], ['P', '3C', '3H', '3S', '3NT'], ['P']][:rng.randrange(3, 6)], 0.3)
    return tpl(rng, [['1C'], ['P'], ['1D'], ['P'], ['1NT', '2NT'], ['P'], ['2D', '2H', '3C', '2NT', '3D'], ['P'], ['2H', '2S', '3H', '3S', 'P']][:rng.randrange(5, 9)], 0.4)


def s_nt2(rng):
    kind = rng.choice(['2nt', '2c', 'w2', 'p1c'])
    if kind == '2nt':
        return tpl(rng, [['2NT', '2NT', '1C'], ['P'], ['3C', '3D', '3H', '3S', '4D', '4H', '3NT', '4C'], ['P'], ['3D', '3H', '3S', '4H', '4S', '3NT', '4C', '4D', 'P'], ['P'],
                         ['3NT', '4H', '4S', 'P', '3H', '3S'], ['P']][:rng.randrange(3, 8)], 0.2)
    if kind == '2c':
        return tpl(rng, [['2C'], ['P'], ['2D', '2H', '2S', '3C', '3D', '3H'], ['P'], ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4H', '4S'], ['P'],
                         ['3H', '3S', '2NT', '3NT', '4H', '4S', '3C', '3D', '4C', '4D'], ['P'], ['3NT', '4H', '4S', '4NT', 'P']][:rng.randrange(3, 9)], 0.3)
    if kind == 'w2':
        return tpl(rng, [['2D', '2H', '2S'], ['P'], ['2NT', '3C', '3D', '3H', '3S', '4H', '4S'], ['P'], ['3C', '3D', '3H', '3S', '3NT', '4H', '4S', 'P']][:rng.randrange(3, 6)], 0.3)
    return tpl(rng, [['1C'], ['P'], ['2D', '1H', '1S', '1NT', '2C', '2NT'], ['P'], ['2H', '2S', '3C', '3D', '2NT', '1NT', '2D'], ['P'], ['3NT', '4H', '4S', '4C', '3S', '3H'],
                     ['P'], ['4NT', 'P']][:rng.randrange(3, 8)], 0.5)


def s_cont(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '1C', '1D'])
    ovc = rng.choice(['X', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '2NT'])
    resp = rng.choice(['P', 'P', '1H', '1S', '1NT', '2C', '2D', '2NT', '3C', '3D', '3H', '3S', 'X', '2H', '2S'])
    ov2 = rng.choice(['P', 'P', 'P', '2H', '2S', '3H', '3S', '2D', '3C', 'X', '1S', '4H', '1NT'])
    return tpl(rng, [[op], [ovc], [resp], [ov2], ['P'] * 3 + ['X', '2H', '2S'], ['P'] * 2 + ['3H'], ['P']][:rng.randrange(3, 8)], 0.3)


def s_4d2(rng):
    m = rng.choice(MAJ)
    other = [x for x in SUITS if x != m]
    cue = rng.choice([f'4{o}' for o in other if o != 'D'] + ['4C', '3NT'])
    seq = [f'1{m}', 'P', rng.choice([f'3{m}', f'3{m}', f'2{m}', f'4{m}']), 'P', cue, 'P', rng.choice(['P', 'P', '4S', '4H']), 'P']
    if rng.random() < 0.75:
        seq += ['4NT', 'P', 'P', 'P']
    seq += [rng.choice(['4D', '4D', '4D', '4C', '5D']), 'P']
    return [mkbid(c, rng.random() < 0.15 and c not in ('P',)) for c in seq]


s_reopen_walk = L.s_walk
MYSYNTHS = [s_rkc, s_rkc_open, s_gsf, s_4d, s_4d2, s_4d2, s_adv, s_nt1, s_nt2, s_cont, s_cont, s_adv]
STREAM_PER_FILE = [0]


def point_stream(paths, limit):
    sys_cache = {}
    points = 0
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
            rng = random.Random(f'l5b/{system_name}/{rec["seed"]}/{rec["i"]}/{k}')
            yield Point(system_name, system, seat, dealer, vul, auction, hand), rng
            for _ in range(3):
                r = rng.random()
                gen = rng.choice(MYSYNTHS) if r < 0.6 else (rng.choice(L.SYNTHS) if r < 0.9 else rng.choice(X.SYNTH))
                synth = gen(rng)
                sd = Seat(rng.randrange(4))
                st = Seat((int(sd) + len(synth)) % 4) if rng.random() < 0.85 else Seat(rng.randrange(4))
                hh = D.Hand.from_pbn(hands[rng.randrange(4)])
                if rng.random() < 0.5:
                    hh = D.Hand.from_pbn(rng.choice(['AKQJ2.AK3.K72.A5', 'KQ8752.A.AQJ3.K4', 'A9876.KQ.AKJ5.Q3', 'AK.AKQ53.KJ7.AQ4',
                                                     'Q7542.AK4.A3.KJ5', 'KJ73.A8.AQ2.AK54', 'A2.KQJ98.AKQ.543', 'T8.AKQJ97.A5.K32']))
                yield Point(system_name, system, st, sd, vul, synth, hh), rng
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
    @case('native_bidder.' + n + '.cur')
    def _(P, rng):
        cur = cur_args(rng)
        return [({'current': cur}, lambda: with_current(cur, lambda: getattr(nb, n)(P.state, P.e, P.system)))]


for _n in ['_try_asking_bid_pipeline', '_try_grand_slam_force_pipeline', '_asker_after_king_response', '_advancer_rebid']:
    cur_case(_n)


def ident_idx(P, b):
    for i, (_s, x) in enumerate(P.state.bids):
        if x is b:
            return i
    return None


@case('native_bidder._is_trump_quality_4d_ask')
def _(P, rng):
    cands = []
    if P.state.partner_bids:
        cands.append(P.state.partner_bids[-1])
    if P.state.my_bids:
        cands.append(P.state.my_bids[-1])
    if P.state.bids:
        cands.append(rng.choice(P.state.bids)[1])
    cands.append(Bid.from_str('4D'))
    out = []
    for b in cands[:3] + cands[-1:]:
        cur = cur_args(rng)
        out.append(({'bid': bid_json(b), 'idx': ident_idx(P, b), 'current': cur},
                    lambda b=b, cur=cur: with_current(cur, lambda: nb._is_trump_quality_4d_ask(P.state, b))))
    return out


@case('native_bidder._nt_fit_4m')
def _(P, rng):
    r = rng.random()
    out = Bid.from_str('3NT') if r < 0.85 else Bid.from_str(rng.choice(['3NT', '2NT', '4H', 'P', 'X', '3S']))
    if r > 0.93:
        out.alert = True
    return [({'out': bid_json(out), 'data_dir': DATA_DIR}, lambda: nb._nt_fit_4m(P.state, P.e, P.system, out))]


@case('native_bidder._partner_michaels')
def _(P, rng):
    us = rng.random() < 0.7
    return [({'use_system': us}, lambda: nb._partner_michaels(P.state, P.system if us else None))]


@case('native_bidder.open_bid')
def _(P, rng):
    out = []
    for us, sn in ((True, False), (False, False), (True, True)):
        out.append(({'use_state': us, 'sys_none': sn}, lambda us=us, sn=sn: nb.open_bid(P.e, None if sn else P.system, P.state if us else None)))
    return out


@case('native_bidder._asker_after_rkc')
def _(P, rng):
    cur = cur_args(rng)
    return [({'data_dir': DATA_DIR, 'current': cur}, lambda: with_current(cur, lambda: nb._asker_after_rkc(P.state, P.e, P.system)))]


@case('native_bidder._opener_rebid.nt1c')
def _(P, rng):
    v = rng.choice([1, 2, 3])

    def f():
        st = copy.copy(P.state)
        st._nt_after_1c = v
        return nb._opener_rebid(st, P.e, P.system)
    return [({'nt_after_1c': v}, f)]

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
                    rs = biq_rs.nb_l5b_extra_call(n, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in,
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
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_11.jsonl.zst')))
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
