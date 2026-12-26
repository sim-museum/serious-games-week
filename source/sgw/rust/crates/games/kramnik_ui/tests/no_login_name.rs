// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik_ui::play::{name_or_you, player_name};

#[test]
fn the_login_name_is_never_the_player_name() {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("kramnik_nl_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("USER", "user");
        std::env::set_var("LOGNAME", "user");
        std::env::remove_var("SGW_NAME");
    }
    assert_eq!(player_name(), "You");
    unsafe { std::env::set_var("SGW_NAME", "   ") };
    assert_eq!(player_name(), "You", "a blank typed name counts as none");
    unsafe { std::env::set_var("SGW_NAME", "Ann") };
    assert_eq!(player_name(), "Ann", "a typed name is used");
    assert_eq!(name_or_you(Some(&"x".repeat(40))).chars().count(), 24);
    assert_eq!(name_or_you(None), "You");

    unsafe { std::env::remove_var("SGW_NAME") };
    i_slint_backend_testing::init_no_event_loop();
    let (_win, st) = kramnik_ui::build();
    assert_eq!(st.borrow().net_form.name, "You");
}
