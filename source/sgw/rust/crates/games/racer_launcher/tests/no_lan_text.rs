// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target" || n == "tests") { continue; }
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs" || x == "slint") {
            out.push(p);
        }
    }
}

fn literals(line: &str) -> Vec<String> {
    let (mut v, mut cur, mut inside, mut esc) = (Vec::new(), String::new(), false, false);
    let b: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if inside {
            if esc { esc = false; cur.push(c); } else if c == '\\' { esc = true; } else if c == '"' { inside = false; v.push(std::mem::take(&mut cur)); } else { cur.push(c); }
        } else if c == '/' && b.get(i + 1) == Some(&'/') {
            break;
        } else if c == '"' {
            inside = true;
        }
        i += 1;
    }
    v
}

fn has_lan(s: &str) -> bool {
    let b = s.as_bytes();
    s.match_indices("LAN").any(|(i, _)| {
        let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
        let after = i + 3 >= b.len() || !b[i + 3].is_ascii_alphanumeric();
        before && after
    })
}

#[test]
fn no_player_text_says_lan() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    files(&crates, &mut all);
    assert!(all.iter().filter(|f| f.to_string_lossy().contains("racer_")).count() > 20, "the racer sources were found");
    assert!(all.len() > 200, "the workspace's sources were found: {}", all.len());
    let mut hits = Vec::new();
    for f in &all {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        for (n, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("///") || line.trim_start().starts_with("//!") { continue; }
            for lit in literals(line) {
                if has_lan(&lit) { hits.push(format!("{}:{}: {lit}", f.display(), n + 1)); }
            }
        }
    }
    assert!(hits.is_empty(), "say \"local network\", not \"LAN\":\n{}", hits.join("\n"));
}

#[test]
fn the_check_finds_a_stand_alone_lan_only() {
    assert!(has_lan("Join a LAN race"));
    assert!(has_lan("LAN"));
    assert!(!has_lan("PLANT and LANE"));
    assert_eq!(literals(r#"let a = "over the LAN"; // "LAN" in a comment"#), vec!["over the LAN".to_string()]);
}
