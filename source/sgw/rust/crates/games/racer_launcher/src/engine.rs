// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::f64::consts::PI;

use serde::Deserialize;

use crate::scene::*;

const CURVES: &str = include_str!("../data/engine_curves.json");

#[derive(Deserialize, Clone, Debug)]
pub struct CarK {
    #[serde(rename = "kR")]
    pub k_r: f64,
    #[serde(rename = "kP")]
    pub k_p: f64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Curves {
    pub redline_rpm: f64,
    pub rpm: Vec<f64>,
    pub lotus_torque_nm: Vec<f64>,
    pub cars: std::collections::BTreeMap<String, CarK>,
}

impl Curves {
    pub fn load() -> Curves {
        serde_json::from_str(CURVES).expect("engine_curves.json")
    }
    pub fn k_r(&self, car: &str) -> f64 { self.k(&curve_name(car)).k_r }
    fn k(&self, car: &str) -> &CarK {
        self.cars.get(car).unwrap_or(&self.cars["Lotus"])
    }
}

pub fn curve_name(key: &str) -> &'static str {
    match key.to_lowercase().as_str() {
        "eagle" => "Eagle",
        "ferrari" => "Ferrari",
        "brabham" => "Brabham",
        "cooper" => "Cooper",
        "honda" => "Honda",
        "brm" => "BRM",
        _ => "Lotus",
    }
}

pub fn car_curve(c: &Curves, car: &str) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let k = c.k(car);
    let rpm: Vec<f64> = c.rpm.iter().map(|r| r * k.k_r).collect();
    let tq: Vec<f64> = c.lotus_torque_nm.iter().map(|t| t * k.k_p / k.k_r).collect();
    let kw = tq.iter().zip(&rpm).map(|(t, r)| t * r * 2.0 * PI / 60.0 / 1000.0).collect();
    (rpm, tq, kw)
}

fn first_max(y: &[f64]) -> usize {
    let mut i = 0;
    for (j, v) in y.iter().enumerate() {
        if *v > y[i] {
            i = j;
        }
    }
    i
}

pub fn band(rpm: &[f64], y: &[f64], frac: f64) -> (f64, f64) {
    let i = first_max(y);
    let lim = frac * y[i];
    let mut a = i;
    while a > 0 && y[a - 1] >= lim {
        a -= 1;
    }
    let mut b = i;
    while b < y.len() - 1 && y[b + 1] >= lim {
        b += 1;
    }
    (rpm[a], rpm[b])
}

pub fn kmh(rpm: f64, gear: f64, final_: f64, k_r: f64, rpm_r: f64) -> f64 {
    let r = rpm_r / 9500.0;
    rpm * r * 2.0 * PI / 60.0 / (gear * final_ * k_r) * 3.6
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub rpm: Vec<f64>,
    pub tq: Vec<f64>,
    pub kw: Vec<f64>,
    pub peak_tq: f64,
    pub peak_tq_rpm: f64,
    pub peak_kw: f64,
    pub peak_kw_rpm: f64,
    pub torque_band: (f64, f64),
    pub power_band: (f64, f64),
    pub gear_bands: Vec<(f64, f64, f64, f64)>,
    pub top_kmh: f64,
    pub redline: f64,
}

pub fn summary(c: &Curves, car: &str, gears: &[f64], final_: f64, rpm_r: f64) -> Summary {
    let (rpm, tq, kw) = car_curve(c, car);
    let k_r = c.k(car).k_r;
    let tb = band(&rpm, &tq, 0.9);
    let pb = band(&rpm, &kw, 0.9);
    let red = c.redline_rpm * k_r;
    let gear_bands = gears.iter().map(|g| (kmh(tb.0, *g, final_, k_r, rpm_r), kmh(tb.1, *g, final_, k_r, rpm_r), kmh(pb.0, *g, final_, k_r, rpm_r), kmh(pb.1, *g, final_, k_r, rpm_r))).collect();
    let (it, ik) = (first_max(&tq), first_max(&kw));
    let top = if gears.is_empty() { 0.0 } else { kmh(red, gears.iter().copied().fold(f64::MAX, f64::min), final_, k_r, rpm_r) };
    Summary { peak_tq: tq[it], peak_tq_rpm: rpm[it], peak_kw: kw[ik], peak_kw_rpm: rpm[ik], rpm, tq, kw, torque_band: tb, power_band: pb, gear_bands, top_kmh: top, redline: red }
}

const BLUE: &str = "#2846c8";
const GREEN: &str = "#149628";
const RED: &str = "#dc1e1e";
const GRID: &str = "#c8c8cd";

#[allow(clippy::too_many_arguments)]
fn axes(p: &mut Painter, r: Rect, xmax: f64, xstep: f64, ymax: f64, ystep: f64, xlabel: &str, title: &str) {
    let (rl, rt, rw, rh) = (r[0], r[1], r[2], r[3]);
    let rb = rt + rh;
    p.set_pen(GRID, 1.0);
    let mut x = 0.0;
    while x <= xmax + 1e-6 {
        let xx = rl + rw * x / xmax;
        p.line([xx, rt], [xx, rb]);
        p.set_pen("#000000", 1.0);
        p.text_r([xx - 30.0, rb + 2.0, 60.0, 16.0], ALIGN_HCENTER, &format!("{}", x as i64));
        p.set_pen(GRID, 1.0);
        x += xstep;
    }
    if ystep != 0.0 {
        let mut y = 0.0;
        while y <= ymax + 1e-6 {
            let yy = rb - rh * y / ymax;
            p.line([rl, yy], [rl + rw, yy]);
            p.set_pen("#000000", 1.0);
            p.text_r([rl - 46.0, yy - 8.0, 40.0, 16.0], ALIGN_RIGHT, &format!("{}", y as i64));
            p.set_pen(GRID, 1.0);
            y += ystep;
        }
    }
    p.set_pen("#000000", 1.0);
    p.rect(r);
    p.set_pen("#961414", 1.0);
    p.set_font(p.pt, true);
    p.text_r([rl, rt - 20.0, rw, 18.0], ALIGN_LEFT, title);
    p.set_font(p.pt, false);
    p.set_pen("#000000", 1.0);
    p.text_r([rl, rb + 16.0, rw, 16.0], ALIGN_HCENTER, xlabel);
}

pub fn draw(p: &mut Painter, car: &str, s: Option<&Summary>, w: f64, h: f64) {
    p.fill_rect([0.0, 0.0, w, h], "#fafafc");
    p.set_font(9.0, false);
    let Some(s) = s else {
        p.text_r([0.0, 0.0, w, h], ALIGN_CENTER, "engine curve not available (engine_curves.json)");
        return;
    };
    let r1 = [56.0, 26.0, w - 76.0, h * 0.46 - 54.0];
    let r2 = [56.0, h * 0.46 + 26.0, w - 76.0, h * 0.54 - 64.0];
    let xmax = 1000.0 * ((s.redline + 500.0) / 1000.0).ceil();
    let ymax = 50.0 * (s.peak_tq.max(s.peak_kw) * 1.1 / 50.0).ceil();
    axes(
        p,
        r1,
        xmax,
        if xmax > 9000.0 { 2000.0 } else { 1000.0 },
        ymax,
        50.0,
        "rpm",
        &format!("{car}: torque (N\u{b7}m, blue) and power (kW, green) versus rpm -- peaks {:.0} N\u{b7}m at {:.0}, {:.0} kW ({:.0} PS) at {:.0}", s.peak_tq, s.peak_tq_rpm, s.peak_kw, s.peak_kw * 1.3596, s.peak_kw_rpm),
    );
    for (ys, col) in [(&s.tq, BLUE), (&s.kw, GREEN)] {
        p.set_pen(col, 2.0);
        let pts: Vec<Pt> = s.rpm.iter().zip(ys).filter(|(r, _)| **r <= xmax).map(|(r, y)| [r1[0] + r1[2] * r / xmax, r1[1] + r1[3] - r1[3] * y / ymax]).collect();
        for wv in pts.windows(2) {
            p.line(wv[0], wv[1]);
        }
    }
    let n = s.gear_bands.len();
    let vmax = 20.0 * (s.top_kmh.max(1.0) * 1.08 / 20.0).ceil();
    axes(p, r2, vmax, if vmax <= 240.0 { 20.0 } else { 40.0 }, 1.0, 0.0, "km/h", &format!("90 % torque (blue) and power (green) bands versus speed; red: the redline in top gear, {:.0} km/h", s.top_kmh));
    let rowh = r2[3] / (n as f64 + 1.0);
    for (i, (t0, t1, p0, p1)) in s.gear_bands.iter().enumerate() {
        let y = r2[1] + rowh * (i as f64 + 1.0);
        p.set_pen("#000000", 1.0);
        p.text_r([r2[0] - 30.0, y - 8.0, 24.0, 16.0], ALIGN_RIGHT, &(i + 1).to_string());
        let x = |v: f64| r2[0] + r2[2] * v.min(vmax) / vmax;
        p.set_pen(BLUE, 3.0);
        p.line([x(*t0), y - 3.0], [x(*t1), y - 3.0]);
        p.set_pen(GREEN, 3.0);
        p.line([x(*p0), y + 3.0], [x(*p1), y + 3.0]);
    }
    p.set_pen(RED, 2.0);
    let xr = r2[0] + r2[2] * s.top_kmh / vmax;
    p.line([xr, r2[1]], [xr, r2[1] + r2[3]]);
}
