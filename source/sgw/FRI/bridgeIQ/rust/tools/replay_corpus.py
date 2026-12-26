#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import io
import json
import os
import subprocess
import sys
import time

os.environ['BIQ_BID_SIM'] = '0'
os.environ['BIQ_RS_FIXES'] = '0'
os.environ.pop('BIQ_REASON_TEXT', None)
if '--control' in sys.argv:
    os.environ['BIQ_REASON_TEXT'] = '0'

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
from diff_bid_fn import SYSTEMS_DIR, biq_rs
from backend import partner_model
from backend.models import Bid, Hand, Seat, Vulnerability

DATA_DIR = str(partner_model._DATA)
CORPUS = os.path.join(os.path.dirname(HERE), 'corpus', 'bid')


def wire(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--files', default=os.path.join(CORPUS, '*.jsonl.zst'))
    ap.add_argument('--shard', default='0/1')
    ap.add_argument('--per-file', type=int, default=0, help='at most N records per file (0 = all)')
    ap.add_argument('--show', type=int, default=6)
    ap.add_argument('--control', action='store_true', help='negative control: student text off (must report mismatches)')
    a = ap.parse_args()
    si, sn = (int(x) for x in a.shard.split('/'))
    files = sorted(glob.glob(os.path.expanduser(a.files)))[si::sn]
    tot = {'files': 0, 'auctions': 0, 'calls': 0, 'mismatch': 0, 'skipped': 0, 'err_rec': 0}
    per_sys = {}
    shown = 0
    t0 = time.time()
    for path in files:
        data = subprocess.run(['zstd', '-dc', path], capture_output=True, check=True).stdout.decode('utf-8')
        tot['files'] += 1
        for n, line in enumerate(io.StringIO(data)):
            if a.per_file and n >= a.per_file:
                break
            rec = json.loads(line)
            if rec.get('env', {}) != {'BIQ_BID_SIM': '0'}:
                tot['skipped'] += 1
                continue
            system = rec['system']
            ps = per_sys.setdefault(system, [0, 0, 0])
            hands = rec['pbn'][2:].split(' ')
            assert rec['pbn'][:2] == 'N:', rec['pbn'][:2]
            dealer = Seat.from_char(rec['dealer'])
            vul = Vulnerability(rec['vul'])
            auction_in = []
            for k, (call, alert, expl, reason) in enumerate(rec['calls']):
                if call == 'ERR':
                    tot['err_rec'] += 1
                    break
                seat = Seat((int(dealer) + k) % 4)
                codes = [c.code52() for c in Hand.from_pbn(hands[int(seat)]).cards]
                rs_t, rs_who = biq_rs.rust_get_bid(codes, int(seat), int(dealer), vul.value, auction_in, system,
                                                   SYSTEMS_DIR, DATA_DIR)
                b = Bid.from_str(call)
                b.alert, b.explanation, b.rule_reason = alert, expl, reason
                want = ('Bid',) + wire(b)
                tot['calls'] += 1
                ps[1] += 1
                if tuple(rs_t) != want:
                    tot['mismatch'] += 1
                    ps[2] += 1
                    if shown < a.show:
                        shown += 1
                        print(f'FAIL {system} seed {rec["seed"]} #{rec["i"]} call {k}: auction '
                              f'{[c[0] for c in rec["calls"][:k]]} hand {hands[int(seat)]}\n'
                              f'  python {want!r}\n  rust   {tuple(rs_t)!r} {rs_who}', flush=True)
                    break
                auction_in.append(wire(b))
            tot['auctions'] += 1
            ps[0] += 1
        print(f'{os.path.basename(path)}: running total {tot["auctions"]} auctions, {tot["calls"]} calls, '
              f'{tot["mismatch"]} mismatches, {time.time() - t0:.0f} s', flush=True)
    for s, (au, ca, mm) in sorted(per_sys.items()):
        print(f'  {s:15s} auctions {au:7d} calls {ca:8d} mismatches {mm}')
    print(f'TOTAL files {tot["files"]} auctions {tot["auctions"]} calls {tot["calls"]} mismatches {tot["mismatch"]} '
          f'skipped {tot["skipped"]} error-records {tot["err_rec"]} in {time.time() - t0:.0f} s')
    sys.exit(1 if tot['mismatch'] else 0)


if __name__ == '__main__':
    main()
