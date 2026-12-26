// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::sgf::{parse_sgf_bytes, NodeId, Tree};
use serde_json::{json, Value};

fn tree_json(t: &Tree) -> Value {
    let ids = t.nodes_in_tree();
    let ix: std::collections::HashMap<NodeId, usize> = ids.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    Value::Array(
        ids.iter()
            .map(|&id| {
                let n = t.node(id);
                let props: Vec<Value> = n.properties.iter().map(|(k, v)| json!([k, v])).collect();
                json!({
                    "p": n.parent.map(|p| ix[&p] as i64).unwrap_or(-1),
                    "props": props,
                    "note": n.note,
                    "tb": n.taken_back,
                    "kt": n.analysis_from_sgf,
                })
            })
            .collect(),
    )
}

#[test]
fn sgf_roundtrip_and_tree_match_python() {
    go::sgf::set_python_header(true);
    let rows = common::golden("sgf.jsonl");
    let (mut compared, mut mismatches, mut parse_err, mut write_err) = (0, 0, 0, 0);
    let mut shown = 0;
    for r in &rows {
        let f = r["f"].as_str().unwrap();
        let bytes = common::corpus_bytes(f);
        let mut bad = |what: &str, shown: &mut i32| {
            if *shown < 15 {
                eprintln!("MISMATCH {f}: {what}");
                *shown += 1;
            }
        };
        let err = r["err"].as_str();
        let parsed = parse_sgf_bytes(&bytes);
        compared += 1;
        match (err, parsed) {
            (Some("parse"), Err(_)) => parse_err += 1,
            (Some("parse"), Ok(_)) => {
                mismatches += 1;
                bad("python parse error, rust parsed", &mut shown)
            }
            (_, Err(e)) => {
                mismatches += 1;
                bad(&format!("rust parse error {e}"), &mut shown)
            }
            (e, Ok(t)) => {
                if tree_json(&t) != r["tree"] {
                    mismatches += 1;
                    bad("tree differs", &mut shown);
                    continue;
                }
                match (e, t.to_sgf()) {
                    (Some("write"), Err(_)) => write_err += 1,
                    (Some("write"), Ok(_)) => {
                        mismatches += 1;
                        bad("python write error, rust wrote", &mut shown)
                    }
                    (None, Ok(s)) => {
                        if Some(s.as_str()) != r["sgf"].as_str() {
                            mismatches += 1;
                            bad("sgf text differs", &mut shown);
                        }
                    }
                    (None, Err(e)) => {
                        mismatches += 1;
                        bad(&format!("rust write error {e}"), &mut shown)
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    eprintln!("sgf: compared {compared} files, {mismatches} mismatches ({parse_err} expected parse errors, {write_err} expected write errors)");
    assert_eq!(mismatches, 0);
    assert!(compared > 1000);
}
