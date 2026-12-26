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
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_extra_helpers as X
from diff_bid_extra_helpers import (SYSNAMES, DATA_DIR, Point, bid_json, bidw, mkbid, optname, rt_ctx,
                                    shows_c, with_current)
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs
from backend import auction_context, callspec, partner_model, reason_text, side_systems
from backend.bidding_systems import get_system
from backend.models import Bid, Seat, Suit
from backend.native_bidder import parse_auction

CASES = {}
COVER = {}


def case(name, rate=1.0):
    def deco(f):
        CASES[name] = (rate, f)
        return f
    return deco

@case('side_systems.clear', 0.5)
def _(P, rng):
    ns, ew = rng.choice(SYSNAMES), rng.choice(SYSNAMES)

    def f():
        try:
            side_systems.set_sides(ns=ns, ew=ew)
            before = side_systems.active()
            side_systems.clear()
            return (before, side_systems.active(), [(k, v) for k, v in side_systems.names().items()])
        finally:
            side_systems.set_sides(None, None)
    return [({'ns': ns, 'ew': ew}, f)]


@case('side_systems.opponents_of', 0.5)
def _(P, rng):
    ns, ew, dd = rng.choice(SYSNAMES), rng.choice(SYSNAMES), optname(rng)

    def f():
        try:
            side_systems.set_sides(ns=ns, ew=ew)
            d = None if dd is None else get_system(dd)
            return [None if (r := side_systems.opponents_of(Seat(i), d)) is None else r.name for i in range(4)]
        finally:
            side_systems.set_sides(None, None)
    return [({'ns': ns, 'ew': ew, 'default': dd}, f)]

@case('partner_model.built_with', 0.3)
def _(P, rng):
    n = rng.choice(SYSNAMES + ['Nope'])
    return [({'system': n, 'data_dir': DATA_DIR}, lambda: partner_model.built_with(n))]


def lookup_t(r):
    if r is None:
        return None
    return (r['level'], r['n'], r['hcp'], r['hcp_mean'], r['len'], r['len_mean'])


@case('partner_model.lookup')
def _(P, rng):
    calls = [partner_model.call_key(b) for b in P.auction]
    ctx = partner_model.context(calls, int(P.dealer), int(P.seat))
    if rng.random() < 0.2:
        ctx = ctx[:rng.randrange(len(ctx) + 1)]
    n = rng.choice(SYSNAMES + ['Nope'])
    return [({'ctx': ctx, 'system': n, 'data_dir': DATA_DIR}, lambda: lookup_t(partner_model.lookup(ctx, n)))]

FORCED = ["Sanity: raise partner's suit (3H)", "Sanity: two-card support for partner", "Sanity: rebid S", "Sanity: rebid",
          "Sanity: 3NT with values", "Sanity: balanced NT", "Sanity: last-resort pass", "Sanity: partner's 4D cue-bid",
          "Sanity: partner's 3C", "other", "", "Sanity: raise partner's suit"]
OPENINGS = ['Opening 1H: five-card major.', 'better minor 1D', 'Precision 1C: minors', 'Open 1S...', '1NT: 15-17 balanced',
            'balanced.', 'xx 2D', '1C: strong', 'MINORS and more', '', 'natural 1H', '1S five-five']


def rand_out(rng, P):
    r = rng.random()
    if r < 0.12:
        return Bid.make_pass()
    if r < 0.18:
        return Bid.make_double()
    if r < 0.22:
        return Bid.make_redouble()
    if r < 0.25:
        b = Bid.from_str('3S')
        b.suit = None
        return b
    b = Bid.from_str(f'{rng.randrange(1, 8)}{rng.choice(["C", "D", "H", "S", "NT"])}')
    b.alert = rng.random() < 0.3
    b.explanation = rng.choice(['', 'why', 'x'])
    return b


@case('reason_text._forced')
def _(P, rng):
    raw = rng.choice(FORCED)
    out = rand_out(rng, P)
    return [({'raw': raw, 'out': bid_json(out)}, lambda: reason_text._forced(rt_ctx(P), raw, out))]


@case('reason_text._opening')
def _(P, rng):
    raw = rng.choice(OPENINGS) if rng.random() < 0.7 else rng.choice(P.auction + [Bid.from_str('1C')]).explanation
    out = rand_out(rng, P)
    return [({'raw': raw, 'out': bid_json(out)}, lambda: reason_text._opening(raw, out, rt_ctx(P)))]


@case('reason_text._pass_vs_them')
def _(P, rng):
    return [({}, lambda: reason_text._pass_vs_them(rt_ctx(P)))]

THR = ['pass_max', 'invite_lo', 'invite_hi', 'game_lo', 'quant_lo', 'quant_hi', 'slam_lo', 'texas_min']


def thr(d):
    return [d[k] for k in THR]


def ectx_case(n, conv=lambda x: x, rate=1.0):
    @case('callspec.' + n, rate)
    def _(P, rng):
        use = rng.random() < 0.75
        if n == '_t':
            return [({'state': use}, lambda: conv(callspec._t(callspec.Ctx(P.system, P.state if use else None))))]
        return [({'state': use},
                 lambda: conv(getattr(callspec, n)(P.e, callspec.Ctx(P.system, P.state if use else None))))]


ectx_case('_t', thr)
for _n in ('_weak_nt_answer', '_texas', '_flat_4333', '_flat_answer', '_invite_answer', '_no_bad_5m', '_nt_reason',
           '_nt_shape_ok', '_sayc_strong', '_sayc_nt', '_one_major_strength', '_sayc_too_weak', '_sayc_too_weak2'):
    ectx_case(_n)
ectx_case('_sayc_nt_shape', lambda r: tuple(r))


@case('callspec._ntt')
def _(P, rng):
    return [({}, lambda: thr(callspec._ntt(P.system)))]


TEXTS = ['{nt_pass} HCP', '{hcp}-{r20}', '{texas}+', '{nt_inv}-{nt_inv_hi} {nt_game} {nt_quant}-{nt_quant_hi} {nt_slam}',
         '{{x}} {strong} {c2_lo} {c2_hi} {lp} {ctl}', 'plain', '', '{unknown}', 'open {', 'close }', '{}', '{0}',
         '{nt_lo}-{nt_hi} / {n2_lo}-{n2_hi}', 'café {hcp} ♦']


@case('callspec.ask_text', 0.5)
def _(P, rng):
    t = rng.choice(TEXTS)
    return [({'text': t}, lambda: callspec.ask_text(callspec.Ask(t, lambda e, c: True), P.system))]

CALLS = ['P', '1C', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', '4H',
         '4S', '4NT', '5C', '5D', '6NT', 'X']


def py_chart(name, P, with_system):
    return {'nt': callspec.nt_responses, 'p1d': callspec.precision_1d_responses,
            'open': callspec.precision_openings,
            'p1c': lambda: callspec.precision_1c_responses(P.system if with_system else None)}[name]()


def call_desc(c):
    if callable(c):
        return 'F'
    if c == 'PASS':
        return 'PASS'
    return (c[0], int(c[1]))


def chart_cases(chart):
    @case('callspec.mk.' + chart, 0.35 if chart != 'open' else 0.5)
    def _(P, rng):
        use = rng.random() < 0.7
        ws = rng.random() < 0.6
        st = P.state if use else None
        ctx = callspec.Ctx(P.system, st)
        base = {'state': use, 'with_system': ws}
        ch = py_chart(chart, P, ws)
        out = []

        def item(op, extra, thunk):
            out.append((f'callspec.mk.{chart}.{op}', dict(base, **extra), thunk))

        item('struct', {}, lambda: [(s.name, [a.text for a in s.asks], s.reason, bool(s.alert), s.level, s.switch, s.calls,
                                     call_desc(s.call), s.shows is not None, s.shows_for is not None) for s in ch])
        item('asks', {}, lambda: [[bool(a.test(P.e, ctx)) for a in s.asks] for s in ch])
        item('active', {}, lambda: [bool(s.active(ctx)) for s in ch])

        def choose():
            spec, b = callspec.choose(ch, P.e, P.system, st)
            return (None if spec is None else ch.index(spec), b)
        item('choose', {}, choose)
        for lvl in ('advanced', 'beginner'):
            item('walk', {'level': lvl}, lambda lvl=lvl: [
                (ch.index(sp), [(k, v) for k, (_a, v) in enumerate(ans)], made)
                for sp, ans, made in callspec.walk(ch, P.e, P.system, st, lvl)])
        for call in rng.sample(CALLS, 4):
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
        if rng.random() < 0.5:
            level = rng.choice(['advanced', 'beginner'])
            route = rng.random() < 0.6
            wl = rng.choice(['advanced', 'beginner'])
            title = rng.choice([None, 'A "quoted" title'])
            args = {'level': level, 'route': route, 'wlevel': wl}
            if title is not None:
                args['title'] = title

            def puml():
                r = callspec.walk(ch, P.e, P.system, st, wl) if route else None
                return (callspec.plantuml(ch, P.system, r, level) if title is None
                        else callspec.plantuml(ch, P.system, r, level, title))
            item('plantuml', args, puml)
        return out


for _c in ('nt', 'p1d', 'open', 'p1c'):
    chart_cases(_c)

def ctx_t(c):
    t = c.trump
    return (None if t is None else (int(t.suit), t.level, t.mechanism.value, int(t.setter), t.bid_index),
            c.gf_established, c.slam_zone_entered, [(int(s), [int(x) for x in v]) for s, v in c.controls_shown.items()],
            None if c.last_4nt_bidder is None else int(c.last_4nt_bidder), c.last_4nt_is_rkc, c.last_4nt_is_quantitative,
            c.opener_rebid_nt, c.opening_bid, None if c.opener_seat is None else int(c.opener_seat),
            c.opening_was_strong_artificial, c.forcing.value, c.convention, c.convention_step,
            None if c.captain is None else int(c.captain), c.last_4c_is_gerber,
            None if c.last_4c_bidder is None else int(c.last_4c_bidder),
            None if c.fallback_last_suit is None else int(c.fallback_last_suit))


def tally(c):
    def hit(k):
        COVER[k] = COVER.get(k, 0) + 1
    hit('forcing=' + c.forcing.value)
    if c.trump is not None:
        hit('mech=' + c.trump.mechanism.value)
    if c.convention:
        hit('conv=' + c.convention)
    for k, v in (('gf', c.gf_established), ('slam', c.slam_zone_entered), ('rkc', c.last_4nt_is_rkc),
                 ('quant', c.last_4nt_is_quantitative), ('rebid_nt', c.opener_rebid_nt), ('controls', bool(c.controls_shown)),
                 ('strong_art', c.opening_was_strong_artificial)):
        if v:
            hit(k)
    if c.captain is not None and c.opener_seat is not None and c.captain != c.opener_seat:
        hit('captain=responder')
    if c.opener_seat is None:
        hit('passout')


REQUIRED = ['forcing=none', 'forcing=game_force', 'forcing=slam_force', 'forcing=competitive', 'forcing=forcing_one_round',
            'mech=direct_raise', 'mech=jump_raise', 'mech=rebid_agreement', 'mech=jacoby_2nt', 'mech=splinter',
            'conv=STAYMAN', 'conv=JACOBY_TRANSFER', 'conv=FOURTH_SUIT_FORCING', 'conv=GERBER', 'gf', 'slam', 'rkc', 'quant',
            'rebid_nt', 'controls', 'strong_art', 'captain=responder', 'passout']


@case('auction_context.derive_context')
def _(P, rng):
    out = []
    for k in {int(P.seat), rng.randrange(4), (int(P.seat) + 2) % 4}:
        cur, sy = optname(rng), optname(rng)
        if rng.random() < 0.3:
            cur, sy = None, None
        st = parse_auction(seat=Seat(k), dealer=P.dealer, auction=list(P.auction), vulnerability=P.vul)

        def f(st=st, cur=cur, sy=sy):
            c = with_current(cur, lambda: auction_context.derive_context(st, None if sy is None else get_system(sy)))
            tally(c)
            return ctx_t(c)
        out.append(({'seat': k, 'current': cur, 'system': sy}, f))
    return out

def synth_conv(rng):
    lead = rng.randrange(0, 4)
    kind = rng.choice(['nt', 'major', 'major', 'minor', 'strong2c', 'strong1c', 'major2'])
    suits = ['C', 'D', 'H', 'S']
    m = rng.choice(['H', 'S'])
    if kind == 'nt':
        slots = [[rng.choice(['1NT', '1NT', '2NT', '3NT'])],
                 ['2C', '3C', '4C', '4C', '4C', '2D', '2H', '3D', '3H', '4D', '4H', '4S', '2S', '3NT', 'P', '4NT', '2NT'],
                 ['2D', '2H', '2S', '3D', '3H', '3S', '4C', 'P', '3NT', '2NT'],
                 ['3NT', '4NT', '4C', '4H', '4S', '5C', 'P', '3H', '3S', '4D'],
                 ['4NT', '5C', '5D', 'P', '6NT', '4H', '5H'], ['P', '6NT', '5NT', '7NT']]
    elif kind in ('major', 'major2'):
        slots = [[f'1{m}'],
                 [f'2{m}', f'3{m}', f'4{m}', '2NT', '2NT', '3C', '3D', '4C', '4D', '2C', '2D', '2H', '1NT', '1S', '3S', '4H', 'P', f'3{m}'],
                 [f'3{m}', f'4{m}', '2NT', '3C', '3D', '3NT', '2H', '2S', 'P', '4NT', f'2{m}', '3H', '3S', '4C'],
                 ['4NT', '3NT', f'4{m}', '4C', '4D', '5C', '3H', '3S', 'P', '2NT', '3C', '3D', f'3{m}'],
                 ['4NT', '5C', '5D', '5H', 'P', '4H', '4S', '4C', '4D', '5NT'], ['5NT', '5H', '5S', '6C', 'P', f'6{m}']]
    elif kind == 'minor':
        slots = [[rng.choice(['1C', '1D'])],
                 ['1H', '1S', '1NT', '2C', '2D', '3C', '3D', '2NT', '3NT', '2H', '2S', '3H', '3S', 'P'],
                 ['1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3NT', 'P', '3H', '3S'],
                 ['2S', '2H', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', 'P', '2NT', '4NT'],
                 ['3NT', '4NT', '4H', '4S', '5C', 'P', '3H', '3S', '3D'], ['4NT', '5C', 'P', '5D']]
    elif kind == 'strong2c':
        slots = [['2C'], ['2D', '2H', '2S', '2NT', '3C', '3NT', '4C', 'P'],
                 ['2H', '2S', '2NT', '3C', '3D', '3NT', 'P'], ['3C', '3D', '3H', '3S', '4H', '2NT', '3NT'],
                 ['3H', '3S', '4C', '4D', '4H', 'P', '3NT'], ['4C', '4D', '4H', '4S', '4NT', '5C', 'P'],
                 ['4NT', '5C', '5D', '4H', 'P']]
    elif kind == 'strong1c':
        slots = [['1C'], ['1D', '1H', '1S', '1NT', '2C', '2D', '2NT', '3NT', '2H', '2S', 'P'],
                 ['1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3NT', 'P'],
                 ['2C', '2D', '2H', '2S', '3C', '3D', '3H', '3S', '2NT', '3NT', 'P', '4C'],
                 ['3H', '3S', '4H', '4S', '4C', '4NT', 'P', '3NT'], ['4NT', '5C', '5D', 'P', '6NT']]
    else:
        slots = [[f'1{rng.choice(suits)}']] + [[rng.choice(ALL3) for _ in range(5)]] * 5
    seq = [('P', rng.random() < 0.05)] * lead
    stop = rng.randrange(2, len(slots) + 1)
    for i, vocab in enumerate(slots[:stop]):
        pc = rng.choice(vocab)
        alert = rng.random() < (0.45 if kind != 'strong2c' or i else 0.9)
        if i == 0 and kind in ('strong1c',):
            alert = rng.random() < 0.9
        if i == 0 and kind == 'strong2c':
            alert = rng.random() < 0.9
        seq.append((pc, alert))
        opp = 'P' if rng.random() < 0.9 else rng.choice(['X', '1S', '2C', '1NT', '3D', '2H'])
        seq.append((opp, False))
    return [mkbid(c, a) for c, a in seq]


ALL3 = ['1H', '1S', '2C', '2D', '2NT', '3C', '3D', '3NT', '4C', '4NT', 'P', 'P', '2H', '2S', '3H', '3S', '4H', '4S', 'X']
X.SYNTH.extend([synth_conv] * 6)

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
                if nm not in names and n not in names:
                    continue
                st = stats.setdefault(nm, [0, 0, 0, {}])
                try:
                    py = ('ok', canon(thunk()))
                except Exception as ex:
                    py = ('exc', type(ex).__name__)
                    st[2] += 1
                rs = biq_rs.helpers_l2_call(nm, P.codes, int(P.seat), int(P.dealer), P.vul.value, P.auction_in,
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
                              f'  python {str(py)[:700]}\n  rust   {str(rs)[:700]}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0, help='stop after N corpus decision points')
    ap.add_argument('--per-file', type=int, default=0, help='stop each corpus file after N decision points')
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
    if a.per_file:
        import diff_bid_fn as D
        X.records = lambda ps: D.records(ps, a.per_file)
    run_points(X.point_stream(paths, a.limit, names), names, stats, a, shown)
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
    uncovered = []
    if 'auction_context.derive_context' in names and not os.environ.get('BIQ_EXTRA_CHILD'):
        print('derive_context outcome classes:', dict(sorted(COVER.items())))
        uncovered = [k for k in REQUIRED if not COVER.get(k)]
        for k in uncovered:
            print(f'UNCOVERED derive_context outcome {k}')
    print(f'cases {len(stats)}, mismatches {bad}, untested {untested}, uncovered {len(uncovered)}')
    rc = 1 if bad or untested or uncovered else 0
    if not a.no_flip and not os.environ.get('BIQ_EXTRA_CHILD'):
        print('--- every module-level switch flipped')
        env = X.flipped_env()
        env['BIQ_EXTRA_CHILD'] = '1'
        cmd = [sys.executable, os.path.abspath(__file__), '--no-flip', '--show', str(a.show), '--limit',
               str(max(1000, a.limit // 4) if a.limit else 0), '--per-file', str(max(500, a.per_file // 4) if a.per_file else 0)]
        if a.corpus:
            cmd += ['--corpus'] + a.corpus
        rc |= subprocess.run(cmd + a.names, env=env).returncode
    sys.exit(rc)


if __name__ == '__main__':
    main()
