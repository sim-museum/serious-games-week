// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::{Game, Phase};
use biq_ui::{headless, paths, viewtext, Ctl, MainWindow};
use slint::{ComponentHandle, PhysicalSize, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn ckey(win: &MainWindow, t: &str) -> bool {
    win.invoke_key(t.into(), true, false, false, false, false, false)
}

fn pkey(win: &MainWindow, t: &str) -> bool {
    win.invoke_key(t.into(), false, false, false, false, false, false)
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

fn kept(cfg: &std::path::Path, view: &str) -> String {
    std::fs::read_to_string(cfg.join(format!("text_size_{view}"))).unwrap_or_default().trim().to_string()
}

fn main() {
    biq_ui::testenv::isolate();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/bridge-1221"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_st_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let cfg = PathBuf::from(std::env::var("XDG_CONFIG_HOME").unwrap_or_default()).join("sgw");
    let mut fails: Vec<String> = vec![];
    let size = (1366u32, 768u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    adapter.set_size(PhysicalSize::new(size.0, size.1));
    win.window().set_size(PhysicalSize::new(size.0, size.1));
    ctl.apply_font_scale(&win);
    ctl.show();
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let has = |text: &str| walk::elements(&win).iter().any(|e| e.text == text && e.w > 0.0);
    let window_scale = ctl.font_scale();

    ctl.an_show(true);
    ctl.show();
    check(win.get_an_open(), "(1) the analysis view is open", &mut fails);
    check(has("Text +") && has("Text \u{2212}"), "(1) its head has Text - and Text +", &mut fails);
    check(has("Esc or Alt+T: the table"), "(1) its head says how to get back to the table", &mut fails);
    shot("screens_analysis_100.png");
    pkey(&win, "+");
    pkey(&win, "+");
    pkey(&win, "+");
    check((win.get_an_text() - 1.5).abs() < 1e-3 && (ctl.font_scale() - window_scale).abs() < 1e-4, &format!("(1) + three times: the view's text at {:.2}, the window's unchanged", win.get_an_text()), &mut fails);
    check(kept(&cfg, "bridge_analysis").parse::<f32>().is_ok_and(|v| (v - 1.5).abs() < 1e-3), &format!("(1) kept in text_size_bridge_analysis ({})", kept(&cfg, "bridge_analysis")), &mut fails);
    shot("screens_analysis_150.png");
    ckey(&win, "+");
    check((ctl.font_scale() - window_scale - 0.1).abs() < 1e-3 && (win.get_an_text() - 1.5).abs() < 1e-3, &format!("(1) Ctrl+Plus is still the whole window's text size ({:.2})", ctl.font_scale()), &mut fails);
    ckey(&win, "0");
    win.invoke_view_text_size("analysis".into(), 0);
    check((win.get_an_text() - 1.0).abs() < 1e-3 && (ctl.font_scale() - window_scale).abs() < 1e-3, "(1) back to normal (Ctrl+0 the window's)", &mut fails);
    win.invoke_view_text_size("analysis".into(), 1);
    check((win.get_an_text() - 1.15).abs() < 1e-3, "(1) the Text + button steps it", &mut fails);
    win.invoke_key("\u{1b}".into(), false, false, false, false, false, false);
    check(!win.get_an_open(), "(1) Escape leaves the analysis view for the table", &mut fails);
    ctl.an_show(true);
    ctl.show();
    let entries = biq_ui::altkeys::entries(&win, &ctl.menu_bar());
    let table = entries.iter().find(|e| e.label == "Table");
    check(table.is_some_and(|e| e.letter == 't'), &format!("(1) the Table chip's Alt letter is T ({:?})", table.map(|e| e.letter)), &mut fails);
    win.invoke_key("t".into(), false, true, false, false, false, false);
    let c = ctl.clone();
    let back = wait_until(Duration::from_secs(5), move || !c.shared.lock().unwrap().an.open);
    check(back, "(1) Alt+T goes back to the table", &mut fails);

    let env = ctl.shared.lock().unwrap().env.clone().expect("env");
    let st = ctl.shared.lock().unwrap().settings.clone();
    let mut g = Game::new_board(&env, 10).expect("board");
    g.play_all_computer(&env, &st).expect("played");
    check(g.phase == Phase::Done, "(2) a board played to the end", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.game = Some(g);
        s.score_open = true;
    }
    ctl.show();
    check(win.get_score_open() && has("Text +"), "(2) the end-of-board box is up with Text - / Text +", &mut fails);
    shot("screens_endbox_100.png");
    for _ in 0..4 {
        pkey(&win, "+");
    }
    check((win.get_end_text() - 1.75).abs() < 1e-3, &format!("(2) + steps the box's text ({:.2})", win.get_end_text()), &mut fails);
    ctl.show();
    let els = walk::elements(&win);
    let sw = size.0 as f32 / win.window().scale_factor();
    let sh = size.1 as f32 / win.window().scale_factor();
    let sv: Vec<&walk::El> = els.iter().filter(|e| e.id.ends_with("sdlgsv") && e.w > 0.0).collect();
    let inside = |e: &&walk::El| e.x >= -0.5 && e.y >= -0.5 && e.x + e.w <= sw + 0.5 && e.y + e.h <= sh + 0.5;
    check(!sv.is_empty() && sv.iter().all(inside), &format!("(2) at 175 percent the box's scroll view lies inside the {sw:.0} x {sh:.0} window ({:?})", sv.iter().map(|e| (e.x, e.y, e.w, e.h)).collect::<Vec<_>>()), &mut fails);
    shot("screens_endbox_175.png");
    check(kept(&cfg, "bridge_end").parse::<f32>().is_ok_and(|v| (v - 1.75).abs() < 1e-3), "(2) kept in text_size_bridge_end", &mut fails);
    ctl.shared.lock().unwrap().score_open = false;
    ctl.show();

    ctl.open_scores();
    ctl.show();
    check(win.get_scores_open() && has("Text +"), "(3) the scoring table is up with Text - / Text +", &mut fails);
    pkey(&win, "+");
    pkey(&win, "+");
    check((win.get_sc_text() - 1.3).abs() < 1e-3, &format!("(3) + steps the table's text ({:.2})", win.get_sc_text()), &mut fails);
    shot("screens_scores_130.png");
    win.invoke_sc_close();
    ctl.show();

    ctckey_keys(&win);
    check(win.get_overlay_open() && has("Text +"), "(4) the Keys box is up with Text - / Text +", &mut fails);
    pkey(&win, "+");
    pkey(&win, "+");
    pkey(&win, "+");
    check((win.get_ov_text() - 1.5).abs() < 1e-3, &format!("(4) + steps the box's text while it has the keys ({:.2})", win.get_ov_text()), &mut fails);
    shot("screens_textbox_150.png");
    check(viewtext::top_view(&win) == Some("text"), "(4) the text box is the screen on top", &mut fails);
    win.set_overlay_open(false);
    win.invoke_focus_host();

    let sw = size.0 as f32 / win.window().scale_factor();
    let sh = size.1 as f32 / win.window().scale_factor();
    type Open = Box<dyn Fn(&Ctl, &MainWindow)>;
    let screens: Vec<(&str, &str, Open, Open, usize, &str)> = vec![
        ("evalact", "bridge_evalact", Box::new(|c: &Ctl, _: &MainWindow| c.ea_open()), Box::new(|c: &Ctl, _: &MainWindow| c.ea_close()), 6, ""),
        ("lessons", "bridge_lessons", Box::new(|c: &Ctl, _: &MainWindow| c.open_lessons()), Box::new(|c: &Ctl, _: &MainWindow| c.lessons_close()), 6, ""),
        ("flow", "bridge_flow", Box::new(|c: &Ctl, _: &MainWindow| c.flow_open()), Box::new(|c: &Ctl, _: &MainWindow| c.flow_close()), 6, ""),
        ("prefs", "bridge_prefs", Box::new(|c: &Ctl, _: &MainWindow| c.open_prefs()), Box::new(|c: &Ctl, _: &MainWindow| c.pf_close()), 6, ""),
        ("match", "bridge_match", Box::new(|c: &Ctl, _: &MainWindow| c.open_match_control()), Box::new(|_: &Ctl, w: &MainWindow| w.invoke_mc_cancel()), 6, "mcsv"),
        ("deal", "bridge_deal", Box::new(|c: &Ctl, _: &MainWindow| c.open_deal_entry()), Box::new(|_: &Ctl, w: &MainWindow| w.invoke_de_cancel()), 6, "desv"),
    ];
    for (view, file, open, close, n, sv_id) in &screens {
        open(&ctl, &win);
        ctl.show();
        check(viewtext::top_view(&win) == Some(*view), &format!("(6) {view}: the screen on top ({:?})", viewtext::top_view(&win)), &mut fails);
        check(has("Text +") && has("Text \u{2212}"), &format!("(6) {view}: Text - and Text + are on show"), &mut fails);
        shot(&format!("screens_{view}_100.png"));
        for _ in 0..*n {
            pkey(&win, "+");
        }
        let want = viewtext::STEPS[(3 + n).min(viewtext::STEPS.len() - 1)];
        let got = viewtext::load(file);
        check((got - want).abs() < 1e-3, &format!("(6) {view}: + {n} times: kept {got:.2} in text_size_{file} (want {want:.2})"), &mut fails);
        check(kept(&cfg, file).parse::<f32>().is_ok_and(|v| (v - want).abs() < 1e-3), &format!("(6) {view}: the file text_size_{file} says {}", kept(&cfg, file)), &mut fails);
        ctl.show();
        if !sv_id.is_empty() {
            let els = walk::elements(&win);
            let sv: Vec<&walk::El> = els.iter().filter(|e| e.id.ends_with(sv_id) && e.w > 0.0).collect();
            let inside = |e: &&walk::El| e.x >= -0.5 && e.y >= -0.5 && e.x + e.w <= sw + 0.5 && e.y + e.h <= sh + 0.5;
            check(!sv.is_empty() && sv.iter().all(inside), &format!("(6) {view}: at 200 percent its scroll view lies inside the window ({:?})", sv.iter().map(|e| (e.x, e.y, e.w, e.h)).collect::<Vec<_>>()), &mut fails);
        }
        shot(&format!("screens_{view}_200.png"));
        pkey(&win, "-");
        check(viewtext::load(file) < want - 1e-3, &format!("(6) {view}: - steps it back"), &mut fails);
        win.invoke_view_text_size((*view).into(), 0);
        check((viewtext::load(file) - 1.0).abs() < 1e-3, &format!("(6) {view}: back to normal"), &mut fails);
        close(&ctl, &win);
        ctl.show();
        check(viewtext::top_view(&win) != Some(*view), &format!("(6) {view}: closed"), &mut fails);
    }
    ctl.open_prefs();
    ctl.show();
    let before = ctl.font_scale();
    ckey(&win, "+");
    check((win.get_pf_text() - 1.0).abs() < 1e-3, &format!("(6) Ctrl+Plus over Preferences leaves its own size ({:.2}; the window's {:.2} -> {:.2})", win.get_pf_text(), before, ctl.font_scale()), &mut fails);
    ckey(&win, "0");
    ctl.pf_close();
    ctl.show();
    win.set_inf_w(biq_ui::InfBox { open: true, name: "West".into(), points: "Points: 6..10".into(), s: "\u{2660} 4..5".into(), h: "\u{2665} 0..3".into(), d: "\u{2666} 2..4".into(), c: "\u{2663} 2..5".into(), why: "".into() });
    check(viewtext::top_view(&win) == Some("infer"), &format!("(6) infer: the boxes take + / - at the table ({:?})", viewtext::top_view(&win)), &mut fails);
    check(has("Text +"), "(6) infer: the box has Text - / Text +", &mut fails);
    for _ in 0..6 {
        pkey(&win, "+");
    }
    check((win.get_inf_text() - 2.0).abs() < 1e-3 && kept(&cfg, "bridge_infer").parse::<f32>().is_ok_and(|v| (v - 2.0).abs() < 1e-3), &format!("(6) infer: + six times: {:.2}, kept in text_size_bridge_infer", win.get_inf_text()), &mut fails);
    let els = walk::elements(&win);
    let wt: Vec<&walk::El> = els.iter().filter(|e| e.text == "West" && e.w > 0.0).collect();
    check(wt.iter().all(|e| e.x >= -0.5 && e.x + e.w <= sw + 0.5), &format!("(6) infer: the large box lies inside the window ({:?})", wt.iter().map(|e| (e.x, e.y, e.w, e.h)).collect::<Vec<_>>()), &mut fails);
    shot("screens_infer_200.png");
    win.invoke_view_text_size("infer".into(), 0);
    win.set_inf_w(Default::default());
    let tw = biq_ui::toolwin::open(biq_ui::toolwin::PLAN, &biq_ui::toolwin::Content { heading: "Plan".into(), text: "Draw trumps, then run the clubs.".into(), ..Default::default() }, None);
    check(tw.is_some(), "(6) tool: the window opened", &mut fails);
    if let Some(tw) = tw {
        tw.invoke_text_size(1);
        tw.invoke_text_size(1);
        check((tw.get_f() - 1.3).abs() < 1e-3 && kept(&cfg, "bridge_tool").parse::<f32>().is_ok_and(|v| (v - 1.3).abs() < 1e-3), &format!("(6) tool: Text + twice: {:.2}, kept in text_size_bridge_tool", tw.get_f()), &mut fails);
        tw.invoke_text_size(0);
        check((tw.get_f() - 1.0).abs() < 1e-3, "(6) tool: Ctrl+0 back to normal", &mut fails);
        let _ = tw.hide();
    }

    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut small: Vec<String> = vec![];
    for (file, comp) in [
        ("main.slint", "component ScoreDialog"),
        ("main.slint", "component ScoresScreen"),
        ("main.slint", "component CmpPanel"),
        ("main.slint", "component TextOverlay"),
        ("analysis.slint", "component TextPane"),
        ("whatif.slint", "export component WhatIfScreen"),
        ("evalactions.slint", "export component EvalActionsScreen"),
        ("lessons.slint", "export component LessonsScreen"),
        ("flow.slint", "export component FlowOverlay"),
        ("infer.slint", "export component InferenceBox"),
        ("main.slint", "component PrefsDialog"),
        ("main.slint", "component MatchDialog"),
        ("main.slint", "component DealEntryDialog"),
        ("toolwin.slint", "export component ToolWindow"),
        ("analog_live.slint", "export component AnalogLiveWindow"),
        ("analog_live.slint", "component ZoneBox"),
    ] {
        let text = std::fs::read_to_string(ui.join(file)).unwrap();
        let at = text.find(comp).unwrap_or_else(|| panic!("{comp} in {file}"));
        let body = &text[at..text[at..].find("\n}\n").map(|e| at + e).unwrap_or(text.len())];
        for line in body.lines() {
            for part in line.split("font-size:").skip(1) {
                let v = part.split(';').next().unwrap_or("").trim();
                let scaled = v.contains("root.f") || v.contains("root.fs") || v.contains('*');
                let px: f32 = v.trim_end_matches("px").trim().parse().unwrap_or(99.0);
                if !scaled && px < 12.0 {
                    small.push(format!("{comp}: {}", line.trim()));
                }
            }
        }
    }
    check(small.is_empty(), &format!("(5) no fixed font under 12 px in the screens with their own text size: {small:?}"), &mut fails);
    let _ = std::fs::remove_dir_all(&tmp);
    ctl.shutdown();
    if fails.is_empty() {
        println!("screens_text: all checks passed");
        biq_core::game::exit_clean(0);
    }
    println!("screens_text: {} FAILED: {fails:?}", fails.len());
    biq_core::game::exit_clean(1);
}

fn ctckey_keys(win: &MainWindow) {
    ckey(win, "/");
}
