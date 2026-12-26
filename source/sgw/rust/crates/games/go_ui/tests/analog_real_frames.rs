// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::analog::{Cell, Seen};
use go::sgf::Colour;
use go_ui::analog::{board_region, game_point, look_board, table_index, Phase, Reader, Session, PITCH_X, PITCH_Y, WHITE_FAINT, WHITE_SURE};
use iq_vision::calib::{calibrate, Calibration, Surface};
use iq_vision::status::Steadiness;
use iq_vision::{Gray, Pt, Rgb};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn board_frame() -> Rgb {
    png_fixture("go_empty_real_1213_f0100_board5.png")
}

fn png_fixture(name: &str) -> Rgb {
    iq_vision::image::decode_png(&std::fs::read(fixture(name)).unwrap()).unwrap()
}

const REAL_STONES: [&str; 3] = ["go_stones_real_1213_frame00_board5.png", "go_stones_real_1213_frame05_board5.png", "go_stones_real_1213_frame09_board5.png"];
const REAL_PLACED: [(&str, Colour); 4] = [("D6", Colour::B), ("E5", Colour::B), ("F6", Colour::W), ("F5", Colour::W)];

fn look_at(r: &go_ui::analog::Reading, s: &str) -> go_ui::analog::Look {
    r.looks[table_index(9, go::sgf::Move::from_gtp(s, Colour::B).unwrap().coords.unwrap())]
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

fn board_cal(size: (usize, usize)) -> Calibration {
    board_cal_at(size, 5.0)
}

fn board_cal_at(size: (usize, usize), scale: f64) -> Calibration {
    let full = [(545.19, 59.93), (1238.46, 54.53), (1261.46, 724.66), (530.83, 728.01)];
    let c = full.map(|(x, y)| Pt::new((x - 442.0) / scale, (y - 2.0) / scale));
    calibrate("fixture", Surface::GoBoard { lines: 9 }, c, size, 8.0 * PITCH_X, 8.0 * PITCH_Y, 700.0).unwrap()
}

fn empty_start() -> Vec<Option<Colour>> {
    vec![None; 81]
}

fn at(cal: &Calibration, s: &str) -> Pt {
    let p = go::sgf::Move::from_gtp(s, Colour::B).and_then(|m| m.coords).unwrap();
    let t = table_index(9, p);
    let (px, py) = (cal.width_mm / 8.0, cal.height_mm / 8.0);
    cal.picture_point(Pt::new((t % 9) as f64 * px, (t / 9) as f64 * py))
}

fn pitch_px(cal: &Calibration) -> f64 {
    at(cal, "A1").dist(at(cal, "J1")) / 8.0
}

fn stone(img: &mut Rgb, c: Pt, r: f64, black: bool) {
    let (x0, x1) = ((c.x - r - 3.0).floor().max(0.0) as usize, ((c.x + r + 3.0).ceil() as usize).min(img.width - 1));
    let (y0, y1) = ((c.y - r - 3.0).floor().max(0.0) as usize, ((c.y + r + 3.0).ceil() as usize).min(img.height - 1));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = (y * img.width + x) * 3;
            let mut cover = 0.0;
            let mut shade = 0.0;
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

fn with_stones(stones: &[(&str, Colour)]) -> (Rgb, Calibration) {
    let mut img = board_frame();
    let cal = board_cal((img.width, img.height));
    let r = 0.47 * pitch_px(&cal);
    for &(s, c) in stones {
        stone(&mut img, at(&cal, s), r, c == Colour::B);
    }
    (img, cal)
}

fn cell(r: &go_ui::analog::Reading, s: &str) -> Cell {
    let p = go::sgf::Move::from_gtp(s, Colour::B).and_then(|m| m.coords).unwrap();
    r.cells[p.1 as usize * 9 + p.0 as usize]
}

#[test]
fn the_real_empty_board_is_learned_and_every_point_reads_empty() {
    let img = board_frame();
    let cal = board_cal((img.width, img.height));
    let b = look_board(&img, &cal);
    eprintln!("{}", b.table());
    assert_eq!(b.usable, 81);
    assert!(b.differing().is_empty(), "{:?}", b.differing());
    let rd = Reader::learn(&img, &cal, &empty_start()).unwrap_or_else(|e| panic!("{e}"));
    let r = rd.read(&img, &cal);
    for t in 0..81 {
        let p = game_point(9, t);
        assert_eq!(r.cells[p.1 as usize * 9 + p.0 as usize], Cell::sure(Seen::Empty), "{p:?} {:?}", r.looks[t]);
    }
}

#[test]
fn one_stone_at_a_time_is_read_on_the_real_board_and_nothing_else() {
    let (empty, cal) = with_stones(&[]);
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let mut bad = Vec::new();
    for s in ["E5", "A1", "J9", "A9", "J1", "C7", "G3", "A5", "E1", "H8", "B2"] {
        for c in [Colour::B, Colour::W] {
            let (img, _) = with_stones(&[(s, c)]);
            let r = rd.read(&img, &cal);
            let want = Cell::sure(if c == Colour::B { Seen::Black } else { Seen::White });
            if cell(&r, s) != want {
                bad.push(format!("{s} {c:?}: read {:?} ({:?})", cell(&r, s), r.looks[table_index(9, go::sgf::Move::from_gtp(s, c).unwrap().coords.unwrap())]));
            }
            let others = r.cells.iter().filter(|c| **c != Cell::sure(Seen::Empty)).count();
            if others != 1 {
                bad.push(format!("{s} {c:?}: {others} points not read as empty"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn neighbouring_stones_of_both_colours_are_read() {
    let stones = [("E5", Colour::B), ("F5", Colour::W), ("E6", Colour::W), ("D5", Colour::B), ("E4", Colour::B), ("F4", Colour::W), ("A1", Colour::W), ("B1", Colour::B)];
    let (empty, cal) = with_stones(&[]);
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let (img, _) = with_stones(&stones);
    let r = rd.read(&img, &cal);
    for (s, c) in stones {
        let want = if c == Colour::B { Seen::Black } else { Seen::White };
        assert_eq!(cell(&r, s), Cell::sure(want), "{s}");
    }
    assert_eq!(r.cells.iter().filter(|c| **c == Cell::sure(Seen::Empty)).count(), 81 - stones.len());
}

#[test]
fn a_stone_left_on_the_board_is_named_with_the_numbers_and_learn_anyway_takes_the_board() {
    let (img, cal) = with_stones(&[("E5", Colour::B)]);
    let e = Reader::learn(&img, &cal, &empty_start()).err().expect("a stone on E5 is not an empty board");
    assert!(e.contains("there is something on E5 (dark)") && e.contains("1 of 81 points differ") && e.contains("Learn anyway"), "{e}");
    let (img, cal) = with_stones(&[("C3", Colour::W)]);
    let e = Reader::learn(&img, &cal, &empty_start()).err().expect("a white stone on C3");
    assert!(e.contains("there is something on C3"), "{e}");
    let rd = Reader::learn_anyway(&img, &cal, &empty_start()).unwrap_or_else(|e| panic!("{e}"));
    let (clean, _) = with_stones(&[]);
    let r = rd.read(&clean, &cal);
    assert_eq!(r.cells.iter().filter(|c| **c == Cell::sure(Seen::Empty)).count(), 81);
}

#[test]
fn a_hand_or_a_shadow_over_the_real_board_is_never_a_sure_stone() {
    let (empty, cal) = with_stones(&[]);
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let c = at(&cal, "E5");
    let p = pitch_px(&cal);
    for (name, kind) in [("hand", 0), ("shadow", 1)] {
        let mut img = empty.clone();
        for y in 0..img.height {
            for x in 0..img.width {
                let (dx, dy) = (x as f64 - c.x, y as f64 - c.y);
                let i = (y * img.width + x) * 3;
                if kind == 0 && dx.abs() < 1.5 * p && dy.abs() < 1.0 * p {
                    img.data[i..i + 3].copy_from_slice(&[196, 142, 118]);
                }
                if kind == 1 && dx.abs() < 3.0 * p && dy.abs() < 1.2 * p {
                    for k in 0..3 {
                        img.data[i + k] = (img.data[i + k] as f64 * 0.7) as u8;
                    }
                }
            }
        }
        let r = rd.read(&img, &cal);
        let sure_stones = r.cells.iter().filter(|c| c.sure && c.seen.colour().is_some()).count();
        assert_eq!(sure_stones, 0, "{name}: no sure stone under it");
        assert!(r.unknown() + r.cells.iter().filter(|c| !c.sure).count() >= 4, "{name}: its points are not read as plain board");
    }
}

#[test]
fn the_still_real_board_is_steady_while_a_knee_moves_outside_it() {
    let (a, b) = (pgm("go_empty_real_1213_f0200_grey10.pgm"), pgm("go_empty_real_1213_f0205_grey10.pgm"));
    let mut whole = Steadiness::default();
    whole.need = 3;
    for g in [&a, &b, &a, &b] {
        whole.feed(g);
    }
    assert!(whole.last_big > Steadiness::BIG_CELLS, "the knee moves cells of the whole picture: {}", whole.last_big);
    let full = [(545.19, 59.93), (1238.46, 54.53), (1261.46, 724.66), (530.83, 728.01)];
    let cal = calibrate(
        "fixture",
        Surface::GoBoard { lines: 9 },
        full.map(|(x, y)| Pt::new((x - 4.5) / 10.0, (y - 4.5) / 10.0)),
        (a.width, a.height),
        8.0 * PITCH_X,
        8.0 * PITCH_Y,
        700.0,
    )
    .unwrap();
    let mut board = Steadiness::default();
    board.need = 3;
    board.set_region(board_region(&cal));
    let steady: Vec<bool> = [&a, &b, &a, &b].iter().map(|g| board.feed(g)).collect();
    assert_eq!(steady, [false, false, true, true], "the board did not move (largest change {:.1})", board.last_max);
    let mut hand = b.clone();
    for y in 30..60 {
        for x in 70..100 {
            hand.data[y * hand.width + x] = 90;
        }
    }
    assert!(!board.feed(&hand), "a hand over the board");
    assert!(board.last_big > Steadiness::BIG_CELLS);
    let mut s2 = Steadiness::default();
    s2.need = 3;
    s2.set_region(board_region(&cal));
    let brighter = Gray { width: a.width, height: a.height, data: a.data.iter().map(|&v| (v as f32 * 1.1).min(255.0) as u8).collect() };
    let got: Vec<bool> = [&a, &brighter, &a, &brighter].iter().map(|g| s2.feed(g)).collect();
    assert_eq!(got, [false, false, true, true], "a change of light over the whole picture is not movement ({:.1})", s2.last_max);
}

#[test]
fn the_real_white_and_black_stones_are_read_for_sure_with_a_wide_margin() {
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap_or_else(|e| panic!("{e}"));
    for name in REAL_STONES {
        let img = png_fixture(name);
        let r = rd.read(&img, &cal);
        for (s, c) in REAL_PLACED {
            let want = if c == Colour::B { Seen::Black } else { Seen::White };
            assert_eq!(cell(&r, s), Cell::sure(want), "{name} {s}: {:?}", look_at(&r, s));
        }
        for s in ["F6", "F5"] {
            let w = look_at(&r, s).white;
            assert!(w >= WHITE_SURE + 0.15, "{name} {s}: white score {w:.2}");
        }
        for s in ["D6", "E5"] {
            assert!(look_at(&r, s).white < 0.0, "{name} {s}: a black stone is not white");
        }
        let mut unread = Vec::new();
        let others: Vec<String> = (0..81)
            .filter_map(|t| {
                let p = game_point(9, t);
                let name_p = go::analog::point_name(p);
                if REAL_PLACED.iter().any(|(s, _)| *s == name_p) {
                    return None;
                }
                let c = r.cells[p.1 as usize * 9 + p.0 as usize];
                if c == Cell::UNKNOWN {
                    unread.push(name_p.clone());
                }
                (c.seen.colour().is_some() || r.looks[t].white > WHITE_FAINT / 2.0).then(|| format!("{name_p} {c:?} {:?}", r.looks[t]))
            })
            .collect();
        assert!(others.is_empty(), "{name}: {}", others.join("\n"));
        assert!(unread.len() <= 2, "{name}: not read {unread:?}");
        let table = rd.table(&img, &cal);
        let f5 = table.lines().find(|l| l.trim_start().starts_with("F5 ")).unwrap_or_default();
        assert!(f5.ends_with(" white"), "{f5}");
    }
}

#[test]
fn the_real_empty_frames_show_no_stone_anywhere() {
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    for name in ["go_empty_real_1213_f0005_board5.png", "go_empty_real_1213_f0100_board5.png", "go_empty_real_1213_f0595_board5.png"] {
        let img = png_fixture(name);
        let r = rd.read(&img, &cal);
        let worst = r.looks.iter().map(|l| l.white).fold(f32::MIN, f32::max);
        assert!(worst < WHITE_FAINT / 2.0, "{name}: white score {worst:.3} on the empty board");
        let bad: Vec<String> = (0..81)
            .filter_map(|t| {
                let p = game_point(9, t);
                let c = r.cells[p.1 as usize * 9 + p.0 as usize];
                (c != Cell::sure(Seen::Empty)).then(|| format!("{} {c:?} {:?}", go::analog::point_name(p), r.looks[t]))
            })
            .collect();
        assert!(bad.is_empty(), "{name}: {}", bad.join("\n"));
    }
}

#[test]
fn a_real_white_stone_next_to_another_is_played_after_three_steady_readings() {
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (s, c) in [("D6", Colour::B), ("F6", Colour::W), ("E5", Colour::B)] {
        game.play(go::sgf::Move::from_gtp(s, c).unwrap(), false).unwrap();
    }
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let mut s = Session::new(3);
    s.start(rd.clone());
    let mut played = None;
    for (k, name) in REAL_STONES.iter().cycle().take(6).enumerate() {
        let r = rd.read(&png_fixture(name), &cal);
        if let Some(ms) = s.feed(&r, &game, false) {
            played = Some((k + 1, ms));
            break;
        }
    }
    let (frames, ms) = played.expect("the move is taken");
    assert_eq!(frames, 3, "three steady readings (about half a second)");
    assert_eq!(ms.len(), 1);
    assert_eq!(ms[0].gtp(), "F5");
    assert_eq!(ms[0].player, Some(Colour::W));
    assert_eq!(s.phase, go_ui::analog::Phase::Watching, "no Confirm move asked");
    let r = rd.read(&board_frame(), &cal);
    for _ in 0..3 {
        assert!(s.feed(&r, &game, false).is_none());
    }
    assert!(!matches!(s.phase, go_ui::analog::Phase::Fix { .. }), "a slow hand is not told off after three readings");
}

#[test]
fn a_faint_white_reading_point_far_from_the_move_does_not_hold_the_move_back() {
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (s, c) in [("D6", Colour::B), ("F6", Colour::W), ("E5", Colour::B)] {
        game.play(go::sgf::Move::from_gtp(s, c).unwrap(), false).unwrap();
    }
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let mut s = Session::new(3);
    s.start(rd.clone());
    let base = rd.read(&png_fixture(REAL_STONES[0]), &cal);
    let a1 = {
        let p = go::sgf::Move::from_gtp("A1", Colour::B).unwrap().coords.unwrap();
        p.1 as usize * 9 + p.0 as usize
    };
    let mut got = None;
    for k in 0..3 {
        let mut r = base.clone();
        r.cells[a1] = if k % 2 == 0 { Cell::UNKNOWN } else { Cell::sure(Seen::Empty) };
        got = s.feed(&r, &game, false);
    }
    assert_eq!(got.map(|ms| ms[0].gtp()), Some("F5".to_string()));
}

fn mixed(a: f64) -> Rgb {
    let (e, st) = (board_frame(), png_fixture(REAL_STONES[0]));
    Rgb { width: e.width, height: e.height, data: e.data.iter().zip(&st.data).map(|(&x, &y)| (x as f64 * (1.0 - a) + y as f64 * a).round() as u8).collect() }
}

#[test]
fn a_faint_white_stone_is_never_empty_and_its_move_asks_confirm() {
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (s, c) in [("D6", Colour::B), ("F6", Colour::W), ("E5", Colour::B)] {
        game.play(go::sgf::Move::from_gtp(s, c).unwrap(), false).unwrap();
    }
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let img = mixed(0.38);
    let r = rd.read(&img, &cal);
    let w = look_at(&r, "F5").white;
    assert!((WHITE_FAINT..WHITE_SURE).contains(&w), "the hazy stone's white score {w:.2} lies between faint and sure");
    assert_eq!(cell(&r, "F5"), Cell { seen: Seen::White, sure: false }, "{:?}", look_at(&r, "F5"));
    let mut s = Session::new(3);
    s.start(rd.clone());
    let t0 = Instant::now();
    let mut k = 0;
    while k * READ_MS < 1500 {
        assert!(s.feed_at(&r, &game, false, t0 + ms(k * READ_MS)).is_none(), "a faint stone is not played by itself");
        assert_eq!(s.phase, Phase::Watching, "no Confirm move after {} ms of a still picture", k * READ_MS);
        k += 1;
    }
    assert!(s.feed_at(&r, &game, false, t0 + ms(k * READ_MS)).is_none());
    assert!(matches!(&s.phase, Phase::Confirm { unread, .. } if unread == &vec![(5, 4)]), "{:?}", s.phase);
}

const READ_MS: u64 = 150;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn white_to_play_f5() -> (go::game::Game, Reader, Calibration) {
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (s, c) in [("D6", Colour::B), ("F6", Colour::W), ("E5", Colour::B)] {
        game.play(go::sgf::Move::from_gtp(s, c).unwrap(), false).unwrap();
    }
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    (game, rd, cal)
}

fn run(s: &mut Session, game: &go::game::Game, readings: &[Option<go_ui::analog::Reading>]) -> (Option<(usize, Vec<go::sgf::Move>)>, bool) {
    let t0 = Instant::now();
    let mut asked = false;
    for (k, r) in readings.iter().enumerate() {
        let now = t0 + ms(k as u64 * READ_MS);
        let Some(r) = r else {
            s.moving();
            continue;
        };
        let got = s.feed_at(r, game, false, now);
        asked |= matches!(s.phase, Phase::Confirm { .. });
        if let Some(m) = got {
            return (Some((k, m)), asked);
        }
    }
    (None, asked)
}

#[test]
fn a_white_stone_faint_for_a_moment_under_a_hand_is_played_without_confirm() {
    let (game, rd, cal) = white_to_play_f5();
    let faint = rd.read(&mixed(0.38), &cal);
    assert_eq!(cell(&faint, "F5"), Cell { seen: Seen::White, sure: false });
    let sure = rd.read(&png_fixture(REAL_STONES[0]), &cal);
    assert_eq!(cell(&sure, "F5"), Cell::sure(Seen::White));
    let mut seq = vec![None, None, Some(faint.clone()), Some(faint.clone()), Some(faint.clone())];
    seq.extend((0..3).map(|_| Some(sure.clone())));
    let mut s = Session::new(3);
    s.start(rd.clone());
    let (played, asked) = run(&mut s, &game, &seq);
    assert!(!asked, "no Confirm move for a stone faint for a moment");
    let (k, m) = played.expect("the stone is played");
    assert_eq!((k, m[0].gtp(), m[0].player), (7, "F5".to_string(), Some(Colour::W)));
    let mut s = Session::new(3);
    s.start(rd.clone());
    let seq: Vec<_> = [&faint, &sure, &faint, &sure, &faint, &sure].iter().map(|r| Some((*r).clone())).collect();
    let (played, asked) = run(&mut s, &game, &seq);
    assert!(!asked);
    assert_eq!(played.map(|(k, m)| (k, m[0].gtp())), Some((5, "F5".to_string())));
}

fn hazy_e5(a: f64) -> (Rgb, Calibration) {
    let (e, mut st) = (board_frame(), png_fixture(REAL_STONES[0]));
    let cal = board_cal((e.width, e.height));
    let c = at(&cal, "E5");
    let r = 0.6 * pitch_px(&cal);
    for y in 0..st.height {
        for x in 0..st.width {
            if ((x as f64 - c.x).powi(2) + (y as f64 - c.y).powi(2)).sqrt() <= r {
                let i = (y * st.width + x) * 3;
                for k in 0..3 {
                    st.data[i + k] = (e.data[i + k] as f64 * (1.0 - a) + st.data[i + k] as f64 * a).round() as u8;
                }
            }
        }
    }
    (st, cal)
}

#[test]
fn a_black_stone_near_the_centre_faint_for_a_moment_is_played_without_confirm() {
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (m, c) in [("D6", Colour::B), ("F6", Colour::W), ("pass", Colour::B), ("F5", Colour::W)] {
        game.play(go::sgf::Move::from_gtp(m, c).unwrap(), false).unwrap();
    }
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let sure = rd.read(&png_fixture(REAL_STONES[0]), &cal);
    assert_eq!(cell(&sure, "E5"), Cell::sure(Seen::Black));
    let faint = (1..10)
        .map(|k| rd.read(&hazy_e5(k as f64 / 10.0).0, &cal))
        .find(|r| cell(r, "E5") == Cell { seen: Seen::Black, sure: false })
        .expect("some haze reads E5 as a faint black stone");
    let l = look_at(&faint, "E5");
    eprintln!("faint E5: {l:?}");
    let mut seq = vec![None, Some(faint.clone()), Some(faint.clone()), Some(faint.clone())];
    seq.extend((0..3).map(|_| Some(sure.clone())));
    let mut s = Session::new(3);
    s.start(rd.clone());
    let (played, asked) = run(&mut s, &game, &seq);
    assert!(!asked, "no Confirm move for a black stone faint for a moment");
    let (k, m) = played.expect("the stone is played");
    assert_eq!((k, m[0].gtp(), m[0].player), (6, "E5".to_string(), Some(Colour::B)));
}

#[test]
fn a_stone_that_stays_faint_asks_confirm_after_a_still_picture_of_one_and_a_half_seconds() {
    let (game, rd, cal) = white_to_play_f5();
    let faint = rd.read(&mixed(0.38), &cal);
    let mut s = Session::new(3);
    s.start(rd.clone());
    let t0 = Instant::now();
    let mut t = 0;
    while t <= 1200 {
        s.feed_at(&faint, &game, false, t0 + ms(t));
        t += READ_MS;
    }
    assert_eq!(s.phase, Phase::Watching);
    s.moving();
    t += 3 * READ_MS;
    let still = t;
    while t < still + 1500 {
        s.feed_at(&faint, &game, false, t0 + ms(t));
        assert_eq!(s.phase, Phase::Watching, "{} ms still", t - still);
        t += READ_MS;
    }
    s.feed_at(&faint, &game, false, t0 + ms(t));
    assert!(matches!(&s.phase, Phase::Confirm { unread, pass: false, .. } if unread == &vec![(5, 4)]), "{:?}", s.phase);
    let sure = rd.read(&png_fixture(REAL_STONES[0]), &cal);
    let mut got = None;
    for k in 1..=3 {
        got = s.feed_at(&sure, &game, false, t0 + ms(t + k * READ_MS));
    }
    assert_eq!(got.map(|m| m[0].gtp()), Some("F5".to_string()));
    assert_eq!(s.phase, Phase::Watching);
}

const REAL_STONES12: [&str; 3] = ["go_stones12_real_1213_frame00_board5.png", "go_stones12_real_1213_frame05_board5.png", "go_stones12_real_1213_frame09_board5.png"];
const REAL_PLACED12: [(&str, Colour); 12] = [
    ("A9", Colour::B),
    ("D8", Colour::B),
    ("D6", Colour::B),
    ("F6", Colour::B),
    ("D4", Colour::B),
    ("A2", Colour::B),
    ("J9", Colour::W),
    ("E5", Colour::W),
    ("F5", Colour::W),
    ("H4", Colour::W),
    ("C3", Colour::W),
    ("F2", Colour::W),
];

fn read_twelve(empty: &str, frames: &[&str], scale: f64, sure: &[&str]) -> Vec<String> {
    let empty = png_fixture(empty);
    let cal = board_cal_at((empty.width, empty.height), scale);
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let mut out = Vec::new();
    for &name in frames {
        let r = rd.read(&png_fixture(name), &cal);
        let bad: Vec<String> = (0..81)
            .filter_map(|t| {
                let p = game_point(9, t);
                let s = go::analog::point_name(p);
                let want = REAL_PLACED12.iter().find(|(x, _)| *x == s).map(|(_, c)| if *c == Colour::B { Seen::Black } else { Seen::White });
                let c = r.cells[p.1 as usize * 9 + p.0 as usize];
                let ok = match want {
                    Some(w) => c.seen == w && (c.sure || !sure.contains(&s.as_str())),
                    None => c.seen.colour().is_none(),
                };
                (!ok).then(|| format!("{name} {s}: read {c:?}, want {want:?} ({:?})", r.looks[t]))
            })
            .collect();
        out.extend(bad);
    }
    out
}

#[test]
fn twelve_real_stones_with_both_corners_read_for_sure_and_nothing_else() {
    let all: Vec<&str> = REAL_PLACED12.iter().map(|(s, _)| *s).collect();
    let bad = read_twelve("go_empty_real_1213_f0100_board5.png", &REAL_STONES12, 5.0, &all);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_bluer_light_over_the_real_board_is_no_white_stone_and_the_real_whites_still_read() {
    let empty = board_frame();
    let cal = board_cal((empty.width, empty.height));
    let rd = Reader::learn(&empty, &cal, &empty_start()).unwrap();
    let cool = |img: &Rgb| Rgb {
        width: img.width,
        height: img.height,
        data: img.data.iter().enumerate().map(|(i, &v)| (v as f64 * [1.0, 1.05, 1.2][i % 3]).min(255.0).round() as u8).collect(),
    };
    let r = rd.read(&cool(&empty), &cal);
    let bad: Vec<String> = (0..81)
        .filter_map(|t| {
            let p = game_point(9, t);
            let c = r.cells[p.1 as usize * 9 + p.0 as usize];
            (c != Cell::sure(Seen::Empty)).then(|| format!("{} {c:?} {:?}", go::analog::point_name(p), r.looks[t]))
        })
        .collect();
    assert!(bad.is_empty(), "light {:?}: {}", r.light, bad.join("\n"));
    let r = rd.read(&cool(&png_fixture(REAL_STONES[1])), &cal);
    for (s, c) in REAL_PLACED {
        let want = if c == Colour::B { Seen::Black } else { Seen::White };
        assert_eq!(cell(&r, s), Cell::sure(want), "{s}: {:?}", look_at(&r, s));
    }
}
