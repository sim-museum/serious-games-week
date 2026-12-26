#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(REPO, "bridgeIQ"))

from backend import ai_analysis as ai
from backend import native_bidder as nb
from backend.bidding_systems import get_system
from backend.models import (Bid, BoardState, Card, Contract, Hand, Seat, Suit, Trick,
                            Vulnerability)
from backend import whatif_bid
from backend.pavlicek import deal_to_number, format_deal_base72
from ui.game_logger import build_bdl_snapshot

RANKS = "AKQJT98765432"
OUT = os.path.join(HERE, "..", "biq_core", "tests", "fixtures", "ai_expected.json")


def deal(seed):
    r = random.Random(seed)
    deck = [(s, k) for s in range(4) for k in range(13)]
    r.shuffle(deck)
    hands = []
    for i in range(4):
        part = deck[i * 13:(i + 1) * 13]
        suits = []
        for s in range(4):
            ranks = sorted(k for (su, k) in part if su == s)
            suits.append("".join(RANKS[k] for k in ranks) or "-")
        hands.append(".".join(suits))
    return hands


def make_auction(hands, dealer, vul, ns_sys, ew_sys):
    auction = []
    seat = dealer
    for _ in range(40):
        name = ns_sys if seat.is_ns() else ew_sys
        st = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction), vulnerability=vul)
        b = nb.decide_bid(st, nb.evaluate_hand(hands[seat]), system=get_system(name))
        auction.append(b)
        seat = seat.next()
        if whatif_bid.auction_over(auction):
            break
    return auction


def play_out(hands, contract, dealer_leader):
    trump = None if contract.suit == Suit.NOTRUMP else contract.suit
    remaining = {s: list(h.cards) for s, h in hands.items()}
    tricks = []
    leader = dealer_leader
    for _ in range(13):
        t = Trick(cards=[], leader=leader)
        seat = leader
        for _j in range(4):
            legal = ai.legal_cards(remaining[seat], t.cards)
            card = sorted(legal, key=lambda c: (-int(c.rank), int(c.suit)))[0]
            remaining[seat].remove(card)
            t.add_card(card, trump)
            seat = seat.next()
        tricks.append(t)
        leader = t.winner
    return tricks


def card_s(c):
    return c.to_str()


def bid_d(b):
    return {"s": b.to_str(), "exp": b.explanation or ""}


def main():
    boards = []
    specs = [(11, Seat.NORTH, Vulnerability.NONE, "SAYC", "SAYC"),
             (23, Seat.EAST, Vulnerability.NS, "Precision90M", "SAYC"),
             (37, Seat.SOUTH, Vulnerability.BOTH, "SAYC", "Precision90M"),
             (58, Seat.WEST, Vulnerability.EW, "Precision90M", "Precision90M")]
    for seed, dealer, vul, ns_sys, ew_sys in specs:
        pbns = deal(seed)
        hands = {Seat(i): Hand.from_pbn(p) for i, p in enumerate(pbns)}
        auction = make_auction(hands, dealer, vul, ns_sys, ew_sys)
        for i, b in enumerate(auction):
            if i % 3 == 1 and not b.explanation:
                b.explanation = "shows a hand of %d points [alert]" % (10 + i)
        contract = whatif_bid.contract_of(auction, dealer)
        rec = {"name": "seed%d" % seed, "dealer": int(dealer), "vul": vul.value if hasattr(vul, "value") else str(vul),
               "hands": pbns, "ns": ns_sys, "ew": ew_sys, "auction": [bid_d(b) for b in auction]}
        rec["vul_name"] = {Vulnerability.NONE: "None", Vulnerability.NS: "NS", Vulnerability.EW: "EW",
                           Vulnerability.BOTH: "Both"}[vul]
        board = BoardState(board_number=seed % 9 + 1, dealer=dealer, vulnerability=vul, hands=dict(hands),
                           auction=list(auction))
        deal_id = format_deal_base72(deal_to_number(hands))
        rec["deal_id"] = deal_id
        rec["board_number"] = board.board_number
        exp = {}
        exp["auction_facts"] = ai.auction_facts(hands, dealer, vul, list(auction), ns_sys, ew_sys)
        exp["public_meanings"] = ai.public_call_meanings(list(auction), dealer)
        exp["legal_calls"] = [[b.to_str() for b in whatif_bid.legal_calls(list(auction[:k]), dealer)]
                              for k in range(len(auction))]
        sc = []
        for k in range(min(3, len(auction))):
            seat = Seat((int(dealer) + k) % 4)
            b, why = ai.system_call(ns_sys if seat.is_ns() else ew_sys, seat, hands[seat], dealer, vul, auction[:k])
            sc.append([b.to_str() if b else None, why])
        exp["system_call"] = sc
        mid = BoardState(board_number=board.board_number, dealer=dealer, vulnerability=vul, hands=dict(hands),
                         auction=list(auction[:max(1, len(auction) // 2)]))
        exp["snap_bidding"] = build_bdl_snapshot(mid, original_hands=hands, viewer_seat=Seat.SOUTH, phase="bidding",
                                                 dummy_visible_to_viewer=False, deal_id=deal_id,
                                                 current_seat=Seat.SOUTH, include_footer=False)
        exp["snap_bidding_footer"] = build_bdl_snapshot(mid, original_hands=hands, viewer_seat=Seat.SOUTH,
                                                        phase="bidding", dummy_visible_to_viewer=False,
                                                        deal_id=deal_id)
        if contract is not None:
            board.contract = contract
            rec["contract"] = {"level": contract.level, "suit": int(contract.suit), "doubled": contract.doubled,
                               "redoubled": contract.redoubled, "declarer": int(contract.declarer)}
            opening_leader = contract.declarer.next()
            tricks = play_out(hands, contract, opening_leader)
            rec["tricks"] = [{"leader": int(t.leader), "cards": [card_s(c) for c in t.cards], "winner": int(t.winner)}
                             for t in tricks]
            board.tricks = list(tricks)
            exp["snap_finished"] = build_bdl_snapshot(
                board, original_hands=hands, viewer_seat=None, phase="finished", dummy_visible_to_viewer=True,
                contract=contract, result_summary="Result: 8 tricks (=), declarer-side score +110.", deal_id=deal_id) + "\n"
            part = BoardState(board_number=board.board_number, dealer=dealer, vulnerability=vul, hands=dict(hands),
                              auction=list(auction), contract=contract, tricks=list(tricks[:3]))
            ct = Trick(cards=list(tricks[3].cards[:2]), leader=tricks[3].leader)
            part.current_trick = ct
            nxt = Seat((int(ct.leader) + 2) % 4)
            exp["snap_play"] = build_bdl_snapshot(part, original_hands=hands, viewer_seat=Seat.SOUTH, phase="play",
                                                  dummy_visible_to_viewer=True, deal_id=deal_id, current_seat=nxt,
                                                  include_footer=True)
            rec["play_mid"] = {"tricks": 3, "current": [card_s(c) for c in ct.cards], "leader": int(ct.leader),
                               "next": int(nxt)}
            rec["opening_leader"] = int(opening_leader)
            hand = hands[nxt]
            played = {c.to_str() for t in tricks[:3] for c in t.cards} | {c.to_str() for c in ct.cards}
            rem = [c for c in hand.cards if c.to_str() not in played]
            exp["legal_cards"] = [c.to_str() for c in ai.legal_cards(rem, ct.cards)]
            rec["legal_cards_in"] = {"hand": [c.to_str() for c in rem], "trick": [c.to_str() for c in ct.cards]}
        rec["expected"] = exp
        boards.append(rec)

    out = {"boards": boards}
    pure = {}
    pure["system_prompt"] = ai.SYSTEM_PROMPT
    pure["no_model"] = ai.no_model_text("the model server at http://127.0.0.1:9/v1 is not reachable")
    legal_b = ["PASS", "X", "1C", "1D", "1H", "1S", "1NT", "2C"]
    legal_c = ["SA", "SK", "S5"]
    pure["hint_schema_bid"] = ai.hint_schema("bidding", legal_b)
    pure["hint_schema_play"] = ai.hint_schema("play", legal_c)
    pure["hint_question"] = {
        "bid": ai.hint_question("bidding", Seat.SOUTH, legal_b, "1S", "5+ spades and 12 HCP",
                                ["  call #1  N  1C  means: strong"]),
        "bid_nobiq": ai.hint_question("bidding", Seat.NORTH, legal_b, "", "", []),
        "play": ai.hint_question("play", Seat.EAST, legal_c, "SK", "second hand low", []),
        "play_nobiq": ai.hint_question("play", Seat.WEST, legal_c, "", "", []),
    }
    hc = []
    for ans, choice in [({"call": "1S", "agree_with_biq": True, "reason": "ok"}, "1S"),
                        ({"call": "1H", "agree_with_biq": True, "reason": "ok"}, "1S"),
                        ({"call": "1S", "agree_with_biq": False, "reason": "ok"}, "1S"),
                        ({"call": "1S", "agree_with_biq": False, "reason": "  "}, ""),
                        ({"card": "SA", "technique": "duck", "reason": "x"}, "SK")]:
        hc.append({"ans": ans, "choice": choice, "errs": ai.hint_check(ans, choice)})
    pure["hint_check"] = hc
    pure["render_hint"] = [
        {"ans": {"call": "1S", "agree_with_biq": True, "reason": " Good. "}, "phase": "bidding", "choice": "1S",
         "text": ai.render_hint({"call": "1S", "agree_with_biq": True, "reason": " Good. "}, "bidding", "1S")},
        {"ans": {"call": "PASS", "agree_with_biq": False, "reason": "weak"}, "phase": "bidding", "choice": "1NT",
         "text": ai.render_hint({"call": "PASS", "agree_with_biq": False, "reason": "weak"}, "bidding", "1NT")},
        {"ans": {"call": "2NT", "agree_with_biq": False, "reason": "r"}, "phase": "bidding", "choice": "",
         "text": ai.render_hint({"call": "2NT", "agree_with_biq": False, "reason": "r"}, "bidding", "")},
        {"ans": {"card": "H10", "technique": "finesse", "reason": " lead toward the Q "}, "phase": "play",
         "choice": "", "text": ai.render_hint({"card": "H10", "technique": "finesse", "reason": " lead toward the Q "},
                                                "play")},
    ]
    pure["analysis_schema"] = {"%s/%s" % (sc, hc_): ai.analysis_schema(sc, hc_)
                               for sc in ["key", "quick", "bidding", "play", "full", "hand", "nonsense"]
                               for hc_ in (False, True)}
    pure["analysis_question"] = {"%s/%s/%s" % (sc, hc_, v): ai.analysis_question(sc, hc_, v)
                                 for sc in ["key", "quick", "bidding", "play", "full", "hand"]
                                 for hc_, v in [(False, ""), (True, ""), (True, "open room better")]}
    pure["room_verdict"] = [[a, b, ai.room_verdict(a, b)] for a, b in
                            [(420, 420), (420, 430), (430, 420), (-620, 100), (100, -620), (0, 20), (50, 100), (1430, 620),
                             (-100, -110)]]
    lost_rows = {"open": [[7, "N", "S7", 1], [9, "W", "HT", 2]], "closed": [[3, "E", "DK", 1]]}
    lost = {r: [tuple(x) for x in rows] for r, rows in lost_rows.items()}
    decl = {"open": "S", "closed": "W"}
    pure["declarers"] = decl
    pure["lost_rows"] = lost_rows

    def kp(room, who, when, action, better="the SK", cost="cost 1 trick", why="because"):
        return {"room": room, "who": who, "when": when, "action": action, "better": better, "cost": cost, "why": why}

    answers = {
        "right": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "N played S7"),
                                                                 kp("closed", "E", "call #2", "E bid 1H")],
                  "takeaway": "Count your tricks."},
        "wrong_verdict": {"verdict": "closed room better", "key_points": [kp("open", "N", "trick 7", "N played S7")],
                          "takeaway": "t"},
        "wrong_seat": {"verdict": "open room better", "key_points": [kp("open", "S", "trick 7", "N played S7")],
                       "takeaway": "t"},
        "not_a_loss": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "N played D2")],
                       "takeaway": "t"},
        "no_cost_ok": {"verdict": "open room better",
                       "key_points": [kp("open", "N", "trick 7", "N played D2", cost="no measurable cost")],
                       "takeaway": "t"},
        "bad_when": {"verdict": "open room better", "key_points": [kp("open", "N", "round 3", "N played S7")],
                     "takeaway": "t"},
        "range": {"verdict": "open room better",
                  "key_points": [kp("open", "N", "call #99", "N bid 1S"), kp("open", "N", "trick 14", "N played S7")],
                  "takeaway": "t"},
        "empty_text": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "N played S7", why=" ")],
                       "takeaway": "t"},
        "lowercase_card": {"verdict": "open room better", "key_points": [kp("open", "W", "trick 9", "W led h10")],
                           "takeaway": "t"},
        "ten_card": {"verdict": "open room better", "key_points": [kp("open", "W", "trick 9", "w discarded H 10")],
                     "takeaway": "t"},
        "closed_room_card": {"verdict": "open room better", "key_points": [kp("closed", "E", "trick 3", "E played DK")],
                             "takeaway": "t"},
        "both_room_card": {"verdict": "open room better", "key_points": [kp("both", "E", "trick 3", "E played DK")],
                           "takeaway": "t"},
        "wrong_room_card": {"verdict": "open room better", "key_points": [kp("closed", "N", "trick 7", "N played S7")],
                            "takeaway": "t"},
        "adjacent_word": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "North played S7")],
                          "takeaway": "t"},
        "role_ok": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "dummy played S7")],
                    "takeaway": "t"},
        "dummy_called_defender_why": {"verdict": "open room better", "key_points": [
            kp("open", "N", "trick 7", "N played S7", why="the defender's return cost a trick")], "takeaway": "t"},
        "dummy_called_defender_action": {"verdict": "open room better", "key_points": [
            kp("open", "N", "trick 7", "N (defender) played S7")], "takeaway": "t"},
        "declarer_called_defender": {"verdict": "open room better", "key_points": [
            kp("closed", "E", "trick 3", "defender played DK", why="x")], "takeaway": "t"},
        "role_other_room": {"verdict": "open room better", "key_points": [
            kp("closed", "E", "trick 3", "E played DK", why="dummy's card was wrong")], "takeaway": "t"},
        "cost_disagrees": {"verdict": "open room better", "key_points": [
            kp("open", "N", "trick 7", "N played S7", cost="the actual line lost 5 tricks and -300"),
            kp("open", "W", "trick 9", "W led HT", cost="cost 1 trick"),
            kp("open", "N", "call #2", "N bid 1S", cost="-300, 6 IMPs")], "takeaway": "t"},
        "no_cost_text": {"verdict": "open room better", "key_points": [
            kp("open", "N", "trick 7", "N played S7", cost=""),
            kp("open", "N", "trick 8", "N played D2", cost="no measurable cost")], "takeaway": "t"},
        "bidding_scope_trick": {"verdict": "open room better", "key_points": [kp("open", "N", "trick 7", "N played S7")],
                                "takeaway": "t"},
    }
    pure["answers"] = answers
    checks = []
    for name, ans in answers.items():
        for scope in ["hand", "bidding", "play"]:
            for verdict in ["", "open room better"]:
                for use_lost in (False, True):
                    for use_decl in (False, True):
                        errs = ai.analysis_check(scope, n_calls=12, verdict=verdict,
                                                 lost=lost if use_lost else None,
                                                 declarers=decl if use_decl else None)(ans)
                        checks.append({"name": name, "scope": scope, "verdict": verdict, "lost": use_lost,
                                       "decl": use_decl, "n_calls": 12, "errs": errs})
    pure["analysis_checks"] = checks
    pure["render_analysis"] = {n: ai.render_analysis(a) for n, a in answers.items()}
    pure["render_analysis_lost"] = {n: ai.render_analysis(a, lost=lost) for n, a in answers.items()}
    pure["roles"] = {
        "role_of": [[s_, d_, ai.role_of(s_, d_)] for d_ in "NESW" for s_ in "NESW"],
        "seat_role_text": [[s_, d_, ai.seat_role_text(s_, d_)] for d_ in "NESW" for s_ in "NESW"],
        "roles_text": {"both": ai.roles_text([("Open room", "S"), ("Closed room", "W")]),
                       "open": ai.roles_text([("Open room", "N"), ("Closed room", None)]),
                       "none": ai.roles_text([("Open room", None)])},
        "dd_fact_line": [ai.dd_fact_line("Open room", 7, "N", "S5", 1, "S2, S3", "S"),
                         ai.dd_fact_line("Open room", 9, "E", "HT", 2, "H3", "S"),
                         ai.dd_fact_line("Closed room", 3, "W", "DK", 0, "DA", "W"),
                         ai.dd_fact_line("Open room", 1, "S", "C2", 1, "C3", "")],
        "cost_text": [ai.cost_text(n_) for n_ in (0, 1, 2, 5)]}
    pure["render_analysis_noverdict"] = ai.render_analysis({"key_points": answers["right"]["key_points"],
                                                            "takeaway": " Slow down. "})
    from backend import local_llm
    sch_h = ai.analysis_schema("hand", True)
    vals = []
    long_text = "x" * 201
    for name, ans in [("right", answers["right"]),
                      ("too_many", {"verdict": "open room better",
                                    "key_points": [answers["right"]["key_points"][0]] * 5, "takeaway": "t"}),
                      ("none", {"verdict": "open room better", "key_points": [], "takeaway": "t"}),
                      ("long", {"verdict": "open room better",
                                "key_points": [kp("open", "N", "trick 7", "N played S7", why=long_text)],
                                "takeaway": "t"}),
                      ("bad_enum", {"verdict": "who knows", "key_points": [kp("open", "X", "trick 7", "N played S7")],
                                    "takeaway": "t"}),
                      ("missing", {"takeaway": "t"}),
                      ("type", {"verdict": 3, "key_points": "no", "takeaway": "t"})]:
        vals.append({"name": name, "ans": ans, "scope": "hand", "closed": True,
                     "errs": sorted(local_llm.validate(ans, sch_h))})
    pure["validate"] = vals
    pure["lost_index_in"] = lost_rows
    out["pure"] = pure

    b0 = next(b for b in boards if "tricks" in b)
    pure["hand_analysis_prompt"] = ai.hand_analysis_prompt(
        systems_text="Open room systems — N/S: SAYC, E/W: SAYC.", signals_text="SIG\n", human_desc="S (You)",
        comparison_note=" Compare the open-room result.", instr_open="", instr_closed="CL room reads",
        facts_text="AUCTION FACTS — OPEN ROOM:\n" + "\n".join(b0["expected"]["auction_facts"]) + "\n\n",
        hand_text=b0["expected"]["snap_finished"], has_closed=True, verdict="open room better",
        roles_text=ai.roles_text([("Open room", "S"), ("Closed room", "W")]))
    pure["hand_analysis_prompt_nc"] = ai.hand_analysis_prompt(
        systems_text="S", signals_text="", human_desc="South", comparison_note="", instr_open="OPEN reads",
        instr_closed="", facts_text="", hand_text="BDL TEXT\n", has_closed=False, verdict="")

    try:
        os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
        from ui.main_window import MainWindow
        summ = {}
        for name in ["SAYC", "Precision90M", "Precision70"]:
            try:
                summ[name] = MainWindow._format_system_summary(get_system(name))
            except Exception as e:
                summ[name] = None
        pure["system_summary"] = summ
    except Exception as e:
        print("system summary skipped:", repr(e), flush=True)
        pure["system_summary"] = {}

    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1, sort_keys=False)
    print("wrote", OUT, len(boards), "boards", len(checks), "checks")


if __name__ == "__main__":
    main()
