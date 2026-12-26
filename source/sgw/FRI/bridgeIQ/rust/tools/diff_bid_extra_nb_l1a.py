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
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
import diff_bid_extra_nb_l0 as L0
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

tup, canon = L0.tup, L0.canon
SYNTH_SYSTEMS = L0.SYNTH_SYSTEMS
VARIANTS = ['classic', '1430', '0314', 'other']
EXTRAS = ['_resolve_rkc_keys', '_s2_try', '_nt_after_1c_fix', '_nt_after_2c_fix', '_benj_out',
          '_strong_2c_second_calls', '_opening_min_hcp', '_response_min_hcp', '_balance_1m2m', '_negx_2l_min8']

PROTOS = """
P
P P
P P P
1NT P 4C P 4D P
2NT P 4C P 4NT P
1NT P 3S P 3NT P
1NT P 3H P 3NT P
1NT P 2C P 3H P
1NT P 2C P 3S P
1NT P 2C P 2H P 3NT P
1C P 1NT P 4NT P 5C P
1S P 3S P 4NT P 5H P
1H P 2H P 4NT P 5D P
1H P 3H P 4NT P 5C P
1D P 1H P 1NT P 4NT P
1H P 2H P P
1S P 2C P
1S P 2C P
2S 3H 3S 4H
2S 3H 3S 4H
2H 3S 3H 4S
1D P 1H P 2D P
1D P 1S P 2D P
1D P 1H P
1S P 2S P P
1H P 2H P P P
1D P 1H P 2NT P 4NT P
1C P 1D P 1NT P
1C P 1D P 2NT P
1C P 1D P 2NT P 3C P 3D P
1C P 1D P 2NT P 3C P 3S P
1C P 1D P 1NT P 3H P
2C P 2D P 2NT P
2C P 2D P 3NT P
2C P 2D P 2NT P 3C P 3H P
2C P 2D P 2S P
2C P 2D P 2H P
2C P 2D P 2S P 3C P
2C P 2H P 2S P
2C P 3NT P
2C P 2NT P
2C P 2NT P 3C P
2C P 2D P 2S P 3S P 4NT P
3NT P 4C P
3NT P 4C P 4D P
3NT P 4NT P
1NT P 2S P 3C P
1NT P 3C P 3D P
1NT P 2S P 3C P 3D P
1D P 1H P 4C P
1D P 1S P 4C P
1H P 1S P 4D P
1D P 1H P 3H P 3S P
1H P 2D P 2NT P
1S P 3S P 3NT P
1D P 1H P 2H P 3H P
1S P 2H P 3H P
1D P 1S P 2S P 3C P
1D P 1S P 1NT P 3C P
1D P 1H P 2H P 3C P
1H P 2H P 3C P
1D P 1H P 1NT P 3D P
1C P 1H P 1S P 4C P
1C P 2D P 2S P 4H P
1C P 2D P 2S P 2NT P 3D P
1C P 2C P 2S P 2NT P 3D P
1C P 2C P 2H P 2NT P 3S P
1C P 2D P 2H P 4D P
1C P 1H P 2H P 2S P
1C P 1H P 1S P 2H P
1C P 1H P 1S P 2NT P
1C P 1H P 1NT P 2C P
1C P 1H P 1NT P 2C P 2H P
1C P 1H P 1S P 2H P 2NT P
1D P 1H P 2D P
1D P 1S P 2D P
1S P 2C P 2H P
1S P 2C P 3H P
1S P 2C P 2S P
1D P 1H P
1D P 1S P
2H 2S
2H 3D
2S 3H
1H 4S
1D 3S
1D 4H
3H P 4H
3S P 4S
3C P
3D P
1D 1S X P 3H P
1D 1H X 2H P P X P
1D 1H X 2H X P
1D 1S X 2S 3H P
1D 1S X 2S 3H 4S
1D 1S X 2S 3S P
1D 1H X 2H 2S 3H X P
1C 1S X P
1C 2S X P
1C 3D X P
1C 2H X P
1C 1S X 2S P P
1NT P 2C P 3H P
1NT P 2C P 3S P
2S 3H P 4H P P 4S
2H 3S P 4S P P 4H
1D 1S 4H
1S 2H 4S
1H 1S 4D
1D 1NT
1S 1NT
1H 1NT
1H X
1S X
1D 2H
1S 2C
1C 2D
1NT 2D 3H P
1NT 2S 3H P
1NT 2D 3S P
1NT 2S 3C P
1NT 2H 3D P
1C X P
1C 1H X P
1H P 2NT P 3C P
1S P 2NT X 3C P
1D P 1H P 1S P 2C P 2NT P 3H P
1D P 1S P 1NT P 2C P 2NT P 3S P
1D P 2C P 2D P 2S P 2NT P 3D P
1C P 1H P 3D P
1C P 1NT 3H P P
1C P 1H 3D P P
1C X 1H 2D P P
1C 2S 3D 3S P P
1C 1S 3D 3H P P
1C 2H 2S 4H P P
2H P 3H 4S
2S 3H 3S 4H
2S X 3S 4C
2H 4S
2S 4H
1H P 1NT P 3H P
1S P 1NT P 3S P
1D P 1S P 1NT P
1H P 1S P 1NT P
1C P 1D P 1NT P
1D P 1H P 1NT P
2C
2C P
2C P 2D P
P 2C P 2D P
2D P 2H P
2D P 2NT P
3NT
3NT P
1NT P 3NT P
1D P 1H P 1NT P 2NT P
P 1NT P 2C P 2D P
1C P 1D P 1NT P 2C P
1D P 1H P 2NT P
""".strip().splitlines()
PROTOS = [p.split() for p in PROTOS]
CALLS = ['P', 'P', 'X', 'XX'] + [f'{lv}{su}' for lv in range(1, 6) for su in ('C', 'D', 'H', 'S', 'NT')]


def mutate(rng, proto):
    calls = list(proto)
    if rng.random() < 0.5:
        calls = ['P'] * rng.randint(0, 3) + calls
    out = []
    for c in calls:
        r = rng.random()
        if r < 0.10:
            out.append(rng.choice(CALLS))
        elif r < 0.13:
            continue
        elif r < 0.20:
            out.append(c)
            out.append('P')
        elif r < 0.23 and c[0].isdigit():
            lv = int(c[0]) + rng.choice([-1, 1])
            out.append(f'{max(1, min(7, lv))}{c[1:]}')
        else:
            out.append(c)
    return out


def random_deal(rng):
    pool = {su: list(range(13)) for su in range(4)}
    hands = []
    for h in range(4):
        w = [rng.random() ** rng.choice([1, 3]) for _ in range(4)]
        bias = rng.choice([0.0, 0.0, 0.15, 0.3])
        cards = []
        for _ in range(13):
            avail = [su for su in range(4) if pool[su]]
            su = rng.choices(avail, weights=[w[s] + 0.02 for s in avail])[0]
            rw = [2.718 ** (-bias * r) for r in pool[su]]
            r = rng.choices(pool[su], weights=rw)[0]
            pool[su].remove(r)
            cards.append((su, r))
        hands.append('.'.join(''.join('AKQJT98765432'[r] for su2, r in sorted(cards, key=lambda x: x[1]) if su2 == su)
                              for su in range(4)))
    return hands


def synthetic_records(per_proto, seed=20261201):
    rng = random.Random(seed)
    i = 0
    for proto in PROTOS:
        for k in range(per_proto):
            calls = proto if k % 3 == 0 else mutate(rng, proto)
            full = [[c, rng.random() < 0.2, rng.choice(['', 'negative', 'x']), ''] for c in calls]
            hands = random_deal(rng)
            yield {'system': rng.choice(SYNTH_SYSTEMS), 'pbn': 'N:' + ' '.join(hands), 'dealer': rng.choice('NESW'),
                   'vul': rng.choice(['None', 'N-S', 'E-W', 'Both']), 'calls': full + [['P', False, '', '']],
                   'seed': 'synth', 'i': i}
            i += 1


def fixed_bids():
    out = [Bid(is_pass=True), Bid(is_double=True, explanation='Negative double'), Bid(is_redouble=True)]
    for lv in (1, 2, 3, 4):
        for su in (0, 1, 2, 3, 4):
            out.append(Bid(level=lv, suit=Suit(su)))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0)
    ap.add_argument('--per-file', type=int, default=0)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--synthetic', type=int, default=60, help='mutants per prototype (0 = none)')
    a = ap.parse_args()
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_2.jsonl.zst')))
    stats, nontrivial = {}, {}
    shown = [0]
    rng = random.Random(7)
    fixed = fixed_bids()

    def note(name, py):
        nontrivial.setdefault(name, 0)
        if py[0] == 'ok' and py[1] not in (None, False):
            nontrivial[name] += 1

    def check(name, ctx_in, py_call, args, label):
        s = stats.setdefault(name, [0, 0, 0])
        try:
            py = ('ok', canon(py_call()))
        except Exception as ex:
            py = ('exc', type(ex).__name__)
            s[2] += 1
        rs = biq_rs.nb_l1a_extra_call(name, *ctx_in, tuple(args))
        rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
        s[0] += 1
        note(name, py)
        if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
            s[1] += 1
            if shown[0] < a.show:
                shown[0] += 1
                print(f'FAIL {name} {label} args {args!r}:\n  python {py!r}\n  rust   {rs!r}')

    sysobjs = {}

    def getsys(n):
        return sysobjs.setdefault(n, D.get_system(n))

    grid = L0.synthetic_bids() + [Bid(level=lv, suit=Suit(su), alert=True) for lv in (2,) for su in range(5)]
    base_hand = Hand.from_pbn('AKQJ2.K43.987.T65')
    for sname in SYNTH_SYSTEMS:
        base_in = ([c.code52() for c in base_hand.cards], 0, 0, 'None', [], sname, D.SYSTEMS_DIR)
        sysobj = getsys(sname)
        for b in grid:
            for uses in (False, True):
                sy = sysobj if uses else None
                check('_opening_min_hcp', base_in, lambda: nb._opening_min_hcp(b, sy), [tup(b), uses], 'grid ' + sname)
        for b in grid:
            for op in grid + [None]:
                for uses in (False, True):
                    sy = sysobj if uses else None
                    check('_response_min_hcp', base_in, lambda: nb._response_min_hcp(b, op, sy),
                          [tup(b), None if op is None else tup(op), uses], 'grid ' + sname)

    adapters = {n: D.resolve(n) for n in biq_rs.bidder_names() if n.startswith('native_bidder.')}
    import re
    src = open(os.path.join(HERE, '..', 'biq_core', 'src', 'bidder', 'nb_l1a.rs')).read()
    mine = set(re.findall(r'\("(native_bidder\.\w+)"', src))
    points = 0

    def records():
        yield from L0.limited(D.records(paths, a.per_file), a.limit)
        if a.synthetic:
            yield from synthetic_records(a.synthetic)

    for rec in records():
        system_name = rec['system']
        system = getsys(system_name)
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction, auction_in = [], []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
            e = nb.evaluate_hand(hand)
            ci = ([c.code52() for c in hand.cards], int(seat), int(dealer), vul.value, list(auction_in), system_name, D.SYSTEMS_DIR)
            lab = f'{system_name} seed {rec["seed"]} #{rec["i"]} call {k}'
            ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
            real_calls = [x for _, x in state.bids]
            args_bids = (real_calls[-4:] + fixed[:3] + [rng.choice(fixed[3:]) for _ in range(3)])

            if rec['seed'] == 'synth':
                for n, (f, order) in adapters.items():
                    if order is None or n not in mine:
                        continue
                    s_ = stats.setdefault(n, [0, 0, 0])
                    try:
                        py = ('ok', D.canon(f(*[ctx[o] for o in order])))
                    except Exception as ex:
                        py = ('exc', type(ex).__name__)
                        s_[2] += 1
                    rs = biq_rs.bidder_call(n, *ci[:3], vul.value, ci[4], system_name, D.SYSTEMS_DIR)
                    rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
                    s_[0] += 1
                    note(n, py)
                    if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
                        s_[1] += 1
                        if shown[0] < a.show:
                            shown[0] += 1
                            print(f'FAIL {n} {lab}:\n  python {py!r}\n  rust   {rs!r}')

            for b in [x for x in real_calls if not x.is_pass][-3:] + [Bid(level=4, suit=Suit.NOTRUMP)]:
                for v in VARIANTS[:3]:
                    for uses in (False, True):
                        sy = system if uses else None
                        check('_resolve_rkc_keys', ci, lambda: nb._resolve_rkc_keys(e, state, b, v, sy), [tup(b), v, uses], lab)
            for b in args_bids:
                check('_s2_try', ci, lambda: nb._s2_try(b, state), [tup(b)], lab)
                for mode in ('rebid', 'other'):
                    check('_benj_out', ci, lambda: nb._benj_out(b, mode, state), [tup(b), mode], lab)
                check('_balance_1m2m', ci, lambda: nb._balance_1m2m(state, e, b), [tup(b)], lab)
                check('_negx_2l_min8', ci, lambda: nb._negx_2l_min8(state, e, b), [tup(b)], lab)
                check('_strong_2c_second_calls', ci, lambda: nb._strong_2c_second_calls(state, e, system, b), [tup(b)], lab)
            for b in [Bid(is_pass=True), Bid(level=3, suit=Suit.CLUBS), Bid(level=3, suit=Suit.NOTRUMP),
                      Bid(level=4, suit=Suit.HEARTS), Bid(is_double=True)]:
                for lvl in (None, 0, 1, 2, 3):
                    def f1c(b=b, lvl=lvl):
                        if lvl is None:
                            if hasattr(state, '_nt_after_1c'):
                                del state._nt_after_1c
                        else:
                            state._nt_after_1c = lvl
                        try:
                            return nb._nt_after_1c_fix(b, state, e)
                        finally:
                            if hasattr(state, '_nt_after_1c'):
                                del state._nt_after_1c
                    check('_nt_after_1c_fix', ci, f1c, [tup(b), lvl], lab)

                def swapped(old, new):
                    return [Bid(level=2, suit=Suit.NOTRUMP) if (x.level == 2 and x.suit == Suit.CLUBS and not x.is_double) else x
                            for x in auction] if old == '2C' else \
                           [Bid(level=1, suit=Suit.NOTRUMP) if (x.level == 1 and x.suit == Suit.CLUBS) else x for x in auction]
                for vk, vauc in (('same', None), ('copy', list(auction)), ('2nt', swapped('2C', '2NT')), ('1nt', swapped('1C', '1NT'))):
                    def f2c(b=b, vauc=vauc):
                        view = state if vauc is None else nb.parse_auction(seat=seat, dealer=dealer, auction=vauc, vulnerability=vul)
                        return nb._nt_after_2c_fix(b, view, state, e)
                    vin = None if vauc is None else [(x.level, None if x.suit is None else int(x.suit), x.is_pass, x.is_double,
                                                      x.is_redouble, bool(x.alert), x.explanation, x.rule_reason) for x in vauc]
                    check('_nt_after_2c_fix', ci, f2c, [tup(b), vin], lab + ' view ' + vk)
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            auction_in.append((b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double,
                               b.is_redouble, bool(alert), expl, reason))
            points += 1
    bad = 0
    off = []
    for n, (c, m, ex) in sorted(stats.items()):
        bad += m
        nt = nontrivial.get(n, 0)
        print(f'{"OK  " if m == 0 and c else "DIFF"} {n}: {c} checks, {m} mismatches, {ex} python exceptions, {nt} non-trivial results')
        if nt == 0:
            off.append(n)
    print(f'decision points {points}, functions {len(stats)}, mismatches {bad}')
    if off:
        print('no non-trivial result for:', ' '.join(off))
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
