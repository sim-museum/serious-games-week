#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import json
import os
import random
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.abspath(os.path.join(HERE, '..', '..', 'bridgeIQ'))
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']


def corpus_dir():
    cand = [os.path.join(HERE, '..', 'corpus', 'bid')]
    marker = os.sep + '.agent-notes' + os.sep + 'worktrees' + os.sep
    if marker in HERE:
        cand.append(os.path.join(HERE.split(marker)[0], 'rust', 'corpus', 'bid'))
    return next((c for c in cand if os.path.isdir(c)), cand[0])

def make_deals(a):
    sys.path.insert(0, HERE)
    import play_wire as PW
    rng = random.Random(a.seed)
    deals = []
    for si, s in enumerate(SYSNAMES):
        path = os.path.join(corpus_dir(), f'{s}_19.jsonl.zst')
        for rec in PW.records(path, a.corpus_per_system):
            deals.append({'pbn': rec['pbn'], 'board': rec['board'], 'dealer': rec['dealer'], 'vul': rec['vul'],
                          'system': s, 'src': f'corpus {s} #{rec["i"]}'})
        for i in range(a.fresh_per_system):
            deck = list(range(52))
            rng.shuffle(deck)
            hands = [sorted(deck[13 * k:13 * k + 13]) for k in range(4)]
            deals.append({'codes': hands, 'board': 1000 + si * 100 + i, 'dealer': rng.choice('NESW'),
                          'vul': rng.choice(['None', 'N-S', 'E-W', 'Both']), 'system': s, 'src': f'fresh {s} #{i}'})
    for k, d in enumerate(deals):
        d['id'] = k
        d['seed'] = a.seed * 100003 + k
        d['ew_system'] = SYSNAMES[(SYSNAMES.index(d['system']) + 1 + k % 5) % 6] if k % 4 == 3 else ''
    return deals


def run_children(a, deals_path, mode, outdir):
    procs = []
    t0 = time.time()
    for j in range(a.jobs):
        out = os.path.join(outdir, f'res_{mode}_{j}.jsonl')
        log = open(os.path.join(outdir, f'log_{mode}_{j}.txt'), 'w')
        cmd = [sys.executable, os.path.abspath(__file__), '--child', str(mode), '--deals', deals_path, '--shard', f'{j}/{a.jobs}', '--res', out]
        if a.amu_worlds:
            cmd += ['--amu-worlds', str(a.amu_worlds)]
        procs.append((subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT), out))
    for p, _ in procs:
        p.wait()
    bad = [p.returncode for p, _ in procs if p.returncode != 0]
    print(f'BIQ_RUST={mode}: {a.jobs} processes done in {time.time() - t0:.0f} s, exit codes {sorted(set(p.returncode for p, _ in procs))}')
    res = {}
    for _, out in procs:
        if os.path.exists(out):
            for line in open(out):
                r = json.loads(line)
                res[r['id']] = r
    return res, bad


def parent(a):
    os.environ.pop('BIQ_RUST', None)
    outdir = a.out or os.path.expanduser('~/sgw/out/s18_diff_deals')
    os.makedirs(outdir, exist_ok=True)
    deals = make_deals(a)
    deals_path = os.path.join(outdir, 'deals.jsonl')
    with open(deals_path, 'w') as f:
        for d in deals:
            f.write(json.dumps(d) + '\n')
    print(f'{len(deals)} deals, {a.jobs} processes per run, out {outdir}')
    runs = {}
    for mode in ((0, 1) if a.only is None else (a.only,)):
        runs[mode], bad = run_children(a, deals_path, mode, outdir)
        if bad:
            print(f'  child failures: {bad} (see {outdir}/log_{mode}_*.txt)')
    if len(runs) < 2:
        return 0
    py, rs = runs[0], runs[1]
    ndiff = ncalls = ncards = 0
    t_py = t_rs = 0.0
    n = 0
    for d in deals:
        i = d['id']
        if i not in py or i not in rs:
            print(f'MISSING deal {i} ({d["src"]}): python {i in py}, rust {i in rs}')
            ndiff += 1
            continue
        p, r = py[i], rs[i]
        n += 1
        ncalls += len(p['calls'])
        ncards += sum(len(t['cards']) for t in p['tricks'])
        t_py += p['secs']
        t_rs += r['secs']
        why = []
        if p.get('error') or r.get('error'):
            if p.get('error') != r.get('error'):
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
            print(f'DIFF deal {i} ({d["src"]}, dealer {d["dealer"]}, vul {d["vul"]}, ew {d["ew_system"] or "same"}): ' + '; '.join(why))
    print(f'deals {n}, calls {ncalls}, cards {ncards}, differences {ndiff}')
    if n:
        print(f'time per deal: python {t_py / n:.1f} s, rust {t_rs / n:.1f} s (mean over {n} deals, {a.jobs} processes in parallel); '
              f'python/rust {t_py / max(t_rs, 1e-9):.1f}x')
    return 1 if ndiff else 0

def child(a):
    mode = a.child
    os.environ['BIQ_RUST'] = str(mode)
    os.environ['BIQ_RS_FIXES'] = '0'
    os.environ['BIQ_BID_SIM'] = '1'
    os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
    os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
    os.environ['BIQ_AMU_BUDGET'] = '1e9'
    os.environ['QT_QPA_PLATFORM'] = 'offscreen'
    if a.amu_worlds:
        os.environ['BIQ_AMU_WORLDS'] = str(a.amu_worlds)
    tmp = tempfile.mkdtemp(prefix='diff_deals_')
    empty = os.path.join(tmp, 'empty')
    os.makedirs(empty)
    os.environ['BIQ_LEARNED_INFER_DIR'] = empty
    os.environ['BIQ_PLAY_INFER_DIR'] = empty
    for v in ('BIQ_LEARNED_INFER', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'MC_DEBUG_LOG', 'PLANNER_TRACE', 'BIQ_LEARNED_INFER_SEATS'):
        os.environ.pop(v, None)
    sys.path.insert(0, APP)
    from pathlib import Path
    import backend
    from backend import config as CFG
    from backend.engine import BridgeEngine
    from backend.match_controller import ClosedRoomWorker
    from backend.models import BoardState, Hand, Seat, Vulnerability, Card
    shutil.copytree(os.path.join(APP, 'CONFIG'), os.path.join(tmp, 'CONFIG'))
    CFG._config_manager = CFG.ConfigManager(config_dir=Path(tmp) / 'CONFIG')
    prefs = CFG.get_config_manager().config.preferences
    prefs.bidding_engine = 'native'
    prefs.use_nopeek_play = True
    if mode == 1:
        assert backend.rust_backend._installed, 'BIQ_RUST=1 but the Rust backend is not installed'
    else:
        assert not hasattr(backend, '_rust_backend')
    engine = BridgeEngine()
    assert engine.initialize()
    shard, nshard = (int(x) for x in a.shard.split('/'))
    deals = [json.loads(l) for l in open(a.deals)]
    done = 0
    with open(a.res, 'w') as out:
        for d in deals:
            if d['id'] % nshard != shard:
                continue
            if 'codes' in d:
                hands = {Seat(i): Hand(cards=[Card.from_code52(c) for c in d['codes'][i]]) for i in range(4)}
                board = BoardState(board_number=d['board'], hands=hands)
            else:
                board = BoardState.from_pbn_deal(d['pbn'], d['board'])
            board.dealer = Seat.from_char(d['dealer'])
            board.vulnerability = Vulnerability(d['vul'])
            prefs.native_bidding_system = d['system']
            prefs.ns_bidding_system = d['system'] if d['ew_system'] else ''
            prefs.ew_bidding_system = d['ew_system']
            random.seed(d['seed'])
            rec = {'id': d['id']}
            t0 = time.time()
            try:
                res = ClosedRoomWorker(engine, board, d['system'], d['ew_system'] or d['system'])._play_board()
                rec['calls'] = [[b.to_str(), bool(b.alert), b.explanation, b.rule_reason] for b in res.auction]
                rec['contract'] = None if res.contract is None else res.contract.to_str() + ' by ' + res.contract.declarer.name
                rec['tricks'] = [{'leader': int(t.leader), 'cards': [c.code52() for c in t.cards],
                                  'winner': None if t.winner is None else int(t.winner)} for t in res.tricks]
                rec['ns_score'] = res.ns_score
                rec['declarer_tricks'] = res.declarer_tricks
            except Exception as e:
                rec['error'] = f'{type(e).__name__}: {e}'
                rec.setdefault('calls', [])
                rec.setdefault('tricks', [])
            rec['secs'] = time.time() - t0
            out.write(json.dumps(rec) + '\n')
            out.flush()
            done += 1
            print(f'deal {d["id"]} ({d["src"]}): {len(rec["calls"])} calls, {sum(len(t["cards"]) for t in rec["tricks"])} cards, {rec["secs"]:.1f} s'
                  + (f' ERROR {rec["error"]}' if 'error' in rec else ''), flush=True)
    shutil.rmtree(tmp, ignore_errors=True)
    sys.stdout.flush()
    os._exit(0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--corpus-per-system', type=int, default=12)
    ap.add_argument('--fresh-per-system', type=int, default=10)
    ap.add_argument('--jobs', type=int, default=6)
    ap.add_argument('--seed', type=int, default=18)
    ap.add_argument('--out')
    ap.add_argument('--only', type=int, choices=[0, 1])
    ap.add_argument('--amu-worlds', type=int, default=0, help='BIQ_AMU_WORLDS on both sides (default: the app default)')
    ap.add_argument('--child', type=int)
    ap.add_argument('--deals')
    ap.add_argument('--shard')
    ap.add_argument('--res')
    a = ap.parse_args()
    if a.child is not None:
        child(a)
    else:
        sys.exit(parent(a))


if __name__ == '__main__':
    main()
