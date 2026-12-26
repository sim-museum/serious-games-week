// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_core::models::*;
use biq_ui::together::Role;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

const SIZE: (u32, u32) = (1280, 800);
const TYPED: &str = "strong club, 16+ any shape";

type Ad = Rc<slint::platform::software_renderer::MinimalSoftwareWindow>;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn run_until(shows: &[Ctl], limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    let shows = shows.to_vec();
    timer.start(TimerMode::Repeated, Duration::from_millis(25), move || {
        for c in &shows {
            c.show();
        }
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
            return;
        }
        if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn phase(c: &Ctl) -> Option<Phase> {
    c.shared.lock().unwrap().game.as_ref().map(|g| g.phase)
}

fn calls(c: &Ctl) -> usize {
    c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0)
}

fn my_turn(c: &Ctl) -> bool {
    let s = c.shared.lock().unwrap();
    s.game.as_ref().is_some_and(|g| g.phase == Phase::Bidding && g.actor() == Actor::Human(g.human))
}

fn history(w: &MainWindow) -> Vec<String> {
    let m = w.get_history();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| format!("{} {} | {} | {}", r.who, r.bid, r.points, r.help)).collect()
}

fn shot(c: &Ctl, w: &MainWindow, ad: &Ad, size: (u32, u32), file: &Path, fails: &mut Vec<String>) {
    ad.set_size(slint::PhysicalSize::new(size.0, size.1));
    c.show();
    w.set_ya_card_open(false);
    match headless::render_png(ad, size.0, size.1, file) {
        Ok(()) => println!("ok   picture {}", file.display()),
        Err(e) => fails.push(format!("picture {}: {e}", file.display())),
    }
    ad.set_size(slint::PhysicalSize::new(SIZE.0, SIZE.1));
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let out = std::env::var("BIDBOX_SHOTS").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("bridge_bid_panel_net"));
    let tag = std::env::var("BIDBOX_TAG").unwrap_or_else(|_| "after".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut fails: Vec<String> = vec![];
    let _main = headless::install(SIZE.0, SIZE.1);
    let env = paths::find_env().expect("the game data");
    let names = ["Dan", "Ann", "Bob", "Cat"];
    let mut ps: Vec<(Ctl, MainWindow, Ad)> = vec![];
    for (i, name) in names.into_iter().enumerate() {
        headless::separate_next();
        let win = MainWindow::new().expect("window");
        let ad = headless::extra_window(i).expect("a window of its own");
        ad.set_size(slint::PhysicalSize::new(SIZE.0, SIZE.1));
        win.show().expect("show");
        let ctl = Ctl::new(&win, Ok(env.clone()), 5);
        ctl.start();
        ctl.shared.lock().unwrap().me_name = name.to_string();
        ps.push((ctl, win, ad));
    }
    let all: Vec<Ctl> = ps.iter().map(|p| p.0.clone()).collect();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    all[0].net_host_with("Dan", NORTH, port, "", vec![], false);
    for (i, seat) in [(1, EAST), (2, SOUTH), (3, WEST)] {
        all[i].net_join_seat(names[i], "127.0.0.1", port, "", Some(seat));
        let g = all[i].clone();
        let seated = run_until(&all, Duration::from_secs(10), move || {
            let s = g.shared.lock().unwrap();
            matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(x)) if x.connected && x.seat == Some(seat))
        });
        check(seated, &format!("{} is seated at {}", names[i], seat_to_char(seat)), &mut fails);
    }
    all[0].room_start();
    let a = all.clone();
    let dealt = run_until(&all, Duration::from_secs(20), move || a.iter().all(|c| phase(c) == Some(Phase::Bidding)));
    check(dealt, "all four have the first board", &mut fails);

    for (i, (c, w, _)) in ps.iter().enumerate() {
        c.show();
        check(w.get_bidding() && w.get_info_on(), &format!("(A) {}'s window draws the bidding-information panel during the auction", names[i]), &mut fails);
        check(!w.get_system_name().is_empty() && w.get_avail().row_count() > 0, &format!("(A) {}'s panel has the system and the available calls ({})", names[i], w.get_avail_title()), &mut fails);
    }

    let who = |all: &[Ctl]| all.iter().position(my_turn);
    let a = all.clone();
    run_until(&all, Duration::from_secs(10), move || who(&a).is_some());
    let Some(bi) = who(&all) else {
        check(false, "(B) somebody's turn to call", &mut fails);
        finish(&all, fails);
        return;
    };
    let bidder = [NORTH, EAST, SOUTH, WEST][bi];
    {
        let w = &ps[bi].1;
        w.set_alert_checked(true);
        w.set_explain_text(TYPED.into());
    }
    all[bi].human_call_now(Bid { level: 1, suit: Some(CLUBS), ..Default::default() });
    let a = all.clone();
    let seen = run_until(&all, Duration::from_secs(10), move || a.iter().all(|c| calls(c) >= 1));
    check(seen, &format!("(B) {}'s alerted 1♣ reached every table", names[bi]), &mut fails);
    for _ in 0..2 {
        let a = all.clone();
        run_until(&all, Duration::from_secs(10), move || who(&a).is_some());
        if let Some(i) = who(&all) {
            let n = calls(&all[i]);
            all[i].human_call_now(Bid { is_pass: true, ..Default::default() });
            let a = all.clone();
            run_until(&all, Duration::from_secs(10), move || a.iter().all(|c| calls(c) > n));
        }
    }
    for (i, (c, w, _)) in ps.iter().enumerate() {
        c.show();
        let seat = [NORTH, EAST, SOUTH, WEST][i];
        let rows = history(w);
        let row = rows.iter().find(|r| r.starts_with(&format!("{} ", seat_to_char(bidder)))).cloned().unwrap_or_default();
        let note = w.get_note_text().to_string();
        println!("   {} ({}): {:?}  note: {note}", names[i], seat_to_char(seat), rows);
        let partner = seat != bidder && seat_is_ns(seat) == seat_is_ns(bidder);
        check(w.get_bidding() && w.get_info_on(), &format!("(B) {}'s panel is up after three calls", names[i]), &mut fails);
        if partner {
            check(!row.contains(TYPED) && !note.contains(TYPED), &format!("(B) {} (the bidder's partner) is not told the typed explanation ({row})", names[i]), &mut fails);
            check(!row.trim_end().ends_with('|'), &format!("(B) ... and reads the system's meaning of partner's call ({row})"), &mut fails);
        } else {
            check(row.contains(TYPED), &format!("(B) {} ({}) reads the typed explanation in the panel ({row})", names[i], if seat == bidder { "the bidder" } else { "an opponent" }), &mut fails);
            check(note.contains(TYPED), &format!("(B) ... and in the note box ({note})"), &mut fails);
        }
    }
    for (i, file_seat) in [(2usize, "south"), (1, "east")] {
        let (c, w, ad) = &ps[i];
        for (wd, ht) in [(1920u32, 1080u32), (1280, 800)] {
            shot(c, w, ad, (wd, ht), &out.join(format!("{tag}_{file_seat}_{wd}x{ht}.png")), &mut fails);
        }
    }

    all[0].set_aids_rule(true);
    let a = all.clone();
    run_until(&all, Duration::from_secs(5), move || a.iter().skip(1).all(|c| biq_ui::table_aids::ruled_off(&c.shared.lock().unwrap())));
    for (i, (c, w, _)) in ps.iter().enumerate() {
        c.show();
        check(w.get_bidding() && w.get_info_on(), &format!("(C) host's aids off: {}'s panel stays", names[i]), &mut fails);
    }
    all[0].set_aids_rule(false);

    for c in &all {
        c.net_leave_quiet();
    }
    run_until(&all, Duration::from_millis(400), || false);
    all[2].new_deal();
    let b = all[2].clone();
    run_until(&all, Duration::from_secs(5), move || phase(&b) == Some(Phase::Bidding));
    all[2].show();
    let w = &ps[2].1;
    check(all[2].shared.lock().unwrap().net.is_none() && w.get_bidding() && w.get_info_on() && w.get_avail().row_count() > 0, "(D) single play: the panel is up", &mut fails);
    shot(&all[2], w, &ps[2].2, (1280, 800), &out.join(format!("{tag}_single_1280x800.png")), &mut fails);
    finish(&all, fails);
}

fn finish(all: &[Ctl], fails: Vec<String>) {
    for c in all {
        c.shutdown();
    }
    if fails.is_empty() {
        println!("bid_panel_net: all checks passed");
        biq_core::game::exit_clean(0);
    }
    println!("bid_panel_net: {} failed:", fails.len());
    for f in &fails {
        println!("  - {f}");
    }
    biq_core::game::exit_clean(1);
}
