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
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs, records
from backend import auction_context, callspec, partner_model, reason_text, side_systems
from backend.bidding_systems import get_system
from backend.models import Bid, Hand, Seat, Suit, Vulnerability
from backend.native_bidder import evaluate_hand, parse_auction

APP = D.APP
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench']
DATA_DIR = str(partner_model._DATA)
BACKEND_DIR = os.path.dirname(os.path.abspath(partner_model.__file__))
S, H, Dm, C, NT = Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS, Suit.NOTRUMP


def bidw(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def bid_json(b):
    return list(bidw(b))


class Point:

    def __init__(self, system_name, system, seat, dealer, vul, auction, hand):
        self.system_name, self.system, self.seat, self.dealer, self.vul = system_name, system, seat, dealer, vul
        self.auction, self.hand = list(auction), hand
        self.state = parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
        self.e = evaluate_hand(hand)
        self.codes = [c.code52() for c in hand.cards]
        self.auction_in = [bidw(b) for b in auction]

def sysdesc(rng, allow_empty=True):
    r = rng.random()
    if r < 0.2:
        return None, None
    if r < 0.4:
        n = rng.choice(SYSNAMES + ['Nope'] + ([''] if allow_empty else []))
        return n, n
    n = rng.choice(SYSNAMES)
    return {'obj': n}, get_system(n)


def optname(rng):
    return None if rng.random() < 0.25 else rng.choice(SYSNAMES)


def pyname(x):
    return None if x is None else getattr(x, 'name', None)

CASES = {}


def case(name, rate=1.0):
    def deco(f):
        CASES[name] = (rate, f)
        return f
    return deco


def rbids(P, rng, k=3):
    pool = list(P.auction)
    out = [rng.choice(pool) for _ in range(min(k, len(pool)))] if pool else []
    odd = Bid.from_str('3S')
    odd.suit = None
    ex = Bid.from_str('2H')
    ex.alert, ex.explanation, ex.rule_reason = True, 'x {y}', rng.choice(['', 'no reason given', 'why'])
    return out + [rng.choice([odd, ex, Bid.make_pass(), Bid.make_double(), Bid.make_redouble(), Bid.from_str('7NT')])]


@case('side_systems._resolve')
def _(P, rng):
    d, v = sysdesc(rng)
    return [({'s': d}, lambda: pyname(side_systems._resolve(v)))]


@case('side_systems.sides', 0.5)
def _(P, rng):
    dn, vn = sysdesc(rng)
    de, ve = sysdesc(rng)
    dd = optname(rng)

    def f():
        try:
            side_systems.set_sides(ns=vn, ew=ve)
            d = None if dd is None else get_system(dd)
            return (side_systems.active(),
                    [(k, v) for k, v in side_systems.names().items()],
                    [pyname(side_systems.for_seat(Seat(i), d)) for i in range(4)],
                    [side_systems.side_of(Seat(i)) for i in range(4)])
        finally:
            side_systems.set_sides(None, None)
    return [({'ns': dn, 'ew': de, 'default': dd}, f)]


@case('side_systems.same')
def _(P, rng):
    out = []
    for _ in range(2):
        da, va = sysdesc(rng)
        if rng.random() < 0.4:
            db, vb = da, va
        else:
            db, vb = sysdesc(rng)
        out.append(({'a': da, 'b': db, 'identical': va is vb}, lambda va=va, vb=vb: side_systems.same(va, vb)))
    return out


@case('side_systems.prefs')
def _(P, rng):
    vals = ['', None, 'SAYC', 'Precision90M', 'TwoOverOne', 'X']
    if rng.random() < 0.15:
        return [({'prefs': None}, lambda: tuple(side_systems.side_names_from_prefs(None).values()))]
    js, ns = {}, types.SimpleNamespace()
    for key, attr in (('native', 'native_bidding_system'), ('ns', 'ns_bidding_system'), ('ew', 'ew_bidding_system')):
        if rng.random() < 0.8:
            v = rng.choice(vals)
            js[key] = v
            setattr(ns, attr, v)
    return [({'prefs': js}, lambda: tuple(side_systems.side_names_from_prefs(ns).values()))]


@case('partner_model.call_key')
def _(P, rng):
    return [({'bid': bid_json(b)}, lambda b=b: partner_model.call_key(b)) for b in rbids(P, rng)]


@case('partner_model.context')
def _(P, rng):
    calls = [partner_model.call_key(b) for b in P.auction]
    d, s = int(P.dealer), int(P.seat)
    if rng.random() < 0.3:
        d, s = rng.randrange(4), rng.randrange(4)
    return [({'calls': calls, 'dealer': d, 'seat': s}, lambda: partner_model.context(calls, d, s))]


@case('partner_model.keys')
def _(P, rng):
    calls = [partner_model.call_key(b) for b in P.auction]
    ctx = partner_model.context(calls, int(P.dealer), int(P.seat))
    if rng.random() < 0.2:
        ctx = ctx[:rng.randrange(len(ctx) + 1)]
    return [({'ctx': ctx}, lambda: sorted_pairs(partner_model.keys(ctx)))]


def sorted_pairs(d):
    return [(k, v) for k, v in d.items()]


@case('partner_model.pack')
def _(P, rng):
    lens = [P.e.suit_lengths[s] for s in (S, H, Dm, C)]
    hcp = P.e.hcp
    if rng.random() < 0.3:
        hcp, lens = rng.randrange(0, 41), [rng.randrange(0, 16) for _ in range(4)]
    return [({'hcp': hcp, 'lens': lens}, lambda: partner_model.pack(hcp, lens))]


@case('partner_model.unpack')
def _(P, rng):
    v = partner_model.pack(P.e.hcp, [P.e.suit_lengths[s] for s in (S, H, Dm, C)])
    if rng.random() < 0.3:
        v = rng.randrange(0, 41 << 16 | 0xFFFF)
    return [({'v': v}, lambda: (lambda r: (r[0], list(r[1])))(partner_model.unpack(v)))]


@case('partner_model.summarize', 0.3)
def _(P, rng):
    n = rng.choice([0, 1, 2, 3, 5, 10, 33, 100, 250])
    smp = [partner_model.pack(rng.randrange(0, 38), [rng.randrange(0, 14) for _ in range(4)]) for _ in range(n)]

    def f():
        o = partner_model.summarize(smp)
        return (o['n'], o['hcp'], o['hcp_mean'], o['len'], o['len_mean'])
    return [({'samples': smp}, f)]


@case('partner_model.path_for')
def _(P, rng):
    n = rng.choice(SYSNAMES + ['Nope', ''])
    return [({'system': n, 'data_dir': DATA_DIR}, lambda: str(partner_model.path_for(n)))]


@case('partner_model.system_name')
def _(P, rng):
    d, v = sysdesc(rng)
    return [({'system': d}, lambda: partner_model.system_name(v))]


@case('partner_model.bidder_fingerprint', 0.002)
def _(P, rng):
    return [({'backend_dir': BACKEND_DIR}, partner_model.bidder_fingerprint)]


@case('partner_model.table', 0.002)
def _(P, rng):
    system = rng.choice(SYSNAMES + ['Nope'])
    mode = rng.choice(['file', 'env_ok', 'env_missing', 'env_empty', 'set'])
    env, table = None, None
    if mode == 'env_ok':
        env = partner_model.path_for(rng.choice(SYSNAMES)).__str__()
    elif mode == 'env_missing':
        env = '/nonexistent/profiles.json.gz'
    elif mode == 'env_empty':
        env = ''
    elif mode == 'set':
        table = {'profiles': {'K1 a': {'n': 3}, 'K1 b': {'n': 5}, 'K2 -': {'n': 40}, 'K1 0': {}}, 'bidder': 'abc'}

    def f():
        old = os.environ.get('BIQ_PARTNER_PROFILES')
        try:
            if env is None:
                os.environ.pop('BIQ_PARTNER_PROFILES', None)
            else:
                os.environ['BIQ_PARTNER_PROFILES'] = env
            partner_model.reset()
            if table is not None:
                partner_model.set_table(table, system)
            t = partner_model._table(system)
            prof = t.get('profiles', {})
            first = sorted(prof)[:3]
            return (len(prof), t.get('bidder', ''), first, [prof[k].get('n') for k in first])
        finally:
            partner_model.reset()
            if old is None:
                os.environ.pop('BIQ_PARTNER_PROFILES', None)
            else:
                os.environ['BIQ_PARTNER_PROFILES'] = old
    return [({'system': system, 'table': table, 'data_dir': DATA_DIR, '_env': env}, f)]


def with_env(env, fn):
    old = os.environ.get('BIQ_PARTNER_PROFILES')
    try:
        if env is None:
            os.environ.pop('BIQ_PARTNER_PROFILES', None)
        else:
            os.environ['BIQ_PARTNER_PROFILES'] = env
        return fn()
    finally:
        if old is None:
            os.environ.pop('BIQ_PARTNER_PROFILES', None)
        else:
            os.environ['BIQ_PARTNER_PROFILES'] = old


FLAGS = ['nt.minor_transfer_3c_for_diamonds', 'nt.transfers', 'open.major.five_cards_seats_1_2', 'bogus.flag']


def with_current(cur, fn):
    try:
        auction_context.set_current_system(None if cur is None else get_system(cur))
        return fn()
    finally:
        auction_context.set_current_system(None)


@case('auction_context._sys_has')
def _(P, rng):
    cur, sy = optname(rng), optname(rng)
    flag = rng.choice(FLAGS + sorted(P.system.conventions)[:3])
    return [({'current': cur, 'system': sy, 'flag': flag},
             lambda: with_current(cur, lambda: auction_context._sys_has(None if sy is None else get_system(sy), flag)))]


@case('auction_context._strong_club_sys')
def _(P, rng):
    cur, sy = optname(rng), optname(rng)
    return [({'current': cur, 'system': sy},
             lambda: with_current(cur, lambda: auction_context._strong_club_sys(None if sy is None else get_system(sy))))]


@case('auction_context._real_calls')
def _(P, rng):
    seat = rng.randrange(4)
    return [({'seat': seat}, lambda: auction_context._real_calls(P.state.bids, Seat(seat)))]


@case('auction_context._p21_preference')
def _(P, rng):
    cur, sy = optname(rng), optname(rng)
    opener = P.state.opener_seat if P.state.opener_seat is not None and rng.random() < 0.8 else Seat(rng.randrange(4))
    if sy is None and rng.random() < 0.5:
        sy = 'Precision90M'
    return [({'current': cur, 'system': sy, 'opener': int(opener)},
             lambda: with_current(cur, lambda: auction_context._p21_preference(
                 P.state, opener, None if sy is None else get_system(sy))))]


@case('auction_context._weak_minor_transfer')
def _(P, rng):
    cur = optname(rng)
    opening = P.state.opening_bid if rng.random() < 0.8 else None
    if rng.random() < 0.3:
        opening = Bid.from_str('1NT')
    b = rng.choice(P.auction + [Bid.from_str('3C')]) if P.auction else Bid.from_str('3C')
    if rng.random() < 0.3:
        b = Bid.from_str('3C')
    if cur is None and rng.random() < 0.5:
        cur = 'StandardFrench'
    return [({'current': cur, 'opening': None if opening is None else bid_json(opening), 'b': bid_json(b)},
             lambda: with_current(cur, lambda: auction_context._weak_minor_transfer(opening, b)))]


@case('auction_context._plays_transfers')
def _(P, rng):
    sy = optname(rng)
    lvl = rng.choice([1, 2, 3])
    return [({'system': sy, 'nt_level': lvl},
             lambda: auction_context._plays_transfers(None if sy is None else get_system(sy), lvl))]


def ac_ctx(P):
    return auction_context.AuctionContext(opening_bid=P.state.opening_bid, opener_seat=P.state.opener_seat)


@case('auction_context._bergen_raise_first')
def _(P, rng):
    n = len(P.state.bids)
    idxs = {rng.randrange(-1, n + 2), n - 1, n - 2, rng.randrange(0, n + 1)}
    return [({'idx': i}, lambda i=i: auction_context._bergen_raise_first(P.state, ac_ctx(P), i)) for i in idxs]


@case('auction_context._suit_at_4_after_strong_2c_nt')
def _(P, rng):
    n = len(P.state.bids)
    idxs = {rng.randrange(-2, n + 2), n - 1, n - 2, rng.randrange(0, n + 1)}
    return [({'idx': i}, lambda i=i: auction_context._suit_at_4_after_strong_2c_nt(P.state, ac_ctx(P), i)) for i in idxs]


@case('auction_context.defaults', 0.01)
def _(P, rng):
    def f():
        c = auction_context.AuctionContext()
        return ([m.value for m in auction_context.TrumpMechanism], [m.value for m in auction_context.ForcingContext],
                c.trump is not None, c.gf_established, c.slam_zone_entered, len(c.controls_shown), None if c.last_4nt_bidder is None else 1,
                c.last_4nt_is_rkc, c.last_4nt_is_quantitative, c.opener_rebid_nt, c.opening_bid is not None,
                None if c.opener_seat is None else 1, c.opening_was_strong_artificial, c.forcing.value, c.convention,
                c.convention_step, None if c.captain is None else 1, c.last_4c_is_gerber,
                None if c.last_4c_bidder is None else 1, None if c.fallback_last_suit is None else 1)
    return [({}, f)]


@case('auction_context.switches', 0.01)
def _(P, rng):
    a = auction_context
    return [({}, lambda: [a.STRONG_2C_4NT_RKC, a.BERGEN_NOT_GF, a.A1_NOT_RAISE, a.GF_BERGEN_FSF, a.GF_P2NT_RAISE,
                          a.GF_P21_PREF])]


@case('reason_text.switches', 0.01)
def _(P, rng):
    return [({}, lambda: [reason_text.ENABLED])]


@case('reason_text.call')
def _(P, rng):
    return [({'bid': bid_json(b)}, lambda b=b: reason_text.call(b)) for b in rbids(P, rng)]


@case('reason_text._short')
def _(P, rng):
    return [({'bid': bid_json(b)}, lambda b=b: reason_text._short(b)) for b in rbids(P, rng)]


@case('reason_text.rule_of')
def _(P, rng):
    return [({'bid': bid_json(b)}, lambda b=b: reason_text.rule_of(b)) for b in rbids(P, rng)]


@case('reason_text._n')
def _(P, rng):
    k = rng.randrange(-2, 14)
    return [({'k': k}, lambda: reason_text._n(k))]


@case('reason_text._cards')
def _(P, rng):
    k, s = rng.randrange(-1, 12), rng.randrange(0, 5)
    if rng.random() < 0.05:
        return [({'k': 1, 's': 7}, lambda: reason_text._cards(1, 7))]
    return [({'k': k, 's': s}, lambda: reason_text._cards(k, Suit(s)))]


TEXTS = ['Sanity: rebid S', 'foo H2', 'S', 'xS S', 'café S', 'S_ H', '(D)', 'C-', 'no suit', '', 'a C b', '_S H',
         'S1 H', '♠ S', 'SS D', 'Precision 1D-3C: 16+ HCP + 5+ C (GF)']


@case('reason_text._suits_in_text')
def _(P, rng):
    texts = [rng.choice(TEXTS)] + [b.explanation for b in rng.sample(P.auction, min(2, len(P.auction)))]
    return [({'text': t}, lambda t=t: (lambda r: None if r is None else int(r))(reason_text._suits_in_text(t))) for t in texts]


@case('reason_text._game_level')
def _(P, rng):
    s = rng.choice([None, 0, 1, 2, 3, 4])
    return [({'s': s}, lambda: reason_text._game_level(None if s is None else Suit(s)))]


@case('reason_text._range_text')
def _(P, rng):
    lo = rng.randrange(0, 30)
    hi = rng.randrange(lo, 38)
    return [({'r': [lo, hi]}, lambda: reason_text._range_text((lo, hi)))]


@case('reason_text._sim_call')
def _(P, rng):
    k = rng.choice(['P', 'X', 'XX', '1C', '', '3NT', 'p'])
    return [({'k': k}, lambda: reason_text._sim_call(k))]


def rt_ctx(P):
    return reason_text._Ctx(P.state, P.e, P.system)


@case('reason_text._Ctx')
def _(P, rng):
    def f():
        c = rt_ctx(P)
        return (int(c.me), int(c.pd), c.p_idx, None if c.p_last is None else reason_text.call(c.p_last), c.ends,
                None if not c.contract else (int(c.contract[0]), reason_text.call(c.contract[1])),
                None if c.p_suit() is None else int(c.p_suit()), [int(s) for s in c.their_suits()], c.hcp(),
                [c.len(Suit(i)) for i in range(5)])
    return [({}, f)]


for _n in ('_had_turn_over_them', '_i_overcalled', '_whose', '_contract_text', '_pass_opening', '_shape'):
    def _mk(n):
        @case('reason_text.' + n)
        def _(P, rng):
            return [({}, lambda: getattr(reason_text, n)(rt_ctx(P)))]
    _mk(_n)


@case('callspec.call_key')
def _(P, rng):
    return [({'bid': bid_json(b)}, lambda b=b: callspec.call_key(b)) for b in rbids(P, rng)]


@case('callspec._wrap')
def _(P, rng):
    texts = [b.explanation for b in rng.sample(P.auction, min(2, len(P.auction)))] + [rng.choice(WRAPS)]
    out = [({'q': t}, lambda t=t: callspec._wrap(t)) for t in texts]
    return out


WRAPS = ['', 'a', 'Hello there -- you goof-ball, use the -b option!', 'x' * 100, 'word ' * 20,
         'well-known three-suiter-with-long-hyphenated-words and more', 'a--b--c ' * 8, '   leading and trailing   ',
         'tab\tseparated\ttext\nand newline', 'e-mail a-b a-bc ab-c ab-cd 1-2 ab-12 ab--cd', 'Does the system play 4NT for a solid '
         'minor, and do you hold 8+ solid cards in a minor with 15-22 HCP and at most three cards in each major?',
         '-' * 50, 'a' * 37 + ' b', 'a' * 38 + ' b', 'a' * 39, 'abc-' + 'd' * 60, '-x-' * 30, 'café ♠♥ ' * 12,
         '1-2-3-4-5-6-7-8-9-10-11-12-13-14-15-16-17-18-19-20-21-22-23-24', 'x. y, "z" ?!--w']


@case('callspec._wrap_w', 0.2)
def _(P, rng):
    t, w = rng.choice(WRAPS), rng.choice([1, 2, 3, 5, 10, 20, 38, 70])
    return [({'q': t, 'w': w}, lambda: _wrap_w(t, w))]


def _wrap_w(q, w):
    import textwrap
    return "\\n".join(textwrap.wrap(q, w))


@case('callspec._close_noops', 0.05)
def _(P, rng):
    lines = ['a', 'if (q) then (yes)', 'stop', '']
    return [({'lines': lines}, lambda: callspec._close_noops(lines))]


@case('callspec.preempt_shows')
def _(P, rng):
    call = rng.choice(['2D', '2H', '3S', '4C', '5D', '7NT', '1S', '2NT', 'XX', '', 'P', '2', '0C', 'AB', '4N', '3C'])
    return [({'call': call}, lambda: shows_c(callspec.preempt_shows(call, P.system)))]


def shows_c(sh):
    if sh is None:
        return None
    return (tuple(sh.hcp), [(int(k), tuple(v)) for k, v in sh.lengths.items()], sh.balanced, sh.notes)


@case('callspec._sh', 0.3)
def _(P, rng):
    hcp = rng.choice([[0, 37], [5, 10], 'nt'])
    lengths = [[rng.randrange(4), rng.randrange(0, 4), rng.randrange(4, 14)] for _ in range(rng.randrange(0, 3))]
    lengths = list({l[0]: l for l in lengths}.values())
    bal = rng.choice([None, True, False])
    notes = rng.choice(['', 'weak two'])

    def f():
        fn = callspec._sh((lambda s: (s.one_nt_min_hcp, s.one_nt_max_hcp)) if hcp == 'nt' else tuple(hcp),
                          lengths={Suit(a): (b, c) for a, b, c in lengths}, balanced=bal, notes=notes)
        return shows_c(fn(P.system))
    return [({'hcp': hcp, 'lengths': lengths, 'balanced': bal, 'notes': notes}, f)]


@case('callspec._mm')
def _(P, rng):
    return [({}, lambda: callspec._mm(P.system))]


ECTX = ['_nt_pts', '_solid_minor_4nt', '_two_nt_ok', '_strong_nt_band', '_strong_5m', '_light5332', '_rule20_1d',
        '_p1c_weak_minor_bal', '_p1d_light', '_p1d_light_call', '_p1d_jump_shift', '_sayc_nt_hcp', '_sayc_oh',
        '_sayc_pearson', '_sayc_longest_minor', '_sayc_acol4441', '_sayc_third_seat_major', '_three_suiter']


def _mk_ectx(n):
    @case('callspec.' + n)
    def _(P, rng):
        use = rng.random() < 0.75
        return [({'state': use},
                 lambda: getattr(callspec, n)(P.e, callspec.Ctx(P.system, P.state if use else None)))]


for _n in ECTX:
    _mk_ectx(_n)


@case('callspec._L')
def _(P, rng):
    s = rng.randrange(4)
    return [({'s': s}, lambda: callspec._L(P.e, Suit(s)))]

TESTS = {
    'hcp12': lambda e, c: e.hcp >= 12,
    'bal': lambda e, c: e.is_balanced,
    's5': lambda e, c: e.suit_lengths[S] >= 5,
    'h5': lambda e, c: e.suit_lengths[H] >= 5,
    'ntband': lambda e, c: callspec._strong_nt_band(e, c),
    'r20': lambda e, c: callspec._rule20_1d(e, c),
    'hasstate': lambda e, c: c.state is not None,
    'false': lambda e, c: False,
}
FUNCS = {
    'f_solid': lambda e, c: callspec._solid_minor_4nt(e, c),
    'f_none': lambda e, c: None,
    'f_jump': lambda e, c: callspec._p1d_jump_shift(e, c),
    'f_light': lambda e, c: callspec._p1d_light_call(e, c),
}
SHOWS_FOR = {
    'preempt': callspec.preempt_shows,
    'none': lambda call, sy: None,
    'transfer': lambda call, sy: callspec.Shows(hcp=(6, 12), lengths={H if call == '4C' else S: (8, 13)}, notes='transfer'),
}
REASONS = ['Precision: {hcp} HCP', '{strong}+ HCP, {r20}', '{nt_lo}-{nt_hi} lp {lp} ctl {ctl}', 'plain', '',
           '{c2_lo}-{c2_hi} / {n2_lo}-{n2_hi}', '{{braces}} {hcp}', '{bad}', 'oops }', 'open { x', '♦ {hcp}']
SWITCHES = [None] * 5 + ['PREC_OPEN_SHAPE', 'PREC_2NT_OPEN', 'LIGHT_OPEN', '_NEVER', 'P1D_LIGHT', 'NO_SUCH_SWITCH_X',
                         'PREC_NT_LEN', 'WEAK_TWO_SUIT']
CALLS = ['1C', '1NT', '2D', '4NT', 'P', '1H', '3C', '4C', '2S', 'X']


def rand_shows(rng):
    if rng.random() < 0.3:
        return None
    hcp = rng.choice([[0, 37], [10, 15], [16, 21], 'nt', 'strong'])
    lengths = [[rng.randrange(4), rng.randrange(0, 5), rng.randrange(5, 14)] for _ in range(rng.randrange(0, 4))]
    lengths = list({l[0]: l for l in lengths}.values())
    return {'hcp': hcp, 'lengths': lengths, 'balanced': rng.choice([None, True, False]), 'notes': rng.choice(['', 'n'])}


def rand_chart(rng):
    chart = []
    for i in range(rng.randrange(1, 7)):
        func = rng.random() < 0.3
        chart.append({
            'name': f's{i}', 'asks': rng.sample(sorted(TESTS), rng.randrange(0, 3)),
            'call': rng.choice(sorted(FUNCS)) if func else rng.choice(['PASS', [1, 3], [2, 4], [1, 0], [4, 4], [3, 1], [1, 2]]),
            'reason': rng.choice(REASONS), 'alert': rng.random() < 0.3, 'level': rng.choice(['beginner', 'advanced']),
            'switch': rng.choice(SWITCHES), 'calls': rng.choice([None, ['1H', '1S'], ['4NT'], ['1C', '1NT', 'P']]),
            'shows': rand_shows(rng), 'shows_for': rng.choice([None, None, 'preempt', 'none', 'transfer'])})
    return chart


def py_chart(js):
    out = []
    for s in js:
        if s['shows'] is None:
            shows = None
        else:
            sh = s['shows']
            hcp = {'nt': lambda x: (x.one_nt_min_hcp, x.one_nt_max_hcp), 'strong': lambda x: (x.strong_open_min_hcp, 37)}.get(sh['hcp']) \
                if isinstance(sh['hcp'], str) else tuple(sh['hcp'])
            shows = callspec._sh(hcp, lengths={Suit(a): (b, c) for a, b, c in sh['lengths']}, balanced=sh['balanced'], notes=sh['notes'])
        c = s['call']
        call = 'PASS' if c == 'PASS' else FUNCS[c] if isinstance(c, str) else (c[0], Suit(c[1]))
        out.append(callspec.CallSpec(s['name'], [callspec.Ask(t, TESTS[t]) for t in s['asks']], call, s['reason'],
                                     shows=shows, level=s['level'], switch=s['switch'], alert=s['alert'], calls=s['calls'],
                                     shows_for=SHOWS_FOR.get(s['shows_for'])))
    return out


@case('callspec.chart', 0.3)
def _(P, rng):
    js = rand_chart(rng)
    ch = py_chart(js)
    use = rng.random() < 0.7
    st = P.state if use else None
    base = {'chart': js, 'state': use}
    ctx = callspec.Ctx(P.system, st)
    out = []

    def choose():
        spec, b = callspec.choose(ch, P.e, P.system, st)
        return (None if spec is None else ch.index(spec), b)
    out.append(('callspec.chart.choose', base, choose))
    for lvl in ('advanced', 'beginner'):
        out.append(('callspec.chart.walk', dict(base, level=lvl), lambda lvl=lvl: [
            (ch.index(sp), [(sp.asks.index(a), v) for a, v in ans], made)
            for sp, ans, made in callspec.walk(ch, P.e, P.system, st, lvl)]))
    for call in rng.sample(CALLS, 3):
        out.append(('callspec.chart.shown', dict(base, call=call),
                    lambda call=call: shows_c(callspec.shown_by_call(ch, call, P.system, st))))
    out.append(('callspec.chart.keys', base, lambda: [sp.call_keys() for sp in ch]))
    out.append(('callspec.chart.active', base, lambda: [sp.active(ctx) for sp in ch]))

    def make_all():
        r = []
        for sp in ch:
            try:
                r.append(sp.make(P.e, ctx))
            except Exception:
                r.append('EXC')
        return r
    out.append(('callspec.chart.make', base, make_all))
    out.append(('callspec.chart.fmt', base, lambda: list(callspec._fmt(P.e, ctx).items())))
    return out

ALLCALLS = [f'{lv}{su}' for lv in range(1, 8) for su in ('C', 'D', 'H', 'S', 'NT')]


def mkbid(txt, alert=False):
    if txt == 'P':
        b = Bid.make_pass()
    elif txt == 'X':
        b = Bid.make_double()
    elif txt == 'XX':
        b = Bid.make_redouble()
    else:
        b = Bid.from_str(txt)
    b.alert = alert
    b.explanation = ""
    return b


def pad(rng, calls, seat0=0):
    return calls


def synth_p21(rng):
    lead = rng.randrange(0, 4)
    maj = rng.choice(['1H', '1S'])
    suits = ['C', 'D', 'H', 'S']
    r1 = f'2{rng.choice(suits)}'
    o2 = rng.choice([f'2{rng.choice(suits)}', '2NT', '3C', '2NT'])
    r2 = rng.choice([f'{rng.choice([2, 3])}{maj[1]}', '2NT', f'3{rng.choice(suits)}', f'2{maj[1]}', f'3{maj[1]}'])
    opp = lambda: ('P' if rng.random() < 0.93 else rng.choice(['X', '1NT', '2C']), False)
    seq = [('P', False)] * lead + [(maj, rng.random() < 0.1), opp(), (r1, rng.random() < 0.5), opp(),
                                  (o2, rng.random() < 0.1), opp(), (r2, rng.random() < 0.15)]
    return [mkbid(c, a) for c, a in seq]


def synth_bergen(rng):
    lead = rng.randrange(0, 4)
    maj = rng.choice(['1H', '1S'])
    fsf = rng.choice(['3D', '3H', '3S', '4C'])
    seq = [('P', False)] * lead + [(maj, False), ('P', False), (rng.choice(['3C', '3D', '2H']), rng.random() < 0.85), ('P', False),
                                  (rng.choice(['3H', '3D', '3S']), False), ('P', False), (fsf, False), ('P', False),
                                  (rng.choice([f'3{maj[1]}', '3NT', f'4{maj[1]}']), False), ('P', False), ('P', False)]
    return [mkbid(c, a) for c, a in seq]


def synth_4nt(rng):
    lead = rng.randrange(0, 4)
    seq = [('P', False)] * lead + [('2C', rng.random() < 0.9), ('P', False), ('2D', False), ('P', False),
                                  (rng.choice(['2NT', '2H', '3NT', '3H']), False), ('P', False),
                                  (rng.choice(['3D', '3H', '3S', '3C']), False), ('P', False),
                                  (rng.choice(['3H', '3S', '4C', 'P', '3NT']), False), ('P', False),
                                  (rng.choice(['4C', '4D', '4H', '4S', '4NT']), False), ('P', False),
                                  (rng.choice(['4NT', '4H', '5C']), False), ('P', False), ('P', False)]
    return [mkbid(c, a) for c, a in seq]


def synth_free(rng):
    n = rng.randrange(0, 13)
    out = []
    for _ in range(n):
        r = rng.random()
        out.append(mkbid('P' if r < 0.45 else 'X' if r < 0.5 else 'XX' if r < 0.53 else rng.choice(ALLCALLS), rng.random() < 0.2))
    return out


def synth_overcall(rng):
    lead = rng.randrange(0, 4)
    seq = [('P', False)] * lead + [(rng.choice(['1C', '1D', '1H', '1S', '1NT']), False),
                                  (rng.choice(['P', '1H', '1S', 'X', '2C', '1NT']), False),
                                  (rng.choice(['P', '2H', '1S', 'X', 'XX']), False), (rng.choice(['P', '2S', 'X', '3C']), False),
                                  (rng.choice(['P', '2H', '3H']), False), (rng.choice(['P', '3C', 'X']), False),
                                  ('P', False), (rng.choice(['P', '3S']), False), ('P', False), ('P', False)]
    return [mkbid(c, a) for c, a in seq]


SYNTH = [synth_p21, synth_p21, synth_bergen, synth_4nt, synth_4nt, synth_free, synth_free, synth_overcall]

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
                st = stats.setdefault(nm, [0, 0, 0, {}])
                try:
                    py = ('ok', canon(thunk()))
                except Exception as ex:
                    py = ('exc', type(ex).__name__)
                    st[2] += 1
                env = args.pop('_env', 'unset') if isinstance(args, dict) else 'unset'
                if nm == 'partner_model.table':
                    rs = with_env(env, lambda: biq_rs.helper_call(nm, P.codes, int(P.seat), int(P.dealer), P.vul.value,
                                                                  P.auction_in, P.system_name, SYSTEMS_DIR, json.dumps(args)))
                else:
                    rs = biq_rs.helper_call(nm, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in,
                                            P.system_name, SYSTEMS_DIR, json.dumps(args))
                if rs[0] == 'exc' and str(rs[1]).startswith(('not ported', 'unknown')):
                    print(f'ERROR {nm}: {rs[1]}')
                    sys.exit(2)
                rs = (rs[0], canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
                st[0] += 1
                same = py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])
                if py[0] == 'ok' and isinstance(py[1], bool):
                    st[3][py[1]] = st[3].get(py[1], 0) + 1
                if not same:
                    st[1] += 1
                    if shown[0] < a.show:
                        shown[0] += 1
                        print(f'FAIL {nm} {P.system_name} auction {[b.to_str() for b in P.auction]} args {json.dumps(args)[:300]}:\n'
                              f'  python {str(py)[:400]}\n  rust   {str(rs)[:400]}')


def point_stream(paths, limit, names):
    sys_cache = {}
    points = 0
    for rec in records(paths):
        system_name = rec['system']
        system = sys_cache.setdefault(system_name, get_system(system_name))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction = []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            rng = random.Random(f'{system_name}/{rec["seed"]}/{rec["i"]}/{k}')
            yield Point(system_name, system, seat, dealer, vul, auction, hand), rng
            if rng.random() < 0.35:
                synth = rng.choice(SYNTH)(rng)
                yield Point(system_name, system, Seat(rng.randrange(4)), Seat(rng.randrange(4)), vul, synth, hand), rng
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            points += 1
        if limit and points >= limit:
            break


def flipped_env():
    flip = {}
    pat = re.compile(r'os\.environ\.get\("(BIQ_[A-Z0-9_]+)", "([^"]*)"\) == "([^"]*)"')
    for f in ('native_bidder.py', 'auction_context.py'):
        for k, d, v in pat.findall(open(os.path.join(BACKEND_DIR, f), encoding='utf-8').read()):
            flip[k] = 'x' if d == v else v
    flip['BIQ_REASON_TEXT'] = '0'
    env = {k: v for k, v in os.environ.items() if not k.startswith('BIQ_')}
    env.update(flip)
    return env


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0, help='stop after N corpus decision points')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--no-flip', action='store_true', help='do not repeat the run with every switch flipped')
    ap.add_argument('names', nargs='*')
    a = ap.parse_args()
    names = a.names or list(CASES)
    for n in names:
        if n not in CASES:
            print('unknown case', n)
            sys.exit(2)
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_1.jsonl.zst')))
    stats, shown = {}, [0]
    run_points(point_stream(paths, a.limit, names), names, stats, a, shown)
    bad, untested = 0, 0
    for n in sorted(stats):
        c, m, e, tf = stats[n]
        bad += m
        extra = f'  (bool results {dict(sorted(tf.items()))})' if tf else ''
        print(f'{"OK  " if m == 0 else "DIFF"} {n}: {c} checks, {m} mismatches, {e} python exceptions{extra}')
    for n in names:
        if not any(k == n or k.startswith(n + '.') for k in stats):
            print(f'UNTESTED {n}: 0 checks')
            untested += 1
    print(f'cases {len(stats)}, mismatches {bad}, untested {untested}')
    rc = 1 if bad or untested else 0
    if not a.no_flip and not os.environ.get('BIQ_EXTRA_CHILD'):
        print('--- every module-level switch flipped')
        env = flipped_env()
        env['BIQ_EXTRA_CHILD'] = '1'
        cmd = [sys.executable, os.path.abspath(__file__), '--no-flip', '--show', str(a.show), '--limit',
               str(max(1000, a.limit // 4) if a.limit else 0)]
        if a.corpus:
            cmd += ['--corpus'] + a.corpus
        rc |= subprocess.run(cmd + a.names, env=env).returncode
    sys.exit(rc)


if __name__ == '__main__':
    main()
