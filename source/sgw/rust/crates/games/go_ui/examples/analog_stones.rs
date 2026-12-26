// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::analog::{Cell, Seen};
use go_ui::analog::{game_point, Reader};
use std::path::Path;

fn grey(c: [f32; 3]) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}
fn chroma(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let empty_dir = Path::new(&a[1]);
    let diag = Path::new(&a[2]);
    let points: Vec<String> = a.get(3).map(|s| s.split(',').map(|x| x.to_string()).collect()).unwrap_or_else(|| ["D6", "E5", "F6", "F5", "E6", "G6", "G5", "F4"].map(String::from).to_vec());
    let cal = iq_vision::calib::load(&diag.join("analog_table.toml")).expect("calibration");
    let n = 9;
    let start = vec![None; n * n];
    let mut names: Vec<_> = std::fs::read_dir(empty_dir.join("raw")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jpg")).collect();
    names.sort();
    let learn_at = std::env::var("LEARN_AT").ok().and_then(|s| s.parse().ok()).unwrap_or(names.len() / 2);
    let rgb0 = iq_vision::camera::decode_mjpeg(&std::fs::read(&names[learn_at]).unwrap()).unwrap();
    let rd = Reader::learn(&rgb0, &cal, &start).expect("learn");
    println!("learned on {} (border {:.1})", names[learn_at].display(), rd.border);
    let idx = |s: &str| {
        let p = go::sgf::Move::from_gtp(s, go::sgf::Colour::B).and_then(|m| m.coords).unwrap();
        go_ui::analog::table_index(n, p)
    };
    let line = |rd: &Reader, r: &go_ui::analog::Reading, t: usize| {
        let l = r.looks[t];
        let e: [f32; 3] = std::array::from_fn(|k| (rd.board[t][k] * r.light[k]).min(255.0));
        let p = game_point(n, t);
        let c = r.cells[p.1 as usize * n + p.0 as usize];
        format!(
            "rgb {:3.0} {:3.0} {:3.0} paper {:3.0} {:3.0} {:3.0} dG {:+4.0} dB {:+4.0} rel {:.2} crel {:.2} far {:.2} dark {:.2} burnt {:.2} white {:+.2} lines {}/{} ratio {:.2} spread {:4.1} -> {:?}{}",
            l.rgb[0], l.rgb[1], l.rgb[2], e[0], e[1], e[2], l.rgb[1] - e[1], l.rgb[2] - e[2], l.grey / grey(e).max(1.0), l.chroma / chroma(e).max(1.0), l.far, l.dark, l.burnt, l.white, l.lines, l.arms, l.ratio, l.spread, c.seen, if c.sure { "" } else { " (faint)" }
        )
    };
    let mut frames: Vec<_> = std::fs::read_dir(diag).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    frames.sort();
    for f in &frames {
        let rgb = iq_vision::image::decode_png(&std::fs::read(f).unwrap()).unwrap();
        let r = rd.read(&rgb, &cal);
        let odd: Vec<String> = (0..n * n)
            .filter_map(|t| {
                let p = game_point(n, t);
                let c = r.cells[p.1 as usize * n + p.0 as usize];
                (c != Cell::sure(Seen::Empty)).then(|| format!("{}={:?}{}", go::analog::point_name(p), c.seen, if c.sure { "" } else { "?" }))
            })
            .collect();
        println!("{} gain {:.3}: not plain empty: {}", f.file_name().unwrap().to_string_lossy(), r.gain, odd.join(" "));
        for s in &points {
            println!("   {s:>3} {}", line(&rd, &r, idx(s)));
        }
    }
    let mut game = go::game::Game::new_game(&[("SZ", "9")], 0).unwrap();
    for (s, c) in [("D6", go::sgf::Colour::B), ("F6", go::sgf::Colour::W), ("E5", go::sgf::Colour::B)] {
        game.play(go::sgf::Move::from_gtp(s, c).unwrap(), false).unwrap();
    }
    let mut session = go_ui::analog::Session::new(3);
    session.start(rd.clone());
    let mut taken = None;
    for (k, f) in frames.iter().enumerate() {
        let rgb = iq_vision::image::decode_png(&std::fs::read(f).unwrap()).unwrap();
        if let Some(ms) = session.feed(&rd.read(&rgb, &cal), &game, false) {
            taken = Some((k + 1, ms));
            break;
        }
    }
    println!("session (3 readings in a row): {:?}, phase {:?}", taken.map(|(k, ms)| format!("{} after {k} readings", go_ui::analog::moves_words(&ms))), session.phase);
    let step: usize = std::env::var("STEP").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let (mut worst_crel, mut worst_db, mut worst_rel_hi, mut worst_rel_lo, mut worst_far) = ((1.0f32, String::new()), (0.0f32, String::new()), (0.0f32, String::new()), (9.0f32, String::new()), (0.0f32, String::new()));
    let (mut frames_n, mut not_empty) = (0, 0);
    let mut worst_white = (f32::MIN, String::new());
    let skip: usize = std::env::var("SKIP").ok().and_then(|s| s.parse().ok()).unwrap_or(5);
    for p in names.iter().skip(skip).step_by(step) {
        let rgb = iq_vision::camera::decode_mjpeg(&std::fs::read(p).unwrap()).unwrap();
        let r = rd.read(&rgb, &cal);
        frames_n += 1;
        let fname = p.file_name().unwrap().to_string_lossy().to_string();
        for t in 0..n * n {
            let l = r.looks[t];
            let e: [f32; 3] = std::array::from_fn(|k| (rd.board[t][k] * r.light[k]).min(255.0));
            let pn = go::analog::point_name(game_point(n, t));
            let crel = l.chroma / chroma(e).max(1.0);
            let rel = l.grey / grey(e).max(1.0);
            let db = l.rgb[2] - e[2];
            let tag = || format!("{fname} {pn}");
            if crel < worst_crel.0 {
                worst_crel = (crel, tag());
            }
            if db > worst_db.0 {
                worst_db = (db, tag());
            }
            if rel > worst_rel_hi.0 {
                worst_rel_hi = (rel, tag());
            }
            if rel < worst_rel_lo.0 {
                worst_rel_lo = (rel, tag());
            }
            if l.white > worst_white.0 {
                worst_white = (l.white, tag());
            }
            if l.far > worst_far.0 {
                worst_far = (l.far, tag());
            }
            let pt = game_point(n, t);
            let c = r.cells[pt.1 as usize * n + pt.0 as usize];
            if c != Cell::sure(Seen::Empty) {
                not_empty += 1;
                println!("{fname} {pn}: {}", line(&rd, &r, t));
            }
        }
    }
    println!("empty frames read: {frames_n}, point readings not plain empty: {not_empty}; white score max {:+.3} ({})", worst_white.0, worst_white.1);
    println!("empty-board extremes: chroma_rel min {:.3} ({}), dB max {:+.1} ({}), rel max {:.3} ({}), rel min {:.3} ({}), far max {:.2} ({})", worst_crel.0, worst_crel.1, worst_db.0, worst_db.1, worst_rel_hi.0, worst_rel_hi.1, worst_rel_lo.0, worst_rel_lo.1, worst_far.0, worst_far.1);
}
