// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::{Game, Player};
use poker::rng::PyRandom;
use poker::simple_bots::simple_bot;
use serde_json::Value;

const STYLES: [&str; 6] = ["station", "nit", "maniac", "station", "rand", "shover"];

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn engine_matches_python_match() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/match_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let mut cur_match = -1i64;
    let mut game = Game::new(vec![]);
    let mut rng = PyRandom::new(0);
    let (mut hands, mut bad) = (0usize, 0usize);
    for line in text.lines() {
        let rec: Value = serde_json::from_str(line).unwrap();
        let m = rec["match"].as_i64().unwrap();
        if m != cur_match {
            cur_match = m;
            let players = STYLES.iter().enumerate().map(|(i, s)| Player::new(&format!("P{i}"), s)).collect();
            game = Game::new(players);
            game.dealer_idx = STYLES.len() - 1;
            rng = PyRandom::new(m as u128);
        }
        let reset = game.players[0].stack <= 0 || game.players.iter().filter(|p| p.stack > 0).count() < 2;
        if reset {
            game.reset_game();
        }
        game.log.clear();
        let level0 = game.blind_level as i64;
        let stacks0: Vec<i64> = game.players.iter().map(|p| p.stack).collect();
        game.deal_hand(&mut rng, &mut |g, seat, r| simple_bot(g, seat, r));
        hands += 1;
        let hole: Vec<String> = game
            .players
            .iter()
            .map(|p| p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "))
            .collect();
        let board = game.board.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
        let mut errs: Vec<String> = vec![];
        if rec["reset"].as_bool().unwrap() != reset {
            errs.push("reset".into());
        }
        if level0 != rec["level"].as_i64().unwrap() {
            errs.push("level".into());
        }
        if stacks0 != ints(&rec["stacks0"]) {
            errs.push("stacks0".into());
        }
        if game.dealer_idx as i64 != rec["dealer"].as_i64().unwrap() {
            errs.push("dealer".into());
        }
        if game.sb_idx as i64 != rec["sb"].as_i64().unwrap() || game.bb_idx as i64 != rec["bb"].as_i64().unwrap() {
            errs.push("blinds".into());
        }
        if hole != strs(&rec["hole"]) {
            errs.push("hole".into());
        }
        if board != rec["board"].as_str().unwrap() {
            errs.push("board".into());
        }
        if game.log != strs(&rec["log"]) {
            errs.push("log".into());
        }
        let stacks1: Vec<i64> = game.players.iter().map(|p| p.stack).collect();
        if stacks1 != ints(&rec["stacks1"]) {
            errs.push("stacks1".into());
        }
        let inv: Vec<i64> = game.players.iter().map(|p| p.total_invested).collect();
        if inv != ints(&rec["invested"]) || game.pot != rec["pot"].as_i64().unwrap() {
            errs.push("pot/invested".into());
        }
        if !errs.is_empty() {
            bad += 1;
            if bad <= 3 {
                eprintln!("MISMATCH match {m} hand {}: {errs:?}\n rust log: {:?}\n py log: {}", rec["h"], game.log, rec["log"]);
            }
            break_if_diverged(bad);
        }
    }
    eprintln!("match hands compared: {hands}, mismatching hands: {bad}");
    assert_eq!(bad, 0);
}

fn break_if_diverged(_bad: usize) {}
