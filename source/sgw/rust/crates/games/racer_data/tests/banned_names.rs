// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::process::Command;

fn guard(args: &[&str]) -> (bool, String) {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let out = Command::new("python3").arg(repo.join("tools/sat_names_guard.py")).args(args).output().expect("python3");
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[test]
fn no_banned_name_in_the_racer_sources_or_data() {
    if std::env::var_os("SAT_BANNED_NAMES").is_none() {
        eprintln!("SKIPPED: SAT_BANNED_NAMES is not set (the banned-name list is kept outside the repository)");
        return;
    }
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let (ok, log) = guard(&["--source", repo.to_str().unwrap()]);
    assert!(ok, "banned names in the sources:\n{log}");
    match std::env::var("SGW_ROOT") {
        Ok(root) if PathBuf::from(&root).join("SAT").is_dir() => {
            let (ok, log) = guard(&["--data", &root]);
            assert!(ok, "banned names in the racer data:\n{log}");
        }
        _ => eprintln!("racer data not checked: SGW_ROOT does not name a folder with SAT/"),
    }
}
