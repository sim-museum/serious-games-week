// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::board_log::{self, BoardLog};
use biq_core::game::*;
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use serde_json::{json, Value};
use std::io::Write;

fn record(g: &Game) -> Value {
    let b = &g.board;
    json!({
        "board": b.board_number,
        "dealer": seat_to_char(b.dealer).to_string(),
        "vul": b.vul().value(),
        "hands": g.original.iter().map(|h| h.iter().map(|c| c.code52()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "contract": b.contract.map(|c| json!({"level": c.level, "suit": c.suit, "doubled": c.doubled, "redoubled": c.redoubled, "declarer": c.declarer})),
        "tricks": b.tricks.iter().map(|t| json!({"leader": t.leader, "cards": t.cards.iter().map(|c| c.code52()).collect::<Vec<_>>(), "winner": t.winner})).collect::<Vec<_>>(),
        "declarer_tricks": b.declarer_tricks,
        "auction": b.auction.iter().map(|x| json!({"l": x.level, "s": x.suit, "p": x.is_pass, "x": x.is_double, "xx": x.is_redouble})).collect::<Vec<_>>(),
    })
}

fn board_of(v: &Value) -> (BoardState, [Vec<Card>; 4]) {
    let mut original: [Vec<Card>; 4] = Default::default();
    for i in 0..4 {
        original[i] = v["hands"][i].as_array().unwrap().iter().map(|c| Card::from_code52(c.as_u64().unwrap() as u8)).collect();
    }
    let mut b = BoardState { board_number: v["board"].as_i64().unwrap(), ..Default::default() };
    b.dealer = seat_from_char(v["dealer"].as_str().unwrap().chars().next().unwrap()).unwrap();
    b.vulnerability = Vulnerability::from_value(v["vul"].as_str().unwrap());
    if let Some(c) = v["contract"].as_object() {
        b.contract = Some(Contract {
            level: c["level"].as_u64().unwrap() as u8,
            suit: c["suit"].as_u64().unwrap() as u8,
            doubled: c["doubled"].as_bool().unwrap(),
            redoubled: c["redoubled"].as_bool().unwrap(),
            declarer: c["declarer"].as_u64().unwrap() as u8,
        });
    }
    for t in v["tricks"].as_array().unwrap() {
        b.tricks.push(Trick {
            cards: t["cards"].as_array().unwrap().iter().map(|c| Card::from_code52(c.as_u64().unwrap() as u8)).collect(),
            leader: t["leader"].as_u64().unwrap() as u8,
            winner: t["winner"].as_u64().map(|w| w as u8),
        });
    }
    b.declarer_tricks = v["declarer_tricks"].as_i64().unwrap();
    (b, original)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "play" => {
            let (out, n, sys, data) = (&a[2], a[3].parse::<i64>().unwrap(), &a[4], &a[5]);
            ds::set_paths(data, sys);
            let env = Env { sys_dir: sys.into(), data_dir: data.into() };
            let st = Settings::default();
            st.apply_process();
            let mut f = std::fs::File::create(out).unwrap();
            for k in 1..=n {
                ds::seed_global(k as u128);
                let mut g = Game::new_board(&env, k).unwrap();
                g.play_all_computer(&env, &st).unwrap();
                writeln!(f, "{}", record(&g)).unwrap();
                println!("board {k}: {}", g.board.contract.map(|c| c.to_str()).unwrap_or("passed out".into()));
            }
            exit_clean(0);
        }
        "write" => {
            let log = BoardLog::new(std::path::Path::new(&a[3]), "biq", "biq").unwrap();
            let mut bdl = board_log::old_bdl_header("biq", "biq");
            for line in std::fs::read_to_string(&a[2]).unwrap().lines() {
                let (b, orig) = board_of(&serde_json::from_str(line).unwrap());
                log.log_hand(&b, &orig).unwrap();
                bdl += &board_log::bdl_entry(&b, &orig).unwrap_or_default();
            }
            std::fs::write(log.file.with_extension("bdl"), bdl).unwrap();
        }
        "each" => {
            for line in std::fs::read_to_string(&a[2]).unwrap().lines() {
                let log = BoardLog::new(std::path::Path::new(&a[3]), "biq", "biq").unwrap();
                let (b, orig) = board_of(&serde_json::from_str(line).unwrap());
                log.log_hand(&b, &orig).unwrap();
                let bdl = board_log::old_bdl_header("biq", "biq") + &board_log::bdl_entry(&b, &orig).unwrap_or_default();
                std::fs::write(log.file.with_extension("bdl"), bdl).unwrap();
            }
        }
        _ => panic!("play | write | each"),
    }
}
