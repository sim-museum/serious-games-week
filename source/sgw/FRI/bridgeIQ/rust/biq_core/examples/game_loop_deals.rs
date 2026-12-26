// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::side_systems::Prefs;
use biq_core::game::*;
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use serde_json::{json, Value};
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (deals, out, sys, data) = (&a[1], &a[2], &a[3], &a[4]);
    let (shard, nshard) = match a.get(5) {
        Some(s) => {
            let mut it = s.split('/');
            (it.next().unwrap().parse::<i64>().unwrap(), it.next().unwrap().parse::<i64>().unwrap())
        }
        None => (0, 1),
    };
    ds::set_paths(data, sys);
    let env = Env { sys_dir: sys.into(), data_dir: data.into() };
    let mut f = std::fs::File::create(out).unwrap();
    for line in std::fs::read_to_string(deals).unwrap().lines() {
        let d: Value = serde_json::from_str(line).unwrap();
        let id = d["id"].as_i64().unwrap();
        if id % nshard != shard {
            continue;
        }
        let mut board = BoardState { board_number: d["board"].as_i64().unwrap(), ..Default::default() };
        if let Some(codes) = d.get("codes") {
            for i in 0..4 {
                let cs: Vec<Card> = codes[i].as_array().unwrap().iter().map(|c| Card::from_code52(c.as_u64().unwrap() as u8)).collect();
                board.hands[i] = Some(Hand { cards: cs });
            }
        } else {
            let pbn = d["pbn"].as_str().unwrap();
            let (first, rest) = match pbn.split_once(':') {
                Some((f, r)) => (seat_from_char(f.chars().next().unwrap()).unwrap(), r),
                None => (NORTH, pbn),
            };
            for (i, h) in rest.split_whitespace().enumerate() {
                board.hands[(first as usize + i) % 4] = Hand::from_pbn(h);
            }
        }
        board.dealer = seat_from_char(d["dealer"].as_str().unwrap().chars().next().unwrap()).unwrap();
        board.vulnerability = Vulnerability::from_value(d["vul"].as_str().unwrap());
        let sysn = d["system"].as_str().unwrap().to_string();
        let ew = d["ew_system"].as_str().unwrap().to_string();
        let st = Settings {
            prefs: Prefs { native_bidding_system: Some(sysn.clone()), ns_bidding_system: Some(if ew.is_empty() { String::new() } else { sysn.clone() }), ew_bidding_system: Some(ew.clone()) },
            ..Settings::default()
        };
        st.apply_process();
        ds::seed_global(d["seed"].as_u64().unwrap() as u128);
        let t0 = std::time::Instant::now();
        let mut g = Game::from_board(board);
        let r = g.play_all_computer(&env, &st);
        let mut rec = json!({"id": id});
        match r {
            Err(e) => {
                rec["error"] = json!(e);
                rec["calls"] = json!([]);
                rec["tricks"] = json!([]);
            }
            Ok(()) => {
                rec["calls"] = Value::Array(g.board.auction.iter().map(|b| json!([bid_to_str(b), b.alert, b.explanation, b.rule_reason])).collect());
                let o = g.outcome.clone().unwrap();
                rec["contract"] = match o.contract {
                    None => Value::Null,
                    Some(c) => json!(format!("{} by {}", c.to_str(), ["NORTH", "EAST", "SOUTH", "WEST"][c.declarer as usize])),
                };
                rec["tricks"] = Value::Array(
                    g.board.tricks.iter().map(|t| json!({"leader": t.leader, "cards": t.cards.iter().map(|c| c.code52()).collect::<Vec<_>>(), "winner": t.winner})).collect(),
                );
                rec["ns_score"] = json!(o.ns_score);
                rec["declarer_tricks"] = json!(o.declarer_tricks);
            }
        }
        rec["secs"] = json!(t0.elapsed().as_secs_f64());
        writeln!(f, "{}", rec).unwrap();
        f.flush().unwrap();
        println!("deal {id}: {} calls, {} tricks, {:.1} s", g.board.auction.len(), g.board.tricks.len(), t0.elapsed().as_secs_f64());
    }
    biq_core::game::exit_clean(0);
}
