#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import itertools
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

Seat, Suit = Seat, Suit
VARIANTS = ['classic', '1430', '0314', 'other']


def tup(b):
    if b is None:
        return None
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def canon(x):
    if isinstance(x, dict):
        return [(canon(k), canon(v)) for k, v in x.items()]
    if isinstance(x, tuple):
        return tuple(canon(y) for y in x)
    return D.canon(x)


class NoSys:
    pass


def synthetic_bids():
    out = []
    for level in range(0, 8):
        for suit in [None, 0, 1, 2, 3, 4]:
            out.append(Bid(level=level, suit=None if suit is None else Suit(suit), explanation='x', alert=level % 2 == 1))
    out.append(Bid(is_pass=True))
    out.append(Bid(is_double=True))
    out.append(Bid(is_redouble=True))
    return out


SYNTH_SYSTEMS = ['SAYC', 'TwoOverOne', 'StandardAcol', 'StandardFrench', 'Precision90M', 'Rival']


def limited(recs, limit):
    n = 0
    for rec in recs:
        yield rec
        n += len(rec['calls'])
        if limit and n >= limit:
            return


def synthetic_records(n):
    import random
    rng = random.Random(20261130)
    suits = 'CDHSN'
    for i in range(n):
        cards = list(range(52))
        rng.shuffle(cards)
        hands = []
        for h in range(4):
            sub = sorted(cards[13 * h:13 * h + 13])
            hands.append('.'.join(''.join('AKQJT98765432'[c % 13] for c in sub if c // 13 == su) for su in range(4)))
        calls = []
        r = rng.random()
        if r < 0.35:
            calls += [['P', False, '', '']] * rng.randint(0, 2) + [['1NT', rng.random() < 0.2, 'x', '']]
            if rng.random() < 0.8:
                calls.append([rng.choice(['2C', '2D', '2H', '2S', '2NT', 'X', '3C']), rng.random() < 0.8, 'ml', ''])
        elif r < 0.5:
            calls += [['P', False, '', '']] * rng.randint(0, 2) + [['1C', True, 'strong', '']]
            if rng.random() < 0.6:
                calls.append(rng.choice([['P', False, '', ''], ['X', False, '', ''], ['1H', False, '', '']]))
        for _ in range(rng.randint(0, 9 - min(len(calls), 9))):
            q = rng.random()
            if q < 0.35:
                calls.append(['P', False, '', ''])
            elif q < 0.45:
                calls.append(['X', False, '', ''])
            elif q < 0.5:
                calls.append(['XX', False, '', ''])
            else:
                calls.append([f'{rng.randint(1, 5)}{rng.choice(["C", "D", "H", "S", "NT", "NT"])}', rng.random() < 0.3, 'e', rng.choice(['', 'r'])])
        yield {'system': rng.choice(SYNTH_SYSTEMS), 'pbn': 'N:' + ' '.join(hands), 'dealer': rng.choice('NESW'),
               'vul': rng.choice(['None', 'N-S', 'E-W', 'Both']), 'calls': calls + [['P', False, '', '']], 'seed': 'synth', 'i': i}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--synthetic', type=int, default=4000, help='random auctions run through every adapter and extra')
    a = ap.parse_args()
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_1.jsonl.zst')))
    stats = {}
    seen = {}
    shown = [0]

    def check(name, ctx_in, py_call, args, label):
        s = stats.setdefault(name, [0, 0, 0])
        try:
            py = ('ok', canon(py_call()))
        except Exception as ex:
            py = ('exc', type(ex).__name__)
            s[2] += 1
        rs = biq_rs.nb_l0_extra_call(name, *ctx_in, tuple(args))
        rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
        s[0] += 1
        seen.setdefault(name, set()).add(repr(py)[:60])
        if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
            s[1] += 1
            if shown[0] < a.show:
                shown[0] += 1
                print(f'FAIL {name} {label} args {args!r}:\n  python {py!r}\n  rust   {rs!r}')

    sysnames = {}
    points = 0
    base_hand = Hand.from_pbn('AKQJ2.K43.987.T65')
    base_in = (base_hand.cards and [c.code52() for c in base_hand.cards], 0, 0, 'None', [], 'SAYC', D.SYSTEMS_DIR)
    bsys = D.get_system('SAYC')
    for b in synthetic_bids():
        for v in VARIANTS:
            check('_parse_rkc_response', base_in, lambda: nb._parse_rkc_response(b, v), [tup(b), v], 'synthetic')
        check('_call_key', base_in, lambda: nb._call_key(b), [tup(b)], 'synthetic')
        check('_swap_1c_answer', base_in, lambda: nb._swap_1c_answer(b), [tup(b)], 'synthetic')
        for lv, su in itertools.product([1, 2, 5], [0, 1, 4]):
            check('_is_call', base_in, lambda: nb._is_call(b, lv, Suit(su)), [tup(b), lv, su], 'synthetic')
    for v in VARIANTS:
        check('_rkc_response_levels', base_in, lambda: nb._rkc_response_levels(v), [v], 'synthetic')
    for ll, ls, trump in itertools.product(range(0, 9), [None, 0, 1, 2, 3, 4], range(4)):
        for cands, excl in [({0, 1, 2, 3}, set()), ({0, 3}, {3}), ({2}, set()), (set(), set()), ({0, 1, 2, 3, 4}, {1})]:
            check('_cheapest_cuebid', base_in,
                  lambda: nb._cheapest_cuebid(Suit(trump), ll, None if ls is None else Suit(ls),
                                              {Suit(x) for x in cands}, {Suit(x) for x in excl}),
                  [trump, ll, ls, sorted(cands), sorted(excl)], 'synthetic')

    adapters = {n: D.resolve(n) for n in biq_rs.bidder_names() if n.startswith('native_bidder.')}
    for rec in itertools.chain(limited(D.records(paths), a.limit), synthetic_records(a.synthetic)):
        system_name = rec['system']
        system = sysnames.setdefault(system_name, D.get_system(system_name))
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
            fresh = Bid(level=1, suit=Suit.CLUBS)
            idx_of = {id(b): i for i, (_, b) in enumerate(state.bids)}
            for b in [x for _, x in state.bids] + [fresh]:
                i = idx_of.get(id(b))
                check('_cheapest_level_over_auction_before', ci, lambda: nb._cheapest_level_over_auction_before(state, b), [i], lab)
                check('_opps_bid_since', ci, lambda: nb._opps_bid_since(state, b), [i], lab)
                check('_is_call', ci, lambda: nb._is_call(b, 1, Suit.CLUBS), [tup(b), 1, 3], lab)
                check('_call_key', ci, lambda: nb._call_key(b), [tup(b)], lab)
                check('_swap_1c_answer', ci, lambda: nb._swap_1c_answer(b), [tup(b)], lab)
                for v in VARIANTS[:3]:
                    check('_parse_rkc_response', ci, lambda: nb._parse_rkc_response(b, v), [tup(b), v], lab)
            for su in range(5):
                check('_cheapest_level_over_auction', ci, lambda: nb._cheapest_level_over_auction(state, Suit(su)), [su], lab)
                check('_has_stopper', ci, lambda: nb._has_stopper(e, Suit(su)), [su], lab)
                check('_game_level', ci, lambda: nb._game_level(Suit(su)), [su], lab)
            for su in range(4):
                check('_s2_side_suit', ci, lambda: nb._s2_side_suit(e, Suit(su)), [su], lab)
                for uses in (False, True):
                    sy = system if uses else None
                    check('_nt_five_major_quality_ok', ci, lambda: nb._nt_five_major_quality_ok(sy, e, Suit(su)), [su, uses], lab)
            for n in (4, 5, 6, 7):
                check('_benj_solid', ci, lambda: nb._benj_solid(e, n), [n], lab)
            for tr in [None, 0, 1, 2, 3, 4]:
                t = None if tr is None else Suit(tr)
                check('_has_trump_queen', ci, lambda: nb._has_trump_queen(e, t), [tr], lab)
                for uses in (False, True):
                    sy = system if uses else None
                    check('_keycard_count', ci, lambda: nb._keycard_count(e, t, sy), [tr, uses], lab)
            fr = nb._first_round_controls(e) | nb._second_round_controls(e)
            ls_py = state.last_suit_bid
            ls = None if ls_py is None else int(ls_py)
            for tr in range(4):
                for lsx in (ls, None, 0):
                    for cands, excl in [(fr, set()), ({Suit(x) for x in range(4)}, set()), (fr, {Suit.CLUBS})]:
                        check('_cheapest_cuebid', ci,
                              lambda: nb._cheapest_cuebid(Suit(tr), max(state.last_level, 1), None if lsx is None else Suit(lsx), cands, excl),
                              [tr, max(state.last_level, 1), lsx, sorted(int(x) for x in cands), sorted(int(x) for x in excl)], lab)
            for kind, ctor in ((0, lambda s: s), (1, nb._NTOvercallRange), (2, nb._NTOvercallRange16)):
                v = ctor(system)
                check('_nt_response_thresholds', ci, lambda: nb._nt_response_thresholds(v), [kind], lab)
                for after in ('1NT', '2NT'):
                    check('_nt_transfers', ci, lambda: nb._nt_transfers(v, after), [kind, after], lab)
            check('_nt_overcall_range', ci,
                  lambda: 2 if isinstance(nb._nt_overcall_range(system), nb._NTOvercallRange16) else 1, [], lab)
            for uses in (False, True):
                sy = system if uses else None
                check('_partner_suit_lengths', ci, lambda: nb._partner_suit_lengths(state, sy), [uses], lab)
                for _, b in state.bids[:3] + [(0, None), (0, Bid(level=2, suit=Suit.DIAMONDS)), (0, Bid(level=2, suit=Suit.SPADES))]:
                    check('_strong_two', ci, lambda: nb._strong_two(b, sy), [tup(b), uses], lab)

            class View:
                pass
            for lvl in (None, 0, 1, 2, 3):
                for opener in (None, int(seat), (int(seat) + 1) % 4):
                    vw = View()
                    vw.seat = seat
                    vw.opener_seat = None if opener is None else Seat(opener)
                    if lvl is not None:
                        vw._nt_after_1c = lvl
                    check('_nt_after_1c_eval', ci, lambda: nb._nt_after_1c_eval(vw, e).hcp, [lvl, opener], lab)

            ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
            for n, (f, order) in adapters.items():
                if order is None:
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
                seen.setdefault(n, set()).add(repr(py)[:60])
                if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
                    s_[1] += 1
                    if shown[0] < a.show:
                        shown[0] += 1
                        print(f'FAIL {n} {lab}:\n  python {py!r}\n  rust   {rs!r}')
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            auction_in.append((b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double,
                               b.is_redouble, bool(alert), expl, reason))
            points += 1
    bad = 0
    for n, (c, m, ex) in sorted(stats.items()):
        bad += m
        print(f'{"OK  " if m == 0 and c else "DIFF"} {n}: {c} checks, {m} mismatches, {ex} python exceptions, {len(seen.get(n, ()))} distinct results')
    print(f'decision points {points}, functions {len(stats)}, mismatches {bad}')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
