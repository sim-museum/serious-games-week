// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::{Game, Player};
use poker::piq_bots::{bot_action, kind_of, PiqBot};
use poker::rng::PyRandom;
use serde_json::Value;

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}
fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn piq_bots_match_python() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/piq_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let mut cur_match = -1i64;
    let mut game = Game::new(vec![]);
    let mut rng = PyRandom::new(0);
    let mut bots: Vec<Option<PiqBot>> = vec![];
    let (mut hands, mut bad, mut piq_actions) = (0usize, 0usize, 0usize);
    let mut dead_match = false;
    for line in text.lines() {
        let rec: Value = serde_json::from_str(line).unwrap();
        let m = rec["match"].as_i64().unwrap();
        if m != cur_match {
            cur_match = m;
            dead_match = false;
            rng = PyRandom::new(m as u128);
            let lineup: Vec<(String, String)> =
                rec["lineup"].as_array().unwrap().iter().map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_str().unwrap().to_string())).collect();
            let kinds = strs(&rec["bots"]);
            let base = rec["piq_base"].as_u64().unwrap() as u128;
            bots = kinds.iter().enumerate().map(|(i, k)| kind_of(k).map(|kind| PiqBot::new(kind, i, base + i as u128))).collect();
            let players = lineup.iter().map(|(n, s)| Player::new(n, s)).collect::<Vec<_>>();
            let n = players.len();
            game = Game::new(players);
            game.dealer_idx = n - 1;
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
        let mut used = 0usize;
        game.deal_hand(&mut rng, &mut |g, seat, r| {
            if bots[seat].is_some() {
                used += 1;
            }
            let b = bots[seat].as_mut();
            bot_action(g, seat, r, b)
        });
        piq_actions += used;
        hands += 1;
        let hole: Vec<String> = game.players.iter().map(|p| p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")).collect();
        let board = game.board.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
        let mut errs: Vec<&str> = vec![];
        if rec["reset"].as_bool().unwrap() != reset {
            errs.push("reset");
        }
        if level0 != rec["level"].as_i64().unwrap() || stacks0 != ints(&rec["stacks0"]) {
            errs.push("start");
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
        if stacks1 != ints(&rec["stacks1"]) || game.pot != rec["pot"].as_i64().unwrap() {
            errs.push("stacks/pot");
        }
        if !errs.is_empty() {
            bad += 1;
            eprintln!("MISMATCH match {m} hand {}: {errs:?}", rec["h"]);
            if bad <= 3 {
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
    eprintln!("piq_corpus: {hands} hands compared ({piq_actions} engine-bot decisions), {bad} matches diverged");
    assert!(hands >= 900 || bad > 0);
    assert_eq!(bad, 0);
}

#[test]
fn bot_pool_with_engine_bots_matches_python() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/pool8_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let (mut n, mut bad, mut engine_seats) = (0, 0, 0);
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines() {
        let r: Value = serde_json::from_str(line).unwrap();
        n += 1;
        let players: Vec<Player> = r["lineup"].as_array().unwrap().iter().map(|x| Player::new(x[0].as_str().unwrap(), x[1].as_str().unwrap())).collect();
        let mut w = poker::window::Window::new(players);
        w.fixes = poker::window::Fixes::python();
        w.piq_seed = Some(1);
        w.beat_defaults_unlocked = true;
        if let Some(p) = r["prefs0"].as_object() {
            for (k, v) in p {
                w.bot_preferences[k.parse::<usize>().unwrap()] = v.as_str().unwrap().to_string();
            }
        }
        w.apply_bot_preferences();
        let mut rng = PyRandom::new(r["seed"].as_u64().unwrap() as u128);
        w.maybe_randomize_bots(&mut rng);
        let prefs: Vec<(String, String)> = w.bot_preferences.iter().enumerate().filter(|(_, p)| *p != "default").map(|(i, p)| (i.to_string(), p.clone())).collect();
        let want: Vec<(String, String)> = r["prefs"].as_object().unwrap().iter().filter(|(_, v)| v.as_str() != Some("default")).map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
        let names: Vec<String> = w.g.players.iter().map(|p| p.name.clone()).collect();
        let styles: Vec<String> = w.g.players.iter().map(|p| p.style.clone()).collect();
        let engine: Vec<bool> = (0..6).map(|i| w.piq.get(i).is_some_and(|b| b.is_some())).collect();
        let want_engine: Vec<bool> = r["engine"].as_array().unwrap().iter().map(|x| x.as_bool().unwrap()).collect();
        for p in &w.bot_preferences {
            seen.insert(p.clone());
        }
        engine_seats += engine.iter().filter(|e| **e).count();
        if prefs != want || names != strs(&r["names"]) || styles != strs(&r["styles"]) || engine != want_engine || rng.random() != r["next"].as_f64().unwrap() {
            bad += 1;
            eprintln!("MISMATCH pool seed {} variant {}: {prefs:?} vs {want:?}; {names:?} vs {}", r["seed"], r["variant"], r["names"]);
        }
    }
    eprintln!("pool8: {n} tables, {bad} mismatches, {engine_seats} engine-bot seats, {} distinct preferences seen: {seen:?}", seen.len());
    assert!(seen.contains("piq_basic_equity") && seen.contains("piq_improved_equity") && seen.contains("piq_external_engine"));
    assert_eq!(bad, 0);
}
