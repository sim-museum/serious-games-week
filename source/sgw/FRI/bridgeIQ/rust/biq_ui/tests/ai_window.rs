// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_core::models::*;
use biq_ui::fake_llm::{self, test_config, DEAD_URL};
use biq_ui::{headless, paths, Ctl, MainWindow};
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
    if ok {
        println!("ok   {what}");
    } else {
        println!("FAIL {what}");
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

fn menu_has(win: &MainWindow, needle: &str) -> bool {
    let menus = win.get_menus();
    (0..menus.row_count()).filter_map(|i| menus.row_data(i)).any(|m| (0..m.items.row_count()).filter_map(|j| m.items.row_data(j)).any(|e| e.text.contains(needle)))
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1280u32, 800u32);
    let out = biq_ui::testenv::real_home().join("sgw/out/u4_shots");
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_ai_window_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let cfgdir = tmp.join("config");
    std::fs::create_dir_all(&cfgdir).unwrap();
    let repo_cfg = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ/CONFIG/B-PREFER.CFG");
    let text = std::fs::read_to_string(&repo_cfg).expect("repo B-PREFER.CFG");
    assert!(text.contains("preference.claude_code_enabled = 0"));
    std::fs::write(cfgdir.join("B-PREFER.CFG"), text.replace("preference.claude_code_enabled = 0", "preference.claude_code_enabled = 1")).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_CONFIG_DIR", &cfgdir);
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    unsafe { std::env::set_var("SGW_LLM", "none") };
    {
        let w0 = MainWindow::new().expect("window 0");
        w0.show().expect("show");
        let c0 = Ctl::new(&w0, paths::find_env(), 3);
        {
            let s = c0.shared.lock().unwrap();
            check(!s.settings.ai_analysis && s.ai.is_none(), "suite-wide None: the AI analysis is off whatever B-PREFER.CFG says", &mut fails);
            let rows = biq_ui::prefs::rows(&s);
            let labels: Vec<String> = rows.iter().map(|r| r.label.to_string()).collect();
            check(labels.iter().any(|l| l.starts_with("Language model: None") && l.contains("week menu")), &format!("Preferences shows the choice and where to change it: {labels:?}"), &mut fails);
            check(!labels.iter().any(|l| l.contains("B-PREFER") || l.contains("claude_code")), "no file or developer name in the AI rows", &mut fails);
            check(rows.iter().all(|r| !(r.kind == 2 && r.label.contains("model"))), "no model chooser in Bridge", &mut fails);
        }
        c0.shutdown();
    }
    unsafe { std::env::set_var("SGW_LLM", "local") };
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    check(ctl.shared.lock().unwrap().settings.ai_analysis, "the suite-wide choice Local turns the AI analysis on", &mut fails);
    check(ctl.shared.lock().unwrap().ai_keep.is_none(), "keep-warm is off in the test (IQ_LLM_KEEP_WARM=0)", &mut fails);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };

    ctl.start();
    check(win.get_ai_on() && menu_has(&win, "AI analysis of this board") && menu_has(&win, "Hint (AI"), "preference on: the menu has Hint (AI) and AI analysis, the window shows its buttons", &mut fails);
    {
        ctl.shared.lock().unwrap().settings.ai_analysis = false;
        ctl.show();
        check(!win.get_ai_on() && !menu_has(&win, "AI analysis") && !menu_has(&win, "Hint (AI"), "preference off: the menu items and buttons are gone", &mut fails);
        ctl.ai_analysis();
        ctl.ai_hint();
        check(!win.get_ai_busy() && ctl.shared.lock().unwrap().ai_run.is_none(), "preference off: the commands ask nothing", &mut fails);
        check(win.get_overlay_open() && win.get_overlay_text().starts_with("AI analysis is switched off in the settings."), "preference off: the command says AI analysis is switched off", &mut fails);
        win.invoke_overlay_close();
        ctl.shared.lock().unwrap().settings.ai_analysis = true;
        ctl.show();
    }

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
    let (g, lost) = {
        let s = ctl.shared.lock().unwrap();
        (s.game.clone().unwrap(), s.after.steps.as_ref().map(|st| st.lost.clone()).unwrap_or_default())
    };
    check(g.contract.is_some(), "the board has a contract", &mut fails);
    check(win.get_score_open() && win.get_ai_on(), "the Playing finished dialog is open (with its AI analysis button)", &mut fails);
    check(menu_has(&win, "AI analysis of this board"), "the AI analysis menu item is there at the end of the board", &mut fails);

    let dealer = g.board.dealer;
    let first = bid_str(&g.board.auction[0]);
    let answer = serde_json::json!({
        "key_points": [{"room": "open", "who": seat_to_char(dealer).to_string(), "when": "call #1",
            "action": format!("{} bid {}", seat_to_char(dealer), first), "better": "the same call",
            "cost": "no measurable cost", "why": "the hand fits the system's opening"}],
        "takeaway": "Count your points and shape before the first call."})
    .to_string();
    println!("board {}: {} lost cards, first call {} by {}", g.board.board_number, lost.len(), first, seat_to_char(dealer));

    let stub = fake_llm::serve(vec![answer.clone()], 1500);
    ctl.set_ai_config(test_config(&stub.base_url));
    check(!ctl.shared.lock().unwrap().ai_keep.is_some(), "keep-warm stays off with keep_warm = false", &mut fails);
    ctl.ai_analysis();
    check(win.get_ai_busy(), "AI analysis: the thinking box is up at once", &mut fails);
    let w2 = win.as_weak();
    wait_until(Duration::from_millis(1100), move || false);
    let _ = w2;
    check(win.get_ai_busy() && win.get_ai_busy_text().contains("0:0"), "the box shows the elapsed time", &mut fails);
    println!("  busy text: {:?}", win.get_ai_busy_text());
    shot("u4_thinking.png");
    let w3 = win.as_weak();
    let _ = w3;
    let shown = wait_until(Duration::from_secs(30), || biq_ui::toolwin::is_open(biq_ui::toolwin::ANALYSIS));
    check(shown && !win.get_ai_busy() && !win.get_overlay_open(), "the answer comes: the box goes, the analysis opens in its own window (PO 12-11: not modal)", &mut fails);
    let aw = biq_ui::toolwin::window(biq_ui::toolwin::ANALYSIS).unwrap();
    check(aw.get_heading() == "AI Analysis", "the window is headed AI Analysis", &mut fails);
    let shown_text = aw.get_text().to_string();
    println!("---- dialog text ----\n{shown_text}\n---------------------");
    check(shown_text.contains("1. ") && shown_text.contains("call #1") && shown_text.contains("Takeaway: Count your points"), "the dialog shows the key point and the takeaway", &mut fails);
    check(analysis_calls(&stub) == 1, "one model call for the analysis (the answer passed every check)", &mut fails);
    check(!stub.prompts.lock().unwrap()[0].is_empty() && stub.prompts.lock().unwrap()[0].contains("DOCTYPE: BDL 17.1"), "the model was sent the BDL transcript", &mut fails);
    if let Some(a) = headless::extra_window(0) {
        let _ = headless::render_png(&a, 900, 700, &out.join("u4_analysis_dialog.png"));
    }
    let _ = aw.hide();

    {
        let c4 = ctl.clone();
        let came = wait_until(Duration::from_secs(1500), move || c4.shared.lock().unwrap().rooms.closed.is_some());
        check(came, "the closed room came in", &mut fails);
        let (open_ns, closed_ns) = {
            let s = ctl.shared.lock().unwrap();
            (s.game.as_ref().unwrap().outcome.as_ref().unwrap().ns_score, s.rooms.closed.as_ref().unwrap().ns_score)
        };
        let verdict = biq_core::ai_analysis::room_verdict(open_ns, closed_ns);
        let mut cmp: serde_json::Value = serde_json::from_str(&answer).unwrap();
        cmp["verdict"] = serde_json::json!(verdict);
        let kept = ctl.shared.lock().unwrap().ai.take();
        let t0 = Instant::now();
        ctl.compare_ai();
        check(win.get_overlay_open() && win.get_overlay_text().contains("Language model: ") && win.get_overlay_text().contains("week menu") && !win.get_overlay_text().contains("B-PREFER") && !win.get_ai_busy() && t0.elapsed().as_secs_f64() < 0.5, "AI comparison with no model at all: the suite-wide choice and where to change it, at once", &mut fails);
        win.invoke_overlay_close();
        ctl.shared.lock().unwrap().ai = kept;
        let stub2 = fake_llm::serve(vec![cmp.to_string()], 800);
        ctl.set_ai_config(test_config(&stub2.base_url));
        win.invoke_compare();
        check(win.get_cmp_open(), "Compare is open for the AI comparison", &mut fails);
        win.invoke_cmp_ai();
        check(win.get_ai_busy(), "Compare, AI analysis: the thinking box is up at once", &mut fails);
        let w6 = win.as_weak();
        let _ = w6;
        let shown = wait_until(Duration::from_secs(30), || biq_ui::toolwin::is_open(biq_ui::toolwin::ANALYSIS));
        check(shown && !win.get_ai_busy() && aw.get_heading() == "AI comparison" && !win.get_overlay_open(), "the answer comes in the analysis window, headed AI comparison", &mut fails);
        let t = aw.get_text().to_string();
        println!("---- compare text ----\n{t}\n---------------------");
        check(t.contains(&format!("Verdict: {verdict}")) && t.contains("Takeaway: Count your points"), "it shows the verdict fixed by the scores and the takeaway", &mut fails);
        let p = stub2.prompts.lock().unwrap()[0].clone();
        check(p.contains("Closed room:") && p.contains("AUCTION FACTS \u{2014} CLOSED ROOM") && p.contains(&format!("It is fixed by the scores above (for North-South): '{verdict}'")), "the prompt carries the closed room, its auction facts and the verdict", &mut fails);
        check(analysis_calls(&stub2) == 1, "one model call for the comparison", &mut fails);
        shot("u7a_compare_ai.png");
        let _ = aw.hide();
        let other = biq_core::ai_analysis::VERDICTS.iter().copied().find(|v| *v != verdict).unwrap();
        let mut bad = cmp.clone();
        bad["verdict"] = serde_json::json!(other);
        let stub3 = fake_llm::serve(vec![bad.to_string(), cmp.to_string()], 0);
        ctl.set_ai_config(test_config(&stub3.base_url));
        win.invoke_cmp_ai();
        wait_until(Duration::from_secs(30), || biq_ui::toolwin::is_open(biq_ui::toolwin::ANALYSIS));
        check(stub3.chats.load(std::sync::atomic::Ordering::SeqCst) == 2 && aw.get_text().contains(&format!("Verdict: {verdict}")), "a wrong verdict is asked again and the right one shown", &mut fails);
        let _ = aw.hide();
        ctl.set_ai_config(test_config(DEAD_URL));
        let t0 = Instant::now();
        win.invoke_cmp_ai();
        let w8 = win.as_weak();
        let ok = wait_until(Duration::from_secs(5), move || w8.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
        check(ok && t0.elapsed().as_secs_f64() < 1.0 && win.get_overlay_text().contains("No local model: "), "a dead endpoint: the 'No local model' text in under 1 s", &mut fails);
        win.invoke_overlay_close();
        win.invoke_cmp_close();
        check(!win.get_cmp_open(), "Compare closes", &mut fails);
    }

    let slow = fake_llm::serve(vec![answer.clone()], 6000);
    ctl.set_ai_config(test_config(&slow.base_url));
    ctl.ai_analysis();
    wait_until(Duration::from_millis(400), move || false);
    check(win.get_ai_busy(), "the box is up while the model works", &mut fails);
    win.invoke_ai_cancel();
    check(!win.get_ai_busy() && ctl.shared.lock().unwrap().ai_run.is_none(), "Cancel takes the box away at once", &mut fails);
    wait_until(Duration::from_millis(800), move || false);
    check(!win.get_overlay_open(), "nothing is shown after a Cancel", &mut fails);

    ctl.set_ai_config(test_config(DEAD_URL));
    let t0 = Instant::now();
    ctl.ai_analysis();
    let w4 = win.as_weak();
    let ok = wait_until(Duration::from_secs(5), move || w4.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
    let dt = t0.elapsed().as_secs_f64();
    println!("no model: analysis answered in {dt:.3}s");
    check(ok && dt < 1.0, "AI analysis with no model: the dialog is up in under 1 s", &mut fails);
    let t = win.get_overlay_text().to_string();
    check(t.contains("No local model: ") && !win.get_ai_busy(), "its text is the 'No local model' text", &mut fails);
    println!("  text: {t:?}");
    shot("u4_no_model.png");
    win.invoke_overlay_close();

    ctl.new_deal();
    let c3 = ctl.clone();
    let turn = wait_until(Duration::from_secs(120), move || {
        let s = c3.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Bidding && matches!(g.actor(), Actor::Human(_))).unwrap_or(false) && !s.note.thinking
    });
    check(turn, "a bidding turn for the person", &mut fails);
    let t0 = Instant::now();
    ctl.ai_hint();
    let w5 = win.as_weak();
    let ok = wait_until(Duration::from_secs(5), move || w5.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
    let dt = t0.elapsed().as_secs_f64();
    println!("no model: hint answered in {dt:.3}s");
    check(ok && dt < 1.0 && win.get_overlay_text().contains("No local model: "), "Hint (AI) with no model: the 'No local model' text in under 1 s", &mut fails);
    check(win.get_overlay_title().starts_with("Strategy plan"), "its dialog is titled Strategy plan (FRI B-7: Hint (AI) now asks for the plan)", &mut fails);
    shot("u4_hint_no_model.png");
    win.invoke_overlay_close();

    ctl.set_ai_config(iq_llm::Config { keep_warm: true, ..test_config(DEAD_URL) });
    check(ctl.shared.lock().unwrap().ai_keep.is_some(), "keep-warm is started for the game bridgeIQ while the preference is on", &mut fails);
    ctl.shutdown();
    check(ctl.shared.lock().unwrap().ai_keep.is_none() && ctl.shared.lock().unwrap().ai_run.is_none(), "shutdown releases the keep-warm", &mut fails);

    println!("\n{} failure(s)", fails.len());
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn bid_str(b: &Bid) -> String {
    biq_core::game::bid_to_str(b)
}
