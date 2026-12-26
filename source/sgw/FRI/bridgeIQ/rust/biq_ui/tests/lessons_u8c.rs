// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_net::protocol::BoardRun;
use biq_ui::scoretab::{self, Row};
use biq_ui::{headless, lessons, lessons_ui, paths, Ctl, MainWindow};
use serde_json::Value;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::collections::BTreeMap;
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

fn runs_of(s: &Value) -> Vec<(i64, Option<BoardRun>, Option<BoardRun>)> {
    s["boards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            let o = if b["open"].is_null() { None } else { Some(BoardRun::from_value(&b["open"]).unwrap()) };
            let c = if b["closed"].is_null() { None } else { Some(BoardRun::from_value(&b["closed"]).unwrap()) };
            (b["board"].as_i64().unwrap(), o, c)
        })
        .collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let out = std::env::var("BIQ_TEST_SHOTS").map(std::path::PathBuf::from).ok();
    let scratch = std::env::temp_dir().join(format!("biq_lessons_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/lessons_fixture.json")).expect("fixture");
    let sessions: Vec<Value> = serde_json::from_str(&text).unwrap();

    let (mut nc, mut nk, mut bad) = (0, 0, 0);
    for s in &sessions {
        let runs = runs_of(s);
        let boards: BTreeMap<i64, lessons::Pair> = runs.iter().map(|(n, o, c)| (*n, (o.as_ref(), c.as_ref()))).collect();
        let human: Vec<u8> = s["human"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect();
        let l = lessons::lessons(&boards, &human);
        nc += l.contracts.len();
        nk += l.cards.len();
        if lessons::to_json(&l) != s["ref"] {
            bad += 1;
        }
    }
    check(bad == 0 && nc > 0 && nk > 0, &format!("{} fixture sessions: {nc} contract and {nk} card lessons equal PyQt's ({bad} sessions differ)", sessions.len()), &mut fails);

    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let s0 = &sessions[0];
    let runs = runs_of(s0);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.human = SOUTH;
        s.partner_human = false;
        for (bn, o, c) in &runs {
            let (dealer, vul) = scoretab::dealer_vul(*bn);
            if let Some(o) = o {
                s.table.rows.push(Row::from_run(o, false, dealer, vul));
            }
            if let Some(c) = c {
                s.table.rows.push(Row::from_run(c, true, dealer, vul));
            }
        }
        s.table.recalc();
    }
    let boards: BTreeMap<i64, lessons::Pair> = runs.iter().map(|(n, o, c)| (*n, (o.as_ref(), c.as_ref()))).collect();
    let expect = lessons::lessons(&boards, &[SOUTH]);
    check(!win.get_lessons_open(), "the list is down at first", &mut fails);
    ctl.open_lessons();
    check(win.get_lessons_open() && win.get_lessons_wait().len() > 0, "Lessons... opens the list with a wait line while the double-dummy results are worked out", &mut fails);
    let w2 = win.as_weak();
    let got = wait_until(Duration::from_secs(120), move || w2.upgrade().is_some_and(|w| w.get_lessons_rows().row_count() > 0));
    check(got && win.get_lessons_wait().len() == 0, "the lessons arrive", &mut fails);
    let rows: Vec<String> = (0..win.get_lessons_rows().row_count()).map(|i| win.get_lessons_rows().row_data(i).unwrap().text.to_string()).collect();
    check(rows == lessons_ui::row_texts(&expect), "the rows are the dialog's words for the Python's lessons", &mut fails);
    check(rows.iter().any(|r| r.starts_with(&format!("Contracts ({} boards worse than the other room)", expect.contracts.len()))), "the contracts heading counts them", &mut fails);
    check(rows.iter().any(|r| r.starts_with(&format!("Your cards that gave tricks away ({})", expect.cards.len()))), "the cards heading counts them", &mut fails);
    if let Some(d) = &out {
        let _ = std::fs::create_dir_all(d);
        let _ = headless::render_png(&adapter, size.0, size.1, &d.join("u8c_rust_lessons.png"));
    }
    let first_c = (0..win.get_lessons_rows().row_count()).find(|&i| win.get_lessons_rows().row_data(i).unwrap().kind == 0).map(|i| win.get_lessons_rows().row_data(i).unwrap());
    let first_k = (0..win.get_lessons_rows().row_count()).find(|&i| win.get_lessons_rows().row_data(i).unwrap().kind == 1).map(|i| win.get_lessons_rows().row_data(i).unwrap());
    let (fc, fk) = (first_c.expect("a contract row"), first_k.expect("a card row"));
    ctl.lessons_act(fc.kind, fc.idx, 0);
    check(!win.get_lessons_open() && win.get_cmp_open(), "Compare opens both rooms of the board", &mut fails);
    ctl.open_lessons();
    check(win.get_lessons_open() && win.get_lessons_rows().row_count() > 0, "the list comes back at once (kept for the session)", &mut fails);
    ctl.lessons_act(fk.kind, fk.idx, 0);
    check(!win.get_lessons_open() && win.get_cmp_open(), "Show opens the board at that card", &mut fails);
    ctl.open_lessons();
    ctl.lessons_act(fk.kind, fk.idx, 1);
    check(win.get_wi_open(), "Try another card... opens the what-if line", &mut fails);
    ctl.open_lessons();
    ctl.lessons_act(fc.kind, fc.idx, 1);
    check(win.get_wi_open(), "Try another call... opens the what-if auction", &mut fails);
    let n = fails.len();
    println!("{}", if n == 0 { "lessons_u8c: all ok".to_string() } else { format!("lessons_u8c: {n} FAIL") });
    let _ = std::fs::remove_dir_all(&scratch);
    biq_core::game::exit_clean(if n == 0 { 0 } else { 1 });
}
