// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pdf::{text_width, Canvas, Font, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stone {
    Black,
    White,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkStyle {
    Better,
    Line(Stone),
    Text,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GoMark {
    pub x: usize,
    pub y: usize,
    pub label: String,
    pub style: MarkStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Diagram {
    Go {
        size: usize,
        stones: Vec<(usize, usize, Stone)>,
        last: Option<(usize, usize)>,
        marks: Vec<GoMark>,
    },
    Chess {
        fen: String,
        last_move: Option<(String, String)>,
        arrow: Option<(String, String)>,
        flipped: bool,
    },
    Bridge {
        hands: [String; 4],
        names: [String; 4],
        table: [String; 4],
        played: Option<usize>,
        better: Vec<String>,
        left: Vec<String>,
        right: Vec<String>,
    },
    Poker(crate::diagram_poker::PokerTable),
    Chart(crate::diagram_poker::Chart),
    Flow(crate::flow::Flow),
    Deal(crate::diagram_bridge::BridgeDeal),
}

const WOOD: Rgb = Rgb(0.93, 0.80, 0.55);
const BLUE: Rgb = Rgb(0.10, 0.35, 0.85);
const RED: Rgb = Rgb(0.85, 0.10, 0.10);
const LIGHT: Rgb = Rgb(0.94, 0.89, 0.78);
const DARK: Rgb = Rgb(0.66, 0.52, 0.38);
const LIGHT_HI: Rgb = Rgb(0.98, 0.90, 0.45);
const DARK_HI: Rgb = Rgb(0.85, 0.72, 0.25);

pub const GO_COLUMNS: &str = "ABCDEFGHJKLMNOPQRSTUVWXYZ";

pub fn star_points(size: usize) -> Vec<(usize, usize)> {
    let edge = match size {
        0..=6 => return if size % 2 == 1 && size >= 5 { vec![(size / 2, size / 2)] } else { vec![] },
        7..=12 => 2,
        _ => 3,
    };
    let far = size - 1 - edge;
    let mut v = vec![(edge, edge), (edge, far), (far, edge), (far, far)];
    if size % 2 == 1 {
        let mid = size / 2;
        v.push((mid, mid));
        if size >= 15 {
            v.extend([(edge, mid), (far, mid), (mid, edge), (mid, far)]);
        }
    }
    v
}

impl Diagram {
    pub fn draw(&self, c: &mut Canvas, x: f64, y: f64, side: f64) {
        match self {
            Diagram::Go { size, stones, last, marks } => draw_go(c, x, y, side, *size, stones, *last, marks),
            Diagram::Chess { fen, last_move, arrow, flipped } => draw_chess(c, x, y, side, fen, last_move.as_ref(), arrow.as_ref(), *flipped),
            Diagram::Bridge { hands, names, table, played, better, left, right } => draw_bridge(c, x, y, side, hands, names, table, *played, better, left, right),
            Diagram::Poker(_) | Diagram::Chart(_) | Diagram::Flow(_) | Diagram::Deal(_) => self.draw_wide(c, x, y, side, side),
        }
    }
}

const SUITS: [char; 4] = ['\u{2660}', '\u{2665}', '\u{2666}', '\u{2663}'];
const FELT: Rgb = Rgb(0.13, 0.45, 0.25);

fn rank_word(r: char) -> String {
    if r == 'T' || r == 't' { "10".into() } else { r.to_ascii_uppercase().to_string() }
}

pub fn bridge_suits(hand: &str) -> [String; 4] {
    let mut out: [String; 4] = Default::default();
    for (k, part) in hand.split('.').take(4).enumerate() {
        out[k] = part.trim().to_ascii_uppercase();
    }
    out
}

pub fn bridge_card(s: &str) -> Option<(usize, char)> {
    let mut ch = s.trim().chars();
    let k = match ch.next()?.to_ascii_uppercase() {
        'S' | '\u{2660}' => 0,
        'H' | '\u{2665}' => 1,
        'D' | '\u{2666}' => 2,
        'C' | '\u{2663}' => 3,
        _ => return None,
    };
    let rest: String = ch.collect();
    let r = match rest.to_ascii_uppercase().as_str() {
        "10" | "T" => 'T',
        x if x.len() == 1 && "AKQJ98765432".contains(x) => x.chars().next()?,
        _ => return None,
    };
    Some((k, r))
}

#[allow(clippy::too_many_arguments)]
fn draw_bridge(c: &mut Canvas, x: f64, y: f64, side: f64, hands: &[String; 4], names: &[String; 4], table: &[String; 4], played: Option<usize>, better: &[String], left: &[String], right: &[String]) {
    let fs = (side / 21.0).clamp(5.0, 11.0);
    let lead = fs * 1.18;
    let col = side / 3.0;
    let better: Vec<(usize, char)> = better.iter().filter_map(|b| bridge_card(b)).collect();
    c.save();
    c.fill_colour(Rgb(0.97, 0.97, 0.95));
    c.stroke_colour(Rgb(0.6, 0.6, 0.6));
    c.line_width(0.6);
    c.rect(x, y, side, side);
    c.fill_stroke();
    let hand = |c: &mut Canvas, seat: usize, hx: f64, top: f64, width: f64| {
        c.fill_colour(Rgb::GREY);
        c.text(hx, top - fs * 0.9, Font::Bold, fs * 0.85, &names[seat]);
        let suits = bridge_suits(&hands[seat]);
        for (k, ranks) in suits.iter().enumerate() {
            let base = top - lead * (k as f64 + 2.0) + fs * 0.15;
            let words: Vec<(char, String)> = ranks.chars().map(|r| (r, rank_word(r))).collect();
            let line: String = words.iter().map(|w| w.1.clone()).collect::<Vec<_>>().join(" ");
            let room = width - fs * 1.1;
            let full = text_width(Font::Regular, fs, &line);
            let s = if full > room && full > 0.0 { (fs * room / full).max(fs * 0.55) } else { fs };
            c.fill_colour(Rgb::BLACK);
            c.text(hx, base, Font::Regular, fs, &SUITS[k].to_string());
            let mut cx = hx + fs * 0.95;
            if words.is_empty() {
                c.text(cx, base, Font::Regular, s, "\u{2014}");
            }
            for (r, w) in &words {
                let ww = text_width(Font::Regular, s, w);
                let boxed = better.contains(&(k, *r));
                if boxed {
                    cx += 1.5;
                    c.save();
                    c.stroke_colour(Rgb(0.10, 0.35, 0.85));
                    c.fill_colour(Rgb(0.85, 0.90, 1.0));
                    c.line_width(0.9);
                    c.rect(cx - 1.2, base - s * 0.25, ww + 2.4, s * 1.1);
                    c.fill_stroke();
                    c.restore();
                    c.fill_colour(Rgb(0.10, 0.35, 0.85));
                    c.text(cx, base, Font::Bold, s, w);
                    c.fill_colour(Rgb::BLACK);
                } else {
                    c.text(cx, base, Font::Regular, s, w);
                }
                cx += ww + text_width(Font::Regular, s, " ") + if boxed { 1.5 } else { 0.0 };
            }
        }
    };
    let block = lead * 5.0;
    let pad = side * 0.03;
    hand(c, 0, x + col + pad, y + side - pad, col * 1.4);
    hand(c, 2, x + col + pad, y + pad + block, col * 1.4);
    let mid_top = y + side / 2.0 + block / 2.0;
    hand(c, 3, x + pad, mid_top, col - pad);
    hand(c, 1, x + 2.0 * col + pad * 0.5, mid_top, col - pad);
    let tw = col * 0.86;
    let th = (side - 2.0 * block - 4.0 * pad).clamp(tw * 0.6, tw);
    let (tx, ty) = (x + (side - tw) / 2.0 + pad * 0.3, y + (side - th) / 2.0);
    c.fill_colour(FELT);
    c.rect(tx, ty, tw, th);
    c.fill();
    let (cw, ch) = (tw * 0.3, th * 0.3);
    let spots = [
        (tx + (tw - cw) / 2.0, ty + th - ch - th * 0.05),
        (tx + tw - cw - tw * 0.05, ty + (th - ch) / 2.0),
        (tx + (tw - cw) / 2.0, ty + th * 0.05),
        (tx + tw * 0.05, ty + (th - ch) / 2.0),
    ];
    for (seat, (sx, sy)) in spots.iter().enumerate() {
        let Some((k, r)) = bridge_card(&table[seat]) else { continue };
        c.fill_colour(Rgb::WHITE);
        c.stroke_colour(Rgb(0.3, 0.3, 0.3));
        c.line_width(0.5);
        c.rect(*sx, *sy, cw, ch);
        c.fill_stroke();
        let cs = (ch * 0.5).min(fs * 1.1);
        let label = format!("{}{}", SUITS[k], rank_word(r));
        c.fill_colour(Rgb::BLACK);
        c.text_centred(sx + cw / 2.0, sy + (ch - cs * 0.7) / 2.0, Font::Bold, cs, &label);
        if played == Some(seat) {
            c.stroke_colour(Rgb(0.85, 0.10, 0.10));
            c.line_width(1.6);
            c.rect(sx - 1.5, sy - 1.5, cw + 3.0, ch + 3.0);
            c.stroke();
        }
    }
    let small = fs * 0.8;
    c.fill_colour(Rgb::GREY);
    for (i, l) in left.iter().take(4).enumerate() {
        c.text(x + pad, y + side - pad - small - i as f64 * small * 1.2, Font::Regular, small, l);
    }
    for (i, l) in right.iter().take(4).enumerate() {
        c.text_right(x + side - pad, y + side - pad - small - i as f64 * small * 1.2, Font::Regular, small, l);
    }
    c.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_go(c: &mut Canvas, x: f64, y: f64, side: f64, size: usize, stones: &[(usize, usize, Stone)], last: Option<(usize, usize)>, marks: &[GoMark]) {
    let n = size.clamp(2, 25);
    let label = 12.0_f64.min(side / 16.0);
    let board = side - label;
    let cell = board / n as f64;
    let (bx, by) = (x + label, y + label);
    let px = |i: usize| bx + cell * (i as f64 + 0.5);
    let py = |j: usize| by + cell * (j as f64 + 0.5);
    c.save();
    c.fill_colour(WOOD);
    c.rect(bx, by, board, board);
    c.fill();
    c.stroke_colour(Rgb::BLACK);
    c.line_width((cell / 30.0).clamp(0.3, 0.7));
    for i in 0..n {
        c.line(px(i), py(0), px(i), py(n - 1));
        c.line(px(0), py(i), px(n - 1), py(i));
    }
    c.line_width((cell / 15.0).clamp(0.6, 1.2));
    c.rect(px(0), py(0), px(n - 1) - px(0), py(n - 1) - py(0));
    c.stroke();
    c.fill_colour(Rgb::BLACK);
    for (i, j) in star_points(n) {
        c.circle(px(i), py(j), (cell * 0.1).max(0.9));
        c.fill();
    }
    let fs = (cell * 0.55).clamp(4.0, 8.0);
    c.fill_colour(Rgb::GREY);
    for i in 0..n {
        let col = &GO_COLUMNS[i..i + 1];
        c.text_centred(px(i), y + (label - fs) / 2.0 + 0.5, Font::Regular, fs, col);
        c.text_right(bx - 2.0, py(i) - fs * 0.35, Font::Regular, fs, &(i + 1).to_string());
    }
    let r = cell * 0.47;
    for &(i, j, s) in stones {
        if i >= n || j >= n {
            continue;
        }
        stone(c, px(i), py(j), r, s, cell);
    }
    if let Some((i, j)) = last.filter(|&(i, j)| i < n && j < n) {
        c.stroke_colour(RED);
        c.line_width((cell * 0.1).max(0.8));
        c.circle(px(i), py(j), r * 0.5);
        c.stroke();
    }
    let at = |i: usize, j: usize| stones.iter().find(|s| s.0 == i && s.1 == j).map(|s| s.2);
    for m in marks.iter().filter(|m| m.x < n && m.y < n) {
        let (cx, cy) = (px(m.x), py(m.y));
        let ls = (cell * if m.label.chars().count() > 1 { 0.5 } else { 0.62 }).max(3.5);
        match m.style {
            MarkStyle::Better => {
                c.fill_colour(BLUE);
                c.circle(cx, cy, r * 0.92);
                c.fill();
                c.fill_colour(Rgb::WHITE);
                c.text_centred(cx, cy - ls * 0.36, Font::Bold, ls, &m.label);
            }
            MarkStyle::Line(s) => {
                stone(c, cx, cy, r * 0.86, s, cell);
                c.stroke_colour(BLUE);
                c.line_width((cell * 0.09).max(0.7));
                c.circle(cx, cy, r * 0.86);
                c.stroke();
                c.fill_colour(if s == Stone::Black { Rgb::WHITE } else { Rgb::BLACK });
                c.text_centred(cx, cy - ls * 0.36, Font::Bold, ls, &m.label);
            }
            MarkStyle::Text => {
                if at(m.x, m.y).is_none() {
                    c.fill_colour(WOOD);
                    c.circle(cx, cy, r * 0.7);
                    c.fill();
                }
                c.fill_colour(RED);
                c.text_centred(cx, cy - ls * 0.36, Font::Bold, ls, &m.label);
            }
        }
    }
    c.restore();
}

fn stone(c: &mut Canvas, cx: f64, cy: f64, r: f64, s: Stone, cell: f64) {
    match s {
        Stone::Black => {
            c.fill_colour(Rgb(0.08, 0.08, 0.08));
            c.circle(cx, cy, r);
            c.fill();
        }
        Stone::White => {
            c.fill_colour(Rgb::WHITE);
            c.stroke_colour(Rgb::BLACK);
            c.line_width((cell / 25.0).clamp(0.4, 0.8));
            c.circle(cx, cy, r);
            c.fill_stroke();
        }
    }
}

pub fn square(s: &str) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    if b.len() != 2 || !(b'a'..=b'h').contains(&b[0]) || !(b'1'..=b'8').contains(&b[1]) {
        return None;
    }
    Some(((b[0] - b'a') as usize, (b[1] - b'1') as usize))
}

pub fn fen_pieces(fen: &str) -> Vec<(usize, usize, char)> {
    let mut v = vec![];
    let board = fen.split_whitespace().next().unwrap_or("");
    for (i, row) in board.split('/').take(8).enumerate() {
        let rank = 7 - i;
        let mut file = 0usize;
        for ch in row.chars() {
            if let Some(d) = ch.to_digit(10) {
                file += d as usize;
            } else if ch.is_ascii_alphabetic() {
                if file < 8 {
                    v.push((file, rank, ch));
                }
                file += 1;
            }
        }
    }
    v
}

#[allow(clippy::too_many_arguments)]
fn draw_chess(c: &mut Canvas, x: f64, y: f64, side: f64, fen: &str, last: Option<&(String, String)>, arrow: Option<&(String, String)>, flipped: bool) {
    let label = 12.0_f64.min(side / 16.0);
    let board = side - label;
    let sq = board / 8.0;
    let (bx, by) = (x + label, y + label);
    let place = |f: usize, r: usize| if flipped { (7 - f, 7 - r) } else { (f, r) };
    let centre = |f: usize, r: usize| {
        let (cf, cr) = place(f, r);
        (bx + sq * (cf as f64 + 0.5), by + sq * (cr as f64 + 0.5))
    };
    let hi: Vec<(usize, usize)> = last.into_iter().flat_map(|(a, b)| [square(a), square(b)]).flatten().collect();
    c.save();
    for f in 0..8 {
        for r in 0..8 {
            let light = (f + r) % 2 == 1;
            let tint = hi.contains(&(f, r));
            c.fill_colour(match (light, tint) {
                (true, false) => LIGHT,
                (false, false) => DARK,
                (true, true) => LIGHT_HI,
                (false, true) => DARK_HI,
            });
            let (cf, cr) = place(f, r);
            c.rect(bx + sq * cf as f64, by + sq * cr as f64, sq, sq);
            c.fill();
        }
    }
    c.stroke_colour(Rgb::BLACK);
    c.line_width(0.8);
    c.rect(bx, by, board, board);
    c.stroke();
    let fs = (sq * 0.3).clamp(4.0, 8.0);
    c.fill_colour(Rgb::GREY);
    for i in 0..8 {
        let (f, r) = if flipped { (7 - i, 7 - i) } else { (i, i) };
        let file = ((b'a' + f as u8) as char).to_string();
        c.text_centred(bx + sq * (i as f64 + 0.5), y + (label - fs) / 2.0 + 0.5, Font::Regular, fs, &file);
        c.text_right(bx - 2.0, by + sq * (i as f64 + 0.5) - fs * 0.35, Font::Regular, fs, &(r + 1).to_string());
    }
    for (f, r, p) in fen_pieces(fen) {
        let (cx, cy) = centre(f, r);
        let white = p.is_ascii_uppercase();
        let rad = sq * 0.38;
        if white {
            c.fill_colour(Rgb::WHITE);
            c.stroke_colour(Rgb::BLACK);
            c.line_width((sq / 30.0).clamp(0.5, 1.0));
            c.circle(cx, cy, rad);
            c.fill_stroke();
            c.fill_colour(Rgb::BLACK);
        } else {
            c.fill_colour(Rgb(0.1, 0.1, 0.1));
            c.circle(cx, cy, rad);
            c.fill();
            c.fill_colour(Rgb::WHITE);
        }
        let ls = sq * 0.48;
        c.text_centred(cx, cy - ls * 0.36, Font::Bold, ls, &p.to_ascii_uppercase().to_string());
    }
    if let Some((a, b)) = arrow {
        if let (Some(fa), Some(fb)) = (square(a), square(b)) {
            let ((x0, y0), (x1, y1)) = (centre(fa.0, fa.1), centre(fb.0, fb.1));
            let (dx, dy) = (x1 - x0, y1 - y0);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (ux, uy) = (dx / len, dy / len);
            let head = sq * 0.38;
            let (hx, hy) = (x1 - ux * head, y1 - uy * head);
            c.stroke_colour(BLUE);
            c.fill_colour(BLUE);
            c.line_width(sq * 0.12);
            c.line(x0, y0, hx, hy);
            let w = sq * 0.2;
            c.move_to(x1, y1);
            c.line_to(hx - uy * w, hy + ux * w);
            c.line_to(hx + uy * w, hy - ux * w);
            c.close();
            c.fill();
        }
    }
    c.restore();
}
