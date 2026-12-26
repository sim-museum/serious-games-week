// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::App;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, Model};

#[test]
fn pictures_of_the_waiting_room_for_host_and_guest() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
    }
    let (w, hh) = (1280u32, 720u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    st.borrow_mut().engine_allowed = false;
    let port = std::net::TcpListener::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    let host = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&host).unwrap()));
    let guest = Rc::new(RefCell::new(App::new()));
    guest.borrow_mut().engine_allowed = false;
    let join = format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#);
    guest.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&join).unwrap()));
    let seated = |a: &App| a.room.as_ref().is_some_and(|r| r.who.iter().all(|m| m.as_ref().is_some_and(|m| m.colour.is_some())));
    let end = Instant::now() + Duration::from_secs(10);
    while !(seated(&st.borrow()) && seated(&guest.borrow())) {
        assert!(Instant::now() < end, "the guest did not reach the room");
        go_ui::tick(&win, &st);
        guest.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    guest.borrow_mut().room_ready();
    let end = Instant::now() + Duration::from_secs(5);
    while !st.borrow().room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready)) {
        assert!(Instant::now() < end, "the host did not hear the guest's Start");
        go_ui::tick(&win, &st);
        guest.borrow_mut().step();
        std::thread::sleep(Duration::from_millis(10));
    }
    let dir = std::env::var("GO_ROOM_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    go_ui::refresh(&win, &st);
    assert!(win.get_room_open());
    assert_eq!(win.get_room_rows().row_data(1).unwrap().badge.as_str(), "Ready");
    let host_png = dir.join("room_host.png");
    go_ui::shot::render_png(&sw, w, hh, &host_png.to_string_lossy()).unwrap();
    go_ui::refresh(&win, &guest);
    assert!(win.get_room_open());
    assert!(win.get_room_settings().starts_with("Set by the host (Ann):"));
    let guest_png = dir.join("room_guest.png");
    go_ui::shot::render_png(&sw, w, hh, &guest_png.to_string_lossy()).unwrap();
    for p in [&host_png, &guest_png] {
        assert!(std::fs::metadata(p).unwrap().len() > 10_000);
    }
    st.borrow_mut().net_leave();
    guest.borrow_mut().net_leave();
}
