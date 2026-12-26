// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

const FORMER: &str = "chessIQ";

fn move_path(old: &Path, new: &Path) -> Option<(PathBuf, PathBuf)> {
    if old.exists() && !new.exists() {
        if let Some(parent) = new.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::rename(old, new).is_ok() {
            return Some((old.to_path_buf(), new.to_path_buf()));
        }
    }
    None
}

pub fn migrate_at(home: &Path, kramnik_home_set: bool) -> Vec<(PathBuf, PathBuf)> {
    let mut moved = vec![];
    if !kramnik_home_set {
        moved.extend(move_path(&home.join(".local/share").join(FORMER), &home.join(".local/share/kramnikChess")));
    }
    moved.extend(move_path(&home.join(".config").join(FORMER.to_lowercase()).join("bookmem.json"), &home.join(".config/kramnikChess/bookmem.json")));
    moved
}

pub fn migrate() -> Vec<(PathBuf, PathBuf)> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    if home.as_os_str().is_empty() {
        return vec![];
    }
    migrate_at(&home, std::env::var("KRAMNIK_HOME").is_ok_and(|v| !v.is_empty()))
}

pub fn qsettings_path_at(config_home: &Path) -> PathBuf {
    config_home.join("sim-museum").join(format!("{FORMER}.conf"))
}
