#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import argparse
import copy
import glob
import itertools
import os
import random
import struct
import sys

os.environ['BIQ_RS_FIXES'] = '0'

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from play_wire import board_to_wire, play_positions, CORPUS_DIR
from backend import biq_rs
from backend import cardplay_planner as CPL, declarer_plan as DP, cardplay_plan as CP
from backend import def_onlead as OL, dd_cards as DDC
from backend.models import Bid, BoardState, Card, Contract, Hand, Rank, Seat, Suit, Trick, Vulnerability

SEATS = list(Seat)
SUITS4 = [Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS]

STATS = {}
MISMATCH = []


def fbits(x):
    return struct.pack('<d', x) if isinstance(x, float) else x


def norm(x):
    if x is None:
        return None
    if isinstance(x, bool):
        return x
    if isinstance(x, Card):
        return x.code52()
    if isinstance(x, (Seat, Suit, Rank)):
        return int(x)
    if isinstance(x, float):
        return fbits(x)
    if isinstance(x, int):
        return x
    if isinstance(x, (bytes, bytearray)):
        return list(x)
    if isinstance(x, (list, tuple)):
        return [norm(i) for i in x]
    if isinstance(x, (set, frozenset)):
        return sorted((norm(i) for i in x), key=repr)
    if isinstance(x, dict):
        return {norm_key(k): norm(v) for k, v in x.items()}
    return x


def norm_key(k):
    k = norm(k)
    return tuple(k) if isinstance(k, list) else k


def chk(name, py, rs, ctx=None):
    st = STATS.setdefault(name, [0, 0])
    st[0] += 1
    a, b = norm(py), norm(rs)
    triv = a is None or a is False or a == [] or a == {} or a == 0 or a == ''
    if not triv:
        st[1] += 1
    if a != b:
        MISMATCH.append(name)
        if len(MISMATCH) <= 12:
            print(f'MISMATCH {name}: python {a!r} rust {b!r} ctx {ctx!r}')


def call_py(f, *a):
    try:
        return ('ok', f(*a))
    except Exception as e:
        return ('err', type(e).__name__)


def cs(cards):
    return [c.code52() for c in cards]


def rank_set(ranks):
    return sorted(int(r) for r in ranks)


def trump_of(board):
    s = board.contract.suit
    return None if s == Suit.NOTRUMP else s

DEAL_BOARD = 1


def random_board(rng, nt_bias=0.0):
    deck = list(range(52))
    rng.shuffle(deck)
    hands = {}
    for i, s in enumerate(SEATS):
        hands[s] = Hand(sorted((Card.from_code52(c) for c in deck[i * 13:(i + 1) * 13]), key=lambda c: (c.suit, c.rank)))
    board = BoardState(board_number=1, dealer=Seat(rng.randrange(4)), vulnerability=Vulnerability('None'), hands=hands)
    board.auction = []
    for _ in range(rng.randrange(2, 22)):
        r = rng.random()
        if r < 0.45:
            board.auction.append(Bid.make_pass())
        elif r < 0.5:
            board.auction.append(Bid.make_double())
        elif r < 0.52:
            board.auction.append(Bid.make_redouble())
        else:
            board.auction.append(Bid.from_str(f"{rng.randrange(1, 8)}{rng.choice(['S', 'H', 'D', 'C', 'NT'])}"))
    suit = Suit.NOTRUMP if rng.random() < nt_bias else Suit(rng.randrange(5))
    board.contract = Contract(level=rng.randrange(1, 8), suit=suit, doubled=rng.random() < .1, redoubled=False,
                              declarer=Seat(rng.randrange(4)))
    original = copy.deepcopy(board.hands)
    trump = None if suit == Suit.NOTRUMP else suit
    decl = board.contract.declarer
    n_play = rng.randrange(0, 52)
    seat = decl.next()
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
    return board, {"original_hands": original, "to_play": seat, "played": n_play}


def cur_cards(board):
    return list(board.current_trick.cards) if board.current_trick is not None else []

def test_planner(board, w, info, rng):
    decl = board.contract.declarer
    cur = cur_cards(board)
    cur52 = cs(cur)
    for seat in SEATS:
        hand = board.hands[seat].cards
        for cc, cc52 in ((cur, cur52), ([], [])):
            for suit in SUITS4:
                chk('cpl._ranks_in_hand', rank_set(CPL._ranks_in_hand(board.hands[seat], suit)),
                    biq_rs.cpl_ranks_in_hand(w, int(seat), int(suit)))
                chk('cpl._played_ranks_in_suit', rank_set(CPL._played_ranks_in_suit(board, cc, suit)),
                    biq_rs.cpl_played_ranks_in_suit(w, cc52, int(suit)))
                chk('cpl.own_side_ranks_in_suit', CPL.own_side_ranks_in_suit(board, seat, decl, suit),
                    biq_rs.cpl_own_side_ranks_in_suit(w, int(seat), int(decl), int(suit)))
            for c in hand:
                chk('cpl.is_boss_card', CPL.is_boss_card(c, board, seat, cc, decl),
                    biq_rs.cpl_is_boss_card(c.code52(), w, int(seat), cc52, int(decl)))
                chk('cpl.is_top_of_holding', CPL.is_top_of_holding(c, board, seat, decl),
                    biq_rs.cpl_is_top_of_holding(c.code52(), w, int(seat), int(decl)))
                chk('cpl.should_protect_from_discard', CPL.should_protect_from_discard(c, board, seat, cc, decl),
                    biq_rs.cpl_should_protect_from_discard(c.code52(), w, int(seat), cc52, int(decl)))
            if hand:
                r, s = rng.randrange(13), rng.randrange(4)
                chk('cpl._opponent_could_hold', CPL._opponent_could_hold(Rank(r), Suit(s), board, seat, cc, decl),
                    biq_rs.cpl_opponent_could_hold(r, s, w, int(seat), cc52, int(decl)))
                cand = list(hand) if rng.random() < .5 else rng.sample(hand, rng.randrange(1, len(hand) + 1))
                chk('cpl.filter_safe_discards', CPL.filter_safe_discards(cand, board, seat, cc, decl),
                    biq_rs.cpl_filter_safe_discards(cs(cand), w, int(seat), cc52, int(decl)))
        for tr, tr_rs in ((trump_of(board), None if board.contract.suit == Suit.NOTRUMP else int(board.contract.suit)),
                          (board.contract.suit, None if board.contract.suit == Suit.NOTRUMP else int(board.contract.suit)),
                          (None, None), (Suit(rng.randrange(4)), None)):
            if tr_rs is None and tr is not None and tr != Suit.NOTRUMP:
                tr_rs = int(tr)
            chk('dp.plan_lead', DP.plan_lead(board, seat, decl, tr),
                biq_rs.dp_plan_lead(w, int(seat), int(decl), tr_rs), (int(seat), tr))
        other = decl.partner() if seat == decl else decl
        if seat in (decl, decl.partner()):
            b2 = copy.deepcopy(board)
            del b2.hands[other]
            chk('dp.plan_lead[absent]', DP.plan_lead(b2, seat, decl, trump_of(board)),
                biq_rs.dp_plan_lead(board_to_wire(b2), int(seat), int(decl), None if trump_of(board) is None else int(trump_of(board))))

CFG_FIELDS = ['phase_1_trump_lead', 'phase_2_defender_follow', 'phase_3_opening_lead', 'phase_4d_defender_cover',
              'phase_5_cash_short', 'phase_7_8_plan_unblock', 'phase_9_length_dev', 'phase_11_return_partner',
              'phase_13_4th_best', 'phase_15_extended_cover', 'phase_23_entries', 'phase_25_k_loc_finesse']
CFG_DEFAULT = tuple(getattr(CP.PlannerConfig(), f) for f in CFG_FIELDS)


def set_cfg(t):
    CP.set_planner_config(CP.PlannerConfig(**dict(zip(CFG_FIELDS, t))))
    biq_rs.cp_set_planner_config(tuple(t))


LEADS = [('planned_lead_cash_short_side', biq_rs.cp_planned_lead_cash_short_side),
         ('planned_lead_finesse', biq_rs.cp_planned_lead_finesse),
         ('planned_lead_develop_length', biq_rs.cp_planned_lead_develop_length),
         ('planned_lead_toward_partner_trump', biq_rs.cp_planned_lead_toward_partner_trump),
         ('planned_lead_trump_disrupt', biq_rs.cp_planned_lead_trump_disrupt),
         ('planned_lead_partner_bid_suit', biq_rs.cp_planned_lead_partner_bid_suit),
         ('planned_lead_defender_continuation', biq_rs.cp_planned_lead_defender_continuation),
         ('planned_lead_toward_strength', biq_rs.cp_planned_lead_toward_strength),
         ('planned_lead_return_partner_suit', biq_rs.cp_planned_lead_return_partner_suit),
         ('planned_opening_lead', biq_rs.cp_planned_opening_lead)]


def test_plan(board, w, info, rng, cfg_i):
    decl = board.contract.declarer
    ctr = board.contract.suit
    cur = cur_cards(board)
    cur52 = cs(cur)
    trump = trump_of(board)
    trump_rs = None if trump is None else int(trump)

    cfgs = [CFG_DEFAULT]
    flip = list(CFG_DEFAULT)
    flip[cfg_i % 12] = not flip[cfg_i % 12]
    cfgs.append(tuple(flip))
    cfgs.append(tuple(rng.random() < .5 for _ in range(12)))
    for seat in SEATS:
        hand = board.hands[seat].cards
        for name, rsf in LEADS:
            chk('cp.' + name, getattr(CP, name)(board, seat), rsf(w, int(seat)), int(seat))
        for cc, cc52 in ((cur, cur52), ([], [])):
            chk('cp.planned_follow', CP.planned_follow(board, seat, cc), biq_rs.cp_planned_follow(w, int(seat), cc52))
            for cfg in cfgs:
                set_cfg(cfg)
                chk('cp.planned_card', CP.planned_card(board, seat, cc), biq_rs.cp_planned_card(w, int(seat), cc52), (cfg, int(seat)))
            set_cfg(CFG_DEFAULT)
        for cc, cc52, nm in ((cur, cur52, 'cur'), ([], [], 'empty'), (None, [], 'None')):
            chk('cp.planned_lead', CP.planned_lead(board, seat, cc), biq_rs.cp_planned_lead(w, int(seat), cc52), nm)
        chk('cp.get_planner_config', CFG_DEFAULT, biq_rs.cp_get_planner_config())
        for cc, cc52 in ((cur, cur52), ([], [])):
            chk('cp._played_trump_ranks', rank_set(CP._played_trump_ranks(board, ctr, cc)),
                biq_rs.cp_played_trump_ranks(w, int(ctr), cc52))
            chk('cp._opponent_trump_count', CP._opponent_trump_count(board, decl, ctr, cc),
                biq_rs.cp_opponent_trump_count(w, int(decl), int(ctr), cc52))
            chk('cp._highest_outstanding_opp_trump', CP._highest_outstanding_opp_trump(board, seat, decl, ctr, cc),
                biq_rs.cp_highest_outstanding_opp_trump(w, int(seat), int(decl), int(ctr), cc52))
            for suit in SUITS4:
                chk('cp._max_opp_rank_in_suit', CP._max_opp_rank_in_suit(suit, board, seat, cc, decl),
                    biq_rs.cp_max_opp_rank_in_suit(int(suit), w, int(seat), cc52, int(decl)))
        chk('cp._trump_cards_sorted_high', CP._trump_cards_sorted_high(board.hands[seat], ctr),
            biq_rs.cp_trump_cards_sorted_high(w, int(seat), int(ctr)))
        chk('cp._partner_bid_suit', CP._partner_bid_suit(board, seat), biq_rs.cp_partner_bid_suit(w, int(seat)))
        for suit in SUITS4:
            mine = [c for c in hand if c.suit == suit]
            if not mine:
                continue
            for lead in [Card(suit, Rank(r)) for r in (1, 2, 3, 0, 5)]:
                chk('cp._cover_honor_with_next', CP._cover_honor_with_next(mine, lead),
                    biq_rs.cp_cover_honor_with_next(cs(mine), lead.code52()))
            win = Card(suit, Rank(rng.randrange(0, 6)))
            chk('cp._unblock_card', CP._unblock_card(mine, win, board, seat, decl),
                biq_rs.cp_unblock_card(cs(mine), win.code52(), w, int(seat), int(decl)))
            chk('cp._plan_aware_unblock', CP._plan_aware_unblock(board, seat, decl, win, mine),
                biq_rs.cp_plan_aware_unblock(w, int(seat), int(decl), win.code52(), cs(mine)))
            cards3 = rng.sample(mine, min(len(mine), rng.randrange(1, 5)))
            chk('cp._three_card_sequence_top', CP._three_card_sequence_top(mine), biq_rs.cp_three_card_sequence_top(cs(mine)))
            chk('cp._three_card_sequence_top', CP._three_card_sequence_top(cards3), biq_rs.cp_three_card_sequence_top(cs(cards3)))
        if cur and hand:
            pc = rng.choice(cur)
            for cc, cc52 in ((cur, cur52), (cur[:1], cur52[:1])):
                for tr, tr_rs in ((trump, trump_rs), (None, None), (Suit(rng.randrange(4)), None)):
                    if tr is not None:
                        tr_rs = int(tr)
                    chk('cp._partner_safe', CP._partner_safe(pc, board, seat, decl, cc, tr),
                        biq_rs.cp_partner_safe(pc.code52(), w, int(seat), int(decl), cc52, tr_rs))
    for suit in SUITS4:
        chk('cp._opp_who_bid_suit', CP._opp_who_bid_suit(board, suit, decl), biq_rs.cp_opp_who_bid_suit(w, int(suit), int(decl)))
        chk('cp.infer_k_with_rho', CP.infer_k_with_rho(board, suit, decl), biq_rs.cp_infer_k_with_rho(w, int(suit), int(decl)))
    for d in SEATS:
        p = CP.build_declarer_plan(board, d)
        want = None if p is None else {
            'target_tricks': p.target_tricks, 'total_winners': p.total_winners, 'deficit': p.deficit,
            'per_suit': {int(s): (a.declarer_count, a.dummy_count, a.own_count, a.opp_count, a.top_winners,
                                  a.length_winners, a.expected_winners, a.entries_declarer, a.entries_dummy)
                         for s, a in p.per_suit.items()}}
        got = biq_rs.cp_build_declarer_plan(w, int(d))
        chk('cp.build_declarer_plan', want, got)
    for _ in range(3):
        comb = set(Rank(r) for r in rng.sample(range(13), rng.randrange(0, 14)))
        played = set(Rank(r) for r in rng.sample(range(13), rng.randrange(0, 14)))
        for pl in (None, played, set()):
            chk('cp._count_top_winners', CP._count_top_winners(comb, pl),
                biq_rs.cp_count_top_winners(rank_set(comb), None if pl is None else rank_set(pl)))
    for _ in range(4):
        n = rng.randrange(1, 5)
        tc = [Card.from_code52(c) for c in rng.sample(range(52), n)]
        for tr, tr_rs in ((None, None), (Suit(rng.randrange(4)), None)):
            if tr is not None:
                tr_rs = int(tr)
            chk('cp._winning_index', CP._winning_index(tc, tr), biq_rs.cp_winning_index(cs(tc), tr_rs))
            a, b = tc[0], tc[-1]
            chk('cp._card_beats', CP._card_beats(a, b, tc[0].suit, tr), biq_rs.cp_card_beats(a.code52(), b.code52(), int(tc[0].suit), tr_rs))
            ls = rng.randrange(4)
            chk('cp._card_beats', CP._card_beats(b, a, Suit(ls), tr), biq_rs.cp_card_beats(b.code52(), a.code52(), ls, tr_rs))
    chk('cp.get_planner_config', CFG_DEFAULT, biq_rs.cp_get_planner_config())

def view_args(v):
    return (v['me'], v['decl'], v['level'], v['trump'], list(v['mine']), list(v['dummy_cards']), [(l, list(c)) for l, c in v['tricks']])


def redacted(board, seat, decl):
    b2 = copy.deepcopy(board)
    keep = {seat, decl.partner()}
    for s in list(b2.hands):
        if s not in keep:
            del b2.hands[s]
    return b2


def test_onlead(board, w, info, rng):
    decl = board.contract.declarer
    trump = trump_of(board)
    trump_rs = None if trump is None else int(trump)
    for seat in SEATS:
        if seat in (decl, decl.partner()):
            continue
        for variant in range(2):
            b = board if variant == 0 else redacted(board, seat, decl)
            wb = w if variant == 0 else board_to_wire(b)
            v = OL.view_from_board(b, seat, decl, trump)
            r = biq_rs.ol_view_from_board(wb, int(seat), int(decl), trump_rs)
            chk('ol.view_from_board', v, r)
            if v is None:
                avg = [(c.code52(), 0.0) for c in b.hands[seat].cards]
                chk('ol.choose[no view]', OL.choose(b, seat, decl, trump, {c: a for c, a in avg}, avg[0][0] if avg else 0) if avg else None,
                    biq_rs.ol_choose(wb, int(seat), int(decl), trump_rs, avg, avg[0][0]) if avg else None)
                continue
            args = view_args(v)
            chk('ol.make_view', OL.make_view(*args), biq_rs.ol_make_view(*args))
            chk('ol.sure_winners', OL.sure_winners(v), biq_rs.ol_sure_winners(*args))
            sit = OL.situation(v)
            chk('ol.situation', sit, biq_rs.ol_situation(*args))
            allcards = list(v['mine']) + list(v['dummy_cards'])
            for c in allcards:
                chk('ol.is_master', OL.is_master(v, c), biq_rs.ol_is_master(*args, c))
            for c in v['mine']:
                chk('ol.card_kind', OL.card_kind(v, sit, c), biq_rs.ol_card_kind(*args, c))
            cards = [c.code52() for c in b.hands[seat].cards]
            if not cards:
                continue
            for state in (None, '0', '1'):
                for mode in range(3):
                    base = rng.choice([0.0, 5.5, 8.25])
                    if mode == 0:
                        vals = [base + rng.randrange(0, 5) * 0.05 for _ in cards]
                    elif mode == 1:
                        vals = [base + rng.randrange(0, 4) * 0.0625 for _ in cards]
                    else:
                        vals = [rng.random() * 3 for _ in cards]
                    avg = list(zip(cards, vals))
                    cur = rng.choice(cards)
                    if state is None:
                        os.environ.pop('BIQ_DEF_ONLEAD_NOCONT_DUMMY_NT', None)
                    else:
                        os.environ['BIQ_DEF_ONLEAD_NOCONT_DUMMY_NT'] = state
                    chk('ol._on', OL._on('NOCONT_DUMMY_NT'), biq_rs.ol_on('NOCONT_DUMMY_NT'), state)
                    py = OL.choose(b, seat, decl, trump, dict(avg), cur)
                    py_last = dict(OL.LAST)
                    rs = biq_rs.ol_choose(wb, int(seat), int(decl), trump_rs, avg, cur)
                    chk('ol.choose', py, rs, (state, avg, cur))
                    chk('ol.LAST', py_last, biq_rs.ol_last(), (state, avg, cur))
                    if py is not None:
                        chk('ol.choose[fired]', True, True)
    os.environ.pop('BIQ_DEF_ONLEAD_NOCONT_DUMMY_NT', None)


def test_onlead_misc(rng):
    for _ in range(300):
        s = rng.choice('NESW')
        k = rng.randrange(-3, 9)
        chk('ol.nxt', OL.nxt(s, k), biq_rs.ol_nxt(s, k))
        cards = [rng.choice('SHDC') + rng.choice('AKQJT98765432') for _ in range(4)]
        tr = rng.choice([None, 'S', 'H', 'D', 'C'])
        chk('ol._winner', OL._winner(s, cards, tr), biq_rs.ol_winner(s, cards, tr))
        suit = rng.choice('SHDC')
        chk('ol.suit_of', OL.suit_of(cards, suit), biq_rs.ol_suit_of(cards, suit))
        c52 = rng.randrange(52)
        chk('ol._low_first', OL._low_first(c52), biq_rs.ol_low_first(c52))
    chk('ol.RULES', [(r['name'], r['margin']) for r in OL.RULES], biq_rs.ol_rules())
    vals = [k / 32 for k in range(0, 200)] + [k / 64 for k in range(0, 200)] + [k / 16 + 0.00005 for k in range(50)] + \
           [rng.random() * 4 for _ in range(500)] + [rng.randrange(0, 4000) * 0.00005 for _ in range(500)]
    for x in vals:
        chk('ol.round4', round(x, 4), biq_rs.ol_round4(x), x)
    for _ in range(3000):
        deck = [su + r for su in 'SHDC' for r in 'AKQJT98765432']
        rng.shuffle(deck)
        me = rng.choice('NESW')
        decl = rng.choice([x for x in 'NESW' if x not in (me, OL.nxt(me, 2))])
        dummy = OL.nxt(decl, 2)
        ntr = rng.randrange(1, 6)
        tricks = []
        used = set()
        ld = rng.choice('NESW')
        trump = rng.choice([None, 'S', 'H', 'D', 'C'])
        for _t in range(ntr):
            cs4 = []
            for _ in range(4):
                c = deck.pop()
                cs4.append(c)
            for k in range(1, 4):
                if rng.random() < .6:
                    cand = [x for x in deck if x[0] == cs4[0][0]]
                    if cand:
                        deck.remove(cand[0])
                        deck.append(cs4[k])
                        cs4[k] = cand[0]
            used.update(cs4)
            tricks.append((ld, cs4))
            ld = OL._winner(ld, cs4, trump)
        mine = [c for c in deck[:rng.randrange(1, 14)]]
        dcards = [c for c in deck[20:20 + rng.randrange(0, 14)] if c not in mine]
        level = rng.randrange(1, 8)
        v = OL.make_view(me, decl, level, trump, mine, dcards, tricks)
        args = (me, decl, level, trump, mine, dcards, tricks)
        chk('ol.make_view', v, biq_rs.ol_make_view(*args))
        chk('ol.sure_winners', OL.sure_winners(v), biq_rs.ol_sure_winners(*args))
        sit = OL.situation(v)
        chk('ol.situation', sit, biq_rs.ol_situation(*args))
        for c in mine + dcards:
            chk('ol.is_master', OL.is_master(v, c), biq_rs.ol_is_master(*args, c))
        for c in mine:
            chk('ol.card_kind', OL.card_kind(v, sit, c), biq_rs.ol_card_kind(*args, c))

def hands_wire(hands):
    return [None if hands.get(s) is None else cs(hands[s].cards) for s in SEATS]


def tricks_wire(tricks):
    return [(int(t.leader), cs(t.cards), None if t.winner is None else int(t.winner)) for t in tricks]


def play_out(original, contract, rng):
    hands = copy.deepcopy(original)
    trump = None if contract.suit == Suit.NOTRUMP else contract.suit
    tricks = []
    seat = contract.declarer.next()
    for _ in range(13):
        t = Trick(leader=seat)
        for _ in range(4):
            h = hands[seat]
            follow = [c for c in h.cards if t.cards and c.suit == t.cards[0].suit]
            c = rng.choice(follow or h.cards)
            h.remove_card(c)
            t.add_card(c, trump)
            seat = seat.next()
        tricks.append(t)
        seat = t.winner
    return tricks


def test_dd_pure(original, tricks, rng):
    hw, tw = hands_wire(original), tricks_wire(tricks)
    for step in list(range(-2, 56)):
        pos = DDC.position(original, tricks, step)
        r = biq_rs.ddc_position(hw, tw, step)
        if pos is None:
            chk('ddc.position', None, r, step)
        else:
            rem, leader, cur, to_play, won = pos
            want = [[sorted(rem[s]) for s in SEATS], int(leader), list(cur), int(to_play), [won[True], won[False]]]
            got = None if r is None else [r[0], r[1], r[2], r[3], list(r[4])]
            chk('ddc.position', want, got, step)
            chk('ddc._pbn', DDC._pbn(rem), biq_rs.ddc_pbn([sorted(rem[s]) for s in SEATS]))
        chk('ddc.hands_text', DDC.hands_text(original, tricks, step), biq_rs.ddc_hands_text(hw, tw, step), step)


def test_dd_solver(original, tricks, trump, declarer, rng, steps):
    hw, tw = hands_wire(original), tricks_wire(tricks)
    trump_rs = None if trump is None else int(trump)
    for step in steps:
        for tr, tr_rs in ((trump, trump_rs), (Suit.NOTRUMP if trump is None and rng.random() < .5 else trump, trump_rs)):
            py = DDC.card_tricks(original, tricks, step, tr)
            rs = biq_rs.ddc_card_tricks(hw, tw, step, tr_rs)
            pyn = None if py is None else [int(py[0]), [(k[0] * 13 + k[1], v) for k, v in py[1].items()]]
            rsn = None if rs is None else [rs[0], list(rs[1])]
            chk('ddc.card_tricks', pyn, rsn, step)
        chk('ddc.declarer_dd', DDC.declarer_dd(original, tricks, step, trump, declarer),
            biq_rs.ddc_declarer_dd(hw, tw, step, trump_rs, int(declarer)))
        got = DDC.card_tricks(original, tricks, step, trump)
        if got:
            seat, tr = got
            cards_ = [Card(s, r) for (s, r) in tr]
            for c in rng.sample(cards_, min(2, len(cards_))):
                for extra in (2, 0, 5):
                    py = DDC.dd_line(original, tricks, step, trump, c, extra)
                    rs = biq_rs.ddc_dd_line(hw, tw, step, trump_rs, c.code52(), extra)
                    chk('ddc.dd_line', [(d['trick'], int(d['seat']), d['card'].code52(), None if d['won_by'] is None else int(d['won_by'])) for d in py],
                        [tuple(x) for x in rs], (step, c.code52(), extra))
                    chk('ddc.line_text', DDC.line_text(py), biq_rs.ddc_line_text([(d['trick'], int(d['seat']), d['card'].code52(), None if d['won_by'] is None else int(d['won_by'])) for d in py]))
        else:
            c = Card.from_code52(rng.randrange(52))
            py = DDC.dd_line(original, tricks, step, trump, c)
            rs = biq_rs.ddc_dd_line(hw, tw, step, trump_rs, c.code52())
            chk('ddc.dd_line', [(d['trick'], int(d['seat']), d['card'].code52(), None if d['won_by'] is None else int(d['won_by'])) for d in py],
                [tuple(x) for x in rs], step)


def test_dd_lost(original, tricks, trump):
    hw, tw = hands_wire(original), tricks_wire(tricks)
    trump_rs = None if trump is None else int(trump)
    py = DDC.tricks_lost(original, tricks, trump)
    rs = biq_rs.ddc_tricks_lost(hw, tw, trump_rs)
    pyn = [(d['trick'], int(d['seat']), d['card'].code52(), d['lost'], d['step'], cs(d['best'])) for d in py]
    chk('ddc.tricks_lost', pyn, [tuple(x) for x in rs])
    chk('ddc.lost_keys', {(int(a), int(b), int(c)) for a, b, c in DDC.lost_keys(py)},
        {tuple(x) for x in biq_rs.ddc_lost_keys(rs)})
    return len(py)


def test_dd_synthetic(rng):
    board, info = random_board(rng)
    original = info['original_hands']
    tricks = play_out(original, board.contract, rng)
    trump = trump_of(board)
    short = copy.deepcopy(original)
    short[Seat.NORTH].cards.pop()
    test_dd_pure(short, tricks, rng)
    t2 = copy.deepcopy(tricks)
    t2[3].winner = None
    test_dd_pure(original, t2, rng)
    dup = copy.deepcopy(original)
    dup[Seat.EAST].cards[1] = dup[Seat.EAST].cards[0]
    test_dd_pure(dup, tricks, rng)
    test_dd_pure(original, tricks[:5], rng)
    test_dd_solver(original, tricks[:5], trump, board.contract.declarer, rng, [18, 19, 20, 21])
    nh = copy.deepcopy(original)
    del nh[Seat.WEST]
    test_dd_pure(nh, tricks, rng)

def hand_board(pbn, contract, auction, tricks_played=(), dealer=Seat.NORTH):
    board = BoardState.from_pbn_deal(pbn, 1)
    board.dealer = dealer
    board.auction = [Bid.from_str(x) for x in auction]
    board.contract = contract
    return board


def handmade(rng):
    out = []
    pbn = 'N:A32.AQ5.K43.5432 KJ4.T9.QJ2.AKQJ8 Q76.K9876.A65.T6 T985.J432.T987.97'
    c = Contract(level=3, suit=Suit.NOTRUMP, doubled=False, redoubled=False, declarer=Seat.SOUTH)
    b = hand_board(pbn, c, ['1H', 'P', 'P', 'P'], dealer=Seat.WEST)
    b.hands[Seat.NORTH] = Hand.from_pbn('A32.AQ5.K43.5432')
    b.hands[Seat.SOUTH] = Hand.from_pbn('Q76.8762.A65.T76')
    b.hands[Seat.WEST] = Hand.from_pbn('T985.K943.T987.A9')
    b.hands[Seat.EAST] = Hand.from_pbn('KJ4.JT.QJ2.KQJ8')
    out.append(b)
    pbn2 = 'N:AK2.432.AK32.432 QJT9.AK.QJT.AKQ5 876.QJT98.987.J76 543.765.654.T98'
    c2 = Contract(level=4, suit=Suit.HEARTS, doubled=False, redoubled=False, declarer=Seat.SOUTH)
    b2 = hand_board(pbn2, c2, ['1H', 'P', '4H', 'P'], dealer=Seat.SOUTH)
    b2.hands[Seat.NORTH] = Hand.from_pbn('AK2.AK.AK32.432')
    b2.hands[Seat.SOUTH] = Hand.from_pbn('876.QJT98.987.J76')
    out.append(b2)
    return out

def corpus_paths(seeds):
    paths = []
    for n in seeds:
        paths += sorted(glob.glob(os.path.join(CORPUS_DIR, f'*_{n}.jsonl.zst')))
    return paths


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--per-file', type=int, default=300)
    ap.add_argument('--synthetic', type=int, default=3000)
    ap.add_argument('--dd', type=int, default=24, help='complete 13-trick records for dd_cards')
    ap.add_argument('--seeds', default='3,4')
    args = ap.parse_args()
    rng = random.Random(20261130)
    seeds = [int(x) for x in args.seeds.split(',')]
    n = 0
    cfg_i = 0
    firsts = {}

    def one(board, info):
        nonlocal n, cfg_i
        w = board_to_wire(board)
        test_planner(board, w, info, rng)
        test_plan(board, w, info, rng, cfg_i)
        test_onlead(board, w, info, rng)
        n += 1
        cfg_i += 1

    for board, info in play_positions(corpus_paths(seeds), per_file=args.per_file, seed=11):
        one(board, info)
        if firsts.get('dd', 0) < args.dd and info['played'] > 20:
            firsts['dd'] = firsts.get('dd', 0) + 1
            firsts.setdefault('recs', []).append((info['original_hands'], board.contract))
    corpus_n = n
    for i in range(args.synthetic):
        board, info = random_board(rng, nt_bias=0.4)
        one(board, info)
    for b in handmade(rng):
        w = board_to_wire(b)
        test_planner(b, w, {}, rng)
        test_plan(b, w, {}, rng, cfg_i)
    test_onlead_misc(rng)
    print(f'positions: corpus {corpus_n}, synthetic {n - corpus_n}', flush=True)

    lost_total = 0
    for original, contract in firsts.get('recs', []):
        tricks = play_out(original, contract, rng)
        trump = None if contract.suit == Suit.NOTRUMP else contract.suit
        test_dd_pure(original, tricks, rng)
        late = [rng.randrange(40, 52) for _ in range(3)] + [rng.randrange(0, 40) for _ in range(2)]
        test_dd_solver(original, tricks, trump, contract.declarer, rng, late)
        lost_total += test_dd_lost(original, tricks, trump)
    for _ in range(3):
        test_dd_synthetic(rng)
    print(f'dd records {len(firsts.get("recs", []))}, tricks lost found {lost_total}')

    print(f'{"function":44s} {"calls":>9s} {"non-trivial":>12s}')
    empty = []
    for k in sorted(STATS):
        c, nt = STATS[k]
        print(f'{k:44s} {c:9d} {nt:12d}')
        if nt == 0:
            empty.append(k)
    print(f'functions exercised {len(STATS)}; with no non-trivial result: {empty}')
    print(f'mismatches: {len(MISMATCH)}')
    return 1 if MISMATCH else 0


if __name__ == '__main__':
    sys.exit(main())
