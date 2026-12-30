// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

const MARK: &str = "BIQ_TEST_ISOLATED";
const REAL: &str = "BIQ_REAL_HOME";
pub const DROPPED: &[&str] = &["SGW_HOME", "SGW_PLAN", "SGW_LOBBY", "SGW_CHILD", "SGW_JOIN", "SGW_SEAT", "SGW_PAD", "SGW_SCREEN", "SGW_NAME", "SGW_COLOUR", "SGW_PASSWORD", "SGW_PLAYER_DIR", "BIQ_COPY_DIR", "SGW_ROOM"];

pub fn scratch_home() -> Option<PathBuf> {
    std::env::var_os(MARK).map(PathBuf::from)
}

pub fn real_home() -> PathBuf {
    std::env::var_os(REAL).or_else(|| std::env::var_os("HOME")).map(PathBuf::from).unwrap_or_default()
}

pub fn isolate() -> PathBuf {
    if let Some(p) = scratch_home() {
        return p;
    }
    let real = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    if let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(pid) = name.strip_prefix("biq_iso_").and_then(|p| p.parse::<u32>().ok()) {
                if !std::path::Path::new(&format!("/proc/{pid}")).exists() {
                    let _ = std::fs::remove_dir_all(e.path());
                }
            }
        }
    }
    let home = std::env::temp_dir().join(format!("biq_iso_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    for d in [".local/share", ".config", ".cache"] {
        std::fs::create_dir_all(home.join(d)).expect("scratch home");
    }
    unsafe {
        if let (Some(r), None) = (&real, std::env::var_os(REAL)) {
            std::env::set_var(REAL, r);
        }
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        for v in DROPPED {
            std::env::remove_var(v);
        }
        std::env::set_var(MARK, &home);
    }
    if crate::paths::find_data_dir().is_err() {
        if let Some(r) = real {
            unsafe { std::env::set_var("BIQ_PYQT_ROOT", r.join("sgw")) };
        }
    }
    home
}
