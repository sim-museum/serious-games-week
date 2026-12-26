// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik_ui::clock::{Clock, Control};
use slint::ComponentHandle;

#[test]
fn a_dialog_holds_the_clock_against_the_computer() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    let mut a = st.borrow_mut();
    a.game.mode = kramnik::Mode::Ai;
    a.clock = Clock::new(Control::Fischer(10, 3));
    let t0 = a.now_ms();
    a.clock.start(0, t0);
    a.dialog = 4;
    a.tick();
    let held = a.clock.remaining(0, a.now_ms()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(400));
    a.tick();
    assert_eq!(a.clock.remaining(0, a.now_ms()).unwrap(), held, "the clock stood still while the dialog was open");
    a.dialog = 0;
    a.tick();
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(a.clock.remaining(0, a.now_ms()).unwrap() < held - 200.0, "and runs on again");
    a.game.mode = kramnik::Mode::Human;
    a.dialog = 4;
    a.tick();
    assert!(!a.clock.paused());
    a.dialog = 0;
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
