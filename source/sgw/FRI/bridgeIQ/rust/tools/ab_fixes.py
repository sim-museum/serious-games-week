#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import json
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.abspath(os.path.join(HERE, '..', '..', 'bridgeIQ'))
sys.path.insert(0, HERE)

TARGETS = ['MC_REMAINING_RANGES', 'DD_TINY_EXACT', 'DD_SIZE_GUARD']
ARMS = {
    'base': ([], ''),
    'mc': (['MC_REMAINING_RANGES'], ''), 'mc_decl': (['MC_REMAINING_RANGES'], 'decl'), 'mc_def': (['MC_REMAINING_RANGES'], 'def'),
    'tiny': (['DD_TINY_EXACT'], ''), 'tiny_decl': (['DD_TINY_EXACT'], 'decl'), 'tiny_def': (['DD_TINY_EXACT'], 'def'),
    'guard': (['DD_SIZE_GUARD'], ''),
}


def arm_env(name):
    on, side = ARMS[name]
    env = dict(os.environ)
    env['BIQ_RS_FIXES'] = '1'
    env['BIQ_RS_FIXES_OFF'] = ','.join(t for t in TARGETS if t not in on)
    env['BIQ_RS_FIXES_SIDE'] = side
    return env

def run_arm(a, name, deals_path, outdir):
    res_files = []
    procs = []
    t0 = time.time()
    for j in range(a.jobs):
        out = os.path.join(outdir, f'res_{name}_{j}.jsonl')
        res_files.append(out)
        log = open(os.path.join(outdir, f'log_{name}_{j}.txt'), 'w')
        cmd = [sys.executable, os.path.abspath(__file__), '--child', name, '--deals', deals_path, '--shard', f'{j}/{a.jobs}', '--res', out]
        procs.append(subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=arm_env(name)))
    codes = [p.wait() for p in procs]
    res = {}
    for f in res_files:
        if os.path.exists(f):
            for line in open(f):
                r = json.loads(line)
                res[r['id']] = r
    print(f'arm {name}: {len(res)} deals in {time.time() - t0:.0f} s, exit codes {sorted(set(codes))}', flush=True)
    return res


def parse_contract(c):
    m = re.match(r'(\d)(NT|[SHDC])', c or '')
    return None if not m else (int(m.group(1)), {'S': 0, 'H': 1, 'D': 2, 'C': 3, 'NT': 4}[m.group(2)])


def dd_tricks(deal, contract):
    from backend import biq_rs
    codes = deal.get('codes')
    if codes is None:
        from backend.models import BoardState
        b = BoardState.from_pbn_deal(deal['pbn'], deal['board'])
        codes = [[c.code52() for c in b.hands[s].cards] for s in sorted(b.hands, key=int)]
    ranks = 'AKQJT98765432'
    pbn = 'N:' + ' '.join('.'.join(''.join(ranks[c % 13] for c in sorted(x for x in h if x // 13 == su)) or '-' for su in range(4)) for h in codes)
    t = biq_rs.dds_solve_dd_table(pbn)
    lvl, st = parse_contract(contract)
    decl = contract.split(' by ')[1]
    return t[decl[0]][['S', 'H', 'D', 'C', 'NT'][st]]


def parent(a):
    sys.path.insert(0, APP)
    os.environ.pop('BIQ_RUST', None)
    outdir = os.path.expanduser(a.out)
    os.makedirs(outdir, exist_ok=True)
    import diff_deals as DD
    deals = DD.make_deals(argparse.Namespace(seed=a.seed, corpus_per_system=a.corpus_per_system, fresh_per_system=a.fresh_per_system))
    deals_path = os.path.join(outdir, 'deals.jsonl')
    with open(deals_path, 'w') as f:
        for d in deals:
            f.write(json.dumps(d) + '\n')
    print(f'{len(deals)} deals, arms {a.arms}, out {outdir}', flush=True)
    names = a.arms.split(',')
    if 'base' not in names:
        names.insert(0, 'base')
    runs = {n: run_arm(a, n, deals_path, outdir) for n in names}
    from backend.scoring import diff_to_imps
    byid = {d['id']: d for d in deals}

    def deficit(arm):
        tot = n = 0
        for i, r in runs[arm].items():
            if r.get('error') or not r.get('contract'):
                continue
            tot += r['declarer_tricks'] - dd_tricks(byid[i], r['contract'])
            n += 1
        return tot, n
    tb, nb = deficit('base')
    print(f'\nbase: {nb} played deals, declarer tricks minus double-dummy tricks: total {tb:+d}, mean {tb / max(nb, 1):+.3f}')
    summary = {}
    for arm in names[1:]:
        base, r = runs['base'], runs[arm]
        differ = same_c = 0
        imps_decl = imps_ns = 0
        n_imp = 0
        errs = 0
        for i, rb in base.items():
            ra = r.get(i)
            if ra is None:
                continue
            if ra.get('error') or rb.get('error'):
                errs += 1
                continue
            if ra['calls'] != rb['calls'] or ra['tricks'] != rb['tricks']:
                differ += 1
            if ra['contract'] == rb['contract'] and ra['contract']:
                same_c += 1
                d_ns = ra['ns_score'] - rb['ns_score']
                imp_ns = diff_to_imps(d_ns) if d_ns >= 0 else -diff_to_imps(-d_ns)
                imps_ns += imp_ns
                decl_ns = ra['contract'].split(' by ')[1] in ('NORTH', 'SOUTH')
                imps_decl += imp_ns if decl_ns else -imp_ns
                n_imp += 1
        ta, na = deficit(arm)
        summary[arm] = dict(differ=differ, same_contract=same_c, deficit_total=ta, deficit_n=na, imps_decl=imps_decl, imps_ns=imps_ns, errors=errs)
        print(f'{arm}: deals differing {differ}/{len(base)}; same contract {same_c}; deficit total {ta:+d} over {na} (mean {ta / max(na, 1):+.3f}, '
              f'v base {(ta - tb):+d}); IMPs fix-minus-base: declarer side {imps_decl:+d} ({imps_decl / max(n_imp, 1):+.3f}/board), NS {imps_ns:+d}; errors {errs}')
    json.dump(summary, open(os.path.join(outdir, 'summary.json'), 'w'), indent=1)
    return 0

def child(a):
    os.environ['BIQ_RUST'] = '1'
    os.environ['BIQ_BID_SIM'] = '0' if os.environ.get('BIQ_AB_BIDSIM', '1') == '0' else '1'
    os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
    os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
    os.environ['BIQ_AMU_BUDGET'] = '1e9'
    os.environ['QT_QPA_PLATFORM'] = 'offscreen'
    tmp = tempfile.mkdtemp(prefix='ab_fixes_', dir=os.path.expanduser('~/sgw/out'))
    empty = os.path.join(tmp, 'empty')
    os.makedirs(empty)
    os.environ['BIQ_LEARNED_INFER_DIR'] = empty
    os.environ['BIQ_PLAY_INFER_DIR'] = empty
    for v in ('BIQ_LEARNED_INFER', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'MC_DEBUG_LOG', 'PLANNER_TRACE', 'BIQ_LEARNED_INFER_SEATS'):
        os.environ.pop(v, None)
    sys.path.insert(0, APP)
    from pathlib import Path
    import backend
    from backend import config as CFG, biq_rs, nopeek
    from backend.engine import BridgeEngine
    from backend.match_controller import ClosedRoomWorker
    from backend.models import BoardState, Hand, Seat, Vulnerability, Card
    shutil.copytree(os.path.join(APP, 'CONFIG'), os.path.join(tmp, 'CONFIG'))
    CFG._config_manager = CFG.ConfigManager(config_dir=Path(tmp) / 'CONFIG')
    prefs = CFG.get_config_manager().config.preferences
    prefs.bidding_engine = 'native'
    prefs.use_nopeek_play = os.environ.get('BIQ_AB_NOPEEK', '1') != '0'
    assert backend.rust_backend._installed, 'BIQ_RUST=1 but the Rust backend is not installed'
    engine = BridgeEngine()
    assert engine.initialize()

    def side_of(board, seat):
        c = board.contract
        if c is None:
            return 0
        return 1 if int(seat) % 2 == int(c.declarer) % 2 else 2

    orig_decide = nopeek.decide

    def decide(board, current_player, *args, **kw):
        biq_rs.fixes_set_actor(side_of(board, current_player))
        return orig_decide(board, current_player, *args, **kw)
    nopeek.decide = decide
    o_lead, o_mc = engine.get_opening_lead, engine.get_mc_card_play

    def lead(board, *args, **kw):
        biq_rs.fixes_set_actor(2)
        return o_lead(board, *args, **kw)

    def mc(board, seat, *args, **kw):
        biq_rs.fixes_set_actor(side_of(board, seat))
        return o_mc(board, seat, *args, **kw)
    engine.get_opening_lead, engine.get_mc_card_play = lead, mc

    shard, nshard = (int(x) for x in a.shard.split('/'))
    deals = [json.loads(l) for l in open(a.deals)]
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
            print(f'deal {d["id"]}: {rec["secs"]:.1f} s' + (f' ERROR {rec["error"]}' if 'error' in rec else ''), flush=True)
    tiny = biq_rs.dds_tiny_stats()
    print(f'tiny endings solved {tiny[0]}, libdds wrong in {tiny[1]}', flush=True)
    shutil.rmtree(tmp, ignore_errors=True)
    sys.stdout.flush()
    os._exit(0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--out', default='~/sgw/out/s20_ab')
    ap.add_argument('--corpus-per-system', type=int, default=17)
    ap.add_argument('--fresh-per-system', type=int, default=17)
    ap.add_argument('--jobs', type=int, default=2)
    ap.add_argument('--seed', type=int, default=20)
    ap.add_argument('--arms', default='base,mc,tiny,guard')
    ap.add_argument('--child')
    ap.add_argument('--deals')
    ap.add_argument('--shard')
    ap.add_argument('--res')
    a = ap.parse_args()
    if a.child:
        child(a)
    else:
        sys.exit(parent(a))


if __name__ == '__main__':
    main()
