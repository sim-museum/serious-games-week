// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::dealfilter::Filter;
use biq_ui::printout::{self, PrintData, PrintOpts};
use biq_ui::{competeq, defence};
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

fn suit_of(c: &str) -> Suit {
    match c {
        "S" => SPADES,
        "H" => HEARTS,
        "D" => DIAMONDS,
        "C" => CLUBS,
        _ => NOTRUMP,
    }
}

fn card_of(s: &str) -> Card {
    let mut it = s.chars();
    let su = suit_of(&it.next().unwrap().to_string());
    Card::new(su, "AKQJT98765432".find(it.next().unwrap()).unwrap() as Rank)
}

fn print_data(d: &Value) -> PrintData {
    let hands: Vec<Vec<Card>> = d["hands"].as_array().unwrap().iter().map(|h| hand_of(h.as_str().unwrap()).cards).collect();
    let contract = if d["contract"].is_null() {
        None
    } else {
        let c = &d["contract"];
        Some(Contract { level: c["level"].as_u64().unwrap() as u8, suit: suit_of(c["suit"].as_str().unwrap()), doubled: c["doubled"].as_bool().unwrap(), redoubled: c["redoubled"].as_bool().unwrap(), declarer: seat_of(c["declarer"].as_str().unwrap()) })
    };
    let auction = d["auction"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| match b["kind"].as_str().unwrap() {
            "pass" => Bid { is_pass: true, ..Default::default() },
            "x" => Bid { is_double: true, ..Default::default() },
            "xx" => Bid { is_redouble: true, ..Default::default() },
            _ => Bid { level: b["level"].as_i64().unwrap(), suit: Some(suit_of(b["suit"].as_str().unwrap())), ..Default::default() },
        })
        .collect();
    let tricks = d["tricks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| Trick { leader: seat_of(t["leader"].as_str().unwrap()), cards: t["cards"].as_array().unwrap().iter().map(|c| card_of(c.as_str().unwrap())).collect(), winner: t["winner"].as_str().map(seat_of) })
        .collect();
    PrintData {
        board_no: d["board_no"].as_i64().unwrap(),
        dealer: seat_of(d["dealer"].as_str().unwrap()),
        vul: match d["vul"].as_str().unwrap() {
            "NS" => Vulnerability::NS,
            "EW" => Vulnerability::EW,
            "Both" => Vulnerability::Both,
            _ => Vulnerability::None,
        },
        hands: [hands[0].clone(), hands[1].clone(), hands[2].clone(), hands[3].clone()],
        contract,
        result: d["result"].as_str().unwrap().to_string(),
        banner: d["banner"].as_str().unwrap().to_string(),
        auction,
        tricks,
        remark: d["remark"].as_str().unwrap().to_string(),
        legacy: d["legacy"].as_bool().unwrap(),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: u8d_dump filter|print|compete|defence IN OUT");
        std::process::exit(2);
    }
    let out: Value = match a[1].as_str() {
        "filter" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            Value::Array(
                v.as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let h: Vec<Hand> = r["hands"].as_array().unwrap().iter().map(|x| hand_of(x.as_str().unwrap())).collect();
                        json!(Filter::from_json(&r["filter"]).passes(&[h[0].clone(), h[1].clone(), h[2].clone(), h[3].clone()]))
                    })
                    .collect(),
            )
        }
        "print" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            Value::Array(
                v.as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let o = &r["opts"];
                        let opts = PrintOpts { diagram: o["diagram"].as_bool().unwrap(), header: o["header"].as_bool().unwrap(), contract: o["contract"].as_bool().unwrap(), auction: o["auction"].as_bool().unwrap(), tricks: o["tricks"].as_bool().unwrap(), remark: o["remark"].as_bool().unwrap() };
                        json!(printout::html(&print_data(&r["data"]), &opts))
                    })
                    .collect(),
            )
        }
        "compete" => {
            let pack = competeq::load_pack(std::path::Path::new(&a[2]), Some(0));
            let mut rows = vec![];
            let text = std::fs::read_to_string(&a[2]).unwrap();
            let file: Vec<Value> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).unwrap()).collect();
            for p in &file {
                rows.push(json!({"head": competeq::head_lines(p), "bid": competeq::answer_text(p, "bid"), "pass": competeq::answer_text(p, "pass"), "imp_bid": competeq::imp(p["bid_score"].as_i64().unwrap() - p["pass_score"].as_i64().unwrap())}));
            }
            json!({"rows": rows, "order": pack.iter().map(|p| p["deal"].clone()).collect::<Vec<_>>()})
        }
        "defence" => {
            let pack = defence::load_pack(std::path::Path::new(&a[2]));
            let rows: Vec<Value> = pack
                .iter()
                .map(|p| {
                    let pos = defence::Position::new(p);
                    let legal = pos.legal();
                    let ev: Vec<Value> = legal
                        .iter()
                        .map(|c| match pos.evaluate(*c) {
                            None => json!({}),
                            Some(e) => json!({"values": e.values, "yours": e.yours, "best": e.best, "best_cards": e.best_cards, "lost": e.lost, "line": e.line, "played_live": e.played_live}),
                        })
                        .collect();
                    json!({
                        "contract": pos.contract_text(), "auction": pos.auction_text(), "play": pos.play_text(), "dummy_visible": pos.dummy_visible(),
                        "declarer_tricks": pos.declarer_tricks_so_far(), "seat_hand": pos.hand_text(pos.seat), "dummy_hand": pos.hand_text(pos.dummy),
                        "legal": legal.iter().map(|c| defence::card_text(*c)).collect::<Vec<_>>(), "eval": ev
                    })
                })
                .collect();
            Value::Array(rows)
        }
        _ => {
            eprintln!("unknown command");
            std::process::exit(2);
        }
    };
    std::fs::write(&a[3], serde_json::to_string(&out).unwrap()).unwrap();
    biq_core::game::exit_clean(0);
}
