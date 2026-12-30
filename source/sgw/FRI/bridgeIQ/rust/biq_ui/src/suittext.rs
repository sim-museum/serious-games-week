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

