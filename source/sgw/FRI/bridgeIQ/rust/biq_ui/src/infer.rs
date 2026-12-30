// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{view, InfBox, MainWindow, State};
use biq_core::bidder::auction_inference as ai;
use biq_core::bidding_systems::BiddingSystem;
use biq_core::game::{Env, Phase};
use biq_core::models::*;
use serde_json::{json, Value};

const GLYPH: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];

#[derive(Clone, Debug, PartialEq)]
pub struct BoxText {
    pub points: String,
    pub suits: [String; 4],
    pub why: String,
}

pub fn box_text(c: Option<&ai::SeatConstraints>) -> BoxText {
    let Some(c) = c else {
        return BoxText { points: "Points: \u{2014}".into(), suits: std::array::from_fn(|i| format!("{} \u{2014}", GLYPH[i])), why: String::new() };
    };
    let (lo, hi) = (c.hcp_min, c.hcp_max);
    let points = if (lo, hi) == (0, 37) {
        "Points: \u{2014}".to_string()
    } else if lo == hi {
        format!("Points: {lo}")
    } else {
        format!("Points: {lo}..{hi}")
    };
    let suits = std::array::from_fn(|i| {
        let (lo, hi) = c.get_len(i as i64).unwrap_or((0, 13));
        if (lo, hi) == (0, 13) {
            format!("{} \u{2014}", GLYPH[i])
        } else if lo == hi {
            format!("{} {lo}", GLYPH[i])
        } else {
            format!("{} {lo}..{hi}", GLYPH[i])
        }
    });
    let why = if c.reasons.is_empty() { String::new() } else { format!("Why:\n{}", c.reasons.iter().map(|r| format!("\u{2022} {r}")).collect::<Vec<_>>().join("\n")) };
    BoxText { points, suits, why }
}

fn ai_board(board: &BoardState) -> ai::Board {
    let tr = |t: &Trick| ai::Trick { cards: t.cards.clone(), leader: t.leader };
    ai::Board { dealer: board.dealer, vulnerability: board.vul(), auction: board.auction.clone(), tricks: board.tricks.iter().map(tr).collect(), current_trick: board.current_trick.as_ref().map(tr) }
}

pub fn constraints(board: &BoardState, ns: Option<&BiddingSystem>, ew: Option<&BiddingSystem>) -> [Option<ai::SeatConstraints>; 4] {
    let mut out: [Option<ai::SeatConstraints>; 4] = [None, None, None, None];
    for (sys, seats) in [(ns, [NORTH, SOUTH]), (ew, [EAST, WEST])] {
        let b = ai_board(board);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut c = ai::infer_constraints(&b, sys);
            ai::tighten_from_play(&b, &mut c);
            c
        }));
        for s in seats {
            out[s as usize] = r.as_ref().ok().map(|c| c[s as usize].clone());
        }
    }
    out
}

fn seat_name(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

fn view_of(seat: Seat, t: Option<BoxText>) -> InfBox {
    match t {
        None => InfBox { open: false, name: "".into(), points: "".into(), s: "".into(), h: "".into(), d: "".into(), c: "".into(), why: "".into() },
        Some(t) => InfBox { open: true, name: seat_name(seat).into(), points: t.points.into(), s: t.suits[0].clone().into(), h: t.suits[1].clone().into(), d: t.suits[2].clone().into(), c: t.suits[3].clone().into(), why: t.why.into() },
    }
}

pub fn boxes(s: &State) -> [Option<(Seat, BoxText)>; 2] {
    if !s.fm.u.infer_on {
        return [None, None];
    }
    let (Some(g), Ok(env)) = (s.game.as_ref(), s.env.as_ref()) else { return [None, None] };
    if g.phase != Phase::Play {
        return [None, None];
    }
    let all = s.pf.extra.all_hands == Some(s.epoch);
    let exposed = g.dummy_exposed();
    let face_up = |seat: Seat| seat == g.human || all || (Some(seat) == g.dummy() && exposed) || g.human_plays(seat);
    let (ns, ew) = s.settings.side_names();
    let (nsys, esys) = (biq_core::bidding_systems::get_system(&env.sys_dir, &ns), biq_core::bidding_systems::get_system(&env.sys_dir, &ew));
    let cons = constraints(&g.board, Some(&nsys), Some(&esys));
    let mut out: [Option<(Seat, BoxText)>; 2] = [None, None];
    for (k, pos) in [3usize, 1].into_iter().enumerate() {
        let seat = view::seat_at(g.human, pos);
        if face_up(seat) {
            continue;
        }
        out[k] = Some((seat, box_text(cons[seat as usize].as_ref())));
    }
    out
}

pub fn push(w: &MainWindow, s: &State) {
    let b = boxes(s);
    let (l, r) = (b[0].clone(), b[1].clone());
    w.set_inf_w(match l {
        Some((seat, t)) => view_of(seat, Some(t)),
        None => view_of(0, None),
    });
    w.set_inf_e(match r {
        Some((seat, t)) => view_of(seat, Some(t)),
        None => view_of(0, None),
    });
}

fn seat_of(c: &str) -> Seat {
    match c {
        "N" => NORTH,
        "E" => EAST,
        "S" => SOUTH,
        _ => WEST,
    }
}

fn suit_of(c: char) -> Suit {
    match c {
        'S' => SPADES,
        'H' => HEARTS,
        'D' => DIAMONDS,
        'C' => CLUBS,
        _ => NOTRUMP,
    }
}

fn card_of(s: &str) -> Card {
    let mut it = s.chars();
    let su = suit_of(it.next().unwrap());
    Card::new(su, "AKQJT98765432".find(it.next().unwrap()).unwrap() as Rank)
}

fn bid_of(s: &str) -> Bid {
    match s {
        "P" => Bid { is_pass: true, ..Default::default() },
        "X" => Bid { is_double: true, ..Default::default() },
        "XX" => Bid { is_redouble: true, ..Default::default() },
        _ => {
            let mut c = s.chars();
            let level = c.next().unwrap().to_digit(10).unwrap() as i64;
            Bid { level, suit: Some(suit_of(c.next().unwrap())), ..Default::default() }
        }
    }
}

pub fn dump_case(env: &Env, d: &Value) -> Value {
    let dealer = seat_of(d["dealer"].as_str().unwrap());
    let auction: Vec<Bid> = d["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect();
    let tr = |t: &Value| Trick { leader: seat_of(t["leader"].as_str().unwrap()), cards: t["cards"].as_array().unwrap().iter().map(|c| card_of(c.as_str().unwrap())).collect(), winner: None };
    let tricks: Vec<Trick> = d["tricks"].as_array().unwrap().iter().map(tr).collect();
    let current = if d["current"].is_null() { None } else { Some(tr(&d["current"])) };
    let board = BoardState { dealer, vulnerability: Some(Vulnerability::None), auction, tricks, current_trick: current, ..Default::default() };
    let sys = |n: &str| biq_core::bidding_systems::get_system(&env.sys_dir, n);
    let (ns, ew) = (sys(d["ns"].as_str().unwrap()), sys(d["ew"].as_str().unwrap()));
    let cons = constraints(&board, Some(&ns), Some(&ew));
    let mut o = serde_json::Map::new();
    for (i, c) in "NESW".chars().enumerate() {
        let t = box_text(cons[i].as_ref());
        o.insert(c.to_string(), json!({"points": t.points, "suits": t.suits, "why": t.why}));
    }
    Value::Object(o)
}
