// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_ui::{headless, infer, paths, u10, Ctl, MainWindow};
use slint::{ComponentHandle, Model};
use std::path::PathBuf;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn menu_checked(win: &MainWindow, needle: &str) -> Option<bool> {
    let menus = win.get_menus();
    for i in 0..menus.row_count() {
        let m = menus.row_data(i).unwrap();
        for j in 0..m.items.row_count() {
            let e = m.items.row_data(j).unwrap();
            if e.text.contains(needle) {
                return Some(e.checked);
            }
        }
    }
    None
}

fn play_n(g: &mut Game, n: usize) {
    for _ in 0..n {
        let c = g.legal_plays()[0];
        g.play(c, &|_, _, _| 0).expect("legal card");
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/u10_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u10_infer_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    unsafe {
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 9);
    ctl.start();

    check(menu_checked(&win, "Show auction inferences") == Some(false), "the menu entry exists and is unticked (off by default, as PyQt)", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        let env = s.env.clone().unwrap();
        let human = s.human;
        let mut g = Game::new_board(&env, 3).expect("board 3");
        g.seat_person(human, true);
        g.set_contract_direct(Contract { level: 4, suit: HEARTS, doubled: false, redoubled: false, declarer: SOUTH });
        s.game = Some(g);
        s.settings.begin_play(&env);
    }
    ctl.show();
    check(!win.get_inf_w().open && !win.get_inf_e().open, "switch off: no boxes", &mut fails);
    ctl.run_command(u10::C_INFER);
    check(menu_checked(&win, "Show auction inferences") == Some(true), "the menu entry is ticked after the click", &mut fails);
    check(win.get_inf_w().open && win.get_inf_e().open, "switch on, play phase: a box under each side hand", &mut fails);
    println!("W: {:?}  E: {:?}", win.get_inf_w().points, win.get_inf_e().points);
    check(win.get_inf_w().name == "West" && win.get_inf_e().name == "East", "the left box is West's, the right one East's (South at the bottom)", &mut fails);
    check(win.get_inf_w().points.starts_with("Points: ") && win.get_inf_w().s.starts_with('\u{2660}') && win.get_inf_w().c.starts_with('\u{2663}'), "name, points and four suit lines", &mut fails);
    shot("rust_infer_start.png");
    {
        let mut s = ctl.shared.lock().unwrap();
        let g = s.game.as_mut().unwrap();
        play_n(g, 8);
    }
    ctl.show();
    let (w, e) = (win.get_inf_w(), win.get_inf_e());
    println!("after 2 tricks: W {} / {} {} {} {}   E {} / {} {} {} {}", w.points, w.s, w.h, w.d, w.c, e.points, e.s, e.h, e.d, e.c);
    check(w.open && e.open, "the boxes stay while cards are played", &mut fails);
    shot("rust_infer_after_tricks.png");
    {
        let s = ctl.shared.lock().unwrap();
        let b = infer::boxes(&s);
        let t = b[0].as_ref().unwrap();
        check(t.0 == WEST && t.1.points == w.points.as_str() && t.1.suits[0] == w.s.as_str(), "the window shows the pure function's text", &mut fails);
    }
    ctl.run_command(u10::C_INFER);
    check(!win.get_inf_w().open && !win.get_inf_e().open, "switch off again: no boxes", &mut fails);
    ctl.run_command(u10::C_INFER);
    {
        let mut s = ctl.shared.lock().unwrap();
        let env = s.env.clone().unwrap();
        s.human = EAST;
        let mut g = Game::new_board(&env, 3).expect("board 3");
        g.seat_person(EAST, false);
        g.set_contract_direct(Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: WEST });
        s.game = Some(g);
        s.settings.begin_play(&env);
    }
    ctl.show();
    let (l, r) = (win.get_inf_w(), win.get_inf_e());
    println!("East at the bottom: left box {:?}, right box {:?}", l.name, r.name);
    check(l.open && l.name == "South" && r.open && r.name == "North", "East at the bottom: the boxes are South's (left) and North's (right), not 'West' and 'East'", &mut fails);
    shot("rust_infer_east_bottom.png");
    {
        let mut s = ctl.shared.lock().unwrap();
        let env = s.env.clone().unwrap();
        s.human = SOUTH;
        let mut g = Game::new_board(&env, 4).expect("board 4");
        g.seat_person(SOUTH, true);
        s.game = Some(g);
        s.settings.begin_auction(&env);
        let _ = Phase::Bidding;
    }
    ctl.show();
    check(!win.get_inf_w().open && !win.get_inf_e().open, "during the auction there is no box", &mut fails);
    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
