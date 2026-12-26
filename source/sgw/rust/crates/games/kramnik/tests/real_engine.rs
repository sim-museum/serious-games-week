// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::kansas_core as K;
use kramnik::personalities::{roster_own, specialists};
use kramnik::uci_engine::*;
use serde_json::Value;

#[test]
fn real_engine_returns_legal_moves_for_20_positions() {
    let env = EngineEnv::from_env();
    if !env.available() {
        eprintln!("real engine not available; skipped");
        return;
    }
    let corpus = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/kramnik/corpus.jsonl")).unwrap();
    let games: Vec<Vec<String>> = corpus
        .lines()
        .filter(|l| l.contains("\"t\":\"game\""))
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            v["ucis"].as_array().unwrap().iter().map(|u| u.as_str().unwrap().to_string()).collect()
        })
        .collect();
    let mut pool = roster_own();
    pool.extend(specialists());
    let picks = ["Lucas Novak", "Daniel Park", "Priya Gill", "Ethan Wong", "Grace Liu", "Vivian Chen"];
    let mut done = 0;
    let mut i = 0;
    while done < 20 {
        let g = &games[(i * 97) % games.len()];
        let n = 4 + (i * 5) % 40;
        i += 1;
        if n >= g.len() {
            continue;
        }
        let moves = &g[..n];
        let pos = K::replay_start(moves).unwrap();
        if kramnik::legal_moves(&pos.board, pos.turn, pos.ep).is_empty() {
            continue;
        }
        let p = pool.iter().find(|p| p.name == picks[done % picks.len()]).unwrap();
        let mut e = PersonalityEngine::new(p, Some(done as u64), &env).unwrap();
        let u = e.choose(moves, Some(150), None).expect("a move");
        e.close();
        assert!(K::find(&pos.board, pos.turn, pos.ep, &u).is_some(), "{} played illegal {u} after {}", p.name, moves.join(" "));
        println!("{:>14}: ply {:2} -> {u}", p.name, n);
        done += 1;
    }
}
