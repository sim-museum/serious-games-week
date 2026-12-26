// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use std::sync::atomic::{AtomicBool, Ordering};

static OFF: AtomicBool = AtomicBool::new(false);
static READ_ENV: std::sync::Once = std::sync::Once::new();

pub fn on() -> bool {
    READ_ENV.call_once(|| {
        if std::env::var("BIQ_SUIT_TEXT").map(|v| v.trim() == "0").unwrap_or(false) {
            OFF.store(true, Ordering::Relaxed);
        }
    });
    !OFF.load(Ordering::Relaxed)
}

pub fn set_on(v: bool) {
    let _ = on();
    OFF.store(!v, Ordering::Relaxed);
}

pub fn generation() -> i32 {
    (crate::view::legacy_colors() as i32) * 2 + on() as i32
}

pub fn suit_of(c: char) -> Option<Suit> {
    match c {
        '\u{2660}' | '\u{2664}' => Some(SPADES),
        '\u{2665}' | '\u{2661}' => Some(HEARTS),
        '\u{2666}' | '\u{2662}' => Some(DIAMONDS),
        '\u{2663}' | '\u{2667}' => Some(CLUBS),
        _ => None,
    }
}

pub fn has_suit(t: &str) -> bool {
    t.chars().any(|c| suit_of(c).is_some())
}

pub const DARK_SPADE: u32 = 0xa4a4b0;
pub const OLD_DARK_SPADE: u32 = 0xe8eef6;

pub fn dark_rgb(su: usize) -> u32 {
    match su {
        0 if on() => DARK_SPADE,
        0 => OLD_DARK_SPADE,
        s => [DARK_SPADE, 0xff6b6b, 0x5aa6ff, 0x57d07b][s.min(3)],
    }
}

pub fn rgb(s: Suit, dark: bool, legacy: bool) -> u32 {
    let s = if legacy {
        match s {
            DIAMONDS => HEARTS,
            CLUBS => SPADES,
            o => o,
        }
    } else {
        s
    };
    if dark {
        [DARK_SPADE, 0xff6b6b, 0x5aa6ff, 0x57d07b][(s as usize).min(3)]
    } else {
        [0x000000, 0xd23b3b, 0x0000cc, 0x006400][(s as usize).min(3)]
    }
}

pub fn color(c: u32) -> slint::Color {
    slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub suit: Option<Suit>,
}

fn is_rank(c: char) -> bool {
    matches!(c, 'A' | 'K' | 'Q' | 'J' | 'T' | 'x' | '0'..='9')
}

pub fn runs(text: &str) -> Vec<Run> {
    let ch: Vec<char> = text.chars().collect();
    let mut out: Vec<Run> = vec![];
    let mut plain = String::new();
    let mut i = 0;
    while i < ch.len() {
        let Some(s) = suit_of(ch[i]) else {
            plain.push(ch[i]);
            i += 1;
            continue;
        };
        let pc: Vec<char> = plain.chars().collect();
        let mut k = pc.len();
        while k > 0 && is_rank(pc[k - 1]) {
            k -= 1;
        }
        if k < pc.len() && k > 0 && pc[k - 1].is_alphanumeric() {
            k = pc.len();
        }
        let before: String = pc[k..].iter().collect();
        let rest: String = pc[..k].iter().collect();
        if !rest.is_empty() {
            out.push(Run { text: rest, suit: None });
        }
        plain.clear();
        let mut j = i + 1;
        while j < ch.len() && is_rank(ch[j]) {
            j += 1;
        }
        if j < ch.len() && ch[j].is_alphanumeric() {
            j = i + 1;
        }
        let mut t = before;
        t.extend(&ch[i..j]);
        out.push(Run { text: t, suit: Some(s) });
        i = j;
    }
    if !plain.is_empty() {
        out.push(Run { text: plain, suit: None });
    }
    out
}

pub fn markup(text: &str, dark: bool, bold: bool, legacy: bool) -> String {
    let colour = on();
    let mut out = String::new();
    for (n, line) in text.replace('\t', "    ").replace("\r\n", "\n").split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let mut body = String::new();
        let mut prev_space = true;
        for r in runs(line) {
            let mut esc = String::new();
            for c in r.text.chars() {
                if c == ' ' {
                    if prev_space {
                        esc.push('\u{a0}');
                    } else {
                        esc.push(' ');
                    }
                    prev_space = true;
                    continue;
                }
                prev_space = false;
                if c.is_ascii_punctuation() {
                    esc.push('\\');
                }
                esc.push(c);
            }
            match r.suit {
                Some(s) if colour => out_push_font(&mut body, &esc, rgb(s, dark, legacy)),
                _ => body.push_str(&esc),
            }
        }
        while body.ends_with(' ') {
            body.pop();
            body.push('\u{a0}');
        }
        if body.is_empty() {
            body.push('\u{a0}');
        }
        if bold && body.chars().next().is_some_and(|c| !c.is_whitespace()) && body.chars().last().is_some_and(|c| !c.is_whitespace()) {
            out.push_str("**");
            out.push_str(&body);
            out.push_str("**");
        } else {
            out.push_str(&body);
        }
    }
    out
}

fn out_push_font(body: &mut String, esc: &str, c: u32) {
    body.push_str(&format!("<font color=\"#{c:06x}\">{esc}</font>"));
}

pub fn styled(text: &str, dark: bool, bold: bool) -> slint::StyledText {
    let legacy = crate::view::legacy_colors();
    slint::StyledText::from_markdown(&markup(text, dark, bold, legacy)).unwrap_or_else(|_| slint::StyledText::from_plain_text(text))
}

pub fn split_sp(s: &crate::analysis::Sp) -> Vec<crate::analysis::Sp> {
    let legacy = crate::view::legacy_colors();
    if !on() || s.rule || s.bg != 0 || !has_suit(&s.t) || [SPADES, HEARTS, DIAMONDS, CLUBS].iter().any(|&su| s.fg != 0 && s.fg == rgb(su, true, legacy)) {
        return vec![s.clone()];
    }
    let rs = runs(&s.t);
    if s.bd != 0 {
        let suits: std::collections::BTreeSet<Suit> = rs.iter().filter_map(|r| r.suit).collect();
        let mut o = s.clone();
        if suits.len() == 1 {
            o.fg = rgb(*suits.iter().next().unwrap(), true, legacy);
        }
        return vec![o];
    }
    rs.into_iter()
        .map(|r| {
            let mut o = s.clone();
            o.t = r.text;
            if let Some(su) = r.suit {
                o.fg = rgb(su, true, legacy);
            }
            o
        })
        .collect()
}

pub fn ov_lines(text: &str) -> Vec<crate::OvLine> {
    let plain = slint::Color::from_rgb_u8(0x20, 0x20, 0x20);
    let legacy = crate::view::legacy_colors();
    let colour = on();
    text.lines()
        .map(|l| {
            let spans: Vec<crate::OvSpan> = runs(l)
                .into_iter()
                .map(|r| crate::OvSpan {
                    color: match r.suit {
                        Some(s) if colour => color(rgb(s, false, legacy)),
                        _ => plain,
                    },
                    text: r.text.into(),
                })
                .collect();
            crate::OvLine { spans: slint::ModelRc::new(slint::VecModel::from(spans)) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(t: &str, s: Option<Suit>) -> Run {
        Run { text: t.into(), suit: s }
    }

    #[test]
    fn runs_cut_cards_and_suits() {
        assert_eq!(runs("lead the 8\u{2663} or K\u{2665}"), vec![r("lead the ", None), r("8\u{2663}", Some(CLUBS)), r(" or ", None), r("K\u{2665}", Some(HEARTS))]);
        assert_eq!(runs("2\u{2660} 10\u{2666}"), vec![r("2\u{2660}", Some(SPADES)), r(" ", None), r("10\u{2666}", Some(DIAMONDS))]);
        assert_eq!(runs("\u{2660}AQ7 \u{2665}"), vec![r("\u{2660}AQ7", Some(SPADES)), r(" ", None), r("\u{2665}", Some(HEARTS))]);
        assert_eq!(runs("\u{2660}Ace"), vec![r("\u{2660}", Some(SPADES)), r("Ace", None)]);
        assert_eq!(runs("W\u{2665}"), vec![r("W", None), r("\u{2665}", Some(HEARTS))]);
        assert_eq!(runs("\u{2664}\u{2661}\u{2662}\u{2667}").iter().map(|x| x.suit).collect::<Vec<_>>(), vec![Some(SPADES), Some(HEARTS), Some(DIAMONDS), Some(CLUBS)]);
        for t in ["", "no suits", "1\u{2663}-1\u{2665}; 1NT", "  \u{2660} AKQ  \u{2665} 2\n"] {
            assert_eq!(runs(t).iter().map(|x| x.text.as_str()).collect::<String>(), t);
        }
    }

    #[test]
    fn colours_for_all_four_suits_light_dark_legacy() {
        crate::view::set_legacy_colors(false);
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            assert_eq!(color(rgb(s, false, false)), crate::view::suit_color(s), "suit {s}");
        }
        assert_eq!([rgb(SPADES, false, false), rgb(HEARTS, false, false), rgb(DIAMONDS, false, false), rgb(CLUBS, false, false)], [0x000000, 0xd23b3b, 0x0000cc, 0x006400]);
        crate::view::set_legacy_colors(true);
        for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
            assert_eq!(color(rgb(s, false, true)), crate::view::suit_color(s), "legacy suit {s}");
        }
        crate::view::set_legacy_colors(false);
        assert_eq!([rgb(SPADES, true, false), rgb(HEARTS, true, false), rgb(DIAMONDS, true, false), rgb(CLUBS, true, false)], [0xa4a4b0, 0xff6b6b, 0x5aa6ff, 0x57d07b]);
        assert_eq!([rgb(SPADES, true, true), rgb(HEARTS, true, true), rgb(DIAMONDS, true, true), rgb(CLUBS, true, true)], [0xa4a4b0, 0xff6b6b, 0xff6b6b, 0xa4a4b0]);
        fn lum(c: u32) -> f64 {
            let f = |v: u32| {
                let x = v as f64 / 255.0;
                if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f((c >> 16) & 255) + 0.7152 * f((c >> 8) & 255) + 0.0722 * f(c & 255)
        }
        let ratio = |a: u32, b: u32| {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        for legacy in [false, true] {
            for s in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                for bg in [0x0d1b2a, 0x13263a, 0x1b2b3b, 0x24384c] {
                    assert!(ratio(rgb(s, true, legacy), bg) >= 3.0, "dark suit {s} legacy {legacy} on {bg:06x}");
                }
                for bg in [0xffffff, 0xf2f2f2, 0xe8e8e8] {
                    assert!(ratio(rgb(s, false, legacy), bg) >= 3.0, "light suit {s} legacy {legacy} on {bg:06x}");
                }
            }
        }
    }

    #[test]
    fn spades_readable_not_white_and_apart_from_clubs() {
        fn rgb3(c: u32) -> (u8, u8, u8) {
            ((c >> 16) as u8, (c >> 8) as u8, c as u8)
        }
        fn lin(v: u8) -> f64 {
            let x = v as f64 / 255.0;
            if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
        }
        fn lum(c: u32) -> f64 {
            let (r, g, b) = rgb3(c);
            0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
        }
        fn ratio(a: u32, b: u32) -> f64 {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        }
        fn delta_e(a: u32, b: u32) -> f64 {
            let lab = |c: u32| {
                let (r, g, b) = rgb3(c);
                let (r, g, b) = (lin(r), lin(g), lin(b));
                let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
                let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
                let f = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
                (116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z)))
            };
            let (p, q) = (lab(a), lab(b));
            ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2) + (p.2 - q.2).powi(2)).sqrt()
        }
        let darks = [0x0d1b2a, 0x13263a, 0x1b2b3b, 0x24384c, 0x111111, 0x2a2a2a];
        let lights = [0xffffff, 0xf2f2f2, 0xe8e8e8];
        for dark in [true, false] {
            let (s, c) = (rgb(SPADES, dark, false), rgb(CLUBS, dark, false));
            assert!(delta_e(s, c) >= 30.0, "dark {dark}: spade {s:06x} v club {c:06x}: {:.1}", delta_e(s, c));
            let all = [SPADES, HEARTS, DIAMONDS, CLUBS].map(|x| rgb(x, dark, false));
            for i in 0..4 {
                for j in i + 1..4 {
                    assert!(delta_e(all[i], all[j]) >= 25.0, "dark {dark}: suits {i} {j}: {:.1}", delta_e(all[i], all[j]));
                }
            }
            for bg in if dark { darks.to_vec() } else { lights.to_vec() } {
                assert!(ratio(s, bg) >= 4.5, "dark {dark}: spade {s:06x} on {bg:06x}: {:.2}", ratio(s, bg));
                assert!(ratio(c, bg) >= 4.5, "dark {dark}: club {c:06x} on {bg:06x}: {:.2}", ratio(c, bg));
            }
        }
        for legacy in [false, true] {
            let s = rgb(SPADES, true, legacy);
            assert_eq!(s, DARK_SPADE);
            assert_eq!(rgb3(s), (164, 164, 176));
            assert!(ratio(s, 0xffffff) >= 2.0, "spade {s:06x} v white: {:.2}", ratio(s, 0xffffff));
            for text in [0xe8eef6, 0xe8eef4, 0xcccccc, 0xdddddd] {
                assert!(delta_e(s, text) >= 12.0, "spade v plain text {text:06x}: {:.1}", delta_e(s, text));
            }
        }
        if on() {
            assert_eq!([0, 1, 2, 3].map(dark_rgb), [DARK_SPADE, 0xff6b6b, 0x5aa6ff, 0x57d07b]);
        }
    }

    #[test]
    fn markup_colours_and_parses() {
        set_on(true);
        let m = markup("K\u{2665} and 8\u{2663}", false, false, false);
        assert_eq!(m, "<font color=\"#d23b3b\">K\u{2665}</font> and <font color=\"#006400\">8\u{2663}</font>");
        let m = markup("2\u{2660} \u{2666}", true, false, false);
        assert!(m.contains("#a4a4b0\">2\u{2660}<") && m.contains("#5aa6ff\">\u{2666}<"), "{m}");
        let m = markup("\u{2666}J", false, false, true);
        assert!(m.contains("#d23b3b\">\u{2666}J<"), "{m}");
        for t in ["1. *not* _a_ list # [x](y) <b> & `c` \\ 2\u{2660}", "  \u{2660} AKQ   \u{2665} -\n\n- item\n    code?", "**", "\u{2660}"] {
            let st = slint::StyledText::from_markdown(&markup(t, false, true, false));
            assert!(st.is_ok(), "{t:?} -> {:?}", markup(t, false, true, false));
            let dbg = format!("{:?}", st.unwrap());
            match t {
                "**" => assert!(dbg.contains("text: \"**\""), "{dbg}"),
                "\u{2660}" => assert!(dbg.contains("text: \"\u{2660}\""), "{dbg}"),
                _ if t.starts_with("1.") => assert!(dbg.contains("1. *not* _a_ list # [x](y) <b> & `c`"), "{dbg}"),
                _ => assert_eq!(dbg.matches("StyledTextParagraph").count(), 4, "{dbg}"),
            }
        }
        set_on(false);
        assert!(!markup("K\u{2665}", false, false, false).contains("font"));
        set_on(true);
    }

    #[test]
    fn analysis_spans_split() {
        use crate::analysis::Sp;
        set_on(true);
        crate::view::set_legacy_colors(false);
        let s = Sp { t: "\u{2660}K: West \u{b7} \u{2665}Q: East".into(), ..Default::default() };
        let v = split_sp(&s);
        assert_eq!(v.iter().map(|x| x.t.as_str()).collect::<String>(), s.t);
        assert_eq!(v[0].t, "\u{2660}K");
        assert_eq!(v[0].fg, 0xa4a4b0);
        assert_eq!(v[2].t, "\u{2665}Q");
        assert_eq!(v[2].fg, 0xff6b6b);
        assert_eq!(v[1].fg, 0);
        let c = Sp { t: "\u{2660}K".into(), bg: 0xffd84d, fg: 0x06121f, ..Default::default() };
        assert_eq!(split_sp(&c), vec![c.clone()]);
        let bx = Sp { t: "\u{2666}9".into(), bd: 0x3fb950, ..Default::default() };
        let o = split_sp(&bx);
        assert_eq!(o.len(), 1);
        assert_eq!(o[0].fg, 0x5aa6ff);
        set_on(false);
        assert_eq!(split_sp(&s), vec![s.clone()]);
        set_on(true);
    }
}
