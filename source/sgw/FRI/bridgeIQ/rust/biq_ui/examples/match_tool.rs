// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::scoretab::{Row, Table};
use biq_ui::{dealfile, rubber};
use serde_json::{json, Value};

fn suit_of(c: &str) -> Suit {
    match c {
        "S" => SPADES,
        "H" => HEARTS,
        "D" => DIAMONDS,
        "C" => CLUBS,
        _ => NOTRUMP,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 || (a[1] == "bdl" && a.len() < 5) {
        eprintln!("usage: match_tool mp|rubber|deals IN OUT");
        std::process::exit(2);
    }
    let out = match a[1].as_str() {
        "mp" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            let mut t = Table::default();
            t.method = v["method"].as_str().unwrap().to_string();
            for r in v["rows"].as_array().unwrap() {
                let n = r["board"].as_i64().unwrap();
                let (dealer, vul) = biq_ui::scoretab::dealer_vul(n);
                let ns = r["ns"].as_i64().unwrap();
                t.rows.push(Row {
                    board_number: n,
                    pavlicek: String::new(),
                    dealer,
                    vul,
                    contract: None,
                    declarer: None,
                    tricks: 0,
                    ns,
                    ew: -ns,
                    ns_system: String::new(),
                    ew_system: String::new(),
                    imps: None,
                    mp: None,
                    closed: r["closed"].as_bool().unwrap_or(false),
                    run: None,
                });
            }
            t.recalc();
            json!({
                "imps": t.rows.iter().map(|r| r.imps).collect::<Vec<_>>(),
                "mp": t.rows.iter().map(|r| r.mp).collect::<Vec<_>>(),
                "ns_total": t.ns_total(),
            })
        }
        "rubber" => {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            let mut r = rubber::RubberScore::default();
            for h in v["hands"].as_array().unwrap() {
                if r.complete {
                    break;
                }
                let level = h[0].as_u64().unwrap() as u8;
                let c = Contract { level, suit: suit_of(h[1].as_str().unwrap()), doubled: h[2].as_bool().unwrap(), redoubled: h[3].as_bool().unwrap(), declarer: seat_from_char(h[4].as_str().unwrap().chars().next().unwrap()).unwrap() };
                r.add_hand(&c, h[5].as_i64().unwrap(), seat_is_ns(c.declarer), 0);
            }
            json!({
                "entries": r.entries.iter().map(|e| json!([e.side(), if e.below { "below" } else { "above" }, e.points, e.label])).collect::<Vec<_>>(),
                "games": [r.games_ns, r.games_ew],
                "dividers": r.dividers,
                "below": [r.below_ns, r.below_ew],
                "complete": r.complete,
                "totals": [r.total(true), r.total(false), r.above_total(true), r.above_total(false), r.below_total(true), r.below_total(false)],
            })
        }
        "bdl" => {
            let mut x: u64 = a[2].parse().unwrap();
            let n: usize = a[3].parse().unwrap();
            let mut next = move |m: u64| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (x >> 33) % m
            };
            let (mut bdl, mut pbn) = (String::from("BridgeIQ log header\n************************************************************\n"), String::new());
            for i in 0..n {
                let mut cards: Vec<u8> = (0..52).collect();
                for k in (1..52usize).rev() {
                    cards.swap(k, next(k as u64 + 1) as usize);
                }
                let mut orig: [Vec<Card>; 4] = Default::default();
                let mut hands: [Option<Hand>; 4] = Default::default();
                for s in 0..4 {
                    orig[s] = cards[s * 13..s * 13 + 13].iter().map(|&c| Card::from_code52(c)).collect();
                    hands[s] = Some(Hand { cards: orig[s].clone() });
                }
                let num = i as i64 + 1 + next(40) as i64;
                let (dealer, vul) = biq_ui::scoretab::dealer_vul(num);
                let c = Contract { level: 1 + next(7) as u8, suit: next(5) as u8, doubled: next(4) == 0, redoubled: false, declarer: next(4) as u8 };
                let board = BoardState { board_number: num, dealer, vulnerability: Some(vul), hands, contract: Some(c), declarer_tricks: next(14) as i64, ..Default::default() };
                bdl += &biq_core::board_log::bdl_entry(&board, &orig).unwrap();
                pbn += &biq_core::board_log::pbn_entry(&board, &orig);
            }
            std::fs::write(format!("{}.bdl", a[4]), bdl).unwrap();
            std::fs::write(format!("{}.pbn", a[4]), pbn).unwrap();
            json!({"n": n})
        }
        "deals" => {
            let deals = dealfile::read_file(std::path::Path::new(&a[2])).unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(1)
            });
            Value::Array(
                deals
                    .iter()
                    .map(|d| {
                        let hands: Vec<String> = (0..4).map(|s| d.board.hands[s].as_ref().map(|h| h.to_pbn()).unwrap_or_default()).collect();
                        json!({
                            "board": d.board.board_number,
                            "dealer": seat_to_char(d.board.dealer).to_string(),
                            "vul": d.board.vul().value(),
                            "hands": hands,
                            "contract": d.contract.map(|c| c.to_str()),
                            "declarer": d.contract.map(|c| seat_to_char(c.declarer).to_string()),
                            "has_auction": d.has_auction,
                            "ns_score": d.recorded.as_ref().map(|r| r.ns_score),
                        })
                    })
                    .collect(),
            )
        }
        _ => {
            eprintln!("unknown command");
            std::process::exit(2);
        }
    };
    if a[1] != "bdl" {
        std::fs::write(&a[3], out.to_string()).unwrap();
    }
}
