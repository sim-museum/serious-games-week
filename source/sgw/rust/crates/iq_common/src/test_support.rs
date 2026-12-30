// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub const HOME_VARS: [(&str, &str); 4] =
    [("HOME", ""), ("XDG_CONFIG_HOME", ".config"), ("XDG_CACHE_HOME", ".cache"), ("XDG_DATA_HOME", ".local/share")];

pub unsafe fn isolate_home(root: impl AsRef<Path>) -> PathBuf {
    let root = root.as_ref();
    let _ = std::fs::create_dir_all(root);
    for (var, sub) in HOME_VARS {
        let p = if sub.is_empty() { root.to_path_buf() } else { root.join(sub) };
        unsafe { std::env::set_var(var, &p) };
    }
    root.to_path_buf()
}

pub unsafe fn scratch_home(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("sgw_test_home_{tag}_{}", std::process::id()));
    unsafe { isolate_home(&root) }
}

static ONCE: std::sync::OnceLock<(PathBuf, PathBuf)> = std::sync::OnceLock::new();

pub unsafe fn scratch_home_once(tag: &str) -> PathBuf {
    ONCE.get_or_init(|| {
        let before = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        (unsafe { scratch_home(tag) }, before)
    })
    .0
    .clone()
}

pub fn home_before_scratch() -> PathBuf {
    ONCE.get().map(|o| o.1.clone()).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()))
}
