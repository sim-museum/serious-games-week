// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "support/analog_board.rs"]
mod board;

use board::*;
use go::sgf::Colour;
use iq_vision::gridcount::{count_lines, LineCount};
use iq_vision::image::Lcg;
use iq_vision::synth::{effects, Scene, View};
use iq_vision::{Gray, Pt};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

const PO_CORNERS: [(f64, f64); 4] = [(545.19, 59.93), (1238.46, 54.53), (1261.46, 724.66), (530.83, 728.01)];

fn png(name: &str) -> Gray {
    iq_vision::image::decode_png(&std::fs::read(fixture(name)).unwrap()).unwrap().to_gray()
}

fn pgm(name: &str) -> Gray {
    let b = std::fs::read(fixture(name)).unwrap();
    let mut fields = Vec::new();
    let mut i = 0;
    while fields.len() < 4 {
        while b[i].is_ascii_whitespace() {
            i += 1;
        }
        let s = i;
        while !b[i].is_ascii_whitespace() {
            i += 1;
        }
        fields.push(String::from_utf8_lossy(&b[s..i]).to_string());
    }
    i += 1;
    let (w, h): (usize, usize) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
    Gray { width: w, height: h, data: b[i..i + w * h].to_vec() }
}

fn sure(c: &LineCount, n: usize, what: &str) {
    assert_eq!(c.lines(), Some(n), "{what}: {c:?}");
    assert_eq!(c.words(), format!("The camera counts {n} lines each way: a {n} x {n} board."));
}

#[test]
fn the_real_9_line_board_counts_9_empty_and_with_real_stones() {
    let crop5 = PO_CORNERS.map(|(x, y)| Pt::new((x - 442.0) / 5.0, (y - 2.0) / 5.0));
    let mut low: f64 = 1.0;
    for name in [
        "go_empty_real_1213_f0005_board5.png",
        "go_empty_real_1213_f0100_board5.png",
        "go_empty_real_1213_f0595_board5.png",
        "go_stones_real_1213_frame00_board5.png",
        "go_stones_real_1213_frame05_board5.png",
        "go_stones_real_1213_frame09_board5.png",
        "go_stones12_real_1213_frame00_board5.png",
        "go_stones12_real_1213_frame05_board5.png",
        "go_stones12_real_1213_frame09_board5.png",
    ] {
        let c = count_lines(&png(name), &crop5);
        sure(&c, 9, name);
        low = low.min(c.confidence);
    }
    let tenth = PO_CORNERS.map(|(x, y)| Pt::new(x / 10.0, y / 10.0));
    for name in ["go_empty_real_1213_f0200_grey10.pgm", "go_empty_real_1213_f0205_grey10.pgm"] {
        let c = count_lines(&pgm(name), &tenth);
        sure(&c, 9, name);
        low = low.min(c.confidence);
    }
    eprintln!("real fixtures: all 9 lines, the lowest confidence {low:.2}");
}

fn frames(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> =
        std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == ext)).collect()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn the_pos_full_size_frames_count_9_when_present() {
    let empty = Path::new("/home/user/sgw/out/analog_frames_1213/raw");
    let stones = Path::new("/home/user/SeriousGamesWeek-tests/261213-092411-go9/sgw/Go/analog_diagnostics_261213-092903");
    let corners = PO_CORNERS.map(|(x, y)| Pt::new(x, y));
    let mut seen = 0;
    let all = frames(empty, "jpg");
    for p in all.iter().step_by((all.len() / 20).max(1)).take(20) {
        let g = iq_vision::camera::decode_mjpeg(&std::fs::read(p).unwrap()).unwrap().to_gray();
        sure(&count_lines(&g, &corners), 9, &p.display().to_string());
        seen += 1;
    }
    for p in frames(stones, "png") {
        let g = iq_vision::image::decode_png(&std::fs::read(&p).unwrap()).unwrap().to_gray();
        sure(&count_lines(&g, &corners), 9, &p.display().to_string());
        seen += 1;
    }
    eprintln!("{seen} full-size frames of the PO counted 9 lines (0: the frames are not on this computer)");
}

fn synthetic(n: usize, stones: usize, seed: u64, off: f64) -> (Gray, [Pt; 4]) {
    let mut real = Real::new(n);
    let mut r = Lcg(seed);
    while real.stones.len() < stones {
        let p = ((r.next_u32() as usize % n) as i32, (r.next_u32() as usize % n) as i32);
        real.stones.insert(p, if real.stones.len() % 2 == 0 { Colour::B } else { Colour::W });
    }
    let img = real.render(&Spoil { noise: 5.0, light: 0.8, ..Default::default() });
    let c = corners_px(n).map(|p| Pt::new(p.x + off * (r.unit() * 2.0 - 1.0), p.y + off * (r.unit() * 2.0 - 1.0)));
    (img.to_gray(), c)
}

#[test]
fn synthetic_boards_of_9_13_and_19_lines_count_right_with_stones_light_and_grain() {
    let mut low: f64 = 1.0;
    let mut runs = 0;
    for n in [9, 13, 19] {
        for (k, stones) in [10, 20, 30].into_iter().enumerate() {
            for (seed, off) in [(0, 0.0), (1, 2.0), (2, 3.0), (3, 0.0)] {
                let (g, c) = synthetic(n, stones, 100 * n as u64 + 10 * k as u64 + seed, off);
                let got = count_lines(&g, &c);
                sure(&got, n, &format!("{n} lines, {stones} stones, corners {off} px off"));
                low = low.min(got.confidence);
                runs += 1;
            }
        }
    }
    eprintln!("synthetic: {runs} boards right, the lowest confidence {low:.2}");
}

#[test]
fn a_quad_with_no_board_in_it_is_not_sure() {
    let mut s = Scene::new(300.0, 300.0);
    s.cloth = [70, 60, 50];
    let v = View::tilted(480, 480, 14.0, 0.08);
    let mut img = s.render(&v, PPM);
    effects::noise(&mut img, 5.0, 9);
    let c = [Pt::new(80.0, 70.0), Pt::new(400.0, 75.0), Pt::new(410.0, 400.0), Pt::new(70.0, 395.0)];
    let got = count_lines(&img.to_gray(), &c);
    assert_eq!(got.lines(), None, "{got:?}");
    assert!(got.words().contains("could not count the lines"), "{}", got.words());
    let (g, _) = synthetic(9, 0, 5, 0.0);
    let h = view(9).homography(&Scene::new(scene_mm(9), scene_mm(9)));
    let e = scene_mm(9) - 6.0;
    let wood = [Pt::new(6.0, 6.0), Pt::new(e, 6.0), Pt::new(e, e), Pt::new(6.0, e)].map(|p| h.apply(p));
    let got = count_lines(&g, &wood);
    assert!(got.lines().is_none_or(|n| n != 13 && n != 19), "{got:?}");
}
