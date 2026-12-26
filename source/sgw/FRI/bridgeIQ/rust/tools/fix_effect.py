#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import sys

os.environ['BIQ_BID_SIM'] = '0'
os.environ['BIQ_RS_FIXES'] = '1'
os.environ['BIQ_REASON_TEXT'] = '0'
if '--off' in sys.argv:
    os.environ['BIQ_RS_FIXES_OFF'] = sys.argv[sys.argv.index('--off') + 1]

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import argparse
import math
import random

import diff_auctions as A
os.environ['BIQ_RS_FIXES'] = '1'
from diff_bid_fn import SYSTEMS_DIR, biq_rs
from backend.native_bidder import NativeBiddingEngine
from backend.models import BoardState, Contract, Seat, Hand, Vulnerability
from backend.scoring import calculate_contract_score, diff_to_imps

STRAIN = {0: 'S', 1: 'H', 2: 'D', 3: 'C', 4: 'NT'}


def bid_python(engine, hands, dealer, vul):
    board = BoardState(dealer=dealer, vulnerability=vul, hands=hands, auction=[])
    for k in range(A.MAX_CALLS):
        if A.finished(board.auction):
            break
        board.auction.append(engine.get_bid(board, Seat((int(dealer) + k) % 4)).action)
    return board.auction


def bid_rust(system_name, hands, dealer, vul):
    from backend.models import Bid
    auction = []
    for k in range(A.MAX_CALLS):
        if A.finished(auction):
            break
        seat = Seat((int(dealer) + k) % 4)
        t, _who = biq_rs.rust_get_bid([c.code52() for c in hands[seat].cards], int(seat), int(dealer), vul.value,
                                      [A.bidw(b) for b in auction], system_name, SYSTEMS_DIR, A.DATA_DIR)
        auction.append(Bid(level=t[1], suit=None if t[2] is None else __import__('backend.models', fromlist=['Suit']).Suit(t[2]),
                           is_pass=t[3], is_double=t[4], is_redouble=t[5], alert=t[6], explanation=t[7]))
    return auction


def contract_of(auction, dealer):
    last, dbl, rdbl, decl = None, False, False, None
    for i, b in enumerate(auction):
        if b.is_double:
            dbl, rdbl = True, False
        elif b.is_redouble:
            rdbl = True
        elif not b.is_pass:
            last, dbl, rdbl = (i, b), False, False
    if last is None:
        return None
    i, b = last
    side = (int(dealer) + i) % 2
    first = next(j for j, x in enumerate(auction) if not x.is_pass and x.suit == b.suit and (int(dealer) + j) % 2 == side)
    decl = Seat((int(dealer) + first) % 4)
    return Contract(level=b.level, suit=b.suit, doubled=dbl and not rdbl, redoubled=rdbl, declarer=decl)


def ns_score(contract, table, vul):
    if contract is None:
        return 0
    tricks = table['NESW'[int(contract.declarer)]][STRAIN[int(contract.suit)]]
    s = calculate_contract_score(contract, tricks, vul.is_vulnerable(contract.declarer))
    return s if contract.declarer.is_ns() else -s


def pbn(hands):
    return 'N:' + ' '.join(hands[s].to_pbn() for s in Seat)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=300)
    ap.add_argument('--fresh', type=int, default=0)
    ap.add_argument('--corpus', nargs='*', default=[])
    ap.add_argument('--off', default='')
    ap.add_argument('--seed', type=int, default=1)
    ap.add_argument('--show', type=int, default=30)
    a = ap.parse_args()
    deals = []
    for p in a.corpus:
        for rec in A.corpus_records(p, a.per_file):
            hands = {Seat(i): Hand.from_pbn(h) for i, h in enumerate(rec['pbn'][2:].split(' '))}
            deals.append((rec['system'], hands, Seat.from_char(rec['dealer']), Vulnerability(rec['vul'])))
    rng = random.Random(a.seed)
    for name in A.SYSNAMES:
        for i in range(a.fresh):
            hands = A.random_hands(rng)
            deals.append((name, hands, Seat(i % 4), list(Vulnerability)[(i // 4) % 4]))
    engines = {}
    changed, imps = 0, []
    for name, hands, dealer, vul in deals:
        eng = engines.setdefault(name, NativeBiddingEngine(system=name))
        pa = bid_python(eng, hands, dealer, vul)
        ra = bid_rust(name, hands, dealer, vul)
        if [b.to_str() for b in pa] == [b.to_str() for b in ra]:
            continue
        changed += 1
        k = next(i for i, (x, y) in enumerate(zip(pa, ra)) if x.to_str() != y.to_str())
        side_ns = Seat((int(dealer) + k) % 4).is_ns()
        table = biq_rs.dds_solve_dd_table(pbn(hands))
        cp, cr = contract_of(pa, dealer), contract_of(ra, dealer)
        d = ns_score(cr, table, vul) - ns_score(cp, table, vul)
        imp = diff_to_imps(d if side_ns else -d)
        imps.append(imp)
        if changed <= a.show:
            print(f'{name:14s} first diff call {k} ({Seat((int(dealer) + k) % 4).name}): '
                  f'{pa[k].to_str()} -> {ra[k].to_str()} ({ra[k].explanation[:70]}); '
                  f'{cp.to_str() if cp else "passed out"} -> {cr.to_str() if cr else "passed out"}: {imp:+d} IMP')
    n = len(imps)
    mean = sum(imps) / n if n else 0.0
    se = (math.sqrt(sum((x - mean) ** 2 for x in imps) / (n - 1)) / math.sqrt(n)) if n > 1 else 0.0
    print(f'deals {len(deals)}, auctions changed {changed}, IMP for the fixed side: total {sum(imps):+d}, '
          f'mean {mean:+.2f} (SE {se:.2f}), better {sum(1 for x in imps if x > 0)}, worse {sum(1 for x in imps if x < 0)}')


if __name__ == '__main__':
    main()
