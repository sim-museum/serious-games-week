#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import os
os.environ['BIQ_BID_SIM'] = '0'
os.environ['BIQ_REASON_TEXT'] = '0'
os.environ['BIQ_RS_FIXES'] = '0'
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_extra_helpers as X
from diff_bid_extra_helpers import DATA_DIR, Point, bid_json, mkbid
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon, canon_rs, records
from backend import native_bidder as nb, auction_context
from backend.bidding_systems import get_system
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

NAMES = ['_responder_rebid', '_advance_partner_overcall', '_decide_bid_impl', '_rules_call', '_kokish_21',
         'decide_bid', 'decide_bid.hand', '_sanity_wrap', '_mark_system_alerts', '_rules_alert']


def py_call(name, P, a):
    sysm = P.system
    auction_context.set_current_system(None)
    if name == 'decide_bid.hand':
        return nb.decide_bid(P.state, P.e, sysm, hand=P.hand)
    if name == '_sanity_wrap':
        return nb._sanity_wrap(a['raw_bid'], P.state, P.e, sysm)
    if name == '_mark_system_alerts':
        s2 = nb._mark_system_alerts(P.state, sysm)
        return [b for _, b in s2.bids]
    if name == '_rules_alert':
        return nb._rules_alert(P.seat, P.dealer, a['prefix_bids'], a['call_bid'], P.vul, sysm)
    f = getattr(nb, name)
    return f(P.state, P.e, sysm)


def call_args(name, P, k, rng, raw):
    if name == '_sanity_wrap':
        b = raw
        return {'raw': bid_json(b)}, {'raw_bid': b}
    if name == '_rules_alert':
        if not P.auction:
            return None, None
        i = rng.randrange(len(P.auction))
        s = Seat((int(P.dealer) + i) % 4)
        c = P.auction[i]
        if c.is_pass or c.is_double or c.is_redouble:
            return None, None
        pre = P.auction[:i]
        return ({'prefix': [bid_json(b) for b in pre], 'call': bid_json(c)},
                {'prefix_bids': pre, 'call_bid': c, 'seat': s})
    return {}, {}


def strip(auction):
    out = []
    for b in auction:
        c = Bid(level=b.level, suit=b.suit, is_pass=b.is_pass, is_double=b.is_double, is_redouble=b.is_redouble,
                alert=False, explanation=b.explanation, rule_reason=b.rule_reason)
        out.append(c)
    return out


LEVELS_SUITS = [(l, s) for l in range(1, 8) for s in 'CDHSN']


def random_auction(rng, n):
    calls = []
    hi = (0, -1)
    order = {'C': 0, 'D': 1, 'H': 2, 'S': 3, 'N': 4}
    for _ in range(n):
        r = rng.random()
        if r < 0.45:
            calls.append(mkbid('P'))
        elif r < 0.55 and any(not c.is_pass for c in calls):
            calls.append(mkbid('X'))
        else:
            cands = [(l, s) for l, s in LEVELS_SUITS if (l, order[s]) > hi and l <= 5]
            if not cands:
                calls.append(mkbid('P'))
                continue
            l, s = rng.choice(cands[:rng.choice([4, 8, 14, 40])])
            hi = (l, order[s])
            calls.append(mkbid(f'{l}{s}', alert=rng.random() < 0.2))
    return calls


SYNTH = [
    ['2C', 'P', '2D', 'P', '2H', 'P'], ['2C', 'P', '2D', 'P', '2H', 'P', '2S', 'P', '3C', 'P'],
    ['2C', 'P', '2D', 'P', '2H', 'P', '2S', 'P', '2NT', 'P'], ['2C', 'P', '2D', 'P', '2H', 'X'],
    ['2C', 'P', '2D', 'P', '2H', 'P', '2S', 'P', '3D', 'P'], ['2C', 'P', '2D', 'P', '2NT', 'P'],
    ['1C', 'P', '1D', 'P', '1NT', 'P'], ['1H', '1S', 'P', '2S', 'P', 'P'], ['1NT', '2C', 'P', 'P'],
    ['1D', '2H', 'X', 'P'], ['1S', 'X', 'P', 'P'], ['1H', '2C', '2NT', '3C'], ['1NT', 'P', '2D', 'P', '2H', 'P'],
]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=300, help='at most N decision points from each corpus file')
    ap.add_argument('--random', type=int, default=2)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=6)
    ap.add_argument('names', nargs='*')
    a = ap.parse_args()
    names = a.names or NAMES
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_17.jsonl.zst')))
    rng = random.Random(17)
    stats = {n: [0, 0, 0, 0] for n in names}
    views = {'nt2c': 0, 'nt1c': 0, 'benj': 0, 'switch': 0}
    shown = [0]
    sys_cache = {}

    def check(P, label):
        for n in names:
            args, pyargs = call_args(n, P, 0, rng, P.auction[-1] if P.auction else mkbid('P'))
            if n == '_sanity_wrap':
                pyargs = {'raw_bid': rng.choice(P.auction) if (P.auction and rng.random() < 0.5) else rng.choice(
                    [mkbid('1NT'), mkbid('2H'), mkbid('3S'), mkbid('4H'), mkbid('X'), mkbid('P'), mkbid('2C'), mkbid('3NT')])}
                args = {'raw': bid_json(pyargs['raw_bid'])}
            if args is None:
                continue
            args['data_dir'] = DATA_DIR
            args['current'] = None
            pa = dict(pyargs)
            if n == '_rules_alert':
                P2 = P
                seat = pa['seat']

                class _P: pass
                Q = _P()
                Q.system, Q.state, Q.e, Q.hand, Q.dealer, Q.vul, Q.seat = P.system, P.state, P.e, P.hand, P.dealer, P.vul, seat
                args['seat'] = int(seat)
                Pq = Point(P.system_name, P.system, seat, P.dealer, P.vul, pa['prefix_bids'], P.hand)
                P_use, auction_in, codes, sname = Pq, Pq.auction_in, Pq.codes, P.system_name
                Qp = Pq
            else:
                P_use, auction_in, codes, sname = P, P.auction_in, P.codes, P.system_name
                Qp = P
            try:
                py = ('ok', canon(py_call(n, Qp, pa)))
            except Exception as ex:
                py = ('exc', type(ex).__name__)
                stats[n][2] += 1
            rs = biq_rs.nb_top_extra_call('native_bidder.' + n, codes, int(Qp.seat), int(Qp.dealer), Qp.vul.value, auction_in, sname,
                                          SYSTEMS_DIR, json.dumps(args))
            rs = (rs[0], canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
            stats[n][0] += 1
            same = py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])
            if py[0] == 'ok':
                v = py[1]
                if n == '_kokish_21':
                    nontriv = v is not None
                elif n == '_mark_system_alerts':
                    nontriv = any(x[6] for x in v) and False or (v is not None and len(v) > 0)
                elif n == '_rules_alert':
                    nontriv = v is not None
                else:
                    nontriv = isinstance(v, tuple) and v and v[0] == 'Bid' and not v[3]
                stats[n][3] += 1 if nontriv else 0
            if not same:
                stats[n][1] += 1
                if os.environ.get('NB_TOP_DUMP'):
                    with open(os.environ['NB_TOP_DUMP'], 'a') as fh:
                        fh.write(json.dumps({'name': n, 'sname': sname, 'codes': codes, 'seat': int(Qp.seat), 'dealer': int(Qp.dealer),
                                             'vul': Qp.vul.value, 'auction': auction_in, 'args': args}) + '\n')
                if shown[0] < a.show:
                    shown[0] += 1
                    print(f'FAIL {n} {label} {sname} auction {[b.to_str() for b in Qp.auction]} hand '
                          f'{[c.code52() for c in Qp.hand.cards]}:\n  python {py!r}\n  rust   {rs!r}')

    for rec in records(paths, a.per_file):
        sname = rec['system']
        system = sys_cache.setdefault(sname, get_system(sname))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction = []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            P = Point(sname, system, seat, dealer, vul, list(auction), hand)
            if k % 2 == 0 or k < 6:
                check(P, f'seed {rec["seed"]} #{rec["i"]} call {k}')
                if auction:
                    PW = Point(sname, system, seat, dealer, vul, strip(auction), hand)
                    check(PW, f'wire seed {rec["seed"]} #{rec["i"]} call {k}')
                for _ in range(a.random):
                    ra = random_auction(rng, rng.randrange(1, 13))
                    seat2 = Seat((int(dealer) + len(ra)) % 4)
                    check(Point(sname, system, seat2, dealer, vul, ra, hand), f'random call {k}')
                st = P.state
                if nb._nt_after_2c_view(st, system) is not st:
                    views['nt2c'] += 1
                if nb._nt_after_1c_view(st, system) is not st:
                    views['nt1c'] += 1
                if nb._benj_view(st, system)[0] is not st:
                    views['benj'] += 1
                if nb._switch_1c_view(st, system)[0] is not st:
                    views['switch'] += 1
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
    for sname in ['TwoOverOne', 'SAYC', 'Precision90M', 'StandardAcol']:
        system = sys_cache.setdefault(sname, get_system(sname))
        for calls in SYNTH:
            for rep in range(12):
                from backend.models import Card
                deck = [Card(su, r) for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) for r in __import__('backend.models', fromlist=['Rank']).Rank]
                rng.shuffle(deck)
                hand = Hand(cards=deck[:13])
                auction = [mkbid(c, alert=(c in ('2C', '2S') and rng.random() < 0.7)) for c in calls]
                seat = Seat(len(auction) % 4)
                check(Point(sname, system, seat, Seat.NORTH, Vulnerability.NONE, auction, hand), f'synth {calls}')
    bad = 0
    for n in names:
        c, m, e, nt = stats[n]
        bad += m
        flag = 'OK  ' if m == 0 and nt > 0 else ('DIFF' if m else 'UNEXERCISED')
        if not (m == 0 and nt > 0):
            bad += 0 if m else 1
        print(f'{flag} {n}: {c} checks, {m} mismatches, {e} python exceptions, {nt} non-trivial')
    print(f'views seen: {views}')
    print(f'mismatches {bad}')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
