// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const FILES: [&str; 3] = ["bidder/reason_text.rs", "bidder/bid_sim.rs", "play/signal_trust.rs"];

fn literals(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let b: Vec<char> = line.chars().collect();
        let (mut i, mut cur, mut inside) = (0, String::new(), false);
        while i < b.len() {
            let c = b[i];
            if inside {
                if c == '\\' && i + 1 < b.len() {
                    cur.push(b[i + 1]);
                    i += 2;
                    continue;
                }
                if c == '"' {
                    out.push(std::mem::take(&mut cur));
                    inside = false;
                } else {
                    cur.push(c);
                }
            } else if c == '/' && b.get(i + 1) == Some(&'/') {
                break;
            } else if c == '\'' && b.get(i + 2) == Some(&'\'') {
                i += 3;
                continue;
            } else if c == '"' {
                inside = true;
            }
            i += 1;
        }
    }
    out
}

fn hits(lit: &str) -> bool {
    lit.contains(' ') && lit.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w == "biq")
}

#[test]
fn the_scanner_finds_prose_and_skips_ids() {
    let src = "let a = \"biq bids 3NT\"; // \"biq in a comment\"\nlet b = \"biq\"; let c = env(\"BIQ_SIM\"); let d = \"the computer's {}\";";
    let l = literals(src);
    assert_eq!(l.iter().filter(|s| hits(s)).count(), 1, "{l:?}");
}

#[test]
fn no_program_short_name_in_player_text() {
    let root = std::env::var("BIQ_GUARD_SRC").unwrap_or_else(|_| format!("{}/src", env!("CARGO_MANIFEST_DIR")));
    let mut bad = Vec::new();
    for f in FILES {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap_or_else(|e| panic!("{root}/{f}: {e}"));
        for l in literals(&text).into_iter().filter(|s| hits(s)) {
            bad.push(format!("{f}: {l}"));
        }
    }
    assert!(bad.is_empty(), "{} player-text literal(s) name the program:\n{}", bad.len(), bad.join("\n"));
}
