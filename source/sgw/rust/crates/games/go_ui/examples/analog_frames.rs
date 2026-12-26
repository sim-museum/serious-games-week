// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go_ui::analog::Reader;
use iq_vision::status::{light_hint, Steadiness};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = Path::new(&a[1]);
    let cal = iq_vision::calib::load(Path::new(&a[2])).expect("calibration");
    let step: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(5);
    let mut names: Vec<_> = std::fs::read_dir(dir.join("raw")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jpg")).collect();
    names.sort();
    let mut st = Steadiness::default();
    st.need = 3;
    let region = std::env::var("NO_REGION").is_err();
    if region {
        st.set_region(go_ui::analog::board_region(&cal));
    }
    let mut fails = 0;
    let mut learned = 0;
    let n = 9;
    let start = vec![None; n * n];
    let mut prev_mean = None;
    for (k, p) in names.iter().enumerate().step_by(step) {
        let rgb = iq_vision::camera::decode_mjpeg(&std::fs::read(p).unwrap()).unwrap();
        let g = rgb.to_gray();
        let steady = st.feed(&g);
        let mean = g.mean();
        let bright = g.data.iter().filter(|&&v| v >= 250).count() as f64 / g.data.len() as f64;
        let learn = if steady || k == 0 {
            match Reader::learn(&rgb, &cal, &start) {
                Ok(_) => { learned += 1; "learned".to_string() }
                Err(e) => { fails += 1; e.chars().take(140).collect() }
            }
        } else {
            String::new()
        };
        println!(
            "f{k:04} mean {mean:6.2} d{:+5.2} bright {:.4} light {:?} change {:5.2} big {:3} max {:5.1} steady {steady} {learn}",
            prev_mean.map_or(0.0, |m| mean - m),
            bright,
            light_hint(&g),
            st.last_change,
            st.last_big,
            st.last_max
        );
        prev_mean = Some(mean);
        if k == 100 { old_table(&rgb, &cal); print!("{}", go_ui::analog::look_board(&rgb, &cal).table()); }
    }
    println!("learn attempts: {learned} learned, {fails} failed");
    let rgb0 = iq_vision::camera::decode_mjpeg(&std::fs::read(&names[names.len() / 2]).unwrap()).unwrap();
    let rd = Reader::learn(&rgb0, &cal, &start).expect("learn");
    let (mut frames, mut not_empty) = (0, 0);
    for p in names.iter().skip(1) {
        let rgb = iq_vision::camera::decode_mjpeg(&std::fs::read(p).unwrap()).unwrap();
        let r = rd.read(&rgb, &cal);
        frames += 1;
        let k = r.cells.iter().filter(|c| **c != go::analog::Cell::sure(go::analog::Seen::Empty)).count();
        if k > 0 {
            println!("{}: {k} points not read as empty", p.display());
        }
        not_empty += k;
    }
    println!("read {frames} frames: {not_empty} point readings not empty");
}

use iq_vision::calib::Calibration;
use iq_vision::{Pt as Mm, Rgb};
fn sample(rgb: &Rgb, x: f64, y: f64) -> Option<[f32; 3]> {
    if !(x >= 0.0 && y >= 0.0 && x <= (rgb.width - 1) as f64 && y <= (rgb.height - 1) as f64) {
        return None;
    }
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(rgb.width - 1), (y0 + 1).min(rgb.height - 1));
    let (fx, fy) = ((x - x0 as f64) as f32, (y - y0 as f64) as f32);
    let px = |x: usize, y: usize, k: usize| rgb.data[(y * rgb.width + x) * 3 + k] as f32;
    Some(std::array::from_fn(|k| {
        let a = px(x0, y0, k) * (1.0 - fx) + px(x1, y0, k) * fx;
        let b = px(x0, y1, k) * (1.0 - fx) + px(x1, y1, k) * fx;
        a * (1.0 - fy) + b * fy
    }))
}
fn grey(c: [f32; 3]) -> f32 { 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2] }
fn dist(a: [f32; 3], b: [f32; 3]) -> f32 { ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
fn median(v: &mut [f32]) -> f32 { v.sort_by(f32::total_cmp); v[v.len() / 2] }
fn median_rgb(v: &[[f32; 3]]) -> [f32; 3] { std::array::from_fn(|k| median(&mut v.iter().map(|c| c[k]).collect::<Vec<_>>())) }
fn old_disc(rgb: &Rgb, cal: &Calibration, n: usize, t: usize) -> Vec<[f32; 3]> {
    let (px, py) = (cal.width_mm / (n - 1) as f64, cal.height_mm / (n - 1) as f64);
    let (cx, cy) = ((t % n) as f64 * px, (t / n) as f64 * py);
    let r = 0.35 * px.min(py);
    let mut v = Vec::new();
    for q in 0..4 { for a in [25.0f64, 45.0, 65.0] { let ang = (a + 90.0 * q as f64).to_radians(); for f in [0.4, 0.7, 1.0] {
        let p = cal.picture_point(Mm::new(cx + f * r * ang.cos(), cy + f * r * ang.sin()));
        if let Some(c) = sample(rgb, p.x, p.y) { v.push(c); } } } }
    v
}
fn old_arms(rgb: &Rgb, cal: &Calibration, n: usize, t: usize, around: f32) -> (u8, u8, f32) {
    let (px, py) = (cal.width_mm / (n - 1) as f64, cal.height_mm / (n - 1) as f64);
    let (c, r) = (t % n, t / n);
    let (cx, cy) = (c as f64 * px, r as f64 * py);
    let (mut seen, mut there, mut worst) = (0, 0, 0f32);
    for (dx, dy, ok) in [(1.0f64, 0.0f64, c + 1 < n), (-1.0, 0.0, c > 0), (0.0, 1.0, r + 1 < n), (0.0, -1.0, r > 0)] {
        if !ok { continue; }
        there += 1;
        let d = 0.22 * if dx != 0.0 { px } else { py };
        let darkest = [-0.6, 0.0, 0.6].iter().filter_map(|&s| {
            let p = cal.picture_point(Mm::new(cx + dx * d + dy.abs() * s, cy + dy * d + dx.abs() * s));
            sample(rgb, p.x, p.y).map(grey) }).fold(f32::MAX, f32::min);
        worst = worst.max(around - darkest);
        if darkest < around * 0.85 - 12.0 { seen += 1; }
    }
    (seen, there, worst)
}
pub fn old_table(rgb: &Rgb, cal: &Calibration) {
    let n = 9;
    let meds: Vec<[f32; 3]> = (0..n * n).map(|t| median_rgb(&old_disc(rgb, cal, n, t))).collect();
    let typical = median_rgb(&meds);
    let tol = 0.2 * dist(typical, [0.0; 3]);
    println!("typical {typical:?} tol {tol:.1}");
    let mut bad_col = 0; let mut bad_lines = 0;
    for r in 0..n { let mut line = String::new(); for c in 0..n { let t = r * n + c;
        let (s, th, w) = old_arms(rgb, cal, n, t, grey(meds[t]));
        let d = dist(meds[t], typical);
        if d >= tol { bad_col += 1; } if s < th.min(2) { bad_lines += 1; }
        line += &format!(" {:3.0}/{s}{th}/{w:2.0}", d); }
        println!("row {r}:{line}"); }
    println!("colour fails {bad_col}, line fails {bad_lines} (dist/arms seen,there/max line contrast)");
}
