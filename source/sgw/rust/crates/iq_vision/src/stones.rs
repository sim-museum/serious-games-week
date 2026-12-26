// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::calib::{Calibration, Surface};
use crate::geom::Pt;
use crate::image::Gray;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Empty,
    Black,
    White,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub point: Point,
    pub confidence: f32,
}

#[derive(Clone, Debug)]
pub struct StoneReader {
    pub lines: usize,
    pub board_level: f64,
}

fn lines_of(cal: &Calibration) -> usize {
    match cal.surface {
        Surface::GoBoard { lines } => lines as usize,
        _ => 19,
    }
}

fn disc(g: &Gray, cal: &Calibration, lines: usize, col: usize, row: usize, radius_frac: f64) -> Vec<f64> {
    let px = cal.width_mm / (lines - 1) as f64;
    let py = cal.height_mm / (lines - 1) as f64;
    let c = Pt::new(col as f64 * px, row as f64 * py);
    let r = radius_frac * px.min(py);
    let mut v = Vec::new();
    for j in -3..=3 {
        for i in -3..=3 {
            let (dx, dy) = (i as f64 / 3.0, j as f64 / 3.0);
            if dx * dx + dy * dy > 1.0 || i == 0 || j == 0 {
                continue;
            }
            let p = cal.picture_point(Pt::new(c.x + dx * r, c.y + dy * r));
            v.push(g.sample(p.x, p.y));
        }
    }
    v
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

impl StoneReader {
    pub fn learn_empty(g: &Gray, cal: &Calibration) -> StoneReader {
        let lines = lines_of(cal);
        let mut all = Vec::new();
        for row in 0..lines {
            for col in 0..lines {
                all.push(median(disc(g, cal, lines, col, row, 0.35)));
            }
        }
        StoneReader { lines, board_level: median(all) }
    }

    fn line_marks(&self, g: &Gray, cal: &Calibration, col: usize, row: usize, around: f64) -> usize {
        let pxm = cal.width_mm / (self.lines - 1) as f64;
        let pym = cal.height_mm / (self.lines - 1) as f64;
        let c = Pt::new(col as f64 * pxm, row as f64 * pym);
        let r = 0.2 * pxm.min(pym);
        [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .iter()
            .filter(|&&(dx, dy)| {
                let p = cal.picture_point(Pt::new(c.x + dx, c.y + dy));
                g.sample(p.x, p.y) < around - 15.0
            })
            .count()
    }

    pub fn read(&self, g: &Gray, cal: &Calibration) -> Vec<Vec<Cell>> {
        let b = self.board_level;
        let black_at = b * 0.45;
        let white_at = b + (255.0 - b) * 0.3;
        (0..self.lines)
            .map(|row| {
                (0..self.lines)
                    .map(|col| {
                        let v = disc(g, cal, self.lines, col, row, 0.35);
                        let n = v.len() as f64;
                        let m = median(v.clone());
                        let dark_share = v.iter().filter(|&&x| x < black_at).count() as f64 / n;
                        let light_share = v.iter().filter(|&&x| x > white_at).count() as f64 / n;
                        let near_board = v.iter().filter(|&&x| (x - b).abs() < (b - black_at) * 0.6).count() as f64 / n;
                        let lines_seen = self.line_marks(g, cal, col, row, m);
                        let burnt = v.iter().filter(|&&x| x >= 252.0).count() as f64 / n;
                        let (point, conf) = if burnt > 0.3 {
                            (Point::Unknown, 0.0)
                        } else if dark_share > 0.5 && m < black_at {
                            (Point::Black, dark_share)
                        } else if light_share > 0.6 && m > white_at && lines_seen <= 1 {
                            (Point::White, light_share)
                        } else if near_board > 0.6 && lines_seen >= 2 {
                            (Point::Empty, near_board)
                        } else {
                            (Point::Unknown, 0.0)
                        };
                        Cell { point, confidence: conf as f32 }
                    })
                    .collect()
            })
            .collect()
    }
}
