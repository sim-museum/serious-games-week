#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import json
import os
import random
import sys
import tempfile

os.environ['BIQ_RS_FIXES'] = '0'
os.environ['BIQ_LEAD_SIM_BUDGET'] = '1e9'
os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
os.environ.setdefault('BIQ_BID_SIM', '0')
os.environ.setdefault('BIQ_REASON_TEXT', '0')
TMP = tempfile.mkdtemp(prefix='diff_play_g_', dir=os.environ.get('TMPDIR'))
EMPTY = os.path.join(TMP, 'empty')
os.makedirs(EMPTY)
os.environ['BIQ_LEARNED_INFER_DIR'] = EMPTY
os.environ['BIQ_PLAY_INFER_DIR'] = EMPTY
for _v in ('BIQ_LEARNED_INFER', 'BIQ_PLAY_SYSTEM', 'BIQ_LEAD_SIM', 'MC_DEBUG_LOG', 'PLANNER_TRACE'):
    os.environ.pop(_v, None)
LOG_PY = os.path.join(TMP, 'mc_py.log')
LOG_RS = os.path.join(TMP, 'mc_rs.log')

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

import numpy as np
import diff_play_a as A
import diff_play_b as B
import play_wire as PW
from play_wire import board_to_wire
from backend import biq_rs as rs
from backend import dds as _dds
from backend import bid_sim, engine as EN, partner_model
import backend.config as CFG
from backend.bidding_systems import get_system
from backend.models import Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability

PARTS = ['pure', 'bid', 'lead', 'cardplay', 'dd', 'claim', 'mc', 'mc_rare', 'bid_sim', 'bid_teach', 'verbose']
ST = A.Stats()
SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
DATA_DIR = str(partner_model._DATA)
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']
SEATS = list(Seat)


def chk(name, py, rsf, nontrivial=None):
    return ST.check(name, py, rsf, nontrivial)

def bid_plain(b):
    return ('bid', b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def resp_plain(r):
    a = r.action
    if a is None:
        act = None
    elif isinstance(a, Bid):
        act = bid_plain(a)
    elif isinstance(a, Card):
        act = ('card', a.code52())
    else:
        raise AssertionError(f'unexpected action {a!r}')
    assert r.samples is None and r.hcp_estimate is None and r.shape_estimate is None
    c = r.candidates
    if c is None:
        cands = None
    elif all(isinstance(x, EN.BidCandidate) for x in c):
        for x in c:
            assert x.expected_tricks is None and x.expected_score is None and x.alert is False
        cands = ('bids', [(bid_plain(x.bid), x.score, x.explanation) for x in c])
    else:
        for x in c:
            assert isinstance(x, EN.CardCandidate) and x.expected_score is None
        cands = ('cards', [(x.card.code52(), x.score, x.expected_tricks) for x in c])
    return (act, cands, r.quality, r.who, r.auction_inferences, r.reason, r.reason_tag)


def py_state(e):
    return (e._initialized, e.dds is not None, e.current_system, e.cardplay_relax_inference, e.verbose, e.config_path)


def codes(cs):
    return [c.code52() for c in cs]


def cur_of(board):
    return list(board.current_trick.cards) if board.current_trick is not None else []

class Pair:

    def __init__(self, verbose=False, config_path=None):
        self.py = EN.BridgeEngine(config_path=config_path, verbose=verbose)
        self.rs = rs.RsEngine(SYSTEMS_DIR, DATA_DIR, config_path, verbose)

    def relax(self, n):
        self.py.cardplay_relax_inference = n
        self.rs.set_relax(n)

    def prefs(self, val):
        class _Prefs:
            pass

        class _Cfg:
            pass

        class _Mgr:
            pass

        if val == '<raise>':
            def gcm():
                raise RuntimeError('no config')
        else:
            p = _Prefs()
            if val != '<missing>':
                p.native_bidding_system = val
            c = _Cfg()
            c.preferences = p
            m = _Mgr()
            m.config = c

            def gcm():
                return m
        CFG.get_config_manager = gcm
        self.rs.set_prefs(None if val in ('<raise>', '<missing>', None) else val)

    def check_state(self, tag):
        chk(f'state {tag}', lambda: py_state(self.py), lambda: tuple(self.rs.state()), lambda v: True)


def clear_logs():
    for p in (LOG_PY, LOG_RS):
        if os.path.exists(p):
            os.remove(p)


def readlog(p):
    return open(p).read() if os.path.exists(p) else ''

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


def positions(args, per_file, seed, min_played=0, rand_contract=False):
    yield from A.gen_positions(corpus(args), per_file, seed, min_played, rand_contract)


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
            yield board, rec['system']


def hidden_variant(board, seat, mode):
    import copy
    b = copy.deepcopy(board)
    c = b.contract
    vis = {seat}
    if c is not None:
        vis.add(c.declarer.partner())
        if seat == c.declarer.partner():
            vis.add(c.declarer)
    for s in Seat:
        if s not in vis:
            if mode == 'none':
                b.hands.pop(s, None)
            else:
                b.hands[s] = Hand([])
    return b

def part_pure(args, rng):
    chk('SYSTEM_CONFIGS', lambda: list(EN.BridgeEngine.SYSTEM_CONFIGS.items()), lambda: rs.eng_system_configs(), lambda v: len(v) == 8)
    for verbose in (False, True):
        P = Pair(verbose=verbose, config_path='/x/y' if verbose else None)
        chk('get_available_systems', lambda: P.py.get_available_systems(), lambda: P.rs.get_available_systems(), lambda v: len(v) == 8)
        P.check_state('fresh')
        chk('is_ready fresh', lambda: P.py.is_ready, lambda: P.rs.is_ready(), lambda v: True)
        chk('initialize', lambda: P.py.initialize(), lambda: P.rs.initialize(), lambda v: True)
        chk('initialize again', lambda: P.py.initialize(), lambda: P.rs.initialize(), lambda v: True)
        P.check_state('initialized')
        chk('is_ready', lambda: P.py.is_ready, lambda: P.rs.is_ready(), lambda v: True)
        for name in ('Precision90M', 'SAYC', '', 'NoSuchSystem'):
            chk('set_bidding_system', lambda: P.py.set_bidding_system(name), lambda: P.rs.set_bidding_system(name), lambda v: True)
            chk('get_current_system', lambda: P.py.get_current_system(), lambda: P.rs.get_current_system(), lambda v: True)
        P.check_state('set system')
        P.py.cleanup()
        P.rs.cleanup()
        P.check_state('cleanup')
        chk('is_ready after cleanup', lambda: P.py.is_ready, lambda: P.rs.is_ready(), lambda v: True)
        P.py.initialize()
        P.rs.initialize()
        P.py.shutdown()
        P.rs.shutdown()
        P.check_state('shutdown')
    bid_sim.set_play_system(None)

    P = Pair()
    for _ in range(3000):
        level, suit = rng.randint(1, 7), Suit(rng.randrange(5))
        dbl, rdbl = rng.random() < .3, rng.random() < .15
        con = Contract(level=level, suit=suit, doubled=dbl, redoubled=rdbl, declarer=Seat(rng.randrange(4)))
        tr, vul = rng.randint(0, 13), rng.random() < .5
        chk('calculate_score', lambda: P.py.calculate_score(con, tr, vul),
            lambda: P.rs.calculate_score((level, int(suit), dbl, rdbl, int(con.declarer)), tr, vul), lambda v: v != 0)
    chk('calculate_score (no contract)', lambda: P.py.calculate_score(None, 9, False), lambda: P.rs.calculate_score(None, 9, False), lambda v: True)
    P.py.verbose = P.rs.set_verbose(True) or True
    chk('calculate_score (no contract, verbose)', lambda: P.py.calculate_score(None, 9, False), lambda: P.rs.calculate_score(None, 9, False), lambda v: True)

    def deal_py(n):
        b = P.py.random_deal(n)
        assert (b.auction, b.contract, b.tricks, b.current_trick, b.declarer_tricks, b.defense_tricks) == ([], None, [], None, 0, 0)
        return (int(b.board_number), int(b.dealer), b.vulnerability.value, [[c.code52() for c in b.hands[s].cards] for s in Seat])

    for n in list(range(1, 400)) + [0, 2 ** 31, 2 ** 32 - 1, 2 ** 32, 10 ** 6, -1, -5]:
        chk('random_deal(n)', lambda: deal_py(n), lambda: _deal_rs(P, n), lambda v: v[0] == n)
    for s in range(60):
        def py():
            np.random.seed(s)
            return deal_py(None)

        def rsf():
            rs.eng_np_seed(s)
            return _deal_rs(P, None)
        chk('random_deal(None)', py, rsf, lambda v: 1 <= v[0] < 1000)

    for board, info in positions(args, 3, 31):
        w = board_to_wire(board)
        chk('_all_hands_visible', lambda: EN.BridgeEngine._all_hands_visible(board), lambda: rs.eng_all_hands_visible(w), lambda v: True)
        for mode in ('none', 'empty'):
            hb = hidden_variant(board, info['to_play'], mode)
            hw = board_to_wire(hb)
            chk('_all_hands_visible (hidden)', lambda: EN.BridgeEngine._all_hands_visible(hb), lambda: rs.eng_all_hands_visible(hw), lambda v: True)

    systems = {n: get_system(n) for n in SYSNAMES}
    n_pos = 0
    for board, info in list(positions(args, args.per_file, 33)) + list(positions(args, max(1, args.per_file // 2), 34, rand_contract=True)):
        n_pos += 1
        w = board_to_wire(board)
        for sname in SYSNAMES + [None]:
            so = systems.get(sname)
            chk('_derive_hcp_constraints', lambda: [list(v) for v in EN._derive_hcp_constraints(board, so).values()], lambda: [list(v) for v in rs.eng_derive_hcp(w, sname, SYSTEMS_DIR)],
                lambda v: v != [[0, 37]] * 4)
            chk('_derive_shape_constraints', lambda: [sorted(([k, list(x)] for k, x in v.items())) for v in EN._derive_shape_constraints(board, so).values()],
                lambda: [sorted(([k, list(x)] for k, x in v)) for v in rs.eng_derive_shape(w, sname, SYSTEMS_DIR)], lambda v: v != [[]] * 4)
    for sname in SYSNAMES:
        so = systems[sname]
        for lvl in range(0, 8):
            for suit in [None, 0, 1, 2, 3, 4]:
                for kind in ('bid', 'pass', 'dbl', 'rdbl'):
                    for k in range(4):
                        bd = BoardState(dealer=Seat(k), vulnerability=Vulnerability.NONE, auction=[])
                        for _ in range(rng.randrange(0, 3)):
                            bd.auction.append(Bid.make_pass())
                        if kind == 'bid':
                            bd.auction.append(Bid(level=lvl, suit=None if suit is None else Suit(suit)))
                        elif kind == 'pass':
                            bd.auction.append(Bid.make_pass())
                        elif kind == 'dbl':
                            bd.auction.append(Bid.make_double())
                        else:
                            bd.auction.append(Bid.make_redouble())
                        bd.auction.append(Bid(level=rng.randint(1, 4), suit=Suit(rng.randrange(5))))
                        w = board_to_wire(bd)
                        chk('_derive_hcp (synthetic)', lambda: [list(v) for v in EN._derive_hcp_constraints(bd, so).values()],
                            lambda: [list(v) for v in rs.eng_derive_hcp(w, sname, SYSTEMS_DIR)], lambda v: v != [[0, 37]] * 4)
                        chk('_derive_shape (synthetic)', lambda: [sorted(([k, list(x)] for k, x in v.items())) for v in EN._derive_shape_constraints(bd, so).values()],
                            lambda: [sorted(([k, list(x)] for k, x in v)) for v in rs.eng_derive_shape(w, sname, SYSTEMS_DIR)], lambda v: v != [[]] * 4)
    for sname in (None, SYSNAMES[0]):
        bd = BoardState(dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, auction=[])
        w = board_to_wire(bd)
        so = systems.get(sname)
        chk('_derive_hcp (empty auction)', lambda: [list(v) for v in EN._derive_hcp_constraints(bd, so).values()], lambda: [list(v) for v in rs.eng_derive_hcp(w, sname, SYSTEMS_DIR)], lambda v: True)
        chk('_derive_shape (empty auction)', lambda: [list(v.items()) for v in EN._derive_shape_constraints(bd, so).values()], lambda: [list(v) for v in rs.eng_derive_shape(w, sname, SYSTEMS_DIR)], lambda v: True)

    n_calls = 0
    for board, info in list(positions(args, args.per_file, 35)) + list(positions(args, args.per_file, 36, rand_contract=True)) + list(positions(args, args.per_file, 37, min_played=20)):
        seat = info['to_play']
        cur = cur_of(board)
        hand = board.hands.get(seat)
        if not cur or not hand or not hand.cards:
            continue
        w = board_to_wire(board)
        lead = cur[0].suit
        follow = [c.code52() for c in hand.cards if c.suit == lead]
        legal = follow or [c.code52() for c in hand.cards]
        for _ in range(6):
            k = rng.randint(1, len(legal))
            tied = rng.sample(legal, k)
            if rng.random() < .15:
                tied = rng.sample([c.code52() for c in hand.cards], rng.randint(1, len(hand.cards)))
            declarer = board.contract.declarer if board.contract and rng.random() < .8 else rng.choice([None] + SEATS)
            ls = lead if rng.random() < .9 else rng.choice([None] + [Suit(i) for i in range(4)])
            seat_ = seat if rng.random() < .9 else rng.choice(SEATS)
            lis = None if rng.random() < .4 else (follow if rng.random() < .7 else rng.sample(legal, min(len(legal), 3)))
            n_calls += 1
            chk('_position_override_card',
                lambda: EN._position_override_card(tied, board, seat_, cur, ls, declarer, legal_in_suit=lis),
                lambda: rs.eng_position_override(tied, w, int(seat_), codes(cur), None if ls is None else int(ls), None if declarer is None else int(declarer), lis),
                lambda v: v is not None)
    for i in range(1500):
        deck = list(range(52))
        rng.shuffle(deck)
        hands = {Seat(k): Hand([Card.from_code52(c) for c in deck[13 * k:13 * k + 13]]) for k in range(4)}
        decl = Seat(rng.randrange(4))
        con = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(5)), doubled=False, redoubled=False, declarer=decl)
        me = decl.next() if rng.random() < .5 else decl.next().next().next()
        partner = me.partner()
        board = BoardState(dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, hands=hands, auction=[], contract=con)
        pcards = hands[partner].cards
        hon = [c for c in pcards if c.rank.value <= 1]
        led = rng.choice(hon) if hon and rng.random() < .6 else rng.choice(pcards)
        hands[partner].cards.remove(led)
        cur = [led]
        opp = hands[partner.next()]
        follow = [c for c in opp.cards if c.suit == led.suit]
        second = rng.choice(follow or opp.cards)
        opp.cards.remove(second)
        cur.append(second)
        if rng.random() < .3:
            mine = [c for c in hands[me].cards if c.suit == led.suit]
            if len(mine) >= 2:
                pl = rng.choice(mine)
                hands[me].cards.remove(pl)
                tk = Trick(leader=me)
                tk.cards = [pl]
                board.tricks.append(tk)
        w = board_to_wire(board)
        hand = hands[me]
        follow = [c.code52() for c in hand.cards if c.suit == led.suit]
        legal = follow or [c.code52() for c in hand.cards]
        for _ in range(3):
            tied = rng.sample(legal, rng.randint(1, len(legal)))
            lis = None if rng.random() < .5 else follow
            chk('_position_override_card (synthetic defender)', lambda: EN._position_override_card(tied, board, me, cur, led.suit, decl, legal_in_suit=lis),
                lambda: rs.eng_position_override(tied, w, int(me), codes(cur), int(led.suit), int(decl), lis), lambda v: v is not None)
    bd0 = BoardState(dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, hands={Seat.NORTH: Hand.from_pbn('AK.QJ.T9.8765432')}, auction=[],
                     contract=Contract(level=3, suit=Suit.NOTRUMP, doubled=False, redoubled=False, declarer=Seat.EAST))
    w0 = board_to_wire(bd0)
    chk('_position_override_card (leading)', lambda: EN._position_override_card([0, 1], bd0, Seat.SOUTH, [], Suit.SPADES, Seat.EAST),
        lambda: rs.eng_position_override([0, 1], w0, 2, [], 0, 1, None), lambda v: True)
    discards = [Card.from_code52(13 * 1 + 7)]
    chk('_position_override_card (no hand, discard)', lambda: EN._position_override_card([2, 3, 30], bd0, Seat.SOUTH, discards, Suit.HEARTS, Seat.EAST),
        lambda: rs.eng_position_override([2, 3, 30], w0, 2, codes(discards), 1, 1, None), lambda v: True)
    discards = [Card.from_code52(0)]
    chk('_position_override_card (no hand, honour lead)', lambda: EN._position_override_card([14, 15], bd0, Seat.SOUTH, [Card.from_code52(0)], Suit.SPADES, Seat.EAST),
        lambda: rs.eng_position_override([14, 15], w0, 2, [0], 0, 1, None), lambda v: True)
    chk('_position_override_card (no tied)', lambda: EN._position_override_card([], board, seat, cur, Suit.HEARTS, Seat.NORTH),
        lambda: rs.eng_position_override([], w, int(seat), codes(cur), 1, 0, None), lambda v: True)


def _deal_rs(P, n):
    t = P.rs.random_deal(n)
    return (int(t[0]), int(t[1]), t[2], [list(h) for h in t[3]])

def finished(auction):
    if len(auction) == 4 and all(b.is_pass for b in auction):
        return True
    k = next((i for i, b in enumerate(auction) if not b.is_pass), None)
    return k is not None and len(auction) >= k + 4 and all(b.is_pass for b in auction[-3:])


def prefs_cycle(sysname):
    return [sysname, sysname, sysname, '', None, '<missing>', '<raise>']


def part_bid(args, rng):
    P = Pair()
    n = 0
    for path in corpus(args):
        for rec in PW.records(path, args.bid_per_file):
            hs = rec['pbn'][2:].split(' ')
            hands = {Seat(i): Hand.from_pbn(hs[i]) for i in range(4)}
            dealer, vul = Seat.from_char(rec['dealer']), Vulnerability(rec['vul'])
            auction = []
            for call, alert, expl, reason in rec['calls']:
                if call == 'ERR':
                    break
                b = Bid.from_str(call)
                b.alert, b.explanation, b.rule_reason = alert, expl, reason
                auction.append(b)
            ks = sorted(set(rng.randrange(0, len(auction) + 1) for _ in range(3)))
            for k in ks:
                if finished(auction[:k]):
                    continue
                seat = Seat((int(dealer) + k) % 4)
                board = BoardState(dealer=dealer, vulnerability=vul, hands=hands, auction=list(auction[:k]))
                w = board_to_wire(board)
                P.prefs(prefs_cycle(rec['system'])[n % 7])
                n += 1
                bad0 = ST.bad['get_bid']
                chk('get_bid', lambda: bid_norm(resp_plain(P.py.get_bid(board, seat))), lambda: bid_norm(resp_plain_rs(P.rs.get_bid(w, int(seat)))),
                    lambda v: v[0] is not None and v[3].startswith('Native ('))
                if ST.bad['get_bid'] != bad0:
                    print(f'  position: system {rec["system"]} seed {rec["seed"]} #{rec["i"]} call {k} seat {seat.name} prefs '
                          f'{prefs_cycle(rec["system"])[(n - 1) % 7]!r} hand {hands[seat].to_pbn()} auction {[b.to_str() for b in board.auction]}')
    P.prefs('SAYC')
    board = BoardState(dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, hands={Seat.NORTH: Hand([])}, auction=[])
    w = board_to_wire(board)
    chk('get_bid (empty hand)', lambda: resp_plain(P.py.get_bid(board, Seat.NORTH)), lambda: resp_plain_rs(P.rs.get_bid(w, 0)), lambda v: v[3] == 'NoHand')
    chk('get_bid (no hand)', lambda: resp_plain(P.py.get_bid(board, Seat.EAST)), lambda: resp_plain_rs(P.rs.get_bid(w, 1)), lambda v: v[3] == 'NoHand')
    for path in corpus(args)[:2]:
        for rec in PW.records(path, 6):
            hs = rec['pbn'][2:].split(' ')
            hands = {Seat(i): Hand.from_pbn(hs[i]) for i in range(4)}
            board = BoardState(dealer=Seat.from_char(rec['dealer']), vulnerability=None, hands=hands, auction=[])
            w = board_to_wire(board)
            seat = board.dealer
            chk('get_bid (vulnerability None)', lambda: resp_plain(P.py.get_bid(board, seat)), lambda: resp_plain_rs(P.rs.get_bid(w, int(seat))), lambda v: True)
    P.prefs('SAYC')


def bid_norm(r):
    if isinstance(r[3], str) and r[3].startswith('NativeError'):
        return (r[0], r[1], r[2], 'NativeError', r[4], r[5], r[6])
    return r


def resp_plain_rs(t):
    return (t[0], t[1], t[2], t[3], t[4], t[5], t[6])

WHO = {}


def part_lead(args, rng):
    P = Pair()
    from backend import lead_sim as LS
    for enabled in (False, True):
        LS.set_enabled(enabled)
        rs.ls_setting('set_enabled', json.dumps([enabled]))
        per = args.lead_per_file if enabled else args.lead_per_file * 5
        for sysname in ([None, 'Precision90M'] if enabled else [None]):
            bid_sim.set_play_system(sysname)
            P.rs.set_bidding_system(sysname or '')
            P.py.current_system = sysname or ''
            P.py.set_bidding_system(sysname or '')
            for rc in (False, True):
                for board, _s in opening_positions(args, per if not rc else max(1, per // 2), 41 + int(rc), rand_contract=rc):
                    w = board_to_wire(board)
                    v = chk(f'get_opening_lead [sim={"on" if enabled else "off"}]', lambda: resp_plain(P.py.get_opening_lead(board)), lambda: resp_plain_rs(P.rs.get_opening_lead(w)),
                            lambda v: v[0] is not None)
                    if v is not None:
                        WHO[v[3]] = WHO.get(v[3], 0) + 1
    print('  get_opening_lead who:', WHO)
    LS.set_enabled(False)
    rs.ls_setting('set_enabled', json.dumps([False]))
    board, _ = next(opening_positions(args, 1, 5))
    import copy
    b2 = copy.deepcopy(board)
    b2.contract = None
    chk('get_opening_lead (no contract)', lambda: resp_plain(P.py.get_opening_lead(b2)), lambda: resp_plain_rs(P.rs.get_opening_lead(board_to_wire(b2))), lambda v: v[3] == 'NoContract')
    b3 = copy.deepcopy(board)
    b3.hands.pop(b3.contract.declarer.next())
    chk('get_opening_lead (no hand)', lambda: resp_plain(P.py.get_opening_lead(b3)), lambda: resp_plain_rs(P.rs.get_opening_lead(board_to_wire(b3))), lambda v: v[3] == 'NoHand')
    b4 = copy.deepcopy(board)
    b4.vulnerability = None
    chk('get_opening_lead (vulnerability None)', lambda: resp_plain(P.py.get_opening_lead(b4)), lambda: resp_plain_rs(P.rs.get_opening_lead(board_to_wire(b4))), lambda v: v[3] == 'Error')
    b5 = copy.deepcopy(board)
    b5.hands[b5.contract.declarer.next()] = Hand([])
    chk('get_opening_lead (empty hand)', lambda: resp_plain(P.py.get_opening_lead(b5)), lambda: resp_plain_rs(P.rs.get_opening_lead(board_to_wire(b5))), lambda v: True)
    P.py.verbose = True
    P.rs.set_verbose(True)
    chk('get_opening_lead (verbose error)', lambda: resp_plain(P.py.get_opening_lead(b4)), lambda: resp_plain_rs(P.rs.get_opening_lead(board_to_wire(b4))), lambda v: v[3] == 'Error')
    bid_sim.set_play_system(None)

CFG_OFF = (False,) * 12


def part_cardplay(args, rng):
    P = Pair()
    P.py.initialize()
    P.rs.initialize()
    allpos = list(positions(args, args.per_file, 51)) + list(positions(args, args.per_file // 2, 52, rand_contract=True))
    for cfg_name, cfg in (('default', B.CFG_DEFAULT), ('planner off', CFG_OFF), ('random', None)):
        for board, info in allpos:
            c = cfg if cfg is not None else tuple(rng.random() < .5 for _ in range(12))
            B.set_cfg(c)
            seat = info['to_play']
            cur = cur_of(board)
            w = board_to_wire(board)
            for variant in range(4):
                bd, wd, cc = board, w, cur
                if variant == 1:
                    bd = hidden_variant(board, seat, 'none' if rng.random() < .5 else 'empty')
                    wd = board_to_wire(bd)
                elif variant == 2:
                    cc = cur[:-1] if cur and rng.random() < .5 else (cur + [Card.from_code52(rng.randrange(52))] if rng.random() < .3 else cur)
                elif variant == 3:
                    import copy
                    bd = copy.deepcopy(board)
                    bd.hands.pop(rng.choice([x for x in Seat if x != seat]), None)
                    wd = board_to_wire(bd)
                py_cur = cc if cc else None
                rs_cur = codes(cc) if cc else None
                chk(f'get_card_play [{cfg_name}]', lambda: resp_plain(P.py.get_card_play(bd, seat, py_cur)), lambda: resp_plain_rs(P.rs.get_card_play(wd, int(seat), rs_cur)),
                    lambda v: v[0] is not None)
                chk(f'get_dd_card_play [{cfg_name}]', lambda: resp_plain(P.py.get_dd_card_play(bd, seat, py_cur)), lambda: resp_plain_rs(P.rs.get_dd_card_play(wd, int(seat), rs_cur)),
                    lambda v: v[0] is not None)
        P.check_state(f'cardplay {cfg_name}')
    B.set_cfg(B.CFG_DEFAULT)
    seen = {}
    for board, info in allpos[:400]:
        seat = info['to_play']
        r = P.py.get_card_play(board, seat, cur_of(board) or None)
        seen[r.who] = seen.get(r.who, 0) + 1
    print('  get_card_play who:', seen)
    P.py.cleanup()
    P.rs.cleanup()
    board, info = allpos[0]
    w = board_to_wire(board)
    chk('get_dd_card_play (re-init)', lambda: resp_plain(P.py.get_dd_card_play(board, info['to_play'], cur_of(board) or None)),
        lambda: resp_plain_rs(P.rs.get_dd_card_play(w, int(info['to_play']), codes(cur_of(board)) or None)), lambda v: True)
    P.check_state('re-init')

def equal_hands(board):
    if any(board.hands.get(s) is None for s in Seat):
        return False
    sizes = {len(board.hands[s].cards) for s in Seat}
    return len(sizes) == 1 and min(sizes) >= 2


def part_dd(args, rng):
    import copy
    P = Pair()
    for board, info in list(positions(args, args.dd_per_file, 61)) + list(positions(args, max(1, args.dd_per_file // 2), 62, rand_contract=True)):
        variants = []
        if equal_hands(board):
            variants.append(board)
        full = copy.deepcopy(board)
        full.tricks, full.current_trick = [], None
        for s in Seat:
            full.hands[s] = Hand(list(info['original_hands'][s].cards))
        variants.append(full)
        for mode in ('none', 'empty'):
            hb = hidden_variant(board, info['to_play'], mode)
            if not EN.BridgeEngine._all_hands_visible(hb):
                variants.append(hb)
        for b in variants:
            wb = board_to_wire(b)
            P.py.cleanup()
            P.rs.cleanup()
            chk('analyze_double_dummy', lambda: P.py.analyze_double_dummy(b), lambda: P.rs.analyze_double_dummy(wb), lambda v: v != {})
            P.check_state('after analyze')
            P.py.cleanup()
            P.rs.cleanup()
            suit, seat = Suit(rng.randrange(5)), Seat(rng.randrange(4))
            chk('get_dd_tricks', lambda: P.py.get_dd_tricks(b, suit, seat), lambda: P.rs.get_dd_tricks(wb, int(suit), int(seat)), lambda v: v is not None)
            P.check_state('after get_dd_tricks')
    hands = {Seat.NORTH: Hand.from_pbn('AKQJT98765432.-.-.-'), Seat.EAST: Hand.from_pbn('-.AKQJT98765432.-.-'),
             Seat.SOUTH: Hand.from_pbn('-.-.AKQJT98765432.-'), Seat.WEST: Hand.from_pbn('-.-.-.AKQJT98765432')}
    bd = BoardState(dealer=Seat.NORTH, vulnerability=Vulnerability.NONE, hands=hands)
    wb = board_to_wire(bd)
    assert len(bd.to_pbn_deal()) == 81
    P.py.initialize()
    P.rs.initialize()
    chk('analyze_double_dummy (81-byte pbn)', lambda: P.py.analyze_double_dummy(bd), lambda: P.rs.analyze_double_dummy(wb), lambda v: True)
    chk('get_dd_tricks (81-byte pbn)', lambda: P.py.get_dd_tricks(bd, Suit.SPADES, Seat.NORTH), lambda: P.rs.get_dd_tricks(wb, 0, 0), lambda v: True)

def part_claim(args, rng):
    P = Pair()
    gens = [positions(args, args.claim_per_file, 71, min_played=36), positions(args, args.claim_per_file, 72, min_played=30, rand_contract=True),
            positions(args, args.claim_per_file // 2, 73, min_played=0)]
    for g in gens:
        for board, info in g:
            variants = [board]
            import copy
            full = copy.deepcopy(board)
            for s in Seat:
                full.hands[s] = Hand(list(info['original_hands'][s].cards))
            variants.append(full)
            if board.tricks:
                nb = copy.deepcopy(board)
                nb.tricks[-1].winner = None
                variants.append(nb)
            for b in variants:
                w = board_to_wire(b)
                chk('can_claim_remaining', lambda: _claim_plain(P.py.can_claim_remaining(b)), lambda: _claim_rs(P.rs.can_claim_remaining(w)), lambda v: v is not None)
    board, info = next(iter(positions(args, 1, 74, min_played=40)))
    nb = copy.deepcopy(board)
    nb.contract = None
    chk('can_claim_remaining (no contract)', lambda: _claim_plain(P.py.can_claim_remaining(nb)), lambda: _claim_rs(P.rs.can_claim_remaining(board_to_wire(nb))), lambda v: True)
    P.py.cleanup()
    P.rs.cleanup()
    chk('can_claim_remaining (cleanup, dds None)', lambda: _claim_plain(P.py.can_claim_remaining(board)), lambda: _claim_rs(P.rs.can_claim_remaining(board_to_wire(board))), lambda v: True)


def _claim_plain(c):
    return None if c is None else tuple(c)


def _claim_rs(c):
    return None if c is None else tuple(c)

def mc_call(P, board, seat, cur_py, cur_rs, ns, seed, verbose_log=True):
    w = board_to_wire(board)
    clear_logs()

    tiny = max((len(h.cards) for h in board.hands.values()), default=0) <= 2

    def py():
        if tiny:
            random.seed(seed)
            try:
                P.py.get_mc_card_play(board, seat, cur_py, ns)
            except Exception:
                pass
        random.seed(seed)
        os.environ['MC_DEBUG_LOG'] = LOG_PY
        try:
            try:
                r = ('ok', resp_plain(P.py.get_mc_card_play(board, seat, cur_py, ns)))
            except Exception as e:
                r = ('exc', type(e).__name__)
        finally:
            os.environ.pop('MC_DEBUG_LOG', None)
        return (r, random.random(), readlog(LOG_PY), py_state(P.py))

    def rsf():
        if tiny:
            rs.rust_random_seed(seed)
            try:
                P.rs.get_mc_card_play(w, int(seat), cur_rs, ns)
            except RuntimeError:
                pass
        rs.rust_random_seed(seed)
        os.environ['MC_DEBUG_LOG'] = LOG_RS
        try:
            try:
                r = ('ok', resp_plain_rs(P.rs.get_mc_card_play(w, int(seat), cur_rs, ns)))
            except RuntimeError:
                r = ('exc', None)
        finally:
            os.environ.pop('MC_DEBUG_LOG', None)
        return (r, rs.rust_random_next(), readlog(LOG_RS), tuple(P.rs.state()))
    return py, rsf


def mc_norm(v):
    r, nxt, log, st = v
    if r[0] == 'exc':
        r = ('exc', None)
    return (r, nxt, log, st)


def part_mc(args, rng):
    P = Pair()
    seed = 1000
    for cfg_name, cfg in (('planner off', CFG_OFF), ('default', B.CFG_DEFAULT)):
        B.set_cfg(cfg)
        allpos = list(positions(args, args.mc_per_file, 81 if cfg is CFG_OFF else 82)) + \
            list(positions(args, max(1, args.mc_per_file // 2), 83, rand_contract=True))
        for board, info in allpos:
            seat = info['to_play']
            cur = cur_of(board)
            k = rng.random()
            ns = rng.choice([4, 6, 8, 10, 16])
            relax = 0 if k < .6 else rng.choice([1, 2, 4, 8])
            P.relax(relax)
            P.py.current_system = rng.choice(['DEFAULT', info['system'], 'Precision90M', 'StandardFrench', 'NoSuch'])
            P.rs.set_bidding_system(P.py.current_system)
            P.py.set_bidding_system(P.py.current_system)
            seed += 1
            py_, rsf_ = mc_call(P, board, seat, cur or None, codes(cur) or None, ns, seed)
            if cfg is CFG_OFF and seed % 40 == 0:
                os.environ['PLANNER_TRACE'] = '1'
            chk(f'get_mc_card_play [{cfg_name}]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok' and v[0][1][3] == 'MC')
            os.environ.pop('PLANNER_TRACE', None)
    P.relax(0)
    B.set_cfg(B.CFG_DEFAULT)
    for board, info in list(positions(args, max(2, args.mc_per_file // 3), 84, min_played=2)):
        seat = info['to_play']
        cur = cur_of(board)
        seed += 1
        py_, rsf_ = mc_call(P, board, seat, cur or None, codes(cur) or None, 6, seed)
        chk('get_mc_card_play [default, any who]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok')
    B.set_cfg(CFG_OFF)
    for board, info in list(positions(args, args.mc_n, 85, min_played=4)):
        seat = info['to_play']
        cur = cur_of(board)
        seed += 1
        py_, rsf_ = mc_call(P, board, seat, cur or None, codes(cur) or None, 40, seed)
        chk('get_mc_card_play [40 samples]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok' and v[0][1][3] == 'MC')
    for board, info in list(positions(args, args.mc_per_file, 86, min_played=2)):
        seat = info['to_play']
        for mode in ('none', 'empty'):
            hb = hidden_variant(board, seat, mode)
            cur = cur_of(hb)
            seed += 1
            py_, rsf_ = mc_call(P, hb, seat, cur or None, codes(cur) or None, 6, seed)
            chk(f'get_mc_card_play [hidden {mode}]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok')
    B.set_cfg(B.CFG_DEFAULT)


def part_mc_rare(args, rng):
    import copy
    P = Pair()
    B.set_cfg(CFG_OFF)
    seed = 50000
    logs = {}
    for board, info in list(positions(args, args.mc_per_file, 91, min_played=3)) + list(positions(args, args.mc_per_file, 92, min_played=3, rand_contract=True)):
        seat = info['to_play']
        cur = cur_of(board)
        c = board.contract
        dummy = c.declarer.partner()
        for variant in ('drop-hand', 'full-unknown', 'extra-card', 'cur-short', 'cur-none', 'cur-extra', 'dummy-extra', 'no-contract', 'dup'):
            b = copy.deepcopy(board)
            cc = list(cur)
            if variant == 'drop-hand':
                b.hands.pop(rng.choice([x for x in Seat if x != seat]), None)
            elif variant == 'full-unknown':
                for s in Seat:
                    if s not in (seat, dummy):
                        b.hands[s] = Hand(list(info['original_hands'][s].cards))
            elif variant in ('extra-card', 'dummy-extra'):
                tgt = seat if variant == 'extra-card' else dummy
                if tgt == seat and seat == dummy:
                    continue
                others = [s for s in Seat if s not in (seat, dummy) and b.hands.get(s) and b.hands[s].cards]
                if not others:
                    continue
                o = rng.choice(others)
                card = b.hands[o].cards.pop()
                b.hands[tgt].cards.append(card)
            elif variant == 'cur-short':
                if not cc:
                    continue
                cc = cc[:-1]
            elif variant == 'cur-none':
                if not cc:
                    continue
                cc = []
            elif variant == 'cur-extra':
                cc = cc + [Card.from_code52(rng.randrange(52))]
                if len(cc) > 3:
                    continue
            elif variant == 'no-contract':
                b.contract = None
            elif variant == 'dup':
                b.hands[seat].cards.append(Card.from_code52(b.hands[seat].cards[0].code52()))
            seed += 1
            P.relax(rng.choice([0, 0, 3]))
            P.py.current_system = 'Precision90M'
            P.rs.set_bidding_system('Precision90M')
            P.py.set_bidding_system('Precision90M')
            py_, rsf_ = mc_call(P, b, seat, cc or None, codes(cc) or None, 5, seed)
            bad0 = ST.bad[f'get_mc_card_play [{variant}]']
            v = chk(f'get_mc_card_play [{variant}]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok')
            if ST.bad[f'get_mc_card_play [{variant}]'] != bad0 and os.environ.get('G_DUMP'):
                import pickle
                if os.environ.get('G_DUMP') and True:
                    print('  replay python x2, rust x2:', [mc_norm(py_())[0][1][1] for _ in range(2)], [mc_norm(rsf_())[0][1][1] for _ in range(2)])
                pickle.dump((b, seat, cc, seed, P.py.current_system, P.py.cardplay_relax_inference), open(os.environ['G_DUMP'], 'wb'))
            if v is not None:
                for line in v[2].splitlines():
                    key = line.split(' ')[0].split('=')[0].split(':')[0]
                    logs[key] = logs.get(key, 0) + 1
                logs['who:' + str(v[0][1][3] if v[0][0] == 'ok' else 'exc')] = logs.get('who:' + str(v[0][1][3] if v[0][0] == 'ok' else 'exc'), 0) + 1
    print('  MC branch / who counts:', dict(sorted(logs.items())))
    B.set_cfg(B.CFG_DEFAULT)
    P.relax(0)


def part_verbose(args, rng):
    P = Pair(verbose=True)
    B.set_cfg(CFG_OFF)
    seed = 70000
    for board, info in list(positions(args, 3, 95, min_played=2)):
        seat = info['to_play']
        cur = cur_of(board)
        seed += 1
        py_, rsf_ = mc_call(P, board, seat, cur or None, codes(cur) or None, 4, seed)
        chk('get_mc_card_play [verbose]', lambda: mc_norm(py_()), lambda: mc_norm(rsf_()), lambda v: v[0][0] == 'ok')
        w = board_to_wire(board)
        chk('get_card_play [verbose]', lambda: resp_plain(P.py.get_card_play(board, seat, cur or None)), lambda: resp_plain_rs(P.rs.get_card_play(w, int(seat), codes(cur) or None)), lambda v: True)
    B.set_cfg(B.CFG_DEFAULT)


CHILD_RC = []


def child(part, env, extra):
    import subprocess
    e = dict(os.environ)
    e.update(env)
    r = subprocess.run([sys.executable, os.path.abspath(__file__), '--parts', part] + extra, env=e)
    return r.returncode


def part_bid_sim(args, rng):
    rc = child('bid', {'BIQ_BID_SIM': '1'}, ['--bid-per-file', str(max(1, args.bid_per_file // 6)), '--seeds', ','.join(map(str, args.seeds))])
    CHILD_RC.append(rc)


def part_bid_teach(args, rng):
    rc = child('bid', {'BIQ_REASON_TEXT': '1'}, ['--bid-per-file', str(max(1, args.bid_per_file // 3)), '--seeds', ','.join(map(str, args.seeds))])
    CHILD_RC.append(rc)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=60)
    ap.add_argument('--seeds', default='15,16')
    ap.add_argument('--parts', default=','.join(PARTS))
    ap.add_argument('--corpus-dir', default=None)
    ap.add_argument('--bid-per-file', type=int, default=150)
    ap.add_argument('--lead-per-file', type=int, default=3)
    ap.add_argument('--dd-per-file', type=int, default=15)
    ap.add_argument('--claim-per-file', type=int, default=40)
    ap.add_argument('--mc-per-file', type=int, default=60)
    ap.add_argument('--mc-n', type=int, default=8)
    args = ap.parse_args()
    args.seeds = [int(s) for s in args.seeds.split(',')]
    rng = random.Random(4242)
    for part in args.parts.split(','):
        print('---', part)
        sys.stdout.flush()
        globals()['part_' + part](args, rng)
    allow = {'state fresh', 'calculate_score (no contract)', 'calculate_score (no contract, verbose)', 'get_opening_lead (empty hand)',
             'can_claim_remaining (no contract)', 'can_claim_remaining (cleanup, dds None)', '_derive_hcp (empty auction)',
             '_derive_shape (empty auction)', '_position_override_card (no tied)', '_position_override_card (leading)',
             '_position_override_card (no hand, discard)', '_position_override_card (no hand, honour lead)', 'get_dd_card_play (re-init)', 'analyze_double_dummy (81-byte pbn)', 'get_dd_tricks (81-byte pbn)'}
    ok = ST.report(allow_trivial=allow | {k for k in ST.n if k.startswith('state ')})
    if any(CHILD_RC):
        print('child runs failed:', CHILD_RC)
        ok = False
    sys.stdout.flush()
    return 0 if ok else 1


if __name__ == '__main__':
    code = main()
    sys.stdout.flush()
    os._exit(code)
