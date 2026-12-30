// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::FinishedBoard;
use biq_core::ai_analysis::{bid_symbol, suit_symbol_text};
use biq_core::bidder::nb_top::decide_bid;
use biq_core::bidder_base::{evaluate_hand, parse_auction};
use biq_core::game::{Env, Settings};
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Good,
    Bad,
    Neutral,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Good => "good",
            Status::Bad => "bad",
            Status::Neutral => "neutral",
        }
    }
}

#[derive(Clone, Debug)]
pub struct EvalRow {
    pub key: String,
    pub label: String,
    pub status: Status,
    pub detail: String,
}

#[derive(Clone, Copy, Debug)]
pub struct Opts {
    pub auction: bool,
    pub cards: bool,
    pub seat: Seat,
}

impl Default for Opts {
    fn default() -> Self {
        Opts { auction: false, cards: true, seat: SOUTH }
    }
}

pub fn fmt_card(c: Card) -> String {
    format!("{} {}", suit_symbol_text(c.suit), rank_to_char(c.rank))
}

pub fn system_call(fb: &FinishedBoard, env: &Env, settings: &Settings, i: usize) -> String {
    let dealer = fb.board.dealer;
    let seat = ((dealer as usize + i) % 4) as Seat;
    let hand = Hand { cards: fb.original[seat as usize].clone() };
    if hand.cards.is_empty() {
        return String::new();
    }
    let system = crate::view::system_of(env, settings, seat);
    let state = parse_auction(seat, dealer, &fb.board.auction[..i], fb.board.vul());
    match decide_bid(&env.data_dir, &state, &evaluate_hand(&hand), &system, None) {
        Ok(b) => {
            let why: String = b.explanation.split(" [").next().unwrap_or("").chars().take(160).collect();
            if why.is_empty() { bid_symbol(&b) } else { format!("{} ({})", bid_symbol(&b), why) }
        }
        Err(_) => String::new(),
    }
}

pub fn system_note(entry: Option<(&str, &str)>, text: &str) -> String {
    let Some((sysc, played)) = entry else { return text.to_string() };
    let sys_call = sysc.split(" (").next().unwrap_or("").trim();
    if sys_call == played.trim() { text.to_string() } else { format!("System: {sysc}. {text}") }
}

pub fn dd_grade(status: Status, detail: &str, lost: Option<(i32, &[Card])>) -> (Status, String) {
    let Some((n, best)) = lost else { return (status, detail.to_string()) };
    if n > 0 {
        let b: Vec<String> = best.iter().take(3).map(|c| fmt_card(*c)).collect();
        let tag = if b.is_empty() { format!("DD \u{2212}{n}: ") } else { format!("DD \u{2212}{n} (best {}): ", b.join(", ")) };
        return (if status != Status::Neutral { Status::Bad } else { Status::Neutral }, format!("{tag}{detail}"));
    }
    if status == Status::Bad {
        return (Status::Neutral, format!("DD optimal (no trick lost). The doubt: {detail}"));
    }
    (status, detail.to_string())
}

fn base_call(played: &str, sys: &str) -> (Status, String) {
    if sys.is_empty() {
        return (Status::Neutral, "no system call to compare with".into());
    }
    let sys_call = sys.split(" (").next().unwrap_or("").trim();
    if sys_call == played.trim() { (Status::Good, "the system's own call".into()) } else { (Status::Neutral, format!("You called {played}.")) }
}

pub fn base_card(lost: Option<(i32, &[Card])>) -> (Status, String) {
    match lost {
        None => (Status::Neutral, "not checked: no double-dummy result".into()),
        Some((n, _)) if n > 0 => (Status::Good, format!("This card gave away {n} trick{}.", if n > 1 { "s" } else { "" })),
        Some(_) => (Status::Good, "optimal".into()),
    }
}

pub fn evaluate(fb: &FinishedBoard, env: &Env, settings: &Settings, lost: Option<&[Lost]>, o: Opts) -> Vec<EvalRow> {
    let mut rows = vec![];
    let dealer = fb.board.dealer;
    if o.auction {
        settings.begin_auction(env);
    }
    if o.auction {
        for (i, b) in fb.board.auction.iter().enumerate() {
            if ((dealer as usize + i) % 4) as Seat != o.seat {
                continue;
            }
            let key = format!("#{:02}", i + 1);
            let played = bid_symbol(b);
            let sys = system_call(fb, env, settings, i);
            let (st, text) = base_call(&played, &sys);
            let text = system_note(if sys.is_empty() { None } else { Some((&sys, &played)) }, &text);
            rows.push(EvalRow { label: format!("{key}  bid  {played}"), key, status: st, detail: text });
        }
    }
    if o.cards && !fb.board.tricks.is_empty() {
        let mut card_seats = vec![o.seat];
        if let Some(c) = fb.contract {
            if o.seat == c.declarer || o.seat == seat_partner(c.declarer) {
                card_seats = vec![c.declarer, seat_partner(c.declarer)];
            }
        }
        let checkable = fb.contract.is_some() && fb.original.iter().all(|h| h.len() == 13);
        let mut step: i64 = 0;
        for (ti, t) in fb.board.tricks.iter().enumerate() {
            for (ci, card) in t.cards.iter().enumerate() {
                let this_step = step;
                step += 1;
                let who = ((t.leader as usize + ci) % 4) as Seat;
                if !card_seats.contains(&who) {
                    continue;
                }
                let key = format!("#{:02}.{}", ti + 1, ci + 1);
                let l: Option<(i32, Vec<Card>)> = if checkable {
                    Some(lost.and_then(|v| v.iter().find(|d| d.step == this_step)).map(|d| (d.lost, d.best.clone())).unwrap_or((0, vec![])))
                } else {
                    None
                };
                let lref = l.as_ref().map(|(n, b)| (*n, b.as_slice()));
                let (st, text) = base_card(lref);
                let (st, text) = dd_grade(st, &text, lref);
                rows.push(EvalRow { label: format!("{key}  {} {}", seat_to_char(who), fmt_card(*card)), key, status: st, detail: text });
            }
        }
    }
    rows
}
