// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::time::{Duration, Instant};

use kramnik::net::{Event, Link};
use serde_json::json;
use slint::ComponentHandle;

#[test]
fn a_guest_obeys_the_hosts_rule() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_table_aids_guest_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    let mut host = Link::new("Ann", "", None);
    let rx = host.events();
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert!(host.host(port, Some("127.0.0.1")));
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("tableaidsguest"));
        a.start_joining("Bo", "127.0.0.1", port, "");
    }
    let mut guest_ids: Vec<String> = vec!["?".into()];
    let mut pump = |secs: u64, what: &str, done: &dyn Fn(&kramnik_ui::App, &[String]) -> bool, ids: &mut Vec<String>| {
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            while let Ok(e) = rx.try_recv() {
                match e {
                    Event::Aids(v) => *ids = v,
                    Event::Connected(_) => *ids = vec!["connected".into()],
                    _ => {}
                }
            }
            kramnik_ui::pump_ui(&win, &st);
            if done(&st.borrow(), ids) {
                return;
            }
            assert!(Instant::now() < end, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    pump(10, "the guest to connect", &|_, ids| ids == ["connected".to_string()], &mut guest_ids);
    host.start_game('b');
    pump(10, "the game and the guest's aids", &|a, ids| a.game.mode == kramnik::Mode::Net && ids.iter().any(|i| i == "book"), &mut guest_ids);
    st.borrow_mut().set_aid("eval", true);
    pump(5, "the guest's evaluation", &|_, ids| ids.iter().any(|i| i == "eval"), &mut guest_ids);
    host.send(&[("t", json!("aid_rule")), ("off", json!(true))]);
    pump(5, "the guest to tell it has none", &|a, ids| a.aids_ruled_off() && ids.is_empty(), &mut guest_ids);
    {
        let mut a = st.borrow_mut();
        assert!(a.my_aid_ids().is_empty());
        a.set_aid("eval", true);
        assert!(!a.aid("eval"), "the guest cannot switch an aid on");
    }
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_aids_ruled_off());
    assert_eq!(win.get_room_aids_rule(), 2, "the rule as the waiting room shows it");
    host.send(&[("t", json!("aid_rule")), ("off", json!(false))]);
    pump(5, "the aids back", &|a, ids| !a.aids_ruled_off() && ids.iter().any(|i| i == "eval"), &mut guest_ids);
    host.close();
}
