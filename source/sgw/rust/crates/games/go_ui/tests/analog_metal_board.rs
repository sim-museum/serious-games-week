// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::analog::{Cell, Seen};
use go::sgf::Colour;
use go_ui::analog::{look_board, look_board_on, table_index, GridFit, Reader, PITCH_X, PITCH_Y};
use iq_vision::calib::{calibrate, Calibration, Surface};
use iq_vision::gridcount::count_lines;
use iq_vision::{Pt, Rgb};
use std::path::PathBuf;

const N: usize = 19;
const DIM: &str = "go_metal19_real_1213_dim_frame09_board3.jpg";
const DIM0: &str = "go_metal19_real_1213_dim_frame00_board3.jpg";
const GLARE: &str = "go_metal19_real_1213_glare_frame09_board3.jpg";

fn frame(name: &str) -> Rgb {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    iq_vision::camera::decode_mjpeg(&std::fs::read(p).unwrap()).unwrap()
}

fn cal_of(name: &str, size: (usize, usize)) -> Calibration {
    let full = if name.contains("_dim_") {
        [(372.007, 47.498), (1245.077, 52.377), (1310.202, 955.547), (307.424, 967.497)]
    } else {
        [(424.569, 70.669), (1310.341, 81.070), (1362.162, 984.514), (370.746, 992.359)]
    };
    let c = full.map(|(x, y)| Pt::new((x - 280.0) / 3.0, (y - 1.0) / 3.0));
    calibrate("fixture", Surface::GoBoard { lines: N as u8 }, c, size, 18.0 * PITCH_X, 18.0 * PITCH_Y, 700.0).unwrap()
}

fn board(name: &str) -> (Rgb, Calibration) {
    let img = frame(name);
    let cal = cal_of(name, (img.width, img.height));
    (img, cal)
}

fn name_of(t: usize) -> String {
    go::analog::point_name(go_ui::analog::game_point(N, t))
}

#[test]
fn the_camera_counts_19_lines_on_the_folding_board() {
    for name in [DIM, DIM0, GLARE] {
        let (img, cal) = board(name);
        let got = count_lines(&img.to_gray(), &cal.corners_px);
        assert_eq!(got.lines(), Some(19), "{name}: {got:?}");
    }
}

#[test]
fn the_lines_lie_off_the_corners_grid_and_are_found_where_they_are() {
    for name in [DIM, GLARE] {
        let (img, cal) = board(name);
        let plain = look_board_on(&img, &cal, GridFit::default());
        let hidden = plain.points.iter().filter(|p| p.why == Some("lines hidden")).count();
        assert!(hidden >= 10, "{name}: {hidden} points with lines hidden on the corners' grid\n{}", plain.table());
        let b = look_board(&img, &cal);
        assert!(b.grid.found * 10 >= 9 * N * N, "{name}: {}", b.grid.words());
        assert!(b.grid.largest() > 4.0 && b.grid.largest() < 0.45 * PITCH_X as f32, "{name}: {}", b.grid.words());
        let hidden: Vec<String> = b.points.iter().filter(|p| p.lines == 0).map(|p| go::analog::point_name(p.point)).collect();
        assert!(hidden.is_empty(), "{name}: no lines at {hidden:?}\n{}", b.table());
    }
}

#[test]
fn the_empty_folding_board_is_learned_and_reads_empty_everywhere() {
    for (learn_on, read_on) in [(DIM, DIM), (DIM, DIM0), (GLARE, GLARE)] {
        let (img, cal) = board(learn_on);
        let b = look_board(&img, &cal);
        let rd = Reader::learn(&img, &cal, &vec![None; N * N]).unwrap_or_else(|e| panic!("{learn_on}: {e}\n{}", b.table()));
        let (img2, _) = board(read_on);
        let r = rd.read(&img2, &cal);
        let bad: Vec<String> = (0..N * N)
            .filter_map(|t| {
                let p = go_ui::analog::game_point(N, t);
                let c = r.cells[p.1 as usize * N + p.0 as usize];
                (c != Cell::sure(Seen::Empty)).then(|| format!("{} {c:?} {:?} line arms learned {:?}", name_of(t), r.looks[t], rd.line_ref[t]))
            })
            .collect();
        assert!(bad.is_empty(), "learned on {learn_on}, read {read_on}:\n{}", bad.join("\n"));
    }
}

fn stone(img: &mut Rgb, c: Pt, r: f64, black: bool) {
    let (x0, x1) = ((c.x - r - 3.0).floor().max(0.0) as usize, ((c.x + r + 3.0).ceil() as usize).min(img.width - 1));
    let (y0, y1) = ((c.y - r - 3.0).floor().max(0.0) as usize, ((c.y + r + 3.0).ceil() as usize).min(img.height - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y * img.width + x) * 3;
            let (mut cover, mut shade) = (0.0, 0.0);
            for sy in 0..4 {
                for sx in 0..4 {
                    let d = ((x as f64 + (sx as f64 + 0.5) / 4.0 - 0.5 - c.x).powi(2) + (y as f64 + (sy as f64 + 0.5) / 4.0 - 0.5 - c.y).powi(2)).sqrt();
                    if d <= r {
                        cover += 1.0 / 16.0;
                        shade += (d / r).powi(4) / 16.0;
                    }
                }
            }
            let shade = if cover > 0.0 { shade / cover } else { 0.0 };
            let col: [f64; 3] = if black {
                [30.0 + 15.0 * (1.0 - shade), 30.0 + 15.0 * (1.0 - shade), 36.0 + 15.0 * (1.0 - shade)]
            } else {
                let v = 246.0 - 50.0 * shade;
                [v, v - 1.0, v - 5.0]
            };
            for k in 0..3 {
                let old = img.data[i + k] as f64;
                img.data[i + k] = (old * (1.0 - cover) + col[k] * cover).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[test]
fn stones_on_the_folding_board_are_read_for_sure_and_nothing_else() {
    let placed: [(&str, Colour); 14] = [
        ("K10", Colour::B),
        ("Q10", Colour::W),
        ("D10", Colour::W),
        ("G10", Colour::B),
        ("A19", Colour::B),
        ("T19", Colour::W),
        ("A1", Colour::W),
        ("T1", Colour::B),
        ("D16", Colour::B),
        ("E16", Colour::W),
        ("Q4", Colour::W),
        ("C7", Colour::B),
        ("K19", Colour::W),
        ("A11", Colour::B),
    ];
    for name in [DIM, GLARE] {
        let (empty, cal) = board(name);
        let rd = Reader::learn(&empty, &cal, &vec![None; N * N]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (px, py) = (cal.width_mm / 18.0, cal.height_mm / 18.0);
        let at = |t: usize| {
            let s = rd.grid.shift[t];
            cal.picture_point(Pt::new((t % N) as f64 * px + s[0] as f64, (t / N) as f64 * py + s[1] as f64))
        };
        let tidx = |s: &str| table_index(N, go::sgf::Move::from_gtp(s, Colour::B).unwrap().coords.unwrap());
        let pitch_px = at(tidx("A10")).dist(at(tidx("T10"))) / 18.0;
        let mut img = empty.clone();
        for &(s, c) in &placed {
            stone(&mut img, at(tidx(s)), 0.47 * pitch_px, c == Colour::B);
        }
        let r = rd.read(&img, &cal);
        let mut bad = Vec::new();
        for t in 0..N * N {
            let p = go_ui::analog::game_point(N, t);
            let c = r.cells[p.1 as usize * N + p.0 as usize];
            let want = placed.iter().find(|(s, _)| tidx(s) == t).map_or(Seen::Empty, |&(_, c)| Seen::of(Some(c)));
            if c != Cell::sure(want) {
                bad.push(format!("{}: want {want:?}, read {c:?} {:?}", name_of(t), r.looks[t]));
            }
        }
        assert!(bad.is_empty(), "{name}:\n{}", bad.join("\n"));
    }
}

