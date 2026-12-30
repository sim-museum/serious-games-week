// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::diagram::{bridge_card, bridge_suits};
use crate::pdf::{text_width, Canvas, Font, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CardStyle {
    #[default]
    Plain,
    Won(u8),
    Played,
    Best,
    Dim,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CardMark {
    pub seat: usize,
    pub card: String,
    pub note: String,
    pub style: CardStyle,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Auction {
    pub dealer: usize,
    pub calls: Vec<String>,
    pub under: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct BridgeDeal {
    pub hands: [String; 4],
    pub names: [String; 4],
    pub marks: Vec<CardMark>,
    pub table: [String; 4],
    pub played: Option<usize>,
    pub left: Vec<String>,
    pub right: Vec<String>,
    pub auction: Option<Auction>,
    pub legend: Vec<(CardStyle, String, String)>,
    pub flow: Option<crate::flow::Flow>,
}

impl BridgeDeal {
    pub fn new(hands: [&str; 4]) -> BridgeDeal {
        BridgeDeal { hands: hands.map(String::from), names: ["North", "East", "South", "West"].map(String::from), ..BridgeDeal::default() }
    }
}

const NOMINAL: f64 = 495.0;
const BLUE: Rgb = Rgb(0.08, 0.30, 0.78);
const DARK_RED: Rgb = Rgb(0.70, 0.08, 0.08);
const RED: Rgb = Rgb(0.86, 0.10, 0.10);
const GREEN: Rgb = Rgb(0.04, 0.45, 0.12);
const GREEN_BOX: Rgb = Rgb(0.84, 0.96, 0.84);
const GREY: Rgb = Rgb(0.45, 0.45, 0.45);
const SUITS: [char; 4] = ['\u{2660}', '\u{2665}', '\u{2666}', '\u{2663}'];
const SEATS: [&str; 4] = ["North", "East", "South", "West"];

fn rank_word(r: char) -> String {
    if r == 'T' { "10".into() } else { r.to_string() }
}

struct Geo {
    scale: f64,
    fs: f64,
    lead: f64,
    pad: f64,
    hands_w: f64,
    block_h: f64,
    gap: f64,
    hands_h: f64,
    panel_h: f64,
}

impl BridgeDeal {
    fn geo(&self, w: f64) -> Geo {
        let scale = w / NOMINAL;
        let fs = 9.6 * scale;
        let lead = fs * 1.36;
        let pad = 6.0 * scale;
        let hands_w = w * 0.635;
        let block_h = fs + 4.0 * lead + 2.0 * scale;
        let gap = 4.0 * scale;
        let hands_h = 2.0 * pad + 3.0 * block_h + 2.0 * gap;
        let small = fs * 0.88;
        let a_lead = small * 1.32;
        let mut panel_h = pad;
        if let Some(a) = &self.auction {
            let n = a.calls.len() + (a.dealer + 1) % 4;
            let rows = n.div_ceil(4).max(1);
            panel_h += a_lead * (1 + rows) as f64 + 4.0 * scale + a.under.len() as f64 * a_lead;
        }
        if !self.legend.is_empty() {
            let pw = w - hands_w - 12.0 * scale - 22.0 * scale;
            panel_h += 6.0 * scale + a_lead * 0.3;
            for (_, _, words) in &self.legend {
                let n = crate::wrap(words, Font::Regular, small * 0.92, pw).len().max(1);
                panel_h += a_lead * 1.15 + (n - 1) as f64 * small * 1.1;
            }
            panel_h += small * 0.6;
        }
        if let Some(f) = &self.flow {
            panel_h += 6.0 * scale + f.narrow_height(w - hands_w - 12.0 * scale);
        }
        Geo { scale, fs, lead, pad, hands_w, block_h, gap, hands_h, panel_h: panel_h + pad }
    }

    pub fn ratio(&self) -> f64 {
        let g = self.geo(NOMINAL);
        (g.hands_h.max(g.panel_h) / NOMINAL).clamp(0.2, 1.2)
    }

    fn mark(&self, seat: usize, k: usize, r: char) -> Option<&CardMark> {
        self.marks.iter().find(|m| m.seat == seat && bridge_card(&m.card) == Some((k, r)))
    }

    pub fn draw(&self, c: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
        let g = self.geo(w);
        let top = y + h;
        c.save();
        c.fill_colour(Rgb(0.985, 0.98, 0.965));
        c.stroke_colour(Rgb(0.7, 0.7, 0.7));
        c.line_width(0.5);
        c.rect(x, top - g.hands_h, g.hands_w, g.hands_h);
        c.fill_stroke();
        let col = g.hands_w / 3.0;
        let n_top = top - g.pad;
        let m_top = n_top - g.block_h - g.gap;
        let s_top = m_top - g.block_h - g.gap;
        self.hand(c, &g, 0, x + col + g.pad * 0.5, n_top, col * 1.25);
        self.hand(c, &g, 3, x + g.pad, m_top, col - g.pad);
        self.hand(c, &g, 1, x + 2.0 * col + g.pad * 0.5, m_top, col - g.pad);
        self.hand(c, &g, 2, x + col + g.pad * 0.5, s_top, col * 1.25);
        self.compass(c, &g, x + col + g.pad * 0.5, m_top - g.fs * 0.2, col * 0.78, g.block_h - g.fs * 0.4);
        let small = g.fs * 0.82;
        c.fill_colour(GREY);
        for (i, l) in self.left.iter().take(4).enumerate() {
            c.text(x + g.pad, n_top - small - i as f64 * small * 1.25, Font::Regular, small, l);
        }
        for (i, l) in self.right.iter().take(4).enumerate() {
            c.text_right(x + g.hands_w - g.pad, n_top - small - i as f64 * small * 1.25, Font::Regular, small, l);
        }
        self.panel(c, &g, x + g.hands_w + 12.0 * g.scale, top - g.pad, w - g.hands_w - 12.0 * g.scale);
        c.restore();
    }

    fn hand(&self, c: &mut Canvas, g: &Geo, seat: usize, hx: f64, top: f64, width: f64) {
        let fs = g.fs;
        c.fill_colour(GREY);
        c.text(hx, top - fs * 0.85, Font::Bold, fs * 0.86, &self.names[seat]);
        let suits = bridge_suits(&self.hands[seat]);
        for (k, ranks) in suits.iter().enumerate() {
            let base = top - fs - g.lead * (k as f64 + 0.78);
            let cards: Vec<(char, String, Option<&CardMark>)> = ranks.chars().map(|r| (r, rank_word(r), self.mark(seat, k, r))).collect();
            let width_at = |s: f64| -> f64 {
                cards
                    .iter()
                    .map(|(_, w, m)| {
                        let f = if m.is_some_and(|m| m.style != CardStyle::Plain && m.style != CardStyle::Dim) { Font::Bold } else { Font::Regular };
                        text_width(f, s, w) + m.filter(|m| !m.note.is_empty()).map(|m| text_width(Font::Regular, s * 0.62, &m.note) + 0.6 + s * 0.18).unwrap_or(0.0) + s * 0.32
                    })
                    .sum()
            };
            let room = width - fs * 1.05;
            let full = width_at(fs);
            let s = if full > room && full > 0.0 { (fs * room / full).max(fs * 0.55) } else { fs };
            c.fill_colour(Rgb::BLACK);
            c.text(hx, base, Font::Regular, fs, &SUITS[k].to_string());
            let mut cx = hx + fs * 1.0;
            if cards.is_empty() {
                c.fill_colour(Rgb::BLACK);
                c.text(cx, base, Font::Regular, s, "\u{2014}");
            }
            for (_, word, m) in &cards {
                let style = m.map(|m| m.style).unwrap_or_default();
                let note = m.map(|m| m.note.as_str()).unwrap_or("");
                let font = if matches!(style, CardStyle::Plain | CardStyle::Dim) { Font::Regular } else { Font::Bold };
                let ww = text_width(font, s, word);
                let nw = if note.is_empty() { 0.0 } else { text_width(Font::Regular, s * 0.62, note) + 0.6 };
                let ink = match style {
                    CardStyle::Plain => Rgb::BLACK,
                    CardStyle::Won(0) => BLUE,
                    CardStyle::Won(_) => DARK_RED,
                    CardStyle::Played => RED,
                    CardStyle::Best => GREEN,
                    CardStyle::Dim => Rgb(0.6, 0.6, 0.6),
                };
                match style {
                    CardStyle::Best => {
                        c.fill_colour(GREEN_BOX);
                        c.stroke_colour(GREEN);
                        c.line_width(0.8);
                        c.rect(cx - 1.3, base - s * 0.36, ww + nw + 2.6, s * 1.2);
                        c.fill_stroke();
                    }
                    CardStyle::Played => {
                        c.stroke_colour(RED);
                        c.line_width(1.2);
                        c.rect(cx - 1.3, base - s * 0.36, ww + nw + 2.6, s * 1.2);
                        c.stroke();
                    }
                    _ => {}
                }
                c.fill_colour(ink);
                c.text(cx, base, font, s, word);
                if !note.is_empty() {
                    c.fill_colour(if style == CardStyle::Plain { GREY } else { ink });
                    c.text(cx + ww + 0.6, base - s * 0.26, Font::Regular, s * 0.62, note);
                }
                cx += ww + nw + s * if note.is_empty() { 0.32 } else { 0.5 } + if matches!(style, CardStyle::Best | CardStyle::Played) { 1.4 } else { 0.0 };
            }
        }
    }

    fn compass(&self, c: &mut Canvas, g: &Geo, x: f64, top: f64, w: f64, h: f64) {
        let y = top - h;
        c.fill_colour(Rgb(0.93, 0.95, 0.93));
        c.stroke_colour(Rgb(0.55, 0.6, 0.55));
        c.line_width(0.6);
        c.rect(x, y, w, h);
        c.fill_stroke();
        let small = g.fs * 0.72;
        let cs = g.fs * 0.95;
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        let spots = [(cx, top - cs * 1.15), (x + w - cs * 1.25, cy - cs * 0.35), (cx, y + cs * 0.4), (x + cs * 1.25, cy - cs * 0.35)];
        let empty = self.table.iter().all(|t| bridge_card(t).is_none());
        for (seat, (sx, sy)) in spots.iter().enumerate() {
            match bridge_card(&self.table[seat]) {
                Some((k, r)) => {
                    let label = format!("{}{}", SUITS[k], rank_word(r));
                    let tw = text_width(Font::Bold, cs, &label);
                    c.fill_colour(Rgb::WHITE);
                    c.stroke_colour(Rgb(0.4, 0.4, 0.4));
                    c.line_width(0.5);
                    c.rect(sx - tw / 2.0 - 2.0, sy - cs * 0.3, tw + 4.0, cs * 1.25);
                    c.fill_stroke();
                    if self.played == Some(seat) {
                        c.stroke_colour(RED);
                        c.line_width(1.4);
                        c.rect(sx - tw / 2.0 - 3.5, sy - cs * 0.45, tw + 7.0, cs * 1.55);
                        c.stroke();
                    }
                    c.fill_colour(Rgb::BLACK);
                    c.text_centred(*sx, *sy, Font::Bold, cs, &label);
                }
                None if empty => {
                    c.fill_colour(GREY);
                    c.text_centred(*sx, sy + cs * 0.1, Font::Bold, small, &SEATS[seat][..1]);
                }
                None => {}
            }
        }
    }

    fn panel(&self, c: &mut Canvas, g: &Geo, x: f64, top: f64, w: f64) {
        let small = g.fs * 0.88;
        let lead = small * 1.32;
        let mut yy = top;
        if let Some(a) = self.auction.as_ref().filter(|a| !a.calls.is_empty()) {
            let cw = w / 4.0;
            yy -= small;
            c.fill_colour(Rgb::BLACK);
            for (i, s) in ["West", "North", "East", "South"].iter().enumerate() {
                c.text(x + i as f64 * cw, yy, Font::Bold, small, s);
            }
            c.stroke_colour(Rgb(0.6, 0.6, 0.6));
            c.line_width(0.5);
            c.line(x, yy - small * 0.35, x + w - 2.0, yy - small * 0.35);
            let skip = (a.dealer + 1) % 4;
            let head = yy;
            for (i, call) in a.calls.iter().enumerate() {
                let p = skip + i;
                yy = head - lead * (p / 4 + 1) as f64;
                c.fill_colour(Rgb::BLACK);
                c.text(x + (p % 4) as f64 * cw, yy, Font::Regular, small, call);
            }
            yy -= 4.0 * g.scale;
        }
        if let Some(a) = &self.auction {
            for l in &a.under {
                yy -= lead;
                c.fill_colour(Rgb::BLACK);
                c.text(x, yy, Font::Regular, small, l);
            }
        }
        if !self.legend.is_empty() {
            yy -= 6.0 * g.scale + lead * 0.3;
            for (style, note, words) in &self.legend {
                yy -= lead * 1.15;
                let font = if matches!(style, CardStyle::Plain | CardStyle::Dim) { Font::Regular } else { Font::Bold };
                let s = small;
                let ww = text_width(font, s, "A");
                let nw = if note.is_empty() { 0.0 } else { text_width(Font::Regular, s * 0.62, note) + 0.6 };
                let ink = match style {
                    CardStyle::Plain => Rgb::BLACK,
                    CardStyle::Won(0) => BLUE,
                    CardStyle::Won(_) => DARK_RED,
                    CardStyle::Played => RED,
                    CardStyle::Best => GREEN,
                    CardStyle::Dim => Rgb(0.6, 0.6, 0.6),
                };
                let sx = x + 1.5;
                match style {
                    CardStyle::Best => {
                        c.fill_colour(GREEN_BOX);
                        c.stroke_colour(GREEN);
                        c.line_width(0.8);
                        c.rect(sx - 1.3, yy - s * 0.36, ww + nw + 2.6, s * 1.2);
                        c.fill_stroke();
                    }
                    CardStyle::Played => {
                        c.stroke_colour(RED);
                        c.line_width(1.2);
                        c.rect(sx - 1.3, yy - s * 0.36, ww + nw + 2.6, s * 1.2);
                        c.stroke();
                    }
                    _ => {}
                }
                c.fill_colour(ink);
                c.text(sx, yy, font, s, "A");
                if !note.is_empty() {
                    c.fill_colour(if *style == CardStyle::Plain { GREY } else { ink });
                    c.text(sx + ww + 0.6, yy - s * 0.26, Font::Regular, s * 0.62, note);
                }
                let tx = x + 22.0 * g.scale;
                let lines = crate::wrap(words, Font::Regular, small * 0.92, w - 22.0 * g.scale);
                c.fill_colour(Rgb(0.2, 0.2, 0.2));
                for (i, l) in lines.iter().enumerate() {
                    if i > 0 {
                        yy -= small * 1.1;
                    }
                    c.text(tx, yy, Font::Regular, small * 0.92, l);
                }
            }
            yy -= small * 0.6;
        }
        if let Some(f) = &self.flow {
            if yy < top {
                yy -= 6.0 * g.scale;
            }
            f.draw_narrow(c, x, yy, w);
        }
    }
}
