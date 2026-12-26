// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::time::{Duration, Instant};

use kramnik::Color;
use kramnik::net::{Event, Link};
use serde_json::json;
use slint::{ComponentHandle, Model};

fn badge_aids(win: &kramnik_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_badges();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|b| format!("{}:{}", b.name, b.aid)).collect()
}

fn strip(win: &kramnik_ui::MainWindow) -> Vec<String> {
    let m = win.get_aid_rows();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|r| format!("{}: {}", r.name, r.text)).collect()
}

#[test]
fn the_guests_aids_are_told_to_nobody_until_after_the_game() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_table_aids_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let out = std::env::var("AIDS_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("kramnik_table_aids"));
    std::fs::create_dir_all(&out).unwrap();
    let (w, hh) = (1600u32, 960u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("tableaids"));
        a.preset = 1;
        a.aids.on = [false; 8];
        a.aids.coach = false;
        a.seat_colour = "orange".into();
        assert!(a.start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
        a.room_ready();
    }
    let port = st.borrow().net_port();
    let mut guest = Link::new("Bo", "", None);
    let rx = guest.events();
    guest.offer_room();
    guest.join("127.0.0.1", port);
    let mut host_ids: Option<Vec<String>> = None;
    let mut started = false;
    let mut pump = |secs: u64, what: &str, done: &dyn Fn(&kramnik_ui::MainWindow) -> bool, host_ids: &mut Option<Vec<String>>, started: &mut bool| {
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            while let Ok(e) = rx.try_recv() {
                match e {
                    Event::Room(_) => guest.send_ready(true),
                    Event::Started(_) => *started = true,
                    Event::Aids(ids) => *host_ids = Some(ids),
                    _ => {}
                }
            }
            kramnik_ui::pump_ui(&win, &st);
            kramnik_ui::refresh(&win, &st);
            if *started && done(&win) {
                return;
            }
            assert!(Instant::now() < end, "timed out waiting for {what}: badges {:?}, strip {:?}", badge_aids(&win), strip(&win));
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let bo = || st.borrow().aid_board.text_of("b");
    let nothing_shown = |w: &kramnik_ui::MainWindow| {
        let line = w.get_aids_line().to_string();
        assert!(badge_aids(w).is_empty() && strip(w).is_empty(), "no dot, no line: {:?} {:?}", badge_aids(w), strip(w));
        assert!(line.is_empty() || line.starts_with("Your aids (only you see them): "), "the aids line is the host's own: {line}");
        assert!(!line.contains("suggested") && !line.contains("evaluation") && !line.contains("move hints"), "{line}");
    };
    pump(10, "the game and the not-told guest", &|_| bo() == "not told (an older version)", &mut host_ids, &mut started);
    nothing_shown(&win);
    pump(5, "the host's aids at the guest", &|_| true, &mut host_ids, &mut started);
    guest.send(&[("t", json!("aids")), ("names", json!(["suggested moves", "evaluation"])), ("ids", json!(["moves", "eval"]))]);
    pump(5, "the guest's two aids told", &|_| bo() == "suggested moves, evaluation", &mut host_ids, &mut started);
    nothing_shown(&win);
    assert!(!st.borrow().aids_used_ready(), "nothing to look at during the game");
    assert!(st.borrow_mut().play_token("e2e4"));
    guest.send_move(1, "e5");
    pump(5, "the guest's move", &|_| st.borrow().game.history.len() == 2, &mut host_ids, &mut started);
    {
        let a = st.borrow();
        assert!(host_ids.as_ref().is_some_and(|v| v.contains(&"book".to_string())), "the guest is told the host's ids: {host_ids:?}");
        assert_eq!(a.aid_moves, vec![(1, "opening book".to_string()), (2, "suggested moves, evaluation".to_string())], "the moves made with aids on");
    }
    kramnik_ui::refresh(&win, &st);
    nothing_shown(&win);
    kramnik_ui::shot::render_png(&sw, w, hh, &out.join("chess_host_sees_nothing_of_guest_aids.png").to_string_lossy()).unwrap();
    guest.send(&[("t", json!("aids")), ("names", json!([])), ("ids", json!([]))]);
    pump(5, "the guest's aids off", &|_| bo() == "none", &mut host_ids, &mut started);
    guest.send(&[("t", json!("aids")), ("names", json!(["move hints"]))]);
    pump(5, "the item-47 names", &|_| bo() == "move hints", &mut host_ids, &mut started);
    nothing_shown(&win);
    assert!(st.borrow_mut().play_token("g1f3"));
    pump(2, "the move", &|_| true, &mut host_ids, &mut started);
    st.borrow_mut().set_aids_rule(true);
    let mut rule: Option<bool> = None;
    let t = Instant::now();
    while rule.is_none() && t.elapsed() < Duration::from_secs(5) {
        if let Ok(Event::AidRule(off)) = rx.try_recv() {
            rule = Some(off);
        }
        kramnik_ui::pump_ui(&win, &st);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(rule, Some(true), "the guest is told the rule");
    {
        let a = st.borrow();
        assert!(a.my_aid_ids().is_empty() && !a.aid("book"), "the host's own aids are off: {:?}", a.my_aid_ids());
        assert!(a.aids_ruled_off());
    }
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_aids_ruled_off(), "the Coach box is greyed");
    assert_eq!(strip(&win), vec!["Host: aids off for everyone".to_string()], "the table rule is the one line");
    assert!(badge_aids(&win).is_empty());
    win.set_ana_visible(true);
    kramnik_ui::shot::render_png(&sw, w, hh, &out.join("chess_host_turned_aids_off.png").to_string_lossy()).unwrap();
    st.borrow_mut().set_aids_rule(false);
    kramnik_ui::pump_ui(&win, &st);
    assert!(st.borrow().aid("book"), "the opening book is back");
    let pgn = st.borrow().save_pgn_text();
    std::fs::write(out.join("chess_saved_game.pgn"), &pgn).unwrap();
    let pgn = pgn.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(pgn.contains("{Aids used: Ann: opening book throughout"), "{pgn}");
    assert!(pgn.contains("Bo had suggested moves on from move 1, White to move (White"), "{pgn}");
    assert!(pgn.contains("e5 {Played with suggested moves, evaluation on.}"), "{pgn}");
    assert!(pgn.contains("The host turned aids off for everyone at move 2, Black to move") && pgn.contains("The host allowed aids again at"), "{pgn}");
    let used = st.borrow().aids_used().unwrap();
    assert!(used.summary.iter().any(|l| l.starts_with("Bo: ") && !l.contains("not told") && l.contains("move hints in 2 of 4 positions")), "{:?}", used.summary);
    let view_item = || st.borrow().menu_bar().into_iter().flat_map(|m| m.submenu.unwrap_or_default()).find(|n| n.id == kramnik_ui::M_AIDS_USED).map(|n| n.enabled);
    assert_eq!(view_item(), Some(false), "greyed during the game");
    guest.send_simple("resign");
    pump(5, "the end", &|_| st.borrow().game.over.is_some(), &mut host_ids, &mut started);
    assert_eq!(view_item(), Some(true));
    let rows = st.borrow().aids_used_rows();
    assert!(rows.iter().any(|r| r.starts_with("Ann: opening book")), "{rows:?}");
    assert!(rows.iter().any(|r| r.starts_with("Bo: ") && r.contains("move hints")), "{rows:?}");
    assert!(rows.iter().any(|r| r.starts_with("Bo had suggested moves on from move 1")), "{rows:?}");
    kramnik_ui::refresh(&win, &st);
    assert!(!win.get_aids_used_open() && badge_aids(&win).is_empty());
    win.invoke_menu_activated(kramnik_ui::M_AIDS_USED as i32);
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_aids_used_open());
    assert!(win.get_aids_used_text().contains("Bo had suggested moves on from move 1"), "{}", win.get_aids_used_text());
    kramnik_ui::shot::render_png(&sw, w, hh, &out.join("chess_aids_used_after_the_game.png").to_string_lossy()).unwrap();
    win.set_aids_used_open(false);
    guest.close();
}
