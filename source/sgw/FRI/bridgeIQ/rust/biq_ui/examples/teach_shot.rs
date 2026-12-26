// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::seat_partner;
use biq_ui::analysis::{self, board_from_json, Extra, Input, EXPERT};
use biq_ui::{analysis_ui, headless, teach_ui, MainWindow};
use slint::ComponentHandle;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pos: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let p = &pos[a[2].parse::<usize>().unwrap()];
    let mode = a[4].as_str();
    let (w, h) = (1400u32, 860u32);
    let adapter = headless::install(w, h);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let (board, contract, decl, vis) = board_from_json(p);
    let c = &p["carding"];
    let smith = analysis::SMITH_NAMES.iter().position(|x| *x == c[2].as_str().unwrap()).unwrap() as u8;
    let biq = analysis::BiqSignals { udca: false, signalling: true };
    if mode == "quiz" {
        teach_ui::set_quiz(true);
    }
    let r = analysis::render_with(
        &Input { board: &board, contract, declarer: Some(decl), dummy: Some(seat_partner(decl)), visible: vis, ns_sys: None, ew_sys: None, detail: EXPERT, carding_ns: c[0].as_str().unwrap(), carding_ew: c[1].as_str().unwrap(), smith, biq, systems: String::new() },
        &Extra { seed: p["seed"].as_u64(), quiz: mode == "quiz", ..Default::default() },
    );
    win.set_an_open(true);
    let g = analysis_ui::geo(&win);
    let fs = (g.cw / 33.0).min(g.ch / 15.5).max(9.0);
    teach_ui::push(&win, &r, &board, &vis, g.cw, fs);
    win.set_an(analysis_ui::adata(&r, g.cw, fs, [analysis::DETAIL_NAMES[EXPERT as usize], analysis::CARDING_NAMES[1], analysis::CARDING_NAMES[1], analysis::SMITH_NAMES[smith as usize]]));
    if let Some(s) = mode.strip_prefix("beliefs:") {
        win.set_an_belief_force("NESW".find(s).unwrap() as i32);
    }
    headless::render_png(&adapter, w, h, std::path::Path::new(&a[3])).unwrap();
    biq_core::game::exit_clean(0);
}
