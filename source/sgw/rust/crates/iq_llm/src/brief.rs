// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const ONE_SENTENCE: usize = 1;
pub const TWO_SENTENCES: usize = 2;
pub const SENTENCE_CHARS: usize = 180;
pub const NOTE_CHARS: usize = 260;

pub fn tidy(text: &str) -> String {
    let mut parts: Vec<String> = vec![];
    for line in text.lines() {
        let l = line.trim().trim_start_matches(['#', '>']).trim_start();
        let l = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("\u{2022} ")).unwrap_or(l);
        let l = l.replace("**", "").replace("__", "").replace('`', "");
        let l = l.trim();
        if !l.is_empty() {
            parts.push(l.to_string());
        }
    }
    parts.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn sentences(text: &str) -> Vec<String> {
    sentences_with(text, &|_, _| false)
}

pub fn sentences_with(text: &str, joins: &dyn Fn(&str, &str) -> bool) -> Vec<String> {
    let t = tidy(text);
    let chars: Vec<char> = t.chars().collect();
    let mut out = vec![];
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        cur.push(c);
        let end = matches!(c, '.' | '!' | '?') && chars.get(i + 1).is_none_or(|n| *n == ' ');
        let abbrev = c == '.'
            && (cur.ends_with("e.g.") || cur.ends_with("i.e.") || cur.ends_with(" vs.") || {
                let after: String = chars.get(i + 2..).map(|r| r.iter().collect()).unwrap_or_default();
                end && !after.is_empty() && joins(&cur, &after)
            });
        if end && !abbrev {
            let s = cur.trim();
            if !s.is_empty() {
                out.push(s.to_string());
            }
            cur.clear();
        }
    }
    let s = cur.trim();
    if !s.is_empty() {
        out.push(s.to_string());
    }
    out
}

pub fn clip(text: &str, max_sentences: usize, max_chars: usize) -> String {
    clip_with(text, max_sentences, max_chars, &|_, _| false)
}

pub fn clip_with(text: &str, max_sentences: usize, max_chars: usize, joins: &dyn Fn(&str, &str) -> bool) -> String {
    let mut out = String::new();
    for s in sentences_with(text, joins).into_iter().take(max_sentences) {
        let len = out.chars().count() + usize::from(!out.is_empty()) + s.chars().count();
        if len > max_chars {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&s);
    }
    out
}

pub fn clip_lines(text: &str, max_lines: usize, max_chars: usize) -> String {
    let mut out: Vec<&str> = vec![];
    let mut n = 0;
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        if out.len() == max_lines || n + l.chars().count() + 1 > max_chars {
            break;
        }
        n += l.chars().count() + 1;
        out.push(l);
    }
    out.join("\n")
}

pub fn ask_short(n: usize, words: usize) -> String {
    let s = if n == 1 { "ONE short sentence".to_string() } else { format!("at most {n} short sentences") };
    format!(" Answer in {s} (at most {words} words in all), plain text, no lists, no headings.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_whole_sentences() {
        let t = "**Fold.** The call needed 40% and you had 25%. Next time count the price first! Extra words here.";
        assert_eq!(clip(t, 2, 200), "Fold. The call needed 40% and you had 25%.");
        assert_eq!(clip(t, 9, 60), "Fold. The call needed 40% and you had 25%.");
        assert_eq!(clip(t, 9, 3), "");
        assert_eq!(sentences("A 3.5 SPR, e.g. this one. Next")[0], "A 3.5 SPR, e.g. this one.");
        assert_eq!(clip("- one\n- two", 1, 50), "one two");
        let moveno = |b: &str, a: &str| b.rsplit(' ').next().is_some_and(|w| w.trim_end_matches('.').chars().all(|c| c.is_ascii_digit())) && a.starts_with('Q');
        assert_eq!(clip_with("White played 3. Qxe5 here. Then more.", 1, 99, &moveno), "White played 3. Qxe5 here.");
    }

    #[test]
    fn clips_whole_lines() {
        assert_eq!(clip_lines("a\n\nbb\nccc\n", 2, 99), "a\nbb");
        assert_eq!(clip_lines("a\nbb\nccc", 9, 5), "a\nbb");
    }
}
