// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::u11_text as t;
use serde_json::{json, Value};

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

fn trick_of(t: &Value) -> Trick {
    Trick {
        leader: seat_of(t["leader"].as_str().unwrap()),
        cards: t["cards"].as_array().unwrap().iter().map(|c| card_of(c.as_str().unwrap())).collect(),
        winner: t.get("winner").and_then(|w| w.as_str()).filter(|w| !w.is_empty()).map(seat_of),
    }
}

fn hands_of(h: &Value) -> [Vec<Card>; 4] {
    let mut out: [Vec<Card>; 4] = Default::default();
    for (i, c) in "NESW".chars().enumerate() {
        out[i] = h[c.to_string()].as_array().map(|a| a.iter().map(|x| card_of(x.as_str().unwrap())).collect()).unwrap_or_default();
    }
    out
}

fn main() {
    biq_ui::testenv::isolate();
    let a: Vec<String> = std::env::args().collect();
    let (cmd, inp, out) = (a[1].as_str(), &a[2], &a[3]);
    let input: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(inp).unwrap_or_else(|_| "[]".into())).unwrap_or_default();
    let res: Value = match cmd {
        "tables" => {
            let breaks: Vec<Value> = t::BREAKS
                .iter()
                .flat_map(|(n, ds)| {
                    ds.iter().map(move |(d, p)| {
                        let a: i32 = d.split('-').next().unwrap().parse().unwrap();
                        json!({"n": n, "dist": d, "pyqt": p, "exact": t::break_exact(*n, a)})
                    })
                })
                .collect();
            let hcp: Vec<Value> = t::HCP.iter().map(|(h, p)| json!({"hcp": h, "pyqt": p, "exact": t::hcp_exact(*h as usize), "cell": t::hcp_cell(*p)})).collect();
            json!({
                "imp": t::IMP_TABLE.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
                "imp_mismatch": t::imp_table_mismatches(),
                "trick_scores": t::trick_scores(),
                "undertricks": t::undertricks(),
                "undertrick_diffs": t::undertrick_diffs().iter().map(|(r, c, p, e)| json!([r, c, p, e])).collect::<Vec<_>>(),
                "bonuses": t::bonuses(),
                "breaks": breaks,
                "hcp": hcp,
                "finesses": t::FINESSES.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
            })
        }
        "convert" => Value::Array(
            input
                .iter()
                .map(|d| {
                    let arg = d["arg"].as_str().unwrap();
                    let r = match d["op"].as_str().unwrap() {
                        "code2pbn" => t::code_to_hands(arg).map(|h| (t::hands_to_pbn(&h), t::deal_info(&h))),
                        _ => t::pbn_to_hands(arg).map(|h| (t::hands_to_code(&h), t::deal_info(&h))),
                    };
                    match r {
                        Ok((o, i)) => json!({"ok": true, "out": o, "info": i}),
                        Err(e) => json!({"ok": false, "err": e}),
                    }
                })
                .collect(),
        ),
        "record" => Value::Array(
            input
                .iter()
                .map(|d| {
                    let vis = d["visible"].as_array().unwrap();
                    let inp = t::RecInput {
                        dealer: seat_of(d["dealer"].as_str().unwrap()),
                        auction: d["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect(),
                        tricks: d["tricks"].as_array().unwrap().iter().map(trick_of).collect(),
                        current: if d["current"].is_null() { None } else { Some(trick_of(&d["current"])) },
                        hands: hands_of(&d["hands"]),
                        visible: [0, 1, 2, 3].map(|i| vis[i].as_bool().unwrap()),
                    };
                    let r = t::record(&inp);
                    json!({
                        "auction": r.auction,
                        "tricks": r.tricks.iter().map(|(l, c, w)| json!([l.to_string(), c, w.to_string()])).collect::<Vec<_>>(),
                        "unseen": r.unseen.iter().map(|(s, l)| json!([s.to_string(), l])).collect::<Vec<_>>(),
                        "complete": t::auction_complete(&inp.auction),
                    })
                })
                .collect(),
        ),
        "export" => Value::Array(
            input
                .iter()
                .map(|d| {
                    let h = hands_of(&d["hands"]);
                    let hands: [Option<Hand>; 4] = [0, 1, 2, 3].map(|i| Some(Hand { cards: h[i].clone() }));
                    let auction: Vec<Bid> = d["auction"].as_array().unwrap().iter().map(|b| bid_of(b.as_str().unwrap())).collect();
                    let tricks: Vec<Trick> = d["tricks"].as_array().unwrap().iter().map(trick_of).collect();
                    let c = &d["contract"];
                    let contract = if c.is_null() {
                        None
                    } else {
                        Some(Contract {
                            level: c["level"].as_u64().unwrap() as u8,
                            suit: suit_of(c["suit"].as_str().unwrap().chars().next().unwrap()),
                            doubled: c["doubled"].as_bool().unwrap(),
                            redoubled: c["redoubled"].as_bool().unwrap(),
                            declarer: seat_of(c["declarer"].as_str().unwrap()),
                        })
                    };
                    Value::String(t::export_html(&t::ExportInput {
                        number: d["number"].as_i64().unwrap(),
                        dealer: seat_of(d["dealer"].as_str().unwrap()),
                        vul: Vulnerability::from_value(d["vul"].as_str().unwrap()).unwrap(),
                        hands: &hands,
                        auction: &auction,
                        tricks: &tricks,
                        contract,
                        declarer_tricks: d["declarer_tricks"].as_i64().unwrap(),
                    }))
                })
                .collect(),
        ),
        "help" => json!({"help": t::HELP_TEXT, "kept": t::HELP_KEPT, "rosetta_md": t::ROSETTA_MD, "rosetta_text": t::rosetta_text()}),
        "config" => Value::Array(
            input
                .iter()
                .map(|d| {
                    let s = |k: &str| d[k].as_str().unwrap().to_string();
                    let p = |i: usize| (d["players"][i][0].as_str().unwrap().to_string(), d["players"][i][1].as_str().unwrap().to_string());
                    Value::String(t::config_summary(&t::CfgView {
                        version: s("version"),
                        players: [p(0), p(1), p(2), p(3)],
                        strength_ns: s("strength_ns"),
                        strength_ew: s("strength_ew"),
                        system_ns: s("system_ns"),
                        system_ew: s("system_ew"),
                        scoring: s("scoring"),
                        deal_source: s("deal_source"),
                        comparison: s("comparison"),
                        single_click: d["single_click"].as_bool().unwrap(),
                        shdc: d["shdc"].as_bool().unwrap(),
                        swap_ns: d["swap_ns"].as_bool().unwrap(),
                        logging: d["logging"].as_bool().unwrap(),
                        cheating: s("cheating"),
                    }))
                })
                .collect(),
        ),
        _ => json!([]),
    };
    std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
}
