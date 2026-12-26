// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::Command;

fn scratch(tag: &str) -> std::path::PathBuf {
    let d = std::path::Path::new("/home/user/sgw/out").join(format!("boblhome.route_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sgw(home: &std::path::Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sgw"));
    c.env_clear().env("HOME", home).env("XDG_CONFIG_HOME", home).env("SGW_OFF", "1").env("PATH", "/usr/bin:/bin");
    c
}

#[test]
fn sgw_bob_opens_the_launcher_and_the_skips_reach_the_game() {
    hermetic_home();
    let home = scratch("a");
    let png = home.join("l.png");
    let out = sgw(&home).args(["bob"]).env("BOB_LAUNCHER_SHOT", &png).env("BOB_LAUNCHER_SHOT_SCREEN", "quick").output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(png.metadata().unwrap().len() > 5000, "the launcher drew a picture");
    let fake = home.join("bob-run.sh");
    std::fs::write(&fake, "#!/bin/sh\n").unwrap();
    for (args, extra) in [(vec!["bob", "--direct"], None), (vec!["bob"], Some("SGW_BOB_DIRECT"))] {
        let png2 = home.join(format!("s{}.png", args.len() + extra.map_or(0, |_| 5)));
        let mut c = sgw(&home);
        c.args(&args).env("SGW_BOB_RUN", &fake).env("SGW_BOB_DRYRUN", "1").env("BOB_LAUNCHER_SHOT", &png2);
        if let Some(e) = extra {
            c.env(e, "1");
        }
        let out = c.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(String::from_utf8_lossy(&out.stdout).starts_with("launcher "), "{:?}", String::from_utf8_lossy(&out.stdout));
        assert!(!png2.exists(), "the launcher was skipped");
    }
    let _ = std::fs::remove_dir_all(&home);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
