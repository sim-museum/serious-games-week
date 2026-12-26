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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_suits_each_in_its_colour() {
        let s = "8\u{2663} K\u{2666} 10\u{2665} A\u{2660}";
        let r = runs(s);
        assert_eq!(r.len(), 4);
        assert_eq!(r.iter().map(|r| r.suit).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        assert_eq!(&s[r[2].start..r[2].end], "10\u{2665}");
        let m = markup(s, true);
        for k in 0..4 {
            assert!(m.contains(&suit_hex(k, true)), "{m}");
        }
        let cols: Vec<_> = (0..4).map(|k| rgb_for(k, true, false)).collect();
        for (i, a) in cols.iter().enumerate() {
            assert!(*a != (0, 0, 0) && *a != (255, 255, 255));
            for b in &cols[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn contrast_on_dark_and_light() {
        let darks = [(0x11, 0x11, 0x11), (0x18, 0x18, 0x18), (0x1a, 0x1a, 0x1a), (0x22, 0x22, 0x22), (0x12, 0x1a, 0x12), (0x2a, 0x2a, 0x2a)];
        let lights = [(255, 255, 255), (0xf0, 0xf0, 0xf0)];
        for legacy in [false, true] {
            for k in 0..4 {
                for bg in darks {
                    let c = contrast(rgb_for(k, true, legacy), bg);
                    assert!(c >= 4.5, "suit {k} legacy {legacy} on {bg:?}: {c:.2}");
                }
                for bg in lights {
                    let c = contrast(rgb_for(k, false, legacy), bg);
                    assert!(c >= 4.5, "suit {k} legacy {legacy} light on {bg:?}: {c:.2}");
                }
            }
        }
    }

    #[test]
    fn spades_readable_not_white_and_apart_from_clubs() {
        let darks = [(0x11, 0x11, 0x11), (0x18, 0x18, 0x18), (0x1a, 0x1a, 0x1a), (0x22, 0x22, 0x22), (0x12, 0x1a, 0x12), (0x2a, 0x2a, 0x2a)];
        let navy = [(0x0d, 0x1b, 0x2a), (0x13, 0x26, 0x3a), (0x1b, 0x2b, 0x3b), (0x24, 0x38, 0x4c)];
        let lights = [(255, 255, 255), (0xf0, 0xf0, 0xf0)];
        let white = (255, 255, 255);
        for dark in [true, false] {
            let s = rgb_for(3, dark, false);
            let c = rgb_for(0, dark, false);
            let d = delta_e(s, c);
            assert!(d >= 30.0, "dark {dark}: spade {s:?} v club {c:?} Delta E {d:.1}");
            for i in 0..4 {
                for j in i + 1..4 {
                    let d = delta_e(rgb_for(i, dark, false), rgb_for(j, dark, false));
                    assert!(d >= 25.0, "dark {dark}: suits {i} and {j} Delta E {d:.1}");
                }
            }
            for bg in if dark { darks.iter().chain(navy.iter()).copied().collect::<Vec<_>>() } else { lights.to_vec() } {
                assert!(contrast(s, bg) >= 4.5, "dark {dark}: spade {s:?} on {bg:?}: {:.2}", contrast(s, bg));
                assert!(contrast(c, bg) >= 4.5, "dark {dark}: club {c:?} on {bg:?}: {:.2}", contrast(c, bg));
            }
        }
        for legacy in [false, true] {
            let s = rgb_for(3, true, legacy);
            assert_eq!(s, DARK_SPADE);
            assert!(contrast(s, white) >= 2.0, "spade {s:?} too close to white: {:.2}", contrast(s, white));
            for text in [(0xcc, 0xcc, 0xcc), (0xdd, 0xdd, 0xdd), (0xe8, 0xee, 0xf6), (215, 215, 222)] {
                let d = delta_e(s, text);
                assert!(d >= 12.0, "spade {s:?} v plain text {text:?}: Delta E {d:.1}");
            }
        }
    }

    #[test]
    fn rank_forms_and_bare_suits() {
        let s = "Outs: \u{2660}4 \u{2663}4 flush draw on \u{2665}; AK\u{2666}x";
        let r = runs(s);
        let parts: Vec<&str> = r.iter().map(|r| &s[r.start..r.end]).collect();
        assert_eq!(parts, vec!["\u{2660}4", "\u{2663}4", "\u{2665}", "\u{2666}"]);
    }

    #[test]
    fn escape_keeps_the_text() {
        let s = "1. Pot $8 | *call* [x] <b> #1\n    - indented\n";
        let st = slint::StyledText::from_markdown(&escape(s));
        assert!(st.is_ok());
        let m = markup("Board: 8\u{2660} 10\u{2660} 8\u{2665} (50%)", true);
        assert!(slint::StyledText::from_markdown(&m).is_ok(), "{m}");
    }
}
