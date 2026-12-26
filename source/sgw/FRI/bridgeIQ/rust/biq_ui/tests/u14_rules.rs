// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bid_descriptions::{describe_bid, describe_bid_base};
use biq_core::game::{self, Actor};
use biq_core::models::*;
use biq_ui::forms::{self, Act, Form};
use biq_ui::u14::Page;
use biq_ui::{headless, hover, paths, view, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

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

fn edit(win: &MainWindow, ctl: &Ctl, act: Act, bx: i32, text: &str) {
    win.invoke_fm_edited(find(ctl, act) * 10 + bx, text.into());
}

fn rules_page(ctl: &Ctl) -> (usize, Vec<String>, String, &'static str) {
    let s = ctl.shared.lock().unwrap();
    match s.fm.active.as_ref() {
        Some(Form::U14(Page::Rules(e))) => (e.system, e.keys.clone(), e.form.name.clone(), e.origin),
        _ => panic!("the editor is not open"),
    }
}

fn main() {
    let _home = biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u14_shots"));
    std::fs::create_dir_all(&out).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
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
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.start();
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.shared.lock().unwrap().game.as_ref().map(|g| matches!(g.actor(), Actor::Human(_))).unwrap_or(false));
    }
    ctl.prefs_change(&[("ns_system", "SAYC".into()), ("ew_system", "SAYC".into())]);
    let (env, settings) = {
        let s = ctl.shared.lock().unwrap();
        (s.env.clone().unwrap(), s.settings.clone())
    };
    let sayc = biq_core::bidding_systems::get_system(&env.sys_dir, "SAYC");
    let one_c = game::level_bid(1, CLUBS);
    let one_nt = game::level_bid(1, NOTRUMP);
    let two_c = game::level_bid(2, CLUBS);
    let base_1c = describe_bid_base(&one_c, &[], NORTH, NORTH, &sayc);
    check(describe_bid(&one_c, &[], NORTH, NORTH, &sayc) == base_1c, "with no edit a call is explained by the system", &mut fails);

    ctl.run_command(biq_ui::u14::C_RULES);
    check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("Bid meanings: "), &format!("the editor opens ({})", win.get_fm_title()), &mut fails);
    let menus = win.get_menus();
    check(
        (0..slint::Model::row_count(&menus)).filter_map(|i| slint::Model::row_data(&menus, i)).any(|m| (0..slint::Model::row_count(&m.items)).filter_map(|j| slint::Model::row_data(&m.items, j)).any(|e| e.text.contains("Bid meanings"))),
        "the Bidding menu lists Bid meanings",
        &mut fails,
    );
    let (sys, keys, _, origin) = rules_page(&ctl);
    check(keys.contains(&"1C".to_string()) && keys.contains(&"2C over 1NT".to_string()) && keys.last().map(|k| k.starts_with("(a new")).unwrap_or(false), &format!("the shipped SAYC calls are listed ({} entries)", keys.len()), &mut fails);
    check(origin == "shipped", "the first call's text comes from the shipped catalogue", &mut fails);
    let _ = sys;
    shot("rust_rules_shipped.png");

    let i1c = keys.iter().position(|k| k == "1C").unwrap();
    win.invoke_fm_picked(find(&ctl, Act::U14(21, 0)), i1c as i32);
    let (_, _, name, origin) = rules_page(&ctl);
    check(name == "natural minor" && origin == "shipped", "1C shows the shipped name \"natural minor\"", &mut fails);
    edit(&win, &ctl, Act::U14(23, 0), 0, "my club opening");
    edit(&win, &ctl, Act::U14(25, 0), 0, "13");
    edit(&win, &ctl, Act::U14(25, 0), 1, "17");
    edit(&win, &ctl, Act::U14(31, 0), 0, "HP >= 13 & C >= 3 ; HP <= 17");
    win.invoke_fm_toggled(find(&ctl, Act::U14(24, 1)));
    shot("rust_rules_edited.png");
    edit(&win, &ctl, Act::U14(31, 0), 0, "HP >=");
    win.invoke_fm_toggled(find(&ctl, Act::U14(32, 0)));
    check(win.get_fm_note().as_str().contains("syntax error"), &format!("a rule that does not parse is refused ({})", win.get_fm_note()), &mut fails);
    edit(&win, &ctl, Act::U14(31, 0), 0, "HP >= 13 & C >= 3 ; HP <= 17");
    win.invoke_fm_toggled(find(&ctl, Act::U14(32, 0)));
    check(win.get_fm_note().as_str().contains("saved for SAYC"), &format!("Save works ({})", win.get_fm_note()), &mut fails);
    let file = paths::player_dir().join("BIDRULE").join("SAYC.json");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    check(text.contains("\"my club opening\"") && text.contains("\"hp_min\": 13") && text.contains("\"suit_S\"") && text.contains("is_forcing\": true"), &format!("the JSON is in {} in PyQt's shape", file.display()), &mut fails);
    shot("rust_rules_saved.png");

    let d = describe_bid(&one_c, &[], NORTH, NORTH, &sayc);
    check(d.help == "my club opening (forcing)" && d.points == "13-17", &format!("describe_bid gives the player's words ({:?})", d), &mut fails);
    check(describe_bid(&game::level_bid(1, DIAMONDS), &[], NORTH, NORTH, &sayc) == describe_bid_base(&game::level_bid(1, DIAMONDS), &[], NORTH, NORTH, &sayc), "a call that was not edited keeps the system's meaning", &mut fails);
    let precision = biq_core::bidding_systems::get_system(&env.sys_dir, "Precision90M");
    check(describe_bid(&one_c, &[], NORTH, NORTH, &precision) == describe_bid_base(&one_c, &[], NORTH, NORTH, &precision), "another system's 1C is untouched", &mut fails);
    let tips = hover::tips_of(&[one_c.clone(), game::pass()], NORTH, &env, &settings, true, true, true);
    check(tips[0].contains("my club opening (forcing)") && tips[0].contains("13-17"), &format!("the auction's hover tip says it ({:?})", tips[0]), &mut fails);
    check(!tips[1].contains("my club"), "the next call's tip does not", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let mut g = s.game.clone().unwrap();
        g.board.auction = vec![one_c.clone()];
        let rows = view::history_rows(&g, &env, &s.settings);
        check(rows.iter().any(|r| r.help.contains("my club opening")), "the bidding panel's history row says it", &mut fails);
    }
    let aucs = [one_nt.clone(), game::pass()];
    let before = describe_bid(&two_c, &aucs, SOUTH, NORTH, &sayc);
    check(before == describe_bid_base(&two_c, &aucs, SOUTH, NORTH, &sayc), "2C over 1NT: the system's meaning before the edit", &mut fails);
    win.invoke_fm_picked(find(&ctl, Act::U14(21, 0)), keys.iter().position(|k| k == "2C over 1NT").unwrap() as i32);
    edit(&win, &ctl, Act::U14(23, 0), 0, "ask for a major");
    win.invoke_fm_toggled(find(&ctl, Act::U14(32, 0)));
    println!("note after the 2C save: {}", win.get_fm_note());
    let after = describe_bid(&two_c, &aucs, SOUTH, NORTH, &sayc);
    check(after.help.starts_with("ask for a major"), &format!("2C over 1NT is explained by the edit ({:?})", after.help), &mut fails);
    let as_overcall = describe_bid(&two_c, &[game::level_bid(1, HEARTS)], SOUTH, NORTH, &sayc);
    check(as_overcall == describe_bid_base(&two_c, &[game::level_bid(1, HEARTS)], SOUTH, NORTH, &sayc), "a 2C that is not over 1NT is not touched", &mut fails);

    win.invoke_fm_btn(2);
    biq_core::bid_descriptions::set_overrides(Default::default());
    check(describe_bid(&one_c, &[], NORTH, NORTH, &sayc) == base_1c, "(overrides cleared for the restart test)", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.fm.u14.loaded = false;
        s.fm.u14.rules.clear();
        s.u14_ensure_loaded();
    }
    check(describe_bid(&one_c, &[], NORTH, NORTH, &sayc).help == "my club opening (forcing)", "the edit is read back from the player's folder", &mut fails);

    ctl.run_command(biq_ui::u14::C_RULES);
    let (_, keys2, _, _) = rules_page(&ctl);
    win.invoke_fm_picked(find(&ctl, Act::U14(21, 0)), keys2.iter().position(|k| k == "1C").unwrap() as i32);
    let (_, _, name, origin) = rules_page(&ctl);
    check(name == "my club opening" && origin == "yours", "the editor shows the player's edit first", &mut fails);
    win.invoke_fm_toggled(find(&ctl, Act::U14(32, 1)));
    check(describe_bid(&one_c, &[], NORTH, NORTH, &sayc) == base_1c, "Remove my edit gives the system's meaning back", &mut fails);
    let (_, _, name, origin) = rules_page(&ctl);
    check(name == "natural minor" && origin == "shipped", "and the shipped text is shown again", &mut fails);

    let hand = Hand::from_pbn("AKQ.KJ4.T92.A873").unwrap();
    let call_without = game::computer_call(&env, &settings, &{ let mut b = ctl.shared.lock().unwrap().game.as_ref().unwrap().board.clone(); b.hands[NORTH as usize] = Some(hand.clone()); b.auction.clear(); b.dealer = NORTH; b }, NORTH);
    ctl.run_command(biq_ui::u14::C_RULES);
    let (_, keys3, _, _) = rules_page(&ctl);
    win.invoke_fm_picked(find(&ctl, Act::U14(21, 0)), keys3.iter().position(|k| k == "1NT").unwrap() as i32);
    edit(&win, &ctl, Act::U14(23, 0), 0, "a weak notrump");
    edit(&win, &ctl, Act::U14(25, 0), 0, "1");
    edit(&win, &ctl, Act::U14(25, 0), 1, "5");
    win.invoke_fm_toggled(find(&ctl, Act::U14(32, 0)));
    let call_with = game::computer_call(&env, &settings, &{ let mut b = ctl.shared.lock().unwrap().game.as_ref().unwrap().board.clone(); b.hands[NORTH as usize] = Some(hand.clone()); b.auction.clear(); b.dealer = NORTH; b }, NORTH);
    check(call_without.0 == call_with.0, &format!("the bidder's call is the same with an absurd edit of 1NT ({} v {})", game::bid_to_str(&call_without.0), game::bid_to_str(&call_with.0)), &mut fails);

    if fails.is_empty() {
        println!("all ok");
        game::exit_clean(0);
    } else {
        println!("{} FAILED: {:?}", fails.len(), fails);
        game::exit_clean(1);
    }
}
