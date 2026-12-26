// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::forms::{self, Act};
use biq_ui::lessondeck::{self, decks_for, make_deck, DeckPage};
use biq_ui::{headless, paths, u10, Ctl, MainWindow};
use slint::{ComponentHandle, Model};
use std::path::PathBuf;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn find(ctl: &Ctl, act: Act) -> i32 {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref().expect("a form is open");
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).unwrap_or_else(|| panic!("no row for {act:?}")) as i32
}

fn hcp(h: &[Card]) -> i64 {
    h.iter().map(|c| if c.rank < 4 { 4 - c.rank as i64 } else { 0 }).sum()
}

fn lens(h: &[Card]) -> [i64; 4] {
    let mut l = [0i64; 4];
    for c in h {
        l[c.suit as usize] += 1;
    }
    l
}

fn fits_wk2_resp(h: &[Vec<Card>; 4]) -> bool {
    let (n, s) = (&h[0], &h[2]);
    let l = lens(n);
    let weak_two = [2usize, 1, 0].iter().any(|&su| l[su] == 6 && [0usize, 1].iter().filter(|&&o| o != su).all(|&o| l[o] <= 3));
    weak_two && (6..=10).contains(&hcp(n)) && (15..=21).contains(&hcp(s))
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/u10_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u10_deck_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    unsafe {
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_TOOLS_DIR", tmp.join("no_tools"));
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
    let ctl = Ctl::new(&win, paths::find_env(), 11);
    ctl.start();

    let sayc = decks_for("SAYC", false);
    let acol = decks_for("StandardAcol", false);
    let acol_legacy = decks_for("StandardAcol", true);
    check(sayc.iter().all(|(k, _)| !k.starts_with("p1c") && !k.starts_with("acol_") && !k.starts_with("s2_")), "SAYC: no Precision and no Acol situations", &mut fails);
    check(acol.iter().any(|(k, _)| *k == "acol_1s_10") && !acol_legacy.iter().any(|(k, _)| *k == "acol_1s_10"), "StandardAcol: the Acol situations PyQt's 'starts with Acol' test dropped are offered", &mut fails);
    check(decks_for("Precision90M", false).iter().any(|(k, _)| *k == "p1c_pos"), "Precision90M: its strong-club situations", &mut fails);
    println!("situations: SAYC {}, StandardAcol {} (PyQt: {}), all {}", sayc.len(), acol.len(), acol_legacy.len(), lessondeck::families().len());
    check(lessondeck::families().len() == 53, "53 situations in all", &mut fails);
    check(DeckPage { system: "SAYC".into(), sel: 0, count: "80".into(), note: String::new() }.n() == 50 && DeckPage { system: "SAYC".into(), sel: 0, count: "0".into(), note: String::new() }.n() == 1 && DeckPage { system: "SAYC".into(), sel: 0, count: "x".into(), note: String::new() }.n() == 10, "the number of deals is clamped to 1..50 (10 when not a number)", &mut fails);
    let a = make_deck("wk2_resp", 5, 42).unwrap();
    let b = make_deck("wk2_resp", 5, 42).unwrap();
    check(a.iter().zip(b.iter()).all(|(x, y)| x.hands == y.hands && x.dealer == y.dealer) && a.len() == 5 && a.iter().enumerate().all(|(i, x)| x.board_number == i as i64 + 1), "the same seed deals the same deck, board numbers 1..5", &mut fails);

    ctl.set_system(0, "SAYC");
    ctl.set_system(1, "SAYC");
    ctl.run_command(u10::C_DECK);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Lesson deck", "Deal > Lesson deck opens", &mut fails);
    check(win.get_fm_rows().row_count() == sayc.len() + 1, "one radio row per situation of the system, and the Number-of-deals box", &mut fails);
    shot("rust_deck.png");
    win.invoke_fm_btn(0);
    check(!win.get_fm_open() && ctl.shared.lock().unwrap().fm.u.queue.is_empty(), "Cancel deals nothing", &mut fails);
    ctl.run_command(u10::C_DECK);
    let idx = sayc.iter().position(|(k, _)| *k == "wk2_resp").unwrap();
    win.invoke_fm_toggled(find(&ctl, Act::U10(5, idx)));
    win.invoke_fm_edited(find(&ctl, Act::U10(6, 0)) * 10, "5".into());
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "OK closes the page", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.fm.u.queue.len() == 4, "five deals queued, the first dealt", &mut fails);
        let g = s.game.as_ref().unwrap();
        check(fits_wk2_resp(&g.original) && g.board.board_number == 1, "deal 1 is a weak two opposite South's slam values", &mut fails);
        check(s.note.hint.starts_with("Lesson deck deal 1/5") && s.note.hint.contains("deals"), &format!("hint: {}", s.note.hint), &mut fails);
    }
    shot("rust_deck_deal.png");
    for k in 2..=5 {
        ctl.new_deal();
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(fits_wk2_resp(&g.original) && g.board.board_number == k, &format!("Next deal: deal {k} of the deck fits the situation (board {})", g.board.board_number), &mut fails);
        check(s.note.hint.starts_with(&format!("Lesson deck deal {k}/5")), &format!("hint: {}", s.note.hint), &mut fails);
    }
    ctl.new_deal();
    {
        let s = ctl.shared.lock().unwrap();
        check(s.fm.u.queue.is_empty() && s.game.is_some() && !s.note.hint.starts_with("Lesson deck"), "after the deck, Next deal is a random deal again", &mut fails);
    }
    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
