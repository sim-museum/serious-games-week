// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::analysis::{self, board_from_json, Input};
use biq_ui::{analysis_ui, headless, paths, Ctl, MainWindow};
use serde_json::Value;
use slint::platform::Key;
use slint::{ComponentHandle, Model};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn hand_text(h: &analysis::HandDoc) -> Value {
    serde_json::json!({
        "title": analysis::strip(&h.title),
        "shape": analysis::spans_text(&h.shape),
        "rows": h.rows.iter().map(|r| serde_json::json!([analysis::spans_text(&r.known), analysis::spans_text(&r.other), r.trump])).collect::<Vec<_>>(),
    })
}

fn fixture(fails: &mut Vec<String>) {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/analysis_fixture.json")).expect("fixture");
    let pos: Vec<Value> = serde_json::from_str(&text).unwrap();
    let mut n = 0;
    let mut bad = 0;
    for p in &pos {
        let (board, contract, decl, vis) = board_from_json(p);
        let c = &p["carding"];
        let (cn, ce, cs) = (c[0].as_str().unwrap(), c[1].as_str().unwrap(), c[2].as_str().unwrap());
        let smith = analysis::SMITH_NAMES.iter().position(|x| *x == cs).unwrap() as u8;
        let biq = analysis::BiqSignals { udca: p["biq"]["udca"].as_bool().unwrap_or(false), signalling: p["biq"]["signalling"].as_bool().unwrap_or(true) };
        for (i, d) in analysis::DETAIL_NAMES.iter().enumerate() {
            let a = analysis::render_with(&Input { board: &board, contract, declarer: Some(decl), dummy: Some(seat_partner(decl)), visible: vis, ns_sys: None, ew_sys: None, detail: i as u8, carding_ns: cn, carding_ew: ce, smith, biq, systems: String::new() }, &analysis::Extra { seed: p["seed"].as_u64(), ..Default::default() });
            let r = &p["ref"][*d];
            let got: Vec<(&str, Value)> = vec![
                ("contract", analysis::pane_text(&a.contract).into()),
                ("plan", analysis::pane_text(&a.plan).into()),
                ("count", analysis::pane_text(&a.count).into()),
                ("coach", analysis::pane_text(&a.coach).into()),
                ("centre", analysis::centre_text(&a.centre).into()),
                ("h0", hand_text(&a.hands[0])),
                ("h1", hand_text(&a.hands[1])),
                ("h2", hand_text(&a.hands[2])),
                ("h3", hand_text(&a.hands[3])),
            ];
            if *d == "Expert" && !r["quiz"].is_null() {
                let bel: Vec<Value> = (0..4).map(|s| analysis::pane_text(&analysis::Pane { title: String::new(), accent: 0, lines: a.beliefs[s].clone() }).into()).collect();
                n += 2;
                if r["beliefs"] != Value::Array(bel.clone()) {
                    bad += 1;
                    println!("  position {} beliefs\n    python {}\n    rust   {}", p["id"], r["beliefs"], Value::Array(bel));
                }
                let qz = biq_ui::quiz::probe_json(&a, &vis, p["qsteps"].as_array().map(|v| v.as_slice()).unwrap_or(&[]));
                let want: Value = serde_json::from_str(&r["quiz"].to_string().replace("biq'sodds", "thecomputer'sodds").replace("biqgave", "thecomputergave")).unwrap();
                if want != qz {
                    bad += 1;
                    println!("  position {} quiz\n    python {}\n    rust   {}", p["id"], want, qz);
                }
            }
            for (k, v) in got {
                n += 1;
                if r[k] != v {
                    bad += 1;
                    println!("  position {} {d} {k}\n    python {}\n    rust   {}", p["id"], r[k], v);
                }
            }
        }
    }
    check(bad == 0, &format!("{n} panes of {} fixed positions (3 detail levels) equal PyQt's TeachingView ({bad} differ)", pos.len()), fails);
}

fn row_text(m: slint::ModelRc<biq_ui::ARow>) -> String {
    analysis::strip(&(0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| (0..r.spans.row_count()).filter_map(|j| r.spans.row_data(j)).map(|s| s.text.to_string()).collect::<String>()).collect::<Vec<_>>().join(" "))
}

fn spans_str(m: slint::ModelRc<biq_ui::ASpan>) -> String {
    analysis::strip(&(0..m.row_count()).filter_map(|j| m.row_data(j)).map(|s| s.text.to_string()).collect::<String>())
}

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn named(k: Key) -> String {
    String::from(char::from(k))
}

fn window_part(fails: Rc<RefCell<Vec<String>>>) {
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let hook = {
        let (win, ctl, fails, adapter, shots) = (win.as_weak(), ctl.clone(), fails.clone(), adapter.clone(), shots.clone());
        move |busy: Rc<Cell<bool>>| {
            let win = win.upgrade().unwrap();
            let mut f = fails.borrow_mut();
            let f = &mut *f;
            let shot = |name: &str| {
                if let Some(d) = &shots {
                    let _ = std::fs::create_dir_all(d);
                    let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("{name}.png")));
                }
            };
            check(!win.get_an_open(), "the table is up first", f);
            check(key(&win, "2", true), "Ctrl+2 is used", f);
            check(win.get_an_open(), "Ctrl+2 opens the analysis view", f);
            let (inp, ns, ew) = {
                let s = ctl.shared.lock().unwrap();
                (analysis_ui::an_input(&s).unwrap(), s.settings.side_names(), (s.an.clone(), (s.pf.extra.carding_ns, s.pf.extra.carding_ew, s.pf.extra.smith_echo)))
            };
            let env = paths::find_env().unwrap();
            let (nsys, esys) = (biq_core::bidding_systems::get_system(&env.sys_dir, &ns.0), biq_core::bidding_systems::get_system(&env.sys_dir, &ns.1));
            let a = analysis::render_with(&Input {
                board: &inp.board, contract: inp.contract, declarer: inp.declarer, dummy: inp.dummy, visible: inp.visible,
                ns_sys: Some(&nsys), ew_sys: Some(&esys), detail: ew.0.detail,
                carding_ns: analysis::CARDING_NAMES[ew.1.0], carding_ew: analysis::CARDING_NAMES[ew.1.1], smith: ew.1.2 as u8,
                biq: analysis::BiqSignals { udca: false, signalling: true }, systems: String::new(),
            }, &analysis::Extra { seed: Some(biq_ui::beliefs::position_seed(&inp.board)), ..Default::default() });
            let d = win.get_an();
            check(row_text(d.contract.rows.clone()) == analysis::pane_text(&a.contract), "the contract pane shows the logic's text", f);
            check(row_text(d.plan.rows.clone()) == analysis::pane_text(&a.plan), "the plan pane shows the logic's text", f);
            check(row_text(d.count.rows.clone()) == analysis::pane_text(&a.count), "the count pane shows the logic's text", f);
            check(row_text(d.coach.rows.clone()) == analysis::pane_text(&a.coach), "the coaching pane shows the logic's text", f);
            let hands_ok = (0..4).all(|s| {
                let h = d.hands.row_data(s).unwrap();
                (0..4).all(|su| spans_str(h.rows.row_data(su).unwrap().known) == analysis::spans_text(&a.hands[s].rows[su].known))
            });
            check(hands_ok, "the four hands show the logic's cards", f);
            let ntitle = d.hands.row_data(0).unwrap().title.to_string();
            check(ntitle.starts_with("North"), "North's title reads North", f);
            let held: usize = (0..4).filter(|s| inp.visible[*s]).count();
            check(held >= 2, &format!("at least two hands are face up mid-play ({held})"), f);
            shot("u8b_rust_analysis_midplay");

            {
                let ex = win.get_an_extra();
                let mask = win.get_an_belief_mask();
                let hidden: Vec<usize> = (0..4).filter(|s| !inp.visible[*s]).collect();
                check(!hidden.is_empty() && hidden.iter().all(|s| mask & (1 << s) != 0 && ex.bel.row_data(*s) == Some(true)), &format!("the hidden hands have a Beliefs page ({} hidden)", hidden.len()), f);
                let g = analysis_ui::geo(&win);
                for s in &hidden {
                    let digit = [8u8, 6, 2, 4][*s];
                    key(&win, &digit.to_string(), false);
                    let (x, y, w, h) = analysis_ui::zoom_rect(&g, digit);
                    let ok = (win.get_src_x() as i32 - x).abs() <= 1 && (win.get_src_y() as i32 - y).abs() <= 1 && (win.get_src_w() as i32 - w).abs() <= 1 && (win.get_src_h() as i32 - h).abs() <= 1;
                    check(win.get_zoomed() && ok && h == analysis_ui::pane_rect(&g, digit).3, &format!("magnifying hidden hand {s} shows exactly its own pane ({x},{y} {w}x{h}; got {},{} {}x{})", win.get_src_x(), win.get_src_y(), win.get_src_w(), win.get_src_h()), f);
                    key(&win, "b", false);
                    let (bx, by, bw, bh) = analysis_ui::beliefs_rect(&g, *s);
                    let bok = (win.get_src_x() as i32 - bx).abs() <= 1 && (win.get_src_y() as i32 - by).abs() <= 1 && (win.get_src_w() as i32 - bw).abs() <= 1 && (win.get_src_h() as i32 - bh).abs() <= 1;
                    check(win.get_zoomed() && bok && win.get_an_belief_force() == *s as i32, &format!("B on hidden hand {s} shows its Beliefs page alone ({bx},{by} {bw}x{bh})"), f);
                    let txt = row_text(ex.beliefs.row_data(*s).unwrap().rows);
                    check(txt.contains("sampledlayouts") && txt.contains("cards:"), "the page holds the card odds and the sample count", f);
                    check(analysis::strip(&txt) == analysis::pane_text(&analysis::Pane { title: String::new(), accent: 0, lines: a.beliefs[*s].clone() }), "the page shows the logic's text", f);
                    key(&win, &digit.to_string(), false);
                    win.set_an_belief_force(*s as i32);
                    shot(&format!("u8c_rust_beliefs_{}", ["north", "east", "south", "west"][*s]));
                    win.set_an_belief_force(-1);
                    check(!win.get_zoomed() && win.get_an_belief_force() == -1, "the same key returns", f);
                }
                let seen: Vec<usize> = (0..4).filter(|s| inp.visible[*s]).collect();
                check(seen.iter().all(|s| mask & (1 << s) == 0), "a seen hand has no Beliefs page to zoom into", f);
                check(!win.get_an_extra().quiz_on, "the quiz is off at first", f);
                ctl.an_quiz(0);
                let ex = win.get_an_extra();
                check(ex.quiz_on && ex.quiz_open && ex.quiz_q.starts_with("Where is the "), &format!("Quiz on: a question is asked ({})", ex.quiz_q), f);
                check(ex.quiz_a.len() > 0 && ex.quiz_b.len() > 0 && ex.quiz_a != ex.quiz_b, "two seat buttons", f);
                shot("u8c_rust_quiz_question");
                let bno = inp.board.board_number;
                let before = ctl.shared.lock().unwrap().an.detail;
                let _ = (bno, before);
                ctl.an_quiz(1);
                let ex = win.get_an_extra();
                check(!ex.quiz_open && ex.quiz_q.starts_with("You said ") && ex.quiz_q.contains("scored after the hand"), &format!("an answer is taken and scored after the hand ({})", ex.quiz_q), f);
                shot("u8c_rust_quiz_answered");
                ctl.an_quiz(0);
                check(!win.get_an_extra().quiz_on, "Quiz off again", f);
            }

            let g = analysis_ui::geo(&win);
            for (k, digit) in [("7", 7u8), ("8", 8), ("9", 9), ("4", 4), ("5", 5), ("6", 6), ("1", 1), ("2", 2), ("3", 3)] {
                check(key(&win, k, false) && win.get_zoomed(), &format!("numpad {k} magnifies a pane"), f);
                let (x, y, w, h) = analysis_ui::zoom_rect(&g, digit);
                let ok = (win.get_src_x() as i32 - x).abs() <= 1 && (win.get_src_y() as i32 - y).abs() <= 1 && (win.get_src_w() as i32 - w).abs() <= 1 && (win.get_src_h() as i32 - h).abs() <= 1;
                check(ok, &format!("numpad {k} shows exactly pane {digit}'s rectangle ({x},{y} {w}x{h}; got {},{} {}x{})", win.get_src_x(), win.get_src_y(), win.get_src_w(), win.get_src_h()), f);
                if digit == 8 {
                    shot("u8b_rust_analysis_zoom_north");
                }
                if digit == 3 {
                    shot("u8b_rust_analysis_zoom_coaching");
                }
                key(&win, k, false);
                check(!win.get_zoomed(), &format!("numpad {k} again returns"), f);
            }
            key(&win, "7", false);
            key(&win, &named(Key::F8), false);
            check(win.get_zoomed() && (win.get_src_x() as i32 - analysis_ui::pane_rect(&g, 8).0).abs() <= 1, "F8 switches a magnified pane to pane 8", f);
            key(&win, &named(Key::Escape), false);
            check(!win.get_zoomed(), "Esc returns", f);
            key(&win, &named(Key::F1), false);
            check(win.get_zoomed(), "F1 magnifies the count pane", f);
            key(&win, "\n", false);
            check(!win.get_zoomed(), "numpad Enter returns", f);

            key(&win, "0", false);
            check(!win.get_an_open(), "numpad 0 flips analysis to the table", f);
            key(&win, &named(Key::F10), false);
            check(win.get_an_open(), "F10 flips the table to the analysis", f);
            key(&win, "7", false);
            key(&win, "0", false);
            check(!win.get_an_open() && win.get_zoomed(), "a magnified pane follows the flip (the table's pane 7)", f);
            key(&win, &named(Key::Escape), false);
            key(&win, "1", true);
            check(!win.get_an_open(), "Ctrl+1 is the table", f);
            key(&win, "2", true);

            check(ctl.an_pad(&win, "right") && win.get_an_frame() == 6, "pad right moves the frame from the middle to pane 6", f);
            check(ctl.an_pad(&win, "up") && win.get_an_frame() == 9, "pad up moves it to pane 9", f);
            check(ctl.an_pad(&win, "a") && win.get_zoomed(), "pad A magnifies the framed pane", f);
            check(ctl.an_pad(&win, "b") && !win.get_zoomed() && win.get_an_open(), "pad B goes back from the magnified pane", f);
            check(ctl.an_pad(&win, "b") && !win.get_an_open(), "pad B again returns to the table", f);
            ctl.an_show(true);

            let before = win.get_an().detail.to_string();
            ctl.an_step(0);
            let after = win.get_an().detail.to_string();
            check(before != after, &format!("the Detail button steps ({before} -> {after})"), f);
            ctl.an_step(1);
            let saved = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
            check(saved.contains("[analysis]") && saved.contains(&format!("detail = \"{after}\"")), "the choices are saved in bridge.toml", f);
            let reread = analysis_ui::An::new();
            check(reread.detail == ctl.shared.lock().unwrap().an.detail, "a new run reads the detail back", f);
            check(ctl.shared.lock().unwrap().pf.extra.carding_ns == 1 && saved.contains("[prefs]") && saved.contains("carding_ns = \"Standard\""), "the header's N/S carding step is Preferences' carding_ns (saved in [prefs])", f);
            check(!biq_ui::prefs::read_block(&saved, "analysis").unwrap_or_default().contains("carding"), "the [analysis] table keeps no copy of the carding", f);
            let rows = biq_ui::prefs::rows(&ctl.shared.lock().unwrap());
            check(rows.iter().any(|r| r.label.as_str() == "North-South carding" && r.index == 1), "the Preferences page shows the header's choice at once", f);
            ctl.prefs_change(&[("carding_ew", "Upside-down".to_string()), ("smith_echo", "Reverse".to_string())]);
            let d = win.get_an();
            check(d.ew.as_str() == "Upside-down" && d.smith.as_str() == "Reverse", &format!("a change in Preferences shows in the header at once ({} / {})", d.ew, d.smith), f);
            let saved2 = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
            check(saved2.matches("[prefs]").count() == 1 && saved2.matches("[analysis]").count() == 1, "one table of each kind in bridge.toml (one writer)", f);
            ctl.prefs_change(&[("carding_ew", String::new()), ("smith_echo", "Off".to_string())]);
            ctl.an_step(0);
            ctl.an_step(0);
            ctl.an_step(1);
            ctl.an_step(1);
            ctl.an_step(1);
            ctl.an_step(1);
            ctl.an_show(false);
            busy.set(false);
        }
    };
    let _ = headless::play_board_hooked(&win, &ctl, adapter.clone(), size, None, Duration::from_secs(600), false, Some(Rc::new(hook)));
}

fn main() {
    biq_ui::testenv::isolate();
    let home = std::env::temp_dir().join(format!("biq_analysis_home_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let fails = Rc::new(RefCell::new(vec![]));
    fixture(&mut fails.borrow_mut());
    window_part(fails.clone());
    let n = fails.borrow().len();
    println!("{}", if n == 0 { "analysis_view: all ok".to_string() } else { format!("analysis_view: {n} FAIL") });
    let _ = std::fs::remove_dir_all(&home);
    biq_core::game::exit_clean(if n == 0 { 0 } else { 1 });
}
