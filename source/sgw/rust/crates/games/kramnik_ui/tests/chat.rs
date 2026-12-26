// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::{Color, Mode};
use kramnik_ui::App;

type A = Rc<RefCell<App>>;

fn app() -> A {
    static HOME: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let h = common::temp_dir("chat_home");
        unsafe { iq_common::test_support::isolate_home(&h) };
    });
    let a = Rc::new(RefCell::new(App::new()));
    a.borrow_mut().set_data_dir(&common::temp_dir("chat"));
    a
}

fn pump(apps: &[&A], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for a in apps {
            a.borrow_mut().pump();
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    until()
}

fn chat(a: &A) -> String {
    a.borrow().chat_text()
}

fn in_game(a: &A) -> bool {
    let a = a.borrow();
    a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
}

fn table() -> (A, A, u16) {
    let ann = app();
    assert!(ann.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = ann.borrow().net_port();
    let bo = app();
    bo.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    assert!(pump(&[&ann, &bo], 10.0, || bo.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some())));
    ann.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    assert!(pump(&[&ann, &bo], 10.0, || in_game(&ann) && in_game(&bo)), "the game starts");
    (ann, bo, port)
}

#[test]
fn host_guest_and_watcher_chat_and_a_late_watcher_reads_the_lines_so_far() {
    let (ann, bo, port) = table();
    assert!(ann.borrow_mut().send_chat("hello Bo"));
    assert!(pump(&[&ann, &bo], 5.0, || chat(&bo).contains("Ann: hello Bo")));
    assert!(bo.borrow_mut().send_chat("  hi Ann  "));
    assert!(pump(&[&ann, &bo], 5.0, || chat(&ann).contains("Bo: hi Ann")));
    assert!(!ann.borrow_mut().send_chat("   "));
    assert!(!bo.borrow_mut().send_chat(""));
    let cy = app();
    cy.borrow_mut().start_watching("Cy", "127.0.0.1", port, "");
    let all = [&ann, &bo, &cy];
    assert!(pump(&all, 10.0, || cy.borrow().watching() && in_game(&cy)), "Cy watches the game");
    assert!(pump(&all, 5.0, || chat(&cy).contains("Ann: hello Bo") && chat(&cy).contains("Bo: hi Ann")), "the history: {:?}", chat(&cy));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).contains("Cy is watching."))), "{:?}", all.iter().map(|a| chat(a)).collect::<Vec<_>>());
    assert!(cy.borrow().chat_can_write());
    assert_eq!(cy.borrow().chat_placeholder(), "Write to everyone here");
    assert!(pump(&all, 5.0, || bo.borrow().chat_placeholder() == "Write to everyone here"));
    assert!(cy.borrow_mut().send_chat("good luck both"));
    let line = "Cy (watching): good luck both";
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).contains(line))), "{:?}", all.iter().map(|a| chat(a)).collect::<Vec<_>>());
    assert!(bo.borrow_mut().send_chat("thanks Cy"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).contains("Bo: thanks Cy"))));
    assert!(ann.borrow_mut().send_chat("thank you"));
    assert!(pump(&all, 5.0, || all.iter().all(|a| chat(a).contains("Ann: thank you"))));
    pump(&all, 0.3, || false);
    for a in all {
        let c = chat(a);
        assert_eq!(c.matches(line).count(), 1, "once: {c}");
        assert_eq!(c.matches("Bo: thanks Cy").count(), 1, "once: {c}");
    }
    let long = "x".repeat(500);
    assert!(bo.borrow_mut().send_chat(&format!("two\nlines {long}")));
    assert!(pump(&all, 5.0, || chat(&cy).contains("Bo: two lines xxx")));
    let got = chat(&cy).lines().find(|l| l.starts_with("Bo: two lines")).unwrap().to_string();
    assert_eq!(got.chars().count(), "Bo: ".len() + kramnik::net::CHAT_MAX, "{got}");
    for (i, san) in ["e4", "e5", "Nf3"].iter().enumerate() {
        let mover = if i % 2 == 0 { &ann } else { &bo };
        let m = mover.borrow().game.move_from_san(san).unwrap();
        mover.borrow_mut().play(m);
        assert!(pump(&all, 5.0, || all.iter().all(|a| a.borrow().game.history.len() == i + 1)));
    }
    for a in [&ann, &bo] {
        let pgn = a.borrow().save_pgn_text();
        assert_eq!(kramnik::load_pgn(&pgn, None).0.history.len(), 3, "{pgn}");
        assert!(!pgn.contains("Cy"), "no watcher in the file: {pgn}");
        assert!(!pgn.contains("good luck"), "no chat in the file: {pgn}");
    }
    cy.borrow_mut().leave_quietly();
    assert!(pump(&[&ann, &bo], 5.0, || chat(&ann).contains("Cy stopped watching.") && chat(&bo).contains("Cy stopped watching.")));
    ann.borrow_mut().leave_quietly();
    bo.borrow_mut().leave_quietly();
}

#[test]
fn the_host_turns_the_watchers_chat_off_and_on() {
    let (ann, bo, port) = table();
    let cy = app();
    cy.borrow_mut().start_watching("Cy", "127.0.0.1", port, "");
    let all = [&ann, &bo, &cy];
    assert!(pump(&all, 10.0, || cy.borrow().watching() && in_game(&cy)));
    assert!(ann.borrow().watcher_chat_on(), "on by default");
    ann.borrow_mut().set_watcher_chat(false);
    assert!(pump(&all, 5.0, || !cy.borrow().chat_can_write()), "Cy's field is off");
    assert_eq!(cy.borrow().chat_placeholder(), "Chat off for watchers");
    assert!(pump(&all, 5.0, || chat(&cy).contains("The host has turned the watchers' chat off.")));
    assert!(!cy.borrow_mut().send_chat("can I?"), "refused at the watcher");
    assert_eq!(cy.borrow().note, kramnik_ui::netplay::WATCHER_CHAT_OFF);
    cy.borrow_mut().net.as_mut().unwrap().watcher_chat = true;
    assert!(cy.borrow_mut().send_chat("sneaky"));
    assert!(pump(&all, 5.0, || cy.borrow().note == kramnik_ui::netplay::WATCHER_CHAT_OFF && !cy.borrow().net.as_ref().unwrap().watcher_chat));
    pump(&all, 0.3, || false);
    assert!(!chat(&ann).contains("sneaky") && !chat(&bo).contains("sneaky"));
    assert!(bo.borrow_mut().send_chat("quiet please"));
    assert!(pump(&all, 5.0, || chat(&cy).contains("Bo: quiet please")));
    ann.borrow_mut().set_watcher_chat(true);
    assert!(pump(&all, 5.0, || cy.borrow().chat_can_write()));
    assert!(cy.borrow_mut().send_chat("thanks"));
    assert!(pump(&all, 5.0, || chat(&ann).contains("Cy (watching): thanks") && chat(&bo).contains("Cy (watching): thanks")));
    bo.borrow_mut().set_watcher_chat(false);
    assert!(pump(&all, 1.0, || cy.borrow().chat_can_write()));
    for a in all {
        a.borrow_mut().leave_quietly();
    }
}
