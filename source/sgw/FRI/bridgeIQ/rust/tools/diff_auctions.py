#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import io
import json
import os
import random
import subprocess
import sys
import time

if '--sim' in sys.argv:
    os.environ['BIQ_BID_SIM'] = '1'
    os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
else:
    os.environ['BIQ_BID_SIM'] = '0'
os.environ['BIQ_RS_FIXES'] = '0'
if '--teach' in sys.argv:
    os.environ.pop('BIQ_REASON_TEXT', None)
else:
    os.environ['BIQ_REASON_TEXT'] = '0'

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs, canon
from backend import native_bidder as nb, partner_model
from backend.bidding_systems import get_system
from backend.models import Bid, BoardState, Hand, Seat, Vulnerability, Card, Suit, Rank

DATA_DIR = str(partner_model._DATA)
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']
MAX_CALLS = 80


def bidw(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def finished(auction):
    if len(auction) == 4 and all(b.is_pass for b in auction):
        return True
    k = next((i for i, b in enumerate(auction) if not b.is_pass), None)
    return k is not None and len(auction) >= k + 4 and all(b.is_pass for b in auction[-3:])


def one_auction(system_name, engine, hands, dealer, vul, stats, show, label):
    board = BoardState(dealer=dealer, vulnerability=vul, hands=hands, auction=[])
    sysobj = engine.system
    for k in range(MAX_CALLS):
        if finished(board.auction):
            break
        seat = Seat((int(dealer) + k) % 4)
        t0 = time.time()
        py = engine.get_bid(board, seat)
        stats['t_py'] += time.time() - t0
        who_py = py.who
        pyc = canon(py.action)
        codes = [c.code52() for c in hands[seat].cards]
        t0 = time.time()
        rs_t, rs_who = biq_rs.rust_get_bid(codes, int(seat), int(dealer), vul.value,
                                                  [bidw(b) for b in board.auction], system_name,
                                                  SYSTEMS_DIR, DATA_DIR)
        stats['t_rs'] += time.time() - t0
        stats['calls'] += 1
        err_py, err_rs = who_py.startswith('NativeError'), rs_who.startswith('NativeError')
        if err_py:
            stats['errors'] += 1
        same = (err_py and err_rs) if (err_py or err_rs) else (tuple(rs_t) == tuple(pyc) and who_py == rs_who)
        if not same:
            stats['mismatch'] += 1
            if stats['shown'] < show:
                stats['shown'] += 1
                print(f'FAIL {system_name} {label} call {k} seat {seat.name} auction '
                      f'{[b.to_str() for b in board.auction]} hand {hands[seat].to_pbn() if hasattr(hands[seat], "to_pbn") else ""}:\n'
                      f'  python {pyc!r} {who_py}\n  rust   {tuple(rs_t)!r} {rs_who}')
            break
        board.auction.append(py.action)
    stats['auctions'] += 1


def corpus_records(path, limit):
    data = subprocess.run(['zstd', '-dc', path], capture_output=True, check=True).stdout.decode('utf-8')
    n = 0
    for line in io.StringIO(data):
        yield json.loads(line)
        n += 1
        if limit and n >= limit:
            break


def random_hands(rng):
    deck = [Card(su, r) for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) for r in Rank]
    rng.shuffle(deck)
    return {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=500, help='at most N auctions from each corpus file')
    ap.add_argument('--fresh', type=int, default=0, help='fresh random deals per system')
    ap.add_argument('--sim', action='store_true', help='bidding simulation ON (BIQ_BID_SIM=1, BIQ_BID_SIM_BUDGET=1e9)')
    ap.add_argument('--teach', action='store_true', help='leave BIQ_REASON_TEXT unset (teach on)')
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--seed', type=int, default=17)
    ap.add_argument('--systems', default=','.join(SYSNAMES))
    ap.add_argument('--show', type=int, default=6)
    a = ap.parse_args()
    stats = {'auctions': 0, 'calls': 0, 'mismatch': 0, 'errors': 0, 'shown': 0, 't_py': 0.0, 't_rs': 0.0}
    engines = {}

    def eng(name):
        if name not in engines:
            engines[name] = nb.NativeBiddingEngine(name)
        return engines[name]

    for p in (a.corpus or []):
        for rec in corpus_records(p, a.per_file):
            hs = rec['pbn'][2:].split(' ')
            hands = {Seat(i): Hand.from_pbn(hs[i]) for i in range(4)}
            one_auction(rec['system'], eng(rec['system']), hands, Seat.from_char(rec['dealer']),
                        Vulnerability(rec['vul']), stats, a.show, f'seed {rec["seed"]} #{rec["i"]}')
    if a.fresh:
        for sname in a.systems.split(','):
            rng = random.Random(f'{a.seed}-{sname}')
            for i in range(a.fresh):
                hands = random_hands(rng)
                one_auction(sname, eng(sname), hands, Seat(rng.randrange(4)), rng.choice(list(Vulnerability)),
                            stats, a.show, f'fresh #{i}')
    print(f'sim={"on" if a.sim else "off"} teach={"on" if a.teach else "off"}: auctions {stats["auctions"]}, calls {stats["calls"]}, '
          f'mismatches {stats["mismatch"]}, python NativeErrors {stats["errors"]}')
    print(f'time: python {stats["t_py"]:.1f} s, rust {stats["t_rs"]:.1f} s over {stats["calls"]} calls')
    sys.stdout.flush()
    os._exit(1 if stats['mismatch'] else 0)


if __name__ == '__main__':
    main()
