// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::ElementHandle;
use kramnik::{Color, Mode};
use kramnik_ui::App;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition};

#[test]
fn the_chat_sends_with_enter_and_the_send_button_and_the_watcher_chats() {
    let h = common::temp_dir("chat_shot_home");
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (w, hh) = (1920u32, 1200u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("chat_shot"));
        a.preset = 1;
        a.seat_colour = "red".into();
        assert!(a.start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    }
    let port = st.borrow().net_port();
    let mk = |name: &str, watch: bool| {
        let g = Rc::new(RefCell::new(App::new()));
        g.borrow_mut().set_data_dir(&common::temp_dir("chat_shot_g"));
        if watch { g.borrow_mut().start_watching(name, "127.0.0.1", port, "") } else { g.borrow_mut().start_joining(name, "127.0.0.1", port, "") }
        g
    };
    let bo = mk("Bo", false);
    let step = |others: &[&Rc<RefCell<App>>], what: &str, until: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "timed out: {what}");
            kramnik_ui::pump_ui(&win, &st);
            for o in others {
                o.borrow_mut().pump();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    step(&[&bo], "Bo in the room", &|| bo.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    st.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    let in_game = |a: &Rc<RefCell<App>>| a.borrow().game.mode == Mode::Net && a.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none());
    step(&[&bo], "the game", &|| in_game(&st) && in_game(&bo));
    let cy = mk("Cy", true);
    let all = [&bo, &cy];
    step(&all, "Cy watches", &|| cy.borrow().watching() && in_game(&cy));
    for (i, san) in ["e4", "c5", "Nf3", "d6"].iter().enumerate() {
        let mover = if i % 2 == 0 { st.clone() } else { bo.clone() };
        let m = mover.borrow().game.move_from_san(san).unwrap();
        mover.borrow_mut().play(m);
        step(&all, "the moves", &|| cy.borrow().game.history.len() == i + 1 && st.borrow().game.history.len() == i + 1);
    }
    assert!(bo.borrow_mut().send_chat("good luck, Ann"));
    assert!(cy.borrow_mut().send_chat("Hello from the watchers' bench"));
    step(&all, "the first lines", &|| st.borrow().chat_text().contains("Cy (watching): Hello"));
    let dir = std::env::var("CHAT_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        kramnik_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };
    kramnik_ui::refresh(&win, &st);
    shot("chess_chat_before.png");
    let field = ElementHandle::find_by_element_type_name(&win, "TextInput").next().expect("the chat field");
    let send = ElementHandle::find_by_accessible_label(&win, "Send (Enter)").next().expect("the Send (Enter) button");
    let centre = |e: &ElementHandle| {
        let (p, z) = (e.absolute_position(), e.size());
        LogicalPosition::new(p.x + z.width / 2.0, p.y + z.height / 2.0)
    };
    let ww = win.window();
    let click = |q: LogicalPosition| {
        ww.dispatch_event(WindowEvent::PointerMoved { position: q });
        ww.dispatch_event(WindowEvent::PointerPressed { position: q, button: PointerEventButton::Left });
        ww.dispatch_event(WindowEvent::PointerReleased { position: q, button: PointerEventButton::Left });
        slint::platform::update_timers_and_animations();
    };
    let key = |t: slint::SharedString| {
        ww.dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        ww.dispatch_event(WindowEvent::KeyReleased { text: t });
    };
    let typ = |s: &str| s.chars().for_each(|c| key(c.to_string().into()));
    click(centre(&field));
    assert!(win.get_chat_focused(), "the field has the keys");
    typ("hi test");
    assert_eq!(win.get_chat_input().as_str(), "hi test");
    key(Key::Return.into());
    assert_eq!(win.get_chat_input().as_str(), "", "Enter sends and empties the field");
    step(&all, "Enter's line everywhere", &|| bo.borrow().chat_text().contains("Ann: hi test") && cy.borrow().chat_text().contains("Ann: hi test"));
    typ("1+1-1 = 1");
    assert_eq!(win.get_chat_input().as_str(), "1+1-1 = 1");
    kramnik_ui::refresh(&win, &st);
    shot("chess_chat_typing.png");
    click(centre(&send));
    step(&all, "the Send button's line", &|| bo.borrow().chat_text().contains("Ann: 1+1-1 = 1") && cy.borrow().chat_text().contains("Ann: 1+1-1 = 1"));
    assert_eq!(win.get_chat_input().as_str(), "");
    let lines = st.borrow().chat_text().lines().count();
    key(Key::Return.into());
    assert_eq!(st.borrow().chat_text().lines().count(), lines);
    key(Key::Escape.into());
    slint::platform::update_timers_and_animations();
    assert!(!win.get_chat_focused(), "Esc: back to the board");
    assert!(bo.borrow_mut().send_chat("thanks, and a long line to see how the log wraps it: the chat keeps every word of it on the screen, line under line"));
    step(&all, "the long line", &|| st.borrow().chat_text().contains("line under line"));
    kramnik_ui::refresh(&win, &st);
    shot("chess_chat_send.png");
    win.set_chat_input("".into());
    kramnik_ui::refresh(&win, &cy);
    assert!(win.get_chat_open() && win.get_chat_can_write());
    assert_eq!(win.get_chat_placeholder().as_str(), "Write to everyone here");
    shot("chess_chat_watcher.png");
    st.borrow_mut().set_watcher_chat(false);
    step(&all, "the watcher hears", &|| !cy.borrow().chat_can_write());
    kramnik_ui::refresh(&win, &cy);
    assert!(!win.get_chat_can_write());
    shot("chess_chat_watcher_off.png");
    for a in [&st, &bo, &cy] {
        a.borrow_mut().leave_quietly();
    }
}
