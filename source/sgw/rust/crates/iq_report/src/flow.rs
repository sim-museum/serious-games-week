// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pdf::{text_width, Canvas, Font, Rgb};
use crate::wrap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Key,
    Good,
    Bad,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct FlowNode {
    pub title: String,
    pub lines: Vec<String>,
    pub tone: Tone,
}

impl FlowNode {
    pub fn new<S: Into<String>>(title: impl Into<String>, lines: impl IntoIterator<Item = S>, tone: Tone) -> FlowNode {
        FlowNode { title: title.into(), lines: lines.into_iter().map(Into::into).collect(), tone }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct FlowRow {
    pub nodes: Vec<FlowNode>,
}

impl FlowRow {
    pub fn new(nodes: impl IntoIterator<Item = FlowNode>) -> FlowRow {
        FlowRow { nodes: nodes.into_iter().collect() }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Flow {
    pub decision: FlowNode,
    pub rows: Vec<FlowRow>,
}

const NOMINAL: f64 = 495.0;
const FS: f64 = 8.6;
const LEAD: f64 = 1.25;
const PAD: f64 = 5.0;
const GAP_X: f64 = 24.0;
const GAP_Y: f64 = 9.0;
const EDGE: f64 = 4.0;

fn colours(t: Tone) -> (Rgb, Rgb, Rgb) {
    match t {
        Tone::Neutral => (Rgb(0.97, 0.97, 0.97), Rgb(0.55, 0.55, 0.55), Rgb(0.15, 0.15, 0.15)),
        Tone::Key => (Rgb(0.90, 0.94, 1.0), Rgb(0.15, 0.30, 0.65), Rgb(0.10, 0.20, 0.50)),
        Tone::Good => (Rgb(0.89, 0.97, 0.89), Rgb(0.10, 0.50, 0.15), Rgb(0.05, 0.38, 0.10)),
        Tone::Bad => (Rgb(1.0, 0.91, 0.90), Rgb(0.78, 0.12, 0.10), Rgb(0.62, 0.08, 0.06)),
    }
}

struct Geo {
    col_w: f64,
    decision: (Vec<(Font, String)>, f64),
    rows: Vec<(Vec<Vec<(Font, String)>>, f64)>,
    height: f64,
}

fn lines_of(n: &FlowNode, width: f64) -> Vec<(Font, String)> {
    let mut v = vec![];
    if !n.title.trim().is_empty() {
        v.extend(wrap(n.title.trim(), Font::Bold, FS, width).into_iter().map(|l| (Font::Bold, l)));
    }
    for l in &n.lines {
        v.extend(wrap(l, Font::Regular, FS, width).into_iter().map(|l| (Font::Regular, l)));
    }
    v
}

fn box_h(lines: usize) -> f64 {
    lines.max(1) as f64 * FS * LEAD + 2.0 * PAD - FS * (LEAD - 1.0)
}

impl Flow {
    fn geo(&self, w: f64) -> Geo {
        let cols = 1 + self.rows.iter().map(|r| r.nodes.len()).max().unwrap_or(0).max(1);
        let col_w = (w - GAP_X * (cols as f64 - 1.0)) / cols as f64;
        let inner = (col_w - 2.0 * PAD).max(20.0);
        let d = lines_of(&self.decision, inner);
        let dh = box_h(d.len());
        let rows: Vec<(Vec<Vec<(Font, String)>>, f64)> = self
            .rows
            .iter()
            .map(|r| {
                let boxes: Vec<Vec<(Font, String)>> = r.nodes.iter().map(|n| lines_of(n, inner)).collect();
                let h = boxes.iter().map(|b| box_h(b.len())).fold(0.0, f64::max);
                (boxes, h)
            })
            .collect();
        let rows_h: f64 = rows.iter().map(|r| r.1).sum::<f64>() + GAP_Y * (rows.len().max(1) as f64 - 1.0);
        let height = rows_h.max(dh) + 2.0 * EDGE;
        Geo { col_w, decision: (d, dh), rows, height }
    }

    pub fn ratio(&self) -> f64 {
        (self.geo(NOMINAL).height / NOMINAL).clamp(0.08, 1.2)
    }

    pub fn draw(&self, c: &mut Canvas, x: f64, y: f64, w: f64, h: f64) {
        let g = self.geo(w);
        let top = y + h - EDGE;
        let rows_h: f64 = g.rows.iter().map(|r| r.1).sum::<f64>() + GAP_Y * (g.rows.len().max(1) as f64 - 1.0);
        let body = rows_h.max(g.decision.1);
        let col_x = |i: usize| x + i as f64 * (g.col_w + GAP_X);
        c.save();
        let d_top = top - (body - g.decision.1) / 2.0;
        draw_box(c, col_x(0), d_top, g.col_w, g.decision.1, &g.decision.0, self.decision.tone);
        let d_mid = d_top - g.decision.1 / 2.0;
        let mut row_top = top - (body - rows_h) / 2.0;
        for (ri, (boxes, rh)) in g.rows.iter().enumerate() {
            let row = &self.rows[ri];
            let mid = row_top - rh / 2.0;
            let (x0, x1) = (col_x(0) + g.col_w, col_x(1));
            let xm = x0 + GAP_X * 0.45;
            let ink = colours(row.nodes.first().map(|n| n.tone).unwrap_or_default()).1;
            c.stroke_colour(ink);
            c.line_width(0.9);
            c.move_to(x0, d_mid);
            c.line_to(xm, d_mid);
            c.line_to(xm, mid);
            c.line_to(x1 - 4.0, mid);
            c.stroke();
            arrow_head(c, x1, mid, ink);
            for (bi, lines) in boxes.iter().enumerate() {
                let n = &row.nodes[bi];
                let bh = box_h(lines.len());
                let bx = col_x(bi + 1);
                draw_box(c, bx, mid + bh / 2.0, g.col_w, bh, lines, n.tone);
                if bi + 1 < boxes.len() {
                    let (ax0, ax1) = (bx + g.col_w, col_x(bi + 2));
                    let ink = colours(row.nodes[bi + 1].tone).1;
                    c.stroke_colour(ink);
                    c.line_width(0.9);
                    c.line(ax0, mid, ax1 - 4.0, mid);
                    arrow_head(c, ax1, mid, ink);
                }
            }
            row_top -= rh + GAP_Y;
        }
        c.restore();
    }
}

const TRUNK: f64 = 10.0;
const NARROW_FS: f64 = 7.8;

fn narrow_lines(n: &FlowNode, width: f64) -> Vec<(Font, String)> {
    let mut v = vec![];
    if !n.title.trim().is_empty() {
        v.extend(wrap(n.title.trim(), Font::Bold, NARROW_FS, width).into_iter().map(|l| (Font::Bold, l)));
    }
    for l in &n.lines {
        v.extend(wrap(l, Font::Regular, NARROW_FS, width).into_iter().map(|l| (Font::Regular, l)));
    }
    v
}

fn narrow_h(lines: usize) -> f64 {
    lines.max(1) as f64 * NARROW_FS * LEAD + 2.0 * 3.5 - NARROW_FS * (LEAD - 1.0)
}

impl Flow {
    fn narrow_geo(&self, w: f64) -> (Vec<(Font, String)>, f64, Vec<(Vec<Vec<(Font, String)>>, f64)>, f64) {
        let d = narrow_lines(&self.decision, w - 7.0);
        let dh = narrow_h(d.len());
        let cols = self.rows.iter().map(|r| r.nodes.len()).max().unwrap_or(1).max(1);
        let bw = (w - TRUNK - 9.0 * (cols as f64 - 1.0)) / cols as f64;
        let rows: Vec<(Vec<Vec<(Font, String)>>, f64)> = self
            .rows
            .iter()
            .map(|r| {
                let b: Vec<Vec<(Font, String)>> = r.nodes.iter().map(|n| narrow_lines(n, bw - 7.0)).collect();
                let h = b.iter().map(|x| narrow_h(x.len())).fold(0.0, f64::max);
                (b, h)
            })
            .collect();
        (d, dh, rows, bw)
    }

    pub fn narrow_height(&self, w: f64) -> f64 {
        let (_, dh, rows, _) = self.narrow_geo(w);
        dh + rows.iter().map(|r| r.1 + 7.0).sum::<f64>()
    }

    pub fn draw_narrow(&self, c: &mut Canvas, x: f64, top: f64, w: f64) {
        let (d, dh, rows, bw) = self.narrow_geo(w);
        c.save();
        narrow_box(c, x, top, w, dh, &d, self.decision.tone);
        let mut y = top - dh - 7.0;
        let trunk = x + TRUNK * 0.45;
        let mut last_mid = y;
        for (ri, (boxes, rh)) in rows.iter().enumerate() {
            let row = &self.rows[ri];
            let mid = y - rh / 2.0;
            let ink = colours(row.nodes.first().map(|n| n.tone).unwrap_or_default()).1;
            c.stroke_colour(ink);
            c.line_width(0.8);
            c.line(trunk, mid, x + TRUNK - 3.0, mid);
            arrow_small(c, x + TRUNK, mid, ink);
            for (bi, lines) in boxes.iter().enumerate() {
                let bx = x + TRUNK + bi as f64 * (bw + 9.0);
                narrow_box(c, bx, y, bw, *rh, lines, row.nodes[bi].tone);
                if bi + 1 < boxes.len() {
                    let ink = colours(row.nodes[bi + 1].tone).1;
                    c.stroke_colour(ink);
                    c.line_width(0.8);
                    c.line(bx + bw, mid, bx + bw + 6.0, mid);
                    arrow_small(c, bx + bw + 9.0, mid, ink);
                }
            }
            last_mid = mid;
            y -= rh + 7.0;
        }
        c.stroke_colour(Rgb(0.45, 0.45, 0.45));
        c.line_width(0.8);
        c.line(trunk, top - dh, trunk, last_mid);
        c.restore();
    }
}

fn arrow_small(c: &mut Canvas, x: f64, y: f64, ink: Rgb) {
    c.fill_colour(ink);
    c.move_to(x, y);
    c.line_to(x - 4.0, y + 2.3);
    c.line_to(x - 4.0, y - 2.3);
    c.close();
    c.fill();
}

fn narrow_box(c: &mut Canvas, x: f64, top: f64, w: f64, h: f64, lines: &[(Font, String)], tone: Tone) {
    let (fill, edge, title) = colours(tone);
    c.fill_colour(fill);
    c.stroke_colour(edge);
    c.line_width(if tone == Tone::Neutral { 0.6 } else { 1.0 });
    c.rect(x, top - h, w, h);
    c.fill_stroke();
    for (i, (f, l)) in lines.iter().enumerate() {
        let base = top - 3.5 - NARROW_FS * 0.8 - i as f64 * NARROW_FS * LEAD;
        c.fill_colour(if *f == Font::Bold { title } else { Rgb(0.1, 0.1, 0.1) });
        let room = w - 7.0;
        let tw = text_width(*f, NARROW_FS, l);
        let size = if tw > room && tw > 0.0 { NARROW_FS * room / tw } else { NARROW_FS };
        c.text(x + 3.5, base, *f, size, l);
    }
}

fn arrow_head(c: &mut Canvas, x: f64, y: f64, ink: Rgb) {
    c.fill_colour(ink);
    c.move_to(x, y);
    c.line_to(x - 5.5, y + 3.0);
    c.line_to(x - 5.5, y - 3.0);
    c.close();
    c.fill();
}

fn draw_box(c: &mut Canvas, x: f64, top: f64, w: f64, h: f64, lines: &[(Font, String)], tone: Tone) {
    let (fill, edge, title) = colours(tone);
    c.fill_colour(fill);
    c.stroke_colour(edge);
    c.line_width(if tone == Tone::Neutral { 0.6 } else { 1.1 });
    c.rect(x, top - h, w, h);
    c.fill_stroke();
    for (i, (f, l)) in lines.iter().enumerate() {
        let base = top - PAD - FS * 0.8 - i as f64 * FS * LEAD;
        c.fill_colour(if *f == Font::Bold { title } else { Rgb(0.1, 0.1, 0.1) });
        let room = w - 2.0 * PAD;
        let tw = text_width(*f, FS, l);
        let size = if tw > room && tw > 0.0 { FS * room / tw } else { FS };
        c.text(x + PAD, base, *f, size, l);
    }
}
