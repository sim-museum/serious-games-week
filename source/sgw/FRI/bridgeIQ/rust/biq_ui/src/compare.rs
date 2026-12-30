// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rooms::{self, BoardRun};
use crate::view::{rank_text, suit_symbol};
use crate::{CmpErr, CmpLine, CmpRoom, MainWindow};
use biq_core::play::dd_cards::{self, Lost};
use std::collections::HashMap;
use std::sync::Mutex;
use biq_core::models::*;
use slint::{ModelRc, VecModel};

pub fn played(run: &BoardRun) -> Vec<(Seat, Card)> {
    run.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| (((t.leader as usize + i) % 4) as Seat, *c))).collect()
}

pub fn max_step(a: &BoardRun, b: &BoardRun) -> usize {
    played(a).len().max(played(b).len())
}

static LOST_CACHE: Mutex<Option<HashMap<String, Vec<Lost>>>> = Mutex::new(None);

pub fn dd_errors(run: &BoardRun) -> Option<Vec<Lost>> {
    let c = run.contract.as_ref()?;
    if run.hands.iter().any(|h| h.len() != 13) || run.tricks.is_empty() {
        return None;
    }
    let key = format!("{:?}|{:?}|{:?}", run.hands, run.tricks, c.suit);
    if let Some(v) = LOST_CACHE.lock().unwrap().as_ref().and_then(|m| m.get(&key)) {
        return Some(v.clone());
    }
    let hands: [Option<Hand>; 4] = std::array::from_fn(|s| Some(Hand { cards: run.hands[s].clone() }));
    let v = dd_cards::tricks_lost(&hands, &run.tricks, Some(c.suit));
    LOST_CACHE.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, v.clone());
    Some(v)
}

pub fn error_text(d: &Lost) -> String {
    let seat = ["North", "East", "South", "West"][d.seat as usize % 4];
    let head = format!("Trick {}, {}: {}{} (cost {} trick{})", d.trick, seat, suit_symbol(d.card.suit), rank_text(d.card.rank), d.lost, if d.lost == 1 { "" } else { "s" });
    let names: Vec<String> = d.best.iter().map(|c| format!("{}{}", suit_symbol(c.suit), rank_text(c.rank))).collect();
    let pref = match names.len() {
        0 => return head,
        1 => names[0].clone(),
        2..=4 => format!("{} or {}", names[..names.len() - 1].join(", "), names[names.len() - 1]),
        n => format!("{}, {} or {} more", names[..2].join(", "), names[2], n - 3),
    };
    format!("{head} - double dummy preferred {pref}")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Panel {
    pub title: String,
    pub head: String,
    pub systems: String,
    pub hands: [[String; 4]; 4],
    pub trick: [Option<Card>; 4],
    pub trick_label: String,
    pub won_ns: usize,
    pub won_ew: usize,
    pub auction: Vec<(String, i32)>,
    pub note: String,
    pub dd: String,
    pub errors: Vec<(String, usize, bool)>,
    pub err_note: String,
    pub hl: i32,
}

fn call_cell(b: &Bid) -> (String, i32) {
    if b.is_pass {
        ("Pass".into(), 5)
    } else if b.is_double {
        ("X".into(), 6)
    } else if b.is_redouble {
        ("XX".into(), 7)
    } else {
        let s = b.suit.unwrap_or(NOTRUMP);
        (format!("{}{}", b.level, suit_symbol(s)), if s == NOTRUMP { 4 } else { s as i32 })
    }
}

pub const GRID_SEATS: [Seat; 4] = [WEST, NORTH, EAST, SOUTH];

pub fn auction_cells(auction: &[Bid], dealer: Seat) -> Vec<(String, i32)> {
    let mut v: Vec<(String, i32)> = GRID_SEATS.iter().map(|&s| (["North", "East", "South", "West"][s as usize].to_string(), 5)).collect();
    let offset = GRID_SEATS.iter().position(|&s| s == dealer).unwrap_or(0);
    for _ in 0..offset {
        v.push((String::new(), 5));
    }
    v.extend(auction.iter().map(call_cell));
    v
}

pub fn panel(run: &BoardRun, title: &str, dealer: Seat, step: usize) -> Panel {
    let cards = played(run);
    let n = step.min(cards.len());
    let mut hands: [Vec<Card>; 4] = run.hands.clone();
    for (seat, c) in &cards[..n] {
        hands[*seat as usize].retain(|x| x != c);
    }
    let mut p = Panel { title: title.to_string(), ..Default::default() };
    for seat in 0..4 {
        for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            let mut cs: Vec<&Card> = hands[seat].iter().filter(|c| c.suit == su).collect();
            cs.sort_by_key(|c| c.rank);
            let t: String = if cs.is_empty() { "-".into() } else { cs.iter().map(|c| rank_text(c.rank)).collect::<Vec<_>>().join("") };
            p.hands[seat][su as usize] = format!("{} {}", suit_symbol(su), t);
        }
    }
    p.head = match &run.contract {
        Some(c) => {
            let d = run.declarer_tricks - c.target_tricks() as i64;
            let r = if d > 0 { format!("+{d}") } else if d == 0 { "=".to_string() } else { d.to_string() };
            format!("{} by {}: {} tricks ({}), N/S {:+}", c.to_str(), seat_to_char(c.declarer), run.declarer_tricks, r, run.ns_score)
        }
        None => "Passed out, N/S 0".to_string(),
    };
    let vul = match run.vulnerability {
        Some(Vulnerability::NS) => "N-S",
        Some(Vulnerability::EW) => "E-W",
        Some(Vulnerability::Both) => "Both",
        _ => "None",
    };
    let sys = if run.ns_system.is_empty() && run.ew_system.is_empty() { String::new() } else { format!(", N/S {}, E/W {}", biq_core::bidding_systems::display_name(&run.ns_system), biq_core::bidding_systems::display_name(&run.ew_system)) };
    p.systems = format!("Dealer {}, Vul {}{}", seat_to_char(dealer), vul, sys);
    let done = n / 4;
    let r = n % 4;
    let (shown, label): (Option<&Trick>, String) = if r > 0 {
        let t = run.tricks.get(done);
        (t, format!("Trick {} (card {} of 4)", done + 1, r))
    } else if n > 0 {
        let t = run.tricks.get(done - 1);
        let w = t.and_then(|t| t.winner).map(|w| format!(", won by {}", seat_to_char(w))).unwrap_or_default();
        (t, format!("Trick {done}{w}"))
    } else {
        let lead = run.tricks.first().map(|t| format!("Opening lead: {}", seat_to_char(t.leader))).unwrap_or_default();
        (None, lead)
    };
    if let Some(t) = shown {
        let k = if r > 0 { r } else { t.cards.len() };
        for (i, c) in t.cards.iter().enumerate().take(k) {
            p.trick[(t.leader as usize + i) % 4] = Some(*c);
        }
    }
    p.trick_label = label;
    for t in run.tricks.iter().take(done) {
        match t.winner {
            Some(w) if seat_is_ns(w) => p.won_ns += 1,
            Some(_) => p.won_ew += 1,
            None => {}
        }
    }
    p.auction = auction_cells(&run.auction, dealer);
    p.dd = dd_text(run, n);
    p.hl = -1;
    match dd_errors(run) {
        Some(v) if v.is_empty() => p.err_note = "No double-dummy errors.".into(),
        Some(v) => {
            let mark = v.iter().position(|d| d.step as usize == n).or_else(|| v.iter().position(|d| d.step as usize + 1 == n));
            for (i, d) in v.iter().enumerate() {
                let before = d.step as usize;
                if before + 1 == n {
                    p.hl = d.seat as i32;
                }
                p.errors.push((error_text(d), before, mark == Some(i)));
            }
        }
        None => p.err_note = if run.contract.is_none() { "Passed out: no play to check.".into() } else { "No double-dummy check: not all four hands are known.".into() },
    }
    if n == cards.len() {
        if let Some(c) = &run.contract {
            if run.tricks.len() < 13 {
                p.note = format!("Claimed: declarer took {} tricks ({} played out).", run.declarer_tricks, run.tricks.len());
                let _ = c;
            }
        }
    }
    p
}

pub fn dd_text(run: &BoardRun, n: usize) -> String {
    let Some(c) = &run.contract else { return String::new() };
    if run.hands.iter().any(|h| h.len() != 13) || n >= run.tricks.iter().map(|t| t.cards.len()).sum::<usize>() {
        return String::new();
    }
    let hands: [Option<Hand>; 4] = std::array::from_fn(|s| Some(Hand { cards: run.hands[s].clone() }));
    let Some((seat, mut v)) = biq_core::play::dd_cards::card_tricks(&hands, &run.tricks, n as i64, Some(c.suit)) else { return String::new() };
    v.sort_by_key(|(c, _)| (c.suit, c.rank));
    let best = v.iter().map(|(_, t)| *t).max().unwrap_or(0);
    let cards: Vec<String> = v.iter().map(|(c, t)| format!("{}{} {}{}", suit_symbol(c.suit), rank_text(c.rank), t, if *t == best { "*" } else { "" })).collect();
    format!("Double dummy, {} to play (tricks for {}; * = best): {}", seat_to_char(seat), if seat_is_ns(seat) { "N/S" } else { "E/W" }, cards.join("  "))
}

pub fn summary(open: &BoardRun, closed: &BoardRun, human_ns: bool) -> String {
    let swing = rooms::swing_ns(open.ns_score, closed.ns_score);
    let mine = if human_ns { swing } else { -swing };
    let verdict = biq_core::ai_analysis::room_verdict(open.ns_score, closed.ns_score);
    format!("Open room N/S {:+}, closed room N/S {:+}: swing {:+} IMP for your side ({}). Verdict: {}.", open.ns_score, closed.ns_score, mine, if human_ns { "N/S" } else { "E/W" }, verdict)
}

fn room_of(p: &Panel) -> CmpRoom {
    let mut hands = Vec::new();
    for seat in 0..4 {
        for su in 0..4 {
            hands.push(CmpLine { text: p.hands[seat][su].clone().into(), suit: su as i32 });
        }
    }
    let trick: Vec<CmpLine> = (0..4).map(|s| match p.trick[s] {
        Some(c) => CmpLine { text: format!("{}{}", suit_symbol(c.suit), rank_text(c.rank)).into(), suit: c.suit as i32 },
        None => CmpLine { text: "".into(), suit: 5 },
    }).collect();
    let auction: Vec<CmpLine> = p.auction.iter().map(|(t, s)| CmpLine { text: t.clone().into(), suit: *s }).collect();
    CmpRoom {
        title: p.title.clone().into(),
        head: p.head.clone().into(),
        systems: p.systems.clone().into(),
        hands: ModelRc::new(VecModel::from(hands)),
        trick: ModelRc::new(VecModel::from(trick)),
        trick_label: p.trick_label.clone().into(),
        won: format!("Tricks won: N/S {}, E/W {}", p.won_ns, p.won_ew).into(),
        auction: ModelRc::new(VecModel::from(auction)),
        note: p.note.clone().into(),
        dd: p.dd.clone().into(),
        errors: ModelRc::new(VecModel::from(p.errors.iter().map(|(t, _, sel)| CmpErr { text: t.clone().into(), sel: *sel }).collect::<Vec<_>>())),
        err_note: p.err_note.clone().into(),
        hl: p.hl,
    }
}

pub fn push(w: &MainWindow, shown: Option<(&Panel, &Panel, String, usize, usize, usize)>) {
    match shown {
        None => w.set_cmp_open(false),
        Some((l, r, summary, step, step_closed, max)) => {
            w.set_cmp_left(room_of(l));
            w.set_cmp_right(room_of(r));
            w.set_cmp_summary(summary.into());
            let tr = |n: usize| ((n.max(1) - 1) / 4 + 1).min(max.div_ceil(4).max(1));
            if step == step_closed {
                w.set_cmp_pos(format!("Card {step}/{max}  Trick {}/{}", tr(step), max.div_ceil(4).max(1)).into());
            } else {
                w.set_cmp_pos(format!("Card: open {step}, closed {step_closed}").into());
            }
            w.set_cmp_can_prev(step > 0 || step_closed > 0);
            w.set_cmp_can_next(step < max || step_closed < max);
            w.set_cmp_open(true);
        }
    }
}
