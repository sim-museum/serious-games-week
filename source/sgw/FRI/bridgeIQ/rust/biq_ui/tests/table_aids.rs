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

const SIZE: (u32, u32) = (1280, 820);

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn act(c: &Ctl) -> bool {
    enum Mv {
        Call(Bid),
        Card(Card),
    }
    let mv = {
        let s = c.shared.lock().unwrap();
        if s.net.is_none() {
            return false;
        }
        let Some(g) = s.game.as_ref() else { return false };
        match (g.phase, g.actor()) {
            (Phase::Bidding, Actor::Human(_)) => {
                let bid = g.board.auction.iter().any(|b| !b.is_pass && !b.is_double && !b.is_redouble);
                Some(Mv::Call(if bid { Bid { is_pass: true, ..Default::default() } } else { Bid { level: 1, suit: Some(NOTRUMP), ..Default::default() } }))
            }
            (Phase::Play, Actor::Human(_)) => g.legal_plays().first().copied().map(Mv::Card),
            _ => None,
        }
    };
    match mv {
        Some(Mv::Call(b)) => c.net_human_call(b),
        Some(Mv::Card(k)) => c.net_human_card(k),
        None => false,
    }
}

fn run_until(shows: &[Ctl], movers: &[Ctl], limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    let (shows, movers) = (shows.to_vec(), movers.to_vec());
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
            return;
        }
        for m in &movers {
            act(m);
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn badges(w: &MainWindow) -> Vec<String> {
    let m = w.get_aid_badges();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect()
}

fn rows(w: &MainWindow) -> Vec<String> {
    let m = w.get_aid_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| format!("{}: {}", r.name, r.text)).collect()
}

fn table_words(w: &MainWindow) -> String {
    [w.get_north_label(), w.get_east_label(), w.get_south_label(), w.get_west_label(), w.get_status_text(), w.get_note_text(), w.get_deal_text(), w.get_systems_text()]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn face_up(w: &MainWindow) -> Vec<i32> {
    [w.get_north(), w.get_east(), w.get_south(), w.get_west()].iter().flat_map(|m| (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|c| c.code).collect::<Vec<_>>()).collect()
}

fn board(c: &Ctl) -> Option<(i64, Phase)> {
    c.shared.lock().unwrap().game.as_ref().map(|g| (g.board.board_number, g.phase))
}

fn shown(c: &Ctl, key: &str) -> Vec<String> {
    c.shared.lock().unwrap().aid_board.shown_of(key).into_iter().collect()
}

fn shot(c: &Ctl, w: &MainWindow, ad: &slint::platform::software_renderer::MinimalSoftwareWindow, out: &Path, file: &str, fails: &mut Vec<String>) {
    c.show();
    w.set_ya_card_open(false);
    match headless::render_png(ad, SIZE.0, SIZE.1, &out.join(file)) {
        Ok(()) => println!("ok   picture {}", out.join(file).display()),
        Err(e) => fails.push(format!("picture {file}: {e}")),
    }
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
    let out = std::env::var("AIDS_SHOTS").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("bridge_table_aids"));
    std::fs::create_dir_all(&out).unwrap();
    let mut fails: Vec<String> = vec![];
    let _main = headless::install(SIZE.0, SIZE.1);
    let env = paths::find_env().expect("the game data");
    let mut ps: Vec<(Ctl, MainWindow, Rc<slint::platform::software_renderer::MinimalSoftwareWindow>)> = vec![];
    for (i, name) in ["Dan", "Ann"].into_iter().enumerate() {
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
    let (host, win_h, ad_h) = (ps[0].0.clone(), ps[0].1.clone_strong(), ps[0].2.clone());
    let (guest, win_g, ad_g) = (ps[1].0.clone(), ps[1].1.clone_strong(), ps[1].2.clone());
    let both = vec![host.clone(), guest.clone()];
    {
        let mut s = guest.shared.lock().unwrap();
        s.pf.extra.sig_warn = true;
        s.pf.extra.bid_info = true;
    }

    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.net_host_with("Dan", NORTH, port, "", vec![EAST, WEST], false);
    guest.net_join_seat("Ann", "127.0.0.1", port, "", Some(SOUTH));
    let g = guest.clone();
    let seated = run_until(&both, &[], Duration::from_secs(10), move || {
        let s = g.shared.lock().unwrap();
        matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(x)) if x.connected && x.seat == Some(SOUTH))
    });
    check(seated, "the guest is seated at South", &mut fails);
    host.show();
    check(win_h.get_room_aids_rule() == 1, "the host's waiting room has its aids box (allowed): a table rule", &mut fails);
    host.room_start();
    let g = guest.clone();
    let dealt = run_until(&both, &[], Duration::from_secs(15), move || board(&g).is_some_and(|b| b.1 == Phase::Bidding));
    check(dealt, "the guest has the first board", &mut fails);
    let b1 = board(&host).map(|b| b.0).unwrap_or(-1);
    {
        let s = guest.shared.lock().unwrap();
        check(!s.pf.extra.sig_warn, "a new board: Ann's signal warning is off", &mut fails);
        check(s.pf.extra.bid_info, "BIDBOX-1219: Ann's bidding information panel stays on (not an aid)", &mut fails);
    }
    check(win_g.get_info_on() && win_g.get_bidding(), "BIDBOX-1219: Ann's window draws the bidding-information panel during the auction", &mut fails);

    guest.shared.lock().unwrap().fm.u.infer_on = true;
    host.shared.lock().unwrap().ai_hint_on = true;
    let h = host.clone();
    let told = run_until(&both, &[], Duration::from_secs(5), move || shown(&h, "S") == vec!["infer".to_string()]);
    check(told, &format!("(A) the host's record has Ann's auction inferences ({:?})", shown(&host, "S")), &mut fails);
    let g = guest.clone();
    let told = run_until(&both, &[], Duration::from_secs(5), move || shown(&g, "N") == vec!["ai_hint".to_string()]);
    check(told, &format!("(A) Ann's record has Dan's AI hint ({:?})", shown(&guest, "N")), &mut fails);
    check(badges(&win_h).is_empty() && rows(&win_h).is_empty(), &format!("(A) Dan's window: no dot, no aids line ({:?} {:?})", badges(&win_h), rows(&win_h)), &mut fails);
    check(badges(&win_g).is_empty() && rows(&win_g).is_empty(), &format!("(A) Ann's window: no dot, no aids line ({:?} {:?})", badges(&win_g), rows(&win_g)), &mut fails);
    let words = table_words(&win_h);
    check(!words.to_lowercase().contains("inference") && !words.to_lowercase().contains("aid"), &format!("(A) Dan's labels and status lines say nothing of Ann's aid ({words})"), &mut fails);
    let words = table_words(&win_g);
    check(!words.to_lowercase().contains("hint") && !words.to_lowercase().contains("aid"), &format!("(A) Ann's labels and status lines say nothing of Dan's aid ({words})"), &mut fails);
    check(win_h.get_score_aids().is_empty() && win_g.get_score_aids().is_empty(), "(A) no \"Aids used\" during the board", &mut fails);
    check(guest.shared.lock().unwrap().fm.u.infer_on && !host.shared.lock().unwrap().fm.u.infer_on, "(A) each person's own switch is their own", &mut fails);
    guest.eval_run(true);
    let h = host.clone();
    let told = run_until(&both, &[], Duration::from_secs(5), move || shown(&h, "S").contains(&"evaluate".to_string()));
    check(told, &format!("(A) Evaluate during the board is in the host's record ({:?})", shown(&host, "S")), &mut fails);
    check(badges(&win_h).is_empty() && rows(&win_h).is_empty(), "(A) ... and still nothing in Dan's window", &mut fails);
    let g = guest.clone();
    run_until(&both, &[], Duration::from_secs(60), move || g.shared.lock().unwrap().note.hint.is_empty());
    win_g.set_overlay_open(false);
    shot(&host, &win_h, &ad_h, &out, "bridge_aids_host_window_sees_nothing.png", &mut fails);
    shot(&guest, &win_g, &ad_g, &out, "bridge_aids_guest_window_own_inferences.png", &mut fails);

    let (ann_cards, east_cards) = {
        let s = host.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let codes = |seat: Seat| -> Vec<i32> { g.hand(seat).iter().map(|c| c.code52() as i32).collect() };
        (codes(SOUTH), codes(EAST))
    };
    {
        let mut s = host.shared.lock().unwrap();
        let e = s.epoch;
        s.pf.extra.all_hands = Some(e);
    }
    host.show();
    let open = face_up(&win_h);
    check(!ann_cards.is_empty() && !ann_cards.iter().any(|c| open.contains(c)), "(F) Open All Hands in Dan's window leaves Ann's hand closed", &mut fails);
    check(east_cards.iter().all(|c| open.contains(c)), "(F) ... and opens the computer's East hand as before", &mut fails);
    shot(&host, &win_h, &ad_h, &out, "bridge_aids_host_open_all_hands_not_ann.png", &mut fails);
    host.shared.lock().unwrap().pf.extra.all_hands = None;
    win_h.set_eval_sel((SOUTH * 4 + SOUTH) as i32);
    host.eval_run(false);
    let note = host.shared.lock().unwrap().note.hint.clone();
    check(note == format!("Evaluate: {}", biq_ui::table_aids::EVAL_OWN), &format!("(F) Dan's Evaluate as Ann's seat is refused ({note})"), &mut fails);
    {
        let s = host.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let pb = biq_ui::table_aids::public_board(&s, &g.board);
        check(pb.hand(SOUTH).is_some_and(|h| h.cards.is_empty()) && pb.hand(EAST).map(|h| h.cards.len()) == g.board.hand(EAST).map(|h| h.cards.len()), "(F) the board Evaluate and the analysis view read has no cards for Ann (the computer's as before)", &mut fails);
        let v = biq_core::hand_evaluation::evaluate(&env.data_dir, &env.sys_dir, &pb, NORTH, SOUTH, None, None, 40, 1, 2.0, usize::MAX);
        check(!v.exact && v.hand.is_none(), &format!("(F) Evaluate North about South: no exact hand ({} samples)", v.samples), &mut fails);
        let hv = biq_ui::table_aids::own_view(&g.snapshot(), NORTH);
        check([SOUTH, EAST, WEST].iter().all(|x| hv.hand(*x).is_none_or(|h| h.cards.is_empty())), "(F) Dan's Hint reads his own hand only", &mut fails);
    }
    host.dd_analysis();
    check(win_h.get_overlay_text() == biq_ui::table_aids::AFTER_BOARD, "(F) the double-dummy table of the position waits until the board is over", &mut fails);
    win_h.set_overlay_open(false);
    let saved = biq_ui::commands_extra::chosen(&mut host.shared.lock().unwrap(), biq_ui::commands_extra::FB_SAVE_DEALS, &out.join("deals-test.pbn"));
    check(saved.is_err() && !out.join("deals-test.pbn").exists(), "(F) the deal is not saved as PBN during the board", &mut fails);

    let (h, g) = (host.clone(), guest.clone());
    let done = run_until(&both, &both, Duration::from_secs(120), move || [&h, &g].iter().all(|c| board(c).is_some_and(|b| b.0 == b1 && b.1 == Phase::Done)));
    check(done, "(B) Dan and Ann play the board to its end", &mut fails);
    let (h, g) = (host.clone(), guest.clone());
    run_until(&both, &[], Duration::from_secs(5), move || !h.shared.lock().unwrap().fm.u.infer_on && !g.shared.lock().unwrap().note.thinking);
    let aids_h = win_h.get_score_aids().to_string();
    let aids_g = win_g.get_score_aids().to_string();
    println!("   Dan's score screen: {aids_h}");
    println!("   Ann's score screen: {aids_g}");
    let at = format!("board {b1}, the auction");
    for (who, t) in [("Dan", &aids_h), ("Ann", &aids_g)] {
        check(t.starts_with("Aids used: "), &format!("(B) {who}'s score screen has its \"Aids used\" lines"), &mut fails);
        check(t.contains("Ann had auction inferences on from ") && t.contains(&at), &format!("(B) {who}'s says when Ann had the auction inferences on"), &mut fails);
        check(t.contains("Ann had Evaluate during the board on"), &format!("(B) {who}'s says Ann asked Evaluate during the board"), &mut fails);
        check(t.contains("Dan had AI hint on "), &format!("(B) {who}'s says when Dan had the AI hint on"), &mut fails);
        check(!t.contains("bidding information"), &format!("(B) {who}'s names no bidding information (BIDBOX-1219: not an aid)"), &mut fails);
        check(!t.contains("signal warning"), &format!("(B) {who}'s has no signal warning: Ann's own setting went off when she sat down"), &mut fails);
    }
    check(win_g.get_score_open() || win_h.get_score_open(), "(B) the score screen is up after the board", &mut fails);
    win_g.set_score_open(true);
    shot(&guest, &win_g, &ad_g, &out, "bridge_aids_after_board_score_screen.png", &mut fails);
    let section: Vec<String> = host.shared.lock().unwrap().log_extras().sections.iter().filter(|s| s.label == "Aids used").flat_map(|s| s.paragraphs.clone()).collect();
    println!("   board log section: {section:?}");
    check(section.iter().any(|p| p.starts_with("Ann had auction inferences on from ") && p.contains(&at)), "(B) the board log says when Ann used the inferences", &mut fails);
    check(section.iter().any(|p| p.starts_with("So far: ")), "(B) ... and the session so far", &mut fails);
    check(aids_h.lines().count() >= 3 && !aids_h.contains("So far"), "(B) the score screen has one line per stretch (the session so far is in the log)", &mut fails);
    {
        let mut s = host.shared.lock().unwrap();
        let e = s.epoch;
        s.pf.extra.all_hands = Some(e);
    }
    guest.shared.lock().unwrap().fm.u.infer_on = true;
    let t0 = Instant::now();
    run_until(&both, &[], Duration::from_secs(2), move || t0.elapsed() > Duration::from_millis(800));
    let after: Vec<Vec<String>> = vec![shown(&host, "N"), shown(&host, "S"), shown(&guest, "N"), shown(&guest, "S")];
    check(after.iter().all(|v| v.is_empty()), &format!("(B) aids turned on after the board are not counted ({after:?})"), &mut fails);
    check(biq_ui::table_aids::my_ids(&host.shared.lock().unwrap()).is_empty(), "(B) Dan's all hands after the board is no aid", &mut fails);
    let aids_h2 = win_h.get_score_aids().to_string();
    check(aids_h2 == aids_h, &format!("(B) the score screen gains nothing from after the board: {aids_h2}"), &mut fails);

    host.new_deal();
    guest.new_deal();
    let (h, g) = (host.clone(), guest.clone());
    let next = run_until(&both, &[], Duration::from_secs(20), move || [&h, &g].iter().all(|c| board(c).is_some_and(|b| b.0 != b1 && b.1 == Phase::Bidding)));
    check(next, "(C) the vote dealt the next board on both", &mut fails);
    let (h, g) = (host.clone(), guest.clone());
    run_until(&both, &[], Duration::from_secs(3), move || shown(&h, "S").is_empty() && shown(&g, "N").is_empty());
    {
        let s = guest.shared.lock().unwrap();
        check(!s.fm.u.infer_on && !s.eval_on && !s.pf.extra.sig_warn, "(C) Ann's aids are off with the new board", &mut fails);
        check(s.pf.extra.bid_info, "(C) BIDBOX-1219: her bidding-information panel stays on", &mut fails);
    }
    check(!host.shared.lock().unwrap().ai_hint_on, "(C) Dan's too", &mut fails);
    check(shown(&host, "S").is_empty() && shown(&guest, "N").is_empty(), &format!("(C) both records have every aid off ({:?} {:?})", shown(&host, "S"), shown(&guest, "N")), &mut fails);
    let rep = biq_ui::table_aids::board_report(&host.shared.lock().unwrap());
    check(rep.first().map(|l| l.as_str()) == Some("Nobody used an aid in this board."), &format!("(C) nothing carries into the new board's record ({rep:?})"), &mut fails);

    guest.shared.lock().unwrap().fm.u.infer_on = true;
    guest.show();
    host.set_aids_rule(true);
    let g = guest.clone();
    let obeyed = run_until(&both, &[], Duration::from_secs(5), move || {
        let s = g.shared.lock().unwrap();
        biq_ui::table_aids::ruled_off(&s) && !s.fm.u.infer_on
    });
    check(obeyed, "(D) Ann's aids go off at the host's rule", &mut fails);
    check(rows(&win_g) == vec!["Host: aids off for everyone".to_string()], &format!("(D) the rule shows at Ann's table ({:?})", rows(&win_g)), &mut fails);
    check(rows(&win_h) == vec!["Host: aids off for everyone".to_string()], &format!("(D) ... and at Dan's ({:?})", rows(&win_h)), &mut fails);
    check(win_g.get_room_aids_rule() == 2, "(D) the guest's rule box says off", &mut fails);
    let g = guest.clone();
    run_until(&both, &both, Duration::from_secs(20), move || {
        let s = g.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|x| x.phase == Phase::Bidding && x.to_act == SOUTH)
    });
    guest.hint();
    check(guest.shared.lock().unwrap().note.hint == biq_ui::table_aids::RULED_OFF, "(D) Ann's Hint is refused", &mut fails);
    host.set_aids_rule(false);

    host.net_leave_quiet();
    guest.net_leave_quiet();
    run_until(&both, &[], Duration::from_millis(400), || false);
    {
        let s = guest.shared.lock().unwrap();
        check(s.pf.extra.sig_warn && s.pf.extra.bid_info && s.aids_kept.is_none(), "(E) off the table Ann's own signal warning and bidding information are back", &mut fails);
    }
    guest.new_deal();
    {
        let mut s = guest.shared.lock().unwrap();
        s.fm.u.infer_on = true;
    }
    guest.new_deal();
    run_until(&both, &[], Duration::from_millis(300), || false);
    {
        let s = guest.shared.lock().unwrap();
        check(s.net.is_none() && s.fm.u.infer_on && s.pf.extra.bid_info && s.pf.extra.sig_warn, "(E) single play: the aids stay on from deal to deal", &mut fails);
    }
    check(badges(&win_g).is_empty() && rows(&win_g).is_empty() && win_g.get_score_aids().is_empty(), "(E) single play: no dots, no lines", &mut fails);

    host.shutdown();
    guest.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
