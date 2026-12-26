// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::together::{lobby_on_start_with, StartAction};
use biq_ui::{headless, paths, seating, Ctl, MainWindow};
use iq_sgwplay::seats::plan_from_text;
use slint::ComponentHandle;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn plan_text(seat: usize) -> String {
    let seats: Vec<String> = (0..4)
        .map(|i| if i == seat { format!(r#"{{"index":{i},"kind":"here","device":"keyboard","screen":0}}"#) } else { format!(r#"{{"index":{i},"kind":"ai"}}"#) })
        .collect();
    format!(r#"{{"game":"bridgeiq","mode":"local","seats":[{}]}}"#, seats.join(","))
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails: Vec<String> = vec![];
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_solo_seat_{}", std::process::id())));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let size = (1060u32, 720u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    for (seat, name) in [(NORTH, "North"), (EAST, "East"), (SOUTH, "South"), (WEST, "West")] {
        let plan = plan_from_text(&plan_text(seat as usize)).expect("a valid plan");
        let sg = seating::from_plan(&plan);
        check(sg == Some(seating::Seating { seat, partner_human: true, partner_computer: true }), &format!("{name}: from_plan seats the lone person at {name}, the partner a computer"), &mut fails);
        let ctl = Ctl::new(&win, paths::find_env(), 7 + seat as i64);
        ctl.run_start_action(lobby_on_start_with(Some(plan), false));
        {
            let s = ctl.shared.lock().unwrap();
            let g = s.game.as_ref();
            check(g.map(|g| g.human == seat && g.phase == Phase::Bidding).unwrap_or(false), &format!("{name}: the window dealt a board and the person is {name}"), &mut fails);
        }
        let letter = seat_to_char(seat);
        check(win.get_south_label().starts_with(&format!("{letter}: You")), &format!("{name}: the bottom label reads '{letter}: You' ({})", win.get_south_label()), &mut fails);
        let r = headless::play_board(&win, &ctl, adapter.clone(), size, None, Duration::from_secs(1500), false);
        check(!r.timed_out && r.finished, &format!("{name}: the score screen was reached"), &mut fails);
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check((g.human == seat || g.human == (seat + 2) % 4) && g.phase == Phase::Done && g.board.tricks.len() == 13, &format!("{name}: 13 tricks played; the table may turn to the partner when the computer partner declares (human {}, phase {:?}, tricks {})", g.human, g.phase, g.board.tricks.len()), &mut fails);
        let d = g.board.dealer as usize;
        let my_calls = g.board.auction.iter().enumerate().filter(|(i, _)| (d + i) % 4 == seat as usize).count();
        check(r.human_calls == my_calls && my_calls >= 1, &format!("{name}: the person made {name}'s {my_calls} calls and no others (asked {})", r.human_calls), &mut fails);
        let decl = g.declarer().unwrap();
        let partner = (seat + 2) % 4;
        let mut mine = 0usize;
        for t in &g.board.tricks {
            for i in 0..t.cards.len() {
                let c = ((t.leader as usize + i) % 4) as Seat;
                if c == seat || (c == partner && seat_is_ns(decl) == seat_is_ns(seat)) {
                    mine += 1;
                }
            }
        }
        check(r.human_cards == mine, &format!("{name}: the person played {mine} cards, asked {} (declarer {})", r.human_cards, seat_to_char(decl)), &mut fails);
        check(r.title.contains(" by "), &format!("{name}: the score screen names the contract ({})", r.title), &mut fails);
    }
    println!("{}", if fails.is_empty() { "solo_seat: all ok" } else { "solo_seat: FAIL" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
