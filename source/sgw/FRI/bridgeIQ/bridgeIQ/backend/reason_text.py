# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
from __future__ import annotations

import os
import re
from dataclasses import replace
from typing import Optional, Tuple

from .models import Bid, Seat, Suit

ENABLED = os.environ.get("BIQ_REASON_TEXT", "1") != "0"

_WORD = {Suit.SPADES: "spades", Suit.HEARTS: "hearts", Suit.DIAMONDS: "diamonds",
         Suit.CLUBS: "clubs", Suit.NOTRUMP: "notrump"}
_CHAR = {"S": Suit.SPADES, "H": Suit.HEARTS, "D": Suit.DIAMONDS, "C": Suit.CLUBS,
         "N": Suit.NOTRUMP}
_ONE = {Suit.SPADES: "spade", Suit.HEARTS: "heart", Suit.DIAMONDS: "diamond",
        Suit.CLUBS: "club"}
_ORDER = (Suit.SPADES, Suit.HEARTS, Suit.DIAMONDS, Suit.CLUBS)
_NUM = {1: "one", 2: "two", 3: "three", 4: "four", 5: "five", 6: "six", 7: "seven",
        8: "eight", 9: "nine", 10: "ten"}

def call(b: Bid) -> str:
    if b.is_pass:
        return "Pass"
    if b.is_double:
        return "Double"
    if b.is_redouble:
        return "Redouble"
    return f"{b.level}{'NT' if b.suit == Suit.NOTRUMP else b.suit.to_char()}"


def _short(b: Bid) -> str:
    if b.is_double:
        return "double"
    if b.is_redouble:
        return "redouble"
    return call(b)


def _n(k: int) -> str:
    return _NUM.get(k, str(k))


def _cards(k: int, s: Suit) -> str:
    if not k:
        return f"no {_WORD[s]}"
    return f"{_n(k)} {_ONE[s] if k == 1 and s in _ONE else _WORD[s]}"


def _suits_in_text(text: str):
    m = re.search(r"\b([SHDC])\b", text)
    return _CHAR[m.group(1)] if m else None


def _game_level(s: Optional[Suit]) -> int:
    if s == Suit.NOTRUMP:
        return 3
    if s in (Suit.HEARTS, Suit.SPADES):
        return 4
    return 5


class _Ctx:

    def __init__(self, state, e, system):
        self.st, self.e, self.sys = state, e, system
        self.me = state.seat
        self.pd = state.seat.partner()
        self.bids = list(state.bids)
        self.ours = {self.me, self.pd}
        self.last = state.last_non_pass
        self.p_idx = next((i for i in range(len(self.bids) - 1, -1, -1)
                           if self.bids[i][0] == self.pd and not self.bids[i][1].is_pass), None)
        self.p_last = self.bids[self.p_idx][1] if self.p_idx is not None else None
        self.ends = state.consecutive_passes == 2 and self.last is not None
        self.contract = None
        for s, b in self.bids:
            if b.suit is not None and not b.is_pass:
                self.contract = (s, b)
        self._ranges = None

    def p_range(self) -> Optional[Tuple[int, int]]:
        if self._ranges is None:
            self._ranges = {}
            try:
                from .auction_inference import infer_constraints
                from .models import BoardState
                bs = BoardState(dealer=self.st.dealer)
                bs.auction = [b for _, b in self.bids]
                c = infer_constraints(bs, self.sys)
                self._ranges = {s: (c[s].hcp_min, c[s].hcp_max) for s in c}
            except Exception:
                self._ranges = {}
        r = self._ranges.get(self.pd)
        if not r or (r[0] <= 0 and r[1] >= 37):
            return None
        return r

    def p_suit(self) -> Optional[Suit]:
        strong = getattr(self.sys, "strong_open_call", "2C") if self.sys is not None else "2C"
        first = next((i for i, (_, b) in enumerate(self.bids) if not b.is_pass), None)
        for i in range(len(self.bids) - 1, -1, -1):
            s, b = self.bids[i]
            if s != self.pd or b.suit in (None, Suit.NOTRUMP) or b.alert:
                continue
            if i == first and call(b) == strong:
                continue
            return b.suit
        return None

    def their_suits(self):
        return [b.suit for s, b in self.bids
                if s not in self.ours and b.suit not in (None, Suit.NOTRUMP)]

    def hcp(self) -> str:
        return f"{self.e.hcp} HCP"

    def len(self, s: Suit) -> int:
        return self.e.suit_lengths.get(s, 0)


def _range_text(r) -> str:
    lo, hi = r
    return f"{lo}+ HCP" if hi >= 30 else f"{lo}-{hi} HCP"


def _partner_clause(c: _Ctx) -> str:
    r = c.p_range()
    if c.p_last is None or r is None:
        return ""
    lo, hi = r
    if hi - lo > 12 and hi < 30:
        return ""
    tot_lo, tot_hi = lo + c.e.hcp, hi + c.e.hcp
    together = f"{tot_lo}+" if hi >= 30 else f"{tot_lo}-{tot_hi}"
    return (f"Partner's {_short(c.p_last)} shows {_range_text(r)}, so we hold about "
            f"{together} HCP together.")


def _whose(c: _Ctx) -> str:
    return "Our" if c.contract and c.contract[0] in c.ours else "Their"


def _contract_text(c: _Ctx) -> str:
    if not c.contract:
        return ""
    s, b = c.contract
    dbl = ""
    after = c.bids[[i for i, (s_, b_) in enumerate(c.bids) if b_ is b][0] + 1:]
    if any(x.is_redouble for _, x in after):
        dbl = " redoubled"
    elif any(x.is_double for _, x in after):
        dbl = " doubled"
    return f"{call(b)}{dbl}"

def _pass_opening(c: _Ctx) -> str:
    e = c.e
    l1, l2 = sorted(e.suit_lengths.values(), reverse=True)[:2]
    r20 = e.hcp + l1 + l2
    if e.hcp < 11 and r20 < 20:
        out = (f"Pass: {c.hcp()}, too weak to open. Rule of 20: {e.hcp} HCP + {l1} + {l2} "
               f"cards in the two longest suits = {r20}, short of 20.")
    else:
        out = (f"Pass: {c.hcp()} (Rule of 20 count {r20}); the hand does not meet the "
               f"opening requirements here.")
    long6 = [s for s in _ORDER if c.len(s) >= 6]
    if long6 and e.hcp <= 10:
        s = long6[0]
        out += (f" The {_n(c.len(s))}-card {_WORD[s]} hold only "
                f"{e.suit_hcp.get(s, 0)} HCP, too poor a suit to preempt.")
    return out


def _had_turn_over_them(c: _Ctx) -> bool:
    seen = False
    for s_, b in c.bids:
        if s_ not in c.ours and not b.is_pass:
            seen = True
        elif s_ == c.me and seen:
            return True
    return False


def _pass_vs_them(c: _Ctx) -> str:
    e = c.e
    their_seat, their = c.last
    theirs = c.their_suits()
    tail = f" {_whose(c)} {_contract_text(c)} becomes the contract." if c.ends else ""
    mine = [b for b in c.st.my_bids if not b.is_pass]
    if mine:
        return (f"Pass over their {_short(their)}: {c.hcp()}. I have already shown my hand "
                f"with {_short(mine[0])} and partner has not bid, so there is nothing more "
                f"to add.{tail}")
    if _had_turn_over_them(c):
        return (f"Pass: {c.hcp()}, and I passed at my first chance; nothing has changed, so "
                f"I stay out of their auction.{tail}")
    head = f"Pass over their {_short(their)}: {c.hcp()}"
    bits = []
    fives = [s for s in _ORDER if c.len(s) >= 5 and s not in theirs]
    if not fives:
        bits.append("no five-card suit to overcall")
    else:
        s = fives[0]
        bits.append(f"my {_n(c.len(s))}-card {_ONE[s]} suit ({e.suit_hcp.get(s, 0)} HCP in it) "
                    f"is not good enough to bid at this level")
    t = their.suit if their.suit not in (None, Suit.NOTRUMP) and their.level <= 3 else None
    if t is not None:
        k = c.len(t)
        if e.hcp < 12:
            bits.append("not enough strength for a takeout double")
        elif k >= 3:
            bits.append(f"{_n(k)} cards in their {_WORD[t]}: the wrong shape for a takeout double")
        if k >= 4 and e.suit_hcp.get(t, 0) >= 4:
            bits.append(f"my length and strength in their {_WORD[t]} argue for defending")
    return head + ", " + "; ".join(bits) + "." + tail


def _pass_with_partner(c: _Ctx) -> str:
    e = c.e
    who, last = c.last
    pclause = _partner_clause(c)
    if who == c.pd:
        b = last
        if b.is_double:
            return (f"Pass: I leave partner's double in. {c.hcp()}, and nothing better to "
                    f"bid than defending their {_contract_text(c).replace(' doubled', '')} doubled.")
        lvl, s = b.level, b.suit
        if s is not None and lvl >= 6:
            return (f"Pass: partner has bid the {'grand ' if lvl == 7 else ''}slam, {call(b)}, "
                    f"and I have nothing to add.")
        if s is not None and lvl >= _game_level(s):
            tail = ""
            r = c.p_range()
            if r and r[1] + e.hcp < 33:
                tail = " Slam needs about 33 together, out of reach."
            placed = (" Partner chose it knowing what my bidding showed."
                      if any(not x.is_pass for x in c.st.my_bids) else "")
            return (f"Pass: partner's {call(b)} is a game contract.{placed} {pclause}{tail}"
                    ).replace("  ", " ").strip()
        tail = ""
        r = c.p_range()
        if r and r[1] + e.hcp < 25 and lvl < _game_level(s):
            tail = " Game needs about 25 together, out of reach, so let the part score stand."
        ps = c.p_suit()
        fit = ""
        if ps is not None and s == ps:
            fit = f" I hold {_cards(c.len(ps), ps)}."
        return (f"Pass: partner's {call(b)} is not forcing. {c.hcp()}.{fit} {pclause}{tail}"
                ).replace("  ", " ").strip()
    if who == c.me:
        return f"Pass: my {_short(last)} says it all; {c.hcp()} and nothing to add."
    ps = c.p_suit()
    if ps is None:
        fit = ""
    elif ps in c.st.suit_bid_by_me:
        fit = f" and {_cards(c.len(ps), ps)}, our suit"
    else:
        fit = f" with {_cards(c.len(ps), ps)} for partner"
    again = " again" if any(not b.is_pass for b in c.st.my_bids) else ""
    out = f"Pass over their {_short(last)}: {c.hcp()}{fit}, no clear reason to bid{again}."
    if pclause:
        out += " " + pclause
    if c.ends:
        out += f" {_whose(c)} {_contract_text(c)} becomes the contract."
    else:
        out += " Partner can still act."
    return out


def pass_reason(c: _Ctx) -> str:
    if c.last is None:
        return _pass_opening(c)
    if not c.st.partner_bids:
        return _pass_vs_them(c)
    return _pass_with_partner(c)

_ILLEGAL = re.compile(r"Sanity: illegal Bid\(level=(\d+), suit=(?:<Suit\.(\w+): \d+>|None), "
                      r"is_pass=(\w+), is_double=(\w+), is_redouble=(\w+).*?"
                      r"explanation=(['\"])(.*?)(?:\6|$)")
_ILLEGAL2 = re.compile(r"Sanity: illegal (.*?) -> pass$")
_SIM = re.compile(r"Simulation: (\S+) gains ([+-][\d.]+) IMP over the rules' (\S+) on (\d+) "
                  r"hands consistent with the auction(?: \(rules: (.*?)\)?)?$")
_SAVE = re.compile(r"Double their (\d)([SHDC]|NT) over our game")


def _sim_call(k: str) -> str:
    return {"P": "Pass", "X": "Double", "XX": "Redouble"}.get(k, k)


def _forced(c: _Ctx, raw: str, out: Bid) -> Optional[str]:
    pl = c.p_last
    if pl is None:
        return None
    head = f"Partner's {_short(pl)} is forcing, so I may not pass."
    e = c.e
    if raw.startswith("Sanity: raise partner's suit"):
        s = out.suit
        return f"{head} With {_cards(c.len(s), s)} I support partner: {call(out)}."
    if raw.startswith("Sanity: two-card support"):
        s = out.suit
        return (f"{head} Partner has bid {_WORD[s]} twice, showing six, so two-card "
                f"support is enough: {call(out)}.")
    if raw.startswith("Sanity: rebid"):
        s = out.suit
        return (f"{head} No fit with partner; I rebid my {_n(c.len(s))}-card {_WORD[s]} "
                f"at the cheapest level: {call(out)}.")
    if raw.startswith("Sanity: 3NT with values"):
        return f"{head} {c.hcp()} and no singleton or void: 3NT."
    if raw.startswith("Sanity: balanced NT"):
        return f"{head} A balanced {c.hcp()} with no fit: notrump at the cheapest level, {call(out)}."
    if raw.startswith("Sanity: last-resort"):
        return (f"{head} No fit, no long suit to rebid and not balanced: {call(out)} "
                f"is the least bad call.")
    if raw.startswith("Sanity: partner's") and "cue-bid" in raw:
        return f"{head} {_short(pl)} is a cue-bid (a control), not a new suit: back to our agreed suit, {call(out)}."
    return None


def rewrite(raw: str, out: Bid, c: _Ctx) -> Optional[str]:
    m = _ILLEGAL.search(raw)
    if m or _ILLEGAL2.search(raw):
        if m:
            if m.group(4) == "True":
                want = "Double"
            elif m.group(5) == "True":
                want = "Redouble"
            elif m.group(3) == "True" or not m.group(2):
                want = "Pass"
            else:
                want = f"{m.group(1)}{'NT' if m.group(2) == 'NOTRUMP' else m.group(2)[0]}"
            why = m.group(7)
        else:
            want, why = "", _ILLEGAL2.search(raw).group(1)
        why = why.strip()
        base = pass_reason(c) if out.is_pass else ""
        lead = (f"My rules' call was {want} ({why})" if want else f"My rules' call ({why})")
        return (f"{lead}, but the auction is already past that level and a higher bid would "
                f"overstate the hand. " + base).strip()
    m = _SIM.match(raw)
    if m:
        chosen, gain, rule, n, rwhy = m.groups()
        rwhy = (rwhy or "").strip()
        if rwhy.startswith(("Sanity:", "Simulation:")) or "Bid(level=" in rwhy:
            try:
                rwhy = rewrite(rwhy, Bid.from_str(rule), c) or ""
            except Exception:
                rwhy = ""
            rwhy = "" if (not rwhy or "Bid(" in rwhy) else rwhy.split(".")[0]
        rwhy = re.sub(r"^To-play\b", "to play", rwhy)
        rwhy = re.sub(r"\s*\[legalized[^\]]*\]?", "", rwhy)
        rule_txt = f"{_sim_call(rule)} ({rwhy})" if rwhy and rwhy != "no reason given" \
            else _sim_call(rule)
        gain = float(gain)
        return (f"{_sim_call(chosen)}, chosen by simulation: biq dealt {n} layouts of the "
                f"hidden hands that fit the auction so far and bid each one out. "
                f"{_sim_call(chosen)} scored about {gain:.1f} IMP per deal better than the "
                f"system call, {rule_txt}.")
    m = _SAVE.match(raw)
    if m:
        lvl, s = m.groups()
        return (f"Double: they bid {lvl}{s} over our game, most likely as a sacrifice; "
                f"we cannot make eleven tricks easily, so double for the penalty.")
    m = (re.match(r"(.*?)\s*\[legalized from (\d[SHDCN]T?)\]$", raw)
         or re.match(r"(.*?)\s*\[legalized (\d[SHDCN]T?)\u2192\d[SHDCN]T?\]$", raw))
    if m:
        inner = m.group(1)
        inner_t = rewrite(inner, out, c) or inner
        return (f"{inner_t.rstrip('.')}. The opponents' bid took the usual {m.group(2)}, so I "
                f"make the same call one level higher: {call(out)}.")
    if raw.startswith("To-play") and raw != "To-play":
        return (f"{call(out)} to play: {c.hcp()}. " + _partner_clause(c)).strip()
    m = re.match(r"0-(\d+) HCP, no 4cM/5cM \u2192 pass 1NT$", raw)
    if m:
        lo, hi = (getattr(c.sys, "one_nt_min_hcp", None), getattr(c.sys, "one_nt_max_hcp", None))
        rng = f" ({lo}-{hi} HCP)" if lo and hi else ""
        return (f"Pass: partner's 1NT{rng} is the contract I want. {c.hcp()} is too little "
                f"for game, and with no four- or five-card major there is no better fit to "
                f"look for.")
    if raw == "To-play":
        r = c.p_range()
        rng = f" ({_range_text(r)})" if r else ""
        return (f"3NT: {c.hcp()} opposite partner's {_short(c.p_last) if c.p_last else 'NT'}"
                f"{rng} is enough for game.")
    if raw.startswith("Sanity:"):
        return _forced(c, raw, out)
    return None

_NOT_WHY = (
    ("Insufficient values", None),
    ("No suitable overcall", None),
    ("Nothing to add over the overcall", None),
    ("Overcaller rebid", None),
    ("Doubler: partner answered my double", None),
    ("Partner's NT rebid: no game or slam move", None),
    ("Raise of the overcall no longer available", None),
    ("Precision 1C: no clear rebid", None),
    ("Precision 1C-(intervention):", None),
)


def _i_overcalled(c: _Ctx) -> bool:
    first_any = next((s_ for s_, b in c.bids if not b.is_pass), None)
    if first_any is None or first_any in c.ours:
        return False
    for s_, b in c.bids:
        if b.is_pass or s_ not in c.ours:
            continue
        return s_ == c.me
    return False


def _not_why(raw: str, out: Bid, c: _Ctx) -> Optional[str]:
    if not out.is_pass or not any(raw.startswith(k) for k, _ in _NOT_WHY):
        return None
    e = c.e
    if raw.startswith("Insufficient values"):
        return pass_reason(c)
    if raw.startswith("No suitable overcall"):
        return _pass_vs_them(c) if not c.st.partner_bids else pass_reason(c)
    if raw.startswith("Overcaller rebid"):
        if not _i_overcalled(c):
            return pass_reason(c)
        mine = next((b for b in c.st.my_bids if not b.is_pass), None)
        ms = mine.suit if mine is not None else None
        what = (f"I overcalled {_short(mine)}" if mine is not None else "I overcalled")
        low = raw.lower()
        ms_raised = ms is not None and any(s_ == c.pd and b.suit == ms for s_, b in c.bids)
        if "partner raised" in low and ms_raised:
            return (f"Pass: {what} and partner raised. My overcall was a minimum "
                    f"({c.hcp()}), already shown, so I stop here.")
        if "no partner action" in low:
            return (f"Pass: {what} and partner has not supported or bid. {c.hcp()}"
                    f"{f' and {_cards(c.len(ms), ms)}' if ms not in (None, Suit.NOTRUMP) else ''}"
                    f": nothing new to show at this level.")
        if "x/xx" in low:
            return pass_reason(c)
        return (f"Pass: {what}; {c.hcp()} is no more than the overcall promised, so I do not "
                f"bid again.")
    if raw.startswith("Doubler: partner answered"):
        return (f"Pass: partner answered my takeout double with {_short(c.p_last) if c.p_last else 'a bid'}. "
                f"{c.hcp()}, no extra strength beyond what the double showed, so I let it stand.")
    if raw.startswith("Nothing to add over the overcall"):
        ps = c.p_suit()
        fit = f" and {_cards(c.len(ps), ps)}" if ps is not None else ""
        return (f"Pass: partner overcalled. {c.hcp()}{fit}: not enough to raise or bid a "
                f"new suit.")
    if raw.startswith("Partner's NT rebid"):
        return pass_reason(c)
    if raw.startswith("Raise of the overcall no longer available"):
        ps = c.p_suit()
        return (f"Pass: they have bid past a simple raise of partner's "
                f"{_WORD[ps] if ps else 'suit'}; with {c.hcp()} a higher raise would overstate "
                f"the hand.")
    if raw.startswith("Precision 1C-(intervention):"):
        pl = c.p_last
        who, last = c.last
        p_turns_after = sum(1 for s_, _ in c.bids[(c.p_idx or 0) + 1:] if s_ == c.pd)
        if (pl is not None and pl.level == 1 and pl.suit == Suit.CLUBS and p_turns_after == 0
                and who not in c.ours and not any(not b.is_pass for b in c.st.my_bids)):
            return (f"Pass: partner opened a strong 1C and they bid {_short(last)}. With "
                    f"{c.hcp()} my pass shows a weak hand (0-7); partner, the strong hand, "
                    f"decides next.")
        return pass_reason(c)
    if raw.startswith("Precision 1C: no clear rebid"):
        who, last = c.last
        longest = max(_ORDER, key=lambda x: (c.len(x), -_ORDER.index(x)))
        facts = (f"no suit longer than {_n(c.len(longest))} cards" if c.len(longest) <= 5
                 else f"my {_n(c.len(longest))}-card {_ONE[longest]} suit")
        nxt = (f" {_whose(c)} {_contract_text(c)} becomes the contract." if c.ends
               else " Partner can still act.")
        owner = "partner's" if who in c.ours else "their"
        return (f"Pass: I opened a strong 1C ({c.hcp()}) and have shown my strength. Over "
                f"{owner} {_short(last)}, with {facts}, I have no clear bid of my own.{nxt}")
    return None


NO_REASON = "no reason given"


def rule_of(b: Bid) -> str:
    rr = getattr(b, "rule_reason", "") or ""
    if not rr:
        return b.explanation or ""
    return "" if rr == NO_REASON else rr


def _shape(c: _Ctx) -> str:
    return ", ".join(f"{c.len(s)} {_ONE[s] if c.len(s) == 1 else _WORD[s]}" for s in _ORDER)


def _opening(raw: str, out: Bid, c: _Ctx) -> Optional[str]:
    if c.last is not None or out.is_pass or out.suit is None:
        return None
    e = c.e
    why = raw.rstrip(".")
    extra = ""
    low = raw.lower()
    if "better minor" in low or "minors" in low:
        extra = (f" No five-card major, so a minor: {_cards(c.len(Suit.DIAMONDS), Suit.DIAMONDS)} "
                 f"against {_cards(c.len(Suit.CLUBS), Suit.CLUBS)}.")
    elif out.level == 1 and out.suit in (Suit.HEARTS, Suit.SPADES):
        if c.len(Suit.SPADES) >= 5 and c.len(Suit.HEARTS) >= 5 and out.suit == Suit.SPADES:
            extra = " Five-five in the majors: open the higher-ranking suit."
        else:
            extra = " A five-card major is shown first."
    bal = " (balanced)" if e.is_balanced else ""
    head = why if call(out) in why else f"{call(out)}: {why}"
    return f"{head}. My hand: {e.hcp} HCP, {_shape(c)}{bal}.{extra}"


def teach(out: Bid, state, e, system) -> Bid:
    if not ENABLED:
        return out
    raw = (out.explanation or "").strip()
    try:
        c = _Ctx(state, e, system)
        if not raw:
            text = pass_reason(c) if out.is_pass else None
        else:
            text = rewrite(raw, out, c) or _not_why(raw, out, c) or _opening(raw, out, c)
    except Exception:
        return out
    if not text or text == raw:
        return out
    return replace(out, explanation=text, rule_reason=raw or NO_REASON)
