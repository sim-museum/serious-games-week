// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidding_systems::list_systems;
use biq_core::game::Phase;
use biq_ui::prefs::{self, Item, ITEMS};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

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

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn row(item: Item) -> i32 {
    ITEMS.iter().position(|i| *i == item).expect("row") as i32
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u8a_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_prefs_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "700");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_LLM", "local");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        for v in ["SGW_HOME", "SGW_PLAYER_DIR"] {
            std::env::remove_var(v);
        }
    }
    let toml = home.join(".config/sgw/bridge.toml");
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let env = paths::find_env().expect("the engine's data");
    let cfg_path = paths::find_config_dir(Some(&env.data_dir)).map(|d| d.join("B-PREFER.CFG"));
    let cfg_before = cfg_path.as_ref().and_then(|p| std::fs::read(p).ok());
    let systems = list_systems();
    check(systems.len() >= 3, &format!("{} bidding systems to choose from", systems.len()), &mut fails);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };

    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    let base = prefs::pairs(&ctl.shared.lock().unwrap());
    println!("starting values: {base:?}");
    ctl.open_prefs();
    check(win.get_pf_open() && slint::Model::row_count(&win.get_pf_rows()) == ITEMS.len(), "the Preferences page opens with one row per setting", &mut fails);
    check(!toml.exists(), "nothing is written before a change", &mut fails);
    shot("rust_prefs.png");

    let (ns2, ew2) = (systems[1].clone(), systems[2].clone());
    win.invoke_pf_picked(row(Item::NsSys), 1);
    win.invoke_pf_picked(row(Item::EwSys), 2);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.settings.side_names() == (ns2.clone(), ew2.clone()), &format!("systems per side: NS {ns2}, EW {ew2}"), &mut fails);
    }
    let flip = |item: Item| win.invoke_pf_toggled(row(item));
    let was = |k: &str| base.get(k).cloned().unwrap_or_default();
    flip(Item::SimBid);
    flip(Item::Alerts);
    flip(Item::BidInfo);
    flip(Item::SimLeads);
    flip(Item::Signal);
    flip(Item::Legacy);
    flip(Item::LogOn);
    win.invoke_pf_picked(row(Item::PlayMode), 1);
    win.invoke_pf_picked(row(Item::Conv), 1);
    win.invoke_pf_picked(row(Item::CardNs), 2);
    win.invoke_pf_picked(row(Item::CardEw), 4);
    win.invoke_pf_picked(row(Item::Smith), 2);
    win.invoke_pf_edited(row(Item::PauseMs), "250".into());
    let now = prefs::pairs(&ctl.shared.lock().unwrap());
    for (k, want) in [
        ("sim_bidding", (was("sim_bidding") != "true").to_string()),
        ("alert_marks", (was("alert_marks") != "true").to_string()),
        ("bid_info", (was("bid_info") != "true").to_string()),
        ("sim_leads", (was("sim_leads") != "true").to_string()),
        ("signalling", (was("signalling") != "true").to_string()),
        ("legacy_colors", (was("legacy_colors") != "true").to_string()),
        ("log_enabled", (was("log_enabled") != "true").to_string()),
        ("play_mode", "mc".to_string()),
        ("udca", "true".to_string()),
        ("carding_ns", "Upside-down".to_string()),
        ("carding_ew", "UDCA + Lavinthal".to_string()),
        ("smith_echo", "Reverse".to_string()),
        ("pause_ms", "250".to_string()),
    ] {
        check(now.get(k) == Some(&want), &format!("setting {k} changed to {want} (now {:?})", now.get(k)), &mut fails);
    }
    check(biq_core::bidder::bid_sim::enabled() == (now["sim_bidding"] == "true"), "the bidding simulation switch is live", &mut fails);
    check(biq_core::play::signals::is_enabled() == (now["signalling"] == "true"), "the signalling switch is live", &mut fails);
    check(biq_ui::view::legacy_colors() == (now["legacy_colors"] == "true"), "the deck colours follow Legacy colours", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.ai.is_some() == s.settings.ai_analysis, "the local model's queue exists exactly when AI analysis is on", &mut fails);
        check(s.trick_pause_ms == 250 && s.pause_enabled, "the trick pause is 250 ms", &mut fails);
        check(!prefs::rows(&s).is_empty() && win.get_pf_open(), "the page is still open", &mut fails);
    }
    {
        let s = ctl.shared.lock().unwrap();
        let r = &prefs::rows(&s)[row(Item::AnalysisModel) as usize];
        check(r.kind == 5 && r.label.starts_with("Language model: Local model (this PC).") && r.label.contains("week menu"), &format!("the AI row names the choice and where to change it: {}", r.label), &mut fails);
    }
    win.invoke_pf_picked(row(Item::AnalysisModel), 0);
    check(!toml.parent().unwrap().join("analysis.toml").exists(), "Bridge never writes the suite-wide setting", &mut fails);
    win.invoke_pf_edited(row(Item::PauseMs), "abc".into());
    check(win.get_pf_note().contains("whole number") && ctl.shared.lock().unwrap().trick_pause_ms == 250, "a bad pause is refused with a message and changes nothing", &mut fails);
    check(win.get_info_on() == (now["bid_info"] == "true"), "the bidding-information panel switch reaches the window", &mut fails);
    shot("rust_prefs_changed.png");
    let text = std::fs::read_to_string(&toml).unwrap_or_default();
    println!("--- bridge.toml ---\n{text}-------------------");
    check(text.contains("[prefs]") && text.contains("ns_system") && text.contains("pause_ms = 250") && text.contains("play_mode = \"mc\""), "the changes are written to ~/.config/sgw/bridge.toml", &mut fails);
    biq_ui::matchctl::save_choices(&biq_ui::matchctl::Choices { num_boards: 7, ..Default::default() });
    let text = std::fs::read_to_string(&toml).unwrap_or_default();
    check(text.contains("[match]") && text.contains("num_boards = 7") && text.contains("[prefs]"), "Match control and Preferences share the file without overwriting each other", &mut fails);
    win.invoke_pf_close();
    check(!win.get_pf_open(), "Close closes the page", &mut fails);
    ctl.shutdown();
    drop(ctl);
    drop(win);

    biq_core::bidder::bid_sim::set_enabled(was("sim_bidding") == "true");
    biq_core::play::signals::set_enabled(was("signalling") == "true");
    biq_ui::view::set_legacy_colors(was("legacy_colors") == "true");
    let win = MainWindow::new().expect("window 2");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    let again = prefs::pairs(&ctl.shared.lock().unwrap());
    check(again == now, "after a restart every setting holds", &mut fails);
    if again != now {
        println!("   before {now:?}\n   after  {again:?}");
    }
    check(biq_core::bidder::bid_sim::enabled() == (now["sim_bidding"] == "true") && biq_core::play::signals::is_enabled() == (now["signalling"] == "true") && biq_ui::view::legacy_colors() == (now["legacy_colors"] == "true"), "the process-wide switches and colours are applied at start", &mut fails);
    check(ctl.shared.lock().unwrap().pf.extra.bid_info == (now["bid_info"] == "true") && win.get_info_on() == (now["bid_info"] == "true"), "the panel switch holds", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.ai.is_some() && s.settings.ai_analysis, "AI analysis follows the suite-wide choice (Local here) after a restart", &mut fails);
        check(s.prefs_source.contains("bridge.toml"), "the page says the saved changes are over the file's values", &mut fails);
    }
    ctl.start();
    check(win.get_system_name().to_string().contains(&ns2), &format!("the next auction uses the chosen system (panel: {})", win.get_system_name()), &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.game.as_ref().map(|g| g.phase == Phase::Bidding).unwrap_or(false), "a board is dealt and bidding", &mut fails);
    }
    let log_off = ctl.shared.lock().unwrap().pf.extra.log_enabled == (was("log_enabled") != "true");
    check(log_off, "the hand-log switch holds", &mut fails);
    win.invoke_autoplay();
    let c2 = ctl.clone();
    let done = wait_until(std::time::Duration::from_secs(1200), move || c2.shared.lock().unwrap().game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false));
    check(done, "the board was played to its end", &mut fails);
    let logs = std::fs::read_dir(home.join("biq_log")).map(|r| r.count()).unwrap_or(0);
    let want_logs = ctl.shared.lock().unwrap().pf.extra.log_enabled;
    check((logs > 0) == want_logs, &format!("the hand log follows its switch (on: {want_logs}, files: {logs})"), &mut fails);
    shot("rust_prefs_after_restart.png");

    ctl.open_prefs();
    win.invoke_pf_defaults();
    let back = prefs::pairs(&ctl.shared.lock().unwrap());
    check(back == base, "Back to the file's values returns every setting to B-PREFER.CFG's", &mut fails);
    let text = std::fs::read_to_string(&toml).unwrap_or_default();
    check(!text.contains("[prefs]") && text.contains("[match]"), "and removes the saved changes (Match control's table stays)", &mut fails);
    let cfg_after = cfg_path.as_ref().and_then(|p| std::fs::read(p).ok());
    check(cfg_before == cfg_after, "B-PREFER.CFG was never written", &mut fails);
    ctl.shutdown();
    println!("{} failure(s)", fails.len());
    for f in &fails {
        println!("FAIL: {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
