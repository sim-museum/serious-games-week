// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::tom::{hand_class, Window169};
use serde_json::Value;

type Hist = Vec<(String, Vec<(String, Vec<i64>)>)>;

#[test]
fn bump_ops_match_python() {
    let path = std::env::var("BUMP_CORPUS").unwrap_or_else(|_| format!("{}/../../../tools/poker/bump_corpus.jsonl", env!("CARGO_MANIFEST_DIR")));
    let text = std::fs::read_to_string(path).unwrap();
    let (mut n, mut bad) = (0, 0);
    for line in text.lines() {
        let r: Value = serde_json::from_str(line).unwrap();
        if let Some(list) = r.get("hand_class") {
            for e in list.as_array().unwrap() {
                let cards: Vec<String> = e[0].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
                assert_eq!(hand_class(&cards), e[1].as_str().unwrap(), "hand_class {cards:?}");
                n += 1;
            }
            continue;
        }
        let mut w = Window169::default();
        for op in r["ops"].as_array().unwrap() {
            let kind = op[0].as_str().unwrap();
            match kind {
                "seen" => w.bump_seen(op[1].as_str().unwrap(), op[2].as_str().unwrap()),
                "action" => w.bump_action(
                    op[1].as_str().unwrap(),
                    op[2].as_str().unwrap(),
                    op[3].as_str().unwrap().chars().next().unwrap(),
                    op[4].as_str().unwrap(),
                ),
                "outcome" => w.bump_outcome(op[1].as_str().unwrap(), op[2].as_str().unwrap(), op[3].as_i64().unwrap(), op[4].as_bool().unwrap()),
                _ => {
                    w.hand_pfr_seen.clear();
                    w.hand_vpip_seen.clear();
                }
            }
        }
        let got: Hist = w
            .players
            .iter()
            .map(|(nm, h)| {
                (nm.clone(), h.iter().map(|(k, c)| (k.clone(), vec![c.seen, c.played, c.raised, c.called, c.folded, c.won, c.lost, c.net_cash])).collect())
            })
            .collect();
        let want: Hist = r["res"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e[0].as_str().unwrap().to_string(),
                    e[1].as_array()
                        .unwrap()
                        .iter()
                        .map(|c| (c[0].as_str().unwrap().to_string(), c[1].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()))
                        .collect(),
                )
            })
            .collect();
        n += 1;
        if got != want {
            bad += 1;
        }
    }
    eprintln!("bump cases + hand classes {n}, mismatches {bad}");
    assert_eq!(bad, 0);
}
