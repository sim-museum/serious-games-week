// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use poker_ui::App;
use slint::ComponentHandle;

#[test]
fn pictures_of_the_waiting_room_for_host_and_guest() {
    unsafe {
        iq_common::test_support::scratch_home("poker_ui_room_shot");
        std::env::set_var("SGW_OFF", "1");
    }
    let (w, hh) = (1280u32, 720u32);
    let sw = poker_ui::shot::install(w, hh);
    let (win, st) = poker_ui::build_seeded(7);
    win.show().unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut me = Seat::with(0, "here", KEYBOARD, 0);
    me.name = "Ann".into();
    me.colour = "sky".into();
    let mut seats = vec![me, Seat::with(1, "net", "", 0), Seat::with(2, "net", "", 0)];
    seats.extend((3..6).map(|i| Seat::with(i, "ai", "", 0)));
    let mut hp = Plan::new("pokeriq", "host", seats);
    hp.port = port as i64;
    {
        let mut a = st.borrow_mut();
        a.lan_beacon = false;
        a.spawn_children = true;
        a.apply_plan(&hp);
    }
    let mut guest = App::new(8);
    guest.lan_beacon = false;
    let mut jp = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    jp.address = format!("127.0.0.1:{port}");
    jp.name = "Bo".into();
    jp.colour = "orange".into();
    guest.apply_plan(&jp);
    let end = Instant::now() + Duration::from_secs(20);
    while !guest.room_view().is_some_and(|v| v.rows.iter().any(|r| r.who == "Bo (you)" && r.colour.is_some()) && v.rows.iter().any(|r| r.who == "Ann (host)" && r.colour.is_some())) {
        assert!(Instant::now() < end, "the guest did not reach the room: {}", guest.message);
        st.borrow_mut().pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(10));
    }
    let dir = std::env::var("POKER_ROOM_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    poker_ui::sync(&win, &st);
    assert!(win.get_room_open());
    let host_png = dir.join("room_host.png");
    poker_ui::shot::render_png(&sw, w, hh, &host_png.to_string_lossy()).unwrap();
    let gst = std::rc::Rc::new(std::cell::RefCell::new(guest));
    poker_ui::sync(&win, &gst);
    assert!(win.get_room_open());
    assert!(win.get_room_settings().starts_with("Set by the host (Ann):"));
    let guest_png = dir.join("room_guest.png");
    poker_ui::shot::render_png(&sw, w, hh, &guest_png.to_string_lossy()).unwrap();
    for p in [&host_png, &guest_png] {
        assert!(std::fs::metadata(p).unwrap().len() > 10_000);
    }
    gst.borrow_mut().leave_network();
    st.borrow_mut().leave_network();
}
