// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::{headless, paths, Ctl, MainWindow};
use iq_sgwplay::seats::plan_from_text;
use slint::{ComponentHandle, Model};
use std::rc::Rc;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

type Seen = (Option<Seat>, [bool; 4], usize, Seat);

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let adapter = headless::install(1060, 720);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    let mut partner_boards = 0usize;
    let mut cases: Vec<(Seat, bool, &str)> = vec![];
    for h in [WEST, NORTH, EAST, SOUTH] {
        cases.push((h, true, "ai"));
        cases.push((h, false, "ai"));
    }
    cases.extend([(NORTH, true, "pad"), (EAST, true, "screen2"), (SOUTH, true, "screen2"), (WEST, true, "pad")]);
    for (human, swap, pk) in cases {
        ctl.shared.lock().unwrap().settings.swap_ns_declarer = swap;
        let partner = seat_partner(human);
        let kind = |seat: Seat, idx: u8| {
            if seat == human {
                format!(r#"{{"index":{idx},"kind":"here","device":"keyboard","screen":0}}"#)
            } else if seat == partner && pk == "pad" {
                format!(r#"{{"index":{idx},"kind":"here","device":"pad1","screen":0}}"#)
            } else if seat == partner && pk == "screen2" {
                format!(r#"{{"index":{idx},"kind":"here","device":"pad1","screen":1}}"#)
            } else {
                format!(r#"{{"index":{idx},"kind":"ai"}}"#)
            }
        };
        let plan = format!(r#"{{"game":"bridgeiq","mode":"local","seats":[{},{},{},{}]}}"#, kind(NORTH, 0), kind(EAST, 1), kind(SOUTH, 2), kind(WEST, 3));
        let tag0 = format!("person at {}, partner {pk}, switch {}", seat_to_char(human), if swap { "on" } else { "off" });
        let Some(sg) = plan_from_text(&plan).and_then(|p| biq_ui::seating::from_plan(&p)) else {
            check(false, &format!("{tag0}: the plan was read"), &mut fails);
            continue;
        };
        let want_cards = pk != "screen2";
        check(sg.seat == human && sg.partner_human == want_cards && sg.partner_computer == (pk == "ai"), &format!("{tag0}: the plan's seating"), &mut fails);
        ctl.set_seating(sg.seat, sg.partner_human);
        ctl.set_partner_computer(sg.partner_computer);
        let mut found = false;
        for board in 0..16 {
            let seen: Rc<std::cell::RefCell<Option<Seen>>> = Rc::new(std::cell::RefCell::new(None));
            let hook: Rc<dyn Fn(Rc<std::cell::Cell<bool>>)> = {
                let seen = seen.clone();
                let ctl = ctl.clone();
                let win_w = win.as_weak();
                Rc::new(move |busy| {
                    let s = ctl.shared.lock().unwrap();
                    if let (Some(g), Some(win)) = (s.game.as_ref(), win_w.upgrade()) {
                        *seen.borrow_mut() = Some((g.declarer(), biq_ui::u11::visible_seats(g, false), win.get_north().row_count(), g.human));
                    }
                    busy.set(false);
                })
            };
            let r = headless::play_board_hooked(&win, &ctl, adapter.clone(), (1060, 720), None, Duration::from_secs(600), false, Some(hook));
            let declarer = ctl.shared.lock().unwrap().game.as_ref().and_then(|g| g.declarer());
            if !r.finished || r.timed_out {
                check(false, &format!("{tag0}, board {board}: played to the score screen"), &mut fails);
                break;
            }
            if declarer != Some(partner) {
                continue;
            }
            found = true;
            partner_boards += 1;
            let tag = format!("{tag0}, partner {} declares", seat_to_char(partner));
            println!("{tag}: the person played {} cards, made {} calls", r.human_cards, r.human_calls);
            check(r.human_cards == if want_cards { 26 } else { 0 }, &format!("{tag}: the person played {} cards", if want_cards { "declarer's and dummy's 26" } else { "none (dummy)" }), &mut fails);
            let turned = swap && pk == "ai";
            match *seen.borrow() {
                Some((d, vis, top, at_bottom)) => {
                    check(d == Some(partner), &format!("{tag}: mid-play the partner is declarer"), &mut fails);
                    check(at_bottom == if turned { partner } else { human }, &format!("{tag}: the table is {} (at the bottom: {})", if turned { "turned to the declarer" } else { "not turned" }, seat_to_char(at_bottom)), &mut fails);
                    if want_cards {
                        check(vis[human as usize] && vis[partner as usize], &format!("{tag}: mid-play declarer's and dummy's hands are both shown"), &mut fails);
                        check(top > 0, &format!("{tag}: mid-play the window's top hand holds cards ({top})"), &mut fails);
                    }
                }
                None => check(!want_cards, &format!("{tag}: the window was seen at mid-play (a person who is dummy is never asked to play: no hook)"), &mut fails),
            }
            let (h, ph) = {
                let s = ctl.shared.lock().unwrap();
                (s.human, s.partner_human)
            };
            check(h == human && ph == want_cards, &format!("{tag}: the person's seat for the next board is unchanged"), &mut fails);
            break;
        }
        check(found, &format!("{tag0}: a board where the partner declares turned up in 16 boards"), &mut fails);
    }
    check(partner_boards >= 12, &format!("partner-declares boards checked: {partner_boards}"), &mut fails);
    println!("{}", if fails.is_empty() { "B-1 PARTNER TEST PASSED" } else { "B-1 PARTNER TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
