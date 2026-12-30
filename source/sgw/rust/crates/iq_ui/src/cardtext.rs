// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::atomic::{AtomicBool, Ordering};

pub const SUITS: [char; 8] = ['\u{2663}', '\u{2666}', '\u{2665}', '\u{2660}', '\u{2667}', '\u{2662}', '\u{2661}', '\u{2664}'];

static LEGACY: AtomicBool = AtomicBool::new(false);

pub fn set_legacy(on: bool) {
    LEGACY.store(on, Ordering::Relaxed);
}
pub fn legacy() -> bool {
    LEGACY.load(Ordering::Relaxed)
}

pub fn enabled() -> bool {
    !["POKER_SUIT_TEXT", "SGW_SUIT_TEXT"].iter().any(|k| std::env::var(k).is_ok_and(|v| v.trim() == "0"))
}

pub fn suit_index(c: char) -> Option<usize> {
    match c {
        '\u{2663}' | '\u{2667}' | 'c' | 'C' => Some(0),
        '\u{2666}' | '\u{2662}' | 'd' | 'D' => Some(1),
        '\u{2665}' | '\u{2661}' | 'h' | 'H' => Some(2),
        '\u{2660}' | '\u{2664}' | 's' | 'S' => Some(3),
        _ => None,
    }
}

pub fn is_suit_symbol(c: char) -> bool {
    SUITS.contains(&c)
}

pub fn suit_rgb(suit: usize, dark: bool) -> (u8, u8, u8) {
    rgb_for(suit, dark, legacy())
}

pub fn rgb_for(suit: usize, dark: bool, legacy: bool) -> (u8, u8, u8) {
    match (suit, dark, legacy) {
        (0, false, false) => (14, 120, 48),
        (1, false, false) => (30, 80, 200),
        (2, false, _) | (1, false, true) => (200, 16, 50),
        (_, false, _) => (20, 20, 20),
        (0, true, false) => (70, 205, 105),
        (1, true, false) => (110, 160, 255),
        (2, true, _) | (1, true, true) => (255, 95, 110),
        (_, true, _) => DARK_SPADE,
    }
}

pub const DARK_SPADE: (u8, u8, u8) = (164, 164, 176);

pub fn face_rgb(suit: usize) -> (u8, u8, u8) {
    match (suit, legacy()) {
        (0, false) => (20, 140, 60),
        (1, false) => (30, 80, 200),
        (2, _) | (1, true) => (220, 20, 60),
        _ => (20, 20, 20),
    }
}

pub fn suit_hex(suit: usize, dark: bool) -> String {
    let (r, g, b) = suit_rgb(suit, dark);
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn suit_color(suit: usize, dark: bool) -> slint::Color {
    let (r, g, b) = suit_rgb(suit, dark);
    slint::Color::from_rgb_u8(r, g, b)
}

pub fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let lum = |(r, g, b): (u8, u8, u8)| {
        let ch = |v: u8| {
            let c = v as f64 / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub fn delta_e(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let lab = |(r, g, b): (u8, u8, u8)| {
        let ch = |v: u8| {
            let c = v as f64 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let (r, g, b) = (ch(r), ch(g), ch(b));
        let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
        let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        (116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z)))
    };
    let (p, q) = (lab(a), lab(b));
    ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2) + (p.2 - q.2).powi(2)).sqrt()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub start: usize,
    pub end: usize,
    pub suit: usize,
}

fn rank_before(s: &str, at: usize) -> usize {
    let head = &s[..at];
    let take = if head.ends_with("10") {
        2
    } else if head.chars().last().is_some_and(|c| "AKQJT98765432".contains(c)) {
        1
    } else {
        return at;
    };
    let from = at - take;
    let alone = s[..from].chars().last().is_none_or(|c| !c.is_alphanumeric());
    if alone { from } else { at }
}

fn rank_after(s: &str, at: usize) -> usize {
    let tail = &s[at..];
    let take = if tail.starts_with("10") {
        2
    } else if tail.chars().next().is_some_and(|c| "AKQJT98765432".contains(c)) {
        1
    } else {
        return at;
    };
    let to = at + take;
    let alone = s[to..].chars().next().is_none_or(|c| !c.is_alphanumeric());
    if alone { to } else { at }
}

pub fn runs(s: &str) -> Vec<Run> {
    let mut out = vec![];
    for (i, c) in s.char_indices() {
        let Some(suit) = is_suit_symbol(c).then(|| suit_index(c)).flatten() else { continue };
        let end_sym = i + c.len_utf8();
        let mut start = rank_before(s, i);
        if let Some(last) = out.last() {
            let last: &Run = last;
            if start < last.end {
                start = i.max(last.end);
            }
        }
        let end = if start == i { rank_after(s, end_sym) } else { end_sym };
        out.push(Run { start, end, suit });
    }
    out
}

pub fn escape(s: &str) -> String {
    escape_from(s, true)
}

fn escape_from(s: &str, line_start: bool) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let last = s.split('\n').count() - 1;
    for (n, line) in s.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        if line.trim().is_empty() && n > 0 && n < last {
            out.push('\u{a0}');
            continue;
        }
        let mut lead = n > 0 || line_start;
        for c in line.chars() {
            if lead && (c == ' ' || c == '\t') {
                out.push('\u{a0}');
                if c == '\t' {
                    out.push_str("\u{a0}\u{a0}\u{a0}");
                }
                continue;
            }
            lead = false;
            if c.is_ascii_punctuation() {
                out.push('\\');
            }
            if c != '\r' {
                out.push(c);
            }
        }
    }
    out
}

pub fn markup(s: &str, dark: bool) -> String {
    let mut out = String::new();
    let mut at = 0;
    for r in runs(s) {
        out.push_str(&escape_from(&s[at..r.start], at == 0 || s[..at].ends_with('\n')));
        out.push_str(&format!("<font color=\"{}\">{}</font>", suit_hex(r.suit, dark), escape_from(&s[r.start..r.end], false)));
        at = r.end;
    }
    out.push_str(&escape_from(&s[at..], at == 0 || s[..at].ends_with('\n')));
    out
}

pub fn styled(s: &str, dark: bool) -> slint::StyledText {
    if !enabled() || !s.chars().any(is_suit_symbol) {
        return plain(s);
    }
    slint::StyledText::from_markdown(&markup(s, dark)).unwrap_or_else(|_| plain(s))
}

pub fn plain(s: &str) -> slint::StyledText {
    slint::StyledText::from_markdown(&escape(s)).unwrap_or_else(|_| slint::StyledText::from_plain_text(s))
}

