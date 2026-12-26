// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::*;
use serde_json::Value;

#[test]
fn draw_rules_match_python() {
    kramnik::fixes::set_all(false);
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/kramnik/draws.jsonl")).unwrap();
    let (mut games, mut plies, mut threefold, mut fifty) = (0, 0, 0, 0);
    for line in text.lines() {
        let r: Value = serde_json::from_str(line).unwrap();
        let name = r["name"].as_str().unwrap();
        let mut g = Game::new(Mode::Human, Color::W);
        games += 1;
        for (i, u) in r["ucis"].as_array().unwrap().iter().enumerate() {
            let m = g.legal().into_iter().find(|m| uci_of(m) == u.as_str().unwrap()).unwrap_or_else(|| panic!("{name} ply {i}"));
            g.do_move(m);
            plies += 1;
            let want = &r["stats"][i];
            let status = g.over.as_ref().map(|o| o.status()).unwrap_or_else(|| "none".into());
            assert_eq!(status, want[0].as_str().unwrap().replace("draw:", "draw:"), "{name} ply {i} status");
            assert_eq!(g.half as u64, want[1].as_u64().unwrap(), "{name} ply {i} half");
            assert_eq!(g.occurrences(g.keys.last().unwrap()) as u64, want[2].as_u64().unwrap(), "{name} ply {i} occurrences");
            if status == "draw:threefold repetition" {
                threefold += 1;
            }
            if status == "draw:fifty-move rule" {
                fifty += 1;
            }
        }
    }
    eprintln!("draws: {games} games, {plies} plies, {threefold} threefold draws, {fifty} fifty-move draws");
    assert!(threefold >= 3 && fifty >= 4);
}
