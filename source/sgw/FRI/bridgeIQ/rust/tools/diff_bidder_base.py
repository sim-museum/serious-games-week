#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import itertools
import json
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', '..', 'bridgeIQ'))

from backend import biq_rs
from backend import bidding_systems as BS
from backend import native_bidder as NB
from backend.models import Bid, Card, Hand, Rank, Seat, Suit, Vulnerability

DIR = str(BS._SNAPSHOT_DIR)
fails = []
nfail = 0
counts = {}


def check(name, inp, py, rs):
    global nfail
    counts[name] = counts.get(name, 0) + 1
    if py != rs:
        nfail += 1
        if len(fails) < 25:
            fails.append(f"{name} {inp!r}:\n  python={py!r}\n  rust  ={rs!r}")

def norm_system(s):
    d = {k: getattr(s, k) for k in (
        'name', 'description', 'one_nt_min_hcp', 'one_nt_max_hcp', 'one_nt_allow_five_card_heart',
        'one_nt_allow_five_card_spade', 'one_nt_allow_six_card_minor', 'two_nt_min_hcp', 'two_nt_max_hcp',
        'strong_open_call', 'strong_open_min_hcp', 'one_major_card_min', 'weak_two_diamonds',
        'weak_two_majors', 'strong_two_diamonds', 'strong_two_majors', 'benjamin', 'weak_two_min_hcp',
        'weak_two_max_hcp', 'one_diamond_min_hcp', 'one_diamond_max_hcp', 'precision_two_clubs_min_hcp',
        'precision_two_clubs_max_hcp', 'precision_two_diamonds_shape', 'two_over_one_min_hcp',
        'one_nt_response_min_hcp', 'one_nt_response_max_hcp', 'rebid_one_nt_range',
        'jump_rebid_two_nt_range', 'rkc_variant', 'source_path')}
    d['conventions'] = sorted(s.conventions)
    d['raw_rules'] = [(k, r.name, r.enabled, r.value, r.raw) for k, r in s.raw_rules.items()]
    return d


def norm_rs_system(d):
    d = dict(d)
    d['raw_rules'] = [(k,) + tuple(v) for k, v in d['raw_rules'].items()]
    d['rebid_one_nt_range'] = tuple(d['rebid_one_nt_range'])
    d['jump_rebid_two_nt_range'] = tuple(d['jump_rebid_two_nt_range'])
    return d


check('list_systems', None, BS.list_systems(), biq_rs.bs_list_systems())
check('catalog', None, [(n, c) for n, c, _ in BS._CATALOG], biq_rs.bs_catalog())
check('aliases', None, list(BS._ALIASES.items()), biq_rs.bs_aliases())

names = BS.list_systems() + list(BS._ALIASES) + ['NoSuchSystem', '']
for classic in ('1', '0'):
    os.environ['BIQ_CLASSIC_BW'] = classic
    BS._SYSTEM_CACHE.clear()
    biq_rs.bs_clear_cache()
    for n in names:
        py = BS.get_system(n)
        rs = biq_rs.bs_get_system(DIR, n)
        check(f'system[bw={classic}]', n, norm_system(py), norm_rs_system(rs))
        check(f'system-cached[bw={classic}]', n, norm_system(BS.get_system(n)),
              norm_rs_system(biq_rs.bs_get_system(DIR, n)))
        flags = list(py.raw_rules) + ['nope', 'open.2d', 'resp.major.jacoby_2nt']
        for f in flags:
            check('has', (n, f), py.has(f), biq_rs.bs_system_has(DIR, n, f))
            check('value', (n, f), py.value(f), biq_rs.bs_system_value(DIR, n, f))
            check('value-default', (n, f), py.value(f, 7), biq_rs.bs_system_value(DIR, n, f, 7))
os.environ['BIQ_CLASSIC_BW'] = '1'

BS._SNAPSHOT_DIR_SAVE = BS._SNAPSHOT_DIR
for cname, _code, fb in BS._CATALOG:
    biq_rs.bs_clear_cache()
    check('fallback', cname, norm_system(fb()), norm_rs_system(biq_rs.bs_get_system('/nonexistent-biq-dir', cname)))
biq_rs.bs_clear_cache()

codes = ['A-SAYC-I', 'a-sayc-i', ' A-2-1-A ', 'B-ACL-S', 'F-FRA-M', 'P-P90M-A', 'W-RIVAL', '', 'SAYC-X', '2/1 GF',
         'TWO', 'acol', 'ACOL', 'Precision', 'PRECISION', 'FRENCH-SEF', 'P-ANY', 'P90', 'xyz', 'SEF', '2/1',
         'Standard American']
for c in codes:
    check('refprog_code', c, BS.system_name_for_refprog_code(c), biq_rs.bs_system_name_for_refprog_code(c))

SUITS = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]


def norm_eval(e):
    def sm(d):
        return {int(k): v for k, v in d.items()}
    return {
        'hcp': e.hcp, 'suit_lengths': sm(e.suit_lengths), 'suit_hcp': sm(e.suit_hcp),
        'distribution': list(e.distribution), 'longest_suit': int(e.longest_suit),
        'second_suit': None if e.second_suit is None else int(e.second_suit),
        'is_balanced': e.is_balanced, 'is_semi_balanced': e.is_semi_balanced, 'voids': e.voids,
        'singletons': e.singletons, 'doubletons': e.doubletons, 'losers': e.losers,
        'controls': e.controls, 'quick_tricks': e.quick_tricks, 'playing_tricks': e.playing_tricks,
        'five_card_majors': [int(s) for s in e.five_card_majors],
        'six_card_suits': [int(s) for s in e.six_card_suits],
        'has_ace': sm(e.has_ace), 'has_king': sm(e.has_king), 'has_queen': sm(e.has_queen),
        'top5': sm(e.top5),
    }


def norm_rs_eval(d):
    d = dict(d)
    d['distribution'] = list(d['distribution'])
    return d


def eval_codes(codes):
    py = NB.evaluate_hand(Hand([Card.from_code52(c) for c in codes]))
    return norm_eval(py)


rng = random.Random(20261130)
for i in range(200000):
    codes = rng.sample(range(52), 13)
    ev = eval_codes(codes)
    rs = biq_rs.bb_evaluate_hand(codes)
    check('evaluate_hand', codes, ev, norm_rs_eval(rs))
    if type(ev['quick_tricks']) is not type(rs['quick_tricks']) or type(ev['playing_tricks']) is not type(rs['playing_tricks']):
        check('evaluate_hand-type', codes, 0, 1)
for i in range(20000):
    n = rng.choice([0, 1, 5, 8, 13, 13, 13, 20])
    codes = rng.sample(range(52), n)
    check('evaluate_hand-odd', codes, eval_codes(codes), norm_rs_eval(biq_rs.bb_evaluate_hand(codes)))
for base in range(0, 52, 13):
    codes = list(range(base, base + 13))
    check('evaluate_hand-suit', codes, eval_codes(codes), norm_rs_eval(biq_rs.bb_evaluate_hand(codes)))

def bid_tuple(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            b.alert, b.explanation, b.rule_reason)


def bid_norm(b):
    return None if b is None else dict(zip(
        ('level', 'suit', 'is_pass', 'is_double', 'is_redouble', 'alert', 'explanation', 'rule_reason'),
        bid_tuple(b)))


def state_norm(st):
    return {
        'seat': int(st.seat), 'dealer': int(st.dealer),
        'bids': [(int(s), bid_norm(b)) for s, b in st.bids],
        'last_non_pass': None if st.last_non_pass is None else (int(st.last_non_pass[0]), bid_norm(st.last_non_pass[1])),
        'consecutive_passes': st.consecutive_passes,
        'opener_seat': None if st.opener_seat is None else int(st.opener_seat),
        'opening_bid': bid_norm(st.opening_bid),
        'partner_bids': [bid_norm(b) for b in st.partner_bids],
        'my_bids': [bid_norm(b) for b in st.my_bids],
        'rho_bids': [bid_norm(b) for b in st.rho_bids],
        'lho_bids': [bid_norm(b) for b in st.lho_bids],
        'suit_bid_by_partner': [int(s) for s in st.suit_bid_by_partner],
        'suit_bid_by_me': [int(s) for s in st.suit_bid_by_me],
        'suit_bid_by_opps': [int(s) for s in st.suit_bid_by_opps],
        'opp_overcalled': st.opp_overcalled, 'is_competitive': st.is_competitive,
        'last_suit_bid': None if st.last_suit_bid is None else int(st.last_suit_bid),
        'last_level': st.last_level, 'vulnerability': st.vulnerability.value,
    }


def rs_state_norm(d):
    d = dict(d)
    d['bids'] = [(s, b) for s, b in d['bids']]
    if d['last_non_pass'] is not None:
        d['last_non_pass'] = tuple(d['last_non_pass'])
    return d


def parse_call(c):
    call, alert, expl, reason = c
    b = Bid.from_str(call)
    b.alert = bool(alert)
    b.explanation = expl
    b.rule_reason = reason
    return b


paths = sys.argv[1:] or sorted(glob.glob(os.path.join(
    os.environ.get('BIQ_BID_CORPUS_DIR', '/tmp/scratchpad'),
    'c_*.jsonl')))
if not paths:
    print('no corpus files')
    sys.exit(2)
auctions = 0
for p in paths:
    for line in open(p, encoding='utf-8'):
        rec = json.loads(line)
        calls = [c for c in rec['calls'] if c[0] != 'ERR']
        full = [parse_call(c) for c in calls]
        dealer = Seat[{'N': 'NORTH', 'E': 'EAST', 'S': 'SOUTH', 'W': 'WEST'}[rec['dealer']]]
        vul = Vulnerability(rec['vul'])
        auctions += 1
        for k in range(len(full) + 1):
            prefix = full[:k]
            for seat in Seat:
                py = state_norm(NB.parse_auction(seat, dealer, prefix, vul))
                rs = rs_state_norm(biq_rs.bb_parse_auction(int(seat), int(dealer), [bid_tuple(b) for b in prefix], vul.value))
                check('parse_auction', (rec['pbn'], k, int(seat)), py, rs)
for v in Vulnerability:
    check('parse_auction-empty', v.value, state_norm(NB.parse_auction(Seat.NORTH, Seat.WEST, [], v)),
          rs_state_norm(biq_rs.bb_parse_auction(0, 3, [], v.value)))

SUIT_OPTS = [None] + [int(s) for s in Suit]
for pl, ps, l, s in itertools.product(range(0, 9), SUIT_OPTS, range(0, 9), SUIT_OPTS):
    ps_p = None if ps is None else Suit(ps)
    s_p = None if s is None else Suit(s)
    try:
        py = NB.is_legal_after(pl, ps_p, l, s_p)
    except KeyError:
        py = 'KeyError'
    try:
        rs = biq_rs.bb_is_legal_after(pl, ps, l, s)
    except KeyError:
        rs = 'KeyError'
    check('is_legal_after', (pl, ps, l, s), py, rs)

ALL = [Bid(is_pass=True), Bid(is_double=True), Bid(is_redouble=True)]
for lv in range(0, 9):
    for s in Suit:
        ALL.append(Bid(level=lv, suit=s, alert=(lv % 2 == 0), explanation=f"why{lv}{int(s)}"))
ALL.append(Bid(level=3))
ALL.append(Bid(level=1, suit=Suit.NOTRUMP, is_double=True))
ALL.append(Bid(level=2, suit=Suit.HEARTS, is_pass=True))
ALL.append(Bid(level=2, suit=Suit.HEARTS, is_redouble=True, is_double=True))

rng2 = random.Random(5)
STATE_AUCTIONS = [[]]
CORE = [Bid(is_pass=True), Bid(is_double=True), Bid(is_redouble=True)] + [
    Bid(level=lv, suit=s) for lv in range(1, 8) for s in Suit]
for _ in range(600):
    n = rng2.randrange(1, 9)
    STATE_AUCTIONS.append([rng2.choice(CORE) for _ in range(n)])
for a in [[Bid(level=3)], [Bid(level=2, suit=Suit.HEARTS), Bid(level=3)],
          [Bid(level=1, suit=Suit.CLUBS), Bid(level=1)]]:
    STATE_AUCTIONS.append(a)


def tup_bids(st):
    return [(int(s), bid_tuple(b)) for s, b in st.bids]


for auc in STATE_AUCTIONS:
    for dealer in Seat:
        for seat in Seat:
            st = NB.parse_auction(seat, dealer, auc)
            tb = tup_bids(st)
            try:
                py_h = bid_norm(NB._highest_strain_bid([b for _, b in st.bids]))
            except KeyError:
                py_h = 'KeyError'
            try:
                rs_h = biq_rs.bb_highest_strain_bid([bid_tuple(b) for _, b in st.bids])
            except KeyError:
                rs_h = 'KeyError'
            check('highest_strain_bid', None, py_h, rs_h)
            for c in ALL + [None]:
                ct = None if c is None else bid_tuple(c)
                for nm, pyf, rsf in (('is_legal_bid', NB._is_legal_bid, biq_rs.bb_is_legal_bid),
                                     ('legalize_bid', NB._legalize_bid, biq_rs.bb_legalize_bid)):
                    try:
                        py = pyf(c, st)
                        if nm == 'legalize_bid':
                            py = bid_norm(py)
                    except KeyError:
                        py = 'KeyError'
                    try:
                        rs = rsf(ct, int(seat), tb)
                    except KeyError:
                        rs = 'KeyError'
                    check(nm, ([bid_tuple(b) for b in auc], int(dealer), int(seat), ct), py, rs)

for lv in range(0, 9):
    for s in Suit:
        for al in (False, True):
            check('bid()', (lv, int(s)), bid_norm(NB.bid(lv, s, alert=al, why='w')),
                  bid_norm(Bid(level=lv, suit=s, alert=al, explanation='w')))
check('passb', 0, bid_norm(NB.passb('x')), bid_norm(Bid(is_pass=True, explanation='x')))
check('double', 0, bid_norm(NB.double('x')), bid_norm(Bid(is_double=True, explanation='x')))

print('checks:', ', '.join(f'{k}={v}' for k, v in sorted(counts.items())))
print('total checks:', sum(counts.values()), ' mismatches:', nfail, ' auctions:', auctions)
for f in fails:
    print('MISMATCH', f)
sys.exit(1 if nfail else 0)
