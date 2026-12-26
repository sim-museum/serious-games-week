// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bid_descriptions::describe_bid;
use biq_core::game::{Env, Settings};
use biq_core::models::*;
use biq_core::play::dd_cards;
use biq_ui::ai::FinishedBoard;
use biq_ui::evalactions::{self, Opts};
use biq_ui::hover;
use serde_json::{json, Value};

fn hand_of(s: &str) -> Hand {
    let mut cards = vec![];
    for (su, part) in [SPADES, HEARTS, DIAMONDS, CLUBS].iter().zip(s.split('.')) {
        for r in part.chars() {
            if let Some(i) = "AKQJT98765432".find(r) {
                cards.push(Card::new(*su, i as Rank));
            }
        }
    }
    Hand { cards }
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

fn settings_of(d: &Value) -> Settings {
    let mut st = Settings::default();
    st.prefs.ns_bidding_system = Some(d["ns"].as_str().unwrap().to_string());
    st.prefs.ew_bidding_system = Some(d["ew"].as_str().unwrap().to_string());
    st
}

fn main() {
    biq_ui::testenv::isolate();
    let a: Vec<String> = std::env::args().collect();
    let (cmd, inp, out) = (a[1].as_str(), &a[2], &a[3]);
    let input: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(inp).unwrap()).unwrap();
    let env: Env = biq_ui::paths::find_env().expect("data folder");
    let mut res: Vec<Value> = vec![];
    for d in &input {
        let st = settings_of(d);
        let dealer = seat_of(d["dealer"].as_str().unwrap());
        let auction: Vec<Bid> = d["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect();
        match cmd {
            "tips" => {
                let all = hover::tips_of(&auction, dealer, &env, &st, true, true, true);
                let nohcp = hover::tips_of(&auction, dealer, &env, &st, true, false, true);
                let nolen = hover::tips_of(&auction, dealer, &env, &st, true, true, false);
                let off = hover::tips_of(&auction, dealer, &env, &st, false, true, true);
                let panel: Vec<String> = auction
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        let seat = ((dealer as usize + i) % 4) as Seat;
                        let sys = biq_ui::view::system_of(&env, &st, seat);
                        hover::points_text_with(&describe_bid(b, &auction[..i], seat, dealer, &sys), true, true)
                    })
                    .collect();
                res.push(json!({"all": all, "nohcp": nohcp, "nolen": nolen, "off": off, "panel": panel}));
            }
            _ => {
                let hands: Vec<Vec<Card>> = d["hands"].as_array().unwrap().iter().map(|h| hand_of(h.as_str().unwrap()).cards).collect();
                let original = [hands[0].clone(), hands[1].clone(), hands[2].clone(), hands[3].clone()];
                let contract = if d["contract"].is_null() {
                    None
                } else {
                    let c = &d["contract"];
                    Some(Contract { level: c["level"].as_u64().unwrap() as u8, suit: suit_of(c["suit"].as_str().unwrap().chars().next().unwrap()), doubled: c["doubled"].as_bool().unwrap(), redoubled: c["redoubled"].as_bool().unwrap(), declarer: seat_of(c["declarer"].as_str().unwrap()) })
                };
                let tricks: Vec<Trick> = d["tricks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| Trick { leader: seat_of(t["leader"].as_str().unwrap()), cards: t["cards"].as_array().unwrap().iter().map(|c| card_of(c.as_str().unwrap())).collect(), winner: t["winner"].as_str().map(seat_of) })
                    .collect();
                let vul = match d["vul"].as_str().unwrap() {
                    "NS" => Vulnerability::NS,
                    "EW" => Vulnerability::EW,
                    "Both" => Vulnerability::Both,
                    _ => Vulnerability::None,
                };
                let board = BoardState { dealer, vulnerability: Some(vul), auction: auction.clone(), tricks: tricks.clone(), contract, ..Default::default() };
                let fb = FinishedBoard { board, original: original.clone(), contract, declarer_tricks: 0, ns_score: 0 };
                let opts = Opts { auction: d["auction_on"].as_bool().unwrap(), cards: d["cards_on"].as_bool().unwrap(), seat: seat_of(d["seat"].as_str().unwrap()) };
                let checkable = contract.is_some() && !tricks.is_empty() && original.iter().all(|h| h.len() == 13);
                let lost = if checkable {
                    let hs: [Option<Hand>; 4] = [0, 1, 2, 3].map(|s| Some(Hand { cards: original[s].clone() }));
                    let trump = contract.map(|c| c.suit).filter(|s| *s != NOTRUMP);
                    Some(dd_cards::tricks_lost(&hs, &tricks, trump))
                } else {
                    None
                };
                let rows = evalactions::evaluate(&fb, &env, &st, lost.as_deref(), opts);
                res.push(Value::Array(rows.iter().map(|r| json!({"key": r.key, "label": r.label, "status": r.status.word(), "detail": r.detail})).collect()));
            }
        }
    }
    std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
    biq_core::game::exit_clean(0);
}
