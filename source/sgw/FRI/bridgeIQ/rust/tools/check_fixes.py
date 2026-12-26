#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
os.environ['BIQ_RS_FIXES'] = '1'
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

from backend import biq_rs
from backend import native_bidder as nb
from backend.bidding_systems import get_system
from backend.models import Bid, Hand, Seat, Vulnerability
import diff_bid_fn as D

FAILS = []


def position(calls, dealer, seat, hand_pbn, vul=Vulnerability.NONE):
    auction = [Bid.from_str(c) for c in calls]
    hand = Hand.from_pbn(hand_pbn)
    state = nb.parse_auction(seat=seat, dealer=dealer, auction=auction, vulnerability=vul)
    ci = ([c.code52() for c in hand.cards], int(seat), int(dealer), vul.value,
          [(b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble, False, '', '')
           for b in auction], 'SAYC', D.SYSTEMS_DIR)
    return state, nb.evaluate_hand(hand), ci


def show(b):
    return None if b is None else (b.to_str() if isinstance(b, Bid) else b[0] if b[0] != 'Bid' else
                                   f"{b[1]}{'SHDCN'[b[2]] if b[2] is not None else ''} / {b[7]}")


def expect(label, cond, detail):
    print(('PASS  ' if cond else 'FAIL  ') + label + '\n      ' + detail)
    if not cond:
        FAILS.append(label)

hand = 'Q43.K52.873.KJ42'
st, e, ci = position(['1C', '1D', 'P', 'P', '2C', '2D', 'X', 'P', 'P', '2H'], Seat.NORTH, Seat.SOUTH, hand)
py = nb._negx_raise_comp(Bid.make_pass(), st, e)
rs = biq_rs.nb_l1b_extra_call('_negx_raise_comp', *ci, ((0, None, True, False, False, False, '', ''),))
expect('NEGX_RAISE_ORDER: no "raise after my negative X" when the answer came before the double',
       py is not None and rs == ('ok', None), f'python {show(py)!r}  rust {rs[1]!r}')
st, e, ci = position(['1C', '1D', 'X', 'P', '2C', '2D'], Seat.NORTH, Seat.SOUTH, hand)
py = nb._negx_raise_comp(Bid.make_pass(), st, e)
rs = biq_rs.nb_l1b_extra_call('_negx_raise_comp', *ci, ((0, None, True, False, False, False, '', ''),))
same = py is not None and rs[0] == 'ok' and rs[1] is not None and D.canon(py) == D.canon_rs(rs[1])
expect('NEGX_RAISE_ORDER control: after a real negative X both raise', same, f'python {show(py)!r}  rust {show(rs[1])!r}')

hand = '73.842.Q972.K653'
st, e, ci = position(['3H', '4NT', 'P'], Seat.WEST, Seat.SOUTH, hand)
py = nb._minors_4nt_advance(st, e)
rs = biq_rs.bidder_call('native_bidder._minors_4nt_advance', *ci)
ok = (py is not None and 'their 4H' in py.explanation and rs[0] == 'ok' and rs[1] is not None
      and 'their 3H' in rs[1][7] and rs[1][1:3] == (py.level, int(py.suit)))
expect('MINORS_4NT_TEXT: the reason names their real level (same call)', ok,
       f'python {py.explanation if py else None!r}  rust {rs[1][7] if rs[0] == "ok" and rs[1] else rs!r}')

import json
import random
from backend import defender_search as _dfs, partner_model as _pm
from backend.dds import DDSolver
from backend.models import Suit

biq_rs.d_setup(str(_pm._DATA), D.SYSTEMS_DIR)
ALL4 = (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)


def leaf(rng, k=5):
    cards = list(range(52))
    rng.shuffle(cards)
    return {s: frozenset(cards[i * k:(i + 1) * k]) for i, s in enumerate(ALL4)}


def rs_leaf(h52, leader, decl, trump, cid):
    st, js = biq_rs.d_call('df_rollout_from', None, json.dumps([[sorted(h52[s]) for s in ALL4], int(leader), int(decl),
                                                                 None if trump is None else int(trump), None, cid]))
    return json.loads(js)[0] if st == 'ok' else ('exc', js[:80])


def py_leaf(h52, leader, decl, trump):
    return _dfs.rollout_from(h52, leader, decl, trump, None, DDSolver(), {})


expect('ROLLOUT_SPADE_TRUMP: the placeholder contract of a spade trump leaf',
       biq_rs.nk_rollout_contract_suit(0, 2) == 0 and biq_rs.nk_rollout_contract_suit(1, 2) == 1 and biq_rs.nk_rollout_contract_suit(None, 2) == 4,
       f'python Contract(suit=(SPADES or NOTRUMP)) = {int(Suit.SPADES or Suit.NOTRUMP)} (NOTRUMP); rust SPADES -> {biq_rs.nk_rollout_contract_suit(0, 2)}, '
       f'HEARTS -> {biq_rs.nk_rollout_contract_suit(1, 2)}, notrump -> {biq_rs.nk_rollout_contract_suit(None, 2)}')
rng = random.Random(3)
changed = None
tried = 0
for i in range(400):
    h = leaf(rng)
    leader, decl = Seat(rng.randrange(4)), Seat(rng.randrange(4))
    a, b = py_leaf(h, leader, decl, Suit.SPADES), rs_leaf(h, leader, decl, Suit.SPADES, 7000000 + i)
    tried += 1
    if a != b:
        changed = (i, a, b)
        break
expect('ROLLOUT_SPADE_TRUMP: a spade-trump leaf the fix plays differently (declarer tricks, Python v Rust)',
       changed is not None, f'leaf {changed[0] if changed else None}: python {changed[1] if changed else None}  rust {changed[2] if changed else None}  ({tried} tried)')
same = all(py_leaf(h, l, d, tr) == rs_leaf(h, l, d, tr, 7100000 + j * 10 + k)
           for j, (h, l, d) in enumerate([(leaf(rng), Seat(rng.randrange(4)), Seat(rng.randrange(4))) for _ in range(25)])
           for k, tr in enumerate((Suit.HEARTS, None)))
expect('ROLLOUT_SPADE_TRUMP control: hearts trump and notrump leaves agree with Python', same, '25 leaves x 2 strains')

import json as _json
import subprocess as _sp

PY = sys.executable
SUBENV = {k: v for k, v in os.environ.items() if not k.startswith('BIQ_RS_FIXES')}


def sub(args, extra=None, code=None):
    env = dict(SUBENV, **(extra or {}))
    cmd = [PY, '-I'] + (['-c', code] if code else [os.path.join(HERE, args[0])] + list(args[1:]))
    return _sp.run(cmd, capture_output=True, text=True, env=env, timeout=1800)


def mc_counts(extra):
    r = sub(['check_fix_mc.py'], extra)
    try:
        d = _json.loads(r.stdout.strip().splitlines()[-1])
    except Exception:
        return None
    return d['positions'], sum(d['py'].values()), sum(d['rs'].values())


on = mc_counts({'BIQ_RS_FIXES': '1'})
off = mc_counts({'BIQ_RS_FIXES': '1', 'BIQ_RS_FIXES_OFF': 'MC_REMAINING_RANGES'})
expect('MC_REMAINING_RANGES: the fix rejects fewer samples mid-play than Python (positions, python, rust)',
       on is not None and on[2] < on[1], f'fix on: {on}')
expect('MC_REMAINING_RANGES control: with the fix off Rust rejects exactly what Python rejects',
       off is not None and off[1] == off[2], f'fix off: {off}')

BAD = "N:AKQ.AKQ.AKQ.AKQ J.J.J.J T9.T9.T9.T9 87.87.87.87"
code_py = ("import sys; sys.path.insert(0, %r)\nfrom backend.dds import DDSolver\nprint(DDSolver().solve_dd_table(%r))" % (APP, BAD))
r = sub(None, code=code_py)
code_rs = ("import sys; sys.path.insert(0, %r)\nfrom backend import biq_rs\n"
           "for f in (lambda: biq_rs.dds_solve_dd_table(%r), lambda: biq_rs.dds_solve(4, 0, [], [%r], 3)):\n"
           "    try: f(); print('no error')\n    except RuntimeError as e: print('RuntimeError', e)\n" % (APP, BAD, BAD))
r2 = sub(None, {'BIQ_RS_FIXES': '1'}, code=code_rs)
expect('DD_SIZE_GUARD: Python dies in libdds, Rust raises RuntimeError (table and solve)',
       r.returncode < 0 and r2.returncode == 0 and r2.stdout.count('RuntimeError') == 2,
       f'python exit code {r.returncode} (signal {-r.returncode if r.returncode < 0 else None}); rust: {r2.stdout.strip()[:160]!r}')
code_ctl = ("import sys; sys.path.insert(0, %r); sys.path.insert(0, %r)\nfrom backend import biq_rs\nimport diff_dd_tiny as T\n"
            "d = T.pbn_of([[(i * 4 + s) %% 52 for i in range(13)] for s in range(4)])\n"
            "print(biq_rs.dds_solve_dd_table(d)['N']['S'])\n" % (APP, HERE))
r3 = sub(None, {'BIQ_RS_FIXES': '1'}, code=code_ctl)
expect('DD_SIZE_GUARD control: a normal 13-card deal is still solved', r3.returncode == 0 and r3.stdout.strip().isdigit() and 0 <= int(r3.stdout.strip()) <= 13, f'N declares spades: {r3.stdout.strip()!r} {r3.stderr[-100:]!r}')

ONE = "N:A.-.-.- K.-.-.- Q.-.-.- J.-.-.-"
code_one = ("import sys; sys.path.insert(0, %r)\nfrom backend import biq_rs\nprint(biq_rs.dds_solve_dd_table(%r)['N']['S'])\n" % (APP, ONE))
r4 = sub(None, {'BIQ_RS_FIXES': '1'}, code=code_one)
expect('DD_TINY_EXACT: one card a hand, North wins the last trick in spades: Rust 13 (libdds: 12 on its first solve in a fresh process)',
       r4.returncode == 0 and r4.stdout.strip() == '13', f'rust: {r4.stdout.strip()!r} {r4.stderr[-80:]!r}')
r5 = sub(['diff_dd_tiny.py', '--n', '60', '--fresh', '20', '--tables', '30'], None)
expect('DD_TINY_EXACT control: solve at 1-3 cards a hand and tables at 2-3 cards agree with libdds (tools/diff_dd_tiny.py)',
       r5.returncode == 0 and 'minimax differs from a self-consistent libdds in 0' in r5.stdout, r5.stdout.strip().splitlines()[-2][:260] if r5.stdout.strip() else r5.stderr[-200:])
import re as _re
m1 = _re.search(r"1: \[(\d+), (\d+)\]", r5.stdout)
expect('DD_TINY_EXACT: libdds tables at one card a hand differ from the exact answer (deals, differing)', m1 is not None and int(m1.group(2)) > 0,
       f'1 card a hand: {m1.group(0) if m1 else None}')


print('ALL PASS' if not FAILS else f'FAILED: {len(FAILS)}')
sys.exit(1 if FAILS else 0)
