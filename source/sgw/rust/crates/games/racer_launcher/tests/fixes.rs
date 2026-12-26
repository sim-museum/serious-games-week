// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::model::{Drive, NET_PORT_DEFAULT, World};
use racer_launcher::qsettings::Store;

#[test]
fn a_plan_with_a_non_numeric_port_does_not_stop_the_launcher() {
    unsafe { iq_common::test_support::scratch_home_once("racer_fixes") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let w = World::default();
    for plan in [
        r#"{"game":"juliaracer","mode":"host","port":"abc"}"#,
        r#"{"game":"juliaracer","mode":"join","address":"h","port":"abc"}"#,
        r#"{"game":"juliaracer","mode":"join","address":"h","port":[1]}"#,
    ] {
        let mut d = Drive::load(Store::default(), &w);
        d.apply_plan(plan);
        assert!(d.locked);
        assert_eq!(d.net_port, NET_PORT_DEFAULT, "{plan}");
    }
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(r#"{"game":"juliaracer","mode":"host","port":"47720"}"#);
    assert_eq!(d.net_port, 47720, "a numeric string still works, as in the Python");
}
