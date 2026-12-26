// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Outcome, Phase, Settings};
use biq_core::models::*;
use biq_net::host::HostTable;
use biq_net::server::{Server, ServerConfig};
use biq_ui::matchctl::{Choices, Scoring};
use biq_ui::together::Role;
use biq_ui::{headless, paths, Ctl, MainWindow, State};
use slint::{ComponentHandle, Timer, TimerMode};
use std::rc::Rc;
use std::sync::Arc;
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

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    l.local_addr().unwrap().port()
}

fn finish_board(s: &mut State, env: &biq_core::game::Env) {
    let g = s.game.get_or_insert_with(|| Game::new_board(env, 3).expect("board 3"));
    g.phase = Phase::Done;
    g.outcome = Some(Outcome { contract: Some(Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: SOUTH }), declarer_tricks: 10, ns_score: 420, ew_score: -420 });
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env().expect("the game data");
    let ctl = Ctl::new(&win, Ok(env.clone()), 5);
    ctl.start();

    ctl.match_prepare(Choices { scoring: Scoring::Rubber, ..Default::default() }).expect("a solo Rubber match");
    ctl.set_system(0, "SAYC");
    ctl.set_system(1, "SAYC");
    let blank_card = {
        let mut s = ctl.shared.lock().unwrap();
        let blank = s.mc.rubbers.card_text();
        finish_board(&mut s, &env);
        s.rubber_feed();
        check(s.mc.rubbers.card_text() != blank, "(control) a solo Rubber session scores a finished board", &mut fails);
        check(!s.closed_on(), "(control) the solo Rubber match plays no closed room", &mut fails);
        check(s.settings.side_names() == ("SAYC".into(), "SAYC".into()), "(control) the window's own systems are SAYC / SAYC", &mut fails);
        blank
    };

    let port = free_port();
    let mut cfg = ServerConfig::new("Dan", NORTH);
    cfg.port = port;
    let server = Arc::new(Server::start(cfg).expect("the host starts").0);
    let mut hs = Settings::default();
    hs.prefs.ns_bidding_system = Some("Precision90M".into());
    hs.prefs.ew_bidding_system = Some("StandardAcol".into());
    let mut host = HostTable::new(server.clone(), env.clone(), hs, Some(NORTH));

    ctl.net_join_seat("Ann", "127.0.0.1", port, "", Some(SOUTH));
    let c = ctl.clone();
    let seated = wait_until(Duration::from_secs(10), move || {
        let s = c.shared.lock().unwrap();
        matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(g)) if g.connected && g.seat == Some(SOUTH))
    });
    check(seated, "the guest is seated at South of the host's table", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        check(s.mc.session.is_none(), "(1) joining clears the window's solo match", &mut fails);
        check(s.mc.rubbers.card_text() == blank_card, "(1) the solo Rubber scorecard is cleared", &mut fails);
        check(s.closed_on(), "(1) the comparison is no longer the solo match's", &mut fails);
        let before = s.mc.rubbers.card_text();
        finish_board(&mut s, &env);
        s.rubber_feed();
        check(s.mc.rubbers.card_text() == before, "(1) a finished board at the table scores nothing on the old Rubber session", &mut fails);
        s.game = None;
    }

    host.deal(Game::new_board(&env, 7).expect("board 7"));
    let c = ctl.clone();
    let dealt = wait_until(Duration::from_secs(10), move || c.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.board_number == 7));
    check(dealt, "the guest has the host's board 7", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.settings.side_names() == ("Precision90M".into(), "StandardAcol".into()), &format!("(2) the guest bids with the host's systems ({:?})", s.settings.side_names()), &mut fails);
        let kv = biq_ui::prefs::pairs(&s);
        check(kv.get("ns_system").map(String::as_str) == Some("SAYC") && kv.get("ew_system").map(String::as_str) == Some("SAYC"), "(2) the settings file keeps the guest's own systems", &mut fails);
    }
    ctl.set_system(0, "TwoOverOne");
    {
        let s = ctl.shared.lock().unwrap();
        check(s.settings.side_names().0 == "Precision90M", "(2) the guest cannot change the system while seated", &mut fails);
        check(s.note.hint == "Bidding systems are set by the host.", &format!("(2) ... and is told so: {}", s.note.hint), &mut fails);
    }
    ctl.prefs_change(&[("ew_system", "TwoOverOne".to_string())]);
    check(ctl.shared.lock().unwrap().settings.side_names().1 == "StandardAcol", "(2) nor from the settings page", &mut fails);

    ctl.net_leave_quiet();
    check(ctl.shared.lock().unwrap().settings.side_names() == ("SAYC".into(), "SAYC".into()), "(2) leaving the table brings back the guest's own systems", &mut fails);

    server.stop();
    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
