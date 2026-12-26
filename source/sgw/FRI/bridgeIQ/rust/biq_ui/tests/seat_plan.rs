// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::{headless, paths, seating, view, Ctl, MainWindow};
use iq_sgwplay::seats::plan_from_text;
use slint::ComponentHandle;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

const PLAN_WEST: &str = r#"{"game":"bridgeiq","mode":"local","seats":[{"index":0,"kind":"ai"},{"index":1,"kind":"ai"},{"index":2,"kind":"ai"},{"index":3,"kind":"here","device":"keyboard","screen":0}]}"#;
const PLAN_WEST_EAST: &str = r#"{"game":"bridgeiq","mode":"local","seats":[{"index":0,"kind":"ai"},{"index":1,"kind":"here","device":"pad1","screen":0},{"index":2,"kind":"ai"},{"index":3,"kind":"here","device":"keyboard","screen":0}]}"#;

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    for human in 0..4u8 {
        check(view::screen_pos(human, human) == 2, &format!("seat {human} is drawn at the bottom"), &mut fails);
        check((0..4u8).all(|s| view::seat_at(human, view::screen_pos(human, s)) == s), &format!("the rotation for seat {human} inverts"), &mut fails);
    }
    check(view::screen_pos(SOUTH, NORTH) == 0 && view::screen_pos(SOUTH, WEST) == 3 && view::screen_pos(SOUTH, EAST) == 1, "South's table is the usual one", &mut fails);
    check(view::screen_pos(WEST, EAST) == 0 && view::screen_pos(WEST, NORTH) == 3 && view::screen_pos(WEST, SOUTH) == 1, "West's table: partner East at the top, North at the left, South at the right", &mut fails);

    let sg = plan_from_text(PLAN_WEST).and_then(|p| seating::from_plan(&p));
    check(sg == Some(seating::Seating { seat: WEST, partner_human: true, partner_computer: true }), "the plan with West 'here' seats the person at West, the partner a computer whose cards are the person's when East-West declare (B-1)", &mut fails);
    let sg2 = plan_from_text(PLAN_WEST_EAST).and_then(|p| seating::from_plan(&p));
    check(sg2 == Some(seating::Seating { seat: WEST, partner_human: true, partner_computer: false }), "the plan with West and East 'here' on one monitor shares the window", &mut fails);

    let size = (1060u32, 720u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let ctl = Ctl::new(&win, env, 5);
    let sg = sg.unwrap();
    ctl.set_seating(sg.seat, sg.partner_human);
    check(win.get_south_label().starts_with("W: You"), "before the deal the bottom label is 'W: You'", &mut fails);
    check(win.get_letter_bottom() == "W" && win.get_letter_top() == "E", "before the deal the compass marks are turned (W bottom, E top)", &mut fails);

    let mut run = |what: &str, partner_human: bool, shots: Option<std::path::PathBuf>| {
        ctl.set_seating(WEST, partner_human);
        ctl.set_partner_computer(false);
        let r = headless::play_board(&win, &ctl, adapter.clone(), size, shots, Duration::from_secs(1500), false);
        check(!r.timed_out && r.finished, &format!("{what}: the score screen was reached"), &mut fails);
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.human == WEST, &format!("{what}: the person is West"), &mut fails);
        check(g.phase == Phase::Done && g.board.tricks.len() == 13, &format!("{what}: 13 tricks"), &mut fails);
        let d = g.board.dealer as usize;
        let west_calls = g.board.auction.iter().enumerate().filter(|(i, _)| (d + i) % 4 == WEST as usize).count();
        check(r.human_calls == west_calls && west_calls >= 1, &format!("{what}: the person made West's {west_calls} calls and no others (asked {})", r.human_calls), &mut fails);
        let decl = g.declarer().unwrap();
        let mut mine = 0usize;
        for t in &g.board.tricks {
            for i in 0..t.cards.len() {
                let seat = ((t.leader as usize + i) % 4) as Seat;
                let ew_declare = !seat_is_ns(decl);
                let person = if partner_human { seat == WEST || (seat == EAST && ew_declare) } else { (seat == WEST && decl != EAST) || (seat == EAST && decl == WEST) };
                if person {
                    mine += 1;
                }
            }
        }
        check(r.human_cards == mine, &format!("{what}: the person played {mine} cards, asked {} (declarer {})", r.human_cards, seat_to_char(decl)), &mut fails);
        check(r.title.contains(" by "), &format!("{what}: the score screen names the contract ({})", r.title), &mut fails);
    };
    run("West, computer partner", false, shots.clone());
    run("West and East on one keyboard", true, None);

    println!("{}", if fails.is_empty() { "SEAT PLAN TEST PASSED" } else { "SEAT PLAN TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
