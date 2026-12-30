// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod beacon;
pub mod browser;
pub mod controls;
pub mod lobby;
pub mod pads;
pub mod discovery;
pub mod headtracker;
pub mod hosts;
pub mod joinprobe;
pub use iq_joinauth as joinauth;
pub mod json;
pub mod local;
pub mod me;
pub mod padtext;
pub mod screens;
pub mod seats;
pub mod sound;
pub mod tailscale;
pub mod windows_here;
#[cfg(windows)]
pub mod winsock;
#[cfg(target_vendor = "apple")]
pub mod ifaddrs;

pub fn py_int(text: &str) -> Option<i64> {
    let t = text.trim();
    let (neg, digits) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let mut v: i64 = 0;
    for c in digits.chars() {
        if c == '_' {
            continue;
        }
        v = v.checked_mul(10)?.checked_add(c.to_digit(10)? as i64)?;
    }
    Some(if neg { -v } else { v })
}
