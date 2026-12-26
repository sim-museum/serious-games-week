# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import builtins
import collections
import json
import os
import random as _random
import sys

_installed = False
_rs = None
_provider_set = False
SYSTEMS_DIR = None
DATA_DIR = None

ClaimInfo = collections.namedtuple(
    "ClaimInfo", ["claimer_side", "tricks_to_claim", "declarer_side_tricks", "defense_side_tricks"])

def _bid_wire(b):
    return (b.level, None if b.suit is None else int(b.suit), b.is_pass, b.is_double, b.is_redouble,
            bool(b.alert), b.explanation, b.rule_reason)


def _trick_wire(t):
    return (int(t.leader), [c.code52() for c in t.cards], None if t.winner is None else int(t.winner))


def board_to_wire(board):
    from .models import Seat
    c = board.contract
    return {
        "board_number": board.board_number,
        "dealer": int(board.dealer),
        "vul": None if board.vulnerability is None else board.vulnerability.value,
        "hands": [None if board.hands.get(s) is None else [x.code52() for x in board.hands[s].cards] for s in Seat],
        "auction": [_bid_wire(b) for b in board.auction],
        "contract": None if c is None else (c.level, int(c.suit), bool(c.doubled), bool(c.redoubled), int(c.declarer)),
        "tricks": [_trick_wire(t) for t in board.tricks],
        "current": None if board.current_trick is None else _trick_wire(board.current_trick),
        "declarer_tricks": board.declarer_tricks,
        "defense_tricks": board.defense_tricks,
    }


def _exc(e):
    msg = str(e)
    head, sep, rest = msg.partition(": ")
    cls = getattr(builtins, head, None) if sep or head.isidentifier() else None
    if isinstance(cls, type) and issubclass(cls, Exception) and cls is not RuntimeError:
        return cls(rest if sep else "")
    return RuntimeError(msg)


def _refresh_learned():
    global _provider_set
    from . import learned_infer as li
    p = li._PROVIDER
    if p is None:
        if _provider_set:
            _rs.rs_learned_set_provider_value(False, None)
            _provider_set = False
        return
    try:
        t = p()
        v = [str(x) for x in t] if (t and len(t) == 4) else None
    except Exception:
        v = None
    _rs.rs_learned_set_provider_value(True, v)
    _provider_set = True


def _card(code, hand=None):
    from .models import Card
    if hand is not None:
        for c in hand.cards:
            if c.code52() == code:
                return c
    return Card.from_code52(code)


def _bid(t):
    from .models import Bid, Suit
    return Bid(level=t[1], suit=None if t[2] is None else Suit(t[2]), is_pass=t[3], is_double=t[4],
               is_redouble=t[5], alert=t[6], explanation=t[7], rule_reason=t[8])


def _response(t, board=None, seat=None):
    from .engine import EngineResponse, BidCandidate, CardCandidate
    act, cands, quality, who, infer, reason, tag = t
    hand = None if board is None or seat is None else board.hands.get(seat)
    if act is None:
        action = None
    elif act[0] == "bid":
        action = _bid(act)
    else:
        action = _card(act[1], hand)
    if cands is None:
        cl = None
    elif cands[0] == "bids":
        cl = [BidCandidate(bid=_bid(b), score=s, explanation=e) for b, s, e in cands[1]]
    else:
        cl = [CardCandidate(card=_card(c, hand), score=s, expected_tricks=x) for c, s, x in cands[1]]
    return EngineResponse(action=action, candidates=cl, quality=quality, who=who, auction_inferences=infer,
                          reason=reason, reason_tag=tag)


def _rs_engine(self):
    return self._rs_engine


def _sync(self):
    e = self._rs_engine
    e.set_relax(self.cardplay_relax_inference)
    e.set_verbose(self.verbose)
    _refresh_learned()
    _fwd_all()
    return e


def _mirror(self):
    initialized, dds_present, current_system, relax, verbose, config_path = self._rs_engine.state()
    self._initialized = initialized
    self.current_system = current_system
    self.dds = _RustDDS() if dds_present else None


class _RustDDS:

    def version(self):
        return "libdds (Rust backend)"

def _make_get_bid():
    from .models import Bid

    def get_bid(self, board, seat):
        from .engine import EngineResponse, BidCandidate
        try:
            hand = board.hands.get(seat)
            if hand is None or not hand.cards:
                return EngineResponse(action=Bid.make_pass(), who="NoHand")
            _refresh_learned()
            _fwd_all()
            t, who = _rs.rust_get_bid([c.code52() for c in hand.cards], int(seat), int(board.dealer),
                                      board.vulnerability.value, [_bid_wire(b) for b in board.auction],
                                      self.system.name, SYSTEMS_DIR, DATA_DIR)
            if who.startswith("NativeError"):
                return EngineResponse(action=Bid.make_pass(), who=who)
            chosen = _bid(t)
            return EngineResponse(
                action=chosen,
                candidates=[BidCandidate(bid=chosen, score=1.0, explanation=chosen.explanation)],
                quality=0.6, who=who, hcp_estimate=None, shape_estimate=None)
        except Exception as ex:
            return EngineResponse(action=Bid.make_pass(), who=f"NativeError: {ex}")
    return get_bid


def _decide(board, seat, current_trick_cards=None, search=True, explain=None):
    _refresh_learned()
    trick = [c.code52() for c in (current_trick_cards or [])]
    try:
        code, (tag, reason) = _rs.nk_decide(board_to_wire(board), int(seat), trick, bool(search), explain is not None)
    except RuntimeError as e:
        raise _exc(e) from None
    if explain is not None and (tag is not None or reason is not None):
        explain["tag"] = tag
        explain["reason"] = reason
    return None if code is None else _card(code, board.hands.get(seat))


def _install_engine(BridgeEngine):
    orig_init = BridgeEngine.__init__

    def __init__(self, config_path=None, verbose=False):
        orig_init(self, config_path, verbose)
        self._rs_engine = _rs.RsEngine(SYSTEMS_DIR, DATA_DIR, config_path, verbose)

    def initialize(self):
        with self._lock:
            e = _sync(self)
            ok = e.initialize()
            _mirror(self)
            return ok

    def set_bidding_system(self, system_name):
        with self._lock:
            try:
                ok = self._rs_engine.set_bidding_system(system_name)
            except RuntimeError as e:
                raise _exc(e) from None
            _mirror(self)
            try:
                from . import bid_sim
                bid_sim.set_play_system(system_name)
            except Exception:
                pass
            return ok

    def get_current_system(self):
        return self._rs_engine.get_current_system()

    def cleanup(self):
        with self._lock:
            self._rs_engine.cleanup()
            self.models = None
            self.sampler = None
            _mirror(self)

    def shutdown(self):
        self.cleanup()

    def is_ready(self):
        return self._rs_engine.is_ready()

    def get_opening_lead(self, board):
        with self._lock:
            e = _sync(self)
            try:
                r = e.get_opening_lead(board_to_wire(board))
            except RuntimeError as x:
                raise _exc(x) from None
            leader = board.contract.declarer.next() if board.contract else None
            return _response(r, board, leader)

    def get_card_play(self, board, seat, current_trick_cards=None, played_tricks=None):
        with self._lock:
            e = _sync(self)
            try:
                r = e.get_card_play(board_to_wire(board), int(seat), [c.code52() for c in (current_trick_cards or [])])
            except RuntimeError as x:
                raise _exc(x) from None
            return _response(r, board, seat)

    def get_mc_card_play(self, board, seat, current_trick_cards=None, num_samples=40):
        with self._lock:
            e = _sync(self)
            try:
                r = e.get_mc_card_play(board_to_wire(board), int(seat),
                                       [c.code52() for c in (current_trick_cards or [])], num_samples)
            except RuntimeError as x:
                raise _exc(x) from None
            _mirror(self)
            return _response(r, board, seat)

    def get_dd_card_play(self, board, seat, current_trick_cards=None):
        with self._lock:
            e = _sync(self)
            try:
                r = e.get_dd_card_play(board_to_wire(board), int(seat), [c.code52() for c in (current_trick_cards or [])])
            except RuntimeError as x:
                raise _exc(x) from None
            _mirror(self)
            return _response(r, board, seat)

    def analyze_double_dummy(self, board):
        with self._lock:
            e = _sync(self)
            try:
                out = e.analyze_double_dummy(board_to_wire(board))
            except RuntimeError as x:
                raise _exc(x) from None
            _mirror(self)
            return out

    def get_dd_tricks(self, board, suit, seat):
        with self._lock:
            e = _sync(self)
            try:
                v = e.get_dd_tricks(board_to_wire(board), int(suit), int(seat))
            except RuntimeError as x:
                raise _exc(x) from None
            _mirror(self)
            return v

    def can_claim_remaining(self, board):
        with self._lock:
            e = _sync(self)
            try:
                c = e.can_claim_remaining(board_to_wire(board))
            except RuntimeError as x:
                raise _exc(x) from None
            return None if c is None else ClaimInfo(*c)

    def calculate_score(self, contract, tricks, vulnerable):
        c = None if contract is None else (contract.level, int(contract.suit), bool(contract.doubled),
                                           bool(contract.redoubled), int(contract.declarer))
        return self._rs_engine.calculate_score(c, tricks, vulnerable)

    def random_deal(self, board_number=None):
        from .models import BoardState, Hand, Seat, Vulnerability
        try:
            n, dealer, vul, hands = self._rs_engine.random_deal(board_number)
        except RuntimeError as x:
            raise _exc(x) from None
        b = BoardState(board_number=n)
        b.dealer = Seat(dealer)
        b.vulnerability = Vulnerability(vul)
        for s, cards in zip((Seat.NORTH, Seat.EAST, Seat.SOUTH, Seat.WEST), hands):
            if cards is not None:
                b.hands[s] = Hand([_card(c) for c in cards])
        return b

    BridgeEngine.__init__ = __init__
    for f in (initialize, set_bidding_system, get_current_system, cleanup, shutdown, get_opening_lead,
              get_card_play, get_mc_card_play, get_dd_card_play, analyze_double_dummy, get_dd_tricks,
              can_claim_remaining, calculate_score, random_deal):
        setattr(BridgeEngine, f.__name__, f)
    BridgeEngine.is_ready = property(is_ready)

def _sim_setting(name, *args):
    return json.loads(_rs.sim_setting(name, json.dumps(list(args)), SYSTEMS_DIR))


def _side_name(s):
    if s is None or s == "":
        return None
    return s if isinstance(s, str) else getattr(s, "name", None)


def _forward_state():
    from . import bid_sim, lead_sim, signals, side_systems, learned_infer

    def after(mod, name, fwd):
        orig = getattr(mod, name)

        def wrapper(*a, **k):
            r = orig(*a, **k)
            fwd(*a, **k)
            return r
        wrapper.__name__ = name
        wrapper.__wrapped__ = orig
        setattr(mod, name, wrapper)

    after(side_systems, "set_sides",
          lambda ns=None, ew=None: _sim_setting("set_sides", _side_name(ns), _side_name(ew)))

    def _tsp(prefs):
        if prefs is None:
            return
        _sim_setting("set_table_system_from_prefs",
                     [None if (v := getattr(prefs, a, None)) is None else str(v)
                      for a in ("native_bidding_system", "ns_bidding_system", "ew_bidding_system")])
    after(bid_sim, "set_table_system_from_prefs", _tsp)
    after(bid_sim, "set_enabled", lambda on: _sim_setting("set_enabled", bool(on)))
    after(lead_sim, "set_enabled", lambda on: _rs.rs_lead_sim_set_enabled(bool(on)))
    after(signals, "set_enabled", lambda enabled: _rs.rs_signals_set_enabled(bool(enabled)))
    after(signals, "set_convention", lambda udca: _rs.rs_signals_set_convention(bool(udca)))
    after(learned_infer, "set_seat_types",
          lambda types: _rs.rs_learned_set_seat_types(list(types) if types else None))

    class _BidSimModule(type(bid_sim)):
        @property
        def ENABLED(self):
            return self.__dict__["ENABLED"]

        @ENABLED.setter
        def ENABLED(self, v):
            self.__dict__["ENABLED"] = bool(v)
            _sim_setting("set_enabled", bool(v))
    bid_sim.__class__ = _BidSimModule

    _sim_setting("set_enabled", bool(bid_sim.ENABLED))
    _rs.rs_lead_sim_set_enabled(bool(lead_sim.ENABLED))
    _rs.rs_signals_set_enabled(bool(signals.is_enabled()))
    _rs.rs_signals_set_convention(bool(signals.is_udca()))
    names = side_systems.names()
    _sim_setting("set_sides", names["NS"], names["EW"])


def _forward_random():
    _rs.rust_random_seed(int.from_bytes(os.urandom(16), "little"))
    _rs.eng_np_seed(int.from_bytes(os.urandom(4), "little"))
    orig = _random.seed

    def seed(a=None, version=2):
        orig(a, version)
        if a is None:
            n = int.from_bytes(os.urandom(16), "little")
        elif isinstance(a, int) and not isinstance(a, bool) and abs(a) < (1 << 128):
            n = abs(a)
        else:
            raise NotImplementedError(
                f"random.seed({type(a).__name__}) cannot be mirrored into the Rust backend's random stream")
        _rs.rust_random_seed(n)
    seed.__wrapped__ = orig
    _random.seed = seed


def _install_dds():
    import atexit
    from . import dds as _dds
    D = _dds.DDSolver

    def solve(self, strain_i, leader, current_trick_52, sample_pbns, solutions=3):
        return _rs.dds_solve(strain_i, leader, list(current_trick_52), list(sample_pbns), solutions)

    def solve_dd_table(self, pbn):
        return _rs.dds_solve_dd_table(pbn)

    def solve_dd_tables_par(self, pbns, vul_mode):
        return _rs.dds_solve_dd_tables_par(list(pbns), vul_mode)

    def solve_dd_tables(self, pbns, strains=("S", "H", "D", "C", "NT")):
        return _rs.dds_solve_dd_tables(list(pbns), list(strains))

    for f in (solve, solve_dd_table, solve_dd_tables_par, solve_dd_tables):
        setattr(D, f.__name__, f)
    atexit.register(lambda: _rs.dds_hold_for_exit(5.0))

_mf_installed = False
_MF_DEFAULT = False
_mf_last = {}
_mf_mods = {}


def _fwd(*groups):
    for g in groups:
        mod, names = _mf_mods[g]
        d = mod.__dict__
        vals = tuple(d[n] for n in names)
        if _mf_last.get(g) != vals:
            _rs.mf_set_switches(g, dict(zip(names, vals)))
            _mf_last[g] = vals


def _fwd_all():
    if _mf_installed:
        _fwd("nb", "bs", "ac", "rt")


def _cur_name():
    from . import auction_context as actx
    c = actx._CURRENT_SYSTEM
    return None if c is None else c.name


def _sys_name(system):
    if system is None:
        return None
    if isinstance(system, str):
        from .bidding_systems import get_system
        return get_system(system).name
    return system.name


def _mf_exc(text):
    return _exc(RuntimeError(text))


def _mf_install_native_bidder(nb):
    from .models import Bid, Seat, Suit, Vulnerability
    from .bidding_systems import BiddingSystem, get_system
    from . import auction_context as actx
    S4 = tuple(Suit(i) for i in range(4))
    orig_evaluate_hand, orig_parse_auction = nb.evaluate_hand, nb.parse_auction

    def evaluate_hand(hand):
        d = _rs.bb_evaluate_hand([c.code52() for c in hand.cards])
        sl, sh, ha, hk, hq, t5 = (d["suit_lengths"], d["suit_hcp"], d["has_ace"], d["has_king"], d["has_queen"], d["top5"])
        return nb.HandEval(
            hcp=d["hcp"], suit_lengths={s: sl[int(s)] for s in S4}, suit_hcp={s: sh[int(s)] for s in S4},
            distribution=tuple(d["distribution"]), longest_suit=Suit(d["longest_suit"]),
            second_suit=None if d["second_suit"] is None else Suit(d["second_suit"]),
            is_balanced=d["is_balanced"], is_semi_balanced=d["is_semi_balanced"], voids=d["voids"],
            singletons=d["singletons"], doubletons=d["doubletons"], losers=d["losers"], controls=d["controls"],
            quick_tricks=d["quick_tricks"], playing_tricks=d["playing_tricks"],
            five_card_majors=[Suit(x) for x in d["five_card_majors"]],
            six_card_suits=[Suit(x) for x in d["six_card_suits"]],
            has_ace={s: ha[int(s)] for s in S4}, has_king={s: hk[int(s)] for s in S4},
            has_queen={s: hq[int(s)] for s in S4}, top5={s: t5[int(s)] for s in S4})

    def parse_auction(seat, dealer, auction, vulnerability=Vulnerability.NONE):
        wires = [_bid_wire(b) for b in auction]
        d = _rs.bb_parse_auction(int(seat), int(dealer), wires, vulnerability.value)
        own = {}
        for w, b in zip(wires, auction):
            own.setdefault(w, b)

        def pick(bd):
            w = (bd["level"], bd["suit"], bd["is_pass"], bd["is_double"], bd["is_redouble"], bd["alert"],
                 bd["explanation"], bd["rule_reason"])
            b = own.get(w)
            return b if b is not None else _bid(("Bid",) + w)
        bids = [(Seat(s), auction[i] if i < len(auction) else pick(bd)) for i, (s, bd) in enumerate(d["bids"])]
        lnp = d["last_non_pass"]
        return nb.AuctionState(
            seat=Seat(d["seat"]), dealer=Seat(d["dealer"]), bids=bids,
            last_non_pass=None if lnp is None else (Seat(lnp[0]), pick(lnp[1])),
            consecutive_passes=d["consecutive_passes"],
            opener_seat=None if d["opener_seat"] is None else Seat(d["opener_seat"]),
            opening_bid=None if d["opening_bid"] is None else pick(d["opening_bid"]),
            partner_bids=[pick(x) for x in d["partner_bids"]], my_bids=[pick(x) for x in d["my_bids"]],
            rho_bids=[pick(x) for x in d["rho_bids"]], lho_bids=[pick(x) for x in d["lho_bids"]],
            suit_bid_by_partner=[Suit(x) for x in d["suit_bid_by_partner"]],
            suit_bid_by_me=[Suit(x) for x in d["suit_bid_by_me"]],
            suit_bid_by_opps=[Suit(x) for x in d["suit_bid_by_opps"]],
            opp_overcalled=d["opp_overcalled"], is_competitive=d["is_competitive"],
            last_suit_bid=None if d["last_suit_bid"] is None else Suit(d["last_suit_bid"]),
            last_level=d["last_level"], vulnerability=Vulnerability(d["vulnerability"]))

    def _is_legal_bid(b, state):
        return _rs.bb_is_legal_bid(None if b is None else _bid_wire(b), int(state.seat),
                                   [(int(s), _bid_wire(x)) for s, x in state.bids])

    def _eval_dict(ev):
        if ev.top5 is None:
            raise ValueError("HandEval.top5 is None")
        return {"hcp": ev.hcp, "suit_lengths": [ev.suit_lengths[s] for s in S4], "suit_hcp": [ev.suit_hcp[s] for s in S4],
                "distribution": list(ev.distribution), "longest_suit": int(ev.longest_suit),
                "second_suit": None if ev.second_suit is None else int(ev.second_suit),
                "is_balanced": ev.is_balanced, "is_semi_balanced": ev.is_semi_balanced, "voids": ev.voids,
                "singletons": ev.singletons, "doubletons": ev.doubletons, "losers": ev.losers,
                "controls": ev.controls, "quick_tricks": float(ev.quick_tricks),
                "playing_tricks": float(ev.playing_tricks),
                "five_card_majors": [int(x) for x in ev.five_card_majors],
                "six_card_suits": [int(x) for x in ev.six_card_suits],
                "has_ace": [bool(ev.has_ace[s]) for s in S4], "has_king": [bool(ev.has_king[s]) for s in S4],
                "has_queen": [bool(ev.has_queen[s]) for s in S4], "top5": [ev.top5[s] for s in S4]}

    def _sysobj(system):
        return system if isinstance(system, BiddingSystem) else get_system(system)

    def decide_bid(state, eval_, system, hand=None):
        _fwd("nb", "bs", "ac", "rt")
        sy = _sysobj(system)
        if nb.NAT_NT_ANSWERS:
            actx.set_current_system(sy)
        try:
            t = _rs.mf_decide_bid(int(state.seat), int(state.dealer), [_bid_wire(b) for _, b in state.bids],
                                  state.vulnerability.value, _eval_dict(eval_), sy.name, SYSTEMS_DIR, DATA_DIR,
                                  None if hand is None else [c.code52() for c in hand.cards], _cur_name())
        except RuntimeError as e:
            raise _exc(e) from None
        return _bid(("Bid",) + tuple(t))

    def _mark_system_alerts(state, system):
        _fwd("nb", "bs", "ac")
        wires = [_bid_wire(b) for _, b in state.bids]
        try:
            r = _rs.mf_mark_system_alerts(int(state.seat), int(state.dealer), wires, state.vulnerability.value,
                                          _sysobj(system).name, SYSTEMS_DIR, DATA_DIR, _cur_name())
        except RuntimeError as e:
            raise _exc(e) from None
        if r is None:
            return state
        calls = [state.bids[i][1] if tuple(t) == wires[i] else _bid(("Bid",) + tuple(t)) for i, t in enumerate(r)]
        return nb.parse_auction(state.seat, state.dealer, calls, vulnerability=state.vulnerability)

    for f in (evaluate_hand, parse_auction, _is_legal_bid, decide_bid, _mark_system_alerts):
        f.__wrapped__ = getattr(nb, f.__name__)
        setattr(nb, f.__name__, f)
    return orig_evaluate_hand, orig_parse_auction


def _mf_install_bid_sim(bsim):
    from .models import Seat

    def state_args(state):
        return (int(state.seat), int(state.dealer), state.vulnerability.value, [_bid_wire(b) for _, b in state.bids])

    def call(name, args, state=None, hand=None, system=None, groups=("bs",)):
        _fwd(*groups)
        if state is None:
            seat, dealer, vul, au = 0, 0, "None", []
        else:
            seat, dealer, vul, au = state_args(state)
        codes = [] if hand is None else [c.code52() for c in hand.cards]
        st, val = _rs.sim_call2(name, codes, seat, dealer, vul, au, _sys_name(system), _cur_name(), SYSTEMS_DIR,
                                DATA_DIR, json.dumps(args))
        if st == "exc":
            raise _mf_exc(val)
        return json.loads(val)

    ALL = ("nb", "bs", "ac", "rt")

    def _key(b):
        return call("key", [_bid_wire(b)])

    def duplicate_score(level, suit, tricks, vul, dbl):
        return call("duplicate_score", [level, int(suit), tricks, bool(vul), dbl])

    def _exp_score(level, suit, t, vul, dbl, noise=True, down=False):
        return call("exp_score", [level, int(suit), t, bool(vul), dbl, bool(noise), bool(down)])

    def robust_result(contract, tab, vulnerability, noise=True, competent_ns=None, risk="0", down=None):
        cj = None if contract is None else [contract[0], int(contract[1]), int(contract[2]), contract[3]]
        return call("robust_result", {"contract": cj, "tab": tab, "vul": vulnerability.value, "noise": bool(noise),
                                      "competent_ns": competent_ns, "risk": risk, "down": down})

    def _alert_blocks(state, k, s):
        return call("alert_blocks", {"k": k, "s": int(s)}, state, groups=ALL)

    def _penx_letters(v):
        return call("penx_letters", [(v or "")])

    def _penx_dt(state, hand):
        return call("penx_dt", {}, state, hand, groups=ALL)

    def _their_game_stands(state):
        return call("their_game_stands", {}, state, groups=ALL)

    def _freely_bid_game(state):
        return call("freely_bid_game", {}, state, groups=ALL)

    def candidates(state, hand, system, rule_bid):
        r = call("candidates", {"rule_bid": _bid_wire(rule_bid)}, state, hand, system, groups=ALL)
        return [_bid(tuple(x)) for x in r]

    def _penx_spot(state, system=None):
        return call("penx_spot", {}, state, None, system, groups=ALL)

    def _penx_cat(state, system=None):
        return call("penx_cat", {}, state, None, system, groups=ALL)

    def maybe_penx(state, hand, system, rule_bid, budget=None):
        r = call("maybe_penx", {"rule_bid": _bid_wire(rule_bid), "budget": budget}, state, hand, system, groups=ALL)
        return None if r is None else _bid(tuple(r))

    for f in (_key, duplicate_score, _exp_score, robust_result, _alert_blocks, _penx_letters, _penx_dt,
              _their_game_stands, _freely_bid_game, candidates, _penx_spot, _penx_cat, maybe_penx):
        f.__wrapped__ = getattr(bsim, f.__name__)
        setattr(bsim, f.__name__, f)


def _mf_install_dd_cards(ddc):
    from .models import Card, Rank, Seat, Suit
    SEATS = tuple(Seat)

    def hw(hands):
        return [None if hands.get(s) is None else [c.code52() for c in hands[s].cards] for s in SEATS]

    def tw(tricks):
        return [_trick_wire(t) for t in tricks]

    def tr(trump):
        return None if trump is None else int(trump)

    def position(original_hands, tricks, step):
        r = _rs.ddc_position(hw(original_hands), tw(tricks), step)
        if r is None:
            return None
        rem, leader, cur, to_play, won = r
        return ({s: set(rem[int(s)]) for s in SEATS}, Seat(leader), list(cur), Seat(to_play),
                {True: won[0], False: won[1]})

    def _pbn(remaining):
        return _rs.ddc_pbn([sorted(remaining[s]) for s in SEATS])

    def card_tricks(original_hands, tricks, step, trump):
        r = _rs.ddc_card_tricks(hw(original_hands), tw(tricks), step, tr(trump))
        if r is None:
            return None
        return Seat(r[0]), {(Suit(c // 13), Rank(c % 13)): n for c, n in r[1]}

    def declarer_dd(original_hands, tricks, step, trump, declarer):
        return _rs.ddc_declarer_dd(hw(original_hands), tw(tricks), step, tr(trump), int(declarer))

    def tricks_lost(original_hands, tricks, trump):
        return [{"trick": t, "seat": Seat(s), "card": Card.from_code52(c), "lost": n, "step": st,
                 "best": [Card.from_code52(x) for x in best]}
                for t, s, c, n, st, best in _rs.ddc_tricks_lost(hw(original_hands), tw(tricks), tr(trump))]

    def dd_line(original_hands, tricks, step, trump, card, extra_tricks=2):
        return [{"trick": t, "seat": Seat(s), "card": card if c == card.code52() else Card.from_code52(c),
                 "won_by": None if w is None else Seat(w)}
                for t, s, c, w in _rs.ddc_dd_line(hw(original_hands), tw(tricks), step, tr(trump), card.code52(),
                                                  extra_tricks)]

    def hands_text(original_hands, tricks, step):
        return _rs.ddc_hands_text(hw(original_hands), tw(tricks), step)

    def line_text(line):
        return _rs.ddc_line_text([(d["trick"], int(d["seat"]), d["card"].code52(),
                                   None if d["won_by"] is None else int(d["won_by"])) for d in line])

    def lost_keys(lost):
        return {(Seat(a), Suit(b), Rank(c)) for a, b, c in _rs.ddc_lost_keys(
            [(d["trick"], int(d["seat"]), d["card"].code52(), d["lost"], d["step"], [c.code52() for c in d["best"]])
             for d in lost])}

    for f in (position, _pbn, card_tricks, declarer_dd, tricks_lost, dd_line, hands_text, line_text, lost_keys):
        f.__wrapped__ = getattr(ddc, f.__name__)
        setattr(ddc, f.__name__, f)


def install_module_functions():
    global _mf_installed
    if _mf_installed:
        return
    from . import native_bidder as nb, bid_sim, dd_cards, bidding_systems, auction_context
    _mf_mods["nb"] = (nb, tuple(n for n in _rs.mf_switch_names("nb")))
    _mf_mods["bs"] = (bid_sim, tuple(_rs.mf_switch_names("bs")))
    from . import reason_text
    _mf_mods["rt"] = (reason_text, tuple(_rs.mf_switch_names("rt")))
    _mf_mods["ac"] = (auction_context, tuple(_rs.mf_switch_names("ac")))
    for g in _mf_mods:
        missing = [n for n in _mf_mods[g][1] if n not in _mf_mods[g][0].__dict__]
        if missing:
            raise RuntimeError(f"module switches without a Python attribute ({g}): {missing[:5]}")
    _mf_install_native_bidder(nb)
    _mf_install_bid_sim(bid_sim)
    _mf_install_dd_cards(dd_cards)

    def list_systems():
        return _rs.bs_list_systems()
    list_systems.__wrapped__ = bidding_systems.list_systems
    bidding_systems.list_systems = list_systems
    _mf_installed = True
    _fwd("nb", "bs", "ac", "rt")
    if os.environ.get("BIQ_RUST_TRACE") == "1":
        import atexit

        def report():
            c = _rs.mf_counts()
            print("BIQ_RUST_TRACE module-function calls entered on the Rust side:", file=sys.stderr)
            for k in sorted(c):
                print(f"  {c[k]:9d}  {k}", file=sys.stderr)
        atexit.register(report)


def install():
    global _installed, _rs, SYSTEMS_DIR, DATA_DIR
    if _installed:
        return
    from . import dds as _dds
    from . import biq_rs
    from . import native_bidder, nopeek, partner_model
    from .engine import BridgeEngine
    _rs = biq_rs
    SYSTEMS_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data", "systems")
    DATA_DIR = str(partner_model._DATA)
    _rs.d_setup(DATA_DIR, SYSTEMS_DIR)
    _install_dds()
    native_bidder.NativeBiddingEngine.get_bid = _make_get_bid()
    nopeek.decide = _decide
    _install_engine(BridgeEngine)
    _forward_state()
    _forward_random()
    _installed = True
    if os.environ.get("BIQ_RUST_TESTS") == "1" or _MF_DEFAULT:
        install_module_functions()
    if os.environ.get("BIQ_RUST_VERBOSE"):
        print("BIQ_RUST=1: bidding and play run through the Rust backend", file=sys.stderr)
