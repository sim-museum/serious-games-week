// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Phase};
use biq_core::models::*;
use biq_ui::ai::HintInput;
use biq_ui::{headless, paths, plan, plan_ui, toolwin, Ctl, MainWindow};
use iq_pad::dev::PadEvent;
use serde_json::{json, Value};
use slint::platform::{Key, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Model, Timer, TimerMode};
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

fn settle() {
    wait_until(Duration::from_millis(120), || false);
}

fn step(id: u32, act: &str, why: &str, next: Vec<(&str, u32)>) -> Value {
    json!({"id": id, "do": act, "why": why, "next": next.iter().map(|(w, g)| json!({"when": w, "go": g})).collect::<Vec<_>>()})
}

fn stayman() -> plan::Plan {
    let v = json!({"goal": "Tell partner there is no four-card major, then help pick the final contract: a major-suit fit if one exists, otherwise notrump.", "first": "2D",
        "takeaway": "Answer Stayman honestly: 2\u{2666} denies a four-card major. Then listen to partner.", "steps": [
        step(1, "Bid 2\u{2666}", "You hold 15 HCP, shaped 3-3-4-3. You have no four-card major, so 2\u{2666} is the correct Stayman reply.", vec![("South passes or signs off", 2), ("South invites game", 3), ("South shows a long major", 4)]),
        step(2, "Pass. South has placed the contract.", "Your 1NT opening showed 14-16 balanced.", vec![("Auction over", 0)]),
        step(3, "Weigh the invitation. Leaning towards 3NT with \u{2660}A K and \u{2663}A K is reasonable.", "15 HCP is the middle of the 14-16 range, so this is a judgement call.", vec![("Decision made", 0), ("Partner bids on", 5)]),
        step(4, "Support South's major with your three cards, normally by raising to game.", "You hold \u{2660}A K 7 and \u{2665}T 7 2. Three cards in either major give a fit.", vec![("Fit agreed", 0), ("Partner looks for slam", 6)]),
        step(5, "Show where your values are", "Partner wants to know if your honours fit.", vec![("Partner signs off", 0), ("Partner asks for aces", 6)]),
        step(6, "Answer the ace ask honestly", "Two aces: partner places the contract.", vec![("Contract placed", 7)]),
        step(7, "Pass the final contract", "The auction is over; plan the play.", vec![("Auction over", 0)]),
    ]});
    plan::parse_plan(&v).expect("a valid plan")
}

fn key(win: &MainWindow, t: &str, ctrl: bool) -> bool {
    win.invoke_key(t.into(), ctrl, false, false, false, false, false)
}

fn pad(ctl: &Ctl, name: &str) -> bool {
    ctl.pad_event(PadEvent { pad: "p1".into(), name: name.into(), repeat: false }, Instant::now())
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let out = biq_ui::testenv::real_home().join("sgw/out/fri_shots");
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_toolwin_{}", std::process::id()));
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("SGW_LLM", "none");
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 788);
    ctl.start();
    {
        let mut s = ctl.shared.lock().unwrap();
        s.me_name = "Ann".into();
    }
    let c2 = ctl.clone();
    let turn = wait_until(Duration::from_secs(120), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Bidding && matches!(g.actor(), game::Actor::Human(_))) && !s.note.thinking
    });
    check(turn, "the person's bidding turn", &mut fails);
    let human = ctl.shared.lock().unwrap().human;

    let p = stayman();
    let made_for_of = |ctl: &Ctl| {
        let s = ctl.shared.lock().unwrap();
        plan_ui::made_for(&HintInput::from_game(s.game.as_ref().unwrap()))
    };
    let mf = made_for_of(&ctl);
    ctl.shared.lock().unwrap().plan_made_for = mf.clone();
    ctl.open_plan("The computer recommends: bid 2\u{2666} \u{2014} Stayman: no 4cM", &p);
    settle();
    let tw = toolwin::window(toolwin::PLAN).expect("the plan window");
    let sz = tw.window().size();
    check(tw.window().is_visible() && headless::extra_windows() == 1, "the plan opens in a window of its own", &mut fails);
    check(win.window().is_visible() && win.window().size().width == size.0 && (sz.width, sz.height) == (900, 700), &format!("the table window stays up at its size; the plan window has its own ({}x{})", sz.width, sz.height), &mut fails);
    let seat = biq_ui::youare::SEAT_NAMES[human as usize];
    check(tw.get_win_title() == format!("Strategy plan: Ann: {seat}").as_str(), &format!("titled with the player's label: {:?}", tw.get_win_title()), &mut fails);
    check(!win.get_typing() && !win.get_overlay_open(), "nothing modal is open over the table", &mut fails);
    println!("     made for: {mf}");
    check(tw.get_made_for().starts_with("Made for board ") && (tw.get_made_for().contains("the auction as it was after") || tw.get_made_for().contains("before the first call")), "the window says what it was made for", &mut fails);
    let shot = |name: &str| {
        let a = headless::extra_window(0).unwrap();
        let s = a.window().size();
        let path = out.join(name);
        match headless::render_png(&a, s.width, s.height, &path) {
            Ok(()) => println!("     saved {}", path.display()),
            Err(e) => println!("     shot {name} failed: {e}"),
        }
    };
    check(!tw.get_as_text() && !tw.get_showing_text() && tw.get_nodes().row_count() >= 8, "the diagram first (seven steps and the end)", &mut fails);
    shot("toolwin_plan_900x700.png");

    tw.invoke_toggle();
    settle();
    let shown = format!("{}\n{}\n{}", tw.get_header(), tw.get_goal(), tw.get_text());
    let goals = shown.matches("Goal: Tell partner there is no four-card major").count();
    check(tw.get_showing_text() && goals == 1, &format!("the text view shows the goal once ({goals} times)"), &mut fails);
    check(tw.get_text().starts_with("1. Bid 2\u{2666}") && tw.get_text().contains("go to step 3") && tw.get_text().contains("Takeaway: "), "the text view lists the steps and the takeaway", &mut fails);
    check(plan::plan_text(&p).matches("Goal:").count() == 1, "plan_text itself has the goal once", &mut fails);
    shot("toolwin_plan_text_900x700.png");

    let vw0 = tw.get_view_w();
    tw.window().set_size(slint::PhysicalSize::new(600, 420));
    settle();
    check(tw.get_view_w() < vw0 - 200.0, &format!("a smaller window: the view narrows ({vw0} -> {})", tw.get_view_w()), &mut fails);
    println!("     text: view {} of {}", tw.get_view_h(), tw.get_content_h());
    check(tw.get_content_h() > tw.get_view_h() + 20.0, "the text is taller than the window", &mut fails);
    tw.invoke_scroll_by(200.0);
    settle();
    check(tw.get_scroll_y() > 100.0, &format!("the text scrolls ({})", tw.get_scroll_y()), &mut fails);
    tw.window().dispatch_event(WindowEvent::KeyPressed { text: Key::PageDown.into() });
    tw.window().dispatch_event(WindowEvent::KeyReleased { text: Key::PageDown.into() });
    tw.window().dispatch_event(WindowEvent::KeyPressed { text: "t".into() });
    tw.window().dispatch_event(WindowEvent::KeyReleased { text: "t".into() });
    settle();
    check(!tw.get_showing_text(), "T switches back to the diagram", &mut fails);
    println!("     diagram: view {} of {}", tw.get_view_h(), tw.get_content_h());
    check(tw.get_content_h() > tw.get_view_h() + 20.0, "the diagram is taller than the window", &mut fails);
    tw.invoke_scroll_by(150.0);
    settle();
    check(tw.get_scroll_y() > 100.0, &format!("the diagram scrolls ({})", tw.get_scroll_y()), &mut fails);
    tw.window().set_size(slint::PhysicalSize::new(900, 700));
    settle();
    tw.invoke_fit();
    settle();
    println!("     fit: zoom {:.2}, {}x{} in {}x{}", tw.get_zoom(), tw.get_content_w(), tw.get_content_h(), tw.get_view_w(), tw.get_view_h());
    check(tw.get_zoom() < 0.9 && tw.get_content_h() <= tw.get_view_h() + 1.0 && tw.get_scroll_y() == 0.0, "Fit shows the whole drawing", &mut fails);
    let z = tw.get_zoom();
    tw.invoke_zoom_step(1);
    check(tw.get_zoom() > z, "Larger zooms in", &mut fails);
    tw.window().dispatch_event(WindowEvent::KeyPressed { text: "-".into() });
    check((tw.get_zoom() - z).abs() < 0.01, "- zooms back out", &mut fails);

    let before = ctl.shared.lock().unwrap().game.as_ref().unwrap().board.auction.len();
    ctl.human_call(game::pass());
    let c2 = ctl.clone();
    wait_until(Duration::from_secs(60), move || c2.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.auction.len() > before));
    let after = ctl.shared.lock().unwrap().game.as_ref().unwrap().board.auction.len();
    check(after > before, &format!("a call made at the table while the plan is open ({before} -> {after} calls)"), &mut fails);
    check(tw.window().is_visible() && tw.get_made_for() == mf.as_str(), "the plan window stays, still made for the earlier position", &mut fails);

    let c2 = ctl.clone();
    wait_until(Duration::from_secs(60), move || !c2.shared.lock().unwrap().note.thinking);
    let mf2 = made_for_of(&ctl);
    ctl.shared.lock().unwrap().plan_made_for = mf2.clone();
    ctl.open_plan("The computer recommends: something else", &p);
    settle();
    println!("     made for now: {mf2}");
    check(headless::extra_windows() == 1 && tw.get_made_for() == mf2.as_str() && mf2 != mf && tw.get_header().contains("something else"), "asking again updates the same window", &mut fails);
    check(!tw.get_as_text() && tw.get_zoom() == 1.0, "a new plan opens on the diagram at its size", &mut fails);

    tw.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Escape.into() });
    tw.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Escape.into() });
    check(!tw.window().is_visible() && win.window().is_visible(), "Esc in the plan window closes it, not the table", &mut fails);
    check(ctl.command_enabled(biq_ui::C_TOOL_FRONT), "the Play menu offers the window to the front", &mut fails);
    fn find(nodes: &[iq_common::palette::MenuNode]) -> Option<String> {
        nodes.iter().find_map(|n| match &n.submenu {
            Some(sub) => find(sub),
            None => (n.id == biq_ui::C_TOOL_FRONT).then(|| n.key.clone()),
        })
    }
    check(find(&ctl.menu_bar()).as_deref() == Some("Ctrl+G"), "its key is shown in the menu (Ctrl+G)", &mut fails);
    check(ctl.seat_palette_entries().iter().any(|c| c.id == biq_ui::C_TOOL_FRONT), "and in the command list (palette)", &mut fails);
    check(key(&win, "g", true) && tw.window().is_visible(), "Ctrl+G at the table brings it back", &mut fails);
    check(biq_ui::KEYS_TEXT.contains("Ctrl+G"), "the Keys list has Ctrl+G", &mut fails);

    ctl.pad_attach("p1");
    tw.window().dispatch_event(WindowEvent::WindowActiveChanged(false));
    let t0 = tw.get_as_text();
    pad(&ctl, "x");
    check(tw.get_as_text() == t0, "without the keyboard the pad stays the table's", &mut fails);
    tw.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    check(tw.get_active(), "the window has the keyboard", &mut fails);
    check(pad(&ctl, "x") && tw.get_as_text() != t0, "with it, the pad's X switches the view", &mut fails);
    pad(&ctl, "b");
    check(!tw.window().is_visible() && win.window().is_visible(), "the pad's B closes it", &mut fails);
    ctl.pad_detach_all();

    ctl.open_analysis_window("AI Analysis", "Verdict: you made 3NT.\n\n1. call #1: N bid 1NT\n\nTakeaway: Count your points.");
    settle();
    let aw = toolwin::window(toolwin::ANALYSIS).expect("the analysis window");
    check(aw.window().is_visible() && headless::extra_windows() == 2 && aw.get_win_title() == format!("AI analysis: Ann: {seat}").as_str() && aw.get_showing_text() && !aw.get_has_diagram(), "the AI analysis opens in a window of its own (text)", &mut fails);
    key(&win, "g", true);
    check(tw.window().is_visible() && aw.window().is_visible(), "Ctrl+G brings both windows up", &mut fails);
    win.window().dispatch_event(WindowEvent::CloseRequested);
    check(!tw.window().is_visible() && !aw.window().is_visible(), "closing the table closes them", &mut fails);

    println!("{} failures", fails.len());
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
