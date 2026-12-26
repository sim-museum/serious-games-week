// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::game::{fnv1a, Game};
use go::sgf::parse_sgf_bytes;
use go::tsumego::*;
use serde_json::{json, Value};
use std::collections::HashMap;

fn jlist(v: &[(i32, i32)]) -> String {
    format!("[{}]", v.iter().map(|(i, j)| format!("[{i}, {j}]")).collect::<Vec<_>>().join(", "))
}

fn region_text(r: &Option<((i32, i32), (i32, i32))>) -> String {
    match r {
        None => "null".into(),
        Some(((a, b), (c, d))) => format!("[[{a}, {b}], [{c}, {d}]]"),
    }
}

fn same_region(got: &str, want: &str) -> bool {
    got == want || (got == "null" && want == "false")
}

#[test]
fn tsumego_matches_python() {
    let rows = common::golden("tsumego.jsonl");
    let mut games: HashMap<String, Game> = HashMap::new();
    let (mut n, mut wrapped, mut mism) = (0, 0, 0);
    let mut shown = 0;
    let mut bad = |m: String| {
        if shown < 12 {
            eprintln!("MISMATCH {m}");
            shown += 1;
        }
    };
    for r in &rows {
        let f = r["f"].as_str().unwrap().to_string();
        let g = games.entry(f.clone()).or_insert_with(|| Game::new(parse_sgf_bytes(&common::corpus_bytes(&f)).unwrap()).unwrap());
        let node = g.tree.nodes_in_tree()[r["n"].as_u64().unwrap() as usize];
        g.set_current_node(node).unwrap();
        if r.get("wrapped").is_some() {
            wrapped += 1;
            let (nn, region) = tsumego_frame_from_game(g, 6.5, true, false, 5);
            let ab: Vec<String> = g.tree.node(nn).get_list("AB").to_vec();
            let aw: Vec<String> = g.tree.node(nn).get_list("AW").to_vec();
            g.tree.remove_child(node, nn);
            let rt = region_text(&region.map(|(a, b)| (a, b)));
            if json!(ab) != r["ab"] || json!(aw) != r["aw"] || !same_region(&rt, r["region"].as_str().unwrap()) {
                mism += 1;
                bad(format!("{f} node {}: wrapper AB/AW/region differ", r["n"]));
            }
            continue;
        }
        n += 1;
        let bw: Vec<Vec<char>> = g.board.iter().map(|line| line.iter().map(|&c| if c >= 0 { g.chains[c as usize][0].player.unwrap().ch() } else { '-' }).collect()).collect();
        let fr = tsumego_frame(&bw, 6.5, r["btp"].as_bool().unwrap(), r["ko"].as_bool().unwrap(), r["margin"].as_i64().unwrap() as i32);
        let (isize, jsize) = (bw.len() as i32, bw[0].len() as i32);
        let got = json!({
            "blacks": fnv1a(&jlist(&fr.blacks)), "whites": fnv1a(&jlist(&fr.whites)), "nb": fr.blacks.len(), "nw": fr.whites.len(),
            "sgf_b": sgf_from_ijs(&fr.blacks, isize, jsize).into_iter().take(6).collect::<Vec<_>>(),
        });
        let want: Value = json!({"blacks": r["blacks"], "whites": r["whites"], "nb": r["nb"], "nw": r["nw"], "sgf_b": r["sgf_b"]});
        if got != want || !same_region(&region_text(&fr.region), r["region"].as_str().unwrap()) {
            mism += 1;
            bad(format!("{f} node {} btp {} ko {} margin {}: rust {} python {}", r["n"], r["btp"], r["ko"], r["margin"], got, want));
        }
    }
    eprintln!("tsumego: {n} frames and {wrapped} game-wrapper insertions compared, {mism} mismatches");
    assert_eq!(mism, 0);
}
