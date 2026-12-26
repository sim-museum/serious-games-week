#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import os
import random
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
import diff_bid_extra_nb_l0 as L0
import diff_bid_extra_nb_l1c as L1
import diff_bid_extra_nb_l2 as L2
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

ADAPTERS = ['_trump_set_level', '_benjamin_auction', '_respond_to_1nt_competitive']
EXTRAS = ['_cuebids_made_so_far', '_is_gerber_4c', '_maybe_initiate_cuebid', '_cue_no_pass', '_opener_suit_rebid',
          '_benjamin_auction_gf']
PORTED = ADAPTERS + EXTRAS
SYSTEMS = L1.SYSTEMS
pick = L1.pick
tup = L1.tup
canon = L1.canon
SYN = L1.SYN

RESP = ['1H', '1S', '1D', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', '3S', '3NT', '4C', '4D', '4H', '4S', 'X', 'XX', '1H', '1S', '2C', '2D', '2NT', '3C', '3H']
OVC = ['X', '1D', '1H', '1S', '1NT', '2C', '2D', '2H', '2S', '2NT', '3C', '3D', '3H', 'P', 'P']


def mk3(rng, fam):
    if fam == 'rebid':
        o = pick(rng, ['1C', '1D', '1H', '1S'])
        s = [('me', o, rng.random() < 0.15)]
        if rng.random() < 0.3:
            s.append(('lho', pick(rng, OVC)))
        s.append(('pd', pick(rng, RESP), rng.random() < 0.25))
        if rng.random() < 0.3:
            s.append(('rho', pick(rng, OVC)))
        if rng.random() < 0.5:
            s.append(('me', pick(rng, RESP[:-1] + ['4NT', '5C', '5D']), rng.random() < 0.15))
            if rng.random() < 0.3:
                s.append(('lho', pick(rng, OVC)))
            s.append(('pd', pick(rng, RESP + ['P']), rng.random() < 0.25))
            if rng.random() < 0.4:
                s.append(('rho', pick(rng, OVC)))
        return s
    if fam == 'cuepass':
        first = pick(rng, ['me', 'pd'])
        other = 'pd' if first == 'me' else 'me'
        o = pick(rng, ['1H', '1S', '1C', '1D', '2C'])
        chain = [(first, o, o == '2C'), (other, pick(rng, ['2C', '2D', '2H', '2S', '3H', '3S', '4C', '4D', '1S', '3C', '3D', '4H'])),
                 (first, pick(rng, ['3H', '3S', '4C', '4D', '4H', '3NT', '4S', '2S', '3D', '3C'])),
                 (other, pick(rng, ['4C', '4D', '4H', '3NT', '4S', '3S', '3H'])),
                 (first, pick(rng, ['4D', '4H', '4C', '4S', '5C']))]
        n = pick(rng, [3, 3, 4, 4, 5])
        s = chain[:n]
        if s[-1][0] != 'pd':
            s = s[:-1]
        if rng.random() < 0.1:
            s.insert(rng.randrange(1, len(s) + 1), (pick(rng, ['lho', 'rho']), pick(rng, ['X', '2H', 'P'])))
        return s
    if fam == 'revnt':
        o = pick(rng, ['1C', '1D', '1D'])
        rev = pick(rng, ['2H', '2S', '2D', '2H'])
        return [('me', o), ('pd', '1NT'), ('me', rev), ('pd', pick(rng, ['2NT', '3C', '3D', '3H', '3S', '3' + o[1], '2S', '2H', 'P', '4H', '3NT']))]
    if fam == 'gerber':
        n = pick(rng, ['1NT', '2NT', '3NT'])
        s = [('pd', n), ('me', '4C')]
        if rng.random() < 0.6:
            s.append(('pd', pick(rng, ['4D', '4H', '4S', '4NT'])))
        if rng.random() < 0.15:
            s.insert(1, ('rho', pick(rng, ['P', 'X', '2H'])))
        return s
    if fam == 'nmf':
        o = pick(rng, ['1C', '1D'])
        mnr = 'D' if o == '1C' else 'C'
        M = pick(rng, ['1H', '1S'])
        s = [('me', o), ('pd', M), ('me', '1NT'), ('pd', '2' + mnr)]
        if rng.random() < 0.5:
            s += [('me', pick(rng, ['2H', '2S', '2NT', '3' + M[1], '3NT'])), ('pd', pick(rng, ['2NT', '3' + M[1], '3NT', '4' + M[1], '2' + M[1], '3C', '3D']))]
        return s
    if fam == 'gf':
        return [('me', '2D', True), ('pd', pick(rng, ['2NT', '3NT', '2NT', '3NT', '2H', '2S', '3C']))]
    raise KeyError(fam)


def strong_hand(rng, lo):
    for _ in range(400):
        h = L2.rand_hand2(rng, None, None)
        if Hand.from_pbn(h).hcp() >= lo:
            return h
    return h


def positions(rng, reps, corpus_recs):
    for fam, mult in (('rebid', 40), ('cuepass', 15), ('revnt', 12), ('gerber', 4), ('nmf', 10), ('gf', 8)):
        for i in range(reps * mult):
            spec = mk3(rng, fam)
            calls = L1.build(spec, rng)
            if len(calls) > 24:
                continue
            ls = None
            lens = None
            if fam == 'rebid' and spec[0][0] == 'me' and rng.random() < 0.5:
                ls = 'SHDC'.index(spec[0][1][1]) if spec[0][1][1] in 'SHDC' else None
                if ls is not None and rng.random() < 0.5:
                    ls = None
            hd = strong_hand(rng, rng.choice([24, 25, 26])) if fam == 'gf' else (strong_hand(rng, 15) if fam == 'revnt' else L2.rand_hand2(rng, None, lens))
            yield {'system': pick(rng, SYSTEMS if fam != 'gf' else ['StandardFrench', 'Rival', 'StandardFrench', 'SAYC']), 'hand': hd, 'seat': rng.randrange(4),
                   'vul': pick(rng, ['None', 'N-S', 'E-W', 'Both']), 'calls': calls, 'fam': fam}
    for pos in L2.positions(rng, max(1, reps // 4), corpus_recs, 0):
        yield pos


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--reps', type=int, default=300)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--per-file', type=int, default=0)
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--seed', type=int, default=20261204)
    ap.add_argument('--coverage', action='store_true')
    a = ap.parse_args()
    rng = random.Random(a.seed)
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_8.jsonl.zst')))
    corpus_recs = D.records(paths, a.per_file) if a.per_file else iter(())
    cov = L1.Cov(['_opener_suit_rebid', '_benjamin_auction', '_maybe_initiate_cuebid', '_cue_no_pass',
                  '_respond_to_1nt_competitive', '_cuebids_made_so_far', '_is_gerber_4c',
                  '_trump_set_level']) if a.coverage else None
    stats = {}
    seen = {}
    shown = [0]
    sysobj = {}

    def check(key, py_call, rs_call, label):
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
    for pos in positions(rng, a.reps, corpus_recs):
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
            return lambda: biq_rs.nb_l34a_extra_call(name, *ci, tuple(args))

        ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
        for n in ADAPTERS:
            f, order = D.resolve('native_bidder.' + n)
            check(n, lambda: f(*[ctx[o] for o in order]),
                  lambda: biq_rs.bidder_call('native_bidder.' + n, *ci[:3], vul.value, ci[4], system_name, D.SYSTEMS_DIR), lab)

        for tr in (Suit.HEARTS, Suit.SPADES, Suit.CLUBS):
            check('_cuebids_made_so_far', lambda: nb._cuebids_made_so_far(state, tr), rsx('_cuebids_made_so_far', [int(tr)]), lab)
        for tr in (Suit.HEARTS, Suit.SPADES, Suit.DIAMONDS, Suit.NOTRUMP):
            check('_maybe_initiate_cuebid', lambda: nb._maybe_initiate_cuebid(state, e, tr), rsx('_maybe_initiate_cuebid', [int(tr)]),
                  lab + f' trump {tr}')

        xs = [nb.bid(4, Suit.CLUBS), rng.choice(SYN)]
        if state.partner_bids:
            xs.append(state.partner_bids[-1])
        if auction:
            xs.append(auction[-1])
        for x in xs:
            check('_is_gerber_4c', lambda: nb._is_gerber_4c(state, x), rsx('_is_gerber_4c', [tup(x)]), lab + f' X {x.to_str()}')
        for x in [nb.passb(), nb.passb(), rng.choice(SYN)]:
            check('_cue_no_pass', lambda: nb._cue_no_pass(x, state, e), rsx('_cue_no_pass', [tup(x)]), lab + f' raw {x.to_str()}')

        bv, _m = nb._benj_view(state, system)
        if bv is not state:
            ci_v = ci_of(hand, seat, dealer, vul, [b for _, b in bv.bids], system_name)
            check('_benjamin_auction_gf', lambda: nb._benjamin_auction(bv, e, system),
                  lambda: biq_rs.nb_l34a_extra_call('_benjamin_auction', *ci_v, (True,)), lab + ' benj view')

        op = state.opening_bid
        if op is not None and op.level == 1 and op.suit is not None and op.suit != Suit.NOTRUMP and state.partner_bids:
            pls = [state.partner_bids[-1]]
            if rng.random() < 0.15:
                pls.append(rng.choice(SYN))
            for pl in pls:
                check('_opener_suit_rebid', lambda: nb._opener_suit_rebid(state, e, op, pl, system),
                      rsx('_opener_suit_rebid', [tup(op), tup(pl)]), lab + f' p_last {pl.to_str()}')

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
