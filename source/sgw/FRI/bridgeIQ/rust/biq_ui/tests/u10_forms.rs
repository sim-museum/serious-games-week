// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::fake_llm::{self, test_config, DEAD_URL};
use biq_ui::forms::{self, Act, Form};
use biq_ui::{headless, paths, u10, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn analysis_calls(stub: &fake_llm::Stub) -> usize {
    let mut n = 0;
    let mut column = false;
    for p in stub.prompts.lock().unwrap().iter() {
        if p.contains("in the voice of a newspaper bridge column") {
            column = true;
        } else if !(column && p.starts_with("Your answer was rejected")) {
            column = false;
            n += 1;
        }
    }
    n
}

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn find(ctl: &Ctl, act: Act) -> i32 {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref().expect("a form is open");
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).unwrap_or_else(|| panic!("no row for {act:?}")) as i32
}

fn labels(win: &MainWindow) -> Vec<String> {
    win.get_fm_rows().iter().map(|r| r.label.to_string()).collect()
}

fn menu_has(win: &MainWindow, needle: &str) -> bool {
    let menus = win.get_menus();
    (0..menus.row_count()).filter_map(|i| menus.row_data(i)).any(|m| (0..m.items.row_count()).filter_map(|j| m.items.row_data(j)).any(|e| e.text.contains(needle)))
}

fn sorted_deck(h: &[Vec<Card>; 4]) -> Vec<(u8, u8)> {
    let mut v: Vec<(u8, u8)> = h.iter().flatten().map(|c| (c.suit, c.rank)).collect();
    v.sort();
    v
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u10_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u10_forms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let cfgdir = tmp.join("config");
    std::fs::create_dir_all(&cfgdir).unwrap();
    let repo_cfg = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ/CONFIG/B-PREFER.CFG");
    let text = std::fs::read_to_string(&repo_cfg).expect("repo B-PREFER.CFG");
    std::fs::write(cfgdir.join("B-PREFER.CFG"), text.replace("preference.claude_code_enabled = 0", "preference.claude_code_enabled = 1")).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_CONFIG_DIR", &cfgdir);
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_LLM", "local");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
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
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.start();

    let vs = u10::variations();
    check(vs.len() == 15, "15 variations (6 swaps, 6 suit exchanges, 3 turns)", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().expect("a deal");
        let deck = sorted_deck(&g.original);
        let mut all_ok = true;
        for (k, _) in &vs {
            let h = u10::apply_variation(&g.original, k).expect("applies");
            all_ok &= sorted_deck(&h) == deck && h.iter().all(|x| x.len() == 13);
        }
        check(all_ok, "every variation keeps the 52 cards, 13 to a hand", &mut fails);
        let mut h = g.original.clone();
        for _ in 0..4 {
            h = u10::apply_variation(&h, "rotate 90").unwrap();
        }
        check(h == g.original, "four turns of 90 degrees give the deal back", &mut fails);
        let sw = u10::apply_variation(&g.original, "swap NS").unwrap();
        check(sw[0] == g.original[2] && sw[2] == g.original[0] && sw[1] == g.original[1], "swap NS exchanges North and South only", &mut fails);
        let r = u10::apply_variation(&g.original, "rotate 90").unwrap();
        check(r[1] == g.original[0] && r[0] == g.original[3], "rotate 90: North's hand goes to East", &mut fails);
        let su = u10::apply_variation(&g.original, "suits SH").unwrap();
        let spades_before: Vec<u8> = g.original[0].iter().filter(|c| c.suit == SPADES).map(|c| c.rank).collect();
        let hearts_after: Vec<u8> = su[0].iter().filter(|c| c.suit == HEARTS).map(|c| c.rank).collect();
        check(spades_before == hearts_after, "suits SH: North's spades become hearts", &mut fails);
        check(u10::apply_variation(&g.original, "swap NN").is_err() && u10::apply_variation(&g.original, "bogus").is_err() && u10::apply_variation(&g.original, "rotate 45").is_err(), "an unknown key is an error (PyQt: ValueError)", &mut fails);
    }

    check(menu_has(&win, "Variations") && menu_has(&win, "Lesson deck") && menu_has(&win, "Bidding Systems") && menu_has(&win, "Hand Log") && menu_has(&win, "Show auction inferences"), "the menus list the five new commands", &mut fails);
    let (num, dealer, vul, orig) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (g.board.board_number, g.board.dealer, g.board.vulnerability, g.original.clone())
    };
    ctl.run_command(u10::C_VARIATIONS);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Variations", "Deal > Variations opens", &mut fails);
    shot("rust_variations.png");
    let want = vs.iter().position(|v| v.0 == "swap NS").unwrap();
    win.invoke_fm_toggled(find(&ctl, Act::U10(0, want)));
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "OK closes the page", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.board.board_number == num && g.board.dealer == dealer && g.board.vulnerability == vul, "same board number, dealer and vulnerability", &mut fails);
        check(g.original[0] == orig[2] && g.original[2] == orig[0], "the deal is the original with North and South swapped", &mut fails);
        check(g.board.auction.is_empty() && g.phase == Phase::Bidding, "the auction starts again", &mut fails);
        check(s.note.hint.starts_with("Variation applied (swap NS)") && s.note.hint.contains("replay this hand and compare to the original"), &format!("hint line: {}", s.note.hint), &mut fails);
    }

    ctl.run_command(u10::C_SYSTEMS);
    check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("Bidding Systems"), "Bidding > Bidding Systems opens", &mut fails);
    let l = labels(&win);
    check(l.iter().any(|x| x == "Precision - Modern Precision") && l.iter().any(|x| x.starts_with("SAYC")), "the list has the long names (Precision - Modern Precision)", &mut fails);
    check(l.iter().any(|x| x.starts_with("\u{2022} 1NT: 15-17 HCP")) || l.iter().any(|x| x.starts_with("\u{2022} 1NT: ")), "the description shows the 1NT range", &mut fails);
    shot("rust_systems.png");
    let cat = { let s = ctl.shared.lock().unwrap(); u10::catalog(s.env.as_ref().unwrap()) };
    let pi = cat.iter().position(|e| e.key == "Precision90M").unwrap();
    win.invoke_fm_toggled(find(&ctl, Act::U10(1, pi)));
    let l = labels(&win);
    check(l.iter().any(|x| x.contains("Strong opening: 1C")), "choosing Precision shows its strong opening (1C)", &mut fails);
    shot("rust_systems_precision.png");
    let same_row = find(&ctl, Act::U10(3, 0));
    check(win.get_fm_rows().row_data(same_row as usize).map(|r| r.on).unwrap_or(false), "'Use same system for both pairs' is ticked when the pairs agree", &mut fails);
    win.invoke_fm_toggled(same_row);
    let ai = cat.iter().position(|e| e.key == "StandardAcol").unwrap();
    win.invoke_fm_picked(find(&ctl, Act::U10(2, 1)), ai as i32);
    win.invoke_fm_btn(1);
    check(win.get_fm_open(), "Apply keeps the page open", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let (ns, ew) = s.settings.side_names();
        check(ns == "Precision90M" && ew == "StandardAcol", &format!("N/S {ns}, E/W {ew}"), &mut fails);
    }
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "OK closes", &mut fails);

    ctl.run_command(u10::C_HANDLOG);
    check(!win.get_fm_open() && ctl.shared.lock().unwrap().note.status.starts_with("No hand analysis yet"), "no analysis yet: PyQt's status text", &mut fails);
    win.invoke_autoplay();
    for attempt in 0..8 {
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.after.dd.is_some() && s.after.steps.is_some()
        });
        check(ok, "the board finished and the double-dummy data came", &mut fails);
        let has_contract = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
        if !ok || has_contract || attempt == 7 {
            break;
        }
        ctl.new_deal();
        win.invoke_autoplay();
    }
    let g = ctl.shared.lock().unwrap().game.clone().unwrap();
    let dealer = g.board.dealer;
    let first = bid_str(&g.board.auction[0]);
    let answer = serde_json::json!({
        "key_points": [{"room": "open", "who": seat_to_char(dealer).to_string(), "when": "call #1",
            "action": format!("{} bid {}", seat_to_char(dealer), first), "better": "the same call",
            "cost": "no measurable cost", "why": "the hand fits the system's opening"}],
        "takeaway": "Count your points and shape before the first call."})
    .to_string();
    let stub = fake_llm::serve(vec![answer.clone(), answer.clone()], 0);
    ctl.set_ai_config(test_config(&stub.base_url));
    ctl.ai_analysis();
    let w3 = win.as_weak();
    let _ = w3;
    let shown = wait_until(Duration::from_secs(30), || biq_ui::toolwin::is_open(biq_ui::toolwin::ANALYSIS));
    check(shown, "the analysis came (stub model, in its own window)", &mut fails);
    biq_ui::toolwin::close_all();
    check(ctl.shared.lock().unwrap().fm.u.log.len() == 1, "the analysis went into the hand log", &mut fails);
    ctl.run_command(u10::C_HANDLOG);
    check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("Hand Log"), "View > Hand Log opens", &mut fails);
    let l = labels(&win);
    check(l.iter().any(|x| x.starts_with(&format!("Board {}  (deal ", g.board.board_number))) && l.iter().any(|x| x.contains("Takeaway: Count your points")), "it lists the board and shows the analysis text", &mut fails);
    check(analysis_calls(&stub) == 1, "opening the log asked the model nothing", &mut fails);
    shot("rust_handlog.png");
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "Close closes", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        let e = s.fm.u.log[0].clone();
        s.fm.u.remember(e.clone());
        check(s.fm.u.log.len() == 1, "the same board and deal replaces its entry", &mut fails);
        let mut other = e.clone();
        other.deal_id = format!("{}x", e.deal_id);
        s.fm.u.remember(other);
        check(s.fm.u.log.len() == 2, "the same board number with other cards is a second entry (PyQt matched on the number alone)", &mut fails);
    }
    let _ = Form::U10(u10::Page::HandLog { sel: 0 });
    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn bid_str(b: &Bid) -> String {
    biq_core::game::bid_to_str(b)
}
