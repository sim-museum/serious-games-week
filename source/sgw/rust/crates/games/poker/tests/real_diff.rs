// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::bots::{make_random_bot_lineup, real_bot};
use poker::game::{Game, Player};
use poker::rng::PyRandom;
use serde_json::Value;

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn run(file: &str, stats: bool) {
    let path = format!("{}/../../../tools/poker/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let mut cur_match = -1i64;
    let mut game = Game::new(vec![]);
    let mut rng = PyRandom::new(0);
    let (mut hands, mut bad) = (0usize, 0usize);
    let mut dead_match = false;
    for line in text.lines() {
        let rec: Value = serde_json::from_str(line).unwrap();
        let m = rec["match"].as_i64().unwrap();
        if m != cur_match {
            cur_match = m;
            dead_match = false;
            rng = PyRandom::new(m as u128);
            let lineup: Vec<(String, String)> = rec["lineup"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_str().unwrap().to_string()))
                .collect();
            if m == 4 {
                let mut mine = vec![("Exploit Eli".to_string(), "exploit".to_string())];
                mine.extend(make_random_bot_lineup(&mut rng).iter().map(|(a, b)| (a.to_string(), b.to_string())));
                assert_eq!(mine, lineup, "random lineup differs");
            }
            let players = lineup.iter().map(|(n, s)| Player::new(n, s)).collect::<Vec<_>>();
            let n = players.len();
            game = Game::new(players);
            game.dealer_idx = n - 1;
            game.include_stats = stats;
        }
        if dead_match {
            continue;
        }
        let reset = game.players[0].stack <= 0 || game.players.iter().filter(|p| p.stack > 0).count() < 2;
        if reset {
            game.reset_game();
        }
        game.log.clear();
        let level0 = game.blind_level as i64;
        let stacks0: Vec<i64> = game.players.iter().map(|p| p.stack).collect();
        game.deal_hand(&mut rng, &mut |g, seat, r| real_bot(g, seat, r));
        hands += 1;
        let hole: Vec<String> = game
            .players
            .iter()
            .map(|p| p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "))
            .collect();
        let board = game.board.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
        let mut errs: Vec<&str> = vec![];
        if rec["reset"].as_bool().unwrap() != reset {
            errs.push("reset");
        }
        if level0 != rec["level"].as_i64().unwrap() {
            errs.push("level");
        }
        if stacks0 != ints(&rec["stacks0"]) {
            errs.push("stacks0");
        }
        if game.dealer_idx as i64 != rec["dealer"].as_i64().unwrap() {
            errs.push("dealer");
        }
        if game.sb_idx as i64 != rec["sb"].as_i64().unwrap() || game.bb_idx as i64 != rec["bb"].as_i64().unwrap() {
            errs.push("blinds");
        }
        if hole != strs(&rec["hole"]) {
            errs.push("hole");
        }
        if board != rec["board"].as_str().unwrap() {
            errs.push("board");
        }
        if game.log != strs(&rec["log"]) {
            errs.push("log");
        }
        let stacks1: Vec<i64> = game.players.iter().map(|p| p.stack).collect();
        if stacks1 != ints(&rec["stacks1"]) {
            errs.push("stacks1");
        }
        let inv: Vec<i64> = game.players.iter().map(|p| p.total_invested).collect();
        if inv != ints(&rec["invested"]) || game.pot != rec["pot"].as_i64().unwrap() {
            errs.push("pot/invested");
        }
        if !errs.is_empty() {
            bad += 1;
            eprintln!("MISMATCH {file} match {m} hand {}: {errs:?}", rec["h"]);
            if bad <= 2 {
                for (a, b) in game.log.iter().zip(strs(&rec["log"]).iter()) {
                    if a != b {
                        eprintln!(" rust: {a:?}\n py:   {b:?}");
                        break;
                    }
                }
            }
            dead_match = true;
        }
    }
    eprintln!("{file}: hands compared: {hands}, matches diverged: {bad}");
    assert_eq!(bad, 0);
}

#[test]
fn real_bots_match_python() {
    run("real_corpus.jsonl", false);
}

#[test]
fn real_bots_with_stats_match_python() {
    run("stats_corpus.jsonl", true);
}
