# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations
import random
from typing import List, Optional

from .models import Seat, Suit, Rank, Card, Hand, BoardState, Trick

_ALL = (Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST)


def _c52(c: Card) -> int:
    return c.suit.value * 13 + c.rank.value


def _winner(cards: List[Card], leader: Seat, trump: Optional[Suit]) -> Seat:
    wi, wc = 0, cards[0]
    lead = cards[0].suit
    for i, c in enumerate(cards[1:], 1):
        c_t = trump is not None and c.suit == trump
        w_t = trump is not None and wc.suit == trump
        if c_t and not w_t:
            wi, wc = i, c
        elif c_t and w_t and c.rank.value < wc.rank.value:
            wi, wc = i, c
        elif not c_t and not w_t and c.suit == lead \
                and c.rank.value < wc.rank.value:
            wi, wc = i, c
    return Seat((leader.value + wi) % 4)


import os as _os
_PLAY_AUCTION = _os.environ.get("BIQ_PLAY_AUCTION", "1") == "1"
_OVERSAMPLE = int(_os.environ.get("BIQ_PLAY_OVERSAMPLE", "8"))
_PLAY_MINLEN = _os.environ.get("BIQ_PLAY_MINLEN", "1") == "1"
_LEARNED_DEF =_os.environ.get("BIQ_LEARNED_DEF", "off").strip().lower()
_PLAYINF_TERMS = {t.strip() for t in _os.environ.get("BIQ_PLAYINF_TERMS", "len,hcp,hon").split(",")}
_LEARNED_DEF_ALPHA = float(_os.environ.get("BIQ_LEARNED_DEF_ALPHA", "1.0"))
_LEARNED_DEF_POOL = int(_os.environ.get("BIQ_LEARNED_DEF_POOL", "16"))
LEARNED_LAST: dict = {}

_DEF_PARTNER_W = float(_os.environ.get("BIQ_DEF_PARTNER_W", "3"))
_DEF_PARTNER_OPP = _os.environ.get("BIQ_DEF_PARTNER_OPP", "0") == "1"
_DEF_FIT_SOFT = float(_os.environ.get("BIQ_DEF_FIT_SOFT", "0"))
_DEF_MINLEN = _os.environ.get("BIQ_DEF_MINLEN", "hard")
_INSTR = None


def _defending(seat, declarer, known_seats) -> bool:
    return known_seats is not None and seat not in (declarer, declarer.partner())


def _min_lengths_eff(board: BoardState, seats, defending: bool) -> dict:
    mode = _DEF_MINLEN if defending else "hard"
    mins = _min_lengths(board, seats, smart=(mode == "smart"))
    if mode == "off":
        return {d: {} for d in mins}
    if mode == "loose":
        return {d: {su: n - 1 for su, n in m.items() if n - 1 > 0} for d, m in mins.items()}
    if mode == "five":
        return {d: {su: (4 if n == 5 else n) for su, n in m.items()} for d, m in mins.items()}
    return mins


def _soft_pick(costs, k, w):
    lo = min(costs)
    keys = []
    for i, c in enumerate(costs):
        wt = w ** (c - lo)
        u = random.random()
        keys.append((u ** (1.0 / wt) if wt > 0 else 0.0, -i))
    order = sorted(range(len(costs)), key=lambda i: keys[i], reverse=True)
    return order[:k]


def _min_lengths(board: BoardState, seats, smart: bool = False) -> dict:
    auction = list(getattr(board, "auction", []) or [])
    out = {d: {} for d in seats}
    if not auction:
        return out
    strong_club = False
    try:
        from . import bid_sim
        sysm = bid_sim.play_system()
        if bid_sim.sampler_table():
            from . import side_systems
            s_ = board.dealer
            for b in auction:
                if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None:
                    sysm = side_systems.for_seat(s_, sysm)
                    break
                s_ = s_.next()
        strong_club = getattr(sysm, "strong_open_call", "2C") == "1C"
        maj_min = getattr(sysm, "one_major_card_min", 5) if sysm else 5
    except Exception:
        maj_min = 5
    seat = board.dealer
    opener = None
    first_call = {}
    bid_by = {}
    last = {}
    for b in auction:
        if not (b.is_pass or b.is_double or b.is_redouble) and b.suit is not None:
            side_ns = seat.is_ns()
            if opener is None:
                opener = seat
                opening = b
            if b.suit == Suit.NOTRUMP:
                bid_by.setdefault(seat, []).append(b.suit)
                last[seat] = b
                seat = seat.next()
                continue
            need = 0
            opp_suits = {x for s_, xs in bid_by.items() for x in xs
                         if s_.is_ns() != side_ns}
            if b.suit in opp_suits:
                need = 0
            elif seat == opener and len(bid_by.get(seat, [])) == 0:
                if b.level == 1 and b.suit in (Suit.HEARTS, Suit.SPADES):
                    need = maj_min
                elif b.level == 2 and b.suit in (Suit.HEARTS, Suit.SPADES):
                    need = 6
                elif b.level == 2 and b.suit == Suit.CLUBS and strong_club:
                    need = 6
                elif b.level == 3:
                    need = 6
                elif b.level == 4 and b.suit in (Suit.HEARTS, Suit.SPADES):
                    need = 7
            elif opener is not None and opener.is_ns() != side_ns \
                    and not bid_by.get(seat):
                op_nt = opening.suit == Suit.NOTRUMP or (
                    opening.level == 2 and opening.suit == Suit.CLUBS
                    and not strong_club)
                if not op_nt and b.level <= 3:
                    need = 5
            elif opener is not None and opener.is_ns() == side_ns \
                    and seat != opener and not bid_by.get(seat) \
                    and opening.suit != Suit.NOTRUMP \
                    and not (opening.level == 1 and opening.suit == Suit.CLUBS
                             and strong_club) and b.level == 1:
                need = 4
            elif b.suit in bid_by.get(seat, []):
                need = 5
            if smart and need and (seat != opener or bid_by.get(seat)):
                pb = bid_by.get(seat.partner(), [])
                p_last = last.get(seat.partner())
                if b.suit in pb:
                    need = 0
                elif opening.suit == Suit.NOTRUMP and opener.is_ns() == side_ns:
                    need = 0
                elif p_last is not None and p_last.is_double and not bid_by.get(seat):
                    need = min(need, 4)
            if seat in out and need:
                out[seat][b.suit] = max(out[seat].get(b.suit, 0), need)
            bid_by.setdefault(seat, []).append(b.suit)
        if not b.is_pass:
            last[seat] = b
        seat = seat.next()
    return out


def _rank(s):
    return {Suit.CLUBS: 0, Suit.DIAMONDS: 1, Suit.HEARTS: 2, Suit.SPADES: 3,
            Suit.NOTRUMP: 4}[s]


def _sample_defenders(board: BoardState, seat: Seat, current_trick: List[Card],
                      declarer: Seat, k: int, known_seats=None):
    if _LEARNED_DEF in ("sample", "weight", "play") and k > 0:
        got = _learned_defenders(board, seat, current_trick, declarer, k, known_seats)
        if got is not None:
            return got
    auction = list(getattr(board, "auction", []) or [])
    rec = _INSTR
    defending = _defending(seat, declarer, known_seats)
    if not _PLAY_AUCTION or len(auction) < 4 or k <= 0:
        raw, hidden = _sample_defenders_raw(board, seat, current_trick, declarer, k,
                                            known_seats)
        if rec is not None:
            rec.update(raw=raw, kept=raw, ranking=False)
        return raw, hidden
    raw, hidden = _sample_defenders_raw(board, seat, current_trick, declarer,
                                        k * _OVERSAMPLE, known_seats)
    if rec is not None:
        rec.update(raw=raw, hidden=hidden)
    if len(raw) <= k:
        if rec is not None:
            rec.update(kept=raw, ranking=False)
        return raw, hidden
    try:
        from . import bid_sim
        played = {d: [] for d in hidden}
        for t in board.tricks:
            for i, c in enumerate(t.cards):
                p = Seat((t.leader.value + i) % 4)
                if p in played:
                    played[p].append(_c52(c))
        if current_trick:
            lead = Seat((seat.value - len(current_trick)) % 4)
            for i, c in enumerate(current_trick):
                p = Seat((lead.value + i) % 4)
                if p in played:
                    played[p].append(_c52(c))
        cache: dict = {}
        partner = seat.partner()
        pw = _DEF_PARTNER_W if defending else 3.0
        p_opp = defending and _DEF_PARTNER_OPP

        def cost(a):
            tot = 0.0
            for d in hidden:
                orig = list(a[d]) + played[d]
                if len(orig) != 13:
                    continue
                m = bid_sim.auction_mismatch(board.dealer, board.vulnerability,
                                             auction, d, orig,
                                             system=bid_sim.play_system(),
                                             cache=cache,
                                             opponent=(d != partner or p_opp))
                tot += (pw if d == partner else 1.0) * m
            return tot
        costs = [cost(a) for a in raw]
        if defending and 0 < _DEF_FIT_SOFT < 1:
            idx = _soft_pick(costs, k, _DEF_FIT_SOFT)
        else:
            idx = sorted(range(len(raw)), key=lambda i: (costs[i], i))[:k]
        kept = [raw[i] for i in idx]
        if rec is not None:
            kc = [costs[i] for i in idx]
            rec.update(kept=kept, ranking=True, cut=max(kc), best=min(costs), cost=cost,
                       costs=costs)
        return kept, hidden
    except Exception as ex:
        if rec is not None:
            rec.update(kept=raw[:k], ranking=False, error=repr(ex)[:120])
        return raw[:k], hidden


def _played_by_seat(board: BoardState, seat: Seat, current_trick: List[Card]) -> dict:
    out = {s: [] for s in _ALL}
    for t in board.tricks:
        for i, c in enumerate(t.cards):
            out[Seat((t.leader.value + i) % 4)].append(_c52(c))
    if current_trick:
        lead = Seat((seat.value - len(current_trick)) % 4)
        for i, c in enumerate(current_trick):
            out[Seat((lead.value + i) % 4)].append(_c52(c))
    return out


def _learned_tables(board: BoardState, seat: Seat, played: dict):
    try:
        from . import learned_infer as li, lead_sim
        if not li.available():
            return None
        mine = [_c52(c) for c in board.hands[seat].cards] + played[seat]
        if len(mine) != 13 or len(getattr(board, "auction", []) or []) < 4:
            return None
        view = lead_sim._learned_view(board, seat,
                                      Hand(cards=[Card.from_code52(c) for c in mine]))
        return None if view is None else view[0]
    except Exception:
        return None


def _seat_lr(L, H, lens, hcp) -> float:
    return float(L[0, lens[0]] + L[1, lens[1]] + L[2, lens[2]] + L[3, lens[3]] + H[hcp])


_HCP52 = [4, 3, 2, 1] + [0] * 9


def _orig_stats(cards, played):
    lens = [0, 0, 0, 0]
    hcp = 0
    for c in list(cards) + list(played):
        lens[c // 13] += 1
        hcp += _HCP52[c % 13]
    return lens, hcp


def _learned_defenders(board: BoardState, seat: Seat, current_trick: List[Card],
                       declarer: Seat, k: int, known_seats=None):
    dummy = declarer.partner()
    if seat in (declarer, dummy):
        return None
    decl_side = set(known_seats) if known_seats is not None else {seat, dummy}
    hidden = [s for s in _ALL if s not in decl_side]
    if len(hidden) != 2 or seat in hidden:
        return None
    played = _played_by_seat(board, seat, current_trick)
    if _LEARNED_DEF == "play":
        return _play_defenders(board, seat, current_trick, declarer, k, hidden, decl_side, played)
    tabs = _learned_tables(board, seat, played)
    if tabs is None:
        return None
    rel = {d: (d.value - seat.value) % 4 for d in hidden}
    alpha = _LEARNED_DEF_ALPHA
    LEARNED_LAST.clear()
    LEARNED_LAST["mode"] = _LEARNED_DEF
    if _LEARNED_DEF == "weight":
        raw, hid = _sample_defenders_raw(board, seat, current_trick, declarer,
                                         k * max(1, _LEARNED_DEF_POOL), known_seats)
        if not raw:
            return None
        import math
        lw = []
        for a in raw:
            t = 0.0
            for d in hid:
                lens, hcp = _orig_stats(a[d], played[d])
                L, H = tabs[rel[d]]
                t += _seat_lr(L, H, lens, hcp)
            lw.append(alpha * t)
        top = max(lw)
        w = [math.exp(x - top) for x in lw]
        tw = sum(w)
        ess = tw * tw / sum(x * x for x in w)
        LEARNED_LAST.update(pool=len(raw), ess=ess)
        step = tw / k
        u = random.random() * step
        out, acc, i = [], w[0], 0
        for j in range(k):
            t = u + j * step
            while acc < t and i < len(w) - 1:
                i += 1
                acc += w[i]
            out.append({d: list(raw[i][d]) for d in hid})
        random.shuffle(out)
        return out, hid
    known = {_c52(c) for s in decl_side for c in board.hands.get(s, Hand()).cards}
    gone = {c for s in _ALL for c in played[s]}
    unseen = [x for x in range(52) if x not in known and x not in gone]
    counts = {d: 13 - len(played[d]) for d in hidden}
    if sum(counts.values()) != len(unseen):
        return None
    shown = {d: set() for d in hidden}
    tl = [(t.leader, list(t.cards)) for t in board.tricks]
    if current_trick:
        tl.append((Seat((seat.value - len(current_trick)) % 4), list(current_trick)))
    for leader, cards in tl:
        for i, c in enumerate(cards):
            p = Seat((leader.value + i) % 4)
            if p in shown and c.suit != cards[0].suit:
                shown[p].add(cards[0].suit.value)
    a, b = hidden
    hands = {a: [], b: []}
    free = []
    for x in unseen:
        s_ = x // 13
        if s_ in shown[a] and s_ in shown[b]:
            return None
        if s_ in shown[a]:
            hands[b].append(x)
        elif s_ in shown[b]:
            hands[a].append(x)
        else:
            free.append(x)
    random.shuffle(free)
    need_a = counts[a] - len(hands[a])
    if need_a < 0 or need_a > len(free):
        return None
    hands[a] += free[:need_a]
    hands[b] += free[need_a:]
    if len(hands[b]) != counts[b]:
        return None
    if not hands[a] or not hands[b]:
        return [{d: list(hands[d]) for d in hidden} for _ in range(k)], hidden
    st = {}
    for d in hidden:
        lens, hcp = _orig_stats(hands[d], played[d])
        L, H = tabs[rel[d]]
        st[d] = [lens, hcp, _seat_lr(L, H, lens, hcp)]
    La, Ha = tabs[rel[a]]
    Lb, Hb = tabs[rel[b]]
    import math
    burn = 300
    thin = 8
    total = burn + k * thin
    out = []
    acc_n = 0
    na, nb = len(hands[a]), len(hands[b])
    for step in range(1, total + 1):
        i, j = random.randrange(na), random.randrange(nb)
        x, y = hands[a][i], hands[b][j]
        sx, sy = x // 13, y // 13
        if sx != sy and (sx in shown[b] or sy in shown[a]):
            pass
        else:
            la, ha = list(st[a][0]), st[a][1]
            lb, hb = list(st[b][0]), st[b][1]
            la[sx] -= 1
            la[sy] += 1
            lb[sy] -= 1
            lb[sx] += 1
            dh = _HCP52[y % 13] - _HCP52[x % 13]
            ha += dh
            hb -= dh
            ra, rb = _seat_lr(La, Ha, la, ha), _seat_lr(Lb, Hb, lb, hb)
            dlt = alpha * (ra + rb - st[a][2] - st[b][2])
            if dlt >= 0 or random.random() < math.exp(dlt):
                hands[a][i], hands[b][j] = y, x
                st[a] = [la, ha, ra]
                st[b] = [lb, hb, rb]
                acc_n += 1
        if step > burn and (step - burn) % thin == 0:
            out.append({a: list(hands[a]), b: list(hands[b])})
    LEARNED_LAST.update(steps=total, accept=acc_n / total)
    random.shuffle(out)
    return out, hidden


def _play_start(board, seat, current_trick, hidden, decl_side, played):
    known = {_c52(c) for s in decl_side for c in board.hands.get(s, Hand()).cards}
    gone = {c for s in _ALL for c in played[s]}
    unseen = [x for x in range(52) if x not in known and x not in gone]
    counts = {d: 13 - len(played[d]) for d in hidden}
    if sum(counts.values()) != len(unseen):
        return None
    shown = {d: set() for d in hidden}
    tl = [(t.leader, list(t.cards)) for t in board.tricks]
    if current_trick:
        tl.append((Seat((seat.value - len(current_trick)) % 4), list(current_trick)))
    for leader, cards in tl:
        for i, c in enumerate(cards):
            p = Seat((leader.value + i) % 4)
            if p in shown and c.suit != cards[0].suit:
                shown[p].add(cards[0].suit.value)
    a, b = hidden
    fixed = {a: [], b: []}
    free = []
    for x in unseen:
        s_ = x // 13
        if s_ in shown[a] and s_ in shown[b]:
            return None
        if s_ in shown[a]:
            fixed[b].append(x)
        elif s_ in shown[b]:
            fixed[a].append(x)
        else:
            free.append(x)
    need_a = counts[a] - len(fixed[a])
    if need_a < 0 or need_a > len(free) or counts[b] - len(fixed[b]) != len(free) - need_a:
        return None
    f2 = list(free)
    random.shuffle(f2)
    hands = {a: fixed[a] + f2[:need_a], b: fixed[b] + f2[need_a:]}
    return hands, shown, fixed, free


def _play_defenders(board, seat, current_trick, declarer, k, hidden, decl_side, played):
    try:
        from . import play_infer as pi
        if not pi.available():
            return None
        tab = pi.tables(board, seat, current_trick)
    except Exception:
        return None
    if tab is None or declarer not in hidden:
        return None
    st = _play_start(board, seat, current_trick, hidden, decl_side, played)
    if st is None:
        return None
    hands, shown, fixed, free = st
    d = declarer
    p = hidden[0] if hidden[1] == d else hidden[1]
    if not hands[d] or not hands[p] or not free:
        return [{x: list(hands[x]) for x in hidden} for _ in range(k)], hidden
    import math
    uni = pi.uniform_tables(fixed[d], free, len(hands[d]) - len(fixed[d]), played[d])
    T = _PLAYINF_TERMS
    Lr, Hr, hw = pi.ratio_terms(tab, uni, free, w_len=1.0 if "len" in T else 0.0,
                                w_hcp=1.0 if "hcp" in T else 0.0, w_hon=1.0 if "hon" in T else 0.0)
    alpha = _LEARNED_DEF_ALPHA
    lens, hcp = _orig_stats(hands[d], played[d])

    def score(lens_, hcp_, hon_):
        return float(Lr[0, lens_[0]] + Lr[1, lens_[1]] + Lr[2, lens_[2]] + Lr[3, lens_[3]]
                     + Hr[hcp_] + hon_)
    hon = sum(hw.get(c, 0.0) for c in hands[d])
    cur = score(lens, hcp, hon)
    LEARNED_LAST.clear()
    LEARNED_LAST["mode"] = "play"
    burn, thin = 300, 8
    total = burn + k * thin
    out = []
    acc_n = 0
    nd, np_ = len(hands[d]), len(hands[p])
    hd, hp = hands[d], hands[p]
    for step in range(1, total + 1):
        i, j = random.randrange(nd), random.randrange(np_)
        x, y = hd[i], hp[j]
        sx, sy = x // 13, y // 13
        if not (sx != sy and (sx in shown[p] or sy in shown[d])):
            l2 = list(lens)
            l2[sx] -= 1
            l2[sy] += 1
            h2 = hcp - _HCP52[x % 13] + _HCP52[y % 13]
            o2 = hon - hw.get(x, 0.0) + hw.get(y, 0.0)
            new = score(l2, h2, o2)
            dlt = alpha * (new - cur)
            if dlt >= 0 or random.random() < math.exp(dlt):
                hd[i], hp[j] = y, x
                lens, hcp, hon, cur = l2, h2, o2, new
                acc_n += 1
        if step > burn and (step - burn) % thin == 0:
            out.append({d: list(hd), p: list(hp)})
    LEARNED_LAST.update(steps=total, accept=acc_n / total)
    random.shuffle(out)
    return out, hidden


def _sample_defenders_raw(board: BoardState, seat: Seat, current_trick: List[Card],
                          declarer: Seat, k: int, known_seats=None):
    dummy = declarer.partner()
    decl_side = set(known_seats) if known_seats is not None else {declarer, dummy}
    defenders = [s for s in _ALL if s not in decl_side]
    known = {_c52(c) for s in decl_side for c in board.hands.get(s, Hand()).cards}
    played = {_c52(c) for t in board.tricks for c in t.cards}
    played |= {_c52(c) for c in current_trick}
    unseen = [x for x in range(52) if x not in known and x not in played]

    cur_leader = Seat((seat.value - len(current_trick)) % 4) if current_trick \
        else seat

    def played_by(d):
        n = sum(1 for t in board.tricks
                for i in range(len(t.cards))
                if Seat((t.leader.value + i) % 4) == d)
        n += sum(1 for i in range(len(current_trick))
                 if Seat((cur_leader.value + i) % 4) == d)
        return n
    counts = {d: 13 - played_by(d) for d in defenders}

    shown = {d: set() for d in defenders}
    for t in board.tricks:
        if t.cards:
            led = t.cards[0].suit
            for i, c in enumerate(t.cards):
                p = Seat((t.leader.value + i) % 4)
                if p in defenders and c.suit != led:
                    shown[p].add(led)
    if current_trick:
        led = current_trick[0].suit
        for i, c in enumerate(current_trick):
            p = Seat((cur_leader.value + i) % 4)
            if p in defenders and c.suit != led:
                shown[p].add(led)

    reserve = {}
    if _PLAY_MINLEN:
        try:
            mins = _min_lengths_eff(board, defenders, _defending(seat, declarer, known_seats))
        except Exception:
            mins = {}
        played_suit = {d: {} for d in defenders}
        for t in board.tricks:
            for i, c in enumerate(t.cards):
                p = Seat((t.leader.value + i) % 4)
                if p in played_suit:
                    played_suit[p][c.suit] = played_suit[p].get(c.suit, 0) + 1
        for i, c in enumerate(current_trick):
            p = Seat((cur_leader.value + i) % 4)
            if p in played_suit:
                played_suit[p][c.suit] = played_suit[p].get(c.suit, 0) + 1
        avail = {}
        for x in unseen:
            avail[Suit(x // 13)] = avail.get(Suit(x // 13), 0) + 1
        for d in defenders:
            for su, n in mins.get(d, {}).items():
                r_ = n - played_suit[d].get(su, 0)
                if r_ > 0 and su not in shown[d]:
                    reserve[(d, su)] = r_
        need_suit = {}
        for (d, su), r_ in reserve.items():
            need_suit[su] = need_suit.get(su, 0) + r_
        need_seat = {}
        for (d, su), r_ in reserve.items():
            need_seat[d] = need_seat.get(d, 0) + r_
        if any(need_suit[su] > avail.get(su, 0) for su in need_suit) or \
                any(need_seat[d] > counts[d] for d in need_seat):
            reserve = {}

    out = []
    for _ in range(k):
        rem = dict(counts)
        assign = {d: [] for d in defenders}
        pool = list(unseen)
        random.shuffle(pool)
        for (d, su), r_ in reserve.items():
            got = [x for x in pool if x // 13 == su.value][:r_]
            for x in got:
                pool.remove(x)
                assign[d].append(x)
                rem[d] -= 1
        ok = True
        for c52 in pool:
            su = Suit(c52 // 13)
            elig = [d for d in defenders
                    if rem[d] > 0 and su not in shown[d]]
            if not elig:
                ok = False
                break
            ch = random.choices(elig, weights=[rem[d] for d in elig])[0]
            assign[ch].append(c52)
            rem[ch] -= 1
        if ok:
            out.append(assign)
    return out, defenders


def _rollout(board: BoardState, seat: Seat, current_trick: List[Card],
             declarer: Seat, trump: Optional[Suit], assign, defenders,
             candidate: Card) -> int:
    from . import nopeek
    decl_ns = declarer.is_ns()
    hands = {}
    for s in _ALL:
        if s in defenders:
            hands[s] = Hand(cards=[Card.from_code52(c) for c in assign[s]])
        else:
            hands[s] = Hand(cards=list(board.hands[s].cards))
    rb = BoardState(board_number=1, dealer=declarer,
                    vulnerability=board.vulnerability, hands=hands,
                    auction=list(board.auction), contract=board.contract,
                    tricks=[Trick(cards=list(t.cards), leader=t.leader,
                                  winner=t.winner) for t in board.tricks])
    dt = sum(1 for t in rb.tricks if t.winner and t.winner.is_ns() == decl_ns)

    leader = Seat((seat.value - len(current_trick)) % 4) if current_trick else seat
    trick = list(current_trick) + [candidate]
    rb.hands[seat].cards = [c for c in rb.hands[seat].cards
                            if not (c.suit == candidate.suit
                                    and c.rank == candidate.rank)]
    cur = seat.next()
    while True:
        rb.current_trick = Trick(cards=list(trick), leader=leader)
        while len(trick) < 4:
            card = nopeek.decide(rb, cur, list(trick), search=False)
            rb.hands[cur].cards = [c for c in rb.hands[cur].cards
                                   if not (c.suit == card.suit
                                           and c.rank == card.rank)]
            trick.append(card)
            cur = cur.next()
        w = _winner(trick, leader, trump)
        rb.tricks.append(Trick(cards=list(trick), leader=leader, winner=w))
        rb.current_trick = None
        dt += (w.is_ns() == decl_ns)
        if not any(rb.hands[s].cards for s in _ALL):
            break
        leader = w
        cur = w
        trick = []
    return dt


def best_lead(board: BoardState, seat: Seat, declarer: Seat,
              trump: Optional[Suit], candidates: List[Card],
              samples: int = 16) -> Optional[Card]:
    smp, defenders = _sample_defenders(board, seat, [], declarer, samples)
    if not smp:
        return None
    best_c, best_v = None, None
    for cand in candidates:
        total = 0
        for a in smp:
            total += _rollout(board, seat, [], declarer, trump, a, defenders,
                              cand)
        avg = total / len(smp)
        if best_v is None or avg > best_v:
            best_v, best_c = avg, cand
    return best_c
