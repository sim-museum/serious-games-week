// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::tom::py_strip;
use std::collections::BTreeMap;

const EQ60: &str = "============================================================";

fn read_text(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let s = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    Ok(s.replace("\r\n", "\n").replace('\r', "\n"))
}

fn is_header_at(b: &[u8], i: usize) -> bool {
    b.len() >= i + 68 && b[i..i + 60].iter().all(|&c| c == b'=') && b[i + 60] == b'\n' && &b[i + 61..i + 67] == b"HAND #" && b[i + 67].is_ascii_digit()
}

fn split_hands(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut pieces = vec![];
    let mut start = 0;
    for i in 0..b.len() {
        if b[i] == b'=' && is_header_at(b, i) {
            pieces.push(&text[start..i]);
            start = i;
        }
    }
    pieces.push(&text[start..]);
    pieces
}

fn starts_with_hand_header(block: &str) -> bool {
    block.starts_with(&format!("{EQ60}\nHAND #"))
}

fn canon_num(digits: &str) -> String {
    let t = digits.trim_start_matches('0');
    if t.is_empty() {
        "0".into()
    } else {
        t.to_string()
    }
}

fn find_hand_num(s: &str) -> Option<String> {
    let mut from = 0;
    while let Some(p) = s[from..].find("HAND #") {
        let a = from + p + 6;
        let digits: String = s[a..].chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return Some(canon_num(&digits));
        }
        from = from + p + 1;
    }
    None
}

fn eq_ci(c: char, lit: char) -> bool {
    let lc: Vec<char> = c.to_lowercase().collect();
    (lc.len() == 1 && lc[0] == lit) || (lit == 'i' && (c == '\u{130}' || c == '\u{131}')) || (lit == 's' && c == '\u{17f}')
}

fn matches_at(t: &[char], i: usize, word: &str) -> Option<usize> {
    let w: Vec<char> = word.chars().collect();
    if i + w.len() > t.len() {
        return None;
    }
    for (k, &l) in w.iter().enumerate() {
        if !eq_ci(t[i + k], l) {
            return None;
        }
    }
    Some(i + w.len())
}

fn tail_end(t: &[char], from: usize) -> usize {
    let eq: Vec<char> = EQ60.chars().collect();
    let mut k = from;
    loop {
        if k >= t.len() {
            return t.len();
        }
        if t[k] == '\n' && k + 61 <= t.len() && t[k + 1..k + 61] == eq[..] {
            return k;
        }
        k += 1;
    }
}

fn commentary(s: &str) -> Option<String> {
    let t: Vec<char> = s.chars().collect();
    for i in 0..t.len() {
        for (a, b) in [("claude", Some("analysis")), ("strategic", Some("review")), ("commentary", None)] {
            let Some(after) = matches_at(&t, i, a) else { continue };
            let end_of_head = match b {
                None => Some(after),
                Some(w) => {
                    let wl = w.chars().count();
                    let mut j = after;
                    let mut found = None;
                    while j + wl <= t.len() {
                        if let Some(e) = matches_at(&t, j, w) {
                            found = Some(e);
                            break;
                        }
                        j += 1;
                    }
                    found
                }
            };
            if let Some(h) = end_of_head {
                let e = tail_end(&t, h);
                return Some(t[i..e].iter().collect());
            }
        }
    }
    None
}

pub fn replay_log_file(log_path: &str, commands: &[String]) -> String {
    if !std::path::Path::new(log_path).is_file() {
        return format!("Error: File not found: {log_path}\n");
    }
    let content = match read_text(log_path) {
        Ok(c) => c,
        Err(e) => return format!("Error: {e}\n"),
    };
    let annotated_path = log_path.replace(".txt", "_annotated.txt");
    let ann_content = if std::path::Path::new(&annotated_path).is_file() { read_text(&annotated_path).ok() } else { None };
    let base = log_path.rsplit('/').next().unwrap_or(log_path);
    replay_content(base, &content, ann_content.as_deref(), commands, String::new())
}

pub fn replay_content(basename: &str, content: &str, annotated: Option<&str>, commands: &[String], mut out: String) -> String {
    macro_rules! print_line {
        ($s:expr) => {{
            out.push_str(&$s);
            out.push('\n');
        }};
    }
    let hands: Vec<&str> = split_hands(content).into_iter().filter(|b| starts_with_hand_header(b)).collect();
    if hands.is_empty() {
        print_line!("No hands found in log file.");
        return out;
    }
    let mut annotations: BTreeMap<String, &str> = BTreeMap::new();
    if let Some(ann) = annotated {
        for block in split_hands(ann) {
            if let Some(n) = find_hand_num(block) {
                annotations.insert(n, block);
            }
        }
    }
    print_line!(format!("\n{EQ60}"));
    print_line!(format!("POKER SESSION REPLAY — {basename}"));
    print_line!(format!("Found {} hands", hands.len()));
    if !annotations.is_empty() {
        print_line!(format!("Claude annotations available ({} hands)", annotations.len()));
    }
    print_line!(EQ60.to_string());
    print_line!("\nControls: [Enter]=next hand, [N]=jump to hand #N, [Q]=quit\n".to_string());
    let mut idx = 0usize;
    let mut cmds = commands.iter();
    while idx < hands.len() {
        let hand_text = py_strip(hands[idx]);
        let hand_num = find_hand_num(&hand_text).unwrap_or_else(|| (idx + 1).to_string());
        print_line!(format!("\n{EQ60}"));
        print_line!(hand_text);
        if let Some(ann) = annotations.get(&hand_num) {
            if let Some(c) = commentary(ann) {
                print_line!(format!("\n{}", "─".repeat(40)));
                print_line!("CLAUDE ANALYSIS:".to_string());
                print_line!(py_strip(&c));
            }
        }
        print_line!(format!("\n[Hand {} of {}]", idx + 1, hands.len()));
        out.push_str("> ");
        let Some(line) = cmds.next() else { break };
        let cmd = py_strip(line).to_lowercase();
        if cmd == "q" {
            break;
        } else if !cmd.is_empty() && cmd.chars().all(|c| c.is_ascii_digit()) {
            let target = canon_num(&cmd);
            let mut found = false;
            for (j, h) in hands.iter().enumerate() {
                if find_hand_num(h).as_deref() == Some(target.as_str()) {
                    idx = j;
                    found = true;
                    break;
                }
            }
            if !found {
                print_line!(format!("Hand #{target} not found."));
            }
        } else {
            idx += 1;
        }
    }
    print_line!("\nReplay complete.".to_string());
    out
}
