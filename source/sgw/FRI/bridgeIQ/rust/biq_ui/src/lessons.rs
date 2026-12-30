// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::whatif::controlled_seats;
use crate::whatif_ui::{dd_tricks, ns_score};
use biq_core::models::*;
use biq_core::play::dd_cards;
use biq_core::scoring::diff_to_imps;
use biq_net::protocol::BoardRun;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const MAX_ROWS: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct ContractLesson {
    pub board: i64,
    pub imps: i32,
    pub open: Option<Contract>,
    pub closed: Option<Contract>,
    pub open_tricks: Option<i32>,
    pub closed_tricks: Option<i32>,
    pub open_ns: i64,
    pub closed_ns: i64,
}

#[derive(Clone, Debug)]
pub struct CardLesson {
    pub board: i64,
    pub trick: i32,
    pub seat: Seat,
    pub card: Card,
    pub lost: i32,
    pub best: Vec<Card>,
    pub step: i64,
    pub contract: Contract,
}

#[derive(Clone, Debug, Default)]
pub struct Lessons {
    pub contracts: Vec<ContractLesson>,
    pub cards: Vec<CardLesson>,
}

pub type Pair<'a> = (Option<&'a BoardRun>, Option<&'a BoardRun>);

fn hands_ok(r: Option<&BoardRun>) -> Option<&BoardRun> {
    r.filter(|r| r.played && r.hands.iter().all(|h| h.len() == 13))
}

fn vul_of(r: &BoardRun) -> Vulnerability {
    r.vulnerability.unwrap_or_else(|| crate::scoretab::dealer_vul(if r.board_number != 0 { r.board_number } else { 1 }).1)
}

pub fn contract_lessons(boards: &BTreeMap<i64, Pair>, side_ns: bool) -> Vec<ContractLesson> {
    let mut out = vec![];
    for (&bn, &(o, c)) in boards {
        let (Some(o), Some(c)) = (hands_ok(o), c) else { continue };
        if !c.played {
            continue;
        }
        let vul = vul_of(o);
        let to = o.contract.and_then(|k| dd_tricks(&o.hands, k));
        let tc = c.contract.and_then(|k| dd_tricks(&o.hands, k));
        if (o.contract.is_some() && to.is_none()) || (c.contract.is_some() && tc.is_none()) {
            continue;
        }
        let (Some(so), Some(sc)) = (ns_score(o.contract, to, Some(vul)), ns_score(c.contract, tc, Some(vul))) else { continue };
        let d = so - sc;
        out.push(ContractLesson { board: bn, imps: diff_to_imps(if side_ns { d } else { -d }), open: o.contract, closed: c.contract, open_tricks: to, closed_tricks: tc, open_ns: so, closed_ns: sc });
    }
    out.sort_by_key(|x| (x.imps, x.board));
    out
}

pub fn card_lessons(boards: &BTreeMap<i64, Pair>, human: &[Seat]) -> Vec<CardLesson> {
    let mut out = vec![];
    for (&bn, &(o, _)) in boards {
        let Some(o) = hands_ok(o) else { continue };
        let Some(contract) = o.contract else { continue };
        if o.tricks.is_empty() {
            continue;
        }
        let mine = controlled_seats(Some(&contract), human);
        let trump = if contract.suit == NOTRUMP { None } else { Some(contract.suit) };
        let hands: [Option<Hand>; 4] = std::array::from_fn(|s| Some(Hand { cards: o.hands[s].clone() }));
        for d in dd_cards::tricks_lost(&hands, &o.tricks, trump) {
            if mine[d.seat as usize] {
                out.push(CardLesson { board: bn, trick: d.trick, seat: d.seat, card: d.card, lost: d.lost, best: d.best, step: d.step, contract });
            }
        }
    }
    out.sort_by_key(|x| (-x.lost, x.board, x.step));
    out
}

pub fn lessons(boards: &BTreeMap<i64, Pair>, human: &[Seat]) -> Lessons {
    let human: Vec<Seat> = if human.is_empty() { vec![SOUTH] } else { human.to_vec() };
    let side_ns = seat_is_ns(human[0]);
    Lessons { contracts: contract_lessons(boards, side_ns).into_iter().filter(|x| x.imps < 0).collect(), cards: card_lessons(boards, &human) }
}

pub fn contract_text(c: Option<Contract>) -> String {
    match c {
        None => "passed out".into(),
        Some(c) => {
            let s = if c.suit == NOTRUMP { "NT".to_string() } else { ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][c.suit as usize].to_string() };
            format!("{}{s}{} by {}", c.level, if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))
        }
    }
}

fn card_text(c: Card) -> String {
    format!("{}{}", ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][c.suit as usize], rank_to_char(c.rank))
}

pub fn contract_row(x: &ContractLesson) -> String {
    let ot = x.open_tricks.map(|t| format!(" ({t} tricks DD, {:+})", x.open_ns)).unwrap_or_else(|| " (0)".into());
    let ct = x.closed_tricks.map(|t| format!(" ({t} tricks DD, {:+})", x.closed_ns)).unwrap_or_else(|| " (0)".into());
    format!("Board {}: {:+} IMP \u{2014} your table {}{ot}; the other room {}{ct}.", x.board, x.imps, contract_text(x.open), contract_text(x.closed))
}

pub fn card_row(x: &CardLesson) -> String {
    let best: Vec<String> = x.best.iter().take(4).map(|&c| card_text(c)).collect();
    format!("Board {}, trick {}: {} {} \u{2014} {} trick{} (best: {}) in {}.", x.board, x.trick, seat_to_char(x.seat), card_text(x.card), x.lost, if x.lost > 1 { "s" } else { "" }, best.join(" "), contract_text(Some(x.contract)))
}

pub fn to_json(l: &Lessons) -> Value {
    let ct = |c: Option<Contract>| c.map(|c| json!([c.level, c.suit, c.doubled, c.redoubled, c.declarer])).unwrap_or(Value::Null);
    json!({
        "contracts": l.contracts.iter().map(|x| json!([x.board, x.imps, ct(x.open), ct(x.closed), x.open_tricks, x.closed_tricks, x.open_ns, x.closed_ns])).collect::<Vec<_>>(),
        "cards": l.cards.iter().map(|x| json!([x.board, x.trick, x.seat, x.card.code52(), x.lost, x.best.iter().map(|c| c.code52()).collect::<Vec<_>>(), x.step])).collect::<Vec<_>>(),
    })
}
