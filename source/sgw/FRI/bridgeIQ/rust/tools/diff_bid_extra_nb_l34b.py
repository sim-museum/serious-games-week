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
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_extra_helpers as X
import diff_bid_extra_helpers_l2 as H2
from diff_bid_extra_helpers import (SYSNAMES, DATA_DIR, Point, bid_json, mkbid, optname, shows_c,
                                    with_current)
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs
from backend import auction_context, callspec, native_bidder as nb, partner_model, side_systems
from backend.bidding_systems import get_system
from backend.models import Bid, Seat, Suit
from backend.native_bidder import parse_auction

ADAPTERS = ['_agreed_trump', '_partner_was_forcing', '_rkc_trump', '_partner_new3_nt', '_ovc_six9', '_adv_compete_spot',
            '_respond_to_trump_quality_ask', '_try_gerber_pipeline', '_try_quantitative_4nt_pipeline',
            '_strong_1c_cue_net', '_forced_continuation', '_overcall_over_weak_two']
CASES = {}
INTEREST = {}


def case(name, rate=1.0):
    def deco(f):
        CASES[name] = (rate, f)
        return f
    return deco


def trivial(r):
    if r is None or r is False or r == 'skip' or r == [] or r == ():
        return True
    if isinstance(r, tuple) and r and r[0] == 'Bid':
        return r[3]
    if isinstance(r, (tuple, list)) and r and all(trivial(x) for x in r):
        return True
    return False

def tpl(rng, slots, p_alert=0.3, opp_pass=0.0):
    lead = rng.randrange(0, 4)
    seq = [('P', False)] * lead
    for i, vocab in enumerate(slots):
        c = rng.choice(vocab)
        seq.append((c, c not in ('P', 'X', 'XX') and rng.random() < p_alert))
    return [mkbid(c, a) for c, a in seq]


SUITS = ['C', 'D', 'H', 'S']
ALLC = ['1C', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', '4H', '4S',
        '4NT', '5C', '5D', '5H', '5S', '5NT', '6C', '6D', '6H', '6S', '6NT']


def s_weak2(rng):
    op = rng.choice(['2D', '2H', '2S', '2C', '2H', '2S', '2D', '3C', '3D'])
    return tpl(rng, [[op], ['P'] * 3 + ['X', '2NT', '3C', '3D', '3H', '3S'], ['P'] * 3 + ['3H', '3S', '4H', 'X'],
                     ['P'] * 3 + ['3NT', '4S'], ['P', '4H'], ['P']][:rng.randrange(1, 6)], 0.15)


def s_advcomp(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '2C', '2D', '2H', '2S'])
    return tpl(rng, [[op], [f'{rng.choice([1, 1, 2])}{rng.choice(SUITS)}', 'P', 'X'], ['P', 'P', 'X', '2NT'],
                     rng.choice([['2H', '2S', '3C', '3D', '2NT', 'X', '3H'], ['P', '1NT', '2C']]), ['P', 'P', '3H', '3S']][:rng.randrange(2, 6)], 0.08)


def s_gerber(rng):
    op = rng.choice(['1NT', '1NT', '2NT', '2C', '1C', '1H', '1S'])
    return tpl(rng, [[op], ['P'], ['4C', '4C', '4NT', '3NT', '2C', '3C', '2D'], ['P'], ['4D', '4H', '4S', '4NT', 'P', '5C', '5D'],
                     ['P'], ['4NT', '5C', '5D', '5H', '5NT', '6C', '6NT', 'P'], ['P'], ['5D', '5H', '5S', '6C', '6NT', 'P']][:rng.randrange(3, 10)], 0.3)


def s_quant(rng):
    kind = rng.choice(['nt', 'rebid', 'p1c', 'p1c2'])
    if kind == 'nt':
        return tpl(rng, [['1NT', '2NT'], ['P'], ['4NT'], ['P'], ['6NT', 'P', '5NT']][:rng.randrange(3, 6)], 0.1)
    if kind == 'rebid':
        return tpl(rng, [[rng.choice(['1C', '1D'])], ['P'], ['1H', '1S'], ['P'], ['1NT', '2NT', '3NT'], ['P'], ['4NT'], ['P'], ['6NT', 'P']][:rng.randrange(5, 10)], 0.1)
    if kind == 'p1c':
        return tpl(rng, [['1C'], ['P'], ['2C', '2D', '1H', '1S', '1NT', '2NT'], ['P'], ['2NT', '3NT', '1NT', '2H', '2S', '3C'], ['P'], ['3NT', '4NT', '3C', '4C'],
                         ['P'], ['4NT', '6NT', 'P'], ['P'], ['6NT', 'P']][:rng.randrange(5, 12)], 0.4)
    return tpl(rng, [['1C'], ['P'], ['1H', '1S', '1D'], ['P'], ['1NT', '2NT'], ['P'], ['3NT', '4NT'], ['P'], ['4NT', '6NT'], ['P'], ['6NT', 'P']][:rng.randrange(5, 12)], 0.4)


def s_cue(rng):
    m = rng.choice(['H', 'S'])
    other = [x for x in SUITS if x != m]
    return tpl(rng, [[f'1{m}', f'1{m}', '1D', '2C'], ['P'], [f'2{m}', f'3{m}', '3C', '3D', '2NT', f'4{m}'], ['P'],
                     rng.choice([['3C', '3D', f'3{m}', '2NT', '3NT', f'4{m}'], [f'3{m}', f'4{m}', '3C', '3D', '3S', '3H']]), ['P'],
                     [f'4{o}' for o in other] + ['4NT', f'4{m}', '3NT', '5C', '5D'], ['P'],
                     [f'4{o}' for o in other] + ['4NT', f'4{m}', '5C', '5D'], ['P'], ['4NT', '5C', '5D', f'4{m}', 'P'], ['P'], ['5D', '5H', '5S', '5NT', '6C', 'P']][:rng.randrange(3, 14)], 0.35)


def s_s1c(rng):
    return tpl(rng, [['1C'], ['P'] * 3 + ['1H', '1S', '2H', '2S', '2D', '3H', '2C', 'X', '1D'],
                     ['P'] * 2 + ['1D', '1H', '1S', '2C', '2D', '2H', '2S', '3C', '3S', '3H', 'X', 'XX'], ['P'] * 2 + ['2S', '2H', '3C', '3D', '3H', 'X', '1S', '2C'],
                     ['P'] * 3 + ['1H', '1S', '2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '3NT', '4H'],
                     ['P'] * 4 + ['2H', '3H', '3S', '4C', '4D', 'X'], ['P'] * 3 + ['3C', '3S', '4H', '4D']][:rng.randrange(2, 8)], 0.5)


def s_forcing(rng):
    kind = rng.choice(['nt', 'w2', 'r', 'gf', 'js', 'inv', 'sup'])
    if kind == 'nt':
        return tpl(rng, [['1NT', '1NT', '2NT'], ['P'], ['2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S'], ['P'], ['2D', '2H', '2S', '3C', '3H', '3S', '2NT', '3D', '3NT', '4H'], ['P'],
                         ['3C', '3D', '3H', '3S', '4C', '4D', '2NT', '3NT', '4H', '4S'], ['P'], ['P', '4H', '4S', '3NT']][:rng.randrange(5, 10)], 0.2)
    if kind == 'w2':
        return tpl(rng, [['2D', '2H', '2S'], ['P'], ['2NT', '2S', '3C', '3D', '3H', '3S', '2H', '4H'], ['P'], ['3H', '3S', '3D', '3NT', 'P', '4H'], ['P']][:rng.randrange(3, 7)], 0.2)
    if kind == 'r':
        return tpl(rng, [['1C', '1D', '1H'], ['P', 'P', '1H', '1S', 'X'], ['1H', '1S', '1NT', '2C', '2D', '1D'], ['P', 'P', 'X'], ['2H', '2S', '2D', '2C', '3C', '3D', '1S', '2NT', '1NT'], ['P'],
                         ['2S', '2H', '3C', '3D', '3H', 'P', '2NT', '3S'], ['P']][:rng.randrange(4, 9)], 0.2)
    if kind == 'gf':
        return tpl(rng, [['1H', '1S', '1D'], ['P'], ['2C', '2D', '2H', '3C', '3D'], ['P'], ['2H', '2S', '2NT', '3C', '3D', '3H', '3S', '2D'], ['P'], ['3C', '3D', '3H', '3S', '3NT', '4C', '4D', '2NT'], ['P']][:rng.randrange(4, 9)], 0.3)
    if kind == 'js':
        return tpl(rng, [['1C', '1D', '1H', '1S'], ['P'], ['1H', '1S', '1NT', '2C', '2D'], ['P'], ['3C', '3D', '3H', '3S', '2S', '2H', '2NT', '4C'], ['P'], ['3NT', '4H', '4S', 'P']][:rng.randrange(4, 8)], 0.4)
    if kind == 'inv':
        return tpl(rng, [['1C', '1D'], ['P'], ['2C', '2D', '3C', '3D'], ['P'], ['2NT', '3NT', '2H', '3C'], ['P']][:rng.randrange(3, 6)], 0.7)
    return tpl(rng, [['1H', '1S', '1C', '1D'], ['P'] * 2 + ['X', '1S', '2C', '2D'], ['2H', '2S', '3H', '3S', '3C', '3D', '2C', '2D', '1S', 'X', '2NT'], ['P'] * 2 + ['X', '3C'],
                     ['3D', '3C', '3H', '2NT', '2S', '3S', '3NT'], ['P']][:rng.randrange(3, 7)], 0.4)


def s_p1c(rng):
    resp = rng.choice(['1D', '1H', '1S', '1NT', '2C', '2D', '2NT', '3NT', '1D', '1H', '1S', '1NT', '2C', '2D', '2NT', '3NT', 'X'])
    return tpl(rng, [['1C'], ['P', 'P', 'P', 'P', '1H', '1S', '2D', '2C', 'X', '1NT', '2H', '3D', '3C'], [resp], ['P'] * 4 + ['X', '3D', '3C', '2S', '4D'],
                     [rng.choice(['1H', '1S', '1NT', '2C', '2D', '2H', '2NT', '3C', '3D', '3NT', '2S'])], ['P'],
                     [rng.choice(['2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', '4NT', '2H'])], ['P'],
                     [rng.choice(['3NT', '4C', '4D', '4NT', '3S', '4H'])], ['P']][:rng.randrange(3, 10)], 0.9)


def s_mich(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '2D', '2H', '2S', '3C', '3D', '2C', '1NT', '3H'])
    mich = rng.choice([f'2{op[1]}', f'4{op[1]}', f'3{op[1]}', '2D', '2S', 'X'])
    return tpl(rng, [[op], [mich, mich, '2S', '2H', 'X'], ['P', '2NT', '3D'], ['P', '3H', '3S'], ['P']][:rng.randrange(2, 6)], 0.3)


def s_ovc(rng):
    op = rng.choice(['1C', '1D', '1H', '1S', '1NT'])
    return tpl(rng, [[op], ['P'] * 3 + ['1H', '1S'], ['P'], ['P']][:rng.randrange(1, 3)], 0.1)


def s_walk(rng):
    cur = (0, -1)
    out = []
    rank = {'C': 0, 'D': 1, 'H': 2, 'S': 3, 'NT': 4}
    for _ in range(rng.randrange(1, 12)):
        if rng.random() < 0.4:
            out.append(mkbid('P'))
            continue
        if rng.random() < 0.06:
            out.append(mkbid(rng.choice(['X', 'XX'])))
            continue
        for _try in range(10):
            lvl = min(7, max(1, cur[0] + rng.choice([0, 0, 1, 1, 2, 3])))
            st = rng.choice(['C', 'D', 'H', 'S', 'NT'])
            if (lvl, rank[st]) > cur:
                cur = (lvl, rank[st])
                out.append(mkbid(f'{lvl}{st}', rng.random() < 0.25))
                break
    return out


SYNTHS = [s_weak2, s_advcomp, s_gerber, s_quant, s_cue, s_s1c, s_forcing, s_p1c, s_mich, s_ovc, s_walk]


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
            rng = random.Random(f'l34b/{system_name}/{rec["seed"]}/{rec["i"]}/{k}')
            yield Point(system_name, system, seat, dealer, vul, auction, hand), rng
            for _ in range(2):
                gen = rng.choice(SYNTHS) if rng.random() < 0.8 else rng.choice(X.SYNTH)
                synth = gen(rng)
                sd = Seat(rng.randrange(4))
                st = Seat((int(sd) + len(synth)) % 4) if rng.random() < 0.8 else Seat(rng.randrange(4))
                hh = D.Hand.from_pbn(hands[rng.randrange(4)])
                yield Point(system_name, system, st, sd, vul, synth, hh), rng
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            points += 1
        if limit and points >= limit:
            break


STREAM_PER_FILE = [0]

def adapter_case(n):
    @case('native_bidder.' + n)
    def _(P, rng):
        f = getattr(nb, n)
        order, _ = [], None
        f2, order = D.resolve('native_bidder.' + n)
        ctx = {'state': P.state, 'e': P.e, 'system': P.system, 'hand': P.hand}
        return [({'_adapter': True}, lambda: f2(*[ctx[o] for o in order]))]


for _n in ADAPTERS:
    adapter_case(_n)


def cur_args(rng):
    return None if rng.random() < 0.4 else rng.choice(SYSNAMES)


@case('native_bidder._is_rkc_context')
def _(P, rng):
    r = rng.random()
    if r < 0.6:
        b = Bid.from_str('4NT')
    elif r < 0.8 and P.state.partner_bids:
        b = P.state.partner_bids[-1]
    else:
        b = Bid.from_str(rng.choice(['4NT', '3NT', '4C', '5NT', '1NT']))
    cur = cur_args(rng)
    return [({'bid': bid_json(b), 'current': cur}, lambda: with_current(cur, lambda: nb._is_rkc_context(P.state, b)))]


@case('native_bidder._michaels_by')
def _(P, rng):
    out = []
    for who in {int(P.seat), rng.randrange(4), (int(P.seat) + 1) % 4}:
        us = rng.random() < 0.7
        out.append(({'who': who, 'use_system': us}, lambda who=who, us=us: nb._michaels_by(P.state, Seat(who), P.system if us else None)))
    return out


@case('native_bidder._their_system', 0.2)
def _(P, rng):
    ns, ew, dd = rng.choice(SYSNAMES), rng.choice(SYSNAMES), optname(rng)

    def f():
        try:
            side_systems.set_sides(ns=ns, ew=ew)
            d = None if dd is None else get_system(dd)
            return [None if (r := nb._their_system(Seat(i), d)) is None else r.name for i in range(4)]
        finally:
            side_systems.set_sides(None, None)
    return [({'ns': ns, 'ew': ew, 'default': dd}, f)]


@case('native_bidder._precision_1c_rebid')
def _(P, rng):
    if not P.state.partner_bids:
        return []
    pl = P.state.partner_bids[-1]
    return [({'p_last': bid_json(pl)}, lambda: nb._precision_1c_rebid(P.state, P.e, pl, P.system))]


@case('native_bidder._try_cuebid_pipeline')
def _(P, rng):
    cur = cur_args(rng)
    return [({'data_dir': DATA_DIR, 'current': cur}, lambda: with_current(cur, lambda: nb._try_cuebid_pipeline(P.state, P.e, P.system)))]


@case('native_bidder._partner_floor_hcp')
def _(P, rng):
    cur, us = cur_args(rng), rng.random() < 0.8
    return [({'data_dir': DATA_DIR, 'current': cur, 'use_system': us},
             lambda: with_current(cur, lambda: nb._partner_floor_hcp(P.state, P.system if us else None)))]


@case('native_bidder._partner_was_forcing.cur')
def _(P, rng):
    cur = rng.choice(['Precision90M', 'StandardAcol', 'SAYC', 'TwoOverOne', None])
    return [({'current': cur}, lambda: with_current(cur, lambda: nb._partner_was_forcing(P.state)))]


@case('native_bidder._rkc_trump.sys')
def _(P, rng):
    us = rng.random() < 0.5
    return [({'use_system': us}, lambda: nb._rkc_trump(P.state, P.system if us else None))]


def trump_t(t):
    return None if t is None else (int(t.suit), t.level, t.mechanism.value, int(t.setter), t.bid_index)


@case('auction_context.trump_set_via')
def _(P, rng):
    cur = cur_args(rng)
    return [({'current': cur}, lambda: trump_t(with_current(cur, lambda: auction_context.trump_set_via(P.state))))]


@case('partner_model.partner_view', 0.5)
def _(P, rng):
    n = rng.choice(SYSNAMES + ['Nope'])
    return [({'data_dir': DATA_DIR, 'system': n}, lambda: H2.lookup_t(partner_model.partner_view(P.state, n)))]


@case('partner_model.partner_range', 0.5)
def _(P, rng):
    n = rng.choice(SYSNAMES + ['Nope'])
    return [({'data_dir': DATA_DIR, 'system': n}, lambda: H2.lookup_t(partner_model.partner_range(P.state, n)))]


@case('side_systems.set_from_prefs', 0.3)
def _(P, rng):
    vals = ['', None, 'SAYC', 'Precision90M', 'TwoOverOne', 'StandardAcol']
    if rng.random() < 0.15:
        prefs, js = None, None
    else:
        js, prefs = {}, types.SimpleNamespace()
        for key, attr in (('native', 'native_bidding_system'), ('ns', 'ns_bidding_system'), ('ew', 'ew_bidding_system')):
            if rng.random() < 0.8:
                v = rng.choice(vals)
                js[key] = v
                setattr(prefs, attr, v)

    def f():
        try:
            n = side_systems.set_from_prefs(prefs)
            return (n['NS'], n['EW'], side_systems.active(), [(k, v) for k, v in side_systems.names().items()])
        finally:
            side_systems.set_sides(None, None)
    return [({'prefs': js}, f)]


@case('callspec.precision_shown', 0.4)
def _(P, rng):
    name = rng.choice([s.name for s in callspec.precision_openings()] + ['nope', 'Pass'])
    return [({'name': name}, lambda: shows_c(callspec.precision_shown(name, P.system)))]


@case('callspec.std', 0.5)
def _(P, rng):
    use = rng.random() < 0.7
    ws = rng.random() < 0.6
    st = P.state if use else None
    ctx = callspec.Ctx(P.system, st)
    base = {'state': use, 'with_system': ws}
    ch = callspec.standard_openings(P.system if ws else None)
    out = []

    def item(op, extra, thunk):
        out.append((f'callspec.std.{op}', dict(base, **extra), thunk))

    item('struct', {}, lambda: [(s.name, [a.text for a in s.asks], s.reason, bool(s.alert), s.level, s.switch, s.calls,
                                 H2.call_desc(s.call), s.shows is not None, s.shows_for is not None) for s in ch])
    item('asks', {}, lambda: [[bool(a.test(P.e, ctx)) for a in s.asks] for s in ch])

    def choose():
        spec, b = callspec.choose(ch, P.e, P.system, st)
        return (None if spec is None else ch.index(spec), b)
    item('choose', {}, choose)
    for lvl in ('advanced', 'beginner'):
        item('walk', {'level': lvl}, lambda lvl=lvl: [(ch.index(sp), [(k, v) for k, (_a, v) in enumerate(ans)], made)
                                                       for sp, ans, made in callspec.walk(ch, P.e, P.system, st, lvl)])
    for call in rng.sample(H2.CALLS, 4):
        item('shown', {'call': call}, lambda call=call: shows_c(callspec.shown_by_call(ch, call, P.system, st)))

    def make_all():
        r = []
        for sp in ch:
            if sp.active(ctx) and all(a.test(P.e, ctx) for a in sp.asks):
                try:
                    r.append(sp.make(P.e, ctx))
                except Exception:
                    r.append('EXC')
            else:
                r.append('skip')
        return r
    item('make', {}, make_all)
    item('shows', {}, lambda: [shows_c(sp.shows(P.system)) if sp.shows else None for sp in ch])
    item('asktext', {}, lambda: [[callspec.ask_text(a, P.system) for a in sp.asks] for sp in ch])
    return out

def run_points(points, names, stats, a, shown):
    for P, rng in points:
        for n in names:
            rate, gen = CASES[n]
            if rate < 1.0 and rng.random() >= rate:
                continue
            for item in gen(P, rng):
                if len(item) == 3:
                    nm, args, thunk = item
                else:
                    nm, (args, thunk) = n, item
                st = stats.setdefault(nm, [0, 0, 0, 0])
                try:
                    py = ('ok', canon(thunk()))
                except Exception as ex:
                    py = ('exc', type(ex).__name__)
                    st[2] += 1
                if args.get('_adapter'):
                    rs = biq_rs.bidder_call(nm, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in, P.system_name, SYSTEMS_DIR)
                else:
                    rs = biq_rs.nb_l34b_extra_call(nm, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in,
                                                   P.system_name, SYSTEMS_DIR, json.dumps(args))
                if rs[0] == 'exc' and str(rs[1]).startswith(('not ported', 'unknown')):
                    print(f'ERROR {nm}: {rs[1]}')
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
                        print(f'FAIL {nm} {P.system_name} seat {int(P.seat)} dealer {int(P.dealer)} auction {[b.to_str() for b in P.auction]} '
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
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_8.jsonl.zst')))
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
    untested = [n for n in names if not any(k == n or k.startswith(n + '.') for k in stats)]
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
