// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::time::{Duration, Instant};

use kramnik::Color;
use kramnik::net::{Event, Link};
use serde_json::json;
use slint::ComponentHandle;

#[test]
fn picture_of_the_aids_line_and_the_running_clock() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_k47_shot_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (w, hh) = (1600u32, 960u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("k47shot"));
        a.preset = 1;
        a.aids.on = [false; 8];
        a.aids.coach = false;
        assert!(a.start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
        a.room_ready();
    }
    let port = st.borrow().net_port();
    let mut guest = Link::new("Bo", "", None);
    let rx = guest.events();
    guest.offer_room();
    guest.join("127.0.0.1", port);
    let end = Instant::now() + Duration::from_secs(10);
    let mut started = false;
    while Instant::now() < end && !(started && st.borrow().net.as_ref().is_some_and(|n| n.peer_aids.is_some())) {
        while let Ok(e) = rx.try_recv() {
            if let Event::Room(_) = e {
                guest.send_ready(true);
            }
            if let Event::Started(_) = e {
                started = true;
                guest.send(&[("t", json!("aids")), ("names", json!(["evaluation", "move hints"]))]);
            }
        }
        kramnik_ui::pump_ui(&win, &st);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(st.borrow().aid("book"));
    assert!(st.borrow_mut().play_token("e2e4"));
    std::thread::sleep(Duration::from_millis(400));
    kramnik_ui::refresh(&win, &st);
    let line = win.get_aids_line().to_string();
    assert_eq!(line, "Your aids (only you see them): opening book");
    let path = std::env::var("KRAMNIK_K47_SHOT").unwrap_or_else(|_| std::env::temp_dir().join("kramnik_k47_aids.png").to_string_lossy().into_owned());
    kramnik_ui::shot::render_png(&sw, w, hh, &path).unwrap();
    assert!(std::fs::metadata(&path).unwrap().len() > 10_000);
    guest.close();
}
