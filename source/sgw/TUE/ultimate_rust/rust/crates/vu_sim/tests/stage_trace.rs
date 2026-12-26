#![cfg(feature = "match")]
// SPDX-License-Identifier: MPL-2.0

use vu_sim::staged_trace::{digest16, run};

#[test]
fn demo_and_intro_runs_match_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/stage_trace.txt")).unwrap();
    let mut cases: Vec<(String, Vec<&str>)> = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("case ") {
            cases.push((h.to_string(), Vec::new()));
        } else {
            cases.last_mut().unwrap().1.push(line);
        }
    }
    assert_eq!(cases.len(), 7);
    let mut total = 0;
    for (head, lines) in cases {
        let w: Vec<&str> = head.split(' ').collect();
        let (kind, seed, human) = (w[0], w[1].parse::<i64>().unwrap(), w[2].parse::<i64>().unwrap());
        let mut got: Vec<String> = Vec::new();
        let (n, done, failed) = run(kind, seed, human, 12000, |t, rec| got.push(format!("{t} {}", digest16(rec))));
        got.push(format!("end {n} {done} {failed}"));
        assert_eq!(got.len(), lines.len(), "{head}: {} records against Godot's {}", got.len(), lines.len());
        for (k, (g, want)) in got.iter().zip(lines.iter()).enumerate() {
            assert_eq!(g, want, "{head}: record {k}");
        }
        total += got.len();
    }
    assert!(total > 14000);
}
