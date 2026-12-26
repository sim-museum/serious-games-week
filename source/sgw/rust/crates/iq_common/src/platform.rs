// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

pub const WINDOWS_MARKER: &str = "sgw-windows.txt";

pub const MACOS_MARKER: &str = "sgw-macos.txt";

pub fn init() {
    #[cfg(windows)]
    init_windows();
    #[cfg(target_os = "macos")]
    init_macos();
}

#[cfg(target_os = "macos")]
fn init_macos() {
    let get = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    let set_if_missing = |k: &str, v: Option<PathBuf>| {
        if get(k).is_none() {
            if let Some(v) = v {
                unsafe { std::env::set_var(k, v) };
            }
        }
    };
    let lib = get("HOME").map(|h| PathBuf::from(h).join("Library"));
    set_if_missing("XDG_CONFIG_HOME", lib.as_ref().map(|l| l.join("Application Support")));
    set_if_missing("XDG_DATA_HOME", lib.as_ref().map(|l| l.join("Application Support")));
    set_if_missing("XDG_CACHE_HOME", lib.as_ref().map(|l| l.join("Caches")));
    set_if_missing("SGW_ROOT", macos_release_dir());
}

pub fn macos_release_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    macos_release_dir_of(&exe)
}

pub fn macos_release_dir_of(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir.join(MACOS_MARKER).is_file() {
        return Some(dir.to_path_buf());
    }
    let contents = dir.parent().filter(|_| dir.file_name().is_some_and(|n| n == "MacOS"))?;
    let app = contents.parent().filter(|_| contents.file_name().is_some_and(|n| n == "Contents"))?;
    let up = app.parent().filter(|_| app.extension().is_some_and(|e| e == "app"))?;
    up.join(MACOS_MARKER).is_file().then(|| up.to_path_buf())
}

pub fn release_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        windows_release_dir()
    } else if cfg!(target_os = "macos") {
        macos_release_dir()
    } else {
        None
    }
}

#[cfg(windows)]
fn init_windows() {
    attach_parent_console();
    let get = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    let set_if_missing = |k: &str, v: Option<std::ffi::OsString>| {
        if get(k).is_none() {
            if let Some(v) = v {
                unsafe { std::env::set_var(k, v) };
            }
        }
    };
    let profile = get("USERPROFILE").or_else(|| {
        let (d, p) = (get("HOMEDRIVE")?, get("HOMEPATH")?);
        let mut s = d;
        s.push(p);
        Some(s)
    });
    set_if_missing("HOME", profile);
    set_if_missing("XDG_CONFIG_HOME", get("APPDATA"));
    set_if_missing("XDG_DATA_HOME", get("LOCALAPPDATA"));
    set_if_missing("XDG_CACHE_HOME", get("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Temp").into_os_string()));
    if let Some(dir) = windows_release_dir() {
        set_if_missing("SGW_ROOT", Some(dir.into_os_string()));
    }
}

pub fn windows_release_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join(WINDOWS_MARKER).is_file().then(|| dir.to_path_buf())
}

pub fn is_executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        std::fs::metadata(p).map(|m| m.is_file()).unwrap_or(false)
    }
}

pub fn exe_name(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

pub fn hide_console(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub fn attach_parent_console() {
    #[cfg(windows)]
    {
        unsafe extern "system" {
            fn AttachConsole(pid: u32) -> i32;
        }
        unsafe { AttachConsole(u32::MAX) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_executables() {
        assert_eq!(exe_name("biq"), format!("biq{}", std::env::consts::EXE_SUFFIX));
        assert!(!is_executable(Path::new("/no/such/file")));
        #[cfg(unix)]
        {
            assert!(is_executable(Path::new("/bin/sh")));
        }
        init();
    }

    #[test]
    fn mac_release_folder_beside_or_around_the_app() {
        let d = std::env::temp_dir().join(format!("sgw-macdir-{}", std::process::id()));
        let app = d.join("Serious Games Week.app/Contents/MacOS");
        std::fs::create_dir_all(&app).unwrap();
        assert_eq!(macos_release_dir_of(&d.join("sgw")), None);
        assert_eq!(macos_release_dir_of(&app.join("sgw")), None);
        std::fs::write(d.join(MACOS_MARKER), "261221-1655\n").unwrap();
        assert_eq!(macos_release_dir_of(&d.join("sgw")), Some(d.clone()));
        assert_eq!(macos_release_dir_of(&app.join("sgw")), Some(d.clone()));
        assert_eq!(macos_release_dir_of(&d.join("Other.bundle/Contents/MacOS/sgw")), None);
        let _ = std::fs::remove_dir_all(&d);
    }
}
