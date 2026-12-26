#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import enum
import glob
import importlib
import inspect
import io
import json
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
os.environ.setdefault('BIQ_BID_SIM', '0')

from backend import biq_rs
from backend.models import Bid, Card, Hand, Seat, Suit, Vulnerability
from backend.native_bidder import evaluate_hand, parse_auction
from backend.bidding_systems import get_system

SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
ARG_STATE, ARG_E, ARG_SYS, ARG_HAND = ('state',), ('e', 'eval_', 'ev', 'hand_eval'), ('system', 'sys_', 'system_', 'sys'), ('hand',)


def canon(x):
    if isinstance(x, Bid):
        return ('Bid', x.level, None if x.suit is None else int(x.suit), x.is_pass, x.is_double,
                x.is_redouble, bool(x.alert), x.explanation, x.rule_reason)
    if isinstance(x, enum.IntEnum):
        return int(x)
    if isinstance(x, enum.Enum):
        return x.value
    if isinstance(x, tuple):
        return tuple(canon(y) for y in x)
    if isinstance(x, (list, set, frozenset)):
        return [canon(y) for y in (sorted(x) if isinstance(x, (set, frozenset)) else x)]
    if isinstance(x, float):
        return float(x).hex()
    return x


def canon_rs(x):
    if isinstance(x, tuple):
        if x and x[0] == 'Bid':
            return x
        return tuple(canon_rs(y) for y in x)
    if isinstance(x, list):
        return [canon_rs(y) for y in x]
    if isinstance(x, float):
        return x.hex()
    return x


def records(paths, per_file=0):
    for p in paths:
        seen = [0]
        if p.endswith('.zst'):
            data = subprocess.run(['zstd', '-dc', p], capture_output=True, check=True).stdout.decode('utf-8')
            lines = io.StringIO(data)
        else:
            lines = open(p, encoding='utf-8')
        for line in lines:
            rec = json.loads(line)
            yield rec
            seen[0] += sum(1 for c in rec['calls'] if c[0] != 'ERR')
            if per_file and seen[0] >= per_file:
                break


def resolve(name):
    mod, fn = name.rsplit('.', 1)
    f = getattr(importlib.import_module('backend.' + mod), fn)
    order = []
    for p in inspect.signature(f).parameters.values():
        if p.name in ARG_STATE:
            order.append('state')
        elif p.name in ARG_E:
            order.append('e')
        elif p.name in ARG_SYS:
            order.append('system')
        elif p.name in ARG_HAND:
            order.append('hand')
        elif p.default is inspect.Parameter.empty:
            return f, None
        else:
            break
    return f, order


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0, help='stop after N decision points')
    ap.add_argument('--per-file', type=int, default=0, help='at most N decision points from each corpus file')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('names', nargs='*')
    a = ap.parse_args()
    names = a.names or list(biq_rs.bidder_names())
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_1.jsonl.zst')))
    fns = {}
    for n in names:
        f, order = resolve(n)
        if order is None:
            print(f'SKIP {n}: has parameters other than state/e/system/hand')
            continue
        fns[n] = (f, order)
    stats = {n: [0, 0, 0] for n in fns}
    shown, points = 0, 0
    sys_cache = {}
    for rec in records(paths, a.per_file):
        system_name = rec['system']
        system = sys_cache.setdefault(system_name, get_system(system_name))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction, auction_in = [], []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            ctx = {'state': parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul),
                   'e': evaluate_hand(hand), 'system': system, 'hand': hand}
            codes = [c.code52() for c in hand.cards]
            for n, (f, order) in fns.items():
                try:
                    py = ('ok', canon(f(*[ctx[o] for o in order])))
                except Exception as ex:
                    py = ('exc', type(ex).__name__)
                    stats[n][2] += 1
                rs = biq_rs.bidder_call(n, codes, int(seat), int(dealer), vul.value, auction_in, system_name, SYSTEMS_DIR)
                rs = (rs[0], canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
                stats[n][0] += 1
                same = py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])
                if not same:
                    stats[n][1] += 1
                    if shown < a.show:
                        shown += 1
                        print(f'FAIL {n} {system_name} seed {rec["seed"]} #{rec["i"]} call {k} '
                              f'auction {[b.to_str() for b in auction]} hand {hands[int(seat)]}:\n'
                              f'  python {py!r}\n  rust   {rs!r}')
            b = Bid.from_str(call)
            b.alert, b.explanation, b.rule_reason = alert, expl, reason
            auction.append(b)
            auction_in.append((b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double,
                               b.is_redouble, bool(alert), expl, reason))
            points += 1
        if a.limit and points >= a.limit:
            break
    bad = 0
    for n, (c, m, e) in stats.items():
        bad += m
        print(f'{"OK  " if m == 0 else "DIFF"} {n}: {c} checks, {m} mismatches, {e} python exceptions')
    print(f'decision points {points}, functions {len(fns)}, mismatches {bad}')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
