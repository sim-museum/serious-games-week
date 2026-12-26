// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub struct KeepAwake {
    #[cfg(not(windows))]
    child: Option<std::process::Child>,
    #[cfg(windows)]
    held: bool,
}

#[cfg(windows)]
mod win {
    pub const ES_CONTINUOUS: u32 = 0x8000_0000;
    pub const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    pub const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn SetThreadExecutionState(flags: u32) -> u32;
    }
}

pub fn wanted() -> bool {
    if std::env::var("SGW_KEEP_AWAKE").is_ok_and(|v| v.trim() == "0") {
        return false;
    }
    if cfg!(any(windows, target_os = "macos")) {
        return true;
    }
    std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty()) || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn on_path(prog: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(prog).is_file()))
}

impl KeepAwake {
    pub fn hold(why: &str) -> Option<KeepAwake> {
        if !wanted() {
            return None;
        }
        hold_os(why)
    }
}

#[cfg(windows)]
fn hold_os(_why: &str) -> Option<KeepAwake> {
    let r = unsafe { win::SetThreadExecutionState(win::ES_CONTINUOUS | win::ES_DISPLAY_REQUIRED | win::ES_SYSTEM_REQUIRED) };
    (r != 0).then_some(KeepAwake { held: true })
}

#[cfg(target_os = "macos")]
fn hold_os(_why: &str) -> Option<KeepAwake> {
    use std::process::{Command, Stdio};
    let pid = std::process::id().to_string();
    Command::new("/usr/bin/caffeinate")
        .args(["-d", "-i", "-m", "-s", "-w", &pid])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
        .map(|c| KeepAwake { child: Some(c) })
}

#[cfg(not(any(windows, target_os = "macos")))]
fn hold_os(why: &str) -> Option<KeepAwake> {
    use std::process::{Command, Stdio};
    let forever = "2147483647";
    let tries: [(&str, Vec<String>); 2] = [
        ("gnome-session-inhibit", vec!["--inhibit".into(), "idle:suspend".into(), "--reason".into(), why.into(), "sleep".into(), forever.into()]),
        ("systemd-inhibit", vec!["--what=idle:sleep".into(), "--who=Serious Games Week".into(), format!("--why={why}"), "--mode=block".into(), "sleep".into(), forever.into()]),
    ];
    for (prog, args) in tries {
        if !on_path(prog) {
            continue;
        }
        if let Ok(c) = Command::new(prog).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            return Some(KeepAwake { child: Some(c) });
        }
    }
    None
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        #[cfg(windows)]
        if self.held {
            unsafe {
                win::SetThreadExecutionState(win::ES_CONTINUOUS);
            }
        }
        #[cfg(not(windows))]
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[derive(Default)]
pub struct AwakeWhile {
    hold: Option<KeepAwake>,
    on: bool,
}

impl AwakeWhile {
    pub fn set(&mut self, on: bool, why: &str) {
        if on == self.on {
            return;
        }
        self.on = on;
        self.hold = if on { KeepAwake::hold(why) } else { None };
    }
    pub fn is_on(&self) -> bool {
        self.on
    }
    pub fn held(&self) -> bool {
        self.hold.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switched_off_or_headless_holds_nothing() {
        unsafe { std::env::set_var("SGW_KEEP_AWAKE", "0") };
        assert!(KeepAwake::hold("test").is_none());
        let mut a = AwakeWhile::default();
        a.set(true, "test");
        assert!(a.is_on() && !a.held());
        a.set(false, "test");
        assert!(!a.is_on());
    }
}
