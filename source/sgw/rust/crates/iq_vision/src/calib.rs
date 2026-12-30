// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::{area, is_convex, parallax_ground, Homography, Pt};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Surface {
    CardTable { north: u8 },
    ChessBoard,
    GoBoard { lines: u8 },
    PokerTable { seats: u8, first_seat_edge: u8 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    pub camera: String,
    pub surface: Surface,
    pub corners_px: [Pt; 4],
    pub width_mm: f64,
    pub height_mm: f64,
    pub camera_height_mm: f64,
    pub to_table: Homography,
    pub to_picture: Homography,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CalibError {
    NotAQuad,
    TooSmall { share_percent: f64 },
    BadSize,
}

impl std::fmt::Display for CalibError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CalibError::NotAQuad => write!(f, "The four corners do not make a proper shape: pick them in order round the table"),
            CalibError::TooSmall { share_percent } => write!(
                f,
                "The table fills only {share_percent:.0} percent of the picture: move the camera closer or lower"
            ),
            CalibError::BadSize => write!(f, "The size of the table or board must be more than zero"),
        }
    }
}

pub const MIN_SHARE_PERCENT: f64 = 10.0;

pub fn calibrate(
    camera: &str,
    surface: Surface,
    corners_px: [Pt; 4],
    picture_size: (usize, usize),
    width_mm: f64,
    height_mm: f64,
    camera_height_mm: f64,
) -> Result<Calibration, CalibError> {
    if !(width_mm > 0.0 && height_mm > 0.0) {
        return Err(CalibError::BadSize);
    }
    if !is_convex(&corners_px) {
        return Err(CalibError::NotAQuad);
    }
    let share = 100.0 * area(&corners_px) / (picture_size.0 * picture_size.1).max(1) as f64;
    if share < MIN_SHARE_PERCENT {
        return Err(CalibError::TooSmall { share_percent: share });
    }
    let table = [Pt::new(0.0, 0.0), Pt::new(width_mm, 0.0), Pt::new(width_mm, height_mm), Pt::new(0.0, height_mm)];
    let to_table = Homography::from_points(&corners_px, &table).ok_or(CalibError::NotAQuad)?;
    let to_picture = to_table.inverse().ok_or(CalibError::NotAQuad)?;
    Ok(Calibration {
        camera: camera.into(),
        surface,
        corners_px,
        width_mm,
        height_mm,
        camera_height_mm,
        to_table,
        to_picture,
    })
}

impl Calibration {
    pub fn table_point(&self, px: Pt) -> Pt {
        self.to_table.apply(px)
    }
    pub fn picture_point(&self, mm: Pt) -> Pt {
        self.to_picture.apply(mm)
    }
    pub fn ground_point(&self, px: Pt, obj_height_mm: f64) -> Pt {
        let p = self.table_point(px);
        let centre = Pt::new(self.width_mm / 2.0, self.height_mm / 2.0);
        parallax_ground(p, centre, self.camera_height_mm, obj_height_mm)
    }
    pub fn drift_mm(&self, corners_now: &[Pt; 4]) -> f64 {
        corners_now.iter().map(|&p| self.table_point(p)).zip(
            [Pt::new(0.0, 0.0), Pt::new(self.width_mm, 0.0), Pt::new(self.width_mm, self.height_mm), Pt::new(0.0, self.height_mm)],
        )
        .map(|(a, b)| a.dist(b))
        .fold(0.0, f64::max)
    }
    pub fn seat_of(&self, mm: Pt) -> Option<u8> {
        let (seats, first_edge) = match self.surface {
            Surface::CardTable { north } => (4u8, north),
            Surface::PokerTable { seats, first_seat_edge } => (seats.max(1), first_seat_edge),
            _ => return None,
        };
        let c = Pt::new(self.width_mm / 2.0, self.height_mm / 2.0);
        let mids = [Pt::new(c.x, 0.0), Pt::new(self.width_mm, c.y), Pt::new(c.x, self.height_mm), Pt::new(0.0, c.y)];
        let m = mids[(first_edge % 4) as usize];
        let a0 = (m.y - c.y).atan2(m.x - c.x);
        let a = (mm.y - c.y).atan2(mm.x - c.x);
        let step = std::f64::consts::TAU / seats as f64;
        let rel = (a - a0 + step / 2.0).rem_euclid(std::f64::consts::TAU);
        Some((rel / step) as u8 % seats)
    }
}

pub fn path_with(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let base = match env("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(env("HOME").filter(|v| !v.is_empty())?).join(".config"),
    };
    Some(base.join("sgw").join("analog_table.toml"))
}

pub fn save(path: &Path, cal: &Calibration) -> Result<(), String> {
    let text = toml::to_string(cal).map_err(|e| e.to_string())?;
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("toml.new");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

pub fn load(path: &Path) -> Result<Calibration, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str(&text).map_err(|e| e.to_string())
}
