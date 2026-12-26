// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::board_log::{self, BoardLog};
use biq_ui::paths;
use std::path::PathBuf;

fn check(ok: bool, what: &str, fails: &mut u32) {
    println!("{}   {what}", if ok { "ok" } else { "FAIL" });
    if !ok {
        *fails += 1;
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = 0;
    let home = std::env::temp_dir().join(format!("biq_player_dir_{}", std::process::id()));
    let xdg = home.join(".local/share");
    let old = xdg.join("sgw/FRI/bridgeIQ/bridgeIQ/DATA/LOG");
    std::fs::create_dir_all(&old).unwrap();
    for n in [1, 2] {
        std::fs::write(old.join(format!("log-{n:03}.bdl")), format!("old {n}\n")).unwrap();
    }
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", &xdg);
        for v in ["BIQ_LOG_DIR", "SGW_HOME", "BIQ_LEARNED_INFER_DIR"] {
            std::env::remove_var(v);
        }
    }
    let bridge = home.join("sgw/Bridge");
    check(paths::player_dir() == bridge, "the player's folder is ~/sgw/Bridge", &mut fails);
    paths::setup_package_env();
    check(std::env::var_os("BIQ_LOG_DIR").map(PathBuf::from) == Some(bridge.clone()), "the board log goes to ~/sgw/Bridge", &mut fails);
    check(!bridge.exists(), "~/sgw/Bridge is not created at start", &mut fails);
    check(paths::older_log_dirs().contains(&old), "the old XDG log folder is read", &mut fails);
    let dir = board_log::log_dir(std::path::Path::new("/nonexistent/backend/data"));
    let log = BoardLog::new_after(&dir, &paths::older_log_dirs(), "biq", "biq").unwrap();
    check(bridge.join("log-003.sgw").is_file(), "the first new log is log-003.sgw (001-002 are taken by .bdl logs in the old folder), in ~/sgw/Bridge", &mut fails);
    drop(log);
    let old_files: Vec<String> = std::fs::read_dir(&old).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    check(old_files.len() == 2 && std::fs::read_to_string(old.join("log-001.bdl")).unwrap() == "old 1\n", "the old files are untouched and nothing was added there", &mut fails);
    let _ = std::fs::remove_dir_all(&home);
    if fails > 0 {
        println!("player_dir: {fails} FAILED");
        std::process::exit(1);
    }
    println!("player_dir: all passed");
}
