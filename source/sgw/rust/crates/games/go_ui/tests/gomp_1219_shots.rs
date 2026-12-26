// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::App;
use slint::ComponentHandle;

#[test]
fn pictures_of_host_join_first_the_join_error_and_the_chat() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let (w, hh) = (1280u32, 720u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    st.borrow_mut().lan_browser = false;
    let dir = std::env::var("GOMP_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str, a: &Rc<RefCell<App>>| {
        go_ui::refresh(&win, a);
        let p = dir.join(name);
        go_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();

    st.borrow_mut().open_lobby(None);
    go_ui::refresh(&win, &st);
    assert!(win.get_lobby_open() && win.get_lobby_setup().choose);
    assert_eq!(win.get_lobby().ok_text.as_str(), "");
    shot("1_multiplayer_host_or_join.png", &st);
    win.invoke_lobby_setup_act("host".into(), -1, 0, "".into());
    assert!(win.get_lobby_setup().on && !win.get_lobby_setup().choose);
    {
        let mut a = st.borrow_mut();
        let l = a.lobby.as_mut().unwrap();
        l.set_row_name(0, "Ann");
        l.set_row_colour(0, 1);
        l.set_port(&port.to_string());
    }
    shot("2_host_rows.png", &st);
    st.borrow_mut().lobby.as_mut().unwrap().next();
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_lobby_tell().as_str(), iq_sgwplay::lobby::OPEN_FIRST);
    win.set_lobby_port(port.to_string().into());
    shot("3_host_before_open_lobby.png", &st);

    let bo = Rc::new(RefCell::new(App::new()));
    bo.borrow_mut().engine_allowed = false;
    bo.borrow_mut().lan_browser = false;
    {
        let mut b = bo.borrow_mut();
        b.open_lobby(None);
        let l = b.lobby.as_mut().unwrap();
        l.choose("join");
        l.set_row_name(0, "Bo");
        l.set_row_colour(0, 0);
        assert!(l.next());
        l.set_address(&format!("127.0.0.1:{port}"));
    }
    bo.borrow_mut().lobby_finish();
    assert!(bo.borrow().lobby.as_ref().is_some_and(|l| !l.join_error().is_empty()));
    win.set_lobby_open(false);
    shot("4_join_error_lobby_not_open.png", &bo);
    assert!(win.get_lobby().trouble.starts_with("Could not join"));

    win.set_lobby_open(false);
    go_ui::refresh(&win, &st);
    st.borrow_mut().lobby_finish();
    assert!(st.borrow().room.is_some());
    bo.borrow_mut().lobby_finish();
    assert!(bo.borrow().lobby.is_none());
    let seated = |a: &App| a.room.as_ref().is_some_and(|r| r.who.iter().all(|m| m.is_some()));
    let end = Instant::now() + Duration::from_secs(10);
    while !(seated(&st.borrow()) && seated(&bo.borrow())) {
        assert!(Instant::now() < end, "the guest did not reach the room");
        go_ui::tick(&win, &st);
        bo.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    st.borrow_mut().chat_send("Welcome, Bo. Ready when you are.");
    let end = Instant::now() + Duration::from_secs(5);
    while bo.borrow().chat.log.len() < 1 {
        assert!(Instant::now() < end);
        go_ui::tick(&win, &st);
        bo.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    bo.borrow_mut().chat_send("Hi Ann! One minute, getting tea.");
    let end = Instant::now() + Duration::from_secs(5);
    while st.borrow().chat.log.len() < 2 {
        assert!(Instant::now() < end);
        go_ui::tick(&win, &st);
        bo.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    go_ui::refresh(&win, &st);
    assert!(win.get_room_open() && win.get_chat_shown());
    shot("5_host_after_open_lobby_with_chat.png", &st);

    st.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    let end = Instant::now() + Duration::from_secs(10);
    while !(st.borrow().net_in_game() && bo.borrow().net_in_game()) {
        assert!(Instant::now() < end, "the game did not start");
        go_ui::tick(&win, &st);
        bo.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    st.borrow_mut().chat_toggle();
    bo.borrow_mut().chat_send("Good luck!");
    let end = Instant::now() + Duration::from_secs(5);
    while st.borrow().chat.log.len() < 3 {
        assert!(Instant::now() < end);
        go_ui::tick(&win, &st);
        bo.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    go_ui::refresh(&win, &st);
    assert!(!win.get_room_open() && win.get_chat_dock(), "the chat in the side column (PO 12-21, go-1221)");
    shot("6_chat_in_the_game.png", &st);
    st.borrow_mut().net_leave();
    bo.borrow_mut().net_leave();
}
