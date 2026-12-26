#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import math
import os
import random
import struct
import sys
import tempfile
from collections import defaultdict

os.environ['BIQ_RS_FIXES'] = '0'
os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
os.environ.setdefault('BIQ_BID_SIM', '1')
os.environ.setdefault('BIQ_REASON_TEXT', '0')
TMP = tempfile.mkdtemp(prefix='diff_play_e_', dir=os.environ.get('TMPDIR'))
EMPTY = os.path.join(TMP, 'empty')
PLAYDIR = os.path.join(TMP, 'play')
os.makedirs(EMPTY)
os.makedirs(PLAYDIR)
os.environ['BIQ_LEARNED_INFER_DIR'] = EMPTY
os.environ['BIQ_PLAY_INFER_DIR'] = PLAYDIR
for _v in ('BIQ_LEARNED_INFER', 'BIQ_LEARNED_INFER_SEATS', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'BIQ_LEAD_SIM_SAMPLES',
           'BIQ_LEAD_SAMPLER_STALL', 'BIQ_LEAD_SIM_SIG', 'BIQ_LEAD_SIM_MARGIN', 'BIQ_LEAD_SIM_T', 'BIQ_LEARNED_INFER_ALPHA',
           'BIQ_LEARNED_INFER_CAP', 'BIQ_LEAD_SIM_DIAG'):
    os.environ.pop(_v, None)
REAL_LI = os.path.expanduser('~/sgw/FRI/bridge_data/learned_infer')

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

import numpy as np
import diff_play_a as A
import play_wire as PW
from play_wire import board_to_wire
from backend import biq_rs as rs
from backend import dds as _dds
from backend import (bid_sim, lead_sim as LS, learned_infer as LI, native_lead as NL, partner_model,
                     play_infer as PI, side_systems)
from backend.bidding_systems import get_system
from backend.models import Bid, BoardState, Card, Contract, Seat, Suit, Vulnerability

PARTS = ['pi_pure', 'pi_board', 'pi_ratio', 'pi_model', 'ls_settings', 'ls_learned', 'ls_rules', 'ls_view']
ST_ = A.Stats()
SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
DATA_DIR = str(partner_model._DATA)

def conv(x):
    if isinstance(x, np.ndarray):
        return [conv(y) for y in x.tolist()] if x.ndim else conv(x.item())
    if isinstance(x, np.generic):
        return conv(x.item())
    if isinstance(x, dict):
        return {conv(k): conv(v) for k, v in x.items()}
    if isinstance(x, (list, tuple)):
        return type(x)(conv(y) for y in x)
    return x


def chk(name, py, rsf, nontrivial=None):
    return ST_.check(name, lambda: conv(py()), lambda: conv(rsf()), nontrivial)


def flat(x, out=None):
    out = [] if out is None else out
    if isinstance(x, (list, tuple)):
        for y in x:
            flat(y, out)
    elif isinstance(x, dict):
        for k in sorted(x):
            flat(x[k], out)
    elif isinstance(x, np.ndarray):
        flat(x.tolist(), out)
    else:
        out.append(x)
    return out


WORST = defaultdict(float)


def approx(name, py, rsf, tol=1e-4, nontrivial=None):
    ST_.n[name] += 1
    try:
        p = ('ok', py())
    except Exception as e:
        p = ('exc', type(e).__name__)
    try:
        r = ('ok', rsf())
    except Exception as e:
        r = ('exc', type(e).__name__)
    if p[0] == 'exc' and r[0] == 'exc':
        ST_.exc[name] += 1
        return None
    bad = p[0] != r[0]
    if not bad and p[1] is None:
        bad = r[1] is not None
    elif not bad and r[1] is None:
        bad = True
    if not bad and p[1] is not None:
        a, b = flat(p[1]), flat(r[1])
        if len(a) != len(b):
            bad = True
        else:
            for x, y in zip(a, b):
                if isinstance(x, (int, float)) and isinstance(y, (int, float)) and not isinstance(x, bool):
                    if x == y or (math.isnan(x) and math.isnan(y)):
                        continue
                    d = abs(x - y) / max(1.0, abs(x))
                    WORST[name] = max(WORST[name], d if math.isfinite(d) else 1e9)
                    if not d <= tol:
                        bad = True
                elif x != y:
                    bad = True
    if bad:
        ST_.bad[name] += 1
        if ST_.shown[name] < 4:
            ST_.shown[name] += 1
            print(f'MISMATCH {name}:\n   python {str(p)[:400]}\n   rust   {str(r)[:400]}')
        return None
    v = p[1]
    ok = nontrivial(v) if nontrivial else v is not None
    if ok:
        ST_.nontriv[name] += 1
    return v


def bits(x):
    return str(struct.unpack('<Q', struct.pack('<d', x))[0])


def corpus_dir(args):
    if args.corpus_dir:
        return args.corpus_dir
    cand = [os.path.join(HERE, '..', 'corpus', 'bid')]
    marker = os.sep + '.agent-notes' + os.sep + 'worktrees' + os.sep
    if marker in HERE:
        cand.append(os.path.join(HERE.split(marker)[0], 'rust', 'corpus', 'bid'))
    return next((c for c in cand if os.path.isdir(c)), cand[0])


def corpus(args):
    paths = A.corpus_files(corpus_dir(args), args.seeds)
    assert len(paths) == 6 * len(args.seeds), paths
    return paths


def mid_positions(args, per_file, seed, min_played=0, rand_contract=False):
    if rand_contract:
        yield from A.gen_positions(corpus(args), per_file, seed, min_played, True)
    else:
        for b, i in PW.play_positions(corpus(args), per_file=per_file, seed=seed, min_played=min_played):
            yield b, i


def opening_positions(args, per_file, seed, rand_contract=False):
    rng = random.Random(seed)
    for path in corpus(args):
        for rec in PW.records(path, per_file):
            board = BoardState.from_pbn_deal(rec['pbn'], rec['board'])
            board.dealer, board.vulnerability = Seat.from_char(rec['dealer']), Vulnerability(rec['vul'])
            board.auction = []
            for call, alert, expl, reason in rec['calls']:
                if call == 'ERR':
                    break
                b = Bid.from_str(call)
                b.alert, b.explanation, b.rule_reason = alert, expl, reason
                board.auction.append(b)
            board.contract = PW.contract_of(board.auction, board.dealer)
            if rand_contract:
                board.contract = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(5)), doubled=rng.random() < .2,
                                          redoubled=rng.random() < .05, declarer=Seat(rng.randrange(4)))
            if board.contract is None:
                continue
            board.current_trick = None
            yield board, board.contract.declarer.next()


def pieces(board, seat, cur):
    c = board.contract
    declarer = int(c.declarer.value)
    v = int(seat.value)
    tl = [(int(t.leader.value), [x.code52() for x in t.cards]) for t in board.tricks]
    if cur:
        tl.append(((v - len(cur)) % 4, [x.code52() for x in cur]))
    return declarer, v, tl


def cur_of(board):
    return list(board.current_trick.cards) if board.current_trick is not None else []


def set_pi_dir(d):
    PI.DIR = type(PI.DIR)(d)
    PI._TRIED = False
    PI._MODEL = None
    rs.pi_reset(str(d))


def set_li_dir(d):
    LI.DIR = type(LI.DIR)(d)
    LI._TRIED = False
    LI._MODEL = None
    rs.li_reset(str(d))

def part_pi_pure(positions, rng, args):
    c = json.loads(rs.pi_consts())
    chk('constants', lambda: [PI.N_FEAT, PI.N_OUT, PI.N_HEADS, PI.HONOURS, PI.HON_CARDS, [list(g) for g in PI.GROUP_OFF], PI.GROUPS,
                              PI.MASK, PI.BASE_FLOOR,
                              [PI.OFF_PLAYED, PI.OFF_POS, PI.OFF_WHEN, PI.OFF_LED, PI.OFF_WON, PI.OFF_SHOW, PI.OFF_SEQ, PI.OFF_DISC,
                               PI.OFF_NTR, PI.OFF_NCUR, PI.OFF_DUMMY, PI.OFF_DUMLEN, PI.OFF_DECL, PI.OFF_CONTRACT]],
        lambda: [c['N_FEAT'], c['N_OUT'], c['N_HEADS'], c['HONOURS'], c['HON_CARDS'], c['GROUP_OFF'], c['GROUPS'], c['MASK'],
                 c['BASE_FLOOR'], c['OFFS']], lambda v: True)
    for t in range(-2, 16):
        chk('_bucket', lambda: PI._bucket(t), lambda: rs.pi_bucket(t))
    for _ in range(6000):
        cards = rng.sample(range(52), 4)
        leader, trump = rng.randrange(4), rng.choice([None, 0, 1, 2, 3])
        chk('_trick_winner', lambda: PI._trick_winner(leader, cards, trump), lambda: rs.pi_trick_winner(leader, cards, trump),
            lambda v: True)
    n = 0
    for board, info in positions:
        orig = info['original_hands']
        cur = cur_of(board)
        declarer = int(board.contract.declarer.value)
        dummy = (declarer + 2) % 4
        for seat in Seat:
            v = int(seat)
            d, v, tl = pieces(board, seat, cur)
            played = [x for _, cs in tl for x in cs]
            mine = [x.code52() for x in orig[seat].cards]
            dum = [x.code52() for x in orig[Seat(dummy)].cards]
            declc = [x.code52() for x in orig[Seat(declarer)].cards]
            calls = [LI.call_code(b) for b in board.auction]
            types = [rng.choice(LI.TYPES) for _ in range(4)]
            syss = [rng.choice(LI.SYSTEMS + [None]) for _ in range(4)]
            ct = (board.contract.level, int(board.contract.suit),
                  2 if board.contract.redoubled else (1 if board.contract.doubled else 0))
            vn, ve = rng.random() < .5, rng.random() < .5
            chk('features', lambda: PI.features(calls, int(board.dealer), v, vn, ve, mine, d, dum, tl, types, syss, ct),
                lambda: rs.pi_features(calls, int(board.dealer), v, vn, ve, mine, d, dum, tl, types, syss, ct))
            chk('targets', lambda: PI.targets(declc, mine, dum, played), lambda: rs.pi_targets(declc, mine, dum, played))
            ss = chk('split_state', lambda: PI.split_state(v, d, mine, dum, tl), lambda: rs.pi_split_state(v, d, mine, dum, tl))
            if ss is not None:
                fixed_d, fixed_p, free, need_d, played_d = PI.split_state(v, d, mine, dum, tl)
                chk('uniform_tables', lambda: (lambda u: [u['len'].ravel().tolist(), u['hcp'].tolist(), u['p_decl']])(
                    PI.uniform_tables(fixed_d, free, need_d, played_d)),
                    lambda: list(rs.pi_uniform_tables(fixed_d, free, need_d, played_d)))
            chk('base_vector', lambda: PI.base_vector(v, d, mine, dum, tl), lambda: rs.pi_base_vector(v, d, mine, dum, tl))
        n += 1
    for _ in range(6000):
        deck = list(range(52))
        rng.shuffle(deck)
        ntr = rng.choice([0, 1, 2, 3, 5, 8, 12, 13])
        tl = []
        pos = 0
        for t in range(ntr):
            k = 4 if t < ntr - 1 else rng.choice([1, 2, 3, 4])
            tl.append((rng.randrange(4), deck[pos:pos + k]))
            pos += k
        v, d = rng.randrange(4), rng.randrange(4)
        mine, dum = deck[pos:pos + 13], deck[pos + 13:pos + 26]
        calls = [rng.choice([0, 0, 0, 1, 2] + list(range(3, 38))) for _ in range(rng.choice([0, 3, 4, 8, 12]))]
        types = [rng.choice(LI.TYPES) for _ in range(4)]
        syss = [rng.choice(LI.SYSTEMS + [None]) for _ in range(4)]
        ct = (rng.randint(1, 7), rng.randrange(5), rng.randrange(3))
        rd = rng.randrange(4)
        chk('features', lambda: PI.features(calls, rd, v, True, False, mine, d, dum, tl, types, syss, ct),
            lambda: rs.pi_features(calls, rd, v, True, False, mine, d, dum, tl, types, syss, ct))
        decl = rng.sample(range(52), rng.choice([13, 13, 5, 0]))
        chk('targets', lambda: PI.targets(decl, mine, dum, [x for _, cs in tl for x in cs]),
            lambda: rs.pi_targets(decl, mine, dum, [x for _, cs in tl for x in cs]))
        chk('split_state', lambda: PI.split_state(v, d, mine, dum, tl), lambda: rs.pi_split_state(v, d, mine, dum, tl))
        chk('base_vector', lambda: PI.base_vector(v, d, mine, dum, tl), lambda: rs.pi_base_vector(v, d, mine, dum, tl))
    for _ in range(3000):
        cards = rng.sample(range(52), 52)
        nfix, nfree = rng.choice([(0, 26), (3, 20), (6, 13), (0, 10), (5, 5), (0, 0), (13, 4), (2, 26)]), None
        fixed_d, free = cards[:nfix[0]], cards[nfix[0]:nfix[0] + nfix[1]]
        played_d = cards[40:40 + rng.choice([0, 1, 3, 6])]
        need_d = rng.choice([13 - len(played_d) - len(fixed_d), rng.randrange(-1, len(free) + 2), len(free) // 2])
        chk('uniform_tables', lambda: (lambda u: [u['len'].ravel().tolist(), u['hcp'].tolist(), u['p_decl']])(
            PI.uniform_tables(fixed_d, free, need_d, played_d)),
            lambda: list(rs.pi_uniform_tables(fixed_d, free, need_d, played_d)))

def part_pi_board(positions, rng, args):
    set_pi_dir(EMPTY)
    positions = list(positions)
    li_states = [None, ['biq', 'biq', 'biq', 'biq'], ['rival', 'refprog', 'biq', 'other'], ['other', 'rival', 'rival', 'biq'], ['biq', 'biq']]
    sys_states = [None, 'TwoOverOne', 'Precision90M']
    for si, (lt, sysn) in enumerate([(a, b) for a in li_states for b in sys_states]):
        LI.set_seat_types(lt)
        rs.li_set_seat_types(lt)
        for name in (None,) + ((sysn,) if sysn else ()):
            pass
        bid_sim.set_play_system(sysn)
        rs.sim_setting('set_play_system', json.dumps([sysn]), SYSTEMS_DIR)
        sides = [None, ('SAYC', 'Precision90M')][si % 2]
        side_systems.set_sides(*(sides or (None, None)))
        rs.sim_setting('set_sides', json.dumps(list(sides or (None, None))), SYSTEMS_DIR)
        for board, info in positions[si::len(li_states) * len(sys_states)][:60]:
            w = board_to_wire(board)
            cur = cur_of(board)
            for seat in Seat:
                curc = [x.code52() for x in cur]
                chk('board_view', lambda: (lambda r: None if r is None else (r[0], r[1], r[2], r[3].tolist()))(PI.board_view(board, seat, cur)),
                    lambda: (lambda r: None if r is None else list(r))(rs.pi_board_view(w, int(seat), curc, SYSTEMS_DIR)))
                chk('tables (no model)', lambda: PI.tables(board, seat, cur), lambda: rs.pi_tables(w, int(seat), curc, SYSTEMS_DIR),
                    lambda v: True)
    LI.set_seat_types(None)
    rs.li_set_seat_types(None)
    bid_sim.set_play_system(None)
    rs.sim_setting('set_play_system', json.dumps([None]), SYSTEMS_DIR)
    side_systems.set_sides(None, None)
    rs.sim_setting('set_sides', json.dumps([None, None]), SYSTEMS_DIR)
    for board, info in positions[:400]:
        w = board_to_wire(board)
        for seat in Seat:
            for cur in ([], cur_of(board)):
                curc = [x.code52() for x in cur]
                chk('board_view', lambda: (lambda r: None if r is None else (r[0], r[1], r[2], r[3].tolist()))(PI.board_view(board, seat, cur)),
                    lambda: (lambda r: None if r is None else list(r))(rs.pi_board_view(w, int(seat), curc, SYSTEMS_DIR)))

def rand_logp(rng, n, k, f32):
    a = np.array([[rng.random() ** 3 + 1e-9 for _ in range(k)] for _ in range(n)])
    a = a / a.sum(axis=1, keepdims=True)
    lp = np.log(a)
    return lp.astype(np.float32) if f32 else lp


def ref_ratio_terms(tab, uni, free, eps, lo, hi, w_len, w_hcp, w_hon):
    def mix(lp, lq):
        out = np.zeros(lp.shape)
        fl, fq, fo = lp.ravel(), lq.ravel(), out.ravel()
        for i in range(fl.size):
            q = math.exp(fq[i])
            m = (1 - eps) * math.exp(fl[i]) + eps * q
            r = (math.log(max(m, 1e-300)) - fq[i]) if q > 0 else 0.0
            fo[i] = min(max(r, lo), hi)
        return fo.reshape(lp.shape)
    Lr = w_len * mix(tab['len'], uni['len'])
    Hr = w_hcp * mix(tab['hcp'], uni['hcp'])
    pd = uni['p_decl']
    hw = {}
    if w_hon and 0 < pd < 1:
        for c in free:
            if c in tab['hon']:
                lp_p, lp_d = tab['hon'][c]
                rd = math.log((1 - eps) * math.exp(lp_d) + eps * pd) - math.log(pd)
                rp = math.log((1 - eps) * math.exp(lp_p) + eps * (1 - pd)) - math.log(1 - pd)
                hw[c] = w_hon * (min(hi, max(lo, rd)) - min(hi, max(lo, rp)))
    return Lr, Hr, hw


def part_pi_ratio(positions, rng, args):
    cases = 0
    for board, info in positions:
        orig = info['original_hands']
        cur = cur_of(board)
        declarer = int(board.contract.declarer.value)
        dummy = (declarer + 2) % 4
        for seat in Seat:
            d, v, tl = pieces(board, seat, cur)
            if v in (declarer, dummy):
                continue
            mine = [x.code52() for x in orig[seat].cards]
            dum = [x.code52() for x in orig[Seat(dummy)].cards]
            st = PI.split_state(v, d, mine, dum, tl)
            if st is None:
                continue
            fixed_d, fixed_p, free, need_d, played_d = st
            uni = PI.uniform_tables(fixed_d, free, need_d, played_d)
            unit = (uni['len'].ravel().tolist(), uni['hcp'].tolist(), uni['p_decl'])
            for f32 in (False, True):
                tl4 = rand_logp(rng, 4, 14, f32)
                th = rand_logp(rng, 1, 38, f32)[0]
                hon = {}
                for c in PI.HON_CARDS:
                    x = rng.random() * .98 + .01
                    a2, b2 = np.log(np.array([x, 1 - x])).astype(np.float32)
                    hon[c] = (float(a2), float(b2))
                tab = {'len': tl4, 'hcp': th, 'hon': hon}
                rt = (tl4.ravel().astype(float).tolist(), th.astype(float).tolist(), [(c, a, b) for c, (a, b) in hon.items()], f32)
                eps, lo, hi = rng.choice([(0.02, -8.0, 6.0)] * 3 + [(0.0, -8.0, 6.0), (0.5, -2.0, 2.0), (1.0, -8.0, 6.0), (0.05, -3.0, 1.0)])
                wl, wh, wo = rng.choice([(1.0, 1.0, 1.0)] * 3 + [(0.5, 2.0, 0.0), (0.0, 1.0, 0.7), (1.5, 0.3, 2.0)])
                def rsf():
                    r = rs.pi_ratio_terms(rt, unit, free, eps, lo, hi, wl, wh, wo)
                    return [list(r[0]), list(r[1]), [tuple(t) for t in r[2]]]

                def pyf():
                    py = PI.ratio_terms(tab, uni, free, eps, lo, hi, wl, wh, wo)
                    return [py[0].ravel().tolist(), py[1].tolist(), [(c, x) for c, x in py[2].items()]]
                if not f32:
                    ref = ref_ratio_terms(tab, uni, free, eps, lo, hi, wl, wh, wo)
                    chk('ratio_terms (exact vs libm)', lambda: [ref[0].ravel().tolist(), ref[1].tolist(), [(c, x) for c, x in ref[2].items()]],
                        rsf, lambda v: len(v[2]) > 0 or wo == 0)
                approx('ratio_terms (numpy f32)' if f32 else 'ratio_terms (numpy f64)', pyf, rsf, tol=1e-5 if f32 else 1e-12,
                       nontrivial=lambda v: True)
                cases += 1
        if cases > args.ratio_cases:
            break
    uni = PI.uniform_tables([], list(range(26)), 13, [])
    unit = (uni['len'].ravel().tolist(), uni['hcp'].tolist(), uni['p_decl'])
    free = list(range(26))
    for lp_d in (800.0, -2000.0, 0.0):
        hon = {c: (-1.0, lp_d) for c in PI.HON_CARDS}
        tab = {'len': np.zeros((4, 14)), 'hcp': np.zeros(38), 'hon': hon}
        rt = ([0.0] * 56, [0.0] * 38, [(c, -1.0, lp_d) for c in PI.HON_CARDS], False)
        for eps in (0.0, 0.02):
            chk('ratio_terms (edge)', lambda: (lambda r: [r[0].ravel().tolist(), r[1].tolist(), list(r[2].items())])(
                ref_ratio_terms(tab, uni, free, eps, -8.0, 6.0, 1.0, 1.0, 1.0)),
                lambda: (lambda r: [list(r[0]), list(r[1]), [tuple(t) for t in r[2]]])(rs.pi_ratio_terms(rt, unit, free, eps, -8.0, 6.0, 1.0, 1.0, 1.0)),
                lambda v: True)

def write_model(path, rng, layers=2, residual=None, meta='ok', n_in=None, n_out=None, hidden=24, corrupt=False):
    nin = PI.N_FEAT if n_in is None else n_in
    nout = PI.N_OUT if n_out is None else n_out
    nr = np.random.default_rng(rng.randrange(1 << 30))
    sizes = [nin, nout] if layers == 1 else [nin, hidden, nout]
    d = {}
    for i, (a, b) in enumerate(zip(sizes[:-1], sizes[1:])):
        d[f'W{i}'] = (nr.standard_normal((a, b)) * (0.3 if i == 0 else 0.15)).astype(np.float32)
        d[f'b{i}'] = (nr.standard_normal(b) * 0.1).astype(np.float32)
    if meta == 'ok':
        d['meta'] = np.array(json.dumps({} if residual is None else {'residual': residual}))
    elif meta == 'list':
        d['meta'] = np.array(json.dumps([1, 2]))
    elif meta == 'badjson':
        d['meta'] = np.array('{not json')
    np.savez(path, **d)
    if corrupt:
        with open(path, 'wb') as f:
            f.write(b'PK\x03\x04 this is not an npz')


def part_pi_model(positions, rng, args):
    positions = list(positions)
    defenders = []
    for board, info in positions:
        declarer = int(board.contract.declarer.value)
        for seat in Seat:
            if int(seat) not in (declarer, (declarer + 2) % 4) and (board.tricks or board.current_trick):
                defenders.append((board, seat))
    rng.shuffle(defenders)
    states = [('missing', dict(), False),
              ('2-layer', dict(layers=2), True), ('1-layer', dict(layers=1), True),
              ('residual 2-layer', dict(layers=2, residual=True), True), ('residual false', dict(layers=2, residual=False), True),
              ('no meta', dict(layers=2, meta='none'), True), ('meta list', dict(layers=2, meta='list'), True),
              ('meta bad json', dict(layers=2, meta='badjson'), False), ('wrong in', dict(n_in=PI.N_FEAT - 1), False),
              ('wrong out', dict(n_out=PI.N_OUT + 1), False), ('corrupt', dict(corrupt=True), False)]
    for sname, kw, avail in states:
        d = os.path.join(TMP, 'pm_' + sname.replace(' ', '_'))
        os.makedirs(d, exist_ok=True)
        if sname != 'missing':
            write_model(os.path.join(d, 'play_model.npz'), rng, **kw)
        set_pi_dir(d)
        chk('available [' + sname + ']', lambda: PI.available(), lambda: rs.pi_available(), lambda v: True)
        assert PI.available() == avail, (sname, PI.available(), avail)
        chk('DIR', lambda: str(PI.DIR), lambda: rs.pi_dir(), lambda v: True)
        if not avail:
            for board, seat in defenders[:15]:
                chk('tables [' + sname + ']', lambda: PI.tables(board, seat, cur_of(board)),
                    lambda: rs.pi_tables(board_to_wire(board), int(seat), [x.code52() for x in cur_of(board)], SYSTEMS_DIR), lambda v: True)
            continue
        for _ in range(100):
            lg = np.array([rng.gauss(0, 3) for _ in range(PI.N_OUT)], dtype=np.float32)[None, :]
            approx('group_log_softmax', lambda: [g[0] for g in PI.group_log_softmax(lg)], lambda: rs.pi_group_log_softmax(lg[0].astype(float).tolist()),
                   tol=1e-5, nontrivial=lambda v: True)
        n = 0
        for board, seat in defenders[:args.model_positions]:
            cur = cur_of(board)
            curc = [x.code52() for x in cur]
            w = board_to_wire(board)
            bv = PI.board_view(board, seat, cur)
            if bv is not None:
                f, mine, declarer, base = bv
                for use_base in (True, False):
                    approx('predict_features [' + sname + ']',
                           lambda: (lambda p: None if p is None else [p['len'], p['hcp'], p['hon']])(PI.predict_features(f, base if use_base else None)),
                           lambda: (lambda r: None if r is None else [r[0], r[1], r[2]])(rs.pi_predict_features(f, base.tolist() if use_base else None)),
                           tol=1e-4, nontrivial=lambda v: True)

            def py_tables():
                t = PI.tables(board, seat, cur)
                return None if t is None else [t['len'], t['hcp'], [(c, a, b) for c, (a, b) in t['hon'].items()], t['declarer']]
            approx('tables [' + sname + ']', py_tables, lambda: rs.pi_tables(w, int(seat), curc, SYSTEMS_DIR), tol=1e-4,
                   nontrivial=lambda v: True)
            n += 1
        for bad in ([-1], [PI.N_FEAT], [PI.N_FEAT + 5]):
            approx('predict_features (bad index)', lambda: (lambda p: None if p is None else [p['len'], p['hcp'], p['hon']])(PI.predict_features(bad)),
                   lambda: rs.pi_predict_features(bad, None), tol=1e-4, nontrivial=lambda v: True)
    set_pi_dir(EMPTY)

LS_NAMES = {'enabled': 'ENABLED', 'n_samples': 'N_SAMPLES', 'budget': 'BUDGET', 'lead_stall': 'LEAD_STALL', 'sig': 'SIG',
            'sig_margin': 'SIG_MARGIN', 'sig_t': 'SIG_T', 'learned': 'LEARNED', 'learned_alpha': 'LEARNED_ALPHA',
            'learned_cap': 'LEARNED_CAP', 'diag': 'DIAG'}


def ls_set(**kw):
    for k, v in kw.items():
        setattr(LS, LS_NAMES[k], v)
        rs.ls_setting('set', json.dumps([k, v]))


def ls_get_rs():
    return json.loads(rs.ls_setting('get', '[]'))


def last_py():
    L = LS.LAST
    out = {}
    if 'feats' in L:
        out['feats'] = [sorted([int(k), v] for k, v in lay.items()) for lay in L['feats']]
    if 'rule' in L:
        out.update(rule=L['rule'], best=L['best'], gain=bits(L['gain']), t=bits(L['t']), n=L['n'], learned=L['learned'],
                   ess=bits(float(L['ess'])), ess_int=isinstance(L['ess'], int))
    if 'final' in L:
        out['final'] = L['final']
    return out


def last_rs():
    d = json.loads(rs.ls_last())
    if 'feats' in d:
        d['feats'] = [sorted([k, v] for k, v in lay) for lay in d['feats']]
    return d


def ls_reset_all():
    LS.LAST.clear()
    rs.ls_last_clear()
    LS._learned_view = ORIG_VIEW
    rs.ls_inject_view(False, None)
    ls_set(enabled=True, n_samples=48, lead_stall=300, sig=False, sig_margin=0.5, sig_t=2.0, learned='sample', learned_alpha=1.0,
           learned_cap=8.0, diag=False, budget=1e9)


ORIG_VIEW = LS._learned_view


def synth_view(rng, hand_codes):
    prior = LI.prior_tables(hand_codes)
    pred = {}
    for r in (1, 2, 3):
        ln = np.array(prior['len']) * np.exp(np.array([[rng.gauss(0, .5) for _ in range(14)] for _ in range(4)])) + 1e-6
        hc = np.array(prior['hcp']) * np.exp(np.array([rng.gauss(0, .3) for _ in range(38)])) + 1e-6
        ln = (ln / ln.sum(axis=1, keepdims=True)).astype(np.float32)
        hc = (hc / hc.sum()).astype(np.float32)
        pred[r] = {'len': ln, 'hcp': hc}
    tables = LI.logratio_tables(pred, prior)
    return tables


def tabs_list(tables):
    return [(r, np.asarray(L).ravel().tolist(), np.asarray(H).tolist()) for r, (L, H) in tables.items()]


def rule_card_of(board, leader, rng, i):
    hand = board.hands[leader]
    if i % 4 == 3:
        return rng.choice(hand.cards)
    return NL.select_opening_lead(hand, board.contract, board.auction, board.dealer, leader, board.vulnerability).card


def run_lead(name, board, leader, rc, inject=None, system=None, nontriv_any=True):
    w = board_to_wire(board)
    hand = board.hands[leader]
    hc = [x.code52() for x in hand.cards]
    if inject is not None:
        tables = inject[0]
        LS._learned_view = (lambda b, s, h: None) if tables is None else (lambda b, s, h: (tables, hc))
        rs.ls_inject_view(True, None if tables is None else (tabs_list(tables), hc))
    sysname = system
    sysobj = None if system is None else get_system(system)
    r = chk(name, lambda: (lambda x: None if x is None else (x[0].code52(), x[1]))(LS.choose_opening_lead(board, leader, rc, sysobj)),
            lambda: rs.ls_choose(w, int(leader), rc.code52(), sysname, SYSTEMS_DIR, DATA_DIR))
    chk(name + ' LAST', last_py, last_rs, lambda v: True)
    return r


def part_ls_settings(args, rng):
    ls_reset_all()
    got = ls_get_rs()
    chk('settings(env)', lambda: {k: getattr(LS, v) for k, v in LS_NAMES.items() if k != 'budget'},
        lambda: {k: got[k] for k in LS_NAMES if k != 'budget'}, lambda v: True)
    chk('settings(budget)', lambda: LS.BUDGET, lambda: got['budget'], lambda v: True)
    ps = list(opening_positions(args, 2, 21))[:12]
    for on in (False, True, False, True):
        LS.set_enabled(on)
        rs.ls_setting('set_enabled', json.dumps([on]))
        chk('set_enabled', lambda: LS.ENABLED, lambda: ls_get_rs()['enabled'], lambda v: True)
        for board, leader in ps[:4]:
            run_lead('choose (enabled=%s)' % on, board, leader, rule_card_of(board, leader, rng, 0), inject=(synth_view(rng, [x.code52() for x in board.hands[leader].cards]),))
    ls_reset_all()
    for board, leader in ps[:6]:
        b2 = board
        saved = (b2.contract, list(b2.auction))
        rc = rule_card_of(b2, leader, rng, 0)
        b2.contract = None
        run_lead('choose (no contract)', b2, leader, rc)
        b2.contract = saved[0]
        b2.auction = b2.auction[:3]
        run_lead('choose (short auction)', b2, leader, rc)
        b2.auction = saved[1]
        h = b2.hands[leader]
        keep = list(h.cards)
        h.cards = keep[:12]
        run_lead('choose (12 cards)', b2, leader, rc)
        h.cards = keep
    ls_reset_all()


def part_ls_learned(args, rng):
    ls_reset_all()
    ps = list(opening_positions(args, args.lead_per_file, 31)) + list(opening_positions(args, max(1, args.lead_per_file // 2), 33, True))
    rng.shuffle(ps)
    states = [
        ('sample', dict(learned='sample')),
        ('sample alpha .5', dict(learned='sample', learned_alpha=0.5)),
        ('sample n=20', dict(learned='sample', n_samples=20)),
        ('sample n=10 (too few)', dict(learned='sample', n_samples=10)),
        ('sample SIG', dict(learned='sample', sig=True)),
        ('sample SIG tight', dict(learned='sample', sig=True, sig_margin=0.05, sig_t=0.5)),
        ('sample DIAG', dict(learned='sample', diag=True)),
        ('sample LEARNED=Sample ', dict(learned='Sample ')),
    ]
    k = 0
    for sname, kw in states:
        ls_reset_all()
        ls_set(**kw)
        for board, leader in ps[k:k + args.lead_per_state]:
            hc = [x.code52() for x in board.hands[leader].cards]
            run_lead('choose [' + sname + ']', board, leader, rule_card_of(board, leader, rng, k), inject=(synth_view(rng, hc),))
            k += 1
        k = k % max(1, len(ps) - args.lead_per_state)
    ls_reset_all()
    ls_set(learned='sample', n_samples=24)
    for board, leader in ps[:args.rule_per_state]:
        run_lead('choose [view None -> rules]', board, leader, rule_card_of(board, leader, rng, 0), inject=(None,))
    for sname, kw in [('weight', dict(learned='weight', n_samples=24)), ('weight cap 2', dict(learned='weight', n_samples=24, learned_cap=2.0, learned_alpha=0.7)),
                      ('weight DIAG', dict(learned='weight', n_samples=24, diag=True))]:
        ls_reset_all()
        ls_set(**kw)
        for board, leader in ps[:args.rule_per_state]:
            hc = [x.code52() for x in board.hands[leader].cards]
            run_lead('choose [' + sname + ']', board, leader, rule_card_of(board, leader, rng, 0), inject=(synth_view(rng, hc),))
    ls_reset_all()


def part_ls_rules(args, rng):
    ps = list(opening_positions(args, args.lead_per_file, 41))
    rng.shuffle(ps)
    ps = ps[:args.rule_per_state * 8]
    states = [('off', dict(learned='off', n_samples=24)),
              ('sample, no model', dict(learned='sample', n_samples=24)),
              ('off, stall 0', dict(learned='off', n_samples=20, lead_stall=0)),
              ('off, stall 40', dict(learned='off', n_samples=20, lead_stall=40)),
              ('off SIG', dict(learned='off', n_samples=24, sig=True, sig_margin=0.0, sig_t=0.0)),
              ('off DIAG', dict(learned='off', n_samples=24, diag=True))]
    for si, (sname, kw) in enumerate(states):
        ls_reset_all()
        ls_set(**kw)
        for i, (board, leader) in enumerate(ps[si * 3:si * 3 + args.rule_per_state]):
            run_lead('choose [' + sname + ']', board, leader, rule_card_of(board, leader, rng, i))
    ls_reset_all()
    ls_set(learned='off', n_samples=20)
    for i, (board, leader) in enumerate(ps[:args.rule_per_state]):
        for sysn in ('SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol'):
            run_lead('choose [system=%s]' % sysn, board, leader, rule_card_of(board, leader, rng, i), system=sysn)
    for psys in ('TwoOverOne', 'StandardFrench'):
        bid_sim.set_play_system(psys)
        rs.sim_setting('set_play_system', json.dumps([psys]), SYSTEMS_DIR)
        for i, (board, leader) in enumerate(ps[:args.rule_per_state]):
            run_lead('choose [play system=%s]' % psys, board, leader, rule_card_of(board, leader, rng, i))
    bid_sim.set_play_system(None)
    rs.sim_setting('set_play_system', json.dumps([None]), SYSTEMS_DIR)
    side_systems.set_sides('Precision90M', 'SAYC')
    rs.sim_setting('set_sides', json.dumps(['Precision90M', 'SAYC']), SYSTEMS_DIR)
    for i, (board, leader) in enumerate(ps[:args.rule_per_state]):
        run_lead('choose [side systems]', board, leader, rule_card_of(board, leader, rng, i))
    side_systems.set_sides(None, None)
    rs.sim_setting('set_sides', json.dumps([None, None]), SYSTEMS_DIR)
    ls_reset_all()


def part_ls_view(args, rng):
    ps = list(opening_positions(args, 6, 51))
    rng.shuffle(ps)
    ps = ps[:args.view_positions]
    ls_reset_all()
    set_li_dir(EMPTY)
    for board, leader in ps[:20]:
        hand = board.hands[leader]
        chk('_learned_view (no model)', lambda: ORIG_VIEW(board, leader, hand),
            lambda: rs.ls_learned_view(board_to_wire(board), int(leader), SYSTEMS_DIR, DATA_DIR))
    ok = os.path.exists(os.path.join(REAL_LI, 'model.npz'))
    if not ok:
        print('NOTE: real model.npz absent; _learned_view with a model not compared')
        return
    set_li_dir(REAL_LI)
    LI.set_seat_types(None)
    for si, (psys, sides) in enumerate([(None, None), ('TwoOverOne', None), (None, ('Precision90M', 'SAYC')), ('SAYC', ('StandardAcol', 'StandardFrench'))]):
        bid_sim.set_play_system(psys)
        rs.sim_setting('set_play_system', json.dumps([psys]), SYSTEMS_DIR)
        side_systems.set_sides(*(sides or (None, None)))
        rs.sim_setting('set_sides', json.dumps(list(sides or (None, None))), SYSTEMS_DIR)
        for board, leader in ps:
            hand = board.hands[leader]

            def py():
                r = ORIG_VIEW(board, leader, hand)
                return None if r is None else [tabs_list(r[0]), r[1]]

            def rr():
                r = rs.ls_learned_view(board_to_wire(board), int(leader), SYSTEMS_DIR, DATA_DIR)
                return None if r is None else [list(r[0]), list(r[1])]
            approx('_learned_view (model)', py, rr, tol=1e-4, nontrivial=lambda v: True)
    bid_sim.set_play_system(None)
    rs.sim_setting('set_play_system', json.dumps([None]), SYSTEMS_DIR)
    side_systems.set_sides(None, None)
    rs.sim_setting('set_sides', json.dumps([None, None]), SYSTEMS_DIR)
    set_li_dir(EMPTY)

def run_parts(parts, args):
    rng = random.Random(777)
    for part in parts:
        print('---', part)
        if part.startswith('ls_'):
            globals()['part_' + part](args, rng)
            continue
        per_file = max(1, args.per_file)

        def stream():
            yield from mid_positions(args, per_file, 3)
            yield from mid_positions(args, max(1, per_file // 2), 5, rand_contract=True)
        if part == 'pi_ratio':
            def stream():
                yield from mid_positions(args, per_file, 9, min_played=4)
                yield from mid_positions(args, per_file, 11, min_played=4, rand_contract=True)
        if part == 'pi_model':
            def stream():
                yield from mid_positions(args, per_file, 13, min_played=3)
                yield from mid_positions(args, per_file, 15, min_played=3, rand_contract=True)
        globals()['part_' + part](stream(), rng, args)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=60, help='mid-play positions per corpus file (pi parts)')
    ap.add_argument('--seeds', default='7,8')
    ap.add_argument('--parts', default=','.join(PARTS))
    ap.add_argument('--corpus-dir', default=None)
    ap.add_argument('--lead-per-file', type=int, default=40, help='opening-lead positions per corpus file')
    ap.add_argument('--lead-per-state', type=int, default=60, help='lead calls per injected-view state')
    ap.add_argument('--rule-per-state', type=int, default=6, help='lead calls per rule-sampler state (the sampler is slow)')
    ap.add_argument('--view-positions', type=int, default=25)
    ap.add_argument('--model-positions', type=int, default=120)
    ap.add_argument('--ratio-cases', type=int, default=3000)
    args = ap.parse_args()
    args.seeds = [int(s) for s in args.seeds.split(',')]
    run_parts(args.parts.split(','), args)
    allow = {'tables (no model)', 'available [missing]', 'DIR', 'constants', 'choose (no contract)', 'choose (short auction)',
             'choose (12 cards)', 'choose (no contract) LAST', 'choose (short auction) LAST', 'choose (12 cards) LAST',
             '_learned_view (no model)', 'ratio_terms (edge)', 'predict_features (bad index)', 'predict_features [meta list]', 'choose (enabled=False)'}
    ok = ST_.report(allow_trivial=allow | {k for k in ST_.n if k.startswith(('tables [', 'available ['))})
    for k, v in sorted(WORST.items()):
        print(f'  largest relative difference {k}: {v:.3g}')
    return 0 if ok else 1


if __name__ == '__main__':
    code = main()
    sys.stdout.flush()
    os._exit(code)
