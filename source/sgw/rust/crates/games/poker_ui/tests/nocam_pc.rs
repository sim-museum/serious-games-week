// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::analog_live::{self, LiveDeps, NO_CAMERA};
use slint::ComponentHandle;
use std::path::PathBuf;

fn dev_has_camera() -> bool {
    std::fs::read_dir("/dev")
        .map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().starts_with("video") || e.file_name() == "v4l"))
        .unwrap_or(true)
}

#[test]
#[ignore = "run in a sandbox whose /dev holds no camera (see the file's notes)"]
fn no_camera_on_this_computer_gives_one_plain_line_and_the_game_goes_on() {
    assert!(!dev_has_camera(), "this /dev shows a camera: run the test in a sandbox without one");
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("nocam_poker_home");
    let _ = std::fs::remove_dir_all(&root);
    unsafe {
        iq_common::test_support::isolate_home(&root);
        std::env::set_var("SGW_OFF", "1");
        std::env::remove_var(analog_live::DEVICES_ENV);
        std::env::remove_var("ANTHROPIC_API_KEY");
    }
    i_slint_backend_testing::init_no_event_loop();
    assert!(LiveDeps::for_this_pc().devices.is_empty(), "the game's own search finds no camera");
    let (win, st) = poker_ui::build_seeded(3);
    win.window().set_size(slint::LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    win.invoke_menu_activated(104);
    assert_eq!(st.borrow().message, NO_CAMERA);
    assert_eq!(NO_CAMERA.lines().count(), 1, "one plain line");
    assert!(st.borrow().analog.is_none(), "nothing stays open");
    st.borrow_mut().new_game();
    assert!(st.borrow().message.starts_with("Game reset!"), "{}", st.borrow().message);
    assert!(st.borrow().analog.is_none());
    win.hide().unwrap();
}
