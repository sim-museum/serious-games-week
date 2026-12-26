// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Phase};
use biq_ui::fake_llm::{test_config, DEAD_URL};
use biq_ui::{headless, paths, Ctl, MainWindow};
use iq_llm::Backend;
use slint::{ComponentHandle, Timer, TimerMode};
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

fn online(key: bool) -> iq_llm::Config {
    iq_llm::Config {
        backend: Backend::Online,
        backend_from_setting: false,
        online_url: "http://127.0.0.1:9".into(),
        key_dir: None,
        key_env: key.then(|| "BIQ_TEST_ONLINE_KEY".to_string()),
        ..test_config(DEAD_URL)
    }
}

fn ask(ctl: &Ctl, win: &MainWindow, cfg: Option<iq_llm::Config>) -> (String, String, String) {
    win.set_overlay_open(false);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.ai_run = None;
        s.settings.ai_analysis = cfg.is_some();
        s.ai = None;
    }
    if let Some(c) = cfg {
        ctl.set_ai_config(c);
    }
    ctl.ai_hint();
    let busy = if win.get_ai_busy() { win.get_ai_busy_text().to_string() } else { String::new() };
    let w = win.as_weak();
    wait_until(Duration::from_secs(30), move || w.upgrade().is_some_and(|w| w.get_overlay_open()));
    (busy, win.get_overlay_title().to_string(), win.get_overlay_text().to_string())
}

fn main() {
    biq_ui::testenv::isolate();
    let tmp = std::env::temp_dir().join(format!("biq_ai_backend_{}", std::process::id()));
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("BIQ_TEST_ONLINE_KEY", "test-key-not-real");
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 788);
    ctl.start();
    let c2 = ctl.clone();
    let turn = wait_until(Duration::from_secs(120), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Bidding && matches!(g.actor(), game::Actor::Human(_))) && !s.note.thinking
    });
    check(turn, "the person's bidding turn", &mut fails);

    let (busy, title, text) = ask(&ctl, &win, None);
    println!("     none: {title:?} {text:?}");
    check(busy.is_empty() && text.starts_with("AI analysis is switched off in the settings.") && text.contains("week menu"), "None: Hint (AI) says plainly that AI analysis is switched off in the settings", &mut fails);

    let (busy, title, text) = ask(&ctl, &win, Some(online(false)));
    println!("     online, no key: busy {busy:?}\n       {title:?} {text:?}");
    check(busy.starts_with("The online model is planning your bidding"), "Online: the wait text names the online model", &mut fails);
    check(text.contains("No online model key") && !text.contains("local model") && !text.contains("No local model"), "Online with no key: the answer says the key is missing, never 'local'", &mut fails);

    let (busy, title, text) = ask(&ctl, &win, Some(online(true)));
    println!("     online, no network: busy {busy:?}\n       {title:?} {text:?}");
    check(busy.starts_with("The online model") && text.contains("online model could not be reached") && (text.contains("network") || text.contains("internet")) && !text.contains("local model"), "Online with no network: the online model could not be reached, check the connection", &mut fails);

    let (busy, title, text) = ask(&ctl, &win, Some(test_config(DEAD_URL)));
    println!("     local, no server: busy {busy:?}\n       {title:?} {text:?}");
    check(busy.starts_with("The local model is planning your bidding") && text.contains("No local model: ") && !text.contains("online"), "Local with no server: the local model's words", &mut fails);

    for t in [&title, &text] {
        check(!t.to_lowercase().contains("claude") && !t.to_lowercase().contains("ollama"), "no product name in the texts", &mut fails);
    }
    println!("{} failures", fails.len());
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
