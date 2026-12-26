// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World, FIXED_RES};
use racer_launcher::qsettings::Store;

fn env() -> (std::path::PathBuf, BTreeMap<String, String>) {
    use std::os::unix::fs::PermissionsExt;
    let t = std::env::temp_dir().join(format!("racer_lowres_{}", std::process::id()));
    std::fs::create_dir_all(t.join("bin")).unwrap();
    let f = t.join("bin/racer");
    std::fs::write(&f, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o755)).unwrap();
    let cal = t.join("cal");
    let e = [("SGW_ROOT", "/sgw"), ("SGW_RACER_BIN", f.to_str().unwrap()), ("RACER_GAME_DIR", cal.to_str().unwrap()), ("SGW_NAME", "Ann"), ("HOME", "/home/ann")];
    (t, e.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
}

#[test]
fn the_lower_resolutions_are_offered_after_the_old_ones() {
    let w = World::default();
    let (vals, labels) = (w.res_values(), w.res_labels());
    assert_eq!(&vals[..5], &["3840x2160", "2560x1440", "1920x1080", "1600x900", "1440x810"]);
    assert_eq!(&vals[5..], &["1366x768", "1280x720", "1024x768"]);
    assert_eq!(&labels[5..], &["1366 x 768", "1280 x 720", "1024 x 768"]);
    assert_eq!(FIXED_RES.len(), 8);
}

#[test]
fn each_new_resolution_is_passed_to_the_racer() {
    let (t, env) = env();
    let w = World::default();
    for (want, full) in [("1366x768", false), ("1280x720", true), ("1024x768", true)] {
        let mut d = Drive::load(Store::default(), &w);
        d.res = w.res_values().iter().position(|v| v == want).unwrap();
        d.full = full;
        let s = d.launch_rust(&w, &env, None).unwrap();
        let i = s.args.iter().position(|a| a == "--size").expect("--size");
        assert_eq!(s.args[i + 1], want);
        assert_eq!(s.args.iter().any(|a| a == "--fullscreen"), full, "{want}: full screen as chosen");
        let wa = d.window_args(&w);
        assert_eq!(wa[..2], ["--size".to_string(), want.to_string()]);
    }
    let _ = std::fs::remove_dir_all(t);
}
