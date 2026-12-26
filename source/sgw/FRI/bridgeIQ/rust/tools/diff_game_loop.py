#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..'))
APP = os.path.abspath(os.path.join(ROOT, '..', 'bridgeIQ'))


def main():
    out = sys.argv[1]
    jobs = int(sys.argv[sys.argv.index('--jobs') + 1]) if '--jobs' in sys.argv else 2
    deals = os.path.join(out, 'deals.jsonl')
    tmp = tempfile.mkdtemp(prefix='diff_game_loop_')
    empty = os.path.join(tmp, 'empty')
    os.makedirs(empty)
    env = dict(os.environ, BIQ_RS_FIXES='0', BIQ_BID_SIM='1', BIQ_BID_SIM_BUDGET='1e9', BIQ_LEAD_SIM_BUDGET='1e9',
               BIQ_AMU_BUDGET='1e9', BIQ_LEARNED_INFER_DIR=empty, BIQ_PLAY_INFER_DIR=empty)
    for v in ('BIQ_LEARNED_INFER', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'MC_DEBUG_LOG', 'PLANNER_TRACE', 'BIQ_LEARNED_INFER_SEATS'):
        env.pop(v, None)
    exe = os.path.join(ROOT, 'target', 'release', 'examples', 'game_loop_deals')
    sysd = os.path.join(APP, 'backend', 'data', 'systems')
    datad = os.path.join(APP, 'backend', 'data')
    t0 = time.time()
    procs = []
    for j in range(jobs):
        res = os.path.join(out, f'res_rs_{j}.jsonl')
        log = open(os.path.join(out, f'log_rs_{j}.txt'), 'w')
        procs.append(subprocess.Popen([exe, deals, res, sysd, datad, f'{j}/{jobs}'], env=env, stdout=log, stderr=subprocess.STDOUT))
    codes = [p.wait() for p in procs]
    print(f'Rust loop: {jobs} processes done in {time.time() - t0:.0f} s, exit codes {codes}')

    def load(pat):
        r = {}
        for f in glob.glob(os.path.join(out, pat)):
            for line in open(f):
                x = json.loads(line)
                r[x['id']] = x
        return r
    py, rs = load('res_0_*.jsonl'), load('res_rs_*.jsonl')
    dl = [json.loads(l) for l in open(deals)]
    ndiff = ncalls = ncards = n = 0
    for d in dl:
        i = d['id']
        if i not in py or i not in rs:
            print(f'MISSING deal {i} ({d["src"]}): python {i in py}, rust {i in rs}')
            ndiff += 1
            continue
        p, r = py[i], rs[i]
        n += 1
        ncalls += len(p['calls'])
        ncards += sum(len(t['cards']) for t in p['tricks'])
        why = []
        if p.get('error') or r.get('error'):
            why.append(f'error python {p.get("error")!r} rust {r.get("error")!r}')
        else:
            for k, (x, y) in enumerate(zip(p['calls'], r['calls'])):
                if x != y:
                    why.append(f'call {k}: python {x} rust {y}')
                    break
            else:
                if len(p['calls']) != len(r['calls']):
                    why.append(f'{len(p["calls"])} calls v {len(r["calls"])}')
            if p['contract'] != r['contract']:
                why.append(f'contract {p["contract"]} v {r["contract"]}')
            for k, (x, y) in enumerate(zip(p['tricks'], r['tricks'])):
                if x != y:
                    why.append(f'trick {k}: python {x} rust {y}')
                    break
            else:
                if len(p['tricks']) != len(r['tricks']):
                    why.append(f'{len(p["tricks"])} tricks v {len(r["tricks"])}')
            if (p['ns_score'], p['declarer_tricks']) != (r['ns_score'], r['declarer_tricks']):
                why.append(f'score {p["ns_score"]}/{p["declarer_tricks"]} v {r["ns_score"]}/{r["declarer_tricks"]}')
        if why:
            ndiff += 1
            print(f'DIFF deal {i} ({d["src"]}): ' + '; '.join(why))
    print(f'deals {n}, calls {ncalls}, cards {ncards}, differences {ndiff}')
    return 1 if ndiff else 0


if __name__ == '__main__':
    sys.exit(main())
