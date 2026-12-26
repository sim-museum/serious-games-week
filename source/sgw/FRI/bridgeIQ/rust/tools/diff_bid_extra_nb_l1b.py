#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import os
os.environ.setdefault('BIQ_RS_FIXES', '0')
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import diff_bid_fn as D
import diff_bid_extra_nb_l0 as X
from backend import biq_rs
from backend import native_bidder as nb
from backend.models import Bid, Hand, Seat, Suit, Vulnerability

SYSTEMS = ['SAYC', 'TwoOverOne', 'StandardAcol', 'StandardFrench', 'Precision90M', 'Rival']

PATTERNS = """
1NT P 2D P 2H P 3C P 3H P
1NT P 2H P 2S P 3D P 3S P
1NT P 2H P 2S P 3C P 3S P
1NT P 2D P 2H P 3D P 3H P
1NT P 2C P 2H P 3NT P
1NT P 2C P 2S P 3NT P
1NT P 2C P 2D P 3NT P
1NT P 2C P 2D P 3C P 3NT P
1NT P 2C P 2D P 3D P 3NT P
1NT P 2C P 2H P 3C P
1NT 2H X P
1NT 2D X P 2H P
1NT 2S X P 2NT P
1NT 2H X XX
1NT P P 2H P
1NT P P 2D P
1NT P P 2C P
1NT P P 2S P
1NT 2D X P 2H P
1NT 2C X P 2H P 3H P
1NT 2D X P P P
1NT 2D X P 3D P
1H P 1NT P 2NT P
1S P 1NT P 2NT P 3NT
1S P 1NT P 3S P
1H P 1NT P 3H P 4H
1H P 1NT P 2C P
1S P 1NT P 2D P
1S P 1NT P 3D P
1H P 1NT P 2D P 2H
1H P 1NT P
1S P 1NT P
2NT P 3S P 4C P
2NT P 3S P 4D P 4S P
2NT P 3S P 4S P
2NT P 3D P 3H P 3NT P
2NT P 3H P 3S P 3NT P
2NT P 3H P 3S P 4S P
1C P 4C P
1D P 4D P
1C P 3H P 4C P
1D P 2C P 2D P 4D P
1C P 1S P 3H P 4C P
1C P 1D P 1NT P 3C P 3NT P 4D P
1D P 1S P 2NT P
1H P 1S P 2NT P 3C P
1H P 1S P 2NT P 3C P 3S P
1D P 1S P 2NT P 3C P 3H P 3S P
1D P 1S P 2NT P 3C P 3S P 4S P
1H P 1S P 2NT P 3C P 3NT P
1H P 1S P 2NT P 3C P 3S P 3NT P
1D P 1S P 2NT P 3C P 3H P 3S P 3NT P
1D P 1S P 2NT P 3C P 3H P 3S P 4S P 4S
1D P
1D P 2H P 2S P
1D P 2H P 3D P
1D P 2H P 2S P 3D P
1D P 1H P
1D P 1S P
1C P 1H P
1H P 1S P
1NT 2D X P P
1NT 2D X P P P
1NT 2D X XX P
1D P 2D P
1D P 2D P 2H P
1D P 2D P 2H P 2S P
1D P 2D P 2H P 2S P 2NT P
1D P 2D P 2H P 2S P 3C P
1D P 2D P 2H P 2S P 3D P
1D P 2D P 2H P 2S P 2NT P 3NT
1C 1S 2H P
1D 1S 2H P
1C 1H 2S P
1D 1H 2S P
1H 1S 2H P
1D 1S 2C P
2C P 2D P 2H P 2S P
2C P 2D P 2H P 2S P 3C P
2C P 2D P 2H P 2S P 3D P 3H P
2C 2D 2H P 2S P
2C P 2D X 2H P 2S P
1H P 2C P 6H P P 6S
1S P 2C P 6D P P 6H
1H P 2C P 6S P P 6D
3S 4H 4S 6H P P 6S
4NT P
4NT P 5C P 5H P
4NT P 5D P 5NT P
4NT P 5H P 6D P
1D P 1H P 1S P
1D P 1S P 3C P
1H P
1S P
1D 1H X P 2S 3H
1C 1H X P 2H 3H
1D 1H X P 2S 3H P P
1D 1S X P 2H 3S
1S 2D 3D P
1H 2C 3C P
1S 2H 3H P
1S P P 2D P 3D P
1H P P 2C P 3C P
P P 1S P 2NT P
P P 1H P 2NT P 3H P
P P 1S P 2NT P 3S P 4S P
P P 1S P 2NT P 3D P
P P 1S P 2NT P 3D P 4S P
P P 1H P 2NT P 4D P 4H
P P 1S P 2NT P 4H P
P P 1S P 2C P
P P 1S P 2C P 2S P 3S P
P P 1S P 2C P 2D P 3S P
P P 1S P 2C P 2D P 3S P 4S
P P 1H P 2C P 2NT P 3NT P
P P 1H P 2C P 2NT P 3H P 4H P
P P 1S P 2C P 2H P 3H P
P P 1S P 2C P 2H P 3H P 4H P
P P 1S P 2C P 2NT P 3S P
1C P 1H P 1NT P 2C P 2D P 2H P 2NT P
1C P 1H P 1NT P 2C P 2D P 2H P 3H P
1C P 1H P 1NT P 2C P 2D P 2H P 3H P 3NT
1C P 1H P 1NT P 2C P 2H P 3NT P
1C P 1H P 1NT P 2C P 2S P 3NT P
1C P 1H P 1NT P 2C P 2D P 2NT P 3NT
1C P 1H P 1NT P 2C P 2D P 2S P 2NT P 3NT P
1C P 1H P 1NT P 2C P 2H P 2NT P 3NT
1C P 1H P 1NT P 2C P 2H P 2NT P 4H
1C P 1H P 1NT P 2C P 2H P 3H P 4H
1C P 1H P 1NT P
1C P 1H P 1NT P 2C P
1C P 1H P 1NT P 2C P 2D P
1C P 1H P 1NT P 2C P 2D P 2S P
1C P 1H P 1NT P 2C P 2D P 2S P 3NT P
1D P 1S P 2H P 2NT P
1H P 1S P 2D P 2NT P
1C P 1D P 2C P 2NT P
1D P 1H P 2C P 2NT P
1D P 1S P 2H P 2NT P 3H P 3S P
1D P 2NT P
1C P 1D P 2C P 2NT P 3S
1S P 3C P 3D P
1H P 3D P 3H P
1H P 3C P 4C P
1S P 3D P 4D P
1S P 3C P 3H P
1S P 3C P 3NT P
2NT P 3S P
2NT P 3S P 4C P 4S P
1H P 1S P 2S P 3NT P
1S P 1NT P 3D P 3NT P
2S P 2NT P 3S P 3NT P
2H P 2NT P 3H P 3NT P
1H P 3NT P
1D P 3NT P
1S P 2H P 3NT P
4H 4NT P
2H 4NT P
3S 4NT P
4S 4NT P
1H 4NT P
2C P 2D P 3C P 3NT P
2C P 2D P 3D P 3NT P
2C P 2D P 3D P 3NT P 4D P 5D P
2C P 2D P 3D P 5D P
2C P 2D P 3D P 3S P 4D P 4S
2C P 2D P 2H P 4H P
2C P 2D P 3C P 4C P
2C P 3NT P 4D P
2C P 2D P 2NT P 4H P
2C P 2D P 2H P 3C P 3D P 4H P
2C 4C 4H P
2C 4D 4H P
2C 4S 5H P
2C P 2D P 2H P 3C P 4H
1C P 1D P 1NT P 2C P 2H P 2NT P
1C P 1D P 1NT P 2C P 2H P 2NT P 3S P
2C P 2D P 2NT P 3D P
2C P 2D P 2NT P 3D P 3H P
2C P 2D P 2S P 2NT P 3D P
2C P 2D P 2S P 2NT P 3D P 3S P
2C P 2D P 2S P 2NT P 3D P 3S P 4S
2C P 2D X 2NT P 3D P
2C P 2D P 2NT P 3D P 3H P 3NT P
2C P 2D P 2NT P 3D P 3H P 4H P
2C P 2D P 2NT P 3C P 3H P 4H P
2C P 2D P 2NT P 3C P 3D P 4H P
2C P 2D P 2NT P 3C P 3S P 4S P
2C P 2D P 2NT P 3D P 3H P 4H P
2C P 2D P 2NT P 3H P 3S P 4S P
2C P 2D P 2H P 2S P 2NT P 3D P 3H P 4H P
2C P 2D P 2H P 2S P 2NT P 3C P 3H P 4H P
1D P 1H 2S X P
1C P 1S 2H X P
1D P 1S 2C X P
1H P 1S 2D X P
1C P 1H 2D X P
1D P 2C 2H X P
1D P 1H 2S X P 3H P
1H 2D P 3D X P
1C 1S P 4S X P
1NT 2S P 3S X P
1S 3D P P X P
1H 2D P P X P
1H 2D P 3D X P
1C 1S P P 2D P
1C 1S P P 1H? P
1C 1D P P 1H P
1C 1H P P 1S P
1S 2D 4S 5D
1H P 4H 5C
1S 2H 4S 5H
1C P 3NT 5D
1H 2C 4H 5C
1H 1S 4S 5D
P P 1H 2S 4H 5S
1S 2D 4S 5D P P
1D 2H 3NT 5H
2H P 4H 5C P P
3S P 4S 5D P P
2D P 4D 5S P P
3C P 5C 5H P P
2S P 4S 6H P P
3H P 4H 5S P P
1D X 2NT X P P
1D X 2NT X P
1D X 2NT X
1H 2S X XX
P P P 2S X XX
1H 2S P P X XX
1C 1H X XX
1D P 1S X 2NT X P
""".strip().splitlines()

EXPL = ['', '', 'x', 'ml', 'strong']


def parse_pattern(pat, rng):
    calls = []
    for tok in pat.split():
        tok = tok.rstrip('?')
        if tok == 'P':
            calls.append(['P', False, '', ''])
        else:
            art = rng.random() < 0.4
            calls.append([tok, art, rng.choice(EXPL), ''])
    return calls


def random_deal(rng):
    cards = list(range(52))
    rng.shuffle(cards)
    hands = []
    for h in range(4):
        sub = sorted(cards[13 * h:13 * h + 13])
        hands.append('.'.join(''.join('AKQJT98765432'[c % 13] for c in sub if c // 13 == su) for su in range(4)))
    return 'N:' + ' '.join(hands)


SHAPES = [(4, 3, 3, 3), (4, 4, 3, 2), (5, 3, 3, 2), (5, 4, 2, 2), (5, 4, 3, 1), (6, 3, 2, 2), (6, 4, 2, 1), (5, 5, 2, 1),
          (5, 5, 3, 0), (4, 4, 4, 1), (7, 3, 2, 1), (6, 5, 1, 1), (5, 4, 4, 0), (6, 3, 3, 1), (4, 4, 5, 0), (3, 3, 3, 4),
          (6, 2, 2, 3), (7, 2, 2, 2), (4, 3, 5, 1), (5, 1, 4, 3), (1, 5, 4, 3), (2, 4, 6, 1), (4, 5, 3, 1), (5, 4, 1, 3)]


def shaped_deal(rng):
    deck = list(range(52))
    hands = [None] * 4
    order = list(range(4))
    rng.shuffle(order)
    for h in order[:3]:
        if rng.random() < 0.7:
            shape = list(rng.choice(SHAPES))
            rng.shuffle(shape)
            w = rng.choice([0.15, 0.5, 1.0, 1.0, 2.5, 4.0])
            got = []
            for su in range(4):
                avail = [c for c in deck if c // 13 == su]
                for _ in range(shape[su]):
                    if not avail:
                        avail = list(deck)
                    weights = [w if c % 13 < 4 else 1.0 for c in avail]
                    c = rng.choices(avail, weights)[0]
                    avail.remove(c)
                    deck.remove(c)
                    got.append(c)
            hands[h] = got
    rng.shuffle(deck)
    for h in range(4):
        if hands[h] is None:
            hands[h] = []
    for h in range(4):
        while len(hands[h]) < 13:
            hands[h].append(deck.pop())
    out = []
    for h in range(4):
        sub = sorted(hands[h])
        out.append('.'.join(''.join('AKQJT98765432'[c % 13] for c in sub if c // 13 == su) for su in range(4)))
    return 'N:' + ' '.join(out)


def targeted_records(reps, seed=20261201):
    rng = random.Random(seed)
    for pi, pat in enumerate(PATTERNS):
        for r in range(reps):
            calls = parse_pattern(pat, rng)
            if rng.random() < 0.25:
                calls = [['P', False, '', '']] + calls
            yield {'system': rng.choice(SYSTEMS), 'pbn': shaped_deal(rng) if rng.random() < 0.8 else random_deal(rng), 'dealer': rng.choice('NESW'),
                   'vul': rng.choice(['None', 'N-S', 'E-W', 'Both']), 'calls': calls, 'seed': 'targ', 'i': pi * 1000 + r}


def explicit_records(reps, seed=20261202):
    rng = random.Random(seed)
    cases = [('Precision90M', 'A.J2.J9753.AKQT9', '9873.K54.62.7432', '1D P 1H P'),
             ('Precision90M', '-.AQ5.AK975.QT974', 'Q8754.J63.42.862', '1D P 1S P'),
             ('TwoOverOne', 'AKJ72.AJ4.642.32', '3.Q942.QJT852.T7', '1S P'),
             ('TwoOverOne', 'KQT82.A83.K54.63', '4.QJT65.Q874.T63', '1S P'),
             ('TwoOverOne', 'AQ874.KJ3.A82.65', '93.-.KJ953.987542', '1S P'),
             ('SAYC', 'AQ874.KJ3.A82.65', '93.-.KJ953.987542', '1S P'),
             ('Precision90M', 'QJ43.KT.Q963.KQ6', 'K962.AQ853.5.J94', '1D P 1H P'),
             ('Precision90M', 'KJ82.T6.AKT7.743', 'Q9.AQ874.84.AQ96', '1D P 1H P')]
    for ci, (system, hn, hs, calls) in enumerate(cases):
        def cards(h):
            out = []
            for su, part in enumerate(h.split('.')):
                out += [su * 13 + 'AKQJT98765432'.index(ch) for ch in part if ch != '-']
            return out
        used = set(cards(hn)) | set(cards(hs))
        for r in range(reps):
            rest = [c for c in range(52) if c not in used]
            rng.shuffle(rest)
            hands = [cards(hn), rest[:13], cards(hs), rest[13:26]]
            txt = ['.'.join(''.join('AKQJT98765432'[c % 13] for c in sorted(h) if c // 13 == su) for su in range(4)) for h in hands]
            yield {'system': system, 'pbn': 'N:' + ' '.join(txt), 'dealer': 'N', 'vul': rng.choice(['None', 'Both']),
                   'calls': parse_pattern(calls, rng), 'seed': 'expl', 'i': ci * 1000 + r}


def tup(b):
    return X.tup(b)


EXPLS = ['', 'x', 'Second suit x', 'Natural 1H overcall', 'Natural rebid 2H', 'Decline UCB', 'Landy preference',
         'Weak jump overcall', 'Truscott y', 'Rebid 6-card suit', 'Rebid 7-card suit', 'Rebid 5-card suit',
         'raise (GF)', '1NT overcall', 'Advance takeout X', 'Advance']


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--limit', type=int, default=0)
    ap.add_argument('--corpus', nargs='*')
    ap.add_argument('--show', type=int, default=8)
    ap.add_argument('--synthetic', type=int, default=1500)
    ap.add_argument('--targeted', type=int, default=25)
    a = ap.parse_args()
    paths = a.corpus or sorted(glob.glob(os.path.join(HERE, '..', 'corpus', 'bid', '*_2.jsonl.zst')))
    stats, hits, shown = {}, {}, [0]

    def record(name, py, rs, label, extra=''):
        s = stats.setdefault(name, [0, 0, 0])
        s[0] += 1
        if py[0] == 'exc':
            s[2] += 1
        elif py[1] not in (None, False):
            hits[name] = hits.get(name, 0) + 1
        if not (py[0] == rs[0] and (py[0] == 'exc' or py[1] == rs[1])):
            s[1] += 1
            if shown[0] < a.show:
                shown[0] += 1
                print(f'FAIL {name} {label} {extra}:\n  python {py!r}\n  rust   {rs!r}')

    def extra_check(name, ci, py_call, args, label):
        try:
            py = ('ok', X.canon(py_call()))
        except Exception as ex:
            py = ('exc', type(ex).__name__)
        rs = biq_rs.nb_l1b_extra_call(name, *ci, tuple(args))
        rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
        record(name, py, rs, label, f'args {args!r}')

    adapters = {n: D.resolve(n) for n in biq_rs.bidder_names() if n.startswith('native_bidder.')}
    mine = [n for n in open(os.path.join(HERE, '..', 'biq_core', 'src', 'bidder', 'nb_l1b.rs')).read().split('"')
            if n.startswith('native_bidder.')]
    adapters = {n: adapters[n] for n in mine}
    rng = random.Random(7)
    sysc = {}

    base_hand = Hand.from_pbn('AKQJ2.K43.987.T65')
    base_in = ([c.code52() for c in base_hand.cards], 0, 0, 'None', [], 'SAYC', D.SYSTEMS_DIR)
    for b in X.synthetic_bids():
        for mode in (None, 'answer', 'rebid', 'other'):
            for hcp in (0, 21, 22):
                extra_check('_switch_1c_out', base_in, lambda: nb._switch_1c_out(b, mode, hcp), [tup(b), mode, hcp], 'synthetic')

    def records():
        yield from X.limited(D.records(paths, 3000), a.limit)
        yield from X.synthetic_records(a.synthetic)
        yield from targeted_records(a.targeted)
        yield from explicit_records(max(a.targeted, 4))

    points = 0
    for rec in records():
        system_name = rec['system']
        system = sysc.setdefault(system_name, D.get_system(system_name))
        hands = rec['pbn'][2:].split(' ')
        dealer = Seat.from_char(rec['dealer'])
        vul = Vulnerability(rec['vul'])
        auction, auction_in = [], []
        ncalls = len(rec['calls'])
        for k in range(ncalls + 1):
            call = rec['calls'][k] if k < ncalls else None
            if call is not None and call[0] == 'ERR':
                break
            real = Seat((int(dealer) + k) % 4)
            seats = [real]
            if rec['seed'] == 'targ' and rng.random() < 0.6:
                seats.append(Seat(rng.choice([s for s in range(4) if s != int(real)])))
            for seat in seats:
                hand = Hand.from_pbn(hands[int(seat)])
                state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
                e = nb.evaluate_hand(hand)
                ci = ([c.code52() for c in hand.cards], int(seat), int(dealer), vul.value, list(auction_in), system_name, D.SYSTEMS_DIR)
                lab = f'{system_name} {rec["seed"]} #{rec["i"]} call {k} seat {int(seat)}'
                ctx = {'state': state, 'e': e, 'system': system, 'hand': hand}
                for n, (f, order) in adapters.items():
                    try:
                        py = ('ok', D.canon(f(*[ctx[o] for o in order])))
                    except Exception as ex:
                        py = ('exc', type(ex).__name__)
                    rs = biq_rs.bidder_call(n, ci[0], ci[1], ci[2], vul.value, ci[4], system_name, D.SYSTEMS_DIR)
                    rs = (rs[0], D.canon_rs(rs[1])) if rs[0] == 'ok' else ('exc', None)
                    record(n, py, rs, lab, f'auction {[b.to_str() for b in auction]} hand {hands[int(seat)]}')
                for raw in (Bid(is_pass=True), Bid(level=1, suit=Suit.CLUBS)):
                    extra_check('_resp_1nt_misfit', ci, lambda: nb._resp_1nt_misfit(raw, state, e, system), [tup(raw)], lab)
                    extra_check('_negx_raise_comp', ci, lambda: nb._negx_raise_comp(raw, state, e), [tup(raw)], lab)
                for m in (Suit.CLUBS, Suit.DIAMONDS):
                    extra_check('_bid_minor_naturally', ci, lambda: nb._bid_minor_naturally(state, m), [int(m)], lab)
                extra_check('_legalize', ci, lambda: nb._legalize(None, state), [None], lab)
                for _ in range(6):
                    cb = Bid(level=rng.randint(1, 7), suit=Suit(rng.randint(0, 4)), alert=rng.random() < 0.3,
                             explanation=rng.choice(EXPLS))
                    extra_check('_legalize', ci, lambda: nb._legalize(cb, state), [tup(cb)], lab)
                for b in [x for _, x in state.bids][-2:]:
                    extra_check('_legalize', ci, lambda: nb._legalize(b, state), [tup(b)], lab)
            points += 1
            if call is not None:
                b = Bid.from_str(call[0])
                b.alert, b.explanation, b.rule_reason = call[1], call[2], call[3]
                auction.append(b)
                auction_in.append((b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double,
                                   b.is_redouble, bool(call[1]), call[2], call[3]))
    bad, untested = 0, 0
    for n, (c, m, ex) in sorted(stats.items()):
        bad += m
        print(f'{"OK  " if m == 0 and c else "DIFF"} {n}: {c} checks, {m} mismatches, {ex} python exceptions, {hits.get(n, 0)} hits')
    for n in list(adapters) + ['_resp_1nt_misfit', '_negx_raise_comp', '_bid_minor_naturally', '_legalize', '_switch_1c_out']:
        key = n if n in stats else n
        if key not in stats or not stats[key][0]:
            untested += 1
            print(f'UNTESTED {n}')
    zero = [n for n in stats if not hits.get(n)]
    print(f'no hits (always None/False/exception): {zero}')
    print(f'decision points {points}, functions {len(stats)}, mismatches {bad}, untested {untested}')
    sys.exit(1 if bad or untested else 0)


if __name__ == '__main__':
    main()
