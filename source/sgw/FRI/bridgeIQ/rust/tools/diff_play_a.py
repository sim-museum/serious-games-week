#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import glob
import math
import os
import random
import subprocess
import sys
import tempfile
from collections import defaultdict

os.environ['BIQ_RS_FIXES'] = '0'

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.join(HERE, '..', '..', 'bridgeIQ')
sys.path.insert(0, APP)
sys.path.insert(0, HERE)

import play_wire as PW
from play_wire import board_to_wire
from backend import biq_rs as rs
from backend import (decl_infer as DI, def_follow as DF, native_lead as NL, play_belief as PB,
                     signal_read as SR, signals as SG)
from backend.models import Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick, Vulnerability

PARTS = ['native_lead', 'signals', 'signal_read', 'def_follow', 'decl_infer', 'play_belief']
ENUMS = (Seat, Suit)


def C(x):
    return Card.from_code52(x)


def codes(cs):
    return [c.code52() for c in cs]

def norm(x):
    if isinstance(x, bool):
        return 'true' if x else 'false'
    if isinstance(x, float):
        return ('f', x.hex())
    if isinstance(x, Card):
        return x.code52()
    if hasattr(x, 'value') and hasattr(x, 'name') and isinstance(x, int):
        return int(x)
    if isinstance(x, (list, tuple)):
        return [norm(y) for y in x]
    if isinstance(x, (set, frozenset)):
        items = [norm(y) for y in x]
        try:
            return sorted(items)
        except TypeError:
            return sorted(items, key=repr)
    if isinstance(x, dict):
        return sorted(([norm(k), norm(v)] for k, v in x.items()), key=repr)
    return x


class Stats:
    def __init__(self):
        self.n = defaultdict(int)
        self.exc = defaultdict(int)
        self.nontriv = defaultdict(int)
        self.bad = defaultdict(int)
        self.shown = defaultdict(int)

    def check(self, name, py, rsf, nontrivial=None):
        self.n[name] += 1
        try:
            p = ('ok', norm(py()))
        except Exception as e:
            p = ('exc', type(e).__name__)
        try:
            r = ('ok', norm(rsf()))
        except Exception as e:
            r = ('exc', type(e).__name__)
        if p[0] == 'exc' and r[0] == 'exc':
            self.exc[name] += 1
            return None
        if p != r:
            self.bad[name] += 1
            if self.shown[name] < 4:
                self.shown[name] += 1
                print(f'MISMATCH {name}:\n   python {str(p)[:400]}\n   rust   {str(r)[:400]}')
            return None
        v = p[1]
        if nontrivial is None:
            ok = v not in (None, [], False, 'false', 0, '', ['f', (0.0).hex()])
        else:
            ok = nontrivial(v)
        if ok:
            self.nontriv[name] += 1
        return v

    def report(self, allow_trivial=()):
        bad = sum(self.bad.values())
        print(f'{"function":34s} {"calls":>8s} {"both-raise":>10s} {"non-trivial":>11s} {"mismatch":>8s}')
        unex = []
        for k in sorted(self.n):
            print(f'{k:34s} {self.n[k]:8d} {self.exc[k]:10d} {self.nontriv[k]:11d} {self.bad[k]:8d}')
            if self.nontriv[k] == 0 and k not in allow_trivial:
                unex.append(k)
        if unex:
            print('NOT EXERCISED (no non-trivial result):', ', '.join(unex))
        print(f'mismatches: {bad}')
        return bad == 0 and not unex


ST = Stats()
chk = ST.check

def corpus_files(corpus_dir, seeds):
    fs = []
    for s in seeds:
        fs += sorted(glob.glob(os.path.join(corpus_dir, f'*_{s}.jsonl.zst')))
    return fs


def gen_positions(paths, per_file, seed, min_played=0, rand_contract=False):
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
            if rand_contract:
                board.contract = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(5)), doubled=rng.random() < .2,
                                          redoubled=False, declarer=Seat(rng.randrange(4)))
            if board.contract is None:
                continue
            import copy
            original = copy.deepcopy(board.hands)
            trump = None if board.contract.suit == Suit.NOTRUMP else board.contract.suit
            decl = board.contract.declarer
            n_play = rng.randrange(min_played, 52)
            leader = decl.next()
            seat = leader
            board.current_trick = None
            for _ in range(n_play):
                if board.current_trick is None:
                    board.current_trick = Trick(leader=seat)
                hand = board.hands[seat]
                t = board.current_trick
                follow = [c for c in hand.cards if t.cards and c.suit == t.cards[0].suit]
                card = rng.choice(follow or hand.cards)
                hand.remove_card(card)
                t.add_card(card, trump)
                if t.is_complete():
                    board.tricks.append(t)
                    if t.winner in (decl, decl.partner()):
                        board.declarer_tricks += 1
                    else:
                        board.defense_tricks += 1
                    seat = t.winner
                    board.current_trick = None
                else:
                    seat = seat.next()
            yield board, {'original_hands': original, 'played': n_play, 'to_play': seat, 'system': rec['system']}


def trump_of(board):
    c = board.contract
    return None if c.suit == Suit.NOTRUMP else c.suit


def cur_trick(board):
    return list(board.current_trick.cards) if board.current_trick is not None else []


def legal_cards(board, seat, trick):
    hand = board.hands[seat].cards
    follow = [c for c in hand if trick and c.suit == trick[0].suit]
    return follow or list(hand)


def iv(x):
    return None if x is None else int(x)

def synth_bid_strs(rng):
    n = rng.choice([0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 16])
    out = []
    for _ in range(n):
        r = rng.random()
        if r < .35:
            out.append('P')
        elif r < .40:
            out.append('X')
        elif r < .43:
            out.append('XX')
        else:
            lvl = rng.choice([1, 1, 1, 2, 2, 2, 3, 4, 4, 5, 6, 7])
            out.append(f'{lvl}{rng.choice(["S", "H", "D", "C", "NT", "NT", "C", "D"])}')
    return out


def synth_board(rng):
    b = BoardState()
    b.dealer = Seat(rng.randrange(4))
    b.vulnerability = rng.choice(list(Vulnerability))
    b.auction = [Bid.from_str(s) for s in synth_bid_strs(rng)]
    b.contract = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(5)), doubled=False, redoubled=False,
                          declarer=Seat(rng.randrange(4)))
    return b


def native_lead_calls(board, w, hands, dealer_only=False):
    ctr, auction, dealer, vul = board.contract, board.auction, board.dealer, board.vulnerability
    for L in Seat:
        hand = hands[L]
        hc = codes(hand.cards)
        chk('select_opening_lead',
            lambda: (lambda d: (d.card, d.suit_choice_reason, d.card_choice_reason))(
                NL.select_opening_lead(hand, ctr, auction, dealer, L, vul)),
            lambda: rs.nl_select_opening_lead(w, hc, int(L)))
        ps = NL._partner_suits(auction, L, dealer)
        os_ = NL._opp_suits(auction, L, dealer)
        chk('_partner_suits', lambda: NL._partner_suits(auction, L, dealer), lambda: rs.nl_partner_suits(w, int(L)))
        chk('_opp_suits', lambda: NL._opp_suits(auction, L, dealer), lambda: rs.nl_opp_suits(w, int(L)))
        chk('_declarer_suits', lambda: NL._declarer_suits(auction, dealer, L), lambda: rs.nl_declarer_suits(w, int(L)))
        chk('_bid_suits_by_seat', lambda: NL._bid_suits_by_seat(auction, dealer, L),
            lambda: rs.nl_bid_suits_by_seat(w, int(L)))
        for suit in (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS):
            cs = NL._suit_cards(hand, suit)
            cc = codes(cs)
            chk('_suit_cards', lambda: NL._suit_cards(hand, suit), lambda: rs.nl_suit_cards(hc, int(suit)))
            chk('_suit_token_string', lambda: NL._suit_token_string(cs), lambda: rs.nl_suit_token_string(cc))
            chk('_fourth_best', lambda: NL._fourth_best(cs), lambda: rs.nl_fourth_best(cc))
            for istr in (True, False):
                for pst in (True, False):
                    chk('_pick_card_from_suit', lambda: NL._pick_card_from_suit(cs, istr, partners_suit=pst, trump_suit=ctr.suit),
                        lambda: rs.nl_pick_card_from_suit(cc, istr, pst, int(ctr.suit)))
            for vl in (False, True):
                chk('_score_suit_for_lead',
                    lambda: (lambda s: None if s is None else (s.suit, s.score, s.explanation))(
                        NL._score_suit_for_lead(hand, suit, ctr, ps, os_, vl)),
                    lambda: rs.nl_score_suit_for_lead(hc, int(suit), w, [int(x) for x in ps], [int(x) for x in os_], vl))


def part_native_lead(positions, rng, args):
    n = 0
    for board, info in positions:
        if n >= args.lead_positions:
            break
        n += 1
        native_lead_calls(board, board_to_wire(board), info['original_hands'])
    for _ in range(args.synth):
        b = synth_board(rng)
        deck = list(range(52))
        rng.shuffle(deck)
        hands = {s: Hand(cards=[C(c) for c in deck[13 * int(s):13 * int(s) + 13]]) for s in Seat}
        native_lead_calls(b, board_to_wire(b), hands)
    for _ in range(40):
        b = synth_board(rng)
        b.contract = Contract(level=rng.randint(1, 7), suit=Suit(rng.randrange(4)), doubled=False, redoubled=False,
                              declarer=Seat(rng.randrange(4)))
        ts = int(b.contract.suit)
        mine = [Card(Suit(ts), r) for r in rng.sample(range(13), rng.randint(0, 13))]
        hands = {s: Hand(cards=list(mine)) for s in Seat}
        native_lead_calls(b, board_to_wire(b), hands)
    for mask in range(1 << 13):
        cs = [Card(Suit.SPADES, r) for r in range(13) if mask >> r & 1]
        cc = codes(cs)
        for istr in (True, False):
            for pst in (True, False):
                chk('_pick_card_from_suit', lambda: NL._pick_card_from_suit(cs, istr, partners_suit=pst, trump_suit=None),
                    lambda: rs.nl_pick_card_from_suit(cc, istr, pst, None))
        chk('_suit_token_string', lambda: NL._suit_token_string(cs), lambda: rs.nl_suit_token_string(cc))

def sig_states():
    for udca in (False, True):
        for en in (True, False):
            yield udca, en


def set_sig(udca, en):
    SG.set_convention(udca)
    SG.set_enabled(en)
    rs.sg_set_convention(udca)
    rs.sg_set_enabled(en)


def part_signals(positions, rng, args):
    flags = (SG._SAFE, SG._SELECTIVE, SG._COMMON_VIEW)
    assert tuple(rs.sg_flags()) == flags, (rs.sg_flags(), flags)
    assert rs.sg_is_udca() == SG.is_udca() and rs.sg_is_enabled() == SG.is_enabled()
    for pos_i, (board, info) in enumerate(positions):
        w = board_to_wire(board)
        seat = info['to_play']
        decl = board.contract.declarer
        trump = trump_of(board)
        tr = iv(trump)
        trick = cur_trick(board)
        tc = codes(trick)
        hand = board.hands[seat].cards
        legal = legal_cards(board, seat, trick)
        variants = [list(legal)]
        if len(legal) >= 2:
            k = rng.randint(2, len(legal))
            v = rng.sample(legal, k)
            variants.append(v)
            by = defaultdict(list)
            for c in legal:
                by[c.suit].append(c)
            for s, cs in by.items():
                cs = sorted(cs, key=lambda c: c.rank)
                if len(cs) >= 2:
                    i = rng.randrange(len(cs) - 1)
                    j = rng.randint(i + 2, len(cs))
                    variants.append(cs[i:j])
        variants.append(rng.sample(list(hand), min(len(hand), rng.randint(1, 4))))
        for cands in variants:
            cc = codes(cands)
            chk('lowest_card', lambda: SG.lowest_card(cands), lambda: rs.sg_lowest_card(cc))
            chk('_hl_high', lambda: SG._hl(cands, True), lambda: rs.sg_hl(cc, True))
            chk('_hl_low', lambda: SG._hl(cands, False), lambda: rs.sg_hl(cc, False))
            chk('_discard_signal', lambda: SG._discard_signal(cands, board, seat, trump),
                lambda: rs.sg_discard_signal(cc, w, int(seat), tr))
            for udca, en in sig_states():
                set_sig(udca, en)
                chk('choose_signal_card', lambda: SG.choose_signal_card(cands, board, seat, trick, decl, trump),
                    lambda: rs.sg_choose_signal_card(cc, w, int(seat), tc, int(decl), tr),
                    nontrivial=lambda v: True)
        set_sig(False, True)
        sc = [c for c in hand if trick and c.suit == trick[0].suit] or list(hand)
        chk('_like_suit', lambda: SG._like_suit(sc, trump), lambda: rs.sg_like_suit(codes(sc), tr))
        if trick:
            led = trick[0].suit
            chk('_hidden_ak', lambda: SG._hidden_ak(board, seat, trick, decl, led),
                lambda: rs.sg_hidden_ak(w, int(seat), tc, int(decl), int(led)), nontrivial=lambda v: v not in (0, None))
            leader = Seat((seat.value - len(trick)) % 4)
            chk('_winner_seat', lambda: SG._winner_seat(trick, leader, trump), lambda: rs.sg_winner_seat(tc, int(leader), tr))
    for lead in [None] + list(range(13)):
        for tc_ in (False, True):
            for _ in range(60):
                ranks = sorted(rng.sample(range(13), rng.randint(0, 6)))
                chk('attitude_like', lambda: SG.attitude_like(lead, ranks, tc_), lambda: rs.sg_attitude_like(lead, ranks, tc_))
    for h in (-1, 0, 1, 2, 3):
        chk('count_wanted', lambda: SG.count_wanted(h), lambda: rs.sg_count_wanted(h), nontrivial=lambda v: True)
    for _ in range(300):
        cs = [C(c) for c in rng.sample(range(52), rng.randint(0, 6))]
        cc = codes(cs)
        chk('lowest_card', lambda: SG.lowest_card(cs), lambda: rs.sg_lowest_card(cc))
        chk('_hl_high', lambda: SG._hl(cs, True), lambda: rs.sg_hl(cc, True))
        chk('_hl_low', lambda: SG._hl(cs, False), lambda: rs.sg_hl(cc, False))
        t = rng.choice([None, Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS])
        chk('_like_suit', lambda: SG._like_suit(cs, t), lambda: rs.sg_like_suit(cc, iv(t)))
        ld = Seat(rng.randrange(4))
        chk('_winner_seat', lambda: SG._winner_seat(cs, ld, t), lambda: rs.sg_winner_seat(cc, int(ld), iv(t)))
    for udca, en in sig_states():
        set_sig(udca, en)
        assert rs.sg_is_udca() == SG.is_udca() == udca and rs.sg_is_enabled() == SG.is_enabled() == en
    set_sig(False, True)


def alt_hands(board, seat, rng, k=2):
    actual = {c.code52() for c in board.hands[seat].cards}
    pool = [c.code52() for s in Seat if s != seat for c in board.hands[s].cards]
    out = [actual]
    for _ in range(k):
        out.append(set(rng.sample(pool, min(len(actual), len(pool)))) if actual else set())
    return out


def part_signal_read(positions, rng, args):
    assert tuple(rs.sg_flags()) == (SG._SAFE, SG._SELECTIVE, SG._COMMON_VIEW)
    for board, info in positions:
        w = board_to_wire(board)
        decl = board.contract.declarer
        trump = trump_of(board)
        tr = iv(trump)
        for seat in Seat:
            recs = SR.read(board, seat, decl, trump)
            chk('read', lambda: SR.read(board, seat, decl, trump), lambda: rs.sr_read(w, int(seat), int(decl), tr))
            if not recs:
                continue
            partner = seat.partner()
            for udca in (False, True):
                SG.set_convention(udca)
                rs.sg_set_convention(udca)
                for rem in alt_hands(board, partner, rng):
                    chk('consistent', lambda: SR.consistent(recs, rem), lambda: rs.sr_consistent(recs, rem),
                        nontrivial=lambda v: True)
                    chk('consistent_false', lambda: SR.consistent(recs, rem), lambda: rs.sr_consistent(recs, rem),
                        nontrivial=lambda v: v == 'false')
                    chk('mis_signals', lambda: SR.mis_signals(recs, rem), lambda: rs.sr_mis_signals(recs, rem))
                    for rec in recs:
                        h = SR._hand_at(rec, rem)
                        chk('_hand_at', lambda: SR._hand_at(rec, rem), lambda: rs.sr_hand_at(rec, rem))
                        chk('_convention_card', lambda: SR._convention_card(rec, h), lambda: rs.sr_convention_card(rec, h))
                        chk('is_clear_spot', lambda: SR.is_clear_spot(rec, h), lambda: rs.sr_is_clear_spot(rec, h))
                        in_suit = sorted(c for c in h if c // 13 == rec['suit'])
                        chk('_could_win', lambda: SR._could_win(rec, in_suit), lambda: rs.sr_could_win(rec, in_suit))
                SG.set_convention(False)
                rs.sg_set_convention(False)
        seat = info['to_play']
        trick = cur_trick(board)
        chk('readable_now', lambda: SR.readable_now(board, seat, trick, trump),
            lambda: rs.sr_readable_now(w, int(seat), codes(trick), tr))
        for t in board.tricks:
            cs = list(t.cards)
            chk('_winner_pos', lambda: SR._winner_pos(cs, trump), lambda: rs.sr_winner_pos(codes(cs), tr),
                nontrivial=lambda v: True)

NAMES = [s + r for s in 'SHDC' for r in DF.RK]


def part_def_follow(positions, rng, args):
    enabled0 = dict(DF.ENABLED)
    assert dict(rs.df_enabled()) == enabled0, (rs.df_enabled(), enabled0)
    assert rs.df_disc_margin() == DF._KEEP_PSUIT_MARGIN
    assert rs.df_any_on() == DF.any_on()
    for s in 'NESW':
        for k in range(-5, 6):
            chk('nxt', lambda: DF.nxt(s, k), lambda: rs.df_nxt(s, k))
    for c in NAMES:
        chk('rk', lambda: DF.rk(c), lambda: rs.df_rk(c))
    for i in range(52):
        chk('_name', lambda: DF._name(C(i)), lambda: rs.df_name(i))
    for _ in range(3000):
        trick = rng.sample(NAMES, rng.randint(1, 4))
        tm = rng.choice([None, 'S', 'H', 'D', 'C'])
        chk('winner_idx', lambda: DF.winner_idx(trick, tm), lambda: rs.df_winner_idx(trick, tm), nontrivial=lambda v: True)
        a, b = rng.sample(NAMES, 2)
        chk('beats', lambda: DF.beats(a, b, tm), lambda: rs.df_beats(a, b, tm))
        suit = rng.choice('SHDC')
        mine_all = set(rng.sample(NAMES, rng.randint(0, 26)))
        gone = set(rng.sample(NAMES, rng.randint(0, 26)))
        cur = set(rng.sample(sorted(gone), min(len(gone), rng.randint(0, 3)))) if gone else set()
        cards = sorted(rng.sample([n for n in NAMES if n[0] == suit or rng.random() < .1], rng.randint(0, 8)))
        chk('classes', lambda: DF.classes(cards, suit, mine_all, gone | cur, cur),
            lambda: rs.df_classes(cards, suit, sorted(mine_all), sorted(gone | cur), sorted(cur)),
            nontrivial=lambda v: len(v) > 0 and any(len(g) > 1 for g in v))
    for k in ['beat_cheap', 'beat_high', 'ruff', 'ruff_high', 'underruff', 'duck_low', 'duck_high', 'disc:P', '']:
        chk('_beats_now', lambda: DF._beats_now(k), lambda: rs.df_beats_now(k), nontrivial=lambda v: v == 'true')

    state_list = [(a, b, c, d) for a in (0, 1) for b in (0, 1) for c in (0, 1) for d in (0, 1)]
    names = list(DF.RULES)
    fired = defaultdict(int)
    positions_cache = []
    for board, info in positions:
        if len(positions_cache) < 20:
            positions_cache.append((board, info))
        trick = cur_trick(board)
        if not trick:
            continue
        w = board_to_wire(board)
        tc = codes(trick)
        seats = [info['to_play']]
        if rng.random() < .3:
            seats.append(Seat(rng.randrange(4)))
        for seat in seats:
            r = chk('analyse_board', lambda: DF.analyse_board(board, seat, trick), lambda: rs.df_analyse_board(w, int(seat), tc),
                    nontrivial=lambda v: True)
            if r is None:
                continue
            f, kinds = DF.analyse_board(board, seat, trick)
            chk('keys', lambda: DF.keys(f), lambda: rs.df_keys(f), nontrivial=lambda v: True)
            if not kinds:
                continue
            ks = list(kinds)
            rng.shuffle(ks)
            base = rng.choice([0.0, 0.3, 1.0, 2.5, 7.25])
            avg = {}
            for c in ks:
                avg[c] = base - rng.choice([0, 0, 0, 1e-12, 5e-10, 1e-9, 2e-9, 0.1, 0.15, 0.1500000001, 0.2, 1.0])
            if rng.random() < .3:
                for c in ks:
                    avg[c] = base
            pick = rng.choice(ks)
            for nm_, fn in (('tie_beat', DF._tie_beat), ('third_tie', DF.third_tie), ('fourth_tie', DF.fourth_tie),
                            ('keep_psuit', DF.keep_psuit), ('parity_suit', DF.parity_suit)):
                rsfn = getattr(rs, 'df_' + nm_)
                v = chk(nm_, lambda: fn(f, kinds, avg, pick), lambda: rsfn(f, kinds, avg, pick))
                if v is not None:
                    fired[nm_] += 1
            avg_codes = {('SHDC'.index(c[0]) * 13 + DF.RK.index(c[1])): v for c, v in avg.items()}
            pk = C('SHDC'.index(pick[0]) * 13 + DF.RK.index(pick[1]))
            for st in state_list:
                for n_, on in zip(names, st):
                    DF.ENABLED[n_] = bool(on)
                    rs.df_set_rule_enabled(n_, bool(on))
                assert rs.df_any_on() == DF.any_on()
                chk('apply_rules', lambda: DF.apply_rules(f, kinds, avg, pick), lambda: rs.df_apply_rules(f, kinds, avg, pick, None))
                chk('rule_pick', lambda: DF.rule_pick(board, seat, trick, avg_codes, pk),
                    lambda: rs.df_rule_pick(w, int(seat), tc, list(avg_codes.items()), pk.code52(), None))
            for n_ in names:
                chk('apply_rules_names', lambda: DF.apply_rules(f, kinds, avg, pick, names=[n_]),
                    lambda: rs.df_apply_rules(f, kinds, avg, pick, [n_]))
                chk('rule_pick_only', lambda: DF.rule_pick(board, seat, trick, avg_codes, pk, only=n_),
                    lambda: rs.df_rule_pick(w, int(seat), tc, list(avg_codes.items()), pk.code52(), n_))
            for n_, on in enabled0.items():
                DF.ENABLED[n_] = on
                rs.df_set_rule_enabled(n_, on)
    for n_, on in enabled0.items():
        DF.ENABLED[n_] = on
        rs.df_set_rule_enabled(n_, on)
    print('rule results (non-None):', dict(fired))
    def rule_calls(f, kinds, rng):
        ks = list(kinds)
        if not ks:
            return
        rng.shuffle(ks)
        base = rng.choice([0.0, 0.3, 1.0, 2.5])
        avg = {c: base - rng.choice([0, 0, 0, 1e-12, 5e-10, 1e-9, 2e-9, 0.1, 0.15, 0.1500000001, 0.2, 1.0]) for c in ks}
        pick = rng.choice(ks)
        for nm_, fn in (('tie_beat', DF._tie_beat), ('third_tie', DF.third_tie), ('fourth_tie', DF.fourth_tie),
                        ('keep_psuit', DF.keep_psuit), ('parity_suit', DF.parity_suit)):
            rsfn = getattr(rs, 'df_' + nm_)
            v = chk(nm_, lambda: fn(f, kinds, avg, pick), lambda: rsfn(f, kinds, avg, pick))
            if v is not None:
                fired[nm_] += 1
        chk('apply_rules_names_all', lambda: DF.apply_rules(f, kinds, avg, pick, names=list(DF.RULES)),
            lambda: rs.df_apply_rules(f, kinds, avg, pick, list(DF.RULES)))

    for _ in range(args.synth):
        me, decl = rng.sample('NESW', 2) if rng.random() < .8 else (rng.choice('NESW'), rng.choice('NESW'))
        trump = rng.choice([None, 'S', 'H', 'D', 'C'])
        leader = rng.choice('NESW')
        pool = list(NAMES)
        rng.shuffle(pool)
        pos = rng.choice([1, 2, 3, 3, 2, 1, 0, 4])
        trick = [pool.pop() for _ in range(pos)]
        tricks = [(rng.choice('NESW'), [pool.pop() for _ in range(4)]) for _ in range(rng.randint(0, 4))]
        mine = sorted(pool.pop() for _ in range(rng.randint(0, 9)))
        dum = sorted(pool.pop() for _ in range(rng.randint(0, 9)))
        if trick and rng.random() < .6:
            led = trick[0][0]
            for _ in range(rng.randint(1, 3)):
                cand = [c for c in pool if c[0] == led]
                if cand:
                    c = rng.choice(cand)
                    pool.remove(c)
                    mine.append(c)
        if rng.random() < .5:
            vs = rng.choice('SHDC')
            mine = [c for c in mine if c[0] != vs]
            trick = [c for c in trick if True]
        r = chk('analyse_core', lambda: DF.analyse_core(me, decl, trump, leader, trick, tricks, mine, dum),
                lambda: rs.df_analyse_core(me, decl, trump, leader, trick, tricks, mine, dum), nontrivial=lambda v: True)
        if r is not None:
            f, kinds = DF.analyse_core(me, decl, trump, leader, trick, tricks, mine, dum)
            chk('keys', lambda: DF.keys(f), lambda: rs.df_keys(f), nontrivial=lambda v: True)
            rule_calls(f, kinds, rng)
    for _ in range(400):
        suits = rng.sample('SHDC', 4)
        trump_, led_, psu, bsu = suits
        ranks = list(DF.RK)
        def take(su, n):
            return sorted((su + r for r in rng.sample(ranks, n)), key=DF.rk)
        mine = take(psu, rng.randint(1, 3)) + take(bsu, 2)
        dum = take(bsu, 2) + take(led_, 2)
        tricks = [('E', [psu + 'A', psu + '2', psu + '3', psu + '4'])]
        trick = [led_ + 'A', led_ + 'K', led_ + 'Q']
        mine = [c for c in mine if c not in tricks[0][1] and c not in trick]
        r = chk('analyse_core', lambda: DF.analyse_core('W', 'S', trump_, 'N', trick, tricks, mine, dum),
                lambda: rs.df_analyse_core('W', 'S', trump_, 'N', trick, tricks, mine, dum), nontrivial=lambda v: True)
        if r is not None:
            f, kinds = DF.analyse_core('W', 'S', trump_, 'N', trick, tricks, mine, dum)
            rule_calls(f, kinds, rng)
            for _k in range(6):
                rule_calls(f, kinds, rng)
    print('rule results (non-None), with the synthetic cases:', dict(fired))
    assert fired['parity_suit'] > 0, 'parity_suit never fired'
    for board, info in list(positions_cache[:20]):
        w = board_to_wire(board)
        chk('rule_pick_analyse_error', lambda: DF.rule_pick(board, info['to_play'], [], {0: 1.0}, C(0)),
            lambda: rs.df_rule_pick(w, int(info['to_play']), [], [(0, 1.0)], 0, None), nontrivial=lambda v: True)
    chk('analyse_core_empty', lambda: DF.analyse_core('N', 'E', None, 'E', [], [], ['SA'], []),
        lambda: rs.df_analyse_core('N', 'E', None, 'E', [], [], ['SA'], []), nontrivial=lambda v: True)

def tricks_wire(tk):
    return [(int(l), list(cs)) for l, cs in tk]


def part_play_belief(positions, rng, args):
    assert tuple(rs.pb_consts()) == (PB.HONOUR_DISCARD_MISS, PB.THIRD_LOW_MISS, PB.FOURTH_WIN_MISS), (rs.pb_consts(),)
    for _ in range(4000):
        card = rng.randrange(52)
        hold = set(rng.sample(range(52), rng.randint(0, 20)))
        gone = set(rng.sample(range(52), rng.randint(0, 25)))
        chk('equivalents', lambda: PB.equivalents(card, hold, gone), lambda: rs.pb_equivalents(card, sorted(hold), sorted(gone)),
            nontrivial=lambda v: v > 1)
        a, b = rng.randrange(52), rng.randrange(52)
        tm = rng.choice([None, 0, 1, 2, 3])
        chk('_beats', lambda: PB._beats(a, b, tm), lambda: rs.pb_beats(a, b, tm))
        cs = rng.sample(range(52), rng.randint(1, 4))
        chk('_winner_idx', lambda: PB._winner_idx(cs, tm), lambda: rs.pb_winner_idx(cs, tm), nontrivial=lambda v: v > 0)
    for board, info in positions:
        w = board_to_wire(board)
        trump = trump_of(board)
        tr = iv(trump)
        seat = info['to_play']
        trick = cur_trick(board)
        tc = codes(trick)
        for tk_args in ((None, None), (trick, seat), (trick, None), ([], seat)):
            t_, s_ = tk_args
            chk('plays_so_far', lambda: PB.plays_so_far(board, t_, s_),
                lambda: rs.pb_plays_so_far(w, None if t_ is None else codes(t_), iv(s_)))
            chk('tricks_so_far', lambda: PB.tricks_so_far(board, t_, s_),
                lambda: rs.pb_tricks_so_far(w, None if t_ is None else codes(t_), iv(s_)))
        plays = PB.plays_so_far(board)
        plays_w = [(int(a), b, c) for a, b, c in plays]
        tk = PB.tricks_so_far(board)
        tkw = tricks_wire(tk)
        for who in Seat:
            actual = {c.code52() for c in board.hands[who].cards}
            for rem in alt_hands(board, who, rng, 2):
                chk('restricted_choice', lambda: PB.restricted_choice(plays, who, rem),
                    lambda: rs.pb_restricted_choice(plays_w, int(who), sorted(rem)), nontrivial=lambda v: v[1] != [])
                chk('honour_discard', lambda: PB.honour_discard(plays, who, rem),
                    lambda: rs.pb_honour_discard(plays_w, int(who), sorted(rem)), nontrivial=lambda v: v[1] != [])
                for tm in {None, tr}:
                    chk('third_hand_low', lambda: PB.third_hand_low(tk, who, rem, tm),
                        lambda: rs.pb_third_hand_low(tkw, int(who), sorted(rem), tm), nontrivial=lambda v: v[1] != [])
                    chk('fourth_hand_wins', lambda: PB.fourth_hand_wins(tk, who, rem, tm),
                        lambda: rs.pb_fourth_hand_wins(tkw, int(who), sorted(rem), tm), nontrivial=lambda v: v[1] != [])
        for _ in range(3):
            hidden = rng.sample(list(Seat), rng.randint(0, 3))
            hw = [int(s) for s in hidden]
            chk('last_play_note', lambda: PB.last_play_note(plays, hidden), lambda: rs.pb_last_play_note(plays_w, hw))
            last = rng.choice([0, 1, 4, 10])
            chk('readings', lambda: PB.readings(board, hidden, last), lambda: rs.pb_readings(w, hw, last))
        orig = info['original_hands']
        leader_orig = {c.code52() for c in orig[board.contract.declarer.next()].cards}
        others = [leader_orig, {c.code52() for c in orig[Seat(rng.randrange(4))].cards}, set(rng.sample(range(52), 13)),
                  set(rng.sample(range(52), 5)), {3, 77}, set()]
        for lo in others:
            for ms in (None, (0.1, 0.9)):
                chk('lead_factor', lambda: PB.lead_factor(board, lo, ms), lambda: rs.pb_lead_factor(w, sorted(lo), ms),
                    nontrivial=lambda v: v != ('f', (1.0).hex()))

def pub_for(board_hands_dummy_rem, rng):
    return {'pl_suits': set(rng.sample(range(4), rng.randint(0, 3))),
            'dummy_len': [sum(1 for x in board_hands_dummy_rem if x // 13 == s) for s in range(4)],
            'opp_suits': set(rng.sample(range(4), rng.randint(0, 3)))}


def fl(v):
    return [float(x) for x in v]


def part_decl_infer(positions, rng, args):
    py_av = DI.available()
    chk('available', lambda: DI.available(), lambda: rs.di_available(), nontrivial=lambda v: True)
    assert py_av == rs.di_available(), 'availability differs'
    info = rs.di_model_info()
    if py_av:
        m = DI.model()
        chk('model_weights', lambda: ({k: len(v) for k, v in m.w.items()}, m.alpha, {k: list(v) for k, v in m.extra.items()}),
            lambda: (info[1], info[2], {'lead_miss': info[3]} if info[3] is not None else {}), nontrivial=lambda v: True)
    print(f'decl_infer model: {"available (" + rs.di_model_file() + ")" if py_av else "missing"}')
    for _ in range(3000):
        xs = [math.exp(rng.gauss(0, 3)) * rng.choice([1, -1, 1e-8, 1e8]) for _ in range(rng.randint(0, 30))]
        chk('neumaier_sum(sum)', lambda: float(sum(xs)), lambda: rs.di_neumaier_sum(xs), nontrivial=lambda v: True)
    for n_ in range(60):
        chk('follow_ctx', lambda: DI.follow_ctx(n_ % 4, bool(n_ & 4), n_, bool(n_ & 8)),
            lambda: rs.di_follow_ctx(n_ % 4, bool(n_ & 4), n_, bool(n_ & 8)), nontrivial=lambda v: True)
    for _ in range(3000):
        a, b = rng.randrange(52), rng.randrange(52)
        tm = rng.choice([None, 0, 1, 2, 3])
        chk('_beats', lambda: DI._beats(a, b, tm), lambda: rs.di_beats(a, b, tm))
        cs = rng.sample(range(52), rng.randint(1, 4))
        chk('_win_idx', lambda: DI._win_idx(cs, tm), lambda: rs.di_win_idx(cs, tm), nontrivial=lambda v: v > 0)
        rd = sorted(rng.sample(range(13), rng.randint(0, 7)))
        gone = rng.sample(range(13), rng.randint(0, 5))
        i = rng.randrange(0, 8)
        chk('_seq_flags', lambda: DI._seq_flags(rd, i, set(gone)), lambda: rs.di_seq_flags(rd, i, gone),
            nontrivial=lambda v: v != ['false', 'false'])
        nt = rng.random() < .5
        pl = rng.random() < .5
        chk('lead_card_feats', lambda: fl(DI.lead_card_feats(rd, i, nt, pl)), lambda: rs.di_lead_card_feats(rd, i, nt, pl))
    for n_ in (1,):
        for nt in (True, False):
            for pl in (True, False):
                chk('lead_card_feats_n1', lambda: fl(DI.lead_card_feats([5], 0, nt, pl)), lambda: rs.di_lead_card_feats([5], 0, nt, pl))
    for board, info in positions:
        w = board_to_wire(board)
        decl = board.contract.declarer
        trump = trump_of(board)
        tr = iv(trump)
        nt = trump is None
        orig = info['original_hands']
        for L in Seat:
            ctx = DI.lead_context(board, int(L))
            chk('lead_context', lambda: DI.lead_context(board, int(L)), lambda: rs.di_lead_context(w, int(L)), nontrivial=lambda v: True)
            hc = codes(orig[L].cards)
            for s in range(4):
                rk_ = DI._suit_ranks(hc, s)
                if rk_:
                    chk('lead_suit_feats', lambda: fl(DI.lead_suit_feats(rk_, ctx, s)), lambda: rs.di_lead_suit_feats(rk_, ctx, s))
                    for i in range(len(rk_)):
                        chk('lead_card_feats', lambda: fl(DI.lead_card_feats(rk_, i, nt, s in ctx['p_suits'])),
                            lambda: rs.di_lead_card_feats(rk_, i, nt, s in ctx['p_suits']))
        tk = PB.tricks_so_far(board)
        tkw = [(int(l), list(cs)) for l, cs in tk]
        decl_i = int(decl)
        hidden = [(decl_i + 1) % 4, (decl_i + 3) % 4]
        dummy_orig = codes(orig[decl.partner()].cards)
        opp = set(rng.sample(range(4), rng.randint(0, 3)))
        ev = DI.play_events(tkw, hidden, tr, set(dummy_orig), opp)
        chk('play_events', lambda: [(e[0], e[1], e[2], e[3], e[4] if e[1] == 'f' else
                                     {'pl_suits': e[4]['pl_suits'], 'dummy_len': e[4]['dummy_len'], 'opp_suits': e[4]['opp_suits']},
                                     e[5], sorted(e[6])) for e in ev],
            lambda: rs.di_play_events(tkw, hidden, tr, dummy_orig, sorted(opp)),
            nontrivial=lambda v: len(v) > 0)
        for s_ in range(4):
            chk('plays_of', lambda: DI.plays_of(tkw, s_), lambda: rs.di_plays_of(tkw, s_), nontrivial=lambda v: len(v) > 1)
        for who, kind, c, trick_, inf, k, gone in ev:
            rem = {x.code52() for x in board.hands[Seat(who)].cards}
            plays_w = DI.plays_of(tkw, who)
            hand = sorted(rem | set(plays_w[k:]))
            if kind == 'f':
                hold = [x for x in hand if x // 13 == c // 13]
                pos, first = inf
                ctx_ = DI.follow_ctx(pos, first, len(hold), tr is not None and c // 13 == tr)
                chk('follow_feats', lambda: [(cc, fl(r)) for cc, r in DI.follow_feats(hold, trick_, tr, ctx_, gone)],
                    lambda: rs.di_follow_feats(hold, trick_, tr, ctx_, sorted(gone)), nontrivial=lambda v: len(v) > 0)
            else:
                chk('discard_feats', lambda: [(cc, fl(r)) for cc, r in DI.discard_feats(hand, trick_, tr, nt, inf)],
                    lambda: rs.di_discard_feats(hand, trick_, tr, nt, inf), nontrivial=lambda v: len(v) > 0)
        if not py_av:
            continue
        lead_c = board.tricks[0].cards[0].code52() if board.tricks and board.tricks[0].cards else None
        L = decl.next()
        ctxL = DI.lead_context(board, int(L))
        lh = set(codes(orig[L].cards))
        if lead_c is not None:
            chk('lead_logp', lambda: DI.model().lead_logp(lh, lead_c, ctxL), lambda: rs.di_lead_logp(sorted(lh), lead_c, ctxL),
                nontrivial=lambda v: v != ('f', (0.0).hex()))
        void = [x for x in range(52) if x // 13 not in {c // 13 for c in lh}]
        if void:
            vc = rng.choice(void)
            chk('lead_logp_void_suit', lambda: DI.model().lead_logp(lh, vc, ctxL), lambda: rs.di_lead_logp(sorted(lh), vc, ctxL),
                nontrivial=lambda v: v == ('f', (-30.0).hex()))
        rnd = rng.sample(sorted(lh), 1)[0]
        chk('lead_logp_random', lambda: DI.model().lead_logp(lh, rnd, ctxL), lambda: rs.di_lead_logp(sorted(lh), rnd, ctxL),
            nontrivial=lambda v: v != ('f', (0.0).hex()))
        for who, kind, c, trick_, inf, k, gone in ev:
            rem = {x.code52() for x in board.hands[Seat(who)].cards}
            plays_w = DI.plays_of(tkw, who)
            hand = sorted(rem | set(plays_w[k:]))
            if kind == 'f':
                hold = [x for x in hand if x // 13 == c // 13]
                pos, first = inf
                ctx_ = DI.follow_ctx(pos, first, len(hold), tr is not None and c // 13 == tr)
                chk('follow_logp', lambda: DI.model().follow_logp(hold, c, trick_, tr, ctx_, gone),
                    lambda: rs.di_follow_logp(hold, c, trick_, tr, ctx_, sorted(gone)),
                    nontrivial=lambda v: v != ('f', (0.0).hex()))
            else:
                chk('discard_logp', lambda: DI.model().discard_logp(hand, c, trick_, tr, nt, inf),
                    lambda: rs.di_discard_logp(hand, c, trick_, tr, nt, inf), nontrivial=lambda v: v != ('f', (0.0).hex()))
        remaining = {s_: {x.code52() for x in board.hands[Seat(s_)].cards} for s_ in hidden}
        plays_h = {s_: DI.plays_of(tkw, s_) for s_ in hidden}
        layouts = [remaining]
        pool = sorted(remaining[hidden[0]] | remaining[hidden[1]])
        for _ in range(2):
            rng.shuffle(pool)
            n0 = len(remaining[hidden[0]])
            layouts.append({hidden[0]: set(pool[:n0]), hidden[1]: set(pool[n0:])})
        for lay in layouts:
            for tm, nt_ in ((tr, nt), (None, True)):
                chk('events_logp', lambda: DI.events_logp(DI.model(), DI.play_events(tkw, hidden, tm, set(dummy_orig), opp), lay,
                                                         plays_h, tm, nt_),
                    lambda: rs.di_events_logp(tkw, hidden, tm, dummy_orig, sorted(opp), {k_: sorted(v) for k_, v in lay.items()},
                                              plays_h, nt_), nontrivial=lambda v: v != ('f', (0.0).hex()))
    if not py_av:
        chk('lead_logp_nomodel', lambda: DI.model().lead_logp(set(), 0, {}), lambda: rs.di_lead_logp([], 0, {}), nontrivial=lambda v: True)

def run_parts(parts, args):
    paths = corpus_files(args.corpus_dir, args.seeds)
    if not paths:
        print('no corpus files in', args.corpus_dir)
        return False
    rng = random.Random(12345)
    for part in parts:
        fn = globals()['part_' + part]
        lim = {'native_lead': args.lead_positions, 'signals': args.sig_positions, 'signal_read': args.sig_positions,
               'def_follow': args.def_positions, 'decl_infer': args.di_positions, 'play_belief': args.pb_positions}[part]
        per_file = max(1, lim // len(paths))
        mp = 14 if part in ('signal_read', 'signals') else 0

        def stream():
            yield from gen_positions(paths, per_file, 3, min_played=0 if part != 'signal_read' else mp)
            yield from gen_positions(paths, max(1, per_file // 2), 5, min_played=mp, rand_contract=True)
        print(f'--- {part}')
        fn(stream(), rng, args)
    return True


CHILD_ENVS = [
    ('signals flags SAFE=0', {'BIQ_SIGNAL_SAFE': '0'}, 'signals,signal_read'),
    ('signals flags SELECTIVE=0', {'BIQ_SIGNAL_SELECTIVE': '0'}, 'signals,signal_read'),
    ('signals flags COMMON_VIEW=0', {'BIQ_SIGNAL_COMMON_VIEW': '0'}, 'signals,signal_read'),
    ('signals flags SELECTIVE=0,COMMON_VIEW=0', {'BIQ_SIGNAL_SELECTIVE': '0', 'BIQ_SIGNAL_COMMON_VIEW': '0'}, 'signals,signal_read'),
    ('signals flags SAFE=0,SELECTIVE=0', {'BIQ_SIGNAL_SAFE': '0', 'BIQ_SIGNAL_SELECTIVE': '0'}, 'signals,signal_read'),
    ('signals flags SAFE=0,COMMON_VIEW=0', {'BIQ_SIGNAL_SAFE': '0', 'BIQ_SIGNAL_COMMON_VIEW': '0'}, 'signals,signal_read'),
    ('signals flags all 0', {'BIQ_SIGNAL_SAFE': '0', 'BIQ_SIGNAL_SELECTIVE': '0', 'BIQ_SIGNAL_COMMON_VIEW': '0'}, 'signals,signal_read'),
    ('signals env UDCA=1 SIGNALLING=0', {'BIQ_SIGNAL_UDCA': '1', 'BIQ_SIGNALLING': '0'}, 'signals,signal_read'),
    ('def_follow switches flipped', {'BIQ_DEF_F_THIRD_TIE': '0', 'BIQ_DEF_F_FOURTH_TIE': '0', 'BIQ_DEF_F_KEEP_PSUIT': '1',
                                     'BIQ_DEF_F_PARITY_SUIT': '1', 'BIQ_DEF_F_DISC_MARGIN': '0.5'}, 'def_follow'),
    ('play_belief constants', {'BIQ_PLAY_HDISC_MISS': '0.25', 'BIQ_PLAY_THIRD_LOW_MISS': '0.7', 'BIQ_PLAY_FOURTH_WIN_MISS': '0.45'},
     'play_belief,decl_infer'),
]


COVER = {}


def cover_start(files):
    import threading
    for f in files:
        COVER[f] = set()

    def tracer(frame, event, arg):
        fn = frame.f_code.co_filename
        if fn in COVER:
            if event == 'line':
                COVER[fn].add(frame.f_lineno)
            return tracer
        return None
    sys.settrace(tracer)
    threading.settrace(tracer)


def exec_lines(path):
    out = set()
    src = open(path).read()

    def walk(code):
        for _, _, ln in code.co_lines():
            if ln:
                out.add(ln)
        for c in code.co_consts:
            if hasattr(c, 'co_lines'):
                walk(c)
    walk(compile(src, path, 'exec'))
    return out


def cover_report():
    sys.settrace(None)
    for f, got in COVER.items():
        allv = exec_lines(f)
        missing = sorted(allv - got)
        lines = open(f).read().split('\n')
        print(f'--- coverage {os.path.basename(f)}: {len(allv) - len(missing)}/{len(allv)} lines; never reached:')
        for ln in missing:
            print(f'    {ln}: {lines[ln - 1].strip()[:110]}')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--cover', action='store_true', help='line coverage of the Python modules (slow)')
    ap.add_argument('--per-file', type=int, default=0, help='scale: positions per module = this x 6 files x seeds (default per-part)')
    ap.add_argument('--seeds', default='3,4')
    ap.add_argument('--parts', default=','.join(PARTS))
    ap.add_argument('--no-children', action='store_true')
    ap.add_argument('--child', action='store_true')
    ap.add_argument('--corpus-dir', default=None)
    ap.add_argument('--synth', type=int, default=6000)
    ap.add_argument('--lead-positions', type=int, default=2400)
    ap.add_argument('--sig-positions', type=int, default=2400)
    ap.add_argument('--def-positions', type=int, default=2400)
    ap.add_argument('--di-positions', type=int, default=1200)
    ap.add_argument('--pb-positions', type=int, default=1800)
    args = ap.parse_args()
    args.seeds = [int(s) for s in args.seeds.split(',')]
    if args.per_file:
        n = args.per_file * 6 * len(args.seeds)
        args.lead_positions = args.sig_positions = args.def_positions = args.di_positions = args.pb_positions = n
    if args.corpus_dir is None:
        cand = [os.path.join(HERE, '..', 'corpus', 'bid')]
        marker = os.sep + '.agent-notes' + os.sep + 'worktrees' + os.sep
        if marker in HERE:
            cand.append(os.path.join(HERE.split(marker)[0], 'rust', 'corpus', 'bid'))
        args.corpus_dir = next((c for c in cand if os.path.isdir(c)), cand[0])
    parts = args.parts.split(',')
    if args.cover:
        backend = os.path.join(os.path.abspath(APP), 'backend')
        import importlib
        mods = [importlib.import_module('backend.' + m) for m in PARTS]
        cover_start([m.__file__ for m in mods])
    if args.child:
        args.synth = 0
        ok = run_parts(parts, args)
        ok = ST.report(allow_trivial=ALLOW) and ok
        return 0 if ok else 1
    ok = run_parts(parts, args)
    ok = ST.report(allow_trivial=ALLOW) and ok
    if args.cover:
        cover_report()
    if args.no_children:
        return 0 if ok else 1
    scratch = tempfile.mkdtemp(prefix='diffplay_a_', dir=os.environ.get('BIQ_SCRATCH'))
    import numpy as np
    rngn = np.random.default_rng(7)
    ws = {'lead_suit': rngn.normal(0, 1.2, DI.N_LS), 'lead_card': rngn.normal(0, 1.2, DI.N_LC), 'follow': rngn.normal(0, 1.2, DI.N_FOL),
          'discard': rngn.normal(0, 1.2, DI.N_DIS), 'alpha_follow': np.float64(0.7), 'alpha_lead': np.float64(0.4),
          'lead_miss': np.array([0.3, 0.6])}
    p1 = os.path.join(scratch, 'stored.npz')
    p2 = os.path.join(scratch, 'deflated.npz')
    np.savez(p1, **ws)
    np.savez_compressed(p2, **ws)
    p3 = os.path.join(scratch, 'badalpha.npz')
    p4 = os.path.join(scratch, 'garbage.npz')
    with open(p4, 'wb') as fh:
        fh.write(os.urandom(500))
    p5 = os.path.join(scratch, 'truncated.npz')
    with open(p1, 'rb') as fh, open(p5, 'wb') as out:
        out.write(fh.read()[:700])
    np.savez(p3, **dict(ws, alpha_bad=np.array([0.4])))
    rels = os.path.join('learned_infer', 's15', 'decl_infer.npz')
    reals = [os.path.join(os.path.expanduser('~'), 'bridge_data', rels), os.path.join(APP, '..', 'bridge_data', rels)]
    marker = os.sep + '.agent-notes' + os.sep + 'worktrees' + os.sep
    if marker in HERE:
        reals.append(os.path.join(HERE.split(marker)[0], '..', 'bridge_data', rels))
    real = next((os.path.abspath(r) for r in reals if os.path.exists(r)), None)
    envs = list(CHILD_ENVS)
    if real:
        envs.append(('decl_infer fitted file', {'BIQ_DECL_INFER_FILE': real}, 'decl_infer'))
    envs += [('decl_infer random stored npz', {'BIQ_DECL_INFER_FILE': p1}, 'decl_infer'),
             ('decl_infer random deflated npz', {'BIQ_DECL_INFER_FILE': p2}, 'decl_infer'),
             ('decl_infer weights with a 1-d alpha (unloadable)', {'BIQ_DECL_INFER_FILE': p3}, 'decl_infer'),
             ('decl_infer garbage file', {'BIQ_DECL_INFER_FILE': p4}, 'decl_infer'),
             ('decl_infer truncated npz', {'BIQ_DECL_INFER_FILE': p5}, 'decl_infer'),
             ('decl_infer file missing', {'BIQ_DECL_INFER_FILE': os.path.join(scratch, 'none.npz')}, 'decl_infer')]
    bad = 0
    for label, env, cparts in envs:
        print(f'\n===== child: {label}: {cparts}')
        sys.stdout.flush()
        e = dict(os.environ)
        e.update(env)
        e['HOME'] = e.get('HOME', os.path.expanduser('~'))
        cmd = [sys.executable, os.path.abspath(__file__), '--child', '--parts', cparts, '--seeds', ','.join(map(str, args.seeds)),
               '--corpus-dir', args.corpus_dir, '--sig-positions', str(min(args.sig_positions, 900)),
               '--def-positions', str(min(args.def_positions, 900)), '--di-positions', str(min(args.di_positions, 500)),
               '--pb-positions', str(min(args.pb_positions, 600))]
        r = subprocess.run(cmd, env=e)
        if r.returncode != 0:
            bad += 1
            print(f'CHILD FAILED ({label}) exit {r.returncode}')
    import shutil
    shutil.rmtree(scratch, ignore_errors=True)
    print(f'\nmain run {"OK" if ok else "FAILED"}; children failed: {bad}')
    return 0 if ok and not bad else 1

ALLOW = {'consistent', 'lead_logp_nomodel', 'analyse_core_empty'}


if __name__ == '__main__':
    code = main()
    sys.stdout.flush()
    os._exit(code)
