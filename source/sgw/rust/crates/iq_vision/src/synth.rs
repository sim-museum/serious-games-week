// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::CardId;
use crate::geom::{Homography, Pt};
use crate::image::{Gray, Lcg, Rgb};
use crate::marker::{modules, MODULES};

fn glyph(c: char) -> [&'static str; 7] {
    match c {
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'K' => ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
        'Q' => [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"],
        'J' => ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."],
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '3' => ["#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###."],
        '4' => ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
        '8' => [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
        '9' => [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."],
        _ => ["#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#####"],
    }
}

pub fn in_suit(suit: u8, x: f64, y: f64) -> bool {
    let circle = |cx: f64, cy: f64, r: f64| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let tri = |ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64| {
        let s = |px: f64, py: f64, qx: f64, qy: f64| (x - qx) * (py - qy) - (px - qx) * (y - qy);
        let (d1, d2, d3) = (s(ax, ay, bx, by), s(bx, by, cx, cy), s(cx, cy, ax, ay));
        !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
    };
    match suit {
        0 => circle(0.0, -0.45, 0.4) || circle(-0.47, 0.12, 0.4) || circle(0.47, 0.12, 0.4) || tri(0.0, 0.0, -0.3, 1.0, 0.3, 1.0),
        1 => x.abs() / 0.72 + y.abs() <= 1.0,
        2 => circle(-0.45, -0.35, 0.5) || circle(0.45, -0.35, 0.5) || tri(-0.93, -0.18, 0.93, -0.18, 0.0, 0.98),
        _ => circle(-0.45, 0.22, 0.48) || circle(0.45, 0.22, 0.48) || tri(-0.9, 0.06, 0.9, 0.06, 0.0, -0.98) || tri(0.0, 0.2, -0.3, 1.0, 0.3, 1.0),
    }
}

pub fn card_face(card: CardId, w: usize, h: usize) -> Rgb {
    let mut img = Rgb::new(w, h, [250, 250, 246]);
    let ink = if card.red() { [205, 25, 35] } else { [15, 15, 20] };
    let put = |img: &mut Rgb, x: usize, y: usize, c: [u8; 3]| {
        if x < w && y < h {
            img.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
        }
    };
    let u = w as f64 / 63.0;
    let rank_text: Vec<char> = match crate::cards::RANK_CHARS[card.rank() as usize] as char {
        'T' => vec!['1', '0'],
        c => vec![c],
    };
    let draw_text = |img: &mut Rgb, x0: f64, y0: f64, cell: f64| {
        for (k, &ch) in rank_text.iter().enumerate() {
            let g = glyph(ch);
            for (r, row) in g.iter().enumerate() {
                for (c, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        let (px0, py0) = (x0 + (k as f64 * 6.0 + c as f64) * cell, y0 + r as f64 * cell);
                        for yy in py0 as usize..(py0 + cell).ceil() as usize {
                            for xx in px0 as usize..(px0 + cell).ceil() as usize {
                                put(img, xx, yy, ink);
                            }
                        }
                    }
                }
            }
        }
    };
    draw_text(&mut img, 3.0 * u, 3.0 * u, 1.1 * u);
    let suit_at = |img: &mut Rgb, cx: f64, cy: f64, r: f64| {
        for yy in (cy - r).max(0.0) as usize..((cy + r).ceil() as usize).min(h) {
            for xx in (cx - r).max(0.0) as usize..((cx + r).ceil() as usize).min(w) {
                if in_suit(card.suit(), (xx as f64 + 0.5 - cx) / r, (yy as f64 + 0.5 - cy) / r) {
                    put(img, xx, yy, ink);
                }
            }
        }
    };
    suit_at(&mut img, 6.0 * u, 15.5 * u, 3.0 * u);
    draw_text(&mut img, w as f64 / 2.0 - rank_text.len() as f64 * 3.0 * 2.6 * u, h as f64 * 0.22, 2.6 * u);
    suit_at(&mut img, w as f64 / 2.0, h as f64 * 0.66, 13.0 * u);
    let mut turned = img.clone();
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = (w - 1 - x, h - 1 - y);
            if (x as f64) > w as f64 - 13.0 * u && (y as f64) > h as f64 - 22.0 * u {
                let s = (sy * w + sx) * 3;
                let d = (y * w + x) * 3;
                let px = [img.data[s], img.data[s + 1], img.data[s + 2]];
                turned.data[d..d + 3].copy_from_slice(&px);
            }
        }
    }
    for x in 0..w {
        put(&mut turned, x, 0, [170, 170, 170]);
        put(&mut turned, x, h - 1, [170, 170, 170]);
    }
    for y in 0..h {
        put(&mut turned, 0, y, [170, 170, 170]);
        put(&mut turned, w - 1, y, [170, 170, 170]);
    }
    turned
}

pub fn in_suit_other(suit: u8, x: f64, y: f64) -> bool {
    let circle = |cx: f64, cy: f64, r: f64| (x - cx).powi(2) + (y - cy).powi(2) <= r * r;
    let tri = |ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64| {
        let s = |px: f64, py: f64, qx: f64, qy: f64| (x - qx) * (py - qy) - (px - qx) * (y - qy);
        let (d1, d2, d3) = (s(ax, ay, bx, by), s(bx, by, cx, cy), s(cx, cy, ax, ay));
        !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
    };
    match suit {
        0 => {
            circle(0.0, -0.52, 0.36) || circle(-0.5, 0.06, 0.36) || circle(0.5, 0.06, 0.36) || circle(0.0, -0.05, 0.2) || tri(0.0, -0.1, -0.42, 1.0, 0.42, 1.0) && y > 0.25
        }
        1 => x.abs() / 0.8 + y.abs() <= 1.0,
        2 => circle(-0.47, -0.42, 0.52) || circle(0.47, -0.42, 0.52) || tri(-0.98, -0.25, 0.98, -0.25, 0.0, 1.0),
        _ => circle(-0.45, 0.25, 0.45) || circle(0.45, 0.25, 0.45) || tri(-0.88, 0.12, 0.88, 0.12, 0.0, -1.0) || tri(0.0, 0.3, -0.36, 1.0, 0.36, 1.0),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardStyle {
    pub pips: bool,
    pub four_corners: bool,
    pub frame: bool,
    pub inks: [[u8; 3]; 4],
    pub other_shapes: bool,
    pub paper: [u8; 3],
}

impl CardStyle {
    pub const CLASSIC: CardStyle = CardStyle {
        pips: false,
        four_corners: false,
        frame: false,
        inks: [[15, 15, 20], [205, 25, 35], [205, 25, 35], [15, 15, 20]],
        other_shapes: false,
        paper: [250, 250, 246],
    };
    pub const FOUR_COLOUR: CardStyle = CardStyle {
        pips: true,
        four_corners: true,
        frame: true,
        inks: [[25, 115, 45], [45, 60, 165], [200, 30, 35], [20, 20, 25]],
        other_shapes: true,
        paper: [250, 248, 236],
    };
    pub const PLAIN: CardStyle = CardStyle { pips: true, four_corners: false, frame: false, ..CardStyle::CLASSIC };
}

pub fn card_face_styled(card: CardId, w: usize, h: usize, style: &CardStyle) -> Rgb {
    if *style == CardStyle::CLASSIC {
        return card_face(card, w, h);
    }
    let mut img = Rgb::new(w, h, style.paper);
    let ink = style.inks[card.suit() as usize];
    let u = w as f64 / 63.0;
    let sign = |x: f64, y: f64| if style.other_shapes { in_suit_other(card.suit(), x, y) } else { in_suit(card.suit(), x, y) };
    let dot = |img: &mut Rgb, xmm: f64, ymm: f64, turn: bool, c: [u8; 3]| {
        let (x, y) = if turn { (63.0 - xmm, 88.0 - ymm) } else { (xmm, ymm) };
        let (px, py) = ((x * u) as i64, (y * u) as i64);
        if px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h {
            img.data[(py as usize * w + px as usize) * 3..(py as usize * w + px as usize) * 3 + 3].copy_from_slice(&c);
        }
    };
    let step = 0.5 / u;
    let fill = |img: &mut Rgb, x0: f64, y0: f64, x1: f64, y1: f64, turn: bool, inside: &dyn Fn(f64, f64) -> bool, c: [u8; 3]| {
        let mut y = y0;
        while y < y1 {
            let mut x = x0;
            while x < x1 {
                if inside(x, y) {
                    dot(img, x, y, turn, c);
                }
                x += step;
            }
            y += step;
        }
    };
    let suit_at = |img: &mut Rgb, cx: f64, cy: f64, r: f64, flip: bool, turn: bool| {
        let f = if flip { -1.0 } else { 1.0 };
        fill(img, cx - r, cy - r, cx + r, cy + r, turn, &|x, y| sign((x - cx) / r, f * (y - cy) / r), ink);
    };
    let rank_text: Vec<char> = match crate::cards::RANK_CHARS[card.rank() as usize] as char {
        'T' => vec!['1', '0'],
        c => vec![c],
    };
    let text = |img: &mut Rgb, x0: f64, y0: f64, cell: f64, turn: bool| {
        for (k, &ch) in rank_text.iter().enumerate() {
            for (r, row) in glyph(ch).iter().enumerate() {
                for (c, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        let (cx, cy) = (x0 + (k as f64 * 6.0 + c as f64) * cell, y0 + r as f64 * cell);
                        fill(img, cx, cy, cx + cell, cy + cell, turn, &|_, _| true, ink);
                    }
                }
            }
        }
    };
    let cell = if rank_text.len() == 2 { 0.95 } else { 1.25 };
    let tw = (rank_text.len() as f64 * 6.0 - 1.0) * cell;
    for turn in [false, true] {
        text(&mut img, 2.5, 2.5, cell, turn);
        suit_at(&mut img, 2.5 + tw.min(7.0) / 2.0, 17.0, 3.3, false, turn);
        if style.four_corners {
            text(&mut img, 63.0 - 2.5 - tw, 2.5, cell, turn);
            suit_at(&mut img, 63.0 - 2.5 - tw.min(7.0) / 2.0, 17.0, 3.3, false, turn);
        }
    }
    if style.frame {
        let line = [205, 190, 160];
        let (x0, y0, x1, y1) = (12.0, 6.0, 51.0, 82.0);
        fill(&mut img, x0, y0, x1, y1, false, &|x, y| x < x0 + 0.4 || x > x1 - 0.4 || y < y0 + 0.4 || y > y1 - 0.4, line);
    }
    if !style.pips {
        return img;
    }
    let (l, m, r) = (20.0, 31.5, 43.0);
    let row = |t: f64| 15.0 + t * 58.0;
    let pips: Vec<(f64, f64)> = match card.rank() {
        0 => vec![(m, 0.0), (m, 1.0)],
        1 => vec![(m, 0.0), (m, 0.5), (m, 1.0)],
        2 => vec![(l, 0.0), (r, 0.0), (l, 1.0), (r, 1.0)],
        3 => vec![(l, 0.0), (r, 0.0), (m, 0.5), (l, 1.0), (r, 1.0)],
        4 => vec![(l, 0.0), (r, 0.0), (l, 0.5), (r, 0.5), (l, 1.0), (r, 1.0)],
        5 => vec![(l, 0.0), (r, 0.0), (m, 0.25), (l, 0.5), (r, 0.5), (l, 1.0), (r, 1.0)],
        6 => vec![(l, 0.0), (r, 0.0), (m, 0.25), (l, 0.5), (r, 0.5), (m, 0.75), (l, 1.0), (r, 1.0)],
        7 => vec![(l, 0.0), (r, 0.0), (l, 1.0 / 3.0), (r, 1.0 / 3.0), (m, 0.5), (l, 2.0 / 3.0), (r, 2.0 / 3.0), (l, 1.0), (r, 1.0)],
        8 => vec![(l, 0.0), (r, 0.0), (m, 1.0 / 6.0), (l, 1.0 / 3.0), (r, 1.0 / 3.0), (l, 2.0 / 3.0), (r, 2.0 / 3.0), (m, 5.0 / 6.0), (l, 1.0), (r, 1.0)],
        12 => vec![],
        _ => vec![],
    };
    for (x, t) in pips {
        suit_at(&mut img, x, row(t), 5.0, t > 0.5, false);
    }
    match card.rank() {
        12 => suit_at(&mut img, 31.5, 44.0, 11.0, false, false),
        9..=11 => {
            let blue = [35, 45, 125];
            let gold = [215, 165, 50];
            let red = [185, 40, 40];
            let k = card.rank() as f64 - 9.0;
            for turn in [false, true] {
                fill(&mut img, 14.0, 8.0, 49.0, 44.0, turn, &|x, y| ((x - 31.5) / 9.0).powi(2) + ((y - 18.0) / 7.0).powi(2) <= 1.0, gold);
                fill(&mut img, 14.0, 8.0, 49.0, 44.0, turn, &|x, y| ((x - 31.5) / (14.0 - k)).powi(2) + ((y - 38.0) / 12.0).powi(2) <= 1.0 && y < 44.0, blue);
                fill(&mut img, 14.0, 8.0, 49.0, 44.0, turn, &|x, y| (x - 31.5).abs() < 2.5 + k && y > 27.0 && y < 44.0, red);
                fill(&mut img, 14.0, 8.0, 49.0, 44.0, turn, &|x, y| (x - 24.0 - 3.0 * k).abs() < 1.2 && y > 10.0 && y < 30.0, blue);
                suit_at(&mut img, 17.5, 12.0, 2.6, false, turn);
            }
            fill(&mut img, 12.0, 43.6, 51.0, 44.4, false, &|_, _| true, blue);
        }
        _ => {}
    }
    img
}

#[derive(Clone, Debug)]
pub enum Item {
    Marker { id: usize, centre: Pt, side_mm: f64, angle: f64 },
    Card { card: CardId, centre: Pt, angle: f64 },
    CardBack { centre: Pt, angle: f64 },
    ChessBoard { origin: Pt, square_mm: f64 },
    GoGrid { origin: Pt, lines: usize, pitch_mm: f64 },
    Stone { centre: Pt, black: bool, diameter_mm: f64 },
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub width_mm: f64,
    pub height_mm: f64,
    pub cloth: [u8; 3],
    pub items: Vec<Item>,
    pub card_style: CardStyle,
}

#[derive(Clone, Debug)]
pub struct View {
    pub width: usize,
    pub height: usize,
    pub corners_px: [Pt; 4],
}

impl View {
    pub fn tilted(width: usize, height: usize, margin: f64, tilt: f64) -> View {
        let (w, h) = (width as f64, height as f64);
        let inset = (w - 2.0 * margin) * tilt / 2.0;
        View {
            width,
            height,
            corners_px: [
                Pt::new(margin + inset, margin),
                Pt::new(w - margin - inset, margin),
                Pt::new(w - margin, h - margin),
                Pt::new(margin, h - margin),
            ],
        }
    }
    pub fn homography(&self, scene: &Scene) -> Homography {
        let t = [Pt::new(0.0, 0.0), Pt::new(scene.width_mm, 0.0), Pt::new(scene.width_mm, scene.height_mm), Pt::new(0.0, scene.height_mm)];
        Homography::from_points(&t, &self.corners_px).expect("view corners")
    }
}

fn local(p: Pt, centre: Pt, angle: f64) -> (f64, f64) {
    let (dx, dy) = (p.x - centre.x, p.y - centre.y);
    let (s, c) = angle.sin_cos();
    (dx * c + dy * s, -dx * s + dy * c)
}

impl Scene {
    pub fn new(width_mm: f64, height_mm: f64) -> Scene {
        Scene { width_mm, height_mm, cloth: [40, 110, 60], items: Vec::new(), card_style: CardStyle::CLASSIC }
    }

    pub fn plane(&self, ppm: f64) -> Rgb {
        let (w, h) = ((self.width_mm * ppm).ceil() as usize, (self.height_mm * ppm).ceil() as usize);
        let mut img = Rgb::new(w, h, self.cloth);
        let face_px = (63.0 * ppm).round().max(20.0) as usize;
        let mut faces: Vec<(CardId, Rgb)> = Vec::new();
        for it in &self.items {
            if let Item::Card { card, .. } = it
                && !faces.iter().any(|(c, _)| c == card)
            {
                faces.push((*card, card_face_styled(*card, face_px, (face_px as f64 * 88.0 / 63.0).round() as usize, &self.card_style)));
            }
        }
        for it in &self.items {
            let (bc, half) = match it {
                Item::Marker { centre, side_mm, .. } => (*centre, side_mm * 9.0 / 7.0 * 0.75),
                Item::Card { centre, .. } | Item::CardBack { centre, .. } => (*centre, 55.0),
                Item::ChessBoard { origin, square_mm } => (Pt::new(origin.x + 4.0 * square_mm, origin.y + 4.0 * square_mm), 4.0 * square_mm + 1.0),
                Item::GoGrid { origin, lines, pitch_mm } => {
                    let s = (*lines as f64 - 1.0) * pitch_mm / 2.0;
                    (Pt::new(origin.x + s, origin.y + s), s + pitch_mm)
                }
                Item::Stone { centre, diameter_mm, .. } => (*centre, diameter_mm / 2.0 + 0.5),
            };
            let (x0, x1) = (((bc.x - half) * ppm).floor().max(0.0) as usize, (((bc.x + half) * ppm).ceil() as usize).min(w));
            let (y0, y1) = (((bc.y - half) * ppm).floor().max(0.0) as usize, (((bc.y + half) * ppm).ceil() as usize).min(h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = Pt::new((x as f64 + 0.5) / ppm, (y as f64 + 0.5) / ppm);
                    let col: Option<[u8; 3]> = match it {
                        Item::Marker { id, centre, side_mm, angle } => {
                            let (lx, ly) = local(p, *centre, *angle);
                            let m = side_mm / MODULES as f64;
                            let (gx, gy) = (lx / m + MODULES as f64 / 2.0, ly / m + MODULES as f64 / 2.0);
                            if gx < -1.0 || gy < -1.0 || gx >= MODULES as f64 + 1.0 || gy >= MODULES as f64 + 1.0 {
                                None
                            } else if gx < 0.0 || gy < 0.0 || gx >= MODULES as f64 || gy >= MODULES as f64 {
                                Some([245, 245, 245])
                            } else if modules(*id)[gy as usize][gx as usize] {
                                Some([20, 20, 20])
                            } else {
                                Some([245, 245, 245])
                            }
                        }
                        Item::Card { card, centre, angle } => {
                            let (lx, ly) = local(p, *centre, *angle);
                            if lx.abs() > 31.5 || ly.abs() > 44.0 {
                                None
                            } else {
                                let f = &faces.iter().find(|(c, _)| c == card).unwrap().1;
                                let fx = (((lx + 31.5) / 63.0) * f.width as f64) as usize;
                                let fy = (((ly + 44.0) / 88.0) * f.height as f64) as usize;
                                let i = (fy.min(f.height - 1) * f.width + fx.min(f.width - 1)) * 3;
                                Some([f.data[i], f.data[i + 1], f.data[i + 2]])
                            }
                        }
                        Item::CardBack { centre, angle } => {
                            let (lx, ly) = local(p, *centre, *angle);
                            if lx.abs() > 31.5 || ly.abs() > 44.0 {
                                None
                            } else if lx.abs() > 28.0 || ly.abs() > 40.5 || ((lx + ly) / 3.0).floor() as i64 % 2 == 0 {
                                Some([235, 235, 235])
                            } else {
                                Some([40, 60, 160])
                            }
                        }
                        Item::ChessBoard { origin, square_mm } => {
                            let (fx, fy) = ((p.x - origin.x) / square_mm, (p.y - origin.y) / square_mm);
                            if !(0.0..8.0).contains(&fx) || !(0.0..8.0).contains(&fy) {
                                None
                            } else if (fx as i64 + fy as i64) % 2 == 0 {
                                Some([225, 205, 170])
                            } else {
                                Some([130, 90, 60])
                            }
                        }
                        Item::GoGrid { origin, lines, pitch_mm } => {
                            let span = (*lines as f64 - 1.0) * pitch_mm;
                            let (fx, fy) = (p.x - origin.x, p.y - origin.y);
                            if fx < -pitch_mm || fy < -pitch_mm || fx > span + pitch_mm || fy > span + pitch_mm {
                                None
                            } else {
                                let near = |v: f64| {
                                    let k = (v / pitch_mm).round();
                                    (0.0..=(*lines as f64 - 1.0)).contains(&k) && (v - k * pitch_mm).abs() < 0.5
                                };
                                let inside = (-0.5..=span + 0.5).contains(&fx) && (-0.5..=span + 0.5).contains(&fy);
                                if inside && (near(fx) || near(fy)) { Some([40, 30, 20]) } else { Some([215, 175, 110]) }
                            }
                        }
                        Item::Stone { centre, black, diameter_mm } => {
                            let d = p.dist(*centre) / (diameter_mm / 2.0);
                            if d > 1.0 {
                                None
                            } else {
                                let shade = 1.0 - 0.25 * d * d;
                                let v = if *black { 25.0 + 30.0 * (1.0 - d) } else { 240.0 * shade + 10.0 };
                                let v = v.clamp(0.0, 255.0) as u8;
                                Some([v, v, v])
                            }
                        }
                    };
                    if let Some(c) = col {
                        img.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c);
                    }
                }
            }
        }
        img
    }

    pub fn render(&self, view: &View, ppm: f64) -> Rgb {
        let plane = self.plane(ppm);
        let to_mm = view.homography(self).inverse().expect("view");
        let mut out = Rgb::new(view.width, view.height, [55, 45, 40]);
        for y in 0..view.height {
            for x in 0..view.width {
                let mut acc = [0.0f64; 3];
                let mut n = 0.0;
                for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let p = to_mm.apply(Pt::new(x as f64 + sx - 0.5, y as f64 + sy - 0.5));
                    let (px, py) = (p.x * ppm, p.y * ppm);
                    if px < 0.0 || py < 0.0 || px >= plane.width as f64 || py >= plane.height as f64 {
                        acc[0] += 55.0;
                        acc[1] += 45.0;
                        acc[2] += 40.0;
                    } else {
                        let i = (py as usize * plane.width + px as usize) * 3;
                        for k in 0..3 {
                            acc[k] += plane.data[i + k] as f64;
                        }
                    }
                    n += 1.0;
                }
                let i = (y * view.width + x) * 3;
                for k in 0..3 {
                    out.data[i + k] = (acc[k] / n).round() as u8;
                }
            }
        }
        out
    }
}

pub mod effects {
    use super::*;

    pub fn noise(img: &mut Rgb, sigma: f64, seed: u64) {
        let mut r = Lcg(seed);
        for v in img.data.iter_mut() {
            *v = (*v as f64 + r.normal() * sigma).round().clamp(0.0, 255.0) as u8;
        }
    }
    pub fn glare(img: &mut Rgb, at: Pt, radius: f64, strength: f64) {
        for y in 0..img.height {
            for x in 0..img.width {
                let d2 = ((x as f64 - at.x).powi(2) + (y as f64 - at.y).powi(2)) / (radius * radius);
                if d2 < 4.0 {
                    let add = strength * (-d2 * 1.5).exp();
                    let i = (y * img.width + x) * 3;
                    for k in 0..3 {
                        img.data[i + k] = (img.data[i + k] as f64 + add).min(255.0) as u8;
                    }
                }
            }
        }
    }
    pub fn hand(img: &mut Rgb, at: Pt, size: f64, angle: f64) {
        let (s, c) = angle.sin_cos();
        let parts: Vec<(f64, f64, f64, f64)> = {
            let mut v = vec![(0.0, 0.0, 0.32, 0.27)];
            for (k, side) in [-0.18, -0.06, 0.06, 0.18].iter().enumerate() {
                v.push((0.5 + if k == 0 || k == 3 { -0.04 } else { 0.0 }, *side, 0.22, 0.055));
            }
            v.push((0.05, 0.33, 0.2, 0.06));
            v
        };
        for y in 0..img.height {
            for x in 0..img.width {
                let (dx, dy) = (x as f64 - at.x, y as f64 - at.y);
                let (f, sd) = ((dx * c + dy * s) / size, (-dx * s + dy * c) / size);
                if parts.iter().any(|&(pf, ps, hl, hw)| ((f - pf) / hl).powi(2) + ((sd - ps) / hw).powi(2) <= 1.0) {
                    let i = (y * img.width + x) * 3;
                    img.data[i..i + 3].copy_from_slice(&[200, 150, 125]);
                }
            }
        }
    }
    pub fn cover(img: &mut Rgb, x0: usize, y0: usize, x1: usize, y1: usize, colour: [u8; 3]) {
        for y in y0..y1.min(img.height) {
            for x in x0..x1.min(img.width) {
                let i = (y * img.width + x) * 3;
                img.data[i..i + 3].copy_from_slice(&colour);
            }
        }
    }
    pub fn blur(img: &Rgb, r: usize) -> Rgb {
        let mut out = img.clone();
        for k in 0..3 {
            let ch = Gray { width: img.width, height: img.height, data: img.data.iter().skip(k).step_by(3).copied().collect() };
            let b = ch.box_blur(r);
            for (i, v) in b.data.iter().enumerate() {
                out.data[i * 3 + k] = *v;
            }
        }
        out
    }
}
