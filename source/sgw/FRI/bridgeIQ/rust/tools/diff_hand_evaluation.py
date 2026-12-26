#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import multiprocessing
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..'))
APP = os.path.abspath(os.path.join(ROOT, '..', 'bridgeIQ'))
sys.path.insert(0, APP)

ENV = dict(BIQ_RS_FIXES='0', BIQ_BID_SIM='1', BIQ_BID_SIM_BUDGET='1e9', BIQ_LEAD_SIM_BUDGET='1e9', BIQ_AMU_BUDGET='1e9')
for k, v in ENV.items():
    os.environ[k] = v
for v in ('BIQ_LEARNED_INFER', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'MC_DEBUG_LOG', 'PLANNER_TRACE', 'BIQ_LEARNED_INFER_SEATS'):
    os.environ.pop(v, None)

CAP = int(os.environ.get('BIQ_EVAL_STEP_CAP', '4000'))
os.environ['BIQ_EVAL_STEP_CAP'] = str(CAP)
SYSTEMS = [('SAYC', 'SAYC'), ('Precision90M', 'Precision90M'), ('SAYC', 'Precision90M'), ('Precision90M', 'SAYC')]


def positions(recs, n):
    out = []
    for ri, r in enumerate(recs):
        if not r['contract']:
            continue
        orig = r['hands']
        tricks = r['tricks']
        auc = r['auction']
        base = dict(board=r['board'], dealer=r['dealer'], vul=r['vul'], n=n)
        steps = [0, 1, 3, 4, 7, 8, 12, 13, 20, 26, 33, 40, 48]
        for k in range(0, len(auc) + 1, 3):
            out.append(dict(base, auction=auc[:k], hands=orig, contract=None, tricks=[], current=None))
        for s in steps:
            hands = [list(h) for h in orig]
            done, cur = [], None
            left = s
            for t in tricks:
                if left >= 4:
                    done.append(t)
                    left -= 4
                else:
                    if left:
                        cur = {'leader': t['leader'], 'cards': t['cards'][:left], 'winner': None}
                    break
            for t in done + ([cur] if cur else []):
                for j, c in enumerate(t['cards']):
                    hands[(t['leader'] + j) % 4].remove(c)
            out.append(dict(base, auction=auc, hands=hands, contract=r['contract'], tricks=done, current=cur))
    res = []
    for i, p in enumerate(out):
        for j in range(2):
            q = dict(p)
            q['ask'] = (i + 2 * j) % 4
            q['about'] = (i * 3 + j * 5 + 1) % 4 if j else (i + 1) % 4
            if j == 1 and i % 7 == 0:
                q['about'] = q['ask']
            q['ns'], q['ew'] = SYSTEMS[(i + j) % 4]
            res.append(q)
    return res


def py_eval(p):
    from backend import hand_evaluation as he, side_systems
    if not getattr(he, '_capped', False):
        orig = he.sample_layouts

        def capped(*a, **k):
            k['max_steps'] = min(k.get('max_steps', 30000), CAP)
            return orig(*a, **k)
        he.sample_layouts = capped
        he._capped = True
    from backend.bidding_systems import get_system
    from backend.models import Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability
    b = BoardState(board_number=p['board'], dealer=Seat.from_char(p['dealer']),
                   vulnerability=next(v for v in Vulnerability if v.value == p['vul']))
    b.hands = {Seat(i): Hand(cards=[Card.from_code52(c) for c in p['hands'][i]]) for i in range(4)}
    b.auction = [Bid(level=x['l'], suit=None if x['s'] is None else Suit(x['s']), is_pass=x['p'], is_double=x['x'],
                     is_redouble=x['xx']) for x in p['auction']]
    c = p['contract']
    if c:
        b.contract = Contract(c['level'], Suit(c['suit']), c['doubled'], c['redoubled'], Seat(c['declarer']))

    def mk(t):
        return Trick(cards=[Card.from_code52(x) for x in t['cards']], leader=Seat(t['leader']),
                     winner=None if t.get('winner') is None else Seat(t['winner']))
    b.tricks = [mk(t) for t in p['tricks']]
    b.current_trick = mk(p['current']) if p['current'] else None
    if p['ns'] == p['ew']:
        side_systems.set_sides(None, None)
    else:
        side_systems.set_sides(p['ns'], p['ew'])
    v = he.evaluate(b, Seat(p['ask']), Seat(p['about']), get_system(p['ns']), get_system(p['ew']), n=p['n'], seed=0, budget=0)
    out = {'exact': v['exact'], 'samples': v['samples'], 'relaxed': v['relaxed'], 'mismatch': v['mismatch'],
           'reasons': v['reasons']}
    if v['samples']:
        t3 = lambda t: [float(x) for x in t]
        out.update(
            hand=[c.code52() for c in v['hand'].cards] if v['hand'] else None,
            hp=t3(v['hp']), aces=t3(v['aces']), kings=t3(v['kings']), p_void=v['p_void'], p_single=v['p_single'],
            lens_hp=[[hp, list(l)] for hp, l in v['lens_hp']],
            suits=[{'len': t3(v['suits'][s]['len']), 'hp_exp': v['suits'][s]['hp_exp'], 'pA': v['suits'][s]['pA'],
                    'pK': v['suits'][s]['pK'], 'pQ': v['suits'][s]['pQ'], 'stop': v['suits'][s]['stop']}
                   for s in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)])
    return out


def main():
    argv = sys.argv[1:]

    def opt(name, default):
        if name in argv:
            i = argv.index(name)
            val = argv[i + 1]
            del argv[i:i + 2]
            return type(default)(val)
        return default
    nb, n, jobs = opt('--boards', 12), opt('--n', 30), opt('--jobs', 2)
    out = argv[0] if argv else tempfile.mkdtemp(prefix='diff_hand_evaluation_')
    os.makedirs(out, exist_ok=True)
    sysd = os.path.join(APP, 'backend', 'data', 'systems')
    datad = os.path.join(APP, 'backend', 'data')
    env = dict(os.environ)
    played = os.path.join(out, 'played.jsonl')
    subprocess.run([os.path.join(ROOT, 'target', 'release', 'examples', 'log_boards'), 'play', played, str(nb), sysd, datad],
                   check=True, env=env, stdout=subprocess.DEVNULL)
    recs = [json.loads(l) for l in open(played)]
    pos = positions(recs, n)
    pf = os.path.join(out, 'positions.jsonl')
    with open(pf, 'w') as f:
        for p in pos:
            f.write(json.dumps(p) + '\n')
    rf = os.path.join(out, 'rust.jsonl')
    subprocess.run([os.path.join(ROOT, 'target', 'release', 'examples', 'eval_positions'), pf, rf, sysd, datad], check=True, env=env)
    rust = [json.loads(l) for l in open(rf)]
    with multiprocessing.Pool(jobs) as pool:
        py = pool.map(py_eval, pos, chunksize=4)
    with open(os.path.join(out, 'python.jsonl'), 'w') as f:
        for r in py:
            f.write(json.dumps(r) + '\n')
    bad = 0
    kinds = {'exact': 0, 'belief': 0, 'relaxed': 0, 'none': 0}
    for i, (a, b) in enumerate(zip(py, rust)):
        if a['samples'] == 0:
            kinds['none'] += 1
            b = {k: b[k] for k in a}
        else:
            kinds['exact' if a['exact'] else 'belief'] += 1
            kinds['relaxed'] += 1 if a['relaxed'] else 0
        if a != b:
            bad += 1
            if bad <= 5:
                ks = [k for k in a if a[k] != b.get(k)]
                print(f'DIFF position {i}: keys {ks}; ask {pos[i]["ask"]} about {pos[i]["about"]}')
                for k in ks[:2]:
                    print(f'  py {str(a[k])[:200]}\n  rs {str(b.get(k))[:200]}')
    print(f'{len(pos)} positions {kinds}, {bad} differences')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
