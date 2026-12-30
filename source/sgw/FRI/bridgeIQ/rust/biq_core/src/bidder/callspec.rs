// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::Fun;
use crate::bidder_base::{bid, passb, AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{suit_to_char, Bid, Suit, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};
use crate::nb_switches::{dump, SW};

const S: Suit = SPADES;
const H: Suit = HEARTS;
const D: Suit = DIAMONDS;
const C: Suit = CLUBS;

pub struct Ctx<'a> {
    pub system: &'a BiddingSystem,
    pub state: Option<&'a AuctionState>,
}

pub type TestFn = Box<dyn Fn(&HandEval, &Ctx) -> bool>;
pub type MakeFn = Box<dyn Fn(&HandEval, &Ctx) -> Option<Bid>>;
pub type ShowsFn = Box<dyn Fn(&BiddingSystem) -> Shows>;
pub type ShowsForFn = Box<dyn Fn(&str, &BiddingSystem) -> Result<Option<Shows>, String>>;

pub struct Ask {
    pub text: String,
    pub test: TestFn,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shows {
    pub hcp: (i64, i64),
    pub lengths: Vec<(Suit, (i64, i64))>,
    pub balanced: Option<bool>,
    pub notes: String,
}

impl Default for Shows {
    fn default() -> Self {
        Shows { hcp: (0, 37), lengths: vec![], balanced: None, notes: String::new() }
    }
}

pub enum CallKind {
    Pass,
    Bid(i64, Suit),
    Func(MakeFn),
}

pub struct CallSpec {
    pub name: String,
    pub asks: Vec<Ask>,
    pub call: CallKind,
    pub reason: String,
    pub shows: Option<ShowsFn>,
    pub level: String,
    pub switch: Option<String>,
    pub alert: bool,
    pub calls: Option<Vec<String>>,
    pub shows_for: Option<ShowsForFn>,
}

impl CallSpec {
    pub fn new(name: &str, asks: Vec<Ask>, call: CallKind, reason: &str) -> CallSpec {
        CallSpec {
            name: name.into(),
            asks,
            call,
            reason: reason.into(),
            shows: None,
            level: "beginner".into(),
            switch: None,
            alert: false,
            calls: None,
            shows_for: None,
        }
    }

    pub fn call_keys(&self) -> Option<Vec<String>> {
        match &self.call {
            CallKind::Func(_) => self.calls.clone(),
            CallKind::Pass => Some(vec!["P".into()]),
            CallKind::Bid(lvl, suit) => {
                Some(vec![format!("{}{}", lvl, if *suit == NOTRUMP { "NT".to_string() } else { suit_to_char(*suit).to_string() })])
            }
        }
    }

    pub fn active(&self, _ctx: &Ctx) -> bool {
        match &self.switch {
            None => true,
            Some(name) => switch_on(name),
        }
    }

    pub fn make(&self, e: &HandEval, ctx: &Ctx) -> Result<Option<Bid>, String> {
        match &self.call {
            CallKind::Func(f) => Ok(f(e, ctx)),
            CallKind::Pass => Ok(Some(passb(&py_format(&self.reason, &_fmt(e, ctx))?))),
            CallKind::Bid(lvl, suit) => Ok(Some(bid(*lvl, *suit, self.alert, &py_format(&self.reason, &_fmt(e, ctx))?))),
        }
    }
}

pub fn switch_on(name: &str) -> bool {
    match dump().into_iter().find(|(n, _)| *n == name) {
        None => false,
        Some((_, v)) => match v.as_str() {
            "true" => true,
            "false" => false,
            "0" | "0.0" | "\"\"" => false,
            _ => true,
        },
    }
}

pub fn py_format(tpl: &str, fmt: &[(&str, i64)]) -> Result<String, String> {
    let cs: Vec<char> = tpl.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '{' => {
                if i + 1 < cs.len() && cs[i + 1] == '{' {
                    out.push('{');
                    i += 2;
                    continue;
                }
                let Some(close) = cs[i + 1..].iter().position(|&c| c == '}') else { return Err("ValueError: expected '}'".into()) };
                let name: String = cs[i + 1..i + 1 + close].iter().collect();
                if name.contains(['!', ':', '.', '[', '{']) {
                    return Err(format!("unsupported format field {name}"));
                }
                match fmt.iter().find(|(k, _)| *k == name) {
                    Some((_, v)) => out += &v.to_string(),
                    None => return Err(format!("KeyError: {name}")),
                }
                i += close + 2;
            }
            '}' => {
                if i + 1 < cs.len() && cs[i + 1] == '}' {
                    out.push('}');
                    i += 2;
                } else {
                    return Err("ValueError: Single '}' encountered".into());
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Ok(out)
}

pub fn _fmt(e: &HandEval, ctx: &Ctx) -> Vec<(&'static str, i64)> {
    let s = ctx.system;
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    vec![
        ("hcp", e.hcp),
        ("r20", e.hcp + lens[0] + lens[1]),
        ("strong", s.strong_open_min_hcp),
        ("nt_lo", s.one_nt_min_hcp),
        ("nt_hi", s.one_nt_max_hcp),
        ("c2_lo", s.precision_two_clubs_min_hcp),
        ("c2_hi", s.precision_two_clubs_max_hcp),
        ("n2_lo", s.two_nt_min_hcp),
        ("n2_hi", s.two_nt_max_hcp),
        ("lp", e.suit_lengths.iter().map(|&x| (x - 4).max(0)).sum()),
        ("ctl", e.controls),
    ]
}

pub fn choose(chart: &[CallSpec], e: &HandEval, system: &BiddingSystem, state: Option<&AuctionState>) -> Result<Option<(usize, Bid)>, String> {
    let ctx = Ctx { system, state };
    for (i, spec) in chart.iter().enumerate() {
        if !spec.active(&ctx) {
            continue;
        }
        if spec.asks.iter().all(|a| (a.test)(e, &ctx)) {
            if let Some(b) = spec.make(e, &ctx)? {
                return Ok(Some((i, b)));
            }
        }
    }
    Ok(None)
}

pub type Route = Vec<(usize, Vec<(usize, bool)>, bool)>;

pub fn walk(chart: &[CallSpec], e: &HandEval, system: &BiddingSystem, state: Option<&AuctionState>, level: &str) -> Result<Route, String> {
    let ctx = Ctx { system, state };
    let mut out = Vec::new();
    for (i, spec) in chart.iter().enumerate() {
        if !spec.active(&ctx) {
            continue;
        }
        let mut answers = Vec::new();
        let mut ok = true;
        for (k, a) in spec.asks.iter().enumerate() {
            let v = (a.test)(e, &ctx);
            answers.push((k, v));
            if !v {
                ok = false;
                break;
            }
        }
        let made = if ok { spec.make(e, &ctx)? } else { None };
        if level == "advanced" || spec.level == "beginner" || made.is_some() {
            out.push((i, answers, made.is_some()));
        }
        if made.is_some() {
            break;
        }
    }
    Ok(out)
}

pub fn preempt_shows(call: &str, _system: &BiddingSystem) -> Result<Option<Shows>, String> {
    let mut it = call.chars();
    let Some(c0) = it.next() else { return Err("IndexError".into()) };
    let lvl = c0.to_digit(10).ok_or("ValueError: invalid literal for int()")? as i64;
    let st: String = it.collect();
    let suit = match st.as_str() {
        "C" => C,
        "D" => D,
        "H" => H,
        "S" => S,
        _ => return Ok(None),
    };
    Ok(if lvl == 2 {
        Some(Shows { hcp: (if suit == D { 7 } else { 5 }, 10), lengths: vec![(suit, (6, 7))], notes: "weak two".into(), ..Default::default() })
    } else if lvl == 3 {
        Some(Shows { hcp: (0, 9), lengths: vec![(suit, (7, 7))], notes: "preempt, seven cards".into(), ..Default::default() })
    } else if lvl >= 4 {
        Some(Shows { hcp: (4, 8), lengths: vec![(suit, (8, 13))], notes: "preempt, eight+ cards".into(), ..Default::default() })
    } else {
        None
    })
}

pub fn shown_by_call(chart: &[CallSpec], call: &str, system: &BiddingSystem, ctx_state: Option<&AuctionState>) -> Result<Option<Shows>, String> {
    let ctx = Ctx { system, state: ctx_state };
    let (mut lo, mut hi, mut any_spec) = (37i64, 0i64, false);
    let mut lens: Option<Vec<(Suit, (i64, i64))>> = None;
    for spec in chart {
        if !spec.active(&ctx) {
            continue;
        }
        let Some(keys) = spec.call_keys() else { return Ok(None) };
        if !keys.iter().any(|k| k == call) {
            continue;
        }
        let sh = if let Some(sf) = &spec.shows_for {
            sf(call, system)?
        } else if let Some(s) = &spec.shows {
            Some(s(system))
        } else {
            None
        };
        let Some(sh) = sh else { return Ok(None) };
        any_spec = true;
        lo = lo.min(sh.hcp.0);
        hi = hi.max(sh.hcp.1);
        let get = |s: Suit| sh.lengths.iter().find(|(k, _)| *k == s).map(|(_, v)| *v);
        let cur: Vec<(Suit, Option<(i64, i64)>)> = [S, H, D, C].iter().map(|&s| (s, get(s))).collect();
        let cur_of = |k: Suit| cur.iter().find(|(s, _)| *s == k).and_then(|(_, v)| *v);
        lens = Some(match lens.take() {
            None => cur.iter().filter_map(|(k, v)| v.map(|v| (*k, v))).collect(),
            Some(old) => old
                .iter()
                .filter_map(|(k, v)| cur_of(*k).map(|c| (*k, (v.0.min(c.0), v.1.max(c.1)))))
                .collect(),
        });
    }
    if !any_spec {
        return Ok(None);
    }
    Ok(Some(Shows { hcp: (lo, hi), lengths: lens.unwrap_or_default(), ..Default::default() }))
}

pub fn _sh(hcp: Box<dyn Fn(&BiddingSystem) -> (i64, i64)>, lengths: Vec<(Suit, (i64, i64))>, balanced: Option<bool>, notes: &str) -> ShowsFn {
    let notes = notes.to_string();
    Box::new(move |s| Shows { hcp: hcp(s), lengths: lengths.clone(), balanced, notes: notes.clone() })
}

pub fn _L(e: &HandEval, s: Suit) -> i64 {
    e.suit_lengths[s as usize]
}

fn dist_is(e: &HandEval, d: [i64; 4]) -> bool {
    e.distribution == d
}

pub fn _nt_pts(e: &HandEval, _ctx: &Ctx) -> i64 {
    e.hcp + if SW.PREC_NT_LEN && *e.suit_lengths.iter().max().unwrap() == 5 { 1 } else { 0 }
}

pub fn _solid_minor_4nt(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    if !ctx.system.has("open.4nt.solid_minor") {
        return None;
    }
    for minor in [C, D] {
        if _L(e, minor) >= 8 && e.suit_hcp[minor as usize] >= 9 && (15..=22).contains(&e.hcp) && _L(e, S) <= 3 && _L(e, H) <= 3 {
            return Some(bid(4, NOTRUMP, true, &format!("Solid-minor 4NT: 8+ solid {}, {} HCP", suit_to_char(minor), e.hcp)));
        }
    }
    None
}

pub fn _two_nt_ok(e: &HandEval, ctx: &Ctx) -> bool {
    let s = ctx.system;
    let l = &e.suit_lengths;
    SW.PREC_2NT_OPEN
        && s.two_nt_min_hcp <= e.hcp
        && e.hcp <= s.two_nt_max_hcp
        && *l.iter().min().unwrap() >= 2
        && *l.iter().max().unwrap() <= 6
        && l[H as usize] <= 4
        && l[S as usize] <= 4
        && l.iter().filter(|&&x| x == 2).count() <= 2
        && !(0..4usize).any(|x| l[x] == 2 && e.has_queen[x] && !e.has_ace[x] && !e.has_king[x])
}

pub fn _strong_nt_band(e: &HandEval, ctx: &Ctx) -> bool {
    let s = ctx.system;
    e.is_balanced && s.one_nt_min_hcp <= _nt_pts(e, ctx) && _nt_pts(e, ctx) <= s.one_nt_max_hcp
}

pub fn _strong_5m(e: &HandEval, _ctx: &Ctx) -> bool {
    (SW.PREC_NT_5M_Q && [H, S].iter().any(|&m| _L(e, m) == 5 && e.suit_hcp[m as usize] >= 5))
        || (SW.PREC_NT_5M_7 && [H, S].iter().any(|&m| _L(e, m) == 5 && e.suit_hcp[m as usize] >= 7))
}

pub fn _light5332(e: &HandEval, _ctx: &Ctx) -> bool {
    SW.PREC_OPEN_11_5332 && e.hcp == 11 && dist_is(e, [5, 3, 3, 2]) && (_L(e, S).max(_L(e, H)) == 5 || e.controls >= 4)
}

pub fn _rule20_1d(e: &HandEval, _ctx: &Ctx) -> bool {
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    e.hcp >= 12 || (e.hcp >= 10 && e.hcp + lens[0] + lens[1] >= 20)
}

pub fn _p1c_weak_minor_bal(e: &HandEval, ctx: &Ctx) -> bool {
    if !SW.P1C_WEAK_MINOR_BAL || ctx.state.is_some_and(|st| st.rho_bids.iter().any(|b| !b.is_pass)) {
        return false;
    }
    for m in [D, C] {
        let mi = m as usize;
        if _L(e, m) == 5 && dist_is(e, [5, 3, 3, 2]) && (e.has_ace[mi] as i64 + e.has_king[mi] as i64 + e.has_queen[mi] as i64) < 2 {
            return true;
        }
    }
    false
}

pub fn _p1d_light(e: &HandEval, ctx: &Ctx) -> bool {
    let (sp, he, di) = (_L(e, S), _L(e, H), _L(e, D));
    SW.P1D_LIGHT
        && e.hcp <= 5
        && ctx.state.is_none_or(|st| st.rho_bids.is_empty())
        && sp.max(he) >= 5
        && ((e.hcp >= 4 && di <= 2) || (e.hcp == 3 && di <= 1))
}

pub fn _p1d_light_call(e: &HandEval, _ctx: &Ctx) -> Bid {
    let m = if _L(e, S) >= _L(e, H) { S } else { H };
    bid(1, m, false, &format!("1{}: five-card major, short diamonds ({} HCP)", suit_to_char(m), e.hcp))
}

pub fn _p1d_jump_shift(e: &HandEval, _ctx: &Ctx) -> Option<Bid> {
    for side in [C, H, S] {
        if _L(e, side) >= 5 {
            let lvl = if side == C { 3 } else { 2 };
            let c = suit_to_char(side);
            return Some(bid(lvl, side, true, &format!("Precision 1D-{lvl}{c}: jump-shift, 16+ HCP + 5+ {c} (GF)")));
        }
    }
    None
}

pub fn _sayc_nt_hcp(e: &HandEval, ctx: &Ctx) -> i64 {
    let sysm = ctx.system;
    if dist_is(e, [5, 3, 3, 2]) && e.hcp == sysm.one_nt_min_hcp - 1 && sysm.one_nt_min_hcp >= 14 && _L(e, C).max(_L(e, D)) == 5 {
        return e.hcp + 1;
    }
    e.hcp
}

pub fn _sayc_oh(e: &HandEval, _ctx: &Ctx) -> i64 {
    if SW.SHORT_HONOUR_OPEN && e.hcp <= 12 && (0..4usize).any(|s| e.suit_lengths[s] == 1 && (1..=3).contains(&e.suit_hcp[s])) {
        return e.hcp - 1;
    }
    e.hcp
}

pub fn _sayc_pearson(e: &HandEval, ctx: &Ctx) -> bool {
    let fourth = ctx.state.is_some_and(|st| st.bids.len() == 3 && st.bids.iter().all(|(_, b)| b.is_pass));
    fourth && e.hcp >= 10 && e.hcp + _L(e, S) >= 15
}

pub fn _sayc_longest_minor(e: &HandEval, ctx: &Ctx) -> i64 {
    let maj_min = ctx.system.one_major_card_min;
    let lm = _L(e, C).max(_L(e, D));
    let acol = SW.ACOL_LONG_MINOR && maj_min <= 4 && lm == 5 && _L(e, S).max(_L(e, H)) == 4;
    if lm >= 6 || acol { lm } else { 0 }
}

pub fn _sayc_acol4441(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    if SW.ACOL_4441 && ctx.system.one_major_card_min <= 4 && dist_is(e, [4, 4, 4, 1]) {
        let short = (0..4u8).find(|&s| e.suit_lengths[s as usize] == 1).unwrap();
        let first = match short {
            S => C,
            H => D,
            C => H,
            _ => C,
        };
        return Some(bid(1, first, false, &format!("Acol 4-4-4-1, singleton {}: 1{}", suit_to_char(short), suit_to_char(first))));
    }
    None
}

pub fn _sayc_third_seat_major(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let (sysm, st) = (ctx.system, ctx.state);
    if sysm.has("open.major.five_cards_seats_1_2")
        && st.is_some_and(|st| st.bids.len() >= 2 && st.bids.iter().all(|(_, b)| b.is_pass))
        && *e.suit_lengths.iter().max().unwrap() <= 4
    {
        for m in [H, S] {
            let mi = m as usize;
            if _L(e, m) == 4 && e.has_king[mi] && (e.has_ace[mi] || e.has_queen[mi]) {
                return Some(bid(1, m, false, &format!("Third/fourth seat: strong four-card {}", suit_to_char(m))));
            }
        }
    }
    None
}

pub fn _mm(sysm: &BiddingSystem) -> i64 {
    sysm.one_major_card_min
}

pub fn _three_suiter(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let l = &e.suit_lengths;
    if SW.NT1_JUMPS && ctx.system.has("nt.3major_three_suiter") && (10..=15).contains(&e.hcp) {
        for m in [H, S] {
            if l[m as usize] <= 1 && (0..4u8).all(|x| x == m || l[x as usize] >= 4) {
                let c = suit_to_char(m);
                return Some(bid(3, m, true, &format!("3{c}: three-suiter, short {c}")));
            }
        }
    }
    None
}

pub fn _close_noops(lines: Vec<String>) -> Vec<String> {
    lines
}

fn is_ws(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\x0b' | '\x0c' | '\r' | ' ')
}
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
fn is_wp(c: char) -> bool {
    is_word(c) || matches!(c, '!' | '"' | '\'' | '&' | '.' | ',' | '?')
}
fn is_letter(c: char) -> bool {
    is_word(c) && !c.is_ascii_digit()
}

fn wordsep_chunks(t: &[char]) -> Vec<Vec<char>> {
    let n = t.len();
    let mut chunks = Vec::new();
    let mut i = 0;
    let dashes_then_word = |p: usize| -> bool {
        let mut j = p;
        while j < n && t[j] == '-' {
            j += 1;
        }
        j - p >= 2 && j < n && is_word(t[j])
    };
    while i < n {
        if is_ws(t[i]) {
            let mut j = i;
            while j < n && is_ws(t[j]) {
                j += 1;
            }
            chunks.push(t[i..j].to_vec());
            i = j;
            continue;
        }
        if i > 0 && is_wp(t[i - 1]) && t[i] == '-' && dashes_then_word(i) {
            let mut j = i;
            while j < n && t[j] == '-' {
                j += 1;
            }
            chunks.push(t[i..j].to_vec());
            i = j;
            continue;
        }
        let mut p = i + 1;
        loop {
            if p < n && t[p] == '-' {
                let q = p + 1;
                let behind = (q >= 3 && is_letter(t[q - 3]) && is_letter(t[q - 2]))
                    || (q >= 4 && is_letter(t[q - 4]) && t[q - 3] == '-' && is_letter(t[q - 2]));
                let ahead = q < n && is_letter(t[q]) && q + 1 < n && (is_letter(t[q + 1]) || (t[q + 1] == '-' && q + 2 < n && is_letter(t[q + 2])));
                if behind && ahead {
                    chunks.push(t[i..q].to_vec());
                    i = q;
                    break;
                }
            }
            if p >= n || is_ws(t[p]) {
                chunks.push(t[i..p].to_vec());
                i = p;
                break;
            }
            if is_wp(t[p - 1]) && dashes_then_word(p) {
                chunks.push(t[i..p].to_vec());
                i = p;
                break;
            }
            p += 1;
        }
    }
    chunks
}

pub fn textwrap_wrap(text: &str, width: usize) -> Vec<String> {
    let mut exp: Vec<char> = Vec::new();
    let mut col = 0usize;
    for c in text.chars() {
        match c {
            '\t' => {
                let k = 8 - col % 8;
                exp.extend(std::iter::repeat_n(' ', k));
                col += k;
            }
            '\n' | '\r' => {
                exp.push(c);
                col = 0;
            }
            _ => {
                exp.push(c);
                col += 1;
            }
        }
    }
    let t: Vec<char> = exp.into_iter().map(|c| if is_ws(c) { ' ' } else { c }).collect();
    let mut chunks = wordsep_chunks(&t);
    chunks.reverse();
    let blank = |c: &[char]| c.iter().all(|x| x.is_whitespace());
    let mut lines: Vec<String> = Vec::new();
    while !chunks.is_empty() {
        let mut cur_line: Vec<Vec<char>> = Vec::new();
        let mut cur_len = 0usize;
        if blank(chunks.last().unwrap()) && !lines.is_empty() {
            chunks.pop();
        }
        while let Some(last) = chunks.last() {
            let l = last.len();
            if cur_len + l <= width {
                cur_len += l;
                cur_line.push(chunks.pop().unwrap());
            } else {
                break;
            }
        }
        if chunks.last().is_some_and(|c| c.len() > width) {
            let space_left = if width < 1 { 1 } else { width - cur_len };
            let chunk = chunks.last().unwrap().clone();
            let mut end = space_left;
            if space_left == 0 {
                if cur_line.is_empty() {
                    cur_line.push(chunks.pop().unwrap());
                }
            } else {
            if chunk.len() > space_left {
                let hyphen = chunk[..space_left.min(chunk.len())].iter().rposition(|&c| c == '-');
                if let Some(h) = hyphen {
                    if h > 0 && chunk[..h].iter().any(|&c| c != '-') {
                        end = h + 1;
                    }
                }
            }
            cur_line.push(chunk[..end.min(chunk.len())].to_vec());
            *chunks.last_mut().unwrap() = chunk[end.min(chunk.len())..].to_vec();
            }
        }
        if cur_line.last().is_some_and(|c| blank(c)) {
            cur_line.pop();
        }
        if !cur_line.is_empty() {
            lines.push(cur_line.iter().map(|c| c.iter().collect::<String>()).collect());
        }
    }
    lines
}

pub fn _wrap(q: &str, width: usize) -> String {
    textwrap_wrap(q, width).join("\\n")
}

pub fn call_key(b: &Bid) -> Result<String, String> {
    if b.is_pass {
        return Ok("P".into());
    }
    if b.is_double {
        return Ok("X".into());
    }
    if b.is_redouble {
        return Ok("XX".into());
    }
    if b.suit == Some(NOTRUMP) {
        return Ok(format!("{}NT", b.level));
    }
    let Some(s) = b.suit else { return Err("AttributeError: 'NoneType' object has no attribute 'to_char'".into()) };
    Ok(format!("{}{}", b.level, suit_to_char(s)))
}

use super::nb_l0::{self, NtSys, NtThresholds};
use super::nb_l1a;

pub fn _t(ctx: &Ctx) -> NtThresholds {
    nb_l0::_nt_response_thresholds(NtSys::Plain(ctx.system))
}

pub fn _ntt(system: &BiddingSystem) -> NtThresholds {
    nb_l0::_nt_response_thresholds(NtSys::Plain(system))
}

fn five_major_5332(s: &BiddingSystem, e: &HandEval) -> bool {
    (s.one_nt_allow_five_card_heart && _L(e, H) == 5 && dist_is(e, [5, 3, 3, 2]) && nb_l0::_nt_five_major_quality_ok(Some(s), e, H))
        || (s.one_nt_allow_five_card_spade && _L(e, S) == 5 && dist_is(e, [5, 3, 3, 2]) && nb_l0::_nt_five_major_quality_ok(Some(s), e, S))
}

fn weak_six_minor(s: &BiddingSystem, e: &HandEval) -> bool {
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    s.one_nt_allow_six_card_minor && lens == [6, 3, 2, 2] && [C, D].iter().any(|&m| _L(e, m) == 6 && e.suit_hcp[m as usize] < 7)
}

pub fn _nt_shape_ok(e: &HandEval, ctx: &Ctx) -> bool {
    let s = ctx.system;
    let w = weak_six_minor(s, e);
    let f = five_major_5332(s, e);
    e.is_balanced || e.is_semi_balanced || w || f
}

pub fn _no_bad_5m(e: &HandEval, ctx: &Ctx) -> bool {
    !([H, S].iter().any(|&m| _L(e, m) == 5 && !nb_l0::_nt_five_major_quality_ok(Some(ctx.system), e, m)))
}

pub fn _nt_reason(e: &HandEval, ctx: &Ctx) -> Bid {
    let s = ctx.system;
    let five_major = five_major_5332(s, e);
    let w = weak_six_minor(s, e);
    let tag = if five_major {
        "with 5-card major (5-3-3-2)"
    } else if w {
        "(incl. weak 6-minor)"
    } else {
        "balanced"
    };
    bid(1, NOTRUMP, true, &format!("Precision: {}-{} {}", s.one_nt_min_hcp, s.one_nt_max_hcp, tag))
}

pub fn _one_major_strength(e: &HandEval, ctx: &Ctx) -> bool {
    let st = ctx.state;
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    let mut ok = e.hcp >= 12 || (e.hcp >= 10 && e.hcp + lens[0] + lens[1] >= 20) || _light5332(e, ctx);
    let passes = st.is_some_and(|st| !st.bids.is_empty() && st.bids.iter().all(|(_, b)| b.is_pass));
    if SW.LIGHT_OPEN && passes && st.unwrap().bids.len() == 2 && e.hcp >= 10 {
        ok = ok || [S, H].iter().any(|&m| _L(e, m) >= 5 && e.suit_hcp[m as usize] >= 3);
    }
    if SW.LIGHT_OPEN && passes && st.unwrap().bids.len() == 3 && e.hcp >= 10 {
        ok = ok || e.hcp + _L(e, S) >= 15;
    }
    ok
}

pub fn _weak_nt_answer(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let (sysm, t) = (ctx.system, _t(ctx));
    if !nb_l0::_nt_transfers(NtSys::Plain(sysm), "1NT") {
        return None;
    }
    if e.hcp <= 7 {
        if _L(e, C) >= 6 && _L(e, C) >= _L(e, D) && sysm.has("nt.minor_transfer_2s_for_clubs") {
            return Some(bid(2, S, true, "Minor-suit transfer to clubs (6+ C, weak)"));
        }
        if _L(e, D) >= 6 && sysm.has("nt.minor_transfer_3c_for_diamonds") {
            return Some(bid(3, C, true, "Minor-suit transfer to diamonds (6+ D, weak)"));
        }
        for m in [D, C] {
            if _L(e, m) >= 6 {
                let mc = suit_to_char(m);
                if SW.NT1_JUMPS && sysm.has("nt.3minor_invitational") {
                    if e.hcp >= 6 && e.suit_hcp[m as usize] >= 4 {
                        return Some(bid(3, m, false, &format!("3{mc}: invitational long minor ({} HCP)", e.hcp)));
                    }
                    return Some(passb(&format!("Pass 1NT: weak long {mc} (3{mc} would invite)")));
                }
                return Some(bid(3, m, false, &format!("3{mc}: preemptive 6+ minor sign-off after 1NT (0-7 HCP)")));
            }
        }
    }
    Some(passb(&format!("0-{} HCP, no 4cM/5cM \u{2192} pass 1NT", t.pass_max)))
}

pub fn _texas(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let (sysm, t) = (ctx.system, _t(ctx));
    if !(sysm.has("nt.texas") || sysm.has("nt.south_african_texas")) {
        return None;
    }
    if _L(e, H) >= 6 && e.hcp >= t.texas_min {
        return Some(bid(4, D, true, &format!("Texas: 6+ hearts, {}+ HCP (GF)", t.texas_min)));
    }
    if _L(e, S) >= 6 && e.hcp >= t.texas_min {
        return Some(bid(4, H, true, &format!("Texas: 6+ spades, {}+ HCP (GF)", t.texas_min)));
    }
    None
}

pub fn _flat_4333(e: &HandEval, ctx: &Ctx) -> bool {
    let t = _t(ctx);
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort();
    SW.FLAT_NO_STAYMAN && (_L(e, S) == 4 || _L(e, H) == 4) && e.hcp < t.quant_lo && lens == [3, 3, 3, 4]
}

pub fn _flat_answer(e: &HandEval, ctx: &Ctx) -> Bid {
    let t = _t(ctx);
    if e.hcp <= t.invite_lo {
        return passb(&format!("Pass 1NT: 4-3-3-3, {} HCP (no Stayman)", e.hcp));
    }
    if e.hcp <= t.invite_hi {
        return bid(2, NOTRUMP, false, &format!("2NT invite: 4-3-3-3, {} HCP (no Stayman)", e.hcp));
    }
    bid(3, NOTRUMP, false, &format!("3NT: 4-3-3-3, {} HCP (no Stayman)", e.hcp))
}

pub fn _invite_answer(e: &HandEval, ctx: &Ctx) -> Bid {
    let (t, sysm) = (_t(ctx), ctx.system);
    if !(_L(e, S) >= 4 || _L(e, H) >= 4) && !sysm.has("nt.minor_transfer_3c_for_diamonds") {
        for m in [D, C] {
            if _L(e, m) >= 6 {
                let mc = suit_to_char(m);
                return bid(
                    3,
                    m,
                    false,
                    &format!(
                        "3{mc}: 6+ {mc} with invitational values ({} HCP) after partner's 1NT \u{2014} better than 2NT (unbalanced shape)",
                        e.hcp
                    ),
                );
            }
        }
    }
    if e.hcp == t.invite_lo && sysm.one_nt_max_hcp <= 16 && !e.suit_lengths.iter().any(|&x| x >= 5) {
        return passb(&format!("Pass {} HCP flat vs {}-NT (no source)", e.hcp, sysm.one_nt_max_hcp));
    }
    if e.hcp == t.invite_hi {
        return bid(3, NOTRUMP, false, &format!("3NT: {} HCP, top of the invitational range", e.hcp));
    }
    bid(2, NOTRUMP, false, &format!("Invitational {}-{} HCP", t.invite_lo, t.invite_hi))
}

pub fn _sayc_strong(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let sysm = ctx.system;
    if let Some(s2) = nb_l1a::_strong_two_open(e, Some(sysm)) {
        return Some(s2);
    }
    let smin = sysm.strong_open_min_hcp;
    let bal = e.is_balanced || e.is_semi_balanced;
    let mut unbal = e.hcp >= smin - 2 && e.controls >= 5 && e.quick_tricks >= 5.0 && !bal;
    if SW.ACOL_S2_LIMITS && e.hcp == smin - 1 && smin >= 23 && sysm.strong_two_majors && !bal {
        unbal = true;
    }
    if e.hcp >= smin || unbal {
        if nb_l0::_benjamin(Some(sysm)) {
            return Some(nb_l1a::_benj_open(e));
        }
        return Some(bid(2, C, true, &format!("Strong, artificial, GF unless 2C-2D-2NT ({smin}+ HCP)")));
    }
    None
}

pub fn _sayc_nt_shape(e: &HandEval, ctx: &Ctx) -> (bool, bool, bool) {
    let sysm = ctx.system;
    let five = five_major_5332(sysm, e);
    let six = sysm.one_nt_allow_six_card_minor
        && (_L(e, C) == 6 || _L(e, D) == 6)
        && (dist_is(e, [6, 3, 2, 2]) || dist_is(e, [6, 2, 2, 3]))
        && _L(e, H) < 4
        && _L(e, S) < 4;
    (e.is_balanced || e.is_semi_balanced || five || six, five, six)
}

pub fn _sayc_nt(e: &HandEval, ctx: &Ctx) -> Option<Bid> {
    let sysm = ctx.system;
    let (ok, five, six) = _sayc_nt_shape(e, ctx);
    if !ok {
        return None;
    }
    let h = _sayc_nt_hcp(e, ctx);
    let weak5 = [H, S].iter().any(|&m| _L(e, m) == 5 && !nb_l0::_nt_five_major_quality_ok(Some(sysm), e, m));
    let (lo, hi) = (sysm.one_nt_min_hcp, sysm.one_nt_max_hcp);
    if lo <= h && h <= hi && !weak5 {
        let tag = if five {
            "5-3-3-2 with 5-card major"
        } else if six {
            "with 6-card minor"
        } else {
            "balanced"
        };
        return Some(bid(1, NOTRUMP, false, &format!("{lo}-{hi} {tag}")));
    }
    if sysm.two_nt_min_hcp <= h && h <= sysm.two_nt_max_hcp {
        return Some(bid(2, NOTRUMP, false, &format!("{}-{} balanced", sysm.two_nt_min_hcp, sysm.two_nt_max_hcp)));
    }
    if (25..=27).contains(&h) {
        return Some(bid(3, NOTRUMP, false, "25-27 balanced"));
    }
    None
}

pub fn _sayc_too_weak(e: &HandEval, ctx: &Ctx) -> bool {
    let oh = _sayc_oh(e, ctx);
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    oh < 12 && !nb_l0::_has_preempt(e) && oh + lens[0] + lens[1] < 20 && !_sayc_pearson(e, ctx)
}

pub fn _sayc_too_weak2(e: &HandEval, ctx: &Ctx) -> bool {
    let oh = _sayc_oh(e, ctx);
    let mut lens: Vec<i64> = e.suit_lengths.to_vec();
    lens.sort_by(|a, b| b.cmp(a));
    e.hcp < 10 || (oh < 12 && oh + lens[0] + lens[1] < 20 && !_sayc_pearson(e, ctx))
}

pub fn ask_text(ask: &Ask, system: &BiddingSystem) -> String {
    let zero = HandEval {
        hcp: 0,
        suit_lengths: [0; 4],
        suit_hcp: [0; 4],
        distribution: [0; 4],
        longest_suit: 0,
        second_suit: None,
        is_balanced: false,
        is_semi_balanced: false,
        voids: 0,
        singletons: 0,
        doubletons: 0,
        losers: 0,
        controls: 0,
        quick_tricks: 0.0,
        playing_tricks: 0.0,
        five_card_majors: vec![],
        six_card_suits: vec![],
        has_ace: [false; 4],
        has_king: [false; 4],
        has_queen: [false; 4],
        top5: [0; 4],
    };
    let ctx = Ctx { system, state: None };
    let mut f = _fmt(&zero, &ctx);
    let t = _ntt(system);
    f.extend_from_slice(&[
        ("nt_pass", t.pass_max),
        ("nt_inv", t.invite_lo),
        ("nt_inv_hi", t.invite_hi),
        ("nt_game", t.game_lo),
        ("nt_quant", t.quant_lo),
        ("nt_quant_hi", t.quant_hi),
        ("nt_slam", t.slam_lo),
        ("texas", t.texas_min),
    ]);
    py_format(&ask.text, &f).unwrap_or_else(|_| ask.text.clone())
}

pub fn plantuml(chart: &[CallSpec], system: &BiddingSystem, route: Option<&Route>, level: &str, title: &str) -> String {
    let ctx = Ctx { system, state: None };
    let mut on_route: Vec<(&str, &Vec<(usize, bool)>, bool)> = Vec::new();
    let mut chosen_names: Vec<&str> = Vec::new();
    if let Some(r) = route {
        for (si, answers, chosen) in r {
            let name = chart[*si].name.as_str();
            on_route.retain(|x| x.0 != name);
            on_route.push((name, answers, *chosen));
            if *chosen {
                chosen_names.push(name);
            }
        }
    }
    let mut lines: Vec<String> = vec![
        "@startuml".into(),
        "skinparam defaultFontName DejaVu Sans".into(),
        "skinparam shadowing false".into(),
        "skinparam activityBackgroundColor #FFFFFF".into(),
        "skinparam activityDiamondBackgroundColor #EEF3FA".into(),
        format!("title {title}"),
        "start".into(),
    ];
    let shown: Vec<&CallSpec> = chart
        .iter()
        .filter(|s| s.active(&ctx) && (level == "advanced" || s.level == "beginner" || chosen_names.contains(&s.name.as_str())))
        .collect();
    for spec in shown {
        let call_txt = match &spec.call {
            CallKind::Func(_) => spec.name.clone(),
            CallKind::Pass => "Pass".to_string(),
            CallKind::Bid(l, s) => format!("{}{}", l, if *s != NOTRUMP { suit_to_char(*s).to_string() } else { "NT".to_string() }),
        };
        let sh = spec.shows.as_ref().map(|f| f(system));
        let mut leaf = format!("**{call_txt}**");
        if let Some(sh) = &sh {
            leaf += &format!("\\n{}-{} HCP", sh.hcp.0, sh.hcp.1);
            if !sh.notes.is_empty() {
                leaf += &format!("\\n{}", sh.notes);
            }
        }
        let hit = on_route.iter().find(|x| x.0 == spec.name);
        let colour = if hit.is_some_and(|h| h.2) { "#C8E6C9" } else { "" };
        let leaf_line = format!("{colour}:{leaf};");
        if spec.asks.is_empty() {
            lines.push(leaf_line);
            continue;
        }
        for (k, a) in spec.asks.iter().enumerate() {
            let q = ask_text(a, system).replace('"', "'");
            let ans = hit.and_then(|h| h.1.get(k)).map(|x| x.1);
            let mark = match ans {
                Some(true) => " (you: yes)",
                Some(false) => " (you: no)",
                None => "",
            };
            lines.push(format!("if ({}{mark}) then (yes)", _wrap(&q, 38)));
        }
        lines.push(leaf_line);
        lines.push("stop".into());
        for _ in &spec.asks {
            lines.push("else (no)".into());
            lines.push("endif".into());
        }
        lines = _close_noops(lines);
    }
    lines.push("stop".into());
    lines.push("@enduml".into());
    lines.join("\n")
}

fn hcp_fixed(lo: i64, hi: i64) -> Box<dyn Fn(&BiddingSystem) -> (i64, i64)> {
    Box::new(move |_| (lo, hi))
}

fn shf(lo: i64, hi: i64, lengths: Vec<(Suit, (i64, i64))>, balanced: Option<bool>, notes: &str) -> Option<ShowsFn> {
    Some(_sh(hcp_fixed(lo, hi), lengths, balanced, notes))
}

fn shs(f: impl Fn(&BiddingSystem) -> (i64, i64) + 'static, lengths: Vec<(Suit, (i64, i64))>, balanced: Option<bool>, notes: &str) -> Option<ShowsFn> {
    Some(_sh(Box::new(f), lengths, balanced, notes))
}

fn ask(text: &str, f: impl Fn(&HandEval, &Ctx) -> bool + 'static) -> Ask {
    Ask { text: text.into(), test: Box::new(f) }
}

#[allow(clippy::too_many_arguments)]
fn spec(
    name: &str,
    asks: Vec<Ask>,
    call: CallKind,
    reason: &str,
    alert: bool,
    level: &str,
    switch: Option<&str>,
    calls: Option<&[&str]>,
    shows: Option<ShowsFn>,
    shows_for: Option<ShowsForFn>,
) -> CallSpec {
    let mut s = CallSpec::new(name, asks, call, reason);
    s.alert = alert;
    s.level = level.into();
    s.switch = switch.map(|x| x.to_string());
    s.calls = calls.map(|c| c.iter().map(|x| x.to_string()).collect());
    s.shows = shows;
    s.shows_for = shows_for;
    s
}

fn func(f: impl Fn(&HandEval, &Ctx) -> Option<Bid> + 'static) -> CallKind {
    CallKind::Func(Box::new(f))
}

const B: &str = "beginner";
const A: &str = "advanced";

fn shows_pm(f: impl Fn(&BiddingSystem) -> (i64, i64) + 'static, notes: &str) -> Option<ShowsFn> {
    let notes = notes.to_string();
    Some(Box::new(move |s| Shows { hcp: f(s), notes: notes.clone(), ..Default::default() }))
}

pub fn precision_1c_responses(system: Option<&BiddingSystem>) -> Vec<CallSpec> {
    let sw = match system {
        None => true,
        Some(s) => nb_l0::_has_switch_1c(s),
    };
    let ((hs, hl), (bs, bl)) = if sw { ((NOTRUMP, 1), (H, 1)) } else { ((H, 1), (NOTRUMP, 1)) };
    let h_call = CallKind::Bid(hl, hs);
    let bal_call = CallKind::Bid(bl, bs);
    let h_tag = if sw { " [1C-1NT: 5+ hearts]" } else { "" };
    let b_tag = if sw { " [1C-1H: balanced]" } else { "" };
    vec![
        spec("1D negative", vec![ask("0-7 HCP?", |e, _| e.hcp <= 7)], CallKind::Bid(1, D), "Precision: 0-7 HCP negative response to 1C", true, B, None, None,
             shf(0, 7, vec![], None, "artificial: says nothing about diamonds"), None),
        spec("Five hearts", vec![ask("Five+ hearts?", |e, _| _L(e, H) >= 5)], h_call, &format!("Precision: 8+ HCP, 5+ hearts{h_tag}"), true, B, None, None,
             shf(8, 37, vec![(H, (5, 13))], None, if sw { "1NT shows the hearts (the answers are switched)" } else { "" }), None),
        spec("Five spades", vec![ask("Five+ spades?", |e, _| _L(e, S) >= 5)], CallKind::Bid(1, S), "Precision: 8+ HCP, 5+ spades", true, B, None, None,
             shf(8, 37, vec![(S, (5, 13)), (H, (0, 4))], None, ""), None),
        spec("Balanced 14+", vec![ask("Balanced with 14+ HCP?", |e, _| e.is_balanced && e.hcp >= 14)], bal_call, &format!("Precision: 8+ balanced{b_tag}"), true, B,
             if sw { None } else { Some("_NEVER") }, None, shf(14, 37, vec![(S, (2, 4)), (H, (2, 4))], Some(true), ""), None),
        spec("Balanced, weak five-card minor",
             vec![ask("5-3-3-2 with a five-card minor holding fewer than two of the top three honours?", _p1c_weak_minor_bal)],
             func(move |e, _| {
                 let m = [D, C].into_iter().find(|&m| _L(e, m) == 5).unwrap_or(C);
                 Some(bid(bl, bs, true, &format!("Precision: 8-13 HCP balanced, weak five-card {}{}", suit_to_char(m), b_tag)))
             }),
             "balanced", false, A, Some("P1C_WEAK_MINOR_BAL"), Some(&[if sw { "1H" } else { "1NT" }]), shf(8, 13, vec![], Some(true), ""), None),
        spec("Five diamonds", vec![ask("Five+ diamonds?", |e, _| _L(e, D) >= 5)], CallKind::Bid(2, D), "Precision: 8+ HCP, 5+ diamonds", true, B, None, None,
             shf(8, 37, vec![(D, (5, 13)), (H, (0, 4)), (S, (0, 4))], None, ""), None),
        spec("Five clubs", vec![ask("Five+ clubs?", |e, _| _L(e, C) >= 5)], CallKind::Bid(2, C), "Precision: 8+ HCP, 5+ clubs", true, B, None, None,
             shf(8, 37, vec![(C, (5, 13)), (D, (0, 4)), (H, (0, 4)), (S, (0, 4))], None, ""), None),
        spec("Balanced 8-13", vec![], CallKind::Bid(bl, bs), &format!("Precision: 8-13 HCP balanced, no 5-card suit{b_tag}"), true, B, None, None,
             shf(8, 37, vec![(S, (0, 4)), (H, (0, 4)), (D, (0, 4)), (C, (0, 4))], None, "no five-card suit (8-13 when balanced)"), None),
    ]
}

pub fn precision_1d_responses() -> Vec<CallSpec> {
    vec![
        spec("1M on a weak five-card major",
             vec![ask("3-5 HCP, a five-card major and two or fewer diamonds (one with 3 HCP)?", _p1d_light)],
             func(|e, c| Some(_p1d_light_call(e, c))), "light major", false, A, Some("P1D_LIGHT"), Some(&["1H", "1S"]),
             shf(3, 5, vec![], None, "five-card major, short diamonds"), None),
        spec("Pass", vec![ask("5 HCP or fewer?", |e, _| e.hcp <= 5)], CallKind::Pass, "Precision 1D: insufficient values", false, B, None, None,
             shf(0, 5, vec![], None, ""), None),
        spec("1H", vec![ask("6-18 HCP?", |e, _| (6..=18).contains(&e.hcp)),
                        ask("Four+ hearts, at least as many as spades?", |e, _| _L(e, H) >= 4 && _L(e, H) >= _L(e, S))],
             CallKind::Bid(1, H), "Precision 1D: 4+ hearts, 6+ HCP", false, B, None, None, shf(6, 18, vec![(H, (4, 13))], None, ""), None),
        spec("1S", vec![ask("6-18 HCP and four+ spades?", |e, _| (6..=18).contains(&e.hcp) && _L(e, S) >= 4)],
             CallKind::Bid(1, S), "Precision 1D: 4+ spades, 6+ HCP", false, B, None, None,
             shf(6, 18, vec![(S, (4, 13)), (H, (0, 6))], None, "hearts shorter than spades"), None),
        spec("2D raise", vec![ask("6-10 HCP and four+ diamonds?", |e, _| (6..=10).contains(&e.hcp) && _L(e, D) >= 4)],
             CallKind::Bid(2, D), "Precision 1D: 6-10 raise (4+ diamonds)", false, B, None, None,
             shf(6, 10, vec![(D, (4, 13)), (H, (0, 3)), (S, (0, 3))], None, ""), None),
        spec("1NT", vec![ask("6-10 HCP?", |e, _| (6..=10).contains(&e.hcp))],
             CallKind::Bid(1, NOTRUMP), "Precision 1D: 6-10 balanced", false, B, None, None,
             shf(6, 10, vec![(H, (0, 3)), (S, (0, 3)), (D, (0, 3))], None, "no four-card major"), None),
        spec("2D constructive",
             vec![ask("11-12 HCP, five+ diamonds and a singleton or void?",
                      |e, _| (11..=12).contains(&e.hcp) && _L(e, D) >= 5 && (e.singletons > 0 || e.voids > 0))],
             CallKind::Bid(2, D), "Precision 1D: 11-12 constructive raise (5+ diamonds, unbalanced)", false, A, None, None,
             shf(11, 12, vec![(D, (5, 13))], None, ""), None),
        spec("2NT invitational", vec![ask("11-12 HCP?", |e, _| (11..=12).contains(&e.hcp))],
             CallKind::Bid(2, NOTRUMP), "Precision 1D: 11-12 invitational", false, B, None, None,
             shf(11, 12, vec![(H, (0, 3)), (S, (0, 3))], None, "no four-card major"), None),
        spec("3D", vec![ask("13-15 HCP, four+ diamonds and an unbalanced hand?",
                            |e, _| (13..=15).contains(&e.hcp) && _L(e, D) >= 4 && !e.is_balanced && !e.is_semi_balanced)],
             CallKind::Bid(3, D), "Precision 1D: 13-15 unbalanced + diamond fit", false, B, None, None,
             shf(13, 15, vec![(D, (4, 13))], None, ""), None),
        spec("3NT", vec![ask("13-15 HCP?", |e, _| (13..=15).contains(&e.hcp))],
             CallKind::Bid(3, NOTRUMP), "Precision 1D: 13-15 balanced game", false, B, None, None,
             shf(13, 15, vec![(H, (0, 3)), (S, (0, 3))], None, "no four-card major"), None),
        spec("Jump shift", vec![ask("16+ HCP and a five-card club, heart or spade suit?", |e, c| _p1d_jump_shift(e, c).is_some())],
             func(_p1d_jump_shift), "jump shift", false, B, None, Some(&["3C", "2H", "2S"]),
             shf(16, 37, vec![], None, "game forcing, five+ cards"), None),
        spec("2NT (16+)", vec![], CallKind::Bid(2, NOTRUMP), "Precision 1D: 16+ HCP, exploring slam", false, B, None, None,
             shf(16, 37, vec![], None, "game forcing, slam interest"), None),
    ]
}

pub fn nt_responses() -> Vec<CallSpec> {
    vec![
        spec("3M three-suiter",
             vec![ask("10-15 HCP, short in a major and four+ in each other suit?", |e, c| _three_suiter(e, c).is_some())],
             func(_three_suiter), "three-suiter", false, A, None, Some(&["3H", "3S"]),
             shf(10, 15, vec![], None, "short in the major bid, four+ in each other suit"), None),
        spec("Weak, no five-card major",
             vec![ask("At most {nt_pass} HCP and no five-card major?",
                      |e, c| e.hcp <= _t(c).pass_max && e.five_card_majors.is_empty() && nb_l0::_nt_transfers(NtSys::Plain(c.system), "1NT"))],
             func(_weak_nt_answer), "Pass (or a long minor)", false, B, None, Some(&["P", "2S", "3C", "3D"]),
             shows_pm(|s| (0, _ntt(s).pass_max), "pass, or a six-card minor"), None),
        spec("Stayman with 5-4 majors",
             vec![ask("Five cards in one major, four in the other, and 10+ HCP?",
                      |e, _| e.hcp >= 10 && ((_L(e, H) >= 5 && _L(e, S) == 4) || (_L(e, S) >= 5 && _L(e, H) == 4)))],
             func(|e, _| Some(bid(2, C, true, &format!("Stayman with 5-4 majors ({} HCP) \u{2014} Smolen 3M over 2D if no fit", e.hcp)))),
             "Stayman", false, A, None, Some(&["2C"]), shf(10, 37, vec![], None, "five cards in one major, four in the other"), None),
        spec("Texas", vec![ask("A six-card major and game values (from {texas})?", |e, c| (_L(e, H) >= 5 || _L(e, S) >= 5) && _texas(e, c).is_some())],
             func(_texas), "Texas transfer to game", false, B, None, Some(&["4D", "4H"]),
             shows_pm(|s| (_ntt(s).texas_min, 37), "six+ cards in the major, game"), None),
        spec("Transfer to hearts", vec![ask("Five+ hearts?", |e, _| _L(e, H) >= 5)], CallKind::Bid(2, D), "Jacoby transfer to hearts", true, B, None, None,
             shf(0, 37, vec![(H, (5, 13))], None, "five+ hearts, any strength"), None),
        spec("Transfer to spades", vec![ask("Five+ spades?", |e, _| _L(e, S) >= 5)], CallKind::Bid(2, H), "Jacoby transfer to spades", true, B, None, None,
             shf(0, 37, vec![(S, (5, 13))], None, "five+ spades, any strength"), None),
        spec("4-3-3-3 with the major", vec![ask("4-3-3-3 with a four-card major, below slam values?", _flat_4333)],
             func(|e, c| Some(_flat_answer(e, c))), "no Stayman", false, A, None, Some(&["P", "2NT", "3NT"]),
             Some(Box::new(|s| Shows { hcp: (0, _ntt(s).quant_lo - 1), balanced: Some(true), notes: "4-3-3-3 with a four-card major".into(), ..Default::default() })), None),
        spec("Stayman", vec![ask("A four-card major and at least invitational values ({nt_inv}+)?",
                                 |e, c| e.hcp >= _t(c).invite_lo && (_L(e, S) == 4 || _L(e, H) == 4))],
             CallKind::Bid(2, C), "Stayman, asks for 4cM", true, B, None, None,
             Some(Box::new(|s| Shows { hcp: (_ntt(s).invite_lo, 37), notes: "a four-card major".into(), ..Default::default() })), None),
        spec("Invitational", vec![ask("Invitational values ({nt_inv}-{nt_inv_hi} HCP)?", |e, c| _t(c).invite_lo <= e.hcp && e.hcp <= _t(c).invite_hi)],
             func(|e, c| Some(_invite_answer(e, c))), "2NT invite", false, B, None, Some(&["P", "2NT", "3NT", "3C", "3D"]),
             shows_pm(|s| (_ntt(s).invite_lo, _ntt(s).invite_hi), "no four-card major"), None),
        spec("3NT", vec![ask("Game values ({nt_game}+), below slam?", |e, c| _t(c).game_lo <= e.hcp && e.hcp < _t(c).quant_lo)],
             CallKind::Bid(3, NOTRUMP), "To-play game in NT", false, B, None, None,
             shows_pm(|s| (_ntt(s).game_lo, _ntt(s).quant_lo - 1), "no four-card major"), None),
        spec("4NT quantitative", vec![ask("Slam interest ({nt_quant}-{nt_quant_hi} HCP)?", |e, c| _t(c).quant_lo <= e.hcp && e.hcp <= _t(c).quant_hi)],
             CallKind::Bid(4, NOTRUMP), "Quantitative slam invite", true, B, None, None, shows_pm(|s| (_ntt(s).quant_lo, _ntt(s).quant_hi), ""), None),
        spec("6NT", vec![ask("Slam values ({nt_slam}+)?", |e, c| e.hcp >= _t(c).slam_lo)],
             CallKind::Bid(6, NOTRUMP), "Slam values, no major fit", false, B, None, None, shows_pm(|s| (_ntt(s).slam_lo, 37), ""), None),
        spec("Pass", vec![], CallKind::Pass, "Below invitational values, no 4cM", false, B, None, None, shows_pm(|s| (0, _ntt(s).pass_max), ""), None),
    ]
}

pub fn precision_openings() -> Vec<CallSpec> {
    vec![
        spec("4NT solid minor",
             vec![ask("Does the system play 4NT for a solid minor, and do you hold 8+ solid cards in a minor with 15-22 HCP and at most three cards in each major?",
                      |e, c| _solid_minor_4nt(e, c).is_some())],
             func(_solid_minor_4nt), "Solid-minor 4NT", false, A, None, Some(&["4NT"]),
             shf(15, 22, vec![], None, "8+ solid minor; asks for aces"), None),
        spec("1C on shape",
             vec![ask("14-15 HCP, unbalanced, and HCP + length points (one per card past four) at least 18?",
                      |e, c| 14 <= e.hcp && e.hcp < c.system.strong_open_min_hcp && !e.is_balanced
                          && e.hcp + e.suit_lengths.iter().map(|&x| (x - 4).max(0)).sum::<i64>() >= 18)],
             CallKind::Bid(1, C), "Precision 1C: {hcp} HCP + {lp} length points", true, A, Some("PREC_OPEN_SHAPE"), None,
             shf(14, 37, vec![], None, "strong: 16+ HCP, or 14-15 with a very shapely hand"), None),
        spec("2NT",
             vec![ask("{n2_lo}-{n2_hi} HCP and balanced (no five-card major, no singleton, no bare Qx)?",
                      |e, c| e.hcp >= c.system.strong_open_min_hcp && _two_nt_ok(e, c))],
             CallKind::Bid(2, NOTRUMP), "2NT: {hcp} HCP balanced ({n2_lo}-{n2_hi})", false, B, Some("PREC_2NT_OPEN"), None,
             shs(|s| (s.two_nt_min_hcp, s.two_nt_max_hcp), vec![(S, (2, 4)), (H, (2, 4)), (D, (2, 6)), (C, (2, 6))], Some(true), ""), None),
        spec("1C strong",
             vec![ask("{strong}+ HCP?", |e, c| e.hcp >= c.system.strong_open_min_hcp),
                  ask("Not a balanced hand in the 1NT range?", |e, c| !_strong_nt_band(e, c))],
             CallKind::Bid(1, C), "Precision: {strong}+ HCP, any shape", true, B, None, None,
             shs(|s| (s.strong_open_min_hcp, 37), vec![], None, "artificial and forcing"), None),
        spec("Gambling 3NT",
             vec![ask("A solid seven-card minor and little outside (the gambling 3NT)?",
                      |e, c| (e.hcp < c.system.strong_open_min_hcp || _strong_nt_band(e, c)) && nb_l1a::_gambling_3nt_open(e, c.system).is_some())],
             func(|e, c| nb_l1a::_gambling_3nt_open(e, c.system)), "Gambling 3NT", false, A, None, Some(&["3NT"]), None, None),
        spec("Preempt",
             vec![ask("Fewer than {c2_lo} HCP?", |e, c| e.hcp < c.system.precision_two_clubs_min_hcp),
                  ask("A long suit for a weak two or a preempt? (go to the preempt chart)",
                      |e, c| nb_l1a::_preempt_bid(e, c.state, Some(c.system)).is_some())],
             func(|e, c| nb_l1a::_preempt_bid(e, c.state, Some(c.system))), "Preempt", false, B, None,
             Some(&["2D", "2H", "2S", "3C", "3D", "3H", "3S", "4C", "4D", "4H", "4S", "5C", "5D"]), None,
             Some(Box::new(|call, s| preempt_shows(call, s)))),
        spec("Pass (too weak)",
             vec![ask("Fewer than 10 HCP?", |e, c| e.hcp < 10 && e.hcp < c.system.precision_two_clubs_min_hcp)],
             CallKind::Pass, "", false, B, None, None, shf(0, 9, vec![], None, ""), None),
        spec("1NT",
             vec![ask("{nt_lo}-{nt_hi} HCP (a five-card suit counts one more)?",
                      |e, c| c.system.one_nt_min_hcp <= _nt_pts(e, c) && _nt_pts(e, c) <= c.system.one_nt_max_hcp),
                  ask("Balanced, or 5-3-3-2 with a five-card major the system allows, or a weak 6-3-2-2 minor?", |e, c| _nt_shape_ok(e, c)),
                  ask("No five-card major that is too good (or too weak) for 1NT?", |e, c| !_strong_5m(e, c) && _no_bad_5m(e, c))],
             func(|e, c| Some(_nt_reason(e, c))), "Precision 1NT", true, B, None, Some(&["1NT"]),
             shs(|s| (s.one_nt_min_hcp - 1, s.one_nt_max_hcp), vec![(S, (2, 5)), (H, (2, 5)), (D, (2, 6)), (C, (2, 6))], Some(true), "13 only with a five-card suit"), None),
        spec("2NT (other)",
             vec![ask("{n2_lo}-{n2_hi} HCP, balanced or 5-3-3-2?",
                      |e, c| c.system.two_nt_min_hcp <= e.hcp && e.hcp <= c.system.two_nt_max_hcp && (e.is_balanced || e.is_semi_balanced))],
             CallKind::Bid(2, NOTRUMP), "{n2_lo}-{n2_hi} balanced", false, A, None, None,
             shs(|s| (s.two_nt_min_hcp, s.two_nt_max_hcp), vec![], None, ""), None),
        spec("NAMYATS",
             vec![ask("Does the system play 4C / 4D as transfers to 4H / 4S, with 6-12 HCP and an 8-card major with 5+ HCP in it?",
                      |e, c| c.system.has("open.4minor.south_african_texas") && (6..=12).contains(&e.hcp)
                          && [S, H].iter().any(|&m| _L(e, m) >= 8 && e.suit_hcp[m as usize] >= 5))],
             func(|e, _| {
                 [S, H].into_iter().find(|&m| _L(e, m) >= 8 && e.suit_hcp[m as usize] >= 5).map(|m| {
                     let t = if m == H { C } else { D };
                     bid(4, t, true, &format!("NAMYATS 4{}: 8+ {}, {} HCP", suit_to_char(t), suit_to_char(m), e.hcp))
                 })
             }),
             "NAMYATS", false, A, None, Some(&["4C", "4D"]), None,
             Some(Box::new(|call, _| {
                 Ok(Some(Shows {
                     hcp: (6, 12),
                     lengths: vec![(if call == "4C" { H } else { S }, (8, 13))],
                     notes: "transfer: eight+ cards in the major above".into(),
                     ..Default::default()
                 }))
             }))),
        spec("2C on six clubs (10+)",
             vec![ask("Six+ clubs, longer than either major, {c2_lo}-{c2_hi} HCP (from 10)?",
                      |e, c| _L(e, C) >= 6 && _L(e, C) > _L(e, H).max(_L(e, S)) && 10 <= e.hcp && e.hcp <= c.system.precision_two_clubs_max_hcp)],
             CallKind::Bid(2, C), "Precision 2C: 6+ clubs, {hcp} HCP", true, B, Some("PREC_OPEN_SHAPE"), None,
             shs(|s| (10, s.precision_two_clubs_max_hcp), vec![(C, (6, 13))], None, ""), None),
        spec("1S",
             vec![ask("Opening strength: 12+ HCP, or 10-11 with the Rule of 20 (HCP + the two longest suits)?", _one_major_strength),
                  ask("Five+ spades, at least as many as hearts?", |e, _| _L(e, S) >= 5 && _L(e, S) >= _L(e, H))],
             CallKind::Bid(1, S), "Precision 1S: {hcp} HCP, Rule of 20 = {r20}", true, B, None, None,
             shs(|s| (10, s.one_nt_max_hcp), vec![(S, (5, 13))], None, ""), None),
        spec("1H",
             vec![ask("Opening strength (as for 1S)?", _one_major_strength), ask("Five+ hearts?", |e, _| _L(e, H) >= 5)],
             CallKind::Bid(1, H), "Precision: {c2_lo}-{nt_hi} HCP, 5+ hearts", true, B, None, None,
             shs(|s| (10, s.one_nt_max_hcp), vec![(H, (5, 13)), (S, (0, 6))], None, "spades shorter than hearts"), None),
        spec("2D three-suiter",
             vec![ask("Does the system play 2D as a three-suiter, and do you hold {c2_lo}-{c2_hi} HCP, at most one diamond, and 3+ cards in each major with seven between them?",
                      |e, c| c.system.raw_rules.keys().any(|k| k.starts_with("open.2d.three_suiter"))
                          && c.system.precision_two_clubs_min_hcp <= e.hcp
                          && e.hcp <= c.system.precision_two_clubs_max_hcp
                          && _L(e, D) <= 1 && _L(e, H) + _L(e, S) >= 7 && _L(e, H) >= 3 && _L(e, S) >= 3)],
             func(|e, _| Some(bid(2, D, true, &format!("Precision 2\u{2666} three-suiter: {} HCP, majors {}-{}, short diamond", e.hcp, _L(e, S), _L(e, H))))),
             "Precision 2D three-suiter", false, B, None, Some(&["2D"]),
             shs(|s| (s.precision_two_clubs_min_hcp, s.precision_two_clubs_max_hcp), vec![(D, (0, 1)), (S, (3, 5)), (H, (3, 5))], None, ""), None),
        spec("2C long clubs",
             vec![ask("Six+ clubs and {c2_lo}-{c2_hi} HCP?",
                      |e, c| _L(e, C) >= 6 && c.system.precision_two_clubs_min_hcp <= e.hcp && e.hcp <= c.system.precision_two_clubs_max_hcp)],
             CallKind::Bid(2, C), "Precision: {c2_lo}-{c2_hi}, 6+ clubs", true, B, None, None,
             shs(|s| (s.precision_two_clubs_min_hcp, s.precision_two_clubs_max_hcp), vec![(C, (6, 13))], None, ""), None),
        spec("1D",
             vec![ask("At most the 1D maximum, and either two+ diamonds or an unbalanced hand?",
                      |e, c| e.hcp <= c.system.one_diamond_max_hcp && (_L(e, D) >= 2 || !(e.is_balanced || e.is_semi_balanced))),
                  ask("12+ HCP, or 10-11 with the Rule of 20?", _rule20_1d)],
             CallKind::Bid(1, D), "Precision 1D: {hcp} HCP, Rule of 20 = {r20}", true, B, None, None,
             shs(|s| (10, s.one_diamond_max_hcp), vec![(D, (0, 13)), (S, (0, 4)), (H, (0, 4))], None, "can be short in diamonds"), None),
        spec("1D (11-count 5-3-3-2)",
             vec![ask("At most the 1D maximum, and either two+ diamonds or an unbalanced hand?",
                      |e, c| e.hcp <= c.system.one_diamond_max_hcp && (_L(e, D) >= 2 || !(e.is_balanced || e.is_semi_balanced))),
                  ask("11 HCP 5-3-3-2 with a five-card major or 4+ controls?", _light5332)],
             CallKind::Bid(1, D), "Precision 1D: 11 HCP 5-3-3-2, {ctl} controls", true, A, Some("PREC_OPEN_11_5332"), None, None, None),
        spec("Pass", vec![], CallKind::Pass, "", false, B, None, None, shf(0, 15, vec![], None, ""), None),
    ]
}

pub const FNS: &[(&str, Fun)] = &[];

pub fn precision_shown(name: &str, system: &BiddingSystem) -> Option<Shows> {
    for spec in precision_openings() {
        if spec.name == name {
            if let Some(f) = &spec.shows {
                return Some(f(system));
            }
        }
    }
    None
}

fn sh_box(f: impl Fn(&BiddingSystem) -> Shows + 'static) -> Option<ShowsFn> {
    Some(Box::new(f))
}

pub fn standard_openings(system: Option<&BiddingSystem>) -> Vec<CallSpec> {
    let strong_calls: &[&str] = if system.map_or(true, |s| s.strong_two_majors || s.strong_two_diamonds || s.has("open.2d.strong") || s.benjamin) {
        &["2C", "2D", "2H", "2S"]
    } else {
        &["2C"]
    };
    vec![
        spec("Strong 2C",
             vec![ask("{strong}+ HCP, or a strong unbalanced hand (5+ controls, 5+ quick tricks)?", |e, c| _sayc_strong(e, c).is_some())],
             func(_sayc_strong), "Strong 2C", false, B, None, Some(strong_calls),
             sh_box(|s| Shows { hcp: ((if s.strong_two_majors { 15 } else { s.strong_open_min_hcp - 2 }), 37), notes: "strong, artificial, forcing (Acol: strong twos)".into(), ..Default::default() }),
             None),
        spec("Notrump",
             vec![ask("Balanced (or 5-3-3-2 / 6-3-2-2 the system allows) in a notrump range?", |e, c| _sayc_nt(e, c).is_some())],
             func(_sayc_nt), "notrump", false, B, None, Some(&["1NT", "2NT", "3NT"]),
             sh_box(|s| Shows { hcp: (s.one_nt_min_hcp - 1, 27), notes: "balanced".into(), ..Default::default() }),
             Some(Box::new(|call, s| {
                 Ok(Some(Shows {
                     hcp: if call == "1NT" { (s.one_nt_min_hcp - 1, s.one_nt_max_hcp) } else if call == "2NT" { (s.two_nt_min_hcp, s.two_nt_max_hcp) } else { (25, 27) },
                     notes: "balanced".into(),
                     ..Default::default()
                 }))
             }))),
        spec("Too weak",
             vec![ask("Below the opening line: under 12 and the Rule of 20 fails (no preempt)?", _sayc_too_weak)],
             func(|e, c| nb_l1a::_gambling_3nt_open(e, c.system).or_else(|| Some(passb("Insufficient values")))),
             "Insufficient values", false, B, None, Some(&["P", "3NT"]), None,
             Some(Box::new(|call, _| Ok(if call == "P" { Some(Shows { hcp: (0, 12), ..Default::default() }) } else { None })))),
        spec("Gambling 3NT",
             vec![ask("A solid seven-card minor (gambling 3NT)?", |e, c| nb_l1a::_gambling_3nt_open(e, c.system).is_some())],
             func(|e, c| nb_l1a::_gambling_3nt_open(e, c.system)), "Gambling 3NT", false, A, None, Some(&["3NT"]), None, None),
        spec("Preempt",
             vec![ask("A long suit for a weak two or a preempt? (go to the preempt chart)", |e, c| nb_l1a::_preempt_bid(e, c.state, Some(c.system)).is_some())],
             func(|e, c| nb_l1a::_preempt_bid(e, c.state, Some(c.system))), "Preempt", false, B, None,
             Some(&["2D", "2H", "2S", "3C", "3D", "3H", "3S", "4C", "4D", "4H", "4S", "5C", "5D"]), None,
             Some(Box::new(|call, s| preempt_shows(call, s)))),
        spec("Pass", vec![ask("Fewer than 10 HCP, or under 12 without the Rule of 20?", _sayc_too_weak2)], CallKind::Pass, "", false, B, None, None, shf(0, 11, vec![], None, ""), None),
        spec("Acol 4-4-4-1",
             vec![ask("4-4-4-1 in a four-card-major system?", |e, c| _sayc_acol4441(e, c).is_some())],
             func(_sayc_acol4441), "Acol 4-4-4-1", false, A, None, Some(&["1C", "1D", "1H"]), shf(10, 21, vec![], None, "4-4-4-1"), None),
        spec("1S",
             vec![ask("Five+ spades (four in Acol), at least as many as hearts and the longest minor?",
                      |e, c| _L(e, S) >= _mm(c.system) && _L(e, S) >= _L(e, H) && _L(e, S) >= _sayc_longest_minor(e, c))],
             func(|e, c| Some(bid(1, S, false, &format!("{}+ spades", _mm(c.system))))), "1S", false, B, None, Some(&["1S"]),
             sh_box(|s| Shows { hcp: (10, 21), lengths: vec![(S, (_mm(s), 13))], ..Default::default() }), None),
        spec("1H",
             vec![ask("Five+ hearts (four in Acol), at least as many as the longest minor?",
                      |e, c| _L(e, H) >= _mm(c.system) && _L(e, H) >= _sayc_longest_minor(e, c))],
             func(|e, c| Some(bid(1, H, false, &format!("{}+ hearts", _mm(c.system))))), "1H", false, B, None, Some(&["1H"]),
             sh_box(|s| Shows { hcp: (10, 21), lengths: vec![(H, (_mm(s), 13))], ..Default::default() }), None),
        spec("Strong four-card major, third or fourth seat",
             vec![ask("Third or fourth seat with a four-card major headed by AK or KQ?", |e, c| _sayc_third_seat_major(e, c).is_some())],
             func(_sayc_third_seat_major), "third seat major", false, A, None, Some(&["1H", "1S"]),
             shf(10, 21, vec![], None, "four-card major, third or fourth seat"), None),
        spec("1D (longer)", vec![ask("More diamonds than clubs?", |e, _| _L(e, D) > _L(e, C))], CallKind::Bid(1, D), "Better minor", false, B, None, None,
             shf(10, 21, vec![(D, (3, 13))], None, ""), None),
        spec("1C (longer)", vec![ask("More clubs than diamonds?", |e, _| _L(e, C) > _L(e, D))], CallKind::Bid(1, C), "Better minor", false, B, None, None,
             shf(10, 21, vec![(C, (3, 13))], None, ""), None),
        spec("1D (4-4)", vec![ask("Four-four in the minors?", |e, _| _L(e, C) >= 4)], CallKind::Bid(1, D), "4-4 minors \u{2192} 1D", false, B, None, None,
             shf(10, 21, vec![(D, (4, 13))], None, ""), None),
        spec("1C (3-3)", vec![], CallKind::Bid(1, C), "3-3 minors \u{2192} 1C", false, B, None, None, shf(10, 21, vec![(C, (3, 13))], None, ""), None),
    ]
}
