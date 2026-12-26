// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::view::{rank_text, suit_symbol, SEAT_NAMES};
use biq_core::dds::{self, DdTable};
use biq_core::game::Game;
use biq_core::hand_evaluation as he;
use biq_core::models::*;
use biq_core::play::dd_cards::{self, Lost};
use slint::Color;

const INK: Color = Color::from_rgb_u8(0x20, 0x20, 0x20);
const GREY: Color = Color::from_rgb_u8(0x90, 0x90, 0x90);
const RED: Color = Color::from_rgb_u8(0xc6, 0x28, 0x28);
const GREEN: Color = Color::from_rgb_u8(0x0b, 0x7a, 0x0b);

#[derive(Clone, Debug)]
pub struct DdInfo {
    pub table: DdTable,
    pub par_score: String,
    pub par_contracts: String,
}

pub fn vul_mode(v: Vulnerability) -> i32 {
    match v {
        Vulnerability::None => 0,
        Vulnerability::Both => 1,
        Vulnerability::NS => 2,
        Vulnerability::EW => 3,
    }
}

pub fn deal_pbn(original: &[Vec<Card>; 4]) -> String {
    let mut masks = [0u64; 4];
    for s in 0..4 {
        for c in &original[s] {
            masks[s] |= 1u64 << c.code52();
        }
    }
    dd_cards::pbn_of(&masks)
}

pub fn compute_dd(original: &[Vec<Card>; 4], vul: Vulnerability) -> Result<DdInfo, String> {
    let (table, par_score, par_contracts) = dds::solve_dd_table_par_text(&deal_pbn(original), vul_mode(vul))?;
    Ok(DdInfo { table, par_score, par_contracts })
}

#[derive(Clone, Debug, Default)]
pub struct Steps {
    pub steps: Vec<Option<(Seat, Vec<(Card, i32)>)>>,
    pub lost: Vec<Lost>,
}

pub fn compute_steps(original: &[Vec<Card>; 4], tricks: &[Trick], trump: Option<Suit>) -> Steps {
    let hands: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: original[s].clone() }));
    let n: usize = tricks.iter().map(|t| t.cards.len()).sum();
    let steps = (0..n).map(|s| dd_cards::card_tricks(&hands, tricks, s as i64, trump)).collect();
    let lost = dd_cards::tricks_lost(&hands, tricks, trump);
    Steps { steps, lost }
}

pub fn trump_of(g: &Game) -> Option<Suit> {
    g.contract.map(|c| c.suit)
}

#[derive(Clone, Debug, Default)]
pub struct AfterData {
    pub epoch: u64,
    pub dd: Option<Result<DdInfo, String>>,
    pub steps: Option<Steps>,
}

pub fn par_words(score: &str, contracts: &str) -> (String, String) {
    fn side(s: &str) -> &str {
        match s {
            "NS" => "North-South",
            "EW" => "East-West",
            o => o,
        }
    }
    let mut it = score.split_whitespace();
    let a = it.next().unwrap_or("");
    let b = it.next().unwrap_or("");
    let s = if b.is_empty() || b == "0" { "0 (no side scores)".to_string() } else { format!("{} {}", side(a), if b.starts_with('-') || b.starts_with('+') { b.to_string() } else { format!("+{b}") }) };
    let body = contracts.split_once(':').map(|(_, r)| r).unwrap_or(contracts);
    let mut lines = vec![];
    for item in body.split(';') {
        let mut w = item.split_whitespace();
        let (Some(sd), Some(c)) = (w.next(), w.next()) else { continue };
        let mut chars = c.chars().peekable();
        let lvl: String = std::iter::from_fn(|| chars.next_if(|x| x.is_ascii_digit())).collect();
        let rest: String = chars.collect();
        let (strain, tail) = if let Some(r) = rest.strip_prefix("NT") {
            ("NT".to_string(), r.to_string())
        } else {
            let mut cs = rest.chars();
            let f = cs.next().unwrap_or(' ');
            let t: String = cs.collect();
            (match f {
                'S' => "♠".to_string(),
                'H' => "♥".to_string(),
                'D' => "♦".to_string(),
                'C' => "♣".to_string(),
                'N' => "NT".to_string(),
                o => o.to_string(),
            }, t)
        };
        let lvl = if lvl.len() > 1 { format!("{}-{}", &lvl[..1], &lvl[lvl.len() - 1..]) } else { lvl };
        lines.push(format!("{} {}{}{}", side(sd), lvl, strain, tail));
    }
    (s, lines.join("\n"))
}

#[derive(Clone, Debug, Default)]
pub struct ScoreView {
    pub banner: String,
    pub contract: String,
    pub result: String,
    pub result_color: Option<Color>,
    pub score: String,
    pub score_color: Option<Color>,
    pub cells: Vec<String>,
    pub hi: i32,
    pub state: String,
    pub par_text: String,
}

pub fn score_view(g: &Game, after: &AfterData) -> ScoreView {
    let mut v = ScoreView { hi: -1, ..Default::default() };
    match g.outcome.as_ref().and_then(|o| o.contract.map(|c| (o, c))) {
        None => {
            v.banner = "Passed out: all four players passed. No score for this board.".into();
            v.contract = "Passed out".into();
            v.result = "-".into();
            v.score = "0".into();
        }
        Some((o, c)) => {
            let target = c.target_tricks() as i64;
            let made = o.declarer_tricks;
            let seat_name = SEAT_NAMES[c.declarer as usize];
            let result_str = if made >= target { if made == target { "Made".to_string() } else { format!("+{}", made - target) } } else { format!("-{}", target - made) };
            let spelled = |n: i64| ["", "one", "two", "three", "four", "five", "six", "seven"].get(n as usize).map(|s| s.to_string()).unwrap_or(n.to_string());
            v.banner = if made < target {
                let n = target - made;
                format!("playing finished: {seat_name} was set {} {} in {}", spelled(n), if n == 1 { "trick" } else { "tricks" }, c.to_str())
            } else if made > target {
                format!("playing finished: {seat_name} made {} {result_str} overtricks", c.to_str())
            } else {
                format!("playing finished: {seat_name} made {}", c.to_str())
            };
            v.contract = format!("{} by {}", c.to_str(), seat_to_char(c.declarer));
            v.result_color = Some(if result_str.starts_with('-') { Color::from_rgb_u8(0xcc, 0, 0) } else { Color::from_rgb_u8(0, 0xaa, 0) });
            v.result = result_str;
            let sc = o.ns_score;
            v.score = if sc != 0 { format!("{sc:+}") } else { "0".into() };
            v.score_color = Some(if sc > 0 { Color::from_rgb_u8(0, 0xaa, 0) } else if sc < 0 { Color::from_rgb_u8(0xcc, 0, 0) } else { INK });
        }
    }
    match &after.dd {
        None => {
            v.state = "Computing the double-dummy table ...".into();
            v.cells = vec![String::new(); 20];
            v.par_text = "...".into();
        }
        Some(Err(e)) => {
            v.state = format!("Double-dummy table failed: {e}");
            v.cells = vec![String::new(); 20];
            v.par_text = "-".into();
        }
        Some(Ok(d)) => {
            for seat in 0..4 {
                for col in [4usize, 0, 1, 2, 3] {
                    v.cells.push(d.table[seat][col].map(|n| n.to_string()).unwrap_or("-".into()));
                }
            }
            if let Some(c) = g.contract {
                let col = if c.suit == NOTRUMP { 0 } else { c.suit as i32 + 1 };
                v.hi = c.declarer as i32 * 5 + col;
            }
            let (s, c) = par_words(&d.par_score, &d.par_contracts);
            v.par_text = if c.is_empty() { s } else { format!("{s}\n{c}") };
        }
    }
    v
}

#[derive(Clone, Copy, Debug)]
pub struct Review {
    pub pos: usize,
    pub dd: bool,
    pub first_error: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mark {
    pub lost: bool,
    pub badge: String,
    pub kind: i32,
}

#[derive(Clone, Debug)]
pub struct RowSpec {
    pub text: String,
    pub color: Color,
    pub bold: bool,
    pub step: i32,
    pub cur: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReviewView {
    pub pos: usize,
    pub max: usize,
    pub pos_text: String,
    pub action: String,
    pub rows: Vec<RowSpec>,
    pub hands: [Vec<(Card, Mark)>; 4],
    pub trick: Vec<(Seat, Card, Mark)>,
    pub trick_text: String,
    pub dd: bool,
    pub can_prev: bool,
    pub can_next: bool,
    pub can_prev_trick: bool,
    pub can_next_trick: bool,
    pub can_next_dd: bool,
}

fn card_text(c: Card) -> String {
    format!("{}{}", suit_symbol(c.suit), rank_text(c.rank))
}

fn call_word(b: &Bid) -> String {
    crate::view::call_text(b).0
}

pub fn played(g: &Game) -> Vec<(Seat, Card)> {
    g.board.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| (((t.leader as usize + i) % 4) as Seat, *c))).collect()
}

pub fn max_pos(g: &Game) -> usize {
    g.board.auction.len() + played(g).len()
}

fn value_at(steps: &Steps, step: usize, seat: Seat, card: Card) -> Option<(i32, i32)> {
    let (tp, list) = steps.steps.get(step)?.as_ref()?;
    if *tp != seat {
        return None;
    }
    let top = list.iter().map(|(_, v)| *v).max()?;
    let v = list.iter().find(|(c, _)| *c == card).map(|(_, v)| *v)?;
    Some((top, v))
}

pub fn review_view(g: &Game, rv: &Review, after: &AfterData) -> ReviewView {
    let a = g.board.auction.len();
    let plays = played(g);
    let n = plays.len();
    let max = a + n;
    let pos = rv.pos.min(max);
    let step = pos.saturating_sub(a);
    let steps = after.steps.as_ref();
    let mut rem = g.original.clone();
    for (s, c) in plays.iter().take(step) {
        if let Some(p) = rem[*s as usize].iter().position(|x| x == c) {
            rem[*s as usize].remove(p);
        }
    }
    let lost_of = |seat: Seat, card: Card| -> Option<&Lost> { steps.and_then(|st| st.lost.iter().find(|d| d.seat == seat && d.card == card)) };
    let mut out = ReviewView { pos, max, dd: rv.dd, ..Default::default() };

    for seat in 0..4usize {
        let mut v = vec![];
        for &c in &rem[seat] {
            let mut m = Mark { lost: lost_of(seat as Seat, c).is_some(), ..Default::default() };
            if rv.dd {
                if let Some(st) = steps {
                    if let Some((top, val)) = value_at(st, step, seat as Seat, c) {
                        m.badge = val.to_string();
                        m.kind = if val == top { 1 } else { 2 };
                    }
                }
            }
            v.push((c, m));
        }
        out.hands[seat] = v;
    }

    if step > 0 && n > 0 {
        let ti = (step - 1) / 4;
        if let Some(t) = g.board.tricks.get(ti) {
            let k = (step - ti * 4).min(t.cards.len());
            for j in 0..k {
                let seat = ((t.leader as usize + j) % 4) as Seat;
                let c = t.cards[j];
                let mut m = Mark::default();
                if let Some(d) = lost_of(seat, c) {
                    m.lost = true;
                    m.badge = format!("-{}", d.lost);
                    m.kind = 2;
                } else if rv.dd {
                    if let Some(st) = steps {
                        if value_at(st, ti * 4 + j, seat, c).is_some() {
                            m.badge = "0".into();
                            m.kind = 1;
                        }
                    }
                }
                out.trick.push((seat, c, m));
            }
            out.trick_text = if k == 4 {
                format!("Trick {}: led by {}, won by {}", ti + 1, SEAT_NAMES[t.leader as usize], t.winner.map(|w| SEAT_NAMES[w as usize]).unwrap_or("?"))
            } else {
                format!("Trick {}: led by {}", ti + 1, SEAT_NAMES[t.leader as usize])
            };
        }
    }

    out.pos_text = format!("Position: {pos} / {max}");
    out.action = if pos == 0 {
        "Start of deal".into()
    } else if pos <= a {
        let seat = ((g.board.dealer as usize + pos - 1) % 4) as Seat;
        format!("Bid {}: {} {}", pos, seat_to_char(seat), call_word(&g.board.auction[pos - 1]))
    } else {
        let (seat, c) = plays[step - 1];
        let mut t = format!("Trick {}, card {}: {} {}", (step - 1) / 4 + 1, (step - 1) % 4 + 1, seat_to_char(seat), card_text(c));
        if let Some(d) = lost_of(seat, c) {
            t.push_str(&format!("  (costs {})", d.lost));
        }
        t
    };

    let mut rows = vec![RowSpec { text: format!("Auction (dealer {})", seat_to_char(g.board.dealer)), color: INK, bold: true, step: -1, cur: false }];
    let calls = &g.board.auction;
    for r in 0..calls.len().div_ceil(4) {
        let mut parts = vec![];
        let mut all = true;
        for j in (r * 4)..((r + 1) * 4).min(calls.len()) {
            let seat = ((g.board.dealer as usize + j) % 4) as Seat;
            if j < pos {
                parts.push(format!("{} {}", seat_to_char(seat), call_word(&calls[j])));
            } else {
                all = false;
                parts.push(format!("{} ?", seat_to_char(seat)));
            }
        }
        rows.push(RowSpec { text: parts.join("   "), color: if all { INK } else { GREY }, bold: false, step: -1, cur: pos > r * 4 && pos <= (r + 1) * 4 && pos <= a });
    }
    rows.push(RowSpec { text: "Play".into(), color: INK, bold: true, step: -1, cur: false });
    let mut gi = 0usize;
    for (ti, t) in g.board.tricks.iter().enumerate() {
        let mut parts = vec![];
        let mut lost_here = false;
        for (j, c) in t.cards.iter().enumerate() {
            let seat = ((t.leader as usize + j) % 4) as Seat;
            if gi + j < step {
                let mut s = format!("{} {}", seat_to_char(seat), card_text(*c));
                if let Some(d) = lost_of(seat, *c) {
                    s.push_str(&format!(" [-{}]", d.lost));
                    lost_here = true;
                }
                parts.push(s);
            } else {
                parts.push(format!("{} ?", seat_to_char(seat)));
            }
        }
        let done = gi + t.cards.len() <= step;
        let mut text = format!("{:>2}  {}", ti + 1, parts.join("  "));
        if done {
            text.push_str(&format!("   -> {}", t.winner.map(seat_to_char).unwrap_or('?')));
        }
        let is_cur = step > 0 && (step - 1) / 4 == ti;
        rows.push(RowSpec { text, color: if gi + 1 > step { GREY } else if lost_here { RED } else { INK }, bold: false, step: ((ti + 1) * 4).min(n) as i32, cur: is_cur });
        gi += t.cards.len();
    }
    match steps {
        None => rows.push(RowSpec { text: "Checking every card double dummy ...".into(), color: GREY, bold: false, step: -1, cur: false }),
        Some(st) if st.lost.is_empty() => rows.push(RowSpec { text: "Every card was double-dummy optimal.".into(), color: GREEN, bold: true, step: -1, cur: false }),
        Some(st) => {
            rows.push(RowSpec { text: format!("Not double-dummy optimal ({}):", st.lost.len()), color: INK, bold: true, step: -1, cur: false });
            for d in &st.lost {
                let best = d.best.iter().take(4).map(|c| card_text(*c)).collect::<Vec<_>>().join(", ");
                rows.push(RowSpec {
                    text: format!("Trick {}, {} {}: -{} trick{} (best {})", d.trick, seat_to_char(d.seat), card_text(d.card), d.lost, if d.lost > 1 { "s" } else { "" }, best),
                    color: RED,
                    bold: false,
                    step: d.step as i32,
                    cur: pos >= a && d.step as usize == step && step < n,
                });
            }
        }
    }
    out.rows = rows;

    let cur_step: i64 = if pos >= a { step as i64 } else { -1 };
    out.can_next_dd = steps.map(|st| st.lost.iter().any(|d| d.step > cur_step)).unwrap_or(false);
    out.can_prev = pos > 0;
    out.can_next = pos < max;
    out.can_prev_trick = pos > a;
    out.can_next_trick = pos < max && n > 0;
    out
}

pub fn nav_target(g: &Game, after: &AfterData, pos: usize, kind: i32) -> usize {
    let a = g.board.auction.len();
    let max = max_pos(g);
    let pos = pos.min(max);
    match kind {
        0 => 0,
        1 => {
            if pos <= a {
                0
            } else {
                let cards_in = pos - a;
                let cur = (cards_in - 1) / 4;
                if cur == 0 { a } else { (a + cur * 4).min(max) }
            }
        }
        2 => pos.saturating_sub(1),
        3 => (pos + 1).min(max),
        4 => {
            if pos <= a {
                (a + 4).min(max)
            } else {
                let cards_in = pos - a;
                let cur = (cards_in - 1) / 4;
                (a + (cur + 2) * 4).min(max)
            }
        }
        5 => max,
        6 => {
            let cur: i64 = if pos >= a { (pos - a) as i64 } else { -1 };
            match after.steps.as_ref().and_then(|st| st.lost.iter().map(|d| d.step).filter(|s| *s > cur).min()) {
                Some(s) => a + s as usize,
                None => pos,
            }
        }
        _ => pos,
    }
}

fn suits_line(cards: &[Card]) -> String {
    let mut out = vec![];
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        let mut cs: Vec<&Card> = cards.iter().filter(|c| c.suit == su).collect();
        cs.sort_by_key(|c| c.rank);
        let t: String = if cs.is_empty() { "-".into() } else { cs.iter().map(|c| rank_text(c.rank)).collect::<Vec<_>>().join("") };
        out.push(format!("{} {}", suit_symbol(su), t));
    }
    out.join("   ")
}

fn rng(t: (f64, f64, f64), digits: usize) -> String {
    if t.0 == t.2 {
        format!("{:.*}", digits, t.1)
    } else {
        format!("{:.0} - {:.*} - {:.0}", t.0, digits.max(1), t.1, t.2)
    }
}

pub fn eval_text(v: &he::View, asker: Seat, about: Seat, bid_round: usize) -> (String, String) {
    let title = format!("Bidround {}: {}'s evaluation of {}'s hand", bid_round, SEAT_NAMES[asker as usize], SEAT_NAMES[about as usize]);
    if v.samples == 0 {
        return (title, format!("{} has no consistent picture of {}'s hand.", SEAT_NAMES[asker as usize], SEAT_NAMES[about as usize]));
    }
    let mut t = String::new();
    if v.exact {
        t.push_str("A hand that can be seen: its own 13 cards.\n");
        if let Some(h) = &v.hand {
            t.push_str(&format!("{}\n", suits_line(h)));
        }
    } else {
        t.push_str(&format!(
            "Not seen: {}'s belief over {} layouts of the unseen cards that fit the calls and the play{}.\n",
            SEAT_NAMES[asker as usize],
            v.samples,
            if v.relaxed { " (the loosened fallback)" } else { "" }
        ));
    }
    t.push('\n');
    t.push_str(&format!("HP (high card points)   min - exp - max:  {}\n", rng(v.hp, 1)));
    let lens_avg = |i: usize| v.lens_hp.iter().map(|(_, l)| l[i] as f64).sum::<f64>() / v.lens_hp.len() as f64;
    let lp = v.lens_hp.iter().map(|(_, l)| he::length_points(l) as f64).sum::<f64>() / v.lens_hp.len() as f64;
    t.push_str(&format!("LP (length points)      expected:  {:.1}\n", lp));
    let mut tps = vec![];
    for (name, trump) in [("NT", None), ("♠", Some(SPADES)), ("♥", Some(HEARTS)), ("♦", Some(DIAMONDS)), ("♣", Some(CLUBS))] {
        let e = v.lens_hp.iter().map(|(hp, l)| he::total_points(*hp, l, trump) as f64).sum::<f64>() / v.lens_hp.len() as f64;
        tps.push(format!("{name} {e:.1}"));
    }
    t.push_str(&format!("TP (total points) by trump:  {}\n", tps.join("   ")));
    t.push_str(&format!("Aces:  {}     Kings:  {}\n", rng(v.aces, 1), rng(v.kings, 1)));
    t.push_str(&format!("Void: {:.0}%     Singleton: {:.0}%\n\n", v.p_void * 100.0, v.p_single * 100.0));
    t.push_str(&format!("{:<5}{:<26}{:>7}{:>7}{:>7}{:>7}   {}\n", "Suit", "Length (min - exp - max)", "HP exp", "A", "K", "Q", "Stopper"));
    for (i, su) in [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().enumerate() {
        let s = &v.suits[i];
        let stop = if s.stop >= 0.995 { "yes" } else if s.stop <= 0.005 { "no" } else { "half" };
        let _ = lens_avg(i);
        t.push_str(&format!(
            "{:<5}{:<26}{:>7.1}{:>6.0}%{:>6.0}%{:>6.0}%   {}\n",
            suit_symbol(su),
            rng(s.len, 1),
            s.hp_exp,
            s.p_a * 100.0,
            s.p_k * 100.0,
            s.p_q * 100.0,
            stop
        ));
    }
    if !v.reasons.is_empty() {
        t.push_str("\nWhat the calls and the play showed:\n");
        for r in &v.reasons {
            t.push_str(&format!("  - {r}\n"));
        }
    }
    (title, t)
}
