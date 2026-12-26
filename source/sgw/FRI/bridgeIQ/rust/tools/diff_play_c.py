#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import math
import os
import random
import sys
import tempfile
import time
import types as pytypes
from collections import defaultdict

os.environ['BIQ_RS_FIXES'] = '0'
FRI = os.path.expanduser('~/sgw/FRI/bridge_data/learned_infer')
os.environ.setdefault('BIQ_LEARNED_INFER_DIR', FRI)
os.environ.setdefault('BIQ_DISC_MODEL_FILE', os.path.join(FRI, 's25', 'disc_model.npz'))
if '--startup-only' not in sys.argv:
    for _v in ('BIQ_LEARNED_INFER_SEATS', 'BIQ_READ_DISCARDS', 'BIQ_DISC_TRUST'):
        os.environ.pop(_v, None)

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

import numpy as np
import diff_play_a as A
import play_wire as PW
from play_wire import board_to_wire
from backend import biq_rs as rs
from backend import (disc_read as DR, learned_infer as LI, refprog as RP, signal_read as SR,
                     signal_trust as ST)
from backend.models import Bid, Card, Seat, Suit

PARTS = ['li_pure', 'li_model', 'li_seats', 'dr_records', 'dr_model', 'dr_settings', 'st_signals', 'st_discards', 'env']
ST_ = A.Stats()
chk = ST_.check
REAL_LI = FRI
REAL_DR = os.environ['BIQ_DISC_MODEL_FILE']
TMP = tempfile.mkdtemp(prefix='diff_play_c_', dir=os.environ.get('TMPDIR'))


def conv(x):
    if isinstance(x, np.ndarray):
        return [conv(y) for y in x.tolist()] if x.ndim else conv(x.item())
    if isinstance(x, np.generic):
        return conv(x.item())
    if isinstance(x, dict):
        return {conv(k): conv(v) for k, v in x.items()}
    if isinstance(x, (list, tuple)):
        return type(x)(conv(y) for y in x) if not hasattr(x, '_fields') else x
    return x


def C(*fs):
    def inner(name, py, rsf, nontrivial=None):
        return chk(name, lambda: conv(py()), lambda: conv(rsf()), nontrivial)
    return inner


chkc = C()


LOGDIFF = defaultdict(float)
REACH = defaultdict(int)
args_tol_holder = [1e-4]
_LOG = np.frompyfunc(math.log, 1, 1)


def ref_logratio(pred, prior, eps=0.02, lo=-8.0, hi=6.0):
    out = {}
    for r, p in pred.items():
        tabs = []
        for key in ("len", "hcp"):
            q = np.maximum(prior[key], 1e-12)
            m = (1 - eps) * p[key] + eps * q
            tabs.append(np.clip(_LOG(m).astype(float) - _LOG(q).astype(float), lo, hi))
        out[r] = (tabs[0], tabs[1])
    return out


def PRI(p):
    return (np.asarray(p['len']).ravel().tolist(), np.asarray(p['hcp']).tolist())


def tabs_list(tables):
    return [(r, np.asarray(L).ravel().tolist(), np.asarray(H).tolist()) for r, (L, H) in tables.items()]


def lay_list(layout):
    return [(s, list(h)) for s, h in layout.items()]


def hand_codes(board, seat):
    return [c.code52() for c in board.hands[seat].cards]


def bid_arg(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble)


def corpus(args):
    paths = A.corpus_files(args.corpus_dir, [int(s) for s in args.seeds.split(',')])
    assert len(paths) == 12, paths
    return paths


def positions(args, rand_contract, seed, min_played=0, per_file=None):
    return A.gen_positions(corpus(args), per_file or args.per_file, seed, min_played, rand_contract)


def set_li_dir(d):
    LI.DIR = type(LI.DIR)(d)
    LI._TRIED = False
    LI._MODEL = None
    rs.li_reset(str(d))


def set_dr_file(f):
    DR.FILE = type(DR.FILE)(f)
    DR._TRIED = False
    DR._MODEL = None
    rs.dr_reset_model(str(f))

def rand_hand(rng, n=13):
    return rng.sample(range(52), n)


def rand_probs(rng, n, k, f32=True):
    a = np.array([[rng.random() ** 3 + 1e-9 for _ in range(k)] for _ in range(n)])
    a = a / a.sum(axis=1, keepdims=True)
    return a.astype(np.float32) if f32 else a


def part_li_pure(args):
    rng = random.Random(11)
    strs = ['P', 'p', ' pass ', '-', '--', 'X', 'dbl', 'XX', 'rdbl', '1C', '1d', '2H', '3s', '4NT', '7N', '7NT~', ' 1nt ', '1S~~',
            '', '5', 'A', '8C', '0C', '1X', 'XXX', '1', 'NT1', '3 H']
    for s in strs:
        chkc('call_code(str)', lambda: LI.call_code(s), lambda: rs.li_call_code(s))
    for lvl in range(1, 8):
        for st in range(5):
            b = Bid(level=lvl, suit=Suit(st))
            chkc('call_code(Bid)', lambda: LI.call_code(b), lambda: rs.li_call_code(bid_arg(b)))
    for b in (Bid.from_str('P'), Bid.from_str('X'), Bid.from_str('XX')):
        chkc('call_code(Bid)', lambda: LI.call_code(b), lambda: rs.li_call_code(bid_arg(b)))
    for n in (None, '', 'RIVAL', 'SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'other', 'unknown', 'Foo', 'sayc'):
        chkc('sys_index', lambda: LI.sys_index(n), lambda: rs.li_sys_index(n))
    n = 0
    for board, info in positions(args, False, 5, per_file=args.per_file):
        calls = [LI.call_code(b) for b in board.auction]
        orig = info['original_hands']
        for viewer in range(4):
            cards = [c.code52() for c in orig[Seat(viewer)].cards]
            types = [rng.choice(LI.TYPES + ['x', 'BIQ']) for _ in range(4)]
            syss = [rng.choice(LI.SYSTEMS + [None, '', 'Foo']) for _ in range(4)]
            vn, ve = rng.random() < .5, rng.random() < .5
            for done in (None, True, False):
                chkc('active_features', lambda: LI.active_features(calls, int(board.dealer), viewer, vn, ve, cards, types, syss, done=done),
                     lambda: rs.li_active_features(calls, int(board.dealer), viewer, vn, ve, cards, types, syss, done))
            chkc('targets', lambda: LI.targets([[c.code52() for c in orig[Seat(s)].cards] for s in range(4)], viewer),
                 lambda: rs.li_targets([[c.code52() for c in orig[Seat(s)].cards] for s in range(4)], viewer))
        n += 1
    for _ in range(3000):
        calls = [rng.choice([0, 0, 0, 1, 2] + list(range(3, 38))) for _ in range(rng.choice([0, 1, 2, 3, 4, 6, 9, 14, 20]))]
        cards = rand_hand(rng, rng.choice([13, 13, 13, 10, 0]))
        d, v = rng.randrange(4), rng.randrange(4)
        types = [rng.choice(LI.TYPES) for _ in range(4)]
        syss = [rng.choice(LI.SYSTEMS + [None]) for _ in range(4)]
        for done in (None, True, False):
            chkc('active_features', lambda: LI.active_features(calls, d, v, True, False, cards, types, syss, done=done),
                 lambda: rs.li_active_features(calls, d, v, True, False, cards, types, syss, done))
    chkc('active_features', lambda: LI.active_features([0], 0, 0, True, True, [0], ['biq'], ['SAYC'] * 4),
         lambda: rs.li_active_features([0], 0, 0, True, True, [0], ['biq'], ['SAYC'] * 4))
    chkc('active_features', lambda: LI.active_features([0], 0, 0, True, True, [60], ['biq'] * 4, ['SAYC'] * 4),
         lambda: rs.li_active_features([0], 0, 0, True, True, [60], ['biq'] * 4, ['SAYC'] * 4))
    hands = [rand_hand(rng, k) for k in [13] * 1500 + [12, 11, 9, 7, 5, 3, 1, 0, 14, 15, 20, 26, 39, 40, 52] * 20]
    for h in hands:
        chkc('prior_tables', lambda: PRI(LI.prior_tables(h)), lambda: rs.li_prior_tables(h))
    for h in ([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12], [0, 13, 26, 39, 1, 14, 27, 40, 2, 15, 28, 41, 3], list(range(39, 52)), list(range(13, 26))):
        chkc('prior_tables', lambda: PRI(LI.prior_tables(h)), lambda: rs.li_prior_tables(h))
    for k in (3, 8, 13, 14, 38, 39, 56, 150, 300):
        a = [rng.random() for _ in range(k)]
        chkc('np.sum pairwise', lambda: float(np.sum(np.array(a))), lambda: rs.li_np_sum(a))
    cases = 0
    for h in hands[:1500]:
        if len(h) != 13:
            continue
        prior = LI.prior_tables(h)
        for f32 in (True, False):
            pred = {r: {'len': rand_probs(rng, 4, 14, f32), 'hcp': rand_probs(rng, 1, 38, f32)[0]} for r in (1, 2, 3)}
            eps, lo, hi = rng.choice([(0.02, -8.0, 6.0), (0.0, -8.0, 6.0), (0.5, -2.0, 2.0), (1.0, -8.0, 6.0), (0.02, -1e9, 1e9), (0.05, -3.0, 1.0)])
            if cases % 4:
                eps, lo, hi = 0.02, -8.0, 6.0
            pin = [(r, p['len'].astype(float).ravel().tolist(), p['hcp'].astype(float).tolist(), f32) for r, p in pred.items()]
            pr = (np.asarray(prior['len']).ravel().tolist(), np.asarray(prior['hcp']).tolist())
            rsr = [(r, l, hh) for r, l, hh in rs.li_logratio_tables(pin, pr, eps, lo, hi)]
            tp = chkc('logratio_tables', lambda: tabs_list(ref_logratio(pred, prior, eps, lo, hi)), lambda: rsr)
            pyt = tabs_list(LI.logratio_tables(pred, prior, eps, lo, hi))
            ST_.n['logratio_tables(numpy)'] += 1
            worst = max(abs(a - b) for (_, l1, h1), (_, l2, h2) in zip(pyt, rsr) for a, b in zip(l1 + h1, l2 + h2))
            LOGDIFF['worst'] = max(LOGDIFF['worst'], worst)
            LOGDIFF['cells'] += sum(len(l1) + len(h1) for (_, l1, h1) in pyt)
            LOGDIFF['ne'] += sum(a != b for (_, l1, h1), (_, l2, h2) in zip(pyt, rsr) for a, b in zip(l1 + h1, l2 + h2))
            if worst > 1e-14:
                ST_.bad['logratio_tables(numpy)'] += 1
            else:
                ST_.nontriv['logratio_tables(numpy)'] += 1
            cases += 1
            if tp is None or not f32:
                continue
            tables = LI.logratio_tables(pred, prior, eps, lo, hi)
            tl = tabs_list(tables)
            viewer = rng.randrange(4)
            rest = [c for c in range(52) if c not in set(h)]
            rng.shuffle(rest)
            layout = {(viewer + r) % 4: rest[13 * (r - 1):13 * r] for r in (1, 2, 3)}
            for alpha in (1.0, 0.5, 2.0):
                chkc('layout_logratio', lambda: LI.layout_logratio(tables, layout, viewer, alpha),
                     lambda: rs.li_layout_logratio(tl, lay_list(layout), viewer, alpha))
            if cases % 3 == 0:
                for (n_, burn, thin, alpha) in ((8, 400, 12, 1.0), (3, 50, 5, 0.7), (5, 0, 1, 1.0), (2, 10, 3, 1.5)):
                    seed = rng.randrange(1 << 40)

                    def py():
                        g = random.Random(seed)
                        out = LI.sample_layouts(tables, h, viewer, n_, g, burn, thin, alpha)
                        return [{s: c for s, c in lay.items()} for lay in out], g.random()

                    def rr():
                        out, nxt = rs.li_sample_layouts(tl, h, viewer, n_, seed, burn, thin, alpha)
                        return [{s: c for s, c in lay} for lay in out], nxt
                    chkc('sample_layouts', py, rr)
    tables = LI.logratio_tables({1: {'len': rand_probs(rng, 4, 14), 'hcp': rand_probs(rng, 1, 38)[0]}}, LI.prior_tables(hands[0]))
    chkc('sample_layouts', lambda: LI.sample_layouts(tables, hands[0], 0, 2, random.Random(1)),
         lambda: rs.li_sample_layouts(tabs_list(tables), hands[0], 0, 2, 1, 400, 12, 1.0))
    chkc('layout_logratio', lambda: LI.layout_logratio(tables, {1: hands[0]}, 0, 1.0),
         lambda: rs.li_layout_logratio(tabs_list(tables), [(1, hands[0])], 0, 1.0))
    chkc('layout_logratio', lambda: LI.layout_logratio(tables, {1: [0] * 14}, 0, 1.0),
         lambda: rs.li_layout_logratio(tabs_list(tables), [(1, [0] * 14)], 0, 1.0))

def pred_compare(p, r, tol, stat):
    if p is None or r is None:
        return None if (p is None and r is None) else f'availability differs {p is None} {r is None}'
    keys = [k for k in p]
    if keys != [x[0] for x in r]:
        return 'keys'
    for k, (_, rl, rh) in zip(keys, r):
        for name, pa, ra in (('len', np.asarray(p[k]['len'], np.float64).ravel(), np.asarray(rl)),
                             ('hcp', np.asarray(p[k]['hcp'], np.float64).ravel(), np.asarray(rh))):
            rel = np.abs(pa - ra) / np.maximum(np.abs(pa), 1e-300)
            stat['maxrel'] = max(stat['maxrel'], float(rel.max()))
            if rel.max() > tol:
                return f'{name} rel {rel.max():.3g}'
            shape = (4, 14) if name == 'len' else (1, 38)
            if not np.array_equal(pa.reshape(shape).argmax(axis=1), ra.reshape(shape).argmax(axis=1)):
                stat['argmax_bad'] += 1
                return f'{name} argmax'
            for decimals in (3,):
                x = np.round(pa, decimals)
                y = np.round(ra, decimals)
                bad = x != y
                if (bad & (np.abs(pa - ra) > args_tol_holder[0] * np.abs(pa))).any():
                    stat['round_bad'] += 1
                    return f'{name} rounded'
                stat['round_boundary'] += int(bad.sum())
                stat['cells'] += bad.size
    return None


def li_inputs(rng, board, info, system, viewer):
    cards = [c.code52() for c in info['original_hands'][Seat(viewer)].cards]
    forms = rng.choice(['code', 'bid', 'str', 'mix'])
    calls_py, calls_rs = [], []
    for b in board.auction:
        code = LI.call_code(b)
        s = str(b).replace('NT', 'N') if False else None
        choice = forms if forms != 'mix' else rng.choice(['code', 'bid', 'str'])
        if choice == 'code':
            calls_py.append(code)
            calls_rs.append(code)
        elif choice == 'bid':
            calls_py.append(b)
            calls_rs.append(bid_arg(b))
        else:
            txt = 'P' if b.is_pass else 'X' if b.is_double else 'XX' if b.is_redouble else f'{b.level}{"CDHSN"[{3: 0, 2: 1, 1: 2, 0: 3, 4: 4}[int(b.suit)]]}'
            calls_py.append(txt)
            calls_rs.append(txt)
    return cards, calls_py, calls_rs


def part_li_model(args):
    set_li_dir(REAL_LI)
    assert LI.available() and rs.li_available(), 'the model file is required for this part'
    rng = random.Random(21)
    stat = defaultdict(float)
    stat.update(argmax_bad=0, round_bad=0, round_boundary=0)
    names = ['RIVAL', 'SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'other', 'unknown', None]
    n_pos = 0
    e2e_total = e2e_diff = e2e_lay = e2e_lay_diff = ctrl_diff = ctrl_total = 0
    lrp, lrr = [], []
    t_py = t_rs = 0.0
    for board, info in positions(args, False, 6):
        system = info['system']
        for viewer in range(4):
            cards, cp, cr = li_inputs(rng, board, info, system, viewer)
            types = rng.choice([None, [], ['biq'] * 4, ['rival', 'refprog', 'biq', 'other'], ['refprog'] * 4, ['rival'] * 4, ['other', 'rival', 'biq', 'refprog']])
            systems = rng.choice([None, [], [system] * 4, [rng.choice(names) for _ in range(4)]])
            done = rng.choice([None, None, True, False])
            vn, ve = rng.random() < .5, rng.random() < .5
            dealer = int(board.dealer)
            ST_.n['predict'] += 1
            t0 = time.time()
            try:
                p = LI.predict(cp, dealer, viewer, vn, ve, cards, types, systems, done)
            except Exception as e:
                p = e
            t1 = time.time()
            try:
                r = rs.li_predict(cr, dealer, viewer, vn, ve, cards, types, systems, done)
            except Exception as e:
                r = e
            t2 = time.time()
            t_py += t1 - t0
            t_rs += t2 - t1
            if isinstance(p, Exception) or isinstance(r, Exception):
                if isinstance(p, Exception) and isinstance(r, Exception):
                    ST_.exc['predict'] += 1
                else:
                    ST_.bad['predict'] += 1
                    print('MISMATCH predict: exception on one side', repr(p)[:80], repr(r)[:80])
                continue
            why = pred_compare(p, r, args.tol, stat)
            if why:
                ST_.bad['predict'] += 1
                if ST_.shown['predict'] < 6:
                    ST_.shown['predict'] += 1
                    print('MISMATCH predict:', why)
            else:
                ST_.nontriv['predict'] += 1
            if n_pos % 3 == 0 and not isinstance(p, Exception) and p is not None and len(cards) == 13:
                prior = LI.prior_tables(cards)
                tables = LI.logratio_tables(p, prior)
                pr = (np.asarray(prior['len']).ravel().tolist(), np.asarray(prior['hcp']).tolist())
                rin = [(k, rl, rh, True) for k, rl, rh in r]
                rtab = rs.li_logratio_tables(rin, pr, 0.02, -8.0, 6.0)
                seed = rng.randrange(1 << 40)
                chkc('sample_layouts(model tables)', lambda: [dict(l) for l in LI.sample_layouts(tables, cards, viewer, 6, random.Random(seed))],
                     lambda: [dict(l) for l in rs.li_sample_layouts(tabs_list(tables), cards, viewer, 6, seed, 400, 12, 1.0)[0]])
                py_l = [dict(l) for l in LI.sample_layouts(tables, cards, viewer, 12, random.Random(seed))]
                rs_l = [dict(l) for l in rs.li_sample_layouts(rtab, cards, viewer, 12, seed, 400, 12, 1.0)[0]]
                e2e_total += 1
                e2e_diff += py_l != rs_l
                e2e_lay += len(py_l)
                e2e_lay_diff += sum(a != b for a, b in zip(py_l, rs_l))
                bump = {k: (np.nextafter(L, np.inf), np.nextafter(Hh, np.inf)) for k, (L, Hh) in tables.items()}
                ct_l = [dict(l) for l in LI.sample_layouts(bump, cards, viewer, 12, random.Random(seed))]
                ctrl_diff += py_l != ct_l
                ctrl_total += 1
                lrp.append(np.mean([LI.layout_logratio(tables, l, viewer) for l in py_l]))
                lrr.append(np.mean([LI.layout_logratio(tables, l, viewer) for l in rs_l]))
        n_pos += 1
    print(f'predict: {ST_.n["predict"]} calls, max relative difference {stat["maxrel"]:.3g} (tolerance {args.tol}), argmax mismatches '
          f'{int(stat["argmax_bad"])}, rounded(3 places) cells differing {int(stat["round_boundary"])} of {int(stat["cells"])} (each only where a rounding boundary lies inside the tolerance); '
          f'python {t_py:.1f}s rust {t_rs:.1f}s')
    print(f'end to end (Rust predict -> Rust sampler vs Python): {e2e_diff}/{e2e_total} sample sets differ, '
          f'{e2e_lay_diff}/{e2e_lay} layouts differ ({100.0 * e2e_lay_diff / max(1, e2e_lay):.2f}%)')
    print(f'  control, Python vs Python with every table cell moved by ONE ulp: {ctrl_diff}/{ctrl_total} sample sets differ '
          f'(a swap that changes nothing has d = +-1e-16 by rounding; the sign decides whether random() is consumed, so any '
          f'table difference desynchronises the stream: not a port defect)')
    print(f'  mean log-ratio of the sampled layouts: python {np.mean(lrp):.4f} rust {np.mean(lrr):.4f} '
          f'(mean paired difference {np.mean(np.array(lrr) - np.array(lrp)):+.4f}, sd of a set {np.std(np.array(lrr) - np.array(lrp)):.3f})')
    miss = os.path.join(TMP, 'nomodel')
    os.makedirs(miss, exist_ok=True)
    for d in (os.path.join(TMP, 'does_not_exist'), miss):
        set_li_dir(d)
        chkc('available(missing)', lambda: LI.available(), lambda: rs.li_available(), nontrivial=lambda v: True)
        chkc('predict(missing)', lambda: LI.predict([0, 0, 0, 0], 0, 0, False, False, list(range(13))),
             lambda: rs.li_predict([0, 0, 0, 0], 0, 0, False, False, list(range(13)), None, None, None), nontrivial=lambda v: True)
    z = np.load(os.path.join(REAL_LI, 'model.npz'))
    comp = os.path.join(TMP, 'comp')
    os.makedirs(comp, exist_ok=True)
    np.savez_compressed(os.path.join(comp, 'model.npz'), **{k: z[k] for k in z.files})
    set_li_dir(comp)
    chkc('available(deflated)', lambda: LI.available(), lambda: rs.li_available())
    stat2 = defaultdict(float)
    stat2.update(argmax_bad=0, round_bad=0, round_boundary=0)
    for i in range(60):
        h = rand_hand(rng)
        calls = [rng.choice([0, 0, 1, 2] + list(range(3, 38))) for _ in range(rng.randrange(0, 12))]
        d, v = rng.randrange(4), rng.randrange(4)
        ty = ['biq', 'rival', 'refprog', 'other']
        p = LI.predict(calls, d, v, True, False, h, ty)
        r = rs.li_predict(calls, d, v, True, False, h, ty, None, None)
        why = pred_compare(p, r, args.tol, stat2)
        ST_.n['predict(deflated file)'] += 1
        if why:
            ST_.bad['predict(deflated file)'] += 1
            print('MISMATCH predict(deflated file):', why)
        else:
            ST_.nontriv['predict(deflated file)'] += 1
    bad_files = {
        'garbage': lambda p: open(p, 'wb').write(b'not a zip file at all' * 50),
        'nob': lambda p: np.savez(p, **{k: z[k] for k in z.files if k != 'b2'}),
        'badmeta': lambda p: np.savez(p, **{**{k: z[k] for k in z.files if k != 'meta'}, 'meta': np.array('{not json')}),
        'nometa': lambda p: np.savez(p, **{k: z[k] for k in z.files if k != 'meta'}),
        'empty': lambda p: np.savez(p),
    }
    for name, mk in bad_files.items():
        d = os.path.join(TMP, 'bad_' + name)
        os.makedirs(d, exist_ok=True)
        mk(os.path.join(d, 'model.npz'))
        set_li_dir(d)
        chkc(f'available({name})', lambda: LI.available(), lambda: rs.li_available(), nontrivial=lambda v: True)
    set_li_dir(REAL_LI)

def part_li_seats(args):
    rng = random.Random(31)
    envs = [None, '', '  ', 'N=biq', 'N=biq,E=rival,S=other,W=refprog', 'n = BIQ , w=Rival', 'X=biq', 'E', 'E=', '=biq', 'S=a=b', ',,N=biq,,',
            'north=biq', 'N=biq,N=rival', 'E=Refprog,S=BIQ ,x']
    provs = {
        'none': None,
        'four': lambda: ['biq', 'rival', ' Refprog ', 'OTHER'],
        'three': lambda: ['biq', 'rival', 'x'],
        'five': lambda: ['biq'] * 5,
        'empty': lambda: [],
        'nonef': lambda: None,
        'raises': lambda: 1 / 0,
        'tuple': lambda: ('a', 'b', 'c', 'D'),
        'notseq': lambda: 5,
        'str4': lambda: 'abcd',
    }
    overrides = [None, [], ['biq', 'rival', 'refprog', 'other'], ['x'] * 4, ['a', 'b']]
    for env in envs:
        if env is None:
            os.environ.pop('BIQ_LEARNED_INFER_SEATS', None)
        else:
            os.environ['BIQ_LEARNED_INFER_SEATS'] = env
        chkc('runtime_seat_types', lambda: LI.runtime_seat_types(), lambda: rs.li_runtime_seat_types(),
             nontrivial=lambda v: v != ['refprog'] * 4)
        for pn, pf in provs.items():
            for ov in overrides:
                LI.set_seat_provider(pf)
                rs.li_set_seat_provider(pf)
                LI.set_seat_types(ov)
                rs.li_set_seat_types(ov)
                chkc('seat_types', lambda: LI.seat_types(), lambda: rs.li_seat_types(), nontrivial=lambda v: True)
    os.environ.pop('BIQ_LEARNED_INFER_SEATS', None)
    LI.set_seat_provider(None)
    rs.li_set_seat_provider(None)
    LI.set_seat_types(None)
    rs.li_set_seat_types(None)
    chkc('seat_types', lambda: LI.seat_types(), lambda: rs.li_seat_types(), nontrivial=lambda v: v == ['refprog'] * 4)

    PT = lambda v: pytypes.SimpleNamespace(value=v)
    kinds = ['human', 'external', 'computer', 'EXTERNAL', 'Human', 'bot', None, 'weird']
    names = ['rival', 'Rival Robot', 'xrivalx', 'other', '', None, 'RIVAL', 'Bob']
    saved = RP.rival_names
    try:
        for rn in (None, ['rival'], ['rival', 'bot'], ['zzz'], []):
            if rn is not None:
                RP.rival_names = (lambda rn=rn: list(rn))
            else:
                RP.rival_names = saved
            for _ in range(300):
                pl = {}
                for s in range(4):
                    if rng.random() < .1:
                        continue
                    k = rng.choice(kinds)
                    o = pytypes.SimpleNamespace(player_type=PT(k) if k is not None else None, name=rng.choice(names))
                    if rng.random() < .1:
                        o = pytypes.SimpleNamespace(name='x')
                    if rng.random() < .05:
                        o = None
                    pl[Seat(s) if rng.random() < .5 else s] = o
                if rng.random() < .1:
                    pl = {Seat(s): pl.get(Seat(s)) for s in (3, 1, 0, 2)}
                chkc('types_from_players', lambda: LI.types_from_players(pl),
                     lambda: rs.li_types_from_players(pl, rn if rn is not None else None))
    finally:
        RP.rival_names = saved

def rec_norm(recs):
    return [{k: (v if k != 'pub' else {a: (sorted(b) if isinstance(b, set) else b) for a, b in v.items()}) for k, v in r.items()} for r in recs]


def dr_cases(args, n_pos, seed=7):
    rng = random.Random(seed)
    k = 0
    for board, info in positions(args, True, seed, min_played=14):
        if k >= n_pos:
            break
        decl = board.contract.declarer
        trump = None if board.contract.suit == Suit.NOTRUMP else board.contract.suit
        trick = [c for c in (board.current_trick.cards if board.current_trick is not None else [])]
        w = board_to_wire(board)
        seats = [decl.next(), decl.next().partner()] if rng.random() < .7 else [Seat(rng.randrange(4))]
        for seat in seats:
            k += 1
            yield board, w, seat, decl, trump, trick, info, rng


def part_dr_records(args):
    set_dr_file(REAL_DR)
    n_rec = 0
    for board, w, seat, decl, trump, trick, info, rng in dr_cases(args, args.dr_positions):
        tc = [c.code52() for c in trick]
        v = chkc('records', lambda: rec_norm(DR.records(board, seat, decl, trump, trick)),
                 lambda: rec_norm(rs.dr_records(w, int(seat), int(decl), None if trump is None else int(trump), tc)))
        if v:
            n_rec += len(v)
    chkc('partner_type', lambda: DR.partner_type(Seat.NORTH), lambda: rs.dr_partner_type(0), nontrivial=lambda v: True)
    print(f'records: {n_rec} discard records compared')


def alt_layouts(rng, board, info, seat, partner_rem, n=6):
    played = set()
    for t in board.tricks:
        played |= {c.code52() for c in t.cards}
    if board.current_trick is not None:
        played |= {c.code52() for c in board.current_trick.cards}
    mine = {c.code52() for c in board.hands[seat].cards}
    dummy = {c.code52() for c in board.hands[board.contract.declarer.partner()].cards}
    pool = sorted(set(range(52)) - played - mine - dummy)
    out = []
    for _ in range(n):
        if len(pool) >= len(partner_rem):
            out.append(sorted(rng.sample(pool, len(partner_rem))))
    return out


def part_dr_model(args):
    set_dr_file(REAL_DR)
    assert rs.dr_model() is not None and DR.model() is not None, 'the disc model file is required for this part'
    DR.CFG['alpha'] = 1.0
    rs.dr_set_cfg(None, 1.0)
    W = DR.model()
    wnames = list(W)
    nrec = 0
    for board, w, seat, decl, trump, trick, info, rng in dr_cases(args, args.dr_positions, seed=9):
        partner = seat.partner()
        tc = [c.code52() for c in trick]
        ti = None if trump is None else int(trump)
        recs = DR.records(board, seat, decl, trump, trick)
        if not recs:
            continue
        prem = hand_codes(board, partner)
        alts = alt_layouts(rng, board, info, seat, prem) + [prem]
        nrec += len(recs)
        for rec in recs:
            for rem in alts[:3] + [prem]:
                hand = sorted(set(rem) | set(rec['after']))
                if rec['card'] not in hand:
                    continue
                chkc('emitter_rank', lambda: DR.emitter_rank(hand, rec['card'], rec['trump']), lambda: rs.dr_emitter_rank(hand, rec['card'], rec['trump']))
                chkc('suit_logp', lambda: DR.suit_logp(hand, rec['card'], rec['led'], rec['trump']),
                     lambda: rs.dr_suit_logp(hand, rec['card'], rec['led'], rec['trump']))
                chkc('biq_logw', lambda: DR.biq_logw(rec, hand), lambda: rs.dr_biq_logw(rec, hand))
                chkc('model_rows', lambda: DR.model_rows(hand, rec['before'], rec['trump'], rec['pub']),
                     lambda: rs.dr_model_rows(hand, rec['before'], rec['trump'], rec['pub']))
                for nm in wnames:
                    wv = W[nm]
                    wl = np.asarray(wv, np.float64).tolist()
                    chkc('model_logp', lambda: DR.model_logp(wv, hand, rec['card'], rec['before'], rec['trump'], rec['pub']),
                         lambda: rs.dr_model_logp(wl, hand, rec['card'], rec['before'], rec['trump'], rec['pub']))
                    chkc('model_lp_entropy', lambda: DR.model_lp_entropy(wv, hand, rec['card'], rec['before'], rec['trump'], rec['pub']),
                         lambda: rs.dr_model_lp_entropy(wl, hand, rec['card'], rec['before'], rec['trump'], rec['pub']))
                chkc('model_logp(absent card)', lambda: DR.model_logp(W[wnames[0]], hand, (rec['card'] + 1) % 52, rec['before'], rec['trump'], rec['pub']),
                     lambda: rs.dr_model_logp(list(W[wnames[0]]), hand, (rec['card'] + 1) % 52, rec['before'], rec['trump'], rec['pub']))
        for reader in ('biq', 'model', 'both', ''):
            for ptype in ('biq', 'refprog', 'rival', 'other'):
                for rem in alts[:2] + [prem]:
                    chkc('layout_logw', lambda: DR.layout_logw(recs, rem, reader, ptype, 1.0), lambda: rs.dr_layout_logw(recs, rem, reader, ptype, 1.0))
                chkc('weights', lambda: DR.weights(recs, alts, reader or None, ptype, 0.7), lambda: rs.dr_weights(recs, alts, reader or None, ptype, 0.7))
        for nm in ('biq', 'refprog', 'rival', 'other'):
            chkc('trust_weights', lambda: DR.trust_weights(nm), lambda: rs.dr_trust_weights(nm))
        for rem in alts[:3] + [prem]:
            for nm in wnames:
                wv = W[nm]
                wl = np.asarray(wv, np.float64).tolist()
                for k in (0.0, 0.3, 1.0):
                    chkc('surprise', lambda: DR.surprise(recs, rem, wv, k), lambda: rs.dr_surprise(recs, rem, wl, k))
            chkc('consistent_misses', lambda: DR.consistent_misses(recs, rem), lambda: rs.dr_consistent_misses(recs, rem))
        chkc('weights(no layouts)', lambda: DR.weights(recs, [], 'biq', 'biq', 1.0), lambda: rs.dr_weights(recs, [], 'biq', 'biq', 1.0))
        chkc('weights(no records)', lambda: DR.weights([], alts, 'biq', 'biq', 1.0), lambda: rs.dr_weights([], alts, 'biq', 'biq', 1.0),
             nontrivial=lambda v: True)
    print(f'dr_model: {nrec} discard records')
    rng = random.Random(77)
    for _ in range(4000):
        hand = sorted(rng.sample(range(52), rng.choice([13, 12, 9, 6, 4, 3, 2])))
        card = rng.choice(hand)
        trump = rng.choice([None, 0, 1, 2, 3, 3, 0])
        led = rng.randrange(4)
        before = [c for c in rng.sample(range(52), rng.randrange(0, 4)) if c != card]
        pub = {'pl_suits': set(rng.sample(range(4), rng.randrange(0, 3))), 'dummy_len': [rng.randrange(0, 7) for _ in range(4)],
               'opp_suits': set(rng.sample(range(4), rng.randrange(0, 4)))}
        rec = {'t': 0, 'card': card, 'led': led, 'trump': trump, 'before': before, 'after': [], 'pub': pub}
        chkc('emitter_rank(synth)', lambda: DR.emitter_rank(hand, card, trump), lambda: rs.dr_emitter_rank(hand, card, trump))
        chkc('suit_logp(synth)', lambda: DR.suit_logp(hand, card, led, trump), lambda: rs.dr_suit_logp(hand, card, led, trump))
        chkc('biq_logw(synth)', lambda: DR.biq_logw(rec, hand), lambda: rs.dr_biq_logw(rec, hand))
        chkc('model_rows(synth)', lambda: DR.model_rows(hand, before, trump, pub), lambda: rs.dr_model_rows(hand, before, trump, pub))
        for nm in wnames:
            wv = W[nm]
            wl = list(wv)
            chkc('model_logp(synth)', lambda: DR.model_logp(wv, hand, card, before, trump, pub), lambda: rs.dr_model_logp(wl, hand, card, before, trump, pub))
            chkc('model_lp_entropy(synth)', lambda: DR.model_lp_entropy(wv, hand, card, before, trump, pub),
                 lambda: rs.dr_model_lp_entropy(wl, hand, card, before, trump, pub))
    for trump in (4, 7, -1):
        hand = [5, 6, 7, 20, 21, 22, 30]
        chkc('emitter_rank(odd trump)', lambda: DR.emitter_rank(hand, 5, trump), lambda: rs.dr_emitter_rank(hand, 5, trump), nontrivial=lambda v: True)
    chkc('model_logp(w=None)', lambda: DR.model_logp(None, [0, 1, 14, 15, 28], 14, [], None, {'pl_suits': set(), 'dummy_len': [3, 3, 3, 3], 'opp_suits': set()}),
         lambda: rs.dr_model_logp(None, [0, 1, 14, 15, 28], 14, [], None, {'pl_suits': set(), 'dummy_len': [3, 3, 3, 3], 'opp_suits': set()}), nontrivial=lambda v: True)


def write_npz(name, **arrs):
    p = os.path.join(TMP, name + '.npz')
    np.savez(p, **arrs)
    return p


def part_dr_settings(args):
    rng = random.Random(55)
    real = np.load(REAL_DR)
    ws = {k: real[k] for k in real.files}
    files = {
        'real': REAL_DR,
        'missing': os.path.join(TMP, 'nofile.npz'),
        'empty': write_npz('empty_w', foo=np.zeros(3)),
        'biq_only': write_npz('biq_only', w_biq=ws['w_biq']),
        'refprog_only': write_npz('refprog_only', w_refprog=ws['w_refprog']),
        'rival_only': write_npz('rival_only', w_rival=ws['w_rival']),
        'garbage': os.path.join(TMP, 'garbage.npz'),
    }
    open(files['garbage'], 'wb').write(b'x' * 300)
    modes = ['', 'off', '0', 'biq', 'model', 'both', 'biqfit', 'weird', 'BIQ']
    for fname, f in files.items():
        set_dr_file(f)
        chkc('model', lambda: DR.model(), lambda: (lambda m: m if m is None else dict(m))(rs.dr_model()), nontrivial=lambda v: True)
        for mode in modes:
            DR.CFG['mode'] = mode
            rs.dr_set_cfg(mode, None)
            chkc('CFG', lambda: (DR.CFG['mode'], DR.CFG['alpha']), lambda: rs.dr_cfg(), nontrivial=lambda v: True)
            for pt in ('biq', 'refprog', 'rival', 'other', ''):
                chkc('reader_for', lambda: DR.reader_for(pt), lambda: rs.dr_reader_for(pt, None))
                for cm in modes:
                    chkc('reader_for(cfg)', lambda: DR.reader_for(pt, {'mode': cm}), lambda: rs.dr_reader_for(pt, cm))
                chkc('reader_for(cfg no mode)', lambda: DR.reader_for(pt, {'x': 1}), lambda: rs.dr_reader_for(pt, 'off'), nontrivial=lambda v: True)
                chkc('reader_for(cfg {})', lambda: DR.reader_for(pt, {}), lambda: rs.dr_reader_for(pt, None))
            for pt in ('biq', 'refprog', 'rival', 'other'):
                chkc('trust_weights', lambda: DR.trust_weights(pt), lambda: rs.dr_trust_weights(pt))
    DR.CFG['mode'] = 'off'
    rs.dr_set_cfg('off', None)
    set_dr_file(REAL_DR)
    W = DR.model()
    consts = [(0.12, 0.187, 4.07, 0.82), (0.3, 0.5, 0.0, 0.0), (0.5, 0.25, 2.0, 0.0), (1.0, 1.0, 0.0, 1.5), (0.0, 0.2, 4.07, 0.82),
              (-0.1, 0.2, 4.07, 0.82), (0.12, -0.2, -4.07, 0.82), (0.001, 0.999, -1.0, -1.0)]
    cases = list(dr_cases(args, max(40, args.dr_positions // 6), seed=13))
    for cs in consts:
        DR.W_HI, DR.W_LO, DR.SUIT_BH, DR.SUIT_BL = cs
        rs.dr_set_consts(*cs)
        chkc('constants', lambda: (DR.W_HI, DR.W_LO, DR.SUIT_BH, DR.SUIT_BL), lambda: rs.dr_consts(), nontrivial=lambda v: True)
        for board, w, seat, decl, trump, trick, info, rng2 in cases:
            recs = DR.records(board, seat, decl, trump, trick)
            if not recs:
                continue
            prem = hand_codes(board, seat.partner())
            alts = alt_layouts(rng2, board, info, seat, prem, 4) + [prem]
            for rem in alts:
                chkc('layout_logw(consts)', lambda: DR.layout_logw(recs, rem, 'biq', 'biq', 0.9), lambda: rs.dr_layout_logw(recs, rem, 'biq', 'biq', 0.9))
            chkc('weights(consts)', lambda: DR.weights(recs, alts, 'biq', 'biq', 1.0), lambda: rs.dr_weights(recs, alts, 'biq', 'biq', 1.0))
    DR.W_HI, DR.W_LO, DR.SUIT_BH, DR.SUIT_BL = consts[0]
    rs.dr_set_consts(*consts[0])
    for a in (0.0, 0.5, 1.0, 2.5):
        DR.CFG['alpha'] = a
        rs.dr_set_cfg(None, a)
        chkc('CFG', lambda: (DR.CFG['mode'], DR.CFG['alpha']), lambda: rs.dr_cfg(), nontrivial=lambda v: True)
    DR.CFG['alpha'] = 1.0
    rs.dr_set_cfg(None, 1.0)
    for ov in (None, ['biq', 'rival', 'refprog', 'other'], ['BIQ', 'Rival', ' x ', 'OTHER'], ['a', 'b'], ['a']):
        LI.set_seat_types(ov)
        rs.li_set_seat_types(ov)
        for s in range(4):
            chkc('partner_type', lambda: DR.partner_type(Seat(s)), lambda: rs.dr_partner_type(s), nontrivial=lambda v: True)
    LI.set_seat_types(None)
    rs.li_set_seat_types(None)

def st_snapshot_py():
    t = ST._TRUST
    by = sorted(((k, (v['pressure'], v['disabled'], v['total'], v['hands'], v['C'], v['n'])) for k, v in ST._DISC_BY.items()))
    return {'trust': (t.pressure, t.disabled, t.total_mis, t.hands), 'last': list(t.last_mis),
            'disc': (ST._DISC['pressure'], ST._DISC['disabled'], ST._DISC['total'], ST._DISC['hands']), 'by': by,
            'flag': ST.status_flag(), 'active': ST.reading_active()}


def st_snapshot_rs():
    return {'trust': rs.st_trust_state(), 'last': rs.st_last_mis(),
            'disc': rs.st_disc_state(), 'by': sorted(((tuple(k), v) for k, v in rs.st_disc_by_state())),
            'flag': rs.st_status_flag(), 'active': rs.st_reading_active()}


def sig_sequences(args, n_seq, length, seed):
    rng = random.Random(seed)
    pool = []
    for board, info in positions(args, True, seed, min_played=20):
        decl = board.contract.declarer
        trump = None if board.contract.suit == Suit.NOTRUMP else board.contract.suit
        for seat in (decl.next(), decl.next().partner()):
            recs = SR.read(board, seat, decl, trump)
            partner = seat.partner()
            rem = {c.code52() for c in board.hands[partner].cards}
            pool.append((recs, rem if rng.random() < .5 else set()))
            if len(pool) >= n_seq * length:
                break
        if len(pool) >= n_seq * length:
            break
    rng.shuffle(pool)
    clean = [p for p in pool if not SR.mis_signals(p[0], p[1])]
    dirty = [p for p in pool if SR.mis_signals(p[0], p[1])]
    for i in range(n_seq):
        bias = rng.random()
        seq = []
        for _ in range(length):
            src = dirty if (rng.random() < bias and dirty) else (clean or pool)
            seq.append(rng.choice(src))
        yield seq


def part_st_signals(args):
    logs_py, logs_rs = [], []
    levels = defaultdict(int)
    for seq in sig_sequences(args, args.st_sequences, 12, 3):
        use_cb = random.random() < .7
        logs_py.clear()
        logs_rs.clear()
        ST.reset(logs_py.append if use_cb else None)
        rs.st_reset(logs_rs.append if use_cb else None)
        chkc('st snapshot(reset)', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
        for recs, rem in seq:
            v = chkc('review_hand', lambda: ST.review_hand(recs, set(rem)), lambda: rs.st_review_hand(recs, set(rem)),
                     nontrivial=lambda v: True)
            if v:
                levels[v[0]] += 1
            chkc('st snapshot', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
            chkc('on_message log', lambda: list(logs_py), lambda: list(logs_rs), nontrivial=lambda v: True)
            chkc('last_mis_signals', lambda: ST.last_mis_signals(), lambda: rs.st_last_mis())
        if random.random() < .3:
            ST.reset(None)
            rs.st_reset(None)
            chkc('st snapshot(reset)', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
    print('review_hand levels reached:', dict(levels))
    for lv in ('TRUSTING', 'COMPLAIN', 'WARN', 'DISABLED'):
        if not levels[lv]:
            print(f'NOT REACHED: level {lv}')
            ST_.bad['level ' + lv] += 1
    bad = [{'trick': 0, 'suit': 0, 'attitude': True, 'card52': 5, 'played': {}, 'before': [], 'trump': None, 'lead': 0, 'seen': set(), 'dummy_known': False}]
    ST.reset(None)
    rs.st_reset(None)
    chkc('review_hand(clean)', lambda: ST.review_hand([], set()), lambda: rs.st_review_hand([], set()), nontrivial=lambda v: True)
    ST.reset(None)
    rs.st_reset(None)
    chkc('review_hand(one record)', lambda: ST.review_hand(bad, {1, 2, 3}), lambda: rs.st_review_hand(bad, {1, 2, 3}), nontrivial=lambda v: True)


def part_st_discards(args):
    rng = random.Random(91)
    files = {'real': REAL_DR, 'missing': os.path.join(TMP, 'nofile.npz')}
    cases = list(dr_cases(args, args.st_discard_positions, seed=17))
    modes = ['emitter', 'model', 'auto', 'weird']
    for fname, f in files.items():
        set_dr_file(f)
        for mode in modes:
            for (k, h) in ((0.3, 6.0), (0.0, 0.5), (1.5, 3.0)):
                ST.DISC_TRUST['mode'], ST.DISC_TRUST['k'], ST.DISC_TRUST['h'] = mode, k, h
                rs.st_set_disc_trust(mode, k, h)
                chkc('DISC_TRUST', lambda: (ST.DISC_TRUST['mode'], ST.DISC_TRUST['k'], ST.DISC_TRUST['h']), lambda: rs.st_disc_trust(), nontrivial=lambda v: True)
                for pt in (None, 'biq', 'refprog', 'rival', 'other'):
                    chkc('trust_method', lambda: ST.trust_method(pt), lambda: rs.st_trust_method(pt), nontrivial=lambda v: True)
                ST.reset(None)
                rs.st_reset(None)
                for ci, (board, w, seat, decl, trump, trick, info, rng2) in enumerate(cases):
                    if ci % 3 != (len(mode) + len(fname)) % 3:
                        continue
                    partner = seat.partner()
                    recs = DR.records(board, seat, decl, trump, trick)
                    prem = hand_codes(board, partner)
                    rem = rng.choice([prem, [], alt_layouts(rng2, board, info, seat, prem, 1)[0] if prem else []])
                    pt = rng.choice(['biq', 'refprog', 'rival', 'other'])
                    which = rng.choice(['partner', 'partner', 'partner', 'discards'])
                    if which == 'discards':
                        chkc('review_discards', lambda: ST.review_discards(recs, set(rem)), lambda: rs.st_review_discards(recs, rem))
                    else:
                        before = ST_.bad['review_partner_discards']
                        chkc('review_partner_discards', lambda: ST.review_partner_discards(recs, set(rem), partner, pt),
                             lambda: rs.st_review_partner_discards(recs, rem, int(partner), pt), nontrivial=lambda v: True)
                        if ST_.bad['review_partner_discards'] != before and ST_.shown['ctx'] < 4:
                            ST_.shown['ctx'] += 1
                            print('   context:', fname, mode, k, h, pt, 'records', len(recs), 'rem', len(rem), 'trust_method', ST.trust_method(pt),
                                  'weights', DR.trust_weights(pt) is not None, rs.dr_trust_weights(pt) is not None)
                    chkc('st snapshot(disc)', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
                    if ST._DISC['disabled']:
                        REACH['emitter state disabled'] += 1
                    if any(v['disabled'] for v in ST._DISC_BY.values()):
                        REACH['per-partner emitter disabled'] += 1
                    if any(v['C'] >= ST.DISC_TRUST['h'] for v in ST._DISC_BY.values()):
                        REACH['model CUSUM over H'] += 1
                    if any(v['C'] > 0 for v in ST._DISC_BY.values()):
                        REACH['model CUSUM > 0'] += 1
                    for q in (None, partner):
                        for qt in (None, 'biq', 'refprog', 'rival', 'other'):
                            chkc('discard_reading_active', lambda: ST.discard_reading_active(q, qt),
                                 lambda: rs.st_discard_reading_active(None if q is None else int(q), qt), nontrivial=lambda v: True)
                for rmode in ('off', 'biq', 'model', 'both', 'biqfit'):
                    DR.CFG['mode'] = rmode
                    rs.dr_set_cfg(rmode, None)
                    for ov in (None, ['biq'] * 4, ['refprog'] * 4, ['rival'] * 4, ['other'] * 4, ['biq', 'refprog', 'rival', 'other']):
                        LI.set_seat_types(ov)
                        rs.li_set_seat_types(ov)
                        for (board, w, seat, decl, trump, trick, info, rng2) in cases[:6]:
                            for measure in (False, True):
                                chkc('review_board', lambda: ST.review_board(board, seat, decl, trump, measure),
                                     lambda: rs.st_review_board(w, int(seat), int(decl), None if trump is None else int(trump), measure))
                                chkc('st snapshot(board)', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
                DR.CFG['mode'] = 'off'
                rs.dr_set_cfg('off', None)
                LI.set_seat_types(None)
                rs.li_set_seat_types(None)
    def synth_rec(kind):
        while True:
            hand = sorted(rng.sample(range(52), 13))
            card = rng.choice(hand)
            ap, ok, _ = DR.emitter_rank(hand, card, None)
            if ap and (ok == (kind == 'clean')):
                pub = {'pl_suits': set(), 'dummy_len': [3, 3, 3, 4], 'opp_suits': set()}
                led = rng.choice([s for s in range(4) if s != card // 13])
                lc = rng.choice([c for c in range(led * 13, led * 13 + 13) if c not in hand])
                return hand, {'t': 0, 'card': card, 'led': led, 'trump': None, 'before': [lc], 'after': [], 'pub': pub}
    set_dr_file(REAL_DR)
    for mode in ('emitter', 'auto', 'model'):
        ST.DISC_TRUST['mode'] = mode
        rs.st_set_disc_trust(mode, None, None)
        ST.reset(None)
        rs.st_reset(None)
        for step in range(60):
            kind = 'miss' if (step % 20) < 11 else 'clean'
            hand, rec = synth_rec(kind)
            recs = [rec] if rng.random() < .9 else []
            partner, pt = rng.choice([(0, 'biq')] * 5 + [(2, 'refprog'), (1, 'rival'), (3, 'other'), (0, 'refprog')])
            chkc('review_partner_discards(synth)', lambda: ST.review_partner_discards(recs, set(hand), Seat(partner), pt),
                 lambda: rs.st_review_partner_discards(recs, hand, partner, pt), nontrivial=lambda v: True)
            chkc('review_discards(synth)', lambda: ST.review_discards(recs, set(hand)), lambda: rs.st_review_discards(recs, hand), nontrivial=lambda v: True)
            chkc('st snapshot(synth)', st_snapshot_py, st_snapshot_rs, nontrivial=lambda v: True)
            if ST._DISC['disabled']:
                REACH['emitter state disabled'] += 1
            if any(v['disabled'] for v in ST._DISC_BY.values()):
                REACH['per-partner emitter disabled'] += 1
            for q in (None, partner):
                for qt in (None, 'biq', 'refprog', 'rival', 'other'):
                    chkc('discard_reading_active(synth)', lambda: ST.discard_reading_active(None if q is None else Seat(q), qt),
                         lambda: rs.st_discard_reading_active(q, qt), nontrivial=lambda v: True)
    ST.DISC_TRUST['mode'], ST.DISC_TRUST['k'], ST.DISC_TRUST['h'] = 'auto', 0.3, 6.0
    rs.st_set_disc_trust('auto', 0.3, 6.0)
    set_dr_file(REAL_DR)

def startup_check():
    assert rs.li_dir() == str(LI.DIR), (rs.li_dir(), str(LI.DIR))
    assert rs.li_available() == LI.available(), 'available'
    assert rs.li_runtime_seat_types() == LI.runtime_seat_types(), 'seats'
    assert rs.li_seat_types() == LI.seat_types(), 'seat_types'
    c = rs.dr_cfg()
    same = lambda a, b: (a == b) or (isinstance(a, float) and math.isnan(a) and math.isnan(b))
    assert c[0] == DR.CFG['mode'] and same(c[1], DR.CFG['alpha']), (c, DR.CFG)
    assert all(same(a, b) for a, b in zip(rs.dr_consts(), (DR.W_HI, DR.W_LO, DR.SUIT_BH, DR.SUIT_BL))), (rs.dr_consts(), DR.W_HI)
    d = rs.st_disc_trust()
    assert d[0] == ST.DISC_TRUST['mode'] and same(d[1], ST.DISC_TRUST['k']) and same(d[2], ST.DISC_TRUST['h']), (d, ST.DISC_TRUST)
    m = DR.model()
    r = rs.dr_model()
    assert (m is None) == (r is None), 'disc model availability'
    if m is not None:
        assert list(m) == [k for k, _ in r] and all(np.array_equal(m[k], v) for k, v in r), 'disc model weights'
    for pt in ('biq', 'refprog', 'rival', 'other'):
        assert DR.reader_for(pt) == rs.dr_reader_for(pt, None), ('reader_for', pt)
        assert ST.trust_method(pt) == rs.st_trust_method(pt), ('trust_method', pt)
    print('startup ok')


def part_env(args):
    import subprocess
    real_li, real_dr = REAL_LI, REAL_DR
    envs = [
        {},
        {'BIQ_READ_DISCARDS': ' Both ', 'BIQ_READ_DISC_ALPHA': '0.5'},
        {'BIQ_READ_DISCARDS': 'biqfit', 'BIQ_DISC_TRUST': ' Model '},
        {'BIQ_READ_DISCARDS': '', 'BIQ_DISC_TRUST': '', 'BIQ_DISC_TRUST_K': '', 'BIQ_DISC_TRUST_H': ''},
        {'BIQ_READ_DISC_ALPHA': 'abc', 'BIQ_READ_DISC_W_HI': '1_0', 'BIQ_READ_DISC_W_LO': ' 2.5 ', 'BIQ_READ_DISC_SUIT_BH': 'inf',
         'BIQ_READ_DISC_SUIT_BL': '-nan'},
        {'BIQ_READ_DISC_W_HI': '1e-1', 'BIQ_READ_DISC_W_LO': '0x10', 'BIQ_READ_DISC_SUIT_BH': '1__0', 'BIQ_READ_DISC_SUIT_BL': '.5',
         'BIQ_DISC_TRUST_K': '1,5', 'BIQ_DISC_TRUST_H': '2.5e0'},
        {'BIQ_READ_DISC_W_HI': '+3', 'BIQ_READ_DISC_W_LO': '-', 'BIQ_READ_DISC_SUIT_BH': '1.', 'BIQ_READ_DISC_SUIT_BL': 'Infinity',
         'BIQ_DISC_TRUST_K': '_1', 'BIQ_DISC_TRUST_H': '1_'},
        {'BIQ_LEARNED_INFER_DIR': os.path.join(TMP, 'nowhere'), 'BIQ_DISC_MODEL_FILE': os.path.join(TMP, 'nowhere.npz')},
        {'BIQ_LEARNED_INFER_SEATS': 'N=biq,E=rival', 'BIQ_DISC_TRUST': 'emitter', 'BIQ_READ_DISCARDS': 'model'},
        {'BIQ_LEARNED_INFER_SEATS': 'S=Biq, W=refprog', 'BIQ_DISC_TRUST': 'auto', 'BIQ_READ_DISCARDS': 'biq'},
        {'BIQ_LEARNED_INFER_DIR': real_li, 'BIQ_DISC_MODEL_FILE': real_dr, 'BIQ_READ_DISCARDS': 'model', 'BIQ_LEARNED_INFER_SEATS': 'N=refprog,E=rival,S=refprog,W=rival'},
    ]
    for i, e in enumerate(envs):
        env = dict(os.environ)
        for k in [k for k in env if k.startswith('BIQ_') and k != 'BIQ_RS_FIXES']:
            del env[k]
        env.update(e)
        ST_.n['startup state'] += 1
        pr = subprocess.run([sys.executable, os.path.abspath(__file__), '--startup-only'], env=env, capture_output=True, text=True)
        if pr.returncode != 0 or 'startup ok' not in pr.stdout:
            ST_.bad['startup state'] += 1
            print('MISMATCH startup state', e, '\n', pr.stdout[-300:], pr.stderr[-600:])
        else:
            ST_.nontriv['startup state'] += 1

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=250)
    ap.add_argument('--seeds', default='3,4')
    ap.add_argument('--parts', default=','.join(PARTS))
    ap.add_argument('--corpus-dir', default=os.path.join(HERE, '..', 'corpus', 'bid'))
    ap.add_argument('--tol', type=float, default=1e-4)
    ap.add_argument('--dr-positions', type=int, default=3000)
    ap.add_argument('--st-sequences', type=int, default=300)
    ap.add_argument('--st-discard-positions', type=int, default=300)
    ap.add_argument('--startup-only', action='store_true')
    args = ap.parse_args()
    args_tol_holder[0] = args.tol
    if args.startup_only:
        startup_check()
        return
    assert rs.li_dir() == str(LI.DIR), (rs.li_dir(), str(LI.DIR))
    assert rs.dr_cfg() == (DR.CFG['mode'], DR.CFG['alpha']), (rs.dr_cfg(), DR.CFG)
    assert rs.dr_consts() == (DR.W_HI, DR.W_LO, DR.SUIT_BH, DR.SUIT_BL)
    assert rs.st_disc_trust() == (ST.DISC_TRUST['mode'], ST.DISC_TRUST['k'], ST.DISC_TRUST['h'])
    for p in args.parts.split(','):
        t0 = time.time()
        print(f'--- {p}')
        globals()['part_' + p](args)
        print(f'    {time.time() - t0:.1f}s')
    if LOGDIFF['cells']:
        print(f"logratio_tables vs numpy: {int(LOGDIFF['ne'])} of {int(LOGDIFF['cells'])} cells differ in the last bits, worst absolute difference {LOGDIFF['worst']:.3g}")
    if REACH:
        print('discard-trust states reached:', dict(REACH))
    ok = ST_.report(allow_trivial=('predict(missing)', 'model_logp(w=None)', 'weights(no layouts)'))
    sys.exit(0 if ok and not sum(ST_.bad.values()) else 1)


if __name__ == '__main__':
    main()
