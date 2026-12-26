// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::fake_llm::DEAD_URL;
use biq_ui::{annotate_ui, commands_extra, dealfile, headless, paths, pbn_check, Ctl, MainWindow};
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
    ok.get()
}

fn menu_item(win: &MainWindow, needle: &str) -> Option<(String, bool)> {
    let menus = win.get_menus();
    (0..menus.row_count()).filter_map(|i| menus.row_data(i)).find_map(|m| (0..m.items.row_count()).filter_map(|j| m.items.row_data(j)).find(|e| e.text.contains(needle)).map(|e| (e.key.to_string(), e.enabled)))
}

const ANSWER: &str = "Verdict: closed room better\n1. S, trick 2 (open room)\n   Played: South played low.\n   Better: South plays high.\n   Cost: 1 trick (double-dummy solver)\n   Why: a canned reason {with braces} and \"quotes\".\nTakeaway: A canned takeaway for the test.\n\nwritten by: online model";

fn main() {
    biq_ui::testenv::isolate();
    let size = (1280u32, 800u32);
    let out = biq_ui::testenv::real_home().join("sgw/out/annot_shots");
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_annot_window_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let player = tmp.join("player");
    std::fs::create_dir_all(&player).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_PLAYER_DIR", &player);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.start();
    {
        let mut s = ctl.shared.lock().unwrap();
        s.annot.sync = true;
        s.annot.opened = Some(None);
        s.annot.copied = Some(None);
    }
    let item = menu_item(&win, "Save annotated PBN and PDF");
    check(item.as_ref().is_some_and(|(k, on)| k == "Ctrl+U" && !on), &format!("File has \"Save annotated PBN and PDF\" with Ctrl+U, off before the board ends: {item:?}"), &mut fails);
    ctl.run_extra(commands_extra::C_SAVE_ANNOT);
    check(win.get_overlay_open() && win.get_overlay_text().contains("once the board is over"), "before the end of the board the command says when it can save", &mut fails);
    win.invoke_overlay_close();

    win.invoke_autoplay();
    for attempt in 0..8 {
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.after.dd.is_some() && s.after.steps.is_some() && s.rooms.closed.is_some()
        });
        let has_contract = ctl.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.contract.is_some());
        if !ok || has_contract || attempt == 7 {
            check(ok && has_contract, "a board with a contract was played to the end, the closed room came in", &mut fails);
            break;
        }
        ctl.new_deal();
        win.invoke_autoplay();
    }
    ctl.show();
    check(menu_item(&win, "Save annotated PBN and PDF").is_some_and(|(_, on)| on), "the command is on once the board is over", &mut fails);

    ctl.run_extra(commands_extra::C_SAVE_ANNOT);
    let bridge = player.join("Bridge");
    let (saved, code) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (s.annot.last.clone(), biq_core::pavlicek::deal_id(&g.original))
    };
    check(saved.is_some(), "the command saved the annotated board", &mut fails);
    let Some(saved) = saved else { biq_core::game::exit_clean(1) };
    let name = saved.pbn.file_name().unwrap().to_string_lossy().to_string();
    check(saved.pbn.parent() == Some(bridge.as_path()) && name.starts_with("bridge_") && name.contains("_board") && name.ends_with("_annotated.pbn"), &format!("bridge_<date>_<time>_board<N>_annotated.pbn in the player's Bridge folder: {}", saved.pbn.display()), &mut fails);
    let stamp: Vec<char> = name.chars().skip(7).take(15).collect();
    check(stamp.len() == 15 && stamp.iter().enumerate().all(|(i, c)| if i == 8 { *c == '_' } else { c.is_ascii_digit() }) && name[22..].starts_with("_board"), &format!("the time in the name has seconds: {name}"), &mut fails);
    check(saved.all().iter().all(|p| p.exists() && std::fs::metadata(p).map(|m| m.len() > 200).unwrap_or(false)), "the .pbn, .pdf, .sgw and .bdl are written", &mut fails);
    let status = win.get_status_text().to_string();
    println!("  status: {status}");
    check(status == format!("Saved {} .pdf .sgw .bdl", saved.pbn.display()), "the status line names the four files (the .pbn in full)", &mut fails);
    check(win.get_annot_saved(), "Open folder and Copy hand string are shown beside the status line", &mut fails);
    let pbn = std::fs::read_to_string(&saved.pbn).unwrap();
    match pbn_check::check(&pbn) {
        Ok(g) => check(g.len() == 2 && g[1].tag("Room") == Some("Closed"), "the PBN passes the strict checker, with the closed room as its second game", &mut fails),
        Err(e) => check(false, &format!("the PBN passes the strict checker: {e:?}"), &mut fails),
    }
    check(pbn.contains("Double dummy:") || !pbn.contains("{Double dummy"), "the double-dummy review is in the comments when a card cost a trick", &mut fails);
    check(!pbn.contains("written by") && pbn.contains("No language-model text"), "no model: no model prose", &mut fails);
    for p in [&saved.pbn, &saved.sgw, &saved.bdl] {
        let n = dealfile::read_file(p).map(|d| d.len()).unwrap_or(0);
        check(n == 2, &format!("the game's reader loads both rooms of {}", p.display()), &mut fails);
    }
    let pdf = std::fs::read(&saved.pdf).unwrap();
    check(iq_report::check::check(&pdf).is_ok(), "the PDF parses", &mut fails);
    let _ = headless::render_png(&adapter, size.0, size.1, &out.join("annot_status.png"));

    ctl.annot_answer("AI comparison", ANSWER, iq_llm::Backend::Online);
    ctl.annot_answer("AI comparison", "Verdict: from the local model\n\nwritten by: local model", iq_llm::Backend::Local);
    let again = ctl.shared.lock().unwrap().annot.last.clone().unwrap();
    check(again.pbn == saved.pbn, "a later analysis of the same board writes the same files again", &mut fails);
    let pbn = std::fs::read_to_string(&again.pbn).unwrap();
    check(pbn.contains("Verdict: closed room better") && pbn.contains("Takeaway: A canned takeaway") && pbn.contains("written by: online model") && pbn.contains("(with braces)"), "the online comparison is in the PBN", &mut fails);
    check(!pbn.contains("from the local model"), "the local model's text is not kept", &mut fails);
    check(pbn_check::check(&pbn).is_ok(), "the PBN with the comparison passes the checker", &mut fails);
    let files: Vec<_> = std::fs::read_dir(&bridge).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.contains("_annotated")).collect();
    check(files.len() == 4, &format!("still four files: {files:?}"), &mut fails);

    ctl.open_analysis_window("AI comparison", ANSWER);
    let aw = biq_ui::toolwin::window(biq_ui::toolwin::ANALYSIS);
    check(aw.is_some(), "the AI analysis window opened", &mut fails);
    if let Some(aw) = aw {
        check(aw.get_can_save(), "the window has Save annotation", &mut fails);
        let t = aw.get_saved_text().to_string();
        check(t.contains(&saved.pbn.display().to_string()) && t.contains(&saved.pdf.display().to_string()) && t.contains(&code), &format!("the window says where it saved and the hand string: {t}"), &mut fails);
        aw.invoke_save_annotation();
        check(ctl.shared.lock().unwrap().annot.last.as_ref().is_some_and(|l| l.pbn == saved.pbn), "Save annotation in the window saves the same files", &mut fails);
        aw.invoke_open_folder();
        check(ctl.shared.lock().unwrap().annot.opened == Some(Some(bridge.clone())), "Open folder opens the Bridge folder", &mut fails);
        aw.invoke_copy_hand();
        check(ctl.shared.lock().unwrap().annot.copied == Some(Some(code.clone())), "Copy hand string copies the deal code", &mut fails);
        if let Some(a) = headless::extra_window(0) {
            let _ = headless::render_png(&a, 900, 700, &out.join("annot_window.png"));
        }
        let _ = aw.hide();
    }
    ctl.annot_copy(None);
    check(ctl.shared.lock().unwrap().annot.copied == Some(Some(code.clone())), "the status line's Copy hand string copies the deal code", &mut fails);

    ctl.new_deal();
    ctl.show();
    check(!win.get_annot_saved(), "a new deal takes Open folder and Copy hand string away", &mut fails);
    println!("{} failed", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
