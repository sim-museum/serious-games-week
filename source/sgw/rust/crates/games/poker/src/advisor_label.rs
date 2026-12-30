// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::tom::py_isspace;

pub fn advisor_label_set_text(text: &str) -> (String, String) {
    const KEEP: [&str; 6] = ["<b>Hand</b>", "Should I bet", "ACTION:", "WHY:", "⚠", "Unraised pot"];
    let chars: Vec<char> = text.chars().collect();
    let pat: Vec<char> = "font-size:".chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i..].starts_with(&pat) {
            let mut j = i + pat.len();
            while j < chars.len() && py_isspace(chars[j]) {
                j += 1;
            }
            let d0 = j;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > d0 && chars[j..].starts_with(&['p', 't']) {
                out.push_str("font-size:12pt");
                i = j + 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    let parts: Vec<&str> = text.split("<br>").filter(|x| KEEP.iter().any(|k| x.contains(k))).collect();
    let summary = if parts.is_empty() { text.to_string() } else { parts.join("<br>") };
    (out, summary)
}
