// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::Color;
use kramnik_ui::App;
use slint::ComponentHandle;

#[test]
fn pictures_of_the_waiting_room_for_host_and_guest() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_room_shot_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (w, hh) = (1280u32, 720u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("roomshot"));
        a.preset = 1;
        a.seat_colour = "red".into();
        assert!(a.start_hosting("Ann", 0, Color::W, "", None));
    }
    let port = st.borrow().net_port();
    let guest = Rc::new(RefCell::new(App::new()));
    {
        let mut g = guest.borrow_mut();
        g.set_data_dir(&common::temp_dir("roomshot_g"));
        g.preset = 0;
        g.seat_colour = "sky".into();
        g.start_joining("Bo", "127.0.0.1", port, "");
    }
    let end = Instant::now() + Duration::from_secs(10);
    let here = |a: &App| a.net.as_ref().is_some_and(|n| n.connected && n.room.is_some()) && !a.peer_colour.is_empty();
    while !(here(&st.borrow()) && here(&guest.borrow())) {
        assert!(Instant::now() < end, "the guest did not reach the room");
        kramnik_ui::pump_ui(&win, &st);
        guest.borrow_mut().pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    guest.borrow_mut().room_ready();
    let end = Instant::now() + Duration::from_secs(5);
    while !st.borrow().net.as_ref().is_some_and(|n| n.room.as_ref().is_some_and(|r| r.everyone_ready() || r.who[1].as_ref().is_some_and(|m| m.ready))) {
        assert!(Instant::now() < end, "the host did not hear the guest's Start");
        kramnik_ui::pump_ui(&win, &st);
        guest.borrow_mut().pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    let dir = std::env::var("KRAMNIK_ROOM_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_room_open());
    let host_png = dir.join("room_host.png");
    kramnik_ui::shot::render_png(&sw, w, hh, &host_png.to_string_lossy()).unwrap();
    kramnik_ui::refresh(&win, &guest);
    assert!(win.get_room_open());
    assert!(win.get_room_settings().contains("set by the host"));
    let guest_png = dir.join("room_guest.png");
    kramnik_ui::shot::render_png(&sw, w, hh, &guest_png.to_string_lossy()).unwrap();
    for p in [&host_png, &guest_png] {
        assert!(std::fs::metadata(p).unwrap().len() > 10_000);
    }
    st.borrow_mut().leave_quietly();
    guest.borrow_mut().leave_quietly();
}
