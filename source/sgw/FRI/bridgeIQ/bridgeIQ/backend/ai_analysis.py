# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import re
from typing import List, Optional

from .models import Bid, Card, Seat

SEAT_CHARS = "NESW"
TECHNIQUES = ["draw trumps", "cash a winner", "finesse", "duck", "ruff", "set up a suit",
              "lead toward an honour", "discard", "other"]
VERDICTS = ["both rooms equal", "open room better", "closed room better"]

SYSTEM_PROMPT = ("You are a careful, plain-spoken bridge teacher. Use only the facts given; a call or card "
                 "that is not in the lists given does not exist. Answer in international English.")

def _clean(text: str, n: int = 160) -> str:
    return (text or "").split(" [")[0].strip()[:n]


def bid_text(b: Bid) -> str:
    return b.to_str()


def system_call(system_name: str, seat: Seat, hand, dealer: Seat, vulnerability, auction_before) -> tuple:
    try:
        from . import native_bidder as nb
        from .bidding_systems import get_system
        if hand is None or not hand.cards:
            return None, ""
        state = nb.parse_auction(seat=seat, dealer=dealer, auction=list(auction_before),
                                 vulnerability=vulnerability)
        b = nb.decide_bid(state, nb.evaluate_hand(hand), system=get_system(system_name))
        return b, _clean(b.explanation)
    except Exception:
        return None, ""


def auction_facts(hands, dealer: Seat, vulnerability, auction, ns_system: str, ew_system: str,
                  label: str = "") -> List[str]:
    out = []
    for i, call in enumerate(auction):
        seat = Seat((int(dealer) + i) % 4)
        name = ns_system if seat.is_ns() else ew_system
        own, why = system_call(name, seat, (hands or {}).get(seat), dealer, vulnerability, auction[:i])
        meaning = _clean(getattr(call, "explanation", ""))
        if not meaning and own is not None and own.to_str() == call.to_str():
            meaning = why
        line = "  call #%d  %s  %s" % (i + 1, seat.to_char(), call.to_str())
        line += "  [%s]" % (("means: " + meaning) if meaning else "no meaning recorded")
        if own is not None:
            if own.to_str() == call.to_str():
                line += "  [the %s system's own call here: the same]" % name
            else:
                line += "  [the %s system's own call here: %s%s]" % (
                    name, own.to_str(), (" (" + why + ")") if why else "")
        out.append(line)
    return out


def public_call_meanings(auction, dealer: Seat) -> List[str]:
    out = []
    for i, call in enumerate(auction):
        m = _clean(getattr(call, "explanation", ""))
        if m:
            out.append("  call #%d  %s  %s  means: %s" % (i + 1, Seat((int(dealer) + i) % 4).to_char(),
                                                         call.to_str(), m))
    return out

def legal_cards(hand_cards, trick_cards) -> List[Card]:
    cards = list(hand_cards or [])
    if trick_cards:
        follow = [c for c in cards if c.suit == trick_cards[0].suit]
        if follow:
            return follow
    return cards


def hint_schema(phase: str, legal: List[str]) -> dict:
    if phase == "bidding":
        return {"type": "object", "required": ["call", "agree_with_biq", "reason"], "properties": {
            "call": {"type": "string", "enum": legal},
            "agree_with_biq": {"type": "boolean"},
            "reason": {"type": "string", "maxLength": 240}}}
    return {"type": "object", "required": ["card", "technique", "reason"], "properties": {
        "card": {"type": "string", "enum": legal},
        "technique": {"type": "string", "enum": TECHNIQUES},
        "reason": {"type": "string", "maxLength": 240}}}


def hint_check(ans: dict, biq_choice: str = "") -> List[str]:
    errs = []
    if not str(ans.get("reason", "")).strip():
        errs.append("reason is empty")
    if "agree_with_biq" in ans and biq_choice:
        same = ans.get("call") == biq_choice
        if bool(ans["agree_with_biq"]) != same:
            errs.append("agree_with_biq must be %s: biq's call is %s and your call is %s" % (
                str(same).lower(), biq_choice, ans.get("call")))
    return errs


def hint_question(phase: str, seat: Seat, legal: List[str], biq_choice: str, biq_reason: str,
                  meanings: List[str]) -> str:
    lines = ["FACTS FOR %s (everything below is known to %s at the table):" % (seat.to_char(), seat.to_char())]
    if phase == "bidding":
        lines.append("Legal calls now: " + ", ".join(legal))
        if meanings:
            lines.append("What the calls so far mean (the alerts shown at the table):")
            lines += meanings
        if biq_choice:
            lines.append("The bidding system's own call for %s's hand here (biq's recommendation): %s%s" % (
                seat.to_char(), biq_choice, (" -- " + biq_reason) if biq_reason else ""))
        lines += ["", "QUESTION: Which call should %s make now?" % seat.to_char(),
                  "Pick exactly one of the legal calls. Say whether you agree with biq's recommendation "
                  "(agree_with_biq is true only if your call is the same as biq's). Give a reason of at most "
                  "240 characters that names the hand's HCP or shape and what the auction so far shows."]
    else:
        lines.append("Legal cards now (follow suit if able): " + ", ".join(legal))
        if biq_choice:
            lines.append("biq's own recommended card (from the cards %s can see): %s%s" % (
                seat.to_char(), biq_choice, (" -- " + biq_reason) if biq_reason else ""))
        lines += ["", "QUESTION: Which card should %s play now?" % seat.to_char(),
                  "Pick exactly one of the legal cards and name the technique it serves: " + ", ".join(TECHNIQUES)
                  + ". Give a reason of at most 240 characters that names the cards or the suit involved. "
                  "Use only the cards visible in the transcript; do not guess hidden hands."]
    return "\n".join(lines)


def render_hint(ans: dict, phase: str, biq_choice: str = "") -> str:
    if phase == "bidding":
        try:
            shown = Bid.from_str(ans["call"]).symbol()
        except Exception:
            shown = ans["call"]
        lines = ["Recommendation: " + shown, ans["reason"].strip()]
        if ans.get("agree_with_biq"):
            lines.append("This is biq's own call too.")
        elif biq_choice:
            lines.append("biq's own call is %s." % _sym_call(biq_choice))
        return "\n".join(lines)
    try:
        shown = Card.from_str(ans["card"]).symbol()
    except Exception:
        shown = ans["card"]
    return "Recommendation: %s  (%s)\n%s" % (shown, ans["technique"], ans["reason"].strip())


def _sym_call(s: str) -> str:
    try:
        return Bid.from_str(s).symbol()
    except Exception:
        return s

SCOPES = {"key": (2, "any"), "quick": (3, "any"), "bidding": (4, "call"), "play": (4, "trick"),
          "full": (4, "any"), "hand": (4, "any")}

_WHEN = re.compile(r"^(call #(\d+)|trick (\d+))$")


def analysis_schema(scope: str, has_closed: bool) -> dict:
    mx, _kind = SCOPES.get(scope, SCOPES["full"])
    point = {"type": "object", "required": ["room", "who", "when", "action", "better", "why"],
             "properties": {
                 "room": {"type": "string", "enum": ["open", "closed", "both"] if has_closed else ["open"]},
                 "who": {"type": "string", "enum": list(SEAT_CHARS)},
                 "when": {"type": "string", "maxLength": 12},
                 "action": {"type": "string", "maxLength": 160},
                 "better": {"type": "string", "maxLength": 160},
                 "cost": {"type": "string", "maxLength": 200},
                 "why": {"type": "string", "maxLength": 200}}}
    props = {"key_points": {"type": "array", "minItems": 1, "maxItems": mx, "items": point},
             "takeaway": {"type": "string", "maxLength": 200}}
    req = ["key_points", "takeaway"]
    if has_closed:
        props = dict({"verdict": {"type": "string", "enum": VERDICTS}}, **props)
        req = ["verdict"] + req
    return {"type": "object", "required": req, "properties": props}


SEAT_NAMES = {"N": "North", "E": "East", "S": "South", "W": "West"}


def role_of(seat_ch: str, declarer_ch: str) -> str:
    s, d = seat_ch.upper()[:1], declarer_ch.upper()[:1]
    if s == d:
        return "declarer"
    if s == SEAT_CHARS[(SEAT_CHARS.index(d) + 2) % 4]:
        return "dummy"
    return "defender"


def seat_role_text(seat_ch: str, declarer_ch: str) -> str:
    s = seat_ch.upper()[:1]
    r = role_of(s, declarer_ch)
    return "%s (%s)" % (r, SEAT_NAMES[s]) if r != "defender" else "%s (defender)" % SEAT_NAMES[s]


def roles_line(label: str, declarer_ch: str) -> str:
    d = declarer_ch.upper()[:1]
    dm = SEAT_CHARS[(SEAT_CHARS.index(d) + 2) % 4]
    ds = [c for c in SEAT_CHARS if c not in (d, dm)]
    dside = "North-South" if d in "NS" else "East-West"
    xside = "East-West" if d in "NS" else "North-South"
    return ("  %s: declarer is %s (%s), dummy is %s (%s); the two defenders are %s (%s) and %s (%s). "
            "The declaring side is %s, the defending side is %s." % (
                label, SEAT_NAMES[d], d, SEAT_NAMES[dm], dm, SEAT_NAMES[ds[0]], ds[0], SEAT_NAMES[ds[1]], ds[1],
                dside, xside))


def roles_text(rooms) -> str:
    lines = [roles_line(lb, d) for lb, d in rooms if d]
    if not lines:
        return ""
    return ("ROLES (fixed by the contract; a card played from dummy is played by dummy, never by a defender):\n"
            + "\n".join(lines) + "\n\n")


def cost_text(n: int) -> str:
    return ("cost %d trick%s" % (n, "" if n == 1 else "s")) if n else "cost 0"


def dd_fact_line(label: str, trick: int, seat_ch: str, card_str: str, lost: int, best: str,
                 declarer_ch: str) -> str:
    who = seat_role_text(seat_ch, declarer_ch) if declarer_ch else seat_ch
    return "  %s: trick %d, %s plays %s, %s (DD-best there: %s)" % (
        label, trick, who, card_str, cost_text(lost), best)


_ROLES = ("dummy", "declarer", "defender")
_ACT_VERBS = {"play", "played", "plays", "led", "lead", "return", "returned", "returns", "card", "discard",
              "discarded", "discards", "ruff", "ruffed", "ruffs", "switch", "switched", "duck", "ducked", "won",
              "bid", "call", "called"}
_POSS_VERBS = {"play", "lead", "return", "card", "discard", "switch", "duck", "ruff"}


def _role_words(text: str, possessive_only: bool) -> List[str]:
    low = str(text).lower()
    words = re.findall(r"[a-z0-9']+", low)
    out = []
    for k, w in enumerate(words[:-1]):
        nxt = words[k + 1]
        for r in _ROLES:
            if w in (r + "'s", r + "s'"):
                if nxt in (_POSS_VERBS if possessive_only else _ACT_VERBS):
                    out.append(r)
            elif w == r and not possessive_only and nxt in _ACT_VERBS:
                out.append(r)
    if not possessive_only:
        out += [r for r in _ROLES if "(%s)" % r in low]
    return list(dict.fromkeys(out))


def _role_errors(i: int, p: dict, declarers) -> List[str]:
    who = str(p.get("who", "")).strip().upper()[:1]
    if not declarers or who not in SEAT_CHARS:
        return []
    room = str(p.get("room", "")).strip().lower()
    decls = [declarers[room]] if room in declarers else list(declarers.values())
    roles = {role_of(who, d) for d in decls if d}
    if not roles:
        return []
    errs = []
    for key, poss in (("action", False), ("better", True), ("why", True)):
        for w in _role_words(p.get(key, ""), poss):
            if w not in roles:
                errs.append("key_points[%d].%s calls seat %s a %s, but %s is the %s%s (see the ROLES lines): use the "
                            "role given there" % (i, key, who, w, who, " or ".join(sorted(roles)),
                                                  " in that room" if room in declarers else ""))
    return errs


_ACTOR = re.compile(r"^([NESWnesw])\b\s+(?:played|led|bid|called|discarded|ruffed)\b")


def analysis_check(scope: str, n_calls: int = 60, max_tricks: int = 13, verdict: str = "", lost=None,
                   declarers=None):
    kind = SCOPES.get(scope, SCOPES["full"])[1]

    def check(ans):
        errs = []
        if verdict and ans.get("verdict") != verdict:
            errs.append("verdict must be '%s': the scores decide it" % verdict)
        for i, p in enumerate(ans.get("key_points", [])):
            m = _WHEN.match(str(p.get("when", "")).strip())
            if not m:
                errs.append("key_points[%d].when must look like 'call #3' or 'trick 7'" % i)
                continue
            if m.group(2) and not 1 <= int(m.group(2)) <= n_calls:
                errs.append("key_points[%d].when: there is no call #%s (the auction has %d calls)"
                            % (i, m.group(2), n_calls))
            if m.group(3) and not 1 <= int(m.group(3)) <= max_tricks:
                errs.append("key_points[%d].when: there is no trick %s" % (i, m.group(3)))
            if kind == "call" and not m.group(2):
                errs.append("key_points[%d].when must be a call (call #N): this question is about the bidding" % i)
            if kind == "trick" and not m.group(3):
                errs.append("key_points[%d].when must be a trick (trick N): this question is about the play" % i)
            card_pt = lost is not None and bool(m.group(3))
            for k in ("action", "better", "cost", "why"):
                if k == "cost" and card_pt:
                    continue
                if not str(p.get(k, "")).strip():
                    errs.append("key_points[%d].%s is empty" % (i, k))
            if lost is not None and m.group(3) and "no measurable cost" not in str(p.get("cost", "")).lower():
                room = str(p.get("room", "")).strip().lower()
                rooms = [room] if room in lost else list(lost)
                cards = {_norm_card(x) for x in _CARD.findall(str(p.get("action", "")))}
                trick = int(m.group(3))
                if not any(e[0] == trick and e[2] in cards for r in rooms for e in lost[r]):
                    listed = "; ".join("%s trick %d %s %s" % (r, e[0], e[1], e[2]) for r in rooms for e in lost[r])
                    errs.append("key_points[%d]: the double-dummy facts list no lost trick for that card at trick %d "
                                "(they list: %s). Use a listed card, or set cost to 'no measurable cost'"
                                % (i, trick, listed or "none: every card was double-dummy optimal"))
            ma = _ACTOR.match(str(p.get("action", "")).strip())
            who = str(p.get("who", "")).strip().upper()[:1]
            if ma and who and ma.group(1).upper() != who:
                errs.append("key_points[%d].who is %s but the action says %s played: who must be the seat that acted"
                            % (i, who, ma.group(1).upper()))
            errs += _role_errors(i, p, declarers)
        return errs
    return check


_SCOPE_TASK = {
    "key": "KEY POINTS: name the ONE or TWO decisions on this board that decide the result (a call, the opening lead, "
           "declarer's line, a defensive switch, an entry, a hold-up). If only one really matters, give one.",
    "quick": "Name the one to three most important differences or mistakes: the biggest bidding one, the biggest "
             "card-play one, and what the human should take away.",
    "bidding": "Look ONLY at the bidding. Name one to four calls that decided the result or were wrong in the "
               "system, and what should have been called. Every 'when' is 'call #N'.",
    "play": "Look ONLY at the card play (take the contracts as given). Name one to four plays or leads that "
            "decided the result, and the better card. Every 'when' is 'trick N'.",
    "full": "Name the one to four most important decisions in the auction and the play, each with the better "
            "alternative.",
    "hand": "Name the one to four most important decisions in the auction and the play, each with the better "
            "alternative.",
}


_CARD = re.compile(r"(?<![A-Za-z0-9])([SHDCshdc])\s?(10|[AKQJTakqjt2-9])(?![A-Za-z0-9])")


def _norm_card(t) -> str:
    suit, rank = t
    return suit.upper() + ("T" if rank == "10" else rank.upper())


def lost_index(rooms) -> dict:
    return {r: [(d["trick"], d["seat"].to_char(), d["card"].to_str(), d["lost"]) for d in (lst or [])]
            for r, lst in rooms.items() if lst is not None}


def room_verdict(open_ns: int, closed_ns: int) -> str:
    from .models import diff_to_imps
    if open_ns == closed_ns or diff_to_imps(abs(open_ns - closed_ns)) == 0:
        return "both rooms equal"
    return "open room better" if open_ns > closed_ns else "closed room better"


def analysis_question(scope: str, has_closed: bool, verdict: str = "") -> str:
    mx = SCOPES.get(scope, SCOPES["full"])[0]
    lines = ["QUESTION: " + _SCOPE_TASK.get(scope, _SCOPE_TASK["full"])]
    if has_closed and verdict:
        lines.append("First give the verdict. It is fixed by the scores above (for North-South): '%s'. Give exactly "
                     "that verdict, and let the key points explain it." % verdict)
    elif has_closed:
        lines.append("First give a verdict: 'both rooms equal', 'open room better' or 'closed room better', "
                     "judged by the scores / IMP swing given above (equal scores = both rooms equal).")
    lines += ["Then give key_points (at most %d). Each key point has: room (open, closed or both), who (the seat "
              "letter N, E, S or W), when ('call #N' counting calls from the dealer, or 'trick N'), action (what "
              "was done, with the actual card or call), better (the better call or card), cost (for a card, "
              "write 'per solver': the program shows the solver's own number of tricks; for a call, cite the score "
              "/ IMP figures; say 'no measurable cost' only if the facts list no loss for that card), why (the "
              "reason, at most 200 characters)." % mx,
              "Name every seat by the role the ROLES lines give it (declarer, dummy or defender); a card played "
              "from dummy is dummy's play, never a defender's.",
              "Base every key point on the facts above; a card the double-dummy facts do not list lost nothing, "
              "so never call it a mistake. Finally give a takeaway of one sentence for the human player."]
    return "\n".join(lines)


def hand_analysis_prompt(systems_text: str, signals_text: str, human_desc: str, comparison_note: str,
                         instr_open: str, instr_closed: str, facts_text: str, hand_text: str,
                         has_closed: bool, verdict: str = "", roles_text: str = "") -> str:
    return (
        "You are a bridge teacher reviewing one finished deal. Every hand is visible: use full hindsight.\n\n"
        f"SYSTEMS: {systems_text}\n"
        f"{signals_text}"
        f"The human player(s) at the open room: {human_desc}."
        f"{comparison_note}\n\n"
        f"{roles_text}"
        "INSTRUMENTATION — OPEN ROOM (biq's reads of counting, losers, entries, finesses, squeeze, "
        "signals; they are facts):\n"
        f"{instr_open or '(unavailable)'}\n\n"
        + (f"INSTRUMENTATION — CLOSED ROOM (biq's reads):\n{instr_closed}\n\n" if instr_closed else "")
        + facts_text
        + f"BDL (auction, play, double-dummy facts and scores):\n{hand_text}\n"
        + analysis_question("hand", has_closed, verdict))


def solver_cost(p: dict, lost):
    m = _WHEN.match(str(p.get("when", "")).strip())
    if lost is None or not m or not m.group(3):
        return None
    room = str(p.get("room", "")).strip().lower()
    rooms = [room] if room in lost else list(lost)
    cards = {_norm_card(x) for x in _CARD.findall(str(p.get("action", "")))}
    for r in rooms:
        for e in lost[r]:
            if e[0] == int(m.group(3)) and e[2] in cards:
                return int(e[3])
    return 0


def render_analysis(ans: dict, lost=None) -> str:
    out = []
    if ans.get("verdict"):
        out.append("Verdict: " + ans["verdict"])
    for i, p in enumerate(ans.get("key_points", []), 1):
        n = solver_cost(p, lost)
        cost = ("%d trick%s (double-dummy solver)" % (n, "" if n == 1 else "s")) if n is not None \
            else str(p.get("cost", "")).strip()
        out.append("%d. %s, %s (%s room)\n   Played: %s\n   Better: %s\n   Cost: %s\n   Why: %s" % (
            i, p["who"], p["when"], p["room"], p["action"].strip(), p["better"].strip(),
            cost, p["why"].strip()))
    if ans.get("takeaway"):
        out.append("Takeaway: " + ans["takeaway"].strip())
    return "\n".join(out)


def no_model_text(why: str) -> str:
    return "No local model: " + why
