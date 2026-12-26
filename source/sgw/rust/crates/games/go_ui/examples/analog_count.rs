// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::gridcount::count_lines;
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        eprintln!("usage: analog_count <frames dir> <analog_table.toml> [step]");
        std::process::exit(2);
    }
    let mut dir = Path::new(&a[1]).to_path_buf();
    if dir.join("raw").is_dir() {
        dir = dir.join("raw");
    }
    let cal = iq_vision::calib::load(Path::new(&a[2])).expect("the calibration");
    let step: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("the frames dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jpg" || e == "png"))
        .collect();
    names.sort();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut lo, mut sum, mut n) = (f64::MAX, 0.0, 0usize);
    for p in names.iter().step_by(step) {
        let bytes = std::fs::read(p).unwrap();
        let rgb = if p.extension().is_some_and(|e| e == "png") {
            iq_vision::image::decode_png(&bytes).expect("png")
        } else {
            iq_vision::camera::decode_mjpeg(&bytes).expect("jpeg")
        };
        let c = count_lines(&rgb.to_gray(), &cal.corners_px);
        let best = c.scores.iter().find(|s| s.0 == c.across).map_or(0.0, |s| s.1);
        println!(
            "{} across {:2} down {:2} confidence {:.2} (fit {:.2}): {}",
            p.file_name().unwrap().to_string_lossy(),
            c.across,
            c.down,
            c.confidence,
            best,
            c.words()
        );
        if std::env::var("COUNT_SCORES").is_ok() {
            let s: Vec<String> = c.scores.iter().map(|(l, x, y)| format!("{l}:{x:.2}/{y:.2}")).collect();
            println!("    fit across/down: {}", s.join(" "));
        }
        *tally.entry(c.lines().map_or("not sure".into(), |l| format!("{l} lines"))).or_default() += 1;
        lo = lo.min(c.confidence);
        sum += c.confidence;
        n += 1;
    }
    println!("\n{n} frames: {tally:?}; confidence lowest {:.2}, mean {:.2}", if n > 0 { lo } else { 0.0 }, sum / n.max(1) as f64);
}
