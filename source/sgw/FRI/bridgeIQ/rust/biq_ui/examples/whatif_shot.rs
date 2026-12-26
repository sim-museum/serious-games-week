// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::analysis::board_from_json;
use biq_ui::whatif::{controlled_seats, Line, BIQ};
use biq_ui::whatif_ui::{Args, Wi};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::ComponentHandle;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pos: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let p = &pos[a[2].parse::<usize>().unwrap()];
    let (w, h) = (1400u32, 860u32);
    let adapter = headless::install(w, h);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let (board, contract, _, _) = board_from_json(p);
    let c = contract.unwrap();
    let hands: [Vec<Card>; 4] = std::array::from_fn(|s| Hand::from_pbn(p["hands"]["NESW".chars().nth(s).unwrap().to_string().as_str()].as_str().unwrap()).unwrap().cards);
    let mut rec = board.tricks.clone();
    if let Some(ct) = &board.current_trick {
        if !ct.cards.is_empty() {
            rec.push(ct.clone());
        }
    }
    let n = p["plays"].as_array().unwrap().len();
    let controlled = controlled_seats(Some(&c), &[SOUTH]);
    let line = Line::new(&hands, c, &board.auction, &rec, n, controlled, board.board_number, board.dealer, board.vulnerability, BIQ).unwrap();
    println!("user to play: {}", line.user_to_play());
    let args = Args { hands, contract: c, auction: board.auction.clone(), record: rec.clone(), step: n, controlled, board_number: board.board_number, dealer: board.dealer, vul: board.vulnerability };
    let recorded = rec.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, cd)| (((t.leader as usize + i) % 4) as Seat, *cd))).nth(n);
    ctl.shared.lock().unwrap().wi = Some(Wi { title: format!("Board {}, Open room: your table", board.board_number), line: Some(line), args: Some(args), recorded, ..Default::default() });
    ctl.show();
    headless::render_png(&adapter, w, h, std::path::Path::new(&a[3])).unwrap();
    biq_core::game::exit_clean(0);
}
