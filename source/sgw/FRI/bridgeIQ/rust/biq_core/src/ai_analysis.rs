// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder::nb_top;
use crate::bidder_base::{evaluate_hand, parse_auction};
use crate::bidder::reason_text::bid_from_str;
use crate::bidding_systems::{get_system, BiddingSystem};
use crate::game::{bid_to_str, call_is_legal, double, level_bid, pass, redouble};
use crate::models::*;
use serde_json::{json, Map, Value};
use std::path::Path;

pub const SEAT_CHARS: &str = "NESW";
pub const TECHNIQUES: [&str; 9] = [
    "draw trumps",
    "cash a winner",
    "finesse",
    "duck",
    "ruff",
    "set up a suit",
    "lead toward an honour",
    "discard",
    "other",
];
pub const VERDICTS: [&str; 3] = ["both rooms equal", "open room better", "closed room better"];

pub const SYSTEM_PROMPT: &str = "You are a careful, plain-spoken bridge teacher. Use only the facts given; a call or card \
that is not in the lists given does not exist. Answer in international English.";

pub fn no_model_text(why: &str) -> String {
    format!("No local model: {why}")
}

fn seat_ch(s: Seat) -> char {
    SEAT_CHARS.as_bytes()[s as usize] as char
}

fn seat_name(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

pub fn clean(text: &str, n: usize) -> String {
    let t = text.split(" [").next().unwrap_or("").trim();
    t.chars().take(n).collect()
}

pub fn bid_symbol(b: &Bid) -> String {
    if b.is_pass {
        return "Pass".into();
    }
    if b.is_double {
        return "X".into();
    }
    if b.is_redouble {
        return "XX".into();
    }
    format!("{}{}", b.level, suit_symbol_text(b.suit.unwrap_or(NOTRUMP)))
}

pub fn suit_symbol_text(s: Suit) -> &'static str {
    ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}", "NT"][s as usize]
}

pub fn card_symbol(c: Card) -> String {
    format!("{}{}", suit_symbol_text(c.suit), rank_to_char(c.rank))
}

pub fn system_call(
    data_dir: &Path,
    sys_dir: &Path,
    system_name: &str,
    seat: Seat,
    hand: Option<&Hand>,
    dealer: Seat,
    vul: Vulnerability,
    auction_before: &[Bid],
) -> (Option<Bid>, String) {
    let Some(hand) = hand else { return (None, String::new()) };
    if hand.cards.is_empty() {
        return (None, String::new());
    }
    let run = || -> Result<Bid, String> {
        let state = parse_auction(seat, dealer, auction_before, vul);
        let system = get_system(sys_dir, system_name);
        nb_top::decide_bid(data_dir, &state, &evaluate_hand(hand), &system, None)
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(Ok(b)) => {
            let why = clean(&b.explanation, 160);
            (Some(b), why)
        }
        _ => (None, String::new()),
    }
}

pub fn auction_facts(
    data_dir: &Path,
    sys_dir: &Path,
    hands: &[Option<Hand>; 4],
    dealer: Seat,
    vul: Vulnerability,
    auction: &[Bid],
    ns_system: &str,
    ew_system: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    for (i, call) in auction.iter().enumerate() {
        let seat = ((dealer as usize + i) % 4) as Seat;
        let name = if seat_is_ns(seat) { ns_system } else { ew_system };
        let (own, why) = system_call(data_dir, sys_dir, name, seat, hands[seat as usize].as_ref(), dealer, vul, &auction[..i]);
        let mut meaning = clean(&call.explanation, 160);
        if meaning.is_empty() {
            if let Some(o) = &own {
                if bid_to_str(o) == bid_to_str(call) {
                    meaning = why.clone();
                }
            }
        }
        let mut line = format!("  call #{}  {}  {}", i + 1, seat_ch(seat), bid_to_str(call));
        if meaning.is_empty() {
            line += "  [no meaning recorded]";
        } else {
            line += &format!("  [means: {meaning}]");
        }
        if let Some(o) = &own {
            if bid_to_str(o) == bid_to_str(call) {
                line += &format!("  [the {name} system's own call here: the same]");
            } else {
                let w = if why.is_empty() { String::new() } else { format!(" ({why})") };
                line += &format!("  [the {name} system's own call here: {}{}]", bid_to_str(o), w);
            }
        }
        out.push(line);
    }
    out
}

pub fn public_call_meanings(auction: &[Bid], dealer: Seat) -> Vec<String> {
    let mut out = Vec::new();
    for (i, call) in auction.iter().enumerate() {
        let m = clean(&call.explanation, 160);
        if !m.is_empty() {
            out.push(format!("  call #{}  {}  {}  means: {}", i + 1, seat_ch(((dealer as usize + i) % 4) as Seat), bid_to_str(call), m));
        }
    }
    out
}

pub fn legal_cards(hand: &[Card], trick_cards: &[Card]) -> Vec<Card> {
    if let Some(first) = trick_cards.first() {
        let follow: Vec<Card> = hand.iter().copied().filter(|c| c.suit == first.suit).collect();
        if !follow.is_empty() {
            return follow;
        }
    }
    hand.to_vec()
}

pub fn legal_calls(auction: &[Bid], dealer: Seat) -> Vec<Bid> {
    if crate::game::auction_over(auction) {
        return vec![];
    }
    let mut v = vec![pass()];
    for b in [double(), redouble()] {
        if call_is_legal(auction, dealer, &b) {
            v.push(b);
        }
    }
    for level in 1..=7 {
        for suit in [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP] {
            let b = level_bid(level, suit);
            if call_is_legal(auction, dealer, &b) {
                v.push(b);
            }
        }
    }
    v
}

fn strs(v: &[String]) -> Value {
    Value::Array(v.iter().map(|s| Value::String(s.clone())).collect())
}

pub fn hint_schema(phase: &str, legal: &[String]) -> Value {
    if phase == "bidding" {
        return json!({"type": "object", "required": ["call", "agree_with_biq", "reason"], "properties": {
            "call": {"type": "string", "enum": strs(legal)},
            "agree_with_biq": {"type": "boolean"},
            "reason": {"type": "string", "maxLength": 240}}});
    }
    json!({"type": "object", "required": ["card", "technique", "reason"], "properties": {
        "card": {"type": "string", "enum": strs(legal)},
        "technique": {"type": "string", "enum": TECHNIQUES},
        "reason": {"type": "string", "maxLength": 240}}})
}

fn pystr(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "None".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => (if *b { "True" } else { "False" }).into(),
        Some(x) => x.to_string(),
    }
}

fn getstr(v: &Value, k: &str) -> String {
    match v.get(k) {
        None => String::new(),
        x => pystr(x),
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub fn hint_check(ans: &Value, biq_choice: &str) -> Vec<String> {
    let mut errs = Vec::new();
    if getstr(ans, "reason").trim().is_empty() {
        errs.push("reason is empty".to_string());
    }
    if let Some(a) = ans.get("agree_with_biq") {
        if !biq_choice.is_empty() {
            let same = ans.get("call").and_then(|c| c.as_str()) == Some(biq_choice);
            if truthy(a) != same {
                errs.push(format!(
                    "agree_with_biq must be {}: the computer's call is {} and your call is {}",
                    if same { "true" } else { "false" },
                    biq_choice,
                    pystr(ans.get("call"))
                ));
            }
        }
    }
    errs
}

pub fn hint_question(phase: &str, seat: Seat, legal: &[String], biq_choice: &str, biq_reason: &str, meanings: &[String]) -> String {
    let sc = seat_ch(seat);
    let mut lines: Vec<String> = vec![format!("FACTS FOR {sc} (everything below is known to {sc} at the table):")];
    let why = |r: &str| if r.is_empty() { String::new() } else { format!(" -- {r}") };
    if phase == "bidding" {
        lines.push(format!("Legal calls now: {}", legal.join(", ")));
        if !meanings.is_empty() {
            lines.push("What the calls so far mean (the alerts shown at the table):".into());
            lines.extend(meanings.iter().cloned());
        }
        if !biq_choice.is_empty() {
            lines.push(format!("The bidding system's own call for {sc}'s hand here (the computer's recommendation): {biq_choice}{}", why(biq_reason)));
        }
        lines.push(String::new());
        lines.push(format!("QUESTION: Which call should {sc} make now?"));
        lines.push(
            "Pick exactly one of the legal calls. Say whether you agree with the computer's recommendation \
             (agree_with_biq is true only if your call is the same as the computer's). Give a reason of at most \
             240 characters that names the hand's HCP or shape and what the auction so far shows."
                .into(),
        );
    } else {
        lines.push(format!("Legal cards now (follow suit if able): {}", legal.join(", ")));
        if !biq_choice.is_empty() {
            lines.push(format!("The computer's own recommended card (from the cards {sc} can see): {biq_choice}{}", why(biq_reason)));
        }
        lines.push(String::new());
        lines.push(format!("QUESTION: Which card should {sc} play now?"));
        lines.push(format!(
            "Pick exactly one of the legal cards and name the technique it serves: {}. Give a reason of at most 240 characters \
             that names the cards or the suit involved. Use only the cards visible in the transcript; do not guess hidden hands.",
            TECHNIQUES.join(", ")
        ));
    }
    lines.join("\n")
}

fn sym_call(s: &str) -> String {
    match bid_from_str(s) {
        Ok(b) => bid_symbol(&b),
        Err(_) => s.to_string(),
    }
}

pub fn render_hint(ans: &Value, phase: &str, biq_choice: &str) -> String {
    let reason = getstr(ans, "reason");
    if phase == "bidding" {
        let call = getstr(ans, "call");
        let shown = match bid_from_str(&call) {
            Ok(b) => bid_symbol(&b),
            Err(_) => call,
        };
        let mut lines = vec![format!("Recommendation: {shown}"), reason.trim().to_string()];
        if ans.get("agree_with_biq").map(truthy).unwrap_or(false) {
            lines.push("This is the computer's own call too.".into());
        } else if !biq_choice.is_empty() {
            lines.push(format!("The computer's own call is {}.", sym_call(biq_choice)));
        }
        return lines.join("\n");
    }
    let card = getstr(ans, "card");
    let shown = match Card::from_str(&card) {
        Some(c) => card_symbol(c),
        None => card,
    };
    format!("Recommendation: {shown}  ({})\n{}", getstr(ans, "technique"), reason.trim())
}

pub fn scope_info(scope: &str) -> (usize, &'static str) {
    match scope {
        "key" => (2, "any"),
        "quick" => (3, "any"),
        "bidding" => (4, "call"),
        "play" => (4, "trick"),
        "hand" => (4, "any"),
        _ => (4, "any"),
    }
}

pub fn analysis_schema(scope: &str, has_closed: bool) -> Value {
    let (mx, _) = scope_info(scope);
    let rooms: Vec<&str> = if has_closed { vec!["open", "closed", "both"] } else { vec!["open"] };
    let point = json!({"type": "object", "required": ["room", "who", "when", "action", "better", "why"],
        "properties": {
            "room": {"type": "string", "enum": rooms},
            "who": {"type": "string", "enum": SEAT_CHARS.chars().map(|c| c.to_string()).collect::<Vec<_>>()},
            "when": {"type": "string", "maxLength": 12},
            "action": {"type": "string", "maxLength": 160},
            "better": {"type": "string", "maxLength": 160},
            "cost": {"type": "string", "maxLength": 200},
            "why": {"type": "string", "maxLength": 200}}});
    let mut props = Map::new();
    let mut req: Vec<&str> = vec![];
    if has_closed {
        props.insert("verdict".into(), json!({"type": "string", "enum": VERDICTS}));
        req.push("verdict");
    }
    props.insert("key_points".into(), json!({"type": "array", "minItems": 1, "maxItems": mx, "items": point}));
    props.insert("takeaway".into(), json!({"type": "string", "maxLength": 200}));
    req.push("key_points");
    req.push("takeaway");
    json!({"type": "object", "required": req, "properties": Value::Object(props)})
}

enum When {
    Call(String),
    Trick(String),
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

fn parse_when(s: &str) -> Option<When> {
    if let Some(n) = s.strip_prefix("call #") {
        if all_digits(n) {
            return Some(When::Call(n.to_string()));
        }
    }
    if let Some(n) = s.strip_prefix("trick ") {
        if all_digits(n) {
            return Some(When::Trick(n.to_string()));
        }
    }
    None
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];

fn seat_idx(c: char) -> usize {
    SEAT_CHARS.find(c.to_ascii_uppercase()).unwrap_or(0)
}

pub fn role_of(seat: char, declarer: char) -> &'static str {
    let (s, d) = (seat_idx(seat), seat_idx(declarer));
    if s == d {
        "declarer"
    } else if s == (d + 2) % 4 {
        "dummy"
    } else {
        "defender"
    }
}

pub fn seat_role_text(seat: char, declarer: char) -> String {
    let name = SEAT_WORDS[seat_idx(seat)];
    match role_of(seat, declarer) {
        "defender" => format!("{name} (defender)"),
        r => format!("{r} ({name})"),
    }
}

pub fn roles_line(label: &str, declarer: char) -> String {
    let d = seat_idx(declarer);
    let dm = (d + 2) % 4;
    let ds: Vec<usize> = (0..4).filter(|c| *c != d && *c != dm).collect();
    let ch = |i: usize| SEAT_CHARS.as_bytes()[i] as char;
    let (dside, xside) = if d % 2 == 0 { ("North-South", "East-West") } else { ("East-West", "North-South") };
    format!(
        "  {label}: declarer is {} ({}), dummy is {} ({}); the two defenders are {} ({}) and {} ({}). \
         The declaring side is {dside}, the defending side is {xside}.",
        SEAT_WORDS[d],
        ch(d),
        SEAT_WORDS[dm],
        ch(dm),
        SEAT_WORDS[ds[0]],
        ch(ds[0]),
        SEAT_WORDS[ds[1]],
        ch(ds[1])
    )
}

pub fn roles_text(rooms: &[(&str, Option<char>)]) -> String {
    let lines: Vec<String> = rooms.iter().filter_map(|(lb, d)| d.map(|d| roles_line(lb, d))).collect();
    if lines.is_empty() {
        return String::new();
    }
    format!(
        "ROLES (fixed by the contract; a card played from dummy is played by dummy, never by a defender):\n{}\n\n",
        lines.join("\n")
    )
}

pub fn cost_text(n: i64) -> String {
    match n {
        0 => "cost 0".into(),
        1 => "cost 1 trick".into(),
        n => format!("cost {n} tricks"),
    }
}

pub fn dd_fact_line(label: &str, trick: i64, seat: char, card: &str, lost: i64, best: &str, declarer: Option<char>) -> String {
    let who = match declarer {
        Some(d) => seat_role_text(seat, d),
        None => seat.to_string(),
    };
    format!("  {label}: trick {trick}, {who} plays {card}, {} (DD-best there: {best})", cost_text(lost))
}

const ROLES: [&str; 3] = ["dummy", "declarer", "defender"];
const ACT_VERBS: &[&str] = &[
    "play", "played", "plays", "led", "lead", "return", "returned", "returns", "card", "discard", "discarded", "discards", "ruff",
    "ruffed", "ruffs", "switch", "switched", "duck", "ducked", "won", "bid", "call", "called",
];
const POSS_VERBS: &[&str] = &["play", "lead", "return", "card", "discard", "switch", "duck", "ruff"];

fn role_words(text: &str, possessive_only: bool) -> Vec<&'static str> {
    let low = text.to_lowercase();
    let words: Vec<&str> = low.split(|c: char| !(c.is_ascii_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    for k in 0..words.len().saturating_sub(1) {
        let (w, nxt) = (words[k], words[k + 1]);
        for r in ROLES {
            if w == format!("{r}'s") || w == format!("{r}s'") {
                let verbs = if possessive_only { POSS_VERBS } else { ACT_VERBS };
                if verbs.contains(&nxt) {
                    out.push(r);
                }
            } else if w == r && !possessive_only && ACT_VERBS.contains(&nxt) {
                out.push(r);
            }
        }
    }
    if !possessive_only {
        for r in ROLES {
            if low.contains(&format!("({r})")) {
                out.push(r);
            }
        }
    }
    let mut seen: Vec<&'static str> = Vec::new();
    for r in out {
        if !seen.contains(&r) {
            seen.push(r);
        }
    }
    seen
}

fn role_errors(i: usize, p: &Value, declarers: &[(String, char)]) -> Vec<String> {
    let who: String = getstr(p, "who").trim().to_uppercase().chars().take(1).collect();
    let Some(wc) = who.chars().next().filter(|c| SEAT_CHARS.contains(*c)) else {
        return vec![];
    };
    if declarers.is_empty() {
        return vec![];
    }
    let room = getstr(p, "room").trim().to_lowercase();
    let known = declarers.iter().any(|(r, _)| *r == room);
    let mut roles: Vec<&str> = declarers.iter().filter(|(r, _)| !known || *r == room).map(|(_, d)| role_of(wc, *d)).collect();
    roles.sort();
    roles.dedup();
    let mut errs = Vec::new();
    for (key, poss) in [("action", false), ("better", true), ("why", true)] {
        for w in role_words(&getstr(p, key), poss) {
            if !roles.contains(&w) {
                errs.push(format!(
                    "key_points[{i}].{key} calls seat {who} a {w}, but {who} is the {}{} (see the ROLES lines): use the role given there",
                    roles.join(" or "),
                    if known { " in that room" } else { "" }
                ));
            }
        }
    }
    errs
}

fn actor_of(action: &str) -> Option<char> {
    let cs: Vec<char> = action.chars().collect();
    let first = *cs.first()?;
    if !"NESWnesw".contains(first) {
        return None;
    }
    if cs.get(1).map(|c| is_word(*c)).unwrap_or(false) {
        return None;
    }
    let mut i = 1;
    while i < cs.len() && cs[i].is_whitespace() {
        i += 1;
    }
    if i == 1 {
        return None;
    }
    let rest: String = cs[i..].iter().collect();
    for w in ["played", "led", "bid", "called", "discarded", "ruffed"] {
        if let Some(after) = rest.strip_prefix(w) {
            if !after.chars().next().map(is_word).unwrap_or(false) {
                return Some(first);
            }
        }
    }
    None
}

fn norm_card(suit: char, rank: &str) -> String {
    format!("{}{}", suit.to_ascii_uppercase(), if rank == "10" { "T".to_string() } else { rank.to_ascii_uppercase() })
}

fn find_cards(text: &str) -> Vec<String> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let behind_ok = i == 0 || !cs[i - 1].is_ascii_alphanumeric();
        if behind_ok && "SHDCshdc".contains(c) {
            let mut j = i + 1;
            if j < cs.len() && cs[j].is_whitespace() {
                j += 1;
            }
            let mut rank: Option<(String, usize)> = None;
            if j + 1 < cs.len() && cs[j] == '1' && cs[j + 1] == '0' {
                rank = Some(("10".into(), j + 2));
            } else if j < cs.len() && "AKQJTakqjt23456789".contains(cs[j]) {
                rank = Some((cs[j].to_string(), j + 1));
            }
            if let Some((r, end)) = rank {
                if end >= cs.len() || !cs[end].is_ascii_alphanumeric() {
                    out.push(norm_card(c, &r));
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

pub type LostIndex = Vec<(String, Vec<(i64, String, String, i64)>)>;

pub fn analysis_check(
    scope: &str,
    n_calls: i64,
    max_tricks: i64,
    verdict: &str,
    lost: Option<&LostIndex>,
    declarers: &[(String, char)],
    ans: &Value,
) -> Vec<String> {
    let kind = scope_info(scope).1;
    let mut errs = Vec::new();
    if !verdict.is_empty() && ans.get("verdict").and_then(|v| v.as_str()) != Some(verdict) {
        errs.push(format!("verdict must be '{verdict}': the scores decide it"));
    }
    let empty = vec![];
    let kps = ans.get("key_points").and_then(|v| v.as_array()).unwrap_or(&empty);
    for (i, p) in kps.iter().enumerate() {
        let when_s = getstr(p, "when");
        let Some(m) = parse_when(when_s.trim()) else {
            errs.push(format!("key_points[{i}].when must look like 'call #3' or 'trick 7'"));
            continue;
        };
        let (call_n, trick_n) = match &m {
            When::Call(n) => (Some(n.as_str()), None),
            When::Trick(n) => (None, Some(n.as_str())),
        };
        if let Some(n) = call_n {
            let v: i64 = n.parse().unwrap_or(i64::MAX);
            if !(1 <= v && v <= n_calls) {
                errs.push(format!("key_points[{i}].when: there is no call #{n} (the auction has {n_calls} calls)"));
            }
        }
        if let Some(n) = trick_n {
            let v: i64 = n.parse().unwrap_or(i64::MAX);
            if !(1 <= v && v <= max_tricks) {
                errs.push(format!("key_points[{i}].when: there is no trick {n}"));
            }
        }
        if kind == "call" && call_n.is_none() {
            errs.push(format!("key_points[{i}].when must be a call (call #N): this question is about the bidding"));
        }
        if kind == "trick" && trick_n.is_none() {
            errs.push(format!("key_points[{i}].when must be a trick (trick N): this question is about the play"));
        }
        let card_pt = lost.is_some() && trick_n.is_some();
        for k in ["action", "better", "cost", "why"] {
            if k == "cost" && card_pt {
                continue;
            }
            if getstr(p, k).trim().is_empty() {
                errs.push(format!("key_points[{i}].{k} is empty"));
            }
        }
        if let (Some(lost), Some(tn)) = (lost, trick_n) {
            if !getstr(p, "cost").to_lowercase().contains("no measurable cost") {
                let room = getstr(p, "room").trim().to_lowercase();
                let rooms: Vec<&(String, Vec<(i64, String, String, i64)>)> = if lost.iter().any(|(r, _)| *r == room) {
                    lost.iter().filter(|(r, _)| *r == room).collect()
                } else {
                    lost.iter().collect()
                };
                let cards = find_cards(&getstr(p, "action"));
                let trick: i64 = tn.parse().unwrap_or(i64::MAX);
                let hit = rooms.iter().any(|(_, l)| l.iter().any(|(t, _s, c, _n)| *t == trick && cards.contains(c)));
                if !hit {
                    let listed: Vec<String> = rooms
                        .iter()
                        .flat_map(|(r, l)| l.iter().map(move |(t, se, c, _n)| format!("{r} trick {t} {se} {c}")))
                        .collect();
                    let listed = if listed.is_empty() { "none: every card was double-dummy optimal".to_string() } else { listed.join("; ") };
                    errs.push(format!(
                        "key_points[{i}]: the double-dummy facts list no lost trick for that card at trick {trick} (they list: {listed}). \
                         Use a listed card, or set cost to 'no measurable cost'"
                    ));
                }
            }
        }
        let who: String = getstr(p, "who").trim().to_uppercase().chars().take(1).collect();
        if let Some(a) = actor_of(getstr(p, "action").trim()) {
            if !who.is_empty() && a.to_ascii_uppercase().to_string() != who {
                errs.push(format!(
                    "key_points[{i}].who is {who} but the action says {} played: who must be the seat that acted",
                    a.to_ascii_uppercase()
                ));
            }
        }
        errs.extend(role_errors(i, p, declarers));
    }
    errs
}

fn scope_task(scope: &str) -> &'static str {
    match scope {
        "key" => "KEY POINTS: name the ONE or TWO decisions on this board that decide the result (a call, the opening lead, \
declarer's line, a defensive switch, an entry, a hold-up). If only one really matters, give one.",
        "quick" => "Name the one to three most important differences or mistakes: the biggest bidding one, the biggest \
card-play one, and what the human should take away.",
        "bidding" => "Look ONLY at the bidding. Name one to four calls that decided the result or were wrong in the \
system, and what should have been called. Every 'when' is 'call #N'.",
        "play" => "Look ONLY at the card play (take the contracts as given). Name one to four plays or leads that \
decided the result, and the better card. Every 'when' is 'trick N'.",
        _ => "Name the one to four most important decisions in the auction and the play, each with the better \
alternative.",
    }
}

pub fn lost_index(rooms: &[(&str, Option<&[crate::play::dd_cards::Lost]>)]) -> LostIndex {
    rooms
        .iter()
        .filter_map(|(r, l)| {
            l.map(|lst| (r.to_string(), lst.iter().map(|d| (d.trick as i64, seat_ch(d.seat).to_string(), d.card.to_str(), d.lost as i64)).collect()))
        })
        .collect()
}

pub fn room_verdict(open_ns: i64, closed_ns: i64) -> &'static str {
    if open_ns == closed_ns || crate::scoring::diff_to_imps((open_ns - closed_ns).abs()) == 0 {
        return "both rooms equal";
    }
    if open_ns > closed_ns { "open room better" } else { "closed room better" }
}

pub fn analysis_question(scope: &str, has_closed: bool, verdict: &str) -> String {
    let mx = scope_info(scope).0;
    let mut lines: Vec<String> = vec![format!("QUESTION: {}", scope_task(scope))];
    if has_closed && !verdict.is_empty() {
        lines.push(format!(
            "First give the verdict. It is fixed by the scores above (for North-South): '{verdict}'. Give exactly \
             that verdict, and let the key points explain it."
        ));
    } else if has_closed {
        lines.push(
            "First give a verdict: 'both rooms equal', 'open room better' or 'closed room better', \
             judged by the scores / IMP swing given above (equal scores = both rooms equal)."
                .into(),
        );
    }
    lines.push(format!(
        "Then give key_points (at most {mx}). Each key point has: room (open, closed or both), who (the seat \
         letter N, E, S or W), when ('call #N' counting calls from the dealer, or 'trick N'), action (what \
         was done, with the actual card or call), better (the better call or card), cost (for a card, \
         write 'per solver': the program shows the solver's own number of tricks; for a call, cite the score \
         / IMP figures; say 'no measurable cost' only if the facts list no loss for that card), why (the \
         reason, at most 200 characters)."
    ));
    lines.push(
        "Name every seat by the role the ROLES lines give it (declarer, dummy or defender); a card played \
         from dummy is dummy's play, never a defender's."
            .into(),
    );
    lines.push(
        "Base every key point on the facts above; a card the double-dummy facts do not list lost nothing, \
         so never call it a mistake. Finally give a takeaway of one sentence for the human player."
            .into(),
    );
    lines.join("\n")
}

#[allow(clippy::too_many_arguments)]
pub fn hand_analysis_prompt(
    systems_text: &str,
    signals_text: &str,
    human_desc: &str,
    comparison_note: &str,
    instr_open: &str,
    instr_closed: &str,
    facts_text: &str,
    hand_text: &str,
    has_closed: bool,
    verdict: &str,
    roles_text: &str,
) -> String {
    let mut s = String::new();
    s += "You are a bridge teacher reviewing one finished deal. Every hand is visible: use full hindsight.\n\n";
    s += &format!("SYSTEMS: {systems_text}\n");
    s += signals_text;
    s += &format!("The human player(s) at the open room: {human_desc}.");
    s += comparison_note;
    s += "\n\n";
    s += roles_text;
    s += "INSTRUMENTATION \u{2014} OPEN ROOM (the computer's reads of counting, losers, entries, finesses, squeeze, signals; they are facts):\n";
    s += &format!("{}\n\n", if instr_open.is_empty() { "(unavailable)" } else { instr_open });
    if !instr_closed.is_empty() {
        s += &format!("INSTRUMENTATION \u{2014} CLOSED ROOM (the computer's reads):\n{instr_closed}\n\n");
    }
    s += facts_text;
    s += &format!("BDL (auction, play, double-dummy facts and scores):\n{hand_text}\n");
    s += &analysis_question("hand", has_closed, verdict);
    s
}

pub fn solver_cost(p: &Value, lost: Option<&LostIndex>) -> Option<i64> {
    let lost = lost?;
    let When::Trick(n) = parse_when(getstr(p, "when").trim())? else {
        return None;
    };
    let trick: i64 = n.parse().unwrap_or(i64::MAX);
    let room = getstr(p, "room").trim().to_lowercase();
    let known = lost.iter().any(|(r, _)| *r == room);
    let cards = find_cards(&getstr(p, "action"));
    for (r, l) in lost {
        if known && *r != room {
            continue;
        }
        for (t, _s, c, n) in l {
            if *t == trick && cards.contains(c) {
                return Some(*n);
            }
        }
    }
    Some(0)
}

pub fn render_analysis(ans: &Value, lost: Option<&LostIndex>) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(v) = ans.get("verdict") {
        if truthy(v) {
            out.push(format!("Verdict: {}", pystr(Some(v))));
        }
    }
    let empty = vec![];
    for (i, p) in ans.get("key_points").and_then(|v| v.as_array()).unwrap_or(&empty).iter().enumerate() {
        out.push(format!(
            "{}. {}, {} ({} room)\n   Played: {}\n   Better: {}\n   Cost: {}\n   Why: {}",
            i + 1,
            getstr(p, "who"),
            getstr(p, "when"),
            getstr(p, "room"),
            getstr(p, "action").trim(),
            getstr(p, "better").trim(),
            match solver_cost(p, lost) {
                Some(n) => format!("{n} trick{} (double-dummy solver)", if n == 1 { "" } else { "s" }),
                None => getstr(p, "cost").trim().to_string(),
            },
            getstr(p, "why").trim()
        ));
    }
    if let Some(t) = ans.get("takeaway") {
        if truthy(t) {
            out.push(format!("Takeaway: {}", pystr(Some(t)).trim()));
        }
    }
    out.join("\n")
}

pub fn validate(value: &Value, schema: &Value, path: &str) -> Vec<String> {
    let mut errs = Vec::new();
    let t = schema.get("type").and_then(|t| t.as_str());
    if let Some(t) = t {
        let ok = match t {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            _ => true,
        };
        if !ok {
            return vec![format!("{path} should be {t}")];
        }
    }
    if let Some(e) = schema.get("enum").and_then(|e| e.as_array()) {
        if !e.contains(value) {
            let list: Vec<String> = e.iter().map(|x| pystr(Some(x))).collect();
            errs.push(format!("{path} must be one of {}", list.join(", ")));
        }
    }
    if t == Some("string") {
        if let (Some(m), Some(s)) = (schema.get("maxLength").and_then(|m| m.as_u64()), value.as_str()) {
            if s.chars().count() as u64 > m {
                errs.push(format!("{path} is longer than {m} characters"));
            }
        }
    }
    if t == Some("object") {
        let obj = value.as_object().unwrap();
        if let Some(r) = schema.get("required").and_then(|r| r.as_array()) {
            for k in r.iter().filter_map(|k| k.as_str()) {
                if !obj.contains_key(k) {
                    errs.push(format!("{path} is missing {k}"));
                }
            }
        }
        if let Some(props) = schema.get("properties").and_then(|p| p.as_object()) {
            for (k, sub) in props {
                if let Some(v) = obj.get(k) {
                    errs.extend(validate(v, sub, &format!("{path}.{k}")));
                }
            }
        }
    }
    if t == Some("array") {
        let arr = value.as_array().unwrap();
        if let Some(m) = schema.get("minItems").and_then(|m| m.as_u64()) {
            if (arr.len() as u64) < m {
                errs.push(format!("{path} needs at least {m} items"));
            }
        }
        if let Some(m) = schema.get("maxItems").and_then(|m| m.as_u64()) {
            if arr.len() as u64 > m {
                errs.push(format!("{path} has more than {m} items"));
            }
        }
        let item = schema.get("items").cloned().unwrap_or_else(|| json!({}));
        for (i, v) in arr.iter().enumerate() {
            errs.extend(validate(v, &item, &format!("{path}[{i}]")));
        }
    }
    errs
}

fn vul_name(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "None",
        Vulnerability::NS => "N/S",
        Vulnerability::EW => "E/W",
        Vulnerability::Both => "Both",
    }
}

fn suit_str(h: Option<&Hand>, suit: Suit) -> String {
    let Some(h) = h else { return "?".into() };
    let mut cards: Vec<Card> = h.cards.iter().copied().filter(|c| c.suit == suit).collect();
    if cards.is_empty() {
        return "-".into();
    }
    cards.sort_by_key(|c| c.rank);
    cards.iter().map(|c| rank_to_char(c.rank).to_string()).collect::<Vec<_>>().join(" ")
}

fn bid_bdl(b: &Bid) -> String {
    if b.is_pass {
        return "p".into();
    }
    if b.is_double {
        return "X".into();
    }
    if b.is_redouble {
        return "XX".into();
    }
    let sc = match b.suit {
        Some(s) if s != NOTRUMP => suit_to_char(s).to_ascii_lowercase().to_string(),
        _ => "nt".to_string(),
    };
    format!("{}{}", b.level, sc)
}

fn cards_block(m: &[Option<&Hand>; 4]) -> Vec<String> {
    let (n, e, s, w) = (m[0], m[1], m[2], m[3]);
    let suits = [SPADES, HEARTS, DIAMONDS, CLUBS];
    let mut l = Vec::new();
    for (k, su) in suits.iter().enumerate() {
        let tag = if k == 0 { "Cards        " } else { "             " };
        l.push(format!("{tag}:                  {} ", suit_str(n, *su)));
    }
    for su in suits {
        l.push(format!("             :   {:<20}          {} ", suit_str(w, su), suit_str(e, su)));
    }
    for su in suits {
        l.push(format!("             :                  {} ", suit_str(s, su)));
    }
    l
}

fn bidding_block(auction: &[Bid], dealer: Seat) -> Vec<String> {
    if auction.is_empty() {
        return vec![];
    }
    let mut lines = vec!["Bids         :   N    E    S    W".to_string()];
    let mut row: Vec<String> = vec!["-".into(); 4];
    let mut col = dealer as usize;
    let fmt = |row: &[String]| format!("             :   {}", row.iter().map(|c| format!("{c:<4}")).collect::<Vec<_>>().join("    ").trim_end());
    for b in auction {
        row[col] = bid_bdl(b);
        col += 1;
        if col >= 4 {
            lines.push(fmt(&row));
            row = vec!["-".into(); 4];
            col = 0;
        }
    }
    if row.iter().any(|c| c != "-") {
        lines.push(fmt(&row));
    }
    lines
}

fn suit_lower(s: Suit) -> String {
    if s == NOTRUMP { "nt".into() } else { suit_to_char(s).to_ascii_lowercase().to_string() }
}

fn tricks_block(tricks: &[Trick], contract: Option<&Contract>) -> Vec<String> {
    let Some(contract) = contract else { return vec![] };
    if tricks.is_empty() {
        return vec![];
    }
    let decl_ns = seat_is_ns(contract.declarer);
    let mut lines = Vec::new();
    for (i, t) in tricks.iter().enumerate() {
        let declarer_won = t.winner.map(|w| seat_is_ns(w) == decl_ns).unwrap_or(false);
        let mut strs = Vec::new();
        for (j, c) in t.cards.iter().enumerate() {
            let mut s = format!("{}{}", suit_lower(c.suit), rank_to_char(c.rank));
            let seat = ((t.leader as usize + j) % 4) as Seat;
            if t.winner == Some(seat) {
                s.push(if declarer_won { '+' } else { '-' });
            }
            strs.push(format!("{s:<4}"));
        }
        let mut winning_suit = t.cards[0].suit;
        if let Some(w) = t.winner {
            let idx = (w as usize + 4 - t.leader as usize) % 4;
            if idx < t.cards.len() {
                winning_suit = t.cards[idx].suit;
            }
        }
        let ind = if winning_suit == NOTRUMP { "" } else { ["S", "H", "D", "C"][winning_suit as usize] };
        let spacing = if declarer_won { "     " } else { "         " };
        let prefix = if i == 0 { "Tricks       : " } else { "             : " };
        lines.push(format!("{prefix}{:2}  {}    {}{}{} ", i + 1, seat_ch(t.leader), strs.join(" "), spacing, ind));
    }
    lines
}

#[derive(Clone, Debug, Default)]
pub struct SnapOpts {
    pub viewer: Option<Seat>,
    pub phase: Option<String>,
    pub dummy_visible: bool,
    pub contract: Option<Contract>,
    pub result_summary: Option<String>,
    pub deal_id: String,
    pub current_seat: Option<Seat>,
    pub include_footer: bool,
}

pub fn bdl_snapshot(board: &BoardState, original: Option<&[Vec<Card>; 4]>, o: &SnapOpts) -> String {
    let contract = o.contract.or(board.contract);
    let orig_hands: Option<[Option<Hand>; 4]> = original.map(|h| [0, 1, 2, 3].map(|s: usize| Some(Hand { cards: h[s].clone() })));
    let hands_for_cards: &[Option<Hand>; 4] = match &orig_hands {
        Some(h) => h,
        None => &board.hands,
    };
    let viewer_on_declaring_side = match (o.viewer, &contract) {
        (Some(v), Some(c)) => v == c.declarer || v == seat_partner(c.declarer),
        _ => false,
    };
    let mut masked: [Option<&Hand>; 4] = [None; 4];
    for s in 0..4usize {
        let h = hands_for_cards[s].as_ref();
        masked[s] = match o.viewer {
            None => h,
            Some(v) => {
                let mut show = s as Seat == v;
                if let Some(c) = &contract {
                    if !show && o.dummy_visible && s as Seat == seat_partner(c.declarer) {
                        show = true;
                    }
                    if !show && o.dummy_visible && viewer_on_declaring_side && s as Seat == c.declarer {
                        show = true;
                    }
                }
                if show { h } else { None }
            }
        };
    }
    let mut out: Vec<String> = Vec::new();
    out.push("DOCTYPE: BDL 17.1 (live snapshot)".into());
    out.push(String::new());
    if !o.deal_id.is_empty() {
        out.push(format!("Deal         :   {}", o.deal_id));
    }
    out.push(format!("Deal-text    :   Board #{}", board.board_number));
    out.push(format!("Dealer       :   {}", seat_name(board.dealer)));
    out.push(format!("Vuln         :   {}  ", vul_name(board.vul())));
    if o.viewer.is_none() {
        let parts: Vec<String> = (0..4).map(|s| hands_for_cards[s].as_ref().map(|h| h.to_pbn()).unwrap_or_else(|| "-".into())).collect();
        if parts.iter().any(|p| !p.is_empty() && p != "-") {
            out.push(format!("# PBN (paste into bcalc Distribution): N:{}", parts.join(" ")));
        }
    }
    out.extend(cards_block(&masked));
    out.push(String::new());
    if !board.auction.is_empty() {
        out.extend(bidding_block(&board.auction, board.dealer));
        out.push(String::new());
    }
    if let Some(c) = &contract {
        let dbl = if c.redoubled { "xx" } else if c.doubled { "x" } else { "" };
        out.push(format!("Contract     :  {}{}{}   {}", c.level, suit_lower(c.suit), dbl, seat_name(c.declarer)));
        out.push(format!("Trick-prep   : {} ", seat_ch(seat_next(c.declarer))));
        out.push(String::new());
    }
    if !board.tricks.is_empty() {
        let tb = tricks_block(&board.tricks, contract.as_ref());
        if !tb.is_empty() {
            out.extend(tb);
            out.push(String::new());
        }
    }
    let ct = board.current_trick.as_ref();
    let hand_finished = o.phase.as_deref() == Some("finished") || board.tricks.len() >= 13;
    if let Some(ct) = ct {
        if !ct.cards.is_empty() && !hand_finished && ct.cards.len() < 4 {
            let partial: Vec<String> = ct
                .cards
                .iter()
                .enumerate()
                .map(|(j, c)| format!("{}:{}{}", seat_ch(((ct.leader as usize + j) % 4) as Seat), suit_lower(c.suit), rank_to_char(c.rank)))
                .collect();
            out.push(format!("Current trick: {} (incomplete)", partial.join(" ")));
            out.push(String::new());
        }
    }
    if o.include_footer {
        let mut f: Vec<String> = Vec::new();
        if let Some(v) = o.viewer {
            let partner = seat_partner(v);
            f.push(format!("Viewer: {}. Partner: {}. LHO: {}. RHO: {}.", seat_ch(v), seat_ch(partner), seat_ch(seat_next(v)), seat_ch(seat_next(partner))));
            if let Some(h) = hands_for_cards[v as usize].as_ref() {
                f.push(format!("Viewer HCP: {}", h.hcp()));
            }
        }
        if let Some(ph) = o.phase.as_deref() {
            if ph == "finished" {
                f.push("Phase: hand finished (full diagram above).".into());
            } else if ph == "bidding" {
                let cur = o.current_seat.unwrap_or(((board.dealer as usize + board.auction.len()) % 4) as Seat);
                f.push(format!("Phase: bidding. {} to bid next.", seat_ch(cur)));
            } else if ph == "play" {
                let cur = o.current_seat.or_else(|| ct.map(|t| ((t.leader as usize + t.cards.len()) % 4) as Seat));
                match cur {
                    Some(c) => f.push(format!("Phase: play. {} to play next.", seat_ch(c))),
                    None => f.push("Phase: play.".into()),
                }
            }
        }
        if let Some(r) = &o.result_summary {
            if !r.is_empty() {
                f.push(r.clone());
            }
        }
        if !f.is_empty() {
            out.push("---".into());
            out.extend(f);
        }
    }
    out.join("\n")
}

pub fn system_summary(s: &BiddingSystem) -> String {
    if s.strong_open_call == "1C" {
        return format!(
            "strong-club: 1\u{2663} = {}+ any shape; 1\u{2666} = {}-{} (catch-all); 1\u{2665}/1\u{2660} = {}-{} with 5+ in the suit; 1NT = {}-{} balanced; \
             2\u{2663} = {}-{} with 6+ clubs; 2\u{2666} = Precision three-suiter ({}); 2\u{2665}/2\u{2660} = weak two; 1\u{2663}-1\u{2666} = 0-7 negative; positive \
             responses 8+ HCP; RKC = {}",
            s.strong_open_min_hcp, s.one_diamond_min_hcp, s.one_diamond_max_hcp, s.precision_two_clubs_min_hcp, s.one_nt_max_hcp, s.one_nt_min_hcp,
            s.one_nt_max_hcp, s.precision_two_clubs_min_hcp, s.precision_two_clubs_max_hcp, s.precision_two_diamonds_shape, s.rkc_variant
        );
    }
    format!(
        "5-card majors; strong 1NT {}-{} balanced; 2NT {}-{} balanced; 2\u{2663} Stayman; Jacoby transfers; weak 2\u{2666}/2\u{2665}/2\u{2660} ({}-{}); \
         strong 2\u{2663} = {}+ HCP; 2/1 \u{2265} {}; Blackwood 4NT for aces; negative doubles through 2\u{2660}; standard takeout doubles; RKC = {}",
        s.one_nt_min_hcp, s.one_nt_max_hcp, s.two_nt_min_hcp, s.two_nt_max_hcp, s.weak_two_min_hcp, s.weak_two_max_hcp, s.strong_open_min_hcp,
        s.two_over_one_min_hcp, s.rkc_variant
    )
}

pub fn hint_prompt(phase: &str, seat: Seat, state_text: &str, question: &str, ns: Option<&BiddingSystem>, ew: Option<&BiddingSystem>, signals: &str) -> String {
    let action = if phase == "bidding" { "bid" } else { "card to play" };
    let mut system_clause = String::new();
    if phase == "bidding" {
        if let (Some(ns), Some(ew)) = (ns, ew) {
            let ns_text = system_summary(ns);
            let ew_text = system_summary(ew);
            let pretty = |s: &BiddingSystem| if s.description.is_empty() { s.name.clone() } else { s.description.clone() };
            if ns.name == ew.name {
                system_clause = format!(
                    " The table is playing strict **{}** at BOTH pairs. Apply only this system's bid meanings \u{2014} {}. Do NOT mix in conventions from any other system.",
                    pretty(ns),
                    ns_text
                );
            } else {
                system_clause = format!(
                    "\n\nSYSTEMS IN USE (different per pair \u{2014} interpret each side's bids ONLY through the matching system):\n  \u{2022} NS plays **{}** \u{2014} {}\n  \u{2022} EW plays **{}** \u{2014} {}\nWhen commenting on an NS call, apply ONLY NS's system. When commenting on an EW call, apply ONLY EW's system. Never describe a bid using the other pair's conventions.",
                    pretty(ns),
                    ns_text,
                    pretty(ew),
                    ew_text
                );
            }
        }
    }
    let signal_clause = if phase == "play" && !signals.is_empty() { format!("\n\n{signals}") } else { String::new() };
    format!(
        "You are a bridge teacher advising {} on the next {}.{}{}\n\nRead seat letters straight off the N/E/S/W column headers in the Bids block and the leader/winner markers in the Tricks block; do not infer seats from order alone. '?' means a hand this seat cannot see.\n\nBDL:\n{}\n\n{}",
        seat_ch(seat),
        action,
        system_clause,
        signal_clause,
        state_text,
        question
    )
}
