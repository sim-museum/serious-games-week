// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket};

pub const DEV: &str = "dev";
pub const TEST_RELEASE_ENV: &str = "SGW_TEST_RELEASE";
pub const TEST_REMOTE_ENV: &str = "SGW_TEST_REMOTE";

pub fn built() -> &'static str {
    match option_env!("SGW_RELEASE").map(str::trim) {
        Some(s) if !s.is_empty() => s,
        _ => DEV,
    }
}

pub fn version() -> String {
    match std::env::var(TEST_RELEASE_ENV) {
        Ok(v) if !v.trim().is_empty() => v.trim().chars().take(64).collect(),
        _ => built().to_string(),
    }
}

pub fn is_dev(v: &str) -> bool {
    v.trim().is_empty() || v.trim() == DEV
}

pub fn line_for(v: &str) -> String {
    if is_dev(v) { "Developer build (no release date)".to_string() } else { format!("Release {}", v.trim()) }
}

pub fn line() -> String {
    line_for(&version())
}

fn shown(v: &str) -> String {
    let v = v.trim();
    if v.is_empty() {
        "no release (an older copy that does not say)".to_string()
    } else if v == DEV {
        "a developer build (dev)".to_string()
    } else {
        format!("release {v}")
    }
}

pub fn mismatch(ours: &str, theirs: &str) -> String {
    format!(
        "Different Serious Games Week releases: this computer has {}, the other computer has {}. All players need the same release.",
        shown(ours),
        shown(theirs)
    )
}

fn test_remote() -> bool {
    std::env::var(TEST_REMOTE_ENV).is_ok_and(|v| !v.trim().is_empty() && v.trim() != "0")
}

pub fn same_pc(ip: IpAddr) -> bool {
    if test_remote() {
        return false;
    }
    let ip = ip.to_canonical();
    ip.is_loopback() || ip.is_unspecified() || UdpSocket::bind(SocketAddr::new(ip, 0)).is_ok()
}

pub fn same_pc_host(host: &str) -> bool {
    let h = host.trim().trim_start_matches('[');
    let h = h.split(']').next().unwrap_or(h);
    if let Ok(ip) = h.parse::<IpAddr>() {
        return same_pc(ip);
    }
    let name = match h.rsplit_once(':') {
        Some((n, p)) if p.chars().all(|c| c.is_ascii_digit()) => n,
        _ => h,
    };
    match (name, 0u16).to_socket_addrs() {
        Ok(it) => {
            let v: Vec<SocketAddr> = it.collect();
            !v.is_empty() && v.iter().all(|a| same_pc(a.ip()))
        }
        Err(_) => false,
    }
}

pub fn check(ours: &str, theirs: Option<&str>, peer: Option<IpAddr>) -> Result<(), String> {
    if peer.is_some_and(same_pc) {
        return Ok(());
    }
    let (o, t) = (ours.trim(), theirs.unwrap_or("").trim());
    if !t.is_empty() && o == t {
        Ok(())
    } else {
        Err(mismatch(o, t))
    }
}

pub fn check_host(ours: &str, theirs: Option<&str>, host: &str) -> Result<(), String> {
    if same_pc_host(host) {
        return Ok(());
    }
    check(ours, theirs, None)
}

pub fn is_mismatch(text: &str) -> bool {
    text.contains("Different Serious Games Week releases")
}

