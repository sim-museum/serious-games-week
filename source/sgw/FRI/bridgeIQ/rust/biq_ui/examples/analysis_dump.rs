// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::analysis::{self, board_from_json as board_from, Analysis, Input};
use serde_json::{json, Value};

fn hand_json(h: &analysis::HandDoc) -> Value {
    json!({
        "title": analysis::strip(&h.title),
        "shape": analysis::spans_text(&h.shape),
        "rows": h.rows.iter().map(|r| json!([analysis::spans_text(&r.known), analysis::spans_text(&r.other), r.trump])).collect::<Vec<_>>(),
    })
}

fn post_json(a: &Analysis) -> Value {
    let Some(p) = &a.post else { return Value::Null };
    let mut length = vec![];
    for s in 0..4usize {
        if let Some(l) = &p.length[s] {
            for su in 0..4usize {
                length.push(json!([s, su, l[su].iter().map(|&(n, v)| json!([n, v])).collect::<Vec<_>>()]));
            }
        }
    }
    let seatmap = |m: &std::collections::BTreeMap<u8, f64>| m.iter().map(|(s, v)| json!([*s as i64, v])).collect::<Vec<_>>();
    let honour: Vec<Value> = p.honour.iter().map(|((su, r), m)| (*su as i64 * 13 + *r as i64, json!([*su as i64 * 13 + *r as i64, seatmap(m)]))).collect::<std::collections::BTreeMap<_, _>>().into_values().collect();
    let card: Vec<Value> = p.card.iter().map(|(c, m)| json!([*c as i64, seatmap(m)])).collect();
    let mut exp = vec![];
    for s in 0..4usize {
        if let Some(e) = &p.exp_length[s] {
            for su in 0..4usize {
                exp.push(json!([s, su, e[su]]));
            }
        }
    }
    json!({"samples": p.samples, "signals": p.signals, "length": length, "honour": honour, "card": card, "exp": exp})
}

fn quiz_json(a: &Analysis, vis: &[bool; 4], p: &Value) -> Value {
    biq_ui::quiz::probe_json(a, vis, &p["qsteps"].as_array().cloned().unwrap_or_default())
}

fn out_json(a: &Analysis, vis: &[bool; 4], p: &Value) -> Value {
    json!({
        "quiz": quiz_json(a, vis, p),
        "post": post_json(a),
        "beliefs": (0..4).map(|s| analysis::pane_text(&analysis::Pane { title: String::new(), accent: 0, lines: a.beliefs[s].clone() })).collect::<Vec<_>>(),
        "contract": analysis::pane_text(&a.contract), "plan": analysis::pane_text(&a.plan), "count": analysis::pane_text(&a.count),
        "coach": analysis::pane_text(&a.coach), "centre": analysis::centre_text(&a.centre),
        "h0": hand_json(&a.hands[0]), "h1": hand_json(&a.hands[1]), "h2": hand_json(&a.hands[2]), "h3": hand_json(&a.hands[3]),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pos: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(&args[1]).unwrap()).unwrap();
    let mut out = vec![];
    for p in &pos {
        let (board, contract, decl, vis) = board_from(p);
        let carding = p["carding"].as_array().map(|a| (a[0].as_str().unwrap().to_string(), a[1].as_str().unwrap().to_string(), a[2].as_str().unwrap().to_string()));
        let (cn, ce, cs) = carding.unwrap_or(("Standard".into(), "Standard".into(), "Off".into()));
        let smith = analysis::SMITH_NAMES.iter().position(|n| *n == cs).unwrap_or(0) as u8;
        let biq = analysis::BiqSignals { udca: p["biq"]["udca"].as_bool().unwrap_or(false), signalling: p["biq"]["signalling"].as_bool().unwrap_or(true) };
        let mut o = serde_json::Map::new();
        for (i, d) in analysis::DETAIL_NAMES.iter().enumerate() {
            let a = analysis::render_with(&Input { board: &board, contract, declarer: Some(decl), dummy: Some(seat_partner(decl)), visible: vis, ns_sys: None, ew_sys: None, detail: i as u8, carding_ns: &cn, carding_ew: &ce, smith, biq, systems: String::new() }, &analysis::Extra { seed: p["seed"].as_u64(), ..Default::default() });
            o.insert(d.to_string(), out_json(&a, &vis, p));
        }
        {
            use biq_ui::whatif::{controlled_seats, Line, DD};
            let ctr = contract.unwrap();
            let hands: [Vec<Card>; 4] = std::array::from_fn(|s| Hand::from_pbn(p["hands"]["NESW".chars().nth(s).unwrap().to_string().as_str()].as_str().unwrap()).unwrap().cards);
            let mut rec: Vec<Trick> = board.tricks.clone();
            if let Some(ct) = &board.current_trick {
                if !ct.cards.is_empty() {
                    rec.push(ct.clone());
                }
            }
            let n = p["plays"].as_array().unwrap().len();
            let line = Line::new(&hands, ctr, &board.auction, &rec, n, controlled_seats(Some(&ctr), &[SOUTH]), board.board_number, board.dealer, board.vulnerability, DD).unwrap();
            let tp = line.to_play();
            let mut cards: Vec<(i64, i64)> = line.dd().map(|(_, v)| v.iter().map(|(c, t)| (c.code52() as i64, *t as i64)).collect()).unwrap_or_default();
            cards.sort();
            o.insert("wi".into(), json!({
                "to_play": tp.map(|s| s as i64), "start_dd": line.start_dd.map(|v| v as i64),
                "cards": cards.iter().map(|(c, t)| json!([c, t])).collect::<Vec<_>>(),
                "dd_card": if tp.is_some() { line.dd_card().map(|c| c.code52() as i64) } else { None },
            }));
        }
        out.push(Value::Object(o));
    }
    std::fs::write(&args[2], serde_json::to_string(&out).unwrap()).unwrap();
    println!("wrote {} positions", out.len());
    biq_core::game::exit_clean(0);
}
