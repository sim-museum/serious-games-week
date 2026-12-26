// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 2 {
        eprintln!("usage: analog_learn_dump <diagnostics dir> [frame name]");
        std::process::exit(2);
    }
    let dir = Path::new(&a[1]);
    let cal = iq_vision::calib::load(&dir.join("analog_table.toml")).expect("the calibration");
    let name = a.get(2).cloned().unwrap_or_else(|| "frame_09.png".into());
    let rgb = iq_vision::image::decode_png(&std::fs::read(dir.join(&name)).expect("the frame")).expect("png");
    let n = go_ui::analog::lines_of(&cal);
    let c = iq_vision::gridcount::count_lines(&rgb.to_gray(), &cal.corners_px);
    println!("{name}: {}  (confidence {:.2})", c.words(), c.confidence);
    let b = go_ui::analog::look_board(&rgb, &cal);
    println!("{}", b.grid.words());
    println!("fitted {} of {}; differ: {}", b.fitted, b.usable, go_ui::analog::differing_words(&b.differing()));
    match go_ui::analog::Reader::learn(&rgb, &cal, &vec![None; n * n]) {
        Ok(r) => {
            let rd = r.read(&rgb, &cal);
            let odd: Vec<String> = (0..n * n)
                .filter(|&i| rd.cells[i].seen != go::analog::Seen::Empty || !rd.cells[i].sure)
                .map(|i| format!("{} {:?}{}", go::analog::point_name(((i % n) as i32, (i / n) as i32)), rd.cells[i].seen, if rd.cells[i].sure { "" } else { " (faint)" }))
                .collect();
            println!("learned; read on the same frame: {} not sure empty: {}", odd.len(), odd.join(", "));
            let mut others: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
            others.sort();
            for p in others {
                let img = iq_vision::image::decode_png(&std::fs::read(&p).unwrap()).unwrap();
                let rd = r.read(&img, &cal);
                let odd: Vec<String> = (0..n * n)
                    .filter(|&t| {
                        let g = go_ui::analog::game_point(n, t);
                        rd.cells[g.1 as usize * n + g.0 as usize] != go::analog::Cell::sure(go::analog::Seen::Empty)
                    })
                    .map(|t| format!("{} {:?} refs {:?}", go::analog::point_name(go_ui::analog::game_point(n, t)), rd.looks[t], r.line_ref[t]))
                    .collect();
                println!("  read {}: {} points not read empty for sure {}", p.file_name().unwrap().to_string_lossy(), odd.len(), odd.join("; "));
            }
            if std::env::var("READ").is_ok() {
                print!("{}", r.table(&rgb, &cal));
            }
        }
        Err(e) => println!("not learned: {e}"),
    }
    if std::env::var("TABLE").is_ok() {
        print!("{}", b.table());
    }
}
