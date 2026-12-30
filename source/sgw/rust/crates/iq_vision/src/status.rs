// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::Pt;
use crate::image::Gray;

#[derive(Clone, Debug, PartialEq)]
pub enum CameraState {
    NoCamera,
    UsedByHeadTracker,
    Busy(String),
    NotCalibrated,
    Moved { drift_mm: f64 },
    Live,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightHint {
    Good,
    TooDark,
    Glare,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SeenItem {
    pub label: String,
    pub confidence: f32,
    pub outline: Vec<Pt>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraStatus {
    pub state: CameraState,
    pub light: LightHint,
    pub steady: bool,
    pub frames_seen: u64,
    pub pictures_sent: u64,
    pub reading_online: bool,
    pub items: Vec<SeenItem>,
}

impl Default for CameraStatus {
    fn default() -> Self {
        CameraStatus {
            state: CameraState::NoCamera,
            light: LightHint::Good,
            steady: false,
            frames_seen: 0,
            pictures_sent: 0,
            reading_online: false,
            items: Vec::new(),
        }
    }
}

impl CameraStatus {
    pub fn message(&self) -> String {
        let base = match &self.state {
            CameraState::NoCamera => "No table camera found".to_string(),
            CameraState::UsedByHeadTracker => crate::ownership::HEAD_TRACKER_MESSAGE.to_string(),
            CameraState::Busy(who) => format!("Another program is using the camera ({who})"),
            CameraState::NotCalibrated => "The camera is on: calibrate the table first".to_string(),
            CameraState::Moved { drift_mm } => {
                format!("The camera has moved ({drift_mm:.0} mm): please calibrate again")
            }
            CameraState::Paused => "Camera paused".to_string(),
            CameraState::Live if self.reading_online => "Reading a picture (online)".to_string(),
            CameraState::Live if !self.steady => "Hand in view: waiting for a steady picture".to_string(),
            CameraState::Live => "Watching the table".to_string(),
        };
        match (&self.state, self.light) {
            (CameraState::Live, LightHint::TooDark) => format!("{base}. The picture is too dark: add light"),
            (CameraState::Live, LightHint::Glare) => format!("{base}. There is glare: move the lamp or use matt cards"),
            _ => base,
        }
    }
}

pub fn light_hint(g: &Gray) -> LightHint {
    let n = g.data.len().max(1) as f64;
    let bright = g.data.iter().filter(|&&v| v >= 250).count() as f64 / n;
    if bright > 0.02 {
        LightHint::Glare
    } else if g.mean() < 45.0 {
        LightHint::TooDark
    } else {
        LightHint::Good
    }
}

#[derive(Clone, Debug)]
pub struct Steadiness {
    history: Vec<Vec<f32>>,
    run: u32,
    pub need: u32,
    pub limit: f64,
    pub last_change: f64,
    pub last_big: usize,
    pub last_max: f64,
    region: Option<Vec<Pt>>,
    mask: Option<((usize, usize), Vec<bool>)>,
}

impl Default for Steadiness {
    fn default() -> Self {
        Steadiness {
            history: Vec::new(),
            run: 0,
            need: 6,
            limit: 2.0,
            last_change: f64::INFINITY,
            last_big: 0,
            last_max: 0.0,
            region: None,
            mask: None,
        }
    }
}

fn inside(poly: &[Pt], x: f64, y: f64) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + n - 1) % n]);
        if (a.y > y) != (b.y > y) && x < (b.x - a.x) * (y - a.y) / (b.y - a.y) + a.x {
            c = !c;
        }
    }
    c
}

impl Steadiness {
    pub const CELLS: (usize, usize) = (40, 30);
    pub const BIG_CHANGE: f32 = 12.0;
    pub const BIG_CELLS: usize = 4;
    pub const HISTORY: usize = 3;

    pub fn set_region(&mut self, poly: Vec<Pt>) {
        self.region = if poly.len() >= 3 { Some(poly) } else { None };
        self.mask = None;
    }

    fn coarse(g: &Gray) -> Vec<f32> {
        let (cw, ch) = Steadiness::CELLS;
        let mut sum = vec![0u64; cw * ch];
        let mut n = vec![0u32; cw * ch];
        if g.width == 0 || g.height == 0 {
            return vec![0.0; cw * ch];
        }
        for y in 0..g.height {
            let j = (y * ch / g.height).min(ch - 1);
            let row = &g.data[y * g.width..(y + 1) * g.width];
            for (x, &v) in row.iter().enumerate() {
                let k = j * cw + (x * cw / g.width).min(cw - 1);
                sum[k] += v as u64;
                n[k] += 1;
            }
        }
        sum.iter().zip(&n).map(|(&s, &n)| if n == 0 { 0.0 } else { s as f32 / n as f32 }).collect()
    }

    fn mask_for(&mut self, w: usize, h: usize) -> Vec<bool> {
        let (cw, ch) = Steadiness::CELLS;
        if let Some((size, m)) = &self.mask {
            if *size == (w, h) {
                return m.clone();
            }
        }
        let m: Vec<bool> = match &self.region {
            None => vec![true; cw * ch],
            Some(poly) => {
                let m: Vec<bool> = (0..cw * ch)
                    .map(|k| {
                        let (i, j) = (k % cw, k / cw);
                        inside(poly, (i as f64 + 0.5) * w as f64 / cw as f64, (j as f64 + 0.5) * h as f64 / ch as f64)
                    })
                    .collect();
                if m.iter().any(|&b| b) { m } else { vec![true; cw * ch] }
            }
        };
        self.mask = Some(((w, h), m.clone()));
        m
    }

    pub fn feed(&mut self, g: &Gray) -> bool {
        let mask = self.mask_for(g.width, g.height);
        let raw = Steadiness::coarse(g);
        let mut on: Vec<f32> = raw.iter().zip(&mask).filter(|(_, m)| **m).map(|(v, _)| *v).collect();
        on.sort_by(f32::total_cmp);
        let med = on.get(on.len() / 2).copied().unwrap_or(0.0).max(4.0);
        let c: Vec<f32> = raw.iter().zip(&mask).filter(|(_, m)| **m).map(|(v, _)| v * 128.0 / med).collect();
        let (moved, big, max) = if self.history.is_empty() {
            (f64::INFINITY, 0, 0.0)
        } else {
            let k = self.history.len() as f32;
            let d: Vec<f32> = (0..c.len()).map(|i| (self.history.iter().map(|h| h[i]).sum::<f32>() / k - c[i]).abs()).collect();
            (
                d.iter().map(|&v| v as f64).sum::<f64>() / d.len().max(1) as f64,
                d.iter().filter(|&&v| v > Steadiness::BIG_CHANGE).count(),
                d.iter().fold(0.0f32, |a, &b| a.max(b)) as f64,
            )
        };
        self.history.push(c);
        if self.history.len() > Steadiness::HISTORY {
            self.history.remove(0);
        }
        self.last_change = moved;
        self.last_big = big;
        self.last_max = max;
        let still = moved < self.limit && big <= Steadiness::BIG_CELLS;
        if still {
            self.run += 1;
        } else {
            self.run = 0;
            let last = self.history.pop();
            self.history.clear();
            self.history.extend(last);
        }
        self.run + 1 >= self.need
    }
    pub fn still(&self) -> u32 {
        if self.history.is_empty() { 0 } else { self.run + 1 }
    }
}
