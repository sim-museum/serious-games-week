// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::Fun;
use crate::bidder_base::{AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{seat_partner, suit_to_char, Bid, Seat, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::ovcell::OvCell;

pub static ENABLED: OvCell<bool> = OvCell::new(|| std::env::var("BIQ_REASON_TEXT").map(|v| v != "0").unwrap_or(true));

pub const ORDER: [Suit; 4] = [SPADES, HEARTS, DIAMONDS, CLUBS];

pub fn _word(s: Suit) -> Result<&'static str, String> {
    match s {
        SPADES => Ok("spades"),
        HEARTS => Ok("hearts"),
        DIAMONDS => Ok("diamonds"),
        CLUBS => Ok("clubs"),
        NOTRUMP => Ok("notrump"),
        _ => Err("KeyError".into()),
    }
}

pub fn _one(s: Suit) -> Option<&'static str> {
    match s {
        SPADES => Some("spade"),
        HEARTS => Some("heart"),
        DIAMONDS => Some("diamond"),
        CLUBS => Some("club"),
        _ => None,
    }
}

pub fn call(b: &Bid) -> Result<String, String> {
    if b.is_pass {
        return Ok("Pass".into());
    }
    if b.is_double {
        return Ok("Double".into());
    }
    if b.is_redouble {
        return Ok("Redouble".into());
    }
    let Some(s) = b.suit else { return Err("AttributeError: 'NoneType' object has no attribute 'to_char'".into()) };
    Ok(format!("{}{}", b.level, if s == NOTRUMP { "NT".to_string() } else { suit_to_char(s).to_string() }))
}

pub fn _short(b: &Bid) -> Result<String, String> {
    if b.is_double {
        return Ok("double".into());
    }
    if b.is_redouble {
        return Ok("redouble".into());
    }
    call(b)
}

pub fn _n(k: i64) -> String {
    match k {
        1 => "one".into(),
        2 => "two".into(),
        3 => "three".into(),
        4 => "four".into(),
        5 => "five".into(),
        6 => "six".into(),
        7 => "seven".into(),
        8 => "eight".into(),
        9 => "nine".into(),
        10 => "ten".into(),
        _ => k.to_string(),
    }
}

pub fn _cards(k: i64, s: Suit) -> Result<String, String> {
    if k == 0 {
        return Ok(format!("no {}", _word(s)?));
    }
    let w = if k == 1 { _one(s).map(Ok).unwrap_or_else(|| _word(s))? } else { _word(s)? };
    Ok(format!("{} {}", _n(k), w))
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn _suits_in_text(text: &str) -> Option<Suit> {
    let cs: Vec<char> = text.chars().collect();
    for (i, &c) in cs.iter().enumerate() {
        let suit = match c {
            'S' => SPADES,
            'H' => HEARTS,
            'D' => DIAMONDS,
            'C' => CLUBS,
            _ => continue,
        };
        let before = i == 0 || !is_word(cs[i - 1]);
        let after = i + 1 == cs.len() || !is_word(cs[i + 1]);
        if before && after {
            return Some(suit);
        }
    }
    None
}

pub fn _game_level(s: Option<Suit>) -> i64 {
    match s {
        Some(NOTRUMP) => 3,
        Some(HEARTS) | Some(SPADES) => 4,
        _ => 5,
    }
}

pub struct _Ctx {
    pub st: AuctionState,
    pub e: HandEval,
    pub sys: BiddingSystem,
    pub me: Seat,
    pub pd: Seat,
    pub bids: Vec<(Seat, Bid)>,
    pub ours: [Seat; 2],
    pub last: Option<(Seat, Bid)>,
    pub p_idx: Option<usize>,
    pub p_last: Option<Bid>,
    pub ends: bool,
    pub contract: Option<usize>,
    pub ranges: Option<(i64, i64)>,
}

impl _Ctx {
    pub fn new(state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> _Ctx {
        let me = state.seat;
        let pd = seat_partner(state.seat);
        let bids = state.bids.clone();
        let last = state.last_non_pass.clone();
        let p_idx = (0..bids.len()).rev().find(|&i| bids[i].0 == pd && !bids[i].1.is_pass);
        let p_last = p_idx.map(|i| bids[i].1.clone());
        let ends = state.consecutive_passes == 2 && last.is_some();
        let mut contract = None;
        for (i, (_, b)) in bids.iter().enumerate() {
            if b.suit.is_some() && !b.is_pass {
                contract = Some(i);
            }
        }
        _Ctx { st: state.clone(), e: e.clone(), sys: system.clone(), me, pd, bids, ours: [me, pd], last, p_idx, p_last, ends, contract, ranges: None }
    }

    pub fn is_ours(&self, s: Seat) -> bool {
        self.ours.contains(&s)
    }

    pub fn p_suit(&self) -> Option<Suit> {
        let strong = self.sys.strong_open_call.as_str();
        let first = self.bids.iter().position(|(_, b)| !b.is_pass);
        for i in (0..self.bids.len()).rev() {
            let (s, b) = &self.bids[i];
            if *s != self.pd || matches!(b.suit, None | Some(NOTRUMP)) || b.alert {
                continue;
            }
            if Some(i) == first && call(b).ok().as_deref() == Some(strong) {
                continue;
            }
            return b.suit;
        }
        None
    }

    pub fn their_suits(&self) -> Vec<Suit> {
        self.bids
            .iter()
            .filter(|(s, b)| !self.is_ours(*s) && !matches!(b.suit, None | Some(NOTRUMP)))
            .map(|(_, b)| b.suit.unwrap())
            .collect()
    }

    pub fn hcp(&self) -> String {
        format!("{} HCP", self.e.hcp)
    }

    pub fn len(&self, s: Suit) -> i64 {
        self.e.suit_lengths.get(s as usize).copied().unwrap_or(0)
    }
}

pub fn _range_text(r: (i64, i64)) -> String {
    let (lo, hi) = r;
    if hi >= 30 { format!("{lo}+ HCP") } else { format!("{lo}-{hi} HCP") }
}

pub fn _whose(c: &_Ctx) -> &'static str {
    match c.contract {
        Some(i) if c.is_ours(c.bids[i].0) => "Our",
        _ => "Their",
    }
}

pub fn _contract_text(c: &_Ctx) -> Result<String, String> {
    let Some(i) = c.contract else { return Ok(String::new()) };
    let b = &c.bids[i].1;
    let after = &c.bids[i + 1..];
    let dbl = if after.iter().any(|(_, x)| x.is_redouble) {
        " redoubled"
    } else if after.iter().any(|(_, x)| x.is_double) {
        " doubled"
    } else {
        ""
    };
    Ok(format!("{}{}", call(b)?, dbl))
}

pub fn _pass_opening(c: &_Ctx) -> Result<String, String> {
    let e = &c.e;
    let mut ls: Vec<i64> = e.suit_lengths.to_vec();
    ls.sort_by(|a, b| b.cmp(a));
    let (l1, l2) = (ls[0], ls[1]);
    let r20 = e.hcp + l1 + l2;
    let mut out = if e.hcp < 11 && r20 < 20 {
        format!(
            "Pass: {}, too weak to open. Rule of 20: {} HCP + {} + {} cards in the two longest suits = {}, short of 20.",
            c.hcp(), e.hcp, l1, l2, r20
        )
    } else {
        format!("Pass: {} (Rule of 20 count {}); the hand does not meet the opening requirements here.", c.hcp(), r20)
    };
    let long6: Vec<Suit> = ORDER.iter().copied().filter(|&s| c.len(s) >= 6).collect();
    if !long6.is_empty() && e.hcp <= 10 {
        let s = long6[0];
        out += &format!(
            " The {}-card {} hold only {} HCP, too poor a suit to preempt.",
            _n(c.len(s)),
            _word(s)?,
            e.suit_hcp.get(s as usize).copied().unwrap_or(0)
        );
    }
    Ok(out)
}

pub fn _had_turn_over_them(c: &_Ctx) -> bool {
    let mut seen = false;
    for (s_, b) in &c.bids {
        if !c.is_ours(*s_) && !b.is_pass {
            seen = true;
        } else if *s_ == c.me && seen {
            return true;
        }
    }
    false
}

pub fn _i_overcalled(c: &_Ctx) -> bool {
    let first_any = c.bids.iter().find(|(_, b)| !b.is_pass).map(|(s, _)| *s);
    match first_any {
        None => return false,
        Some(s) if c.is_ours(s) => return false,
        _ => {}
    }
    for (s_, b) in &c.bids {
        if b.is_pass || !c.is_ours(*s_) {
            continue;
        }
        return *s_ == c.me;
    }
    false
}

pub fn _sim_call(k: &str) -> String {
    match k {
        "P" => "Pass".into(),
        "X" => "Double".into(),
        "XX" => "Redouble".into(),
        _ => k.to_string(),
    }
}

pub const NO_REASON: &str = "no reason given";

pub fn rule_of(b: &Bid) -> String {
    let rr = &b.rule_reason;
    if rr.is_empty() {
        return b.explanation.clone();
    }
    if rr == NO_REASON { String::new() } else { rr.clone() }
}

pub fn _shape(c: &_Ctx) -> Result<String, String> {
    let mut parts = Vec::new();
    for s in ORDER {
        let n = c.len(s);
        let w = if n == 1 { _one(s).ok_or("KeyError")? } else { _word(s)? };
        parts.push(format!("{n} {w}"));
    }
    Ok(parts.join(", "))
}

pub fn _forced(c: &_Ctx, raw: &str, out: &Bid) -> Result<Option<String>, String> {
    let Some(pl) = &c.p_last else { return Ok(None) };
    let head = format!("Partner's {} is forcing, so I may not pass.", _short(pl)?);
    let suit = || out.suit.ok_or_else(|| "KeyError".to_string());
    if raw.starts_with("Sanity: raise partner's suit") {
        let s = suit()?;
        return Ok(Some(format!("{head} With {} I support partner: {}.", _cards(c.len(s), s)?, call(out)?)));
    }
    if raw.starts_with("Sanity: two-card support") {
        let s = suit()?;
        return Ok(Some(format!(
            "{head} Partner has bid {} twice, showing six, so two-card support is enough: {}.",
            _word(s)?,
            call(out)?
        )));
    }
    if raw.starts_with("Sanity: rebid") {
        let s = suit()?;
        return Ok(Some(format!(
            "{head} No fit with partner; I rebid my {}-card {} at the cheapest level: {}.",
            _n(c.len(s)),
            _word(s)?,
            call(out)?
        )));
    }
    if raw.starts_with("Sanity: 3NT with values") {
        return Ok(Some(format!("{head} {} and no singleton or void: 3NT.", c.hcp())));
    }
    if raw.starts_with("Sanity: balanced NT") {
        return Ok(Some(format!("{head} A balanced {} with no fit: notrump at the cheapest level, {}.", c.hcp(), call(out)?)));
    }
    if raw.starts_with("Sanity: last-resort") {
        return Ok(Some(format!("{head} No fit, no long suit to rebid and not balanced: {} is the least bad call.", call(out)?)));
    }
    if raw.starts_with("Sanity: partner's") && raw.contains("cue-bid") {
        return Ok(Some(format!(
            "{head} {} is a cue-bid (a control), not a new suit: back to our agreed suit, {}.",
            _short(pl)?,
            call(out)?
        )));
    }
    Ok(None)
}

pub fn _opening(raw: &str, out: &Bid, c: &_Ctx) -> Result<Option<String>, String> {
    if c.last.is_some() || out.is_pass || out.suit.is_none() {
        return Ok(None);
    }
    let e = &c.e;
    let why = raw.trim_end_matches('.');
    let mut extra = String::new();
    let low = raw.to_lowercase();
    if low.contains("better minor") || low.contains("minors") {
        extra = format!(
            " No five-card major, so a minor: {} against {}.",
            _cards(c.len(DIAMONDS), DIAMONDS)?,
            _cards(c.len(CLUBS), CLUBS)?
        );
    } else if out.level == 1 && (out.suit == Some(HEARTS) || out.suit == Some(SPADES)) {
        if c.len(SPADES) >= 5 && c.len(HEARTS) >= 5 && out.suit == Some(SPADES) {
            extra = " Five-five in the majors: open the higher-ranking suit.".into();
        } else {
            extra = " A five-card major is shown first.".into();
        }
    }
    let bal = if e.is_balanced { " (balanced)" } else { "" };
    let cl = call(out)?;
    let head = if why.contains(cl.as_str()) { why.to_string() } else { format!("{cl}: {why}") };
    Ok(Some(format!("{head}. My hand: {} HCP, {}{bal}.{extra}", e.hcp, _shape(c)?)))
}

pub fn _pass_vs_them(c: &_Ctx) -> Result<String, String> {
    let e = &c.e;
    let (_their_seat, their) = c.last.as_ref().ok_or("TypeError: cannot unpack non-iterable NoneType")?;
    let theirs = c.their_suits();
    let tail = if c.ends { format!(" {} {} becomes the contract.", _whose(c), _contract_text(c)?) } else { String::new() };
    let mine: Vec<&Bid> = c.st.my_bids.iter().filter(|b| !b.is_pass).collect();
    if !mine.is_empty() {
        return Ok(format!(
            "Pass over their {}: {}. I have already shown my hand with {} and partner has not bid, so there is nothing more to add.{tail}",
            _short(their)?,
            c.hcp(),
            _short(mine[0])?
        ));
    }
    if _had_turn_over_them(c) {
        return Ok(format!(
            "Pass: {}, and I passed at my first chance; nothing has changed, so I stay out of their auction.{tail}",
            c.hcp()
        ));
    }
    let head = format!("Pass over their {}: {}", _short(their)?, c.hcp());
    let mut bits: Vec<String> = Vec::new();
    let fives: Vec<Suit> = ORDER.iter().copied().filter(|&s| c.len(s) >= 5 && !theirs.contains(&s)).collect();
    if fives.is_empty() {
        bits.push("no five-card suit to overcall".into());
    } else {
        let s = fives[0];
        bits.push(format!(
            "my {}-card {} suit ({} HCP in it) is not good enough to bid at this level",
            _n(c.len(s)),
            _one(s).ok_or("KeyError")?,
            e.suit_hcp.get(s as usize).copied().unwrap_or(0)
        ));
    }
    let t = match their.suit {
        Some(ts) if ts != NOTRUMP && their.level <= 3 => Some(ts),
        _ => None,
    };
    if let Some(t) = t {
        let k = c.len(t);
        if e.hcp < 12 {
            bits.push("not enough strength for a takeout double".into());
        } else if k >= 3 {
            bits.push(format!("{} cards in their {}: the wrong shape for a takeout double", _n(k), _word(t)?));
        }
        if k >= 4 && e.suit_hcp.get(t as usize).copied().unwrap_or(0) >= 4 {
            bits.push(format!("my length and strength in their {} argue for defending", _word(t)?));
        }
    }
    Ok(format!("{head}, {}.{tail}", bits.join("; ")))
}

use super::auction_inference::{infer_constraints, Board};
use crate::models::Vulnerability;

impl _Ctx {
    pub fn p_range(&self) -> Option<(i64, i64)> {
        let board = Board {
            dealer: self.st.dealer,
            vulnerability: Vulnerability::None,
            auction: self.bids.iter().map(|(_, b)| b.clone()).collect(),
            tricks: vec![],
            current_trick: None,
        };
        let c = infer_constraints(&board, Some(&self.sys));
        let c = &c[self.pd as usize];
        let r = (c.hcp_min, c.hcp_max);
        if r.0 <= 0 && r.1 >= 37 {
            return None;
        }
        Some(r)
    }
}

fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(s: &str) -> &str {
    s.trim_matches(py_space)
}

pub fn _partner_clause(c: &_Ctx) -> Result<String, String> {
    let r = c.p_range();
    let (Some(pl), Some(r)) = (&c.p_last, r) else { return Ok(String::new()) };
    let (lo, hi) = r;
    if hi - lo > 12 && hi < 30 {
        return Ok(String::new());
    }
    let (tot_lo, tot_hi) = (lo + c.e.hcp, hi + c.e.hcp);
    let together = if hi >= 30 { format!("{tot_lo}+") } else { format!("{tot_lo}-{tot_hi}") };
    Ok(format!("Partner's {} shows {}, so we hold about {together} HCP together.", _short(pl)?, _range_text(r)))
}

fn squeeze(s: String) -> String {
    py_strip(&s.replace("  ", " ")).to_string()
}

pub fn _pass_with_partner(c: &_Ctx) -> Result<String, String> {
    let e = &c.e;
    let (who, last) = c.last.as_ref().ok_or("TypeError: cannot unpack non-iterable NoneType")?;
    let pclause = _partner_clause(c)?;
    if *who == c.pd {
        let b = last;
        if b.is_double {
            return Ok(format!(
                "Pass: I leave partner's double in. {}, and nothing better to bid than defending their {} doubled.",
                c.hcp(),
                _contract_text(c)?.replace(" doubled", "")
            ));
        }
        let (lvl, s) = (b.level, b.suit);
        if s.is_some() && lvl >= 6 {
            return Ok(format!(
                "Pass: partner has bid the {}slam, {}, and I have nothing to add.",
                if lvl == 7 { "grand " } else { "" },
                call(b)?
            ));
        }
        if s.is_some() && lvl >= _game_level(s) {
            let mut tail = "";
            if let Some(r) = c.p_range() {
                if r.1 + e.hcp < 33 {
                    tail = " Slam needs about 33 together, out of reach.";
                }
            }
            let placed = if c.st.my_bids.iter().any(|x| !x.is_pass) { " Partner chose it knowing what my bidding showed." } else { "" };
            return Ok(squeeze(format!("Pass: partner's {} is a game contract.{placed} {pclause}{tail}", call(b)?)));
        }
        let mut tail = "";
        if let Some(r) = c.p_range() {
            if r.1 + e.hcp < 25 && lvl < _game_level(s) {
                tail = " Game needs about 25 together, out of reach, so let the part score stand.";
            }
        }
        let ps = c.p_suit();
        let mut fit = String::new();
        if let Some(ps) = ps {
            if s == Some(ps) {
                fit = format!(" I hold {}.", _cards(c.len(ps), ps)?);
            }
        }
        return Ok(squeeze(format!("Pass: partner's {} is not forcing. {}.{fit} {pclause}{tail}", call(b)?, c.hcp())));
    }
    if *who == c.me {
        return Ok(format!("Pass: my {} says it all; {} and nothing to add.", _short(last)?, c.hcp()));
    }
    let ps = c.p_suit();
    let fit = match ps {
        None => String::new(),
        Some(ps) if c.st.suit_bid_by_me.contains(&ps) => format!(" and {}, our suit", _cards(c.len(ps), ps)?),
        Some(ps) => format!(" with {} for partner", _cards(c.len(ps), ps)?),
    };
    let again = if c.st.my_bids.iter().any(|b| !b.is_pass) { " again" } else { "" };
    let mut out = format!("Pass over their {}: {}{fit}, no clear reason to bid{again}.", _short(last)?, c.hcp());
    if !pclause.is_empty() {
        out += " ";
        out += &pclause;
    }
    if c.ends {
        out += &format!(" {} {} becomes the contract.", _whose(c), _contract_text(c)?);
    } else {
        out += " Partner can still act.";
    }
    Ok(out)
}

pub fn pass_reason(c: &_Ctx) -> Result<String, String> {
    if c.last.is_none() {
        return _pass_opening(c);
    }
    if c.st.partner_bids.is_empty() {
        return _pass_vs_them(c);
    }
    _pass_with_partner(c)
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn at(t: &[char], p: usize, lit: &str) -> bool {
    let l = chars(lit);
    t.len() >= p + l.len() && t[p..p + l.len()] == l[..]
}

fn end_at(t: &[char], p: usize) -> bool {
    p == t.len() || (p + 1 == t.len() && t[p] == '\n')
}

fn run(t: &[char], p: usize, f: impl Fn(char) -> bool) -> usize {
    t[p.min(t.len())..].iter().take_while(|c| f(**c)).count()
}

fn sub(t: &[char], a: usize, b: usize) -> String {
    t[a..b].iter().collect()
}

struct Illegal {
    level: String,
    suit: Option<String>,
    is_pass: String,
    is_double: String,
    is_redouble: String,
    why: String,
}

fn illegal_search(raw: &str) -> Option<Illegal> {
    let t = chars(raw);
    let n = t.len();
    let head = "Sanity: illegal Bid(level=";
    for start in 0..n {
        if !at(&t, start, head) {
            continue;
        }
        let mut p = start + head.chars().count();
        let d = run(&t, p, |c| c.is_ascii_digit());
        if d == 0 {
            continue;
        }
        let level = sub(&t, p, p + d);
        p += d;
        if !at(&t, p, ", suit=") {
            continue;
        }
        p += 7;
        let mut suit: Option<String> = None;
        let mut ok = false;
        if at(&t, p, "<Suit.") {
            let q = p + 6;
            let w = run(&t, q, is_word);
            if w > 0 && at(&t, q + w, ": ") {
                let q2 = q + w + 2;
                let dd = run(&t, q2, |c| c.is_ascii_digit());
                if dd > 0 && at(&t, q2 + dd, ">") {
                    suit = Some(sub(&t, q, q + w));
                    p = q2 + dd + 1;
                    ok = true;
                }
            }
        }
        if !ok && at(&t, p, "None") {
            p += 4;
            ok = true;
        }
        if !ok {
            continue;
        }
        let mut grp: Vec<String> = vec![];
        let mut good = true;
        for lit in [", is_pass=", ", is_double="] {
            if !at(&t, p, lit) {
                good = false;
                break;
            }
            p += lit.len();
            let w = run(&t, p, is_word);
            if w == 0 {
                good = false;
                break;
            }
            grp.push(sub(&t, p, p + w));
            p += w;
        }
        if !good || !at(&t, p, ", is_redouble=") {
            continue;
        }
        p += 14;
        let w = run(&t, p, is_word);
        for len in (1..=w).rev() {
            let q = p + len;
            let mut r = q;
            loop {
                if at(&t, r, "explanation=") && r + 12 < n && (t[r + 12] == '\'' || t[r + 12] == '"') {
                    let quote = t[r + 12];
                    let gs = r + 13;
                    let mut k = gs;
                    loop {
                        if k < n && t[k] == quote {
                            return Some(Illegal {
                                level: level.clone(),
                                suit: suit.clone(),
                                is_pass: grp[0].clone(),
                                is_double: grp[1].clone(),
                                is_redouble: sub(&t, p, q),
                                why: sub(&t, gs, k),
                            });
                        }
                        if end_at(&t, k) {
                            return Some(Illegal {
                                level: level.clone(),
                                suit: suit.clone(),
                                is_pass: grp[0].clone(),
                                is_double: grp[1].clone(),
                                is_redouble: sub(&t, p, q),
                                why: sub(&t, gs, k),
                            });
                        }
                        if t[k] == '\n' {
                            break;
                        }
                        k += 1;
                    }
                }
                if r >= n || t[r] == '\n' {
                    break;
                }
                r += 1;
            }
        }
    }
    None
}

fn illegal2_search(raw: &str) -> Option<String> {
    let t = chars(raw);
    let n = t.len();
    let head = "Sanity: illegal ";
    for start in 0..n {
        if !at(&t, start, head) {
            continue;
        }
        let p = start + head.chars().count();
        let mut k = p;
        loop {
            if at(&t, k, " -> pass") && end_at(&t, k + 8) {
                return Some(sub(&t, p, k));
            }
            if k >= n || t[k] == '\n' {
                break;
            }
            k += 1;
        }
    }
    None
}

struct Sim {
    chosen: String,
    gain: String,
    rule: String,
    n: String,
    rwhy: Option<String>,
}

fn sim_match(raw: &str) -> Option<Sim> {
    let t = chars(raw);
    let n = t.len();
    let ns = |c: char| !py_space(c);
    let mut p = 0;
    if !at(&t, p, "Simulation: ") {
        return None;
    }
    p += 12;
    let w = run(&t, p, ns);
    if w == 0 || !at(&t, p + w, " gains ") {
        return None;
    }
    let chosen = sub(&t, p, p + w);
    p += w + 7;
    if p >= n || (t[p] != '+' && t[p] != '-') {
        return None;
    }
    let g = run(&t, p + 1, |c| c.is_ascii_digit() || c == '.');
    if g == 0 || !at(&t, p + 1 + g, " IMP over the rules' ") {
        return None;
    }
    let gain = sub(&t, p, p + 1 + g);
    p += 1 + g + 21;
    let w = run(&t, p, ns);
    if w == 0 || !at(&t, p + w, " on ") {
        return None;
    }
    let rule = sub(&t, p, p + w);
    p += w + 4;
    let d = run(&t, p, |c| c.is_ascii_digit());
    if d == 0 || !at(&t, p + d, " hands consistent with the auction") {
        return None;
    }
    let nn = sub(&t, p, p + d);
    p += d + 34;
    if end_at(&t, p) {
        return Some(Sim { chosen, gain, rule, n: nn, rwhy: None });
    }
    if at(&t, p, " (rules: ") {
        let gs = p + 9;
        let mut k = gs;
        loop {
            if k < n && t[k] == ')' && end_at(&t, k + 1) {
                return Some(Sim { chosen, gain, rule, n: nn, rwhy: Some(sub(&t, gs, k)) });
            }
            if end_at(&t, k) {
                return Some(Sim { chosen, gain, rule, n: nn, rwhy: Some(sub(&t, gs, k)) });
            }
            if k >= n || t[k] == '\n' {
                break;
            }
            k += 1;
        }
    }
    None
}

fn token_len(t: &[char], p: usize) -> Option<usize> {
    if p + 1 < t.len() && t[p].is_ascii_digit() && "SHDCN".contains(t[p + 1]) {
        Some(if p + 2 < t.len() && t[p + 2] == 'T' { 3 } else { 2 })
    } else {
        None
    }
}

fn lazy_prefix(t: &[char], pos: usize) -> Option<usize> {
    let mut k = pos;
    while k > 0 && py_space(t[k - 1]) {
        k -= 1;
    }
    if t[..k].contains(&'\n') {
        return None;
    }
    Some(k)
}

fn ends(t: &[char]) -> Vec<usize> {
    let n = t.len();
    let mut v = vec![n];
    if n >= 1 && t[n - 1] == '\n' {
        v.push(n - 1);
    }
    v
}

fn legalized_from(raw: &str) -> Option<(String, String)> {
    let t = chars(raw);
    let n = t.len();
    let head = "[legalized from ";
    let hl = head.chars().count();
    for tl in [2usize, 3] {
        let tail_len = hl + tl + 1;
        for end in ends(&t) {
            if end < tail_len {
                continue;
            }
            let pos = end - tail_len;
            if at(&t, pos, head) && token_len(&t, pos + hl) == Some(tl) && t[end - 1] == ']' {
                let tok_end = pos + hl + tl;
                if tok_end + 1 != end {
                    continue;
                }
                if let Some(k) = lazy_prefix(&t, pos) {
                    return Some((sub(&t, 0, k), sub(&t, pos + hl, tok_end)));
                }
                return None;
            }
        }
    }
    None
}

fn legalized_arrow(raw: &str) -> Option<(String, String)> {
    let t = chars(raw);
    let n = t.len();
    let head = "[legalized ";
    let hl = head.chars().count();
    for tl1 in [2usize, 3] {
        for tl2 in [2usize, 3] {
            let tail_len = hl + tl1 + 1 + tl2 + 1;
            for end in ends(&t) {
                if end < tail_len {
                    continue;
                }
                let pos = end - tail_len;
                let a = pos + hl;
                let arrow = a + tl1;
                let b = arrow + 1;
                if at(&t, pos, head)
                    && token_len(&t, a) == Some(tl1)
                    && t[arrow] == '\u{2192}'
                    && token_len(&t, b) == Some(tl2)
                    && b + tl2 + 1 == end
                    && t[end - 1] == ']'
                {
                    if let Some(k) = lazy_prefix(&t, pos) {
                        return Some((sub(&t, 0, k), sub(&t, a, arrow)));
                    }
                    return None;
                }
            }
        }
    }
    None
}

fn zero_hcp_match(raw: &str) -> bool {
    let t = chars(raw);
    if !at(&t, 0, "0-") {
        return false;
    }
    let d = run(&t, 2, |c| c.is_ascii_digit());
    if d == 0 {
        return false;
    }
    let lit = " HCP, no 4cM/5cM \u{2192} pass 1NT";
    at(&t, 2 + d, lit) && end_at(&t, 2 + d + lit.chars().count())
}

fn save_match(raw: &str) -> Option<(char, String)> {
    let t = chars(raw);
    let head = "Double their ";
    if !at(&t, 0, head) {
        return None;
    }
    let p = head.len();
    if p >= t.len() || !t[p].is_ascii_digit() {
        return None;
    }
    let lvl = t[p];
    let (s, l) = if p + 1 < t.len() && "SHDC".contains(t[p + 1]) { (t[p + 1].to_string(), 1) } else if at(&t, p + 1, "NT") { ("NT".to_string(), 2) } else { return None };
    if at(&t, p + 1 + l, " over our game") { Some((lvl, s)) } else { None }
}

fn sub_to_play(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("To-play") {
        if !rest.chars().next().map_or(false, is_word) {
            return format!("to play{rest}");
        }
    }
    s.to_string()
}

fn sub_legalized(s: &str) -> String {
    let t = chars(s);
    let n = t.len();
    let mut out = String::new();
    let mut last = 0;
    let mut i = 0;
    while i < n {
        if at(&t, i, "[legalized") {
            let mut a = i;
            while a > last && py_space(t[a - 1]) {
                a -= 1;
            }
            out += &sub(&t, last, a);
            let mut e = i + 10;
            while e < n && t[e] != ']' {
                e += 1;
            }
            if e < n {
                e += 1;
            }
            last = e;
            i = e;
        } else {
            i += 1;
        }
    }
    out += &sub(&t, last, n);
    out
}

pub fn bid_from_str(s: &str) -> Result<Bid, String> {
    let up = s.to_uppercase();
    let s = py_strip(&up);
    let s = py_strip(s.trim_end_matches('~'));
    if matches!(s, "PASS" | "P" | "--" | "-") {
        return Ok(Bid { is_pass: true, ..Default::default() });
    }
    if matches!(s, "X" | "DBL" | "DOUBLE" | "DB") {
        return Ok(Bid { is_double: true, ..Default::default() });
    }
    if matches!(s, "XX" | "RDBL" | "REDOUBLE" | "RD") {
        return Ok(Bid { is_redouble: true, ..Default::default() });
    }
    let cs = chars(s);
    let first = cs.first().ok_or("IndexError: string index out of range")?;
    let level = first.to_digit(10).ok_or("ValueError: invalid literal for int()")? as i64;
    let suit_char = if cs.len() > 1 { cs[1] } else { 'N' };
    let suit = match suit_char.to_uppercase().next() {
        Some('S') => SPADES,
        Some('H') => HEARTS,
        Some('D') => DIAMONDS,
        Some('C') => CLUBS,
        Some('N') => NOTRUMP,
        _ => return Err("KeyError".into()),
    };
    Ok(Bid { level, suit: Some(suit), ..Default::default() })
}

fn truthy(o: Option<String>) -> Option<String> {
    o.filter(|s| !s.is_empty())
}

pub fn rewrite(raw: &str, out: &Bid, c: &_Ctx) -> Result<Option<String>, String> {
    let m = illegal_search(raw);
    let m2 = if m.is_none() { illegal2_search(raw) } else { None };
    if m.is_some() || m2.is_some() {
        let (want, why) = if let Some(m) = &m {
            let want = if m.is_double == "True" {
                "Double".to_string()
            } else if m.is_redouble == "True" {
                "Redouble".to_string()
            } else if m.is_pass == "True" || m.suit.as_deref().map_or(true, |s| s.is_empty()) {
                "Pass".to_string()
            } else {
                let sn = m.suit.as_deref().unwrap();
                format!("{}{}", m.level, if sn == "NOTRUMP" { "NT".to_string() } else { sn.chars().next().unwrap().to_string() })
            };
            (want, m.why.clone())
        } else {
            (String::new(), m2.unwrap())
        };
        let why = py_strip(&why).to_string();
        let base = if out.is_pass { pass_reason(c)? } else { String::new() };
        let lead = if !want.is_empty() { format!("My rules' call was {want} ({why})") } else { format!("My rules' call ({why})") };
        return Ok(Some(
            py_strip(&format!("{lead}, but the auction is already past that level and a higher bid would overstate the hand. {base}")).to_string(),
        ));
    }
    if let Some(m) = sim_match(raw) {
        let mut rwhy = py_strip(m.rwhy.as_deref().unwrap_or("")).to_string();
        if rwhy.starts_with("Sanity:") || rwhy.starts_with("Simulation:") || rwhy.contains("Bid(level=") {
            let r = (|| -> Result<Option<String>, String> {
                let b = bid_from_str(&m.rule)?;
                rewrite(&rwhy, &b, c)
            })();
            rwhy = r.ok().and_then(|x| truthy(x)).unwrap_or_default();
            rwhy = if rwhy.is_empty() || rwhy.contains("Bid(") { String::new() } else { rwhy.split('.').next().unwrap().to_string() };
        }
        rwhy = sub_to_play(&rwhy);
        rwhy = sub_legalized(&rwhy);
        let rule_txt = if !rwhy.is_empty() && rwhy != "no reason given" { format!("{} ({rwhy})", _sim_call(&m.rule)) } else { _sim_call(&m.rule) };
        let gain: f64 = m.gain.parse().map_err(|_| "ValueError: could not convert string to float".to_string())?;
        return Ok(Some(format!(
            "{}, chosen by simulation: the computer dealt {} layouts of the hidden hands that fit the auction so far and bid each one out. {} scored about {:.1} IMP per deal better than the system call, {rule_txt}.",
            _sim_call(&m.chosen),
            m.n,
            _sim_call(&m.chosen),
            gain
        )));
    }
    if let Some((lvl, s)) = save_match(raw) {
        return Ok(Some(format!(
            "Double: they bid {lvl}{s} over our game, most likely as a sacrifice; we cannot make eleven tricks easily, so double for the penalty."
        )));
    }
    if let Some((inner, tok)) = legalized_from(raw).or_else(|| legalized_arrow(raw)) {
        let inner_t = match truthy(rewrite(&inner, out, c)?) {
            Some(t) => t,
            None => inner,
        };
        return Ok(Some(format!(
            "{}. The opponents' bid took the usual {tok}, so I make the same call one level higher: {}.",
            inner_t.trim_end_matches('.'),
            call(out)?
        )));
    }
    if raw.starts_with("To-play") && raw != "To-play" {
        return Ok(Some(py_strip(&(format!("{} to play: {}. ", call(out)?, c.hcp()) + &_partner_clause(c)?)).to_string()));
    }
    if zero_hcp_match(raw) {
        let (lo, hi) = (c.sys.one_nt_min_hcp, c.sys.one_nt_max_hcp);
        let rng = if lo != 0 && hi != 0 { format!(" ({lo}-{hi} HCP)") } else { String::new() };
        return Ok(Some(format!(
            "Pass: partner's 1NT{rng} is the contract I want. {} is too little for game, and with no four- or five-card major there is no better fit to look for.",
            c.hcp()
        )));
    }
    if raw == "To-play" {
        let r = c.p_range();
        let rng = r.map_or(String::new(), |r| format!(" ({})", _range_text(r)));
        let pl = match &c.p_last {
            Some(b) => _short(b)?,
            None => "NT".to_string(),
        };
        return Ok(Some(format!("3NT: {} opposite partner's {pl}{rng} is enough for game.", c.hcp())));
    }
    if raw.starts_with("Sanity:") {
        return _forced(c, raw, out);
    }
    Ok(None)
}

const NOT_WHY: [&str; 9] = [
    "Insufficient values",
    "No suitable overcall",
    "Nothing to add over the overcall",
    "Overcaller rebid",
    "Doubler: partner answered my double",
    "Partner's NT rebid: no game or slam move",
    "Raise of the overcall no longer available",
    "Precision 1C: no clear rebid",
    "Precision 1C-(intervention):",
];

pub fn _not_why(raw: &str, out: &Bid, c: &_Ctx) -> Result<Option<String>, String> {
    if !out.is_pass || !NOT_WHY.iter().any(|k| raw.starts_with(k)) {
        return Ok(None);
    }
    if raw.starts_with("Insufficient values") {
        return pass_reason(c).map(Some);
    }
    if raw.starts_with("No suitable overcall") {
        return if c.st.partner_bids.is_empty() { _pass_vs_them(c) } else { pass_reason(c) }.map(Some);
    }
    if raw.starts_with("Overcaller rebid") {
        if !_i_overcalled(c) {
            return pass_reason(c).map(Some);
        }
        let mine = c.st.my_bids.iter().find(|b| !b.is_pass);
        let ms = mine.and_then(|b| b.suit);
        let what = match mine {
            Some(m) => format!("I overcalled {}", _short(m)?),
            None => "I overcalled".to_string(),
        };
        let low = raw.to_lowercase();
        let ms_raised = ms.is_some() && c.bids.iter().any(|(s_, b)| *s_ == c.pd && b.suit == ms);
        if low.contains("partner raised") && ms_raised {
            return Ok(Some(format!("Pass: {what} and partner raised. My overcall was a minimum ({}), already shown, so I stop here.", c.hcp())));
        }
        if low.contains("no partner action") {
            let extra = match ms {
                Some(m) if m != NOTRUMP => format!(" and {}", _cards(c.len(m), m)?),
                _ => String::new(),
            };
            return Ok(Some(format!("Pass: {what} and partner has not supported or bid. {}{extra}: nothing new to show at this level.", c.hcp())));
        }
        if low.contains("x/xx") {
            return pass_reason(c).map(Some);
        }
        return Ok(Some(format!("Pass: {what}; {} is no more than the overcall promised, so I do not bid again.", c.hcp())));
    }
    if raw.starts_with("Doubler: partner answered") {
        let pl = match &c.p_last {
            Some(b) => _short(b)?,
            None => "a bid".to_string(),
        };
        return Ok(Some(format!("Pass: partner answered my takeout double with {pl}. {}, no extra strength beyond what the double showed, so I let it stand.", c.hcp())));
    }
    if raw.starts_with("Nothing to add over the overcall") {
        let ps = c.p_suit();
        let fit = match ps {
            Some(p) => format!(" and {}", _cards(c.len(p), p)?),
            None => String::new(),
        };
        return Ok(Some(format!("Pass: partner overcalled. {}{fit}: not enough to raise or bid a new suit.", c.hcp())));
    }
    if raw.starts_with("Partner's NT rebid") {
        return pass_reason(c).map(Some);
    }
    if raw.starts_with("Raise of the overcall no longer available") {
        let ps = c.p_suit();
        let w = match ps {
            Some(p) if p != SPADES || crate::fixes::on("NOT_WHY_SPADE_TEXT") => _word(p)?.to_string(),
            _ => "suit".to_string(),
        };
        return Ok(Some(format!("Pass: they have bid past a simple raise of partner's {w}; with {} a higher raise would overstate the hand.", c.hcp())));
    }
    if raw.starts_with("Precision 1C-(intervention):") {
        let pl = &c.p_last;
        let (who, last) = c.last.as_ref().ok_or("TypeError: cannot unpack non-iterable NoneType")?;
        let from = c.p_idx.unwrap_or(0) + 1;
        let p_turns_after = if from <= c.bids.len() { c.bids[from..].iter().filter(|(s_, _)| *s_ == c.pd).count() } else { 0 };
        if let Some(pl) = pl {
            if pl.level == 1 && pl.suit == Some(CLUBS) && p_turns_after == 0 && !c.is_ours(*who) && !c.st.my_bids.iter().any(|b| !b.is_pass) {
                return Ok(Some(format!(
                    "Pass: partner opened a strong 1C and they bid {}. With {} my pass shows a weak hand (0-7); partner, the strong hand, decides next.",
                    _short(last)?,
                    c.hcp()
                )));
            }
        }
        return pass_reason(c).map(Some);
    }
    if raw.starts_with("Precision 1C: no clear rebid") {
        let (who, last) = c.last.as_ref().ok_or("TypeError: cannot unpack non-iterable NoneType")?;
        let mut longest = ORDER[0];
        for &s in &ORDER {
            if c.len(s) > c.len(longest) {
                longest = s;
            }
        }
        let facts = if c.len(longest) <= 5 {
            format!("no suit longer than {} cards", _n(c.len(longest)))
        } else {
            format!("my {}-card {} suit", _n(c.len(longest)), _one(longest).ok_or("KeyError")?)
        };
        let nxt = if c.ends { format!(" {} {} becomes the contract.", _whose(c), _contract_text(c)?) } else { " Partner can still act.".to_string() };
        let owner = if c.is_ours(*who) { "partner's" } else { "their" };
        return Ok(Some(format!(
            "Pass: I opened a strong 1C ({}) and have shown my strength. Over {owner} {}, with {facts}, I have no clear bid of my own.{nxt}",
            c.hcp(),
            _short(last)?
        )));
    }
    Ok(None)
}

pub fn teach(out: &Bid, state: &AuctionState, e: &HandEval, system: &BiddingSystem) -> Bid {
    if !*ENABLED {
        return out.clone();
    }
    let raw = py_strip(&out.explanation).to_string();
    let text: Result<Option<String>, String> = (|| {
        let c = _Ctx::new(state, e, system);
        if raw.is_empty() {
            return Ok(if out.is_pass { Some(pass_reason(&c)?) } else { None });
        }
        if let Some(t) = truthy(rewrite(&raw, out, &c)?) {
            return Ok(Some(t));
        }
        if let Some(t) = truthy(_not_why(&raw, out, &c)?) {
            return Ok(Some(t));
        }
        _opening(&raw, out, &c)
    })();
    let Ok(Some(text)) = text else { return out.clone() };
    if text.is_empty() || text == raw {
        return out.clone();
    }
    let mut b = out.clone();
    b.explanation = text;
    b.rule_reason = if raw.is_empty() { NO_REASON.to_string() } else { raw };
    b
}

pub const FNS: &[(&str, Fun)] = &[];
