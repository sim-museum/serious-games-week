// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::side_systems::{self, SysArg};
use biq_core::bidding_systems::get_system;
use biq_core::hand_evaluation as he;
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use serde_json::{json, Value};
use std::io::Write;

fn cards(v: &Value) -> Vec<Card> {
    v.as_array().unwrap().iter().map(|c| Card::from_code52(c.as_u64().unwrap() as u8)).collect()
}

fn trick(v: &Value) -> Trick {
    Trick { cards: cards(&v["cards"]), leader: v["leader"].as_u64().unwrap() as u8, winner: v["winner"].as_u64().map(|w| w as u8) }
}

pub fn view_json(v: &he::View) -> Value {
    let t3 = |t: (f64, f64, f64)| json!([t.0, t.1, t.2]);
    json!({
        "exact": v.exact,
        "samples": v.samples,
        "relaxed": v.relaxed,
        "mismatch": v.mismatch,
        "reasons": v.reasons,
        "hand": v.hand.as_ref().map(|h| h.iter().map(|c| c.code52()).collect::<Vec<_>>()),
        "hp": t3(v.hp), "aces": t3(v.aces), "kings": t3(v.kings),
        "p_void": v.p_void, "p_single": v.p_single,
        "lens_hp": v.lens_hp.iter().map(|(h, l)| json!([h, l])).collect::<Vec<_>>(),
        "suits": v.suits.iter().map(|s| json!({"len": t3(s.len), "hp_exp": s.hp_exp, "pA": s.p_a, "pK": s.p_k, "pQ": s.p_q, "stop": s.stop})).collect::<Vec<_>>(),
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (inp, out, sys, data) = (&a[1], &a[2], &a[3], &a[4]);
    ds::set_paths(data, sys);
    let sys_dir = std::path::Path::new(sys);
    let data_dir = std::path::Path::new(data);
    let cap: usize = std::env::var("BIQ_EVAL_STEP_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
    let mut f = std::fs::File::create(out).unwrap();
    for line in std::fs::read_to_string(inp).unwrap().lines() {
        let p: Value = serde_json::from_str(line).unwrap();
        let mut b = BoardState { board_number: p["board"].as_i64().unwrap(), ..Default::default() };
        b.dealer = seat_from_char(p["dealer"].as_str().unwrap().chars().next().unwrap()).unwrap();
        b.vulnerability = Vulnerability::from_value(p["vul"].as_str().unwrap());
        for i in 0..4 {
            b.hands[i] = Some(Hand { cards: cards(&p["hands"][i]) });
        }
        for x in p["auction"].as_array().unwrap() {
            b.auction.push(Bid { level: x["l"].as_i64().unwrap(), suit: x["s"].as_u64().map(|s| s as u8), is_pass: x["p"].as_bool().unwrap(), is_double: x["x"].as_bool().unwrap(), is_redouble: x["xx"].as_bool().unwrap(), ..Default::default() });
        }
        if let Some(c) = p["contract"].as_object() {
            b.contract = Some(Contract { level: c["level"].as_u64().unwrap() as u8, suit: c["suit"].as_u64().unwrap() as u8, doubled: c["doubled"].as_bool().unwrap(), redoubled: c["redoubled"].as_bool().unwrap(), declarer: c["declarer"].as_u64().unwrap() as u8 });
        }
        b.tricks = p["tricks"].as_array().unwrap().iter().map(trick).collect();
        if p["current"].is_object() {
            b.current_trick = Some(trick(&p["current"]));
        }
        let (ns, ew) = (p["ns"].as_str().unwrap().to_string(), p["ew"].as_str().unwrap().to_string());
        if ns == ew {
            side_systems::set_sides(sys_dir, &SysArg::None, &SysArg::None);
        } else {
            side_systems::set_sides(sys_dir, &SysArg::Name(ns.clone()), &SysArg::Name(ew.clone()));
        }
        let nso = get_system(sys_dir, &ns);
        let ewo = get_system(sys_dir, &ew);
        let v = he::evaluate(data_dir, sys_dir, &b, p["ask"].as_u64().unwrap() as u8, p["about"].as_u64().unwrap() as u8, Some(&nso), Some(&ewo), p["n"].as_u64().unwrap() as usize, 0, 0.0, cap);
        writeln!(f, "{}", view_json(&v)).unwrap();
    }
    biq_core::game::exit_clean(0);
}
