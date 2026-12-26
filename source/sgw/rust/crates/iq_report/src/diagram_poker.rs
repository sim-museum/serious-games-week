// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::diagram::Diagram;
use crate::pdf::{text_width, Canvas, Font, Rgb};
use crate::{wrap, Layout, CAPTION, LEAD};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PokerSeat {
    pub name: String,
    pub colour: Option<(u8, u8, u8)>,
    pub stack: String,
    pub change: i64,
    pub cards: Vec<String>,
    pub dealt: bool,
    pub folded: bool,
    pub winner: bool,
    pub button: bool,
    pub you: bool,
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EquityBar {
    pub label: String,
    pub actual: Option<f64>,
    pub random: Option<f64>,
    pub ranges: Option<f64>,
    pub players: usize,
}

impl EquityBar {
    pub fn thinks(&self) -> Option<f64> {
        self.ranges.or(self.random)
    }
    pub fn share(&self) -> Option<f64> {
        (self.players > 0).then(|| 1.0 / self.players as f64)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PokerTable {
    pub seats: Vec<PokerSeat>,
    pub viewer: usize,
    pub board: Vec<String>,
    pub pot: String,
    pub actions: Vec<String>,
    pub equity_title: String,
    pub equity: Vec<EquityBar>,
    pub title: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ChartKind {
    #[default]
    Lines,
    Bars,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Series {
    pub name: String,
    pub colour: (u8, u8, u8),
    pub values: Vec<f64>,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chart {
    pub kind: ChartKind,
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub x_start: i64,
    pub series: Vec<Series>,
}

impl Diagram {
    pub fn wide_ratio(&self) -> Option<f64> {
        match self {
            Diagram::Poker(_) => Some(0.62),
            Diagram::Chart(c) => Some(match c.kind {
                ChartKind::Lines => 0.52,
                ChartKind::Bars => ((34.0 + 17.0 * c.series.len().max(1) as f64) / 495.0).min(0.9),
            }),
            Diagram::Flow(f) => Some(f.ratio()),
            Diagram::Deal(d) => Some(d.ratio()),
            _ => None,
        }
    }

    pub fn draw_wide(&self, c: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
        match self {
            Diagram::Poker(t) => draw_table(c, t, x, y, w, h),
            Diagram::Chart(ch) => draw_chart(c, ch, x, y, w, h),
            Diagram::Flow(f) => f.draw(c, x, y, w, h),
            Diagram::Deal(d) => d.draw(c, x, y, w, h),
            d => d.draw(c, x, y, w.min(h)),
        }
    }
}

impl Layout {
    pub(crate) fn wide_figure(&mut self, d: &Diagram, caption: &str, ratio: f64) {
        let w = self.width;
        let h = (w * ratio).min(self.top - self.bottom - 20.0);
        let lead = CAPTION * LEAD;
        let lines = if caption.trim().is_empty() { vec![] } else { wrap(caption, Font::Regular, CAPTION, w) };
        self.room(h + 8.0 + lines.len().min(3) as f64 * lead + 4.0);
        let top = self.y - 4.0;
        let (x, y0) = (self.left, top - h);
        d.draw_wide(self.page(), x, y0, w, h);
        self.y = y0 - 6.0;
        for line in lines {
            self.room(lead);
            self.y -= lead;
            let (lx, ly) = (self.left, self.y + 2.0);
            let p = self.page();
            p.fill_colour(Rgb::BLACK);
            p.text(lx, ly, Font::Regular, CAPTION, &line);
        }
        self.y -= 10.0;
    }
}

pub(crate) fn rgb(c: (u8, u8, u8)) -> Rgb {
    Rgb(c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0)
}

fn light(c: (u8, u8, u8)) -> bool {
    0.299 * c.0 as f64 + 0.587 * c.1 as f64 + 0.114 * c.2 as f64 > 200.0
}

const FELT: Rgb = Rgb(0.11, 0.42, 0.24);
const FELT_EDGE: Rgb = Rgb(0.36, 0.22, 0.12);
const GOLD: Rgb = Rgb(0.85, 0.65, 0.05);
const GREEN: Rgb = Rgb(0.05, 0.50, 0.15);
const RED: Rgb = Rgb(0.80, 0.10, 0.10);
const BLUE: Rgb = Rgb(0.12, 0.35, 0.80);

pub fn poker_card(s: &str) -> Option<(String, usize)> {
    let s = s.trim();
    let suit_ch = s.chars().last()?;
    let rank: String = s.chars().take(s.chars().count() - 1).collect();
    let k = match suit_ch.to_ascii_lowercase() {
        's' | '\u{2660}' => 0,
        'h' | '\u{2665}' => 1,
        'd' | '\u{2666}' => 2,
        'c' | '\u{2663}' => 3,
        _ => return None,
    };
    let r = match rank.to_ascii_uppercase().as_str() {
        "T" | "10" => "10".to_string(),
        x if x.len() == 1 && "AKQJ98765432".contains(x) => x.to_string(),
        _ => return None,
    };
    Some((r, k))
}

pub fn ellipse(c: &mut Canvas, cx: f64, cy: f64, rx: f64, ry: f64) {
    const K: f64 = 0.552_284_75;
    let (kx, ky) = (rx * K, ry * K);
    c.move_to(cx + rx, cy);
    c.curve_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
    c.curve_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
    c.curve_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
    c.curve_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
    c.close();
}

pub fn card(c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, face: Option<&str>) {
    c.save();
    c.line_width(0.5);
    c.stroke_colour(Rgb(0.35, 0.35, 0.35));
    match face.and_then(poker_card) {
        Some((rank, k)) => {
            c.fill_colour(Rgb::WHITE);
            c.rect(x, y, w, h);
            c.fill_stroke();
            let fs = h * 0.46;
            let ink = c.suit_ink(k).unwrap_or(Rgb::BLACK);
            c.fill_colour(ink);
            c.text_centred(x + w / 2.0, y + h - fs * 0.95, Font::Bold, if rank == "10" { fs * 0.82 } else { fs }, &rank);
            let ss = h * 0.5;
            c.fill_colour(Rgb::BLACK);
            c.suit(k, x + (w - 0.6 * ss) / 2.0, y + h * 0.08, ss);
        }
        None => {
            c.fill_colour(Rgb(0.20, 0.30, 0.60));
            c.rect(x, y, w, h);
            c.fill_stroke();
            c.stroke_colour(Rgb(0.65, 0.72, 0.90));
            c.line_width(0.4);
            c.rect(x + w * 0.15, y + h * 0.12, w * 0.7, h * 0.76);
            c.stroke();
        }
    }
    c.restore();
}

fn fit(s: &str, font: Font, size: f64, width: f64) -> String {
    if text_width(font, size, s) <= width {
        return s.to_string();
    }
    let mut t: String = s.to_string();
    while !t.is_empty() && text_width(font, size, &format!("{t}...")) > width {
        t.pop();
    }
    format!("{}...", t.trim_end())
}

fn draw_table(c: &mut Canvas, t: &PokerTable, x: f64, y: f64, w: f64, h: f64) {
    c.save();
    c.fill_colour(Rgb(0.97, 0.97, 0.95));
    c.stroke_colour(Rgb(0.6, 0.6, 0.6));
    c.line_width(0.6);
    c.rect(x, y, w, h);
    c.fill_stroke();
    let lw = w * 0.63;
    let (cx, cy) = (x + lw / 2.0, y + h * 0.47);
    let (rx, ry) = (lw * 0.34, h * 0.27);
    c.fill_colour(FELT_EDGE);
    ellipse(c, cx, cy, rx + 5.0, ry + 5.0);
    c.fill();
    c.fill_colour(FELT);
    ellipse(c, cx, cy, rx, ry);
    c.fill();
    if !t.title.is_empty() {
        c.fill_colour(Rgb::GREY);
        c.text(x + 5.0, y + h - 10.0, Font::Regular, 7.0, &fit(&t.title, Font::Regular, 7.0, lw - 10.0));
    }
    let (bw, bh) = (lw * 0.065, lw * 0.065 * 1.38);
    let gap = bw * 0.18;
    let bx0 = cx - (5.0 * bw + 4.0 * gap) / 2.0;
    let by = cy - bh * 0.25;
    for i in 0..5 {
        let bx = bx0 + i as f64 * (bw + gap);
        match t.board.get(i) {
            Some(s) => card(c, bx, by, bw, bh, Some(s)),
            None => {
                c.stroke_colour(Rgb(0.30, 0.58, 0.38));
                c.line_width(0.6);
                c.rect(bx, by, bw, bh);
                c.stroke();
            }
        }
    }
    if !t.pot.is_empty() {
        c.fill_colour(Rgb::WHITE);
        c.text_centred(cx, by - 11.0, Font::Bold, 8.5, &t.pot);
    }
    let n = t.seats.len().max(1);
    let (sw, sh) = (lw * 0.29, h * 0.175);
    for (i, s) in t.seats.iter().enumerate() {
        let k = (i + n - t.viewer.min(n - 1)) % n;
        let a = -std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k as f64 / n as f64;
        let px = cx + (rx + sw * 0.32) * a.cos();
        let py = cy + (ry + sh * 0.62) * a.sin();
        let sx = (px - sw / 2.0).clamp(x + 3.0, x + lw - sw - 3.0);
        let sy = (py - sh / 2.0).clamp(y + 3.0, y + h - sh - 13.0);
        seat_box(c, s, sx, sy, sw, sh);
    }
    let px = x + lw + 6.0;
    let pw = w - lw - 11.0;
    let eq_h = if t.equity.is_empty() { 0.0 } else { 30.0 + t.equity.len() as f64 * 16.0 };
    let mut ty = y + h - 12.0;
    c.fill_colour(Rgb(0.1, 0.2, 0.45));
    c.text(px, ty, Font::Bold, 8.0, "What was done");
    ty -= 3.0;
    let fs = 6.6;
    let floor = y + eq_h + 6.0;
    let mut lines: Vec<String> = vec![];
    for a in &t.actions {
        lines.extend(wrap(a, Font::Regular, fs, pw - 4.0).into_iter().enumerate().map(|(j, l)| if j > 0 { format!("   {l}") } else { l }));
    }
    let room = ((ty - floor) / (fs * 1.22)).floor().max(0.0) as usize;
    let cut = lines.len() > room;
    for (j, l) in lines.iter().take(if cut { room.saturating_sub(1) } else { room }).enumerate() {
        let ly = ty - (j as f64 + 1.0) * fs * 1.22;
        let street = ["Preflop:", "Flop:", "Turn:", "River:", "Showdown:", "Result:"].iter().any(|p| l.starts_with(p));
        c.fill_colour(if street { Rgb(0.1, 0.2, 0.45) } else { Rgb::BLACK });
        c.text(px, ly, Font::Regular, fs, l);
    }
    if cut && room > 0 {
        c.fill_colour(Rgb::GREY);
        c.text(px, ty - room as f64 * fs * 1.22, Font::Italic, fs, &format!("... {} more lines", lines.len() + 1 - room));
    }
    if !t.equity.is_empty() {
        equity_bars(c, t, px, y + 4.0, pw, eq_h);
    }
    c.restore();
}

fn seat_box(c: &mut Canvas, s: &PokerSeat, x: f64, y: f64, w: f64, h: f64) {
    let dim = s.folded || !s.dealt;
    c.save();
    c.fill_colour(if s.winner {
        Rgb(1.0, 0.96, 0.75)
    } else if dim {
        Rgb(0.88, 0.88, 0.88)
    } else {
        Rgb::WHITE
    });
    c.stroke_colour(if s.winner { GOLD } else { Rgb(0.45, 0.45, 0.45) });
    c.line_width(if s.winner { 1.8 } else { 0.6 });
    c.rect(x, y, w, h);
    c.fill_stroke();
    c.fill_colour(s.colour.map(rgb).unwrap_or(Rgb(0.7, 0.7, 0.7)));
    c.rect(x, y, 3.5, h);
    c.fill();
    let text = if dim { Rgb(0.4, 0.4, 0.4) } else { Rgb::BLACK };
    let name = if s.you { format!("{} (you)", s.name) } else { s.name.clone() };
    c.fill_colour(text);
    c.text(x + 6.0, y + h - 8.5, Font::Bold, 7.2, &fit(&name, Font::Bold, 7.2, w - 10.0));
    let fs = 6.6;
    c.text(x + 6.0, y + h - 16.5, Font::Regular, fs, &s.stack);
    if s.change != 0 {
        let sx = x + 6.0 + text_width(Font::Regular, fs, &s.stack) + 3.0;
        c.fill_colour(if s.change > 0 { GREEN } else { RED });
        c.text(sx, y + h - 16.5, Font::Bold, fs, &format!("{}${}", if s.change > 0 { "+" } else { "-" }, s.change.abs()));
    }
    let ch = (h - 21.0).clamp(8.0, 22.0);
    let cw = ch / 1.38;
    let cy = y + 2.5;
    if s.dealt {
        if s.cards.is_empty() {
            card(c, x + 6.0, cy, cw, ch, None);
            card(c, x + 7.5 + cw, cy, cw, ch, None);
        } else {
            for (k, cd) in s.cards.iter().take(2).enumerate() {
                card(c, x + 6.0 + k as f64 * (cw + 1.5), cy, cw, ch, Some(cd));
            }
        }
    }
    if !s.note.is_empty() {
        let nx = x + 6.0 + if s.dealt { 2.0 * cw + 5.0 } else { 0.0 };
        c.fill_colour(if s.winner { Rgb(0.55, 0.40, 0.0) } else { text });
        c.text(nx, cy + ch * 0.35, if s.winner { Font::Bold } else { Font::Italic }, 6.2, &fit(&s.note, Font::Regular, 6.2, x + w - nx - 2.0));
    }
    if s.button {
        let (bx, by) = (x + w - 6.0, y + h - 6.5);
        c.fill_colour(Rgb::WHITE);
        c.stroke_colour(Rgb::BLACK);
        c.line_width(0.5);
        c.circle(bx, by, 4.2);
        c.fill_stroke();
        c.fill_colour(Rgb::BLACK);
        c.text_centred(bx, by - 2.2, Font::Bold, 6.0, "D");
    }
    c.restore();
}

fn equity_bars(c: &mut Canvas, t: &PokerTable, x: f64, y: f64, w: f64, h: f64) {
    let mut ty = y + h - 8.0;
    c.fill_colour(Rgb(0.1, 0.2, 0.45));
    c.text(x, ty, Font::Bold, 7.5, &fit(if t.equity_title.is_empty() { "Equity" } else { &t.equity_title }, Font::Bold, 7.5, w));
    ty -= 8.5;
    let mut lx = x;
    let mid = ty + 1.8;
    let items: [(&str, u8); 5] = [("really", 0), ("thinks", 1), ("random hand", 2), ("over", 3), ("under", 4)];
    for (l, k) in items {
        match k {
            0 => {
                c.fill_colour(Rgb::BLACK);
                c.circle(lx + 2.0, mid, 1.8);
                c.fill();
            }
            1 => {
                c.stroke_colour(Rgb::BLACK);
                c.line_width(0.7);
                c.circle(lx + 2.0, mid, 2.0);
                c.stroke();
            }
            2 => {
                c.stroke_colour(Rgb::GREY);
                c.line_width(0.8);
                c.line(lx + 2.0, mid - 2.6, lx + 2.0, mid + 2.6);
            }
            _ => {
                c.fill_colour(if k == 3 { RED } else { BLUE });
                c.rect(lx, mid - 1.2, 5.0, 2.4);
                c.fill();
                arrow(c, lx + 7.0, mid, k == 3);
            }
        }
        let off = if k >= 3 { 11.0 } else { 6.0 };
        c.fill_colour(Rgb::GREY);
        c.text(lx + off, ty, Font::Regular, 5.6, l);
        lx += off + 4.0 + text_width(Font::Regular, 5.6, l);
    }
    let label_w = 22.0;
    let words_w = 46.0;
    let bar_w = (w - label_w - words_w - 4.0).max(20.0);
    for (i, b) in t.equity.iter().enumerate() {
        let top = ty - 6.0 - i as f64 * 16.0;
        let cy = top - 6.0;
        c.fill_colour(Rgb::BLACK);
        c.text(x, cy - 2.2, Font::Bold, 6.4, &fit(&b.label, Font::Bold, 6.4, label_w - 2.0));
        let x0 = x + label_w;
        let at = |v: f64| x0 + bar_w * v.clamp(0.0, 1.0);
        c.stroke_colour(Rgb(0.75, 0.75, 0.75));
        c.line_width(0.8);
        c.line(x0, cy, x0 + bar_w, cy);
        c.line_width(0.4);
        for q in [0.0, 0.25, 0.5, 0.75, 1.0] {
            c.line(at(q), cy - 1.2, at(q), cy + 1.2);
        }
        let thinks = b.thinks();
        let lean = match (b.actual, thinks) {
            (Some(a), Some(th)) => {
                let d = th - a;
                if d > 0.03 { 1 } else if d < -0.03 { 2 } else { 0 }
            }
            _ => 0,
        };
        if let (Some(a), Some(th)) = (b.actual, thinks) {
            if lean != 0 {
                c.fill_colour(if lean == 1 { RED } else { BLUE });
                c.rect(at(a.min(th)), cy - 1.6, (at(a.max(th)) - at(a.min(th))).max(0.5), 3.2);
                c.fill();
            }
        }
        if let Some(sh) = b.share() {
            c.stroke_colour(Rgb::GREY);
            c.line_width(0.9);
            c.line(at(sh), cy - 3.6, at(sh), cy + 3.6);
        }
        if let Some(th) = thinks {
            c.fill_colour(Rgb::WHITE);
            c.stroke_colour(Rgb::BLACK);
            c.line_width(0.8);
            c.circle(at(th), cy, 3.0);
            c.fill_stroke();
        }
        if let Some(a) = b.actual {
            c.fill_colour(Rgb::BLACK);
            c.circle(at(a), cy, 2.1);
            c.fill();
        }
        let wx = x0 + bar_w + 3.0;
        let txt = match (b.actual, thinks) {
            (Some(a), Some(th)) => {
                let p = ((th - a) * 100.0).round().abs();
                match lean {
                    1 => format!("over by {p:.0}"),
                    2 => format!("under by {p:.0}"),
                    _ => "about right".to_string(),
                }
            }
            (Some(_), None) => "-".to_string(),
            _ => "-".to_string(),
        };
        if lean != 0 {
            arrow(c, wx + 1.5, cy + 1.0, lean == 1);
        }
        c.fill_colour(match lean {
            1 => RED,
            2 => BLUE,
            _ => Rgb::GREY,
        });
        c.text(wx + 5.0, cy, Font::Bold, 6.2, &fit(&txt, Font::Bold, 6.2, words_w - 6.0));
        let pc = |v: Option<f64>| v.map(|v| format!("{:.0}%", v * 100.0)).unwrap_or_else(|| "-".into());
        c.fill_colour(Rgb::GREY);
        c.text(wx + 1.0, cy - 6.4, Font::Regular, 5.2, &fit(&format!("{} / {} / {}", pc(b.actual), pc(thinks), pc(b.share())), Font::Regular, 5.2, words_w - 2.0));
    }
}

fn arrow(c: &mut Canvas, x: f64, y: f64, up: bool) {
    let (a, b) = if up { (y + 1.8, y - 1.6) } else { (y - 1.8, y + 1.6) };
    c.move_to(x - 1.8, b);
    c.line_to(x + 1.8, b);
    c.line_to(x, a);
    c.close();
    c.fill();
}

fn nice_step(range: f64, n: f64) -> f64 {
    let raw = (range / n).max(1e-9);
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    mag * if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    }
}

fn num_text(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 { format!("{}", v.round() as i64) } else { format!("{v:.1}") }
}

fn draw_chart(c: &mut Canvas, ch: &Chart, x: f64, y: f64, w: f64, h: f64) {
    c.save();
    c.fill_colour(Rgb::WHITE);
    c.stroke_colour(Rgb(0.6, 0.6, 0.6));
    c.line_width(0.6);
    c.rect(x, y, w, h);
    c.fill_stroke();
    c.fill_colour(Rgb(0.1, 0.2, 0.45));
    c.text(x + 6.0, y + h - 12.0, Font::Bold, 8.5, &ch.title);
    match ch.kind {
        ChartKind::Lines => lines_chart(c, ch, x, y, w, h),
        ChartKind::Bars => bars_chart(c, ch, x, y, w, h),
    }
    c.restore();
}

fn lines_chart(c: &mut Canvas, ch: &Chart, x: f64, y: f64, w: f64, h: f64) {
    let legend_w = 92.0;
    let (ax, ay) = (x + 40.0, y + 26.0);
    let (aw, ah) = (w - 40.0 - legend_w - 10.0, h - 26.0 - 32.0);
    let n = ch.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let all = ch.series.iter().flat_map(|s| s.values.iter().copied());
    let (mut lo, mut hi) = all.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    if lo > hi {
        (lo, hi) = (0.0, 1.0);
    }
    lo = lo.min(0.0);
    if hi - lo < 1e-9 {
        hi = lo + 1.0;
    }
    let step = nice_step(hi - lo, 5.0);
    let (lo, hi) = ((lo / step).floor() * step, (hi / step).ceil() * step);
    let sx = |i: usize| ax + if n > 1 { aw * i as f64 / (n - 1) as f64 } else { aw / 2.0 };
    let sy = |v: f64| ay + ah * (v - lo) / (hi - lo);
    c.line_width(0.4);
    let mut v = lo;
    while v <= hi + step * 0.01 {
        c.stroke_colour(Rgb(0.88, 0.88, 0.88));
        c.line(ax, sy(v), ax + aw, sy(v));
        c.fill_colour(Rgb::GREY);
        c.text_right(ax - 3.0, sy(v) - 2.5, Font::Regular, 6.5, &num_text(v));
        v += step;
    }
    if n > 0 {
        let xs = nice_step(n as f64, 8.0).max(1.0) as usize;
        let mut i = 0;
        while i < n {
            c.fill_colour(Rgb::GREY);
            c.text_centred(sx(i), ay - 9.0, Font::Regular, 6.5, &(ch.x_start + i as i64).to_string());
            i += xs;
        }
    }
    c.stroke_colour(Rgb(0.3, 0.3, 0.3));
    c.line_width(0.7);
    c.line(ax, ay, ax, ay + ah);
    c.line(ax, ay, ax + aw, ay);
    c.fill_colour(Rgb::GREY);
    c.text_centred(ax + aw / 2.0, y + 5.0, Font::Regular, 7.0, &ch.x_label);
    c.text(ax - 34.0, ay + ah + 9.0, Font::Italic, 6.5, &ch.y_label);
    for s in &ch.series {
        if s.values.is_empty() {
            continue;
        }
        let edge = light(s.colour);
        for (col, width) in [(Rgb(0.45, 0.45, 0.45), 2.6), (rgb(s.colour), 1.4)] {
            if width > 2.0 && !edge {
                continue;
            }
            c.stroke_colour(col);
            c.line_width(width);
            c.move_to(sx(0), sy(s.values[0]));
            for (i, v) in s.values.iter().enumerate().skip(1) {
                c.line_to(sx(i), sy(*v));
            }
            c.stroke();
        }
        if s.values.len() == 1 {
            c.fill_colour(rgb(s.colour));
            c.circle(sx(0), sy(s.values[0]), 1.8);
            c.fill();
        }
    }
    let lx = ax + aw + 12.0;
    for (i, s) in ch.series.iter().enumerate() {
        let ly = y + h - 28.0 - i as f64 * 11.0;
        if light(s.colour) {
            c.stroke_colour(Rgb(0.45, 0.45, 0.45));
            c.line_width(3.2);
            c.line(lx, ly + 2.5, lx + 12.0, ly + 2.5);
        }
        c.stroke_colour(rgb(s.colour));
        c.line_width(2.0);
        c.line(lx, ly + 2.5, lx + 12.0, ly + 2.5);
        c.fill_colour(Rgb::BLACK);
        c.text(lx + 15.0, ly, Font::Regular, 6.8, &fit(&s.name, Font::Regular, 6.8, legend_w - 18.0));
    }
}

fn bars_chart(c: &mut Canvas, ch: &Chart, x: f64, y: f64, w: f64, h: f64) {
    let name_w = 96.0;
    let value_w = 96.0;
    let (ax, aw) = (x + name_w + 8.0, w - name_w - value_w - 16.0);
    let vals: Vec<f64> = ch.series.iter().map(|s| s.values.first().copied().unwrap_or(0.0)).collect();
    let lo = vals.iter().copied().fold(0.0, f64::min);
    let hi = vals.iter().copied().fold(0.0, f64::max);
    let span = (hi - lo).max(1e-9);
    let sx = |v: f64| ax + aw * (v - lo) / span;
    let row = 17.0;
    let top = y + h - 22.0;
    for (i, (s, v)) in ch.series.iter().zip(&vals).enumerate() {
        let ry = top - (i as f64 + 1.0) * row + 3.0;
        c.fill_colour(Rgb::BLACK);
        c.text_right(x + name_w, ry + 3.0, Font::Regular, 7.5, &fit(&s.name, Font::Regular, 7.5, name_w - 6.0));
        let (a, b) = (sx(0.0).min(sx(*v)), sx(0.0).max(sx(*v)));
        c.fill_colour(rgb(s.colour));
        c.stroke_colour(Rgb(0.3, 0.3, 0.3));
        c.line_width(0.4);
        c.rect(a, ry, (b - a).max(0.8), row - 6.0);
        c.fill_stroke();
        c.fill_colour(if *v > 0.0 { GREEN } else if *v < 0.0 { RED } else { Rgb::GREY });
        let label = if s.label.is_empty() { num_text(*v) } else { s.label.clone() };
        c.text(ax + aw + 6.0, ry + 3.0, Font::Bold, 7.2, &label);
    }
    c.stroke_colour(Rgb(0.2, 0.2, 0.2));
    c.line_width(0.8);
    c.line(sx(0.0), y + 6.0, sx(0.0), top);
    c.fill_colour(Rgb::GREY);
    if !ch.x_label.is_empty() {
        c.text_centred(ax + aw / 2.0, y + 4.0, Font::Italic, 6.5, &ch.x_label);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_parse() {
        assert_eq!(poker_card("Ah"), Some(("A".into(), 1)));
        assert_eq!(poker_card("Td"), Some(("10".into(), 2)));
        assert_eq!(poker_card("10c"), Some(("10".into(), 3)));
        assert_eq!(poker_card("Xs"), None);
        assert_eq!(nice_step(97.0, 5.0), 20.0);
    }
}
