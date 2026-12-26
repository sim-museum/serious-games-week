// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Outcome, Phase, SideConv};
use biq_core::models::*;
use biq_ui::matchctl::{Choices, Scoring};
use biq_ui::together::Role;
use biq_ui::{headless, paths, Ctl, MainWindow, State};
use slint::{ComponentHandle, Timer, TimerMode};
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

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    l.local_addr().unwrap().port()
}

fn guest_counts(s: &State) -> [usize; 4] {
    let mut out = [0; 4];
    if let Some(g) = s.game.as_ref() {
        for i in 0..4 {
            out[i] = g.board.hands[i].as_ref().map(|h| h.cards.len()).unwrap_or(0);
        }
    }
    out
}

fn host_table_systems(s: &State) -> Option<(String, String)> {
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => Some(h.table.settings.side_names()),
        _ => None,
    }
}

fn host_table_agreements(s: &State) -> Option<(bool, Option<SideConv>)> {
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => Some((h.table.settings.udca, h.table.settings.conv)),
        _ => None,
    }
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let env = paths::find_env().expect("the game data");
    let win_h = MainWindow::new().expect("host window");
    win_h.show().expect("show");
    let host = Ctl::new(&win_h, Ok(env.clone()), 5);
    host.start();
    let win_g = MainWindow::new().expect("guest window");
    win_g.show().expect("show");
    let guest = Ctl::new(&win_g, Ok(env.clone()), 5);
    guest.start();

    guest.set_system(0, "TwoOverOne");
    guest.set_system(1, "TwoOverOne");
    guest.prefs_change(&[("udca", "false".to_string())]);
    host.set_system(0, "Precision90M");
    host.set_system(1, "Precision90M");
    host.prefs_change(&[("udca", "false".to_string())]);

    let port = free_port();
    host.net_host_with("Dan", NORTH, port, "", vec![EAST, WEST], false);
    guest.net_join_seat("Ann", "127.0.0.1", port, "", Some(SOUTH));
    let g = guest.clone();
    let seated = wait_until(Duration::from_secs(10), move || {
        let s = g.shared.lock().unwrap();
        matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(x)) if x.connected && x.seat == Some(SOUTH))
    });
    check(seated, "the guest is seated at South of the host's table", &mut fails);
    host.room_start();
    let g = guest.clone();
    let dealt = wait_until(Duration::from_secs(15), move || g.shared.lock().unwrap().game.as_ref().is_some_and(|x| x.phase == Phase::Bidding));
    check(dealt, "the guest has the host's first board", &mut fails);
    let board = guest.shared.lock().unwrap().game.as_ref().map(|x| x.board.board_number).unwrap_or(-1);
    {
        let s = guest.shared.lock().unwrap();
        check(s.settings.side_names() == ("Precision90M".into(), "Precision90M".into()), &format!("(0) the guest bids with the host's systems ({:?})", s.settings.side_names()), &mut fails);
        check(s.host_rules().is_some(), "(0) the guest has the host's table rules", &mut fails);
        check(guest_counts(&s) == [0, 0, 13, 0], &format!("(0) the guest holds its own hand only ({:?})", guest_counts(&s)), &mut fails);
    }

    host.set_system(1, "StandardAcol");
    check(host_table_systems(&host.shared.lock().unwrap()) == Some(("Precision90M".into(), "StandardAcol".into())), "(1) the host's computer bids East-West's new system from its next call", &mut fails);
    let g = guest.clone();
    let follows = wait_until(Duration::from_secs(5), move || g.shared.lock().unwrap().settings.side_names().1 == "StandardAcol");
    check(follows, "(1) the guest has the host's new East-West system at once", &mut fails);
    {
        let s = guest.shared.lock().unwrap();
        check(s.game.as_ref().map(|x| x.board.board_number) == Some(board), "(1) ... on the same board (no new deal)", &mut fails);
        let c = guest_counts(&s);
        check(c[NORTH as usize] == 0 && c[EAST as usize] == 0 && c[WEST as usize] == 0, &format!("(1) ... and still sees no other hand ({c:?})", ), &mut fails);
    }

    host.prefs_change(&[("udca", "true".to_string())]);
    let g = guest.clone();
    let follows = wait_until(Duration::from_secs(5), move || g.shared.lock().unwrap().settings.udca);
    check(follows, "(2) the guest has the host's upside-down signals at once", &mut fails);
    check(host_table_agreements(&host.shared.lock().unwrap()).is_some_and(|a| a.0), "(2) the host's computer signals upside-down from its next card", &mut fails);
    let conv = SideConv { att_up: [true, false], cnt_up: [true, false], lead: Default::default() };
    {
        let mut s = host.shared.lock().unwrap();
        s.settings.conv = Some(conv);
    }
    host.show();
    let g = guest.clone();
    let follows = wait_until(Duration::from_secs(5), move || g.shared.lock().unwrap().settings.conv == Some(conv));
    check(follows, "(2) the guest has the host's lead and signal conventions at once", &mut fails);
    guest.prefs_change(&[("udca", "false".to_string())]);
    {
        let mut s = guest.shared.lock().unwrap();
        check(s.settings.udca, "(2) the guest cannot change the signalling while seated", &mut fails);
        check(s.note.hint == "Lead and signal agreements are set by the host.", &format!("(2) ... and is told so: {}", s.note.hint), &mut fails);
        s.lead_apply();
        check(s.settings.conv == Some(conv) && s.settings.udca, "(2) nor from the Lead & signals dialog", &mut fails);
    }

    host.match_apply(Choices { scoring: Scoring::Mp, ..Default::default() }).expect("a Pairs match");
    host.show();
    let g = guest.clone();
    let follows = wait_until(Duration::from_secs(5), move || g.shared.lock().unwrap().table.method == "Pairs");
    check(follows, "(3) the guest scores the host's Pairs match at once", &mut fails);
    {
        let mut s = guest.shared.lock().unwrap();
        check(s.scores.view == 1, "(3) ... its score page shows matchpoints", &mut fails);
        check(s.game.as_ref().map(|x| x.board.board_number) == Some(board), "(3) ... on the same board", &mut fails);
        let row = biq_ui::scoretab::Row { board_number: 1, pavlicek: String::new(), dealer: NORTH, vul: Vulnerability::None, contract: None, declarer: None, tricks: 0, ns: 0, ew: 0, ns_system: String::new(), ew_system: String::new(), imps: None, mp: None, closed: false, run: None };
        s.table.rows.push(row);
    }
    host.match_apply(Choices { scoring: Scoring::Rubber, ..Default::default() }).expect("a Rubber match");
    host.show();
    let g = guest.clone();
    let follows = wait_until(Duration::from_secs(5), move || g.shared.lock().unwrap().table.method == "Rubber");
    check(follows, "(3) the guest has the host's new Rubber match at once", &mut fails);
    {
        let mut s = guest.shared.lock().unwrap();
        check(s.table.rows.is_empty(), "(3) ... with a fresh score table (the host's new match did not keep the old one)", &mut fails);
        let blank = s.mc.rubbers.card_text();
        let mut gm = s.game.clone().expect("the board");
        gm.phase = Phase::Done;
        gm.outcome = Some(Outcome { contract: Some(Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: SOUTH }), declarer_tricks: 10, ns_score: 420, ew_score: -420 });
        let live = s.game.replace(gm);
        s.rubber_feed();
        check(s.mc.rubbers.card_text() != blank, "(3) ... and its finished hands score on a Rubber scorecard", &mut fails);
        s.game = live;
    }

    guest.net_leave_quiet();
    {
        let s = guest.shared.lock().unwrap();
        check(s.settings.side_names() == ("TwoOverOne".into(), "TwoOverOne".into()), &format!("(4) leaving brings back the guest's own systems ({:?})", s.settings.side_names()), &mut fails);
        check(!s.settings.udca && s.settings.conv.is_none(), "(4) ... and its own lead and signal agreements", &mut fails);
    }

    host.net_leave_quiet();
    host.shutdown();
    guest.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
