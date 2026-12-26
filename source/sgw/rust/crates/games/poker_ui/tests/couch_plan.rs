// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};

fn plan_json(p: &Plan) -> String {
    p.to_json()
}

#[test]
fn the_week_menus_plan_is_applied_as_given() {
    let home = std::env::temp_dir().join(format!("poker_couch_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();

    let mut me = Seat::with(0, "here", KEYBOARD, 0);
    me.name = "test".into();
    let mut guest = Seat::with(1, "here", "gilrs:0", 1);
    guest.name = "guest".into();
    let two = Plan::new("pokeriq", "local", vec![me.clone(), guest, Seat::with(2, "ai", "", 0), Seat::with(3, "ai", "", 0)]);
    unsafe { std::env::set_var("SGW_PLAN", plan_json(&two)) };
    let (_w, st) = poker_ui::build_seeded(20261207);
    st.borrow_mut().start_plan();
    {
        let a = st.borrow();
        assert_eq!(a.started_copies, [(1, 1)], "the guest's window on monitor 2: {}", a.message);
        assert!(!a.message.contains("Hosting"), "a couch game says no 'Hosting ... port': {}", a.message);
        assert!(a.message.contains("1 more player here"), "{}", a.message);
        assert_eq!(a.sess_name(0), "test", "the person's typed name, not \"Host\"");
    }
    st.borrow_mut().leave_network();
    assert!(!home.join(".config/sgw/lobby_pokeriq.json").exists(), "Poker never saves the week menu's plan");

    let solo = Plan::new("pokeriq", "local", vec![Seat::with(0, "here", KEYBOARD, 0), Seat::with(1, "ai", "", 0), Seat::with(2, "ai", "", 0)]);
    unsafe { std::env::set_var("SGW_PLAN", plan_json(&solo)) };
    let (_w2, st2) = poker_ui::build_seeded(20261208);
    st2.borrow_mut().start_plan();
    let a = st2.borrow();
    assert!(!a.sess_server_running(), "single player hosts no table");
    assert!(!a.message.contains("Hosting"), "{}", a.message);
    assert!(a.started_copies.is_empty());
    assert_eq!(a.sess_name(0), "You", "no name typed: \"You\"");
}
