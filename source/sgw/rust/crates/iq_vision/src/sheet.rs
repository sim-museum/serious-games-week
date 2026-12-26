// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::image::Gray;
use crate::marker::{modules, purpose, MODULES};

pub const PAGE_MM: (f64, f64) = (210.0, 297.0);

#[derive(Clone, Debug, PartialEq)]
pub struct Sticker {
    pub id: usize,
    pub x_mm: f64,
    pub y_mm: f64,
    pub side_mm: f64,
    pub disc_mm: f64,
}

pub const PAWN_MM: f64 = 10.0;
pub const PIECE_MM: f64 = 12.0;
pub const CORNER_MM: f64 = 25.0;

pub fn disc_for(side_mm: f64) -> f64 {
    side_mm * std::f64::consts::SQRT_2 + 1.0
}

fn is_pawn(id: usize) -> bool {
    (16..=23).contains(&id) || (32..=39).contains(&id)
}

pub fn layout() -> Vec<Sticker> {
    let mut out = Vec::new();
    let margin = 12.0;
    for (i, id) in (0..8).enumerate() {
        let (col, row) = (i % 4, i / 4);
        out.push(Sticker { id, x_mm: margin + col as f64 * 45.0, y_mm: 22.0 + row as f64 * 36.0, side_mm: CORNER_MM, disc_mm: 0.0 });
    }
    let ids: Vec<usize> = (8..52).chain([62, 63]).collect();
    for (i, &id) in ids.iter().enumerate() {
        let side = if is_pawn(id) { PAWN_MM } else { PIECE_MM };
        let (col, row) = (i % 9, i / 9);
        let cx = margin + 10.0 + col as f64 * 20.5;
        let cy = 104.0 + row as f64 * 24.0;
        out.push(Sticker { id, x_mm: cx - side / 2.0, y_mm: cy - side / 2.0, side_mm: side, disc_mm: disc_for(side) });
    }
    out
}

pub fn render_png(dpi: f64) -> Gray {
    let px = |mm: f64| mm / 25.4 * dpi;
    let (w, h) = (px(PAGE_MM.0).round() as usize, px(PAGE_MM.1).round() as usize);
    let mut g = Gray::new(w, h, 255);
    let fill = |g: &mut Gray, x0: f64, y0: f64, x1: f64, y1: f64| {
        for y in (y0.round().max(0.0) as usize)..(y1.round() as usize).min(h) {
            for x in (x0.round().max(0.0) as usize)..(x1.round() as usize).min(w) {
                g.set(x, y, 0);
            }
        }
    };
    for s in layout() {
        let m = modules(s.id);
        let module = s.side_mm / MODULES as f64;
        for (r, row) in m.iter().enumerate() {
            for (c, &black) in row.iter().enumerate() {
                if black {
                    let (x0, y0) = (px(s.x_mm + c as f64 * module), px(s.y_mm + r as f64 * module));
                    fill(&mut g, x0, y0, px(s.x_mm + (c + 1) as f64 * module), px(s.y_mm + (r + 1) as f64 * module));
                }
            }
        }
        if s.disc_mm > 0.0 {
            let (cx, cy, rad) = (px(s.x_mm + s.side_mm / 2.0), px(s.y_mm + s.side_mm / 2.0), px(s.disc_mm / 2.0));
            let steps = (rad * 8.0) as usize;
            for k in 0..steps {
                let a = k as f64 / steps as f64 * std::f64::consts::TAU;
                let (x, y) = (cx + rad * a.cos(), cy + rad * a.sin());
                if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h {
                    g.set(x as usize, y as usize, 190);
                }
            }
        }
    }
    fill(&mut g, px(12.0), px(282.0), px(62.0), px(284.0));
    g
}

fn pdf_escape(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .flat_map(|c| match c {
            '(' | ')' | '\\' => vec!['\\', c],
            _ => vec![c],
        })
        .collect()
}

pub fn render_pdf() -> Vec<u8> {
    let pt = |mm: f64| mm / 25.4 * 72.0;
    let page_h = pt(PAGE_MM.1);
    let text = |s: &mut String, size: f64, x_mm: f64, y_mm: f64, t: &str| {
        s.push_str(&format!("BT /F1 {size} Tf {:.2} {:.2} Td ({}) Tj ET\n", pt(x_mm), page_h - pt(y_mm), pdf_escape(t)));
    };
    let mut p1 = String::from("0 g\n");
    text(&mut p1, 11.0, 12.0, 12.0, "Marker sheet for the table camera. Print at 100 percent (no scaling), on matt label paper.");
    text(&mut p1, 8.0, 12.0, 17.0, "Board corners (25 mm): one on each corner of the board, just outside the playing area.");
    text(&mut p1, 8.0, 12.0, 98.0, "Piece stickers on flat cap discs: cut along the round line and stick one disc on each piece top.");
    for s in layout() {
        let m = modules(s.id);
        let module = s.side_mm / MODULES as f64;
        for (r, row) in m.iter().enumerate() {
            for (c, &black) in row.iter().enumerate() {
                if black {
                    let x = pt(s.x_mm + c as f64 * module);
                    let y = page_h - pt(s.y_mm + (r + 1) as f64 * module);
                    p1.push_str(&format!("{x:.3} {y:.3} {:.3} {:.3} re f\n", pt(module), pt(module)));
                }
            }
        }
        if s.disc_mm > 0.0 {
            let (cx, cy, r) = (pt(s.x_mm + s.side_mm / 2.0), page_h - pt(s.y_mm + s.side_mm / 2.0), pt(s.disc_mm / 2.0));
            let k = 0.5523 * r;
            p1.push_str(&format!(
                "0.75 G 0.3 w {:.3} {:.3} m {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c S 0 G\n",
                cx + r, cy,
                cx + r, cy + k, cx + k, cy + r, cx, cy + r,
                cx - k, cy + r, cx - r, cy + k, cx - r, cy,
                cx - r, cy - k, cx - k, cy - r, cx, cy - r,
                cx + k, cy - r, cx + r, cy - k, cx + r, cy,
            ));
        }
        let label_y = s.y_mm + s.side_mm + if s.disc_mm > 0.0 { 3.5 } else { 3.0 };
        text(&mut p1, 5.0, s.x_mm - 1.0, label_y, &format!("{}", s.id));
    }
    p1.push_str(&format!("{:.3} {:.3} {:.3} {:.3} re f\n", pt(12.0), page_h - pt(284.0), pt(50.0), pt(2.0)));
    text(&mut p1, 7.0, 64.0, 284.0, "50 mm: check this bar with a ruler after printing.");
    text(&mut p1, 7.0, 12.0, 290.0, "Stickers 62 and 63 are a print test: the camera must read both.");

    let mut p2 = String::from("0 g\n");
    text(&mut p2, 12.0, 15.0, 18.0, "Which sticker goes where");
    for (i, id) in (0..52).chain([62, 63]).enumerate() {
        let (col, row) = (i / 27, i % 27);
        text(&mut p2, 9.0, 15.0 + col as f64 * 95.0, 30.0 + row as f64 * 9.0, &format!("{id}: {}", purpose(id)));
    }

    let objects: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 5 0 R >> >> /Contents 6 0 R >>", pt(PAGE_MM.0), page_h),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 5 0 R >> >> /Contents 7 0 R >>", pt(PAGE_MM.0), page_h),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".into(),
        format!("<< /Length {} >>\nstream\n{}endstream", p1.len(), p1),
        format!("<< /Length {} >>\nstream\n{}endstream", p2.len(), p2),
    ];
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", i + 1, o).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1).as_bytes());
    out
}
