#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import io
import json
import os
import random
import subprocess
import sys
import time

os.environ['BIQ_RS_FIXES'] = '0'
os.environ['BIQ_BID_SIM_BUDGET'] = '1e9'
os.environ.setdefault('BIQ_BID_SIM', '1')
os.environ.setdefault('BIQ_REASON_TEXT', '0')
os.environ.pop('BIQ_PLAY_SYSTEM', None)

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)

from backend import biq_rs, bid_sim, native_bidder as nb, partner_model, side_systems
from backend import auction_context as _actx
from backend.bidding_systems import get_system
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

SYSTEMS_DIR = os.path.join(APP, 'backend', 'data', 'systems')
DATA_DIR = str(partner_model._DATA)
CORPUS = os.path.join(HERE, '..', 'corpus', 'bid')
if not os.path.isdir(CORPUS):
    CORPUS = '/home/user/sgw/FRI/bridgeIQ/rust/corpus/bid'
SYSNAMES = ['SAYC', 'TwoOverOne', 'Precision90M', 'StandardAcol', 'StandardFrench', 'Rival']
FAR = 1e9


def bidw(b):
    return [b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble, bool(b.alert),
            b.explanation, b.rule_reason]


def canon(x):
    if isinstance(x, Bid):
        return ['Bid'] + [canon(y) for y in bidw(x)]
    if isinstance(x, bool) or x is None or isinstance(x, str):
        return x
    if isinstance(x, (Suit, Seat)):
        return int(x)
    if isinstance(x, int):
        return x
    if isinstance(x, float):
        return ('f', x.hex())
    if isinstance(x, (list, tuple)):
        return [canon(y) for y in x]
    if isinstance(x, dict):
        return {str(k): canon(v) for k, v in x.items()}
    return x


def canon_rs(x):
    if isinstance(x, bool) or x is None or isinstance(x, str):
        return x
    if isinstance(x, int):
        return x
    if isinstance(x, float):
        return ('f', x.hex())
    if isinstance(x, list):
        return [canon_rs(y) for y in x]
    if isinstance(x, dict):
        return {k: canon_rs(v) for k, v in x.items()}
    return x


def norm(x):
    if isinstance(x, tuple):
        if len(x) == 2 and x[0] == 'f':
            return list(x)
        return [norm(y) for y in x]
    if isinstance(x, list):
        return [norm(y) for y in x]
    if isinstance(x, dict):
        return {k: norm(v) for k, v in x.items()}
    return x


class T:
    def __init__(self, show):
        self.n = {}
        self.bad = {}
        self.exc = {}
        self.show = show
        self.shown = 0
        self.t = {}

    def check(self, name, py, rs, where=''):
        self.n[name] = self.n.get(name, 0) + 1
        if norm(py) != norm(rs):
            self.bad[name] = self.bad.get(name, 0) + 1
            if self.shown < self.show:
                self.shown += 1
                print(f'FAIL {name} {where}\n  python {py!r:.600}\n  rust   {rs!r:.600}')

    def report(self):
        tot = 0
        for k in sorted(self.n):
            b = self.bad.get(k, 0)
            tot += b
            print(f'{"OK  " if b == 0 else "DIFF"} {k}: {self.n[k]} checks, {b} mismatches, {self.exc.get(k, 0)} python exceptions')
        print(f'TOTAL mismatches {tot}')
        return tot


def rs_call(name, hand_codes, seat, dealer, vul, auction, system_name, args=None):
    st, val = biq_rs.sim_call(name, hand_codes, int(seat), int(dealer), vul.value, [tuple(bidw(b)) for b in auction],
                              system_name, SYSTEMS_DIR, DATA_DIR, json.dumps(args if args is not None else {}))
    if st == 'ok':
        return ('ok', canon_rs(json.loads(val)))
    return ('exc', '<exc>')


def py_call(f, *a):
    try:
        return canon(f(*a))
    except Exception:
        return '<exc>'


def setting(name, args=None):
    return json.loads(biq_rs.sim_setting(name, json.dumps(args if args is not None else []), SYSTEMS_DIR))


def records(paths, per_file=0):
    for p in paths:
        data = subprocess.run(['zstd', '-dc', p], capture_output=True, check=True).stdout.decode('utf-8')
        n = 0
        for line in io.StringIO(data):
            yield json.loads(line)
            n += 1
            if per_file and n >= per_file:
                break


def layout_py(lay):
    return [list(lay.get(s, [])) for s in (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)]

def unit_tests(t, a):
    for level in range(1, 8):
        for suit in range(5):
            for tricks in range(14):
                for vul in (False, True):
                    for dbl in range(3):
                        py = bid_sim.duplicate_score(level, Suit(suit), tricks, vul, dbl)
                        rs = rs_call('duplicate_score', [], 0, 0, Vulnerability.NONE, [], 'SAYC', [level, suit, tricks, vul, dbl])
                        t.check('duplicate_score', canon(py), rs[1], (level, suit, tricks, vul, dbl))
    rng = random.Random(5)
    diffs = [0, 10, 19, 20, 49.99, 50, 90, 4000, -20, -4000, -3999.5, 1e5, -1e5, 0.0, -0.0, 21.5]
    diffs += [rng.uniform(-4500, 4500) for _ in range(300)] + [rng.randrange(-4200, 4200) * 1.0 for _ in range(100)]
    for d in diffs:
        t.check('_imp', canon(bid_sim._imp(d)), rs_call('imp', [], 0, 0, Vulnerability.NONE, [], 'SAYC', [d])[1], d)
    for b in [Bid(is_pass=True), Bid(is_double=True), Bid(is_redouble=True)] + \
            [Bid(level=l, suit=Suit(s)) for l in range(1, 8) for s in range(5)]:
        t.check('_key', bid_sim._key(b), rs_call('key', [], 0, 0, Vulnerability.NONE, [], 'SAYC', [bidw(b)])[1], bidw(b))
    import hashlib
    for s in ['', 'a', 'abc', 'x' * 55, 'x' * 56, 'x' * 63, 'x' * 64, 'x' * 65, 'x' * 119, '0,1,2|1C 1S|3'] + [''.join(rng.choice('abc,|0123 ') for _ in range(rng.randrange(0, 200))) for _ in range(100)]:
        t.check('sha1', hashlib.sha1(s.encode()).hexdigest(), json.loads(biq_rs.sim_setting('sha1', json.dumps([s]), SYSTEMS_DIR)), s)
    vuls = list(Vulnerability)
    risks = ['0', 'roll', 'esc', '1']
    seats = [Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST]
    strains = ['S', 'H', 'D', 'C', 'NT']
    for i in range(a.robust):
        tab = {s.name[0]: {st: rng.randrange(0, 14) for st in strains} for s in seats}
        if i % 11 == 0:
            for _ in range(rng.randrange(1, 6)):
                tab[rng.choice('NESW')].pop(rng.choice(strains), None)
        if i % 37 == 0:
            tab.pop(rng.choice('NESW'), None)
        level = rng.randrange(1, 8)
        suit = Suit(rng.randrange(5))
        decl = rng.choice(seats)
        dbl = rng.choice([0, 0, 1, 1, 2])
        contract = None if i % 29 == 0 else (level, suit, decl, dbl)
        vul = rng.choice(vuls)
        noise = rng.random() < 0.8
        comp = rng.choice([None, True, False])
        risk = rng.choice(risks)
        down = rng.choice([None, True, False])
        py = py_call(bid_sim.robust_result, contract, tab, vul, noise, comp, risk, down)
        py = ('exc', None) if py == '<exc>' else ('ok', py)
        cj = None if contract is None else [level, int(suit), int(decl), dbl]
        rs = rs_call('robust_result', [], 0, 0, Vulnerability.NONE, [], 'SAYC',
                     {'contract': cj, 'tab': tab, 'vul': vul.value, 'noise': noise, 'competent_ns': comp, 'risk': risk, 'down': down})
        if py[0] == 'exc':
            t.exc['robust_result'] = t.exc.get('robust_result', 0) + 1
            t.check('robust_result', py[0], rs[0], (cj, vul.value, noise, comp, risk, down))
        else:
            t.check('robust_result', py[1], rs[1], (cj, tab, vul.value, noise, comp, risk, down))

def point_tests(t, a, files, sysnames):
    sys_cache = {}
    sim_done = {}
    spot_done = {}
    spot_changed = [0]
    pts = {}
    t0 = time.time()
    tsim = {'py': 0.0, 'rs': 0.0, 'n': 0}
    rng = random.Random(11)
    for rec in records(files, a.deals):
        sname = rec['system']
        if sname not in sysnames:
            continue
        system = sys_cache.setdefault(sname, get_system(sname))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction = []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            codes = [c.code52() for c in hand.cards]
            rule = Bid.from_str(call)
            rule.alert, rule.explanation, rule.rule_reason = alert, expl, reason
            if pts.get(sname, 0) < a.points:
                pts[sname] = pts.get(sname, 0) + 1
                state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
                where = f'{sname} seed {rec["seed"]} #{rec["i"]} call {k} auction {[b.to_str() for b in auction]} hand {hands[int(seat)]}'
                R = lambda name, args=None: rs_call(name, codes, seat, dealer, vul, auction, sname, args)
                ra = {'rule_bid': bidw(rule)}
                _actx.set_current_system(system)
                sim = bid_sim.should_simulate(state, rule, system)
                t.check('should_simulate', canon(sim), R('should_simulate', ra)[1], where)
                for kk, (s2, b2) in enumerate(state.bids):
                    if b2.alert and not (b2.is_pass or b2.is_double or b2.is_redouble) and s2 in (state.seat, state.seat.partner()):
                        t.check('_alert_blocks', canon(bid_sim._alert_blocks(state, kk, s2)), R('alert_blocks', {'k': kk, 's': int(s2)})[1], where)
                t.check('_contested_comp2', canon(bid_sim._contested_comp2(state)), R('contested_comp2')[1], where)
                t.check('_freely_bid_game', canon(bid_sim._freely_bid_game(state)), R('freely_bid_game')[1], where)
                t.check('_their_game_stands', canon(bid_sim._their_game_stands(state)), R('their_game_stands')[1], where)
                t.check('_strong_artificial', canon(sorted(bid_sim._strong_artificial(state, system))), R('strong_artificial')[1], where)
                t.check('_penx_spot', canon(bid_sim._penx_spot(state, system)), R('penx_spot')[1], where)
                t.check('_penx_cat', canon(bid_sim._penx_cat(state, system)), R('penx_cat')[1], where)
                t.check('_penx_dt', canon(bid_sim._penx_dt(state, hand)), R('penx_dt')[1], where)
                t.check('_penx_hand_ok', canon(bid_sim._penx_hand_ok(state, hand)), R('penx_hand_ok')[1], where)
                t.check('_seed', canon(bid_sim._seed(state, hand)), R('seed')[1], where)
                t.check('_partner_mean', canon(bid_sim._partner_mean(state, system)), R('partner_mean')[1], where)
                pl = bid_sim._partner_lengths(state, system)
                t.check('_partner_lengths', canon(sorted((int(s), v) for s, v in pl.items())), sorted(R('partner_lengths')[1]), where)
                t.check('slam_candidates', py_call(bid_sim.slam_candidates, state, hand, system), R('slam_candidates')[1], where)
                if not sim and (k % 3 == 0):
                    t.check('maybe_slam', py_call(bid_sim.maybe_slam, state, hand, system, rule), R('maybe_slam', ra)[1], where)
                    t.check('maybe_penx', py_call(bid_sim.maybe_penx, state, hand, system, rule), R('maybe_penx', ra)[1], where)
                if a.spot and not sim and bid_sim._penx_spot(state, system) and spot_done.get(sname, 0) < a.spot:
                    spot_done[sname] = spot_done.get(sname, 0) + 1
                    pyb = bid_sim.maybe_override(state, hand, system, rule)
                    t.check('maybe_override (PENX spot, not simulated)', canon(pyb), R('maybe_override', ra)[1], where)
                    if bidw(pyb) != bidw(rule):
                        spot_changed[0] += 1
                if sim and sim_done.get(sname, 0) < a.sim:
                    sim_done[sname] = sim_done.get(sname, 0) + 1
                    n_sim = sim_done[sname]
                    tp = time.time()
                    py_bid = bid_sim.maybe_override(state, hand, system, rule)
                    tsim['py'] += time.time() - tp
                    tp = time.time()
                    rs_bid = R('maybe_override', ra)
                    tsim['rs'] += time.time() - tp
                    tsim['n'] += 1
                    t.check('maybe_override', canon(py_bid), rs_bid[1], where)
                    if bidw(py_bid) != bidw(rule):
                        t.n['maybe_override changed the call'] = t.n.get('maybe_override changed the call', 0) + 1
                    try:
                        cs = bid_sim.candidates(state, hand, system, rule)
                    except Exception:
                        cs = None
                    t.check('candidates', '<exc>' if cs is None else canon(cs), R('candidates', ra)[1], where)
                    seed = bid_sim._seed(state, hand)
                    import random as _r
                    pr = bid_sim._Sampler(state, hand, system, _r.Random(seed), time.time() + FAR)
                    fs = pr._find_start()
                    t.check('_find_start', canon([layout_py(fs[0]), float(fs[1])]) if fs else None,
                            R('find_start', {'seed': seed, 'stall': None})[1], where)
                    lays, smp = bid_sim._layouts(state, hand, system, _r.Random(seed), time.time() + FAR, a.nlay)
                    t.check('_layouts', canon({'layouts': [layout_py(l) for l in lays], 'level': float(getattr(smp, 'level', 0)), 'ess': getattr(smp, 'ess', None)}),
                            R('layouts', {'seed': seed, 'n': a.nlay})[1], where)
                    if cs is not None and lays:
                        for lay in lays[:2]:
                            hs = {s: bid_sim._hand_of(lay[s]) for s in lay}
                            hs[state.seat] = hand
                            ev = {s: nb.evaluate_hand(h) for s, h in hs.items()}
                            for c in cs:
                                t.check('_rollout', canon(bid_sim._rollout(nb, state, system, hs, ev, c)),
                                        R('rollout', {'layout': layout_py(lay), 'first': bidw(c)})[1], where)
                            full = dict(lay)
                            full[state.seat] = [bid_sim._code(c) for c in hand.cards]
                            t.check('_pbn', bid_sim._pbn(full), R('pbn', {'layout': layout_py(full)})[1], where)
                    if n_sim % 4 == 1 and cs is not None and len(cs) > 1:
                        cc2 = [rule, cs[1]]
                        res = bid_sim.compare_calls(state, hand, system, cc2, n_samples=24, budget=FAR)
                        txt = bid_sim.compare_text(res, cc2[1].to_str(), rule.to_str())
                        pyr = canon(res)
                        rsr = R('compare_calls', {'calls': [bidw(c) for c in cc2], 'n_samples': 24, 'your': cc2[1].to_str(), 'biq': rule.to_str()})
                        t.check('compare_calls+text', [pyr, txt], rsr[1], where)
                    if n_sim % 8 == 1:
                        opp = rng.random() < 0.5
                        for sh in range(4):
                            hh = Hand.from_pbn(hands[sh])
                            cc = [c.code52() for c in hh.cards]
                            cache = {}
                            v1 = bid_sim.auction_mismatch(dealer, vul, auction, Seat(sh), cc, system, cache, opp)
                            v2 = bid_sim.auction_mismatch(dealer, vul, auction, Seat(sh), cc, system, cache, opp)
                            t.check('auction_mismatch', [v1, v2], R('auction_mismatch', {'dealer': int(dealer), 'vul': vul.value, 'auction': [bidw(b) for b in auction],
                                                                           'seat': sh, 'cards': cc, 'opponent': opp, 'system': True})[1], where)
                        v = bid_sim.auction_mismatch(dealer, vul, auction, seat, codes, None, None, opp)
                        rsv = rs_call('auction_mismatch', codes, seat, dealer, vul, auction, 'SAYC', {'dealer': int(dealer), 'vul': vul.value, 'auction': [bidw(b) for b in auction],
                                                                                                     'seat': int(seat), 'cards': codes, 'opponent': opp, 'system': False})
                        t.check('auction_mismatch(no system -> SAYC)', [v, v], rsv[1], where)
            auction.append(rule)
        if all(pts.get(s, 0) >= a.points for s in sysnames):
            break
    print(f'points {sum(pts.values())}; simulated decisions {tsim["n"]}: python {tsim["py"]:.1f} s ({tsim["py"] / max(1, tsim["n"]):.2f} s each), rust {tsim["rs"]:.1f} s ({tsim["rs"] / max(1, tsim["n"]):.3f} s each); wall {time.time() - t0:.0f} s')
    if a.spot:
        print('PENX spot decisions per system:', spot_done, ' changed calls:', spot_changed[0])
    ps = bid_sim.PENX_STATS
    ss = setting('stats')
    t.check('PENX_STATS / SLAM_STATS / GAME_STATS counters', canon([[ps['offered'], ps['chosen']], [bid_sim.SLAM_STATS['offered'], bid_sim.SLAM_STATS['checked'], bid_sim.SLAM_STATS['chosen']], [bid_sim.GAME_STATS['offered'], bid_sim.GAME_STATS['checked'], bid_sim.GAME_STATS['chosen']]]), [ss['penx'], ss['slam'], ss['game']])
    print('counters python:', dict(ps), dict(bid_sim.SLAM_STATS), dict(bid_sim.GAME_STATS))
    print('simulated decisions per system:', sim_done, ' changed calls:', t.n.get('maybe_override changed the call', 0))
    t.n.pop('maybe_override changed the call', None)


def targeted_tests(t):
    from backend.models import Card, Rank, BoardState
    rng = random.Random('77-Precision90M')
    for _ in range(2):
        deck = [Card(su, r) for su in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS) for r in Rank]
        rng.shuffle(deck)
        h = {Seat(i): Hand(cards=deck[13 * i:13 * i + 13]) for i in range(4)}
        dealer = Seat(rng.randrange(4))
        vul = rng.choice(list(Vulnerability))
    sysm = get_system('Precision90M')
    eng = nb.NativeBiddingEngine('Precision90M')
    board = BoardState(dealer=dealer, vulnerability=vul, hands=h, auction=[])
    for k in range(2):
        board.auction.append(eng.get_bid(board, Seat((int(dealer) + k) % 4)).action)
    seat = Seat((int(dealer) + 2) % 4)
    hand = h[seat]
    state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(board.auction), vulnerability=vul)
    bid_sim.set_enabled(False)
    rule = eng.get_bid(board, seat).action
    bid_sim.set_enabled(True)
    codes = [c.code52() for c in hand.cards]
    R = lambda n, a=None: rs_call(n, codes, seat, dealer, vul, board.auction, 'Precision90M', a)
    ra = {'rule_bid': bidw(rule)}
    t.check('targeted S15: rule call is 4C', rule.to_str(), '4C')
    t.check('targeted S15: candidates', canon(bid_sim.candidates(state, hand, sysm, rule)), R('candidates', ra)[1])
    t.check('targeted S15: _partner_min_hcp(state)', nb._partner_min_hcp(state), R('partner_min_nosys')[1])
    py = bid_sim.maybe_override(state, hand, sysm, rule)
    t.check('targeted S15: maybe_override gives 5C', py.to_str(), '5C')
    t.check('targeted S15: maybe_override', canon(py), R('maybe_override', ra)[1])

def settings_tests(t, a, files):
    sw_py = {
        'n_samples': bid_sim.N_SAMPLES, 'budget': bid_sim.BUDGET, 'margin': bid_sim.MARGIN, 'stall': bid_sim.STALL, 't_min': bid_sim.T_MIN,
        'keep_action': bid_sim.KEEP_ACTION, 'sim_slam': bid_sim.SIM_SLAM, 'sim_slam_min': bid_sim.SIM_SLAM_MIN, 'sim_slam_ask': bid_sim.SIM_SLAM_ASK,
        'sim_pm': bid_sim.SIM_PM, 'down_noise': bid_sim.DOWN_NOISE, 'down_noise_def': bid_sim.DOWN_NOISE_DEF, 'dbl_risk': bid_sim.DBL_RISK,
        'alert_gate': bid_sim.ALERT_GATE, 'learned_bid': bid_sim.LEARNED_BID, 'learned_bid_pool': bid_sim.LEARNED_BID_POOL,
        'learned_bid_alpha': bid_sim.LEARNED_BID_ALPHA, 'penx': bid_sim.PENX, 'penx_hcp': bid_sim.PENX_HCP, 'penx_dt': bid_sim.PENX_DT,
        'penx_bar': list(bid_sim.PENX_BAR), 'penx_esc': bid_sim.PENX_ESC, 'sim_save': bid_sim.SIM_SAVE, 'sim_game': bid_sim.SIM_GAME,
        'sim_game_min': bid_sim.SIM_GAME_MIN, 'sampler_system': bid_sim.SAMPLER_SYSTEM,
    }
    t.check('module constants (BIQ_* switches)', canon(sw_py), canon_rs(setting('sw')))
    for sn in SYSNAMES:
        t.check('_slam_on', bid_sim._slam_on(get_system(sn)), setting('slam_on', [sn]), sn)
    t.check('enabled (default)', bid_sim.ENABLED, setting('enabled'))
    for name in [None, '', 'SAYC', 'Precision90M', 'Rival', 'TwoOverOne']:
        bid_sim.set_play_system(name)
        setting('set_play_system', [name])
        py = bid_sim.play_system()
        t.check('set_play_system/play_system', None if py is None else py.name, setting('play_system'), name)
        for given in (None, 'StandardAcol'):
            g = None if given is None else get_system(given)
            r = bid_sim.sampler_system(g)
            t.check('sampler_system', None if r is None else r.name, setting('sampler_system', [given]), (name, given))
    t.check('sampler_table', bid_sim.sampler_table(), setting('sampler_table'))
    class P:
        pass
    for prefs in [None, (None, None, None), ('SAYC', None, None), ('SAYC', 'Rival', None), ('SAYC', '', 'Precision90M'), ('', 'TwoOverOne', 'TwoOverOne')]:
        bid_sim.set_play_system(None)
        setting('set_play_system', [None])
        if prefs is None:
            bid_sim.set_table_system_from_prefs(None)
        else:
            p = P()
            for nm, v in zip(('native_bidding_system', 'ns_bidding_system', 'ew_bidding_system'), prefs):
                if v is not None:
                    setattr(p, nm, v)
            bid_sim.set_table_system_from_prefs(p)
        setting('set_table_system_from_prefs', [None if prefs is None else list(prefs)])
        py = bid_sim.play_system()
        t.check('set_table_system_from_prefs', None if py is None else py.name, setting('play_system'), prefs)
    bid_sim.set_play_system(None)
    setting('set_play_system', [None])
    sname = 'SAYC'
    system = get_system(sname)
    cnt = 0
    for rec in records([f for f in files if os.path.basename(f).startswith(sname + '_')][:1], 60):
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction = []
        for k, (call, alert, expl, reason) in enumerate(rec['calls']):
            if call == 'ERR':
                break
            seat = Seat((int(dealer) + k) % 4)
            hand = Hand.from_pbn(hands[int(seat)])
            rule = Bid.from_str(call)
            rule.alert, rule.explanation, rule.rule_reason = alert, expl, reason
            state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
            _actx.set_current_system(system)
            if bid_sim.should_simulate(state, rule, system) and cnt < 6:
                cnt += 1
                bid_sim.set_enabled(False)
                setting('set_enabled', [False])
                t.check('set_enabled(False): maybe_override', canon(bid_sim.maybe_override(state, hand, system, rule)),
                        rs_call('maybe_override', [c.code52() for c in hand.cards], seat, dealer, vul, auction, sname, {'rule_bid': bidw(rule)})[1])
                t.check('set_enabled(False): enabled', bid_sim.ENABLED, setting('enabled'))
                bid_sim.set_enabled(True)
                setting('set_enabled', [True])
                t.check('set_enabled(True): enabled', bid_sim.ENABLED, setting('enabled'))
            auction.append(rule)
    for ns, ew in [('SAYC', 'Precision90M'), ('Rival', 'TwoOverOne'), ('StandardAcol', None)]:
        side_systems.set_sides(ns=ns, ew=ew)
        setting('set_sides', [ns, ew])
        sub = argparse.Namespace(**vars(a))
        sub.sim, sub.points, sub.nlay, sub.deals = a.side_sim, a.side_pts, 8, 12
        sub_t = T(a.show)
        point_tests(sub_t, sub, files, ['SAYC', 'TwoOverOne'])
        for k, v in sub_t.n.items():
            t.n[f'[sides {ns}/{ew}] {k}'] = v
        for k, v in sub_t.bad.items():
            t.bad[f'[sides {ns}/{ew}] {k}'] = v
    side_systems.set_sides(ns=None, ew=None)
    setting('set_sides', [None, None])

STATES = [
    {'BIQ_SIM_DOWN_NOISE': '1'}, {'BIQ_SIM_DOWN_NOISE': 'def'}, {'BIQ_SIM_DBL_RISK': '1'}, {'BIQ_SIM_DBL_RISK': 'roll'},
    {'BIQ_SIM_DBL_RISK': 'esc'}, {'BIQ_SIM_PENX': '1'}, {'BIQ_SIM_PENX': 'hfunr', 'BIQ_SIM_DBL_RISK': '1'}, {'BIQ_SIM_PENX': 'hfunrckst', 'BIQ_SIM_DOWN_NOISE': 'def'},
    {'BIQ_SIM_PENX': 'hfn', 'BIQ_SIM_PENX_HCP': '5'}, {'BIQ_SIM_SLAM': '1'}, {'BIQ_SIM_SLAM': '0'}, {'BIQ_SIM_SLAM_MIN': '26', 'BIQ_SIM_SLAM_ASK': '0'},
    {'BIQ_SIM_GAME': '1'}, {'BIQ_SIM_GAME': '1', 'BIQ_SIM_GAME_MIN': '20'}, {'BIQ_SIM_PM': '1'}, {'BIQ_SIM_SAVE': '8'},
    {'BIQ_SIM_ALERT_GATE': 'any'}, {'BIQ_SIM_ALERT_GATE': 'latest'}, {'BIQ_SIM_ALERT_GATE': 'partner'}, {'BIQ_SIM_ALERT_GATE': 'comp2'},
    {'BIQ_SIM_ALERT_GATE': 'off'}, {'BIQ_SIM_KEEP_ACTION': '0'}, {'BIQ_OPP_MODEL': 'refprog'}, {'BIQ_SAMPLER_SYSTEM': 'sayc'},
    {'BIQ_BID_SIM_SAMPLES': '24', 'BIQ_BID_SIM_MARGIN': '0.3', 'BIQ_BID_SIM_TMIN': '1.0'}, {'BIQ_SAMPLER_STALL': '0'}, {'BIQ_SAMPLER_STALL': '60'},
    {'BIQ_LEARNED_BID': 'weight'}, {'BIQ_LEARNED_BID': 'sample'},
]


def run_states(a):
    bad = 0
    for env in STATES:
        e = dict(os.environ)
        e.update(env)
        cmd = [sys.executable, os.path.abspath(__file__), '--files', a.files, '--deals', str(a.s_deals), '--points', str(a.s_points),
               '--sim', str(a.s_sim), '--nlay', '12', '--robust', '300', '--no-settings', '--show', '3', '--tag', json.dumps(env, sort_keys=True)]
        t0 = time.time()
        r = subprocess.run(cmd, env=e, capture_output=True, text=True)
        tail = [ln for ln in r.stdout.splitlines() if ln.startswith(('TOTAL', 'FAIL', 'DIFF', 'simulated', 'points'))]
        print(f'--- state {env}: exit {r.returncode}, {time.time() - t0:.0f} s')
        for ln in tail[:12]:
            print('   ', ln[:300])
        if r.returncode != 0:
            bad += 1
            print(r.stderr[-1500:])
    print(f'states with differences: {bad} of {len(STATES)}')
    return bad


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--files', default='5,6', help='corpus seeds')
    ap.add_argument('--deals', type=int, default=400, help='deals read per file')
    ap.add_argument('--points', type=int, default=150, help='decision points per system for the cheap checks')
    ap.add_argument('--sim', type=int, default=40, help='simulated decision points per system')
    ap.add_argument('--nlay', type=int, default=16, help='layouts compared per decision')
    ap.add_argument('--robust', type=int, default=20000)
    ap.add_argument('--side-sim', dest='side_sim', type=int, default=3)
    ap.add_argument('--side-pts', dest='side_pts', type=int, default=20)
    ap.add_argument('--states', action='store_true', help='re-run under each BIQ_SIM_* switch state')
    ap.add_argument('--s-deals', dest='s_deals', type=int, default=250)
    ap.add_argument('--s-points', dest='s_points', type=int, default=40)
    ap.add_argument('--s-sim', dest='s_sim', type=int, default=6)
    ap.add_argument('--spot', type=int, default=0, help='extra: PENX-spot decisions per system')
    ap.add_argument('--no-settings', action='store_true')
    ap.add_argument('--units', action='store_true', help='only the unit tests')
    ap.add_argument('--show', type=int, default=6)
    ap.add_argument('--tag', default='')
    a = ap.parse_args()
    if a.states:
        sys.exit(1 if run_states(a) else 0)
    files = []
    for n in a.files.split(','):
        files += sorted(glob.glob(os.path.join(CORPUS, f'*_{n}.jsonl.zst')))
    t = T(a.show)
    unit_tests(t, a)
    if not a.units:
        targeted_tests(t)
        point_tests(t, a, files, SYSNAMES)
        if not a.no_settings:
            settings_tests(t, a, files)
        else:
            t.check('module constants (BIQ_* switches)', canon({'n_samples': bid_sim.N_SAMPLES, 'penx': bid_sim.PENX, 'dbl_risk': bid_sim.DBL_RISK, 'alert_gate': bid_sim.ALERT_GATE,
                                                               'down_noise': bid_sim.DOWN_NOISE, 'down_noise_def': bid_sim.DOWN_NOISE_DEF, 'sim_slam': bid_sim.SIM_SLAM,
                                                               'sim_game': bid_sim.SIM_GAME, 'sim_pm': bid_sim.SIM_PM, 'sim_save': bid_sim.SIM_SAVE, 'keep_action': bid_sim.KEEP_ACTION,
                                                               'sampler_system': bid_sim.SAMPLER_SYSTEM, 'learned_bid': bid_sim.LEARNED_BID, 'stall': bid_sim.STALL, 'margin': bid_sim.MARGIN,
                                                               't_min': bid_sim.T_MIN, 'sim_slam_min': bid_sim.SIM_SLAM_MIN, 'sim_slam_ask': bid_sim.SIM_SLAM_ASK,
                                                               'sim_game_min': bid_sim.SIM_GAME_MIN, 'penx_hcp': bid_sim.PENX_HCP}),
                    {k: v for k, v in canon_rs(setting('sw')).items() if k in ('n_samples', 'penx', 'dbl_risk', 'alert_gate', 'down_noise', 'down_noise_def', 'sim_slam', 'sim_game', 'sim_pm',
                                                                              'sim_save', 'keep_action', 'sampler_system', 'learned_bid', 'stall', 'margin', 't_min', 'sim_slam_min',
                                                                              'sim_slam_ask', 'sim_game_min', 'penx_hcp')})
    bad = t.report()
    sys.stdout.flush()
    os._exit(1 if bad else 0)


if __name__ == '__main__':
    main()
