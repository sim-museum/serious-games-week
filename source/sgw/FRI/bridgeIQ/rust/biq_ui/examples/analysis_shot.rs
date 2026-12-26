// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::analysis::{self, board_from_json, Input};
use biq_ui::{analysis_ui, headless, MainWindow};
use slint::ComponentHandle;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pos: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let p = &pos[a[2].parse::<usize>().unwrap()];
    let detail: u8 = a[3].parse().unwrap();
    let (w, h) = (1400u32, 860u32);
    let adapter = headless::install(w, h);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let (board, contract, decl, vis) = board_from_json(p);
    let c = &p["carding"];
    let smith = analysis::SMITH_NAMES.iter().position(|x| *x == c[2].as_str().unwrap()).unwrap() as u8;
    let biq = analysis::BiqSignals { udca: false, signalling: true };
    let r = analysis::render(&Input { board: &board, contract, declarer: Some(decl), dummy: Some(seat_partner(decl)), visible: vis, ns_sys: None, ew_sys: None, detail, carding_ns: c[0].as_str().unwrap(), carding_ew: c[1].as_str().unwrap(), smith, biq, systems: "N/S: Precision90M   E/W: Precision90M".into() });
    win.set_an_open(true);
    let g = analysis_ui::geo(&win);
    let fs = (g.cw / 33.0).min(g.ch / 15.5).max(9.0);
    win.set_an(analysis_ui::adata(&r, g.cw, fs, [analysis::DETAIL_NAMES[detail as usize], analysis::CARDING_NAMES[1], analysis::CARDING_NAMES[1], analysis::SMITH_NAMES[smith as usize]]));
    if let Some(d) = a.get(5).and_then(|x| x.parse::<u8>().ok()) {
        let (x, y, pw, ph) = analysis_ui::pane_rect(&g, d);
        win.set_src_x(x as f32);
        win.set_src_y(y as f32);
        win.set_src_w(pw as f32);
        win.set_src_h(ph as f32);
        win.set_caption(format!("Zoom: numpad {d} / F{d}     same key, Esc or numpad Enter = normal view").into());
        win.set_zoomed(true);
    }
    headless::render_png(&adapter, w, h, std::path::Path::new(&a[4])).unwrap();
    biq_core::game::exit_clean(0);
}
use biq_core::models::seat_partner;
