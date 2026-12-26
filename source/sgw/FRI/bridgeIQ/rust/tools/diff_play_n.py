#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import faulthandler
import collections
import copy
import glob
import json
import os
import random
import struct
import subprocess
import sys
import tempfile
import time

faulthandler.dump_traceback_later(240, repeat=True, file=sys.stderr)
os.environ['BIQ_RS_FIXES'] = '0'
os.environ['BIQ_AMU_BUDGET'] = '1e9'
os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM'] = '0'
os.environ['BIQ_LEAD_SIM_SAMPLES'] = '24'
os.environ.setdefault('BIQ_REASON_TEXT', '0')
TMP = tempfile.mkdtemp(prefix='diff_play_n_', dir=os.environ.get('TMPDIR'))
EMPTY = os.path.join(TMP, 'empty')
os.makedirs(EMPTY)
os.environ['BIQ_LEARNED_INFER_DIR'] = EMPTY
os.environ['BIQ_PLAY_INFER_DIR'] = EMPTY
for _v in ('BIQ_LEARNED_INFER', 'BIQ_LEARNED_INFER_SEATS', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM',
           'BIQ_LEAD_SAMPLER_STALL', 'BIQ_LEAD_SIM_SIG', 'BIQ_LEAD_SIM_MARGIN', 'BIQ_LEAD_SIM_T', 'BIQ_LEARNED_INFER_ALPHA',
           'BIQ_LEARNED_INFER_CAP', 'BIQ_LEAD_SIM_DIAG', 'BIQ_DECL_INFER_ALPHA_LEAD', 'BIQ_DECL_INFER_ALPHA_CARD'):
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
from backend import dds as _dds
from backend import (alphamu, declarer_search as DS, def_follow as DF, def_onlead as DOL, defender_search as DFS,
                     disc_read as DR, learned_infer as LI, nopeek as NK, partner_model, signal_read as SR, signal_trust as STR,
                     signals as SG, decl_infer as DI)
from backend.dds import DDSolver
from backend.models import Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability

SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
DATA_DIR = str(partner_model._DATA)
rs.d_setup(DATA_DIR, SYSTEMS_DIR)
ALL = (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)
PARTS = ['pure', 'policy', 'greedy', 'margin', 'weights', 'search', 'line', 'rollout', 'env']
ST = A.Stats()
TAGS = collections.Counter()
TIMES = collections.defaultdict(float)
CAPTURE = {'tags': TAGS}

def cs(cards):
    return [c.code52() for c in cards]


def tv(t):
    return None if t is None else int(t)


def trump_of(board):
    c = board.contract
    return None if c.suit == Suit.NOTRUMP else c.suit


def cur_of(board):
    return list(board.current_trick.cards) if board.current_trick is not None else []


def fmt(v):
    if isinstance(v, bool):
        return '1' if v else '0'
    return repr(v) if isinstance(v, float) else str(v)


def S(name, val):
    setattr(NK, name, val)
    rs.nk_set(name, fmt(val))


def S_decl_infer(parts):
    NK._DECL_INFER = set(parts)
    rs.nk_set('_DECL_INFER', ','.join(sorted(parts)))


def fj(x):
    return None if x is None else repr(x)


def set_sig_m(d):
    NK.SIG_M.clear()
    NK.SIG_M.update(d)
    rs.nk_set('SIG_M', json.dumps({k: (None if v is None else repr(v)) for k, v in d.items()}))


def reset_sig_m():
    base = {k: NK._env_margin(k) for k in NK._SIG_M_KEYS}
    set_sig_m(base)


def set_sig_shadow(d):
    NK.SIG_M_SHADOW.clear()
    NK.SIG_M_SHADOW.update(d)
    rs.nk_set('SIG_M_SHADOW', json.dumps([[k, {a: (None if b is None else repr(b)) for a, b in v.items()}] for k, v in d.items()]))


def set_disc_shadow(d):
    NK.DISC_SHADOW.clear()
    NK.DISC_SHADOW.update(d)
    out = []
    for k, v in d.items():
        disc = v.get('disc')
        dj = None if not disc else [disc.get('mode'), None if disc.get('alpha') is None else repr(float(disc['alpha']))]
        sg = v.get('sigm')
        sj = None if sg is None else {a: (None if b is None else repr(b)) for a, b in sg.items()}
        out.append([k, dj, sj])
    rs.nk_set('DISC_SHADOW', json.dumps(out))


def set_follow_shadow(names):
    DF.SHADOW.clear()
    DF.SHADOW.update(names)
    rs.nk_set('DEF_FOLLOW_SHADOW', ','.join(sorted(names)))


def set_signals(enabled=True, udca=False):
    SG.set_enabled(enabled)
    SG.set_convention(udca)
    rs.sg_set_enabled(enabled)
    rs.sg_set_convention(udca)


def set_rule(name, on):
    DF.ENABLED[name] = on
    rs.df_set_rule_enabled(name, on)


def set_disc_mode(mode, alpha=1.0):
    DR.CFG['mode'] = mode
    DR.CFG['alpha'] = alpha
    rs.dr_set_cfg(mode, alpha)


def py_exp():
    return {}


def exo(d):
    return (d.get('tag'), d.get('reason'))


STATE_HITS = collections.Counter()


def chk(name, py, rsf, nontrivial=None):
    if '[' in name:
        base, st = name.split('[', 1)
        STATE_HITS[st.rstrip(']')] += 1
        name = base
    return ST.check(name, py, rsf, nontrivial)


def seeded(name, seed, py, rsf, nontrivial=None):
    def p():
        random.seed(seed)
        r = py()
        return (r, random.random())

    def r():
        rs.rust_random_seed(seed)
        x = rsf()
        return (x, rs.rust_random_next())
    nt = (lambda v: nontrivial(v[0])) if nontrivial else (lambda v: v[0] not in (None, [], False, 0))
    return chk(name, p, r, nt)


def lead_of(trick):
    return trick[0].suit if trick else None


def hands_py(b):
    return [cs(b.hands[s].cards) for s in ALL]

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


def opening_positions(paths, per_file, seed):
    rng = random.Random(seed)
    for path in paths:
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
            if board.contract is None:
                continue
            if rng.random() < 0.3:
                board.contract = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(5)), doubled=rng.random() < .2,
                                          redoubled=False, declarer=Seat(rng.randrange(4)))
            board.current_trick = None
            yield board, {'played': 0, 'to_play': board.contract.declarer.next(), 'system': rec['system']}


def positions(args):
    paths = corpus(args)
    out = []
    for b, i in PW.play_positions(paths, per_file=args.per_file, seed=21, min_played=0):
        out.append((b, i))
    for b, i in A.gen_positions(paths, max(args.per_file // 2, 1), 22, 0, True):
        out.append((b, i))
    for b, i in opening_positions(paths, max(args.per_file // 60, 1), 23):
        out.append((b, i))
    return out

def seat_view(board, info):
    seat = info['to_play']
    trick = cur_of(board)
    decl = board.contract.declarer
    return seat, trick, decl, trump_of(board)


def samples_for(b, seat, trick, decl, k, pi):
    dummy = decl.partner()
    defending = seat not in (decl, dummy)
    known = {seat, dummy} if defending else {decl, dummy}
    random.seed(pi * 31 + 7)
    smp, hidden = DS._sample_defenders(b, seat, trick, decl, k, known_seats=known)
    return smp, list(hidden), [[list(a[d]) for d in hidden] for a in smp]


def part_pure(pi, board, info):
    seat, trick, decl, trump = seat_view(board, info)
    wire = board_to_wire(board)
    rng = random.Random(pi)
    chk('redact', lambda: (lambda r: ([cs(r.hands[s].cards) if s in r.hands else None for s in ALL], len(r.tricks),
                                      None if r.vulnerability is None else {'None': 0, 'N-S': 1, 'E-W': 2, 'Both': 3}[r.vulnerability.value],
                                      len(r.auction)))(NK.redact(board, seat, trick)),
        lambda: (lambda r: (r[0], r[1], r[2], r[3]))(rs.nk_redact(wire, int(seat), cs(trick))),
        lambda v: sum(len(x) for x in v[0]) > 0)
    chk('_dummy_exposed', lambda: NK._dummy_exposed(board, trick), lambda: rs.nk_dummy_exposed(wire, cs(trick)), lambda v: True)
    chk('_dummy_seat', lambda: NK._dummy_seat(board), lambda: rs.nk_dummy_seat(wire), lambda v: v is not None)
    b = NK.redact(board, seat, trick)
    hand = b.hands[seat]
    lead = lead_of(trick)
    chk('_legal', lambda: cs(NK._legal(hand, lead)), lambda: rs.nk_legal(cs(hand.cards), tv(lead)), lambda v: len(v) > 1)
    chk('_hi_lo', lambda: cs(NK._hi_lo(hand.cards)), lambda: rs.nk_hi_lo(cs(hand.cards)))
    chk('_by_suit', lambda: [[int(k), cs(v)] for k, v in NK._by_suit(hand.cards).items()], lambda: [list(x) for x in rs.nk_by_suit(cs(hand.cards))])
    h2 = rng.sample(range(52), rng.randrange(1, 14))
    chk('_by_suit_unsorted', lambda: [[int(k), cs(v)] for k, v in NK._by_suit([Card.from_code52(x) for x in h2]).items()],
        lambda: [list(x) for x in rs.nk_by_suit(h2)])
    t4 = rng.sample(range(52), rng.randrange(1, 5))
    tr = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
    chk('_winning_index', lambda: NK._winning_index([Card.from_code52(x) for x in t4], tr), lambda: rs.nk_winning_index(t4, tv(tr)), lambda v: v > 0)
    c1, c2 = rng.sample(range(52), 2)
    ld = rng.randrange(4)
    chk('_beats', lambda: NK._beats(Card.from_code52(c1), Card.from_code52(c2), Suit(ld), tr), lambda: rs.nk_beats(c1, c2, ld, tv(tr)))
    chk('_beats_same_suit', lambda: NK._beats(Card.from_code52(c1 % 13 + 13 * (c2 // 13)), Card.from_code52(c2), Suit(c2 // 13), tr),
        lambda: rs.nk_beats(c1 % 13 + 13 * (c2 // 13), c2, c2 // 13, tv(tr)))
    su = rng.randrange(4)
    chk('_played_values', lambda: sorted(NK._played_values(b, Suit(su))), lambda: sorted(rs.nk_played_values(wire_b(b), su)), lambda v: len(v) > 0)
    chk('_outstanding_trumps', lambda: NK._outstanding_trumps(b, trump, decl), lambda: rs.nk_outstanding_trumps(wire_b(b), tv(trump), int(decl)),
        lambda v: v > 0)
    legal = NK._legal(hand, lead)
    chk('_lead_candidates', lambda: cs(NK._lead_candidates(legal)), lambda: rs.nk_lead_candidates(cs(legal)), lambda v: len(v) > 1)
    ks = rng.sample(range(52), rng.randrange(1, 5))
    chk('_line_tiebreak', lambda: NK._line_tiebreak(ks), lambda: rs.nk_line_tiebreak(ks), lambda v: True)


def wire_b(b):
    return board_to_wire(b)


def part_policy(pi, board, info):
    seat, trick, decl, trump = seat_view(board, info)
    b = NK.redact(board, seat, trick)
    wb = wire_b(b)
    hand = b.hands[seat]
    if not hand.cards:
        return
    lead = lead_of(trick)
    legal = NK._legal(hand, lead)
    ls = cs(legal)
    decl_side = seat.is_ns() == decl.is_ns()

    def with_exp(fn):
        d = {}
        r = fn(d)
        return (r, exo(d))

    def tally(v):
        if v and v[1] and v[1][0]:
            TAGS[v[1][0]] += 1
        return True
    if not trick and not board.tricks:
        chk('_opening_lead', lambda: with_exp(lambda d: NK._opening_lead(b, seat, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_opening_lead(wb, int(seat), True)), tally)
        return
    if not trick:
        chk('_safe_defender_lead', lambda: with_exp(lambda d: NK._safe_defender_lead(b, seat, legal, trump, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_safe_defender_lead(wb, int(seat), ls, tv(trump), True)), tally)
        chk('_develop_finesse', lambda: with_exp(lambda d: NK._develop_finesse(b, seat, legal, trump, decl, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_develop_finesse(wb, int(seat), ls, tv(trump), int(decl), True)),
            lambda v: v[0] is not None and tally(v))
        chk('_establish_suit', lambda: with_exp(lambda d: NK._establish_suit(b, seat, legal, trump, decl, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_establish_suit(wb, int(seat), ls, tv(trump), int(decl), True)),
            lambda v: v[0] is not None and tally(v))
        chk('_lead', lambda: with_exp(lambda d: NK._lead(b, seat, legal, trump, decl, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_lead(wb, int(seat), ls, tv(trump), int(decl), True)), tally)
        return
    if any(c.suit == lead for c in legal):
        chk('_should_holdup', lambda: NK._should_holdup(b, seat, trick, decl, legal),
            lambda: rs.nk_should_holdup(wb, int(seat), cs(trick), int(decl), ls))
        chk('_follow', lambda: with_exp(lambda d: NK._follow(b, seat, legal, trick, trump, decl, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_follow(wb, int(seat), ls, cs(trick), tv(trump), int(decl), True)), tally)
    else:
        chk('_discard', lambda: with_exp(lambda d: NK._discard(b, seat, legal, trick, decl, d)),
            lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_discard(wb, int(seat), ls, cs(trick), int(decl), True)), tally)


def part_greedy(pi, board, info):
    seat, trick, decl, trump = seat_view(board, info)
    wire = board_to_wire(board)
    st = pi % 4
    set_signals(st != 1, st == 2)
    try:
        def py():
            d = {}
            c = NK.decide(board, seat, trick, search=False, explain=d)
            return (None if c is None else c.code52(), exo(d))

        def tally(v):
            if v[1][0]:
                TAGS[v[1][0]] += 1
            return v[0] is not None
        chk('decide_greedy', py, lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_decide(wire, int(seat), cs(trick), False, True)), tally)
        chk('decide_noexplain', lambda: (lambda c: None if c is None else c.code52())(NK.decide(board, seat, trick, search=False)),
            lambda: rs.nk_decide(wire, int(seat), cs(trick), False, False)[0])
        rng = random.Random(pi)
        bb = copy.deepcopy(board)
        for s in ALL:
            rng.shuffle(bb.hands[s].cards)
        if board.tricks or trick:
            ST.n['greedy_hand_order'] += 1
            p0 = NK.decide(board, seat, trick, search=False) if board.hands[seat].cards else None
            p1 = NK.decide(bb, seat, trick, search=False) if board.hands[seat].cards else None
            if (p0 and p0.code52()) != (p1 and p1.code52()):
                ST.bad['greedy_hand_order'] += 1
                print('MISMATCH greedy_hand_order', p0, p1)
            else:
                ST.nontriv['greedy_hand_order'] += 1
            r1 = rs.nk_decide(board_to_wire(bb), int(seat), cs(trick), False, False)[0]
            if r1 != (p1 and p1.code52()):
                ST.bad['greedy_hand_order'] += 1
                print('MISMATCH greedy_hand_order rust', r1, p1)
    finally:
        set_signals(True, False)
    nc = copy.deepcopy(board)
    nc.contract = None
    wnc = board_to_wire(nc)
    chk('decide_no_contract', lambda: (lambda c: None if c is None else c.code52())(NK.decide(nc, seat, trick, search=False)),
        lambda: rs.nk_decide(wnc, int(seat), cs(trick), False, False)[0], lambda v: v is not None)
    chk('decide_no_contract_search', lambda: (lambda c: None if c is None else c.code52())(NK.decide(nc, seat, trick, search=True)),
        lambda: rs.nk_decide(wnc, int(seat), cs(trick), True, False)[0], lambda v: v is not None)
    ne = copy.deepcopy(board)
    ne.hands[seat] = Hand(cards=[])
    wne = board_to_wire(ne)
    chk('decide_empty_hand', lambda: NK.decide(ne, seat, trick, search=False), lambda: rs.nk_decide(wne, int(seat), cs(trick), False, False)[0],
        lambda v: True)
    nv = copy.deepcopy(board)
    nv.vulnerability = None
    chk('_goal_utility_novul', lambda: NK._goal_utility(nv, seat, trick, trump), lambda: rs.nk_goal_utility(board_to_wire(nv), int(seat), cs(trick), tv(trump)),
        lambda v: v is not None)
    t = trick if pi % 2 else None
    chk('decision_seed', lambda: NK.decision_seed(board, seat, t, 'salt%d' % (pi % 3)), lambda: rs.nk_decision_seed(wire, int(seat), None if t is None else cs(t), 'salt%d' % (pi % 3)),
        lambda v: v > 0)
    S('_FORK_RESEED', True)
    S('_FORK_SEED_SALT', 'x%d' % (pi % 2))
    random.seed(5)
    rs.rust_random_seed(5)
    chk('fork_reseed', lambda: (NK.fork_reseed(board, seat, t), random.random()),
        lambda: (rs.nk_fork_reseed(wire, int(seat), None if t is None else cs(t)), rs.rust_random_next()), lambda v: v[0] == 'true')
    S('_FORK_RESEED', False)
    chk('fork_reseed_off', lambda: NK.fork_reseed(board, seat, t), lambda: rs.nk_fork_reseed(wire, int(seat), None if t is None else cs(t)))
    S('_FORK_SEED_SALT', '')


def part_margin(pi, board, info):
    seat, trick, decl, trump = seat_view(board, info)
    b = NK.redact(board, seat, trick)
    wb = wire_b(b)
    if not b.hands[seat].cards:
        return
    chk('_sig_situation', lambda: NK._sig_situation(b, seat, trick, trump), lambda: rs.nk_sig_situation(wb, int(seat), cs(trick), tv(trump)),
        lambda v: v is not None)
    states = [None, {'disc': 0.0}, {'read': 0.1, 'unread_nt': 0.2, 'unread2_suit': 0.0, 'ruffdisc': 0.3}, {'unread': 0.05, 'unread_suit': 0.4, 'disc_nt': 0.01}]
    st = states[pi % 4]
    set_sig_m({k: None for k in NK._SIG_M_KEYS} if st is None else {**{k: None for k in NK._SIG_M_KEYS}, **st})
    try:
        chk('_sig_margin', lambda: NK._sig_margin(b, seat, trick, trump, 0.15), lambda: rs.nk_sig_margin(wb, int(seat), cs(trick), tv(trump), 0.15, None),
            lambda v: v != 0.15)
        cfg = {'disc': 0.07, 'read_nt': 0.0, 'unread': 0.33, 'ruffdisc_suit': 0.5}
        chk('_sig_margin_cfg', lambda: NK._sig_margin(b, seat, trick, trump, 0.15, cfg), lambda: rs.nk_sig_margin(wb, int(seat), cs(trick), tv(trump), 0.15, list(cfg.items())),
            lambda v: v != 0.15)
        chk('_sig_margin_empty_cfg', lambda: NK._sig_margin(b, seat, trick, trump, 0.15, {}), lambda: rs.nk_sig_margin(wb, int(seat), cs(trick), tv(trump), 0.15, []))
        for sg in (True, False):
            chk('_variant_margin', lambda: NK._variant_margin(b, seat, trick, trump, sg, {'read': 0.9, 'disc': 0.2}),
                lambda: rs.nk_variant_margin(wb, int(seat), cs(trick), tv(trump), sg, [('read', 0.9), ('disc', 0.2)]), lambda v: v not in (0.0, 0.15))
            chk('_variant_margin_none', lambda: NK._variant_margin(b, seat, trick, trump, sg), lambda: rs.nk_variant_margin(wb, int(seat), cs(trick), tv(trump), sg, None))
    finally:
        reset_sig_m()
    rng = random.Random(pi * 3)
    chk('_goal_utility', lambda: NK._goal_utility(board, seat, trick, trump), lambda: rs.nk_goal_utility(board_to_wire(board), int(seat), cs(trick), tv(trump)),
        lambda v: v is not None and len(set(v)) > 1)
    legal = NK._legal(b.hands[seat], lead_of(trick))
    tied = [c for c in legal if rng.random() < 0.6] or legal[:1]
    chk('_natural_declarer_card', lambda: (lambda c: None if c is None else c.code52())(NK._natural_declarer_card(tied, b, seat, trick, trump)),
        lambda: rs.nk_natural_declarer_card(cs(tied), wb, int(seat), cs(trick), tv(trump)), lambda v: v is not None and len(tied) > 1)
    chk('_natural_declarer_card_all', lambda: (lambda c: None if c is None else c.code52())(NK._natural_declarer_card(legal, b, seat, trick, trump)),
        lambda: rs.nk_natural_declarer_card(cs(legal), wb, int(seat), cs(trick), tv(trump)), lambda v: v is not None and len(legal) > 1)
    chk('_natural_declarer_card_empty', lambda: NK._natural_declarer_card([], b, seat, trick, trump), lambda: rs.nk_natural_declarer_card([], wb, int(seat), cs(trick), tv(trump)), lambda v: True)


def hidden_samples(b, seat, trick, decl, pi, k=6):
    smp, hidden, plain = samples_for(b, seat, trick, decl, k, pi)
    return smp, hidden, plain


def part_weights(pi, board, info, di_state):
    seat, trick, decl, trump = seat_view(board, info)
    b = NK.redact(board, seat, trick)
    wb = wire_b(b)
    if not b.hands[seat].cards or not board.tricks:
        return
    dummy = decl.partner()
    if seat not in (decl, dummy) and not board.hands[dummy].cards:
        return
    smp, hidden, plain = hidden_samples(b, seat, trick, decl, pi)
    if not smp:
        return
    hid = [int(d) for d in hidden]
    states = [dict(), {'_PLAY_SIG_MISS': 0.4, '_PLAY_SIG_CLEAR': True}, {'_PLAY_HDISC': True, '_PLAY_THIRD_LOW': True, '_PLAY_FOURTH_WIN': True},
              {'_PLAY_LEAD': False}, {'_PLAY_LEAD': True, '_PLAY_HDISC': True}]
    defaults = {'_PLAY_SIG_MISS': 0.25, '_PLAY_SIG_CLEAR': False, '_PLAY_HDISC': False, '_PLAY_THIRD_LOW': False, '_PLAY_FOURTH_WIN': False, '_PLAY_LEAD': True}
    st = states[pi % len(states)]
    for k, v in {**defaults, **st}.items():
        S(k, v)
    dis = (pi // 5) % 2
    set_signals(dis == 0, False)
    if di_state:
        S_decl_infer([['lead', 'card'], ['lead'], ['card'], ['recal'], ['lead', 'recal'], ['card', 'recal'], []][(pi // 3) % 7])
    try:
        chk('play_weights', lambda: NK.play_weights(b, seat, trick, decl, trump, smp, hidden),
            lambda: rs.nk_play_weights(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid), lambda v: len(v) > 0 and len(set(v)) > 1)
        chk('_decl_infer_logw', lambda: (lambda f: (False, [], (False, False, False)) if f is None else
                                         (True, [NK._decl_infer_logw(f, a, hidden) for a in smp], ('lead' in f, 'card' in f, 'recal' in f)))(
            NK._decl_infer_setup(b, seat, trick, decl, trump, hidden)),
            lambda: rs.nk_decl_infer_logw(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid),
            (lambda v: v[0] and len(v[1]) > 0) if di_state else (lambda v: True))
        chk('_defence_weights', lambda: NK._defence_weights(b, seat, trick, decl, smp, hidden),
            lambda: rs.nk_defence_weights(wb, int(seat), cs(trick), int(decl), plain, hid), lambda v: len(v) > 0 and len(set(v)) > 1)
        if seat not in (decl, dummy):
            partner = seat.partner()
            chk('_signal_misses', lambda: NK._signal_misses(SR.read(b, seat, decl, trump), set(smp[0][partner])),
                lambda: rs.nk_signal_misses(wb, int(seat), int(decl), tv(trump), list(smp[0][partner])), lambda v: v > 0)
            for mode in ('biq', 'both', 'off'):
                types = [['biq'] * 4, ['refprog', 'biq', 'rival', 'other']][pi % 2]
                LI.set_seat_types(types)
                rs.li_set_seat_types(types)
                set_disc_mode(mode, 0.7)
                set_disc_shadow({'a': {'disc': {'mode': 'biq', 'alpha': 2.0}}, 'b': {}, 'c': {'disc': {'alpha': 0.5}}})
                try:
                    def pyd():
                        try:
                            dw, dvar = NK._disc_weights(b, seat, trick, decl, trump, smp)
                        except Exception:
                            return 'EXC'
                        return (dw, sorted(dvar.items()))
                    chk('_disc_weights', pyd, lambda: (lambda r: r)(rs.nk_disc_weights(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid)),
                        lambda v: v is not None and v[0] is not None)
                finally:
                    set_disc_shadow({})
                    set_disc_mode('off', 1.0)
                    LI.set_seat_types(None)
                    rs.li_set_seat_types(None)
    finally:
        for k, v in defaults.items():
            S(k, v)
        set_signals(True, False)
        S_decl_infer(['lead', 'card'])


def search_states():
    base = {'_AMU_WORLDS': 6, '_AMU_DEPTH': 2, '_AMU_SOLVES': 150, '_DEF_PIMC': 8, '_DECL_PIMC': 8, '_DEF_LINE_K': 3, '_DEF_LINE_SOLVES': 200}
    return [
        ('default', {}),
        ('goal_imp', {'_DECL_GOAL': 'imp'}),
        ('no_weight', {'_PLAY_WEIGHT': False}),
        ('pimc_weight', {'_DEF_PIMC_WEIGHT': True}),
        ('sig_soft', {'_DEF_SIG_SOFT': 0.4}),
        ('sig_fill', {'_DEF_SIG_FILL': 0.3}),
        ('no_read', {'_READ_SIGNALS': False}),
        ('amu_def', {'_DEF_PIMC': 0}),
        ('amu_decl', {'_DECL_PIMC': 0}),
        ('amu_both_leaf', {'_DEF_PIMC': 0, '_DECL_PIMC': 0, '_DEF_ROLLOUT_LEAF': True, '_SIGNAL_SAFE': False}),
        ('line', {'_DEF_ALGO': 'line'}),
        ('rollout', {'_DEF_ROLLOUT': True, '_AMU_WORLDS': 3}),
        ('no_amu_defense', {'_AMU_DEFENSE': False}),
        ('margins', {'_SIGNAL_MARGIN': 0.3, '_SECOND_LOW': 0.0, '_DEF_ONLEAD_BEST': False}),
        ('rules_on', {'__rules': ['third_tie', 'fourth_tie', 'keep_psuit', 'parity_suit']}),
        ('rules_off', {'__rules': []}),
        ('onlead', {'__onlead': True}),
        ('nosig', {'__nosig': True}),
        ('udca', {'__udca': True}),
        ('trust_off', {'__trust_off': True}),
        ('shadows', {'__shadows': True, '_DEF_ONLEAD_BEST': True}),
        ('line_fill', {'_DEF_ALGO': 'line', '_DEF_SIG_FILL': 0.3}),
        ('sig_m', {'__sig_m': True}),
    ], base


DEFAULT_RULES = {}
TRUST = {'recs': None}


def trust_off():
    for board, rec, rem in TRUST['recs'] or []:
        for _ in range(8):
            STR._TRUST.review_hand(rec, rem)
            rs.st_review_hand(rec, rem)
        if not STR._TRUST.reading_active():
            break
    assert STR._TRUST.reading_active() == rs.st_reading_active()


def trust_reset():
    STR.reset()
    rs.st_reset(None)


def apply_state(settings, base):
    for k, v in base.items():
        S(k, v)
    for k, v in settings.items():
        if not k.startswith('__'):
            S(k, v)
    if '__rules' in settings:
        for r in DF.RULES:
            set_rule(r, r in settings['__rules'])
    if settings.get('__onlead'):
        os.environ['BIQ_DEF_ONLEAD_NOCONT_DUMMY_NT'] = '1'
    if settings.get('__nosig'):
        set_signals(False, False)
    if settings.get('__udca'):
        set_signals(True, True)
    if settings.get('__trust_off'):
        trust_off()
    if settings.get('__sig_m'):
        set_sig_m({k: 0.05 * (i % 4) for i, k in enumerate(NK._SIG_M_KEYS)})
    if settings.get('__shadows'):
        set_sig_shadow({'v1': {'read': 0.0, 'disc': 0.3}, 'v2': {}})
        set_disc_mode('biq', 1.0)
        set_disc_shadow({'a': {'disc': {'mode': 'biq', 'alpha': 2.0}, 'sigm': {'disc': 0.5}}, 'b': {}})
        set_follow_shadow({'third_tie', 'keep_psuit'})
        set_rule('keep_psuit', True)


def restore_defaults(base):
    d = NK_DEFAULTS
    for k in list(base) + list(NK_DEFAULTS):
        S(k, d[k])
    for r, v in DEFAULT_RULES.items():
        set_rule(r, v)
    os.environ.pop('BIQ_DEF_ONLEAD_NOCONT_DUMMY_NT', None)
    set_signals(True, False)
    reset_sig_m()
    set_sig_shadow({})
    set_disc_shadow({})
    set_follow_shadow(set())
    set_disc_mode('off', 1.0)
    trust_reset()


NK_DEFAULTS = {}


def part_search(pi, board, info, args, state_names=None):
    seat, trick, decl, trump = seat_view(board, info)
    if not board.tricks and not trick:
        return
    b = NK.redact(board, seat, trick)
    if not b.hands[seat].cards or len(NK._legal(b.hands[seat], lead_of(trick))) < 2:
        return
    dummy = decl.partner()
    wire = board_to_wire(board)
    wb = wire_b(b)
    states, base = search_states()
    st_name, st = states[(pi // args.search_every) % len(states)]
    if state_names and st_name not in state_names:
        return
    apply_state(st, base)
    try:
        legal = NK._legal(b.hands[seat], lead_of(trick))

        def tally(v):
            if v[1][0]:
                TAGS[v[1][0]] += 1
            return v[0] is not None

        def pydec(search=True):
            d = {}
            c = NK.decide(board, seat, trick, search=search, explain=d)
            return (None if c is None else c.code52(), exo(d))
        NK.DEF_LAST.clear()
        rs.nk_def_last_clear()
        NK.AMU_EFFORT.clear()
        rs.nk_amu_effort_clear()
        seeded('decide_search[%s]' % st_name, pi * 17 + 3, pydec,
               lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_decide(wire, int(seat), cs(trick), True, True)), lambda v: tally(v))
        seeded('_alphamu_card[%s]' % st_name, pi * 17 + 4,
               lambda: (lambda d: (lambda c: (None if c is None else c.code52(), exo(d)))(NK._alphamu_card(b, seat, trick, decl, trump, d)))({}),
               lambda: (lambda r: (r[0], tuple(r[1])))(rs.nk_alphamu_card(wb, int(seat), cs(trick), int(decl), tv(trump), True)), lambda v: v[0] is not None)
        chk('AMU_EFFORT', lambda: [([int(x) for x in e[0]], bool(e[2])) for e in NK.AMU_EFFORT][:1] and len(NK.AMU_EFFORT) and 1 or 0,
            lambda: 1 if rs.nk_amu_effort() else 0)
        dl = dict(NK.DEF_LAST)
        rl = rs.nk_def_last()
        chk('DEF_LAST', lambda: [[list(x) for x in dl['avg'].items()], dl['n'], dl['margin']] if dl else None,
            lambda: [[list(x) for x in rl[1]], rl[2], rl[3]] if rl[0] else None, lambda v: v is not None)
        if dl:
            for key, pos in (('mshadow', 4), ('shadow', 5), ('dshadow', 7)):
                if key in dl:
                    chk('DEF_LAST.' + key, lambda: sorted(dl[key].items()), lambda: sorted(rl[pos] or []), lambda v: True)
            if 'rule' in dl:
                chk('DEF_LAST.rule', lambda: (dl['rule']['name'], dl['rule']['orig']), lambda: tuple(rl[6]), lambda v: True)
        if st_name == 'line' or st_name == 'default':
            s_py = NK.DEF_LINE_STATS
            r_s = rs.nk_line_stats()
            chk('DEF_LINE_STATS', lambda: [s_py[k] for k in ('calls', 'changed', 'solves', 'mismatch', 'capped')], lambda: list(r_s),
                lambda v: st_name != 'line' or v[0] > 0)
        if seat not in (decl, dummy):
            smp, hidden, plain = samples_for(b, seat, trick, decl, 6, pi)
            if smp:
                hid = [int(d) for d in hidden]
                sg = SG.is_enabled()
                seeded('_defence_pimc[%s]' % st_name, pi * 17 + 5,
                       lambda: (lambda c: None if c is None else c.code52())(NK._defence_pimc(b, seat, trick, decl, trump, smp, hidden, sg)),
                       lambda: rs.nk_defence_pimc(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid, sg, None), lambda v: v is not None)
                sw = [0.5 + 0.1 * i for i in range(len(smp))]
                seeded('_defence_pimc_wts[%s]' % st_name, pi * 17 + 6,
                       lambda: (lambda c: None if c is None else c.code52())(NK._defence_pimc(b, seat, trick, decl, trump, smp, hidden, sg, sig_wts=sw)),
                       lambda: rs.nk_defence_pimc(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid, sg, sw), lambda v: v is not None)
                if NK._DEF_ALGO == 'line' or pi % 3 == 0:
                    part_line(pi, b, wb, seat, trick, decl, trump, smp, hidden, plain, hid, st_name)
        if st_name == 'rollout' or pi % 7 == 0:
            if seat not in (decl, dummy) and board.hands[dummy].cards:
                seeded('_defense_rollout_card[%s]' % st_name, pi * 17 + 8,
                       lambda: (lambda c: None if c is None else c.code52())(NK._defense_rollout_card(b, seat, trick, decl, trump, legal)),
                       lambda: rs.nk_defense_rollout_card(wb, int(seat), cs(trick), int(decl), tv(trump), cs(legal)), lambda v: v is not None)
    finally:
        restore_defaults(base)


def part_line(pi, b, wb, seat, trick, decl, trump, smp, hidden, plain, hid, st_name):
    n = len(smp)
    dds = DDSolver()
    pbns = []
    for a in smp:
        w = {s_: (frozenset(a[s_]) if s_ in hidden else frozenset(c.code52() for c in b.hands[s_].cards)) for s_ in ALL}
        pbns.append(alphamu._pbn(w))
    leader = Seat((seat.value - len(trick)) % 4)
    res = dds.solve(alphamu._strain_i(trump), leader.value, cs(trick), pbns, solutions=3)
    if not res:
        return
    n = min(len(v) for v in res.values())
    if n <= 0:
        return
    avg = {c: sum(v[:n]) / n for c, v in res.items()}
    wts = [1.0 + 0.1 * (i % 3) for i in range(len(smp))] if pi % 2 else None
    margin = 0.15
    resl = [(c, list(v)) for c, v in res.items()]
    avgl = [(c, v) for c, v in avg.items()]
    NK.DEF_LINE_STATS.update(calls=0, changed=0, solves=0, mismatch=0, capped=0)
    rs.nk_line_stats_reset()
    chk('_defence_line[%s]' % st_name, lambda: (lambda r: None if r is None else [[c, v] for c, v in r.items()])(
        NK._defence_line(b, seat, trick, decl, trump, smp, hidden, res, avg, n, wts, margin)),
        lambda: (lambda r: None if r is None else [list(x) for x in r])(rs.nk_defence_line(wb, int(seat), cs(trick), int(decl), tv(trump), plain, hid, resl, avgl, n, wts, margin)),
        lambda v: v is not None)
    s_py = NK.DEF_LINE_STATS
    for sg in (True, False):
        chk('_pimc_pick', lambda: NK._pimc_pick(avg, 0.15, sg, b, seat, trick, decl, trump).code52(),
            lambda: rs.nk_pimc_pick(avgl, 0.15, sg, wb, int(seat), cs(trick), int(decl), tv(trump)), lambda v: True)
        chk('_final_card', lambda: NK._final_card(avg, 0.15, b, seat, trick, decl, trump, sg).code52(),
            lambda: rs.nk_final_card(avgl, 0.15, wb, int(seat), cs(trick), int(decl), tv(trump), sg), lambda v: True)
    chk('DEF_LINE_STATS_after_line', lambda: [s_py[k] for k in ('calls', 'changed', 'solves', 'mismatch', 'capped')], lambda: list(rs.nk_line_stats()),
        lambda v: v[0] > 0)
    hands = {s_: set(a_ for a_ in (smp[0][s_] if s_ in hidden else cs(b.hands[s_].cards))) for s_ in ALL}
    cur = [(Seat((leader.value + i) % 4), c.code52()) for i, c in enumerate(trick)]
    strain_i = alphamu._strain_i(trump)
    ti = None if trump is None else trump.value
    for c in list(res)[:2]:
        chk('_line_play_on', lambda: (lambda r: (None if r[0] is None else list(r[0]), r[1], None if r[2] is None else sorted(r[2].items()), r[3]))(
            NK._line_play_on(hands, cur, leader, seat, c, strain_i, ti, dds)),
            lambda: (lambda r: (r[0], r[1], None if r[2] is None else sorted(r[2]), r[3]))(
                rs.nk_line_play_on([sorted(hands[s_]) for s_ in ALL], [(int(s_), x) for s_, x in cur], int(leader), int(seat), c, strain_i, ti)),
            lambda v: v[0] is not None)


def unbits(u):
    return struct.unpack('<d', struct.pack('<Q', u))[0]


def part_env(args):
    rs.nk_reset_env()
    py = {k: getattr(NK, k) for k in ('_AMU_WORLDS', '_AMU_DEPTH', '_AMU_BUDGET', '_AMU_SOLVES', '_AMU_DEFENSE', '_DEF_PIMC', '_DEF_PIMC_WEIGHT',
                                      '_DEF_ALGO', '_DEF_LINE_K', '_DEF_LINE_SOLVES', '_DEF_LINE_FROM', '_DEF_SIG_SOFT', '_DEF_ONLEAD_BEST',
                                      '_DEF_SIG_FILL', '_DEF_ROLLOUT', '_DEF_ROLLOUT_LEAF', '_READ_SIGNALS', '_SIGNAL_MARGIN', '_SIGNAL_SAFE',
                                      '_SECOND_LOW', '_PLAY_WEIGHT', '_PLAY_SIG_MISS', '_PLAY_SIG_CLEAR', '_PLAY_LEAD', '_PLAY_HDISC',
                                      '_PLAY_THIRD_LOW', '_PLAY_FOURTH_WIN', '_DECL_INFER', '_DECL_PIMC', '_DECL_GOAL', '_FORK_RESEED', '_FORK_SEED_SALT')}
    py['SIG_M'] = dict(NK.SIG_M)
    got = json.loads(rs.nk_settings_json())
    for k, v in py.items():
        if isinstance(v, set):
            v = sorted(v)
        ST.n['env:' + k] += 1
        gv = got[k]
        if k in ('_AMU_BUDGET', '_SIGNAL_MARGIN', '_SECOND_LOW', '_PLAY_SIG_MISS', '_DEF_SIG_SOFT', '_DEF_SIG_FILL'):
            same = isinstance(gv, int) and unbits(gv) == float(v)
        elif k == 'SIG_M':
            same = {a: (None if b_ is None else unbits(b_)) for a, b_ in gv.items()} == v
        else:
            same = gv == v
        if same:
            ST.nontriv['env:' + k] += 1
        else:
            ST.bad['env:' + k] += 1
            print('MISMATCH env', k, 'python', v, 'rust', gv)


def part_hooks(args):
    pass

def run(args):
    t0 = time.time()
    for k in ('_AMU_WORLDS', '_AMU_DEPTH', '_AMU_BUDGET', '_AMU_SOLVES', '_AMU_DEFENSE', '_DEF_PIMC', '_DEF_PIMC_WEIGHT', '_DEF_ALGO', '_DEF_LINE_K',
              '_DEF_LINE_SOLVES', '_DEF_LINE_FROM', '_DEF_SIG_SOFT', '_DEF_ONLEAD_BEST', '_DEF_SIG_FILL', '_DEF_ROLLOUT', '_DEF_ROLLOUT_LEAF',
              '_READ_SIGNALS', '_SIGNAL_MARGIN', '_SIGNAL_SAFE', '_SECOND_LOW', '_PLAY_WEIGHT', '_PLAY_SIG_MISS', '_PLAY_SIG_CLEAR', '_PLAY_LEAD',
              '_PLAY_HDISC', '_PLAY_THIRD_LOW', '_PLAY_FOURTH_WIN', '_DECL_PIMC', '_DECL_GOAL'):
        NK_DEFAULTS[k] = getattr(NK, k)
    rs.nk_reset_env()
    for r in DF.RULES:
        DEFAULT_RULES[r] = DF.ENABLED[r]
    parts = args.parts.split(',') if args.parts else PARTS
    if 'env' in parts:
        part_env(args)
    ps = positions(args)
    print(f'{len(ps)} positions', flush=True)
    di_state = DI.available()
    TRUST['recs'] = []
    for board, info in ps:
        seat, trick, decl, trump = seat_view(board, info)
        dummy = decl.partner()
        if seat in (decl, dummy) or not board.tricks:
            continue
        b = NK.redact(board, seat, trick)
        recs = SR.read(b, seat, decl, trump)
        rem = set(c.code52() for c in board.hands[seat.partner()].cards)
        if SR.mis_signals(recs, rem):
            TRUST['recs'].append((board, recs, rem))
            if len(TRUST['recs']) >= 12:
                break
    if di_state:
        print('decl_infer model available:', DI.FILE)
    for pi, (board, info) in enumerate(ps):
        if pi % args.jobs != args.slice or pi < args.start:
            continue
        def timed(name, fn, *a):
            t1 = time.time()
            fn(*a)
            TIMES[name] += time.time() - t1
        if 'pure' in parts:
            timed('pure', part_pure, pi, board, info)
        if 'policy' in parts:
            timed('policy', part_policy, pi, board, info)
        if 'greedy' in parts:
            timed('greedy', part_greedy, pi, board, info)
        if 'margin' in parts:
            timed('margin', part_margin, pi, board, info)
        if 'weights' in parts and pi % args.weights_every == 0:
            timed('weights', part_weights, pi, board, info, di_state)
        if 'search' in parts and pi % args.search_every == 0:
            timed('search', part_search, pi, board, info, args, args.states.split(',') if args.states else None)
        if args.verbose and pi % args.vevery == 0:
            print(f'  position {pi} t={time.time() - t0:.0f}s ' + ' '.join(f'{k}={v:.0f}' for k, v in TIMES.items()), flush=True)
    print(f'time {time.time() - t0:.0f}s')


def report(args, parts):
    print('\nsearch states exercised:', ', '.join(f'{k}={v}' for k, v in sorted(STATE_HITS.items())))
    print('\nexplain tags reached:')
    for k, v in sorted(TAGS.items()):
        print(f'  {k:32s} {v}')
    want = ['Opening lead', 'Safe defensive lead', "Return partner's suit", 'Singleton lead (ruff try)', 'Safe low lead', 'Passive lead', 'Finesse',
            'Establish long suit', 'Draw trumps', 'Declarer plan', 'Cash a winner', 'Cross to the other hand', 'Forced lead', 'Signal', 'Hold-up',
            'Cover an honour', 'Second hand low', 'Third hand high', 'Fourth hand', 'Discard', 'Forced', 'Monte-Carlo search', 'Monte-Carlo defence',
            'Alpha-mu search', 'Defensive rollout']
    miss = [w for w in want if TAGS[w] == 0 and w not in args.allow_tags.split(',')]
    if miss:
        print('TAGS NOT REACHED:', ', '.join(miss))
    allow = set(args.allow.split(',')) if args.allow else set()
    ok = ST.report(allow_trivial=allow | {k for k in ST.n if k.startswith('env:')})
    return ok and not miss


CHILD_ENVS = [
    ('environment flipped (every nopeek switch)', {
        'BIQ_AMU_WORLDS': '17', 'BIQ_AMU_DEPTH': '3', 'BIQ_AMU_SOLVES': '77', 'BIQ_AMU_DEFENSE': '0', 'BIQ_DEF_PIMC': '5',
        'BIQ_DEF_PIMC_WEIGHT': '1', 'BIQ_DEF_ALGO': 'line', 'BIQ_DEF_LINE_K': '2', 'BIQ_DEF_LINE_SOLVES': '33', 'BIQ_DEF_LINE_FROM': '3',
        'BIQ_DEF_SIG_SOFT': '0.3', 'BIQ_DEF_ONLEAD_BEST': '0', 'BIQ_DEF_SIG_FILL': '0.6', 'BIQ_DEF_ROLLOUT': '1', 'BIQ_DEF_ROLLOUT_LEAF': '1',
        'BIQ_READ_SIGNALS': '0', 'BIQ_SIGNAL_MARGIN': '0.4', 'BIQ_SIGNAL_SAFE': '0', 'BIQ_SECOND_LOW': '0.5', 'BIQ_PLAY_WEIGHT': '0',
        'BIQ_PLAY_SIG_MISS': '0.1', 'BIQ_PLAY_SIG_CLEAR': '1', 'BIQ_PLAY_LEAD': '0', 'BIQ_PLAY_HDISC': '1', 'BIQ_PLAY_THIRD_LOW': '1',
        'BIQ_PLAY_FOURTH_WIN': '1', 'BIQ_DECL_INFER': 'lead,recal', 'BIQ_DECL_PIMC': '9', 'BIQ_DECL_GOAL': ' IMP ', 'BIQ_FORK_RESEED': '1',
        'BIQ_FORK_SEED_SALT': 'abc', 'BIQ_SIG_M_DISC': '0.2', 'BIQ_SIG_M_UNREAD_NT': '0.05', 'BIQ_SIG_M_READ_SUIT': '0', 'BIQ_SIG_M_UNREAD2': ' 0.3 '},
     ['--parts', 'env']),
    ('environment: BIQ_DECL_INFER=off, padded numbers, empty margin', {'BIQ_DECL_INFER': 'off', 'BIQ_AMU_WORLDS': ' 12 ', 'BIQ_DEF_SIG_SOFT': ' 1e-1 ',
                                                                    'BIQ_SIG_M_DISC': '', 'BIQ_SIG_M_READ': ' 0.25 ', 'BIQ_DEF_ALGO': 'Line'},
     ['--parts', 'env']),
    ('environment: BIQ_DECL_INFER=ALL,recal', {'BIQ_DECL_INFER': 'ALL,recal', 'BIQ_SIG_M_DISC': '0.5'}, ['--parts', 'env']),
]


def make_decl_infer_files(scratch):
    rngn = np.random.default_rng(7)
    ws = {'lead_suit': rngn.normal(0, 1.2, DI.N_LS), 'lead_card': rngn.normal(0, 1.2, DI.N_LC), 'follow': rngn.normal(0, 1.2, DI.N_FOL),
          'discard': rngn.normal(0, 1.2, DI.N_DIS), 'alpha_follow': np.float64(0.7), 'alpha_lead': np.float64(0.4),
          'lead_miss': np.array([0.3, 0.6])}
    p1 = os.path.join(scratch, 'stored.npz')
    np.savez(p1, **ws)
    p2 = os.path.join(scratch, 'deflated.npz')
    np.savez_compressed(p2, **dict(ws, lead_miss=np.array([0.5, 0.2])))
    return p1, p2


def run_children(args):
    scratch = tempfile.mkdtemp(prefix='diffplay_n_', dir=os.environ.get('TMPDIR'))
    p1, p2 = make_decl_infer_files(scratch)
    di = ['--parts', 'weights,search', '--weights-every', '1', '--search-every', '3', '--states', 'default,goal_imp,no_weight,pimc_weight,amu_decl,sig_soft']
    kids = [('decl_infer synthetic stored npz', {'BIQ_DECL_INFER_FILE': p1}, di),
            ('decl_infer synthetic deflated npz', {'BIQ_DECL_INFER_FILE': p2}, di)]
    real = os.path.expanduser('~/sgw/FRI/bridge_data/learned_infer/s15/decl_infer.npz')
    if os.path.exists(real):
        kids.append(('decl_infer fitted file', {'BIQ_DECL_INFER_FILE': real}, di))
    kids += CHILD_ENVS
    bad = 0
    for label, env, extra in kids:
        print(f'\n===== child: {label}', flush=True)
        e = dict(os.environ)
        e.update(env)
        cmd = [sys.executable, '-u', os.path.abspath(__file__), '--child', '--per-file', str(max(args.per_file // 2, 4)), '--seeds',
               ','.join(map(str, args.seeds))] + (['--corpus-dir', args.corpus_dir] if args.corpus_dir else []) + extra
        r = subprocess.run(cmd, env=e)
        if r.returncode != 0:
            bad += 1
            print(f'CHILD FAILED ({label}) exit {r.returncode}')
    import shutil
    shutil.rmtree(scratch, ignore_errors=True)
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=120)
    ap.add_argument('--seeds', default='13,14')
    ap.add_argument('--parts', default='')
    ap.add_argument('--search-every', type=int, default=9)
    ap.add_argument('--weights-every', type=int, default=3)
    ap.add_argument('--states', default='')
    ap.add_argument('--corpus-dir', default='')
    ap.add_argument('--no-children', action='store_true')
    ap.add_argument('--child', action='store_true')
    ap.add_argument('--verbose', action='store_true')
    ap.add_argument('--allow', default='fork_reseed_off', help='functions whose result is trivially empty by construction')
    ap.add_argument('--allow-tags', default='Declarer plan,Forced lead', help='unreachable branches of nopeek._lead (BUG candidates in FIXES.md)')
    ap.add_argument('--jobs', type=int, default=1)
    ap.add_argument('--slice', type=int, default=0)
    ap.add_argument('--vevery', type=int, default=10)
    ap.add_argument('--start', type=int, default=0, help='skip the positions before this index')
    args = ap.parse_args()
    args.seeds = [int(x) for x in args.seeds.split(',')]
    run(args)
    if args.child:
        print('child mismatches:', sum(ST.bad.values()))
        ST.report(allow_trivial=set(ST.n))
        return 0 if not sum(ST.bad.values()) else 1
    ok = report(args, args.parts)
    bad = 0
    if not args.no_children:
        bad = run_children(args)
        print(f'\nmain run {"OK" if ok else "FAILED"}; children failed: {bad}')
    return 0 if ok and not bad else 1


if __name__ == '__main__':
    code = main()
    sys.stdout.flush()
    os._exit(code)
