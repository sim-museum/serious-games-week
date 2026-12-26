// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/b797.rs"]
mod b797;

use biq_core::game::Settings;
use biq_core::models::*;
use biq_ui::fake_llm::{self, test_config, DEAD_URL};
use biq_ui::{headless, paths, toolwin, Ctl, MainWindow};
use serde_json::{json, Value};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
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

fn step(id: u32, act: &str, why: &str, next: Vec<(&str, u32)>) -> Value {
    json!({"id": id, "do": act, "why": why, "next": next.iter().map(|(w, g)| json!({"when": w, "go": g})).collect::<Vec<_>>()})
}

fn plan_json() -> Value {
    json!({"goal": "Take one more trick to beat 3NT.", "first": "H2", "takeaway": "Lead the suit where partner may hold the last card; count the tricks as you go.", "steps": [
        step(1, "Lead the \u{2665}2", "It beats 3NT in most sampled layouts; partner may hold the \u{2665}J and take the fifth defensive trick at once.", vec![("Partner wins with the \u{2665}J", 2), ("North wins with the \u{2665}J", 3)]),
        step(2, "Count your tricks: the fifth defensive trick is made", "Your side then has five tricks and 3NT is beaten.", vec![("The contract is beaten", 0)]),
        step(3, "Win the next trick you can with a spade or a diamond", "Declarer must still find a ninth trick; do not give him a free one.", vec![("Partner holds the entry", 4), ("No entry is left", 5)]),
        step(4, "Return the suit that partner shows", "Partner's card shows where the setting trick is.", vec![("The setting trick is cashed", 0)]),
        step(5, "Keep the long diamonds as a threat", "Declarer must guess which hand keeps the stopper.", vec![("Declarer misguesses", 0)]),
    ]})
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let out = biq_ui::testenv::real_home().join("sgw/out/fri_shots");
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_fri_b_window_{}", std::process::id()));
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
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_LLM", "local");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    ctl.start();
    check(ctl.shared.lock().unwrap().settings.ai_analysis, "the preference turns the local model on", &mut fails);

    let put_board = |ctl: &Ctl| {
        let mut s = ctl.shared.lock().unwrap();
        let env = s.env.clone().unwrap();
        let mut g = b797::at_trick5(&env);
        s.human = EAST;
        g.seat_person(EAST, true);
        s.game = Some(g);
        s.settings.begin_play(&env);
        s.note = Default::default();
        s.epoch += 1;
    };
    put_board(&ctl);
    ctl.show();
    check(win.get_can_hint(), "East is to play: the Hint button is on", &mut fails);

    let stub = fake_llm::serve(vec![plan_json().to_string()], 1200);
    ctl.set_ai_config(test_config(&stub.base_url));
    ctl.hint();
    let w2 = win.as_weak();
    let ok = wait_until(Duration::from_secs(120), move || w2.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
    let text = win.get_overlay_text().to_string();
    println!("{text}");
    check(ok && win.get_overlay_title() == "Hint", "Hint opens a window titled Hint", &mut fails);
    check(text.starts_with("Play \u{2665}2\n\n") && text.contains("beats 3NT in") && text.contains("It depends on the \u{2665}J") && text.contains("Basis: 500 layouts"), "the window shows the move and the whole reason (counts, the card that decides it, the basis)", &mut fails);
    check(ctl.shared.lock().unwrap().note.hint.starts_with("Hint: play \u{2665}2"), "the status line still carries the short hint", &mut fails);
    check(win.get_overlay_extra_label() == "Detailed plan ...", "the window offers \"Detailed plan ...\"", &mut fails);
    shot("B-6_hint_797.png");

    ctl.overlay_extra();
    check(!win.get_overlay_open() && win.get_ai_busy(), "the button closes the Hint window and starts the plan (the thinking box with its Cancel)", &mut fails);
    shot("B-7_thinking.png");
    let w2 = win.as_weak();
    let ok = wait_until(Duration::from_secs(120), move || toolwin::is_open(toolwin::PLAN));
    check(ok && !win.get_ai_busy(), "the plan opens in its own window", &mut fails);
    let tw = toolwin::window(toolwin::PLAN).unwrap();
    check(tw.get_nodes().row_count() == 6 && tw.get_edges().row_count() == 7, "drawn: five steps and the end box, seven arrows", &mut fails);
    check(tw.get_header().starts_with("The computer recommends: play \u{2665}2") && tw.get_goal().contains("beat 3NT") && tw.get_takeaway().starts_with("Takeaway:"), "the header is the engine's recommendation; goal and takeaway are shown", &mut fails);
    check(tw.get_made_for().contains("the play at trick 5"), "the plan window says what it was made for", &mut fails);
    let tool_shot = |name: &str| {
        let a = headless::extra_window(0).unwrap();
        match headless::render_png(&a, 900, 700, &out.join(name)) {
            Ok(()) => println!("saved {}", out.join(name).display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    tool_shot("B-7_plan_797.png");
    tw.set_as_text(true);
    check(tw.get_text().contains("1. Lead the \u{2665}2") && tw.get_text().contains("go to step 3") && !tw.get_text().contains("Goal:"), "the text view lists the same steps (the goal once, above)", &mut fails);
    tool_shot("B-7_plan_797_text.png");
    tw.set_as_text(false);
    ctl.plan_close();
    check(!toolwin::is_open(toolwin::PLAN), "Close takes the plan window away", &mut fails);

    ctl.ai_hint();
    check(win.get_ai_busy(), "Hint (AI) starts the plan (the thinking box)", &mut fails);
    let w2 = win.as_weak();
    let ok = wait_until(Duration::from_secs(120), move || toolwin::is_open(toolwin::PLAN));
    check(ok && tw.get_nodes().row_count() == 6 && headless::extra_windows() == 1, "Hint (AI) ends in the same drawn plan, in the same window", &mut fails);
    ctl.plan_close();

    let slow = fake_llm::serve(vec![plan_json().to_string()], 4000);
    ctl.set_ai_config(test_config(&slow.base_url));
    ctl.ai_hint();
    let c2 = ctl.clone();
    wait_until(Duration::from_secs(10), move || c2.shared.lock().unwrap().ai_run.as_ref().map(|r| r.secs >= 1).unwrap_or(false));
    let t0 = Instant::now();
    ctl.ai_cancel();
    check(!win.get_ai_busy() && t0.elapsed().as_secs_f64() < 1.0 && !toolwin::is_open(toolwin::PLAN), "Cancel takes the thinking box away at once and nothing is drawn later", &mut fails);

    let junk = fake_llm::serve(vec!["{\"goal\": \"half a plan\", \"steps\": [".to_string()], 0);
    ctl.set_ai_config(test_config(&junk.base_url));
    ctl.ai_hint();
    let w2 = win.as_weak();
    let _ = w2;
    let ok = wait_until(Duration::from_secs(120), || toolwin::is_open(toolwin::PLAN));
    let t = tw.get_text().to_string();
    check(ok && tw.get_heading() == "Strategy plan" && t.starts_with("The computer recommends: play \u{2665}2") && t.contains("could not be drawn") && !tw.get_has_diagram() && !win.get_overlay_open(), "broken JSON: the plan window as text with the engine's recommendation, no drawing", &mut fails);
    tool_shot("B-7_plan_fallback.png");
    ctl.shared.lock().unwrap().ai_run = None;
    ctl.plan_close();

    ctl.shared.lock().unwrap().settings.ai_analysis = false;
    put_board(&ctl);
    ctl.show();
    ctl.hint();
    let w2 = win.as_weak();
    let ok = wait_until(Duration::from_secs(120), move || w2.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
    check(ok && win.get_overlay_extra_label().is_empty() && win.get_overlay_text().starts_with("Play "), "model off: the Hint window shows the hint and no \"Detailed plan ...\" button", &mut fails);
    let _ = Settings::default();

    println!("{} failures", fails.len());
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
